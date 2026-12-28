//! THE SHRUG ROWS, `shrug(Target, Reason, Meta)` in `[$kernel]`, as the current engine writes them after an
//! evaluation (shrug.rofl declares the reasons): each hole target with its cause's reason; each tuple a hole left
//! out, `inherited` from the holes it rests on; each atom the alternating fixpoint left undefined, a `paradox` over
//! the relations of its negative cycle; an `unknown` row a book wrote itself, `given`.
use crate::mesh::plan::{Program, RRule, RB};
use crate::mesh::val::{self, Val};
use std::collections::BTreeSet;
use crate::mesh::HashSet;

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
    crate::mesh::text_order::sort(&mut vs);
    vs.dedup();
    vs
}

/// A tuple as a shrug names it: a lattice's closed values are the lattice's.
pub fn node(prog: &Program, rel: usize, row: &[Val]) -> Val {
    let r = prog.rels.iter().find(|x| x.fin == Some(rel)).unwrap_or(&prog.rels[rel]);
    target(&r.name, row)
}

/// An atom of `rel` in its book: itself in main, `in(Book, Atom)` in another.
pub fn target(rel: &str, row: &[Val]) -> Val {
    let d = val::dict();
    let (name, book) = val::book_of(rel);
    let atom = if row.is_empty() { d.atom(name) } else { d.func(d.atom(name), row) };
    in_book(book, atom)
}

/// What a hole names by `row`: a tuple of `rel`, or the cell of a lattice where `row` is its key.
fn atom_or_cell(prog: &Program, rel: &str, row: &[Val]) -> Val {
    let cell = prog.rels.iter().any(|r| r.name == rel && r.lat.is_some() && r.own == Some(row.len()));
    if cell { crate::mesh::eval::lattice_term(rel, row) } else { target(rel, row) }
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
/// aggregate read inside it, reached from the relation. The components are found once (Tarjan); a relation's are
/// walked when it is asked.
struct NegCycles {
    ids: crate::mesh::HashMap<String, usize>,
    names: Vec<String>,
    edges: Vec<Vec<usize>>,
    /// each relation's component, and whether that component holds a negative edge
    comp: Vec<usize>,
    neg: Vec<bool>,
}

impl NegCycles {
    fn new(rules: &[RRule]) -> NegCycles {
        let mut g = NegCycles { ids: Default::default(), names: Vec::new(), edges: Vec::new(), comp: Vec::new(), neg: Vec::new() };
        let mut negs: Vec<(usize, usize)> = Vec::new();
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
            let h = g.id(plain(&r.head.rel));
            let mut out = Vec::new();
            reads(&r.body, &mut out, false);
            for (b, n) in out {
                let b = g.id(b);
                g.edges[h].push(b);
                if n {
                    negs.push((h, b));
                }
            }
        }
        g.comp = tarjan(&g.edges);
        g.neg = vec![false; g.comp.iter().max().map_or(0, |m| m + 1)];
        for (h, b) in negs {
            if g.comp[h] == g.comp[b] {
                g.neg[g.comp[h]] = true;
            }
        }
        g
    }

    fn id(&mut self, name: String) -> usize {
        if let Some(&i) = self.ids.get(&name) {
            return i;
        }
        self.ids.insert(name.clone(), self.names.len());
        self.names.push(name);
        self.edges.push(Vec::new());
        self.names.len() - 1
    }

    /// The relations of the negative components `rel` reaches, by name.
    fn of(&self, rel: &str) -> BTreeSet<String> {
        let Some(&from) = self.ids.get(rel) else { return BTreeSet::new() };
        if self.edges[from].is_empty() {
            return BTreeSet::new();
        }
        let mut seen = vec![false; self.names.len()];
        seen[from] = true;
        let mut todo = vec![from];
        let mut out = BTreeSet::new();
        while let Some(x) = todo.pop() {
            if self.neg[self.comp[x]] {
                out.insert(self.names[x].clone());
            }
            for &y in &self.edges[x] {
                if !seen[y] {
                    seen[y] = true;
                    todo.push(y);
                }
            }
        }
        out
    }
}

/// Each node's strongly connected component, by Tarjan's walk kept on a stack of its own.
fn tarjan(edges: &[Vec<usize>]) -> Vec<usize> {
    const NONE: usize = usize::MAX;
    let n = edges.len();
    let (mut index, mut low, mut comp) = (vec![NONE; n], vec![0; n], vec![NONE; n]);
    let (mut on, mut stack, mut next, mut comps) = (vec![false; n], Vec::new(), 0, 0);
    for root in 0..n {
        if index[root] != NONE {
            continue;
        }
        let mut walk: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on[root] = true;
        while let Some(&mut (v, ref mut i)) = walk.last_mut() {
            if let Some(&w) = edges[v].get(*i) {
                *i += 1;
                if index[w] == NONE {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on[w] = true;
                    walk.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            walk.pop();
            if let Some(&(u, _)) = walk.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                while let Some(w) = stack.pop() {
                    on[w] = false;
                    comp[w] = comps;
                    if w == v {
                        break;
                    }
                }
                comps += 1;
            }
        }
    }
    comp
}

/// An atom as the alternating fixpoint read it by the assumption (`p$wfs`), by its own name.
fn unwfs(x: Val) -> Option<Val> {
    let d = val::dict();
    match d.get(x) {
        Some(val::Entry::Func(n, a)) => Some(d.func(d.atom(d.text(n)?.strip_suffix("$wfs")?), &a)),
        Some(val::Entry::Atom(t)) => Some(d.atom(t.strip_suffix("$wfs")?)),
        _ => None,
    }
}

/// The atoms the alternating fixpoint left undefined, by the books' `unknown` rows.
pub fn undefined_atoms(undefined: &HashSet<(String, u64)>) -> HashSet<Val> {
    undefined.iter().map(|(book, v)| in_book(val::book_of(book).1, *v)).collect()
}

/// An atom the alternating fixpoint left undefined, by its own name or as the assumption read it.
pub fn undecided(prog: &Program, x: Val) -> bool {
    prog.undefined.contains(&x) || unwfs(x).is_some_and(|a| prog.undefined.contains(&a))
}

/// Those of `ats` that rest on a hole: what rests on undefined atoms alone is undecided, and nothing was left out.
pub fn on_a_hole(prog: &Program, ats: HashSet<Val>) -> HashSet<Val> {
    if prog.undefined.is_empty() {
        return ats;
    }
    let mut by: crate::mesh::HashMap<Val, Vec<Val>> = Default::default();
    for (a, b) in prog.edges.lock().unwrap().iter().filter(|(a, b)| a != b) {
        by.entry(*a).or_default().push(*b);
    }
    ats.into_iter().filter(|at| {
        let (mut seen, mut todo) = (HashSet::from_iter([*at]), vec![*at]);
        while let Some(x) = todo.pop() {
            if undecided(prog, x) {
                continue;
            }
            let Some(next) = by.get(&x) else { return true };
            todo.extend(next.iter().copied().filter(|y| seen.insert(*y)));
        }
        false
    }).collect()
}

/// The holes of the ticks before this one: no shrug of this tick roots in them, but in what is sealed, which stays so.
pub static PAST_HOLES: crate::mesh::Slot<HashSet<(Val, Val)>> = crate::mesh::Slot::new();

pub fn rows(prog: &Program, rules: &[RRule], results: &[super::store::Gathered], unk: &[(usize, Vec<u64>)], undefined: &HashSet<(String, u64)>, stated: &HashSet<(String, u64)>) -> Vec<Val> {
    let d = val::dict();
    let mut out: Vec<[Val; 3]> = Vec::new();
    let inherited = d.atom("inherited");
    // the holes: the roots are those of a reason of their own
    let mut holes: Vec<(Val, String)> = Vec::new();
    if let Some(h) = prog.hole {
        for r in results[h].2.chunks(2) {
            if PAST_HOLES.get().is_some_and(|p| p.contains(&(r[0], r[1]))) && !prog.holed_now.lock().unwrap().contains(&(r[0], r[1])) && d.text(r[1]).and_then(|c| crate::shrug::reason_of(&c)) != Some("federation") {
                continue;
            }
            if let Some(c) = d.text(r[1]) {
                holes.push((r[0], c));
            }
        }
    }
    // a rule's fault into a lattice is its cell's: the cell is the root
    let is = |t: Val, f: &str| matches!(d.get(t), Some(val::Entry::Func(n, _)) if d.text(n).as_deref() == Some(f));
    // a lattice's cell that faulted says its fault alone (one_reason)
    let faulted: HashSet<Val> = holes.iter().filter(|(t, c)| is(*t, "$lattice") && crate::shrug::reason_of(c) == Some("fault")).map(|(t, _)| *t).collect();
    holes.retain(|(t, c)| !faulted.contains(t) || crate::shrug::reason_of(c) == Some("fault"));
    let mut by: crate::mesh::HashMap<Val, Vec<Val>> = Default::default();
    for (a, b) in prog.edges.lock().unwrap().iter() {
        if a != b {
            by.entry(*a).or_default().push(*b);
        }
    }
    let cause: HashSet<(Val, &str)> = holes.iter().map(|(t, c)| (*t, c.as_str())).collect();
    let onto_cell = |t: Val, c: &str| is(t, "$rule") && by.get(&t).is_some_and(|n| n.iter().any(|x| (is(*x, "$lattice") || is(*x, "$cell")) && cause.contains(&(*x, c))));
    // a hole a tick before left on what it staged here: its root is in that tick, and what it left unknown here rests on it
    let staged = |t: Val| -> Option<(i64, Val)> {
        let Some(val::Entry::Func(n, a)) = d.get(t) else { return None };
        if d.text(n).as_deref() != Some("$next") || a.len() != 4 || by.contains_key(&t) {
            return None;
        }
        let rel = format!("{}[{}]", d.text(a[0])?, d.text(a[1])?);
        Some((val::as_int(a[2])?, atom_or_cell(prog, &rel, &crate::mesh::label::unlist(a[3]))))
    };
    let staged_of: crate::mesh::HashMap<Val, Val> = holes.iter().filter_map(|(t, _)| staged(*t).map(|(_, x)| (x, *t))).collect();
    let roots = sorted(holes.iter().filter(|(t, c)| (crate::shrug::reason_of(c) != Some("inherited") || staged(*t).is_some()) && !onto_cell(*t, c)).map(|(t, _)| t).copied().collect());
    let from_all = d.func(d.atom("from"), &[list(&roots)]);
    let internal = |x: Val| -> Option<String> {
        let Some(val::Entry::Func(n, _)) = d.get(x) else { return None };
        let t = d.text(n)?;
        (t.contains('$') && !t.starts_with("$rule") && !t.starts_with("$cell") && !t.starts_with("$lattice") && !t.starts_with("$sealed")).then_some(t)
    };
    // the roots that are faults of the rules a relation rests on, through every rule that concludes it
    let rests_on = |name: &str| -> Vec<Val> {
        use crate::mesh::plan::B;
        let of = |name: &str| -> HashSet<usize> { prog.rels.iter().enumerate().filter(|(_, r)| r.name.split('[').next() == Some(name)).map(|(i, _)| i).collect() };
        // a relation a child evaluation made (`p$wfs`) rests on what its own relation does
        let mut seen = of(name);
        seen.extend(of(name.split('$').next().unwrap_or(name)));
        let mut todo: Vec<usize> = seen.iter().copied().collect();
        // the nearest faults: layer by layer back from the relation, the first layer that meets one
        while !todo.is_empty() {
            let mut ids: HashSet<String> = HashSet::default();
            let mut next = Vec::new();
            for r in std::mem::take(&mut todo) {
                next.extend(prog.thrs.iter().filter(|t| t.cnt == r).map(|t| t.of));
                for rule in prog.rules.iter().filter(|x| x.head.rel == r) {
                    let mut words = rule.text.split_whitespace();
                    ids.extend(words.next().map(str::to_string));
                    if words.next() == Some("of") {
                        ids.extend(words.next().map(str::to_string));
                    }
                    for b in &rule.body {
                        match b {
                            B::Pos(a) | B::Neg(a) => next.push(a.rel),
                            B::Agg(n, _) => next.push(prog.aggs[*n].of),
                            B::Op(..) => {}
                        }
                    }
                }
            }
            let met: Vec<Val> = roots.iter().copied().filter(|t| matches!(d.get(*t), Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("$rule") && a.len() == 1 && d.text(a[0]).is_some_and(|id| ids.contains(&id)))).collect();
            if !met.is_empty() {
                return met;
            }
            // a relation a child evaluation made is filled by the rules of its own relation
            let base: Vec<usize> = next.iter().filter_map(|x| prog.rels[*x].name.split_once('$')).flat_map(|(b, _)| of(b)).collect();
            todo = next.into_iter().chain(base).filter(|x| seen.insert(*x)).collect();
        }
        Vec::new()
    };
    // the atoms the alternating fixpoint left undefined: a root of what rests on them
    let paradox: HashSet<Val> = prog.rels.iter().enumerate().filter(|(_, r)| r.name.starts_with("unknown[") && r.arity == 1).flat_map(|(i, r)| {
        let book = r.name.trim_start_matches("unknown[").trim_end_matches(']');
        results[i].2.iter().filter(|v| undefined.contains(&(r.name.clone(), **v))).map(move |v| in_book(book, *v))
    }).collect();
    let held: HashSet<Val> = holes.iter().map(|(t, _)| *t).collect();
    // a tuple the world below left out: the hole that names it there
    let below_of: crate::mesh::HashMap<Val, Val> = holes.iter().filter(|(_, c)| c == "left_out_below").filter_map(|(t, _)| match d.get(*t) {
        Some(val::Entry::Func(f, a)) if d.text(f).as_deref() == Some("$below") && a.len() == 3 && a[1] != d.atom("$any") => {
            Some((atom_or_cell(prog, &format!("{}[{}]", d.text(a[0])?, d.text(a[1])?), &crate::mesh::label::unlist(a[2])), *t))
        }
        _ => None,
    }).collect();
    // a lattice's row left unknown rests on what its cell does
    let cell_of: crate::mesh::HashMap<Val, Val> = unk.iter().filter_map(|(rel, rows)| {
        let r = &prog.rels[*rel];
        match (&r.lat, r.own) {
            (Some(_), Some(k)) if r.arity > 0 => Some(rows.chunks(r.arity).filter(|row| !row[..k].contains(&crate::mesh::eval::unk())).map(|row| (target(&r.name, row), crate::mesh::eval::lattice_term(&r.name, &row[..k]))).filter(|(_, c)| held.contains(c) && (by.contains_key(c) || roots.contains(c) || staged_of.contains_key(c) || below_of.contains_key(c))).collect::<Vec<_>>()),
            _ => None,
        }
    }).flatten().collect();
    // what a walk back from a node stops at when it meets `x`: a root, an undefined atom, a node no edge leaves
    let stop = |x: Val| -> Option<Vec<Val>> {
        if roots.contains(&x) || paradox.contains(&x) {
            return Some(vec![x]);
        }
        if let Some(a) = unwfs(x).filter(|a| paradox.contains(a)) {
            return Some(vec![a]);
        }
        if by.contains_key(&x) || cell_of.contains_key(&x) || unwfs(x).is_some_and(|a| by.contains_key(&a)) {
            return None;
        }
        Some(match internal(x) {
            // a row of a relation the engine made for itself is no root of its own: the faults of the rules it rests on are
            Some(i) => rests_on(&i),
            None => vec![staged_of.get(&x).or(below_of.get(&x)).copied().unwrap_or(x)],
        })
    };
    let next_of = |x: Val| -> Vec<Val> { by.get(&x).cloned().or_else(|| cell_of.get(&x).map(|c| vec![*c])).or_else(|| unwfs(x).map(|a| vec![a])).unwrap_or_default() };
    let walk = |n: Val| -> Vec<Val> {
        let mut seen = HashSet::from_iter([n]);
        let mut todo = vec![n];
        let mut sinks = Vec::new();
        while let Some(x) = todo.pop() {
            if x != n {
                if let Some(s) = stop(x) {
                    sinks.extend(s);
                    continue;
                }
            } else if let Some(a) = unwfs(x).filter(|a| paradox.contains(a)) {
                sinks.push(a);
                continue;
            }
            for y in next_of(x) {
                if seen.insert(y) {
                    todo.push(y);
                }
            }
        }
        sinks
    };
    // the sinks below each node a walk finished, kept: a chain of holes is walked once, not once per hole. `None`
    // where the walk met a cycle, whose nodes' sinks are the plain walk's
    let memo: std::cell::RefCell<crate::mesh::HashMap<Val, Vec<Val>>> = Default::default();
    let below = |n: Val| -> Option<Vec<Val>> {
        if let Some(a) = unwfs(n).filter(|a| paradox.contains(a)) {
            return Some(vec![a]);
        }
        let mut memo = memo.borrow_mut();
        if let Some(s) = memo.get(&n) {
            return Some(s.clone());
        }
        let mut on: HashSet<Val> = HashSet::from_iter([n]);
        let mut stack: Vec<(Val, Vec<Val>, usize, Vec<Val>)> = vec![(n, next_of(n), 0, Vec::new())];
        loop {
            let top = stack.last_mut().unwrap();
            if top.2 < top.1.len() {
                let y = top.1[top.2];
                top.2 += 1;
                // (every way round a cycle walked again is as many walks as there are ways)
                if on.contains(&y) {
                    return None;
                } else if let Some(s) = stop(y).or_else(|| memo.get(&y).cloned()) {
                    top.3.extend(s);
                } else {
                    on.insert(y);
                    let nx = next_of(y);
                    stack.push((y, nx, 0, Vec::new()));
                }
                continue;
            }
            let (x, _, _, mut s) = stack.pop().unwrap();
            on.remove(&x);
            s.sort_unstable();
            s.dedup();
            memo.insert(x, s.clone());
            match stack.last_mut() {
                Some(p) => p.3.extend(s),
                None => return Some(s),
            }
        }
    };
    // an open answer left unknown is unknown at its open places, and its edges leave it as it was asked, open
    let open_of: std::cell::RefCell<crate::mesh::HashMap<Val, Val>> = Default::default();
    // the roots of a node: every target it reaches back to that nothing reached
    let from_of = |n: Val| -> Val {
        let n = open_of.borrow().get(&n).copied().filter(|_| !by.contains_key(&n)).unwrap_or(n);
        if brk!("shrug_edges_off" => true; false) {
            return from_all;
        }
        // a node no edge reached (an atom the alternating fixpoint left unknown): the nearest faults its relation rests on
        if !by.contains_key(&n) && !cell_of.contains_key(&n) {
            // (one a tick before, or the world below, left unknown: the hole that names it there)
            if let Some(r) = staged_of.get(&n).or(below_of.get(&n)) {
                return d.func(d.atom("from"), &[list(&[*r])]);
            }
            let name = match d.get(n) {
                Some(val::Entry::Func(f, _)) => d.text(f),
                _ => d.text(n),
            };
            let near = name.map(|x| rests_on(&x)).unwrap_or_default();
            return if near.is_empty() { from_all } else { d.func(d.atom("from"), &[list(&sorted(near))]) };
        }
        let mut sinks = below(n).unwrap_or_else(|| walk(n));
        // (itself, where a walk back from it comes round: named only where nothing else is)
        if sinks.iter().any(|x| *x != n) {
            sinks.retain(|x| *x != n);
        } else if sinks.is_empty() {
            return if stop(n).is_some_and(|s| s.contains(&n)) { d.func(d.atom("from"), &[list(&[n])]) } else { from_all };
        }
        d.func(d.atom("from"), &[list(&sorted(sinks))])
    };
    for (t, c) in &holes {
        let Some(reason) = crate::shrug::reason_of(c) else { continue };
        let meta = match reason {
            "inherited" => match staged(*t) {
                Some((at, _)) => d.func(d.atom("earlier"), &[val::int(at - 1)]),
                // what the world below left out: the cycle or the hole it rests on is that world's
                None if is(*t, "$below") => d.atom("below"),
                None => from_of(*t),
            },
            "budget" if c == "regions_capped" => d.func(d.atom("spent"), &[d.atom("regions"), val::int(prog.regions_capped.lock().unwrap().get(t).copied().unwrap_or(0)), val::int(crate::mesh::label::LABEL_REGIONS)]),
            "budget" => spent(prog, c),
            "divergence" => d.func(d.atom("cycle"), &[list(&[*t])]),
            "conflict" => d.func(d.atom("parties"), &[list(&sorted(prog.conflicts.lock().unwrap().get(t).cloned().unwrap_or_default()))]),
            // a widened cell: the value it closed on
            "widened" => match prog.frozen.iter().find(|((r, k), _)| crate::mesh::eval::lattice_term(&prog.rels[*r].name, k) == *t) {
                Some((_, v)) => d.func(d.atom("within"), &[*v]),
                None => d.atom(c),
            },
            // what lives elsewhere: the address it lives at
            "federation" => d.func(d.atom("at"), &[match d.get(*t) {
                Some(val::Entry::Func(_, a)) if !a.is_empty() => a[0],
                _ => *t,
            }]),
            _ => d.atom(c),
        };
        out.push([*t, d.atom(reason), meta]);
    }
    // the undefined atoms, and the unknowns a book wrote itself
    let mut decided: HashSet<Val> = HashSet::default();
    let mut cycles: Option<NegCycles> = None;
    let mut unknown_rows: Vec<[Val; 3]> = Vec::new();
    for (i, r) in prog.rels.iter().enumerate().filter(|(_, r)| r.name.starts_with("unknown[") && r.arity == 1) {
        let book = r.name.trim_start_matches("unknown[").trim_end_matches(']');
        for v in results[i].2.iter() {
            let t = in_book(book, *v);
            let row = if below_of.contains_key(&t) {
                [t, d.atom("paradox"), d.atom("below")]
            } else if undefined.contains(&(r.name.clone(), *v)) || brk!("shrug_given_off" => true; false) {
                // the relations of the negative cycles the atom's relation rests on
                let rel = match d.get(*v) {
                    Some(val::Entry::Func(n, _)) => d.text(n).unwrap_or_default(),
                    _ => d.text(*v).unwrap_or_default(),
                };
                let names: Vec<Val> = cycles.get_or_insert_with(|| NegCycles::new(rules)).of(&format!("{rel}[{book}]")).iter().map(|x| d.atom(x.split('[').next().unwrap_or(x))).collect();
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
        // (what a rule left unknown of the next tick is said there)
        if r.name.starts_with('$') || r.name.contains("[$") || r.name.contains("$wfs[") || r.name.contains("@next[") {
            continue;
        }
        if r.arity == 0 {
            tuples.push(target(&r.name, &[]));
        } else {
            let (any, unk) = (crate::mesh::eval::any(), crate::mesh::eval::unk());
            for row in rows.chunks(r.arity) {
                if r.lat.is_some() && r.own.is_some_and(|k| row[..k].contains(&unk)) {
                    let t = d.func(d.atom("every"), &[d.atom(val::book_of(&r.name).0)]);
                    open_of.borrow_mut().insert(t, target(&r.name, row));
                    tuples.push(t);
                    continue;
                }
                let t = target(&r.name, &row.iter().map(|&v| if v == any { unk } else { v }).collect::<Vec<_>>());
                if row.contains(&any) {
                    open_of.borrow_mut().insert(t, target(&r.name, row));
                }
                tuples.push(t);
            }
        }
    }
    // a lattice's cell left unknown is withdrawn
    let mut cells: Vec<(Val, Val)> = Vec::new();
    for (rel, rows) in unk {
        let r = &prog.rels[*rel];
        if let (Some(_), Some(k), true) = (&r.lat, r.own, r.arity > 0 && !r.name.contains("@next[")) {
            cells.extend(rows.chunks(r.arity).filter(|row| !row[..k].contains(&crate::mesh::eval::unk())).map(|row| (crate::mesh::eval::lattice_term(&r.name, &row[..k]), target(&r.name, row))).filter(|c| !held.contains(&c.0)));
        }
    }
    for (c, t) in cells {
        out.push([c, inherited, from_of(t)]);
    }
    // (an atom of a relation the alternating fixpoint made for itself is none of the world's)
    let mut read = HashSet::default();
    let mut made = |t: &Val| crate::walk::any(*t, |v, todo| match read.insert(v).then(|| d.get(v)).flatten() {
        Some(val::Entry::Func(n, args)) => {
            todo.extend(args);
            shown(n).contains("$wfs")
        }
        Some(val::Entry::Atom(s) | val::Entry::Str(s)) => s.contains("$wfs"),
        None => false,
    });
    for t in sorted(tuples).into_iter().filter(|t| !decided.contains(t) && !made(t)) {
        out.push([t, inherited, from_of(t)]);
    }
    out.extend(unknown_rows);
    if brk!("shrug_rows_off" => true; false) {
        return Vec::new();
    }
    let mut seen = HashSet::default();
    out.into_iter().filter(|r| seen.insert(*r)).flatten().collect()
}

/// What a wall spent: the steps or rows of its budget, or the bytes of the memory wall.
pub fn spent(prog: &Program, wall: &str) -> Val {
    let d = val::dict();
    if wall == "memory_exhausted" {
        use std::sync::atomic::Ordering::Relaxed;
        let b = crate::mesh::eval::BYTES.load(Relaxed) as i64;
        if b > 0 {
            let own = crate::engine::MEMORY_OWN.load(Relaxed).max(crate::engine::HEAP_LIVE.load(Relaxed) as i64);
            return d.func(d.atom("spent"), &[d.atom("bytes"), val::int(own), val::int(b)]);
        }
        return d.func(d.atom("spent"), &[d.atom("bytes"), val::int(crate::engine::MEMORY_USED.load(Relaxed)), val::int(crate::engine::MEMORY_LIMIT.load(Relaxed))]);
    }
    if crate::mesh::eval::CLOCK_WALL.load(std::sync::atomic::Ordering::Relaxed) {
        let ms = crate::mesh::eval::CLOCK_MS.load(std::sync::atomic::Ordering::Relaxed) as i64;
        return d.func(d.atom("spent"), &[d.atom("ms"), val::int(ms + 1), val::int(ms)]);
    }
    if wall == "nesting_exhausted" {
        let most = crate::mesh::eval::NEST_MOST as i64;
        return d.func(d.atom("spent"), &[d.atom("depth"), val::int(most + 1), val::int(most)]);
    }
    d.func(d.atom("spent"), &[d.atom(if prog.wall == "space_exhausted" { "rows" } else { "steps" }), val::int(prog.budget as i64 + 1), val::int(prog.budget as i64)])
}

fn reads(b: &RB, rel: &str, under: bool, out: &mut Vec<Vec<crate::mesh::plan::T>>) {
    match b {
        RB::Pos(l) if l.rel.starts_with(rel) && !under => out.push(l.args.clone()),
        RB::Pos(l) if l.rel.starts_with(rel) => out.push(l.args.clone()),
        RB::Neg(l) if l.rel.starts_with(rel) => out.push(l.args.clone()),
        RB::Agg(a) => a.body.iter().for_each(|x| reads(x, rel, true, out)),
        _ => {}
    }
}

pub fn fits(t: &crate::mesh::plan::T, v: Val) -> bool {
    use crate::mesh::plan::T;
    let d = val::dict();
    match t {
        T::Var(_) => true,
        T::Const(c) => *c == v,
        T::Func(f, args) => matches!(d.get(v), Some(val::Entry::Func(g, vs)) if g == *f && vs.len() == args.len() && args.iter().zip(vs.iter()).all(|(a, x)| fits(a, *x))),
    }
}

/// WHAT A READER OF SHRUG OR UNKNOWN READ TOO EARLY, which the current engine refuses: an `unknown(A)` read under
/// not or in an aggregate, of a relation that itself reads unknown; a shrug row that came or went after its readers
/// fired, which one of them could read.
#[allow(clippy::too_many_arguments)]
pub fn late(prog: &Program, rules: &[RRule], results: &[super::store::Gathered], unk: &[(usize, Vec<u64>)], undefined: &HashSet<(String, u64)>, stated: &HashSet<(String, u64)>, given: &[Val]) -> Option<String> {
    // (the rules a question's cone left out read nothing)
    let runs = |r: &&RRule| prog.coned.as_ref().is_none_or(|c| prog.rel_ix.get(&(r.head.rel.clone(), r.head.args.len())).is_none_or(|&i| c[i]));
    let run: Vec<&RRule> = rules.iter().filter(runs).collect();
    let d = val::dict();
    // strict readers of unknown, by the relation of the atom they read
    let mut strict = Vec::new();
    for r in &run {
        for b in &r.body {
            match b {
                RB::Neg(l) if l.rel.starts_with("unknown[") => strict.push(l.args.clone()),
                RB::Agg(a) => a.body.iter().for_each(|x| reads(x, "unknown[", true, &mut strict)),
                _ => {}
            }
        }
    }
    let reads_unknown = |rel: &str| run.iter().any(|r| r.head.rel == rel && r.body.iter().any(|b| {
        let mut v = Vec::new();
        reads(b, "unknown[", false, &mut v);
        !v.is_empty()
    }));
    let mut late_meta: Vec<String> = Vec::new();
    for (rel, rows) in unk {
        let r = &prog.rels[*rel];
        if r.arity == 0 || !reads_unknown(&r.name) {
            continue;
        }
        let name = r.name.split('[').next().unwrap_or_default();
        for row in rows.chunks(r.arity) {
            let a = d.func(d.atom(name), row);
            if strict.iter().any(|s| s.len() == 1 && fits(&s[0], a)) {
                late_meta.push(crate::mesh::why::text(prog, *rel, row));
            }
        }
    }
    late_meta.sort();
    if let Some(w) = late_meta.first() {
        return Some(format!("program rejected: unknown is read under not or in an aggregate of {w}, which itself reads unknown"));
    }
    let mut readers = Vec::new();
    for r in &run {
        r.body.iter().for_each(|b| reads(b, "shrug[$kernel]", false, &mut readers));
    }
    if readers.is_empty() {
        return None;
    }
    let now: Vec<Val> = rows(prog, rules, results, unk, undefined, stated);
    let now: Vec<[Val; 3]> = now.chunks(3).map(|r| [r[0], r[1], r[2]]).collect();
    let given: Vec<[Val; 3]> = given.chunks(3).map(|r| [r[0], r[1], r[2]]).collect();
    let (now_set, given_set): (HashSet<[Val; 3]>, HashSet<[Val; 3]>) = (now.iter().copied().collect(), given.iter().copied().collect());
    let mut moved: Vec<[Val; 3]> = now.iter().filter(|r| !given_set.contains(*r)).copied().collect();
    let mut gone: Vec<[Val; 3]> = given.iter().filter(|r| !now_set.contains(*r)).copied().collect();
    gone.sort_by_cached_key(|r| r.iter().map(|v| shown(*v)).collect::<Vec<_>>());
    moved.extend(gone);
    for row in moved {
        if readers.iter().any(|l| l.len() == 3 && l.iter().zip(row).all(|(t, v)| fits(t, v))) {
            let what = if now_set.contains(&row) { "leaves without an answer" } else { "answers after it read the shrug" };
            return Some(format!("program rejected: shrug is read of {}, which a rule that reads shrug {what}", shown(row[0]).replace(", ", ",")));
        }
    }
    None
}

/// Whether a world's rules read what `late` judges: the shrug rows, or `unknown` under not or in an aggregate.
pub fn judged(rules: &[RRule]) -> bool {
    rules.iter().any(|r| r.body.iter().any(|b| {
        let mut v = Vec::new();
        reads(b, "shrug[$kernel]", false, &mut v);
        if let RB::Neg(l) = b {
            if l.rel.starts_with("unknown[") {
                return true;
            }
        }
        if let RB::Agg(a) = b {
            let mut u = Vec::new();
            a.body.iter().for_each(|x| reads(x, "unknown[", true, &mut u));
            if !u.is_empty() {
                return true;
            }
        }
        !v.is_empty()
    }))
}
