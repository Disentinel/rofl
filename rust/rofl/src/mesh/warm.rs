//! A WORLD HELD THAT TAKES ITS CHANGES ITSELF (`rofl serve`): the program that evaluated it, its sets and what its
//! workers held beside them stay in memory, the arrangements made of the rows at the first change; each change after is
//! a round of the workers over these alone (eval::epoch_pass), so it costs what it moves and not the world.

use super::eval::{self, epoch_of, stratum_of, time, Msg, Shards, Worker};
use super::held::Held;
use super::live::Change;
use super::plan::{Program, B};
use super::pump::{Pump, Went};
use super::resume;
pub use super::resume::Facts;
use super::store::{Set, Shard};
use super::{delta, val, world, LeftOff};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex};
use timely::container::CapacityContainerBuilder;
use timely::dataflow::channels::pact::Exchange;
use timely::dataflow::operators::generic::operator::Operator;
use timely::dataflow::operators::{Capability, ConnectLoop, Feedback};

/// The changes one making of the arrangements takes: a time counts them in its top byte (eval::epoch_of).
const CHANGES: u64 = 250;

/// A world held handed to the run that evaluates it by other rules, or by a change it does not take itself.
pub struct Left {
    pub kept: resume::Kept,
    pub kinds: Vec<String>,
    pub aged: bool,
    /// The facts gone and come by the change it did not take; none told where any may have moved.
    pub moved: Option<[Facts; 2]>,
    /// The relations, by name, the session holds facts of that the world does not.
    pub outside: std::collections::BTreeSet<String>,
}

impl Left {
    /// The facts of the relations the change tells whole, as it leaves them: what a session holds of another is read
    /// off it. None told where any may have moved.
    pub(super) fn tells(&self) -> Facts {
        let Some(moved) = &self.moved else { return Vec::new() };
        let given = |n: &str, a: usize| self.kept.base.iter().any(|f| f.0 == n && f.1 == a);
        let part: std::collections::HashSet<&str> = self.kept.base.iter().chain(moved.iter().flatten()).filter(|f| told(moved, &f.0, f.1).is_none() || !given(&f.0, f.1)).map(|f| f.0.as_str()).collect();
        self.kept.base.iter().filter(|f| !part.contains(f.0.as_str()) && !self.outside.contains(val::book_of(&f.0).0)).filter_map(|(n, a, rows)| {
            let [gone, come] = told(moved, n, *a)?;
            Some((n.clone(), *a, but(rows, *a, gone, come)))
        }).collect()
    }

    /// Whether the world was told who gave its facts.
    pub(super) fn asserted(&self) -> bool {
        self.kept.base.iter().any(|f| f.0 == ASSERTED)
    }
}

/// The rows of the relation `n` that `moved` took out and brought; None where it is not a change's to tell.
fn told<'a>(moved: &'a [Facts; 2], n: &str, a: usize) -> Option<[&'a [u64]; 2]> {
    (a > 0 && !super::shapes(n)).then(|| [0, 1].map(|k| moved[k].iter().find(|f| f.0 == n && f.1 == a).map_or(&[][..], |f| &f.2)))
}

/// `rows` in order, without `gone` and with `come`.
fn but(rows: &[u64], a: usize, gone: &[u64], come: &[u64]) -> Vec<u64> {
    let ordered = |rows: &[u64]| -> Option<Vec<u64>> {
        let mut rs: Vec<&[u64]> = rows.chunks(a).collect();
        (!rs.is_sorted()).then(|| {
            rs.sort_unstable();
            rs.concat()
        })
    };
    let (rows, gone, come) = (ordered(rows).map_or(rows.into(), std::borrow::Cow::from), ordered(gone).unwrap_or(gone.to_vec()), ordered(come).unwrap_or(come.to_vec()));
    let at = |rows: &[u64], row: &[u64]| {
        let (mut lo, mut hi) = (0, rows.len() / a);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if rows[mid * a..(mid + 1) * a] < *row { lo = mid + 1 } else { hi = mid }
        }
        lo * a
    };
    let mut out = Vec::with_capacity(rows.len() + come.len());
    let mut from = 0;
    // (the few rows moved are found among the many, and what is between them copied as it lies)
    let (mut g, mut c) = (gone.chunks(a).peekable(), come.chunks(a).peekable());
    while let Some(row) = g.peek().into_iter().chain(c.peek()).min().copied() {
        let i = from + at(&rows[from..], row);
        out.extend_from_slice(&rows[from..i]);
        let held = rows.get(i..i + a) == Some(row);
        from = i + if held { a } else { 0 };
        let out_of = g.next_if_eq(&row).is_some();
        if c.next_if_eq(&row).is_some() || held && !out_of {
            out.extend_from_slice(row);
        }
    }
    out.extend_from_slice(&rows[from..]);
    out
}

/// The facts come and gone between `base`, what a world was given, and `now`, as `super::diff` finds them: those
/// `moved` tells are not looked for.
pub(super) fn between(moved: Option<&[Facts; 2]>, base: &Facts, now: &Facts) -> (Facts, Facts) {
    let Some(moved) = moved else { return super::diff(base, now) };
    let words = |fs: &Facts, n: &str, a: usize| fs.iter().filter(|f| f.0 == n && f.1 == a).map(|f| f.2.len()).sum::<usize>();
    let tells = |(n, a, rows): &&(String, usize, Vec<u64>)| told(moved, n, *a).is_some_and(|[gone, come]| !rows.is_empty() && words(now, n, *a) + gone.len() == words(base, n, *a) + come.len());
    let known: std::collections::HashSet<(&str, usize)> = base.iter().filter(tells).map(|f| (f.0.as_str(), f.1)).collect();
    let is = |f: &&(String, usize, Vec<u64>)| known.contains(&(f.0.as_str(), f.1));
    let rest = |fs: &Facts| fs.iter().filter(|f| !is(f)).cloned().collect::<Facts>();
    let (mut come, mut went) = super::diff(&rest(base), &rest(now));
    went.extend(moved[0].iter().filter(is).cloned());
    come.extend(moved[1].iter().filter(is).cloned());
    (come, went)
}

pub struct Warm {
    /// The facts given, as the world was evaluated, and the changes since.
    base: Facts,
    since: Vec<[Facts; 2]>,
    /// The relations facts were given of.
    given: std::collections::BTreeSet<(String, usize)>,
    /// The relations facts came of that the world holds none of and no rule reads, by name: the session given them
    /// answers for them, and the next evaluation takes them in.
    outside: std::collections::BTreeSet<String>,
    n: usize,
    books: world::Books,
    held: Vec<resume::Held>,
    /// The arrangements and the changes they took, from the first change on.
    shards: Option<(Shards, u64)>,
    promises: Option<Arc<Vec<world::Promise>>>,
    /// It took a change since it was last looked at for what its changes took out.
    due: bool,
    /// Its rules read the cells of its aggregates as facts: each change is followed by what it moved of them.
    cells: Option<super::why::Cells>,
}

/// The round each relation is ranked in by the rules, by name, which a cell is said sealed at.
pub(super) type Rounds = std::collections::HashMap<String, u32>;

/// Why a world did not take a change.
pub enum Not {
    /// It stands as it was: the change, these facts gone and come, is no delta of it.
    Taken([Facts; 2]),
    /// The change was under way: the world is neither.
    Whole(String),
}

/// The rows of each relation a change took out and brought, where a relation holds its rows one by one.
#[derive(Default)]
pub struct Moved {
    pub rels: Vec<(usize, [Vec<Vec<u64>>; 2])>,
    /// Those of which it is not told apart: a lattice, a closure walked.
    pub whole: Vec<usize>,
    /// It moved with the rules, in a run that took the world on, and not by a change the world took itself.
    pub ruled: bool,
}

const ASSERTED: &str = "asserted_by[$kernel]";

/// The walls of a change, as `rofl serve` gives them to an evaluation.
pub struct Walls {
    pub deadline: u64,
    pub bytes: u64,
}

/// From now on every fact given to `e` or taken out of it is noted, or none is.
pub fn note(e: &mut crate::engine::Eval, on: bool) {
    e.store.tap.0 = on.then(|| Box::new(crate::store::Tap { all: true, ..Default::default() }));
}

/// The facts gone from `e` and come to it since `note`, or since this was asked; None where none are noted, or where what
/// moved is no fact a world is given. Who gave a fact is written late, when a question or a retraction needs it, and is
/// news only to a world that was told it (`who`).
pub fn noted(e: &mut crate::engine::Eval, who: bool) -> Option<[Facts; 2]> {
    let touched = std::mem::take(&mut e.store.tap.0.as_mut()?.seen);
    if e.judged_refusal().is_some() {
        return None;
    }
    let mut by: [std::collections::BTreeMap<(String, usize), Vec<u64>>; 2] = Default::default();
    for (id, held) in touched {
        let (now, r) = (e.store.alive(id), e.store.rec(id));
        if now != held && (who || e.reads_assertions || r.rel != e.v.asserted_by) {
            let args = e.store.args(id);
            if args.iter().any(|a| !e.h.is_ground(*a)) {
                return None;
            }
            let rows = by[usize::from(now)].entry((super::plan::rel_name(e.h.name(r.rel), e.h.name(r.persp)), args.len())).or_default();
            rows.extend(args.iter().map(|a| super::wn::val_of(&e.h, *a)));
        }
    }
    Some(by.map(|m| m.into_iter().map(|((n, a), rows)| (n, a, rows)).collect()))
}

fn mentions(x: u64, v: u64) -> bool {
    x == v || matches!(val::dict().get(x), Some(val::Entry::Func(_, args)) if args.iter().any(|&a| mentions(a, v)))
}

fn count(fs: &Facts) -> usize {
    fs.iter().map(|(_, a, r)| r.len().checked_div(*a).unwrap_or(1)).sum()
}

/// `base` with the changes `since` taken.
fn since(mut base: Facts, since: Vec<[Facts; 2]>) -> Facts {
    for [gone, come] in since {
        let rel = |f: &(String, usize, Vec<u64>)| (f.0.clone(), f.1);
        let gone: std::collections::BTreeMap<_, crate::mesh::HashSet<&[u64]>> = gone.iter().map(|f| (rel(f), f.2.chunks(f.1.max(1)).collect())).collect();
        base.retain(|f| f.1 > 0 || !gone.contains_key(&rel(f)));
        for f in base.iter_mut() {
            if let Some(g) = gone.get(&rel(f)) {
                f.2 = f.2.chunks(f.1).filter(|r| !g.contains(r)).flatten().copied().collect();
            }
        }
        for f in come {
            match base.iter_mut().find(|b| b.0 == f.0 && b.1 == f.1) {
                Some(b) => b.2.extend(f.2),
                None => base.push(f),
            }
        }
    }
    base
}

impl Warm {
    pub fn new(base: Facts, held: Vec<resume::Held>, books: world::Books, cells: Option<Rounds>) -> Warm {
        let given = base.iter().map(|f| (f.0.clone(), f.1)).collect();
        Warm { n: count(&base), base, outside: Default::default(), since: Vec::new(), given, books, held, shards: None, due: false, promises: world::PROMISES.get(), cells: cells.map(super::why::Cells::new) }
    }
}

impl Held {
    /// Whether it takes a change itself.
    pub fn warm(&self) -> bool {
        self.warm.is_some()
    }

    /// The world as another run takes it on (`GOES_ON`), where it kept its state.
    pub fn left(mut self) -> Option<Left> {
        // (what its cells are under other rules an evaluation whole says)
        let w = self.warm.take().filter(|w| w.cells.is_none())?;
        let sets = std::mem::take(&mut *self.sets.lock().unwrap());
        Some(self.leaves(sets, since(w.base, w.since), w.held, w.outside))
    }

    /// `left`, of a copy: for a fork of the session, the world held as it was.
    pub fn lent(&self) -> Option<Left> {
        let w = self.warm.as_ref().filter(|w| w.cells.is_none())?;
        let sets = self.sets.lock().unwrap().clone();
        Some(self.leaves(sets, since(w.base.clone(), w.since.clone()), w.held.clone(), w.outside.clone()))
    }

    fn leaves(&self, sets: Vec<Vec<Set>>, base: Facts, held: Vec<resume::Held>, outside: std::collections::BTreeSet<String>) -> Left {
        let prog = &self.prog;
        let forms = sets.iter().flatten().map(|s| &s.forms).fold(&prog.forms, |a, b| if b.len() > a.len() { b } else { a }).clone();
        let kept = resume::Kept { rels: prog.rels.iter().map(|r| (r.name.clone(), r.arity)).collect(), rules: prog.rules.iter().map(|r| resume::instance(prog, r)).collect(), forms, base, sets, held };
        Left { kept, kinds: prog.rels.iter().map(|r| resume::kind(prog, r)).collect(), aged: self.aged, moved: None, outside }
    }

    /// What its changes took out let go, while nothing is asked. Every row may have another place after it.
    pub fn renew(&mut self) {
        let Some(w) = self.warm.as_mut().and_then(|w| std::mem::take(&mut w.due).then_some(w)) else { return };
        if w.since.iter().flatten().map(count).sum::<usize>() * 16 > w.n {
            w.base = since(std::mem::take(&mut w.base), std::mem::take(&mut w.since));
        }
        let Some((shards, _)) = &w.shards else { return };
        let mut sets = self.sets.lock().unwrap();
        // (the cells are read whole again after it)
        if (w.cells.is_none() || resume::worn(&sets)) && resume::renew(&mut sets, shards) {
            *self.index.get_mut().unwrap() = None;
        }
        if eval::trace() {
            let (gone, all) = resume::gone(&sets, shards);
            eprintln!("at rest: {gone} words of the {all} it holds are of what its changes took out");
        }
    }

    /// The world with `gone` out of the facts it was given and `come` among them.
    pub fn change(&mut self, mut gone: Facts, mut come: Facts, walls: &Walls) -> Result<(), Not> {
        let outside = [self.outside_of(&mut gone), self.outside_of(&mut come)].concat();
        let rels = self.takes(&gone, &come).map_err(|why| {
            if eval::trace() {
                eprintln!("a change not taken: {why}");
            }
            Not::Taken([gone.clone(), come.clone()])
        })?;
        self.warm.as_mut().expect("a warm world").outside.extend(outside);
        if rels.is_empty() {
            self.moved = Some(Moved::default());
            return Ok(());
        }
        let _one = super::alone();
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            super::scoped(|| {
                super::plan::LIVE.store(true, Relaxed);
                eval::TICK.store(self.at, Relaxed);
                eval::DEADLINE.store(walls.deadline, Relaxed);
                eval::BYTES.store(walls.bytes, Relaxed);
                eval::WALLED.store(true, Relaxed);
                if let Some(p) = &self.warm.as_ref().expect("a warm world").promises {
                    world::PROMISES.put(p.to_vec());
                }
                self.evaluate(&gone, &come)
            })
        }));
        match run {
            Ok(Ok(())) => {}
            Ok(Err(why)) => return Err(why),
            Err(p) => {
                return Err(Not::Whole(match p.downcast::<super::Quit>() {
                    Ok(q) => q.1.trim_start_matches("then: not by delta: ").to_string(),
                    Err(p) => std::panic::resume_unwind(p),
                }))
            }
        }
        self.aged |= delta::ages(&self.prog, &delta::Gate::new(&self.prog, false), &rels);
        let w = self.warm.as_mut().expect("a warm world");
        w.n = w.n + count(&come) - count(&gone);
        w.given.extend(come.iter().map(|f| (f.0.clone(), f.1)));
        w.since.push([gone, come]);
        w.due = true;
        self.rows = None;
        Ok(())
    }

    /// The facts of `fs` of relations no rule and no declaration of the world names, taken out of it: they move nothing
    /// the world holds. The names of those relations.
    fn outside_of(&self, fs: &mut Facts) -> Vec<String> {
        let Some(w) = self.warm.as_ref().filter(|w| !w.books.any) else { return Vec::new() };
        let d = val::dict();
        let named = |n: &str| {
            let v = d.atom(n);
            w.base.iter().chain(w.since.iter().flatten().flatten()).filter(|f| super::shapes(&f.0) && !f.0.starts_with("edb[")).any(|f| f.2.iter().any(|&x| mentions(x, v)))
        };
        let mut out = Vec::new();
        fs.retain(|(n, a, _)| {
            let name = val::book_of(n).0;
            let stays = super::shapes(n) || self.prog.rel_ix.contains_key(&(n.clone(), *a)) || w.books.data.contains(n) || w.given.contains(&(n.clone(), *a)) || !w.outside.contains(name) && named(name);
            if !stays {
                out.push(name.to_string());
            }
            stays
        });
        out
    }

    /// Whether the session holds facts of a relation `rel` the world was not evaluated with.
    pub fn outside(&self, rel: &str) -> bool {
        self.warm.as_ref().is_some_and(|w| w.outside.contains(rel)) || rel == "asserted_by" && !self.told_who()
    }

    /// Whether the world was told who gave its facts.
    pub fn told_who(&self) -> bool {
        self.warm.as_ref().is_some_and(|w| w.given.contains(&(ASSERTED.to_string(), 3))) || self.prog.rel_ix.contains_key(&(ASSERTED.to_string(), 3))
    }

    /// The relations the change is of; why it is no delta of this world, where it is none.
    fn takes(&self, gone: &Facts, come: &Facts) -> Result<Vec<usize>, String> {
        let prog = &self.prog;
        let w = self.warm.as_ref().ok_or("the world keeps no state")?;
        if resume::too_many(count(come), w.n) {
            return Err(format!("{} facts come to the {} it holds: dearer by delta than anew", count(come), w.n));
        }
        let mut rels: [Vec<usize>; 2] = Default::default();
        for (k, (n, a, _)) in gone.iter().map(|f| (0, f)).chain(come.iter().map(|f| (1, f))) {
            // (`edb(R)` says R is given; a relation given first is asked in its book by the rules over any)
            if super::shapes(n) && !n.starts_with("edb[") {
                return Err(format!("{n} shapes the program"));
            }
            if prog.view_turns.contains(val::book_of(n).0) {
                return Err(format!("{n} is of a view: a fact of it changes the rules"));
            }
            if w.books.data.contains(n) || k == 1 && w.books.any && !w.given.contains(&(n.clone(), *a)) {
                return Err(format!("{n} says which books a rule is over"));
            }
            rels[k].push(*prog.rel_ix.get(&(n.clone(), *a)).ok_or_else(|| format!("{n} is no relation of the world"))?);
        }
        let gate = delta::Gate::new(prog, false);
        if let Some(why) = gate.blocked(&rels[1], &rels[0]) {
            return Err(format!("what it changes reaches {why}"));
        }
        if prog.derived_by.is_some() && gate.takes_out(&rels[1], &rels[0]) {
            return Err("the world reads its derivations as facts".into());
        }
        if resume::worn(&self.sets.lock().unwrap()) {
            return Err("more of its rows are gone than half of those that stand".into());
        }
        Ok(rels.concat())
    }

    fn evaluate(&mut self, gone: &Facts, come: &Facts) -> Result<(), Not> {
        let was = stood(&self.sets.lock().unwrap());
        self.round(gone, come)?;
        let prog = Arc::clone(&self.prog);
        if let Some(cells) = self.warm.as_mut().and_then(|w| w.cells.as_mut()) {
            let [gone, come] = cells.moved(&prog, &mut self.sets.lock().unwrap());
            drop(prog);
            if !gone.is_empty() || !come.is_empty() {
                self.round(&gone, &come).map_err(|e| match e {
                    Not::Taken(_) => Not::Whole("what it moved of the cells is no change of it".into()),
                    e => e,
                })?;
            }
        }
        let (prog, sets) = (Arc::clone(&self.prog), self.sets.lock().unwrap());
        let moved = moved(&prog, &was, &sets);
        if let Some(r) = broken(&prog, &sets, &moved) {
            return Err(Not::Whole(format!("{} breaks what it is declared to be", prog.rels[r].name)));
        }
        if let Some(ix) = self.index.get_mut().unwrap().as_mut() {
            match Arc::get_mut(ix) {
                Some(ix) => came(&was, &sets, ix),
                None => *self.index.get_mut().unwrap() = None,
            }
        }
        self.moved = Some(moved);
        Ok(())
    }

    /// One change evaluated by the workers.
    fn round(&mut self, gone: &Facts, come: &Facts) -> Result<(), Not> {
        let strata = self.prog.strata as u64;
        let w = self.warm.as_mut().expect("a warm world");
        let mut sets = self.sets.lock().unwrap();
        let workers = sets.len();
        let (shards, at) = match w.shards.take().filter(|s| s.1 < CHANGES) {
            Some(s) => s,
            None => {
                w.base = since(std::mem::take(&mut w.base), std::mem::take(&mut w.since));
                let Some(prog) = Arc::get_mut(&mut self.prog) else { return Err(Not::Taken([gone.clone(), come.clone()])) };
                prog.taken_back();
                let shards = eval::shards(prog, workers);
                eval::rebuild(prog, &sets, &shards, time(strata, 0, 0), &[]);
                (shards, 0)
            }
        };
        let prog = Arc::clone(&self.prog);
        prog.spent.store(0, Relaxed);
        let of: Vec<_> = std::mem::take(&mut *sets).into_iter().zip(std::mem::take(&mut w.held)).zip(dealt(&prog, workers, gone, come)).map(|((s, h), c)| Mutex::new(Some((s, h, c)))).collect();
        let (back, left) = run(&prog, &shards, at, of);
        if let Some(why) = left {
            return Err(Not::Whole(why));
        }
        (*sets, w.held) = back.into_iter().unzip();
        let holes = prog.hole.is_some_and(|h| sets.iter().any(|sh| sh[h].n > sh[h].dead_n));
        if holes {
            return Err(Not::Whole("the change made unknowns".into()));
        }
        if super::cut_by_wall(&prog) || prog.budget > 0 && prog.spent.load(Relaxed) >= prog.budget {
            return Err(Not::Whole("the change met a wall".into()));
        }
        w.shards = Some((shards, at + 1));
        Ok(())
    }
}

/// Whether `rel` holds the cells of the aggregates, or the members of the lattices, as facts.
pub(super) fn is_cell(rel: &str) -> bool {
    super::wfs::CELLS[..super::wfs::NOW].iter().any(|c| c.0 == rel)
}

/// The cells of the world `w` walks, as facts: each relation of them with its rows.
pub(super) fn cells_whole(prog: &Program, w: &mut super::why::Why) -> Vec<Vec<u64>> {
    let asked = super::why::asked(prog, w.sets());
    let now = w.cells(false, &asked);
    now.into_iter().chain(w.lattice_members()).chain([Vec::new()]).collect()
}

/// Whether the cells a world's rules read as facts are those of the world as they leave it, so that after a change they
/// are read off what it holds: no cell rests on them.
pub(super) fn cells_apart(prog: &Program) -> bool {
    let of: Option<Vec<usize>> = super::wfs::CELLS[..super::wfs::NOW].iter().map(|(n, a)| prog.rel_ix.get(&(n.to_string(), *a)).copied()).collect();
    let Some(of) = of else { return false };
    // (a recursive lattice's members are its history, a front's what was dominated on the way)
    if prog.unsaid || !prog.doms.is_empty() || delta::histories(prog).next().is_some() || prog.rels.iter().any(|r| r.name.contains("@next[")) || prog.rules.iter().any(|r| of.contains(&r.head.rel)) {
        return false;
    }
    let gate = delta::Gate::new(prog, false);
    let on = gate.reach(&of);
    let folds = |r: &super::plan::Rule| r.body.iter().any(|b| matches!(b, B::Agg(..)));
    let reads = |r: &super::plan::Rule| r.body.iter().any(|b| matches!(b, B::Pos(a) | B::Neg(a) if on[a.rel]));
    !(prog.rules.iter().any(|r| folds(r) && reads(r)) || prog.aggs.iter().any(|a| on[a.of] || on[a.into]) || prog.thrs.iter().any(|t| on[t.of] || on[t.cnt]) || prog.rels.iter().zip(&on).any(|(r, &on)| on && r.lat.is_some()) || gate.blocked(&of, &of).is_some() || prog.derived_by.is_some())
}

/// Whether the cells the world was given (`gave`) are the ones `sets` hold.
pub(super) fn cells_given(prog: &Program, sets: &[Vec<Set>], rounds: &Rounds, gave: &Facts) -> bool {
    let sorted = |rows: &[u64], a: usize| {
        let mut v: Vec<Vec<u64>> = rows.chunks(a).map(<[u64]>::to_vec).collect();
        v.sort();
        v.dedup();
        v
    };
    let shards = Shard::of(sets);
    let now = cells_whole(prog, &mut super::why::Why::new(prog, &shards, None).ranked(rounds.clone()));
    super::wfs::CELLS.iter().zip(now).all(|((n, a), now)| {
        let given: Vec<u64> = gave.iter().filter(|f| f.0 == *n).flat_map(|f| f.2.iter().copied()).collect();
        let same = sorted(&now, *a) == sorted(&given, *a);
        if !same && eval::trace() {
            eprintln!("{n}: {} rows given, {} held", given.len() / a, now.len() / a);
        }
        same
    })
}

/// The change dealt to the workers: each fact out marked by one of them, each come given by one.
fn dealt(prog: &Program, workers: usize, gone: &Facts, come: &Facts) -> Vec<Change> {
    let mut by: Vec<Change> = vec![Default::default(); workers];
    for (k, side) in [gone, come].into_iter().enumerate() {
        for (n, a, rows) in side {
            let rel = prog.rel_ix[&(n.clone(), *a)];
            let m = rows.len().checked_div(*a).unwrap_or(1);
            let per = m.div_ceil(workers).max(1);
            for (i, c) in by.iter_mut().enumerate() {
                let (x, y) = ((i * per).min(m), ((i + 1) * per).min(m));
                if x < y {
                    c[k].push((rel, rows[x * a..y * a].to_vec()));
                }
            }
        }
    }
    by
}

type Given = Mutex<Option<(Vec<Set>, resume::Held, Change)>>;
type Back = Vec<(Vec<Set>, resume::Held)>;

/// Change `at + 1` evaluated by the workers over their sets; why it left what no change says, where it did.
fn run(prog: &Arc<Program>, shards: &Shards, at: u64, of: Vec<Given>) -> (Back, Option<String>) {
    let workers = of.len();
    let (of, back) = (Arc::new(of), Arc::new(Mutex::new(Vec::new())));
    let unsaid = Arc::new(Mutex::new(None::<String>));
    let left_off = LeftOff::default();
    let (prog2, shards2, back2, unsaid2) = (Arc::clone(prog), Arc::clone(shards), Arc::clone(&back), Arc::clone(&unsaid));
    let guards = timely::execute(timely::Config::process(workers), move |w| {
        let _mine = LeftOff(Arc::clone(&left_off.0));
        let me = w.index();
        let (sets, held, [gone, adds]) = of[me].lock().unwrap().take().expect("each worker's own");
        let (prog, shards, back, unsaid) = (Arc::clone(&prog2), Arc::clone(&shards2), Arc::clone(&back2), Arc::clone(&unsaid2));
        w.dataflow::<u64, _, _>(move |scope| {
            let (handle, stream) = scope.feedback::<Vec<Msg>>(1);
            let sc = scope;
            stream
                .unary_frontier::<CapacityContainerBuilder<Vec<Msg>>, _, _, _>(Exchange::new(|m: &Msg| m.to as u64), "rofl", move |cap0, info| {
                    let act = sc.activator_for(info.address.clone());
                    let end = eval::PHASES * prog.strata as u64;
                    let mut wk = Pump::new(Worker::new(me, workers, prog, shards));
                    wk.cx.threads = workers;
                    wk.cx.sets = sets;
                    wk.cx.epoch = at;
                    (wk.cx.founded, wk.cx.folded, wk.cx.counts) = (held.founded, held.folded, held.counts);
                    let mut layer: Option<Capability<u64>> = Some(cap0);
                    let (mut gone, mut adds) = (Some(gone), Some(adds));
                    move |(input, frontier), output| {
                        input.for_each(|cap, data| wk.came(cap, data));
                        loop {
                            let f = frontier.frontier().first().copied().unwrap_or(u64::MAX);
                            if let Went::Later = wk.rounds(f, output) {
                                act.activate();
                                break;
                            }
                            let Some(c) = layer.as_mut().filter(|c| f >= *c.time()) else { break };
                            let t = *c.time();
                            if let Some(gone) = gone.take() {
                                let e = at + 1;
                                wk.load_epoch(e, &gone);
                                let c2 = c.delayed(&(e << 56));
                                wk.flush(&c2, output);
                                c.downgrade(&((e << 56) | time(1, 0, 0)));
                                continue;
                            }
                            if stratum_of(t) < end {
                                let more = wk.epoch_pass(t, &mut adds);
                                let c2 = c.clone();
                                wk.flush(&c2, output);
                                if more {
                                    act.activate();
                                    break;
                                }
                                c.downgrade(&(t + time(1, 0, 0)));
                                continue;
                            }
                            debug_assert_eq!(epoch_of(t), at + 1);
                            let p = Arc::clone(&wk.prog);
                            wk.cx.prune_witnesses(&p);
                            if !wk.cx.next_holes.is_empty() || !wk.unknown_now().is_empty() || !wk.settle_wd(None, 0).is_empty() {
                                *unsaid.lock().unwrap() = Some("the change made unknowns".into());
                            }
                            let cx = &mut wk.cx;
                            let held = resume::Held { founded: std::mem::take(&mut cx.founded), folded: std::mem::take(&mut cx.folded), counts: std::mem::take(&mut cx.counts), ..Default::default() };
                            back.lock().unwrap().push((me, std::mem::take(&mut cx.sets), held));
                            layer = None;
                            break;
                        }
                    }
                })
                .connect_loop(handle);
        });
        while w.has_dataflows() {
            if left_off.0.load(Relaxed) || super::QUIT.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
                std::panic::resume_unwind(Box::new("another worker of the world left off"));
            }
            w.step_or_park(Some(std::time::Duration::from_millis(50)));
        }
    })
    .unwrap();
    if guards.join().iter().any(Result::is_err) {
        std::panic::resume_unwind(Box::new("a worker of the world left off"));
    }
    let mut back = std::mem::take(&mut *back.lock().unwrap());
    back.sort_by_key(|b| b.0);
    let unsaid = unsaid.lock().unwrap().take();
    (back.into_iter().map(|(_, s, h)| (s, h)).collect(), unsaid)
}

/// How many rows each worker's set of each relation holds, and which of them are gone.
pub(super) type Stood = Vec<Vec<(usize, Vec<u64>)>>;

pub(super) fn stood(sets: &[Vec<Set>]) -> Stood {
    sets.iter().map(|sh| sh.iter().map(|s| (s.n, s.dead_words().to_vec())).collect()).collect()
}

/// `moved`, of a world taken on by other rules: a relation this program is the first to name is not told row by row, for
/// what was given of it stood before.
pub(super) fn moved_on(prog: &Program, was: &[Vec<(usize, Vec<u64>)>], sets: &[Vec<Set>]) -> Moved {
    let named = was.iter().map(Vec::len).min().unwrap_or(0);
    let mut out = Moved { ruled: true, ..moved(prog, was, sets) };
    out.whole.extend(named..prog.rels.len());
    out
}

/// What each relation lost and gained against `was`.
fn moved(prog: &Program, was: &[Vec<(usize, Vec<u64>)>], sets: &[Vec<Set>]) -> Moved {
    let mut out = Moved::default();
    let none = (0, Vec::new());
    for (r, rel) in prog.rels.iter().enumerate() {
        let (mut gone, mut come): (Vec<Vec<u64>>, crate::mesh::HashSet<Vec<u64>>) = Default::default();
        for (sh, was) in sets.iter().zip(was) {
            let (set, (n, dead)) = (&sh[r], was.get(r).unwrap_or(&none));
            let row = |i: usize| if set.w == 0 { Vec::new() } else { set.row(i).to_vec() };
            for (at, now) in set.dead_words().iter().enumerate() {
                let mut new = now & !dead.get(at).copied().unwrap_or(0);
                while new != 0 {
                    let i = at * 64 + new.trailing_zeros() as usize;
                    new &= new - 1;
                    if i < *n {
                        gone.push(row(i));
                    }
                }
            }
            come.extend((*n..set.n).filter(|&i| !set.dead(i)).map(row));
        }
        // (a fact taken out and given again is held as it was)
        gone.retain(|r| !come.remove(r));
        if gone.is_empty() && come.is_empty() {
            continue;
        }
        if rel.lat.is_some() || rel.open {
            out.whole.push(r);
        }
        out.whole.extend(prog.trees.iter().filter(|t| t.of == r).map(|t| t.rel));
        out.rels.push((r, [gone, come.into_iter().collect()]));
    }
    out
}

/// The facts come since `was` put in the index a why finds them by.
fn came(was: &[Vec<(usize, Vec<u64>)>], sets: &[Vec<Set>], ix: &mut super::why::At) {
    for (w, (sh, was)) in sets.iter().zip(was).enumerate() {
        for (r, (set, (n, _))) in sh.iter().zip(was).enumerate() {
            for i in (*n..set.n).filter(|&i| !set.dead(i)) {
                ix.came(eval::fid(r, if set.w == 0 { &[] } else { set.row(i) }), (w as u32, r as u32, i as u32));
            }
        }
    }
}

/// A relation declared a function or a tree that what came breaks.
fn broken(prog: &Program, sets: &[Vec<Set>], moved: &Moved) -> Option<usize> {
    let ps = world::PROMISES.get()?;
    moved.rels.iter().filter(|(_, [_, come])| !come.is_empty()).map(|(r, [_, come])| (*r, come)).find_map(|(r, come)| {
        let rel = &prog.rels[r];
        let p = ps.iter().find(|p| p.of(&rel.name, rel.arity))?;
        let held = || sets.iter().flat_map(|sh| sh[r].held());
        if p.tree {
            let rows: Vec<u64> = held().flatten().copied().collect();
            return world::broken(&[(rel.name.as_str(), rel.arity, &rows)]).map(|_| r);
        }
        let of = |row: &[u64], at: &[usize]| at.iter().map(|&i| row[i]).collect::<Vec<u64>>();
        let mut by: crate::mesh::HashMap<Vec<u64>, Vec<u64>> = Default::default();
        let two = come.iter().any(|row| {
            let v = of(row, &p.to);
            *by.entry(of(row, &p.key)).or_insert_with(|| v.clone()) != v
        });
        (two || held().any(|row| by.get(&of(row, &p.key)).is_some_and(|v| *v != of(row, &p.to)))).then_some(r)
    })
}

impl Held {
    /// The rows relation `r` holds, one after another, and how many: in the sets, or a closure walked off its tree.
    pub(super) fn rows_held(&self, sets: &[Vec<Set>], r: usize) -> (usize, Vec<u64>) {
        self.rows_among(sets, r, None)
    }

    pub(super) fn rows_among(&self, sets: &[Vec<Set>], r: usize, of: Option<&super::ask::Wanted>) -> (usize, Vec<u64>) {
        if let Some(t) = self.prog.trees.iter().position(|d| d.rel == r) {
            let mut rows = Vec::new();
            self.prog.closure(t, &Shard::of(sets)).each(None, None, None, |p, d| rows.extend([p, d]));
            return (rows.len() / 2, rows);
        }
        super::ask::held_in(sets, r, self.prog.rels[r].open, of)
    }

    /// What the last change it took itself moved of the relation `rel`, in its book or in any: each book with the rows
    /// gone and come, as terms of `h`; None where that is not told apart.
    pub fn moved_of(&self, h: &mut crate::term::Heap, rel: &str, book: Option<&str>) -> Option<Vec<(String, [Vec<Vec<crate::term::Term>>; 2])>> {
        let m = self.moved.as_ref()?;
        let mut out = Vec::new();
        for (r, b) in self.told(rel, book)? {
            if m.whole.contains(&r) {
                return None;
            }
            if let Some((_, moved)) = m.rels.iter().find(|m| m.0 == r) {
                out.push((b, [0, 1].map(|k| moved[k].iter().map(|row| terms(h, row)).collect())));
            }
        }
        Some(out)
    }

    /// The rows of the relation `rel`, in its book or in any, as terms of `h`; None where they are not told row by row.
    pub fn rows_of(&self, h: &mut crate::term::Heap, rel: &str, book: Option<&str>) -> Option<Vec<(String, Vec<Vec<crate::term::Term>>)>> {
        self.warm.as_ref()?;
        let sets = self.sets.lock().unwrap();
        self.told(rel, book)?.into_iter().map(|(r, b)| {
            let (n, rows) = self.rows_held(&sets, r);
            Some((b, if self.prog.rels[r].arity == 0 { vec![Vec::new(); n] } else { rows.chunks(self.prog.rels[r].arity).map(|row| terms(h, row)).collect() }))
        }).collect()
    }

    /// Whether it tells what the last change moved, and whether it took that change itself.
    pub fn moves(&self) -> Option<bool> {
        self.moved.as_ref().map(|m| !m.ruled)
    }

    /// Whether the world holds a relation `rel`.
    pub fn holds(&self, rel: &str, book: Option<&str>) -> bool {
        self.of(rel, book).next().is_some()
    }

    fn of<'a>(&'a self, rel: &'a str, book: Option<&'a str>) -> impl Iterator<Item = (usize, &'a str)> {
        self.prog.rels.iter().enumerate().map(|(r, x)| (r, val::book_of(&x.name))).filter(move |(_, (n, b))| *n == rel && book.is_none_or(|k| k == *b)).map(|(r, (_, b))| (r, b))
    }

    /// The relation `rel` in each book asked, where every one is held row by row.
    fn told(&self, rel: &str, book: Option<&str>) -> Option<Vec<(usize, String)>> {
        let apart = |r: usize| {
            let x = &self.prog.rels[r];
            x.lat.is_none() && x.tree.is_none() && !x.open && x.thr.is_none()
        };
        let of: Vec<_> = self.of(rel, book).map(|(r, b)| apart(r).then(|| (r, b.to_string()))).collect::<Option<_>>()?;
        (!of.is_empty() && !self.outside(rel) && self.prog.withdrawn.read().unwrap().is_empty()).then_some(of)
    }

    /// The marks an explanation reads in the session, put there without its rows.
    pub fn marks(&self, s: &mut crate::session::Session) {
        super::whynot::marks(s, &self.prog);
        s.eval.store.dirty = false;
    }
}

fn terms(h: &mut crate::term::Heap, row: &[u64]) -> Vec<crate::term::Term> {
    row.iter().map(|&v| super::whynot::term_in(h, v)).collect()
}
