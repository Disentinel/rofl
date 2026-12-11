//! The facts whynot's walk (`crate::wn`) reads, off the workers' rows: no store of the current engine filled.

use crate::mesh::plan::Program;
use crate::mesh::store::Set;
use crate::mesh::val::{self, Val};
use crate::mesh::HashMap;
use crate::engine::{ERule, Eval};
use crate::reflect::{Clause, Lit, Temporal, Vocab};
use crate::term::*;
use crate::wn::{Beyond, Facts};
use std::sync::Arc;

pub struct Rows<'a> {
    pub e: &'a mut Eval,
    pub prog: &'a Program,
    pub sets: &'a [Vec<Set>],
    /// The world holds what the walk does not say: a lattice's marks.
    pub open: bool,
    /// The tuples a hole left unknown, by relation, and the targets shrugs name (a relation alone: every tuple of
    /// it): the walk does not say those, nor what reads them.
    unknown: HashMap<usize, Vec<u64>>,
    shrugs: Vec<(String, Option<Vec<Val>>)>,
    rels: HashMap<String, usize>,
    /// The lattices a hole names a cell or the whole of.
    holed: crate::mesh::HashSet<String>,
    /// The rows of a relation by what a literal binds of them (`Spec`): (their key's hash, worker and row) sorted,
    /// a column: on disk past the memory wall.
    ix: HashMap<(usize, Vec<u64>), Vec<[u64; 2]>>,
    /// The facts a past tick staged, by the relation they came into (`p@next[book]`): what this tick stages into the
    /// same relation is the next tick's, not a fact here.
    staged: Option<&'a std::collections::BTreeMap<String, Vec<u64>>>,
}

impl<'a> Rows<'a> {
    /// Whether a literal, `args` its places bound, may read a tuple a hole left unknown, in any book its own may be.
    fn unknown_reads(&self, l: &Lit, args: &[Option<Val>]) -> bool {
        let h = &self.e.h;
        let name = h.name(l.rel);
        let book = h.is_ground(l.persp).then(|| l.persp.as_atom().map(|b| h.name(b).to_string())).flatten();
        self.unknown.iter().any(|(&rel, rows)| {
            let r = &self.prog.rels[rel];
            let Some((n, b)) = r.name.split_once('[') else { return false };
            n == name && book.as_deref().is_none_or(|x| b.trim_end_matches(']') == x) && (r.arity == 0 && args.is_empty() || r.arity == args.len() && rows.chunks(r.arity.max(1)).any(|row| args.iter().zip(row).all(|(a, v)| a.is_none_or(|a| a == *v))))
        })
    }

    pub fn new(e: &'a mut Eval, prog: &'a Program, sets: &'a [Vec<Set>], open: bool, unk: &[(usize, Vec<u64>)]) -> Rows<'a> {
        let mut unknown: HashMap<usize, Vec<u64>> = HashMap::default();
        for (i, rows) in unk {
            unknown.entry(i & !(3 << 40)).or_default().extend_from_slice(rows);
        }
        let rels = prog.rels.iter().enumerate().map(|(i, r)| (r.name.clone(), i)).collect();
        let d = val::dict();
        let mut holed = crate::mesh::HashSet::default();
        for (h, sh) in prog.hole.iter().flat_map(|&h| sets.iter().map(move |sh| (h, sh))) {
            for i in 0..sh[h].n {
                if let Some(val::Entry::Func(f, a)) = d.get(sh[h].row(i)[0]) {
                    if d.text(f).as_deref() == Some("$lattice") && a.len() >= 2 {
                        holed.insert(format!("{}[{}]", d.text(a[0]).unwrap_or_default(), d.text(a[1]).unwrap_or_else(|| "main".into())));
                    }
                }
            }
        }
        let shrugs = shrugged(prog, sets);
        Rows { e, prog, sets, open, unknown, shrugs, rels, holed, ix: HashMap::default(), staged: None }
    }

    /// The walk of a tick: a `p@next` fact is one a past tick staged.
    pub fn staged(mut self, staged: &'a std::collections::BTreeMap<String, Vec<u64>>) -> Rows<'a> {
        self.staged = Some(staged);
        self
    }

    /// The rows whose key under `spec` may be `key` (by its hash). `spec` per place: 0 nothing, 1 the value, else
    /// the name of its term and the arguments `spec >> 1` marks.
    fn rows(&mut self, rel: usize, spec: &[u64], key: &[Val]) -> Vec<(u32, u32)> {
        let sets = self.sets;
        let seed = val::hash_row(7, spec);
        let ix = self.ix.entry((rel, spec.to_vec())).or_insert_with(|| {
            let n: usize = sets.iter().map(|sh| sh[rel].n).sum();
            let mut ix: Vec<[u64; 2]> = crate::mesh::spill::column(|| Vec::with_capacity(n));
            let mut k: Vec<Val> = Vec::new();
            let d = val::dict();
            for (w, sh) in sets.iter().enumerate() {
                let s = &sh[rel];
                for i in 0..s.n {
                    if s.superseded(i) {
                        continue;
                    }
                    let r = if s.w == 0 { &[][..] } else { s.row(i) };
                    k.clear();
                    for (j, &sp) in spec.iter().enumerate().filter(|x| *x.1 != 0) {
                        let Some(&v) = r.get(j) else { continue };
                        if sp == 1 {
                            k.push(v);
                        } else if let Some(val::Entry::Func(n, a)) = d.get(v) {
                            k.push(n);
                            k.extend(a.iter().enumerate().filter(|(c, _)| c < &63 && (sp >> 1) >> c & 1 == 1).map(|x| *x.1));
                        } else {
                            k.push(0);
                        }
                    }
                    ix.push([val::hash_row(seed, &k), (w as u64) << 32 | i as u64]);
                }
            }
            ix.sort_unstable();
            ix
        });
        let h = val::hash_row(seed, key);
        let at = ix.partition_point(|x| x[0] < h);
        ix[at..].iter().take_while(|x| x[0] == h).map(|x| ((x[1] >> 32) as u32, x[1] as u32)).collect()
    }
}

/// A literal's argument as the rows' values spell it: a value, a variable, or a term to take apart.
enum Pat {
    Is(Val),
    Var(Sym),
    Func(Val, Vec<Pat>),
}

fn pat(h: &Heap, t: Term) -> Pat {
    match t.kind() {
        TermK::Var(x) => Pat::Var(x),
        TermK::Func(i) if !h.is_ground(t) => Pat::Func(val::dict().atom(h.name(h.fname(i))), h.fargs(i).iter().map(|a| pat(h, *a)).collect()),
        _ => Pat::Is(val_of(h, t)),
    }
}

/// Whether value `v` is an instance of `p`, its variables bound in `bound` as they are met.
fn fits(p: &Pat, v: Val, bound: &mut Vec<(Sym, Val)>) -> bool {
    match p {
        Pat::Is(x) => *x == v,
        Pat::Var(x) => match bound.iter().find(|b| b.0 == *x) {
            Some(b) => b.1 == v,
            None => {
                bound.push((*x, v));
                true
            }
        },
        Pat::Func(n, ps) => match val::dict().get(v) {
            Some(val::Entry::Func(m, vs)) => m == *n && vs.len() == ps.len() && ps.iter().zip(&vs).all(|(p, x)| fits(p, *x, bound)),
            _ => false,
        },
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
        self.e.on_demand(rel).unwrap_or_else(|| self.e.rules_of(rel))
    }

    fn on_demand(&self, rel: Sym) -> Option<Vec<Arc<ERule>>> {
        self.e.on_demand(rel)
    }

    fn written(&self, id: Sym) -> Option<Clause> {
        self.e.written(id)
    }

    fn matches(&mut self, l: &Lit, s: &Subst, limit: usize) -> Result<(usize, Vec<(Subst, String)>), Beyond> {
        if l.temporal != Temporal::Now || self.e.read_beyond_store(l) {
            return Err(Beyond("a literal not read off the facts".into()));
        }
        let h = &mut self.e.h;
        let Some(persp) = walk(h, l.persp, s).as_atom() else { return Err(Beyond("a book not bound".into())) };
        let name = format!("{}[{}]", h.name(l.rel), h.name(persp));
        let Some(&rel) = self.rels.get(&name) else { return Ok((0, Vec::new())) };
        // a lattice is read as its closed values, one a key, as a rule outside its recursion reads it
        let rel = self.prog.rels[rel].fin.unwrap_or(rel);
        let args: Vec<Term> = l.args.iter().map(|a| resolve(h, *a, s)).collect();
        // a tuple a hole left unknown is not known to hold or not: told otherwise
        if !self.unknown.is_empty() {
            let bound: Vec<Option<Val>> = args.iter().map(|a| h.is_ground(*a).then(|| val_of(h, *a))).collect();
            let mut at = l.clone();
            at.persp = Term::atom(persp);
            if self.unknown_reads(&at, &bound) {
                return Err(Beyond("unknowns or shrugs".into()));
            }
        }
        let h = &mut self.e.h;
        let mut places = 0u64;
        let mut key = Vec::new();
        let mut vars: Vec<Sym> = Vec::new();
        // each place bound or a variable of its own: every row the index gives matches
        let mut plain = args.len() < 64;
        let mut spec: Vec<u64> = vec![0; args.len()];
        let mut bykey: Vec<Val> = Vec::new();
        for (j, a) in args.iter().enumerate() {
            if h.is_ground(*a) {
                places |= 1 << j.min(63);
                key.push(val_of(h, *a));
                spec[j] = 1;
                bykey.push(val_of(h, *a));
            } else if let TermK::Var(v) = a.kind() {
                plain &= !vars.contains(&v);
                vars.push(v);
            } else {
                plain = false;
                // a term with variables in it is found by its name and the arguments it binds
                if let TermK::Func(i) = a.kind() {
                    let fa = h.fargs(i).to_vec();
                    let mask = fa.iter().enumerate().filter(|(c, x)| *c < 63 && h.is_ground(**x)).fold(0u64, |m, (c, _)| m | 1 << c);
                    spec[j] = 2 | mask << 1;
                    bykey.push(val::dict().atom(h.name(h.fname(i))));
                    bykey.extend(fa.iter().enumerate().filter(|(c, _)| mask >> c & 1 == 1).map(|(_, x)| val_of(h, *x)));
                }
            }
        }
        // a tick's `p@next` facts are those a past tick staged, given to this one as facts of `p`
        if let Some(st) = self.staged.filter(|_| name.contains("@next[")) {
            let given = st.get(&name.replacen("@next[", "[", 1)).map_or(&[][..], Vec::as_slice);
            let pats: Vec<Pat> = args.iter().map(|a| pat(&self.e.h, *a)).collect();
            let d = val::dict();
            let mut out: Vec<(String, &[Val])> = Vec::new();
            for row in given.chunks(args.len().max(1)).filter(|r| r.len() == args.len()) {
                let mut bound: Vec<(Sym, Val)> = Vec::new();
                if !pats.iter().zip(row).all(|(p, v)| fits(p, *v, &mut bound)) {
                    continue;
                }
                let mut k = format!("{name}(");
                for (j, v) in row.iter().enumerate() {
                    if j > 0 {
                        k.push(',');
                    }
                    d.canon(*v, &mut k);
                }
                k.push(')');
                out.push((k, row));
            }
            out.sort_by(|x, y| cmp_js(&x.0, &y.0));
            let n = out.len();
            let h = &mut self.e.h;
            let first = out.into_iter().take(limit).filter_map(|(k, row)| {
                let row: Vec<Term> = row.iter().map(|v| crate::mesh::whynot::term_in(h, *v)).collect();
                unify_all(h, &args, &row, s).map(|s2| (s2, k))
            }).collect();
            return Ok((n, first));
        }
        let indexed = spec.iter().any(|&x| x != 0);
        let found = if indexed { self.rows(rel, &spec, &bykey) } else { Vec::new() };
        let cands: Box<dyn Iterator<Item = (u32, u32)>> = if !indexed {
            Box::new(self.sets.iter().enumerate().flat_map(move |(w, sh)| {
                let s = &sh[rel];
                (0..s.n).filter(|&i| !s.superseded(i)).map(move |i| (w as u32, i as u32))
            }))
        } else {
            Box::new(found.into_iter())
        };
        let d = val::dict();
        let pats: Vec<Pat> = if plain { Vec::new() } else { args.iter().map(|a| pat(&self.e.h, *a)).collect() };
        // how many match, and the first `limit` by their keys: no more held than those
        let mut n = 0usize;
        let mut out: Vec<(String, u32, u32)> = Vec::new();
        let mut k = String::new();
        for (w, i) in cands {
            let set = &self.sets[w as usize][rel];
            let row = if set.w == 0 { &[][..] } else { set.row(i as usize) };
            if row.len() != args.len() {
                continue;
            }
            let fits_row = if plain {
                let mut j = 0;
                (0..row.len()).filter(|c| places >> c & 1 == 1).all(|c| {
                    j += 1;
                    row[c] == key[j - 1]
                })
            } else {
                let mut bound: Vec<(Sym, Val)> = Vec::new();
                pats.iter().zip(row).all(|(p, v)| fits(p, *v, &mut bound))
            };
            if !fits_row {
                continue;
            }
            n += 1;
            k.clear();
            k.push_str(&name);
            k.push('(');
            for (j, v) in row.iter().enumerate() {
                if j > 0 {
                    k.push(',');
                }
                d.canon(*v, &mut k);
            }
            k.push(')');
            if out.len() < limit || out.last().is_some_and(|x| cmp_js(&k, &x.0).is_lt()) {
                let at = out.partition_point(|x| cmp_js(&x.0, &k).is_le());
                out.insert(at, (k.clone(), w, i));
                out.truncate(limit);
            }
        }
        let h = &mut self.e.h;
        let first = out.into_iter().filter_map(|(k, w, i)| {
            let set = &self.sets[w as usize][rel];
            let row: Vec<Term> = if set.w == 0 { Vec::new() } else { set.row(i as usize).iter().map(|v| crate::mesh::whynot::term_in(h, *v)).collect() };
            unify_all(h, &args, &row, s).map(|s2| (s2, k))
        }).collect();
        Ok((n, first))
    }

    fn special(&mut self, l: &Lit) -> Option<Beyond> {
        let h = &self.e.h;
        if self.open {
            return Some(Beyond("unknowns or shrugs".into()));
        }
        let name = h.name(l.rel).to_string();
        let args: Vec<Option<Val>> = l.args.iter().map(|a| h.is_ground(*a).then(|| val_of(h, *a))).collect();
        let any = crate::mesh::eval::any();
        let fits = |row: &[Val]| row.len() == args.len() && args.iter().zip(row).all(|(a, v)| *v == any || a.is_none_or(|a| a == *v));
        if self.shrugs.iter().any(|(r, t)| *r == name && t.as_deref().is_none_or(fits)) || self.unknown_reads(l, &args) {
            return Some(Beyond("unknowns or shrugs".into()));
        }
        None
    }

    fn cell(&mut self, rel: Sym, persp: Sym) -> Result<Option<crate::wn::Cell>, Beyond> {
        let (name, book) = (self.e.h.name(rel), self.e.h.name(persp));
        if self.rels.contains_key(&format!("{name}@count[{book}]")) {
            return Err(Beyond("a counting tag".into()));
        }
        let full = format!("{name}[{book}]");
        if self.holed.contains(&full) {
            return Err(Beyond("a cell with a hole".into()));
        }
        let Some(&r) = self.rels.get(&full) else { return Ok(None) };
        let Some(op) = &self.prog.rels[r].lat else { return Ok(None) };
        let Some(op) = crate::cell::AggOp::from_name(op) else { return Err(Beyond("a subsumption cell".into())) };
        let tag = crate::mesh::why::TAGS.lock().unwrap().get(&full).and_then(|t| crate::cell::TagAlg::from_name(t)).map(|t| t.name());
        Ok(Some(crate::wn::Cell { op, arity: self.prog.rels[r].arity, tag }))
    }

    fn sub(&mut self, rel: Sym, persp: Sym) -> Result<Option<std::sync::Arc<crate::engine::Sub>>, Beyond> {
        let Some(sub) = self.e.lat.algebra(rel).sub.clone() else { return Ok(None) };
        if self.holed.contains(&format!("{}[{}]", self.e.h.name(rel), self.e.h.name(persp))) {
            return Err(Beyond("a subsumption cell with a hole".into()));
        }
        Ok(Some(sub))
    }

    fn agg_cells(&mut self, rid: Sym, k: usize) -> Result<crate::wn::AggCells, Beyond> {
        let d = val::dict();
        let id = d.atom(self.e.h.name(rid));
        let Some(ag) = self.prog.aggs.iter().find(|a| a.cell.as_ref().is_some_and(|c| c.0 == id && c.1 == k as i64 + 1)) else {
            return Err(Beyond("an aggregate mesh keeps no cells of".into()));
        };
        // a cell of it that is a hole is told otherwise: its key's values, by their text
        let mut holes = Vec::new();
        for (h, sh) in self.prog.hole.iter().flat_map(|&h| self.sets.iter().map(move |sh| (h, sh))) {
            for r in sh[h].held() {
                if let Some(val::Entry::Func(f, a)) = r.first().and_then(|v| d.get(*v)) {
                    if d.text(f).as_deref() == Some("$cell") && a.first() == Some(&id) && a.get(1).and_then(|x| val::as_int(*x)) == Some(k as i64 + 1) {
                        let mut key = Vec::new();
                        let mut l = a.get(3).copied();
                        while let Some(Some(val::Entry::Func(c, xs))) = l.map(|x| d.get(x)) {
                            if d.text(c).as_deref() != Some("$cons") || xs.len() != 2 {
                                break;
                            }
                            let mut t = String::new();
                            d.canon(xs[0], &mut t);
                            key.push(t);
                            l = Some(xs[1]);
                        }
                        key.sort();
                        holes.push(key);
                    }
                }
            }
        }
        let h = &mut self.e.h;
        let mut rows = Vec::new();
        for sh in self.sets {
            for r in sh[ag.into].held() {
                let Some((value, by)) = r.split_last() else { continue };
                rows.push((by.iter().map(|v| crate::mesh::whynot::term_in(h, *v)).collect(), crate::mesh::whynot::term_in(h, *value)));
            }
        }
        let empty = ag.empty.map(|v| crate::mesh::whynot::term_in(h, v));
        Ok(crate::wn::AggCells { rows, empty, holes })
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

/// The relations a shrug names: `R(..)`, `R`, `every(R)`, each maybe `in(Book, ..)`.
/// Whether a value is one a hole left unknown, or holds one: a shrug's target there names every value.
fn unknown_in(v: Val) -> bool {
    let d = val::dict();
    match d.get(v) {
        Some(val::Entry::Atom(s)) => s == "$unknown_value",
        Some(val::Entry::Func(n, a)) => matches!(d.text(n).as_deref(), Some("$unk" | "$lbl")) || a.iter().any(|x| unknown_in(*x)),
        _ => false,
    }
}

pub fn shrugged(prog: &Program, sets: &[Vec<Set>]) -> Vec<(String, Option<Vec<Val>>)> {
    let d = val::dict();
    let mut out = Vec::new();
    for (i, _) in prog.rels.iter().enumerate().filter(|(_, r)| r.name.starts_with("shrug[")) {
        for sh in sets {
            for row in sh[i].held() {
                let Some(&t) = row.first() else { continue };
                let at = match d.get(t) {
                    Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("in") && a.len() == 2 => a[1],
                    _ => t,
                };
                match d.get(at) {
                    Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("every") => out.extend(a.first().and_then(|x| d.text(*x)).map(|r| (r, None))),
                    Some(val::Entry::Func(n, a)) => out.extend(d.text(n).map(|r| (r, Some(a.iter().map(|x| if unknown_in(*x) { crate::mesh::eval::any() } else { *x }).collect())))),
                    _ => out.extend(d.text(at).map(|r| (r, Some(Vec::new())))),
                }
            }
        }
    }
    out
}
