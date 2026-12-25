//! THE LAYERS OF A KEPT WORLD THAT NOTHING MOVED, TAKEN AS THEY ARE. What a relation holds follows from the facts
//! given of it, its rules, and what those read, down to the ground: a hash of all that is kept beside its rows. A run
//! of a world kept before gives its own relations the same hashes, takes from the file every relation whose hash is
//! the one kept, layers those below the rest, and evaluates the rest over them. It asks nothing of how the world was
//! kept, so it serves where a delta (mesh/resume.rs) does not: no derivation kept, rules come that read a lattice,
//! a world a wall stopped (its last layers are not whole and carry no hash).
//!
//! What a change reaches is more than what it moves: a number edited in one file reaches most of a model and moves a
//! handful of its relations. So where a layer of those evaluated again starts, the rows it reads are set against the
//! kept ones (`Again`), and where they are the same, and its rules and facts too, its rows are the kept ones.

use super::eval::{self, broken_key, fact_owner, fid, group_owner};
use super::ask::Told;
use super::image::Image;
use super::plan::{components, Program, B};
use super::resume::{self, Facts, Held};
use super::store::{Ins, Set};
use super::{val, world};

/// Why no relation of this world may be told whole by its hash alone, where it may not.
pub fn refused(prog: &Program) -> Option<&'static str> {
    if !prog.widen.is_empty() {
        return Some("it widens a lattice");
    }
    if !prog.ds.is_empty() {
        return Some("it folds a relation inside its own recursion");
    }
    if !prog.doms.is_empty() || prog.dominated_by.is_some() {
        return Some("it holds a dominance");
    }
    if prog.derived_by.is_some() {
        return Some("it reads its derivations as facts");
    }
    None
}

/// The relations that read each other, together, in the order they are derived: of each relation its component, of
/// each component its relations and those of others they read.
fn layout(prog: &Program) -> (Vec<usize>, Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let edges: Vec<(usize, usize, u32)> = prog.reads.iter().enumerate().filter(|(i, _)| !prog.unread.contains(i)).map(|(_, e)| *e).collect();
    // (a component is numbered after every one it reads)
    let comp = components(prog.rels.len(), &edges);
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); comp.iter().max().map_or(0, |c| c + 1)];
    for (r, &c) in comp.iter().enumerate() {
        of[c].push(r);
    }
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); of.len()];
    for &(h, b, _) in edges.iter().filter(|e| comp[e.0] != comp[e.1]) {
        below[comp[h]].push(b);
    }
    (comp, of, below)
}

/// Of each relation, the hash of what its rows follow from and that of its own rules and facts; 0 where that is not
/// its rules and facts alone.
pub fn sigs(prog: &Program, facts: &[(String, usize, Vec<u64>)]) -> Vec<Told> {
    let n = prog.rels.len();
    let name = |r: usize| prog.rels[r].name.as_str();
    let mut own: Vec<Vec<String>> = prog.rels.iter().map(|r| vec![format!("{}/{} {:?} {:?}", r.name, r.arity, r.lat, r.own)]).collect();
    for r in &prog.rules {
        let mut t = format!("{} {:?}", r.text, r.head.args);
        for b in &r.body {
            t.push_str(&match b {
                B::Pos(a) => format!(" +{}{:?}", name(a.rel), a.args),
                B::Neg(a) => format!(" -{}{:?}", name(a.rel), a.args),
                B::Op(o, x, y) => format!(" {o} {x:?} {y:?}"),
                B::Agg(i, a) => format!(" &{}{:?}", name(prog.aggs[*i].read), a),
            });
        }
        own[r.head.rel].push(t);
    }
    for a in &prog.aggs {
        own[a.into].push(format!("{} {} {} {:?} {:?} {:?} {:?} {} {} {}", a.op, name(a.of), a.group, a.empty, a.pct, a.desc, a.share, a.skip, a.params, a.exact));
    }
    // (a derivation through a walked closure names the tree by its place)
    for (i, t) in prog.trees.iter().enumerate() {
        own[t.rel].push(format!("tree {i} {} {} {}", name(t.of), t.edge, t.step));
    }
    for t in &prog.thrs {
        own[t.cnt].push(format!("at least {} {} {:?} {:?}", name(t.of), t.group, t.by, t.need));
    }
    if let Some(ps) = world::PROMISES.get() {
        for p in ps.iter() {
            for (r, o) in prog.rels.iter().zip(own.iter_mut()).filter(|(r, _)| p.of(&r.name, r.arity)) {
                o.push(format!("{} promises {p:?}", r.arity));
            }
        }
    }
    // (what the evaluation itself writes, or a rule above writes into, is said by no rule of its own)
    let mut told: Vec<bool> = prog.rels.iter().map(|r| !r.open && !r.name.starts_with("unknown[") && !r.name.starts_with("shrug[")).collect();
    if let Some(h) = prog.hole {
        told[h] = false;
    }
    let mut given = vec![(0u64, 0u64); n];
    for (f, a, rows) in facts {
        if let Some(&r) = prog.rel_ix.get(&(f.trim_start_matches('?').to_string(), *a)) {
            told[r] &= !f.starts_with('?') || rows.is_empty();
            let g = &mut given[r];
            g.0 += rows.len().checked_div(*a).unwrap_or(1) as u64;
            g.1 = rows.chunks((*a).max(1)).fold(g.1, |h, row| h.wrapping_add(val::hash_row(13, row)));
        }
    }
    let (comp, of, below) = layout(prog);
    let mut sum = vec![[0u64; 2]; of.len()];
    for c in 0..of.len() {
        if of[c].iter().any(|&r| !told[r]) {
            continue;
        }
        let mut said: Vec<String> = of[c].iter().flat_map(|&r| {
            own[r].sort_unstable();
            std::iter::once(format!("{:?}", given[r])).chain(own[r].drain(..)).collect::<Vec<_>>()
        }).collect();
        // (a component's relations are in no order of their own: each one's lines go together, by its name)
        said.sort_unstable();
        let mut words = Vec::new();
        said.iter().for_each(|t| resume::text(&mut words, t));
        sum[c][1] = val::hash_row(23, &words).max(1);
        let mut reads: Vec<u64> = below[c].iter().map(|&b| sum[comp[b]][0]).collect();
        if reads.contains(&0) {
            continue;
        }
        reads.sort_unstable();
        reads.dedup();
        reads.push(sum[c][1]);
        sum[c][0] = val::hash_row(17, &reads).max(1);
    }
    // (two relations of one component hold different rows: each is told by its name too)
    (0..n).map(|r| {
        let [all, own] = sum[comp[r]].map(|s| match s {
            0 => 0,
            s => {
                let mut w = vec![s];
                resume::text(&mut w, name(r));
                val::hash_row(19, &w).max(1)
            }
        });
        Told { all, own, sum: 0, unk: 0 }
    }).collect()
}

/// A world's layers taken from a kept one: its workers' sets, the relations left in the file, the layer the
/// evaluation goes on from, the relations it evaluates that rules conclude, and those that moved by themselves.
pub struct Taken {
    pub sets: Vec<Vec<Set>>,
    pub held: Vec<Held>,
    pub left: Vec<bool>,
    pub from: u64,
    pub again: Option<std::sync::Arc<Again>>,
    pub heads: Vec<usize>,
    pub roots: Vec<String>,
}

/// The relations of `img` this world would only derive again, layered below the rest of `prog` and placed in the
/// workers' sets; `whole`: something reads the sets after, so every relation is placed.
pub fn take(prog: &mut Program, img: &std::sync::Arc<Image>, workers: usize, whole: bool) -> Result<Taken, String> {
    if let Some(why) = refused(prog) {
        return Err(why.into());
    }
    let n = prog.rels.len();
    let mut kept: Vec<bool> = (0..n).map(|r| {
        let was = img.told_by(r, &prog.rels[r].name, prog.rels[r].arity);
        prog.sigs[r].all != 0 && was.all == prog.sigs[r].all && was.unk == 0
    }).collect();
    // (where it began: what is not as kept over nothing else that is not)
    let over: crate::mesh::HashSet<usize> = prog.reads.iter().filter(|e| !kept[e.1] && e.0 != e.1).map(|e| e.0).collect();
    let began: Vec<usize> = (0..n).filter(|r| !kept[*r] && !over.contains(r)).collect();
    if eval::trace() {
        for &r in &began {
            eprintln!("not as kept: {} ({:x}, kept {:x})", prog.rels[r].name, prog.sigs[r].all, img.told_by(r, &prog.rels[r].name, prog.rels[r].arity).all);
        }
    }
    // what is evaluated again takes everything layered above it along
    let mut above = vec![Vec::new(); n];
    for &(h, b, _) in &prog.reads {
        above[b].push(h);
    }
    let mut todo: Vec<usize> = (0..n).filter(|&r| !kept[r]).collect();
    while let Some(r) = todo.pop() {
        for &h in &above[r] {
            if std::mem::replace(&mut kept[h], false) {
                todo.push(h);
            }
        }
    }
    let ruled = |r: &usize| !prog.rels[*r].name.starts_with('$') && prog.rules.iter().any(|x| x.head.rel == *r);
    let mut heads: Vec<usize> = prog.rules.iter().map(|r| r.head.rel).filter(|&r| !prog.rels[r].name.starts_with('$')).collect();
    heads.sort_unstable();
    heads.dedup();
    heads.retain(|&r| !kept[r]);
    if prog.wit && !(0..n).any(|r| kept[r] && ruled(&r)) {
        return Err("no relation its rules derive is as it was".into());
    }
    let roots = began.iter().map(|&r| prog.rels[r].name.clone()).filter(|x| !x.starts_with('$') && !x.ends_with("[$kernel]")).collect();
    let from = prog.below(&kept);
    let prog = &*prog;
    let (sets, held) = if prog.wit { from_state(prog, img, workers, &kept)? } else { from_rows(prog, img, workers, &kept, from, whole) };
    let left = (0..n).map(|r| !prog.wit && !whole && kept[r] && prog.rels[r].tree.is_none() && !read_above(prog, r, from)).collect();
    let again = (!prog.wit).then(|| Again::new(prog, img, workers, &kept, whole)).flatten().map(std::sync::Arc::new);
    Ok(Taken { sets, held, left, from, again, heads, roots })
}

/// Whether a layer above `from` reads the rows of `r`.
fn read_above(prog: &Program, r: usize, from: u64) -> bool {
    prog.rels[r].last_read as u64 > from || prog.trees.iter().any(|t| t.of == r)
}

/// The sets of the workers of a world kept with its derivations, each relation in the place it had.
fn from_state(prog: &Program, img: &Image, workers: usize, kept: &[bool]) -> Result<(Vec<Vec<Set>>, Vec<Held>), String> {
    img.define_labelled();
    let ws = img.state().filter(|s| !s.is_empty()).ok_or("it was kept without its derivations")?;
    let resume::Kept { rels, rules, mut sets, mut held, .. } = resume::read(prog, ws, Some(img.state_in_place()))?;
    if sets.len() != workers || kept.iter().enumerate().any(|(r, &k)| k && rels.get(r).is_none_or(|x| x.0 != prog.rels[r].name || x.1 != prog.rels[r].arity)) {
        return Err("its workers or relations are placed otherwise".into());
    }
    let (rule_to, _) = resume::rules_to(prog, &rules);
    let lost = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|sc| {
        for (sh, h) in sets.iter_mut().zip(held.iter_mut()) {
            let (rule_to, lost) = (&rule_to, &lost);
            sc.spawn(move || {
                let was = std::mem::take(&mut h.founded);
                let mut old = std::mem::take(sh).into_iter();
                for (r, fresh) in eval::fresh_sets(prog).into_iter().enumerate() {
                    let old = old.next();
                    let Some(mut s) = old.filter(|_| kept[r]) else {
                        sh.push(fresh);
                        continue;
                    };
                    // (a layer that starts reads every row of a set: those a change took out are left behind)
                    if s.dead_n > 0 {
                        s = standing(&s, fresh, lost);
                    }
                    for i in 0..s.n {
                        // (what a change took out names the rules of a run before: nothing reads it)
                        let stands = !s.superseded(i);
                        let f = if was.is_empty() { 0 } else { fid(r, if s.w == 0 { &[] } else { s.row(i) }) };
                        let first = was.get(&f).copied();
                        s.map_rules(i, |w| {
                            let rule = w[0] & 0xffff_ffff;
                            let now = if rule == eval::AXIOM || rule == eval::FOLDED || rule == eval::REMOVED { rule } else {
                                rule_to.get(rule as usize).copied().flatten().map_or_else(|| {
                                    lost.fetch_or(stands, std::sync::atomic::Ordering::Relaxed);
                                    eval::REMOVED
                                }, |x| x as u64)
                            };
                            if first.is_some() && first == Some(broken_key(f, w)) {
                                let mut nw = w.to_vec();
                                nw[0] = nw[0] & !0xffff_ffff | now;
                                h.founded.insert(f, broken_key(f, &nw));
                            }
                            now
                        });
                    }
                    sh.push(s);
                }
            });
        }
    });
    if lost.into_inner() {
        return Err("a derivation of it is not found again".into());
    }
    let (folded, counts): (Vec<_>, Vec<_>) = held.iter_mut().map(|h| (std::mem::take(&mut h.folded), std::mem::take(&mut h.counts))).unzip();
    for ((rel, key), v) in folded.into_iter().flatten().filter(|x| kept.get(x.0 .0) == Some(&true)) {
        let Some(o) = group_owner(prog, rel, &key, workers) else { continue };
        held[o].folded.insert((rel, key), v);
    }
    for (h, c) in held.iter_mut().zip(counts) {
        h.counts = c.into_iter().filter(|x| kept.get(x.0 .0) == Some(&true)).collect();
    }
    Ok((sets, held))
}

/// The rows of `s` no change took out, with their derivations, put in `to`.
fn standing(s: &Set, mut to: Set, lost: &std::sync::atomic::AtomicBool) -> Set {
    for i in (0..s.n).filter(|&i| !s.dead(i)) {
        match to.insert(if s.w == 0 { &[] } else { s.row(i) }) {
            Ins::New(j) => s.witnesses(i).iter().for_each(|w| to.witness(j, w)),
            _ => lost.store(true, std::sync::atomic::Ordering::Relaxed),
        }
    }
    to
}

/// The sets of the workers of a world kept as rows alone: the rows of the relations the layers above read (a walked
/// closure holds none, its tree is made again of its edges).
pub fn from_rows(prog: &Program, img: &Image, workers: usize, kept: &[bool], from: u64, whole: bool) -> (Vec<Vec<Set>>, Vec<Held>) {
    let rows = img.rows_of(|_| true);
    let rows = &rows;
    let placed = |r: usize| kept[r] && prog.rels[r].tree.is_none() && (whole || read_above(prog, r, from));
    // (each row in its set, in the set's table, and in every arrangement of it)
    super::spill::ahead((0..prog.rels.len()).filter(|&r| placed(r)).map(|r| rows[r].rows.len() * 8 * (2 + prog.rels[r].stores.len())).sum());
    let sets = std::thread::scope(|sc| {
        let ts: Vec<_> = (0..workers).map(|me| sc.spawn(move || {
            let mut sets = eval::fresh_sets(prog);
            for (r, set) in sets.iter_mut().enumerate().filter(|(r, _)| placed(*r)) {
                let x = &rows[r];
                if x.arity == 0 {
                    if x.n > 0 && fact_owner(prog, r, &[], workers) == me {
                        set.insert(&[]);
                    }
                    continue;
                }
                for row in x.rows.chunks(x.arity).filter(|row| fact_owner(prog, r, row, workers) == me) {
                    set.insert(row);
                }
                if crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) {
                    set.freeze();
                }
            }
            sets
        })).collect();
        ts.into_iter().map(|t| t.join().expect("a worker's rows")).collect::<Vec<_>>()
    });
    (sets, vec![Held::default(); workers])
}

/// The facts of `facts` the relations evaluated again are given.
pub fn given(prog: &Program, facts: &mut Facts, from: u64) {
    facts.retain(|(n, a, _)| prog.rel_ix.get(&(n.trim_start_matches('?').to_string(), *a)).is_some_and(|&r| prog.rels[r].stratum as u64 > from));
}

/// THE LAYERS A CHANGE REACHES AND DOES NOT MOVE. Every relation is in a layer above all it reads, so as a layer starts
/// the rows it reads are whole: each worker adds the hash of its share of them, and the layer's relations are taken
/// from the kept world where those rows, its rules and its given facts are the kept ones. Kept without derivations
/// only: one names the rows it was made of by their places.
pub struct Again {
    pub img: std::sync::Arc<Image>,
    of: Vec<Vec<usize>>,
    below: Vec<Vec<usize>>,
    /// By layer: the components whose rules and facts are the kept ones, and the relations they read of the layer below.
    comps: Vec<Vec<usize>>,
    due: Vec<Vec<usize>>,
    /// Whether a component is taken: a lattice, a closure and a count are evaluated, for what is kept of them is less
    /// than an evaluation holds, and so is what met a hole, for the hole to be said.
    taken: Vec<bool>,
    /// Whether the rows of a relation are read after its layer.
    read: Vec<bool>,
    board: std::sync::Mutex<Board>,
    met: std::sync::Barrier,
}

#[derive(Default)]
struct Board {
    /// The relations that hold what the kept world does, and of those the ones taken from it.
    same: Vec<bool>,
    from: Vec<bool>,
    /// The rows of a relation, their hash, and that of what a hole left unknown of it.
    sums: crate::mesh::HashMap<usize, (usize, u64, u64)>,
}

/// What a hole left unknown of `r`, as a kept world tells it: 0 where no rule of it met one, else the hash of its rows.
pub fn unknown(prog: &Program, r: usize, sum: u64) -> u64 {
    if prog.met[r].load(std::sync::atomic::Ordering::Relaxed) { sum.wrapping_add(1).max(1) } else { 0 }
}

impl Again {
    fn new(prog: &Program, img: &std::sync::Arc<Image>, workers: usize, kept: &[bool], whole: bool) -> Option<Again> {
        let n = prog.rels.len();
        let (_, of, below) = layout(prog);
        let rows = |r: usize| {
            let x = &prog.rels[r];
            x.lat.is_none() && x.tree.is_none() && x.thr.is_none() && !x.open && !prog.thrs.iter().any(|t| t.cnt == r)
        };
        let own = |r: usize| prog.sigs[r].own != 0 && prog.sigs[r].own == img.told_by(r, &prog.rels[r].name, prog.rels[r].arity).own;
        let told = |r: usize| prog.sigs[r].own != 0 && img.told_by(r, &prog.rels[r].name, prog.rels[r].arity).own != 0;
        let (mut comps, mut due) = (vec![Vec::new(); prog.strata as usize + 1], vec![Vec::new(); prog.strata as usize + 1]);
        let mut asked = vec![false; n];
        if eval::trace() {
            of.iter().filter(|rs| !kept[rs[0]] && !rs.iter().all(|&r| own(r))).for_each(|rs| eprintln!("its own moved: {} {}", rs.len(), prog.rels[rs[0]].name));
        }
        for (c, rs) in of.iter().enumerate().filter(|(_, rs)| !kept[rs[0]] && rs.iter().all(|&r| own(r))) {
            let at = prog.rels[rs[0]].stratum;
            if !below[c].iter().all(|&b| kept[b] || told(b) && prog.rels[b].stratum < at) {
                if eval::trace() {
                    eprintln!("never as kept: {} for {:?}", prog.rels[rs[0]].name, below[c].iter().filter(|&&b| !(kept[b] || told(b) && prog.rels[b].stratum < at)).map(|&b| prog.rels[b].name.as_str()).collect::<Vec<_>>());
                }
                continue;
            }
            comps[at as usize].push(c);
            for &b in below[c].iter().filter(|&&b| !kept[b] && rows(b)) {
                if !std::mem::replace(&mut asked[b], true) {
                    due[prog.rels[b].stratum as usize + 1].push(b);
                }
            }
        }
        if comps.iter().all(|c| c.is_empty()) {
            return None;
        }
        Some(Again {
            img: std::sync::Arc::clone(img),
            taken: of.iter().map(|rs| rs.iter().all(|&r| rows(r) && img.told_at(r).unk == 0)).collect(),
            read: (0..n).map(|r| whole || read_above(prog, r, prog.rels[r].stratum as u64)).collect(),
            of,
            below,
            comps,
            due,
            board: std::sync::Mutex::new(Board { same: kept.to_vec(), from: vec![false; n], sums: Default::default() }),
            met: std::sync::Barrier::new(workers),
        })
    }

    /// Layer `s` starts: the relations of it taken from the kept world. Every worker comes here, all that is below
    /// the layer done.
    pub fn layer(&self, prog: &Program, s: u64, cx: &mut eval::Cx) -> Vec<usize> {
        let s = s as usize;
        if self.comps[s].is_empty() && self.due[s].is_empty() {
            return Vec::new();
        }
        for &r in &self.due[s] {
            let (n, h) = cx.sets[r].census();
            let mut b = self.board.lock().unwrap();
            let e = b.sums.entry(r).or_default();
            *e = (if cx.sets[r].w == 0 { e.0 | n } else { e.0 + n }, e.1.wrapping_add(h), e.2.wrapping_add(cx.usets[r].census_all()));
        }
        if self.met.wait().is_leader() {
            let mut b = self.board.lock().unwrap();
            let b = &mut *b;
            for &r in &self.due[s] {
                let ((n, h, u), was) = (b.sums[&r], self.img.told_at(r));
                b.same[r] |= (n, h, unknown(prog, r, u)) == (self.img.rows_at(r), was.sum, was.unk);
            }
            for &c in &self.comps[s] {
                if eval::trace() {
                    let moved: Vec<&str> = self.below[c].iter().filter(|&&r| !b.same[r]).map(|&r| self.img.name_at(r)).collect();
                    eprintln!("layer {s} {}: {}", self.img.name_at(self.of[c][0]), if moved.is_empty() { (if self.taken[c] { "taken" } else { "as kept, evaluated" }).into() } else { format!("moved by {}", moved.join(", ")) });
                }
                if self.below[c].iter().all(|&r| b.same[r]) {
                    self.of[c].iter().for_each(|&r| (b.same[r], b.from[r]) = (true, self.taken[c]));
                }
            }
        }
        self.met.wait();
        let b = self.board.lock().unwrap();
        self.comps[s].iter().flat_map(|&c| &self.of[c]).copied().filter(|&r| b.from[r]).inspect(|&r| {
            if !self.read[r] {
                cx.gone[r] = Some(if cx.me == 0 { (self.img.rows_at(r), self.img.told_at(r).sum) } else { (0, 0) });
            }
        }).collect()
    }

    /// Whether the rows of `r`, taken, are read by a layer above.
    pub fn read(&self, r: usize) -> bool {
        self.read[r]
    }

    /// The relations taken from the kept world as their layers started.
    pub fn from(&self) -> Vec<bool> {
        self.board.lock().unwrap().from.clone()
    }
}
