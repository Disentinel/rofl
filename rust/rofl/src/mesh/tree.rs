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
    /// A change of the edges, in change `ov`: the parent and place each node it moved had before. A component it
    /// touched is laid out again at the end of `order`; its old range stays, read as before the change.
    old_up: HashMap<Val, Option<Val>>,
    old_pos: HashMap<Val, Option<(u32, u32)>>,
    ov: u64,
    /// Places of `order` no node holds any more.
    stale: usize,
    /// The pairs of the closure change `ov` took out and brought.
    pub gone: Vec<(Val, Val)>,
    pub come: Vec<(Val, Val)>,
    gone_set: std::collections::HashSet<(Val, Val), BuildHasherDefault<Spread2>>,
}

/// A pair hashed as the mix of its two values.
#[derive(Default)]
struct Spread2(u64);

impl Hasher for Spread2 {
    fn finish(&self) -> u64 {
        val::fin(self.0)
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!("a value is hashed as one word")
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = self.0.rotate_left(23) ^ v;
    }
}

/// A tree as shared by the workers: changed in place, by one of them, while no other reads it (`Tree::update`).
pub struct Shared(std::cell::UnsafeCell<Tree>, pub std::sync::Mutex<u64>);

unsafe impl Sync for Shared {}

impl Shared {
    pub fn new(t: Tree) -> Shared {
        Shared(std::cell::UnsafeCell::new(t), std::sync::Mutex::new(0))
    }
    pub fn get(&self) -> &Tree {
        unsafe { &*self.0.get() }
    }
    /// # Safety: only between layers, under the lock, every other worker waiting on it
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn get_mut(&self) -> &mut Tree {
        unsafe { &mut *self.0.get() }
    }
}

/// A promise broken refuses the world, loudly: worded as the current engine words it where the edges say how.
fn refuse(name: &str, shards: &[&Vec<Arrangement>], store: usize, perm: &[usize], how: &str) -> ! {
    let mut rows: Vec<Val> = Vec::new();
    let (pc, cc) = (perm.iter().position(|&x| x == 0).unwrap(), perm.iter().position(|&x| x == 1).unwrap());
    for sh in shards {
        for b in sh[store].batches() {
            for e in b.rows.chunks(2) {
                rows.extend([e[pc], e[cc]]);
            }
        }
    }
    match crate::mesh::world::broken(&[(name, 2, &rows)]) {
        Some(e) => super::quit(2, format!("refused: {e}")),
        None => super::quit(2, format!("refused: the tree {name} is broken: {how}")),
    }
}

impl Tree {
    /// The tree of the edges (child, parent) every shard holds; refused, loudly, where the edges are no forest.
    /// As before change `before` where it is Some.
    pub fn build(name: &str, shards: &[&Vec<Arrangement>], store: usize, perm: &[usize], before: Option<u64>) -> Tree {
        let mut up: HashMap<Val, Val> = HashMap::default();
        let mut kids: Vec<(Val, Val)> = Vec::new();
        for sh in shards {
            let (pc, cc) = (perm.iter().position(|&x| x == 0).unwrap(), perm.iter().position(|&x| x == 1).unwrap());
            for e in sh[store].held_rows(before) {
                {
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
        let mut t = Tree::over(up);
        if !t.lay_out(kids) {
            refuse(name, shards, store, perm, "a node is its own ancestor");
        }
        t
    }

    fn over(up: HashMap<Val, Val>) -> Tree {
        Tree { up, pos: HashMap::default(), order: Vec::new(), old_up: HashMap::default(), old_pos: HashMap::default(), ov: 0, stale: 0, gone: Vec::new(), come: Vec::new(), gone_set: Default::default() }
    }

    /// The tree of the edges (parent, child) of a world evaluated, whose promise held.
    pub fn of_edges<'a>(edges: impl Iterator<Item = &'a [Val]>) -> Tree {
        let kids: Vec<(Val, Val)> = edges.map(|e| (e[0], e[1])).filter(|(p, c)| ![*p, *c].contains(&crate::mesh::eval::any())).collect();
        let mut t = Tree::over(kids.iter().map(|&(p, c)| (c, p)).collect());
        t.lay_out(kids);
        t
    }

    pub fn nodes(&self) -> impl Iterator<Item = Val> + '_ {
        self.up.keys().copied()
    }

    /// Lays the components of edges `kids` (parent, child) out at the end of `order`; false where a node is its own
    /// ancestor.
    fn lay_out(&mut self, mut kids: Vec<(Val, Val)>) -> bool {
        let up = &self.up;
        let base = self.order.len();
        let mut n_nodes = 0usize;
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
        let order = &mut self.order;
        let pos = &mut self.pos;
        order.reserve(kids.len() + roots.len());
        pos.reserve(kids.len() + roots.len());
        let mut stack: Vec<(Val, u32, u32)> = Vec::new();
        for r in roots {
            let enter = |n: Val, order: &mut Vec<Val>, stack: &mut Vec<(Val, u32, u32)>| {
                let (a, b) = first.get(&n).copied().unwrap_or((0, 0));
                order.push(n);
                stack.push((n, a, b));
            };
            pos.insert(r, (order.len() as u32, 0));
            enter(r, order, &mut stack);
            n_nodes += 1;
            while let Some(top) = stack.last_mut() {
                if top.1 < top.2 {
                    let c = kids[top.1 as usize].1;
                    top.1 += 1;
                    pos.insert(c, (order.len() as u32, 0));
                    enter(c, order, &mut stack);
                    n_nodes += 1;
                } else {
                    let (n, _, _) = stack.pop().unwrap();
                    let end = order.len() as u32;
                    pos.get_mut(&n).unwrap().1 = end;
                }
            }
        }
        // every child laid out: none is its own ancestor
        n_nodes == roots_len(&first, up) + kids.len() && order.len() - base == n_nodes
    }

    /// The change whose pairs `gone` and `come` are.
    pub fn ov(&self) -> u64 {
        self.ov
    }

    fn at(&self, before: Option<u64>) -> bool {
        before.is_some_and(|e| e == self.ov && e > 0)
    }

    fn up_of(&self, n: Val, b: bool) -> Option<Val> {
        if b {
            if let Some(&o) = self.old_up.get(&n) {
                return o;
            }
        }
        self.up.get(&n).copied()
    }

    fn pos_of(&self, n: Val, b: bool) -> Option<(u32, u32)> {
        if b {
            if let Some(&o) = self.old_pos.get(&n) {
                return o;
            }
        }
        self.pos.get(&n).copied()
    }

    /// Whether the pair (ancestor, descendant) of the closure was taken out by the change now evaluated.
    pub fn went(&self, e: u64, p: Val, d: Val) -> bool {
        e == self.ov && self.gone_set.contains(&(p, d))
    }

    /// Change `e` of the edges: `out` taken out, `add` brought, each (child, parent). Each component either touches
    /// is laid out again; the pairs of the closure that went and came are kept in `gone` and `come`. Err where the
    /// edges are then no forest.
    pub fn update(&mut self, e: u64, out: &[(Val, Val)], add: &[(Val, Val)]) -> Result<(), String> {
        self.old_up.clear();
        self.old_pos.clear();
        self.gone.clear();
        self.come.clear();
        self.gone_set.clear();
        self.ov = e;
        if self.stale > self.order.len() / 2 {
            let kids: Vec<(Val, Val)> = self.up.iter().map(|(&c, &p)| (p, c)).collect();
            self.order.clear();
            self.pos.clear();
            self.stale = 0;
            if !self.lay_out(kids) {
                return Err("a node is its own ancestor".into());
            }
        }
        // the nodes of every component the change touches, as it stood
        let mut nodes: crate::mesh::HashSet<Val> = Default::default();
        let mut roots: crate::mesh::HashSet<Val> = Default::default();
        for &(c, p) in out.iter().chain(add) {
            for n in [c, p] {
                let mut r = n;
                while let Some(&u) = self.up.get(&r) {
                    r = u;
                }
                roots.insert(r);
                nodes.insert(n);
            }
        }
        for &r in &roots {
            if let Some(&(a, b)) = self.pos.get(&r) {
                nodes.extend(&self.order[a as usize..b as usize]);
                self.stale += (b - a) as usize;
            }
        }
        let gone_edges: Vec<(Val, Val)> = out.iter().copied().filter(|&(c, p)| self.up.get(&c) == Some(&p)).collect();
        for &(c, _) in &gone_edges {
            self.old_up.entry(c).or_insert(self.up.get(&c).copied());
            self.up.remove(&c);
        }
        let mut new_edges = Vec::new();
        for &(c, p) in add {
            match self.up.get(&c) {
                Some(&q) if q == p => continue,
                Some(&q) => return Err(format!("{} has two parents, {} and {}", show(c), show(q), show(p))),
                None => {}
            }
            self.old_up.entry(c).or_insert(None);
            self.up.insert(c, p);
            new_edges.push((c, p));
        }
        for &n in &nodes {
            self.old_pos.insert(n, self.pos.remove(&n));
        }
        let kids: Vec<(Val, Val)> = nodes.iter().filter_map(|&c| self.up.get(&c).map(|&p| (p, c))).collect();
        if !self.lay_out(kids) {
            return Err("a node is its own ancestor".into());
        }
        // a pair that went crosses an edge taken out, one that came an edge brought
        let mut seen: crate::mesh::HashSet<(Val, Val)> = Default::default();
        for &(c, p) in &gone_edges {
            for a in self.and_up(p, Some(e)) {
                for d in self.and_down(c, Some(e)) {
                    if seen.insert((a, d)) && !self.holds(a, d, None) {
                        self.gone.push((a, d));
                    }
                }
            }
        }
        seen.clear();
        for &(c, p) in &new_edges {
            for a in self.and_up(p, None) {
                for d in self.and_down(c, None) {
                    if seen.insert((a, d)) && !self.holds(a, d, Some(e)) {
                        self.come.push((a, d));
                    }
                }
            }
        }
        self.gone_set = self.gone.iter().copied().collect();
        Ok(())
    }

    fn holds(&self, p: Val, d: Val, before: Option<u64>) -> bool {
        let mut any = false;
        self.each(Some(p), Some(d), before, |_, _| any = true);
        any
    }

    /// The node and every ancestor of it.
    pub fn and_up(&self, n: Val, before: Option<u64>) -> Vec<Val> {
        let b = self.at(before);
        let mut out = vec![n];
        let mut x = n;
        while let Some(u) = self.up_of(x, b) {
            out.push(u);
            x = u;
        }
        out
    }

    /// The node and every descendant of it.
    pub fn and_down(&self, n: Val, before: Option<u64>) -> Vec<Val> {
        match self.pos_of(n, self.at(before)) {
            Some((a, b)) => self.order[a as usize..b as usize].to_vec(),
            None => vec![n],
        }
    }

    pub fn parent(&self, n: Val) -> Option<Val> {
        self.up.get(&n).copied()
    }

    /// Each pair (ancestor, descendant) of the closure that agrees with what is known.
    pub fn each(&self, p: Option<Val>, d: Option<Val>, before: Option<u64>, mut f: impl FnMut(Val, Val)) {
        let bv = self.at(before);
        match (p, d) {
            (Some(p), Some(d)) => {
                if let (Some((a, b)), Some((x, _))) = (self.pos_of(p, bv), self.pos_of(d, bv)) {
                    if a < x && x < b {
                        f(p, d);
                    }
                }
            }
            (None, Some(d)) => {
                let mut x = d;
                while let Some(u) = self.up_of(x, bv) {
                    f(u, d);
                    x = u;
                }
            }
            (Some(p), None) => {
                if let Some((a, b)) = self.pos_of(p, bv) {
                    for &d in &self.order[a as usize + 1..b as usize] {
                        f(p, d);
                    }
                }
            }
            (None, None) => {
                for (i, &d) in self.order.iter().enumerate() {
                    if self.stale > 0 && self.pos_of(d, bv).is_none_or(|(a, _)| a as usize != i) {
                        continue;
                    }
                    let mut x = d;
                    while let Some(u) = self.up_of(x, bv) {
                        f(u, d);
                        x = u;
                    }
                }
            }
        }
    }
}

/// The roots of a layout: parents that are no child.
fn roots_len(first: &HashMap<Val, (u32, u32)>, up: &HashMap<Val, Val>) -> usize {
    first.keys().filter(|p| !up.contains_key(p)).count()
}

fn show(v: Val) -> String {
    let mut s = String::new();
    val::dict().show(v, &mut s);
    s
}
