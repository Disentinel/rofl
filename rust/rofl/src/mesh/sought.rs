//! A PROOF SOUGHT WHEN IT IS ASKED: a world kept without its derivations is its rows alone. A why over it walks them as it
//! walks a world kept with derivations, and each fact's are found when the walk comes to it: every rule that
//! concludes it is read backwards from it (`Program::back`), over the rows where the image holds them, a relation
//! indexed by a key when one first asks it (`store::Late`).

use super::eval::{self, Cx, AXIOM, FOLDED};
use super::image::Image;
use super::plan::{Program, RRule, RawLit, B, RB, T};
use super::val;
use super::store::{Arrangement, Set, Sets, Shard};
use super::why::At;
use std::sync::{Arc, Mutex};

pub struct Sought<'a> {
    prog: &'a Program,
    sets: Vec<Set>,
    /// The relations whose rows are folded: an aggregate's cells, a lattice's closed values, a threshold's counts.
    folded: Vec<bool>,
    arrs: Vec<Arrangement>,
    pub at: Arc<At>,
    by: Mutex<By>,
    /// The relations read, whose rows are summed once the walk is over.
    read: Mutex<crate::mesh::HashSet<usize>>,
}

/// What the search holds between two facts, and the derivations of those found last.
struct By {
    cx: Cx,
    slots: Vec<u64>,
    found: crate::mesh::HashMap<(usize, usize), Vec<Vec<u64>>>,
}

// SAFETY: the pointers a `Cx` holds are to the rows of the solution at hand, and none is at hand between two facts
unsafe impl Send for By {}

const FOUND: usize = 1 << 12;

/// Why the derivations of a world can not be found from its rows, where they can not: said of the rules before the
/// world is evaluated, which then keeps them.
pub fn refused(rules: &[RRule], lattices: &[(String, usize, String)]) -> Option<String> {
    if let Some(l) = lattices.iter().find(|l| super::join::Join::of(&l.2).is_some()) {
        return Some(format!("the value of {}, a join, is told by its history", l.0));
    }
    let mut reads: crate::mesh::HashMap<&str, Vec<&str>> = Default::default();
    rules.iter().for_each(|r| read_by(&r.body, reads.entry(&r.head.rel).or_default()));
    let of: crate::mesh::HashMap<&str, &str> = lattices.iter().map(|l| (l.0.as_str(), l.2.as_str())).collect();
    for l in lattices {
        let mut under: crate::mesh::HashSet<&str> = Default::default();
        let mut todo = vec![l.0.as_str()];
        while let Some(x) = todo.pop() {
            todo.extend(reads.get(x).into_iter().flatten().copied().filter(|y| under.insert(y)));
        }
        for r in rules.iter().filter(|r| under.contains(r.head.rel.as_str())) {
            let reads = |b: &RB| {
                let mut of = Vec::new();
                read_by(std::slice::from_ref(b), &mut of);
                of.contains(&l.0.as_str())
            };
            if !r.body.iter().all(|b| !reads(b) || matches!(b, RB::Pos(a) if of.get(r.head.rel.as_str()) == Some(&l.2.as_str()) && moves_with(r, a))) {
                return Some(format!("the lattice {} is read as it stood inside its own recursion: {}", l.0, r.text));
            }
        }
    }
    // (an instance of an open answer is no row of its own)
    let open = |r: &&RRule| r.body.iter().any(|b| matches!(b, RB::Op(o, _, T::Const(c)) if o == "=" && *c == eval::any()));
    rules.iter().find(open).map(|r| format!("{} is answered for any value of a place", r.head.rel))
}

/// The relations `body` reads, each with its book.
fn read_by<'a>(body: &'a [RB], out: &mut Vec<&'a str>) {
    for b in body {
        match b {
            RB::Pos(a) | RB::Neg(a) => out.push(&a.rel),
            RB::Agg(a) => read_by(&a.body, out),
            RB::Op(..) => {}
        }
    }
}

/// Whether the value rule `r` gives a lattice moves with the one its premise `a` read, which nothing else of the rule
/// reads: carried as it is or with something added, or asked only to be there. A value since improved on then gave one since improved on too, so
/// what holds at the end follows from what does.
fn moves_with(r: &RRule, a: &RawLit) -> bool {
    let vars = |t: &T| {
        let mut vs = Vec::new();
        t.vars(&mut vs);
        vs
    };
    fn carried(t: &T, v: u16) -> bool {
        match t {
            T::Var(x) => *x == v,
            T::Func(f, xs) if xs.len() == 2 && val::dict().text(*f).as_deref() == Some("+") => xs.iter().any(|x| carried(x, v)),
            _ => false,
        }
    }
    let (Some(&T::Var(v)), Some(given)) = (a.args.last(), r.head.args.last()) else { return false };
    let made = r.body.iter().find_map(|b| match b {
        RB::Op(op, l @ T::Var(_), e) if op == "is" && l == given => Some(e),
        _ => None,
    });
    let mut all: Vec<u16> = r.head.args.iter().flat_map(vars).collect();
    r.body.iter().for_each(|b| super::plan::rb_vars(b, &mut all));
    // (read by the premise and given, no more; or read by it alone, whatever it is)
    match all.iter().filter(|&&x| x == v).count() {
        1 => true,
        2 => carried(made.unwrap_or(given), v),
        _ => false,
    }
}

impl<'a> Sought<'a> {
    /// The world `img` keeps, by this program, planned with its rules read backwards (`plan::BACK`).
    pub fn new(prog: &'a Program, img: &Image) -> Result<Sought<'a>, String> {
        let (sets, unknown) = super::resume::rows_in_place(prog, img)?;
        let shards = eval::shards(prog, 1);
        let mut sets = vec![sets];
        eval::rebuild(prog, &sets, &shards, 0, &[]);
        eval::rebuild_unknown(prog, &unknown, &shards, 0);
        let arrs = Arc::into_inner(shards).and_then(|mut s| s.pop()).and_then(|s| s.into_inner().ok()).ok_or("the rows are held elsewhere")?;
        let mut folded = vec![false; prog.rels.len()];
        prog.aggs.iter().for_each(|a| (folded[a.into], folded[a.read]) = (true, true));
        prog.rels.iter().filter_map(|r| r.fin).for_each(|f| folded[f] = true);
        prog.thrs.iter().for_each(|t| folded[t.cnt] = true);
        let by = By { cx: Cx::new(0, 1, prog), slots: vec![0; 64], found: Default::default() };
        Ok(Sought { prog, sets: sets.pop().unwrap(), folded, arrs, at: At::found(), by: Mutex::new(by), read: Default::default() })
    }

    /// Whether every row the search read is as it was written.
    pub fn whole(&self, img: &Image) -> bool {
        let mut rs: Vec<usize> = self.read.lock().unwrap().iter().copied().collect();
        rs.sort_by_key(|&r| std::cmp::Reverse(self.sets[r].rows.len()));
        img.whole_at(&rs)
    }

    /// Every derivation of row `i` of `rel`, the one it was first founded on first.
    fn seek(&self, by: &mut By, rel: usize, i: usize) -> Vec<Vec<u64>> {
        if self.folded[rel] {
            return vec![vec![FOLDED]];
        }
        let (prog, set) = (self.prog, &self.sets[rel]);
        let row = if set.w == 0 { &[][..] } else { set.row(i) };
        let f = eval::fid(rel, row);
        let rules = prog.back.get(rel).map_or(&[][..], |b| &b[..]);
        let mut out = Vec::new();
        if rules.is_empty() || prog.given.read().unwrap().contains(&f) {
            out.push((eval::GIVEN, vec![AXIOM]));
        }
        let mut read = self.read.lock().unwrap();
        if read.insert(rel) || !rules.is_empty() {
            for b in prog.rules.iter().filter(|r| r.head.rel == rel).flat_map(|r| &r.body) {
                match b {
                    B::Pos(a) | B::Neg(a) => _ = read.insert(prog.rels[a.rel].tree.map_or(a.rel, |t| prog.trees[t].of)),
                    B::Agg(ai, _) => _ = read.insert(prog.aggs[*ai].into),
                    B::Op(..) => {}
                }
            }
        }
        drop(read);
        by.cx.sought = Some(out);
        by.cx.hunt = Some(f);
        for t in rules.iter().flat_map(|b| &b.plans).flat_map(|&p| prog.plans[p].trees()) {
            prog.closure(t, &[Shard::Own(&self.sets)]);
        }
        eval::seek(prog, &[&self.arrs], &mut by.cx, rules, row, &mut by.slots);
        by.cx.hunt = None;
        let mut out = by.cx.sought.take().unwrap();
        // (only one of a recursion says which it was founded on)
        let on = set.first.as_ref().and_then(|x| x.get(i)).copied().unwrap_or(0);
        if let Some(k) = out.iter().position(|x| x.0 == on) {
            out[..=k].rotate_right(1);
        }
        let mut wits: Vec<Vec<u64>> = Vec::with_capacity(out.len());
        for (_, prems) in out {
            let wt = self.told(&prems);
            if !wits.contains(&wt) {
                wits.push(wt);
            }
        }
        wits
    }

    /// A derivation as the workers write it, each premise that is a row met by the walk from now on.
    fn told(&self, prems: &[u64]) -> Vec<u64> {
        if prems.len() == 1 {
            return prems.to_vec();
        }
        let mut wt = vec![0];
        for p in prems[1..].chunks_exact(3) {
            match p[0] {
                eval::ROW => {
                    let (rel, set) = (p[1] as usize, &self.sets[p[1] as usize]);
                    let i = if set.w == 0 { 0 } else { (p[2] as usize - set.rows.as_ptr() as usize) / (8 * set.w) };
                    let f = eval::fid(rel, if set.w == 0 { &[] } else { set.row(i) });
                    self.at.meet(f, (0, rel as u32, i as u32));
                    wt.push(f);
                }
                eval::NONE => wt.push(eval::NONE),
                _ => wt.extend_from_slice(p),
            }
        }
        wt[0] = prems[0] | ((wt.len() - 1) as u64) << 32;
        wt
    }
}

impl Sets for Sought<'_> {
    fn set(&self, rel: usize) -> &Set {
        &self.sets[rel]
    }

    fn len(&self) -> usize {
        self.sets.len()
    }

    fn wits(&self, rel: usize, i: usize) -> Vec<Vec<u64>> {
        let by = &mut *self.by.lock().unwrap();
        if let Some(w) = by.found.get(&(rel, i)) {
            return w.clone();
        }
        let wits = self.seek(by, rel, i);
        if by.found.len() == FOUND {
            by.found.clear();
        }
        by.found.insert((rel, i), wits.clone());
        wits
    }
}
