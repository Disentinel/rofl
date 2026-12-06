//! WHYNOT, THE WALK: why a fact does not hold, by every rule that could conclude it, the premises each fails at,
//! each followed down (`explain_tree`), over any world that says what matches a literal (`Facts`). The text is the
//! reference's (src/aggeval.ts `whynot`). A world that meets what this walk does not yet read (a lattice, a count,
//! an unknown, a shrug, a call answered on demand, an aggregate premise) says so (`Beyond`), and is answered
//! otherwise.

use crate::engine::{plan_body, plan_body_plain, plan_order_with, rename_body, rename_lit, ERule, Hold, WhynotBounds};
use crate::engine::{eval_arith, eval_str_op, StrOp};
use crate::reflect::*;
use crate::store::{resolved_lit_key, write_arg_list};
use crate::term::*;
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
    /// Where the literal's own whynot is not the plain walk: a lattice value, a count, an unknown, a shrug.
    fn special(&mut self, l: &Lit) -> Option<Beyond>;
    /// `, and no unit of the model concludes it` and the like, after `no rule concludes`.
    fn unloaded(&mut self, rel: Sym) -> String;
    /// The cell a relation's facts are in this book, where it is a lattice or a tag: its algebra, its arity, the
    /// tag's name. Beyond for a cell the walk does not tell (a subsumption, a count, a hole).
    fn cell(&mut self, rel: Sym, persp: Sym) -> Result<Option<Cell>, Beyond>;
}

/// A lattice's cell: one value a key, the best by `op`; a tag's is named by the tag.
pub struct Cell {
    pub op: AggOp,
    pub arity: usize,
    pub tag: Option<&'static str>,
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
    counter: u64,
    unwalked: HashMap<String, usize>,
    left: HashMap<String, usize>,
}

/// `whynot L`: whether it holds, and the text.
pub fn whynot<F: Facts>(f: &mut F, lit: &Lit, b: &WhynotBounds, shown: Option<&str>) -> Result<(bool, String), Beyond> {
    let mut w = Walk { f, counter: 0, unwalked: HashMap::new(), left: HashMap::new() };
    w.at(lit, b, shown)
}

impl<F: Facts> Walk<'_, F> {
    fn at(&mut self, lit: &Lit, b: &WhynotBounds, shown: Option<&str>) -> Result<(bool, String), Beyond> {
        let mut ctx = Ctx { max_depth: b.max_depth.max(1), max_nodes: b.max_nodes.max(1), nodes: 0, path: HashSet::new(), done: HashMap::new(), all: b.all };
        let s = Subst::default();
        let (_, found) = self.f.matches(lit, &s, 16)?;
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
        if let Some(b) = self.f.special(lit) {
            return Err(b);
        }
        let mut lines = vec![format!("whynot {k}:")];
        if let Some(more) = self.lattice(lit)? {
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
        let Some(c) = self.f.cell(lit.rel, persp)? else { return Ok(None) };
        let n = c.arity;
        if lit.args.len() != n || !lit.args.iter().all(|a| self.f.h().is_ground(*a)) {
            return Ok(None);
        }
        let vvar = Term::var(self.f.h().intern("?V"));
        let mut probe = lit.clone();
        probe.args[n - 1] = vvar;
        let Some((s2, _)) = self.f.matches(&probe, &Subst::default(), 1)?.1.into_iter().next() else { return Ok(None) };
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
            if !below {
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
            let plan = plan_body(h, &rn).0;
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
                for (s2, key) in self.f.matches(l, &s, usize::MAX)?.1 {
                    prems.push(key);
                    self.solve(body, k + 1, s2, prems, out)?;
                    prems.pop();
                }
            }
            BodyElem::Neg(l) => {
                if self.f.matches(l, &s, 1)?.1.is_empty() {
                    prems.push(format!("not {}", self.lit_key(l, &s)));
                    self.solve(body, k + 1, s, prems, out)?;
                    prems.pop();
                }
            }
            BodyElem::Bi { op, l, r } => {
                for s2 in self.builtins(*op, *l, *r, &s)? {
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

    fn tree(&mut self, lit: &Lit, ctx: &mut Ctx) -> Result<Vec<String>, Beyond> {
        let mut lines = Vec::new();
        let mut todo = vec![Task::Failure(lit.clone(), 1)];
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
        Ok(wn_shown(lines, ctx.all))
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
            if ctx.done.get(&ck).is_some_and(|ls| ls.contains(&level)) {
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
        if bound.is_empty() {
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
                let (n, mm) = self.f.matches(l, s, 16)?;
                if mm.is_empty() {
                    let key = self.lit_key(l, s);
                    let inst = self.instantiate(l, s);
                    self.put(out, key, Some(inst), left);
                } else {
                    if n > 16 {
                        let key = self.lit_key(l, s);
                        self.unwalked.entry(key).or_insert(n);
                    }
                    for (s2, _) in mm {
                        self.explore(body, k + 1, &s2, out, nodes)?;
                    }
                }
            }
            BodyElem::Neg(l) => {
                let (_, mm) = self.f.matches(l, s, 1)?;
                if let Some((_, wit)) = mm.into_iter().next() {
                    let key = self.lit_key(l, s);
                    self.put(out, format!("not {key} -- blocked: {wit} holds"), None, left);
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
            BodyElem::Agg(_) => return Err(Beyond("an aggregate premise".into())),
        }
        Ok(())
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
                if crate::cell::IvFn::from_name(h.name(h.fname(i))).is_some() {
                    return Err(Beyond("an interval function".into()));
                }
            }
            let rv = match eval_str_op(h, r, s, &mut fail) {
                StrOp::NotOne => eval_arith(h, r, s, &mut fail).map(Term::int),
                StrOp::Refused => None,
                StrOp::Value(t) => Some(t),
            };
            return Ok(rv.and_then(|rv| unify(h, l, rv, s)).into_iter().collect());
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
        let (Some(lv), Some(rv)) = (side(h, l, &mut fail), side(h, r, &mut fail)) else { return Ok(Vec::new()) };
        let ok = if op == v.op_lt { lv < rv } else if op == v.op_le { lv <= rv } else if op == v.op_gt { lv > rv } else if op == v.op_ge { lv >= rv } else { false };
        Ok(ok.then(|| s.clone()).into_iter().collect())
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

fn renumber(h: &mut Heap, t: Term, seen: &mut HashMap<Sym, String>) -> Term {
    match t.kind() {
        TermK::Var(s) => {
            let n = seen.len();
            let name = seen.entry(s).or_insert_with(|| format!("${n}")).clone();
            let sy = h.intern(&name);
            Term::var(sy)
        }
        TermK::Func(i) => {
            let name = h.fname(i);
            let args = h.fargs(i).to_vec();
            let mapped: Vec<Term> = args.into_iter().map(|a| renumber(h, a, seen)).collect();
            h.mkf(name, &mapped)
        }
        _ => t,
    }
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

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// The first eight, and how many more.
fn capped(lines: &mut Vec<String>, items: &[String], what: &str) {
    lines.extend(items.iter().take(8).map(|t| format!("    {t}")));
    if items.len() > 8 {
        lines.push(format!("    [{} more {what}]", items.len() - 8));
    }
}

/// `E in S` and `A subset S` as the evaluator reads them: a set's elements, an interval's integers, a bitset's bits;
/// E not ground walks the members. A value that is no set, interval or bitset fails it (a fault the walk does not say).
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
