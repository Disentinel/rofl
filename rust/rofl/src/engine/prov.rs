//! PROVENANCE ON DEMAND. A provenanced world keeps a witness per firing (what
//! `why` renders) and, besides, a `derived_by(F, Rule, Tick)` row per fired
//! fact: 44% of the facts of a code world, read only by a rule that names
//! `derived_by`, by a query for it, and by the canonical state. Where no rule
//! reads it the row is not written when a rule fires: the firing is noted
//! (fact, rule, tick; twelve bytes) and `settle_provenance` writes the rows
//! the world would have held, from the notes, when something observes them.
//!
//! A note stands for a row only while its fact is alive and a firing of that
//! rule is still among its witnesses: the eager path retires a row on exactly
//! those events (`retire_fact`, `supersede`, a rule that no longer fires), so
//! the settled rows are the eager ones. A tick boundary settles first, the
//! frozen rows being what `why` reads of a past tick.

use super::*;

impl Eval {
    /// Write every row noted and not written, `derived_by` and `asserted_by`. Idempotent; the world is then as the
    /// eager one is, and stays lazy for what fires and is asserted after.
    pub fn settle_provenance(&mut self) {
        self.settle_derived();
        self.settle_assertions();
    }

    /// The `asserted_by` rows of the base facts asserted since the last call, where no rule reads them: a quarter of
    /// a code world's stored facts, each naming its fact by a term as large as the fact.
    pub fn settle_assertions(&mut self) {
        for (id, who, tick) in self.pending_assert.take() {
            // (a fact taken out, or one taken out and derived again since, is no assertion)
            if !self.store.alive(id) || !self.store.rec(id).base() {
                continue;
            }
            let rec = self.store.rec(id);
            let args = self.store.args(id).to_vec();
            let f = fact_term(&mut self.h, &self.v, rec.rel, rec.persp, &args);
            let (ab, kp) = (self.v.asserted_by, self.v.kernel_persp);
            self.store.add(&self.h, ab, kp, &[f, Term::atom(who), Term::int(tick as i64)], F_BASE);
        }
    }

    /// Write the `derived_by` rows of the firings noted since the last call.
    pub fn settle_derived(&mut self) {
        self.vsettle();
        if self.prov.pending.is_empty() {
            return;
        }
        let mut notes = self.prov.pending.take();
        notes.sort_unstable();
        notes.dedup();
        for (id, rule, tick) in notes {
            if !self.store.alive(id) || !self.store.fired_by(id, rule) {
                continue;
            }
            let rec = self.store.rec(id);
            let args = self.store.args(id).to_vec();
            let ft = fact_term(&mut self.h, &self.v, rec.rel, rec.persp, &args);
            let row = [ft, Term::atom(rule), Term::int(tick as i64)];
            self.store.put(&self.h, self.v.derived_by, self.v.kernel_persp, &row, 0);
        }
    }

    /// `canonicalState`: every row a reader can distinguish, the `derived_by`
    /// rows of the firings noted and not yet written among them, so the state of
    /// a lazy world is the state of the eager one.
    pub fn canonical_state(&mut self) -> String {
        self.settle_provenance();
        self.store.canonical_state(&self.h)
    }
}

/// Rows noted and not written: those a volume held, read where they lie, and those noted since. A batch notes
/// facts made one after another by one rule at one tick, so they are kept as runs: the first fact, how many, the
/// rule and the tick.
#[derive(Default, Clone)]
pub(crate) struct Notes {
    kept: crate::arena::Arena<u32>,
    own: Vec<[u32; 4]>,
}

impl Notes {
    pub(crate) fn push(&mut self, (f, r, t): (FactId, Sym, u32)) {
        match self.own.last_mut() {
            Some(x) if x[0] + x[1] == f && x[2] == r && x[3] == t => x[1] += 1,
            _ => self.own.push([f, 1, r, t]),
        }
    }
    fn runs(&self) -> impl Iterator<Item = [u32; 4]> + '_ {
        self.kept.chunks_exact(4).map(|x| [x[0], x[1], x[2], x[3]]).chain(self.own.iter().copied())
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.kept.is_empty() && self.own.is_empty()
    }
    pub(crate) fn iter(&self) -> impl Iterator<Item = (FactId, Sym, u32)> + '_ {
        self.runs().flat_map(|x| (x[0]..x[0] + x[1]).map(move |f| (f, x[2], x[3])))
    }
    /// What was noted of `ids` is noted no more.
    pub(crate) fn drop(&mut self, ids: &[FactId]) {
        let of = |x: &[u32; 4]| ids.iter().any(|f| (x[0]..x[0] + x[1]).contains(f));
        if !self.runs().any(|x| of(&x)) {
            return;
        }
        let mut own = Vec::new();
        for x in self.runs() {
            if !of(&x) {
                own.push(x);
                continue;
            }
            let mut cuts: Vec<u32> = ids.iter().copied().filter(|f| (x[0]..x[0] + x[1]).contains(f)).collect();
            cuts.sort_unstable();
            let mut from = x[0];
            for f in cuts.into_iter().chain([x[0] + x[1]]) {
                if f > from {
                    own.push([from, f - from, x[2], x[3]]);
                }
                from = f + 1;
            }
        }
        *self = Notes { kept: Default::default(), own };
    }
    pub(crate) fn take(&mut self) -> Vec<(FactId, Sym, u32)> {
        let all = self.iter().collect();
        *self = Notes::default();
        all
    }
    pub(crate) fn kept_bytes(&self) -> usize {
        (self.kept.len() + self.own.len() * 4) * 4
    }
    fn write(&self, w: &mut crate::arena::VolW) {
        w.arena_parts(&self.kept, &[self.own.as_flattened()]);
    }
    fn read(r: &mut crate::arena::VolR) -> Result<Notes, String> {
        let kept = r.arena::<u32>()?;
        if kept.len() % 4 != 0 {
            return Err("a volume's notes are not runs".into());
        }
        Ok(Notes { kept, own: Vec::new() })
    }
}

impl Eval {
    /// The rows noted and not written, as a volume keeps them: the opened world writes them when asked, as this one
    /// would, and keeping writes none.
    pub(crate) fn write_notes(&self, w: &mut crate::arena::VolW) {
        self.prov.pending.write(w);
        self.pending_assert.write(w);
        self.store.journal.write(w);
        w.u32(self.mesh_from.is_some() as u32);
        if let Some(t) = &self.mesh_from {
            w.u32(t.at);
            w.text(&String::from_utf8_lossy(&t.staged));
            w.text(&String::from_utf8_lossy(&t.carried));
        }
    }

    pub(crate) fn read_notes(&mut self, r: &mut crate::arena::VolR) -> Result<(), String> {
        self.prov.pending = Notes::read(r)?;
        self.pending_assert = Notes::read(r)?;
        self.store.journal = crate::journal::Journal::read(r)?;
        let tick = if r.u32()? == 1 { Some(crate::mesh::Staged { at: r.u32()?, staged: r.text()?.into(), carried: r.text()?.into() }) } else { None };
        self.goes_on_from(tick);
        Ok(())
    }

    /// The tick a world opened again was kept at: what the ticks before it staged and carried, its unknowns among it.
    pub(crate) fn goes_on_from(&mut self, tick: Option<crate::mesh::Staged>) {
        if let Some(t) = tick.filter(|_| crate::brk!("opened_forgets_the_tick" => false; true)) {
            self.mesh_tick_at = t.at;
            self.mesh_from = Some(std::sync::Arc::new(t));
        }
    }
}

impl LatticeState {
    /// The relations the `derived_by` premises of `rules` name, `$fact(Rel, ..)`
    /// with `Rel` written; `None` where a premise names none (its fact a variable),
    /// where a dominance reads provenance, or where the policy says a rule reads it
    /// and none is found: every relation is then written as it fires.
    pub(super) fn provenance_readers(&self, h: &Heap, v: &Vocab, rules: &[DRule]) -> Option<HashSet<Sym>> {
        let mut out = HashSet::new();
        for r in rules {
            for l in r.clause.body.iter().flat_map(|b| b.lits_deep()) {
                if l.rel != v.derived_by {
                    continue;
                }
                let TermK::Func(i) = l.args.first()?.kind() else { return None };
                if h.fname(i) != v.s_fact {
                    return None;
                }
                out.insert(h.fargs(i).first()?.as_atom()?);
            }
        }
        (!out.is_empty() && self.subs().next().is_none()).then_some(out)
    }
}

impl ProvState {
}
