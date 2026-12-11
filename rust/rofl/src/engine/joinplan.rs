//! DELTA-FIRST JOIN PLANS (f_costly_rules_are_shapes, w_cmp_delta_first).
//!
//! A rule fired on the news of premise `i` used to solve its premises in
//! written order and keep, at `i`, only the rows that are news: every premise
//! before `i` was joined in full each round, news or not. This is the
//! semi-naive rewrite with the news where it is cheapest to start. For each
//! rule and each premise position `i`, the firing `Δ_i` reads the news at `i`
//! and the whole store at every other premise, which is what the written-order
//! firing reads; only the ORDER of the join differs, so the solutions are the
//! same set (a solution with news at two premises is found at both positions,
//! as it always was, and concluded once).
//!
//! THE ORDER: the news premise first, then, greedily, the premise whose
//! estimated matches per partial solution are fewest given what is bound
//! (a premise bound by nothing is a cross product and costs its rows); a
//! negation as soon as every variable it shares with the rest of the rule is
//! bound. The head is ground under any such order, since every positive
//! premise is placed.
//!
//! THE ESTIMATE: for a premise, the rows that hold its constants and the
//! distinct values of the positions already bound, read off the rows
//! (`Store::probe_stats`, one pass over the rows, cached, recomputed when the
//! relation has doubled, or was empty and is not, or the reverse). Matches per binding are rows/distinct; with nothing bound, rows.
//! The same model costs the written-order firing (premises before `i` in full;
//! at `i`, the cheaper of an index narrowing and the news) and the delta-first
//! one (the news, then the order above), and the delta-first plan is taken for
//! a firing only when its cost for THIS many news rows is below the written
//! one by `MARGIN` (an average fan-out is not what a bound value finds). A
//! large delta, or a cheap prefix, keeps today's plan. A firing over the whole
//! store, with no news (each rule's first), is ordered the same way from
//! nothing bound, and needs a larger gain (`MARGIN_FULL`).
//!
//! WHICH RULES: those that neither read nor conclude a lattice cell (a cell
//! withdraws what a firing read, and improves in the order its candidates
//! arrive), and not an aggregate, threshold, closure or demand rule.
//! A builtin is a wall: every element written before it is placed before it
//! and none written after it, so the partial solutions that reach it, and the
//! holes it makes, are the written order's; the order moves only between two
//! builtins, and a news premise after a builtin keeps the written order. A rule concluding `@next` is kept in written order unless the
//! store is unordered: in the engine's order the first firing to stage a fact
//! is its witness, and the solutions' order is the written one.
//!
//! Nor while an unknown spreads: a negation an unknown leaves undecided
//! records where it was met and the bindings it was met with, and the rest
//! of the body is solved around them in written order (`poison_solve`); from
//! a reordered prefix that is another set of solutions. A premise whose
//! perspective is a variable stays where that variable is bound, or not, as
//! written: unbound, it does not range over the kernel's books.
//!
//! WALLS. A wall's cut moves with the engine: a plan does more for the same
//! budget. A plan that outgrows the space is solved again in written order
//! (`fire_planned`, `Halt::Overrun`), which also does more for the same budget.
//!
//! The premises of a solution are put back in written order before it is
//! concluded, so a witness is the one the written order would have built.

use super::*;
use super::cost::prem_key;

pub(super) struct DeltaPlan {
    pub(super) body: Rc<[BodyElem]>,
    /// `perm[k]` is the position in `ERule::plan` of `body[k]`.
    pub(super) perm: Vec<usize>,
    /// Estimated cost of the whole firing per news row.
    unit: f64,
    /// The written-order firing: rows touched by the premises before `i`, the
    /// partial solutions that reach `i`, matches per solution at `i` and the
    /// rows of its relation, and the cost per solution of the premises after.
    pre: f64,
    cur: f64,
    fan: f64,
    rows_i: f64,
    tail: f64,
    /// The relations the estimates read and their size when they were made.
    watch: Vec<(Sym, Option<Sym>, usize)>,
    /// The order is a plan fact's (`planned_order`), taken whatever the estimate says.
    pub(super) given: bool,
}

#[derive(Clone)]
pub(super) enum Slot {
    No,
    Plan(Rc<DeltaPlan>),
}

impl Eval {


    /// A rule that concludes into a lattice cell or reads one, under a negation or an aggregate too, or a cell carried
    /// across a tick: a cell improves in the order its candidates arrive and withdraws what a firing read.
    fn touches_lattice(&self, r: &ERule) -> bool {
        let lat = |rel: Sym| self.lat.is_cell(rel) || self.lat.algebra(rel).join_of.is_some() || self.carried.contains_key(&rel);
        lat(r.clause.head.rel) || r.lat_close.is_some() || !r.lattice_outer.is_empty() || r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| lat(l.rel))
    }

    /// Why `r` is kept in written order, or None where a delta-first plan may be built for it (`written_order[profile]`).
    pub(super) fn written_order_reason(&self, r: &Rc<ERule>) -> Option<&'static str> {
        if self.naive {
            return Some("naive");
        }
        if self.lat.has_cells() && self.touches_lattice(r) {
            return Some("lattice");
        }
        if r.has_agg {
            return Some("aggregate");
        }
        if r.has_thr {
            return Some("threshold");
        }
        if r.has_demand_prem {
            return Some("demand");
        }
        if self.clo.closure_of.contains_key(&r.id) {
            return Some("closure");
        }
        if r.clause.head.temporal == Temporal::Next && !self.store.unordered {
            return Some("next");
        }
        if r.plan.len() < 2 {
            return Some("one_premise");
        }
        for b in r.plan.iter() {
            match b {
                BodyElem::Pos(_) => {}
                BodyElem::Neg(l) if self.demand.on(l.rel) => return Some("negated_demand"),
                BodyElem::Neg(_) => {}
                BodyElem::Bi { .. } => {}
                BodyElem::Agg(_) => return Some("aggregate_premise"),
            }
        }
        None
    }




    /// The written position (from 1, as `premise_lit` counts) of `r`'s plan element `j`, and back.
    pub(super) fn written_pos(&self, r: &ERule, j: usize) -> Option<usize> {
        let key = prem_key(&r.plan[j])?;
        r.clause.body.iter().position(|b| prem_key(b) == Some(key)).map(|k| k + 1)
    }



}

impl AddState {

    /// The counts `delta_stat` took, kept with a volume: an edit to a world opened from disk plans from them instead
    /// of counting each relation it reaches again, whole.
    pub(crate) fn write_stats(&self, w: &mut crate::arena::VolW) {
        let mut ks: Vec<&Vec<u64>> = self.delta_stats.keys().collect();
        ks.sort_unstable();
        let mut flat: Vec<u64> = Vec::new();
        for k in ks {
            let (then, rows, d) = self.delta_stats[k];
            flat.push(k.len() as u64);
            flat.extend(k);
            flat.extend([then as u64, rows as u64, d as u64]);
        }
        w.arena(&flat);
    }

    pub(crate) fn read_stats(&mut self, r: &mut crate::arena::VolR) -> Result<(), String> {
        let flat = r.arena::<u64>()?;
        let mut i = 0;
        while i < flat.len() {
            let n = flat[i] as usize;
            let k = flat.get(i + 1..i + 1 + n + 3).ok_or("a volume's planner counts are cut short")?;
            self.delta_stats.insert(k[..n].to_vec(), (k[n] as usize, k[n + 1] as usize, k[n + 2] as usize));
            i += 1 + n + 3;
        }
        Ok(())
    }
}

