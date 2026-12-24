//! `--whynot FACT`: why a fact does not hold, by the current engine's own walk over its rules, with every fact
//! this evaluation derived put into its store.

use crate::mesh::plan::Program;
use crate::mesh::HashMap;
use crate::mesh::store::Shard;
use crate::mesh::val::{self, Entry, Val};
use crate::session::Session;
use crate::term::{Heap, Term};

pub fn term(s: &mut Session, v: Val) -> Term {
    term_in(&mut s.eval.h, v)
}

pub fn term_in(h: &mut Heap, v: Val) -> Term {
    if let Some(i) = val::as_int(v) {
        return Term::int(i);
    }
    match val::dict().get(v) {
        Some(Entry::Atom(a)) => Term::atom(h.intern(&a)),
        Some(Entry::Str(a)) => Term::str(h.intern(&a)),
        Some(Entry::Func(n, args)) => {
            let name = h.intern(&val::dict().text(n).unwrap_or_default());
            let args: Vec<Term> = args.iter().map(|a| term_in(h, *a)).collect();
            h.mkf(name, &args)
        }
        None => Term::atom(h.intern("?")),
    }
}

/// Each value's place among all a world holds, in the order of its text as the current engine's keys spell it: in
/// a key's last place before `)`, elsewhere before `,`, so that keys compare place by place as their texts do.
pub(crate) struct TextOrder {
    mid: crate::mesh::HashMap<Val, u32>,
    last: crate::mesh::HashMap<Val, u32>,
}

impl TextOrder {
    pub(crate) fn new(prog: &Program, sets: &[Shard]) -> TextOrder {
        let mut vals: crate::mesh::HashSet<Val> = crate::mesh::HashSet::default();
        for sh in sets {
            for (rel, set) in sh.iter().enumerate() {
                if set.w > 0 && !prog.rels[rel].name.starts_with('$') {
                    for i in 0..set.n {
                        vals.extend(set.row(i).iter().copied());
                    }
                }
            }
        }
        let d = val::dict();
        let texts: Vec<(String, Val)> = vals.into_iter().map(|v| {
            let mut t = String::new();
            d.canon(v, &mut t);
            (t, v)
        }).collect();
        let rank = |sep: u8| -> crate::mesh::HashMap<Val, u32> {
            let mut ix: Vec<usize> = (0..texts.len()).collect();
            ix.sort_unstable_by(|&a, &b| {
                let (x, y) = (texts[a].0.as_bytes(), texts[b].0.as_bytes());
                let l = x.iter().zip(y).take_while(|(p, q)| p == q).count();
                x.get(l).copied().unwrap_or(sep).cmp(&y.get(l).copied().unwrap_or(sep))
            });
            let mut out = crate::mesh::HashMap::default();
            let mut r = 0u32;
            for (n, &j) in ix.iter().enumerate() {
                if n > 0 && texts[ix[n - 1]].0 != texts[j].0 {
                    r += 1;
                }
                out.insert(texts[j].1, r);
            }
            out
        };
        TextOrder { mid: rank(b','), last: rank(b')') }
    }

    pub(crate) fn rank(&self, v: Val, last: bool) -> u32 {
        if last { self.last[&v] } else { self.mid[&v] }
    }
}

/// Every fact the workers hold, but a lattice value since improved on, as a derived fact of the session's store,
/// with the firings that derived it: a premise the store holds, by its fact.
/// A fact a past tick staged is concluded by `p@next` from its fact of `p@next[book]`, as the current engine keeps it;
/// `staged`: those facts by the relation they were staged into, rows sorted and concatenated.
pub fn fill(s: &mut Session, prog: &Program, sets: &[Shard], staged: &std::collections::BTreeMap<String, Vec<u64>>) {
    let mut ids: crate::mesh::HashMap<u64, u32> = crate::mesh::HashMap::default();
    // a value's term, once: the same values recur across a world's facts
    let mut terms: crate::mesh::HashMap<Val, Term> = crate::mesh::HashMap::default();
    let threads = crate::engine::cores();
    let rows: usize = sets.iter().flat_map(|sh| sh.iter().map(|x| x.n)).sum();
    ids.reserve(rows);
    let order = TextOrder::new(prog, sets);
    let mut firings: Vec<(u32, usize, usize, usize)> = Vec::with_capacity(rows);
    let mut nexts: crate::mesh::HashMap<(String, Vec<Val>), u32> = crate::mesh::HashMap::default();
    let mut carried: Vec<(u32, String, Vec<Val>)> = Vec::new();
    // a value of a subsumptive relation the front dominated is no fact
    let beaten: crate::mesh::HashSet<(usize, Vec<Val>)> = prog.beaten.lock().unwrap().iter().map(|b| (b.0, b.1.clone())).collect();
    // a threshold's members, each a fact of its own its count stands on, as the current engine's cell holds them
    let mut members: crate::mesh::HashMap<u64, Vec<u32>> = crate::mesh::HashMap::default();
    let mut member_firings: Vec<(u32, usize, Vec<u64>)> = Vec::new();
    let mut thr_rels = crate::mesh::HashSet::default();
    for def in &prog.thrs {
        if !thr_rels.insert(def.of) {
            continue;
        }
        let (rs, ps) = (s.eval.h.intern(&prog.rels[def.of].name.to_string()), s.eval.h.intern("$kernel"));
        for sh in sets {
            let set = &sh[def.of];
            // (a row a change took out is no fact, and a derivation found again after it is one)
            for i in (0..set.n).filter(|&i| !set.dead(i)) {
                let row = set.row(i).to_vec();
                let args: Vec<Term> = row.iter().map(|v| term(s, *v)).collect();
                let h = std::mem::take(&mut s.eval.h);
                let (id, _) = s.eval.store.put(&h, rs, ps, &args, 0);
                s.eval.h = h;
                let cnt = def.cnt;
                for sh2 in sets {
                    let c = &sh2[cnt];
                    for j in (0..c.n).filter(|&j| !c.dead(j)) {
                        let cr = c.row(j);
                        if cr[..def.group] == row[..def.group] {
                            members.entry(crate::mesh::eval::fid(cnt, cr)).or_default().push(id);
                        }
                    }
                }
                let ws = set.witnesses(i);
                for (k, w) in ws.iter().enumerate() {
                    if ((w[0] & 0xffff_ffff) as usize) < prog.rules.len() && !ws[..k].contains(w) {
                        member_firings.push((id, def.skip, w.to_vec()));
                    }
                }
            }
        }
    }
    for (rel, r) in prog.rels.iter().enumerate() {
        let Some((name, book)) = r.name.strip_suffix(']').and_then(|n| n.split_once('[')) else { continue };
        if name.starts_with('$') {
            continue;
        }
        let (rs, ps) = (s.eval.h.intern(name), s.eval.h.intern(book));
        if let Some(plain) = name.strip_suffix("@next").map(|n| format!("{n}[{book}]")) {
            for row in staged.get(&plain).map(|v| v.chunks(r.arity.max(1)).filter(|_| r.arity > 0).collect::<Vec<_>>()).unwrap_or_default() {
                let args: Vec<Term> = row.iter().map(|v| term(s, *v)).collect();
                let h = std::mem::take(&mut s.eval.h);
                let (id, _) = s.eval.store.put(&h, rs, ps, &args, 0);
                s.eval.h = h;
                nexts.insert((plain.clone(), row.to_vec()), id);
            }
            continue;
        }
        let carried_in: Option<crate::mesh::HashSet<&[u64]>> = staged.get(&r.name).map(|v| v.chunks(r.arity.max(1)).collect());
        // in the order of their keys, as the current engine's store walks a relation
        let mut walk: Vec<(usize, usize)> = Vec::new();
        let mut keys: Vec<u32> = Vec::new();
        for (k, sh) in sets.iter().enumerate() {
            let set = &sh[rel];
            for i in (0..set.n).filter(|&i| !set.superseded(i)) {
                walk.push((k, i));
                if set.w > 0 {
                    let row = set.row(i);
                    keys.extend(row.iter().enumerate().map(|(c, v)| order.rank(*v, c + 1 == row.len())));
                }
            }
        }
        if r.arity > 0 {
            let w = r.arity;
            let mut ix: Vec<usize> = (0..walk.len()).collect();
            ix.sort_unstable_by(|&a, &b| keys[a * w..(a + 1) * w].cmp(&keys[b * w..(b + 1) * w]));
            walk = ix.into_iter().map(|j| walk[j]).collect();
        }
        // the relation's facts put at once, each its book and then its arguments
        let mut heads: Vec<Term> = Vec::new();
        let mut kept: Vec<(usize, usize, Vec<Val>)> = Vec::new();
        for (k, i) in walk {
            let set = &sets[k][rel];
            let row: Vec<Val> = if set.w == 0 { Vec::new() } else { set.row(i).to_vec() };
            // an open answer is no fact: the session asks a demand relation itself
            if r.open && row.contains(&crate::mesh::eval::any()) {
                continue;
            }
            if !beaten.is_empty() && (beaten.contains(&(rel, row.clone())) || prog.withdrawn.lock().unwrap().contains(&crate::mesh::eval::fid(rel, &row))) {
                continue;
            }
            // a value off a join's carrier is its cell's hole, not a value
            if let Some(crate::mesh::store::Order::Join(j)) = set.lat {
                if crate::mesh::join::value(j, row[row.len() - 1]).is_none() {
                    continue;
                }
            }
            heads.push(Term::atom(ps));
            heads.extend(row.iter().map(|v| *terms.entry(*v).or_insert_with(|| term(s, *v))));
            kept.push((k, i, row));
        }
        if kept.is_empty() {
            continue;
        }
        let h = std::mem::take(&mut s.eval.h);
        let put = s.eval.store.put_many(&h, threads, rs, &heads, r.arity, 0);
        s.eval.h = h;
        for ((k, i, row), (id, _)) in kept.into_iter().zip(put) {
            let set = &sets[k][rel];
            ids.insert(crate::mesh::eval::fid(rel, &row), id);
            if carried_in.as_ref().is_some_and(|v| v.contains(row.as_slice())) {
                carried.push((id, r.name.clone(), row));
            }
            if !set.witnesses(i).is_empty() {
                firings.push((id, k, rel, i));
            }
        }
    }
    // the values of a subsumptive relation a value of its front dominated, and by which rule
    let mut last: crate::mesh::HashMap<(usize, Vec<Val>), (Vec<Val>, String)> = Default::default();
    let mut order = Vec::new();
    for (rel, beaten, by, rule) in prog.beaten.lock().unwrap().iter() {
        if last.insert((*rel, beaten.clone()), (by.clone(), rule.clone())).is_none() {
            order.push((*rel, beaten.clone()));
        }
    }
    for (rel, beaten) in &order {
        let (by, rule) = &last[&(*rel, beaten.clone())];
        let Some(&by) = ids.get(&crate::mesh::eval::fid(*rel, by)) else { continue };
        let Some((name, book)) = prog.rels[*rel].name.strip_suffix(']').and_then(|n| n.split_once('[')) else { continue };
        let (rs, ps, rule) = (s.eval.h.intern(name), s.eval.h.intern(book), s.eval.h.intern(rule));
        let args: Vec<Term> = beaten.iter().map(|v| term(s, *v)).collect();
        s.eval.sub_beaten(rs, ps, &args, by, rule);
    }
    for (id, rel, row) in carried {
        let Some(&p) = nexts.get(&(rel.clone(), row)) else { continue };
        let rule = s.eval.h.intern(&format!("{}@next", rel.split('[').next().unwrap_or(&rel)));
        s.eval.store.support(id, crate::store::Witness { rule, tick: 0, prems: vec![crate::store::PremRef::Fact(p)] });
    }
    let rule_syms: Vec<crate::term::Sym> = prog.rules.iter().map(|r| s.eval.h.intern(r.text.split_whitespace().next().unwrap_or("?"))).collect();
    let support = |s: &mut Session, id: u32, skip: usize, w: &[u64]| {
        if ((w[0] & 0xffff_ffff) as usize) >= prog.rules.len() {
            return;
        }
        let rule = rule_syms[(w[0] & 0xffff_ffff) as usize];
        let mut prems = Vec::new();
        let mut k = 1;
        let mut n = 0;
        while k < w.len() {
            if w[k] != crate::mesh::eval::NONE && w[k] & crate::mesh::eval::PAIR != 0 {
                k += 3;
                n += 1;
                continue;
            }
            if n >= skip {
                if let Some(&p) = ids.get(&w[k]) {
                    prems.push(crate::store::PremRef::Fact(p));
                }
                prems.extend(members.get(&w[k]).into_iter().flatten().map(|&p| crate::store::PremRef::Fact(p)));
            }
            k += 1;
            n += 1;
        }
        s.eval.store.support(id, crate::store::Witness { rule, tick: 0, prems });
    };
    for (id, skip, w) in member_firings {
        support(s, id, skip, &w);
    }
    for (id, k, rel, i) in firings {
        let ws = sets[k][rel].witnesses(i);
        for (j, w) in ws.iter().enumerate() {
            if !ws[..j].contains(w) {
                support(s, id, 0, w);
            }
        }
    }
}

/// The closures walked over a tree, which `fill` finds no rows of: the session walks its own over the edges put, and where
/// it walks none for this program their rows are put as facts.
pub fn closures(s: &mut Session, prog: &Program, sets: &[Shard]) {
    let threads = crate::engine::cores();
    let by_text = TextOrder::new(prog, sets);
    let bare: Vec<_> = prog.trees.iter().filter(|t| sets.iter().all(|sh| sh[t.rel].n == 0) && sets.iter().any(|sh| sh[t.of].n > 0)).filter_map(|t| Some((t, prog.rels[t.rel].name.strip_suffix(']')?.split_once('[')?))).collect();
    if !bare.is_empty() {
        s.eval.vclosure_restore();
    }
    for (t, (name, book)) in bare {
        let (rs, ps) = (s.eval.h.intern(name), s.eval.h.intern(book));
        if s.eval.vclosure_walks(rs) {
            continue;
        }
        let over: crate::mesh::HashMap<Val, Val> = sets.iter().flat_map(|sh| {
            let set = &sh[t.of];
            (0..set.n).filter(|&i| !set.dead(i)).map(|i| (set.row(i)[1], set.row(i)[0])).collect::<Vec<_>>()
        }).collect();
        let mut pairs: Vec<[Val; 2]> = over.keys().flat_map(|&d| std::iter::successors(over.get(&d).copied(), |a| over.get(a).copied()).take(over.len()).map(move |a| [a, d])).collect();
        pairs.sort_by_cached_key(|p| p.map(|v| by_text.rank(v, true)));
        let heads: Vec<Term> = pairs.iter().flat_map(|p| [Term::atom(ps), term(s, p[0]), term(s, p[1])]).collect();
        let h = std::mem::take(&mut s.eval.h);
        s.eval.store.put_many(&h, threads, rs, &heads, 2, 0);
        s.eval.h = h;
    }
}

/// The widened cells' holes, so that a whynot says how each was widened.
pub fn marks(s: &mut Session, prog: &Program) {
    for ((r, k), (steps, narrowed)) in &prog.wmarks {
        let Some(v) = prog.frozen.get(&(*r, k.clone())) else { continue };
        let m = term(s, crate::mesh::eval::lattice_term(&prog.rels[*r].name, k));
        let v = term(s, *v);
        let steps = steps.iter().map(|x| x.map(|y| term(s, y))).collect();
        let narrowed = narrowed.iter().map(|x| x.map(|y| term(s, y))).collect();
        s.eval.widened_mark(m, v, steps, narrowed);
    }
    let reached = prog.reached.lock().unwrap().clone();
    for (rel, key, from, fkey, rule) in reached {
        let split = |n: &str| n.strip_suffix(']').and_then(|n| n.split_once('[')).map(|(a, b)| (a.to_string(), b.to_string()));
        let (Some((rn, rb)), Some((fn_, fb))) = (split(&prog.rels[rel].name), split(&prog.rels[from].name)) else { continue };
        let (rs, rp, fs, fp) = (s.eval.h.intern(&rn), s.eval.h.intern(&rb), s.eval.h.intern(&fn_), s.eval.h.intern(&fb));
        let key: Vec<Term> = key.iter().map(|v| term(s, *v)).collect();
        let fkey: Vec<Term> = fkey.iter().map(|v| term(s, *v)).collect();
        let rule = s.eval.h.intern(&val::dict().text(rule).unwrap_or_default());
        s.eval.cell_reached((rs, rp, &key), (fs, fp, &fkey), rule);
    }
    let conflicts: Vec<(u64, Vec<u64>)> = prog.conflicts.lock().unwrap().iter().map(|(c, ps)| (*c, ps.clone())).collect();
    for (c, ps) in conflicts {
        let m = term(s, c);
        let ps = ps.into_iter().map(|p| term(s, p)).collect();
        s.eval.conflict_mark(m, ps);
    }
}

/// Every tuple a hole left out, as the session's own unknowns: a whynot that reads one says it is not known.
pub fn unknowns(s: &mut Session, prog: &Program, rows: &[(usize, Vec<u64>)]) {
    let vias = resolved(prog);
    for (i, rs) in rows.iter().filter(|x| x.0 & 3 << 40 != 0) {
        let r = &prog.rels[i & !(3 << 40)];
        let rel = i & !(3 << 40);
        let folded = prog.rules.iter().any(|ru| ru.head.rel == rel && ru.body.iter().any(|b| matches!(b, crate::mesh::plan::B::Agg(..))));
        if r.arity == 0 || r.name.starts_with('$') || r.name.contains("[$") {
            continue;
        }
        let (name, book) = r.name.split_once('[').map(|(n, b)| (n, b.trim_end_matches(']'))).unwrap_or((&r.name, "main"));
        for row in rs.chunks(r.arity) {
            // a fold's own fault the whynot finds by its rule; one reached from another unknown is not known
            if folded && !vias.contains_key(&(false, rel, row.to_vec())) {
                continue;
            }
            let args: Vec<Term> = row.iter().map(|v| term(s, *v)).collect();
            s.eval.give_unknown(name, book, &args);
        }
    }
}

pub type U = (bool, usize, Vec<u64>);

/// The strongly connected components of the graph of the ways the unknowns were reached, by Tarjan's algorithm
/// without recursion: each node to its component's number, a node on no cycle to one of its own.
fn components(all: &HashMap<U, Vec<(U, u64)>>) -> HashMap<U, usize> {
    let mut ix: HashMap<U, usize> = HashMap::default();
    let mut nodes: Vec<U> = Vec::new();
    for (to, ways) in all {
        for u in std::iter::once(to).chain(ways.iter().map(|w| &w.0)) {
            if !ix.contains_key(u) {
                ix.insert(u.clone(), nodes.len());
                nodes.push(u.clone());
            }
        }
    }
    let next: Vec<Vec<usize>> = nodes.iter().map(|u| all.get(u).into_iter().flatten().map(|w| ix[&w.0]).collect()).collect();
    const NO: usize = usize::MAX;
    let n = nodes.len();
    let (mut index, mut low, mut comp) = (vec![NO; n], vec![0; n], vec![NO; n]);
    let mut on = vec![false; n];
    let (mut stack, mut t, mut c) = (Vec::new(), 0, 0);
    for root in 0..n {
        if index[root] != NO {
            continue;
        }
        let mut call: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = t;
        low[root] = t;
        t += 1;
        stack.push(root);
        on[root] = true;
        while let Some(&mut (v, ref mut k)) = call.last_mut() {
            if *k < next[v].len() {
                let w = next[v][*k];
                *k += 1;
                if index[w] == NO {
                    index[w] = t;
                    low[w] = t;
                    t += 1;
                    stack.push(w);
                    on[w] = true;
                    call.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            call.pop();
            if let Some(&(p, _)) = call.last() {
                low[p] = low[p].min(low[v]);
            }
            if low[v] == index[v] {
                while let Some(w) = stack.pop() {
                    on[w] = false;
                    comp[w] = c;
                    if w == v {
                        break;
                    }
                }
                c += 1;
            }
        }
    }
    nodes.into_iter().zip(comp).collect()
}

/// Where each unknown outside the engine's own relations was reached from: of the ways it was reached, the first
/// that does not come back to it, followed through the engine's own relations (a fold's group to its members) to
/// what they read.
pub fn resolved(prog: &Program) -> HashMap<U, (U, u64)> {
    let all: HashMap<U, Vec<(U, u64)>> = prog.unk_via.lock().unwrap().clone();
    let inner = |u: &U| prog.rels[u.1].name.starts_with('$') || prog.rels[u.1].name.contains("[$");
    // a way comes back to the unknown it reached where both lie on one cycle: one component, met once
    let comp = components(&all);
    let reaches = |from: &U, to: &U| from == to || comp.get(from).is_some_and(|c| comp.get(to) == Some(c));
    let mut chosen: HashMap<U, (U, u64)> = HashMap::default();
    for (to, ways) in &all {
        if let Some(w) = ways.iter().find(|w| !reaches(&w.0, to)).or(ways.first()) {
            chosen.insert(to.clone(), w.clone());
        }
    }
    let mut out = HashMap::default();
    for (to, (mut from, rule)) in chosen.iter().filter(|(to, _)| !inner(to)).map(|(t, f)| (t.clone(), f.clone())) {
        let mut hops = 0;
        while inner(&from) && hops < 16 {
            let next = chosen.get(&from).map(|f| f.0.clone()).or_else(|| {
                let ag = prog.aggs.iter().find(|a| a.into == from.1)?;
                let g = ag.group.min(from.2.len());
                chosen.iter().filter(|(k, _)| k.1 == ag.of && k.2.len() >= g && k.2[..g] == from.2[..g]).map(|(_, f)| f.0.clone()).min()
            });
            match next {
                Some(f) => from = f,
                None => break,
            }
            hops += 1;
        }
        if !inner(&from) {
            out.insert(to, (from, rule));
        }
    }
    out
}

/// Where each unknown was reached from, so that a whynot walks back to the fault.
pub fn vias(s: &mut Session, prog: &Program, sets: &[Shard]) {
    let d = val::dict();
    let split = |n: &str| n.strip_suffix(']').and_then(|n| n.split_once('[')).map(|(a, b)| (a.trim_end_matches("@next").to_string(), b.to_string()));
    for (to, (from, rule)) in via_list(prog, sets) {
        let (Some((tn, tb)), Some((fname, fb))) = (split(&prog.rels[to.1].name), split(&prog.rels[from.1].name)) else { continue };
        let (tn, tb, fname, fb) = (s.eval.h.intern(&tn), s.eval.h.intern(&tb), s.eval.h.intern(&fname), s.eval.h.intern(&fb));
        let ta: Vec<Term> = to.2.iter().map(|v| term(s, *v)).collect();
        let fa: Vec<Term> = from.2.iter().map(|v| term(s, *v)).collect();
        let rule = s.eval.h.intern(&d.text(rule).unwrap_or_default());
        s.eval.unknown_via((to.0, tn, tb, &ta), (from.0, fname, fb, &fa), rule);
    }
}

/// Where each unknown (a tuple, a cell, every cell of a relation) was reached from and by which rule: the first way
/// noted, and a lattice cell by the cell its hole came from.
pub fn via_map(prog: &Program, sets: &[Shard]) -> HashMap<U, (U, Val)> {
    let mut out: HashMap<U, (U, Val)> = HashMap::default();
    for (to, via) in via_list(prog, sets) {
        out.entry(to).or_insert(via);
    }
    for (rel, key, from, fkey, rule) in prog.reached.lock().unwrap().iter() {
        out.insert((true, *rel, key.clone()), ((true, *from, fkey.clone()), *rule));
    }
    out
}

fn via_list(prog: &Program, sets: &[Shard]) -> Vec<(U, (U, Val))> {
    let d = val::dict();
    let mut all: Vec<(U, (U, Val))> = resolved(prog).into_iter().collect();

    // an unknown of a lattice with no key known reaches each cell its key meets that held a value
    let unk = crate::mesh::eval::unk();
    let mut cells: Vec<(U, (U, Val))> = Vec::new();
    for (to, via) in all.iter().filter(|(t, _)| !t.0) {
        let Some(k) = prog.rels[to.1].own.filter(|&k| prog.rels[to.1].lat.is_some() && k <= to.2.len() && to.2[..k].contains(&unk)) else { continue };
        let mut keys: Vec<Vec<Val>> = Vec::new();
        for sh in sets {
            let set = &sh[to.1];
            for i in 0..set.n {
                let row = set.row(i);
                if (0..k).all(|j| to.2[j] == unk || to.2[j] == row[j]) && !keys.iter().any(|x| x[..] == row[..k]) {
                    keys.push(row[..k].to_vec());
                }
            }
        }
        // and each cell a hole names
        let (name, book) = prog.rels[to.1].name.split_once('[').map(|(n, b)| (n, b.trim_end_matches(']'))).unwrap_or_default();
        for (h, sh) in prog.hole.iter().flat_map(|&h| sets.iter().map(move |sh| (h, sh))) {
            let set = &sh[h];
            for i in 0..set.n {
                let Some(Entry::Func(f, a)) = d.get(set.row(i)[0]) else { continue };
                if d.text(f).as_deref() != Some("$lattice") || a.len() != 4 || d.text(a[0]).as_deref() != Some(name) || d.text(a[1]).as_deref() != Some(book) {
                    continue;
                }
                let key = list(a[3]);
                if key.len() == k && (0..k).all(|j| to.2[j] == unk || to.2[j] == key[j]) && !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
        // every cell, where the hole is the whole lattice's
        keys.push(Vec::new());
        cells.extend(keys.into_iter().map(|key| ((true, to.1, key), via.clone())));
    }
    all.extend(cells);
    all
}

fn list(mut v: Val) -> Vec<Val> {
    let d = val::dict();
    let mut out = Vec::new();
    while let Some(Entry::Func(f, a)) = d.get(v) {
        if a.len() != 2 || d.text(f).as_deref() != Some("$cons") {
            break;
        }
        out.push(a[0]);
        v = a[1];
    }
    out
}
