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



impl Eval {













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
