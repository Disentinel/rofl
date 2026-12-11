//! THE ADDITION PATH: base facts and rules enter an evaluated world and it is
//! brought to what a fresh evaluation of the whole program would hold, without
//! clearing what it derived (f_the_owner_settles_walls_promises_and_incremental,
//! point 3). The counterpart of the retraction path (`delta.rs`), and built on
//! its machinery.
//!
//! WHAT CHANGES. The relations of the added facts and the heads of the added
//! rules GROW; so does, through every rule that reads one of them, its head
//! (`grow`). A fact asserted where it was derived is an addition too: it is
//! base now, its height a base fact's, and what rests on it may lie lower.
//!
//! LEVEL BY LEVEL (`fine_levels`, DRed over the levels of the stratified
//! program): the news of every level below fires each level semi-naively, an
//! added rule that is plain or negates fires whole at its level; a rule that
//! reads what grew only under a negation keeps its facts and loses the firings
//! a new fact blocks, a fact that lost one goes whole with what rests on it and
//! is derived again from what holds, a fact gone for good makes a negation over
//! it hold; a rule that aggregates what grew (or a threshold, a moved round, a
//! negation that cannot be bound) is sealed again whole at its level and its
//! readers fed its change. AFTER THE REST, through the retraction path's
//! machinery: an order lattice the change reaches, what calls made to a relation
//! answered on demand, and what negates or aggregates those (`dirty`, `again`).
//! A rule staged `@next` from what changed stages again (`restage`), over cells
//! sealed again where it aggregates.
//!
//! THE STATE IS A SET OF FACTS AND, PER FACT, THE SET OF ITS FIRINGS, and the
//! witness printed is the least by height and signature (`Store::witness_of`),
//! so the order the delta fires in is not observable, except where a cell keeps
//! its members by height and canonical order, which a seal again takes as an
//! evaluation takes them.
//!
//! WHAT IT REFUSES, every reason in a fixed order (`addition_refusals`,
//! `add_worked_out`, `prep_moves`), and the world is then evaluated again from
//! its facts: not evaluated, cut by a wall, a later tick, well-founded, a hole or
//! a shrug reader, a lattice beside a relation answered on demand, a ledger
//! reader, a component stratified by its data, a join, widening, counting tag or
//! dominance reached, a staged fact two firings reach, a world that keeps no
//! witness beyond the monotone part, and for added rules a program whose
//! preparation moves more than the rules it runs.
use super::meter::{self, Count};
use crate::store::Prem;
use super::*;

/// What an addition did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddDelta {
    /// base facts added
    pub facts: usize,
    /// rules added, fired whole over the store
    pub rules: usize,
    /// rules fired semi-naively from the news
    pub monotone: usize,
    /// rules that read what grew under a negation or an aggregate (or added ones that negate or aggregate), reset
    pub stacked_rules: usize,
    /// cells of those rules, sealed again
    pub stacked_cells: usize,
    /// facts taken out: those of the reset rules' heads and what rested on them
    pub withdrawn: usize,
    /// rules fired again whole over what stands
    pub refired: usize,
    /// rules staged `@next` from what changed, fired again
    pub restaged: usize,
    /// rules that read what grew only under a negation, kept: the firings a new fact blocks are withdrawn
    pub negated: usize,
    /// facts taken out because a firing of theirs was withdrawn, or what they rested on went, through each other
    pub overdeleted: usize,
    /// of those, derived again from what holds
    pub rederived: usize,
    /// facts that lost a firing and kept another standing on what stays: not overdeleted
    pub kept: usize,
    /// relations a hole or a shrug may move that the change reached, evaluated again after the rest
    pub holed: usize,
}

/// A negated premise over a relation that grew, as the fine path reads it: its place in the plan, and the places of
/// its arguments a new fact binds (a variable the rest of the rule never names matches anything and binds nothing).
struct NegAt {
    at: usize,
    lit: Lit,
    binds: Vec<usize>,
    persp: bool,
}

/// What preparation decided that an added rule may move (`prep_mark`, `prep_moves`).
pub struct PrepMark {
    rules: HashMap<Sym, (String, bool)>,
    lattices: Vec<Sym>,
    subs: Vec<(Sym, Vec<Sym>)>,
    demand: Vec<Sym>,
    late: Vec<Sym>,
    shrugs: Vec<Sym>,
    decl: (bool, bool, bool),
    functions: Vec<crate::structure::Function>,
    trees: Vec<crate::structure::Tree>,
    closures: Vec<Sym>,
    cone: Option<Vec<Sym>>,
    carried: Vec<Sym>,
}

fn reads(r: &ERule, set: &HashSet<Sym>) -> (bool, bool) {
    let (mut any, mut inner) = (false, false);
    fn walk(b: &BodyElem, deep: bool, set: &HashSet<Sym>, any: &mut bool, inner: &mut bool) {
        match b {
            BodyElem::Pos(l) | BodyElem::Neg(l) if set.contains(&l.rel) => {
                *any = true;
                *inner |= deep || matches!(b, BodyElem::Neg(_));
            }
            BodyElem::Agg(a) => a.body.iter().for_each(|x| walk(x, true, set, any, inner)),
            _ => {}
        }
    }
    for b in &r.clause.body {
        walk(b, false, set, &mut any, &mut inner);
    }
    (any, inner)
}

fn sorted(mut v: Vec<Sym>) -> Vec<Sym> {
    v.sort_unstable();
    v.dedup();
    v
}

/// How an addition fires again what it changes, as the planner sorts the rules: the lattices and calls it reaches, the
/// rules by how they fire, and what is derived again after the rest.
#[derive(Default)]
struct Plan {
    lats: HashSet<Sym>,
    joins: HashSet<Sym>,
    call_rels: HashSet<Sym>,
    reset: HashSet<Sym>,
    keyable: HashSet<Sym>,
    mono: Vec<Rc<ERule>>,
    negs: Vec<(Rc<ERule>, Vec<NegAt>)>,
    new_plain: Vec<Rc<ERule>>,
    recompute: Vec<Rc<ERule>>,
    reset_after: HashSet<Sym>,
    again: Vec<Rc<ERule>>,
    skip: HashSet<Sym>,
    dirty: HashSet<Sym>,
    staged: Vec<Rc<ERule>>,
    unstage: HashSet<Sym>,
}

/// What the fine path carries from level to level: the news, the facts withdrawn and not yet derived again, the facts
/// gone by relation, the level of each rule, and the rules by head.
struct Fine {
    news: Front,
    touched: HashSet<FactId>,
    over: HashSet<FactId>,
    over_base: HashSet<FactId>,
    gone: HashMap<Sym, Vec<FactId>>,
    lvl: HashMap<Sym, i64>,
    by_head: HashMap<Sym, Vec<Rc<ERule>>>,
    retracting: bool,
}

/// One level as the fine path settles it: its rules in order, and what it derives whole before its rounds.
struct LevelRun {
    rules: Vec<Rc<ERule>>,
    held: HashSet<FactId>,
    heads: HashSet<Sym>,
    into: Vec<Rc<ERule>>,
    here: Vec<Rc<ERule>>,
}

impl Eval {
    /// What preparation decided, beside the rules, that an added rule could move.
    pub fn prep_mark(&self) -> PrepMark {
        PrepMark {
            rules: self.rules.iter().map(|r| (r.id, (r.canon.clone(), r.safe))).collect(),
            lattices: sorted(self.lat.cell_rels().collect()),
            // (a dominance rule added to a relation already subsumptive is a declaration changed too)
            subs: {
                let mut v: Vec<(Sym, Vec<Sym>)> = self.lat.subs().map(|(r, x)| (r, sorted(x.doms.iter().map(|(d, _)| d.id).collect()))).collect();
                v.sort_unstable();
                v
            },
            demand: sorted(self.demand.rels.iter().map(|(r, _)| *r).collect()),
            late: sorted(self.answer.late.clone()),
            shrugs: sorted(self.shrug_readers.iter().copied().collect()),
            decl: (self.well_founded, self.prov.no_provenance, self.prov.no_witness),
            functions: self.ds.functions.clone(),
            trees: self.ds.trees.clone(),
            closures: self.vc.vclosures.iter().map(|c| c.rel).collect(),
            cone: self.cone.as_ref().map(|c| sorted(c.iter().copied().collect())),
            carried: sorted(self.carried.values().copied().collect()),
        }
    }

    /// WHAT A NEW PROGRAM MOVES BEYOND THE RULES IT ADDS: the rules to fire whole (those added, and those now
    /// answered on demand or no longer), the relations whose facts a call made (answered on demand before or now),
    /// and every reason the addition is not worked out as a delta (an old rule changed or gone is one). A function or
    /// a tree declared derives nothing itself: its promise is judged over its whole relation after the delta
    /// (`check_promises_added`), and a tree's closure is engaged over its edges (`reprepare_keeping_trees`).
    pub fn prep_moves(&mut self, was: &PrepMark) -> (Vec<Sym>, Vec<Sym>, Vec<&'static str>) {
        let now = self.prep_mark();
        let mut out = Vec::new();
        if was.functions.iter().any(|f| !now.functions.contains(f)) || was.trees.iter().any(|t| !now.trees.contains(t)) {
            out.push("a function or tree declaration left the world");
        }
        self.ds.unjudged.extend(now.functions.iter().filter(|f| !was.functions.contains(f)).cloned());
        self.ds.unjudged_trees.extend(now.trees.iter().filter(|t| !was.trees.contains(t)).cloned());
        if was.rules.iter().any(|(id, (canon, _))| now.rules.get(id).map(|x| &x.0) != Some(canon)) {
            out.push("a rule of the world changed or left it");
        }
        if was.decl != now.decl {
            out.push("a declaration the evaluation reads changed");
        }
        if was.lattices != now.lattices || was.subs != now.subs || was.carried != now.carried {
            out.push("a lattice, tag or dominance declaration changed");
        }
        if was.late != now.late && self.mode == Mode::Strata || was.shrugs != now.shrugs {
            out.push("the rules fired late or after the shrugs changed");
        }
        if was.cone.is_none() && now.cone.is_some() {
            out.push("the world started running a cone of asks");
        }
        let demand_moved: HashSet<Sym> = was.demand.iter().chain(&now.demand).copied().filter(|r| was.demand.contains(r) != now.demand.contains(r)).collect();
        // a rule reading a closure declared since read none of its rows: it fires whole, as an added rule does, where
        // what it concluded without them stands (it reads them positively, outside an aggregate)
        let declared: HashSet<Sym> = now.closures.iter().copied().filter(|c| !was.closures.contains(c)).collect();
        if self.rules.iter().any(|r| was.rules.contains_key(&r.id) && reads(r, &declared).1) {
            out.push("a rule read a closure declared since under a negation or an aggregate");
        }
        let fresh = |r: &ERule| match was.rules.get(&r.id) {
            None => true,
            Some((_, safe)) => *safe != r.safe || reads(r, &declared).0,
        };
        let mut added: Vec<Sym> = self.rules.iter().filter(|r| fresh(r)).map(|r| r.id).collect();
        added.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        let called = if demand_moved.is_empty() { Vec::new() } else { sorted(was.demand.iter().chain(&now.demand).copied().collect()) };
        (added, called, out)
    }

    /// THE ROUNDS AGAIN, for a program with added rules: the levels the added rules fire at, and the relations whose
    /// round moved, which a cell sealed over one names in its seals.
    fn rerank(&mut self) -> Result<HashSet<Sym>, &'static str> {
        if self.mode != Mode::Rounds {
            return Err("the world is ranked by strata, not rounds");
        }
        let lats: Vec<Sym> = self.lat.cell_rels().collect();
        let dom_edges: Vec<(Sym, Sym)> = self.lat.subs().flat_map(|(p, x)| x.reads.iter().map(move |b| (p, *b))).collect();
        self.refresh_books();
        let peel = peel_rounds(&self.rules, &self.v, &self.books, &lats, &dom_edges, &HashSet::new());
        if peel.stalled {
            return Err("the program is ranked only by its data, or not at all");
        }
        let round: HashMap<Sym, u32> = self.books.rounds(&peel.round);
        let moved: HashSet<Sym> = self.round_of.keys().chain(round.keys()).copied().filter(|k| self.round_of.get(k).unwrap_or(&0) != round.get(k).unwrap_or(&0)).collect();
        self.round_of = round;
        self.derived_rels = self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next).map(|r| r.clause.head.rel).collect();
        Ok(moved)
    }

    /// A WORLD OPENED EVALUATED (`crate::image`) holds what the evaluation derived but not what it ranked: the rounds are
    /// peeled again from the program. What the image does not carry leaves the world to be evaluated again: a program
    /// ranked only by its data, the cells of a lattice, and the firings a sealed world solves again for `why`.
    pub fn after_open(&mut self, lattices: Vec<super::Tok>) {
        if self.store.dirty {
            return;
        }
        self.note_whole();
        self.round_of.clear();
        if self.rerank().is_err() || !self.lat.restore_lattices(&self.h, &mut self.store, lattices) {
            self.store.dirty = true;
        } else {
            self.restore_cells();
        }
    }

    /// A sealed world solves a firing again for `why` and finds each aggregate's cells by correlation, as the
    /// evaluation listed them (`agg_memo`): the cells the store holds, by the correlation their key carries.
    pub(super) fn restore_cells(&mut self) {
        self.restore_cells_of(None);
    }

    /// The same for the cells of `rules` alone: a full pass that kept them did not fire them (engine/layer.rs).
    pub(super) fn restore_cells_of(&mut self, rules: Option<&FxSet<Sym>>) {
        let mut by: HashMap<super::datastrat::AggKey, Vec<CellId>> = HashMap::new();
        for c in self.store.live_cells() {
            let r = self.store.cell(c);
            let CellOwner::Body { rule, at } = r.owner;
            if rules.is_some_and(|rs| !rs.contains(&rule)) {
                continue;
            }
            let Some(plan) = self.agg_plans.get(&(rule, at)).filter(|p| p.op != AggOp::AtLeast) else { continue };
            let corr: Box<[Term]> = plan.corr.iter().map(|i| r.key[*i]).collect();
            by.entry((rule, at, corr)).or_default().push(c);
        }
        for (mk, cs) in by {
            self.memo.agg_memo.insert(mk, self.cells_by_key(cs).into());
        }
    }

    /// The reasons a delta or an addition is not worked out that hold of the world alone, whatever the change.
    pub(super) fn world_refusals(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.well_founded {
            out.push("the world is evaluated well-founded");
        }
        if self.store.dirty {
            out.push("the world is not evaluated");
        }
        if self.store.partial_eval {
            out.push("a wall cut the evaluation");
        }
        if self.store.tick != 0 {
            out.push("a later tick");
        }
        out
    }

    /// WHY AN ADDITION IS NOT WORKED OUT for this world: every reason that holds, in a fixed order (empty where it is).
    fn addition_refusals(&mut self) -> Vec<&'static str> {
        let mut out = self.world_refusals();
        if self.holes_beyond_faults() > 0 {
            out.push("the world holds a hole or reads a shrug");
        }
        if !self.demand.rels.is_empty() && self.lat.has_cells() {
            out.push("a world with a lattice holds a relation answered on demand");
        }
        let ledgers = [
            self.v.agg_cell,
            self.v.agg_member,
            self.v.agg_member_prem,
            self.v.agg_sealed,
            self.v.lattice_member,
            self.v.lattice_member_prem,
            self.v.dominated_by,
        ];
        let ledger: HashSet<Sym> = ledgers.into_iter().collect();
        if self.rules.iter().any(|r| reads(r, &ledger).0) {
            out.push("a rule reads the ledger of cells, provenance or assertions");
        }
        out
    }

    /// Add to an evaluated world the base facts `added` (already in the store) and the rules `new_rules` (already
    /// prepared), and bring it to the state a fresh evaluation would hold. `Err(reason)` leaves the store dirty or untouched; the caller evaluates again.
    pub fn add_delta(&mut self, added: &[FactId], new_rules: &[Sym], called: &[Sym]) -> Result<AddDelta, String> {
        // (on mesh the world is evaluated again, by delta from what mesh kept of it; what refuses the addition still
        // refuses it, and says so)
        if let Err(h) = self.check_wants() {
            self.store.dirty = true;
            return Err(crate::describe(&h));
        }
        self.mesh_change()
    }

    /// ON MESH, A CHANGE THE STORE ALREADY HOLDS: the world evaluated again, taken on by delta from what mesh kept of
    /// its last evaluation. `Err(why)` where mesh evaluated it whole instead (the world is settled all the same), or
    /// refused it (the world is left dirty, and evaluating it says the refusal again).
    fn mesh_change(&mut self) -> Result<AddDelta, String> {
        let unkept = self.mesh_kept.as_ref().err().copied();
        self.store.dirty = true;
        if let Err(h) = self.run() {
            self.store.dirty = true;
            return Err(crate::describe(&h));
        }
        match self.mesh_taken.take() {
            Some(Ok(_)) => Ok(AddDelta::default()),
            Some(Err(why)) => Err(why),
            None => Err(format!("mesh kept no state of the world to take the change on from: {}", unkept.unwrap_or("none was asked"))),
        }
    }

    /// `added`, and the kernel's `edb(shrug)` and `edb(unknown)` where a rule added is the first to read either: a
    /// pass declares them so (`shrug_reset`), and what reads `edb` reads the row as a fact come.
    fn kernel_declared(&mut self, added: &[FactId], fresh: &HashSet<Sym>) -> Vec<FactId> {
        let mut out = added.to_vec();
        for rel in [self.v.shrug, self.v.unknown] {
            let read = self.rules.iter().filter(|r| fresh.contains(&r.id)).any(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| l.rel == rel));
            if read && self.store.add(&self.h, self.v.edb, self.v.main, &[Term::atom(rel)], F_BASE) {
                out.extend(self.store.get(self.v.edb, self.v.main, &[Term::atom(rel)]));
            }
        }
        out
    }

    /// The indexes a retraction reads (`retract_set`): what cites each fact, and each row of a tree. Built once, kept
    /// by every firing since, and kept with a volume, so a world kept on disk is not indexed again by each delta.
    pub fn index_for_retraction(&mut self) {
        if !self.store.has_citers() {
            self.store.index_citers();
        }
        if self.vc.any && self.store.vciters.is_none() {
            self.vindex_citers();
        }
    }

    /// TAKE OUT OF AN EVALUATED WORLD the base facts `facts`, with `doomed` the kernel rows their loads wrote for them
    /// alone, and bring it to the state a fresh evaluation without them holds: DRed in one pass over the set, by the
    /// addition path's levels (`fine_levels`). What rests on a fact goes through the citer index, kept with every
    /// firing; each fact gone is derived again at its level where a rule still makes it; a fact gone for good makes a
    /// negation over it hold; a cell a member of which went is asked again at its key. Nothing is fired whole that
    /// the change does not reach. `Err(reason)` leaves the store dirty or untouched; the caller evaluates again.
    pub fn retract_set(&mut self, facts: &[FactId], doomed: &[FactId]) -> Result<AddDelta, String> {
        if facts.is_empty() {
            return Ok(AddDelta::default());
        }
        if facts.iter().any(|f| !self.store.alive(*f) || !self.store.rec(*f).base()) {
            return Err("not a base fact".into());
        }
        let mut all: Vec<FactId> = facts.to_vec();
        all.extend(doomed.iter().copied().filter(|g| !facts.contains(g)));
        self.store.remove_many(&all);
        self.mesh_change()
    }

    /// TAKE OUT OF AN EVALUATED WORLD the rules `gone`, `rows` the rows of them a load wrote (base facts of the kernel's
    /// book), and bring it to the state a fresh evaluation of the program without them holds: the rows go as base
    /// facts go (`retract_set`), each fact a rule fired loses that firing and is a seed of the same DRed pass (what
    /// another firing still proves stands, the rest goes with what rests on it, a negation over what went holds), and
    /// the program is prepared again before the levels run, so nothing fires the rules again. The rows always go;
    /// `Err(reason)` leaves the store dirty, and the caller evaluates again.
    pub fn retract_rules(&mut self, gone: &[Sym], rows: &[FactId]) -> Result<AddDelta, String> {
        let _ = gone;
        self.store.remove_many(rows);
        self.reprepare();
        self.mesh_change()
    }

    /// Whether each of `gone` not among the rules run (`rules`) is outside the cone of asks and made nothing: taking it
    /// out is taking its rows out.
    fn never_ran(&mut self, gone: &[Sym], rules: &[Rc<ERule>]) -> bool {
        let unrun: Vec<Sym> = gone.iter().copied().filter(|id| !rules.iter().any(|r| r.id == *id)).collect();
        let (stored, _) = crate::reflect::decode_rules(&mut self.h, &self.v, &mut self.store);
        unrun.iter().all(|id| {
            stored.iter().find(|d| d.id == *id).is_some_and(|d| {
                let head = d.clause.head.rel;
                self.pruned.contains(&head) && self.store.rel_all(&self.h, head).into_iter().all(|f| !self.store.alive(f) || !self.store.fired_by(f, *id))
            })
        })
    }


    /// `plan` solved as rule `r` solves its body, from each of `seeds`, the solutions in the order of the seeds.
    pub(super) fn solve_seeds_as(&mut self, r: &ERule, plan: &[BodyElem], seeds: Vec<Subst>) -> Result<Vec<Sol>, Halt> {
        let outer = self.cur_rule.replace(r.id);
        let was = std::mem::replace(&mut self.firing, true);
        let sols = self.solve_body_seeds(plan, seeds, 0, None, Some(r.id));
        self.firing = was;
        self.cur_rule = outer;
        sols
    }

    /// The relations `rules` read, at any depth, and what every rule into one of them reads, through each other.
    fn rels_below<'a>(&self, rules: impl Iterator<Item = &'a Rc<ERule>>) -> HashSet<Sym> {
        let first: Vec<Sym> = rules.flat_map(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel)).collect();
        reachable(first, |rel| self.rules.iter().filter(move |r| r.clause.head.rel == rel).flat_map(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel)).collect::<Vec<_>>())
    }

    /// The variables a fact binds in a negated premise of the fine path (`bind_neg`).
    fn neg_vars(&self, n: &NegAt) -> Vec<Sym> {
        let mut vs = Vec::new();
        for k in &n.binds {
            self.h.vars_of(n.lit.args[*k], &mut vs);
        }
        if n.persp {
            self.h.vars_of(n.lit.persp, &mut vs);
        }
        vs
    }

    /// The bindings a fact gives a negated premise of the fine path, where it matches the premise's pattern.
    fn bind_neg(&self, n: &NegAt, f: FactId) -> Option<Subst> {
        self.bind_neg_row(n, self.store.rec(f).persp, self.store.args(f))
    }

    fn bind_neg_row(&self, n: &NegAt, persp: Sym, args: &[Term]) -> Option<Subst> {
        if args.len() != n.lit.args.len() {
            return None;
        }
        let mut s = Subst::new();
        if n.persp {
            s = unify(&self.h, n.lit.persp, Term::atom(persp), &s)?;
        }
        for k in &n.binds {
            s = unify(&self.h, n.lit.args[*k], args[*k], &s)?;
        }
        Some(s)
    }

    /// The bindings `facts` give a negated premise, each once: facts that differ only where the premise reads nothing
    /// give the rule one start.
    fn neg_seeds(&self, n: &NegAt, facts: Vec<FactId>) -> Vec<Subst> {
        let mut seen: HashSet<Vec<(Sym, u64)>> = HashSet::new();
        facts.into_iter().filter_map(|g| self.bind_neg(n, g)).filter(|s| seen.insert(s.iter().map(|(v, t)| (*v, t.bits())).collect())).collect()
    }

    /// The bindings rows of a closure answered from its tree give a negated premise, each once.
    fn neg_row_seeds(&self, n: &NegAt, rows: &[(Sym, [Term; 2])]) -> Vec<Subst> {
        let mut seen: HashSet<Vec<(Sym, u64)>> = HashSet::new();
        rows.iter().filter_map(|(b, args)| self.bind_neg_row(n, *b, args)).filter(|s| seen.insert(s.iter().map(|(v, t)| (*v, t.bits())).collect())).collect()
    }


    /// WHAT GOES WITH `seeds` (each lost a firing, and may have gone with it), JUDGED BY THE FIRINGS KEPT: what the seeds
    /// reach through the firings that cite them, less what stands all the same, proved from the ground up by a firing
    /// whose premises are facts not reached or facts proved so before it (the least such set: nothing in it rests on
    /// itself). What does not stand goes whole, to be derived again; what stands loses the firings that cite what went.
    /// A base fact stays and loses its firings, to be given them again. A cell or a row is judged where it is reset or
    /// taken out, and what cites it is a seed then: so it proves for a fact reached, and not for a seed.
    fn overdelete(&mut self, seeds: Vec<FactId>, over: &mut HashSet<FactId>, over_base: &mut HashSet<FactId>, d: &mut AddDelta) {
        // the citer index, made when something first goes and kept by every firing added since
        if !seeds.is_empty() && !self.store.has_citers() {
            self.store.index_citers();
        }
        if self.overdelete_by_height(&seeds, over, over_base, d) {
            return;
        }
        let lost: FxSet<FactId> = seeds.iter().copied().collect();
        let mut reach: FxSet<FactId> = FxSet::default();
        let mut stack = seeds;
        while let Some(x) = stack.pop() {
            if over.contains(&x) || over_base.contains(&x) || reach.contains(&x) {
                continue;
            }
            if self.store.rec(x).base() {
                self.withdraw_unswept(&[x], |_, _| true);
                over_base.insert(x);
                continue;
            }
            if !self.store.alive(x) && !lost.contains(&x) {
                continue;
            }
            reach.insert(x);
            // (the index lists a firing withdrawn since: a citer is followed where a firing of it still cites the fact)
            stack.extend(self.store.citers_one(x).into_iter().filter(|y| self.store.alive(*y) && !over.contains(y) && !reach.contains(y) && self.store.cites(*y, PremRef::Fact(x))));
        }
        let mut stands: FxSet<FactId> = FxSet::default();
        let mut queue: Vec<FactId> = reach.iter().copied().collect();
        while let Some(x) = queue.pop() {
            if stands.contains(&x) || !self.store.alive(x) {
                continue;
            }
            let (store, seed) = (&self.store, lost.contains(&x));
            let proved = store.firings(x).iter().any(|(_, _, ps)| ps.iter().all(|p| match p.kind() {
                Prem::Fact(g) => store.alive(g) && !over.contains(&g) && !reach.contains(&g) || stands.contains(&g),
                Prem::Neg(_) | Prem::Bi(_) => true,
                Prem::Cell(_) | Prem::VRow(_) => !seed,
            }));
            if proved {
                stands.insert(x);
                queue.extend(store.citers_one(x).into_iter().filter(|y| reach.contains(y) && !stands.contains(y)));
            }
        }
        let (mut out, mut kept): (Vec<FactId>, Vec<FactId>) = reach.into_iter().partition(|x| !stands.contains(x));
        out.sort_unstable();
        kept.sort_unstable();
        for x in out {
            if lost.contains(&x) && self.store.firings(x).iter().any(|(_, _, ps)| ps.iter().any(|p| matches!(p.kind(), Prem::Cell(_) | Prem::VRow(_)))) {
                self.add.retry.insert(x);
            }
            self.withdraw_unswept(&[x], |_, _| true);
            if self.store.alive(x) {
                // (its id leaves the runs once all have gone: a sweep for each fact reads its relation's runs whole)
                self.store.retire(x);
            }
            over.insert(x);
            d.overdeleted += 1;
            self.meter_rel(x, Count::Out);
            if meter::on() {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                self.store.key(&self.h, x).hash(&mut h);
                meter::went(self.h.name(self.store.rec(x).rel), h.finish());
            }
        }
        for x in kept {
            let store = &self.store;
            let dead: HashSet<FactId> = store.firings(x).iter().flat_map(|(_, _, ps)| ps.iter()).filter_map(|p| match p.kind() {
                Prem::Fact(g) if !store.alive(g) || over.contains(&g) => Some(g),
                _ => None,
            }).collect();
            if dead.is_empty() {
                continue;
            }
            self.withdraw_unswept(&[x], |_, ps| ps.iter().any(|p| matches!(p.kind(), Prem::Fact(g) if dead.contains(&g))));
            // (it may stand higher by the firings left: a cell a member of which rests on it lists the height)
            self.add.refired.push(x);
            d.kept += 1;
            self.meter_rel(x, Count::Kept);
        }
        self.store.sweep();
    }

    /// The recorded heights of facts put alive since they were made are forgotten, and found again from their
    /// firings (`Store::heights_of_ids`).
    pub fn heights_settle(&mut self) {
        let born = self.store.born.as_mut().map(std::mem::take).unwrap_or_default();
        for f in &born {
            self.heights_rec.remove(f);
        }
        let mut live: Vec<FactId> = born.into_iter().filter(|f| self.store.alive(*f)).collect();
        live.sort_unstable();
        live.dedup();
        self.store.heights_of_ids(live.iter().copied(), &mut self.heights_rec);
    }

    /// Every live fact given its recorded height where it has none (`Store::heights_by_id`); from then on what is
    /// put alive is noted, to forget its height.
    pub fn record_heights(&mut self) {
        self.heights_settle();
        self.store.heights_by_id(&mut self.heights_rec);
        self.store.born.get_or_insert_with(Vec::new);
    }

    /// `overdelete` BY THE RECORDED HEIGHTS: the seeds and what cites what goes, lowest first; a fact that holds a
    /// firing whose fact premises stand and are recorded lower than it stands, and sends nothing on (that firing cannot
    /// rest on it); the rest goes, and its citers are looked at. Of what goes, what a firing still proves from what
    /// stands, through each other, stands after all (the least such set, as `overdelete` finds it over all it
    /// reaches), and is recorded again; the rest goes whole. A fact with no recorded height goes. False, and nothing
    /// touched, where a seed has none: the world was not kept with its heights.
    fn overdelete_by_height(&mut self, seeds: &[FactId], over: &mut HashSet<FactId>, over_base: &mut HashSet<FactId>, d: &mut AddDelta) -> bool {
        use std::cmp::Reverse;
        if seeds.is_empty() || self.heights_rec.is_empty() {
            return false;
        }
        self.heights_settle();
        if self.heights_rec.is_empty() || seeds.iter().any(|&x| self.store.alive(x) && !self.store.rec(x).base() && !self.heights_rec.contains_key(&x)) {
            return false;
        }
        let none = u32::MAX;
        let lost: FxSet<FactId> = seeds.iter().copied().collect();
        // (a fact with no recorded height goes first: it never stands, and nothing stands on it)
        let first = |rec: &Heights, x: FactId| Reverse((rec.get(&x).map_or(0, |h| h + 1), x));
        let mut heap: std::collections::BinaryHeap<Reverse<(u32, FactId)>> = seeds.iter().map(|&x| first(&self.heights_rec, x)).collect();
        let (mut seen, mut stood, mut going): (FxSet<FactId>, Vec<FactId>, FxSet<FactId>) = (FxSet::default(), Vec::new(), FxSet::default());
        while let Some(Reverse((_, x))) = heap.pop() {
            if over.contains(&x) || over_base.contains(&x) || !seen.insert(x) {
                continue;
            }
            if self.store.rec(x).base() {
                self.withdraw_unswept(&[x], |_, _| true);
                over_base.insert(x);
                continue;
            }
            if !self.store.alive(x) && !lost.contains(&x) {
                continue;
            }
            let (store, rec, hx) = (&self.store, &self.heights_rec, self.heights_rec.get(&x).copied().unwrap_or(none));
            let stands = hx != none && store.alive(x) && store.firings(x).iter().any(|(_, _, ps)| ps.iter().all(|p| match p.kind() {
                Prem::Fact(g) => store.alive(g) && !over.contains(&g) && !going.contains(&g) && rec.get(&g).is_some_and(|hg| *hg < hx),
                Prem::Neg(_) | Prem::Bi(_) => true,
                Prem::Cell(_) | Prem::VRow(_) => false,
            }));
            if stands {
                stood.push(x);
                continue;
            }
            going.insert(x);
            for y in self.store.citers_one(x) {
                if self.store.alive(y) && !over.contains(&y) && !seen.contains(&y) && self.store.cites(y, PremRef::Fact(x)) {
                    heap.push(first(&self.heights_rec, y));
                }
            }
        }
        // what goes and is still proved from what stands, through each other
        let mut back: FxSet<FactId> = FxSet::default();
        let mut queue: Vec<FactId> = going.iter().copied().collect();
        while let Some(x) = queue.pop() {
            if back.contains(&x) || !self.store.alive(x) {
                continue;
            }
            let (store, seed) = (&self.store, lost.contains(&x));
            let proved = store.firings(x).iter().any(|(_, _, ps)| ps.iter().all(|p| match p.kind() {
                Prem::Fact(g) => store.alive(g) && !over.contains(&g) && (!going.contains(&g) || back.contains(&g)),
                Prem::Neg(_) | Prem::Bi(_) => true,
                Prem::Cell(_) | Prem::VRow(_) => !seed,
            }));
            if proved {
                back.insert(x);
                queue.extend(store.citers_one(x).into_iter().filter(|y| going.contains(y) && !back.contains(y)));
            }
        }
        let mut out: Vec<FactId> = going.iter().copied().filter(|x| !back.contains(x)).collect();
        out.sort_unstable();
        for x in out {
            if lost.contains(&x) && self.store.firings(x).iter().any(|(_, _, ps)| ps.iter().any(|p| matches!(p.kind(), Prem::Cell(_) | Prem::VRow(_)))) {
                self.add.retry.insert(x);
            }
            self.withdraw_unswept(&[x], |_, _| true);
            if self.store.alive(x) {
                self.store.retire(x);
            }
            over.insert(x);
            self.heights_rec.remove(&x);
            d.overdeleted += 1;
            self.meter_rel(x, Count::Out);
        }
        let mut back: Vec<FactId> = back.into_iter().collect();
        back.sort_unstable();
        for &x in &back {
            self.heights_rec.remove(&x);
        }
        for x in stood.into_iter().chain(back.iter().copied()) {
            let store = &self.store;
            let dead: HashSet<FactId> = store.firings(x).iter().flat_map(|(_, _, ps)| ps.iter()).filter_map(|p| match p.kind() {
                Prem::Fact(g) if !store.alive(g) || over.contains(&g) => Some(g),
                _ => None,
            }).collect();
            if dead.is_empty() {
                continue;
            }
            self.withdraw_unswept(&[x], |_, ps| ps.iter().any(|p| matches!(p.kind(), Prem::Fact(g) if dead.contains(&g))));
            self.add.refired.push(x);
            d.kept += 1;
            self.meter_rel(x, Count::Kept);
        }
        self.store.sweep();
        // (what stood after all is recorded again from the firings it kept)
        self.store.heights_of_ids(back.iter().copied(), &mut self.heights_rec);
        true
    }

    fn meter_rel(&self, x: FactId, c: Count) {
        if meter::on() {
            meter::rel(self.h.name(self.store.rec(x).rel), c);
        }
    }

    fn meter_seeds(&self, cause: &'static str, seeds: &[FactId]) {
        if meter::on() {
            for x in seeds {
                meter::seed(cause, self.h.name(self.store.rec(*x).rel));
            }
        }
    }

    fn meter_rule(&self, how: &'static str, r: &ERule) {
        if meter::on() {
            meter::rule(how, self.h.name(r.id), self.h.name(r.clause.head.rel));
        }
    }


    /// A CELL WHOSE CORRELATION THE RULE NO LONGER REACHES goes: a fresh evaluation asks an aggregate only where the
    /// premises before it bind its correlation. The cells looked at are those whose correlation a fact gone binds
    /// through a premise before the aggregate, or a fact come through a negated one.
    fn drop_unreached_cells(&mut self, st: &Fine) -> Result<(), Halt> {
        let mut by: HashMap<Sym, Vec<FactId>> = HashMap::new();
        for &f in st.over.iter().chain(&st.over_base).filter(|f| !self.store.alive(**f)) {
            by.entry(self.store.rec(f).rel).or_default().push(f);
        }
        let came = &st.news.by_rel;
        if by.is_empty() && came.is_empty() {
            return Ok(());
        }
        // (rule, at, the correlation as far as the fact binds it)
        let mut wanted: Vec<(Sym, u32, Vec<Option<Term>>)> = Vec::new();
        for r in self.rules.iter().filter(|r| r.has_agg) {
            for (i, b) in r.plan.iter().enumerate() {
                let BodyElem::Agg(a) = b else { continue };
                let Some(p) = self.agg_plans.get(&(r.id, a.at)) else { continue };
                for e in &r.plan[..i] {
                    let facts: Vec<FactId> = match e {
                        BodyElem::Pos(l) => by.get(&l.rel).cloned().unwrap_or_default(),
                        BodyElem::Neg(l) => came.get(&l.rel).map(|s| s.iter().collect()).unwrap_or_default(),
                        _ => continue,
                    };
                    let l = e.lit().unwrap();
                    for g in facts {
                        let args = self.store.args(g);
                        if args.len() != l.args.len() {
                            continue;
                        }
                        let mut s = Some(Subst::new());
                        for (x, y) in l.args.iter().zip(args) {
                            s = s.and_then(|s| unify(&self.h, *x, *y, &s));
                        }
                        let Some(s) = s else { continue };
                        let corr: Vec<Option<Term>> = p.corr.iter().map(|&j| Some(walk(&self.h, Term::var(a.shared[j]), &s)).filter(|t| self.h.is_ground(*t))).collect();
                        wanted.push((r.id, a.at, corr));
                    }
                }
            }
        }
        if wanted.is_empty() {
            return Ok(());
        }
        let mut cells: Vec<CellId> = Vec::new();
        for (k, cs) in &self.memo.agg_memo {
            if wanted.iter().any(|(r, at, corr)| k.0 == *r && k.1 == *at && k.2.len() == corr.len() && k.2.iter().zip(corr).all(|(x, c)| c.is_none_or(|c| *x == c))) {
                cells.extend(cs.iter().copied());
            }
        }
        cells.sort_unstable();
        cells.dedup();
        let mut gone: Vec<CellId> = Vec::new();
        for c in cells {
            if self.store.cell_dead(c) {
                continue;
            }
            let CellOwner::Body { rule, at } = self.store.cell(c).owner;
            let Some(r) = self.rule_of(rule) else { continue };
            let Some(i) = r.plan.iter().position(|b| matches!(b, BodyElem::Agg(a) if a.at == at)) else { continue };
            let BodyElem::Agg(a) = &r.plan[i] else { unreachable!() };
            let Some(p) = self.agg_plans.get(&(rule, at)).cloned() else { continue };
            let key = self.store.cell(c).key.clone();
            let s: Subst = p.corr.iter().map(|&j| (a.shared[j], key[j])).collect();
            let corr: Box<[Term]> = p.corr.iter().map(|&j| key[j]).collect();
            let before: Vec<usize> = (0..i).collect();
            if self.solve_bound(&r, &before, None, vec![s])?.is_empty() {
                let mk = (rule, at, corr);
                self.memo.agg_memo.remove(&mk);
                self.memo.reach_memo.remove(&mk);
                self.cells.agg_opened.remove(&mk);
                gone.push(c);
            }
        }
        self.kill_cells(&gone);
        Ok(())
    }

    /// The state a fine addition starts from: the news of the added facts, the rules by head that fire here (those of
    /// `skip` aside), and the heights and the citer index it reads.
    fn fine_start(&mut self, added: &[FactId], plan: &Plan, removed: &[FactId]) -> Fine {
        let mut by_head: HashMap<Sym, Vec<Rc<ERule>>> = HashMap::new();
        for r in self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next && r.safe && !plan.skip.contains(&r.id)) {
            by_head.entry(r.clause.head.rel).or_default().push(r.clone());
        }
        if !removed.is_empty() && !self.store.has_citers() {
            self.store.index_citers();
        }
        let mut news = Front::default();
        for f in added {
            news.note(self.store.rec(*f).rel, *f);
        }
        // a base fact put over a derived one stands lower now, and so may what rests on it
        self.add.heights = self.rels_below(self.rules.iter().filter(|r| plan.keyable.contains(&r.id)));
        self.add.refired = added.iter().copied().filter(|f| self.store.support_count(*f) > 0).collect();
        self.add.mark = self.store.len_ids();
        Fine {
            news,
            touched: HashSet::new(),
            over: HashSet::new(),
            over_base: HashSet::new(),
            gone: HashMap::new(),
            lvl: HashMap::new(),
            by_head,
            retracting: !removed.is_empty(),
        }
    }

    /// A RETRACTION is the base facts `removed` gone (the caller took them out): each is overdeleted, and what rests on it
    /// through each other, and at its level derived again where a rule still makes it.
    fn retract_removed(&mut self, removed: &[FactId], st: &mut Fine, d: &mut AddDelta) {
        if removed.is_empty() {
            return;
        }
        // a fact a rule taken out fired lost that firing: it is a seed, and where it stands it may stand higher
        let mut seeds: Vec<FactId> = std::mem::take(&mut self.add.lost);
        self.add.refired.extend(seeds.iter().copied().filter(|f| self.store.alive(*f)));
        for &f in removed {
            st.over.insert(f);
            seeds.extend(self.store.citers_one(f).into_iter().filter(|y| self.store.alive(*y) && self.store.cites(*y, PremRef::Fact(f))));
        }
        self.meter_seeds("removed", &seeds);
        self.overdelete(seeds, &mut st.over, &mut st.over_base, d);
    }






    /// What a level derives whole is withdrawn first: the firings of its own aggregates, then every fact of its heads
    /// (`held`), and the rules into those heads, which fire again (`into`).
    fn withdraw_whole(&mut self, own: &[Rc<ERule>], heads: &HashSet<Sym>, st: &Fine) -> (HashSet<FactId>, Vec<Rc<ERule>>) {
        let mut held: HashSet<FactId> = HashSet::new();
        let mut into: Vec<Rc<ERule>> = own.to_vec();
        for r in own {
            for id in self.store.rel_all(&self.h, r.clause.head.rel) {
                if self.store.fired_by(id, r.id) {
                    held.insert(id);
                    self.withdraw_firings(&[id], |x, _| x == r.id);
                    if self.store.alive(id) && !self.store.rec(id).base() && self.store.support_count(id) == 0 {
                        self.store.remove_many(&[id]);
                    }
                }
            }
        }
        for h in heads {
            for id in self.store.rel_all(&self.h, *h) {
                held.insert(id);
                self.withdraw_firings(&[id], |_, _| true);
                if self.store.alive(id) && !self.store.rec(id).base() {
                    self.store.remove_many(&[id]);
                }
            }
            into.extend(st.by_head.get(h).into_iter().flatten().cloned());
        }
        (held, into)
    }




    /// The facts that arrived in a level's rounds join the news, unless they stand as this level derived them; a fact
    /// derived again counts as rederived.
    fn settle_arrived(&mut self, arrived: &[FactId], level: &LevelRun, st: &mut Fine, d: &mut AddDelta) {
        for &id in arrived {
            let rel = self.store.rec(id).rel;
            if !self.store.alive(id) || rel == self.v.derived_by {
                continue;
            }
            if st.over.contains(&id) {
                d.rederived += 1;
                self.meter_rel(id, Count::Back);
            }
            // (a fact that went and came back is news to what went with it: nothing else derives that again)
            if !level.held.contains(&id) {
                st.news.note(rel, id);
            }
        }
    }




    /// THE CORRELATIONS AN AGGREGATE RULE IS ASKED AGAIN AT: the keys of its cells that what changed falls in, each as the
    /// binding the rule is solved from. None, and the rule is sealed again whole, where a change names no key (a premise
    /// it matches leaves a variable of the key free) or the key is not the head's. A fact below that may stand lower than
    /// it did names the keys of the members resting on it (a cell lists its members' heights).
    fn agg_keys(&mut self, r: &ERule, lv: i64, news: &Front, changed: &HashSet<FactId>) -> Option<Vec<Subst>> {
        if !self.ds.elems.is_empty() {
            return None;
        }
        let lower: Vec<FactId> = self.add.refired.iter().copied().filter(|f| !changed.contains(f) && { let rc = self.store.rec(*f); self.fact_level(rc.rel, rc.persp) } < lv).collect();
        let mut key: Option<Vec<Sym>> = None;
        let mut lits: Vec<&Lit> = Vec::new();
        for b in &r.plan {
            match b {
                BodyElem::Pos(l) | BodyElem::Neg(l) => lits.push(l),
                BodyElem::Agg(a) => {
                    let plan = self.agg_plans.get(&(r.id, a.at))?;
                    // a holistic group shared across its percent or subject is asked again at the correlation less it
                    let subject: Vec<Sym> = match self.hol_share_key(r.id, a, plan, &[]) {
                        Some(_) => a.vals[..a.params()].iter().filter_map(|t| match t.kind() { TermK::Var(v) => Some(v), _ => None }).collect(),
                        None => Vec::new(),
                    };
                    let mut vs: Vec<Sym> = plan.corr.iter().map(|i| a.shared[*i]).filter(|v| !subject.contains(v)).collect();
                    vs.sort_unstable();
                    if vs.is_empty() || key.as_ref().is_some_and(|k| *k != vs) {
                        return None;
                    }
                    key = Some(vs);
                    for x in &a.body {
                        match x {
                            BodyElem::Pos(l) | BodyElem::Neg(l) => lits.push(l),
                            BodyElem::Agg(_) => return None,
                            BodyElem::Bi { .. } => {}
                        }
                    }
                }
                BodyElem::Bi { .. } => {}
            }
        }
        let key = key?;
        let rels: HashSet<Sym> = lits.iter().map(|l| l.rel).collect();
        if lits.iter().any(|l| l.temporal != Temporal::Now || self.lat.is_cell(l.rel)) || key.iter().any(|v| !r.clause.head.args.contains(&Term::var(*v))) || self.vc.vclosures.iter().any(|c| rels.contains(&c.rel)) {
            return None;
        }
        let mut facts: Vec<FactId> = news.by_rel.iter().filter(|(rel, _)| rels.contains(rel)).flat_map(|(_, ids)| ids.iter()).collect();
        facts.extend(changed.iter().copied().filter(|f| rels.contains(&self.store.rec(*f).rel)));
        if !lower.is_empty() {
            facts.extend(self.resting_on(r, lower).into_iter().filter(|f| rels.contains(&self.store.rec(*f).rel)));
        }
        facts.sort_unstable();
        facts.dedup();
        let mut keys: Vec<Vec<Term>> = Vec::new();
        let mut seen: HashSet<Vec<Term>> = HashSet::new();
        for f in facts {
            let (rel, persp) = (self.store.rec(f).rel, self.store.rec(f).persp);
            let args = self.store.args(f).to_vec();
            for l in lits.iter().filter(|l| l.rel == rel && l.args.len() == args.len()) {
                let mut s = unify(&self.h, l.persp, Term::atom(persp), &Subst::new());
                for (a, b) in l.args.iter().zip(&args) {
                    s = s.and_then(|s| unify(&self.h, *a, *b, &s));
                }
                let Some(s) = s else { continue };
                let k: Vec<Term> = key.iter().map(|v| resolve(&mut self.h, Term::var(*v), &s)).collect();
                if k.iter().any(|t| !self.h.is_ground(*t)) {
                    return None;
                }
                if seen.insert(k.clone()) {
                    keys.push(k);
                }
            }
        }
        Some(keys.into_iter().map(|k| key.iter().zip(k).fold(Subst::new(), |s, (v, t)| unify(&self.h, Term::var(*v), t, &s).expect("a free variable binds"))).collect())
    }

    /// The facts below `r` that rest on `from`, through each other: where one of `from` stands lower, only these may.
    fn resting_on(&mut self, r: &ERule, from: Vec<FactId>) -> HashSet<FactId> {
        if !self.store.has_citers() {
            self.store.index_citers();
        }
        let below = self.rels_below(self.rules.iter().filter(|x| x.id == r.id));
        let mut seen: HashSet<FactId> = HashSet::new();
        let mut todo = from;
        while let Some(f) = todo.pop() {
            if seen.insert(f) {
                todo.extend(self.store.citers_one(f).into_iter().filter(|c| self.store.alive(*c) && below.contains(&self.store.rec(*c).rel)));
            }
        }
        seen
    }


    /// The holes that name no relation a rule concludes (a rule's fault, a cell's or a lattice's names one:
    /// `hole_cone`), but for the one a seal of provenance writes, which says only that derived_by is sealed and which no
    /// change moves.
    pub(super) fn holes_beyond_faults(&mut self) -> usize {
        let sealed = self.h.atom("reflection_sealed");
        let heads: HashSet<Sym> = self.rules.iter().map(|r| r.clause.head.rel).collect();
        self.store.rel_all(&self.h, self.v.hole).into_iter().filter(|id| {
            let a = self.store.args(*id);
            a.get(1) != Some(&sealed) && (!self.named_by(&[*id]).iter().any(|r| heads.contains(r)))
        }).count()
    }

    /// WHAT A HOLE OR A SHRUG MAY MOVE: the relations a hole names (a faulted rule's head, a cell's, a lattice's), the shrugs and unknowns the kernel
    /// writes of them, and every relation that reads one, through each other. An addition that reaches none of them
    /// meets no fault it did not meet and leaves every shrug standing.
    pub(super) fn hole_cone(&mut self) -> HashSet<Sym> {
        let sealed = self.h.atom("reflection_sealed");
        let heads: HashSet<Sym> = self.rules.iter().map(|r| r.clause.head.rel).collect();
        let holes: Vec<FactId> = self.store.rel_all(&self.h, self.v.hole).into_iter().filter(|id| self.store.args(*id).get(1) != Some(&sealed)).collect();
        let mut from: HashSet<Sym> = self.named_by(&holes).into_iter().filter(|r| heads.contains(r)).collect();
        if from.is_empty() && self.shrug_readers.is_empty() && !self.unk.reads_unknown {
            return from;
        }
        from.extend([self.v.shrug, self.v.unknown, self.v.hole]);
        self.grow(&from, &HashSet::new())
    }

    /// The relations that may grow: those added to, and the heads of every rule that reads one, through each other.
    pub(super) fn grow(&self, from: &HashSet<Sym>, fresh: &HashSet<Sym>) -> HashSet<Sym> {
        readers_cone(from.clone(), self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next), |r, seen| fresh.contains(&r.id) || reads(r, seen).0)
    }




    /// AN ORDER LATTICE A RETRACTION DOES NOT REACH BY ITS FACTS: no fact of it, standing or kept as the history of a
    /// superseded value, rests on what the facts taken out hold up (through every firing that cites one, at any depth),
    /// and no rule reaches it from them under a negation or an aggregate, which could put a value into it that rests
    /// on nothing taken out. Its values stand as they are, so it is no relation the retraction grows: `grown` less it,
    /// and less what is reached only through it.
    fn lattices_untouched(&mut self, facts: &[FactId], from: &HashSet<Sym>, grown: HashSet<Sym>) -> HashSet<Sym> {
        // (an order lattice alone: a subsumptive relation remembers what it was given beside its facts, a join, a
        // widening and a counting tag read their history, none of which a firing of a fact cites)
        let order = |a: &super::algebra::RelAlgebra| a.tag.is_none() && a.sub.is_none() && a.join.is_none() && a.join_of.is_none() && a.widen.is_none() && a.count_of.is_none() && a.count.is_none() && a.cell.is_some_and(|(_, op)| matches!(op.class(), Class::IdempotentOrder | Class::PartialOrder));
        let lats: HashSet<Sym> = grown.iter().copied().filter(|r| self.lat.is_cell(*r) && order(self.lat.algebra(*r))).collect();
        if lats.is_empty() {
            return grown;
        }
        // what a negation or an aggregate over what changed concludes, and what reads that
        let inner: HashSet<Sym> = self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next && reads(r, &grown).1).map(|r| r.clause.head.rel).collect();
        let inner = self.grow(&inner, &HashSet::new());
        if !self.store.has_citers() {
            self.store.index_citers();
        }
        let mut seen: crate::store::FxSet<FactId> = facts.iter().copied().collect();
        let mut stack: Vec<FactId> = facts.to_vec();
        let mut touched: HashSet<Sym> = HashSet::new();
        while let Some(x) = stack.pop() {
            for y in self.store.citers_one(x) {
                if self.store.cites(y, PremRef::Fact(x)) && seen.insert(y) {
                    touched.insert(self.store.rec(y).rel);
                    stack.push(y);
                }
            }
        }
        let cut: HashSet<Sym> = lats.into_iter().filter(|l| !touched.contains(l) && !inner.contains(l)).collect();
        if cut.is_empty() {
            return grown;
        }
        readers_cone(from.clone(), self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next && !cut.contains(&r.clause.head.rel)), |r, seen| reads(r, seen).0)
    }

    /// The order lattices the change reaches, and the joins among them. A lattice the change reaches is derived again
    /// whole, as the retraction path derives its cone again: an improved value withdraws what read the old one, and the
    /// history of a schedule is no delta's. What cannot be derived so refuses.
    fn lattices_reached(&self, grown: &HashSet<Sym>) -> Result<(HashSet<Sym>, HashSet<Sym>), &'static str> {
        let lats: HashSet<Sym> = grown.iter().copied().filter(|r| self.lat.is_cell(*r)).collect();
        for l in &lats {
            let a = self.lat.algebra(*l);
            let op = a.cell.unwrap().1;
            // (a dominance is derived again whole by key as an order is, where its rules compare by the values alone)
            let dom = op == AggOp::Dominance && a.sub.as_ref().is_none_or(|x| !x.reads.is_empty());
            let join = op.class() == Class::IdempotentJoin;
            if !(matches!(op.class(), Class::IdempotentOrder | Class::PartialOrder) || join) || dom || a.count_of.is_some() || a.widen.is_some() {
                return Err("a join, a widening, a counting tag or a dominance is reached by what changed");
            }
        }
        // a join's history is what its retraction reads, and a join derived again whole writes its own
        let joins: HashSet<Sym> = lats.iter().copied().filter(|l| self.lat.algebra(*l).cell.unwrap().1.class() == Class::IdempotentJoin).collect();
        if !lats.is_empty() && self.store.firing_keys().into_iter().any(|g| !self.store.alive(g) && lats.contains(&self.store.rec(g).rel) && !joins.contains(&self.store.rec(g).rel)) {
            return Err("a lattice keeps the history of a superseded value");
        }
        Ok((lats, joins))
    }

    /// The relations answered on demand that the addition makes or unmakes calls of. A call made before and not now (or
    /// the reverse) holds what calls made, so it goes whole with what rests on it.
    fn call_relations(&self, called: &[Sym], fresh: &HashSet<Sym>, grown: &HashSet<Sym>) -> HashSet<Sym> {
        // (one the change reaches neither through its own rules nor through a rule that calls it holds the same calls,
        // answered the same, and stays)
        called
            .iter()
            .copied()
            .chain(self.demand.rels.iter().map(|(d, _)| *d).filter(|d| {
                let one = HashSet::from([*d]);
                grown.contains(d) || fresh.iter().any(|f| self.rule_of(*f).is_some_and(|r| reads(&r, &one).0)) || self.rules.iter().any(|r| reads(r, &one).0 && reads(r, grown).0)
            }))
            .collect()
    }


    /// A rule that reads `derived_by` reads a row of every firing, which any change makes or withdraws: it is reset, and
    /// its head is derived again after the rest, as a lattice is. Returns those heads.
    fn ledger_readers(&self, reset: &mut HashSet<Sym>) -> HashSet<Sym> {
        let ledger = HashSet::from([self.v.derived_by]);
        let mut heads: HashSet<Sym> = HashSet::new();
        for r in self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next && r.safe && reads(r, &ledger).0) {
            reset.insert(r.id);
            heads.insert(r.clause.head.rel);
        }
        heads
    }

    /// What is derived again after the rest: the reset rules whose heads are a lattice the change reaches, a join, or a
    /// ledger reader; the calls made or unmade; and, to a fixed point, what reads any of those, and each closure a reset
    /// rule of it is in.
    fn dirty_set(&self, plan: &Plan, ledger_heads: &HashSet<Sym>) -> HashSet<Sym> {
        let mut dirty: HashSet<Sym> = self
            .rules
            .iter()
            .filter(|r| plan.reset.contains(&r.id) && (plan.lats.contains(&r.clause.head.rel) || ledger_heads.contains(&r.clause.head.rel)))
            .map(|r| r.clause.head.rel)
            .collect();
        dirty.extend(plan.joins.iter().copied());
        dirty.extend(plan.call_rels.iter().copied());
        // a closure is walked whole from its base rule and its step fires nothing: a closure the change reaches is
        // walked again, after what it reads, and so is what reads it
        loop {
            loop {
                let n = dirty.len();
                for r in &self.rules {
                    if r.clause.head.temporal != Temporal::Next && reads(r, &dirty).0 {
                        dirty.insert(r.clause.head.rel);
                    }
                }
                if dirty.len() == n {
                    break;
                }
            }
            let n = dirty.len();
            for c in &self.clo.closures {
                if plan.reset.contains(&c.base) || plan.reset.contains(&c.step) {
                    dirty.insert(c.rel);
                }
            }
            if dirty.len() == n {
                break;
            }
        }
        dirty
    }

    /// A rule that reads what is derived again after the rest under a negation or an aggregate may withdraw too: reset
    /// with it.
    fn reset_negated_dirty(&self, plan: &mut Plan) {
        for r in &self.rules {
            if r.clause.head.temporal == Temporal::Next || !r.safe {
                continue;
            }
            let (any, inner) = reads(r, &plan.dirty);
            if inner || (any && (r.has_agg || r.has_thr)) {
                plan.reset.insert(r.id);
            }
        }
    }

    /// The rules fired again whole are those reset and not dirty (`recompute`), and those reset or concluding into what is
    /// dirty (`again`). The fine path keeps the rest, and skips `again`.
    fn split_again(&self, plan: &mut Plan) {
        plan.recompute = self.rules.iter().filter(|r| plan.reset.contains(&r.id) && !plan.dirty.contains(&r.clause.head.rel)).cloned().collect();
        plan.reset_after = plan.reset.iter().copied().filter(|id| !plan.recompute.iter().any(|r| r.id == *id)).collect();
        plan.again = self
            .rules
            .iter()
            .filter(|r| r.clause.head.temporal != Temporal::Next && r.safe && (plan.reset_after.contains(&r.id) || plan.dirty.contains(&r.clause.head.rel)))
            .cloned()
            .collect();
        plan.skip = plan.again.iter().map(|r| r.id).collect();
        let dirty = &plan.dirty;
        plan.mono.retain(|r| !dirty.contains(&r.clause.head.rel));
        plan.new_plain.retain(|r| !dirty.contains(&r.clause.head.rel));
        plan.negs.retain(|(r, _)| !dirty.contains(&r.clause.head.rel));
        self.pair_closures(plan);
    }

    /// A closure is walked whole from its base rule and its step fires nothing: where either is added, the two fire
    /// whole together (news reaches both through the edges, and a base fact of the relation stops the walk).
    fn pair_closures(&self, plan: &mut Plan) {
        for c in self.clo.closures.iter().filter(|c| !plan.dirty.contains(&c.rel)) {
            let pair: Vec<Rc<ERule>> = [c.base, c.step].iter().filter_map(|id| self.rule_of(*id)).collect();
            let has = |v: &[Rc<ERule>], id: Sym| v.iter().any(|r| r.id == id);
            if has(&plan.new_plain, c.base) || has(&plan.new_plain, c.step) {
                plan.mono.retain(|r| r.id != c.base && r.id != c.step);
                plan.new_plain.retain(|r| r.id != c.base && r.id != c.step);
                plan.new_plain.extend(pair.iter().cloned());
            }
        }
    }

    /// A rule staged `@next` from what changed stages again; one that negates or aggregates it first loses what it staged.
    fn stage_changed(&self, plan: &mut Plan, fresh: &HashSet<Sym>, changed: &HashSet<Sym>) {
        for r in &self.rules {
            if r.clause.head.temporal != Temporal::Next {
                continue;
            }
            let (any, inner) = reads(r, changed);
            if fresh.contains(&r.id) || any {
                if fresh.contains(&r.id) || inner || r.has_agg || r.has_thr {
                    plan.unstage.insert(r.id);
                }
                plan.staged.push(r.clone());
            }
        }
    }

    /// The refusals of what the addition would meet, each before anything is written: a lattice, a tag or a ledger
    /// concluded from what changed, a reader of the shrugs or a late rule reached, a hole, a dominance rule, and a world
    /// that keeps no witness beyond the monotone part.
    fn refuse_changed(&mut self, plan: &Plan, changed: &HashSet<Sym>, paged: bool) -> Result<(), &'static str> {
        if !plan.staged.is_empty() && self.lat.has_cells() {
            return Err("a rule staged from what changed in a world with a lattice");
        }
        for r in plan.mono.iter().chain(&plan.new_plain).chain(&plan.again).chain(&plan.recompute).chain(plan.negs.iter().map(|(r, _)| r)) {
            let head = r.clause.head.rel;
            // (a counting tag's derivations are facts of their own, one per firing, summed by the tag's rule as any sum)
            if (self.lat.is_cell(head) && !plan.lats.contains(&head)) || self.v.is_reserved(head) {
                return Err("a lattice, a tag or a ledger is concluded from what changed");
            }
            // late is an order only the stock evaluator reads its strata between
            if self.shrug_readers.contains(&r.id) || self.answer.late.contains(&r.id) && self.mode == Mode::Strata {
                return Err("a rule that reads the shrugs, or one late under the stock evaluator, reads what changed");
            }
        }
        if self.hole_cone().iter().any(|r| changed.contains(r)) {
            return Err("a rule that faulted, or what reads it or the shrugs, is reached by what changed");
        }
        if self.lat.subs().any(|(_, x)| x.reads.iter().any(|b| changed.contains(b))) {
            return Err("a dominance rule reads what changed");
        }
        // a world that keeps no witness has no firing to name what a fact rests on: only the monotone part is kept
        if self.prov.no_witness && !paged && (!plan.reset.is_empty() || !plan.negs.is_empty() || !plan.call_rels.is_empty()) {
            return Err("the world keeps no witness, and what a negation or an aggregate withdraws is found through the firings");
        }
        Ok(())
    }

    /// Every fact of a reset rule's head goes, and what rests on it, with the calls made: they are read before anything is
    /// retired.
    fn forced_facts(&mut self, plan: &Plan) -> Vec<FactId> {
        let mut forced: Vec<FactId> = Vec::new();
        let mut gone: HashSet<Sym> = self.rules.iter().filter(|r| plan.reset_after.contains(&r.id)).map(|r| r.clause.head.rel).collect();
        gone.extend(plan.call_rels.iter().copied());
        for rel in gone {
            for id in self.store.rel_all(&self.h, rel) {
                if !self.store.rec(id).base() {
                    forced.push(id);
                }
            }
        }
        forced.sort_unstable();
        forced
    }


    /// A base fact of a relation that changed stays, and its firings are made again by the rules fired again.
    fn withdraw_based(&mut self, plan: &Plan) {
        let mut based: Vec<FactId> = Vec::new();
        for rel in &plan.dirty {
            based.extend(self.store.rel_all(&self.h, *rel).into_iter().filter(|id| self.store.rec(*id).base() && self.store.support_count(*id) > 0));
        }
        if !based.is_empty() {
            self.withdraw_firings(&based, |_, _| true);
        }
    }

    /// The facts to take out are taken, the reset cells sealed again, and the staged rules that lose what they staged
    /// forget it; the caches a changed world reads are dropped.
    fn take_out_and_reset(&mut self, plan: &Plan, consumers: &[FactId], d: &mut AddDelta) {
        if !consumers.is_empty() {
            self.take_out(consumers);
            self.store.sweep();
        }
        d.stacked_cells = if plan.reset_after.is_empty() { 0 } else { self.reset_cells(&plan.reset_after) };
        if !plan.reset.is_empty() || !consumers.is_empty() || !plan.negs.is_empty() {
            self.support_ix = None;
        }
        self.memo.height_memo.clear();
        if !plan.call_rels.is_empty() {
            self.drop_done();
        }
        self.staged.retain(|_, f| !plan.unstage.contains(&f.rule));
        // a staged rule that aggregates what changed stages again over cells sealed again
        let staged_cells: HashSet<Sym> = plan.staged.iter().filter(|r| plan.unstage.contains(&r.id) && (r.has_agg || r.has_thr)).map(|r| r.id).collect();
        if !staged_cells.is_empty() {
            d.stacked_cells += self.reset_cells(&staged_cells);
            self.support_ix = None;
        }
    }

}


impl LatticeState {

    /// The cells of the order lattices stand in the store at their values, closed, and the values they replaced stand as ghosts, as the evaluation left them. A
    /// lattice of dominance or a join keeps more than that, and is restored from what was kept with it (`latkept.rs`).
    fn restore_lattices(&mut self, h: &Heap, store: &mut Store, kept: Vec<super::Tok>) -> bool {
        if self.has_cells() {
            store.index_citers();
        }
        if self.lattice_keeps() {
            return self.lattices_from(kept).unwrap_or(false);
        }
        let lats: Vec<(Sym, usize)> = self.algebras.iter().filter_map(|(r, a)| a.cell.map(|(n, _)| (*r, n))).collect();
        for (rel, n) in lats {
            for id in store.rel_all(h, rel) {
                if store.alive(id) && store.arity(id) == n {
                    let key: Box<[Term]> = store.args(id)[..n - 1].into();
                    self.pass.cur.insert((rel, store.rec(id).persp, key), id);
                }
            }
            self.pass.closed.insert(rel);
        }
        let ids = if !self.has_cells() { Vec::new() } else { store.firing_keys() };
        for id in ids.into_iter().filter(|id| !store.alive(*id)) {
            let r = store.rec(id);
            if let Some((n, _)) = self.algebra(r.rel).cell.filter(|(n, _)| store.arity(id) == *n) {
                self.pass.superseded.insert(id);
                let key: Box<[Term]> = store.args(id)[..n - 1].into();
                self.pass.history.entry((r.rel, r.persp, key)).or_default().push(id);
            }
        }
        true
    }
}


