//! A question answered from what mesh derived: the rows of its relation that fit it, read by its variables.

use super::plan::Program;
use super::val;
use rofl::rofl_parse::{self, Book};
use rofl::session::Answer;
use rofl::term::{Heap, TermK};

/// The answer, or None where the question needs what mesh does not say yet: a relation it does not hold as rows (a
/// lattice, a tree's closure, an open answer, one of the kernel's), a world with shrugs or cut by its wall, a set in
/// the question, a question that does not parse as one literal (the session says why).
pub fn answer(prog: &Program, results: &[(usize, u64, Vec<u64>)], cut: bool, q: &str) -> Option<Answer> {
    let t0 = std::time::Instant::now();
    if cut || q.contains('{') || shrugs(prog, results) {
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
    let rels: Vec<usize> = (0..prog.rels.len())
        .filter(|&i| prog.rels[i].arity == arity && prog.rels[i].name.split_once('[').is_some_and(|(n, b)| n == name && book.as_deref().is_none_or(|k| b.strip_suffix(']') == Some(k))))
        .collect();
    if rels.is_empty() || rels.iter().any(|&i| {
        let r = &prog.rels[i];
        r.lat.is_some() || r.tree.is_some() || r.open || r.thr.is_some() || r.name.contains('$') || r.name.contains('@')
    }) {
        return None;
    }
    let d = val::dict();
    let text = |v: u64| {
        let mut s = String::new();
        d.canon(v, &mut s);
        s
    };
    let (mut rows, mut keys, mut scanned) = (Vec::new(), Vec::new(), 0);
    for &i in &rels {
        let r = &prog.rels[i];
        let (n, _, ref vals) = results[r.fin.unwrap_or(i)];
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
    Some(Answer { vars, rows, keys, scanned, probed: false, micros: t0.elapsed().as_micros(), shrugs: Vec::new(), partial: false })
}

/// Whether the world holds a shrug: an answer may then be one, as the session says it.
fn shrugs(prog: &Program, results: &[(usize, u64, Vec<u64>)]) -> bool {
    prog.rels.iter().enumerate().any(|(i, r)| r.name.starts_with("shrug[") && results[i].0 > 0)
}

/// Where the world's `site[fixpointplan]` places each value of the answer: its file and line, as the session's
/// `places` says them.
pub fn places(prog: &Program, results: &[(usize, u64, Vec<u64>)], a: &Answer) -> Vec<(String, Vec<String>)> {
    let d = val::dict();
    let text = |v: u64| match d.get(v) {
        Some(val::Entry::Str(s)) => s,
        _ => {
            let mut s = String::new();
            d.canon(v, &mut s);
            s
        }
    };
    let rows = |name: &str, arity: usize| prog.rel_ix.get(&(name.to_string(), arity)).map(|&i| &results[prog.rels[i].fin.unwrap_or(i)].2);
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
