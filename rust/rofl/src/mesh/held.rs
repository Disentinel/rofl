//! A WORLD MESH EVALUATED, KEPT FOR QUESTIONS ASKED OF IT AFTER (`rofl serve`): its program, the sets the workers
//! handed over and its rows, answered as the questions of a run are (`ask`, `why`, `whynot` of mod.rs's hand).

use super::store::Shard;
use super::plan::Program;
use super::store::Set;
use super::{ask, image, why, wn};
use std::sync::{Arc, Mutex};

pub struct Held {
    pub(super) prog: Arc<Program>,
    pub(super) sets: Arc<Mutex<Vec<Vec<Set>>>>,
    pub(super) unk: Vec<(usize, Vec<u64>)>,
    /// the rows, where no wall cut them
    pub(super) rows: Option<image::Image>,
    /// a change taken by delta made a history of a lattice, which explains nothing (delta.rs, `ages`)
    pub(super) aged: bool,
    /// the tags its program declared, which its explanations name
    pub(super) tags: std::collections::BTreeMap<String, String>,
    /// what its tick began with, staged by the one before
    pub(super) staged: std::collections::BTreeMap<String, Vec<u64>>,
    /// why each of those holds, as the tick before said it, and the tick this is
    pub(super) past: Option<Arc<crate::mesh::HashMap<String, String>>>,
    pub(super) at: i64,
    /// what its workers held beside their sets, where it takes a change on itself
    pub(super) warm: Option<super::warm::Warm>,
    /// what the last change moved of the rows it holds, where it took one itself
    pub(super) moved: Option<super::warm::Moved>,
    /// where each fact lies, as the first why of it found it
    pub(super) index: Mutex<Option<Arc<why::At>>>,
}

impl Held {
    /// A question of one literal answered from the rows, and where its values are placed; None where the rows do not
    /// answer it.
    pub fn ask(&self, q: &str) -> Option<super::Told> {
        if self.outside(q.split(['(', '[']).next().unwrap_or("").trim()) {
            return None;
        }
        let told = |rels: &[ask::Rows], coned: bool| {
            let a = ask::answer(rels, coned, false, q)?;
            let at = ask::places(rels, &a, q);
            Some((q.to_string(), a, at))
        };
        match self.rows.as_ref() {
            Some(img) => told(&img.rows(), img.coned),
            None => {
                self.warm.as_ref()?;
                let sets = self.sets.lock().unwrap();
                ask::of_sets(&self.prog, q, |r, of| self.rows_among(&sets, r, of), |rels| ask::answer(rels, self.prog.coned.is_some(), false, q))
            }
        }
    }

    /// The world kept at `path` with the workers' `state`, for the next run to take a change on by delta
    /// (`--resume`); false where no wall-free rows were kept.
    pub fn keep(&self, path: &str, state: &[u64]) -> bool {
        self.words(state).is_some_and(|w| image::write_words(path, &w).is_ok())
    }

    /// The session filled as `--fill` fills it at the end of the evaluation: every row and derivation, the unknowns
    /// and where each was reached from, put in its store. What a question the rows do not answer reads.
    pub fn fill(&self, s: &mut crate::session::Session) {
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        super::whynot::fill(s, &self.prog, &shards, &self.staged);
        super::whynot::closures(s, &self.prog, &shards);
        super::whynot::unknowns(s, &self.prog, &shards, &self.unk);
        let shards = Shard::of(&sets);
        super::whynot::vias(s, &self.prog, &shards);
        super::whynot::marks(s, &self.prog);
        s.eval.store.dirty = false;
    }

    /// How many rows the world holds of `rel`, in the book `persp` or in any; None where its rows were not kept
    /// or it is no relation of the world.
    pub fn count(&self, rel: &str, persp: Option<&str>) -> Option<usize> {
        if self.outside(rel) {
            return None;
        }
        let asked = |name: &str| name.split_once('[').is_some_and(|(n, b)| n == rel && persp.is_none_or(|p| b.strip_suffix(']') == Some(p)));
        let Some(img) = &self.rows else {
            let sets = self.sets.lock().unwrap();
            let of: Vec<usize> = self.warm.as_ref().map(|_| self.prog.rels.iter().enumerate().filter(|(_, r)| asked(&r.name)).map(|(i, r)| r.fin.unwrap_or(i)).collect())?;
            return (!of.is_empty()).then(|| of.iter().map(|&r| self.rows_held(&sets, r).0).sum());
        };
        let rels = img.rows();
        let of: Vec<_> = rels.iter().filter(|r| asked(r.name)).collect();
        (!of.is_empty()).then(|| of.iter().map(|r| r.n).sum())
    }

    /// The world with the workers' `state` as the words of a kept file; None where no wall-free rows were kept.
    /// The rows alone, without the workers' state, under `note`: what a world raised unchanged answers from.
    pub fn rows_words(&self, note: &str) -> Option<Vec<u64>> {
        let img = self.rows.as_ref()?;
        Some(image::encode(note, img.coned, self.aged, &img.rows(), &[]))
    }

    pub fn words(&self, state: &[u64]) -> Option<Vec<u64>> {
        let img = self.rows.as_ref()?;
        Some(image::encode("", img.coned, self.aged, &img.rows(), state))
    }

    /// The why of `f` as mesh tells it, and whether it holds; None where the world kept no derivation.
    /// Whether the world kept its derivations, which a why reads.
    pub fn witnessed(&self) -> bool {
        self.prog.wit
    }

    /// Whether a derivation it holds may be of a history no evaluation afresh makes (delta.rs, `ages`).
    pub fn aged(&self) -> bool {
        self.aged
    }

    /// Whether it explains `asked` as the world evaluated afresh would (delta.rs, `told_by_history`).
    pub fn explains(&self, asked: &str) -> bool {
        self.prog.wit && !(self.aged && super::delta::told_by_history(&self.prog, asked))
    }

    /// Whether it keeps derivations: a world that seals its provenance keeps none.
    pub fn proven(&self) -> bool {
        self.prog.wit
    }

    pub fn why(&self, s: &mut crate::session::Session, f: &str, all: bool) -> Option<(String, bool)> {
        if !self.prog.wit {
            return None;
        }
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        let (text, holds) = self.tagged(|| why::Why::with(&self.prog, &shards, self.index(&shards), Some(s)).ask(f, all));
        Some((text.strip_suffix("\n\n").or_else(|| text.strip_suffix('\n')).unwrap_or(&text).to_string(), holds))
    }

    /// The whynot of `f` walked over the rows with the reference's bounds: whether it holds, and the text; None where
    /// the walk cannot read the world.
    pub fn whynot(&self, s: &mut crate::session::Session, f: &str, b: &crate::engine::WhynotBounds) -> Option<(bool, String)> {
        let lit = s.eval.parse_lit(f).ok()?;
        if !lit.persp_explicit {
            let name = s.eval.h.name(lit.rel).to_string();
            if let Some(t) = bare_name_in_other_books(&self.prog, &name) { return Some((false, t)); }
        }
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        let mut rows = wn::Rows::new(&mut s.eval, &self.prog, &shards, &self.unk).staged(&self.staged);
        let (holds, text) = self.tagged(|| crate::wn::whynot(&mut rows, &lit, b, Some(f.trim()))).ok()?;
        Some((holds, text.strip_suffix("\n\n").unwrap_or(&text).to_string()))
    }

    /// `whynot` by file over the rows (`wn::whynot_files`); None where the rows cannot say it.
    pub fn whynot_files(&self, e: &mut crate::engine::Eval, lit: &crate::reflect::Lit, b: &crate::engine::WhynotBounds, vols: &[(String, String)], only: Option<&str>) -> Option<Vec<crate::engine::WhynotFile>> {
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        let mut rows = wn::Rows::new(e, &self.prog, &shards, &self.unk).staged(&self.staged);
        self.tagged(|| crate::wn::whynot_files(&mut rows, lit, b, vols, only)).ok()
    }
}

impl Held {
    /// The why of a fact a relation answered on demand holds (`why_called`), over the rows held.
    pub fn why_called(&self, s: &mut crate::session::Session, lit: &crate::reflect::Lit, all: bool) -> Option<String> {
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        self.prog.wit.then(|| self.tagged(|| why_called(&self.prog, &shards, &self.unk, &self.index(&shards), s, lit, all))).flatten()
    }

    /// The answers of one literal over the rows, a relation answered on demand unfolded at the call; None where the
    /// rows cannot say them (a call past the depth wall, a world with conflicts).
    pub fn answers(&self, e: &mut crate::engine::Eval, lit: &crate::reflect::Lit) -> Option<crate::wn::Answers> {
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        let mut rows = wn::Rows::new(e, &self.prog, &shards, &self.unk);
        self.tagged(|| crate::wn::answers(&mut rows, lit)).ok()
    }

    /// Every solution of a body under `s0` over the rows; None where the rows cannot say them.
    pub fn solutions(&self, e: &mut crate::engine::Eval, c: &crate::reflect::Clause, s0: crate::term::Subst) -> Option<Vec<crate::term::Subst>> {
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        let mut rows = wn::Rows::new(e, &self.prog, &shards, &self.unk);
        self.tagged(|| crate::wn::solutions(&mut rows, c, s0)).ok()
    }
}

impl Held {
    /// Where each fact lies, made at the first question that asks it and kept with the world.
    fn index(&self, shards: &[Shard]) -> Arc<why::At> {
        Arc::clone(self.index.lock().unwrap().get_or_insert_with(|| why::At::of_shards(shards)))
    }

    /// `f` run with this world's tags, its tick and what it staged before the ones its explanations read, one run at
    /// a time in the process.
    fn tagged<R>(&self, f: impl FnOnce() -> R) -> R {
        let _one = super::alone();
        let was = std::mem::replace(&mut *why::TAGS.lock().unwrap(), self.tags.clone());
        let past = why::PAST.swap(self.past.clone());
        let at = super::eval::TICK.swap(self.at, std::sync::atomic::Ordering::Relaxed);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        *why::TAGS.lock().unwrap() = was;
        why::PAST.swap(past);
        super::eval::TICK.store(at, std::sync::atomic::Ordering::Relaxed);
        r.unwrap_or_else(|p| std::panic::resume_unwind(p))
    }
}

/// A world's image and its workers' state on disk (`--keep-state`), which the next evaluation of the world takes a
/// change on from by delta (`--resume`); the file goes with the last holder.
pub struct Kept(pub std::path::PathBuf);

impl Drop for Kept {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A bare name is [main]'s: where the relation has nothing there and something in other books, the answer that names
/// them, so that a whynot of it does not read as a statement about another relation.
pub fn bare_name_in_other_books(prog: &Program, name: &str) -> Option<String> {
    let mut books: Vec<&str> = Vec::new();
    for r in prog.rels.iter() {
        let (n, book) = crate::mesh::val::book_of(&r.name);
        if n != name { continue; }
        if book == "main" { return None; }
        if !books.contains(&book) { books.push(book); }
    }
    books.first()?;
    let said: Vec<String> = books.iter().map(|b| format!("{name}[{b}]")).collect();
    Some(format!("`{name}` has nothing in [main] and rules or facts in {}: a bare name is [main]'s, so whynot asks one book; write {first_said} to say which", said.join(", "), first_said = said[0]))
}

/// THE WHY OF A FACT A RELATION ANSWERED ON DEMAND HOLDS, which no row keeps: the rule its call unfolded to, and each
/// premise of that rule's body told as a why tells it, a call unfolded again. None where the rows cannot say it or it
/// does not hold.
pub(super) fn why_called(prog: &Program, shards: &[Shard], unk: &[(usize, Vec<u64>)], at: &std::sync::Arc<why::At>, s: &mut crate::session::Session, lit: &crate::reflect::Lit, all: bool) -> Option<String> {
    let mut rows = wn::Rows::new(&mut s.eval, prog, shards, unk);
    let mut counter = rows.e.rename_counter;
    let proofs = crate::wn::proofs(&mut rows, lit, &mut counter).ok()?;
    rows.e.rename_counter = counter;
    Called { prog, shards, at, proofs: &proofs, all }.tell(s, lit, 0)
}

/// The proofs found of one question's calls, and what tells the premises no call answers.
struct Called<'a> {
    prog: &'a Program,
    shards: &'a [Shard<'a>],
    at: &'a std::sync::Arc<why::At>,
    proofs: &'a crate::wn::Proofs,
    all: bool,
}

impl Called<'_> {
    /// The first proof of `lit`, an answer found, its premises told below it.
    fn tell(&self, s: &mut crate::session::Session, lit: &crate::reflect::Lit, depth: usize) -> Option<String> {
        use crate::reflect::BodyElem;
        let found = self.proofs.get(&crate::wn::answer_key(&mut s.eval.h, lit))?;
        let (rid, body) = found.first().map(|p| (p.rule, &p.body))?;
        let key = |e: &mut crate::engine::Eval, l: &crate::reflect::Lit| {
            let mut k = String::new();
            crate::store::resolved_lit_key(&mut e.h, l.rel, l.persp, &l.args, &crate::term::Subst::default(), &mut k);
            k
        };
        let pad = "  ".repeat(depth);
        let mut out = vec![format!("{pad}{}  <= {} @tick 0", key(&mut s.eval, lit), s.eval.h.name(rid))];
        for b in body {
            match b {
                BodyElem::Pos(l) if s.eval.demand.answers_open(l.rel) => out.push(self.tell(s, l, depth + 1)?),
                BodyElem::Pos(l) => {
                    let k = key(&mut s.eval, l);
                    let counter = s.eval.rename_counter;
                    let (t, holds) = why::Why::with(self.prog, self.shards, self.at.clone(), Some(&mut *s)).ask(&k, self.all);
                    s.eval.rename_counter = counter;
                    if !holds {
                        return None;
                    }
                    out.extend(t.trim_end_matches('\n').lines().map(|x| format!("{pad}  {x}")));
                }
                BodyElem::Neg(l) => {
                    let k = key(&mut s.eval, l);
                    out.push(format!("{pad}  not {k} [finite failure]"));
                    let t = why::neg_demo(&mut s.eval, &k, self.prog, self.shards, &mut None).unwrap_or_default();
                    out.extend(t.lines().filter(|x| !x.is_empty()).map(|x| format!("{pad}    {x}")));
                }
                BodyElem::Bi { op, l, r } => {
                    let h = &mut s.eval.h;
                    out.push(format!("{pad}  {} {} {} [builtin]", h.canon(*l), h.name(*op), h.canon(*r)));
                }
                BodyElem::Agg(_) => return None,
            }
        }
        if found.len() > 1 && !self.all {
            let n = found.len() - 1;
            out.push(format!("{pad}  [{n} more derivation{}: why all {}]", crate::wn::plural(n), key(&mut s.eval, lit)));
        }
        Some(out.join("\n"))
    }
}
