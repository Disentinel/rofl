//! A WORLD TAKEN BY DELTA: what a change of its base facts takes out, read off the witnesses mesh kept. Every fact a
//! derivation of which reads what went is taken out, and given back where a derivation of it still stands on what is
//! left (DRed, with the witnesses for the rederivation: each derivation was kept, so none is joined again). Where a
//! negation, an aggregate, a lattice or a closure reads what went, the delta declines: what they give back needs a
//! join.

use super::eval::{fid, AXIOM, NONE, PAIR};
use super::plan::{AggDef, Program, B, T};
use super::store::Set;

/// The facts gone when `out` (relation, row) leave the base, as (relation, row); None where the delta declines.
pub fn retract(prog: &Program, sets: &[Vec<Set>], out: &[(usize, Vec<u64>)]) -> Option<Vec<(usize, Vec<u64>)>> {
    let barred = barred(prog, true, true);
    // every fact by its id
    let mut ix: crate::mesh::HashMap<u64, u32> = Default::default();
    let mut facts: Vec<(usize, usize, usize)> = Vec::new();
    for (k, sh) in sets.iter().enumerate() {
        for (rel, set) in sh.iter().enumerate() {
            for i in (0..set.n).filter(|&i| !set.superseded(i)) {
                let row = if set.w == 0 { &[][..] } else { set.row(i) };
                ix.insert(fid(rel, row), facts.len() as u32);
                facts.push((k, rel, i));
            }
        }
    }
    let mut gone: Vec<u32> = Vec::new();
    let mut retracted = crate::mesh::HashSet::default();
    for (rel, row) in out {
        let &f = ix.get(&fid(*rel, row))?;
        retracted.insert(f);
        gone.push(f);
    }
    // each fact's derivations, and which derivations read each fact
    let mut wits: Vec<(u32, Vec<u32>)> = Vec::new();
    let mut readers: crate::mesh::HashMap<u32, Vec<u32>> = Default::default();
    let mut given = vec![false; facts.len()];
    for (f, &(k, rel, i)) in facts.iter().enumerate() {
        for w in sets[k][rel].witnesses(i) {
            if (w[0] & 0xffff_ffff) == AXIOM || (w[0] & 0xffff_ffff) as usize >= prog.rules.len() {
                given[f] = true;
                continue;
            }
            let mut prems = Vec::new();
            let mut j = 1;
            while j < w.len() {
                if w[j] != NONE && w[j] & PAIR != 0 {
                    j += 3;
                    continue;
                }
                if w[j] != NONE {
                    // a premise read and since gone from the sets: the delta cannot say what rests on it
                    prems.push(*ix.get(&w[j])?);
                }
                j += 1;
            }
            let wid = wits.len() as u32;
            for &p in &prems {
                readers.entry(p).or_default().push(wid);
            }
            wits.push((f as u32, prems));
        }
    }
    // over-delete: whatever a derivation of which reads a fact taken out
    let mut over = crate::mesh::HashSet::default();
    let mut todo = gone.clone();
    while let Some(f) = todo.pop() {
        if !over.insert(f) {
            continue;
        }
        if barred[facts[f as usize].1].is_some() {
            return None;
        }
        for &w in readers.get(&f).into_iter().flatten() {
            todo.push(wits[w as usize].0);
        }
    }
    // given back: a fact given and not taken out, or with a derivation none of whose premises is still out
    let mut blocked: Vec<u32> = wits.iter().map(|(_, ps)| ps.iter().filter(|p| over.contains(*p)).count() as u32).collect();
    let mut back: Vec<u32> = over.iter().copied().filter(|&f| !retracted.contains(&f) && given[f as usize]).collect();
    for (w, (f, _)) in wits.iter().enumerate() {
        if blocked[w] == 0 && over.contains(f) {
            back.push(*f);
        }
    }
    let mut held = crate::mesh::HashSet::default();
    while let Some(f) = back.pop() {
        if !held.insert(f) {
            continue;
        }
        for &w in readers.get(&f).into_iter().flatten() {
            blocked[w as usize] -= 1;
            let c = wits[w as usize].0;
            if blocked[w as usize] == 0 && !held.contains(&c) {
                back.push(c);
            }
        }
    }
    let mut out: Vec<(usize, Vec<u64>)> = over.into_iter().filter(|f| !held.contains(f)).map(|f| {
        let (k, rel, i) = facts[f as usize];
        let set = &sets[k][rel];
        (rel, if set.w == 0 { Vec::new() } else { set.row(i).to_vec() })
    }).collect();
    out.sort();
    Some(out)
}

/// The relations a change must not reach, each with what bars it: read by a negation, an aggregate, a threshold, a
/// dominance or a tree, or one of those itself. `removes`: the change takes facts out, not only adds them.
pub fn barred(prog: &Program, negs: bool, removes: bool) -> Vec<Option<&'static str>> {
    let mut barred = vec![None; prog.rels.len()];
    for r in prog.rules.iter().filter(|_| negs) {
        for b in &r.body {
            if let B::Neg(a) = b {
                barred[a.rel] = Some("a negation");
            }
        }
    }
    // an aggregate a change folds again by group (not in an excise, which joins nothing): one of a group's members
    // alone
    for a in &prog.aggs {
        let by_group = !negs && a.op != "dom";
        if !by_group {
            barred[a.of] = Some("an aggregate");
        } else if a.share.is_some() {
            barred[a.of] = Some("a shared aggregate");
        }
    }
    // a threshold counted again, a lattice's cell derived again (not in an excise, which joins nothing)
    for t in prog.thrs.iter().filter(|_| negs) {
        barred[t.of] = Some("a threshold");
        barred[t.cnt] = Some("a threshold");
    }
    // a closure a change walks again (not in an excise)
    for t in prog.trees.iter().filter(|_| negs) {
        barred[t.of] = Some("a closure");
        barred[t.rel] = Some("a closure");
    }
    for &(_, r) in &prog.dom_reads {
        barred[r] = Some("a dominance");
    }
    for (i, r) in prog.rels.iter().enumerate() {
        // a cell a change empties is derived again from the rows of a premise that names its key
        let again = |i: usize| prog.rules.iter().enumerate().all(|(ri, x)| x.head.rel != i || names_key(prog, ri).is_some());
        let why = if r.lat.is_some() && (negs || removes && (r.lat.as_deref() == Some("dom") || !again(i))) { "a lattice" } else if r.open { "an unknown" } else if prog.doms.contains_key(&i) { "a dominance" } else { continue };
        barred[i] = Some(why);
    }
    barred
}

/// Per relation, whether a row of it left unknown is one a change can not say again: what is counted, walked or ordered
/// over it, or folded for a value its members do not bind, keeps no such row apart, and a rule that reads holes would have to read those of the change.
/// A lattice's cell it holds unknown and derives again (`Hold`), where each rule concluding one names what to derive it from.
pub fn deep(prog: &Program) -> Vec<bool> {
    let whole = prog.held_holes.iter().any(|c| c.1.is_empty()) || reads(prog, "shrug[$kernel]");
    let mut deep: Vec<bool> = prog.rels.iter().enumerate().map(|(i, r)| whole || r.lat.is_some() && !derived_again(prog, i) || r.open || r.thr.is_some() || r.tree.is_some() || r.name.contains("@next[") || prog.meta_unk[i].is_some() || prog.doms.contains_key(&i)).collect();
    let apart = |a: &AggDef| a.share.is_none() && a.pct.is_none() && a.op != "dom" && a.read == a.into && !prog.asked_cells;
    let folds = prog.aggs.iter().filter(|a| !apart(a) && prog.rels[a.of].fin != Some(a.into)).flat_map(|a| [a.of, a.into, a.read]);
    let others = prog.thrs.iter().map(|t| t.cnt).chain(prog.trees.iter().map(|t| t.of)).chain(prog.dom_reads.iter().map(|x| x.1));
    folds.chain(others).for_each(|r| deep[r] = true);
    deep
}

/// Whether a rule reads relation `rel`.
pub fn reads(prog: &Program, rel: &str) -> bool {
    prog.rel_ix.iter().any(|((n, _), &i)| n == rel && prog.rules.iter().any(|r| r.body.iter().any(|b| matches!(b, B::Pos(a) | B::Neg(a) if a.rel == i))))
}

/// Why a change does not say again what is unknown, where it can not.
pub fn why_deep(prog: &Program) -> &'static str {
    if reads(prog, "shrug[$kernel]") { "a rule reads shrug, and something is unknown" } else { "an unknown reaches a threshold, a closure, a dominance, or a fold or a cell no change makes again" }
}

/// Whether a change derives a cell of lattice `rel` again from what is left of the world.
fn derived_again(prog: &Program, rel: usize) -> bool {
    let r = &prog.rels[rel];
    let plain = r.lat.as_deref().is_some_and(|op| matches!(op, "min" | "max") || crate::mesh::join::Join::of(op).is_some());
    plain && r.own == Some(r.arity - 1) && prog.widen.is_empty() && !crate::mesh::why::TAGS.lock().unwrap().contains_key(&r.name) && prog.rules.iter().enumerate().all(|(ri, x)| x.head.rel != rel || names_key(prog, ri).is_some())
}

/// Whether what the world holds unknown can not be said again by a change.
pub fn holds_deep(prog: &Program) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    prog.deep_met.load(Relaxed) || prog.unk_rows.iter().zip(&prog.deep).any(|(u, d)| *d && u.load(Relaxed))
}

/// What a change may reach and what bars it there, read once from the program.
pub struct Gate {
    bars: [Vec<Option<&'static str>>; 2],
    /// Per relation, what reads it: (the relation concluded, whether what comes there goes as well).
    next: Vec<Vec<(usize, bool)>>,
}

impl Gate {
    /// A negation is no bar unless `negs`: a change goes through it both ways.
    pub fn new(prog: &Program, negs: bool) -> Gate {
        let mut next = vec![Vec::new(); prog.rels.len()];
        // what an added fact reaches through a negation or a fold goes as well as comes
        for rule in &prog.rules {
            for b in &rule.body {
                match b {
                    B::Pos(a) => next[a.rel].push((rule.head.rel, false)),
                    B::Neg(a) => next[a.rel].push((rule.head.rel, true)),
                    B::Agg(i, _) => next[prog.aggs[*i].into].push((rule.head.rel, false)),
                    B::Op(..) => {}
                }
            }
        }
        for a in &prog.aggs {
            next[a.of].push((a.into, true));
        }
        for t in &prog.thrs {
            next[t.of].push((t.cnt, false));
        }
        for t in &prog.trees {
            next[t.of].push((t.rel, false));
        }
        Gate { bars: [barred(prog, negs, false), barred(prog, negs, true)], next }
    }

    /// What bars facts of `adds` given and of `outs` taken out after the fixpoint from being evaluated by delta: the
    /// first barred relation they reach; `None` where nothing does.
    pub fn blocked(&self, adds: &[usize], outs: &[usize]) -> Option<&'static str> {
        let mut seen = vec![[false; 2]; self.next.len()];
        let mut todo: Vec<(usize, usize)> = adds.iter().map(|&r| (r, 0)).chain(outs.iter().map(|&r| (r, 1))).collect();
        while let Some((r, m)) = todo.pop() {
            if std::mem::replace(&mut seen[r][m], true) {
                continue;
            }
            if let Some(why) = self.bars[m][r] {
                return Some(why);
            }
            todo.extend(self.next[r].iter().map(|&(h, goes)| (h, if goes { 1 } else { m })));
        }
        None
    }

    /// The relations facts of `rels` reach, given or taken out.
    pub fn reach(&self, rels: &[usize]) -> Vec<bool> {
        let mut seen = vec![false; self.next.len()];
        let mut todo = rels.to_vec();
        while let Some(r) = todo.pop() {
            if !std::mem::replace(&mut seen[r], true) {
                todo.extend(self.next[r].iter().map(|&(h, _)| h));
            }
        }
        seen
    }

    /// Whether facts of `adds` given and of `outs` taken out take anything out: a fact taken out, or one an added
    /// fact moves through a negation or a fold.
    pub fn takes_out(&self, adds: &[usize], outs: &[usize]) -> bool {
        if !outs.is_empty() {
            return true;
        }
        let mut seen = vec![false; self.next.len()];
        let mut todo = adds.to_vec();
        while let Some(r) = todo.pop() {
            if std::mem::replace(&mut seen[r], true) {
                continue;
            }
            for &(h, goes) in &self.next[r] {
                if goes {
                    return true;
                }
                todo.push(h);
            }
        }
        false
    }
}

/// As `Gate::blocked`, for one change.
pub fn blocked(prog: &Program, adds: &[usize], outs: &[usize], negs: bool) -> Option<&'static str> {
    Gate::new(prog, negs).blocked(adds, outs)
}

pub fn can_add(prog: &Program, adds: &[usize], outs: &[usize], negs: bool) -> bool {
    blocked(prog, adds, outs, negs).is_none()
}

/// Of rule `ri`, concluding a lattice, the premise that names the most columns of the cell's key, and where it names
/// each (key column, premise column): its rows with a cell's key derive the cell again, and others besides, which
/// hold no better value; `None` where the rule has no premise to fire.
pub fn names_key(prog: &Program, ri: usize) -> Option<(usize, Vec<(usize, usize)>)> {
    let rule = &prog.rules[ri];
    let own = prog.rels[rule.head.rel].own?;
    let fixed: Vec<(usize, u16)> = rule.head.args[..own].iter().enumerate().filter_map(|(c, t)| if let T::Var(v) = t { Some((c, *v)) } else { None }).collect();
    rule.body
        .iter()
        .enumerate()
        .filter_map(|(j, b)| {
            let B::Pos(a) = b else { return None };
            let at: Vec<(usize, usize)> = fixed.iter().filter_map(|(c, v)| a.args.iter().position(|x| matches!(x, T::Var(u) if u == v)).map(|p| (*c, p))).collect();
            Some((at.len(), a.rel != rule.head.rel, std::cmp::Reverse(j), at))
        })
        .max()
        .map(|(_, _, std::cmp::Reverse(j), at)| (j, at))
}

/// The order lattices a rule of their own recursion reads, in a world that keeps its derivations: what reads such a
/// cell reads the values it held on the way to its value now, and a cell's height is told by them. A world evaluated
/// afresh makes that history in its own order and a delta in the order of its changes: the rows are the same, and
/// what is explained through the cell is not. (Its `$lat` rows, read after it, hold the values now.)
pub fn histories(prog: &Program) -> impl Iterator<Item = usize> + '_ {
    let read = |r: usize| prog.reads.iter().any(|&(h, b, _)| b == r && !prog.rels[h].name.starts_with("$lat"));
    (0..prog.rels.len()).filter(move |&r| prog.wit && matches!(prog.rels[r].lat.as_deref(), Some(op) if op != "dom" && crate::mesh::join::Join::of(op).is_none()) && read(r))
}

/// Whether a change of `rels` makes such a history: the world is aged, and explains nothing through the cell.
pub fn ages(prog: &Program, gate: &Gate, rels: &[usize]) -> bool {
    let reached = gate.reach(rels);
    histories(prog).any(|r| reached[r])
}

/// Whether the explanation of `asked`, a literal, may go through such a history.
pub fn told_by_history(prog: &Program, asked: &str) -> bool {
    let name = asked.trim().split('(').next().unwrap_or("").trim();
    let mut seen: Vec<bool> = prog.rels.iter().map(|r| r.name == name || r.name.split('[').next() == Some(name)).collect();
    let mut todo: Vec<usize> = (0..seen.len()).filter(|&r| seen[r]).collect();
    while let Some(r) = todo.pop() {
        for &(_, b, _) in prog.reads.iter().filter(|e| e.0 == r) {
            if !std::mem::replace(&mut seen[b], true) {
                todo.push(b);
            }
        }
    }
    let told = histories(prog).any(|r| seen[r]);
    told
}
