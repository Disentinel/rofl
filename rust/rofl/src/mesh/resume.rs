//! A WORLD KEPT TO BE TAKEN ON BY DELTA: beside its rows, a kept world holds the workers' sets as the fixpoint left
//! them (rows, derivations, rows a change took out), the facts it was given and the rules it ran. A later run over
//! the same rules gives the sets back to its workers, makes the arrangements again from their rows, and evaluates
//! only the change of the given facts (eval::epoch_pass), as a world kept live does; the file is then written
//! again as the change left it.

use super::plan::Program;
use super::store::Set;
use super::val;

const MAGIC: u64 = u64::from_le_bytes(*b"meshstt3");

pub type Facts = Vec<(String, usize, Vec<u64>)>;
/// What a worker holds beside its sets that a change reads: of a fact of a recursion, the derivation it stands
/// on (eval::Cx::founded); of each group it folded, the value it gave (eval::Cx::folded).
#[derive(Default, Clone)]
pub struct Held {
    pub founded: crate::mesh::HashMap<u64, u64>,
    pub folded: crate::mesh::HashMap<(usize, Vec<u64>), Vec<u64>>,
    /// Of each group of a threshold, the members it counts (eval::Cx::counts).
    pub counts: crate::mesh::HashMap<(usize, Vec<u64>), i64>,
    /// Where the rules are not the ones the world was kept by: the rows a derivation of which a rule gone made,
    /// and a plan of each rule come (eval::Cx::removed, eval::Cx::fresh). Never kept.
    pub removed: Vec<(u32, u32)>,
    pub fresh: Vec<usize>,
    /// Of each relation no layer reads any more, its rows counted and hashed (eval::Cx::gone): a run taken up from a
    /// layer (mesh/checkpoint.rs). Never kept.
    pub gone: Vec<Option<(usize, u64)>>,
}

pub struct State {
    pub base: Facts,
    pub sets: Vec<Vec<Set>>,
    pub held: Vec<Held>,
    /// The rules come and gone since the world was kept.
    pub rules: (usize, usize),
}

/// The program a state was kept by: its relations and its rules, as words.
pub fn shape(prog: &Program, out: &mut Vec<u64>) {
    out.push(prog.rels.len() as u64);
    for r in &prog.rels {
        text(out, &r.name);
        out.push(r.arity as u64);
    }
    out.push(prog.rules.len() as u64);
    for r in &prog.rules {
        text(out, &r.text);
    }
}

/// Why a world cannot be kept to be taken on by delta, where it cannot.
pub fn refused(prog: &Program) -> Option<&'static str> {
    if !prog.wit {
        return Some("it keeps no derivations");
    }
    if !prog.widen.is_empty() {
        return Some("it widens a lattice");
    }
    if !prog.ds.is_empty() {
        return Some("it says what it does not know");
    }
    if !prog.doms.is_empty() {
        return Some("it holds a dominance");
    }
    if prog.derived_by.is_some() || prog.dominated_by.is_some() {
        return Some("it reads its derivations as facts");
    }
    None
}

pub fn text(out: &mut Vec<u64>, s: &str) {
    out.push(s.len() as u64);
    out.extend(s.as_bytes().chunks(8).map(|c| {
        let mut w = [0u8; 8];
        w[..c.len()].copy_from_slice(c);
        u64::from_le_bytes(w)
    }));
}

/// The state's words: every value its rows name, the facts given, each worker's sets.
pub fn encode(prog: &Program, base: &Facts, sets: &[Vec<Set>], held: &[Held]) -> Vec<u64> {
    let mut out = Vec::new();
    let sets: Vec<&[Set]> = sets.iter().map(|s| s.as_slice()).collect();
    put(prog, base, &sets, &held.iter().collect::<Vec<_>>(), true, &mut |w| out.extend_from_slice(w));
    out
}

/// The words of `encode`, each piece handed to `out` as it comes: a state larger than the heap is written as it is
/// read. Without `values` the values its rows name are left out, for a reader that has them from elsewhere.
pub fn put(prog: &Program, base: &Facts, sets: &[&[Set]], held: &[&Held], values: bool, out: &mut dyn FnMut(&[u64])) {
    let mut head = vec![MAGIC, sets.len() as u64];
    shape(prog, &mut head);
    out(&head);
    if !values {
        out(&[0]);
    } else {
        put_values(base, sets, held, out);
    }
    put_rest(base, sets, held, out);
}

fn put_values(base: &Facts, sets: &[&[Set]], held: &[&Held], out: &mut dyn FnMut(&[u64])) {
    let d = val::dict();
    let mut seen: crate::mesh::HashSet<u64> = Default::default();
    let mut vals = Vec::new();
    let mut todo = Vec::new();
    let named = base.iter().flat_map(|f| f.2.iter()).chain(sets.iter().flat_map(|s| s.iter()).flat_map(|s| s.rows.iter()));
    let groups = held.iter().flat_map(|h| h.folded.iter().flat_map(|((_, k), v)| k.iter().chain(v)).chain(h.counts.keys().flat_map(|(_, k)| k)));
    for &v in named.chain(groups) {
        if val::as_int(v).is_some() || !seen.insert(v) {
            continue;
        }
        todo.push(v);
        while let Some(v) = todo.pop() {
            if let Some(val::Entry::Func(n, args)) = d.get(v) {
                todo.extend([n].into_iter().chain(args).filter(|&a| val::as_int(a).is_none() && seen.insert(a)));
            }
            d.encode(v, &mut vals);
        }
    }
    out(&[vals.len() as u64]);
    out(&vals);
}

fn put_rest(base: &Facts, sets: &[&[Set]], held: &[&Held], out: &mut dyn FnMut(&[u64])) {
    out(&[base.len() as u64]);
    for (n, a, rows) in base {
        let mut w = Vec::new();
        text(&mut w, n);
        w.extend([*a as u64, rows.len() as u64]);
        out(&w);
        out(rows);
    }
    for (sh, h) in sets.iter().zip(held) {
        for s in sh.iter() {
            s.put_words(out);
        }
        let mut w = vec![h.founded.len() as u64];
        w.extend(h.founded.iter().flat_map(|(k, v)| [*k, *v]));
        w.push(h.folded.len() as u64);
        for ((rel, key), v) in &h.folded {
            w.extend([*rel as u64, key.len() as u64]);
            w.extend_from_slice(key);
            w.push(v.len() as u64);
            w.extend_from_slice(v);
        }
        w.push(h.counts.len() as u64);
        for ((rel, key), n) in &h.counts {
            w.extend([*rel as u64, key.len() as u64]);
            w.extend_from_slice(key);
            w.push(*n as u64);
        }
            out(&w);
    }
}

/// The state in `ws`, its values defined again, its sets and what its workers held placed as this run's
/// relations and rules place them where these are not the ones it was kept by.
pub fn decode(prog: &Program, workers: usize, ws: &[u64]) -> Result<State, String> {
    let mut i = 0;
    let damaged = "the state kept is damaged";
    let mut next = || -> Result<u64, String> {
        let w = *ws.get(i).ok_or("the state kept ends early")?;
        i += 1;
        Ok(w)
    };
    if next()? != MAGIC {
        return Err("the world was kept without its state".into());
    }
    let kept_workers = next()? as usize;
    let name = |next: &mut dyn FnMut() -> Result<u64, String>| -> Result<String, String> {
        let n = next()? as usize;
        let b: Vec<u8> = (0..n.div_ceil(8)).map(|_| next()).collect::<Result<Vec<_>, _>>()?.into_iter().flat_map(u64::to_le_bytes).take(n).collect();
        String::from_utf8(b).map_err(|e| e.to_string())
    };
    let nr = next()? as usize;
    let rels: Vec<(String, usize)> = (0..nr).map(|_| Ok((name(&mut next)?, next()? as usize))).collect::<Result<_, String>>()?;
    let nu = next()? as usize;
    let rules: Vec<String> = (0..nu).map(|_| name(&mut next)).collect::<Result<_, _>>()?;
    let nv = next()? as usize;
    let vals: Vec<u64> = (0..nv).map(|_| next()).collect::<Result<_, _>>()?;
    val::dict().define(&vals);
    let nb = next()? as usize;
    let mut base = Vec::with_capacity(nb);
    for _ in 0..nb {
        let n = name(&mut next)?;
        let (a, len) = (next()? as usize, next()? as usize);
        let rows: Vec<u64> = (0..len).map(|_| next()).collect::<Result<_, _>>()?;
        base.push((n, a, rows));
    }
    let (mut sets, mut held) = (Vec::with_capacity(kept_workers), Vec::with_capacity(kept_workers));
    for _ in 0..kept_workers {
        // (a relation of this run's program is made as it makes it: a lattice's cells are read with its rows)
        let mut fresh: Vec<Option<Set>> = super::eval::fresh_sets(prog).into_iter().map(Some).collect();
        let mut sh: Vec<Set> = rels.iter().map(|r| prog.rel_ix.get(r).and_then(|&k| fresh[k].take()).unwrap_or_else(|| Set::new(r.1))).collect();
        for s in &mut sh {
            i += s.read_words(&ws[i.min(ws.len())..]).ok_or(damaged)?;
        }
        sets.push(sh);
        let mut h = Held::default();
        let n = *ws.get(i).ok_or(damaged)? as usize;
        let pairs = ws.get(i + 1..i + 1 + 2 * n).ok_or(damaged)?;
        h.founded = pairs.chunks(2).map(|p| (p[0], p[1])).collect();
        i += 1 + 2 * n;
        let mut take = |n: usize| -> Result<&[u64], &str> {
            let x = ws.get(i..i + n).ok_or(damaged)?;
            i += n;
            Ok(x)
        };
        for _ in 0..take(1)?[0] {
            let [rel, kn] = take(2)?.try_into().map_err(|_| damaged)?;
            let key = take(kn as usize)?.to_vec();
            let vn = take(1)?[0] as usize;
            h.folded.insert((rel as usize, key), take(vn)?.to_vec());
        }
        for _ in 0..take(1)?[0] {
            let [rel, kn] = take(2)?.try_into().map_err(|_| damaged)?;
            let key = take(kn as usize)?.to_vec();
            h.counts.insert((rel as usize, key), take(1)?[0] as i64);
        }
        held.push(h);
    }
    let same = kept_workers == workers && rels.len() == prog.rels.len() && rels.iter().zip(&prog.rels).all(|(a, b)| a.0 == b.name && a.1 == b.arity) && rules.iter().eq(prog.rules.iter().map(|r| &r.text));
    if same {
        return Ok(State { base, sets, held, rules: (0, 0) });
    }
    let (sets, held, moved) = place(prog, workers, &rels, &rules, sets, held)?;
    Ok(State { base, sets, held, rules: moved })
}

/// The sets and what the workers held, kept by relations `rels` and rules `rules` on as many workers as there are
/// sets, placed as this program and `workers` place them: each row in the worker and the relation that holds it
/// now, each derivation naming the rule and the facts by their ids now.
fn place(prog: &Program, workers: usize, rels: &[(String, usize)], rules: &[String], sets: Vec<Vec<Set>>, held: Vec<Held>) -> Result<(Vec<Vec<Set>>, Vec<Held>, (usize, usize)), String> {
    use super::eval::{fact_owner, fid, group_owner, AXIOM, FOLDED, REMOVED};
    // (a lattice's cells and a threshold's counts are kept by the rows and groups they were: a program placed
    // anew would have to make them again)
    if prog.rels.iter().any(|r| r.lat.is_some() || r.thr.is_some()) {
        return Err("rules come or gone in a world that holds a lattice or a threshold".into());
    }
    let rel_to: Vec<Option<usize>> = rels.iter().map(|(n, a)| prog.rel_ix.get(&(n.clone(), *a)).copied()).collect();
    // rules by their text, the n-th of one text to the n-th
    let mut by_text: crate::mesh::HashMap<&str, Vec<usize>> = Default::default();
    for (k, r) in prog.rules.iter().enumerate().rev() {
        by_text.entry(r.text.as_str()).or_default().push(k);
    }
    let rule_to: Vec<Option<usize>> = rules.iter().map(|t| by_text.get_mut(t.as_str()).and_then(|v| v.pop())).collect();
    let mut come: Vec<usize> = by_text.into_values().flatten().collect();
    come.sort_unstable();
    // a rule come reads each row of one positive premise once; the rest of it is read as the plan reads it
    let mut fresh = Vec::new();
    for &r in &come {
        let rule = &prog.rules[r];
        if rule.body.iter().any(|b| matches!(b, super::plan::B::Agg(..))) {
            return Err("a rule come since reads an aggregate".into());
        }
        let p = (0..prog.plans.len()).find(|&p| prog.plans[p].rule == r && prog.plans[p].src.as_ref().is_some_and(|x| prog.rels[x.0].deltas.contains(&p))).ok_or("a rule come since reads no relation")?;
        fresh.push(p);
    }
    let heads: Vec<usize> = come.iter().map(|&r| prog.rules[r].head.rel).chain(rules.iter().zip(&rule_to).filter(|x| x.1.is_none()).filter_map(|(t, _)| {
        // a rule gone: the relation it made, where this run still has it
        let head = t.split(":-").next()?.trim();
        let name = head.split('(').next()?.trim();
        prog.rels.iter().position(|x| x.name == name || x.name.split('[').next() == Some(name))
    })).collect();
    if !super::delta::can_add(prog, &heads, &heads, false) {
        return Err("a rule come or gone reaches what a delta cannot change".into());
    }
    let rule_now = |w0: u64| {
        let rule = w0 & 0xffff_ffff;
        if rule == AXIOM || rule == FOLDED { rule } else { rule_to[rule as usize].map_or(REMOVED, |r| r as u64) }
    };
    // the relations as they were, on as many workers: every row stays where it is under the id it had, and only the
    // rule each derivation names is said anew
    if sets.len() == workers && rel_to.iter().enumerate().all(|(r, to)| *to == Some(r)) && prog.rels.len() >= rels.len() {
        let mut sets = sets;
        let mut held = held;
        for (sh, h) in sets.iter_mut().zip(held.iter_mut()) {
            sh.extend(super::eval::fresh_sets(prog).into_iter().skip(sh.len()));
            for (r, s) in sh.iter_mut().enumerate() {
                for i in 0..s.n {
                    if s.superseded(i) {
                        continue;
                    }
                    let f = if h.founded.is_empty() { 0 } else { fid(r, s.row(i)) };
                    let first = h.founded.get(&f).copied();
                    let (mut gone, mut founded) = (false, None);
                    s.map_rules(i, |w| {
                        let now = rule_now(w[0]);
                        gone |= now == REMOVED;
                        if first.is_some() && first == Some(super::eval::broken_key(f, w)) {
                            let mut nw = w.to_vec();
                            nw[0] = nw[0] & !0xffff_ffff | now;
                            founded = Some(super::eval::broken_key(f, &nw));
                        }
                        now
                    });
                    if gone {
                        h.removed.push((r as u32, i as u32));
                    }
                    if let Some(k) = founded {
                        h.founded.insert(f, k);
                    }
                }
            }
            h.fresh = fresh.clone();
        }
        // a group's owner is said by the store its aggregate reads, whose place the rules come or gone may move
        let folded: Vec<_> = held.iter_mut().flat_map(|h| std::mem::take(&mut h.folded)).collect();
        for ((rel, key), v) in folded {
            let o = group_owner(prog, rel, &key, workers).ok_or("a group folded is of no aggregate of this run")?;
            held[o].folded.insert((rel, key), v);
        }
        return Ok((sets, held, (come.len(), rule_to.iter().filter(|r| r.is_none()).count())));
    }
    let mut ids: crate::mesh::HashMap<u64, u64> = Default::default();
    for sh in &sets {
        for (r, s) in sh.iter().enumerate() {
            let Some(to) = rel_to[r] else { continue };
            for row in s.held() {
                ids.insert(fid(r, row), fid(to, row));
            }
        }
    }
    let mut out: Vec<Vec<Set>> = (0..workers).map(|_| super::eval::fresh_sets(prog)).collect();
    let mut kept: Vec<Held> = vec![Held::default(); workers];
    let again = |w: &[u64]| -> Vec<u64> {
        let rule = rule_now(w[0]);
        let mut out = vec![w[0] & !0xffff_ffff | rule];
        let mut j = 1;
        while j < w.len() {
            // (a pair of a closure: the tree and its two values, as they were)
            if w[j] != super::eval::NONE && w[j] & super::eval::PAIR != 0 {
                out.extend_from_slice(&w[j..(j + 3).min(w.len())]);
                j += 3;
                continue;
            }
            out.push(ids.get(&w[j]).copied().unwrap_or(w[j]));
            j += 1;
        }
        out
    };
    for (sh, h) in sets.iter().zip(&held) {
        for (r, s) in sh.iter().enumerate() {
            // (a relation no rule of this run reads nor makes: its rows go with it)
            let Some(to) = rel_to[r] else { continue };
            for i in (0..s.n).filter(|&i| !s.superseded(i)) {
                let row = s.row(i);
                let o = fact_owner(prog, to, row, workers);
                let (f, nf) = (fid(r, row), fid(to, row));
                let wits = s.witnesses(i);
                let first = h.founded.get(&f).copied();
                let set = &mut out[o][to];
                let j = match set.insert(row) {
                    super::store::Ins::New(j) | super::store::Ins::Held(j) => j,
                    super::store::Ins::Worse => return Err("a row kept is worse than one held".into()),
                };
                for w in &wits {
                    let nw = again(w);
                    if nw[0] & 0xffff_ffff == REMOVED && kept[o].removed.last() != Some(&(to as u32, j as u32)) {
                        kept[o].removed.push((to as u32, j as u32));
                    }
                    if first == Some(super::eval::broken_key(f, w)) {
                        kept[o].founded.insert(nf, super::eval::broken_key(nf, &nw));
                    }
                    set.witness(j, &nw);
                }
            }
        }
        for ((rel, key), v) in &h.folded {
            let Some(to) = rel_to[*rel] else { continue };
            let o = group_owner(prog, to, key, workers).ok_or("a group folded is of no aggregate of this run")?;
            kept[o].folded.insert((to, key.clone()), v.clone());
        }
    }
    for k in &mut kept {
        k.fresh = fresh.clone();
    }
    Ok((out, kept, (come.len(), rule_to.iter().filter(|r| r.is_none()).count())))
}
