//! A question answered from what mesh derived: the rows of its relation that fit it, read by its variables.

use super::plan::Program;
use super::val;

/// What a relation of a kept world is told by: the hash of all its rows follow from, that of its own rules and facts
/// alone (0 where they do not say what it holds), the hash of the rows in no order, and that of what a hole left unknown
/// of it (0 where none of its rules met a hole).
#[derive(Clone, Copy, Default)]
pub struct Told {
    pub all: u64,
    pub own: u64,
    pub sum: u64,
    pub unk: u64,
}

/// A relation as a question reads it: its name with its book, its arity, whether its rows are its answer as they
/// stand (no lattice, closure, open answer or kernel book, inside the cone), how many it holds, and its rows.
pub struct Rows<'a> {
    pub name: &'a str,
    pub arity: usize,
    pub plain: bool,
    /// Whether a cone left it out: its rows are not the world's.
    pub outside: bool,
    pub n: usize,
    pub rows: &'a [u64],
    /// How a later run tells whether it would derive them again (mesh/layers.rs).
    pub told: Told,
}

/// The relations of a world mesh evaluated, as a question reads them.
pub fn rows<'a>(prog: &'a Program, results: &'a [(usize, u64, Vec<u64>)]) -> Vec<Rows<'a>> {
    prog.rels.iter().enumerate().map(|(i, r)| {
        let (n, sum, ref rows) = results[r.fin.unwrap_or(i)];
        let outside = prog.coned.as_ref().is_some_and(|c| !c[i]);
        let plain = !outside && !prog.unfolded.get(i).is_some_and(|u| *u) && r.lat.is_none() && r.tree.is_none() && !r.open && r.thr.is_none() && !r.name.contains('$') && !r.name.contains('@');
        Rows { name: &r.name, arity: r.arity, plain, outside, n, rows, told: Told { sum, ..prog.sigs.get(i).copied().unwrap_or_default() } }
    }).collect()
}
use crate::rofl_parse::{self, Book};
use crate::session::Answer;
use crate::term::{Heap, TermK};

/// The answer, or None where the question needs what mesh does not say yet: a relation it does not hold as rows (a
/// lattice, a tree's closure, an open answer, one of the kernel's), a set in the question, a
/// question that does not parse as one literal (the session says why). A world its wall cut answers the rows it
/// reached, partial: handed to the session it was copied into its store first, past the wall that had just stopped
/// it (whole vscode: 7.5 -> 11.9 GB in 15 s, then the kernel's kill).
pub fn answer(rels: &[Rows], coned: bool, cut: bool, q: &str) -> Option<Answer> {
    let t0 = std::time::Instant::now();
    if q.contains('{') {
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
            // (a value's number is made from its text, so the rows are told by number, read as text only where kept)
            _ => bound.push((i, super::wn::val_of(&h, *a))),
        }
    }
    let asked: Vec<&Rows> = rels.iter()
        .filter(|r| r.arity == arity && r.name.split_once('[').is_some_and(|(n, b)| n == name && book.as_deref().is_none_or(|k| b.strip_suffix(']') == Some(k))))
        .collect();
    let shrugs = if cut { Vec::new() } else { shrugs(rels, &name, q)? };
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
            if same.iter().any(|&(a, b)| row[a] != row[b]) || bound.iter().any(|(c, v)| row[*c] != *v) {
                continue;
            }
            rows.push(col.iter().map(|&c| text(row[c])).collect());
            keys.push(format!("{}({})", r.name, row.iter().map(|&v| text(v)).collect::<Vec<_>>().join(",")));
        }
    }
    // a value's number is the order the workers met it in, which runs need not share: the answer goes by its text
    let mut by: Vec<(String, Vec<String>)> = keys.into_iter().zip(rows).collect();
    by.sort();
    let (keys, rows) = by.into_iter().unzip();
    Some(Answer { vars, rows, keys, scanned, probed: false, micros: t0.elapsed().as_micros(), shrugs, partial: cut })
}

/// Whether the world holds an unknown: a shrug of anything but its own sealed witnesses.
pub fn unknowns(rels: &[Rows]) -> bool {
    let d = val::dict();
    let sealed = d.atom("$sealed");
    rels.iter().filter(|r| r.name.starts_with("shrug[") && r.arity > 0).any(|r| r.rows.chunks(r.arity).any(|row| d.name_of(row[0]) != Some(sealed)))
}

/// What the world shrugs at in the answer of `q`, a question of `rel`: the shrugs that name the relation, said by a
/// session that holds them alone. A shrug that names another relation, a rule or a cell is no part of this answer:
/// what rests on it is named by a shrug of its own, `inherited`. One of them anywhere sent every question to the
/// session with a copy of the world (eslint/lib: 6.6 -> 14.1 s, 1665 -> 2727 MB).
fn shrugs(rels: &[Rows], rel: &str, q: &str) -> Option<Vec<(Vec<String>, String)>> {
    let d = val::dict();
    let names = |t: u64| {
        let (t, args) = match d.get(t) {
            Some(val::Entry::Func(n, a)) if a.len() == 2 && d.text(n).as_deref() == Some("in") => (a[1], d.get(a[1])),
            e => (t, e),
        };
        match args {
            Some(val::Entry::Func(n, a)) if a.len() == 1 && d.text(n).as_deref() == Some("every") => d.text(a[0]),
            Some(val::Entry::Func(n, _)) => d.text(n),
            _ => d.text(t),
        }
    };
    let of: Vec<&[u64]> = rels.iter().filter(|r| r.name == "shrug[$kernel]" && r.arity == 3).flat_map(|r| r.rows.chunks(3)).filter(|r| names(r[0]).as_deref() == Some(rel)).collect();
    if of.is_empty() {
        return Some(Vec::new());
    }
    crate::session::Session::fresh(0).shrugs_among(&of, q).ok()
}

/// The answer of a question no relation of `prog` can hold, whatever its book: none, the cone or no cone.
pub fn unheld(prog: &Program, q: &str) -> Option<Answer> {
    let name = q.split(['(', '[']).next()?.trim();
    if prog.rel_ix.keys().any(|(n, _)| n.split('[').next() == Some(name)) {
        return None;
    }
    empty(q)
}

/// The answer that holds no row, its variables as `q` names them.
pub fn empty(q: &str) -> Option<Answer> {
    let mut h = Heap::default();
    let cs = rofl_parse::parse(&mut h, &format!("{}.", q.trim().trim_end_matches('.'))).ok()?;
    let mut vars: Vec<String> = Vec::new();
    for a in &cs.first()?.head.args {
        if let TermK::Var(s) = a.kind() {
            let n = h.name(s).to_string();
            if !vars.contains(&n) {
                vars.push(n);
            }
        }
    }
    Some(Answer { vars, rows: Vec::new(), keys: Vec::new(), scanned: 0, probed: false, micros: 0, shrugs: Vec::new(), partial: false })
}

/// Where the world's `site[fixpointplan]` places each value of the answer: its file and line, as the session's
/// `places` says them. Where the plan says the question's relation is answered whole (`whole[fixpointplan](Rel, Book,
/// Span, SpanBook)`, a definition), a node `Span[SpanBook](N, File, Line, Body, End)` names is placed by its lines:
/// `[File, Line, Body, End]`, the signature the lines before `Body`.
pub fn places(rels: &[Rows], a: &Answer, q: &str) -> Vec<(String, Vec<String>)> {
    let d = val::dict();
    let text = |v: u64| match d.get(v) {
        Some(val::Entry::Str(s)) => s,
        _ => {
            let mut s = String::new();
            d.canon(v, &mut s);
            s
        }
    };
    // (a node is an atom, its number made from its text: only the rows of the answer's nodes are read as text)
    // (a node a scanner names by a string, as rs_tree does, is said quoted)
    let quoted = |v: &str| v.strip_prefix('"').and_then(|q| q.strip_suffix('"')).map(str::to_string);
    let want: std::collections::HashMap<u64, &String> = a.rows.iter().flatten().map(|v| (quoted(v).map_or_else(|| d.atom(v), |q| d.str(&q)), v)).collect();
    let rows = |name: &str, arity: usize| rels.iter().find(|r| r.name == name && r.arity == arity).map(|r| r.rows);
    let sites: Vec<String> = rows("site[fixpointplan]", 2).map_or_else(Vec::new, |v| v.chunks(2).map(|r| format!("{}[{}]", text(r[0]), text(r[1]))).collect());
    let mut at: std::collections::HashMap<String, Vec<String>> = Default::default();
    for s in &sites {
        for r in rows(s, 3).into_iter().flat_map(|v| v.chunks(3)) {
            if let Some(v) = want.get(&r[0]) {
                at.entry((*v).clone()).or_insert_with(|| r[1..].iter().map(|&v| text(v)).collect());
            }
        }
    }
    let asked = q.split('(').next().unwrap_or("").trim();
    for w in rows("whole[fixpointplan]", 4).into_iter().flat_map(|v| v.chunks(4)) {
        if format!("{}[{}]", text(w[0]), text(w[1])) != asked {
            continue;
        }
        for r in rows(&format!("{}[{}]", text(w[2]), text(w[3])), 5).into_iter().flat_map(|v| v.chunks(5)) {
            if let Some(v) = want.get(&r[0]) {
                at.insert((*v).clone(), r[1..].iter().map(|&v| text(v)).collect());
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    a.rows.iter().flatten().filter(|v| seen.insert(v.as_str())).filter_map(|v| Some((v.clone(), at.get(v)?.clone()))).collect()
}

/// The rows the questions `qs` name, each whole (every argument, not only the variables), written in the column form
/// of base facts (`rofl_parse::COLUMNS`) that any world reads without the lexer: a volume of conclusions to name beside
/// other files. A value that is no atom, string or integer is written as a fact of text. None names the question the
/// rows do not answer (the session says why).
pub fn volume(rels: &[Rows], qs: &[&str]) -> Result<(String, usize), String> {
    let d = val::dict();
    let text = |v: u64| {
        let mut s = String::new();
        d.canon(v, &mut s);
        s
    };
    let esc = |s: &str| s.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r");
    let mut out = format!("{}\n", rofl_parse::COLUMNS);
    let (mut facts, mut total) = (String::new(), 0);
    let mut seen: std::collections::HashSet<(String, usize)> = Default::default();
    let mut blocks: Vec<(&str, usize, Vec<&[u64]>)> = Vec::new();
    for q in qs {
        let mut h = Heap::default();
        let cs = rofl_parse::parse(&mut h, &format!("{}.", q.trim().trim_end_matches('.'))).map_err(|e| format!("{q}: {}", e))?;
        let [c] = cs.as_slice() else { return Err(format!("{q}: one literal is asked")) };
        let lit = &c.head;
        let name = h.name(lit.rel).to_string();
        let book = match lit.book {
            Book::Bare => None,
            Book::Named(b) => Some(h.name(b).to_string()),
            Book::Var(_) => return Err(format!("{q}: a book that is a variable")),
        };
        let arity = lit.args.len();
        let (mut vars, mut same, mut bound): (Vec<(String, usize)>, Vec<(usize, usize)>, Vec<(usize, String)>) = (Vec::new(), Vec::new(), Vec::new());
        for (i, a) in lit.args.iter().enumerate() {
            match a.kind() {
                TermK::Var(s) => {
                    let n = h.name(s).to_string();
                    match vars.iter().find(|v| v.0 == n && n != "_") {
                        Some(&(_, j)) => same.push((j, i)),
                        None => vars.push((n, i)),
                    }
                }
                _ => bound.push((i, h.canon(*a))),
            }
        }
        for r in rels.iter().filter(|r| r.arity == arity && r.name.split_once('[').is_some_and(|(n, b)| n == name && book.as_deref().is_none_or(|k| b.strip_suffix(']') == Some(k)))) {
            if !r.plain {
                return Err(format!("{q}: {} holds no rows as they stand (a lattice, a closure, an open answer or the kernel's)", r.name));
            }
            if !seen.insert((r.name.to_string(), arity)) && bound.is_empty() && same.is_empty() {
                continue;
            }
            let rows: Vec<&[u64]> = if arity == 0 { (0..r.n.min(1)).map(|_| &[][..]).collect() } else {
                r.rows.chunks(arity).filter(|row| same.iter().all(|&(a, b)| row[a] == row[b]) && bound.iter().all(|(c, t)| text(row[*c]) == *t)).collect()
            };
            blocks.push((r.name, arity, rows));
        }
    }
    // the rows that place each value exported (`site[fixpointplan](R, B)`: `R[B](N, File, Line)`), and the site
    // itself, so that the world that reads the volume says where each answer is
    let find = |name: &str, arity: usize| rels.iter().find(|r| r.name == name && r.arity == arity && r.plain);
    if let Some(site) = find("site[fixpointplan]", 2) {
        let named: crate::mesh::HashSet<u64> = blocks.iter().flat_map(|b| b.2.iter().flat_map(|r| r.iter().copied())).collect();
        let sites: Vec<&[u64]> = site.rows.chunks(2).collect();
        let placing: Vec<(&str, Vec<&[u64]>)> = sites.iter().filter_map(|r| {
            let p = find(&format!("{}[{}]", text(r[0]), text(r[1])), 3)?;
            Some((p.name, p.rows.chunks(3).filter(|x| named.contains(&x[0])).collect::<Vec<_>>()))
        }).filter(|(_, rows)| !rows.is_empty()).collect();
        if !placing.is_empty() {
            blocks.push((site.name, 2, sites));
            for (name, rows) in placing {
                blocks.push((name, 3, rows));
            }
        }
    }
    for (name, arity, rows) in blocks {
        let (rel, bk) = name.split_once('[').map(|(n, b)| (n, b.trim_end_matches(']'))).unwrap_or((name, "main"));
        // the rows whose values are all atoms, strings or integers go in columns, the rest as text; each value
        // looked up once: its number in the table, or None where it is written as text
        let (mut table, mut terms): (crate::mesh::HashMap<u64, Option<usize>>, String) = (Default::default(), String::new());
        let mut size = 0;
        let mut cols: Vec<&[u64]> = Vec::new();
        for row in rows {
            let mut simple = arity > 0;
            for &v in row {
                let k = *table.entry(v).or_insert_with(|| {
                    let term = match (val::as_int(v), d.get(v)) {
                        (Some(i), _) => format!("i {i}\n"),
                        (_, Some(val::Entry::Atom(a))) if !a.contains(['\n', '\r']) => format!("a {a}\n"),
                        (_, Some(val::Entry::Str(s))) => format!("s {}\n", esc(&s)),
                        _ => return None,
                    };
                    terms.push_str(&term);
                    size += 1;
                    Some(size - 1)
                });
                simple &= k.is_some();
            }
            if simple {
                cols.push(row);
            } else {
                let args: Vec<String> = row.iter().map(|&v| text(v)).collect();
                facts.push_str(&if args.is_empty() { format!("{rel}[{bk}]().\n") } else { format!("{rel}[{bk}]({}).\n", args.join(", ")) });
                total += 1;
            }
        }
        total += cols.len();
        if cols.is_empty() {
            continue;
        }
        out.push_str(&format!("T {size}\n{terms}R {rel} {} {arity} {}\n", if bk == "main" { "-" } else { bk }, cols.len()));
        for j in 0..arity {
            for (k, row) in cols.iter().enumerate() {
                if k > 0 { out.push(' '); }
                radix36(table[&row[j]].unwrap_or_default(), &mut out);
            }
            out.push('\n');
        }
    }
    out.push_str(&facts);
    Ok((out, total))
}

fn radix36(mut n: usize, out: &mut String) {
    let mut s = [0u8; 16];
    let mut i = s.len();
    loop {
        i -= 1;
        s[i] = std::char::from_digit((n % 36) as u32, 36).unwrap() as u8;
        n /= 36;
        if n == 0 { break; }
    }
    out.push_str(std::str::from_utf8(&s[i..]).unwrap());
}
