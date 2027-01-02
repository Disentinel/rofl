//! Rules into plans. A plan starts at one premise (a new fact of it, or every fact of it at a layer's start) and
//! visits the others one at a time, each read by the columns bound so far. A premise read by a key is an
//! arrangement: the relation's facts sorted by those columns, cut among the workers by the hash of the key.
//!
//! A relation is a name in a book: `calls[code]`. A body aggregate becomes two relations below its rule: the
//! members of each group, and the group's value, which the rule reads.

use crate::mesh::val::{self, Val};
use crate::rofl_parse::{Book, Clause, Elem, Tense};
use crate::term::{Heap, TermK};
use crate::walk::Node;
use std::collections::BTreeMap;
use crate::mesh::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum T {
    Var(u16),
    Const(Val),
    Func(Val, Vec<T>),
}

impl T {
    pub fn vars(&self, out: &mut Vec<u16>) {
        match self {
            T::Var(v) => out.push(*v),
            T::Const(_) => {}
            T::Func(_, a) => a.iter().for_each(|x| x.vars(out)),
        }
    }
    fn bound(&self, b: &[bool]) -> bool {
        match self {
            T::Var(v) => b[*v as usize],
            T::Const(_) => true,
            T::Func(_, a) => a.iter().all(|x| x.bound(b)),
        }
    }
    fn bind(&self, b: &mut [bool]) {
        let mut vs = Vec::new();
        self.vars(&mut vs);
        for v in vs {
            b[v as usize] = true;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Atom {
    pub rel: usize,
    pub args: Vec<T>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ver {
    Old,
    New,
    All,
    /// As the world stood before the change now evaluated: rows it added are not read, rows it took out are.
    Before,
    /// What the change now evaluated left of the world before it: rows it added or took out are not read.
    Kept,
}

/// What one column of a row read does: a variable bound or compared, a constant compared, a compound term matched.
#[derive(Clone, Debug)]
pub enum M {
    Bind(u16),
    Eq(u16),
    Is(Val),
    /// a compound term: its variables in `fresh` are bound by the match, the others compared
    Pat(T, Vec<u16>),
}

#[derive(Clone, Debug)]
pub enum Step {
    /// `at`: the premise of the rule's body it reads, for the witness. `seek`: the columns (V, U) of a row whose
    /// interval the rule's tests hold to contain a known T, `V <= T, T < U`: only rows with V near T are read. `or`: in a
    /// rule read backwards, the other arrangements that find the same rows, one taken as it is read (`eval::cheapest`).
    Look { arr: usize, key: Vec<T>, acts: Vec<M>, ver: Ver, neg: bool, at: usize, seek: Option<(usize, usize, T)>, or: Vec<Or> },
    /// The value of an aggregate's group, or its empty value where the group has none.
    Agg { arr: usize, key: Vec<T>, result: M, empty: Option<Val>, at: usize, agg: usize },
    Test { op: String, l: T, r: T, at: usize },
    /// A declared tree's closure, walked: (ancestor, descendant), with what is known of each.
    Tree { tree: usize, args: Vec<T>, known: [bool; 2], acts: Vec<M>, neg: bool, at: usize },
    /// `L = R` or `L is R` where R is known: L matched against its value.
    Let { op: String, l: M, e: T, at: usize },
}

/// Another arrangement a premise is found by: as the fields of `Step::Look`.
#[derive(Clone, Debug)]
pub struct Or {
    pub arr: usize,
    pub key: Vec<T>,
    pub acts: Vec<M>,
}

impl Plan {
    /// The closures it walks.
    pub fn trees(&self) -> impl Iterator<Item = usize> + '_ {
        self.steps.iter().filter_map(|s| if let Step::Tree { tree, .. } = s { Some(*tree) } else { None })
    }

    /// The first step that reads the rows a premise has: one that finds whether a row is there is not it.
    pub fn first(&self) -> Option<&Step> {
        self.steps.iter().find(|s| matches!(s, Step::Look { neg: false, acts, .. } if !acts.is_empty()))
    }
}

impl Step {
    /// The variables the step matches against, looks up by or computes with.
    fn reads(&self, out: &mut Vec<u16>) {
        let of = |ms: &[M], out: &mut Vec<u16>| ms.iter().for_each(|m| match m {
            M::Bind(v) | M::Eq(v) => out.push(*v),
            M::Is(_) => {}
            M::Pat(t, _) => t.vars(out),
        });
        match self {
            Step::Look { key, acts, .. } => {
                key.iter().for_each(|t| t.vars(out));
                of(acts, out);
            }
            Step::Agg { key, result, .. } => {
                key.iter().for_each(|t| t.vars(out));
                of(std::slice::from_ref(result), out);
            }
            Step::Test { l, r, .. } => [l, r].into_iter().for_each(|t| t.vars(out)),
            Step::Tree { args, .. } => args.iter().for_each(|t| t.vars(out)),
            Step::Let { l, e, .. } => {
                e.vars(out);
                of(std::slice::from_ref(l), out);
            }
        }
    }

    /// The premise of the rule's body the step reads.
    pub fn at(&self) -> usize {
        match self {
            Step::Look { at, .. } | Step::Agg { at, .. } | Step::Test { at, .. } | Step::Tree { at, .. } | Step::Let { at, .. } => *at,
        }
    }
}

/// The world is kept live: a change given after its fixpoint is evaluated by delta.
pub static LIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The world kept live is evaluated and handed over, its changes taken by the runs that open it: this one runs no plan
/// of a change, and keeps no arrangement only a change reads (`Program::handed_on`).
pub static HANDED_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The world takes its changes without its derivations: what may still stand is found by its rules, read backwards.
pub static BACK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A rule read backwards: from a fact it may conclude to the derivations of it. How each column of the fact matches the
/// head, and the plans of the whole body from there, one from each premise the head says a key of: which of them reads
/// least is known when the fact is.
pub struct Back {
    pub head: Vec<M>,
    pub plans: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub rule: usize,
    /// The premise the plan starts at, with what each of its columns does.
    pub src: Option<(usize, Vec<M>)>,
    /// Its place in the rule's body.
    pub src_at: usize,
    /// The premise it starts at is an aggregate's source.
    pub agg_src: bool,
    pub steps: Vec<Step>,
    /// By step, the plans that go as this one up to it and look up another premise there (`eval::turn`).
    pub turns: Vec<Vec<usize>>,
}

pub struct Rule {
    pub head: Atom,
    pub body: Vec<B>,
    pub nvars: usize,
    pub names: Vec<String>,
    /// As `RRule::added`.
    pub added: usize,
    pub stratum: u32,
    pub text: String,
    /// The rule's id as an atom, which a hole names: `$rule(Id)`.
    pub rid: Val,
}

#[derive(Clone, Debug)]
pub enum B {
    Pos(Atom),
    Neg(Atom),
    Op(String, T, T),
    /// The value of aggregate `agg` for the group of `args` (its correlation and group variables, then its result).
    Agg(usize, Vec<T>),
}

pub struct Rel {
    pub name: String,
    pub arity: usize,
    pub stratum: u32,
    pub arrs: Vec<usize>,
    /// The stores its rows are kept in.
    pub stores: Vec<usize>,
    /// The plans a new fact of this relation starts.
    pub deltas: Vec<usize>,
    /// In a world kept live, the plans started at a premise that negates this relation: a row a change takes out may
    /// let a firing through, one it adds may block one.
    pub negs: Vec<usize>,
    /// The tree whose closure this relation is: no rows, walked.
    pub tree: Option<usize>,
    /// The last layer that reads it: after it, its rows are let go.
    pub last_read: u32,
    /// An order lattice: one value per key, the best by this operation; `fin` holds its closed values, which
    /// every rule outside its recursion reads.
    pub lat: Option<String>,
    pub fin: Option<usize>,
    /// The leading columns whose hash names the worker that owns a fact: a lattice's key, a threshold's group.
    pub own: Option<usize>,
    /// A threshold's members: the relation of each group's count, which each new member raises.
    pub thr: Option<usize>,
    /// Its rows may hold an open argument (`eval::any`), which a call left unbound: read by every row it could be.
    pub open: bool,
}

/// The closure `rel` of the tree `of`, walked over the arrangement of its edges by child, built once all of `of` is in.
pub struct TreeDef {
    pub rel: usize,
    pub of: usize,
    pub arr: usize,
    pub ix: std::sync::OnceLock<crate::mesh::tree::Shared>,
    /// The ids of the closure's rules, the edge and the step, for a why.
    pub edge: String,
    pub step: String,
}

/// A relation read by a set of its columns: served by a store whose order begins with them.
pub struct Arr {
    pub rel: usize,
    pub key: Vec<usize>,
    pub store: usize,
    /// The place of this key's length among the store's.
    pub ki: usize,
    /// Its relation is open (`rels[rel].open`), kept here beside what a read takes.
    pub open: bool,
}

/// The rows of a relation kept in one order of its columns: each arrangement it serves reads a prefix of it.
pub struct Store {
    pub rel: usize,
    pub perm: Vec<usize>,
    /// The prefix lengths read, shortest first.
    pub ks: Vec<usize>,
}

/// A body aggregate: the members of `of`, grouped by its first `group` columns, folded into `into`.
pub struct AggDef {
    /// An aggregate after another premise in its rule's body: its cell is asked only where the rule reaches it.
    pub after: bool,
    pub op: String,
    pub of: usize,
    pub into: usize,
    pub group: usize,
    /// the arrangement of `of` by its group
    pub arr: usize,
    /// a group's value where it has no member: count and sum asked per correlation
    pub empty: Option<Val>,
    /// `count(...)` as the rule writes it, for a why.
    pub text: String,
    /// A rule's aggregate: its id, its place in the body (from 1) and where each of the cell's key is in the group,
    /// which a hole names: `$cell(Id, At, 0, Key)`.
    pub cell: Option<(Val, i64, Vec<usize>)>,
    /// A quantile's percent: one outside 0..=100 holes its group, members or none.
    pub pct: Option<T>,
    /// The relations its members read, each once, as a why says them sealed.
    pub reads: Vec<String>,
    /// How many of the members' premises come before the aggregate (a correlation they do not bind), and how many of
    /// their values are parameters (a percent, a subject): a why leaves both out of a member.
    pub skip: usize,
    pub params: usize,
    /// A rank over a tuple: each key's direction, true for `desc(..)`; empty for any other aggregate.
    pub desc: Vec<bool>,
    /// Where a rule reads its cells: `into`, or the cells a round gives (`$dsv`) where it is stratified by data.
    pub read: usize,
    /// Its members are its body's solutions whole: a member both unknown and known is the one known.
    pub exact: bool,
    /// A rank's subject or a quantile's percent that the members do not read: the group is sealed once, without it,
    /// as its values sorted, and each cell that asks it answers from them (f_a_rank_per_member_stored_its_group_per_subject).
    pub share: Option<(T, usize)>,
    /// Which groups its rule asks it for, where the program says it (`Program::says_asked`).
    pub asks: Asked,
}

/// The groups a rule looks an aggregate up by.
pub enum Asked {
    /// Those its members make, or the program says none.
    Untold,
    /// The one there is: nothing before the aggregate names another.
    Once(Vec<T>),
    /// The rows of this relation, each a cell's key, concluded by the premises before the aggregate.
    Rows(usize),
}

impl AggDef {
    /// Whether a hole of a cell waits for the rule to ask the cell: not where the data gives the cells layer by layer,
    /// each because a rule asks it.
    pub fn waits(&self) -> bool {
        self.after && self.read == self.into
    }
}

/// A threshold: `cnt` holds (group, n) for each n up to the number of the group's members, `of` the members.
pub struct ThrDef {
    pub cnt: usize,
    pub of: usize,
    pub group: usize,
    pub text: String,
    /// Its cell as an aggregate's (`AggDef::cell`), keyed besides by the number it needs, and how many of its
    /// members' premises are the rule's before it.
    pub cell: (Val, i64, Vec<usize>),
    pub skip: usize,
    /// The group's terms and the number needed, as the rule writes them: where it needs none, a rule of its own
    /// holds it with no member (`add_rule`), and its cell is said from them.
    pub by: Vec<T>,
    pub need: T,
}

/// A dominance rule (`lo <= hi :- body`): its two facts' terms over one numbering of variables, and its body.
#[derive(Clone, Debug)]
pub struct Dom {
    /// The dominance rule's id, which a why names.
    pub id: String,
    pub rel: String,
    pub key: usize,
    pub lo: Vec<T>,
    pub hi: Vec<T>,
    pub body: Vec<RB>,
    pub nvars: usize,
}

/// Whether `to` is read from `from`, at any remove, by `deps`.
pub fn reach(deps: &[Vec<usize>], from: usize, to: usize) -> bool {
    let mut seen = vec![false; deps.len()];
    let mut todo = vec![from];
    while let Some(x) = todo.pop() {
        for &y in deps.get(x).into_iter().flatten() {
            if y == to {
                return true;
            }
            if !std::mem::replace(&mut seen[y], true) {
                todo.push(y);
            }
        }
    }
    false
}

/// A fault of a lattice's contribution: its cell, the rule, the reason, the lattice values it read, the cell by its key.
pub type LatFault = (Val, Val, &'static str, Vec<(usize, Vec<Val>)>, (usize, Vec<Val>));

/// The lattice cells change `at` holds unknown, as the whole evaluation is repeated with the cells it left holes held: every
/// value of those come to be held goes, one held no more is derived again; and the faults of the change before that stand.
#[derive(Default)]
pub struct Hold {
    pub at: u64,
    pub cells: crate::mesh::HashSet<(usize, Vec<Val>)>,
    pub come: Vec<(usize, Vec<Val>)>,
    pub back: Vec<(usize, Vec<Val>)>,
    pub faults: Vec<Val>,
}

#[derive(Default)]
pub struct Program {
    /// `derived_by[$kernel]`, where a rule reads it: each fact a rule derives is written there with the rule.
    pub derived_by: Option<usize>,
    /// The same of what the rules stage for the next tick, which reads it beside its own.
    pub derived_next: Option<usize>,
    /// By relation, the rules concluding it read backwards (`BACK`).
    pub back: Vec<Vec<Back>>,
    /// By plan read backwards that finds a fact only by matching the rows its last premise reads, no key naming it
    /// whole: the plan that reads them once for every fact alike in what is known, and what that is.
    pub alike: crate::mesh::HashMap<usize, (usize, Vec<u16>)>,
    /// By plan of a change (`BACK`): the same from the same row with another premise looked up first. Which reads least
    /// is known when the row is: an argument's place finds every call that has one, its function's name a few.
    pub ways: crate::mesh::HashMap<usize, Vec<usize>>,
    /// The facts given of relations rules conclude too, by id: in a world taken without derivations (`BACK`).
    pub given: std::sync::RwLock<crate::mesh::HashSet<u64>>,
    /// The relations a fact of which keeps which derivation it stands on, by a hash of two bytes (`eval::stand`): of a
    /// recursion, in a world kept without derivations. Empty where none does.
    pub stands: Vec<bool>,
    /// Of each rule, a number its text gives, and the variables its positive premises and its head bind.
    pub said: Vec<(u64, Vec<u16>)>,
    /// Of each rule's premises of a layer below, the columns nothing else of the rule reads (`loose`): a row a change
    /// swaps for one apart from it in those alone moves nothing the rule concludes. Empty where derivations are kept.
    pub loose: Vec<Vec<u64>>,
    /// The relations such a premise reads, and of those the rows the change now evaluated swapped (`eval::swapped`).
    pub loosed: Vec<bool>,
    pub swaps: std::sync::Mutex<crate::mesh::eval::Swaps>,
    pub let_go: std::sync::Mutex<crate::mesh::eval::LetGo>,
    /// Whether a rule concluding the relation reads its own layer: a fact of it may stand on itself, round about.
    pub rec: Vec<bool>,
    /// The cells are reflected as facts: each aggregate's evaluation says which groups it was asked for.
    pub asked_cells: bool,
    /// The groups each aggregate is asked for are rows of a relation of their own, so that a change moves them as any
    /// other: a world that takes its changes itself reads its cells off what it holds.
    pub says_asked: bool,
    /// An aggregate is asked for groups no relation could say.
    pub unsaid: bool,
    /// Per relation, whether a book the plan cuts (`cut[fixpointplan](B)`) makes its facts lemmas: a `why` stops at
    /// one (`[lemma File:Line]`), and `why all` goes on into its proof.
    pub lemma: Vec<bool>,
    /// A subsumptive relation's dominance rules, by the relation.
    pub doms: HashMap<usize, Vec<Dom>>,
    /// What a dominance body reads, by the subsumptive relation: done before it, read whole where it compares.
    pub dom_reads: Vec<(usize, usize)>,
    /// An aggregate read inside its own recursion, stratified by its data: the rule reads its cells as given
    /// (`$dsv`), and rounds feed each round the cells (`$aggv`) the last one sealed, until they settle.
    pub ds: Vec<(usize, usize)>,
    /// What the program would be refused with were its data to close a cycle.
    pub ds_refusal: String,
    /// The cells of `ds` are given in the layer of the recursion that reads them, a layer of the data at a time
    /// (dscycle::Layers), not by rounds of the whole world.
    pub ds_linear: bool,
    /// The layers of the data, by the stratum they are given in, once its first layer has settled.
    pub ds_layers: std::sync::Mutex<HashMap<u32, std::sync::Arc<Result<crate::mesh::dscycle::Layers, String>>>>,
    pub rels: Vec<Rel>,
    /// Relations by name and arity: one name may stand for several.
    pub rel_ix: HashMap<(String, usize), usize>,
    /// Under a cone, the relations it holds: a question of another is the session's to refuse.
    pub coned: Option<Vec<bool>>,
    /// Under a cone, the relations that hold the rows their readers can match and not all of the world's (`cut_from`).
    pub short: Vec<bool>,
    /// Under a cone, by relation, the patterns of the rows its readers can match told by a number, 0 where they read any.
    pub read_by: Vec<u64>,
    /// The relations answered at the call, by name: a view, an answer on demand. Their rows are those the world asked,
    /// not all that hold.
    pub called: std::collections::HashSet<String>,
    /// What the asks of the world's own files left out (`Eval::left_out`): a question about it is refused, and so is
    /// one that says no book of a relation a book of which is here.
    pub left_out: std::collections::HashSet<String>,
    /// Those answered on demand whose rules read only what the world holds whole: under a cone, what it was asked for.
    pub unfolds: std::collections::HashSet<String>,
    /// The views a fact given of them turns into rows, or back (`Eval::view_turns`): such a fact changes the rules.
    pub view_turns: std::collections::HashSet<String>,
    pub arrs: Vec<Arr>,
    pub stores: Vec<Store>,
    arr_ix: HashMap<(usize, Vec<usize>), usize>,
    pub rules: Vec<Rule>,
    pub plans: Vec<Plan>,
    /// Per layer, the plans that start it from every fact.
    pub naive: Vec<Vec<usize>>,
    pub aggs: Vec<AggDef>,
    pub trees: Vec<TreeDef>,
    pub thrs: Vec<ThrDef>,
    pub strata: u32,
    /// What each relation is layered above: (reader, read, layers between), and those of them no rule reads by.
    pub reads: Vec<(usize, usize, u32)>,
    pub unread: std::ops::Range<usize>,
    /// What each relation is told by (mesh/layers.rs), but for its rows; empty until they are taken.
    pub sigs: Vec<super::ask::Told>,
    /// The names `fold_name` gave.
    folds: crate::mesh::HashSet<String>,
    /// The facts the evaluation may derive (0: no wall), and how many it did; past it no new fact is taken.
    pub budget: u64,
    pub spent: std::sync::atomic::AtomicU64,
    /// The lowest stratum the wall stopped a fact in, kept as `u32::MAX - stratum` (0: none): a lattice from it up is open.
    pub cut_from: std::sync::atomic::AtomicU64,
    /// What reads what the wall stopped, by the count of relations it had stopped when said; the stock evaluator
    /// (`--strata`) runs every stratum, its table judged at the end.
    pub stopped: std::sync::Mutex<(usize, Vec<bool>)>,
    pub stops_readers: bool,
    given_alone: std::sync::OnceLock<Vec<bool>>,
    /// The relations the wall stopped a fact of.
    pub cut_rels: std::sync::Mutex<std::collections::BTreeSet<usize>>,
    pub wall: &'static str,
    /// Relations whose rows the space does not count.
    pub unspaced: Vec<bool>,
    /// The members of a cell a layer of the data gives, and the cell: the layer's fold, no step.
    pub members: Vec<bool>,
    /// Each derived fact keeps how it was derived; off where the world says `sealed(provenance)`.
    pub wit: bool,
    /// What a derivation of each rule keeps beside its fact (mesh/form.rs).
    pub forms: std::sync::Arc<crate::mesh::form::Forms>,
    /// `hole[$kernel]`, where a rule reads it: what a builtin or an aggregate could not compute.
    pub hole: Option<usize>,
    /// `unknown[Book]` of each relation, where a rule reads it: a tuple a hole left out is noted there, unknown too.
    pub meta_unk: Vec<Option<usize>>,
    /// Where the shrug rows are written: each unknown and hole with what it was reached from, for their roots.
    pub edges_on: bool,
    /// The hulls declared `widen N`: N, and the integers written in the rules of each one's recursion, ascending.
    pub widen: HashMap<usize, (u64, Vec<i64>)>,
    /// The rules whose contributions to a widened hull count: they read its recursion.
    pub widen_rec: crate::mesh::HashSet<usize>,
    /// The widened cells, each held at its value: taking no contribution while the descent gathers what the rules
    /// contribute from it (`narrowing`), or withdrawn, unknown, once it closed.
    pub frozen: HashMap<(usize, Vec<Val>), Val>,
    pub narrowing: bool,
    /// The lattice cells an evaluation before this one left holes: they take no known value, as the current
    /// engine withdraws a holed cell's value from every reader.
    pub held_holes: crate::mesh::HashSet<(usize, Vec<Val>)>,
    /// The lattice cells the change at hand said are holes (each with whether by a type error), and what the change after
    /// it holds.
    pub cells_said: std::sync::Mutex<crate::mesh::HashSet<(usize, Vec<Val>, bool)>>,
    pub hold: std::sync::Mutex<std::sync::Arc<Hold>>,
    /// The rows of `hole` of the faults an evaluation before this one met round a recursion it now holds.
    pub ring_faults: Vec<Val>,
    /// Per relation, whether any worker stored an unknown row of it: a read of one never so is a plain read.
    pub unk_rows: Vec<std::sync::atomic::AtomicBool>,
    /// Of each relation, whether a rule of it met a hole or an unknown, whatever came of it.
    pub met: Vec<std::sync::atomic::AtomicBool>,
    /// Of each relation, the hash in no order of the rows a hole left unknown.
    pub unk_sum: Vec<std::sync::atomic::AtomicU64>,
    /// Per relation, whether a change can not say again what is unknown of it (`delta::deep`).
    pub deep: Vec<bool>,
    /// Per relation, the columns a row left unknown holds a value not known at.
    pub wild_at: Vec<std::sync::atomic::AtomicU64>,
    /// A hole of no rule's own was said, which a change can not say again.
    pub deep_met: std::sync::atomic::AtomicBool,
    /// Per rule, the change up to which it is to be run again for the faults it met: they are said anew by each.
    pub faulted_at: Vec<std::sync::atomic::AtomicU64>,
    /// The change the tables of what is unknown below were last emptied for.
    pub said_anew: std::sync::Mutex<u64>,
    /// The holes the world was given, which no change takes out.
    pub holes_given: crate::mesh::HashSet<[Val; 2]>,
    /// The holes said before the change at hand and not yet said by it, where a rule reads holes.
    pub stale_holes: std::sync::Mutex<crate::mesh::HashSet<[Val; 2]>>,
    /// The holes of rules that read holes themselves, by the rule: the first layer past the one that says them. A fault is
    /// said by the rule's own layer, an unknown left out by the next.
    pub holes_late: crate::mesh::HashMap<Val, u32>,
    /// Per rule of those, the holes asked for by rules not settled after it, and how the world is refused if one is said.
    pub hole_ring: crate::mesh::HashMap<Val, Vec<(Vec<T>, String)>>,
    /// The relations a rule with an aggregate concludes: a cell's value.
    pub agg_heads: crate::mesh::HashSet<usize>,
    /// A subsumptive cell in conflict: its parties, the values its dominance is no order over.
    pub conflicts: std::sync::Mutex<HashMap<Val, Vec<Val>>>,
    /// An aggregate's cell holes, said only where its rule asks the cell, as the current engine folds a cell when asked.
    pub cell_holes: std::sync::Mutex<HashMap<Val, Vec<String>>>,
    /// A cell whose regions were more than the cap: how many.
    pub regions_capped: std::sync::Mutex<HashMap<Val, i64>>,
    /// An aggregate's group decided though members of it are not known, by its relation and key: the unknowns its value
    /// is the same under every value of.
    pub regions_decided: std::sync::Mutex<HashMap<(usize, Vec<Val>), Vec<Val>>>,
    /// The holes this tick made, which one a tick before may have made too.
    pub holed_now: std::sync::Mutex<crate::mesh::HashSet<(Val, Val)>>,
    /// An unknown row (by `fid`) that rests on labeled unknowns: those it read, and whether it exists in every completion.
    pub row_labels: std::sync::Mutex<HashMap<u64, (Vec<Val>, bool)>>,
    /// The rules a fault of their own was met in, by their marker, and the cells a fault holed.
    pub faulted_rules: std::sync::Mutex<crate::mesh::HashSet<Val>>,
    /// The atoms the alternating fixpoint left undefined, as a shrug names them.
    pub undefined: crate::mesh::HashSet<Val>,
    /// The unknowns only faults reached (by `fid`), each with the round that said so: what reads one positively after
    /// that round withdraws no support. (A round reads what the rounds before it said, whichever worker is first.)
    pub plain: std::sync::Mutex<HashMap<u64, u64>>,
    /// Each unknown (a cell, or a tuple), the unknown it was first reached from and by which rule.
    pub unk_via: std::sync::Mutex<HashMap<(bool, usize, Vec<Val>), crate::mesh::HashSet<((bool, usize, Vec<Val>), Val)>>>,
    /// Those a fault of their own left unknown, whatever else they were reached from.
    pub unk_own: std::sync::Mutex<crate::mesh::HashSet<(bool, usize, Vec<Val>)>>,
    /// The unknowns concluded with their support withdrawn, likewise: what reads one is withdrawn too.
    pub wd_rows: std::sync::Mutex<HashMap<u64, u64>>,
    /// Each fault of a lattice's contribution: its cell, the rule, the reason, and the lattice values it read; a
    /// fault on a value since improved on leaves no hole.
    pub lat_faults: std::sync::Mutex<Vec<LatFault>>,
    /// The lattice cells whose overflows an evaluation before found over values since improved on: such a firing
    /// fails here.
    pub moot: crate::mesh::HashSet<(usize, Vec<Val>)>,
    /// Each lattice cell an unknown cell's contribution withdrew: (cell's relation, key, the cell it read, its key, rule).
    pub reached: std::sync::Mutex<Vec<(usize, Vec<Val>, usize, Vec<Val>, Val)>>,
    /// Per widened cell, what the why of its hole says: each widening it took and each narrowing.
    pub wmarks: HashMap<(usize, Vec<Val>), (Vec<[Val; 4]>, Vec<[Val; 3]>)>,
    /// What each relation's rules read, where a hull is widened.
    pub wdeps: Vec<Vec<usize>>,
    pub edges: std::sync::Mutex<Vec<(u64, u64)>>,
    /// Each value of a subsumptive relation a value dominated, first: (relation, beaten, by, the dominance rule).
    pub beaten: std::sync::Mutex<Vec<(usize, Vec<Val>, Vec<Val>, String)>>,
    /// The firings that gave a value already dominated as it came: (relation, value, firing).
    pub late: std::sync::Mutex<Vec<(usize, Vec<Val>, Vec<u64>)>>,
    /// The dominated values the rules conclude from what stands. One reached only from a value since dominated is
    /// not among them: whether it was ever met is the order the workers ran in, no answer.
    pub sub_given: std::sync::Mutex<crate::mesh::HashSet<(usize, Vec<Val>)>>,
    /// The values a front dominated and the facts that rested only on them: none stands, though its row is kept.
    pub withdrawn: std::sync::RwLock<crate::mesh::HashSet<u64>>,
    /// Some rule reads holes: an aggregate's members are then only those of the groups its rule asks, as the
    /// current engine folds only the cells it is asked, so no hole is said of a cell nobody asked.
    reads_holes: bool,
    /// Of each relation of a world handed on, the plans and the stores `handed_on` took from it.
    aside: Vec<[Vec<usize>; 3]>,
}

pub fn rb_rels(b: &[RB], out: &mut Vec<String>) {
    for x in b {
        match x {
            RB::Pos(l) | RB::Neg(l) => {
                let n = l.rel.split('[').next().unwrap_or("").to_string();
                if !out.contains(&n) {
                    out.push(n);
                }
            }
            RB::Agg(a) => rb_rels(&a.body, out),
            RB::Op(..) => {}
        }
    }
}

/// The id a rule's text begins with; an aggregate's members are their rule's.
pub fn rule_id(text: &str) -> Val {
    let t = text.split_once(" of ").filter(|_| text.starts_with('$')).map_or(text, |x| x.1);
    crate::mesh::val::dict().atom(t.split(' ').next().unwrap_or(""))
}

/// A rule as a front end gives it: relations by name.
#[derive(Clone, Debug)]
pub struct RRule {
    pub text: String,
    pub head: RawLit,
    pub body: Vec<RB>,
    pub nvars: usize,
    /// The variables' names, for a why; empty where the front end keeps none.
    pub names: Vec<String>,
    /// The premises a rule was given after its own: the equalities of a call it answers on demand, the open
    /// answers it is not to read.
    pub added: usize,
}

impl RRule {
    /// Whether a premise of the rule, an aggregate's members among them, reads a relation `is` takes.
    pub fn reads(&self, is: &dyn Fn(&str) -> bool) -> bool {
        fn any(b: &RB, is: &dyn Fn(&str) -> bool) -> bool {
            match b {
                RB::Pos(l) | RB::Neg(l) => is(&l.rel),
                RB::Agg(a) => brk!("ledger_unread_in_aggregate" => false; a.body.iter().any(|b| any(b, is))),
                _ => false,
            }
        }
        self.body.iter().any(|b| any(b, is))
    }
}

#[derive(Clone, Debug)]
pub enum RB {
    Pos(RawLit),
    Neg(RawLit),
    Op(String, T, T),
    Agg(RAgg),
}

#[derive(Clone, Debug)]
pub struct RAgg {
    pub op: String,
    pub result: T,
    pub vals: Vec<T>,
    pub keys: Vec<T>,
    pub body: Vec<RB>,
    /// Its members in more books than one, each book of a variable only the aggregate names: what each writes, with
    /// where its part of `body` ends. Empty: the one the aggregate writes.
    pub parts: Vec<(Vec<T>, Vec<T>, usize)>,
    /// The books the rule's copy fixes, each a shared variable of the aggregate: its place among them.
    pub books: Vec<(usize, Val)>,
}

impl RAgg {
    pub fn each(&self) -> Vec<RAgg> {
        if self.parts.is_empty() {
            return vec![self.clone()];
        }
        let from = std::iter::once(0).chain(self.parts.iter().map(|p| p.2));
        self.parts.iter().zip(from).map(|((vals, keys, to), from)| RAgg { vals: vals.clone(), keys: keys.clone(), body: self.body[from..*to].to_vec(), parts: Vec::new(), ..self.clone() }).collect()
    }
}

#[derive(Clone, Debug)]
pub struct RawLit {
    pub rel: String,
    pub args: Vec<T>,
}

/// What a text gave: its rules, and its facts as rows by relation name.
#[derive(Default)]
pub struct Piece {
    pub rules: Vec<RRule>,
    pub facts: HashMap<String, (usize, Vec<Val>)>,
    pub refused: Vec<String>,
}

/// Where each of `vars` stands in `named`, once.
fn places(vars: &[u16], named: &[u16]) -> Vec<usize> {
    let mut at: Vec<usize> = Vec::new();
    for v in vars {
        if let Some(i) = named.iter().position(|x| x == v).filter(|i| !at.contains(i)) {
            at.push(i);
        }
    }
    at
}

/// The `nth` `op(...)` the rule's text holds, its parentheses balanced.
fn agg_text(rule: &str, op: &str, nth: usize) -> String {
    let rule = &rule.replace("@now", "");
    let Some((a, _)) = rule.match_indices(&format!("{op}(")).nth(nth) else { return format!("{op}(...)") };
    let mut depth = 0;
    for (i, c) in rule[a..].char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return rule[a..a + i + 1].to_string();
                }
            }
            _ => {}
        }
    }
    format!("{op}(...)")
}

/// A rank key as written: whether `desc(..)`, and the key without its `asc(..)` or `desc(..)`.
fn key_dir(t: &T) -> (bool, T) {
    if let T::Func(f, xs) = t {
        if xs.len() == 1 {
            match val::dict().text(*f).as_deref() {
                Some("desc") => return (true, xs[0].clone()),
                Some("asc") => return (false, xs[0].clone()),
                _ => {}
            }
        }
    }
    (false, t.clone())
}

pub fn rel_name(name: &str, book: &str) -> String {
    format!("{name}[{book}]")
}

fn lit_name(h: &Heap, rel: u32, book: &Book) -> Result<String, String> {
    match book {
        Book::Bare => Ok(rel_name(h.name(rel), "main")),
        Book::Named(b) => Ok(rel_name(h.name(rel), h.name(*b))),
        Book::Var(_) => Err("a book named by a variable is not built yet".into()),
    }
}

/// A term of the heap; `vars` numbers the variables met, `fixed` gives some of them a value.
pub fn term(h: &Heap, t: crate::term::Term, vars: &mut Vec<u32>, fixed: &[(u32, Val)]) -> T {
    let d = val::dict();
    crate::walk::fold(vars, t, |vars, t| Node::Is(match t.kind() {
        TermK::Int(i) => T::Const(val::int(i)),
        TermK::Atom(s) => T::Const(d.atom(h.name(s))),
        TermK::Str(s) => T::Const(d.str(h.name(s))),
        TermK::Var(s) => match fixed.iter().find(|(f, _)| *f == s) {
            Some((_, v)) => T::Const(*v),
            None => T::Var(vars.iter().position(|v| *v == s).unwrap_or_else(|| {
                vars.push(s);
                vars.len() - 1
            }) as u16),
        },
        TermK::Func(f) => return Node::In(f, h.fargs(f).to_vec()),
    }), |_, f, args| {
        let name = d.atom(h.name(h.fname(f)));
        if args.iter().all(|a| matches!(a, T::Const(_))) {
            let vs: Vec<Val> = args.iter().map(|a| if let T::Const(v) = a { *v } else { unreachable!() }).collect();
            // a ground set has one spelling wherever it is written
            T::Const(if h.name(h.fname(f)) == "set" && !vs.is_empty() { crate::mesh::join::set(vs) } else { d.func(name, &vs) })
        } else {
            T::Func(name, args)
        }
    })
}

/// One parsed piece of text into rules and fact rows.
pub fn read(h: &Heap, clauses: &[Clause], piece: &mut Piece) -> Result<(), String> {
    for c in clauses {
        if let Err(e) = read_one(h, c, piece) {
            piece.refused.push(e);
        }
    }
    Ok(())
}

fn read_one(h: &Heap, c: &Clause, piece: &mut Piece) -> Result<(), String> {
    if c.lattice.is_some() || c.tag || c.dom.is_some() || c.ord.is_some() || c.structure.is_some() || c.want {
        return Err(format!("not built yet: {}", crate::rofl_parse::show(h, c)));
    }
    if c.head.tense != Tense::Now {
        return Err(format!("not built yet, a tense: {}", crate::rofl_parse::show(h, c)));
    }
    let mut vars = Vec::new();
    let rel = lit_name(h, c.head.rel, &c.head.book)?;
    let args: Vec<T> = c.head.args.iter().map(|a| term(h, *a, &mut vars, &[])).collect();
    if c.body.is_empty() && vars.is_empty() {
        let e = piece.facts.entry(rel).or_insert((args.len(), Vec::new()));
        e.1.extend(args.iter().map(|a| if let T::Const(v) = a { *v } else { unreachable!() }));
        return Ok(());
    }
    let mut body = Vec::new();
    for e in &c.body {
        match e {
            Elem::Pos(l) | Elem::Neg(l) => {
                if l.tense != Tense::Now {
                    return Err(format!("not built yet, a tense: {}", crate::rofl_parse::show(h, c)));
                }
                let r = RawLit { rel: lit_name(h, l.rel, &l.book)?, args: l.args.iter().map(|a| term(h, *a, &mut vars, &[])).collect() };
                body.push(if matches!(e, Elem::Neg(_)) { RB::Neg(r) } else { RB::Pos(r) });
            }
            Elem::Builtin(op, l, r) => body.push(RB::Op(h.name(*op).to_string(), term(h, *l, &mut vars, &[]), term(h, *r, &mut vars, &[]))),
            Elem::Agg(_) => return Err(format!("not built yet in text, an aggregate: {}", crate::rofl_parse::show(h, c))),
        }
    }
    piece.rules.push(RRule { text: crate::rofl_parse::show(h, c), head: RawLit { rel, args }, body, nvars: vars.len(), names: Vec::new(), added: 0 });
    Ok(())
}

pub(crate) fn rb_vars(b: &RB, out: &mut Vec<u16>) {
    match b {
        RB::Pos(l) | RB::Neg(l) => l.args.iter().for_each(|t| t.vars(out)),
        RB::Op(_, l, r) => {
            l.vars(out);
            r.vars(out);
        }
        RB::Agg(a) => {
            a.result.vars(out);
            a.vals.iter().chain(a.keys.iter()).for_each(|t| t.vars(out));
            a.body.iter().for_each(|x| rb_vars(x, out));
        }
    }
}

/// The premises before an aggregate that its members may read: the positive ones, and each test or let whose
/// variables they bind (not one that reads an aggregate's value).
fn bound_prefix(body: &[RB]) -> Vec<RB> {
    let mut have = Vec::new();
    body.iter().filter(|x| matches!(x, RB::Pos(_))).for_each(|x| pos_binds(x, &mut have));
    let mut out: Vec<RB> = Vec::new();
    for x in body {
        match x {
            RB::Pos(_) => out.push(x.clone()),
            RB::Op(op, l, e) => {
                let mut need = Vec::new();
                if op == "is" || op == "in" {
                    e.vars(&mut need);
                } else {
                    rb_vars(x, &mut need);
                }
                let all = |t: &T| {
                    let mut vs = Vec::new();
                    t.vars(&mut vs);
                    vs.iter().all(|v| have.contains(v))
                };
                if need.iter().all(|v| have.contains(v)) || (op == "=" && (all(l) || all(e))) {
                    pos_binds(x, &mut have);
                    out.push(x.clone());
                }
            }
            _ => {}
        }
    }
    out
}

pub(crate) fn pos_binds(b: &RB, out: &mut Vec<u16>) {
    match b {
        RB::Pos(l) => l.args.iter().for_each(|t| t.vars(out)),
        RB::Op(op, l, _) if op == "in" => l.vars(out),
        RB::Op(op, l, r) if op == "=" || op == "is" => {
            l.vars(out);
            if op == "=" {
                r.vars(out);
            }
        }
        RB::Agg(a) => a.result.vars(out),
        _ => {}
    }
}

/// The columns of premise `a` of rule `r` nothing else of the rule reads, a bit each: it asks only that a row is there.
pub fn loose(r: &Rule, a: &Atom) -> u64 {
    let mut all = Vec::new();
    r.head.args.iter().for_each(|t| t.vars(&mut all));
    for b in &r.body {
        match b {
            B::Pos(x) | B::Neg(x) => x.args.iter().for_each(|t| t.vars(&mut all)),
            B::Op(_, l, x) => [l, x].into_iter().for_each(|t| t.vars(&mut all)),
            B::Agg(_, args) => args.iter().for_each(|t| t.vars(&mut all)),
        }
    }
    let once = |t: &T| matches!(t, T::Var(v) if all.iter().filter(|x| *x == v).count() == 1);
    a.args.iter().take(64).enumerate().filter(|(_, t)| once(t)).fold(0, |m, (i, _)| m | 1 << i)
}

/// Whether rule `r` asks of its premise `a` only that the lattice cell is there: nothing else of it reads the value.
pub fn only_there(r: &Rule, a: &Atom) -> bool {
    let n = a.args.len();
    (1..=64).contains(&n) && loose(r, a) >> (n - 1) & 1 == 1
}

fn const_ints(c: Val, out: &mut std::collections::BTreeSet<i64>) {
    crate::walk::any(c, |c, todo| {
        out.extend(val::as_int(c));
        todo.extend(val::dict().args_of(c));
        false
    });
}

fn ints(t: &T, out: &mut std::collections::BTreeSet<i64>) {
    match t {
        T::Const(c) => const_ints(*c, out),
        T::Func(_, a) => a.iter().for_each(|x| ints(x, out)),
        T::Var(_) => {}
    }
}

/// Whether a relation of the kernel's is asked, beside those a session reads after every evaluation.
fn asks_of_kernel(ask: &[String]) -> bool {
    let mut h = crate::term::Heap::default();
    let v = crate::reflect::Vocab::new(&mut h);
    ask.iter().filter(|a| !["scan_request", "want_of", "permit"].contains(&a.as_str())).any(|a| {
        let s = h.intern(a.split(['[', '/']).next().unwrap_or(a));
        v.is_reserved(s) || a.starts_with('$')
    })
}

impl Program {
    /// The wall refused a fact of `rel`: its stratum and every one above it are cut.
    pub fn cut(&self, rel: usize) {
        self.cut_from.fetch_max(u64::from(u32::MAX - self.rels[rel].stratum), std::sync::atomic::Ordering::Relaxed);
        self.cut_rels.lock().unwrap().insert(rel);
    }

    /// Whether no rule and no fold makes a row of `rel`.
    pub fn given_alone(&self, rel: usize) -> bool {
        self.given_alone.get_or_init(|| {
            let mut given = vec![true; self.rels.len()];
            self.rules.iter().map(|x| x.head.rel).chain(self.aggs.iter().map(|a| a.into)).for_each(|r| given[r] = false);
            given
        }).get(rel).copied().unwrap_or(false)
    }

    /// Whether `rel` reads, through rules and folds, what the wall stopped: past the space wall it does not run.
    pub fn reads_the_cut(&self, rel: usize) -> bool {
        let cut = self.cut_rels.lock().unwrap();
        let mut st = self.stopped.lock().unwrap();
        if st.0 != cut.len() || st.1.len() != self.rels.len() {
            // (a given relation past the wall is still given: what reads it runs)
            let mut hit = vec![false; self.rels.len()];
            for &r in cut.iter().filter(|&&r| !self.given_alone(r)) {
                hit[r] = true;
            }
            let mut grew = true;
            while grew {
                grew = false;
                for a in &self.aggs {
                    if hit[a.of] && !hit[a.into] {
                        hit[a.into] = true;
                        grew = true;
                    }
                }
                grew |= self.hit_more(&mut hit);
            }
            *st = (cut.len(), hit);
        }
        st.1[rel]
    }

    /// The heads of the rules that read what is hit, hit too; whether any was new.
    fn hit_more(&self, hit: &mut [bool]) -> bool {
        let mut grew = false;
        for r in &self.rules {
            let reads = r.body.iter().any(|b| match b {
                B::Pos(a) | B::Neg(a) => hit[a.rel],
                B::Agg(i, _) => hit[self.aggs[*i].read] || hit[self.aggs[*i].of],
                B::Op(..) => false,
            });
            if reads && !hit[r.head.rel] {
                hit[r.head.rel] = true;
                grew = true;
            }
        }
        grew
    }

    /// The lattices the wall left open: of a stratum above the one it cut, or of that stratum and reading what it
    /// stopped (a lattice beside the cut that settled before it is closed), or every one where it named none (the
    /// memory wall).
    pub fn open_lattices(&self) -> Vec<&str> {
        let c = self.cut_from.load(std::sync::atomic::Ordering::Relaxed);
        let from = if c == 0 { 0 } else { u32::MAX - c as u32 };
        // what the wall stopped, and every relation of its stratum that reads it
        let mut hit = vec![false; self.rels.len()];
        for &r in self.cut_rels.lock().unwrap().iter() {
            hit[r] = true;
        }
        while self.hit_more(&mut hit) {}
        let open = |(i, r): &(usize, &Rel)| c == 0 || r.stratum > from || r.stratum == from && (hit[*i] || r.fin.is_some_and(|f| hit[f]));
        let mut v: Vec<&str> = self.rels.iter().enumerate().filter(|x| x.1.lat.is_some() && open(x)).map(|(_, r)| r.name.split('[').next().unwrap_or(&r.name)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Per relation, those its rules read.
    pub fn deps(&self) -> Vec<Vec<usize>> {
        let mut deps: Vec<Vec<usize>> = vec![Vec::new(); self.rels.len()];
        for r in &self.rules {
            for b in &r.body {
                match b {
                    B::Pos(a) | B::Neg(a) => deps[r.head.rel].push(a.rel),
                    B::Agg(i, _) => deps[r.head.rel].extend([self.aggs[*i].read, self.aggs[*i].of]),
                    B::Op(..) => {}
                }
            }
        }
        for a in &self.aggs {
            deps[a.into].push(a.of);
        }
        deps
    }

    /// The widenings: each hull's N, its thresholds and the rules that count toward it.
    pub fn set_widen(&mut self, widens: &[(String, u64)]) {
        if widens.is_empty() {
            return;
        }
        let n = self.rels.len();
        let deps = self.deps();
        let reach = |from: usize| {
            let mut seen = vec![false; n];
            let mut todo = vec![from];
            while let Some(x) = todo.pop() {
                for &y in &deps[x] {
                    if !seen[y] {
                        seen[y] = true;
                        todo.push(y);
                    }
                }
            }
            seen
        };
        let all: Vec<Vec<bool>> = (0..n).map(reach).collect();
        for (name, w) in widens {
            let Some(h) = self.rels.iter().position(|r| &r.name == name) else { continue };
            let mut th = std::collections::BTreeSet::new();
            for (i, r) in self.rules.iter().enumerate() {
                let g = r.head.rel;
                if g == h && r.body.iter().any(|b| match b {
                    B::Pos(a) | B::Neg(a) => a.rel == h || all[a.rel][h],
                    B::Agg(i, _) => all[self.aggs[*i].read][h],
                    B::Op(..) => false,
                }) {
                    self.widen_rec.insert(i);
                }
                if !(g == h || (all[g][h] && all[h][g])) {
                    continue;
                }
                for b in &r.body {
                    match b {
                        B::Pos(a) | B::Neg(a) => a.args.iter().for_each(|t| ints(t, &mut th)),
                        B::Op(_, l, e) => {
                            ints(l, &mut th);
                            ints(e, &mut th);
                        }
                        B::Agg(_, args) => args.iter().for_each(|t| ints(t, &mut th)),
                    }
                }
            }
            self.widen.insert(h, (*w, th.into_iter().collect()));
        }
        self.wdeps = deps;
    }

    /// Whether `from`'s rules read `to`, at any remove.
    pub fn reaches(&self, from: usize, to: usize) -> bool {
        reach(&self.wdeps, from, to)
    }

    pub fn rel(&mut self, name: &str, arity: usize) -> usize {
        let k = (name.to_string(), arity);
        if let Some(&i) = self.rel_ix.get(&k) {
            return i;
        }
        self.rels.push(Rel { name: name.to_string(), arity, stratum: 0, arrs: Vec::new(), stores: Vec::new(), deltas: Vec::new(), negs: Vec::new(), tree: None, last_read: 0, lat: None, fin: None, own: None, thr: None, open: false });
        self.rel_ix.insert(k, self.rels.len() - 1);
        self.rels.len() - 1
    }

    /// The order arrangement `a` keeps its rows in: its store's once stores are made, else its key and the rest.
    pub fn perm(&self, a: usize) -> Vec<usize> {
        let arr = &self.arrs[a];
        if arr.store != usize::MAX {
            return self.stores[arr.store].perm.clone();
        }
        let mut perm = arr.key.clone();
        perm.extend((0..self.rels[arr.rel].arity).filter(|c| !arr.key.contains(c)));
        perm
    }

    /// The stores: the keys of a relation nested one in another are served by one order of its columns. A key of
    /// no column is a store of its own, since a store is cut among workers by its shortest key.
    fn make_stores(&mut self) {
        for rel in 0..self.rels.len() {
            let mut arrs = self.rels[rel].arrs.clone();
            arrs.sort_by_key(|&a| (std::cmp::Reverse(self.arrs[a].key.len()), a));
            let mut chains: Vec<Vec<usize>> = Vec::new();
            for a in arrs {
                let key = &self.arrs[a].key;
                let fit = (!key.is_empty())
                    .then(|| {
                        chains
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| {
                                let last = &self.arrs[*c.last().unwrap()].key;
                                last.len() > key.len() && key.iter().all(|x| last.contains(x))
                            })
                            .min_by_key(|(_, c)| self.arrs[*c.last().unwrap()].key.len())
                            .map(|(i, _)| i)
                    })
                    .flatten();
                match fit {
                    Some(i) => chains[i].push(a),
                    None => chains.push(vec![a]),
                }
            }
            for c in chains {
                let mut perm: Vec<usize> = Vec::new();
                let mut ks = Vec::new();
                for &a in c.iter().rev() {
                    perm.extend(self.arrs[a].key.iter().filter(|x| !perm.contains(x)).collect::<Vec<_>>());
                    ks.push(self.arrs[a].key.len());
                }
                let rest: Vec<usize> = (0..self.rels[rel].arity).filter(|x| !perm.contains(x)).collect();
                perm.extend(rest);
                let s = self.stores.len();
                for (ki, &a) in c.iter().rev().enumerate() {
                    self.arrs[a].store = s;
                    self.arrs[a].ki = ki;
                }
                self.stores.push(Store { rel, perm, ks });
                self.rels[rel].stores.push(s);
            }
        }
    }

    fn arr(&mut self, rel: usize, mut key: Vec<usize>) -> usize {
        key.sort_unstable();
        key.dedup();
        if let Some(&a) = self.arr_ix.get(&(rel, key.clone())) {
            return a;
        }
        self.arrs.push(Arr { rel, key: key.clone(), store: usize::MAX, ki: 0, open: false });
        let a = self.arrs.len() - 1;
        self.rels[rel].arrs.push(a);
        self.arr_ix.insert((rel, key), a);
        a
    }

    fn atom(&mut self, l: &RawLit) -> Result<Atom, String> {
        Ok(Atom { rel: self.rel(&l.rel, l.args.len()), args: l.args.clone() })
    }

    /// The name of what premise `k` of rule `r` folds, by the rule and the place, never by a count of them: a world
    /// kept is taken on by its relations' names, and a rule gone would give another's fold its name.
    fn fold_name(&mut self, prefix: &str, r: &RRule, k: usize) -> String {
        let id = format!("{}x{k}h{}", val::dict().text(rule_id(&r.text)).unwrap_or_default(), crate::store::fnv64(&format!("{:?}{:?}", r.head, r.body)));
        // (a name this build gave, not one a kept world brought: that one is the same fold, found again)
        (0..).map(|n| if n == 0 { id.clone() } else { format!("{id}n{n}") }).find(|t| self.folds.insert(format!("{prefix}{t}"))).unwrap_or(id)
    }

    /// A rule with its aggregates taken out into relations of their own.
    /// The members of the aggregate `a`, premise `k` of `r`, as a relation concluded by a rule of its own; and how many
    /// premises of `r` that rule reads before the aggregate's.
    fn members(&mut self, r: &RRule, k: usize, a: &RAgg, corr: &[u16], name: String, args: &dyn Fn(&RAgg) -> Vec<T>) -> Result<(usize, usize), String> {
        // a correlation the members do not bind themselves (`?AX is ?X + ?DX`) comes from the premises before; where the
        // holes are read, so does every one: a group nothing asks leaves none
        let mut own = Vec::new();
        a.body.iter().for_each(|x| pos_binds(x, &mut own));
        let mut body: Vec<RB> = Vec::new();
        if corr.iter().any(|v| !own.contains(v)) || (self.reads_holes && !corr.is_empty()) {
            body.extend(bound_prefix(&r.body[..k]));
        }
        let skip = body.len();
        for part in a.each() {
            let body = body.iter().chain(&part.body).cloned().collect();
            self.add_rule(&RRule { text: format!("{name} of {}", r.text), head: RawLit { rel: name.clone(), args: args(&part) }, body, nvars: r.nvars, names: r.names.clone(), added: 0 })?;
        }
        Ok((self.rel_ix[&(name, args(a).len())], skip))
    }

    /// The groups premise `k` of `r`, an aggregate over `by`, is asked for, `before` the premises written before it: a
    /// cell is asked only past every one of them. `whole`: they bind its whole key.
    #[allow(clippy::too_many_arguments)]
    fn asks(&mut self, r: &RRule, k: usize, before: &[B], by: &[T], share: Option<(T, usize)>, whole: bool, name: &str) -> Asked {
        if !whole && share.is_none() {
            return Asked::Untold;
        }
        let mut key = by.to_vec();
        if let Some((t, at)) = share {
            key.insert(at, t);
        }
        if whole && before.iter().any(|b| matches!(b, B::Pos(_))) {
            if !self.says_asked {
                return Asked::Untold;
            }
            let rel = self.rel(&format!("$asks|{name}"), key.len());
            self.rules.push(Rule { head: Atom { rel, args: key }, body: before.to_vec(), nvars: r.nvars, names: r.names.clone(), added: 0, stratum: 0, text: format!("$asks|{name} of {}", r.text), rid: rule_id(&r.text) });
            return Asked::Rows(rel);
        }
        if whole && k == 0 && !r.body.iter().any(|b| matches!(b, RB::Pos(_))) {
            return Asked::Once(key);
        }
        self.unsaid = true;
        Asked::Untold
    }

    fn add_rule(&mut self, r: &RRule) -> Result<(), String> {
        // `at_least(N, ...)` with N at most 0 holds with no member: a rule of its own without the threshold
        if let Some(k) = r.body.iter().position(|b| matches!(b, RB::Agg(a) if a.op == "atleast")) {
            let RB::Agg(a) = &r.body[k] else { unreachable!() };
            let mut inner = Vec::new();
            a.vals.iter().for_each(|t| t.vars(&mut inner));
            a.body.iter().for_each(|x| rb_vars(x, &mut inner));
            let mut elsewhere = Vec::new();
            r.head.args.iter().for_each(|t| t.vars(&mut elsewhere));
            r.body.iter().enumerate().filter(|(j, _)| *j != k).for_each(|(_, x)| rb_vars(x, &mut elsewhere));
            let mut before = Vec::new();
            r.body[..k].iter().for_each(|x| pos_binds(x, &mut before));
            // only where the threshold binds nothing the rest needs
            if inner.iter().all(|v| !elsewhere.contains(v) || before.contains(v)) {
                let mut v = r.clone();
                // a need that is no number is its cell's type error: the group's shared values and the need name it
                let mut key: Vec<T> = before.iter().filter(|x| inner.contains(x)).map(|x| T::Var(*x)).collect();
                key.push(a.result.clone());
                v.body[k] = RB::Op("<=thr".into(), T::Func(val::dict().atom("$thr"), key), T::Const(val::int(k as i64 + 1)));
                self.add_rule(&v)?;
            }
        }
        let head = self.atom(&r.head)?;
        let mut body = Vec::new();
        let nvars = r.nvars;
        for (k, b) in r.body.iter().enumerate() {
            match b {
                RB::Pos(l) => body.push(B::Pos(self.atom(l)?)),
                RB::Neg(l) => body.push(B::Neg(self.atom(l)?)),
                RB::Op(op, l, rr) => body.push(B::Op(op.clone(), l.clone(), rr.clone())),
                RB::Agg(a) => {
                    // shared: the aggregate's variables that occur elsewhere in the rule; bound before it, a correlation
                    let mut inner = Vec::new();
                    a.vals.iter().chain(a.keys.iter()).for_each(|t| t.vars(&mut inner));
                    a.body.iter().for_each(|x| rb_vars(x, &mut inner));
                    let mut elsewhere = Vec::new();
                    r.head.args.iter().for_each(|t| t.vars(&mut elsewhere));
                    for (j, x) in r.body.iter().enumerate() {
                        if j != k {
                            rb_vars(x, &mut elsewhere);
                        }
                    }
                    let mut before = Vec::new();
                    r.body[..k].iter().for_each(|x| pos_binds(x, &mut before));
                    let mut res = Vec::new();
                    a.result.vars(&mut res);
                    let mut corr: Vec<u16> = Vec::new();
                    let mut group: Vec<u16> = Vec::new();
                    for v in inner {
                        if elsewhere.contains(&v) && !res.contains(&v) && !corr.contains(&v) && !group.contains(&v) {
                            if before.contains(&v) {
                                corr.push(v);
                            } else {
                                group.push(v);
                            }
                        }
                    }
                    // a subject or a percent the members do not read is no key of the group
                    let share: Option<u16> = match (a.op.as_str(), a.vals.first()) {
                        ("rank", Some(T::Var(v))) if a.keys.is_empty() && a.vals.len() == 2 => Some(*v),
                        ("quantile", Some(T::Var(v))) => Some(*v),
                        _ => None,
                    }
                    .filter(|v| corr.contains(v) && {
                        let mut read = Vec::new();
                        a.body.iter().for_each(|x| rb_vars(x, &mut read));
                        a.vals[1..].iter().chain(a.keys.iter()).for_each(|t| t.vars(&mut read));
                        !read.contains(v)
                    });
                    // a cell is named by every shared variable, the subject too, in the order the aggregate writes them
                    let named: Vec<u16> = corr.iter().chain(group.iter()).copied().collect();
                    let share_at = share.and_then(|v| corr.iter().position(|x| *x == v));
                    if let Some(v) = share {
                        corr.retain(|x| *x != v);
                    }
                    // (a book the rule's copy fixes is in the group as in its cell's name: the cells of two books are two)
                    let books = brk!("cell_book_unnamed" => &[][..]; &a.books[..]);
                    let by: Vec<T> = corr.iter().chain(group.iter()).map(|v| T::Var(*v)).chain(books.iter().map(|b| T::Const(b.1))).collect();
                    let with_books = |mut key: Vec<usize>| {
                        books.iter().enumerate().for_each(|(i, b)| key.insert(b.0.min(key.len()), named.len() + i));
                        key
                    };
                    if a.op == "atleast" {
                        // a threshold: its members by group, each group's count raised by each new one, read as
                        // `count >= N`; monotone, so it may recurse
                        let tk = self.fold_name("$thr", r, k);
                        let of_name = format!("$thr{tk}");
                        let (of, skip) = self.members(r, k, a, &corr, of_name, &|a| [by.clone(), a.vals.clone()].concat())?;
                        let cnt = self.rel(&format!("$thrc{tk}"), by.len() + 1);
                        self.rels[of].own = Some(by.len());
                        self.rels[of].thr = Some(cnt);
                        let mut shared = Vec::new();
                        a.vals.iter().for_each(|t| t.vars(&mut shared));
                        a.body.iter().for_each(|x| rb_vars(x, &mut shared));
                        let key = with_books(places(&shared, &named));
                        self.thrs.push(ThrDef { cnt, of, group: by.len(), text: agg_text(&r.text, "at_least", 0), cell: (rule_id(&r.text), k as i64 + 1, key), skip, by: by.clone(), need: a.result.clone() });
                        let mut args = by;
                        args.push(a.result.clone());
                        body.push(B::Pos(Atom { rel: cnt, args }));
                        continue;
                    }
                    let n = self.aggs.len();
                    let ak = self.fold_name("$agg|", r, k);
                    let of_name = format!("$agg|{ak}");
                    let into_name = format!("$aggv|{ak}");
                    let id = r.text.split(' ').next().unwrap_or_default();
                    if a.op == "rank" && !a.keys.is_empty() && a.keys.len() != a.vals.len() {
                        return Err(format!("program rejected: rule {id}: a rank over a tuple takes a key for every subject: rank(S1, S2 ; K1, desc(K2) : body)"));
                    }
                    if a.op == "rank" && a.keys.is_empty() && a.vals.len() != 2 {
                        return Err(format!("not built yet, the aggregate {}: {}", a.op, r.text));
                    }
                    let of_args = |a: &RAgg| -> Vec<T> {
                        let vals = a.vals[share.is_some() as usize..].iter().cloned();
                        let keys: Vec<T> = match a.op.as_str() {
                            "min" | "max" | "or" | "and" => Vec::new(),
                            "rank" if share.is_none() => a.keys.iter().map(|k| key_dir(k).1).collect(),
                            _ => a.keys.clone(),
                        };
                        by.iter().cloned().chain(vals).chain(keys).collect()
                    };
                    let mut hv = Vec::new();
                    of_args(a).iter().for_each(|t| t.vars(&mut hv));
                    let (of, skip) = self.members(r, k, a, &corr, of_name, &of_args)?;
                    let into = self.rel(&into_name, by.len() + 1);
                    let arr = self.arr(of, (0..by.len()).collect());
                    let empty = (group.is_empty() && (a.op == "count" || a.op == "sum") && brk!("empty_none" => false; true)).then_some(val::int(0));
                    let nth = r.body[..k].iter().filter(|b| matches!(b, RB::Agg(g) if g.op == a.op)).count();
                    let text = agg_text(&r.text, &a.op, nth);
                    let mut shared = Vec::new();
                    a.vals.iter().chain(a.keys.iter()).for_each(|t| t.vars(&mut shared));
                    a.body.iter().for_each(|x| rb_vars(x, &mut shared));
                    let key = with_books(places(&shared, &named));
                    let cell = Some((rule_id(&r.text), k as i64 + 1, key));
                    let pct = (a.op == "quantile").then(|| a.vals[0].clone());
                    let mut reads = Vec::new();
                    rb_rels(&a.body, &mut reads);
                    let desc: Vec<bool> = if a.op == "rank" { a.keys.iter().map(|k| key_dir(k).0).collect() } else { Vec::new() };
                    let params = if share.is_some() { 0 } else if desc.is_empty() { matches!(a.op.as_str(), "quantile" | "rank") as usize } else { desc.len() };
                    let mut bv = Vec::new();
                    a.body.iter().for_each(|x| rb_vars(x, &mut bv));
                    let exact = bv.iter().all(|v| hv.contains(v));
                    let after = k > 0;
                    let asks = self.asks(r, k, &body, &by, share.map(T::Var).zip(share_at), group.is_empty(), &ak);
                    self.aggs.push(AggDef { op: a.op.clone(), of, into, group: by.len(), arr, empty, text, cell, pct, reads, skip, params, desc, read: into, exact, after, share: share.map(T::Var).zip(share_at), asks });
                    let mut args = by;
                    args.push(a.result.clone());
                    body.push(B::Agg(n, args));
                }
            }
        }
        self.rules.push(Rule { head, body, nvars, names: r.names.clone(), added: r.added, stratum: 0, text: r.text.clone(), rid: rule_id(&r.text) });
        Ok(())
    }

    /// Whether the rule of aggregate `ai` looks its cell up by a group bound before it, rather than reading every group.
    pub fn looks_up(&self, ai: usize) -> bool {
        self.plans.iter().any(|p| p.steps.iter().any(|s| matches!(s, Step::Agg { agg, .. } if *agg == ai)))
    }

    /// The rules a question about `ask` needs, and nothing else.
    fn cone(&mut self, ask: &[usize]) {
        // a relation answered on demand holds what every rule asked of it: every rule is kept
        if ask.iter().any(|&a| self.rels.iter().any(|r| r.name.starts_with("$call") && r.name.ends_with(&format!("|{}", self.rels[a].name)))) {
            return;
        }
        let mut need = vec![false; self.rels.len()];
        let mut extra: crate::mesh::HashSet<usize> = Default::default();
        let mut todo: Vec<usize> = ask.to_vec();
        // what the world asks of the outside is answered in a round of its own, whose answers the asked rules may read
        todo.extend(self.rels.iter().enumerate().filter(|(_, r)| ["want_key", "want_of", "want_arg"].contains(&r.name.split('[').next().unwrap_or(""))).map(|(i, _)| i));
        let mut by_head: Vec<Vec<usize>> = vec![Vec::new(); self.rels.len()];
        let mut unknown: Vec<(usize, String)> = Vec::new();
        for (i, rule) in self.rules.iter().enumerate() {
            by_head[rule.head.rel].push(i);
            if let (true, Some(T::Func(f, _))) = (self.rels[rule.head.rel].name.starts_with("unknown["), rule.head.args.first()) {
                unknown.extend(crate::mesh::val::dict().text(*f).map(|n| (i, n)));
            }
        }
        let mut place: crate::mesh::HashMap<&str, usize> = Default::default();
        for (i, r) in self.rels.iter().enumerate() {
            place.entry(r.name.as_str()).or_insert(i);
        }
        while let Some(r) = todo.pop() {
            if std::mem::replace(&mut need[r], true) {
                continue;
            }
            for rule in by_head[r].iter().map(|&i| &self.rules[i]) {
                for b in &rule.body {
                    match b {
                        B::Pos(a) | B::Neg(a) => todo.push(a.rel),
                        B::Agg(i, _) => todo.push(self.aggs[*i].into),
                        B::Op(..) => {}
                    }
                }
            }
            for a in self.aggs.iter().filter(|a| a.into == r) {
                todo.push(a.of);
            }
            // what a rule says is unknown of the relation is part of it
            let base = self.rels[r].name.split('[').next().unwrap_or("");
            for &(i, _) in unknown.iter().filter(|(_, n)| n == base) {
                if extra.insert(i) {
                    for b in &self.rules[i].body {
                        if let B::Pos(a) | B::Neg(a) = b {
                            todo.push(a.rel);
                        }
                    }
                }
            }
            if let Some(t) = self.rels[r].tree {
                todo.push(self.trees[t].of);
            }
            // what the tick before staged is part of the relation
            if let Some((n, b)) = self.rels[r].name.split_once('[') {
                todo.extend(place.get(format!("{n}@next[{b}").as_str()));
            }
            // a negation the alternating fixpoint decides (`p$wfs`) is decided over `p`'s own rules
            if let Some(of) = self.rels[r].name.split_once("$wfs[").map(|(a, b)| format!("{a}[{b}")) {
                todo.extend(place.get(of.as_str()));
            }
            todo.extend(self.dom_reads.iter().filter(|d| d.0 == r).map(|d| d.1));
            for t in &self.thrs {
                if t.cnt == r {
                    todo.push(t.of);
                }
            }
        }
        // a relation the kernel writes of every rule's evaluation holds what every rule did: every rule is kept
        const BLIND: [&str; 14] = ["agg_cell", "agg_member", "agg_member_prem", "agg_sealed", "lattice_member", "lattice_member_prem", "dominated_by", "shrug", "unknown", "stratum", "unstratified", "edb", "derived_by", "hole"];
        if self.rels.iter().zip(&need).any(|(r, &n)| n && BLIND.contains(&r.name.split('[').next().unwrap_or(""))) {
            return;
        }
        let mut i = 0;
        self.rules.retain(|r| {
            i += 1;
            need[r.head.rel] || extra.contains(&(i - 1))
        });
        self.coned = Some(need);
    }

    /// The relations `ask` names: `name` in every book, `name[book]`, or `name[book]/N` of that many arguments alone.
    pub fn named(&self, ask: &[String]) -> Vec<usize> {
        let names: std::collections::HashSet<&str> = ask.iter().map(String::as_str).collect();
        (0..self.rels.len()).filter(|&i| {
            let r = &self.rels[i];
            names.contains(r.name.as_str()) || names.contains(format!("{}/{}", r.name, r.arity).as_str()) || r.name.split('[').next().is_some_and(|n| names.contains(n))
        }).collect()
    }

    /// THE ROWS A RULE CAN EVER READ, by the constants in its premises: per relation, `None` where a reader may see any
    /// row (a premise with no constant, an aggregate, a tree, a lattice, what the host reads: `host`), else the
    /// patterns its rows must match, a row no pattern matches being one no rule can read nor any reader see through a
    /// rule. A pattern a rule's head is read by is carried down into its premises through the variables they share, so
    /// a view or an alias (`oxc_name(N, V) is attr(N, name, V)`) reads its relation by the readers' constants.
    pub fn read_patterns(&self, host: &[usize]) -> Vec<Option<Vec<Vec<Option<Val>>>>> {
        type Pats = Option<Vec<Vec<Option<Val>>>>;
        let mut out: Vec<Pats> = vec![Some(Vec::new()); self.rels.len()];
        let mut whole: Vec<usize> = host.to_vec();
        for (i, r) in self.rels.iter().enumerate() {
            if r.lat.is_some() || r.tree.is_some() || r.open || r.thr.is_some() || r.name.starts_with('$') || r.name.contains('$') || r.name.contains('@') {
                whole.push(i);
            }
        }
        whole.extend(self.aggs.iter().flat_map(|a| [a.of, a.into]));
        whole.extend(self.trees.iter().flat_map(|t| [t.rel, t.of]));
        whole.extend(self.thrs.iter().flat_map(|t| [t.of, t.cnt]));
        whole.extend(self.dom_reads.iter().flat_map(|&(a, b)| [a, b]));
        whole.extend(self.doms.keys().copied());
        // a conclusion no rule reads is read by the kernel or the host (a refusal, a shrug, what is unknown): whole
        let mut read = vec![false; self.rels.len()];
        for b in self.rules.iter().flat_map(|r| &r.body) {
            if let B::Pos(a) | B::Neg(a) = b {
                read[a.rel] = true;
            }
        }
        whole.extend(self.rules.iter().map(|r| r.head.rel).filter(|&h| !read[h]));
        for &r in &whole {
            out[r] = None;
        }
        // (past this many patterns a relation is read whole: a pattern is a cut, not a copy of the data)
        const MOST: usize = 64;
        let add = |out: &mut Vec<Pats>, rel: usize, pat: Vec<Option<Val>>| -> bool {
            match &mut out[rel] {
                None => false,
                Some(_) if pat.iter().all(|c| c.is_none()) => {
                    out[rel] = None;
                    true
                }
                Some(ps) if ps.contains(&pat) => false,
                Some(ps) if ps.len() >= MOST => {
                    out[rel] = None;
                    true
                }
                Some(ps) => {
                    ps.push(pat);
                    true
                }
            }
        };
        loop {
            let mut grew = false;
            for rule in &self.rules {
                // the bindings each way the head is read gives its variables: none where it is read whole
                let heads: Vec<Vec<(u16, Val)>> = match &out[rule.head.rel] {
                    None => vec![Vec::new()],
                    Some(ps) => ps
                        .iter()
                        .filter_map(|p| {
                            let mut bind = Vec::new();
                            for (t, c) in rule.head.args.iter().zip(p) {
                                match (t, c) {
                                    (T::Var(v), Some(c)) => bind.push((*v, *c)),
                                    (T::Const(k), Some(c)) if k != c => return None,
                                    _ => {}
                                }
                            }
                            Some(bind)
                        })
                        .collect(),
                };
                for bind in &heads {
                    for b in &rule.body {
                        if let B::Pos(a) | B::Neg(a) = b {
                            let pat: Vec<Option<Val>> = a.args.iter().map(|t| match t {
                                T::Const(c) => Some(*c),
                                T::Var(v) => bind.iter().find(|x| x.0 == *v).map(|x| x.1),
                                T::Func(..) => None,
                            }).collect();
                            grew |= add(&mut out, a.rel, pat);
                        }
                    }
                }
            }
            if !grew {
                return out;
            }
        }
    }

    /// The relations whose rows are not all of the world's, where facts of `cut` were left out by `pats`: those, and what
    /// a rule concludes from one of them, but for a relation read whole, whose rows are whole.
    pub fn cut_from(&mut self, mut cut: Vec<bool>, pats: &[Option<Vec<Vec<Option<Val>>>>]) {
        loop {
            let more: Vec<usize> = self.rules.iter().filter(|r| !cut[r.head.rel] && pats[r.head.rel].is_some() && r.body.iter().any(|b| matches!(b, B::Pos(a) | B::Neg(a) if cut[a.rel]))).map(|r| r.head.rel).collect();
            if more.is_empty() {
                break;
            }
            more.iter().for_each(|&h| cut[h] = true);
        }
        self.short = cut;
        self.read_by = pats.iter().map(|ps| ps.as_ref().map_or(0, |ps| {
            // (in any order: each pattern told apart, a constant from its absence)
            ps.iter().map(|p| crate::mesh::val::hash_row(7, &p.iter().flat_map(|c| [c.is_some() as u64, c.unwrap_or(0)]).collect::<Vec<_>>())).fold(1, u64::wrapping_add).max(1)
        })).collect();
    }

    /// `trees`: the closures walked instead of evaluated, each (closure, tree) by name; no rule concludes them.
    /// `reads_holes`: a rule the front end's cone left out reads `hole`, as the whole world's do.
    pub fn build(facts: &[(String, usize)], rules: &[RRule], trees: &[(String, String, String, String)], lattices: &[(String, usize, String)], doms: &[Dom], ask: &[String], reads_holes: bool, asked_cells: bool, says_asked: bool) -> Result<Program, String> {
        let mut p = Program { asked_cells, says_asked, ..Program::default() };
        for (name, ar) in facts {
            p.rel(name, *ar);
        }
        for (c, t, edge, step) in trees {
            let (rel, of) = (p.rel(c, 2), p.rel(t, 2));
            let arr = p.arr(of, vec![1]);
            p.rels[rel].tree = Some(p.trees.len());
            p.trees.push(TreeDef { rel, of, arr, ix: std::sync::OnceLock::new(), edge: edge.clone(), step: step.clone() });
        }
        let hole = rel_name("hole", "$kernel");
        // a fault is a hole whether or not a rule reads it
        p.rel(&hole, 2);
        p.reads_holes = reads_holes || rules.iter().any(|r| r.reads(&|n| n == hole));
        let mut refused = Vec::new();
        for r in rules {
            if let Err(e) = p.add_rule(r) {
                refused.push(e);
            }
        }
        if !refused.is_empty() {
            return Err(refused.join("\n"));
        }
        for r in rules.iter().filter(|r| r.body.iter().any(|b| matches!(b, RB::Agg(_)))) {
            let i = p.rel(&r.head.rel, r.head.args.len());
            p.agg_heads.insert(i);
        }
        // where holes are read, a conclusion an undecided premise withdraws is looked up whole: does it hold another way
        if p.reads_holes {
            for r in rules.iter().filter(|r| r.body.iter().any(|b| matches!(b, RB::Neg(_) | RB::Op(..)))) {
                let i = p.rel(&r.head.rel, r.head.args.len());
                if p.rels[i].lat.is_none() {
                    p.arr(i, (0..r.head.args.len()).collect());
                }
            }
        }
        for r in rules {
            if r.body.iter().any(|b| matches!(b, RB::Op(o, _, T::Const(c)) if o == "=" && *c == crate::mesh::eval::any())) {
                let i = p.rel(&r.head.rel, r.head.args.len());
                p.rels[i].open = true;
            }
        }
        // what reads an open answer may hold it open at a place too
        loop {
            let open = |n: &str, a: usize| p.rel_ix.get(&(n.to_string(), a)).is_some_and(|&x| p.rels[x].open);
            let grew: Vec<(String, usize)> = rules.iter().filter(|r| !open(&r.head.rel, r.head.args.len()) && r.body.iter().any(|b| matches!(b, RB::Pos(l) if open(&l.rel, l.args.len())))).map(|r| (r.head.rel.clone(), r.head.args.len())).collect();
            if grew.is_empty() {
                break;
            }
            for (n, a) in grew {
                let i = p.rel(&n, a);
                p.rels[i].open = true;
            }
        }
        // a subsumptive relation is a lattice whose cell is the front of its key: what no value given dominates
        let mut lattices = lattices.to_vec();
        for d in doms {
            let ar = d.lo.len();
            let l = p.rel(&d.rel, ar);
            if !p.doms.contains_key(&l) {
                lattices.push((d.rel.clone(), ar, format!("dom:{}", d.key)));
            }
            for b in &d.body {
                if let RB::Pos(a) | RB::Neg(a) = b {
                    let r = p.rel(&a.rel, a.args.len());
                    p.arr(r, Vec::new());
                    p.dom_reads.push((l, r));
                }
            }
            p.doms.entry(l).or_default().push(d.clone());
        }
        p.lattices(&lattices);
        if !ask.is_empty() {
            let of_kernel = asks_of_kernel(ask);
            let ask = p.named(ask);
            // a relation the engine writes itself, which no rule here speaks of, keeps every rule; a name the world
            // does not have keeps none, and is said at once
            if !ask.is_empty() || !of_kernel {
                // the whole program is layered first: a cycle outside the cone is refused as the current engine refuses it
                p.stratify_cut()?;
                p.cone(&ask);
            }
        }
        p.stratify_cut()?;
        // once to learn the keys every rule reads by, then again over the stores made for them
        for r in 0..p.rules.len() {
            p.plan_rule(r)?;
        }
        if let Some(h) = p.hole {
            // the holes by what they hole: a cell a member's fault named is not named again
            p.arr(h, vec![0]);
            // where a rule reads holes, whether what a rule left out holds another way is judged before it runs: a
            // conclusion nothing reads is looked up whole for it (elsewhere by its rows, once all are in)
            let reads = |b: &B| matches!(b, B::Pos(a) | B::Neg(a) if a.rel == h);
            if p.rules.iter().any(|r| r.body.iter().any(reads)) {
                let heads: Vec<usize> = p.rules.iter().map(|r| r.head.rel).filter(|&r| p.rels[r].lat.is_none() && p.rels[r].arity > 0 && p.rels[r].arrs.is_empty()).collect();
                for rel in heads {
                    p.arr(rel, (0..p.rels[rel].arity).collect());
                }
            }
        }
        let back = BACK.load(std::sync::atomic::Ordering::Relaxed);
        if back {
            p.backs()?;
        }
        p.make_stores();
        p.plans.clear();
        p.ways.clear();
        p.alike.clear();
        p.naive.iter_mut().for_each(Vec::clear);
        p.rels.iter_mut().for_each(|r| {
            r.deltas.clear();
            r.negs.clear();
        });
        for r in 0..p.rules.len() {
            p.plan_rule(r)?;
        }
        if back {
            p.back = p.backs()?;
        }
        if p.arrs.iter().any(|a| a.store == usize::MAX) {
            return Err("a rule read by a key the first planning did not".into());
        }
        p.members = vec![false; p.rels.len()];
        for a in p.aggs.iter().filter(|a| a.read != a.into) {
            p.members[a.of] = true;
            p.members[a.read] = true;
        }
        p.rec = vec![false; p.rels.len()];
        for r in &p.rules {
            if r.body.iter().any(|b| matches!(b, B::Pos(a) | B::Neg(a) if p.rels[a.rel].stratum == r.stratum) || matches!(b, B::Agg(ai, _) if p.rels[p.aggs[*ai].read].stratum == r.stratum)) {
                p.rec[r.head.rel] = true;
            }
        }
        for a in &mut p.arrs {
            a.open = p.rels[a.rel].open;
        }
        if HANDED_ON.load(std::sync::atomic::Ordering::Relaxed) {
            p.handed_on();
        }
        Ok(p)
    }

    /// The plans of a change go, and the stores no other plan reads get no rows. Every rule is planned for a change all
    /// the same: a store's first key says which worker holds what, here and in the run that takes the change.
    fn handed_on(&mut self) {
        self.aside = self.rels.iter().map(|r| [r.stores.clone(), r.deltas.clone(), r.negs.clone()]).collect();
        for r in &mut self.rels {
            r.negs.clear();
            r.deltas.retain(|&p| self.rules[self.plans[p].rule].stratum == r.stratum);
        }
        let read = self.last_reads();
        for r in &mut self.rels {
            let first = r.stores.first().copied();
            r.stores.retain(|&st| Some(st) == first || read[st].is_some());
        }
    }

    /// A world handed on takes its changes itself after all, from its first one: what `handed_on` took is put back, and
    /// what an evaluation walks and counts begins anew.
    pub fn taken_back(&mut self) {
        for (r, [stores, deltas, negs]) in self.rels.iter_mut().zip(std::mem::take(&mut self.aside)) {
            (r.stores, r.deltas, r.negs) = (stores, deltas, negs);
        }
        self.trees.iter_mut().for_each(|t| t.ix = Default::default());
        *self.said_anew.get_mut().unwrap() = 0;
        *self.hold.get_mut().unwrap() = Default::default();
    }

    /// The last layer whose plans read each store, None where none does; never where an aggregate folds it or a tree
    /// walks it.
    fn last_reads(&self) -> Vec<Option<u32>> {
        let mut last = vec![None; self.stores.len()];
        for &p in self.naive.iter().flatten().chain(self.rels.iter().flat_map(|r| r.deltas.iter().chain(&r.negs))) {
            let at = Some(self.rules[self.plans[p].rule].stratum);
            for step in &self.plans[p].steps {
                let (arr, or) = match step {
                    Step::Look { arr, or, .. } => (*arr, &or[..]),
                    Step::Agg { arr, .. } => (*arr, &[][..]),
                    _ => continue,
                };
                for a in std::iter::once(arr).chain(or.iter().map(|o| o.arr)) {
                    let l = &mut last[self.arrs[a].store];
                    *l = (*l).max(at);
                }
            }
        }
        for a in self.aggs.iter().map(|g| g.arr).chain(self.trees.iter().map(|t| t.arr)) {
            last[self.arrs[a].store] = Some(u32::MAX);
        }
        last
    }

    /// Each fact of a recursion says from now on which derivation it stands on.
    pub fn standing(&mut self, loosely: bool) {
        self.stands = self.rec.clone();
        self.loosed = vec![false; self.rels.len()];
        self.loose = self.rules.iter().map(|r| r.body.iter().map(|b| match b {
            // (a hole comes from any layer, also from one evaluated after the layer the holes are of)
            B::Pos(a) if loosely && self.hole != Some(a.rel) && self.rels[a.rel].stratum < r.stratum && !self.rels[a.rel].open && self.rels[a.rel].tree.is_none() => loose(r, a),
            _ => 0,
        }).collect()).collect();
        for (r, ls) in self.rules.iter().zip(&self.loose) {
            r.body.iter().zip(ls).for_each(|(b, &l)| if let (B::Pos(a), true) = (b, l != 0) { self.loosed[a.rel] = true });
        }
        self.said = self.rules.iter().zip(&self.loose).map(|(r, ls)| {
            let mut vs = Vec::new();
            r.head.args.iter().for_each(|t| t.vars(&mut vs));
            r.body.iter().zip(ls).for_each(|(b, l)| if let B::Pos(a) = b { a.args.iter().enumerate().filter(|(i, _)| l >> i.min(&63) & 1 == 0).for_each(|(_, t)| t.vars(&mut vs)) });
            vs.sort_unstable();
            vs.dedup();
            (r.text.bytes().fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)), vs)
        }).collect();
    }

    /// Whether stratum `s` is given cells a layer of the data at a time.
    pub fn ds_at(&self, s: u64) -> bool {
        self.ds_linear && self.ds.iter().any(|&(_, d)| self.rels[d].stratum as u64 == s)
    }

    /// The walk of tree `t`, built on first use from every shard's edges.
    pub fn tree(&self, t: usize, shards: &[&Vec<crate::mesh::store::Arrangement>]) -> &crate::mesh::tree::Tree {
        self.tree_at(t, shards, None).get()
    }

    /// The walk of tree `t`, built as before change `before` where it is not yet.
    pub fn tree_at(&self, t: usize, shards: &[&Vec<crate::mesh::store::Arrangement>], before: Option<u64>) -> &crate::mesh::tree::Shared {
        let d = &self.trees[t];
        let st = self.arrs[d.arr].store;
        d.ix.get_or_init(|| crate::mesh::tree::Shared::new(crate::mesh::tree::Tree::build(&self.rels[d.of].name, shards, st, &self.stores[st].perm, before)))
    }

    /// The walk of tree `t` in a world evaluated, made of the edges its sets hold where the run made none (a world
    /// kept, read in place).
    pub fn closure(&self, t: usize, sets: &[crate::mesh::store::Shard]) -> &crate::mesh::tree::Tree {
        let d = &self.trees[t];
        d.ix.get_or_init(|| crate::mesh::tree::Shared::new(crate::mesh::tree::Tree::of_edges(sets.iter().flat_map(|sh| sh[d.of].held())))).get()
    }

    /// What the rules of each relation read, an aggregate as the relation of its cells.
    fn rule_reads(&self) -> Vec<Vec<usize>> {
        let mut reads: Vec<Vec<usize>> = vec![Vec::new(); self.rels.len()];
        for r in &self.rules {
            for b in &r.body {
                match b {
                    B::Pos(a) | B::Neg(a) => reads[r.head.rel].push(a.rel),
                    B::Agg(i, _) => reads[r.head.rel].push(self.aggs[*i].into),
                    B::Op(..) => {}
                }
            }
        }
        reads
    }

    /// Each lattice's closed values, folded as an aggregate is; a rule outside its recursion reads those.
    fn lattices(&mut self, lattices: &[(String, usize, String)]) {
        let n = self.rels.len();
        let mut reads = self.rule_reads();
        for a in &self.aggs {
            reads[a.into].push(a.of);
        }
        for t in &self.trees {
            reads[t.rel].push(t.of);
        }
        for t in &self.thrs {
            reads[t.cnt].push(t.of);
        }
        for (name, ar, op) in lattices {
            let l = self.rel(name, *ar);
            let mut inside = vec![false; n];
            let mut todo = vec![l];
            while let Some(x) = todo.pop() {
                for &y in reads.get(x).into_iter().flatten() {
                    if !std::mem::replace(&mut inside[y], true) {
                        todo.push(y);
                    }
                }
            }
            let fin = self.rel(&format!("$lat|{}", name.replace(['[', ']'], ".")), *ar);
            let key = op.strip_prefix("dom:").and_then(|k| k.parse().ok()).unwrap_or(ar - 1);
            let op = if op.starts_with("dom:") { "dom".to_string() } else { op.clone() };
            self.rels[l].lat = Some(op.clone());
            self.rels[l].fin = Some(fin);
            self.rels[l].own = Some(key);
            let arr = self.arr(l, (0..key).collect());
            self.aggs.push(AggDef { op: op.clone(), of: l, into: fin, group: key, arr, empty: None, text: String::new(), cell: None, pct: None, reads: Vec::new(), skip: 0, params: 0, desc: Vec::new(), read: fin, exact: true, after: false, share: None, asks: Asked::Untold });
            for r in &mut self.rules {
                if r.head.rel == l || inside.get(r.head.rel).copied().unwrap_or(false) {
                    continue;
                }
                for b in &mut r.body {
                    if let B::Pos(a) | B::Neg(a) = b {
                        if a.rel == l {
                            a.rel = fin;
                        }
                    }
                }
            }
        }
    }

    /// Layered as the rules are, or, where only aggregates close a recursion, with those reads cut to cells given by
    /// rounds; a recursion still closed is refused in the first words.
    fn stratify_cut(&mut self) -> Result<(), String> {
        let e = match self.stratify() {
            Ok(()) => return Ok(()),
            Err(e) => e,
        };
        let n = self.rels.len();
        let mut reads = self.rule_reads();
        for a in &self.aggs {
            reads[a.into].push(a.of);
        }
        for t in &self.thrs {
            reads[t.cnt].push(t.of);
        }
        let reaches = |from: usize, to: usize| {
            let mut seen = vec![false; n];
            let mut todo = vec![from];
            while let Some(x) = todo.pop() {
                if x == to {
                    return true;
                }
                if !std::mem::replace(&mut seen[x], true) {
                    todo.extend(reads[x].iter().copied());
                }
            }
            false
        };
        let mut cut = Vec::new();
        for (ri, r) in self.rules.iter().enumerate() {
            for (bi, b) in r.body.iter().enumerate() {
                let B::Agg(i, args) = b else { continue };
                if self.aggs[*i].op == "dom" || !reaches(self.aggs[*i].of, r.head.rel) {
                    continue;
                }
                // a component with a lattice or a threshold in it is no sheet the data can order
                let comp: Vec<usize> = (0..n).filter(|&x| reaches(r.head.rel, x) && reaches(x, r.head.rel)).collect();
                if comp.iter().any(|&x| self.rels[x].lat.is_some() || self.rels[x].fin.is_some() || self.rels[x].thr.is_some() || self.doms.contains_key(&x)) && brk!("ds_barred_ignored" => false; true) {
                    return Err(e);
                }
                // one cell over every group reads what it concludes itself: a cycle in any data
                if args.len() - 1 <= self.aggs[*i].params {
                    return Err(e);
                }
                // a cell keyed by a value of the component cannot be named before the data is known
                let mut keyed = Vec::new();
                args[..args.len() - 1].iter().for_each(|t| t.vars(&mut keyed));
                if r.body[..bi].iter().any(|x| matches!(x, B::Pos(a) if comp.contains(&a.rel) && a.args.iter().any(|t| { let mut v = Vec::new(); t.vars(&mut v); v.iter().any(|v| keyed.contains(v)) }))) {
                    let closed = "an aggregate reads a closed relation";
                    return Err(match e.find(closed) {
                        Some(at) => format!(
                            "{}{closed}, and its correlation is bound by a relation of the component, so no cell of it can be named before the data is known (docs/aggregates.md, \"Data-level stratification, as built\")",
                            &e[..at]
                        ),
                        None => e,
                    });
                }
                cut.push((ri, bi, *i));
            }
        }
        if cut.is_empty() {
            return Err(e);
        }
        self.ds_refusal = format!("{e}; in the data a cell reads itself");
        for &(_, _, i) in &cut {
            let into = self.aggs[i].into;
            let dsv = self.rel(&format!("$dsv{i}"), self.rels[into].arity);
            if !self.ds.contains(&(into, dsv)) {
                self.ds.push((into, dsv));
            }
            self.aggs[i].read = dsv;
        }
        // the cells given in the recursion's own layer, a layer of the data at a time; where that layer cannot hold
        // them (a negation of the recursion in a cell's members), rounds of the whole world give them
        let plain = |a: &AggDef| matches!(a.op.as_str(), "count" | "sum" | "min" | "max" | "or" | "and") && a.desc.is_empty() && a.share.is_none() && a.pct.is_none();
        self.ds_linear = std::env::var("ROFL_NODE").is_err() && cut.iter().all(|&(_, _, i)| plain(&self.aggs[i]));
        if self.ds_linear && self.stratify().is_ok() {
            return Ok(());
        }
        self.ds_linear = false;
        self.stratify().map_err(|_| e)
    }

    fn stratify(&mut self) -> Result<(), String> {
        // (what derives a fact of the next tick is a row there)
        let ledger = self.rel_ix.contains_key(&(rel_name("derived_by", "$kernel"), 3)) && self.rels.iter().any(|r| r.name.contains("@next["));
        let next = ledger.then(|| self.rel(&rel_name("derived_by@next", "$kernel"), 3));
        let n = self.rels.len();
        let mut s = vec![0u32; n];
        let mut edges: Vec<(usize, usize, u32)> = Vec::new();
        for r in &self.rules {
            for b in &r.body {
                match b {
                    B::Pos(a) => edges.push((r.head.rel, a.rel, 0)),
                    B::Neg(a) => edges.push((r.head.rel, a.rel, 1)),
                    B::Agg(i, _) => edges.push((r.head.rel, self.aggs[*i].read, if self.ds_linear && self.aggs[*i].read != self.aggs[*i].into { 0 } else { brk!("no_agg_edge" => 0; 1) })),
                    B::Op(..) => {}
                }
            }
        }
        // a cell given a layer of the data at a time is in the layer of the recursion that reads it
        if self.ds_linear {
            for a in self.aggs.iter().filter(|a| a.read != a.into) {
                edges.push((a.read, a.of, 0));
            }
        }
        for a in &self.aggs {
            let (into, of) = brk!("agg_seals_early" => (a.of, a.into); (a.into, a.of));
            edges.push((into, of, brk!("no_agg_edge" => 0; 1)));
        }
        for t in &self.trees {
            edges.push((t.rel, t.of, 1));
        }
        for t in &self.thrs {
            edges.push((t.cnt, t.of, 0));
        }
        for &(l, b) in &self.dom_reads {
            edges.push((l, b, 1));
        }
        // what derives a fact is written as it is derived, and its readers read it as it grows: below it every rule
        // whose head they do not reach through a negation or a fold
        if let Some(&db) = self.rel_ix.get(&(rel_name("derived_by", "$kernel"), 3)) {
            if edges.iter().any(|e| e.1 == db) {
                let mut seen = vec![[false; 2]; n];
                let mut todo = vec![(db, 0usize)];
                while let Some((x, k)) = todo.pop() {
                    if std::mem::replace(&mut seen[x][k], true) {
                        continue;
                    }
                    for &(h, b, d) in &edges {
                        if b == x {
                            todo.push((h, k.max(d as usize)));
                        }
                    }
                }
                let heads: Vec<usize> = self.rules.iter().map(|r| r.head.rel).filter(|&h| !seen[h][1] && !self.rels[h].name.starts_with('$') && !self.rels[h].name.contains("[$") && !self.rels[h].name.contains('@')).collect();
                edges.extend(heads.into_iter().map(|h| (db, h, 0)));
                self.derived_by = Some(db);
                if let Some(dn) = next {
                    edges.extend(self.rules.iter().map(|r| r.head.rel).filter(|&h| self.rels[h].name.contains("@next[")).map(|h| (dn, h, 0)));
                    self.derived_next = Some(dn);
                }
            }
        }
        // a hole is read once every rule that may write it is done, unless it reads holes itself: any rule may, for one
        // that reads what another left unknown leaves out what it would conclude
        self.hole = self.rel_ix.get(&(rel_name("hole", "$kernel"), 2)).copied();
        // (where no rule reads `unknown` what a hole left out is a shrug's to say)
        let unknown_read = edges.iter().any(|e| self.rels[e.1].name.starts_with("unknown["));
        self.meta_unk = self.rels.iter().map(|r| {
            let book = r.name.split_once('[').map(|x| x.1.trim_end_matches(']'))?;
            // (what a rule left unknown of the next tick is noted there)
            if !unknown_read || r.name.starts_with("unknown[") || r.name.starts_with('$') || book.starts_with('$') || r.name.contains("@next[") {
                return None;
            }
            self.rel_ix.get(&(format!("unknown[{book}]"), 1)).copied()
        }).collect();
        // what a hole left out is noted in `unknown` once it is known: `unknown` sits above every relation that does
        // not read it
        if self.meta_unk.iter().any(|u| u.is_some()) {
            let mut above = vec![false; n];
            for (i, r) in self.rels.iter().enumerate() {
                above[i] = r.name.starts_with("unknown[");
            }
            loop {
                let mut grew = false;
                for &(h, b, _) in &edges {
                    if above[b] && !above[h] {
                        above[h] = true;
                        grew = true;
                    }
                }
                if !grew {
                    break;
                }
            }
            for (r, u) in self.meta_unk.clone().into_iter().enumerate() {
                if let Some(u) = u {
                    if !above[r] {
                        edges.push((u, r, 0));
                    }
                }
            }
        }
        // the hole sits above every layer that may say one, reading none of its rows
        let hole_from = edges.len();
        let mut hole_to = None;
        if let Some(hr) = self.hole {
            let mut reads = vec![false; n];
            reads[hr] = true;
            loop {
                let mut grew = false;
                for &(h, b, _) in &edges {
                    if reads[b] && !reads[h] {
                        reads[h] = true;
                        grew = true;
                    }
                }
                if !grew {
                    break;
                }
            }
            let read = edges.iter().any(|e| e.1 == hr) && brk!("passed_on_unasked" => false; true);
            for r in &self.rules {
                if !reads[r.head.rel] && (read || r.body.iter().any(|b| !matches!(b, B::Pos(_)))) {
                    edges.push((hr, r.head.rel, 1));
                }
            }
            for a in &self.aggs {
                if !reads[a.into] {
                    edges.push((hr, a.into, 1));
                }
            }
            if read && brk!("hole_of_reader_unlayered" => false; true) {
                self.holes_of_readers(hr, &reads, &mut edges);
            }
            hole_to = Some(edges.len());
        }
        // each component of the reading graph a layer of its own, after every one it reads: a rule whose premises
        // are all done runs once, over everything, instead of again at each round of theirs; a reader of an open answer writes the instances it takes into it, so it stays in its layer
        let comp = components(n, &edges);
        for e in edges.iter_mut() {
            if e.2 == 0 && comp[e.0] != comp[e.1] && !self.rels[e.1].open {
                e.2 = 1;
            }
        }
        for round in 0..=n {
            let mut moved = false;
            for &(h, b, d) in &edges {
                if s[h] < s[b] + d {
                    s[h] = s[b] + d;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
            if round == n {
                self.blame(&edges);
                return Err(self.stall());
            }
        }
        for (i, r) in self.rels.iter_mut().enumerate() {
            r.stratum = s[i];
            r.last_read = s[i];
        }
        let hole_to = hole_to.unwrap_or(hole_from);
        for (i, &(h, b, _)) in edges.iter().enumerate() {
            if !(hole_from..hole_to).contains(&i) {
                self.rels[b].last_read = self.rels[b].last_read.max(s[h]);
            }
        }
        for t in &self.trees {
            self.rels[t.of].last_read = self.rels[t.of].last_read.max(self.rels[t.rel].last_read);
        }
        for r in &mut self.rules {
            r.stratum = s[r.head.rel];
        }
        // (a hole the last layer leaves is known gone past the one that says it)
        self.strata = s.iter().copied().max().unwrap_or(0) + 1 + self.holes_late.values().copied().max().unwrap_or(0);
        for r in &self.rules {
            if let Some(l) = self.holes_late.get_mut(&r.rid) {
                *l += r.stratum;
            }
        }
        self.naive = vec![Vec::new(); self.strata as usize];
        (self.reads, self.unread) = (edges, hole_from..hole_to);
        Ok(())
    }

    /// A rule that reads holes (`reads`) may leave one: a rule that asks for such a hole is layered above it, and where each
    /// waits for the other the pair is kept (`hole_ring`), for the hole to be refused if it is said.
    fn holes_of_readers(&mut self, hr: usize, reads: &[bool], edges: &mut Vec<(usize, usize, u32)>) {
        let n = self.rels.len();
        let faults = |r: &Rule| self.rels[r.head.rel].lat.is_some() || r.body.iter().any(|b| matches!(b, B::Agg(..)) || matches!(b, B::Op(op, ..) if op != "=" && op != "!="));
        // the relations a row of which may be left unknown
        let mut unk: Vec<bool> = self.rels.iter().map(|r| r.open).collect();
        self.rules.iter().filter(|r| faults(r)).for_each(|r| unk[r.head.rel] = true);
        loop {
            let more: Vec<usize> = edges.iter().filter(|e| unk[e.1] && !unk[e.0] && e.0 != hr).map(|e| e.0).collect();
            if more.is_empty() {
                break;
            }
            more.into_iter().for_each(|h| unk[h] = true);
        }
        let withdrawn = crate::mesh::val::dict().atom("support_withdrawn");
        let mut late = Vec::new();
        for r in self.rules.iter().filter(|r| reads[r.head.rel]) {
            let left = r.body.iter().any(|b| match b {
                B::Pos(a) | B::Neg(a) => unk[a.rel],
                B::Agg(..) => true,
                B::Op(..) => false,
            });
            if left || faults(r) {
                late.push((r.rid, r.head.rel, left, faults(r)));
            }
        }
        let mut asks = Vec::new();
        for r in &self.rules {
            for b in &r.body {
                let (B::Pos(a) | B::Neg(a)) = b else { continue };
                if a.rel != hr {
                    continue;
                }
                for &(rid, head, left, fault) in &late {
                    if match &a.args[1] { T::Const(w) => if *w == withdrawn { left } else { fault }, _ => true } {
                        asks.push((r.head.rel, head, r.rid, rid, a.args.clone(), 1 + left as u32));
                    }
                }
            }
        }
        let comp = components(n, &edges.iter().copied().chain(asks.iter().map(|a| (a.0, a.1, 1))).collect::<Vec<_>>());
        self.holes_late = late.iter().map(|l| (l.0, 1 + l.2 as u32)).collect();
        self.hole_ring.clear();
        // (a rule's copies, `r…_v5`, are the rule)
        let id = |r: Val| crate::mesh::val::dict().text(r).map(|t| t.split("_v").next().unwrap_or_default().to_string()).unwrap_or_default();
        let named = |ids: std::collections::BTreeSet<String>| format!("rule{} {}", if ids.len() > 1 { "s" } else { "" }, ids.into_iter().collect::<Vec<_>>().join(", "));
        for (reader, head, _, rid, args, after) in &asks {
            if comp[*reader] != comp[*head] {
                edges.push((*reader, *head, *after));
                continue;
            }
            let ring = || asks.iter().filter(|a| comp[a.0] == comp[*head] && comp[a.1] == comp[*head]);
            let says = format!(
                "program rejected: hole is asked for by {} and left by {}, and each waits for the other: neither can be settled first",
                named(ring().map(|a| id(a.2)).collect()),
                named(ring().map(|a| id(a.3)).collect()),
            );
            self.hole_ring.entry(*rid).or_default().push((args.clone(), says));
        }
    }

    /// The last layer that reads each store, where that is a rule's looks alone and before its relation's: the store may
    /// go then. A relation's first store, one an aggregate folds and one a tree walks are read by more than rules.
    pub fn store_read(&self) -> Vec<Option<u32>> {
        // (a relation's first store is read whole by what these are of)
        let whole = |rel: usize| !self.ds.is_empty() || !self.doms.is_empty() || self.hole == Some(rel);
        self.stores.iter().enumerate().zip(self.last_reads()).map(|((st, s), last)| {
            let r = &self.rels[s.rel];
            let first = r.stores.first() == Some(&st);
            // (and a conclusion withdrawn is looked for in it as the layer after its own starts)
            let last = last.unwrap_or(0).max(r.stratum + first as u32);
            (last < r.last_read && !r.open && !(first && whole(s.rel))).then_some(last)
        }).collect()
    }

    /// The last layer of a change that reads each store: any plan of it, a rule read backwards among them, reads in the
    /// layer of its rule, and an aggregate in that of its cells.
    pub fn change_reads(&self) -> Vec<u32> {
        let mut last = vec![0; self.stores.len()];
        let mut read = |arr: usize, s: u32| {
            let l = &mut last[self.arrs[arr].store];
            *l = (*l).max(s);
        };
        for p in &self.plans {
            let s = self.rules[p.rule].stratum;
            for step in &p.steps {
                match step {
                    Step::Look { arr, or, .. } => std::iter::once(*arr).chain(or.iter().map(|o| o.arr)).for_each(|a| read(a, s)),
                    Step::Agg { arr, .. } => read(*arr, s),
                    _ => {}
                }
            }
        }
        self.aggs.iter().for_each(|a| read(a.arr, self.rels[a.into].stratum));
        last
    }

    /// The relations `kept` layered below every other, each in the order it was; the layer between, which no
    /// relation is in: the facts of the others are given there, and the evaluation goes on from it.
    pub fn below(&mut self, kept: &[bool]) -> u64 {
        let place = |k: bool| -> Vec<u32> {
            let mut v: Vec<u32> = self.rels.iter().zip(kept).filter(|x| *x.1 == k).map(|x| x.0.stratum).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let (low, mut high) = (place(true), place(false));
        // (a hole a rule of these leaves is said by a layer after its own, one that may be of no relation)
        if !self.holes_late.is_empty() && brk!("hole_layer_folded" => false; true) {
            high = (high.first().copied().unwrap_or(self.strata)..self.strata).collect();
        }
        let at = low.len() as u32;
        self.holes_late.values_mut().for_each(|l| *l = at + 1 + high.partition_point(|x| x < l) as u32);
        let now: Vec<u32> = self.rels.iter().zip(kept).map(|(r, &k)| if k { low.partition_point(|&x| x < r.stratum) as u32 } else { at + 1 + high.partition_point(|&x| x < r.stratum) as u32 }).collect();
        for (r, &s) in self.rels.iter_mut().zip(&now) {
            (r.stratum, r.last_read) = (s, s);
        }
        for (_, &(h, b, _)) in self.reads.iter().enumerate().filter(|(i, _)| !self.unread.contains(i)) {
            self.rels[b].last_read = self.rels[b].last_read.max(now[h]);
        }
        for t in &self.trees {
            self.rels[t.of].last_read = self.rels[t.of].last_read.max(self.rels[t.rel].last_read);
        }
        for r in &mut self.rules {
            r.stratum = now[r.head.rel];
        }
        self.strata = at + 1 + high.len() as u32;
        let plans = std::mem::replace(&mut self.naive, vec![Vec::new(); self.strata as usize]);
        for p in plans.into_iter().flatten() {
            self.naive[self.rules[self.plans[p].rule].stratum as usize].push(p);
        }
        at as u64
    }

    /// The rules of one cycle that leaves the program no layers, by their ids, each with whether every such cycle goes
    /// through it: before the last rule written there was no such cycle, so that rule is one of those marked. Kept in
    /// `BLAMED` for the refusal to say where they are written.
    fn blame(&self, edges: &[(usize, usize, u32)]) {
        let n = self.rels.len();
        // (a rule's copies, `r…_v5`, are the rule)
        let id = |r: &Rule| crate::mesh::val::dict().text(r.rid).map(|t| t.split_once("_v").map_or(t.clone(), |(b, _)| b.to_string())).unwrap_or_default();
        // which rule draws which edge; the layers' own edges, of no rule, stay
        let mut by: HashMap<(usize, usize), Vec<String>> = HashMap::default();
        for r in &self.rules {
            for b in &r.body {
                let to = match b {
                    B::Pos(a) | B::Neg(a) => a.rel,
                    B::Agg(i, _) => self.aggs[*i].read,
                    B::Op(..) => continue,
                };
                let v = by.entry((r.head.rel, to)).or_default();
                let i = id(r);
                if !v.contains(&i) {
                    v.push(i);
                }
            }
        }
        // the shortest way round through an edge that must climb (one drawn as climbing between two components is not
        // on a cycle)
        let round = |without: Option<&str>| -> Option<Vec<(usize, usize)>> {
            let left: Vec<(usize, usize, u32)> = edges.iter().filter(|e| without.is_none_or(|w| by.get(&(e.0, e.1)).is_none_or(|v| v.iter().any(|x| x != w)))).copied().collect();
            let comp = components(n, &left);
            let mut adj = vec![Vec::new(); n];
            for &(h, b, _) in left.iter().filter(|e| comp[e.0] == comp[e.1]) {
                adj[h].push(b);
            }
            let mut best: Option<Vec<(usize, usize)>> = None;
            for &(h, b, _) in left.iter().filter(|e| e.2 > 0 && comp[e.0] == comp[e.1]) {
                let mut prev = vec![usize::MAX; n];
                let mut queue = std::collections::VecDeque::from([b]);
                prev[b] = b;
                while let Some(x) = queue.pop_front().filter(|_| prev[h] == usize::MAX) {
                    for &y in &adj[x] {
                        if prev[y] == usize::MAX {
                            prev[y] = x;
                            queue.push_back(y);
                        }
                    }
                }
                let mut way = vec![(h, b)];
                let mut x = h;
                while x != b {
                    way.push((prev[x], x));
                    x = prev[x];
                }
                way[1..].reverse();
                if best.as_ref().is_none_or(|w| way.len() < w.len()) {
                    best = Some(way);
                }
                if without.is_some() {
                    break;
                }
            }
            best
        };
        let mut on: Vec<String> = Vec::new();
        for e in round(None).unwrap_or_default() {
            for r in by.get(&e).into_iter().flatten() {
                if !r.is_empty() && !on.contains(r) {
                    on.push(r.clone());
                }
            }
        }
        *BLAMED.lock().unwrap() = on.into_iter().map(|r| (round(Some(&r)).is_none(), r)).map(|(all, r)| (r, all)).collect();
    }

    /// Why the rules have no layers, as the current engine says it: an aggregate through its own conclusion, else the
    /// shortest cycle through a negation from the least relation on one. The engine's own relations are
    /// seen through.
    fn stall(&self) -> String {
        let bare = |n: &str| n.split('[').next().unwrap_or("").to_string();
        // (with its book and its arity where the name has several of them: they are several relations)
        let mut named: BTreeMap<String, std::collections::BTreeSet<(&str, usize)>> = BTreeMap::new();
        for r in &self.rels {
            named.entry(bare(&r.name)).or_default().insert((&r.name, r.arity));
        }
        let base = |r: usize| {
            let (x, n) = (&self.rels[r], bare(&self.rels[r].name));
            match &named[&n] {
                s if s.len() == 1 => n,
                s if s.iter().all(|(_, a)| *a == x.arity) => x.name.clone(),
                _ => format!("{}/{}", x.name, x.arity),
            }
        };
        let own = |r: usize| self.rels[r].name.starts_with('$');
        // the edges by rule: a reader, what it reads and how (0 plain, 1 under a negation, 2 under an aggregate)
        let mut edges: Vec<(usize, usize, u8)> = Vec::new();
        for r in &self.rules {
            for b in &r.body {
                match b {
                    B::Pos(a) => edges.push((r.head.rel, a.rel, 0)),
                    B::Neg(a) => edges.push((r.head.rel, a.rel, 1)),
                    B::Agg(i, _) => edges.push((r.head.rel, self.aggs[*i].into, 2)),
                    B::Op(..) => {}
                }
            }
        }
        for a in &self.aggs {
            edges.push((a.into, a.of, 2));
        }
        for t in &self.thrs {
            edges.push((t.cnt, t.of, 0));
        }
        // what a relation reads, the engine's own relations passed through: the strongest way it reads each
        let reads_of = |x: usize| -> BTreeMap<usize, u8> {
            let mut out: BTreeMap<usize, u8> = BTreeMap::new();
            let mut stack = vec![(x, 0u8)];
            let mut seen = crate::mesh::HashSet::default();
            while let Some((y, k)) = stack.pop() {
                for &(h, b, d) in edges.iter().filter(|e| e.0 == y) {
                    let k2 = k.max(d);
                    let _ = h;
                    if own(b) {
                        if seen.insert((b, k2)) {
                            stack.push((b, k2));
                        }
                    } else {
                        let e = out.entry(b).or_insert(k2);
                        *e = (*e).max(k2);
                    }
                }
            }
            out
        };
        let mut g: BTreeMap<String, BTreeMap<String, u8>> = BTreeMap::new();
        for x in (0..self.rels.len()).filter(|x| !own(*x)) {
            for (y, k) in reads_of(x) {
                let e = g.entry(base(x)).or_default().entry(base(y)).or_insert(k);
                *e = (*e).max(k);
            }
        }
        let reach = |from: &str| -> std::collections::BTreeSet<String> {
            let mut seen = std::collections::BTreeSet::new();
            let mut stack = vec![from.to_string()];
            while let Some(x) = stack.pop() {
                for y in g.get(&x).into_iter().flat_map(|m| m.keys()) {
                    if seen.insert(y.clone()) {
                        stack.push(y.clone());
                    }
                }
            }
            seen
        };
        let reached: BTreeMap<String, std::collections::BTreeSet<String>> = g.keys().map(|x| (x.clone(), reach(x))).collect();
        let cyc = |a: &str, b: &str| reached.get(a).is_some_and(|s| s.contains(b)) && reached.get(b).is_some_and(|s| s.contains(a));
        // an aggregate through its own conclusion
        for r in &self.rules {
            for b in &r.body {
                let B::Agg(i, _) = b else { continue };
                let a = &self.aggs[*i];
                let head = base(r.head.rel);
                for inner in reads_of(a.into).keys().map(|y| base(*y)) {
                    if cyc(&head, &inner) && brk!("agg_recursion_admitted" => false; true) {
                        let rid = crate::mesh::val::dict().text(r.rid).unwrap_or_default();
                        return format!(
                            "program rejected: {} in rule {rid} reads {inner}, which depends on the rule's own conclusion {head}: an aggregate reads a closed relation; a recursive min/max is a lattice declaration (docs/aggregates.md)",
                            a.op
                        );
                    }
                }
            }
        }
        // a dominance through its own relation
        let mut subs: Vec<(String, String)> = self.dom_reads.iter().map(|(p, b)| (base(*p), base(*b))).collect();
        subs.sort();
        subs.dedup();
        if let Some((p, b)) = subs.iter().find(|(p, b)| p == b || reached.get(b).is_some_and(|s| s.contains(p))) {
            return format!("the dominance of {p} reads {b}, which depends on {p} itself: which of two values dominates is decided from relations closed below it (docs/aggregates.md, \"Subsumption, as built\")");
        }
        // a lattice negated inside its own recursion
        for r in &self.rules {
            for b in &r.body {
                let B::Neg(a) = b else { continue };
                let lat = if self.rels[a.rel].lat.is_some() { Some(a.rel) } else { self.rels.iter().position(|x| x.fin == Some(a.rel)) };
                if lat.is_some_and(|l| cyc(&base(r.head.rel), &base(l))) {
                    let rid = crate::mesh::val::dict().text(r.rid).unwrap_or_default();
                    return format!("program rejected: rule {rid}: it negates a lattice relation inside that relation's recursion: a non-monotone read comes only from a higher stratum");
                }
            }
        }
        // the shortest cycle back to a relation through what it negates
        let mut best: Option<Vec<String>> = None;
        for (hd, m) in &g {
            for (b, _) in m.iter().filter(|(b, k)| **k > 0 && cyc(hd, b)) {
                let (mut prev, mut seen, mut queue) = (BTreeMap::new(), std::collections::BTreeSet::from([b.clone()]), std::collections::VecDeque::from([b.clone()]));
                while let Some(x) = queue.pop_front() {
                    if &x == hd {
                        break;
                    }
                    // what x reads
                    for y in g.get(&x).into_iter().flat_map(|m| m.keys()) {
                        if cyc(hd, y) && seen.insert(y.clone()) {
                            prev.insert(y.clone(), x.clone());
                            queue.push_back(y.clone());
                        }
                    }
                }
                if !seen.contains(hd) {
                    continue;
                }
                let mut path = vec![hd.clone()];
                while path.last() != Some(b) {
                    let p = prev[path.last().unwrap()].clone();
                    path.push(p);
                }
                if best.as_ref().is_none_or(|p| path.len() < p.len()) {
                    best = Some(path);
                }
            }
        }
        let Some(path) = best else { return "program rejected: a relation depends on its own negation or aggregate: the rules have no layers".into() };
        let mut out = String::new();
        for (i, x) in path.iter().enumerate() {
            let reader = &path[(i + 1) % path.len()];
            out += x;
            out += match g.get(reader).and_then(|m| m.get(x)) {
                Some(2) => " -agg-> ",
                Some(1) => " -/-> ",
                _ => " -> ",
            };
        }
        out += &path[0];
        format!("program rejected: nothing on the cycle {out} can be settled first: it reads its own conclusion under a negation (-/->) or an aggregate (-agg->)")
    }

    fn plan_rule(&mut self, r: usize) -> Result<(), String> {
        let stratum = self.rules[r].stratum;
        let body = self.rules[r].body.clone();
        let pos: Vec<usize> = (0..body.len()).filter(|&i| matches!(body[i], B::Pos(_))).collect();
        // a layer's first pass starts at the premise that is likely the smallest: one the layer itself concludes, of which
        // there is next to nothing yet, or the one with the most constants
        let first = pos.iter().copied().filter(|&i| matches!(&body[i], B::Pos(a) if self.rels[a.rel].tree.is_none())).max_by_key(|&i| {
            let B::Pos(a) = &body[i] else { unreachable!() };
            let own = self.rels[a.rel].stratum == stratum && self.rels[a.rel].lat.is_none();
            (own, a.args.iter().filter(|t| matches!(t, T::Const(_))).count(), std::cmp::Reverse(i))
        });
        let plan = self.plan(r, first, None)?;
        self.plans.push(plan);
        self.naive[stratum as usize].push(self.plans.len() - 1);
        for &i in &pos {
            let B::Pos(a) = &body[i] else { unreachable!() };
            // a world kept live fires a change's rows of the layers below too
            if self.rels[a.rel].stratum == stratum || LIVE.load(std::sync::atomic::Ordering::Relaxed) {
                let plan = self.plan(r, Some(i), Some(i))?;
                self.plans.push(plan);
                let k = self.plans.len() - 1;
                self.rels[a.rel].deltas.push(k);
                self.ways_of(k, r, i, Some(i))?;
            }
        }
        let live = LIVE.load(std::sync::atomic::Ordering::Relaxed);
        {
            // a change of an aggregate's value fires the rule that reads it (a world's first evaluation reads it in place),
            // and so does a cell given in the rule's own layer
            let at: Vec<usize> = (0..body.len()).filter(|&i| matches!(&body[i], B::Agg(ai, _) if live || self.rels[self.aggs[*ai].read].stratum == stratum)).collect();
            for i in at {
                let B::Agg(ai, _) = &body[i] else { unreachable!() };
                let read = self.aggs[*ai].read;
                let plan = self.plan(r, Some(i), Some(i))?;
                self.plans.push(plan);
                let k = self.plans.len() - 1;
                self.rels[read].deltas.push(k);
                self.ways_of(k, r, i, Some(i))?;
            }
        }
        if live {
            for i in (0..body.len()).filter(|&i| matches!(body[i], B::Neg(_))) {
                let B::Neg(a) = &body[i] else { unreachable!() };
                // every other premise read as it stood before the change
                let plan = self.plan(r, Some(i), Some(0))?;
                self.plans.push(plan);
                let k = self.plans.len() - 1;
                self.rels[a.rel].negs.push(k);
                self.ways_of(k, r, i, Some(0))?;
            }
        }
        Ok(())
    }

    /// `alike` of plan `p`, read backwards with `known` of the head.
    fn alike_of(&mut self, p: usize, known: &[bool]) -> Result<(), String> {
        let plan = &self.plans[p];
        let (rule, first, ats): (usize, Option<usize>, Vec<usize>) = (plan.rule, plan.first().map(Step::at), plan.steps.iter().map(Step::at).collect());
        let Some(last) = plan.steps.iter().rposition(|s| matches!(s, Step::Look { neg: false, .. } | Step::Tree { neg: false, .. })) else { return Ok(()) };
        let Step::Look { key, .. } = &plan.steps[last] else { return Ok(()) };
        let mut read = Vec::new();
        key.iter().for_each(|t| t.vars(&mut read));
        plan.steps[..last].iter().for_each(|s| s.reads(&mut read));
        let unsaid: Vec<u16> = (0..known.len() as u16).filter(|v| known[*v as usize] && !read.contains(v)).collect();
        if unsaid.is_empty() {
            return Ok(());
        }
        let once = self.plan_from(rule, None, None, true, first.as_slice(), &unsaid)?;
        if once.steps.iter().map(Step::at).ne(ats) {
            return Ok(());
        }
        self.plans.push(once);
        self.alike.insert(p, (self.plans.len() - 1, (0..known.len() as u16).filter(|v| known[*v as usize] && !unsaid.contains(v)).collect()));
        Ok(())
    }

    /// At each step of plan `p` past the first, read from a fact, that looks up a premise, the plans that look up another there, `known`
    /// what is bound before: which finds the fewest rows is known only as it is read.
    fn turns_of(&mut self, p: usize, known: &[bool]) -> Result<(), String> {
        let (rule, n) = (self.plans[p].rule, self.plans[p].steps.len());
        let (mut known, mut order, mut turns) = (known.to_vec(), Vec::new(), vec![Vec::new(); n]);
        for (k, turn) in turns.iter_mut().enumerate() {
            let step = &self.plans[p].steps[k];
            let at = step.at();
            if matches!(step, Step::Look { neg: false, acts, .. } if !acts.is_empty()) || matches!(step, Step::Tree { neg: false, .. }) {
                let ats: Vec<usize> = self.plans[p].steps[..=k].iter().map(Step::at).collect();
                if k > 0 && !order.is_empty() && matches!(step, Step::Look { .. }) {
                    for j in self.to_look_up(rule, &known).filter(|j| !ats.contains(j)).collect::<Vec<_>>() {
                        let other = self.plan_from(rule, None, None, true, &[&order[..], &[j]].concat(), &[])?;
                        if other.steps[..k].iter().map(Step::at).eq(ats[..k].iter().copied()) && other.steps[k].at() == j {
                            self.plans.push(other);
                            turn.push(self.plans.len() - 1);
                        }
                    }
                }
                order.push(at);
            }
            match &self.rules[rule].body[at] {
                B::Pos(a) => a.args.iter().for_each(|t| t.bind(&mut known)),
                B::Neg(_) => {}
                B::Op(_, l, r) => [l, r].into_iter().for_each(|t| t.bind(&mut known)),
                B::Agg(_, args) => args.iter().for_each(|t| t.bind(&mut known)),
            }
        }
        self.plans[p].turns = turns;
        Ok(())
    }

    /// The premises of rule `r` that `known` finds some rows of, neither all nor one.
    fn to_look_up<'b>(&'b self, r: usize, known: &'b [bool]) -> impl Iterator<Item = usize> + 'b {
        let body = &self.rules[r].body;
        (0..body.len()).filter(move |&j| matches!(&body[j], B::Pos(a) if self.rels[a.rel].tree.is_none() && a.args.iter().any(|t| !matches!(t, T::Const(_)) && t.bound(known)) && !a.args.iter().all(|t| t.bound(known))))
    }

    /// The premises plan `p` could look up first instead of the one it does, `known` what is bound before.
    fn other_firsts(&self, p: usize, known: &[bool]) -> Vec<usize> {
        let plan = &self.plans[p];
        let Some(first) = plan.first().map(Step::at) else { return Vec::new() };
        self.to_look_up(plan.rule, known).filter(|&j| j != first && !(plan.src.is_some() && j == plan.src_at)).collect()
    }

    /// The other ways of plan `p`, of rule `r` from premise `src`, in a world that takes its changes by them.
    fn ways_of(&mut self, p: usize, r: usize, src: usize, delta: Option<usize>) -> Result<(), String> {
        if !BACK.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(());
        }
        let mut known = vec![false; self.rules[r].nvars];
        match &self.rules[r].body[src] {
            B::Pos(a) | B::Neg(a) => a.args.iter().for_each(|t| t.bind(&mut known)),
            B::Agg(_, args) => args.iter().for_each(|t| t.bind(&mut known)),
            B::Op(..) => {}
        }
        for j in self.other_firsts(p, &known) {
            let plan = self.plan_from(r, Some(src), delta, false, &[j], &[])?;
            self.plans.push(plan);
            let k = self.plans.len() - 1;
            self.ways.entry(p).or_default().push(k);
        }
        Ok(())
    }

    /// Every rule read backwards, by the relation it concludes.
    fn backs(&mut self) -> Result<Vec<Vec<Back>>, String> {
        let mut out: Vec<Vec<Back>> = self.rels.iter().map(|_| Vec::new()).collect();
        for r in 0..self.rules.len() {
            let whole = self.plan_from(r, None, None, true, &[], &[])?;
            self.plans.push(whole);
            let mut plans = vec![self.plans.len() - 1];
            let mut known = vec![false; self.rules[r].nvars];
            self.rules[r].head.args.iter().for_each(|t| t.bind(&mut known));
            for j in self.other_firsts(plans[0], &known) {
                let plan = self.plan_from(r, None, None, true, &[j], &[])?;
                self.plans.push(plan);
                plans.push(self.plans.len() - 1);
            }
            for &p in &plans {
                self.alike_of(p, &known)?;
                self.turns_of(p, &known)?;
            }
            let head = &self.rules[r].head;
            let cols: Vec<usize> = (0..head.args.len()).collect();
            let m = Self::matches(&head.args, &cols, &mut vec![false; self.rules[r].nvars]);
            out[head.rel].push(Back { head: m, plans });
        }
        Ok(out)
    }

    /// How each column of a row read matches, given what is bound; binds what it matches.
    fn matches(args: &[T], cols: &[usize], bound: &mut [bool]) -> Vec<M> {
        cols.iter()
            .map(|&c| match &args[c] {
                T::Const(v) => M::Is(*v),
                T::Var(v) if bound[*v as usize] => M::Eq(*v),
                T::Var(v) => {
                    bound[*v as usize] = true;
                    M::Bind(*v)
                }
                t @ T::Func(..) => {
                    let mut vs = Vec::new();
                    t.vars(&mut vs);
                    let mut fresh: Vec<u16> = vs.into_iter().filter(|v| !bound[*v as usize]).collect();
                    fresh.dedup();
                    t.bind(bound);
                    M::Pat(t.clone(), fresh)
                }
            })
            .collect()
    }

    /// Two free columns V and U of a premise whose interval the body's tests hold to contain a bound T.
    fn seek(args: &[T], body: &[B], bound: &[bool], count: &[usize]) -> Option<(usize, usize, T)> {
        let free = |t: &T| match t {
            T::Var(v) if !bound[*v as usize] && args.iter().filter(|a| matches!(a, T::Var(x) if x == v)).count() == 1 => args.iter().position(|a| a == t),
            _ => None,
        };
        let known = |t: &T| match t {
            T::Var(v) => bound[*v as usize] && count[*v as usize] > 0,
            T::Const(c) => crate::mesh::val::as_int(*c).is_some(),
            T::Func(..) => false,
        };
        // each test as (low, high, strict): low < high or low <= high
        let tests: Vec<(&T, &T, bool)> = body
            .iter()
            .filter_map(|b| match b {
                B::Op(op, l, r) => match op.as_str() {
                    "<=" | "=<" => Some((l, r, false)),
                    "<" => Some((l, r, true)),
                    ">=" => Some((r, l, false)),
                    ">" => Some((r, l, true)),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for &(v, t, s) in &tests {
            let (Some(cv), false, true) = (free(v), s, known(t)) else { continue };
            for &(t2, u, s2) in &tests {
                if s2 && t2 == t {
                    if let Some(cu) = free(u).filter(|&cu| cu != cv) {
                        return Some((cv, cu, t.clone()));
                    }
                }
            }
        }
        None
    }

    /// The plan starting at premise `src`; `delta` is the premise whose new facts it starts from, None for all.
    fn plan(&mut self, r: usize, src: Option<usize>, delta: Option<usize>) -> Result<Plan, String> {
        self.plan_from(r, src, delta, false, &[], &[])
    }

    /// The same; `back`: started at a fact of the head, whose variables are known, read as a change left the world, and
    /// the premises it looks up first where they are said.
    fn plan_from(&mut self, r: usize, src: Option<usize>, delta: Option<usize>, back: bool, first: &[usize], unsaid: &[u16]) -> Result<Plan, String> {
        let (chosen, mut first) = (!first.is_empty(), first.iter());
        let rule = &self.rules[r];
        let body = rule.body.clone();
        let head = rule.head.clone();
        let text = rule.text.clone();
        let nvars = rule.nvars;
        // a variable written once in the whole rule is anonymous: a negation does not wait for it
        let mut count = vec![0usize; nvars];
        let mut all = Vec::new();
        head.args.iter().for_each(|t| t.vars(&mut all));
        for b in &body {
            match b {
                B::Pos(a) | B::Neg(a) => a.args.iter().for_each(|t| t.vars(&mut all)),
                B::Op(_, l, rr) => {
                    l.vars(&mut all);
                    rr.vars(&mut all);
                }
                B::Agg(_, args) => args.iter().for_each(|t| t.vars(&mut all)),
            }
        }
        for v in all {
            count[v as usize] += 1;
        }
        let mut bound = vec![false; nvars];
        if back {
            head.args.iter().for_each(|t| t.bind(&mut bound));
            unsaid.iter().for_each(|&v| bound[v as usize] = false);
        }
        // (a plan started at a negated premise checks it again: a row of it like the one taken out may still be there)
        let mut left: Vec<usize> = (0..body.len()).filter(|i| Some(*i) != src || matches!(body[*i], B::Neg(_))).collect();
        let mut steps = Vec::new();
        let src_acts = src.map(|i| {
            let agg_src;
            let a = match &body[i] {
                B::Pos(a) | B::Neg(a) => a,
                B::Agg(ai, args) => {
                    agg_src = Atom { rel: self.aggs[*ai].read, args: args.clone() };
                    &agg_src
                }
                B::Op(..) => unreachable!(),
            };
            let cols: Vec<usize> = (0..a.args.len()).collect();
            let acts = Self::matches(&a.args, &cols, &mut bound);
            // a place only the negation names is any value when it is checked again
            if matches!(body[i], B::Neg(_)) {
                (0..nvars).filter(|&v| count[v] == 1).for_each(|v| bound[v] = false);
            }
            (a.rel, acts)
        });
        let given = bound.clone();
        let ver = |j: usize| match delta {
            None if back => Ver::New,
            None => Ver::All,
            Some(d) if j < d => Ver::New,
            Some(_) => Ver::Old,
        };
        while !left.is_empty() {
            // a test, a negation or an aggregate's value as soon as what it reads is bound
            let mut placed = false;
            for k in 0..left.len() {
                let j = left[k];
                match &body[j] {
                    B::Neg(a) if a.args.iter().all(|t| t.bound(&bound) || matches!(t, T::Var(v) if count[*v as usize] == 1)) && self.rels[a.rel].tree.is_some() => {
                        let known = [a.args[0].bound(&bound), a.args[1].bound(&bound)];
                        steps.push(Step::Tree { tree: self.rels[a.rel].tree.unwrap(), args: a.args.clone(), known, acts: Vec::new(), neg: true, at: j });
                    }
                    // a variable only the negation names is any value there: it binds nothing outside it
                    B::Neg(a) if a.args.iter().all(|t| {
                        let mut vs = Vec::new();
                        t.vars(&mut vs);
                        vs.iter().all(|v| bound[*v as usize] || count[*v as usize] == 1)
                    }) => {
                        let keycols: Vec<usize> = (0..a.args.len()).filter(|&c| a.args[c].bound(&bound)).collect();
                        let arr = self.arr(a.rel, keycols);
                        let nk = self.arrs[arr].key.len();
                        let perm = self.perm(arr);
                        let key = perm[..nk].iter().map(|&c| a.args[c].clone()).collect();
                        // a column partly bound is matched in the rows its key finds
                        let rest: Vec<usize> = perm[nk..].to_vec();
                        let acts = if rest.iter().any(|&c| matches!(a.args[c], T::Func(..))) { Self::matches(&a.args, &rest, &mut bound.clone()) } else { Vec::new() };
                        steps.push(Step::Look { arr, key, acts, ver: Ver::All, neg: true, at: j, seek: None, or: Vec::new() });
                    }
                    // (where the cells are told, a cell is asked only past every premise written before it)
                    B::Agg(..) if self.asked_cells && left.iter().any(|&x| x < j && matches!(body[x], B::Pos(_))) => continue,
                    B::Agg(i, args) if args[..args.len() - 1].iter().all(|t| t.bound(&bound)) && self.aggs[*i].share.as_ref().is_none_or(|(t, _)| t.bound(&bound)) => {
                        let ag = &self.aggs[*i];
                        // (a cell given a layer of the data at a time is given empty where it is: absent, it is not yet)
                        let (into, group, empty) = (ag.read, ag.group, ag.empty.filter(|_| ag.read == ag.into || !self.ds_linear));
                        let arr = self.arr(into, (0..group).collect());
                        let key = self.perm(arr)[..group].iter().map(|&c| args[c].clone()).collect();
                        let result = Self::matches(args, &[group], &mut bound).pop().unwrap();
                        // the empty value only where every shared variable is a correlation, bound before
                        steps.push(Step::Agg { arr, key, result, empty, at: j, agg: *i });
                    }
                    B::Op(op, l, rr) if l.bound(&bound) && rr.bound(&bound) => {
                        steps.push(Step::Test { op: op.clone(), l: l.clone(), r: rr.clone(), at: j });
                    }
                    B::Op(op, l, e) if (op == "=" || op == "is" || op == "in") && e.bound(&bound) => {
                        let m = Self::matches(std::slice::from_ref(l), &[0], &mut bound).pop().unwrap();
                        steps.push(Step::Let { op: op.clone(), l: m, e: e.clone(), at: j });
                    }
                    B::Op(op, e, l) if op == "=" && e.bound(&bound) => {
                        let m = Self::matches(std::slice::from_ref(l), &[0], &mut bound).pop().unwrap();
                        steps.push(Step::Let { op: op.clone(), l: m, e: e.clone(), at: j });
                    }
                    _ => continue,
                }
                left.remove(k);
                placed = true;
                break;
            }
            if placed {
                continue;
            }
            // the positive premise with the most variables bound, then not a walk down a tree from an ancestor (every
            // descendant), then the most constants, the first written on a tie
            // (of a rule read from a fact, among as many bound, one that takes a value a premise before it brought: one
            // that takes only what the fact says is the same rows again for each row before it)
            let mut best: Option<(usize, (usize, bool, bool, usize))> = None;
            // an aggregate whose groups no premise binds reads its values as a relation, every group
            let pos_left = left.iter().any(|&x| matches!(body[x], B::Pos(_)));
            let as_atom = |b: &B| -> Option<Atom> {
                match b {
                    B::Pos(a) => Some(a.clone()),
                    // only once no premise is left that could bind its groups: read in place, an empty group counts 0
                    B::Agg(i, args) if !pos_left => Some(Atom { rel: self.aggs[*i].read, args: args.clone() }),
                    _ => None,
                }
            };
            for (k, &j) in left.iter().enumerate() {
                if let Some(a) = as_atom(&body[j]) {
                    let c = a.args.iter().filter(|t| matches!(t, T::Const(_))).count();
                    let down = self.rels[a.rel].tree.is_some() && a.args[0].bound(&bound) && !a.args[1].bound(&bound);
                    let joins = (back || chosen) && a.args.iter().any(|t| t.bound(&bound) && !t.bound(&given));
                    let n = (a.args.iter().filter(|t| t.bound(&bound)).count() - c, joins, !down, c);
                    if best.is_none_or(|(_, bn)| n > bn) {
                        best = Some((k, n));
                    }
                }
            }
            // (a premise with nothing left to bind is a check, before any that is looked up first)
            let check = |x: &usize| matches!(&body[*x], B::Pos(a) if !a.args.is_empty() && self.rels[a.rel].tree.is_none() && a.args.iter().all(|t| t.bound(&bound)));
            if let Some(k) = left.iter().position(check).filter(|_| back || chosen) {
                best = Some((k, (0, false, true, 0)));
            } else if let Some(k) = first.next().and_then(|j| left.iter().position(|x| x == j)) {
                best = Some((k, (0, false, true, 0)));
            }
            let Some((k, _)) = best else {
                return Err(format!("a variable is never bound: {text}"));
            };
            let j = left.remove(k);
            let a = as_atom(&body[j]).unwrap();
            let a = &a;
            if let Some(tree) = self.rels[a.rel].tree {
                let known = [a.args[0].bound(&bound), a.args[1].bound(&bound)];
                let acts = Self::matches(&a.args, &[0, 1], &mut bound);
                steps.push(Step::Tree { tree, args: a.args.clone(), known, acts, neg: false, at: j });
                continue;
            }
            let keycols: Vec<usize> = (0..a.args.len()).filter(|&c| a.args[c].bound(&bound)).collect();
            let whole = self.arr(a.rel, keycols.clone());
            let or: Vec<Or> = if back || chosen { self.rels[a.rel].arrs.clone() } else { Vec::new() }
                .into_iter()
                .filter(|&x| x != whole && !self.arrs[x].key.is_empty() && self.arrs[x].key.iter().all(|c| keycols.contains(c)))
                .map(|arr| {
                    let (nk, perm) = (self.arrs[arr].key.len(), self.perm(arr));
                    Or { arr, key: perm[..nk].iter().map(|&c| a.args[c].clone()).collect(), acts: Self::matches(&a.args, &perm[nk..], &mut bound.clone()) }
                })
                .collect();
            let arr = whole;
            let nk = self.arrs[arr].key.len();
            let perm = self.perm(arr);
            let key = perm[..nk].iter().map(|&c| a.args[c].clone()).collect();
            let seek = Self::seek(&a.args, &body, &bound, &count);
            let acts = Self::matches(&a.args, &perm[nk..], &mut bound);
            steps.push(Step::Look { arr, key, acts, ver: ver(j), neg: false, at: j, seek, or });
        }
        if !head.args.iter().all(|t| t.bound(&bound)) {
            return Err(format!("a variable of the head is never bound: {text}"));
        }
        Ok(Plan { rule: r, src: src_acts, src_at: src.unwrap_or(0), agg_src: src.is_some_and(|i| matches!(body[i], B::Agg(..))), steps, turns: Vec::new() })
    }
}

/// What `blame` found of the program last refused for having no layers: the rules on a cycle, and whether every such
/// cycle goes through each.
pub static BLAMED: std::sync::Mutex<Vec<(String, bool)>> = std::sync::Mutex::new(Vec::new());

/// The strongly connected components of the graph `edges` (reader, read), by Tarjan's walk without recursion.
pub fn components(n: usize, edges: &[(usize, usize, u32)]) -> Vec<usize> {
    let mut adj = vec![Vec::new(); n];
    for &(h, b, _) in edges {
        adj[h].push(b);
    }
    let (mut index, mut low, mut on) = (vec![usize::MAX; n], vec![0; n], vec![false; n]);
    let (mut comp, mut stack, mut next, mut ncomp) = (vec![usize::MAX; n], Vec::new(), 0, 0);
    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work = vec![(root, 0usize)];
        while let Some(&mut (v, ref mut i)) = work.last_mut() {
            if *i == 0 && index[v] == usize::MAX {
                index[v] = next;
                low[v] = next;
                next += 1;
                stack.push(v);
                on[v] = true;
            }
            if *i < adj[v].len() {
                let w = adj[v][*i];
                *i += 1;
                if index[w] == usize::MAX {
                    work.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            work.pop();
            if let Some(&(u, _)) = work.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                while let Some(w) = stack.pop() {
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
    comp
}
