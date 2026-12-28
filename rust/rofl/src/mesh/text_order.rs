//! THE ORDER OF VALUES BY THEIR TEXT, told without writing the texts: two terms are read side by side down to where they
//! first differ. A term is as deep as the facts make it, and the terms of a world share most of what they are made of, so
//! their texts together are as the square of the world and their nodes are not.

use crate::mesh::plan::Program;
use crate::mesh::store::Shard;
use crate::mesh::val::{self, Entry, Val};
use crate::mesh::{HashMap, HashSet};
use std::cmp::Ordering;

/// Each value's place among all a world holds, in the order of its text as the current engine's keys spell it: in
/// a key's last place before `)`, elsewhere before `,`, so that keys compare place by place as their texts do.
pub(crate) struct TextOrder {
    mid: HashMap<Val, u32>,
    last: HashMap<Val, u32>,
}

impl TextOrder {
    pub(crate) fn new(prog: &Program, sets: &[Shard]) -> TextOrder {
        let mut vals: HashSet<Val> = HashSet::default();
        for sh in sets {
            for (rel, set) in sh.iter().enumerate() {
                if set.w > 0 && !prog.rels[rel].name.starts_with('$') {
                    for i in 0..set.n {
                        vals.extend(set.row(i).iter().copied());
                    }
                }
            }
        }
        TextOrder::of(vals)
    }

    fn of(vals: impl IntoIterator<Item = Val>) -> TextOrder {
        let mut t = Texts::default();
        let vals: Vec<(u32, Val)> = vals.into_iter().map(|v| (t.add(v), v)).collect();
        let rank = |sep: u8| -> HashMap<Val, u32> {
            let mut ix: Vec<(Head, u32, Val)> = vals.iter().map(|&(at, v)| (t.head(at, sep), at, v)).collect();
            let cmp = |a: &(Head, u32, Val), b: &(Head, u32, Val)| a.0.cmp(b.0).unwrap_or_else(|| t.cmp(a.1, b.1, sep));
            ix.sort_unstable_by(cmp);
            let mut r = 0u32;
            ix.iter().enumerate().map(|(n, x)| {
                if n > 0 && cmp(&ix[n - 1], x) != Ordering::Equal {
                    r += 1;
                }
                (x.2, r)
            }).collect()
        };
        TextOrder { mid: rank(b','), last: rank(b')') }
    }

    pub(crate) fn rank(&self, v: Val, last: bool) -> u32 {
        if last { self.last[&v] } else { self.mid[&v] }
    }
}

/// `vs` in the order of their texts as `Dict::show` writes them.
pub(crate) fn sort(vs: &mut Vec<Val>) {
    let mut t = Texts::default();
    let mut ix: Vec<(u32, Val)> = vs.iter().map(|&v| (t.add(v), v)).collect();
    // (no sign is less than the one that stands here for a text's end)
    ix.sort_by(|a, b| t.cmp(a.0, b.0, 0));
    vs.clear();
    vs.extend(ix.into_iter().map(|x| x.1));
}

/// The way down from a term by its first arguments, or by its last: how long it is, a node further down it (found so that
/// any node of the way is some `log` steps off), and the hash of what is passed on it.
#[derive(Clone, Copy, Default)]
struct Way {
    depth: u32,
    jump: u32,
    label: u64,
    sum: u64,
}

/// The first eight signs of a value's text and how many of them it has: most pairs are told apart by these, with no
/// node read.
#[derive(Clone, Copy)]
struct Head(u64, u8);

impl Head {
    /// None where the signs both have are the same.
    fn cmp(self, o: Head) -> Option<Ordering> {
        let same = (self.0 ^ o.0).leading_zeros() / 8;
        (same < self.1.min(o.1) as u32).then(|| self.0.cmp(&o.0))
    }
}

const FIRST: usize = 0;
const LAST: usize = 1;

/// A value: its text, or a term's name, where its arguments are, and its two ways down.
struct Node {
    val: Val,
    text: (usize, usize),
    name: Val,
    args: (usize, usize),
    ways: [Way; 2],
}

#[derive(Default)]
struct Texts {
    at: HashMap<Val, u32>,
    names: HashMap<Val, (usize, usize)>,
    nodes: Vec<Node>,
    args: Vec<u32>,
    bytes: String,
    /// The powers of `BASE`, as many as the longest way.
    powers: Vec<u64>,
}

const P: u64 = (1 << 61) - 1;
const BASE: u64 = 0x0b4e_a7c1_5d2f_9e37;

fn times(a: u64, b: u64) -> u64 {
    let x = a as u128 * b as u128;
    let s = (x as u64 & P) + (x >> 61) as u64;
    if s >= P { s - P } else { s }
}

fn plus(a: u64, b: u64) -> u64 {
    let s = a + b;
    if s >= P { s - P } else { s }
}

impl Texts {
    /// The node of `v`, each part of it made once.
    fn add(&mut self, v: Val) -> u32 {
        let d = val::dict();
        crate::walk::fold(self, v, |t, v| match t.at.get(&v) {
            Some(&n) => crate::walk::Node::Is(n),
            None => match d.get(v) {
                Some(Entry::Func(name, args)) if !args.is_empty() => crate::walk::Node::In((v, name), args),
                _ => {
                    let text = t.written(|out| d.canon(v, out));
                    crate::walk::Node::Is(t.put(Node { val: v, text, name: 0, args: (0, 0), ways: Default::default() }))
                }
            },
        }, |t, (v, name), parts| {
            // (a term may stand twice among its parents' parts still being read)
            if let Some(&n) = t.at.get(&v) {
                return n;
            }
            let text = match t.names.get(&name) {
                Some(&x) => x,
                None => {
                    let x = t.written(|out| d.show(name, out));
                    t.names.insert(name, x);
                    x
                }
            };
            let from = t.args.len();
            let (first, last) = (parts[0], parts[parts.len() - 1]);
            let but_last = parts[..parts.len() - 1].iter().fold(val::mix(name, parts.len() as u64), |h, &p| val::mix(h, t.nodes[p as usize].val));
            t.args.extend(parts);
            let ways = [t.way(FIRST, first, name), t.way(LAST, last, but_last)];
            t.put(Node { val: v, text, name, args: (from, t.args.len()), ways })
        })
    }

    /// The head of `n`'s text and then `sep`; a term's goes as far as its first bracket.
    fn head(&self, n: u32, sep: u8) -> Head {
        let n = &self.nodes[n as usize];
        let end = if n.args.0 == n.args.1 { sep } else { b'(' };
        let mut b = [0u8; 8];
        let mut len = 0;
        for (to, &c) in b.iter_mut().zip(self.bytes.as_bytes()[n.text.0..n.text.1].iter().chain(std::iter::once(&end))) {
            *to = c;
            len += 1;
        }
        Head(u64::from_be_bytes(b), len)
    }

    fn written(&mut self, f: impl FnOnce(&mut String)) -> (usize, usize) {
        let from = self.bytes.len();
        f(&mut self.bytes);
        (from, self.bytes.len())
    }

    fn put(&mut self, mut n: Node) -> u32 {
        let id = self.nodes.len() as u32;
        if n.args.0 == n.args.1 {
            // (the end of every way, further down than which there is nothing)
            n.ways.iter_mut().for_each(|w| w.jump = id);
        }
        self.at.insert(n.val, id);
        self.nodes.push(n);
        id
    }

    /// The way of a term whose next node on it is `next`.
    fn way(&mut self, s: usize, next: u32, label: u64) -> Way {
        let (n, label) = (self.nodes[next as usize].ways[s], val::fin(label) % P);
        let far = self.nodes[n.jump as usize].ways[s];
        // (two jumps of one length are taken as one: so a way of any length has jumps of every scale)
        let jump = if n.depth - far.depth == far.depth - self.nodes[far.jump as usize].ways[s].depth { far.jump } else { next };
        while self.powers.len() < n.depth as usize + 2 {
            self.powers.push(self.powers.last().map_or(1, |&p| times(p, BASE)));
        }
        Way { depth: n.depth + 1, jump, label, sum: plus(label, times(BASE, n.sum)) }
    }

    fn args(&self, n: u32) -> &[u32] {
        let (a, b) = self.nodes[n as usize].args;
        &self.args[a..b]
    }

    fn next(&self, s: usize, n: u32) -> u32 {
        let a = self.args(n);
        if s == FIRST { a[0] } else { a[a.len() - 1] }
    }

    /// The node `k` steps down the way of `n`.
    fn down(&self, s: usize, mut n: u32, k: u32) -> u32 {
        let to = self.nodes[n as usize].ways[s].depth - k;
        loop {
            let w = self.nodes[n as usize].ways[s];
            if w.depth == to {
                return n;
            }
            n = if self.nodes[w.jump as usize].ways[s].depth >= to { w.jump } else { self.next(s, n) };
        }
    }

    /// What is passed on the way from `n` down to `to`, `k` steps.
    fn passed(&self, s: usize, n: u32, to: u32, k: u32) -> u64 {
        let sum = |n: u32| self.nodes[n as usize].ways[s].sum;
        plus(sum(n), P - times(self.powers[k as usize], sum(to)))
    }

    /// How many steps `x` and `y` go down side by side, all they pass the same and what they come to not.
    fn along(&self, s: usize, mut x: u32, mut y: u32) -> u32 {
        let mut k = 0;
        loop {
            let (a, b) = (self.nodes[x as usize].ways[s], self.nodes[y as usize].ways[s]);
            if a.depth == 0 || b.depth == 0 || a.label != b.label {
                return k;
            }
            let j = a.depth - self.nodes[a.jump as usize].ways[s].depth;
            if j > 1 && j <= b.depth {
                let to = self.down(s, y, j);
                if to != a.jump && self.passed(s, x, a.jump, j) == self.passed(s, y, to, j) {
                    (x, y, k) = (a.jump, to, k + j);
                    continue;
                }
            }
            let (p, q) = (self.next(s, x), self.next(s, y));
            if p == q {
                return k;
            }
            (x, y, k) = (p, q, k + 1);
        }
    }

    /// The text of `x` and then `sep` beside that of `y` and then `sep`.
    fn cmp(&self, x: u32, y: u32, sep: u8) -> Ordering {
        let (mut p, mut q, mut after) = (x, y, (sep, sep));
        while p != q {
            let (m, n) = (&self.nodes[p as usize], &self.nodes[q as usize]);
            let (a, b) = (self.args(p), self.args(q));
            if a.is_empty() || b.is_empty() || m.name != n.name {
                let text = |n: &Node, end: u8| self.bytes.as_bytes()[n.text.0..n.text.1].iter().copied().chain(std::iter::once(end));
                let (s, t) = (text(m, if a.is_empty() { after.0 } else { b'(' }), text(n, if b.is_empty() { after.1 } else { b'(' }));
                // (a name may be written with any sign, so one may end where another goes on: then the texts say)
                return s.zip(t).map(|(s, t)| s.cmp(&t)).find(|o| o.is_ne()).unwrap_or_else(|| self.by_text(x, y, sep));
            }
            let end = |a: &[u32], i: usize| if i + 1 == a.len() { b')' } else { b',' };
            let Some(i) = (0..a.len().min(b.len())).find(|&i| a[i] != b[i] || end(a, i) != end(b, i)) else { return self.by_text(x, y, sep) };
            let way = match i {
                _ if a[i] == b[i] => None,
                0 => Some(FIRST),
                _ => (i + 1 == a.len() && i + 1 == b.len()).then_some(LAST),
            };
            if let Some(s) = way {
                let k = self.along(s, p, q).saturating_sub(1);
                (p, q) = (self.down(s, p, k), self.down(s, q, k));
            }
            let (a, b) = (self.args(p), self.args(q));
            let (i, j) = if way == Some(LAST) { (a.len() - 1, b.len() - 1) } else { (i, i) };
            after = (end(a, i), end(b, j));
            (p, q) = (a[i], b[j]);
        }
        after.0.cmp(&after.1)
    }

    fn by_text(&self, x: u32, y: u32, sep: u8) -> Ordering {
        let text = |n: u32| {
            let mut s = String::new();
            val::dict().canon(self.nodes[n as usize].val, &mut s);
            s.push(sep as char);
            s
        };
        text(x).cmp(&text(y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Terms nested by their first argument, by their last, by both and by one between, with names that end where another
    /// goes on: the order is that of the texts, before a comma and before a bracket.
    #[test]
    fn the_order_is_that_of_the_texts() {
        let d = val::dict();
        let names = ["f", "ff", "g", "f(a", "a,b"].map(|n| d.atom(n));
        let mut vals = vec![d.atom("a"), d.atom("b"), d.atom("a,b"), d.atom("f(a"), d.atom("f(a)"), d.atom("1"), val::int(1), val::int(-12), d.str("a"), d.str("(\"é"), d.func(names[0], &[]), d.func(names[1], &[])];
        let mut seed = 7u64;
        let mut some = |n: usize| {
            seed = val::fin(seed.wrapping_add(0x9e37_79b9));
            seed as usize % n
        };
        for _ in 0..700 {
            let (name, n) = (names[[0, 0, 0, 1, 2, 3, 4][some(7)]], 1 + some(3));
            // (mostly the terms made last, so that they nest)
            let args: Vec<Val> = (0..n).map(|_| { let l = vals.len(); if some(3) > 0 { vals[l - 1 - some(6)] } else { vals[some(12)] } }).collect();
            let v = d.func(name, &args);
            let mut t = String::new();
            d.canon(v, &mut t);
            if t.len() < 20_000 && !vals.contains(&v) { vals.push(v) }
        }
        for (one, two) in [(vals[0], vals[1]), (vals[6], vals[7])] {
            let mut ways = [one, two, one, two, one, two];
            for k in 0..150 {
                let same = val::int(k % 3);
                ways = [d.func(names[0], &[ways[0]]), d.func(names[0], &[ways[1]]), d.func(names[0], &[ways[2], same]), d.func(names[0], &[ways[3], same]), d.func(names[0], &[same, ways[4]]), d.func(names[0], &[same, ways[5]])];
                vals.extend(ways);
            }
        }
        let order = TextOrder::of(vals.iter().copied());
        for (last, sep) in [(false, ','), (true, ')')] {
            let mut said: Vec<(String, u32)> = vals.iter().map(|&v| {
                let mut t = String::new();
                d.canon(v, &mut t);
                t.push(sep);
                (t, order.rank(v, last))
            }).collect();
            said.sort();
            assert!(said.windows(2).all(|w| (w[0].0 == w[1].0) == (w[0].1 == w[1].1) && w[0].1 <= w[1].1), "{sep}");
        }
    }

    /// Twenty thousand levels, each a value: their texts together are some five billion signs.
    #[test]
    fn deep_terms_are_ordered_without_their_texts() {
        let d = val::dict();
        let (f, a) = (d.atom("deep"), d.atom("a"));
        let (mut one, mut two, mut list) = (a, a, a);
        let vals: Vec<Val> = (0..20_000).flat_map(|_| {
            (one, two, list) = (d.func(f, &[one]), d.func(f, &[two, a]), d.func(f, &[a, list]));
            [one, two, list]
        }).collect();
        let order = TextOrder::of(vals.iter().copied());
        // deep(deep(..a)): the deeper the later, as a name goes after the letter that ends the other
        assert!(vals.chunks(3).skip(1).zip(vals.chunks(3).skip(2)).all(|(x, y)| (0..3).all(|k| order.rank(x[k], true) < order.rank(y[k], true))));
    }
}
