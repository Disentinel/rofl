//! THE FINISHED LAYER OF A FULL PASS. A world evaluated whole, or opened evaluated, notes what it holds (`Whole`); a
//! later full pass keeps the relations whose rules and premises nothing touched since: `clear_derived` leaves their
//! facts and firings and no rule concluding one fires. What stands is what the pass would derive again, so a world
//! evaluated in stages pays for its upper stage only.
//!
//! A relation is kept when every rule concluding it is a rule it had, with no lattice, dominance or tag, and every
//! relation it reads is kept, or a base relation no fact came into or left since and no rule concludes, or what the
//! kernel read off the program as it was loaded, or the shrugs or firings of one kept relation it names
//! (`shrug(r(X), ..)`, `derived_by($fact(r, ..), ..)`). A threshold is kept with what its sealing knew of its groups. A
//! relation a hole or a shrug names is kept with what the holes left unknown in it (`carry_kept`): the hole rows of its
//! rules stand, and its unknowns, with what each was reached from, are carried on to the readers evaluated again. A
//! relation a cell's or a lattice's hole names (their memos are the pass's), or (well-founded) an undefined row, is
//! evaluated again, and so is every one a hole names in a well-founded world (each round carries afresh) or one whose
//! rules read `unknown` (an `unknown(A)` is noted in the order the pass meets its strict readers). A relation answered on demand is kept only
//! while no rule evaluated again reads it: one could ask it otherwise. A world cut by a wall, or whose semantics
//! changed, keeps nothing.

use super::*;

#[derive(Clone, Default)]
pub struct Whole {
    tick: u32,
    well_founded: bool,
    rules: HashMap<Sym, Vec<String>>,
    special: HashSet<Sym>,
    faulted: HashSet<Sym>,
    unkept: HashSet<Sym>,
    pub(super) carry: Option<Rc<Carried>>,
}

/// What the unknowns of a whole evaluation were, for a later full pass to carry those of the relations it keeps.
#[derive(Clone, Default)]
pub(crate) struct Carried {
    carry: UnknownCarry,
    edges: Vec<(Node, Node)>,
    holes: Vec<(Term, Sym)>,
}

impl Eval {
    /// The relations the program concludes, by the canonical text of the rules concluding each.
    fn rules_by_head(&self) -> HashMap<Sym, Vec<String>> {
        let mut by: HashMap<Sym, Vec<String>> = HashMap::new();
        for r in self.rules.iter().filter(|r| r.clause.head.temporal != Temporal::Next) {
            by.entry(r.clause.head.rel).or_default().push(r.canon.clone());
        }
        for v in by.values_mut() {
            v.sort();
        }
        by
    }

    /// The relations the kernel answers or orders some other way than by firing their rules once over what they read.
    fn special_rels(&self) -> HashSet<Sym> {
        let mut s: HashSet<Sym> = self.lat.algebras.iter().filter(|(_, a)| a.cell.is_some() || a.tag.is_some()).map(|(r, _)| *r).collect();
        s.extend(self.ds.comps.iter().flat_map(|c| c.rels.iter().copied()));
        s
    }

    /// The relations the rows of `rels` name: a fact's, a rule's head, a lattice's.
    fn named_rels(&mut self, rels: &[Sym]) -> HashSet<Sym> {
        let rows: Vec<FactId> = rels.iter().flat_map(|&rel| self.store.rel_all(&self.h, rel)).collect();
        self.named_by(&rows)
    }

    pub(super) fn named_by(&self, rows: &[FactId]) -> HashSet<Sym> {
        let heads: HashMap<Sym, Sym> = self.rules.iter().map(|r| (r.id, r.clause.head.rel)).collect();
        let mut out = HashSet::new();
        let mut todo: Vec<Term> = rows.iter().flat_map(|&f| self.store.args(f).iter().copied()).collect();
        while let Some(t) = todo.pop() {
            match t.kind() {
                TermK::Atom(a) => {
                    out.insert(*heads.get(&a).unwrap_or(&a));
                }
                TermK::Func(i) => {
                    out.insert(self.h.fname(i));
                    todo.extend(self.h.fargs(i).iter().copied());
                }
                _ => {}
            }
        }
        out
    }

    /// The world is evaluated whole: what a later full pass may keep is read against it.
    pub(super) fn note_whole(&mut self) {
        self.store.base_moved.clear();
        if self.store.partial_eval {
            self.whole = None;
            return;
        }
        let faulted = self.named_rels(&[self.v.hole, self.v.shrug]);
        let mut unkept = if self.well_founded { self.named_rels(&[self.v.unknown]) } else { HashSet::new() };
        // a hole of a cell or a lattice says of it what the pass's memos knew (the regions a label spent, a widening's
        // enclosure, the groups a possible member reached): what it names is evaluated again
        let s_rule = self.v.s_rule_hole;
        let cells: Vec<FactId> = self.store.rel_all(&self.h, self.v.hole).into_iter().filter(|&f| !matches!(self.store.args(f)[0].kind(), TermK::Func(i) if self.h.fname(i) == s_rule)).collect();
        unkept.extend(self.named_by(&cells));
        let carry = (!faulted.is_empty()).then(|| self.carried_now());
        self.whole = Some(Rc::new(Whole {
            tick: self.store.tick,
            well_founded: self.well_founded,
            rules: self.rules_by_head(),
            special: self.special_rels(),
            faulted,
            unkept,
            carry,
        }));
    }

    /// The carry a full pass starts from: what the last whole evaluation left unknown in the relations this pass keeps,
    /// with what each was reached from, the holes that stand of their rules and every edge out of either. A reader
    /// evaluated again is carried them at its level as the whole evaluation carried them; the shrug rows are written
    /// again from them as from what this pass meets.
    fn carried_now(&self) -> Rc<Carried> {
        Rc::new(Carried { carry: self.lat.carry.clone(), edges: self.shrug.unk_edges.clone(), holes: self.shrug.holes_now.clone() })
    }

    /// The unknowns of a world opened evaluated are read back after it noted what it holds: the carry is noted again.
    pub(super) fn recarry_whole(&mut self) {
        let carry = self.carried_now();
        if let Some(w) = self.whole.as_mut().filter(|w| !w.faulted.is_empty()) {
            Rc::make_mut(w).carry = Some(carry);
        }
    }

}
