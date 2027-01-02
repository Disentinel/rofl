//! A declared tree with its closure (`tree parent(P, C) closure inside.`): the closure keeps no rows. It is read off
//! the tree's edges: up from a node by its one parent, down from a node as one range of the nodes in pre-order.

use crate::mesh::store::Arrangement;
use crate::mesh::val::{self, Val};
use hashbrown::HashTable;
use std::hash::{BuildHasherDefault, Hasher};

pub struct Tree {
    /// Its nodes in pre-order, and of each the place of its parent (`ROOT` where it has none) and the end of its subtree.
    order: Vec<Val>,
    up: Vec<u32>,
    end: Vec<u32>,
    /// The place of each node, by its value.
    at: HashTable<u32>,
    /// A change of the edges, in change `ov`: the place each node it moved had before. A component it touched is laid
    /// out again at the end of `order`; its old range stays, read as before the change.
    was: crate::mesh::HashMap<Val, Option<u32>>,
    ov: u64,
    /// Places of `order` no node holds any more.
    stale: usize,
    /// The pairs of the closure change `ov` took out and brought.
    pub gone: Vec<(Val, Val)>,
    pub come: Vec<(Val, Val)>,
    gone_set: std::collections::HashSet<(Val, Val), BuildHasherDefault<Spread2>>,
}

const ROOT: u32 = u32::MAX;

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
        sh[store].each(|e| rows.extend([e[pc], e[cc]]));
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
        let mut kids: Vec<(Val, Val)> = Vec::new();
        let (pc, cc) = (perm.iter().position(|&x| x == 0).unwrap(), perm.iter().position(|&x| x == 1).unwrap());
        let of: Vec<&Arrangement> = shards.iter().map(|sh| &sh[store]).collect();
        // (an edge open at an end is read beside the tree, `eval::tree_open`)
        Arrangement::held_of(&of, before, |e| kids.extend(Some((e[pc], e[cc])).filter(closed)));
        // (a promise broken refuses the world, loudly)
        Tree::over(kids).unwrap_or_else(|how| refuse(name, shards, store, perm, &how))
    }

    fn over(kids: Vec<(Val, Val)>) -> Result<Tree, String> {
        let mut t = Tree { order: Vec::new(), up: Vec::new(), end: Vec::new(), at: HashTable::new(), was: Default::default(), ov: 0, stale: 0, gone: Vec::new(), come: Vec::new(), gone_set: Default::default() };
        t.lay_out(kids).map(|()| t)
    }

    /// The tree of the edges (parent, child) of a world evaluated, whose promise held.
    pub fn of_edges<'a>(edges: impl Iterator<Item = &'a [Val]>) -> Tree {
        Tree::over(edges.map(|e| (e[0], e[1])).filter(closed).collect()).unwrap_or_else(|how| super::quit(2, format!("refused: a tree is broken: {how}")))
    }

    pub fn nodes(&self) -> impl Iterator<Item = Val> + '_ {
        (0..self.order.len()).filter(|&i| self.up[i] != ROOT && self.lives(i, false)).map(|i| self.order[i])
    }

    /// Whether the node at place `i` is there still.
    fn lives(&self, i: usize, b: bool) -> bool {
        self.stale == 0 || self.place(self.order[i], b) == Some(i as u32)
    }

    /// Lays the components of edges `kids` (parent, child) out at the end of `order`; Err where they are no forest.
    fn lay_out(&mut self, mut kids: Vec<(Val, Val)>) -> Result<(), String> {
        kids.sort_unstable();
        kids.dedup();
        let mut by_child: Vec<(Val, u32)> = kids.iter().zip(0..).map(|(k, i)| (k.1, i)).collect();
        by_child.sort_unstable();
        if let Some(w) = by_child.windows(2).find(|w| w[0].0 == w[1].0) {
            return Err(two_parents(w[0].0, kids[w[0].1 as usize].0, kids[w[1].1 as usize].0));
        }
        // the edges under each child, and those under a node that is no child
        let mut under = vec![(0u32, 0u32); kids.len()];
        let mut roots: Vec<(Val, u32, u32)> = Vec::new();
        let (mut i, mut of) = (0, 0);
        while i < kids.len() {
            let p = kids[i].0;
            let j = i + kids[i..].iter().take_while(|k| k.0 == p).count();
            of += by_child[of..].iter().take_while(|c| c.0 < p).count();
            match by_child.get(of).filter(|c| c.0 == p) {
                Some(c) => under[c.1 as usize] = (i as u32, j as u32),
                None => roots.push((p, i as u32, j as u32)),
            }
            i = j;
        }
        drop(by_child);
        let (base, more) = (self.order.len(), kids.len() + roots.len());
        if self.order.capacity() < base + more {
            let more = more + (base + more) / 16;
            self.order.reserve_exact(more);
            self.up.reserve_exact(more);
            self.end.reserve_exact(more);
        }
        let mut stack: Vec<(u32, u32, u32)> = Vec::new();
        for (r, a, b) in &roots {
            stack.push((self.enter(*r, ROOT), *a, *b));
            while let Some(top) = stack.last_mut() {
                if top.1 < top.2 {
                    let k = top.1 as usize;
                    top.1 += 1;
                    let up = top.0;
                    stack.push((self.enter(kids[k].1, up), under[k].0, under[k].1));
                } else {
                    self.end[top.0 as usize] = self.order.len() as u32;
                    stack.pop();
                }
            }
        }
        // (every child laid out: none is its own ancestor)
        if self.order.len() - base != more {
            return Err("a node is its own ancestor".into());
        }
        let order = &self.order;
        self.at.reserve(more, |&i| val::fin(order[i as usize]));
        for i in base..order.len() {
            self.at.insert_unique(val::fin(order[i]), i as u32, |&i| val::fin(order[i as usize]));
        }
        Ok(())
    }

    fn enter(&mut self, n: Val, up: u32) -> u32 {
        self.order.push(n);
        self.up.push(up);
        self.end.push(0);
        self.order.len() as u32 - 1
    }

    /// The change whose pairs `gone` and `come` are.
    pub fn ov(&self) -> u64 {
        self.ov
    }

    fn before(&self, before: Option<u64>) -> bool {
        before.is_some_and(|e| e == self.ov && e > 0)
    }

    /// The place of node `n`, as before the change where `b`.
    fn place(&self, n: Val, b: bool) -> Option<u32> {
        match self.was.get(&n).filter(|_| b) {
            Some(&was) => was,
            None => self.at.find(val::fin(n), |&i| self.order[i as usize] == n).copied(),
        }
    }

    fn up_of(&self, n: Val, b: bool) -> Option<Val> {
        let up = self.up[self.place(n, b)? as usize];
        (up != ROOT).then(|| self.order[up as usize])
    }

    fn pos_of(&self, n: Val, b: bool) -> Option<(u32, u32)> {
        self.place(n, b).map(|i| (i, self.end[i as usize]))
    }

    /// The ancestors of node `d`, the nearest first.
    fn above(&self, d: Val, b: bool) -> impl Iterator<Item = Val> + '_ {
        self.place(d, b).into_iter().flat_map(|i| self.ups(i))
    }

    /// Those of the node at place `i`.
    fn ups(&self, i: u32) -> impl Iterator<Item = Val> + '_ {
        let up = |i: u32| Some(self.up[i as usize]).filter(|&u| u != ROOT);
        std::iter::successors(up(i), move |&i| up(i)).map(|i| self.order[i as usize])
    }

    /// Whether the pair (ancestor, descendant) of the closure was taken out by the change now evaluated.
    pub fn went(&self, e: u64, p: Val, d: Val) -> bool {
        e == self.ov && self.gone_set.contains(&(p, d))
    }

    /// Change `e` of the edges: `out` taken out, `add` brought, each (child, parent). Each component either touches
    /// is laid out again; the pairs of the closure that went and came are kept in `gone` and `come`. Err where the
    /// edges are then no forest.
    pub fn update(&mut self, e: u64, out: &[(Val, Val)], add: &[(Val, Val)]) -> Result<(), String> {
        self.was.clear();
        self.gone.clear();
        self.come.clear();
        self.gone_set.clear();
        self.ov = e;
        if self.stale > self.order.len() / 2 {
            let kids = (0..self.order.len()).filter(|&i| self.up[i] != ROOT && self.lives(i, false)).map(|i| (self.order[self.up[i] as usize], self.order[i])).collect();
            *self = Tree { ov: e, ..Tree::over(kids)? };
        }
        // the nodes of every component the change touches, as it stood
        let mut nodes: crate::mesh::HashSet<Val> = Default::default();
        let mut roots: crate::mesh::HashSet<Val> = Default::default();
        for &(c, p) in out.iter().chain(add) {
            for n in [c, p] {
                roots.insert(self.above(n, false).last().unwrap_or(n));
                nodes.insert(n);
            }
        }
        for &r in &roots {
            if let Some((a, b)) = self.pos_of(r, false) {
                nodes.extend(&self.order[a as usize..b as usize]);
                self.stale += (b - a) as usize;
            }
        }
        let gone_edges: Vec<(Val, Val)> = out.iter().copied().filter(|&(c, p)| self.parent(c) == Some(p)).collect();
        let mut now: crate::mesh::HashMap<Val, Option<Val>> = gone_edges.iter().map(|&(c, _)| (c, None)).collect();
        let mut new_edges = Vec::new();
        for &(c, p) in add {
            match now.get(&c).copied().unwrap_or_else(|| self.parent(c)) {
                Some(q) if q == p => continue,
                Some(q) => return Err(two_parents(c, q, p)),
                None => {}
            }
            now.insert(c, Some(p));
            new_edges.push((c, p));
        }
        let kids = nodes.iter().filter_map(|&c| now.get(&c).copied().unwrap_or_else(|| self.parent(c)).map(|p| (p, c))).collect();
        for &n in &nodes {
            let held = self.at.find_entry(val::fin(n), |&i| self.order[i as usize] == n);
            self.was.insert(n, held.ok().map(|x| x.remove().0));
        }
        self.lay_out(kids)?;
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
        std::iter::once(n).chain(self.above(n, self.before(before))).collect()
    }

    /// The node and every descendant of it.
    pub fn and_down(&self, n: Val, before: Option<u64>) -> Vec<Val> {
        match self.pos_of(n, self.before(before)) {
            Some((a, b)) => self.order[a as usize..b as usize].to_vec(),
            None => vec![n],
        }
    }

    pub fn parent(&self, n: Val) -> Option<Val> {
        self.up_of(n, false)
    }

    /// Each pair (ancestor, descendant) of the closure that agrees with what is known.
    pub fn each(&self, p: Option<Val>, d: Option<Val>, before: Option<u64>, mut f: impl FnMut(Val, Val)) {
        let bv = self.before(before);
        match (p, d) {
            (Some(p), Some(d)) => {
                if let (Some((a, b)), Some((x, _))) = (self.pos_of(p, bv), self.pos_of(d, bv)) {
                    if a < x && x < b {
                        f(p, d);
                    }
                }
            }
            (None, Some(d)) => {
                self.above(d, bv).for_each(|u| f(u, d));
            }
            (Some(p), None) => {
                if let Some((a, b)) = self.pos_of(p, bv) {
                    for &d in &self.order[a as usize + 1..b as usize] {
                        f(p, d);
                    }
                }
            }
            (None, None) => {
                for i in (0..self.order.len()).filter(|&i| self.lives(i, bv)) {
                    let d = self.order[i];
                    if bv {
                        self.above(d, bv).for_each(|u| f(u, d));
                    } else {
                        self.ups(i as u32).for_each(|u| f(u, d));
                    }
                }
            }
        }
    }
}

fn two_parents(c: Val, q: Val, p: Val) -> String {
    format!("{} has two parents, {} and {}", show(c), show(q), show(p))
}

/// Whether an edge is open at neither end.
fn closed(e: &(Val, Val)) -> bool {
    ![e.0, e.1].contains(&crate::mesh::eval::any())
}

fn show(v: Val) -> String {
    let mut s = String::new();
    val::dict().show(v, &mut s);
    s
}
