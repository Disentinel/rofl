//! WHYNOT, THE WALK: why a fact does not hold, by every rule that could conclude it, the premises each fails at,
//! each followed down (`explain_tree`), over any world that says what matches a literal (`Facts`). The text is the
//! reference's (src/aggeval.ts `whynot`). A world that meets what this walk does not yet read (a lattice, a count,
//! an unknown, a shrug, a call answered on demand, an aggregate premise) says so (`Beyond`), and is answered
//! otherwise.

use crate::engine::{plan_body, plan_body_plain, plan_order, plan_order_with, rename_body, rename_lit, ERule, Hold, WhynotBounds};
use crate::engine::{eval_arith, eval_str_op, StrOp};
use crate::reflect::*;
use crate::store::{resolved_lit_key, write_arg_list};
use crate::term::*;
use crate::walk::{fold, Node};
use crate::cell::{AggOp, Step, Val};
use std::collections::{HashMap, HashSet};
use std::sync::Arc as Rc;

/// What the walk cannot read on this world's facts.
#[derive(Debug)]
pub struct Beyond(pub String);

/// A world the walk reads: its rules as written and the facts that match a literal.
pub trait Facts {
    fn h(&mut self) -> &mut Heap;
    fn v(&self) -> &Vocab;
    /// A world without lattices, counts or unknowns: the plain explainer.
    fn plain(&self) -> bool;
    fn rules_of(&self, rel: Sym) -> Vec<Rc<ERule>>;
    /// The rule as written, where it reads an alias.
    fn written(&self, id: Sym) -> Option<Clause>;
    /// How many facts match `l` under `s`, and the first `limit` of them in the order of their keys, each with
    /// its key.
    fn matches(&mut self, l: &Lit, s: &Subst, limit: usize) -> Result<(usize, Vec<(Subst, String)>), Beyond>;
    /// The literal (its key) is a shrug: its row and the roots it rests on.
    fn shrug(&mut self, _l: &Lit) -> Option<String> {
        None
    }
    /// What matches `l` under `s` among the atoms the alternating fixpoint left undefined, each with its key; none but
    /// where the circle that left them so is told.
    fn undefined(&mut self, _l: &Lit, _s: &Subst) -> Vec<(Subst, String)> {
        Vec::new()
    }
    /// The literal under `s` matches a tuple a hole left unknown: not known to hold or not.
    fn unknown(&mut self, _l: &Lit, _s: &Subst) -> bool {
        false
    }
    /// The literal under `s` matches a tuple a hole left unknown that the evaluation noted as its own: a premise
    /// a whynot says is not known. Read positively, only a tuple whose every value is known: one with a value not
    /// known is a call's answer, unfolded.
    fn noted(&mut self, l: &Lit, s: &Subst) -> bool {
        self.unknown(l, s)
    }
    /// The literal's lattice cell is a hole: why, how it was widened, and each step back to the fault.
    fn lattice_hole(&mut self, _l: &Lit) -> Option<Vec<String>> {
        None
    }
    /// The groups of the threshold at place `k` of rule `rid`'s body: each group's key (`agg_by`) and its members,
    /// each its height and its values, lowest first. Beyond where the world keeps no such groups, or one is a hole.
    fn thr_groups(&mut self, _rid: Sym, _k: usize) -> Result<Vec<ThrGroup>, Beyond> {
        Err(Beyond("a threshold premise".into()))
    }
    /// The tuple a hole left unknown that `l` reads (its open places any value): as whynot names it, and each step
    /// back to the fault.
    fn unknown_read(&mut self, _l: &Lit) -> Option<(String, Vec<String>)> {
        None
    }
    /// The literal's counting tag holds another count: its derivations, each the count it adds and its rule.
    fn counting(&mut self, _l: &Lit) -> Option<Vec<String>> {
        None
    }
    /// The literal is a tuple a hole left unknown, reached from another: it, and each step back to the fault.
    fn not_known(&mut self, _l: &Lit) -> Option<Vec<String>> {
        None
    }
    /// `, and no unit of the model concludes it` and the like, after `no rule concludes`.
    fn unloaded(&mut self, rel: Sym) -> String;
    /// The cell a relation's facts are in this book, where it is a lattice or a tag: its algebra, its arity, the
    /// tag's name. Beyond for a subsumption cell, which `sub` tells; a hole is told before it.
    fn cell(&mut self, rel: Sym, persp: Sym) -> Result<Option<Cell>, Beyond>;
    /// The cells of the aggregate at place `k` (from 0) of rule `rid`'s body: each group's values of its
    /// correlations then its group variables (`agg_by`), and its value; and the value of a group with no member
    /// where the aggregate has one. Beyond where the world keeps no such cells, or one is a hole.
    fn agg_cells(&mut self, rid: Sym, k: usize) -> Result<AggCells, Beyond>;
    /// The rules that answer a call of `rel`, where it is answered on demand and its answers are not all kept.
    fn on_demand(&self, rel: Sym) -> Option<Vec<Rc<ERule>>>;
    /// The most answers a question may find before it is past the world's walls: its steps, its rows.
    fn walls(&self) -> (usize, usize) {
        (usize::MAX, usize::MAX)
    }
    /// Whether a wall cut the world: a row it does not hold may be one it did not reach.
    fn cut(&self) -> bool {
        false
    }
    /// The answers of a relation answered on demand that the world's own calls stored.
    fn called(&mut self, _l: &Lit) -> Result<Vec<Subst>, Beyond> {
        Ok(Vec::new())
    }
    /// The relation's dominance rules, where it is subsumptive in this book. Beyond for a cell with a hole.
    /// The value at subject `p` of a group its cells share (`$sorted(..)`, a rank's or a quantile's), None where
    /// the subject is no member; None outside where the value is no shared group.
    fn shared(&mut self, _op: AggOp, _group: Term, _p: i64) -> Option<Option<Term>> {
        None
    }
    fn sub(&mut self, rel: Sym, persp: Sym) -> Result<Option<Rc<crate::engine::Sub>>, Beyond>;
}

/// A threshold's group: its key, and its members, each its height and its values (`Facts::thr_groups`).
pub type ThrGroup = (Vec<Term>, Vec<(u32, Vec<Term>)>);

/// An aggregate's cells (`Facts::agg_cells`).
pub struct AggCells {
    pub rows: Vec<(Vec<Term>, Term)>,
    pub empty: Option<Term>,
    /// The cells that are holes: each key's values' texts sorted, and why it is one.
    pub holes: Vec<(Vec<String>, String)>,
}

/// A lattice's cell: one value a key, the best by `op`; a tag's is named by the tag.
pub struct Cell {
    pub op: AggOp,
    pub arity: usize,
    pub tag: Option<&'static str>,
}

/// One dominance question answered: no; yes, by a rule; a builtin of a rule's body failed for an error (its
/// reason, the rule).
enum Dom {
    No,
    Yes(Sym),
    Fault(Sym, Sym),
    Unknown(Lit, Sym),
}

enum Task {
    Failure(Lit, usize),
    Rule(Lit, Rc<ERule>, usize),
    Deeper(Lit, usize),
    Line(String, Option<WnMark>),
    Unpath(String),
}

struct Ctx {
    max_depth: usize,
    max_nodes: usize,
    nodes: usize,
    path: HashSet<String>,
    done: HashMap<String, HashSet<usize>>,
    all: bool,
}

pub struct Walk<'f, F: Facts> {
    f: &'f mut F,
    /// the rule whose body is explored: its id and its clause renamed apart
    cur: Option<(Sym, Clause)>,
    /// a builtin failed for an error since it was last cleared: the first failure's code
    faulted: u8,
    /// the calls answered on demand being unfolded, innermost last
    calls: Vec<String>,
    counter: u64,
    unwalked: HashMap<String, usize>,
    left: HashMap<String, usize>,
    /// ANSWERING, the answers found so far of each call answered on demand, by its key: a call met again inside its
    /// own unfolding reads them, and the question is unfolded again until no table grows
    table: Option<HashMap<String, Vec<Lit>>>,
    /// a call met again read its table
    again: bool,
    /// the calls unfolded whole since the question was last unfolded, no unknown read below them: met again, each is
    /// read from its table, so that a call many paths lead to is unfolded once
    done: HashSet<String>,
    /// a call that is being unfolded and asks itself: the answers its last round added, which the next round goes on from
    fresh: HashMap<String, Vec<Lit>>,
    /// the wall such a call met
    wall: Option<AskWall>,
    /// negations being decided: a call met again under one cannot read a table not yet whole
    negs: usize,
    /// ANSWERING, the question asked: an unknown read below it leaves it unknown under the solution then at hand
    top: Option<Lit>,
    /// the question's answers left unknown, each as far as it is known, with what left it so
    unknowns: Vec<(Lit, Cause)>,
    /// the rule being unfolded
    rule: Option<Sym>,
    /// the tuples a hole left unknown that the unfolding read, each under the solution then at hand
    read: Vec<Lit>,
    /// the firings of each answer, kept where a proof is asked
    proofs: Option<Proofs>,
    /// a dominance asked: any tuple a hole left unknown is read as one
    any_unknown: bool,
    /// WHYNOT BY FILE, the files and what each file's candidates met
    vols: Option<Vols>,
    /// the walk below the premise it parted at by file
    parted: bool,
}

/// A by-file walk: the files by key prefix, what each file's candidates met, and the premise the walk first parted
/// at.
struct Vols {
    names: HashMap<String, String>,
    lens: Vec<usize>,
    outs: HashMap<String, HashMap<String, Option<Lit>>>,
    split: Option<String>,
    /// the one file asked of a corpus (`whynot_in`): every node the scanner minted names its file, and the
    /// candidates of the other files are not walked
    only: Option<String>,
}

/// The answers of a question (`answers`): those known, those left unknown as far as each is known, each with
/// what left it so, and the wall met, where one was.
pub struct Answers {
    pub subs: Vec<Subst>,
    pub unknown: Vec<(Lit, Cause)>,
    pub wall: Option<AskWall>,
}

/// What left an answer unknown: a tuple a hole left unknown that it read, or a rule whose builtin failed for an error.
pub enum Cause {
    Read(Lit),
    Fault(Sym),
}

/// The wall a question met: the rows or the steps it may take, or calls past the depth wall.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AskWall { Rows, Steps, Depth }

/// `whynot L`: whether it holds, and the text.
pub fn whynot<F: Facts>(f: &mut F, lit: &Lit, b: &WhynotBounds, shown: Option<&str>) -> Result<(bool, String), Beyond> {
    match whynot_from(f, lit, b, shown, &mut 0) {
        // (a wall met demonstrating is the answer, the evaluator's words: its depth wall is a budget's)
        Err(Beyond(w)) if w == DEPTH_WALL => Ok((false, "wall: budget_exhausted".into())),
        r => r,
    }
}

/// A descent of calls answered on demand that does not end meets the depth wall (`engine::MAX_DEPTH`).
const DEPTH_WALL: &str = "a call chain past the demand depth wall";

/// `whynot`, its variables numbered on from `counter`, which it leaves where it stopped.
pub fn whynot_from<F: Facts>(f: &mut F, lit: &Lit, b: &WhynotBounds, shown: Option<&str>, counter: &mut u64) -> Result<(bool, String), Beyond> {
    let mut w = Walk::new(f, *counter);
    let r = w.at(lit, b, shown);
    *counter = w.counter;
    r
}

/// WHYNOT BY FILE: for each file of `vols` (a key prefix and the file's name), how many answers it holds and,
/// where it holds none, where each rule stopped in it. One walk keeps each file's candidates apart, 16 a premise and
/// 2000 steps each; below the premises a file stops at, its demonstration is the plain one. With `only` (a node
/// prefix, `whynot_in`) every node the scanner minted names its file and only that file's candidates are walked.
pub fn whynot_files<F: Facts>(f: &mut F, lit: &Lit, b: &WhynotBounds, vols: &[(String, String)], only: Option<&str>) -> Result<Vec<crate::engine::WhynotFile>, Beyond> {
    match by_file(f, lit, b, vols, only) {
        // (a wall met demonstrating is no table)
        Err(Beyond(w)) if w == DEPTH_WALL => Ok(Vec::new()),
        r => r,
    }
}

fn by_file<F: Facts>(f: &mut F, lit: &Lit, b: &WhynotBounds, vols: &[(String, String)], only: Option<&str>) -> Result<Vec<crate::engine::WhynotFile>, Beyond> {
    let mut lens: Vec<usize> = vols.iter().map(|(p, _)| p.len()).collect();
    lens.sort_unstable();
    lens.dedup();
    let mut w = Walk::new(f, 0);
    w.vols = Some(Vols { names: vols.iter().cloned().collect(), lens, outs: HashMap::new(), split: None, only: only.map(str::to_string) });
    let none = Subst::default();
    let mut found: HashMap<String, usize> = HashMap::new();
    for (s, _) in w.find(lit, &none, usize::MAX)?.1 {
        if let Some(v) = w.vol_of_lit(lit, &s) {
            *found.entry(v).or_default() += 1;
        }
    }
    let head = w.vol_of_lit(lit, &none);
    type Outs = HashMap<String, HashMap<String, Option<Lit>>>;
    let mut walks: Vec<(Rc<ERule>, Outs, Option<String>)> = Vec::new();
    for r in w.f.rules_of(lit.rel) {
        let (rn, s0) = w.unify_written_head(&r, lit);
        let Some(s0) = s0 else { continue };
        let body = w.plan(&rn, &s0);
        w.cur = Some((r.id, rn));
        let vs = w.vols.as_mut().unwrap();
        vs.outs.clear();
        vs.split = None;
        let mut out = HashMap::new();
        let mut nodes = 0usize;
        w.parted = head.is_some();
        let e = w.explore(&body, 0, &s0, &mut out, &mut nodes);
        w.parted = false;
        e?;
        let vs = w.vols.as_mut().unwrap();
        let mut outs = std::mem::take(&mut vs.outs);
        outs.insert(head.clone().unwrap_or_default(), out);
        walks.push((r, outs, vs.split.take()));
    }
    w.vols = None;
    let k = w.lit_key(lit, &none);
    let mut files: Vec<String> = vols.iter().map(|(_, n)| n.clone()).collect();
    files.sort_by(|a, b| cmp_js(a, b));
    files.dedup();
    let mut rows = Vec::with_capacity(files.len());
    for name in files {
        let mut tasks = Vec::new();
        let mut stops = Vec::new();
        for (r, outs, split) in &walks {
            let none_here: HashMap<String, Option<Lit>>;
            let own = match (outs.get(&name), split) {
                (Some(o), _) => o,
                (None, Some(sp)) => {
                    none_here = HashMap::from([(format!("{sp} -- none in this file"), None)]);
                    &none_here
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
            let id = w.f.h().name(r.id).to_string();
            tasks.push(Task::Line(format!("  rule {id}: {}", r.canon), Some((WnKind::Rule, 1, 0))));
            for p in &keys {
                let left = w.left.get(p).copied().unwrap_or(0);
                tasks.push(Task::Line(format!("    failed premise: {p}"), Some((WnKind::Premise, 1, left))));
                if let Some(Some(sub)) = own.get(p) {
                    tasks.push(Task::Deeper(sub.clone(), 2));
                }
            }
            stops.extend(keys);
        }
        let mut ctx = Ctx { max_depth: b.max_depth.max(1), max_nodes: b.max_nodes.max(1), nodes: 0, path: HashSet::from([w.cycle_key(lit)]), done: HashMap::new(), all: b.all };
        let mut text = vec![format!("whynot {k} in {name}:")];
        let lines = w.run(tasks, &mut ctx)?;
        text.extend(wn_shown(lines, b.all));
        rows.push(crate::engine::WhynotFile { found: found.get(&name).copied().unwrap_or(0), file: name, stops, text: text.join("\n") });
    }
    Ok(rows)
}

/// THE ANSWERS OF ONE LITERAL over the world's facts, a relation answered on demand unfolded at the call: each
/// answer's substitution, in the order of its fact's text.
pub fn answers<F: Facts>(f: &mut F, lit: &Lit) -> Result<Answers, Beyond> {
    answers_from(f, lit, &mut 0)
}

/// The wall `rows` answers of calls are past, of the steps and the rows a question may take.
fn past(rows: usize, (steps, space): (usize, usize)) -> Option<AskWall> {
    if rows > space { Some(AskWall::Rows) } else if rows > steps { Some(AskWall::Steps) } else { None }
}

/// `answers`, its variables numbered on from `counter`, which it leaves where it stopped.
fn answers_from<F: Facts>(f: &mut F, lit: &Lit, counter: &mut u64) -> Result<Answers, Beyond> {
    let mut w = Walk::new(f, *counter).asking(lit);
    let mut out: Vec<Subst>;
    let mut held = 0usize;
    loop {
        w.again = false;
        w.done.clear();
        out = match w.find(lit, &Subst::default(), usize::MAX) {
            Ok((_, found)) => found.into_iter().map(|x| x.0).collect(),
            Err(_) if w.wall.is_some() => return Ok(Answers { subs: Vec::new(), unknown: Vec::new(), wall: w.wall }),
            Err(Beyond(m)) if m == DEPTH_WALL => return Ok(Answers { subs: Vec::new(), unknown: Vec::new(), wall: Some(AskWall::Depth) }),
            Err(b) => return Err(b),
        };
        *counter = w.counter;
        let now: usize = w.table.as_ref().map_or(0, |t| t.values().map(Vec::len).sum());
        if !w.again || now == held {
            break;
        }
        // (a recursion whose answers do not end meets the world's wall, which the evaluator says)
        let wall = past(now, w.f.walls());
        if wall.is_some() {
            return Ok(Answers { subs: Vec::new(), unknown: Vec::new(), wall });
        }
        held = now;
    }
    // (what the world's own calls stored of it are answers too)
    if w.f.on_demand(lit.rel).is_some() {
        out.extend(w.f.called(lit)?);
    }
    Ok(Answers { subs: out, unknown: w.unknowns, wall: None })
}

/// The firings found for each answer of a call, by the answer's text: a rule and its body resolved, first found first.
pub type Proofs = HashMap<String, Vec<Firing>>;

pub struct Firing {
    pub rule: Sym,
    pub body: Vec<BodyElem>,
    /// the premises' keys, by which two firings are one
    said: String,
}

/// THE PROOFS OF WHAT A CALL HOLDS, unfolded until its answers stand still. The first firing of an answer read only
/// answers found before it, so a proof told by first firings ends.
pub fn proofs<F: Facts>(f: &mut F, lit: &Lit, counter: &mut u64) -> Result<Proofs, Beyond> {
    let mut w = Walk::new(f, *counter).asking(lit);
    w.proofs = Some(HashMap::new());
    let mut held = 0;
    loop {
        w.again = false;
        w.done.clear();
        w.find(lit, &Subst::default(), usize::MAX)?;
        let now = w.proofs.as_ref().map_or(0, HashMap::len);
        if !w.again || now == held {
            break;
        }
        held = now;
    }
    *counter = w.counter;
    Ok(w.proofs.take().unwrap_or_default())
}

/// THE FIRINGS THAT WOULD CONCLUDE AN ATOM THE ALTERNATING FIXPOINT LEFT UNDEFINED: each rule of its relation with its
/// body resolved, a premise undefined too (`Facts::undefined`) met as one that holds and a negation of one as met.
pub fn undefined_firings<F: Facts>(f: &mut F, lit: &Lit, counter: &mut u64) -> Result<Vec<(Sym, Vec<BodyElem>)>, Beyond> {
    let mut w = Walk::new(f, *counter);
    let mut out = Vec::new();
    for r in w.f.rules_of(lit.rel).iter().filter(|r| r.clause.head.temporal != Temporal::Next) {
        out.extend(w.firings(&r.clause, lit)?.into_iter().map(|b| (r.id, b)));
    }
    *counter = w.counter;
    Ok(out)
}

/// A rule's body in the evaluator's order, with the negations no premise makes ready (a variable of theirs only the
/// call can bind) after the rest: `plan_body` leaves them out.
fn called_plan(h: &Heap, c: &Clause) -> Vec<BodyElem> {
    let mut outside = Vec::new();
    for t in c.head.args.iter().chain([&c.head.persp]) {
        h.vars_of(*t, &mut outside);
    }
    let mut order = plan_order(h, &[], &c.body, &[], &outside).0;
    order.extend((0..c.body.len()).filter(|i| !order.contains(i)).collect::<Vec<_>>());
    order.into_iter().map(|i| c.body[i].clone()).collect()
}

/// Every solution of a rule's body under `s0`, over the world's facts, its premises in the evaluator's order.
pub fn solutions<F: Facts>(f: &mut F, c: &Clause, s0: Subst) -> Result<Vec<Subst>, Beyond> {
    let mut w = Walk::new(f, 0);
    let plan = called_plan(w.f.h(), c);
    let mut out = Vec::new();
    w.solve(&plan, 0, s0, &mut Vec::new(), &mut out)?;
    Ok(out.into_iter().map(|x| x.0).collect())
}

impl<'f, F: Facts> Walk<'f, F> {
    fn new(f: &'f mut F, counter: u64) -> Self {
        Walk { f, cur: None, faulted: 0, calls: Vec::new(), counter, unwalked: HashMap::new(), left: HashMap::new(), table: None, again: false, done: HashSet::new(), fresh: HashMap::new(), wall: None, negs: 0, top: None, unknowns: Vec::new(), rule: None, read: Vec::new(), any_unknown: false, proofs: None, vols: None, parted: false }
    }

    /// The rule's body, in the order written, under each solution that concludes `lit`.
    fn firings(&mut self, c: &Clause, lit: &Lit) -> Result<Vec<Vec<BodyElem>>, Beyond> {
        let k = self.counter;
        self.counter += 1;
        let h = self.f.h();
        let mut rn = c.clone();
        rename_lit(h, &mut rn.head, k);
        rename_body(h, &mut rn.body, k);
        if rn.head.args.len() != lit.args.len() {
            return Ok(Vec::new());
        }
        let mut s0 = unify(h, rn.head.persp, lit.persp, &Subst::default());
        for (a, b) in rn.head.args.iter().zip(&lit.args) {
            let Some(cur) = s0.take() else { break };
            s0 = unify(h, *a, *b, &cur);
        }
        let Some(s0) = s0 else { return Ok(Vec::new()) };
        let plan = called_plan(h, &rn);
        let mut sols = Vec::new();
        self.solve(&plan, 0, s0, &mut Vec::new(), &mut sols)?;
        sols.into_iter().map(|(s2, _)| {
            rn.body.iter().map(|b| self.resolved(b, &s2)).collect()
        }).collect()
    }

    /// A premise under the solution that met it.
    fn resolved(&mut self, b: &BodyElem, s: &Subst) -> Result<BodyElem, Beyond> {
        Ok(match b {
            BodyElem::Pos(l) => BodyElem::Pos(self.instantiate(l, s)),
            BodyElem::Neg(l) => BodyElem::Neg(self.instantiate(l, s)),
            BodyElem::Bi { op, l, r } => {
                let h = self.f.h();
                BodyElem::Bi { op: *op, l: resolve(h, *l, s), r: resolve(h, *r, s) }
            }
            BodyElem::Agg(_) => return Err(Beyond("an aggregate premise".into())),
        })
    }

    /// The walk answering `lit`: calls tabled, unknowns noted under it.
    fn asking(mut self, lit: &Lit) -> Self {
        self.table = Some(HashMap::new());
        self.top = Some(lit.clone());
        self
    }

    fn at(&mut self, lit: &Lit, b: &WhynotBounds, shown: Option<&str>) -> Result<(bool, String), Beyond> {
        let mut ctx = Ctx { max_depth: b.max_depth.max(1), max_nodes: b.max_nodes.max(1), nodes: 0, path: HashSet::new(), done: HashMap::new(), all: b.all };
        let s = Subst::default();
        let (_, found) = self.find(lit, &s, 16)?;
        let k = self.lit_key(lit, &s);
        if !found.is_empty() {
            // an open question that holds over a corpus is a table of files
            let ground = { let h = self.f.h(); h.is_ground(lit.persp) && lit.args.iter().all(|a| h.is_ground(*a)) };
            if !ground && found.iter().any(|(_, key)| crate::engine::volumes::first_file(key).is_some()) {
                return Err(Beyond("an open question that holds over files".into()));
            }
            let k = match shown {
                Some(q) if self.f.plain() => q.to_string(),
                _ => k,
            };
            return Ok((true, format!("{k} holds; nothing to demonstrate")));
        }
        let mut lines = vec![format!("whynot {k}:")];
        if let Some(more) = crate::brk!("lattice_whynot_plain" => None::<Vec<String>>; self.lattice(lit)?) {
            lines.extend(more);
            return Ok((false, lines.join("\n")));
        }
        let path = crate::brk!("lattice_whynot_tuple_plain" => None::<Vec<String>>; self.f.not_known(lit));
        // a shrug is not a failure: no answer, and why, before the premises it rests on
        if let Some(t) = self.f.shrug(lit) {
            lines[0] = format!("whynot {k}: no answer, a shrug");
            lines.extend(t.trim_end().lines().map(str::to_string));
        } else if !self.read.is_empty() {
            // an unfolding that read what a hole left unknown: no answer, and each unknown it read with its path
            lines[0] = format!("whynot {k}: no answer, a shrug");
            let mut shown: Vec<(String, Vec<String>)> = std::mem::take(&mut self.read).iter().filter_map(|u| self.f.unknown_read(u)).collect();
            shown.sort_by(|a, b| cmp_js(&a.0, &b.0));
            shown.dedup_by(|a, b| a.0 == b.0);
            for (text, path) in shown {
                lines.push(format!("  it reads {text}, which is not known"));
                lines.extend(path);
            }
        }
        if let Some(more) = path {
            lines.extend(more);
            return Ok((false, lines.join("\n")));
        }
        ctx.path.insert(self.cycle_key(lit));
        lines.extend(self.tree(lit, &mut ctx)?);
        Ok((false, lines.join("\n")))
    }

    /// WHYNOT OF A LATTICE VALUE, where its cell holds another: the value it holds, and every contribution its
    /// rules make at the key, none of which reaches the value asked about. None where the cell holds no value, so
    /// the walk says why nothing contributes.
    fn lattice(&mut self, lit: &Lit) -> Result<Option<Vec<String>>, Beyond> {
        let Some(persp) = walk(self.f.h(), lit.persp, &Subst::default()).as_atom() else { return Ok(None) };
        // (a cell with a hole: the hole says why)
        if let Some(lines) = self.f.lattice_hole(lit) {
            return Ok(Some(lines));
        }
        if let Some(sub) = self.f.sub(lit.rel, persp)? {
            return self.subsumed(lit, persp, &sub);
        }
        if let Some(lines) = crate::brk!("count_whynot_plain" => None; self.f.counting(lit)) {
            return Ok(Some(lines));
        }
        let Some(c) = self.f.cell(lit.rel, persp)? else { return Ok(None) };
        let n = c.arity;
        if lit.args.len() != n || !lit.args.iter().all(|a| self.f.h().is_ground(*a)) {
            return Ok(None);
        }
        let vvar = Term::var(self.f.h().intern("?V"));
        let mut probe = lit.clone();
        probe.args[n - 1] = vvar;
        let Some((s2, _)) = self.find(&probe, &Subst::default(), 1)?.1.into_iter().next() else { return Ok(None) };
        let held = resolve(self.f.h(), vvar, &s2);
        let mut cl = lit.clone();
        cl.args.truncate(n - 1);
        let cell = self.lit_key(&cl, &Subst::default());
        let (op, want) = (c.op, lit.args[n - 1]);
        let (hs, ws) = { let h = self.f.h(); (h.canon(held), h.canon(want)) };
        let contribs = self.contributions(lit.rel, persp, &lit.args[..n - 1], n, op)?;
        let v = self.f.v().clone();
        if op.is_join() {
            let mut lines = vec![format!("  {cell} is a lattice cell ({}) holding {hs} [lattice]", op.name())];
            let mut keys = Default::default();
            let below = match op.join_canon(self.f.h(), &v, &mut keys, want) {
                Ok(w) => op.join_leq(self.f.h(), &v, w, held).map_err(|_| Beyond("a value off its lattice".into()))?,
                Err(_) => {
                    let why = self.f.h().name(v.agg_type_reason).to_string();
                    lines.push(format!("  {ws} is no value of {}: {why}", op.name()));
                    return Ok(Some(lines));
                }
            };
            if brk!("join_whynot_below" => !below; below) {
                lines.push(format!("  {ws} is not its value: {} joins every contribution, and they join to {hs}", op.name()));
            } else {
                lines.push(format!("  {ws} would widen it, and no contribution reaches it: {} contribution{}, joined {hs}", contribs.len(), plural(contribs.len())));
            }
            capped(&mut lines, &contribs, "contributions");
            return Ok(Some(lines));
        }
        let better = match (op.lift(&v, held), op.lift(&v, want)) {
            (Ok(a), Ok(b)) => matches!(op.insert(&v, Some(a), b), Ok(Step::Improved(_))),
            _ => false,
        };
        let mut lines = vec![match c.tag {
            Some(a) => format!("  {cell} is a tag cell ({a}) holding {hs} [tag]"),
            None => format!("  {cell} is a lattice cell ({}) holding {hs} [lattice]", op.name()),
        }];
        if better {
            lines.push(format!("  {ws} would improve it, and no contribution reaches {ws}: {} contribution{}, the best {hs}", contribs.len(), plural(contribs.len())));
        } else {
            lines.push(format!("  {ws} is not its value: {} keeps the best contribution, {hs}", c.tag.unwrap_or(op.name())));
        }
        capped(&mut lines, &contribs, "contributions");
        Ok(Some(lines))
    }

    /// What matches `l` under `s` (`Facts::matches`); a call answered on demand is unfolded: its rules solved with
    /// the call's arguments, the answers in the order of their keys.
    fn find(&mut self, l: &Lit, s: &Subst, limit: usize) -> Result<(usize, Vec<(Subst, String)>), Beyond> {
        let Some(drs) = self.f.on_demand(l.rel) else { return self.f.matches(l, s, limit) };
        let call = { let c = self.instantiate(l, s); self.cycle_key(&c) };
        let within = self.calls.contains(&call);
        if within || self.negs == 0 && self.done.contains(&call) {
            let known = if let (true, Some(new)) = (self.calls.last() == Some(&call), self.fresh.get(&call)) {
                new.clone()
            } else if self.table.is_none() {
                // (demonstrating, a call met again is answered whole, tabled apart from the walk)
                let c = self.instantiate(l, s);
                let got = answers_from(&mut *self.f, &c, &mut self.counter.clone())?;
                if got.wall.is_some() {
                    return Err(Beyond(DEPTH_WALL.into()));
                }
                // (its answers left unknown are read here as unknowns)
                self.read.extend(got.unknown.into_iter().filter(|x| matches!(x.1, Cause::Read(_))).map(|x| x.0));
                got.subs.iter().map(|s2| self.instantiate(&c, s2)).collect()
            } else if self.negs > 0 {
                return Err(Beyond("a call met again inside its own unfolding".into()));
            } else {
                self.again = true;
                self.table.as_ref().and_then(|t| t.get(&call)).cloned().unwrap_or_default()
            };
            let mut out: Vec<(String, Subst)> = Vec::new();
            for mut a in known {
                let k = self.counter;
                self.counter += 1;
                let h = self.f.h();
                rename_lit(h, &mut a, k);
                let mut s2 = unify(h, l.persp, a.persp, s);
                // (a place the answer leaves open holds for any value: the call's own term stands there)
                for (x, y) in a.args.iter().zip(&l.args).filter(|(x, _)| !matches!(x.kind(), TermK::Var(_))) {
                    let Some(cur) = s2.take() else { break };
                    s2 = unify(h, *y, *x, &cur);
                }
                if let Some(s2) = s2 {
                    let key = { let c = self.instantiate(l, &s2); self.anon_key(&c) };
                    out.push((key, s2));
                }
            }
            out.sort_by(|a, b| cmp_js(&a.0, &b.0));
            out.dedup_by(|a, b| a.0 == b.0);
            let n = out.len();
            return Ok((n, out.into_iter().take(limit).map(|(k, s)| (s, k)).collect()));
        }
        // (a descent that does not end meets the demand depth wall, the evaluator's: its whynot is the wall's)
        if self.calls.len() >= crate::engine::MAX_DEPTH {
            return Err(Beyond(DEPTH_WALL.into()));
        }
        self.calls.push(call.clone());
        let noted = (self.read.len(), self.unknowns.len(), self.faulted);
        let mut out: Vec<(String, Subst)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        // a call whose rules each ask it once goes on from what its last round added, and not from all of it again at every
        // step of its depth: a climb over a call graph is as long as the graph is
        let itself = |r: &ERule| r.clause.body.iter().map(|b| match b { BodyElem::Pos(p) => usize::from(p.rel == l.rel), BodyElem::Neg(p) => 2 * usize::from(p.rel == l.rel), _ => 0 }).sum::<usize>();
        let onward = self.table.is_some() && self.proofs.is_none() && self.negs == 0 && !self.any_unknown && drs.iter().any(|r| itself(r) == 1) && drs.iter().all(|r| itself(r) < 2);
        if onward { self.fresh.insert(call.clone(), Vec::new()); }
        let (mut first, mut taken) = (true, 0);
        loop {
            for r in drs.iter().filter(|r| r.clause.head.temporal != Temporal::Next && (first || itself(r) == 1)) {
                let k = self.counter;
                self.counter += 1;
                let h = self.f.h();
                let mut rn = r.clause.clone();
                rename_lit(h, &mut rn.head, k);
                rename_body(h, &mut rn.body, k);
                if rn.head.args.len() != l.args.len() {
                    continue;
                }
                let mut s0 = unify(h, rn.head.persp, l.persp, s);
                for (a, b) in rn.head.args.iter().zip(&l.args) {
                    let Some(cur) = s0.take() else { break };
                    s0 = unify(h, *a, *b, &cur);
                }
                let Some(s0) = s0 else { continue };
                let plan = called_plan(h, &rn);
                let mut sols = Vec::new();
                let above = self.rule.replace(r.id);
                let solved = self.solve(&plan, 0, s0, &mut Vec::new(), &mut sols);
                self.rule = above;
                if let Err(b) = solved {
                    self.calls.pop();
                    self.fresh.remove(&call);
                    return Err(b);
                }
                for (s2, _) in sols {
                    let key = { let c = self.instantiate(l, &s2); self.anon_key(&c) };
                    if self.proofs.is_some() {
                        let body = rn.body.iter().map(|b| self.resolved(b, &s2)).collect::<Result<Vec<_>, _>>()?;
                        let said = body.iter().filter_map(BodyElem::lit).map(|p| self.anon_key(p)).collect::<Vec<_>>().join(",");
                        let ps = self.proofs.as_mut().unwrap().entry(key.clone()).or_default();
                        if !ps.iter().any(|p| p.rule == r.id && p.said == said) {
                            ps.push(Firing { rule: r.id, body, said });
                        }
                    }
                    if seen.insert(key.clone()) {
                        out.push((key, s2));
                    }
                }
            }
            first = false;
            if !onward || out.len() == taken { break }
            if let Some(w) = past(self.table.iter().flat_map(|t| t.values()).map(Vec::len).sum::<usize>() + out.len(), self.f.walls()) {
                self.wall = Some(w);
                self.calls.pop();
                return Err(Beyond("the answers of a call go past the wall".into()));
            }
            let new = out[taken..].iter().map(|(_, s2)| self.instantiate(l, s2)).collect();
            taken = out.len();
            self.fresh.insert(call.clone(), new);
        }
        self.fresh.remove(&call);
        self.calls.pop();
        out.sort_by(|a, b| cmp_js(&a.0, &b.0));
        if self.table.is_some() {
            let found: Vec<Lit> = out.iter().map(|(_, s2)| self.instantiate(l, s2)).collect();
            if !self.any_unknown && noted == (self.read.len(), self.unknowns.len(), self.faulted) {
                self.done.insert(call.clone());
            }
            let t = self.table.as_mut().unwrap().entry(call).or_default();
            if t.len() < found.len() {
                *t = found;
            }
        }
        let n = out.len();
        Ok((n, out.into_iter().take(limit).map(|(k, s)| (s, k)).collect()))
    }

    /// The key `proofs` keeps an answer by: a literal's, with its variables written `_`, as a stored answer that leaves them open is keyed.
    fn anon_key(&mut self, l: &Lit) -> String {
        answer_key(self.f.h(), l)
    }

    /// WHYNOT OF A SUBSUMPTIVE VALUE: a value given and dominated names the member of the front that dominates it
    /// and the rule that says so; one never given says whether the front would dominate it, and lists what the
    /// rules give at the key. None where the cell has no front.
    fn subsumed(&mut self, lit: &Lit, persp: Sym, sub: &crate::engine::Sub) -> Result<Option<Vec<String>>, Beyond> {
        let k = sub.keylen;
        if lit.args.len() != sub.arity || !lit.args.iter().all(|a| self.f.h().is_ground(*a)) {
            return Ok(None);
        }
        let mut probe = lit.clone();
        for (i, a) in probe.args.iter_mut().enumerate().skip(k) {
            *a = Term::var(self.f.h().intern(&format!("?F{i}")));
        }
        let front: Vec<(Vec<Term>, String)> = self.find(&probe, &Subst::default(), usize::MAX)?.1.into_iter().map(|(s, key)| {
            let h = self.f.h();
            (probe.args.iter().map(|a| resolve(h, *a, &s)).collect(), key)
        }).collect();
        if front.is_empty() {
            return Ok(None);
        }
        let mut cl = lit.clone();
        cl.args.truncate(k);
        let cell = self.lit_key(&cl, &Subst::default());
        let ws = self.lit_key(lit, &Subst::default());
        let fronts: Vec<&str> = front.iter().map(|f| f.1.as_str()).collect();
        let mut lines = vec![format!("  {cell} is a subsumption cell; its front is {}", fronts.join(", "))];
        let contribs = self.contributions(lit.rel, persp, &lit.args[..k], sub.arity, AggOp::Dominance)?;
        let vs = { let h = self.f.h(); lit.args[k..].iter().map(|a| h.canon(*a)).collect::<Vec<_>>().join(", ") };
        let name = |h: &Heap, r: Sym| h.name(r).to_string();
        if crate::brk!("dominance_whynot_plain" => false; contribs.iter().any(|c| c.strip_prefix(vs.as_str()).is_some_and(|t| t.starts_with(" <= ")))) {
            for (f, fk) in &front {
                if let Dom::Yes(rule) = self.dominated(sub, &lit.args, f)? {
                    let canon = sub.doms.iter().find(|(d, _)| d.id == rule).map(|(d, _)| d.canon.clone()).unwrap_or_default();
                    lines.push(format!("  {ws} was given, and is dominated by {fk}: {} ({canon})", name(self.f.h(), rule)));
                    return Ok(Some(lines));
                }
            }
            return Err(Beyond("a value given and not dominated".into()));
        }
        // the questions the close would ask of it, in its order: of itself, then of it against each member and
        // each member against it
        let mut asks: Vec<(Option<usize>, bool)> = vec![(None, true)];
        asks.extend((0..front.len()).map(|i| (Some(i), true)));
        asks.extend((0..front.len()).map(|i| (Some(i), false)));
        let mut by: Option<(usize, Sym)> = None;
        let mut beats: Option<(usize, Sym)> = None;
        for (f, lower) in asks {
            if lower && f.is_some() && by.is_some() {
                continue;
            }
            let a = f.map_or_else(|| lit.args.clone(), |i| front[i].0.clone());
            let v = if lower { self.dominated(sub, &lit.args, &a)? } else { self.dominated(sub, &a, &lit.args)? };
            let with = f.map_or_else(|| "itself".to_string(), |i| front[i].1.clone());
            match crate::brk!("dominance_whynot_unasked" => Dom::No; v) {
                Dom::No => {}
                Dom::Yes(rule) => match f {
                    None => {
                        lines.push(format!("  no rule gives {ws}, and it dominates itself by {}: given, its cell would be a conflict, dominance_cycle", name(self.f.h(), rule)));
                        return Ok(Some(lines));
                    }
                    Some(i) if lower => by = Some((i, rule)),
                    Some(i) => {
                        beats.get_or_insert((i, rule));
                    }
                },
                Dom::Fault(why, rule) => {
                    let why = name(self.f.h(), why);
                    lines.push(format!("  no rule gives {ws}; given, its cell would be a hole, {why}: comparing it with {with} faults in {}", name(self.f.h(), rule)));
                    return Ok(Some(lines));
                }
                Dom::Unknown(u, rule) => {
                    let Some((ut, _)) = self.f.unknown_read(&u) else { return Err(Beyond("an unknown tuple".into())) };
                    lines.push(format!("  no rule gives {ws}; given, its cell would not be known: comparing it with {with} in {} reads {ut}, which is not known", name(self.f.h(), rule)));
                    return Ok(Some(lines));
                }
            }
        }
        if let Some((i, rule)) = by {
            let tail = match beats {
                Some((g, r)) => format!(", and it dominates {} by {}: given, its cell would be a conflict, dominance_intransitive", front[g].1, name(self.f.h(), r)),
                None => String::new(),
            };
            lines.push(format!("  no rule gives {ws} from what stands, and it would be dominated by {}: {}{tail}", front[i].1, name(self.f.h(), rule)));
            return Ok(Some(lines));
        }
        lines.push(format!("  {ws} would join the front, and no rule gives it: {} value{} given at the key", contribs.len(), plural(contribs.len())));
        capped(&mut lines, &contribs, "values");
        Ok(Some(lines))
    }

    /// Whether `lo` is dominated by `hi`: the first dominance rule whose body holds of the two; a fault where none
    /// holds and a builtin of one failed for an error.
    fn dominated(&mut self, sub: &crate::engine::Sub, lo: &[Term], hi: &[Term]) -> Result<Dom, Beyond> {
        let mut fault = None;
        for (d, plan) in &sub.doms {
            let mut s = Some(Subst::default());
            for (t, x) in d.lo.args.iter().zip(lo).chain(d.hi.args.iter().zip(hi)) {
                let Some(cur) = s.take() else { break };
                s = unify(self.f.h(), *t, *x, &cur);
            }
            let Some(s) = s else { continue };
            self.faulted = 0;
            let mut sols = Vec::new();
            let (before, was) = (self.read.len(), std::mem::replace(&mut self.any_unknown, true));
            let r = self.solve(plan, 0, s, &mut Vec::new(), &mut sols);
            self.any_unknown = was;
            let read = self.read.split_off(before);
            r?;
            if !sols.is_empty() {
                return Ok(Dom::Yes(d.id));
            }
            // (a comparison that read what a hole left unknown is not known)
            if let Some(u) = read.into_iter().next() {
                return Ok(Dom::Unknown(u, d.id));
            }
            if self.faulted != 0 {
                let why = crate::engine::hole_reason_of(self.f.v(), self.faulted);
                fault.get_or_insert(Dom::Fault(why, d.id));
            }
        }
        Ok(fault.unwrap_or(Dom::No))
    }

    /// What each rule of a lattice gives at a key, `V <= rule: premises`, the best first, then by their text.
    fn contributions(&mut self, rel: Sym, persp: Sym, key: &[Term], n: usize, op: AggOp) -> Result<Vec<String>, Beyond> {
        let v = self.f.v().clone();
        let mut out: Vec<(Option<Val>, String)> = Vec::new();
        for r in self.f.rules_of(rel).into_iter().filter(|r| r.clause.head.temporal != Temporal::Next) {
            let k = self.counter;
            self.counter += 1;
            let h = self.f.h();
            let mut rn = r.clause.clone();
            rename_lit(h, &mut rn.head, k);
            rename_body(h, &mut rn.body, k);
            if rn.head.args.len() != n {
                continue;
            }
            let id = h.name(r.id).to_string();
            if rn.body.iter().any(|b| matches!(b, BodyElem::Agg(_))) {
                out.push((None, format!("? <= {id}: (an aggregate in its body)")));
                continue;
            }
            let mut s = unify(h, rn.head.persp, Term::atom(persp), &Subst::default());
            for (i, k) in key.iter().enumerate() {
                let Some(cur) = s.take() else { break };
                s = unify(h, rn.head.args[i], *k, &cur);
            }
            let Some(s0) = s else { continue };
            let plan = called_plan(h, &rn);
            let mut sols = Vec::new();
            self.solve(&plan, 0, s0, &mut Vec::new(), &mut sols)?;
            for (s, prems) in sols {
                let h = self.f.h();
                let val = resolve(h, rn.head.args[key.len()], &s);
                let vs = rn.head.args[key.len()..].iter().map(|a| { let t = resolve(h, *a, &s); h.canon(t) }).collect::<Vec<_>>().join(", ");
                out.push((op.lift(&v, val).ok(), format!("{vs} <= {id}: {}", prems.join(", "))));
            }
        }
        out.sort_by(|a, b| {
            let rank = match (&a.0, &b.0) {
                (Some(p), Some(q)) => match op.insert(&v, Some(*q), *p) {
                    Ok(Step::Improved(_)) => std::cmp::Ordering::Less,
                    Ok(Step::Unchanged) => std::cmp::Ordering::Greater,
                    _ => std::cmp::Ordering::Equal,
                },
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            };
            rank.then_with(|| cmp_js(&a.1, &b.1))
        });
        out.dedup_by(|a, b| a.1 == b.1);
        Ok(out.into_iter().map(|x| x.1).collect())
    }

    /// Every solution of a body over the world's facts, each with its premises as the evaluator names them.
    fn solve(&mut self, body: &[BodyElem], k: usize, s: Subst, prems: &mut Vec<String>, out: &mut Vec<(Subst, Vec<String>)>) -> Result<(), Beyond> {
        if k == body.len() {
            out.push((s, prems.clone()));
            return Ok(());
        }
        match &body[k] {
            BodyElem::Pos(l) => {
                if self.read_unknown(l, &s) && self.negs > 0 {
                    return Err(Beyond("an unknown read under a negation".into()));
                }
                let mut met = self.find(l, &s, usize::MAX)?.1;
                met.extend(self.f.undefined(l, &s));
                for (s2, key) in met {
                    prems.push(key);
                    self.solve(body, k + 1, s2, prems, out)?;
                    prems.pop();
                }
            }
            BodyElem::Neg(l) => {
                // (a negation of what a hole left unknown is unknown: the question's answer under `s` with it)
                if self.read_unknown(l, &s) {
                    return Ok(());
                }
                let noted = self.unknowns.len();
                self.negs += 1;
                let found = self.find(l, &s, 1);
                self.negs -= 1;
                if !found?.1.is_empty() {
                    // (a match decides the negation whatever is unknown beside it)
                    self.unknowns.truncate(noted);
                } else if self.unknowns.len() == noted && !(crate::brk!("called_past_the_cut" => false; true) && self.f.cut()) {
                    prems.push(format!("not {}", self.lit_key(l, &s)));
                    self.solve(body, k + 1, s, prems, out)?;
                    prems.pop();
                }
            }
            BodyElem::Bi { op, l, r } => {
                let was = std::mem::take(&mut self.faulted);
                let met = self.builtins(*op, *l, *r, &s)?;
                // (answering, a builtin that failed for an error leaves the question's answer under `s` unknown)
                if let (true, Some(top), Some(rule)) = (self.faulted != 0, self.top.clone(), self.rule) {
                    let u = self.instantiate(&top, &s);
                    self.unknowns.push((u, Cause::Fault(rule)));
                }
                if was != 0 { self.faulted = was; }
                for s2 in met {
                    let h = self.f.h();
                    let (lt, rt) = (resolve(h, *l, &s2), resolve(h, *r, &s2));
                    let cv = canon_vars(h, &[lt, rt]);
                    prems.push(format!("{} {} {}", h.canon(cv[0]), h.name(*op), h.canon(cv[1])));
                    self.solve(body, k + 1, s2, prems, out)?;
                    prems.pop();
                }
            }
            BodyElem::Agg(_) => return Err(Beyond("an aggregate premise".into())),
        }
        Ok(())
    }

    /// A premise `l` under `s` that matched nothing is not known: a tuple a hole left unknown, or a call whose
    /// unfolding read one.
    fn not_known(&mut self, l: &Lit, s: &Subst, positive: bool) -> bool {
        // (a stored tuple not found is a failure, known or not: only a negation reads what a hole left unknown)
        if self.f.on_demand(l.rel).is_none() {
            return !positive && self.f.noted(l, s);
        }
        let (before, counter, faulted) = (self.read.len(), self.counter, std::mem::replace(&mut self.faulted, 0));
        // (below a negated call any tuple a hole left unknown is read as one)
        let was = self.any_unknown;
        self.any_unknown |= !positive;
        let unfolded = self.find(l, s, 1).is_ok_and(|(_, mm)| mm.is_empty());
        self.any_unknown = was;
        // (a builtin that faulted below the call leaves it unknown as a read would)
        let read = self.read.len() > before || self.faulted != 0;
        self.read.truncate(before);
        self.faulted = faulted;
        // (the unfolding names nothing: the tree's own names go on as if it had not been made)
        self.counter = counter;
        unfolded && read
    }

    /// `l` under `s` is a tuple a hole left unknown; answering, the question is noted unknown under `s`.
    fn read_unknown(&mut self, l: &Lit, s: &Subst) -> bool {
        let unknown = if self.top.is_some() || self.any_unknown { self.f.unknown(l, s) } else { self.f.noted(l, s) };
        if self.f.on_demand(l.rel).is_some() || !unknown {
            return false;
        }
        let r = self.instantiate(l, s);
        if let Some(top) = self.top.clone() {
            let u = self.instantiate(&top, s);
            self.unknowns.push((u, Cause::Read(r.clone())));
        }
        self.read.push(r);
        true
    }

    fn tree(&mut self, lit: &Lit, ctx: &mut Ctx) -> Result<Vec<String>, Beyond> {
        let lines = self.run(vec![Task::Failure(lit.clone(), 1)], ctx)?;
        Ok(wn_shown(lines, ctx.all))
    }

    /// The demonstration of the tasks, in their order.
    fn run(&mut self, mut todo: Vec<Task>, ctx: &mut Ctx) -> Result<Vec<WnLine>, Beyond> {
        let mut lines = Vec::new();
        todo.reverse();
        let mut next: Vec<Task> = Vec::new();
        while let Some(t) = todo.pop() {
            match t {
                Task::Failure(l, level) => self.failure(&l, level, ctx, &mut next),
                Task::Rule(l, r, level) => self.rule(&l, &r, level, &mut next)?,
                Task::Deeper(l, level) => self.deeper(&l, level, ctx, &mut next),
                Task::Line(x, m) => lines.push((x, m)),
                Task::Unpath(ck) => {
                    ctx.path.remove(&ck);
                }
            }
            todo.extend(next.drain(..).rev());
        }
        Ok(lines)
    }

    fn failure(&mut self, lit: &Lit, level: usize, ctx: &mut Ctx, next: &mut Vec<Task>) {
        let pad = "  ".repeat(2 * level - 1);
        ctx.nodes += 1;
        let rules = self.f.rules_of(lit.rel);
        if rules.is_empty() {
            let unloaded = self.f.unloaded(lit.rel);
            let name = self.f.h().name(lit.rel).to_string();
            next.push(Task::Line(format!("{pad}no rule concludes '{name}' and no matching base fact exists{unloaded}"), Some((WnKind::Leaf, level, 0))));
            return;
        }
        next.extend(rules.into_iter().map(|r| Task::Rule(lit.clone(), r, level)));
    }

    fn rule(&mut self, lit: &Lit, r: &ERule, level: usize, next: &mut Vec<Task>) -> Result<(), Beyond> {
        let pad = "  ".repeat(2 * level - 1);
        let (rn, s0) = self.unify_written_head(r, lit);
        let id = self.f.h().name(r.id).to_string();
        let Some(s0) = s0 else {
            next.push(Task::Line(format!("{pad}rule {id}: head does not unify"), Some((WnKind::NoHead, level, 0))));
            return Ok(());
        };
        self.unwalked.clear();
        self.left.clear();
        let body = self.plan(&rn, &s0);
        self.cur = Some((r.id, rn.clone()));
        let mut failures: HashMap<String, Option<Lit>> = HashMap::new();
        let mut nodes = 0usize;
        self.explore(&body, 0, &s0, &mut failures, &mut nodes)?;
        next.push(Task::Line(format!("{pad}rule {id}: {}", r.canon), Some((WnKind::Rule, level, 0))));
        let mut unwalked: Vec<(String, usize)> = self.unwalked.drain().collect();
        unwalked.sort_by(|a, b| cmp_js(&a.0, &b.0));
        unwalked.truncate(12);
        for (k, n) in unwalked {
            next.push(Task::Line(format!("{pad}  followed 16 of {n} matches of {k}"), Some((WnKind::Info, level, 0))));
        }
        let mut keys: Vec<String> = failures.keys().cloned().collect();
        keys.sort_by(|a, b| cmp_js(a, b));
        keys.truncate(12);
        if keys.is_empty() {
            next.push(Task::Line(format!("{pad}  (no failing premise found within exploration bounds)"), Some((WnKind::NoFail, level, 0))));
        }
        for k in keys {
            let left = self.left.get(&k).copied().unwrap_or(0);
            next.push(Task::Line(format!("{pad}  failed premise: {k}"), Some((WnKind::Premise, level, left))));
            if let Some(Some(sub)) = failures.remove(&k) {
                next.push(Task::Deeper(sub, level + 1));
            }
        }
        Ok(())
    }

    fn deeper(&mut self, lit: &Lit, level: usize, ctx: &mut Ctx, next: &mut Vec<Task>) {
        let pad = "  ".repeat(2 * level - 1);
        if level > ctx.max_depth {
            if ctx.max_depth > 1 {
                next.push(Task::Line(format!("{pad}[depth limit {} reached]", ctx.max_depth), Some((WnKind::Cut, level, 0))));
            }
            return;
        }
        if ctx.nodes >= ctx.max_nodes {
            next.push(Task::Line(format!("{pad}[node limit {} reached]", ctx.max_nodes), Some((WnKind::Cut, level, 0))));
            return;
        }
        let ck = self.cycle_key(lit);
        if ctx.path.contains(&ck) {
            let k = self.lit_key(lit, &Subst::default());
            next.push(Task::Line(format!("{pad}{k} [cycle]"), Some((WnKind::Cut, level, 0))));
            return;
        }
        let ground = { let h = self.f.h(); h.is_ground(lit.persp) && lit.args.iter().all(|a| h.is_ground(*a)) };
        if ctx.all && ground {
            if crate::brk!("whynot_dag_off" => false; ctx.done.get(&ck).is_some_and(|ls| ls.contains(&level))) {
                let k = self.lit_key(lit, &Subst::default());
                next.push(Task::Line(format!("{pad}{k} [above]"), Some((WnKind::Cut, level, 0))));
                return;
            }
            ctx.done.entry(ck.clone()).or_default().insert(level);
        }
        ctx.path.insert(ck.clone());
        next.push(Task::Failure(lit.clone(), level));
        next.push(Task::Unpath(ck));
    }

    /// The body in the order the evaluator would solve it with the head's arguments bound.
    fn plan(&mut self, rn: &Clause, s0: &Subst) -> Vec<BodyElem> {
        let plain = self.f.plain();
        let h = self.f.h();
        let mut must: Vec<Term> = rn.head.args.clone();
        must.push(rn.head.persp);
        let mut outside = Vec::new();
        for t in &must {
            h.vars_of(*t, &mut outside);
        }
        let bound: Vec<Sym> = outside.iter().copied().filter(|v| {
            let t = resolve(h, Term::var(*v), s0);
            h.is_ground(t)
        }).collect();
        if bound.is_empty() || crate::brk!("whynot_far_plan" => true; false) {
            return if plain { plan_body_plain(h, rn) } else { plan_body(h, rn).0 };
        }
        let (order, _, _, _) = plan_order_with(h, &must, &rn.body, &bound, &outside, Hold::Near, &HashMap::new());
        order.into_iter().map(|i| rn.body[i].clone()).collect()
    }

    fn explore(&mut self, body: &[BodyElem], k: usize, s: &Subst, out: &mut HashMap<String, Option<Lit>>, nodes: &mut usize) -> Result<(), Beyond> {
        *nodes += 1;
        if *nodes > 2000 || k >= body.len() {
            return Ok(());
        }
        let left = body.len() - k - 1;
        match &body[k] {
            BodyElem::Pos(l) => {
                let split = self.vols.is_some() && !self.parted;
                let (n, mm) = self.find(l, s, if split { usize::MAX } else { 16 })?;
                if mm.is_empty() && self.not_known(l, s, true) {
                    let key = self.lit_key(l, s);
                    self.put(out, format!("{key} -- not known: it reads what a hole left unknown"), None, left);
                } else if mm.is_empty() {
                    let key = self.lit_key(l, s);
                    let inst = self.instantiate(l, s);
                    self.put(out, key, Some(inst), left);
                } else if split {
                    self.split(body, k, s, l, mm, out, nodes)?;
                } else {
                    if crate::brk!("whynot_unwalked_silent" => false; n > 16) {
                        let key = self.lit_key(l, s);
                        self.unwalked.entry(key).or_insert(n);
                    }
                    for (s2, _) in mm {
                        self.explore(body, k + 1, &s2, out, nodes)?;
                    }
                }
            }
            BodyElem::Neg(l) => {
                let (_, mm) = self.find(l, s, 1)?;
                if let Some((_, wit)) = mm.into_iter().next() {
                    let key = self.lit_key(l, s);
                    self.put(out, format!("not {key} -- blocked: {wit} holds"), None, left);
                } else if self.not_known(l, s, false) {
                    let key = self.lit_key(l, s);
                    self.put(out, format!("not {key} -- not known: it reads what a hole left unknown"), None, left);
                } else {
                    self.explore(body, k + 1, s, out, nodes)?;
                }
            }
            BodyElem::Bi { op, l, r } => {
                let s2s = self.builtins(*op, *l, *r, s)?;
                if !s2s.is_empty() {
                    for s2 in s2s.into_iter().take(16) {
                        self.explore(body, k + 1, &s2, out, nodes)?;
                    }
                } else {
                    let h = self.f.h();
                    let (lt, rt) = (resolve(h, *l, s), resolve(h, *r, s));
                    let (a, b) = (h.canon(lt), h.canon(rt));
                    let o = h.name(*op).to_string();
                    self.put(out, format!("{a} {o} {b} [builtin fails]"), None, left);
                }
            }
            BodyElem::Agg(a) if a.op != AggOp::AtLeast => self.agg(body, k, a, s, out, nodes)?,
            BodyElem::Agg(a) => self.threshold(body, k, a, s, out, nodes)?,
        }
        Ok(())
    }

    /// A THRESHOLD PREMISE, read off its groups: each group under `s` that reaches N goes on; where none does, the
    /// one with the most members, how many of N, and each member by its height.
    fn threshold(&mut self, body: &[BodyElem], k: usize, a: &Agg, s: &Subst, out: &mut HashMap<String, Option<Lit>>, nodes: &mut usize) -> Result<(), Beyond> {
        let left = body.len() - k - 1;
        let Some((rid, rn)) = self.cur.clone() else { return Err(Beyond("a threshold outside a rule".into())) };
        if self.f.written(rid).is_some() {
            return Err(Beyond("a threshold of a rule that reads an alias".into()));
        }
        let Some(at) = rn.body.iter().position(|b| matches!(b, BodyElem::Agg(x) if x.at == a.at)) else {
            return Err(Beyond("a threshold not found in its rule".into()));
        };
        let need = match resolve(self.f.h(), a.result, s).kind() {
            TermK::Int(n) => n.max(0) as usize,
            _ => {
                let desc = self.agg_desc(a, s);
                let why = { let r = self.f.v().agg_type_reason; self.f.h().name(r).to_string() };
                self.put(out, format!("{desc} has no value: hole({why}) [threshold]"), None, left);
                return Ok(());
            }
        };
        let v = self.f.v().clone();
        let (by, _) = agg_by(self.f.h(), &v, &rn, at);
        let mut groups = self.f.thr_groups(rid, at)?;
        {
            let h = self.f.h();
            groups.sort_by_cached_key(|g| crate::store::tuple_text(h, &g.0));
        }
        let mut reached = Vec::new();
        let mut best: Option<(Subst, Vec<(u32, Vec<Term>)>)> = None;
        for (key, ms) in groups {
            let h = self.f.h();
            let mut s2 = Some(s.clone());
            for (x, t) in by.iter().zip(&key) {
                s2 = s2.and_then(|cur| unify(h, Term::var(*x), *t, &cur));
            }
            let Some(s2) = s2 else { continue };
            if crate::brk!("thr_whynot_reached" => ms.len() + 1 >= need; ms.len() >= need) {
                reached.push(s2);
            } else if best.as_ref().is_none_or(|b| ms.len() > b.1.len()) {
                best = Some((s2, ms));
            }
        }
        // (a group bound whole that no member reaches is an empty one: it reaches a need of none)
        if reached.is_empty() && best.is_none() && need == 0 && { let h = self.f.h(); by.iter().all(|x| { let t = resolve(h, Term::var(*x), s); h.is_ground(t) }) } {
            reached.push(s.clone());
        }
        if !reached.is_empty() {
            for s2 in reached.into_iter().take(16) {
                self.explore(body, k + 1, &s2, out, nodes)?;
            }
            return Ok(());
        }
        let (named, ms) = best.unwrap_or_else(|| (s.clone(), Vec::new()));
        let d = self.agg_desc(a, &named);
        let ranked: Vec<(u32, String)> = { let h = self.f.h(); ms.iter().map(|(ht, vs)| (*ht, crate::store::tuple_text(h, vs))).collect() };
        let order = crate::cell::quorum(&ranked, ranked.len()).unwrap_or_default();
        let listed: Vec<String> = order.iter().enumerate().map(|(i, j)| format!("#{} {} h={}", i + 1, ranked[*j].1, ranked[*j].0)).collect();
        let mut line = format!("{d} reached {} of {need} [threshold]", ms.len());
        if !listed.is_empty() {
            line.push_str(": ");
            line.push_str(&listed.join(", "));
        }
        let sub = match (ms.is_empty(), a.body.as_slice()) {
            (true, [BodyElem::Pos(l)]) => Some(self.instantiate(l, &named)),
            _ => None,
        };
        self.put(out, line, sub, left);
        Ok(())
    }

    /// AN AGGREGATE PREMISE, read off its cells: each group that fits goes on with its value; where none has the
    /// value asked for, the value it has, or the empty group and, for one literal, why that has no match.
    fn agg(&mut self, body: &[BodyElem], k: usize, a: &Agg, s: &Subst, out: &mut HashMap<String, Option<Lit>>, nodes: &mut usize) -> Result<(), Beyond> {
        let left = body.len() - k - 1;
        let Some((rid, rn)) = self.cur.clone() else { return Err(Beyond("an aggregate outside a rule".into())) };
        if self.f.written(rid).is_some() {
            return Err(Beyond("an aggregate of a rule that reads an alias".into()));
        }
        let Some(at) = rn.body.iter().position(|b| matches!(b, BodyElem::Agg(x) if x.at == a.at)) else {
            return Err(Beyond("an aggregate not found in its rule".into()));
        };
        let v = self.f.v().clone();
        let (by, grouped) = agg_by(self.f.h(), &v, &rn, at);
        let cells = self.f.agg_cells(rid, at)?;
        let holed = crate::brk!("whynot_hole_empty" => false; !cells.holes.is_empty());
        if holed {
            let h = self.f.h();
            let mut key: Option<Vec<String>> = by.iter().map(|x| { let t = resolve(h, Term::var(*x), s); h.is_ground(t).then(|| h.canon(t)) }).collect();
            // a cell of an aggregate with a subject (a rank, a quantile) is keyed by the subject too
            let mut whole: Option<Vec<String>> = key.clone().and_then(|mut k| {
                for t in &a.vals[..a.params()] {
                    let t = resolve(h, *t, s);
                    k.push(h.is_ground(t).then(|| h.canon(t))?);
                }
                Some(k)
            });
            for k in [key.as_mut(), whole.as_mut()].into_iter().flatten() {
                k.sort();
            }
            let (Some(key), Some(whole)) = (key, whole) else { return Err(Beyond("an aggregate's cell with a hole".into())) };
            let hit: Vec<&(Vec<String>, String)> = cells.holes.iter().filter(|(x, _)| x.len() >= key.len() && x.iter().filter(|v| key.contains(v)).count() == key.len()).collect();
            match hit.as_slice() {
                [] => {}
                [(x, r)] if *x == key || *x == whole => {
                    let desc = self.agg_desc(a, s);
                    self.put(out, format!("{desc} has no value: hole({r}) [aggregate]"), None, left);
                    return Ok(());
                }
                _ => return Err(Beyond("an aggregate's cell with a hole".into())),
            }
        }
        let desc = self.agg_desc(a, s);
        let mut mine: Vec<(String, Subst, Term)> = Vec::new();
        // (a group a rank's or a quantile's cells share is keyed without the subject)
        let mut subject = Vec::new();
        for t in &a.vals[..a.params()] {
            self.f.h().vars_of(*t, &mut subject);
        }
        let shared: Vec<Sym> = by.iter().copied().filter(|x| !subject.contains(x)).collect();
        for (tuple, value) in cells.rows {
            let h = self.f.h();
            let mut s2 = Some(s.clone());
            let by = if tuple.len() == shared.len() { &shared } else { &by };
            for (x, t) in by.iter().zip(&tuple) {
                s2 = s2.and_then(|cur| unify(h, Term::var(*x), *t, &cur));
            }
            let Some(s2) = s2 else { continue };
            // (a group a rank's or a quantile's cells share is read at the subject)
            let subject = match (a.params(), a.vals.first()) {
                (1, Some(p)) if matches!(a.op, AggOp::Rank | AggOp::Quantile) => resolve(h, *p, &s2).as_int(),
                _ => None,
            };
            let value = match subject.and_then(|p| self.f.shared(a.op, value, p)) {
                Some(Some(v)) => v,
                Some(None) => continue,
                None => value,
            };
            let h = self.f.h();
            mine.push((crate::store::tuple_text(h, &tuple), s2, value));
        }
        let h = self.f.h();
        if mine.is_empty() && !grouped {
            if let Some(e) = cells.empty {
                mine.push((String::new(), s.clone(), e));
            }
        }
        // (a group whose key no hole names and that has no cell is empty, however other groups are holed)
        mine.sort_by(|x, y| cmp_js(&x.0, &y.0));
        let fits: Vec<Subst> = mine.iter().filter_map(|(_, s2, value)| unify(h, a.result, *value, s2)).collect();
        if !fits.is_empty() {
            for s3 in fits.into_iter().take(16) {
                self.explore(body, k + 1, &s3, out, nodes)?;
            }
            return Ok(());
        }
        if let Some((_, _, got)) = mine.first() {
            let want = resolve(h, a.result, s);
            let (g, w) = (h.canon(*got), h.canon(want));
            self.put(out, format!("{desc} = {g}, not {w} [aggregate]"), None, left);
        } else if let Some(n) = crate::brk!("whynot_unranked_empty" => None; self.unranked(a, s)?) {
            // a rank whose subject is none of the group's values: the group has members, and the subject is not among them
            let h = self.f.h();
            let mut st = String::new();
            for (i, t) in a.vals[..a.params()].iter().enumerate() {
                if i > 0 {
                    st.push_str(", ");
                }
                let subject = resolve(h, *t, s);
                h.canon_term(subject, &mut st);
            }
            self.put(out, format!("{desc} has no value: {st} is not one of its {n} distinct values [aggregate]"), None, left);
        } else {
            let sub = match a.body.as_slice() {
                [BodyElem::Pos(l)] => Some(self.instantiate(l, s)),
                _ => None,
            };
            self.put(out, format!("{desc} has no value: empty group [aggregate]"), sub, left);
        }
        Ok(())
    }

    /// A rank's group under `s`: how many distinct values its members have, where it has any.
    fn unranked(&mut self, a: &Agg, s: &Subst) -> Result<Option<usize>, Beyond> {
        if a.op != AggOp::Rank {
            return Ok(None);
        }
        let mut sols = Vec::new();
        self.solve(&a.body, 0, s.clone(), &mut Vec::new(), &mut sols)?;
        let ranked: &[Term] = if a.rank_tuple() { &a.keys } else { &a.vals[a.params()..] };
        let h = self.f.h();
        let distinct: HashSet<String> = sols.iter().map(|(s2, _)| ranked.iter().map(|t| { let r = resolve(h, *t, s2); h.canon(r) }).collect::<Vec<_>>().join(",")).collect();
        Ok((!distinct.is_empty()).then_some(distinct.len()))
    }

    /// An aggregate premise as the reference says it: `count(?B : r(?B, c1))`, what is bound written in.
    fn agg_desc(&mut self, a: &Agg, s: &Subst) -> String {
        let h = self.f.h();
        let terms = |h: &mut Heap, ts: &[Term], out: &mut String| {
            for (i, t) in ts.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let r = resolve(h, *t, s);
                h.canon_term(r, out);
            }
        };
        let mut out = String::new();
        out.push_str(a.op.name());
        out.push('(');
        if a.op == AggOp::AtLeast {
            terms(h, &[a.result], &mut out);
            out.push_str(", ");
        }
        terms(h, &a.vals, &mut out);
        if !a.keys.is_empty() {
            out.push_str(" ; ");
            terms(h, &a.keys, &mut out);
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
                    resolved_lit_key(h, l.rel, l.persp, &l.args, s, &mut out);
                }
                BodyElem::Bi { op, l, r } => {
                    let (lt, rt) = (resolve(h, *l, s), resolve(h, *r, s));
                    h.canon_term(lt, &mut out);
                    out.push(' ');
                    out.push_str(h.name(*op));
                    out.push(' ');
                    h.canon_term(rt, &mut out);
                }
                BodyElem::Agg(_) => out.push_str("..."),
            }
        }
        out.push(')');
        out
    }

    /// A builtin's solutions: `=` unifies, the comparisons and `is` read integers and strings; a set's members
    /// are read by the world.
    fn builtins(&mut self, op: Sym, l: Term, r: Term, s: &Subst) -> Result<Vec<Subst>, Beyond> {
        let v = self.f.v().clone();
        let h = self.f.h();
        if op == v.op_eq {
            return Ok(unify(h, l, r, s).into_iter().collect());
        }
        if op == v.op_ne {
            let (lt, rt) = (resolve(h, l, s), resolve(h, r, s));
            return Ok((h.is_ground(lt) && h.is_ground(rt) && lt != rt).then(|| s.clone()).into_iter().collect());
        }
        if op == v.op_in || op == v.op_subset {
            return set_builtin(h, &v, op == v.op_in, l, r, s);
        }
        let mut fail = 0u8;
        if op == v.op_is {
            if let TermK::Func(i) = walk(h, r, s).kind() {
                if let Some(f) = crate::cell::IvFn::from_name(h.name(h.fname(i))) {
                    let rv = iv_value(h, &v, f, i, s, &mut fail);
                    if self.faulted == 0 { self.faulted = fail; }
                    return Ok(rv.and_then(|rv| unify(self.f.h(), l, rv, s)).into_iter().collect());
                }
            }
            let rv = match eval_str_op(h, r, s, &mut fail) {
                StrOp::NotOne => eval_arith(h, r, s, &mut fail).map(Term::int),
                StrOp::Refused => None,
                StrOp::Value(t) => Some(t),
            };
            if self.faulted == 0 { self.faulted = fail; }
            return Ok(rv.and_then(|rv| unify(self.f.h(), l, rv, s)).into_iter().collect());
        }
        let side = |h: &mut Heap, t: Term, fail: &mut u8| -> Option<i64> {
            match eval_str_op(h, t, s, fail) {
                StrOp::NotOne => eval_arith(h, t, s, fail),
                StrOp::Refused => None,
                StrOp::Value(x) => match x.kind() {
                    TermK::Int(n) => Some(n),
                    _ => None,
                },
            }
        };
        let (lv, rv) = (side(h, l, &mut fail), side(h, r, &mut fail));
        if self.faulted == 0 { self.faulted = fail; }
        let (Some(lv), Some(rv)) = (lv, rv) else { return Ok(Vec::new()) };
        let ok = if op == v.op_lt { lv < rv } else if op == v.op_le { lv <= rv } else if op == v.op_gt { lv > rv } else if op == v.op_ge { lv >= rv } else { false };
        Ok(ok.then(|| s.clone()).into_iter().collect())
    }

    /// The candidates of the premise where a by-file walk first meets a file, each file's apart, with failures and
    /// steps of its own: 16 a file.
    #[allow(clippy::too_many_arguments)]
    fn split(&mut self, body: &[BodyElem], k: usize, s: &Subst, l: &Lit, mm: Vec<(Subst, String)>, out: &mut HashMap<String, Option<Lit>>, nodes: &mut usize) -> Result<(), Beyond> {
        let key = self.lit_key(l, s);
        let mut taken: HashMap<String, usize> = HashMap::new();
        let mut steps: HashMap<String, usize> = HashMap::new();
        for (s2, _) in mm {
            let v = self.vol_of_lit(l, &s2).unwrap_or_default();
            let w = self.vols.as_mut().expect("a split is of a by-file walk");
            if !v.is_empty() && w.only.as_ref().is_some_and(|o| *o != v) {
                w.split.get_or_insert_with(|| key.clone());
                continue;
            }
            let n = taken.entry(v.clone()).or_default();
            if *n >= 16 {
                continue;
            }
            *n += 1;
            if v.is_empty() {
                self.explore(body, k + 1, &s2, out, nodes)?;
                continue;
            }
            w.split.get_or_insert_with(|| key.clone());
            let mut mine = w.outs.remove(&v).unwrap_or_default();
            let mut st = steps.remove(&v).unwrap_or(0);
            self.parted = true;
            let r = self.explore(body, k + 1, &s2, &mut mine, &mut st);
            self.parted = false;
            self.vols.as_mut().unwrap().outs.insert(v.clone(), mine);
            steps.insert(v, st);
            r?;
        }
        Ok(())
    }

    /// The file of a literal under a substitution: the first argument naming a key prefix of one.
    fn vol_of_lit(&mut self, l: &Lit, s: &Subst) -> Option<String> {
        l.args.iter().find_map(|a| {
            let t = resolve(self.f.h(), *a, s);
            self.vol_of_term(t)
        })
    }

    fn vol_of_term(&mut self, t: Term) -> Option<String> {
        let w = self.vols.as_ref()?;
        let h = self.f.h();
        let mut found = None;
        crate::walk::any(t, |t, todo| {
            let name = match t.kind() {
                TermK::Atom(a) | TermK::Str(a) => a,
                TermK::Func(i) => h.fname(i),
                _ => return false,
            };
            let n = h.name(name);
            let own = crate::engine::volumes::first_file(n).filter(|_| w.only.is_some() && n.starts_with('n'));
            found = own.map(|f| format!("n{f}")).or_else(|| w.lens.iter().find_map(|&k| n.get(..k).and_then(|p| w.names.get(p))).cloned());
            if let TermK::Func(i) = t.kind() {
                todo.extend(h.fargs(i).iter().rev());
            }
            found.is_some()
        });
        found
    }

    fn put(&mut self, out: &mut HashMap<String, Option<Lit>>, key: String, sub: Option<Lit>, left: usize) {
        if let std::collections::hash_map::Entry::Vacant(v) = out.entry(key) {
            self.left.insert(v.key().clone(), left);
            v.insert(sub);
        }
    }

    fn unify_written_head(&mut self, r: &ERule, lit: &Lit) -> (Clause, Option<Subst>) {
        let written = self.f.written(r.id);
        let n = self.counter;
        self.counter += 1;
        let h = self.f.h();
        let mut rn = written.as_ref().unwrap_or(&r.clause).clone();
        rename_lit(h, &mut rn.head, n);
        rename_body(h, &mut rn.body, n);
        let mut s = unify(h, rn.head.persp, lit.persp, &Subst::default());
        for i in 0..rn.head.args.len().min(lit.args.len()) {
            let Some(cur) = s.take() else { break };
            s = unify(h, rn.head.args[i], lit.args[i], &cur);
        }
        let s0 = s.filter(|_| rn.head.args.len() == lit.args.len());
        (rn, s0)
    }

    fn lit_key(&mut self, l: &Lit, s: &Subst) -> String {
        let mut key = String::new();
        resolved_lit_key(self.f.h(), l.rel, l.persp, &l.args, s, &mut key);
        key
    }

    fn instantiate(&mut self, l: &Lit, s: &Subst) -> Lit {
        let h = self.f.h();
        Lit { rel: l.rel, persp: walk(h, l.persp, s), persp_explicit: l.persp_explicit, args: l.args.iter().map(|a| resolve(h, *a, s)).collect(), temporal: l.temporal }
    }

    /// The literal with its variables renumbered by first appearance: a loop is met whatever the renaming.
    fn cycle_key(&mut self, l: &Lit) -> String {
        let h = self.f.h();
        let mut seen: HashMap<Sym, String> = HashMap::new();
        let p = renumber(h, l.persp, &mut seen);
        let args: Vec<Term> = l.args.iter().map(|a| renumber(h, *a, &mut seen)).collect();
        let mut out = String::new();
        out.push_str(h.name(l.rel));
        out.push('[');
        h.canon_term(p, &mut out);
        out.push_str("](");
        write_arg_list(h, &args, &mut out);
        out.push_str(")@");
        out.push_str(match l.temporal {
            Temporal::Now => "now",
            Temporal::Init => "init",
            Temporal::Next => "next",
        });
        out
    }
}

/// The key an answer of a call is kept by in `proofs`: the literal's, its variables renamed by place.
pub fn answer_key(h: &mut Heap, l: &Lit) -> String {
    let mut ts = vec![l.persp];
    ts.extend_from_slice(&l.args);
    let cv = canon_vars(h, &ts);
    let mut key = String::new();
    resolved_lit_key(h, l.rel, cv[0], &cv[1..], &Subst::default(), &mut key);
    key
}

fn renumber(h: &mut Heap, t: Term, seen: &mut HashMap<Sym, String>) -> Term {
    fold(h, t, |h, t| match t.kind() {
        TermK::Var(s) => {
            let n = seen.len();
            let name = seen.entry(s).or_insert_with(|| format!("${n}"));
            Node::Is(h.var(name))
        }
        _ => parts(h, t),
    }, remade)
}

/// What a line of `whynot`'s walk is, at which level, and for a failed
/// premise how many premises follow it (src/aggeval.ts `WnMark`).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum WnKind { Rule, NoHead, Info, Premise, NoFail, Leaf, Cut }
pub(crate) type WnMark = (WnKind, usize, usize);
pub(crate) type WnLine = (String, Option<WnMark>);

/// A chain the walk cut short, or a rule it found no failure of: farther than
/// every chain that ends.
pub(crate) const WN_FAR: usize = 1_000_000;

/// The lines a whynot prints: every one under `all`, else the nearest failure.
pub(crate) fn wn_shown(lines: Vec<WnLine>, all: bool) -> Vec<String> {
    let kept = if all { None } else { Some(wn_nearest(&lines)).filter(|k| k.len() < lines.len()) };
    match kept {
        Some(kept) => kept.into_iter().map(|i| lines[i].0.clone()).chain(["  (every failure: --all)".to_string()]).collect(),
        None => lines.into_iter().map(|l| l.0).collect(),
    }
}

/// THE NEAREST FAILURE of a whynot's walk: the lines kept. A chain costs the
/// premises it leaves unmet: at each rule those after the one it failed at,
/// and one at its end, a premise nothing supports, a negation blocked or a
/// builtin false. The rule and the failure of least cost are kept, the first
/// of equal ones, with the matches that rule did not follow. The walk is
/// written in preorder, so a line's parts come after it: they are costed from
/// the last line up, with no frame per level (src/aggeval.ts `wnNearest`).
fn wn_nearest(ls: &[WnLine]) -> Vec<usize> {
    let n = ls.len();
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let (mut premise_at, mut rule_at): (HashMap<usize, usize>, HashMap<usize, usize>) = (HashMap::new(), HashMap::new());
    for (i, (_, m)) in ls.iter().enumerate() {
        let Some((k, level, _)) = *m else { continue };
        parent[i] = match k {
            WnKind::Rule | WnKind::NoHead | WnKind::Leaf | WnKind::Cut if level > 1 => premise_at.get(&(level - 1)).copied(),
            WnKind::Rule | WnKind::NoHead | WnKind::Leaf | WnKind::Cut => Some(n),
            _ => rule_at.get(&level).copied(),
        };
        match k {
            WnKind::Rule => { rule_at.insert(level, i); }
            WnKind::Premise => { premise_at.insert(level, i); }
            _ => {}
        }
    }
    let mut best: Vec<Option<usize>> = vec![None; n + 1];
    let mut cost: Vec<usize> = vec![usize::MAX; n + 1];
    for i in (0..n).rev() {
        let (Some((k, _, left)), Some(p)) = (ls[i].1, parent[i]) else { continue };
        let c = match k {
            WnKind::Info => continue,
            WnKind::Leaf => 1,
            WnKind::Rule => best[i].map_or(WN_FAR, |_| cost[i]),
            WnKind::Premise => left + best[i].map_or(1, |_| cost[i]),
            _ => WN_FAR,
        };
        if c <= cost[p] {
            cost[p] = c;
            best[p] = Some(i);
        }
    }
    let mut kept = Vec::new();
    let mut at = best[n];
    while let Some(i) = at {
        kept.push(i);
        if matches!(ls[i].1, Some((WnKind::Rule, _, _))) {
            let mut j = i + 1;
            while matches!(ls.get(j), Some((_, Some((WnKind::Info, _, _))))) {
                kept.push(j);
                j += 1;
            }
        }
        at = best[i];
    }
    kept
}

pub fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// The first eight, and how many more.
pub fn capped(lines: &mut Vec<String>, items: &[String], what: &str) {
    lines.extend(items.iter().take(8).map(|t| format!("    {t}")));
    if items.len() > 8 {
        lines.push(format!("    [{} more {what}]", items.len() - 8));
    }
}

/// `E in S` and `A subset S` as the evaluator reads them: a set's elements, an interval's integers, a bitset's bits;
/// E not ground walks the members. A value that is no set, interval or bitset fails it (a fault the walk does not say).
/// The variables an aggregate's cells are keyed by, as mesh keys them (mesh/plan.rs): of the aggregate's own
/// variables those the rest of the rule reads, its result's left out, the ones the premises before it bind first
/// (correlations), then the others (its groups); and whether there is any of the latter.
fn agg_by(h: &Heap, v: &Vocab, c: &Clause, k: usize) -> (Vec<Sym>, bool) {
    let BodyElem::Agg(a) = &c.body[k] else { return (Vec::new(), false) };
    fn all(h: &Heap, b: &BodyElem, out: &mut Vec<Sym>) {
        match b {
            BodyElem::Pos(l) | BodyElem::Neg(l) => l.args.iter().for_each(|t| h.vars_of(*t, out)),
            BodyElem::Bi { l, r, .. } => {
                h.vars_of(*l, out);
                h.vars_of(*r, out);
            }
            BodyElem::Agg(a) => {
                h.vars_of(a.result, out);
                a.vals.iter().chain(&a.keys).for_each(|t| h.vars_of(*t, out));
                a.body.iter().for_each(|x| all(h, x, out));
            }
        }
    }
    let mut inner = Vec::new();
    a.vals.iter().chain(&a.keys).for_each(|t| h.vars_of(*t, &mut inner));
    a.body.iter().for_each(|x| all(h, x, &mut inner));
    let mut elsewhere = Vec::new();
    c.head.args.iter().for_each(|t| h.vars_of(*t, &mut elsewhere));
    c.body.iter().enumerate().filter(|(j, _)| *j != k).for_each(|(_, x)| all(h, x, &mut elsewhere));
    let mut before = Vec::new();
    for b in &c.body[..k] {
        match b {
            BodyElem::Pos(l) => l.args.iter().for_each(|t| h.vars_of(*t, &mut before)),
            BodyElem::Bi { op, l, .. } if *op == v.op_in || *op == v.op_is => h.vars_of(*l, &mut before),
            BodyElem::Bi { op, l, r } if *op == v.op_eq => {
                h.vars_of(*l, &mut before);
                h.vars_of(*r, &mut before);
            }
            BodyElem::Agg(x) => h.vars_of(x.result, &mut before),
            _ => {}
        }
    }
    let mut res = Vec::new();
    h.vars_of(a.result, &mut res);
    let (mut corr, mut group) = (Vec::new(), Vec::new());
    for x in inner {
        if elsewhere.contains(&x) && !res.contains(&x) && !corr.contains(&x) && !group.contains(&x) {
            if before.contains(&x) { corr.push(x) } else { group.push(x) }
        }
    }
    let grouped = !group.is_empty();
    corr.extend(group);
    (corr, grouped)
}

fn set_builtin(h: &mut Heap, v: &Vocab, member: bool, l: Term, r: Term, s: &Subst) -> Result<Vec<Subst>, Beyond> {
    let (lt, rt) = (resolve(h, l, s), resolve(h, r, s));
    if !h.is_ground(rt) {
        return Ok(Vec::new());
    }
    let mut keys = Default::default();
    let read = |h: &mut Heap, keys: &mut crate::cell::KeyCache, t: Term| -> Option<(AggOp, Term)> {
        let op = AggOp::join_carrier_of(h, v, t)?;
        Some((op, op.join_canon(h, v, keys, t).ok()?))
    };
    let Some((op, sv)) = read(h, &mut keys, rt) else { return Ok(Vec::new()) };
    if !member {
        if !h.is_ground(lt) {
            return Ok(Vec::new());
        }
        let Some((aop, av)) = read(h, &mut keys, lt) else { return Ok(Vec::new()) };
        return Ok((aop == op && op.join_leq(h, v, av, sv).unwrap_or(false)).then(|| s.clone()).into_iter().collect());
    }
    let mut out = Vec::new();
    match op {
        AggOp::Union => {
            let xs = crate::cell::set_elems(h, v, sv).map(|x| x.to_vec()).unwrap_or_default();
            if h.is_ground(lt) {
                return Ok(crate::cell::set_contains(h, &mut keys, &xs, lt).then(|| s.clone()).into_iter().collect());
            }
            out.extend(xs.into_iter().filter_map(|x| unify(h, lt, x, s)));
        }
        AggOp::Hull => {
            let Some((lo, hi)) = crate::cell::iv_bounds(h, v, sv) else { return Ok(out) };
            if h.is_ground(lt) {
                return Ok(lt.as_int().is_some_and(|n| lo <= n && n <= hi).then(|| s.clone()).into_iter().collect());
            }
            if lo == crate::cell::NINF || hi == crate::cell::PINF || hi - lo > 1 << 20 {
                return Err(Beyond("an interval walked member by member".into()));
            }
            out.extend((lo..=hi).filter_map(|n| unify(h, lt, Term::int(n), s)));
        }
        _ => {
            let Some(bits) = sv.as_int() else { return Ok(out) };
            out.extend((0..60).filter(|b| bits >> b & 1 == 1).filter_map(|b| unify(h, lt, Term::int(b), s)));
        }
    }
    Ok(out)
}

/// AN INTERVAL FUNCTION on the right of `is` (`IvFn`), as the evaluator computes it: its value, or None with `fail`
/// set (an operand not bound, one no interval or integer, an end past the term range); an empty meet is no value and
/// no fault.
fn iv_value(h: &mut Heap, v: &Vocab, f: crate::cell::IvFn, i: u32, s: &Subst, fail: &mut u8) -> Option<Term> {
    use crate::engine::{ARITH_OVERFLOW, ARITH_TYPE, ARITH_UNBOUND};
    let args = h.fargs(i).to_vec();
    if args.len() != 2 {
        *fail = ARITH_TYPE;
        return None;
    }
    let mut ends = Vec::with_capacity(2);
    for a in args {
        let a = resolve(h, a, s);
        if !h.is_ground(a) {
            *fail = ARITH_UNBOUND;
            return None;
        }
        let e = match a.kind() {
            TermK::Int(n) => Some((n, n)),
            _ => crate::cell::iv_bounds(h, v, a).filter(|(lo, hi)| lo <= hi),
        };
        let Some(e) = e else {
            *fail = ARITH_TYPE;
            return None;
        };
        ends.push(e);
    }
    match f.apply(ends[0], ends[1]) {
        Ok(Some((lo, hi))) => Some(crate::cell::mk_iv(h, v, lo, hi)),
        Ok(None) => {
            *fail = ARITH_UNBOUND;
            None
        }
        Err(crate::cell::IvFault::Type) => {
            *fail = ARITH_TYPE;
            None
        }
        Err(crate::cell::IvFault::Overflow) => {
            *fail = ARITH_OVERFLOW;
            None
        }
    }
}
