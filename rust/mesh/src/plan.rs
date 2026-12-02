//! Rules into plans. A plan starts at one premise (a new fact of it, or every fact of it at a layer's start) and
//! visits the others one at a time, each read by the columns bound so far. A premise read by a key is an
//! arrangement: the relation's facts sorted by those columns, cut among the workers by the hash of the key.

use crate::val::{self, Val};
use rofl::rofl_parse::{Book, Clause, Elem, Tense};
use rofl::term::{Heap, TermK};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum T {
    Var(u16),
    Const(Val),
    Func(Val, Vec<T>),
}

#[derive(Clone, Debug)]
pub struct Atom {
    pub rel: usize,
    pub args: Vec<T>,
}

#[derive(Clone, Debug)]
pub enum B {
    Pos(Atom),
    Neg(Atom),
    Op(String, T, T),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ver {
    Old,
    New,
    All,
}

#[derive(Clone, Debug)]
pub enum Act {
    Bind(u16),
    Eq(u16),
}

#[derive(Clone, Debug)]
pub enum Step {
    Look { arr: usize, key: Vec<T>, acts: Vec<Act>, ver: Ver, neg: bool },
    Test { op: String, l: T, r: T },
    Let { var: u16, e: T },
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub rule: usize,
    /// The premise the plan starts at, with what each of its columns does.
    pub src: Option<(usize, Vec<Src>)>,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug)]
pub enum Src {
    Bind(u16),
    Eq(u16),
    Is(Val),
}

pub struct Rule {
    pub head: Atom,
    pub body: Vec<B>,
    pub nvars: usize,
    pub stratum: u32,
    pub text: String,
}

pub struct Rel {
    pub name: String,
    pub arity: usize,
    pub stratum: u32,
    pub arrs: Vec<usize>,
    /// The plans a new fact of this relation starts.
    pub deltas: Vec<usize>,
}

pub struct Arr {
    pub rel: usize,
    pub key: Vec<usize>,
    /// The columns of a row as the arrangement keeps it: the key first, then the rest.
    pub perm: Vec<usize>,
}

#[derive(Default)]
pub struct Program {
    pub rels: Vec<Rel>,
    pub rel_ix: HashMap<String, usize>,
    pub arrs: Vec<Arr>,
    arr_ix: HashMap<(usize, Vec<usize>), usize>,
    pub rules: Vec<Rule>,
    pub plans: Vec<Plan>,
    /// Per layer, the plans that start it from every fact.
    pub naive: Vec<Vec<usize>>,
    pub strata: u32,
}

/// What a text gave: its rules, and its facts as rows by relation name.
#[derive(Default)]
pub struct Piece {
    pub rules: Vec<(String, Vec<RawLit>, Vec<(bool, RawLit)>, Vec<(String, T, T)>, Vec<usize>)>,
    pub facts: HashMap<String, (usize, Vec<Val>)>,
}

#[derive(Clone, Debug)]
pub struct RawLit {
    pub rel: String,
    pub args: Vec<T>,
}

fn lit_name(h: &Heap, rel: u32, book: &Book) -> Result<String, String> {
    match book {
        Book::Bare => Ok(h.name(rel).to_string()),
        Book::Named(b) => Ok(format!("{}@{}", h.name(rel), h.name(*b))),
        Book::Var(_) => Err("a book named by a variable is not built yet".into()),
    }
}

fn term(h: &Heap, t: rofl::term::Term, vars: &mut Vec<u32>) -> T {
    let d = val::dict();
    match t.kind() {
        TermK::Int(i) => T::Const(val::int(i)),
        TermK::Atom(s) => T::Const(d.atom(h.name(s))),
        TermK::Str(s) => T::Const(d.str(h.name(s))),
        TermK::Var(s) => {
            let i = vars.iter().position(|v| *v == s).unwrap_or_else(|| {
                vars.push(s);
                vars.len() - 1
            });
            T::Var(i as u16)
        }
        TermK::Func(f) => {
            let name = d.atom(h.name(h.fname(f)));
            let args: Vec<T> = h.fargs(f).iter().map(|a| term(h, *a, vars)).collect();
            if args.iter().all(|a| matches!(a, T::Const(_))) {
                let vs: Vec<Val> = args.iter().map(|a| if let T::Const(v) = a { *v } else { unreachable!() }).collect();
                T::Const(d.func(name, &vs))
            } else {
                T::Func(name, args)
            }
        }
    }
}

/// One parsed piece of text into rules and fact rows.
pub fn read(h: &Heap, clauses: &[Clause], piece: &mut Piece) -> Result<(), String> {
    for c in clauses {
        if c.lattice.is_some() || c.tag || c.dom.is_some() || c.ord.is_some() || c.structure.is_some() || c.want {
            return Err(format!("not built yet: {}", rofl::rofl_parse::show(h, c)));
        }
        if c.head.tense != Tense::Now {
            return Err(format!("not built yet, a tense: {}", rofl::rofl_parse::show(h, c)));
        }
        let mut vars = Vec::new();
        let rel = lit_name(h, c.head.rel, &c.head.book)?;
        let args: Vec<T> = c.head.args.iter().map(|a| term(h, *a, &mut vars)).collect();
        if c.body.is_empty() && vars.is_empty() {
            let e = piece.facts.entry(rel).or_insert((args.len(), Vec::new()));
            e.1.extend(args.iter().map(|a| if let T::Const(v) = a { *v } else { unreachable!() }));
            continue;
        }
        let head = RawLit { rel, args };
        let mut lits = Vec::new();
        let mut ops = Vec::new();
        for e in &c.body {
            match e {
                Elem::Pos(l) | Elem::Neg(l) => {
                    if l.tense != Tense::Now {
                        return Err(format!("not built yet, a tense: {}", rofl::rofl_parse::show(h, c)));
                    }
                    let r = RawLit { rel: lit_name(h, l.rel, &l.book)?, args: l.args.iter().map(|a| term(h, *a, &mut vars)).collect() };
                    lits.push((matches!(e, Elem::Neg(_)), r));
                }
                Elem::Builtin(op, l, r) => ops.push((h.name(*op).to_string(), term(h, *l, &mut vars), term(h, *r, &mut vars))),
                Elem::Agg(_) => return Err(format!("not built yet, an aggregate: {}", rofl::rofl_parse::show(h, c))),
            }
        }
        let _ = rofl::rofl_parse::show(h, c);
        piece.rules.push((rofl::rofl_parse::show(h, c), vec![head], lits, ops, vec![vars.len()]));
    }
    Ok(())
}

impl Program {
    pub fn rel(&mut self, name: &str, arity: usize) -> Result<usize, String> {
        if let Some(&i) = self.rel_ix.get(name) {
            if self.rels[i].arity != arity {
                return Err(format!("{name} is used with {} and {arity} arguments", self.rels[i].arity));
            }
            return Ok(i);
        }
        self.rels.push(Rel { name: name.to_string(), arity, stratum: 0, arrs: Vec::new(), deltas: Vec::new() });
        self.rel_ix.insert(name.to_string(), self.rels.len() - 1);
        Ok(self.rels.len() - 1)
    }

    fn arr(&mut self, rel: usize, mut key: Vec<usize>) -> usize {
        key.sort_unstable();
        key.dedup();
        if let Some(&a) = self.arr_ix.get(&(rel, key.clone())) {
            return a;
        }
        let mut perm = key.clone();
        perm.extend((0..self.rels[rel].arity).filter(|c| !key.contains(c)));
        self.arrs.push(Arr { rel, key: key.clone(), perm });
        let a = self.arrs.len() - 1;
        self.rels[rel].arrs.push(a);
        self.arr_ix.insert((rel, key), a);
        a
    }

    pub fn build(pieces: &[Piece]) -> Result<Program, String> {
        let mut p = Program::default();
        for pc in pieces {
            let mut names: Vec<_> = pc.facts.iter().collect();
            names.sort_by(|a, b| a.0.cmp(b.0));
            for (name, (ar, _)) in names {
                p.rel(name, *ar)?;
            }
        }
        for pc in pieces {
            for (text, head, lits, ops, nv) in &pc.rules {
                let mut atom = |p: &mut Program, l: &RawLit| -> Result<Atom, String> { Ok(Atom { rel: p.rel(&l.rel, l.args.len())?, args: l.args.clone() }) };
                let head = atom(&mut p, &head[0])?;
                let mut body = Vec::new();
                for (neg, l) in lits {
                    let a = atom(&mut p, l)?;
                    body.push(if *neg { B::Neg(a) } else { B::Pos(a) });
                }
                for (op, l, r) in ops {
                    body.push(B::Op(op.clone(), l.clone(), r.clone()));
                }
                p.rules.push(Rule { head, body, nvars: nv[0], stratum: 0, text: text.clone() });
            }
        }
        p.stratify()?;
        for r in 0..p.rules.len() {
            p.plan_rule(r)?;
        }
        Ok(p)
    }

    fn stratify(&mut self) -> Result<(), String> {
        let n = self.rels.len();
        let mut s = vec![0u32; n];
        for round in 0..=n {
            let mut moved = false;
            for r in &self.rules {
                let h = r.head.rel;
                for b in &r.body {
                    let need = match b {
                        B::Pos(a) => s[a.rel],
                        B::Neg(a) => s[a.rel] + 1,
                        B::Op(..) => 0,
                    };
                    if s[h] < need {
                        s[h] = need;
                        moved = true;
                    }
                }
            }
            if !moved {
                break;
            }
            if round == n {
                return Err("a relation depends on its own negation: the rules have no layers".into());
            }
        }
        for (i, r) in self.rels.iter_mut().enumerate() {
            r.stratum = s[i];
        }
        for r in &mut self.rules {
            r.stratum = s[r.head.rel];
        }
        self.strata = s.iter().copied().max().unwrap_or(0) + 1;
        self.naive = vec![Vec::new(); self.strata as usize];
        Ok(())
    }

    fn plan_rule(&mut self, r: usize) -> Result<(), String> {
        let stratum = self.rules[r].stratum;
        let body = self.rules[r].body.clone();
        let pos: Vec<usize> = (0..body.len()).filter(|&i| matches!(body[i], B::Pos(_))).collect();
        let first = pos.first().copied();
        let plan = self.plan(r, first, None)?;
        self.plans.push(plan);
        self.naive[stratum as usize].push(self.plans.len() - 1);
        for &i in &pos {
            let B::Pos(a) = &body[i] else { unreachable!() };
            if self.rels[a.rel].stratum == stratum {
                let plan = self.plan(r, Some(i), Some(i))?;
                self.plans.push(plan);
                let k = self.plans.len() - 1;
                self.rels[a.rel].deltas.push(k);
            }
        }
        Ok(())
    }

    /// The plan starting at premise `src`; `delta` is the premise whose new facts it starts from, None for all.
    fn plan(&mut self, r: usize, src: Option<usize>, delta: Option<usize>) -> Result<Plan, String> {
        let rule = &self.rules[r];
        let body = rule.body.clone();
        let head = rule.head.clone();
        let text = rule.text.clone();
        let mut bound = vec![false; rule.nvars];
        let mut left: Vec<usize> = (0..body.len()).filter(|i| Some(*i) != src).collect();
        let mut steps = Vec::new();
        let src_acts = src.map(|i| {
            let B::Pos(a) = &body[i] else { unreachable!() };
            let acts: Vec<Src> = a
                .args
                .iter()
                .map(|t| match t {
                    T::Const(v) => Src::Is(*v),
                    T::Var(v) if bound[*v as usize] => Src::Eq(*v),
                    T::Var(v) => {
                        bound[*v as usize] = true;
                        Src::Bind(*v)
                    }
                    T::Func(..) => Src::Is(u64::MAX),
                })
                .collect();
            (a.rel, acts)
        });
        if let Some((_, acts)) = &src_acts {
            if acts.iter().any(|a| matches!(a, Src::Is(u64::MAX))) {
                return Err(format!("not built yet, a compound term with variables in a premise: {text}"));
            }
        }
        let ver = |j: usize| match delta {
            None => Ver::All,
            Some(d) if j < d => Ver::New,
            Some(_) => Ver::Old,
        };
        let is_bound = |t: &T, bound: &[bool]| -> bool {
            fn walk(t: &T, b: &[bool]) -> bool {
                match t {
                    T::Var(v) => b[*v as usize],
                    T::Const(_) => true,
                    T::Func(_, a) => a.iter().all(|x| walk(x, b)),
                }
            }
            walk(t, bound)
        };
        while !left.is_empty() {
            // a test or a negation as soon as what it reads is bound
            let mut placed = false;
            for k in 0..left.len() {
                let j = left[k];
                match &body[j] {
                    B::Neg(a) if a.args.iter().all(|t| is_bound(t, &bound)) => {
                        let arr = self.arr(a.rel, (0..a.args.len()).collect());
                        let key = self.arrs[arr].perm.iter().map(|&c| a.args[c].clone()).collect();
                        steps.push(Step::Look { arr, key, acts: Vec::new(), ver: Ver::All, neg: true });
                    }
                    B::Op(op, l, rr) if is_bound(l, &bound) && is_bound(rr, &bound) => {
                        steps.push(Step::Test { op: op.clone(), l: l.clone(), r: rr.clone() });
                    }
                    B::Op(op, T::Var(v), e) if (op == "=" || op == "is") && !bound[*v as usize] && is_bound(e, &bound) => {
                        steps.push(Step::Let { var: *v, e: e.clone() });
                        bound[*v as usize] = true;
                    }
                    B::Op(op, e, T::Var(v)) if op == "=" && !bound[*v as usize] && is_bound(e, &bound) => {
                        steps.push(Step::Let { var: *v, e: e.clone() });
                        bound[*v as usize] = true;
                    }
                    _ => continue,
                }
                left.remove(k);
                placed = true;
                break;
            }
            if placed {
                continue;
            }
            // the positive premise with the most columns bound, the first written on a tie
            let mut best: Option<(usize, usize)> = None;
            for (k, &j) in left.iter().enumerate() {
                if let B::Pos(a) = &body[j] {
                    let n = a.args.iter().filter(|t| is_bound(t, &bound)).count();
                    if best.is_none_or(|(_, bn)| n > bn) {
                        best = Some((k, n));
                    }
                }
            }
            let Some((k, _)) = best else {
                return Err(format!("a variable is never bound: {text}"));
            };
            let j = left.remove(k);
            let B::Pos(a) = &body[j] else { unreachable!() };
            if a.args.iter().any(|t| matches!(t, T::Func(..)) && !is_bound(t, &bound)) {
                return Err(format!("not built yet, a compound term with variables in a premise: {text}"));
            }
            let keycols: Vec<usize> = (0..a.args.len()).filter(|&c| is_bound(&a.args[c], &bound)).collect();
            let arr = self.arr(a.rel, keycols);
            let nk = self.arrs[arr].key.len();
            let perm = self.arrs[arr].perm.clone();
            let key = perm[..nk].iter().map(|&c| a.args[c].clone()).collect();
            let acts = perm[nk..]
                .iter()
                .map(|&c| {
                    let T::Var(v) = a.args[c] else { unreachable!() };
                    if bound[v as usize] {
                        Act::Eq(v)
                    } else {
                        bound[v as usize] = true;
                        Act::Bind(v)
                    }
                })
                .collect();
            steps.push(Step::Look { arr, key, acts, ver: ver(j), neg: false });
        }
        if !head.args.iter().all(|t| is_bound(t, &bound)) {
            return Err(format!("a variable of the head is never bound: {text}"));
        }
        Ok(Plan { rule: r, src: src_acts, steps })
    }
}
