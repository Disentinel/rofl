//! The facts whynot's walk (`crate::wn`) reads, off the workers' rows: no store of the current engine filled.

use crate::mesh::plan::Program;
use crate::mesh::store::Shard;
use crate::mesh::val::{self, Val};
use crate::mesh::HashMap;
use crate::engine::{ERule, Eval};
use crate::reflect::{Clause, Lit, Temporal, Vocab};
use crate::term::*;
use crate::walk::{any, Node};
use crate::wn::{Beyond, Facts};
use std::sync::Arc;

/// What a walk made of the rows to read them by, kept for the next walk over the same rows (`Rows::over`).
#[derive(Default)]
pub struct Made {
    rels: HashMap<String, Vec<usize>>,
    ix: HashMap<(usize, Vec<u64>), Vec<[u64; 2]>>,
    at: Option<std::sync::Arc<crate::mesh::why::At>>,
}

pub struct Rows<'a> {
    pub e: &'a mut Eval,
    pub prog: &'a Program,
    pub sets: &'a [Shard<'a>],
    /// The tuples a hole left unknown, by relation.
    unknown: HashMap<usize, Vec<u64>>,
    /// Those the current engine noted as its own unknowns, whose whynot is the path back to the fault.
    noted: HashMap<usize, Vec<u64>>,
    /// each relation by its name, one for each arity it has
    rels: HashMap<String, Vec<usize>>,
    /// The rows of a relation by what a literal binds of them (`Spec`): (their key's hash, worker and row) sorted,
    /// a column: on disk past the memory wall.
    ix: HashMap<(usize, Vec<u64>), Vec<[u64; 2]>>,
    /// The facts a past tick staged, by the relation they came into (`p@next[book]`): what this tick stages into the
    /// same relation is the next tick's, not a fact here.
    staged: Option<&'a std::collections::BTreeMap<String, Vec<u64>>>,
    /// The atoms the alternating fixpoint left undefined, by relation, where the circle that did is told.
    undefined: Option<&'a HashMap<String, Vec<Vec<Val>>>>,
    /// Where each unknown was reached from, made when first asked.
    vias: Option<HashMap<crate::mesh::whynot::U, (crate::mesh::whynot::U, Val)>>,
    /// Each fact by its id, made when a threshold's members are first asked for their heights.
    at: Option<std::sync::Arc<crate::mesh::why::At>>,
}

/// The answers of a relation answered on demand, unfolded over the rows; None where the world does not hold all its
/// rules read.
pub fn unfold(e: &mut Eval, prog: &Program, sets: &[Shard], l: &Lit) -> Option<crate::wn::Answers> {
    if unfolds(prog, e.h.name(l.rel)) {
        return crate::wn::answers(&mut Rows::new(e, prog, sets, &[]), l).ok();
    }
    None
}

/// Whether a relation is answered on demand and the world holds all its rules read.
pub fn unfolds(prog: &Program, name: &str) -> bool {
    prog.called.contains(name) && prog.unfolds.iter().any(|n| n.split('[').next() == Some(name))
}

impl<'a> Rows<'a> {
    /// The ground literal's subsumption cell is in conflict: the cell's mark, the relation and the key.
    fn conflict(&self, l: &Lit) -> Option<(Val, usize, Vec<Val>)> {
        let h = &self.e.h;
        let sub = self.e.lat.algebra(l.rel).sub.as_ref()?;
        let persp = l.persp.as_atom()?;
        let full = format!("{}[{}]", h.name(l.rel), h.name(persp));
        let rel = self.rel(&full, l.args.len())?;
        if l.args.len() < sub.keylen || !l.args[..sub.keylen].iter().all(|a| h.is_ground(*a)) {
            return None;
        }
        let key: Vec<Val> = l.args[..sub.keylen].iter().map(|a| val_of(h, *a)).collect();
        let m = crate::mesh::eval::lattice_term(&full, &key);
        self.prog.conflicts.lock().unwrap().contains_key(&m).then_some((m, rel, key))
    }

    /// Whether a literal, `args` its places bound, may read a tuple a hole left unknown, in any book its own may be.
    fn unknown_reads(&self, l: &Lit, args: &[Option<Val>]) -> bool {
        let h = &self.e.h;
        let name = h.name(l.rel);
        let book = h.is_ground(l.persp).then(|| l.persp.as_atom().map(|b| h.name(b).to_string())).flatten();
        self.unknown.iter().any(|(&rel, rows)| {
            let r = &self.prog.rels[rel];
            let Some((n, b)) = r.name.split_once('[') else { return false };
            n == name && book.as_deref().is_none_or(|x| b.trim_end_matches(']') == x) && (r.arity == 0 && args.is_empty() || r.arity == args.len() && rows.chunks(r.arity.max(1)).any(|row| args.iter().zip(row).all(|(a, v)| a.is_none_or(|a| a == *v || unknown_in(*v)))))
        })
    }

    /// The tuple a hole left unknown that the ground literal is, as the current engine noted them (a fold's own
    /// fault only where reached): Some(None) where it was reached from nothing, Some(lines) its path back.
    fn not_known_at(&mut self, l: &Lit) -> Option<Option<Vec<String>>> {
        let h = &self.e.h;
        let persp = l.persp.as_atom()?;
        let ground = l.args.iter().all(|a| h.is_ground(*a));
        if ground {
            // (one the world below left out, or the tick before this one, is no fault of this one's)
            let d = val::dict();
            let list = l.args.iter().rev().fold(d.atom("$nil"), |t, a| d.func(d.atom("$cons"), &[val_of(h, *a), t]));
            let (name, book) = (d.atom(h.name(l.rel)), d.atom(h.name(persp)));
            let below = self.e.rules_of(l.rel).is_empty().then(|| d.func(d.atom("$below"), &[name, book, list]));
            let before = d.func(d.atom("$next"), &[name, book, val::int(crate::mesh::eval::TICK.load(std::sync::atomic::Ordering::Relaxed)), list]);
            if below.into_iter().chain([before]).any(|t| self.hole_reason(t).is_some()) {
                return Some(Some(vec![format!("  {} is not known to hold", self.lit_said(l))]));
            }
        }
        let h = &self.e.h;
        let rel = self.rel(&format!("{}[{}]", h.name(l.rel), h.name(persp)), l.args.len())?;
        if self.prog.rels[rel].lat.is_some() {
            return None;
        }
        let args: Vec<Option<Val>> = l.args.iter().map(|a| h.is_ground(*a).then(|| val_of(h, *a))).collect();
        let vias = self.vias.get_or_insert_with(|| crate::mesh::whynot::via_map(self.prog, self.sets));
        let fits = |row: &[Val]| row.len() == args.len() && args.iter().zip(row).all(|(a, v)| a.is_none_or(|a| a == *v) || unknown_in(*v));
        // told by its path where it was reached from another, the least of those it may be; else by its rules
        let cur = self.noted.get(&rel).into_iter().flat_map(|rows| rows.chunks(args.len().max(1))).filter(|row| fits(row)).map(|row| (false, rel, row.to_vec())).filter(|u| vias.contains_key(u))
            .min_by_key(|u| crate::mesh::whynot::unknown_shown(self.prog, u));
        let Some(cur) = cur else {
            return self.unknown.get(&rel)?.chunks(args.len().max(1)).any(fits).then_some(None).filter(|_| ground && self.e.on_demand(l.rel).is_none());
        };
        // (one that rests on its own negation is told by its rules: the circle is no fault to go back to)
        if self.circles(&cur) {
            return Some(None);
        }
        let mut lines = vec![format!("  {} is not known to hold", self.lit_said(l))];
        crate::brk!("lattice_whynot_no_path" => (); lines.extend(self.path(cur)));
        Some(Some(lines))
    }

    fn lit_said(&mut self, l: &Lit) -> String {
        let mut key = String::new();
        crate::store::resolved_lit_key(&mut self.e.h, l.rel, l.persp, &l.args, &Subst::default(), &mut key);
        key
    }

    /// Where the path back from an unknown ends.
    fn end(&mut self, u: &crate::mesh::whynot::U) -> crate::mesh::whynot::U {
        let vias = self.vias.get_or_insert_with(|| crate::mesh::whynot::via_map(self.prog, self.sets));
        let mut met = crate::mesh::HashSet::default();
        let mut end = u;
        while let Some((from, _)) = vias.get(end).filter(|_| met.insert(end)) {
            end = from;
        }
        end.clone()
    }

    /// Whether what left `u` unknown is a circle through a negation, which the alternating fixpoint left undefined, and
    /// no hole.
    fn circles(&mut self, u: &crate::mesh::whynot::U) -> bool {
        let end = self.end(u);
        let name = self.prog.rels[end.1].name.replacen("$wfs[", "[", 1);
        let Some((name, book)) = name.split_once('[') else { return false };
        let d = val::dict();
        let atom = if end.2.is_empty() { d.atom(name) } else { d.func(d.atom(name), &end.2) };
        let Some(rel) = self.rel(&format!("unknown[{book}"), 1) else { return false };
        self.sets.iter().any(|sh| sh[rel].held().any(|r| r[0] == atom))
    }

    /// Each step back from an unknown to the fault: the rule, and what it was reached from.
    fn path(&mut self, mut cur: crate::mesh::whynot::U) -> Vec<String> {
        let mut lines = Vec::new();
        self.vias.get_or_insert_with(|| crate::mesh::whynot::via_map(self.prog, self.sets));
        let mut seen = crate::mesh::HashSet::default();
        while let Some((from, rule)) = self.vias.as_ref().unwrap().get(&cur).cloned() {
            if !seen.insert(cur.clone()) {
                break;
            }
            let what = match &from {
                (true, r, key) if !key.is_empty() || self.prog.rels[*r].own == Some(0) => match self.hole_reason(crate::mesh::eval::lattice_term(&self.prog.rels[*r].name, key)) {
                    Some(r) => format!("which has no value: hole({r})"),
                    None => "whose value is not known".to_string(),
                },
                (true, r, _) => {
                    let d = val::dict();
                    let name = self.prog.rels[*r].name.split('[').next().unwrap_or_default().to_string();
                    match self.hole_reason(d.func(d.atom("$lattice"), &[d.atom(&name)])) {
                        Some(r) => format!("hole({r})"),
                        None => "none of them known".to_string(),
                    }
                }
                _ => "which is not known to hold".to_string(),
            };
            let rule = val::dict().text(rule).unwrap_or_default();
            lines.push(format!("    reached by {rule} from {}, {what}", crate::mesh::whynot::unknown_shown(self.prog, &from)));
            cur = from;
        }
        lines
    }

    /// Why a hole's marker has no value: its reason.
    fn hole_reason(&self, marker: Val) -> Option<String> {
        let h = self.first("hole[$kernel]")?;
        self.sets.iter().find_map(|sh| sh[h].held().find(|r| r.first() == Some(&marker)).and_then(|r| r.get(1).copied())).map(|r| {
            let mut t = String::new();
            val::dict().canon(r, &mut t);
            t
        })
    }

    /// The rows of a literal the world stored, read whatever answers it otherwise.
    fn stored(&mut self, l: &Lit, s: &Subst, limit: usize) -> Result<(usize, Vec<(Subst, String)>), Beyond> {
        let h = &mut self.e.h;

        let Some(persp) = walk(h, l.persp, s).as_atom() else { return Err(Beyond("a book not bound".into())) };
        let name = format!("{}[{}]", h.name(l.rel), h.name(persp));
        let Some(rel) = rel_in(&self.rels, self.prog, &name, l.args.len()) else { return Ok((0, Vec::new())) };
        // a lattice is read as its closed values, one a key, as a rule outside its recursion reads it
        let rel = self.prog.rels[rel].fin.unwrap_or(rel);
        let args: Vec<Term> = l.args.iter().map(|a| resolve(h, *a, s)).collect();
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
                    let mask = fa.iter().enumerate().filter(|(c, x)| *c < 62 && h.is_ground(**x)).fold(0u64, |m, (c, _)| m | 1 << c);
                    spec[j] = 2 | mask << 2;
                    bykey.push(val::dict().atom(h.name(h.fname(i))));
                    bykey.extend(fa.iter().enumerate().filter(|(c, _)| mask >> c & 1 == 1).map(|(_, x)| val_of(h, *x)));
                }
            }
        }
        // facts no set holds: a tick's `p@next`, which a past tick staged and this one was given as facts of `p`, and
        // the pairs of a tree's closure
        let walk = self.prog.trees.iter().position(|t| t.rel == rel).map(|t| self.prog.closure(t, self.sets));
        let staged = self.staged.filter(|_| name.contains("@next["));
        if walk.is_some() || staged.is_some() {
            let mut pairs = Vec::new();
            if let Some(tree) = walk {
                let at = |i: usize| (spec[i] == 1).then(|| val_of(&self.e.h, args[i]));
                tree.each(at(0), at(1), None, |p, d| pairs.extend([p, d]));
            }
            let given = staged.and_then(|st| st.get(&name.replacen("@next[", "[", 1))).unwrap_or(&pairs);
            let pats: Vec<Pat> = args.iter().map(|a| pat(&self.e.h, *a)).collect();
            let mut first = First::new(&name, limit);
            for row in given.chunks(args.len().max(1)).filter(|r| r.len() == args.len()) {
                let mut bound: Vec<(Sym, Val)> = Vec::new();
                if pats.iter().zip(row).all(|(p, v)| fits(p, *v, &mut bound)) {
                    first.see(row, row);
                }
            }
            let h = &mut self.e.h;
            let n = first.n;
            let first = first.kept.into_iter().filter_map(|(k, row)| {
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
        let pats: Vec<Pat> = if plain { Vec::new() } else { args.iter().map(|a| pat(&self.e.h, *a)).collect() };
        let mut first = First::new(&name, limit);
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
            first.see(row, (w, i));
        }
        let n = first.n;
        let h = &mut self.e.h;
        let first = first.kept.into_iter().filter_map(|(k, (w, i))| {
            let set = &self.sets[w as usize][rel];
            let row: Vec<Term> = if set.w == 0 { Vec::new() } else { set.row(i as usize).iter().map(|v| crate::mesh::whynot::term_in(h, *v)).collect() };
            unify_all(h, &args, &row, s).map(|s2| (s2, k))
        }).collect();
        Ok((n, first))
    }

    /// The relation of a name and an arity.
    fn rel(&self, name: &str, arity: usize) -> Option<usize> {
        rel_in(&self.rels, self.prog, name, arity)
    }

    /// The name a literal's relation has among the rows, its book under `s`.
    fn rel_name(&self, l: &Lit, s: &Subst) -> String {
        let h = &self.e.h;
        let book = walk(h, l.persp, s).as_atom().map_or("", |b| h.name(b));
        format!("{}[{book}]", h.name(l.rel))
    }

    /// The relation of a name, of whichever arity.
    fn first(&self, name: &str) -> Option<usize> {
        self.rels.get(name)?.first().copied()
    }

    pub fn new(e: &'a mut Eval, prog: &'a Program, sets: &'a [Shard<'a>], unk: &[(usize, Vec<u64>)]) -> Rows<'a> {
        let mut unknown: HashMap<usize, Vec<u64>> = HashMap::default();
        let mut noted: HashMap<usize, Vec<u64>> = HashMap::default();
        for (i, rows) in unk {
            unknown.entry(i & !(3 << 40)).or_default().extend_from_slice(rows);
            if i & 3 << 40 != 0 {
                let r = &prog.rels[i & !(3 << 40)];
                if r.arity > 0 && !r.name.starts_with('$') && !r.name.contains("[$") {
                    noted.entry(i & !(3 << 40)).or_default().extend_from_slice(rows);
                }
            }
        }
        let Made { rels, ix, at } = Self::made(prog);
        Rows { e, prog, sets, unknown, noted, rels, ix, staged: None, undefined: None, vias: None, at }
    }

    /// The walk over rows an earlier walk read, no tuple of them left unknown.
    pub fn over(e: &'a mut Eval, prog: &'a Program, sets: &'a [Shard<'a>], made: Option<Made>) -> Rows<'a> {
        let Made { rels, ix, at } = made.unwrap_or_else(|| Self::made(prog));
        Rows { e, prog, sets, unknown: HashMap::default(), noted: HashMap::default(), rels, ix, staged: None, undefined: None, vias: None, at }
    }

    pub fn keep(self) -> Made {
        Made { rels: self.rels, ix: self.ix, at: self.at }
    }

    fn made(prog: &Program) -> Made {
        let mut rels: HashMap<String, Vec<usize>> = HashMap::default();
        for (i, r) in prog.rels.iter().enumerate() {
            rels.entry(r.name.clone()).or_default().push(i);
        }
        Made { rels, ..Made::default() }
    }

    /// The walk that meets an undefined atom as a premise that holds.
    pub fn undefined(mut self, by_rel: &'a HashMap<String, Vec<Vec<Val>>>) -> Rows<'a> {
        self.undefined = Some(by_rel);
        self
    }

    /// The walk of a tick: a `p@next` fact is one a past tick staged.
    pub fn staged(mut self, staged: &'a std::collections::BTreeMap<String, Vec<u64>>) -> Rows<'a> {
        self.staged = Some(staged);
        self
    }

    /// The rows whose key under `spec` may be `key` (by its hash). `spec` per place: 0 nothing, 1 the value, else
    /// the name of its term and the arguments `spec >> 2` marks.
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
                            k.extend(a.iter().enumerate().filter(|(c, _)| c < &62 && (sp >> 2) >> c & 1 == 1).map(|x| *x.1));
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

/// How many rows of a relation match, and the first `limit` by their keys: no more held than those.
struct First<'a, R> {
    name: &'a str,
    limit: usize,
    n: usize,
    kept: Vec<(String, R)>,
    key: String,
}

impl<'a, R> First<'a, R> {
    fn new(name: &'a str, limit: usize) -> First<'a, R> {
        First { name, limit, n: 0, kept: Vec::new(), key: String::new() }
    }

    fn see(&mut self, row: &[Val], at: R) {
        self.n += 1;
        self.key.clear();
        self.key.push_str(self.name);
        self.key.push('(');
        for (j, v) in row.iter().enumerate() {
            if j > 0 {
                self.key.push(',');
            }
            val::dict().canon(*v, &mut self.key);
        }
        self.key.push(')');
        if self.kept.len() < self.limit || self.kept.last().is_some_and(|x| cmp_js(&self.key, &x.0).is_lt()) {
            let i = self.kept.partition_point(|x| cmp_js(&x.0, &self.key).is_le());
            self.kept.insert(i, (self.key.clone(), at));
            self.kept.truncate(self.limit);
        }
    }
}

/// A literal's argument as the rows' values spell it: a value, a variable, or a term to take apart.
pub(crate) enum Pat {
    Is(Val),
    Var(Sym),
    Func(Val, Vec<Pat>),
}

pub(crate) fn pat(h: &Heap, t: Term) -> Pat {
    match t.kind() {
        TermK::Var(x) => Pat::Var(x),
        TermK::Func(i) if !h.is_ground(t) => Pat::Func(val::dict().atom(h.name(h.fname(i))), h.fargs(i).iter().map(|a| pat(h, *a)).collect()),
        _ => Pat::Is(val_of(h, t)),
    }
}

/// Whether value `v` is an instance of `p`, its variables bound in `bound` as they are met.
pub(crate) fn fits(p: &Pat, v: Val, bound: &mut Vec<(Sym, Val)>) -> bool {
    match p {
        Pat::Is(x) => *x == v,
        Pat::Var(x) => match bound.iter().find(|b| b.0 == *x) {
            Some(b) => crate::brk!("asked_twice_apart" => true; b.1 == v),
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
pub(crate) fn val_of(h: &Heap, t: Term) -> Val {
    let d = val::dict();
    crate::walk::fold(&mut (), t, |_, t| Node::Is(match t.kind() {
        TermK::Int(n) => val::int(n),
        TermK::Atom(s) => d.atom(h.name(s)),
        TermK::Str(s) => d.str(h.name(s)),
        TermK::Func(i) => return Node::In(d.atom(h.name(h.fname(i))), h.fargs(i).to_vec()),
        TermK::Var(_) => d.atom("?"),
    }), |_, n, args| d.func(n, &args))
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

    fn undefined(&mut self, l: &Lit, s: &Subst) -> Vec<(Subst, String)> {
        let Some(by_rel) = self.undefined else { return Vec::new() };
        let h = &mut self.e.h;
        let Some(persp) = walk(h, l.persp, s).as_atom() else { return Vec::new() };
        let Some(rows) = by_rel.get(&format!("{}[{}]", h.name(l.rel), h.name(persp))) else { return Vec::new() };
        let mut out = Vec::new();
        for row in rows.iter().filter(|r| r.len() == l.args.len()) {
            let mut s2 = Some(s.clone());
            for (a, v) in l.args.iter().zip(row) {
                let Some(cur) = s2.take() else { break };
                let t = crate::mesh::whynot::term_in(h, *v);
                s2 = unify(h, *a, t, &cur);
            }
            if let Some(s2) = s2 {
                let mut key = String::new();
                crate::store::resolved_lit_key(h, l.rel, l.persp, &l.args, &s2, &mut key);
                out.push((s2, key));
            }
        }
        out.sort_by(|a, b| cmp_js(&a.1, &b.1));
        out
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
        if l.temporal != Temporal::Now {
            return Err(Beyond("a literal not read off the facts".into()));
        }
        // an alias is read from its source, each row it makes once
        if let Some(src) = self.e.alias_lit(l) {
            let mut out: Vec<(Subst, String)> = Vec::new();
            for (s2, _) in self.stored(&src, s, usize::MAX)?.1 {
                let mut key = String::new();
                crate::store::resolved_lit_key(&mut self.e.h, l.rel, l.persp, &l.args, &s2, &mut key);
                out.push((s2, key));
            }
            out.sort_by(|a, b| cmp_js(&a.1, &b.1));
            out.dedup_by(|a, b| a.1 == b.1);
            let n = out.len();
            out.truncate(limit);
            return Ok((n, out));
        }
        if self.e.read_beyond_store(l) && self.first(&self.rel_name(l, s)).is_none() {
            return Err(Beyond("a literal not read off the facts".into()));
        }
        // a book left open is each book the relation has
        if walk(&self.e.h, l.persp, s).as_atom().is_none() {
            let pre = format!("{}[", self.e.h.name(l.rel));
            let books: Vec<String> = self.rels.keys().filter_map(|k| k.strip_prefix(&pre)?.strip_suffix(']').map(str::to_string)).collect();
            let mut out: Vec<(Subst, String)> = Vec::new();
            let mut n = 0;
            for b in books {
                let t = Term::atom(self.e.h.intern(&b));
                let Some(s2) = unify(&self.e.h, l.persp, t, s) else { continue };
                let (m, found) = self.stored(l, &s2, usize::MAX)?;
                n += m;
                out.extend(found);
            }
            out.sort_by(|a, b| cmp_js(&a.1, &b.1));
            out.truncate(limit);
            return Ok((n, out));
        }
        self.stored(l, s, limit)
    }


    fn walls(&self) -> (usize, usize) {
        (usize::try_from(self.e.budget).unwrap_or(usize::MAX), usize::try_from(self.e.space).unwrap_or(usize::MAX))
    }

    fn cut(&self) -> bool {
        crate::mesh::cut_by_wall(self.prog)
    }

    fn called(&mut self, l: &Lit) -> Result<Vec<Subst>, Beyond> {
        let rows = self.stored(l, &Subst::default(), usize::MAX)?.1;
        // (a place a call's answer leaves open holds for any value: the question's variable stays free there)
        let h = &self.e.h;
        let open = |t: &Term| t.as_atom().is_some_and(|a| h.name(a) == "$any_value");
        Ok(rows.into_iter().map(|(s, _)| s.into_iter().filter(|(_, t)| !open(t)).collect()).collect())
    }

    fn lattice_hole(&mut self, l: &Lit) -> Option<Vec<String>> {
        if let Some((m, rel, key)) = self.conflict(l) {
            let why = self.hole_reason(m)?;
            let mut lines = vec![format!("  {} has no value: hole({why}) [subsumption]", crate::mesh::whynot::unknown_shown(self.prog, &(false, rel, key.clone())))];
            let mut ps: Vec<String> = self.prog.conflicts.lock().unwrap().get(&m).into_iter().flatten().map(|p| crate::mesh::why::pretty(*p)).collect();
            if !ps.is_empty() {
                ps.sort();
                lines.push(format!("  its dominance is no order over {}", ps.join(", ")));
            }
            crate::brk!("lattice_whynot_no_path" => (); lines.extend(self.path((true, rel, key))));
            return Some(lines);
        }
        let h = &self.e.h;
        let persp = l.persp.as_atom()?;
        let full = format!("{}[{}]", h.name(l.rel), h.name(persp));
        let rel = self.rel(&full, l.args.len())?;
        let r = &self.prog.rels[rel];
        let op = r.lat.as_ref()?;
        if crate::cell::AggOp::from_name(op).is_none() || l.args.len() != r.arity || !l.args.iter().all(|a| h.is_ground(*a)) {
            return None;
        }
        let key: Vec<Val> = l.args[..r.arity - 1].iter().map(|a| val_of(h, *a)).collect();
        let d = val::dict();
        let name = full.split('[').next().unwrap_or_default().to_string();
        let marks = [(crate::mesh::eval::lattice_term(&full, &key), (true, rel, key.clone())), (d.func(d.atom("$lattice"), &[d.atom(&name)]), (true, rel, Vec::new()))];
        let (m, u, why) = marks.into_iter().find_map(|(m, u)| self.hole_reason(m).map(|w| (m, u, w)))?;
        let label = match crate::mesh::why::TAGS.lock().unwrap().get(&full).and_then(|t| crate::cell::TagAlg::from_name(t)) {
            Some(t) => format!("tag {}", t.name()),
            None => format!("lattice {op}"),
        };
        let mut lines = vec![format!("  {} has no value: hole({why}) [{label}]", crate::mesh::whynot::unknown_shown(self.prog, &(false, rel, key)))];
        lines.extend(crate::brk!("widen_whynot_bare" => String::new(); crate::mesh::why::widened_lines(self.prog, m, "  ")).lines().map(str::to_string));
        crate::brk!("lattice_whynot_no_path" => (); lines.extend(self.path(u)));
        Some(lines)
    }

    fn counting(&mut self, l: &Lit) -> Option<Vec<String>> {
        let h = &self.e.h;
        let persp = l.persp.as_atom()?;
        let (name, book) = (h.name(l.rel), h.name(persp));
        let c = self.first(&format!("{name}@count[{book}]"))?;
        let rel = self.first(&format!("{name}[{book}]"))?;
        let n = self.prog.rels[rel].arity;
        if l.args.len() != n || n == 0 || !l.args.iter().all(|a| h.is_ground(*a)) {
            return None;
        }
        let args: Vec<Val> = l.args.iter().map(|a| val_of(h, *a)).collect();
        let key = &args[..n - 1];
        let canon = |v: Val| { let mut t = String::new(); val::dict().canon(v, &mut t); t };
        let held = self.sets.iter().find_map(|sh| sh[rel].held().find(|r| r[..n - 1] == *key).map(|r| r[n - 1]))?;
        let mut derivs: Vec<String> = Vec::new();
        for sh in self.sets {
            let set = &sh[c];
            for j in (0..set.n).filter(|&j| !set.dead(j)) {
                let r = set.row(j);
                if r.len() < n || r[..n - 1] != *key {
                    continue;
                }
                // (the derivation is named by its firing, `$firing(Rule, ...)`, in the row itself)
                let rule = match val::dict().get(r[n - 1]) {
                    Some(val::Entry::Func(_, a)) if !a.is_empty() => canon(a[0]),
                    _ => "?".to_string(),
                };
                derivs.push(format!("x{} by {rule}", canon(*r.last().unwrap())));
            }
        }
        derivs.sort();
        let (hs, ws) = (canon(held), canon(args[n - 1]));
        let cell = crate::mesh::whynot::unknown_shown(self.prog, &(false, rel, key.to_vec()));
        let mut lines = vec![
            format!("  {cell} is a tag cell (counting) holding {hs} [tag]"),
            format!("  {ws} is not its value: counting adds every derivation, and its {} derivation{} add to {hs}", derivs.len(), crate::wn::plural(derivs.len())),
        ];
        crate::wn::capped(&mut lines, &derivs, "derivations");
        Some(lines)
    }

    fn not_known(&mut self, l: &Lit) -> Option<Vec<String>> {
        self.not_known_at(l).flatten()
    }

    fn unknown_read(&mut self, l: &Lit) -> Option<(String, Vec<String>)> {
        let h = &self.e.h;
        let persp = l.persp.as_atom()?;
        let rel = self.rel(&format!("{}[{}]", h.name(l.rel), h.name(persp)), l.args.len())?;
        let args: Vec<Option<Val>> = l.args.iter().map(|a| h.is_ground(*a).then(|| val_of(h, *a))).collect();
        let n = args.len().max(1);
        let row = self.unknown.get(&rel)?.chunks(n).find(|row| row.len() == args.len() && args.iter().zip(*row).all(|(a, v)| a.is_none_or(|a| a == *v || unknown_in(*v))))?.to_vec();
        let d = val::dict();
        let shown: Vec<String> = row.iter().map(|v| if unknown_in(*v) { crate::mesh::why::pretty(*v) } else { let mut t = String::new(); d.canon(*v, &mut t); t }).collect();
        let shown = format!("{}[{}]({})", h.name(l.rel), h.name(persp), shown.join(","));
        Some((shown, self.path((false, rel, row))))
    }

    fn noted(&mut self, l: &Lit, s: &Subst) -> bool {
        let h = &mut self.e.h;
        let Some(persp) = walk(h, l.persp, s).as_atom() else { return false };
        let Some(rel) = rel_in(&self.rels, self.prog, &format!("{}[{}]", h.name(l.rel), h.name(persp)), l.args.len()) else { return false };
        let args: Vec<Option<Val>> = l.args.iter().map(|a| { let t = resolve(h, *a, s); h.is_ground(t).then(|| val_of(h, t)) }).collect();
        let n = args.len().max(1);
        let Some(rows) = self.noted.get(&rel) else { return false };
        let read: Vec<Vec<Val>> = rows.chunks(n).filter(|row| row.len() == args.len() && args.iter().zip(row.iter()).all(|(a, v)| a.is_none_or(|a| may_be(a, *v)))).map(<[Val]>::to_vec).collect();
        read.into_iter().any(|row| !self.circles(&(false, rel, row)))
    }

    fn shrug(&mut self, l: &Lit) -> Option<String> {
        let h = &self.e.h;
        crate::mesh::why::shrug_text(self.prog, self.sets, h, (h.name(l.rel), l.persp.as_atom().map(|b| h.name(b)), &l.args))
    }

    fn unknown(&mut self, l: &Lit, s: &Subst) -> bool {
        if self.unknown.is_empty() {
            return false;
        }
        let h = &mut self.e.h;
        let mut at = l.clone();
        at.persp = walk(h, l.persp, s);
        let bound: Vec<Option<Val>> = l.args.iter().map(|a| { let t = resolve(h, *a, s); h.is_ground(t).then(|| val_of(h, t)) }).collect();
        self.unknown_reads(&at, &bound)
    }

    fn cell(&mut self, rel: Sym, persp: Sym) -> Result<Option<crate::wn::Cell>, Beyond> {
        let (name, book) = (self.e.h.name(rel), self.e.h.name(persp));
        // a counting tag whose cell holds no value is said by its rules (`counting` says one that holds another)
        if self.rels.contains_key(&format!("{name}@count[{book}]")) {
            return Ok(None);
        }
        let full = format!("{name}[{book}]");
        let Some(r) = self.first(&full) else { return Ok(None) };
        let Some(op) = &self.prog.rels[r].lat else { return Ok(None) };
        let Some(op) = crate::cell::AggOp::from_name(op) else { return Err(Beyond("a subsumption cell".into())) };
        let tag = crate::mesh::why::TAGS.lock().unwrap().get(&full).and_then(|t| crate::cell::TagAlg::from_name(t)).map(|t| t.name());
        Ok(Some(crate::wn::Cell { op, arity: self.prog.rels[r].arity, tag }))
    }

    fn sub(&mut self, rel: Sym, _persp: Sym) -> Result<Option<std::sync::Arc<crate::engine::Sub>>, Beyond> {
        Ok(self.e.lat.algebra(rel).sub.clone())
    }

    fn thr_groups(&mut self, rid: Sym, k: usize) -> Result<Vec<crate::wn::ThrGroup>, Beyond> {
        let d = val::dict();
        let id = d.atom(self.e.h.name(rid));
        let Some(t) = self.prog.thrs.iter().position(|x| x.cell.0 == id && x.cell.1 == k as i64 + 1) else {
            return Err(Beyond("a threshold mesh keeps no groups of".into()));
        };
        let holed = self.prog.hole.iter().flat_map(|&h| self.sets.iter().map(move |sh| (h, sh))).any(|(h, sh)| sh[h].held().any(|r| {
            matches!(r.first().and_then(|v| d.get(*v)), Some(val::Entry::Func(f, a)) if d.text(f).as_deref() == Some("$cell") && a.first() == Some(&id) && a.get(1).and_then(|x| val::as_int(*x)) == Some(k as i64 + 1))
        }));
        if holed {
            return Err(Beyond("a threshold's cell with a hole".into()));
        }
        let (of, n) = (self.prog.thrs[t].of, self.prog.thrs[t].group);
        let mut keys: Vec<Vec<Val>> = Vec::new();
        for sh in self.sets {
            for r in sh[of].held() {
                if !keys.iter().any(|k| k[..] == r[..n]) {
                    keys.push(r[..n].to_vec());
                }
            }
        }
        let at = self.at.get_or_insert_with(|| crate::mesh::why::At::of_shards(self.sets)).clone();
        let mut w = crate::mesh::why::Why::with(self.prog, self.sets, at, None);
        let groups: Vec<(Vec<Val>, Vec<(u32, Vec<Val>)>)> = keys.into_iter().map(|g| { let ms = w.members_of(t, &g); (g, ms) }).collect();
        let h = &mut self.e.h;
        let term = |h: &mut Heap, vs: &[Val]| vs.iter().map(|v| crate::mesh::whynot::term_in(h, *v)).collect::<Vec<Term>>();
        Ok(groups.into_iter().map(|(g, ms)| (term(h, &g), ms.into_iter().map(|(ht, vs)| (ht, term(h, &vs))).collect())).collect())
    }

    fn shared(&mut self, op: crate::cell::AggOp, group: Term, p: i64) -> Option<Option<Term>> {
        let h = &self.e.h;
        let TermK::Func(i) = group.kind() else { return None };
        if h.name(h.fname(i)) != "$sorted" {
            return None;
        }
        Some(crate::mesh::eval::shared_value(op.name(), val_of(h, group), p).map(Term::int))
    }

    fn agg_cells(&mut self, rid: Sym, k: usize) -> Result<crate::wn::AggCells, Beyond> {
        let d = val::dict();
        // the engine's rule of a counting tag, `p(K..., N) :- N is sum(V ; F : p@count(K..., F, V))`: its cells
        // are the sums of p@count's rows by key
        let name = self.e.h.name(rid).to_string();
        if name.ends_with("@count") {
            let pre = format!("{name}[");
            let Some(c) = self.prog.rels.iter().position(|r| r.name.starts_with(&pre)) else { return Err(Beyond("a counting tag mesh keeps no rows of".into())) };
            let mut sums: Vec<(Vec<Val>, i64)> = Vec::new();
            for sh in self.sets {
                for r in sh[c].held() {
                    let Some((v, rest)) = r.split_last() else { continue };
                    let key = &rest[..rest.len().saturating_sub(1)];
                    let v = val::as_int(*v).ok_or_else(|| Beyond("a count that is no number".into()))?;
                    match sums.iter_mut().find(|x| x.0[..] == *key) {
                        Some(x) => x.1 += v,
                        None => sums.push((key.to_vec(), v)),
                    }
                }
            }
            let h = &mut self.e.h;
            let rows = sums.into_iter().map(|(k, n)| (k.iter().map(|v| crate::mesh::whynot::term_in(h, *v)).collect(), Term::int(n))).collect();
            return Ok(crate::wn::AggCells { rows, empty: None, holes: Vec::new() });
        }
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
                        holes.push((key, r.get(1).and_then(|x| d.text(*x)).unwrap_or_default()));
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
        let Some(uc) = self.first("unit_concludes[main]") else { return String::new() };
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

/// The relation of a name and an arity among `rels`.
fn rel_in(rels: &HashMap<String, Vec<usize>>, prog: &Program, name: &str, arity: usize) -> Option<usize> {
    rels.get(name)?.iter().copied().find(|&i| prog.rels[i].arity == arity)
}

/// Whether a value a hole left partly unknown may be `a`: equal, unknown, or the same term with each argument so.
pub(crate) fn may_be(a: Val, v: Val) -> bool {
    let d = val::dict();
    !any((a, v), |(a, v), todo| {
        if a == v {
            return false;
        }
        let may = match (d.get(a), d.get(v)) {
            (_, Some(val::Entry::Atom(s))) => s == "$unknown_value",
            (_, Some(val::Entry::Func(n, ys))) if matches!(d.text(n).as_deref(), Some("$unk" | "$lbl" | "$by")) => match d.text(n).as_deref() {
                // one known to differ from some values, and one that is among the values it depends on
                Some("$unk") if ys.len() == 3 && !unknown_in(a) => !crate::mesh::why::list_of(ys[1]).contains(&a),
                Some("$by") if ys.len() == 4 && !unknown_in(a) => crate::mesh::why::cases_of(ys[2]).into_iter().any(|(_, x)| may_be(a, x)) || may_be(a, ys[1]),
                _ => true,
            },
            (Some(val::Entry::Func(m, xs)), Some(val::Entry::Func(n, ys))) => {
                let same = m == n && xs.len() == ys.len();
                todo.extend(xs.into_iter().zip(ys));
                same
            }
            _ => false,
        };
        !may
    })
}

/// Whether a tuple's value, one a hole may have left not known, may be what the question has in its place: a variable
/// takes any value, the same one everywhere (`bound`).
pub(crate) fn may_match(h: &Heap, a: Term, v: Val, bound: &mut crate::mesh::HashMap<crate::term::Sym, Val>) -> bool {
    if let TermK::Var(x) = a.kind() {
        // (one the hole left unknown may be the value the variable has elsewhere)
        let b = bound.entry(x).or_insert(v);
        if *b != v && unknown_in(*b) {
            *b = v;
            return true;
        }
        return *b == v || unknown_in(v);
    }
    if h.is_ground(a) {
        return may_be(val_of(h, a), v);
    }
    let d = val::dict();
    match (a.kind(), d.get(v)) {
        (_, Some(val::Entry::Atom(s))) => s == "$unknown_value",
        (TermK::Func(i), Some(val::Entry::Func(n, ys))) => match d.text(n).as_deref() {
            Some("$unk" | "$lbl" | "$by") => true,
            f => f == Some(h.name(h.fname(i))) && h.fargs(i).len() == ys.len() && h.fargs(i).iter().zip(&ys).all(|(x, y)| may_match(h, *x, *y, bound)),
        },
        _ => false,
    }
}

/// A term of a question as a value, `$unknown_value` at each place it leaves open.
pub(crate) fn asked_val(h: &Heap, t: Term, bound: &crate::mesh::HashMap<crate::term::Sym, Val>) -> Val {
    let d = val::dict();
    match t.kind() {
        TermK::Var(x) => bound.get(&x).map_or_else(|| d.atom("$unknown_value"), |v| unlabelled(*v)),
        TermK::Func(i) if !h.is_ground(t) => d.func(d.atom(h.name(h.fname(i))), &h.fargs(i).iter().map(|a| asked_val(h, *a, bound)).collect::<Vec<_>>()),
        _ => val_of(h, t),
    }
}

/// A value with every value not known in it as `$unknown_value`, whichever unknown it is.
pub(crate) fn unlabelled(v: Val) -> Val {
    let d = val::dict();
    crate::walk::fold(&mut (), v, |_, v| match d.parts(v) {
        Node::In(n, _) if matches!(d.text(n).as_deref(), Some("$unk" | "$lbl" | "$by")) => Node::Is(d.atom("$unknown_value")),
        at => at,
    }, |_, n, args| d.func(n, &args))
}

/// Whether a value is one a hole left unknown, or holds one: a shrug's target there names every value.
pub fn unknown_in(v: Val) -> bool {
    let d = val::dict();
    any(v, |v, todo| match d.get(v) {
        Some(val::Entry::Atom(s)) => s == "$unknown_value",
        Some(val::Entry::Func(n, a)) => {
            todo.extend(a);
            matches!(d.text(n).as_deref(), Some("$unk" | "$lbl" | "$by"))
        }
        _ => false,
    })
}

