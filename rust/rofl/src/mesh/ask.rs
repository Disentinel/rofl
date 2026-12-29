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
    /// Whether its rows are the settled values of a lattice, one a cell: what a volume of it writes.
    pub settled: bool,
    /// Whether a cone left it out, or left out rows of it no rule of the cone reads: its rows are not the world's.
    pub outside: bool,
    /// Where a cone left out rows of it, what its readers match (`Program::read_by`); else 0.
    pub read_by: u64,
    pub n: usize,
    pub rows: &'a [u64],
    /// How a later run tells whether it would derive them again (mesh/layers.rs).
    pub told: Told,
}

/// The relations of a world mesh evaluated, as a question reads them.
pub fn rows<'a>(prog: &'a Program, results: &'a [super::store::Gathered]) -> Vec<Rows<'a>> {
    prog.rels.iter().enumerate().map(|(i, r)| {
        let (n, sum, ref rows) = results[r.fin.unwrap_or(i)];
        let outside = prog.coned.as_ref().is_some_and(|c| !c[i]) || prog.short.get(i).is_some_and(|s| *s);
        // (a closure walked over its tree holds its rows only where the walk wrote them out)
        let plain = !outside && r.lat.is_none() && (r.tree.is_none() || rows.len() == n * r.arity) && !r.open && r.thr.is_none() && !r.name.contains('$') && !r.name.contains('@') && !prog.called.contains(r.name.split('[').next().unwrap_or(&r.name));
        let settled = !outside && r.lat.is_some() && rows.len() == n * r.arity && !r.name.contains(['$', '@']);
        let read_by = if prog.short.get(i).is_some_and(|s| *s) { prog.read_by[i] } else { 0 };
        Rows { name: &r.name, arity: r.arity, plain, settled, outside, read_by, n, rows, told: Told { sum, ..prog.sigs.get(i).copied().unwrap_or_default() } }
    }).chain(unheld_calls(prog).map(|name| Rows { name, arity: 0, plain: false, settled: false, outside: prog.coned.is_some(), read_by: 0, n: 0, rows: &[], told: Told::default() })).collect()
}

/// Question `q` answered of a world held in its workers' sets, and where the values of the answer are placed. `held` those
/// rows of a relation whose first value is among some, or all of them, and how many: its relation's are read in every
/// book, and the shrugs; of where the world places a value the rows of the answer's values alone.
pub fn of_sets(prog: &Program, q: &str, held: impl Fn(usize, Option<&Wanted>) -> (usize, Vec<u64>), answer: impl FnOnce(&[Rows]) -> Option<Answer>) -> Option<super::Told> {
    let rel = q.split('(').next().unwrap_or("").trim();
    let mut results: Vec<super::store::Gathered> = vec![Default::default(); prog.rels.len()];
    let fill = |results: &mut Vec<super::store::Gathered>, of: Option<&Wanted>, pick: &dyn Fn(&str) -> bool| {
        for (i, r) in prog.rels.iter().enumerate().filter(|(_, r)| pick(&r.name)) {
            let (n, rows) = held(r.fin.unwrap_or(i), of);
            results[r.fin.unwrap_or(i)] = (n, 0, rows.into());
        }
    };
    fill(&mut results, None, &|n| n == rel || n.split('[').next() == Some(rel) || n == "shrug[$kernel]" || n == "site[fixpointplan]" || n == "whole[fixpointplan]");
    let a = answer(&rows(prog, &results))?;
    let want = wanted(&a);
    if want.is_empty() {
        return Some((q.to_string(), a, Vec::new()));
    }
    // (the relations its sites name)
    let d = val::dict();
    let sites: std::collections::BTreeSet<String> = prog.rels.iter().enumerate().filter(|(_, r)| (r.name == "site[fixpointplan]" && r.arity == 2) || (r.name == "whole[fixpointplan]" && r.arity == 4)).flat_map(|(i, r)| results[r.fin.unwrap_or(i)].2.chunks(r.arity).map(|r| {
        let r = &r[r.len() - 2..];
        let mut s = String::new();
        d.canon(r[0], &mut s);
        s.push('[');
        d.canon(r[1], &mut s);
        s.push(']');
        s
    }).collect::<Vec<_>>()).collect();
    fill(&mut results, Some(&want), &|n| sites.contains(n) && n != rel);
    let at = places(&rows(prog, &results), &a, q);
    drop(want);
    Some((q.to_string(), a, at))
}

/// The values of an answer by their number, each with its text there.
pub type Wanted<'a> = crate::mesh::HashMap<u64, &'a String>;

// (a node is an atom, its number made from its text; one a scanner names by a string, as rs_tree does, is said quoted)
fn wanted(a: &Answer) -> Wanted<'_> {
    let d = val::dict();
    let quoted = |v: &str| v.strip_prefix('"').and_then(|q| q.strip_suffix('"')).map(str::to_string);
    a.rows.iter().flatten().map(|v| (quoted(v).map_or_else(|| d.atom(v), |q| d.str(&q)), v)).collect()
}

/// The rows the workers' `sets` hold of relation `r`, of those of some first value where `of` says which, and how many.
pub fn held_in(sets: &[Vec<super::store::Set>], r: usize, open: bool, of: Option<&Wanted>) -> (usize, Vec<u64>) {
    let w = sets.first().map_or(0, |s| s[r].w);
    if w == 0 {
        return (sets.iter().any(|sh| sh[r].n > sh[r].dead_n) as usize, Vec::new());
    }
    let any = super::eval::any();
    let rows = super::image::threads(sets.len(), |i| {
        let mut out = Vec::new();
        sets[i][r].held().filter(|row| (open || !row.contains(&any)) && of.is_none_or(|w| w.contains_key(&row[0]))).for_each(|row| out.extend_from_slice(row));
        out
    }).concat();
    (rows.len() / w, rows)
}

/// The relations answered at a call that the program has no relation of, as no rule calls them: by name, no book said;
/// and `rel/book` for a book the asks left out, which a question of every book of `rel` can not be answered without.
pub fn unheld_calls(prog: &Program) -> impl Iterator<Item = &str> {
    prog.called.iter().filter(|c| !prog.rels.iter().any(|r| r.name.split('[').next() == Some(c))).chain(prog.left_out.iter().filter(|n| n.contains('/'))).map(String::as_str)
}
use crate::rofl_parse::{self, Book};
use crate::session::Answer;
use super::wn::{fits, pat, Pat};
use crate::term::{Heap, Sym, Term};

/// The rows one thread tells the text of at a time, where a relation has more.
const PART: usize = 1 << 12;

/// The answer, or None where the question needs what mesh does not say yet: a relation it does not hold as rows (a
/// lattice, an open answer, one of the kernel's), a set in the question, a question that does not parse as one literal (the session says why). A world its wall cut answers the rows it
/// reached, partial: handed to the session it was copied into its store first, past the wall that had just stopped
/// it (whole vscode: 7.5 -> 11.9 GB in 15 s, then the kernel's kill).
pub fn answer(rels: &[Rows], coned: bool, cut: bool, q: &str) -> Option<Answer> {
    let t0 = std::time::Instant::now();
    // (a set is one value however it is written, and one written with a variable is refused: the session knows both)
    if q.contains('{') || q.contains("set(") {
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
    let (syms, pats) = asked_of(&h, &lit.args);
    let vars: Vec<String> = syms.iter().map(|s| h.name(*s).to_string()).collect();
    let asked: Vec<&Rows> = rels.iter()
        .filter(|r| r.arity == arity && r.name.split_once('[').is_some_and(|(n, b)| n == name && book.as_deref().is_none_or(|k| b.strip_suffix(']') == Some(k))))
        .collect();
    // (a relation the world does not know holds nothing, but under a cone it may be one the cone left out)
    let part = |r: &Rows| book.is_none() && r.name.split_once('/').is_some_and(|(n, _)| n == name);
    if (asked.is_empty() && coned) || rels.iter().any(part) || asked.iter().any(|r| !r.plain) || rels.iter().any(|r| !r.plain && r.name == name) {
        return None;
    }
    let d = val::dict();
    let text = |v: u64| {
        let mut s = String::new();
        d.canon(v, &mut s);
        s
    };
    let (mut by, mut scanned): (Vec<(String, Vec<String>)>, usize) = (Vec::new(), 0);
    for r in asked {
        if arity == 0 {
            scanned += r.n.min(1);
            by.extend((r.n > 0).then(|| (format!("{}()", r.name), Vec::new())));
            continue;
        }
        scanned += r.rows.len() / arity;
        let told = |rows: &[u64]| {
            let mut told: Vec<(String, Vec<String>)> = rows.chunks(arity).filter_map(|row| {
                let mut bound = Vec::with_capacity(syms.len());
                if !pats.iter().zip(row).all(|(p, v)| fits(p, *v, &mut bound)) {
                    return None;
                }
                let key = format!("{}({})", r.name, row.iter().map(|&v| text(v)).collect::<Vec<_>>().join(","));
                Some((key, syms.iter().filter_map(|s| bound.iter().find(|b| b.0 == *s)).map(|b| text(b.1)).collect()))
            }).collect();
            told.sort();
            told
        };
        let parts: Vec<&[u64]> = r.rows.chunks(PART * arity).collect();
        match parts.as_slice() {
            [one] => by.extend(told(one)),
            _ => by.extend(super::image::threads(parts.len(), |i| told(parts[i])).into_iter().flatten()),
        }
    }
    // a value's number is the order the workers met it in, which runs need not share: the answer goes by its text
    by.sort();
    let (keys, rows) = by.into_iter().unzip();
    // (what the wall left out is said by the partial answer)
    let named: Vec<(String, crate::term::Sym)> = vars.iter().cloned().zip(syms.iter().copied()).collect();
    let shrugs = rels.iter().filter(|r| !cut && r.name == "shrug[$kernel]" && r.arity == 3).flat_map(|r| super::why::shrugs_asked(r.rows, &h, (&name, book.as_deref(), &lit.args), &named)).collect();
    Some(Answer { vars, rows, keys, scanned, probed: false, micros: t0.elapsed().as_micros(), shrugs, partial: cut, short: None })
}

/// Whether the world holds an unknown: a shrug of anything but its own sealed witnesses.
pub fn unknowns(rels: &[Rows]) -> bool {
    let d = val::dict();
    let sealed = d.atom("$sealed");
    rels.iter().filter(|r| r.name.starts_with("shrug[") && r.arity > 0).any(|r| r.rows.chunks(r.arity).any(|row| d.name_of(row[0]) != Some(sealed)))
}

/// The variables of a question in order of first appearance, and each of its arguments as a row's value is fitted to it.
fn asked_of(h: &Heap, args: &[Term]) -> (Vec<Sym>, Vec<Pat>) {
    let mut syms = Vec::new();
    args.iter().for_each(|a| h.vars_of(*a, &mut syms));
    // (a value's number is made from its text, so the rows are told by number, read as text only where kept)
    (syms, args.iter().map(|a| pat(h, *a)).collect())
}

/// The answer of a question no relation of `prog` can hold, whatever its book: none, the cone or no cone.
pub fn unheld(prog: &Program, q: &str) -> Option<Answer> {
    let name = q.split(['(', '[']).next()?.trim();
    if prog.called.contains(name) || prog.rel_ix.keys().any(|(n, _)| n.split('[').next() == Some(name)) {
        return None;
    }
    empty(q)
}

/// The answer that holds no row, its variables as `q` names them.
pub fn empty(q: &str) -> Option<Answer> {
    let mut h = Heap::default();
    let cs = rofl_parse::parse(&mut h, &format!("{}.", q.trim().trim_end_matches('.'))).ok()?;
    let vars = asked_of(&h, &cs.first()?.head.args).0.iter().map(|s| h.name(*s).to_string()).collect();
    Some(Answer { vars, rows: Vec::new(), keys: Vec::new(), scanned: 0, probed: false, micros: 0, shrugs: Vec::new(), partial: false, short: None })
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
    let rows = |name: &str, arity: usize| rels.iter().find(|r| r.name == name && r.arity == arity).map(|r| r.rows);
    if rows("site[fixpointplan]", 2).is_none_or(<[u64]>::is_empty) && rows("whole[fixpointplan]", 4).is_none_or(<[u64]>::is_empty) {
        return Vec::new();
    }
    // (only the rows of the answer's nodes are read as text)
    let want = wanted(a);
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
/// rows do not answer (the session says why). And what the questions left unknown, each said in a line: no row of it.
pub fn volume(rels: &[Rows], qs: &[&str]) -> Result<(String, usize, Vec<String>), String> {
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
    let mut unknown = Vec::new();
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
        let (syms, pats) = asked_of(&h, &lit.args);
        let named: Vec<(String, crate::term::Sym)> = syms.iter().map(|s| (h.name(*s).to_string(), *s)).collect();
        for r in rels.iter().filter(|r| r.name == "shrug[$kernel]" && r.arity == 3) {
            unknown.extend(super::why::shrugs_asked(r.rows, &h, (&name, book.as_deref(), &lit.args), &named).into_iter().map(|x| x.1));
        }
        let whole = syms.len() == arity && pats.iter().all(|p| matches!(p, Pat::Var(_)));
        for r in rels.iter().filter(|r| r.arity == arity && r.name.split_once('[').is_some_and(|(n, b)| n == name && book.as_deref().is_none_or(|k| b.strip_suffix(']') == Some(k)))) {
            if !(r.plain || r.settled) {
                return Err(format!("{q}: {} holds no rows as they stand (a closure, an open answer or the kernel's)", r.name));
            }
            if !seen.insert((r.name.to_string(), arity)) && whole {
                continue;
            }
            let rows: Vec<&[u64]> = if arity == 0 { (0..r.n.min(1)).map(|_| &[][..]).collect() } else {
                r.rows.chunks(arity).filter(|row| {
                    let mut bound = Vec::with_capacity(syms.len());
                    pats.iter().zip(*row).all(|(p, v)| fits(p, *v, &mut bound))
                }).collect()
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
        let (rel, bk) = val::book_of(name);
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
    unknown.sort();
    unknown.dedup();
    Ok((out, total, unknown))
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
