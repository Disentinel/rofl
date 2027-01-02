//! A worker's share of the world. Per relation the facts it owns by their hash, each once; per arrangement the
//! facts whose key hashes to it, as batches sorted by the key and merged as they grow.

use crate::mesh::HashMap;
use crate::mesh::line::{self, Line};
use crate::mesh::dense::{Dense, Finder, Slot};
use crate::mesh::eval::{AXIOM, FOLDED};
use crate::mesh::form::{Forms, Moves, BRIEF};
use crate::mesh::pack::{Pack, WIDE};
use crate::mesh::plan::Ver;
use crate::mesh::val::Val;
use hashbrown::HashTable;
use std::sync::atomic::Ordering::Relaxed;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;

/// A hash taken as it is: the keys are hashes already.
#[derive(Default)]
pub struct Same(u64);

impl Hasher for Same {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!()
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = x;
    }
}

#[derive(Default, Clone)]
pub struct Set {
    pub w: usize,
    pub rows: Rows,
    pub n: usize,
    table: HashTable<u32>,
    /// The places of the rows read in place from a kept world's image, made when one is first looked for: a change
    /// looks in few of the relations a world holds.
    late: Option<std::sync::OnceLock<Places>>,
    late_n: usize,
    /// Those rows as the relation's arrangements find them, and the place of its first row there (`Late::rows`): one a
    /// join has made places for that tell a row from most others finds it here too.
    beside: Vec<(usize, Arc<Late>)>,
    beside_at: usize,
    beside_e: u8,
    /// THE TABLE SPILLED (mesh/spill.rs): past the memory wall the places the table held go to runs on disk, each
    /// [hash, place] sorted, merged as they grow; the table keeps only the rows come since. A row is looked for in
    /// the table, then by halving each run.
    frozen: Vec<Vec<[u64; 2]>>,
    /// Per row, its last derivation: 0 for none, `GIVEN` or `FOLD` for one that is said by that alone, else its place in
    /// `wits` and `SAID` more.
    heads: Halves,
    /// The derivations, in half words: the rule's form or the rule, whether it is `WHOLE` and whether one came `BEFORE`
    /// it; that one, as `heads` says it; then what the form keeps (mesh/form.rs), or where it is whole how many premise
    /// words follow and they.
    wits: Halves,
    pub forms: Arc<Forms>,
    /// How many derivations `wits` holds.
    wit_n: usize,
    /// Whether a derivation was unlinked from its row's chain, and lies in `wits` for nobody.
    unlinked: bool,
    /// The half words of its own in `wits` whose derivation is of no row any more: of one taken out, or unlinked.
    spent: usize,
    /// An order lattice: its order, and per key (every column but the last) the row of its value now.
    pub lat: Option<Order>,
    cells: HashTable<u32>,
    /// Per row of a lattice, the row its cell held before it (`u32::MAX` for none): every value a cell held.
    prev: Vec<u32>,
    /// The rows a change took out, by their place: a bit each.
    dead: Words,
    pub dead_n: usize,
    /// Per row, which derivation it stands on (eval::stand); 0 where it is not known. None where nothing asks.
    pub first: Option<Firsts>,
    /// The rows whose derivations came or went since it was asked, where what the cells are is told by them.
    pub touched: Option<Vec<u32>>,
    /// Its rows known by name alone, the rows themselves held until they were read as new: the stores of the relation
    /// hold them (`eval::Worker::by_name`).
    names: Option<Names>,
    /// Of a set told by name that is made whole again, its rows' `first`: 48 bits of a row's hash, then the number.
    told: Option<Vec<u64>>,
}

/// The names of the rows a set holds: 80 bits of hash, where a row has 64 a column and a place in the table besides. Of
/// 100 million rows two have one name once in 200 million worlds.
#[derive(Default, Clone)]
struct Names {
    of: Dense<Name>,
    /// The rows in all, but those open at a place, as `census` says it.
    sum: (usize, u64),
}

type Name = [u16; 5];

fn name(h: u64, row: &[Val]) -> Name {
    [h as u16, (h >> 16) as u16, (h >> 32) as u16, (h >> 48) as u16, crate::mesh::val::hash_row(11, row) as u16]
}

/// Per row of a set, a number of 16 bits, 0 where none was said: those of the rows of a kept world's image read there.
#[derive(Default, Clone)]
pub struct Firsts {
    /// Four to a word, the first of them the `skip`th, `n` in all; and what a change said of one of them since.
    kept: &'static [u64],
    skip: usize,
    n: usize,
    over: HashMap<usize, u16>,
    own: Vec<u16>,
}

impl Firsts {
    pub fn kept(words: &'static [u64], skip: usize, n: usize) -> Firsts {
        Firsts { kept: words, skip, n, ..Default::default() }
    }

    pub fn get(&self, i: usize) -> u16 {
        if i >= self.n {
            return self.own.get(i - self.n).copied().unwrap_or(0);
        }
        let k = self.skip + i;
        self.over.get(&i).copied().unwrap_or_else(|| (self.kept[k / 4] >> (16 * (k % 4))) as u16)
    }

    /// Those of the first `lent` rows, or none.
    fn upto(&self, lent: usize) -> Firsts {
        let n = self.n.min(lent);
        Firsts { kept: self.kept, skip: self.skip, n, over: self.over.iter().filter(|x| *x.0 < n).map(|x| (*x.0, *x.1)).collect(), own: (n..lent).map(|i| self.get(i)).collect() }
    }

    fn set(&mut self, i: usize, x: u16) {
        if i < self.n {
            self.over.insert(i, x);
            return;
        }
        let i = i - self.n;
        if self.own.len() <= i {
            self.own.resize(i + 1, 0);
        }
        self.own[i] = x;
    }
}

/// A fact given, an aggregate's fold: a derivation with nothing else to say.
const GIVEN: u32 = 1;
const FOLD: u32 = 2;
const SAID: u32 = 3;
const BEFORE: u32 = 1 << 31;
const WHOLE: u32 = 1 << 30;
/// The rules of the kernel (`AXIOM`, `FOLDED`, `REMOVED`), counted down from here.
const KERNEL: u32 = WHOLE - 1;

fn code_of(rule: u64) -> u32 {
    if rule > KERNEL as u64 { KERNEL - (AXIOM - rule) as u32 } else { rule as u32 }
}

fn rule_of(code: u32) -> u64 {
    if code > KERNEL - 3 { AXIOM - (KERNEL - code) as u64 } else { code as u64 }
}

/// Room in a column for `more` words: twice what it has while its relation is concluded; once that is `whole`, for what a
/// change brings, a sixteenth more, or a world that lives on holds twice what it needs.
fn roomier(of: &mut Vec<u64>, more: usize, whole: bool) {
    if whole {
        of.reserve_exact(more.max(of.len() / 16).max(64));
    } else {
        of.reserve(more);
    }
}

/// Half words, two to a word: those read in place from a kept world's image, what a change said of one of them since
/// (`over`), and after them its own. A derivation that comes copies none of the others.
#[derive(Default, Clone)]
struct Halves {
    lent: Words,
    lent_n: usize,
    over: HashMap<usize, u32>,
    own: Vec<u64>,
    n: usize,
}

fn put_half(w: &mut u64, i: usize, x: u32) {
    *w = *w & !(0xffff_ffff << (i % 2 * 32)) | (x as u64) << (i % 2 * 32);
}

impl Halves {
    fn of(words: Words) -> Halves {
        let n = words.len() * 2;
        match words {
            Words::Own(own) => Halves { n, own, ..Default::default() },
            lent => Halves { n, lent_n: n, lent, ..Default::default() },
        }
    }

    #[inline]
    fn get(&self, i: usize) -> u32 {
        if i >= self.lent_n {
            return (self.own[(i - self.lent_n) / 2] >> (i % 2 * 32)) as u32;
        }
        self.over.get(&i).copied().unwrap_or_else(|| (self.lent[i / 2] >> (i % 2 * 32)) as u32)
    }

    fn set(&mut self, i: usize, x: u32) {
        if i >= self.lent_n {
            return put_half(&mut self.own[(i - self.lent_n) / 2], i, x);
        }
        self.over.insert(i, x);
        // (more of them than a copy of them all takes)
        if self.over.len() > self.lent_n / 8 {
            *self = Halves { n: self.n, own: self.words().into_owned(), ..Default::default() };
        }
    }

    /// Room for `more` half words, its relation `whole` once (`roomier`).
    fn room(&mut self, more: usize, whole: bool) {
        let more = more / 2 + 1;
        if self.own.capacity() < self.own.len() + more {
            crate::mesh::spill::column(|| roomier(&mut self.own, more, whole));
        }
    }

    #[inline]
    fn push(&mut self, x: u32) {
        if self.n.is_multiple_of(2) {
            self.own.push(x as u64);
        } else {
            *self.own.last_mut().unwrap() |= (x as u64) << 32;
        }
        self.n += 1;
    }

    /// The word whose halves are at `i` and after it.
    fn word(&self, i: usize) -> u64 {
        self.get(i) as u64 | (self.get(i + 1) as u64) << 32
    }

    fn push_word(&mut self, x: u64) {
        self.push(x as u32);
        self.push((x >> 32) as u32);
    }

    /// How many words they take.
    fn len(&self) -> usize {
        self.lent.len() + self.own.len()
    }

    /// The words of the heap they take.
    fn held(&self) -> usize {
        self.own.capacity() + 2 * self.over.capacity()
    }

    /// All of them as words, one after the other: copied so where some are lent and something came since.
    fn words(&self) -> std::borrow::Cow<'_, [u64]> {
        if self.own.is_empty() && self.over.is_empty() {
            return (&self.lent[..]).into();
        }
        if self.lent_n == 0 {
            return (&self.own[..]).into();
        }
        let mut all = crate::mesh::spill::copy(self.len() * 8, || [&self.lent[..], &self.own].concat());
        self.over.iter().for_each(|(&i, &x)| put_half(&mut all[i / 2], i, x));
        all.into()
    }

    /// `words`, its own given and not copied.
    fn whole(self) -> Words {
        match (self.own.is_empty() && self.over.is_empty(), self.lent_n) {
            (true, _) => self.lent,
            (_, 0) => Words::Own(self.own),
            _ => Words::Own(self.words().into_owned()),
        }
    }
}

/// A set's words: its own, or read in place from a kept world's image or from the rows of the whole relation, its own
/// from the first change.
#[derive(Clone)]
pub enum Words {
    Own(Vec<u64>),
    Kept(&'static [u64]),
    Lent(Arc<Vec<u64>>, std::ops::Range<usize>),
}

/// Of a relation of the world evaluated: how many rows it holds, their hash in no order, and the rows themselves.
pub type Gathered = (usize, u64, Words);

impl From<Vec<u64>> for Words {
    fn from(v: Vec<u64>) -> Self {
        Words::Own(v)
    }
}

impl Default for Words {
    fn default() -> Self {
        Words::Own(Vec::new())
    }
}

impl std::ops::Deref for Words {
    type Target = [u64];
    #[inline]
    fn deref(&self) -> &[u64] {
        match self {
            Words::Own(v) => v,
            Words::Kept(s) => s,
            Words::Lent(v, r) => &v[r.clone()],
        }
    }
}

impl std::ops::DerefMut for Words {
    fn deref_mut(&mut self) -> &mut [u64] {
        self.vec()
    }
}

impl Words {
    /// Its own words, copied the first time from where they are read.
    pub fn vec(&mut self) -> &mut Vec<u64> {
        if !matches!(self, Words::Own(_)) {
            *self = Words::Own(crate::mesh::spill::copy(self.len() * 8, || self.to_vec()));
        }
        match self {
            Words::Own(v) => v,
            _ => unreachable!(),
        }
    }

    pub fn capacity(&self) -> usize {
        match self {
            Words::Own(v) => v.capacity(),
            _ => 0,
        }
    }
}

/// A set's rows, one after the other: those read in place from a kept world's image or from the rows of the whole
/// relation, and after them those that came since. A row that comes copies none of the others: an edit adds a few to
/// hundreds of relations, the largest of tens of millions.
#[derive(Default, Clone)]
pub struct Rows {
    lent: Words,
    lent_n: usize,
    own: Vec<u64>,
}

impl From<Words> for Rows {
    fn from(ws: Words) -> Rows {
        match ws {
            Words::Own(own) => Rows { own, ..Default::default() },
            lent => Rows { lent_n: lent.len(), lent, own: Vec::new() },
        }
    }
}

impl Rows {
    pub fn len(&self) -> usize {
        self.lent_n + self.own.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The first `k` words of row `i` of `w`.
    #[inline]
    fn key(&self, i: usize, w: usize, k: usize) -> &[u64] {
        let a = i * w;
        if a >= self.lent_n { &self.own[a - self.lent_n..a - self.lent_n + k] } else { &self.lent[a..a + k] }
    }

    #[inline]
    pub fn row(&self, i: usize, w: usize) -> &[u64] {
        self.key(i, w, w)
    }

    /// Those lent, then its own: each whole rows.
    pub fn parts(&self) -> [&[u64]; 2] {
        crate::mesh::image::sound(&self.lent);
        [&self.lent, &self.own]
    }

    pub fn words(&self) -> impl Iterator<Item = &u64> {
        self.parts().into_iter().flatten()
    }

    /// The place of the row that begins at `p`.
    pub fn place(&self, p: usize, w: usize) -> usize {
        let at = |s: &[u64]| p.checked_sub(s.as_ptr() as usize).map(|d| d / 8).filter(|&d| d < s.len());
        at(&self.lent).or_else(|| at(&self.own).map(|d| d + self.lent_n)).expect("a row of the set") / w
    }

    /// All of them where they lie one after the other: copied so where some are lent and some its own.
    pub fn whole(self) -> Words {
        crate::mesh::image::sound(&self.lent);
        if self.own.is_empty() {
            return self.lent;
        }
        if self.lent_n == 0 {
            return Words::Own(self.own);
        }
        Words::Own(crate::mesh::spill::copy(self.len() * 8, || self.parts().concat()))
    }
}

#[derive(Clone, Copy)]
pub enum Order {
    Min,
    Max,
    /// A boolean whose better value is this one: `true` for or, `false` for and.
    Bool(Val),
    /// A join: a contribution makes the cell the least value above both.
    Join(crate::mesh::join::Join),
}

impl Order {
    fn better(self, a: Val, b: Val) -> bool {
        match self {
            Order::Bool(top) => a == top && b != top,
            Order::Join(_) => false,
            Order::Max if brk!("lattice_max_stuck" => true; false) => false,
            Order::Min | Order::Max => {
                let (x, y) = match (crate::mesh::val::as_int(a), crate::mesh::val::as_int(b)) {
                    (Some(x), Some(y)) => (x as i128, y as i128),
                    _ => (a as i128, b as i128),
                };
                if matches!(self, Order::Min) || brk!("max" => true; false) { x < y } else { x > y }
            }
        }
    }
}

/// `n` places or names put in a run of their own on disk, the runs merged while the older is not more than twice the newer.
fn run_of(runs: &mut Vec<Vec<[u64; 2]>>, n: usize, of: impl Iterator<Item = [u64; 2]>) {
    let mut run: Vec<[u64; 2]> = crate::mesh::spill::column(|| Vec::with_capacity(n));
    run.extend(of);
    run.sort_unstable();
    crate::mesh::spill::TABLE_MOVED.fetch_add(run.len() as u64, std::sync::atomic::Ordering::Relaxed);
    runs.push(run);
    while runs.len() >= 2 && runs[runs.len() - 2].len() <= 2 * runs[runs.len() - 1].len() {
        let (b, a) = (runs.pop().unwrap(), runs.pop().unwrap());
        runs.push(crate::mesh::val::merged(&a, &b, crate::mesh::spill::column(|| Vec::with_capacity(a.len() + b.len()))));
    }
}

/// What an insert did: a new row, one held already (the same row, or the same value of a lattice's key), or a
/// lattice value worse than the one held.
pub enum Ins {
    New(usize),
    Held(usize),
    Worse,
}

impl Set {
    /// `row` put at the end of the rows: a column, which past the memory wall grows on disk.
    #[inline]
    fn grow(&mut self, row: &[Val]) {
        let (own, whole) = (&mut self.rows.own, self.late.is_some());
        if own.capacity() < own.len() + row.len() {
            crate::mesh::spill::column(|| roomier(own, row.len(), whole));
        }
        own.extend_from_slice(row);
    }

    /// Its columns (rows, derivations) given to `f`, which moves them to disk (`spill::sets`); one read in a kept
    /// world's image is there already.
    pub fn spill(&mut self, f: &mut dyn FnMut(&mut Vec<u64>)) {
        f(&mut self.rows.own);
        if let Some(t) = &mut self.told {
            f(t);
        }
        self.spill_derivations(f);
        self.freeze();
    }

    /// Its derivations alone given to `f`: a relation still read, and concluded no more.
    pub fn spill_derivations(&mut self, f: &mut dyn FnMut(&mut Vec<u64>)) {
        f(&mut self.heads.own);
        f(&mut self.wits.own);
    }

    pub fn new(w: usize) -> Set {
        Set { w, ..Default::default() }
    }

    /// A set told by the names of its rows.
    pub fn by_name(w: usize) -> Set {
        Set { w, names: Some(Names::default()), ..Default::default() }
    }

    /// The same, which says too on which derivation each row stands.
    pub fn by_name_told(w: usize) -> Set {
        Set { told: Some(Vec::new()), ..Set::by_name(w) }
    }

    pub fn told_by_name(&self) -> bool {
        self.names.is_some()
    }

    /// Whether `row` (`h`, its hash) is among the names: in the table, or in a run it spilled.
    fn named(&self, names: &Names, h: u64, row: &[Val]) -> bool {
        let x = name(h, row);
        names.of.find(h, |y| *y == x).is_some() || self.frozen.iter().rev().any(|run| run[by_hash(run, h)..].iter().take_while(|y| y[0] == h).any(|y| y[1] == x[4] as u64))
    }

    /// Where its table of names would hold `row` is brought near, to be looked at soon.
    #[inline]
    pub fn fetch(&self, row: &[Val]) {
        if let Some(names) = &self.names {
            names.of.fetch(crate::mesh::val::hash_row(0, row));
        }
    }

    /// The rows before `i` read no more: they go, once they are half of those held.
    pub fn read_upto(&mut self, i: usize) {
        let Rows { lent_n, own, .. } = &mut self.rows;
        let n = (i * self.w).saturating_sub(*lent_n);
        if self.names.is_none() || n * 2 < own.len() || n == 0 {
            return;
        }
        own.drain(..n);
        *lent_n += n;
        if own.capacity() > 4 * own.len().max(1 << 10) {
            own.shrink_to(2 * own.len());
        }
    }

    /// Every row it holds let go, but for their names where `ask` says they are asked for still.
    pub fn read_all(&mut self, ask: bool) {
        if !ask {
            *self = Set { told: self.told.take(), ..Set::by_name(self.w) };
        } else if self.names.is_none() {
            let mut named = Set::by_name(self.w);
            self.held().for_each(|row| {
                named.insert(row);
            });
            *self = named;
        }
        self.rows = Rows { lent_n: self.n * self.w, ..Default::default() };
    }

    pub fn lattice(w: usize, order: Order) -> Set {
        Set { w, lat: Some(order), ..Default::default() }
    }

    /// A set of rows that lie in a kept world's image, all of them held.
    pub fn in_place(w: usize, rows: &'static [u64], first: Option<Firsts>) -> Set {
        let n = rows.len() / w;
        Set { w, rows: Words::Kept(rows).into(), dead: Words::Kept(&[]), n, late: Some(Default::default()), late_n: n, first, ..Default::default() }
    }

    /// A set of rows all apart, none of them looked for yet.
    pub fn of_rows(w: usize, rows: Vec<Val>) -> Set {
        let n = rows.len() / w;
        Set { w, rows: Words::Own(rows).into(), n, late: Some(Default::default()), late_n: n, ..Default::default() }
    }

    /// Row `i` stands on the derivation `h` tells.
    pub fn stand(&mut self, i: usize, h: u16) {
        if let Some(f) = &mut self.first {
            f.set(i, h);
        }
        if let Some(x) = self.told.as_mut().filter(|_| i + 1 == self.n).and_then(|t| t.last_mut()) {
            *x = *x & !0xffff | h as u64;
        }
    }

    /// Which derivation each row stands on, from `was`, the set as it was told by name. Two rows told alike stand on
    /// none told.
    pub fn stand_as(&mut self, was: Set) {
        let Some(mut told) = was.told else { return };
        told.sort_unstable();
        let own = (0..self.n).map(|i| {
            let h = crate::mesh::val::hash_row(0, self.row(i)) & !0xffff;
            let at = told.partition_point(|&x| x < h);
            let alike = |k: usize| told.get(k).is_some_and(|&x| x & !0xffff == h);
            if alike(at) && !alike(at + 1) { told[at] as u16 } else { 0 }
        }).collect();
        self.first = Some(Firsts { own, ..Default::default() });
    }

    pub fn contains(&self, row: &[Val]) -> bool {
        if let Some(names) = &self.names {
            return self.named(names, crate::mesh::val::hash_row(0, row), row);
        }
        self.lookup(crate::mesh::val::hash_row(0, row), row).is_some()
    }

    /// The place of a row held (`h`, its hash): in the table, or in a run the table spilled.
    #[inline]
    fn lookup(&self, h: u64, row: &[Val]) -> Option<usize> {
        let w = self.w;
        let rows = &self.rows;
        if let Some(&i) = self.table.find(h, |&i| same(rows.row(i as usize, w), row)) {
            return Some(i as usize);
        }
        if let Some(late) = &self.late {
            let found = |i: &usize| *i < self.late_n && !bit(&self.dead, *i) && same(rows.row(*i, w), row);
            let beside = || self.beside.iter().find_map(|(_, l)| l.tight(row, self.beside_e));
            // (the rows of the image alone: those come since are in the table)
            let i = match late.get().is_none().then(beside).flatten() {
                Some((places, h)) => places.at(h).filter_map(|i| i.checked_sub(self.beside_at)).find(found),
                None => late.get_or_init(|| {
                    crate::mesh::image::sound(&rows.lent);
                    Places::of(self.late_n, 1, 0, |i, key| {
                        key.extend_from_slice(rows.row(i, w));
                        !bit(&self.dead, i)
                    })
                }).at(h).find(found),
            };
            if i.is_some() {
                return i;
            }
        }
        for run in self.frozen.iter().rev() {
            let mut k = by_hash(run, h);
            while k < run.len() && run[k][0] == h {
                let i = run[k][1] as usize;
                if !bit(&self.dead, i) && same(rows.row(i, w), row) {
                    return Some(i);
                }
                k += 1;
            }
        }
        None
    }

    /// The table's places put in a run on disk and the table let go (`spill::sets`); the runs merged while the
    /// older is not more than twice the newer. Only a table of `spill_min` bytes or more.
    pub fn freeze(&mut self) {
        let w = self.w;
        if let Some(names) = self.names.as_mut().filter(|x| x.of.bytes() >= crate::engine::spill_min()) {
            let of = std::mem::take(&mut names.of);
            run_of(&mut self.frozen, of.len(), of.iter().map(|x| [x.hash(), x[4] as u64]));
            return;
        }
        let place = |&i: &u32| [crate::mesh::val::hash_row(0, self.rows.row(i as usize, w)), i as u64];
        if self.late.as_ref().and_then(|t| t.get()).is_some_and(|t| t.bytes() >= crate::engine::spill_min()) && self.lat.is_none() {
            let of = self.late.take().and_then(std::sync::OnceLock::into_inner).unwrap();
            let mut run: Vec<[u64; 2]> = crate::mesh::spill::column(|| Vec::with_capacity(of.of.len()));
            run.extend(of.of.iter().filter(|&&i| !bit(&self.dead, i as usize)).map(place));
            run.sort_unstable();
            self.frozen.insert(0, run);
        }
        if self.table.capacity() * 5 < crate::engine::spill_min() || self.lat.is_some() {
            return;
        }
        let of = std::mem::take(&mut self.table);
        run_of(&mut self.frozen, of.len(), of.iter().map(place));
    }

    /// Its relation is whole: the room its columns grew by is given back, and its table, made again if a row is looked for.
    pub fn settle(&mut self) {
        let give_back = |v: &mut Vec<u64>| {
            if v.capacity() - v.len() > v.len() / 8 {
                crate::mesh::spill::column(|| v.shrink_to_fit());
            }
        };
        give_back(&mut self.rows.own);
        give_back(&mut self.heads.own);
        give_back(&mut self.wits.own);
        if !self.table.is_empty() && self.frozen.is_empty() {
            self.table = HashTable::new();
            self.late = Some(Default::default());
            self.late_n = self.n;
            self.beside.clear();
        }
    }

    /// The table of its rows in a kept world's image goes, made again if a row is looked for: nothing concludes the
    /// relation any more. What came since keeps its own.
    pub fn let_table_go(&mut self) {
        if let Some(t) = &mut self.late {
            *t = Default::default();
        }
    }

    /// An arrangement of its relation, by its store, whose rows are those of the image: this set is the `me`th of them.
    pub fn stand_beside(&mut self, st: usize, (late, me): &(Arc<Late>, usize), e: u64) {
        self.beside_e = e as u8;
        // (as many as its own table would find)
        let mine = late.rows[*me].0;
        if mine.len() != self.late_n * self.w || !std::ptr::eq(mine.as_ptr(), self.rows.lent.as_ptr()) {
            return;
        }
        self.beside_at = late.rows[..*me].iter().map(|r| r.0.len() / late.w).sum();
        match self.beside.iter_mut().find(|x| x.0 == st) {
            Some(x) => x.1 = Arc::clone(late),
            None => self.beside.push((st, Arc::clone(late))),
        }
    }

    /// Bytes of that table.
    pub fn late_bytes(&self) -> usize {
        self.late.as_ref().and_then(|t| t.get()).map_or(0, Places::bytes)
    }

    /// The rows in runs on disk, in all.
    pub fn frozen_n(&self) -> usize {
        self.frozen.iter().map(Vec::len).sum()
    }

    /// Whether row `i` was taken out by a change.
    pub fn dead(&self, i: usize) -> bool {
        bit(&self.dead, i)
    }

    pub fn dead_words(&self) -> &[u64] {
        &self.dead
    }

    /// Whether row `i` is no longer held: taken out by a change, or a lattice value since improved on.
    pub fn superseded(&self, i: usize) -> bool {
        if bit(&self.dead, i) {
            return true;
        }
        if self.lat.is_none() || brk!("lattice_no_retire" => true; false) {
            return false;
        }
        self.better(i).is_some()
    }

    /// The row a lattice cell went on to after row `i`, its last one, dead or not.
    pub fn better(&self, i: usize) -> Option<usize> {
        let (w, rows) = (self.w, &self.rows);
        self.lat?;
        let key = rows.key(i, w, w - 1);
        self.cells.find(crate::mesh::val::hash_row(2, key), |&j| same(rows.key(j as usize, w, w - 1), key)).map(|&j| j as usize).filter(|&j| j != i)
    }

    /// Bytes held: (rows, table).
    pub fn bytes(&self) -> (usize, usize) {
        let rows = if let Words::Lent(..) = self.rows.lent { self.rows.lent_n } else { 0 } + self.rows.own.capacity();
        (rows * 8 + self.wit_bytes() + self.told.as_ref().map_or(0, |t| t.capacity() * 8) + self.frozen_n() * 16, self.table.capacity() * 5 + self.late_bytes())
    }

    /// Bytes in the heap (not on disk): (columns, tables).
    pub fn heap(&self) -> (usize, usize) {
        let h = |v: &[u64], c: usize| if crate::engine::on_disk(v.as_ptr() as *const u8) { 0 } else { c * 8 };
        (h(&self.rows.own, self.rows.own.capacity()) + h(&self.heads.own, self.heads.held()) + h(&self.wits.own, self.wits.held()) + self.told.as_ref().map_or(0, |t| h(t, t.capacity())), self.places_bytes() + self.dead.capacity() * 8)
    }

    /// Bytes of what finds a row, in the heap.
    fn places_bytes(&self) -> usize {
        self.table.capacity() * 5 + self.late_bytes() + self.cells.capacity() * 5 + self.prev.capacity() * 4 + self.names.as_ref().map_or(0, |x| x.of.bytes())
    }

    /// Bytes held, in the heap or on disk, by what they are: the rows, their derivations, what finds a row.
    pub fn kinds(&self) -> [usize; 3] {
        [self.rows.own.capacity() * 8, self.wit_bytes() + self.told.as_ref().map_or(0, |t| t.capacity() * 8), self.places_bytes() + self.frozen_n() * 16]
    }

    /// How many words `put_words` puts.
    pub fn words(&self) -> usize {
        self.rows.len() + self.heads.len() + self.wits.len() + self.dead.len() + self.cells.len() + self.prev.len() + 9
    }

    pub fn wit_bytes(&self) -> usize {
        (self.heads.held() + self.wits.held()) * 8
    }

    /// How many derivations are kept.
    pub fn wit_n(&self) -> usize {
        self.wit_n
    }

    #[inline]
    fn touch(&mut self, i: usize) {
        if let Some(t) = &mut self.touched {
            t.push(i as u32);
        }
    }

    /// Row `i` was derived so (`w`: the rule, and its premises' ids or what its form keeps of them). Each derivation is
    /// found once: a layer's first pass reads only what no round of it brings as new.
    pub fn witness(&mut self, i: usize, w: &[u64]) {
        self.wit_n += 1;
        self.touch(i);
        if self.heads.n <= i {
            self.heads.room(i + 1 - self.heads.n, self.late.is_some());
            (self.heads.n..=i).for_each(|_| self.heads.push(0));
        }
        let (rule, before) = (w[0] & 0xffff_ffff, self.heads.get(i));
        let brief = w[0] & BRIEF != 0;
        if before == 0 && w.len() == 1 && (rule == AXIOM || rule == FOLDED) {
            return self.heads.set(i, if rule == AXIOM { GIVEN } else { FOLD });
        }
        // (a relation of one worker of 16 GB of derivations: more workers cut it)
        let at = u32::try_from(self.wits.n).ok().and_then(|n| n.checked_add(SAID)).unwrap_or_else(|| panic!("a worker holds more derivations of one relation than it can number: give the world more workers"));
        self.wits.room(3 + 2 * w.len(), self.late.is_some());
        self.wits.push(code_of(rule) | if brief { 0 } else { WHOLE } | if before > 0 { BEFORE } else { 0 });
        if before > 0 {
            self.wits.push(before);
        }
        if !brief {
            self.wits.push(w.len() as u32 - 1);
        }
        w[1..].iter().for_each(|&x| self.wits.push_word(x));
        self.heads.set(i, at);
    }

    /// The derivation `at` (as `heads` says it) of row `i`, whole: its rule and the ids of its premises.
    fn told(&self, i: usize, at: u32) -> Vec<u64> {
        if at < SAID {
            return vec![if at == GIVEN { AXIOM } else { FOLDED }];
        }
        let a = (at - SAID) as usize;
        let h = self.wits.get(a);
        let (code, from) = (h & !(WHOLE | BEFORE), a + 1 + (h & BEFORE != 0) as usize);
        let words = |from: usize, n: usize| (0..n).map(move |k| self.wits.word(from + 2 * k));
        if h & WHOLE == 0 {
            let form = self.forms[code as usize].as_ref().expect("a derivation told by its rule's form");
            let row = if self.w == 0 { &[][..] } else { self.row(i) };
            return form.whole(row, words(from, form.len()));
        }
        let n = self.wits.get(from) as usize;
        std::iter::once(rule_of(code) | (n as u64) << 32).chain(words(from + 1, n)).collect()
    }

    /// How many half words of its own the derivation `at` takes.
    fn length(&self, at: u32) -> usize {
        let Some(a) = at.checked_sub(SAID).map(|a| a as usize).filter(|&a| a >= self.wits.lent_n) else { return 0 };
        let h = self.wits.get(a);
        let from = 1 + (h & BEFORE != 0) as usize;
        from + if h & WHOLE == 0 { 2 * self.forms[(h & !BEFORE) as usize].as_ref().expect("a derivation told by its rule's form").len() } else { 1 + 2 * self.wits.get(a + from) as usize }
    }

    /// The derivation found before `at` of the same row.
    fn before(&self, at: u32) -> u32 {
        let a = at.saturating_sub(SAID) as usize;
        if at >= SAID && self.wits.get(a) & BEFORE != 0 { self.wits.get(a + 1) } else { 0 }
    }

    /// Where the derivations of row `i` are, the last first.
    fn places(&self, i: usize) -> impl Iterator<Item = u32> + '_ {
        let last = if i < self.heads.n { self.heads.get(i) } else { 0 };
        std::iter::successors((last > 0).then_some(last), |&at| Some(self.before(at)).filter(|&b| b > 0))
    }

    /// The rule of each derivation of row `i`.
    pub fn by(&self, i: usize) -> impl Iterator<Item = u64> + '_ {
        self.places(i).map(|at| {
            if at < SAID {
                return if at == GIVEN { AXIOM } else { FOLDED };
            }
            let h = self.wits.get((at - SAID) as usize);
            let code = h & !(WHOLE | BEFORE);
            if h & WHOLE == 0 { self.forms[code as usize].as_ref().expect("a derivation told by its rule's form").rule() } else { rule_of(code) }
        })
    }

    /// The derivations of every row named as `moves` says: its forms are the set's from here.
    pub fn move_rules(&mut self, moves: &Moves) {
        for i in (0..self.n).filter(|_| !moves.none()) {
            let mut at = self.places(i).next().unwrap_or(0);
            while at >= SAID {
                let a = (at - SAID) as usize;
                let h = self.wits.get(a);
                let code = h & !(WHOLE | BEFORE);
                let now = if h & WHOLE == 0 {
                    moves.code(code)
                } else {
                    code_of(moves.rule(rule_of(code)))
                };
                if now != code {
                    self.wits.set(a, h & (WHOLE | BEFORE) | now);
                }
                at = self.before(at);
            }
        }
        self.forms = Arc::clone(&moves.forms);
    }

    /// Each derivation of row `i`: the rule and premise ids.
    pub fn witnesses(&self, i: usize) -> Vec<Vec<u64>> {
        let mut out: Vec<_> = self.places(i).map(|at| self.told(i, at)).collect();
        out.reverse();
        out
    }

    /// Every row the cell of lattice row `i` held and still holds, the value now first.
    pub fn key_rows(&self, i: usize) -> Vec<usize> {
        let w = self.w;
        let rows = &self.rows;
        let key = rows.key(i, w, w - 1);
        let mut at = self.cells.find(crate::mesh::val::hash_row(2, key), |&j| same(rows.key(j as usize, w, w - 1), key)).map_or(u32::MAX, |&j| j);
        let mut out = Vec::new();
        while at != u32::MAX {
            if !bit(&self.dead, at as usize) {
                out.push(at as usize);
            }
            at = self.prev.get(at as usize).copied().unwrap_or(u32::MAX);
        }
        out
    }

    /// The row of a lattice cell's value now.
    pub fn cell_row(&self, key: &[Val]) -> Option<usize> {
        let w = self.w;
        let rows = &self.rows;
        self.cells.find(crate::mesh::val::hash_row(2, key), |&j| same(rows.key(j as usize, w, w - 1), key)).filter(|&&j| !bit(&self.dead, j as usize)).map(|&j| j as usize)
    }

    /// The derivations of row `i` that `keep` says still stand, asked from the last, the rest unlinked from its chain.
    pub fn retain_witnesses(&mut self, i: usize, mut keep: impl FnMut() -> bool) {
        let places: Vec<u32> = self.places(i).collect();
        let kept: Vec<u32> = places.iter().copied().filter(|_| keep()).collect();
        if kept.len() == places.len() {
            return;
        }
        self.wit_n -= places.len() - kept.len();
        self.unlinked = true;
        self.spent += places.iter().filter(|p| !kept.contains(p)).map(|&p| self.length(p)).sum::<usize>();
        self.touch(i);
        self.heads.set(i, kept.first().copied().unwrap_or(0));
        for (k, &p) in kept.iter().enumerate().filter(|x| *x.1 >= SAID) {
            let a = (p - SAID) as usize;
            // (one that came first has no place to say another before it, and none is)
            if self.wits.get(a) & BEFORE != 0 {
                self.wits.set(a + 1, kept.get(k + 1).copied().unwrap_or(0));
            }
        }
    }

    /// A lattice cell's value now.
    pub fn cell(&self, key: &[Val]) -> Option<Val> {
        let w = self.w;
        let rows = &self.rows;
        self.cells.find(crate::mesh::val::hash_row(2, key), |&j| same(rows.key(j as usize, w, w - 1), key)).filter(|&&j| !bit(&self.dead, j as usize)).map(|&j| rows.row(j as usize, w)[w - 1])
    }

    pub fn row(&self, i: usize) -> &[Val] {
        self.rows.row(i, self.w)
    }

    /// The place of `row`, where it is held.
    pub fn find(&self, row: &[Val]) -> Option<usize> {
        self.lookup(crate::mesh::val::hash_row(0, row), row)
    }

    /// Row `i` taken out: no longer found, its derivations dropped; the same row given again is a new one.
    pub fn kill(&mut self, i: usize) {
        let w = self.w;
        let rows = &self.rows;
        let h = crate::mesh::val::hash_row(0, rows.row(i, w));
        if let Ok(e) = self.table.find_entry(h, |&j| j as usize == i) {
            e.remove();
        }
        if i < self.heads.n {
            self.spent += self.places(i).map(|p| self.length(p)).sum::<usize>();
            self.heads.set(i, 0);
        }
        set_bit(self.dead.vec(), i);
        self.dead_n += 1;
        self.touch(i);
    }

    /// Its rows and those taken out, where both lie in a kept world's image as it was read.
    pub fn in_image(&self) -> Option<(&'static [u64], &'static [u64])> {
        match (&self.rows.lent, &self.dead) {
            (Words::Kept(r), Words::Kept(d)) if self.rows.own.is_empty() => Some((r, d)),
            _ => None,
        }
    }

    /// The hash of every row held in no order, an unknown place too.
    pub fn census_all(&self) -> u64 {
        self.held().fold(0, |h, row| h.wrapping_add(super::val::hash_row(7, row)))
    }

    /// How many rows it holds and a hash of them in no order; an answer open at a place is no fact.
    pub fn census(&self) -> (usize, u64) {
        if let Some(names) = &self.names {
            return names.sum;
        }
        if self.w == 0 {
            return ((self.n > self.dead_n) as usize, 0);
        }
        self.held().filter(|row| !row.contains(&super::eval::any())).fold((0, 0), |(n, h), row| (n + 1, h.wrapping_add(super::val::hash_row(7, row))))
    }

    /// The rows held, in the order they came.
    pub fn held(&self) -> impl Iterator<Item = &[Val]> {
        crate::mesh::image::sound(&self.rows.lent);
        (0..self.n).filter(|&i| !bit(&self.dead, i)).map(|i| if self.w == 0 { &[][..] } else { self.row(i) })
    }

    pub fn insert(&mut self, row: &[Val]) -> Ins {
        if let Some(Order::Join(j)) = self.lat {
            return self.contribute(j, row);
        }
        let w = self.w;
        let h = crate::mesh::val::hash_row(0, row);
        if let Some(names) = &self.names {
            // (which row it is nobody asks where no derivation is kept)
            if self.named(names, h, row) {
                return Ins::Held(usize::MAX);
            }
            self.grow(row);
            self.n += 1;
            if let Some(t) = &mut self.told {
                if t.len() == t.capacity() {
                    crate::mesh::spill::column(|| t.reserve(1));
                }
                t.push(h & !0xffff);
            }
            let names = self.names.as_mut().unwrap();
            names.of.insert(name(h, row));
            if !row.contains(&super::eval::any()) {
                names.sum = (names.sum.0 + 1, names.sum.1.wrapping_add(super::val::hash_row(7, row)));
            }
            return Ins::New(self.n - 1);
        }
        if let Some(i) = self.lookup(h, row) {
            return if self.superseded(i) { Ins::Worse } else { Ins::Held(i) };
        }
        let rows = &self.rows;
        let mut cell = None;
        if let Some(order) = self.lat {
            let key = &row[..w - 1];
            let hk = crate::mesh::val::hash_row(2, key);
            if let Some(&j) = self.cells.find(hk, |&j| same(rows.key(j as usize, w, w - 1), key)).filter(|&&j| !bit(&self.dead, j as usize)) {
                if !order.better(row[w - 1], rows.row(j as usize, w)[w - 1]) && brk!("lattice_keep_dominated" => false; true) || brk!("lattice_first_stays" => true; false) {
                    return Ins::Worse;
                }
            }
            cell = Some(hk);
        }
        Ins::New(self.push_row(row, h, cell))
    }

    /// A row not held yet, by its hash; in a cell, by the hash of its key, it stands before the one the cell held.
    fn push_row(&mut self, row: &[Val], h: u64, cell: Option<u64>) -> usize {
        let (w, i) = (self.w, self.n);
        self.grow(row);
        self.n += 1;
        let rows = &self.rows;
        self.table.insert_unique(h, i as u32, |&j| crate::mesh::val::hash_row(0, rows.row(j as usize, w)));
        if let Some(hk) = cell {
            let key = rows.key(i, w, w - 1);
            match self.cells.find_mut(hk, |&j| same(rows.key(j as usize, w, w - 1), key)) {
                Some(j) => {
                    let was = std::mem::replace(j, i as u32);
                    self.prev.resize(i + 1, u32::MAX);
                    self.prev[i] = was;
                }
                None => {
                    self.cells.insert_unique(hk, i as u32, |&j| crate::mesh::val::hash_row(2, rows.key(j as usize, w, w - 1)));
                }
            }
        }
        i
    }
}

/// The sets of one worker, read as a question walks them: held, or each made from a kept world's file when first
/// read (mesh/resume.rs `View`).
pub trait Sets: Sync {
    fn set(&self, rel: usize) -> &Set;
    fn len(&self) -> usize;
    /// The derivations of row `i` of `rel`.
    fn wits(&self, rel: usize, i: usize) -> Vec<Vec<u64>> {
        self.set(rel).witnesses(i)
    }
}

#[derive(Clone, Copy)]
pub enum Shard<'a> {
    Own(&'a [Set]),
    Lazy(&'a dyn Sets),
}

impl<'a> Shard<'a> {
    pub fn of(sets: &'a [Vec<Set>]) -> Vec<Shard<'a>> {
        sets.iter().map(|s| Shard::Own(s)).collect()
    }

    fn len(&self) -> usize {
        match self {
            Shard::Own(s) => s.len(),
            Shard::Lazy(l) => l.len(),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Set> + '_ {
        (0..self.len()).map(|r| &self[r])
    }

    /// The derivations of row `i` of `rel`: held, or found now (mesh/sought.rs).
    pub fn wits(&self, rel: usize, i: usize) -> Vec<Vec<u64>> {
        match self {
            Shard::Own(s) => s[rel].witnesses(i),
            Shard::Lazy(l) => l.wits(rel, i),
        }
    }
}

impl std::ops::Index<usize> for Shard<'_> {
    type Output = Set;
    fn index(&self, rel: usize) -> &Set {
        match self {
            Shard::Own(s) => &s[rel],
            Shard::Lazy(l) => l.set(rel),
        }
    }
}

impl Set {
    /// The set as it would be had it held no row but those it holds now, in the order they came, and no derivation but
    /// theirs, each as it is told; None where nothing it holds is left of a change.
    pub fn standing(&self) -> Option<Set> {
        if !self.left_over() || brk!("kept_keeps_what_went" => true; false) {
            return None;
        }
        Some(self.standing_past(0))
    }

    /// `standing`, its first `lent` rows left where they lie, those of them taken out marked so.
    fn standing_past(&self, lent: usize) -> Set {
        crate::mesh::image::sound(&self.rows.lent);
        let w = self.w;
        let dead: Vec<u64> = below(&self.dead, lent).collect();
        let gone = dead.iter().map(|x| x.count_ones() as usize).sum();
        let n = self.n - self.dead_n + gone;
        let more = n - lent;
        let words = more * w + n / 2 + self.wits.len();
        crate::mesh::spill::copy(words * 8, || {
            let mut to = Set { w, n, lat: self.lat, forms: Arc::clone(&self.forms), late: Some(Default::default()), late_n: if lent > 0 { lent } else { n }, ..Default::default() };
            if lent > 0 {
                (to.rows.lent, to.rows.lent_n) = (self.rows.lent.clone(), lent * w);
                (to.dead, to.dead_n) = (Words::Own(dead), gone);
            }
            to.rows.own.reserve_exact(more * w);
            // (the derivations an image holds stay there with its rows)
            let stay = lent > 0 && self.heads.lent_n >= lent && (self.wits.lent_n > 0 || self.wits.own.is_empty());
            if stay {
                to.unlinked = self.unlinked;
                for (to, of) in [(&mut to.heads, &self.heads), (&mut to.wits, &self.wits)] {
                    *to = Halves { lent: of.lent.clone(), lent_n: of.lent_n, n: of.lent_n, over: of.over.clone(), own: Vec::new() };
                }
                to.heads.over.retain(|&i, _| i < lent);
            }
            to.heads.own.reserve_exact((self.heads.n.min(n) + 1).saturating_sub(to.heads.n).div_ceil(2));
            to.wits.own.reserve_exact((self.wits.n - to.wits.n).saturating_sub(self.spent).div_ceil(2));
            let mut chain = Vec::new();
            if stay {
                let own = |i: usize| self.heads.get(i) as usize >= self.wits.lent_n + SAID as usize;
                self.heads.over.keys().filter(|&&i| i < lent && own(i)).for_each(|&i| self.chain_to(i, i, &mut to, &mut chain));
            }
            if let Some(f) = &self.first {
                to.first = Some(f.upto(lent));
            }
            // (of a lattice, where each row is now)
            let from = if stay && self.lat.is_none() { lent } else { 0 };
            let (mut now, mut next) = (Vec::new(), from);
            for i in from..self.n {
                let (stands, stays) = (!bit(&self.dead, i), i < lent);
                if self.lat.is_some() { now.push(if stands { next as u32 } else { u32::MAX }) }
                if !stands && !stays { continue }
                if !(stay && stays) && i < self.heads.n { self.chain_to(i, next, &mut to, &mut chain) }
                next += 1;
                if stays { continue }
                if w > 0 { to.rows.own.extend_from_slice(self.row(i)) }
                if let Some(f) = &self.first {
                    to.first.as_mut().expect("told of each row").own.push(f.get(i));
                }
            }
            self.cells_to(&now, &mut to);
            to.wit_n = if stay { self.wit_n } else { to.wit_n };
            to
        })
    }

    /// The words of it that are of no row it holds, and those it holds of its own: what it reads in an image is not
    /// counted, for it takes no memory there.
    pub fn worn(&self) -> (usize, usize) {
        let lent = self.rows.lent_n / self.w.max(1);
        let own = self.rows.own.len() + self.heads.own.len() + self.wits.own.len();
        if !self.left_over() {
            return (0, own);
        }
        let gone = self.dead_n - below(&self.dead, lent).map(|x| x.count_ones() as usize).sum::<usize>();
        (gone * self.w + gone.min(self.heads.own.len() * 2) / 2 + self.spent / 2, own)
    }

    /// The set made anew of what stands, the rows it reads in an image left there. Every row after those may have
    /// another place from here.
    pub fn renew(&mut self) {
        let lent = self.rows.lent_n / self.w.max(1);
        let mut to = self.standing_past(lent);
        if lent > 0 {
            // (what finds the rows of the image stays, and the table is of those come since)
            if self.late_n == lent && self.frozen.is_empty() {
                to.late = self.late.take();
            }
            (to.beside, to.beside_at, to.beside_e) = (std::mem::take(&mut self.beside), self.beside_at, self.beside_e);
            let (w, rows) = (self.w, &to.rows);
            let hash = |&i: &u32| crate::mesh::val::hash_row(0, rows.row(i as usize, w));
            to.table.reserve(to.n - lent, hash);
            (lent as u32..to.n as u32).for_each(|i| _ = to.table.insert_unique(hash(&i), i, hash));
        } else if to.n > 0 && (!self.table.is_empty() || self.late.as_ref().is_some_and(|l| l.get().is_some())) {
            // (what finds its rows made now, not by the next change)
            to.find(to.row(0));
        }
        *self = to;
    }

    /// Whether it holds rows, or derivations, that a change took out.
    pub fn left_over(&self) -> bool {
        self.dead_n > 0 || self.unlinked
    }

    /// The derivations of row `i`, first to last, put in `to` as its row `j`'s; those an image holds are there already where
    /// `to` reads it.
    fn chain_to(&self, i: usize, j: usize, to: &mut Set, chain: &mut Vec<u32>) {
        let mut last = 0;
        chain.clear();
        chain.extend(self.places(i));
        to.wit_n += chain.len();
        for &at in chain.iter().rev() {
            if at < SAID || ((at - SAID) as usize) < to.wits.lent_n {
                last = at;
                continue;
            }
            let a = (at - SAID) as usize;
            let h = self.wits.get(a);
            let from = a + 1 + (h & BEFORE != 0) as usize;
            let len = if h & WHOLE == 0 { 2 * self.forms[(h & !BEFORE) as usize].as_ref().expect("a derivation told by its rule's form").len() } else { 1 + 2 * self.wits.get(from) as usize };
            let now = to.wits.n as u32 + SAID;
            to.wits.push(h & !BEFORE | if last > 0 { BEFORE } else { 0 });
            if last > 0 { to.wits.push(last) }
            (from..from + len).for_each(|k| to.wits.push(self.wits.get(k)));
            last = now;
        }
        (to.heads.n..=j).for_each(|_| to.heads.push(0));
        to.heads.set(j, last);
    }

    /// The cells of a lattice in `to`, whose rows are where `now` says: each at the last value it held that stands.
    fn cells_to(&self, now: &[u32], to: &mut Set) {
        let w = self.w;
        let stands = |mut j: u32| {
            while j != u32::MAX && now[j as usize] == u32::MAX {
                j = self.prev.get(j as usize).copied().unwrap_or(u32::MAX);
            }
            j
        };
        let Set { cells, rows, prev, .. } = to;
        for &j in self.cells.iter() {
            let mut j = stands(j);
            if j == u32::MAX { continue }
            let i = now[j as usize];
            cells.insert_unique(crate::mesh::val::hash_row(2, rows.key(i as usize, w, w - 1)), i, |&j| crate::mesh::val::hash_row(2, rows.key(j as usize, w, w - 1)));
            while j != u32::MAX {
                let before = stands(self.prev.get(j as usize).copied().unwrap_or(u32::MAX));
                if before != u32::MAX {
                    let i = now[j as usize] as usize;
                    if prev.len() <= i { prev.resize(i + 1, u32::MAX) }
                    prev[i] = now[before as usize];
                }
                j = before;
            }
        }
    }

    /// Its state as words, for a world kept to be taken on by delta (mesh/resume.rs): the rows, the derivations, the
    /// rows taken out. The tables are made again from the rows.
    /// Each piece is handed to `put` as it comes.
    pub fn put_words(&self, put: &mut dyn FnMut(&[u64])) {
        // (each piece is summed as it is put, so the rows are put as one)
        let rows = self.rows.parts();
        let rows = if rows[0].is_empty() || rows[1].is_empty() { std::borrow::Cow::from(rows[rows[0].is_empty() as usize]) } else { crate::mesh::spill::copy(self.rows.len() * 8, || rows.concat()).into() };
        for v in [&rows[..], &self.heads.words(), &self.wits.words(), &self.dead[..]] {
            put(&[v.len() as u64]);
            put(v);
        }
        put(&[self.n as u64, self.wit_n as u64, self.dead_n as u64]);
        // a lattice's cells as they stand, a dead value too, and each value's one before
        let cells: Vec<u64> = self.cells.iter().map(|&j| j as u64).collect();
        for v in [cells, self.prev.iter().map(|&j| j as u64).collect()] {
            put(&[v.len() as u64]);
            put(&v);
        }
    }

    /// The pieces `put_words` puts, the set's own words given and not copied: its tables go.
    pub fn into_words(self) -> Vec<Words> {
        let row = |v: Vec<u64>| Words::Own(v);
        let mut out = Vec::with_capacity(13);
        let cells = row(self.cells.iter().map(|&j| j as u64).collect());
        drop(self.cells);
        for v in [self.rows.whole(), self.heads.whole(), self.wits.whole(), self.dead] {
            out.extend([row(vec![v.len() as u64]), v]);
        }
        out.push(row(vec![self.n as u64, self.wit_n as u64, self.dead_n as u64]));
        for v in [cells, row(self.prev.iter().map(|&j| j as u64).collect())] {
            out.extend([row(vec![v.len() as u64]), v]);
        }
        out
    }

    /// The pieces `put_words` put at the head of `ws`, each as it was put.
    pub fn pieces(ws: &[u64]) -> Option<Vec<std::ops::Range<usize>>> {
        let mut out = Vec::with_capacity(15);
        let mut at = 0;
        for k in 0..6 {
            if k == 4 {
                out.push(at..at + 3);
                at += 3;
            }
            let n = *ws.get(at)? as usize;
            out.extend([at..at + 1, at + 1..at + 1 + n]);
            at += 1 + n;
        }
        (at <= ws.len()).then_some(out)
    }

    /// The state `words` wrote, read into this set (made for its relation, empty): returns the words read.
    pub fn read_words(&mut self, ws: &[u64]) -> Option<usize> {
        let n = self.read(ws, |v| Words::Own(v.to_vec()));
        self.late_n = self.n;
        self.late = Some(Default::default());
        n
    }

    /// The same, its words left where they lie in a kept world's image until a change moves them.
    pub fn read_mapped(&mut self, ws: &'static [u64]) -> Option<usize> {
        let n = self.read(ws, Words::Kept);
        self.late_n = self.n;
        self.late = Some(Default::default());
        n
    }

    /// The same, its words read where they lie in a kept world's image: a set only walked, as a why walks it, finds
    /// no row by its value.
    pub fn read_kept(&mut self, ws: &'static [u64]) -> Option<usize> {
        self.read(ws, Words::Kept)
    }

    fn read<'w>(&mut self, ws: &'w [u64], words: impl Fn(&'w [u64]) -> Words) -> Option<usize> {
        let mut at = 0;
        let take = |at: &mut usize| -> Option<Words> {
            let n = *ws.get(*at)? as usize;
            let v = words(ws.get(*at + 1..*at + 1 + n)?);
            *at += 1 + n;
            Some(v)
        };
        self.rows = take(&mut at)?.into();
        self.heads = Halves::of(take(&mut at)?);
        self.wits = Halves::of(take(&mut at)?);
        self.dead = take(&mut at)?;
        let [n, wit_n, dead_n] = [*ws.get(at)?, *ws.get(at + 1)?, *ws.get(at + 2)?];
        (self.n, self.wit_n, self.dead_n) = (n as usize, wit_n as usize, dead_n as usize);
        if self.rows.len() != self.n * self.w {
            return None;
        }
        at += 3;
        let w = self.w;
        let cells = take(&mut at)?;
        self.prev = take(&mut at)?.iter().map(|&j| j as u32).collect();
        if self.lat.is_some() {
            let rows = &self.rows;
            for &i in cells.iter() {
                let i = i as usize;
                let key = (i < self.n).then(|| rows.key(i, w, w - 1))?;
                self.cells.insert_unique(crate::mesh::val::hash_row(2, key), i as u32, |&j| crate::mesh::val::hash_row(2, rows.key(j as usize, w, w - 1)));
            }
        } else if !cells.is_empty() {
            return None;
        }
        Some(at)
    }
}

impl Set {
    /// A join's contribution: the cell's value joined with it, a new row when that is above the value held. A
    /// contribution off the carrier is held as it is, for the close to hole its cell.
    fn contribute(&mut self, j: crate::mesh::join::Join, row: &[Val]) -> Ins {
        let w = self.w;
        let key = &row[..w - 1];
        let hk = crate::mesh::val::hash_row(2, key);
        let rows = &self.rows;
        let at = self.cells.find(hk, |&i| same(rows.key(i as usize, w, w - 1), key)).copied().filter(|&i| !bit(&self.dead, i as usize));
        let old = at.map(|i| rows.row(i as usize, w)[w - 1]);
        let v = match old {
            None => crate::mesh::join::value(j, row[w - 1]).unwrap_or(row[w - 1]),
            Some(o) => match crate::mesh::join::join(j, o, row[w - 1]) {
                // below the value: held by it, a contribution of its own
                Some(v) if v == o => return Ins::Held(at.unwrap() as usize),
                Some(v) => v,
                // off the carrier: held as it is, whichever came first, for the close to hole its cell
                None if crate::mesh::join::value(j, row[w - 1]).is_none() => row[w - 1],
                None => return Ins::Worse,
            },
        };
        let mut r = key.to_vec();
        r.push(v);
        self.insert_cell(&r, hk)
    }

    fn insert_cell(&mut self, row: &[Val], hk: u64) -> Ins {
        let h = crate::mesh::val::hash_row(0, row);
        if let Some(i) = self.lookup(h, row) {
            return if self.superseded(i) { Ins::Worse } else { Ins::Held(i) };
        }
        Ins::New(self.push_row(row, h, Some(hk)))
    }
}

/// The keys an arrangement holds by one key length, in all its batches, as a Bloom filter of a cache line a key: a
/// look for a key not there costs one line read, not a probe of every batch's index. Grown to twice the keys when
/// they pass what it was made for; a key taken out stays in it, read then as any key it holds by chance.
#[derive(Default)]
pub struct Keys {
    lines: Vec<[u64; 8]>,
    n: usize,
}

impl Keys {
    #[inline]
    fn line(&self, h: u64) -> usize {
        (((h >> 32) * self.lines.len() as u64) >> 32) as usize
    }

    #[inline]
    fn bits(h: u64) -> [u32; 4] {
        let x = h.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        [(x >> 55) as u32, (x >> 46) as u32 & 511, (x >> 37) as u32 & 511, (x >> 28) as u32 & 511]
    }

    #[inline]
    fn fetch(&self, h: u64) {
        if !self.lines.is_empty() {
            crate::mesh::dense::prefetch(&self.lines[self.line(h)]);
        }
    }

    #[inline]
    pub fn may(&self, h: u64) -> bool {
        if self.lines.is_empty() {
            return true;
        }
        let l = &self.lines[self.line(h)];
        Self::bits(h).iter().all(|&b| l[b as usize / 64] >> (b % 64) & 1 == 1)
    }

    fn add(&mut self, h: u64) {
        let i = self.line(h);
        let l = &mut self.lines[i];
        for b in Self::bits(h) {
            l[b as usize / 64] |= 1 << (b % 64);
        }
    }

    /// Room for `n` keys at about 12 bits each.
    fn of(n: usize) -> Keys {
        Keys { lines: vec![[0; 8]; n.div_ceil(42).max(1)], n: 0 }
    }

    fn room(&self) -> usize {
        self.lines.len() * 42
    }
}

#[derive(Clone)]
pub struct Batch {
    pub tag: u64,
    /// The rows one after the other; empty where they are many and lie `packed`.
    rows: Vec<Val>,
    packed: Option<Box<Pack>>,
    /// The rows a change took out, a bit each: before the change now evaluated, and in it (`dying_e`), which what
    /// it reads as before it still sees.
    dead: Vec<u64>,
    dying: Vec<u64>,
    dying_e: u64,
    /// Per key length the arrangement is read by, where each key's rows begin, by the hash of the key; empty where
    /// the rows lie on disk (`spill`), read by halving them instead. A length with few rows to a key of the one before it
    /// has no index of its own: its row is looked for from where the shorter key begins (`Finder::via`).
    index: Vec<Finder>,
    indexed: bool,
    /// Of a large batch, where the rows of each first value begin: in place of an index of keys of one column, and of
    /// longer ones where few rows begin alike (`BY_LINE`).
    line: Line,
    /// Every `FENCE`th row of a batch without an index, in the heap: the halving ends in the one run of rows it names
    /// and reads no page on its way there.
    fence: Vec<Val>,
    /// For the columns (V, U) a seek reads: the longest U - V of its rows, None unless every V and U is an integer
    /// and every V at least 0.
    span: std::sync::OnceLock<((usize, usize), Option<i64>)>,
}

impl Batch {
    fn new(tag: u64, rows: Vec<Val>, w: usize, ks: &[usize]) -> Batch {
        Self::made(tag, rows, w, ks, None)
    }

    /// A batch of sorted rows, indexed by each key length; `hs`, where given, gets the hashes of its keys by length.
    fn made(tag: u64, rows: Vec<Val>, w: usize, ks: &[usize], mut hs: Option<&mut Vec<Vec<u64>>>) -> Batch {
        let packed = Pack::of(&rows, w).map(Box::new);
        let indexed = !crate::mesh::spill::unindexed(packed.as_ref().map_or(&rows, |p| &p.words));
        if let Some(hs) = hs.as_deref_mut() {
            hs.resize_with(ks.len(), Vec::new);
        }
        let firsts = (0..rows.len() / w.max(1)).filter(|&i| i == 0 || rows[i * w] != rows[(i - 1) * w]);
        let line = if indexed && w > 0 && rows.len() / w >= LINED { Line::of(firsts.map(|i| (rows[i * w], i as u32)), rows.len() / w) } else { None };
        let mut index = Vec::new();
        let mut near = None;
        for (ki, &k) in ks.iter().enumerate() {
            let h = hs.as_deref_mut().map(|hs| &mut hs[ki]);
            if line.as_ref().is_some_and(|l| k == 1 || k > 0 && l.few) {
                index.push(Finder::of(0, BY_LINE));
                h.into_iter().for_each(|h| *h = key_hashes(&rows, w, k));
                continue;
            }
            if indexed && near.is_none() {
                let (at, few) = Self::index(&rows, w, k, ki, h);
                index.push(at);
                near = few.then_some(ki);
                continue;
            }
            if let Some(via) = near.filter(|_| indexed) {
                index.push(Finder::of(0, via));
            }
            if let Some(h) = h.filter(|_| k > 0 && w > 0) {
                *h = key_hashes(&rows, w, k);
            }
        }
        let rows = if packed.is_some() { Vec::new() } else { rows };
        let mut b = Batch { tag, rows, packed, index, indexed, line: line.unwrap_or_default(), fence: Vec::new(), dead: Vec::new(), dying: Vec::new(), dying_e: 0, span: Default::default() };
        if !indexed {
            b.fence = b.fence_of(w);
        }
        b
    }

    fn fence_of(&self, w: usize) -> Vec<Val> {
        let n = if w == 0 { 0 } else { self.n(w) };
        let mut buf = [0; WIDE];
        let mut out = Vec::with_capacity(n.div_ceil(FENCE) * w);
        (0..n).step_by(FENCE).for_each(|i| out.extend_from_slice(self.row(i, w, &mut buf)));
        out
    }

    /// How many rows it has; of a relation of no column, how often it was said.
    #[inline]
    fn n(&self, w: usize) -> usize {
        match &self.packed {
            Some(p) => p.n,
            None => self.rows.len() / w.max(1),
        }
    }

    /// The words its rows have, packed or not.
    fn words(&self, w: usize) -> usize {
        self.n(w) * w.max(1)
    }

    /// The column its rows lie in.
    fn column(&self) -> &Vec<u64> {
        self.packed.as_ref().map_or(&self.rows, |p| &p.words)
    }

    /// The bytes of its rows.
    fn bytes(&self) -> usize {
        self.column().capacity() * 8 + self.packed.as_ref().map_or(0, |p| p.lists())
    }

    fn index_bytes(&self) -> usize {
        self.index.iter().map(Finder::bytes).sum::<usize>() + self.line.bytes()
    }

    /// Row `i`, in `buf` where it is packed.
    #[inline]
    fn row<'a>(&'a self, i: usize, w: usize, buf: &'a mut [Val; WIDE]) -> &'a [Val] {
        match &self.packed {
            Some(p) => p.row(i, buf),
            None => &self.rows[i * w..(i + 1) * w],
        }
    }

    /// Column `c` of row `i`.
    #[inline]
    fn cell(&self, i: usize, c: usize, w: usize) -> Val {
        self.packed.as_ref().map_or_else(|| self.rows[i * w + c], |p| p.get(i, c))
    }

    /// Whether row `i` begins with `key`.
    #[inline]
    fn begins(&self, i: usize, key: &[Val], w: usize) -> bool {
        match &self.packed {
            Some(p) => p.begins(i, key),
            None => same(&self.rows[i * w..i * w + key.len()], key),
        }
    }

    /// Whether row `i` begins with less than `key`.
    #[inline]
    fn less(&self, i: usize, key: &[Val], w: usize) -> bool {
        match &self.packed {
            Some(p) => p.less(i, key),
            None => &self.rows[i * w..i * w + key.len()] < key,
        }
    }

    /// Each row with its place, those taken out as before change `before` left out.
    fn each(&self, w: usize, before: Option<u64>, mut f: impl FnMut(usize, &[Val])) {
        let whole = self.dead.is_empty() && self.dying.is_empty();
        let mut buf = [0; WIDE];
        for i in 0..self.n(w) {
            if whole || !self.gone(i, before) {
                f(i, if w == 0 { &[] } else { self.row(i, w, &mut buf) });
            }
        }
    }

    /// Where its index would name the key of hash `h` is brought near.
    #[inline]
    fn fetch(&self, ki: usize, h: u64) {
        if let Some(x) = self.index.get(ki).filter(|x| x.via == ki) {
            x.fetch(h);
        }
    }

    /// The first row whose first `key.len()` columns are `key` (`h`, its hash), that length the `ki`-th of `ks`.
    #[inline]
    fn start(&self, ks: &[usize], ki: usize, key: &[Val], h: u64, w: usize) -> Option<usize> {
        let k = key.len();
        let found = |ki: usize, key: &[Val], h| self.index[ki].find(h, |i| self.begins(i as usize, key, w)).map(|i| i as usize);
        if self.indexed && self.index[ki].via == ki {
            return found(ki, key, h);
        }
        let n = self.n(w);
        let less = |i: usize| self.less(i, key, w);
        let i = if self.indexed && self.index[ki].via == BY_LINE {
            let near = self.line.about(key[0]);
            if let Some(found) = self.packed.as_ref().and_then(|p| p.first(near, key)) {
                return found;
            }
            line::from(near, n, less)
        } else if self.indexed {
            let via = self.index[ki].via;
            let short = &key[..ks[via]];
            let mut lo = found(via, short, crate::mesh::val::hash_row(1, short))?;
            let mut step = 1;
            while lo + step <= n && less(lo + step - 1) {
                lo += step;
                step *= 2;
            }
            lo + bound((step - 1).min(n - lo), |i| less(lo + i))
        } else {
            let m = brk!("spilled_half_sought" => n / 2; n);
            let f = bound(self.fence.len() / w, |i| &self.fence[i * w..i * w + k] < key);
            let lo = (f.saturating_sub(1) * FENCE).min(m);
            lo + bound((f * FENCE).min(m) - lo, |i| less(lo + i))
        };
        (i < n && self.begins(i, key, w)).then_some(i)
    }

    /// Its rows not taken out.
    fn held(self, w: usize) -> Vec<Val> {
        if self.dead.is_empty() && self.dying.is_empty() {
            return match self.packed {
                Some(p) => p.whole(),
                None => self.rows,
            };
        }
        if w == 0 {
            return vec![0; (0..self.rows.len()).filter(|&i| !self.gone(i, None)).count()];
        }
        crate::mesh::spill::column(|| {
            let mut of = Vec::with_capacity(self.words(w) - self.gone_n() * w);
            self.each(w, None, |_, r| of.extend_from_slice(r));
            of
        })
    }

    /// Whether row `i` was taken out, as read before change `before` (None: as it is now).
    #[inline]
    fn gone(&self, i: usize, before: Option<u64>) -> bool {
        bit(&self.dead, i) || bit(&self.dying, i) && before != Some(self.dying_e)
    }

    /// The words it has room for and no row.
    fn spare(&self) -> usize {
        self.column().capacity() - self.column().len()
    }

    /// How many of its rows were taken out.
    fn gone_n(&self) -> usize {
        (0..self.dead.len().max(self.dying.len())).map(|k| (self.dead.get(k).unwrap_or(&0) | self.dying.get(k).unwrap_or(&0)).count_ones() as usize).sum()
    }

    fn longest(&self, w: usize, cols: (usize, usize)) -> Option<i64> {
        let of = || {
            let mut m = 0i64;
            for i in 0..self.n(w) {
                let (v, u) = (crate::mesh::val::as_int(self.cell(i, cols.0, w))?, crate::mesh::val::as_int(self.cell(i, cols.1, w))?);
                if v < 0 {
                    return None;
                }
                m = m.max(u - v);
            }
            Some(m)
        };
        match self.span.get_or_init(|| (cols, of())) {
            (c, m) if *c == cols => *m,
            _ => of(),
        }
    }

    /// The rows equal to `k` taken out by change `e`; whether it held one.
    fn kill_row(&mut self, k: &[Val], w: usize, e: u64) -> bool {
        if w == 0 {
            (0..self.rows.len()).for_each(|i| self.kill(i, e));
            return !self.rows.is_empty();
        }
        let n = self.n(w);
        let mut i = bound(n, |i| self.less(i, k, w));
        let mut held = false;
        while i < n && self.begins(i, k, w) {
            held |= !self.gone(i, None);
            self.kill(i, e);
            i += 1;
        }
        held
    }

    fn kill(&mut self, i: usize, e: u64) {
        if self.dying_e != e {
            let d = std::mem::take(&mut self.dying);
            for (k, x) in d.into_iter().enumerate().filter(|(_, x)| *x != 0) {
                if self.dead.len() <= k {
                    self.dead.resize(k + 1, 0);
                }
                self.dead[k] |= x;
            }
            self.dying_e = e;
        }
        set_bit(&mut self.dying, i);
    }

    /// Where each key of `k` columns begins, and whether a key has few rows: no more than four, by the mean over the
    /// rows.
    fn index(rows: &[Val], w: usize, k: usize, ki: usize, mut hs: Option<&mut Vec<u64>>) -> (Finder, bool) {
        if k == 0 || w == 0 {
            return (Finder::of(0, ki), false);
        }
        let n = rows.len() / w;
        // as many places as keys, made at once: the rows are sorted, so a key's rows are together
        let keys = (0..n).filter(|&i| i == 0 || !same(&rows[(i - 1) * w..(i - 1) * w + k], &rows[i * w..i * w + k])).count();
        let mut index = Finder::of(keys, ki);
        // (a key is put in some keys after its place is asked of the memory)
        let (mut i, mut among, mut met, mut wait) = (0, 0, 0, [(0, 0); 16]);
        while i < n {
            let key = &rows[i * w..i * w + k];
            let h = crate::mesh::val::hash_row(1, key);
            if let Some(hs) = hs.as_deref_mut() {
                hs.push(h);
            }
            index.fetch(h);
            let (h, at) = std::mem::replace(&mut wait[met % 16], (h, i as u32));
            if met >= 16 {
                index.put(h, at);
            }
            met += 1;
            let mut j = i + 1;
            while j < n && same(&rows[j * w..j * w + k], key) {
                j += 1;
            }
            among += (j - i) * (j - i);
            i = j;
        }
        wait[..met.min(16)].iter().for_each(|&(h, at)| index.put(h, at));
        (index, among <= 4 * n)
    }
}

/// The rows of one relation as a kept world's image holds them, for the arrangement of each worker to be made of when
/// it is first read: a change joins few of the relations a world holds.
pub struct Late {
    pub name: String,
    pub tag: u64,
    pub w: usize,
    pub ks: Vec<usize>,
    /// The arrangement's order of columns.
    pub perm: Vec<usize>,
    /// Per worker's set, its rows and those of them taken out, in the image for the rest of the process.
    pub rows: Vec<(&'static [u64], &'static [u64])>,
    /// The rows of one of the sets, in the arrangement's order of columns, by the worker each is of.
    pub cut: Arc<dyn Fn(&Late, usize) -> Vec<Vec<Val>> + Send + Sync>,
    pub parts: std::sync::OnceLock<Vec<std::sync::Mutex<Vec<Batch>>>>,
    /// Per key length, where the rows of each key lie, made when the first is asked.
    pub places: Vec<std::sync::OnceLock<Places>>,
    /// Read to seek a proof (mesh/sought.rs): never arranged.
    pub sought: bool,
    /// The same rows with no place made, for every worker that lets its places go (`Arrangement::let_places_go`).
    pub bare: std::sync::OnceLock<Arc<Late>>,
    /// The last change that asked its places.
    pub used: std::sync::atomic::AtomicU8,
}

thread_local! {
    /// Where the image holds the row an arrangement gave last (`Late`): 0 once taken.
    pub static LIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The rows of a kept world by the hash of a key: the rows themselves stay in the image in the order they came, five and
/// a half bytes each here where a sorted copy takes the whole row.
#[derive(Default, Clone)]
pub struct Places {
    /// The numbers of the rows, by the leading `64 - shift` bits of their keys' hashes, and the eight bits after those.
    of: Vec<u32>,
    tags: Vec<u8>,
    /// Where the rows of each leading bits begin.
    from: Vec<u32>,
    shift: u32,
    /// A key has few rows: one of more columns is looked for here too.
    tight: bool,
}

impl Places {
    /// Those of `n` rows, made on `threads`: `key` gives the key of one, and whether it is held, `seed` of its hash.
    fn of(n: usize, threads: usize, seed: u64, key: impl Fn(usize, &mut Vec<Val>) -> bool + Sync) -> Places {
        let cores = threads.max(1).next_power_of_two();
        let cut = cores.trailing_zeros();
        // (a place for every eight rows, by the leading bits)
        let bits = (n / 8 + 1).next_power_of_two().trailing_zeros().clamp(cut.max(1), cut + 24);
        let (shift, step, key) = (64 - bits, n.div_ceil(cores).max(1), &key);
        // the rows on threads, cut by the hash; then each piece laid out on one, a bucket after another
        let pieces: Vec<Vec<Vec<u64>>> = std::thread::scope(|s| {
            let run = move |from: usize| {
                let mut k = Vec::new();
                let mut out = vec![Vec::with_capacity(step / cores + 16); cores];
                for i in from..n.min(from + step) {
                    k.clear();
                    if !key(i, &mut k) {
                        continue;
                    }
                    let h = crate::mesh::val::hash_row(seed, &k);
                    // (the bucket within its piece and the tag above the row's number)
                    let bucket = (h >> (shift - 8)) & ((1 << (bits - cut + 8)) - 1);
                    out[h.checked_shr(64 - cut).unwrap_or(0) as usize].push(bucket << 32 | i as u64);
                }
                out
            };
            let of: Vec<_> = (0..n).step_by(step).map(|from| s.spawn(move || run(from))).collect();
            of.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let sizes: Vec<usize> = (0..cores).map(|c| pieces.iter().map(|p| p[c].len()).sum()).collect();
        let all = sizes.iter().sum();
        let (mut of, mut tags) = (vec![0u32; all], vec![0u8; all]);
        let mut from = vec![0u32; (1 << bits) + 1];
        let pieces = &pieces;
        let squares: usize = std::thread::scope(|s| {
            let (mut of, mut tags, mut from, mut begin) = (&mut of[..], &mut tags[..], &mut from[1..], 0);
            let hs: Vec<_> = (0..cores)
                .map(|c| {
                    let (o, t, f);
                    (o, of) = std::mem::take(&mut of).split_at_mut(sizes[c]);
                    (t, tags) = std::mem::take(&mut tags).split_at_mut(sizes[c]);
                    (f, from) = std::mem::take(&mut from).split_at_mut(1 << (bits - cut));
                    let at0 = begin;
                    begin += sizes[c] as u32;
                    s.spawn(move || {
                        let rows = || pieces.iter().flat_map(|p| &p[c]);
                        rows().for_each(|x| f[(x >> 40) as usize] += 1);
                        let squares = f.iter().map(|&n| n as usize * n as usize).sum::<usize>();
                        let mut next = 0;
                        f.iter_mut().for_each(|n| (*n, next) = (next, next + *n));
                        for x in rows() {
                            let at = &mut f[(x >> 40) as usize];
                            (o[*at as usize], t[*at as usize]) = (*x as u32, (x >> 32) as u8);
                            *at += 1;
                        }
                        f.iter_mut().for_each(|n| *n += at0);
                        squares
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).sum()
        });
        Places { of, tags, from, shift, tight: squares <= 16 * all }
    }

    fn bytes(&self) -> usize {
        self.of.capacity() * 5 + self.from.capacity() * 4
    }

    /// The numbers of the rows whose key may have the hash `h`.
    #[inline]
    fn at(&self, h: u64) -> impl Iterator<Item = usize> + '_ {
        let (b, tag) = ((h >> self.shift) as usize, (h >> (self.shift - 8)) as u8);
        let run = self.from.get(b).map_or(0..0, |&lo| lo as usize..self.from[b + 1] as usize);
        self.tags[run.clone()].iter().zip(&self.of[run]).filter(move |x| *x.0 == tag).map(|x| *x.1 as usize)
    }
}

impl Late {
    fn asked(&self, e: u8) {
        if self.used.load(Relaxed) < e {
            self.used.store(e, Relaxed);
        }
    }

    /// Bytes of the places made: one for all the workers.
    fn places_bytes(&self) -> usize {
        self.places.iter().filter_map(|p| p.get()).map(Places::bytes).sum()
    }

    #[inline]
    fn row(&self, i: usize) -> &'static [Val] {
        self.at(i).0
    }

    /// Row `i` of all the sets' rows, and whether it was held as the world was kept.
    #[inline]
    fn at(&self, mut i: usize) -> (&'static [Val], bool) {
        for &(rows, dead) in &self.rows {
            let n = rows.len() / self.w;
            if i < n {
                return (&rows[i * self.w..(i + 1) * self.w], !bit(dead, i));
            }
            i -= n;
        }
        unreachable!("a row of the image by its number")
    }

    /// How many rows there are.
    fn all(&self) -> usize {
        self.rows.iter().map(|r| r.0.len()).sum::<usize>() / self.w
    }

    /// The places a key of the `ki`-th length is looked for in, with its hash there: its own, or those of a shorter one
    /// it begins with, made already and of few rows a key.
    fn way(&self, ki: usize, key: &[Val], h: u64) -> (&Places, u64) {
        match self.shorter(ki) {
            Some((p, k)) => (p, crate::mesh::val::hash_row(1, &key[..k])),
            None => (self.places(ki), h),
        }
    }

    fn shorter(&self, ki: usize) -> Option<(&Places, usize)> {
        if self.places[ki].get().is_some() {
            return None;
        }
        self.places.iter().zip(&self.ks).filter(|x| *x.1 < self.ks[ki]).find_map(|(p, &k)| Some((p.get().filter(|p| p.tight)?, k)))
    }

    fn places(&self, ki: usize) -> &Places {
        self.places[ki].get_or_init(|| {
            let (t0, n, cols) = (std::time::Instant::now(), self.all(), &self.perm[..self.ks[ki]]);
            let places = std::thread::scope(|s| {
                s.spawn(|| self.rows.iter().for_each(|r| crate::mesh::image::sound(r.0)));
                Places::of(n, self.rows.len(), 1, |i, key| {
                    let (r, held) = self.at(i);
                    key.extend(cols.iter().map(|&c| r[c]));
                    held
                })
            });
            if crate::mesh::eval::trace() {
                eprintln!("  placed {} by {} of {:?}: {n} rows in {:?}, {} MB held", self.name, cols.len(), self.perm, t0.elapsed(), crate::mesh::rss_mb());
            }
            places
        })
    }

    /// The places made that tell row `row` from most others, with its hash there.
    fn tight(&self, row: &[Val], e: u8) -> Option<(&Places, u64)> {
        let (p, &k) = self.places.iter().zip(&self.ks).rev().find(|x| self.w <= WIDE && x.0.get().is_some_and(|p| p.tight))?;
        let mut key = [0u64; WIDE];
        self.asked(e);
        key.iter_mut().zip(&self.perm[..k]).for_each(|(x, &c)| *x = row[c]);
        Some((p.get()?, crate::mesh::val::hash_row(1, &key[..k])))
    }

    /// Every row, in the arrangement's order of columns.
    fn each(&self, mut f: impl FnMut(&[Val])) {
        let mut buf = [0u64; WIDE];
        for r in (0..self.rows.len()).flat_map(|of| self.held(of)) {
            buf.iter_mut().zip(&self.perm).for_each(|(x, &c)| *x = r[c]);
            LIES.set(r.as_ptr() as usize);
            f(&buf[..self.w]);
        }
    }

    /// The rows of the key `key`, in the arrangement's order of columns.
    fn look(&self, ki: usize, key: &[Val], h: u64, mut f: impl FnMut(&[Val])) {
        let mut buf = [0u64; WIDE];
        let plain = self.perm.iter().enumerate().all(|(i, &c)| i == c);
        let (places, h) = self.way(ki, key, h);
        for i in places.at(h) {
            let r = self.row(i);
            if key.iter().zip(&self.perm).all(|(x, &c)| *x == r[c]) {
                LIES.set(r.as_ptr() as usize);
                if plain {
                    f(r);
                } else {
                    buf.iter_mut().zip(&self.perm).for_each(|(x, &c)| *x = r[c]);
                    f(&buf[..self.w]);
                }
            }
        }
    }

    /// About how many rows the key `key` has.
    fn width(&self, ki: usize, key: &[Val], h: u64) -> usize {
        let (places, h) = self.way(ki, key, h);
        places.at(h).count()
    }

    /// The rows held of one of the sets.
    pub fn held(&self, of: usize) -> impl Iterator<Item = &'static [Val]> + '_ {
        let (rows, dead) = self.rows[of];
        crate::mesh::image::sound(rows);
        rows.chunks_exact(self.w).enumerate().filter(move |(i, _)| !bit(dead, *i)).map(|(_, r)| r)
    }

    /// What worker `me` holds of them, its batches: made for every worker by the first who asks, on a thread each, since
    /// a change asks for one relation at a time and the rest wait for it.
    fn part(&self, me: usize) -> Vec<Batch> {
        let parts = self.parts.get_or_init(|| {
            let t0 = std::time::Instant::now();
            let cut: Vec<Vec<std::sync::Mutex<Vec<Val>>>> = std::thread::scope(|s| {
                let of: Vec<_> = (0..self.rows.len()).map(|i| s.spawn(move || (self.cut)(self, i).into_iter().map(std::sync::Mutex::new).collect())).collect();
                of.into_iter().map(|h| h.join().unwrap()).collect()
            });
            let cut = &cut;
            let made = std::thread::scope(|s| {
                let of: Vec<_> = (0..cut[0].len())
                    .map(|me| {
                        s.spawn(move || {
                            let mut rows = Vec::new();
                            for c in cut {
                                let c = std::mem::take(&mut *c[me].lock().unwrap());
                                if rows.is_empty() {
                                    rows = c;
                                } else {
                                    crate::mesh::spill::room(&mut rows, c.len());
                                    rows.extend_from_slice(&c);
                                }
                            }
                            if rows.is_empty() { Vec::new() } else { vec![Batch::new(self.tag, sort_rows(rows, self.w), self.w, &self.ks)] }
                        })
                    })
                    .collect();
                of.into_iter().map(|h| std::sync::Mutex::new(h.join().unwrap())).collect()
            });
            if crate::mesh::eval::trace() {
                eprintln!("  made {} by {:?}: {} rows in {:?}", self.name, self.ks, self.rows.iter().map(|r| r.0.len()).sum::<usize>() / self.w, t0.elapsed());
            }
            made
        });
        std::mem::take(&mut *parts[me].lock().unwrap())
    }
}

/// The rows the batches `of` hold, as before change `before` where it is Some.
fn rows_held(of: &[Batch], w: usize, before: Option<u64>, mut f: impl FnMut(&[Val])) {
    of.iter().filter(|b| before.is_none_or(|e| b.tag >> 56 != e)).for_each(|b| b.each(w, before, |_, r| f(r)));
}

/// The rows of a relation in one order of its columns, sorted, read by each prefix of that order it is asked by.
pub struct Arrangement {
    pub w: usize,
    /// The key lengths it is read by, shortest first; the shortest cuts it among workers.
    pub ks: Vec<usize>,
    /// Its batches, the first of a kept world's rows made when they are first read (`late`).
    batches: std::sync::OnceLock<Vec<Batch>>,
    late: Option<(Arc<Late>, usize)>,
    /// While its rows are read where the image holds them (`light`): those a change took out, by the change, and the
    /// batches that came since.
    out: HashMap<Vec<Val>, u64>,
    beside: Vec<Batch>,
    /// The rows read by a longer way where these would have found them, while they are not made (`eval::cheapest`).
    pub rent: std::sync::atomic::AtomicUsize,
    pub pending: Vec<Val>,
    /// The rows a change takes out, as they are sealed.
    pub kills: Vec<Val>,
    /// The keys of its rows another process holds, by each key length: a key not here has no row there.
    pub far: std::collections::HashSet<u64, BuildHasherDefault<Same>>,
    /// Per key length, the keys its batches hold.
    keys: Vec<Keys>,
}

impl Arrangement {
    pub fn new(w: usize, ks: Vec<usize>) -> Arrangement {
        Arrangement { w, ks, batches: Vec::from([]).into(), late: None, out: HashMap::default(), beside: Vec::new(), rent: Default::default(), pending: Vec::new(), kills: Vec::new(), far: Default::default(), keys: Vec::new() }
    }

    /// Its rows to be made of `late` when first read, as worker `me` holds them: it holds none yet.
    pub fn later(&mut self, late: Arc<Late>, me: usize) {
        self.batches = std::sync::OnceLock::new();
        self.late = Some((late, me));
    }

    /// Its rows as a kept world's image holds them, all the sets', and which of these it was made beside.
    pub fn late(&self) -> Option<&(Arc<Late>, usize)> {
        self.late.as_ref()
    }

    /// Its rows of a kept world, while they are read where the image holds them, by their places.
    #[inline]
    fn light(&self) -> Option<&Late> {
        let (late, _) = self.late.as_ref().filter(|_| self.w <= WIDE && self.batches.get().is_none())?;
        Some(late)
    }

    /// All its rows sorted, those of a kept world copied out of the image: for who reads them otherwise than by a key.
    #[inline]
    pub fn batches(&self) -> &Vec<Batch> {
        self.batches.get_or_init(|| {
            let Some((late, me)) = &self.late else { return Vec::new() };
            let mut made = late.part(*me);
            let mut out: Vec<(&u64, &Vec<Val>)> = self.out.iter().map(|(r, e)| (e, r)).collect();
            out.sort_unstable();
            for (&e, row) in out {
                made.iter_mut().for_each(|b| _ = b.kill_row(row, self.w, e));
            }
            made.extend(self.beside.iter().cloned());
            made
        })
    }

    /// The last change that asked those places.
    pub fn places_used(&self) -> u8 {
        self.late.as_ref().map_or(0, |l| l.0.used.load(Relaxed))
    }

    /// Bytes of the places its rows are found by where the image holds them, which every worker reads.
    pub fn places_bytes(&self) -> usize {
        self.late.as_ref().map_or(0, |l| l.0.places_bytes())
    }

    /// Its places are read no more by the change evaluated: they go once every worker has let them, and one that asks
    /// again makes them again.
    pub fn let_places_go(&mut self) {
        if let Some((late, _)) = &mut self.late {
            let bare = || Arc::new(Late {
                name: late.name.clone(), tag: late.tag, w: late.w, ks: late.ks.clone(), perm: late.perm.clone(), rows: late.rows.clone(),
                cut: Arc::clone(&late.cut), parts: Default::default(), places: late.ks.iter().map(|_| Default::default()).collect(), sought: late.sought, bare: Default::default(), used: Default::default(),
            });
            *late = Arc::clone(late.bare.get_or_init(bare));
        }
    }

    /// The rows whose places are to be made for a key of the `ki`-th length, where no one has asked one yet.
    pub fn unmade(&self, ki: usize) -> Option<usize> {
        self.light().filter(|l| l.places.get(ki).is_some_and(|p| p.get().is_none() && l.shorter(ki).is_none())).map(Late::all)
    }

    fn made(&self) -> &[Batch] {
        self.batches.get().map_or(&[], |b| b)
    }

    /// Bytes held: (rows, indexes).
    pub fn bytes(&self) -> (usize, usize) {
        let rows = self.made().iter().map(Batch::bytes).sum::<usize>() + self.pending.capacity() * 8;
        (rows, self.made().iter().map(Batch::index_bytes).sum::<usize>() + self.made().iter().map(|b| b.fence.capacity() * 8).sum::<usize>() + self.far.capacity() * 9 + self.keys.iter().map(|f| f.lines.len() * 64).sum::<usize>())
    }

    /// Bytes in the heap (not on disk): (batch rows, pending and indexes).
    pub fn heap(&self) -> (usize, usize) {
        let rows = self.made().iter().filter(|b| !crate::engine::on_disk(b.column().as_ptr() as *const u8)).map(Batch::bytes).sum::<usize>();
        (rows, self.pending.capacity() * 8 + self.kills.capacity() * 8 + self.made().iter().map(Batch::index_bytes).sum::<usize>() + self.made().iter().map(|b| b.fence.capacity() * 8).sum::<usize>() + self.far.capacity() * 9 + self.keys.iter().map(|f| f.lines.len() * 64).sum::<usize>())
    }

    /// Bytes held, in the heap or on disk, by what they are: the rows, their indexes, the filters of its keys, what waits.
    pub fn kinds(&self) -> [usize; 4] {
        let sum = |f: &dyn Fn(&Batch) -> usize| self.made().iter().map(f).sum::<usize>();
        [
            sum(&Batch::bytes),
            sum(&|b| b.index_bytes() + b.fence.capacity() * 8),
            self.keys.iter().map(|f| f.lines.len() * 64).sum::<usize>() + self.far.capacity() * 9,
            (self.pending.capacity() + self.kills.capacity()) * 8,
        ]
    }

    /// The words of each of its batches.
    pub fn words(&self) -> impl Iterator<Item = usize> + '_ {
        self.batches().iter().map(|b| b.words(self.w))
    }

    /// Every row its batches hold.
    pub fn each(&self, mut f: impl FnMut(&[Val])) {
        let mut buf = [0; WIDE];
        self.batches().iter().for_each(|b| (0..b.n(self.w)).for_each(|i| f(b.row(i, self.w, &mut buf))));
    }

    /// No key is looked for in it any more: its rows alone are kept.
    pub fn rows_alone(&mut self) {
        self.keys = Vec::new();
        for b in self.batches.get_mut().into_iter().flatten() {
            (b.index, b.line, b.indexed, b.fence) = (Vec::new(), Line::default(), false, Vec::new());
        }
    }

    /// Row `i` of batch `b`, in `buf` where it is packed.
    #[inline]
    pub fn at<'a>(&'a self, b: usize, i: usize, buf: &'a mut [Val; WIDE]) -> &'a [Val] {
        self.batches()[b].row(i, self.w, buf)
    }

    /// Column `c` of it.
    #[inline]
    pub fn cell(&self, b: usize, i: usize, c: usize) -> Val {
        self.batches()[b].cell(i, c, self.w)
    }

    /// Its batches' rows given to `f`, which moves them to disk (`spill::arrangements`) and says whether they lie
    /// there: such a batch lets its index go, read by halving its sorted rows.
    pub fn spill(&mut self, f: &mut dyn FnMut(&mut Vec<Val>) -> bool) {
        for b in self.batches.get_mut().into_iter().flatten() {
            if f(b.packed.as_mut().map_or(&mut b.rows, |p| &mut p.words)) && b.indexed && self.w > 0 {
                (b.index, b.line) = (Vec::new(), Line::default());
                b.indexed = false;
                b.fence = b.fence_of(self.w);
            }
        }
    }

    /// The rows the shards of one store hold together, as before change `before` where it is Some, a row perhaps more than
    /// once: those of a kept world's image are read there.
    pub fn held_of(of: &[&Arrangement], before: Option<u64>, mut f: impl FnMut(&[Val])) {
        let Some(late) = of.first().and_then(|a| a.light()).filter(|_| of.iter().all(|a| a.light().is_some())) else {
            return of.iter().for_each(|a| rows_held(a.batches(), a.w, before, &mut f));
        };
        let gone = |r: &[Val]| of.iter().any(|a| a.out.get(r).is_some_and(|&e| before != Some(e)));
        late.each(|r| if !gone(r) { f(r) });
        of.iter().for_each(|a| rows_held(&a.beside, a.w, before, &mut f));
    }

    /// The rows change `e` took out and brought.
    pub fn changed(&self, e: u64) -> (Vec<Vec<Val>>, Vec<Vec<Val>>) {
        let (w, mut buf) = (self.w, [0; WIDE]);
        let (mut out, mut add) = (Vec::new(), Vec::new());
        let of = if self.light().is_some() { &self.beside } else { self.batches() };
        out.extend(self.out.iter().filter(|(_, x)| self.light().is_some() && **x == e).map(|(r, _)| r.clone()));
        for b in of {
            if b.tag >> 56 == e {
                b.each(w, None, |_, r| add.push(r.to_vec()));
            } else if b.dying_e == e {
                for (k, &x) in b.dying.iter().enumerate().filter(|(_, x)| **x != 0) {
                    for j in (0..64).filter(|j| x >> j & 1 == 1) {
                        let i = k * 64 + j;
                        if !bit(&b.dead, i) {
                            out.push(b.row(i, w, &mut buf).to_vec());
                        }
                    }
                }
            }
        }
        (out, add)
    }

    /// The pending rows become the batch of round `tag`; the batches before it merge while the older is not
    /// more than twice the newer.
    pub fn seal(&mut self, tag: u64) {
        let w = self.w;
        let light = self.light().is_some();
        let kills = std::mem::take(&mut self.kills);
        if !light && self.batches.get().is_none() && (!kills.is_empty() || !self.pending.is_empty()) {
            self.batches();
        }
        for k in kills.chunks(w.max(1)) {
            let of = if light { &mut self.beside } else { self.batches.get_mut().unwrap() };
            let mut found = false;
            of.iter_mut().for_each(|b| found |= b.kill_row(k, w, tag >> 56));
            // (a row of the image taken out once stays so, one like it come since is in a batch)
            if light && !found {
                self.out.entry(k.to_vec()).or_insert(tag >> 56);
            }
        }
        if self.pending.is_empty() {
            return;
        }
        let rows = std::mem::take(&mut self.pending);
        let rows = if w == 0 { rows } else { sort_rows(rows, w) };
        let mut hs = Vec::new();
        let batch = Batch::made(tag, rows, w, &self.ks, (!light).then_some(&mut hs));
        if !light {
            self.note_keys(hs);
        }
        let of = if light { &mut self.beside } else { self.batches.get_mut().unwrap() };
        // merge what is older than the batch being added; a world a wall stopped reads its batches as they are
        let (mut from, mut n) = (of.len().saturating_sub(1), of.last().map_or(0, |b| b.n(w)));
        while from > 0 && !crate::mesh::eval::stopped() {
            // (a change's rows stay apart from what came before it while it is evaluated: read as new against them)
            // (nor is a batch merged whose rows the change took out: read as before it, they are still there)
            let now = |b: &Batch| b.tag >> 56 == tag >> 56;
            let dying = |b: &Batch| b.dying_e == tag >> 56 && !b.dying.is_empty();
            if of[from - 1].n(w) > merge_factor() * n || now(&of[from - 1]) != now(&of[from]) || dying(&of[from - 1]) || dying(&of[from]) {
                break;
            }
            from -= 1;
            n += of[from].n(w);
        }
        merged(of, from, w, &self.ks);
        of.push(batch);
    }

    /// No row comes to it any more: one batch of all it holds, which its index alone is read for.
    /// (not where one is of a time after `t`, as a tree's edges are in a run taken up: one batch is of its latest row's time)
    pub fn whole(&mut self, t: u64) {
        let w = self.w;
        if self.light().is_some() || !self.pending.is_empty() {
            return;
        }
        let Some(of) = self.batches.get_mut().filter(|of| of.len() > 1 && of.iter().all(|b| b.indexed && b.tag <= t)) else { return };
        merged(of, 0, w, &self.ks);
        self.keys = Vec::new();
    }

    /// The words its batches hold for no row, room to spare or a row a change took out, and all they hold.
    pub fn worn(&self) -> (usize, usize) {
        let w = self.w.max(1);
        self.made().iter().chain(&self.beside).fold((0, 0), |(g, n), b| (g + b.gone_n() * w + b.spare(), n + b.column().capacity()))
    }

    /// Its batches without the rows taken out, between two changes: each of `tag` still, for what comes reads them all as
    /// older than it.
    pub fn renew(&mut self) {
        let (w, ks) = (self.w, &self.ks);
        // (the rows of the image, once copied out of it, are held with those come since)
        if self.batches.get().is_some() {
            (self.beside, self.out) = Default::default();
        }
        let of = self.batches.get_mut().into_iter().flatten().chain(&mut self.beside);
        for b in of {
            if b.packed.is_none() && b.spare() * 8 > b.rows.len() {
                crate::mesh::spill::column(|| b.rows.shrink_to_fit());
            }
            if b.gone_n() == 0 {
                continue;
            }
            let was = std::mem::replace(b, Batch::new(b.tag, Vec::new(), w, ks));
            *b = Batch::new(was.tag, was.held(w), w, ks);
        }
        self.batches.get_mut().into_iter().for_each(|of| of.retain(|b| b.n(w) > 0));
        self.beside.retain(|b| b.n(w) > 0);
    }

    /// The hashes of a new batch's keys, by key length, put in the filters, grown first where they would pass their
    /// room.
    fn note_keys(&mut self, by: Vec<Vec<u64>>) {
        let w = self.w;
        if w == 0 {
            return;
        }
        self.keys.resize_with(self.ks.len(), Keys::default);
        for ((ki, &k), hs) in self.ks.iter().enumerate().zip(by) {
            if k == 0 {
                continue;
            }
            // (a relation of one batch is read by its index alone: the filter comes with the second)
            if self.batches().is_empty() && self.keys[ki].lines.is_empty() {
                continue;
            }
            let need = self.keys[ki].n + hs.len();
            if need > self.keys[ki].room() {
                let mut f = Keys::of(need * 3 / 2);
                for b in self.batches() {
                    let (mut last, mut buf) = ([0; WIDE], [0; WIDE]);
                    for i in 0..b.n(w) {
                        let key = &b.row(i, w, &mut buf)[..k];
                        // (a key wider than a row packed is told again and again: a filter holds it no less)
                        if k > WIDE || i == 0 || !same(&last[..k], key) {
                            f.add(crate::mesh::val::hash_row(1, key));
                            f.n += 1;
                            if k <= WIDE { last[..k].copy_from_slice(key) }
                        }
                    }
                }
                self.keys[ki] = f;
            }
            for (i, &h) in hs.iter().enumerate() {
                hs.get(i + 16).iter().for_each(|&&h| self.keys[ki].fetch(h));
                self.keys[ki].add(h);
            }
            self.keys[ki].n += hs.len();
        }
    }

    /// The rows whose first `key.len()` columns are `key`; `ki` is the place of that length in `ks`.
    #[inline]
    pub fn look(&self, ki: usize, key: &[Val], ver: Ver, cur: u64, mut f: impl FnMut(&[Val])) {
        let w = self.w;
        let before = matches!(ver, Ver::Before).then_some(cur >> 56);
        if w == 0 {
            for b in self.batches() {
                if ok(b.tag, ver, cur) && (0..b.n(w)).any(|i| !b.gone(i, before)) {
                    f(&[]);
                }
            }
            return;
        }
        let k = key.len();
        if k == 0 {
            // (read once to seek a proof, the rows are not worth an arrangement)
            if let Some(l) = self.light().filter(|l| l.sought) {
                return l.each(f);
            }
            for b in self.batches() {
                if ok(b.tag, ver, cur) {
                    b.each(w, before, |_, row| f(row));
                }
            }
            return;
        }
        let h = crate::mesh::val::hash_row(1, key);
        let light = self.light();
        if let Some(l) = light.filter(|l| ok(l.tag, ver, cur)) {
            l.asked((cur >> 56) as u8);
            l.look(ki, key, h, |r| {
                if self.out.is_empty() || self.out.get(r).is_none_or(|e| before == Some(*e)) {
                    f(r);
                }
            });
        }
        let batches = if light.is_some() { &self.beside[..] } else { self.batches() };
        // (each waits for memory: all are asked for at once)
        batches.iter().for_each(|b| b.fetch(ki, h));
        if self.keys.get(ki).is_some_and(|f| !f.may(h)) {
            return;
        }
        for b in batches {
            if !ok(b.tag, ver, cur) {
                continue;
            }
            let Some(start) = b.start(&self.ks, ki, key, h, w) else { continue };
            let n = b.n(w);
            let mut i = start;
            if let Some(p) = &b.packed {
                p.each(i, key, |i, row| {
                    if !b.gone(i, before) {
                        f(row);
                    }
                });
                continue;
            }
            let rows = &b.rows;
            while i < n && same(&rows[i * w..i * w + k], key) {
                if !b.gone(i, before) {
                    f(&rows[i * w..(i + 1) * w]);
                }
                i += 1;
                if k == w {
                    break;
                }
            }
        }
    }

    /// How many rows its batches hold at a key, those taken out among them.
    pub fn width(&self, ki: usize, key: &[Val]) -> usize {
        let (w, k) = (self.w, key.len());
        if k == 0 {
            return self.batches().iter().map(|b| b.n(w)).sum();
        }
        let h = crate::mesh::val::hash_row(1, key);
        let at = |b: &Batch| {
            let start = b.start(&self.ks, ki, key, h, w)?;
            let (mut step, n) = (1, b.n(w));
            let held = |i: usize| i < n && b.begins(i, key, w);
            while held(start + step) {
                step *= 2;
            }
            let (mut lo, mut hi) = (start + step / 2, start + step);
            while lo + 1 < hi {
                let m = (lo + hi) / 2;
                if held(m) { lo = m } else { hi = m }
            }
            Some(hi - start)
        };
        match self.light() {
            Some(l) => l.width(ki, key, h) + self.beside.iter().filter_map(at).sum::<usize>(),
            None => self.batches().iter().filter_map(at).sum(),
        }
    }

    /// As `look`, the rows whose interval of columns (V, U) holds `t` and V is column `key.len()`; a batch whose
    /// V and U are not all integers, V at least 0, is read whole.
    pub fn seek(&self, ki: usize, key: &[Val], ver: Ver, cur: u64, (pv, pu, t): (usize, usize, i64), mut f: impl FnMut(&[Val])) {
        let (w, k) = (self.w, key.len());
        let before = matches!(ver, Ver::Before).then_some(cur >> 56);
        let h = crate::mesh::val::hash_row(1, key);
        if k > 0 && self.keys.get(ki).is_some_and(|f| !f.may(h)) {
            return;
        }
        let mut buf = [0; WIDE];
        for b in self.batches() {
            if !ok(b.tag, ver, cur) {
                continue;
            }
            let start = if k == 0 { 0 } else {
                let Some(start) = b.start(&self.ks, ki, key, h, w) else { continue };
                start
            };
            let vint = |i: usize| crate::mesh::val::as_int(b.cell(i, pv, w)).unwrap_or(i64::MAX);
            let (mut lo, mut hi) = (start, b.n(w));
            if let Some(m) = b.longest(w, (pv, pu)) {
                if t < 0 {
                    continue;
                }
                let end = lo + bound(hi - lo, |i| b.begins(lo + i, key, w));
                hi = lo + bound(end - lo, |i| vint(lo + i) <= t);
                lo += bound(hi - lo, |i| vint(lo + i) <= t - m);
            }
            let mut i = lo;
            while i < hi && b.begins(i, key, w) {
                if !b.gone(i, before) {
                    f(b.row(i, w, &mut buf));
                }
                i += 1;
            }
        }
    }

    pub fn any_at(&self, ki: usize, key: &[Val], ver: Ver, cur: u64) -> bool {
        let mut found = false;
        self.look(ki, key, ver, cur, |_| found = true);
        found
    }
}

/// The hash of each key of `k` columns in sorted rows, once each.
fn key_hashes(rows: &[Val], w: usize, k: usize) -> Vec<u64> {
    let mut out = Vec::new();
    let mut last: Option<&[Val]> = None;
    for r in rows.chunks_exact(w) {
        let key = &r[..k];
        if last.is_none_or(|l| !same(l, key)) {
            out.push(crate::mesh::val::hash_row(1, key));
            last = Some(key);
        }
    }
    out
}

/// The first of a run sorted by hash that is `h` or more. Hashes lie evenly, so the search starts at the share of the
/// run that `h` is of all hashes, and ends a few places from there.
fn by_hash(run: &[[u64; 2]], h: u64) -> usize {
    let n = run.len();
    let at = ((h as u128 * n as u128) >> 64) as usize;
    let (mut lo, mut hi, mut step) = (at, at, 8);
    while lo > 0 && run[lo - 1][0] >= h {
        hi = lo - 1;
        lo = lo.saturating_sub(step);
        step *= 2;
    }
    while hi < n && run[hi][0] < h {
        lo = hi + 1;
        hi = (hi + step).min(n);
        step *= 2;
    }
    lo + bound(hi - lo, |k| run[lo + k][0] < h)
}

const FENCE: usize = 64;

/// The fewest rows told by a line.
const LINED: usize = 1 << 12;
/// Said for `Finder::via`: the key is looked for from where the line says its first value begins.
const BY_LINE: usize = usize::MAX;

/// The number of leading places of `n` where `p` holds, `p` true then false.
fn bound(n: usize, p: impl Fn(usize) -> bool) -> usize {
    let (mut a, mut b) = (0, n);
    while a < b {
        let m = (a + b) / 2;
        if p(m) {
            a = m + 1;
        } else {
            b = m;
        }
    }
    a
}

#[inline]
fn ok(tag: u64, ver: Ver, cur: u64) -> bool {
    match ver {
        Ver::All => true,
        Ver::Old | Ver::Before | Ver::Kept => tag < cur,
        Ver::New => tag <= cur,
    }
}

fn sort_rows(mut rows: Vec<Val>, w: usize) -> Vec<Val> {
    // short rows are sorted where they lie, each an array: no row is reached through its place
    if !crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) && (1..=4).contains(&w) {
        match w {
            1 => rows.sort_unstable(),
            2 => rows.as_chunks_mut::<2>().0.sort_unstable(),
            3 => rows.as_chunks_mut::<3>().0.sort_unstable(),
            _ => rows.as_chunks_mut::<4>().0.sort_unstable(),
        }
        rows.shrink_to_fit();
        return rows;
    }
    let n = rows.len() / w;
    let mut ix: Vec<u32> = (0..n as u32).collect();
    ix.sort_unstable_by(|&a, &b| rows[a as usize * w..a as usize * w + w].cmp(&rows[b as usize * w..b as usize * w + w]));
    let mut out = crate::mesh::spill::column(|| Vec::with_capacity(rows.len()));
    for i in ix {
        out.extend_from_slice(&rows[i as usize * w..i as usize * w + w]);
    }
    out
}

fn merge(a: &[Val], b: &[Val], w: usize) -> Vec<Val> {
    let mut out = crate::mesh::spill::column(|| Vec::with_capacity(a.len() + b.len()));
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i..i + w] <= b[j..j + w] {
            out.extend_from_slice(&a[i..i + w]);
            i += w;
        } else {
            out.extend_from_slice(&b[j..j + w]);
            j += w;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

/// The batches from the `from`-th on made one, the small ones first.
fn merged(of: &mut Vec<Batch>, from: usize, w: usize, ks: &[usize]) {
    if of.len() < from + 2 {
        return;
    }
    let b = of.pop().unwrap();
    let (mut tag, mut rows) = (b.tag, b.held(w));
    for a in of.drain(from..).rev() {
        tag = tag.max(a.tag);
        let a = a.held(w);
        rows = if w == 0 { crate::mesh::spill::column(|| [a, rows].concat()) } else { merge(&a, &rows, w) };
    }
    of.push(Batch::new(tag, rows, w, ks));
}

fn merge_factor() -> usize {
    static F: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("DIST_MERGE").ok().and_then(|v| v.parse().ok()).unwrap_or(2))
}

/// Two rows alike, word by word: short rows are compared inline, not by a call out to memcmp.
#[inline(always)]
pub fn same(a: &[Val], b: &[Val]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y)
}

#[inline]
fn bit(bits: &[u64], i: usize) -> bool {
    bits.get(i / 64).is_some_and(|b| b >> (i % 64) & 1 == 1)
}

/// The words of the first `n` bits.
fn below(bits: &[u64], n: usize) -> impl Iterator<Item = u64> + '_ {
    bits.iter().take(n.div_ceil(64)).enumerate().map(move |(k, x)| if (k + 1) * 64 > n { x & ((1 << (n % 64)) - 1) } else { *x })
}

fn set_bit(bits: &mut Vec<u64>, i: usize) {
    if bits.len() <= i / 64 {
        bits.resize(i / 64 + 1, 0);
    }
    bits[i / 64] |= 1 << (i % 64);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A set read where an image holds it, changed at random: made anew it holds the same rows, each with its derivations,
    /// and finds them; and what the image holds is not copied for a few that come.
    #[test]
    fn a_set_made_anew_holds_what_it_held() {
        for seed in 0..60u64 {
            let mut x = seed * 7919 + 1;
            let mut some = |n: u64| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (x >> 33) % n
            };
            let wit = |k: u64, n: u64| -> Vec<u64> { std::iter::once((k % 7) | (n << 32)).chain((0..n).map(|i| k * 31 + i)).collect() };
            let lattice = seed % 3 == 2;
            let fresh = || if lattice { Set::lattice(2, Order::Max) } else { Set::new(2) };
            let mut set = fresh();
            for k in 0..200 + seed {
                if let Ins::New(i) | Ins::Held(i) = set.insert(&[some(60), some(40)]) {
                    set.witness(i, &if k % 9 == 0 { vec![AXIOM] } else { wit(k, k % 4) });
                }
            }
            if seed % 2 == 0 {
                let mut words = Vec::new();
                set.put_words(&mut |w| words.extend_from_slice(w));
                set = fresh();
                set.read_mapped(Box::leak(words.into_boxed_slice())).unwrap();
            }
            let said = |s: &Set| -> Vec<_> { (0..s.n).filter(|&i| !s.dead(i)).map(|i| (s.row(i).to_vec(), s.witnesses(i), s.superseded(i))).collect() };
            for turn in 0..4 {
                for k in 0..30 {
                    let row = [some(70), some(45)];
                    match (some(3), set.find(&row)) {
                        // (a cell goes whole: the values beaten before go with the one that beat them)
                        (0, Some(i)) => (0..set.n).filter(|&j| j == i || lattice && !set.dead(j) && set.row(j)[0] == row[0]).collect::<Vec<_>>().into_iter().for_each(|j| set.kill(j)),
                        (1, Some(i)) => set.retain_witnesses(i, || some(2) == 0),
                        _ => {
                            if let Ins::New(i) | Ins::Held(i) = set.insert(&row) {
                                set.witness(i, &wit(k + 1000, k % 5));
                            }
                        }
                    }
                }
                let was = said(&set);
                if seed % 2 == 0 && turn == 0 {
                    assert!(set.wits.own.len() * 2 < set.wits.lent.len(), "{} words of its own beside {}", set.wits.own.len(), set.wits.lent.len());
                }
                set.renew();
                assert_eq!(said(&set), was, "seed {seed}, turn {turn}");
                assert_eq!(set.worn().0, 0, "seed {seed}, turn {turn}");
                assert!((0..set.n).all(|i| (set.find(set.row(i)) == Some(i)) != set.dead(i)), "seed {seed}, turn {turn}");
            }
        }
    }
}
