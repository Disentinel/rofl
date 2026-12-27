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

/// Which rows of the workers' tables are facts of the world.
pub(crate) struct Facts<'a> {
    prog: &'a Program,
    // a value of a subsumptive relation the front dominated is no fact
    beaten: crate::mesh::HashSet<(usize, Vec<Val>)>,
    withdrawn: std::sync::MutexGuard<'a, crate::mesh::HashSet<u64>>,
}

impl<'a> Facts<'a> {
    pub(crate) fn of(prog: &'a Program) -> Facts<'a> {
        Facts { prog, beaten: prog.beaten.lock().unwrap().iter().map(|b| (b.0, b.1.clone())).collect(), withdrawn: prog.withdrawn.lock().unwrap() }
    }

    pub(crate) fn has(&self, rel: usize, set: &crate::mesh::store::Set, row: &[Val]) -> bool {
        // an open answer is no fact: the session asks a demand relation itself
        if self.prog.rels[rel].open && row.contains(&crate::mesh::eval::any()) {
            return false;
        }
        if !self.beaten.is_empty() && (self.beaten.contains(&(rel, row.to_vec())) || self.withdrawn.contains(&crate::mesh::eval::fid(rel, row))) {
            return false;
        }
        // a value off a join's carrier is its cell's hole, not a value
        !matches!(set.lat, Some(crate::mesh::store::Order::Join(j)) if crate::mesh::join::value(j, row[row.len() - 1]).is_none())
    }
}

/// The row as a derived fact of the session's store.
fn put(s: &mut Session, rel: crate::term::Sym, book: crate::term::Sym, row: &[Val]) -> u32 {
    let args: Vec<Term> = row.iter().map(|v| term(s, *v)).collect();
    s.eval.store.put(&s.eval.h, rel, book, &args, 0).0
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
    let facts = Facts::of(prog);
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
                let id = put(s, rs, ps, &row);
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
                let id = put(s, rs, ps, row);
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
            if !facts.has(rel, set, &row) {
                continue;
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
            let ws = set.witnesses(i);
            // (a world below gives its facts to the evaluation, no file to the session; what the kernel says of an
            // evaluation goes with it)
            if book != "$kernel" && ws.iter().any(|w| w[0] & 0xffff_ffff == crate::mesh::eval::AXIOM) && staged.is_empty() {
                s.eval.store.give(id);
            }
            if !ws.is_empty() {
                firings.push((id, k, rel, i));
            }
        }
    }
    // the values of a subsumptive relation a value of its front dominated, and by which rule
    let mut last: crate::mesh::HashMap<(usize, Vec<Val>), (Vec<Val>, String)> = Default::default();
    let mut order = Vec::new();
    let given = prog.sub_given.lock().unwrap();
    for (rel, beaten, by, rule) in prog.beaten.lock().unwrap().iter().filter(|b| given.contains(&(b.0, b.1.clone()))) {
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
    let conflicts: Vec<(u64, Vec<u64>)> = prog.conflicts.lock().unwrap().iter().map(|(c, ps)| (*c, ps.clone())).collect();
    for (c, ps) in conflicts {
        let m = term(s, c);
        let ps = ps.into_iter().map(|p| term(s, p)).collect();
        s.eval.conflict_mark(m, ps);
    }
}

/// Every tuple a hole left out, as the session's own unknowns: a whynot that reads one says it is not known.
pub fn unknowns(s: &mut Session, prog: &Program, sets: &[Shard], rows: &[(usize, Vec<u64>)]) {
    let vias = via_map(prog, sets);
    for (i, rs) in rows.iter().filter(|x| x.0 & 3 << 40 != 0) {
        let r = &prog.rels[i & !(3 << 40)];
        let rel = i & !(3 << 40);
        let folded = prog.rules.iter().any(|ru| ru.head.rel == rel && ru.body.iter().any(|b| matches!(b, crate::mesh::plan::B::Agg(..))));
        if r.arity == 0 || r.name.starts_with('$') || r.name.contains("[$") {
            continue;
        }
        let (name, book) = val::book_of(&r.name);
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

/// THE STEP FROM EACH UNKNOWN TOWARD THE NEAREST FAULT IT RESTS ON: what it was reached from, and by which rule. Of the
/// ways it was reached the one with the fewest steps left, then the least by its text; an engine's own relation (a
/// fold's group, a count) is no step, and is followed to what its members read. One a fault of its own left unknown
/// has none, nor has one whose ways all come back to it and to nothing else but the least of them.
pub fn via_map(prog: &Program, sets: &[Shard]) -> HashMap<U, (U, Val)> {
    // (what a round of the alternating fixpoint reads of a relation is that relation)
    let plain: HashMap<usize, usize> = prog.rels.iter().enumerate().filter(|(_, r)| r.name.contains("$wfs[")).filter_map(|(i, r)| prog.rel_ix.get(&(r.name.replacen("$wfs[", "[", 1), r.arity)).map(|&j| (i, j))).collect();
    let as_plain = |u: &U| (u.0, plain.get(&u.1).copied().unwrap_or(u.1), u.2.clone());
    let mut ways: HashMap<U, crate::mesh::HashSet<(U, Val)>> = HashMap::default();
    for (to, w) in prog.unk_via.lock().unwrap().iter() {
        let to = as_plain(to);
        let w: Vec<(U, Val)> = w.iter().map(|(f, r)| (as_plain(f), *r)).filter(|(f, _)| *f != to).collect();
        ways.entry(to).or_default().extend(w);
    }
    for (rel, key, from, fkey, rule) in prog.reached.lock().unwrap().iter() {
        ways.entry((true, *rel, key.clone())).or_default().insert(((true, *from, fkey.clone()), *rule));
    }
    let mut own: crate::mesh::HashSet<U> = prog.unk_own.lock().unwrap().iter().map(as_plain).collect();
    let mut cells = Vec::new();
    for (to, w) in ways.iter().filter(|(t, _)| !t.0) {
        cells.extend(cells_met(prog, sets, to).into_iter().map(|c| (c, Some(w.clone()))));
    }
    cells.extend(own.iter().filter(|t| !t.0).flat_map(|to| cells_met(prog, sets, to)).map(|c| (c, None)));
    for (cell, w) in cells {
        match w {
            Some(w) => ways.entry(cell).or_default().extend(w),
            None => {
                own.insert(cell);
            }
        }
    }
    own.extend(faulted_cells(prog, sets));
    let inner = |u: &U| prog.rels[u.1].name.starts_with('$') || prog.rels[u.1].name.contains("[$");
    // the members of each group a fold or a count was over, those whose group is not known apart
    let mut members: HashMap<(usize, Vec<Val>), Vec<U>> = HashMap::default();
    let folds: Vec<(usize, usize, usize)> = prog.aggs.iter().flat_map(|a| [(a.into, a.of, a.group), (a.read, a.of, a.group)]).chain(prog.thrs.iter().map(|t| (t.cnt, t.of, t.group))).collect();
    let mut any_group: HashMap<usize, Vec<U>> = HashMap::default();
    for u in ways.keys().chain(&own).filter(|u| !u.0) {
        for g in folds.iter().filter(|f| f.1 == u.1 && f.2 <= u.2.len()).map(|f| f.2).collect::<std::collections::BTreeSet<_>>() {
            if u.2[..g].iter().any(|v| super::wn::unknown_in(*v)) {
                any_group.entry(u.1).or_default().push(u.clone());
            } else {
                members.entry((u.1, u.2[..g].to_vec())).or_default().push(u.clone());
            }
        }
    }
    let froms: Vec<U> = ways.values().flatten().map(|w| w.0.clone()).filter(|f| inner(f) && !ways.contains_key(f)).collect();
    for f in froms {
        for (_, of, g) in folds.iter().filter(|x| x.0 == f.1 && x.2 <= f.2.len()) {
            let fits = |m: &&U| m.2[..*g].iter().zip(&f.2).all(|(a, b)| a == b || super::wn::unknown_in(*a) || super::wn::unknown_in(*b));
            let mut ms: Vec<U> = members.get(&(*of, f.2[..*g].to_vec())).into_iter().flatten().cloned().collect();
            ms.extend(any_group.get(of).into_iter().flatten().filter(fits).cloned());
            if f.2[..*g].iter().any(|v| super::wn::unknown_in(*v)) {
                ms.extend(members.iter().filter(|((r, _), _)| r == of).flat_map(|(_, us)| us).filter(fits).cloned());
            }
            if !ms.is_empty() {
                ways.entry(f.clone()).or_default().extend(ms.into_iter().map(|m| (m, 0)));
            }
        }
    }
    // how far each is from a fault, the engine's own relations no step
    let mut back: HashMap<&U, Vec<&U>> = HashMap::default();
    for (to, w) in ways.iter().filter(|(t, _)| !own.contains(*t)) {
        for (f, _) in w {
            back.entry(f).or_default().push(to);
        }
    }
    let mut far: HashMap<&U, usize> = HashMap::default();
    let mut now: Vec<&U> = back.keys().copied().filter(|f| own.contains(*f) || !ways.contains_key(*f) && !inner(f)).chain(&own).collect();
    let mut d = 0;
    while !now.is_empty() {
        let mut next = Vec::new();
        while let Some(u) = now.pop() {
            if far.contains_key(u) {
                continue;
            }
            far.insert(u, d);
            let to = back.get(u).into_iter().flatten().copied().filter(|t| !far.contains_key(t));
            if inner(u) { now.extend(to) } else { next.extend(to) }
        }
        now = next;
        d += 1;
    }
    let end = |u: &U| far.get(u).copied().unwrap_or(usize::MAX);
    let mut out = HashMap::default();
    for to in ways.keys().filter(|t| !inner(t) && !own.contains(*t)) {
        // the ways through the engine's own relations, each to what is no such one
        let mut met = crate::mesh::HashSet::default();
        let mut best: Vec<(usize, &U, Val)> = Vec::new();
        let mut todo: Vec<(&U, Val)> = ways[to].iter().map(|(f, r)| (f, *r)).collect();
        let mut faulted = false;
        while let Some((f, r)) = todo.pop() {
            if !met.insert((f, r)) {
                continue;
            }
            if !inner(f) {
                best.push((end(f), f, r));
            } else if own.contains(f) {
                // (a member's fault is the fold's own)
                faulted = true;
            } else {
                todo.extend(ways.get(f).into_iter().flatten().map(|(x, _)| (x, r)));
            }
        }
        best.retain(|x| x.1 != to);
        let least = best.iter().map(|x| x.0).min();
        best.retain(|x| Some(x.0) == least);
        // (of two as near, the one that says more of its values)
        let open = |u: &U| u.2.iter().filter(|v| super::wn::unknown_in(**v) || **v == crate::mesh::eval::any()).count();
        let one = if best.len() > 1 { best.into_iter().min_by_key(|(_, f, r)| (open(f), format!("{} {}", unknown_shown(prog, f), val::dict().text(*r).unwrap_or_default()))) } else { best.pop() };
        if let Some((_, f, r)) = one.filter(|_| !faulted) {
            out.insert(to.clone(), (f.clone(), r));
        }
    }
    out
}

/// An unknown as whynot names it: a tuple with `_` where a value is not known, a cell, or a whole relation.
pub fn unknown_shown(prog: &Program, (cell, rel, key): &U) -> String {
    let r = &prog.rels[*rel];
    if *cell && key.is_empty() && r.own != Some(0) {
        let name = r.name.split('[').next().unwrap_or_default();
        return format!("every {} of {name}", if r.lat.is_some() { "cell" } else { "tuple" });
    }
    let d = val::dict();
    let args: Vec<String> = key.iter().map(|v| {
        if super::wn::unknown_in(*v) && *v != d.atom("$unknown_value") {
            return super::why::pretty(*v);
        }
        let mut t = String::new();
        d.canon(*v, &mut t);
        t.replace("$unknown_value", "_").replace("$any_value", "_")
    }).collect();
    let (name, book) = r.name.split_once('[').map(|(n, b)| (n, b.trim_end_matches(']'))).unwrap_or((&r.name, "main"));
    format!("{name}[{book}]({})", args.join(","))
}

/// Where each unknown was reached from, so that a whynot walks back to the fault.
pub fn vias(s: &mut Session, prog: &Program, sets: &[Shard]) {
    let d = val::dict();
    let split = |n: &str| n.strip_suffix(']').and_then(|n| n.split_once('[')).map(|(a, b)| (a.trim_end_matches("@next").to_string(), b.to_string()));
    for (to, (from, rule)) in via_map(prog, sets) {
        let (Some((tn, tb)), Some((fname, fb))) = (split(&prog.rels[to.1].name), split(&prog.rels[from.1].name)) else { continue };
        let (tn, tb, fname, fb) = (s.eval.h.intern(&tn), s.eval.h.intern(&tb), s.eval.h.intern(&fname), s.eval.h.intern(&fb));
        let ta: Vec<Term> = to.2.iter().map(|v| term(s, *v)).collect();
        let fa: Vec<Term> = from.2.iter().map(|v| term(s, *v)).collect();
        let rule = s.eval.h.intern(&d.text(rule).unwrap_or_default());
        s.eval.unknown_via((to.0, tn, tb, &ta), (from.0, fname, fb, &fa), rule);
    }
}

/// The cells of a lattice an unknown whose key is not known may be of: each its key meets that held a value or that a
/// hole names, and every one, where the hole is the whole lattice's.
fn cells_met(prog: &Program, sets: &[Shard], to: &U) -> Vec<U> {
    let unk = crate::mesh::eval::unk();
    let Some(k) = prog.rels[to.1].own.filter(|&k| prog.rels[to.1].lat.is_some() && k <= to.2.len() && to.2[..k].contains(&unk)) else { return Vec::new() };
    let meets = |key: &[Val]| (0..k).all(|j| to.2[j] == unk || to.2[j] == key[j]);
    let mut keys: std::collections::BTreeSet<Vec<Val>> = sets.iter().flat_map(|sh| (0..sh[to.1].n).map(|i| sh[to.1].row(i)[..k].to_vec())).filter(|r| meets(r)).collect();
    keys.extend(holes(prog, sets).into_iter().filter(|(r, key, _)| *r == to.1 && key.len() == k && meets(key)).map(|x| x.1));
    keys.insert(Vec::new());
    keys.into_iter().map(|key| (true, to.1, key)).collect()
}

/// Each cell of a lattice a hole names, with the hole's reason.
fn holes(prog: &Program, sets: &[Shard]) -> Vec<(usize, Vec<Val>, Val)> {
    let d = val::dict();
    let mut out = Vec::new();
    for (h, sh) in prog.hole.iter().flat_map(|&h| sets.iter().map(move |sh| (h, sh))) {
        let set = &sh[h];
        for i in 0..set.n {
            let row = set.row(i);
            let Some(Entry::Func(f, a)) = d.get(row[0]) else { continue };
            if d.text(f).as_deref() != Some("$lattice") || a.len() != 4 {
                continue;
            }
            let name = format!("{}[{}]", d.text(a[0]).unwrap_or_default(), d.text(a[1]).unwrap_or_default());
            out.extend(prog.rels.iter().position(|r| r.name == name && r.lat.is_some()).map(|r| (r, list(a[3]), row[1])));
        }
    }
    out
}

/// The cells a fault of their own left without a value.
fn faulted_cells(prog: &Program, sets: &[Shard]) -> Vec<U> {
    let lost = val::dict().atom("support_withdrawn");
    holes(prog, sets).into_iter().filter(|x| x.2 != lost).map(|(r, key, _)| (true, r, key)).collect()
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
