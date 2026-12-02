//! THE SHRUG ROWS, `shrug(Target, Reason, Meta)` in `[$kernel]`, as the current engine writes them after an
//! evaluation (shrug.rofl declares the reasons): each hole target with its cause's reason; each tuple a hole left
//! out, `inherited` from the holes it rests on; each atom the alternating fixpoint left undefined, a `paradox` over
//! the relations of its negative cycle; an `unknown` row a book wrote itself, `given`.
use crate::plan::{Program, RRule, RB};
use crate::val::{self, Val};
use std::collections::{BTreeMap, BTreeSet, HashSet};

fn shown(v: Val) -> String {
    let mut s = String::new();
    val::dict().show(v, &mut s);
    s
}

fn list(vs: &[Val]) -> Val {
    let d = val::dict();
    vs.iter().rev().fold(d.atom("$nil"), |t, v| d.func(d.atom("$cons"), &[*v, t]))
}

fn sorted(mut vs: Vec<Val>) -> Vec<Val> {
    vs.sort_by_cached_key(|v| shown(*v));
    vs.dedup();
    vs
}

/// An atom of `rel` in its book: itself in main, `in(Book, Atom)` in another.
fn target(rel: &str, row: &[Val]) -> Val {
    let d = val::dict();
    let (name, book) = rel.split_once('[').map(|(n, b)| (n, b.trim_end_matches(']'))).unwrap_or((rel, "main"));
    let atom = if row.is_empty() { d.atom(name) } else { d.func(d.atom(name), row) };
    in_book(book, atom)
}

fn in_book(book: &str, atom: Val) -> Val {
    let d = val::dict();
    if book == "main" {
        atom
    } else {
        d.func(d.atom("in"), &[d.atom(book), atom])
    }
}

fn plain(rel: &str) -> String {
    rel.replacen("$wfs[", "[", 1)
}

/// The relations on a negative cycle each relation rests on: a component of the rules' graph with a negation or an
/// aggregate read inside it, reached from the relation.
fn negative_cycles(rules: &[RRule]) -> BTreeMap<String, BTreeSet<String>> {
    let mut edges: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
    fn reads(body: &[RB], out: &mut Vec<(String, bool)>, neg: bool) {
        for b in body {
            match b {
                RB::Pos(l) => out.push((plain(&l.rel), neg)),
                RB::Neg(l) => out.push((plain(&l.rel), true)),
                RB::Agg(a) => reads(&a.body, out, true),
                RB::Op(..) => {}
            }
        }
    }
    for r in rules {
        let e = edges.entry(plain(&r.head.rel)).or_default();
        reads(&r.body, e, false);
    }
    let reach = |from: &str| -> BTreeSet<String> {
        let mut seen = BTreeSet::from([from.to_string()]);
        let mut todo = vec![from.to_string()];
        while let Some(x) = todo.pop() {
            for (y, _) in edges.get(&x).into_iter().flatten() {
                if seen.insert(y.clone()) {
                    todo.push(y.clone());
                }
            }
        }
        seen
    };
    let all: BTreeMap<String, BTreeSet<String>> = edges.keys().map(|k| (k.clone(), reach(k))).collect();
    let same = |a: &str, b: &str| all.get(a).is_some_and(|x| x.contains(b)) && all.get(b).is_some_and(|x| x.contains(a));
    let on_neg: BTreeSet<String> = edges.iter().flat_map(|(h, es)| es.iter().filter(|(b, n)| *n && same(h, b)).flat_map(|(b, _)| [h.clone(), b.clone()]).collect::<Vec<_>>()).collect();
    // every relation of a component that holds a negative edge
    let on_neg: BTreeSet<String> = all.keys().filter(|k| on_neg.iter().any(|n| same(k, n))).cloned().collect();
    all.into_iter().map(|(k, r)| (k, r.into_iter().filter(|x| on_neg.contains(x)).collect())).collect()
}

pub fn rows(prog: &Program, rules: &[RRule], results: &[(usize, u64, Vec<u64>)], unk: &[(usize, Vec<u64>)], undefined: &HashSet<(String, u64)>, stated: &HashSet<(String, u64)>) -> Vec<Val> {
    let d = val::dict();
    let mut out: Vec<[Val; 3]> = Vec::new();
    let inherited = d.atom("inherited");
    // the holes: the roots are those of a reason of their own
    let mut holes: Vec<(Val, String)> = Vec::new();
    if let Some(h) = prog.hole {
        for r in results[h].2.chunks(2) {
            if let Some(c) = d.text(r[1]) {
                holes.push((r[0], c));
            }
        }
    }
    // a rule's fault into a lattice is its cell's: the cell is the root
    let is = |t: Val, f: &str| matches!(d.get(t), Some(val::Entry::Func(n, _)) if d.text(n).as_deref() == Some(f));
    let cell_causes: HashSet<&str> = holes.iter().filter(|(t, _)| is(*t, "$lattice") || is(*t, "$cell")).map(|(_, c)| c.as_str()).collect();
    let roots = sorted(holes.iter().filter(|(t, c)| rofl::shrug::reason_of(c) != Some("inherited") && !(is(*t, "$rule") && cell_causes.contains(c.as_str()))).map(|(t, _)| t).copied().collect());
    let from = d.func(d.atom("from"), &[list(&roots)]);
    for (t, c) in &holes {
        let Some(reason) = rofl::shrug::reason_of(c) else { continue };
        let meta = match reason {
            "inherited" => from,
            "budget" => d.func(d.atom("spent"), &[d.atom("steps"), val::int(prog.budget as i64 + 1), val::int(prog.budget as i64)]),
            "divergence" => d.func(d.atom("cycle"), &[list(&[*t])]),
            _ => d.atom(c),
        };
        out.push([*t, d.atom(reason), meta]);
    }
    // the undefined atoms, and the unknowns a book wrote itself
    let mut decided: HashSet<Val> = HashSet::new();
    let cycles = negative_cycles(rules);
    let mut unknown_rows: Vec<[Val; 3]> = Vec::new();
    for (i, r) in prog.rels.iter().enumerate().filter(|(_, r)| r.name.starts_with("unknown[") && r.arity == 1) {
        let book = r.name.trim_start_matches("unknown[").trim_end_matches(']');
        for v in results[i].2.iter() {
            let t = in_book(book, *v);
            let row = if undefined.contains(&(r.name.clone(), *v)) {
                // the relations of the negative cycles the atom's relation rests on
                let rel = match d.get(*v) {
                    Some(val::Entry::Func(n, _)) => d.text(n).unwrap_or_default(),
                    _ => d.text(*v).unwrap_or_default(),
                };
                let names: Vec<Val> = cycles.get(&format!("{rel}[{book}]")).into_iter().flatten().map(|x| d.atom(x.split('[').next().unwrap_or(x))).collect();
                [t, d.atom("paradox"), d.func(d.atom("cycle"), &[list(&sorted(names))])]
            } else {
                [t, d.atom("given"), d.atom(if stated.contains(&(r.name.clone(), *v)) { "stated" } else { "concluded" })]
            };
            decided.insert(t);
            unknown_rows.push(row);
        }
    }
    // what a hole left out
    let mut tuples: Vec<Val> = Vec::new();
    for (rel, rows) in unk {
        let r = &prog.rels[*rel];
        if r.name.starts_with('$') || r.name.contains("[$") || r.name.contains("$wfs[") {
            continue;
        }
        if r.arity == 0 {
            tuples.push(target(&r.name, &[]));
        } else {
            tuples.extend(rows.chunks(r.arity).map(|row| target(&r.name, row)));
        }
    }
    // a lattice's cell left unknown is withdrawn
    let held: HashSet<Val> = holes.iter().map(|(t, _)| *t).collect();
    let mut cells: Vec<Val> = Vec::new();
    for (rel, rows) in unk {
        let r = &prog.rels[*rel];
        if let (Some(_), Some(k), true) = (&r.lat, r.own, r.arity > 0) {
            cells.extend(rows.chunks(r.arity).filter(|row| !row[..k].contains(&crate::eval::unk())).map(|row| crate::eval::lattice_term(&r.name, &row[..k])).filter(|c| !held.contains(c)));
        }
    }
    for c in sorted(cells) {
        out.push([c, inherited, from]);
    }
    for t in sorted(tuples).into_iter().filter(|t| !decided.contains(t)) {
        out.push([t, inherited, from]);
    }
    out.extend(unknown_rows);
    let mut seen = HashSet::new();
    out.into_iter().filter(|r| seen.insert(*r)).flatten().collect()
}
