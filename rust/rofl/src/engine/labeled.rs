//! LABELED UNKNOWNS (docs/aggregates.md, "Labeled unknowns"): what a fault
//! leaves unknown has a name and a condition, and a group whose members rest
//! on such names alone is decided by what each value the names could be gives
//! it, not by the algebra of "Precise holes, as built".
//!
//! A label is one unknown value; the values it can be told apart by are the
//! constants the terms around it mention, and one class for all the rest, two
//! labels sharing a class or not (a REGION is one assignment of every label to
//! a constant or a class). A group's member count or total is folded over its
//! known members and the possibles present in each region; the same in every
//! region and it is the group's value, otherwise the value of the one label,
//! region by region, is a `$by`. More regions than `LABEL_REGIONS` and the
//! group is not decided: it is a hole whose shrug says how many there were.

use super::*;

impl Eval {
    /// The solution `s` passed an undecided step, so what it gives may not exist.
    pub(super) fn unsure(&mut self, mut s: Subst) -> Subst {
        if !self.is_unsure(&s) {
            s.push((self.v.s_unsure, Term::int(1)));
        }
        s
    }

    pub(super) fn is_unsure(&self, s: &Subst) -> bool {
        s.iter().any(|(k, _)| *k == self.v.s_unsure)
    }
}
