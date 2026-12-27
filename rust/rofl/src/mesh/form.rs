//! HOW A DERIVATION IS KEPT. The fact a rule concludes says most of what its body matched: the variables of the head.
//! A premise all of whose variables are known is not kept, its id is made again from them; one with a variable more
//! tells that variable's value, or its id. Each rule's form says which, so a derivation holds the words its fact
//! does not. A premise the rule does not say so (a cell with no member, a row with an open place, a change's) leaves
//! the derivation whole: the ids of its premises.

use super::eval::{fid, REMOVED, NONE, PAIR};
use super::plan::{Program, B, T};
use super::val::{self, Val};
use std::sync::Arc;

/// On the rule of a derivation sent: the words after it are those its form asks, not its premises' ids.
pub const BRIEF: u64 = 1 << 63;

#[derive(Clone, Debug, PartialEq)]
enum Prem {
    /// A fact of the relation, its columns.
    Fact(usize, Vec<T>),
    /// A pair of the tree's closure.
    Pair(usize, [T; 2]),
}

/// A word kept: column `1` of premise `0`, the value of variable `2`; or the premise's id.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Word {
    Var(usize, usize, u16),
    Id(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    /// The rule, or `REMOVED` where a rule gone since made the derivations told so.
    rule: u64,
    nvars: usize,
    head: Vec<T>,
    /// The premises that stand in a derivation, and the place of each in the body.
    prems: Vec<Prem>,
    at: Vec<usize>,
    words: Vec<Word>,
}

/// The form of each rule by its number, and after them those of the rules gone since the world was kept.
pub type Forms = Vec<Option<Form>>;

impl Prem {
    fn args(&self) -> &[T] {
        match self {
            Prem::Fact(_, a) => a,
            Prem::Pair(_, a) => a,
        }
    }
}

pub fn forms(prog: &Program) -> Arc<Forms> {
    let words = |known: &[bool], prems: &[Prem], greedy: bool| -> Option<Vec<Word>> {
        let mut known = known.to_vec();
        let mut words = Vec::new();
        let mut left: Vec<usize> = (0..prems.len()).collect();
        // (the most variables told by one word: 1 where a premise's id is as short)
        for most in if greedy { 1..=1 } else { 1..=usize::MAX } {
            while let Some(at) = left.iter().position(|&i| loose(&prems[i], &known).is_some_and(|l| l.len() <= most)) {
                let i = left.remove(at);
                for (c, v) in loose(&prems[i], &known).unwrap() {
                    words.push(Word::Var(i, c, v));
                    known[v as usize] = true;
                }
            }
            if left.iter().all(|&i| loose(&prems[i], &known).is_none()) {
                break;
            }
        }
        for i in left {
            if let Prem::Fact(..) = prems[i] {
                words.push(Word::Id(i));
                continue;
            }
            // (a pair has no id: its ends are told)
            for (c, v) in loose(&prems[i], &known)? {
                words.push(Word::Var(i, c, v));
                known[v as usize] = true;
            }
        }
        Some(words)
    };
    Arc::new(prog.rules.iter().enumerate().map(|(ri, r)| {
        let head = &prog.rels[r.head.rel];
        // (a value a lattice joined or a widening moved is not the one the rule concluded)
        if head.open || prog.widen.contains_key(&r.head.rel) || head.lat.as_deref().is_some_and(|l| !matches!(l, "min" | "max")) {
            return None;
        }
        let (at, prems): (Vec<_>, Vec<_>) = r.body.iter().enumerate().filter_map(|(i, b)| Some((i, match b {
            B::Pos(a) => match prog.rels[a.rel].tree {
                Some(t) => <[T; 2]>::try_from(a.args.clone()).ok().map(|a| Prem::Pair(t, a)),
                None => (!prog.rels[a.rel].open).then(|| Prem::Fact(a.rel, a.args.clone())),
            },
            // (a rank or a quantile read by subject has one row for all of them, which does not say this one's result)
            B::Agg(i, args) => (!prog.rels[prog.aggs[*i].read].open && prog.aggs[*i].share.is_none()).then(|| Prem::Fact(prog.aggs[*i].read, args.clone())),
            _ => return None,
        }))).unzip();
        let prems = prems.into_iter().collect::<Option<Vec<_>>>()?;
        let mut known = vec![false; r.nvars];
        let mut vs = Vec::new();
        r.head.args.iter().for_each(|t| t.vars(&mut vs));
        vs.into_iter().for_each(|v| known[v as usize] = true);
        let words = [true, false].into_iter().filter_map(|greedy| words(&known, &prems, greedy)).min_by_key(Vec::len)?;
        Some(Form { rule: ri as u64, nvars: r.nvars, head: r.head.args.clone(), prems, at, words })
    }).collect())
}

/// The variables of a premise not known, each with a column that is it; None where one is only inside a term.
fn loose(p: &Prem, known: &[bool]) -> Option<Vec<(usize, u16)>> {
    let mut vs = Vec::new();
    p.args().iter().for_each(|t| t.vars(&mut vs));
    vs.retain(|&v| !known[v as usize]);
    vs.sort_unstable();
    vs.dedup();
    vs.into_iter().map(|v| Some((p.args().iter().position(|t| *t == T::Var(v))?, v))).collect()
}

/// The variables of a term, from the value it is.
fn take(t: &T, v: Val, slots: &mut [Val]) {
    match t {
        T::Var(x) => slots[*x as usize] = v,
        T::Const(_) => {}
        T::Func(_, args) => {
            if let Some(val::Entry::Func(_, vs)) = val::dict().get(v) {
                args.iter().zip(vs).for_each(|(a, x)| take(a, x, slots));
            }
        }
    }
}

/// A derivation sent, whole: `row` the fact it concludes.
pub fn whole(prog: &Program, row: &[Val], wit: &[u64]) -> Vec<u64> {
    if wit[0] & BRIEF == 0 {
        return wit.to_vec();
    }
    prog.forms[(wit[0] & 0xffff_ffff) as usize].as_ref().expect("a derivation told by its rule's form").whole(row, wit[1..].iter().copied())
}

impl Form {
    /// How many words a derivation told so keeps.
    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn rule(&self) -> u64 {
        self.rule
    }

    /// The words of a derivation, from what each premise of the body is: its relation or its pair's tree (`of`, None
    /// where it is neither), its columns and its id. False where one is not as the rule says it.
    pub fn tell(&self, of: impl Fn(usize) -> Option<(bool, usize)>, col: impl Fn(usize, usize) -> Val, id: impl Fn(usize) -> u64, out: &mut Vec<u64>) -> bool {
        let as_said = |(p, &i): (&Prem, &usize)| of(i) == Some(match p {
            Prem::Fact(rel, _) => (false, *rel),
            Prem::Pair(tree, _) => (true, *tree),
        });
        if !self.prems.iter().zip(&self.at).all(as_said) {
            return false;
        }
        out.extend(self.words.iter().map(|w| match *w {
            Word::Var(i, c, _) => col(self.at[i], c),
            Word::Id(i) => id(self.at[i]),
        }));
        true
    }

    /// The derivation whole: the rule and how many words follow, then its premises' ids; `row` the fact it concludes.
    pub fn whole(&self, row: &[Val], words: impl Iterator<Item = u64>) -> Vec<u64> {
        // (the variables, the ids told, and a premise's columns: one room for each, taken again by the next derivation)
        thread_local! { static ROOM: std::cell::RefCell<(Vec<Val>, Vec<Option<u64>>, Vec<Val>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new(), Vec::new())) } }
        ROOM.with_borrow_mut(|(slots, ids, cols)| {
            slots.clear();
            slots.resize(self.nvars, 0);
            ids.clear();
            ids.resize(self.prems.len(), None);
            self.head.iter().zip(row).for_each(|(t, &v)| take(t, v, slots));
            for (w, x) in self.words.iter().zip(words) {
                match *w {
                    Word::Var(_, _, v) => slots[v as usize] = x,
                    Word::Id(i) => ids[i] = Some(x),
                }
            }
            let at = |t: &T| if let T::Var(v) = t { slots[*v as usize] } else { super::eval::build(t, slots) };
            let mut out = Vec::with_capacity(1 + 3 * self.prems.len());
            out.push(0);
            for (p, id) in self.prems.iter().zip(ids) {
                match (p, *id) {
                    (_, Some(f)) => out.push(f),
                    (Prem::Fact(rel, args), None) => {
                        cols.clear();
                        cols.extend(args.iter().map(at));
                        out.push(fid(*rel, cols));
                    }
                    (Prem::Pair(t, [a, b]), None) => out.extend([PAIR | *t as u64, at(a), at(b)]),
                }
            }
            out[0] = self.rule | ((out.len() - 1) as u64) << 32;
            out
        })
    }
}

/// What the derivations of a world kept become under a program: of each rule kept, the rule it is now, and of each
/// form, its place among the forms of now.
pub struct Moves {
    rules: Vec<u64>,
    codes: Vec<u32>,
    pub forms: Arc<Forms>,
    none: bool,
}

impl Moves {
    pub fn new(prog: &Program, was: &Forms, rules: &[Option<usize>]) -> Moves {
        let rules: Vec<u64> = rules.iter().map(|r| r.map_or(REMOVED, |r| r as u64)).collect();
        let mut forms = Forms::clone(&prog.forms);
        let codes: Vec<u32> = was.iter().map(|f| {
            let Some(f) = f else { return u32::MAX };
            let f = Form { rule: rules.get(f.rule as usize).copied().unwrap_or(REMOVED), ..f.clone() };
            if f.rule != REMOVED && forms[f.rule as usize].as_ref() == Some(&f) {
                return f.rule as u32;
            }
            forms.push(Some(f));
            forms.len() as u32 - 1
        }).collect();
        let none = rules.iter().enumerate().all(|(i, &r)| r == i as u64) && codes.iter().enumerate().all(|(i, &c)| c == i as u32 || c == u32::MAX);
        Moves { rules, codes, forms: Arc::new(forms), none }
    }

    pub fn rule(&self, r: u64) -> u64 {
        self.rules.get(r as usize).copied().unwrap_or(r)
    }

    pub fn code(&self, c: u32) -> u32 {
        self.codes[c as usize]
    }

    /// Whether every derivation stays as it is written.
    pub fn none(&self) -> bool {
        self.none
    }
}

/// The forms as words, for a state kept.
pub fn put(forms: &Forms, out: &mut Vec<u64>) {
    fn term(t: &T, out: &mut Vec<u64>) {
        match t {
            T::Var(v) => out.extend([0, *v as u64]),
            T::Const(c) => out.extend([1, *c]),
            T::Func(n, a) => {
                out.extend([2, *n]);
                terms(a, out);
            }
        }
    }
    fn terms(ts: &[T], out: &mut Vec<u64>) {
        out.push(ts.len() as u64);
        ts.iter().for_each(|t| term(t, out));
    }
    let from = out.len();
    out.extend([0, forms.len() as u64]);
    for f in forms {
        let Some(f) = f else {
            out.push(NONE);
            continue;
        };
        out.extend([f.rule, f.nvars as u64]);
        terms(&f.head, out);
        out.push(f.prems.len() as u64);
        for (p, at) in f.prems.iter().zip(&f.at) {
            let (kind, of) = match p {
                Prem::Fact(r, _) => (0, *r),
                Prem::Pair(t, _) => (1, *t),
            };
            out.extend([*at as u64, kind, of as u64]);
            terms(p.args(), out);
        }
        out.push(f.words.len() as u64);
        out.extend(f.words.iter().flat_map(|w| match *w {
            Word::Var(i, c, v) => [i as u64, c as u64, v as u64],
            Word::Id(i) => [i as u64, NONE, 0],
        }));
    }
    out[from] = (out.len() - from - 1) as u64;
}

/// The forms `put` wrote, their words after the first, which counts them.
pub fn read(ws: &[u64]) -> Option<Forms> {
    struct At<'a>(&'a [u64]);
    impl At<'_> {
        fn word(&mut self) -> Option<u64> {
            let (w, rest) = self.0.split_first()?;
            self.0 = rest;
            Some(*w)
        }
        fn many<X>(&mut self, mut f: impl FnMut(&mut Self) -> Option<X>) -> Option<Vec<X>> {
            (0..self.word()?).map(|_| f(self)).collect()
        }
        fn term(&mut self) -> Option<T> {
            Some(match self.word()? {
                0 => T::Var(self.word()? as u16),
                1 => T::Const(self.word()?),
                _ => T::Func(self.word()?, self.many(Self::term)?),
            })
        }
    }
    At(ws).many(|a| {
        let rule = a.word()?;
        if rule == NONE {
            return Some(None);
        }
        let nvars = a.word()? as usize;
        let head = a.many(At::term)?;
        let mut at = Vec::new();
        let prems = a.many(|a| {
            at.push(a.word()? as usize);
            let (kind, of) = (a.word()?, a.word()? as usize);
            let args = a.many(At::term)?;
            Some(if kind == 0 { Prem::Fact(of, args) } else { Prem::Pair(of, args.try_into().ok()?) })
        })?;
        let words = a.many(|a| {
            let (i, c, v) = (a.word()? as usize, a.word()?, a.word()? as u16);
            Some(if c == NONE { Word::Id(i) } else { Word::Var(i, c as usize, v) })
        })?;
        Some(Some(Form { rule, nvars, head, prems, at, words }))
    })
}
