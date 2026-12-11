//! THE CYCLE IN THE DATA: a component stratified by its data is refused where a cell reads itself through the data,
//! and the refusal names the cycle as the current engine does (its datastrat.rs, ds_graph and ds_cycle): the
//! correlations the owners' rules make, walked through the patterns of the component, each premise outside it read
//! from the data.

use crate::mesh::plan::{Program, B, T};
use crate::mesh::val::{self, Val};
use std::collections::VecDeque;
use crate::mesh::HashMap;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Node {
    Pat(usize, Vec<Option<Val>>),
    /// The rule, its aggregate, and the cell's key (`_` for a group the rule does not bind).
    Agg(usize, usize, Vec<Option<Val>>),
}

/// The relations of the components the data stratifies: each reaches the head of a rule that reads one of their
/// cells, and is reached from it.
pub fn comp(prog: &Program) -> Vec<bool> {
    let n = prog.rels.len();
    let mut reads: Vec<Vec<usize>> = vec![Vec::new(); n];
    for r in &prog.rules {
        for b in &r.body {
            match b {
                B::Pos(a) | B::Neg(a) => reads[r.head.rel].push(a.rel),
                B::Agg(i, _) => reads[r.head.rel].push(prog.aggs[*i].of),
                B::Op(..) => {}
            }
        }
    }
    let reach = |from: usize| {
        let mut seen = vec![false; n];
        let mut todo = vec![from];
        while let Some(x) = todo.pop() {
            for &y in &reads[x] {
                if !seen[y] {
                    seen[y] = true;
                    todo.push(y);
                }
            }
        }
        seen
    };
    let mut out = vec![false; n];
    for (h, _) in owners(prog) {
        let down = reach(h);
        for x in 0..n {
            if down[x] && reach(x)[h] {
                out[x] = true;
            }
        }
    }
    out
}

/// The rules that read a cell the data stratifies, by their head.
fn owners(prog: &Program) -> Vec<(usize, usize)> {
    let ds = |i: usize| prog.ds.iter().any(|&(into, d)| prog.aggs[i].into == into && prog.aggs[i].read == d);
    prog.rules.iter().enumerate().filter(|(_, r)| r.body.iter().any(|b| matches!(b, B::Agg(i, _) if ds(*i)))).map(|(ri, r)| (r.head.rel, ri)).collect()
}

/// The relations outside the components that their rules read: the walk reads them from the data.
pub fn reads(prog: &Program, comp: &[bool]) -> Vec<bool> {
    let mut out = vec![false; prog.rels.len()];
    for r in prog.rules.iter().filter(|r| comp[r.head.rel]) {
        for b in &r.body {
            match b {
                B::Pos(a) | B::Neg(a) if !comp[a.rel] => out[a.rel] = true,
                B::Agg(i, _) if !comp[prog.aggs[*i].of] => out[prog.aggs[*i].into] = true,
                _ => {}
            }
        }
    }
    out
}

struct Walk<'a> {
    prog: &'a Program,
    comp: &'a [bool],
    rows: &'a dyn Fn(usize) -> (usize, &'a [Val]),
    /// Each relation's rows by their first value, made as a premise first asks one.
    by_first: std::cell::RefCell<HashMap<usize, HashMap<Val, Vec<usize>>>>,
}

fn resolve(t: &T, s: &[Option<Val>]) -> Option<Val> {
    match t {
        T::Var(v) => s[*v as usize],
        T::Const(c) => Some(*c),
        T::Func(f, args) => {
            let a: Option<Vec<Val>> = args.iter().map(|x| resolve(x, s)).collect();
            Some(val::dict().func(*f, &a?))
        }
    }
}

fn unify(t: &T, v: Val, s: &mut [Option<Val>]) -> bool {
    match t {
        T::Var(x) => match s[*x as usize] {
            Some(b) => b == v,
            None => {
                s[*x as usize] = Some(v);
                true
            }
        },
        T::Const(c) => *c == v,
        T::Func(f, args) => match val::dict().get(v) {
            Some(val::Entry::Func(g, vs)) if g == *f && vs.len() == args.len() => args.iter().zip(vs).all(|(a, x)| unify(a, x, s)),
            _ => false,
        },
    }
}

fn ground(s: &[Option<Val>]) -> Vec<Val> {
    s.iter().map(|x| x.unwrap_or(0)).collect()
}

impl Walk<'_> {
    fn is_ds(&self, i: usize) -> bool {
        self.prog.ds.iter().any(|&(into, d)| self.prog.aggs[i].into == into && self.prog.aggs[i].read == d)
    }

    fn decides(op: &str, l: &T, r: &T, s: &[Option<Val>]) -> bool {
        let (gl, gr) = (resolve(l, s).is_some(), resolve(r, s).is_some());
        match op {
            "is" | "in" => gr,
            "=" => true,
            _ => gl && gr,
        }
    }

    fn pick(&self, rest: &[&B], s: &[Option<Val>]) -> usize {
        if let Some(i) = rest.iter().position(|b| matches!(b, B::Pos(a) if !self.comp[a.rel])) {
            return i;
        }
        rest.iter().position(|b| matches!(b, B::Op(op, l, r) if Self::decides(op, l, r, s))).unwrap_or(0)
    }

    fn matches(&self, rel: usize, args: &[T], s: &[Option<Val>], out: &mut Vec<Vec<Option<Val>>>) {
        let w = self.prog.rels[rel].arity;
        let (n, rows) = (self.rows)(rel);
        if w == 0 {
            if n > 0 {
                out.push(s.to_vec());
            }
            return;
        }
        let mut try_row = |row: &[Val]| {
            let mut s2 = s.to_vec();
            if args.iter().zip(row).all(|(a, v)| unify(a, *v, &mut s2)) {
                out.push(s2);
            }
        };
        let Some(first) = resolve(&args[0], s) else {
            rows.chunks(w).for_each(try_row);
            return;
        };
        let mut ix = self.by_first.borrow_mut();
        let by = ix.entry(rel).or_insert_with(|| {
            let mut m: HashMap<Val, Vec<usize>> = HashMap::default();
            for (i, row) in rows.chunks(w).enumerate() {
                m.entry(row[0]).or_default().push(i);
            }
            m
        });
        for &i in by.get(&first).into_iter().flatten() {
            try_row(&rows[i * w..(i + 1) * w]);
        }
    }

    fn walk(&self, ri: usize, mut rest: Vec<&B>, s: Vec<Option<Val>>, out: &mut Vec<Node>) {
        if rest.is_empty() {
            return;
        }
        let b = rest.remove(self.pick(&rest, &s));
        match b {
            B::Pos(a) | B::Neg(a) if self.comp[a.rel] => {
                out.push(Node::Pat(a.rel, a.args.iter().map(|t| resolve(t, &s)).collect()));
                self.walk(ri, rest, s, out)
            }
            B::Neg(_) => self.walk(ri, rest, s, out),
            B::Pos(a) => {
                let mut next = Vec::new();
                self.matches(a.rel, &a.args, &s, &mut next);
                for s2 in next {
                    self.walk(ri, rest.clone(), s2, out);
                }
            }
            B::Op(op, l, r) => {
                if !Self::decides(op, l, r, &s) {
                    return self.walk(ri, rest, s, out);
                }
                let slots = ground(&s);
                // an element of a set known: each binds what the rest reads
                if op == "in" && resolve(l, &s).is_none() {
                    for e in crate::mesh::eval::elements(crate::mesh::eval::build(r, &slots)).unwrap_or_default() {
                        let mut s2 = s.clone();
                        if unify(l, e, &mut s2) {
                            self.walk(ri, rest.clone(), s2, out);
                        }
                    }
                    return;
                }
                let mut s2 = s.clone();
                let holds = match op.as_str() {
                    "is" | "=" => match (resolve(l, &s), if op == "=" { resolve(r, &s) } else { crate::mesh::eval::is_value(r, &slots) }) {
                        (_, None) => false,
                        (Some(x), Some(v)) => x == v,
                        (None, Some(v)) => unify(l, v, &mut s2),
                    },
                    _ => crate::mesh::eval::test(op, l, r, &slots),
                };
                if holds {
                    self.walk(ri, rest, s2, out);
                }
            }
            B::Agg(i, args) => {
                let ag = &self.prog.aggs[*i];
                if self.is_ds(*i) {
                    out.push(Node::Agg(ri, *i, args[..ag.group].iter().map(|t| resolve(t, &s)).collect()));
                    return self.walk(ri, rest, s, out);
                }
                if !self.comp[ag.of] && args[..ag.group].iter().all(|t| resolve(t, &s).is_some()) {
                    // an aggregate over closed relations binds what the rest of the rule is keyed by
                    let mut next = Vec::new();
                    self.matches(ag.into, args, &s, &mut next);
                    // a group of none is the aggregate's empty value, where it has one
                    if let (true, Some(e)) = (next.is_empty(), ag.empty) {
                        let mut s2 = s.clone();
                        if unify(&args[ag.group], e, &mut s2) {
                            next.push(s2);
                        }
                    }
                    for s2 in next {
                        self.walk(ri, rest.clone(), s2, out);
                    }
                    return;
                }
                self.walk(ri, rest, s, out)
            }
        }
    }

    fn text(&self, n: &Node) -> String {
        let d = val::dict();
        let args = |o: &mut String, xs: &[Option<Val>]| {
            o.push('(');
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                match x {
                    Some(v) => d.canon(*v, o),
                    None => o.push('_'),
                }
            }
            o.push(')');
        };
        let mut o = String::new();
        match n {
            Node::Pat(rel, xs) => {
                o.push_str(self.prog.rels[*rel].name.split('[').next().unwrap_or_default());
                args(&mut o, xs);
            }
            Node::Agg(ri, i, xs) => {
                let head = &self.prog.rels[self.prog.rules[*ri].head.rel].name;
                o.push_str(&format!("{}@{}", self.prog.aggs[*i].op, head.split('[').next().unwrap_or_default()));
                args(&mut o, xs);
            }
        }
        o
    }
}

/// The cycle the data makes, as the current engine names it: from the first cell, by text, that reads itself, the
/// shortest way back with each step's successors in the order of their texts.
pub fn cycle<'a>(prog: &'a Program, comp: &'a [bool], rows: &'a dyn Fn(usize) -> (usize, &'a [Val])) -> Option<String> {
    let w = Walk { prog, comp, rows, by_first: Default::default() };
    let (nodes, succ) = graph(&w, None);
    let comp_of = tarjan(&succ);
    named_cycle(&w, &nodes, &succ, &comp_of)
}

/// The nodes the owners' rules reach in the data (those of stratum `at` only, where given), and each one's successors.
fn graph(w: &Walk, at: Option<u32>) -> (Vec<Node>, Vec<Vec<usize>>) {
    let prog = w.prog;
    let mut nodes: Vec<Node> = Vec::new();
    let mut ids: HashMap<Node, usize> = HashMap::default();
    let mut succ: Vec<Vec<usize>> = Vec::new();
    let mut todo: Vec<usize> = Vec::new();
    let mut id = |n: Node, nodes: &mut Vec<Node>, succ: &mut Vec<Vec<usize>>, todo: &mut Vec<usize>| -> usize {
        *ids.entry(n.clone()).or_insert_with(|| {
            nodes.push(n);
            succ.push(Vec::new());
            todo.push(nodes.len() - 1);
            nodes.len() - 1
        })
    };
    for (_, ri) in owners(prog).into_iter().filter(|(_, ri)| at.is_none_or(|s| prog.rules[*ri].stratum == s)) {
        let r = &prog.rules[ri];
        let mut out = Vec::new();
        w.walk(ri, r.body.iter().collect(), vec![None; r.nvars], &mut out);
        for n in out {
            id(n, &mut nodes, &mut succ, &mut todo);
        }
    }
    while let Some(i) = todo.pop() {
        let mut out = Vec::new();
        match nodes[i].clone() {
            Node::Pat(rel, args) => {
                for (ri, r) in prog.rules.iter().enumerate().filter(|(_, r)| r.head.rel == rel && !prog.rels[rel].name.starts_with('$')) {
                    let mut s = vec![None; r.nvars];
                    if r.head.args.iter().zip(&args).all(|(t, a)| a.is_none_or(|v| unify(t, v, &mut s))) {
                        w.walk(ri, r.body.iter().collect(), s, &mut out);
                    }
                }
            }
            Node::Agg(ri, ai, key) => {
                let ag = &prog.aggs[ai];
                for (mi, m) in prog.rules.iter().enumerate().filter(|(_, m)| m.head.rel == ag.of) {
                    let mut s = vec![None; m.nvars];
                    if m.head.args[..ag.group].iter().zip(&key).all(|(t, a)| a.is_none_or(|v| unify(t, v, &mut s))) {
                        w.walk(mi, m.body[ag.skip..].iter().collect(), s, &mut out);
                    }
                }
                let _ = ri;
            }
        }
        let mut next: Vec<usize> = Vec::new();
        for n in out {
            let j = id(n, &mut nodes, &mut succ, &mut todo);
            if !next.contains(&j) {
                next.push(j);
            }
        }
        succ[i] = next;
    }
    (nodes, succ)
}

fn named_cycle(w: &Walk, nodes: &[Node], succ: &[Vec<usize>], comp_of: &[usize]) -> Option<String> {
    if brk!("ds_cycle_unseen" => true; false) {
        return None;
    }
    let mut size: HashMap<usize, usize> = HashMap::default();
    for c in comp_of {
        *size.entry(*c).or_default() += 1;
    }
    let mut bad: Vec<usize> = (0..nodes.len()).filter(|&i| matches!(nodes[i], Node::Agg(..)) && (size[&comp_of[i]] > 1 || succ[i].contains(&i))).collect();
    if bad.is_empty() {
        return None;
    }
    let texts: Vec<String> = nodes.iter().map(|n| w.text(n)).collect();
    bad.sort_by(|a, b| texts[*a].cmp(&texts[*b]));
    let at = *bad.first()?;
    let mut prev: HashMap<usize, usize> = HashMap::default();
    let mut queue = VecDeque::from([at]);
    let mut last = at;
    'bfs: while let Some(x) = queue.pop_front() {
        let mut next: Vec<usize> = succ[x].iter().copied().filter(|y| comp_of[*y] == comp_of[at]).collect();
        next.sort_by(|p, q| texts[*p].cmp(&texts[*q]));
        for y in next {
            if y == at {
                last = x;
                break 'bfs;
            }
            if let std::collections::hash_map::Entry::Vacant(e) = prev.entry(y) {
                e.insert(x);
                queue.push_back(y);
            }
        }
    }
    let mut path = vec![last];
    while let Some(p) = prev.get(path.last().unwrap()) {
        path.push(*p);
    }
    path.reverse();
    let mut names: Vec<&str> = path.iter().map(|i| texts[*i].as_str()).collect();
    names.push(&texts[at]);
    Some(names.join(" -> "))
}

/// The cells of one layer of the recursion, a layer of the data each: an aggregate and the key of its cell, `None`
/// where the rule binds no group there (every group no other cell names).
pub struct Layers {
    pub cells: Vec<Vec<(usize, Vec<Option<Val>>)>>,
}

/// The layers of the data of the components of stratum `at`: a cell is a layer above every cell it reaches without
/// passing another, the first layer those that reach none; a cell that reads itself is the refusal, named.
pub fn layers<'a>(prog: &'a Program, comp: &'a [bool], rows: &'a dyn Fn(usize) -> (usize, &'a [Val]), at: u32) -> Result<Layers, String> {
    let w = Walk { prog, comp, rows, by_first: Default::default() };
    let (nodes, succ) = graph(&w, Some(at));
    let comp_of = tarjan(&succ);
    if let Some(c) = named_cycle(&w, &nodes, &succ, &comp_of) {
        return Err(c);
    }
    // (a cycle not named is still no order of the data)
    let mut size: HashMap<usize, usize> = HashMap::default();
    for c in &comp_of {
        *size.entry(*c).or_default() += 1;
    }
    if (0..nodes.len()).any(|i| matches!(nodes[i], Node::Agg(..)) && (size[&comp_of[i]] > 1 || succ[i].contains(&i))) {
        return Err(String::new());
    }
    // components are numbered as they close, each after every one it reaches
    let n = comp_of.iter().map(|c| c + 1).max().unwrap_or(0);
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, &c) in comp_of.iter().enumerate() {
        members[c].push(i);
    }
    // what a node gives what reaches it: a cell its layer and one, a pattern the most of what it reaches
    let mut gives = vec![0usize; nodes.len()];
    let mut out = Layers { cells: Vec::new() };
    for (c, ms) in members.iter().enumerate() {
        let g = ms.iter().flat_map(|&i| succ[i].iter()).filter(|&&j| comp_of[j] != c).map(|&j| gives[j]).max().unwrap_or(0);
        for &i in ms {
            gives[i] = g;
            if let Node::Agg(_, ai, key) = &nodes[i] {
                gives[i] = g + 1;
                if out.cells.len() <= g {
                    out.cells.resize_with(g + 1, Vec::new);
                }
                out.cells[g].push((*ai, key.clone()));
            }
        }
    }
    Ok(out)
}

/// Strongly connected components, by Tarjan's walk without recursion: each node's component number.
fn tarjan(succ: &[Vec<usize>]) -> Vec<usize> {
    let n = succ.len();
    let (mut index, mut low, mut on) = (vec![usize::MAX; n], vec![0; n], vec![false; n]);
    let (mut comp, mut stack, mut next, mut count) = (vec![usize::MAX; n], Vec::new(), 0, 0);
    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        while let Some(&mut (v, ref mut k)) = work.last_mut() {
            if *k == 0 {
                index[v] = next;
                low[v] = next;
                next += 1;
                stack.push(v);
                on[v] = true;
            }
            if *k < succ[v].len() {
                let w = succ[v][*k];
                *k += 1;
                if index[w] == usize::MAX {
                    work.push((w, 0));
                } else if on[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            work.pop();
            if let Some(&(u, _)) = work.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                while let Some(x) = stack.pop() {
                    on[x] = false;
                    comp[x] = count;
                    if x == v {
                        break;
                    }
                }
                count += 1;
            }
        }
    }
    comp
}
