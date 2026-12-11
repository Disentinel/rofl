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

struct Stat {
    rows: f64,
    fan: f64,
}

impl Eval {


    /// Rows a premise's relation holds, for the planner: a closure answered from its tree holds its pairs.
    fn len_est(&self, rel: Sym, persp: Option<Sym>) -> usize {
        match self.vc.vclosure_for(rel) {
            Some(ci) => match self.store.tree_sizes.as_ref().and_then(|z| z.get(&ci)) {
                Some(z) if self.vc.vlen(ci) == 0 => z[0] as usize,
                _ => self.vc.vlen(ci),
            },
            None => self.store.rel_len_est(rel, persp),
        }
    }

    fn delta_eligible(&self, r: &Rc<ERule>) -> bool {
        self.written_order_reason(r).is_none()
    }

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

    /// The variable sets a builtin can run from: one fully bound among them, it holds or binds the rest (`is` and `in`
    /// read their right side, `=` either side, a comparison both).
    fn bi_needs(&self, b: &BodyElem) -> Vec<Vec<Sym>> {
        let BodyElem::Bi { op, l, r } = b else { return Vec::new() };
        let (mut lv, mut rv) = (Vec::new(), Vec::new());
        self.h.vars_of(*l, &mut lv);
        self.h.vars_of(*r, &mut rv);
        if *op == self.v.op_eq {
            vec![lv, rv]
        } else if *op == self.v.op_is || *op == self.v.op_in {
            vec![rv]
        } else {
            lv.extend(rv);
            vec![lv]
        }
    }


    /// `Store::probe_stats`, read off one pass over all the constants of a premise's shape once a second constant of
    /// it is asked while its rows stand as they were counted.
    fn probe_counted(&mut self, rel: Sym, persp: Option<Sym>, cpos: &[usize], cvals: &[Term], vpos: &[usize]) -> (usize, usize) {
        if !(1..=2).contains(&cpos.len()) {
            return self.store.probe_stats(&self.h, rel, persp, cpos, cvals, vpos);
        }
        let at = (cvals[0].bits(), cvals.get(1).map_or(0, |t| t.bits()));
        let stamp = self.store.rows_stamp(rel, persp);
        let g = self.add.delta_groups.entry((rel, persp, cpos.to_vec(), vpos.to_vec())).or_default();
        if g.stamp != stamp {
            *g = super::DeltaGroups { stamp, ..Default::default() };
        }
        if let Some(counts) = &g.counts {
            return counts.get(&at).copied().unwrap_or((0, 1));
        }
        g.misses += 1;
        if g.misses < 2 {
            return self.store.probe_stats(&self.h, rel, persp, cpos, cvals, vpos);
        }
        let counts = self.store.probe_groups(&self.h, rel, persp, cpos, vpos);
        let got = counts.get(&at).copied().unwrap_or((0, 1));
        g.counts = Some(counts);
        got
    }



    /// The written position (from 1, as `premise_lit` counts) of `r`'s plan element `j`, and back.
    pub(super) fn written_pos(&self, r: &ERule, j: usize) -> Option<usize> {
        let key = prem_key(&r.plan[j])?;
        r.clause.body.iter().position(|b| prem_key(b) == Some(key)).map(|k| k + 1)
    }

    fn plan_pos(&self, r: &ERule, k: usize) -> Option<usize> {
        let key = prem_key(r.clause.body.get(k.checked_sub(1)?)?)?;
        r.plan.iter().position(|b| prem_key(b) == Some(key))
    }

    /// THE ORDER A PLAN FACT GIVES: `plan[fixpointplan](R, At, Order)`, At the written position of the news premise (0 the
    /// firing over the whole store) and Order the written positions of every premise, from 1 (docs/cli.md, *The plan as
    /// facts*). The engine takes the order as it is, whatever its own estimate says, once it holds up (whether to fire
    /// from the news in that order or in the written one stays its choice, `order_unit`): every premise once, the
    /// news first, a negation after what binds the variables it shares, a builtin after one of the sets that run it and
    /// where the written order has it (a builtin is a wall, so the holes it makes stay the written order's). A fact that
    /// does not hold up is left alone and the greedy order is built; a rule kept in written order reads none.
    pub(super) fn planned_order(&mut self, r: &Rc<ERule>, at: Option<usize>) -> Option<Vec<usize>> {
        let (rel, book) = (self.h.intern("plan"), self.h.intern("fixpointplan"));
        let want_at = match at {
            Some(i) => self.written_pos(r, i)? as i64,
            None => 0,
        };
        let mut order: Option<Vec<usize>> = None;
        for f in self.store.rel_persp(&self.h, rel, book) {
            let args = self.store.args(f).to_vec();
            if args.len() != 3 || args[0].as_atom() != Some(r.id) || args[1].as_int() != Some(want_at) {
                continue;
            }
            let (mut ks, mut t) = (Vec::new(), args[2]);
            loop {
                match t.kind() {
                    TermK::Func(i) if self.h.name(self.h.fname(i)) == "$cons" => {
                        ks.push(usize::try_from(self.h.fargs(i)[0].as_int()?).ok()?);
                        t = self.h.fargs(i)[1];
                    }
                    TermK::Atom(a) if self.h.name(a) == "$nil" => break,
                    _ => return None,
                }
            }
            order = ks.iter().map(|&k| self.plan_pos(r, k)).collect();
            break;
        }
        let order = order?;
        let plan = &r.plan;
        let mut seen = vec![false; plan.len()];
        for &j in &order {
            if seen[j] {
                return None;
            }
            seen[j] = true;
        }
        if seen.iter().any(|s| !s) || at.is_some_and(|i| order.first() != Some(&i)) {
            return None;
        }
        let vars_of = |h: &Heap, b: &BodyElem| {
            let mut v = Vec::new();
            b.vars(h, &mut v);
            v
        };
        let mut head_vars = Vec::new();
        for a in &r.clause.head.args {
            self.h.vars_of(*a, &mut head_vars);
        }
        let all_vars: Vec<Vec<Sym>> = plan.iter().map(|b| vars_of(&self.h, b)).collect();
        let mut bound: Vec<Sym> = Vec::new();
        for (n, &j) in order.iter().enumerate() {
            match &plan[j] {
                BodyElem::Neg(_) => {
                    let local = |v: &Sym| !head_vars.contains(v) && all_vars.iter().enumerate().all(|(k, vs)| k == j || !vs.contains(v));
                    if !all_vars[j].iter().all(|v| bound.contains(v) || local(v)) {
                        return None;
                    }
                }
                BodyElem::Bi { .. } => {
                    if !self.bi_needs(&plan[j]).iter().any(|ns| ns.iter().all(|v| bound.contains(v))) {
                        return None;
                    }
                    if order[..n].iter().any(|&k| k > j) || order[n + 1..].iter().any(|&k| k < j) {
                        return None;
                    }
                }
                BodyElem::Pos(_) | BodyElem::Agg(_) => {}
            }
            for v in &all_vars[j] {
                if !bound.contains(v) {
                    bound.push(*v);
                }
            }
        }
        Some(order)
    }



    /// `r`'s premises at `keep` solved from each of `seeds`: in `order` (`bound_order`), else as written; each solution's premises
    /// put back in the order of `keep`, as the written order would have found them.
    pub(super) fn solve_bound(&mut self, r: &Rc<ERule>, keep: &[usize], order: Option<&[usize]>, seeds: Vec<Subst>) -> Result<Vec<Sol>, Halt> {
        let Some(o) = order else {
            let plan: Vec<BodyElem> = keep.iter().map(|&j| r.plan[j].clone()).collect();
            return self.solve_seeds_as(r, &plan, seeds);
        };
        let body: Vec<BodyElem> = o.iter().map(|&j| r.plan[j].clone()).collect();
        let mut sols = self.solve_seeds_as(r, &body, seeds)?;
        for sol in &mut sols {
            let mut prems = sol.prems.clone();
            for (k, j) in o.iter().enumerate() {
                prems[keep.binary_search(j).unwrap()] = sol.prems[k];
            }
            sol.prems = prems;
        }
        Ok(sols)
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

