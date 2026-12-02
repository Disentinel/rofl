//! A worker's share of the world. Per relation the facts it owns by their hash, each once; per arrangement the
//! facts whose key hashes to it, as batches sorted by the key and merged as they grow.

use crate::plan::Ver;
use crate::val::Val;
use hashbrown::HashTable;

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
}

impl Set {
    pub fn new(w: usize) -> Set {
        Set { w, ..Default::default() }
    }

    /// Bytes held: (rows, table).
    pub fn bytes(&self) -> (usize, usize) {
        (self.rows.capacity() * 8 + self.heads.capacity() * 8 + self.wits.capacity() * 8, self.table.capacity() * 5)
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

    pub fn row(&self, i: usize) -> &[Val] {
        &self.rows[i * self.w..(i + 1) * self.w]
    }

    /// The row's index: `Ok` if it is new, `Err` if it is held already.
    pub fn insert(&mut self, row: &[Val]) -> Result<usize, usize> {
        let w = self.w;
        let h = crate::val::hash_row(0, row);
        let rows = &self.rows;
        if let Some(&i) = self.table.find(h, |&i| &rows[i as usize * w..(i as usize + 1) * w] == row) {
            return Err(i as usize);
        }
        let i = self.n;
        self.rows.extend_from_slice(row);
        self.n += 1;
        let rows = &self.rows;
        self.table.insert_unique(h, i as u32, |&j| crate::val::hash_row(0, &rows[j as usize * w..(j as usize + 1) * w]));
        Ok(i)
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
            index.insert_unique(crate::val::hash_row(1, key), i as u32, |&j| crate::val::hash_row(1, &rows[j as usize * w..j as usize * w + k]));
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
}

impl Arrangement {
    pub fn new(w: usize, ks: Vec<usize>) -> Arrangement {
        Arrangement { w, ks, batches: Vec::new(), pending: Vec::new() }
    }

    /// Bytes held: (rows, indexes).
    pub fn bytes(&self) -> (usize, usize) {
        let rows = self.batches.iter().map(|b| b.rows.capacity() * 8).sum::<usize>() + self.pending.capacity() * 8;
        (rows, self.batches.iter().flat_map(|b| &b.index).map(|x| x.capacity() * 5).sum())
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
            if self.batches[n - 2].rows.len() > merge_factor() * self.batches[n - 1].rows.len() {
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
        let h = crate::val::hash_row(1, key);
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
