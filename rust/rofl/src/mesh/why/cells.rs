//! THE CELLS OF A WORLD HELD AFTER EACH CHANGE, at the cost of what the change moved: the heights of its facts, who
//! reads each and the members of each group stay beside it. A height is settled again only where a derivation came,
//! went or stands on one that moved, and only the cells such a fact is in are said again.

use super::*;
use crate::mesh::warm::{cells_whole, Rounds};
use crate::mesh::wfs::{CELLS, NOW};
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

type Facts = Vec<(String, usize, Vec<u64>)>;

/// What a world whose rules read its cells keeps to tell what a change moved of them.
pub struct Cells {
    rounds: Rounds,
    kept: Option<Kept>,
}

struct Kept {
    at: std::sync::Arc<At>,
    /// How many rows each worker's set of each relation held.
    n: Vec<Vec<usize>>,
    settled: Settled,
    groups: HashMap<Key, By>,
    /// Each premise with a fact derived from it, sorted, and those come since.
    read: Vec<[u64; 2]>,
    reads: HashMap<u64, Vec<u64>>,
    came: usize,
    /// The quorums the derivations of a fact read, and by how many facts each is.
    cites: HashMap<u64, Vec<u64>>,
    cited: HashMap<u64, usize>,
    /// The relations a member's or a lattice's height rests on.
    under: Vec<bool>,
}

/// The rows of relation `.0` by their first `.1` columns, but for column `.2`.
pub(super) type Key = (usize, usize, usize);

/// The rows of a relation by the hash of a key: each a fact and its place, sorted; those come since beside.
#[derive(Default)]
pub(super) struct By {
    rows: Vec<(u64, u64, (u32, u32))>,
    news: HashMap<u64, Vec<(u64, (u32, u32))>>,
}

fn key_hash(row: &[val::Val], (_, n, but): Key) -> u64 {
    if but >= n {
        return val::hash_row(0, &row[..n]);
    }
    let k: Vec<val::Val> = row[..n].iter().enumerate().filter(|x| x.0 != but).map(|x| *x.1).collect();
    val::hash_row(0, &k)
}

fn row_of(set: &Set, i: usize) -> &[val::Val] {
    if set.w == 0 { &[] } else { set.row(i) }
}

impl By {
    pub(super) fn of(sets: &[Shard], key: Key) -> By {
        let mut rows = Vec::new();
        for (w, sh) in sets.iter().enumerate() {
            let s = &sh[key.0];
            for j in (0..s.n).filter(|&j| !s.dead(j)) {
                let r = row_of(s, j);
                rows.push((key_hash(r, key), crate::mesh::eval::fid(key.0, r), (w as u32, j as u32)));
            }
        }
        // (stable: a group's members stay in the order the workers hold them)
        rows.sort_by_key(|x| x.0);
        By { rows, news: HashMap::default() }
    }

    /// The rows under the hash `h`, those since gone too.
    pub(super) fn under(&self, h: u64) -> impl Iterator<Item = (u64, (u32, u32))> + '_ {
        let from = self.rows.partition_point(|x| x.0 < h);
        self.rows[from..].iter().take_while(move |x| x.0 == h).map(|x| (x.1, x.2)).chain(self.news.get(&h).into_iter().flatten().copied())
    }
}

/// Whether what a change moves of the cells of `prog` is told by what it moved: not where a join's cover is chosen over
/// all its history, a height is read up a tree or off an open answer, a lattice reads itself, or a quorum needs none.
fn told(prog: &Program) -> bool {
    let gate = crate::mesh::delta::Gate::new(prog, false);
    let round = |l: usize| {
        let next: Vec<usize> = prog.rels.iter().enumerate().filter(|(r, _)| *r != l && gate.reach(&[l])[*r]).map(|x| x.0).collect();
        prog.rules.iter().any(|r| r.head.rel == l && r.body.iter().any(|b| match b {
            B::Pos(a) | B::Neg(a) => a.rel == l || next.contains(&a.rel),
            B::Agg(i, _) => next.contains(&prog.aggs[*i].into) || next.contains(&prog.aggs[*i].read),
            _ => false,
        }))
    };
    prog.trees.is_empty()
        && !prog.rels.iter().any(|r| r.open)
        && !(0..prog.rels.len()).any(|r| is_join(prog, r) || prog.rels[r].lat.is_some() && round(r))
        // (a rule of its own holds a threshold that asks for none: one that says it asks for some has none)
        && prog.thrs.iter().all(|t| matches!(t.need, T::Const(n) if val::as_int(n).is_some_and(|n| n > 0)))
        && PAST.get().is_none()
}

/// The relations whose heights the cells and the lattices' members are told by.
fn under(prog: &Program) -> Vec<bool> {
    let mut on = vec![false; prog.rels.len()];
    let mut todo: Vec<usize> = prog.aggs.iter().map(|a| a.of).chain(prog.thrs.iter().map(|t| t.of)).chain((0..on.len()).filter(|&r| prog.rels[r].lat.is_some())).collect();
    while let Some(r) = todo.pop() {
        if std::mem::replace(&mut on[r], true) {
            continue;
        }
        for b in prog.rules.iter().filter(|x| x.head.rel == r).flat_map(|x| &x.body) {
            match b {
                B::Pos(a) => todo.push(a.rel),
                B::Agg(i, _) => todo.extend([prog.aggs[*i].into, prog.aggs[*i].read]),
                _ => {}
            }
        }
        todo.extend(prog.aggs.iter().filter(|a| a.into == r || a.read == r).map(|a| a.of));
        todo.extend(prog.thrs.iter().filter(|t| t.cnt == r).map(|t| t.of));
        todo.extend((0..prog.rels.len()).filter(|&l| prog.rels[l].fin == Some(r)));
    }
    on
}

/// The column of an aggregate's key that its group leaves out: the subject of a cell that shares it.
fn subject(ag: &crate::mesh::plan::AggDef) -> usize {
    ag.share.as_ref().map_or(usize::MAX, |s| s.1)
}

/// How the groups a change moved are found: by the group for what folds it, by the cell for what was said of it.
fn keys(prog: &Program) -> Vec<Key> {
    let all = usize::MAX;
    let cells = CELLS[..NOW - 1].iter().map(|(n, a)| (prog.rel_ix[&(n.to_string(), *a)], 1, all));
    let aggs = prog.aggs.iter().flat_map(|a| {
        let asks = if let Asked::Rows(r) = a.asks { Some(r) } else { None };
        [(a.of, a.group, all), (a.into, a.group, all), (a.read, a.group, all)].into_iter().chain(asks.into_iter().flat_map(move |r| {
            let n = a.group + (subject(a) != all) as usize;
            [(r, n, subject(a)), (r, n, all)]
        }))
    });
    let thrs = prog.thrs.iter().flat_map(|t| [(t.of, t.group, all), (t.cnt, t.group, all)]);
    let lats = (0..prog.rels.len()).filter(|&r| prog.rels[r].lat.is_some()).map(|r| (r, prog.rels[r].arity - 1, all));
    cells.chain(aggs).chain(thrs).chain(lats).collect()
}

impl Cells {
    pub fn new(rounds: Rounds) -> Cells {
        Cells { rounds, kept: None }
    }

    /// What the world `sets` hold gives of its cells beside what it was given of them.
    pub fn moved(&mut self, prog: &Program, sets: &mut [Vec<Set>]) -> [Facts; 2] {
        let told = told(prog) && prog.beaten.lock().unwrap().is_empty() && prog.withdrawn.read().unwrap().is_empty();
        // (the rows whose derivations moved since it was asked; a set made anew was not asked)
        let mut touched: Vec<(u32, u32, u32)> = Vec::new();
        let mut asked = true;
        for (w, r, set) in sets.iter_mut().enumerate().flat_map(|(w, sh)| sh.iter_mut().enumerate().map(move |(r, s)| (w, r, s))) {
            let was = std::mem::replace(&mut set.touched, told.then(Vec::new));
            asked &= was.is_some();
            touched.extend(was.into_iter().flatten().map(|i| (w as u32, r as u32, i)));
        }
        let kept = self.kept.take().filter(|k| told && asked && k.came < k.at.len() / 2 + 1000);
        if crate::mesh::eval::trace() {
            eprintln!("cells: {} derivations moved, {}", touched.len(), if kept.is_some() { "told by them" } else if told { "read whole" } else { "read whole each time" });
        }
        let shards = Shard::of(sets);
        let Some(mut k) = kept else {
            let mut w = Why::new(prog, &shards, None).ranked(self.rounds.clone());
            let out = given(prog, sets, &cells_whole(prog, &mut w));
            self.kept = told.then(|| Kept::of(w));
            return out;
        };
        touched.sort_unstable();
        touched.dedup();
        k.take(&shards, &mut touched);
        let mut w = Why::with(prog, &shards, std::sync::Arc::clone(&k.at), None).ranked(self.rounds.clone());
        (w.settled, w.groups, w.whole, w.alone) = (std::mem::take(&mut k.settled), std::mem::take(&mut k.groups), true, true);
        w.build_joins();
        let out = w.cells_since(&mut k, &touched);
        (k.settled, k.groups) = (std::mem::take(&mut w.settled), std::mem::take(&mut w.groups));
        drop(w);
        self.kept = Some(k);
        #[cfg(debug_assertions)]
        {
            let mut w = Why::new(prog, &shards, None).ranked(self.rounds.clone());
            let sorted = |f: &[Facts; 2]| f.each_ref().map(|s| s.iter().map(|(n, a, r)| (n.clone(), r.chunks(*a).map(<[u64]>::to_vec).collect::<BTreeSet<_>>())).collect::<Vec<_>>());
            let said = |f: &[Facts; 2]| sorted(f).map(|s| s.iter().flat_map(|(n, r)| r.iter().map(move |r| format!("{n}{:?}", r.iter().map(|&v| canon_text(v)).collect::<Vec<_>>()))).collect::<Vec<_>>());
            let whole = given(prog, sets, &cells_whole(prog, &mut w));
            assert!(sorted(&out) == sorted(&whole), "the cells moved: {:#?}, and read whole: {:#?}", said(&out), said(&whole));
        }
        out
    }
}

/// The rows of each relation of cells beside those `sets` hold of it: gone and come.
fn given(prog: &Program, sets: &[Vec<Set>], now: &[Vec<u64>]) -> [Facts; 2] {
    let mut out: [Facts; 2] = Default::default();
    for ((n, a), now) in CELLS.iter().zip(now) {
        let r = prog.rel_ix[&(n.to_string(), *a)];
        differ(&mut out, n, *a, sets.iter().flat_map(|sh| sh[r].held()), now);
    }
    out
}

fn differ<'r>(out: &mut [Facts; 2], n: &str, a: usize, was: impl Iterator<Item = &'r [u64]>, now: &[u64]) {
    let mut now: HashSet<&[u64]> = now.chunks(a).collect();
    let gone: Vec<u64> = was.filter(|row| !now.remove(*row)).flatten().copied().collect();
    for (k, rows) in [gone, now.into_iter().flatten().copied().collect()].into_iter().enumerate() {
        if !rows.is_empty() {
            out[k].push((n.to_string(), a, rows));
        }
    }
}

impl Kept {
    /// Of a world whose heights `w` settled whole.
    fn of(mut w: Why) -> Kept {
        let (prog, sets) = (w.prog, w.sets);
        let under = under(prog);
        let mut k = Kept { at: std::sync::Arc::clone(&w.at), n: sets.iter().map(|sh| sh.iter().map(|s| s.n).collect()).collect(), settled: std::mem::take(&mut w.settled), groups: std::mem::take(&mut w.groups), read: Vec::new(), reads: HashMap::default(), came: 0, cites: HashMap::default(), cited: HashMap::default(), under };
        k.settled = k.settled.of(k.at.len());
        for key in keys(prog) {
            k.groups.entry(key).or_insert_with(|| By::of(sets, key));
        }
        for (r, set) in sets.iter().flat_map(|sh| sh.iter().enumerate()) {
            let thr = reads_thr(prog, r);
            if !k.under[r] && !thr {
                continue;
            }
            for i in (0..set.n).filter(|&i| !set.dead(i)) {
                let f = crate::mesh::eval::fid(r, row_of(set, i));
                let wits = set.witnesses(i);
                if k.under[r] {
                    k.read.extend(wits.iter().flat_map(|wt| Why::prems(wt)).map(|p| [p, f]));
                }
                if thr {
                    k.cite(prog, f, &wits);
                }
            }
        }
        k.read.sort_unstable();
        k.read.dedup();
        k
    }

    /// The quorums the derivations `wits` of fact `f` read; those of either side of the change.
    fn cite(&mut self, prog: &Program, f: u64, wits: &[Vec<u64>]) -> Vec<u64> {
        let mut now: Vec<u64> = Vec::new();
        for wt in wits.iter().filter(|wt| (wt[0] & 0xffff_ffff) < FOLDED) {
            let ri = (wt[0] & 0xffff_ffff) as usize;
            now.extend(prog.thrs.iter().filter_map(|t| premise_of(prog, ri, wt, |b| matches!(b, B::Pos(a) if a.rel == t.cnt))));
        }
        now.sort_unstable();
        now.dedup();
        now.iter().for_each(|&p| *self.cited.entry(p).or_default() += 1);
        let was = if now.is_empty() { self.cites.remove(&f) } else { self.cites.insert(f, now.clone()) }.unwrap_or_default();
        for p in &was {
            if let Some(n) = self.cited.get_mut(p) {
                *n -= 1;
                if *n == 0 {
                    self.cited.remove(p);
                }
            }
        }
        now.extend(was);
        now
    }

    /// The rows come since put where they are found by, those `touched` that came and went taken out of it.
    fn take(&mut self, sets: &[Shard], touched: &mut Vec<(u32, u32, u32)>) {
        let at = std::sync::Arc::get_mut(&mut self.at).expect("an index of its own");
        touched.retain(|&(w, r, i)| (i as usize) < self.n[w as usize][r as usize] || !sets[w as usize][r as usize].dead(i as usize));
        for (w, sh) in sets.iter().enumerate() {
            for (r, set) in sh.iter().enumerate() {
                let from = std::mem::replace(&mut self.n[w][r], set.n);
                let by: Vec<Key> = if from < set.n { self.groups.keys().filter(|k| k.0 == r).copied().collect() } else { Vec::new() };
                for i in (from..set.n).filter(|&i| !set.dead(i)) {
                    let row = row_of(set, i);
                    let f = crate::mesh::eval::fid(r, row);
                    // (one taken out and found again stands as high as what reads it was told, until it is settled)
                    let was = at.pos(f).and_then(|p| self.settled.get(p as u32));
                    let v = at.len() as u32;
                    at.came(f, (w as u32, r as u32, i as u32));
                    *self.settled.order(v) = Settled::CLOSED;
                    if let Some(h) = was {
                        self.settled.set(v, h);
                    }
                    self.came += 1;
                    for key in &by {
                        self.groups.get_mut(key).unwrap().news.entry(key_hash(row, *key)).or_default().push((f, (w as u32, i as u32)));
                    }
                }
            }
        }
        for &(w, r, i) in touched.iter().filter(|t| self.under[t.1 as usize]) {
            let set = &sets[w as usize][r as usize];
            let f = crate::mesh::eval::fid(r as usize, row_of(set, i as usize));
            for p in set.witnesses(i as usize).iter().flat_map(|wt| Why::prems(wt)) {
                let of = self.reads.entry(p).or_default();
                if of.last() != Some(&f) {
                    of.push(f);
                    self.came += 1;
                }
            }
        }
    }

    /// The facts derived from `p`, as far as it is told; some of them perhaps no more.
    fn read_by(&self, p: u64) -> impl Iterator<Item = u64> + '_ {
        let from = self.read.partition_point(|x| x[0] < p);
        self.read[from..].iter().take_while(move |x| x[0] == p).map(|x| x[1]).chain(self.reads.get(&p).into_iter().flatten().copied())
    }
}

/// Whether the members of the lattice `r` are said as facts.
pub(super) fn said_lattice(prog: &Program, r: usize) -> bool {
    let r = &prog.rels[r];
    r.lat.is_some() && !r.name.starts_with('$') && !r.name.contains("[$")
}

/// The fact `row` of the lattice `r`, as its members name it.
pub(super) fn lattice_fact(prog: &Program, r: usize, row: &[val::Val]) -> val::Val {
    let d = val::dict();
    let (name, book) = val::book_of(&prog.rels[r].name);
    d.func(d.atom("$fact"), &[d.atom(name), d.atom(book), d.list(row)])
}

/// The cell of the quorum `row` of a threshold: its group, and how many it needs.
pub(super) fn quorum_cell(def: &crate::mesh::plan::ThrDef, row: &[val::Val]) -> val::Val {
    let mut key = def.cell.2.clone();
    key.push(def.group);
    crate::mesh::eval::cell_term(&(def.cell.0, def.cell.1, key), row)
}

/// Whether a rule that concludes `r` reads a quorum.
fn reads_thr(prog: &Program, r: usize) -> bool {
    prog.rules.iter().any(|x| x.head.rel == r && x.body.iter().any(|b| matches!(b, B::Pos(a) if prog.thrs.iter().any(|t| t.cnt == a.rel))))
}

impl<'a> Why<'a> {
    fn alive(&self, f: u64) -> Option<u32> {
        let v = self.at.pos(f)?;
        let (_, (w, r, i)) = self.at.entry(v);
        (!self.sets[w as usize][r as usize].dead(i as usize)).then_some(v as u32)
    }

    /// The facts held of relation `key.0` whose key is that of `h`.
    fn under(&self, key: Key, h: u64) -> Vec<(u64, &'a [val::Val])> {
        let sets = self.sets;
        self.groups[&key].under(h).filter_map(|(f, (w, i))| {
            let set = &sets[w as usize][key.0];
            (!set.dead(i as usize)).then(|| (f, row_of(set, i as usize)))
        }).collect()
    }

    /// The facts held whose height is read off that of the fact `row` of `r`.
    fn above(&self, k: &Kept, f: u64, r: usize, row: &[val::Val]) -> Vec<u32> {
        let mut out: Vec<u32> = k.read_by(f).filter_map(|g| self.alive(g)).collect();
        let mut folds = |of: usize, n: usize| out.extend(self.under((of, n, usize::MAX), val::hash_row(0, &row[..n])).iter().filter_map(|x| self.alive(x.0)));
        for a in self.prog.aggs.iter().filter(|a| a.of == r) {
            folds(a.into, a.group);
            if a.read != a.into {
                folds(a.read, a.group);
            }
        }
        for t in self.prog.thrs.iter().filter(|t| t.of == r) {
            folds(t.cnt, t.group);
        }
        if let Some(l) = self.prog.rels[r].fin {
            out.extend(self.alive(crate::mesh::eval::fid(l, row)));
        }
        out.retain(|&v| k.under[self.at.entry(v as usize).1.1 as usize]);
        out.sort_unstable();
        out.dedup();
        out
    }

    fn fact(&self, v: u32) -> (u64, usize, &'a [val::Val]) {
        let (f, (w, r, i)) = self.at.entry(v as usize);
        let sets = self.sets;
        (f, r as usize, row_of(&sets[w as usize][r as usize], i as usize))
    }

    fn above_node(&self, k: &Kept, v: u32) -> Vec<u32> {
        let (f, r, row) = self.fact(v);
        self.above(k, f, r, row)
    }

    /// The heights settled again from the facts `from`, whose derivations moved; those that stand otherwise now.
    fn resettle(&mut self, k: &Kept, from: Vec<u32>) -> Vec<u32> {
        let joins = self.joins.take().unwrap_or_default();
        let folds = |me: &Self, v: u32| {
            let r = me.at.entry(v as usize).1.1 as usize;
            me.prog.aggs.iter().any(|a| a.into == r || a.read == r) || me.prog.thrs.iter().any(|t| t.cnt == r) || me.prog.rels.iter().any(|l| l.fin == Some(r))
        };
        let least = |me: &mut Self, v: u32| {
            let ders = me.stands_on(&joins, None, v);
            ders.iter().filter_map(|d| d.height(&me.settled)).min()
        };
        let mut was: HashMap<u32, Option<u32>> = HashMap::default();
        // what no derivation as low holds up any more is open, the lowest first: what might hold it is judged before it
        let mut open: BTreeSet<(u32, bool, u32)> = from.iter().filter_map(|&v| Some((self.settled.get(v)?, folds(self, v), v))).collect();
        let mut again = from;
        while let Some((_, _, v)) = open.pop_first() {
            let Some(h) = self.settled.get(v) else { continue };
            if least(self, v).is_some_and(|l| l <= h) {
                continue;
            }
            was.entry(v).or_insert(Some(h));
            self.settled.h[v as usize] = 0;
            again.push(v);
            for u in self.above_node(k, v) {
                if let Some(hu) = self.settled.get(u) {
                    open.insert((hu, folds(self, u), u));
                }
            }
        }
        // then each takes the least its derivations give, the lowest first
        let mut heap: BinaryHeap<Reverse<(u32, bool, u32)>> = BinaryHeap::new();
        let mut asked: HashSet<(u32, u32)> = HashSet::default();
        let lower = |me: &mut Self, v: u32, heap: &mut BinaryHeap<_>| {
            if let Some(l) = least(me, v).filter(|&l| me.settled.get(v).is_none_or(|h| l < h)) {
                heap.push(Reverse((l, false, v)));
            }
        };
        for v in again {
            lower(self, v, &mut heap);
        }
        while let Some(Reverse((h, ask, v))) = heap.pop() {
            if ask {
                lower(self, v, &mut heap);
                continue;
            }
            let now = self.settled.get(v);
            if now.is_some_and(|x| x <= h) {
                continue;
            }
            was.entry(v).or_insert(now);
            self.settled.set(v, h);
            for u in self.above_node(k, v) {
                if asked.insert((h, u)) {
                    heap.push(Reverse((h, true, u)));
                }
            }
        }
        self.joins = Some(joins);
        was.into_iter().filter(|(v, h)| self.settled.get(*v) != *h).map(|x| x.0).collect()
    }

    /// What moved of the cells and the lattices' members since `k` was told, by the rows `touched` whose derivations did.
    fn cells_since(&mut self, k: &mut Kept, touched: &[(u32, u32, u32)]) -> [Facts; 2] {
        let (prog, sets) = (self.prog, self.sets);
        let all = usize::MAX;
        let fid = crate::mesh::eval::fid;
        let touched: Vec<(u64, usize, &[val::Val], bool)> = touched.iter().map(|&(w, r, i)| {
            let set = &sets[w as usize][r as usize];
            let row = row_of(set, i as usize);
            (fid(r as usize, row), r as usize, row, !set.dead(i as usize))
        }).collect();
        let mut from: Vec<u32> = Vec::new();
        for &(f, r, row, held) in &touched {
            if held && k.under[r] {
                from.extend(self.alive(f));
            }
            // (a group stands otherwise by a member come or gone)
            if prog.aggs.iter().any(|a| a.of == r) || prog.thrs.iter().any(|t| t.of == r) {
                from.extend(self.above(k, f, r, row));
            }
        }
        from.sort_unstable();
        from.dedup();
        let moved = self.resettle(k, from);
        let mut near: Vec<(u64, usize, &[val::Val])> = touched.iter().map(|t| (t.0, t.1, t.2)).chain(moved.iter().map(|&v| self.fact(v))).collect();
        // where every derivation of a fact is a member of its own, one is told by its premises' heights and rules
        let each: Vec<bool> = (0..prog.rels.len()).map(|r| prog.rels[r].lat.is_some() || prog.aggs.iter().any(|a| a.of == r && extreme_of(&a.op)) || prog.thrs.iter().any(|t| t.of == r)).collect();
        if each.contains(&true) {
            let more: Vec<_> = near.iter().flat_map(|x| k.read_by(x.0)).filter_map(|g| self.alive(g)).filter(|&v| each[self.at.entry(v as usize).1.1 as usize]).map(|v| self.fact(v)).collect();
            near.extend(more);
        }
        let mut groups: BTreeSet<(usize, Vec<val::Val>)> = BTreeSet::new();
        let mut quorums: BTreeSet<(usize, Vec<val::Val>)> = BTreeSet::new();
        let mut lats: BTreeSet<(usize, Vec<val::Val>)> = BTreeSet::new();
        // the cells and the lattice facts said again
        let mut said: [HashSet<val::Val>; 2] = Default::default();
        let mut seen: HashSet<u64> = HashSet::default();
        for (f, r, row) in near {
            if !seen.insert(f) {
                continue;
            }
            for (ai, a) in prog.aggs.iter().enumerate().filter(|a| a.1.cell.is_some()) {
                if a.of == r || a.into == r {
                    groups.insert((ai, row[..a.group].to_vec()));
                }
                if matches!(a.asks, Asked::Rows(x) if x == r) {
                    said[0].insert(crate::mesh::eval::cell_term(a.cell.as_ref().unwrap(), row));
                    groups.insert((ai, row.iter().enumerate().filter(|x| x.0 != subject(a)).map(|x| *x.1).collect()));
                }
            }
            for (t, def) in prog.thrs.iter().enumerate() {
                if def.of == r {
                    let of = self.under((def.cnt, def.group, all), val::hash_row(0, &row[..def.group]));
                    quorums.extend(of.into_iter().map(|x| (t, x.1.to_vec())));
                }
            }
            if said_lattice(prog, r) {
                lats.insert((r, row[..row.len() - 1].to_vec()));
            }
            if reads_thr(prog, r) {
                let wits = self.alive(f).map_or(Vec::new(), |v| {
                    let (w, r, i) = self.at.entry(v as usize).1;
                    sets[w as usize][r as usize].witnesses(i as usize)
                });
                for p in k.cite(prog, f, &wits) {
                    let Some((_, r, _)) = self.at.get(p) else { continue };
                    quorums.extend(prog.thrs.iter().position(|t| t.cnt == r as usize).zip(self.row(p)));
                }
            }
        }
        let mut lattices: [Vec<val::Val>; 2] = Default::default();
        let mut cells: [Vec<val::Val>; 4] = Default::default();
        for (ai, g) in groups {
            let a = &prog.aggs[ai];
            let cell = a.cell.as_ref().unwrap();
            let h = val::hash_row(0, &g);
            let members: Vec<(Vec<val::Val>, u64)> = self.under((a.of, a.group, all), h).into_iter().map(|(f, row)| (row.to_vec(), f)).collect();
            let into = self.under((a.into, a.group, all), h).first().map(|x| x.1[a.group]);
            let asks: Vec<Vec<val::Val>> = match &a.asks {
                Asked::Untold => Vec::new(),
                Asked::Once(key) => Some(key.iter().map(|t| crate::mesh::eval::build(t, &[])).collect::<Vec<_>>()).filter(|k| *k == g).into_iter().collect(),
                Asked::Rows(r) => self.under((*r, a.group + (subject(a) != all) as usize, subject(a)), h).into_iter().map(|x| x.1.to_vec()).collect(),
            };
            let v = into.map_or(if members.is_empty() { a.empty } else { None }, |v| Some(v).filter(|&v| v != crate::mesh::eval::unk()));
            let held = into.is_some() || !members.is_empty() || !asks.is_empty();
            let full: Vec<(Vec<val::Val>, Option<val::Val>)> = match &a.share {
                Some(_) => asks.into_iter().map(|k| self.shared_cell(ai, k, false, v)).collect(),
                None => {
                    said[0].insert(crate::mesh::eval::cell_term(cell, &g));
                    if held && (!prog.looks_up(ai) || !asks.is_empty()) { vec![(g, v)] } else { Vec::new() }
                }
            };
            for (full, v) in full {
                let c = crate::mesh::eval::cell_term(cell, &full);
                said[0].insert(c);
                self.cell_said(ai, c, v, &members, true, &mut cells);
            }
        }
        for (t, row) in quorums {
            let c = quorum_cell(&prog.thrs[t], &row);
            if said[0].insert(c) && k.cited.contains_key(&fid(prog.thrs[t].cnt, &row)) {
                self.quorum_said(t, c, &row, &mut cells);
            }
        }
        for (r, key) in lats {
            let rows: Vec<(u32, u32)> = self.groups[&(r, key.len(), all)].under(val::hash_row(0, &key)).map(|x| x.1).collect();
            for (w, i) in rows {
                let (set, i) = (&sets[w as usize][r], i as usize);
                let row = set.row(i);
                said[1].insert(lattice_fact(prog, r, row));
                if set.superseded(i) {
                    continue;
                }
                let (fact, _, _, ms, _) = self.lattice_told(r, set, i, row);
                for (j, (h, _, rid, ps, _)) in ms.into_iter().enumerate() {
                    let n = val::int(j as i64 + 1);
                    lattices[0].extend([fact, n, val::int(h as i64), rid]);
                    ps.into_iter().for_each(|p| lattices[1].extend([fact, n, p]));
                }
            }
        }
        let mut out: [Facts; 2] = Default::default();
        for (j, (n, a)) in CELLS[..NOW - 1].iter().enumerate() {
            let (rows, of) = if j < 4 { (&cells[j], &said[0]) } else { (&lattices[j - 4], &said[1]) };
            let r = prog.rel_ix[&(n.to_string(), *a)];
            let was = of.iter().flat_map(|&c| self.under((r, 1, all), val::hash_row(0, &[c]))).map(|x| x.1);
            differ(&mut out, n, *a, was, rows);
        }
        out
    }
}
