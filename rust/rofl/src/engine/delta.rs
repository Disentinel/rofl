//! WHAT A RETRACTION LEAVES OF THE ENGINE'S OLD ONE-FACT DELTA: the machinery the set's pass (addition.rs
//! `retract_set`, the one path a fact leaves an evaluated world by since 2026-11-18) and the additions share, the
//! window a delta fires in, the cells it resets and kills, the firings it withdraws, what it stages again, and
//! `Delta`, what `Session::retract_delta` answers (the set's pass in `set`). The one-fact delta itself (cells subtracted,
//! a lattice's cone, the readers read again whole) was deleted: the set's pass takes what it took
//! (f_the_one_fact_fallback_is_a_debt).
use crate::store::Prem;
use super::datastrat::DsComp;
use super::*;

/// What a retraction did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    /// cells the fact supported
    pub cells: usize,
    /// of those, updated by subtraction
    pub subtracted: usize,
    /// members taken out of a subtracted cell
    pub members_dropped: usize,
    /// members that kept their place under another derivation
    pub members_rederived: usize,
    /// cells derived again from their facts
    pub rederived: usize,
    /// facts the cells' readers concluded again
    pub refired: usize,
    /// facts the cells' readers lost
    pub retired: usize,
    /// derivations of a counting tag (`p@count`) that cited the fact, and
    /// went with it
    pub withdrawn: usize,
    /// lattice facts that rested on the fact, through each other, taken out
    /// and derived again
    pub cone: usize,
    /// facts of plain rules that rested on what changed, taken out and
    /// derived again
    pub consumers: usize,
    /// rules that negate or aggregate what changed, read again whole
    pub stacked_rules: usize,
    /// relations a hole or a shrug may move that the change reached, evaluated again after the rest
    pub holed: usize,
    /// cells of those rules, sealed again
    pub stacked_cells: usize,
    /// staged facts (`@next`) that rested on what changed, taken out
    pub restaged: usize,
    /// components stratified by their data, read again whole (`ds_walk` and all)
    pub components: usize,
    /// facts a rule answered on demand concluded at a call, taken out with the calls that made them
    pub demanded: usize,
    /// the fact taken out by the set's pass (`retract_set`) where this one is not worked out, and what it did
    pub set: Option<Box<AddDelta>>,
}

impl Eval {










}

impl LatticeState {

}
