//! THE PORT'S SURFACE: five verbs and a tick, each one shaped by a measurement.
//!
//! `docs/port-surface.md` derives this from five numbers, and the point of
//! deriving it before writing it was that a surface designed without them hides
//! exactly what a caller needs to see. What each number bought:
//!
//! 1. A QUESTION'S COST IS A PROPERTY OF THE QUESTION. Over a 128-file world of
//!    5 676 864 facts: a bound key 5.5 ms, a bound prefix 8.6 ms, a scan 72 ms,
//!    and the largest relation — 1 093 150 rows — 12 469 ms. Three orders of
//!    magnitude behind one verb is a trap, so [`Answer`] carries what the ask
//!    COST and whether it probed an index or walked the relation. A caller who
//!    reads `probed: false` next to `scanned: 1093150` knows why they waited.
//!
//! 2. STARTING IS 383 ms AND FORKING IS 3 ms. So [`Session::fork`] is on the
//!    surface rather than in the host: a unit of work is a fork of a built
//!    core, and that has to be the obvious path rather than an optimisation a
//!    caller discovers after paying 128x for it.
//!
//! 3. A VOLUME MAY BE LIFTED AT A TICK BOUNDARY AND NOWHERE ELSE, because
//!    `Assumption` freezes what `not p` is judged against for a whole round.
//!    This surface honours that BY CONSTRUCTION rather than by a guard: there
//!    is no way to reach the middle of a round from here — [`Session::evaluate`]
//!    is one call that either reaches the fixpoint or halts at a wall — and
//!    [`Session::assert`] only marks the store dirty, so the facts it adds are
//!    first judged by the NEXT whole evaluation. A caller cannot ask a
//!    negation to be answered against two different worlds, because there is
//!    no verb that would let them.
//!
//! 4. EXHAUSTION IS A FACT, not an error. A wall emits a `hole` into the store,
//!    so the unfinished part names itself. [`Session::evaluate`] therefore
//!    returns the answer AND the margin, and reserves `Err` for a defect.
//!
//! 5. ROWS ARE NOT FACTS AND THE WALL IS COUNTED IN ROWS — measured at 0.507
//!    rows per fact on the JS model. So every field below that reports a margin
//!    says which unit it is in, in its name. The category error has been made
//!    here once already.
//!
//! What is deliberately NOT here: any way to mutate the world mid-evaluation,
//! and any query that hides whether it probed or scanned.

use std::collections::{HashMap, HashSet};

use crate::describe;
use crate::engine::{Eval, Halt, Mode, Outcome, TickOutcome, WhynotBounds, WhynotFile, EXPLAIN_WHYNOT_BOUNDS};
use crate::reflect::{self, bootstrap_kernel, is_kernel_ledger, Vocab};
use crate::rofl_parse::{self, Book, Tense};
use crate::store::{fact_key, FactId, Store, F_BASE, F_TICK};
use crate::term::{Heap, Subst, Sym, Term, TermK};

/// A file of the nodes a text names, in a world that cut a book: the sum of its lines and the lemmas they gave.
#[derive(Clone, Debug, Default)]
pub struct Part {
    pub file: String,
    pub sum: u64,
    pub lemmas: Vec<FactId>,
}

impl Part {
    pub fn sum_of(text: &str) -> u64 {
        let mut s = crate::arena::Sum::default();
        s.add(text.as_bytes());
        s.value()
    }

    /// The files of the nodes `text` names, each with the sum of its lines; their lemmas are not yet known.
    pub fn of_text(text: &str) -> Vec<Part> {
        if crate::engine::volumes::first_file(text).is_none() {
            return Vec::new();
        }
        crate::engine::volumes::cut(&[text]).files.into_iter().map(|(file, t)| Part { sum: Part::sum_of(&t.text()), file, lemmas: Vec::new() }).collect()
    }
}

/// The steps every evaluation of this process took, its rounds included: what `rofl load` says as `cost:`.
pub static STEPS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// A world. Built once with [`Session::open`], then forked per unit of work.
pub struct Session {
    pub eval: Eval,
    /// Witness references the seed named but did not carry. Not an error — the
    /// harness has warned rather than failed on these since the corpus was
    /// first green — but a caller handed a snapshot should be able to see it.
    pub dangling: usize,
    /// The questions asked so far: a hole a question writes is `$q(N)`, the
    /// reference's `qn` (src/api.ts `query`).
    pub asks: i64,
    /// The profile of the first evaluation was written (`profile_wants`): it is written once.
    pub profiled: bool,
    /// What the rounds after an evaluation loaded (a scanner's facts, an adapter's answers), copied here when it is
    /// Some: an engine that evaluates elsewhere loads it there.
    pub captured: Option<Captured>,
    /// the volumes this world was opened from, the whole one first and the one it was opened from last
    pub kept: crate::volume::Chain,
    /// where wants go when the caller does not wait for them (`rofl serve`, src/adapter.rs `Post`); none, and an
    /// evaluation waits for every answer
    pub post: Option<crate::adapter::Post>,
    /// The wants sent to each capability since the evaluation began, against its `max_wants`, and whether one was held
    /// for being over it
    pub sent: (std::collections::HashMap<String, i64>, bool),
    /// What its ticks began with, by key: the facts it was given, in any of them, and those the last one staged.
    pub ticked: Ticked,
    /// It is being rebuilt from a journal: what the outside answered is told by it, and nothing is asked again.
    pub retold: bool,
}

#[derive(Clone, Default)]
pub struct Ticked {
    given: std::collections::BTreeSet<String>,
    staged: std::collections::BTreeSet<String>,
}

impl Ticked {
    /// The tick that held `now` went on to one that begins with `staged`.
    fn went(&mut self, now: &std::collections::BTreeSet<String>, staged: std::collections::BTreeSet<String>) {
        self.given.extend(now.difference(&self.staged).cloned());
        self.staged = staged;
    }
}

/// What [`Session::retract_delta`] did: the cells brought to their new state,
/// or why the world is evaluated again instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Retraction {
    Delta(crate::engine::Delta),
    Full(String),
}

/// What a round loads, as an evaluation of its own takes it: the text, and beside it the files of the scans that say whose
/// each of their facts is.
#[derive(Default)]
pub struct Captured {
    pub text: String,
    pub files: Vec<String>,
}

/// What is loaded while `captured` is set is only written down, for an evaluation of its own to load (mesh's rounds of
/// requests: the scans' facts went into this store and were loaded again by the next round).
pub static CAPTURE_ONLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What [`Session::assert_delta`] and [`Session::load_delta`] did: the world brought to its new state, or why it
/// is evaluated again instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Addition {
    Delta(crate::engine::AddDelta),
    Full(String),
}

/// Why an addition of rules is evaluated again when a declared tree's closure is declared, dropped or answered another way.
const TREES_MOVED: &str = "a closure answered from its tree is declared, dropped or answered another way";

/// What [`Session::evaluate`] answers. Measurement 4: the answer AND the margin.
pub struct Evaluated {
    /// A wall was hit and a `hole` names the unfinished part in the store.
    pub partial: bool,
    /// Facts waiting for the next tick boundary.
    pub staged: usize,
    /// Steps spent. Compare against the budget to read the remaining margin.
    pub steps: i64,
    /// The high-water mark of the join accumulator, IN ROWS (measurement 5),
    /// against `space`, which is also in rows.
    pub peak_rows: i64,
    pub space: i64,
}

/// `excise` under a cone that left rules out: what the fact supports through those rules is not in the world.
pub const EXCISE_UNDER_ASKS: &str = "excise is not answered under asks: the rules the cone leaves out would lose what the fact supports too; drop the asks";

pub struct Answer {
    /// Variable names in the order they first appear in the query. `_` is
    /// dropped by the parser into a fresh name, so a wildcard is a column too.
    pub vars: Vec<String>,
    /// One row per match: the bindings, canonically rendered, in `vars` order.
    pub rows: Vec<Vec<String>>,
    /// The whole matched fact, in `canonicalState`'s key form. A caller that
    /// wants the fact rather than the bindings has it without a second ask.
    pub keys: Vec<String>,
    /// Candidates the store handed back before filtering. THIS is the number
    /// that separates the three orders of magnitude, not `rows.len()`.
    pub scanned: usize,
    /// True when the store served an index, false when it declined and the
    /// relation was walked. A caller tuning a question watches this flip.
    pub probed: bool,
    pub micros: u128,
    /// The answers that are shrugs (docs/aggregates.md, "Shrugs, as built"):
    /// the bindings each names, `_` where it does not know, in `vars` order,
    /// and its line (`Eval::shrug_line`).
    pub shrugs: Vec<(Vec<String>, String)>,
    /// The rows may be short of an answer: the evaluation was cut, or an
    /// answer unfolded at a call was left unknown and no shrug row names it
    /// (src/api.ts `query`).
    pub partial: bool,
    /// Why this answer is partial, where it is not the world that was cut.
    pub short: Option<Short>,
}

/// What left one answer short, the world it was asked of being whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Short {
    /// The question met a wall of its own.
    Wall(crate::wn::AskWall),
    /// What it read that is not known, and nothing says why.
    Unknown(Vec<String>),
    /// The ticks before this one, which kept no rows of it, and why they are not evaluated again.
    PastTicks(u32, String),
}

impl Short {
    /// It in a sentence, as `rofl ask` and a notebook say it.
    pub fn said(&self) -> String {
        use crate::wn::AskWall;
        match self {
            Short::Wall(AskWall::Depth) => format!("the question went {} calls deep into rules answered on demand and stopped there; no flag moves that wall, a question with more of its arguments given goes less deep", crate::engine::MAX_DEPTH),
            Short::Wall(AskWall::Rows) => "the question met the row wall that --space set; a larger --space goes further while memory holds".into(),
            Short::Wall(AskWall::Steps) => "the question spent the step budget that --budget set; a larger one goes further".into(),
            Short::Unknown(read) => format!("it reads what is not known: {}", read.join(", ")),
            Short::PastTicks(at, why) => format!("the rows of this relation written in the ticks before {at}, or for a fact they staged into it, are not told: {why}"),
        }
    }
}

/// A question as `ask` reads it: the literal's relation, book and arguments, and the bindings its answer is read by.
struct Question<'a> {
    query: &'a str,
    rel: Sym,
    persp: Sym,
    persp_opt: Option<Sym>,
    args: Vec<Term>,
    b: Bindings,
}

/// The bound positions and the variables of a question, the variables in order of first appearance. A variable seen
/// twice is not a second column, it is a constraint: `same` records the positions it must equal.
struct Bindings {
    vars: Vec<String>,
    pos: Vec<usize>,
    vals: Vec<Term>,
    col: Vec<usize>,
    same: Vec<(usize, usize)>,
    /// A variable stands inside a term, `u(f(X))`: the rows are matched whole, and `col` and `same` say nothing.
    inside: bool,
}

impl Bindings {
    fn of(h: &Heap, args: &[Term]) -> Bindings {
        let mut b = Bindings { vars: Vec::new(), pos: Vec::new(), vals: Vec::new(), col: Vec::new(), same: Vec::new(), inside: false };
        b.inside = args.iter().any(|a| matches!(a.kind(), TermK::Func(_)) && !h.is_ground(*a));
        if b.inside {
            let mut syms = Vec::new();
            args.iter().for_each(|a| h.vars_of(*a, &mut syms));
            b.vars = syms.iter().map(|s| h.name(*s).to_string()).collect();
            (b.pos, b.vals) = args.iter().enumerate().filter(|(_, a)| h.is_ground(**a)).map(|(i, a)| (i, *a)).unzip();
            return b;
        }
        for (i, a) in args.iter().enumerate() {
            match a.kind() {
                TermK::Var(s) => {
                    let n = h.name(s).to_string();
                    match b.vars.iter().position(|v| *v == n) {
                        Some(j) => b.same.push((b.col[j], i)),
                        None => {
                            b.vars.push(n);
                            b.col.push(i);
                        }
                    }
                }
                _ => {
                    b.pos.push(i);
                    b.vals.push(*a);
                }
            }
        }
        b
    }

    /// Whether a row is an answer: of the question's arity, with its bound values, and its repeated variables equal.
    fn fits(&self, fa: &[Term], arity: usize) -> bool {
        fa.len() == arity && self.pos.iter().zip(&self.vals).all(|(&i, v)| fa[i] == *v) && self.same.iter().all(|&(a, b)| fa[a] == fa[b])
    }
}

/// The rows an answer found, their keys, and the candidates read to find them.
struct Found {
    rows: Vec<Vec<String>>,
    keys: Vec<String>,
    scanned: usize,
    probed: bool,
}

impl Session {
    /// Build a core from a snapshot. Expensive — 383 ms for the 20 630-fact
    /// packs — and meant to happen once per process. Fork it after that.
    pub fn open(seed_json: &str, budget: i64) -> Result<Session, String> {
        let mut l = crate::load(seed_json, budget)?;
        l.eval.store.journal.seeded();
        Ok(Session { eval: l.eval, dangling: l.dangling, asks: 0, profiled: false, captured: None, kept: Default::default(), post: None, sent: Default::default(), ticked: Default::default(), retold: false })
    }

    /// A world from a kept image (`crate::image`): an evaluated world opens evaluated.
    pub fn open_kept(bytes: &[u8], budget: i64) -> Result<Session, String> {
        let mut h = Heap::default();
        let v = Vocab::new(&mut h);
        let mut o = crate::image::open(&mut h, bytes)?;
        bootstrap_kernel(&mut h, &v, &mut o.store);
        let mut eval = Eval::with_answer(h, o.store, budget, Mode::Rounds, false, o.answer);
        eval.store.journal.seeded();
        eval.vclosure_restore();
        eval.stage_kept(o.staged);
        eval.after_open(o.lattices);
        if !eval.store.dirty {
            eval.unknowns_from(o.unknowns)?;
        }
        eval.goes_on_from(o.tick);
        Ok(Session { eval, dangling: o.dangling, asks: 0, profiled: false, captured: None, kept: Default::default(), post: None, sent: Default::default(), ticked: Default::default(), retold: false })
    }

    /// This world as a kept image, which `open_kept` reads back.
    pub fn keep(&mut self) -> Vec<u8> {
        self.eval.settle_provenance();
        crate::image::keep(&self.eval.h, &self.eval.store, &self.eval.staged_kept(), self.eval.safety(), &self.eval.lat.lattices_kept(&self.eval.store), &self.eval.unknowns_kept(), self.eval.mesh_from.as_deref())
    }

    /// This world kept as a volume at `path`, which `open_volume` maps back. It freezes the world, as a fork does.
    pub fn keep_volume(&mut self, path: &str) -> std::io::Result<usize> {
        self.keep_volume_noted(path, "")
    }

    /// `keep_volume` with a note in the volume's header, which `volume::check` reads back without opening the world.
    pub fn keep_volume_noted(&mut self, path: &str, note: &str) -> std::io::Result<usize> {
        self.keep_volume_bounded(path, note, None)
    }

    /// `keep_volume_noted` that never writes more than `bound` bytes: past it nothing is kept and the error is
    /// `arena::TOO_LARGE`. Written under a name of this process's beside `path` and renamed over it, so two
    /// processes keeping the same world never write into one file.
    pub fn keep_volume_bounded(&mut self, path: &str, note: &str, bound: Option<usize>) -> std::io::Result<usize> {
        self.keep_volume_as(path, note, bound, &[])
    }

    /// `keep_volume_bounded`, as an overlay over `chain` when it is given: the volumes this world was opened from
    /// (`kept`), still where they were. What the world made from them is named with what changed since, not written.
    pub fn keep_volume_as(&mut self, path: &str, note: &str, bound: Option<usize>, chain: &[crate::volume::Kept]) -> std::io::Result<usize> {
        let tmp = format!("{path}.{}.part", std::process::id());
        let kept = match chain {
            [] => crate::volume::keep(&tmp, &mut self.eval, note, bound),
            c => crate::volume::keep_over(&tmp, &mut self.eval, note, bound, c),
        };
        match kept {
            Ok(n) => std::fs::rename(&tmp, path).map(|_| n).inspect_err(|_| { let _ = std::fs::remove_file(&tmp); }),
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                Err(e)
            }
        }
    }

    /// The world a volume holds, its facts, names and witnesses read from the file where they lie.
    pub fn open_volume(path: &str, budget: i64) -> Result<Session, String> {
        Session::open_volume_in(path, budget, None)
    }

    /// `open_volume` of one of a world's volumes, which names in the dictionary `dict` they share.
    pub fn open_volume_in(path: &str, budget: i64, dict: Option<std::sync::Arc<crate::dict::Dict>>) -> Result<Session, String> {
        let mut o = crate::volume::open(path)?;
        let evaluated = !o.store.dirty && !o.store.partial_eval;
        let cut_short = !o.store.dirty && o.store.partial_eval;
        o.store.dirty = !evaluated && !cut_short;
        let mut h = o.heap;
        if dict.is_some() {
            h.share(dict);
        }
        let v = Vocab::new(&mut h);
        bootstrap_kernel(&mut h, &v, &mut o.store);
        // (preparing the program clears the rows of the trees the volume brings)
        let vrows = std::mem::take(&mut o.store.vrow_of);
        let mut eval = Eval::with_answer(h, o.store, budget, Mode::Rounds, false, evaluated.then_some(o.answer));
        eval.store.vrow_of = vrows;
        eval.vclosure_restore();
        eval.stage_kept(std::mem::take(&mut o.staged));
        eval.after_open(std::mem::take(&mut o.lattices));
        if !eval.store.dirty {
            eval.unknowns_from(std::mem::take(&mut o.unknowns))?;
        }
        eval.read_notes(&mut o.cut)?;
        eval.read_cut(&mut o.cut)?;
        eval.add.read_stats(&mut o.cut)?;
        eval.vc.read_forests(&mut eval.store, &mut o.cut)?;
        eval.heights_rec = crate::store::Heights::from_raw(o.cut.arena::<u32>()?.to_vec());
        eval.store.born = Some(Vec::new());
        eval.vc.vpublish(&mut eval.store);
        if !o.cut.at_end() {
            return Err(format!("{path}: a volume has bytes after its end"));
        }
        Ok(Session { eval, dangling: 0, asks: 0, profiled: false, captured: None, kept: o.chain, post: None, sent: Default::default(), ticked: Default::default(), retold: false })
    }

    /// AN EMPTY WORLD with the kernel's bootstrap tables and nothing else —
    /// `new Rofl()` on the TypeScript side. This is where `load` starts from,
    /// and it is the reason the port no longer needs a seed to exist: a caller
    /// can now build a world out of `.rofl` text alone.
    pub fn fresh(budget: i64) -> Session {
        let mut h = Heap::default();
        let v = Vocab::new(&mut h);
        let mut store = Store::new();
        bootstrap_kernel(&mut h, &v, &mut store);
        Session { eval: Eval::new(h, store, budget, Mode::Rounds, false), dangling: 0, asks: 0, profiled: false, captured: None, kept: Default::default(), post: None, sent: Default::default(), ticked: Default::default(), retold: false }
    }

    /// A session over an evaluator already made (the kernel's policy, handed to another engine).
    pub fn of_eval(eval: Eval) -> Session {
        Session { eval, dangling: 0, asks: 0, profiled: false, captured: None, kept: Default::default(), post: None, sent: Default::default(), ticked: Default::default(), retold: false }
    }

    /// A world of one's own, as a LAYER over this one. The first fork freezes
    /// what the heap and the store hold into a base that this world and every
    /// fork then share and none of them writes (`Store::freeze`), so a fork
    /// copies no fact, tuple, name or functor: it appends above the base's
    /// ids, and nothing it does is visible to the core or to a sibling.
    pub fn fork(&mut self) -> Session {
        self.eval.settle_provenance();
        self.fork_noted()
    }

    /// `fork`, what is noted of the facts and not written yet left so on both sides.
    pub fn fork_noted(&mut self) -> Session {
        // (a layer small over the one it shares is copied: to put it under would copy the whole of that)
        if !self.eval.store.light() {
            self.eval.h.freeze();
            self.eval.store.freeze(&self.eval.h);
        }
        Session { eval: self.eval.fork(), dangling: self.dangling, asks: self.asks, profiled: self.profiled, captured: None, kept: Default::default(), post: None, sent: Default::default(), ticked: self.ticked.clone(), retold: self.retold }
    }

    /// Add base facts, written as ROFL. What they add is not visible to a
    /// negation until the next whole evaluation (measurement 3): this marks
    /// the store dirty and nothing more, so `not p` is never answered against
    /// a half-loaded world. Returns how many facts were NEW.
    ///
    /// Facts only. A clause with a body is a RULE, and rules arrive with the
    /// packs — accepting one here would let a caller change what the world
    /// means without saying so.
    pub fn assert(&mut self, src: &str) -> Result<usize, String> {
        self.told(crate::journal::Verb::Assert, |s| s.assert_untold(src))
    }

    fn assert_untold(&mut self, src: &str) -> Result<usize, String> {
        let facts = self.parse_facts(src)?;
        let (n, asked, ids) = self.put_facts(&facts);
        if !ids.is_empty() {
            self.eval.store.dirty = true;
        }
        // the rules a world runs are read at prepare: a new ask is only an ask once they are read again
        if asked {
            self.eval.reprepare();
        }
        Ok(n)
    }

    fn parse_facts(&mut self, src: &str) -> Result<Vec<(Sym, Sym, Vec<Term>)>, String> {
        let cs = rofl_parse::parse(&mut self.eval.h, src)?;
        let mut out = Vec::with_capacity(cs.len());
        for c in &cs {
            if !c.body.is_empty() || c.lattice.is_some() {
                return Err(format!("assert takes facts, not rules or declarations: {}", rofl_parse::show(&self.eval.h, c)));
            }
            if c.head.tense != Tense::Now {
                return Err(format!("assert takes facts of the present tense: {}", rofl_parse::show(&self.eval.h, c)));
            }
            let (rel, persp, args) = self.lit_terms(&c.head)?;
            for a in &args {
                if a.is_var() {
                    return Err(format!("a base fact may not carry a variable: {}", rofl_parse::show(&self.eval.h, c)));
                }
            }
            out.push((rel, persp, args));
        }
        Ok(out)
    }

    /// The facts in, as base: how many were new, whether one is an ask, and the facts the world now holds otherwise
    /// than before: the new ones and those that were derived and are base now (their height is a base fact's).
    fn put_facts(&mut self, facts: &[(Sym, Sym, Vec<Term>)]) -> (usize, bool, Vec<FactId>) {
        let (mut asked, mut n) = (false, 0);
        self.eval.store.arrivals = Some(Vec::new());
        for (rel, persp, args) in facts {
            let (_, new) = self.eval.store.put(&self.eval.h, *rel, *persp, args, F_BASE);
            if new {
                n += 1;
                asked |= *rel == self.eval.v.asks || (*rel == self.eval.v.explain_request && self.eval.cone.is_some());
            }
        }
        let mut ids = self.eval.store.arrivals.take().unwrap_or_default();
        self.eval.store.arrivals = Some(Vec::new());
        let mut done = crate::program::Admitted::default();
        for &id in &ids {
            self.eval.store.journal.put(id);
            let rel = self.eval.store.rec(id).rel;
            crate::program::note_given(&mut self.eval, rel, &[id], None, &mut done);
        }
        ids.extend(self.eval.store.arrivals.take().unwrap_or_default());
        (n, asked, ids)
    }

    /// `assert`, bringing an evaluated world to the state a fresh evaluation of it with the facts would hold, without
    /// clearing what it derived (`Eval::add_delta`). A world not evaluated takes the facts as `assert` does, and an
    /// addition the path is not worked out for leaves the world dirty: `Full` says why, the next evaluation answers.
    /// An ask is a new program (the cone of the rules it runs grows), added as `load_delta` adds rules.
    pub fn assert_delta(&mut self, src: &str) -> Result<(usize, Addition), String> {
        self.told(crate::journal::Verb::AssertDelta, |s| s.assert_delta_untold(src))
    }

    fn assert_delta_untold(&mut self, src: &str) -> Result<(usize, Addition), String> {
        let facts = self.parse_facts(src)?;
        if self.eval.store.dirty {
            let n = self.assert(src)?;
            return Ok((n, Addition::Full("the world is not evaluated".into())));
        }
        let (n, a) = self.assert_facts_delta(&facts);
        if let Addition::Full(why) = &a {
            let requests: Vec<Term> = facts.iter().map(|(rel, persp, args)| {
                let f = crate::reflect::fact_term(&mut self.eval.h, &self.eval.v, *rel, *persp, args);
                self.eval.h.mkf_named("assert", &[f])
            }).collect();
            self.evaluated_again(&requests, why);
        }
        Ok((n, a))
    }

    fn assert_facts_delta(&mut self, facts: &[(Sym, Sym, Vec<Term>)]) -> (usize, Addition) {
        let mark = self.eval.prep_mark();
        let (n, asked, ids) = self.put_facts(facts);
        if ids.is_empty() {
            return (0, Addition::Delta(crate::engine::AddDelta::default()));
        }
        let (mut rules, mut called) = (Vec::new(), Vec::new());
        if asked {
            if !self.eval.reprepare_keeping_trees() {
                self.eval.store.dirty = true;
                return (n, Addition::Full(TREES_MOVED.into()));
            }
            let (added, was_called, moves) = self.eval.prep_moves(&mark);
            if !moves.is_empty() {
                self.eval.store.dirty = true;
                return (n, Addition::Full(moves.join("; ")));
            }
            rules = added;
            called = was_called;
        }
        (n, self.added(&ids, &rules, &called))
    }

    /// `load`, bringing an evaluated world to the state a fresh evaluation of the whole program would hold: the
    /// facts it adds and the rules it adds fire over what the world holds (`Eval::add_delta`). A world not evaluated
    /// loads as `load` does; a program the path is not worked out for leaves the world dirty and `Full` says why.
    pub fn load_delta(&mut self, src: &str, who: Option<&str>) -> Result<(usize, Addition), Vec<String>> {
        self.load_delta_given(src, who, &[])
    }

    /// `load_delta`, with `given` put as given facts beside what `src` states: the lemmas of a file (`as_staged`).
    pub fn load_delta_given(&mut self, src: &str, who: Option<&str>, given: &[(Sym, Sym, Vec<Term>)]) -> Result<(usize, Addition), Vec<String>> {
        if let Some(c) = self.captured.as_mut() {
            c.text.push_str(src);
            c.text.push('\n');
            if CAPTURE_ONLY.load(std::sync::atomic::Ordering::Relaxed) {
                return Ok((0, Addition::Full("captured for the next evaluation".into())));
            }
        }
        self.told(crate::journal::Verb::LoadDelta, |s| s.load_delta_untold(src, who, given))
    }

    fn load_delta_untold(&mut self, src: &str, who: Option<&str>, given: &[(Sym, Sym, Vec<Term>)]) -> Result<(usize, Addition), Vec<String>> {
        if self.eval.store.dirty {
            let n = self.load(src, who)?;
            return Ok((n, Addition::Full("the world is not evaluated".into())));
        }
        let mark = self.eval.prep_mark();
        self.eval.store.arrivals = Some(Vec::new());
        let r = crate::program::load_program(&mut self.eval, src, who);
        for (rel, persp, args) in given {
            self.eval.store.put(&self.eval.h, *rel, *persp, args, F_BASE);
        }
        let ids = self.eval.store.arrivals.take().unwrap_or_default();
        if !r.ok {
            return Err(r.diagnostics);
        }
        let a = self.loaded_delta(mark, ids.clone());
        if let Addition::Full(why) = &a {
            // the request names what the program brought: each rule by its id, each fact of its own books
            let mut requests = Vec::new();
            for &f in &ids {
                let (rel, persp) = (self.eval.store.rec(f).rel, self.eval.store.rec(f).persp);
                if rel == self.eval.v.rule || rel == self.eval.v.dominance {
                    let rid = self.eval.store.args(f)[0];
                    requests.push(self.eval.h.mkf_named("rule", &[rid]));
                } else if !self.eval.v.is_reserved(rel) && !is_kernel_ledger(&self.eval.h, persp) {
                    let t = self.fact_term(f);
                    requests.push(self.eval.h.mkf_named("assert", &[t]));
                }
            }
            self.evaluated_again(&requests, why);
        }
        Ok((r.admitted, a))
    }

    fn loaded_delta(&mut self, mark: crate::engine::PrepMark, mut ids: Vec<FactId>) -> Addition {
        self.eval.store.dirty = false;
        if !self.eval.reprepare_keeping_trees() {
            self.eval.store.dirty = true;
            return Addition::Full(TREES_MOVED.into());
        }
        ids.retain(|i| self.eval.store.alive(*i));
        let (rules, called, moves) = self.eval.prep_moves(&mark);
        if !moves.is_empty() {
            self.eval.store.dirty = true;
            return Addition::Full(moves.join("; "));
        }
        if ids.is_empty() && rules.is_empty() {
            return Addition::Delta(crate::engine::AddDelta::default());
        }
        self.added(&ids, &rules, &called)
    }

    /// A TEXT SWAPPED FOR ANOTHER, BY DELTA (a file edited): the base facts `was` gives that `now` does not, out in one
    /// pass, then `now` in (mesh keeps a cut book whole, so its lines are facts like any). Returns the facts out and in; `Ok(Err(why))` where the engine works no delta out and the world, holding `now`,
    /// is left dirty to be evaluated whole.
    pub fn swap_delta(&mut self, was: &str, now: &str) -> Result<Result<(usize, usize), String>, String> {
        let was_ids = self.facts_of(was)?.0;
        let stays: HashSet<FactId> = self.facts_of(now)?.0.into_iter().collect();
        let out: Vec<FactId> = was_ids.into_iter().filter(|f| !stays.contains(f)).collect();
        let taken = self.retract_set_delta(&out);
        match (taken?, self.load_delta_given(now, None, &[])) {
            (_, Err(d)) => Err(d.join("; ")),
            (Err(why), _) | (_, Ok((_, Addition::Full(why)))) => Ok(Err(why)),
            (Ok(_), Ok((n, _))) => Ok(Ok((out.len(), n))),
        }
    }

    /// The facts of `lemmas` this world holds as given.
    pub fn lemma_ids(&self, lemmas: &[(Sym, Sym, Vec<Term>)]) -> Vec<FactId> {
        lemmas.iter().filter_map(|(rel, persp, args)| self.eval.store.get(*rel, *persp, args)).filter(|&f| self.eval.store.alive(f) && self.eval.store.rec(f).base()).collect()
    }

    pub fn facts_of(&mut self, src: &str) -> Result<(Vec<FactId>, String, String), String> {
        let (mut ids, mut rules, mut absent, mut seen) = (Vec::new(), String::new(), String::new(), HashSet::new());
        let mut parts = rofl_parse::Parts::new(src);
        while let Some(cs) = parts.next_part(&mut self.eval.h) {
            for c in &cs? {
                let fact = c.body.is_empty() && c.lattice.is_none() && c.head.tense == Tense::Now && c.head.args.iter().all(|t| self.eval.h.is_ground(*t));
                if !fact {
                    rules.push_str(&rofl_parse::rule_line(&self.eval.h, c));
                    rules.push('\n');
                    continue;
                }
                let id = self.lit_terms(&c.head).ok().and_then(|(r, p, a)| self.eval.store.get(r, p, &a));
                match id.filter(|&f| self.eval.store.alive(f) && self.eval.store.rec(f).base()) {
                    Some(f) => {
                        if seen.insert(f) {
                            ids.push(f);
                        }
                    }
                    None => {
                        absent.push_str(&rofl_parse::show(&self.eval.h, c));
                        absent.push('\n');
                    }
                }
            }
        }
        Ok((ids, rules, absent))
    }

    /// The base facts `ids` taken out in one pass, with what it did (`AddDelta`: what it overdeleted and derived again), or why it
    /// was not worked out (the world left dirty).
    pub fn retract_set_delta(&mut self, ids: &[FactId]) -> Result<Result<crate::engine::AddDelta, String>, String> {
        let before = self.base_alive(ids);
        let r = self.told(crate::journal::Verb::RetractSet, |s| s.retract_set_delta_unjournaled(ids));
        self.journal_gone(&before);
        r
    }

    /// The rules `text` names taken out of a world that is evaluated after: the rows a load wrote for them go, and the
    /// program is prepared again. Their ids.
    pub fn rules_out(&mut self, text: &str) -> Result<Vec<Sym>, String> {
        let (ids, rows) = self.rules_held(text)?;
        self.told(crate::journal::Verb::RetractRules, |s| {
            let mark = s.eval.store.journal.mark();
            s.eval.store.journal.text(mark, text, None);
            s.eval.store.remove_many(&rows);
        });
        self.journal_gone(&rows);
        self.eval.store.dirty = true;
        self.eval.reprepare();
        Ok(ids)
    }

    /// THE RULES `text` NAMES TAKEN OUT, each written as in the program (a rule is a fact of the kernel's book: the
    /// rows a load wrote for it go, and with them every firing of it), by delta where the engine works one out
    /// (`Eval::retract_rules`); else the world is left dirty and `Err` says why. Refused whole, the world untouched,
    /// when the text holds anything but rules or names a rule the world does not hold.
    pub fn retract_rules_delta(&mut self, text: &str) -> Result<Result<crate::engine::AddDelta, String>, String> {
        let (gone, rows) = self.rules_held(text)?;
        let before = rows.clone();
        let r = self.told(crate::journal::Verb::RetractRules, |s| {
            let mark = s.eval.store.journal.mark();
            s.eval.store.journal.text(mark, text, None);
            match s.eval.retract_rules(&gone, &rows) {
                Ok(d) => match s.eval.check_promises_added() {
                    Ok(_) => Ok(Ok(d)),
                    Err(e) => {
                        s.eval.store.dirty = true;
                        Err(crate::describe(&e))
                    }
                },
                Err(why) => Ok(Err(why)),
            }
        });
        self.journal_gone(&before);
        r
    }

    /// Whether `text` is written as a rule (a clause with a body), as `edit`'s `out` tells a rule from a fact.
    pub fn is_rule_text(&mut self, text: &str) -> bool {
        text.contains(":-") && rofl_parse::parse(&mut self.eval.h, text).is_ok_and(|cs| cs.iter().any(|c| !c.body.is_empty()))
    }

    /// The rules `text` names, by id, and the rows of them the store holds; refused when the text holds anything but
    /// rules or names one the world does not hold. Nothing is touched.
    pub fn rules_held(&mut self, text: &str) -> Result<(Vec<Sym>, Vec<FactId>), String> {
        let named = crate::program::rules_named(&mut self.eval, text)?;
        let (kp, rule) = (self.eval.v.kernel_persp, self.eval.v.rule);
        let mut gone = Vec::new();
        let mut rows = Vec::new();
        for (id, rs) in named {
            if !self.eval.store.get(rule, kp, &[Term::atom(id)]).is_some_and(|f| self.eval.store.alive(f) && self.eval.store.rec(f).base()) {
                return Err(format!("no such rule: {} (a rule is named by its clause, as the program writes it up to the names of its variables and its spacing)", text.trim()));
            }
            if gone.contains(&id) {
                continue;
            }
            gone.push(id);
            rows.extend(rs.iter().filter_map(|(rel, args)| self.eval.store.get(*rel, kp, args)).filter(|f| self.eval.store.alive(*f) && self.eval.store.rec(*f).base()));
        }
        rows.sort_unstable();
        rows.dedup();
        Ok((gone, rows))
    }

    fn retract_set_delta_unjournaled(&mut self, ids: &[FactId]) -> Result<Result<crate::engine::AddDelta, String>, String> {
        let r = self.retract_set_inner(ids)?;
        // (on mesh a change not taken by delta was evaluated whole, or left the world dirty itself)
        if false {
            self.eval.store.dirty = true;
        }
        Ok(r)
    }

    /// `retract_set_delta_unjournaled`, and where it refuses before it touched the store, the store left clean.
    fn retract_set_inner(&mut self, ids: &[FactId]) -> Result<Result<crate::engine::AddDelta, String>, String> {
        self.settle()?;
        let facts: Vec<FactId> = {
            let mut seen = HashSet::new();
            ids.iter().copied().filter(|&f| self.eval.store.alive(f) && self.eval.store.rec(f).base() && seen.insert(f)).collect()
        };
        if facts.is_empty() {
            return Ok(Ok(Default::default()));
        }
        if facts.iter().any(|&f| [self.eval.v.asks, self.eval.v.explain_request].contains(&self.eval.store.rec(f).rel)) {
            self.eval.store.dirty = true;
            return Ok(Err("asks names the rules the world runs".into()));
        }
        let doomed = self.doomed_of_set(&facts);
        // a row a rule reads (a mark, an `asserted_by`) goes as a fact of the set, and what rests on it with it
        let read: HashSet<Sym> = doomed.iter().map(|&f| self.eval.store.rec(f).rel).filter(|m| self.eval.rules.iter().any(|r| r.clause.body.iter().any(|b| b.lits_deep().iter().any(|l| l.rel == *m)))).collect();
        let (marks, rows): (Vec<FactId>, Vec<FactId>) = doomed.into_iter().partition(|&f| read.contains(&self.eval.store.rec(f).rel));
        let mut facts = facts;
        facts.extend(marks);
        match self.eval.retract_set(&facts, &rows) {
            Ok(d) => match self.eval.check_promises_added() {
                Ok(_) => Ok(Ok(d)),
                Err(e) => {
                    self.eval.store.dirty = true;
                    Err(crate::describe(&e))
                }
            },
            Err(why) => Ok(Err(why)),
        }
    }

    /// The base facts `ids` taken out one after another, each by the pass `retract` takes one by: the reference a set
    /// taken out in one pass (`retract_set_delta`) is held to. `Full` as there.
    pub fn retract_facts_one_by_one(&mut self, ids: &[FactId]) -> Result<Retraction, String> {
        let before = self.base_alive(ids);
        let r = self.told(crate::journal::Verb::OneByOne, |s| s.retract_facts_one_by_one_unjournaled(ids));
        self.journal_gone(&before);
        r
    }

    fn retract_facts_one_by_one_unjournaled(&mut self, ids: &[FactId]) -> Result<Retraction, String> {
        self.eval.settle_assertions();
        self.settle()?;
        let mut last = Retraction::Delta(Default::default());
        for &id in ids {
            if !self.eval.store.alive(id) || !self.eval.store.rec(id).base() {
                continue;
            }
            let rel = self.eval.store.rec(id).rel;
            if rel == self.eval.v.asks || rel == self.eval.v.explain_request {
                self.eval.store.dirty = true;
                return Ok(Retraction::Full("asks names the rules the world runs".into()));
            }
            let doomed = self.doomed(id);
            // the rest go without a delta, and the world is evaluated again
            match self.retract_one(id, &doomed)? {
                Ok(d) => {
                    if !matches!(last, Retraction::Full(_)) {
                        last = Retraction::Delta(d);
                    }
                }
                Err(why) => {
                    if !matches!(last, Retraction::Full(_)) {
                        last = Retraction::Full(why);
                    }
                }
            }
        }
        Ok(last)
    }

    /// ONE FACT OUT, the way `retract` and an `edit` of one fact take it: the set's pass over the one fact
    /// (`retract_set`), which decides before it takes the fact out whether it holds the delta. Where it does not,
    /// `doomed` goes and the world is left dirty, to be evaluated whole.
    fn retract_one(&mut self, id: FactId, doomed: &[FactId]) -> Result<Result<crate::engine::Delta, String>, String> {
        let r = self.retract_set_inner(&[id])?.map(|d| crate::engine::Delta { set: Some(Box::new(d)), ..Default::default() });
        if r.is_err() && self.eval.store.alive(id) {
            self.eval.store.remove_many(doomed);
            self.eval.store.dirty = true;
        }
        Ok(r)
    }

    fn evaluated_again(&mut self, requests: &[Term], why: &str) {
        let (rel, book) = (self.eval.v.evaluated_again, self.eval.v.kernel_persp);
        for reason in why.split("; ") {
            let r = self.eval.h.string(reason);
            for &q in requests {
                self.eval.store.add(&self.eval.h, rel, book, &[q, r], F_BASE);
            }
        }
    }

    fn added(&mut self, ids: &[FactId], rules: &[Sym], called: &[Sym]) -> Addition {
        match self.eval.add_delta(ids, rules, called) {
            Ok(d) => {
                if self.eval.check_promises_added().is_err() {
                    self.eval.store.dirty = true;
                    return Addition::Full("a declared promise is broken; the evaluation refuses the world".into());
                }
                Addition::Delta(d)
            }
            Err(why) => {
                Addition::Full(why)
            }
        }
    }

    /// LOAD A ROFL PROGRAM — the verb that stops this being an accelerator.
    ///
    /// Until this existed, `open` meant `open(seed)` and the only way into a
    /// Rust world was a snapshot the TypeScript kernel had made, so the port
    /// could not be handed to anyone without handing them the pair.
    ///
    /// `who` is the author. A caller may not spell a `$` principal; the one
    /// way into the kernel's ring is `$kernel_authority` written as the FIRST
    /// clause of the FIRST load, in the file itself, where a reader can see it.
    ///
    /// A refusal returns EVERY diagnostic and leaves the store exactly as it
    /// was — a program with three bad clauses hears about all three and puts
    /// nothing in the world.
    ///
    /// THE RULES ARE RE-PREPARED AFTERWARDS, and that is not a detail: rules
    /// live in the store as reflection facts, and the peeled strata, the body
    /// plans and the demand grouping are all computed from them. A load that
    /// added rules and left `self.rules` alone would evaluate the OLD program
    /// against the NEW facts, silently.
    pub fn load(&mut self, src: &str, who: Option<&str>) -> Result<usize, Vec<String>> {
        self.told(crate::journal::Verb::Load, |s| s.load_untold(src, who))
    }

    /// Texts loaded one after another as `load` loads each, the program prepared once after the last and not after
    /// each: a refusal names the text by its place, and what loaded before it stays, as when they load one by one.
    pub fn load_all(&mut self, srcs: &[&str], who: Option<&str>) -> Result<usize, (usize, Vec<String>)> {
        Ok(self.load_each(srcs, who)?.iter().map(|r| r.admitted).sum())
    }

    /// `load_all`, and of each text what it gave as `facts_of` reads it.
    pub fn load_each(&mut self, srcs: &[&str], who: Option<&str>) -> Result<Vec<crate::program::Loaded>, (usize, Vec<String>)> {
        let mut out = Vec::new();
        for (i, src) in srcs.iter().enumerate() {
            let r = self.told(crate::journal::Verb::Load, |s| crate::program::load_program(&mut s.eval, src, who));
            if !r.ok {
                self.eval.reprepare();
                return Err((i, r.diagnostics));
            }
            out.push(r);
        }
        self.eval.reprepare();
        Ok(out)
    }

    fn load_untold(&mut self, src: &str, who: Option<&str>) -> Result<usize, Vec<String>> {
        let r = crate::program::load_program(&mut self.eval, src, who);
        if !r.ok {
            return Err(r.diagnostics);
        }
        self.eval.reprepare();
        Ok(r.admitted)
    }

    /// THE COMPOSITION FROM BELOW (docs/aggregates.md, "Well-founded worlds
    /// and ticks, as built"): a world evaluated on its own, typically under
    /// `semantics(well_founded)`, hands its answers to this one as base facts
    /// asserted by `below`, and this one aggregates them stratified. What is
    /// fed is what the world below concludes: every live row, in a program's
    /// book, of a relation a rule of its own concludes (a rule this world
    /// also holds, boot's, is not its own), and every `unknown(Atom)` row the
    /// alternating fixpoint wrote. A declaration the kernel reads
    /// (`semantics`, `sealed`, `stratum`) is not an answer and is not fed.
    ///
    /// What the world below has no answer for crosses as a shrug
    /// (docs/aggregates.md, "Shrugs, as built"): each atom it names a shrug,
    /// and every row of each relation it feeds when a wall cut it, is written
    /// here as `hole($below(Rel, Book, Args), left_out_below)`, which this
    /// world carries as what a hole left out. Fed as base, it would read as
    /// false. Refused: a world below that is not evaluated.
    /// Returns how many facts were fed.
    pub fn feed_below(&mut self, below: &mut Session) -> Result<usize, String> {
        let b = &mut below.eval;
        if b.store.dirty {
            return Err("the world below is not evaluated".into());
        }
        let mine: std::collections::HashSet<&str> = self.eval.rules.iter().map(|r| self.eval.h.name(r.id)).collect();
        let declared = [b.v.semantics, b.v.sealed, b.v.stratum];
        let mut fed: std::collections::HashSet<Sym> = b
            .rules
            .iter()
            .filter(|r| !mine.contains(b.h.name(r.id)))
            .map(|r| r.clause.head.rel)
            .filter(|r| !declared.contains(r))
            .collect();
        if brk!("below_drops_unknown" => false; true) {
            fed.insert(b.v.unknown);
        }
        let mut keys: Vec<String> = Vec::new();
        for id in b.store.all_facts() {
            let r = b.store.rec(id);
            if !b.store.alive(id) || !fed.contains(&r.rel) || is_kernel_ledger(&b.h, r.persp) {
                continue;
            }
            keys.push(fact_key(&b.h, r.rel, r.persp, b.store.args(id)));
        }
        keys.sort_by(|x, y| crate::term::cmp_js(x, y));
        // what it has no answer for: an atom a shrug names, or every row of a
        // relation it feeds when a wall cut it
        let mut open: Vec<(Sym, Option<Sym>, Vec<Term>)> = Vec::new();
        if b.store.partial_eval {
            let mut rels: Vec<Sym> = fed.iter().copied().collect();
            rels.sort_by(|x, y| crate::term::cmp_js(b.h.name(*x), b.h.name(*y)));
            open.extend(rels.into_iter().map(|r| (r, None, Vec::new())));
        }
        let (every, inn) = (b.h.intern("every"), b.h.intern("in"));
        for id in b.store.rel_all(&b.h, b.v.shrug) {
            let t = b.store.args(id)[0];
            let (persp, at) = match t.kind() {
                TermK::Func(i) if b.h.fname(i) == inn && b.h.fargs(i).len() == 2 => match b.h.fargs(i)[0].as_atom() {
                    Some(p) => (p, b.h.fargs(i)[1]),
                    None => continue,
                },
                _ => (b.v.main, t),
            };
            let (rel, args) = match at.kind() {
                TermK::Atom(r) => (r, Vec::new()),
                TermK::Func(i) if b.h.fname(i) == every => match b.h.fargs(i)[0].as_atom() {
                    Some(r) if fed.contains(&r) => {
                        open.push((r, None, Vec::new()));
                        continue;
                    }
                    _ => continue,
                },
                TermK::Func(i) => (b.h.fname(i), b.h.fargs(i).to_vec()),
                _ => continue,
            };
            if fed.contains(&rel) && !b.h.name(rel).starts_with('$') {
                open.push((rel, Some(persp), args));
            }
        }
        let text: String = keys.iter().map(|k| format!("{k}.\n")).collect();
        self.load(&text, Some("below")).map_err(|d| format!("what the world below concludes does not load here: {}", d.join("; ")))?;
        let e = &mut self.eval;
        let (mark, cause, any) = (e.h.intern("$below"), e.h.atom("left_out_below"), e.h.atom("$any"));
        for (rel, persp, args) in open {
            let rel = e.h.intern(below.eval.h.name(rel));
            let persp = persp.map(|p| e.h.atom(below.eval.h.name(p))).unwrap_or(any);
            let args = if persp == any { any } else {
                let xs: Vec<Term> = args.iter().map(|a| crate::term::copy_term(&below.eval.h, *a, &mut e.h)).collect();
                e.h.list(&xs)
            };
            let target = e.h.mkf(mark, &[Term::atom(rel), persp, args]);
            e.store.add(&e.h, e.v.hole, e.v.kernel_persp, &[target, cause], crate::store::F_BASE | crate::store::F_FROZEN);
        }
        self.eval.store.dirty = true;
        Ok(keys.len())
    }

    /// Run to fixpoint, or to a wall. `Err` is a defect or a stratification
    /// refusal; a budget or space wall is NOT an error (measurement 4) — it
    /// comes back as `partial` with a `hole` in the store naming what is
    /// unfinished.
    pub fn evaluate(&mut self) -> Result<Evaluated, Halt> {
        self.sent = Default::default();
        let r = self.eval.run();
        let e = self.evaluated(r)?;
        if self.retold { Ok(e) } else { self.rounds(e) }
    }

    /// The rounds after an evaluation that reached its end, whole or resumed.
    fn rounds(&mut self, mut e: Evaluated) -> Result<Evaluated, Halt> {
        // what the world asks to be scanned is scanned, and what it wants of an adapter sent (src/adapter.rs), and what
        // comes back loaded, until it asks for nothing more. The rounds share the evaluation's budget: a recursion
        // through an adapter that never ends meets the wall as a rule that never ends does
        let budget = self.eval.budget;
        let mut spent = self.eval.steps;
        while !e.partial {
            // (what a round took by delta past the budget meets the wall here: a delta is not walled on its own)
            let left = crate::brk!("rounds_budget_each" => budget; budget.saturating_sub(spent));
            if left <= 0 {
                self.eval.store.partial_eval = true;
                e.partial = true;
                break;
            }
            self.eval.budget = left;
            (self.eval.steps, self.eval.added_steps) = (0, 0);
            let n = self.scan_requests().and_then(|n| Ok(n + self.adapter_wants()? + self.profile_wants()?));
            spent = spent.saturating_add(self.eval.steps).saturating_add(self.eval.added_steps);
            if n.as_ref().is_ok_and(|n| *n > 0) && self.eval.store.dirty {
                self.eval.budget = budget.saturating_sub(spent).max(1);
                let r = self.eval.run();
                e = self.evaluated(r)?;
                spent = spent.saturating_add(self.eval.steps);
            }
            self.eval.budget = budget;
            if n.map_err(|m| Halt::Strat(m, String::new()))? == 0 {
                break;
            }
            e.partial |= self.eval.store.partial_eval;
        }
        // a want held over its capability's limit leaves out what its answer would have brought
        if self.sent.1 {
            self.eval.store.partial_eval = true;
            e.partial = true;
        }
        STEPS.fetch_add(spent, std::sync::atomic::Ordering::Relaxed);
        Ok(e)
    }

    fn evaluated(&mut self, r: Result<Outcome, Halt>) -> Result<Evaluated, Halt> {
        let o = match r {
            Ok(o) => o,
            Err(Halt::Budget(_, _)) => {
                // The wall unwinds past `run`'s own exits, so the record is
                // written here: a tick that ran out is exactly the one whose
                // budget a replay must be given.
                self.eval.store.note_eval(self.eval.budget, self.eval.steps, true);
                // a wall judges the promises like any other exit, and a world
                // that breaks one stays dirty
                self.eval.ds.check_promises(&self.eval.h, &self.eval.store, self.eval.par.threads)?;
                // as the reference's run does after either wall: the hole is
                // the answer, and asking again must not pay for the run again
                self.eval.store.dirty = false;
                self.eval.store.partial_eval = true;
                return Ok(Evaluated {
                    partial: true,
                    staged: 0,
                    steps: self.eval.steps,
                    peak_rows: self.eval.peak_rows,
                    space: self.eval.space,
                })
            }
            Err(e) => return Err(e),
        };
        Ok(Evaluated {
            partial: o.partial,
            staged: o.staged,
            steps: self.eval.steps,
            peak_rows: self.eval.peak_rows,
            space: self.eval.space,
        })
    }

    /// The boundary. Staged `@next` facts are installed here, and here is the
    /// only place a volume may be lifted (measurement 3).
    pub fn tick(&mut self) -> Result<TickOutcome, Halt> {
        // (on mesh a tick is the world run for one tick more, as `rofl load --ticks` runs it; one that stages nothing
        // does not advance)
        if self.eval.store.dirty || self.eval.held.is_none() {
            self.evaluate()?;
        }
        // (a tick goes on from the one reached, with what was told since: one tick more of mesh's)
        let st = &self.eval.store;
        let now: std::collections::BTreeSet<String> = st.all_facts().into_iter().filter(|&id| st.alive(id) && st.rec(id).base() && st.rec(id).tick_scope()).map(|id| st.key(&self.eval.h, id)).chain(self.eval.staged_keys()).collect();
        let (at, from) = (self.eval.mesh_tick_at, self.eval.mesh_from.clone());
        self.eval.mesh_ticks = 1;
        self.eval.store.dirty = true;
        let e = self.evaluate();
        self.eval.mesh_ticks = 0;
        let e = e?;
        let mut advanced = self.eval.mesh_tick_at > at;
        // (a tick that stages nothing while it holds facts of its own goes on to an empty tick, as
        // Eval::quiescent judged it: the empty tick is the one that stays)
        if !advanced && !now.is_empty() && !e.partial {
            self.eval.settle_assertions();
            let st = &mut self.eval.store;
            let ended: Vec<FactId> = st.all_facts().into_iter().filter(|&id| st.rec(id).base() && st.rec(id).tick_scope()).collect();
            st.remove_many(&ended);
            self.eval.leave_staged();
            self.ticked.went(&now, Default::default());
            (self.eval.mesh_tick_at, self.eval.mesh_from) = (at + 1, None);
            self.eval.store.tick = at + 1;
            self.eval.store.journal.tick(at + 1);
            self.eval.store.dirty = true;
            return Ok(TickOutcome { advanced: true, quiescent: false, partial: false });
        }
        if advanced {
            // what the tick staged: the base facts of the one it reached
            let text = self.eval.mesh_from.as_ref().map(|st| String::from_utf8_lossy(&st.staged).into_owned()).unwrap_or_default();
            let mut staged = Vec::new();
            for line in text.lines().filter(|l| !l.contains("__staged_count") && !l.contains("staged__firing(")) {
                let lit = self.one_lit(line.trim_end_matches('.')).map_err(Halt::Bug)?;
                let p = self.eval.why_ground(&lit).map_err(Halt::Bug)?;
                staged.push((lit.rel, p, lit.args));
            }
            // (a tick that stages what it began with is quiescent: the world stays at it)
            let keys: std::collections::BTreeSet<String> = staged.iter().map(|(r, p, a)| fact_key(&self.eval.h, *r, *p, a)).collect();
            if keys == now {
                advanced = false;
                (self.eval.mesh_tick_at, self.eval.mesh_from) = (at, from);
                self.eval.store.dirty = true;
            } else {
                self.ticked.went(&now, keys);
                // (the facts told for the tick that ended end with it; who told them stays)
                self.eval.settle_assertions();
                let st = &mut self.eval.store;
                let ended: Vec<FactId> = st.all_facts().into_iter().filter(|&id| st.rec(id).base() && st.rec(id).tick_scope()).collect();
                st.remove_many(&ended);
                self.eval.leave_staged();
                for (r, p, a) in staged {
                    // (a lattice's cell holds what it folded of them)
                    if self.eval.lat.is_cell(r) {
                        self.eval.stage_to_cell(r, p, a);
                    } else {
                        self.eval.store.put(&self.eval.h, r, p, &a, F_BASE | F_TICK);
                    }
                }
                self.eval.store.tick = self.eval.mesh_tick_at;
                self.eval.store.journal.tick(self.eval.mesh_tick_at);
            }
        }
        self.eval.store.tick = self.eval.mesh_tick_at;
        Ok(TickOutcome { advanced, quiescent: !advanced, partial: e.partial })
    }

    /// Where the world's plan places each node an answer names (`site[fixpointplan]`, `at[tree](N, File, Line)` in
    /// the JS and Rust models): each value of the rows that some site names, once, with the site's other arguments.
    pub fn places(&mut self, a: &Answer) -> Vec<(String, Vec<String>)> {
        let mut seen = HashSet::new();
        let names: Vec<String> = a.rows.iter().chain(a.shrugs.iter().map(|(r, _)| r)).flatten().filter(|v| seen.insert(v.as_str())).cloned().collect();
        self.eval.sites_of(&names)
    }

    /// Ask one literal, written as ROFL: `edge(a, X)`, `kind[js](F, _)`.
    ///
    /// The query language is the SOURCE language, which is the whole reason the
    /// hand-written parser is in this crate: a caller who can write a rule can
    /// write a question, and there is no second syntax to learn or to keep in
    /// step. `_` and a named variable are both columns; a repeated variable
    /// constrains, as it does in a body.
    pub fn ask(&mut self, query: &str) -> Result<Answer, String> {
        let t0 = std::time::Instant::now();
        self.asks += 1;
        if let Some(m) = &self.eval.ds.promise_broken {
            return Err(m.clone());
        }
        if joins(query) {
            return Err(format!("ask takes one literal, and `{}` joins several: write the join as a rule in a file of the world, `q(X) :- a(X), b(X).` with the variables you want in the head, and ask `q(X)` with that file", query.trim()));
        }
        let question = self.question(query)?;
        let rel = question.rel;
        self.rows_of_view(rel)?;
        // ASKING A SEALED BODY REFUSES, as src/api.ts `query` does: a hole named for the question, and a partial answer
        if crate::program::sealed_rels(&mut self.eval).contains(&rel) {
            return Ok(self.sealed_answer(&question.args, t0));
        }
        // an answer is of the settled world, as a `why` is: a tick entered or a fact asserted is evaluated first
        self.settle()?;
        if let Some(m) = self.eval.outside_cone(rel, Term::atom(question.persp), question.args.len()) {
            return Err(m);
        }
        if rel == self.eval.v.derived_by || rel == self.eval.v.asserted_by {
            self.eval.settle_provenance();
        }
        // what is written of an evaluation only where something reads it: evaluated again with the question for a reader
        let name = self.eval.h.name(rel).to_string();
        if rel != self.eval.v.asserted_by && crate::mesh::LEDGERS.iter().any(|l| l.0 == name) && !self.eval.asked_views.contains(&name) {
            // (the ticks before this one kept no such rows, and are evaluated again as the journal tells them)
            let mut left_out = None;
            if self.eval.store.tick > 0 {
                match self.ask_of_ticks(&question, &name) {
                    Ok(a) => return Ok(a),
                    Err(why) => left_out = Some(Short::PastTicks(self.eval.store.tick, why)),
                }
            }
            let mut f = self.fork();
            f.eval.asked_views.push(name);
            f.eval.mesh_kept = Err("evaluated again to be asked what is written only for a reader");
            f.eval.run().map_err(|e| describe(&e))?;
            let mut a = f.ask(query)?;
            if left_out.is_some() {
                a.partial = true;
                a.short = left_out;
            }
            return Ok(a);
        }

        let mut short = None;
        let mut unknown = Vec::new();
        let found = if self.eval.is_view(rel) {
            // solved over the rows mesh derived
            let sols = self.view_by_rows(&question).ok_or_else(|| format!("{query}: a view mesh's rows cannot answer"))?;
            self.found_of(&question, &sols)
        } else if self.eval.demand.answers_open(rel) {
            // answered over the rows mesh derived, the relation unfolded at the call
            let el = self.one_lit(question.query)?;
            let got = self.held().and_then(|h| h.answers(&mut self.eval, &el)).ok_or_else(|| format!("{query}: a call mesh's rows cannot answer"))?;
            if let Some(wall) = got.wall {
                self.wall_hole(if wall == crate::wn::AskWall::Rows { "space_exhausted" } else { "budget_exhausted" });
                short = Some(Short::Wall(wall));
            }
            let (unnamed, rows) = self.unknown_answers(&got.unknown);
            // (an unknown no shrug says the cause of leaves the answer short)
            if !unnamed.is_empty() {
                short = Some(Short::Unknown(unnamed));
            }
            unknown = rows;
            self.found_of(&question, &got.subs)
        } else {
            self.scan_stored(&question)
        };
        let shrugs = self.shrugs_for(&question, unknown)?;
        Ok(Answer { vars: question.b.vars, rows: found.rows, keys: found.keys, scanned: found.scanned, probed: found.probed, micros: t0.elapsed().as_micros(), shrugs, partial: self.eval.store.partial_eval || short.is_some(), short })
    }

    /// A ledger asked of every tick the world went through: the world rebuilt from its journal, which writes the ledger
    /// as it goes, and asked at the end of each. `derived_by` of one tick is asked of a world rebuilt to that tick, and
    /// written from the tick before, which staged what it began with. Err, and why, where the journal does not hold how
    /// the world came to be.
    fn ask_of_ticks(&mut self, question: &Question, name: &str) -> Result<Answer, String> {
        let now = self.eval.store.tick;
        let of = question.args.get(2).filter(|_| question.rel == self.eval.v.derived_by).and_then(|t| t.as_int()).and_then(|t| u32::try_from(t).ok()).filter(|t| *t <= now);
        let (from, upto) = (of.map_or(0, |t| t.saturating_sub(1)), of.unwrap_or(now));
        let mut told: Option<Answer> = None;
        let mut seen = HashSet::new();
        let s = self.rebuilt(upto, |s, t| {
            if t < from {
                return Ok(());
            }
            if t == from {
                s.eval.asked_views.push(name.to_string());
                (s.eval.held, s.eval.mesh_kept, s.eval.store.dirty) = (None, Err("evaluated again to be asked what is written only for a reader"), true);
            }
            s.carry_derivations_of(t);
            if of.is_some_and(|of| of != t) {
                return Ok(());
            }
            let a = s.ask(question.query)?;
            let all = told.get_or_insert_with(|| Answer { vars: a.vars.clone(), probed: a.probed, rows: Vec::new(), keys: Vec::new(), shrugs: Vec::new(), scanned: 0, micros: 0, partial: false, short: None });
            for (row, key) in a.rows.into_iter().zip(a.keys) {
                if seen.insert(key.clone()) {
                    all.rows.push(row);
                    all.keys.push(key);
                }
            }
            all.shrugs.extend(a.shrugs.into_iter().filter(|x| !all.shrugs.contains(x)).collect::<Vec<_>>());
            (all.scanned, all.micros, all.partial) = (all.scanned + a.scanned, all.micros + a.micros, all.partial | a.partial);
            all.short = all.short.take().or(a.short);
            Ok(())
        })?;
        if upto == now && s.given_keys() != self.given_keys() {
            return Err("the world its journal rebuilds is not this one".into());
        }
        Ok(told.expect("the last tick is asked"))
    }

    /// Of the derivations the ticks before carried here, only those of what tick `t` began with stay, unless a rule
    /// reads them: each tick's own are asked at its end, and a long history is not carried through every tick of it.
    fn carry_derivations_of(&mut self, t: u32) {
        let e = &mut self.eval;
        let Some(from) = e.mesh_from.as_ref().filter(|_| !e.rules.iter().any(|r| r.clause.body.iter().any(|b| b.lits_deep().iter().any(|l| l.rel == e.v.derived_by)))) else { return };
        let at = format!("\t{:x}", crate::mesh::val::int(t.into()));
        let carried: String = String::from_utf8_lossy(&from.carried).split_inclusive('\n').filter(|l| !l.starts_with("derived_by[$kernel]\t") || l.trim_end().ends_with(&at)).collect();
        e.mesh_from = Some(std::sync::Arc::new(crate::mesh::Staged { staged: from.staged.clone(), carried: carried.into_bytes(), at: from.at }));
    }

    /// What the world is a function of: the facts it was given or a tick staged, by key, and its rules by id.
    fn given_keys(&self) -> std::collections::BTreeSet<String> {
        let (e, h) = (&self.eval, &self.eval.h);
        let given = e.store.live_ids().into_iter().filter(|&f| e.store.rec(f).base() && !e.v.reserved_set.contains(&e.store.rec(f).rel)).map(|f| e.store.key(h, f));
        given.chain(e.rules.iter().map(|r| h.name(r.id).to_string())).collect()
    }

    /// A question of a relation answered on demand, unfolded by `answers` over the rows of a world held elsewhere; None
    /// where the relation is no such one, the cone leaves it out, or the rows cannot say it.
    pub(crate) fn ask_called(&mut self, query: &str, answers: impl FnOnce(&mut Eval, &reflect::Lit) -> Option<crate::wn::Answers>) -> Option<Answer> {
        let t0 = std::time::Instant::now();
        if joins(query) {
            return None;
        }
        let el = self.one_lit(query).ok()?;
        if !self.eval.demand.answers_open(el.rel) || self.eval.outside_cone(el.rel, el.persp, el.args.len()).is_some() {
            return None;
        }
        let question = self.question(query).ok()?;
        let got = answers(&mut self.eval, &el)?;
        // (what it does not know, the world raised whole names)
        if !got.unknown.is_empty() || got.wall.is_some() {
            return None;
        }
        let found = self.found_of(&question, &got.subs);
        Some(Answer { vars: question.b.vars, rows: found.rows, keys: found.keys, scanned: found.scanned, probed: found.probed, micros: t0.elapsed().as_micros(), shrugs: Vec::new(), partial: false, short: None })
    }

    /// The one literal `query` is, read.
    fn question<'q>(&mut self, query: &'q str) -> Result<Question<'q>, String> {
        let src = format!("{}.", query.trim().trim_end_matches('.'));
        let cs = rofl_parse::parse(&mut self.eval.h, &src)?;
        if cs.len() != 1 || !cs[0].body.is_empty() || cs[0].lattice.is_some() {
            return Err("ask takes exactly one literal".into());
        }
        let lit = &cs[0].head;
        let (rel, persp, args) = self.lit_terms(lit)?;
        let persp_opt = match lit.book {
            Book::Bare => None,
            _ => Some(persp),
        };
        let b = Bindings::of(&self.eval.h, &args);
        Ok(Question { query, rel, persp, persp_opt, args, b })
    }

    /// A relation no rule concludes asked of the facts as given, without evaluating: what a world raised from its
    /// kept rows answers of the facts the rows do not hold.
    pub fn ask_given(&mut self, query: &str) -> Result<Answer, String> {
        let t0 = std::time::Instant::now();
        let question = self.question(query)?;
        let found = self.scan_stored(&question);
        Ok(Answer { vars: question.b.vars, rows: found.rows, keys: found.keys, scanned: found.scanned, probed: found.probed, micros: t0.elapsed().as_micros(), shrugs: Vec::new(), partial: false, short: None })
    }

    /// A view asked of a world is evaluated once with its rows stored, as `rofl ask` stores them: every question of it
    /// after is answered as of any relation. True where it is a view: only the world evaluated here holds its rows.
    fn rows_of_view(&mut self, rel: Sym) -> Result<bool, String> {
        self.settle()?;
        if self.eval.is_view(rel) {
            let name = self.eval.h.name(rel).to_string();
            self.eval.asked_views.push(name);
            self.eval.reprepare();
            self.eval.held = None;
            self.eval.mesh_kept = Err("evaluated again with the rows of a view");
            self.eval.store.dirty = true;
            self.settle()?;
            return Ok(true);
        }
        Ok(self.eval.asked_views.iter().any(|n| n == self.eval.h.name(rel)) && crate::structure::viewed(&self.eval.h, &self.eval.v, &mut self.eval.store).contains(&rel))
    }

    /// Whether `query` asks a view, its rows then stored.
    pub fn of_view(&mut self, query: &str) -> Result<bool, String> {
        match self.one_lit(query) {
            Ok(l) => self.rows_of_view(l.rel),
            // (a question that is no literal is refused where it is answered)
            Err(_) => Ok(false),
        }
    }

    /// The answers of a call left unknown, as shrug rows that rest on the roots of what each read; and how many read
    /// what no shrug names.
    fn unknown_answers(&mut self, unknown: &[(reflect::Lit, crate::wn::Cause)]) -> (Vec<String>, Vec<crate::mesh::val::Val>) {
        use crate::mesh::{val, wn};
        let d = val::dict();
        let mut by: std::collections::BTreeMap<String, (val::Val, Vec<val::Val>)> = Default::default();
        let mut unnamed = Vec::new();
        for (u, cause) in unknown {
            let mut roots: Vec<val::Val> = match cause {
                crate::wn::Cause::Fault(rule) => vec![d.func(d.atom("$rule"), &[d.atom(self.eval.h.name(*rule))])],
                crate::wn::Cause::Read(read) => {
                    let rows: Vec<val::Val> = self.eval.shrugs_of(read).into_iter().flat_map(|(f, _)| self.eval.store.args(f).iter().map(|t| wn::val_of(&self.eval.h, *t)).collect::<Vec<_>>()).collect();
                    if rows.is_empty() {
                        let args: Vec<String> = read.args.iter().map(|a| crate::mesh::why::pretty(wn::asked_val(&self.eval.h, *a, &Default::default()))).collect();
                        let said = format!("{}({})", self.eval.h.name(read.rel), args.join(", "));
                        if !unnamed.contains(&said) { unnamed.push(said); }
                        continue;
                    }
                    rows.chunks(3).flat_map(crate::mesh::why::roots_of).collect()
                }
            };
            let h = &self.eval.h;
            let args: Vec<val::Val> = u.args.iter().map(|a| wn::asked_val(h, *a, &Default::default())).collect();
            let (name, k) = (h.name(u.rel), args.iter().map(|a| crate::mesh::why::canon_text(*a)).collect::<Vec<_>>().join(","));
            let atom = if args.is_empty() { d.atom(name) } else { d.func(d.atom(name), &args) };
            let target = match u.persp.as_atom().map(|b| h.name(b)) {
                Some(b) if b != "main" => d.func(d.atom("in"), &[d.atom(b), atom]),
                _ => atom,
            };
            // (one a stored row names already is told by it)
            if self.eval.shrugs_of(u).into_iter().any(|(f, _)| wn::may_be(target, wn::val_of(&self.eval.h, self.eval.store.args(f)[0]))) {
                continue;
            }
            let held = &mut by.entry(k).or_insert_with(|| (target, Vec::new())).1;
            roots.retain(|r| !held.contains(r));
            held.extend(roots);
        }
        let rows = by.into_values().flat_map(|(target, roots)| {
            let list = roots.into_iter().rev().fold(d.atom("$nil"), |t, r| d.func(d.atom("$cons"), &[r, t]));
            [target, d.atom("inherited"), d.func(d.atom("from"), &[list])]
        }).collect();
        (unnamed, rows)
    }

    /// The world mesh evaluated and holds; a world opened from an image or a volume, which holds none, is evaluated
    /// again on mesh once, as it was kept.
    fn held(&mut self) -> Option<std::sync::Arc<crate::mesh::held::Held>> {
        if self.eval.held.is_none() && !self.eval.store.dirty {
            let mut f = self.fork();
            f.eval.mesh_kept = Err("evaluated again to answer on demand");
            f.eval.run().ok()?;
            self.eval.held = f.eval.held.clone();
        }
        self.eval.held.clone()
    }

    /// The declaration that keeps no rows of the relation a question names (`sealed(provenance)`), where one does.
    pub fn sealed_by(&mut self, query: &str) -> Option<String> {
        let rel = self.eval.h.intern(query.trim().split(['(', '[']).next().unwrap_or("").trim());
        let bodies = crate::reflect::sealed_bodies(&mut self.eval.h, &self.eval.v, &mut self.eval.store);
        bodies.into_iter().find(|b| self.eval.v.sealed_body_rels(*b).contains(&rel)).map(|b| format!("sealed({})", self.eval.h.name(b)))
    }

    /// A question over a sealed body: a hole named for it, and a partial answer with no rows.
    fn sealed_answer(&mut self, args: &[Term], t0: std::time::Instant) -> Answer {
        let q = self.eval.h.intern("$q");
        let id = self.eval.h.mkf(q, &[Term::int(self.asks)]);
        let reason = Term::atom(self.eval.h.intern("reflection_sealed"));
        self.eval.store.put(&self.eval.h, self.eval.v.hole, self.eval.v.kernel_persp, &[id, reason], F_BASE | crate::store::F_FROZEN);
        Answer { vars: Bindings::of(&self.eval.h, args).vars, rows: Vec::new(), keys: Vec::new(), scanned: 0, probed: false, micros: t0.elapsed().as_micros(), shrugs: Vec::new(), partial: true, short: None }
    }

    /// A WALL MET ANSWERING is a hole named for the question, which says which wall fell: steps or rows.
    fn wall_hole(&mut self, wall: &str) {
        let q = self.eval.h.intern("$q");
        let id = self.eval.h.mkf(q, &[Term::int(self.asks)]);
        let reason = Term::atom(self.eval.h.intern(wall));
        self.eval.store.put(&self.eval.h, self.eval.v.hole, self.eval.v.kernel_persp, &[id, reason], crate::store::F_BASE | crate::store::F_FROZEN);
    }

    /// A question of a view answered over the rows mesh derived: each of its rules' bodies solved there.
    fn view_by_rows(&mut self, question: &Question) -> Option<Vec<Subst>> {
        let held = self.eval.held.clone()?;
        let mut out = Vec::new();
        for (c, s) in self.eval.view_bodies(question.rel, question.persp_opt, &question.args) {
            out.extend(held.solutions(&mut self.eval, &c, s)?);
        }
        Some(out)
    }

    /// The rows of a question, one per distinct text of its solutions, in the reference's order.
    fn found_of(&mut self, question: &Question, sols: &[Subst]) -> Found {
        let vars = &question.b.vars;
        let mut named: Vec<usize> = (0..vars.len()).collect();
        named.sort_by(|a, b| crate::term::cmp_js(&vars[*a], &vars[*b]));
        let mut got: Vec<(String, Vec<String>, String)> = Vec::new();
        let mut texts: std::collections::HashSet<String> = std::collections::HashSet::new();
        for sol in sols {
            let row: Vec<String> = vars
                .iter()
                .map(|v| {
                    let vt = self.eval.h.var(v);
                    let t = crate::term::resolve(&mut self.eval.h, vt, sol);
                    self.eval.h.canon(t)
                })
                .collect();
            let text = if vars.is_empty() { "true".to_string() } else { named.iter().map(|&i| format!("{} = {}", vars[i], row[i])).collect::<Vec<_>>().join(", ") };
            let seen = !texts.insert(text.clone());
            if seen {
                continue;
            }
            let fa: Vec<Term> = question.args.iter().map(|a| crate::term::resolve(&mut self.eval.h, *a, sol)).collect();
            got.push((text, row, fact_key(&self.eval.h, question.rel, question.persp, &fa)));
        }
        got.sort_by(|a, b| crate::term::cmp_js(&a.0, &b.0));
        let n = got.len();
        let (rows, keys): (Vec<Vec<String>>, Vec<String>) = got.into_iter().map(|(_, r, k)| (r, k)).unzip();
        Found { rows, keys, scanned: n, probed: false }
    }

    /// A question answered from the stored rows, and from the rows a declared structure reads off.
    fn scan_stored(&mut self, question: &Question) -> Found {
        let (rel, persp_opt, arity) = (question.rel, question.persp_opt, question.args.len());
        let virt = self.structure_rows(question);
        let cand = if virt.is_some() { Some(Vec::new()) } else { self.eval.store.arg_matches(&self.eval.h, rel, persp_opt, arity, &question.b.pos, &question.b.vals) };
        let probed = cand.is_some();
        let ids = match cand {
            Some(v) => v,
            None => match persp_opt {
                Some(p) => self.eval.store.rel_persp(&self.eval.h, rel, p),
                None => self.eval.store.rel_all(&self.eval.h, rel),
            },
        };
        let scanned = ids.len() + virt.as_ref().map_or(0, |v| v.len());

        // `arg_matches` promises a SUPERSET in no order (src/store.ts:477), so
        // every candidate is re-checked here. Skipping this is how a query
        // engine reports rows its index merely suggested.
        if question.b.inside {
            let mut held: Vec<(Sym, Vec<Term>)> = ids.into_iter().filter(|&id| self.eval.store.alive(id)).map(|id| (self.eval.store.rec(id).persp, self.eval.store.args(id).to_vec())).collect();
            held.extend(virt.unwrap_or_default());
            let mut found = Found { rows: Vec::new(), keys: Vec::new(), scanned, probed };
            for (book, fa) in held {
                let Some(s) = crate::term::unify_all(&self.eval.h, &question.args, &fa, &Subst::default()) else { continue };
                let mut of = self.found_of(question, &[s]);
                found.rows.append(&mut of.rows);
                found.keys.push(fact_key(&self.eval.h, rel, book, &fa));
            }
            return found;
        }
        let mut found = Found { rows: Vec::new(), keys: Vec::new(), scanned, probed };
        for id in ids {
            if !self.eval.store.alive(id) {
                continue;
            }
            let fa = self.eval.store.args(id);
            if !question.b.fits(fa, arity) {
                continue;
            }
            let row = self.row_of(fa, &question.b.col);
            let r = self.eval.store.rec(id);
            found.rows.push(row);
            found.keys.push(fact_key(&self.eval.h, r.rel, r.persp, fa));
        }
        for (book, fa) in virt.unwrap_or_default() {
            if !question.b.fits(&fa, arity) {
                continue;
            }
            let row = self.row_of(&fa, &question.b.col);
            found.rows.push(row);
            found.keys.push(fact_key(&self.eval.h, rel, book, &fa));
        }
        found
    }

    /// A relation answered from a structure has no rows to find: its rows are read off the alias, or the closure of a
    /// declared tree.
    fn structure_rows(&mut self, question: &Question) -> Option<Vec<(Sym, Vec<Term>)>> {
        match self.eval.alias_query(question.rel, question.persp_opt, &question.args) {
            Some(rows) => Some(rows),
            None => self.eval.vclosure_query(question.rel, question.persp_opt, &question.args).map(|v| v.into_iter().map(|(b, a, d)| (b, vec![a, d])).collect()),
        }
    }

    fn row_of(&self, fa: &[Term], col: &[usize]) -> Vec<String> {
        col.iter()
            .map(|&i| self.eval.h.canon(fa[i]))
            .collect()
    }

    /// The shrugs of a question: one per reading and reason where the answer does not hold, and a line for a wall that
    /// cut the world.
    fn shrugs_for(&mut self, question: &Question, unknown: Vec<crate::mesh::val::Val>) -> Result<Vec<(Vec<String>, String)>, String> {
        let vars = &question.b.vars;
        let lit = self.one_lit(question.query)?;
        let mut rows = Vec::new();
        for f in self.eval.store.rel_persp(&self.eval.h, self.eval.v.shrug, self.eval.v.kernel_persp) {
            let row: Vec<_> = self.eval.store.args(f).iter().map(|t| crate::mesh::wn::val_of(&self.eval.h, *t)).collect();
            // (one the evaluation's own calls stored is said by the unknown answer it is one of)
            if !unknown.chunks(3).any(|u| u[1] == row[1] && crate::mesh::wn::may_be(row[0], u[0])) {
                rows.extend(row);
            }
        }
        rows.extend(unknown);
        let named: Vec<(String, Sym)> = vars.iter().map(|v| (v.clone(), self.eval.h.intern(v))).collect();
        let h = &self.eval.h;
        let mut shrugs = crate::mesh::why::shrugs_asked(&rows, h, (h.name(lit.rel), lit.persp.as_atom().map(|b| h.name(b)), &lit.args), &named);
        // A WALL CUT THE WORLD: every answer that does not hold is no answer
        if self.eval.store.partial_eval {
            let budget = self.eval.h.atom("budget");
            for f in self.eval.store.rel_persp(&self.eval.h, self.eval.v.shrug, self.eval.v.kernel_persp) {
                let a = self.eval.store.args(f).to_vec();
                let kernel_target = match a[0].kind() {
                    TermK::Atom(s) => self.eval.h.name(s).starts_with('$'),
                    TermK::Func(i) => self.eval.h.name(self.eval.h.fname(i)).starts_with('$'),
                    _ => false,
                };
                if a[1] == budget && kernel_target {
                    shrugs.push((vars.iter().map(|_| "_".to_string()).collect(), self.eval.shrug_line(f)));
                    break;
                }
            }
        }
        Ok(shrugs)
    }

    /// Whether nothing could ever put a row at this question (src/api.ts `query`'s `unpopulatable`): the relation is declared, concluded
    /// and held by nothing, or asked at an arity or in a book no rule or fact of it uses. A small stored relation says its arities.
    pub fn unpopulatable(&mut self, query: &str) -> Result<bool, String> {
        let src = format!("{}.", query.trim().trim_end_matches('.'));
        let cs = rofl_parse::parse(&mut self.eval.h, &src)?;
        if cs.len() != 1 { return Err("ask takes exactly one literal".into()); }
        let (rel, persp, args) = self.lit_terms(&cs[0].head)?;
        let (mut arities, mut persps, mut any_persp) = (HashSet::new(), HashSet::new(), false);
        // (a view's rules are kept apart from those the evaluation runs)
        for r in self.eval.rules.iter().map(|r| &r.clause).chain(self.eval.view_drules.iter().map(|r| &r.clause)) {
            let head = &r.head;
            if head.rel != rel { continue; }
            arities.insert(head.args.len());
            match head.persp.as_atom() { Some(p) => { persps.insert(p); } None => any_persp = true }
        }
        persps.extend(self.eval.store.perspectives_of(&self.eval.h, rel));
        if arities.is_empty() && self.eval.store.rel_count(rel) <= 64 {
            for id in self.eval.store.rel_all(&self.eval.h, rel) { arities.insert(self.eval.store.args(id).len()); }
        }
        let declared = self.eval.store.has(self.eval.v.edb, self.eval.v.main, &[Term::atom(rel)]);
        let wrong_book = !persps.is_empty() && !any_persp && !persps.contains(&persp);
        let known = !arities.is_empty() || !persps.is_empty() || declared;
        Ok(!known || (!arities.is_empty() && !arities.contains(&args.len())) || wrong_book)
    }

    /// A parsed literal, in this world's vocabulary.
    ///
    /// The terms arrive finished: the parser interns into this same heap, so
    /// there is nothing left to convert. What remains is the book, which is a
    /// SOURCE notion — absent, named, or a variable — and only the first two
    /// mean anything to a question.
    /// `Rofl.save` (src/api.ts:261): this world as a seed, which `open` reads
    /// back. The way OUT existed on one side only until now — a port that can
    /// be handed a world and cannot hand one back is half a pipe.
    ///
    /// ONE FIELD GOES OUT EMPTY AND IT IS NOT A ROUNDING ERROR: `evals`, the
    /// per-tick record of what the standing evaluation was allowed and what it
    /// spent. This store does not keep it; `crate::seed` says why it matters.
    pub fn save(&mut self) -> String {
        self.eval.settle_provenance();
        // (a seed is evaluated again where it is opened: the values staged into a lattice are given it)
        let mut e = self.eval.fork();
        e.staged_from_cells();
        crate::seed::snapshot(&e.h, &e.store)
    }

    /// `Rofl.run` (src/api.ts:1199): boundaries until the world stops moving.
    ///
    /// `quiescent` is the answer the caller wants; `partial` is the one they
    /// have to handle. Running out of budget mid-tick is NOT a pause — the
    /// hole is written into the world and a later, larger budget does not undo
    /// it (f_the_cost_pin_measures_a_fixpoint_that_never_finishes). A caller
    /// who wants to stop and continue stops AT A BOUNDARY, with `tick`.
    pub fn run(&mut self, max_ticks: usize) -> Result<(u32, bool, bool), String> {
        for _ in 0..max_ticks {
            let r = self.tick().map_err(|h| describe(&h))?;
            if r.partial {
                return Ok((self.eval.store.tick, false, true));
            }
            if r.quiescent {
                return Ok((self.eval.store.tick, true, false));
            }
        }
        Ok((self.eval.store.tick, false, false))
    }

    /// `Rofl.holds` (src/api.ts:834). The question with its answer thrown
    /// away — kept because `ask(...)?.rows.is_empty()` at every call site is
    /// how a caller starts writing their own query layer.
    pub fn holds(&mut self, query: &str) -> Result<bool, String> {
        Ok(!self.ask(query)?.rows.is_empty())
    }

    /// `Rofl.factKeys` (src/api.ts:1220), in canonical order. `rel` narrows.
    pub fn fact_keys(&mut self, rel: Option<&str>) -> Vec<String> {
        let want = rel.map(|r| self.eval.h.intern(r));
        if want.is_none_or(|w| w == self.eval.v.derived_by || w == self.eval.v.asserted_by) {
            self.eval.settle_provenance();
        }
        let mut out = Vec::new();
        for id in self.eval.store.live_ids() {
            if want.is_some_and(|w| self.eval.store.rec(id).rel != w) {
                continue;
            }
            out.push(self.eval.store.key(&self.eval.h, id));
        }
        out.sort_by(|a, b| crate::term::cmp_js(a, b));
        out
    }

    /// `Rofl.retract` (src/api.ts:651): take a BASE fact out, and the
    /// `asserted_by` row that recorded who put it there with it.
    ///
    /// A DERIVED FACT IS REFUSED BY NAME rather than removed, because removing
    /// it would leave the rule that concluded it still concluding it — the
    /// caller wants `excise` and is told so.
    pub fn retract(&mut self, query: &str) -> Result<(), String> {
        self.staged_given(query);
        let ids: Vec<FactId> = self.ground_fact(query, "retract").ok().and_then(|(id, _)| id).into_iter().collect();
        let before = self.base_alive(&ids);
        let r = self.told(crate::journal::Verb::Retract, |s| s.retract_unjournaled(query));
        self.journal_gone(&before);
        r
    }

    /// `retract` of each in one pass: what else goes is asked of the set, where of each alone it lists the relation again.
    /// False, and nothing touched, where one is no plain base fact, or is named twice.
    pub fn retract_plain(&mut self, queries: &[&str]) -> bool {
        let mut set = HashSet::new();
        let plain = queries.iter().all(|q| {
            let given = self.one_lit(q).is_ok_and(|l| !self.eval.v.is_reserved(l.rel)) && !self.staged_given(q);
            given && self.ground_fact(q, "retract").is_ok_and(|(id, _)| id.is_some_and(|f| self.eval.store.rec(f).base() && self.eval.store.alive(f) && set.insert(f)))
        });
        if !plain {
            return false;
        }
        let ids = queries.iter().map(|q| self.base_fact(q)).collect::<Result<Vec<_>, _>>().expect("base facts, as asked above");
        self.told(crate::journal::Verb::Retract, |s| {
            let doomed = s.doomed_of_set(&ids);
            s.eval.store.remove_many(&[&ids[..], &doomed].concat());
            s.eval.store.dirty = true;
        });
        self.journal_gone(&ids);
        true
    }

    fn retract_unjournaled(&mut self, query: &str) -> Result<(), String> {
        let id = self.base_fact(query)?;
        let doomed = self.doomed(id);
        let rel = self.eval.store.rec(id).rel;
        let asks = rel == self.eval.v.asks || (rel == self.eval.v.explain_request && self.eval.cone.is_some());
        if rel == self.eval.v.asks || rel == self.eval.v.explain_request {
            let key = self.eval.store.key(&self.eval.h, id);
            self.eval.asks_out.insert(key);
        }
        self.eval.store.remove_many(&doomed);
        self.eval.store.dirty = true;
        if asks {
            self.eval.reprepare();
        }
        Ok(())
    }

    /// What named the rules a run evaluates and was taken out, not given again since.
    pub fn asks_gone(&mut self) -> Vec<String> {
        let out: Vec<String> = self.eval.asks_out.iter().cloned().collect();
        out.into_iter().filter(|q| self.facts_of(&format!("{q}.")).is_ok_and(|x| x.0.is_empty())).collect()
    }

    /// `retract`, bringing the aggregate cells the fact supported to the state
    /// a fresh evaluation would hold without evaluating the world again
    /// (`Eval::retract_delta`). The world is evaluated first if it is not. A
    /// world or a fact the path is not worked out for is retracted as
    /// `retract` does, and `Full` says why: the next evaluation answers.
    pub fn retract_delta(&mut self, query: &str) -> Result<Retraction, String> {
        let staged = self.staged_given(query);
        let ids: Vec<FactId> = self.ground_fact(query, "retract").ok().and_then(|(id, _)| id).into_iter().collect();
        let before = self.base_alive(&ids);
        let r = self.told(crate::journal::Verb::RetractDelta, |s| s.retract_delta_unjournaled(query, staged));
        self.journal_gone(&before);
        r
    }

    fn retract_delta_unjournaled(&mut self, query: &str, staged: bool) -> Result<Retraction, String> {
        let id = self.base_fact(query)?;
        let rel = self.eval.store.rec(id).rel;
        let ft = self.fact_term(id);
        let request = [self.eval.h.mkf_named("retract", &[ft])];
        let whole = match () {
            _ if staged => Some("a tick staged it into a lattice"),
            _ if rel == self.eval.v.asks || (rel == self.eval.v.explain_request && self.eval.cone.is_some()) => Some("asks names the rules the world runs"),
            _ => None,
        };
        if let Some(why) = whole {
            self.retract_unjournaled(query)?;
            self.evaluated_again(&request, why);
            return Ok(Retraction::Full(why.to_string()));
        }
        self.settle()?;
        let doomed = self.doomed(id);
        // ONE PATH: a fact out is the set's pass over one fact, as `edit` takes it (`retract_one`)
        match self.retract_one(id, &doomed)? {
            Ok(d) => Ok(Retraction::Delta(d)),
            Err(why) => {
                self.evaluated_again(&request, &why);
                Ok(Retraction::Full(why))
            }
        }
    }

    /// THE WORLD AS IT STOOD AT THE END OF TICK `upto`, rebuilt from the journal (docs/intents.md, D5): a fresh
    /// world told the same things in the same ticks, evaluated. Determinism makes it the state this world had
    /// there, not an approximation. Refused where the journal does not start from a fresh world (one opened from a
    /// seed), or where the rebuilt world does not take what this one took.
    pub fn replay(&self, upto: u32) -> Result<Session, String> {
        self.rebuilt(upto, |_, _| Ok(()))
    }

    /// `replay`, `at_end` told of the world at the end of each tick.
    fn rebuilt(&self, upto: u32, mut at_end: impl FnMut(&mut Session, u32) -> Result<(), String>) -> Result<Session, String> {
        use crate::journal::{Entry, Verb};
        let (h, j) = (&self.eval.h, &self.eval.store.journal);
        let key = |id: FactId| self.eval.store.key(h, id);
        let mut s = Session::fresh(self.eval.budget);
        (s.eval.space, s.eval.mode, s.retold) = (self.eval.space, self.eval.mode, true);
        let mut who: Option<String> = None;
        let entries = j.entries();
        let mut i = 0;
        while i < entries.len() {
            let e = entries[i];
            i += 1;
            let (verb, evaluated) = match e {
                Entry::Call(v, ev) => (v, ev),
                Entry::Who(w) => {
                    who = w.map(|w| h.name(w).to_string());
                    continue;
                }
                Entry::Tick(t) if t > upto => break,
                Entry::Tick(t) => {
                    at_end(&mut s, t - 1)?;
                    s.tick().map_err(|e| describe(&e))?;
                    if s.eval.store.tick != t {
                        return Err(format!("the journal enters tick {t} and the rebuilt world is at tick {}", s.eval.store.tick));
                    }
                    continue;
                }
                Entry::Seeded => return Err("the world was opened from a seed or an image, which its journal does not hold".into()),
                _ => return Err(format!("the journal holds {e:?} outside a call")),
            };
            // what the call told: the entries up to the next call or tick
            let (mut text, mut gone) = (String::new(), Vec::new());
            while let Some(&e) = entries.get(i).filter(|e| !matches!(e, Entry::Call(..) | Entry::Tick(_) | Entry::Seeded)) {
                i += 1;
                match e {
                    Entry::Loaded(id) | Entry::Put(id) => {
                        text.push_str(&key(id));
                        text.push_str(".\n");
                    }
                    Entry::Text(off, len) => text.push_str(&j.text_of(off, len)),
                    Entry::Gone(id) => gone.push(key(id)),
                    Entry::Who(w) => who = w.map(|w| h.name(w).to_string()),
                    _ => unreachable!(),
                }
            }
            if evaluated && s.eval.store.dirty {
                s.evaluate().map_err(|e| describe(&e))?;
            }
            let ids = |s: &mut Session| -> Result<Vec<FactId>, String> { gone.iter().map(|k| s.ground_fact(k, "retract").and_then(|(id, _)| id.ok_or(format!("no such fact: {k}")))).collect() };
            let joined = |d: Vec<String>| d.join("; ");
            let r: Result<(), String> = match verb {
                Verb::Load => s.load(&text, who.as_deref()).map(drop).map_err(joined),
                Verb::LoadDelta => s.load_delta(&text, who.as_deref()).map(drop).map_err(joined),
                Verb::Assert => s.assert(&text).map(drop),
                Verb::AssertDelta => s.assert_delta(&text).map(drop),
                Verb::Retract => gone.iter().try_for_each(|k| s.retract(k)),
                Verb::RetractDelta => gone.iter().try_for_each(|k| s.retract_delta(k).map(drop)),
                Verb::RetractSet => ids(&mut s).and_then(|ids| s.retract_set_delta(&ids)).map(drop),
                Verb::OneByOne => ids(&mut s).and_then(|ids| s.retract_facts_one_by_one(&ids)).map(drop),
                Verb::RetractRules => s.retract_rules_delta(&text).map(drop),
            };
            r.map_err(|d| format!("the rebuilt world refuses a call the world took ({verb:?}): {d}"))?;
        }
        if s.eval.store.tick != upto {
            return Err(format!("the journal never enters tick {upto}: the world went to tick {}", self.eval.store.tick));
        }
        s.evaluate().map_err(|e| describe(&e))?;
        at_end(&mut s, upto)?;
        s.retold = false;
        Ok(s)
    }

    /// A call that tells the world something, journaled as one.
    fn told<T>(&mut self, verb: crate::journal::Verb, f: impl FnOnce(&mut Session) -> T) -> T {
        let evaluated = !self.eval.store.dirty;
        self.eval.store.journal.begin(verb, evaluated);
        let r = f(self);
        self.eval.store.journal.end();
        r
    }

    fn base_alive(&self, ids: &[FactId]) -> Vec<FactId> {
        ids.iter().copied().filter(|&f| self.eval.store.alive(f) && self.eval.store.rec(f).base()).collect()
    }

    /// The journal's word that the base facts of `ids` that are base no more went; nobody gives them any more.
    fn journal_gone(&mut self, ids: &[FactId]) {
        let gone: Vec<FactId> = ids.iter().copied().filter(|&f| !self.eval.store.alive(f) || !self.eval.store.rec(f).base()).collect();
        self.eval.pending_assert.drop(&gone);
        for f in gone {
            self.eval.store.journal.gone(f);
        }
    }

    /// `Rofl.excise` (src/api.ts:1070): what this base fact is holding up.
    ///
    /// A FORK, THE FACT REMOVED, A CLEAN RE-EVALUATION, AND THE DIFF IS THE
    /// BLAST RADIUS. This world is not touched — the question is counterfactual
    /// and an instrument that answers it by damaging its subject has only one
    /// use.
    pub fn excise(&mut self, query: &str) -> Result<(Vec<String>, Vec<String>), String> {
        self.excisable(query)?;
        let before = self.visible();
        let mut scratch = self.fork();
        scratch.retract(query)?;
        // (nothing the program was told: a question)
        scratch.eval.asks_out.clear();
        scratch.evaluate().map_err(|h| describe(&h))?;
        let after = scratch.visible();
        let removed: Vec<String> = before.iter().filter(|k| !after.contains(*k)).cloned().collect();
        let added: Vec<String> = after.iter().filter(|k| !before.contains(*k)).cloned().collect();
        Ok((removed, added))
    }

    /// Whether `query` names a base fact an excise may take out of this world.
    pub fn excisable(&mut self, query: &str) -> Result<(), String> {
        self.eval.settle_assertions();
        self.eval.store.unordered = false;
        let (id, key) = self.ground_fact(query, "excise")?;
        let Some(id) = id else { return Err(format!("{key} is not a base fact")) };
        // (what a tick staged is a rule's conclusion, unless the world was given it too, in this tick or one before)
        if !self.eval.store.rec(id).base() || self.ticked.staged.contains(&key) && !self.ticked.given.contains(&key) {
            return Err(format!("{key} is not a base fact"));
        }
        self.settle()?;
        if self.eval.cone.is_some() && !self.eval.pruned.is_empty() {
            return Err(EXCISE_UNDER_ASKS.to_string());
        }
        Ok(())
    }

    /// The relations an excise does not show: the kernel's own ledgers, as `visible` leaves them out.
    pub fn ledgers(&self) -> std::collections::HashSet<String> {
        let v = &self.eval.v;
        v.reserved_set.iter().copied().chain([v.stratum, v.unstratified]).map(|r| self.eval.h.name(r).to_string()).collect()
    }

    /// The keys a caller can see: the kernel's own ledgers are the engine
    /// talking to itself and would put the whole reification in every diff.
    fn visible(&mut self) -> std::collections::BTreeSet<String> {
        let hide: std::collections::HashSet<Sym> = self
            .eval
            .v
            .reserved_set
            .iter()
            .copied()
            .chain([self.eval.v.stratum, self.eval.v.unstratified])
            .collect();
        let mut out = std::collections::BTreeSet::new();
        for id in self.eval.store.live_ids() {
            if hide.contains(&self.eval.store.rec(id).rel) {
                continue;
            }
            out.insert(self.eval.store.key(&self.eval.h, id));
        }
        out.extend(self.eval.store.virtual_keys(&self.eval.h));
        out
    }

    /// Whether `query` names a value a tick staged into a lattice; the store is then given it, to be taken out of it.
    fn staged_given(&mut self, query: &str) -> bool {
        let Ok(lit) = self.one_lit(query) else { return false };
        let staged = self.eval.why_ground(&lit).is_ok_and(|p| self.eval.is_staged(lit.rel, p, &lit.args));
        if staged {
            self.eval.staged_from_cells();
            self.eval.store.dirty = true;
        }
        staged
    }

    /// The base fact a retraction names. Who gave the world's facts is written first where one of those rows is named.
    fn base_fact(&mut self, query: &str) -> Result<FactId, String> {
        if self.one_lit(query).is_ok_and(|l| l.rel == self.eval.v.asserted_by) {
            self.eval.settle_assertions();
        }
        let (id, key) = self.ground_fact(query, "retract")?;
        let Some(id) = id else { return Err(format!("no such fact: {key}")) };
        if !self.eval.store.rec(id).base() {
            return Err(format!("{key} is derived; retract its supports instead"));
        }
        let rec = self.eval.store.rec(id);
        let (rule, kp) = (self.eval.v.rule, self.eval.v.kernel_persp);
        if rec.persp == kp && self.eval.v.is_reserved(rec.rel) && brk!("rule_row_out_alone" => false; true) {
            if let Some(r) = self.eval.store.args(id).first().copied().filter(|r| r.as_atom().is_some()) {
                if self.eval.store.get(rule, kp, &[r]).is_some_and(|f| self.eval.store.alive(f)) {
                    return Err(format!("{key} is a row of a rule; a rule is taken out whole, by its text as written in the program (`edit` with the rule in `out`)"));
                }
            }
        }
        // (told again, it is a fact given)
        self.ticked.staged.remove(&key);
        Ok(id)
    }

    /// One ground literal, as the fact it names: the id when the store holds
    /// it, and the key either way so the caller is told WHICH fact was meant.
    /// A refusal names the verb, as the reference's does ("excise needs a
    /// ground fact", src/api.ts).
    fn ground_fact(&mut self, query: &str, verb: &str) -> Result<(Option<FactId>, String), String> {
        let lit = self.one_lit(query)?;
        // the ground check is `why`'s; only the refusal names this verb
        let p = self.eval.why_ground(&lit).map_err(|_| format!("{verb} needs a ground fact"))?;
        Ok((self.eval.store.get(lit.rel, p, &lit.args), fact_key(&self.eval.h, lit.rel, p, &lit.args)))
    }

    /// The fact `id` with its `asserted_by` rows, and the kernel's rows a load wrote for it alone: `edb(R)` when no
    /// other base fact of R stands, the `authority` rows of its book when no other base fact stands there and no rule
    /// names the book. A fresh load without the fact writes none of them. A row the program declared itself (its own
    /// `asserted_by` stands) stays, and so does every row where a seal withholds what would tell the two apart.
    fn doomed(&mut self, id: FactId) -> Vec<FactId> {
        let mut out = vec![id];
        let ft = self.fact_term(id);
        let (ab, edb, main, writes_to) = (self.eval.v.asserted_by, self.eval.v.edb, self.eval.v.main, self.eval.v.writes_to);
        let declared: Vec<(FactId, Term)> = self.eval.store.rel_all(&self.eval.h, ab).into_iter().map(|f| (f, self.eval.store.args(f)[0])).collect();
        out.extend(declared.iter().filter(|(_, t)| *t == ft).map(|(f, _)| *f));
        let withheld = crate::program::sealed_rels(&mut self.eval);
        if brk!("retract_keeps_edb" => true; withheld.contains(&ab)) {
            return out;
        }
        let (rel, persp) = (self.eval.store.rec(id).rel, self.eval.store.rec(id).persp);
        let mut marks: Vec<FactId> = Vec::new();
        let others = self.eval.store.rel_all(&self.eval.h, rel).into_iter().any(|f| f != id && self.eval.store.rec(f).base());
        if !self.eval.v.is_reserved(rel) && !others {
            marks.extend(self.eval.store.get(edb, main, &[Term::atom(rel)]));
        }
        if persp != main && !self.eval.h.name(persp).starts_with('$') && !withheld.contains(&writes_to) && !self.eval.store.book_holds_base(&self.eval.h, persp, id) {
            marks.extend(self.unnamed_book_marks(persp));
        }
        self.push_marks(&mut out, marks, &declared);
        out
    }

    /// The `authority` rows of an unnamed book (no rule or `writes_to`/`reads_from` row names it) for the kernel and
    /// the anonymous writer: what a load wrote for the book's facts.
    fn unnamed_book_marks(&mut self, persp: Sym) -> Vec<FactId> {
        let (authority, main, kernel_who, anon_who, writes_to, reads_from) =
            (self.eval.v.authority, self.eval.v.main, self.eval.v.kernel_who, self.eval.v.anon_who, self.eval.v.writes_to, self.eval.v.reads_from);
        let named = [writes_to, reads_from].into_iter().any(|r| self.eval.store.rel_all(&self.eval.h, r).into_iter().any(|f| self.eval.store.args(f)[1] == Term::atom(persp)));
        let mut marks = Vec::new();
        if !named {
            for w in [kernel_who, anon_who] {
                marks.extend(self.eval.store.get(authority, main, &[Term::atom(persp), Term::atom(w)]));
            }
        }
        marks
    }

    /// Pushes each of `marks` the store holds alive onto `out`, but for one the program also declared itself: its
    /// assertion written (`declared`), or noted to be.
    fn push_marks(&mut self, out: &mut Vec<FactId>, marks: Vec<FactId>, declared: &[(FactId, Term)]) {
        let noted: HashSet<FactId> = if marks.is_empty() { HashSet::new() } else { self.eval.pending_assert.iter().map(|n| n.0).collect() };
        for m in marks {
            let mt = self.fact_term(m);
            if self.eval.store.alive(m) && !declared.iter().any(|(_, t)| *t == mt) && !noted.contains(&m) {
                out.push(m);
            }
        }
    }

    /// `doomed` of a set of base facts taken out together, the facts themselves left out: the `asserted_by` rows
    /// written of them, and the kernel's marks a load wrote for the set alone (`edb(R)` where no base fact of R
    /// stands outside the set, a book's `authority` rows where none of the book does). Each relation and book is
    /// asked once, and each answer stops at the first fact outside the set: no relation is listed.
    fn doomed_of_set(&mut self, facts: &[FactId]) -> Vec<FactId> {
        let set: HashSet<FactId> = facts.iter().copied().collect();
        let (ab, edb, main, writes_to) = (self.eval.v.asserted_by, self.eval.v.edb, self.eval.v.main, self.eval.v.writes_to);
        let mut out: Vec<FactId> = Vec::new();
        // the rows already written: the pending ones are written of live facts only (`settle_assertions`)
        let mut declared: Vec<(FactId, Term)> = Vec::new();
        if self.eval.store.rel_count(ab) > 0 {
            let terms: HashSet<Term> = facts.iter().map(|&f| self.fact_term(f)).collect();
            for g in self.eval.store.rel_all(&self.eval.h, ab) {
                let t = self.eval.store.args(g)[0];
                if terms.contains(&t) {
                    out.push(g);
                }
                declared.push((g, t));
            }
        }
        let withheld = crate::program::sealed_rels(&mut self.eval);
        if brk!("retract_keeps_edb" => true; withheld.contains(&ab)) {
            return out;
        }
        let mut marks: Vec<FactId> = Vec::new();
        let rels: std::collections::BTreeSet<Sym> = facts.iter().map(|&f| self.eval.store.rec(f).rel).collect();
        for rel in rels {
            if !self.eval.v.is_reserved(rel) && !self.eval.store.base_outside(rel, None, &set) {
                marks.extend(self.eval.store.get(edb, main, &[Term::atom(rel)]));
            }
        }
        let books: std::collections::BTreeSet<Sym> = facts.iter().map(|&f| self.eval.store.rec(f).persp).collect();
        for persp in books {
            if persp != main && !self.eval.h.name(persp).starts_with('$') && !withheld.contains(&writes_to) && !self.eval.store.book_base_outside(persp, &set) {
                marks.extend(self.unnamed_book_marks(persp));
            }
        }
        self.push_marks(&mut out, marks, &declared);
        out
    }

    /// `$fact(rel, persp, args)` — how `asserted_by` names the fact it is about.
    fn fact_term(&mut self, id: FactId) -> Term {
        let r = self.eval.store.rec(id);
        let (rel, persp) = (r.rel, r.persp);
        let args = self.eval.store.args(id).to_vec();
        crate::reflect::fact_term(&mut self.eval.h, &self.eval.v, rel, persp, &args)
    }

    /// The literal a `why` is asked of, once it may be explained.
    pub fn why_lit(&mut self, query: &str) -> Result<reflect::Lit, String> {
        let lit = self.one_lit(query)?;
        self.ground_lit(&lit)?;
        self.rows_of_view(lit.rel)?;
        self.explaining()?;
        self.cone_holds(&lit)?;
        self.settle_if_provenance(&lit);
        Ok(lit)
    }

    /// `Rofl.why` (src/api.ts:841). The question is written in the SOURCE
    /// language, as `ask` is: a caller who can write a rule can write a why.
    pub fn why(&mut self, query: &str) -> Result<String, String> {
        let lit = self.why_lit(query)?;
        if let Some(t) = self.held_why(&lit, query, false) {
            return t;
        }
        Err(format!("{query}: a why mesh's rows cannot tell"))
    }

    /// The why mesh tells of the world it evaluated and holds, where it holds and was derived there.
    /// A fact that does not hold is refused with what to ask instead; a shrug is the answer.
    fn held_why(&mut self, lit: &reflect::Lit, query: &str, all: bool) -> Option<Result<String, String>> {
        let h = match self.eval.held.clone().filter(|h| h.explains(query)) {
            Some(h) => h,
            None => {
                // a world that keeps no derivations, or whose changes made a history the why goes through, is evaluated again keeping them, once, to say a why
                let mut f = self.fork();
                f.eval.mesh_kept = Err("evaluated again to keep its derivations");
                crate::mesh::WITNESS.store(true, std::sync::atomic::Ordering::Relaxed);
                let r = f.eval.run();
                crate::mesh::WITNESS.store(false, std::sync::atomic::Ordering::Relaxed);
                r.ok()?;
                let h = f.eval.held.clone().filter(|w| w.explains(query))?;
                self.eval.held = Some(h.clone());
                h
            }
        };
        self.why_by(&h, lit, query, all)
    }

    /// The why `h`, a world mesh evaluated, tells of `lit` asked as `query`, the refusals in the session's words;
    /// None where it does not tell it.
    pub fn why_by(&mut self, h: &crate::mesh::held::Held, lit: &reflect::Lit, query: &str, all: bool) -> Option<Result<String, String>> {
        let asked = without_comment(query);
        let (t, holds) = h.why(self, asked, all)?;
        if holds {
            // a proof that reads an answer open is told down to what the answer stands on, where a call finds it
            if reads_open(&t) && self.eval.demand.answers_open(lit.rel) {
                return Some(Ok(h.why_called(self, lit, all).unwrap_or(t)));
            }
            if reads_open(&t) {
                return Some(Ok(self.closed(&t, |s, l| h.why_called(s, l, all))));
            }
            return Some(Ok(t));
        }
        if !t.contains(" does not hold; try: whynot ") {
            // a shrug is the answer, and to a world without aggregates the reason there is none
            return Some(if self.eval.plain && !crate::mesh::why_partial(&t) { Err(t) } else { Ok(t) });
        }
        let called = self.eval.demand.answers_open(lit.rel);
        if called {
            // a relation answered on demand holds what its call unfolds to, which no row keeps
            if let Some(t) = h.why_called(self, lit, all) {
                return Some(Ok(t));
            }
            // and a call that read what a hole left unknown is a shrug, each unknown it read with its path
            let (_, w) = h.whynot(self, asked, &WhynotBounds::default())?;
            let mut lines = w.lines();
            if let Some(k) = lines.next().and_then(|l| l.strip_prefix("whynot ")).filter(|l| l.ends_with(": no answer, a shrug")) {
                let read: Vec<&str> = lines.take_while(|l| !l.starts_with("  rule ")).collect();
                return Some(Err(std::iter::once(k).chain(read).collect::<Vec<_>>().join("\n")));
            }
        }
        // the plain explainer's refusal names the question as it was asked
        if self.eval.plain || called {
            let k = t.split(" does not hold; try: whynot ").next().unwrap_or_default();
            return Some(Err(format!("{k} does not hold; try: whynot {query}")));
        }
        Some(Err(t))
    }

    /// `proof` with each answer it read open told by the call that finds it, where one does.
    pub(crate) fn closed(&mut self, proof: &str, called: impl Fn(&mut Session, &reflect::Lit) -> Option<String>) -> String {
        let mut out = Vec::new();
        for line in proof.lines() {
            let told = line.trim_start().strip_prefix("open ").and_then(|l| l.strip_suffix(" [builtin]")).and_then(|k| {
                let lit = self.why_lit(k).ok()?;
                called(self, &lit)
            });
            match told {
                Some(t) => {
                    let pad = &line[..line.len() - line.trim_start().len()];
                    out.extend(t.lines().map(|l| format!("{pad}{l}")));
                }
                None => out.push(line.to_string()),
            }
        }
        out.join("\n")
    }

    /// `why`, with every member of every aggregate cell it passes through,
    /// where `why` prints a digest of the first `WHY_MEMBERS`.
    pub fn why_all(&mut self, query: &str) -> Result<String, String> {
        let lit = self.why_lit(query)?;
        if let Some(t) = self.held_why(&lit, query, true) {
            return t;
        }
        Err(format!("{query}: a why mesh's rows cannot tell"))
    }

    /// THE EXPLAIN BRIDGE, and why it exists: `why` and `whynot` are host
    /// verbs, and a `.rofl` world cannot call one, so a property of their text
    /// had no world that could hold it. A program asks with
    /// `explain_request(Kind, Atom)` — `Kind` is `why`, `why_all` or
    /// `whynot`, `Atom` is `rel(args...)` in the main book — and after an
    /// evaluation this answers each, in key order, as
    /// `explained[$explain](Kind, Atom, I, "line")`, one row per line from
    /// I = 1, or one row at I = 0 carrying the refusal. `$explain` is a `$`
    /// ledger: a program reads it and cannot write it. The rows are base and
    /// tick-scoped; the caller evaluates again so rules can read them.
    /// Returns how many requests were answered.
    pub fn explain_requests(&mut self) -> Result<usize, String> {
        self.eval.store.unordered = false;
        // a plain program is evaluated again by the aggregate evaluator, whose
        // planner and explanations the reference answers these with
        if self.eval.plain {
            self.eval.cells.agg_forced = true;
            self.eval.reprepare();
            self.eval.store.dirty = true;
            let r = self.eval.ensure();
            let r = r.map_err(|h| describe(&h)).and_then(|_| self.answer_explain_requests());
            self.eval.cells.agg_forced = false;
            self.eval.reprepare();
            self.eval.store.dirty = true;
            return r;
        }
        self.answer_explain_requests()
    }

    fn answer_explain_requests(&mut self) -> Result<usize, String> {
        let (req, main) = (self.eval.v.explain_request, self.eval.v.main);
        let mut asks: Vec<(String, Term, Term)> = Vec::new();
        for f in self.eval.store.rel_persp(&self.eval.h, req, main) {
            let args = self.eval.store.args(f).to_vec();
            if args.len() != 2 {
                continue;
            }
            let k = self.eval.store.key(&self.eval.h, f);
            asks.push((k, args[0], args[1]));
        }
        asks.sort_by(|a, b| crate::term::cmp_js(&a.0, &b.0));
        let (why, why_all, whynot) = (self.eval.h.intern("why"), self.eval.h.intern("why_all"), self.eval.h.intern("whynot"));
        let mut rows: Vec<(Term, Term, i64, String)> = Vec::new();
        for (_, kind, atom) in &asks {
            let lit = match atom.kind() {
                TermK::Atom(rel) => Ok(reflect::Lit { rel, persp: Term::atom(main), persp_explicit: false, args: Vec::new(), temporal: reflect::Temporal::Now }),
                TermK::Func(i) => Ok(reflect::Lit {
                    rel: self.eval.h.fname(i),
                    persp: Term::atom(main),
                    persp_explicit: false,
                    args: self.eval.h.fargs(i).to_vec(),
                    temporal: reflect::Temporal::Now,
                }),
                _ => Err("an explain request names an atom: rel(args...)".to_string()),
            };
            let lit = lit.and_then(|l| self.eval.outside_cone(l.rel, l.persp, l.args.len()).map_or(Ok(l), Err));
            // the world mesh evaluated and holds tells it, as `rofl load --explain` does
            if let (Some(h), Ok(_)) = (self.eval.held.clone(), &lit) {
                let q = self.eval.h.canon(*atom);
                let told = match kind.as_atom() {
                    Some(k) if k == why || k == why_all => h.why(self, &q, k == why_all).map(|(t, _)| t),
                    Some(k) if k == whynot => h.whynot(self, &q, &EXPLAIN_WHYNOT_BOUNDS).map(|(_, t)| t),
                    _ => None,
                };
                if let Some(t) = told {
                    for (i, line) in t.lines().enumerate() {
                        rows.push((*kind, *atom, i as i64 + 1, line.to_string()));
                    }
                    continue;
                }
            }
            let e = match (lit, kind.as_atom()) {
                (Err(e), _) => e,
                (Ok(_), Some(k)) if k == why || k == why_all || k == whynot => "an explanation mesh's rows cannot tell".to_string(),
                _ => "the kinds of explanation are why, why_all and whynot".to_string(),
            };
            rows.push((*kind, *atom, 0, e));
        }
        let (rel, book) = (self.eval.v.explained, self.eval.v.explain_persp);
        for (kind, atom, i, line) in rows {
            let l = self.eval.h.string(&line);
            self.eval.store.add(&self.eval.h, rel, book, &[kind, atom, Term::int(i), l], F_BASE | F_TICK);
        }
        self.eval.store.dirty = true;
        Ok(asks.len())
    }

    /// BETWEEN TWO ROUNDS OF A WALK THE WORLD GOES COLD (docs/cli.md): the evaluated world is kept as a volume and
    /// mapped back, so what the rounds before brought in lies in the file and not on the heap, and the heap it held
    /// is given back. The world is the same fact for fact; only where it lives changes.
    fn cool_round(&mut self) -> Result<(), String> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = crate::tmp::at(&format!("rofl-round-{n}.vol")).to_string_lossy().to_string();
        let watched = crate::watch::leave(self);
        self.keep_volume(&path).map_err(|e| format!("{path}: {e}"))?;
        let opened = Session::open_volume(&path, self.eval.budget);
        let _ = std::fs::remove_file(&path);
        let mut s = opened?;
        let e = &self.eval;
        (s.eval.space, s.eval.mode, s.eval.retain_ticks, s.eval.cost.on_hot) = (e.space, e.mode, e.retain_ticks, e.cost.on_hot);
        s.eval.scans = std::mem::take(&mut self.eval.scans);
        (s.dangling, s.asks, s.captured) = (self.dangling, self.asks, self.captured.take());
        *self = s;
        crate::watch::arrive(self, watched);
        trim_heap();
        Ok(())
    }

    /// THE WORLD ASKS FOR FACTS IT DOES NOT HAVE (docs/cli.md, "A world that asks for its own input"). Each
    /// `scan_request(Kind, Path)` with a `scanner(Kind, Command)` and no `scan_done` or `scan_failed` row yet runs the
    /// command with the path as its last argument, all of them at once; what each prints is loaded as ROFL by delta,
    /// with `scan_done(Kind, Path, Clauses)` or `scan_failed(Kind, Path, Message)` beside it. The number of requests run:
    /// none means the world asks for nothing more.
    /// One round of what an evaluation asked of the outside: the scans it requests and the wants it sends, how many.
    pub fn requests_round(&mut self) -> Result<usize, String> {
        Ok(self.scan_requests()? + self.adapter_wants()?)
    }

    pub fn scan_requests(&mut self) -> Result<usize, String> {
        let main = self.eval.v.main;
        // each argument as written back (`js`, `"a.js"`) and as its text (`js`, `a.js`)
        let rows = |s: &mut Self, rel: &str, n: usize| -> Vec<Vec<(String, String)>> {
            let r = s.eval.h.intern(rel);
            s.eval.store.rel_persp(&s.eval.h, r, main).into_iter().map(|f| s.eval.store.args(f).to_vec()).filter(|a| a.len() == n).map(|a| {
                a.iter().map(|t| (s.eval.h.canon(*t), match t.kind() { TermK::Atom(x) | TermK::Str(x) => s.eval.h.name(x).to_string(), _ => s.eval.h.canon(*t) })).collect()
            }).collect()
        };
        let scanners: HashMap<String, String> = rows(self, "scanner", 2).into_iter().map(|r| (r[0].0.clone(), r[1].1.clone())).collect();
        let done: HashSet<(String, String)> = rows(self, "scan_done", 3).into_iter().chain(rows(self, "scan_failed", 3))
            .map(|r| (r[0].0.clone(), r[1].0.clone())).collect();
        let mut todo: Vec<((String, String), String)> = rows(self, "scan_request", 2).into_iter()
            .map(|r| ((r[0].0.clone(), r[1].0.clone()), r[1].1.clone())).filter(|(k, _)| !done.contains(k)).collect();
        todo.sort();
        todo.dedup();
        if todo.is_empty() {
            return Ok(0);
        }
        let was = crate::phase::enter(crate::phase::Phase::Scan);
        let runs: Vec<_> = todo.iter().map(|((kind, _), path)| {
            let cmd = scanners.get(kind).cloned();
            let path = path.clone();
            let inherit = SCANS_INHERIT.load(std::sync::atomic::Ordering::Relaxed);
            std::thread::spawn(move || run_scan(cmd.as_deref(), &path, inherit))
        }).collect();
        // while the scanners run, the world goes cold
        self.cool_round()?;
        let (mut src, mut cols) = (String::new(), false);
        let apart = CAPTURE_ONLY.load(std::sync::atomic::Ordering::Relaxed);
        for (((kind, path), text), run) in todo.iter().zip(runs) {
            let ran = run.join().unwrap_or_else(|_| Err("the scanner's thread failed".into()));
            let laid = ran.as_deref().ok().filter(|_| apart).and_then(crate::scan_parts::laid);
            let mut rec = scan_rec(kind, path, text, scanners.get(kind).cloned(), ran);
            if let (Some(c), Some((above, files))) = (self.captured.as_mut(), laid) {
                c.files.extend(files);
                rec.unit = above + rec.unit.trim_end().rsplit('\n').next().unwrap_or("") + "\n";
            }
            cols |= crate::rofl_parse::is_columns(&rec.unit);
            src.push_str(&rec.unit);
            self.eval.scans.push(rec);
        }
        crate::phase::enter(was);
        // a scanner that writes columns makes the whole of them columns, the others' text read as text there
        if cols { src.insert_str(0, &format!("{}\n", crate::rofl_parse::COLUMNS)); }
        self.load_delta(&src, None).map_err(|d| format!("a scanner's facts were refused: {}", few(&d, "; ")))?;
        Ok(todo.len())
    }

    /// The profile of the first evaluation, written once as facts of the book `profile` when a rule reads it
    /// (`Eval::profile_text`), loaded as a scanner's facts are: the rules that read it run in the round after, and the
    /// numbers are the evaluation's before that round.
    fn profile_wants(&mut self) -> Result<usize, String> {
        if self.profiled || !self.eval.profile_wanted() {
            return Ok(0);
        }
        self.profiled = true;
        let src = self.eval.profile_text();
        self.load_delta(&src, None).map_err(|d| format!("the profile's facts were refused: {}", few(&d, "; ")))?;
        Ok(1)
    }

    /// The scan requests that hold, each as its kind and path written back.
    pub fn scan_requests_held(&mut self) -> HashSet<(String, String)> {
        let main = self.eval.v.main;
        let r = self.eval.h.intern("scan_request");
        let rows: Vec<Vec<Term>> = self.eval.store.rel_persp(&self.eval.h, r, main).into_iter().map(|f| self.eval.store.args(f).to_vec()).filter(|a| a.len() == 2).collect();
        rows.into_iter().map(|a| (self.eval.h.canon(a[0]), self.eval.h.canon(a[1]))).collect()
    }

    /// The scan of `text` (its path, written back as `path`) for `kind` run again with `cmd`, the storeroom
    /// answering while what it read holds: what it brings, as `scan_requests` loads it.
    pub fn rescan(kind: &str, path: &str, text: &str, cmd: Option<String>) -> crate::engine::ScanRec {
        let ran = run_scan(cmd.as_deref(), text, true);
        scan_rec(kind, path, text, cmd, ran)
    }

    /// `rescan` as files: those the facts of the scan are in, beside what `rescan` says of it but them (`unit` is what the
    /// scan itself is told by, its `scan_done`). None where it is not kept, for it named nothing it read or failed.
    pub fn rescan_files(kind: &str, path: &str, text: &str, cmd: Option<String>) -> Option<(Vec<std::path::PathBuf>, crate::engine::ScanRec)> {
        let c = cmd.as_deref()?;
        let held = scan_again(c, Some(text), &scan_kept(c, text)?).ok()?;
        let mut rec = scan_rec(kind, path, text, cmd.clone(), Ok(held.head.clone()));
        rec.unit = format!("scan_done({kind}, {path}, {}).\n", held.facts());
        Some((held.paths(), rec))
    }

    /// `Rofl.whynot` (src/api.ts:927). `(holds, text)` — a literal that HOLDS
    /// is the answer, not an error, and says so in the same shape.
    ///
    /// THE WORLD IS SETTLED BEFORE THE QUESTION IS PARSED, in the reference's
    /// order (`ensure`, then `asked`), so a world that halts says so before a
    /// malformed question is refused — in both engines.
    ///
    /// A WALL MET WHILE DEMONSTRATING IS THE ANSWER: `holds: false` with the
    /// wall named (`wall: budget_exhausted`), as both of the reference's
    /// whynots give it (src/api.ts `whynot`, `describeHalt`) — a demand that
    /// unfolds without end has no demonstration, and saying which wall stopped
    /// it is the demonstration there is. The aggregate path answers every halt
    /// so; the plain one answers a wall and refuses the rest, as its evaluator
    /// throws them.
    pub fn whynot(&mut self, query: &str, b: &WhynotBounds) -> Result<(bool, String), String> {
        self.explaining()?;
        let lit = self.one_lit(query)?;
        self.rows_of_view(lit.rel)?;
        self.cone_holds(&lit)?;
        self.settle_if_provenance(&lit);
        if self.eval.held.as_ref().is_some_and(|h| h.witnessed() && !h.explains(query)) {
            self.eval.held = None;
        }
        self.held().and_then(|h| h.whynot(self, query, b)).ok_or_else(|| format!("{query}: a whynot mesh's rows cannot tell"))
    }

    /// `whynot` by file (`Eval::whynot_files`): a row for each file of `vols`,
    /// a key prefix and the file's name. A wall met is no table.
    pub fn whynot_files(&mut self, query: &str, b: &WhynotBounds, vols: &[(String, String)]) -> Result<Vec<WhynotFile>, String> {
        self.whynot_files_over(None, query, b, vols)
    }

    /// `whynot_files` over the rows of `held`, the world's own evaluation, where one is given: a session filled
    /// from it holds the facts given natively (in the column form) as no base fact, and an evaluation again of it
    /// would not find them.
    pub fn whynot_files_over(&mut self, held: Option<&crate::mesh::held::Held>, query: &str, b: &WhynotBounds, vols: &[(String, String)]) -> Result<Vec<WhynotFile>, String> {
        self.explaining()?;
        let lit = self.one_lit(query)?;
        self.rows_of_view(lit.rel)?;
        self.cone_holds(&lit)?;
        let rows = match held {
            Some(h) => h.whynot_files(&mut self.eval, &lit, b, vols, None),
            None => self.held().and_then(|h| h.whynot_files(&mut self.eval, &lit, b, vols, None)),
        };
        rows.ok_or_else(|| format!("{query}: a whynot mesh's rows cannot tell"))
    }

    /// `whynot` in one file of a corpus (`Eval::whynot_in`): the file by its node prefix.
    pub fn whynot_in(&mut self, query: &str, b: &WhynotBounds, file: &str) -> Result<WhynotFile, String> {
        self.explaining()?;
        let lit = self.one_lit(query)?;
        self.rows_of_view(lit.rel)?;
        self.cone_holds(&lit)?;
        let mut rows = self.held().and_then(|h| h.whynot_files(&mut self.eval, &lit, b, &[(file.to_string(), file.to_string())], Some(file))).ok_or_else(|| format!("{query}: a whynot mesh's rows cannot tell"))?;
        rows.pop().ok_or_else(|| format!("{query}: a wall met before the file"))
    }

    /// A `why` is of a ground literal, and is told so before the world is
    /// evaluated for it (src/api.ts `why` checks before `ensure`). The check
    /// is `Eval::why_ground`'s, the one `why_text` makes again on its own.
    fn ground_lit(&self, lit: &reflect::Lit) -> Result<(), String> {
        self.eval.why_ground(lit).map(|_| ())
    }

    /// `Rofl.ensure`: an explanation is of the settled world, so a world with
    /// unjudged facts in it is evaluated first, and a settled one is not
    /// evaluated again.
    fn settle(&mut self) -> Result<(), String> {
        self.eval.ensure().map(|_| ()).map_err(|h| describe(&h))
    }

    /// An explanation reads candidates in key order, as the reference does, whatever order the evaluation took.
    fn explaining(&mut self) -> Result<(), String> {
        self.settle()?;
        self.eval.store.unordered = false;
        Ok(())
    }

    /// One literal, parsed and lowered. `ask` open-codes the same first three
    /// lines because it goes on to read the columns; these two want the
    /// evaluator's `Lit` and nothing else.
    /// A question about a `derived_by` row reads the rows, so the deferred
    /// ones are written first, as `ask` does.
    fn settle_if_provenance(&mut self, lit: &reflect::Lit) {
        if lit.rel == self.eval.v.derived_by || lit.rel == self.eval.v.asserted_by {
            self.eval.settle_provenance();
        }
    }

    /// A question about a relation the cone of `asks` left out is refused, never answered from what the cone holds.
    fn cone_holds(&self, lit: &reflect::Lit) -> Result<(), String> {
        self.eval.outside_cone(lit.rel, lit.persp, lit.args.len()).map_or(Ok(()), Err)
    }

    /// Why a question is refused: its relation is outside the cone of `asks`.
    pub fn outside(&mut self, query: &str) -> Option<String> {
        let lit = self.one_lit(query).ok()?;
        self.eval.outside_cone(lit.rel, lit.persp, lit.args.len())
    }

    /// Whether a question's relation is answered on demand: it holds what a call unfolds to, which no row keeps.
    pub fn on_demand(&mut self, query: &str) -> bool {
        self.one_lit(query).is_ok_and(|l| self.eval.demand.answers_open(l.rel))
    }

    pub fn one_lit(&mut self, query: &str) -> Result<reflect::Lit, String> {
        self.eval.parse_lit(query)
    }

    /// A question's literal in its one spelling (a set's members in order, once each), as the world holds it.
    pub fn spelled(&mut self, query: &str) -> Option<String> {
        let lit = self.one_lit(query).ok()?;
        let mut out = String::new();
        reflect::canon_lit(&self.eval.h, &lit, &mut out);
        Some(out.strip_suffix("@now").map(String::from).unwrap_or(out))
    }

    fn lit_terms(&mut self, l: &rofl_parse::Lit) -> Result<(Sym, Sym, Vec<Term>), String> {
        let persp = match l.book {
            Book::Bare => self.eval.v.main,
            Book::Named(n) => n,
            Book::Var(n) => {
                return Err(format!(
                    "a book variable has nothing to bind to here: {}",
                    self.eval.h.name(n)
                ))
            }
        };
        let (h, v) = (&mut self.eval.h, &self.eval.v);
        let args: Vec<Term> = l.args.iter().map(|t| crate::program::canon_sets(h, v, *t)).collect();
        crate::program::check_query_sets(h, v, &args)?;
        Ok((l.rel, persp, args))
    }
}

/// THE STOREROOM OF SCANS (docs/cli.md): a scanner that names what it read, a `-- reads: PATH` line for each file
/// and directory, has its output kept under `$XDG_CACHE_HOME/rofl/scans` (else `~/.cache/rofl/scans`), each read
/// stamped; the same command for the same path is answered from there while every stamp still holds, and runs again
/// when one does not. A scanner that names nothing is always run. The world cannot tell the two apart.
///
/// A scan run again for a kept world (`rescan`) is told its stale output in `ROFL_SCAN_PREVIOUS`, a protocol between
/// the engine and a scanner, and may keep what it can of it (domains/cs/software/code/js/scanner/cli.ts keeps the ids of
/// the nodes it matches), and in `ROFL_SCAN_STALE` which of the paths it read have changed since, a line each, so that it
/// need read no other; what it prints then is kept apart, in parts (`scan_parts`), and answers only another `rescan`, so
/// a world evaluated from its files is the same whatever ran before it.
fn scan_kept(cmd: &str, path: &str) -> Option<std::path::PathBuf> {
    let home = std::env::var_os("XDG_CACHE_HOME").map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".cache")))?;
    let cwd = std::env::current_dir().ok()?;
    Some(home.join("rofl/scans").join(format!("{}.rofl", crate::store::fnv64(&format!("{}\0{cmd}\0{path}", cwd.display())))))
}

/// The world evaluated is a kept one taken on by delta: its scans run again are told their stale output, as `rescan`.
pub static SCANS_INHERIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What a scanner writes when run over `root`, the storeroom answering while what it read holds.
pub fn scan_text(cmd: &str, root: &std::path::Path) -> Result<String, String> {
    run_program(cmd, Some(&root.display().to_string()), None, false)
}

/// What a scanner read under `root` when run over it (its `-- reads: PATH` lines), the files alone, by path.
pub fn scanned_files(cmd: &str, root: &std::path::Path) -> Result<Vec<std::path::PathBuf>, String> {
    let out = run_program(cmd, Some(&root.display().to_string()), None, false)?;
    let mut files: Vec<std::path::PathBuf> = out.lines().filter_map(|l| l.strip_prefix("-- reads: ")).map(std::path::PathBuf::from).filter(|p| p.starts_with(root) && p.is_file()).collect();
    files.sort();
    files.dedup();
    Ok(files)
}

/// One scan run: the storeroom's answer while every stamp holds, else the command run with the path last.
fn run_scan(cmd: Option<&str>, path: &str, inherit: bool) -> Result<String, String> {
    run_program(cmd.ok_or("no scanner(Kind, Command) for this kind")?, Some(path), None, inherit)
}

/// ONE RUN OF A PROGRAM THE WORLD NAMES (docs/intents.md, phase 3): a scanner, the request its last argument, or an
/// exec adapter (src/adapter.rs), its batch on its standard input. Either is answered from the storeroom while every
/// stamp of what it said it read holds, and kept there when it said what it read.
/// A scanner named by a bare name the PATH does not hold is taken from beside the engine, where a package lays every
/// library's scanner (ts_tree, rs_tree), else from where cargo built it in the engine's own tree; never the engine
/// itself, which `rofl scan` names through the PATH.
fn beside_engine(prog: &str) -> std::path::PathBuf {
    let exe = format!("{prog}{}", std::env::consts::EXE_SUFFIX);
    let on_path = || std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(&exe).is_file()));
    if prog.contains(['/', '\\']) || on_path() { return prog.into(); }
    let me = std::env::current_exe().ok().and_then(|m| m.canonicalize().ok());
    let built = || Some(crate::md::installed_tree()?.join("domains/cs/software/code").read_dir().ok()?.flatten().map(|l| l.path().join("scanner").join(prog).join("target/release").join(&exe)));
    me.as_ref().and_then(|m| m.parent()).map(|d| d.join(&exe)).into_iter().chain(built().into_iter().flatten())
        .find(|c| c.is_file() && c.canonicalize().ok() != me)
        .unwrap_or_else(|| prog.into())
}

pub(crate) fn run_program(cmd: &str, arg: Option<&str>, input: Option<&str>, inherit: bool) -> Result<String, String> {
    let kept = scan_kept(cmd, arg.or(input).unwrap_or(""));
    if let Some(k) = kept.as_deref().filter(|_| inherit) {
        return scan_again(cmd, arg, k)?.text();
    }
    if let Some(out) = kept.as_deref().and_then(scan_fresh) {
        return Ok(out);
    }
    let out = run_told(cmd, arg, input, None, None)?;
    if let Some(k) = &kept {
        scan_keep(k, &out);
    }
    Ok(out)
}

/// The scan `cmd` of `arg` kept at `kept` run again, where what it read moved.
fn scan_again(cmd: &str, arg: Option<&str>, kept: &std::path::Path) -> Result<crate::scan_parts::Held, String> {
    crate::scan_parts::again(kept, |previous, stale| run_told(cmd, arg, None, previous, stale))
}

fn run_told(cmd: &str, arg: Option<&str>, input: Option<&str>, previous: Option<&std::path::Path>, stale: Option<&str>) -> Result<String, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut argv = cmd.split_whitespace();
    let prog = argv.next().ok_or("an empty command")?;
    let mut c = Command::new(beside_engine(prog));
    c.env_remove("ROFL_SCAN_PREVIOUS").env_remove("ROFL_SCAN_STALE");
    if let Some(p) = previous {
        c.env("ROFL_SCAN_PREVIOUS", p);
        stale.into_iter().for_each(|l| _ = c.env("ROFL_SCAN_STALE", l));
    }
    c.args(argv).args(arg).stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().map_err(|e| format!("{prog}: {e}"))?;
    let feed = child.stdin.take().zip(input.map(str::to_string)).map(|(mut i, text)| std::thread::spawn(move || {
        let _ = i.write_all(text.as_bytes());
    }));
    let o = child.wait_with_output().map_err(|e| format!("{prog}: {e}"))?;
    if let Some(f) = feed {
        let _ = f.join();
    }
    // (a scanner that could not read a part of what it was asked names it and gives the rest)
    let given = o.status.success() || o.status.code() == Some(2) && !refused(&String::from_utf8_lossy(&o.stdout)).is_empty();
    if !given {
        let err = String::from_utf8_lossy(&o.stderr);
        let how = o.status.code().map_or_else(|| "was killed".to_string(), |c| format!("exited {c}"));
        return Err(format!("{cmd} {how}: {}", err.lines().last().unwrap_or("")));
    }
    String::from_utf8(o.stdout).map_err(|_| format!("{prog} printed bytes that are not UTF-8"))
}

/// The line by which a scanner names a file or a folder it left out, with why.
pub(crate) const REFUSED: &str = "-- refused: ";

/// What the scan that wrote `out` left out, each with why.
pub fn refused(out: &str) -> Vec<String> {
    out.lines().filter_map(|l| l.strip_prefix(REFUSED)).map(str::to_string).collect()
}

/// What a scan of `path` left out, said on stderr.
pub fn say_refused(path: &str, refused: &[String]) {
    if !refused.is_empty() {
        eprintln!("not scanned under {path}, so the answers know nothing of it: {}", few(refused, "; "));
    }
}

/// What one scan brings, its `scan_done` or `scan_failed` row last, and what it read.
fn scan_rec(kind: &str, path: &str, text: &str, cmd: Option<String>, ran: Result<String, String>) -> crate::engine::ScanRec {
    let q = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let read = ran.as_ref().map_or(Vec::new(), |out| out.lines().filter_map(|l| l.strip_prefix("-- reads: ")).map(scan_path).collect());
    let unit = match ran {
        Ok(out) => {
            say_refused(path, &refused(&out));
            let n = crate::rofl_parse::scanned_facts(&out);
            format!("{out}\nscan_done({kind}, {path}, {n}).\n")
        }
        Err(e) => format!("scan_failed({kind}, {path}, {}).\n", q(&e)),
    };
    crate::engine::ScanRec { kind: kind.into(), path: path.into(), text: text.into(), cmd, read, unit }
}

/// A path a scanner named, from the directory the scan ran in.
fn scan_path(p: &str) -> String {
    std::env::current_dir().map_or_else(|_| p.to_string(), |d| d.join(p).to_string_lossy().into_owned())
}

/// The refusals of one text as a person reads them: a file of facts may be refused at every line for one reason.
pub fn few(said: &[String], sep: &str) -> String {
    const N: usize = 8;
    let more = if said.len() > N { format!("{sep}and {} more", said.len() - N) } else { String::new() };
    said[..said.len().min(N)].join(sep) + &more
}

/// The names in the directory `p`, a line each in their order, a directory's with a slash.
pub fn names_in(p: &std::path::Path) -> Option<String> {
    let mut names: Vec<String> = std::fs::read_dir(p).ok()?.flatten().map(|e| {
        let dir = e.file_type().is_ok_and(|t| t.is_dir());
        format!("{}{}", e.file_name().to_string_lossy(), if dir { "/" } else { "" })
    }).collect();
    names.sort();
    Some(names.join("\n"))
}

/// A file by its bytes, a directory by the names in it, nothing for a path that is gone; after it its length and change
/// time, by which one that stands as `was` says is not read again (one changed less than a second ago has none).
pub(crate) fn scan_stamp(p: &str, was: Option<&str>) -> String {
    let p = std::path::Path::new(p);
    let Ok(m) = std::fs::metadata(p) else { return "gone".into() };
    let at = m.modified().ok().filter(|t| t.elapsed().is_ok_and(|e| e.as_secs() >= 1)).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    let at = at.map_or_else(String::new, |t| format!("@{}.{}", m.len(), t.as_nanos()));
    if let Some(w) = was.filter(|w| !at.is_empty() && w.ends_with(&at)) {
        return w.into();
    }
    let sum = if m.is_dir() { names_in(p).map(|n| crate::store::fnv64(&n)) } else { std::fs::read(p).ok().map(|b| crate::store::fnv64(&String::from_utf8_lossy(&b))) };
    sum.map_or_else(|| "gone".into(), |s| s + &at)
}

/// Whether two stamps say the same bytes.
pub(crate) fn stamps_agree(a: &str, b: &str) -> bool {
    a.split('@').next() == b.split('@').next()
}

fn scan_fresh(kept: &std::path::Path) -> Option<String> {
    if crate::brk!("scan_inherited_answers_fresh" => true; false) {
        return crate::scan_parts::again(kept, |_, _| Err(String::new())).ok()?.text().ok();
    }
    let mut text = std::fs::read_to_string(kept).ok()?;
    let mut above = 0;
    for l in text.lines() {
        // (kept by an engine before: a scan run again)
        if l == "-- inherited" { return None }
        let Some(r) = l.strip_prefix("-- kept: ") else { break };
        let (stamp, p) = r.split_once(' ')?;
        if !stamps_agree(&scan_stamp(p, Some(stamp)), stamp) { return None; }
        above += l.len() + 1;
    }
    Some(text.split_off(above))
}

fn scan_keep(kept: &std::path::Path, out: &str) {
    let reads: Vec<&str> = out.lines().filter_map(|l| l.strip_prefix("-- reads: ")).collect();
    if reads.is_empty() { return; }
    let mut text: String = reads.iter().map(|p| format!("-- kept: {} {p}\n", scan_stamp(p, None))).collect();
    text.push_str(out);
    let tmp = kept.with_extension(format!("{}.tmp", std::process::id()));
    let _ = kept.parent().map(std::fs::create_dir_all);
    if std::fs::write(&tmp, text).is_ok() && std::fs::rename(&tmp, kept).is_ok() {
        crate::scan_parts::passed(kept);
    }
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn trim_heap() {
    extern "C" {
        fn malloc_trim(pad: usize) -> i32;
    }
    unsafe { malloc_trim(0) };
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
fn trim_heap() {}

/// Whether a question is several literals: a comma outside every bracket and string (`a(X), b(X)`).
fn joins(q: &str) -> bool {
    let (mut depth, mut quoted, mut escaped) = (0i32, false, false);
    for c in q.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => return true,
            _ => {}
        }
    }
    false
}

/// Whether a proof reads an answer open: a call it could not tell below.
pub fn reads_open(proof: &str) -> bool {
    proof.lines().any(|l| l.trim_start().starts_with("open "))
}


fn without_comment(q: &str) -> &str {
    let mut quoted = false;
    let b = q.as_bytes();
    for i in 0..b.len() {
        match b[i] {
            b'"' => quoted = !quoted,
            b'-' if !quoted && b.get(i + 1) == Some(&b'-') => return q[..i].trim_end(),
            _ => {}
        }
    }
    q
}
