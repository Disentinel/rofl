//! The facts whynot's walk (`rofl::wn`) reads, off the workers' rows: no store of the current engine filled.

use crate::mesh::plan::Program;
use crate::mesh::store::Set;
use crate::mesh::val::{self, Val};
use crate::mesh::HashMap;
use rofl::engine::{ERule, Eval};
use rofl::reflect::{Clause, Lit, Temporal, Vocab};
use rofl::term::*;
use rofl::wn::{Beyond, Facts};
use std::sync::Arc;

pub struct Rows<'a> {
    pub e: &'a mut Eval,
    pub prog: &'a Program,
    pub sets: &'a [Vec<Set>],
    /// The world read what a hole left unknown, or holds a shrug: the walk does not say those.
    pub open: bool,
    rels: HashMap<String, usize>,
    /// The rows of a relation by the values at the places bound: (relation, places) to values to (worker, row).
    ix: HashMap<(usize, u64), HashMap<Vec<Val>, Vec<(u32, u32)>>>,
}

impl<'a> Rows<'a> {
    pub fn new(e: &'a mut Eval, prog: &'a Program, sets: &'a [Vec<Set>], open: bool) -> Rows<'a> {
        let rels = prog.rels.iter().enumerate().map(|(i, r)| (r.name.clone(), i)).collect();
        Rows { e, prog, sets, open, rels, ix: HashMap::default() }
    }

    fn rows(&mut self, rel: usize, places: u64, key: &[Val]) -> Vec<(u32, u32)> {
        let sets = self.sets;
        let ix = self.ix.entry((rel, places)).or_insert_with(|| {
            let mut ix: HashMap<Vec<Val>, Vec<(u32, u32)>> = HashMap::default();
            for (w, sh) in sets.iter().enumerate() {
                let s = &sh[rel];
                for i in 0..s.n {
                    if s.superseded(i) {
                        continue;
                    }
                    let r = if s.w == 0 { &[][..] } else { s.row(i) };
                    let k: Vec<Val> = (0..r.len()).filter(|j| places >> j & 1 == 1).map(|j| r[j]).collect();
                    ix.entry(k).or_default().push((w as u32, i as u32));
                }
            }
            ix
        });
        ix.get(key).cloned().unwrap_or_default()
    }
}

/// A ground term as a value of the workers, made where it is not held yet.
fn val_of(h: &Heap, t: Term) -> Val {
    let d = val::dict();
    match t.kind() {
        TermK::Int(n) => val::int(n),
        TermK::Atom(s) => d.atom(h.name(s)),
        TermK::Str(s) => d.str(h.name(s)),
        TermK::Func(i) => {
            let args: Vec<Val> = h.fargs(i).iter().map(|a| val_of(h, *a)).collect();
            d.func(d.atom(h.name(h.fname(i))), &args)
        }
        _ => d.atom("?"),
    }
}

impl Facts for Rows<'_> {
    fn h(&mut self) -> &mut Heap {
        &mut self.e.h
    }

    fn v(&self) -> &Vocab {
        &self.e.v
    }

    fn plain(&self) -> bool {
        self.e.plain
    }

    fn rules_of(&self, rel: Sym) -> Vec<Arc<ERule>> {
        self.e.rules_of(rel)
    }

    fn written(&self, id: Sym) -> Option<Clause> {
        self.e.written(id)
    }

    fn matches(&mut self, l: &Lit, s: &Subst) -> Result<Vec<(Subst, String)>, Beyond> {
        if l.temporal != Temporal::Now || self.e.read_beyond_store(l) {
            return Err(Beyond("a literal not read off the facts".into()));
        }
        let h = &mut self.e.h;
        let Some(persp) = walk(h, l.persp, s).as_atom() else { return Err(Beyond("a book not bound".into())) };
        let name = format!("{}[{}]", h.name(l.rel), h.name(persp));
        let Some(&rel) = self.rels.get(&name) else { return Ok(Vec::new()) };
        if self.prog.rels[rel].lat.is_some() {
            return Err(Beyond("a lattice read".into()));
        }
        let args: Vec<Term> = l.args.iter().map(|a| resolve(h, *a, s)).collect();
        let mut places = 0u64;
        let mut key = Vec::new();
        for (j, a) in args.iter().enumerate() {
            if h.is_ground(*a) && j < 64 {
                places |= 1 << j;
                key.push(val_of(h, *a));
            }
        }
        let found = self.rows(rel, places, &key);
        let h = &mut self.e.h;
        let mut out: Vec<(String, Subst)> = Vec::new();
        for (w, i) in found {
            let set = &self.sets[w as usize][rel];
            let row: Vec<Term> = if set.w == 0 { Vec::new() } else { set.row(i as usize).iter().map(|v| crate::mesh::whynot::term_in(h, *v)).collect() };
            if row.len() != args.len() {
                continue;
            }
            let Some(s2) = unify_all(h, &args, &row, s) else { continue };
            out.push((rofl::store::fact_key(h, l.rel, persp, &row), s2));
        }
        out.sort_by(|a, b| cmp_js(&a.0, &b.0));
        Ok(out.into_iter().map(|(k, s)| (s, k)).collect())
    }

    fn special(&mut self, l: &Lit) -> Option<Beyond> {
        if self.open {
            return Some(Beyond("unknowns or shrugs".into()));
        }
        let h = &self.e.h;
        let p = l.persp.as_atom().map(|p| h.name(p).to_string()).unwrap_or_default();
        let name = format!("{}[{}]", h.name(l.rel), p);
        self.rels.get(&name).filter(|&&r| self.prog.rels[r].lat.is_some()).map(|_| Beyond("a lattice value".into()))
    }

    fn unloaded(&mut self, rel: Sym) -> String {
        let pre = format!("{}[", self.e.h.name(rel));
        let held = |r: usize| self.sets.iter().any(|sh| sh[r].n > 0);
        let Some(&uc) = self.rels.get("unit_concludes[main]") else { return String::new() };
        if !held(uc) || self.prog.rels.iter().enumerate().any(|(i, r)| r.name.starts_with(&pre) && held(i)) {
            return String::new();
        }
        let d = val::dict();
        let mut units: Vec<String> = Vec::new();
        for sh in self.sets {
            for r in sh[uc].held() {
                if let [u, x] = r {
                    if d.text(*x).as_deref() == Some(self.e.h.name(rel)) {
                        units.extend(d.text(*u));
                    }
                }
            }
        }
        units.sort_by(|a, b| cmp_js(a, b));
        units.dedup();
        match units.len() {
            0 => ", and no unit of the model concludes it".into(),
            1 => format!(": {} concludes it and is not loaded", units[0]),
            _ => format!(": {} conclude it and are not loaded", units.join(", ")),
        }
    }
}
