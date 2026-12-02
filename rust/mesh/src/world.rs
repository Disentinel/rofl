//! A world read by the current loader (the kernel, books, declarations lowered to rules): its rules and base facts
//! handed to the plans. A literal whose book is a variable reads every book of its name, so its rule is written
//! once per book.

use crate::plan::{rel_name, term, RAgg, RB, RRule, RawLit, T};
use crate::val::{self, Val};
use rofl::reflect::{BodyElem, Lit, Temporal};
use rofl::term::{Heap, TermK};
use std::collections::{BTreeMap, BTreeSet};

pub struct World {
    pub rules: Vec<RRule>,
    pub facts: Vec<(String, usize, Vec<Val>)>,
    pub skipped: usize,
    /// The closures of declared trees, each (closure, tree) by relation name: walked, not evaluated.
    pub trees: Vec<(String, String, String, String)>,
    /// The order lattices: relation, arity, operation.
    pub lattices: Vec<(String, usize, String)>,
    /// The current engine's world, loaded and not evaluated: a whynot walks its rules over what was derived.
    pub session: rofl::session::Session,
}

fn book_var(l: &Lit) -> Option<u32> {
    match l.persp.kind() {
        TermK::Var(v) => Some(v),
        _ => None,
    }
}

fn lits<'a>(b: &'a [BodyElem], out: &mut Vec<&'a Lit>) {
    for e in b {
        match e {
            BodyElem::Pos(l) | BodyElem::Neg(l) => out.push(l),
            BodyElem::Agg(a) => lits(&a.body, out),
            BodyElem::Bi { .. } => {}
        }
    }
}

struct Conv<'a> {
    h: &'a Heap,
    vars: Vec<u32>,
    fixed: Vec<(u32, Val)>,
    books: Vec<(u32, String)>,
}

impl Conv<'_> {
    fn lit(&mut self, l: &Lit) -> Result<RawLit, String> {
        if l.temporal != Temporal::Now {
            return Err("a premise in another tense".into());
        }
        let book = match l.persp.kind() {
            TermK::Atom(b) => self.h.name(b).to_string(),
            TermK::Var(v) => self.books.iter().find(|(x, _)| *x == v).map(|(_, b)| b.clone()).ok_or("a book no premise binds")?,
            _ => return Err("a book that is no name".into()),
        };
        Ok(RawLit { rel: rel_name(self.h.name(l.rel), &book), args: l.args.iter().map(|a| term(self.h, *a, &mut self.vars, &self.fixed)).collect() })
    }

    fn t(&mut self, t: rofl::term::Term) -> T {
        term(self.h, t, &mut self.vars, &self.fixed)
    }

    fn body(&mut self, b: &[BodyElem]) -> Result<Vec<RB>, String> {
        let mut out = Vec::new();
        for e in b {
            out.push(match e {
                BodyElem::Pos(l) => RB::Pos(self.lit(l)?),
                BodyElem::Neg(l) => RB::Neg(self.lit(l)?),
                BodyElem::Bi { op, l, r } => RB::Op(self.h.name(*op).to_string(), self.t(*l), self.t(*r)),
                BodyElem::Agg(a) => RB::Agg(RAgg {
                    op: format!("{:?}", a.op).to_lowercase(),
                    result: self.t(a.result),
                    vals: a.vals.iter().map(|x| self.t(*x)).collect(),
                    keys: a.keys.iter().map(|x| self.t(*x)).collect(),
                    body: self.body(&a.body)?,
                }),
            });
        }
        Ok(out)
    }
}

/// `tick`: Some(false) keeps only the timeless facts (past a tick's boundary), Some(true) only the tick's own.
pub fn load(files: &[String], retract: &[String], tick: Option<bool>) -> Result<World, String> {
    let mut s;
    let texts: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))).collect::<Result<_, _>>()?;
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    // a file refused is left out and said, the rest is the world, as `rofl load` does
    let mut refs: Vec<(usize, &str)> = refs.into_iter().enumerate().collect();
    loop {
        let mut s1 = rofl::session::Session::fresh(i64::MAX);
        match s1.load_each(&refs.iter().map(|x| x.1).collect::<Vec<_>>(), None) {
            Ok(_) => {
                s = s1;
                break;
            }
            Err((i, d)) => {
                eprintln!("{} refused: {}", files[refs[i].0], d.join("; "));
                refs.remove(i);
            }
        }
    }
    // a fact retracted is a world without it, as `rofl load --retract` must leave it
    for q in retract {
        s.retract(q).map_err(|e| format!("retract {q}: {e}"))?;
    }
    let e = &s.eval;
    let h = &e.h;
    // the base facts, by relation
    let mut by: BTreeMap<(String, usize), Vec<Val>> = BTreeMap::new();
    let mut vars = Vec::new();
    for f in e.store.all_facts() {
        let r = e.store.rec(f);
        // past a tick's boundary only the timeless facts stay
        if tick.is_some_and(|t| t != (r.flags() & rofl::store::F_TICK != 0)) {
            continue;
        }
        let args = e.store.args(f);
        let name = rel_name(h.name(r.rel), h.name(r.persp));
        let ent = by.entry((name, args.len())).or_default();
        for a in args {
            match term(h, *a, &mut vars, &[]) {
                T::Const(v) => ent.push(v),
                _ => return Err("a base fact with a variable".into()),
            }
        }
    }
    // the books each name is in
    let mut books: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, _) in by.keys() {
        let (n, b) = name.split_once('[').unwrap();
        books.entry(n.to_string()).or_default().insert(b.trim_end_matches(']').to_string());
    }
    for r in &e.rules {
        if let TermK::Atom(b) = r.clause.head.persp.kind() {
            books.entry(h.name(r.clause.head.rel).to_string()).or_default().insert(h.name(b).to_string());
        }
    }
    // a head whose book is a variable is in every book its premises with that variable are in
    loop {
        let mut grew = false;
        for r in &e.rules {
            let c = &r.clause;
            let Some(hv) = book_var(&c.head) else { continue };
            let mut ls = Vec::new();
            lits(&c.body, &mut ls);
            let mut add: BTreeSet<String> = BTreeSet::new();
            for l in ls.iter().filter(|l| book_var(l) == Some(hv)) {
                if let Some(bs) = books.get(h.name(l.rel)) {
                    add.extend(bs.iter().cloned());
                }
            }
            let ent = books.entry(h.name(c.head.rel).to_string()).or_default();
            for b in add {
                grew |= ent.insert(b);
            }
        }
        if !grew {
            break;
        }
    }
    // a tree declared with its closure: the closure's rules (the edge and the step) are the walk's
    let d = val::dict();
    let text = |v: &Val| d.text(*v).unwrap_or_default();
    let kernel = |n: &'static str| by.iter().filter(move |((x, _), _)| x.starts_with(n) && x.ends_with("[$kernel]")).flat_map(|((_, a), rows)| rows.chunks(*a));
    let trees_of: BTreeSet<String> = kernel("structure_decl[").filter(|r| text(&r[2]) == "tree").map(|r| text(&r[0])).collect();
    let walked: BTreeMap<String, String> = kernel("structure_closure[").filter(|r| trees_of.contains(&text(&r[0]))).map(|r| (text(&r[1]), text(&r[0]))).collect();
    // the closure's two rules by their ids, which a why names: the edge and the step
    let mut ids: BTreeMap<&str, (String, String)> = BTreeMap::new();
    for r in &e.rules {
        let c = &r.clause;
        if let Some(e) = walked.get_key_value(h.name(c.head.rel)).map(|x| ids.entry(x.0.as_str()).or_default()) {
            let id = h.name(r.id).to_string();
            if c.body.len() == 1 { e.0 = id } else { e.1 = id }
        }
    }
    let mut trees = Vec::new();
    for (c, t) in &walked {
        let (edge, step) = ids.get(c.as_str()).cloned().unwrap_or_default();
        for b in books.get(c).into_iter().flatten() {
            trees.push((rel_name(c, b), rel_name(t, b), edge.clone(), step.clone()));
        }
    }
    let mut rules = Vec::new();
    let mut skipped = 0;
    let mut refused = Vec::new();
    let mut lattices = Vec::new();
    if kernel("dominance[").next().is_some() {
        refused.push("not built yet, subsumption (`<=` rules)".to_string());
    }
    for r in kernel("tag_decl[") {
        refused.push(format!("not built yet, the tag of {}", text(&r[0])));
    }
    for r in kernel("lattice_decl[") {
        let (n, a, op) = (text(&r[0]), val::as_int(r[1]).unwrap_or(0) as usize, text(&r[2]));
        if a == 0 {
            continue;
        }
        if !["min", "max", "or", "and"].contains(&op.as_str()) {
            refused.push(format!("not built yet, the join lattice {op}: {n}"));
            continue;
        }
        for b in books.get(&n).into_iter().flatten() {
            lattices.push((rel_name(&n, b), a, op.clone()));
        }
    }
    for r in &e.rules {
        let c = &r.clause;
        if walked.contains_key(h.name(c.head.rel)) {
            continue;
        }
        if !r.safe {
            if std::env::var("MESH_DEBUG").is_ok() {
                eprintln!("left out ({}): {}", if r.safe { "next" } else { "unsafe" }, r.canon);
            }
            skipped += 1;
            continue;
        }
        // a book named by a variable: one copy of the rule for each book of the literal's name
        let mut ls = Vec::new();
        lits(&c.body, &mut ls);
        let mut choices: Vec<Vec<(u32, String)>> = vec![Vec::new()];
        for l in ls.iter().copied() {
            let Some(v) = book_var(l) else { continue };
            if choices.is_empty() {
                break;
            }
            if choices[0].iter().any(|(x, _)| *x == v) {
                continue;
            }
            let pos: Vec<&Lit> = c.body.iter().filter_map(|b| if let BodyElem::Pos(x) = b { Some(x) } else { None }).filter(|x| book_var(x) == Some(v)).collect();
            let of = |x: &Lit| books.get(h.name(x.rel)).cloned().unwrap_or_default();
            let set = pos.iter().map(|x| of(x)).min_by_key(|s| s.len()).unwrap_or_else(|| of(l));
            let bs: Vec<String> = set.into_iter().collect();
            choices = choices.into_iter().flat_map(|c| bs.iter().map(move |b| [c.clone(), vec![(v, b.clone())]].concat())).collect();
        }
        for books_of in choices {
            let fixed = books_of.iter().map(|(v, b)| (*v, val::dict().atom(b))).collect();
            let mut cv = Conv { h, vars: Vec::new(), fixed, books: books_of };
            let text = format!("{} {}", h.name(r.id), r.canon);
            let rule = (|| -> Result<RRule, String> {
                // a conclusion of the next tick goes to a relation of its own, staged for it
                let mut hl = c.head.clone();
                hl.temporal = Temporal::Now;
                let mut head = cv.lit(&hl)?;
                if c.head.temporal == Temporal::Next {
                    head.rel = head.rel.replacen('[', "@next[", 1);
                }
                let body = cv.body(&c.body)?;
                Ok(RRule { text: text.clone(), head, body, nvars: cv.vars.len(), names: cv.vars.iter().map(|v| h.name(*v).to_string()).collect() })
            })();
            match rule {
                Ok(r) => rules.push(r),
                Err(e) => refused.push(format!("{e}: rule {text}")),
            }
        }
    }
    if !refused.is_empty() {
        return Err(refused.join("\n"));
    }
    Ok(World { rules, facts: by.into_iter().map(|((n, a), rows)| (n, a, rows)).collect(), skipped, trees, lattices, session: s })
}
