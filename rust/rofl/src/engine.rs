//! The evaluator: semi-naive fixpoint, the front, the join, provenance.
//!
//! A port of `src/engine.ts` plus `src/rounds.ts`. `RoundEvaluation` is what
//! `src/api.ts` runs by default (`opts.evaluator ?? 'rounds'`, src/api.ts:181),
//! so it is what the corpus oracle was produced by and what `Mode::Rounds`
//! reproduces here; `Mode::Strata` is the stock path, and it is not decoration
//! — the kernel's own `safety.rofl` sub-evaluation runs under it.

use crate::store::{Heights, Prem};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc as Rc;

use crate::cell::{key_atoms, rank_cmp, KeyAtom, Algebra, iv_bounds, mk_iv, narrow_iv, INT_MAX, INT_MIN, quorum, set_contains, set_elems, widen_iv, AggOp, Class, IvFault, IvFn, KeyCache, Sorted, Step, TagAlg, TagFault, Val, NINF, PINF};
use crate::dense::dense_clauses;
use crate::reflect::*;
use crate::store::{
    Member,
    fact_key, resolved_lit_key, tuple_text, write_arg_list, write_fact_key, CellId, CellOwner, CellValue, Dominators, FactId, FactRec, FxMap, FxSet, LatReg, NewCell,
    NewMember, PremRef, Seal, StagedHead, Store, WitView, Witness, F_BASE, F_FROZEN, F_TICK, LAZY,
};
use crate::term::*;
use crate::wn::{wn_shown, WnKind, WnLine, WnMark};

mod datastrat;
mod pages;
mod idset;
pub use idset::IdSet;
pub mod dist;
mod addition;
pub mod meter;
mod delta;
mod labeled;
mod joinplan;
mod vclosure;
mod alias;
mod view;
mod prov;
mod resume;
mod cost;
pub use cost::HEAP_PEAK;
pub use cost::heap_said_over;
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
pub use cost::{CostState, Hot, PremCost, PremSaid, RuleCost};
use resume::{Cut, CutAt, InFlight, Tail};
pub use addition::{AddDelta, PrepMark};
pub use delta::Delta;
pub use par::Split;

const MAX_DEPTH: usize = 512;
const MAX_ALTERNATIONS: usize = 256;
/// No row wall: the memory the process may use is the wall (f_the_memory_is_the_wall_and_a_wall_says_where_to_narrow).
/// The build of planted faults keeps the rows they were written against (scripts/agg_breaks.ts): a fault that runs away
/// is cut there in a second, not at the memory in an hour.
const BREAK_ROWS: i64 = if cfg!(feature = "breaks") { 500_000 } else { i64::MAX };
/// What a world cut by the disk wall may keep beyond it (the evaluation in flight, its cut): an eighth of the wall,
/// which a question verb leaves free (tests/disk.rs).
pub const CUT_ROOM: i64 = 8;
const POLICY_BUDGET: i64 = 20_000_000;
/// the most descending passes narrowing makes after a widening
const NARROW_PASSES: usize = 4;
/// What stands in a correlation's key for a group variable nothing bound (datastrat.rs).
fn ds_any_name() -> &'static str {
    brk!("ds_any_writable" => "$ds_any"; DS_ANY)
}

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

/// A call answered on demand being unfolded, of a relation that may call
/// itself: its variant key, the negations open when it was made, the answers
/// found so far (the call's arguments under each, its variables renamed
/// canonically, and what proves it), whether a call met again read them, and
/// the first answer a call met again in this pass reads (`demand_linear`).
#[derive(Clone, Default)]
struct DemandCall {
    key: String,
    neg: usize,
    answers: Vec<(Vec<Term>, PremRef)>,
    keys: HashSet<String>,
    read: bool,
    from: usize,
    /// How many answers it had when this pass began, and the fewest a read of it
    /// in this pass saw: in a pass of its set, the next pass's `from` is the
    /// fewest seen, every read having read those before (`began` if none read it).
    began: usize,
    seen: usize,
    linear: bool,
    /// The lowest call below it whose answers it read: none, its own place.
    low: usize,
    /// Every record of an unknown, and the store, as they stood when it was
    /// made (`unknown_marks`): a call that left them as they were is complete.
    marks: Vec<u64>,
    /// The rows its open answers hold, given back when it ends, or when the
    /// table that keeps them goes.
    rows: i64,
}

impl DemandCall {
    /// The answers a read of it reads now, which it records as read.
    fn read_answers(&mut self) -> Vec<(Vec<Term>, PremRef)> {
        self.read = true;
        self.seen = self.seen.min(self.answers.len());
        self.answers[if self.linear { self.from } else { 0 }..].to_vec()
    }

    /// The first answer a read in the next pass of its set reads.
    fn window(&self) -> usize {
        brk!("scc_window_late" => self.answers.len(); if self.seen == usize::MAX { self.began } else { self.seen })
    }
}

/// The state of a call's unfolding (`Eval::unfold`): whether it was pushed, its place
/// on the stack and where the calls kept under it start, the call resolved, the pass,
/// whether it iterates its set, reads every answer in the next pass, goes one by one,
/// and the records of an unknown when this pass of its set began.
struct Unfolding {
    pushed: bool,
    p: usize,
    scc_from: usize,
    lr: Option<Lit>,
    pass: usize,
    scc: bool,
    full: bool,
    old: bool,
    marks: Vec<u64>,
}

/// A CALL OF A STRONGLY CONNECTED SET whose lowest call is still open, kept
/// when it ended: its call (the answers so far), the call itself with its
/// arguments resolved, its rules and depth, to be unfolded again in each pass
/// of the set, and every record of an unknown as it stood when it ended.
#[derive(Clone)]
struct SccMember {
    call: DemandCall,
    lit: Lit,
    rules: Vec<Rc<ERule>>,
    depth: usize,
    at: Vec<u64>,
}

/// THE ANSWERS OF A CALL UNFOLDED TO ITS END, read by a call it covers while
/// the store stands as it was: indexed lazily by each position a covered call
/// binds, an answer open there beside every value.
#[derive(Clone)]
struct DoneTable {
    answers: Vec<(Vec<Term>, PremRef)>,
    by: HashMap<usize, (HashMap<Term, Vec<usize>>, Vec<usize>)>,
    rows: i64,
}

/// The rules a pass fires, by the lower stage's (`engine/stages.rs`).
#[derive(Clone, Default)]
pub(crate) enum StagePass {
    #[default]
    Whole,
    Lower(Rc<FxSet<Sym>>),
    Upper(Rc<FxSet<Sym>>),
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

/// The rules grouped by the strongly connected components of their head
/// relations over the positive premises among them, a component after
/// everything it reads: the order in which each closes before its readers fire.
fn components(rules: &[Rc<ERule>]) -> Vec<Vec<Rc<ERule>>> {
    let heads: HashSet<Sym> = rules.iter().map(|r| r.clause.head.rel).collect();
    let mut dep: HashMap<Sym, Vec<Sym>> = HashMap::new();
    for r in rules {
        let e = dep.entry(r.clause.head.rel).or_default();
        for p in &r.pos_rels {
            if heads.contains(p) && !e.contains(p) {
                e.push(*p);
            }
        }
    }
    let (comp, n_comp) = rel_scc(&dep);
    let mut out: Vec<Vec<Rc<ERule>>> = vec![Vec::new(); n_comp];
    for r in rules {
        out[comp[&r.clause.head.rel]].push(r.clone());
    }
    out.retain(|c| !c.is_empty());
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

/// What one dominance question answered: no; yes, by a rule; a builtin of
/// the body failed for an error, so it is not known; or the body could read
/// something a hole left unknown.
#[derive(Clone)]
enum DomV {
    No,
    Yes(Sym),
    Fault(Sym, Sym),
    Unknown(Unknown, Sym),
}
/// A threshold group under a substitution: its members for certain, how
/// many it could have at most (`None`: not known), and N.
type ThrVerdict = (Subst, HashSet<Vec<Term>>, Option<usize>, usize);

/// ONE DESCENDING PASS over the widened cells (`narrow_descend`): each cell
/// of `frozen` stands at its value and takes no contribution, `fresh` is the
/// join of the contributions its rules make from those values, and `left`
/// the relations of `frozen` that have not closed yet.
#[derive(Clone)]
struct Narrowing {
    frozen: HashMap<LatKey, Term>,
    fresh: HashMap<LatKey, Term>,
    left: HashSet<Sym>,
    /// relations of `frozen` whose recursion met a fault: what a rule would
    /// have contributed past it is unknown, so `fresh` is no enclosure there
    faulted: HashSet<Sym>,
}

/// A builtin that failed for an error in a rule a lattice decides, held until
/// that lattice (`close`) closes: applied then if every fact the failed
/// derivation read still stands, all of them judged before any is applied.
/// `what` is what the failure leaves unknown (the conclusion it was for),
/// `rule` the rule hole it writes.
#[derive(Clone)]
struct LatFault {
    close: Sym,
    what: Option<Unknown>,
    rule: Option<Sym>,
    reason: Sym,
    facts: Vec<FactId>,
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

/// `Eval::root_sets`: every node's component, and each component's roots.
/// The relations on a negative cycle below each relation, memoised
/// (`Eval::negative_cycles`).
struct NegCycles {
    idx: HashMap<Sym, usize>,
    rels: Vec<Sym>,
    succ: Vec<Vec<usize>>,
    comp: Vec<usize>,
    neg: HashSet<usize>,
    memo: HashMap<Sym, Vec<Sym>>,
}

impl NegCycles {
    /// The relations `rel` rests on that lie on a negative cycle, sorted.
    fn of(&mut self, h: &Heap, rel: Sym) -> Vec<Sym> {
        if let Some(v) = self.memo.get(&rel) {
            return v.clone();
        }
        let mut out: Vec<Sym> = Vec::new();
        if let Some(&start) = self.idx.get(&rel) {
            let mut seen = vec![false; self.rels.len()];
            seen[start] = true;
            let mut todo = vec![start];
            while let Some(x) = todo.pop() {
                if self.neg.contains(&self.comp[x]) {
                    out.push(self.rels[x]);
                }
                for &y in &self.succ[x] {
                    if !seen[y] {
                        seen[y] = true;
                        todo.push(y);
                    }
                }
            }
        }
        out.sort_by(|a, b| cmp_js(h.name(*a), h.name(*b)));
        self.memo.insert(rel, out.clone());
        out
    }
}

struct RootSets {
    index: HashMap<Node, usize>,
    nodes: Vec<Node>,
    parents: Vec<Vec<usize>>,
    comp: Vec<usize>,
    sets: Vec<Vec<usize>>,
    text: HashMap<usize, String>,
}

impl RootSets {
    fn has_parents(&self, n: &Node) -> bool {
        self.index.get(n).is_some_and(|&i| !self.parents[i].is_empty())
    }

    /// The root targets `n` rests on, sorted: its parents' roots.
    fn of(&self, n: &Node) -> Vec<Term> {
        let Some(&i) = self.index.get(n) else { return Vec::new() };
        let mut rs: Vec<usize> = self.parents[i].iter().flat_map(|&p| self.sets[self.comp[p]].iter().copied()).collect();
        rs.sort_unstable();
        rs.dedup();
        let mut keyed: Vec<(&str, Term)> = rs
            .into_iter()
            .filter_map(|r| match &self.nodes[r] {
                Node::Hole(t) => Some((self.text[&r].as_str(), *t)),
                Node::Unk(_) => None,
            })
            .collect();
        keyed.sort_by(|a, b| cmp_js(a.0, b.0));
        keyed.dedup_by(|a, b| a.0 == b.0);
        keyed.into_iter().map(|x| x.1).collect()
    }
}

/// A rank over a tuple: each key's direction and the subject asked, or the
/// fault reading it was.
struct RankKey {
    desc: Vec<bool>,
    subject: Result<Vec<KeyAtom>, Sym>,
}

/// A holistic group sealed once and shared (`Eval::hol_shared`): the
/// inner body's fault, or each group's first cell, whose members every later
/// cell of the group shares, and its values sorted, or why they have none.
#[derive(Clone)]
enum HolShared {
    Open(Sym),
    Groups(Rc<[SortedGroup]>),
}

#[derive(Default, Clone)]
struct Assumption {
    recs: HashMap<FKey, FactId>,
    by_rel: HashMap<Sym, Vec<FactId>>,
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

/// The strata of a program, each level's number with its rules.
type Levels = Vec<(i64, Vec<Rc<ERule>>)>;

/// An aggregate's groups, each key with its cell and its sorted members or the reason it has none.
type SortedGroup = (Box<[Term]>, CellId, Result<Sorted, Sym>);

/// A frozen-layer retention policy, owned. `store::KeepFrozen` is the borrowed
/// form the store is handed.
type Retention = Box<dyn Fn(&FactRec, &[Term]) -> bool>;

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
/// The smallest column a spill puts on disk: 64 KiB, or `ROFL_SPILL_MIN` bytes (a test sets it to a page).
pub fn spill_min() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("ROFL_SPILL_MIN").ok().and_then(|v| parse_bytes(&v)).map_or(64 << 10, |n| n.clamp(4096, 1 << 20) as usize))
}
/// The free space a spill leaves on its disk: 1 GiB, or `ROFL_SPILL_RESERVE` bytes.
pub fn spill_reserve() -> u64 {
    static N: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("ROFL_SPILL_RESERVE").ok().and_then(|v| parse_bytes(&v)).map_or(1 << 30, |n| n.max(0) as u64))
}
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
/// What of `MEMORY_USED` is this process's own; the rest is other processes' under the same limit.
pub static MEMORY_OWN: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Whose limit the wall is, said once by the watcher: a cgroup's (a container's), the machine's.
pub static MEMORY_WHOSE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The memory wall said whole: whose limit it is, what this process and the others under it hold, and what to do.
pub fn memory_said() -> String {
    use std::sync::atomic::Ordering::Relaxed;
    let whose = MEMORY_WHOSE.get().map_or("the memory this process may use", |w| w.as_str());
    memory_sentence(whose, MEMORY_USED.load(Relaxed), MEMORY_LIMIT.load(Relaxed), MEMORY_OWN.load(Relaxed))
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
/// The steps every evaluation of the process has taken, told a thousand at a time: what a run's progress line says moved.
pub static STEPS_DONE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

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
    /// The nodes this evaluation is one of (`dist.rs`).
    pub dist: Option<dist::Dist>,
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
    /// Delta-first join plans (`joinplan.rs`), per rule and news position, and
    /// the premise statistics their estimates read.
    plan_trial: bool,
    /// The store's next id when each rule fired whole in `fire_all`: a fact older than that was joined by that firing,
    /// and is not news for the rule in the rounds after (`news_since`).
    seen_at: FxMap<Sym, FactId>,
    /// SEMI-NAIVE EXCLUSION while a rule fires on the news at one plan position: at each earlier plan position whose
    /// relation is news too, the rows that are this round's news there, which that position's own firing reads (a
    /// solution with news at two places is found once, from the first). None at a position: nothing excluded.
    sn: Option<Rc<Vec<Option<Rc<IdSet>>>>>,
    /// The plan position of each body position of the delta plan solving now (`fire_planned`); None: the body is the plan.
    sn_perm: Option<Rc<Vec<usize>>>,
    pub add: AddState,
    pub ds: DsState,
    pub vc: VClosureState,
    /// The rules the aliases read from their sources lower to (engine/alias.rs), not fired: before they are planned,
    /// and planned; each rewritten reader's body as written; why an alias is rows; the dropped columns named so far.
    alias_drules: Vec<DRule>,
    view_drules: Vec<DRule>,
    view_rels: HashSet<Sym>,
    pub view_reason: Vec<String>,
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
    /// While a retraction fires the rules that stage again: whether a second firing reached a staged key
    /// (the evaluation kept the first one, by its schedule).
    staged_watch: Option<bool>,
    /// WHAT A HOLE LEFT UNSTAGED: a conclusion `@next` an unknown reached,
    /// as the unknown it is in the tick it would arrive in, and whether only
    /// plain holes reached it. The boundary writes each as a hole
    /// `$next(Rel, Persp, Tick, Args)` of that tick (`carried_unknowns`), and
    /// that tick's evaluation carries it on as a hole of its own would be.
    staged_unknown: HashMap<Unknown, bool>,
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
    /// The relations `asks` reaches, when it prunes (`asks_cone`); `None` evaluates every rule.
    pub cone: Option<HashSet<Sym>>,
    /// The relations whose rules the cone left out: a question about one is refused (`outside_cone`).
    pub pruned: HashSet<Sym>,
    pub cells: CellState,
    unknown_cone: HashSet<Sym>,
    wfs: WfsState,
    /// Rules that read `shrug` fire above everything else, after the rows
    /// were written once (`shrug_snap`); a row the rest of the evaluation adds
    /// or withdraws that one of them could read is refused at the end.
    shrug_readers: HashSet<Sym>,
    /// What the last whole evaluation held, for the next full pass to keep (`engine/layer.rs`).
    whole: Option<Rc<layer::Whole>>,
    /// What the last whole evaluation left unknown, for the full pass under way to carry on from what it keeps.
    kept_carry: Option<Rc<layer::Carried>>,
    /// the world mesh evaluated, kept for the questions asked of it (`why`, `whynot`), until the next evaluation
    pub held: Option<std::sync::Arc<crate::mesh::held::Held>>,
    /// the ticks mesh is asked to run the world for, and the tick it reached (a tick that stages nothing stops)
    pub mesh_ticks: u32,
    pub mesh_tick_at: u32,
    /// handed to mesh as a world of its own (not the kernel's policy): its walls and mode go with it
    pub mesh_world: bool,
    /// Which rules the pass under way fires, where the plan cuts a book (`engine/stages.rs`).
    stage_pass: StagePass,
    /// The component of relations a pages pass is in, and the one a resumed pass starts from.
    pages_at: usize,
    /// The news of the pages round in flight, as every fact from this id on: a resumed component meets it again
    /// instead of firing whole; None while the component fires whole.
    pages_mark: Option<FactId>,
    pages_mark_from: Option<FactId>,
    pages_from: usize,
    /// What the last staged evaluation took away: the cut books, and the relations concluded below that nothing above reads.
    pub staged_away: Option<(Vec<Sym>, FxSet<Sym>)>,
    /// the pages core handed this pass back: it is evaluated again from the start by the levels
    pages_declined: bool,
    /// what the pages of the pass being evaluated hold (`mem_parts`)
    pages_bytes: usize,
    /// the widest read of the firing the pages core is in, and the body element that read it
    /// what a pages firing read at each premise: the rows, the widest read and the binding there, the partial rows
    /// that asked and those a row met
    pages_reads: Vec<(u64, usize, Option<Subst>, u64, u64)>,
    /// ON SEVERAL NODES: the node and round whose news the firing being solved meets
    news_tag: dist::Tag,
    /// with `news_tag` MULTI, the nodes and rounds whose news the firing was begun for
    news_pending: Vec<dist::Tag>,
    /// the news the firing being solved reads, sent with it from the node that met them
    news_ship: Option<std::sync::Arc<FxMap<u64, Vec<FactId>>>>,
    news_sieves: pages::Sieves,
    /// a firing sent to every node at a step (`pages::HERE`): that step, read here
    news_here: Option<u16>,
    /// ON SEVERAL NODES: the slots of the firings the others sent, which this round goes on with (`dist::Carry`)
    carry_slots: Vec<Option<Term>>,
    /// The relations of the lower stage, for `why` to say a lemma by (`Eval::is_lemma`), with what they were read for.
    lemma_heads: Option<((usize, Vec<Sym>), Rc<FxSet<Sym>>)>,
    /// The texts of the files by the node prefix they name, where a `why` that unfolds its lemmas may be asked
    /// (`Session::why_all`): a lemma's proof is found again by evaluating its file's lower stage.
    pub lower_texts: Option<Rc<HashMap<String, String>>>,
    /// The files those texts are cut from when one is first needed: each a path, or the text it was read into.
    pub lower_sources: Option<Rc<Vec<(String, Option<String>)>>>,
    /// a delta takes out lemmas of files whose lower stage it proved again (`Session::as_staged`)
    pub retaking: bool,
    /// A file thawed (`Eval::thaw`): it holds the books of its file, which the world it was forked from cut; the
    /// records before it read the file.
    thawed: Option<FactId>,
    /// The heads of the whole program's lower stage, where asks prunes it (`Eval::lemma_stage`).
    lower_full: Option<HashSet<(Sym, Option<Sym>)>>,
    /// What a delta under way leaves to the full pass after it: the relations a hole or a shrug may move that the
    /// change reaches (`Eval::hole_world`). No rule concluding one is read by the delta.
    aside: HashSet<Sym>,
    /// Inside `fire_rule`:a builtin that fails for an error there holes the
    /// lattice cell the rule concludes into.
    firing: bool,
    fault_count: u64,
    /// A whynot by file under way: the files, and what each has met (`whynot_files`).
    wn_vols: Option<VolWalk>,
    /// The one file a whynot is asked in (`whynot_in`), by its node prefix.
    wn_only: Option<String>,
    /// A whynot's premises with more matches than it follows, and how many.
    wn_unwalked: HashMap<String, usize>,
    /// Each failure of a whynot's rule, and how many premises follow the one it failed at.
    wn_left: HashMap<String, usize>,
    last_fault: Option<Sym>,
    /// The back-index of the retraction path: fact -> the cells a member of
    /// which cites it (`delta.rs`). None until a retraction asks.
    support_ix: Option<HashMap<FactId, Vec<CellId>>>,
    thr: ThrState,
    memo: DerivedMemo,
    shrug: ShrugRun,
    /// Heights an addition found of facts below the level it had reached, which nothing later in it moves.
    heights_kept: Heights,
    /// THE HEIGHT OF EACH FACT AS RECORDED (the page toy's): a fact holds a firing whose fact premises are all recorded
    /// lower, so a fact that keeps one stands when a retraction reaches it and sends nothing on (`overdelete`). Made
    /// when a world is kept and read with it; a fact put alive since has none (`Store::born`).
    pub heights_rec: Heights,
    /// The news of the premise the written path is matching, by the set they are and the relation (`par::NewsIx`).
    news_ix: Option<(usize, Sym, Rc<par::NewsIx>)>,
    /// The round each relation closes in, for a cell's seals; 0 for input.
    round_of: HashMap<Sym, u32>,
    /// The relations ranked by name and book (`books.rs`).
    books: Books,
    /// Every relation a rule concludes within the tick: one of these with no
    /// round is a table that failed to rank it, never input.
    derived_rels: HashSet<Sym>,
    /// The first builtin that failed with a hole reason (an overflow, a zero
    /// divisor, a string type) since `seal_cells` last cleared it, whether or
    /// not a rule hole was written for it: a member dropped for an error is
    /// not a member that failed to exist.
    fault: Option<Sym>,
    rename_counter: u64,
    /// THE REFERENCE HAS TWO EVALUATORS and picks one per store: a program
    /// with no aggregate construct is src/engine.ts's, explained by src/api.ts;
    /// any other is src/aggeval.ts's (`storeHasAggregates`). This one engine
    /// answers both, and where the two differ — the planner's cross-product
    /// hold, and how `why` and `whynot` write — it follows the one the
    /// reference would have used. Set by `prepare`.
    pub plain: bool,
    cur_front: Front,
    /// WHERE A WALL CAN FALL, for what it leaves unsettled: the rules of the
    /// batch `activate` is firing and how many have fired, and the relations
    /// of the front `propagate` is working through.
    batch: Rc<[Rc<ERule>]>,
    batch_at: usize,
    live_front: Vec<Sym>,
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
    /// The kernel's last whole evaluation, for its profile when a rule asks (`kernel_profile_text`), shared with
    /// `safety_kept` when it settled.
    kernel_eval: Option<Rc<(Vec<Vec<Term>>, Eval)>>,
    /// The kernel's policy as it was handed to another engine, before it evaluated it (its heap lent, as the
    /// kernel's is): what that engine evaluates again, profiled, when the profile is asked.
    kernel_unrun: Option<Rc<Eval>>,
    /// The evaluated safety.rofl world of the last judgement and the rows it was judged over (its heap is this
    /// world's): a program that only adds rows is judged by adding them to it.
    safety_kept: Option<Rc<(Vec<Vec<Term>>, Eval)>>,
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
    /// Under well-founded semantics: whether this alternation leaves out the
    /// rules that read `unknown`, and the undefined atoms of the level below,
    /// fixed as `unknown` rows for the level above.
    skip_cone: bool,
    fixed: Vec<(Sym, Term)>,
    /// Inside a threshold's inner body: a negation that could read what a
    /// hole left out does not admit a member (`thr_verdicts`).
    strict_neg: bool,
    /// THE CARRY OF UNKNOWNS IS WORK LIKE ANY OTHER, charged against the walls
    /// the evaluation started with (`carry_wall`) even where the closes lift
    /// them: a solution the carry extends is a step, an unknown it stores a
    /// row. `carry_broken`: a wall fell inside a carry, so what it would have
    /// reached is not known and no lattice is settled at the cut.
    carry_wall: (i64, i64),
    /// The atoms the alternation left undefined, by relation, while
    /// `paradox_edges` solves over them as over the unknowns.
    undef_atoms: Option<HashMap<Sym, Vec<Unknown>>>,
    /// The `unknown` rows this evaluation's alternating fixpoint wrote: a
    /// paradox each. Any other `unknown` row is a book's own word (`given`).
    written: HashSet<FactId>,
    carry_steps: i64,
    carry_rows: i64,
    carry_broken: bool,

}

impl WfsState {
    /// The lower level's undefined atoms, fixed in the store for the upper
    /// level's rounds (`wfs.fixed`).
    fn refix_unknowns(&mut self, h: &Heap, store: &mut Store, v: &Vocab) {
        for (p, at) in self.fixed.clone() {
            store.add(h, v.unknown, p, &[at], F_TICK);
            self.written.extend(store.get(v.unknown, p, &[at]));
        }
    }
}

/// What an evaluation knows of the cells it sealed and the heights it found: gone with the derived layer (`forget_cells`). Held by `Eval`.
#[derive(Clone, Default)]
struct DerivedMemo {
    /// WHAT AN AGGREGATE LEFT UNDECIDED, per correlation, as its sealing
    /// decided it (`ReachMemo`): read at every firing, never decided again.
    /// `cell_reach` the unknowns each cell sealed a hole under rests on.
    reach_memo: HashMap<datastrat::AggKey, Rc<ReachMemo>>,
    cell_reach: HashMap<CellId, Rc<[Unknown]>>,
    /// The value a group an unknown moves has under each value of its label (`$by`), where the regions told it.
    cell_cond: HashMap<CellId, Term>,
    /// A group decided by regions: the labels its value is the same under every value of, as written.
    cell_decided: HashMap<CellId, String>,
    /// A group whose regions passed the cap: how many there were, by its hole.
    regions_capped: HashMap<Term, i64>,
    agg_memo: HashMap<datastrat::AggKey, Rc<[CellId]>>,
    /// A threshold's cells this evaluation, by `(rule, at, key)`: made when
    /// the threshold is reached, and never asked again — it stays reached.
    thr_cells: HashMap<datastrat::AggKey, CellId>,
    /// Reached and not yet closed, with N: their members are provisional
    /// until what they read is closed (`close_thresholds_below`).
    thr_open: Vec<(CellId, usize)>,
    /// Groups short of N, by `(rule, at, shared values)` (`ThrAcc`).
    thr_acc: HashMap<datastrat::AggKey, ThrAcc>,
    thr_fresh: HashSet<CellId>,
    /// A holistic group read under many percents or subjects, sealed once:
    /// by the correlation less the percent or subject (`hol_share_key`).
    hol_shared: HashMap<datastrat::AggKey, HolShared>,
    height_memo: Heights,
}

/// What the shrug model has noted in one evaluation: set empty when the evaluation begins (`shrug_reset`). Held by `Eval`.
#[derive(Clone, Default)]
struct ShrugRun {
    unknown_strict: Vec<Lit>,
    meta_queue: Vec<(Unknown, Unknown)>,
    meta_late: Option<String>,
    shrug_snap: Option<HashSet<[Term; 3]>>,
    carry_src: Option<Node>,
    /// The cells of each improving cycle a cut holed, in the order they
    /// were holed: a `divergence` shrug's meta.
    cycle_groups: Vec<Vec<Term>>,
    cycle_of: HashMap<Term, usize>,
    /// Each unknown and each inherited hole target with a parent it was
    /// reached from; `carry_src` the parent the carry is working from, for a
    /// hole it writes; `holes_now` the hole rows this evaluation met.
    unk_edges: Vec<(Node, Node)>,
    holes_now: Vec<(Term, Sym)>,
    holes_met: HashSet<(Term, Sym)>,
    last_fault_rule: Option<Sym>,
}

/// The aggregate cells and what their reach left undecided: the correlations opened, the sealing memos. Held by `Eval`.
#[derive(Clone, Default)]
pub struct CellState {
    agg_opened: HashSet<datastrat::AggKey>,
    /// The solutions the aggregate being sealed might have over unknowns
    /// (`agg_possibles`), handed to `seal_cells`.
    agg_reach: Vec<Possible>,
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
            let based = brk!("closure_base_walked" => false; based);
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
    cutting: Option<Box<Cut>>,
    cut_tail: Option<Tail>,
    resume_at: Option<Box<Cut>>,
    round_resume: Option<(Front, usize, usize, Front, Option<InFlight>)>,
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
    row_done: HashSet<Sym>,
    /// The row a `why` asked, on the path of every line below it.
    asked_row: Option<Sym>,
    /// Why a declared closure is not answered from its tree, as the program stands.
    pub vclosure_reason: Vec<String>,
    /// Forests built, and rows read from them, by this engine.
    pub builds: u64,
    pub rows_read: u64,
    /// A delta moved a nearest's rows the way it cannot follow: an addition took one out, a retraction put one in.
    near_moved: bool,
    /// the forests of each nearest a retraction touched, as it found them, and the nodes it touched there
    near_was: HashMap<usize, (Rc<[(Sym, Rc<crate::forest::Forest>)]>, Vec<Term>)>,
    /// the rows of a nearest a delta took out whose citers went with them, and those it put in each reader was fired on
    near_out: crate::store::FxSet<(usize, u64, u64)>,
    near_in: HashMap<(Sym, usize), crate::store::FxSet<(u64, u64)>>,
    /// the rows a reader met taken out in the middle of a level: followed when the level ends, or the delta is given up
    near_owed: crate::store::FxSet<(usize, u64, u64)>,
    /// the forests of a nearest each reader last fired over: what its news are counted against
    reader_forest: HashMap<(Sym, usize), Rc<[(Sym, Rc<crate::forest::Forest>)]>>,
    /// the closures a rule reads under a negation, and each one's forests as a delta found them (None: not built)
    neg_read: HashSet<usize>,
    base: HashMap<usize, Option<Rc<[(Sym, Rc<crate::forest::Forest>)]>>>,
    /// the forests of each nearest and each closure a negation reads as the last evaluation or delta left them
    settled: HashMap<usize, Rc<[(Sym, Rc<crate::forest::Forest>)]>>,
    /// a delta met a closure read under a negation with no forest from before it to count the change against
    unbased: bool,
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
    elems: HashSet<(Sym, u32)>,
    released: HashSet<datastrat::AggKey>,
    done: HashSet<(Sym, u32)>,
    /// A firing a layer of a data-stratified component makes again, that concludes nothing new, is a step (`fire_keys`).
    charge: bool,
    /// The final firing of a data-stratified component concludes nothing the layers did not (`run_data_level`).
    check: bool,
    /// The correlations a layer released, and the element `fire_keys` is firing: an instance two of them release
    /// is fired by the first alone (`ds_gate`).
    layer: HashSet<datastrat::AggKey>,
    firing: Option<(Sym, u32)>,
}

impl DsState {
    /// THE DECLARED STRUCTURES' PROMISES (docs/data-structures.md), judged over
    /// what the evaluation left: a refusal names the place and leaves the world
    /// dirty, never answered.
    pub fn check_promises(&mut self, h: &Heap, store: &Store, threads: usize) -> Result<(), Halt> {
        self.promise_broken = None;
        self.unjudged.clear();
        self.unjudged_trees.clear();
        if (self.functions.is_empty() && self.trees.is_empty()) || brk!("function_tick_unchecked" => store.tick > 0; false) {
            return Ok(());
        }
        crate::structure::check_functions(h, store, &self.functions).and_then(|_| {
            if brk!("tree_check_off" => true; false) || brk!("tree_tick_unchecked" => store.tick > 0; false) {
                return Ok(());
            }
            crate::structure::check_trees(h, store, &self.trees, threads)
        }).map_err(|m| {
            self.promise_broken = Some(m.clone());
            Halt::Strat(m, String::new())
        })
    }

    fn cell_groups(
        &self, h: &Heap, store: &Store,
        rid: Sym,
        a: &Agg,
        plan: &AggPlan,
        corr: &[Term],
        keep: bool,
        reach: &[Possible],
        found: Vec<(Vec<Term>, Vec<Cand>)>,
    ) -> (Vec<Cand>, Vec<(Vec<Term>, Vec<usize>)>, Vec<Term>, Vec<CellId>) {
        let mut cands: Vec<Cand> = Vec::new();
        let mut groups: Vec<(Vec<Term>, Vec<usize>)> = Vec::with_capacity(found.len());
        for (g, cs) in found {
            groups.push((g, (cands.len()..cands.len() + cs.len()).collect()));
            cands.extend(cs);
        }
        let values: Vec<Term> = cands.iter().map(|c| if plan.op == AggOp::Count { Term::int(1) } else { c.proj[0] }).collect();
        if groups.is_empty() && plan.group.is_empty() {
            groups.push((Vec::new(), Vec::new()));
        }
        // A GROUP ONLY AN UNKNOWN COULD MAKE is a group of its own, with no
        // member known: a hole, so what reads it is unknown and not absent.
        let mut fresh: Vec<Vec<Term>> = Vec::new();
        for p in reach.iter().filter(|p| p.exact() && brk!("agg_reach_fresh_off" => false; true)) {
            let g: Vec<Term> = p.pat.iter().flatten().copied().collect();
            if !groups.iter().any(|(k, _)| *k == g) && !fresh.contains(&g) {
                fresh.push(g);
            }
        }
        fresh.sort_by(|x, y| cmp_js(&tuple_text(h, x), &tuple_text(h, y)));
        groups.extend(fresh.into_iter().map(|g| (g, Vec::new())));
        // a group a narrower correlation of the element sealed already is its cell, listed here and not sealed again (`ds_bind`)
        let mut reuse: Vec<CellId> = Vec::new();
        if keep && !plan.group.is_empty() && self.elems.contains(&(rid, a.at)) && brk!("ds_group_resealed" => false; true) {
            let owner = CellOwner::Body { rule: rid, at: a.at };
            let mut key: Vec<Term> = vec![Term::int(0); a.shared.len()];
            for (n, i) in plan.corr.iter().enumerate() {
                key[*i] = corr[n];
            }
            groups.retain(|(g, _)| {
                for (n, i) in plan.group.iter().enumerate() {
                    key[*i] = g[n];
                }
                match store.find_cell(owner, &key, store.tick) {
                    Some(c) => {
                        reuse.push(c);
                        false
                    }
                    None => true,
                }
            });
        }
        (cands, groups, values, reuse)
    }
}

/// The state of an addition or a retraction: what it made new, what it keeps, and its delta join plans. Held by `Eval`.
#[derive(Clone, Default)]
pub struct AddState {
    /// An addition is solving: a builtin may be planned after the premises written before it (it holds no hole,
    /// or the world is evaluated again).
    adding: bool,
    /// The facts an addition made new (`fresh` in the fine path), where it knows them: a promise is checked on them.
    fresh: Option<Vec<FactId>>,
    /// The facts an addition gave a firing while they stood: their heights, and those above them, may be lower now.
    refired: Vec<FactId>,
    /// The relations under an aggregate an addition may ask again by key, through every rule into them: only where one
    /// of their facts stands lower may a cell's heights move, so only theirs are noted in `refired`.
    heights: HashSet<Sym>,
    /// The first id an addition's facts take: a fact below it stood before.
    mark: FactId,
    /// What the overdeletion took out though a firing of it over a cell or a row was not judged (`overdelete`): only
    /// these, and a base fact that lost its firings, are derived again by their rules; the rest comes back by the news.
    retry: crate::store::FxSet<FactId>,
    /// The facts a rule taken out fired (`retract_rules`): each lost a firing, and is judged with what rests on it.
    lost: Vec<FactId>,
    pub delta_ns: u64,
    delta_plans: HashMap<(Sym, usize), joinplan::Slot>,
    delta_stats: HashMap<Vec<u64>, (usize, usize, usize)>,
    /// `Store::probe_groups` by premise shape (relation, book, constant positions, bound positions), with the stamp
    /// it was counted at and the constants missed since: a second miss of a shape counts all its constants.
    delta_groups: HashMap<(Sym, Option<Sym>, Vec<usize>, Vec<usize>), DeltaGroups>,
}

#[derive(Clone, Default)]
struct DeltaGroups {
    stamp: (usize, u64, usize),
    misses: usize,
    counts: Option<crate::store::FxMap<(u64, u64), (usize, usize)>>,
}

/// The threshold cells of one evaluation: reached, still open, and the round their news came in. Held by `Eval`.
#[derive(Clone, Default)]
struct ThrState {
    /// The propagation round, and the cells reached in it: a firing on the
    /// round's news concludes from these and from no older cell.
    round: u64,
    /// Set while a rule fires on news read inside its thresholds.
    focus: Option<Rc<HashMap<(Sym, u32), ThrFocus>>>,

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

impl ProvState {
    /// Retire a derived fact and the `derived_by` rows its firings wrote.
    fn retire_fact(&self, h: &mut Heap, store: &mut Store, v: &Vocab, id: FactId) {
        if !self.no_provenance {
            let mut rules: Vec<Sym> = store.firing_rules(id);
            rules.sort();
            rules.dedup();
            for r in rules {
                self.retire_derived_by(h, store, v, id, r);
            }
        }
        store.retire(id);
    }

    fn retire_derived_by(&self, h: &mut Heap, store: &mut Store, v: &Vocab, id: FactId, rule: Sym) {
        if self.no_provenance {
            return;
        }
        let rec = store.rec(id);
        let (rel, persp) = (rec.rel, rec.persp);
        let args = store.args(id).to_vec();
        let ft = fact_term(&mut *h, v, rel, persp, &args);
        let db = [ft, Term::atom(rule), Term::int(store.tick as i64)];
        if let Some(d) = store.get(v.derived_by, v.kernel_persp, &db) {
            store.retire(d);
        }
    }
}

pub(crate) fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// `items` as indented lines, the first `limit` of them and a count of the rest.
fn capped<'a>(lines: &mut Vec<String>, items: impl ExactSizeIterator<Item = &'a String>, limit: usize, what: &str) {
    let n = items.len();
    lines.extend(items.take(limit).map(|t| format!("    {t}")));
    if n > limit {
        lines.push(format!("    [{} more {what}]", n - limit));
    }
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
    /// Every dominance question an insert asked, by the places of the two
    /// values in their cell's `sub_seen`: the close asks none twice.
    sub_memo: HashMap<LatKey, HashMap<(u32, u32), DomV>>,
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
    /// Each set element's canonical text, the key the join orders by.
    join_keys: KeyCache,
    /// the sets already known canonical: what a cell holds, or a join made (`join_canon_of`)
    join_canonical: HashSet<Term>,
    /// Contributions read from a value since widened that the monotonicity
    /// check has already found answered.
    join_checked: HashSet<FactId>,
    /// Relations holed whole this tick.
    holed_rel: HashSet<Sym>,
    /// Retired since the last settle: facts a better value replaced, and
    /// facts withdrawn for a hole.
    improved: Vec<FactId>,
    dropped: Vec<FactId>,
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
    widened: HashMap<LatKey, Vec<[Term; 4]>>,
    /// Each widened cell with the value its widening closed on, before any
    /// narrowing.
    widened_x: HashMap<LatKey, Term>,
    conflict_marks: HashMap<Term, Vec<Term>>,
    steps: HashMap<LatKey, u64>,
    /// The hole of each widened cell, with the value it closed on (the
    /// enclosure a `widened` shrug's meta names) and its widenings.
    widened_marks: HashMap<Term, (Term, Vec<[Term; 4]>, Vec<[Term; 3]>)>,
    plain_pending: Vec<(Unknown, bool)>,
    plain_undecided: Vec<(Sym, usize, Subst, Term)>,
}

/// What the holes of an evaluation left unknown and what reads it: a fresh one for each pass and each alternation.
#[derive(Clone, Default)]
struct UnknownCarry {
    /// What the holes of this evaluation left unknown, each with what it was
    /// reached from and by which rule (none for a hole's own cell): whynot's
    /// path from a withdrawn cell to the fault behind it.
    unknown: HashMap<Unknown, Option<(Unknown, Sym)>>,
    /// Facts the cascade withdrew since the poison last read them, with the
    /// rules that concluded them.
    withdrawn: Vec<(FactId, Vec<Sym>, Option<(FactId, Sym)>)>,
    /// The unknowns already carried to what reads them, and every unknown by
    /// relation, for the premises that can match one.
    spread: HashSet<Unknown>,
    /// Solutions a negation or a body aggregate could not decide, for it read
    /// something unknown: the rule, the element, the solution so far and
    /// what it read, one or more unknowns any of which leaves the solution
    /// undecided (the rest of the body is solved once for all of them).
    /// What they would conclude is unknown (`poison`).
    undecided: Vec<(Sym, usize, Subst, Rc<[Unknown]>)>,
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
    /// What narrowing found for the widened cells of this evaluation: the
    /// value they closed on, the value narrowed to, and each step
    /// `(before, the join of what the rules contribute from it, after)`.
    narrow_out: HashMap<LatKey, (Term, Term, Vec<[Term; 3]>)>,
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

    /// THE DECLARED WIDENING of a cell improving from `old` to `joined` by
    /// the contribution `c`: its first N improvements are the join; from
    /// then on each end the join moved goes to its infinity (`widen_iv`), so
    /// a cell improves at most twice more, whatever its rules compute. A cell
    /// widened is an over-approximation of its least value: its hole
    /// (`widening_forced`, a `widened` shrug naming the value it closed on)
    /// is decided when its lattice closes, once its recursion has settled on
    /// the widened values.
    fn widened(&mut self, hp: &mut Heap, vo: &Vocab, ck: &LatKey, rid: Sym, old: Term, c: Term, joined: Term) -> Result<Term, Halt> {
        let Some(n) = self.algebra(ck.0).widen else { return Ok(joined) };
        // a contribution from outside the cell's recursion is one of finitely
        // many: it is joined, and counts toward nothing
        if !self.widen_rec.contains(&rid) && brk!("widen_counts_base" => false; true) {
            return Ok(joined);
        }
        let steps = self.pass.steps.entry(ck.clone()).or_default();
        let due = brk!("widen_late" => *steps > n; *steps >= n);
        *steps += 1;
        if brk!("widen_never" => true; !due) {
            return Ok(joined);
        }
        let (Some(o), Some(j)) = (iv_bounds(&*hp, vo, old), iv_bounds(&*hp, vo, joined)) else {
            return Err(off_carrier(AggOp::Hull));
        };
        let w = widen_iv(o, j, self.widen_th.get(&ck.0).map_or(&[][..], |v| &v[..]));
        let wt = mk_iv(&mut *hp, vo, w.0, w.1);
        if wt == joined {
            return Ok(joined);
        }
        let first = !self.pass.widened.contains_key(ck);
        self.pass.widened.entry(ck.clone()).or_default().push([old, c, joined, wt]);
        if first && brk!("widen_unmarked" => false; true) {
            self.pass.pending.push(LatFault { close: ck.0, what: Some(Unknown::Cell(ck.clone())), rule: None, reason: vo.widened_reason, facts: Vec::new() });
        }
        Ok(wt)
    }

    /// Did a rule that fired `x` fault on firing again, from facts that all
    /// stand, with a conclusion in x's relation?
    fn faulted_refire(&self, store: &Store, x: FactId) -> bool {
        if brk!("refire_fault_unexcused" => true; false) {
            return false;
        }
        let rel = store.rec(x).rel;
        let rules: Vec<Sym> = store.firings(x).into_iter().map(|(r, _, _)| r).collect();
        self.pass.pending.iter().any(|f| {
            f.rule.is_some_and(|r| rules.contains(&r))
                && f.what.as_ref().is_some_and(|u| u.rel() == rel)
                && f.facts.iter().all(|g| store.alive(*g))
        })
    }

    /// Is a fault of `rule` pending on the cell `ck` (or on every cell of its
    /// relation), from a firing every fact of which still stands?
    fn fault_stands(&self, store: &Store, rule: Sym, ck: &LatKey) -> bool {
        self.pass.pending.iter().any(|x| {
            x.rule == Some(rule)
                && match &x.what {
                    Some(Unknown::Cell(c)) => c == ck,
                    Some(Unknown::Rel(p)) => *p == ck.0,
                    _ => false,
                }
                && x.facts.iter().all(|f| store.alive(*f))
        })
    }

    /// The contributions of a join cell that still stand.
    fn join_contributions(&self, store: &Store, ck: &LatKey) -> Vec<FactId> {
        self.pass.join_contribs.get(ck).map_or(Vec::new(), |v| v.iter().copied().filter(|f| store.alive(*f)).collect())
    }

    /// A CONFLICT: the cell's dominance is no strict partial order over the
    /// values it was given (a value dominates itself, two dominate each other,
    /// or a value is dominated by one no member of the front dominates), so
    /// which values are its front is not decided. The cell is a hole when its
    /// relation closes, `conflict`, its meta the parties.
    fn sub_conflict(&mut self, h: &mut Heap, ck: &LatKey, cause: &str, parties: Vec<Term>) {
        if brk!("dominance_conflict_ignored" => true; false) {
            return;
        }
        let reason = h.intern(cause);
        let known = self.pass.sub_parties.contains_key(ck);
        let ps = self.pass.sub_parties.entry(ck.clone()).or_default();
        for p in parties {
            if !ps.contains(&p) {
                ps.push(p);
            }
        }
        if !known {
            self.pass.pending.push(LatFault { close: ck.0, what: Some(Unknown::Cell(ck.clone())), rule: None, reason, facts: Vec::new() });
        }
    }

    /// Note a value given to a cell: its place in `sub_seen`, and whether it
    /// is new.
    fn sub_given(&mut self, ck: &LatKey, vals: &[Term]) -> (u32, bool) {
        let sv: SubVal = (ck.clone(), vals.into());
        if let Some(i) = self.pass.sub_seen_set.get(&sv) {
            return (*i, false);
        }
        let seen = self.pass.sub_seen.entry(ck.clone()).or_default();
        let i = seen.len() as u32;
        seen.push(sv.1.clone());
        self.pass.sub_seen_set.insert(sv, i);
        (i, true)
    }

    /// A cell with no value has no history either: a bound it once met says
    /// nothing about a value that is not known.
    fn withdraw_history(&mut self, store: &mut Store, ck: &LatKey) {
        for f in self.pass.history.remove(ck).unwrap_or_default() {
            if self.pass.superseded.remove(&f) {
                store.drop_firings(f);
                self.pass.dropped.push(f);
            }
        }
    }

    /// Does the store hold dominance rules for `rel`?
    fn dominance_rel(&self, rel: Sym) -> bool {
        self.dom_rels.contains(&rel)
    }

    /// A fact as the unknown it is once withdrawn: its lattice cell, or its tuple.
    fn unknown_of(&self, store: &Store, f: FactId) -> Unknown {
        let rec = store.rec(f);
        let args = store.args(f);
        if let Some(l) = self.algebra(rec.rel).join_of {
            return Unknown::Cell((l, rec.persp, args[..args.len() - 1].into()));
        }
        if let Some(k) = self.algebra(rec.rel).keylen(args.len()) {
            Unknown::Cell((rec.rel, rec.persp, args[..k].into()))
        } else {
            Unknown::Tuple(rec.rel, rec.persp, args.into())
        }
    }

    /// `join_canon` of a value, a set remembered: a join is canonical, and a set read from a cell is one a join or
    /// `join_canon` made, so each is sorted and rebuilt once, not at every use.
    fn join_canon_of(&mut self, h: &mut Heap, v: &Vocab, op: AggOp, t: Term) -> Result<Term, Sym> {
        if op != AggOp::Union {
            return op.join_canon(&mut *h, v, &mut self.pass.join_keys, t);
        }
        if self.pass.join_canonical.contains(&t) {
            return Ok(t);
        }
        let c = op.join_canon(&mut *h, v, &mut self.pass.join_keys, t)?;
        self.pass.join_canonical.insert(c);
        Ok(c)
    }

    /// The front of a subsumptive cell: its standing facts, in canonical
    /// order, read from the store (so a world reopened says it too).
    fn sub_front(&self, h: &Heap, store: &mut Store, rel: Sym, persp: Sym, key: &[Term]) -> Vec<FactId> {
        let pos: Vec<usize> = (0..key.len()).collect();
        let arity = self.sub(rel).arity;
        let cands = match store.arg_matches(h, rel, Some(persp), arity, &pos, key) {
            Some(v) => v,
            None => store.rel_persp(h, rel, persp),
        };
        let mut fs: Vec<(String, FactId)> = cands
            .into_iter()
            .filter(|f| store.alive(*f) && store.args(*f)[..key.len()] == *key)
            .map(|f| (store.key(h, f), f))
            .collect();
        fs.sort_by(|a, b| cmp_js(&a.0, &b.0));
        fs.dedup_by_key(|x| x.1);
        fs.into_iter().map(|(_, f)| f).collect()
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
    done_at: (u64, u32),
    /// The calls of `demand_cyclic` relations being unfolded, each with its
    /// answers so far: a call met again reads them, and the first one unfolds
    /// again until they stop growing (`DemandCall`).
    calls: Vec<DemandCall>,
    /// THE CALLS OF AN OPEN STRONGLY CONNECTED SET, kept when they end with their
    /// answers in the order they ended (`SccMember`), `scc_at` finding
    /// one by key: read, not unfolded again, until the set completes together.
    scc: Vec<Option<SccMember>>,
    scc_at: HashMap<String, usize>,
    /// How many calls on the stack iterate one by one: under one, no call is
    /// kept for its set nor read from it.
    demand_old: usize,
    /// How many calls of cyclic relations were unfolded from nothing: a probe.
    pub unfolded: u64,
    /// How many negations are being decided: a call met again under one more
    /// than when it was first made cannot read answers that may still grow.
    neg_level: usize,
    rels: Vec<(Sym, Vec<Rc<ERule>>)>,
    /// The heads of calls answered on demand that an unknown below left
    /// undecided, in the order met: each call up holes its head under those
    /// of the relation it called, as for a fault (`demand_fault`).
    trail: Vec<Unknown>,
    /// A question is being answered (why, whynot): below a call, what a hole
    /// left unknown is read as unknown, as in a firing, and noted in `asked`.
    pub asking: bool,
    /// Firings of a fact are being found again (`firings_again`): a premise reads the store as a question does.
    refinding: bool,
    /// What a question's unfolding read that a hole left unknown.
    asked: Vec<Unknown>,
    /// Each relation of `rels`, and how it is unfolded at a call.
    by_rel: HashMap<Sym, OnDemand>,
    /// The complete calls, by variant key, and the store they stand for.
    done: HashMap<String, DoneTable>,
    /// The rows the tables hold (`DemandCall::rows`).
    done_rows: i64,
    /// The facts a question's unfolding made, taken out when it is answered.
    asked_made: Vec<FactId>,
    /// The rules being unfolded at each depth, beside `heads`.
    rule_ids: Vec<Sym>,
    /// The heads of the calls answered on demand being solved, innermost last.
    heads: Vec<Lit>,
}

impl DemandState {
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
        calls.keys().copied().filter(|r| !twice.iter().any(|t| same(*r, *t)) || brk!("demand_nonlinear_window" => true; false)).collect()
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

    /// Whether a relation of the program is answered on demand, a fact made for each call.
    pub fn answers_on_demand(&self) -> bool {
        !self.rels.is_empty()
    }

    /// WHETHER A CALL THAT READ THE OPEN CALL AT `low` IS KEPT FOR ITS SET: not under a
    /// call iterating one by one, and only while no unknown was recorded since
    /// that call was made (the set would fall back to one by one, its passes lost).
    fn scc_keeps(&self, low: usize, now: &[u64]) -> bool {
        self.demand_old == 0 && (self.calls[low].marks == now || brk!("scc_unit_gone" => true; false))
    }

    /// The facts a question made, out of the store.
    fn forget_asked(&mut self, store: &mut Store) {
        let ids = std::mem::take(&mut self.asked_made);
        store.remove_many(&ids);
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
        t == self.unknown_value
            || match t.kind() {
                TermK::Func(i) => {
                    let n = h.fname(i);
                    n == v.s_unk || n == v.s_by || h.fargs(i).iter().any(|a| self.holds_unknown(h, v, *a))
                }
                _ => false,
            }
    }
}

/// The state of one `why` explanation, put back at each question (`why_rendered`).
#[derive(Clone, Default)]
pub struct WhyState {
    /// `why`'s past premises, the frozen `derived_by` rows by (fact, tick):
    /// built once per explanation.
    past_rows: Option<HashMap<(Term, i64), Vec<Sym>>>,
    /// The `unknown` rows a plain `why` walks, while it walks (`UnkCtx`).
    unk: Option<UnkCtx>,
    /// What this `why` has written out in full, a fact or a cell (`true`): a second
    /// reach is a reference, `[above]`.
    done: HashSet<(bool, u32)>,
    /// Derivation heights, for the firing `why` shows of each fact; put back
    /// at every question, the store being free to change between two.
    heights: Heights,
    /// The cells this `why` has met under each header text (`desc = value`), in
    /// order: a second cell under one header is told apart by `(cell 2)`.
    heads: HashMap<String, Vec<u32>>,
    /// Cell members `cited_past` walked at the last boundary: each cell once.
    pub past_walks: u64,
    /// `derived_by` rows `why` read for past premises since its last call.
    pub scans: u64,
}

impl WhyState {
    /// TWO CELLS CAN WRITE ONE HEADER (a description and a value name neither the
    /// tick it was sealed in nor the rule): the first met under a header is
    /// unmarked, a later one ends its lines `(cell N)`, and a reference to it too.
    fn why_cell_id(&mut self, head: &str, c: CellId) -> String {
        let ids = self.heads.entry(head.to_string()).or_default();
        let at = ids.iter().position(|x| *x == c).unwrap_or_else(|| {
            ids.push(c);
            ids.len() - 1
        });
        if at == 0 || brk!("why_cell_id_off" => true; false) { String::new() } else { format!(" (cell {})", at + 1) }
    }
}

pub struct Outcome {
    pub partial: bool,
    pub staged: usize,
}

/// One member of a threshold: a distinct projection tuple, its text, and
/// every distinct derivation of it — premises in written order — by
/// signature. Its height is the least of theirs, so no one derivation stands
/// for it before the heights are known.
#[derive(Clone)]
struct ThrMember {
    proj: Vec<Term>,
    text: String,
    derivs: Vec<(String, Vec<PremRef>)>,
}

/// A threshold cell's key: the shared values, then N. A cell is one group at
/// one N, so a group reached at one N is never reached at another by it.
fn thr_cell_key(mut shared: Vec<Term>, n: Term) -> Vec<Term> {
    brk!("thr_key_no_n" => { let _ = n; }; shared.push(n));
    shared
}

/// One solution of an aggregate's inner body: its projection (values, then
/// keys), its premises in written order and their signature.
struct Cand {
    proj: Vec<Term>,
    prems: Vec<PremRef>,
    sig: String,
}

fn val_lt(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::Int(x), Val::Int(y)) => x < y,
        (Val::Bool(x), Val::Bool(y)) => !*x && *y,
        _ => false,
    }
}

/// A SOLUTION A BODY AGGREGATE'S INNER BODY MIGHT HAVE over something
/// unknown `u` (docs/aggregates.md, "Precise holes, as built"): the group it
/// would fall in, a position `None` where the unknown leaves it open; its
/// projection, `None` where that is not known; `neg` when it passes an
/// undecided negation, so a member that is known may be out.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Possible {
    pat: Vec<Option<Term>>,
    /// Where `pat` is open and the position is a labeled unknown: that unknown
    /// and the values it is known not to be (`$unk`).
    lab: Vec<Option<(Term, Vec<Term>)>>,
    proj: Option<Vec<Term>>,
    /// The projection as it resolved, a labeled unknown or a value that
    /// depends on one in place (`proj` is `None` then), and whether the
    /// solution exists in every completion (`Possible::sure`).
    sproj: Vec<Term>,
    sure: bool,
    neg: bool,
    u: Unknown,
}

impl Possible {
    fn in_group(&self, g: &[Term]) -> bool {
        self.pat.iter().zip(g).enumerate().all(|(i, (p, t))| match p {
            Some(p) => p == t,
            None => self.lab[i].as_ref().is_none_or(|l| !l.1.contains(t)),
        })
    }
    /// A group a labeled unknown leaves open in one position alone: the
    /// conclusion for a group no sealed group names is that unknown, not one
    /// that matches every group.
    fn labeled_open(&self) -> bool {
        self.pat.iter().filter(|p| p.is_none()).count() == 1 && self.lab.iter().zip(&self.pat).any(|(l, p)| p.is_none() && l.is_some())
    }
    fn exact(&self) -> bool {
        self.pat.iter().all(Option::is_some)
    }
}

/// THE POSSIBLES BY GROUP: those whose group is known, by it, and those a
/// position of which is open, which any group may hold. `at` is a group's
/// own, in the order they were found.
struct PossIndex {
    exact: HashMap<Vec<Term>, Vec<usize>>,
    open: Vec<usize>,
}

impl PossIndex {
    fn of(ps: &[Possible]) -> PossIndex {
        let mut ix = PossIndex { exact: HashMap::new(), open: Vec::new() };
        for (n, p) in ps.iter().enumerate() {
            if p.exact() {
                ix.exact.entry(p.pat.iter().flatten().copied().collect()).or_default().push(n);
            } else {
                ix.open.push(n);
            }
        }
        ix
    }
    fn at<'a>(&self, ps: &'a [Possible], g: &[Term]) -> Vec<&'a Possible> {
        let mut ns: Vec<usize> = self.exact.get(g).cloned().unwrap_or_default();
        ns.extend(self.open.iter().copied().filter(|n| ps[*n].in_group(g)));
        ns.sort_unstable();
        ns.into_iter().map(|n| &ps[n]).collect()
    }
}

/// WHAT A BODY AGGREGATE LEFT UNDECIDED under one correlation, decided once
/// (`reach_memo_of`) and read by every firing (`agg_reach_undecided`): the
/// possibles, each sealed group they change (its cell key) with the unknowns
/// it rests on, and each group pattern a possible no sealed group names
/// could make, with the unknowns that could make it.
struct ReachMemo {
    ps: Rc<[Possible]>,
    groups: Vec<(Box<[Term]>, Rc<[Unknown]>, Option<Term>)>,
    unnamed: Vec<(Vec<Option<Term>>, Vec<Option<Term>>, Rc<[Unknown]>, Option<Term>)>,
}

/// What a round's news touched inside one threshold: the inner positions
/// with news, and the groups under them by correlation. A group `None` is
/// one the positive literals do not bind, and `wild` a correlation they do
/// not: both are solved in full.
struct ThrFocus {
    news: Vec<(usize, IdSet)>,
    by_corr: HashMap<Vec<Term>, Vec<Option<Vec<Term>>>>,
    wild: bool,
}

/// The members a threshold group has so far, while it is short of an N:
/// grown by the round's news (`round` is the last it was grown in), so a
/// group is never solved again in full.
#[derive(Clone)]
struct ThrAcc {
    round: u64,
    members: HashMap<Vec<Term>, ThrMember>,
}

/// What `seal_cells` made: cells in the store, or — for whynot — keys and
/// values that were never stored, or no cell at all because the correlation
/// is a hole (a member left open, a builtin that failed in the inner body).
enum Sealed {
    Kept(Vec<CellId>),
    /// whynot's cells: key, value, and how many members the group had.
    Ephemeral(Vec<(Vec<Term>, CellValue, usize)>),
    Open(Sym),
}

struct AggCtx<'a> {
    rid: Sym,
    a: &'a Agg,
    s: &'a Subst,
    plan: &'a AggPlan,
    corr: &'a [Term],
    reach: &'a [Possible],
    index: &'a PossIndex,
    cands: &'a [Cand],
    values: &'a [Term],
    withdrawn: Sym,
}

struct GroupOrder {
    hs: Vec<u32>,
    order: Vec<usize>,
    rdesc: Vec<bool>,
    katoms: Vec<Result<Vec<KeyAtom>, Sym>>,
}

#[derive(Default)]
struct Unsettled {
    reached: HashMap<usize, Vec<Unknown>>,
    decided: HashMap<usize, String>,
    conds: HashMap<usize, Term>,
    capped: HashMap<usize, i64>,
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
            dist: None,
            space: BREAK_ROWS,
            disk: i64::MAX,
            disk_hit: false,
            memory_hit: false,
            disk_held: 0,
            cur_rule: None,
            cost: CostState::default(),
            scans: Vec::new(),
            add: AddState::default(),
            plan_trial: false,
            seen_at: FxMap::default(),
            sn: None,
            sn_perm: None,
            ds: DsState::default(),
            vc: VClosureState::default(),
            alias_drules: Vec::new(),
            view_drules: Vec::new(),
            view_rels: HashSet::new(),
            view_reason: Vec::new(),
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
            staged_watch: None,
            staged_unknown: HashMap::new(),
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
            wall: WallState::default(),
            cells: CellState::default(),
            unknown_cone: HashSet::new(),
            wfs: WfsState { carry_wall: (budget, BREAK_ROWS), ..Default::default() },
            shrug_readers: HashSet::new(),
            whole: None,
            kept_carry: None,
            held: None,
            mesh_ticks: 0,
            mesh_tick_at: 0,
            mesh_world: false,
            stage_pass: StagePass::Whole,
            pages_at: 0,
            pages_mark: None,
            pages_mark_from: None,
            pages_from: 0,
            staged_away: None,
            pages_declined: false,
            pages_bytes: 0,
            pages_reads: Vec::new(),
            news_tag: dist::Tag::default(),
            news_pending: Vec::new(),
            news_ship: None,
            news_sieves: Vec::new(),
            news_here: None,
            carry_slots: Vec::new(),
            lemma_heads: None,
            lower_texts: None,
            lower_sources: None,
            retaking: false,
            thawed: None,
            lower_full: None,
            aside: HashSet::new(),
            firing: false,
            fault_count: 0,
            wn_vols: None,
            wn_only: None,
            wn_unwalked: HashMap::new(),
            wn_left: HashMap::new(),
            last_fault: None,
            support_ix: None,
            thr: ThrState::default(),
            memo: DerivedMemo::default(),
            shrug: ShrugRun::default(),
            heights_kept: Heights::default(),
            heights_rec: Heights::default(),
            news_ix: None,
            round_of: HashMap::new(),
            books: Books::default(),
            derived_rels: HashSet::new(),
            fault: None,
            rename_counter: 0,
            plain: false,
            cur_front: Front::default(),
            batch: Rc::from(Vec::new()),
            batch_at: 0,
            live_front: Vec::new(),
            assume: None,
            bootstrap,
            answer: RuleAnswer::default(),
            known_answer: known,
            safety_memo: None,
            peeled: None,
            safety_kept: None,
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

    fn fkey(&self, rel: Sym, persp: Sym, args: &[Term]) -> FKey {
        (rel, persp, args.into())
    }
    fn fkey_of(&self, id: FactId) -> FKey {
        let r = self.store.rec(id);
        (r.rel, r.persp, self.store.args(id).into())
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

    /// A lattice cell left unknown, reached by `rule` from the cell `from`, for an engine that evaluates elsewhere.
    pub fn cell_reached(&mut self, cell: (Sym, Sym, &[Term]), from: (Sym, Sym, &[Term]), rule: Sym) {
        let f = Unknown::Cell((from.0, from.1, from.2.into()));
        self.lat.carry.unknown.entry(f.clone()).or_insert(None);
        self.lat.carry.unknown.insert(Unknown::Cell((cell.0, cell.1, cell.2.into())), Some((f, rule)));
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
        self.lat.pass.sub_by_of.entry(by).or_default().push(d.clone());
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
            if op.is_join() && brk!("widening_flag_off" => false; a.widen.is_some()) {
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
    /// subsumptive relation's dominance bodies read; no asks means every rule. The cone is closed under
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
        for f in self.store.rel_persp(&self.h, site, plan) {
            if let Some(rel) = self.store.args(f).first().and_then(|t| t.as_atom()) {
                cone.insert(rel);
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
        let asked_blind = brk!("asks_blind_asked" => &[][..]; &blind[..]);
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
        cone.extend(self.refusal_heads(kept));
        loop {
            let n = cone.len();
            for r in kept {
                let head = r.clause.head.rel;
                if !cone.contains(&head) && !kernel.contains(&head) {
                    continue;
                }
                if head == self.v.explain_request && brk!("asks_explain_rule_unasked" => false; true) {
                    match r.clause.head.args.get(1).map(|t| t.kind()) {
                        Some(TermK::Atom(rel)) => {
                            cone.insert(rel);
                        }
                        Some(TermK::Func(i)) => {
                            cone.insert(self.h.fname(i));
                        }
                        _ => return self.whole_world(r.id, self.v.explain_request),
                    }
                }
                let reads = r.clause.body.iter().filter(|_b| {
                    brk!("asks_negation_cut" => !matches!(_b, BodyElem::Neg(_)); true) && brk!("asks_aggregate_cut" => !matches!(_b, BodyElem::Agg(_)); true)
                });
                for l in reads.flat_map(|b| b.lits_deep()) {
                    cone.insert(l.rel);
                    if l.rel == self.v.derived_by && brk!("asks_derived_by_plain" => false; true) {
                        let named = match l.args.first().map(|t| t.kind()) {
                            Some(TermK::Func(i)) if self.h.fname(i) == self.v.s_fact => self.h.fargs(i).first().and_then(|t| t.as_atom()),
                            _ => None,
                        };
                        match named {
                            Some(rel) => {
                                cone.insert(rel);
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
            .filter(|r| !cone.contains(r) && kept.iter().any(|k| k.clause.head.rel == *r)).map(|r| self.h.name(r)).collect();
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
        let mut out = vec![v.unknown, v.shrug, v.explain_request];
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
                out.push(head);
            }
        }
        if self.mode == Mode::Rounds {
            let lats: Vec<Sym> = self.lat.cell_rels().collect();
            let dom_edges: Vec<(Sym, Sym)> = self.lat.subs().flat_map(|(p, x)| x.reads.iter().map(move |b| (p, *b))).collect();
            let peel = peel_rounds(kept, v, &self.books, &lats, &dom_edges, &HashSet::new());
            if peel.stalled {
                let heads: HashSet<Sym> = kept.iter().map(|r| r.clause.head.rel).collect();
                out.extend(peel.stuck.iter().copied().filter(|s| heads.contains(s)));
            }
        }
        out
    }

    /// THE REFUSAL OF A QUESTION THE CONE CANNOT ANSWER: a relation whose rules it left out, or one the kernel writes
    /// of every rule's evaluation, holds in a world with asks only what the cone's rules made of it.
    pub fn outside_cone(&self, rel: Sym) -> Option<String> {
        self.cone.as_ref()?;
        let v = &self.v;
        let kernel = [v.agg_cell, v.agg_member, v.agg_member_prem, v.agg_sealed, v.lattice_member, v.lattice_member_prem, v.dominated_by, v.shrug, v.unknown, v.hole, v.derived_by];
        if !self.pruned.contains(&rel) && !kernel.contains(&rel) {
            return None;
        }
        let n = self.h.name(rel);
        Some(format!("'{n}' is outside the asked cone: the world runs only the rules its asks reach, so what it holds of '{n}' is not the whole world's; add asks({n}) or drop the asks"))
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
        self.add.delta_plans.clear();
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
        if brk!("demand_closed_refires" => false; true) {
            for r in self.rules.iter_mut() {
                let r = Rc::get_mut(r).expect("a rule shared before the demand grouping");
                r.has_demand_prem = r.pos_rels.iter().any(|x| demand_names.contains(x) && !closed.contains(x));
                brk!("demand_closed_news_unread" => r.trigger_rels.retain(|x| !closed.contains(x)); ());
            }
        }
        // a rule that calls one not closed is planned again, each call after what binds its arguments
        for r in self.rules.iter_mut() {
            if !r.pos_rels.iter().any(|x| open.contains_key(x)) {
                continue;
            }
            let r = Rc::get_mut(r).expect("a rule shared before the demand grouping");
            let plan = plan_body_calling(&self.h, &r.clause, self.plain, &open);
            let np = if brk!("lattice_literal_order" => false; r.lat_close.is_some()) { sink_builtins(&self.h, &self.v, plan) } else { plan };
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
            r.demand_strict = brk!("demand_strict_mono" => false; r.pos_rels.iter().any(|x| strict.contains(x)));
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
        self.lower_full = None;
        if self.cone.is_some() {
            self.note_lower_full(&kept);
        }
        if let Some(cone) = &self.cone {
            let kernel = self.kernel_heads();
            let (runs, out): (Vec<ERule>, Vec<ERule>) = kept.into_iter().partition(|r| cone.contains(&r.clause.head.rel) || kernel.contains(&r.clause.head.rel));
            self.pruned = out.iter().map(|r| r.clause.head.rel).collect();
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
        let plan = if brk!("lattice_literal_order" => false; lat_close.is_some()) { sink_builtins(&self.h, &self.v, plan) } else { plan };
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
        let main = self.v.main;
        // A SUBSUMPTIVE RELATION'S LITERALS carry their arity, as a lattice's
        // do: safety.rofl refuses a rule that writes or reads one at another
        if self.lat.subs().next().is_some() {
            let lit_arity = h.atom("lit_arity");
            let lit_arity = lit_arity.as_atom().unwrap();
            let is_sub = |rel: Sym| self.lat.algebra(rel).sub.is_some();
            for r in rules {
                let rid = Term::atom(r.id);
                let head = &r.clause.head;
                if is_sub(head.rel) {
                    pol.add(&h, lit_arity, main, &[rid, Term::int(0), Term::atom(head.rel), Term::int(head.args.len() as i64)], F_BASE);
                }
                for (i, b) in r.clause.body.iter().enumerate() {
                    if let BodyElem::Pos(l) | BodyElem::Neg(l) = b {
                        if is_sub(l.rel) {
                            pol.add(&h, lit_arity, main, &[rid, Term::int(i as i64 + 1), Term::atom(l.rel), Term::int(l.args.len() as i64)], F_BASE);
                        }
                    }
                }
            }
        }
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
        let kept = match self.safety_kept.take() {
            Some(k) => Self::safety_added(k, &judged, h),
            None => Err(h),
        };
        let (mut sub, res) = match kept {
            Ok(sub) => (sub, Ok(false)),
            Err(h) => {
                let mut sub = Eval::new(h, pol, POLICY_BUDGET, Mode::Strata, true);
                match policy_eval() {
                    Some(f) => {
                        let h = std::mem::take(&mut sub.h);
                        self.kernel_unrun = Some(Rc::new(sub.clone()));
                        // (without the old evaluator the refusal of the policy's world is the program's, said as a
                        // diagnostic: the caller is a library's, not a process mesh may end)
                        #[cfg(not(feature = "old_engine"))]
                        {
                            sub.h = h.clone();
                            match handed(f, sub) {
                                Ok(e) => (e, Ok(false)),
                                Err(halt) => (Eval::new(h, Store::default(), POLICY_BUDGET, Mode::Strata, true), Err(halt)),
                            }
                        }
                        #[cfg(feature = "old_engine")]
                        {
                            sub.h = h;
                            (f(sub), Ok(false))
                        }
                    }
                    None => {
                        let res = sub.run().map(|o| o.partial);
                        (sub, res)
                    }
                }
            }
        };
        let mut h = std::mem::take(&mut sub.h);
        let pol = &mut sub.store;
        let err = match res {
            Ok(false) => None,
            Ok(true) => Some(format!("safety.rofl did not settle: its budget of {POLICY_BUDGET} steps ran out")),
            #[cfg(not(feature = "old_engine"))]
            Err(Halt::Strat(m, _)) => Some(m),
            Err(e) => Some(format!("safety.rofl did not settle: {e:?}")),
        };
        if let Some(e) = &err {
            self.diags.push(e.clone());
        }
        let answer = self.read_answer(&mut h, pol, rules, &lattices);
        self.h = h;
        let sub = Rc::new((judged.clone(), sub));
        self.kernel_eval = Some(sub.clone());
        if err.is_none() && policy_eval().is_none() {
            self.safety_kept = Some(sub);
        }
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
            brk!("dominance_row_unread" => self.v.lattice_decl; self.v.dominance),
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
        for r in rules.iter().filter(|r| brk!("tag_judged_as_written" => false; self.tag_changed.contains(&r.id))) {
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
        for r in rules {
            let rid = Term::atom(r.id);
            let islot = |h: &mut Heap, pol: &mut Store, rid: Term, k: i64, name: Term, ts: &[Term]| {
                let mut vs: Vec<Sym> = Vec::new();
                for t in ts {
                    h.vars_of(*t, &mut vs);
                }
                let mut i = 0i64;
                for var in &vs {
                    i += 1;
                    let vname = h.name(*var).to_string();
                    let vs_t = h.string(&vname);
                    pol.add(
                        h,
                        self.v.premise_var,
                        main,
                        &[rid, Term::int(k), name, Term::int(i), vs_t],
                        F_BASE,
                    );
                }
                pol.add(
                    h,
                    self.v.slot_arity,
                    main,
                    &[rid, Term::int(k), name, Term::int(i)],
                    F_BASE,
                );
            };
            let slot = |h: &mut Heap, pol: &mut Store, k: i64, name: Term, ts: &[Term]| islot(h, pol, rid, k, name, ts);
            let mut head_ts = r.clause.head.args.clone();
            head_ts.push(r.clause.head.persp);
            slot(h, pol, 0, s_head, &head_ts);
            for (i, b) in r.clause.body.iter().enumerate() {
                let k = i as i64 + 1;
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
                        islot(h, pol, inner, 0, s_head, &head);
                        for (j, x) in a.body.iter().enumerate() {
                            let kj = Term::int(j as i64 + 1);
                            let kp = self.v.kernel_persp;
                            pol.add(h, self.v.has_premise, kp, &[inner, kj], F_BASE);
                            let rx = reify_body_elem(h, &self.v, x);
                            pol.add(h, self.v.premise_lit, kp, &[inner, kj, rx], F_BASE);
                            match x {
                                BodyElem::Pos(l) => {
                                    let mut ts = l.args.clone();
                                    ts.push(l.persp);
                                    islot(h, pol, inner, j as i64 + 1, s_pos, &ts);
                                }
                                BodyElem::Bi { l, r: rr, .. } => {
                                    islot(h, pol, inner, j as i64 + 1, s_left, &[*l]);
                                    islot(h, pol, inner, j as i64 + 1, s_right, &[*rr]);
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
            let lit_arity = h.atom("lit_arity");
            let lit_arity = lit_arity.as_atom().unwrap();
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
                    pol.add(h, lit_arity, main, &[rid, Term::int(0), Term::atom(head.rel), Term::int(n as i64)], F_BASE);
                }
                for (i, b) in r.clause.body.iter().enumerate() {
                    let k = i as i64 + 1;
                    match b {
                        BodyElem::Neg(l) => {
                            let mut ts = l.args.clone();
                            ts.push(l.persp);
                            self.seed_slot(h, pol, rid, k, s_neg, &ts);
                            if is_lat(l.rel) {
                                pol.add(h, lit_arity, main, &[rid, Term::int(k), Term::atom(l.rel), Term::int(l.args.len() as i64)], F_BASE);
                            }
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
                            pol.add(h, lit_arity, main, &[rid, Term::int(k), Term::atom(l.rel), Term::int(n as i64)], F_BASE);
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

    /// The kept safety.rofl world brought to `judged` by adding the rows it lacks, where it lacks only rows and the
    /// addition is a delta; else the heap back, for a judgement from the start.
    // the Ok, an Eval, is the larger variant: a boxed heap would shrink nothing
    #[allow(clippy::result_large_err)]
    fn safety_added(kept: Rc<(Vec<Vec<Term>>, Eval)>, judged: &[Vec<Term>], h: Heap) -> Result<Eval, Heap> {
        let (was, _) = &*kept;
        // the last row is the refusals `tag::lower` made, which no row adds to
        let (Some((wt, wrows)), Some((jt, jrows))) = (was.split_last(), judged.split_last()) else { return Err(h) };
        if wt != jt {
            return Err(h);
        }
        let mut added: Vec<&Vec<Term>> = Vec::new();
        let mut i = 0;
        for row in jrows {
            match wrows.get(i) {
                Some(w) if w == row => i += 1,
                Some(w) if w < row => return Err(h),
                _ => added.push(row),
            }
        }
        if i < wrows.len() {
            return Err(h);
        }
        let (_, mut sub) = Rc::try_unwrap(kept).unwrap_or_else(|k| (*k).clone());
        sub.h = h;
        let mark = sub.prep_mark();
        let mut ids = Vec::new();
        for row in added {
            let (Some(rel), Some(persp)) = (row[0].as_atom(), row[1].as_atom()) else { return Err(std::mem::take(&mut sub.h)) };
            let (id, new) = sub.store.put(&sub.h, rel, persp, &row[2..], F_BASE);
            if new {
                ids.push(id);
            }
        }
        // a row the preparation reads (a lattice declared) moves the program, as a load does
        if !sub.reprepare_keeping_trees() {
            return Err(std::mem::take(&mut sub.h));
        }
        let (rules, called, moves) = sub.prep_moves(&mark);
        if !rules.is_empty() || !moves.is_empty() {
            return Err(std::mem::take(&mut sub.h));
        }
        match sub.add_delta(&ids, &[], &called) {
            Ok(_) => Ok(sub),
            Err(_) => Err(std::mem::take(&mut sub.h)),
        }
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

    /// An evaluation, and for a world whose widened cells settled, the
    /// descending pass that narrows them (`narrow_descend`) and the
    /// evaluation again with what it found.
    pub fn run(&mut self) -> Result<Outcome, Halt> {
        // (without the old evaluator a world is evaluated on mesh, as the kernel's policy is, where the binary set it)
        #[cfg(not(feature = "old_engine"))]
        if let Some(f) = policy_eval() {
            // (what mesh handed back before is its answer, not the world's facts: the world is given again without it)
            let derived: Vec<FactId> = self.store.ids_here().filter(|&i| self.store.alive(i) && !self.store.rec(i).base()).collect();
            self.store.remove_many(&derived);
            // (the names stay with the caller, for what it says of a refusal)
            let h = self.h.clone();
            let mut given = std::mem::replace(self, Eval::new(h, Store::default(), 0, Mode::Strata, false));
            given.mesh_world = true;
            *self = handed(f, given)?;
            self.store.dirty = false;
            return Ok(Outcome { partial: self.store.partial_eval, staged: 0 });
        }
        let (kept, again) = self.finished_layer();
        self.kept_carry = self.whole.take().and_then(|w| w.carry.clone());
        self.again = again;
        self.store.kept_layer = kept;
        self.stage_pass = StagePass::Whole;
        self.staged_away = None;
        let out = match self.cut_stage() {
            Some(st) => self.run_staged(st),
            None => self.run_whole(),
        };
        if !self.store.kept_rules.is_empty() {
            let rules = std::mem::take(&mut self.store.kept_rules);
            self.restore_cells_of(Some(&rules));
        }
        self.store.kept_layer.clear();
        self.store.kept_rows.clear();
        self.store.kept_rules.clear();
        self.kept_carry = None;
        if out.as_ref().is_ok_and(|o| !o.partial) {
            self.note_whole();
        }
        out
    }

    fn run_whole(&mut self) -> Result<Outcome, Halt> {
        self.check_wants()?;
        brk!("stale_holes_kept" => (); self.drop_stale_holes());
        self.lat.narrow_out.clear();
        let out = self.run_pass()?;
        if out.partial || self.well_founded || self.lat.pass.widened_x.is_empty() {
            return Ok(out);
        }
        // THE WIDENED RESULT IS AN ANSWER, narrowing only a tighter one: a descent that fails
        // or an evaluation that closes a cell on another value leaves the first pass standing
        match self.run_narrowed() {
            Ok(out) => Ok(out),
            Err(_e) => brk!("descent_fatal" => Err(_e); {
                self.lat.narrowing = None;
                self.lat.narrow_out.clear();
                self.run_pass()
            }),
        }
    }

    fn run_narrowed(&mut self) -> Result<Outcome, Halt> {
        self.narrow_descend()?;
        let out = self.run_pass()?;
        if out.partial {
            return Err(Halt::Budget("budget_exhausted", None));
        }
        for (ck, (x, _, _)) in &self.lat.narrow_out {
            if self.lat.pass.widened_x.get(ck) != Some(x) || brk!("descent_closes_other" => true; false) {
                return Err(Halt::Bug(format!("the widened cell {} closed on another value when evaluated again", self.h.name(ck.0))));
            }
        }
        Ok(out)
    }

    fn run_pass(&mut self) -> Result<Outcome, Halt> {
        #[cfg(not(feature = "old_engine"))]
        return Err(Halt::Bug(OLD_ENGINE_ABSENT.into()));
        // (a file's lower stage proved again in a fork of the world: no rule below the cut reads what the world derived
        // above it, and below it the world holds only lemmas, which are given; nothing is cleared, the world's size)
        if !(self.thawed.is_some() && matches!(self.stage_pass, StagePass::Lower(_))) {
            self.clear_derived();
        }
        self.store.vlisted = false;
        self.vclosure_engage();
        self.clo.closures_engage(&self.store);
        self.shrug_reset();
        self.active.clear();
        self.staged.clear();
        self.staged_alts.clear();
        self.staged_unknown.clear();
        self.steps = 0;
        self.rows = 0;
        self.peak_rows = 0;
        self.disk_hit = false;
        self.memory_hit = false;
        self.disk_held = 0;
        self.demand.done.clear();
        self.demand.done_rows = 0;
        self.wfs.carry_wall = (self.budget, self.space);
        (self.wfs.carry_steps, self.wfs.carry_rows, self.wfs.carry_broken) = (0, 0, false);
        self.wall.cut = None;
        if self.well_founded {
            let partial = match self.run_well_founded() {
                Ok(()) => false,
                Err(Halt::Budget(reason, _)) => {
                    self.wall_hole(reason)?;
                    true
                }
                Err(e) => return Err(e),
            };
            self.write_shrugs(partial)?;
            self.ds.check_promises(&self.h, &self.store, self.par.threads)?;
            self.store.dirty = false;
            self.store.partial_eval = partial;
            self.store.note_eval(self.budget, self.steps, partial);
            return Ok(Outcome {
                partial,
                staged: if partial { 0 } else { self.staged.len() },
            });
        }
        self.forget_cells();
        self.support_ix = None;
        self.fault = None;
        self.derived_rels = self
            .rules
            .iter()
            .filter(|r| r.clause.head.temporal != Temporal::Next)
            .map(|r| r.clause.head.rel)
            .collect();
        self.refuse_tags()?;
        self.refuse_lattices()?;
        self.refuse_aggregates()?;
        // A CELL CARRIED ACROSS A BOUNDARY is read as data in the tick it
        // arrived in, under its own name: a conclusion staged from it cites
        // it there, and its value, seals and members are what that cites.
        if brk!("carried_cells_unreflected" => false; true) {
            let now = self.store.tick;
            for c in 0..self.store.cell_count() as CellId {
                if self.store.cell(c).tick < now {
                    self.reflect_cell(c)?;
                }
            }
            self.cur_front = Front::default();
        }
        // (a pass that keeps a relation keeps its firings, which an index begun empty here would not list: it is built
        // over what stands, and kept by every firing of the pass)
        self.store.track_citers(self.lat.has_cells());
        if self.lat.has_cells() && brk!("citers_begun_beside_kept" => false; !self.store.kept_layer.is_empty()) {
            self.store.index_citers();
        }
        let steps = brk!("widen_steps_carried" => std::mem::take(&mut self.lat.pass.steps); HashMap::new());
        self.lat.pass = LatticePass { steps, plain_pending: self.carried_unknowns(self.store.tick), ..Default::default() };
        self.lat.carry = UnknownCarry::default();
        let carried = self.kept_carry.clone();
        self.carry_kept(carried);
        self.cells.agg_opened.clear();
        self.ds.comps.clear();
        self.ds.elems.clear();
        self.ds.released.clear();
        self.ds.done.clear();
        self.seed_narrowing()?;
        self.run_pass_from()
    }

    /// The pass after its preparation: from the start, or from `resume_at`.
    fn run_pass_from(&mut self) -> Result<Outcome, Halt> {
        self.wall.cutting = Some(Box::default());
        let from = self.wall.resume_at.as_ref().and_then(|c| c.phase);
        let safe_rules: Vec<Rc<ERule>> = self.rules.iter().filter(|r| r.safe && !self.store.kept_layer.contains(&r.clause.head.rel) && self.stage_fires(r)).cloned().collect();
        let readers = self.shrug_readers.clone();
        // a rule into a subsumptive relation whose dominance reads a relation
        // fires once that relation is closed, at its level
        let compared: HashSet<Sym> = self.lat.subs().filter(|(_, x)| !x.reads.is_empty()).map(|(p, _)| p).collect();
        let stratified = |r: &Rc<ERule>| {
            readers.contains(&r.id) || brk!("dominance_rules_early" => false; compared.contains(&r.clause.head.rel) && r.clause.head.temporal != Temporal::Next) || brk!("mono" => r.has_neg || !r.lattice_outer.is_empty(),
                 "lattice_outer_mono" => r.has_neg || r.has_agg;
                 r.has_neg || r.has_agg || !r.lattice_outer.is_empty()) || r.demand_strict
        };
        let mono: Vec<Rc<ERule>> = safe_rules.iter().filter(|r| !stratified(r)).cloned().collect();
        let strat_rules: Vec<Rc<ERule>> = safe_rules.iter().filter(|r| stratified(r)).cloned().collect();

        if from.is_none() && !self.pages_declined {
            if let Some(out) = self.run_pages(&safe_rules, &mono, &strat_rules)? {
                return self.end_pass(out, &strat_rules);
            }
            if self.pages_declined {
                let out = self.run_pass();
                self.pages_declined = false;
                return out;
            }
        }
        let outcome = (|| -> Result<(), Halt> {
            // THE ROUNDS ARE PEELED BEFORE ANYTHING FIRES; THE STOCK
            // EVALUATOR'S TABLE IS READ AFTER PHASE A, which derives it. Read
            // before, it was the table the last evaluation left and
            // `clear_derived` had just emptied, so every negation and every
            // aggregate ran in one final pass (src/engine.ts reads it after
            // the two waves; f_the_rust_stock_evaluator_read_its_table_before_deriving_it).
            let peeled = match self.mode {
                Mode::Rounds => Some(self.peel_levels(&mono, &strat_rules)?),
                Mode::Strata => None,
            };
            let lifted: HashSet<Sym> = peeled.as_ref().map(|p| p.0.clone()).unwrap_or_default();
            let peeled = peeled.map(|p| p.1);
            // Phase A, in the stock evaluator's two waves. Nothing is
            // consulted between them any more, but keeping the split keeps the
            // firing order and with it the canonical witness of every fact —
            // which is exactly what the oracle compares (src/rounds.ts).
            let late = self.answer.late.clone();
            let first: Vec<Rc<ERule>> = mono
                .iter()
                .filter(|r| !late.contains(&r.id) && !lifted.contains(&r.id))
                .cloned()
                .collect();
            let second: Vec<Rc<ERule>> = mono
                .iter()
                .filter(|r| late.contains(&r.id) && !lifted.contains(&r.id))
                .cloned()
                .collect();
            if from.is_none_or(|p| p == 0) {
                self.activate_phase(&first, 0)?;
            }
            if self.mode == Mode::Strata && !strat_rules.is_empty() {
                self.check_unstratified()?;
            }
            if from.is_none_or(|p| p <= 1) {
                self.activate_phase(&second, 1)?;
            }
            let levels = match peeled {
                Some(l) => l,
                None => self.strata_levels(&mono, &strat_rules)?,
            };
            self.run_levels(levels, 2, from)
        })();
        self.end_pass(outcome, &strat_rules)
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
        let lats: Vec<Sym> = self.lat.cell_rels().collect();
        let dom_edges: Vec<(Sym, Sym)> = self.lat.subs().flat_map(|(p, x)| x.reads.iter().map(move |b| (p, *b))).collect();
        self.refresh_books();
        let peel = peel_rounds(&self.rules, &self.v, &self.books, &lats, &dom_edges, &HashSet::new());
        if peel.stalled {
            return Some((peel, lats, dom_edges));
        }
        self.peeled = Some(Rc::new((self.books.clone(), self.books.rounds(&peel.round))));
        None
    }

    /// The rounds of the program peeled: the monotone rules a round above the first that are lifted to their level,
    /// and the levels of the rules that wait for their body to close. A stall is the program's rejection.
    fn peel_levels(&mut self, mono: &[Rc<ERule>], strat_rules: &[Rc<ERule>]) -> Result<(HashSet<Sym>, Levels), Halt> {
        match self.peel_ahead() {
            // A COMPONENT WHOSE ONLY STRICT EDGES ARE AGGREGATES' may be
            // stratified by its data (`datastrat.rs`): ranked as one round
            Some((peel, lats, dom_edges)) => {
                let Some(peel) = self.take_data_components(&peel, &lats, &dom_edges) else { return Err(self.stall_error(&peel)) };
                if peel.stalled {
                    return Err(self.stall_error(&peel));
                }
                self.round_of = self.books.rounds(&peel.round);
            }
            None => {
                let p = self.peeled.clone().expect("the rounds peeled");
                (self.books, self.round_of) = (p.0.clone(), p.1.clone());
            }
        }
        let lifted: Vec<Rc<ERule>> = if self.by_component() {
            mono.iter().filter(|r| r.clause.head.temporal != Temporal::Next && self.round_of.get(&self.books.head(&r.clause.head)).is_some_and(|k| *k > 0)).cloned().collect()
        } else {
            Vec::new()
        };
        let at_level: Vec<Rc<ERule>> = strat_rules.iter().chain(&lifted).cloned().collect();
        let lifted: HashSet<Sym> = lifted.iter().map(|r| r.id).collect();
        let levels = level_split(&at_level, |r| {
            if r.clause.head.temporal == Temporal::Next {
                i64::MAX
            } else {
                self.round_of.get(&self.books.head(&r.clause.head)).map_or(i64::MAX, |k| *k as i64)
            }
        });
        Ok((lifted, levels))
    }

    /// The program's rejection when the rounds stall, named for what it is: an aggregate or a dominance through its
    /// own conclusion, else the cycle or the relations left.
    fn stall_error(&self, peel: &Peel) -> Halt {
        // AN AGGREGATE THROUGH ITS OWN CONCLUSION is named for
        // what it is, before the generic stall.
        let deps = self.rel_deps();
        for (rid, head, inner) in &peel.agg_edges {
            if peel.stuck.contains(head) && peel.stuck.contains(inner) && reaches_in(&deps, *inner, *head) {
                let op = self
                    .rules
                    .iter()
                    .find(|r| r.id == *rid)
                    .and_then(|r| r.clause.body.iter().find_map(|b| match b {
                        BodyElem::Agg(a) if b.lits_deep().iter().any(|l| self.books.lit(l).contains(inner)) => Some(a.op.name()),
                        _ => None,
                    }))
                    .unwrap_or("an aggregate");
                return Halt::reject(format!("{op} in rule {} reads {}, which depends on the rule's own conclusion {}: \
                         an aggregate reads a closed relation; a recursive min/max is a lattice declaration (docs/aggregates.md)",
                        self.h.name(*rid),
                        self.h.name(*inner),
                        self.h.name(*head)
                    ));
            }
        }
        // A DOMINANCE THROUGH ITS OWN RELATION, named for what it is
        let mut subs: Vec<(Sym, Rc<Sub>)> = self.lat.subs().map(|(p, x)| (p, x.clone())).collect();
        subs.sort_by(|a, b| cmp_js(self.h.name(a.0), self.h.name(b.0)));
        for (p, x) in subs {
            if let Some(b) = x.reads.iter().find(|b| peel.stuck.contains(&p) && peel.stuck.contains(*b) && reaches_in(&deps, **b, p)) {
                return Halt::reject(format!("the dominance of {} reads {}, which depends on {} itself: which of two values \
                         dominates is decided from relations closed below it (docs/aggregates.md, \"Subsumption, as built\")",
                        self.h.name(p),
                        self.h.name(*b),
                        self.h.name(p)
                    ));
            }
        }
        let names: Vec<&str> = peel.stuck.iter().map(|s| self.h.name(*s)).collect();
        Halt::reject(match stall_cycle(peel, |s| self.h.name(s)) {
            Some(c) => format!(
                "nothing on the cycle {c} can be settled first: it reads its own \
                 conclusion under a negation (-/->) or an aggregate (-agg->)"
            ),
            None => format!("round {} settled nothing while {} remained", peel.rounds + 1, names.join(", ")),
        })
    }

    /// The levels of the stock evaluator's strata, ranked from the table phase A derived, after the checks that
    /// refuse a program the ranking cannot order.
    fn strata_levels(&mut self, mono: &[Rc<ERule>], strat_rules: &[Rc<ERule>]) -> Result<Levels, Halt> {
        let mut strat = self.read_strata();
        self.rank_counting(&mut strat);
        let table = strat.clone();
        self.rank_unknown_cone(&mut strat);
        brk!("strata_untabled" => (); self.check_agg_strata(&strat, strat_rules)?);
        self.check_lattice_strata(&strat, strat_rules)?;
        brk!("unranked_negation_runs" => (); self.check_unranked_negation(&table, strat_rules, mono)?);
        self.round_of = strat.iter().map(|(k, v)| (*k, (*v).max(0) as u32)).collect();
        Ok(level_split(strat_rules, |r| {
            if r.clause.head.temporal == Temporal::Next {
                i64::MAX
            } else {
                strat.get(&r.clause.head.rel).copied().unwrap_or(i64::MAX)
            }
        }))
    }

    #[cfg_attr(not(feature = "breaks"), allow(unused_variables))]
    fn end_pass(&mut self, outcome: Result<(), Halt>, strat_rules: &[Rc<ERule>]) -> Result<Outcome, Halt> {
        let mut partial = false;
        self.ds.elems.clear();
        self.ds.done.clear();
        match outcome {
            Ok(()) => {}
            Err(Halt::Budget(reason, _)) => {
                // EITHER WALL CUTS THE WHOLE WORLD, and says so as the budget
                // always did: a world hole with the wall's reason, and the
                // evaluation partial, whatever else the cut left.
                partial = brk!("space_uncut_world" => reason == "budget_exhausted"; true);
                if reason != "budget_exhausted" {
                    self.wall.cutting = None;
                }
                if partial {
                    let n = self.store.eval_holes.len();
                    self.wall_hole(reason)?;
                    if let Some(c) = self.wall.cutting.as_mut() {
                        c.hole = self.store.eval_holes.get(n).copied();
                    }
                }
                brk!("agg_seal_at_wall" => {
                    let aggs: Vec<Rc<ERule>> = strat_rules.iter().filter(|r| r.has_agg).cloned().collect();
                    self.with_walls_lifted(|e| e.activate(&aggs))?;
                }; ());
                let why = if reason == "budget_exhausted" { self.v.budget_reason } else { self.v.space_reason };
                if reason == "budget_exhausted" || brk!("lattice_space_uncut" => false; true) {
                    self.lattice_cut(why)?;
                }
                // A QUORUM REACHED BEFORE THE CUT STANDS (its members exist),
                // and is closed over what was derived: canonical, with its
                // heights. The walls are the evaluation's, spent.
                self.with_walls_lifted(|e| e.close_thresholds_below(i64::MAX, false))?;
            }
            Err(e) => return Err(e),
        }
        self.settle_staged();
        self.write_shrugs(partial)?;
        brk!("function_dirty_cleared_first" => self.store.dirty = false; ());
        self.vc.vpublish(&mut self.store);
        self.vsettle_forests();
        // a thawed file's fork held its promises before it read the file and took nothing in since but the file
        match self.thawed.map(|from| (from..self.store.len_ids()).collect::<Vec<_>>()) {
            Some(new) if !cfg!(feature = "breaks") && self.promises_hold_at(&new) => self.ds.promise_broken = None,
            _ => self.ds.check_promises(&self.h, &self.store, self.par.threads)?,
        }
        self.store.dirty = false;
        self.store.partial_eval = partial;
        // EVERY EXIT NOTES, including this one, because the record is what a
        // replay of THIS tick needs and a tick that finished is as replayable
        // as one that did not.
        self.store.note_eval(self.budget, self.steps, partial);
        if partial {
            if let Some(c) = self.wall.cutting.as_mut() {
                (c.facts, c.tick) = (self.store.len_ids() as usize, self.store.tick);
            }
            self.keep_cut();
        }
        self.wall.cutting = None;
        Ok(Outcome {
            partial,
            staged: self.staged.len(),
        })
    }

    /// The levels from phase `ph0` on, each closing what is below it.
    fn run_levels(&mut self, levels: Levels, ph0: usize, from: Option<usize>) -> Result<(), Halt> {
        for (n, (lv, rs)) in levels.iter().cloned().enumerate() {
            let ph = n + ph0;
            if from.is_some_and(|p| p > ph) {
                continue;
            }
            self.vopen_below(lv)?;
            if from != Some(ph) {
                self.close_plain_rules(lv)?;
                self.plain_flush(lv)?;
                self.close_thresholds_below(lv, true)?;
                self.close_lattices_below(lv)?;
            }
            // the rules that own an element a stratification by data took run
            // last at their level, a layer at a time (`datastrat.rs`)
            let (ds, rs): (Vec<Rc<ERule>>, Vec<Rc<ERule>>) = rs.into_iter().partition(|r| self.ds.ds_owner(r));
            if brk!("shrug_snapshot_off" => false; self.shrug.shrug_snap.is_none() && rs.iter().any(|r| self.shrug_readers.contains(&r.id))) {
                // what reads shrug fires after the rest of its level (a
                // rule concluding `@next` shares the last one) and the rows
                let (late, early): (Vec<Rc<ERule>>, Vec<Rc<ERule>>) = rs.iter().cloned().partition(|r| self.shrug_readers.contains(&r.id));
                self.activate(&early)?;
                self.poison_readers(&early)?;
                self.shrug_snapshot()?;
                self.activate(&late)?;
                self.poison_readers(&late)?;
                self.run_data_levels(lv, &ds)?;
                continue;
            }
            self.activate_phase(&rs, ph)?;
            self.poison_readers(&rs)?;
            self.run_data_levels(lv, &ds)?;
        }
        self.vopen_below(i64::MAX)?;
        self.close_plain_rules(i64::MAX)?;
        self.plain_flush(i64::MAX)?;
        // what a lattice's close writes can reach a threshold, and the
        // reverse: the last closes run until neither has work
        loop {
            self.close_thresholds_below(i64::MAX, true)?;
            self.close_lattices_below(i64::MAX)?;
            if self.memo.thr_open.is_empty() {
                break;
            }
        }
        Ok(())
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

    /// THE SHRUG MODEL, set up for one evaluation (docs/aggregates.md,
    /// "Shrugs, as built"). A literal holds, is unentailed, or is a shrug. What
    /// a hole leaves out is a shrug, and so is `unknown(A)` read of it: the
    /// relations that read `unknown` sit above every other (`peel_rounds`), so
    /// each such A is known when they fire, and `unknown(A)` is carried with
    /// it as a shrug of its own (`meta_of`). This replaces the refusal of a
    /// program that read `unknown` in a world a hole reached
    /// (f_unknown_is_read_as_complete_beside_a_hole).
    fn shrug_reset(&mut self) {
        self.wall.spent.set(None);
        // the rows describe one evaluation: none is read before it writes them
        let old = self.store.rel_all(&self.h, self.v.shrug);
        self.store.remove_many(&old);
        self.shrug = ShrugRun::default();
        self.wfs.written.clear();
        let un = self.v.unknown;
        let sh = self.v.shrug;
        // a relation answered on demand whose rules read shrug, directly or
        // through another, unfolds that read into each rule that reads it
        let mut via: HashSet<Sym> = HashSet::from([sh]);
        if brk!("shrug_demand_unread" => false; true) {
            via = readers_cone(via, self.demand.rels.iter().flat_map(|(_, rs)| rs), reads_any);
        }
        self.shrug_readers = self
            .rules
            .iter()
            .filter(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| via.contains(&l.rel)))
            .map(|r| r.id)
            .collect();
        let mut cone: HashSet<Sym> = HashSet::new();
        for r in &self.rules {
            if self.shrug_readers.contains(&r.id) {
                cone.insert(r.clause.head.rel);
            }
            for b in &r.clause.body {
                let strict = match b {
                    BodyElem::Neg(_) => true,
                    BodyElem::Agg(a) => a.op != AggOp::AtLeast,
                    _ => false,
                };
                for l in b.lits_deep() {
                    if l.rel == un {
                        cone.insert(r.clause.head.rel);
                        if strict {
                            self.shrug.unknown_strict.push(l.clone());
                        }
                    }
                }
            }
        }
        self.unk.reads_unknown = self.rules.iter().any(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| l.rel == un));
        if !self.shrug_readers.is_empty() && self.store.add(&self.h, self.v.edb, self.v.main, &[Term::atom(sh)], F_BASE) {
            self.rows += 1;
        }
        // the kernel writes `unknown` under either semantics: its rows, or the
        // shrugs `unknown(A)` read of what a hole left out
        if self.unk.reads_unknown && self.store.add(&self.h, self.v.edb, self.v.main, &[Term::atom(un)], F_BASE) {
            self.rows += 1;
        }
        self.unknown_cone = readers_cone(cone, self.rules.iter(), reads_any);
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

    /// The `unknown(A)` shrugs of what was noted since the last call, noted
    /// and spread as plain unknowns, each reached from its A. One that a strict
    /// reader of `unknown` could read, of a relation that reads `unknown`
    /// itself, arrived after that reader fired: `meta_late`.
    fn take_metas(&mut self, level: &mut Vec<Unknown>) {
        for (m, from) in std::mem::take(&mut self.shrug.meta_queue) {
            if self.shrug.meta_late.is_none() && self.unknown_cone.contains(&from.rel()) {
                let strict = self.shrug.unknown_strict.clone();
                if strict.iter().any(|l| self.unknown_binds(l, &m, &Subst::new()).is_some()) {
                    self.shrug.meta_late = Some(self.unknown_text(&from));
                }
            }
            self.shrug.unk_edges.push((Node::Unk(m.clone()), Node::Unk(from)));
            if self.note_unknown(m.clone(), None) && !self.unknown_holds(&m) {
                self.lat.carry.plain.insert(m.clone());
                if self.lat.carry.spread.insert(m.clone()) {
                    level.push(m);
                }
            }
        }
    }

    fn rule_marker(&mut self, rule: Sym) -> Term {
        self.h.mkf(self.v.s_rule_hole, &[Term::atom(rule)])
    }

    /// `u` is left out by the fault a builtin just met, in the rule it met it in.
    fn fault_edge(&mut self, u: &Unknown) {
        if let Some(r) = self.shrug.last_fault_rule {
            let marker = self.rule_marker(r);
            self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Hole(marker)));
        }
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

    /// THE SHRUG ROWS, `shrug(Target, Reason, Meta)` in `[$kernel]`, written
    /// after every evaluation from what it met (shrug.rofl declares the
    /// reasons and their meta): each hole target, with its cause's reason;
    /// each atom a hole left out, and each `unknown(A)` read of one,
    /// `inherited` from the root targets it was reached from; each atom the
    /// alternating fixpoint left undefined, a `paradox` over the relations
    /// of its negative cycle. `cut`: a wall fell, so the rows are not final
    /// and what moved since the readers fired is the wall's, which its hole
    /// already says; no reader is refused over it.
    fn write_shrugs(&mut self, cut: bool) -> Result<(), Halt> {
        if let Some(what) = self.shrug.meta_late.take().filter(|_| brk!("shrug_meta_late_unrefused" => false; true)) {
            return Err(Halt::Strat(
                format!("program rejected: unknown is read under not or in an aggregate of {what}, which itself reads unknown"),
                "a shrug of a relation that reads unknown arrives after its readers fired; read it positively, or from a world above"
                    .to_string(),
            ));
        }
        let rows = self.shrug_rows()?;
        let snap = self.shrug.shrug_snap.take().filter(|_| !cut || brk!("shrug_late_cut_refused" => true; false));
        if let Some(snap) = snap {
            let readers: Vec<Rc<ERule>> = self.rules.iter().filter(|r| self.shrug_readers.contains(&r.id)).cloned().collect();
            // a row added since the readers fired, and one withdrawn since
            // (a reader's conclusion made its target hold): either way what
            // a reader read is not the final state
            let now: HashSet<[Term; 3]> = rows.iter().copied().collect();
            let mut moved: Vec<[Term; 3]> = rows.iter().filter(|r| !snap.contains(*r)).copied().collect();
            if brk!("shrug_withdrawn_unrefused" => false; true) {
                let mut gone: Vec<[Term; 3]> = snap.iter().filter(|r| !now.contains(*r)).copied().collect();
                gone.sort_by_cached_key(|r| {
                    let mut k = String::new();
                    for t in r {
                        self.h.canon_term(*t, &mut k);
                        k.push('\0');
                    }
                    k
                });
                moved.extend(gone);
            }
            for row in &moved {
                if !brk!("shrug_late_unrefused" => false; true) {
                    continue;
                }
                // a reader could read it: its literal takes the row, and the
                // rest of its body has a solution over the facts and the unknowns
                let mut readable = false;
                for r in &readers {
                    for (i, b) in r.plan.iter().enumerate() {
                        let (BodyElem::Pos(l) | BodyElem::Neg(l)) = b else { continue };
                        if l.rel != self.v.shrug || l.args.len() != 3 {
                            continue;
                        }
                        let mut s0 = Some(Subst::new());
                        for (a, t) in l.args.iter().zip(row.iter()) {
                            s0 = s0.and_then(|s| unify(&self.h, *a, *t, &s));
                        }
                        if let Some(s0) = s0 {
                            if !self.poison_solve(r, i, s0)?.is_empty() {
                                readable = true;
                            }
                        }
                    }
                }
                if readable {
                    let k = self.h.canon(row[0]);
                    let what = if now.contains(row) { "leaves without an answer" } else { "answers after it read the shrug" };
                    return Err(Halt::Strat(
                        format!("program rejected: shrug is read of {k}, which a rule that reads shrug {what}"),
                        "a rule reading shrug fires once the rest is settled; what it changes has no row it could have read"
                            .to_string(),
                    ));
                }
            }
        }
        self.put_shrugs(rows);
        Ok(())
    }

    /// The rows as they stand, written for the rules that read them.
    fn shrug_snapshot(&mut self) -> Result<(), Halt> {
        let rows = self.shrug_rows()?;
        self.shrug.shrug_snap = Some(rows.iter().copied().collect());
        self.put_shrugs(rows);
        Ok(())
    }

    fn put_shrugs(&mut self, rows: Vec<[Term; 3]>) {
        let sh = self.v.shrug;
        let old = self.store.rel_all(&self.h, sh);
        self.store.remove_many(&old);
        if brk!("shrug_rows_off" => true; false) {
            return;
        }
        for args in rows {
            self.store.add(&self.h, sh, self.v.kernel_persp, &args, F_BASE | F_TICK);
        }
    }

    /// A PARADOX IS A ROOT TOO. Under well-founded semantics what a hole left
    /// out can rest on an atom the alternation left undefined as well
    /// (`mix() :- p(), not h(z).`, p a paradox and h(z) a fault's): each
    /// derivation of it over the facts, the unknowns carried and the
    /// undefined atoms names the undefined atoms it reads, an edge from it
    /// to the paradox's target. The carry's walls were paid for the carry;
    /// this reads it once more and is not charged to them.
    fn paradox_edges(&mut self) -> Result<(), Halt> {
        if self.lat.carry.unknown.is_empty() || brk!("shrug_paradox_root_off" => true; false) {
            return Ok(());
        }
        let mut target_of: HashMap<Unknown, Term> = HashMap::new();
        let mut by_rel: HashMap<Sym, Vec<Unknown>> = HashMap::new();
        for id in self.store.rel_all(&self.h, self.v.unknown) {
            let a = self.store.args(id).to_vec();
            if a.len() != 1 || !self.store.alive(id) {
                continue;
            }
            let (rel, args): (Sym, Vec<Term>) = match a[0].kind() {
                TermK::Func(i) => (self.h.fname(i), self.h.fargs(i).to_vec()),
                TermK::Atom(r) => (r, Vec::new()),
                _ => continue,
            };
            let persp = self.store.rec(id).persp;
            let target = if persp == self.v.main { a[0] } else {
                let f = self.h.intern("in");
                self.h.mkf(f, &[Term::atom(persp), a[0]])
            };
            let u = Unknown::Tuple(rel, persp, args.into());
            by_rel.entry(rel).or_default().push(u.clone());
            target_of.insert(u, target);
        }
        if target_of.is_empty() {
            return Ok(());
        }
        let mut carried: Vec<(String, Unknown)> = self
            .lat.carry.unknown
            .keys()
            .filter(|u| matches!(u, Unknown::Tuple(..)) && u.rel() != self.v.unknown && !self.unknown_holds(u))
            .map(|u| (self.unknown_text(u), u.clone()))
            .collect();
        carried.sort_by(|a, b| cmp_js(&a.0, &b.0));
        let saved = (self.wfs.carry_steps, self.wfs.carry_rows, self.wfs.carry_wall);
        self.wfs.carry_wall = (i64::MAX, i64::MAX);
        self.wfs.undef_atoms = Some(by_rel);
        let rules = self.rules.clone();
        let r = (|| -> Result<(), Halt> {
            for (_, u) in carried {
                for r in rules.iter().filter(|r| r.safe && r.clause.head.rel == u.rel() && r.clause.head.temporal != Temporal::Next) {
                    let Some(s0) = self.unknown_binds(&r.clause.head, &u, &Subst::new()) else { continue };
                    for sol in self.poison_solve(r, usize::MAX, s0)? {
                        for b in &r.plan {
                            let (BodyElem::Pos(l) | BodyElem::Neg(l)) = b else { continue };
                            let lu = self.lit_unknown(l, &sol);
                            if let Some(t) = target_of.get(&lu) {
                                self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Hole(*t)));
                            }
                        }
                    }
                }
            }
            Ok(())
        })();
        self.wfs.undef_atoms = None;
        (self.wfs.carry_steps, self.wfs.carry_rows, self.wfs.carry_wall) = saved;
        r
    }

    /// Does `l` under `s` read an atom the alternation left undefined, while
    /// `paradox_edges` solves over them?
    fn reads_undefined(&mut self, l: &Lit, s: &Subst) -> bool {
        if self.wfs.undef_atoms.as_ref().is_none_or(|m| !m.contains_key(&l.rel)) || brk!("shrug_paradox_neg_off" => true; false) {
            return false;
        }
        let lu = self.lit_unknown(l, s);
        self.wfs.undef_atoms.as_ref().is_some_and(|m| m[&l.rel].contains(&lu))
    }

    /// The shrug rows of what this evaluation met so far.
    fn shrug_rows(&mut self) -> Result<Vec<[Term; 3]>, Halt> {
        let edges0 = self.shrug.unk_edges.len();
        let r = self.paradox_edges();
        let rs = self.root_sets();
        self.shrug.unk_edges.truncate(edges0);
        r?;
        let mut rows: Vec<[Term; 3]> = Vec::new();
        let inherited = self.h.atom("inherited");
        let mut seen_holes: HashSet<(Term, Sym)> = HashSet::new();
        let mut holes: Vec<(Term, Sym)> = self.shrug.holes_now.iter().copied().filter(|x| seen_holes.insert(*x)).collect();
        // what lives elsewhere is a shrug for as long as its hole stands: a
        // volume cooled to disk is no evaluation's, and every one's
        for f in self.store.rel_persp(&self.h, self.v.hole, self.v.kernel_persp) {
            let a = self.store.args(f);
            let Some(c) = a[1].as_atom() else { continue };
            if crate::shrug::reason_of(self.h.name(c)) == Some("federation") && brk!("shrug_standing_off" => false; true) && seen_holes.insert((a[0], c)) {
                holes.push((a[0], c));
            }
        }
        for (target, cause) in holes {
            let cname = self.h.name(cause).to_string();
            let Some(reason) = crate::shrug::reason_of(&cname) else {
                return Err(Halt::Bug(format!("the hole cause {cname} is not declared in shrug.rofl")));
            };
            let meta = self.hole_meta(&rs, target, cause, reason, &cname)?;
            let r = self.h.atom(reason);
            rows.push([target, r, meta]);
        }
        let mut unks: Vec<(String, Unknown)> = self
            .lat.carry.unknown
            .keys()
            .filter(|u| !self.unknown_holds(u))
            .map(|u| (self.unknown_text(u), u.clone()))
            .collect();
        unks.sort_by(|a, b| cmp_js(&a.0, &b.0));
        for (_, u) in unks {
            let target = self.shrug_target(&u);
            let meta = self.roots_meta(&rs, &Node::Unk(u));
            rows.push([target, inherited, meta]);
        }
        self.undefined_atom_rows(&mut rows);
        // an atom the world below left undefined is a paradox here, and one a
        // book states is not known is the book's: neither is something a
        // hole left out
        let (paradox, given) = (self.h.atom("paradox"), self.h.atom("given"));
        let undefined: HashSet<Term> = rows.iter().filter(|r| r[1] == paradox || r[1] == given).map(|r| r[0]).collect();
        let mut seen: HashSet<[Term; 3]> = HashSet::new();
        rows.retain(|r| seen.insert(*r) && !(r[1] == inherited && undefined.contains(&r[0])));
        Ok(rows)
    }

    /// The targets a node rests on: every hole target it reaches back to that nothing reached (`root_sets`).
    fn roots_meta(&mut self, rs: &RootSets, n: &Node) -> Term {
        let ts: Vec<Term> = rs.of(n);
        let l = self.h.list(&ts);
        let f = self.h.intern("from");
        self.h.mkf(f, &[l])
    }

    /// What a hole of `reason` (its cause the atom `cname`) says of why: the third column of its shrug row.
    fn hole_meta(&mut self, rs: &RootSets, target: Term, cause: Sym, reason: &str, cname: &str) -> Result<Term, Halt> {
        Ok(match reason {
            "inherited" => {
                let node = Node::Hole(target);
                let (next, below) = (self.h.intern("$next"), self.h.intern("$below"));
                match target.kind() {
                    TermK::Func(i) if self.h.fname(i) == next && !rs.has_parents(&node) => {
                        let t = self.h.fargs(i)[2].as_int().unwrap_or(0);
                        let f = self.h.intern("earlier");
                        self.h.mkf(f, &[Term::int(t - 1)])
                    }
                    TermK::Func(i) if self.h.fname(i) == below => self.h.atom("below"),
                    _ => self.roots_meta(rs, &node),
                }
            }
            "cut" => self.h.atom(cname),
            "budget" if cname == "regions_capped" => {
                let n = self.memo.regions_capped.get(&target).copied().unwrap_or(0);
                let (f, k) = (self.h.intern("spent"), self.h.atom("regions"));
                self.h.mkf(f, &[k, Term::int(n), Term::int(labeled::LABEL_REGIONS)])
            }
            "budget" => {
                let (kind, spent, limit) = self.wall.spent.get().unwrap_or(if cname == "space_exhausted" {
                    ("rows", self.space.saturating_add(1), self.space)
                } else if cname == "disk_exhausted" {
                    ("bytes", self.disk.saturating_add(1), self.disk)
                } else {
                    ("steps", self.budget.saturating_add(1), self.budget)
                });
                let (f, k) = (self.h.intern("spent"), self.h.atom(kind));
                self.h.mkf(f, &[k, Term::int(spent), Term::int(limit.min(i64::MAX >> 4))])
            }
            "divergence" => {
                // the cells of its own improving cycle
                let same: Vec<Term> = match self.shrug.cycle_of.get(&target) {
                    Some(&g) => self.shrug.cycle_groups[g].clone(),
                    None => vec![target],
                };
                let l = self.h.list(&same);
                let f = self.h.intern("cycle");
                self.h.mkf(f, &[l])
            }
            "widened" => {
                // the value the cell closed on: its least value lies within it
                let val = match self.lat.pass.widened_marks.get(&target) {
                    Some((v, _, _)) => brk!("widen_meta_first" => self.lat.pass.widened_marks[&target].1.first().map_or(*v, |w| w[3]); *v),
                    None => return Err(Halt::Bug(format!("the widened hole {} kept no value", self.shown(target)))),
                };
                let f = self.h.intern("within");
                self.h.mkf(f, &[val])
            }
            "conflict" => {
                // the values whose dominance is no order, in canonical order
                let Some(mut ps) = self.lat.pass.conflict_marks.get(&target).cloned() else {
                    return Err(Halt::Bug(format!("the conflict hole {} kept no parties", self.shown(target))));
                };
                ps.sort_by_key(|t| self.shown(*t));
                ps.dedup();
                let l = self.h.list(&ps);
                let f = self.h.intern("parties");
                brk!("shrug_conflict_parties_off" => Term::atom(cause); self.h.mkf(f, &[l]))
            }
            "federation" => {
                let arg = match target.kind() {
                    TermK::Func(i) if !self.h.fargs(i).is_empty() => self.h.fargs(i)[0],
                    _ => target,
                };
                let f = self.h.intern("at");
                self.h.mkf(f, &[arg])
            }
            _ => Term::atom(cause),
        })
    }

    /// The alternating fixpoint's undefined atoms: a paradox over the relations its negative cycle runs through, or
    /// the word of the book that states or concludes the atom.
    fn undefined_atom_rows(&mut self, rows: &mut Vec<[Term; 3]>) {
        let un = self.v.unknown;
        let undefined = self.store.rel_all(&self.h, un);
        if !undefined.is_empty() {
            let mut neg_cycles: Option<NegCycles> = None;
            let mut fed_below: Option<HashSet<Term>> = None;
            let paradox = self.h.atom("paradox");
            for id in undefined {
                let a = self.store.args(id).to_vec();
                if a.len() != 1 || !self.store.alive(id) {
                    continue;
                }
                let persp = self.store.rec(id).persp;
                let rel = match a[0].kind() {
                    TermK::Func(i) => self.h.fname(i),
                    TermK::Atom(r) => r,
                    _ => continue,
                };
                let target = if persp == self.v.main { a[0] } else {
                    let f = self.h.intern("in");
                    self.h.mkf(f, &[Term::atom(persp), a[0]])
                };
                // fed from a world below, it rests on that world's cycles,
                // which its own rows name: `below`
                let fed = self.store.rec(id).base() && {
                    let ft = crate::reflect::fact_term(&mut self.h, &self.v, un, persp, &a);
                    fed_below.get_or_insert_with(|| self.asserted_below()).contains(&ft)
                };
                // asserted or concluded by a book of its own, and no
                // alternation left it undefined: the book's word, not a paradox
                let wfs = brk!("shrug_given_wfs_unread" => false; self.wfs.written.contains(&id));
                let mine = brk!("shrug_given_base_only" => self.store.rec(id).base(); true);
                if !fed && !wfs && mine && brk!("shrug_given_off" => false; true) {
                    let how = if self.store.rec(id).base() { "stated" } else { "concluded" };
                    let (given, how) = (self.h.atom("given"), self.h.atom(how));
                    rows.push([target, given, how]);
                    continue;
                }
                let meta = if fed && brk!("below_paradox_meta_off" => false; true) {
                    self.h.atom("below")
                } else {
                    let cyc: Vec<Term> = neg_cycles.get_or_insert_with(|| self.negative_cycles()).of(&self.h, rel).into_iter().map(Term::atom).collect();
                    let l = self.h.list(&cyc);
                    let f = self.h.intern("cycle");
                    self.h.mkf(f, &[l])
                };
                rows.push([target, paradox, meta]);
            }
        }
    }

    /// THE ROOTS OF EVERY NODE AT ONCE: the carry's edges, child to parent,
    /// condensed into their strongly connected components (a recursion over
    /// unknowns is a cycle), each component's roots the union of its
    /// parents' outside it, a hole target nothing reached its own. Linear in
    /// the edges and the roots, where a walk per node was quadratic in a
    /// carry wider than its facts.
    fn root_sets(&self) -> RootSets {
        let mut index: HashMap<Node, usize> = HashMap::new();
        let mut nodes: Vec<Node> = Vec::new();
        let mut parents: Vec<Vec<usize>> = Vec::new();
        let mut id = |n: &Node, nodes: &mut Vec<Node>, parents: &mut Vec<Vec<usize>>| -> usize {
            *index.entry(n.clone()).or_insert_with(|| {
                nodes.push(n.clone());
                parents.push(Vec::new());
                nodes.len() - 1
            })
        };
        for (c, p) in &self.shrug.unk_edges {
            let (ci, pi) = (id(c, &mut nodes, &mut parents), id(p, &mut nodes, &mut parents));
            parents[ci].push(pi);
        }
        // a component is emitted after every one it reaches (`tarjan`), so a
        // parent's roots are known before its children's
        let comp = tarjan(&parents);
        let ncomp = comp.iter().copied().max().map_or(0, |c| c + 1);
        let begun: HashSet<Term> = self.shrug.holes_now.iter().filter(|(_, c)| self.h.name(*c) != "support_withdrawn").map(|(t, _)| *t).collect();
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); ncomp];
        for (v, c) in comp.iter().enumerate() {
            members[*c].push(v);
        }
        let mut sets: Vec<Vec<usize>> = Vec::with_capacity(ncomp);
        for (c, ms) in members.iter().enumerate() {
            let mut roots: Vec<usize> = Vec::new();
            if ms.len() == 1 && parents[ms[0]].is_empty() {
                if matches!(nodes[ms[0]], Node::Hole(_)) {
                    roots.push(ms[0]);
                }
            } else {
                for &m in ms {
                    for &q in &parents[m] {
                        if comp[q] != c {
                            roots.extend(sets[comp[q]].iter().copied());
                        }
                    }
                }
                roots.sort_unstable();
                roots.dedup();
                // a cycle nothing outside reached is self-supporting: its roots are the holes that
                // began it (a fault), or failing those every hole it holds
                if roots.is_empty() && brk!("roots_of_cycle_off" => false; true) {
                    let holes: Vec<usize> = ms.iter().copied().filter(|&m| matches!(nodes[m], Node::Hole(_))).collect();
                    let began: Vec<usize> = holes.iter().copied().filter(|&m| matches!(&nodes[m], Node::Hole(t) if begun.contains(t))).collect();
                    roots = if began.is_empty() { holes } else { began };
                }
            }
            sets.push(roots);
        }
        let text: HashMap<usize, String> = sets
            .iter()
            .flatten()
            .map(|&r| {
                let mut k = String::new();
                if let Node::Hole(t) = &nodes[r] {
                    self.h.canon_term(*t, &mut k);
                }
                (r, k)
            })
            .collect();
        RootSets { index, nodes, parents, comp, sets, text }
    }

    /// An unknown as the target of its shrug row: the atom, in `in(Book,
    /// Atom)` when its book is not main, `every(Rel)` for every tuple of a
    /// relation; a position not known holds the unknown value.
    fn shrug_target(&mut self, u: &Unknown) -> Term {
        let (rel, p, args): (Sym, Sym, Vec<Term>) = match u {
            Unknown::Tuple(rel, p, args) => (*rel, *p, args.to_vec()),
            Unknown::Cell((rel, p, key)) => {
                // every value after the key is the one not known
                let n = self.lat.algebra(*rel).cell.map_or(key.len() + 1, |x| x.0);
                let mut a = key.to_vec();
                a.resize(n.max(key.len() + 1), self.unk.unknown_value);
                (*rel, *p, a)
            }
            Unknown::Rel(rel) => {
                let f = self.h.intern("every");
                return self.h.mkf(f, &[Term::atom(*rel)]);
            }
        };
        let at = atom_term(&mut self.h, rel, &args);
        if p == self.v.main {
            at
        } else {
            let f = self.h.intern("in");
            self.h.mkf(f, &[Term::atom(p), at])
        }
    }

    /// The facts the world below fed this one (`Session::feed_below`), as
    /// `asserted_by` names them.
    fn asserted_below(&mut self) -> HashSet<Term> {
        let below = self.h.atom("below");
        let mut out: HashSet<Term> = self
            .store
            .rel_persp(&self.h, self.v.asserted_by, self.v.kernel_persp)
            .into_iter()
            .map(|f| self.store.args(f))
            .filter(|a| a.len() == 3 && a[1] == below)
            .map(|a| a[0])
            .collect();
        let noted: Vec<FactId> = self.pending_assert.iter().filter(|n| Term::atom(n.1) == below && self.store.alive(n.0)).map(|n| n.0).collect();
        for id in noted {
            let (rec, args) = (self.store.rec(id), self.store.args(id).to_vec());
            out.insert(fact_term(&mut self.h, &self.v, rec.rel, rec.persp, &args));
        }
        out
    }

    /// THE NEGATIVE CYCLES of the rules' dependency graph, once per
    /// evaluation's rows: the graph condensed (`tarjan`), and the components
    /// with a negative edge inside them (a negation, or an aggregate's body
    /// read strictly), the only cycles an undefined atom can rest on.
    fn negative_cycles(&self) -> NegCycles {
        let mut idx: HashMap<Sym, usize> = HashMap::new();
        let mut rels: Vec<Sym> = Vec::new();
        let mut succ: Vec<Vec<usize>> = Vec::new();
        let mut neg: Vec<(usize, usize)> = Vec::new();
        let mut id = |r: Sym, rels: &mut Vec<Sym>, succ: &mut Vec<Vec<usize>>| -> usize {
            *idx.entry(r).or_insert_with(|| {
                rels.push(r);
                succ.push(Vec::new());
                rels.len() - 1
            })
        };
        for r in &self.rules {
            let h = id(r.clause.head.rel, &mut rels, &mut succ);
            for b in &r.clause.body {
                let (lits, strict): (Vec<(&Lit, bool)>, bool) = match b {
                    BodyElem::Pos(l) => (vec![(l, false)], false),
                    BodyElem::Neg(l) => (vec![(l, true)], true),
                    BodyElem::Bi { .. } => continue,
                    BodyElem::Agg(a) => {
                        let strict = a.op != AggOp::AtLeast;
                        let ls = a.body.iter().flat_map(|e| {
                            let n = matches!(e, BodyElem::Neg(_));
                            e.lits_deep().into_iter().map(move |l| (l, n))
                        });
                        (ls.collect(), strict)
                    }
                };
                for (l, n) in lits {
                    let t = id(l.rel, &mut rels, &mut succ);
                    succ[h].push(t);
                    if brk!("shrug_paradox_any_cycle" => true; n || strict) {
                        neg.push((h, t));
                    }
                }
            }
        }
        let comp = tarjan(&succ);
        let mut negc: HashSet<usize> = HashSet::new();
        for (h, t) in neg {
            if comp[h] == comp[t] {
                negc.insert(comp[h]);
            }
        }
        NegCycles { idx, rels, succ, comp, neg: negc, memo: HashMap::new() }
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

    fn clear_derived(&mut self) {
        self.store.kept_rows = self.kept_rows();
        let kept = &self.store.kept_layer;
        let notes: Vec<(FactId, Sym, u32)> = self.prov.pending.take().into_iter().filter(|n| !kept.is_empty() && self.store.alive(n.0) && kept.contains(&self.store.rec(n.0).rel)).collect();
        for n in notes {
            self.prov.pending.push(n);
        }
        let (h, v) = (&self.h, &self.v);
        self.store.clear_derived(Some(&|r: &FactRec, a: &[Term]| provenance_row(h, v, r, a)));
    }

    /// `Rofl.frozenRetention` (src/api.ts:1024). The predicate `advance_tick`
    /// prunes the frozen layer with, or none when nothing is to be dropped.
    ///
    /// TWO GATES, AND BOTH MUST OPEN: `retain_ticks` unset keeps everything,
    /// and a program whose rules READ `derived_by` keeps everything regardless
    /// of the setting — it can observe its own completed-tick provenance from
    /// inside, so pruning would change a derivable fact rather than evict a
    /// cache. The predicate deciding the second gate is the evaluator's own,
    /// the same one that turns derived-relation reuse off.
    ///
    /// The clock is read HERE, before `advance_tick` increments it, so keeping
    /// the last n completed ticks is `T >= tick + 1 - n`.
    ///
    /// A THIRD GATE, PER ROW: a `derived_by` row of a fact read in a past tick
    /// by something that crosses this boundary is kept whatever its age —
    /// a member of a cell a surviving firing cites, sealed at T, or a premise
    /// of a carried lattice value, staged at T (`cited_past`). `why` names a
    /// past premise by those rows (`render_past`), so pruning one would leave
    /// a live cell citing a fact nothing says anything about.
    fn frozen_retention(&mut self, staged: &[(String, StagedFact)]) -> Option<Retention> {
        let n = self.retain_ticks?;
        if self.answer.reads_provenance {
            return None;
        }
        let oldest = self.store.tick as i64 + 1 - n as i64;
        let db = self.v.derived_by;
        let cited = brk!("retain_prunes_cited" => HashSet::new(); self.cited_past(staged));
        Some(Box::new(move |rec: &FactRec, args: &[Term]| {
            if rec.rel != db {
                return true;
            }
            match args.get(2).and_then(|t| t.as_int()) {
                Some(t) => t >= oldest || cited.contains(&(args[0], t)),
                None => true,
            }
        }))
    }

    /// The facts, each with the tick it was read in, that something crossing
    /// the boundary being made cites from a past tick: every firing that
    /// survives it (a staged fact's own, a record that is not tick-scoped;
    /// a fact staged again keeps none of its old ones) is read for the cells
    /// it cites, each cell once, and, on a carried lattice value, for the
    /// facts it read.
    fn cited_past(&mut self, staged: &[(String, StagedFact)]) -> HashSet<(Term, i64)> {
        let now = self.store.tick;
        let mut firings: Vec<(Sym, Sym, u32, Vec<PremRef>)> = staged.iter().map(|(_, f)| (f.rel, f.rule, now + 1, f.prems.clone())).collect();
        let owners: Vec<FactId> = self.store.all_facts().into_iter().filter(|&id| self.store.alive(id) && !self.store.rec(id).tick_scope()).collect();
        for id in owners {
            let rel = self.store.rec(id).rel;
            firings.extend(self.store.firings(id).into_iter().map(|(r, t, p)| (rel, r, t, p)));
        }
        let mut read: HashSet<(FactId, u32)> = HashSet::new();
        // a row of a closure answered from its tree, read in a past tick, is named by its key
        let mut vread: HashSet<(Sym, u32)> = HashSet::new();
        let vrows = !brk!("cited_past_vrow_skipped" => true; false);
        let mut walked: HashSet<CellId> = HashSet::new();
        self.why.past_walks = 0;
        for (rel, rule, t, prems) in firings {
            let staged = self.staged_firing(rel, rule, t, &prems);
            for p in prems {
                match p.kind() {
                    Prem::Cell(c) if walked.insert(c) => {
                        let tick = self.store.cell(c).tick;
                        for m in self.store.cell_members(c) {
                            self.why.past_walks += 1;
                            for q in self.store.member_derivs(m).take(brk!("cited_past_canonical_only" => 1; usize::MAX)).flatten() {
                                match q.kind() {
                                    Prem::Fact(f) => {
                                        read.insert((f, tick));
                                    }
                                    Prem::VRow(k) if vrows => {
                                        vread.insert((k, tick));
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    Prem::Fact(f) if staged => {
                        read.insert((f, t.saturating_sub(1)));
                    }
                    Prem::VRow(k) if staged && vrows => {
                        vread.insert((k, t.saturating_sub(1)));
                    }
                    _ => {}
                }
            }
        }
        let mut out = HashSet::new();
        for (f, t) in read {
            let r = self.store.rec(f);
            let args = self.store.args(f).to_vec();
            out.insert((fact_term(&mut self.h, &self.v, r.rel, r.persp, &args), t as i64));
        }
        for (k, t) in vread {
            if let Some((ci, book, a, d)) = self.vrow_entry(k) {
                let rel = self.vc.vclosures[ci].rel;
                out.insert((fact_term(&mut self.h, &self.v, rel, book, &[a, d]), t as i64));
            }
        }
        out
    }

    /// QUIESCENCE IS A COMPARISON OF SETS — does the next tick hold exactly
    /// what this one holds (`sameKeySet`, src/api.ts:113).
    ///
    /// It is a named predicate here for the reason the reference gave it a
    /// name: the JS version sorts BOTH sides or neither, because it was a
    /// defect this month that it sorted one, and reversing an unrelated sort
    /// then made `examples/tm` stop being detected as quiescent, run to its
    /// 100-tick cap and grow 1391 -> 3509 facts — a terminating program that
    /// stopped terminating, with no error and no hole. An equality that is
    /// only true under an ordering its callers do not guarantee is a
    /// coincidence wearing a comparison.
    ///
    /// So neither side is given an order to borrow: both are sets of
    /// `(rel, persp, args)`, which is the same question `sameKeySet` asks
    /// because `factKey` is injective. Elements are distinct on both sides —
    /// a store holds one record per key and `staged` is a map keyed by one —
    /// so equal length plus containment IS set equality.
    fn quiescent(&self, staged: &[(String, StagedFact)]) -> bool {
        let cur: HashSet<FKey> = self
            .store
            .all_facts()
            .into_iter()
            .filter(|&id| {
                let r = self.store.rec(id);
                r.base() && r.tick_scope()
            })
            .map(|id| self.fkey_of(id))
            .collect();
        cur.len() == staged.len()
            && staged
                .iter()
                .all(|(_, f)| cur.contains(&self.fkey(f.rel, f.persp, &f.args)))
    }

    /// Does the next tick carry exactly the unknowns this one was carried?
    fn quiescent_unknown(&mut self, next: &[(Unknown, bool)]) -> bool {
        let now: HashSet<(Unknown, bool)> = self.carried_unknowns(self.store.tick).into_iter().collect();
        now.len() == next.len() && next.iter().all(|x| now.contains(x))
    }

    /// `Rofl.tickAdvance` (src/api.ts:1038): run the current tick to fixpoint,
    /// then advance if not quiescent.
    pub fn tick_advance(&mut self) -> Result<TickOutcome, Halt> {
        #[cfg(not(feature = "old_engine"))]
        return Err(Halt::Bug(OLD_ENGINE_ABSENT.into()));
        if self.ensure()? {
            return Ok(TickOutcome {
                advanced: false,
                quiescent: false,
                partial: true,
            });
        }
        brk!("prov_tick_unsettled" => (); self.settle_provenance());
        let staged = self.staged_sorted();
        // a tuple staged for certain is no unknown of the next tick, whatever else reached it
        let certain: HashSet<(Sym, Sym, &[Term])> = staged.iter().map(|(_, f)| (f.rel, f.persp, &f.args[..])).collect();
        let mut unknown: Vec<(Unknown, bool)> = self
            .staged_unknown
            .iter()
            .filter(|(u, _)| !matches!(u, Unknown::Tuple(rel, p, args) if certain.contains(&(*rel, *p, &args[..]))))
            .map(|(u, p)| (u.clone(), *p))
            .collect();
        if self.quiescent(&staged) && self.quiescent_unknown(&unknown) {
            return Ok(TickOutcome {
                advanced: false,
                quiescent: true,
                partial: false,
            });
        }
        let heads: Vec<StagedHead<'_>> = staged
            .iter()
            .map(|(_, f)| StagedHead {
                rel: f.rel,
                persp: f.persp,
                args: &f.args,
            })
            .collect();
        let keep = self.frozen_retention(&staged);
        self.store.advance_tick(&self.h, &heads, keep.as_deref());
        let t = self.store.tick;
        let mut line = format!("tick {t}: ");
        if staged.is_empty() {
            line.push_str("(empty)");
        } else {
            for (i, (k, _)) in staged.iter().enumerate() {
                if i > 0 {
                    line.push(' ');
                }
                line.push_str(k);
            }
        }
        self.store.tick_log.push(line);
        unknown.sort_by_cached_key(|(u, _)| self.unknown_text(u));
        for (u, plain) in &unknown {
            let row = self.next_hole(u, *plain, t);
            self.store.add(&self.h, self.v.hole, self.v.kernel_persp, &row, F_BASE | F_FROZEN);
        }
        self.staged_unknown.clear();
        // A FACT STAGED AGAIN holds at T+1 for what staged it at T, and for
        // nothing it was staged by before: its firings are the new tick's.
        // A plain program keeps the reference's (src/store.ts advanceTick).
        let restage = brk!("restaged_keeps_old_firing" => false; true);
        for (_, f) in &staged {
            let id = self.store.get(f.rel, f.persp, &f.args).unwrap();
            if restage {
                self.store.drop_firings(id);
            }
            self.store.support(
                id,
                Witness {
                    rule: f.rule,
                    tick: t,
                    prems: f.prems.clone(),
                },
            );
            // WRITTEN UNCONDITIONALLY, unlike the in-tick path. `tickAdvance`
            // has no `noProvenance` guard (src/api.ts:1063) where
            // `deriveOne` does (src/engine.ts:1300), so a program that seals
            // provenance still gets a `derived_by` row for every fact that
            // CROSSES a boundary. Reproduced rather than tidied: the oracle is
            // the reference, not the reference's symmetry.
            let ft = fact_term(&mut self.h, &self.v, f.rel, f.persp, &f.args);
            let db_args = [ft, Term::atom(f.rule), Term::int(t as i64)];
            self.store.add(
                &self.h,
                self.v.derived_by,
                self.v.kernel_persp,
                &db_args,
                F_FROZEN,
            );
        }
        self.staged.clear();
        self.staged_alts.clear();
        // The ended tick's cells that no firing carried across are gone with
        // its layer, as `clear_derived` drops them within a tick.
        self.store.gc_cells();
        Ok(TickOutcome {
            advanced: true,
            quiescent: false,
            partial: false,
        })
    }

    /// `checkUnstratified` (src/engine.ts): under the stock evaluator a program
    /// whose table a rule pack says cannot be ordered is refused, not run.
    fn check_unstratified(&mut self) -> Result<(), Halt> {
        let mut keys: Vec<String> = self
            .store
            .rel_all(&self.h, self.v.unstratified)
            .into_iter()
            .map(|f| self.store.key(&self.h, f))
            .collect();
        if keys.is_empty() {
            return Ok(());
        }
        keys.sort_by(|a, b| cmp_js(a, b));
        Err(Halt::reject(keys.join(", ")))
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
        if self.unknown_cone.is_empty() || brk!("shrug_unknown_unranked" => true; false) {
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

    fn read_strata(&mut self) -> HashMap<Sym, i64> {
        let mut out: HashMap<Sym, i64> = HashMap::new();
        for f in self.store.rel_all(&self.h, self.v.stratum) {
            let args = self.store.args(f);
            if args.len() != 2 {
                continue;
            }
            let (Some(rel), Some(n)) = (args[0].as_atom(), args[1].as_int()) else {
                continue;
            };
            let e = out.entry(rel).or_insert(n);
            if n > *e {
                *e = n;
            }
        }
        out
    }

    // --------------------------------------------------------- the fixpoint

    /// A phase of the pass activated; a step wall in it names the phase.
    fn activate_phase(&mut self, rules: &[Rc<ERule>], ph: usize) -> Result<(), Halt> {
        let r = self.activate(rules);
        if let (Err(Halt::Budget(..)), Some(c)) = (&r, self.wall.cutting.as_mut()) {
            c.phase.get_or_insert(ph);
        }
        r
    }

    /// THE ORDER RULES FIRE IN IS UNOBSERVABLE (`Store::unordered`) where nothing withdraws, no fact is staged twice
    /// and no call stores what it unfolded: rules are then activated by component, each after the components it reads,
    /// and a monotone rule at the level of its conclusion, so a rule that is not recursive fires once over what it
    /// reads, complete, instead of on every round of a recursion below it.
    fn by_component(&self) -> bool {
        !self.lat.has_cells() && (self.prov.no_witness || self.store.unordered && self.demand.rels.is_empty())
    }

    fn activate(&mut self, rules: &[Rc<ERule>]) -> Result<(), Halt> {
        if rules.is_empty() {
            return Ok(());
        }
        if rules.len() > 1 && self.by_component() {
            let from = self.wall.resume_at.as_ref().map_or(0, |c| c.comp);
            for (c, component) in components(rules).into_iter().enumerate().skip(from) {
                let r = self.activate_batch(&component);
                if let (Err(Halt::Budget(..)), Some(cut)) = (&r, self.wall.cutting.as_mut()) {
                    if cut.phase.is_none() {
                        cut.comp = c;
                    }
                }
                r?;
            }
            return Ok(());
        }
        self.activate_batch(rules)
    }

    fn activate_batch(&mut self, rules: &[Rc<ERule>]) -> Result<(), Halt> {
        let mut sorted: Vec<Rc<ERule>> = rules.to_vec();
        sorted.sort_by(|a, b| cmp_js(&a.canon, &b.canon));
        // a batch resumed in is active already
        if self.wall.resume_at.is_none() {
            // (each put after its equals, as a stable sort of the two lists puts it)
            for r in &sorted {
                let at = self.active.partition_point(|a| cmp_js(&a.canon, &r.canon) != std::cmp::Ordering::Greater);
                self.active.insert(at, r.clone());
            }
        }
        self.fire_all(sorted)
    }

    /// `rules` fired once, whole, in canonical order, and the news propagated.
    fn fire_all(&mut self, mut sorted: Vec<Rc<ERule>>) -> Result<(), Halt> {
        sorted.sort_by(|a, b| cmp_js(&a.canon, &b.canon));
        let mut front = Front::default();
        std::mem::swap(&mut self.cur_front, &mut front);
        self.cur_front = Front::default();
        let batch: Rc<[Rc<ERule>]> = Rc::from(sorted);
        let outer = (std::mem::replace(&mut self.batch, batch.clone()), self.batch_at);
        let (mut sum, mut mx) = (0u64, 0u64);
        let (from, mut round) = match self.wall.resume_at.take() {
            None => (0, None),
            Some(mut c) => match c.at.take() {
                Some(CutAt::Whole { i, front }) => {
                    self.cur_front = front;
                    (i, c.fl.take())
                }
                Some(CutAt::Round { cur, j, pos, front }) => {
                    self.wall.round_resume = Some((cur, j, pos, front, c.fl.take()));
                    (batch.len(), None)
                }
                None => (0, None),
            },
        };
        for (i, r) in batch.iter().enumerate().skip(from) {
            self.batch_at = i;
            let n = self.cost.activation_by_rule.len() as u64 + 1;
            self.cost.activation_by_rule.entry(r.id).or_insert(n);
            if round.is_none() {
                self.seen_at.entry(r.id).or_insert(self.store.len_ids());
            }
            let t = std::time::Instant::now();
            let fresh0 = self.cost.new_by_rule.get(&r.id).copied().unwrap_or(0);
            let f = match round.take() {
                Some(fl) => self.finish(r, fl, |e| e.fire_rule(r, None)),
                None => self.fire_rule(r, None),
            };
            if round.is_none() {
                let fresh1 = self.cost.new_by_rule.get(&r.id).copied().unwrap_or(0);
                self.cost.fresh_whole_by_rule.entry(r.id).or_insert(fresh1 - fresh0);
            }
            let f = match f {
                Ok(f) => f,
                Err(e) => {
                    if let (Halt::Budget(..), Some(c)) = (&e, self.wall.cutting.as_mut()) {
                        if c.at.is_none() {
                            c.at = Some(CutAt::Whole { i, front: std::mem::take(&mut self.cur_front) });
                        }
                    }
                    return Err(e);
                }
            };
            merge_front(&mut self.cur_front, f);
            let d = t.elapsed().as_nanos() as u64;
            *self.cost.ns_by_rule.entry(r.id).or_insert(0) += d;
            sum += d;
            mx = mx.max(d);
        }
        self.rounds.push((sum, mx));
        (self.batch, self.batch_at) = outer;
        self.propagate_settled()
    }

    /// The news in `cur_front` propagated and the lattices settled; what the settle wrote (a withdrawn cell's hole) is news too.
    fn propagate_settled(&mut self) -> Result<(), Halt> {
        let front = std::mem::take(&mut self.cur_front);
        self.propagate(front)?;
        self.lattice_settle(false)?;
        let more = std::mem::take(&mut self.cur_front);
        if !more.keys.is_empty() {
            self.propagate(more)?;
            self.lattice_settle(false)?;
        }
        Ok(())
    }

    fn propagate(&mut self, mut front: Front) -> Result<(), Halt> {
        let outer = std::mem::take(&mut self.live_front);
        let mut resume = self.wall.round_resume.take();
        if let Some(r) = resume.as_mut() {
            front = std::mem::take(&mut r.0);
        }
        loop {
            // A lattice fact improved on since it entered the front is not
            // news any more; its successor is.
            if self.lat.has_cells() {
                front.keys.retain(|f| self.store.alive(*f));
                for ids in front.by_rel.values_mut() {
                    ids.retain(|f| self.store.alive(*f));
                }
                front.by_rel.retain(|_, ids| !ids.is_empty());
            }
            if front.keys.is_empty() {
                break;
            }
            let cur = front;
            self.live_front = cur.by_rel.keys().copied().collect();
            let (j0, mut at) = match resume.take() {
                Some((_, j, pos, made, fl)) => {
                    self.cur_front = made;
                    (j, Some((pos, fl)))
                }
                None => {
                    self.cur_front = Front::default();
                    self.thr.round += 1;
                    self.memo.thr_fresh.clear();
                    (0, None)
                }
            };
            let active = self.active.clone();
            let (mut sum, mut mx) = (0u64, 0u64);
            for (j, r) in active.iter().enumerate().skip(j0) {
                let t = std::time::Instant::now();
                let done = match at.take() {
                    Some((pos, fl)) => self.fire_in_round_from(r, &cur, pos, fl),
                    None => self.fire_in_round(r, &cur),
                };
                let d = t.elapsed().as_nanos() as u64;
                *self.cost.ns_by_rule.entry(r.id).or_insert(0) += d;
                sum += d;
                mx = mx.max(d);
                if let Err(e) = done {
                    if let (Halt::Budget(..), Some(c)) = (&e, self.wall.cutting.as_mut()) {
                        if let (None, Some(pos)) = (&c.at, c.pos) {
                            c.at = Some(CutAt::Round { cur, j, pos, front: std::mem::take(&mut self.cur_front) });
                        }
                    }
                    return Err(e);
                }
            }
            self.rounds.push((sum, mx));
            front = std::mem::take(&mut self.cur_front);
        }
        self.live_front = outer;
        Ok(())
    }

    fn fire_in_round(&mut self, r: &Rc<ERule>, cur: &Front) -> Result<(), Halt> {
        self.fire_in_round_from(r, cur, 0, None)
    }

    /// `r` fired on the round's news from step `at0` (0 a reader of a closure fired whole, `i + 1` body position
    /// `i`), the firing there finished from `fl` when a step wall stopped it.
    fn fire_in_round_from(&mut self, r: &Rc<ERule>, cur: &Front, at0: usize, mut fl: Option<InFlight>) -> Result<(), Halt> {
        {
            {
                if self.naive {
                    let f = self.fire_rule(r, None)?;
                    merge_front(&mut self.cur_front, f);
                    return Ok(());
                }
                if self.vc.any {
                    if self.vc.skip.get(&r.id).is_some_and(|&ci| self.vc.vclosures[ci].active) {
                        return Ok(());
                    }
                    // a closure answered from its tree has no news of its own: news of its edges fires a reader whole
                    if at0 == 0 && (fl.is_some() || self.vc.vreader_due(&self.store, r, cur)) {
                        // (an addition fires it on the rows the new edges make)
                        let f = if fl.is_none() && self.add.adding && !r.has_agg && !r.has_thr && r.lattice_outer.is_empty() && !r.demand_strict {
                            let f = self.vfire_news(r, cur)?;
                            self.vc.vreader_fired(&self.store, r);
                            f
                        } else {
                            self.fire_at(r, 0, fl.take(), |e| e.fire_rule(r, None))?
                        };
                        merge_front(&mut self.cur_front, f);
                    }
                }
                if !r
                    .trigger_rels
                    .iter()
                    .any(|rel| cur.by_rel.contains_key(rel))
                {
                    return Ok(());
                }
                if r.has_demand_prem {
                    let f = self.fire_at(r, 1, fl.take(), |e| e.fire_rule(r, None))?;
                    merge_front(&mut self.cur_front, f);
                    return Ok(());
                }
                // a firing whose premises are news at two places is found once from each
                let twice = r.plan.iter().filter(|b| matches!(b, BodyElem::Pos(l) if cur.by_rel.contains_key(&l.rel))).count() > 1;
                let window = twice && self.store.open_dup_window();
                let fired = (|| -> Result<(), Halt> {
                    for (i, b) in r.plan.iter().enumerate().skip(at0.saturating_sub(1)) {
                        let BodyElem::Pos(l) = b else { continue };
                        let Some(keys) = cur.by_rel.get(&l.rel) else {
                            continue;
                        };
                        let Some(news) = self.news_since(r, l.rel, keys) else { continue };
                        let keys = &*news;
                        if twice {
                            let mut excl: Vec<Option<Rc<IdSet>>> = vec![None; i];
                            for (j, e) in excl.iter_mut().enumerate() {
                                let BodyElem::Pos(lj) = &r.plan[j] else { continue };
                                let Some(kj) = cur.by_rel.get(&lj.rel) else { continue };
                                *e = self.news_since(r, lj.rel, kj).map(|k| Rc::new(k.into_owned()));
                            }
                            self.sn = excl.iter().any(Option::is_some).then(|| Rc::new(excl));
                        }
                        let fire = |e: &mut Eval| match e.delta_pick(r, Some(i), keys.len()) {
                            Some(p) => e.fire_planned(r, &p, Some(keys)),
                            None => e.fire_rule(r, Some((i, keys))),
                        };
                        let f = self.fire_at(r, i + 1, fl.take(), fire);
                        self.sn = None;
                        merge_front(&mut self.cur_front, f?);
                    }
                    Ok(())
                })();
                if window {
                    self.store.close_dup_window();
                }
                fired?;
                // NEWS READ INSIDE A THRESHOLD: the rule fires again, and its
                // thresholds solve only the groups the news reaches.
                if brk!("thr_no_refire" => false; r.thr_rels.iter().any(|rel| cur.by_rel.contains_key(rel))) {
                    let focus = self.thr_focus_of(r, cur)?;
                    self.thr.focus = Some(Rc::new(focus));
                    let f = self.fire_rule(r, None);
                    self.thr.focus = None;
                    merge_front(&mut self.cur_front, f?);
                }
            }
        }
        Ok(())
    }

    /// The rows excluded at body position `i` of the body solving now (`sn`), by its plan position.
    pub(super) fn sn_except(&self, i: usize) -> Option<Rc<IdSet>> {
        let sn = self.sn.as_ref()?;
        let at = self.sn_perm.as_ref().map_or(i, |p| p[i]);
        sn.get(at)?.clone()
    }

    /// THE NEWS OF A ROUND THAT ARE NEWS FOR `r`: the facts the rule's whole firing in `fire_all` did not see, those
    /// with an id from the store's length at that firing. The first round carries every conclusion of the whole
    /// firings, and a rule activated after its producers joined them already: fired again on them in written order it
    /// read the whole body once more per premise (`ref` at 250 files of vscode: five firings of 372 062 for one). A
    /// relation with a revived fact (an id older than the firing, alive again) keeps every key. None: nothing is news.
    fn news_since<'a>(&self, r: &ERule, rel: Sym, keys: &'a IdSet) -> Option<std::borrow::Cow<'a, IdSet>> {
        let Some(&w) = self.seen_at.get(&r.id) else { return Some(std::borrow::Cow::Borrowed(keys)) };
        if self.store.revived.contains_key(&rel) || keys.iter().all(|k| k >= w) {
            return Some(std::borrow::Cow::Borrowed(keys));
        }
        let fresh: IdSet = keys.iter().filter(|&k| k >= w).collect();
        if fresh.is_empty() { None } else { Some(std::borrow::Cow::Owned(fresh)) }
    }

    fn fire_rule(
        &mut self,
        r: &Rc<ERule>,
        front_at: Option<(usize, &IdSet)>,
    ) -> Result<Front, Halt> {
        // the rules a declared closure lowers to are not fired where the closure is answered from its tree
        if self.vc.any {
            if self.vc.skip.get(&r.id).is_some_and(|&ci| self.vc.vclosures[ci].active) {
                return Ok(Front::default());
            }
            if front_at.is_none() {
                self.vc.vreader_fired(&self.store, r);
            }
        }
        if !self.lat.has_cells() {
            if let Some(&(ci, is_base)) = self.clo.closure_of.get(&r.id) {
                return if is_base { self.fire_closure(ci) } else { Ok(Front::default()) };
            }
        }
        let fired = match front_at.is_none().then(|| self.delta_pick(r, None, 1)).flatten() {
            Some(p) => self.fire_planned(r, &p, None),
            None => self.fire_rule_from(r, Subst::new(), front_at),
        };
        self.note_heap();
        fired
    }

    /// `r` fired over the instances that extend `s0`.
    fn fire_rule_from(
        &mut self,
        r: &Rc<ERule>,
        s0: Subst,
        front_at: Option<(usize, &IdSet)>,
    ) -> Result<Front, Halt> {
        *self.cost.fires_by_rule.entry(r.id).or_insert(0) += 1;
        let outer = self.cur_rule.replace(r.id);
        let was_firing = std::mem::replace(&mut self.firing, true);
        let before = self.steps;
        let mark = self.cost.steps_mark(self.spent_steps());
        let sols = self.solve_body(&r.plan, s0, 0, front_at, Some(r.id));
        self.firing = was_firing;
        self.cur_rule = outer;
        let out = self.solved(r, sols, before).and_then(|sols| {
            *self.cost.sols_by_rule.entry(r.id).or_insert(0) += sols.len() as u64;
            self.conclude_all(r, sols, Front::default(), true)
        });
        self.cost.steps_note(r.id, mark, self.spent_steps());
        out
    }

    /// Every path through E, as rows of R: a breadth-first walk from each node
    /// over the edges as they stand. Rows already there are not news.
    fn fire_closure(&mut self, ci: usize) -> Result<Front, Halt> {
        let c = self.clo.closures[ci].clone();
        if !c.by_book {
            return self.fire_closure_book(c);
        }
        // a book a variable ranges over: each book the edges have, in the order of its name
        let mut books: Vec<Sym> = Vec::new();
        self.store.each_row(c.edge, |p, _| {
            if !books.contains(&p) {
                books.push(p);
            }
        });
        books.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        let mut out = Front::default();
        for b in books {
            if is_kernel_ledger(&self.h, b) {
                continue;
            }
            let f = self.fire_closure_book(Closure { persp: b, edge_persp: b, ..c.clone() })?;
            merge_front(&mut out, f);
        }
        Ok(out)
    }

    fn fire_closure_book(&mut self, c: Closure) -> Result<Front, Halt> {
        let mut index: HashMap<Term, u32> = HashMap::new();
        let mut nodes: Vec<Term> = Vec::new();
        let mut edges: Vec<(u32, u32, FactId)> = Vec::new();
        for id in self.store.rel_persp(&self.h, c.edge, c.edge_persp) {
            let a = self.store.args(id);
            if a.len() != 2 {
                continue;
            }
            let (x, y) = if c.edge_fwd { (a[0], a[1]) } else { (a[1], a[0]) };
            let mut dense = |t: Term| *index.entry(t).or_insert_with(|| { nodes.push(t); nodes.len() as u32 - 1 });
            let e = (dense(x), dense(y), id);
            edges.push(e);
        }
        let n = nodes.len();
        // the edges by start, and by end: (other node, edge fact)
        fn csr(n: usize, edges: &[(u32, u32, FactId)], rev: bool) -> (Vec<u32>, Vec<(u32, FactId)>) {
            let key = |e: &(u32, u32, FactId)| if rev { e.1 } else { e.0 };
            let mut start = vec![0u32; n + 1];
            for e in edges {
                start[key(e) as usize + 1] += 1;
            }
            for i in 0..n {
                start[i + 1] += start[i];
            }
            let mut adj = vec![(0u32, 0 as FactId); edges.len()];
            let mut fill = start.clone();
            for e in edges {
                let k = key(e) as usize;
                adj[fill[k] as usize] = (if rev { e.0 } else { e.1 }, e.2);
                fill[k] += 1;
            }
            (start, adj)
        }
        let keep = !self.prov.no_witness;
        let (start, adj) = csr(n, &edges, false);
        let (pstart, pred) = if keep { csr(n, &edges, true) } else { (Vec::new(), Vec::new()) };
        let span = |st: &[u32], v: u32| st[v as usize] as usize..st[v as usize + 1] as usize;
        let mut mark = vec![u32::MAX; n];
        let mut queue: Vec<u32> = Vec::new();
        let mut rows: Vec<(u32, u32)> = Vec::new();
        let mut out = Front::default();
        for s in 0..n as u32 {
            queue.clear();
            queue.extend(adj[span(&start, s)].iter().map(|&(v, _)| v));
            let mut i = 0;
            while i < queue.len() {
                let v = queue[i];
                i += 1;
                if mark[v as usize] == s {
                    continue;
                }
                mark[v as usize] = s;
                queue.extend(adj[span(&start, v)].iter().map(|&(w, _)| w));
                rows.push((s, v));
                let args = [nodes[s as usize], nodes[v as usize]];
                let (id, new) = self.store.put(&self.h, c.rel, c.persp, &args, F_TICK);
                if new {
                    out.note(c.rel, id);
                    self.clo.closure_rows += 1;
                    if !keep {
                        self.bump_steps()?;
                        self.charge_row(Some(c.step), true)?;
                    }
                }
            }
        }
        if keep {
            // the firings the two rules would have made, over the closure now
            // complete: the base rule on the edge; the step rule on every
            // predecessor u of the end with R(start, u), or, right-linear, on
            // every successor u of the start with R(u, end)
            let tick = self.store.tick;
            for &(s, v) in &rows {
                let args = [nodes[s as usize], nodes[v as usize]];
                let id = self.store.get(c.rel, c.persp, &args).unwrap();
                let mut firings: Vec<(Sym, Vec<PremRef>)> = Vec::new();
                for &(x, eid) in &adj[span(&start, s)] {
                    if x == v {
                        firings.push((c.base, vec![PremRef::Fact(eid)]));
                    }
                }
                let through: Vec<(u32, FactId, [Term; 2])> = if c.right {
                    adj[span(&start, s)].iter().map(|&(u, eid)| (u, eid, [nodes[u as usize], nodes[v as usize]])).collect()
                } else {
                    pred[span(&pstart, v)].iter().map(|&(u, eid)| (u, eid, [nodes[s as usize], nodes[u as usize]])).collect()
                };
                for (_, eid, rargs) in through {
                    if let Some(rid) = self.store.get(c.rel, c.persp, &rargs) {
                        let (r, e) = (PremRef::Fact(rid), PremRef::Fact(eid));
                        firings.push((c.step, if c.r_first { vec![r, e] } else { vec![e, r] }));
                    }
                }
                // (a row that stood before an addition, given a firing, may stand lower now)
                let stood = self.add.adding && id < self.add.mark && !self.store.rec(id).base() && self.add.heights.contains(&c.rel);
                for (rule, prems) in firings {
                    if self.store.support(id, Witness { rule, tick, prems }) {
                        if stood && brk!("add_closure_lowered_unnoted" => false; true) {
                            self.add.refired.push(id);
                        }
                        self.bump_steps()?;
                        self.charge_row(Some(rule), true)?;
                        if self.defers(c.rel) {
                            self.prov.defer_derived_by(&self.store, id, rule);
                        } else {
                            let ft = fact_term(&mut self.h, &self.v, c.rel, c.persp, &args);
                            let db_args = [ft, Term::atom(rule), Term::int(tick as i64)];
                            let (dbid, dbnew) = self.store.put(&self.h, self.v.derived_by, self.v.kernel_persp, &db_args, 0);
                            if dbnew {
                                out.note(self.v.derived_by, dbid);
                            }
                        }
                    }
                }
            }
        }
        self.clo.closure_runs += 1;
        Ok(out)
    }

    fn conclude(&mut self, r: &Rc<ERule>, sol: Sol, out: &mut Front) -> Result<(), Halt> {
        self.conclude_put(r, sol, out, None)
    }

    /// `conclude`, the fact put already where `put` says what `Store::put` gave.
    fn conclude_put(&mut self, r: &Rc<ERule>, mut sol: Sol, out: &mut Front, put: Option<(FactId, bool)>) -> Result<(), Halt> {
        self.settle_negs(r, &mut sol.prems, &sol.s);
        let head = &r.clause.head;
        let persp_t = walk(&self.h, head.persp, &sol.s);
        let args: Vec<Term> = if persp_t.is_atom() {
            head.args
                .iter()
                .map(|a| resolve(&mut self.h, *a, &sol.s))
                .collect()
        } else {
            Vec::new()
        };
        if !persp_t.is_atom() || !args.iter().all(|a| self.h.is_ground(*a)) {
            if !self.demand.on(head.rel) {
                let msg = format!(
                    "rule {}: non-ground or open conclusion skipped ({})",
                    self.h.name(r.id),
                    self.h.name(head.rel)
                );
                self.diag_once(msg);
            }
            return Ok(());
        }
        let persp = persp_t.as_atom().unwrap();
        if is_kernel_ledger(&self.h, persp) {
            let msg = format!(
                "rule {}: conclusion into kernel ledger [{}] refused ({})",
                self.h.name(r.id),
                self.h.name(persp),
                self.h.name(head.rel)
            );
            self.diag_once(msg);
            return Ok(());
        }
        if head.temporal == Temporal::Next {
            return self.stage(r.id, head.rel, persp, args, &sol.prems);
        }
        if let Some((n, op)) = self.lat.algebra(head.rel).cell.filter(|(n, op)| op.is_join() && args.len() == *n) {
            let _ = n;
            return self.conclude_join(r.id, head.rel, persp, args, op, sol.prems, out);
        }
        let cell = match self.lat.algebra(head.rel).cell {
            Some((n, AggOp::Dominance)) if args.len() == n => {
                let k = self.lat.sub(head.rel).keylen;
                let given = self.lat.pass.sub_prems.entry(((head.rel, persp, args[..k].into()), args[k..].into())).or_default();
                if !given.contains(&sol.prems) {
                    given.push(sol.prems.clone());
                }
                match self.sub_admit(head.rel, persp, &args, r.id)? {
                    Some(ck) => Some(ck),
                    None => return Ok(()),
                }
            }
            Some((n, op)) if args.len() == n => match self.lattice_admit(head.rel, persp, &args, op, &sol.prems)? {
                Some(ck) => Some(ck),
                None => return Ok(()),
            },
            _ => None,
        };
        let (id, is_new) = put.unwrap_or_else(|| self.store.put(&self.h, head.rel, persp, &args, F_TICK));
        self.concluded(r, persp, cell, sol.prems, id, is_new, out)
    }

    /// What follows a conclusion's fact found or put: its firing kept, the walls, the counts and the news.
    #[allow(clippy::too_many_arguments)]
    fn concluded(&mut self, r: &ERule, persp: Sym, cell: Option<LatKey>, prems: Vec<PremRef>, id: FactId, is_new: bool, out: &mut Front) -> Result<(), Halt> {
        let head = &r.clause.head;
        if is_new {
            *self.cost.new_by_rule.entry(r.id).or_insert(0) += 1;
        }
        if let Some(ck) = cell {
            if self.lat.algebra(head.rel).sub.is_some() {
                let front = self.lat.pass.sub_cur.entry(ck).or_default();
                if !front.contains(&id) {
                    front.push(id);
                }
            } else {
                self.lat.pass.cur.insert(ck, id);
            }
        }
        // a fact that stood before an addition, given a firing that may lower it: found lower or not, as a closure's
        // row is, since its old height is a walk of all it rests on
        let stood = self.add.adding && !is_new && id < self.add.mark && !self.store.rec(id).base() && self.add.heights.contains(&head.rel);
        let tick = self.store.tick;
        let new_firing = if self.prov.no_witness && !self.lat.has_cells() {
            is_new
        } else {
            self.store.support(
                id,
                Witness {
                    rule: r.id,
                    tick,
                    prems,
                },
            )
        };
        if new_firing {
            if stood {
                self.add.refired.push(id);
            }
            if self.ds.check {
                return Err(Halt::Bug(format!(
                    "the layers of a component stratified by its data missed an instance of rule {}: it concludes {} again, new",
                    self.h.name(r.id),
                    self.h.name(head.rel)
                )));
            }
            if let Err(e) = self.bump_steps() {
                self.wall.cut_tail = Some(Tail::Fact { rule: r.id, rel: head.rel, persp, args: self.store.args(id).to_vec(), id, is_new });
                return Err(e);
            }
            self.charge_row(Some(r.id), true)?;
            if !self.defers(head.rel) {
                let args = self.store.args(id).to_vec();
                self.write_derived_by(r.id, head.rel, persp, &args, id, out);
            } else {
                self.prov.defer_derived_by(&self.store, id, r.id);
            }
        } else {
            *self.cost.again_by_rule.entry(r.id).or_insert(0) += 1;
            if self.ds.charge {
                self.bump_steps()?;
            }
        }
        if is_new {
            out.note(head.rel, id);
        }
        Ok(())
    }

    fn diag_once(&mut self, msg: String) {
        if !self.diags.contains(&msg) {
            self.diags.push(msg);
        }
    }

    /// A `next` conclusion staged for the coming tick: the first firing to stage a fact is its staged one, others are
    /// alternatives a lattice may fall back on.
    fn stage(&mut self, rid: Sym, rel0: Sym, persp: Sym, args: Vec<Term>, prems: &[PremRef]) -> Result<(), Halt> {
        let rel = self.carried.iter().find(|(_, l)| **l == rel0).map_or(rel0, |(c, _)| *c);
        let rel = brk!("carry_into_lattice" => rel0; rel);
        let k = self.fkey(rel, persp, &args);
        let staged_key = k.clone();
        match self.staged.entry(k) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(StagedFact {
                    rel,
                    persp,
                    args,
                    rule: rid,
                    prems: prems.to_vec(),
                });
                if let Err(e) = self.bump_steps() {
                    self.wall.cut_tail = Some(Tail::Staged(rid));
                    return Err(e);
                }
                self.charge_row(Some(rid), true)?;
            }
            std::collections::hash_map::Entry::Occupied(slot) => {
                if let Some(many) = self.staged_watch.as_mut() {
                    *many |= brk!("restage_first_wins" => false; slot.get().rule != rid || slot.get().prems != prems);
                }
                // a lattice can withdraw what a firing read; another may stand
                if self.lat.has_cells() {
                    let alts = self.staged_alts.entry(slot.key().clone()).or_default();
                    let given = alts.iter().any(|(ar, ap)| *ar == rid && *ap == prems) || (slot.get().rule == rid && slot.get().prems == prems);
                    if !given {
                        alts.push((rid, prems.to_vec()));
                        self.bump_steps()?;
                    }
                }
            }
        }
        // in the engine's own order the first firing to stage is the
        // order's; the staged firing is then the least signature instead
        if self.store.unordered {
            let tick = self.store.tick;
            let (cur_rule, cur_prems) = {
                let st = &self.staged[&staged_key];
                (st.rule, st.prems.clone())
            };
            if cur_rule != rid || cur_prems != prems {
                let (mut a, mut b) = (String::new(), String::new());
                self.store.write_sig(&self.h, &WitView { rule: cur_rule, tick, prems: &cur_prems, src: &self.store }, &mut a);
                self.store.write_sig(&self.h, &WitView { rule: rid, tick, prems, src: &self.store }, &mut b);
                if cmp_js(&b, &a) == std::cmp::Ordering::Less {
                    let st = self.staged.get_mut(&staged_key).unwrap();
                    st.rule = rid;
                    st.prems = prems.to_vec();
                }
            }
        }
        Ok(())
    }

    fn write_derived_by(&mut self, rule: Sym, rel: Sym, persp: Sym, args: &[Term], id: FactId, out: &mut Front) {
        if self.defers(rel) {
            self.prov.defer_derived_by(&self.store, id, rule);
        } else if !self.prov.no_provenance {
            let ft = fact_term(&mut self.h, &self.v, rel, persp, args);
            let db_args = [ft, Term::atom(rule), Term::int(self.store.tick as i64)];
            if self.store.add(&self.h, self.v.derived_by, self.v.kernel_persp, &db_args, 0) {
                let dbid = self.store.get(self.v.derived_by, self.v.kernel_persp, &db_args).unwrap();
                out.note(self.v.derived_by, dbid);
            }
        }
    }

    /// What the wall that fell last measured: the count, what it counted, the limit it passed.
    pub fn wall_spent(&self) -> Option<(&'static str, i64, i64)> {
        self.wall.spent.get()
    }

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

    /// The steps both walls of steps have counted: the evaluation's, and the carry's of what is not yet known.
    pub(super) fn spent_steps(&self) -> i64 {
        self.steps + self.wfs.carry_steps
    }

    fn halted(&self) -> bool {
        self.halt.as_ref().is_some_and(|h| h.load(std::sync::atomic::Ordering::Relaxed))
    }

    fn bump_steps(&mut self) -> Result<(), Halt> {
        self.steps += 1;
        if self.steps > self.budget || self.steps & 0x3ff == 0 && self.budget != i64::MAX && self.halted() {
            self.wall.spent.set(Some(("steps", self.steps, self.budget.min(self.steps))));
            return Err(Halt::Budget("budget_exhausted", None));
        }
        if self.steps & 0x3ff == 0 {
            self.note_heap();
            STEPS_DONE.fetch_add(0x400, std::sync::atomic::Ordering::Relaxed);
        }
        self.memory_met()?;
        if self.disk != i64::MAX && self.budget != i64::MAX && brk!("disk_wall_ignored" => false; true) {
            let b = self.disk_bytes();
            if b > self.disk {
                self.disk_hit = true;
                self.wall.spent.set(Some(("bytes", b, self.disk)));
                return Err(Halt::Budget("budget_exhausted", None));
            }
        }
        Ok(())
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
        if !MEMORY_FULL.load(Relaxed) || brk!("memory_wall_sparse" => self.steps == 0 || self.steps & 0x3ff != 0; false) {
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

    /// The rows held while a premise is matched, `now`, against the space: the wall a body solved meets.
    fn room(&mut self, now: i64, rule_id: Option<Sym>) -> Result<(), Halt> {
        self.memory_met()?;
        if now > self.peak_rows {
            self.peak_rows = now;
        }
        if now > self.space {
            if brk!("delta_first_overrun_holes" => false; self.plan_trial) {
                return Err(Halt::Overrun);
            }
            self.wall.spent.set(Some(("rows", now, self.space)));
            if let Some(rid) = rule_id {
                self.arith_hole(rid, self.v.space_reason);
            }
            return Err(Halt::Budget("space_exhausted", rule_id));
        }
        Ok(())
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

    fn solve_body(
        &mut self,
        body: &[BodyElem],
        s0: Subst,
        depth: usize,
        front_at: Option<(usize, &IdSet)>,
        rule_id: Option<Sym>,
    ) -> Result<Vec<Sol>, Halt> {
        self.solve_body_seeds(body, vec![s0], depth, front_at, rule_id)
    }

    /// `solve_body` from each of `seeds`, the solutions in the order of the seeds.
    fn solve_body_seeds(
        &mut self,
        body: &[BodyElem],
        seeds: Vec<Subst>,
        depth: usize,
        front_at: Option<(usize, &IdSet)>,
        rule_id: Option<Sym>,
    ) -> Result<Vec<Sol>, Halt> {
        let mut acc: Vec<Sol> = seeds.into_iter().map(|s| Sol { s, prems: Vec::new() }).collect();
        let mut held: i64 = 0;
        let res = (|| -> Result<Vec<Sol>, Halt> {
            let mut i = 0;
            while i < body.len() {
                if let Some((made, j, grew)) = self.par_rest(body, i, &acc, depth, front_at, rule_id) {
                    held += grew;
                    acc = made;
                    i = j;
                    if acc.is_empty() {
                        break;
                    }
                    continue;
                }
                let b = &body[i];
                let mut next: Vec<Sol> = Vec::new();
                let mark = self.cost.cost_mark(rule_id, front_at.and_then(|(a, _)| cost::prem_key(&body[a])), b);
                let left = match self.par_level(b, i, &acc, depth, front_at, rule_id) {
                    Some(made) => {
                        next = made?;
                        &acc[..0]
                    }
                    None => &acc[..],
                };
                let outer_ix = match (b, front_at) {
                    (BodyElem::Pos(l), Some((p, keys))) if p == i && !left.is_empty() => {
                        self.news_ix.replace((keys as *const _ as usize, l.rel, Rc::new(par::NewsIx::default())))
                    }
                    _ => self.news_ix.take(),
                };
                let matched = (|| -> Result<(), Halt> {
                    for a in left {
                        self.room(self.rows + next.len() as i64, rule_id)?;
                        match b {
                            BodyElem::Pos(l) => {
                                let only = match front_at {
                                    Some((p, keys)) if p == i => Some(keys),
                                    _ => None,
                                };
                                let (faults, unknowns) = (self.fault_count, self.demand.trail.len());
                                let found = self.match_premise(l, &a.s, depth, only)?;
                                self.demand_below(depth, l, &a.s, faults, unknowns);
                                let excl = if depth == 0 { self.sn_except(i) } else { None };
                                for (s2, r) in found {
                                    if let (Some(x), Prem::Fact(f)) = (&excl, r.kind()) {
                                        if x.contains(&f) {
                                            continue;
                                        }
                                    }
                                    let mut prems = a.prems.clone();
                                    prems.push(r);
                                    next.push(Sol { s: s2, prems });
                                }
                            }
                            BodyElem::Neg(l) => {
                                self.solve_neg(l, a, i, depth, rule_id, &mut next)?;
                            }
                            BodyElem::Bi { op, l, r } => {
                                let faults = self.fault_count;
                                let s2s = self.eval_builtins(*op, *l, *r, &a.s, rule_id)?;
                                let failed = s2s.is_empty();
                                for s2 in s2s {
                                    let mut prems = a.prems.clone();
                                    prems.push(PremRef::Bi(0));
                                    next.push(Sol { s: s2, prems });
                                }
                                if failed && self.fault_count > faults && self.firing {
                                    if self.lat.has_cells() {
                                        self.lattice_fault(rule_id, &a.s, &a.prems)?;
                                    }
                                    if depth == 0 {
                                        brk!("plain_rule_hole_unspread" => (); self.plain_fault(rule_id, &a.s, b));
                                    }
                                    self.demand_fault(depth, &a.s);
                                }
                            }
                            BodyElem::Agg(ag) => {
                                self.solve_agg(ag, a, i, depth, rule_id, &mut next)?;
                            }
                        }
                    }
                    Ok(())
                })();
                self.news_ix = outer_ix;
                matched?;
                if let Some(m) = mark {
                    self.cost.note_cost(m, acc.len(), next.len());
                }
                let grew = next.len() as i64 - if i == 0 { 0 } else { acc.len() as i64 };
                self.rows += grew;
                held += grew;
                if self.rows > self.peak_rows {
                    self.peak_rows = self.rows;
                }
                acc = next;
                if acc.is_empty() {
                    break;
                }
                i += 1;
            }
            Ok(std::mem::take(&mut acc))
        })();
        self.rows -= held;
        let acc = res?;
        // One premise per body element, in order, so body[i] describes prems[i].
        let mut out = Vec::with_capacity(acc.len());
        for a in acc {
            let mut prems = Vec::with_capacity(a.prems.len());
            for (i, p) in a.prems.iter().enumerate() {
                prems.push(self.record_prem(&body[i], *p, &a.s));
            }
            out.push(Sol { s: a.s, prems });
        }
        Ok(out)
    }

    /// A negation of a rule body solved under `a` (`solve_body`), its match, if any,
    /// pushed onto `next`. Apart and not inlined, so the frame each call answered on
    /// demand holds through the calls below it stays small.
    #[inline(never)]
    fn solve_neg(&mut self, l: &Lit, a: &Sol, i: usize, depth: usize, rule_id: Option<Sym>, next: &mut Vec<Sol>) -> Result<(), Halt> {
        let (faults, unknowns, asked) = (self.fault_count, self.demand.trail.len(), self.demand.asked.len());
        self.demand.neg_level += 1;
        let holds = self.neg_holds(l, &a.s, depth);
        self.demand.neg_level -= 1;
        let holds = holds?;
        let below = self.fault_count > faults || self.demand.trail.len() > unknowns;
        // a match found decides the negation whatever the unknowns beside it
        if !holds && brk!("demand_neg_failed_unknown" => false; true) {
            self.demand.trail.truncate(unknowns);
            self.fault_count = faults;
            self.demand.asked.truncate(asked);
            return Ok(());
        }
        if below && depth > 0 && (self.firing || brk!("asked_unholed" => false; self.demand.asking)) {
            // below a call: the solution is not known, nor the head it would give
            self.demand_below(depth, l, &a.s, faults, unknowns);
            return Ok(());
        }
        if holds && self.wfs.strict_neg && !self.lat.carry.spread.is_empty() && self.read_unknown(l, &a.s, true).is_some() {
            return Ok(());
        }
        // UNFOLDED AT A CALL, a negation what a hole left unknown could
        // decide leaves the call's head under it unknown, as a fault would;
        // outside a firing too (a body solved again at the flush), where no
        // head is marked but the answer is no answer, and is not stored
        let unfired = !self.firing && !self.demand.asking && brk!("unfired_neg_decides" => false; true);
        if holds && depth > 0 && (self.firing || brk!("asked_unholed" => false; self.demand.asking) || unfired) && !self.demand.heads.is_empty() && !self.lat.carry.spread.is_empty() {
            if let Some(u) = brk!("demand_neg_unholed" => None; self.read_unknown(l, &a.s, true)) {
                self.demand_unknown_read(depth, &a.s, u);
                return Ok(());
            }
        }
        if holds {
            // nothing matched; but what a fault below the negation's own
            // call left out could have, or what a hole left unknown
            if let Some(rid) = rule_id.filter(|_| depth == 0 && self.firing && below && brk!("plain_neg_decides" => false; true)) {
                let u = self.lit_unknown(l, &a.s);
                if self.fault_count == faults {
                    for f in self.demand_called(l.rel, unknowns) {
                        self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Unk(f)));
                    }
                } else {
                    self.fault_edge(&u);
                }
                self.lat.carry.plain.insert(u.clone());
                self.lat.carry.undecided.push((rid, i, a.s.clone(), Rc::from([u])));
                return Ok(());
            }
            let read = self.undecided_read(depth, rule_id, |e| brk!("lattice_neg_decides" => None; e.read_unknown(l, &a.s, brk!("plain_neg_decides" => false; true))));
            self.carry_check(0)?;
            if let Some(Some(u)) = read {
                self.lat.carry.undecided.push((rule_id.unwrap(), i, a.s.clone(), Rc::from([u])));
                return Ok(());
            }
            let mut prems = a.prems.clone();
            prems.push(PremRef::Neg(0));
            next.push(Sol {
                s: a.s.clone(),
                prems,
            });
        }
        Ok(())
    }

    /// An aggregate of a rule body solved under `a` (`solve_body`), its matches pushed onto `next`.
    #[inline(never)]
    fn solve_agg(&mut self, ag: &Agg, a: &Sol, i: usize, depth: usize, rule_id: Option<Sym>, next: &mut Vec<Sol>) -> Result<(), Halt> {
        let rid = rule_id.ok_or_else(|| Halt::Bug("an aggregate solved outside a rule".into()))?;
        let sols = if ag.op == AggOp::AtLeast {
            if depth == 0 && self.firing && !self.lat.carry.spread.is_empty() && brk!("shrug_thr_neg_decides" => false; true) {
                for (sg, u) in self.thr_uncertain(rid, ag, &a.s)? {
                    self.lat.carry.undecided.push((rid, i, sg, Rc::from([u])));
                }
                self.wfs.strict_neg = true;
                let r = self.thr_premise(rid, ag, &a.s, depth);
                self.wfs.strict_neg = false;
                r?
            } else {
                self.thr_premise(rid, ag, &a.s, depth)?
            }
        } else {
            // what the aggregate leaves undecided is decided once per
            // correlation, at the firing that first reads it
            // (`ReachMemo`), and read by every firing after
            let (_, corr) = self.agg_corr(rid, ag, &a.s)?;
            let mk = (rid, ag.at, corr.into_boxed_slice());
            // a correlation of a component stratified by data is read
            // once the layer before it has sealed (`datastrat.rs`)
            if !self.ds.elems.is_empty() && self.ds.elems.contains(&(rid, ag.at)) && !self.ds.ds_gate(&self.h, &mk)? {
                return Ok(());
            }
            let reads = self.undecided_read(depth, rule_id, |_| ()).is_some();
            let memo = if reads { brk!("agg_reach_unmemo" => None; self.memo.reach_memo.get(&mk).cloned()) } else { None };
            let ps: Vec<Possible> = match &memo {
                None if reads => brk!("lattice_agg_decides" => Vec::new(); self.agg_possibles(rid, ag, &a.s)?),
                _ => Vec::new(),
            };
            let sealing = !self.memo.agg_memo.contains_key(&mk);
            if sealing {
                self.cells.agg_reach = memo.as_ref().map_or_else(|| ps.clone(), |m| m.ps.to_vec());
            }
            let sols = self.agg_premise(rid, ag, &a.s, depth, true);
            self.cells.agg_reach.clear();
            let sols = sols?;
            if reads {
                let m = match memo {
                    Some(m) => brk!("agg_reach_first_only" => None; Some(m)),
                    None => {
                        let m = Rc::new(self.reach_memo_of(rid, ag, &a.s, &mk, ps, sealing)?);
                        self.memo.reach_memo.insert(mk, m.clone());
                        Some(m)
                    }
                };
                if let Some(m) = m {
                    self.agg_reach_undecided(rid, ag, &a.s, i, &m);
                }
            }
            if depth == 0 && self.firing {
                brk!("plain_cell_hole_unspread" => (); self.plain_agg_holes(rid, ag, &a.s, i)?);
            }
            sols
        };
        for (s2, pr) in sols {
            let mut prems = a.prems.clone();
            prems.push(pr);
            next.push(Sol { s: s2, prems });
        }
        Ok(())
    }

    /// A firing's negations as its rule keeps them: lazy where its positive premises say them again
    /// (`store::Lazy`), spelled where not.
    pub(crate) fn settle_negs(&mut self, r: &ERule, prems: &mut [PremRef], s: &Subst) {
        if prems.len() != r.plan.len() {
            return;
        }
        for i in 0..prems.len() {
            let lazy = match (&r.plan[i], prems[i].kind()) {
                (BodyElem::Neg(_), Prem::Neg(_)) => PremRef::Neg(LAZY),
                (BodyElem::Bi { .. }, Prem::Bi(_)) => PremRef::Bi(LAZY),
                _ => continue,
            };
            if self.store.lazy.as_ref().is_some_and(|z| z.sayable(r.id, prems, i)) {
                prems[i] = lazy;
            } else if prems[i] == PremRef::Neg(0) || prems[i] == PremRef::Bi(0) {
                prems[i] = self.record_prem(&r.plan[i], prems[i], s);
            }
        }
    }

    /// A firing's lazy negations spelled, for a reader that quotes them.
    pub(crate) fn unlazy(&mut self, rule: Sym, prems: &mut [PremRef]) {
        for i in 0..prems.len() {
            let k = match prems[i].kind() {
                Prem::Neg(LAZY) => PremRef::Neg,
                Prem::Bi(LAZY) => PremRef::Bi,
                _ => continue,
            };
            let t = self.store.prem_name(&self.h, rule, prems, i);
            prems[i] = k(self.h.key(&t));
        }
    }

    #[inline(never)]
    fn record_prem(&mut self, b: &BodyElem, r: PremRef, s: &Subst) -> PremRef {
        match b {
            BodyElem::Bi { op, l, r: rr } => {
                let lt = resolve(&mut self.h, *l, s);
                let rt = resolve(&mut self.h, *rr, s);
                let cv = canon_vars(&mut self.h, &[lt, rt]);
                let d = format!("{} {} {}", self.h.canon(cv[0]), self.h.name(*op), self.h.canon(cv[1]));
                PremRef::Bi(self.h.key(&d))
            }
            BodyElem::Neg(l) => {
                let p = walk(&self.h, l.persp, s);
                let args: Vec<Term> = l.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect();
                if !self.h.is_ground(p) || args.iter().any(|a| !self.h.is_ground(*a)) {
                    let k = self.anon_key(l.rel, p, &args);
                    return PremRef::Neg(self.h.key(&k));
                }
                let of: Vec<u64> = [0, l.rel as u64, p.bits()].into_iter().chain(args.iter().map(|a| a.bits())).collect();
                let rel = l.rel;
                PremRef::Neg(self.h.key_of(&of, |h| {
                    let mut out = String::new();
                    out.push_str(h.name(rel));
                    out.push('[');
                    h.canon_term(p, &mut out);
                    out.push_str("](");
                    write_arg_list(h, &args, &mut out);
                    out.push(')');
                    out
                }))
            }
            BodyElem::Pos(l) => match r.kind() {
                Prem::VRow(_) => self.vc.vrow_ref(&mut self.h, &mut self.store, l, s),
                Prem::Bi(_) => {
                    let k = format!("open {}", self.anon_lit_key(l, s));
                    PremRef::Bi(self.h.key(&k))
                }
                _ => r,
            },
            // One premise for the element, the cell it read: the invariant
            // that `prems[i]` describes `body[i]` holds.
            BodyElem::Agg(_) => r,
        }
    }

    // ------------------------------------------------------------ aggregates

    /// THE AGGREGATE ELEMENT: every cell the aggregate yields under `s`, each
    /// as a solution binding its group variables and its result, with the
    /// cell as the one premise the element records.
    ///
    /// A cell is sealed once per correlation and evaluation (`agg_memo`):
    /// what it reads is closed in a lower round, so a second firing of the
    /// rule reads the cell it already sealed. `keep = false` is whynot's: an
    /// ephemeral cell, neither stored nor remembered, so asking a question
    /// never changes the world.
    ///
    /// A BUDGET CUT NEVER SEALS A PARTIAL GROUP. The inner solve and the member
    /// charges are where a wall can fall, and both come before anything is
    /// stored: the `Halt` leaves with the cell unwritten, so an empty group
    /// cut short reads no 0.
    fn agg_premise(
        &mut self,
        rid: Sym,
        a: &Agg,
        s: &Subst,
        depth: usize,
        keep: bool,
    ) -> Result<Vec<(Subst, PremRef)>, Halt> {
        let (plan, corr) = self.agg_corr(rid, a, s)?;
        let mk = (rid, a.at, corr.clone().into_boxed_slice());
        let cells: Vec<CellId> = match self.memo.agg_memo.get(&mk) {
            Some(cs) if brk!("memo" => keep && false; keep) => cs.to_vec(),
            _ => match self.seal_cells(rid, a, &plan, s, &corr, depth, keep)? {
                Sealed::Kept(cs) => {
                    self.memo.agg_memo.insert(mk, cs.clone().into());
                    cs
                }
                Sealed::Ephemeral(cells) => {
                    // whynot: the values without a store, one solution each.
                    let mut out = Vec::new();
                    for (key, value, _) in cells {
                        if let Some(s2) = self.bind_cell(a, &plan, s, &key, value) {
                            out.push((s2, PremRef::Bi(0)));
                        }
                    }
                    return Ok(out);
                }
                Sealed::Open(_) => return Ok(Vec::new()),
            },
        };
        let mut out = Vec::new();
        for c in cells {
            let r = self.store.cell(c);
            let (key, value) = (r.key.clone(), r.value);
            if let Some(s2) = self.bind_cell(a, &plan, s, &key, value) {
                out.push((s2, PremRef::Cell(c)));
            }
        }
        Ok(out)
    }

    /// The aggregate's plan and its correlation under `s`: the values of the
    /// shared variables bound before it.
    fn agg_corr(&mut self, rid: Sym, a: &Agg, s: &Subst) -> Result<(Rc<AggPlan>, Vec<Term>), Halt> {
        let plan = self
            .agg_plans
            .get(&(rid, a.at))
            .cloned()
            .ok_or_else(|| Halt::Bug(format!("no plan for the aggregate at {} of {}", a.at, self.h.name(rid))))?;
        let mut corr: Vec<Term> = Vec::with_capacity(plan.corr.len());
        for i in &plan.corr {
            let t = resolve(&mut self.h, Term::var(a.shared[*i]), s);
            if !self.h.is_ground(t) {
                return Err(Halt::Bug(format!("a correlation variable of {} is not bound", self.h.name(rid))));
            }
            corr.push(t);
        }
        // A GROUP IS A CORRELATION OF ITS OWN in a component stratified by its data: a group variable `s` binds
        // is part of the key, one it does not is `ds_any` (datastrat.rs, `ds_bind`)
        if !plan.group.is_empty() && self.ds.elems.contains(&(rid, a.at)) {
            let any = Term::atom(self.h.intern(ds_any_name()));
            for i in &plan.group {
                let t = resolve(&mut self.h, Term::var(a.shared[*i]), s);
                corr.push(if self.h.is_ground(t) { t } else { any });
            }
        }
        Ok((plan, corr))
    }

    /// `s` with the aggregate's group variables bound to a cell's key, or
    /// none when the key is not the group `s` asks about.
    fn bind_group(&mut self, a: &Agg, plan: &AggPlan, s: &Subst, key: &[Term]) -> Option<Subst> {
        let mut s2 = s.clone();
        for i in &plan.group {
            s2 = unify(&self.h, Term::var(a.shared[*i]), key[*i], &s2)?;
        }
        Some(s2)
    }

    /// A cell's solution: its group variables bound to its key and its result
    /// unified with its value. A cell with no value yields nothing.
    fn bind_cell(&mut self, a: &Agg, plan: &AggPlan, s: &Subst, key: &[Term], value: CellValue) -> Option<Subst> {
        let CellValue::Value(v) = value else { return None };
        let s2 = self.bind_group(a, plan, s, key)?;
        unify(&self.h, a.result, v, &s2)
    }

    /// NO CELL AT ALL for this correlation: a member was left open, or a
    /// builtin in the inner body failed for an error and dropped a member.
    /// Either way the group is not known, so it has no value — never the value
    /// of the members that survived. Stored, it is a hole on the correlation's
    /// cell key; for whynot, the reason.
    fn open_correlation(&mut self, rid: Sym, a: &Agg, corr: &[Term], keep: bool, reason: Sym) -> Sealed {
        if !keep {
            return Sealed::Open(reason);
        }
        let key = self.h.list(corr);
        let tick = Term::int(self.store.tick as i64);
        let marker = brk!("cell_untimed" => self.h.mkf(self.v.s_cell, &[Term::atom(rid), Term::int(a.at as i64), key]);
                          self.h.mkf(self.v.s_cell, &[Term::atom(rid), Term::int(a.at as i64), tick, key]));
        self.cell_hole(marker, reason);
        Sealed::Kept(Vec::new())
    }

    // ------------------------------------------------------------ thresholds
    //
    // docs/aggregates.md, "The threshold, as built". `at_least(N, X : body)`
    // holds for a group once N distinct projection tuples satisfy the body.
    // That is monotone, so it is asked while its input still grows, inside its
    // own recursion too: a cell is made the first time the group reaches N and
    // is not asked again. Its members are provisional until what it reads is
    // closed; then the Quorum is the first N in the canonical order.

    /// THE THRESHOLD ELEMENT: every group of `s` that has reached N, bound,
    /// with its cell as the premise. A cell is one group at one N: the key is
    /// the shared values, then N, so two Ns never share a verdict.
    ///
    /// Fired on news read inside it (`thr_focus`), it solves only the groups
    /// the news reached, grows their members by the news alone (`ThrAcc`),
    /// and yields only cells reached in this round: an older cell was
    /// concluded from when it was reached.
    fn thr_premise(&mut self, rid: Sym, a: &Agg, s: &Subst, depth: usize) -> Result<Vec<(Subst, PremRef)>, Halt> {
        let (plan, corr) = self.agg_corr(rid, a, s)?;
        let Ok((need, n)) = self.thr_need(rid, a, s, &corr, true) else { return Ok(Vec::new()) };
        let focus = self.thr.focus.clone();
        let touched = match focus.as_ref().and_then(|f| f.get(&(rid, a.at))) {
            Some(f) if !f.wild => match f.by_corr.get(&corr) {
                None => return Ok(Vec::new()),
                Some(gs) if gs.iter().all(|g| g.is_some()) => {
                    let mut gs: Vec<Vec<Term>> = gs.iter().flatten().cloned().collect();
                    gs.sort_by(|x, y| cmp_js(&tuple_text(&self.h, x), &tuple_text(&self.h, y)));
                    gs.dedup();
                    Some((f, gs))
                }
                Some(_) => None,
            },
            _ => None,
        };
        let Some((f, gs)) = touched else {
            return self.thr_full(rid, a, &plan, s, &corr, need, n, depth);
        };
        let mut out = Vec::new();
        for gkey in gs {
            let shared = self.thr_shared(a, &plan, &corr, &gkey);
            let Some(sg) = self.bind_group(a, &plan, s, &shared) else { continue };
            let key = thr_cell_key(shared.clone(), n);
            if let Some(c) = self.memo.thr_cells.get(&(rid, a.at, key.clone().into_boxed_slice())).copied() {
                if self.memo.thr_fresh.contains(&c) {
                    out.push((sg, PremRef::Cell(c)));
                }
                continue;
            }
            let ak = (rid, a.at, shared.into_boxed_slice());
            let round = self.thr.round;
            let grown: Vec<Vec<(Vec<Term>, Vec<ThrMember>)>> = match self.memo.thr_acc.get(&ak) {
                Some(acc) if brk!("thr_acc_frozen" => true; acc.round == round) => Vec::new(),
                Some(_) => {
                    let mut gr = Vec::with_capacity(f.news.len());
                    for (k, keys) in &f.news {
                        gr.push(self.thr_groups(rid, a, &plan, &sg, depth, true, Some((*k, keys)))?.0);
                    }
                    gr
                }
                None => {
                    let full = self.thr_groups(rid, a, &plan, &sg, depth, true, None)?.0;
                    self.memo.thr_acc.insert(ak.clone(), ThrAcc { round, members: HashMap::new() });
                    vec![full]
                }
            };
            let acc = self.memo.thr_acc.get_mut(&ak).ok_or_else(|| Halt::Bug("a threshold group lost its members".into()))?;
            acc.round = round;
            for m in grown.into_iter().flatten().flat_map(|g| g.1) {
                acc.members.entry(m.proj.clone()).or_insert(m);
            }
            if acc.members.len() < need {
                continue;
            }
            let mut ms: Vec<ThrMember> = acc.members.values().cloned().collect();
            ms.sort_by(|x, y| cmp_js(&x.text, &y.text));
            let c = self.thr_reach(rid, a, &plan, s, key, need, ms)?;
            out.push((sg, PremRef::Cell(c)));
        }
        Ok(out)
    }

    /// The threshold solved in full under `s`: every group, every member.
    #[allow(clippy::too_many_arguments)]
    fn thr_full(
        &mut self,
        rid: Sym,
        a: &Agg,
        plan: &AggPlan,
        s: &Subst,
        corr: &[Term],
        need: usize,
        n: Term,
        depth: usize,
    ) -> Result<Vec<(Subst, PremRef)>, Halt> {
        if plan.group.is_empty() {
            let key = thr_cell_key(self.thr_shared(a, plan, corr, &[]), n);
            if let Some(c) = self.memo.thr_cells.get(&(rid, a.at, key.into_boxed_slice())) {
                return Ok(vec![(s.clone(), PremRef::Cell(*c))]);
            }
        }
        let (mut groups, _) = self.thr_groups(rid, a, plan, s, depth, true, None)?;
        if groups.is_empty() && plan.group.is_empty() {
            groups.push((Vec::new(), Vec::new()));
        }
        let mut out = Vec::new();
        for (gkey, members) in groups {
            let key = thr_cell_key(self.thr_shared(a, plan, corr, &gkey), n);
            let c = match self.memo.thr_cells.get(&(rid, a.at, key.clone().into_boxed_slice())) {
                Some(c) => *c,
                None if members.len() < need => continue,
                None => self.thr_reach(rid, a, plan, s, key.clone(), need, members)?,
            };
            if let Some(s2) = self.bind_group(a, plan, s, &key) {
                out.push((s2, PremRef::Cell(c)));
            }
        }
        Ok(out)
    }

    /// A group reaches N: its cell, with the first N members (by text) as
    /// its provisional Quorum until it closes.
    #[allow(clippy::too_many_arguments)]
    fn thr_reach(
        &mut self,
        rid: Sym,
        a: &Agg,
        plan: &AggPlan,
        s: &Subst,
        key: Vec<Term>,
        need: usize,
        members: Vec<ThrMember>,
    ) -> Result<CellId, Halt> {
        let tick = self.store.tick;
        let owner = CellOwner::Body { rule: rid, at: a.at };
        if self.store.find_cell(owner, &key, tick).is_some() {
            let d = self.agg_desc(a, s);
            return Err(Halt::Bug(format!("{} reached twice in one evaluation", self.h.name(d))));
        }
        for _ in 0..need {
            self.charge_row(Some(rid), true)?;
        }
        let named = self.bind_group(a, plan, s, &key).unwrap_or_else(|| s.clone());
        let desc = self.agg_desc(a, &named);
        let provisional = members
            .into_iter()
            .take(need)
            .map(|m| {
                let mut ds = m.derivs.into_iter().map(|d| d.1);
                let prems = ds.next().unwrap_or_default();
                NewMember { proj: m.proj.into_boxed_slice(), value: Term::int(1), height: 0, prems, others: ds.collect() }
            })
            .collect();
        let c = self.store.add_cell(NewCell {
            owner,
            op: AggOp::AtLeast,
            key: key.clone().into_boxed_slice(),
            value: CellValue::Value(Term::atom(self.v.a_true)),
            height: 0,
            tick,
            desc,
            members: provisional,
            seals: Vec::new(),
        });
        self.memo.thr_cells.insert((rid, a.at, key.into_boxed_slice()), c);
        self.memo.thr_open.push((c, need));
        self.memo.thr_fresh.insert(c);
        Ok(c)
    }

    /// What the round's news touched inside `r`'s thresholds: for each inner
    /// positive literal with news, the news joined with the body's other
    /// positive literals, which is every solution the news can take part in
    /// and more; the shared values each one binds.
    fn thr_focus_of(&mut self, r: &Rc<ERule>, cur: &Front) -> Result<HashMap<(Sym, u32), ThrFocus>, Halt> {
        let mut out = HashMap::new();
        for b in &r.plan {
            let BodyElem::Agg(a) = b else { continue };
            if a.op != AggOp::AtLeast {
                continue;
            }
            let plan = self.agg_plans.get(&(r.id, a.at)).cloned().ok_or_else(|| Halt::Bug("a threshold with no plan".into()))?;
            let mut f = ThrFocus { news: Vec::new(), by_corr: HashMap::new(), wild: false };
            for (k, i) in plan.inner_order.iter().enumerate() {
                let BodyElem::Pos(l) = &a.body[*i] else { continue };
                let Some(keys) = cur.by_rel.get(&l.rel) else { continue };
                f.news.push((k, keys.clone()));
                let mut probe = vec![BodyElem::Pos(l.clone())];
                probe.extend(plan.inner_order.iter().filter(|j| *j != i).filter_map(|j| match &a.body[*j] {
                    BodyElem::Pos(m) => Some(BodyElem::Pos(m.clone())),
                    _ => None,
                }));
                for sol in self.solve_body(&probe, Subst::new(), 1, Some((0, keys)), None)? {
                    self.bump_steps()?;
                    let mut val = |ix: &[usize]| -> Option<Vec<Term>> {
                        let ts: Vec<Term> = ix.iter().map(|x| resolve(&mut self.h, Term::var(a.shared[*x]), &sol.s)).collect();
                        ts.iter().all(|t| self.h.is_ground(*t)).then_some(ts)
                    };
                    let (corr, group) = (val(&plan.corr), val(&plan.group));
                    match corr {
                        Some(c) => f.by_corr.entry(c).or_default().push(group),
                        None => f.wild = true,
                    }
                }
            }
            if !f.news.is_empty() {
                out.insert((r.id, a.at), f);
            }
        }
        Ok(out)
    }

    /// N under `s`, and N as written there: an integer, at most 0 being
    /// reached by no member at all. Anything else is `agg_type_error`, a hole
    /// on the cell of the correlation at that N.
    fn thr_need(&mut self, rid: Sym, a: &Agg, s: &Subst, corr: &[Term], keep: bool) -> Result<(usize, Term), Sym> {
        let n = resolve(&mut self.h, a.result, s);
        match n.kind() {
            TermK::Int(k) => Ok((brk!("thr_n_minus_one" => (k - 1).max(0); k.max(0)) as usize, n)),
            _ => {
                let r = self.v.agg_type_reason;
                let mut key = corr.to_vec();
                key.push(n);
                brk!("thr_no_hole" => { let _ = (key, keep); }; { self.open_correlation(rid, a, &key, keep, r); });
                Err(r)
            }
        }
    }

    /// A THRESHOLD UNDER EVERY COMPLETION of what holes left out
    /// (docs/aggregates.md, "Shrugs, as built"): for each group under `s`,
    /// the distinct members that hold for certain (facts, no negation that
    /// could read an unknown) and those that could hold (over the facts and
    /// the unknowns, `poison_solve_plan`), none when a member's value or the
    /// group's is not known. Reached if the certain ones reach N, decided
    /// short if even every possible one does not, else a shrug. No member at
    /// all, certain or possible, is a group with none: decided short. An
    /// empty list is no verdict (no plan, or N not a number).
    #[allow(clippy::type_complexity)]
    fn thr_verdicts(&mut self, rid: Sym, a: &Agg, s: &Subst) -> Result<Vec<ThrVerdict>, Halt> {
        let Some(plan) = self.agg_plans.get(&(rid, a.at)).cloned() else { return Ok(Vec::new()) };
        let n = match resolve(&mut self.h, a.result, s).kind() {
            TermK::Int(k) => k.max(0) as usize,
            _ => return Ok(Vec::new()),
        };
        let inner: Vec<BodyElem> = plan.inner_order.iter().map(|i| a.body[*i].clone()).collect();
        let outer: Vec<Sym> = self.lat.cell_rels().collect();
        // the threshold sees of `s` its shared variables only: an inner
        // variable an unknown bound is a member, not a group
        let mut base = Subst::new();
        for v in &a.shared {
            let t = resolve(&mut self.h, Term::var(*v), s);
            if self.h.is_ground(t) {
                if let Some(b) = unify(&self.h, Term::var(*v), t, &base) {
                    base = b;
                }
            }
        }
        let s = &base;
        let strict = std::mem::replace(&mut self.wfs.strict_neg, true);
        let firing = std::mem::replace(&mut self.firing, false);
        let known = self.solve_body(&inner, s.clone(), 1, None, None);
        self.wfs.strict_neg = strict;
        self.firing = firing;
        let known = known?;
        let possible = self.poison_solve_plan(&inner, &outer, usize::MAX, s.clone())?;
        let shared: Vec<Term> = a.shared.iter().map(|v| Term::var(*v)).collect();
        type Group = (Vec<Term>, Subst, HashSet<Vec<Term>>, Option<HashSet<Vec<Term>>>);
        let mut groups: Vec<Group> = Vec::new();
        let at = |e: &mut Eval, groups: &mut Vec<Group>, g: Vec<Term>, _: &Subst| -> usize {
            if let Some(p) = groups.iter().position(|x| x.0 == g) {
                return p;
            }
            let mut sg = base.clone();
            for (v, t) in a.shared.iter().zip(g.iter()) {
                if let Some(s2) = unify(&e.h, Term::var(*v), *t, &sg) {
                    sg = s2;
                }
            }
            groups.push((g, sg, HashSet::new(), Some(HashSet::new())));
            groups.len() - 1
        };
        for sol in &known {
            let g: Vec<Term> = shared.iter().map(|t| resolve(&mut self.h, *t, &sol.s)).collect();
            let proj: Vec<Term> = a.vals.iter().map(|t| resolve(&mut self.h, *t, &sol.s)).collect();
            let k = at(self, &mut groups, g, &sol.s);
            groups[k].2.insert(proj);
        }
        let mut all_open = false;
        for ps in &possible {
            let g: Vec<Term> = shared.iter().map(|t| resolve(&mut self.h, *t, ps)).collect();
            let proj: Vec<Term> = a.vals.iter().map(|t| resolve(&mut self.h, *t, ps)).collect();
            let open = |e: &Eval, ts: &[Term]| ts.iter().any(|t| !e.h.is_ground(*t) || e.unk.holds_unknown(&e.h, &e.v, *t));
            if open(self, &g) {
                all_open = true;
                continue;
            }
            let wide = open(self, &proj);
            let k = at(self, &mut groups, g, ps);
            if wide {
                groups[k].3 = None;
            } else if let Some(set) = &mut groups[k].3 {
                set.insert(proj);
            }
        }
        if all_open {
            for x in groups.iter_mut() {
                x.3 = None;
            }
        } else if groups.is_empty() && brk!("shrug_thr_empty_undecided" => false; true) {
            // no member under any completion: the group `s` names (the
            // correlation's, or none at all) is short of any N above zero
            groups.push((Vec::new(), base.clone(), HashSet::new(), Some(HashSet::new())));
        }
        Ok(groups
            .into_iter()
            .map(|(_, sg, known, possible)| {
                let upper = possible.map(|p| p.union(&known).count());
                (sg, known, upper, n)
            })
            .collect())
    }

    /// Is the threshold decided short under `s`, whatever the unknowns are?
    fn thr_short(&mut self, rid: Sym, a: &Agg, s: &Subst) -> Result<bool, Halt> {
        let vs = self.thr_verdicts(rid, a, s)?;
        Ok(!vs.is_empty() && vs.iter().all(|(_, known, upper, n)| known.len() < *n && upper.is_some_and(|u| u < *n)))
    }

    /// The groups under `s` a negation's unknown leaves neither reached nor
    /// short, each with every unknown the negations of its members that are
    /// not certain read: any of them could decide it.
    fn thr_uncertain(&mut self, rid: Sym, a: &Agg, s: &Subst) -> Result<Vec<(Subst, Unknown)>, Halt> {
        if !a.body.iter().any(|b| matches!(b, BodyElem::Neg(l) if self.lat.carry.lat_unknown_rel.contains_key(&l.rel))) {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for (sg, known, upper, n) in self.thr_verdicts(rid, a, s)? {
            if known.len() >= n || upper.is_some_and(|u| u < n) {
                continue;
            }
            let us = self.thr_member_unknowns(rid, a, &sg, &known, true)?;
            let us = brk!("shrug_thr_first_root" => { let mut us = us; us.truncate(1); us }; us);
            out.extend(us.into_iter().map(|u| (sg.clone(), u)));
        }
        Ok(out)
    }

    /// Every unknown the threshold's groups under `s` that are neither
    /// reached nor short rest on: what the members not certain read.
    fn thr_open_unknowns(&mut self, rid: Sym, a: &Agg, s: &Subst) -> Result<Vec<Unknown>, Halt> {
        let mut out: Vec<Unknown> = Vec::new();
        for (sg, known, upper, n) in self.thr_verdicts(rid, a, s)? {
            if known.len() >= n || upper.is_some_and(|u| u < n) {
                continue;
            }
            for u in self.thr_member_unknowns(rid, a, &sg, &known, false)? {
                if !out.contains(&u) {
                    out.push(u);
                }
            }
        }
        Ok(out)
    }

    fn closed_lattice_halt(&self, rel: Sym) -> Halt {
        let msg = format!("the lattice {} received a contribution after it closed", self.h.name(rel));
        match self.mode {
            Mode::Strata => Halt::reject(format!("{msg}: the stratum table ranks it below a relation it reads")),
            Mode::Rounds => Halt::Bug(msg),
        }
    }

    /// The unknowns the possible members of the group `sg` that are not
    /// `known` read, in the order found: through its negations only
    /// (`negs_only`), or through its positive literals too.
    fn thr_member_unknowns(&mut self, rid: Sym, a: &Agg, sg: &Subst, known: &HashSet<Vec<Term>>, negs_only: bool) -> Result<Vec<Unknown>, Halt> {
        let Some(plan) = self.agg_plans.get(&(rid, a.at)).cloned() else { return Ok(Vec::new()) };
        let inner: Vec<BodyElem> = plan.inner_order.iter().map(|i| a.body[*i].clone()).collect();
        let outer: Vec<Sym> = self.lat.cell_rels().collect();
        let mut out: Vec<Unknown> = Vec::new();
        for ps in self.poison_solve_plan(&inner, &outer, usize::MAX, sg.clone())? {
            let proj: Vec<Term> = a.vals.iter().map(|t| resolve(&mut self.h, *t, &ps)).collect();
            if known.contains(&proj) {
                continue;
            }
            for b in &inner {
                let (l, neg) = match b {
                    BodyElem::Neg(l) => (l, true),
                    BodyElem::Pos(l) if !negs_only => (l, false),
                    _ => continue,
                };
                for u in self.unknown_cands(l, &ps) {
                    let spread = self.lat.carry.spread.contains(&u) || (!neg && self.lat.carry.unknown.contains_key(&u) && !matches!(u, Unknown::Tuple(..)));
                    if spread && !out.contains(&u) && self.unknown_binds(l, &u, &ps).is_some() {
                        out.push(u);
                    }
                }
            }
        }
        Ok(out)
    }

    /// Every shared variable's value, in `shared` order.
    fn thr_shared(&self, a: &Agg, plan: &AggPlan, corr: &[Term], gkey: &[Term]) -> Vec<Term> {
        let mut key: Vec<Term> = vec![Term::int(0); a.shared.len()];
        for (n, i) in plan.corr.iter().enumerate() {
            key[*i] = corr[n];
        }
        for (n, i) in plan.group.iter().enumerate() {
            key[*i] = gkey[n];
        }
        key
    }

    /// The members of a threshold under `s`, by group: each distinct
    /// projection tuple once, with every distinct derivation; groups and
    /// members in key order. `front_at` keeps only the solutions that read
    /// the news there. A solution a builtin dropped for an error, or one left
    /// open, is no member — a threshold is a lower bound, which a member
    /// missing can never make true — and the reason comes back for whynot.
    #[allow(clippy::type_complexity, clippy::too_many_arguments)]
    fn thr_groups(
        &mut self,
        rid: Sym,
        a: &Agg,
        plan: &AggPlan,
        s: &Subst,
        depth: usize,
        keep: bool,
        front_at: Option<(usize, &IdSet)>,
    ) -> Result<(Vec<(Vec<Term>, Vec<ThrMember>)>, Option<Sym>), Halt> {
        let (cands, dropped) = self.inner_cands(rid, a, plan, s, depth, keep, front_at, false)?;
        let mut groups: Vec<(Vec<Term>, Vec<ThrMember>)> = Vec::with_capacity(cands.len());
        for (group, cs) in cands {
            let mut pidx: HashMap<Vec<Term>, usize> = HashMap::new();
            let mut ms: Vec<ThrMember> = Vec::new();
            for c in cs {
                let j = match pidx.get(&c.proj) {
                    Some(j) => *j,
                    None => {
                        pidx.insert(c.proj.clone(), ms.len());
                        let text = tuple_text(&self.h, &c.proj);
                        ms.push(ThrMember { proj: c.proj, text, derivs: Vec::new() });
                        ms.len() - 1
                    }
                };
                ms[j].derivs.push((c.sig, c.prems));
            }
            for m in &mut ms {
                m.derivs.sort_by(|x, y| cmp_js(&x.0, &y.0));
                brk!("thr_one_deriv" => m.derivs.truncate(1); m.derivs.dedup_by(|x, y| x.0 == y.0));
            }
            ms.sort_by(|x, y| cmp_js(&x.text, &y.text));
            groups.push((group, ms));
        }
        let mut keyed: Vec<(String, (Vec<Term>, Vec<ThrMember>))> =
            groups.into_iter().map(|g| (tuple_text(&self.h, &g.0), g)).collect();
        keyed.sort_by(|x, y| cmp_js(&x.0, &y.0));
        Ok((keyed.into_iter().map(|x| x.1).collect(), dropped))
    }

    /// THE INNER BODY SOLVED, for every aggregate: under `s`, only the
    /// solutions reading the news at `front_at` when it is given, one `Cand`
    /// each, grouped, groups in the order first seen. A builtin that failed
    /// for an error, or a solution left open, is the reason returned — under
    /// `hole` at once and with nothing else, the group being unknown (count,
    /// sum, min, max, or, and); otherwise that solution is dropped and the
    /// rest kept (a threshold). Under `keep` each solution is a step, and a
    /// row too under `hole`.
    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn inner_cands(
        &mut self,
        rid: Sym,
        a: &Agg,
        plan: &AggPlan,
        s: &Subst,
        depth: usize,
        keep: bool,
        front_at: Option<(usize, &IdSet)>,
        hole: bool,
    ) -> Result<(Vec<(Vec<Term>, Vec<Cand>)>, Option<Sym>), Halt> {
        let inner: Vec<BodyElem> = plan.inner_order.iter().map(|i| a.body[*i].clone()).collect();
        // whynot's cell asks nothing of the world: no rule id, so no hole.
        let outer = self.fault.take();
        let sols = self.solve_body(&inner, s.clone(), depth + 1, front_at, keep.then_some(rid));
        let mut fault = self.fault.take();
        self.fault = if hole { outer.or(fault) } else { outer };
        let sols = sols?;
        if hole && fault.is_some() {
            return Ok((Vec::new(), fault));
        }
        // a member's premises, in the order the body was WRITTEN
        let mut back = vec![0usize; plan.inner_order.len()];
        for (k, i) in plan.inner_order.iter().enumerate() {
            back[*i] = k;
        }
        let mut groups: Vec<(Vec<Term>, Vec<Cand>)> = Vec::new();
        let mut gidx: HashMap<Vec<Term>, usize> = HashMap::new();
        for sol in sols {
            if keep {
                self.bump_steps()?;
                if hole {
                    self.charge_row(Some(rid), true)?;
                }
            }
            let group: Vec<Term> = plan.group.iter().map(|i| resolve(&mut self.h, Term::var(a.shared[*i]), &sol.s)).collect();
            // quantile's percent and rank's subject are read, not projected
            let mut proj: Vec<Term> = a.vals[brk!("hol_param_projected" => 0; a.params())..].iter().map(|t| resolve(&mut self.h, *t, &sol.s)).collect();
            proj.extend(a.keys.iter().map(|t| resolve(&mut self.h, *t, &sol.s)).collect::<Vec<_>>());
            let proj = a.plain_keys(&self.h, proj);
            if !group.iter().chain(proj.iter()).all(|t| self.h.is_ground(*t)) {
                fault.get_or_insert(self.v.agg_open_reason);
                if hole {
                    return Ok((Vec::new(), fault));
                }
                continue;
            }
            let prems: Vec<PremRef> = back.iter().map(|k| sol.prems[*k]).collect();
            let mut ps: Vec<String> = prems.iter().map(|p| self.store.prem_text(&self.h, *p)).collect();
            ps.sort_by(|x, y| cmp_js(x, y));
            let sig = ps.join("; ");
            let g = *gidx.entry(group.clone()).or_insert_with(|| {
                groups.push((group.clone(), Vec::new()));
                groups.len() - 1
            });
            groups[g].1.push(Cand { proj, prems, sig });
        }
        Ok((groups, fault))
    }

    /// CLOSE THE QUORUMS whose conclusion and input are closed before level
    /// `lv` (every one at `i64::MAX`). Each is asked again over the closed
    /// relations for all its members; the members' facts and the quorums are
    /// given heights together (`Store::quorum_heights`), since a member may
    /// rest on a conclusion another quorum supports; the Quorum is the first
    /// N by height, then projection (`cell::quorum`); then it is reflected.
    fn close_thresholds_below(&mut self, lv: i64, then_propagate: bool) -> Result<(), Halt> {
        if self.memo.thr_open.is_empty() {
            return Ok(());
        }
        let closed = |e: &Eval, rel: Sym| match e.round_of.get(&rel) {
            Some(r) => (*r as i64) < lv,
            None => !e.derived_rels.contains(&rel),
        };
        let mut due: Vec<(CellId, usize)> = Vec::new();
        let mut rest: Vec<(CellId, usize)> = Vec::new();
        // Kept open until each is resealed: a wall that falls in between
        // leaves them to the cut, which closes them.
        for (c, need) in self.memo.thr_open.clone() {
            let CellOwner::Body { rule, at } = self.store.cell(c).owner;
            let plan = self.agg_plans.get(&(rule, at)).cloned().ok_or_else(|| Halt::Bug("a quorum with no plan".into()))?;
            let head = self.rule_of(rule).map(|r| r.clause.head.rel);
            let ok = lv == i64::MAX || (head.is_some_and(|h| closed(self, h)) && plan.rels.iter().all(|r| closed(self, *r)));
            if ok {
                due.push((c, need));
            } else {
                rest.push((c, need));
            }
        }
        if due.is_empty() {
            return Ok(());
        }
        let mut all: Vec<Vec<ThrMember>> = Vec::with_capacity(due.len());
        for (c, _) in &due {
            let r = self.store.cell(*c).clone();
            let CellOwner::Body { rule, at } = r.owner;
            let er = self.rule_of(rule).ok_or_else(|| Halt::Bug("a quorum's rule is gone".into()))?;
            let Some(BodyElem::Agg(a)) = er.clause.body.get(at as usize - 1) else {
                return Err(Halt::Bug("a quorum's owner is no threshold".into()));
            };
            let plan = self.agg_plans[&(rule, at)].clone();
            let mut sub = Subst::new();
            for (i, v) in a.shared.iter().enumerate() {
                sub = unify(&self.h, Term::var(*v), r.key[i], &sub).ok_or_else(|| Halt::Bug("a quorum's key does not bind".into()))?;
            }
            let (groups, _) = self.thr_groups(rule, a, &plan, &sub, 0, true, None)?;
            all.push(groups.into_iter().next().map(|g| g.1).unwrap_or_default());
        }
        let forbidden: HashSet<CellId> = rest.iter().map(|x| x.0).collect();
        let prems: Vec<Vec<Vec<Vec<PremRef>>>> =
            all.iter().map(|ms| ms.iter().map(|m| m.derivs.iter().map(|d| d.1.clone()).collect()).collect()).collect();
        self.memo.height_memo.clear();
        let hs = match self.store.quorum_heights(&due, &prems, &forbidden, &mut self.memo.height_memo) {
            Ok(hs) => hs,
            Err(f) => {
                return Err(Halt::Bug(format!("{} rests on a quorum that is not closing with it", self.store.key(&self.h, f))))
            }
        };
        for (i, (c, need)) in due.iter().enumerate() {
            let found: Vec<(usize, u32, usize)> =
                (0..all[i].len()).filter_map(|j| hs[i][j].map(|(h, k)| (j, h, k))).collect();
            let ranked: Vec<(u32, String)> = found.iter().map(|(j, h, _)| (*h, all[i][*j].text.clone())).collect();
            let Some(pick) = quorum(&ranked, *need) else {
                let d = self.store.cell(*c).desc;
                return Err(Halt::Bug(format!("{} was reached and has fewer than {need} founded members when it closes", self.h.name(d))));
            };
            let members: Vec<NewMember> = pick
                .iter()
                .map(|k| {
                    // the least derivation at the member's least height
                    let (j, h, d) = found[*k];
                    let m = &all[i][j];
                    let others = brk!("keep_first_derivation" => Vec::new();
                        m.derivs.iter().enumerate().filter(|(e, _)| *e != d).map(|(_, x)| x.1.clone()).collect());
                    NewMember { proj: m.proj.clone().into_boxed_slice(), value: Term::int(1), height: h, prems: m.derivs[d].1.clone(), others }
                })
                .collect();
            let height = members.iter().map(|m| m.height).max().unwrap_or(0);
            brk!("thr_no_close" => { let _ = (members, height); }; self.store.reseal_cell(*c, members, height));
            self.reflect_cell(*c)?;
        }
        self.memo.thr_open = rest;
        if then_propagate {
            let front = std::mem::take(&mut self.cur_front);
            if !front.keys.is_empty() {
                self.propagate(front)?;
                self.lattice_settle(false)?;
            }
        }
        Ok(())
    }
    /// Solve the inner body, bucket the solutions into groups and members,
    /// fold each group, and seal a cell per group.
    #[allow(clippy::too_many_arguments)]
    fn seal_cells(
        &mut self,
        rid: Sym,
        a: &Agg,
        plan: &AggPlan,
        s: &Subst,
        corr: &[Term],
        depth: usize,
        keep: bool,
    ) -> Result<Sealed, Halt> {
        if (!a.rank_tuple() && a.vals.len() <= a.params()) || (a.rank_tuple() && a.keys.len() != a.vals.len()) {
            return Err(Halt::Bug(format!("safety.rofl let {} through with no value after its first term", a.op.name())));
        }
        // what unknowns might add to or take from the groups: a group sealed
        // under them is its own, never shared (`reach_of`)
        let reach = if keep { std::mem::take(&mut self.cells.agg_reach) } else { Vec::new() };
        let share = if keep && reach.is_empty() { self.hol_share_key(rid, a, plan, corr) } else { None };
        match share.as_ref().and_then(|k| self.memo.hol_shared.get(k)).cloned() {
            Some(HolShared::Open(reason)) => {
                self.cells.agg_opened.insert((rid, a.at, corr.to_vec().into_boxed_slice()));
                return Ok(self.open_correlation(rid, a, corr, keep, reason));
            }
            Some(HolShared::Groups(gs)) => return self.seal_shared(rid, a, plan, s, corr, &gs),
            None => {}
        }
        let (found, fault) = self.inner_cands(rid, a, plan, s, depth, keep, None, true)?;
        if let Some(reason) = brk!("inner_fault" => fault.filter(|_| false); fault) {
            if keep {
                self.cells.agg_opened.insert((rid, a.at, corr.to_vec().into_boxed_slice()));
            }
            if let Some(k) = share {
                self.memo.hol_shared.insert(k, HolShared::Open(reason));
            }
            return Ok(self.open_correlation(rid, a, corr, keep, reason));
        }
        let (cands, groups, values, reuse) = self.ds.cell_groups(&self.h, &self.store, rid, a, plan, corr, keep, &reach, found);
        let withdrawn = self.h.intern("support_withdrawn");
        let mut holes = Unsettled::default();
        let index = PossIndex::of(&reach);
        if plan.empty_zero && !plan.group.is_empty() {
            return Err(Halt::Bug("safety.rofl says empty-zero for a grouping aggregate".into()));
        }
        let dedup = brk!("solutions" => false, "min_by_value" => true; plan.op.dedup_by_projection());
        let mut sealed: Vec<(Vec<Term>, NewCell)> = Vec::new();
        let mut sorts: Vec<(Box<[Term]>, Result<Sorted, Sym>)> = Vec::new();
        let cx = AggCtx { rid, a, s, plan, corr, reach: &reach, index: &index, cands: &cands, values: &values, withdrawn };
        for (gkey, idxs) in groups {
            let (reps, alts) = self.group_reps(dedup, cx.cands, idxs);
            let ord = self.group_order(&cx, dedup, &reps)?;
            let (mut value, mut kept, sorted) = self.fold_group(&cx, &ord, &reps);
            if let Some(sorted) = sorted {
                sorts.push((gkey.clone().into_boxed_slice(), sorted));
            }
            value = self.settle_reach(&cx, &gkey, &reps, &ord.order, sealed.len(), value, &mut kept, &mut holes);
            let (members, height) = Self::group_members(&cx, &reps, &ord.hs, &alts, kept, &value);
            sealed.push(self.new_cell(&cx, &gkey, value, members, height)?);
        }
        if !keep {
            return Ok(Sealed::Ephemeral(sealed.into_iter().map(|(k, c)| (k, c.value, c.members.len())).collect()));
        }
        let carried = (self.shrug.carry_src.take(), std::mem::take(&mut self.wfs.carry_more));
        let mut ids = self.seal_new_cells(sealed, holes)?;
        // a possible whose group is not known could make a group of any key
        // it leaves open: a hole on the correlation, beside its sealed groups
        let mut open: Vec<Unknown> = Vec::new();
        for p in reach.iter().filter(|p| !p.exact() && brk!("label_open_correlation" => true; !p.labeled_open())) {
            if !open.contains(&p.u) {
                open.push(p.u.clone());
            }
        }
        if let Some(u) = open.first() {
            self.shrug.carry_src = Some(Node::Unk(u.clone()));
            self.wfs.carry_more = open[1..].iter().cloned().map(Node::Unk).collect();
            self.open_correlation(rid, a, corr, true, withdrawn);
        }
        (self.shrug.carry_src, self.wfs.carry_more) = carried;
        if let Some(k) = share {
            let gs: Vec<SortedGroup> =
                sorts.into_iter().zip(ids.iter()).map(|((g, x), c)| (g, *c, x)).collect();
            self.memo.hol_shared.insert(k, HolShared::Groups(gs.into()));
        }
        if brk!("ds_wide_unlisted" => false; true) {
            ids.extend(reuse);
        }
        self.keyed_cells(ids)
    }

    fn group_reps(&self, dedup: bool, cands: &[Cand], idxs: Vec<usize>) -> (Vec<usize>, HashMap<usize, Vec<usize>>) {
        // one representative per identity: the least signature wins
        let least = |j: usize, i: usize| brk!("first_rep" => true; cmp_js(&cands[j].sig, &cands[i].sig) != std::cmp::Ordering::Greater);
        // the other derivations of a representative's identity, by signature
        let mut alts: HashMap<usize, Vec<usize>> = HashMap::new();
        let reps: Vec<usize> = if dedup {
            let mut by_proj: HashMap<Vec<Term>, usize> = HashMap::new();
            let mut all: HashMap<Vec<Term>, Vec<usize>> = HashMap::new();
            for i in idxs {
                let id = brk!("sum_by_value" => cands[i].proj[..1].to_vec(); cands[i].proj.clone());
                all.entry(id.clone()).or_default().push(i);
                match by_proj.get(&id) {
                    Some(&j) if least(j, i) => {}
                    _ => {
                        by_proj.insert(id, i);
                    }
                }
            }
            for (id, rep) in &by_proj {
                let mut rest: Vec<usize> = all[id].iter().copied().filter(|i| cands[*i].sig != cands[*rep].sig).collect();
                rest.sort_by(|x, y| cmp_js(&cands[*x].sig, &cands[*y].sig));
                rest.dedup_by(|x, y| cands[*x].sig == cands[*y].sig);
                alts.insert(*rep, rest);
            }
            by_proj.into_values().collect()
        } else {
            let mut by_sig: HashMap<&str, usize> = HashMap::new();
            for i in idxs {
                by_sig.entry(cands[i].sig.as_str()).or_insert(i);
            }
            by_sig.into_values().collect()
        };
        (reps, alts)
    }

    fn group_order(&mut self, cx: &AggCtx, dedup: bool, reps: &[usize]) -> Result<GroupOrder, Halt> {
        let AggCtx { a, cands, .. } = *cx;
        // HEIGHTS, then the canonical order: height, then the projection
        // (a Group) or the signature (a Best).
        let mut hs: Vec<u32> = Vec::with_capacity(reps.len());
        for i in reps {
            hs.push(self.member_height(&cands[*i].prems)?);
        }
        let keys: Vec<String> = reps
            .iter()
            .map(|i| if dedup { tuple_text(&self.h, &cands[*i].proj) } else { cands[*i].sig.clone() })
            .collect();
        let mut order: Vec<usize> = (0..reps.len()).collect();
        brk!("order_proj" => order.sort_by(|x, y| cmp_js(&keys[*x], &keys[*y]));
             order.sort_by(|x, y| hs[*x].cmp(&hs[*y]).then_with(|| cmp_js(&keys[*x], &keys[*y]))));
        // A RANK OVER A TUPLE lists its members in the tuple's own order
        let rdesc = a.rank_desc(&self.h);
        let katoms: Vec<Result<Vec<KeyAtom>, Sym>> = if a.rank_tuple() {
            reps.iter().map(|i| key_atoms(&self.h, &self.v, &cands[*i].proj)).collect()
        } else {
            Vec::new()
        };
        if a.rank_tuple() && brk!("rank_members_unordered" => false; katoms.iter().all(|k| k.is_ok())) {
            order.sort_by(|x, y| {
                let (kx, ky) = (katoms[*x].as_ref().unwrap(), katoms[*y].as_ref().unwrap());
                rank_cmp(&rdesc, kx, ky).then_with(|| hs[*x].cmp(&hs[*y])).then_with(|| cmp_js(&keys[*x], &keys[*y]))
            });
        }
        Ok(GroupOrder { hs, order, rdesc, katoms })
    }

    fn fold_group(&mut self, cx: &AggCtx, ord: &GroupOrder, reps: &[usize]) -> (CellValue, Vec<usize>, Option<Result<Sorted, Sym>>) {
        let AggCtx { a, s, plan, values, .. } = *cx;
        let GroupOrder { order, rdesc, katoms, .. } = ord;
        let mut sorted_out = None;
        // THE FOLD, checked. A wrong type or an overflow poisons the group:
        // a hole, and no value.
        let mut acc = None;
        let mut kept: Vec<usize> = Vec::new();
        let mut poison: Option<Sym> = None;
        // A HOLISTIC GROUP IS RECOMPUTED WHOLE: every member is kept, and
        // the value is a function of their sorted values (`AggOp::holistic`),
        // with quantile's percent or rank's subject read under `s`.
        let holistic = plan.op.class() == Class::Holistic;
        if holistic && a.rank_tuple() {
            let subject: Vec<Term> = a.vals.iter().map(|t| resolve(&mut self.h, *t, s)).collect();
            let subject = key_atoms(&self.h, &self.v, &subject);
            let sorted = katoms.iter().cloned().collect::<Result<Vec<_>, Sym>>().map(|ks| Sorted::of_keys(rdesc.clone(), ks));
            let value = match (&sorted, &subject) {
                (Err(r), _) | (Ok(_), Err(r)) => Err(*r),
                (Ok(g), Ok(sj)) => Ok(g.rank_of(sj)),
            };
            match value {
                Ok(x) => acc = x,
                Err(r) => poison = Some(r),
            }
            sorted_out = Some(sorted);
            kept = order.clone();
        } else if holistic {
            let param = if plan.op.params() == 0 {
                Ok(None)
            } else {
                match resolve(&mut self.h, a.vals[0], s).kind() {
                    TermK::Int(n) => Ok(Some(Val::Int(n as i128))),
                    _ => Err(self.v.agg_type_reason),
                }
            };
            let xs: Result<Vec<Val>, Sym> = order.iter().map(|o| plan.op.lift(&self.v, values[reps[*o]])).collect();
            let sorted = xs.and_then(|xs| Sorted::of(&self.v, &xs));
            let value = match (&sorted, &param) {
                (Err(r), _) | (Ok(_), Err(r)) => Err(*r),
                (Ok(g), Ok(p)) => plan.op.holistic_sorted(&self.v, *p, g),
            };
            match value {
                Ok(x) => acc = x,
                Err(r) => poison = Some(r),
            }
            sorted_out = Some(sorted);
            kept = brk!("hol_best_only" => order.iter().copied().filter(|o| acc.is_some_and(|x| plan.op.lift(&self.v, values[reps[*o]]) == Ok(x))).collect(); order.clone());
        }
        for o in order.iter().filter(|_| !holistic) {
            let x = match plan.op.lift(&self.v, values[reps[*o]]) {
                Ok(x) => x,
                Err(r) => {
                    poison = Some(r);
                    break;
                }
            };
            match plan.op.insert(&self.v, acc, x) {
                Err(r) => {
                    poison = Some(r);
                    break;
                }
                Ok(Step::Improved(n)) => {
                    acc = Some(n);
                    brk!("best_all" => ();
                    if plan.op.class() == Class::IdempotentOrder {
                        kept.clear();
                    });
                    kept.push(*o);
                }
                Ok(Step::Tied) | Ok(Step::Unchanged) if plan.op.class() == Class::Invertible => kept.push(*o),
                Ok(Step::Tied) => kept.push(*o),
                Ok(Step::Unchanged) => brk!("best_all" => kept.push(*o); {}),
            }
        }
        if poison.is_none() {
            match plan.op.finish(&self.v, acc) {
                Ok(x) => acc = x,
                Err(r) => poison = Some(r),
            }
        }
        let value = match (poison, acc) {
            (Some(r), _) => CellValue::Hole(r),
            (None, Some(x)) => CellValue::Value(plan.op.lower(&mut self.h, &self.v, x)),
            (None, None) if brk!("empty_none" => plan.empty_zero && false; plan.empty_zero) => {
                CellValue::Value(plan.op.lower(&mut self.h, &self.v, plan.op.identity().unwrap()))
            }
            (None, None) => CellValue::Empty,
        };
        if poison.is_some() {
            kept = order.clone();
        }
        (value, kept, sorted_out)
    }

    #[allow(clippy::too_many_arguments)]
    fn settle_reach(
        &mut self,
        cx: &AggCtx,
        gkey: &[Term],
        reps: &[usize],
        order: &[usize],
        at: usize,
        value: CellValue,
        kept: &mut Vec<usize>,
        holes: &mut Unsettled,
    ) -> CellValue {
        let AggCtx { a, s, plan, reach, index, cands, values, withdrawn, .. } = *cx;
        let mut value = value;
        if !reach.is_empty() {
            let projs: Vec<&[Term]> = reps.iter().map(|i| cands[*i].proj.as_slice()).collect();
            let vals: Vec<Term> = reps.iter().map(|i| values[*i]).collect();
            let param = self.agg_param(a, s);
            let rk = self.rank_key(a, s);
            let mine = index.at(reach, gkey);
            let us = self.reach_of(plan.op, param, rk.as_ref(), &projs, &vals, value, &mine);
            if !us.is_empty() {
                // where every unknown it rests on is a label and exists for certain, the group is decided by
                // what each value the labels could be gives it ("Labeled unknowns")
                let regions = if rk.is_none() && matches!(value, CellValue::Value(_) | CellValue::Empty) && brk!("label_regions_off" => false; true) {
                    self.region_decide(plan.op, param, a, gkey, &projs, &vals, &mine)
                } else {
                    labeled::Regions::No
                };
                match regions {
                    labeled::Regions::Decided(x, by) => {
                        value = CellValue::Value(x);
                        holes.decided.insert(at, by);
                    }
                    labeled::Regions::Cond(c) => {
                        value = CellValue::Hole(withdrawn);
                        *kept = order.to_vec();
                        holes.conds.insert(at, c);
                        holes.reached.insert(at, us);
                    }
                    labeled::Regions::Capped(n) => {
                        value = CellValue::Hole(self.h.intern("regions_capped"));
                        *kept = order.to_vec();
                        holes.capped.insert(at, n);
                    }
                    labeled::Regions::No => {
                        value = CellValue::Hole(withdrawn);
                        *kept = order.to_vec();
                        holes.reached.insert(at, us);
                    }
                }
            }
        }
        value
    }

    fn group_members(cx: &AggCtx, reps: &[usize], hs: &[u32], alts: &HashMap<usize, Vec<usize>>, kept: Vec<usize>, value: &CellValue) -> (Vec<NewMember>, u32) {
        let AggCtx { cands, values, .. } = *cx;
        let mut members: Vec<NewMember> = Vec::with_capacity(kept.len());
        brk!("phantom" => if kept.is_empty() && matches!(value, CellValue::Value(_)) {
            members.push(NewMember { proj: vec![Term::int(0)].into_boxed_slice(), value: Term::int(0), height: 0, prems: Vec::new(), others: Vec::new() });
        }; { let _ = value; });
        let mut height = 0u32;
        let kept: Vec<usize> = brk!("trunc5" => kept.into_iter().take(5).collect(),
                                    "one_member" => kept.into_iter().take(1).collect(); kept);
        for o in kept {
            let c = &cands[reps[o]];
            height = height.max(hs[o]);
            members.push(NewMember {
                proj: c.proj.clone().into_boxed_slice(),
                value: values[reps[o]],
                height: hs[o],
                prems: c.prems.clone(),
                others: brk!("keep_first_derivation" => Vec::new();
                    alts.get(&reps[o]).map(|v| v.iter().map(|i| cands[*i].prems.clone()).collect()).unwrap_or_default()),
            });
        }
        (members, height)
    }

    fn new_cell(&mut self, cx: &AggCtx, gkey: &[Term], value: CellValue, members: Vec<NewMember>, height: u32) -> Result<(Vec<Term>, NewCell), Halt> {
        let AggCtx { rid, a, s, plan, corr, .. } = *cx;
        // the key: every shared variable's value, in `shared` order
        let mut key: Vec<Term> = vec![Term::int(0); a.shared.len()];
        for (n, i) in plan.corr.iter().enumerate() {
            key[*i] = corr[n];
        }
        for (n, i) in plan.group.iter().enumerate() {
            key[*i] = gkey[n];
        }
        let mut seals: Vec<Seal> = Vec::with_capacity(plan.rels.len());
        for r in &plan.rels {
            let round = match self.round_of.get(r) {
                Some(n) => *n,
                None if brk!("strata_untabled" => self.derived_rels.contains(r) && false; self.derived_rels.contains(r)) => {
                    return Err(Halt::Bug(format!("{} is derived and has no round to be sealed at", self.h.name(*r))))
                }
                None => 0,
            };
            seals.push(Seal { rel: *r, round });
        }
        let desc = self.agg_desc(a, s);
        Ok((
            key.clone(),
            NewCell {
                owner: CellOwner::Body { rule: rid, at: a.at },
                op: plan.op,
                key: key.into_boxed_slice(),
                value,
                height,
                tick: self.store.tick,
                desc,
                members,
                seals,
            },
        ))
    }

    fn seal_new_cells(&mut self, sealed: Vec<(Vec<Term>, NewCell)>, mut holes: Unsettled) -> Result<Vec<CellId>, Halt> {
        let mut ids = Vec::with_capacity(sealed.len());
        for (n, (_, c)) in sealed.into_iter().enumerate() {
            let us = holes.reached.remove(&n);
            if let Some(us) = &us {
                self.shrug.carry_src = Some(Node::Unk(us[0].clone()));
                self.wfs.carry_more = us[1..].iter().cloned().map(Node::Unk).collect();
            }
            // A CELL IS SEALED ONCE: what it reads is closed, so a second seal
            // of one key is an evaluation that asked twice what it knew.
            if self.store.find_cell(c.owner, &c.key, c.tick).is_some() {
                return Err(Halt::Bug(format!(
                    "{} sealed twice in one evaluation",
                    self.h.name(c.desc)
                )));
            }
            let value = c.value;
            let id = self.store.add_cell(c);
            if let CellValue::Hole(r) = value {
                let marker = self.store.cell_key_term(&mut self.h, id);
                self.cell_hole(marker, r);
                if let Some(k) = holes.capped.get(&n) {
                    self.memo.regions_capped.insert(marker, *k);
                }
            }
            self.shrug.carry_src = None;
            self.wfs.carry_more.clear();
            self.reflect_cell(id)?;
            if let Some(us) = us {
                self.memo.cell_reach.insert(id, us.into());
            } else if let Some(by) = holes.decided.remove(&n) {
                self.memo.cell_reach.insert(id, Rc::from(Vec::<Unknown>::new()));
                self.memo.cell_decided.insert(id, by);
            }
            if let Some(c) = holes.conds.get(&n) {
                self.memo.cell_cond.insert(id, *c);
            }
            ids.push(id);
        }
        Ok(ids)
    }

    /// THE PERCENT OR SUBJECT OF A HOLISTIC AGGREGATE IS NO MEMBER: when it
    /// is a variable the inner body does not read, the group is the same
    /// under every value of it, so it is sealed once and shared, keyed by
    /// the correlation less it. A rank asked per member of a group of n is
    /// then n cells over one stored group, each answered in O(log n).
    pub(super) fn hol_share_key(&self, rid: Sym, a: &Agg, plan: &AggPlan, corr: &[Term]) -> Option<datastrat::AggKey> {
        if brk!("hol_unshared" => true; plan.op.class() != Class::Holistic || plan.op.params() == 0) {
            return None;
        }
        let mut subject: Vec<Sym> = Vec::new();
        for t in &a.vals[..a.params()] {
            let TermK::Var(p) = t.kind() else { return None };
            subject.push(p);
        }
        let mut inner: Vec<Sym> = Vec::new();
        for t in a.vals[a.params()..].iter().chain(a.keys.iter()) {
            self.h.vars_of(*t, &mut inner);
        }
        for b in &a.body {
            b.vars(&self.h, &mut inner);
        }
        if brk!("hol_share_body" => false; subject.iter().any(|p| inner.contains(p))) {
            return None;
        }
        let mut ats: Vec<usize> = Vec::new();
        for p in &subject {
            ats.push(plan.corr.iter().position(|i| a.shared[*i] == *p)?);
        }
        let base: Vec<Term> = corr.iter().enumerate().filter(|(n, _)| brk!("rank_share_coarse" => false; !ats.contains(n))).map(|(_, t)| *t).collect();
        Some((rid, a.at, base.into_boxed_slice()))
    }

    /// A holistic aggregate under a new percent or subject, over groups
    /// already sealed (`hol_share_key`): each cell shares its group's
    /// members, seals and height, and only its value is its own.
    fn seal_shared(
        &mut self,
        rid: Sym,
        a: &Agg,
        plan: &AggPlan,
        s: &Subst,
        corr: &[Term],
        gs: &[SortedGroup],
    ) -> Result<Sealed, Halt> {
        let param = self.agg_param(a, s);
        let rk = self.rank_key(a, s);
        let desc = self.agg_desc(a, s);
        let mut ids = Vec::with_capacity(gs.len());
        for (gkey, like, sorted) in gs {
            self.bump_steps()?;
            let value = match (sorted, &param, &rk) {
                (Err(r), _, _) | (Ok(_), Err(r), _) => Err(*r),
                (Ok(g), _, Some(k)) => k.subject.as_ref().map(|sj| g.rank_of(sj)).map_err(|r| *r),
                (Ok(g), Ok(p), None) => plan.op.holistic_sorted(&self.v, *p, g),
            };
            let value = match value {
                Err(r) => CellValue::Hole(r),
                Ok(Some(x)) => CellValue::Value(plan.op.lower(&mut self.h, &self.v, x)),
                Ok(None) => CellValue::Empty,
            };
            let key: Box<[Term]> = self.thr_shared(a, plan, corr, gkey).into_boxed_slice();
            let owner = CellOwner::Body { rule: rid, at: a.at };
            if self.store.find_cell(owner, &key, self.store.tick).is_some() {
                return Err(Halt::Bug(format!("{} sealed twice in one evaluation", self.h.name(desc))));
            }
            let height = self.store.cell(*like).height;
            let seals = self.store.cell_seals(*like).to_vec();
            let cell = NewCell { owner, op: plan.op, key, value, height, tick: self.store.tick, desc, members: Vec::new(), seals };
            let id = brk!("hol_shared_bare" => self.store.add_cell(cell); self.store.add_cell_sharing(cell, *like));
            if let CellValue::Hole(r) = value {
                let marker = self.store.cell_key_term(&mut self.h, id);
                self.cell_hole(marker, r);
            }
            self.reflect_cell(id)?;
            ids.push(id);
        }
        self.keyed_cells(ids)
    }

    /// Cells in cell-key order, so the solutions come out in one order.
    fn keyed_cells(&mut self, ids: Vec<CellId>) -> Result<Sealed, Halt> {
        Ok(Sealed::Kept(self.cells_by_key(ids)))
    }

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

    /// 1 + the highest fact premise's height; a negation or a builtin is 0.
    fn member_height(&mut self, prems: &[PremRef]) -> Result<u32, Halt> {
        let roots: Vec<FactId> = prems.iter().filter_map(|p| if let Prem::Fact(f) = p.kind() { Some(f) } else { None }).collect();
        if let Err(f) = self.store.heights(&roots, &mut self.memo.height_memo) {
            self.memory_met()?;
            return Err(Halt::Bug(format!("{} has no well-founded height", self.store.key(&self.h, f))));
        }
        let mut hgt = 0u32;
        for p in prems {
            match p.kind() {
                Prem::Fact(f) => hgt = hgt.max(self.memo.height_memo[&f]),
                Prem::Cell(c) => hgt = hgt.max(self.store.cell(c).height),
                Prem::VRow(k) => hgt = hgt.max(self.store.vrow_height(k, &mut self.memo.height_memo)),
                Prem::Neg(_) | Prem::Bi(_) => {}
            }
        }
        Ok(hgt + 1)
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

    /// A CONTRIBUTION TO A JOIN CELL: stored as a fact of `L@join` with its
    /// firing, then folded into the cell. A value outside the carrier is a
    /// fault the close decides, as an order lattice's is.
    fn conclude_join(&mut self, rid: Sym, rel: Sym, persp: Sym, mut args: Vec<Term>, op: AggOp, prems: Vec<PremRef>, out: &mut Front) -> Result<(), Halt> {
        let n = args.len();
        let ck: LatKey = (rel, persp, args[..n - 1].into());
        if self.lat.pass.closed.contains(&rel) {
            return Err(self.closed_lattice_halt(rel));
        }
        let c = match self.lat.join_canon_of(&mut self.h, &self.v, op, args[n - 1]) {
            Ok(c) => c,
            Err(reason) => {
                let facts = fact_prems(&prems);
                self.lat.pass.pending.push(LatFault { close: rel, what: Some(Unknown::Cell(ck)), rule: None, reason, facts });
                return Ok(());
            }
        };
        args[n - 1] = c;
        if self.lat.narrowing.as_ref().is_some_and(|nr| nr.frozen.contains_key(&ck)) {
            let held = self.lat.narrowing.as_ref().and_then(|nr| nr.fresh.get(&ck)).copied();
            let f = match held {
                None => c,
                Some(f) => op.join(&mut self.h, &self.v, &mut self.lat.pass.join_keys, f, c).map_err(|_| off_carrier(op))?,
            };
            if let Some(nr) = self.lat.narrowing.as_mut() {
                nr.fresh.insert(ck, brk!("narrow_fresh_first" => held.unwrap_or(f); f));
            }
            return Ok(());
        }
        let crel = self.lat.algebra(rel).join.unwrap();
        let (cid, fresh) = self.store.put(&self.h, crel, persp, &args, F_TICK);
        self.record_firing(cid, rid, rid, prems, out)?;
        if !fresh {
            return Ok(());
        }
        self.lat.pass.join_contribs.entry(ck.clone()).or_default().push(cid);
        self.join_fold(ck, cid, c, op, rid, out)
    }

    /// ⊔ a new contribution into its cell: the first makes the cell's fact;
    /// one below the value changes nothing; any other supersedes the value
    /// with the join, concluded from the value it replaced and the
    /// contribution (or from the contribution alone, when it is the join).
    fn join_fold(&mut self, ck: LatKey, cid: FactId, c: Term, op: AggOp, rid: Sym, out: &mut Front) -> Result<(), Halt> {
        let crel = self.lat.algebra(ck.0).join.unwrap();
        let (rel, persp) = (ck.0, ck.1);
        let (new, prems) = match self.lat.pass.cur.get(&ck).copied().filter(|f| self.store.alive(*f)) {
            None => (c, vec![PremRef::Fact(cid)]),
            Some(old) => {
                let v = *self.store.args(old).last().unwrap();
                if brk!("join_leq_reversed" => self.join_leq(op, v, c)? && v != c; self.join_leq(op, c, v)?) {
                    return Ok(());
                }
                let joined = op.join(&mut self.h, &self.v, &mut self.lat.pass.join_keys, v, c).map_err(|_| off_carrier(op))?;
                if op == AggOp::Union {
                    self.lat.pass.join_canonical.insert(joined);
                }
                let new = self.lat.widened(&mut self.h, &self.v, &ck, rid, v, c, joined)?;
                let prems = if new == c { vec![PremRef::Fact(cid)] } else { vec![PremRef::Fact(old), PremRef::Fact(cid)] };
                brk!("join_no_retire" => (); self.supersede(old, &ck));
                self.lat.pass.improved.push(old);
                self.lat.pass.improvements += 1;
                (new, prems)
            }
        };
        let mut args: Vec<Term> = ck.2.to_vec();
        args.push(new);
        let (id, is_new) = self.store.put(&self.h, rel, persp, &args, F_TICK);
        self.lat.pass.cur.insert(ck, id);
        self.record_firing(id, crel, rid, prems, out)?;
        if is_new {
            out.note(rel, id);
        }
        Ok(())
    }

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

    /// THE DESCENDING PASS (docs/aggregates.md, "Widening, as built"). The
    /// widening settled each widened cell on a post-fixpoint x. Each pass
    /// evaluates the world again with those cells held at their values and
    /// taking no contribution, so what every rule contributes to them is
    /// computed from x alone (`seed_narrowing`, `conclude_join`), and stops
    /// when their lattices come to close (`narrow_gathered`). An end the
    /// widening raised comes down to the join of those contributions where
    /// that is inside it (`narrow_iv`), never below it; the others stay. The
    /// result is still a post-fixpoint, so still an enclosure of the least
    /// value. Passes repeat until nothing moves, at most `NARROW_PASSES`.
    fn narrow_descend(&mut self) -> Result<(), Halt> {
        struct Cell {
            ck: LatKey,
            x: Term,
            cur: (i64, i64),
            raised: (bool, bool),
            steps: Vec<[Term; 3]>,
        }
        brk!("narrow_off" => return Ok(()), "descent_wall" => return Err(Halt::Budget("budget_exhausted", None)), "descent_fatal" => return Err(Halt::Bug("descent".into())); ());
        let mut cells: Vec<Cell> = Vec::new();
        for (ck, &x) in &self.lat.pass.widened_x {
            let Some(cur) = iv_bounds(&self.h, &self.v, x) else { continue };
            let mut raised = (false, false);
            for [_, _, joined, wide] in self.lat.pass.widened.get(ck).into_iter().flatten() {
                if let (Some(j), Some(w)) = (iv_bounds(&self.h, &self.v, *joined), iv_bounds(&self.h, &self.v, *wide)) {
                    raised = (raised.0 || w.0 != j.0, raised.1 || w.1 != j.1);
                }
            }
            cells.push(Cell { ck: ck.clone(), x, cur, raised, steps: Vec::new() });
        }
        for _ in 0..brk!("narrow_once" => 1, "narrow_more" => NARROW_PASSES + 1; NARROW_PASSES) {
            let frozen: HashMap<LatKey, Term> = cells.iter().map(|c| (c.ck.clone(), mk_iv(&mut self.h, &self.v, c.cur.0, c.cur.1))).collect();
            let left: HashSet<Sym> = cells.iter().map(|c| c.ck.0).collect();
            self.lat.narrowing = Some(Narrowing { frozen, fresh: HashMap::new(), left, faulted: HashSet::new() });
            let ran = self.run_pass();
            let pass = self.lat.narrowing.take();
            match (ran, pass) {
                (Err(Halt::Narrowed), Some(pass)) => {
                    let mut moved = false;
                    for c in cells.iter_mut() {
                        let Some(f) = pass.fresh.get(&c.ck).copied().filter(|_| !pass.faulted.contains(&c.ck.0)) else { continue };
                        let Some(fresh) = iv_bounds(&self.h, &self.v, f) else { continue };
                        let next = narrow_iv(c.cur, fresh, c.raised);
                        if next != c.cur {
                            let (before, after) = (mk_iv(&mut self.h, &self.v, c.cur.0, c.cur.1), mk_iv(&mut self.h, &self.v, next.0, next.1));
                            c.steps.push([before, f, after]);
                            c.cur = next;
                            moved = true;
                        }
                    }
                    if !moved {
                        break;
                    }
                }
                (Err(e), _) => return Err(e),
                // a wall cut the pass: what was narrowed so far stands
                (Ok(_), _) => break,
            }
        }
        for c in cells {
            if !c.steps.is_empty() {
                let to = mk_iv(&mut self.h, &self.v, c.cur.0, c.cur.1);
                self.lat.narrow_out.insert(c.ck, (c.x, to, c.steps));
            }
        }
        Ok(())
    }

    /// The widened cells of a descending pass stand in the store at their
    /// values, as the cells of a lattice do, so that the rules read them.
    fn seed_narrowing(&mut self) -> Result<(), Halt> {
        let Some(nr) = self.lat.narrowing.take() else { return Ok(()) };
        let mut front = Front::default();
        for (ck, x) in &nr.frozen {
            let mut args: Vec<Term> = ck.2.to_vec();
            args.push(*x);
            let (id, _) = self.store.put(&self.h, ck.0, ck.1, &args, F_TICK);
            self.lat.pass.cur.insert(ck.clone(), id);
            let crel = self.lat.algebra(ck.0).join.unwrap();
            self.record_firing(id, crel, crel, Vec::new(), &mut front)?;
        }
        self.lat.narrowing = Some(nr);
        Ok(())
    }

    /// A descending pass has what it came for when every relation it holds a
    /// cell of is about to close: the contributions to them are all made. A
    /// rule that faulted on the way (`E in I` over a widened `[0,inf)`)
    /// contributed nothing, and what it would have is unknown: the cells of
    /// every relation in its recursion are left as they were.
    fn narrow_gathered(&mut self, due: &[Sym]) -> Result<(), Halt> {
        let Some(nr) = self.lat.narrowing.as_mut() else { return Ok(()) };
        for p in due {
            nr.left.remove(p);
        }
        if !nr.left.is_empty() {
            return Ok(());
        }
        let met: Vec<Sym> = self.lat.pass.pending.iter().filter(|x| x.reason != self.v.widened_reason).map(|x| x.close).collect();
        if !met.is_empty() {
            let frozen: HashSet<Sym> = nr.frozen.keys().map(|k| k.0).collect();
            let nr_cells: Vec<Sym> = frozen.iter().copied().collect();
            let deps = self.rel_deps();
            let faulted: Vec<Sym> = frozen
                .into_iter()
                .filter(|&p| met.iter().any(|&c| brk!("narrow_fault_ignored" => false; c == p || reaches_in(&deps, p, c))))
                .collect();
            // A FAULT THAT FEEDS A WIDENED CELL FROM OUTSIDE ITS RECURSION never meets a descent: the first pass
            // left the cell a hole (what a hole's rule reads is unknown, so the cell inherits it) and it is not
            // widened to narrow, and a descent fires on the inputs the first pass ended with. The cell is left as
            // it was all the same, and the case is asserted away in a debug build.
            debug_assert!(
                !met.iter().any(|&c| nr_cells.iter().any(|&p| c != p && reaches_in(&deps, p, c) && !reaches_in(&deps, c, p))),
                "a fault outside the recursion of a widened cell reached it in a descent, which the first pass left a hole"
            );
            if let Some(nr) = self.lat.narrowing.as_mut() {
                nr.faulted.extend(faulted);
            }
        }
        Err(Halt::Narrowed)
    }

    /// One firing of `id` by `rule`, with its step, its row (charged to the
    /// rule `charge`, whose hole a space wall writes) and its `derived_by`.
    fn record_firing(&mut self, id: FactId, rule: Sym, charge: Sym, prems: Vec<PremRef>, out: &mut Front) -> Result<(), Halt> {
        let tick = self.store.tick;
        if !self.store.support(id, Witness { rule, tick, prems }) {
            return Ok(());
        }
        self.bump_steps()?;
        self.charge_row(Some(charge), true)?;
        self.note_derived_by(id, rule, out);
        Ok(())
    }

    /// The `derived_by` row of a firing of `id` by `rule` at this tick.
    fn note_derived_by(&mut self, id: FactId, rule: Sym, out: &mut Front) {
        if self.prov.no_provenance {
            return;
        }
        if self.defers(self.store.rec(id).rel) {
            return self.prov.defer_derived_by(&self.store, id, rule);
        }
        let rec = self.store.rec(id);
        let args = self.store.args(id).to_vec();
        let ft = fact_term(&mut self.h, &self.v, rec.rel, rec.persp, &args);
        let db_args = [ft, Term::atom(rule), Term::int(self.store.tick as i64)];
        let (dbid, new) = self.store.put(&self.h, self.v.derived_by, self.v.kernel_persp, &db_args, 0);
        if new {
            out.note(self.v.derived_by, dbid);
        }
    }

    /// Did every rule that contributed `x` from a superseded value contribute
    /// at least as much at the same key from values that stand? Once found
    /// so, a contribution is not asked again.
    fn join_refired(&mut self, l: Sym, x: FactId) -> Result<bool, Halt> {
        if self.lat.pass.join_checked.contains(&x) {
            return Ok(true);
        }
        let rec = self.store.rec(x);
        let args = self.store.args(x).to_vec();
        let n = args.len();
        let (op, cx) = (self.lat.algebra(l).cell.unwrap().1, args[n - 1]);
        let ck: LatKey = (l, rec.persp, args[..n - 1].into());
        let mut rules: Vec<Sym> = self.store.firings(x).into_iter().map(|(r, _, _)| r).collect();
        rules.sort_unstable();
        rules.dedup();
        // Every rule of x must have a standing firing, by the same rule, of a
        // contribution at least as large. Searched newest first and stopped
        // once every rule has one: the contribution that answers is almost
        // always the latest, and walking the whole history per stale
        // contribution was cubic in a cell's history (facts/findings.rofl,
        // join scale).
        let mut open: Vec<Sym> = rules;
        for y in self.lat.join_contributions(&self.store, &ck).into_iter().rev() {
            if open.is_empty() {
                break;
            }
            if y == x {
                continue;
            }
            let cy = *self.store.args(y).last().unwrap();
            for (ry, _, ps) in self.store.firings(y) {
                let Some(k) = open.iter().position(|r| *r == ry) else { continue };
                if !ps.iter().any(|p| matches!(p.kind(), Prem::Fact(f) if self.lat.pass.superseded.contains(&f)))
                    && self.join_leq(op, cx, cy)?
                {
                    open.swap_remove(k);
                }
            }
        }
        let ok = open.is_empty();
        if ok {
            self.lat.pass.join_checked.insert(x);
            return Ok(true);
        }
        // A rule whose firing on the value that replaced x's faulted (an
        // `arith_overflow`, an `unbounded_members`: `lattice_fault`) made no
        // contribution to compare: what it would have contributed is
        // unknown, and the close holes the cell for it. Not cached: the fault
        // answers only while every fact its firing read still stands.
        open.retain(|r| brk!("join_fault_unexcused" => true; !self.lat.fault_stands(&self.store, *r, &ck)));
        Ok(open.is_empty())
    }

    /// `a ⊑ b` in a join lattice; a side outside the carrier is a defect.
    fn join_leq(&self, op: AggOp, a: Term, b: Term) -> Result<bool, Halt> {
        op.join_leq(&self.h, &self.v, a, b).map_err(|_| off_carrier(op))
    }

    /// What a Cover counts, of a contribution `c` to a cell holding `v`: a
    /// set's elements, a bitset's bits, and of an interval the two ends of
    /// `v` it reaches (0 the low, 1 the high). A set of contributions joins
    /// to `v` exactly when together they count every one of `v`'s own, each
    /// of them below `v`.
    fn cover_atoms(&self, op: AggOp, c: Term, v: Term) -> Vec<Term> {
        match op {
            AggOp::Union => set_elems(&self.h, &self.v, c).map_or(Vec::new(), |xs| xs.to_vec()),
            AggOp::BitOr => {
                let n = c.as_int().unwrap_or(0);
                (0..60).filter(|b| n >> b & 1 == 1).map(Term::int).collect()
            }
            _ => {
                let ((l1, h1), (l2, h2)) = (iv_bounds(&self.h, &self.v, c).unwrap_or((1, 0)), iv_bounds(&self.h, &self.v, v).unwrap_or((0, 0)));
                let mut out = Vec::new();
                if l1 == l2 {
                    out.push(Term::int(0));
                }
                if h1 == h2 {
                    out.push(Term::int(1));
                }
                out
            }
        }
    }

    /// THE COVER OF EACH CELL of the closing join lattices `due`: of the
    /// contributions lower than the cell's fact, taken in the canonical order
    /// — height, then the contribution's text — each that counts something
    /// the ones before it did not, and then, in the same order, none that the
    /// rest already count in full: canonical, irredundant, and joining to the
    /// value, which the cell's fact is then concluded from, by its one firing.
    ///
    /// WELL-FOUNDED BY HEIGHT. The heights are taken once, before any cell's
    /// firing is replaced: the contributions a value was reached by are all
    /// lower than it and together count all of it, so a Cover of lower ones
    /// always exists, and a member is explained only by its lowest firings
    /// (one reading a fact no lower than itself is dropped, and with it any
    /// that rests on the cell). Those heights then rank every fact of the new
    /// graph strictly, so no derivation of a cell reads the cell.
    fn join_covers(&mut self, due: &[Sym]) -> Result<(), Halt> {
        let mut joins: Vec<Sym> = due.iter().copied().filter(|p| self.lat.algebra(*p).join.is_some()).collect();
        if joins.is_empty() {
            return Ok(());
        }
        joins.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        // Ordered by key without spelling one: a key holds the whole value,
        // and spelling every cell's and every contribution's was quadratic
        // text on a large set (facts/findings.rofl, join scale).
        let mut cells: Vec<(Sym, FactId)> = Vec::new();
        for p in &joins {
            cells.extend(self.store.rel_all(&self.h, *p).into_iter().map(|f| (*p, f)));
        }
        cells.sort_by(|a, b| self.store.cmp_key(&self.h, a.1, b.1));
        let mut roots: Vec<FactId> = cells.iter().map(|c| c.1).collect();
        for (ck, cs) in &self.lat.pass.join_contribs {
            if joins.contains(&ck.0) {
                roots.extend(cs.iter().copied().filter(|f| self.store.alive(*f)));
            }
        }
        let mut memo: Heights = Heights::default();
        let _ = self.store.heights(&roots, &mut memo);
        let mut plan: Vec<(FactId, Sym, Vec<FactId>)> = Vec::new();
        for (p, f) in cells {
            let a = self.lat.algebra(p);
            let (op, crel) = (a.cell.unwrap().1, a.join.unwrap());
            let rec = self.store.rec(f);
            let args = self.store.args(f).to_vec();
            let n = args.len();
            let v = args[n - 1];
            let ck: LatKey = (p, rec.persp, args[..n - 1].into());
            let Some(&hf) = memo.get(&f) else {
                return Err(Halt::Bug(format!("{} has no well-founded height", self.store.key(&self.h, f))));
            };
            let mut order: Vec<(u32, FactId)> = self.lat.join_contributions(&self.store, &ck)
                .into_iter()
                .filter(|c| memo.get(c).is_some_and(|h| *h < hf))
                .map(|c| (memo[&c], c))
                .collect();
            let (st, hp) = (&self.store, &self.h);
            order.sort_by(|a, b| brk!("join_cover_text_order" => st.cmp_key(hp, a.1, b.1); a.0.cmp(&b.0).then_with(|| st.cmp_key(hp, a.1, b.1))));
            let want = self.cover_atoms(op, v, v);
            let mut count: HashMap<Term, usize> = HashMap::new();
            let mut chosen: Vec<(FactId, Vec<Term>)> = Vec::new();
            // a value with nothing to count (the empty bitset) is the
            // least contribution alone
            if want.is_empty() {
                chosen.extend(order.first().map(|x| (x.1, Vec::new())));
            }
            for (_, c) in order {
                let cv = *self.store.args(c).last().unwrap();
                if !self.join_leq(op, cv, v)? {
                    return Err(Halt::Bug(format!("{} is not below its cell {}", self.store.key(&self.h, c), self.store.key(&self.h, f))));
                }
                let atoms = self.cover_atoms(op, cv, v);
                if !want.is_empty() && brk!("join_cover_every" => true; atoms.iter().any(|a| !count.contains_key(a))) {
                    for a in &atoms {
                        *count.entry(*a).or_default() += 1;
                    }
                    chosen.push((c, atoms));
                }
            }
            if want.iter().any(|a| !count.contains_key(a)) || chosen.is_empty() {
                return Err(Halt::Bug(format!("{}: the contributions below it do not join to it", self.store.key(&self.h, f))));
            }
            let mut i = 0;
            while i < chosen.len() && !want.is_empty() {
                if brk!("join_cover_redundant" => false; chosen[i].1.iter().all(|a| count[a] >= 2)) {
                    for a in &chosen[i].1 {
                        *count.get_mut(a).unwrap() -= 1;
                    }
                    chosen.remove(i);
                } else {
                    i += 1;
                }
            }
            plan.push((f, crel, chosen.into_iter().map(|(c, _)| c).collect()));
        }
        for (f, crel, cover) in plan {
            for &c in &cover {
                let hc = memo[&c];
                for (rule, _, prems) in self.store.firings(c) {
                    let high = prems.iter().any(|p| match p.kind() {
                        Prem::Fact(q) => memo.get(&q).is_none_or(|h| *h >= hc),
                        Prem::Cell(x) => self.store.cell(x).height >= hc,
                        Prem::Neg(_) | Prem::Bi(_) | Prem::VRow(_) => false,
                    });
                    if brk!("join_self_firing_kept" => false; high) {
                        self.store.remove_firing(c, rule, &prems);
                        if !self.store.fired_by(c, rule) {
                            self.prov.retire_derived_by(&mut self.h, &mut self.store, &self.v, c, rule);
                        }
                    }
                }
            }
            for (rule, _, prems) in self.store.firings(f) {
                self.store.remove_firing(f, rule, &prems);
            }
            let prems: Vec<PremRef> = cover.into_iter().map(PremRef::Fact).collect();
            self.store.support(f, Witness { rule: crel, tick: self.store.tick, prems });
            let mut front = Front::default();
            self.note_derived_by(f, crel, &mut front);
            merge_front(&mut self.cur_front, front);
            self.memo.height_memo.remove(&f);
        }
        Ok(())
    }

    /// AFTER THE COVERS, what no cover and no standing fact reaches is
    /// dropped: a contribution of a closing join lattice, and a value it
    /// replaced, that nothing kept rests on.
    fn join_gc(&mut self, due: &[Sym]) {
        let joins: Vec<Sym> = due.iter().copied().filter(|p| self.lat.algebra(*p).join.is_some()).collect();
        if joins.is_empty() {
            return;
        }
        let crels: HashSet<Sym> = joins.iter().map(|p| self.lat.algebra(*p).join.unwrap()).collect();
        let mut nodes: HashSet<FactId> = HashSet::new();
        for (ck, cs) in &self.lat.pass.join_contribs {
            if joins.contains(&ck.0) {
                nodes.extend(cs.iter().copied().filter(|f| self.store.alive(*f)));
            }
        }
        nodes.extend(self.lat.pass.superseded.iter().copied().filter(|f| joins.contains(&self.store.rec(*f).rel)));
        let mut marked: HashSet<FactId> = HashSet::new();
        let mut stack: Vec<FactId> = Vec::new();
        for x in self.store.citers_of(&nodes) {
            let kept = (self.store.alive(x) && !crels.contains(&self.store.rec(x).rel)) || (self.lat.pass.superseded.contains(&x) && !nodes.contains(&x));
            if kept {
                stack.extend(self.store.fact_premises(x).into_iter().filter(|g| nodes.contains(g)));
            }
        }
        while let Some(g) = stack.pop() {
            if marked.insert(g) {
                stack.extend(self.store.fact_premises(g).into_iter().filter(|q| nodes.contains(q)));
            }
        }
        let mut drop: Vec<FactId> = nodes.difference(&marked).copied().collect();
        drop.sort_unstable();
        for g in drop {
            if self.lat.pass.superseded.remove(&g) {
                self.store.drop_firings(g);
            } else {
                self.prov.retire_fact(&mut self.h, &mut self.store, &self.v, g);
            }
        }
        let live = &self.lat.pass.superseded;
        self.lat.pass.history.retain(|_, v| {
            v.retain(|f| live.contains(f));
            !v.is_empty()
        });
        let store = &self.store;
        self.lat.pass.join_contribs.retain(|_, v| {
            v.retain(|f| store.alive(*f));
            !v.is_empty()
        });
    }

    /// A contribution to a lattice cell: `Some(cell)` to store it (a new
    /// cell, a tie, or a better value, whose old fact is superseded first),
    /// `None` to drop it (dominated, or outside the carrier: that is a fault
    /// the close decides).
    fn lattice_admit(&mut self, rel: Sym, persp: Sym, args: &[Term], op: AggOp, prems: &[PremRef]) -> Result<Option<LatKey>, Halt> {
        let n = args.len();
        let ck: LatKey = (rel, persp, args[..n - 1].into());
        if self.lat.pass.closed.contains(&rel) {
            // Only a table that ranks the lattice below what it reads can do
            // this; the peel cannot.
            return Err(self.closed_lattice_halt(rel));
        }
        let x = match op.lift(&self.v, args[n - 1]) {
            Ok(x) => x,
            Err(reason) => {
                let facts = fact_prems(prems);
                self.lat.pass.pending.push(LatFault { close: rel, what: Some(Unknown::Cell(ck)), rule: None, reason, facts });
                return Ok(None);
            }
        };
        let Some(old) = self.lat.pass.cur.get(&ck).copied().filter(|f| self.store.alive(*f)) else {
            return Ok(Some(ck));
        };
        let ov = op
            .lift(&self.v, self.store.args(old)[n - 1])
            .map_err(|_| Halt::Bug("a lattice cell holds a value outside its carrier".into()))?;
        match op.insert(&self.v, Some(ov), x) {
            Ok(Step::Unchanged) => brk!("lattice_keep_dominated" => Ok(Some(ck)); Ok(None)),
            Ok(Step::Tied) => Ok(Some(ck)),
            Ok(Step::Improved(_)) => {
                brk!("lattice_max_stuck" => if op == AggOp::Max { return Ok(None) }; ());
                brk!("lattice_no_retire" => (); self.supersede(old, &ck));
                self.lat.pass.improved.push(old);
                self.lat.pass.improvements += 1;
                Ok(Some(ck))
            }
            Err(_) => Err(Halt::Bug("a lattice value in its carrier did not compare".into())),
        }
    }

    /// IS `lo` DOMINATED BY `hi`? Both are argument lists of `rel`, one key.
    /// Each dominance rule is asked in canonical order, its body solved with
    /// the two facts' variables bound; one solution is a yes. A body that
    /// could read, under not, something a hole left unknown decides nothing;
    /// one that failed for a builtin's error, or could read an unknown
    /// positively, and found no solution, is not known either.
    fn dominated(&mut self, rel: Sym, lo: &[Term], hi: &[Term]) -> Result<DomV, Halt> {
        self.dominated_as(rel, lo, hi, true)
    }

    /// `dominated`, charged against the budget (an evaluation) or not (a
    /// question asked of a world already evaluated).
    fn dominated_as(&mut self, rel: Sym, lo: &[Term], hi: &[Term], charge: bool) -> Result<DomV, Halt> {
        let sub = self.lat.sub(rel).clone();
        let mut undecided: Option<DomV> = None;
        for (d, plan) in &sub.doms {
            if charge {
                self.bump_steps()?;
            }
            let mut s = Some(Subst::new());
            for (t, x) in d.lo.args.iter().zip(lo).chain(d.hi.args.iter().zip(hi)) {
                let Some(cur) = s.take() else { break };
                s = unify(&self.h, *t, *x, &cur);
            }
            let Some(s) = s else { continue };
            if brk!("dominance_unknown_decides" => false; !self.lat.carry.spread.is_empty() || !self.lat.carry.plain.is_empty()) {
                for b in plan {
                    let (neg, lits) = (matches!(b, BodyElem::Neg(_)), b.lits_deep());
                    for l in lits {
                        if let Some(u) = self.read_unknown(l, &s, true) {
                            if neg {
                                return Ok(DomV::Unknown(u, d.id));
                            }
                            undecided.get_or_insert(DomV::Unknown(u, d.id));
                        }
                    }
                }
            }
            let saved = (self.fault, self.fault_count, self.last_fault, self.shrug.last_fault_rule, self.firing);
            self.firing = false;
            let sols = self.solve_body(plan, s, 0, None, None);
            let (faulted, reason) = (self.fault_count > saved.1, self.last_fault);
            (self.fault, self.fault_count, self.last_fault, self.shrug.last_fault_rule, self.firing) = saved;
            if !sols?.is_empty() {
                return Ok(DomV::Yes(d.id));
            }
            if faulted && brk!("dominance_fault_is_no" => false; true) {
                undecided.get_or_insert(DomV::Fault(reason.unwrap_or(self.v.arith_type_reason), d.id));
            }
        }
        Ok(undecided.unwrap_or(DomV::No))
    }

    /// A fact term of `rel` in `persp` with these arguments.
    fn sub_fact(&mut self, rel: Sym, persp: Sym, args: &[Term]) -> Term {
        fact_term(&mut self.h, &self.v, rel, persp, args)
    }

    /// The arguments of a value of the cell `ck`.
    fn sub_args(ck: &LatKey, vals: &[Term]) -> Vec<Term> {
        let mut a = ck.2.to_vec();
        a.extend_from_slice(vals);
        a
    }

    /// A dominance question not answered: the cell is a hole when its
    /// relation closes, with the fault's reason (and the dominance rule's
    /// hole), or inherited from the unknown its body could read.
    fn sub_undecided(&mut self, ck: &LatKey, v: DomV) {
        match v {
            DomV::Fault(reason, rule) => {
                self.lat.pass.pending.push(LatFault { close: ck.0, what: Some(Unknown::Cell(ck.clone())), rule: Some(rule), reason, facts: Vec::new() });
            }
            DomV::Unknown(u, rule) => {
                let withdrawn = self.h.intern("support_withdrawn");
                self.shrug.unk_edges.push((Node::Unk(Unknown::Cell(ck.clone())), Node::Unk(u.clone())));
                self.lat.carry.unknown.entry(Unknown::Cell(ck.clone())).or_insert(Some((u, rule)));
                self.lat.pass.pending.push(LatFault { close: ck.0, what: Some(Unknown::Cell(ck.clone())), rule: None, reason: withdrawn, facts: Vec::new() });
            }
            DomV::No | DomV::Yes(_) => {}
        }
    }

    /// THE INSERT OF A SUBSUMPTIVE CELL (docs/aggregates.md, "Subsumption,
    /// as built"). A value already standing is a tie, another firing; one
    /// dominated this evaluation stays dominated; a value that dominates
    /// itself is a conflict. Otherwise it is compared with every value
    /// standing at its key: dominated by one, it is dropped (a conflict too
    /// when it dominates that one back); else every value it dominates is
    /// superseded — no answer, its firings kept as the cell's history and its
    /// consequences withdrawn at the settle, as an improved lattice value's
    /// are — and it joins the front. A comparison not answered (a fault, an
    /// unknown) is read as no dominance here; the close judges the front
    /// against every value given, and holes the cell then (`sub_check`).
    fn sub_admit(&mut self, rel: Sym, persp: Sym, args: &[Term], rid: Sym) -> Result<Option<LatKey>, Halt> {
        let k = self.lat.sub(rel).keylen;
        let ck: LatKey = (rel, persp, args[..k].into());
        if self.lat.pass.closed.contains(&rel) {
            let msg = format!("the subsumptive relation {} received a value after it closed", self.h.name(rel));
            return Err(match self.mode {
                Mode::Strata => Halt::reject(format!("{msg}: the stratum table ranks it below a relation it reads")),
                Mode::Rounds => Halt::Bug(msg),
            });
        }
        let vals: Box<[Term]> = args[k..].into();
        let me = self.lat.sub_given(&ck, &vals);
        if me.1 {
            self.charge_row(Some(rid), true)?;
        }
        let me = me.0;
        if let Some(id) = self.store.get_any(rel, persp, args) {
            if self.store.alive(id) {
                return Ok(Some(ck));
            }
            if self.lat.pass.superseded.contains(&id) {
                return Ok(None);
            }
        }
        match self.sub_dom(&ck, (me, args), (me, args))? {
            DomV::Yes(_) => {
                let f = self.sub_fact(rel, persp, args);
                self.lat.sub_conflict(&mut self.h, &ck, "dominance_cycle", vec![f]);
                return Ok(None);
            }
            v => brk!("dominance_self_fault_ignored" => (); self.sub_undecided(&ck, v)),
        }
        let standing: Vec<FactId> = self.lat.pass.sub_cur.get(&ck).map(|v| v.iter().copied().filter(|f| self.store.alive(*f)).collect()).unwrap_or_default();
        let standing: Vec<(FactId, u32, Vec<Term>)> = standing
            .into_iter()
            .map(|s| {
                let sargs = self.store.args(s).to_vec();
                (s, self.lat.pass.sub_seen_set[&(ck.clone(), sargs[k..].into())], sargs)
            })
            .collect();
        for (_, si, sargs) in &standing {
            let (si, sargs) = (*si, sargs.clone());
            if brk!("dominance_keep_dominated" => false; matches!(self.sub_dom(&ck, (me, args), (si, &sargs))?, DomV::Yes(_))) {
                self.lat.pass.sub_beaten.entry((ck.clone(), vals.clone())).or_insert_with(|| sargs[k..].into());
                return Ok(None);
            }
        }
        for (s, si, sargs) in standing {
            if matches!(self.sub_dom(&ck, (si, &sargs), (me, args))?, DomV::Yes(_)) {
                self.lat.pass.sub_beaten.entry((ck.clone(), sargs[k..].into())).or_insert_with(|| vals.clone());
                brk!("dominance_no_retire" => (); self.supersede(s, &ck));
                self.lat.pass.improved.push(s);
                self.lat.pass.improvements += 1;
            }
        }
        let store = &self.store;
        if let Some(front) = self.lat.pass.sub_cur.get_mut(&ck) {
            front.retain(|f| store.alive(*f));
        }
        Ok(Some(ck))
    }

    /// `dominated` over two values of one cell, each with its place in
    /// `sub_seen`: asked once an evaluation, the answer kept for the close.
    fn sub_dom(&mut self, ck: &LatKey, lo: (u32, &[Term]), hi: (u32, &[Term])) -> Result<DomV, Halt> {
        if let Some(v) = self.lat.pass.sub_memo.get(ck).and_then(|m| m.get(&(lo.0, hi.0))) {
            return Ok(v.clone());
        }
        let v = self.dominated(ck.0, lo.1, hi.1)?;
        match self.lat.pass.sub_memo.get_mut(ck) {
            Some(m) => {
                m.insert((lo.0, hi.0), v.clone());
            }
            None => {
                self.lat.pass.sub_memo.insert(ck.clone(), HashMap::from([((lo.0, hi.0), v.clone())]));
            }
        }
        Ok(v)
    }

    /// A value a better one replaced: no answer and no `derived_by` row, its
    /// firings kept as the cell's history (`lat.pass.superseded`).
    fn supersede(&mut self, old: FactId, ck: &LatKey) {
        if !self.prov.no_provenance {
            let mut rules: Vec<Sym> = self.store.firing_rules(old);
            rules.sort();
            rules.dedup();
            for r in rules {
                self.prov.retire_derived_by(&mut self.h, &mut self.store, &self.v, old, r);
            }
        }
        self.store.retire_keeping_firings(old);
        self.lat.pass.superseded.insert(old);
        self.lat.pass.history.entry(ck.clone()).or_default().push(old);
    }

    fn drop_live(&mut self, f: FactId) {
        self.prov.retire_fact(&mut self.h, &mut self.store, &self.v, f);
        self.lat.pass.dropped.push(f);
    }

    /// NO VALUE FOR THIS CELL THIS TICK: its fact is withdrawn, with the
    /// values it held before, and `hole($lattice(Rel, Persp, Tick, Key),
    /// Reason)` says why. Its lattice is closing or cut, so nothing
    /// contributes to it again.
    fn hole_lattice_cell(&mut self, ck: LatKey, reason: Sym) -> Term {
        let (rel, persp, key) = ck.clone();
        let value = self.lat.pass.cur.get(&ck).copied().filter(|f| self.store.alive(*f)).map(|f| *self.store.args(f).last().unwrap());
        if let Some(f) = self.lat.pass.cur.remove(&ck) {
            if self.store.alive(f) {
                self.drop_live(f);
            }
        }
        // a subsumptive cell with no known front has none of its values
        for f in brk!("dominance_hole_keeps_front" => Vec::new(); self.lat.pass.sub_cur.remove(&ck).unwrap_or_default()) {
            if self.store.alive(f) {
                self.drop_live(f);
            }
        }
        self.lat.withdraw_history(&mut self.store, &ck);
        self.withdraw_contributions(&ck);
        let kl = self.h.list(&key);
        let tick = Term::int(self.store.tick as i64);
        let marker = self.h.mkf(self.v.s_lattice, &[Term::atom(rel), Term::atom(persp), tick, kl]);
        if reason == self.v.widened_reason {
            if let Some(val) = value {
                let steps = self.lat.pass.widened.get(&ck).cloned().unwrap_or_default();
                self.lat.pass.widened_x.insert(ck.clone(), val);
                let (shown, narrowed) = match self.lat.narrow_out.get(&ck) {
                    Some((_, to, ns)) => (brk!("narrow_meta_stale" => val; *to), ns.clone()),
                    None => (val, Vec::new()),
                };
                self.lat.pass.widened_marks.insert(marker, (shown, steps, narrowed));
            }
        }
        if let Some(ps) = self.lat.pass.sub_parties.remove(&ck) {
            self.lat.pass.conflict_marks.insert(marker, ps);
        }
        self.cell_hole(marker, reason);
        self.lattice_hole_edges(Node::Unk(Unknown::Cell(ck)), marker, reason);
        marker
    }

    /// A join cell with no value has no Cover: its contributions go with it.
    fn withdraw_contributions(&mut self, ck: &LatKey) {
        for c in self.lat.pass.join_contribs.remove(ck).unwrap_or_default() {
            if brk!("join_hole_keeps_contributions" => false; self.store.alive(c)) {
                self.prov.retire_fact(&mut self.h, &mut self.store, &self.v, c);
            }
        }
    }

    /// Every cell of a relation at once, when the key a failure belongs to
    /// is not known: `hole($lattice(Rel), Reason)`.
    fn hole_lattice_rel(&mut self, rel: Sym, reason: Sym) {
        if self.lat.pass.holed_rel.insert(rel) {
            for f in self.store.rel_all(&self.h, rel) {
                self.drop_live(f);
            }
            self.lat.pass.cur.retain(|k, _| k.0 != rel);
            self.lat.pass.sub_cur.retain(|k, _| k.0 != rel);
            let cells: Vec<LatKey> = self.lat.pass.history.keys().filter(|k| k.0 == rel).cloned().collect();
            for ck in cells {
                self.lat.withdraw_history(&mut self.store, &ck);
            }
            let cells: Vec<LatKey> = self.lat.pass.join_contribs.keys().filter(|k| k.0 == rel).cloned().collect();
            for ck in cells {
                self.withdraw_contributions(&ck);
            }
        }
        let marker = self.h.mkf(self.v.s_lattice, &[Term::atom(rel)]);
        self.cell_hole(marker, reason);
        self.lattice_hole_edges(Node::Unk(Unknown::Rel(rel)), marker, reason);
    }

    /// A lattice's hole and what it leaves unknown rest on each other: a
    /// fault is the unknown's root, and a withdrawal rests on whatever
    /// reached the cell.
    fn lattice_hole_edges(&mut self, u: Node, marker: Term, reason: Sym) {
        self.shrug.unk_edges.push((u.clone(), Node::Hole(marker)));
        if self.h.name(reason) == "support_withdrawn" {
            self.shrug.unk_edges.push((Node::Hole(marker), u));
        }
    }

    /// A builtin failed for an error in a rule a lattice decides
    /// (`ERule::lat_close`), held until that lattice closes (`LatFault`). When
    /// the rule concludes into the lattice, the contribution it would have
    /// made is unknown, so the cell it was for (or, when its key is not
    /// bound, every cell of the relation) is a hole — never the ⊕ of the
    /// contributions that survived.
    #[inline(never)]
    fn lattice_fault(&mut self, rule_id: Option<Sym>, s: &Subst, prems: &[PremRef]) -> Result<(), Halt> {
        let Some(rid) = rule_id else { return Ok(()) };
        let Some(r) = self.rule_of(rid) else { return Ok(()) };
        let Some(close) = r.lat_close else { return Ok(()) };
        let reason = self.last_fault.unwrap_or(self.v.arith_type_reason);
        let what = self.conclusion_unknown(&r, s);
        self.lat.pass.pending.push(LatFault { close, what, rule: Some(rid), reason, facts: fact_prems(prems) });
        Ok(())
    }

    /// What a rule's conclusion under `s` is, as something unknown: its
    /// lattice cell, its tuple, or, where the key is not bound, the whole
    /// relation. None for a conclusion `@next` or into a closed lattice.
    fn conclusion_unknown(&mut self, r: &ERule, s: &Subst) -> Option<Unknown> {
        let head = &r.clause.head;
        if head.temporal == Temporal::Next || self.lat.algebra(head.rel).is_cell_lit(head.args.len()) && self.lat.pass.closed.contains(&head.rel) {
            return None;
        }
        self.head_unknown(r, s)
    }

    /// A literal under `s` as something unknown: its tuple, an argument not
    /// bound standing for any value, or every tuple when the book is not bound.
    fn lit_unknown(&mut self, l: &Lit, s: &Subst) -> Unknown {
        let Some(p) = walk(&self.h, l.persp, s).as_atom() else { return Unknown::Rel(l.rel) };
        let args: Vec<Term> = l.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect();
        let Some(s2) = self.unk.bind_unknown(&mut self.h, &args, Subst::new()) else { return Unknown::Rel(l.rel) };
        let args: Vec<Term> = args.iter().map(|t| resolve(&mut self.h, *t, &s2)).collect();
        Unknown::Tuple(l.rel, p, args.into())
    }

    /// The head of `r` under `s` as something unknown, whatever its tick.
    fn head_unknown(&mut self, r: &ERule, s: &Subst) -> Option<Unknown> {
        let head = &r.clause.head;
        let persp = walk(&self.h, head.persp, s).as_atom();
        let kl = self.lat.algebra(head.rel).keylen(head.args.len());
        let lattice = kl.is_some();
        let n = kl.unwrap_or(head.args.len());
        let key: Vec<Term> = head.args[..n].iter().map(|a| resolve(&mut self.h, *a, s)).collect();
        let Some(p) = persp else { return Some(Unknown::Rel(head.rel)) };
        if !lattice {
            // a tuple with an argument not known is every tuple it could be
            let s2 = self.unk.bind_unknown(&mut self.h, &key, Subst::new())?;
            let mut key: Vec<Term> = key.iter().map(|t| resolve(&mut self.h, *t, &s2)).collect();
            // what an undecided step reached may not exist, whatever its unknowns were
            if self.is_unsure(s) {
                key = key.into_iter().map(|t| self.desure(t)).collect();
            }
            return Some(Unknown::Tuple(head.rel, p, key.into()));
        }
        Some(if key.iter().all(|t| self.h.is_ground(*t) && !self.unk.holds_unknown(&self.h, &self.v, *t)) {
            Unknown::Cell((head.rel, p, key.into()))
        } else {
            Unknown::Rel(head.rel)
        })
    }

    /// AFTER A FIXPOINT. A fact that read a value since improved on must also
    /// fire from the value that replaced it — a consumer monotone in it fired
    /// again on it — or the program was not monotone: a defect, unless the
    /// budget cut the evaluation first (`cut`). The firing that read the old
    /// value stays until the close decides it (`settle_stale`).
    ///
    /// Then every withdrawal (a hole) is carried to what rested on it: a
    /// firing that cites a withdrawn fact is removed, and a fact left with no
    /// firing, or with none that is well-founded, is withdrawn in turn; a
    /// lattice cell so withdrawn is a hole, `support_withdrawn`.
    fn lattice_settle(&mut self, cut: bool) -> Result<(), Halt> {
        if self.lat.pass.improved.is_empty() && self.lat.pass.dropped.is_empty() {
            self.store.sweep();
            return Ok(());
        }
        let improved: HashSet<FactId> = std::mem::take(&mut self.lat.pass.improved).into_iter().collect();
        if !cut && brk!("dominance_consequences_kept" => false; true) {
            self.sub_withdraw(&improved)?;
        }
        for x in self.store.citers_of(&improved) {
            if !self.store.alive(x) || self.store.rec(x).base() {
                continue;
            }
            let xrel = self.store.rec(x).rel;
            // a join cell's fact cites the value it replaced: its history,
            // which its Cover replaces at the close
            if self.lat.algebra(xrel).join.is_some() {
                continue;
            }
            // A CONTRIBUTION READ FROM A VALUE SINCE WIDENED is history: the
            // rule, monotone in it, fired again on the value that replaced
            // it and contributed at least as much at the same key.
            if let Some(l) = self.lat.algebra(xrel).join_of {
                if !cut && !self.store.fired_without(x, &self.lat.pass.superseded) && !self.join_refired(l, x)? {
                    if let Some(msg) = self.sub_nonmonotone(x) {
                        return Err(Halt::Strat(msg, String::new()));
                    }
                    return Err(Halt::Bug(format!(
                        "{} was contributed from a value since widened, and nothing at least as large was contributed from the value that replaced it: a consumer was not monotone",
                        self.store.key(&self.h, x)
                    )));
                }
                self.lat.pass.stale.insert(x);
                continue;
            }
            // unless the rule's firing on the value that replaced it faulted,
            // from facts that stand: what it would conclude there is unknown,
            // and the close carries that unknown to x's relation (`poison`)
            if !cut && !self.store.fired_without(x, &self.lat.pass.superseded) && !self.lat.faulted_refire(&self.store, x) {
                if let Some(msg) = self.sub_nonmonotone(x) {
                    return Err(Halt::Strat(msg, String::new()));
                }
                return Err(Halt::Bug(format!(
                    "{} lost every firing when a lattice cell improved: a consumer was not monotone",
                    self.store.key(&self.h, x)
                )));
            }
            self.lat.pass.stale.insert(x);
        }
        let withdrawn = self.h.intern("support_withdrawn");
        let mut dropped: HashSet<FactId> = std::mem::take(&mut self.lat.pass.dropped).into_iter().collect();
        while !dropped.is_empty() {
            let mut left: Vec<FactId> = Vec::new();
            let mut gone: Vec<FactId> = Vec::new();
            let mut lost: HashMap<FactId, (Vec<Sym>, FactId)> = HashMap::new();
            for (f, rules, any, cited) in self.store.drop_firings_citing(&dropped) {
                self.forget_rules(f, &rules);
                if any {
                    left.push(f);
                } else {
                    gone.push(f);
                }
                lost.insert(f, (rules, cited));
            }
            let roots: Vec<FactId> = left
                .into_iter()
                .filter(|f| (self.store.alive(*f) || self.lat.pass.superseded.contains(f)) && !self.store.rec(*f).base())
                .collect();
            if !roots.is_empty() {
                let mut memo: Heights = Heights::default();
                let _ = self.store.heights(&roots, &mut memo);
                gone.extend(roots.into_iter().filter(|f| !memo.contains_key(f)));
            }
            gone.sort_unstable();
            for f in gone {
                let mut src = None;
                if self.store.alive(f) && !self.store.rec(f).base() {
                    let (mut rules, cited) = lost.remove(&f).unwrap_or((Vec::new(), FactId::MAX));
                    let via = (cited != FactId::MAX && !rules.is_empty()).then(|| (cited, rules[0]));
                    src = via.map(|(g, _)| Node::Unk(self.lat.unknown_of(&self.store, g)));
                    rules.extend(self.store.firing_rules(f));
                    self.lat.carry.withdrawn.push((f, rules, via));
                }
                // the hole a withdrawn cell becomes rests on what it cited, not
                // on whatever the carry last worked from
                let src = brk!("withdrawn_cell_stale_src" => self.shrug.carry_src.clone(); src);
                let saved = (std::mem::replace(&mut self.shrug.carry_src, src), std::mem::take(&mut self.wfs.carry_more));
                self.withdraw(f, withdrawn);
                (self.shrug.carry_src, self.wfs.carry_more) = saved;
            }
            dropped = std::mem::take(&mut self.lat.pass.dropped).into_iter().collect();
        }
        self.store.sweep();
        Ok(())
    }

    /// THE CONSEQUENCES OF A DOMINATED VALUE ARE WITHDRAWN (docs/aggregates.md,
    /// "Subsumption, as built"). A value its cell's front dominates is no
    /// answer, and neither is what was concluded from it alone: every fact
    /// of a relation that is no cell, inside the recursion (a read from
    /// outside it fires only once the cell is closed), that no derivation
    /// founds without a dominated value, is retired, and so, in turn, is what
    /// rested on it alone. Each is known not to hold: the values it read are
    /// known to be no answers, so this is no hole and no shrug. The firings
    /// that cited it go. A cell's value that rested on it alone is a consumer
    /// not monotone in the dominance: refused, as `sub_nonmonotone` refuses
    /// one that read the dominated value itself.
    fn sub_withdraw(&mut self, improved: &HashSet<FactId>) -> Result<(), Halt> {
        let dominated: HashSet<FactId> = improved.iter().copied().filter(|f| self.lat.algebra(self.store.rec(*f).rel).sub.is_some()).collect();
        if dominated.is_empty() {
            return Ok(());
        }
        // what rests on them, through every relation of the recursion
        let mut region: Vec<FactId> = Vec::new();
        let mut in_region: HashSet<FactId> = HashSet::new();
        let mut frontier = dominated;
        while !frontier.is_empty() {
            let mut next: HashSet<FactId> = HashSet::new();
            for y in self.store.citers_of(&frontier) {
                if !self.store.alive(y) || self.store.rec(y).base() {
                    continue;
                }
                if in_region.insert(y) {
                    region.push(y);
                    next.insert(y);
                }
            }
            frontier = next;
        }
        if region.is_empty() {
            return Ok(());
        }
        region.sort_unstable();
        // FOUNDED: a cell's value by any firing, a dominated value it was
        // reached through being its history, as a lattice's is; a fact of no
        // cell by a firing that cites no dominated value, or whose rule
        // concluded it again with a value that dominates each dominated one
        // in its place: a consumer monotone in the dominance, so that value
        // is its history too, as a cell's own is
        let stale: HashSet<FactId> = self.lat.pass.superseded.iter().copied().filter(|f| self.lat.algebra(self.store.rec(*f).rel).sub.is_some()).collect();
        let cells: HashSet<Sym> = self.lat.algebras.iter().filter(|(_, a)| a.cell.is_some() || a.join_of.is_some()).map(|(r, _)| *r).collect();
        let mut ups: HashMap<FactId, HashSet<FactId>> = HashMap::new();
        for &y in &region {
            for (_, _, ps) in self.store.firings(y) {
                for p in ps {
                    if let Prem::Fact(g) = p.kind() {
                        if stale.contains(&g) && !ups.contains_key(&g) {
                            let d = brk!("dominance_history_unfounded" => HashSet::new(); self.sub_dominators(g));
                            ups.insert(g, d);
                        }
                    }
                }
            }
        }
        let store = &self.store;
        let refired = |head: FactId, rule: Sym, ps: &[PremRef]| {
            store.firings(head).iter().any(|(r, _, qs)| {
                *r == rule
                    && qs.len() == ps.len()
                    && ps.iter().zip(qs).all(|(p, q)| match (p.kind(), q.kind()) {
                        (Prem::Fact(g), Prem::Fact(h)) if stale.contains(&g) => ups.get(&g).is_some_and(|u| u.contains(&h)),
                        _ => true,
                    })
            })
        };
        let mut memo: Heights = Heights::default();
        let _ = store.heights_where_head(&region, &mut memo, &|head, rule, ps| {
            !cells.contains(&store.rec(head).rel)
                && ps.iter().any(|p| matches!(p.kind(), Prem::Fact(g) if stale.contains(&g)))
                && !refired(head, rule, ps)
        });
        let unfounded: Vec<FactId> = region.iter().copied().filter(|f| !memo.contains_key(f)).collect();
        if unfounded.is_empty() {
            return Ok(());
        }
        if let Some(y) = unfounded.iter().copied().find(|f| cells.contains(&self.store.rec(*f).rel)) {
            return Err(Halt::reject(format!("{} rests only on what a dominated value concluded: a consumer inside the recursion is not \
                     monotone in the dominance (docs/aggregates.md, \"Subsumption, as built\")",
                    self.store.key(&self.h, y)
                )));
        }
        let gone: HashSet<FactId> = unfounded.iter().copied().collect();
        for x in &unfounded {
            self.prov.retire_fact(&mut self.h, &mut self.store, &self.v, *x);
        }
        self.lat.pass.sub_gone.extend(gone.iter().copied());
        for y in self.store.citers_of(&gone) {
            if gone.contains(&y) || self.store.rec(y).base() {
                continue;
            }
            let rules = self.store.drop_firings_of_citing(y, &gone);
            if self.store.alive(y) {
                self.forget_rules(y, &rules);
            }
        }
        Ok(())
    }

    /// The values that dominated `g`, a value of a subsumptive cell: what
    /// beat it, what beat that, and so on.
    fn sub_dominators(&self, g: FactId) -> HashSet<FactId> {
        let rec = self.store.rec(g);
        let args = self.store.args(g);
        let k = self.lat.sub(rec.rel).keylen;
        let ck: LatKey = (rec.rel, rec.persp, args[..k].into());
        let mut v: Box<[Term]> = args[k..].into();
        let mut seen: HashSet<Box<[Term]>> = HashSet::from([v.clone()]);
        let mut out = HashSet::new();
        while let Some(w) = self.lat.pass.sub_beaten.get(&(ck.clone(), v)) {
            if !seen.insert(w.clone()) {
                break;
            }
            if let Some(h) = self.store.get_any(rec.rel, rec.persp, &Self::sub_args(&ck, w)) {
                out.insert(h);
            }
            v = w.clone();
        }
        out
    }

    /// A CONSUMER NOT MONOTONE IN A DOMINANCE: `x` was concluded only from
    /// values since dominated, and its rules concluded nothing as good from
    /// what dominated them. The dominance is the program's own, so this is
    /// the program's defect, found on its data: refused, naming the rule,
    /// what it read and what dominated it. None when no dominated value is
    /// what `x` read.
    fn sub_nonmonotone(&mut self, x: FactId) -> Option<String> {
        if brk!("dominance_nonmonotone_is_bug" => true; false) {
            return None;
        }
        for (rule, _, prems) in self.store.firings(x) {
            for p in prems {
                let Prem::Fact(g) = p.kind() else { continue };
                let rec = self.store.rec(g);
                if !self.lat.pass.superseded.contains(&g) || self.lat.algebra(rec.rel).sub.is_none() {
                    continue;
                }
                let args = self.store.args(g).to_vec();
                let k = self.lat.sub(rec.rel).keylen;
                let ck: LatKey = (rec.rel, rec.persp, args[..k].into());
                let by = self.lat.pass.sub_beaten.get(&(ck.clone(), args[k..].into())).map(|v| fact_key(&self.h, rec.rel, rec.persp, &Self::sub_args(&ck, v)));
                return Some(format!(
                    "program rejected: rule {} is not monotone in the dominance of {}: it concluded {} from {}, which {} dominates, \
                     and nothing its rules concluded from what dominates it is {} or dominates it (docs/aggregates.md, \"Subsumption, as built\")",
                    self.h.name(rule),
                    self.h.name(rec.rel),
                    self.store.key(&self.h, x),
                    self.store.key(&self.h, g),
                    by.unwrap_or_else(|| "a value given later".to_string()),
                    self.store.key(&self.h, x),
                ));
            }
        }
        None
    }

    /// Withdraw a fact whose support is gone: a live one is retired (a
    /// lattice cell's is a hole), a superseded value leaves the history.
    fn withdraw(&mut self, f: FactId, reason: Sym) {
        if self.lat.pass.superseded.remove(&f) {
            self.store.drop_firings(f);
            self.lat.pass.dropped.push(f);
            return;
        }
        if !self.store.alive(f) || self.store.rec(f).base() {
            return;
        }
        let rec = self.store.rec(f);
        let args = self.store.args(f).to_vec();
        if let Some(k) = self.lat.algebra(rec.rel).keylen(args.len()) {
            let ck: LatKey = (rec.rel, rec.persp, args[..k].into());
            // a member of an antichain withdrawn: what it dominated may be the
            // front, so the whole cell is not known
            if self.lat.pass.cur.get(&ck) == Some(&f) || self.lat.pass.sub_cur.get(&ck).is_some_and(|v| v.contains(&f)) {
                self.hole_lattice_cell(ck, reason);
                return;
            }
        }
        self.drop_live(f);
    }

    /// The `derived_by` rows of the rules that no longer fire `f`.
    fn forget_rules(&mut self, f: FactId, rules: &[Sym]) {
        let mut seen: Vec<Sym> = Vec::new();
        for r in rules {
            if seen.contains(r) {
                continue;
            }
            seen.push(*r);
            if !self.store.fired_by(f, *r) {
                self.prov.retire_derived_by(&mut self.h, &mut self.store, &self.v, f, *r);
            }
        }
    }

    /// Close every lattice relation settled below level `lv`: its faults are
    /// decided, the firings that read superseded values settled, its Best
    /// pruned of self-support and, when a rule reads them, its members
    /// written as facts and propagated.
    fn close_lattices_below(&mut self, lv: i64) -> Result<(), Halt> {
        if !self.lat.has_cells() {
            return Ok(());
        }
        let mut due: Vec<Sym> = self
            .lat.cell_rels()
            .filter(|p| !self.lat.pass.closed.contains(p))
            .filter(|p| match self.round_of.get(p) {
                Some(r) => (*r as i64) < lv,
                None => lv == i64::MAX,
            })
            .collect();
        if due.is_empty() {
            return Ok(());
        }
        due.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        self.narrow_gathered(&due)?;
        self.sub_check(&due)?;
        self.apply_lattice_holes(&due)?;
        self.join_covers(&due)?;
        self.settle_stale(&due);
        self.join_gc(&due);
        let mut front = Front::default();
        for p in due {
            self.lat.pass.closed.insert(p);
            self.close_lattice(p, &mut front)?;
        }
        merge_front(&mut front, std::mem::take(&mut self.cur_front));
        if !front.keys.is_empty() {
            self.propagate(front)?;
            self.lattice_settle(false)?;
        }
        self.poison_readers(&[])
    }

    /// THE FAULTS OF A CLOSING LATTICE. Each is applied where every fact the
    /// failed derivation read still stands — a failure on a value since
    /// improved on says nothing about the cell — and all of them are judged
    /// against the lattice as it closed, before any is applied, so which
    /// arrived first decides nothing. A cell holed is withdrawn, and so, in
    /// turn, is whatever rested on it alone (`lattice_settle`). What the cell
    /// would have contributed further is absent, as a holed body cell's row
    /// is; the hole says where.
    fn apply_lattice_holes(&mut self, rels: &[Sym]) -> Result<(), Halt> {
        self.apply_lattice_holes_at(rels, false)
    }

    /// `apply_lattice_holes`, at a wall (`cut`) or at a close.
    fn apply_lattice_holes_at(&mut self, rels: &[Sym], cut: bool) -> Result<(), Halt> {
        let pending = std::mem::take(&mut self.lat.pass.pending);
        let (mine, rest): (Vec<_>, Vec<_>) = pending.into_iter().partition(|x| rels.contains(&x.close));
        self.lat.pass.pending = rest;
        let seeds = brk!("lattice_holes_in_order" => {
            let mut seeds = Vec::new();
            for x in mine {
                if x.facts.iter().all(|f| self.store.alive(*f)) {
                    seeds.extend(self.apply_faults(vec![x]));
                }
            }
            seeds
        }; {
            let standing: Vec<LatFault> = brk!("lattice_alive_unchecked" => mine;
                mine.into_iter().filter(|x| x.facts.iter().all(|f| self.store.alive(*f))).collect());
            self.apply_faults(standing)
        });
        self.poison(seeds, rels, cut)
    }

    /// Apply faults: the cells they hole are withdrawn, the rule holes
    /// written. Returns what they left unknown, for `poison`.
    fn apply_faults(&mut self, faults: Vec<LatFault>) -> Vec<Unknown> {
        // A cell a fault holes has no value to enclose: the fault is its
        // reason, and a widening of it is no hole of its own.
        let widened = self.v.widened_reason;
        let faulted: Vec<Unknown> = faults.iter().filter(|x| x.reason != widened).filter_map(|x| x.what.clone()).collect();
        let faults: Vec<LatFault> = brk!("widen_fault_both" => faults;
            faults.into_iter().filter(|x| {
                x.reason != widened
                    || !faulted.iter().any(|u| match (u, &x.what) {
                        (Unknown::Cell(a), Some(Unknown::Cell(b))) => a == b,
                        (Unknown::Rel(p), Some(w)) => *p == w.rel(),
                        _ => false,
                    })
            }).collect());
        let mut seeds = Vec::new();
        for x in faults {
            match &x.what {
                Some(Unknown::Cell(ck)) => {
                    self.hole_lattice_cell(ck.clone(), x.reason);
                }
                Some(Unknown::Rel(p)) if self.lat.is_cell(*p) => self.hole_lattice_rel(*p, x.reason),
                _ => {}
            }
            if let Some(r) = x.rule {
                self.arith_hole(r, x.reason);
            }
            seeds.extend(x.what);
        }
        seeds
    }

    /// WHAT A HOLE REACHES IS UNKNOWN TOO (docs/aggregates.md, "Holes"). From
    /// each thing a fault left unknown, every active rule that reads it is
    /// solved with it in place — an unknown cell's value decides no
    /// comparison and no sum, so each passes — and what the rule concludes
    /// is unknown in turn: a cell of a closing lattice is withdrawn as
    /// `support_withdrawn`, a cell of a lattice that closes later waits for
    /// its close as a fault, and a tuple of another relation that does not
    /// hold otherwise is absent, with its rule holed. So is what a negation
    /// or a body aggregate could not decide (`lat.carry.undecided`). The
    /// withdrawals are carried to what rested on them (`lattice_settle`) and
    /// what that withdraws is unknown in turn, until nothing moves. It is a
    /// closure over sets, so the order anything arrived in decides nothing.
    fn poison(&mut self, seeds: Vec<Unknown>, closing: &[Sym], cut: bool) -> Result<(), Halt> {
        self.poison_with(seeds, &[], closing, cut)
    }

    /// RULES FIRED AFTER A HOLE (`readers`, a stratum just activated: a rule
    /// reading a lattice from outside its recursion, or what a hole left
    /// unknown in a lower stratum) are solved against every unknown already
    /// carried, as a rule inside the recursion is at the close; and what
    /// their negations and aggregates could not decide is carried on.
    fn poison_readers(&mut self, readers: &[Rc<ERule>]) -> Result<(), Halt> {
        if self.lat.carry.undecided.is_empty() && (readers.is_empty() || self.lat.carry.spread.is_empty()) {
            return Ok(());
        }
        let readers = brk!("lattice_outer_unpoisoned" => &[]; readers);
        self.carrying(|e| {
            e.poison_with(Vec::new(), readers, &[], false)?;
            e.drain_poison()
        })
    }

    /// The holes a carry wrote are news; what a firing on them cannot decide
    /// is carried on.
    fn drain_poison(&mut self) -> Result<(), Halt> {
        loop {
            let more = std::mem::take(&mut self.cur_front);
            if !more.keys.is_empty() {
                self.propagate(more)?;
                self.lattice_settle(false)?;
            }
            if self.lat.carry.undecided.is_empty() {
                return Ok(());
            }
            self.poison_with(Vec::new(), &[], &[], false)?;
        }
    }

    fn poison_with(&mut self, seeds: Vec<Unknown>, readers: &[Rc<ERule>], closing: &[Sym], cut: bool) -> Result<(), Halt> {
        brk!("lattice_poison_off" => return self.lattice_settle(cut); ());
        self.carrying(|e| {
            e.with_walls_lifted(|e| {
                let faults = (e.fault, e.fault_count, e.last_fault);
                let r = e.poison_walk(seeds, readers, closing, cut);
                (e.fault, e.fault_count, e.last_fault) = faults;
                r
            })
        })
    }

    /// `f`, a carry of unknowns: a wall that falls inside it leaves what it
    /// would have reached not known (`carry_broken`).
    fn carrying<T>(&mut self, f: impl FnOnce(&mut Eval) -> Result<T, Halt>) -> Result<T, Halt> {
        let r = f(self);
        if r.is_err() {
            self.wfs.carry_broken = true;
        }
        r
    }

    /// One solution the carry extends, `width` more it holds: charged against
    /// the evaluation's walls, which the closes do not lift for it.
    fn carry_charge(&mut self, width: usize) -> Result<(), Halt> {
        self.wfs.carry_steps += 1;
        self.carry_check(width)
    }

    /// The carry's walls, as charged so far (each unknown a lookup looked at
    /// is a step: `unknown_cands`).
    fn carry_check(&self, width: usize) -> Result<(), Halt> {
        if brk!("carry_unwalled" => false; self.wfs.carry_steps > self.wfs.carry_wall.0) {
            self.wall.spent.set(Some(("steps", self.wfs.carry_steps, self.wfs.carry_wall.0)));
            return Err(Halt::Budget("budget_exhausted", None));
        }
        if brk!("carry_unwalled" => false; self.wfs.carry_rows + width as i64 > self.wfs.carry_wall.1) {
            self.wall.spent.set(Some(("rows", self.wfs.carry_rows + width as i64, self.wfs.carry_wall.1)));
            return Err(Halt::Budget("space_exhausted", None));
        }
        Ok(())
    }

    /// `f` with the walls lifted: what the closes and a wall's cut do once
    /// the evaluation is decided must finish.
    fn with_walls_lifted<T>(&mut self, f: impl FnOnce(&mut Eval) -> T) -> T {
        let walls = (self.budget, self.space);
        (self.budget, self.space) = (i64::MAX, i64::MAX);
        let r = f(self);
        (self.budget, self.space) = walls;
        r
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

    fn poison_walk(&mut self, seeds: Vec<Unknown>, readers: &[Rc<ERule>], closing: &[Sym], cut: bool) -> Result<(), Halt> {
        let withdrawn = self.h.intern("support_withdrawn");
        let mut level: Vec<Unknown> = Vec::new();
        for u in seeds {
            self.note_unknown(u.clone(), None);
            if self.lat.carry.spread.insert(u.clone()) {
                level.push(u);
            }
        }
        self.take_metas(&mut level);
        let mut reached: Vec<(Unknown, Unknown, Sym)> = Vec::new();
        if !readers.is_empty() {
            let mut old: Vec<(String, Unknown)> =
                self.lat.carry.spread.iter().filter(|u| !level.contains(u)).map(|u| (self.unknown_text(u), u.clone())).collect();
            old.sort_by(|a, b| cmp_js(&a.0, &b.0));
            for (_, u) in old {
                self.shrug.carry_src = Some(Node::Unk(u.clone()));
                for (v, rule, from) in self.reached_from(&u, Some(readers))? {
                    reached.push((v, from, rule));
                }
            }
        }
        for (rid, i, s, us) in std::mem::take(&mut self.lat.carry.undecided) {
            let Some(r) = self.rule_of(rid) else { continue };
            // the rest of the body once, for every unknown that leaves it undecided
            self.shrug.carry_src = Some(Node::Unk(us[0].clone()));
            let sols = self.poison_solve(&r, i, s)?;
            for u in us.iter() {
                self.shrug.carry_src = Some(Node::Unk(u.clone()));
                let plain = self.lat.carry.plain.contains(u);
                // A NEGATION A PLAIN HOLE LEFT UNDECIDED holes its rule wherever
                // what it would conclude does not hold another way: it is where
                // what the hole left out would have decided an answer.
                let neg = plain && matches!(r.plan[i], BodyElem::Neg(_));
                for s2 in &sols {
                    if let Some(v) = self.reached_conclusion(&r, s2, plain) {
                        if neg && brk!("plain_neg_unholed" => false; !self.unknown_holds(&v)) {
                            self.arith_hole(rid, withdrawn);
                        }
                        reached.push((v, u.clone(), rid));
                    }
                }
            }
        }
        for (v, u, rule) in reached {
            self.shrug.carry_src = Some(Node::Unk(u.clone()));
            if self.carry(&v, &u, rule, withdrawn, closing) {
                level.push(v);
            }
        }
        self.take_metas(&mut level);
        loop {
            while !level.is_empty() {
                let mut keyed: Vec<(String, Unknown)> = level.drain(..).map(|u| (self.unknown_text(&u), u)).collect();
                keyed.sort_by(|a, b| cmp_js(&a.0, &b.0));
                for (_, u) in keyed {
                    self.shrug.carry_src = Some(Node::Unk(u.clone()));
                    for (v, rule, from) in self.reached_from(&u, None)? {
                        self.shrug.carry_src = Some(Node::Unk(from.clone()));
                        if self.carry(&v, &from, rule, withdrawn, closing) {
                            level.push(v);
                        }
                    }
                    self.shrug.carry_src = Some(Node::Unk(u.clone()));
                }
                self.take_metas(&mut level);
            }
            self.lattice_settle(cut)?;
            let mut gone = std::mem::take(&mut self.lat.carry.withdrawn);
            brk!("lattice_withdrawn_unspread" => gone.clear(); ());
            gone.sort_unstable_by_key(|g| g.0);
            for (f, rules, cited) in gone {
                let u = self.lat.unknown_of(&self.store, f);
                let via = cited.map(|(g, r)| (self.lat.unknown_of(&self.store, g), r));
                if let Some((g, _)) = &via {
                    self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Unk(g.clone())));
                    self.shrug.carry_src = Some(Node::Unk(g.clone()));
                } else {
                    self.shrug.carry_src = None;
                }
                self.note_unknown(u.clone(), via);
                if matches!(u, Unknown::Tuple(..)) {
                    let rule = match self.lat.carry.unknown.get(&u) {
                        Some(Some((_, r))) => Some(*r),
                        _ => rules.first().copied(),
                    };
                    if let Some(r) = rule {
                        self.arith_hole(r, withdrawn);
                    }
                }
                let deplained = self.lat.carry.plain.remove(&u);
                if self.lat.carry.spread.insert(u.clone()) || deplained {
                    level.push(u);
                }
            }
            self.take_metas(&mut level);
            if level.is_empty() {
                self.shrug.carry_src = None;
                return Ok(());
            }
        }
    }

    /// The rule with id `id`.
    fn rule_of(&self, id: Sym) -> Option<Rc<ERule>> {
        self.rule_at.get(&id).map(|i| self.rules[*i].clone())
    }

    /// Does the tuple `u` names hold for certain, as a fact that stands?
    fn unknown_holds(&self, u: &Unknown) -> bool {
        matches!(u, Unknown::Tuple(rel, persp, args) if self.store.get(*rel, *persp, args).is_some_and(|f| self.store.alive(f)) || self.vrow_holds(*rel, *persp, args))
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

    /// The level a fact is complete after: its relation's in its book.
    pub fn fact_level(&self, rel: Sym, persp: Sym) -> i64 {
        self.rel_level(self.books.fact(rel, persp))
    }

    pub fn rel_level(&self, rel: Sym) -> i64 {
        match self.round_of.get(&rel) {
            Some(r) => *r as i64,
            None if self.derived_rels.contains(&rel) => i64::MAX,
            None => 0,
        }
    }

    /// The level after which every solution of `r` is known: its head's, or
    /// the end of the evaluation for a conclusion `@next`.
    fn rule_level(&self, r: &ERule) -> i64 {
        if r.clause.head.temporal == Temporal::Next {
            i64::MAX
        } else {
            self.rel_level(self.books.head(&r.clause.head))
        }
    }

    /// RULES CLOSE, AND ONLY THEN DOES A PLAIN UNKNOWN REACH THEM. Before
    /// level `lv` fires, every rule of a lower level has all its solutions,
    /// so each one closing now is solved against every unknown carried so
    /// far, and a plain unknown carried later reaches it at once. A rule
    /// still open could yet conclude, another way, the tuple an unknown would
    /// reach through it; solved only once it has closed, what a plain hole
    /// leaves unknown is a function of the program, not of the order the
    /// rules fired in, and the TypeScript engine computes the same set.
    fn close_plain_rules(&mut self, lv: i64) -> Result<(), Halt> {
        let fresh: Vec<Rc<ERule>> = self
            .rules
            .iter()
            .filter(|r| r.safe && !self.lat.carry.plain_closed.contains(&r.id) && (lv == i64::MAX || self.rule_level(r) < lv))
            .cloned()
            .collect();
        for r in &fresh {
            self.lat.carry.plain_closed.insert(r.id);
        }
        if brk!("plain_reader_unclosed" => true; false) {
            return Ok(());
        }
        self.poison_readers(&fresh)
    }

    /// Record what an unknown conclusion withdraws; true if it is to be
    /// carried further now.
    fn mark_unknown(&mut self, u: &Unknown, rule: Sym, reason: Sym, closing: &[Sym]) -> bool {
        match u {
            Unknown::Cell(ck) if closing.contains(&ck.0) => {
                self.hole_lattice_cell(ck.clone(), reason);
                true
            }
            Unknown::Rel(p) if closing.contains(p) => {
                self.hole_lattice_rel(*p, reason);
                true
            }
            Unknown::Cell(_) | Unknown::Rel(_) if self.lat.is_cell(u.rel()) => {
                // a lattice still evaluating: its close applies it, and carries it on
                self.lat.pass.pending.push(LatFault { close: u.rel(), what: Some(u.clone()), rule: None, reason, facts: Vec::new() });
                false
            }
            Unknown::Tuple(..) if brk!("lattice_tuple_unspread" => true; self.unknown_holds(u)) => false,
            _ => {
                self.arith_hole(rule, reason);
                true
            }
        }
    }

    /// Every conclusion a rule draws with `u` in place of one of its
    /// premises, and the rule: the rules `only`, or every active one. A
    /// threshold reading `u` is such a premise too (it is monotone: a
    /// quorum reached without `u` stands). A negation or a body aggregate is
    /// not: it fires once what it reads is closed, and what a hole leaves
    /// unknown is known by then, so its firing does not decide it
    /// (`lat.carry.undecided`). An active one reading `u` is a stratum this
    /// evaluation got wrong.
    fn reached_from(&mut self, u: &Unknown, only: Option<&[Rc<ERule>]>) -> Result<Vec<(Unknown, Sym, Unknown)>, Halt> {
        self.carry_check(0)?;
        let rel = u.rel();
        let plain = self.lat.carry.plain.contains(u);
        let rules: Vec<Rc<ERule>> = only.map(|rs| rs.to_vec()).unwrap_or_else(|| self.active.clone());
        let mut out = Vec::new();
        for r in rules {
            if plain && only.is_none() && !self.lat.carry.plain_closed.contains(&r.id) {
                continue;
            }
            self.reached_through(&r, u, only.is_none(), &mut out)?;
        }
        // A RULE ANSWERED ON DEMAND fires at no level: an unknown reaches its
        // head through a positive premise as through a bottom-up rule's, and its
        // readers from there (a negation in it reads holes at each call)
        if only.is_none() && brk!("demand_poison_skipped" => false; true) {
            let open: Vec<Rc<ERule>> = self.demand.rels.iter()
                .filter(|(rel, _)| self.demand.answers_open(*rel))
                .flat_map(|(_, rs)| rs.iter().filter(|r| r.plan.iter().any(|b| matches!(b, BodyElem::Pos(l) if l.rel == rel))).cloned())
                .collect();
            for r in open {
                let pos: Vec<usize> = (0..r.plan.len()).filter(|&i| matches!(&r.plan[i], BodyElem::Pos(l) if l.rel == rel)).collect();
                for i in pos {
                    let BodyElem::Pos(l) = &r.plan[i] else { continue };
                    let Some(s0) = self.unknown_binds(l, u, &Subst::new()) else { continue };
                    for s in self.poison_solve(&r, i, s0)? {
                        if let Some(v) = self.reached_conclusion(&r, &s, plain) {
                            out.push((v, r.id, u.clone()));
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    /// `reached_from` over one rule `r`; `all`, the walk of every active rule.
    fn reached_through(&mut self, r: &Rc<ERule>, u: &Unknown, all: bool, out: &mut Vec<(Unknown, Sym, Unknown)>) -> Result<(), Halt> {
        let rel = u.rel();
        let plain = self.lat.carry.plain.contains(u);
        let only: Option<()> = (!all).then_some(());
        {
            for i in 0..r.plan.len() {
                let s0 = match &r.plan[i] {
                    BodyElem::Pos(l) if l.rel == rel => self.unknown_binds(l, u, &Subst::new()),
                    BodyElem::Agg(a) if a.op == AggOp::AtLeast => {
                        let lits: Vec<Lit> = a.body.iter().filter_map(|b| match b {
                            BodyElem::Pos(l) if l.rel == rel => Some(l.clone()),
                            _ => None,
                        }).collect();
                        let mut found = Vec::new();
                        for l in lits {
                            if let Some(s0) = self.unknown_binds(&l, u, &Subst::new()) {
                                found.push(s0);
                            }
                        }
                        let BodyElem::Agg(ag) = &r.plan[i] else { continue };
                        let ag = ag.clone();
                        for s0 in found {
                            for s in self.poison_solve(r, i, s0)? {
                                if brk!("shrug_thr_bound_off" => false; true) && self.thr_short(r.id, &ag, &s)? {
                                    continue;
                                }
                                if let Some(v) = self.reached_conclusion(r, &s, plain) {
                                    // an open group rests on every member not
                                    // certain, whichever unknown arrived last
                                    let also = brk!("shrug_thr_cosource_off" => Vec::new(); self.thr_open_unknowns(r.id, &ag, &s)?);
                                    for w in also.into_iter().filter(|w| w != u) {
                                        out.push((v.clone(), r.id, w));
                                    }
                                    out.push((v, r.id, u.clone()));
                                }
                            }
                        }
                        continue;
                    }
                    BodyElem::Neg(_) if self.lat.carry.plain.contains(u) => None,
                    // a late `unknown(A)` a strict reader could read is `meta_late`
                    BodyElem::Neg(_) | BodyElem::Agg(_) if rel == self.v.unknown => None,
                    // its correlations seal in the order of the data, after the carry of each layer
                    BodyElem::Agg(a) if self.ds.elems.contains(&(r.id, a.at)) => None,
                    b @ (BodyElem::Neg(_) | BodyElem::Agg(_)) if only.is_none() && b.lits_deep().iter().any(|l| l.rel == rel) => {
                        return Err(Halt::Bug(format!(
                            "rule {} fired before {} was closed: a negation or an aggregate read it while a hole could still reach it",
                            self.h.name(r.id),
                            self.unknown_text(u)
                        )));
                    }
                    _ => None,
                };
                let Some(s0) = s0 else { continue };
                for s in self.poison_solve(r, i, s0)? {
                    if let Some(v) = self.reached_conclusion(r, &s, plain) {
                        out.push((v, r.id, u.clone()));
                    }
                }
            }
        }
        Ok(())
    }

    /// What `r` concludes under `s`, reached from something unknown (`plain`
    /// when only plain holes reached it). A conclusion for the next tick is
    /// no unknown of this one: it is not staged, its rule is holed, and it is
    /// an unknown of the next (`stage_unknown`).
    fn reached_conclusion(&mut self, r: &ERule, s: &Subst, plain: bool) -> Option<Unknown> {
        if r.clause.head.temporal == Temporal::Next {
            let withdrawn = self.h.intern("support_withdrawn");
            self.arith_hole(r.id, withdrawn);
            self.stage_unknown(r, s, plain);
            return None;
        }
        self.conclusion_unknown(r, s)
    }

    /// A HOLE AT T REACHES T+1. What an unknown kept from being staged is
    /// not absent at T+1 but unknown there, as it was at T: a lattice cell
    /// an unknown value was staged for is a hole at its close (and the
    /// contributions staged beside it with it), a tuple is carried on to
    /// what reads it. Absent, it would read as false, and a count, a min or
    /// a lattice at T+1 would be a definite answer over what is not known.
    fn stage_unknown(&mut self, r: &ERule, s: &Subst, plain: bool) {
        if brk!("carry_drops_hole" => true; false) {
            return;
        }
        if let Some(u) = self.head_unknown(r, s) {
            let p = self.staged_unknown.entry(u).or_insert(plain);
            *p &= plain;
        }
    }

    /// A CONCLUSION STAGED FROM WHAT WAS WITHDRAWN SINCE. A fact a lattice
    /// withdrew after a rule `@next` read it is no support at T+1: the fact
    /// stands on another firing that read only what stands, or it is gone
    /// when what it read is known not to hold (a dominated value, or what one
    /// alone concluded), or it is an unknown of T+1 as it would be had the
    /// hole reached it before it was staged (`stage_unknown`).
    fn settle_staged(&mut self) {
        if !self.lat.has_cells() || brk!("staged_keeps_withdrawn" => true; false) {
            return;
        }
        let store = &self.store;
        let dead = |ps: &[PremRef]| ps.iter().any(|p| matches!(p.kind(), Prem::Fact(f) if !store.alive(f)));
        let mut keys: Vec<FKey> = self.staged.iter().filter(|(_, f)| dead(&f.prems)).map(|(k, _)| k.clone()).collect();
        if keys.is_empty() {
            return;
        }
        keys.sort_by_cached_key(|k| fact_key(&self.h, k.0, k.1, &k.2));
        let withdrawn = self.h.intern("support_withdrawn");
        for k in keys {
            let alts = self.staged_alts.remove(&k).unwrap_or_default();
            let store = &self.store;
            let dead = |ps: &[PremRef]| ps.iter().any(|p| matches!(p.kind(), Prem::Fact(f) if !store.alive(f)));
            let known_false = |ps: &[PremRef]| {
                ps.iter().any(|p| {
                    matches!(p.kind(), Prem::Fact(f) if self.lat.pass.sub_gone.contains(&f)
                        || self.lat.pass.superseded.contains(&f) && self.lat.algebra(store.rec(f).rel).sub.is_some())
                })
            };
            let f = &self.staged[&k];
            let unknown = !known_false(&f.prems) || alts.iter().any(|(_, ps)| dead(ps) && !known_false(ps));
            if let Some((rule, prems)) = alts.into_iter().find(|(_, ps)| !dead(ps)) {
                let f = self.staged.get_mut(&k).unwrap();
                (f.rule, f.prems) = (rule, prems);
                continue;
            }
            let f = self.staged.remove(&k).unwrap();
            if unknown {
                self.arith_hole(f.rule, withdrawn);
                let l = self.carried.get(&f.rel).copied().unwrap_or(f.rel);
                let u = match self.lat.algebra(l).keylen(f.args.len()) {
                    Some(n) => Unknown::Cell((l, f.persp, f.args[..n].into())),
                    None => Unknown::Tuple(f.rel, f.persp, f.args.into()),
                };
                *self.staged_unknown.entry(u).or_insert(false) &= false;
            }
        }
    }

    /// The row a boundary writes for an unknown staged into tick `tick`:
    /// `hole($next(Rel, Persp, Tick, Args), Reason)`, `$any` where the
    /// perspective or the arguments are not known, `Args` a lattice cell's
    /// key or a tuple's arguments; `support_withdrawn`, or `fault_left_out`
    /// when only plain holes reached it.
    fn next_hole(&mut self, u: &Unknown, plain: bool, tick: u32) -> [Term; 2] {
        let any = self.h.atom("$any");
        let (rel, persp, args) = match u {
            Unknown::Cell((rel, p, key)) => (*rel, Term::atom(*p), self.h.list(key)),
            Unknown::Tuple(rel, p, args) => (*rel, Term::atom(*p), self.h.list(args)),
            Unknown::Rel(rel) => (*rel, any, any),
        };
        let f = self.h.intern("$next");
        let id = self.h.mkf(f, &[Term::atom(rel), persp, Term::int(tick as i64), args]);
        let reason = self.h.atom(if plain { "fault_left_out" } else { "support_withdrawn" });
        [id, reason]
    }

    /// The unknowns a boundary carried into `tick`, read back from its
    /// `$next` holes, so a snapshot reopened carries them as the evaluation
    /// that wrote them did.
    fn carried_unknowns(&mut self, tick: u32) -> Vec<(Unknown, bool)> {
        let holes = self.store.rel_all(&self.h, self.v.hole);
        if holes.is_empty() {
            return Vec::new();
        }
        let next = self.h.intern("$next");
        let below = self.h.intern("$below");
        let any = self.h.atom("$any");
        let plain = self.h.atom("fault_left_out");
        let mut out = Vec::new();
        for id in holes {
            let a = self.store.args(id).to_vec();
            let (TermK::Func(i), reason) = (a[0].kind(), a[1]) else { continue };
            let fa = self.h.fargs(i).to_vec();
            // `$below(Rel, Book, Args)`: what the world below had no answer for
            let (rel, p, args) = if self.h.fname(i) == below && fa.len() == 3 {
                (fa[0].as_atom(), fa[1], fa[2])
            } else if self.h.fname(i) == next && fa.len() == 4 && fa[2].as_int() == Some(tick as i64) {
                (fa[0].as_atom(), fa[1], fa[3])
            } else {
                continue;
            };
            let Some(rel) = rel else { continue };
            let u = if p == any {
                Unknown::Rel(rel)
            } else {
                let Some(p) = p.as_atom() else { continue };
                let args = self.h.unlist(args);
                if self.lat.algebra(rel).is_cell_key(args.len()) {
                    Unknown::Cell((rel, p, args.into()))
                } else {
                    Unknown::Tuple(rel, p, args.into())
                }
            };
            self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Hole(a[0])));
            self.shrug.holes_now.push((a[0], reason.as_atom().unwrap_or(self.v.hole)));
            out.push((u, reason == plain));
        }
        out
    }

    /// Something unknown a literal could read under `s`, of those carried;
    /// `plain`, what a plain hole left too.
    fn read_unknown(&mut self, l: &Lit, s: &Subst, plain: bool) -> Option<Unknown> {
        let cands = brk!("neg_unknown_unbound" => self.lat.carry.lat_unknown_rel.get(&l.rel).cloned().unwrap_or_default(); self.unknown_cands(l, s));
        cands
            .into_iter()
            .find(|u| self.lat.carry.spread.contains(u) && (plain || !self.lat.carry.plain.contains(u)) && brk!("neg_unknown_unbound" => true; self.unknown_binds(l, u, s).is_some()))
    }

    /// The unknowns `l` could read under `s`, in the order they were noted:
    /// those at its most selective bound argument, or every one of its
    /// relation when none is bound.
    fn unknown_cands(&mut self, l: &Lit, s: &Subst) -> Vec<Unknown> {
        if !self.lat.carry.lat_unknown_rel.contains_key(&l.rel) {
            return Vec::new();
        }
        let wild = self.unk.unknown_value;
        let mut best: Option<(usize, Term, usize)> = None;
        for (i, a) in l.args.iter().enumerate() {
            let t = resolve(&mut self.h, *a, s);
            if !self.h.is_ground(t) || self.unk.holds_unknown(&self.h, &self.v, t) {
                continue;
            }
            let n = [t, wild].iter().map(|k| self.lat.carry.unknown_at.get(&(l.rel, i, *k)).map_or(0, |v| v.len())).sum::<usize>();
            if best.is_none_or(|b| n < b.2) {
                best = Some((i, t, n));
            }
        }
        let all = &self.lat.carry.lat_unknown_rel[&l.rel];
        let Some((i, k, _)) = brk!("unknown_scan" => None; best) else {
            self.wfs.carry_steps += all.len() as i64;
            return all.clone();
        };
        let mut seqs: Vec<u32> = [k, wild]
            .iter()
            .filter_map(|k| self.lat.carry.unknown_at.get(&(l.rel, i, *k)))
            .chain(self.lat.carry.unknown_any.get(&l.rel))
            .flatten()
            .copied()
            .collect();
        seqs.sort_unstable();
        seqs.dedup();
        self.wfs.carry_steps += seqs.len() as i64;
        seqs.into_iter().map(|q| all[q as usize].clone()).collect()
    }

    /// `f`, where a firing's element may read something unknown: in a rule
    /// firing, at the top of its body, once some hole has reached anything.
    fn undecided_read<T>(&mut self, depth: usize, rule_id: Option<Sym>, f: impl FnOnce(&mut Eval) -> T) -> Option<T> {
        (depth == 0 && self.firing && rule_id.is_some() && !self.lat.carry.spread.is_empty()).then(|| f(self))
    }

    /// EVERY SOLUTION THE AGGREGATE'S INNER BODY MIGHT HAVE over something
    /// unknown under the correlation `s` (`poison_solve_plan`, each literal
    /// in turn over each unknown it could read), as the group it would fall
    /// in and the member it would be: what `reach_of` decides the groups by.
    /// A solution the rest of the body refuses is none, so an aggregate that
    /// reaches an unknown only through one is decided.
    fn agg_possibles(&mut self, rid: Sym, a: &Agg, s: &Subst) -> Result<Vec<Possible>, Halt> {
        let Some(plan) = self.agg_plans.get(&(rid, a.at)).cloned() else { return Ok(Vec::new()) };
        let inner: Vec<BodyElem> = plan.inner_order.iter().map(|i| a.body[*i].clone()).collect();
        let outer: Vec<Sym> = self.lat.cell_rels().collect();
        let mut out: Vec<Possible> = Vec::new();
        let mut seen: HashSet<Possible> = HashSet::new();
        for (k, b) in inner.iter().enumerate() {
            let (neg, l) = match b {
                BodyElem::Pos(l) => (false, l),
                BodyElem::Neg(l) => (true, l),
                _ => continue,
            };
            // a negation's variables nothing else reads: `not p(K, _)` is decided by any p(K, _)
            let mut free: Vec<Sym> = Vec::new();
            if neg {
                let mut here = Vec::new();
                b.vars(&self.h, &mut here);
                let mut elsewhere: Vec<Sym> = a.shared.clone();
                for t in a.vals.iter().chain(a.keys.iter()) {
                    self.h.vars_of(*t, &mut elsewhere);
                }
                for (j, e) in inner.iter().enumerate() {
                    if j != k {
                        e.vars(&self.h, &mut elsewhere);
                    }
                }
                free = here.into_iter().filter(|v| !elsewhere.contains(v)).collect();
            }
            for u in self.unknown_cands(l, s) {
                if !self.lat.carry.spread.contains(&u) {
                    continue;
                }
                let Some(s0) = self.unknown_binds(l, &u, s) else { continue };
                let s0 = if !neg && self.sure_unknown(&u) { s0 } else { self.unsure(s0) };
                for ps in self.poison_solve_plan(&inner, &outer, k, s0)? {
                    if neg && brk!("agg_reach_neg_fact_ignored" => false; self.neg_decided(l, &ps, &free)?) {
                        continue;
                    }
                    let mut pat = Vec::with_capacity(plan.group.len());
                    let mut lab = Vec::with_capacity(plan.group.len());
                    for i in &plan.group {
                        let t = resolve(&mut self.h, Term::var(a.shared[*i]), &ps);
                        let known = self.h.is_ground(t) && !self.unk.holds_unknown(&self.h, &self.v, t);
                        pat.push(brk!("agg_reach_whole" => None; known.then_some(t)));
                        lab.push(if known { None } else { self.unk_parts(t).map(|(_, ex, _)| (t, ex)) });
                    }
                    let mut proj = Vec::with_capacity(a.vals.len() + a.keys.len());
                    for t in a.vals[a.params()..].iter().chain(a.keys.iter()) {
                        proj.push(resolve(&mut self.h, *t, &ps));
                    }
                    let proj = a.plain_keys(&self.h, proj);
                    let known = proj.iter().all(|t| self.h.is_ground(*t) && !self.unk.holds_unknown(&self.h, &self.v, *t));
                    let sure = !self.is_unsure(&ps);
                    let p = Possible { pat, lab, sproj: proj.clone(), sure, proj: known.then_some(proj), neg: brk!("agg_reach_neg_certain" => false; neg), u: u.clone() };
                    if seen.insert(p.clone()) {
                        out.push(p);
                    }
                }
            }
        }
        Ok(out)
    }

    /// A NEGATION A FACT DECIDES under `ps`, its variables nothing else reads
    /// (`free`) left open: the member it would take away is out in every
    /// completion, so it is no possible. Undecided where an argument is not
    /// known, and asked only of a relation not answered on demand.
    fn neg_decided(&mut self, l: &Lit, ps: &Subst, free: &[Sym]) -> Result<bool, Halt> {
        if self.demand.on(l.rel) {
            return Ok(false);
        }
        let s: Subst = ps.iter().filter(|(k, _)| !free.contains(k)).copied().collect();
        if !walk(&self.h, l.persp, &s).is_atom() {
            return Ok(false);
        }
        for a in &l.args {
            let t = resolve(&mut self.h, *a, &s);
            let mut vs = Vec::new();
            self.h.vars_of(t, &mut vs);
            if self.unk.holds_unknown(&self.h, &self.v, t) || vs.iter().any(|v| !free.contains(v)) {
                return Ok(false);
            }
        }
        // `match_exists` answers whether the negation holds: nothing matches
        Ok(!self.match_exists(l, &s)?)
    }

    /// THE UNKNOWNS A GROUP DEPENDS ON, of those its possibles `ps` (the
    /// group's own, `PossIndex::at`) might add or take away: none when its
    /// value is the same under every completion of them. `projs` and `vals`
    /// are the group's known members, which hold under every completion (a
    /// member that might be out is a possible of its own), and `value` its
    /// value over them. A fault every completion keeps is the group's value
    /// whatever they add (`fault_certain`). A member that might be taken
    /// away (an undecided negation), or whose projection is not known,
    /// changes it; one whose projection a set (count, sum, the holistic
    /// ones) already holds does not. The new members are decided together,
    /// each kind by its own algebra: a count by any, a sum by any not 0 (by
    /// any at all where it has no member yet: a 0 makes the group), an order
    /// by any it improves on, a median or quantile by the lower ones all
    /// added or the higher ones all added (its index moves by at most one a
    /// member, so these are its extremes), a rank by all of them added (it
    /// only grows). A projection several unknowns could add rests on each of
    /// them: the group moves if any one holds.
    #[allow(clippy::too_many_arguments)]
    fn reach_of(&self, op: AggOp, param: Result<Option<Val>, Sym>, rk: Option<&RankKey>, projs: &[&[Term]], vals: &[Term], value: CellValue, ps: &[&Possible]) -> Vec<Unknown> {
        if let Some(k) = rk {
            return self.reach_of_rank(k, projs, value, ps);
        }
        let mut us: Vec<Unknown> = Vec::new();
        if brk!("agg_reach_fault_relabel" => false; self.fault_certain(op, &param, vals, value, ps)) {
            return us;
        }
        let held: HashSet<&[Term]> = if op.dedup_by_projection() { projs.iter().copied().collect() } else { HashSet::new() };
        // each new projection, with every unknown that could add it
        let mut fresh: Vec<(Result<Val, Sym>, Vec<&Unknown>)> = Vec::new();
        let mut at_proj: HashMap<&[Term], usize> = HashMap::new();
        for p in ps {
            match &p.proj {
                Some(proj) if !p.neg => {
                    if op.dedup_by_projection() {
                        if brk!("agg_reach_dedup_any" => true; held.contains(proj.as_slice())) {
                            continue;
                        }
                        if let Some(k) = at_proj.get(proj.as_slice()) {
                            brk!("agg_reach_alias_first" => (); fresh[*k].1.push(&p.u));
                            continue;
                        }
                        at_proj.insert(proj.as_slice(), fresh.len());
                    }
                    fresh.push((op.lift(&self.v, proj[0]), vec![&p.u]));
                }
                _ => {
                    if !us.contains(&p.u) {
                        us.push(p.u.clone());
                    }
                }
            }
        }
        let now = match value {
            CellValue::Value(t) => op.lift(&self.v, t).ok(),
            _ => None,
        };
        let all: Vec<usize> = (0..fresh.len()).collect();
        let moved: Vec<usize> = match op.class() {
            _ if fresh.is_empty() => Vec::new(),
            Class::Invertible if op == AggOp::Sum && brk!("agg_reach_sum_empty" => true; !matches!(value, CellValue::Empty)) => {
                all.into_iter().filter(|k| brk!("agg_reach_sum_zero" => false; fresh[*k].0 != Ok(Val::Int(0)))).collect()
            }
            Class::IdempotentOrder => match now {
                Some(acc) => all
                    .into_iter()
                    .filter(|k| brk!("agg_reach_bound_any" => false; !fresh[*k].0.is_ok_and(|x| matches!(op.insert(&self.v, Some(acc), x), Ok(Step::Tied | Step::Unchanged)))))
                    .collect(),
                None => all,
            },
            Class::Holistic => {
                let known: Result<Vec<Val>, Sym> = vals.iter().map(|t| op.lift(&self.v, *t)).collect();
                let at = |extra: &[Val]| -> Result<Option<Val>, Sym> {
                    let mut xs = known.clone()?;
                    xs.extend_from_slice(extra);
                    op.holistic(&self.v, param?, &xs)
                };
                let adds: Result<Vec<Val>, Sym> = fresh.iter().map(|f| f.0).collect();
                let stays = match (adds, now) {
                    (Ok(adds), Some(v)) if op == AggOp::Rank => at(&adds) == Ok(Some(v)),
                    (Ok(adds), None) if op == AggOp::Rank && matches!(value, CellValue::Empty) => at(&adds) == Ok(None),
                    (Ok(adds), Some(v)) => {
                        let lo: Vec<Val> = adds.iter().copied().filter(|x| val_lt(x, &v)).collect();
                        let hi: Vec<Val> = adds.iter().copied().filter(|x| val_lt(&v, x)).collect();
                        brk!("agg_reach_holistic_low_only" => at(&lo) == Ok(Some(v)); at(&lo) == Ok(Some(v)) && at(&hi) == Ok(Some(v)))
                    }
                    _ => false,
                };
                if stays { Vec::new() } else { all }
            }
            _ => all,
        };
        for k in moved {
            for u in &fresh[k].1 {
                if !us.contains(u) {
                    us.push((*u).clone());
                }
            }
        }
        us
    }

    /// A FAULT EVERY COMPLETION KEEPS: the group's value is a hole no member
    /// its possibles `ps` add can mend, for the known members that faulted
    /// hold in every completion. A member no fold reads (or a percent or
    /// subject none reads) is `agg_type_error` whatever joins it: the fold
    /// stops at the first, and a sum's total is checked only at its finish.
    /// A sum's overflow is kept when the total is out of range at both ends
    /// of what the possibles could add or take away; a possible whose
    /// projection is not known could mend it.
    fn fault_certain(&self, op: AggOp, param: &Result<Option<Val>, Sym>, vals: &[Term], value: CellValue, ps: &[&Possible]) -> bool {
        let CellValue::Hole(r) = value else { return false };
        if r == self.v.agg_type_reason {
            return vals.iter().any(|t| op.lift(&self.v, *t).is_err()) || (op.class() == Class::Holistic && param.is_err());
        }
        if r != self.v.agg_overflow_reason || op != AggOp::Sum {
            return false;
        }
        if brk!("agg_reach_overflow_kept" => true; false) {
            return true;
        }
        let mut total: i128 = 0;
        for t in vals {
            match op.lift(&self.v, *t) {
                Ok(Val::Int(n)) => total += n,
                _ => return false,
            }
        }
        let (mut lo, mut hi) = (total, total);
        for p in ps {
            let Some(proj) = &p.proj else { return false };
            let Ok(Val::Int(n)) = op.lift(&self.v, proj[0]) else { return false };
            if p.neg {
                lo -= n.abs();
                hi += n.abs();
            } else {
                lo += n.min(0);
                hi += n.max(0);
            }
        }
        hi < INT_MIN as i128 || lo > INT_MAX as i128
    }

    /// A rank over a tuple's directions and subject under `s`; none for any
    /// other aggregate.
    fn rank_key(&mut self, a: &Agg, s: &Subst) -> Option<RankKey> {
        if !a.rank_tuple() {
            return None;
        }
        let ts: Vec<Term> = a.vals.iter().map(|t| resolve(&mut self.h, *t, s)).collect();
        Some(RankKey { desc: a.rank_desc(&self.h), subject: key_atoms(&self.h, &self.v, &ts) })
    }

    /// `reach_of` for a rank over a tuple: the group moves when adding every
    /// projection the possibles could add changes the subject's rank (a rank
    /// only grows as members are added, and a subject none of them is can
    /// only gain its place by being added itself).
    fn reach_of_rank(&self, k: &RankKey, projs: &[&[Term]], value: CellValue, ps: &[&Possible]) -> Vec<Unknown> {
        let mut us: Vec<Unknown> = Vec::new();
        let known: Result<Vec<Vec<KeyAtom>>, Sym> = projs.iter().map(|p| key_atoms(&self.h, &self.v, p)).collect();
        if let CellValue::Hole(r) = value {
            if brk!("agg_reach_fault_relabel" => false; r == self.v.agg_type_reason && (known.is_err() || k.subject.is_err())) {
                return us;
            }
        }
        let held: HashSet<&[Term]> = projs.iter().copied().collect();
        let mut fresh: Vec<(Result<Vec<KeyAtom>, Sym>, Vec<&Unknown>)> = Vec::new();
        let mut at_proj: HashMap<&[Term], usize> = HashMap::new();
        for p in ps {
            match &p.proj {
                Some(proj) if !p.neg => {
                    if brk!("agg_reach_dedup_any" => true; held.contains(proj.as_slice())) {
                        continue;
                    }
                    if let Some(i) = at_proj.get(proj.as_slice()) {
                        brk!("agg_reach_alias_first" => (); fresh[*i].1.push(&p.u));
                        continue;
                    }
                    at_proj.insert(proj.as_slice(), fresh.len());
                    fresh.push((key_atoms(&self.h, &self.v, proj), vec![&p.u]));
                }
                _ => {
                    if !us.contains(&p.u) {
                        us.push(p.u.clone());
                    }
                }
            }
        }
        let at = |extra: &[Vec<KeyAtom>]| -> Result<Option<Val>, Sym> {
            let mut xs = known.clone()?;
            xs.extend_from_slice(extra);
            Ok(Sorted::of_keys(k.desc.clone(), xs).rank_of(k.subject.as_ref().map_err(|r| *r)?))
        };
        let adds: Result<Vec<Vec<KeyAtom>>, Sym> = fresh.iter().map(|f| f.0.clone()).collect();
        let now = match value {
            CellValue::Value(t) => self.v_int(t),
            _ => None,
        };
        let stays = match (adds, now) {
            (Ok(adds), Some(v)) => at(&adds) == Ok(Some(Val::Int(v))),
            (Ok(adds), None) if matches!(value, CellValue::Empty) => at(&adds) == Ok(None),
            _ => false,
        };
        if brk!("rank_reach_blind" => false; !stays) {
            for f in &fresh {
                for u in &f.1 {
                    if !us.contains(u) {
                        us.push((*u).clone());
                    }
                }
            }
        }
        us
    }

    fn v_int(&self, t: Term) -> Option<i128> {
        match t.kind() {
            TermK::Int(n) => Some(n as i128),
            _ => None,
        }
    }

    /// Quantile's percent or rank's subject under `s`, as the fold reads it.
    fn agg_param(&mut self, a: &Agg, s: &Subst) -> Result<Option<Val>, Sym> {
        if a.op.params() == 0 || a.rank_tuple() {
            return Ok(None);
        }
        match resolve(&mut self.h, a.vals[0], s).kind() {
            TermK::Int(n) => Ok(Some(Val::Int(n as i128))),
            _ => Err(self.v.agg_type_reason),
        }
    }

    /// WHAT THE AGGREGATE DID NOT DECIDE under the correlation `mk`, decided
    /// once: each sealed group whose value an unknown could change, with the
    /// unknowns it rests on — as `seal_cells` sealed it (`cell_reach`) where
    /// this firing sealed it (`sealed_now`), else decided here over the
    /// value it was sealed with, which no possible reached then — and each
    /// group pattern of a possible no sealed group names (its group not
    /// known, or not among those sealed), with the unknowns that could make
    /// it.
    fn reach_memo_of(&mut self, rid: Sym, a: &Agg, s: &Subst, mk: &datastrat::AggKey, ps: Vec<Possible>, sealed_now: bool) -> Result<ReachMemo, Halt> {
        let (plan, _) = self.agg_corr(rid, a, s)?;
        let cells: Vec<CellId> = self.memo.agg_memo.get(mk).map(|cs| cs.to_vec()).unwrap_or_default();
        let index = PossIndex::of(&ps);
        let mut named = vec![false; ps.len()];
        let mut groups: Vec<(Box<[Term]>, Rc<[Unknown]>, Option<Term>)> = Vec::new();
        for c in cells {
            let (key, value, op) = {
                let r = self.store.cell(c);
                (r.key.clone(), r.value, r.op)
            };
            let g: Vec<Term> = plan.group.iter().map(|i| key[*i]).collect();
            for n in index.exact.get(&g).into_iter().flatten() {
                named[*n] = true;
            }
            let us: Rc<[Unknown]> = match self.memo.cell_reach.get(&c) {
                Some(us) if brk!("agg_reach_redecide" => false; true) => us.clone(),
                _ if sealed_now && brk!("agg_reach_redecide" => false; true) => continue,
                _ => {
                    let (projs, vals): (Vec<Box<[Term]>>, Vec<Term>) = self.store.cell_members(c).iter().map(|m| (m.proj.clone(), m.value)).unzip();
                    let projs: Vec<&[Term]> = projs.iter().map(|p| &p[..]).collect();
                    let param = self.agg_param(a, s);
                    let rk = self.rank_key(a, s);
                    let mine = index.at(&ps, &g);
                    self.reach_of(op, param, rk.as_ref(), &projs, &vals, value, &mine).into()
                }
            };
            if !us.is_empty() {
                groups.push((key, us, self.memo.cell_cond.get(&c).copied()));
            }
        }
        // the groups sealed under this correlation, which a group an unknown
        // makes is none of
        let sealed: Vec<Vec<Term>> = self
            .memo.agg_memo
            .get(mk)
            .map(|cs| cs.to_vec())
            .unwrap_or_default()
            .into_iter()
            .map(|c| {
                let key = &self.store.cell(c).key;
                plan.group.iter().map(|i| key[*i]).collect()
            })
            .collect();
        let mut unnamed: Vec<(Vec<Option<Term>>, Vec<Option<Term>>, Vec<Unknown>)> = Vec::new();
        let mut at_pat: HashMap<(Vec<Option<Term>>, Vec<Option<Term>>), usize> = HashMap::new();
        let mut seen: HashSet<(&[Option<Term>], &Unknown)> = HashSet::new();
        for (n, p) in ps.iter().enumerate() {
            if named[n] || !seen.insert((&p.pat, &p.u)) {
                continue;
            }
            // a labeled position is the unknown, known not to be a group sealed
            let mut labs: Vec<Option<Term>> = vec![None; p.pat.len()];
            if p.labeled_open() && brk!("label_new_anonymous" => false; true) {
                let at = p.pat.iter().position(|t| t.is_none()).unwrap();
                if let Some((t, own)) = p.lab[at].clone() {
                    let (label, _, sure) = self.unk_parts(t).unwrap();
                    let mut ex = own;
                    ex.extend(sealed.iter().filter(|g| p.pat.iter().zip(g.iter()).all(|(q, x)| q.is_none_or(|q| q == *x))).map(|g| g[at]));
                    labs[at] = Some(self.mk_unk(label, &ex, sure));
                }
            }
            let k = (p.pat.clone(), labs);
            match at_pat.get(&k) {
                Some(i) => unnamed[*i].2.push(p.u.clone()),
                None => {
                    at_pat.insert(k.clone(), unnamed.len());
                    unnamed.push((k.0, k.1, vec![p.u.clone()]));
                }
            }
        }
        // the member count or total of a group an unknown makes, where it is the same under every completion
        let mut valued: Vec<Option<Term>> = Vec::with_capacity(unnamed.len());
        let rk_none = self.rank_key(a, s).is_none();
        for (pat, labs, _) in &unnamed {
            valued.push(if rk_none { self.new_group_value(a, &ps, pat, labs) } else { None });
        }
        Ok(ReachMemo { ps: ps.into(), groups, unnamed: unnamed.into_iter().zip(valued).map(|((p, l, us), v)| (p, l, us.into(), v)).collect() })
    }

    /// WHAT THE AGGREGATE DID NOT DECIDE under `s`, at every firing, from
    /// its correlation's `ReachMemo`: each group it changes is undecided for
    /// its unknowns, its group variables bound; each pattern no sealed group
    /// names is undecided with what it binds, so what the rule concludes
    /// from a group the unknown could make is unknown too.
    fn agg_reach_undecided(&mut self, rid: Sym, a: &Agg, s: &Subst, i: usize, m: &ReachMemo) {
        let Some(plan) = self.agg_plans.get(&(rid, a.at)).cloned() else { return };
        for (key, us, cond) in &m.groups {
            if let Some(s2) = self.bind_group(a, &plan, s, key) {
                let s2 = self.bind_result(a, s2, *cond);
                self.lat.carry.undecided.push((rid, i, s2, us.clone()));
            }
        }
        for (pat, labs, us, value) in &m.unnamed {
            let mut s2 = Some(s.clone());
            for (n, gi) in plan.group.iter().enumerate() {
                if let (Some(t), Some(x)) = (pat[n].or(labs[n]), s2.as_ref()) {
                    s2 = unify(&self.h, Term::var(a.shared[*gi]), t, x);
                }
            }
            if let Some(s2) = s2 {
                let s2 = self.bind_result(a, s2, *value);
                self.lat.carry.undecided.push((rid, i, s2, us.clone()));
            }
        }
    }

    /// A FAULT LEAVES A HEAD VARIABLE UNKNOWN, AND NAMES IT: each head variable
    /// the failed solution left unbound is bound to a labeled unknown
    /// (docs/aggregates.md, "Labeled unknowns"), the label the head with `_`
    /// where it is not known, the position and the firing (the rule and what
    /// its variables were), so one firing is one label and two are two. The
    /// tuple is Sure when the fault is an overflow and the last thing the body asks.
    fn label_fault(&mut self, r: &ERule, s: &Subst, at: &BodyElem) -> Subst {
        let head = &r.clause.head;
        let ra: Vec<Term> = head.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect();
        if !ra.iter().any(|t| matches!(t.kind(), TermK::Var(_))) || brk!("label_off" => true; false) {
            return s.clone();
        }
        let args: Vec<Term> = ra.iter().map(|t| if matches!(t.kind(), TermK::Var(_)) { self.unk.unknown_value } else { *t }).collect();
        let hd = self.h.mkf(head.rel, &args);
        let sure = brk!("label_sure_always" => true; self.last_fault == Some(self.v.arith_overflow_reason) && self.fault_sure(r, s, at));
        // a tuple that exists is one unknown value for each firing; one that may not is judged as a possible, as
        // every unknown tuple is, and the firings that left the same head are one
        let mut firing: Vec<Term> = vec![Term::atom(r.id)];
        if sure {
            let mut bs: Vec<(String, Term)> = s.iter().map(|(v, t)| (self.h.name(*v).to_string(), *t)).collect();
            bs.sort_by(|a, b| cmp_js(&a.0, &b.0));
            let bf = self.h.intern("$b");
            for (n, t) in bs {
                let t = resolve(&mut self.h, t, s);
                let n = self.h.atom(&n);
                firing.push(self.h.mkf(bf, &[n, t]));
            }
        }
        let firing = self.h.list(&firing);
        let mut out = s.clone();
        for (pos, t) in ra.iter().enumerate() {
            if let TermK::Var(v) = t.kind() {
                let label = self.h.mkf(self.v.s_lbl, &[hd, Term::int(pos as i64), firing]);
                let u = self.mk_unk(label, &[], sure);
                out.push((v, u));
            }
        }
        out
    }

    /// Whether the fault is the last thing the body asks: its last element is
    /// the `is` that failed (`at`, the element that faulted), and every other element's variables are bound, so
    /// nothing after the fault can fail and the rule concludes in every completion.
    /// Only an overflow is a value there is, out of range (`label_fault`); a
    /// type error or a zero divisor has none, and the tuple may not exist.
    fn fault_sure(&mut self, r: &ERule, s: &Subst, at: &BodyElem) -> bool {
        let Some((last, rest)) = r.plan.split_last() else { return false };
        // `at` may belong to a planned order of the same body: the same builtin, not the same address
        let BodyElem::Bi { op, l, r: rt } = last else { return false };
        let same = matches!(at, BodyElem::Bi { op: o2, l: l2, r: r2 } if o2 == op && l2 == l && r2 == rt);
        if !same && brk!("label_fault_anywhere" => false; true) {
            return false;
        }
        let (lv, rv) = (resolve(&mut self.h, *l, s), resolve(&mut self.h, *rt, s));
        if *op != self.v.op_is || !matches!(lv.kind(), TermK::Var(_)) || !self.h.is_ground(rv) {
            return false;
        }
        rest.iter().all(|e| {
            let mut vs = Vec::new();
            e.vars(&self.h, &mut vs);
            vs.into_iter().all(|v| !matches!(walk(&self.h, Term::var(v), s).kind(), TermK::Var(_)))
        })
    }

    /// A builtin failed for an error in a rule no lattice decides: the rule's
    /// conclusion under the failed solution is unknown (`lat.carry.plain`).
    #[inline(never)]
    fn plain_fault(&mut self, rule_id: Option<Sym>, s: &Subst, at: &BodyElem) {
        let Some(r) = rule_id.and_then(|rid| self.rule_of(rid)) else { return };
        if r.lat_close.is_some() {
            return;
        }
        if r.clause.head.temporal == Temporal::Next {
            return self.stage_unknown(&r, s, true);
        }
        let s = &self.label_fault(&r, s, at);
        if let Some(u) = self.conclusion_unknown(&r, s) {
            self.narrow_feeder_fault(r.clause.head.rel);
            let marker = self.rule_marker(r.id);
            self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Hole(marker)));
            self.lat.pass.plain_pending.push((u, true));
        }
    }

    /// A PLAIN RULE THAT FAULTS IN A DESCENT, `head` its conclusion's relation: every widened cell that reads
    /// `head` (through anything) is left as it was, for what the rule would have contributed is unknown
    /// (`narrow_gathered` sees the faults of the rules a lattice closes, and this is the other kind). A rule that
    /// only reads what the cell concludes, from outside its recursion, is no reason.
    fn narrow_feeder_fault(&mut self, head: Sym) {
        let Some(nr) = self.lat.narrowing.as_ref() else { return };
        let cells: Vec<Sym> = nr.frozen.keys().map(|k| k.0).collect();
        let deps = self.rel_deps();
        let hit: Vec<Sym> = cells.into_iter().filter(|&p| reaches_in(&deps, p, head)).collect();
        debug_assert!(hit.is_empty(), "a plain rule's fault reached a widened cell in a descent, which the first pass left a hole");
        if let Some(nr) = self.lat.narrowing.as_mut() {
            nr.faulted.extend(hit);
        }
    }

    /// A FAULT BELOW A CALL ANSWERED ON DEMAND, in a firing: the call's head
    /// under the solution it was met in is unknown, and so, one call up at a
    /// time, is each call that read it (the premise that called it faulted).
    #[inline(never)]
    fn demand_fault(&mut self, depth: usize, s: &Subst) {
        if depth == 0 || !self.firing || brk!("demand_fault_unspread" => true; false) {
            return;
        }
        let Some(head) = self.demand.heads.last().cloned() else { return };
        let u = self.lit_unknown(&head, s);
        self.fault_edge(&u);
        self.lat.pass.plain_pending.push((u, true));
    }

    /// A fault (`faults`) or an unknown (`unknowns`) met below a premise
    /// answered on demand leaves the call above it unknown under `s`.
    /// `l` called under `s`: each head of `l`'s call left unknown (past
    /// `unknowns` on the trail) leaves the call above unknown under the
    /// solution it binds, its known arguments only.
    #[inline(never)]
    fn demand_below(&mut self, depth: usize, l: &Lit, s: &Subst, faults: u64, unknowns: usize) {
        if self.fault_count > faults {
            self.demand_fault(depth, s);
            return;
        }
        if self.demand.trail.len() == unknowns {
            return;
        }
        let mut bound = false;
        for u in self.demand_called(l.rel, unknowns) {
            let Some(s2) = self.unknown_binds(l, &u, s) else { continue };
            let s3 = self.known_part(l, s, &s2);
            self.demand_unknown_at(depth, &s3, vec![u]);
            bound = true;
        }
        if !bound {
            let from = self.demand.trail[unknowns..].to_vec();
            self.demand_unknown_at(depth, s, from);
        }
    }

    /// The heads of calls to `rel` left unknown past `unknowns` on the trail,
    /// each once; every one past it when none is of `rel`.
    fn demand_called(&self, rel: Sym, unknowns: usize) -> Vec<Unknown> {
        let past = brk!("demand_trail_last" => &self.demand.trail[self.demand.trail.len() - 1..]; &self.demand.trail[unknowns..]);
        let mut out: Vec<Unknown> = Vec::new();
        for u in past.iter().filter(|u| u.rel() == rel) {
            if !out.contains(u) {
                out.push(u.clone());
            }
        }
        if out.is_empty() {
            for u in past {
                if !out.contains(u) {
                    out.push(u.clone());
                }
            }
        }
        out
    }

    /// `s` and what `s2` binds of `l`'s variables to a known ground value.
    fn known_part(&mut self, l: &Lit, s: &Subst, s2: &Subst) -> Subst {
        let mut vs: Vec<Sym> = Vec::new();
        for a in &l.args {
            self.h.vars_of(*a, &mut vs);
        }
        let mut out = s.clone();
        for v in vs {
            let t0 = resolve(&mut self.h, Term::var(v), &out);
            if self.h.is_ground(t0) {
                continue;
            }
            let t = resolve(&mut self.h, Term::var(v), s2);
            if self.h.is_ground(t) && !self.unk.holds_unknown(&self.h, &self.v, t) {
                out.push((v, t));
            }
        }
        out
    }

    /// A CALL MET AGAIN INSIDE ITS OWN UNFOLDING, `l` under `s`, is not
    /// unfolded: its answers past those found are unknown (a hole on the rule
    /// it was met in, `demand_cycle`), and the call above rests on them.
    fn demand_cycle(&mut self, l: &Lit, s: &Subst) {
        if !(self.firing || self.demand.asking) {
            return;
        }
        let Some(&rid) = self.demand.rule_ids.last() else { return };
        let u = self.lit_unknown(l, s);
        if self.firing {
            self.arith_hole(rid, self.v.demand_cycle);
            let marker = self.rule_marker(rid);
            self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Hole(marker)));
            self.lat.pass.plain_pending.push((u.clone(), true));
        } else if !self.demand.asked.contains(&u) {
            self.demand.asked.push(u.clone());
        }
        self.demand.trail.push(u);
    }

    /// `u`, a hole left unknown, read below a call: in a firing the call's
    /// head is unknown; answering a question, `u` is noted.
    fn demand_unknown_read(&mut self, depth: usize, s: &Subst, u: Unknown) {
        if !self.firing && !self.demand.asked.contains(&u) {
            self.demand.asked.push(u.clone());
        }
        self.demand_unknown_at(depth, s, vec![u]);
    }

    /// AN UNKNOWN BELOW A CALL ANSWERED ON DEMAND, in a firing: the call's head
    /// under `s` is unknown, reached from `from`, and so is each call up.
    fn demand_unknown_at(&mut self, depth: usize, s: &Subst, from: Vec<Unknown>) {
        if depth == 0 || !(self.firing || self.demand.asking) {
            return;
        }
        let Some(head) = self.demand.heads.last().cloned() else { return };
        let u = self.lit_unknown(&head, s);
        if self.firing {
            for f in from {
                self.shrug.unk_edges.push((Node::Unk(u.clone()), Node::Unk(f)));
            }
            self.lat.pass.plain_pending.push((u.clone(), true));
        }
        self.demand.trail.push(u);
    }

    /// The cells the body aggregate at element `i` holed under `s`, each with
    /// no value: the rest of the body is solved around them at the flush.
    fn plain_agg_holes(&mut self, rid: Sym, a: &Agg, s: &Subst, i: usize) -> Result<(), Halt> {
        let (plan, corr) = self.agg_corr(rid, a, s)?;
        let mk = (rid, a.at, corr.into_boxed_slice());
        if self.cells.agg_opened.contains(&mk) {
            let key = self.h.list(&mk.2);
            let marker = self.h.mkf(self.v.s_cell, &[Term::atom(rid), Term::int(a.at as i64), Term::int(self.store.tick as i64), key]);
            self.lat.pass.plain_undecided.push((rid, i, s.clone(), marker));
            return Ok(());
        }
        let cells: Vec<CellId> = self.memo.agg_memo.get(&mk).map(|cs| cs.to_vec()).unwrap_or_default();
        let withdrawn = self.h.intern("support_withdrawn");
        for c in cells {
            let r = self.store.cell(c);
            // a group an unknown could change is carried from the unknown (`agg_reach_undecided`)
            if !matches!(r.value, CellValue::Hole(h) if h != withdrawn) {
                continue;
            }
            let key = r.key.clone();
            if let Some(s2) = self.bind_group(a, &plan, s, &key) {
                let marker = self.store.cell_key_term(&mut self.h, c);
                self.lat.pass.plain_undecided.push((rid, i, s2, marker));
            }
        }
        Ok(())
    }

    /// CARRY WHAT PLAIN HOLES LEFT UNKNOWN before the rules of level `lv`
    /// fire: every conclusion of a relation closed below `lv` (one still
    /// growing might yet hold). A conclusion that holds another way is known.
    fn plain_flush(&mut self, lv: i64) -> Result<(), Halt> {
        if self.lat.pass.plain_pending.is_empty() && self.lat.pass.plain_undecided.is_empty() {
            return Ok(());
        }
        self.carrying(|e| e.plain_flush_at(lv))
    }

    fn plain_flush_at(&mut self, lv: i64) -> Result<(), Halt> {
        let closed = |e: &Eval, rel: Sym| lv == i64::MAX || e.rel_level(rel) < lv;
        let mut seeds: Vec<(Unknown, bool)> = Vec::new();
        let mut keep: Vec<(Sym, usize, Subst, Term)> = Vec::new();
        for (rid, i, s, marker) in std::mem::take(&mut self.lat.pass.plain_undecided) {
            let Some(r) = self.rule_of(rid) else { continue };
            if !closed(self, r.clause.head.rel) {
                keep.push((rid, i, s, marker));
                continue;
            }
            self.shrug.carry_src = Some(Node::Hole(marker));
            for s2 in self.poison_solve(&r, i, s)? {
                if let Some(v) = self.reached_conclusion(&r, &s2, true) {
                    self.shrug.unk_edges.push((Node::Unk(v.clone()), Node::Hole(marker)));
                    seeds.push((v, true));
                }
            }
            self.shrug.carry_src = None;
        }
        self.lat.pass.plain_undecided = keep;
        let (now, later): (Vec<(Unknown, bool)>, Vec<(Unknown, bool)>) =
            std::mem::take(&mut self.lat.pass.plain_pending).into_iter().partition(|(u, _)| closed(self, u.rel()));
        self.lat.pass.plain_pending = later;
        seeds.extend(now);
        let mut fresh: Vec<Unknown> = Vec::new();
        for (u, plain) in seeds {
            if self.lat.carry.unknown.contains_key(&u) {
                continue;
            }
            match &u {
                Unknown::Tuple(..) if brk!("plain_alive_unknown" => false; self.unknown_holds(&u)) => continue,
                Unknown::Cell(_) | Unknown::Rel(_) if self.lat.is_cell(u.rel()) => {
                    self.note_unknown(u.clone(), None);
                    let withdrawn = self.h.intern("support_withdrawn");
                    self.lat.pass.pending.push(LatFault { close: u.rel(), what: Some(u), rule: None, reason: withdrawn, facts: Vec::new() });
                }
                _ => {
                    if plain {
                        self.lat.carry.plain.insert(u.clone());
                    }
                    fresh.push(u);
                }
            }
        }
        if fresh.is_empty() {
            return Ok(());
        }
        self.poison_with(fresh, &[], &[], false)?;
        self.drain_poison()
    }

    /// `v`, reached from `from` by `rule`, noted as unknown; true if it is to
    /// be carried further now. What only plain unknowns reach is plain: a
    /// tuple so reached is absent with no hole on its rule. A plain one then
    /// reached from what is not plain is marked as that is, and carried again.
    fn carry(&mut self, v: &Unknown, from: &Unknown, rule: Sym, reason: Sym, closing: &[Sym]) -> bool {
        brk!("shrug_edges_off" => (); self.shrug.unk_edges.push((Node::Unk(v.clone()), Node::Unk(from.clone()))));
        let plain = brk!("plain_positive_holed" => false; self.lat.carry.plain.contains(from));
        if !self.note_unknown(v.clone(), Some((from.clone(), rule))) {
            if !plain && self.lat.carry.plain.remove(v) {
                self.lat.carry.unknown.insert(v.clone(), Some((from.clone(), rule)));
                return self.mark_unknown(v, rule, reason, closing);
            }
            return false;
        }
        if plain && matches!(v, Unknown::Tuple(..) | Unknown::Rel(_)) && !self.lat.is_cell(v.rel()) {
            if self.unknown_holds(v) {
                return false;
            }
            self.lat.carry.plain.insert(v.clone());
            return self.lat.carry.spread.insert(v.clone());
        }
        self.mark_unknown(v, rule, reason, closing) && self.lat.carry.spread.insert(v.clone())
    }

    /// A literal read over an unknown: its key bound to the unknown's, every
    /// variable of its value standing for the unknown value.
    fn unknown_binds(&mut self, l: &Lit, u: &Unknown, s: &Subst) -> Option<Subst> {
        match u {
            Unknown::Cell((rel, p, key)) => {
                let n = key.len();
                if self.lat.algebra(*rel).keylen(l.args.len()) != Some(n) {
                    return None;
                }
                let mut s = unify(&self.h, l.persp, Term::atom(*p), s)?;
                for (a, k) in l.args[..n].iter().zip(key.iter()) {
                    s = unify(&self.h, *a, *k, &s)?;
                }
                self.unk.bind_unknown(&mut self.h, &l.args[n..], s)
            }
            Unknown::Tuple(_, p, args) => {
                if l.args.len() != args.len() {
                    return None;
                }
                let mut s = unify(&self.h, l.persp, Term::atom(*p), s)?;
                for (a, t) in l.args.iter().zip(args.iter()) {
                    s = self.unify_unknown(*a, *t, s)?;
                }
                Some(s)
            }
            Unknown::Rel(r) if self.lat.algebra(*r).is_cell_lit(l.args.len()) => {
                let k = self.lat.algebra(*r).keylen(l.args.len()).unwrap();
                self.unk.bind_unknown(&mut self.h, &l.args[k..], s.clone())
            }
            Unknown::Rel(_) => Some(s.clone()),
        }
    }

    /// A literal's argument `a` against an unknown's `t`: where `t` holds the
    /// unknown value, whatever `a` has there stands for it; a structure
    /// around it must be `a`'s too (`unknown(win(_))` is not `unknown(lose(c))`).
    fn unify_unknown(&mut self, a: Term, t: Term, s: Subst) -> Option<Subst> {
        if t == self.unk.unknown_value || brk!("shrug_structure_wild" => self.unk.holds_unknown(&self.h, &self.v, t); false) {
            return self.unk.bind_unknown(&mut self.h, &[a], s);
        }
        if self.is_labeled(t) {
            let ra = resolve(&mut self.h, a, &s);
            if let Some((_, ex, _)) = self.unk_parts(t) {
                if brk!("label_ex_ignored" => false; ex.contains(&ra) && self.h.is_ground(ra) && !self.unk.holds_unknown(&self.h, &self.v, ra)) {
                    return None;
                }
            }
            // a value that depends on a label is one of the values it has, and no other
            if self.h.is_ground(ra) && !self.unk.holds_unknown(&self.h, &self.v, ra) && brk!("label_by_values_ignored" => false; self.by_values(t).is_some_and(|vs| !vs.contains(&ra))) {
                return None;
            }
            return match ra.kind() {
                TermK::Var(_) => unify(&self.h, ra, t, &s),
                _ => {
                    // a value, or another unknown, against this one: it is that value, or it is that unknown, in the
                    // completions the tuple that reads it exists in, and in no other (unless it is this very one)
                    let same = ra == t || self.same_label(ra, t);
                    let s = if same || !brk!("label_match_unconditional" => false; true) { s } else { self.unsure(s) };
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
                let (xs, ys) = (self.h.fargs(i).to_vec(), self.h.fargs(j).to_vec());
                let mut s = s;
                for (x, y) in xs.into_iter().zip(ys) {
                    s = self.unify_unknown(x, y, s)?;
                }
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

    fn mk_unk(&mut self, label: Term, ex: &[Term], sure: bool) -> Term {
        let mut ex: Vec<Term> = ex.to_vec();
        ex.sort_by(|a, b| cmp_js(&tuple_text(&self.h, &[*a]), &tuple_text(&self.h, &[*b])));
        ex.dedup();
        let l = self.h.list(&ex);
        self.h.mkf(self.v.s_unk, &[label, l, Term::int(sure as i64)])
    }

    /// The label as it is written: the missing fact, then the position.
    fn label_text(&self, l: Term) -> String {
        match l.kind() {
            TermK::Func(i) if self.h.fname(i) == self.v.s_lbl => {
                let a = self.h.fargs(i);
                format!("{}.{}", self.shown(a[0]), a[1].as_int().unwrap_or(0))
            }
            _ => self.shown(l),
        }
    }

    /// Whether `a` is the unknown `t` is, in every completion: the same label, and
    /// every value `t` is known not to be `a` is known not to be too.
    fn same_label(&self, a: Term, t: Term) -> bool {
        match (self.unk_parts(a), self.unk_parts(t)) {
            (Some((x, xe, _)), Some((y, ye, _))) => x == y && (ye.iter().all(|e| xe.contains(e)) || brk!("label_join_ex_ignored" => true; false)),
            _ => false,
        }
    }

    /// Whether the tuple `u`, at each position `wild` holds an unknown, holds the
    /// same unknown: the join on it is no condition.
    fn same_unknowns(&self, u: &Unknown, wild: &[(usize, Term)]) -> bool {
        let Unknown::Tuple(_, _, args) = u else { return false };
        wild.iter().all(|(i, t)| args.get(*i).is_some_and(|x| *x == *t || self.same_label(*t, *x)))
    }

    /// The lattice cell a literal names under `s`, when its key is bound.
    fn lit_cell(&mut self, l: &Lit, s: &Subst) -> Option<LatKey> {
        let k = self.lat.algebra(l.rel).keylen(l.args.len())?;
        let p = walk(&self.h, l.persp, s).as_atom()?;
        let key: Vec<Term> = l.args[..k].iter().map(|a| resolve(&mut self.h, *a, s)).collect();
        key.iter().all(|k| self.h.is_ground(*k)).then(|| (l.rel, p, key.into()))
    }

    /// The body of `r` but its premise `skip`, over the facts that stand and
    /// the unknowns: a lattice premise matches a cell that is not unknown by
    /// its fact and an unknown one by its key; another premise matches a
    /// fact, or a tuple that is unknown. A builtin or negation that reads an
    /// unknown, or a variable nothing bound, is undecided and passes, what
    /// it binds unknown; so does a builtin that fails for an error (the
    /// derivation would fault). A body aggregate is not solved: what it binds
    /// is unknown.
    fn poison_solve(&mut self, r: &ERule, skip: usize, s0: Subst) -> Result<Vec<Subst>, Halt> {
        let mark = self.cost.steps_mark(self.spent_steps());
        let out = self.poison_solve_plan(&r.plan, &r.lattice_outer, skip, s0);
        self.cost.steps_note(r.id, mark, self.spent_steps());
        out
    }

    /// `poison_solve` over a body, `outer` the lattices it reads from outside
    /// their recursion.
    fn poison_solve_plan(&mut self, plan: &[BodyElem], outer: &[Sym], skip: usize, s0: Subst) -> Result<Vec<Subst>, Halt> {
        let mut acc = vec![s0];
        for (j, b) in plan.iter().enumerate() {
            if j == skip {
                continue;
            }
            let mut next: Vec<Subst> = Vec::new();
            for s in &acc {
                self.carry_charge(next.len())?;
                match b {
                    BodyElem::Pos(l) => {
                        let lattice = self.lat.algebra(l.rel).is_cell_lit(l.args.len()) && !outer.contains(&l.rel);
                        let whole = self.lat.carry.unknown.contains_key(&Unknown::Rel(l.rel));
                        // an argument that holds the unknown matches anything, and what it matches is that value only
                        // in some completions: a join on an unknown is not sure
                        let mut lw = l.clone();
                        let mut wild: Vec<(usize, Term)> = Vec::new();
                        for (i, a) in lw.args.iter_mut().enumerate() {
                            let t = resolve(&mut self.h, *a, s);
                            if self.unk.holds_unknown(&self.h, &self.v, t) {
                                *a = Term::var(self.h.intern(&format!("?unknown{j}_{i}")));
                                wild.push((i, t));
                            }
                        }
                        let joined = !wild.is_empty() && brk!("label_join_certain" => false; true);
                        let l = &lw;
                        for (s2, _) in self.match_premise(l, s, 0, None)? {
                            if lattice {
                                if whole {
                                    continue;
                                }
                                if let Some(ck) = self.lit_cell(l, &s2) {
                                    if self.lat.carry.unknown.contains_key(&Unknown::Cell(ck)) {
                                        continue;
                                    }
                                }
                            }
                            next.push(if joined { self.unsure(s2) } else { s2 });
                        }
                        let bound = if lattice {
                            let n = self.lat.algebra(l.rel).keylen(l.args.len()).unwrap();
                            (0..n).find_map(|i| {
                                let t = resolve(&mut self.h, l.args[i], s);
                                self.h.is_ground(t).then_some((i, t))
                            })
                        } else {
                            None
                        };
                        let cands: Vec<Unknown> = match (lattice, self.lit_cell_opt(l, s), bound) {
                            (true, Some(ck), _) => [Unknown::Cell(ck), Unknown::Rel(l.rel)]
                                .into_iter()
                                .filter(|u| self.lat.carry.unknown.contains_key(u))
                                .collect(),
                            (true, None, Some((i, k))) => {
                                let mut c = self.lat.carry.lat_unknown_at.get(&(l.rel, i, k)).cloned().unwrap_or_default();
                                c.extend(Some(Unknown::Rel(l.rel)).filter(|u| self.lat.carry.unknown.contains_key(u)));
                                c
                            }
                            _ => self.unknown_cands(l, s),
                        };
                        for u in cands {
                            // a tuple or a cell that holds for certain matched above
                            if !lattice && !self.lat.carry.spread.contains(&u) {
                                continue;
                            }
                            if lattice && matches!(u, Unknown::Tuple(..)) {
                                continue;
                            }
                            if let Some(s2) = self.unknown_binds(l, &u, s) {
                                let same = !joined || self.same_unknowns(&u, &wild);
                                next.push(if same && self.sure_unknown(&u) { s2 } else { self.unsure(s2) });
                            }
                        }
                        let undef = self.wfs.undef_atoms.as_ref().and_then(|m| m.get(&l.rel)).cloned().unwrap_or_default();
                        for u in undef {
                            if let Some(s2) = self.unknown_binds(l, &u, s) {
                                next.push(self.unsure(s2));
                            }
                        }
                    }
                    BodyElem::Neg(l) => {
                        let args: Vec<Term> = l.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect();
                        let undecided = args.iter().any(|a| self.unk.holds_unknown(&self.h, &self.v, *a) || !self.h.is_ground(*a)) || self.reads_undefined(l, s);
                        if undecided {
                            next.push(self.unsure(s.clone()));
                        } else if self.neg_holds(l, s, 0)? {
                            next.push(s.clone());
                        }
                    }
                    BodyElem::Bi { op, l, r: rt } => {
                        let (lv, rv) = (resolve(&mut self.h, *l, s), resolve(&mut self.h, *rt, s));
                        let unknown = self.unk.holds_unknown(&self.h, &self.v, lv) || self.unk.holds_unknown(&self.h, &self.v, rv);
                        let open = if *op == self.v.op_is || *op == self.v.op_in {
                            !self.h.is_ground(rv)
                        } else if *op == self.v.op_eq {
                            false
                        } else {
                            !self.h.is_ground(lv) || !self.h.is_ground(rv)
                        };
                        brk!("lattice_unknown_decides" => if unknown { continue }; ());
                        if unknown || open {
                            if let Some(s2) = self.unk.bind_unknown(&mut self.h, &[*l, *rt], s.clone()) {
                                next.push(self.unsure(s2));
                            }
                            continue;
                        }
                        let faults = self.fault_count;
                        let s2s = self.eval_builtins(*op, *l, *rt, s, None)?;
                        if s2s.is_empty() && self.fault_count > faults {
                            if let Some(s2) = self.unk.bind_unknown(&mut self.h, &[*l, *rt], s.clone()) {
                                next.push(self.unsure(s2));
                            }
                        }
                        next.extend(s2s);
                    }
                    BodyElem::Agg(a) => {
                        if let Some(s2) = self.unk.bind_unknown(&mut self.h, &[a.result], s.clone()) {
                            next.push(self.unsure(s2));
                        }
                    }
                }
            }
            self.wfs.carry_steps += next.len() as i64;
            self.carry_check(next.len())?;
            acc = next;
            if acc.is_empty() {
                break;
            }
        }
        Ok(acc)
    }

    fn lit_cell_opt(&mut self, l: &Lit, s: &Subst) -> Option<LatKey> {
        if self.lat.algebra(l.rel).is_cell_lit(l.args.len()) {
            self.lit_cell(l, s)
        } else {
            None
        }
    }

    /// An unknown, as whynot and why name it: a labeled value as it is written
    /// (`unknown_text` is the key the unknowns are ordered by).
    fn unknown_shown(&self, u: &Unknown) -> String {
        let Unknown::Tuple(rel, p, args) = u else { return self.unknown_text(u) };
        let unk = self.h.name(self.unk.unknown_value.as_atom().unwrap());
        let args: Vec<String> = args
            .iter()
            .map(|a| {
                if self.holds_labeled(*a) {
                    return self.shown(*a);
                }
                let t = self.h.canon(*a);
                t.replace(unk, "_")
            })
            .collect();
        format!("{}[{}]({})", self.h.name(*rel), self.h.name(*p), args.join(","))
    }

    fn holds_labeled(&self, t: Term) -> bool {
        self.is_labeled(t) || matches!(t.kind(), TermK::Func(i) if self.h.fargs(i).iter().any(|a| self.holds_labeled(*a)))
    }

    /// An unknown, as whynot names it.
    fn unknown_text(&self, u: &Unknown) -> String {
        let mut k = String::new();
        match u {
            Unknown::Cell((rel, p, key)) => write_fact_key(&self.h, *rel, *p, key, &mut k),
            Unknown::Tuple(rel, p, args) => {
                write_fact_key(&self.h, *rel, *p, args, &mut k);
                k = k.replace(self.h.name(self.unk.unknown_value.as_atom().unwrap()), "_");
            }
            Unknown::Rel(rel) => k = format!("every {} of {}", if self.lat.is_cell(*rel) { "cell" } else { "tuple" }, self.h.name(*rel)),
        }
        k
    }

    /// THE FIRINGS THAT READ A VALUE SINCE IMPROVED ON, decided when their
    /// lattice closes. Where the final values alone found the fact, they are
    /// removed, and its members read final values only. Where they did not —
    /// a value reached only through the cell's own earlier values, as a
    /// saturating or threshold recursion reaches it — they stay, with the
    /// superseded values they read and the firings those were reached by:
    /// the fact is well-founded through its history. The rest of the
    /// history of the closing relations is dropped.
    fn settle_stale(&mut self, due: &[Sym]) {
        let mut cand: Vec<FactId> = self.lat.pass.stale.drain().filter(|f| self.store.alive(*f)).collect();
        cand.sort_unstable();
        let sup = std::mem::take(&mut self.lat.pass.superseded);
        let mut memo: Heights = Heights::default();
        let _ = self.store.heights_where(&cand, &mut memo, &|ps: &[PremRef]| {
            ps.iter().any(|p| matches!(p.kind(), Prem::Fact(g) if sup.contains(&g)))
        });
        let mut keep: Vec<FactId> = Vec::new();
        for f in cand {
            if brk!("lattice_stale_firings" => false && memo.contains_key(&f),
                    "lattice_history_dropped" => true;
                    memo.contains_key(&f)) {
                let rules = self.store.drop_firings_of_citing(f, &sup);
                self.forget_rules(f, &rules);
            } else {
                keep.push(f);
            }
        }
        let mut reach: HashSet<FactId> = HashSet::new();
        let mut stack: Vec<FactId> = keep.iter().flat_map(|f| self.store.fact_premises(*f)).collect();
        while let Some(g) = stack.pop() {
            if sup.contains(&g) && reach.insert(g) {
                stack.extend(self.store.fact_premises(g));
            }
        }
        // A FACT THAT READ A VALUE SINCE IMPROVED ON AND HAS NO OTHER FIRING keeps that value's history for every
        // lattice closing after this one too: drained here, it read nothing when its own lattice closed, and the
        // history its why walks was dropped (f_a_dominated_value_lost_its_history_when_another_lattice_closed_first)
        if brk!("stale_kept_drained" => false; true) {
            self.lat.pass.stale.extend(keep.iter().copied());
        }
        for f in sup {
            if reach.contains(&f) || !due.contains(&self.store.rec(f).rel) {
                self.lat.pass.superseded.insert(f);
            } else {
                self.store.drop_firings(f);
            }
        }
        let live = &self.lat.pass.superseded;
        self.lat.pass.history.retain(|_, v| {
            v.retain(|f| live.contains(f));
            !v.is_empty()
        });
    }

    /// A firing's height: 1 + its highest premise (a cell's height, a
    /// negation and a builtin 0). Every fact premise is in `height_memo`.
    fn firing_height(&self, prems: &[PremRef]) -> u32 {
        let mut h = 0u32;
        for p in prems {
            match p.kind() {
                Prem::Fact(f) => h = h.max(self.memo.height_memo.get(&f).copied().unwrap_or(0)),
                Prem::Cell(c) => h = h.max(self.store.cell(c).height),
                Prem::Neg(_) | Prem::Bi(_) | Prem::VRow(_) => {}
            }
        }
        h + 1
    }

    /// A lattice fact's members, canonical: every firing, ordered by height,
    /// then rule id, then premise signature. `(height, rule, tick, prems)`.
    fn best_members(&mut self, f: FactId) -> Result<Vec<(u32, Sym, u32, Vec<PremRef>)>, Halt> {
        if let Err(g) = self.store.heights(&[f], &mut self.memo.height_memo) {
            return Err(Halt::Bug(format!("{} has no well-founded height", self.store.key(&self.h, g))));
        }
        let mut ms: Vec<(u32, String, String, Sym, u32, Vec<PremRef>)> = self
            .store
            .supports_of(&self.h, f)
            .into_iter()
            .map(|(sig, rule, tick, prems)| (self.firing_height(&prems), self.h.name(rule).to_string(), sig, rule, tick, prems))
            .collect();
        ms.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| cmp_js(&a.1, &b.1)).then_with(|| cmp_js(&a.2, &b.2)));
        Ok(ms
            .into_iter()
            .map(|(h, _, _, r, t, mut p)| {
                self.unlazy(r, &mut p);
                (h, r, t, p)
            })
            .collect())
    }

    /// The dominators of the derivation graph of `p`'s recursion: the facts
    /// of every relation in it (those `p` depends on that depend on `p`)
    /// that the facts of `p` rest on, superseded values included. None when
    /// a firing reads two of them (`Store::dominators`); `founded_without`
    /// then searches fact by fact.
    fn recursion_dominators(&self, p: Sym, facts: &[FactId]) -> Option<Dominators> {
        let mut deps: HashMap<Sym, HashSet<Sym>> = HashMap::new();
        for r in &self.rules {
            if r.clause.head.temporal == Temporal::Next {
                continue;
            }
            deps.entry(r.clause.head.rel).or_default().extend(r.pos_rels.iter().copied());
        }
        let closure = |from: Sym| -> HashSet<Sym> {
            let mut seen: HashSet<Sym> = HashSet::new();
            let mut stack = vec![from];
            while let Some(x) = stack.pop() {
                if seen.insert(x) {
                    if let Some(ds) = deps.get(&x) {
                        stack.extend(ds.iter().copied());
                    }
                }
            }
            seen
        };
        let below = closure(p);
        let scc: HashSet<Sym> = below.iter().copied().filter(|r| *r == p || closure(*r).contains(&p)).collect();
        let mut nodes: Vec<FactId> = Vec::new();
        let mut seen: HashSet<FactId> = HashSet::new();
        let mut stack: Vec<FactId> = facts.to_vec();
        while let Some(g) = stack.pop() {
            if !self.memo.height_memo.contains_key(&g) || !scc.contains(&self.store.rec(g).rel) || !seen.insert(g) {
                continue;
            }
            nodes.push(g);
            stack.extend(self.store.fact_premises(g));
        }
        nodes.sort_unstable();
        self.store.dominators(&nodes, &self.memo.height_memo)
    }

    fn close_lattice(&mut self, p: Sym, front: &mut Front) -> Result<(), Halt> {
        let facts = self.store.rel_all(&self.h, p);
        if let Err(g) = self.store.heights(&facts, &mut self.memo.height_memo) {
            return Err(Halt::Bug(format!("{} has no well-founded height", self.store.key(&self.h, g))));
        }
        let mut keyed: Vec<(String, FactId)> = facts.iter().map(|f| (self.store.key(&self.h, *f), *f)).collect();
        keyed.sort_by(|a, b| cmp_js(&a.0, &b.0));
        let doms = self.recursion_dominators(p, &facts);
        for (_, f) in keyed {
            let hf = self.memo.height_memo[&f];
            let members = self.best_members(f)?;
            // WELL-FOUNDED: a firing that cites the fact itself, or a premise
            // every derivation of which uses the fact, is self-support and no
            // member. Only a premise higher than the fact can be one.
            if brk!("lattice_self_support" => members.len() > 1 && false; members.len() > 1) {
                let hm = |q: &FactId| self.memo.height_memo.get(q).copied().unwrap_or(u32::MAX);
                let mut high: Vec<FactId> = members
                    .iter()
                    .flat_map(|m| m.3.iter())
                    .filter_map(|q| match q.kind() {
                        Prem::Fact(q) if q != f && hm(&q) > hf => Some(q),
                        _ => None,
                    })
                    .collect();
                high.sort_unstable();
                high.dedup();
                let founded: HashSet<FactId> = match &doms {
                    Some(d) => brk!("lattice_existence_ignored" => high.iter().copied().filter(|q| !d.covers(*q) && self.memo.height_memo.contains_key(q)).collect();
                        high.iter().copied().filter(|q| if d.covers(*q) { d.founded_without(f, *q) } else { self.memo.height_memo.contains_key(q) }).collect()),
                    None => self.store.founded_without(f, &high, &self.memo.height_memo),
                };
                let selfish: Vec<bool> = members
                    .iter()
                    .map(|m| {
                        m.3.iter().any(|q| match q.kind() {
                            Prem::Fact(q) => brk!("lattice_self_cite" => hm(&q) > hf && !founded.contains(&q); q == f || (hm(&q) > hf && !founded.contains(&q))),
                            _ => false,
                        })
                    })
                    .collect();
                for ((_, rule, _, prems), selfish) in members.iter().zip(selfish) {
                    if selfish {
                        self.store.remove_firing(f, *rule, prems);
                        if !self.store.fired_by(f, *rule) {
                            self.prov.retire_derived_by(&mut self.h, &mut self.store, &self.v, f, *rule);
                        }
                    }
                }
            }
            if self.answer.reads_lattice_members && !self.prov.no_provenance {
                let rec = self.store.rec(f);
                let args = self.store.args(f).to_vec();
                let ft = fact_term(&mut self.h, &self.v, rec.rel, rec.persp, &args);
                let mut rows: Vec<(Sym, Vec<Term>)> = Vec::new();
                for (i, (hgt, rule, _, prems)) in self.best_members(f)?.into_iter().enumerate() {
                    let n = Term::int(i as i64 + 1);
                    rows.push((self.v.lattice_member, vec![ft, n, Term::int(hgt as i64), Term::atom(rule)]));
                    for q in prems {
                        let t = self.prem_term(q);
                        rows.push((self.v.lattice_member_prem, vec![ft, n, t]));
                    }
                }
                for (rel, args) in rows {
                    let (id, new) = self.store.put(&self.h, rel, self.v.kernel_persp, &args, F_TICK);
                    if new {
                        self.charge_row(None, false)?;
                        front.note(rel, id);
                    }
                }
            }
        }
        // THE ANTICHAIN'S OTHER HALF: every value the cell was given and does
        // not hold, with the member of the front that dominates it
        if self.lat.algebra(p).sub.is_some() && self.answer.reads_dominated && !self.prov.no_provenance {
            let mut rows: Vec<(String, [Term; 3])> = Vec::new();
            let by: Vec<(SubVal, (FactId, Sym))> = self.lat.pass.sub_by.iter().filter(|((ck, _), (f, _))| ck.0 == p && self.store.alive(*f)).map(|(k, v)| (k.clone(), *v)).collect();
            for ((ck, d), (f, rule)) in by {
                let args = Self::sub_args(&ck, &d);
                let dt = self.sub_fact(p, ck.1, &args);
                let rec = self.store.rec(f);
                let fargs = self.store.args(f).to_vec();
                let ft = self.sub_fact(rec.rel, rec.persp, &fargs);
                let key = self.h.canon(dt);
                rows.push((key, [dt, ft, Term::atom(rule)]));
            }
            rows.sort_by(|a, b| cmp_js(&a.0, &b.0));
            for (_, args) in rows {
                let rel = self.v.dominated_by;
                let (id, new) = self.store.put(&self.h, rel, self.v.kernel_persp, &args, F_TICK);
                if new {
                    self.charge_row(None, false)?;
                    front.note(rel, id);
                }
            }
        }
        Ok(())
    }

    /// THE ANTICHAIN, CHECKED AT THE CLOSE (docs/aggregates.md, "Subsumption,
    /// as built"). Every value a cell of a closing subsumptive relation was
    /// given is either a member of its front or dominated by one, and no
    /// member is dominated by any value given: then the front is exactly the
    /// values nothing given dominates, whatever order they came in. A value
    /// dominated by no member (the dominance is not transitive over them), or
    /// a member dominated by a value given, is a conflict; a comparison not
    /// answered is the cell's fault or its inherited unknown. Each value
    /// dominated keeps the first member, in canonical order, that dominates
    /// it, and the rule that says so (`sub_by`).
    fn sub_check(&mut self, due: &[Sym]) -> Result<(), Halt> {
        if self.lat.subs().next().is_none() || brk!("dominance_unchecked" => true; false) {
            return Ok(());
        }
        let mut cells: Vec<(String, LatKey)> = self
            .lat.pass.sub_seen
            .keys()
            .filter(|k| due.contains(&k.0) && !self.lat.pass.holed_rel.contains(&k.0))
            .map(|k| {
                let t = fact_key(&self.h, k.0, k.1, &k.2);
                (t, k.clone())
            })
            .collect();
        cells.sort_by(|a, b| cmp_js(&a.0, &b.0));
        'cells: for (_, ck) in cells {
            if self.lat.pass.sub_parties.contains_key(&ck) {
                continue;
            }
            let rel = ck.0;
            let k = ck.2.len();
            let mut front: Vec<(String, FactId)> = self
                .lat.pass.sub_cur
                .get(&ck)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|f| self.store.alive(*f))
                .map(|f| (self.store.key(&self.h, f), f))
                .collect();
            front.sort_by(|a, b| cmp_js(&a.0, &b.0));
            let front: Vec<(FactId, u32, Vec<Term>)> = front
                .into_iter()
                .map(|(_, f)| {
                    let a = self.store.args(f).to_vec();
                    (f, self.lat.pass.sub_seen_set[&(ck.clone(), a[k..].into())], a)
                })
                .collect();
            let seen = self.lat.pass.sub_seen.get(&ck).cloned().unwrap_or_default();
            // every conflict of the cell, so its parties are those of the
            // values given and not of the order they came in
            let mut parties: Vec<Term> = Vec::new();
            let mut by: Vec<(Box<[Term]>, FactId, Sym)> = Vec::new();
            for (di, d) in seen.iter().enumerate() {
                let di = di as u32;
                if front.iter().any(|(_, _, a)| a[k..] == **d) {
                    continue;
                }
                let dargs = Self::sub_args(&ck, d);
                let mut found = false;
                for (f, ai, aargs) in &front {
                    match self.sub_dom(&ck, (di, &dargs), (*ai, aargs))? {
                        DomV::Yes(r) => {
                            let r = brk!("dominance_by_last" => {
                                by.retain(|x| x.0 != *d);
                                r
                            }; r);
                            by.push((d.clone(), *f, r));
                            found = true;
                            if brk!("dominance_by_last" => false; true) {
                                break;
                            }
                        }
                        DomV::No => {}
                        v => {
                            self.sub_undecided(&ck, v);
                            continue 'cells;
                        }
                    }
                }
                if !found {
                    // dominated when given, by no member: every value given
                    // that dominates it is a party
                    parties.push(self.sub_fact(rel, ck.1, &dargs));
                    for (xi, x) in seen.iter().enumerate() {
                        let xargs = Self::sub_args(&ck, x);
                        match self.sub_dom(&ck, (di, &dargs), (xi as u32, &xargs))? {
                            DomV::Yes(_) => parties.push(self.sub_fact(rel, ck.1, &xargs)),
                            DomV::No => {}
                            v => {
                                self.sub_undecided(&ck, v);
                                continue 'cells;
                            }
                        }
                    }
                }
            }
            for (_, ai, aargs) in &front {
                for (di, d) in seen.iter().enumerate() {
                    if aargs[k..] == **d {
                        continue;
                    }
                    let dargs = Self::sub_args(&ck, d);
                    match self.sub_dom(&ck, (*ai, aargs), (di as u32, &dargs))? {
                        DomV::No => {}
                        DomV::Yes(_) => {
                            parties.push(self.sub_fact(rel, ck.1, aargs));
                            parties.push(self.sub_fact(rel, ck.1, &dargs));
                        }
                        v => {
                            self.sub_undecided(&ck, v);
                            continue 'cells;
                        }
                    }
                }
            }
            if !parties.is_empty() {
                self.lat.sub_conflict(&mut self.h, &ck, "dominance_intransitive", parties);
                continue;
            }
            for (d, f, r) in by {
                self.lat.pass.sub_by_of.entry(f).or_default().push(d.clone());
                self.lat.pass.sub_by.insert((ck.clone(), d), (f, r));
            }
        }
        Ok(())
    }

    /// A WALL — the budget or the space — leaves values that are not final:
    /// every lattice not yet closed is `hole($lattice(Rel), Reason)` with the
    /// wall's reason, and keeps the values it reached, each a bound the
    /// cell's value meets. Its standing faults are applied and carried on
    /// (`poison`); so is every cell on an improving cycle
    /// (`improving_cycles`), `improving_cycle`: a value reached from an
    /// earlier value of its own is no bound of anything.
    ///
    /// The cut's own carry is charged afresh against the same walls. When it
    /// too runs out, every lattice not closed is holed whole, with no value.
    fn lattice_cut(&mut self, reason: Sym) -> Result<(), Halt> {
        if !self.lat.has_cells() {
            return Ok(());
        }
        brk!("cut_carry_unrenewed" => (); (self.wfs.carry_steps, self.wfs.carry_rows) = (0, 0));
        let cut = self.with_walls_lifted(|e| {
            e.close_settled()?;
            e.lattice_cut_open(reason)
        });
        match cut {
            Err(Halt::Budget(..)) if brk!("cut_fallback_off" => false; true) => self.with_walls_lifted(|e| {
                let mut open: Vec<Sym> = e.lat.cell_rels().filter(|p| !e.lat.pass.closed.contains(p)).collect();
                open.sort_by(|a, b| cmp_js(e.h.name(*a), e.h.name(*b)));
                for p in open {
                    e.hole_lattice_rel(p, reason);
                }
                e.lattice_settle(true)
            }),
            r => r,
        }
    }

    /// A LATTICE THE WALL DID NOT REACH closes as it would have: one whose
    /// every rule, and every rule of everything it reads, had fired on every
    /// fact there was when the wall fell. The wall stops the evaluation in
    /// some rule or some front; what depends on neither is final.
    ///
    /// What a plain hole left unknown and no carry has reached yet
    /// (`plain_pending`, `plain_undecided`, `lat.carry.undecided`) may reach a
    /// lattice still: what reads it is not settled. After a carry the wall
    /// broke into, nothing is.
    fn close_settled(&mut self) -> Result<(), Halt> {
        if brk!("carry_broken_settles" => false; self.wfs.carry_broken) {
            return Ok(());
        }
        let mut unsettled: HashSet<Sym> = self.live_front.iter().copied().collect();
        unsettled.extend(self.cur_front.by_rel.keys().copied());
        for r in self.batch.iter().skip(self.batch_at) {
            unsettled.insert(r.clause.head.rel);
        }
        if brk!("plain_unknown_settles" => false; true) {
            unsettled.extend(self.lat.pass.plain_pending.iter().map(|(u, _)| u.rel()));
            let undecided: Vec<Sym> = self.lat.pass.plain_undecided.iter().map(|x| x.0).chain(self.lat.carry.undecided.iter().map(|x| x.0)).collect();
            for r in self.rules.iter().filter(|r| undecided.contains(&r.id)) {
                unsettled.insert(r.clause.head.rel);
            }
        }
        let active: HashSet<Sym> = self.active.iter().map(|r| r.id).collect();
        let mut reads: HashMap<Sym, Vec<Sym>> = HashMap::new();
        for r in self.rules.iter().filter(|r| r.safe) {
            if r.clause.head.temporal == Temporal::Next {
                continue;
            }
            if !active.contains(&r.id) {
                unsettled.insert(r.clause.head.rel);
            }
            let e = reads.entry(r.clause.head.rel).or_default();
            for b in &r.plan {
                e.extend(b.lits_deep().iter().map(|l| l.rel));
            }
        }
        let mut settled: Vec<Sym> = Vec::new();
        for p in self.lat.cell_rels().filter(|p| !self.lat.pass.closed.contains(p)) {
            let (mut seen, mut todo) = (HashSet::from([p]), vec![p]);
            let mut ok = true;
            while let Some(q) = todo.pop() {
                if unsettled.contains(&q) {
                    ok = false;
                    break;
                }
                for x in reads.get(&q).into_iter().flatten() {
                    if seen.insert(*x) {
                        todo.push(*x);
                    }
                }
            }
            if brk!("lattice_settled_cut" => false; ok) {
                settled.push(p);
            }
        }
        if settled.is_empty() {
            return Ok(());
        }
        settled.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        self.sub_check(&settled)?;
        self.apply_lattice_holes_at(&settled, true)?;
        self.join_covers(&settled)?;
        self.settle_stale(&settled);
        self.join_gc(&settled);
        let mut front = Front::default();
        for p in settled {
            self.lat.pass.closed.insert(p);
            self.close_lattice(p, &mut front)?;
        }
        Ok(())
    }

    fn lattice_cut_open(&mut self, reason: Sym) -> Result<(), Halt> {
        let mut open: Vec<Sym> = self.lat.cell_rels().filter(|p| !self.lat.pass.closed.contains(p)).collect();
        open.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        let pending = std::mem::take(&mut self.lat.pass.pending);
        // A cell widened before the wall encloses its least value only once
        // its recursion has settled on the widened values, which a wall
        // stopped first: it has no value to give, and the wall is its reason
        // (no `within(V)` that was never checked to enclose anything).
        let widened = self.v.widened_reason;
        let standing: Vec<LatFault> = pending
            .into_iter()
            .filter(|x| x.facts.iter().all(|f| self.store.alive(*f)))
            .map(|mut x| {
                if x.reason == widened && brk!("widen_cut_encloses" => false; true) {
                    x.reason = reason;
                }
                x
            })
            .collect();
        let mut seeds = self.apply_faults(standing);
        self.lattice_settle(true)?;
        let cycling = brk!("lattice_cycle_unnamed" => Vec::new(); self.improving_cycles(&open));
        let improving = self.h.intern("improving_cycle");
        // a divergence names the cells of its own cycle: one component of
        // the graph of first firings
        let mut groups: HashMap<usize, usize> = HashMap::new();
        for (ck, c) in cycling {
            let marker = self.hole_lattice_cell(ck.clone(), improving);
            let g = brk!("shrug_cycle_merged" => 0; c);
            let gi = *groups.entry(g).or_insert_with(|| {
                self.shrug.cycle_groups.push(Vec::new());
                self.shrug.cycle_groups.len() - 1
            });
            self.shrug.cycle_groups[gi].push(marker);
            self.shrug.cycle_of.insert(marker, gi);
            seeds.push(Unknown::Cell(ck));
        }
        self.poison(seeds, &open, true)?;
        // a join value the wall left is a bound, and the join of what was
        // contributed to it: its Cover says of what
        self.join_covers(&open)?;
        for p in open {
            let marker = self.h.mkf(self.v.s_lattice, &[Term::atom(p)]);
            self.cell_hole(marker, reason);
        }
        Ok(())
    }

    /// THE CELLS ON AN IMPROVING CYCLE of the open lattices `open`: cells
    /// some value of which was first concluded, through first firings, from
    /// an earlier value of the same cell (`reached_from_own`). A min over a
    /// negative cycle, or a max over a positive one, is such a cycle, and
    /// improves until a wall stops it; a tie (a zero-weight cycle) is no
    /// first conclusion, and cells that improved through one another along
    /// paths no value of which came from its own cell's are none either,
    /// whatever order their values arrived in. Tarjan over the graph of
    /// first firings, a cell's values one node, narrows the cells to ask:
    /// a value reached from its own cell is on a cycle of that graph.
    fn improving_cycles(&mut self, open: &[Sym]) -> Vec<(LatKey, usize)> {
        let mut roots: Vec<FactId> = Vec::new();
        for p in open {
            roots.extend(self.store.rel_all(&self.h, *p));
        }
        roots.extend(self.lat.pass.superseded.iter().copied().filter(|f| open.contains(&self.store.rec(*f).rel)));
        roots.sort_unstable();
        let mut ids: HashMap<Unknown, usize> = HashMap::new();
        let mut names: Vec<Unknown> = Vec::new();
        let mut succ: Vec<Vec<usize>> = Vec::new();
        let mut node = |u: Unknown, names: &mut Vec<Unknown>, succ: &mut Vec<Vec<usize>>| -> usize {
            *ids.entry(u.clone()).or_insert_with(|| {
                names.push(u);
                succ.push(Vec::new());
                names.len() - 1
            })
        };
        let mut seen: HashSet<FactId> = HashSet::new();
        let mut stack = roots;
        while let Some(f) = stack.pop() {
            if !seen.insert(f) || self.store.rec(f).base() {
                continue;
            }
            let Some(prems) = self.cycle_prems(f) else { continue };
            let t = node(self.lat.unknown_of(&self.store, f), &mut names, &mut succ);
            for q in prems {
                if self.store.rec(q).base() {
                    continue;
                }
                let fq = node(self.lat.unknown_of(&self.store, q), &mut names, &mut succ);
                succ[fq].push(t);
                stack.push(q);
            }
        }
        let comp = tarjan(&succ);
        let mut size: HashMap<usize, usize> = HashMap::new();
        for c in &comp {
            *size.entry(*c).or_default() += 1;
        }
        let mut out: Vec<(String, LatKey, usize)> = Vec::new();
        for (i, n) in names.iter().enumerate() {
            let Unknown::Cell(ck) = n else { continue };
            if !open.contains(&ck.0) || !self.lat.pass.history.contains_key(ck) {
                continue;
            }
            // a join value comes from its own earlier value by construction:
            // each step is a contribution, and a step's size is bounded by
            // what exists to contribute, so none of it is a divergence
            if brk!("join_cycle_named" => false; self.lat.algebra(ck.0).join.is_some()) {
                continue;
            }
            if (size[&comp[i]] > 1 || succ[i].contains(&i))
                && brk!("lattice_cycle_merged_cells" => true; self.reached_from_own(ck))
            {
                out.push((self.unknown_text(n), ck.clone(), comp[i]));
            }
        }
        out.sort_by(|a, b| cmp_js(&a.0, &b.0));
        out.into_iter().map(|x| (x.1, x.2)).collect()
    }

    /// The fact premises of the firing `f` was first concluded by: each held
    /// before `f`, so the graph they make has no cycle.
    fn cycle_prems(&self, f: FactId) -> Option<Vec<FactId>> {
        brk!("lattice_cycle_any_firing" => Some(self.store.fact_premises(f));
            self.store.first_firing(f).map(|ps| fact_prems(&ps)))
    }

    /// Was some value of the cell first concluded from an earlier value of
    /// its own? Backwards from all its values at once, through first firings:
    /// a premise that is a value of the cell is one (every firing's premises
    /// held before it, so it is an earlier one).
    fn reached_from_own(&self, ck: &LatKey) -> bool {
        let own = Unknown::Cell(ck.clone());
        let mut stack: Vec<FactId> = self.lat.pass.history.get(ck).cloned().unwrap_or_default();
        stack.extend(self.lat.pass.cur.get(ck).copied());
        stack.extend(self.lat.pass.sub_cur.get(ck).cloned().unwrap_or_default());
        let mut seen: HashSet<FactId> = HashSet::new();
        while let Some(f) = stack.pop() {
            if !seen.insert(f) || self.store.rec(f).base() {
                continue;
            }
            for q in self.cycle_prems(f).unwrap_or_default() {
                if self.store.rec(q).base() {
                    continue;
                }
                if self.lat.unknown_of(&self.store, q) == own {
                    return true;
                }
                stack.push(q);
            }
        }
        false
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
                if brk!("tag_asserted" => false; r.base() || r.frozen()) {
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
                if brk!("lattice_asserted" => false; r.base() || r.frozen()) {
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

    /// The aggregate as written, the correlation substituted: `why`'s name for
    /// a cell.
    fn agg_desc(&mut self, a: &Agg, s: &Subst) -> Sym {
        let mut out = String::new();
        let terms = |e: &mut Eval, ts: &[Term], out: &mut String| {
            for (i, t) in ts.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let r = resolve(&mut e.h, *t, s);
                e.h.canon_term(r, out);
            }
        };
        out.push_str(a.op.name());
        out.push('(');
        if a.op == AggOp::AtLeast {
            terms(self, &[a.result], &mut out);
            out.push_str(", ");
        }
        terms(self, &a.vals, &mut out);
        if !a.keys.is_empty() {
            out.push_str(" ; ");
            terms(self, &a.keys, &mut out);
        }
        out.push_str(" : ");
        for (i, b) in a.body.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            match b {
                BodyElem::Pos(l) | BodyElem::Neg(l) => {
                    if matches!(b, BodyElem::Neg(_)) {
                        out.push_str("not ");
                    }
                    let k = self.lit_key(l, s);
                    out.push_str(&k);
                }
                BodyElem::Bi { op, l, r } => {
                    let (lt, rt) = (resolve(&mut self.h, *l, s), resolve(&mut self.h, *r, s));
                    self.h.canon_term(lt, &mut out);
                    out.push(' ');
                    out.push_str(self.h.name(*op));
                    out.push(' ');
                    self.h.canon_term(rt, &mut out);
                }
                BodyElem::Agg(_) => out.push_str("(aggregate)"),
            }
        }
        out.push(')');
        self.h.intern(&out)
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
        if self.demand.asking && !self.firing && brk!("question_writes_holes" => false; true) {
            return false;
        }
        let (id, new) = self.store.put(&self.h, self.v.hole, self.v.kernel_persp, args, F_BASE | F_FROZEN);
        if !new {
            return false;
        }
        self.store.eval_holes.push(id);
        true
    }

    /// THE CELL AS FACTS, for rules to read: `agg_cell` for a value,
    /// `agg_sealed` for every relation it read, and — only when some rule
    /// reads them — `agg_member` and `agg_member_prem`. The witness is stored
    /// in full either way; this gate decides only the copy, as
    /// `reads_provenance` does for `derived_by`. Tick-scoped: they describe
    /// this tick's cells, so a key never reads two values.
    fn reflect_cell(&mut self, c: CellId) -> Result<(), Halt> {
        if self.prov.no_provenance {
            return Ok(());
        }
        let r = self.store.cell(c).clone();
        // sealed for a conclusion `@next`: data in the tick that conclusion
        // arrives in, where every reader of the reflection can rank above it
        let CellOwner::Body { rule, .. } = r.owner;
        if r.tick == self.store.tick && brk!("next_cells_reflected_early" => false; self.next_rules.contains(&rule)) {
            return Ok(());
        }
        let key = self.store.cell_key_term(&mut self.h, c);
        let mut rows: Vec<(Sym, Vec<Term>)> = Vec::new();
        if let CellValue::Value(v) = r.value {
            rows.push((self.v.agg_cell, vec![key, v, Term::int(r.height as i64)]));
        }
        for x in self.store.cell_seals(c).to_vec() {
            brk!("no_seal" => { let _ = x; }; rows.push((self.v.agg_sealed, vec![key, Term::atom(x.rel), Term::int(x.round as i64)])));
        }
        if self.answer.reads_members {
            let members = self.store.cell_members(c).to_vec();
            for (i, m) in members.iter().enumerate() {
                let n = Term::int(i as i64 + 1);
                let proj = self.h.list(&m.proj);
                rows.push((self.v.agg_member, vec![key, n, proj, Term::int(m.height as i64)]));
                for p in self.store.member_prems(m).to_vec() {
                    let t = self.prem_term(p);
                    rows.push((self.v.agg_member_prem, vec![key, n, t]));
                }
            }
        }
        for (rel, args) in rows {
            let (id, new) = self.store.put(&self.h, rel, self.v.kernel_persp, &args, F_TICK);
            if new {
                self.charge_row(None, false)?;
                self.cur_front.note(rel, id);
            }
        }
        Ok(())
    }

    /// A member's premise as a term: `$fact(rel, persp, args)`, `$neg("key")`
    /// or `$bi("desc")`.
    fn prem_term(&mut self, p: PremRef) -> Term {
        match p.kind() {
            Prem::Fact(f) => {
                let r = self.store.rec(f);
                let (rel, persp) = (r.rel, r.persp);
                let args = self.store.args(f).to_vec();
                fact_term(&mut self.h, &self.v, rel, persp, &args)
            }
            Prem::Neg(k) => {
                let t = Term::str(k);
                self.h.mkf(self.v.s_neg, &[t])
            }
            Prem::Bi(d) => {
                let t = Term::str(d);
                self.h.mkf(self.v.s_bi, &[t])
            }
            Prem::Cell(c) => self.store.cell_key_term(&mut self.h, c),
            Prem::VRow(k) => match self.vrow_entry(k) {
                Some((ci, book, a, d)) => {
                    let rel = self.vc.vclosures[ci].rel;
                    fact_term(&mut self.h, &self.v, rel, book, &[a, d])
                }
                None => Term::str(k),
            },
        }
    }

    fn anon_lit_key(&mut self, l: &Lit, s: &Subst) -> String {
        let p = walk(&self.h, l.persp, s);
        let args: Vec<Term> = l.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect();
        self.anon_key(l.rel, p, &args)
    }

    fn anon_key(&mut self, rel: Sym, p: Term, args: &[Term]) -> String {
        let mut ts = vec![p];
        ts.extend_from_slice(args);
        let cv = canon_vars(&mut self.h, &ts);
        self.term_key(rel, cv[0], &cv[1..])
    }

    fn term_key(&self, rel: Sym, p: Term, args: &[Term]) -> String {
        let mut out = String::new();
        out.push_str(self.h.name(rel));
        out.push('[');
        self.h.canon_term(p, &mut out);
        out.push_str("](");
        write_arg_list(&self.h, args, &mut out);
        out.push(')');
        out
    }

    fn index_probe(&mut self, l: &Lit, s: &Subst, persp: Option<Sym>, limit: usize) -> Option<Vec<FactId>> {
        if !self.store.indexed(l.rel, persp) {
            return None;
        }
        let mut pos = Vec::new();
        let mut vals = Vec::new();
        // NO CLONE OF THE ARGUMENT LIST. `Term` is a Copy newtype over a u64,
        // so the element can be copied out and the borrow of `l` released
        // before `resolve` takes `&mut self.h` — which is what the clone was
        // buying. It bought it with a heap allocation on EVERY probe, and
        // there are 15 512 558 probes in a 128-file world.
        for i in 0..l.args.len() {
            let a = l.args[i];
            let t = resolve(&mut self.h, a, s);
            if !self.h.is_ground(t) {
                continue;
            }
            pos.push(i);
            vals.push(t);
        }
        if pos.is_empty() {
            return None;
        }
        if let Some(rid) = self.cur_rule {
            *self.cost.argm_by_rule.entry(rid).or_insert(0) += 1;
        }
        self.store
            .arg_matches_upto(&self.h, l.rel, persp, l.args.len(), &pos, &vals, limit)
    }

    /// A COMPLETE CALL THAT COVERS THIS ONE, while the store stands as it did: the
    /// call itself, or one that leaves open some of the arguments this one binds
    /// (each tried in turn, the first found read), and the answers of it this
    /// call can match: those with its values there, and those open there.
    fn done_answers(&mut self, l: &Lit, s: &Subst) -> Option<Vec<(Vec<Term>, PremRef)>> {
        if self.demand.done.is_empty() {
            return None;
        }
        if self.demand.done_at != (self.store.version, self.store.tick) && brk!("demand_done_stale" => false; true) {
            self.drop_done();
            return None;
        }
        let p = walk(&self.h, l.persp, s);
        let args: Vec<Term> = l.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect();
        let ground: Vec<usize> = (0..args.len()).filter(|&i| self.h.is_ground(args[i])).collect();
        let masks: Vec<u32> = if ground.len() <= 4 { (0..1u32 << ground.len()).collect() } else { vec![0, (1u32 << ground.len()) - 1] };
        for mask in masks {
            let at: Vec<usize> = ground.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, i)| *i).collect();
            let mut gen = args.clone();
            for (k, i) in at.iter().enumerate() {
                gen[*i] = self.h.var(&format!("$g{k}"));
            }
            let key = self.anon_key(l.rel, p, &gen);
            let Some(t) = self.demand.done.get_mut(&key) else { continue };
            if at.is_empty() {
                return Some(t.answers.clone());
            }
            for i in &at {
                if !t.by.contains_key(i) {
                    let mut exact: HashMap<Term, Vec<usize>> = HashMap::new();
                    let mut open = Vec::new();
                    for (n, (a, _)) in t.answers.iter().enumerate() {
                        if self.h.is_ground(a[*i]) {
                            exact.entry(a[*i]).or_default().push(n);
                        } else {
                            open.push(n);
                        }
                    }
                    t.by.insert(*i, (exact, open));
                }
            }
            let side = |i: usize| -> (&[usize], &[usize]) {
                let (exact, open) = &t.by[&i];
                let open: &[usize] = brk!("demand_done_open_dropped" => &[]; open);
                (exact.get(&args[i]).map_or(&[][..], |v| &v[..]), open)
            };
            let first = *at.iter().min_by_key(|i| { let (e, o) = side(**i); e.len() + o.len() }).unwrap();
            let (e, o) = side(first);
            let mut picks: Vec<usize> = e.iter().chain(o.iter()).copied().collect();
            picks.sort_unstable();
            // an answer it can match has its value, or is open, at every place it binds
            picks.retain(|n| at.iter().all(|i| { let v = t.answers[*n].0[*i]; v == args[*i] || (!self.h.is_ground(v) && brk!("demand_done_open_dropped" => false; true)) }));
            let picks: Vec<(Vec<Term>, PremRef)> = picks.into_iter().map(|n| t.answers[n].clone()).collect();
            // AN OPEN ANSWER THIS CALL GROUNDS is the stored fact its own unfolding names, or it unfolds
            let book = p.as_atom()?;
            let mut out = Vec::with_capacity(picks.len());
            for (a, r) in picks {
                if matches!(r.kind(), Prem::Fact(_)) || brk!("demand_done_grounds_open" => true; false) {
                    out.push((a, r));
                    continue;
                }
                let n = self.rename_counter;
                self.rename_counter += 1;
                let renamed: Vec<Term> = a.iter().map(|x| rename_term(&mut self.h, *x, n)).collect();
                let Some(ms) = unify_all(&self.h, &l.args, &renamed, s) else { continue };
                let inst: Vec<Term> = l.args.iter().map(|x| resolve(&mut self.h, *x, &ms)).collect();
                if !inst.iter().all(|x| self.h.is_ground(*x)) {
                    out.push((a, r));
                    continue;
                }
                let id = self.store.get(l.rel, book, &inst)?;
                out.push((inst, PremRef::Fact(id)));
            }
            return Some(out);
        }
        None
    }

    /// The tables dropped, and the rows they held given back.
    fn drop_done(&mut self) {
        let held = std::mem::take(&mut self.demand.done_rows);
        self.give_rows(brk!("demand_table_rows_kept" => 0; held));
        self.demand.done.clear();
    }

    /// A complete call's answers kept by its key, its rows held by the table.
    fn table_call(&mut self, key: String, answers: Vec<(Vec<Term>, PremRef)>, rows: i64) {
        if self.demand.done_at != (self.store.version, self.store.tick) {
            self.drop_done();
            self.demand.done_at = (self.store.version, self.store.tick);
        }
        self.demand.done_rows += rows;
        if let Some(old) = self.demand.done.insert(key, DoneTable { answers, by: HashMap::new(), rows }) {
            self.demand.done_rows -= old.rows;
            self.give_rows(old.rows);
        }
    }

    /// The kept call of an open set this key names, if it may be read: not under a
    /// call iterating one by one, nor once an unknown was recorded since it ended,
    /// nor under a negation opened inside its set (unfolded, it would meet the cut).
    fn scc_member(&self, key: &str) -> Option<usize> {
        if self.demand.demand_old > 0 {
            return None;
        }
        let i = *self.demand.scc_at.get(key)?;
        let m = self.demand.scc[i].as_ref()?;
        (m.at == self.unknown_marks() && self.demand.neg_level <= self.demand.calls[m.call.low].neg).then_some(i)
    }

    /// A call of an open set kept, in place of one kept before under its key.
    fn scc_keep(&mut self, call: DemandCall, lit: Lit, rules: Vec<Rc<ERule>>, depth: usize, at: Vec<u64>) {
        if let Some(i) = self.demand.scc_at.remove(&call.key) {
            if let Some(m) = self.demand.scc[i].take() {
                self.give_rows(m.call.rows);
            }
        }
        self.demand.scc_at.insert(call.key.clone(), self.demand.scc.len());
        self.demand.scc.push(Some(SccMember { call, lit, rules, depth, at }));
    }

    /// The calls kept since `from` dropped, and the rows their open answers held given back.
    fn scc_drop(&mut self, from: usize) {
        let gone: Vec<SccMember> = self.demand.scc.drain(from..).flatten().collect();
        for m in gone {
            self.demand.scc_at.remove(&m.call.key);
            self.give_rows(brk!("demand_rows_kept" => 0; m.call.rows));
        }
    }

    /// An answer of `lr` (`l` resolved under `s`) under `ms`, as `l` under `s` matches it.
    fn rebind(&mut self, l: &Lit, lr: &Lit, ms: &Subst, s: &Subst) -> Option<Subst> {
        let p = resolve(&mut self.h, lr.persp, ms);
        let args: Vec<Term> = lr.args.iter().map(|a| resolve(&mut self.h, *a, ms)).collect();
        let s2 = unify(&self.h, l.persp, p, s)?;
        unify_all(&self.h, &l.args, &args, &s2)
    }

    /// `l` with its perspective and arguments as `s` resolves them.
    fn resolved_lit(&mut self, l: &Lit, s: &Subst) -> Lit {
        let args = l.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect();
        Lit { rel: l.rel, persp: walk(&self.h, l.persp, s), persp_explicit: l.persp_explicit, args, temporal: l.temporal }
    }

    /// An answer of the call on top of the stack, `l` under `ms`, kept if it is
    /// new: under canonical variables, a row if open. Whether it was.
    fn keep_answer(&mut self, l: &Lit, ms: &Subst, mref: PremRef, dk: &str, rid: Sym) -> Result<bool, Halt> {
        // an open answer is the same answer again under other variables
        let tk = if matches!(mref.kind(), Prem::Fact(_)) { dk.to_string() } else { self.anon_lit_key(l, ms) };
        if self.demand.calls.last().unwrap().keys.contains(&tk) {
            return Ok(false);
        }
        let args: Vec<Term> = l.args.iter().map(|a| resolve(&mut self.h, *a, ms)).collect();
        // kept under canonical variables: a name renamed at each read never grows
        let args = brk!("demand_answer_names_grow" => args; canon_vars(&mut self.h, &args));
        let c = self.demand.calls.last_mut().unwrap();
        c.keys.insert(tk);
        c.answers.push((args, mref));
        // an open answer kept is a row: no stored fact counts it
        if !matches!(mref.kind(), Prem::Fact(_)) && brk!("demand_open_answer_free" => false; true) {
            c.rows += 1;
            self.charge_row(Some(rid), true)?;
        }
        Ok(true)
    }

    /// A KEPT CALL OF THE SET UNFOLDED AGAIN at `at` on the stack, its rules
    /// reading what the set found since the pass before began. Whether it grew.
    fn solve_unit(&mut self, i: usize, at: usize) -> Result<bool, Halt> {
        let m = self.demand.scc[i].as_mut().unwrap();
        let call = std::mem::take(&mut m.call);
        let (lit, rules, depth) = (m.lit.clone(), m.rules.clone(), m.depth);
        let low = call.low;
        let kept = self.demand.scc.len();
        self.demand.calls.push(call);
        let r = (|| -> Result<bool, Halt> {
            let mut grew = false;
            for dr in &rules {
                for (ms, mref) in self.solve_demand_rule(dr, &lit, &Vec::new(), depth)? {
                    let dk = match mref.kind() {
                        Prem::Fact(f) => self.store.key(&self.h, f),
                        _ => String::new(),
                    };
                    if self.keep_answer(&lit, &ms, mref, &dk, dr.id)? {
                        grew = true;
                    }
                }
            }
            Ok(grew)
        })();
        let call = self.demand.calls.pop().unwrap();
        // what was kept above it while it unfolded belongs to its set
        let to = call.low.min(low);
        let kept = kept.min(self.demand.scc.len());
        for m in self.demand.scc[kept..].iter_mut().flatten() {
            if m.call.low >= at {
                m.call.low = to;
            }
        }
        match self.demand.scc.get_mut(i).and_then(|m| m.as_mut()) {
            Some(m) => m.call = call,
            None => self.give_rows(call.rows),
        }
        r
    }

    /// Rows given back by what held them, a table's or an ended call's.
    fn give_rows(&mut self, n: i64) {
        self.rows -= n;
    }

    /// Every record an unknown leaves (a fault, the trail, an unknown asked, the
    /// heads and edges and cells left undecided), then the store's version and tick.
    fn unknown_marks(&self) -> Vec<u64> {
        let n = [self.demand.trail.len(), self.demand.asked.len(), self.lat.pass.plain_pending.len(), self.shrug.unk_edges.len(), self.lat.pass.plain_undecided.len(), self.lat.carry.undecided.len(), self.lat.carry.plain.len()];
        let mut m = vec![self.fault_count];
        m.extend(n.iter().map(|x| *x as u64));
        m.extend([self.store.version, self.store.tick as u64]);
        m
    }

    /// Answers kept for a call, read by `l` under `s`: each a step, renamed apart
    /// and matched, the new ones added to `open`.
    fn read_answers(&mut self, l: &Lit, s: &Subst, answers: Vec<(Vec<Term>, PremRef)>, seen_keys: &mut HashSet<String>, open: &mut Vec<(Subst, PremRef, String)>) -> Result<(), Halt> {
        for (args, mref) in answers {
            // every answer read is a step: a fixpoint that never stops growing meets the wall
            brk!("demand_reread_free" => (); self.bump_steps()?);
            let n = self.rename_counter;
            self.rename_counter += 1;
            let args: Vec<Term> = args.iter().map(|a| rename_term(&mut self.h, *a, n)).collect();
            let Some(ms) = unify_all(&self.h, &l.args, &args, s) else { continue };
            let dk = match mref.kind() {
                Prem::Fact(f) => self.store.key(&self.h, f),
                _ => self.lit_key(l, &ms),
            };
            if seen_keys.insert(dk.clone()) {
                open.push((ms, mref, dk));
            }
        }
        Ok(())
    }

    /// `Store::question_matches` under the premise's bindings.
    fn question_cands(&mut self, l: &Lit, s: &Subst, persp: Option<Sym>) -> Vec<FactId> {
        let mut pos = Vec::new();
        let mut vals = Vec::new();
        for (i, a) in l.args.iter().enumerate() {
            let t = resolve(&mut self.h, *a, s);
            if self.h.is_ground(t) {
                pos.push(i);
                vals.push(t);
            }
        }
        self.store.question_matches(&self.h, l.rel, persp, l.args.len(), &pos, &vals)
    }

    /// The stored facts that match a premise, `only` among them when given.
    fn store_answers(&mut self, l: &Lit, s: &Subst, only: Option<&IdSet>) -> Vec<(Subst, PremRef)> {
        let persp_t = walk(&self.h, l.persp, s);
        let persp = persp_t.as_atom();
        let cands: Vec<FactId> = match only {
            Some(keys) => {
                // (the index read only as far as it is narrower than the news)
                let narrow = self.index_probe(l, s, persp, keys.len().saturating_sub(1));
                match narrow {
                    Some(n) => n.into_iter().filter(|f| keys.contains(f)).collect(),
                    _ => {
                        let b = par::bound_args(&self.h, l, s);
                        let (pos, vals) = (b.pos(), b.vals());
                        let ix = self.news_ix.as_ref().filter(|(at, rel, _)| *at == keys as *const _ as usize && *rel == l.rel && !pos.is_empty()).map(|(_, _, ix)| ix.clone());
                        let store = &self.store;
                        let kept = |f: &FactId| {
                            store.alive(*f) && {
                                let r = store.rec(*f);
                                r.rel == l.rel && (persp.is_none() || Some(r.persp) == persp)
                            }
                        };
                        match ix.as_ref().and_then(|ix| ix.rows(store, keys.iter(), l.args.len(), pos, vals)) {
                            Some(rows) => rows.iter().copied().filter(kept).collect(),
                            None => keys.iter().filter(kept).collect(),
                        }
                    }
                }
            }
            None if (self.demand.asking || self.demand.refinding) && !self.firing && !self.store.unordered => self.question_cands(l, s, persp),
            None => match self.index_probe(l, s, persp, usize::MAX) {
                Some(c) => c,
                None => match persp {
                    Some(p) => self.store.rel_persp(&self.h, l.rel, p),
                    None => self.store.rel_all(&self.h, l.rel),
                },
            },
        };
        self.note_read(l, s, cands.len());
        let mut out: Vec<(Subst, PremRef)> = Vec::new();
        let mut seen: HashSet<FactId> = HashSet::new();
        for f in cands {
            let fp = self.store.rec(f).persp;
            // A perspective VARIABLE does not range over the kernel's books.
            if persp.is_none() && is_kernel_ledger(&self.h, fp) {
                continue;
            }
            let fargs = self.store.args(f);
            let s3 = match persp {
                Some(_) => unify_all(&self.h, &l.args, fargs, s),
                None => match unify(&self.h, persp_t, Term::atom(fp), s) {
                    Some(s2) => unify_all(&self.h, &l.args, fargs, &s2),
                    None => None,
                },
            };
            let Some(s3) = s3 else { continue };
            if seen.insert(f) {
                out.push((s3, PremRef::Fact(f)));
            }
        }
        out
    }

    /// Matches for one positive premise: store facts plus demand unfolding.
    fn match_premise(
        &mut self,
        l: &Lit,
        s: &Subst,
        depth: usize,
        only: Option<&IdSet>,
    ) -> Result<Vec<(Subst, PremRef)>, Halt> {
        if l.temporal == Temporal::Init && self.store.tick != 0 {
            return Ok(Vec::new());
        }
        if let Some(src) = self.alias_lit(l) {
            return self.match_premise(&src, s, depth, only);
        }
        if let Some(ci) = self.vc.vclosure_for(l.rel) {
            // (news at a closure whose rows are facts too: the rows of those facts, not every row of the tree)
            if let Some(o) = only {
                let mut news: Vec<FactId> = o.iter().collect();
                news.sort_unstable();
                let mut out = Vec::new();
                for f in news {
                    let (fp, fargs) = (self.store.rec(f).persp, self.store.args(f).to_vec());
                    if let Some(s2) = unify(&self.h, l.persp, Term::atom(fp), s).and_then(|s2| unify_all(&self.h, &l.args, &fargs, &s2)) {
                        out.extend(self.vmatch(ci, l, &s2));
                    }
                }
                self.note_read(l, s, out.len());
                return Ok(out);
            }
            let out = self.vmatch(ci, l, s);
            self.note_read(l, s, out.len());
            return Ok(out);
        }
        let drs: Option<Vec<Rc<ERule>>> = self.demand.rules(l.rel).map(<[_]>::to_vec);
        // A CLOSED RELATION'S ANSWERS ARE ALL IN THE STORE at its fixpoint (its
        // rules fire bottom-up and its news refires every reader): read, not unfolded
        let closed = self.demand.of(l.rel).closed;
        let drs = drs.filter(|_| !closed || brk!("demand_recursion_unfolds" => true, "demand_closed_unfolds" => true; false));
        // A CALL MET AGAIN INSIDE ITS OWN UNFOLDING would unfold without end. It
        // reads the answers found so far, and the first call unfolds again until
        // they stop growing: the least fixpoint of a positive recursion. Met under
        // a negation opened inside the cycle, answers that may still grow decide
        // nothing: they are unknown past those found, and so is the call above.
        let keyed = if closed { brk!("demand_closed_unfolds" => true; false) } else { self.demand.of(l.rel).cyclic };
        let call = drs.as_ref().filter(|_| keyed).map(|_| self.anon_lit_key(l, s));
        let met = call.as_ref().and_then(|k| self.demand.calls.iter().position(|c| c.key == *k));
        let again = met.filter(|_| !closed && brk!("demand_cycle_unfolds" => false; true));
        let cut = again.is_some_and(|j| (self.demand.neg_level > self.demand.calls[j].neg && brk!("demand_neg_cycle_read" => false; true)) || brk!("demand_cycle_cut" => true; false));
        // the first call took the stored answers among its own: one met again reads them there
        let reread = again.is_some() && !cut && brk!("demand_again_rereads_store" => false; true);
        // A CALL OF AN OPEN STRONGLY CONNECTED SET, kept when it ended, reads its
        // answers so far: the set's passes unfold it again, not each call of it
        let member = if met.is_none() && !closed { call.as_deref().and_then(|k| self.scc_member(k)) } else { None };
        // A CALL A COMPLETE ONE COVERS reads its answers: they were all found over this store, in a firing
        // (a question notes the unknowns it reads, which a firing leaves to the holes it writes)
        let tabled = call.is_some() && met.is_none() && member.is_none() && only.is_none() && self.firing && !self.demand.asking && self.assume.is_none() && self.demand.of(l.rel).tabled && brk!("demand_done_off" => false; true);
        let served = if tabled { self.done_answers(l, s) } else { None };
        let out = if reread || member.is_some() || served.is_some() { Vec::new() } else { self.store_answers(l, s, only) };
        let mut open: Vec<(Subst, PremRef, String)> = Vec::new();
        let mut seen_keys: HashSet<String> = HashSet::new();
        if drs.is_some() {
            for (_, r) in out.iter() {
                if let Prem::Fact(f) = r.kind() {
                    seen_keys.insert(self.store.key(&self.h, f));
                }
            }
        }
        if let Some(j) = again {
            // every call above the one met again read answers that may still grow
            for c in self.demand.calls[j + 1..].iter_mut() {
                c.low = c.low.min(brk!("demand_done_reads_outer" => c.low; j));
            }
            if cut {
                self.demand_cycle(l, s);
            } else {
                let answers = self.demand.calls[j].read_answers();
                self.read_answers(l, s, answers, &mut seen_keys, &mut open)?;
            }
        }
        if let Some(i) = member {
            let low = self.demand.scc[i].as_ref().unwrap().call.low;
            // every call above the set's open call read answers that may still grow
            for c in self.demand.calls[low + 1..].iter_mut() {
                c.low = c.low.min(brk!("scc_member_reads_free" => c.low; low));
            }
            let answers = self.demand.scc[i].as_mut().unwrap().call.read_answers();
            self.read_answers(l, s, answers, &mut seen_keys, &mut open)?;
        }
        let drs = drs.filter(|_| served.is_none() && member.is_none());
        if let Some(answers) = served {
            self.read_answers(l, s, answers, &mut seen_keys, &mut open)?;
        }
        let drs = drs.filter(|_| met.is_none() || brk!("demand_cycle_unfolds" => !closed; false));
        if let Some(drs) = drs {
            self.unfold(l, s, depth, only, drs, call, tabled, &out, &mut seen_keys, &mut open)?;
        }
        Ok(self.in_key_order(out, open))
    }

    /// The matches in the total sort that makes candidate order unobservable (`seen`
    /// admits at most one match per key, so no two share a sort key).
    #[inline(never)]
    fn in_key_order(&mut self, mut out: Vec<(Subst, PremRef)>, open: Vec<(Subst, PremRef, String)>) -> Vec<(Subst, PremRef)> {
        if self.store.unordered && self.firing {
            out.extend(open.into_iter().map(|(s, r, _)| (s, r)));
            return out;
        }
        if open.is_empty() {
            let fact = |r: &PremRef| match r.kind() {
                Prem::Fact(f) => f,
                _ => unreachable!(),
            };
            out.sort_by(|a, b| self.store.cmp_key(&self.h, fact(&a.1), fact(&b.1)));
            return out;
        }
        let mut keyed: Vec<(String, Subst, PremRef)> = out
            .into_iter()
            .map(|(s, r)| {
                let k = match r.kind() {
                    Prem::Fact(f) => self.store.key(&self.h, f),
                    _ => unreachable!(),
                };
                (k, s, r)
            })
            .collect();
        for (s, r, k) in open {
            keyed.push((k, s, r));
        }
        keyed.sort_by(|a, b| cmp_js(&a.0, &b.0));
        keyed.into_iter().map(|(_, s, r)| (s, r)).collect()
    }

    /// A CALL UNFOLDED: its rules solved, pass after pass while what they read grows,
    /// then the call popped. Every frame here is held through each call below it, so
    /// the work is in helpers that are not inlined: 512 calls deep must fit a 2 MB
    /// thread (rvsc ch600).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn unfold(&mut self, l: &Lit, s: &Subst, depth: usize, only: Option<&IdSet>, drs: Vec<Rc<ERule>>, call: Option<String>, tabled: bool, out: &[(Subst, PremRef)], seen_keys: &mut HashSet<String>, open: &mut Vec<(Subst, PremRef, String)>) -> Result<(), Halt> {
        let mut u = self.open_unfold(l, s, only, call, out);
        let r = self.unfold_passes(&mut u, l, s, depth, &drs, seen_keys, open);
        self.close_unfold(u, r.is_ok(), tabled, drs, depth);
        r
    }

    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn unfold_passes(&mut self, u: &mut Unfolding, l: &Lit, s: &Subst, depth: usize, drs: &[Rc<ERule>], seen_keys: &mut HashSet<String>, open: &mut Vec<(Subst, PremRef, String)>) -> Result<(), Halt> {
        loop {
            u.pass += 1;
            let mut grew = self.pass_begin(u)?;
            for dr in drs {
                let sols = match &u.lr {
                    Some(lr) => self.solve_demand_rule(dr, lr, &Vec::new(), depth)?,
                    None => self.solve_demand_rule(dr, l, s, depth)?,
                };
                if self.take_answers(u, l, s, sols, dr.id, seen_keys, open)? {
                    grew = true;
                }
            }
            if !u.pushed || !self.pass_end(u, grew) {
                return Ok(());
            }
        }
    }

    /// The call pushed with the stored answers among its own, and the state of its
    /// unfolding. A KEPT CALL IS SOLVED AS ITS ARGUMENTS RESOLVE, and each answer
    /// matched back to the caller (`lr`): no solution carries the bindings of every
    /// call around it.
    #[inline(never)]
    fn open_unfold(&mut self, l: &Lit, s: &Subst, only: Option<&IdSet>, call: Option<String>, out: &[(Subst, PremRef)]) -> Unfolding {
        let p = self.demand.calls.len();
        let scc_from = self.demand.scc.len();
        let mut u = Unfolding { pushed: call.is_some(), p, scc_from, lr: None, pass: 0, scc: false, full: false, old: false, marks: Vec::new() };
        let Some(key) = call else { return u };
        let linear = self.demand.of(l.rel).linear && brk!("demand_naive_passes" => false; true);
        let marks = self.unknown_marks();
        let mut c = DemandCall { key, neg: self.demand.neg_level, linear, low: p, marks, seen: usize::MAX, ..Default::default() };
        let stored = if only.is_some() { self.store_answers(l, s, None) } else { out.to_vec() };
        for (_, r) in stored.iter() {
            if let Prem::Fact(f) = r.kind() {
                c.keys.insert(self.store.key(&self.h, f));
                c.answers.push((self.store.args(f).to_vec(), *r));
            }
        }
        c.began = c.answers.len();
        self.demand.calls.push(c);
        self.demand.unfolded += 1;
        u.lr = Some(self.resolved_lit(l, s));
        u
    }

    /// A pass begun: the windows moved, and in a pass of its set (`scc`) each call kept
    /// unfolded again, the deepest first, reading what the set found since the pass
    /// before began. Whether one grew. `full`: the set it read was dropped, so this
    /// pass reads every answer.
    #[inline(never)]
    fn pass_begin(&mut self, u: &mut Unfolding) -> Result<bool, Halt> {
        if !u.pushed {
            return Ok(false);
        }
        if u.pass > 1 {
            let c = self.demand.calls.last_mut().unwrap();
            c.read = false;
            c.from = if u.full { 0 } else if u.scc { c.window() } else { brk!("demand_window_late" => c.answers.len(); c.began) };
            c.began = c.answers.len();
            c.seen = usize::MAX;
            u.full = false;
        }
        u.marks = if u.scc { self.unknown_marks() } else { Vec::new() };
        if !u.scc {
            return Ok(false);
        }
        let units: Vec<usize> = (u.scc_from..self.demand.scc.len()).filter(|i| self.demand.scc[*i].is_some()).collect();
        for &i in &units {
            let c = &mut self.demand.scc[i].as_mut().unwrap().call;
            c.read = false;
            c.from = c.window();
            c.began = c.answers.len();
            c.seen = usize::MAX;
        }
        let mut grew = false;
        for i in units {
            // a call kept again in this pass took the place of this one
            if self.demand.scc[i].is_none() && brk!("scc_unit_gone" => false; true) {
                continue;
            }
            if self.solve_unit(i, u.p + 1)? {
                grew = true;
            }
        }
        Ok(grew)
    }

    /// The answers a rule gave, each matched back to the caller, kept for the call if
    /// it has one, and a match if new or found in the first pass. Whether the call's
    /// answers grew.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn take_answers(&mut self, u: &Unfolding, l: &Lit, s: &Subst, sols: Vec<(Subst, PremRef)>, rid: Sym, seen_keys: &mut HashSet<String>, open: &mut Vec<(Subst, PremRef, String)>) -> Result<bool, Halt> {
        let mut grew = false;
        for (ms, mref) in sols {
            let ms = match &u.lr {
                Some(lr) => match self.rebind(l, lr, &ms, s) {
                    Some(ms) => ms,
                    None => continue,
                },
                None => ms,
            };
            let dk = match mref.kind() {
                Prem::Fact(f) => self.store.key(&self.h, f),
                _ => self.lit_key(l, &ms),
            };
            let new = !u.pushed || self.keep_answer(l, &ms, mref, &dk, rid)?;
            grew |= u.pushed && new;
            if (new || u.pass == 1) && seen_keys.insert(dk.clone()) {
                open.push((ms, mref, dk));
            }
        }
        Ok(grew)
    }

    /// A pass ended: whether another follows. In a pass of its set, while one grew;
    /// after the first, it iterates its set (the calls kept under it, none read since
    /// an unknown), leaves itself to a lower call's set, or goes ONE BY ONE as before
    /// (`old`); one by one, while it was read and grew. Falling back, what the set
    /// kept is dropped and the next pass reads every answer.
    #[inline(never)]
    fn pass_end(&mut self, u: &mut Unfolding, grew: bool) -> bool {
        let now = self.unknown_marks();
        let c = self.demand.calls.last().unwrap();
        let (low, read, quiet) = (c.low, c.read, c.marks == now);
        let p = u.p;
        let units = self.demand.scc[u.scc_from..].iter().any(|m| m.is_some());
        let fall_back = if u.scc {
            if low < p {
                // a call new in this pass read below it: its set is a lower call's
                if quiet {
                    return false;
                }
                true
            } else if now != u.marks {
                // an unknown met in a pass reaches the calls that read it only unfolded
                true
            } else {
                return grew && brk!("demand_fixpoint_once" => false; true);
            }
        } else if u.pass == 1 && !u.old {
            if low < p && quiet && self.demand.scc_keeps(low, &now) && brk!("scc_off" => false; true) {
                // the lower call's set unfolds it again in its passes
                return false;
            }
            if low == p && units && self.demand.demand_old == 0 && self.demand.scc[u.scc_from..].iter().flatten().all(|m| m.at == now) && brk!("scc_off" => false; true) {
                u.scc = true;
                return true;
            }
            u.old = true;
            self.demand.demand_old += 1;
            // what it kept is dropped; read and grown, it goes on as before, its next
            // pass reading every answer found since this one began
            if units {
                self.scc_drop(u.scc_from);
            }
            false
        } else {
            false
        };
        if fall_back {
            self.scc_drop(u.scc_from);
            if !u.old {
                u.old = true;
                self.demand.demand_old += 1;
            }
            u.scc = false;
            u.full = true;
            return true;
        }
        read && grew && brk!("demand_fixpoint_once" => false; true)
    }

    /// The call popped: kept for a lower call's set, tabled with its set, or dropped
    /// with its set and the rows they held.
    #[inline(never)]
    fn close_unfold(&mut self, u: Unfolding, ok: bool, tabled: bool, drs: Vec<Rc<ERule>>, depth: usize) {
        if u.old {
            self.demand.demand_old -= 1;
        }
        if !u.pushed {
            return;
        }
        let (p, scc_from) = (u.p, u.scc_from);
        let mut c = self.demand.calls.pop().unwrap();
        let now = self.unknown_marks();
        let quiet = c.marks == now;
        if ok && c.low < p && quiet && self.demand.scc_keeps(c.low, &now) && brk!("scc_off" => false; true) {
            // A CALL OF A LOWER CALL'S SET is kept with its answers, and so are those kept under it
            for m in self.demand.scc[scc_from..].iter_mut().flatten() {
                if m.call.low >= p {
                    m.call.low = c.low;
                }
            }
            // the call that made it read every answer it found
            c.seen = c.seen.min(c.answers.len());
            self.scc_keep(c, u.lr.unwrap(), drs, depth, now);
        } else if ok && tabled && c.low >= p && quiet {
            // UNFOLDED TO ITS END: it read no call below it, met no unknown, and the store stood;
            // the calls of its set are complete with it
            self.table_call(c.key, c.answers, c.rows);
            let units: Vec<SccMember> = self.demand.scc.drain(scc_from..).flatten().collect();
            for m in units {
                self.demand.scc_at.remove(&m.call.key);
                if self.demand.of(m.lit.rel).tabled {
                    self.table_call(m.call.key, m.call.answers, m.call.rows);
                } else {
                    self.give_rows(m.call.rows);
                }
            }
        } else {
            // AN ENDED CALL'S OPEN ANSWERS ARE DROPPED, and the rows they held with them, its set's too
            self.give_rows(brk!("demand_rows_kept" => 0; c.rows));
            self.scc_drop(scc_from);
        }
    }

    /// Top-down unfolding of a moded rule at a call site.
    fn solve_demand_rule(
        &mut self,
        r: &Rc<ERule>,
        call: &Lit,
        s: &Subst,
        depth: usize,
    ) -> Result<Vec<(Subst, PremRef)>, Halt> {
        self.bump_steps()?;
        if depth > MAX_DEPTH {
            self.wall.spent.set(Some(("depth", depth as i64, MAX_DEPTH as i64)));
            return Err(Halt::Budget("budget_exhausted", None));
        }
        let rn = self.rename_clause(&r.clause);
        let head = rn.head.clone();
        if head.rel != call.rel || head.args.len() != call.args.len() {
            return Ok(Vec::new());
        }
        let cp = walk(&self.h, call.persp, s);
        let Some(s2) = unify(&self.h, head.persp, cp, s) else {
            return Ok(Vec::new());
        };
        let Some(s3) = unify_all(&self.h, &head.args, &call.args, &s2) else {
            return Ok(Vec::new());
        };
        self.demand.heads.push(head.clone());
        self.demand.rule_ids.push(r.id);
        let sols = self.solve_body(&rn.body, s3, depth + 1, None, Some(r.id));
        self.demand.rule_ids.pop();
        self.demand.heads.pop();
        self.demand_answers(r, call, &head, sols?)
    }

    /// What a rule unfolded at a call concluded, as answers of the call: apart and not inlined, so the frame each
    /// call answered on demand holds through the calls below it stays small.
    #[inline(never)]
    fn demand_answers(&mut self, r: &Rc<ERule>, call: &Lit, head: &Lit, sols: Vec<Sol>) -> Result<Vec<(Subst, PremRef)>, Halt> {
        let mut out = Vec::new();
        for sol in sols {
            let persp = walk(&self.h, head.persp, &sol.s);
            let args: Vec<Term> = head
                .args
                .iter()
                .map(|a| resolve(&mut self.h, *a, &sol.s))
                .collect();
            if persp.is_atom() && args.iter().all(|a| self.h.is_ground(*a)) {
                let p = persp.as_atom().unwrap();
                // A QUESTION LEAVES THE WORLD AS IT FOUND IT: what it finds is held for
                // the question (a why renders it) and taken out after (`forget_asked`)
                if self.demand.asking && !self.firing && brk!("asked_answers_kept" => false; true) {
                    let version = self.store.version;
                    let (id, is_new) = self.store.put(&self.h, call.rel, p, &args, F_TICK);
                    self.store.version = version;
                    if is_new {
                        let tick = self.store.tick;
                        self.store.support(id, Witness { rule: r.id, tick, prems: sol.prems.clone() });
                        self.demand.asked_made.push(id);
                    }
                    out.push((sol.s, PremRef::Fact(id)));
                    continue;
                }
                // an answer unfolded at a call is one a complete call already holds: no table goes stale
                let version = self.store.version;
                let (id, is_new) = self.store.put(&self.h, call.rel, p, &args, F_TICK);
                self.store.version = brk!("demand_put_moves_tables" => self.store.version; version);
                let tick = self.store.tick;
                let new_firing = self.store.support(
                    id,
                    Witness {
                        rule: r.id,
                        tick,
                        prems: sol.prems.clone(),
                    },
                );
                if new_firing {
                    self.charge_row(Some(r.id), true)?;
                    if self.defers(call.rel) {
                        self.prov.defer_derived_by(&self.store, id, r.id);
                    } else if !self.prov.no_provenance {
                        let ft = fact_term(&mut self.h, &self.v, call.rel, p, &args);
                        let rid = Term::atom(r.id);
                        let db_args = [ft, rid, Term::int(tick as i64)];
                        self.store.add(
                            &self.h,
                            self.v.derived_by,
                            self.v.kernel_persp,
                            &db_args,
                            0,
                        );
                    }
                }
                if is_new {
                    self.cur_front.note(call.rel, id);
                }
                out.push((sol.s, PremRef::Fact(id)));
            } else {
                let k = format!("open {}", self.lit_key(call, &sol.s));
                let sy = self.h.key(&k);
                out.push((sol.s, PremRef::Bi(sy)));
            }
        }
        Ok(out)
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

    fn unify_written_head(&mut self, r: &ERule, lit: &Lit) -> (Clause, Option<Subst>) {
        let written = self.alias_orig.get(&r.id).cloned();
        let rn = self.rename_clause(written.as_ref().unwrap_or(&r.clause));
        let mut s = self.eval_builtin(self.v.op_eq, rn.head.persp, lit.persp, &Subst::default(), None);
        for i in 0..rn.head.args.len().min(lit.args.len()) {
            let Some(cur) = s.take() else { break };
            s = self.eval_builtin(self.v.op_eq, rn.head.args[i], lit.args[i], &cur, None);
        }
        let s0 = s.filter(|_| rn.head.args.len() == lit.args.len());
        (rn, s0)
    }

    fn rename_clause(&mut self, c: &Clause) -> Clause {
        let n = self.rename_counter;
        self.rename_counter += 1;
        let mut c2 = c.clone();
        rename_lit(&mut self.h, &mut c2.head, n);
        rename_body(&mut self.h, &mut c2.body, n);
        c2
    }

    /// `not p`. Two-valued by default; against the round's frozen assumption
    /// under the alternation.
    fn neg_holds(&mut self, l: &Lit, s: &Subst, depth: usize) -> Result<bool, Halt> {
        if self.assume.is_none() {
            // An existence question. When the relation is not demand-backed,
            // `matchPremise` has no side effect and no order that matters, so
            // the answer is the same and nothing is built to throw away.
            if !self.demand.on(l.rel) {
                return self.match_exists(l, s);
            }
            return Ok(self.match_premise(l, s, depth, None)?.is_empty());
        }
        // An Rc, not a copy: the assumption holds one boxed key per fact and
        // cloning it per negated premise was 3.4 s of examples/rip.
        let asm = self.assume.clone().unwrap();
        if l.temporal == Temporal::Init && self.store.tick != 0 {
            return Ok(true);
        }
        let persp_t = walk(&self.h, l.persp, s);
        let empty = Vec::new();
        let recs = asm.by_rel.get(&l.rel).unwrap_or(&empty);
        for f in recs {
            let fr = self.store.rec(*f);
            let (fp, flen) = (fr.persp, self.store.arity(*f));
            if flen != l.args.len() {
                continue;
            }
            if !persp_t.is_atom() && is_kernel_ledger(&self.h, fp) {
                continue;
            }
            let s2 = if persp_t.is_atom() {
                if persp_t.as_atom() == Some(fp) {
                    Some(s.clone())
                } else {
                    None
                }
            } else {
                unify(&self.h, persp_t, Term::atom(fp), s)
            };
            let Some(s2) = s2 else { continue };
            let fargs = self.store.args(*f).to_vec();
            if unify_all(&self.h, &l.args, &fargs, &s2).is_some() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn match_exists(&mut self, l: &Lit, s: &Subst) -> Result<bool, Halt> {
        if l.temporal == Temporal::Init && self.store.tick != 0 {
            return Ok(true);
        }
        if let Some(src) = self.alias_lit(l) {
            return self.match_exists(&src, s);
        }
        if let Some(ci) = self.vc.vclosure_for(l.rel) {
            let found = self.vexists(ci, l, s);
            return Ok(brk!("vclosure_neg_inverted" => found; !found));
        }
        let persp_t = walk(&self.h, l.persp, s);
        let persp = persp_t.as_atom();
        let cands = match self.index_probe(l, s, persp, usize::MAX) {
            Some(c) => c,
            None => match persp {
                Some(p) => self.store.rel_persp(&self.h, l.rel, p),
                None => self.store.rel_all(&self.h, l.rel),
            },
        };
        for f in cands {
            let fp = self.store.rec(f).persp;
            if persp.is_none() && is_kernel_ledger(&self.h, fp) {
                continue;
            }
            let s2 = match persp {
                Some(_) => Some(s.clone()),
                None => unify(&self.h, persp_t, Term::atom(fp), s),
            };
            let Some(s2) = s2 else { continue };
            let fargs = self.store.args(f).to_vec();
            if unify_all(&self.h, &l.args, &fargs, &s2).is_some() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // ------------------------------------------------------------ builtins

    fn eval_builtin(
        &mut self,
        op: Sym,
        l: Term,
        r: Term,
        s: &Subst,
        rule_id: Option<Sym>,
    ) -> Option<Subst> {
        let v = &self.v;
        if op == v.op_eq {
            return unify(&self.h, l, r, s);
        }
        if op == v.op_ne {
            let lt = resolve(&mut self.h, l, s);
            let rt = resolve(&mut self.h, r, s);
            if !self.h.is_ground(lt) || !self.h.is_ground(rt) {
                return None;
            }
            // Terms are hash-consed, so equal canonical renderings are one term.
            return if lt != rt { Some(s.clone()) } else { None };
        }
        if op == v.op_is {
            let mut fail = 0u8;
            if let Some(iv) = self.eval_iv(r, s, &mut fail) {
                return match iv {
                    Some(t) => unify(&self.h, l, t, s),
                    None => {
                        self.builtin_failed(rule_id, fail);
                        None
                    }
                };
            }
            let rv = match eval_str_op(&mut self.h, r, s, &mut fail) {
                StrOp::NotOne => eval_arith(&mut self.h, r, s, &mut fail).map(Term::int),
                StrOp::Refused => None,
                StrOp::Value(t) => Some(t),
            };
            let Some(rv) = rv else {
                self.builtin_failed(rule_id, fail);
                return None;
            };
            return unify(&self.h, l, rv, s);
        }
        if op == v.op_in || op == v.op_subset {
            let (lt, rt) = (resolve(&mut self.h, l, s), resolve(&mut self.h, r, s));
            if !self.h.is_ground(lt) || !self.h.is_ground(rt) {
                return None;
            }
            let held = if op == self.v.op_in { self.join_member(lt, rt) } else { self.join_subset(lt, rt) };
            return match held {
                Some(true) => Some(s.clone()),
                Some(false) => None,
                None => {
                    self.builtin_failed(rule_id, SET_TYPE);
                    None
                }
            };
        }
        let mut fail = 0u8;
        let side = |h: &mut Heap, t: Term, fail: &mut u8| -> Option<i64> {
            *fail = ARITH_UNBOUND;
            match eval_str_op(h, t, s, fail) {
                StrOp::NotOne => eval_arith(h, t, s, fail),
                StrOp::Refused => None,
                StrOp::Value(x) => match x.kind() {
                    TermK::Int(n) => Some(n),
                    _ => {
                        *fail = STR_TYPE;
                        None
                    }
                },
            }
        };
        let lv = side(&mut self.h, l, &mut fail);
        let Some(lv) = lv else {
            self.builtin_failed(rule_id, fail);
            return None;
        };
        let rv = side(&mut self.h, r, &mut fail);
        let Some(rv) = rv else {
            self.builtin_failed(rule_id, fail);
            return None;
        };
        let v = &self.v;
        let ok = if op == v.op_lt {
            lv < rv
        } else if op == v.op_le {
            lv <= rv
        } else if op == v.op_gt {
            lv > rv
        } else if op == v.op_ge {
            lv >= rv
        } else {
            false
        };
        if ok {
            Some(s.clone())
        } else {
            None
        }
    }

    /// EVERY SOLUTION OF A BUILTIN: one or none, but for `E in S` with E not
    /// ground, which is one per element of S that E matches — a set's
    /// elements in their canonical order, a bitset's bits from 0, an
    /// interval's integers from its low end, each of those a step charged
    /// against the budget, so a wide interval meets the wall and never a
    /// silent cap. A value of S that is no set, interval or bitset is
    /// `set_type_error`, a fault.
    fn eval_builtins(&mut self, op: Sym, l: Term, r: Term, s: &Subst, rule_id: Option<Sym>) -> Result<Vec<Subst>, Halt> {
        if op != self.v.op_in {
            return Ok(self.eval_builtin(op, l, r, s, rule_id).into_iter().collect());
        }
        let (lt, rt) = (resolve(&mut self.h, l, s), resolve(&mut self.h, r, s));
        if !self.h.is_ground(rt) {
            return Ok(Vec::new());
        }
        if self.h.is_ground(lt) {
            return Ok(self.eval_builtin(op, l, r, s, rule_id).into_iter().collect());
        }
        let mut out = Vec::new();
        match self.join_read(rt) {
            Some((AggOp::Union, sv)) => {
                let xs = set_elems(&self.h, &self.v, sv).ok_or_else(|| off_carrier(AggOp::Union))?.to_vec();
                for x in xs {
                    out.extend(unify(&self.h, lt, x, s));
                }
            }
            Some((AggOp::Hull, sv)) => {
                let (lo, hi) = iv_bounds(&self.h, &self.v, sv).ok_or_else(|| off_carrier(AggOp::Hull))?;
                // an infinite end has no last member to enumerate to
                if brk!("in_iv_unbounded_walked" => false; lo == NINF || hi == PINF) {
                    self.builtin_failed(rule_id, UNBOUNDED);
                    return Ok(out);
                }
                for n in lo..=brk!("in_iv_open_high" => hi - 1; hi) {
                    brk!("in_iv_uncharged" => (); self.bump_steps()?);
                    out.extend(unify(&self.h, lt, Term::int(n), s));
                }
            }
            Some((_, sv)) => {
                let n = sv.as_int().ok_or_else(|| off_carrier(AggOp::BitOr))?;
                for b in 0..60 {
                    if n >> b & 1 == 1 {
                        out.extend(unify(&self.h, lt, Term::int(b), s));
                    }
                }
            }
            None => self.builtin_failed(rule_id, SET_TYPE),
        }
        Ok(out)
    }

    /// AN INTERVAL FUNCTION on the right of `is` (`ivadd`, `ivsub`, `ivmul`,
    /// `ivmeet`; `IvFn`): None when the term is none, else its value, or
    /// None inside with `fail` set — `ARITH_UNBOUND` for an operand not yet
    /// bound, `ARITH_TYPE` for one that is no interval or integer (or a
    /// multiplier that is no integer), `ARITH_OVERFLOW` for a finite end past
    /// the term range, and nothing at all for an empty meet, which is no
    /// value and no fault.
    fn eval_iv(&mut self, r: Term, s: &Subst, fail: &mut u8) -> Option<Option<Term>> {
        let t = walk(&self.h, r, s);
        let TermK::Func(i) = t.kind() else { return None };
        let f = IvFn::from_name(self.h.name(self.h.fname(i)))?;
        let args = self.h.fargs(i).to_vec();
        if args.len() != 2 {
            *fail = ARITH_TYPE;
            return Some(None);
        }
        let mut ends = Vec::with_capacity(2);
        for a in args {
            let a = resolve(&mut self.h, a, s);
            if !self.h.is_ground(a) {
                *fail = ARITH_UNBOUND;
                return Some(None);
            }
            let e = match a.kind() {
                TermK::Int(n) => Some((n, n)),
                _ => iv_bounds(&self.h, &self.v, a).filter(|(lo, hi)| brk!("iv_operand_unchecked" => { let _ = (lo, hi); true }; lo <= hi)),
            };
            let Some(e) = e else {
                *fail = ARITH_TYPE;
                return Some(None);
            };
            ends.push(e);
        }
        match f.apply(ends[0], ends[1]) {
            Ok(Some((lo, hi))) => Some(Some(mk_iv(&mut self.h, &self.v, lo, hi))),
            Ok(None) => {
                *fail = ARITH_UNBOUND;
                Some(None)
            }
            Err(IvFault::Type) => {
                *fail = ARITH_TYPE;
                Some(None)
            }
            Err(IvFault::Overflow) => {
                *fail = brk!("iv_overflow_typed" => ARITH_TYPE; ARITH_OVERFLOW);
                Some(None)
            }
        }
    }

    /// What the right side of `in` or `subset` reads: the term as the
    /// canonical value of the carrier its shape names, or None when it is no
    /// value of any -- `set_type_error`. The same test a contribution passes
    /// (`join_canon`), so `iv(5, 1)`, a negative bitset and an empty or open
    /// set are refused here as they are refused as values.
    fn join_read(&mut self, t: Term) -> Option<(AggOp, Term)> {
        let op = AggOp::join_carrier_of(&self.h, &self.v, t)?;
        let c = brk!("join_read_unchecked" => Ok(t); self.lat.join_canon_of(&mut self.h, &self.v, op, t)).ok()?;
        Some((op, c))
    }

    /// `E in S` over ground terms: E an element of the set S, an integer
    /// inside the interval S, a bit set in the bitset S. None when S is no
    /// value of a join carrier.
    fn join_member(&mut self, e: Term, s: Term) -> Option<bool> {
        let (op, sv) = self.join_read(s)?;
        Some(match op {
            AggOp::Union => {
                let xs = set_elems(&self.h, &self.v, sv)?;
                brk!("in_first_only" => xs.first() == Some(&e); set_contains(&self.h, &mut self.lat.pass.join_keys, xs, e))
            }
            AggOp::Hull => {
                let (lo, hi) = iv_bounds(&self.h, &self.v, sv)?;
                e.as_int().is_some_and(|n| lo <= n && n <= hi)
            }
            _ => {
                let bits = sv.as_int()?;
                e.as_int().is_some_and(|b| (0..60).contains(&b) && bits >> b & 1 == 1)
            }
        })
    }

    /// `A subset S` over ground terms of one carrier: `A ⊑ S` in that
    /// carrier's order. None when S is no value, when A is no value, or when
    /// the two are of different carriers -- each `set_type_error`.
    fn join_subset(&mut self, a: Term, s: Term) -> Option<bool> {
        let (op, sv) = self.join_read(s)?;
        let (aop, av) = self.join_read(a)?;
        if aop != op {
            return None;
        }
        if op == AggOp::Hull && brk!("subset_iv_low_only" => true; false) {
            let ((l1, _), (l2, _)) = (iv_bounds(&self.h, &self.v, av)?, iv_bounds(&self.h, &self.v, sv)?);
            return Some(l2 <= l1);
        }
        op.join_leq(&self.h, &self.v, av, sv).ok()
    }

    /// A builtin that failed for an error, not for falsity: noted as the
    /// fault, and a hole on the rule when there is one to name.
    fn builtin_failed(&mut self, rule_id: Option<Sym>, fail: u8) {
        if fail == ARITH_UNBOUND {
            return;
        }
        let reason = hole_reason_of(&self.v, fail);
        self.fault.get_or_insert(reason);
        self.fault_count += 1;
        self.last_fault = Some(reason);
        self.shrug.last_fault_rule = rule_id;
        if let Some(rid) = rule_id {
            // a rule a lattice decides writes its hole when the lattice
            // closes, if the failed derivation still stands (`lattice_fault`)
            if brk!("lattice_rule_hole_early" => false; self.firing && self.rules.iter().any(|r| r.id == rid && r.lat_close.is_some())) {
                return;
            }
            self.arith_hole(rid, reason);
        }
    }

    fn arith_hole(&mut self, rule_id: Sym, reason: Sym) {
        // A QUESTION LEAVES THE WORLD AS IT FOUND IT: a wall or a fault it meets is its own, named by its hole
        if self.demand.asking && !self.firing && brk!("question_writes_holes" => false; true) {
            return;
        }
        let marker = self.rule_marker(rule_id);
        self.cell_hole(marker, reason);
    }

    // ----------------------------------------------- the alternating fixpoint

    fn assumption_of(&self) -> Assumption {
        let mut a = Assumption::default();
        for id in self.store.all_facts() {
            let r = self.store.rec(id);
            a.recs.insert(self.fkey_of(id), id);
            a.by_rel.entry(r.rel).or_default().push(id);
        }
        a
    }

    fn round_rules(&self) -> Vec<Rc<ERule>> {
        self.rules
            .iter()
            .filter(|r| r.safe && r.clause.head.rel != self.v.stratum && !self.store.kept_layer.contains(&r.clause.head.rel) && self.stage_fires(r))
            .filter(|r| !(self.wfs.skip_cone && self.unknown_cone.contains(&r.clause.head.rel)))
            .cloned()
            .collect()
    }

    /// What an evaluation knows of the cells it sealed: gone with the
    /// derived layer, which `clear_derived` drops with the cells it frees.
    /// A threshold a full pass keeps (`Eval::finished_layer`) is reached where its cells stand.
    fn forget_cells(&mut self) {
        self.memo = DerivedMemo::default();
        if self.store.kept_rules.is_empty() {
            return;
        }
        for c in self.store.live_cells() {
            let r = self.store.cell(c);
            let CellOwner::Body { rule, at } = r.owner;
            if r.op == AggOp::AtLeast && self.store.kept_rules.contains(&rule) {
                self.memo.thr_cells.insert((rule, at, r.key.clone()), c);
            }
        }
    }

    fn wfs_round(&mut self, assume: Rc<Assumption>) -> Result<(), Halt> {
        self.assume = Some(assume);
        self.clear_derived();
        self.wfs.refix_unknowns(&self.h, &mut self.store, &self.v);
        self.forget_cells();
        self.rows = 0;
        self.demand.done.clear();
        self.demand.done_rows = 0;
        self.active.clear();
        self.staged.clear();
        self.staged_alts.clear();
        let rs = self.round_rules();
        self.activate(&rs)
    }

    /// WHAT A HOLE LEAVES OUT, UNDER THE ALTERNATING FIXPOINT, is a shrug:
    /// carried through the model a round just derived (negations judged
    /// against `assume`, the round's), and through each negation the round
    /// could not decide for it, it grows with the alternation and is never
    /// withdrawn by it, so a negation over it is neither true nor undefined
    /// in any round after (docs/aggregates.md, "Shrugs, as built").
    fn wfs_unknowns(&mut self, assume: Rc<Assumption>) -> Result<(), Halt> {
        let seeds: Vec<Unknown> =
            std::mem::take(&mut self.lat.pass.plain_pending).into_iter().map(|(u, _)| u).filter(|u| !self.unknown_holds(u)).collect();
        if seeds.is_empty() && self.lat.carry.undecided.is_empty() {
            return Ok(());
        }
        for u in &seeds {
            self.lat.carry.plain.insert(u.clone());
        }
        let before = self.assume.replace(assume);
        let r = self.poison_with(seeds, &[], &[], false);
        self.assume = before;
        self.lat.carry.undecided.clear();
        r
    }

    /// A fresh carry for an alternation: nothing noted, every rule closed.
    fn wfs_carry_reset(&mut self) {
        self.lat.carry = UnknownCarry { plain_closed: self.rules.iter().filter(|r| r.safe).map(|r| r.id).collect(), ..Default::default() };
    }

    fn run_well_founded(&mut self) -> Result<(), Halt> {
        if let Some(refusal) = self.wfs_refusal() {
            return Err(refusal);
        }
        // a rule reading no derived relation writes the table as data (boot.rofl's own ranks), and is not computing it
        let concluded: HashSet<Sym> = self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next).map(|r| r.clause.head.rel).collect();
        if self.rules.iter().any(|r| {
            r.clause.head.rel == self.v.stratum
                && r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| concluded.contains(&l.rel))
        }) {
            self.diag_once("stratum/2 is not computed under well_founded semantics".to_string());
        }
        let ut = Term::atom(self.v.unknown);
        if self
            .store
            .add(&self.h, self.v.edb, self.v.main, &[ut], F_BASE)
        {
            self.rows += 1;
        }
        // WHAT READS `unknown` IS A LEVEL ABOVE THE REST (docs/aggregates.md,
        // "Shrugs, as built"): the alternation runs first without it, its
        // undefined atoms are written, and it runs again with them fixed, so a
        // negation of `unknown` is judged where its rows exist
        // (f_a_negation_of_unknown_was_judged_before_unknown_was_written).
        let two_levels = !self.unknown_cone.is_empty() && brk!("shrug_wfs_one_level" => false; true);
        self.wfs.skip_cone = two_levels;
        self.wfs.fixed.clear();
        let (g1, w1, m1) = self.alternate(None)?;
        let mut gap = self.wfs_gap(&g1, &m1);
        let mut wits = w1;
        if two_levels {
            self.wfs_upper_level(&mut gap, &mut wits, m1)?;
        }
        self.write_undefined_rows(&gap, &wits)
    }

    /// Why the program is not evaluated under well_founded semantics, if it is not.
    fn wfs_refusal(&self) -> Option<Halt> {
        // NO CELL UNDER THE ALTERNATING FIXPOINT (docs/aggregates.md, "Well-
        // founded worlds and ticks, as built"). Every round re-derives under an
        // assumption, so a cell sealed or improved in one counts facts that may
        // not hold, and an undefined member leaves the value an interval. The
        // well-founded world is evaluated below and its true and unknown rows
        // fed to a stratified world that aggregates them (`Session::feed_below`).
        const COMPOSE: &str = "evaluate the well-founded world below and feed its true and unknown rows \
                               to a stratified world that aggregates them (rofl load --below)";
        let cell_refusal = |what: String, reason: &str| Some(Halt::reject(format!("{what} is not evaluated under well_founded semantics: {reason}; {COMPOSE}")));
        if let Some((p, (_, alg))) = brk!("wfs_admits_tag" => None; self.lat.tags().min_by(|a, b| cmp_js(self.h.name(a.0), self.h.name(b.0)))) {
            return cell_refusal(
                format!("tag {} ({})", self.h.name(p), alg.name()),
                "a tag is a cell, and a cell merged under an assumption holds a value no model may have",
            );
        }
        if let Some(p) = self.lat.subs().map(|(p, _)| p).filter(|_| brk!("wfs_admits_subsumption" => false; true)).min_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b))) {
            return cell_refusal(
                format!("subsumption {}", self.h.name(p)),
                "a value dominated under an assumption is dropped for a fact no model may have",
            );
        }
        if let Some(p) = brk!("wfs_admits_lattice" => None; self.lat.cell_rels().filter(|p| self.lat.algebra(*p).sub.is_none()).min_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)))) {
            return cell_refusal(
                format!("lattice {}", self.h.name(p)),
                "a cell improved under an assumption holds a value no model may have",
            );
        }
        let admitted = |op: AggOp| match op {
            AggOp::AtLeast => brk!("wfs_admits_threshold" => true; false),
            _ => brk!("wfs_admits_body_aggregate" => true; false),
        };
        let found = self.rules.iter().find_map(|r| {
            r.clause.body.iter().find_map(|b| match b {
                BodyElem::Agg(a) if !admitted(a.op) => Some((r.id, a.op)),
                _ => None,
            })
        });
        if let Some((rid, op)) = found {
            return Some(Halt::reject(format!("{} is not evaluated under well_founded semantics (rule {}): a cell sealed \
                     under an assumption counts facts that may not hold; {COMPOSE}",
                    op.name(),
                    self.h.name(rid)
                )));
        }
        if !self.demand.rels.is_empty() {
            let names: Vec<&str> = self.demand.rels.iter().map(|(r, _)| self.h.name(*r)).collect();
            return Some(Halt::reject(format!("the alternating fixpoint cannot assume a demand-backed relation ({})", names.join(", "))));
        }
        None
    }

    /// The upper level of a program that reads `unknown`: the alternation run again with the lower level's undefined
    /// atoms fixed, its new undefined atoms and their witnesses added to `gap` and `wits`.
    fn wfs_upper_level(&mut self, gap: &mut Vec<(String, FKey, FactId)>, wits: &mut HashMap<FKey, Witness>, m1: Rc<Assumption>) -> Result<(), Halt> {
        for (_, k, id) in gap.iter() {
            let args = self.store.args(*id).to_vec();
            let at = atom_term(&mut self.h, k.0, &args);
            let persp = self.store.rec(*id).persp;
            self.wfs.fixed.push((persp, at));
        }
        if !self.shrug_readers.is_empty() {
            self.wfs.refix_unknowns(&self.h, &mut self.store, &self.v);
            self.shrug_snapshot()?;
        }
        self.wfs.skip_cone = false;
        // nothing below the level reads it, so the lower level's
        // under-estimate is one of this level's: it starts there
        let (g2, w2, m2) = self.alternate(Some(m1))?;
        let known: HashSet<FKey> = gap.iter().map(|x| x.1.clone()).collect();
        let more: Vec<(String, FKey, FactId)> = self
            .wfs_gap(&g2, &m2)
            .into_iter()
            .filter(|x| !known.contains(&x.1) && x.1 .0 != self.v.unknown)
            .collect();
        // an atom the upper level leaves undefined is read by `unknown`
        // only after that level: refused where a reader could read it
        for (_, k, id) in &more {
            let args = self.store.args(*id).to_vec();
            let at = atom_term(&mut self.h, k.0, &args);
            let u = Unknown::Tuple(self.v.unknown, self.store.rec(*id).persp, vec![at].into());
            let lits: Vec<Lit> = self.rules.iter().flat_map(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).cloned().collect::<Vec<_>>()).filter(|l| l.rel == self.v.unknown).collect();
            if lits.iter().any(|l| self.unknown_binds(l, &u, &Subst::new()).is_some()) && brk!("shrug_wfs_upper_unrefused" => false; true) {
                self.wfs.fixed.clear();
                return Err(Halt::Strat(
                    format!("program rejected: unknown is read of {}, which the level that reads unknown leaves undefined", self.store.key(&self.h, *id)),
                    "unknown(A) of an atom whose rule reads unknown is not written until that rule is settled".to_string(),
                ));
            }
        }
        for (_, k, _) in &more {
            if let Some(w) = w2.get(k) {
                wits.insert(k.clone(), w.clone());
            }
        }
        gap.extend(more);
        gap.sort_by(|a, b| cmp_js(&a.0, &b.0));
        self.wfs.fixed.clear();
    
        Ok(())
    }

    /// The undefined atoms of the gap written as `unknown` rows, each supported by the generous model's witness of the
    /// atom, its premises renamed to those rows.
    fn write_undefined_rows(&mut self, gap: &[(String, FKey, FactId)], generous_wits: &HashMap<FKey, Witness>) -> Result<(), Halt> {
        let mut undef: HashMap<FKey, FKey> = HashMap::new();
        for (_, k, id) in gap {
            let args = self.store.args(*id).to_vec();
            let at = atom_term(&mut self.h, k.0, &args);
            let persp = self.store.rec(*id).persp;
            undef.insert(k.clone(), (self.v.unknown, persp, vec![at].into()));
        }
        if self.rows + gap.len() as i64 > self.space {
            let blame = gap
                .first()
                .and_then(|(_, k, _)| generous_wits.get(k))
                .map(|w| w.rule);
            self.wall.spent.set(Some(("rows", self.rows + gap.len() as i64, self.space)));
            if let Some(b) = blame {
                self.arith_hole(b, self.v.space_reason);
            }
            return Err(Halt::Budget("space_exhausted", blame));
        }
        // TWO PASSES, and the reason is the numeric identity. The JS kernel
        // rewrites a premise to the unknown row's KEY, which needs no such row
        // to exist yet; a `FactId` does. Every unknown row is therefore written
        // before any support that may point at one. Nothing else moves: the
        // rows and the supports are independent, and the row charge does not
        // enforce here.
        let mut uids: Vec<Option<FactId>> = Vec::with_capacity(gap.len());
        for (_, k, id) in gap {
            self.rows += 1;
            let persp = self.store.rec(*id).persp;
            let args = self.store.args(*id).to_vec();
            let at = atom_term(&mut self.h, k.0, &args);
            self.store
                .add(&self.h, self.v.unknown, persp, &[at], F_TICK);
            let uid = self.store.get(self.v.unknown, persp, &[at]);
            self.wfs.written.extend(uid);
            uids.push(uid);
        }
        for (n, (_, k, _)) in gap.iter().enumerate() {
            let uid = uids[n];
            let Some(w) = generous_wits.get(k).cloned() else {
                continue;
            };
            let prems: Vec<PremRef> = w
                .prems
                .iter()
                .map(|pr| match pr.kind() {
                    Prem::Fact(f) => {
                        let fk = self.fkey_of(f);
                        match undef.get(&fk) {
                            Some(u) => match self.store.get(u.0, u.1, &u.2) {
                                Some(x) => PremRef::Fact(x),
                                None => *pr,
                            },
                            None => *pr,
                        }
                    }
                    _ => *pr,
                })
                .collect();
            if let Some(u) = uid {
                let tick = self.store.tick;
                self.store.support(
                    u,
                    Witness {
                        rule: w.rule,
                        tick,
                        prems,
                    },
                );
            }
        }
        Ok(())
    }

    /// The alternating fixpoint over `round_rules`, to its close: the
    /// generous model, its firings, and the mean one.
    ///
    /// THE CARRY GROWS WITH THE ALTERNATION, so a fault met only under an
    /// over-estimate the alternation has since left behind would stay in it:
    /// `f(z) :- not w(z), <overflow>` faults in the first round, where w(z)
    /// is not yet known, and w(z) holds. So once it settles with anything
    /// carried, it runs again from the under-estimate it settled on, with
    /// what the last run met forgotten (its carry, its roots and the holes it
    /// wrote), until a run settles where it started: then every fault
    /// carried was met under the final estimates, and nothing else is.
    /// `from`: an under-estimate to start from, the store's facts when none.
    #[allow(clippy::type_complexity)]
    fn alternate(&mut self, from: Option<Rc<Assumption>>) -> Result<(Rc<Assumption>, HashMap<FKey, Witness>, Rc<Assumption>), Halt> {
        let carried = self.carried_unknowns(self.store.tick);
        let holes0: HashSet<FactId> = self.store.rel_persp(&self.h, self.v.hole, self.v.kernel_persp).into_iter().collect();
        let (edges0, now0) = (self.shrug.unk_edges.len(), self.shrug.holes_now.len());
        let mut start: Option<Rc<Assumption>> = from;
        let mut restarted = false;
        let mut total = 0usize;
        loop {
            let (generous, wits, mean, n) = self.alternate_from(start.clone(), &carried, total)?;
            total += n;
            let moved = !restarted || start.as_ref().is_none_or(|s| !same_recs(s, &mean));
            if self.lat.carry.unknown.is_empty() || !moved || brk!("shrug_wfs_history_kept" => true; false) {
                self.diags.push(format!("well-founded fixpoint settled after {total} alternation(s)"));
                return Ok((generous, wits, mean));
            }
            let met: Vec<FactId> = self.store.rel_persp(&self.h, self.v.hole, self.v.kernel_persp).into_iter().filter(|f| !holes0.contains(f)).collect();
            self.store.remove_many(&met);
            self.shrug.unk_edges.truncate(edges0);
            self.shrug.holes_now.truncate(now0);
            self.shrug.holes_met = self.shrug.holes_now.iter().copied().collect();
            start = Some(mean);
            restarted = true;
        }
    }

    /// One alternation from `start` (the store's facts when none), after
    /// `done` alternations: the two limits, the generous one's firings, and
    /// how many alternations it took.
    #[allow(clippy::type_complexity)]
    fn alternate_from(
        &mut self,
        start: Option<Rc<Assumption>>,
        carried: &[(Unknown, bool)],
        done: usize,
    ) -> Result<(Rc<Assumption>, HashMap<FKey, Witness>, Rc<Assumption>, usize), Halt> {
        self.clear_derived();
        self.wfs.refix_unknowns(&self.h, &mut self.store, &self.v);
        let mut mean = match start {
            Some(s) => s,
            None => Rc::new(self.assumption_of()),
        };
        self.wfs_carry_reset();
        let cumulative = brk!("shrug_wfs_carry_reset" => false; true);
        let mut i = 0usize;
        loop {
            self.lat.pass.plain_pending = carried.to_vec();
            if !cumulative {
                self.wfs_carry_reset();
            }
            let noted = self.lat.carry.unknown.len();
            self.wfs_round(mean.clone())?;
            let generous = Rc::new(self.assumption_of());
            let generous_wits = self.all_witnesses();
            brk!("wfs_unknowns_decide" => (); self.wfs_unknowns(mean.clone())?);
            self.wfs_round(generous.clone())?;
            brk!("wfs_unknowns_decide" => (); self.wfs_unknowns(generous.clone())?);
            let next = Rc::new(self.assumption_of());
            let settled = same_recs(&next, &mean) && (!cumulative || self.lat.carry.unknown.len() == noted);
            mean = next;
            if settled {
                return Ok((generous, generous_wits, mean, i + 1));
            }
            i += 1;
            if done + i >= MAX_ALTERNATIONS {
                self.wall.spent.set(Some(("alternations", (done + i) as i64, MAX_ALTERNATIONS as i64)));
                return Err(Halt::Budget("budget_exhausted", None));
            }
        }
    }

    /// The gap: what the two limits disagree about, sorted. Kernel
    /// bookkeeping is not part of the answer. What a hole left out is in
    /// neither limit: the carry holds it in every round after the first
    /// (`wfs_unknowns`), so it is a shrug and not undefined.
    fn wfs_gap(&self, generous: &Assumption, mean: &Assumption) -> Vec<(String, FKey, FactId)> {
        let mut gap: Vec<(String, FKey, FactId)> = Vec::new();
        for (k, id) in &generous.recs {
            if mean.recs.contains_key(k) || self.v.is_reserved(k.0) {
                continue;
            }
            gap.push((self.store.key(&self.h, *id), k.clone(), *id));
        }
        gap.sort_by(|a, b| cmp_js(&a.0, &b.0));
        gap
    }

    fn all_witnesses(&self) -> HashMap<FKey, Witness> {
        let mut out = HashMap::new();
        let mut memo = Heights::default();
        for id in self.store.firing_keys() {
            if let Some(w) = self.store.witness_of(&self.h, id, &mut memo) {
                out.insert(
                    self.fkey_of(id),
                    Witness {
                        rule: w.rule,
                        tick: w.tick,
                        prems: w.prems.to_vec(),
                    },
                );
            }
        }
        out
    }
}

/// Two assumptions over the same facts, by key.
fn same_recs(a: &Assumption, b: &Assumption) -> bool {
    a.recs.len() == b.recs.len() && a.recs.keys().all(|k| b.recs.contains_key(k))
}

fn merge_front(into: &mut Front, from: Front) {
    for (rel, ks) in from.by_rel {
        let e = into.by_rel.entry(rel).or_default();
        for k in ks {
            e.insert(k);
        }
    }
    for k in from.keys {
        into.keys.insert(k);
    }
}

fn level_split<F: Fn(&Rc<ERule>) -> i64>(
    rules: &[Rc<ERule>],
    level_of: F,
) -> Levels {
    let mut levels: Vec<i64> = Vec::new();
    for r in rules {
        let l = level_of(r);
        if !levels.contains(&l) {
            levels.push(l);
        }
    }
    levels.sort();
    levels
        .into_iter()
        .map(|lv| {
            (
                lv,
                rules
                    .iter()
                    .filter(|r| level_of(r) == lv)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

fn rename_term(h: &mut Heap, t: Term, n: u64) -> Term {
    match t.kind() {
        TermK::Var(v) => {
            let name = format!("{}#{}", h.name(v), n);
            h.var(&name)
        }
        TermK::Func(i) => {
            let name = h.fname(i);
            let args = h.fargs(i).to_vec();
            let mapped: Vec<Term> = args.into_iter().map(|a| rename_term(h, a, n)).collect();
            h.mkf(name, &mapped)
        }
        _ => t,
    }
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

/// The strongly connected component of every node, iteratively (Tarjan).
fn tarjan(succ: &[Vec<usize>]) -> Vec<usize> {
    let n = succ.len();
    const NONE: usize = usize::MAX;
    let (mut index, mut low, mut comp) = (vec![NONE; n], vec![0usize; n], vec![NONE; n]);
    let (mut on, mut st, mut next, mut ncomp) = (vec![false; n], Vec::new(), 0usize, 0usize);
    for root in 0..n {
        if index[root] != NONE {
            continue;
        }
        let mut call: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        st.push(root);
        on[root] = true;
        while let Some(&mut (v, ref mut i)) = call.last_mut() {
            if *i < succ[v].len() {
                let w = succ[v][*i];
                *i += 1;
                if index[w] == NONE {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    st.push(w);
                    on[w] = true;
                    call.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                call.pop();
                if let Some(&(u, _)) = call.last() {
                    low[u] = low[u].min(low[v]);
                }
                if low[v] == index[v] {
                    while let Some(w) = st.pop() {
                        on[w] = false;
                        comp[w] = ncomp;
                        if w == v {
                            break;
                        }
                    }
                    ncomp += 1;
                }
            }
        }
    }
    comp
}

/// The strongly connected component of every relation `deps` names, numbered by `tarjan` over the relations in
/// ascending order, and how many there are.
fn rel_scc(deps: &HashMap<Sym, Vec<Sym>>) -> (HashMap<Sym, usize>, usize) {
    let mut syms: Vec<Sym> = deps.iter().flat_map(|(k, v)| std::iter::once(*k).chain(v.iter().copied())).collect();
    syms.sort_unstable();
    syms.dedup();
    let at: HashMap<Sym, usize> = syms.iter().enumerate().map(|(i, s)| (*s, i)).collect();
    let succ: Vec<Vec<usize>> = syms.iter().map(|s| deps.get(s).into_iter().flatten().map(|w| at[w]).collect()).collect();
    let comp = tarjan(&succ);
    (syms.iter().zip(&comp).map(|(s, c)| (*s, *c)).collect(), comp.iter().max().map_or(0, |c| c + 1))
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

fn fact_prems(prems: &[PremRef]) -> Vec<FactId> {
    prems.iter().filter_map(|p| if let Prem::Fact(f) = p.kind() { Some(f) } else { None }).collect()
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
            match t.kind() {
                TermK::Func(i) => h.fname(i) != v.s_var && h.fargs(i).iter().all(|a| go(h, v, *a)),
                _ => true,
            }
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
        brk!("dominance_edge_positive" => { g.pos.entry(*p).or_default().insert(*b); }; { g.neg.entry(*p).or_default().insert(*b); });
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
                        brk!("thr_peel_cells" => { self.neg.entry(h).or_default(); }; { self.neg.entry(h).or_default().insert(hrel); });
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
        if brk!("lattice_hole_unranked" => false; true) {
            let hole_readers = self.grow(HashSet::from([v.hole]), &|h, set| self.reads(h, set));
            let reached = self.grow(lattices.iter().copied().collect(), &|h, set| !hole_readers.contains(h) && self.reads(h, set));
            self.neg.get_mut(&v.hole).unwrap().extend(reached.into_iter().filter(|h| !hole_readers.contains(h)));
        }
    }

    /// WHAT READS `unknown` SITS ABOVE EVERYTHING ELSE (docs/aggregates.md,
    /// "Shrugs, as built"): `unknown(A)` of an A a hole left out is a shrug,
    /// so every relation that does not read it is closed, and its shrugs
    /// known, before one that does fires
    fn lift_unknown_readers(&mut self, v: &Vocab) {
        let (un, sh) = (v.unknown, v.shrug);
        if !brk!("shrug_unknown_unranked" => false; self.heads.iter().any(|h| self.reads(h, &HashSet::from([un, sh])))) {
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

/// THE COMPONENTS A DATA-LEVEL STRATIFICATION MAY TAKE, from a peel that
/// stalled: a strongly connected component of the relations it left with an
/// aggregate's edge in it (`soft`) and no relation `barred` names. The answer is
/// the aggregate edges inside such a component, `(head, inner)`; `peel_rounds`
/// run again with them demoted ranks the component as one round, unless another
/// strict edge of it (a negation, a dominance) keeps it stalled, and then the
/// program is refused as it was. The components come with it, as sets of relations.
pub fn data_demotable(p: &Peel, barred: &dyn Fn(Sym) -> bool) -> (HashSet<(Sym, Sym)>, Vec<HashSet<Sym>>) {
    let at: HashMap<Sym, usize> = p.stuck.iter().enumerate().map(|(i, r)| (*r, i)).collect();
    let mut succ: Vec<Vec<usize>> = vec![Vec::new(); p.stuck.len()];
    for (h, i) in &at {
        for set in [p.pos.get(h), p.neg.get(h)].into_iter().flatten() {
            succ[*i].extend(set.iter().filter_map(|x| at.get(x).copied()));
        }
    }
    let comp = tarjan(&succ);
    let unclean: HashSet<usize> = p.stuck.iter().filter(|r| barred(**r)).map(|r| comp[at[r]]).collect();
    let inside = |(a, b): &(Sym, Sym)| at.get(a).zip(at.get(b)).filter(|(x, y)| comp[**x] == comp[**y]).map(|(x, _)| comp[*x]);
    let mut out: HashSet<(Sym, Sym)> = HashSet::new();
    let mut comps: std::collections::BTreeMap<usize, HashSet<Sym>> = std::collections::BTreeMap::new();
    for e in &p.soft {
        if let Some(c) = inside(e).filter(|c| !unclean.contains(c)) {
            out.insert(*e);
            let members = comps.entry(c).or_default();
            members.extend(p.stuck.iter().filter(|r| comp[at[*r]] == c).copied());
        }
    }
    (out, comps.into_values().collect())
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
            _ if brk!("decl_row_skipped" => false; true) => refused.push(format!(
                "{} declares nothing: a declaration is (relation, arity, operation), two atoms and an arity of one or more, the last argument the cell's value",
                store.key(h, f)
            )),
            _ => {}
        }
    }
    out
}

// ---------------------------------------------------------------- policy store

/// A scratch store holding one of the kernel's own programs and nothing else.
/// Another engine that evaluates the kernel's policy (safety.rofl): given its store, prepared and not evaluated, it
/// hands it back holding what the policy derives. Unset, this engine evaluates it.
pub type PolicyEval = fn(Eval) -> Eval;
pub static POLICY_EVAL: std::sync::OnceLock<PolicyEval> = std::sync::OnceLock::new();

/// What a path of the old engine's evaluator says in a build without it (cargo feature `old_engine`).
pub const OLD_ENGINE_ABSENT: &str = "the old engine's evaluator is not in this build (cargo feature old_engine): this path is to evaluate on mesh";
/// That engine's profile of the policy, evaluated again: the profile's facts, censused under the book `safety`, and
/// the store handed back.
pub type PolicyProfile = fn(Eval) -> (Eval, String);
pub static POLICY_PROFILE: std::sync::OnceLock<PolicyProfile> = std::sync::OnceLock::new();

/// `e` evaluated by `f` (mesh): a world it refuses is the refusal, as the run of a process of its own says it.
#[cfg(not(feature = "old_engine"))]
fn handed(f: PolicyEval, e: Eval) -> Result<Eval, Halt> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(e))) {
        Ok(e) => Ok(e),
        Err(p) => match p.downcast::<crate::mesh::Quit>() {
            Ok(q) if q.0 == 70 => Err(Halt::Bug(q.1)),
            Ok(q) => Err(Halt::Strat(q.1.strip_prefix("refused: ").unwrap_or(&q.1).to_string(), String::new())),
            Err(p) => std::panic::resume_unwind(p),
        },
    }
}

/// The engine that evaluates: mesh, unless the old evaluator is built in and the binary did not hand mesh over.
pub fn policy_eval() -> Option<PolicyEval> {
    #[cfg(not(feature = "old_engine"))]
    return Some(crate::mesh::policy);
    #[cfg(feature = "old_engine")]
    POLICY_EVAL.get().copied()
}

pub fn policy_profile() -> Option<PolicyProfile> {
    #[cfg(not(feature = "old_engine"))]
    return Some(crate::mesh::policy_profile);
    #[cfg(feature = "old_engine")]
    POLICY_PROFILE.get().copied()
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

/// A join or order test met a value outside its lattice's carrier: every
/// value is canonical on the way in (`join_canon`), so this is a defect.
fn off_carrier(op: AggOp) -> Halt {
    Halt::Bug(format!("a value outside the {} carrier reached the join", op.name()))
}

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
    let t = walk(h, t, s);
    if let TermK::Int(v) = t.kind() {
        return Some(v);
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

/// `hash(Seed, X)`: an atom that names X under Seed, a fixed width whatever it hashes, so a recursion through it
/// stays finite. It keeps Seed's text up to its first `_` (a node id's volume prefix), else starts with `h`.
fn hash_op(h: &mut Heap, seed: Term, x: Term, s: &Subst, fail: &mut u8) -> Option<Term> {
    let a = scalar_text(h, seed, s, fail)?;
    let b = scalar_text(h, x, s, fail)?;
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
    Some(h.atom(&out))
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

    fn seed(name: &str) -> String {
        std::fs::read_to_string(crate::corpus::dir().join(format!("{name}.seed.json"))).unwrap()
    }

    /// n ticks of one corpus world under one retention setting: the canonical
    /// state, and how many `derived_by` rows are left standing.
    fn ticked(name: &str, ticks: u32, retain: Option<u32>) -> (String, usize, Vec<i64>) {
        let mut l = crate::load(&seed(name), 1_000_000).unwrap();
        l.eval.retain_ticks = retain;
        for _ in 0..ticks {
            l.eval.tick_advance().unwrap();
        }
        let db = l.eval.v.derived_by;
        let rows: Vec<FactId> = l
            .eval
            .store
            .all_facts()
            .into_iter()
            .filter(|&id| l.eval.store.rec(id).rel == db)
            .collect();
        // WHICH TICKS the survivors are dated to, and not merely how many.
        // `T >= tick + 1 - n` and `T >= tick - n` both prune and both shrink
        // the count; only the surviving SET tells them apart.
        let mut ts: Vec<i64> = rows
            .iter()
            .filter_map(|&id| l.eval.store.args(id).get(2).and_then(|t| t.as_int()))
            .collect();
        ts.sort_unstable();
        ts.dedup();
        (l.eval.canonical_state(), rows.len(), ts)
    }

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

    /// THE ONE CHECK THAT CAN SEE `retain_ticks`. The port corpus cannot: the
    /// generator runs `new Rofl()` with default options, so `retainTicks` is
    /// unset in every one of the 34 expected files and the pruning branch is
    /// invisible to the oracle BY CONSTRUCTION (CLAUDE.md, "an opt-in feature
    /// is invisible to every check here"). So the flag is exercised here, on a
    /// real ticked world, or it is not exercised at all.
    #[test]
    fn retention_drops_completed_ticks_and_keeps_the_present_one() {
        let (all, n_all, t_all) = ticked("counter", 3, None);
        let (one, n_one, t_one) = ticked("counter", 3, Some(1));
        let (none, n_none, t_none) = ticked("counter", 3, Some(0));
        assert_eq!(t_all, vec![0, 1, 2, 3], "unset keeps every completed tick");
        // Three boundaries crossed, so the tick just ENDED is 2 and the tick
        // just ENTERED is 3. n counts history, not the present: n = 0 keeps no
        // completed tick but the rows a firing crossing the boundary cites
        // (a staged firing read tick 2), and 3 is still there because it wrote
        // AFTER the boundary and was never a candidate.
        assert_eq!(t_none, vec![2, 3], "n=0 keeps what crosses the boundary");
        assert_eq!(t_one, vec![2, 3], "n=1 keeps the tick just ended");
        assert!(n_none < n_one && n_one < n_all, "{n_none} {n_one} {n_all}");
        assert_ne!(all, one);
        assert_ne!(one, none);
        // and of tick 2 only those: each row n = 0 kept of it is of a fact a
        // staged firing read
        let mut l = crate::load(&seed("counter"), 1_000_000).unwrap();
        l.eval.retain_ticks = Some(0);
        for _ in 0..3 {
            l.eval.tick_advance().unwrap();
        }
        let mut read: HashSet<Term> = HashSet::new();
        for id in l.eval.store.all_facts() {
            for (_, t, prems) in l.eval.store.firings(id) {
                if t != 3 {
                    continue;
                }
                for p in prems {
                    if let Prem::Fact(f) = p.kind() {
                        let r = l.eval.store.rec(f);
                        let args = l.eval.store.args(f).to_vec();
                        read.insert(fact_term(&mut l.eval.h, &l.eval.v, r.rel, r.persp, &args));
                    }
                }
            }
        }
        let db = l.eval.v.derived_by;
        for id in l.eval.store.all_facts() {
            let a = l.eval.store.args(id);
            if l.eval.store.rec(id).rel == db && a[2].as_int() == Some(2) {
                assert!(read.contains(&a[0]), "n=0 kept a row of tick 2 nothing crossing the boundary read");
            }
        }
    }

    /// TWO GATES, AND BOTH MUST OPEN (src/api.ts:1006). `examples/cram` reads
    /// `derived_by` in four rule bodies (examples/cram/flight_log.rofl:30), so
    /// its provenance is derivable data rather than a cache and the setting
    /// must be ignored. `counter` in the same test is the positive control: an
    /// assertion that a setting changes nothing is worth nothing without one.
    #[test]
    fn a_program_that_reads_provenance_keeps_it_whatever_the_setting_says() {
        let (cram_all, cram_n, _) = ticked("cram", 3, None);
        let (cram_pruned, cram_pn, _) = ticked("cram", 3, Some(0));
        assert_eq!(
            cram_all, cram_pruned,
            "cram reads derived_by; the gate stays shut"
        );
        assert_eq!(cram_n, cram_pn);
        let (ctr_all, _, _) = ticked("counter", 3, None);
        let (ctr_pruned, _, _) = ticked("counter", 3, Some(0));
        assert_ne!(
            ctr_all, ctr_pruned,
            "positive control: the setting does bite where the gate opens"
        );
    }

    /// THE BOUNDARY CARRIES A STAGED FACT'S PROVENANCE ACROSS IT
    /// (src/store.ts:658). Removal takes the witness with the fact, so the
    /// firings of a fact that is dropped and immediately re-installed as a
    /// next-tick base fact have to be read out before the drop and put back
    /// after it — and the number that survives is asserted, not merely that
    /// something did.
    #[test]
    fn a_staged_facts_witnesses_survive_the_drop() {
        // Measured, one advancing tick each. The plain corpus case is the
        // control: it is the same world at tick 0, where the witness table is
        // an order of magnitude larger, so a zero here would be the boundary
        // eating provenance rather than the world having none.
        // THE TICK-0 COLUMN IS A PROPERTY OF boot.rofl AND MOVES WITH IT.
        // Re-measured 2026-09-09 after the corpus was regenerated against the
        // current kernel: 66/56/135 became 70/60/139, +4 in all three worlds,
        // which is exactly the four rules boot.rofl had gained (`exports`,
        // `exported`, `exported_to`, `gathered`) and is why a uniform delta
        // across three unrelated worlds is the reassuring shape rather than
        // the alarming one. The CARRIED column did not move at all, because
        // none of the four stages anything here.
        //
        // Re-measured again the same day, after `in_perspective` was removed
        // and the trail-reading audits moved to rules/self-audit.rofl:
        // 70/60/139 became 63/54/129. MINUS SEVEN, SIX AND TEN — and this time
        // the UNEVENNESS is the expected shape, where last time evenness was.
        // Four new rules add the same four firings to every world; removing a
        // relation emitted once per asserted fact, and audits that read it,
        // removes an amount proportional to what each world asserts. The
        // CARRIED column did not move at all either time.
        //
        // Re-measured 2026-09-29 after boot.rofl gained the four aggregate
        // rules (an `undefined_premise` over `premise_agg`, two `agg_tail`
        // and a `negated_under`): 63/54/129 became 67/58/133, +4 in all
        // three worlds — the even shape again, because each new rule adds one
        // `rule_known` firing to every world and none of them stages
        // anything. The CARRIED column did not move.
        //
        // Re-measured 2026-10-04 after boot.rofl gained its stratification canon
        // (ten `boot_rank` facts, carried by one `@next` rule, and a copy rule into
        // `stratum`): +12 at tick 0 and +10 carried in all three worlds, the even
        // shape: ten copy firings and two new rules' reflection, and the ten ranks
        // carried across every boundary.
        //
        // If this goes red after a change to boot.rofl, re-measure — do not
        // adjust one number until it passes. What the test exists to show is
        // the SHAPE of the change: whether it matches the change made.
        for (name, at_tick_0, carried) in [("tm", 79, 20), ("counter", 70, 14), ("oops", 145, 59)] {
            let mut l = crate::load(&seed(name), 1_000_000).unwrap();
            let before = l.eval.store.firing_keys().len();
            assert_eq!(before, 0, "{name}: a restored seed carries no live firing");
            l.eval.ensure().unwrap();
            assert_eq!(
                l.eval.store.firing_keys().len(),
                at_tick_0,
                "{name} at tick 0"
            );
            l.eval.tick_advance().unwrap();
            assert_eq!(
                l.eval.store.firing_keys().len(),
                carried,
                "{name}: firings carried across the boundary"
            );
            assert_eq!(l.eval.store.tick, 1);
            assert_eq!(l.eval.store.tick_log.len(), 1);
            assert!(l.eval.store.tick_log[0].starts_with("tick 1: "));
        }
    }

    /// WHAT A TICKED CASE DOES NOT COVER, asserted so the number cannot drift
    /// silently. `scripts/port_corpus.ts` reads `canonicalState` immediately
    /// after the last `tickAdvance`, and a boundary leaves the store DIRTY —
    /// so the entered tick has never been evaluated and the witness table is
    /// down to the handful of firings the boundary itself carried across. Over
    /// the seven ticked cases that is 4 of 647 facts (counter.t3) up to 142 of
    /// 2180 (cram.t3), and ZERO facts with more than one firing anywhere.
    /// M2 — the canonical witness pick — is therefore killed by all 27 plain
    /// cases and by NONE of the 7 ticked ones.
    #[test]
    fn a_ticked_case_is_read_before_the_entered_tick_is_evaluated() {
        let mut l = crate::load(&seed("counter"), 1_000_000).unwrap();
        for _ in 0..3 {
            l.eval.tick_advance().unwrap();
        }
        assert!(l.eval.store.dirty, "a boundary leaves the store dirty");
        let multi = l
            .eval
            .store
            .firing_keys()
            .into_iter()
            .filter(|&id| l.eval.store.support_count(id) > 1)
            .count();
        assert_eq!(multi, 0, "no ticked case holds a multiply-derived fact");
        assert_eq!(l.eval.store.firing_keys().len(), 14, "the boundary carries boot's ten ranks besides the counter's four");
        // And one evaluation of the entered tick brings the table back, which
        // is what the corpus would gain from asking for it.
        l.eval.ensure().unwrap();
        let after = l.eval.store.firing_keys().len();
        assert!(
            after > 50,
            "one evaluate restores the witness table: {after}"
        );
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

/// One step of `why`'s walk (`render_tree`): a fact or a premise to render
/// at an indent, a line written, or a fact leaving the path it is on.
enum WhyTask {
    Fact(FactId, usize),
    Prem(PremRef, usize),
    Past(PremRef, u32, usize),
    Line(String),
    Unsee(FactId),
}

trait WhyLines {
    fn line(&mut self, l: String);
}

impl WhyLines for Vec<WhyTask> {
    fn line(&mut self, l: String) {
        self.push(WhyTask::Line(l));
    }
}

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

/// The `unknown` rows of a three-valued world, keyed by the atom each stands
/// for, and the atoms a `why` walked through (src/api.ts `UnknownCtx`).
#[derive(Clone)]
struct UnkCtx {
    index: HashMap<String, FactId>,
    hit: HashSet<String>,
}

/// One step of `whynot`'s walk (`explain_tree`).
enum WnTask {
    Failure(Lit, usize),
    Rule(Lit, Rc<ERule>, usize),
    Deeper(Lit, usize),
    Line(String, Option<WnMark>),
    Unpath(String),
}


/// A by-file walk (`whynot_files`): the files by key prefix, each file's
/// failures, and the premise the walk first parted at.
#[derive(Clone)]
pub struct VolWalk {
    names: HashMap<String, String>,
    lens: Vec<usize>,
    outs: HashMap<String, HashMap<String, Option<Lit>>>,
    split: Option<String>,
    /// the one file asked of a corpus (`whynot_in`): every node the scanner minted names its file, and the
    /// candidates of the other files are not walked
    only: Option<String>,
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

/// A term of `src` named in `dst`, by its spelling: a variable, an atom and a string by their names.
fn port_term(t: Term, src: &Heap, dst: &mut Heap) -> Term {
    match t.kind() {
        TermK::Var(s) => Term::var(dst.intern(src.name(s))),
        TermK::Atom(s) => Term::atom(dst.intern(src.name(s))),
        TermK::Str(s) => Term::str(dst.intern(src.name(s))),
        TermK::Int(_) => t,
        TermK::Func(i) => {
            let name = dst.intern(src.name(src.fname(i)));
            let args: Vec<Term> = src.fargs(i).iter().map(|a| port_term(*a, src, dst)).collect();
            dst.mkf(name, &args)
        }
    }
}

/// The rows of each kind an answer by file shows: the files that hold most, and the first that hold none.
const BY_FILE_SHOWN: usize = 12;

struct WnCtx {
    max_depth: usize,
    max_nodes: usize,
    nodes: usize,
    path: HashSet<String>,
    /// The ground literals demonstrated, with the levels each was written at:
    /// the depth below a level is what the demonstration shows, so one reached
    /// again at a level it was written at is referred to, at another written again.
    done: HashMap<String, HashSet<usize>>,
    /// Every failure the walk met, or only the nearest (`wn_nearest`).
    all: bool,
    /// The lower stage of a world that cut a book (found once), and the files the walk thawed, by their prefix.
    stage: Option<Option<Rc<stages::Stage>>>,
    thawed: HashMap<String, Eval>,
}

impl WnCtx {
    fn new(b: &WhynotBounds, path: HashSet<String>) -> WnCtx {
        WnCtx { max_depth: b.max_depth.max(1), max_nodes: b.max_nodes.max(1), nodes: 0, path, done: HashMap::new(), all: b.all, stage: None, thawed: HashMap::new() }
    }
}

impl Eval {
    /// `Rofl.why` (src/api.ts:841): the derivation tree of a fact that holds.
    /// `shown` is the question as the caller wrote it, which a plain world's
    /// refusal echoes; `None` names the fact by its key.
    pub fn why_text(&mut self, lit: &Lit, shown: Option<&str>) -> Result<String, String> {
        self.why_text_with(lit, &WhyOpts::default(), shown)
    }

    /// A QUESTION TO A RELATION UNFOLDED AT A CALL (`Session::ask`, the reference's `query`): its
    /// answers, and whether some answer of it is left unknown that no shrug row names. The world
    /// is left as it was found.
    pub fn answer_on_demand(&mut self, lit: &Lit) -> Result<(Vec<Subst>, bool), Halt> {
        let saved = std::mem::replace(&mut self.rename_counter, 0);
        let asking = std::mem::replace(&mut self.demand.asking, true);
        self.demand.asked.clear();
        self.demand.trail.clear();
        let got = self.questioned(|e| e.match_premise(lit, &Subst::default(), 0, None));
        self.demand.asking = asking;
        self.rename_counter = saved;
        let asked = std::mem::take(&mut self.demand.asked);
        let trail = std::mem::take(&mut self.demand.trail);
        self.demand.forget_asked(&mut self.store);
        let sols: Vec<Subst> = got?.into_iter().map(|(s, _)| s).collect();
        let partial = brk!("asked_partial_unnamed" => !asked.is_empty() && self.shrugs_of(lit).is_empty(); self.unknown_answers_unnamed(lit, &asked, &trail));
        Ok((sols, partial))
    }

    /// Some answer of `lit` a question left unknown (a head of its call on the trail, or, with none,
    /// an unknown read) that no shrug row names: a shrug names it when it has its known values and
    /// leaves unknown at most what it leaves unknown.
    fn unknown_answers_unnamed(&mut self, lit: &Lit, asked: &[Unknown], trail: &[Unknown]) -> bool {
        let uv = self.unk.unknown_value;
        let ground: Vec<Option<Term>> = lit.args.iter().map(|a| Some(*a).filter(|a| self.h.is_ground(*a))).collect();
        let heads: Vec<&[Term]> = trail
            .iter()
            .filter_map(|u| match u {
                Unknown::Tuple(r, _, args) if *r == lit.rel && args.len() == lit.args.len() => Some(&args[..]),
                _ => None,
            })
            .filter(|args| args.iter().zip(&ground).all(|(a, g)| g.is_none_or(|g| *a == g || *a == uv)))
            .collect();
        let rows: Vec<Vec<Term>> = self
            .shrugs_of(lit)
            .into_iter()
            .filter_map(|(f, _)| match self.store.args(f)[0].kind() {
                TermK::Func(i) if self.h.fname(i) == lit.rel => Some(self.h.fargs(i).to_vec()),
                _ => None,
            })
            .collect();
        if heads.is_empty() {
            return !asked.is_empty() && rows.is_empty();
        }
        let names = |row: &[Term], head: &[Term]| row.len() == head.len() && row.iter().zip(head).all(|(r, h)| *r == uv || r == h);
        heads.iter().any(|h| !rows.iter().any(|r| names(r, h)))
    }

    /// `why`, with the number of an aggregate's members it prints: a digest of
    /// `WHY_MEMBERS` by default, and every one of them for `why all`.
    ///
    /// EVERY QUESTION RENAMES FROM ZERO, as src/api.ts explains a plain world
    /// on a fresh evaluation and src/aggeval.ts resets its counter: the
    /// suffixes (`?B#1`) do not depend on what was asked before, nor on what
    /// the evaluation renamed, and the engine's own counter is put back.
    pub fn why_text_with(&mut self, lit: &Lit, o: &WhyOpts, shown: Option<&str>) -> Result<String, String> {
        let saved = std::mem::replace(&mut self.rename_counter, 0);
        let r = self.questioned(|e| e.why_at(lit, o, shown));
        self.rename_counter = saved;
        r
    }

    /// A QUESTION RUNS UNDER ITS OWN BUDGET: the session's, counted from nothing,
    /// steps, rows and their peak and the wall it may meet put back as the world had them after.
    fn questioned<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        if brk!("question_spends_world" => true; false) {
            return f(self);
        }
        let saved = (std::mem::replace(&mut self.steps, 0), std::mem::replace(&mut self.rows, 0), self.peak_rows, self.wall.spent.get());
        let t = f(self);
        (self.steps, self.rows) = (saved.0, saved.1);
        self.peak_rows = brk!("question_peak_kept" => self.peak_rows; saved.2);
        self.wall.spent.set(saved.3);
        t
    }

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

    fn why_at(&mut self, lit: &Lit, o: &WhyOpts, shown: Option<&str>) -> Result<String, String> {
        let p = self.why_ground(lit)?;
        let key = fact_key(&self.h, lit.rel, p, &lit.args);
        let found = self.store.get(lit.rel, p, &lit.args);
        let held = if found.is_none() { self.vrow_held(lit.rel, p, &lit.args) } else { None };
        let start = match (found, held) {
            (Some(id), _) => WhyTask::Fact(id, 0),
            (None, Some(k)) => WhyTask::Prem(PremRef::VRow(k), 0),
            (None, None) => {
                let sh = self.shrugs_of(lit);
                if !sh.is_empty() {
                    // a shrug is the answer to the aggregate evaluator, and the
                    // reason the plain one gives for not answering
                    let text = sh.into_iter().map(|(f, _)| self.shrug_why(f)).collect::<Vec<_>>().join("\n");
                    return if self.plain { Err(text) } else { Ok(text) };
                }
                // AN ANSWER UNFOLDED AT A CALL is not stored: it is asked as whynot asks it,
                // explained from what the question found, and taken out again
                match self.why_asked(lit, p, &key) {
                    Ok(Some(id)) => WhyTask::Fact(id, 0),
                    Ok(None) => {
                        let asked = if self.plain { shown.unwrap_or(&key) } else { &key };
                        return Err(format!("{key} does not hold; try: whynot {asked}"));
                    }
                    Err(Ok(text)) => return if self.plain { Err(text) } else { Ok(text) },
                    Err(Err(e)) => return Err(e),
                }
            }
        };
        let r = self.why_rendered(lit, start, o, key);
        self.demand.forget_asked(&mut self.store);
        r
    }

    /// `why` of a literal of a relation unfolded at a call, not in the store: the fact the question
    /// made, or, where it found none and read what a hole left unknown, the shrug's text (`Err(Ok)`),
    /// or the wall it met (`Err(Err)`).
    fn why_asked(&mut self, lit: &Lit, p: Sym, key: &str) -> Result<Option<FactId>, Result<String, String>> {
        if !self.demand.answers_open(lit.rel) || brk!("why_unasked" => true; false) {
            return Ok(None);
        }
        let asking = std::mem::replace(&mut self.demand.asking, true);
        self.demand.asked.clear();
        let got = self.match_premise(lit, &Subst::default(), 0, None);
        self.demand.asking = asking;
        let asked = std::mem::take(&mut self.demand.asked);
        self.demand.trail.clear();
        if let Err(h) = got {
            self.demand.forget_asked(&mut self.store);
            return Err(Err(match h {
                Halt::Budget(r, _) => r.to_string(),
                h => format!("{h:?}"),
            }));
        }
        if let Some(id) = self.store.get(lit.rel, p, &lit.args) {
            return Ok(Some(id));
        }
        let mut lines = vec![String::new()];
        let shown = self.asked_lines(key, asked, &mut lines);
        self.demand.forget_asked(&mut self.store);
        if shown.is_err() || lines.len() == 1 {
            return Ok(None);
        }
        lines[0] = format!("{key}: no answer, a shrug");
        Err(Ok(lines.join("\n")))
    }

    fn why_rendered(&mut self, lit: &Lit, start: WhyTask, o: &WhyOpts, key: String) -> Result<String, String> {
        let o = WhyOpts { members: o.members, query: key };
        self.why.past_rows = None;
        self.why.scans = 0;
        self.why.done.clear();
        self.vc.row_done.clear();
        self.vc.asked_row = None;
        self.why.heights.clear();
        self.why.heads.clear();
        self.why.unk = if self.plain { self.unknown_ctx() } else { None };
        let out = self.render_tree(start, &o);
        self.why.past_rows = None;
        // A `why` on an undefined atom answers with the tree AND the set the
        // tree walked: the circular dependency that left it undefined, named.
        if let Some(u) = self.why.unk.take().filter(|u| lit.rel == self.v.unknown && !u.hit.is_empty()) {
            let mut hit: Vec<String> = u.hit.into_iter().collect();
            hit.sort_by(|a, b| cmp_js(a, b));
            return Ok(format!("{out}\nunfounded set: {}", hit.join(", ")));
        }
        Ok(out)
    }

    /// The `unknown` rows, keyed by the atom each stands for; `None` in every
    /// two-valued world.
    fn unknown_ctx(&mut self) -> Option<UnkCtx> {
        let rows = self.store.rel_all(&self.h, self.v.unknown);
        if rows.is_empty() {
            return None;
        }
        let mut index = HashMap::new();
        for f in rows {
            if let Some(k) = self.unknown_atom_key(f) {
                index.insert(k, f);
            }
        }
        Some(UnkCtx { index, hit: HashSet::new() })
    }

    /// The key of the atom an `unknown` row is about, in the row's own book.
    fn unknown_atom_key(&self, f: FactId) -> Option<String> {
        let args = self.store.args(f);
        if args.len() != 1 {
            return None;
        }
        let (rel, at): (Sym, &[Term]) = match args[0].kind() {
            TermK::Atom(a) => (a, &[]),
            TermK::Func(i) => (self.h.fname(i), self.h.fargs(i)),
            _ => return None,
        };
        let k = fact_key(&self.h, rel, self.store.rec(f).persp, at);
        Some(k)
    }

    /// THE TREE, WALKED WITH A STACK OF ITS OWN: a derivation as deep as the
    /// store holds renders without a frame per level, and each line is
    /// written once. Every step pushes, in order, the lines and the premises
    /// it would have written and recursed into; they run in that order.
    fn render_tree(&mut self, first: WhyTask, o: &WhyOpts) -> String {
        let mut seen = HashSet::new();
        let mut lines: Vec<String> = Vec::new();
        let mut todo = vec![first];
        let mut next: Vec<WhyTask> = Vec::new();
        while let Some(t) = todo.pop() {
            match t {
                WhyTask::Fact(f, indent) => brk!("why_depth_cut" => if indent <= 1000 { self.render_why(f, indent, &mut seen, o, &mut next) }; self.render_why(f, indent, &mut seen, o, &mut next)),
                WhyTask::Prem(pr, indent) => self.render_prem(pr, indent, o, &mut next),
                WhyTask::Past(pr, at, indent) => self.render_past(pr, at, indent, o, &mut next),
                WhyTask::Line(l) => lines.push(l),
                WhyTask::Unsee(f) => {
                    seen.remove(&f);
                }
            }
            todo.extend(next.drain(..).rev());
        }
        lines.join("\n")
    }

    /// The firing `why` shows of a fact: the least height, then signature.
    ///
    /// A BASE FACT whose shown firing rests on the fact itself is its assertion:
    /// `handled` is asserted and derived from a claim derived from it, and the
    /// shortest proof of the claim is the assertion, not that circle. A firing
    /// staged from an earlier tick reads that tick's fact, which is no circle.
    fn why_witness(&mut self, id: FactId) -> Option<(Sym, u32, Vec<PremRef>)> {
        let w = if !self.prov.no_witness || self.lat.has_cells() {
            self.store.witness_of(&self.h, id, &mut self.why.heights).map(|w| (w.rule, w.tick, w.prems.to_vec()))?
        } else {
            self.why_firings(id).into_iter().next()?
        };
        let rel = self.store.rec(id).rel;
        if self.store.alive(id)
            && self.store.rec(id).base()
            && !brk!("why_base_circle" => true; false)
            && !self.staged_firing(rel, w.0, w.1, &w.2)
            && self.rests_on_itself(id, &w.2)
        {
            return None;
        }
        Some(w)
    }

    /// Is `id` reachable from `prems` through firings?
    fn rests_on_itself(&self, id: FactId, prems: &[PremRef]) -> bool {
        let mut seen = HashSet::new();
        let mut stack: Vec<FactId> = prems.iter().filter_map(|p| if let Prem::Fact(g) = p.kind() { Some(g) } else { None }).collect();
        while let Some(g) = stack.pop() {
            if g == id {
                return true;
            }
            if seen.insert(g) {
                for (_, _, ps) in self.store.firings(g) {
                    stack.extend(ps.iter().filter_map(|p| if let Prem::Fact(x) = p.kind() { Some(x) } else { None }));
                }
            }
        }
        false
    }

    fn render_why(&mut self, id: FactId, indent: usize, seen: &mut HashSet<FactId>, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        let r = self.store.rec(id);
        let key = fact_key(&self.h, r.rel, r.persp, self.store.args(id));
        let pad = "  ".repeat(indent);
        if seen.contains(&id) {
            next.push(WhyTask::Line(format!("{pad}{key} [cycle]")));
            return;
        }
        // A FACT WRITTEN OUT ONCE IS REFERRED TO AFTER: the proof is a DAG, and
        // what a leaf says is as short as a reference
        let special = self.lat.is_cell(r.rel)
            || brk!("count_why_plain" => false; self.lat.algebra(r.rel).count.is_some());
        let w = if special { None } else { self.why_witness(id) };
        let leaf = !special && w.is_none();
        if !leaf && !brk!("why_dag_off" => true; self.why.done.insert((false, id))) {
            next.push(WhyTask::Line(format!("{pad}{key} [above]")));
            return;
        }
        seen.insert(id);
        // what it rests on is rendered before it leaves the path
        if self.lat.algebra(r.rel).sub.is_some() {
            self.render_sub(id, &key, indent, o, next);
            next.push(WhyTask::Unsee(id));
            return;
        }
        if let Some((_, op)) = self.lat.algebra(r.rel).cell {
            self.render_lattice(id, &key, op, indent, o, next);
            next.push(WhyTask::Unsee(id));
            return;
        }
        if brk!("count_why_plain" => false; self.lat.algebra(r.rel).count.is_some()) {
            self.render_counting(id, &key, indent, o, next);
            next.push(WhyTask::Unsee(id));
            return;
        }
        let shown = w.is_some();
        match w {
            // A LIVE FACT WITH NO FIRING IS ONE OF TWO THINGS, and the store
            // cannot tell them apart from the witness alone: a base assertion,
            // or a fact carried across a boundary whose witness table belongs
            // to a tick that is gone.
            // To the plain explainer any fact the store holds is an axiom —
            // a kernel-emitted row such as `derived_by` among them.
            None => {
                let mark = if self.store.alive(id) && self.is_lemma(id) {
                    match self.lemma_site(id) {
                        Some(at) => format!("[lemma {at}]"),
                        None => "[lemma]".into(),
                    }
                } else if self.store.alive(id) && (self.plain || self.store.rec(id).base()) {
                    "[axiom]".into()
                } else {
                    "[past tick]".into()
                };
                next.push(WhyTask::Line(format!("{pad}{key} {mark}")));
            }
            Some((rule, tick, prems)) => {
                next.push(WhyTask::Line(format!("{pad}{key}  <= {} @tick {tick}", self.h.name(rule))));
                if self.why.unk.is_some() && self.store.rec(id).rel == self.v.unknown {
                    if let (Some(k), Some(unk)) = (self.unknown_atom_key(id), self.why.unk.as_mut()) {
                        unk.hit.insert(k);
                    }
                }
                self.push_firing(id, rule, tick, prems, indent + 1, o, next);
            }
        }
        // THE ASKED FACT'S OTHER FIRINGS: `why` says how many there are, `why all`
        // writes each under its own line, after the one `why` shows alone. A
        // premise they share is a reference.
        if indent == 0 {
            let rest: Vec<_> = self.why_firings(id).into_iter().skip(usize::from(shown)).collect();
            if o.members == usize::MAX {
                if !brk!("why_all_one_tree" => true; false) {
                    for (k, (rule, tick, prems)) in rest.into_iter().enumerate() {
                        next.line(format!("{pad}  #{} <= {} @tick {tick} [another derivation]", k + 2, self.h.name(rule)));
                        self.push_firing(id, rule, tick, prems, indent + 2, o, next);
                    }
                }
            } else if !rest.is_empty() && !brk!("why_hint_missing" => true; false) {
                let n = rest.len();
                next.line(format!("{pad}  [{n} more derivation{}: why all {}]", plural(n), o.query));
            }
        }
        next.push(WhyTask::Unsee(id));
    }

    /// The premises of one firing of `id`, each at `indent`.
    fn push_firing(&mut self, id: FactId, rule: Sym, tick: u32, mut prems: Vec<PremRef>, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        self.unlazy(rule, &mut prems);
        // a staged firing is stamped with the tick it arrived in and
        // read the tick before it: one that concludes a carried
        // lattice value, or cites a cell sealed before its tick
        let past = brk!("carry_why_present" => false; self.staged_firing(self.store.rec(id).rel, rule, tick, &prems));
        for pr in prems {
            match pr.kind() {
                // THE PLAIN EXPLAINER WRITES A NEGATION'S DEMONSTRATION
                // WHEN IT REACHES THE FIRING, before the premises above
                // it are walked, and its renaming suffixes count in
                // that order (src/api.ts renderWhy)
                Prem::Neg(_) if self.plain && past => self.render_past(pr, tick.saturating_sub(1), indent, o, next),
                Prem::Neg(_) | Prem::Bi(_) if self.plain => self.render_prem(pr, indent, o, next),
                _ if past => next.push(WhyTask::Past(pr, tick.saturating_sub(1), indent)),
                _ => next.push(WhyTask::Prem(pr, indent)),
            }
        }
    }

    /// EVERY FIRING OF A FACT in the order `why` ranks them, least height first:
    /// the held ones, and under `sealed(witness)` the ones found again. None was
    /// kept where nothing withdraws, so they are re-solved: in a monotone world
    /// every derivation that holds at the fixpoint was fired, and is a solution
    /// of a rule with its head bound to the fact.
    fn why_firings(&mut self, id: FactId) -> Vec<(Sym, u32, Vec<PremRef>)> {
        if !self.prov.no_witness || self.lat.has_cells() {
            return self.store.firings_ranked(&self.h, id, &mut self.why.heights);
        }
        let mut fs = self.store.firings(id);
        for w in self.firings_again(id) {
            if !fs.iter().any(|f| f.0 == w.0 && f.2 == w.2) {
                fs.push(w);
            }
        }
        self.store.rank_firings(&self.h, fs, &mut self.why.heights)
    }

    fn firings_again(&mut self, id: FactId) -> Vec<(Sym, u32, Vec<PremRef>)> {
        let rec = self.store.rec(id);
        if is_kernel_ledger(&self.h, rec.persp) {
            return Vec::new();
        }
        let args = self.store.args(id).to_vec();
        let rules: Vec<Rc<ERule>> = self
            .rules
            .iter()
            .filter(|r| r.safe && r.clause.head.rel == rec.rel && r.clause.head.temporal != Temporal::Next)
            .cloned()
            .collect();
        let saved = (self.steps, self.rows, self.peak_rows, self.budget, self.space);
        (self.budget, self.space) = (i64::MAX, i64::MAX);
        self.demand.refinding = true;
        let tick = self.store.tick;
        let mut out = Vec::new();
        for r in rules {
            let head = &r.clause.head;
            let Some(s) = unify(&self.h, head.persp, Term::atom(rec.persp), &Subst::default())
                .and_then(|s| unify_all(&self.h, &head.args, &args, &s))
            else {
                continue;
            };
            // the plan was made for nothing bound; with the head bound another
            // order is cheaper, and the premises go back to the plan's order
            let mut bound = Vec::new();
            for t in head.args.iter().chain([&head.persp]) {
                self.h.vars_of(*t, &mut bound);
            }
            let touches = |b: &BodyElem, bound: &[Sym]| {
                let mut vs = Vec::new();
                b.vars(&self.h, &mut vs);
                matches!(b, BodyElem::Pos(_)) && vs.iter().any(|v| bound.contains(v))
            };
            let mut rest: Vec<usize> = (0..r.plan.len()).collect();
            let mut order = Vec::new();
            while !rest.is_empty() {
                let k = rest
                    .iter()
                    .take_while(|&&i| !matches!(r.plan[i], BodyElem::Agg(_)))
                    .position(|&i| touches(&r.plan[i], &bound));
                let i = rest.remove(k.unwrap_or(0));
                r.plan[i].vars(&self.h, &mut bound);
                order.push(i);
            }
            let body: Vec<BodyElem> = order.iter().map(|i| r.plan[*i].clone()).collect();
            if let Ok(sols) = self.solve_body(&body, s, 0, None, Some(r.id)) {
                for sol in sols {
                    let mut prems = sol.prems.clone();
                    for (k, i) in order.iter().enumerate() {
                        prems[*i] = sol.prems[k];
                    }
                    self.settle_negs(&r, &mut prems, &sol.s);
                    out.push((r.id, tick, prems));
                }
            }
        }
        (self.steps, self.rows, self.peak_rows, self.budget, self.space) = saved;
        self.demand.refinding = false;
        out
    }

    /// A LATTICE FACT IS ITS CELL: the value, and its members — every firing
    /// that reaches it, canonical, a digest of `members` at the top and the
    /// canonical member alone below it.
    fn render_lattice(&mut self, id: FactId, key: &str, op: AggOp, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        if op.is_join() {
            return self.render_join(id, key, op, indent, o, next);
        }
        let pad = "  ".repeat(indent);
        let members = match self.best_members(id) {
            Ok(m) => m,
            Err(e) => return next.push(WhyTask::Line(format!("{pad}{key} [{}: {e:?}]", self.lat_label(self.store.rec(id).rel, op)))),
        };
        let n = members.len();
        next.push(WhyTask::Line(format!(
            "{pad}{key} [{}: {n} member{}{}]",
            self.lat_label(self.store.rec(id).rel, op),
            plural(n),
            if brk!("lattice_why_ghost_unmarked" => true; self.store.alive(id)) { "" } else { "; an earlier value, improved on since" }
        )));
        let limit = if brk!("lattice_why_one_member" => true; indent == 0) { brk!("lattice_why_one_member" => 1; o.members) } else { 1 };
        self.member_lines(members, limit, indent, o, next);
    }

    /// The members of a best-valued fact, `limit` of them, each with its premises below it.
    fn member_lines(&self, members: Vec<(u32, Sym, u32, Vec<PremRef>)>, limit: usize, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        let (pad, n) = ("  ".repeat(indent), members.len());
        for (i, (hgt, rule, tick, prems)) in members.into_iter().enumerate() {
            if i >= limit {
                if indent == 0 {
                    next.line(format!("{pad}  [{} more members: why all {}]", n - limit, o.query));
                }
                break;
            }
            next.line(format!("{pad}  #{} h={hgt} <= {} @tick {tick}", i + 1, self.h.name(rule)));
            for pr in prems {
                next.push(WhyTask::Prem(pr, indent + 2));
            }
        }
    }

    /// A SUBSUMPTIVE FACT'S ANTICHAIN WITNESS: its members (the firings that
    /// reach it, a Best, well-founded and over final values where those
    /// found it), its place in the front of its cell, and every value given
    /// to the cell that it dominates, each with the dominance rule that says
    /// so. A value dominated since, read as history by a member, says so.
    fn render_sub(&mut self, id: FactId, key: &str, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        let pad = "  ".repeat(indent);
        let rec = self.store.rec(id);
        let args = self.store.args(id).to_vec();
        let k = self.lat.sub(rec.rel).keylen;
        let ck: LatKey = (rec.rel, rec.persp, args[..k].into());
        let members = match self.best_members(id) {
            Ok(m) => m,
            Err(e) => return next.push(WhyTask::Line(format!("{pad}{key} [subsumption: {e:?}]"))),
        };
        let n = members.len();
        let live = brk!("dominance_why_ghost_unmarked" => true; self.store.alive(id));
        let place = if live {
            let front = self.lat.sub_front(&self.h, &mut self.store, rec.rel, rec.persp, &args[..k]);
            let at = front.iter().position(|f| *f == id).map_or(0, |i| i + 1);
            format!("{at} of {} in the front of its cell", front.len())
        } else {
            let by = self.lat.pass.sub_beaten.get(&(ck.clone(), args[k..].into())).cloned();
            match by {
                Some(v) => {
                    let t = fact_key(&self.h, rec.rel, rec.persp, &Self::sub_args(&ck, &v));
                    format!("an earlier value, dominated since by {t}")
                }
                None => "an earlier value, dominated since".to_string(),
            }
        };
        next.push(WhyTask::Line(format!("{pad}{key} [subsumption: {n} member{}; {place}]", plural(n))));
        let limit = if brk!("dominance_why_one_member" => true; indent == 0) { brk!("dominance_why_one_member" => 1; o.members) } else { 1 };
        self.member_lines(members, limit, indent, o, next);
        if indent == 0 && live {
            let mut beat: Vec<(String, Sym)> = self
                .lat.pass.sub_by_of
                .get(&id)
                .into_iter()
                .flatten()
                .filter_map(|v| {
                    let (_, r) = self.lat.pass.sub_by.get(&(ck.clone(), v.clone())).filter(|(f, _)| *f == id)?;
                    let t = fact_key(&self.h, ck.0, ck.1, &Self::sub_args(&ck, v));
                    Some((t, *r))
                })
                .collect();
            beat.sort_by(|a, b| cmp_js(&a.0, &b.0));
            let shown = brk!("dominance_why_beaten_off" => 0; o.members);
            for (i, (t, r)) in beat.iter().enumerate() {
                if i >= shown {
                    next.line(format!("{pad}  [{} more values it dominates: why all {}]", beat.len() - shown, o.query));
                    break;
                }
                next.line(format!("{pad}  dominates {t} by {}", self.h.name(*r)));
            }
        }
    }

    /// "lattice min", or "tag tropical" for the order lattice a tag is.
    fn lat_label(&self, rel: Sym, op: AggOp) -> String {
        if op == AggOp::Dominance {
            return "subsumption".to_string();
        }
        match brk!("tag_label_lattice" => None; self.lat.algebra(rel).tag) {
            Some((_, a)) => format!("tag {}", a.name()),
            None => format!("lattice {}", op.name()),
        }
    }

    /// A COUNTING TAG'S FACT IS THE SUM OF ITS DERIVATIONS: each a fact of
    /// `p@count` explained by the firing that derived it, the count it
    /// contributes first; a digest of `members` at the top, the first below.
    fn render_counting(&mut self, id: FactId, key: &str, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        let pad = "  ".repeat(indent);
        let Some((rule, tick, prems)) = self.why_witness(id) else {
            return next.push(WhyTask::Line(format!("{pad}{key} [past tick]")));
        };
        let Some(c) = prems.iter().find_map(|p| if let Prem::Cell(c) = p.kind() { Some(c) } else { None }) else {
            return next.push(WhyTask::Line(format!("{pad}{key} [tag counting] <= {} @tick {tick}", self.h.name(rule))));
        };
        let members = self.store.cell_members(c).to_vec();
        let n = members.len();
        next.push(WhyTask::Line(format!(
            "{pad}{key} [tag counting: the sum of {n} derivation{}] <= {} @tick {tick}",
            plural(n),
            self.h.name(rule)
        )));
        let limit = if indent == 0 { o.members } else { 1 };
        for (i, m) in members.iter().enumerate() {
            if i >= limit {
                next.line(if indent == 0 {
                    format!("{pad}  [{} more derivations: why all {}]", n - limit, o.query)
                } else {
                    format!("{pad}  [{} more derivation{}]", n - limit, plural(n - limit))
                });
                break;
            }
            let ps = self.store.member_prems(m).to_vec();
            let v = ps.iter().find_map(|p| if let Prem::Fact(f) = p.kind() { self.store.args(f).last().copied() } else { None });
            let mut vs = String::new();
            if let Some(v) = v {
                self.h.canon_term(v, &mut vs);
            }
            next.line(format!("{pad}  #{} x{vs} h={}", i + 1, m.height));
            for p in ps {
                self.render_member_prem(c, p, indent + 2, next);
            }
        }
    }

    /// A JOIN FACT IS ITS COVER: the contributions whose join it is, each a
    /// fact of `L@join` explained by the firing that contributed it, a digest
    /// of `members` at the top and the first alone below it. A value since
    /// widened is the join of the value before it and one contribution.
    fn render_join(&mut self, id: FactId, key: &str, op: AggOp, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        let pad = "  ".repeat(indent);
        let firings = self.store.firings(id);
        let Some((rule, tick, prems)) = firings.into_iter().min_by(|a, b| a.2.len().cmp(&b.2.len()).then(a.1.cmp(&b.1))) else {
            return next.push(WhyTask::Line(format!("{pad}{key} [past tick]")));
        };
        let facts = fact_prems(&prems);
        let _ = self.store.heights(&facts, &mut self.memo.height_memo);
        let live = brk!("join_why_ghost_unmarked" => true; self.store.alive(id));
        let n = if live { facts.len() } else { facts.iter().filter(|f| self.lat.algebra(self.store.rec(**f).rel).join_of.is_some()).count() };
        let what = if live {
            format!("a cover of {n} contribution{}", plural(n))
        } else if prems.len() == 2 {
            "an earlier value, improved on since: the join of the value before it and a contribution".to_string()
        } else {
            "an earlier value, improved on since: its first contribution".to_string()
        };
        next.push(WhyTask::Line(format!("{pad}{key} [lattice {}: {what}] <= {} @tick {tick}", op.name(), self.h.name(rule))));
        let limit = if !live {
            facts.len()
        } else if brk!("join_why_one_member" => true; indent == 0) {
            brk!("join_why_one_member" => 1; o.members)
        } else {
            1
        };
        for (i, f) in facts.iter().enumerate() {
            if i >= limit {
                next.line(if indent == 0 {
                    format!("{pad}  [{} more contributions: why all {}]", facts.len() - limit, o.query)
                } else {
                    format!("{pad}  [{} more contribution{}]", facts.len() - limit, plural(facts.len() - limit))
                });
                break;
            }
            let h = self.memo.height_memo.get(f).copied().unwrap_or(0);
            let v = *self.store.args(*f).last().unwrap();
            let vs = self.h.canon(v);
            next.line(format!("{pad}  #{} {vs} h={h}", i + 1));
            next.push(WhyTask::Prem(PremRef::Fact(*f), indent + 2));
        }
    }

    /// A firing staged at the tick before its own, which read that tick: a
    /// rule's conclusion `@next`, a carried lattice value, a firing through a
    /// cell sealed in an earlier tick
    /// (f_a_plain_staged_firing_is_explained_in_the_tick_it_arrived_in).
    fn staged_firing(&self, rel: Sym, rule: Sym, tick: u32, prems: &[PremRef]) -> bool {
        brk!("plain_staged_why_present" => false; self.next_rules.contains(&rule))
            || self.carried.contains_key(&rel)
            || prems.iter().any(|p| matches!(p.kind(), Prem::Cell(c) if self.store.cell(c).tick < tick))
    }

    /// A PREMISE READ IN A PAST TICK: what a cell sealed at T, or a value
    /// staged at T, read is the fact of T, whatever the store holds under its
    /// key now. It is named with the rules that derived it at T (its frozen
    /// `derived_by` rows, which `retain_ticks` keeps while a live cell cites
    /// it) and not explained further: a tick's firings go with the tick.
    fn render_past(&mut self, pr: PremRef, t: u32, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        // a row of a closure answered from its tree, read at T: named by its frozen `derived_by` rows as a stored row is
        let vrow = match pr.kind() {
            Prem::VRow(k) if !brk!("vclosure_past_row_present" => true; false) => self.vrow_entry(k).map(|(ci, b, a, d)| (self.vc.vclosures[ci].rel, b, vec![a, d])),
            _ => None,
        };
        let row = match pr.kind() {
            Prem::Fact(f) => Some((self.store.rec(f).rel, self.store.rec(f).persp, self.store.args(f).to_vec())),
            _ => vrow,
        };
        let Some((rel, persp, args)) = row else {
            // A NEGATED PREMISE of a staged firing held in the tick it was
            // read: the arrival tick's store (an undefined row, a whynot) says
            // nothing about it, so it is the bare claim, no demonstration.
            if let Prem::Neg(k) = pr.kind() {
                if brk!("staged_neg_arrival" => false; true) {
                    let key = self.h.name(k).to_string();
                    return next.line(format!("{}not {key} [finite failure]", "  ".repeat(indent)));
                }
            }
            return self.render_prem(pr, indent, o, next);
        };
        let key = fact_key(&self.h, rel, persp, &args);
        let ft = fact_term(&mut self.h, &self.v, rel, persp, &args);
        if self.why.past_rows.is_none() {
            let mut by: HashMap<(Term, i64), Vec<Sym>> = HashMap::new();
            for d in self.store.rel_all(&self.h, self.v.derived_by) {
                self.why.scans += 1;
                let a = self.store.args(d);
                if let (Some(rule), Some(t)) = (a[1].as_atom(), a[2].as_int()) {
                    by.entry((a[0], t)).or_default().push(rule);
                }
            }
            self.why.past_rows = Some(by);
        }
        let mut rules: Vec<String> = self.why.past_rows.as_ref().and_then(|by| by.get(&(ft, t as i64))).map_or(Vec::new(), |rs| {
            rs.iter().map(|x| self.h.name(*x).to_string()).collect()
        });
        rules.sort_by(|a, b| cmp_js(a, b));
        let pad = "  ".repeat(indent);
        next.line(if rules.is_empty() {
            format!("{pad}{key} [past tick]")
        } else {
            format!("{pad}{key}  <= {} @tick {t} [past tick]", rules.join(", "))
        });
    }

    /// One premise of a firing, at `indent`.
    fn render_prem(&mut self, pr: PremRef, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        match pr.kind() {
            Prem::Fact(f) => next.push(WhyTask::Fact(f, indent)),
            Prem::Neg(k) => {
                let key = self.h.name(k).to_string();
                // `not p` over an undefined p did not fail, it never settled:
                // p's own row is the explanation.
                if let Some(&u) = self.why.unk.as_ref().and_then(|c| c.index.get(&key)) {
                    next.line(format!("{}not {key} [undefined]", "  ".repeat(indent)));
                    next.push(WhyTask::Fact(u, indent + 1));
                    return;
                }
                next.line(format!("{}not {key} [finite failure]", "  ".repeat(indent)));
                // WHY INLINES THE SINGLE-STEP whynot, because a negation that
                // held is a claim and `[finite failure]` alone is the claim
                // without its evidence. A key carrying a variable is not a
                // literal anybody can ask, so it is left bare.
                if !key.contains('?') {
                    if let Some(sub) = self.neg_demo(&key) {
                        let pad = "  ".repeat(indent + 1);
                        next.line(sub.lines().map(|l| format!("{pad}{l}")).collect::<Vec<_>>().join("\n"));
                    }
                }
            }
            Prem::Bi(d) => next.line(format!("{}{} [builtin]", "  ".repeat(indent), self.h.name(d))),
            Prem::VRow(k) => self.render_vrow(k, indent, o, next),
            // AN AGGREGATE PREMISE IS ITS CELL: what it folded, what it
            // sealed, and its members, each explained in turn. A digest of
            // `WHY_MEMBERS` by default; `why all` prints every one.
            // A QUORUM: the first N members, canonical, and nothing sealed —
            // a threshold reached stays reached however its input grows.
            Prem::Cell(c) if self.store.cell(c).op == AggOp::AtLeast => {
                let r = self.store.cell(c).clone();
                let head = self.h.name(r.desc).to_string();
                let id = self.why.why_cell_id(&head, c);
                if !brk!("why_dag_cell_off" => true; self.why.done.insert((true, c))) {
                    return next.line(format!("{}{head} [above]{id}", "  ".repeat(indent)));
                }
                let members = self.store.cell_members(c).to_vec();
                let n = members.len();
                next.line(format!(
                    "{}{head} [quorum: the first {n} member{}]{id}",
                    "  ".repeat(indent),
                    plural(n)
                ));
                for (i, m) in members.iter().enumerate() {
                    if i == o.members {
                        next.line(format!("{}[{} more members: why all {}]", "  ".repeat(indent + 1), n - o.members, o.query));
                        break;
                    }
                    next.line(format!("{}#{} {} h={}", "  ".repeat(indent + 1), i + 1, tuple_text(&self.h, &m.proj), m.height));
                    for p in self.store.member_prems(m).to_vec() {
                        self.render_member_prem(c, p, indent + 2, next);
                    }
                    self.render_alt_derivations(c, m, i, indent + 1, o, next);
                }
            }
            Prem::Cell(c) => {
                let r = self.store.cell(c).clone();
                let value = self.store.cell_value_text(&self.h, c);
                let head = format!("{} = {value}", self.h.name(r.desc));
                let id = self.why.why_cell_id(&head, c);
                if !brk!("why_dag_cell_off" => true; self.why.done.insert((true, c))) {
                    return next.line(format!("{}{head} [above]{id}", "  ".repeat(indent)));
                }
                let seals: Vec<String> =
                    self.store.cell_seals(c).iter().map(|x| format!("{}@{}", self.h.name(x.rel), x.round)).collect();
                let members = self.store.cell_members(c).to_vec();
                let n = members.len();
                let what = if let Some(by) = self.memo.cell_decided.get(&c) {
                    let known = if n == 0 { "no member known".to_string() } else { format!("{n} known member{}", plural(n)) };
                    format!("{known}, the same under every value of {by}")
                } else if n == 0 {
                    brk!("empty_text" => format!("{n} members"); "empty group".to_string())
                } else {
                    format!("{n} member{}", plural(n))
                };
                next.line(brk!("no_sealed_text" => format!(
                    "{}{head} [aggregate: {what}]{}{id}",
                    "  ".repeat(indent),
                    seals.join(", ")
                ); format!(
                    "{}{head} [aggregate: {what}, sealed {}]{id}",
                    "  ".repeat(indent),
                    seals.join(", ")
                )));
                for (i, m) in members.iter().enumerate() {
                    if brk!("digest_off" => false && i >= o.members; i >= o.members) {
                        next.line(format!("{}[{} more members: why all {}]", "  ".repeat(indent + 1), n - o.members, o.query));
                        break;
                    }
                    next.line(format!("{}#{} {} h={}", "  ".repeat(indent + 1), i + 1, tuple_text(&self.h, &m.proj), m.height));
                    for p in self.store.member_prems(m).to_vec() {
                        self.render_member_prem(c, p, indent + 2, next);
                    }
                    self.render_alt_derivations(c, m, i, indent + 1, o, next);
                }
            }
        }
    }

    /// `why all`: the member's other derivations, each under its own line,
    /// after the canonical one `why` shows alone.
    fn render_alt_derivations(&mut self, c: CellId, m: &Member, i: usize, indent: usize, o: &WhyOpts, next: &mut Vec<WhyTask>) {
        if o.members != usize::MAX || brk!("why_all_one_derivation" => true; false) {
            return;
        }
        let alts: Vec<Vec<PremRef>> = self.store.member_derivs(m).skip(1).map(|d| d.to_vec()).collect();
        for (k, ps) in alts.into_iter().enumerate() {
            next.line(format!("{}#{}.{} {} [another derivation]", "  ".repeat(indent), i + 1, k + 2, tuple_text(&self.h, &m.proj)));
            for p in ps {
                self.render_member_prem(c, p, indent + 1, next);
            }
        }
    }

    /// A member's premise: of the present tick, or of the tick the cell was
    /// sealed in, when a conclusion carried it across a boundary.
    fn render_member_prem(&mut self, c: CellId, p: PremRef, indent: usize, next: &mut Vec<WhyTask>) {
        let t = self.store.cell(c).tick;
        if brk!("cell_why_present" => false; t < self.store.tick) {
            next.push(WhyTask::Past(p, t, indent));
        } else {
            next.push(WhyTask::Prem(p, indent));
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

    /// The single-step whynot a why inlines under a negation that held, its variables numbered on from the why's.
    pub fn neg_demo_text(&mut self, key: &str) -> Option<String> {
        self.neg_demo(key)
    }

    fn neg_demo(&mut self, key: &str) -> Option<String> {
        let lit = self.parse_lit(key).ok()?;
        let b = WhynotBounds { max_depth: 1, max_nodes: 64, all: true };
        self.whynot_at(&lit, &b, None).ok().map(|(_, t)| t)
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
        if t == self.unk.unknown_value {
            return "_".into();
        }
        if matches!(t.kind(), TermK::Func(i) if self.h.fname(i) == self.v.s_lbl) {
            return format!("_[{}]", self.label_text(t));
        }
        if let Some((l, ex, _)) = self.unk_parts(t) {
            let ex = if ex.is_empty() { String::new() } else { format!(" != {}", ex.iter().map(|x| self.shown(*x)).collect::<Vec<_>>().join(", ")) };
            return format!("_[{}{ex}]", self.label_text(l));
        }
        if let Some((l, d, cases, _)) = self.by_parts(t) {
            let cs: Vec<String> = cases.iter().map(|(c, v)| format!("{} -> {}", self.shown(*c), self.shown(*v))).collect();
            return format!("[{}: {}, else {}]", self.label_text(l), cs.join(", "), self.shown(d));
        }
        match t.kind() {
            TermK::Atom(a) if self.h.name(a) == "$nil" => "[]".into(),
            TermK::Func(i) if self.h.name(self.h.fname(i)) == "$cons" => {
                let mut xs = Vec::new();
                let mut l = t;
                while let TermK::Func(j) = l.kind() {
                    if self.h.name(self.h.fname(j)) != "$cons" {
                        break;
                    }
                    xs.push(self.shown(self.h.fargs(j)[0]));
                    l = self.h.fargs(j)[1];
                }
                format!("[{}]", xs.join(", "))
            }
            TermK::Func(i) => format!(
                "{}({})",
                self.h.name(self.h.fname(i)),
                self.h.fargs(i).iter().map(|a| self.shown(*a)).collect::<Vec<_>>().join(", ")
            ),
            _ => {
                
                self.h.canon(t)
            }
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

    /// WHY A SHRUG: its row, then each root target it rests on with its own
    /// row, and a rule's text where the root is a rule (src/shrug.ts `shrugWhy`).
    pub fn shrug_why(&mut self, id: FactId) -> String {
        let mut lines = vec![self.shrug_line(id)];
        let own = self.store.args(id)[0];
        lines.extend(self.widened_lines(own, "  "));
        let m = self.store.args(id)[2];
        let from = self.h.intern("from");
        if let TermK::Func(i) = m.kind() {
            if self.h.fname(i) == from && self.h.fargs(i).len() == 1 {
                let roots = self.h.unlist(self.h.fargs(i)[0]);
                let rows = self.store.rel_persp(&self.h, self.v.shrug, self.v.kernel_persp);
                for root in roots {
                    for r in &rows {
                        if self.store.args(*r)[0] == root {
                            lines.push(format!("  root {}", self.shrug_line(*r)));
                        }
                    }
                    lines.extend(brk!("widen_why_root_bare" => Vec::new(); self.widened_lines(root, "    ")));
                    if let TermK::Func(j) = root.kind() {
                        if self.h.fname(j) == self.v.s_rule_hole {
                            if let Some(rid) = self.h.fargs(j)[0].as_atom() {
                                if let Some(rule) = self.rule_of(rid) {
                                    lines.push(format!("    {}", rule.canon));
                                }
                            }
                        }
                    }
                }
            }
        }
        lines.join("\n")
    }

    /// THE WIDENED WITNESS of a cell's hole: the declared N, each widening
    /// it took, the value before, the contribution, their join and what it
    /// was widened to, and the value it closed on, an enclosure of the least
    /// value and nothing more. Empty for any other target.
    fn widened_lines(&self, marker: Term, pad: &str) -> Vec<String> {
        let Some((val, steps, narrowed)) = self.lat.pass.widened_marks.get(&marker) else { return Vec::new() };
        let n = match marker.kind() {
            TermK::Func(i) => self.h.fargs(i)[0].as_atom().and_then(|r| self.lat.algebra(r).widen).unwrap_or(0),
            _ => 0,
        };
        let mut out = vec![format!(
            "{pad}[widened: after {n} improvement{} each end the join moved went to the next bound its rules write, or to its infinity; the least value lies within {}, which is an over-approximation of it]",
            plural(n as usize),
            self.shown(*val)
        )];
        let shown: Vec<&[Term; 4]> = brk!("widen_why_one_step" => steps.iter().take(1).collect(); steps.iter().collect());
        for [old, c, joined, wide] in shown {
            out.push(format!(
                "{pad}  {} joined with {} is {}, widened to {}",
                self.shown(*old),
                self.shown(*c),
                self.shown(*joined),
                self.shown(*wide)
            ));
        }
        let shown: Vec<&[Term; 3]> = brk!("narrow_why_bare" => Vec::new(); narrowed.iter().collect());
        for [before, fresh, after] in shown {
            out.push(format!(
                "{pad}  narrowed {} to {} by {}, the join of what its rules contribute from it",
                self.shown(*before),
                self.shown(*after),
                self.shown(*fresh)
            ));
        }
        out
    }

    /// `Rofl.whynot` (src/api.ts:927): the demonstration that a literal fails.
    /// Returns `(holds, text)` — a literal that HOLDS is not an error, it is
    /// the answer, and the caller is told so in the same shape.
    ///
    /// `shown` as in `why_text`: a plain world says the literal holds in the
    /// caller's own words. Renaming counts from zero, as there.
    pub fn whynot_text(&mut self, lit: &Lit, b: &WhynotBounds, shown: Option<&str>) -> Result<(bool, String), Halt> {
        let saved = std::mem::replace(&mut self.rename_counter, 0);
        let asking = std::mem::replace(&mut self.demand.asking, true);
        let r = self.questioned(|e| e.whynot_at(lit, b, shown));
        self.demand.asking = asking;
        self.demand.asked.clear();
        self.demand.trail.clear();
        self.demand.forget_asked(&mut self.store);
        self.rename_counter = saved;
        r
    }

    fn whynot_at(&mut self, lit: &Lit, b: &WhynotBounds, shown: Option<&str>) -> Result<(bool, String), Halt> {
        let mut ctx = WnCtx::new(b, HashSet::new());
        let s = Subst::default();
        self.demand.asked.clear();
        let found = self.match_premise(lit, &s, 0, None)?;
        if !found.is_empty() {
            let k = self.lit_key(lit, &s);
            if let Some(table) = self.held_by_file(lit, &k, &found) {
                return Ok((true, table));
            }
            let k = match shown {
                Some(q) if self.plain => q.to_string(),
                _ => k,
            };
            return Ok((true, format!("{k} holds; nothing to demonstrate")));
        }
        let k = self.lit_key(lit, &s);
        let mut lines = vec![format!("whynot {k}:")];
        let asked = std::mem::take(&mut self.demand.asked);
        // the plain explainer knows no lattice, counting or unknown tuple
        if self.plain {
            ctx.path.insert(self.cycle_key(lit));
            return self.whynot_plain(lit, k, lines, asked, &mut ctx);
        }
        if let Some(more) = brk!("lattice_whynot_plain" => None::<Vec<String>>; self.whynot_lattice(lit)?) {
            lines.extend(more);
            return Ok((false, lines.join("\n")));
        }
        if let Some(more) = brk!("count_whynot_plain" => None::<Vec<String>>; self.whynot_counting(lit)?) {
            lines.extend(more);
            return Ok((false, lines.join("\n")));
        }
        let path = brk!("lattice_whynot_tuple_plain" => None::<Vec<String>>; self.whynot_unknown(lit));
        // A SHRUG IS NOT A FAILURE: no answer, and why, before the premises
        // it rests on (docs/aggregates.md, "Shrugs, as built")
        let sh = brk!("shrug_whynot_as_failure" => Vec::new(); self.shrugs_of(lit));
        if !sh.is_empty() {
            lines[0] = format!("whynot {k}: no answer, a shrug");
            for (f, _) in sh {
                lines.push(self.shrug_why(f));
            }
        } else {
            self.asked_lines(&k, asked, &mut lines)?;
        }
        if let Some(more) = path {
            lines.extend(more);
            return Ok((false, lines.join("\n")));
        }
        ctx.path.insert(self.cycle_key(lit));
        lines.extend(self.explain_tree(lit, &mut ctx)?);
        Ok((false, lines.join("\n")))
    }

    /// AN OPEN QUESTION THAT HOLDS, OVER A CORPUS, IS A TABLE OF FILES: how many answers each file holds, read off
    /// the units, and the files that hold none. Why a file holds none is not walked here: a row opens when the
    /// question is asked in that file (`whynot_files`), which thaws it alone. An answer is of the file its first
    /// node names. None for a ground question, for a world whose facts name no file and for answers that name none.
    fn held_by_file(&mut self, lit: &Lit, k: &str, found: &[(Subst, PremRef)]) -> Option<String> {
        if self.h.is_ground(lit.persp) && lit.args.iter().all(|a| self.h.is_ground(*a)) {
            return None;
        }
        let mut key = String::new();
        let mut files: FxSet<String> = FxSet::default();
        for id in self.store.all_facts() {
            key.clear();
            self.store.write_key(&self.h, id, &mut key);
            if let Some(f) = volumes::first_file(&key) {
                files.insert(format!("n{f}"));
            }
        }
        if files.is_empty() {
            return None;
        }
        let mut files: Vec<String> = files.into_iter().collect();
        files.sort_unstable();
        let mut held: HashMap<String, usize> = HashMap::new();
        for (s, _) in found {
            let key = self.lit_key(lit, s);
            if let Some(f) = volumes::first_file(&key) {
                *held.entry(format!("n{f}")).or_default() += 1;
            }
        }
        // answers that name no file (a ledger's ids beside a scanned corpus) are no table of files
        if held.is_empty() {
            return None;
        }
        let none: Vec<&String> = files.iter().filter(|f| !held.contains_key(*f)).collect();
        let mut lines = vec![format!("{k} holds: {} answers in {} of {} files", found.len(), files.len() - none.len(), files.len())];
        let mut some: Vec<(&String, &usize)> = held.iter().collect();
        some.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (f, n) in some.iter().take(BY_FILE_SHOWN) {
            lines.push(format!("  {f}  {n}"));
        }
        if some.len() > BY_FILE_SHOWN {
            lines.push(format!("  ... and {} more files that hold answers", some.len() - BY_FILE_SHOWN));
        }
        if !none.is_empty() {
            lines.push(format!("  none in {} files:", none.len()));
            for f in none.iter().take(BY_FILE_SHOWN) {
                lines.push(format!("  {f}  0"));
            }
            if none.len() > BY_FILE_SHOWN {
                lines.push(format!("  ... and {} more files that hold none", none.len() - BY_FILE_SHOWN));
            }
            lines.push("  why a file holds none: ask again with --in and a node of the file".to_string());
        }
        Some(lines.join("\n"))
    }

    /// WHYNOT OF A LATTICE VALUE, where its cell holds another or is a hole:
    /// the value the cell holds, and every contribution its rules make at the
    /// key, none of which reaches the value asked about — which is why there
    /// is nothing better. `None` when the cell has no value and no hole, so
    /// the ordinary exploration says why nothing contributes.
    fn whynot_lattice(&mut self, lit: &Lit) -> Result<Option<Vec<String>>, Halt> {
        if self.lat.algebra(lit.rel).sub.is_some() {
            return self.whynot_sub(lit);
        }
        let Some((n, op)) = self.lat.algebra(lit.rel).cell else { return Ok(None) };
        let Some(persp) = self.ground_persp(lit, n) else { return Ok(None) };
        let key = &lit.args[..n - 1];
        let cell = fact_key(&self.h, lit.rel, persp, key);
        if let Some((m, u, rs)) = self.first_hole(lit, persp, key)? {
            let mut lines = vec![format!("  {cell} has no value: hole({rs}) [{}]", self.lat_label(lit.rel, op))];
            lines.extend(brk!("widen_whynot_bare" => Vec::new(); self.widened_lines(m, "  ")));
            brk!("lattice_whynot_no_path" => (); lines.extend(self.unknown_path(&u)?));
            return Ok(Some(lines));
        }
        let Some(held) = self.held_value(lit, n)? else { return Ok(None) };
        let (hs, ws) = (self.h.canon(held), self.h.canon(lit.args[n - 1]));
        if op.is_join() {
            let mut lines = vec![format!("  {cell} is a lattice cell ({}) holding {hs} [lattice]", op.name())];
            let contribs = self.lattice_contributions(lit.rel, persp, key, op)?;
            let below = match op.join_canon(&mut self.h, &self.v, &mut self.lat.pass.join_keys, lit.args[n - 1]) {
                Ok(w) => self.join_leq(op, w, held)?,
                Err(_) => {
                    lines.push(format!("  {ws} is no value of {}: {}", op.name(), self.h.name(self.v.agg_type_reason)));
                    return Ok(Some(lines));
                }
            };
            if brk!("join_whynot_below" => !below; below) {
                lines.push(format!("  {ws} is not its value: {} joins every contribution, and they join to {hs}", op.name()));
            } else {
                lines.push(format!(
                    "  {ws} would widen it, and no contribution reaches it: {} contribution{}, joined {hs}",
                    contribs.len(),
                    plural(contribs.len())
                ));
            }
            capped(&mut lines, contribs.iter().map(|c| &c.1), 8, "contributions");
            return Ok(Some(lines));
        }
        let better = match (op.lift(&self.v, held), op.lift(&self.v, lit.args[n - 1])) {
            (Ok(a), Ok(b)) => matches!(op.insert(&self.v, Some(a), b), Ok(Step::Improved(_))),
            _ => false,
        };
        let mut lines = vec![match self.lat.algebra(lit.rel).tag {
            Some((_, a)) => format!("  {cell} is a tag cell ({}) holding {hs} [tag]", a.name()),
            None => format!("  {cell} is a lattice cell ({}) holding {hs} [lattice]", op.name()),
        }];
        let contribs = self.lattice_contributions(lit.rel, persp, key, op)?;
        if better {
            lines.push(format!(
                "  {ws} would improve it, and no contribution reaches {ws}: {} contribution{}, the best {hs}",
                contribs.len(),
                plural(contribs.len())
            ));
        } else {
            let keeper = self.lat.algebra(lit.rel).tag.map_or(op.name(), |(_, a)| a.name());
            lines.push(format!("  {ws} is not its value: {keeper} keeps the best contribution, {hs}"));
        }
        capped(&mut lines, contribs.iter().map(|c| &c.1), 8, "contributions");
        Ok(Some(lines))
    }

    /// WHYNOT OF A SUBSUMPTIVE VALUE (docs/aggregates.md, "Subsumption, as
    /// built"): a cell with no value says its hole (a conflict its parties);
    /// a value given and dominated names the member of the front that
    /// dominates it and the rule that says so; one never given says whether
    /// the front would dominate it, and lists what the rules give at the key.
    /// `None` when the cell has no front and no hole.
    fn whynot_sub(&mut self, lit: &Lit) -> Result<Option<Vec<String>>, Halt> {
        let sub = self.lat.sub(lit.rel).clone();
        let Some(persp) = self.ground_persp(lit, sub.arity) else { return Ok(None) };
        let k = sub.keylen;
        let key = &lit.args[..k];
        let cell = fact_key(&self.h, lit.rel, persp, key);
        if let Some((m, u, rs)) = self.first_hole(lit, persp, key)? {
            let mut lines = vec![format!("  {cell} has no value: hole({rs}) [{}]", self.lat_label(lit.rel, AggOp::Dominance))];
            if let Some(ps) = self.lat.pass.conflict_marks.get(&m).cloned() {
                let mut ts: Vec<String> = ps.iter().map(|t| self.shown(*t)).collect();
                ts.sort();
                lines.push(format!("  its dominance is no order over {}", ts.join(", ")));
            }
            brk!("lattice_whynot_no_path" => (); lines.extend(self.unknown_path(&u)?));
            return Ok(Some(lines));
        }
        let front = self.lat.sub_front(&self.h, &mut self.store, lit.rel, persp, key);
        if front.is_empty() {
            return Ok(None);
        }
        let fronts: Vec<String> = front.iter().map(|f| self.store.key(&self.h, *f)).collect();
        let ws = fact_key(&self.h, lit.rel, persp, &lit.args);
        let mut lines = vec![format!("  {cell} is a subsumption cell; its front is {}", fronts.join(", "))];
        let ck: LatKey = (lit.rel, persp, key.into());
        let given = self.lat.pass.sub_by.get(&(ck, lit.args[k..].into())).copied().filter(|(f, _)| self.store.alive(*f));
        if let Some((by, rule)) = brk!("dominance_whynot_plain" => None; given) {
            let canon = sub.doms.iter().find(|(d, _)| d.id == rule).map(|(d, _)| d.canon.clone()).unwrap_or_default();
            lines.push(format!("  {ws} was given, and is dominated by {}: {} ({canon})", self.store.key(&self.h, by), self.h.name(rule)));
            return Ok(Some(lines));
        }
        // the questions the close would ask of it, in its order
        // (`sub_admit`, `sub_check`): of itself, then of it against each
        // member and each member against it
        let mut asks: Vec<(Option<FactId>, bool)> = vec![(None, true)];
        asks.extend(front.iter().map(|f| (Some(*f), true)));
        asks.extend(front.iter().map(|f| (Some(*f), false)));
        let mut by: Option<(FactId, Sym)> = None;
        let mut beats: Option<(FactId, Sym)> = None;
        for (f, lower) in asks {
            let a = f.map_or_else(|| lit.args.clone(), |f| self.store.args(f).to_vec());
            if lower && f.is_some() && by.is_some() {
                continue;
            }
            let v = if lower { self.dominated_as(lit.rel, &lit.args, &a, false)? } else { self.dominated_as(lit.rel, &a, &lit.args, false)? };
            let with = f.map_or_else(|| "itself".to_string(), |f| self.store.key(&self.h, f));
            match brk!("dominance_whynot_unasked" => DomV::No; v) {
                DomV::No => {}
                DomV::Yes(rule) => match f {
                    None => {
                        lines.push(format!(
                            "  no rule gives {ws}, and it dominates itself by {}: given, its cell would be a conflict, dominance_cycle",
                            self.h.name(rule)
                        ));
                        return Ok(Some(lines));
                    }
                    Some(f) if lower => by = Some((f, rule)),
                    Some(f) => {
                        beats.get_or_insert((f, rule));
                    }
                },
                DomV::Fault(reason, rule) => {
                    lines.push(format!(
                        "  no rule gives {ws}; given, its cell would be a hole, {}: comparing it with {with} faults in {}",
                        self.h.name(reason),
                        self.h.name(rule)
                    ));
                    return Ok(Some(lines));
                }
                DomV::Unknown(u, rule) => {
                    let ut = self.unknown_shown(&u);
                    lines.push(format!(
                        "  no rule gives {ws}; given, its cell would not be known: comparing it with {with} in {} reads {ut}, which is not known",
                        self.h.name(rule)
                    ));
                    return Ok(Some(lines));
                }
            }
        }
        if let Some((f, rule)) = by {
            let tail = match beats {
                Some((g, r)) => format!(
                    ", and it dominates {} by {}: given, its cell would be a conflict, dominance_intransitive",
                    self.store.key(&self.h, g),
                    self.h.name(r)
                ),
                None => String::new(),
            };
            lines.push(format!("  no rule gives {ws}, and it would be dominated by {}: {}{tail}", self.store.key(&self.h, f), self.h.name(rule)));
            return Ok(Some(lines));
        }
        let contribs = self.lattice_contributions(lit.rel, persp, key, AggOp::Dominance)?;
        lines.push(format!(
            "  {ws} would join the front, and no rule gives it: {} value{} given at the key",
            contribs.len(),
            plural(contribs.len())
        ));
        capped(&mut lines, contribs.iter().map(|c| &c.1), 8, "values");
        Ok(Some(lines))
    }

    /// WHYNOT OF A COUNTING TAG'S VALUE, where its key holds another: the
    /// count it holds, and every derivation it adds. `None` when the key has
    /// no fact, so the ordinary exploration says why nothing derives it.
    fn whynot_counting(&mut self, lit: &Lit) -> Result<Option<Vec<String>>, Halt> {
        let Some(c) = self.lat.algebra(lit.rel).count else { return Ok(None) };
        let n = self.lat.algebra(lit.rel).tag.unwrap().0;
        let Some(persp) = self.ground_persp(lit, n) else { return Ok(None) };
        let Some(held) = self.held_value(lit, n)? else { return Ok(None) };
        let cell = fact_key(&self.h, lit.rel, persp, &lit.args[..n - 1]);
        let (hs, ws) = (self.h.canon(held), self.h.canon(lit.args[n - 1]));
        let mut derivs: Vec<String> = Vec::new();
        for f in self.store.rel_persp(&self.h, c, persp) {
            let a = self.store.args(f).to_vec();
            if a[..n - 1] != lit.args[..n - 1] {
                continue;
            }
            let rule = self.store.witness_of(&self.h, f, &mut Heights::default()).map(|w| self.h.name(w.rule).to_string()).unwrap_or_else(|| "a tick before".into());
            let t = self.h.canon(a[n]);
            derivs.push(format!("x{t} by {rule}"));
        }
        derivs.sort();
        let mut lines = vec![
            format!("  {cell} is a tag cell (counting) holding {hs} [tag]"),
            format!(
                "  {ws} is not its value: counting adds every derivation, and its {} derivation{} add to {hs}",
                derivs.len(),
                plural(derivs.len())
            ),
        ];
        capped(&mut lines, derivs.iter(), 8, "derivations");
        Ok(Some(lines))
    }

    /// src/api.ts `whynotStruct` past the literal that holds: a shrug, then
    /// the demonstration.
    fn whynot_plain(&mut self, lit: &Lit, k: String, mut lines: Vec<String>, asked: Vec<Unknown>, ctx: &mut WnCtx) -> Result<(bool, String), Halt> {
        let sh = self.shrugs_of(lit);
        if !sh.is_empty() {
            lines[0] = format!("whynot {k}: no answer, a shrug");
            for (f, _) in sh {
                lines.push(self.shrug_why(f));
            }
        } else {
            self.asked_lines(&k, asked, &mut lines)?;
        }
        lines.extend(self.explain_tree(lit, ctx)?);
        Ok((false, lines.join("\n")))
    }

    /// A LITERAL WHOSE UNFOLDING READ WHAT A HOLE LEFT UNKNOWN, and no shrug
    /// row names it: no answer, and each unknown it read with its path.
    fn asked_lines(&mut self, k: &str, asked: Vec<Unknown>, lines: &mut Vec<String>) -> Result<(), Halt> {
        if asked.is_empty() {
            return Ok(());
        }
        lines[0] = format!("whynot {k}: no answer, a shrug");
        let mut shown: Vec<(String, Unknown)> = asked.into_iter().map(|u| (self.unknown_shown(&u), u)).collect();
        shown.sort_by(|a, b| cmp_js(&a.0, &b.0));
        for (text, u) in shown {
            lines.push(format!("  it reads {text}, which is not known"));
            lines.extend(self.unknown_path(&u)?);
        }
        Ok(())
    }

    /// WHYNOT OF A TUPLE A HOLE LEFT UNKNOWN: not known to hold, and the
    /// path back to the fault. `None` when nothing unknown matches it, or
    /// when a plain hole's own conclusion does: its hole says why.
    fn whynot_unknown(&mut self, lit: &Lit) -> Option<Vec<String>> {
        if self.lat.algebra(lit.rel).is_cell_lit(lit.args.len()) {
            return None;
        }
        let u = self.read_unknown(lit, &Subst::default(), true)?;
        if self.lat.carry.plain.contains(&u) && matches!(self.lat.carry.unknown.get(&u), Some(None)) {
            return None;
        }
        let mut lines = vec![format!("  {} is not known to hold", self.unknown_shown(&u))];
        lines.extend(self.unknown_path(&u).ok()?);
        Some(lines)
    }

    /// The reason of the hole on `marker`, if there is one.
    fn ground_persp(&mut self, lit: &Lit, arity: usize) -> Option<Sym> {
        let persp = walk(&self.h, lit.persp, &Subst::default()).as_atom()?;
        (lit.args.len() == arity && lit.args.iter().all(|a| self.h.is_ground(*a))).then_some(persp)
    }

    /// The value the cell of a ground literal of arity `n` holds, whatever the literal asks for.
    fn held_value(&mut self, lit: &Lit, n: usize) -> Result<Option<Term>, Halt> {
        let vvar = Term::var(self.h.intern("?V"));
        let mut probe = lit.clone();
        probe.args[n - 1] = vvar;
        let Some((s2, _)) = self.match_premise(&probe, &Subst::default(), 0, None)?.into_iter().next() else { return Ok(None) };
        Ok(Some(resolve(&mut self.h, vvar, &s2)))
    }

    /// The hole under a cell, its marker and reason: the cell's own marker first, then its relation's.
    fn first_hole(&mut self, lit: &Lit, persp: Sym, key: &[Term]) -> Result<Option<(Term, Unknown, String)>, Halt> {
        let tick = Term::int(self.store.tick as i64);
        let kl = self.h.list(key);
        let markers = [
            self.h.mkf(self.v.s_lattice, &[Term::atom(lit.rel), Term::atom(persp), tick, kl]),
            self.h.mkf(self.v.s_lattice, &[Term::atom(lit.rel)]),
        ];
        let unknowns = [Unknown::Cell((lit.rel, persp, key.into())), Unknown::Rel(lit.rel)];
        for (m, u) in markers.into_iter().zip(unknowns) {
            if let Some(rs) = self.hole_reason(m)? {
                return Ok(Some((m, u, rs)));
            }
        }
        Ok(None)
    }

    fn hole_reason(&mut self, marker: Term) -> Result<Option<String>, Halt> {
        let rv = Term::var(self.h.intern("?R"));
        let hl = Lit { rel: self.v.hole, persp: Term::atom(self.v.kernel_persp), persp_explicit: true, args: vec![marker, rv], temporal: Temporal::Now };
        let Some((s2, _)) = self.match_premise(&hl, &Subst::default(), 0, None)?.into_iter().next() else { return Ok(None) };
        let r = resolve(&mut self.h, rv, &s2);
        let rs = self.h.canon(r);
        Ok(Some(rs))
    }

    /// WHERE A WITHDRAWN CELL'S HOLE CAME FROM: each step back to the unknown
    /// it was reached from, and the rule, to the fault behind them all.
    fn unknown_path(&mut self, u: &Unknown) -> Result<Vec<String>, Halt> {
        let mut lines = Vec::new();
        let mut cur = u.clone();
        let mut seen: HashSet<Unknown> = HashSet::new();
        while let Some(Some((from, rule))) = self.lat.carry.unknown.get(&cur).cloned() {
            if !seen.insert(cur.clone()) {
                break;
            }
            let what = match &from {
                Unknown::Cell((rel, p, key)) => {
                    let kl = self.h.list(key);
                    let tick = Term::int(self.store.tick as i64);
                    let m = self.h.mkf(self.v.s_lattice, &[Term::atom(*rel), Term::atom(*p), tick, kl]);
                    match self.hole_reason(m)? {
                        Some(r) => format!("which has no value: hole({r})"),
                        None => "whose value is not known".to_string(),
                    }
                }
                Unknown::Rel(rel) => {
                    let m = self.h.mkf(self.v.s_lattice, &[Term::atom(*rel)]);
                    match self.hole_reason(m)? {
                        Some(r) => format!("hole({r})"),
                        None => "none of them known".to_string(),
                    }
                }
                Unknown::Tuple(..) => "which is not known to hold".to_string(),
            };
            lines.push(format!("    reached by {} from {}, {what}", self.h.name(rule), self.unknown_shown(&from)));
            cur = from;
        }
        Ok(lines)
    }

    /// Every contribution the rules of a lattice relation make at one key,
    /// over the facts as they stand: `(value, "V <= rule: premises")`, best
    /// first. A rule with an aggregate in its body is named, not solved.
    fn lattice_contributions(&mut self, rel: Sym, persp: Sym, key: &[Term], op: AggOp) -> Result<Vec<(Term, String)>, Halt> {
        let rules: Vec<Rc<ERule>> = self
            .rules
            .iter()
            .filter(|r| r.clause.head.rel == rel && r.clause.head.temporal != Temporal::Next)
            .cloned()
            .collect();
        let mut out: Vec<(Option<crate::cell::Val>, String, Term, String)> = Vec::new();
        let arity = self.lat.algebra(rel).cell.map_or(key.len() + 1, |x| x.0);
        for r in rules {
            let rn = self.rename_clause(&r.clause);
            if rn.head.args.len() != arity {
                continue;
            }
            if rn.body.iter().any(|b| matches!(b, BodyElem::Agg(_))) {
                out.push((None, String::new(), Term::atom(self.v.a_false), format!("? <= {}: (an aggregate in its body)", self.h.name(r.id))));
                continue;
            }
            let mut s = unify(&self.h, rn.head.persp, Term::atom(persp), &Subst::default());
            for (i, k) in key.iter().enumerate() {
                let Some(cur) = s.take() else { break };
                s = unify(&self.h, rn.head.args[i], *k, &cur);
            }
            let Some(s0) = s else { continue };
            let plan = plan_body(&self.h, &rn).0;
            for sol in self.solve_body(&plan, s0, 0, None, None)? {
                let v = resolve(&mut self.h, rn.head.args[key.len()], &sol.s);
                let mut vs = String::new();
                for (i, a) in rn.head.args[key.len()..].iter().enumerate() {
                    if i > 0 {
                        vs.push_str(", ");
                    }
                    let t = resolve(&mut self.h, *a, &sol.s);
                    self.h.canon_term(t, &mut vs);
                }
                let prems: Vec<String> = sol
                    .prems
                    .iter()
                    .filter_map(|p| match p.kind() {
                        Prem::Fact(f) => Some(self.store.key(&self.h, f)),
                        Prem::Bi(d) => Some(self.h.name(d).to_string()),
                        Prem::Neg(k) => Some(format!("not {}", self.h.name(k))),
                        Prem::VRow(k) => Some(self.store.vrow_of.spelled(&self.h, k)),
                        Prem::Cell(_) => None,
                    })
                    .collect();
                let text = format!("{vs} <= {}: {}", self.h.name(r.id), prems.join(", "));
                out.push((op.lift(&self.v, v).ok(), vs, v, text));
            }
        }
        out.sort_by(|a, b| {
            let rank = |x: &Option<crate::cell::Val>, y: &Option<crate::cell::Val>| match (x, y) {
                (Some(p), Some(q)) => match op.insert(&self.v, Some(*q), *p) {
                    Ok(Step::Improved(_)) => std::cmp::Ordering::Less,
                    Ok(Step::Unchanged) => std::cmp::Ordering::Greater,
                    _ => std::cmp::Ordering::Equal,
                },
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            };
            rank(&a.0, &b.0).then_with(|| cmp_js(&a.3, &b.3))
        });
        out.dedup_by(|a, b| a.3 == b.3);
        Ok(out.into_iter().map(|(_, _, v, t)| (v, t)).collect())
    }

    /// WHERE A MODEL CONCLUDES WHAT NOTHING LOADED DOES (`unloaded`,
    /// src/aggeval.ts): read off its index of units, `unit_concludes(Unit, Rel)`,
    /// for a relation with neither a rule nor a fact here.
    fn unloaded(&mut self, rel: Sym) -> String {
        let index = self.h.intern("unit_concludes");
        let rows = self.store.rel_all(&self.h, index);
        if rows.is_empty() || !self.store.rel_all(&self.h, rel).is_empty() {
            return String::new();
        }
        let mut units: Vec<String> = rows
            .iter()
            .filter_map(|f| match self.store.args(*f) {
                [u, r] if r.as_atom() == Some(rel) => match u.kind() {
                    TermK::Str(s) | TermK::Atom(s) => Some(self.h.name(s).to_string()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        units.sort_by(|a, b| cmp_js(a, b));
        units.dedup();
        match units.len() {
            0 => ", and no unit of the model concludes it".into(),
            1 => format!(": {} concludes it and is not loaded", units[0]),
            _ => format!(": {} conclude it and are not loaded", units.join(", ")),
        }
    }

    /// One node: for every rule that could conclude the literal, the failing
    /// premise instances, each followed in turn (`explain_rule`).
    fn explain_failure(&mut self, lit: &Lit, level: usize, ctx: &mut WnCtx, next: &mut Vec<WnTask>) -> Result<(), Halt> {
        let pad = "  ".repeat(2 * level - 1);
        if let Some(lines) = self.explain_thawed(lit, level, ctx)? {
            next.extend(lines.into_iter().map(|(x, m)| WnTask::Line(x, m)));
            return Ok(());
        }
        ctx.nodes += 1;
        let rules: Vec<Rc<ERule>> = self
            .rules
            .iter()
            .chain(&self.alias_rules)
            .filter(|r| r.clause.head.rel == lit.rel)
            .cloned()
            .collect();
        if rules.is_empty() {
            let unloaded = self.unloaded(lit.rel);
            next.push(WnTask::Line(
                format!("{pad}no rule concludes '{}' and no matching base fact exists{unloaded}", self.h.name(lit.rel)),
                Some((WnKind::Leaf, level, 0)),
            ));
            return Ok(());
        }
        // each rule is explored when its turn comes, after the one before it
        // has been followed down: what renaming and exploring meet is in order
        next.extend(rules.into_iter().map(|r| WnTask::Rule(lit.clone(), r, level)));
        Ok(())
    }

    /// A FAILURE BELOW THE CUT IS WALKED IN ITS FILE, THAWED. A world that cut a book holds the lemmas of its lower
    /// stage and not what they were proved from, so a walk of that stage's rules over it would name a premise that
    /// held. The literal names its file by a node; the file's text is read again, its lower stage evaluated in a
    /// fork over the core alone (`thaw`), and the walk goes on there: the lower stage reads no other file. One that
    /// names no file, or whose text this world was not given, is said, not walked.
    fn explain_thawed(&mut self, lit: &Lit, level: usize, ctx: &mut WnCtx) -> Result<Option<Vec<WnLine>>, Halt> {
        if self.thawed.is_some() {
            return Ok(None);
        }
        if ctx.stage.is_none() {
            ctx.stage = Some(self.cut_stage().map(Rc::new));
        }
        let Some(st) = ctx.stage.clone().flatten() else { return Ok(None) };
        if !st.heads.contains(&lit.rel) {
            return Ok(None);
        }
        let key = self.lit_key(lit, &Subst::default());
        let file = volumes::file_of(&key).map(str::to_string);
        if let Some(f) = &file {
            if !ctx.thawed.contains_key(f) {
                if let Some(text) = self.lower_text(f) {
                    let low = self.thaw(&text, &st)?;
                    ctx.thawed.insert(f.clone(), low);
                }
            }
        }
        let Some((f, mut low)) = file.as_ref().and_then(|f| ctx.thawed.remove_entry(f)) else {
            // (a rule that reads no file is fired above the stage too: what it reads is here)
            let below = self.rules.iter().any(|r| r.clause.head.rel == lit.rel && st.rules.contains(&r.id));
            if !below {
                return Ok(None);
            }
            // (no text to thaw: a literal whose rules read no cut book is walked here, over the lemmas this world kept)
            let cut = |l: &Lit| l.persp.as_atom().is_some_and(|b| st.cut.contains(&b));
            let reads_cut = cut(lit) || self.rules.iter().filter(|r| r.clause.head.rel == lit.rel).any(|r| r.clause.body.iter().flat_map(BodyElem::lits_deep).any(cut));
            if file.is_some() && !reads_cut {
                return Ok(None);
            }
            ctx.nodes += 1;
            let pad = "  ".repeat(2 * level - 1);
            let books: Vec<String> = st.cut.iter().map(|b| format!("[{}]", self.h.name(*b))).collect();
            let why = if file.is_some() { "the text of its file was not given" } else { "it names no one file: ask it of a node of a file" };
            return Ok(Some(vec![(format!("{pad}{key} is proved in a file from {}, which this world cut; {why}", books.join(", ")), Some((WnKind::Cut, level, 0)))]));
        };
        let there = Lit { rel: lit.rel, persp: port_term(lit.persp, &self.h, &mut low.h), persp_explicit: lit.persp_explicit, args: lit.args.iter().map(|a| port_term(*a, &self.h, &mut low.h)).collect(), temporal: lit.temporal };
        low.rename_counter = self.rename_counter;
        let lines = low.questioned(|e| e.explain_from(vec![WnTask::Failure(there, level)], ctx));
        self.rename_counter = low.rename_counter;
        ctx.thawed.insert(f, low);
        lines.map(Some)
    }

    /// A source this world was loaded from, for a thaw to read again: its path, or its text where it has no path.
    pub fn lower_source(&mut self, path: String, text: Option<String>) {
        let mut all = self.lower_sources.take().map(|a| (*a).clone()).unwrap_or_default();
        all.push((path, text));
        self.lower_sources = Some(Rc::new(all));
        self.lower_texts = None;
    }

    /// The text of the file a node prefix names, where this world was given its files' (`lower_texts`), or what they
    /// are cut from (`lower_sources`, read once).
    fn lower_text(&mut self, file: &str) -> Option<String> {
        self.lower_texts()?.get(file).cloned()
    }

    /// The texts of the files by the node prefix they name: given, or cut from `lower_sources` once.
    pub fn lower_texts(&mut self) -> Option<Rc<HashMap<String, String>>> {
        if self.lower_texts.is_none() {
            let sources = self.lower_sources.clone()?;
            let texts: Vec<String> = sources.iter().filter_map(|(f, t)| t.clone().or_else(|| std::fs::read_to_string(f).ok())).collect();
            let cut = volumes::cut(&texts.iter().map(String::as_str).collect::<Vec<_>>());
            self.lower_texts = Some(Rc::new(cut.files.into_iter().map(|(f, t)| (f, t.into_text())).collect()));
        }
        self.lower_texts.clone()
    }

    /// A FILE THAWED: a fork of this world over the core alone that reads the file's `text` again and evaluates its
    /// lower stage whole, keeping the books the world cut. What `why --all` unfolds a lemma in and a `whynot` walks
    /// below the cut in.
    pub fn thaw(&self, text: &str, st: &stages::Stage) -> Result<Eval, Halt> {
        Ok(self.thawed(text, st, None)?.0)
    }

    /// The lemmas the lower stage of a file's `text` proves (`thaw`), named in this world; `held`, the lemmas it gave
    /// before, are taken out of the fork first.
    pub fn lemmas_of(&mut self, text: &str, st: &stages::Stage, held: &[FactId]) -> Result<Vec<(Sym, Sym, Vec<Term>)>, Halt> {
        let (low, stood) = self.thawed(text, st, Some(held))?;
        Ok(self.lemmas_in(&low, &stood, st))
    }

    /// The lemmas `low`, a fork of this world, proved beyond the records that `stood`, named in this world.
    pub fn lemmas_in(&mut self, low: &Eval, stood: &[bool], st: &stages::Stage) -> Vec<(Sym, Sym, Vec<Term>)> {
        let ids: Vec<FactId> = (0..low.store.len_ids())
            .filter(|&id| !stood.get(id as usize).copied().unwrap_or(false) && low.store.alive(id) && st.given.contains(&low.store.rec(id).rel) && !st.cut.contains(&low.store.rec(id).persp))
            .collect();
        ids.into_iter()
            .map(|id| {
                let r = low.store.rec(id);
                let args = low.store.args(id).iter().map(|a| port_term(*a, &low.h, &mut self.h)).collect();
                (self.h.intern(low.h.name(r.rel)), self.h.intern(low.h.name(r.persp)), args)
            })
            .collect()
    }

    /// `thaw`, with the lemmas the world held (or of them, `held`) taken out of the fork before it reads the file,
    /// and which records stood then: what else the fork holds it proved anew.
    fn thawed(&self, text: &str, st: &stages::Stage, held: Option<&[FactId]>) -> Result<(Eval, Vec<bool>), Halt> {
        let mut low = self.fork();
        low.lower_texts = None;
        low.lower_sources = None;
        low.thawed = Some(low.store.len_ids());
        let held: Vec<FactId> = match held {
            Some(h) => h.to_vec(),
            None => low.store.all_facts().into_iter().filter(|&id| { let r = low.store.rec(id); r.base() && st.heads.contains(&r.rel) && !st.cut.contains(&r.persp) }).collect(),
        };
        low.store.remove_many(&held);
        let stood: Vec<bool> = (0..low.store.len_ids()).map(|id| low.store.alive(id)).collect();
        volumes::load_text(&mut low, text)?;
        low.lower_stage(st)?;
        low.demand.asking = true;
        Ok((low, stood))
    }

    /// One rule that could conclude `lit`: its failing premise instances, each
    /// followed one level deeper.
    fn explain_rule(&mut self, lit: &Lit, r: &ERule, level: usize, next: &mut Vec<WnTask>) -> Result<(), Halt> {
        let pad = "  ".repeat(2 * level - 1);
        // a reader of an alias is explained as written: the alias is asked, and read from its source
        let (rn, s0) = self.unify_written_head(r, lit);
        let Some(s0) = s0 else {
            next.push(WnTask::Line(format!("{pad}rule {}: head does not unify", self.h.name(r.id)), Some((WnKind::NoHead, level, 0))));
            return Ok(());
        };
        self.wn_unwalked.clear();
        self.wn_left.clear();
        let mut failures = self.failing_premises(&rn, &s0, r.id)?;
        next.push(WnTask::Line(format!("{pad}rule {}: {}", self.h.name(r.id), r.canon), Some((WnKind::Rule, level, 0))));
        let mut unwalked: Vec<(String, usize)> = self.wn_unwalked.drain().collect();
        unwalked.sort_by(|a, b| cmp_js(&a.0, &b.0));
        unwalked.truncate(12);
        for (k, n) in unwalked {
            next.push(WnTask::Line(format!("{pad}  followed 16 of {n} matches of {k}"), Some((WnKind::Info, level, 0))));
        }
        let mut keys: Vec<String> = failures.keys().cloned().collect();
        keys.sort_by(|a, b| cmp_js(a, b));
        keys.truncate(12);
        if keys.is_empty() {
            next.push(WnTask::Line(format!("{pad}  (no failing premise found within exploration bounds)"), Some((WnKind::NoFail, level, 0))));
        }
        for f in keys {
            let left = self.wn_left.get(&f).copied().unwrap_or(0);
            next.push(WnTask::Line(format!("{pad}  failed premise: {f}"), Some((WnKind::Premise, level, left))));
            if let Some(Some(sub)) = failures.remove(&f) {
                next.push(WnTask::Deeper(sub, level + 1));
            }
        }
        Ok(())
    }

    /// Everything that makes the walk terminate is here — the cycle path,
    /// the depth cap, the node cap — and each says so in the output.
    fn explain_deeper(&mut self, lit: &Lit, level: usize, ctx: &mut WnCtx, next: &mut Vec<WnTask>) {
        let pad = "  ".repeat(2 * level - 1);
        if level > ctx.max_depth {
            // depth 1 is the single-step form: nothing below the named
            // premises was promised, so nothing there is cut off.
            if ctx.max_depth > 1 {
                next.push(WnTask::Line(format!("{pad}[depth limit {} reached]", ctx.max_depth), Some((WnKind::Cut, level, 0))));
            }
            return;
        }
        if ctx.nodes >= ctx.max_nodes {
            next.push(WnTask::Line(format!("{pad}[node limit {} reached]", ctx.max_nodes), Some((WnKind::Cut, level, 0))));
            return;
        }
        let ck = self.cycle_key(lit);
        if ctx.path.contains(&ck) {
            let k = self.lit_key(lit, &Subst::default());
            next.push(WnTask::Line(format!("{pad}{k} [cycle]"), Some((WnKind::Cut, level, 0))));
            return;
        }
        // the nearest failure is chosen over the tree: a literal met again is walked again, never referred to
        if ctx.all && self.h.is_ground(lit.persp) && lit.args.iter().all(|a| self.h.is_ground(*a)) {
            if brk!("whynot_dag_off" => false; ctx.done.get(&ck).is_some_and(|ls| ls.contains(&level))) {
                let k = self.lit_key(lit, &Subst::default());
                next.push(WnTask::Line(format!("{pad}{k} [above]"), Some((WnKind::Cut, level, 0))));
                return;
            }
            ctx.done.entry(ck.clone()).or_default().insert(level);
        }
        ctx.path.insert(ck.clone());
        next.push(WnTask::Failure(lit.clone(), level));
        next.push(WnTask::Unpath(ck));
    }

    /// THE DEMONSTRATION, WALKED WITH A STACK OF ITS OWN (as `render_tree`
    /// walks `why`): a failure as deep as the bounds allow takes no frame per
    /// level, and each line is written once.
    fn explain_tree(&mut self, lit: &Lit, ctx: &mut WnCtx) -> Result<Vec<String>, Halt> {
        let lines = self.explain_from(vec![WnTask::Failure(lit.clone(), 1)], ctx)?;
        Ok(wn_shown(lines, ctx.all))
    }

    fn explain_from(&mut self, mut tasks: Vec<WnTask>, ctx: &mut WnCtx) -> Result<Vec<WnLine>, Halt> {
        let mut lines = Vec::new();
        tasks.reverse();
        let mut todo = tasks;
        let mut next: Vec<WnTask> = Vec::new();
        while let Some(t) = todo.pop() {
            match t {
                WnTask::Failure(l, level) => self.explain_failure(&l, level, ctx, &mut next)?,
                WnTask::Rule(l, r, level) => self.explain_rule(&l, &r, level, &mut next)?,
                WnTask::Deeper(l, level) => self.explain_deeper(&l, level, ctx, &mut next),
                WnTask::Line(x, m) => lines.push((x, m)),
                WnTask::Unpath(ck) => {
                    ctx.path.remove(&ck);
                }
            }
            todo.extend(next.drain(..).rev());
        }
        Ok(lines)
    }

    /// WHYNOT BY FILE (src/aggeval.ts `whynotFiles`): for each file, how
    /// many answers it holds and, where it holds none, where each rule
    /// stopped in it. A file is a volume, a key prefix its scanner minted
    /// (session.rs `cool`): `vols` pairs each prefix with the file's name.
    /// One walk keeps each file's candidates apart, 16 a premise and 2000
    /// steps each; below the premises a file stops at, its demonstration is
    /// the plain one.
    pub fn whynot_files(&mut self, lit: &Lit, b: &WhynotBounds, vols: &[(String, String)]) -> Result<Vec<WhynotFile>, Halt> {
        let saved = std::mem::replace(&mut self.rename_counter, 0);
        let asking = std::mem::replace(&mut self.demand.asking, true);
        let r = match self.thawed_for(lit, vols) {
            Ok(Some((mut low, there))) => {
                low.wn_only = self.wn_only.clone();
                low.whynot_files(&there, b, vols)
            }
            Ok(None) => self.questioned(|e| e.whynot_files_at(lit, b, vols)),
            Err(h) => Err(h),
        };
        self.wn_vols = None;
        self.demand.asking = asking;
        self.demand.asked.clear();
        self.demand.trail.clear();
        self.demand.forget_asked(&mut self.store);
        self.rename_counter = saved;
        r
    }

    /// WHYNOT IN ONE FILE OF A CORPUS, the row of the table opened: the walk parted by file as `whynot_files` parts
    /// it, every node the scanner minted naming its file, and only the candidates of `file` (a node prefix) walked.
    pub fn whynot_in(&mut self, lit: &Lit, b: &WhynotBounds, file: &str) -> Result<WhynotFile, Halt> {
        self.wn_only = Some(file.to_string());
        let r = self.whynot_files(lit, b, &[(file.to_string(), file.to_string())]);
        self.wn_only = None;
        r.map(|mut rows| rows.remove(0))
    }

    /// A question of one file whose rules are of the lower stage a world cut: the file thawed, and the question there.
    fn thawed_for(&mut self, lit: &Lit, vols: &[(String, String)]) -> Result<Option<(Eval, Lit)>, Halt> {
        let [(prefix, _)] = vols else { return Ok(None) };
        if self.thawed.is_some() {
            return Ok(None);
        }
        let Some(st) = self.cut_stage() else { return Ok(None) };
        if !st.heads.contains(&lit.rel) {
            return Ok(None);
        }
        let Some(text) = self.lower_text(prefix.trim_start_matches('n')) else { return Ok(None) };
        let mut low = self.thaw(&text, &st)?;
        let there = Lit { rel: lit.rel, persp: port_term(lit.persp, &self.h, &mut low.h), persp_explicit: lit.persp_explicit, args: lit.args.iter().map(|a| port_term(*a, &self.h, &mut low.h)).collect(), temporal: lit.temporal };
        Ok(Some((low, there)))
    }

    fn whynot_files_at(&mut self, lit: &Lit, b: &WhynotBounds, vols: &[(String, String)]) -> Result<Vec<WhynotFile>, Halt> {
        let names: HashMap<String, String> = vols.iter().cloned().collect();
        let mut lens: Vec<usize> = vols.iter().map(|(p, _)| p.len()).collect();
        lens.sort_unstable();
        lens.dedup();
        let walk = VolWalk { names, lens, outs: HashMap::new(), split: None, only: self.wn_only.clone() };
        let mut found: HashMap<String, usize> = HashMap::new();
        for (s, _) in self.match_premise(lit, &Subst::default(), 0, None)? {
            if let Some(v) = self.vol_of_lit(&walk, lit, &s) {
                *found.entry(v).or_default() += 1;
            }
        }
        let head = self.vol_of_lit(&walk, lit, &Subst::default());
        let rules: Vec<Rc<ERule>> = self.rules.iter().chain(&self.alias_rules).filter(|r| r.clause.head.rel == lit.rel).cloned().collect();
        let mut walks: Vec<(Rc<ERule>, HashMap<String, HashMap<String, Option<Lit>>>, Option<String>)> = Vec::new();
        self.wn_left.clear();
        for r in rules {
            let (rn, s0) = self.unify_written_head(&r, lit);
            let Some(s0) = s0 else { continue };
            let body = self.whynot_plan(&rn, &s0);
            self.wn_vols = Some(walk.clone());
            let mut out = HashMap::new();
            let mut nodes = 0usize;
            self.explore_body(&body, 0, &s0, &mut out, &mut nodes, Some(r.id), head.is_some())?;
            let w = self.wn_vols.take().expect("the walk is kept while it runs");
            let mut outs = w.outs;
            outs.insert(head.clone().unwrap_or_default(), out);
            walks.push((r, outs, w.split));
        }
        let k = self.lit_key(lit, &Subst::default());
        let mut files: Vec<String> = vols.iter().map(|(_, n)| n.clone()).collect();
        files.sort_by(|a, b| cmp_js(a, b));
        files.dedup();
        let mut rows = Vec::with_capacity(files.len());
        for name in files {
            let mut tasks = Vec::new();
            let mut stops = Vec::new();
            for (r, outs, split) in &walks {
                let none: HashMap<String, Option<Lit>>;
                let own = match (outs.get(&name), split) {
                    (Some(o), _) => o,
                    (None, Some(sp)) => {
                        none = HashMap::from([(format!("{sp} -- none in this file"), None)]);
                        &none
                    }
                    (None, None) => match outs.get("") {
                        Some(o) => o,
                        None => continue,
                    },
                };
                let mut keys: Vec<String> = own.keys().cloned().collect();
                keys.sort_by(|a, b| cmp_js(a, b));
                keys.truncate(12);
                if keys.is_empty() {
                    continue;
                }
                tasks.push(WnTask::Line(format!("  rule {}: {}", self.h.name(r.id), r.canon), Some((WnKind::Rule, 1, 0))));
                for f in &keys {
                    let left = self.wn_left.get(f).copied().unwrap_or(0);
                    tasks.push(WnTask::Line(format!("    failed premise: {f}"), Some((WnKind::Premise, 1, left))));
                    if let Some(Some(sub)) = own.get(f) {
                        tasks.push(WnTask::Deeper(sub.clone(), 2));
                    }
                }
                stops.extend(keys);
            }
            let mut ctx = WnCtx::new(b, HashSet::from([self.cycle_key(lit)]));
            let mut text = vec![format!("whynot {k} in {name}:")];
            let lines = self.explain_from(tasks, &mut ctx)?;
            text.extend(wn_shown(lines, b.all));
            rows.push(WhynotFile { found: found.get(&name).copied().unwrap_or(0), file: name, stops, text: text.join("\n") });
        }
        Ok(rows)
    }

    /// The candidates of the premise where a by-file walk first meets a file,
    /// each file's apart, with failures and steps of its own.
    #[allow(clippy::too_many_arguments)]
    fn explore_split(
        &mut self,
        body: &[BodyElem],
        k: usize,
        s: &Subst,
        l: &Lit,
        s2s: Vec<Subst>,
        out: &mut HashMap<String, Option<Lit>>,
        nodes: &mut usize,
        rule: Option<Sym>,
    ) -> Result<(), Halt> {
        let mut w = self.wn_vols.take().expect("a split is of a by-file walk");
        let mut taken: HashMap<String, usize> = HashMap::new();
        let mut steps: HashMap<String, usize> = HashMap::new();
        for s2 in s2s {
            let v = self.vol_of_lit(&w, l, &s2).unwrap_or_default();
            if !v.is_empty() && w.only.as_ref().is_some_and(|o| *o != v) {
                if w.split.is_none() {
                    w.split = Some(self.lit_key(l, s));
                }
                continue;
            }
            let n = taken.entry(v.clone()).or_default();
            if *n >= 16 {
                continue;
            }
            *n += 1;
            if v.is_empty() {
                self.wn_vols = Some(w);
                self.explore_body(body, k + 1, &s2, out, nodes, rule, false)?;
                w = self.wn_vols.take().expect("the walk is kept while it runs");
                continue;
            }
            if w.split.is_none() {
                let key = self.lit_key(l, s);
                w.split = Some(key);
            }
            let mine = w.outs.entry(v.clone()).or_default();
            self.explore_body(body, k + 1, &s2, mine, steps.entry(v).or_default(), rule, true)?;
        }
        self.wn_vols = Some(w);
        Ok(())
    }

    /// The file of a literal under a substitution: the first argument naming a key prefix of one.
    fn vol_of_lit(&mut self, w: &VolWalk, l: &Lit, s: &Subst) -> Option<String> {
        l.args.iter().find_map(|a| {
            let t = resolve(&mut self.h, *a, s);
            self.vol_of_term(w, t)
        })
    }

    fn vol_of_term(&self, w: &VolWalk, t: Term) -> Option<String> {
        let name = match t.kind() {
            TermK::Atom(a) | TermK::Str(a) => a,
            TermK::Func(i) => self.h.fname(i),
            _ => return None,
        };
        let n = self.h.name(name);
        if w.only.is_some() {
            if let Some(f) = volumes::first_file(n).filter(|_| n.starts_with('n')) {
                return Some(format!("n{f}"));
            }
        }
        if let Some(v) = w.lens.iter().find_map(|&k| n.get(..k).and_then(|p| w.names.get(p))) {
            return Some(v.clone());
        }
        match t.kind() {
            TermK::Func(i) => self.h.fargs(i).to_vec().into_iter().find_map(|x| self.vol_of_term(w, x)),
            _ => None,
        }
    }

    /// THE ORDER A WHYNOT WALKS A BODY IN starts from what the question binds:
    /// a premise sharing nothing bound waits until one does, so a constant of
    /// the question narrows the walk instead of a premise ranging over the
    /// whole corpus. Asked with nothing bound, the order the evaluator solves in.
    fn whynot_plan(&mut self, rn: &Clause, s0: &Subst) -> Vec<BodyElem> {
        let mut must: Vec<Term> = rn.head.args.clone();
        must.push(rn.head.persp);
        let mut outside = Vec::new();
        for t in &must {
            self.h.vars_of(*t, &mut outside);
        }
        let bound: Vec<Sym> = outside
            .iter()
            .copied()
            .filter(|v| {
                let t = resolve(&mut self.h, Term::var(*v), s0);
                self.h.is_ground(t)
            })
            .collect();
        if bound.is_empty() || brk!("whynot_far_plan" => true; false) {
            return if self.plain { plan_body_plain(&self.h, rn) } else { plan_body(&self.h, rn).0 };
        }
        let (order, _, _, _) = plan_order_with(&self.h, &must, &rn.body, &bound, &outside, Hold::Near, &HashMap::new());
        order.into_iter().map(|i| rn.body[i].clone()).collect()
    }

    /// Single-step failure analysis of one body under a head substitution.
    ///
    /// IN THE ORDER THE EVALUATOR SOLVES IN, and the two engines' hosts once
    /// disagreed about exactly this: `whynot` is top-down, so the goal has
    /// already bound the head's arguments and a negation is read with them
    /// bound, where the bottom-up run read the same negation with them free.
    fn failing_premises(&mut self, rn: &Clause, s0: &Subst, rid: Sym) -> Result<HashMap<String, Option<Lit>>, Halt> {
        let mut out: HashMap<String, Option<Lit>> = HashMap::new();
        let body = self.whynot_plan(rn, s0);
        let mut nodes = 0usize;
        self.explore_body(&body, 0, s0, &mut out, &mut nodes, Some(rid), true)?;
        Ok(out)
    }

    fn explore_body(
        &mut self,
        body: &[BodyElem],
        k: usize,
        s: &Subst,
        out: &mut HashMap<String, Option<Lit>>,
        nodes: &mut usize,
        rule: Option<Sym>,
        parted: bool,
    ) -> Result<(), Halt> {
        *nodes += 1;
        if *nodes > 2000 || k >= body.len() {
            return Ok(()); // a surviving branch is not a failure (demand)
        }
        let left = body.len() - k - 1;
        match &body[k] {
            BodyElem::Pos(l) => {
                let unknowns = self.demand.trail.len();
                let mm = self.match_premise(l, s, 0, None)?;
                if mm.is_empty() && self.demand.trail.len() > unknowns {
                    let key = self.lit_key(l, s);
                    self.wn_put(out, format!("{key} -- not known: it reads what a hole left unknown"), None, left);
                } else if mm.is_empty() {
                    let key = self.lit_key(l, s);
                    let inst = self.instantiate(l, s);
                    self.wn_put(out, key, Some(inst), left);
                } else if !parted && self.wn_vols.is_some() {
                    self.explore_split(body, k, s, l, mm.into_iter().map(|(s2, _)| s2).collect(), out, nodes, rule)?;
                } else {
                    if brk!("whynot_unwalked_silent" => false; mm.len() > 16) {
                        let key = self.lit_key(l, s);
                        self.wn_unwalked.entry(key).or_insert(mm.len());
                    }
                    for (s2, _) in mm.into_iter().take(16) {
                        self.explore_body(body, k + 1, &s2, out, nodes, rule, parted)?;
                    }
                }
            }
            BodyElem::Neg(l) => {
                let unknowns = self.demand.trail.len();
                let mm = self.match_premise(l, s, 0, None)?;
                if mm.is_empty() && (self.demand.trail.len() > unknowns || !self.lat.carry.spread.is_empty() && self.read_unknown(l, s, true).is_some()) {
                    let key = self.lit_key(l, s);
                    self.wn_put(out, format!("not {key} -- not known: it reads what a hole left unknown"), None, left);
                } else if let Some((s2, r)) = mm.into_iter().next() {
                    let wit = match r.kind() {
                        Prem::Fact(f) => {
                            let rec = self.store.rec(f);
                            let (rel, persp) = (rec.rel, rec.persp);
                            let args = self.store.args(f).to_vec();
                            fact_key(&self.h, rel, persp, &args)
                        }
                        _ => {
                            
                            self.lit_key(l, &s2)
                        }
                    };
                    let key = self.lit_key(l, s);
                    self.wn_put(out, format!("not {key} -- blocked: {wit} holds"), None, left);
                } else {
                    self.explore_body(body, k + 1, s, out, nodes, rule, parted)?;
                }
            }
            BodyElem::Agg(a) if a.op == AggOp::AtLeast => {
                let rid = rule.ok_or_else(|| Halt::Bug("an aggregate explored outside a rule".into()))?;
                self.explore_threshold(body, k, s, a, rid, out, nodes, parted)?;
            }
            BodyElem::Agg(a) => {
                let rid = rule.ok_or_else(|| Halt::Bug("an aggregate explored outside a rule".into()))?;
                let desc = self.agg_desc(a, s);
                let desc = self.h.name(desc).to_string();
                let mm = self.agg_premise(rid, a, s, 0, false)?;
                if mm.is_empty() {
                    self.explore_agg_miss(rid, a, s, &desc, out, left)?;
                } else {
                    for (s2, _) in mm.into_iter().take(16) {
                        self.explore_body(body, k + 1, &s2, out, nodes, rule, parted)?;
                    }
                }
            }
            BodyElem::Bi { op, l, r } => {
                let s2s = self.eval_builtins(*op, *l, *r, s, None)?;
                match !s2s.is_empty() {
                    true => {
                        for s2 in s2s.into_iter().take(16) {
                            self.explore_body(body, k + 1, &s2, out, nodes, rule, parted)?;
                        }
                    }
                    false => {
                        let lt = resolve(&mut self.h, *l, s);
                        let rt = resolve(&mut self.h, *r, s);
                        let (a, b) = (self.h.canon(lt), self.h.canon(rt));
                        self.wn_put(out, format!("{a} {} {b} [builtin fails]", self.h.name(*op)), None, left);
                    }
                }
            }
        }
        Ok(())
    }

    /// Why an aggregate premise has no match: a value that is not the one asked for, a hole (the group is known and
    /// has no value), a rank whose subject is none of the group's values, or an empty group.
    fn explore_agg_miss(&mut self, rid: Sym, a: &Agg, s: &Subst, desc: &str, out: &mut HashMap<String, Option<Lit>>, left: usize) -> Result<(), Halt> {
            // WHICH WAY IT FAILED: a value that is not the one asked
            // for, a hole (the group is known and has no value), or
            // an empty group. Only the last sends the question on to
            // the inner literal: a hole's members exist.
            let (plan, corr) = self.agg_corr(rid, a, s)?;
            let cells = match self.seal_cells(rid, a, &plan, s, &corr, 0, false)? {
                Sealed::Ephemeral(cells) => cells,
                Sealed::Open(r) => {
                    self.wn_put(out, format!("{desc} has no value: hole({}) [aggregate]", self.h.name(r)), None, left);
                    return Ok(());
                }
                Sealed::Kept(_) => return Err(Halt::Bug("whynot stored a cell".into())),
            };
            let mut mine: Vec<(String, CellValue, usize)> = Vec::new();
            for (key, value, n) in cells {
                if self.bind_group(a, &plan, s, &key).is_some() {
                    mine.push((tuple_text(&self.h, &key), value, n));
                }
            }
            mine.sort_by(|x, y| cmp_js(&x.0, &y.0));
            let valued = mine.iter().find_map(|(_, v, _)| if let CellValue::Value(t) = v { Some(*t) } else { None });
            let holed = mine.iter().find_map(|(_, v, _)| if let CellValue::Hole(r) = v { Some(*r) } else { None });
            // a rank whose subject is none of the group's values: the
            // group has members, and the subject is not among them
            let unranked = mine.iter().find_map(|(_, v, n)| (matches!(v, CellValue::Empty) && *n > 0).then_some(*n));
            if let Some(got) = valued {
                let want = resolve(&mut self.h, a.result, s);
                let (g, w) = (self.h.canon(got), self.h.canon(want));
                self.wn_put(out, format!("{desc} = {g}, not {w} [aggregate]"), None, left);
            } else if let Some(r) = brk!("whynot_hole_empty" => holed.filter(|_| false); holed) {
                self.wn_put(out, format!("{desc} has no value: hole({}) [aggregate]", self.h.name(r)), None, left);
            } else if let Some(n) = brk!("whynot_unranked_empty" => unranked.filter(|_| false); unranked) {
                let mut st = String::new();
                for (i, t) in a.vals[..a.params()].iter().enumerate() {
                    let subject = resolve(&mut self.h, *t, s);
                    if i > 0 {
                        st.push_str(", ");
                    }
                    self.h.canon_term(subject, &mut st);
                }
                self.wn_put(out, format!("{desc} has no value: {st} is not one of its {n} distinct values [aggregate]"), None, left);
            } else {
                let sub = match a.body.as_slice() {
                    [BodyElem::Pos(l)] => Some(self.instantiate(l, s)),
                    _ => None,
                };
                self.wn_put(out, format!("{desc} has no value: empty group [aggregate]"), sub, left);
            }
        Ok(())
    }

    /// A failure of a whynot's rule, kept where it is the first of its key, with how many premises follow it.
    fn wn_put(&mut self, out: &mut HashMap<String, Option<Lit>>, key: String, sub: Option<Lit>, left: usize) {
        if let std::collections::hash_map::Entry::Vacant(v) = out.entry(key) {
            self.wn_left.insert(v.key().clone(), left);
            v.insert(sub);
        }
    }

    fn lit_key(&mut self, l: &Lit, s: &Subst) -> String {
        let mut key = String::new();
        resolved_lit_key(&mut self.h, l.rel, l.persp, &l.args, s, &mut key);
        key
    }

    /// WHYNOT OF A THRESHOLD: each group it reaches goes on to the next
    /// premise; where none does, how far it got — `reached k of N` and the k
    /// members, or the hole its N is — and, with no member at all, why its one
    /// literal has no match. Asked of the world as it stands; nothing stored.
    #[allow(clippy::too_many_arguments)]
    fn explore_threshold(
        &mut self,
        body: &[BodyElem],
        k: usize,
        s: &Subst,
        a: &Agg,
        rid: Sym,
        out: &mut HashMap<String, Option<Lit>>,
        nodes: &mut usize,
        parted: bool,
    ) -> Result<(), Halt> {
        let left = body.len() - k - 1;
        let (plan, corr) = self.agg_corr(rid, a, s)?;
        let desc = self.agg_desc(a, s);
        let desc = self.h.name(desc).to_string();
        let need = match self.thr_need(rid, a, s, &corr, false) {
            Ok((n, _)) => n,
            Err(r) => {
                self.wn_put(out, format!("{desc} has no value: hole({}) [threshold]", self.h.name(r)), None, left);
                return Ok(());
            }
        };
        let (mut groups, dropped) = self.thr_groups(rid, a, &plan, s, 0, false, None)?;
        if groups.is_empty() && plan.group.is_empty() {
            groups.push((Vec::new(), Vec::new()));
        }
        let mut reached = Vec::new();
        let mut best: Option<(Vec<Term>, Vec<ThrMember>)> = None;
        for (gkey, ms) in groups {
            let key = self.thr_shared(a, &plan, &corr, &gkey);
            let Some(s2) = self.bind_group(a, &plan, s, &key) else { continue };
            if brk!("thr_whynot_reached" => ms.len() + 1 >= need; ms.len() >= need) {
                reached.push(s2);
            } else if best.as_ref().is_none_or(|b| ms.len() > b.1.len()) {
                best = Some((gkey, ms));
            }
        }
        if !reached.is_empty() {
            for s2 in reached.into_iter().take(16) {
                self.explore_body(body, k + 1, &s2, out, nodes, Some(rid), parted)?;
            }
            return Ok(());
        }
        let (gkey, ms) = best.unwrap_or_default();
        let named = if gkey.len() == plan.group.len() {
            let key = self.thr_shared(a, &plan, &corr, &gkey);
            self.bind_group(a, &plan, s, &key).unwrap_or_else(|| s.clone())
        } else {
            s.clone()
        };
        let d = self.agg_desc(a, &named);
        let mut hs: Vec<(u32, usize)> = Vec::with_capacity(ms.len());
        for (i, m) in ms.iter().enumerate() {
            let mut h = u32::MAX;
            for d in &m.derivs {
                h = h.min(self.member_height(&d.1)?);
            }
            hs.push((h, i));
        }
        let ranked: Vec<(u32, String)> = hs.iter().map(|(h, i)| (*h, ms[*i].text.clone())).collect();
        let order = quorum(&ranked, ranked.len()).unwrap_or_default();
        let listed: Vec<String> =
            order.iter().enumerate().map(|(i, j)| format!("#{} {} h={}", i + 1, ranked[*j].1, ranked[*j].0)).collect();
        let mut line = format!("{} reached {} of {need} [threshold]", self.h.name(d), ms.len());
        if !listed.is_empty() {
            line.push_str(": ");
            line.push_str(&listed.join(", "));
        }
        if let Some(r) = dropped {
            line.push_str(&format!("; a member was dropped: hole({})", self.h.name(r)));
        }
        let sub = match (ms.is_empty(), a.body.as_slice()) {
            (true, [BodyElem::Pos(l)]) => Some(self.instantiate(l, &named)),
            _ => None,
        };
        self.wn_put(out, line, sub, left);
        Ok(())
    }

    fn instantiate(&mut self, l: &Lit, s: &Subst) -> Lit {
        Lit {
            rel: l.rel,
            persp: walk(&self.h, l.persp, s),
            persp_explicit: l.persp_explicit,
            args: l.args.iter().map(|a| resolve(&mut self.h, *a, s)).collect(),
            temporal: l.temporal,
        }
    }

    /// The literal with its variables renumbered by first appearance, so two
    /// instances that differ only in the evaluator's renaming suffix compare
    /// equal and a loop is recognised.
    fn cycle_key(&mut self, l: &Lit) -> String {
        let mut seen: HashMap<Sym, String> = HashMap::new();
        let p = self.renumber(l.persp, &mut seen);
        let args: Vec<Term> = l.args.iter().map(|a| self.renumber(*a, &mut seen)).collect();
        let mut out = self.term_key(l.rel, p, &args);
        out.push('@');
        out.push_str(match l.temporal {
            Temporal::Now => "now",
            Temporal::Init => "init",
            Temporal::Next => "next",
        });
        out
    }

    fn renumber(&mut self, t: Term, seen: &mut HashMap<Sym, String>) -> Term {
        match t.kind() {
            TermK::Var(s) => {
                let n = seen.len();
                let name = seen.entry(s).or_insert_with(|| format!("${n}")).clone();
                let sy = self.h.intern(&name);
                Term::var(sy)
            }
            TermK::Func(i) => {
                let name = self.h.fname(i);
                let args = self.h.fargs(i).to_vec();
                let mapped: Vec<Term> = args.into_iter().map(|a| self.renumber(a, seen)).collect();
                self.h.mkf(name, &mapped)
            }
            _ => t,
        }
    }
}

/// Whether `to` is reached from `from` over `deps`.
/// THE CYCLE A STALL TURNS ON (`stallCycle`, src/aggeval.ts): the shortest
/// through a strict edge among the stuck relations, first by name on a tie,
/// written the way facts flow: `a -> b` is b reading a.
fn stall_cycle<'a>(peel: &Peel, name: impl Fn(Sym) -> &'a str) -> Option<String> {
    let stuck: HashSet<Sym> = peel.stuck.iter().copied().collect();
    let by_name = |xs: &mut Vec<Sym>| xs.sort_by(|a, b| cmp_js(name(*a), name(*b)));
    let reads = |x: Sym| {
        let mut out: Vec<Sym> = peel.pos.get(&x).into_iter().flatten().chain(peel.neg.get(&x).into_iter().flatten()).copied().filter(|y| stuck.contains(y)).collect();
        by_name(&mut out);
        out.dedup();
        out
    };
    let mut heads = peel.stuck.clone();
    by_name(&mut heads);
    let mut best: Option<Vec<Sym>> = None;
    for hd in heads {
        let mut strict: Vec<Sym> = peel.neg.get(&hd).into_iter().flatten().copied().filter(|b| stuck.contains(b)).collect();
        by_name(&mut strict);
        for b in strict {
            let (mut prev, mut seen, mut queue) = (HashMap::new(), HashSet::from([b]), std::collections::VecDeque::from([b]));
            while let Some(x) = queue.pop_front() {
                if x == hd {
                    break;
                }
                for y in reads(x) {
                    if seen.insert(y) {
                        prev.insert(y, x);
                        queue.push_back(y);
                    }
                }
            }
            if !seen.contains(&hd) {
                continue;
            }
            let mut path = vec![hd];
            while *path.last().unwrap() != b {
                path.push(prev[path.last().unwrap()]);
            }
            if best.as_ref().is_none_or(|p| path.len() < p.len()) {
                best = Some(path);
            }
        }
    }
    let path = best?;
    let mut out = String::new();
    for (i, x) in path.iter().enumerate() {
        let reader = path[(i + 1) % path.len()];
        let edge = if !peel.neg.get(&reader).is_some_and(|n| n.contains(x)) {
            " -> "
        } else if peel.soft.contains(&(reader, *x)) {
            " -agg-> "
        } else {
            " -/-> "
        };
        out += name(*x);
        out += edge;
    }
    out += name(path[0]);
    Some(out)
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

