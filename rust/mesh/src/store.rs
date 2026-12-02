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
}

impl Set {
    pub fn new(w: usize) -> Set {
        Set { w, ..Default::default() }
    }

    pub fn row(&self, i: usize) -> &[Val] {
        &self.rows[i * self.w..(i + 1) * self.w]
    }

    /// The row's index if it is new.
    pub fn insert(&mut self, row: &[Val]) -> Option<usize> {
        let w = self.w;
        let h = crate::val::hash_row(0, row);
        let rows = &self.rows;
        if self.table.find(h, |&i| &rows[i as usize * w..(i as usize + 1) * w] == row).is_some() {
            return None;
        }
        let i = self.n;
        self.rows.extend_from_slice(row);
        self.n += 1;
        let rows = &self.rows;
        self.table.insert_unique(h, i as u32, |&j| crate::val::hash_row(0, &rows[j as usize * w..(j as usize + 1) * w]));
        Some(i)
    }
}

pub struct Batch {
    pub tag: u64,
    pub rows: Vec<Val>,
    /// Where each key's rows begin, by the hash of the key.
    index: HashTable<u32>,
}

impl Batch {
    fn new(tag: u64, rows: Vec<Val>, w: usize, k: usize) -> Batch {
        let mut index = HashTable::new();
        if k > 0 && w > 0 {
            let n = rows.len() / w;
            index.reserve(n / 2 + 1, |_| 0);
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
        }
        Batch { tag, rows, index }
    }
}

pub struct Arrangement {
    pub w: usize,
    pub k: usize,
    pub batches: Vec<Batch>,
    pub pending: Vec<Val>,
}

impl Arrangement {
    pub fn new(w: usize, k: usize) -> Arrangement {
        Arrangement { w, k, batches: Vec::new(), pending: Vec::new() }
    }

    pub fn len(&self) -> usize {
        if self.w == 0 {
            return self.batches.iter().map(|b| b.rows.len()).sum();
        }
        self.batches.iter().map(|b| b.rows.len() / self.w).sum()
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
            self.batches.push(Batch::new(tag, rows, w, self.k));
        }
        self.batches.push(Batch::new(tag, rows, w, self.k));
    }

    #[inline]
    pub fn look(&self, key: &[Val], ver: Ver, cur: u64, mut f: impl FnMut(&[Val])) {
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
            let Some(&start) = b.index.find(h, |&i| &rows[i as usize * w..i as usize * w + k] == key) else { continue };
            let n = rows.len() / w;
            let mut i = start as usize;
            while i < n && &rows[i * w..i * w + k] == key {
                f(&rows[i * w..(i + 1) * w]);
                i += 1;
            }
        }
    }

    pub fn any(&self, key: &[Val]) -> bool {
        let mut found = false;
        self.look(key, Ver::All, 0, |_| found = true);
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
