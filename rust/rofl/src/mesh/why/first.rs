//! WHICH DERIVATION CAME FIRST, as src/aggeval.ts finds them. A fact staged for the next tick is kept there with the
//! firing that staged it first, so the reference's order of firing is what picks the rule a why names. That order is
//! read back from the derivations: the rules run in batches (those with no negation, no aggregate and no closed lattice
//! read, then the others by round, those of `@next` last), a batch fires each of its rules once in the order of their
//! text, and what is new goes through every rule run so far, round by round.

use super::*;
use crate::mesh::plan::Atom;
use std::cmp::Reverse;

/// The batch, the round in it and the rule's place in the round; none for what stood before any rule fired.
type Time = Option<(u32, u32, u32)>;

pub struct First {
    /// Each rule's batch and place.
    rules: Vec<(u32, u32)>,
    at: HashMap<u64, Time>,
}

impl First {
    pub fn of(prog: &Program) -> First {
        let next = |rel: usize| prog.rels[rel].name.contains("@next[");
        let closed: HashSet<usize> = prog.rels.iter().filter_map(|r| r.fin).collect();
        let strict = |r: &crate::mesh::plan::Rule| r.body.iter().any(|b| matches!(b, B::Neg(_) | B::Agg(..)) || matches!(b, B::Pos(a) if closed.contains(&a.rel)));
        // the rounds: a relation stands above what a rule of it reads under a negation or an aggregate
        let mut edges: Vec<(usize, usize, u32)> = Vec::new();
        let mut round = vec![0u32; prog.rels.len()];
        for r in &prog.rules {
            let h = r.head.rel;
            round[h] = 1;
            for b in &r.body {
                match b {
                    B::Pos(a) => edges.push((h, a.rel, closed.contains(&a.rel) as u32)),
                    B::Neg(a) => edges.push((h, a.rel, 1)),
                    B::Op(..) => {}
                    B::Agg(i, _) => {
                        let ag = &prog.aggs[*i];
                        let inner = prog.rules.iter().filter(|q| q.head.rel == ag.of).flat_map(|q| q.body.iter().skip(ag.skip));
                        edges.extend(inner.filter_map(|b| if let B::Pos(Atom { rel, .. }) | B::Neg(Atom { rel, .. }) = b { Some((h, *rel, 1)) } else { None }));
                    }
                }
            }
        }
        edges.extend(prog.rels.iter().enumerate().filter_map(|(i, r)| Some((r.fin?, i, 0))));
        // (a component its data stratifies climbs without end: as many passes as there are relations are enough for the rest)
        for _ in 0..prog.rels.len() {
            let mut moved = false;
            for &(h, b, up) in &edges {
                if round[h] < round[b] + up {
                    round[h] = round[b] + up;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        // a rule's text is its id and its canonical clause, by which the reference orders them
        let canon = |i: usize| prog.rules[i].text.split_once(' ').map_or("", |x| x.1);
        let mut order: Vec<usize> = (0..prog.rules.len()).collect();
        order.sort_by(|&a, &b| crate::term::cmp_js(canon(a), canon(b)));
        let mut rules = vec![(0, 0); order.len()];
        let mut place = 0;
        for (k, &i) in order.iter().enumerate() {
            // (one rule run once a book is one rule)
            if k > 0 && canon(i) != canon(order[k - 1]) {
                place += 1;
            }
            let r = &prog.rules[i];
            rules[i] = (if !strict(r) { 0 } else if next(r.head.rel) { u32::MAX } else { round[r.head.rel] }, place);
        }
        First { rules, at: HashMap::default() }
    }

    /// When rule `r` first fires over premises of these times.
    fn fires(&self, r: usize, on: &[Time]) -> Time {
        let (own, place) = self.rules[r];
        let last = on.iter().flatten().map(|t| t.0).max().map_or(own, |b| b.max(own));
        let mut rounds: Vec<u32> = on.iter().flatten().filter(|t| t.0 == last).map(|t| t.1 + 1).collect();
        if last == own {
            rounds.push(0);
        }
        rounds.sort_unstable();
        rounds.into_iter().map(|k| Some((last, k, place))).find(|t| on.iter().all(|x| x < t))?
    }
}

impl Why<'_> {
    /// When derivation `wt` was first found.
    pub(super) fn first(&mut self, wt: &[u64], first: &mut First) -> Time {
        let r = (wt[0] & 0xffff_ffff) as usize;
        if r >= self.prog.rules.len() {
            return None;
        }
        let on: Vec<u64> = self.reads(wt, 0).into_iter().map(|x| x.0).collect();
        self.find_firsts(&on, first);
        first.fires(r, &on.iter().map(|p| first.at.get(p).copied().flatten()).collect::<Vec<_>>())
    }

    /// The time of each of `of` and of all it stands on, the earliest found first: a firing is later than its premises.
    fn find_firsts(&self, of: &[u64], first: &mut First) {
        /// A derivation: its fact, its rule, what it reads and how many of that have no time yet.
        struct Way(u64, usize, Vec<u64>, usize);
        let mut ways: Vec<Way> = Vec::new();
        let mut read_by: HashMap<u64, Vec<usize>> = HashMap::default();
        let mut found: std::collections::BinaryHeap<Reverse<(Time, u64)>> = Default::default();
        let mut todo: Vec<u64> = of.to_vec();
        let mut met: HashSet<u64> = HashSet::default();
        while let Some(f) = todo.pop() {
            if first.at.contains_key(&f) || !met.insert(f) {
                continue;
            }
            let wits = self.wits(f);
            if wits.is_empty() {
                found.push(Reverse((None, f)));
            }
            for wt in wits {
                let r = (wt[0] & 0xffff_ffff) as usize;
                if r >= self.prog.rules.len() {
                    found.push(Reverse((None, f)));
                    continue;
                }
                let mut on: Vec<u64> = self.reads(&wt, 0).into_iter().map(|x| x.0).collect();
                on.sort_unstable();
                on.dedup();
                let left: Vec<u64> = on.iter().copied().filter(|p| !first.at.contains_key(p)).collect();
                if left.is_empty() {
                    found.push(Reverse((first.fires(r, &on.iter().map(|p| first.at[p]).collect::<Vec<_>>()), f)));
                }
                for p in &left {
                    read_by.entry(*p).or_default().push(ways.len());
                }
                ways.push(Way(f, r, on, left.len()));
                todo.extend(left);
            }
        }
        while let Some(Reverse((t, f))) = found.pop() {
            if first.at.contains_key(&f) {
                continue;
            }
            first.at.insert(f, t);
            for w in read_by.remove(&f).unwrap_or_default() {
                let Way(g, r, on, left) = &mut ways[w];
                *left -= 1;
                if *left == 0 {
                    found.push(Reverse((first.fires(*r, &on.iter().map(|p| first.at[p]).collect::<Vec<_>>()), *g)));
                }
            }
        }
    }
}
