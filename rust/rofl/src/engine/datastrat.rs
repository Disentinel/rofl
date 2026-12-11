//! DATA-LEVEL STRATIFICATION (docs/aggregates.md, "Data-level stratification,
//! as built"; `f_an_aggregate_is_refused_by_relation_and_not_by_data`).
//!
//! A body aggregate reads a closed relation, and `peel_rounds` ranks relations,
//! so a spreadsheet's `val(N, V) :- sum_head(N, I), V is sum(X ; C :
//! in_range(I, C), addend(C, X))` is refused: val, value and addend read each
//! other as relations, though no cell reads itself. A component of relations
//! whose only strict edges are aggregates' is ranked as one round instead
//! (`data_demotable`), and what the rank does not say is read off the data,
//! once, when the round is reached and every relation below it is closed:
//!
//! - a NODE is a pattern over a relation of the component (`val(n3, _)`, a
//!   `_` for a position nothing bound) or a CORRELATION of one aggregate
//!   element, the cell it seals: `(rule, at, the values of the shared
//!   variables bound before it)`. Its edges are what it reads of the
//!   component: a pattern's are the premises of each rule that could conclude
//!   it, with every premise of a relation OUTSIDE the component matched
//!   against the store (closed) and read first, so a key a closed relation
//!   binds is a constant, and with a premise of the component binding nothing
//!   (`_`); a correlation's are the premises of its inner body, read the same
//!   way;
//! - a correlation seals only after every correlation it reaches has: its
//!   LAYER is one more than the greatest among those it reaches without
//!   passing another, 0 for none, and each layer is released together
//!   (`ds_released`), its rules fired, and the news propagated before the
//!   next is;
//! - a cycle through a correlation is a cycle in the data and refused,
//!   naming it.
//!
//! WHY A SEALED CELL NEVER GAINS A MEMBER. A member of the cell is a solution
//! of its inner body, read over the final store. Suppose a fact it reads were
//! derived after the seal. Its derivation tree has leaves in closed relations
//! and cells of the component as the only non-monotone steps, and every rule
//! instance in it is covered by an edge, because a premise outside the
//! component is matched against facts that never change in this round and one
//! inside it is a `_`, which is wider than any value. So each cell in the tree
//! is reached from the correlation, sealed before it, and its conclusions
//! propagated, which is every fact the tree needs: the fact was derived
//! before the seal, or it has no such tree. A premise the walk cannot decide
//! (a builtin over a value of the component) is read as holding, which only
//! adds edges; a negation of the component inside the body is read as a premise; an edge too many can make a cycle that is not
//! there, and never hides one that is. What the walk cannot key at all, a
//! correlation bound by a premise of the component, is refused as such.
//!
//! A HOLE is carried across each layer (`ds_carry`): what a fault left out of a
//! relation of the component reaches the correlations above by the carry the
//! levels already do, with the component taken as closed, which can only leave
//! more unknown, never less. An aggregate element of the component is not read
//! by that carry as a rule fired too early: its correlations are sealed
//! after, by the walk's order.
use super::*;

/// A component of relations taken by data: the relations, the round they are
/// ranked in, and the aggregate elements, `(rule, at)`, whose correlations are
/// released by layer.
pub(super) struct DsComp {
    pub rels: HashSet<Sym>,
    pub round: i64,
    pub elems: Vec<(Sym, u32)>,
}

/// A correlation of an aggregate element: `(rule, at, shared values)`.
pub(super) type AggKey = (Sym, u32, Box<[Term]>);


#[derive(Default)]
struct Graph {
    nodes: Vec<Node>,
    ids: HashMap<Node, usize>,
    succ: Vec<Vec<usize>>,
}

impl Graph {
}

impl Eval {
    /// The peel that ranks each component of a stalled one `data_demotable`
    /// finds as a round, with the components recorded for the evaluation; none
    /// when there is no such component or the program stalls anyway.
    pub(super) fn take_data_components(&mut self, stalled: &Peel, lats: &[Sym], dom_edges: &[(Sym, Sym)]) -> Option<Peel> {
        let barred = |rel: Sym| {
            brk!("ds_barred_ignored" => false; self.books.is_node(rel)
                || self.lat.is_cell(rel)
                || self.carried.contains_key(&rel)
                || self.demand.on(rel)
                || self.lat.algebra(rel).count.is_some()
                || self.lat.algebra(rel).count_of.is_some()
                || self.rules.iter().any(|r| r.clause.head.rel == rel && (r.has_thr || r.lat_close.is_some() || !r.lattice_outer.is_empty())))
        };
        let (demote, mut comps) = data_demotable(stalled, &barred);
        if demote.is_empty() {
            return None;
        }
        let again = peel_rounds(&self.rules, &self.v, &self.books, lats, dom_edges, &demote);
        if again.stalled {
            return None;
        }
        comps.sort_by(|a, b| {
            let least = |s: &HashSet<Sym>| s.iter().map(|r| self.h.name(*r).to_string()).min_by(|x, y| cmp_js(x, y)).unwrap_or_default();
            cmp_js(&least(a), &least(b))
        });
        // two components of one round are run the one that reads the other last: what it reads is
        // closed only when that one has run
        let deps = self.rel_deps();
        let mut ordered: Vec<HashSet<Sym>> = Vec::new();
        while !comps.is_empty() {
            let reads_another = |i: usize| (0..comps.len()).any(|j| j != i && comps[i].iter().any(|a| comps[j].iter().any(|b| reaches_in(&deps, *a, *b))));
            let first = (0..comps.len()).find(|i| !reads_another(*i)).unwrap_or(0);
            ordered.push(comps.remove(first));
        }
        for rels in ordered {
            let round = rels.iter().filter_map(|r| again.round.get(r)).copied().next().unwrap_or(0);
            let elems: Vec<(Sym, u32)> = again
                .demoted
                .iter()
                .filter(|(rid, _)| self.rule_of(*rid).is_some_and(|r| rels.contains(&r.clause.head.rel)))
                .copied()
                .collect();
            self.ds.elems.extend(elems.iter().copied());
            self.ds.comps.push(Rc::new(DsComp { rels, round, elems }));
        }
        Some(again)
    }




    /// `s` with the shared variables of `a` bound as the key `key` of a correlation says: the correlation, then
    /// each group a rule bound (`ds_any` for one it did not).
    fn ds_bind(&mut self, a: &Agg, plan: &AggPlan, key: &[Term]) -> Option<Subst> {
        let any = Term::atom(self.h.intern(ds_any_name()));
        let mut s = Subst::new();
        for (n, i) in plan.corr.iter().enumerate() {
            s = unify(&self.h, Term::var(a.shared[*i]), key[n], &s)?;
        }
        for (n, i) in plan.group.iter().enumerate() {
            let t = key[plan.corr.len() + n];
            if t != any {
                s = unify(&self.h, Term::var(a.shared[*i]), t, &s)?;
            }
        }
        Some(s)
    }



    fn agg_of(&self, r: &ERule, k: &AggKey) -> Option<(Box<Agg>, Rc<AggPlan>)> {
        let a = r.plan.iter().find_map(|b| match b {
            BodyElem::Agg(a) if a.at == k.1 => Some(a.clone()),
            _ => None,
        })?;
        Some((a, self.agg_plans.get(&(k.0, k.1)).cloned()?))
    }

    fn cmp_agg_keys(&self, a: &AggKey, b: &AggKey) -> std::cmp::Ordering {
        cmp_js(self.h.name(a.0), self.h.name(b.0)).then(a.1.cmp(&b.1)).then(cmp_js(&tuple_text(&self.h, &a.2), &tuple_text(&self.h, &b.2)))
    }




    /// `(head, op, inner)` of an element, as the refusals name it: the head of
    /// its rule, the operation, and the first relation of the component it reads.
    fn ds_element(&self, rid: Sym, at: u32, comp: &DsComp) -> (String, &'static str, String) {
        let r = self.rule_of(rid).expect("a rule of the component");
        let a = r.clause.body.iter().find_map(|b| match b {
            BodyElem::Agg(a) if a.at == at => Some(a.clone()),
            _ => None,
        });
        let inner = a
            .as_ref()
            .and_then(|a| a.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel).find(|x| comp.rels.contains(x)))
            .map_or_else(String::new, |x| self.h.name(x).to_string());
        (self.h.name(r.clause.head.rel).to_string(), a.map_or("an aggregate", |a| a.op.name()), inner)
    }


    fn ds_op(&self, r: &ERule, at: u32) -> &'static str {
        r.clause.body.iter().find_map(|b| match b {
            BodyElem::Agg(a) if a.at == at => Some(a.op.name()),
            _ => None,
        })
        .unwrap_or("an aggregate")
    }



    /// Which of `body` is read next under `s`: a premise outside the component
    /// first, for it binds what the patterns after it name; then a builtin that
    /// can be decided; then the first, in the rule's plan.
    fn ds_pick(&mut self, comp: &DsComp, body: &[&BodyElem], s: &Subst) -> usize {
        if let Some(i) = body.iter().position(|b| matches!(b, BodyElem::Pos(l) if !comp.rels.contains(&l.rel))) {
            return i;
        }
        for (i, b) in body.iter().enumerate() {
            if matches!(b, BodyElem::Bi { op, l, r } if self.ds_decides(*op, *l, *r, s)) {
                return i;
            }
        }
        0
    }


    /// A builtin the walk can decide, decided: what it cannot, because a value
    /// of the component stands in it, holds. A fault it makes is no fault of
    /// the evaluation.
    fn ds_builtin(&mut self, op: Sym, l: Term, r: Term, s: &Subst) -> Result<Vec<Subst>, Halt> {
        if !self.ds_decides(op, l, r, s) {
            return Ok(vec![s.clone()]);
        }
        let saved = (self.steps, self.fault, self.fault_count, self.last_fault, self.shrug.last_fault_rule);
        let out = self.eval_builtins(op, l, r, s, None);
        (self.steps, self.fault, self.fault_count, self.last_fault, self.shrug.last_fault_rule) = saved;
        out
    }

    /// The solutions of an aggregate that reads closed relations only, under `s`, none of it kept: what a
    /// correlation or a key of the rest of the rule is bound to. Nothing when its correlation is not bound yet.
    fn ds_agg_closed(&mut self, rid: Sym, a: &Agg, s: &Subst) -> Result<Vec<Subst>, Halt> {
        let plan = self.agg_plans.get(&(rid, a.at)).cloned().ok_or_else(|| Halt::Bug("an aggregate with no plan".into()))?;
        for i in &plan.corr {
            let t = resolve(&mut self.h, Term::var(a.shared[*i]), s);
            if !self.h.is_ground(t) {
                return Ok(vec![s.clone()]);
            }
        }
        let saved = (self.steps, self.rows, self.peak_rows, self.fault, self.fault_count, self.last_fault, self.shrug.last_fault_rule);
        let out = self.agg_premise(rid, a, s, 0, false);
        (self.steps, self.rows, self.peak_rows, self.fault, self.fault_count, self.last_fault, self.shrug.last_fault_rule) = saved;
        Ok(out?.into_iter().map(|(s2, _)| s2).collect())
    }

    /// Whether the operands a builtin needs are known under `s`.
    fn ds_decides(&mut self, op: Sym, l: Term, r: Term, s: &Subst) -> bool {
        let (lt, rt) = (resolve(&mut self.h, l, s), resolve(&mut self.h, r, s));
        let (gl, gr) = (self.h.is_ground(lt), self.h.is_ground(rt));
        if op == self.v.op_is || (op == self.v.op_in) { gr } else if op == self.v.op_eq { true } else { gl && gr }
    }
}

impl DsState {
    /// Whether the correlation `mk` of a data-stratified element may be read
    /// now: it has been released.
    pub(super) fn ds_gate(&self, h: &Heap, mk: &AggKey) -> Result<bool, Halt> {
        if self.firing.is_some_and(|(r, at)| mk.0 == r && mk.1 < at) && self.layer.contains(mk) {
            return Ok(false);
        }
        if !self.released.contains(mk) {
            if self.done.contains(&(mk.0, mk.1)) {
                return Err(Halt::Bug(format!(
                    "a correlation of {} was met that the data walk never reached",
                    h.name(mk.0)
                )));
            }
            return Ok(false);
        }
        Ok(true)
    }

}
