//! The evaluator: semi-naive fixpoint, the front, the join, provenance.
//!
//! A port of `src/engine.ts` plus `src/rounds.ts`. `RoundEvaluation` is what
//! `src/api.ts` runs by default (`opts.evaluator ?? 'rounds'`, src/api.ts:181),
//! so it is what the corpus oracle was produced by and what `Mode::Rounds`
//! reproduces here; `Mode::Strata` is the stock path, and it is not decoration
//! — the kernel's own `safety.rofl` sub-evaluation runs under it.

use crate::store::Heights;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc as Rc;

use crate::cell::{Algebra, AggOp, IvFn, TagAlg, TagFault};
use crate::dense::dense_clauses;
use crate::reflect::*;
use crate::store::{
    fact_key, CellId, CellOwner, FactId, FxMap, FxSet, LatReg, PremRef, Store, F_BASE, F_FROZEN,
};
use crate::term::*;
use crate::walk::{any, fold, listed, say, Node as Part, Piece};

mod datastrat;
mod idset;
pub use idset::IdSet;
mod addition;
pub mod meter;
mod delta;
mod labeled;
mod joinplan;
mod vclosure;
mod alias;
pub mod judged;
mod view;
mod prov;
mod resume;
mod cost;
pub use cost::HEAP_PEAK;
pub(crate) mod par;
mod latkept;
mod want;
mod layer;
mod algebra;
mod books;
mod stages;

pub mod volumes;
pub use books::Books;
pub use algebra::RelAlgebra;
pub use latkept::Tok;
pub use cost::{PremSaid, RuleCost};
pub use cost::{CostState, Hot, PremCost};
use resume::Cut;
pub use addition::{AddDelta, PrepMark};
pub use delta::Delta;
pub use par::Split;

pub const MAX_DEPTH: usize = 512;
/// No row wall: the memory the process may use is the wall (f_the_memory_is_the_wall_and_a_wall_says_where_to_narrow).
/// The build of planted faults keeps the rows they were written against (scripts/agg_breaks.ts): a fault that runs away
/// is cut there in a second, not at the memory in an hour.
const BREAK_ROWS: i64 = if cfg!(feature = "breaks") { 500_000 } else { i64::MAX };
/// What a world cut by the disk wall may keep beyond it (the evaluation in flight, its cut): an eighth of the wall,
/// which a question verb leaves free (tests/disk.rs).
pub const CUT_ROOM: i64 = 8;
const POLICY_BUDGET: i64 = 20_000_000;

#[derive(Debug)]
pub enum Halt {
    /// A wall: `budget_exhausted` or `space_exhausted`, plus the rule that was
    /// holding the rows when the space wall was reached.
    Budget(&'static str, Option<Sym>),
    Strat(String, String),
    Bug(String),
    /// A descending pass has gathered what it came for (`narrow_descend`).
    Narrowed,
    /// A delta-first firing outgrew the space; it is solved again in written
    /// order, which holes or not as it always did (`joinplan.rs`).
    Overrun,
}

impl Halt {
    pub(crate) fn reject(msg: String) -> Halt {
        Halt::Strat(format!("program rejected: {msg}"), String::new())
    }
}

/// THE ANSWERS OF A CALL UNFOLDED TO ITS END, read by a call it covers while
/// the store stands as it was: indexed lazily by each position a covered call
/// binds, an answer open there beside every value.
#[derive(Clone)]
struct DoneTable {
}

pub struct ERule {
    pub id: Sym,
    pub clause: Clause,
    pub canon: String,
    pub safe: bool,
    pub has_neg: bool,
    /// An aggregate in the body: stratified like a negation, and fired only
    /// once every relation it reads is closed.
    pub has_agg: bool,
    /// A threshold `at_least` in the body: monotone, so not stratified; its
    /// inner positive relations (`thr_rels`) are triggers, and news on one
    /// fires the whole rule again.
    pub has_thr: bool,
    pub thr_rels: Vec<Sym>,
    /// The lattice relations it reads from outside their recursion
    /// (safety.rofl's `lattice_outer`): strict edges, fired once each is closed.
    pub lattice_outer: Vec<Sym>,
    /// The lattice whose close decides this rule's faults: the lattice it
    /// concludes into, or the first it reads inside its recursion.
    pub lat_close: Option<Sym>,
    pub pos_rels: Vec<Sym>,
    pub has_demand_prem: bool,
    /// A premise answered on demand unfolds, through demand-backed relations,
    /// into a rule that negates, aggregates or reads a lattice from outside:
    /// the unfolding reads what that rule reads strictly, so this rule is
    /// stratified like one that does (f_a_demand_premise_unfolds_a_negation_before_its_round).
    pub demand_strict: bool,
    pub trigger_rels: Vec<Sym>,
    pub plan: Vec<BodyElem>,
}

#[derive(Clone, Debug)]
pub struct Closure {
    pub rel: Sym,
    pub persp: Sym,
    pub edge: Sym,
    pub edge_persp: Sym,
    /// The book is a variable the three literals share (`R[B](X, Y) :- E[B](X, Y)`, what a declared tree lowers to): the
    /// closure is walked in each book the edges have, and `persp` and `edge_persp` are that book.
    pub by_book: bool,
    /// `E(X, Y)` is the path X to Y; false when the rules read it the other way.
    pub edge_fwd: bool,
    pub base: Sym,
    pub step: Sym,
    /// The step's plan reads R before E.
    pub r_first: bool,
    /// The step is right-linear, `R(X, Z) :- E(X, Y), R(Y, Z)`.
    pub right: bool,
}

/// Each relation concluded by exactly two rules of the closure shape.
fn find_closures(rules: &[Rc<ERule>], refused: &HashSet<Sym>) -> Vec<Closure> {
    let vars = |ts: &[Term]| ts.len() == 2 && ts[0].is_var() && ts[1].is_var() && ts[0] != ts[1];
    let plain = |l: &Lit| l.temporal == Temporal::Now && (l.persp.is_atom() || l.persp.is_var()) && vars(&l.args);
    fn pos(b: &BodyElem) -> Option<&Lit> {
        match b {
            BodyElem::Pos(l) => Some(l),
            _ => None,
        }
    }
    let mut by_head: HashMap<Sym, Vec<&Rc<ERule>>> = HashMap::new();
    for r in rules {
        by_head.entry(r.clause.head.rel).or_default().push(r);
    }
    let mut out = Vec::new();
    for (rel, rs) in by_head {
        if rs.len() != 2 || refused.contains(&rel) {
            continue;
        }
        let (a, b) = (rs[0], rs[1]);
        let (base, step) = if a.clause.body.len() == 1 { (a, b) } else { (b, a) };
        if base.clause.body.len() != 1 || step.clause.body.len() != 2 || base.has_demand_prem || step.has_demand_prem {
            continue;
        }
        let (bh, sh) = (&base.clause.head, &step.clause.head);
        let Some(e) = pos(&base.clause.body[0]) else { continue };
        if !plain(bh) || !plain(sh) || !plain(e) || e.rel == rel || bh.persp != sh.persp || refused.contains(&e.rel) {
            continue;
        }
        let by_book = bh.persp.is_var();
        if by_book && e.persp != bh.persp || !by_book && !e.persp.is_atom() {
            continue;
        }
        let edge_fwd = if e.args[0] == bh.args[0] && e.args[1] == bh.args[1] {
            true
        } else if e.args[1] == bh.args[0] && e.args[0] == bh.args[1] {
            false
        } else {
            continue;
        };
        let orient = |l: &Lit| if edge_fwd { (l.args[0], l.args[1]) } else { (l.args[1], l.args[0]) };
        let (Some(p), Some(q)) = (pos(&step.clause.body[0]), pos(&step.clause.body[1])) else { continue };
        let (rp, ep) = if p.rel == rel && q.rel == e.rel { (p, q) } else if q.rel == rel && p.rel == e.rel { (q, p) } else { continue };
        if !plain(rp) || !plain(ep) || rp.persp != bh.persp || ep.persp != e.persp {
            continue;
        }
        let (h0, h1) = (sh.args[0], sh.args[1]);
        let (e0, e1) = orient(ep);
        let left = rp.args[0] == h0 && e1 == h1 && rp.args[1] == e0 && e0 != h0 && e0 != h1;
        let right = e0 == h0 && rp.args[1] == h1 && e1 == rp.args[0] && e1 != h0 && e1 != h1;
        if !(left || right) {
            continue;
        }
        let r_first = step.plan.iter().find_map(|b| pos(b).map(|l| l.rel == rel)).unwrap_or(true);
        out.push(Closure {
            rel,
            persp: bh.persp.as_atom().unwrap_or(0),
            edge: e.rel,
            edge_persp: e.persp.as_atom().unwrap_or(0),
            by_book,
            edge_fwd,
            base: base.id,
            step: step.id,
            r_first,
            right,
        });
    }
    out.sort_by_key(|c| c.rel);
    out
}

/// One scan a world loaded: the request's kind and path (as written back, and the path's text), the command that
/// ran (none: no scanner for the kind), the paths the scanner named as read (none when it named nothing), and the
/// program text it brought, its `scan_done` or `scan_failed` row last.
#[derive(Clone, Debug, Default)]
pub struct ScanRec {
    pub kind: String,
    pub path: String,
    pub text: String,
    pub cmd: Option<String>,
    pub read: Vec<String>,
    pub unit: String,
}

#[derive(Default)]
#[derive(Clone)]
pub struct Front {
    pub keys: IdSet,
    pub by_rel: FxMap<Sym, IdSet>,
}

impl Front {
    fn note(&mut self, rel: Sym, id: FactId) {
        self.keys.insert(id);
        self.by_rel.entry(rel).or_default().insert(id);
    }
}

#[derive(Clone)]
struct Sol {
    s: Subst,
    prems: Vec<PremRef>,
}

/// A key that survives the derived layer being cleared, which a `FactId` does
/// not: the alternating fixpoint compares two rounds' fact SETS and each round
/// rebuilds the facts.
type FKey = (Sym, Sym, Box<[Term]>);

/// A lattice cell: relation, book, key (the head prefix).
type LatKey = (Sym, Sym, Box<[Term]>);
/// A value a subsumptive cell was given: the cell, and the arguments after
/// the key.
type SubVal = (LatKey, Box<[Term]>);

/// A SUBSUMPTIVE RELATION (docs/aggregates.md, "Subsumption, as built"): its
/// key length and its dominance rules, each with its body planned with the
/// two facts' variables bound. Its cell at a key is the antichain its rules
/// leave: every value no other value it was given dominates.
pub struct Sub {
    pub arity: usize,
    pub keylen: usize,
    pub doms: Vec<(DomRule, Vec<BodyElem>)>,
    /// The relations its dominance bodies read: closed before any of its
    /// values is compared, strictly below it.
    pub reads: Vec<Sym>,
}

/// ONE DESCENDING PASS over the widened cells (`narrow_descend`): each cell
/// of `frozen` stands at its value and takes no contribution, `fresh` is the
/// join of the contributions its rules make from those values, and `left`
/// the relations of `frozen` that have not closed yet.
#[derive(Clone)]
struct Narrowing {
}

/// A builtin that failed for an error in a rule a lattice decides, held until
/// that lattice (`close`) closes: applied then if every fact the failed
/// derivation read still stands, all of them judged before any is applied.
/// `what` is what the failure leaves unknown (the conclusion it was for),
/// `rule` the rule hole it writes.
#[derive(Clone)]
struct LatFault {
}

/// What a hole leaves unknown in a lattice's recursion: a cell's value, every
/// cell or tuple of a relation (the key was not bound), or whether a tuple of
/// another relation holds. Whatever a rule concludes from one is unknown too
/// (`poison`).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Unknown {
    Cell(LatKey),
    Rel(Sym),
    Tuple(Sym, Sym, Box<[Term]>),
}

impl Unknown {
    fn rel(&self) -> Sym {
        match self {
            Unknown::Cell(k) => k.0,
            Unknown::Rel(r) => *r,
            Unknown::Tuple(r, _, _) => *r,
        }
    }
}

/// WHERE A SHRUG COMES FROM (docs/aggregates.md, "Shrugs, as built"): an
/// unknown, or the target of a hole row. `unk_edges` holds each child with a
/// parent it was reached from; a hole target with no parent is a root.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Node {
    Unk(Unknown),
    Hole(Term),
}

#[derive(Default, Clone)]
struct Assumption {
}

#[derive(Default, Clone)]
pub struct RuleAnswer {
    pub unsafe_rules: Vec<Sym>,
    pub demand_rels: Vec<Sym>,
    pub trigger: HashMap<Sym, Vec<Sym>>,
    pub late: Vec<Sym>,
    pub reads_provenance: bool,
    /// safety.rofl's refusals of an aggregate, `(rule, reason)`.
    pub agg_refused: Vec<(Sym, Sym)>,
    /// `(rule, at)`: an aggregate whose empty group is a sealed zero.
    pub empty_zero: HashSet<(Sym, u32)>,
    /// Some rule reads `agg_member` or `agg_member_prem`, so they are written.
    pub reads_members: bool,
    /// safety.rofl's refusals of a lattice declaration, `(relation, reason)`.
    pub lattice_refused: Vec<(Sym, Sym)>,
    /// Rule -> the lattice relations it reads from outside their recursion:
    /// strict edges, like a negation's.
    pub lattice_outer: HashMap<Sym, Vec<Sym>>,
    /// Some rule reads `lattice_member` or `lattice_member_prem`.
    pub reads_lattice_members: bool,
    /// Some rule reads `dominated_by`.
    pub reads_dominated: bool,
}

/// An aggregate element, planned once per rule by `prepare`. Indices, not
/// names, so a renamed clause reads its own variables through them.
pub struct AggPlan {
    pub op: AggOp,
    /// The inner body in the order it is solved, as indices into `Agg::body`.
    pub inner_order: Vec<usize>,
    /// Indices into `Agg::shared` bound before the aggregate: the correlation.
    pub corr: Vec<usize>,
    /// The rest of `Agg::shared`: the group variables it binds.
    pub group: Vec<usize>,
    /// What it reads, in `premise_agg` order.
    pub rels: Vec<Sym>,
    pub empty_zero: bool,
}

/// The reason safety.rofl gives, as a sentence both engines use.
pub fn agg_refusal_text(reason: &str, rel: Option<&str>) -> String {
    match reason {
        "sum_needs_key" => "sum needs its projection key: sum(V ; K : body); without K two equal contributions would be one".into(),
        "key_on_count" => "count takes no key: the counted terms are the key, count(K1, K2 : body)".into(),
        "key_on_idempotent" => "min, max, or and and take no key: equal values merge anyway".into(),
        "one_value" => "this aggregate takes exactly one value".into(),
        "count_needs_a_term" => "count needs the terms it counts".into(),
        "member_unbound" => "the aggregate's body does not bind every term it counts, sums or groups by".into(),
        "unsafe" => "the rule is not range-restricted, so its aggregate would be unfolded at a call site before its input is closed".into(),
        "reads_live_kernel" => format!(
            "an aggregate cannot read {}: the kernel writes it while the evaluation runs, so no round closes it",
            rel.unwrap_or("that relation")
        ),
        "demand_head" => "its aggregate would be unfolded at a call site (the rule concludes a demand-backed relation)".into(),
        "key_on_threshold" => "at_least takes no key: the counted terms are the key, at_least(N, K1, K2 : body)".into(),
        "threshold_needs_a_term" => "at_least needs the terms it counts".into(),
        "holistic_needs_key" => "median and quantile need their projection key: median(V ; K : body), quantile(P, V ; K : body); \
            without K two equal values would be one member".into(),
        "param_and_value" => "quantile and rank take two terms before their body: quantile(P, V ; K : body), rank(S, V : body)".into(),
        "rank_key_arity" => "a rank over a tuple takes a key for every subject: rank(S1, S2 ; K1, desc(K2) : body)".into(),
        "threshold_lattice" => "a threshold may count only what no open lattice can still supersede or withdraw: it neither \
            reads a lattice (or what rests on one) before that lattice closes, nor concludes one, nor sits inside one's recursion; \
            read the lattice through a rule of its own, above it".into(),
        "lattice_arity" => "it writes a lattice relation at an arity other than its declaration's".into(),
        "lattice_two_algebras" => "its head is a lattice of one operation and its value a body aggregate of another: a relation has one algebra".into(),
        "lattice_negated" => "it negates a lattice relation inside that relation's recursion: a non-monotone read comes only from a higher stratum".into(),
        "set_pattern" => format!(
            "{}; this head's relation is no join lattice",
            crate::program::set_pattern_reason("the value of its head")
        ),
        "join_value_off_carrier" => "it reads a join lattice with a value no value of its carrier can match, so the literal \
            could never hold: a union's value is `set(E, ...)`, a hull's `iv(Lo, Hi)` with Lo <= Hi, a bitor's an integer of [0, 2^60); \
            the slot takes a variable, such a value, `set(T)` or `iv(A, B)` of variables and integers (`ninf` a low end, `inf` a high one)".into(),
        "lattice_unwidened" => "it computes a hull's value from that hull's own value by an interval function (ivadd, ivsub, ivmul, ivmeet) \
            inside its recursion, and no relation on that cycle declares a widening, so nothing bounds how often the value can grow: \
            declare one, `lattice p(K, hull I) widen N.`".into(),
        "unbounded_in_recursion" => "it makes an unbounded value inside its recursion: a builtin marked unbounded (concat, hash) makes a value the program did not hold, and a rule that calls one may not read a relation that depends on its own head, or the values could grow without end, unless that read walks an edge of a declared tree; call it below the recursion, or walk a tree".into(),
        "order_nonmonotone" => "it reads a relation with a declared order inside its recursion, or concludes one, and is not monotone in that order: a value of an ordered relation may flow only into a value of a head that improves the same way (directly, or through X is V + E, V - E, E - V, min(V, E), max(V, E)) and into a comparison that stays true as the value improves (V < N for min, V > N for max); under pareto each value moves on its own, and under lex only the first value, strictly (+, - or a copy), may be compared, and each later value goes only into the value at its own place of a lex head whose first value is computed from the first one read".into(),
        "lattice_nonmonotone" => "it reads a lattice relation inside its recursion and is not monotone in the value: the value may flow only into \
            a lattice head's value (directly, or through X is V + E, V - E, E - V, min(V, E), max(V, E)) in the direction that head improves, or into a comparison \
            that stays true as the value improves (D < N for min, D > N for max, B = true for or, B = false for and); a join's value \
            (union, hull, bitor) only into a head of the same join or as S in `E in S` and `A subset S`, and a hull's through \
            an interval function, X is ivadd(V, E), ivsub(V, E), ivsub(E, V), ivmul(V, K), ivmeet(V, E)".into(),
        "tag_weight_reads_tag" => "its head's tag is its weight, and the weight reads a tag of the body the engine multiplies in \
            (⊗ through the body), so that tag would count twice: leave the head's tag a variable the body does not bind, \
            and the engine writes the ⊗ of the body's tags (docs/aggregates.md, \"Tags, as built\")".into(),
        "tag_arity" => "it writes or reads a tagged relation at an arity other than its declaration's".into(),
        other => format!("safety.rofl refused it ({other})"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Rounds,
    Strata,
}

/// `StagedFact` (src/engine.ts:55). The head AND the firing that concluded it:
/// the boundary installs the head, and then writes the witness and the
/// `derived_by` row from the rule and the premises — dated to the tick being
/// ENTERED, not the one that derived it (src/api.ts:1061).
#[derive(Clone)]
pub struct StagedFact {
    pub rel: Sym,
    pub persp: Sym,
    pub args: Vec<Term>,
    pub rule: Sym,
    pub prems: Vec<PremRef>,
}

/// A staged fact with the alternative premises each other rule gave it.
pub type StagedAlts = (StagedFact, Vec<(Sym, Vec<PremRef>)>);

/// `Rofl.tickAdvance`'s answer (src/api.ts:1038).
pub struct TickOutcome {
    pub advanced: bool,
    pub quiescent: bool,
    pub partial: bool,
}

/// THE MEMORY WALL (CLAUDE.md, the goal: where memory runs out, the engine says so; it does not die). The process
/// sets `MEMORY_FULL` while what it uses is near what it may (bin/rofl/memory.rs); an evaluation stops at its next
/// check as at the step budget, its hole `memory_exhausted`, and `MEMORY_STOPPED` tells the caller it did.
/// The heap's live bytes, told by the binary's counting allocator (bin/rofl/seed.rs); 0 where nothing counts.
pub static HEAP_LIVE: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
pub static MEMORY_FULL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// THE DATA ON DISK. Where the binary's allocator can put a large block in a file of the temporary directory mapped
/// shared (`LARGE_TO_DISK`, bin/rofl/seed.rs), the memory wall met the first time moves the columns there and sets
/// `DATA_ON_DISK` instead of stopping: from then on every column (a block written at its end and only read after,
/// `arena::appended`) lies on disk, its pages the system's to write back and read again; the tables, written
/// anywhere, stay in the heap.
pub static LARGE_TO_DISK: std::sync::OnceLock<fn() -> usize> = std::sync::OnceLock::new();

/// What was freed given back to the system, by the binary that owns the allocator (bin/rofl/main.rs).
pub static GIVE_BACK: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// Whether the block at a pointer lives in a file on disk; set by the binary that owns the allocator (bin/rofl/seed.rs).
pub static ON_DISK: std::sync::OnceLock<fn(*const u8) -> bool> = std::sync::OnceLock::new();

pub fn on_disk(p: *const u8) -> bool {
    ON_DISK.get().is_some_and(|f| f(p))
}
pub static DATA_ON_DISK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The bytes of columns the wall moved to disk.
pub static LARGE_MOVED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// THE PAGES SEALED. With the data on disk, the wall met asks the pages core to seal its indexes (`SEAL_PAGES`): what
/// they hold is copied once into a layer written only then, so a column that lies on disk, and the index goes on
/// in a new layer above it. It is asked again while what a seal would move (`PAGES_SEALABLE`, said at each round)
/// is a sixteenth of the memory it may use; else the world is cooled.
pub static SEAL_PAGES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static PAGES_SEALABLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// How often the watcher looks at the memory, in milliseconds: 20, or `ROFL_WATCH_MS` (a test sets it to 1).
pub fn watch_every_ms() -> u64 {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MS.get_or_init(|| std::env::var("ROFL_WATCH_MS").ok().and_then(|v| v.parse().ok()).filter(|&m| m > 0).unwrap_or(20))
}

/// THE SPILL (the mesh engine; bin/rofl/seed.rs, mesh/spill.rs). Past the memory it may use, a world is not
/// stopped while there is disk: what it wrote once and only reads after (a column, `arena::appended`) goes to files
/// of the spill directory mapped shared, whose pages the system writes back, drops and reads again, and the heap
/// keeps the rest. The bytes the spill ever wrote, the bytes on disk now and at most.
pub static SPILL_WRITTEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static SPILL_HELD: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
pub static SPILL_PEAK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// A spill file could not be had: the disk under the spill directory is full (or keeps no more than its reserve).
/// Only then does the memory wall stop the mesh engine.
pub static SPILL_DISK_FULL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The process spills past the wall (the mesh engine sets it): the kernel's evaluation it runs (a world loaded) puts
/// its columns on disk at the wall and goes on, and stops there only when the disk is full too.
pub static WALL_SPILLS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The smallest column a spill puts on disk: 64 KiB, or `ROFL_SPILL_MIN` bytes (a test sets it to the least there is: a node of the map
/// that tells the blocks on disk must stay in the heap, or its lock is taken twice).
pub fn spill_min() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("ROFL_SPILL_MIN").ok().and_then(|v| parse_bytes(&v)).map_or(64 << 10, |n| n.clamp(1024, 1 << 20) as usize))
}
/// The free space the engine never takes from a disk it writes: a kept world stops above it, and so does the spill.
pub const DISK_FLOOR: u64 = 5 << 30;
/// The free space a spill leaves on its disk: `DISK_FLOOR`, or `ROFL_SPILL_RESERVE` bytes.
pub fn spill_reserve() -> u64 {
    static N: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    (*N.get_or_init(|| std::env::var("ROFL_SPILL_RESERVE").ok().and_then(|v| parse_bytes(&v)).map_or(DISK_FLOOR, |n| n.max(0) as u64))).max(SPILL_KEEPS.load(std::sync::atomic::Ordering::Relaxed))
}
/// Makes the disk of the spill have this many bytes free where it can (bin/rofl/kept.rs: the oldest kept worlds nobody
/// has open go), and says whether it has. The kept worlds and their bytes it took.
pub static MAKE_WAY: std::sync::OnceLock<fn(u64) -> bool> = std::sync::OnceLock::new();
pub static WAY_WORLDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static WAY_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Room for `bytes` more of the spill above its floor, made if it can be. A run that leaves more than the floor by its
/// own word (`SPILL_KEEPS`) stops at that and takes nothing.
pub fn way_for(bytes: u64) -> bool {
    let floor = spill_reserve();
    SPILL_KEEPS.load(std::sync::atomic::Ordering::Relaxed) < floor && MAKE_WAY.get().is_some_and(|w| w(bytes.saturating_add(floor)))
}
/// What a run leaves free beyond that, where it says so (`mesh::spill::keep_half`).
pub static SPILL_KEEPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The directory spill files are made in (and unlinked from at once): the temporary one (`TMPDIR`), or `/var/tmp`
/// where that is a file system in memory.
pub fn spill_dir() -> &'static std::path::Path {
    static D: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    D.get_or_init(|| {
        let t = std::env::temp_dir();
        // (a temporary directory in memory is no place to spill to: /var/tmp, which is on disk, where it is)
        if in_memory(&t) && !in_memory(std::path::Path::new("/var/tmp")) {
            return std::path::PathBuf::from("/var/tmp");
        }
        t
    })
}

/// Whether the directory is a file system held in memory (tmpfs, ramfs: Linux).
#[cfg(target_os = "linux")]
fn in_memory(p: &std::path::Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(p.as_os_str().as_bytes()) else { return false };
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: a valid C string and a zeroed statfs written by the call
    (unsafe { libc::statfs(c.as_ptr(), &mut st) } == 0) && matches!(st.f_type as i64, 0x0102_1994 | 0x8584_58f6)
}
#[cfg(not(target_os = "linux"))]
fn in_memory(_: &std::path::Path) -> bool {
    false
}
/// A size as `ROFL_MEMORY` and the spill's knobs take it: bytes, or a number with K, M, G or T (powers of 1024).
pub fn parse_bytes(s: &str) -> Option<i64> {
    let s = s.trim();
    let (num, mul) = match s.char_indices().find(|(_, c)| c.is_ascii_alphabetic()) {
        Some((i, _)) => {
            let unit = s[i..].trim_end_matches(['b', 'B', 'i']).to_ascii_uppercase();
            let m: i64 = match unit.as_str() { "" => 1, "K" => 1 << 10, "M" => 1 << 20, "G" => 1 << 30, "T" => 1 << 40, _ => return None };
            (&s[..i], m)
        }
        None => (s, 1),
    };
    let n: f64 = num.trim().parse().ok()?;
    (n >= 0.0).then_some((n * mul as f64) as i64)
}
pub static MEMORY_STOPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static MEMORY_USED: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
pub static MEMORY_LIMIT: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Where the system takes the memory back by killing (bin/rofl/memory.rs); 0 where nothing measures.
pub static MEMORY_EDGE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Whether a quarter of the memory the process may use is used: from there on what takes less of it is worth its time
/// (mesh/pack.rs, and blocks given back to the system at once), and a small world does not pay for it.
pub fn memory_matters() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    let may = MEMORY_LIMIT.load(Relaxed);
    may > 0 && MEMORY_USED.load(Relaxed) >= may / 4
}

/// What of `MEMORY_USED` is this process's own; the rest is other processes' under the same limit.
pub static MEMORY_OWN: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Whose limit the wall is, said by the watcher: a cgroup's (a container's), the machine's, the shell's (`ulimit`).
pub static MEMORY_WHOSE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// The threads this process may use, taken by every evaluation: the cores the system gives it (its affinity and its
/// cgroup's share on Linux), and no more than `ROFL_JOBS`, which is how a system with neither (macOS) is told. Said
/// once where they are fewer than the machine's.
pub fn cores() -> usize {
    static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CORES.get_or_init(|| {
        let given = std::thread::available_parallelism().map_or(1, |n| n.get());
        let asked = std::env::var("ROFL_JOBS").ok().and_then(|v| v.parse::<usize>().ok()).filter(|&n| n > 0);
        let n = given.min(asked.unwrap_or(given));
        #[cfg(unix)]
        {
            // SAFETY: sysconf has no preconditions.
            let whole = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) } as usize;
            if n < whole {
                eprintln!("workers: {n} of this machine's {whole} cores ({})", if n < given { "ROFL_JOBS" } else { "what the system lets this process use" });
            }
        }
        n
    })
}

/// The memory wall said whole: whose limit it is, what this process and the others under it hold, and what to do.
pub fn memory_said() -> String {
    use std::sync::atomic::Ordering::Relaxed;
    let whose = MEMORY_WHOSE.lock().unwrap().clone();
    let whose = if whose.is_empty() { "the memory this process may use" } else { &whose };
    let may = MEMORY_LIMIT.load(Relaxed);
    if SPILL_DISK_FULL.load(Relaxed) {
        let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
        return format!(
            "THE DISK RAN OUT, THEN THE MEMORY: past {:.1} GB of memory the run goes on in {}, where {:.1} GB of it lay at most, and it leaves {:.1} GB there free; free more of that disk and ask again, ask over fewer files, or raise {whose}",
            gb(may.max(0) as u64), spill_dir().display(), gb(SPILL_PEAK.load(Relaxed).max(0) as u64), gb(spill_reserve())
        );
    }
    memory_sentence(whose, MEMORY_USED.load(Relaxed), may, MEMORY_OWN.load(Relaxed))
}

pub fn memory_sentence(whose: &str, used: i64, may: i64, own: i64) -> String {
    let gb = |b: i64| if b < 1 << 30 { format!("{} MB", b >> 20) } else { format!("{:.1} GB", b as f64 / (1u64 << 30) as f64) };
    if may <= 0 {
        return format!("{whose} ran out");
    }
    let own = own.clamp(0, used.max(0));
    let others = used - own;
    let todo = if others > own {
        "other processes hold most of it: free memory there or raise the limit, and ask again; this question alone did not fill it"
    } else {
        "this process holds most of it: ask over fewer files, or raise the limit"
    };
    format!("{whose} is reached: {} in use against the wall at {} (the limit less what is kept back before the kill), {} of it this process's and {} other processes'; {todo}", gb(used), gb(may), gb(own), gb(others))
}
/// In a child forked from this process: the threads kept for `spread` stayed in the parent.
pub fn forked() {
    par::forget_threads();
}

/// Whether `dirty` bytes written and not yet on disk would take half the room left before the edge: a cgroup counts
/// its page cache against its limit. Without a measure, the system's own writeback bounds them.
pub fn no_room_for(dirty: usize) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    let edge = MEMORY_EDGE.load(Relaxed);
    edge > 0 && dirty as i64 * 2 > edge - MEMORY_USED.load(Relaxed)
}
/// The steps and the rows a session served is given where nobody says less.
pub const DEFAULT_BUDGET: i64 = 200_000_000;
pub const DEFAULT_SPACE: i64 = if cfg!(feature = "breaks") { 500_000 } else { i64::MAX };
/// The steps every evaluation of the process has taken, told a thousand at a time: what a run's progress line says moved.
pub static STEPS_DONE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// The rows the joins of every worker read so far, beside `STEPS_DONE`: what a firing cost to find.
pub static READS_DONE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

#[derive(Clone)]
pub struct Eval {
    pub wall: WallState,
    pub h: Heap,
    pub v: Vocab,
    pub store: Store,
    pub budget: i64,
    pub space: i64,
    /// The disk wall: the bytes a volume of the world may take (`disk_bytes`), checked with the steps, so it falls
    /// where a step wall falls and is gone on from as one is (`resume.rs`); `disk_hit` says the last wall was it.
    pub disk: i64,
    disk_hit: bool,
    /// the last wall was the memory wall (`MEMORY_FULL`)
    memory_hit: bool,
    /// the bytes of the solutions of the firing being concluded not yet concluded, which a cut keeps
    disk_held: i64,
    /// Set from outside while an evaluation runs (the clock or the heap of a caller's limit): the evaluation stops as at its step budget.
    pub halt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// WHICH RULE IS FIRING, and how many index probes each one has asked for.
    ///
    /// `argm_calls` on the store is the aggregate, and it is what showed that
    /// time now tracks the number of probes rather than the size of the world
    /// (2.19, 2.27, 2.19, 2.25 microseconds a call across 8 to 64 files of
    /// eslint/lib). The aggregate says the engine is linear in the work it is
    /// asked to do; it cannot say WHICH RULE is asking for more of it as the
    /// corpus grows, and that question belongs to the rules.
    ///
    /// A field rather than a threaded argument, which is the same shape
    /// scanners/eval_cost.ts uses on the reference side: `fire_rule` sets it
    /// and restores it, so a probe is attributed to whichever rule's body is
    /// being solved, including through demand unfolding.
    pub cur_rule: Option<Sym>,
    pub cost: CostState,
    /// Each scan this world loaded (`Session::scan_requests`). What a kept world is stale by besides its files, and
    /// what a delta takes again when one of them moves (docs/cli.md).
    pub scans: Vec<ScanRec>,
    pub add: AddState,
    pub ds: DsState,
    pub vc: VClosureState,
    /// The rules the aliases read from their sources lower to (engine/alias.rs), not fired: before they are planned,
    /// and planned; each rewritten reader's body as written; why an alias is rows; the dropped columns named so far.
    alias_drules: Vec<DRule>,
    pub(crate) view_drules: Vec<DRule>,
    view_rels: HashSet<Sym>,
    /// The relations the question of this run asks, where the world does not say it (`asks`).
    pub asked_views: Vec<String>,
    /// The facts taken out that name the rules a run evaluates (`asks`, `explain_request`), by key (`Session::asks_gone`).
    pub asks_out: std::collections::BTreeSet<String>,
    pub view_reason: Vec<String>,
    /// The facts a world read in column form holds beside the store: their relation and book.
    pub facts_apart: Vec<(Sym, Sym)>,
    /// Of each declared view, the books facts of it were given in when the program was prepared.
    view_given: Vec<(Sym, Vec<Sym>)>,
    view_turns: HashSet<Sym>,
    alias_rules: Vec<Rc<ERule>>,
    alias_orig: HashMap<Sym, Clause>,
    pub alias_reason: Vec<String>,
    pub rounds: Vec<(u64, u64)>,
    /// How a premise's matching is split over threads (engine/par.rs), the premises matched by that path, and those
    /// it gave back to the written one.
    pub par: par::Split,
    pub par_levels: u64,
    pub par_given_back: u64,
    pub clo: ClosureState,
    pub naive: bool,
    pub mode: Mode,
    pub steps: i64,
    pub rows: i64,
    pub peak_rows: i64,
    pub diags: Vec<String>,
    pub rules: Vec<Rc<ERule>>,
    /// Each rule's place in `rules`, by id.
    rule_at: HashMap<Sym, usize>,
    pub well_founded: bool,
    hole_id: Term,
    active: Vec<Rc<ERule>>,
    staged: HashMap<FKey, StagedFact>,
    /// The other firings that staged a fact, kept while a lattice could
    /// still withdraw what the first one read (`settle_staged`).
    staged_alts: HashMap<FKey, Vec<(Sym, Vec<PremRef>)>>,
    pub why: WhyState,
    /// The steps the additions by delta spent since the caller zeroed it, which `steps` (the last evaluation's) does not count.
    pub added_steps: i64,
    /// The relations the last full pass evaluated again although the world held them whole before it.
    pub again: Vec<Sym>,
    alias_fresh: u32,
    /// While a rule is rewritten by the preparation, the count of the variables it was given, from 0 for each rule: a rule's
    /// rewriting is then the same in every preparation, and safety.rofl's judgment of the program is kept from one to the next.
    rule_fresh: Option<u32>,
    pub lat: LatticeState,
    pub demand: DemandState,
    unk: UnknownState,
    agg_plans: HashMap<(Sym, u32), Rc<AggPlan>>,
    /// Declaration rows of no declaration's shape, as sentences.
    decl_refused: Vec<String>,
    /// THE SEMIRING TAGS (docs/aggregates.md, "Tags, as built"), the rules
    /// whose clause `tag::lower` rewrote, and the rules it refused.
    pub tags: crate::tag::Tags,
    tag_changed: HashSet<Sym>,
    tag_refused: Vec<(Sym, Sym)>,
    /// A lattice concluded `@next` carries its value in a relation of its
    /// own, `L@next` (a name no program can write): staged at T, base at T+1,
    /// and a contribution to L there by the rule `carry_rule` makes. Carried
    /// relation to lattice.
    carried: HashMap<Sym, Sym>,
    /// The rules that conclude `@next`: a cell one seals is reflected in the
    /// tick its conclusion arrives in, not the one it is sealed in.
    next_rules: HashSet<Sym>,
    /// The relations `asks` reaches, when it prunes (`asks_cone`), each book of one its own (`cone_books`); `None`
    /// evaluates every rule.
    pub cone: Option<HashSet<Sym>>,
    /// The relations whose rules the cone left out, by book too: a question about one is refused (`outside_cone`).
    pub pruned: HashSet<Sym>,
    cone_books: Books,
    /// A rule the cone left out reads `hole`: the world's holes are those of a world whose rules read them.
    pub pruned_reads_hole: bool,
    pub cells: CellState,
    unknown_cone: HashSet<Sym>,
    wfs: WfsState,
    /// Rules that read `shrug` fire above everything else, after the rows
    /// were written once (`shrug_snap`); a row the rest of the evaluation adds
    /// or withdraws that one of them could read is refused at the end.
    shrug_readers: HashSet<Sym>,
    /// What the last whole evaluation held, for the next full pass to keep (`engine/layer.rs`).
    whole: Option<Rc<layer::Whole>>,
    /// the world mesh evaluated, kept for the questions asked of it (`why`, `whynot`), until the next evaluation
    pub held: Option<std::sync::Arc<crate::mesh::held::Held>>,
    /// the ticks mesh is asked to run the world for, and the tick it reached (a tick that stages nothing stops)
    pub mesh_ticks: u32,
    pub mesh_tick_at: u32,
    /// the tick mesh reached, as it goes on from: what the tick before staged and carried into it, and its number
    pub mesh_from: Option<std::sync::Arc<crate::mesh::Staged>>,
    /// handed to mesh as a world of its own (not the kernel's policy): its walls and mode go with it
    pub mesh_world: bool,
    /// the image and workers' state mesh kept of this world's last evaluation, which the next takes a change on from;
    /// else why none was kept
    pub mesh_kept: Result<std::sync::Arc<crate::mesh::held::Kept>, &'static str>,
    /// how the last evaluation was taken: by delta from what mesh kept (Ok), whole and why (Err), or whole as asked
    pub mesh_taken: Option<Result<String, String>>,
    /// what the pages of the pass being evaluated hold (`mem_parts`)
    pages_bytes: usize,
    /// The relations of the lower stage, for `why` to say a lemma by (`Eval::is_lemma`), with what they were read for.
    lemma_heads: Option<((usize, Vec<Sym>), Rc<FxSet<Sym>>)>,
    /// The heads of the whole program's lower stage, where asks prunes it (`Eval::lemma_stage`).
    lower_full: Option<HashSet<(Sym, Option<Sym>)>>,
    /// Inside `fire_rule`:a builtin that fails for an error there holes the
    /// lattice cell the rule concludes into.
    firing: bool,
    memo: DerivedMemo,
    shrug: ShrugRun,
    /// Heights an addition found of facts below the level it had reached, which nothing later in it moves.
    heights_kept: Heights,
    /// THE HEIGHT OF EACH FACT AS RECORDED (the page toy's): a fact holds a firing whose fact premises are all recorded
    /// lower, so a fact that keeps one stands when a retraction reaches it and sends nothing on (`overdelete`). Made
    /// when a world is kept and read with it; a fact put alive since has none (`Store::born`).
    pub heights_rec: Heights,
    /// The round each relation closes in, for a cell's seals; 0 for input.
    round_of: HashMap<Sym, u32>,
    /// The relations ranked by name and book (`books.rs`).
    books: Books,
    /// Every relation a rule concludes within the tick: one of these with no
    /// round is a table that failed to rank it, never input.
    derived_rels: HashSet<Sym>,
    pub(crate) rename_counter: u64,
    /// THE REFERENCE HAS TWO EVALUATORS and picks one per store: a program
    /// with no aggregate construct is src/engine.ts's, explained by src/api.ts;
    /// any other is src/aggeval.ts's (`storeHasAggregates`). This one engine
    /// answers both, and where the two differ — the planner's cross-product
    /// hold, and how `why` and `whynot` write — it follows the one the
    /// reference would have used. Set by `prepare`.
    pub plain: bool,
    cur_front: Front,
    assume: Option<Rc<Assumption>>,
    bootstrap: bool,
    answer: RuleAnswer,
    /// What a kept image holds of `safety_answer`, spent by the first `prepare`.
    known_answer: Option<RuleAnswer>,
    /// The last judgment of `safety_answer`, by the facts it was judged from: a preparation over the same program
    /// (an ask added, a kept world opened again) reads it instead of evaluating safety.rofl again.
    safety_memo: Option<Rc<(Vec<Vec<Term>>, RuleAnswer, Option<String>)>>,
    /// the books and the rounds `peel_levels` found for the rules as they stand; a fork made after takes them
    peeled: Option<Rc<(Books, HashMap<Sym, u32>)>>,
    /// The profile of safety.rofl's own evaluation, as `profile_text` writes it, with `program[profile](R, safety)` and
    /// the reflection of its rules (`kernel_premise`, `kernel_head`): appended to the world's profile when a rule
    /// reads it, so that the kernel's program is judged by the same hypotheses as the world's (docs/cli.md, *The
    /// profile of an evaluation*). Written in the one branch that evaluates safety.rofl; a memo or a kept image
    /// carries none, and the profile then says nothing of the kernel.
    /// The kernel's last whole evaluation, for its profile when a rule asks (`kernel_profile_text`),.
    kernel_eval: Option<Rc<(Vec<Vec<Term>>, Eval)>>,
    /// The kernel's policy as it was handed to another engine, before it evaluated it (its heap lent, as the
    /// kernel's is): what that engine evaluates again, profiled, when the profile is asked.
    kernel_unrun: Option<Rc<Eval>>,
    pub prov: ProvState,
    /// The base facts whose `asserted_by` row is not written yet: the fact, who, the tick (prov.rs).
    pub(crate) pending_assert: prov::Notes,
    /// A rule of the program reads `asserted_by`: a load writes its rows as it asserts.
    pub(crate) reads_assertions: bool,
    /// `Rofl.retainTicks` (src/api.ts:165): how many COMPLETED ticks of frozen
    /// provenance to keep, or none set — which keeps everything and is what
    /// the corpus runs under.
    pub retain_ticks: Option<u32>,
    /// `Rofl.kernelClaimed` (src/api.ts). Whether `$kernel_authority` has been
    /// made into THIS store. Once set the door is shut for the life of the
    /// store, and a second claim is refused rather than ignored.
    pub kernel_claimed: bool,
}

/// The well-founded negation and the carry of unknowns across strata: what an alternation left undefined, and what a carry works from. Held by `Eval`.
#[derive(Clone, Default)]
pub struct WfsState {
    carry_more: Vec<Node>,
    /// THE CARRY OF UNKNOWNS IS WORK LIKE ANY OTHER, charged against the walls
    /// the evaluation started with (`carry_wall`) even where the closes lift
    /// them: a solution the carry extends is a step, an unknown it stores a
    /// row. `carry_broken`: a wall fell inside a carry, so what it would have
    /// reached is not known and no lattice is settled at the cut.
    carry_wall: (i64, i64),
    carry_steps: i64,
    carry_rows: i64,
}

/// What an evaluation knows of the cells it sealed and the heights it found: gone with the derived layer (`forget_cells`). Held by `Eval`.
#[derive(Clone, Default)]
struct DerivedMemo {
    agg_memo: HashMap<datastrat::AggKey, Rc<[CellId]>>,
    height_memo: Heights,
}

/// What the shrug model has noted in one evaluation: set empty when the evaluation begins (`shrug_reset`). Held by `Eval`.
#[derive(Clone, Default)]
struct ShrugRun {
    meta_queue: Vec<(Unknown, Unknown)>,
    carry_src: Option<Node>,
    /// Each unknown and each inherited hole target with a parent it was
    /// reached from; `carry_src` the parent the carry is working from, for a
    /// hole it writes; `holes_now` the hole rows this evaluation met.
    unk_edges: Vec<(Node, Node)>,
    holes_now: Vec<(Term, Sym)>,
    holes_met: HashSet<(Term, Sym)>,
}

/// The aggregate cells and what their reach left undecided: the correlations opened, the sealing memos. Held by `Eval`.
#[derive(Clone, Default)]
pub struct CellState {
    /// Holds `plain` false whatever the program: the reference answers
    /// explain requests with its aggregate evaluator in every world
    /// (src/api.ts `explainRequests`), so `Session::explain_requests` does too.
    pub agg_forced: bool,
}

/// The transitive closures the kernel answers as one walk over their base: the rows and runs they stand for. Held by `Eval`.
#[derive(Clone, Default)]
pub struct ClosureState {
    /// The relations read off the program as a transitive closure: a base rule
    /// `R(X, Y) :- E(X, Y)` and one linear step through E, nothing else
    /// concluding R. Where no lattice can withdraw, the pair is one walk over
    /// E whenever E is news, with the firings the two rules would have made.
    pub closures: Vec<Closure>,
    closure_of: HashMap<Sym, (usize, bool)>,
    pub closure_rows: u64,
    pub closure_runs: u64,
}

impl ClosureState {
    /// THE CLOSURES WALKED WHOLE: those whose relation holds no base fact. The walk starts from the edges, so a base
    /// fact of the relation, which the step rule extends, is the rules' to fire (the two are fired as written).
    pub(super) fn closures_engage(&mut self, store: &Store) {
        let mut on: Vec<(usize, &Closure)> = Vec::new();
        for (i, c) in self.closures.iter().enumerate() {
            let mut based = false;
            store.each_row(c.rel, |_, id| based |= store.rec(id).base());
            if !based {
                on.push((i, c));
            }
        }
        self.closure_of = on.into_iter().flat_map(|(i, c)| [(c.base, (i, true)), (c.step, (i, false))]).collect();
    }
}

/// The budget walls, and where a cut evaluation resumes. Held by `Eval`.
#[derive(Clone, Default)]
pub struct WallState {
    /// Where the last step wall fell, if the evaluation can go on from it (`resume.rs`).
    cut: Option<Box<Cut>>,
    /// What the wall that fell measured: the count, what it counted, and the
    /// limit it passed (a `budget` shrug's `spent(Kind, Spent, Limit)`).
    spent: Spent,
}

/// What the last wall measured, set where a `&self` meets the wall: a cell a fork on another thread may hold.
#[derive(Default)]
struct Spent(std::sync::Mutex<Option<(&'static str, i64, i64)>>);

impl Clone for Spent {
    fn clone(&self) -> Spent {
        Spent(std::sync::Mutex::new(self.get()))
    }
}

impl Spent {
    fn get(&self) -> Option<(&'static str, i64, i64)> {
        *self.0.lock().unwrap()
    }
    fn set(&self, v: Option<(&'static str, i64, i64)>) {
        *self.0.lock().unwrap() = v;
    }
}

/// The closures answered from their trees (engine/vclosure.rs) and the rules that read them. Held by `Eval`.
#[derive(Clone, Default)]
pub struct VClosureState {
    /// ON SEVERAL NODES: the facts of a closure's edges or condition made here and held by others, which its trees
    /// here leave out
    pub(super) foreign: FxSet<FactId>,
    /// The closures of declared trees answered from their trees, not stored (engine/vclosure.rs): by relation, the
    /// lowered rules they stand for, the rules that read them, and the edge rows each reader last fired over.
    vclosures: Vec<vclosure::VClosure>,
    /// Some closure is answered from its tree in this evaluation: the one test the hot paths make.
    any: bool,
    vclosure_of: HashMap<Sym, usize>,
    skip: HashMap<Sym, usize>,
    readers: HashMap<Sym, Vec<usize>>,
    reader_seen: HashMap<(Sym, usize), usize>,
    vclosure_blocked: HashSet<usize>,
    /// The rows of a closure answered from its tree that a premise cited, by the key the premise carries.
    prov_ids: Vec<FactId>,
    prov_stamp: Option<(u32, u64)>,
    /// Why a declared closure is not answered from its tree, as the program stands.
    pub vclosure_reason: Vec<String>,
    /// Forests built, and rows read from them, by this engine.
    pub builds: u64,
    pub rows_read: u64,
    /// the forests of a nearest each reader last fired over: what its news are counted against
    reader_forest: HashMap<(Sym, usize), Rc<[(Sym, Rc<crate::forest::Forest>)]>>,
    /// the closures a rule reads under a negation, and each one's forests as a delta found them (None: not built)
    neg_read: HashSet<usize>,
    base: HashMap<usize, Option<Rc<[(Sym, Rc<crate::forest::Forest>)]>>>,
    /// the forests of each nearest and each closure a negation reads as the last evaluation or delta left them
    settled: HashMap<usize, Rc<[(Sym, Rc<crate::forest::Forest>)]>>,
}

/// The declared functions and trees, their promises, and the data-stratified components. Held by `Eval`.
#[derive(Clone, Default)]
pub struct DsState {
    /// The declared functions (`function p(K, to V).`): promises checked after
    /// every evaluation, and for the planner the key positions of each relation.
    functions: Vec<crate::structure::Function>,
    function_keys: HashMap<Sym, Vec<usize>>,
    /// The functions and trees declared by an addition: their promise is judged over every row, not only the new ones.
    unjudged: Vec<crate::structure::Function>,
    unjudged_trees: Vec<crate::structure::Tree>,
    /// The declared trees (`tree p(P, C) closure c.`): a forest each, checked after every evaluation.
    trees: Vec<crate::structure::Tree>,
    /// The refusal of the last judgement of the promises, while the world breaks one: nothing is answered until an
    /// evaluation passes (`Session::ask`; `ensure` re-evaluates a dirty world).
    pub promise_broken: Option<String>,
    /// Premises the planner estimated from a promise instead of counting rows.
    pub promise_stats: u64,
    /// DATA-LEVEL STRATIFICATION (`datastrat.rs`): the components of the
    /// evaluation, the aggregate elements `(rule, at)` they hold, the
    /// correlations released so far, and the elements whose component has run
    /// to its end, where a correlation never released is a defect.
    comps: Vec<Rc<datastrat::DsComp>>,
}

impl DsState {
    /// THE DECLARED STRUCTURES' PROMISES (docs/data-structures.md), judged over
    /// what the evaluation left: a refusal names the place and leaves the world
    /// dirty, never answered.
    pub fn check_promises(&mut self, h: &Heap, store: &Store, threads: usize) -> Result<(), Halt> {
        self.promise_broken = None;
        self.unjudged.clear();
        self.unjudged_trees.clear();
        if self.functions.is_empty() && self.trees.is_empty() {
            return Ok(());
        }
        crate::structure::check_functions(h, store, &self.functions).and_then(|_| {
            if brk!("tree_check_off" => true; false) {
                return Ok(());
            }
            crate::structure::check_trees(h, store, &self.trees, threads)
        }).map_err(|m| {
            self.promise_broken = Some(m.clone());
            Halt::Strat(m, String::new())
        })
    }
}

/// The state of an addition or a retraction: what it made new, what it keeps, and its delta join plans. Held by `Eval`.
#[derive(Clone, Default)]
pub struct AddState {
    /// The facts an addition made new (`fresh` in the fine path), where it knows them: a promise is checked on them.
    fresh: Option<Vec<FactId>>,
    pub delta_ns: u64,
    delta_stats: HashMap<Vec<u64>, (usize, usize, usize)>,
}

/// How provenance is written (eager, lazy or none) and the notes not yet written. Held by `Eval`.
#[derive(Clone, Default)]
pub struct ProvState {
    pub no_provenance: bool,
    /// A provenanced world no rule reads `derived_by` of writes its rows when
    /// something asks (prov.rs): firings noted, and whether to note them.
    pending: prov::Notes,
    pub lazy: bool,
    /// The relations a rule reads `derived_by` of, whose rows are written as they fire.
    prov_eager: HashSet<Sym>,
    /// Write every row as the firing happens, as the reference does (a measurement's baseline).
    pub eager_prov: bool,
    /// `sealed(provenance)`: no witnesses either, where nothing withdraws. A
    /// firing on a fact already there is then no news, and a step is a new fact.
    pub no_witness: bool,
}

pub(crate) fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// What one pass of the evaluation of lattices and subsumption knows: gone when the next pass begins.
#[derive(Clone, Default)]
pub struct LatticePass {
    /// How many times a lattice cell improved this evaluation: each retired
    /// a fact. What `tests/lattice_scale.rs` holds against the number of keys.
    pub improvements: u64,
    /// A lattice cell's current fact, by `(rel, persp, key)`.
    cur: HashMap<LatKey, FactId>,
    sub_cur: HashMap<LatKey, Vec<FactId>>,
    /// Every value each cell was given this evaluation, in the order given,
    /// with the value that dominated it first when one did: the close checks
    /// the antichain against all of them (`sub_check`).
    sub_seen: HashMap<LatKey, Vec<Box<[Term]>>>,
    /// Each value given, its place in `sub_seen`.
    sub_seen_set: HashMap<SubVal, u32>,
    sub_beaten: HashMap<SubVal, Box<[Term]>>,
    /// The premises of every firing that gave a cell a value, a value no fact
    /// holds included (it was dominated when it came): what a retraction asks
    /// which values of a cell rested on a fact.
    sub_prems: HashMap<SubVal, Vec<Vec<PremRef>>>,
    /// Facts withdrawn as a dominated value's consequences: known not to hold.
    sub_gone: HashSet<FactId>,
    /// `sub_by` by the member that dominates: the values each dominates.
    sub_by_of: HashMap<FactId, Vec<Box<[Term]>>>,
    /// At the close, each value given that is no answer: the front fact that
    /// dominates it and the dominance rule that says so. `why` and `whynot`
    /// read it; `dominated_by` rows are it.
    pub sub_by: HashMap<SubVal, (FactId, Sym)>,
    /// A conflicted cell's parties, by cell until it is holed and then by its
    /// hole's marker: the meta of its `conflict` shrug.
    sub_parties: HashMap<LatKey, Vec<Term>>,
    /// The contribution facts of each join cell.
    join_contribs: HashMap<LatKey, Vec<FactId>>,
    /// Values a better one replaced. Each is dead and keeps its firings: it is
    /// how the cell reached the value that replaced it, and a firing that read
    /// it read a bound the cell still meets (a monotone read). By cell, for a
    /// hole that withdraws the cell with its history.
    superseded: HashSet<FactId>,
    history: HashMap<LatKey, Vec<FactId>>,
    /// Facts with a firing that read a superseded value; at the close, such a
    /// firing is kept only where the final values found no derivation.
    stale: HashSet<FactId>,
    /// Lattice relations closed this evaluation: settled, their Best pruned,
    /// their members reflected.
    closed: HashSet<Sym>,
    /// Faults found while a lattice is evaluated, decided when it closes
    /// (`LatFault`).
    pending: Vec<LatFault>,
    /// Each widened cell with the value its widening closed on, before any
    /// narrowing.
    widened_x: HashMap<LatKey, Term>,
    conflict_marks: HashMap<Term, Vec<Term>>,
    /// The hole of each widened cell, with the value it closed on (the
    /// enclosure a `widened` shrug's meta names) and its widenings.
    widened_marks: HashMap<Term, (Term, Vec<[Term; 4]>, Vec<[Term; 3]>)>,
}

/// What the holes of an evaluation left unknown and what reads it: a fresh one for each pass and each alternation.
#[derive(Clone, Default)]
struct UnknownCarry {
    /// What the holes of this evaluation left unknown, each with what it was
    /// reached from and by which rule (none for a hole's own cell): whynot's
    /// path from a withdrawn cell to the fault behind it.
    unknown: HashMap<Unknown, Option<(Unknown, Sym)>>,
    /// The unknowns already carried to what reads them, and every unknown by
    /// relation, for the premises that can match one.
    spread: HashSet<Unknown>,
    /// WHAT A PLAIN HOLE LEFT UNKNOWN: a rule holed by a builtin's error, a
    /// body aggregate's cell holed, or a conclusion a hole kept from being
    /// staged at the tick before, left a tuple unknown. Carried like a
    /// lattice's unknowns, silently through positive rules (their rules are
    /// not holed), into rules only once their head relation is closed
    /// (`plain_closed`), and to a negation, which it leaves undecided
    /// (f_a_negation_of_what_a_hole_left_out_succeeds). `plain_pending` are
    /// conclusions not yet carried, `plain_undecided` aggregates holed under
    /// a solution, for the rest of the rule's body to be solved around;
    /// `agg_opened` the correlations holed for an error.
    plain: HashSet<Unknown>,
    plain_closed: HashSet<Sym>,
    lat_unknown_rel: HashMap<Sym, Vec<Unknown>>,
    /// Unknown cells by relation, key position and the value there.
    lat_unknown_at: HashMap<(Sym, usize, Term), Vec<Unknown>>,
    /// Every unknown by relation, argument position and the value there, as
    /// its place in `lat_unknown_rel`; a position whose value is not known is
    /// under `unknown_value`, and a whole relation (`Unknown::Rel`) in
    /// `unknown_any`. What a literal can read is looked up, not scanned.
    unknown_at: HashMap<(Sym, usize, Term), Vec<u32>>,
    unknown_any: HashMap<Sym, Vec<u32>>,
}

/// The lattice state of one evaluation: the cells and their current facts, subsumption, joins, and what settled or was retired. Held by `Eval`.
#[derive(Clone, Default)]
pub struct LatticeState {
    pub pass: LatticePass,
    carry: UnknownCarry,
    /// The algebra of each relation that has one (`algebra.rs`), a set's, and whether any keeps cells.
    algebras: HashMap<Sym, RelAlgebra>,
    plain: RelAlgebra,
    cells: bool,
    /// `lattice_decl` rows and the idempotent tags', safety.rofl's input.
    lattice_rows: Vec<(Sym, usize, Sym)>,
    /// Every relation a dominance rule names, subsumptive or refused.
    dom_rels: HashSet<Sym>,
    /// The rules whose improvements of a widened cell count toward its
    /// widening: those concluding into a widened relation from a relation of
    /// its own recursion (`widen_back_edges`).
    widen_rec: HashSet<Sym>,
    /// the thresholds of each widened relation: the integers its recursion is written with, ascending
    widen_th: HashMap<Sym, Vec<i64>>,
    /// A DESCENDING PASS in progress (`narrow_descend`): the widened cells
    /// held at the values given, and what the rules contribute from them.
    narrowing: Option<Narrowing>,
}

impl LatticeState {
    /// THE CARRY OF A LATTICE ACROSS A TICK: `L(K..., V) :- L@next(K..., V).`,
    /// in any book. A value concluded `@next` at T is a base fact of `L@next`
    /// at T+1 and a contribution to L there like any other: a worse one is
    /// dropped, a better one improves the cell, and the rules of T+1 improve
    /// on it in turn. The rule's id is the carried relation's name; it is the
    /// engine's, so it is not reflected and safety.rofl does not judge it
    /// (it reads a relation no rule concludes, into the lattice's value, as is).
    fn carry_rule(&self, h: &mut Heap, l: Sym) -> ERule {
        let n = self.algebra(l).cell.unwrap().0;
        let name = format!("{}@next", h.name(l));
        let (c, id) = (h.intern(&name), h.intern(&name));
        let book = Term::var(h.intern("B"));
        let args: Vec<Term> = (0..n).map(|i| Term::var(h.intern(&format!("X{i}")))).collect();
        let lit = |rel: Sym| Lit { rel, persp: book, persp_explicit: true, args: args.clone(), temporal: Temporal::Now };
        let clause = Clause { head: lit(l), body: vec![BodyElem::Pos(lit(c))] };
        let plan = clause.body.clone();
        ERule {
            id,
            canon: name,
            safe: true,
            has_neg: false,
            has_agg: false,
            has_thr: false,
            thr_rels: Vec::new(),
            lattice_outer: Vec::new(),
            lat_close: Some(l),
            pos_rels: vec![c],
            has_demand_prem: false,
            demand_strict: false,
            trigger_rels: Vec::new(),
            plan,
            clause,
        }
    }

    /// Does the store hold dominance rules for `rel`?
    fn dominance_rel(&self, rel: Sym) -> bool {
        self.dom_rels.contains(&rel)
    }
}

/// HOW A RELATION ANSWERED ON DEMAND IS UNFOLDED AT A CALL, read in `prepare` from its rules (`DemandState::of`):
/// each flag is what `demand_<flag>_rels` finds of it. Cyclic is never closed; linear and tabled are cyclic.
#[derive(Clone, Copy, Default)]
pub struct OnDemand {
    at: usize,
    pub closed: bool,
    pub cyclic: bool,
    pub linear: bool,
    pub tabled: bool,
}

/// The demand state of one evaluation: the calls a question unfolds, their strongly connected sets, and the negations under way. Held by `Eval`.
#[derive(Clone, Default)]
pub struct DemandState {
    /// How many calls of cyclic relations were unfolded from nothing: a probe.
    pub unfolded: u64,
    rels: Vec<(Sym, Vec<Rc<ERule>>)>,
    /// A question is being answered (why, whynot): below a call, what a hole
    /// left unknown is read as unknown, as in a firing, and noted in `asked`.
    pub asking: bool,
    /// Each relation of `rels`, and how it is unfolded at a call.
    by_rel: HashMap<Sym, OnDemand>,
    /// The complete calls, by variant key, and the store they stand for.
    done: HashMap<String, DoneTable>,
    /// The rows the tables hold (`DemandCall::rows`).
    done_rows: i64,
}

impl DemandState {
    /// Whether a relation of the program is answered on demand, a fact made for each call.
    pub fn answers_on_demand(&self) -> bool {
        !self.rels.is_empty()
    }

    /// How `rel` is answered on demand; all false for a relation that is not.
    pub fn of(&self, rel: Sym) -> OnDemand {
        self.by_rel.get(&rel).copied().unwrap_or_default()
    }

    /// Whether `rel` is answered on demand.
    pub fn on(&self, rel: Sym) -> bool {
        self.by_rel.contains_key(&rel)
    }

    fn rules(&self, rel: Sym) -> Option<&[Rc<ERule>]> {
        self.by_rel.get(&rel).map(|d| &self.rels[d.at].1[..])
    }

    /// THE RELATIONS ANSWERED ON DEMAND, in their order, and how each is unfolded at a call: `closed` as `prepare`
    /// found it, the rest from their rules.
    fn read_rels(&mut self, rels: Vec<(Sym, Vec<Rc<ERule>>)>, closed: &HashSet<Sym>, h: &Heap, v: &Vocab) {
        self.by_rel = rels.iter().enumerate().map(|(at, (r, _))| (*r, OnDemand { at, closed: closed.contains(r), ..OnDemand::default() })).collect();
        self.rels = rels;
        let cyclic = self.demand_cyclic_rels();
        self.by_rel.iter_mut().for_each(|(r, d)| d.cyclic = cyclic.contains(r));
        let (linear, tabled) = (self.demand_linear_rels(), self.demand_tabled_rels(h, v));
        self.by_rel.iter_mut().for_each(|(r, d)| (d.linear, d.tabled) = (linear.contains(r), tabled.contains(r)));
    }

    /// The demand relations not closed that reach themselves through calls to
    /// demand relations not closed (a closed one is read from the store).
    fn demand_cyclic_rels(&self) -> HashSet<Sym> {
        let unfolded = |rel: &Sym| self.answers_open(*rel);
        let calls: HashMap<Sym, Vec<Sym>> = self.rels
            .iter()
            .filter(|(rel, _)| unfolded(rel))
            .map(|(rel, rs)| (*rel, rs.iter().flat_map(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel)).filter(unfolded).collect()))
            .collect();
        calls.keys().copied().filter(|start| reachable(calls[start].iter().copied(), |r| calls.get(&r).into_iter().flatten().copied()).contains(start)).collect()
    }

    /// THE CYCLIC DEMAND RELATIONS WHOSE RECURSION IS LINEAR: no rule of their cycle
    /// reads the cycle twice, or under a negation or an aggregate. A derivation of
    /// one reads the answers of a call met again once, so a pass after the first
    /// reads only the answers found since the pass before began: one reading only
    /// older answers was found then. Any other call reads every answer so far.
    fn demand_linear_rels(&self) -> HashSet<Sym> {
        let calls: HashMap<Sym, HashSet<Sym>> = self.rels
            .iter()
            .filter(|(rel, _)| self.of(*rel).cyclic)
            .map(|(rel, rs)| (*rel, rs.iter().flat_map(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel)).filter(|r| self.of(*r).cyclic).collect()))
            .collect();
        let reaches: HashMap<Sym, HashSet<Sym>> = calls.keys().map(|r| (*r, reachable(calls[r].iter().copied(), |r| calls.get(&r).into_iter().flatten().copied()))).collect();
        let same = |a: Sym, b: Sym| reaches.get(&a).is_some_and(|x| x.contains(&b)) && reaches.get(&b).is_some_and(|x| x.contains(&a));
        let mut twice: Vec<Sym> = Vec::new();
        for (rel, rs) in self.rels.iter().filter(|(rel, _)| calls.contains_key(rel)) {
            for r in rs {
                let mut n = 0;
                for b in &r.clause.body {
                    let k = b.lits_deep().iter().filter(|l| same(l.rel, *rel)).count();
                    n += if k > 0 && !matches!(b, BodyElem::Pos(_)) { 2 } else { k };
                }
                if n > 1 {
                    twice.push(*rel);
                }
            }
        }
        calls.keys().copied().filter(|r| !twice.iter().any(|t| same(*r, *t))).collect()
    }

    /// THE CYCLIC DEMAND RELATIONS A COMPLETE CALL OF WHICH IS TABLED: every
    /// rule they unfold, at any depth, reads relations whose rows only a store
    /// change moves. A kernel relation or book moves while a call unfolds (a
    /// hole, a provenance row), so a call that reads one is unfolded each time.
    fn demand_tabled_rels(&self, h: &Heap, v: &Vocab) -> HashSet<Sym> {
        let mut out = HashSet::new();
        for start in self.rels.iter().map(|(r, _)| r).filter(|r| self.of(**r).cyclic) {
            let mut seen: HashSet<Sym> = HashSet::from([*start]);
            let mut todo = vec![*start];
            let mut ok = true;
            while let Some(r) = todo.pop() {
                for rule in self.rules(r).into_iter().flatten() {
                    for l in rule.clause.body.iter().flat_map(|b| b.lits_deep()) {
                        if v.is_reserved(l.rel) || l.persp.as_atom().is_some_and(|p| is_kernel_ledger(h, p)) {
                            ok = false;
                        }
                        if self.answers_open(l.rel) && seen.insert(l.rel) {
                            todo.push(l.rel);
                        }
                    }
                }
            }
            if ok {
                out.insert(*start);
            }
        }
        out
    }

    /// THE DEMAND RELATIONS WHOSE ANSWERS ARE ALL GROUND, and whose rules all
    /// fire bottom-up: every answer one has is in the store once its rules
    /// settle, so a call to one, at any depth, reads the store instead of
    /// unfolding (a recursion on a bound argument unfolded to the depth
    /// wall). An answer position is ground when every
    /// variable of each rule's head there is bound by a positive premise at a
    /// ground position (any of a relation not answered on demand), or by `is`
    /// or `=` from ground ones; assumed of all and withdrawn where a rule
    /// falls short, so a recursion is ground when nothing in it opens a
    /// position.
    /// THE CLOSED ONES, and the answer positions of every one that are not ground: a call there binds nothing, so it
    /// waits for what binds its variable (`plan_body_calling`).
    fn demand_closed_rels(&self, hp: &Heap, vo: &mut Vocab) -> (HashSet<Sym>, HashMap<Sym, Vec<bool>>) {
        let mut ground: HashMap<Sym, Vec<bool>> = HashMap::new();
        for (rel, rs) in &self.rels {
            let n = rs[0].clause.head.args.len();
            let ok = rs.iter().all(|r| r.clause.head.args.len() == n);
            ground.insert(*rel, vec![ok; n + 1]);
        }
        loop {
            let mut changed = false;
            for (rel, rs) in &self.rels {
                for r in rs {
                    if !ground[rel].iter().any(|g| *g) {
                        break;
                    }
                    let mut bound: Vec<Sym> = Vec::new();
                    loop {
                        let before = bound.len();
                        for b in &r.clause.body {
                            match b {
                                BodyElem::Pos(l) => {
                                    let g = ground.get(&l.rel);
                                    for (i, a) in l.args.iter().enumerate() {
                                        if g.is_none_or(|g| g.len() == l.args.len() + 1 && g[i]) {
                                            hp.vars_of(*a, &mut bound);
                                        }
                                    }
                                    if g.is_none_or(|g| g.len() == l.args.len() + 1 && g[l.args.len()]) {
                                        hp.vars_of(l.persp, &mut bound);
                                    }
                                }
                                BodyElem::Bi { op, l, r } if *op == vo.op_is || *op == vo.op_eq => {
                                    let mut vs = Vec::new();
                                    for (from, to) in [(*r, *l), (*l, *r)] {
                                        vs.clear();
                                        hp.vars_of(from, &mut vs);
                                        if vs.iter().all(|v| bound.contains(v)) {
                                            hp.vars_of(to, &mut bound);
                                        }
                                        if *op == vo.op_is {
                                            break;
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        if bound.len() == before {
                            break;
                        }
                    }
                    for (j, a) in r.clause.head.args.iter().chain([&r.clause.head.persp]).enumerate() {
                        let mut vs = Vec::new();
                        hp.vars_of(*a, &mut vs);
                        if ground[rel][j] && !vs.iter().all(|v| bound.contains(v)) {
                            ground.get_mut(rel).unwrap()[j] = false;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let safe: HashSet<Sym> = self.rels.iter().filter(|(_, rs)| rs.iter().all(|r| r.safe)).map(|(rel, _)| *rel).collect();
        let closed: HashSet<Sym> = ground.iter().filter(|(rel, g)| safe.contains(rel) && g.iter().all(|x| *x)).map(|(rel, _)| *rel).collect();
        // an open position whose variable a rule only passes on is answered open; one its rule compares, negates or
        // aggregates, or calls at such a position, must come bound
        let mut need: HashMap<Sym, Vec<bool>> = ground.iter().filter(|(rel, _)| !closed.contains(rel)).map(|(rel, g)| (*rel, vec![false; g.len()])).collect();
        loop {
            let mut changed = false;
            for (rel, rs) in &self.rels {
                if closed.contains(rel) {
                    continue;
                }
                for r in rs {
                    let mut read = Vec::new();
                    for b in &r.clause.body {
                        match b {
                            BodyElem::Pos(l) => {
                                if let Some(n) = need.get(&l.rel).filter(|n| n.len() == l.args.len() + 1) {
                                    for (a, _) in l.args.iter().chain([&l.persp]).zip(n).filter(|(_, x)| **x) {
                                        hp.vars_of(*a, &mut read);
                                    }
                                }
                            }
                            _ => b.vars(hp, &mut read),
                        }
                    }
                    for (j, a) in r.clause.head.args.iter().chain([&r.clause.head.persp]).enumerate() {
                        let mut vs = Vec::new();
                        hp.vars_of(*a, &mut vs);
                        let n = need.get_mut(rel).unwrap();
                        if j < n.len() && !n[j] && !ground[rel][j] && vs.iter().any(|v| read.contains(v)) {
                            n[j] = true;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        (closed, need)
    }

    /// Whether `rel` is answered on demand and unfolded at a call: its answers are not all in the store.
    pub fn answers_open(&self, rel: Sym) -> bool {
        self.by_rel.get(&rel).is_some_and(|d| !d.closed)
    }
}

/// The unknown state of one evaluation: the unknown cells, what reads them, and the shrug model. Held by `Eval`.
#[derive(Clone)]
pub struct UnknownState {
    /// What a variable stands for when it reads an unknown cell's value
    /// (`poison`): never a value any rule can write.
    unknown_value: Term,
    /// THE SHRUG MODEL. `reads_unknown`: some rule reads `unknown`, anywhere;
    /// `unknown_cone` the relations that read it, transitively, and
    /// `unknown_strict` its literals read under `not` or inside an aggregate.
    /// What a hole leaves out, A, is read by `unknown(A)` as a shrug too
    /// (`meta_queue`, carried with A); `meta_late` names one that arrived after
    /// a strict reader of it could have fired.
    reads_unknown: bool,
}

impl UnknownState {
    fn new(unknown_value: Term) -> UnknownState {
        UnknownState {
            unknown_value,
            reads_unknown: false,
        }
    }

    /// Every unbound variable of `ts` stands for an unknown value.
    fn bind_unknown(&self, h: &mut Heap, ts: &[Term], mut s: Subst) -> Option<Subst> {
        let mut vs = Vec::new();
        for t in ts {
            let t = resolve(&mut *h, *t, &s);
            h.vars_of(t, &mut vs);
        }
        for v in vs {
            s = unify(&*h, Term::var(v), self.unknown_value, &s)?;
        }
        Some(s)
    }

    fn holds_unknown(&self, h: &Heap, v: &Vocab, t: Term) -> bool {
        any(t, |t, todo| t == self.unknown_value
            || match t.kind() {
                TermK::Func(i) => {
                    let n = h.fname(i);
                    todo.extend(h.fargs(i));
                    n == v.s_unk || n == v.s_by
                }
                _ => false,
            })
    }
}

/// The state of one `why` explanation, put back at each question (`why_rendered`).
#[derive(Clone, Default)]
pub struct WhyState {
    /// Cell members `cited_past` walked at the last boundary: each cell once.
    pub past_walks: u64,
    /// `derived_by` rows `why` read for past premises since its last call.
    pub scans: u64,
}

pub struct Outcome {
    pub partial: bool,
    pub staged: usize,
}

/// Whether two firings can stage the same fact: a `next` head twice, or a `next` rule whose body has an aggregate or
/// a variable its head lacks.
fn staged_twice(h: &Heap, rules: &[DRule]) -> bool {
    let next: Vec<&DRule> = rules.iter().filter(|r| r.clause.head.temporal == Temporal::Next).collect();
    let mut heads: Vec<Sym> = next.iter().map(|r| r.clause.head.rel).collect();
    heads.sort_unstable();
    heads.windows(2).any(|w| w[0] == w[1])
        || next.iter().any(|r| {
            let mut head = Vec::new();
            BodyElem::Pos(r.clause.head.clone()).vars(h, &mut head);
            r.clause.body.iter().any(|b| match b {
                BodyElem::Agg(_) => true,
                BodyElem::Pos(_) => {
                    let mut vs = Vec::new();
                    b.vars(h, &mut vs);
                    vs.iter().any(|v| !head.contains(v))
                }
                _ => false,
            })
        })
}

/// How a question about `said`, the relation `rel` or a book of it that the asks leave out, is refused.
pub fn outside_said(said: &str, rel: &str) -> String {
    format!("'{said}' is outside the asked cone: the world runs only the rules its asks reach, so what it holds of '{said}' is not the whole world's; add asks({rel}) or drop the asks")
}

impl Eval {
    pub fn new(h: Heap, store: Store, budget: i64, mode: Mode, bootstrap: bool) -> Eval {
        Eval::with_answer(h, store, budget, mode, bootstrap, None)
    }

    /// `new`, the program's safety answer already known (a kept image holds it), so no kernel evaluation asks it again.
    pub fn with_answer(mut h: Heap, store: Store, budget: i64, mode: Mode, bootstrap: bool, known: Option<RuleAnswer>) -> Eval {
        let v = Vocab::new(&mut h);
        let hole_id = h.atom("$adhoc");
        let unknown_value = h.atom("$unknown_value");
        let mut e = Eval {
            h,
            v,
            store,
            budget,
            halt: None,
            space: BREAK_ROWS,
            disk: i64::MAX,
            disk_hit: false,
            memory_hit: false,
            disk_held: 0,
            cur_rule: None,
            cost: CostState::default(),
            scans: Vec::new(),
            add: AddState::default(),
            ds: DsState::default(),
            vc: VClosureState::default(),
            alias_drules: Vec::new(),
            view_drules: Vec::new(),
            view_rels: HashSet::new(),
            asked_views: Vec::new(),
            asks_out: Default::default(),
            view_reason: Vec::new(),
            facts_apart: Vec::new(),
            view_given: Vec::new(),
            view_turns: HashSet::new(),
            alias_rules: Vec::new(),
            alias_orig: HashMap::new(),
            alias_reason: Vec::new(),
            rounds: Vec::new(),
            par: par::Split::default(),
            par_levels: 0,
            par_given_back: 0,
            clo: ClosureState::default(),
            naive: false,
            mode,
            steps: 0,
            rows: 0,
            peak_rows: 0,
            diags: Vec::new(),
            rules: Vec::new(),
            rule_at: HashMap::new(),
            well_founded: false,
            hole_id,
            active: Vec::new(),
            staged: HashMap::new(),
            staged_alts: HashMap::new(),
            why: WhyState::default(),
            added_steps: 0,
            again: Vec::new(),
            alias_fresh: 0,
            rule_fresh: None,
            lat: LatticeState::default(),
            demand: DemandState::default(),
            unk: UnknownState::new(unknown_value),
            agg_plans: HashMap::new(),
            decl_refused: Vec::new(),
            tags: crate::tag::Tags::default(),
            tag_changed: HashSet::new(),
            tag_refused: Vec::new(),
            carried: HashMap::new(),
            next_rules: HashSet::new(),
            cone: None,
            pruned: HashSet::new(),
            cone_books: Books::default(),
            pruned_reads_hole: false,
            wall: WallState::default(),
            cells: CellState::default(),
            unknown_cone: HashSet::new(),
            wfs: WfsState { carry_wall: (budget, BREAK_ROWS), ..Default::default() },
            shrug_readers: HashSet::new(),
            whole: None,
            held: None,
            mesh_ticks: 0,
            mesh_tick_at: 0,
            mesh_from: None,
            mesh_world: false,
            mesh_kept: Err("it was not evaluated"),
            mesh_taken: None,
            pages_bytes: 0,
            lemma_heads: None,
            lower_full: None,
            firing: false,
            memo: DerivedMemo::default(),
            shrug: ShrugRun::default(),
            heights_kept: Heights::default(),
            heights_rec: Heights::default(),
            round_of: HashMap::new(),
            books: Books::default(),
            derived_rels: HashSet::new(),
            rename_counter: 0,
            plain: false,
            cur_front: Front::default(),
            assume: None,
            bootstrap,
            answer: RuleAnswer::default(),
            known_answer: known,
            safety_memo: None,
            peeled: None,
            kernel_eval: None,
            kernel_unrun: None,
            prov: ProvState::default(),
            pending_assert: prov::Notes::default(),
            reads_assertions: false,
            retain_ticks: None,
            kernel_claimed: false,
        };
        e.prepare();
        e
    }

    // ------------------------------------------------------------- prepare

    /// Re-derive the prepared program from the store, after a load added
    /// rules. Rules live in the store as reflection facts, and the peeled
    /// strata, the body plans and the demand grouping are all computed from
    /// them — so a load that added rules and left `self.rules` alone would
    /// evaluate the OLD program against the NEW facts, silently.
    ///
    /// `prepare` overwrites everything it fills EXCEPT `diags`, which it
    /// appends to. Its diagnostics are re-derived from the store on every
    /// call, so a second preparation would double every rule's complaint;
    /// they are merged rather than appended here.
    /// A variable no clause holds: within a rule the preparation rewrites, numbered for that rule alone (`rule_fresh`); else from
    /// the world's count, which only grows.
    fn fresh_var(&mut self, prefix: &str) -> Term {
        let name = match &mut self.rule_fresh {
            Some(n) => { *n += 1; format!("_$r{prefix}{n}") }
            None => { self.alias_fresh += 1; format!("_${prefix}{}", self.alias_fresh) }
        };
        Term::var(self.h.intern(&name))
    }

    /// A widened cell's hole as an engine that evaluated elsewhere found it: the value it closed on, its widenings
    /// and its narrowings, for a whynot to say.
    /// A subsumptive cell another evaluator found in conflict: its parties, for a whynot.
    pub fn conflict_mark(&mut self, marker: Term, parties: Vec<Term>) {
        self.lat.pass.conflict_marks.insert(marker, parties);
    }

    /// An unknown (a cell, or a tuple) reached by `rule` from another, for an engine that evaluates elsewhere.
    pub fn unknown_via(&mut self, to: (bool, Sym, Sym, &[Term]), from: (bool, Sym, Sym, &[Term]), rule: Sym) {
        let mk = |(c, r, b, a): (bool, Sym, Sym, &[Term])| match (c, a.is_empty()) {
            (true, true) => Unknown::Rel(r),
            (true, false) => Unknown::Cell((r, b, a.into())),
            _ => Unknown::Tuple(r, b, a.into()),
        };
        let f = mk(from);
        self.lat.carry.unknown.entry(f.clone()).or_insert(None);
        let e = self.lat.carry.unknown.entry(mk(to)).or_insert(None);
        if e.is_none() {
            *e = Some((f, rule));
        }
    }

    pub fn widened_mark(&mut self, marker: Term, val: Term, steps: Vec<[Term; 4]>, narrowed: Vec<[Term; 3]>) {
        self.lat.pass.widened_marks.insert(marker, (val, steps, narrowed));
    }

    /// A value of a subsumptive relation that `by` dominates by `rule`, for an engine that evaluates elsewhere.
    pub fn sub_beaten(&mut self, rel: Sym, persp: Sym, args: &[Term], by: FactId, rule: Sym) {
        let Some(sub) = self.lat.algebra(rel).sub.clone() else { return };
        let k = sub.keylen.min(args.len());
        let ck: LatKey = (rel, persp, args[..k].into());
        let d: Box<[Term]> = args[k..].into();
        let of = self.lat.pass.sub_by_of.entry(by).or_default();
        if !of.contains(&d) {
            of.push(d.clone());
        }
        self.lat.pass.sub_by.insert((ck, d), (by, rule));
    }

    /// What an evaluation would be refused with before it starts (a tag, a lattice or an aggregate safety.rofl
    /// judged), for an engine that evaluates the prepared rules elsewhere.
    pub fn judged_refusal(&mut self) -> Option<String> {
        match self.refuse_tags().and_then(|_| self.refuse_lattices()).and_then(|_| self.refuse_aggregates()).and_then(|_| self.check_wants()) {
            Ok(()) => None,
            Err(Halt::Strat(m, _)) | Err(Halt::Bug(m)) => Some(m),
            Err(_) => Some("program rejected".into()),
        }
    }

    /// The stock evaluator's refusal of a program its stratum table cannot order (`stratum(Rel, N)`, as evaluated
    /// elsewhere), for an engine that evaluates the prepared rules elsewhere.
    pub fn strata_refusal(&mut self, table: &[(Sym, i64)]) -> Option<String> {
        self.derived_rels = self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next).map(|r| r.clause.head.rel).collect();
        let compared: HashSet<Sym> = self.lat.subs().filter(|(_, x)| !x.reads.is_empty()).map(|(p, _)| p).collect();
        let readers = self.shrug_readers.clone();
        let stratified = |r: &Rc<ERule>| {
            readers.contains(&r.id) || compared.contains(&r.clause.head.rel) && r.clause.head.temporal != Temporal::Next || r.has_neg || r.has_agg || !r.lattice_outer.is_empty() || r.demand_strict
        };
        let safe: Vec<Rc<ERule>> = self.rules.iter().filter(|r| r.safe).cloned().collect();
        let mono: Vec<Rc<ERule>> = safe.iter().filter(|r| !stratified(r)).cloned().collect();
        let strat_rules: Vec<Rc<ERule>> = safe.iter().filter(|r| stratified(r)).cloned().collect();
        let mut strat: HashMap<Sym, i64> = HashMap::new();
        for &(r, n) in table {
            let e = strat.entry(r).or_insert(n);
            *e = (*e).max(n);
        }
        self.rank_counting(&mut strat);
        let t = strat.clone();
        self.rank_unknown_cone(&mut strat);
        let r = self.check_agg_strata(&strat, &strat_rules).and_then(|_| self.check_lattice_strata(&strat, &strat_rules)).and_then(|_| self.check_unranked_negation(&t, &strat_rules, &mono));
        match r {
            Ok(()) => None,
            Err(Halt::Strat(m, _)) | Err(Halt::Bug(m)) => Some(m),
            Err(_) => Some("program rejected".into()),
        }
    }

    /// The kernel's own evaluation (the policy): the declarations in its store are the judged program's, data to it.
    pub fn is_bootstrap(&self) -> bool {
        self.bootstrap
    }

    pub fn reprepare(&mut self) {
        let keep = std::mem::take(&mut self.diags);
        self.prepare();
        let fresh = std::mem::replace(&mut self.diags, keep);
        for d in fresh {
            if !self.diags.contains(&d) {
                self.diags.push(d);
            }
        }
    }

    /// THE RELATIONS WHOSE FACTS ARE LATTICE CELLS, with their algebra, for
    /// the store to print (`Store::lat_regs`): every lattice, tag and
    /// subsumptive relation, a join's contributions (`L@join`), and the
    /// derivations of a counting tag (`p@count`).
    fn register_lattices(&mut self, rules: &[DRule]) {
        let mut regs: Vec<LatReg> = Vec::new();
        for (&rel, a) in &self.lat.algebras {
            if let (Some(c), Some((_, t))) = (a.count, a.tag) {
                regs.push(LatReg { rel: c, op: format!("tag:{}", t.name()), alg: Algebra::tag(false) });
            }
            let Some((_, op)) = a.cell else { continue };
            let (opname, mut alg) = match a.tag {
                Some((_, t)) => (format!("tag:{}", t.name()), Algebra::tag(t.idempotent())),
                None => (op.name().to_string(), op.algebra()),
            };
            if op.is_join() && a.widen.is_some() {
                alg = Algebra(alg.0 | Algebra::WIDENING);
            }
            if let Some(c) = a.join {
                regs.push(LatReg { rel: c, op: opname.clone(), alg });
            }
            regs.push(LatReg { rel, op: opname, alg });
        }
        regs.sort_by_key(|r| r.rel);
        self.store.lat_regs = regs;
        self.store.tag_rules = rules
            .iter()
            .filter(|r| self.lat.algebra(r.clause.head.rel).count.is_some())
            .map(|r| r.id)
            .collect();
    }

    /// THE RELATION CONE OF `asks(Rel)`: only the rules whose heads reach an asked relation are activated,
    /// backwards through every premise (positive, negated, inside an aggregate) and through what a
    /// subsumptive relation's dominance bodies read; no asks means every rule. `asks(Rel)` asks Rel in every book, and
    /// a premise reads its own: `comes[walk]` brings no rule of `comes[taint]`. The cone is closed under
    /// what a rule can SEE of other relations without naming them as a premise, or an answer in it would
    /// differ from the whole world's: a relation an `explain_request` names is asked, and so is the rule
    /// that makes one; a rule that reads `derived_by` of a named relation reads that relation; a rule that
    /// reads the rows of `derived_by` with its fact unbound, or the cells, members, lattice members or
    /// dominations the kernel writes, sees every relation's, and the cone is the whole world (said in the
    /// diagnostics). Two kinds of rule run whatever is asked: one concluding a relation the kernel reads of
    /// every evaluation (`kernel_heads`), and one that can make the whole world refuse (`refusal_heads`):
    /// a cone never answers a world that is refused.
    fn asks_cone(&mut self, kept: &[ERule]) -> Option<HashSet<Sym>> {
        let mut cone: HashSet<Sym> = HashSet::new();
        for f in self.store.rel_all(&self.h, self.v.asks) {
            let a = self.store.args(f);
            if a.len() == 1 {
                if let Some(rel) = a[0].as_atom() {
                    cone.insert(rel);
                }
            }
        }
        if cone.is_empty() {
            return None;
        }
        if let Some(r) = kept.iter().find(|r| r.clause.head.rel == self.v.asks).filter(|_| brk!("asks_derived_ignored" => false; true)) {
            self.diags.push(format!("asks: rule {} concludes asks, and what a world asks is read before its rules run, so every rule is kept", self.h.name(r.id)));
            return None;
        }
        if self.mode == Mode::Strata {
            self.diags.push("asks: the stock evaluator orders every rule by its stratum table, so every rule is kept".to_string());
            return None;
        }
        // the plan's site places a lemma for `why` and a node for an answer, whatever is asked
        let (site, plan) = (self.h.intern("site"), self.h.intern("fixpointplan"));
        let mut sites: Vec<(Sym, Sym)> = Vec::new();
        for f in self.store.rel_persp(&self.h, site, plan) {
            if let [rel, book] = self.store.args(f)[..] {
                sites.extend(rel.as_atom().zip(book.as_atom()));
            }
        }
        let (req, main) = (self.v.explain_request, self.v.main);
        for f in self.store.rel_persp(&self.h, req, main) {
            let a = self.store.args(f);
            if a.len() == 2 && brk!("asks_explain_unasked" => false; true) {
                match a[1].kind() {
                    TermK::Atom(rel) => {
                        cone.insert(rel);
                    }
                    TermK::Func(i) => {
                        cone.insert(self.h.fname(i));
                    }
                    _ => {}
                }
            }
        }
        let v = &self.v;
        let blind = [v.agg_cell, v.agg_member, v.agg_member_prem, v.agg_sealed, v.lattice_member, v.lattice_member_prem, v.dominated_by, v.shrug, v.unknown, v.stratum, v.unstratified, v.edb];
        let asked_blind = &blind[..];
        let asked_calls = brk!("asks_demand_asked" => &[][..]; &self.answer.demand_rels[..]);
        let asked_hole = brk!("asks_hole_asked" => None; Some(&v.hole));
        let mut hits: Vec<Sym> = asked_blind.iter().chain([&v.derived_by]).chain(asked_hole).chain(asked_calls).filter(|r| cone.contains(*r)).copied().collect();
        hits.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        if let Some(rel) = hits.first() {
            self.diags.push(format!("asks: '{}' is asked, and what it holds is what every rule asked of it or showed of every relation, so every rule is kept", self.h.name(*rel)));
            return None;
        }
        let kernel = self.kernel_heads();
        let whole = |rel: Sym| self.lat.is_cell(rel) || self.lat.algebra(rel).sub.is_some() || self.lat.subs().any(|(_, x)| x.reads.contains(&rel));
        self.books = Books::of(kept, &mut self.h, &self.v, &whole);
        let whole = |rel: Sym| self.lat.algebra(rel).sub.is_some() || self.lat.subs().any(|(_, x)| x.reads.contains(&rel));
        self.cone_books = Books::of(kept, &mut self.h, &self.v, &whole);
        let books = &self.cone_books;
        let mut cone: HashSet<Sym> = cone.into_iter().flat_map(|rel| books.all(rel)).chain(sites.iter().flat_map(|&(rel, book)| brk!("asks_by_name" => books.all(rel); books.of_book(rel, book, &self.h)))).collect();
        cone.extend(self.refusal_heads(kept));
        loop {
            let n = cone.len();
            for r in kept {
                let head = r.clause.head.rel;
                if !kernel.contains(&head) && !books.met(&r.clause.head).iter().any(|n| cone.contains(n)) {
                    continue;
                }
                if head == self.v.explain_request {
                    match r.clause.head.args.get(1).map(|t| t.kind()) {
                        Some(TermK::Atom(rel)) => {
                            cone.extend(books.all(rel));
                        }
                        Some(TermK::Func(i)) => {
                            cone.extend(books.all(self.h.fname(i)));
                        }
                        _ => return self.whole_world(r.id, self.v.explain_request),
                    }
                }
                let reads = r.clause.body.iter().filter(|_b| {
                    brk!("asks_negation_cut" => !matches!(_b, BodyElem::Neg(_)); true) && brk!("asks_aggregate_cut" => !matches!(_b, BodyElem::Agg(_)); true)
                });
                for l in reads.flat_map(|b| b.lits_deep()) {
                    cone.extend(books.met(l));
                    if l.rel == self.v.derived_by && brk!("asks_derived_by_plain" => false; true) {
                        let named = match l.args.first().map(|t| t.kind()) {
                            Some(TermK::Func(i)) if self.h.fname(i) == self.v.s_fact => self.h.fargs(i).first().and_then(|t| t.as_atom()),
                            _ => None,
                        };
                        match named {
                            Some(rel) => {
                                cone.extend(books.all(rel));
                            }
                            None if brk!("asks_derived_by_unnamed" => false; true) => return self.whole_world(r.id, self.v.derived_by),
                            None => {}
                        }
                    } else if (blind.contains(&l.rel) || l.rel == self.v.hole) && brk!("asks_blind_reflection" => false; true) {
                        return self.whole_world(r.id, l.rel);
                    }
                }
            }
            for (rel, sub) in self.lat.subs() {
                if brk!("asks_dominance_reads" => false; cone.contains(&rel)) {
                    cone.extend(sub.reads.iter().copied());
                }
            }
            if cone.len() == n {
                self.unjudged_outside(&cone, kept);
                return Some(cone);
            }
        }
    }

    /// A promise no rule of the cone reads is not judged (owner, 2026-10-30): the declared functions and trees outside
    /// the cone that rules conclude, said in the diagnostics, as those rules do not run.
    fn unjudged_outside(&mut self, cone: &HashSet<Sym>, kept: &[ERule]) {
        let mut out: Vec<&str> = self.ds.functions.iter().map(|f| f.rel).chain(self.ds.trees.iter().map(|t| t.rel))
            .filter(|r| !self.cone_books.all(*r).iter().any(|n| cone.contains(n)) && kept.iter().any(|k| k.clause.head.rel == *r)).map(|r| self.h.name(r)).collect();
        if out.is_empty() {
            return;
        }
        out.sort();
        out.dedup();
        let d = format!("asks: the promises of {} are not judged, as no rule of the cone reads them", out.join(", "));
        self.diags.push(d);
    }

    /// THE RELATIONS THE KERNEL READS OF EVERY EVALUATION, whatever is asked: `unknown` behind every negation, `shrug`,
    /// the explain requests, and the strata of a well-founded world. A rule concluding one runs in every cone.
    fn kernel_heads(&self) -> Vec<Sym> {
        if brk!("asks_kernel_heads_cut" => true; false) {
            return Vec::new();
        }
        let v = &self.v;
        // (and what the world asks of the outside: a round answers it, and the asked rules may read the answers)
        let mut out = vec![v.unknown, v.shrug, v.explain_request, v.want, v.want_of, v.want_arg];
        if self.well_founded {
            out.push(v.stratum);
        }
        out
    }

    /// THE RULES THAT CAN MAKE THE WHOLE WORLD REFUSE, whose heads join every cone: a rule reading `unknown` or `shrug` (refused when
    /// they arrive after it read them); a rule into a tag, or reading or concluding a subsumptive relation
    /// (refused when not monotone in the dominance); one concluding a relation answered on demand with an
    /// aggregate or a lattice read; under well_founded every aggregate and demand-backed rule; and every
    /// relation a stall of the whole program's rounds leaves unsettled (a recursion through a negation or an
    /// aggregate, refused or stratified only by its data).
    fn refusal_heads(&self, kept: &[ERule]) -> Vec<Sym> {
        if brk!("asks_refusals_cut" => true; false) {
            return Vec::new();
        }
        let v = &self.v;
        let mut out: Vec<Sym> = Vec::new();
        let demand = &self.answer.demand_rels;
        for r in kept {
            let head = r.clause.head.rel;
            let lits: Vec<&Lit> = r.clause.body.iter().flat_map(|b| b.lits_deep()).collect();
            let has_agg = r.clause.body.iter().any(|b| matches!(b, BodyElem::Agg(_)));
            let refusable = lits.iter().any(|l| l.rel == v.unknown || l.rel == v.shrug || self.lat.algebra(l.rel).sub.is_some())
                || self.lat.algebra(head).sub.is_some()
                || self.lat.algebra(head).tag.is_some()
                || (demand.contains(&head) && (has_agg || lits.iter().any(|l| self.lat.is_cell(l.rel))))
                || (self.well_founded && (has_agg || demand.contains(&head)));
            if refusable {
                out.extend(self.cone_books.met(&r.clause.head));
            }
        }
        if self.mode == Mode::Rounds {
            let (lats, dom_edges) = self.lattice_edges();
            let peel = peel_rounds(kept, v, &self.books, &lats, &dom_edges, &HashSet::new());
            if peel.stalled {
                let heads: HashSet<Sym> = kept.iter().flat_map(|r| self.cone_books.met(&r.clause.head)).collect();
                out.extend(peel.stuck.iter().flat_map(|s| self.cone_books.all(*s)).filter(|s| heads.contains(s)));
            }
        }
        out
    }

    /// The lattices, and each dominance with what it reads: what the rounds are peeled by beside the rules.
    pub(super) fn lattice_edges(&self) -> (Vec<Sym>, Vec<(Sym, Sym)>) {
        (self.lat.cell_rels().collect(), self.lat.subs().flat_map(|(p, x)| x.reads.iter().map(move |b| (p, *b))).collect())
    }

    /// What the cone left out the rules of: a relation by its name, or `rel/book` of one whose other books it holds.
    pub fn left_out(&self) -> HashSet<String> {
        self.pruned.iter().map(|n| {
            let rel = self.cone_books.rel(*n);
            let whole = self.cone_books.all(rel).iter().all(|n| *n == rel || self.pruned.contains(n));
            if whole { self.h.name(rel).to_string() } else { self.h.name(*n).replace('[', "/").replace(']', "") }
        }).collect()
    }

    /// Whether the cone left out the rules of a book of `rel`.
    pub fn left_out_of(&self, rel: Sym) -> bool {
        self.cone_books.all(rel).iter().any(|n| self.pruned.contains(n))
    }

    /// THE REFUSAL OF A QUESTION THE CONE CANNOT ANSWER: a relation whose rules it left out, or one the kernel writes
    /// of every rule's evaluation, holds in a world with asks only what the cone's rules made of it.
    pub fn outside_cone(&self, rel: Sym, persp: Term, arity: usize) -> Option<String> {
        self.cone.as_ref()?;
        let v = &self.v;
        let lit = Lit { rel, persp, persp_explicit: true, args: vec![persp; arity], temporal: Temporal::Now };
        let out = |n: &Sym| self.pruned.contains(n);
        let all = self.cone_books.all(rel);
        // (a book or an arity no rule writes is asked of the whole relation)
        let (met, any) = match self.cone_books.met(&lit) {
            m if m == [rel] => (all.clone(), true),
            m => (m, false),
        };
        let kernel = [v.agg_cell, v.agg_member, v.agg_member_prem, v.agg_sealed, v.lattice_member, v.lattice_member_prem, v.dominated_by, v.shrug, v.unknown, v.hole, v.derived_by];
        if !met.iter().any(out) && !kernel.contains(&rel) {
            return None;
        }
        let n = self.h.name(rel);
        // (the book is said where another of the relation's is in the cone)
        let said = match persp.as_atom().filter(|_| !any && all.iter().any(|n| *n != rel && !out(n))) {
            Some(b) => format!("{n}[{}]", self.h.name(b)),
            None => n.to_string(),
        };
        Some(outside_said(&said, n))
    }

    fn whole_world(&mut self, rule: Sym, rel: Sym) -> Option<HashSet<Sym>> {
        self.diags.push(format!(
            "asks: rule {} reads '{}' without naming a relation, which shows every relation's rows, so every rule is kept",
            self.h.name(rule),
            self.h.name(rel)
        ));
        None
    }

    fn prepare(&mut self) {
        self.well_founded = well_founded_declared(&mut self.h, &self.v, &mut self.store);
        self.prov.no_provenance = sealed_bodies(&mut self.h, &self.v, &mut self.store)
            .contains(&self.v.sealed_provenance);
        self.prov.no_witness = self.prov.no_provenance;
        let (rules, diags) = decode_rules(&mut self.h, &self.v, &mut self.store);
        self.plain = !self.cells.agg_forced && !store_has_aggregates(&self.h, &self.v, &mut self.store);
        self.decl_refused.clear();
        self.ds.functions = crate::structure::functions(&self.h, &self.v, &mut self.store);
        self.ds.function_keys = self.ds.functions.iter().map(|f| (f.rel, f.key.clone())).collect();
        self.ds.trees = crate::structure::trees(&self.h, &self.v, &mut self.store);
        let decls = lattice_decls(&mut self.h, &self.v, &mut self.store, &mut self.decl_refused);
        self.tags = crate::tag::Tags::read(&mut self.h, &self.v, &mut self.store, &decls);
        let low = crate::tag::lower(&mut self.h, &self.v, &self.tags, rules);
        let rules = low.rules;
        self.tag_changed = low.changed;
        self.tag_refused = low.refused;
        self.lat.lattice_rows = decls;
        self.lat.lattice_rows.extend(self.tags.as_lattices(&self.v));
        self.lat.read_algebras(&self.v, &self.tags);
        // an order planned for a rule holds the rule's body as it was built then: a view's copy is named by its place
        self.peeled = None;
        let rules = self.view_unfold(rules);
        let rules = self.alias_lower(rules);
        self.register_dominances();
        let widens = lattice_widens(&mut self.h, &self.v, &mut self.store);
        self.lat.read_widens_and_joins(&mut self.h, widens);
        self.register_lattices(&rules);
        // where nothing withdraws and no fact can be staged by two firings (the first is the schedule's), the order
        // candidates come in is unobservable: the set of facts is the contract, and with witnesses kept the set of
        // firings, which `why` ranks by height and signature; only a wall's cut moves with it. Groups and candidates
        // are then in the engine's own order, and under the seal rules are activated by component; a closure is
        // walked either way
        let staged_twice = staged_twice(&self.h, &rules);
        self.store.unordered = !self.lat.has_cells() && (self.prov.no_witness || !staged_twice);
        self.diags.extend(diags);
        self.diags.extend(arity_unconcluded(&self.h, &self.v, &rules, &self.store));
        self.answer = self.safety_answer(&rules);
        self.settle_provenance_mode(&rules);
        let mut kept: Vec<ERule> = Vec::new();
        for r in rules {
            if self.v.is_reserved(r.clause.head.rel) {
                self.diags.push(format!(
                    "rule {} concludes into a kernel relation; not executable",
                    self.h.name(r.id)
                ));
                continue;
            }
            kept.push(self.classify(r));
        }
        self.alias_plan_rules();
        kept = self.prune_to_cone(kept);
        self.next_rules = kept.iter().filter(|r| r.clause.head.temporal == Temporal::Next).map(|r| r.id).collect();
        self.add_carry_rules(&mut kept);
        // WHICH RELATIONS ARE DEMAND-BACKED IS safety.rofl'S ANSWER; grouping
        // the rules that define one is this method's.
        let mut by_rel: HashMap<Sym, Vec<usize>> = HashMap::new();
        for (i, r) in kept.iter().enumerate() {
            if r.clause.head.temporal == Temporal::Next {
                continue;
            }
            by_rel.entry(r.clause.head.rel).or_default().push(i);
        }
        let mut drs: Vec<Sym> = self.answer.demand_rels.clone();
        drs.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        let demand: Vec<(Sym, Vec<usize>)> = drs
            .into_iter()
            .filter_map(|rel| by_rel.get(&rel).map(|is| (rel, is.clone())))
            .collect();
        let demand_names: Vec<Sym> = demand.iter().map(|(r, _)| *r).collect();
        self.mark_demand_premises(&mut kept, &demand);
        self.agg_plans.clear();
        for r in &kept {
            for b in &r.clause.body {
                let BodyElem::Agg(a) = b else { continue };
                let plan = self.agg_plan(r.id, &r.clause, a);
                self.agg_plans.insert((r.id, a.at), Rc::new(plan));
            }
        }
        self.rules = kept.into_iter().map(Rc::new).collect();
        self.reads_assertions = self.rules.iter().any(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| l.rel == self.v.asserted_by));
        if self.reads_assertions {
            self.settle_assertions();
        }
        self.demand.rels = demand.iter().map(|(rel, is)| (*rel, is.iter().map(|&i| self.rules[i].clone()).collect())).collect();
        let (closed, open) = self.demand.demand_closed_rels(&self.h, &mut self.v);
        self.demand.rels.clear();
        // a closed relation is read from the store: its readers fire on its news like any relation's
        for r in self.rules.iter_mut() {
            let r = Rc::get_mut(r).expect("a rule shared before the demand grouping");
            r.has_demand_prem = r.pos_rels.iter().any(|x| demand_names.contains(x) && !closed.contains(x));
        }
        // a rule that calls one not closed is planned again, each call after what binds its arguments
        for r in self.rules.iter_mut() {
            if !r.pos_rels.iter().any(|x| open.contains_key(x)) {
                continue;
            }
            let r = Rc::get_mut(r).expect("a rule shared before the demand grouping");
            let plan = plan_body_calling(&self.h, &r.clause, self.plain, &open);
            let np = if r.lat_close.is_some() { sink_builtins(&self.h, &self.v, plan) } else { plan };
            r.plan = np;
        }
        let refused: HashSet<Sym> = self.lat.cell_rels().chain(demand.iter().map(|(r, _)| *r)).collect();
        self.clo.closures = find_closures(&self.rules, &refused);
        self.clo.closures_engage(&self.store);
        self.rule_at = self.rules.iter().enumerate().map(|(i, r)| (r.id, i)).collect();
        let plain = |rel: Sym| !self.lat.is_cell(rel) && self.lat.algebra(rel).tag.is_none() && self.lat.algebra(rel).sub.is_none();
        let plain: Vec<Rc<ERule>> = self.rules.iter().filter(|r| plain(r.clause.head.rel)).cloned().collect();
        let demanded: HashSet<Sym> = demand.iter().map(|(r, _)| *r).collect();
        self.store.lazy = Some(Rc::new(lazy_negs(&mut self.h, &plain, &demanded)));
        self.lat.widen_rec = self.widen_back_edges();
        self.lat.widen_th = self.widen_thresholds();
        let rels = demand.into_iter().map(|(rel, is)| (rel, is.into_iter().map(|i| self.rules[i].clone()).collect())).collect();
        self.demand.read_rels(rels, &closed, &self.h, &self.v);
        self.vclosure_setup();
        self.drop_done();
    }

    /// A subsumptive relation closes as a lattice does: it is one of `lattices`, its algebra `Dominance`, unless a
    /// lattice or a tag claims the relation too (refused: one algebra per predicate).
    fn register_dominances(&mut self) {
        // the kernel's own sub-evaluation judges the rows; it evaluates none
        let doms = if self.bootstrap { Vec::new() } else { decode_dominances(&mut self.h, &self.v, &mut self.store, &mut self.decl_refused) };
        self.lat.dom_rels = doms.iter().map(|d| d.rel).collect();
        let mut by_rel: Vec<(Sym, Vec<DomRule>)> = Vec::new();
        for d in doms {
            match by_rel.iter_mut().find(|(r, _)| *r == d.rel) {
                Some((_, ds)) => ds.push(d),
                None => by_rel.push((d.rel, vec![d])),
            }
        }
        for (rel, ds) in by_rel {
            let (arity, keylen) = (ds[0].arity, ds[0].keylen);
            if ds.iter().any(|d| d.arity != arity || d.keylen != keylen) || self.lat.is_cell(rel) || self.lat.algebra(rel).tag.is_some() {
                continue;
            }
            let mut reads: Vec<Sym> = Vec::new();
            let mut planned = Vec::new();
            for d in ds {
                let mut bound: Vec<Sym> = Vec::new();
                for t in d.lo.args.iter().chain(&d.hi.args) {
                    self.h.vars_of(*t, &mut bound);
                }
                let (order, _, _, _) = plan_order(&self.h, &[], &d.body, &bound, &[]);
                let plan: Vec<BodyElem> = order.iter().map(|i| d.body[*i].clone()).collect();
                for l in d.body.iter().flat_map(|b| b.lits_deep()) {
                    if !reads.contains(&l.rel) {
                        reads.push(l.rel);
                    }
                }
                planned.push((d, plan));
            }
            self.lat.set_cell(rel, arity, AggOp::Dominance);
            self.lat.algebra_mut(rel).sub = Some(Rc::new(Sub { arity, keylen, doms: planned, reads }));
        }
    }

    /// Whether rows noted of firings are written lazily, which relations are written eagerly, and the sealed warning.
    fn settle_provenance_mode(&mut self, rules: &[DRule]) {
        self.prov.prov_eager = HashSet::new();
        self.prov.lazy = !self.prov.no_provenance && !self.prov.eager_prov;
        if self.prov.lazy && self.answer.reads_provenance {
            match self.lat.provenance_readers(&self.h, &self.v, rules) {
                Some(rels) => self.prov.prov_eager = rels,
                None => self.prov.lazy = false,
            }
        }
        // the rows noted of firings so far are written where the program now reads them
        if !self.prov.lazy || !self.prov.prov_eager.is_empty() {
            self.settle_derived();
        }
        if self.prov.no_provenance && self.answer.reads_provenance {
            self.diags.push(format!(
                "provenance is sealed; rules reading '{}' will match nothing",
                self.h.name(self.v.derived_by)
            ));
        }
    }

    /// The carry rule of every lattice relation a `next` rule concludes into.
    fn add_carry_rules(&mut self, kept: &mut Vec<ERule>) {
        self.carried.clear();
        let mut carried: Vec<Sym> = kept
            .iter()
            .filter(|r| r.clause.head.temporal == Temporal::Next && self.lat.algebra(r.clause.head.rel).is_cell_lit(r.clause.head.args.len()))
            .map(|r| r.clause.head.rel)
            .collect();
        carried.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        carried.dedup();
        for l in carried {
            let r = self.lat.carry_rule(&mut self.h, l);
            self.carried.insert(r.clause.body[0].lit().unwrap().rel, l);
            kept.push(r);
        }
    }

    /// Which rules read a demand-backed relation, which of them must wait for it to be complete, and which
    /// relations wake each.
    fn mark_demand_premises(&self, kept: &mut [ERule], demand: &[(Sym, Vec<usize>)]) {
        let demand_names: Vec<Sym> = demand.iter().map(|(r, _)| *r).collect();
        let mut strict: HashSet<Sym> = HashSet::new();
        loop {
            let more: Vec<Sym> = demand
                .iter()
                .filter(|(rel, is)| {
                    !strict.contains(rel)
                        && is.iter().any(|&i| {
                            let r = &kept[i];
                            r.has_neg || r.has_agg || !r.lattice_outer.is_empty() || r.pos_rels.iter().any(|x| strict.contains(x))
                        })
                })
                .map(|(rel, _)| *rel)
                .collect();
            if more.is_empty() {
                break;
            }
            strict.extend(more);
        }
        for r in kept.iter_mut() {
            r.has_demand_prem = r.pos_rels.iter().any(|x| demand_names.contains(x));
            r.demand_strict = r.pos_rels.iter().any(|x| strict.contains(x));
            let mut trig: Vec<Sym> = Vec::new();
            for p in &r.pos_rels {
                match self.answer.trigger.get(p) {
                    Some(xs) => {
                        for x in xs {
                            if !trig.contains(x) {
                                trig.push(*x);
                            }
                        }
                    }
                    None => {
                        if !trig.contains(p) {
                            trig.push(*p);
                        }
                    }
                }
            }
            r.trigger_rels = trig;
        }
    }

    /// The rules the asks reach, and what is left out of the world; all of them where nothing is asked.
    fn prune_to_cone(&mut self, mut kept: Vec<ERule>) -> Vec<ERule> {
        self.cone = self.asks_cone(&kept);
        self.pruned.clear();
        self.pruned_reads_hole = false;
        self.lower_full = None;
        if self.cone.is_some() {
            self.note_lower_full(&kept);
        }
        if let Some(cone) = &self.cone {
            let kernel = self.kernel_heads();
            let books = &self.cone_books;
            let (runs, out): (Vec<ERule>, Vec<ERule>) = kept.into_iter().partition(|r| kernel.contains(&r.clause.head.rel) || books.met(&r.clause.head).iter().any(|n| cone.contains(n)));
            self.pruned = out.iter().flat_map(|r| books.met(&r.clause.head)).collect();
            let hole = self.v.hole;
            self.pruned_reads_hole = out.iter().any(|r| r.clause.body.iter().any(|b| matches!(b, BodyElem::Pos(l) | BodyElem::Neg(l) if l.rel == hole)));
            kept = runs;
        }
        kept
    }

    fn classify(&mut self, r: DRule) -> ERule {
        let (plan, stuck, _, _) = plan_body(&self.h, &r.clause);
        let plan = if self.plain { plan_body_plain(&self.h, &r.clause) } else { plan };
        let safe = stuck.is_none() && !self.answer.unsafe_rules.contains(&r.id);
        let mut has_neg = false;
        let mut has_agg = false;
        let mut has_thr = false;
        let mut thr_rels = Vec::new();
        let mut pos_rels = Vec::new();
        for b in &plan {
            match b {
                BodyElem::Pos(l) => pos_rels.push(l.rel),
                BodyElem::Neg(_) => has_neg = true,
                BodyElem::Agg(a) if a.op == AggOp::AtLeast => {
                    has_thr = true;
                    for x in &a.body {
                        match x {
                            BodyElem::Pos(l) => {
                                pos_rels.push(l.rel);
                                if !thr_rels.contains(&l.rel) {
                                    thr_rels.push(l.rel);
                                }
                            }
                            BodyElem::Neg(_) => has_neg = true,
                            _ => {}
                        }
                    }
                }
                BodyElem::Agg(_) => has_agg = true,
                BodyElem::Bi { .. } => {}
            }
        }
        let lattice_outer = self.answer.lattice_outer.get(&r.id).cloned().unwrap_or_default();
        let head = &r.clause.head;
        let lat_close = match self.lat.algebra(head.rel).cell {
            Some((n, _)) if head.temporal != Temporal::Next && head.args.len() == n => Some(head.rel),
            _ => pos_rels.iter().copied().find(|p| self.lat.is_cell(*p) && !lattice_outer.contains(p)),
        };
        let plan = if lat_close.is_some() { sink_builtins(&self.h, &self.v, plan) } else { plan };
        ERule {
            id: r.id,
            clause: r.clause,
            canon: r.canon,
            safe,
            has_neg,
            has_agg,
            has_thr,
            thr_rels,
            lattice_outer,
            lat_close,
            pos_rels,
            has_demand_prem: false,
            demand_strict: false,
            trigger_rels: Vec::new(),
            plan,
        }
    }

    /// Plan one aggregate element of a rule: the order its inner body is
    /// solved in, which shared variables are correlation and which it groups
    /// by, and what it reads.
    fn agg_plan(&self, rid: Sym, c: &Clause, a: &Agg) -> AggPlan {
        let k = a.at as usize - 1;
        let (_, _, _, before) = plan_elems(&self.h, &[], &c.body[..k], &[], &[]);
        let (corr, group): (Vec<usize>, Vec<usize>) =
            (0..a.shared.len()).partition(|i| before.contains(&a.shared[*i]));
        let (inner_order, _, _, _) = plan_order(&self.h, &[], &a.body, &before, &[]);
        let mut rels: Vec<Sym> = Vec::new();
        for l in a.body.iter().flat_map(|b| b.lits_deep()) {
            if !rels.contains(&l.rel) {
                rels.push(l.rel);
            }
        }
        AggPlan {
            op: a.op,
            inner_order,
            corr,
            group,
            rels,
            empty_zero: self.answer.empty_zero.contains(&(rid, a.at)),
        }
    }

    /// ASK safety.rofl. The kernel's own program, run in a store of its own,
    /// under the stock evaluator with `bootstrap` set — which is the rung that
    /// stops the tower: a bootstrap evaluation asks nothing of anybody.
    fn safety_answer(&mut self, rules: &[DRule]) -> RuleAnswer {
        let known = self.known_answer.take();
        if self.bootstrap || (rules.is_empty() && self.lat.lattice_rows.is_empty() && self.lat.dom_rels.is_empty()) {
            return RuleAnswer::default();
        }
        let mut h = std::mem::take(&mut self.h);
        let mut pol = policy_store(&mut h, &self.v, crate::kernel::safety());
        self.seed_base_judgements(&mut h, &mut pol, rules);
        for (rel, n, op) in self.tags.as_lattices(&self.v) {
            pol.add(&h, self.v.lattice_decl, self.v.kernel_persp, &[Term::atom(rel), Term::int(n as i64), Term::atom(op)], F_BASE);
        }
        self.seed_rule_slots(&mut h, &mut pol, rules);
        // A LATTICE'S EXTRA INPUTS, seeded only for a program that declares one.
        let lattices = self.lat.lattice_rows.clone();
        self.seed_orders_and_lattices(&mut h, &mut pol, rules, &lattices);
        let mut judged: Vec<Vec<Term>> = pol
            .all_facts()
            .into_iter()
            .map(|f| {
                let r = pol.rec(f);
                let mut k = vec![Term::atom(r.rel), Term::atom(r.persp)];
                k.extend_from_slice(pol.args(f));
                k
            })
            .collect();
        judged.sort_unstable();
        judged.push(self.tag_refused.iter().flat_map(|(a, b)| [Term::atom(*a), Term::atom(*b)]).collect());
        if let Some(a) = known {
            self.safety_memo = Some(Rc::new((judged, a.clone(), None)));
            self.h = h;
            return a;
        }
        if let Some((_, answer, err)) = self.safety_memo.as_deref().filter(|m| m.0 == judged) {
            if let Some(e) = err {
                self.diags.push(e.clone());
            }
            self.h = h;
            return answer.clone();
        }
        let kept = judged::file(&h, &judged);
        if let Some(a) = kept.as_deref().and_then(|p| judged::read(&mut h, p)) {
            self.safety_memo = Some(Rc::new((judged, a.clone(), None)));
            self.h = h;
            return a;
        }
        let mut sub = Eval::new(h, pol, POLICY_BUDGET, Mode::Strata, true);
        let h = std::mem::take(&mut sub.h);
        self.kernel_unrun = Some(Rc::new(sub.clone()));
        // (the refusal of the policy's world is the program's, said as a diagnostic: the caller is a library's, not a
        // process mesh may end)
        sub.h = h.clone();
        let (mut sub, res) = match handed(sub) {
            Ok(e) => (e, Ok(())),
            Err(halt) => (Eval::new(h, Store::default(), POLICY_BUDGET, Mode::Strata, true), Err(halt)),
        };
        let mut h = std::mem::take(&mut sub.h);
        let pol = &mut sub.store;
        let err = match res {
            Ok(()) => None,
            Err(Halt::Strat(m, _)) => Some(m),
            Err(e) => Some(format!("safety.rofl did not settle: {e:?}")),
        };
        if let Some(e) = &err {
            self.diags.push(e.clone());
        }
        let answer = self.read_answer(&mut h, pol, rules, &lattices);
        if let (Some(p), None) = (&kept, &err) {
            judged::write(&h, p, &answer);
        }
        self.h = h;
        let sub = Rc::new((judged.clone(), sub));
        self.kernel_eval = Some(sub.clone());
        self.safety_memo = Some(Rc::new((judged, answer.clone(), err)));
        answer
    }

    fn seed_base_judgements(&mut self, h: &mut Heap, pol: &mut Store, rules: &[DRule]) {
        for rel in [
            self.v.premise_lit,
            self.v.conclusion_lit,
            self.v.has_premise,
            self.v.concludes,
            self.v.conclusion_tense,
            self.v.premise_pos,
            self.v.premise_neg,
            self.v.premise_agg,
            self.v.uses_builtin,
            self.v.structure_decl,
            self.v.reserved,
            self.v.lattice_decl,
            brk!("widen_row_unread" => self.v.lattice_decl; self.v.lattice_widen),
            self.v.dominance,
            brk!("order_row_unread" => self.v.lattice_decl; self.v.order_comp),
        ] {
            for f in self.store.rel_all(h, rel) {
                let persp = self.store.rec(f).persp;
                let args = self.store.args(f).to_vec();
                // a rule `tag::lower` rewrote is judged as it runs, below
                if args.first().and_then(|a| a.as_atom()).is_some_and(|r| self.tag_changed.contains(&r)) && rel != self.v.lattice_decl {
                    continue;
                }
                pol.add(h, rel, persp, &args, F_BASE);
            }
        }
        // WHAT RUNS FOR A TAG, judged: each rewritten clause's reflection
        // under its own id, and an idempotent tag's order lattice
        let seeded = [
            self.v.premise_lit, self.v.conclusion_lit, self.v.has_premise, self.v.concludes,
            self.v.conclusion_tense, self.v.premise_pos, self.v.premise_neg, self.v.premise_agg, self.v.uses_builtin,
        ];
        for r in rules.iter().filter(|r| self.tag_changed.contains(&r.id)) {
            let (enc, facts) = encode_rule(h, &self.v, &r.clause);
            let enc = h.intern(&enc);
            for f in facts.into_iter().filter(|f| seeded.contains(&f.rel)) {
                let mut args = f.args;
                if args[0].as_atom() == Some(enc) {
                    args[0] = Term::atom(r.id);
                }
                pol.add(h, f.rel, self.v.kernel_persp, &args, F_BASE);
            }
        }
    }

    fn seed_rule_slots(&self, h: &mut Heap, pol: &mut Store, rules: &[DRule]) {
        let s_head = h.atom("head");
        let s_pos = h.atom("pos");
        let s_left = h.atom("left");
        let s_right = h.atom("right");
        let s_agg = Term::atom(self.v.slot_agg);
        let s_agg_res = Term::atom(self.v.slot_agg_res);
        let main = self.v.main;
        let lit_arity = h.atom("lit_arity").as_atom().unwrap();
        let arity = |h: &Heap, pol: &mut Store, r: Term, k: i64, l: &Lit| {
            pol.add(h, lit_arity, main, &[r, Term::int(k), Term::atom(l.rel), Term::int(l.args.len() as i64)], F_BASE);
        };
        for r in rules {
            let rid = Term::atom(r.id);
            let slot = |h: &mut Heap, pol: &mut Store, k: i64, name: Term, ts: &[Term]| self.seed_slot(h, pol, rid, k, name, ts);
            let mut head_ts = r.clause.head.args.clone();
            head_ts.push(r.clause.head.persp);
            slot(h, pol, 0, s_head, &head_ts);
            arity(h, pol, rid, 0, &r.clause.head);
            for (i, b) in r.clause.body.iter().enumerate() {
                let k = i as i64 + 1;
                if let BodyElem::Pos(l) | BodyElem::Neg(l) = b {
                    arity(h, pol, rid, k, l);
                }
                match b {
                    BodyElem::Pos(l) => {
                        let mut ts = l.args.clone();
                        ts.push(l.persp);
                        slot(h, pol, k, s_pos, &ts);
                    }
                    BodyElem::Bi { l, r: rr, .. } => {
                        slot(h, pol, k, s_left, &[*l]);
                        slot(h, pol, k, s_right, &[*rr]);
                    }
                    BodyElem::Neg(_) => {}
                    // AN AGGREGATE BINDS ITS SHARED VARIABLES AND ITS RESULT,
                    // and its inner body is judged as a rule of its own,
                    // `$inner(R, K)`, whose head is what the fold reads.
                    BodyElem::Agg(a) => {
                        let shared: Vec<Term> = a.shared.iter().map(|v| Term::var(*v)).collect();
                        slot(h, pol, k, s_agg, &shared);
                        // a threshold reads N and binds nothing of it
                        let res: &[Term] = if a.op == AggOp::AtLeast { &[] } else { std::slice::from_ref(&a.result) };
                        slot(h, pol, k, s_agg_res, res);
                        let inner = h.mkf(self.v.s_inner, &[rid, Term::int(k)]);
                        pol.add(h, self.v.agg_inner, main, &[rid, Term::int(k), inner], F_BASE);
                        let mut head: Vec<Term> = a.vals.clone();
                        head.extend(a.keys.iter().copied());
                        head.extend(shared.iter().copied());
                        self.seed_slot(h, pol, inner, 0, s_head, &head);
                        for (j, x) in a.body.iter().enumerate() {
                            let kj = Term::int(j as i64 + 1);
                            let kp = self.v.kernel_persp;
                            pol.add(h, self.v.has_premise, kp, &[inner, kj], F_BASE);
                            let rx = reify_body_elem(h, &self.v, x);
                            pol.add(h, self.v.premise_lit, kp, &[inner, kj, rx], F_BASE);
                            if let BodyElem::Pos(l) | BodyElem::Neg(l) = x {
                                arity(h, pol, inner, j as i64 + 1, l);
                            }
                            match x {
                                BodyElem::Pos(l) => {
                                    let mut ts = l.args.clone();
                                    ts.push(l.persp);
                                    self.seed_slot(h, pol, inner, j as i64 + 1, s_pos, &ts);
                                }
                                BodyElem::Bi { l, r: rr, .. } => {
                                    self.seed_slot(h, pol, inner, j as i64 + 1, s_left, &[*l]);
                                    self.seed_slot(h, pol, inner, j as i64 + 1, s_right, &[*rr]);
                                }
                                BodyElem::Neg(_) | BodyElem::Agg(_) => {}
                            }
                        }
                    }
                }
            }
        }
    }

    fn seed_orders_and_lattices(&mut self, h: &mut Heap, pol: &mut Store, rules: &[DRule], lattices: &[(Sym, usize, Sym)]) {
        let main = self.v.main;
        // A DECLARED ORDER'S RELATIONS and how many values each compares
        let mut ords: Vec<(Sym, usize)> = Vec::new();
        for f in self.store.rel_all(h, self.v.order_comp) {
            if let Some(p) = self.store.args(f)[0].as_atom() {
                match ords.iter_mut().find(|(q, _)| *q == p) {
                    Some(o) => o.1 += 1,
                    None => ords.push((p, 1)),
                }
            }
        }
        if !lattices.is_empty() || !ords.is_empty() {
            let (s_neg, s_hkey, s_hval, s_lkey, s_lval) = (
                Term::atom(self.v.slot_neg),
                Term::atom(self.v.slot_hkey),
                Term::atom(self.v.slot_hval),
                Term::atom(self.v.slot_lkey),
                Term::atom(self.v.slot_lval),
            );
            let is_lat = |rel: Sym| lattices.iter().any(|(p, _, _)| *p == rel);
            let ord_of = |rel: Sym| ords.iter().find(|(p, _)| *p == rel).map(|(_, m)| *m);
            let s_oval = h.atom("oval");
            let s_bad = h.atom("order_bad_read");
            let s_bad = s_bad.as_atom().unwrap();
            for r in rules {
                let rid = Term::atom(r.id);
                let head = &r.clause.head;
                if let Some(m) = ord_of(head.rel).filter(|_| !brk!("order_head_unseeded" => true; false)) {
                    let n = head.args.len();
                    let (key, comps) = head.args.split_at(n.saturating_sub(m));
                    let mut ks: Vec<Term> = key.to_vec();
                    ks.extend(comps.iter().filter(|t| !t.is_var()).copied());
                    ks.push(head.persp);
                    self.seed_slot(h, pol, rid, 0, s_hkey, &ks);
                    for (i, t) in comps.iter().enumerate() {
                        if let TermK::Var(x) = t.kind() {
                            let name = h.name(x).to_string();
                            let name = h.string(&name);
                            pol.add(h, self.v.premise_var, main, &[rid, Term::int(0), s_oval, Term::int(i as i64 + 1), name], F_BASE);
                        }
                    }
                }
                if is_lat(head.rel) {
                    let n = head.args.len();
                    let mut key: Vec<Term> = head.args[..n.saturating_sub(1)].to_vec();
                    key.push(head.persp);
                    self.seed_slot(h, pol, rid, 0, s_hkey, &key);
                    let val: Vec<Term> = head.args.last().filter(|t| t.is_var()).copied().into_iter().collect();
                    self.seed_slot(h, pol, rid, 0, s_hval, &val);
                }
                for (i, b) in r.clause.body.iter().enumerate() {
                    let k = i as i64 + 1;
                    match b {
                        BodyElem::Neg(l) => {
                            let mut ts = l.args.clone();
                            ts.push(l.persp);
                            self.seed_slot(h, pol, rid, k, s_neg, &ts);
                        }
                        BodyElem::Pos(l) if ord_of(l.rel).is_some() => {
                            let m = ord_of(l.rel).unwrap();
                            let n = l.args.len();
                            let (key, comps) = l.args.split_at(n.saturating_sub(m));
                            let mut ks: Vec<Term> = key.to_vec();
                            ks.push(l.persp);
                            self.seed_slot(h, pol, rid, k, s_lkey, &ks);
                            let mut seen: Vec<Sym> = Vec::new();
                            for t in key {
                                h.vars_of(*t, &mut seen);
                            }
                            let mut bad = false;
                            for (i, t) in comps.iter().enumerate() {
                                match t.kind() {
                                    TermK::Var(x) if !seen.contains(&x) => {
                                        seen.push(x);
                                        let name = h.name(x).to_string();
                                        let name = h.string(&name);
                                        pol.add(h, self.v.premise_var, main, &[rid, Term::int(k), s_oval, Term::int(i as i64 + 1), name], F_BASE);
                                    }
                                    _ => bad = true,
                                }
                            }
                            if bad {
                                pol.add(h, s_bad, main, &[rid, Term::int(k)], F_BASE);
                            }
                        }
                        BodyElem::Pos(l) if is_lat(l.rel) => {
                            let n = l.args.len();
                            let mut key: Vec<Term> = l.args[..n.saturating_sub(1)].to_vec();
                            key.push(l.persp);
                            self.seed_slot(h, pol, rid, k, s_lkey, &key);
                            let val: Vec<Term> = l.args.last().copied().into_iter().collect();
                            self.seed_slot(h, pol, rid, k, s_lval, &val);
                        }
                        BodyElem::Bi { op, l, r: rr } if *op == self.v.op_is => {
                            if let Some((opname, a, b2)) = arith_shape(h, *rr) {
                                let res = reify_term(h, &self.v, *l);
                                let (a, b2) = (reify_term(h, &self.v, a), reify_term(h, &self.v, b2));
                                let opt = h.string(&opname);
                                pol.add(h, self.v.premise_arith, main, &[rid, Term::int(k), res, opt, a, b2], F_BASE);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn read_answer(&self, h: &mut Heap, pol: &mut Store, rules: &[DRule], lattices: &[(Sym, usize, Sym)]) -> RuleAnswer {
        let atoms = |h: &mut Heap, pol: &mut Store, rel: Sym| -> Vec<Sym> {
            let mut out = Vec::new();
            for f in pol.rel_all(h, rel) {
                if let Some(a) = pol.args(f)[0].as_atom() {
                    if !out.contains(&a) {
                        out.push(a);
                    }
                }
            }
            out
        };
        let trigger = Self::grouped(self.atom_pairs(h, pol, self.v.trigger_of));
        let (agg_refused, lattice_refused) = self.read_refusals(h, pol, rules, lattices);
        let lattice_outer = Self::grouped(self.atom_pairs(h, pol, self.v.lattice_outer));
        let mut empty_zero: HashSet<(Sym, u32)> = HashSet::new();
        for f in pol.rel_all(h, self.v.empty_zero) {
            let args = pol.args(f);
            if let (Some(r), Some(k)) = (args[0].as_atom(), args[1].as_int()) {
                empty_zero.insert((r, k as u32));
            }
        }
        RuleAnswer {
            unsafe_rules: atoms(h, pol, self.v.unsafe_rule),
            demand_rels: atoms(h, pol, self.v.demand_rel),
            trigger,
            late: atoms(h, pol, self.v.late_rule),
            reads_provenance: pol.rel_count(self.v.provenance_reader) > 0,
            agg_refused,
            empty_zero,
            reads_members: pol.rel_count(self.v.member_reader) > 0,
            lattice_refused,
            lattice_outer,
            reads_lattice_members: pol.rel_count(self.v.lattice_member_reader) > 0,
            reads_dominated: pol.rel_count(self.v.dominated_reader) > 0,
        }
    }

    /// The rows of a binary relation whose two arguments are atoms, in row order.
    fn atom_pairs(&self, h: &Heap, pol: &mut Store, rel: Sym) -> Vec<(Sym, Sym)> {
        pol.rel_all(h, rel).into_iter().filter_map(|f| Some((pol.args(f)[0].as_atom()?, pol.args(f)[1].as_atom()?))).collect()
    }

    fn grouped(pairs: Vec<(Sym, Sym)>) -> HashMap<Sym, Vec<Sym>> {
        let mut out: HashMap<Sym, Vec<Sym>> = HashMap::new();
        for (a, b) in pairs {
            let e = out.entry(a).or_default();
            if !e.contains(&b) {
                e.push(b);
            }
        }
        out
    }

    fn read_refusals(&self, h: &mut Heap, pol: &mut Store, rules: &[DRule], lattices: &[(Sym, usize, Sym)]) -> (Vec<(Sym, Sym)>, Vec<(Sym, Sym)>) {
        let mut agg_refused = self.atom_pairs(h, pol, self.v.agg_refused);
        agg_refused.extend(set_spelling_refusals(h, &self.v, rules, lattices));
        agg_refused.extend(self.tag_refused.iter().copied());
        agg_refused.sort_by(|a, b| cmp_js(h.name(a.0), h.name(b.0)).then(cmp_js(h.name(a.1), h.name(b.1))));
        let mut lattice_refused = self.atom_pairs(h, pol, self.v.lattice_refused);
        lattice_refused.sort_by(|a, b| cmp_js(h.name(a.0), h.name(b.0)).then(cmp_js(h.name(a.1), h.name(b.1))));
        (agg_refused, lattice_refused)
    }

    /// `premise_var` and `slot_arity` rows for one slot, as `safety_answer`
    /// seeds every other slot.
    fn seed_slot(&self, h: &mut Heap, pol: &mut Store, rid: Term, k: i64, name: Term, ts: &[Term]) {
        let mut vs: Vec<Sym> = Vec::new();
        for t in ts {
            h.vars_of(*t, &mut vs);
        }
        let main = self.v.main;
        let mut i = 0i64;
        for var in &vs {
            i += 1;
            let vname = h.name(*var).to_string();
            let vs_t = h.string(&vname);
            pol.add(h, self.v.premise_var, main, &[rid, Term::int(k), name, Term::int(i), vs_t], F_BASE);
        }
        pol.add(h, self.v.slot_arity, main, &[rid, Term::int(k), name, Term::int(i)], F_BASE);
    }

    // ----------------------------------------------------------------- run

    /// A COPY OF THE WORLD, at 3 ms against 383 for a rebuild — and of almost
    /// nothing once the heap and the store are frozen (`Session::fork`), when
    /// their clones share the frozen base and copy only what lies above it.
    ///
    /// Every other field is copied — the prepared rules, the
    /// counters. `prepare` is NOT re-run, and that is the whole saving: the
    /// 383 ms is peeling the strata and planning the bodies of the packs, and
    /// a fork inherits the answer rather than recomputing it.
    ///
    /// The rules are `Rc`, so the clone shares them rather than copying them:
    /// a plan is immutable once prepared, and a fork that rewrote one would be
    /// a different program, not a different world.
    ///
    /// The measured counters (`steps`, `peak_rows`, `argm_by_rule`) come along
    /// as they are. A caller measuring a fork should read the DIFFERENCE, and
    /// resetting them here would silently discard what the core already spent.
    pub fn fork(&self) -> Eval {
        self.clone()
    }

    /// The values the tick before staged into lattice cells, which their cells fold: taken out of the store as an
    /// evaluation reads them, for the store to hold what the cells closed on.
    pub fn staged_to_cells(&mut self) {
        if !self.lat.has_cells() {
            return;
        }
        let ids: Vec<FactId> = self.store.all_facts().into_iter().filter(|&f| self.store.rec(f).base() && self.store.rec(f).tick_scope() && self.lat.is_cell(self.store.rec(f).rel)).collect();
        for &f in &ids {
            let (rel, persp) = (self.store.rec(f).rel, self.store.rec(f).persp);
            self.stage_to_cell(rel, persp, self.store.args(f).to_vec());
        }
        self.store.remove_many(&ids);
    }

    pub fn stage_to_cell(&mut self, rel: Sym, persp: Sym, args: Vec<Term>) {
        let rule = self.h.intern(&format!("{}@next", self.h.name(rel)));
        self.stage_kept(vec![(StagedFact { rel, persp, args, rule, prems: Vec::new() }, Vec::new())]);
    }

    /// `staged_to_cells` undone, for the world to be evaluated or written as it was given.
    pub fn staged_from_cells(&mut self) {
        for (_, f) in self.staged_sorted() {
            self.store.put(&self.h, f.rel, f.persp, &f.args, F_BASE | crate::store::F_TICK);
        }
        self.leave_staged();
    }

    pub fn leave_staged(&mut self) {
        self.staged.clear();
        self.staged_alts.clear();
    }

    pub fn staged_keys(&self) -> Vec<String> {
        self.staged_sorted().into_iter().map(|(k, _)| k).collect()
    }

    pub fn is_staged(&self, rel: Sym, persp: Sym, args: &[Term]) -> bool {
        self.staged.contains_key(&(rel, persp, args.into()))
    }

    /// The world without what an evaluation concluded: its facts as they were given.
    pub fn leave_given(&mut self) {
        if self.store.concluded {
            let derived: Vec<FactId> = self.store.ids_here().filter(|&i| self.store.alive(i) && !self.store.rec(i).base()).collect();
            self.store.remove_many(&derived);
            self.store.concluded = false;
        }
        self.staged_from_cells();
        // (the rows of a closure answered from its tree are conclusions too)
        for v in &mut self.store.virtuals {
            v.forests = Rc::from(Vec::new());
        }
    }

    /// An evaluation, and for a world whose widened cells settled, the
    /// descending pass that narrows them (`narrow_descend`) and the
    /// evaluation again with what it found.
    pub fn run(&mut self) -> Result<Outcome, Halt> {
        // (a world is evaluated on mesh, as the kernel's policy is; what mesh handed back before is its answer, not the world's facts: the world is given again without it)
        self.leave_given();
        if self.view_facts_moved() {
            self.reprepare();
        }
        // (a world refused stays as it was given, dirty; one mesh kept takes the change on by delta, and one it
        // declines so is evaluated whole)
        let mut given = self.clone();
        given.mesh_world = true;
        let out = match handed(given) {
            Err(Halt::Strat(m, _)) if m.starts_with("then: not by delta") => {
                // (the run that ended so had said the world was taken on)
                crate::mesh::RESUMED.lock().unwrap().take();
                let mut given = self.clone();
                (given.mesh_world, given.mesh_kept) = (true, Err("the change was declined"));
                let why = m.trim_start_matches("then: not by delta").trim_start_matches(": ").to_string();
                handed(given).map(|mut e| {
                    e.mesh_taken = Some(Err(why));
                    e
                })
            }
            r => r,
        };
        match out {
            Ok(e) => *self = e,
            Err(h) => {
                self.store.dirty = true;
                return Err(h);
            }
        }
        self.store.dirty = false;
        // (the budget the tick was given and what mesh spent of it travel with the world, as a replay needs them)
        self.store.note_eval(self.budget, self.steps, self.store.partial_eval);
        Ok(Outcome { partial: self.store.partial_eval, staged: 0 })
    }

    /// Each relation's round as the rules alone rank it, by name: the round a why says an aggregate's reads sealed at
    /// (rust/mesh, which evaluates the world itself and says its whys as this engine does).
    pub fn rounds_by_name(&mut self) -> HashMap<String, u32> {
        let _ = self.peel_ahead();
        let rounds = match &self.peeled {
            Some(p) => p.1.clone(),
            None => return HashMap::new(),
        };
        rounds.into_iter().map(|(k, v)| (self.h.name(k).to_string(), v)).collect()
    }

    /// The rounds are the rules' alone unless the data ranks a component: peeled once while the rules stand, for this
    /// world and its forks (the books name relations in the heap: a fork made after shares the names). Some: the
    /// rules alone stall, with what was peeled.
    pub(super) fn peel_ahead(&mut self) -> Option<(Peel, Vec<Sym>, Vec<(Sym, Sym)>)> {
        if self.peeled.is_some() {
            return None;
        }
        let (lats, dom_edges) = self.lattice_edges();
        self.refresh_books();
        let peel = peel_rounds(&self.rules, &self.v, &self.books, &lats, &dom_edges, &HashSet::new());
        if peel.stalled {
            return Some((peel, lats, dom_edges));
        }
        self.peeled = Some(Rc::new((self.books.clone(), self.books.rounds(&peel.round))));
        None
    }

    /// The promises checked after an addition: on the facts it made new where it knows them (a key a new row shares
    /// with another, a child given a second parent or an edge that closes a cycle), the whole check where one may be
    /// broken or it does not know them, which names the break.
    pub fn check_promises_added(&mut self) -> Result<(), Halt> {
        let (new, trees) = (std::mem::take(&mut self.ds.unjudged), std::mem::take(&mut self.ds.unjudged_trees));
        if let Err(m) = crate::structure::check_functions(&self.h, &self.store, &new).and_then(|_| crate::structure::check_trees(&self.h, &self.store, &trees, self.par.threads)) {
            self.add.fresh = None;
            self.ds.promise_broken = Some(m.clone());
            return Err(Halt::Strat(m, String::new()));
        }
        match self.add.fresh.take() {
            Some(ids) if !cfg!(feature = "breaks") && self.promises_hold_at(&ids) => {
                self.ds.promise_broken = None;
                Ok(())
            }
            _ => self.ds.check_promises(&self.h, &self.store, self.par.threads),
        }
    }

    fn promises_hold_at(&mut self, ids: &[FactId]) -> bool {
        let functions = self.ds.functions.clone();
        for f in &functions {
            let n = f.key.len() + f.to.len();
            for &id in ids {
                let rec = self.store.rec(id);
                if rec.rel != f.rel || !self.store.alive(id) || self.store.arity(id) != n {
                    continue;
                }
                let a = self.store.args(id).to_vec();
                let vals: Vec<Term> = f.key.iter().map(|i| a[*i]).collect();
                let Some(same) = self.rows_at(f.rel, rec.persp, n, &f.key, &vals) else { return false };
                if same.iter().any(|&o| o != id && self.store.alive(o) && f.to.iter().any(|i| self.store.args(o)[*i] != a[*i])) {
                    return false;
                }
            }
        }
        let trees: Vec<Sym> = self.ds.trees.iter().map(|t| t.rel).collect();
        for rel in trees {
            let mut rooted: FxSet<(Sym, u64)> = FxSet::default();
            for &id in ids {
                let rec = self.store.rec(id);
                if rec.rel != rel || !self.store.alive(id) {
                    continue;
                }
                let &[p, c] = self.store.args(id) else { continue };
                let parents = |e: &mut Eval, t: Term| -> Option<Vec<FactId>> { e.rows_at(rel, rec.persp, 2, &[1], &[t]) };
                if parents(self, c).is_none_or(|ps| ps.len() != 1) {
                    return false;
                }
                // the edge closes a cycle where its parent's chain comes back to a node of it (each node has one parent
                // here); a chain that reaches a root, or a node known to, is noted so
                let mut path: FxSet<u64> = FxSet::default();
                let mut x = p;
                loop {
                    if rooted.contains(&(rec.persp, x.bits())) {
                        break;
                    }
                    if !path.insert(x.bits()) || x == c {
                        return false;
                    }
                    match parents(self, x).as_deref() {
                        Some([]) => break,
                        Some([e]) => x = self.store.args(*e)[0],
                        _ => return false,
                    }
                }
                rooted.extend(path.into_iter().map(|b| (rec.persp, b)));
            }
        }
        true
    }

    /// The live rows of `rel` in `persp` of arity `n` with `vals` at `pos`: from the index, or read whole where the
    /// relation is too small to have one; None where it is large and not indexed so.
    fn rows_at(&mut self, rel: Sym, persp: Sym, n: usize, pos: &[usize], vals: &[Term]) -> Option<Vec<FactId>> {
        let rows = match self.store.arg_matches(&self.h, rel, Some(persp), n, pos, vals) {
            Some(rows) => rows,
            None if self.store.rel_len_est(rel, Some(persp)) <= 256 => self.store.rel_persp(&self.h, rel, persp),
            None => return None,
        };
        Some(rows.into_iter().filter(|&o| self.store.alive(o) && self.store.arity(o) == n && pos.iter().zip(vals).all(|(i, v)| self.store.args(o)[*i] == *v)).collect())
    }

    /// `unknown(A)` for an unknown A: the atom as a term, in its own book, a
    /// lattice cell's value and a position not known standing for the unknown
    /// value; every row of `unknown` when A's book is not known.
    fn meta_of(&mut self, u: &Unknown) -> Unknown {
        match u {
            Unknown::Tuple(rel, p, args) => {
                let at = atom_term(&mut self.h, *rel, args);
                Unknown::Tuple(self.v.unknown, *p, vec![at].into())
            }
            Unknown::Cell((rel, p, key)) => {
                let n = self.lat.algebra(*rel).cell.map_or(key.len() + 1, |x| x.0);
                let mut a = key.to_vec();
                a.resize(n.max(key.len() + 1), self.unk.unknown_value);
                let at = atom_term(&mut self.h, *rel, &a);
                Unknown::Tuple(self.v.unknown, *p, vec![at].into())
            }
            Unknown::Rel(_) => Unknown::Rel(self.v.unknown),
        }
    }

    fn rule_marker(&mut self, rule: Sym) -> Term {
        self.h.mkf(self.v.s_rule_hole, &[Term::atom(rule)])
    }

    /// A hole row this evaluation writes or meets again; an inherited one is
    /// reached from what the carry is working from.
    /// A hole row is charged once an evaluation meets it, written then or
    /// by an evaluation before: what one evaluation holds is its own count,
    /// not the store's history.
    fn charge_hole_row(&mut self) {
        self.rows += 1;
        if self.rows > self.peak_rows {
            self.peak_rows = self.rows;
        }
    }

    fn hole_met(&mut self, target: Term, cause: Sym) -> bool {
        let fresh = self.shrug.holes_met.insert((target, cause));
        self.shrug.holes_now.push((target, cause));
        if self.h.name(cause) == "support_withdrawn" {
            if let Some(src) = self.shrug.carry_src.clone() {
                self.shrug.unk_edges.push((Node::Hole(target), src));
            }
            for src in self.wfs.carry_more.clone() {
                self.shrug.unk_edges.push((Node::Hole(target), src));
            }
        }
        fresh
    }

    /// The world hole a wall writes: `hole($adhoc, budget_exhausted)`, or
    /// `disk_exhausted`, or `space_exhausted`.
    fn wall_hole(&mut self, reason: &str) -> Result<(), Halt> {
        let why = Term::atom(match reason {
            "budget_exhausted" if self.disk_hit => self.v.disk_reason,
            "budget_exhausted" if self.memory_hit => self.v.memory_reason,
            "budget_exhausted" => self.v.budget_reason,
            _ => self.v.space_reason,
        });
        self.hole_met(self.hole_id, why.as_atom().unwrap());
        if self.eval_hole(&[self.hole_id, why]) {
            self.charge_row(None, false)?;
        }
        Ok(())
    }

    /// A RULE WHOSE AGGREGATE safety.rofl REFUSED IS A PROGRAM REJECTED, not a
    /// rule skipped: a skipped count reads as an empty one.
    fn refuse_aggregates(&self) -> Result<(), Halt> {
        if let Some((rid, why)) = self.answer.agg_refused.first() {
            let rel = if self.h.name(*why) == "reads_live_kernel" {
                self.rule_of(*rid).and_then(|r| {
                    r.clause.body.iter().filter(|b| matches!(b, BodyElem::Agg(_))).flat_map(|b| b.lits_deep()).find_map(|l| {
                        let n = self.h.name(l.rel);
                        matches!(n, "derived_by" | "hole" | "agg_cell" | "agg_member" | "agg_member_prem" | "agg_sealed").then(|| n.to_string())
                    })
                })
            } else {
                None
            };
            return Err(Halt::reject(format!("rule {}: {}",
                    self.h.name(*rid),
                    agg_refusal_text(self.h.name(*why), rel.as_deref())
                )));
        }
        for r in &self.rules {
            if (r.has_agg || r.has_thr) && self.answer.demand_rels.contains(&r.clause.head.rel) {
                return Err(Halt::reject(format!("rule {}: {}", self.h.name(r.id), agg_refusal_text("demand_head", None))));
            }
        }
        Ok(())
    }

    // ----------------------------------------------------------- the tick

    /// `Rofl.ensure` (src/api.ts:619): evaluate only when the store is dirty,
    /// and hand back the standing answer when it is not.
    ///
    /// It is what makes `evaluate(); tickAdvance()` and `tickAdvance()` alone
    /// the same run — the ticked corpus cases are generated by the second and
    /// the binary does the first, and without this check the second tick would
    /// re-derive a layer it already has and re-date every witness.
    pub fn ensure(&mut self) -> Result<bool, Halt> {
        if !self.store.dirty {
            return Ok(self.store.partial_eval);
        }
        Ok(self.run()?.partial)
    }

    /// The rules of the aliases read from their sources, kept aside and not fired here.
    pub fn alias_rules(&self) -> &[Rc<ERule>] {
        &self.alias_rules
    }

    /// The relations answered on demand: a fact for each call, so a row is what some rule asked of it.
    pub fn demand_relations(&self) -> HashSet<Sym> {
        self.answer.demand_rels.iter().copied().collect()
    }

    /// The staged facts, each with the rule and the premises of the firing that staged it, one a line.
    /// What is staged for the next tick, with the other derivations of each: the evaluation's, not the store's, so
    /// a kept image carries it beside the store (`crate::image`).
    pub fn safety(&self) -> &RuleAnswer {
        &self.answer
    }

    pub fn staged_kept(&self) -> Vec<StagedAlts> {
        self.staged_sorted()
            .into_iter()
            .map(|(_, f)| {
                let k: FKey = (f.rel, f.persp, f.args.clone().into());
                let alts = self.staged_alts.get(&k).cloned().unwrap_or_default();
                (f, alts)
            })
            .collect()
    }

    pub fn stage_kept(&mut self, kept: Vec<StagedAlts>) {
        for (f, alts) in kept {
            let k: FKey = (f.rel, f.persp, f.args.clone().into());
            if !alts.is_empty() {
                self.staged_alts.insert(k.clone(), alts);
            }
            self.staged.insert(k, f);
        }
    }

    pub fn staged_text(&self) -> String {
        let mut out = String::new();
        for (k, f) in self.staged_sorted() {
            let prems = self.store.sorted_firing_prems(&self.h, f.rule, &f.prems);
            out.push_str(&format!("{k} <- {} [{}]\n", self.h.name(f.rule), prems.join("; ")));
        }
        out
    }

    /// The staged next-tick facts in canonical KEY order, each with its key
    /// spelled exactly once.
    ///
    /// `EvalOutcome.staged` is `[...this.staged.keys()].sort()`
    /// (src/engine.ts:638), so what reaches `tickAdvance` is key order and not
    /// arrival order — the comment at src/api.ts:1052 calls it arrival order
    /// and is describing the variable rather than the value. The distinction
    /// is observable: `tickLog` joins these keys in this order and
    /// `canonicalState` prints `tickLog`.
    fn staged_sorted(&self) -> Vec<(String, StagedFact)> {
        let mut v: Vec<(String, StagedFact)> = self
            .staged
            .values()
            .map(|f| {
                let k = fact_key(&self.h, f.rel, f.persp, &f.args);
                (k, f.clone())
            })
            .collect();
        v.sort_by(|a, b| cmp_js(&a.0, &b.0));
        v
    }

    /// THE STOCK EVALUATOR SEALS AN AGGREGATE ONLY WHERE ITS TABLE SAYS WHEN.
    /// A head the table does not rank runs in the final pass with every other
    /// unranked rule, so the cell would be sealed over whatever that pass had
    /// derived so far and never again. So an aggregate's head must be ranked,
    /// and every derived relation it reads ranked strictly below it; without
    /// rules/strata.rofl (or a table of the program's own) that is a refusal,
    /// never a count of a relation still being derived.
    fn check_agg_strata(&self, strat: &HashMap<Sym, i64>, strat_rules: &[Rc<ERule>]) -> Result<(), Halt> {
        for r in strat_rules.iter().filter(|r| r.has_agg) {
            let head = r.clause.head.rel;
            let at = if r.clause.head.temporal == Temporal::Next { None } else { strat.get(&head).copied() };
            for b in r.clause.body.iter().filter(|b| matches!(b, BodyElem::Agg(_))) {
                for l in b.lits_deep() {
                    if !self.derived_rels.contains(&l.rel) {
                        continue;
                    }
                    let ok = match (at, strat.get(&l.rel)) {
                        (Some(h), Some(i)) => *i < h,
                        (None, Some(_)) => r.clause.head.temporal == Temporal::Next,
                        _ => false,
                    };
                    if !ok {
                        let rank = |x: Option<i64>| x.map_or("no stratum row".to_string(), |n| format!("stratum {n}"));
                        return Err(Halt::reject(format!("rule {}: the stock evaluator cannot seal its aggregate: it reads {} ({}) for {} ({}); \
                                 an aggregate's relation must be ranked strictly below its head (load rules/strata.rofl, or run the default evaluator)",
                                self.h.name(r.id),
                                self.h.name(l.rel),
                                rank(strat.get(&l.rel).copied()),
                                self.h.name(head),
                                rank(at)
                            )));
                    }
                }
            }
        }
        Ok(())
    }

    /// THE FINAL PASS HAS NO ORDER. Every rule the table does not rank fires
    /// there, once, in canonical order, so a negation of a relation another of
    /// them derives (or a plain rule derives from what they do) reads whatever
    /// the pass had reached. An unranked aggregate is already refused by
    /// `check_agg_strata`. Relations complete before the pass stay negatable.
    fn check_unranked_negation(&self, strat: &HashMap<Sym, i64>, strat_rules: &[Rc<ERule>], mono: &[Rc<ERule>]) -> Result<(), Halt> {
        let last: Vec<&Rc<ERule>> = strat_rules
            .iter()
            .filter(|r| r.clause.head.temporal == Temporal::Next || !strat.contains_key(&r.clause.head.rel))
            .collect();
        let derived: HashSet<Sym> = last.iter().filter(|r| r.clause.head.temporal != Temporal::Next).map(|r| r.clause.head.rel).collect();
        let derived = readers_cone(derived, mono.iter().filter(|r| r.clause.head.temporal != Temporal::Next), reads_any);
        fn negated(b: &BodyElem, out: &mut Vec<Sym>) {
            match b {
                BodyElem::Neg(l) => out.push(l.rel),
                BodyElem::Agg(a) => a.body.iter().for_each(|x| negated(x, out)),
                _ => {}
            }
        }
        let mut clashes: Vec<String> = Vec::new();
        for r in last.iter().filter(|r| r.has_neg) {
            let mut ns = Vec::new();
            r.clause.body.iter().for_each(|b| negated(b, &mut ns));
            for n in ns.into_iter().filter(|n| derived.contains(n)) {
                clashes.push(format!("{} negates {}", self.h.name(r.clause.head.rel), self.h.name(n)));
            }
        }
        clashes.sort_by(|a, b| cmp_js(a, b));
        match clashes.first() {
            None => Ok(()),
            Some(c) => Err(Halt::reject(format!("{c}, and neither is ranked by stratum/2; rank them (load rules/strata.rofl, or run the default evaluator)"))),
        }
    }

    /// WHAT READS `unknown` SITS ABOVE EVERYTHING ELSE under the stock
    /// evaluator too (`peel_rounds`): the table ranks it among the rest, so
    /// its relations are lifted, in their order, above every other.
    fn rank_unknown_cone(&self, strat: &mut HashMap<Sym, i64>) {
        if self.unknown_cone.is_empty() {
            return;
        }
        let mut top = strat.iter().filter(|(r, _)| !self.unknown_cone.contains(r)).map(|(_, n)| *n).max().unwrap_or(0) + 1;
        // a relation a rule concludes that the table does not rank runs in the
        // final pass; below the cone, it is given the level above the rest
        let unranked: Vec<Sym> = self
            .rules
            .iter()
            .filter(|r| r.clause.head.temporal != Temporal::Next)
            .map(|r| r.clause.head.rel)
            .filter(|r| !self.unknown_cone.contains(r) && !strat.contains_key(r))
            .collect();
        if !unranked.is_empty() {
            for r in unranked {
                strat.insert(r, top);
            }
            top += 1;
        }
        for r in &self.unknown_cone {
            let n = strat.get(r).copied().unwrap_or(0);
            strat.insert(*r, n + top);
        }
        strat.insert(self.v.unknown, top);
        strat.insert(self.v.shrug, top);
    }

    /// A COUNTING TAG'S DERIVATIONS under the stock evaluator: the table
    /// (rules/strata.rofl) ranks the tag above what its rules read, and the
    /// relation `p@count` those rules conclude, which no table names, goes
    /// between: every rank doubled, and `p@count` one below its tag's.
    fn rank_counting(&self, strat: &mut HashMap<Sym, i64>) {
        if self.lat.counts().next().is_none() || brk!("count_unranked" => true; false) {
            return;
        }
        for n in strat.values_mut() {
            *n *= 2;
        }
        for (p, c) in self.lat.counts() {
            if let Some(n) = strat.get(&p).copied() {
                strat.insert(c, n - 1);
            }
        }
    }

    // --------------------------------------------------------- the fixpoint

    /// The rules the last evaluation holed, each with why (`hole($rule(R), Reason)`): where a carry of what is not
    /// known begins.
    pub fn rule_holes(&self) -> Vec<(Sym, Sym)> {
        let mut out: Vec<(Sym, Sym)> = self.store.eval_holes.iter().filter(|&&id| self.store.alive(id)).filter_map(|&id| {
            let a = self.store.args(id);
            let TermK::Func(i) = a.first()?.kind() else { return None };
            (self.h.fname(i) == self.v.s_rule_hole).then(|| Some((self.h.fargs(i).first()?.as_atom()?, a.get(1)?.as_atom()?))).flatten()
        }).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The steps the last evaluation spent carrying what a hole left unknown to what reads it.
    pub fn carried_steps(&self) -> i64 {
        self.wfs.carry_steps
    }

    /// What a volume of the world would take now, a firing's solutions not yet concluded among it: never less than
    /// the volume (tests/disk.rs).
    pub fn disk_bytes(&self) -> i64 {
        let notes = self.prov.pending.kept_bytes() + self.pending_assert.kept_bytes() + self.store.journal.kept_bytes();
        (self.store.kept_bytes() + self.h.kept_bytes() + notes as u64) as i64 + self.disk_held
    }

    /// Whether the last evaluation stopped at the disk wall: its hole is in the store.
    pub fn disk_cut(&self) -> bool {
        self.cut_by(self.v.disk_reason)
    }

    /// The world stopped at the row wall a caller set (`space`).
    pub fn space_cut(&self) -> bool {
        self.cut_by(self.v.space_reason)
    }

    /// A world the mesh engine stopped at the memory wall: its hole, as a wall here writes it.
    pub fn memory_walled(&mut self) {
        self.memory_hit = true;
        let _ = self.wall_hole("budget_exhausted");
    }

    /// Whether the memory wall stopped this world, here or in the mesh engine.
    pub fn memory_hit(&self) -> bool {
        self.memory_hit || self.memory_cut()
    }

    /// The world stopped at the memory wall (`MEMORY_FULL`).
    pub fn memory_cut(&self) -> bool {
        self.cut_by(self.v.memory_reason)
    }

    fn cut_by(&self, reason: Sym) -> bool {
        self.store.eval_holes.iter().any(|&id| self.store.alive(id) && self.store.args(id).get(1).and_then(|t| t.as_atom()) == Some(reason))
    }

    /// The memory wall, met at every step and at every premise matched: a firing can take gigabytes between two
    /// steps, which the kernel would take back by killing the process before the next one.
    pub(crate) fn memory_met(&mut self) -> Result<(), Halt> {
        use std::sync::atomic::Ordering::Relaxed;
        if !MEMORY_FULL.load(Relaxed) {
            return Ok(());
        }
        // (the data goes to disk first, where the binary gives large blocks there; the watcher looks again before
        // the wall is met again, so that what left the heap is counted gone)
        if let Some(to_disk) = LARGE_TO_DISK.get() {
            if !DATA_ON_DISK.swap(true, Relaxed) {
                LARGE_MOVED.store(to_disk(), Relaxed);
                SEAL_PAGES.store(true, Relaxed);
                MEMORY_FULL.store(false, Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(3 * watch_every_ms()));
                return Ok(());
            }
            // (a seal asked is made where the round files its news: until then the wall gives an eighth more)
            let may = MEMORY_LIMIT.load(Relaxed).max(0);
            if SEAL_PAGES.load(Relaxed) && MEMORY_USED.load(Relaxed) < may + may / 8 {
                return Ok(());
            }
            if !SEAL_PAGES.load(Relaxed) && PAGES_SEALABLE.load(Relaxed) >= may as usize / 16 {
                SEAL_PAGES.store(true, Relaxed);
                MEMORY_FULL.store(false, Relaxed);
                return Ok(());
            }
            SEAL_PAGES.store(false, Relaxed);
            // (where the caller spills, as the mesh engine does as it loads its world, the wall stops nothing while
            // the disk takes the columns: the world goes on, slower)
            if WALL_SPILLS.load(Relaxed) && !SPILL_DISK_FULL.load(Relaxed) {
                MEMORY_FULL.store(false, Relaxed);
                return Ok(());
            }
        }
        self.memory_hit = true;
        MEMORY_STOPPED.store(true, Relaxed);
        self.wall.spent.set(Some(("bytes", MEMORY_USED.load(Relaxed), MEMORY_LIMIT.load(Relaxed))));
        Err(Halt::Budget("budget_exhausted", None))
    }

    fn charge_row(&mut self, rule: Option<Sym>, enforce: bool) -> Result<(), Halt> {
        self.rows += 1;
        if self.rows > self.peak_rows {
            self.peak_rows = self.rows;
        }
        if enforce {
            self.memory_met()?;
        }
        if enforce && self.rows > self.space {
            self.wall.spent.set(Some(("rows", self.rows, self.space)));
            self.arith_hole(rule.unwrap(), self.v.space_reason);
            return Err(Halt::Budget("space_exhausted", rule));
        }
        Ok(())
    }

    // -------------------------------------------------------- body solving

    // ------------------------------------------------------------ aggregates

    // ------------------------------------------------------------ thresholds
    //
    // docs/aggregates.md, "The threshold, as built". `at_least(N, X : body)`
    // holds for a group once N distinct projection tuples satisfy the body.
    // That is monotone, so it is asked while its input still grows, inside its
    // own recursion too: a cell is made the first time the group reaches N and
    // is not asked again. Its members are provisional until what it reads is
    // closed; then the Quorum is the first N in the canonical order.

    fn cells_by_key(&self, ids: Vec<CellId>) -> Vec<CellId> {
        let mut keyed: Vec<(String, CellId)> = ids
            .into_iter()
            .map(|c| {
                let mut k = String::new();
                self.store.write_cell_key(&self.h, c, &mut k);
                (k, c)
            })
            .collect();
        keyed.sort_by(|x, y| cmp_js(&x.0, &y.0));
        keyed.into_iter().map(|(_, c)| c).collect()
    }

    // -------------------------------------------------------------- lattices
    //
    // docs/aggregates.md, "The order lattice, as built". The cell is the fact: a
    // relation declared `lattice p(K..., op V)` holds one fact per key, and a
    // contribution is merged into it with the operation's ⊕ (`AggOp::insert`,
    // the same algebra a body aggregate folds with).

    // --------------------------------------------------------- join lattices
    //
    // docs/aggregates.md, "The join lattice, as built". A contribution is a
    // fact of `L@join` with the firing that made it; the cell's fact is the
    // join of the contributions, concluded by the engine's rule `L@join`:
    // while the lattice evaluates, from the value it replaced and the
    // contribution that widened it (a step of the history), and at its close
    // from a Cover, the canonical irredundant set of contributions whose join
    // it is (`join_covers`).

    /// THE BACK EDGES OF A WIDENING: the rules concluding into a relation
    /// declared `widen N` that read a relation of its own recursion (one
    /// from which the widened relation is reached again within a tick). Only
    /// their improvements count toward N: every other contribution comes
    /// from below the recursion, finitely many, so a cell fed only by them
    /// keeps its exact value, and one on a cycle is still widened after N
    /// improvements along it (safety.rofl: every cycle an interval function
    /// lies on passes a widened relation).
    fn widen_back_edges(&self) -> HashSet<Sym> {
        let deps = self.rel_deps();
        let reaches = |from: Sym, to: Sym| reaches_in(&deps, from, to);
        let mut out = HashSet::new();
        for r in &self.rules {
            let h = r.clause.head.rel;
            if r.clause.head.temporal == Temporal::Next || self.lat.algebra(h).widen.is_none() {
                continue;
            }
            if r.clause.body.iter().any(|b| b.lits_deep().iter().any(|l| reaches(l.rel, h))) {
                out.insert(r.id);
            }
        }
        out
    }

    /// What each relation's rules read within a tick (a `@next` head reads nothing now).
    fn rel_deps(&self) -> HashMap<Sym, HashSet<Sym>> {
        let mut deps: HashMap<Sym, HashSet<Sym>> = HashMap::new();
        for r in &self.rules {
            if r.clause.head.temporal == Temporal::Next {
                continue;
            }
            let e = deps.entry(r.clause.head.rel).or_default();
            for b in &r.clause.body {
                e.extend(b.lits_deep().iter().map(|l| l.rel));
            }
        }
        deps
    }

    /// THE THRESHOLDS OF A WIDENING: every integer written in a rule of the
    /// widened relation's recursion (its own rules and those of the relations
    /// it reaches and is reached from), ascending. Finitely many, so widening
    /// to the next one still terminates; they are where a loop's bounds are
    /// written, so an enclosure stops at `iv(0, 10)` rather than `iv(0, inf)`.
    fn widen_thresholds(&self) -> HashMap<Sym, Vec<i64>> {
        let deps = self.rel_deps();
        let mut out = HashMap::new();
        for h in self.lat.algebras.iter().filter(|(_, a)| a.widen.is_some()).map(|(r, _)| *r) {
            let mut ints = BTreeSet::new();
            for r in &self.rules {
                let g = r.clause.head.rel;
                if r.clause.head.temporal == Temporal::Next || !(g == h || (reaches_in(&deps, g, h) && reaches_in(&deps, h, g))) {
                    continue;
                }
                for b in &r.clause.body {
                    b.ints(&self.h, &mut ints);
                }
            }
            out.insert(h, ints.into_iter().collect());
        }
        out
    }

    fn note_unknown(&mut self, u: Unknown, via: Option<(Unknown, Sym)>) -> bool {
        if self.lat.carry.unknown.contains_key(&u) {
            return false;
        }
        if self.unk.reads_unknown && u.rel() != self.v.unknown && brk!("shrug_meta_off" => false; true) {
            let m = self.meta_of(&u);
            self.shrug.meta_queue.push((m, u.clone()));
        }
        self.wfs.carry_rows += 1;
        let list = self.lat.carry.lat_unknown_rel.entry(u.rel()).or_default();
        let seq = list.len() as u32;
        list.push(u.clone());
        let wild = self.unk.unknown_value;
        match &u {
            Unknown::Tuple(rel, _, args) => {
                for (i, a) in args.iter().enumerate() {
                    let k = if self.unk.holds_unknown(&self.h, &self.v, *a) { wild } else { *a };
                    self.lat.carry.unknown_at.entry((*rel, i, k)).or_default().push(seq);
                }
            }
            Unknown::Cell((rel, _, key)) => {
                for (i, k) in key.iter().enumerate() {
                    self.lat.carry.unknown_at.entry((*rel, i, *k)).or_default().push(seq);
                }
                self.lat.carry.unknown_at.entry((*rel, key.len(), wild)).or_default().push(seq);
            }
            Unknown::Rel(rel) => self.lat.carry.unknown_any.entry(*rel).or_default().push(seq),
        }
        if let Unknown::Cell((rel, _, key)) = &u {
            for (i, k) in key.iter().enumerate() {
                self.lat.carry.lat_unknown_at.entry((*rel, i, *k)).or_default().push(u.clone());
            }
        }
        self.lat.carry.unknown.insert(u, via);
        true
    }

    /// The rule with id `id`.
    fn rule_of(&self, id: Sym) -> Option<Rc<ERule>> {
        self.rule_at.get(&id).map(|i| self.rules[*i].clone())
    }

    /// The level a relation is complete after: the round (or stratum) its
    /// rules run in, `i64::MAX` for a relation a rule concludes that no
    /// round orders, 0 for one no rule concludes.
    /// The books each relation is ranked by, read again from the program (`books.rs`).
    fn refresh_books(&mut self) {
        let whole = |rel: Sym| self.lat.is_cell(rel) || self.lat.algebra(rel).sub.is_some() || self.lat.subs().any(|(_, x)| x.reads.contains(&rel));
        let books = Books::of(&self.rules, &mut self.h, &self.v, &whole);
        self.books = books;
    }

    /// A literal's argument `a` against an unknown's `t`: where `t` holds the
    /// unknown value, whatever `a` has there stands for it; a structure
    /// around it must be `a`'s too (`unknown(win(_))` is not `unknown(lose(c))`).
    fn unify_unknown(&mut self, a: Term, t: Term, mut s: Subst) -> Option<Subst> {
        let (mut todo, mut next) = (Vec::new(), Some((a, t)));
        while let Some((a, t)) = next {
            s = self.unify_unknown_at(a, t, s, &mut todo)?;
            next = todo.pop();
        }
        Some(s)
    }

    /// `unify_unknown` of one pair; the pairs inside it are put in `todo`, the first last.
    fn unify_unknown_at(&mut self, a: Term, t: Term, s: Subst, todo: &mut Vec<(Term, Term)>) -> Option<Subst> {
        if t == self.unk.unknown_value {
            return self.unk.bind_unknown(&mut self.h, &[a], s);
        }
        if self.is_labeled(t) {
            let ra = resolve(&mut self.h, a, &s);
            if let Some((_, ex, _)) = self.unk_parts(t) {
                if ex.contains(&ra) && self.h.is_ground(ra) && !self.unk.holds_unknown(&self.h, &self.v, ra) {
                    return None;
                }
            }
            // a value that depends on a label is one of the values it has, and no other
            if self.h.is_ground(ra) && !self.unk.holds_unknown(&self.h, &self.v, ra) && self.by_values(t).is_some_and(|vs| !vs.contains(&ra)) {
                return None;
            }
            return match ra.kind() {
                TermK::Var(_) => unify(&self.h, ra, t, &s),
                _ => {
                    // a value, or another unknown, against this one: it is that value, or it is that unknown, in the
                    // completions the tuple that reads it exists in, and in no other (unless it is this very one)
                    let same = ra == t || self.same_label(ra, t);
                    let s = if same { s } else { self.unsure(s) };
                    self.unk.bind_unknown(&mut self.h, &[ra], s)
                }
            };
        }
        if !self.unk.holds_unknown(&self.h, &self.v, t) {
            return unify(&self.h, a, t, &s);
        }
        let ra = resolve(&mut self.h, a, &s);
        match (ra.kind(), t.kind()) {
            (TermK::Var(_), _) => unify(&self.h, ra, t, &s),
            (TermK::Func(i), TermK::Func(j)) if self.h.fname(i) == self.h.fname(j) && self.h.fargs(i).len() == self.h.fargs(j).len() => {
                todo.extend(self.h.fargs(i).iter().copied().zip(self.h.fargs(j).iter().copied()).rev());
                Some(s)
            }
            _ => None,
        }
    }

    fn is_labeled(&self, t: Term) -> bool {
        matches!(t.kind(), TermK::Func(i) if self.h.fname(i) == self.v.s_unk || self.h.fname(i) == self.v.s_by)
    }

    /// A LABELED UNKNOWN (docs/aggregates.md, "Labeled unknowns"): its label,
    /// the values it is known not to be, and whether the tuple that holds it
    /// exists in every completion.
    fn unk_parts(&self, t: Term) -> Option<(Term, Vec<Term>, bool)> {
        match t.kind() {
            TermK::Func(i) if self.h.fname(i) == self.v.s_unk => {
                let a = self.h.fargs(i);
                Some((a[0], self.h.unlist(a[1]), a[2].as_int() == Some(1)))
            }
            _ => None,
        }
    }

    /// A value that depends on a label: its label, its value elsewhere, the
    /// value at each constant the label could be, and whether the tuple that
    /// holds it exists in every completion.
    fn by_parts(&self, t: Term) -> Option<(Term, Term, Vec<(Term, Term)>, bool)> {
        match t.kind() {
            TermK::Func(i) if self.h.fname(i) == self.v.s_by => {
                let a = self.h.fargs(i);
                let cases = self.h.unlist(a[2]).into_iter().filter_map(|c| match c.kind() {
                    TermK::Func(j) => Some((self.h.fargs(j)[0], self.h.fargs(j)[1])),
                    _ => None,
                });
                Some((a[0], a[1], cases.collect(), a[3].as_int() == Some(1)))
            }
            _ => None,
        }
    }

    /// The values a `$by` can have, the leaves of its table; `None` for what is no table.
    fn by_values(&self, t: Term) -> Option<Vec<Term>> {
        let (_, d, cases, _) = self.by_parts(t)?;
        let mut out: Vec<Term> = Vec::new();
        for v in cases.into_iter().map(|(_, v)| v).chain([d]) {
            for x in self.by_values(v).unwrap_or_else(|| vec![v]) {
                if !out.contains(&x) {
                    out.push(x);
                }
            }
        }
        Some(out)
    }

    /// The label as it is written: the missing fact, then the position.
    fn label_text(&self, l: Term) -> Vec<Piece<Term>> {
        match l.kind() {
            TermK::Func(i) if self.h.fname(i) == self.v.s_lbl => {
                let a = self.h.fargs(i);
                vec![Piece::Node(a[0]), Piece::Text(format!(".{}", a[1].as_int().unwrap_or(0)))]
            }
            _ => vec![Piece::Node(l)],
        }
    }

    /// Whether `a` is the unknown `t` is, in every completion: the same label, and
    /// every value `t` is known not to be `a` is known not to be too.
    fn same_label(&self, a: Term, t: Term) -> bool {
        match (self.unk_parts(a), self.unk_parts(t)) {
            (Some((x, xe, _)), Some((y, ye, _))) => x == y && (ye.iter().all(|e| xe.contains(e))),
            _ => false,
        }
    }

    /// WHAT A LATTICE PROGRAM MAY NOT BE, each refused with its reason.
    /// WHAT A TAG REFUSES (docs/aggregates.md, "Tags, as built"): a second
    /// algebra for its relation, an asserted fact (the cell holds what its
    /// rules conclude), and a counting tag inside its own recursion.
    fn refuse_tags(&mut self) -> Result<(), Halt> {
        let reject = |msg: String| Err(Halt::reject(msg));
        if let Some(m) = self.tags.refused.first() {
            return reject(m.clone());
        }
        let mut names: Vec<Sym> = self.lat.tags().map(|(p, _)| p).collect();
        names.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        for p in &names {
            let alg = self.lat.algebra(*p).tag.unwrap().1;
            for f in self.store.rel_all(&self.h, *p) {
                let r = self.store.rec(f);
                if brk!("tag_asserted" => false; (r.base() && !(self.store.tick > 0 && r.tick_scope())) || r.frozen()) {
                    return reject(format!(
                        "{} is asserted, but {} is tagged ({}): a tag holds what its rules conclude; assert the input into \
                         another relation and conclude it, its weight the head's tag",
                        self.store.key(&self.h, f),
                        self.h.name(*p),
                        alg.name()
                    ));
                }
            }
        }
        for p in &names {
            let Some(c) = self.lat.algebra(*p).count else { continue };
            if brk!("count_demand_admitted" => false; self.answer.demand_rels.contains(&c) || self.answer.demand_rels.contains(p)) {
                return reject(format!(
                    "tag {} (counting): a rule concluding it is not range-restricted, so its derivations would be unfolded at a call site",
                    self.h.name(*p)
                ));
            }
        }
        let deps = self.rel_deps();
        let in_recursion = |p: Sym| {
            self.rules.iter().any(|r| {
                r.clause.head.rel == p
                    && r.clause.head.temporal != Temporal::Next
                    && r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| reaches_in(&deps, l.rel, p))
            })
        };
        let counting = names.iter().copied().find(|p| !self.lat.algebra(*p).tag.unwrap().1.idempotent() && in_recursion(*p));
        if let Some(p) = brk!("counting_recursion_admitted" => None; counting) {
            return reject(format!(
                "tag {} (counting) is inside its own recursion: counting's ⊕ is not idempotent, so a count of derivations \
                 through a recursion need not settle (it is not p-stable); count over a relation closed below it, or tag it tropical, viterbi or trust",
                self.h.name(p)
            ));
        }
        Ok(())
    }

    fn refuse_lattices(&mut self) -> Result<(), Halt> {
        let reject = |msg: String| Err(Halt::reject(msg));
        if let Some(m) = self.decl_refused.first() {
            return reject(m.clone());
        }
        // A RELATION WITH DOMINANCE RULES AND ANOTHER ALGEBRA, or rules that
        // disagree on its shape (docs/aggregates.md, "Subsumption, as built")
        if let Some((p, why)) = self.answer.lattice_refused.iter().find(|(p, _)| self.lat.dominance_rel(*p)) {
            let text = match self.h.name(*why) {
                "two_algebras" => "it has dominance rules and is declared a lattice or a tag too; a relation has one algebra",
                "two_arities" => "its dominance rules compare its facts at two arities",
                "two_keys" => "its dominance rules read two keys: the prefix both facts share must be the same in every rule",
                "two_orders" => "its declarations order it two ways: a relation has one declared order, in one direction for each value",
                "order_and_rules" => "it has a declared order and dominance rules of its own: the declaration is its whole dominance, whose transitivity is by construction; write the rules or declare the order",
                _ => "safety.rofl refused its dominance rules",
            };
            return reject(format!("subsumption {}: {text}", self.h.name(*p)));
        }
        let mut counted: Vec<Sym> = self.lat.tags().map(|(p, _)| p).filter(|p| self.lat.dominance_rel(*p) && self.lat.algebra(*p).sub.is_none()).collect();
        counted.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        if let Some(p) = counted.first() {
            return reject(format!("subsumption {}: it has dominance rules and is a tag too; a relation has one algebra", self.h.name(*p)));
        }
        if let Some((p, why)) = self.answer.lattice_refused.first() {
            let text = match self.h.name(*why) {
                "not_idempotent" => "a lattice's ⊕ must be idempotent (min, max, or, and; union, hull, bitor): count, sum, median, quantile and rank are body aggregates, stratified",
                "two_algebras" => "it is declared with two operations; a relation has one algebra",
                "two_arities" => "it is declared with two arities",
                "widen_not_hull" => "a widening is declared for an interval hull only: a union's top is no set, a bitor has finite height, and an order lattice that never settles is an improving cycle",
                "two_widenings" => "it is declared with two widenings",
                _ => "safety.rofl refused the declaration",
            };
            return reject(format!("lattice {}: {text}", self.h.name(*p)));
        }
        if !self.lat.has_cells() {
            return Ok(());
        }
        let mut names: Vec<Sym> = self.lat.cell_rels().collect();
        names.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        for p in &names {
            for f in self.store.rel_all(&self.h, *p) {
                let r = self.store.rec(f);
                if brk!("lattice_asserted" => false; (r.base() && !(self.store.tick > 0 && r.tick_scope())) || r.frozen()) {
                    return reject(if self.lat.algebra(*p).sub.is_some() {
                        format!(
                            "{} is asserted, but {} is subsumptive: its cells hold the values its rules conclude that none dominates; \
                             assert the input into another relation and conclude it",
                            self.store.key(&self.h, f),
                            self.h.name(*p)
                        )
                    } else {
                        format!(
                            "{} is asserted, but {} is a lattice ({}): a lattice cell holds what its rules conclude; \
                             assert the input into another relation and conclude it",
                            self.store.key(&self.h, f),
                            self.h.name(*p),
                            self.lat.algebra(*p).cell.unwrap().1.name()
                        )
                    });
                }
            }
            if self.answer.demand_rels.contains(p) {
                return reject(format!(
                    "{} {}: a rule concluding it is not range-restricted, so its cells would be unfolded at a call site",
                    self.lat.algebra(*p).word(),
                    self.h.name(*p)
                ));
            }
        }
        // A RELATION ANSWERED ON DEMAND is unfolded at its call sites while
        // the lattice it reads may still be improving, and what it answered
        // is kept.
        if let Some(r) = self.rules.iter().find(|r| {
            self.answer.demand_rels.contains(&r.clause.head.rel)
                && r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| self.lat.is_cell(l.rel))
        }) {
            let lat = r.clause.body.iter().flat_map(|b| b.lits_deep()).find(|l| self.lat.is_cell(l.rel)).unwrap().rel;
            return reject(format!(
                "rule {} reads the {} {} and concludes {}, which is answered on demand (a rule concluding it is not \
                 range-restricted): it would be unfolded while the {} is still improving",
                self.h.name(r.id),
                self.lat.algebra(lat).word(),
                self.h.name(lat),
                self.h.name(r.clause.head.rel),
                self.lat.algebra(lat).word()
            ));
        }
        if self.answer.reads_provenance {
            return reject(format!(
                "a rule reads {} beside the {} {}: a cell that improves withdraws its old firings, so provenance read during the evaluation would change under the reader",
                self.h.name(self.v.derived_by),
                self.lat.algebra(names[0]).word(),
                self.h.name(names[0])
            ));
        }
        Ok(())
    }

    /// THE STOCK EVALUATOR CLOSES A LATTICE WHERE ITS TABLE SAYS: a lattice
    /// relation must be ranked, and a rule reading it from outside its
    /// recursion ranked strictly above it.
    fn check_lattice_strata(&self, strat: &HashMap<Sym, i64>, strat_rules: &[Rc<ERule>]) -> Result<(), Halt> {
        let mut names: Vec<Sym> = self.lat.cell_rels().filter(|p| self.derived_rels.contains(p)).collect();
        names.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        for p in names {
            if !strat.contains_key(&p) {
                return Err(Halt::reject(format!("the stock evaluator cannot close the {} {}: it has no stratum row \
                         (load rules/strata.rofl, or run the default evaluator)",
                        self.lat.algebra(p).word(),
                        self.h.name(p)
                    )));
            }
        }
        for r in strat_rules.iter().filter(|r| !r.lattice_outer.is_empty()) {
            let at = if r.clause.head.temporal == Temporal::Next { Some(i64::MAX) } else { strat.get(&r.clause.head.rel).copied() };
            for p in &r.lattice_outer {
                let ok = match (at, strat.get(p)) {
                    (Some(h), Some(i)) => *i < h,
                    _ => !self.derived_rels.contains(p),
                };
                if !ok {
                    return Err(Halt::reject(format!("rule {}: the stock evaluator cannot order its read of the {} {}: \
                             a rule reading it from outside its recursion must be ranked strictly above it \
                             (load rules/strata.rofl, or run the default evaluator)",
                            self.h.name(r.id),
                            self.lat.algebra(*p).word(),
                            self.h.name(*p)
                        )));
                }
            }
        }
        Ok(())
    }

    /// `hole($cell(...), Reason)`, written the way `arith_hole` writes one.
    fn cell_hole(&mut self, marker: Term, reason: Sym) {
        if self.hole_met(marker, reason) {
            self.charge_hole_row();
        }
        let args = [marker, Term::atom(reason)];
        if self.eval_hole(&args) {
            let id = self.store.get(self.v.hole, self.v.kernel_persp, &args).unwrap();
            self.cur_front.note(self.v.hole, id);
        }
    }

    /// A hole row of this evaluation; true if it was new.
    fn eval_hole(&mut self, args: &[Term]) -> bool {
        if self.demand.asking && !self.firing {
            return false;
        }
        let (id, new) = self.store.put(&self.h, self.v.hole, self.v.kernel_persp, args, F_BASE | F_FROZEN);
        if !new {
            return false;
        }
        self.store.eval_holes.push(id);
        true
    }

    /// The tables dropped, and the rows they held given back.
    fn drop_done(&mut self) {
        let held = std::mem::take(&mut self.demand.done_rows);
        self.give_rows(held);
        self.demand.done.clear();
    }

    /// Rows given back by what held them, a table's or an ended call's.
    fn give_rows(&mut self, n: i64) {
        self.rows -= n;
    }

    /// The rule as written (an alias is explained from its source), renamed apart, with its head unified with `lit`.
    /// The rules that conclude `rel`, an alias's readers among them (whynot's walk, `crate::wn`).
    pub fn rules_of(&self, rel: Sym) -> Vec<Rc<ERule>> {
        self.rules.iter().chain(&self.alias_rules).filter(|r| r.clause.head.rel == rel).cloned().collect()
    }

    /// A rule as written, where it reads an alias.
    pub fn written(&self, id: Sym) -> Option<Clause> {
        self.alias_orig.get(&id).cloned()
    }

    /// The rules that answer a call of `rel`, where it is answered on demand and its answers are not all stored.
    pub fn on_demand(&self, rel: Sym) -> Option<Vec<Rc<ERule>>> {
        self.demand.rules(rel).filter(|_| !self.demand.of(rel).closed).map(<[_]>::to_vec)
    }

    /// Whether a literal of `rel` is not read off stored facts alone: an alias, a closure, a call answered on demand.
    pub fn read_beyond_store(&mut self, l: &Lit) -> bool {
        self.alias_lit(l).is_some() || self.vc.vclosure_for(l.rel).is_some() || self.on_demand(l.rel).is_some()
    }

    // ------------------------------------------------------------ builtins

    fn arith_hole(&mut self, rule_id: Sym, reason: Sym) {
        // A QUESTION LEAVES THE WORLD AS IT FOUND IT: a wall or a fault it meets is its own, named by its hole
        if self.demand.asking && !self.firing {
            return;
        }
        let marker = self.rule_marker(rule_id);
        self.cell_hole(marker, reason);
    }

    // ----------------------------------------------- the alternating fixpoint
}

fn rename_term(h: &mut Heap, t: Term, n: u64) -> Term {
    fold(h, t, |h, t| match t.kind() {
        TermK::Var(v) => {
            let name = format!("{}#{}", h.name(v), n);
            Part::Is(h.var(&name))
        }
        _ => parts(h, t),
    }, remade)
}

pub(crate) fn rename_lit(h: &mut Heap, l: &mut Lit, n: u64) {
    l.persp = rename_term(h, l.persp, n);
    l.args = l.args.iter().map(|a| rename_term(h, *a, n)).collect();
}

pub(crate) fn rename_body(h: &mut Heap, body: &mut [BodyElem], n: u64) {
    for b in body.iter_mut() {
        match b {
            BodyElem::Pos(l) | BodyElem::Neg(l) => rename_lit(h, l, n),
            BodyElem::Bi { l, r, .. } => {
                *l = rename_term(h, *l, n);
                *r = rename_term(h, *r, n);
            }
            BodyElem::Agg(a) => {
                a.result = rename_term(h, a.result, n);
                a.vals = a.vals.iter().map(|t| rename_term(h, *t, n)).collect();
                a.keys = a.keys.iter().map(|t| rename_term(h, *t, n)).collect();
                a.shared = a
                    .shared
                    .iter()
                    .map(|v| match rename_term(h, Term::var(*v), n).kind() {
                        TermK::Var(x) => x,
                        _ => *v,
                    })
                    .collect();
                rename_body(h, &mut a.body, n);
            }
        }
    }
}

fn reads_any(r: &ERule, set: &HashSet<Sym>) -> bool {
    r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| set.contains(&l.rel))
}

/// `seed` and the head of every rule of `rules` that `fires` on the set, through each other, to a fixpoint.
fn readers_cone<'a>(mut set: HashSet<Sym>, rules: impl Iterator<Item = &'a Rc<ERule>> + Clone, fires: impl Fn(&ERule, &HashSet<Sym>) -> bool) -> HashSet<Sym> {
    loop {
        let n = set.len();
        for r in rules.clone() {
            if fires(r, &set) {
                set.insert(r.clause.head.rel);
            }
        }
        if set.len() == n {
            return set;
        }
    }
}

/// What `from` reaches by `next`, itself only where `next` leads back to it.
fn reachable<N: IntoIterator<Item = Sym>>(from: impl IntoIterator<Item = Sym>, mut next: impl FnMut(Sym) -> N) -> HashSet<Sym> {
    let (mut seen, mut todo): (HashSet<Sym>, Vec<Sym>) = (HashSet::new(), from.into_iter().collect());
    while let Some(r) = todo.pop() {
        if seen.insert(r) {
            todo.extend(next(r));
        }
    }
    seen
}

/// A RULE WHOSE FAULTS A LATTICE DECIDES runs each builtin that can fail
/// (`is` and the comparisons) after every premise it does not feed: a
/// builtin's failure then counts only for a derivation every other premise
/// admits, whatever order the body was written in (docs/aggregates.md,
/// "Holes"). A premise that reads what the builtin binds, and an aggregate,
/// still come after it.
pub fn sink_builtins(h: &Heap, v: &Vocab, plan: Vec<BodyElem>) -> Vec<BodyElem> {
    let vars_of = |b: &BodyElem| -> Vec<Sym> {
        let mut vs = Vec::new();
        match b {
            BodyElem::Agg(a) => {
                h.vars_of(a.result, &mut vs);
                vs.extend(a.shared.iter().copied());
            }
            _ => b.vars(h, &mut vs),
        }
        vs
    };
    let mut seen: Vec<Sym> = Vec::new();
    let mut held: Vec<(BodyElem, Vec<Sym>, Vec<Sym>)> = Vec::new();
    let mut out: Vec<BodyElem> = Vec::new();
    for b in plan {
        let vs = vars_of(&b);
        if let BodyElem::Bi { op, .. } = &b {
            if *op != v.op_eq && *op != v.op_ne {
                let outs: Vec<Sym> = vs.iter().copied().filter(|x| !seen.contains(x)).collect();
                seen.extend(outs.iter().copied());
                held.push((b, outs, vs));
                continue;
            }
        }
        let mut need: Vec<bool> = vec![matches!(b, BodyElem::Agg(_)); held.len()];
        let mut want: Vec<Sym> = vs.clone();
        loop {
            let mut grew = false;
            for (i, (_, outs, hv)) in held.iter().enumerate() {
                if !need[i] && outs.iter().any(|x| want.contains(x)) {
                    need[i] = true;
                    want.extend(hv.iter().copied());
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        let mut keep = Vec::new();
        for (i, x) in held.into_iter().enumerate() {
            if need[i] {
                out.push(x.0);
            } else {
                keep.push(x);
            }
        }
        held = keep;
        for x in vs {
            if !seen.contains(&x) {
                seen.push(x);
            }
        }
        out.push(b);
    }
    out.extend(held.into_iter().map(|x| x.0));
    out
}

/// `storeHasAggregates` (src/aggeval.ts): whether the reference asks this
/// store's program of its aggregate evaluator — a lattice, tag or dominance
/// declaration, an aggregate premise, an `in`, a `subset` or an interval
/// function in a body, a head that writes an open set, or a cell already in
/// the store. Read off the reflected rows, as the reference reads them.
pub fn store_has_aggregates(h: &Heap, v: &Vocab, store: &mut Store) -> bool {
    if [v.lattice_decl, v.tag_decl, v.dominance, v.premise_agg].iter().any(|r| store.rel_count(*r) > 0) {
        return true;
    }
    let lit_of = |store: &Store, f: FactId| -> Option<Term> {
        let a = store.args(f);
        if a.len() == 3 { Some(a[2]) } else { None }
    };
    for f in store.rel_all(h, v.premise_lit) {
        let Some(t) = lit_of(store, f) else { continue };
        let TermK::Func(i) = t.kind() else { continue };
        if h.fname(i) == v.s_agg {
            return true;
        }
        if h.fname(i) == v.s_builtin {
            let a = h.fargs(i);
            let TermK::Str(op) = a[0].kind() else { continue };
            if op == v.op_in || op == v.op_subset {
                return true;
            }
            let items = h.unlist(a[1]);
            if h.name(op) == "is" && items.len() == 2 {
                if let TermK::Func(j) = items[1].kind() {
                    if crate::cell::IvFn::from_name(h.name(h.fname(j))).is_some() {
                        return true;
                    }
                }
            }
        }
    }
    let reified_ground = |t: Term| -> bool {
        fn go(h: &Heap, v: &Vocab, t: Term) -> bool {
            !any(t, |t, todo| match t.kind() {
                TermK::Func(i) => {
                    todo.extend(h.fargs(i));
                    h.fname(i) == v.s_var
                }
                _ => false,
            })
        }
        go(h, v, t)
    };
    for f in store.rel_all(h, v.conclusion_lit) {
        let Some(t) = lit_of(store, f) else { continue };
        let TermK::Func(i) = t.kind() else { continue };
        if h.fname(i) != v.s_lit || h.fargs(i).len() < 3 {
            continue;
        }
        let args = h.unlist(h.fargs(i)[2]);
        if let Some(TermK::Func(j)) = args.last().map(|t| t.kind()) {
            if h.fname(j) == v.f_set && h.fargs(j).len() > 1 && !reified_ground(*args.last().unwrap()) {
                return true;
            }
        }
    }
    store.cell_count() > 0
}

// ------------------------------------------------------------------ planBody

/// `planBody` (src/engine.ts:273). Positive premises and builtins keep the
/// order they were written in; a negation is held back until every variable it
/// shares with the rest of the rule is bound.
/// `planBody` (src/api.ts). Returns the plan, the index of the first negation
/// that never became ready, whether the head is ground under the plan, and
/// WHAT WAS BOUND when it stalled.
///
/// The fourth element exists for `checkOrderable`, which has to name the
/// variables the stuck negation still wants. Recomputing the binding walk
/// there would be a second copy of the only thing this function knows, and a
/// second copy of a planner is a second planner.
pub fn plan_body(h: &Heap, c: &Clause) -> (Vec<BodyElem>, Option<usize>, bool, Vec<Sym>) {
    let mut must: Vec<Term> = c.head.args.clone();
    must.push(c.head.persp);
    let mut outside = Vec::new();
    for t in &must {
        h.vars_of(*t, &mut outside);
    }
    plan_elems(h, &must, &c.body, &[], &outside)
}

/// Each rule's negations that its positive premises bind, so a firing need not spell them (`store::Lazy`): for each
/// variable of the negation, the first positive premise of the plan that holds it. A variable none holds is left
/// open, named as a firing names it (`canon_vars`: by its place among the open ones); not in a rule answered on
/// demand, whose firings name the same negation now lazily and now by its text.
fn lazy_negs(h: &mut Heap, rules: &[Rc<ERule>], demanded: &HashSet<Sym>) -> crate::store::Lazy {
    let mut out = crate::store::Lazy::default();
    for r in rules {
        let mut lr = crate::store::LazyRule::default();
        let pos_vars: Vec<(usize, Vec<Sym>)> = r.plan.iter().enumerate().filter_map(|(j, b)| match b {
            BodyElem::Pos(l) => {
                let mut vs = Vec::new();
                for t in std::iter::once(&l.persp).chain(&l.args) {
                    h.vars_of(*t, &mut vs);
                }
                Some((j, vs))
            }
            _ => None,
        }).collect();
        // (what a builtin or an aggregate may bind is no open variable: a rule with an aggregate leaves none open)
        let mut bound: Vec<Sym> = pos_vars.iter().flat_map(|(_, vs)| vs.iter().copied()).collect();
        for b in &r.plan {
            if let BodyElem::Bi { l, r, .. } = b {
                h.vars_of(*l, &mut bound);
                h.vars_of(*r, &mut bound);
            }
        }
        let shut = r.has_demand_prem || demanded.contains(&r.clause.head.rel) || r.plan.iter().any(|b| matches!(b, BodyElem::Agg(_)));
        for (i, b) in r.plan.iter().enumerate() {
            let mut vs = Vec::new();
            let said = match b {
                BodyElem::Neg(l) => {
                    for t in std::iter::once(&l.persp).chain(&l.args) {
                        h.vars_of(*t, &mut vs);
                    }
                    let open: Vec<Sym> = vs.iter().copied().filter(|v| !shut && !bound.contains(v)).collect();
                    vs.retain(|v| !open.contains(v));
                    let mut sb: Subst = Vec::new();
                    for (k, v) in open.iter().enumerate() {
                        let c = h.var(&k.to_string());
                        sb.push((*v, c));
                    }
                    let persp = resolve(h, l.persp, &sb);
                    let args: Vec<Term> = l.args.iter().map(|a| resolve(h, *a, &sb)).collect();
                    crate::store::Said::Neg(l.rel, persp, args.into())
                }
                BodyElem::Bi { op, l, r } => {
                    h.vars_of(*l, &mut vs);
                    h.vars_of(*r, &mut vs);
                    crate::store::Said::Bi(*op, *l, *r)
                }
                _ => continue,
            };
            let mut by: Vec<usize> = Vec::new();
            let whole = vs.iter().all(|v| match pos_vars.iter().find(|(_, pv)| pv.contains(v)) {
                Some((j, _)) => {
                    let BodyElem::Pos(p) = &r.plan[*j] else { unreachable!() };
                    let k = match lr.pos.iter().position(|x| x.0 == *j) {
                        Some(k) => k,
                        None => {
                            lr.pos.push((*j, p.persp, p.args.clone().into()));
                            lr.pos.len() - 1
                        }
                    };
                    if !by.contains(&k) {
                        by.push(k);
                    }
                    true
                }
                None => false,
            });
            if whole {
                lr.said.push((i, said, by.into()));
            }
        }
        if !lr.said.is_empty() {
            out.rules.insert(r.id, lr);
        }
    }
    out
}

/// `plan_order`, with the elements rather than their positions.
pub fn plan_elems(
    h: &Heap,
    must_bind: &[Term],
    body: &[BodyElem],
    pre_bound: &[Sym],
    outside: &[Sym],
) -> (Vec<BodyElem>, Option<usize>, bool, Vec<Sym>) {
    let (order, stuck, ground, bound) = plan_order(h, must_bind, body, pre_bound, outside);
    (order.into_iter().map(|i| body[i].clone()).collect(), stuck, ground, bound)
}

/// THE PLANNER, over any body: a rule's, or an aggregate's inner one.
/// `pre_bound` is what stands bound before the body starts (for an inner body,
/// what the premises before the aggregate bound); `outside` are the variables
/// that occur somewhere other than `body`, so a negation's variable seen only
/// there is not existential; `must_bind` are the terms the head needs.
///
/// AN AGGREGATE STAYS WHERE IT IS WRITTEN and binds its result and its shared
/// variables: written order is what decides which of them are correlation,
/// and the load door refuses a clause where that order would be ambiguous.
pub fn plan_order(
    h: &Heap,
    must_bind: &[Term],
    body: &[BodyElem],
    pre_bound: &[Sym],
    outside: &[Sym],
) -> (Vec<usize>, Option<usize>, bool, Vec<Sym>) {
    plan_order_with(h, must_bind, body, pre_bound, outside, Hold::Nothing, &HashMap::new())
}

/// `plan_body` as src/engine.ts `planBody` runs a program WITHOUT
/// aggregates (`Eval::plain`): the same planner, and ONE POSITIVE MOVES — a
/// literal sharing no variable with anything bound before it is a cross
/// product where it stands, and is held until something binds one of its
/// variables. A negation or a builtin is the barrier: everything held goes in
/// ahead of it in written order, so neither moves relative to what binds it.
/// The aggregate evaluator (src/aggeval.ts `planOrder`) holds nothing, and
/// neither does `plan_body`.
pub fn plan_body_plain(h: &Heap, c: &Clause) -> Vec<BodyElem> {
    plan_body_calling(h, c, true, &HashMap::new())
}

/// A rule's plan, held as `plain` asks, where a premise of a relation in `call` (answered on demand, unfolded at the call)
/// waits for the positives after it, or held, that bind its free variables at the positions `call` names open (the book
/// last): unfolded before them, a variable its rules only compare stands free and nothing comes out.
pub fn plan_body_calling(h: &Heap, c: &Clause, plain: bool, call: &HashMap<Sym, Vec<bool>>) -> Vec<BodyElem> {
    let mut must: Vec<Term> = c.head.args.clone();
    must.push(c.head.persp);
    let mut outside = Vec::new();
    for t in &must {
        h.vars_of(*t, &mut outside);
    }
    let hold = if plain { Hold::Cross } else { Hold::Nothing };
    let (order, _, _, _) = plan_order_with(h, &must, &c.body, &[], &outside, hold, call);
    order.into_iter().map(|i| c.body[i].clone()).collect()
}

/// What a plan holds back: nothing; a positive sharing no variable with
/// what is bound, until something binds one or a negation, builtin or
/// aggregate comes (`plan_body_plain`); or such a positive past a negation
/// too, which waits until what it reads is bound (`whynot_plan`).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Hold {
    Nothing,
    Cross,
    Near,
}

pub(crate) fn plan_order_with(
    h: &Heap,
    must_bind: &[Term],
    body: &[BodyElem],
    pre_bound: &[Sym],
    outside: &[Sym],
    hold: Hold,
    call: &HashMap<Sym, Vec<bool>>,
) -> (Vec<usize>, Option<usize>, bool, Vec<Sym>) {
    let mut p = Planner::new(h, body, pre_bound, outside, call);
    for i in 0..body.len() {
        p.place(i, hold);
    }
    p.at = body.len();
    for j in std::mem::take(&mut p.held) {
        p.take_pos(j);
    }
    p.settle();
    let head_ground = must_bind.iter().all(|a| p.ground_in(*a));
    (p.plan, p.pending.first().copied(), head_ground, p.bound)
}

/// The variables a body element reads or binds, for where each is seen.
fn elem_vars(h: &Heap, b: &BodyElem) -> Vec<Sym> {
    let mut vs = Vec::new();
    match b {
        BodyElem::Agg(a) => {
            h.vars_of(a.result, &mut vs);
            vs.extend(a.shared.iter().copied());
        }
        BodyElem::Pos(_) | BodyElem::Neg(_) | BodyElem::Bi { .. } => b.vars(h, &mut vs),
    }
    vs
}

/// A body being ordered: `plan` is what is placed, `pending` the negations waiting for their variables, `held` the
/// positives `Hold` keeps back, `bound` what the placed elements bind.
struct Planner<'a> {
    h: &'a Heap,
    body: &'a [BodyElem],
    seen_in: HashMap<Sym, Vec<i64>>,
    bound: Vec<Sym>,
    plan: Vec<usize>,
    pending: Vec<usize>,
    held: Vec<usize>,
    call: &'a HashMap<Sym, Vec<bool>>,
    waiting: Vec<usize>,
    at: usize,
}

impl<'a> Planner<'a> {
    fn new(h: &'a Heap, body: &'a [BodyElem], pre_bound: &[Sym], outside: &[Sym], call: &'a HashMap<Sym, Vec<bool>>) -> Planner<'a> {
        let mut seen_in: HashMap<Sym, Vec<i64>> = HashMap::new();
        let mut note = |vs: &[Sym], at: i64| {
            for v in vs {
                let e = seen_in.entry(*v).or_default();
                if !e.contains(&at) {
                    e.push(at);
                }
            }
        };
        note(outside, -1);
        for (i, b) in body.iter().enumerate() {
            note(&elem_vars(h, b), i as i64);
        }
        Planner { h, body, seen_in, bound: pre_bound.to_vec(), plan: Vec::new(), pending: Vec::new(), held: Vec::new(), call, waiting: Vec::new(), at: 0 }
    }

    fn ground_in(&self, t: Term) -> bool {
        let mut vs = Vec::new();
        self.h.vars_of(t, &mut vs);
        vs.iter().all(|v| self.bound.contains(v))
    }

    fn bind_all(&mut self, t: Term) {
        let mut vs = Vec::new();
        self.h.vars_of(t, &mut vs);
        for v in vs {
            if !self.bound.contains(&v) {
                self.bound.push(v);
            }
        }
    }

    fn lit_vars(&self, l: &Lit) -> Vec<Sym> {
        let mut vs = Vec::new();
        for a in &l.args {
            self.h.vars_of(*a, &mut vs);
        }
        self.h.vars_of(l.persp, &mut vs);
        vs
    }

    /// A negation is ready when each of its variables is bound or seen nowhere else.
    fn neg_ready(&self, l: &Lit, i: i64) -> bool {
        self.lit_vars(l).iter().all(|v| {
            self.bound.contains(v) || {
                let s = &self.seen_in[v];
                s.len() == 1 && s[0] == i
            }
        })
    }

    /// The pending negations that are ready, in written order.
    fn flush(&mut self) {
        loop {
            let at = self.pending.iter().position(|&j| {
                let BodyElem::Neg(l) = &self.body[j] else { return false };
                self.neg_ready(l, j as i64)
            });
            let Some(a) = at else { break };
            self.plan.push(self.pending.remove(a));
        }
    }

    fn shares(&self, i: usize) -> bool {
        let BodyElem::Pos(l) = &self.body[i] else { return true };
        self.lit_vars(l).iter().any(|v| self.bound.contains(v))
    }

    fn take_pos(&mut self, i: usize) {
        let BodyElem::Pos(l) = &self.body[i] else { unreachable!() };
        for a in &l.args {
            self.bind_all(*a);
        }
        self.bind_all(l.persp);
        self.plan.push(i);
        self.flush();
    }

    /// Element `i` of the body: a positive is placed or held, a negation waits, a builtin or an aggregate is placed
    /// and binds what it computes.
    /// A call (`call`) whose free variable at an open position a positive after it, or held, binds: it waits for that one.
    fn waits(&self, i: usize) -> bool {
        let BodyElem::Pos(l) = &self.body[i] else { return false };
        let Some(open) = self.call.get(&l.rel).filter(|o| o.len() == l.args.len() + 1) else { return false };
        let binds = |j: usize, v: &Sym| match &self.body[j] {
            BodyElem::Pos(m) => !self.call.contains_key(&m.rel) && self.lit_vars(m).contains(v),
            _ => false,
        };
        let mut vs = Vec::new();
        for (a, _) in l.args.iter().chain([&l.persp]).zip(open).filter(|(_, o)| **o) {
            self.h.vars_of(*a, &mut vs);
        }
        vs.iter()
            .any(|v| !self.bound.contains(v) && (self.held.iter().any(|&j| binds(j, v)) || (self.at + 1..self.body.len()).any(|j| binds(j, v))))
    }

    /// The held positives something now binds, and the calls nothing left will bind more of, placed until none is.
    fn settle(&mut self) {
        loop {
            if let Some(k) = self.held.iter().position(|&j| self.shares(j)) {
                let j = self.held.remove(k);
                self.take_pos(j);
            } else if let Some(k) = self.waiting.iter().position(|&j| !self.waits(j)) {
                let j = self.waiting.remove(k);
                self.take_pos(j);
            } else {
                return;
            }
        }
    }

    fn place(&mut self, i: usize, hold: Hold) {
        self.at = i;
        let b = &self.body[i];
        if let BodyElem::Pos(_) = b {
            if self.waits(i) {
                self.waiting.push(i);
                return;
            }
            if hold != Hold::Nothing && !self.bound.is_empty() && !self.shares(i) {
                self.held.push(i);
                return;
            }
            self.take_pos(i);
            self.settle();
            return;
        }
        if hold != Hold::Near || !matches!(b, BodyElem::Neg(_)) {
            for j in std::mem::take(&mut self.held) {
                self.take_pos(j);
            }
        }
        let reads = elem_vars(self.h, b);
        while let Some(k) = self.waiting.iter().position(|&j| elem_vars(self.h, &self.body[j]).iter().any(|v| reads.contains(v))) {
            let j = self.waiting.remove(k);
            self.take_pos(j);
        }
        match b {
            BodyElem::Neg(_) => self.pending.push(i),
            BodyElem::Bi { op, l, r } => {
                let (is_eq, is_is) = (self.h.name(*op) == "=", matches!(self.h.name(*op), "is" | "in"));
                if is_eq {
                    if self.ground_in(*l) {
                        self.bind_all(*r);
                    } else if self.ground_in(*r) {
                        self.bind_all(*l);
                    }
                } else if is_is && self.ground_in(*r) {
                    self.bind_all(*l);
                }
                self.plan.push(i);
            }
            BodyElem::Agg(a) => {
                self.bind_all(a.result);
                for v in &a.shared {
                    if !self.bound.contains(v) {
                        self.bound.push(*v);
                    }
                }
                self.plan.push(i);
            }
            BodyElem::Pos(_) => unreachable!(),
        }
        self.flush();
    }
}

// -------------------------------------------------------------- peelRounds

pub struct Peel {
    pub round: HashMap<Sym, i64>,
    pub rounds: i64,
    pub stalled: bool,
    pub stuck: Vec<Sym>,
    /// `(rule, head, inner)`: an aggregate in `rule` concluding `head` reads
    /// `inner`. Strict, like a negation.
    pub agg_edges: Vec<(Sym, Sym, Sym)>,
    /// What each relation reads, positively and strictly; the strict edges a
    /// body aggregate wrote (`soft`); and `(rule, at)` of every aggregate
    /// element whose edge `demote` made positive. `data_demotable` reads them
    /// (docs/aggregates.md, "Data-level stratification, as built").
    pub pos: HashMap<Sym, HashSet<Sym>>,
    pub neg: HashMap<Sym, HashSet<Sym>>,
    pub soft: HashSet<(Sym, Sym)>,
    pub demoted: Vec<(Sym, u32)>,
}

/// `peelRounds` (src/rounds.ts:93). The round number IS the stratum number,
/// and a stall is the rejection.
///
/// AN AGGREGATE'S EDGE IS A NEGATION'S: what it reads must be closed in a lower
/// round. And every aggregate rule also concludes the four relations the
/// kernel reflects its cells into, and `hole`, which a fold that overflows
/// writes, over the same edges, so a rule that negates one of them sits
/// above every aggregate.
///
/// A LATTICE READ FROM OUTSIDE ITS RECURSION is strict too, and the kernel
/// writes a lattice's members and its holes when it closes, so
/// `lattice_member`, `lattice_member_prem` and `hole` sit strictly above every
/// lattice relation. What a lattice's hole leaves unknown reaches every rule
/// downstream of it, and holes it (`poison_readers`), so `hole` sits above
/// every relation a lattice reaches, but one that reads `hole` itself.
/// A SUBSUMPTIVE RELATION'S DOMINANCE reads what its bodies read strictly
/// (`dom_edges`, `(relation, read)`): every value is compared against
/// relations already closed, so a comparison never changes its answer.
///
/// `demote` holds `(head, inner)` pairs whose aggregate edge is positive
/// instead: a component a data-level stratification takes (`data_demotable`).
pub fn peel_rounds<R: std::borrow::Borrow<ERule>>(rules: &[R], v: &Vocab, books: &Books, lattices: &[Sym], dom_edges: &[(Sym, Sym)], demote: &HashSet<(Sym, Sym)>) -> Peel {
    let mut g = PeelGraph::default();
    for r in rules {
        let r = std::borrow::Borrow::borrow(r);
        for h in books.lit(&r.clause.head) {
            g.read_rule(r, h, books, v, demote);
        }
    }
    for (p, b) in dom_edges {
        g.heads.insert(*p);
        g.pos.entry(*p).or_default();
        ({ g.neg.entry(*p).or_default().insert(*b); });
    }
    g.lift_lattice_writes(v, lattices);
    g.lift_unknown_readers(v);
    let (round, rounds, stuck) = g.rank();
    Peel { round, rounds, stalled: !stuck.is_empty(), stuck, agg_edges: g.agg_edges, pos: g.pos, neg: g.neg, soft: g.soft, demoted: g.demoted }
}

/// The edges `peel_rounds` ranks: what each head reads positively and strictly, and the aggregate edges `Peel` reports.
#[derive(Default)]
struct PeelGraph {
    pos: HashMap<Sym, HashSet<Sym>>,
    neg: HashMap<Sym, HashSet<Sym>>,
    heads: HashSet<Sym>,
    agg_edges: Vec<(Sym, Sym, Sym)>,
    soft: HashSet<(Sym, Sym)>,
    demoted: Vec<(Sym, u32)>,
}

impl PeelGraph {
    /// The edges of one rule's body, and the kernel relations its aggregates conclude into.
    fn read_rule(&mut self, r: &ERule, hrel: Sym, books: &Books, v: &Vocab, demote: &HashSet<(Sym, Sym)>) {
        if r.clause.head.temporal == Temporal::Next {
            return;
        }
        let reflected = [v.agg_cell, v.agg_member, v.agg_member_prem, v.agg_sealed, v.hole];
        self.heads.insert(hrel);
        self.pos.entry(hrel).or_default();
        self.neg.entry(hrel).or_default();
        for b in &r.clause.body {
            match b {
                BodyElem::Pos(l) if r.lattice_outer.contains(&l.rel) => {
                    self.neg.get_mut(&hrel).unwrap().extend(books.lit(l));
                }
                BodyElem::Pos(l) => {
                    self.pos.get_mut(&hrel).unwrap().extend(books.lit(l));
                }
                BodyElem::Neg(l) => {
                    self.neg.get_mut(&hrel).unwrap().extend(books.lit(l));
                }
                // A THRESHOLD reads its inner body as premises: positive
                // edges (recursion allowed) and strict negations. Its cells
                // close with its conclusion, so their reflection sits above.
                BodyElem::Agg(a) if a.op == AggOp::AtLeast => {
                    for x in &a.body {
                        match x {
                            BodyElem::Pos(l) => {
                                self.pos.get_mut(&hrel).unwrap().extend(books.lit(l));
                            }
                            BodyElem::Neg(l) => {
                                self.neg.get_mut(&hrel).unwrap().extend(books.lit(l));
                            }
                            _ => {}
                        }
                    }
                    for h in reflected {
                        self.heads.insert(h);
                        self.pos.entry(h).or_default();
                        { self.neg.entry(h).or_default().insert(hrel); };
                    }
                }
                BodyElem::Agg(a) => {
                    for inner in b.lits_deep().into_iter().flat_map(|l| books.lit(l)) {
                        brk!("no_agg_edge" => { let _ = reflected; };
                        for h in std::iter::once(hrel).chain(reflected) {
                            self.heads.insert(h);
                            self.pos.entry(h).or_default();
                            if h == hrel && demote.contains(&(hrel, inner)) {
                                self.pos.entry(h).or_default().insert(inner);
                                if !self.demoted.contains(&(r.id, a.at)) {
                                    self.demoted.push((r.id, a.at));
                                }
                                continue;
                            }
                            self.neg.entry(h).or_default().insert(inner);
                            if h == hrel {
                                self.soft.insert((h, inner));
                            }
                        });
                        self.agg_edges.push((r.id, hrel, inner));
                    }
                }
                BodyElem::Bi { .. } => {}
            }
        }
    }

    /// The relations growing from `seed` by `from`, over the heads, to a fixpoint.
    fn grow(&self, seed: HashSet<Sym>, from: &dyn Fn(&Sym, &HashSet<Sym>) -> bool) -> HashSet<Sym> {
        let mut set = seed;
        loop {
            let more: Vec<Sym> = self.heads.iter().filter(|h| !set.contains(*h) && from(h, &set)).copied().collect();
            if more.is_empty() {
                return set;
            }
            set.extend(more);
        }
    }

    fn reads(&self, h: &Sym, set: &HashSet<Sym>) -> bool {
        self.pos[h].iter().chain(self.neg[h].iter()).any(|x| set.contains(x))
    }

    /// A LATTICE READ FROM OUTSIDE ITS RECURSION is strict: the kernel writes a lattice's members and its holes when
    /// it closes, so they sit strictly above every lattice relation; `hole` also above every relation a lattice
    /// reaches but one that reads `hole` itself.
    fn lift_lattice_writes(&mut self, v: &Vocab, lattices: &[Sym]) {
        if lattices.is_empty() {
            return;
        }
        for m in [v.lattice_member, v.lattice_member_prem, v.hole, v.dominated_by] {
            self.heads.insert(m);
            self.pos.entry(m).or_default();
            self.neg.entry(m).or_default().extend(lattices.iter().copied());
        }
        let hole_readers = self.grow(HashSet::from([v.hole]), &|h, set| self.reads(h, set));
        let reached = self.grow(lattices.iter().copied().collect(), &|h, set| !hole_readers.contains(h) && self.reads(h, set));
        self.neg.get_mut(&v.hole).unwrap().extend(reached.into_iter().filter(|h| !hole_readers.contains(h)));
    }

    /// WHAT READS `unknown` SITS ABOVE EVERYTHING ELSE (docs/aggregates.md,
    /// "Shrugs, as built"): `unknown(A)` of an A a hole left out is a shrug,
    /// so every relation that does not read it is closed, and its shrugs
    /// known, before one that does fires
    fn lift_unknown_readers(&mut self, v: &Vocab) {
        let (un, sh) = (v.unknown, v.shrug);
        if !self.heads.iter().any(|h| self.reads(h, &HashSet::from([un, sh]))) {
            return;
        }
        let cone = self.grow(HashSet::from([un, sh]), &|h, set| self.reads(h, set));
        let below: Vec<Sym> = self.heads.iter().filter(|h| !cone.contains(*h)).copied().collect();
        for m in [un, sh] {
            self.heads.insert(m);
            self.pos.entry(m).or_default();
            self.neg.entry(m).or_default().extend(below.iter().copied());
        }
    }

    /// Each relation's round, the rounds used, and, when the ranking stalls, the relations it left (else empty).
    fn rank(&self) -> (HashMap<Sym, i64>, i64, Vec<Sym>) {
        let mut all: HashSet<Sym> = self.heads.clone();
        for s in self.pos.values().chain(self.neg.values()) {
            all.extend(s.iter().copied());
        }
        let mut round: HashMap<Sym, i64> = HashMap::new();
        let mut settled: HashSet<Sym> = HashSet::new();
        for rel in all.iter().filter(|rel| !self.heads.contains(*rel)) {
            settled.insert(*rel);
            round.insert(*rel, 0);
        }
        let mut n = 0i64;
        let empty: HashSet<Sym> = HashSet::new();
        while settled.len() < all.len() {
            n += 1;
            let mut cand: HashSet<Sym> = all
                .iter()
                .copied()
                .filter(|rel| !settled.contains(rel) && self.neg.get(rel).unwrap_or(&empty).iter().all(|q| settled.contains(q)))
                .collect();
            loop {
                let before = cand.len();
                let snapshot = cand.clone();
                cand.retain(|rel| self.pos.get(rel).unwrap_or(&empty).iter().all(|q| settled.contains(q) || snapshot.contains(q)));
                if cand.len() == before {
                    break;
                }
            }
            if cand.is_empty() {
                let mut stuck: Vec<Sym> = all.iter().copied().filter(|r| !settled.contains(r)).collect();
                stuck.sort();
                return (round, n - 1, stuck);
            }
            for rel in &cand {
                settled.insert(*rel);
                round.insert(*rel, n);
            }
        }
        (round, n, Vec::new())
    }
}

/// The shape of an `is` right-hand side that safety.rofl reads for a lattice:
/// `A Op B` with each operand a variable or an integer, or a lone variable or
/// integer (`Op` "is", B = A). Anything else has no shape and no row.
fn arith_shape(h: &Heap, t: Term) -> Option<(String, Term, Term)> {
    let atomic = |x: Term| x.is_var() || x.as_int().is_some();
    if atomic(t) {
        return Some(("is".to_string(), t, t));
    }
    let TermK::Func(i) = t.kind() else { return None };
    let args = h.fargs(i);
    let name = h.name(h.fname(i));
    // an interval function's operand may also be a ground interval, `iv(ninf, 9)`
    let iv = IvFn::from_name(name).is_some();
    let operand = |x: Term| atomic(x) || iv && h.is_ground(x);
    if args.len() != 2 || !operand(args[0]) || !operand(args[1]) {
        return None;
    }
    Some((name.to_string(), args[0], args[1]))
}

/// Every `lattice_decl[$kernel](Rel, Arity, Op)` row, as `(rel, arity, op)`.
/// WHAT THE LOAD CANNOT DECIDE ABOUT A SET, since it needs the lattices: a
/// head that writes a set with a variable into a relation that is no join
/// (`set_pattern`: only a join canonicalises what it is given), and a read of
/// a join whose value slot no value of its carrier can match
/// (`join_value_off_carrier`: `r(k, oops)` of a union, `r(k, iv(3, 1))`,
/// `r(k, -1)` of a bitor, which would be a silent false). A slot may hold a
/// variable, a value of the carrier (a ground set is canonical by the load),
/// `set(T)`, and `iv(A, B)` of variables and integers.
/// A RULE THAT READS A RELATION AT AN ARITY NOTHING GIVES IT, where rules conclude it at another: the literal can match
/// no row, so a positive premise is never true and a negated one always is. Said, not refused: the other arity may be
/// a form the data brings (`claim/6` beside `claim/5`) or another file's (`suspends[value]/3` beside a book's `/2`).
fn arity_unconcluded(h: &Heap, v: &Vocab, rules: &[DRule], store: &Store) -> Vec<String> {
    let mut heads: HashMap<Sym, BTreeSet<usize>> = HashMap::new();
    for r in rules {
        heads.entry(r.clause.head.rel).or_default().insert(r.clause.head.args.len());
    }
    let mut out = Vec::new();
    for r in rules {
        for l in r.clause.body.iter().flat_map(|b| b.lits_deep()) {
            let n = l.args.len();
            let Some(ns) = heads.get(&l.rel) else { continue };
            if v.arity_of(l.rel).is_some() || ns.contains(&n) {
                continue;
            }
            if store.rel_all_ro(h, l.rel).is_none_or(|fs| fs.iter().any(|f| store.args(*f).len() == n)) {
                continue;
            }
            let at: Vec<String> = ns.iter().map(|k| k.to_string()).collect();
            let line = format!("arity: {} reads {}/{n}, which no rule concludes and no fact has; its rules conclude it at {}: the literal matches no row",
                crate::reflect::canon_clause(h, &r.clause), h.name(l.rel), at.join(", "));
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

fn set_spelling_refusals(h: &mut Heap, v: &Vocab, rules: &[DRule], lattices: &[(Sym, usize, Sym)]) -> Vec<(Sym, Sym)> {
    let join_of = |h: &Heap, rel: Sym| {
        lattices.iter().find(|(p, _, _)| *p == rel).and_then(|(_, _, op)| AggOp::from_name(h.name(*op))).filter(|op| op.is_join())
    };
    let (set_pattern, off_carrier) = (h.intern("set_pattern"), h.intern("join_value_off_carrier"));
    let mut out = Vec::new();
    for r in rules {
        let head = &r.clause.head;
        if let Some(t) = head.args.last() {
            let open = crate::cell::set_elems(h, v, *t).is_some() && crate::cell::open_set(h, v, *t) == Some(*t);
            if open && join_of(h, head.rel).is_none() && !brk!("set_pattern_admitted" => true; false) {
                out.push((r.id, set_pattern));
            }
        }
        let mut lits: Vec<&Lit> = Vec::new();
        for b in &r.clause.body {
            lits.extend(b.lits_deep());
        }
        for l in lits {
            let (Some(op), Some(t)) = (join_of(h, l.rel), l.args.last()) else { continue };
            if !brk!("join_value_unchecked" => true; join_slot_ok(h, v, op, *t)) {
                out.push((r.id, off_carrier));
                break;
            }
        }
    }
    out
}

fn join_slot_ok(h: &mut Heap, v: &Vocab, op: AggOp, t: Term) -> bool {
    if t.is_var() {
        return true;
    }
    if h.is_ground(t) {
        return op.join_canon(h, v, &mut Default::default(), t).is_ok();
    }
    let end = |x: Term, inf: Sym| x.is_var() || x.as_int().is_some() || x.as_atom() == Some(inf);
    match (op, t.kind()) {
        (AggOp::Union, TermK::Func(i)) => h.fname(i) == v.f_set && h.fargs(i).len() == 1,
        (AggOp::Hull, TermK::Func(i)) => {
            h.fname(i) == v.f_iv && h.fargs(i).len() == 2 && end(h.fargs(i)[0], v.a_ninf) && end(h.fargs(i)[1], v.a_inf)
        }
        _ => false,
    }
}

/// Every `lattice_widen[$kernel](Rel, N)` row, as `(rel, n)`: a relation
/// declared `widen N` twice with two numbers is safety.rofl's to refuse.
pub fn lattice_widens(h: &mut Heap, v: &Vocab, store: &mut Store) -> Vec<(Sym, u64)> {
    let mut out = Vec::new();
    for f in store.rel_persp(h, v.lattice_widen, v.kernel_persp) {
        let a = store.args(f);
        // every parser reads N as an integer literal of at least 0 (below
        // 2^60): the number the engine counts to is the number declared
        if let (Some(r), Some(Ok(n))) = (a[0].as_atom(), a[1].as_int().map(u64::try_from)) {
            out.push((r, n));
        }
    }
    out
}

pub fn lattice_decls(h: &mut Heap, v: &Vocab, store: &mut Store, refused: &mut Vec<String>) -> Vec<(Sym, usize, Sym)> {
    decl_rows(h, store, v.lattice_decl, v.kernel_persp, refused)
}

/// The `(Rel, Arity, Op)` rows of a declaration relation, `lattice_decl` or
/// `tag_decl`. A row of another shape declares nothing it could keep (an
/// arity below one has no slot for the cell's value), so it is a sentence in
/// `refused`, never a row skipped.
pub fn decl_rows(h: &mut Heap, store: &mut Store, rel: Sym, persp: Sym, refused: &mut Vec<String>) -> Vec<(Sym, usize, Sym)> {
    let mut out = Vec::new();
    for f in store.rel_persp(h, rel, persp) {
        let a = store.args(f);
        match (a[0].as_atom(), a[1].as_int(), a[2].as_atom()) {
            (Some(r), Some(n), Some(op)) if n >= 1 => out.push((r, n as usize, op)),
            _ => refused.push(format!(
                "{} declares nothing: a declaration is (relation, arity, operation), two atoms and an arity of one or more, the last argument the cell's value",
                store.key(h, f)
            )),
        }
    }
    out
}

// ---------------------------------------------------------------- policy store

/// `e` evaluated by mesh: a world it refuses is the refusal, as the run of a process of its own says it.
fn handed(e: Eval) -> Result<Eval, Halt> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::mesh::policy(e))) {
        Ok(e) => Ok(e),
        Err(p) => match p.downcast::<crate::mesh::Quit>() {
            Ok(q) if q.0 == 70 => Err(Halt::Bug(q.1)),
            Ok(q) => Err(Halt::Strat(q.1.strip_prefix("refused: ").unwrap_or(&q.1).to_string(), String::new())),
            Err(p) => std::panic::resume_unwind(p),
        },
    }
}

pub fn policy_store(h: &mut Heap, v: &Vocab, src: &str) -> Store {
    let clauses = dense_clauses(h, src).expect("kernel dense program");
    let mut pol = Store::new();
    for mut c in clauses {
        resolve_clause_books(v, &mut c);
        if c.body.is_empty() {
            let persp = match c.head.persp.as_atom() {
                Some(p) if !v.is_reserved(c.head.rel) => p,
                _ => v.kernel_persp,
            };
            let args = c.head.args.clone();
            pol.add(h, c.head.rel, persp, &args, F_BASE);
        } else {
            let (_, facts) = encode_rule(h, v, &c);
            for f in facts {
                pol.add(h, f.rel, v.kernel_persp, &f.args, F_BASE);
            }
        }
    }
    pol
}

// ------------------------------------------------------------------ arith

pub const ARITH_UNBOUND: u8 = 0;
pub const ARITH_TYPE: u8 = 1;
pub const ARITH_ZERO: u8 = 2;
pub const STR_TYPE: u8 = 3;
pub const STR_INDEX: u8 = 4;
pub const STR_SEP: u8 = 5;
pub const ATOM_NAME: u8 = 6;
pub const ARITH_OVERFLOW: u8 = 7;
pub const SET_TYPE: u8 = 8;
pub const UNBOUNDED: u8 = 9;
pub const TAG_CARRIER: u8 = 10;

pub fn hole_reason_of(v: &Vocab, code: u8) -> Sym {
    match code {
        ARITH_ZERO => v.arith_zero_reason,
        STR_TYPE => v.str_type_reason,
        STR_INDEX => v.str_index_reason,
        STR_SEP => v.str_sep_reason,
        ATOM_NAME => v.atom_name_reason,
        ARITH_OVERFLOW => v.arith_overflow_reason,
        SET_TYPE => v.set_type_reason,
        UNBOUNDED => v.unbounded_reason,
        TAG_CARRIER => v.tag_carrier_reason,
        _ => v.arith_type_reason,
    }
}

pub fn eval_arith(h: &mut Heap, t: Term, s: &Subst, fail: &mut u8) -> Option<i64> {
    let written = t;
    let t = walk(h, t, s);
    if let TermK::Int(v) = t.kind() {
        return Some(v);
    }
    // (a value of the facts may be deeper than the stack this reads it by; a rule's own text is not)
    if written.is_var() && h.deeper_than(t, crate::rofl_parse::RULE_DEEP) {
        *fail = ARITH_TYPE;
        return None;
    }
    // a string builtin inside arithmetic (`str_len(F) - 1`) is its value
    match eval_str_op(h, t, s, fail) {
        StrOp::Value(v) => {
            if let TermK::Int(n) = v.kind() {
                return Some(n);
            }
            *fail = STR_TYPE;
            return None;
        }
        StrOp::Refused => return None,
        StrOp::NotOne => {}
    }
    if let TermK::Func(i) = t.kind() {
        let args = h.fargs(i).to_vec();
        if args.len() == 2 {
            let name = h.name(h.fname(i)).to_string();
            // ⊗ OF A SEMIRING TAG (crate::tag): two values of its carrier, or
            // a fault; anything that is no integer is off the carrier too
            if let Some(alg) = TagAlg::from_times_name(&name) {
                let mut xs = [0i64; 2];
                for (k, a) in args.iter().enumerate() {
                    match walk(h, *a, s).kind() {
                        TermK::Int(n) => xs[k] = n,
                        TermK::Var(_) => {
                            *fail = ARITH_UNBOUND;
                            return None;
                        }
                        _ => {
                            *fail = TAG_CARRIER;
                            return None;
                        }
                    }
                }
                return match alg.times(xs[0], xs[1]) {
                    Ok(x) => Some(x),
                    Err(TagFault::Carrier) => {
                        *fail = TAG_CARRIER;
                        None
                    }
                    Err(TagFault::Overflow) => {
                        *fail = ARITH_OVERFLOW;
                        None
                    }
                };
            }
            let l = eval_arith(h, args[0], s, fail)?;
            let r = eval_arith(h, args[1], s, fail)?;
            // CHECKED, AND WITHIN THE TERM RANGE. `l + r` wrapped in a release
            // build and `Term::int` then truncated to 61 bits with only a
            // debug assertion, so `X is 1152921504606846975 + 1` answered a
            // large NEGATIVE number (f_arithmetic_wraps_past_the_term_range).
            // Past the range there is no value: the premise fails and the
            // rule's hole says `arith_overflow`.
            let v = match name.as_str() {
                "+" => l.checked_add(r),
                "-" => l.checked_sub(r),
                "*" => l.checked_mul(r),
                "/" => {
                    if r == 0 {
                        *fail = ARITH_ZERO;
                        return None;
                    }
                    // truncating, toward zero: the sugar's `rounded toward zero` is this (docs/aggregates.md)
                    brk!("div_floor" => l.checked_div(r).map(|q| if l % r != 0 && (l < 0) != (r < 0) { q - 1 } else { q }); l.checked_div(r))
                }
                "mod" => {
                    if r == 0 {
                        *fail = ARITH_ZERO;
                        return None;
                    }
                    brk!("mod_floor" => Some(l.rem_euclid(r));
                        l.checked_div(r).and_then(|q| r.checked_mul(q)).and_then(|m| l.checked_sub(m)))
                }
                "min" => Some(l.min(r)),
                "max" => Some(l.max(r)),
                _ => {
                    *fail = ARITH_TYPE;
                    return None;
                }
            };
            return match brk!("arith_wraps" => Some(Term::int(v.unwrap_or_else(|| l.wrapping_add(r)))); v.and_then(Term::try_int)) {
                Some(t) => t.as_int(),
                None => {
                    *fail = ARITH_OVERFLOW;
                    None
                }
            };
        }
    }
    *fail = if t.is_var() {
        ARITH_UNBOUND
    } else {
        ARITH_TYPE
    };
    None
}

pub enum StrOp {
    /// Not one of the destructors — the caller falls through to arithmetic.
    NotOne,
    Refused,
    Value(Term),
}

/// `evalStrOp` (src/reflect.ts:483). No corpus case exercises these, which is
/// measured rather than assumed (`rust/tools/probe.ts`), so they are ported for
/// completeness and reported as untested.
pub fn eval_str_op(h: &mut Heap, t: Term, s: &Subst, fail: &mut u8) -> StrOp {
    let t = walk(h, t, s);
    let TermK::Func(i) = t.kind() else {
        return StrOp::NotOne;
    };
    let name = h.name(h.fname(i)).to_string();
    let Some((_, inputs)) = STR_ARITY.iter().find(|(n, _)| *n == name) else {
        return StrOp::NotOne;
    };
    let args = h.fargs(i).to_vec();
    if args.len() != *inputs {
        *fail = STR_TYPE;
        return StrOp::Refused;
    }
    if name == "functor_of" {
        let v = walk(h, args[0], s);
        return match v.kind() {
            TermK::Var(_) => {
                *fail = ARITH_UNBOUND;
                StrOp::Refused
            }
            TermK::Func(i) => {
                let of = h.name(h.fname(i)).to_string();
                StrOp::Value(h.atom(&of))
            }
            _ => StrOp::Value(h.string("")),
        };
    }
    if name == "type_of" {
        let name = match walk(h, args[0], s).kind() {
            TermK::Str(_) => "string",
            TermK::Int(_) => "int",
            TermK::Atom(_) => "atom",
            TermK::Func(_) => "term",
            TermK::Var(_) => {
                *fail = ARITH_UNBOUND;
                return StrOp::Refused;
            }
        };
        return StrOp::Value(h.atom(name));
    }
    if name == "hash" {
        return match hash_op(h, args[0], args[1], s, fail) {
            Some(t) => StrOp::Value(t),
            None => StrOp::Refused,
        };
    }
    let Some(st) = str_operand(h, args[0], s, fail) else {
        return StrOp::Refused;
    };
    let cp: Vec<char> = st.chars().collect();
    match name.as_str() {
        "str_len" => return StrOp::Value(Term::int(cp.len() as i64)),
        "concat" => {
            let Some(b) = str_operand(h, args[1], s, fail) else {
                return StrOp::Refused;
            };
            return StrOp::Value(h.string(&(st + &b)));
        }
        "str_char" => {
            let Some(k) = int_operand(h, args[1], s, fail) else {
                return StrOp::Refused;
            };
            if k < 0 || k as usize >= cp.len() {
                *fail = STR_INDEX;
                return StrOp::Refused;
            }
            let c = cp[k as usize].to_string();
            return StrOp::Value(h.string(&c));
        }
        "str_sub" => {
            let Some(a) = int_operand(h, args[1], s, fail) else {
                return StrOp::Refused;
            };
            let Some(l) = int_operand(h, args[2], s, fail) else {
                return StrOp::Refused;
            };
            // past the end there is no piece of that length, and no fault: the premise fails as `<` does (owner, 2026-12-03)
            if a < 0 || l < 0 {
                *fail = STR_INDEX;
                return StrOp::Refused;
            }
            if (a + l) as usize > cp.len() {
                return StrOp::Refused;
            }
            let sub: String = cp[a as usize..(a + l) as usize].iter().collect();
            return StrOp::Value(h.string(&sub));
        }
        "atom_of" => {
            if !is_ident(&st) {
                *fail = ATOM_NAME;
                return StrOp::Refused;
            }
            return StrOp::Value(h.atom(&st));
        }
        _ => {}
    }
    let Some(sep) = str_operand(h, args[1], s, fail) else {
        return StrOp::Refused;
    };
    if sep.is_empty() {
        *fail = STR_SEP;
        return StrOp::Refused;
    }
    if name == "str_pre" {
        let pre = match st.find(&sep) {
            Some(at) => st[..at].to_string(),
            None => String::new(),
        };
        return StrOp::Value(h.string(&pre));
    }
    let parts: Vec<&str> = st.split(&sep as &str).collect();
    if name == "str_segs" {
        return StrOp::Value(Term::int(parts.len() as i64));
    }
    if name != "str_seg" {
        return StrOp::NotOne;
    }
    let Some(k) = int_operand(h, args[2], s, fail) else {
        return StrOp::Refused;
    };
    if k < 0 || k as usize >= parts.len() {
        *fail = STR_INDEX;
        return StrOp::Refused;
    }
    let p = parts[k as usize].to_string();
    StrOp::Value(h.string(&p))
}

fn str_operand(h: &mut Heap, t: Term, s: &Subst, fail: &mut u8) -> Option<String> {
    let nested = eval_str_op(h, t, s, fail);
    let w = match nested {
        StrOp::Refused => return None,
        StrOp::Value(x) => x,
        StrOp::NotOne => walk(h, t, s),
    };
    match w.kind() {
        TermK::Str(x) => Some(h.name(x).to_string()),
        TermK::Var(_) => {
            *fail = ARITH_UNBOUND;
            None
        }
        _ => {
            *fail = STR_TYPE;
            None
        }
    }
}

/// A scalar operand's text, tagged by its sort so that `a`, "a" and 1 hash apart (`scalarText`, src/reflect.ts).
fn scalar_text(h: &mut Heap, t: Term, s: &Subst, fail: &mut u8) -> Option<String> {
    let w = match eval_str_op(h, t, s, fail) {
        StrOp::Refused => return None,
        StrOp::Value(x) => x,
        StrOp::NotOne => walk(h, t, s),
    };
    match w.kind() {
        TermK::Atom(x) => Some(format!("a{}", h.name(x))),
        TermK::Str(x) => Some(format!("s{}", h.name(x))),
        TermK::Int(v) => Some(format!("i{v}")),
        TermK::Func(_) => eval_arith(h, w, s, fail).map(|v| format!("i{v}")),
        TermK::Var(_) => {
            *fail = ARITH_UNBOUND;
            None
        }
    }
}

/// `hash(Seed, X)`: a name of fixed width for X under Seed, keeping Seed's text up to its first `_`.
pub(crate) fn hash_name(a: &str, b: &str) -> String {
    let mut v: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in a.bytes().chain(std::iter::once(0x1f)).chain(b.bytes()) {
        v = (v ^ byte as u64).wrapping_mul(0x100_0000_01b3);
    }
    v ^= v >> 30;
    v = v.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    v ^= v >> 27;
    v = v.wrapping_mul(0x94d0_49bb_1331_11eb);
    v ^= v >> 31;
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuv";
    let mut out = String::with_capacity(32);
    match a.strip_prefix('a').and_then(|n| n.find('_').filter(|&c| c > 0).map(|c| &n[..=c])) {
        Some(p) => out.push_str(p),
        None => out.push('h'),
    }
    for _ in 0..13 {
        out.push(D[(v & 31) as usize] as char);
        v >>= 5;
    }
    out
}

/// `hash(Seed, X)`: an atom that names X under Seed, a fixed width whatever it hashes, so a recursion through it
/// stays finite. It keeps Seed's text up to its first `_` (a node id's volume prefix), else starts with `h`.
fn hash_op(h: &mut Heap, seed: Term, x: Term, s: &Subst, fail: &mut u8) -> Option<Term> {
    let a = scalar_text(h, seed, s, fail)?;
    let b = scalar_text(h, x, s, fail)?;
    Some(h.atom(&hash_name(&a, &b)))
}

fn int_operand(h: &mut Heap, t: Term, s: &Subst, fail: &mut u8) -> Option<i64> {
    let v = eval_arith(h, t, s, fail);
    if v.is_none() && *fail == ARITH_TYPE {
        *fail = STR_TYPE;
    }
    v
}

/// The shape `tokenize` accepts as an identifier. An APPROXIMATION of the JS
/// tokenizer, and said so: nothing in the corpus reaches `atom_of`.
fn is_ident(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$' => {}
        _ => return false,
    }
    it.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SAFETY.ROFL SCHEDULES ITSELF BY A TABLE, and the table must be its own
    /// peel. The kernel runs it under the stock evaluator, which reads the
    /// `stratum` facts; a clause added without its row runs its negation in
    /// the wrong phase and no answer says so. This re-peels the program and
    /// compares, relation for relation, in both directions.
    #[test]
    fn safety_schedule_is_its_own_peel() {
        let mut h = Heap::default();
        let v = Vocab::new(&mut h);
        let clauses = dense_clauses(&mut h, crate::kernel::safety()).expect("safety.rofl");
        let mut rules: Vec<Rc<ERule>> = Vec::new();
        let mut table: HashMap<Sym, i64> = HashMap::new();
        let stratum = h.intern("stratum");
        for (i, c) in clauses.into_iter().enumerate() {
            if c.body.is_empty() {
                if c.head.rel == stratum {
                    table.insert(c.head.args[0].as_atom().unwrap(), c.head.args[1].as_int().unwrap());
                }
                continue;
            }
            let id = h.intern(&format!("r{i}"));
            rules.push(Rc::new(ERule {
                id,
                canon: String::new(),
                safe: true,
                has_neg: false,
                has_agg: false,
                has_thr: false,
                thr_rels: Vec::new(),
                lattice_outer: Vec::new(),
                lat_close: None,
                pos_rels: Vec::new(),
                has_demand_prem: false,
                demand_strict: false,
                trigger_rels: Vec::new(),
                plan: Vec::new(),
                clause: c,
            }));
        }
        let peel = peel_rounds(&rules, &v, &Books::default(), &[], &[], &HashSet::new());
        assert!(!peel.stalled, "safety.rofl does not peel");
        let heads: HashSet<Sym> = rules.iter().map(|r| r.clause.head.rel).collect();
        let mut bad: Vec<String> = Vec::new();
        for rel in &heads {
            let want = peel.round[rel];
            match table.get(rel) {
                Some(n) if *n == want => {}
                Some(n) => bad.push(format!("stratum({}, {n}) but the peel says {want}", h.name(*rel))),
                None => bad.push(format!("no stratum row for {} (the peel says {want})", h.name(*rel))),
            }
        }
        for rel in table.keys() {
            if !heads.contains(rel) {
                bad.push(format!("stratum({}, _) names a relation no rule concludes", h.name(*rel)));
            }
        }
        bad.sort();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn a_read_at_an_arity_nothing_concludes_is_said() {
        let mut s = crate::session::Session::fresh(1_000_000);
        s.load("p(a). q(a, 1). c(a, 1, 2).\nhas(X) :- q(X, _).\nbad(X) :- p(X), not has(X, _).\nc(X, Y) :- q(X, Y).\nwide(X) :- c(X, _, _).", None).unwrap();
        s.evaluate().unwrap();
        let said: Vec<&String> = s.eval.diags.iter().filter(|d| d.starts_with("arity:")).collect();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("has/2") && said[0].contains("at 1"), "{}", said[0]);
        assert!(s.holds("bad(a)").unwrap(), "said, not refused: the literal matches no row");
    }

    #[test]
    fn peel_rounds_puts_an_aggregate_above_what_it_reads() {
        let mut s = crate::session::Session::fresh(1_000_000);
        s.load("e(a, b). e(b, c). e(c, d).\nreach(X, Y) :- e(X, Y).\nreach(X, Z) :- reach(X, Y), e(Y, Z).\nn(X, N) :- node(X), N is count(Y : reach(X, Y)).\nnode(a). node(d).", None).unwrap();
        let (n, reach, cell) = (s.eval.h.intern("n"), s.eval.h.intern("reach"), s.eval.h.intern("agg_cell"));
        let peel = peel_rounds(&s.eval.rules, &s.eval.v, &Books::default(), &[], &[], &HashSet::new());
        assert!(peel.round[&n] > peel.round[&reach], "the aggregate's head is above what it reads");
        assert!(peel.round[&cell] > peel.round[&reach], "so are the relations its cells are reflected into");
        s.evaluate().unwrap();
        assert!(s.holds("n(a, 3)").unwrap());
        assert!(s.holds("n(d, 0)").unwrap(), "a correlated count of nothing is 0");
    }

    #[test]
    fn peel_refuses_count_through_recursion() {
        let mut s = crate::session::Session::fresh(1_000_000);
        s.load("p(a). q(X) :- p(X). p(X) :- q(X), N is count(Y : q(Y)), N > 0.", None).unwrap();
        let e = s.evaluate().err().expect("a count through its own conclusion is refused");
        let m = crate::describe(&e);
        assert!(m.contains("reads q, which depends on the rule's own conclusion p"), "{m}");
    }
}

// ------------------------------------------------------------------ explain
//
// `why` and `whynot`, the two the port owed (docs/port-surface.md, "The port
// owes explanation"). A store that can say WHICH firing produced a fact, and
// why a fact does NOT hold, is the difference between an engine and a table.
//
// THE TEXT IS THE CONTRACT. `src/api.ts` renders both as a tree and every
// marker in it is load-bearing — `[axiom]`, `[past tick]`, `[cycle]`,
// `<= rule @tick N`, `not K [finite failure]`, `-- blocked: K holds`. Two
// engines that explain the same world differently are two languages, so this
// renders the same strings rather than an equivalent structure, and
// `rust/rofl/tests/explain.rs` holds them against the reference output.

/// How many of an aggregate's members `why` prints before it says how many
/// more there are.
pub const WHY_MEMBERS: usize = 5;

/// `why`'s options: the members of a cell to print, and the question asked,
/// which the digest line repeats as `why all <query>`.
pub struct WhyOpts {
    pub members: usize,
    pub query: String,
}

impl Default for WhyOpts {
    fn default() -> Self {
        WhyOpts { members: WHY_MEMBERS, query: String::new() }
    }
}

/// The bounds `whynot` carries. Every one of them announces itself in the
/// output rather than truncating quietly (src/api.ts:1000).
pub struct WhynotBounds {
    pub max_depth: usize,
    pub max_nodes: usize,
    /// Every failure the walk met, not only the nearest.
    pub all: bool,
}

impl Default for WhynotBounds {
    /// src/api.ts `DEFAULT_WHYNOT_DEPTH` and `DEFAULT_WHYNOT_NODES`.
    fn default() -> Self {
        WhynotBounds { max_depth: 6, max_nodes: 64, all: false }
    }
}

/// The bounds an `explain_request(whynot, A)` is demonstrated under:
/// src/api.ts `explainRequests` passes `{ maxDepth: 3, maxNodes: 64, all: true }`, not
/// the protocol's default depth of 6, and the bridge's rows are compared with
/// its.
pub const EXPLAIN_WHYNOT_BOUNDS: WhynotBounds = WhynotBounds { max_depth: 3, max_nodes: 64, all: true };

impl WhynotBounds {
    /// The bounds a caller asked for, the default where one is absent and 1
    /// where one is below 1, as src/api.ts `Math.max(1, opts.depth ?? 6)`.
    pub fn clamped(depth: Option<i64>, nodes: Option<i64>) -> Self {
        let d = WhynotBounds::default();
        let at_least_one = |v: Option<i64>, or: usize| v.map_or(or, |n| n.max(1) as usize);
        WhynotBounds { max_depth: at_least_one(depth, d.max_depth), max_nodes: at_least_one(nodes, d.max_nodes), all: false }
    }
}

/// A by-file walk (`whynot_files`): the files by key prefix, each file's
/// failures, and the premise the walk first parted at.
#[derive(Clone)]
pub struct VolWalk {
}

/// A file's row of whynot by file: its answers, and the premises it stopped
/// at, with the demonstration below them.
#[derive(Debug, Clone, PartialEq)]
pub struct WhynotFile {
    pub file: String,
    pub found: usize,
    pub stops: Vec<String>,
    pub text: String,
}

impl Eval {
    /// A `why` is of a ground literal: its book, when it is one, and the
    /// refusal the reference gives (src/api.ts `why`) when it is not. The one
    /// check, made by `Session::why` before the world is evaluated and by
    /// `why_text` for a caller that comes straight here.
    pub fn why_ground(&self, lit: &Lit) -> Result<Sym, String> {
        match walk(&self.h, lit.persp, &Subst::default()).as_atom() {
            Some(p) if lit.args.iter().all(|a| self.h.is_ground(*a)) => Ok(p),
            _ => Err("why needs a ground literal".into()),
        }
    }

    /// The demonstration `why` inlines under a negated premise: one step, and
    /// silently elided when the key does not parse back — a premise key is the
    /// store's spelling and the parser is the only thing that decides whether
    /// it is also a question.
    /// A why's count of renamed variables set to `n`, the count before returned: the single-step whynots of one why
    /// number their variables on from each other, as `why_text` numbers them.
    /// A tuple of `rel` in `book` another evaluator left unknown, noted as this evaluation notes its own: what a
    /// `why` or a `whynot` reads of it is not known.
    pub fn give_unknown(&mut self, rel: &str, book: &str, args: &[Term]) {
        let (r, b) = (self.h.intern(rel), self.h.intern(book));
        let u = Unknown::Tuple(r, b, args.to_vec().into_boxed_slice());
        if self.note_unknown(u.clone(), None) {
            self.lat.carry.spread.insert(u);
        }
    }

    pub fn renames_from(&mut self, n: u64) -> u64 {
        std::mem::replace(&mut self.rename_counter, n)
    }

    /// For each premise of rule `id` as written, its place in the order the rule's firings keep their premises.
    pub fn plan_places(&self, id: &str) -> Option<Vec<usize>> {
        let r = self.rules.iter().find(|r| self.h.name(r.id) == id)?;
        let key = |b: &BodyElem| -> Vec<u64> {
            match b {
                BodyElem::Pos(l) | BodyElem::Neg(l) => [matches!(b, BodyElem::Neg(_)) as u64, l.rel as u64, l.persp.bits()].into_iter().chain(l.args.iter().map(|a| a.bits())).collect(),
                BodyElem::Bi { op, l, r } => vec![2, *op as u64, l.bits(), r.bits()],
                BodyElem::Agg(a) => vec![3, a.result.bits(), a.at as u64],
            }
        };
        let ks: Vec<Vec<u64>> = r.plan.iter().map(key).collect();
        let mut used = vec![false; ks.len()];
        r.clause.body.iter().map(|b| {
            let k = key(b);
            let j = (0..ks.len()).find(|&j| !used[j] && ks[j] == k)?;
            used[j] = true;
            Some(j)
        }).collect()
    }

    /// One literal, written as ROFL, lowered to what the evaluator runs.
    ///
    /// AT MOST ONE CLOSING DOT, as `parseLiteral` (src/parser.ts) takes it:
    /// one is supplied only when the TOKENS do not already end in one, and on
    /// a line of its own so a trailing `-- comment` cannot swallow it. So
    /// `p(a)..` is refused rather than read as `p(a)`.
    pub fn parse_lit(&mut self, query: &str) -> Result<Lit, String> {
        use crate::rofl_lex::{tokens, Tok};
        let dotted = matches!(tokens(query).last(), Some(t) if t.tok == Tok::Punct("dot"));
        let src = if dotted { query.to_string() } else { format!("{query}\n.") };
        let cs = crate::rofl_parse::parse(&mut self.h, &src)?;
        if cs.len() != 1 || !cs[0].body.is_empty() {
            return Err("this takes exactly one literal".into());
        }
        let v = self.v.clone();
        let mut c = crate::program::to_clause(&mut self.h, &v, &cs[0])?;
        crate::program::check_query_sets(&self.h, &v, &c.head.args)?;
        crate::reflect::resolve_clause_books(&v, &mut c);
        Ok(c.head)
    }

    /// Every shrug row a literal could name, in key order, with the bindings
    /// it gives: its target's atom matched, a position the target does not
    /// know matching anything.
    pub fn shrugs_of(&mut self, lit: &Lit) -> Vec<(FactId, Subst)> {
        let (inn, every) = (self.h.intern("in"), self.h.intern("every"));
        let mut out: Vec<(String, FactId, Subst)> = Vec::new();
        for id in self.store.rel_persp(&self.h, self.v.shrug, self.v.kernel_persp) {
            let t = self.store.args(id)[0];
            let (persp, at) = match t.kind() {
                TermK::Func(i) if self.h.fname(i) == inn && self.h.fargs(i).len() == 2 => match self.h.fargs(i)[0].as_atom() {
                    Some(p) => (Some(p), self.h.fargs(i)[1]),
                    None => continue,
                },
                _ => (Some(self.v.main), t),
            };
            let (rel, args): (Sym, Option<Vec<Term>>) = match at.kind() {
                TermK::Atom(r) => (r, Some(Vec::new())),
                TermK::Func(i) if self.h.fname(i) == every => match self.h.fargs(i)[0].as_atom() {
                    Some(r) => (r, None),
                    None => continue,
                },
                TermK::Func(i) => (self.h.fname(i), Some(self.h.fargs(i).to_vec())),
                _ => continue,
            };
            if rel != lit.rel || self.h.name(rel).starts_with('$') {
                continue;
            }
            let persp = if args.is_none() { None } else { persp };
            let mut s = match persp {
                Some(p) => unify(&self.h, lit.persp, Term::atom(p), &Subst::new()),
                None => Some(Subst::new()),
            };
            if let Some(args) = args {
                if args.len() != lit.args.len() {
                    continue;
                }
                for (a, t) in lit.args.iter().zip(args.iter()) {
                    s = s.and_then(|s| self.unify_unknown(*a, *t, s));
                }
            }
            if let Some(s) = s {
                out.push((self.store.key(&self.h, id), id, s));
            }
        }
        out.sort_by(|a, b| cmp_js(&a.0, &b.0));
        out.into_iter().map(|(_, f, s)| (f, s)).collect()
    }

    /// A term as a reader writes it: a list in brackets, `_` where a value is
    /// not known (src/shrug.ts `shown`, the same text).
    pub fn shown(&self, t: Term) -> String {
        say(t, |t| self.shown_at(t))
    }

    fn shown_at(&self, t: Term) -> Vec<Piece<Term>> {
        let text = |s: &str| Piece::Text(s.to_string());
        if t == self.unk.unknown_value {
            return vec![text("_")];
        }
        if matches!(t.kind(), TermK::Func(i) if self.h.fname(i) == self.v.s_lbl) {
            return [vec![text("_[")], self.label_text(t), vec![text("]")]].concat();
        }
        if let Some((l, ex, _)) = self.unk_parts(t) {
            let ex = if ex.is_empty() { Vec::new() } else { listed(" != ".into(), ex, "") };
            return [vec![text("_[")], self.label_text(l), ex, vec![text("]")]].concat();
        }
        if let Some((l, d, cases, _)) = self.by_parts(t) {
            let mut out = [vec![text("[")], self.label_text(l), vec![text(": ")]].concat();
            for (i, (c, v)) in cases.into_iter().enumerate() {
                out.extend([text(if i == 0 { "" } else { ", " }), Piece::Node(c), text(" -> "), Piece::Node(v)]);
            }
            out.extend([text(", else "), Piece::Node(d), text("]")]);
            return out;
        }
        match t.kind() {
            TermK::Atom(a) if self.h.name(a) == "$nil" => vec![text("[]")],
            TermK::Func(i) if self.h.name(self.h.fname(i)) == "$cons" => {
                let mut xs = Vec::new();
                let mut l = t;
                while let TermK::Func(j) = l.kind() {
                    if self.h.name(self.h.fname(j)) != "$cons" {
                        break;
                    }
                    xs.push(self.h.fargs(j)[0]);
                    l = self.h.fargs(j)[1];
                }
                listed("[".into(), xs, "]")
            }
            TermK::Func(i) => listed(format!("{}(", self.h.name(self.h.fname(i))), self.h.fargs(i).iter().copied(), ")"),
            _ => vec![Piece::Text(self.h.canon(t))],
        }
    }

    /// One shrug row as a line: its target, reason, the reason's text, its meta.
    pub fn shrug_line(&self, id: FactId) -> String {
        let a = self.store.args(id);
        let (t, r, m) = (a[0], a[1], a[2]);
        let reason = match r.as_atom() {
            Some(x) => self.h.name(x).to_string(),
            None => self.shown(r),
        };
        let text = crate::shrug::reason_text(&reason).unwrap_or("");
        let cause = m.as_atom().and_then(|c| crate::shrug::cause_text(self.h.name(c)));
        match cause {
            Some(c) => format!("{} is a shrug: {reason}, {text}; {}, {c}", self.shown(t), self.shown(m)),
            None => format!("{} is a shrug: {reason}, {text}; {}", self.shown(t), self.shown(m)),
        }
    }
}

fn reaches_in(deps: &HashMap<Sym, HashSet<Sym>>, from: Sym, to: Sym) -> bool {
    let (mut seen, mut stack) = (HashSet::new(), vec![from]);
    while let Some(x) = stack.pop() {
        if x == to {
            return true;
        }
        if seen.insert(x) {
            stack.extend(deps.get(&x).into_iter().flatten().copied());
        }
    }
    false
}

#[allow(dead_code)]
fn eval_is_send() {
    fn send<T: Send>() {}
    send::<Eval>();
}
