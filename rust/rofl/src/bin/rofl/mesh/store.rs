//! A worker's share of the world. Per relation the facts it owns by their hash, each once; per arrangement the
//! facts whose key hashes to it, as batches sorted by the key and merged as they grow.

use crate::mesh::plan::Ver;
use crate::mesh::val::Val;
use hashbrown::HashTable;
use std::hash::{BuildHasherDefault, Hasher};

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


#[derive(Default)]
pub struct Set {
    pub w: usize,
    pub rows: Vec<Val>,
    pub n: usize,
    table: HashTable<u32>,
    /// Per row, where its last derivation is in `wits` (1 more than the place; 0 for none).
    heads: Vec<u64>,
    /// The derivations: [the one before's place + 1, rule | premise words << 32, premise ids...].
    wits: Vec<u64>,
    /// An order lattice: its order, and per key (every column but the last) the row of its value now.
    pub lat: Option<Order>,
    cells: HashTable<u32>,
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
            Order::Min | Order::Max => {
                let (x, y) = match (crate::mesh::val::as_int(a), crate::mesh::val::as_int(b)) {
                    (Some(x), Some(y)) => (x as i128, y as i128),
                    _ => (a as i128, b as i128),
                };
                if matches!(self, Order::Min) { x < y } else { x > y }
            }
        }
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
    pub fn new(w: usize) -> Set {
        Set { w, ..Default::default() }
    }

    pub fn lattice(w: usize, order: Order) -> Set {
        Set { w, lat: Some(order), ..Default::default() }
    }

    pub fn contains(&self, row: &[Val]) -> bool {
        let w = self.w;
        let rows = &self.rows;
        self.table.find(crate::mesh::val::hash_row(0, row), |&i| &rows[i as usize * w..(i as usize + 1) * w] == row).is_some()
    }

    /// Whether row `i` is a lattice value since improved on.
    pub fn superseded(&self, i: usize) -> bool {
        let Some(_) = self.lat else { return false };
        let w = self.w;
        let key = &self.rows[i * w..i * w + w - 1];
        let rows = &self.rows;
        self.cells.find(crate::mesh::val::hash_row(2, key), |&j| &rows[j as usize * w..j as usize * w + w - 1] == key).is_some_and(|&j| j as usize != i)
    }

    /// Bytes held: (rows, table).
    pub fn bytes(&self) -> (usize, usize) {
        (self.rows.capacity() * 8 + self.heads.capacity() * 8 + self.wits.capacity() * 8, self.table.capacity() * 5)
    }

    pub fn wit_bytes(&self) -> usize {
        (self.heads.capacity() + self.wits.capacity()) * 8
    }

    /// Row `i` was derived so (`w`: the rule and premise ids). Each derivation is found once: a layer's first
    /// pass reads only what no round of it brings as new.
    pub fn witness(&mut self, i: usize, w: &[u64]) {
        if self.heads.len() <= i {
            self.heads.resize(i + 1, 0);
        }
        let next = std::mem::replace(&mut self.heads[i], self.wits.len() as u64 + 1);
        self.wits.push(next);
        self.wits.extend_from_slice(w);
    }

    /// Each derivation of row `i`: the rule and premise ids.
    pub fn witnesses(&self, i: usize) -> Vec<&[u64]> {
        let mut out = Vec::new();
        let mut at = self.heads.get(i).copied().unwrap_or(0);
        while at > 0 {
            let a = at as usize - 1;
            let n = (self.wits[a + 1] >> 32) as usize;
            out.push(&self.wits[a + 1..a + 2 + n]);
            at = self.wits[a];
        }
        out.reverse();
        out
    }

    /// A lattice cell's value now.
    pub fn cell(&self, key: &[Val]) -> Option<Val> {
        let w = self.w;
        let rows = &self.rows;
        self.cells.find(crate::mesh::val::hash_row(2, key), |&j| &rows[j as usize * w..j as usize * w + w - 1] == key).map(|&j| rows[j as usize * w + w - 1])
    }

    pub fn row(&self, i: usize) -> &[Val] {
        &self.rows[i * self.w..(i + 1) * self.w]
    }

    pub fn insert(&mut self, row: &[Val]) -> Ins {
        if let Some(Order::Join(j)) = self.lat {
            return self.contribute(j, row);
        }
        let w = self.w;
        let h = crate::mesh::val::hash_row(0, row);
        let rows = &self.rows;
        if let Some(&i) = self.table.find(h, |&i| &rows[i as usize * w..(i as usize + 1) * w] == row) {
            return if self.superseded(i as usize) { Ins::Worse } else { Ins::Held(i as usize) };
        }
        let mut cell = None;
        if let Some(order) = self.lat {
            let key = &row[..w - 1];
            let hk = crate::mesh::val::hash_row(2, key);
            if let Some(&j) = self.cells.find(hk, |&j| &rows[j as usize * w..j as usize * w + w - 1] == key) {
                if !order.better(row[w - 1], rows[j as usize * w + w - 1]) {
                    return Ins::Worse;
                }
            }
            cell = Some(hk);
        }
        let i = self.n;
        self.rows.extend_from_slice(row);
        self.n += 1;
        let rows = &self.rows;
        self.table.insert_unique(h, i as u32, |&j| crate::mesh::val::hash_row(0, &rows[j as usize * w..(j as usize + 1) * w]));
        if let Some(hk) = cell {
            let key = &rows[i * w..i * w + w - 1];
            match self.cells.find_mut(hk, |&j| &rows[j as usize * w..j as usize * w + w - 1] == key) {
                Some(j) => *j = i as u32,
                None => {
                    self.cells.insert_unique(hk, i as u32, |&j| crate::mesh::val::hash_row(2, &rows[j as usize * w..j as usize * w + w - 1]));
                }
            }
        }
        Ins::New(i)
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
        let at = self.cells.find(hk, |&i| &rows[i as usize * w..i as usize * w + w - 1] == key).copied();
        let old = at.map(|i| rows[i as usize * w + w - 1]);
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
        let w = self.w;
        let h = crate::mesh::val::hash_row(0, row);
        let rows = &self.rows;
        if let Some(&i) = self.table.find(h, |&i| &rows[i as usize * w..(i as usize + 1) * w] == row) {
            return if self.superseded(i as usize) { Ins::Worse } else { Ins::Held(i as usize) };
        }
        let i = self.n;
        self.rows.extend_from_slice(row);
        self.n += 1;
        let rows = &self.rows;
        self.table.insert_unique(h, i as u32, |&j| crate::mesh::val::hash_row(0, &rows[j as usize * w..(j as usize + 1) * w]));
        let key = &rows[i * w..i * w + w - 1];
        match self.cells.find_mut(hk, |&j| &rows[j as usize * w..j as usize * w + w - 1] == key) {
            Some(j) => *j = i as u32,
            None => {
                self.cells.insert_unique(hk, i as u32, |&j| crate::mesh::val::hash_row(2, &rows[j as usize * w..j as usize * w + w - 1]));
            }
        }
        Ins::New(i)
    }
}

pub struct Batch {
    pub tag: u64,
    pub rows: Vec<Val>,
    /// Per key length the arrangement is read by, where each key's rows begin, by the hash of the key.
    index: Vec<HashTable<u32>>,
}

impl Batch {
    fn new(tag: u64, rows: Vec<Val>, w: usize, ks: &[usize]) -> Batch {
        let index = ks.iter().map(|&k| Self::index(&rows, w, k)).collect();
        Batch { tag, rows, index }
    }

    fn index(rows: &[Val], w: usize, k: usize) -> HashTable<u32> {
        let mut index = HashTable::new();
        if k == 0 || w == 0 {
            return index;
        }
        let n = rows.len() / w;
        let mut i = 0;
        while i < n {
            let key = &rows[i * w..i * w + k];
            index.insert_unique(crate::mesh::val::hash_row(1, key), i as u32, |&j| crate::mesh::val::hash_row(1, &rows[j as usize * w..j as usize * w + k]));
            let mut j = i + 1;
            while j < n && &rows[j * w..j * w + k] == key {
                j += 1;
            }
            i = j;
        }
        index
    }
}

/// The rows of a relation in one order of its columns, sorted, read by each prefix of that order it is asked by.
pub struct Arrangement {
    pub w: usize,
    /// The key lengths it is read by, shortest first; the shortest cuts it among workers.
    pub ks: Vec<usize>,
    pub batches: Vec<Batch>,
    pub pending: Vec<Val>,
    /// The keys of its rows another process holds, by each key length: a key not here has no row there.
    pub far: std::collections::HashSet<u64, BuildHasherDefault<Same>>,
}

impl Arrangement {
    pub fn new(w: usize, ks: Vec<usize>) -> Arrangement {
        Arrangement { w, ks, batches: Vec::new(), pending: Vec::new(), far: Default::default() }
    }

    /// Bytes held: (rows, indexes).
    pub fn bytes(&self) -> (usize, usize) {
        let rows = self.batches.iter().map(|b| b.rows.capacity() * 8).sum::<usize>() + self.pending.capacity() * 8;
        (rows, self.batches.iter().flat_map(|b| &b.index).map(|x| x.capacity() * 5).sum::<usize>() + self.far.capacity() * 9)
    }

    /// The pending rows become the batch of round `tag`; the batches before it merge while the older is not
    /// more than twice the newer.
    pub fn seal(&mut self, tag: u64) {
        if self.pending.is_empty() {
            return;
        }
        let w = self.w;
        let rows = std::mem::take(&mut self.pending);
        let rows = if w == 0 { rows } else { sort_rows(rows, w) };
        // merge what is older than the batch being added
        while self.batches.len() >= 2 {
            let n = self.batches.len();
            // (a change's rows stay apart from what came before it while it is evaluated: read as new against them)
            let now = |b: &Batch| b.tag >> 56 == tag >> 56;
            if self.batches[n - 2].rows.len() > merge_factor() * self.batches[n - 1].rows.len() || now(&self.batches[n - 2]) != now(&self.batches[n - 1]) {
                break;
            }
            let b = self.batches.pop().unwrap();
            let a = self.batches.pop().unwrap();
            let tag = a.tag.max(b.tag);
            let rows = if w == 0 { [a.rows, b.rows].concat() } else { merge(&a.rows, &b.rows, w) };
            self.batches.push(Batch::new(tag, rows, w, &self.ks));
        }
        self.batches.push(Batch::new(tag, rows, w, &self.ks));
    }

    #[inline]
    /// The rows whose first `key.len()` columns are `key`; `ki` is the place of that length in `ks`.
    pub fn look(&self, ki: usize, key: &[Val], ver: Ver, cur: u64, mut f: impl FnMut(&[Val])) {
        let w = self.w;
        if w == 0 {
            for b in &self.batches {
                if ok(b.tag, ver, cur) && !b.rows.is_empty() {
                    f(&[]);
                }
            }
            return;
        }
        let k = key.len();
        if k == 0 {
            for b in &self.batches {
                if ok(b.tag, ver, cur) {
                    for row in b.rows.chunks_exact(w) {
                        f(row);
                    }
                }
            }
            return;
        }
        let h = crate::mesh::val::hash_row(1, key);
        for b in &self.batches {
            if !ok(b.tag, ver, cur) {
                continue;
            }
            let rows = &b.rows;
            let Some(&start) = b.index[ki].find(h, |&i| &rows[i as usize * w..i as usize * w + k] == key) else { continue };
            let n = rows.len() / w;
            let mut i = start as usize;
            while i < n && &rows[i * w..i * w + k] == key {
                f(&rows[i * w..(i + 1) * w]);
                i += 1;
            }
        }
    }

    pub fn any(&self, ki: usize, key: &[Val]) -> bool {
        let mut found = false;
        self.look(ki, key, Ver::All, 0, |_| found = true);
        found
    }
}

#[inline]
fn ok(tag: u64, ver: Ver, cur: u64) -> bool {
    match ver {
        Ver::All => true,
        Ver::Old => tag < cur,
        Ver::New => tag <= cur,
    }
}

fn sort_rows(rows: Vec<Val>, w: usize) -> Vec<Val> {
    let n = rows.len() / w;
    let mut ix: Vec<u32> = (0..n as u32).collect();
    ix.sort_unstable_by(|&a, &b| rows[a as usize * w..a as usize * w + w].cmp(&rows[b as usize * w..b as usize * w + w]));
    let mut out = Vec::with_capacity(rows.len());
    for i in ix {
        out.extend_from_slice(&rows[i as usize * w..i as usize * w + w]);
    }
    out
}

fn merge(a: &[Val], b: &[Val], w: usize) -> Vec<Val> {
    let mut out = Vec::with_capacity(a.len() + b.len());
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

fn merge_factor() -> usize {
    static F: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("DIST_MERGE").ok().and_then(|v| v.parse().ok()).unwrap_or(2))
}
