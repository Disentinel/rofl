//! What the rules of a world use, as the current loader leaves them: books, tenses, aggregates, builtins.

use crate::reflect::{BodyElem, Lit};
use crate::term::TermK;
use std::collections::BTreeMap;

pub(crate) fn survey(files: &[String]) {
    let mut s = crate::session::Session::fresh(i64::MAX);
    let texts: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).unwrap()).collect();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    if let Err((i, d)) = s.load_each(&refs, None) {
        eprintln!("{} refused: {}", files[i], d.join("; "));
        return;
    }
    let e = &s.eval;
    let mut c: BTreeMap<String, usize> = BTreeMap::new();
    let mut add = |k: String| *c.entry(k).or_default() += 1;
    let lit = |l: &Lit, at: &str, add: &mut dyn FnMut(String)| {
        match l.persp.kind() {
            TermK::Atom(_) => add(format!("{at} book const")),
            TermK::Var(_) => add(format!("{at} book var")),
            _ => add(format!("{at} book other")),
        }
        add(format!("{at} tense {}", l.temporal.name()));
        for a in &l.args {
            if let TermK::Func(_) = a.kind() {
                add(format!("{at} compound arg"));
            }
        }
    };
    for r in &e.rules {
        add("rules".into());
        lit(&r.clause.head, "head", &mut add);
        for b in &r.clause.body {
            match b {
                BodyElem::Pos(l) => lit(l, "pos", &mut add),
                BodyElem::Neg(l) => lit(l, "neg", &mut add),
                BodyElem::Bi { op, r: rr, l: ll } => {
                    add(format!("op {}", e.h.name(*op)));
                    for t in [ll, rr] {
                        if let TermK::Func(f) = t.kind() {
                            add(format!("fn {}", e.h.name(e.h.fname(f))));
                        }
                    }
                }
                BodyElem::Agg(a) => add(format!("agg {:?}", a.op)),
            }
        }
    }
    add(format!("facts {}", e.store.all_facts().len()));
    for (k, v) in c {
        println!("{v}\t{k}");
    }
}
