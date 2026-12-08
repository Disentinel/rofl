//! A WORLD TAKEN BY DELTA: what a change of its base facts takes out, read off the witnesses mesh kept. Every fact a
//! derivation of which reads what went is taken out, and given back where a derivation of it still stands on what is
//! left (DRed, with the witnesses for the rederivation: each derivation was kept, so none is joined again). Where a
//! negation, an aggregate, a lattice or a closure reads what went, the delta declines: what they give back needs a
//! join.

use super::eval::{fid, AXIOM, NONE, PAIR};
use super::plan::{Program, B};
use super::store::Set;

/// The facts gone when `out` (relation, row) leave the base, as (relation, row); None where the delta declines.
pub fn retract(prog: &Program, sets: &[Vec<Set>], out: &[(usize, Vec<u64>)]) -> Option<Vec<(usize, Vec<u64>)>> {
    let barred = barred(prog, true);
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
        if barred[facts[f as usize].1] {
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

/// The relations a change must not reach: read by a negation, an aggregate, a threshold, a dominance or a tree, or
/// one of those itself.
pub fn barred(prog: &Program, negs: bool) -> Vec<bool> {
    let mut barred = vec![false; prog.rels.len()];
    for r in prog.rules.iter().filter(|_| negs) {
        for b in &r.body {
            if let B::Neg(a) = b {
                barred[a.rel] = true;
            }
        }
    }
    // an aggregate a change folds again by group (not in an excise, which joins nothing): one of a group's members
    // alone
    for a in &prog.aggs {
        let by_group = !negs && (a.empty.is_none() || a.op == "count" || a.op == "sum") && a.desc.is_empty() && a.pct.is_none() && ["count", "sum", "min", "max", "and", "or"].contains(&a.op.as_str());
        if !by_group {
            barred[a.of] = true;
        }
    }
    for t in &prog.thrs {
        barred[t.of] = true;
        barred[t.cnt] = true;
    }
    // a closure a change walks again (not in an excise)
    for t in prog.trees.iter().filter(|_| negs) {
        barred[t.of] = true;
        barred[t.rel] = true;
    }
    for &(_, r) in &prog.dom_reads {
        barred[r] = true;
    }
    for (i, r) in prog.rels.iter().enumerate() {
        if r.lat.is_some() || r.open || r.thr.is_some() || prog.doms.contains_key(&i) {
            barred[i] = true;
        }
    }
    barred
}

/// Whether facts of `rels` given or taken out after the fixpoint can be evaluated by delta: nothing they reach is
/// barred (a negation is not, unless `negs`: a change goes through it both ways).
pub fn can_add(prog: &Program, rels: &[usize], negs: bool) -> bool {
    let barred = barred(prog, negs);
    let mut seen = vec![false; prog.rels.len()];
    let mut todo = rels.to_vec();
    while let Some(r) = todo.pop() {
        if std::mem::replace(&mut seen[r], true) {
            continue;
        }
        if barred[r] {
            return false;
        }
        for rule in &prog.rules {
            if rule.body.iter().any(|b| matches!(b, B::Pos(a) | B::Neg(a) if a.rel == r)) {
                todo.push(rule.head.rel);
            }
        }
        todo.extend(prog.trees.iter().filter(|t| t.of == r).map(|t| t.rel));
    }
    true
}
