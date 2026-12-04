//! A declared tree with its closure (`tree parent(P, C) closure inside.`): the closure keeps no rows. It is read off
//! the tree's edges: up from a node by its one parent, down from a node as one range of the nodes in pre-order.

use crate::mesh::store::Arrangement;
use crate::mesh::val::{self, Val};
use std::hash::{BuildHasherDefault, Hasher};

/// Values are hashes already: a key is spread once more and taken as its own hash.
#[derive(Default)]
struct Spread(u64);

impl Hasher for Spread {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!("a value is hashed as one word")
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = val::fin(v);
    }
}

type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<Spread>>;

pub struct Tree {
    up: HashMap<Val, Val>,
    /// Each node's place in `order` and the end of its subtree there.
    pos: HashMap<Val, (u32, u32)>,
    order: Vec<Val>,
}

/// A promise broken refuses the world, loudly: worded as the current engine words it where the edges say how.
fn refuse(name: &str, shards: &[&Vec<Arrangement>], store: usize, perm: &[usize], how: &str) -> ! {
    let mut rows: Vec<Val> = Vec::new();
    let (pc, cc) = (perm.iter().position(|&x| x == 0).unwrap(), perm.iter().position(|&x| x == 1).unwrap());
    for sh in shards {
        for b in &sh[store].batches {
            for e in b.rows.chunks(2) {
                rows.extend([e[pc], e[cc]]);
            }
        }
    }
    match crate::mesh::world::broken(&[(name, 2, &rows)]) {
        Some(e) => eprintln!("refused: {e}"),
        None => eprintln!("refused: the tree {name} is broken: {how}"),
    }
    std::process::exit(2);
}

impl Tree {
    /// The tree of the edges (child, parent) every shard holds; refused, loudly, where the edges are no forest.
    pub fn build(name: &str, shards: &[&Vec<Arrangement>], store: usize, perm: &[usize]) -> Tree {
        let mut up: HashMap<Val, Val> = HashMap::default();
        let mut kids: Vec<(Val, Val)> = Vec::new();
        for sh in shards {
            let (pc, cc) = (perm.iter().position(|&x| x == 0).unwrap(), perm.iter().position(|&x| x == 1).unwrap());
            for b in &sh[store].batches {
                for e in b.rows.chunks(2) {
                    let (c, p) = (e[cc], e[pc]);
                    // an edge open at an end is read beside the tree (`eval::tree_open`)
                    if c == crate::mesh::eval::any() || p == crate::mesh::eval::any() {
                        continue;
                    }
                    if let Some(&q) = up.get(&c) {
                        if q != p {
                            // a promise broken refuses the world, loudly
                            refuse(name, shards, store, perm, &format!("{} has two parents, {} and {}", show(c), show(q), show(p)));
                        }
                        continue;
                    }
                    up.insert(c, p);
                    kids.push((p, c));
                }
            }
        }
        kids.sort_unstable();
        let mut first: HashMap<Val, (u32, u32)> = HashMap::default();
        let mut i = 0;
        while i < kids.len() {
            let j = i + kids[i..].iter().take_while(|k| k.0 == kids[i].0).count();
            first.insert(kids[i].0, (i as u32, j as u32));
            i = j;
        }
        let mut roots: Vec<Val> = first.keys().copied().filter(|p| !up.contains_key(p)).collect();
        roots.sort_unstable();
        let mut order = Vec::with_capacity(up.len() + roots.len());
        let mut pos: HashMap<Val, (u32, u32)> = HashMap::with_capacity_and_hasher(up.len() + roots.len(), Default::default());
        let mut stack: Vec<(Val, u32, u32)> = Vec::new();
        for r in roots {
            let enter = |n: Val, order: &mut Vec<Val>, stack: &mut Vec<(Val, u32, u32)>| {
                let (a, b) = first.get(&n).copied().unwrap_or((0, 0));
                order.push(n);
                stack.push((n, a, b));
            };
            enter(r, &mut order, &mut stack);
            pos.insert(r, (0, 0));
            while let Some(top) = stack.last_mut() {
                if top.1 < top.2 {
                    let c = kids[top.1 as usize].1;
                    top.1 += 1;
                    pos.insert(c, (order.len() as u32, 0));
                    enter(c, &mut order, &mut stack);
                } else {
                    let (n, _, _) = stack.pop().unwrap();
                    let end = order.len() as u32;
                    pos.get_mut(&n).unwrap().1 = end;
                }
            }
        }
        // the root's place is set when it is entered
        for (i, n) in order.iter().enumerate() {
            pos.get_mut(n).unwrap().0 = i as u32;
        }
        if order.len() != pos.len() || up.keys().any(|c| !pos.contains_key(c)) {
            refuse(name, shards, store, perm, "a node is its own ancestor");
        }
        Tree { up, pos, order }
    }

    /// The node and every ancestor of it.
    pub fn and_up(&self, n: Val) -> Vec<Val> {
        let mut out = vec![n];
        let mut x = n;
        while let Some(&u) = self.up.get(&x) {
            out.push(u);
            x = u;
        }
        out
    }

    /// The node and every descendant of it.
    pub fn and_down(&self, n: Val) -> Vec<Val> {
        match self.pos.get(&n) {
            Some(&(a, b)) => self.order[a as usize..b as usize].to_vec(),
            None => vec![n],
        }
    }

    pub fn parent(&self, n: Val) -> Option<Val> {
        self.up.get(&n).copied()
    }

    /// Each pair (ancestor, descendant) of the closure that agrees with what is known.
    pub fn each(&self, p: Option<Val>, d: Option<Val>, mut f: impl FnMut(Val, Val)) {
        match (p, d) {
            (Some(p), Some(d)) => {
                if let (Some(&(a, b)), Some(&(x, _))) = (self.pos.get(&p), self.pos.get(&d)) {
                    if a < x && x < b {
                        f(p, d);
                    }
                }
            }
            (None, Some(d)) => {
                let mut x = d;
                while let Some(&u) = self.up.get(&x) {
                    f(u, d);
                    x = u;
                }
            }
            (Some(p), None) => {
                if let Some(&(a, b)) = self.pos.get(&p) {
                    for &d in &self.order[a as usize + 1..b as usize] {
                        f(p, d);
                    }
                }
            }
            (None, None) => {
                for &d in &self.order {
                    let mut x = d;
                    while let Some(&u) = self.up.get(&x) {
                        f(u, d);
                        x = u;
                    }
                }
            }
        }
    }
}

fn show(v: Val) -> String {
    let mut s = String::new();
    val::dict().show(v, &mut s);
    s
}
