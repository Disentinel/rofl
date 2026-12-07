//! A question answered from what mesh derived: the rows of its relation that fit it, read by its variables.

use super::plan::Program;
use super::val;

/// A relation as a question reads it: its name with its book, its arity, whether its rows are its answer as they
/// stand (no lattice, closure, open answer or kernel book, inside the cone), how many it holds, and its rows.
pub struct Rows<'a> {
    pub name: &'a str,
    pub arity: usize,
    pub plain: bool,
    pub n: usize,
    pub rows: &'a [u64],
}

/// The relations of a world mesh evaluated, as a question reads them.
pub fn rows<'a>(prog: &'a Program, results: &'a [(usize, u64, Vec<u64>)]) -> Vec<Rows<'a>> {
    prog.rels.iter().enumerate().map(|(i, r)| {
        let (n, _, ref rows) = results[r.fin.unwrap_or(i)];
        let plain = r.lat.is_none() && r.tree.is_none() && !r.open && r.thr.is_none() && !r.name.contains('$') && !r.name.contains('@') && prog.coned.as_ref().is_none_or(|c| c[i]);
        Rows { name: &r.name, arity: r.arity, plain, n, rows }
    }).collect()
}
use rofl::rofl_parse::{self, Book};
use rofl::session::Answer;
use rofl::term::{Heap, TermK};

/// The answer, or None where the question needs what mesh does not say yet: a relation it does not hold as rows (a
/// lattice, a tree's closure, an open answer, one of the kernel's), a world with shrugs or cut by its wall, a set in
/// the question, a question that does not parse as one literal (the session says why).
pub fn answer(rels: &[Rows], coned: bool, cut: bool, q: &str) -> Option<Answer> {
    let t0 = std::time::Instant::now();
    if cut || q.contains('{') || rels.iter().any(|r| r.name.starts_with("shrug[") && r.n > 0) {
        return None;
    }
    let mut h = Heap::default();
    let cs = rofl_parse::parse(&mut h, &format!("{}.", q.trim().trim_end_matches('.'))).ok()?;
    let [c] = cs.as_slice() else { return None };
    if !c.body.is_empty() || c.lattice.is_some() {
        return None;
    }
    let lit = &c.head;
    let name = h.name(lit.rel).to_string();
    let book = match lit.book {
        Book::Bare => None,
        Book::Named(b) => Some(h.name(b).to_string()),
        Book::Var(_) => return None,
    };
    let arity = lit.args.len();
    // the bound columns by their text, the variables in order of first appearance, a repeated one an equality
    let (mut vars, mut col, mut same, mut bound) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, a) in lit.args.iter().enumerate() {
        match a.kind() {
            TermK::Var(s) => {
                let n = h.name(s).to_string();
                match vars.iter().position(|v| *v == n) {
                    Some(j) => same.push((col[j], i)),
                    None => {
                        vars.push(n);
                        col.push(i);
                    }
                }
            }
            _ => bound.push((i, h.canon(*a))),
        }
    }
    let asked: Vec<&Rows> = rels.iter()
        .filter(|r| r.arity == arity && r.name.split_once('[').is_some_and(|(n, b)| n == name && book.as_deref().is_none_or(|k| b.strip_suffix(']') == Some(k))))
        .collect();
    // (a relation the world does not know holds nothing, but under a cone it may be one the cone left out)
    if (asked.is_empty() && coned) || asked.iter().any(|r| !r.plain) {
        return None;
    }
    let d = val::dict();
    let text = |v: u64| {
        let mut s = String::new();
        d.canon(v, &mut s);
        s
    };
    let (mut rows, mut keys, mut scanned) = (Vec::new(), Vec::new(), 0);
    for r in asked {
        let (n, vals) = (r.n, r.rows);
        if arity == 0 {
            scanned += n.min(1);
            if n > 0 {
                rows.push(Vec::new());
                keys.push(format!("{}()", r.name));
            }
            continue;
        }
        for row in vals.chunks(arity) {
            scanned += 1;
            if same.iter().any(|&(a, b)| row[a] != row[b]) || bound.iter().any(|(c, t)| text(row[*c]) != *t) {
                continue;
            }
            rows.push(col.iter().map(|&c| text(row[c])).collect());
            keys.push(format!("{}({})", r.name, row.iter().map(|&v| text(v)).collect::<Vec<_>>().join(",")));
        }
    }
    // in the order of their keys, whichever worker held each
    let mut by: Vec<(String, Vec<String>)> = keys.into_iter().zip(rows).collect();
    by.sort_by(|a, b| rofl::term::cmp_js(&a.0, &b.0));
    let (keys, rows): (Vec<String>, Vec<Vec<String>>) = by.into_iter().unzip();
    Some(Answer { vars, rows, keys, scanned, probed: false, micros: t0.elapsed().as_micros(), shrugs: Vec::new(), partial: false })
}

/// Where the world's `site[fixpointplan]` places each value of the answer: its file and line, as the session's
/// `places` says them.
pub fn places(rels: &[Rows], a: &Answer) -> Vec<(String, Vec<String>)> {
    let d = val::dict();
    let text = |v: u64| match d.get(v) {
        Some(val::Entry::Str(s)) => s,
        _ => {
            let mut s = String::new();
            d.canon(v, &mut s);
            s
        }
    };
    let rows = |name: &str, arity: usize| rels.iter().find(|r| r.name == name && r.arity == arity).map(|r| r.rows);
    let sites: Vec<String> = rows("site[fixpointplan]", 2).map_or_else(Vec::new, |v| v.chunks(2).map(|r| format!("{}[{}]", text(r[0]), text(r[1]))).collect());
    let mut at: std::collections::HashMap<String, Vec<String>> = Default::default();
    for s in &sites {
        for r in rows(s, 3).into_iter().flat_map(|v| v.chunks(3)) {
            if val::is_atom(r[0]) {
                at.entry(text(r[0])).or_insert_with(|| r[1..].iter().map(|&v| text(v)).collect());
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    a.rows.iter().flatten().filter(|v| seen.insert(v.as_str())).filter_map(|v| Some((v.clone(), at.get(v)?.clone()))).collect()
}
