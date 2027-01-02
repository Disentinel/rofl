//! ROWS WITH THEIR COMMON COLUMNS IN SHORT. Of a sorted batch of many rows a column often holds few values: the file of a
//! node, its line, a kind, a place among arguments. Such a column is a number of one or two bytes a row and the list of
//! its values beside it, small enough to stay near the processor; any other is the value itself. The bytes of a row lie
//! together, so a row is read in one place as before.
//!
//! A column of more values than 65 536 has no list: that would be read anywhere in memory, once a row. But where it is
//! the first, the rows are in its order, and a value is told by how far it is past one of a few said beside (`Runs`).

use crate::mesh::line;
use crate::mesh::val::Val;

/// The fewest rows worth it, and where memory matters.
const MIN: usize = 1 << 15;
const FEW: usize = 1 << 13;
/// The most values a list has.
const MOST: usize = 1 << 16;
/// The widest row packed: what a look reads a row into.
pub const WIDE: usize = 32;

/// How a column's bytes say its value.
#[derive(Clone)]
enum How {
    Whole,
    /// Its place among these.
    Of(Vec<Val>),
    /// Its lower bytes, where the rows are in its order.
    Run(Runs),
}

#[derive(Clone)]
struct Column {
    /// Where in a row's bytes it is, and which of eight bytes read there are its.
    at: usize,
    mask: u64,
    how: How,
}

#[derive(Clone)]
pub struct Pack {
    /// The rows, and eight bytes more for the last of them to be read by whole words.
    pub words: Vec<u64>,
    pub n: usize,
    stride: usize,
    columns: Vec<Column>,
}

/// THE UPPER BYTES OF A SORTED COLUMN: few rows begin others than the row before has.
#[derive(Clone)]
struct Runs {
    /// The row each run begins at; past the last, none.
    at: Vec<u32>,
    /// The upper bytes there, where they stand in the value: all of it where few rows are of many values.
    top: Vec<Val>,
    /// Of every `NEAR`th row, its run.
    near: Vec<u32>,
}

const NEAR: usize = 64;

impl Runs {
    /// The column cut where that takes the least, and the bytes of it a row keeps; of `n` rows.
    fn of(column: impl Iterator<Item = Val> + Clone, n: usize) -> Option<(Runs, usize)> {
        let mut many = [1; 8];
        let mut last = column.clone().next()?;
        for v in column.clone() {
            if v != last {
                let high = (63 - (v ^ last).leading_zeros()) as usize / 8;
                many[..high + 1].iter_mut().for_each(|m| *m += 1);
                last = v;
            }
        }
        // (`many[k]`: how often a byte from the `k`th up changes, counted once more than that; a run is read through, so
        // it is told dearer than the twelve bytes it takes)
        let (cost, k) = (0..8).map(|k| (n * k + many[k] * 32, k)).min()?;
        if cost >= n * 8 {
            return None;
        }
        let high = u64::MAX << (8 * k);
        let mut runs = Runs { at: Vec::with_capacity(many[k] + 1), top: Vec::with_capacity(many[k]), near: Vec::with_capacity(n.div_ceil(NEAR)) };
        for (i, v) in column.enumerate() {
            if runs.top.last() != Some(&(v & high)) {
                runs.at.push(i as u32);
                runs.top.push(v & high);
            }
            if i % NEAR == 0 {
                runs.near.push(runs.at.len() as u32 - 1);
            }
        }
        runs.at.push(u32::MAX);
        runs.at.shrink_to_fit();
        runs.top.shrink_to_fit();
        Some((runs, k))
    }

    /// The run row `i` is of.
    #[inline(always)]
    fn of_row(&self, i: usize) -> usize {
        let mut k = self.near[i / NEAR] as usize;
        while self.at[k + 1] as usize <= i {
            k += 1;
        }
        k
    }

    /// The upper bytes of row `i`.
    #[inline(always)]
    fn top(&self, i: usize) -> Val {
        self.top[self.of_row(i)]
    }

    /// The row that begins the run after row `i`'s.
    #[inline]
    fn till(&self, i: usize) -> usize {
        self.at[self.of_row(i) + 1] as usize
    }
}

/// The numbers given to the values of a column, in the order they came.
#[derive(Default)]
struct Numbers {
    /// (a value, its number and one)
    at: Vec<(Val, u32)>,
}

impl Numbers {
    /// The values of column `c` of `rows` and the number of each row's; None where there are more than `most`.
    fn of(&mut self, rows: &[Val], w: usize, c: usize, most: usize) -> Option<(Vec<Val>, Vec<u16>)> {
        let places = (2 * most).next_power_of_two();
        self.at.clear();
        self.at.resize(places, (0, 0));
        let (mut vals, mut nos) = (Vec::new(), Vec::with_capacity(rows.len() / w));
        let mut last = (0, 0u32);
        for r in rows.chunks_exact(w) {
            let v = r[c];
            if last.1 == 0 || last.0 != v {
                let mut k = crate::mesh::val::fin(v) as usize & (places - 1);
                while self.at[k].1 != 0 && self.at[k].0 != v {
                    k = (k + 1) & (places - 1);
                }
                if self.at[k].1 == 0 {
                    if vals.len() == most {
                        return None;
                    }
                    vals.push(v);
                    self.at[k] = (v, vals.len() as u32);
                }
                last = self.at[k];
            }
            nos.push((last.1 - 1) as u16);
        }
        vals.shrink_to_fit();
        Some((vals, nos))
    }
}

thread_local! {
    static NUMBERS: std::cell::RefCell<Numbers> = Default::default();
}

impl Pack {
    /// `rows` packed, where that takes a thirtieth of them or more away.
    pub fn of(rows: &[Val], w: usize) -> Option<Pack> {
        if !(1..=WIDE).contains(&w) || rows.len() / w < if crate::engine::memory_matters() { FEW } else { MIN } {
            return None;
        }
        let n = rows.len() / w;
        let (mut columns, mut numbers, mut stride, mut lists) = (Vec::new(), Vec::new(), 0, 0);
        NUMBERS.with_borrow_mut(|nos| {
            for c in 0..w {
                let (mut how, mut bytes, mut no) = (How::Whole, 8, Vec::new());
                if let Some((of, at)) = nos.of(rows, w, c, MOST.min(n / 2)) {
                    (bytes, no) = (if of.len() <= 256 { 1 } else { 2 }, at);
                    how = How::Of(of);
                }
                if let Some((runs, k)) = (c == 0).then(|| Runs::of(rows.chunks_exact(w).map(|r| r[0]), n)).flatten() {
                    let by_runs = How::Run(runs);
                    if n * k + by_runs.beside() <= n * bytes + how.beside() {
                        (how, bytes) = (by_runs, k);
                    }
                }
                let k = Column { at: stride, mask: if bytes == 0 { 0 } else { u64::MAX >> (64 - 8 * bytes) }, how };
                lists += k.how.beside();
                columns.push(k);
                numbers.push(no);
                stride += bytes;
            }
        });
        if (n * stride + lists) * 8 > n * w * 62 {
            return None;
        }
        let len = (n * stride).div_ceil(8) + 1;
        let mut words: Vec<u64> = crate::mesh::spill::column(|| Vec::with_capacity(len));
        words.resize(len, 0);
        let to = crate::mesh::image::bytes_mut(&mut words);
        for (i, r) in rows.chunks_exact(w).enumerate() {
            for (c, k) in columns.iter().enumerate() {
                let x = if let How::Of(_) = k.how { numbers[c][i] as u64 } else { r[c] & k.mask };
                let at = i * stride + k.at;
                let had = u64::from_le_bytes(to[at..at + 8].try_into().unwrap());
                to[at..at + 8].copy_from_slice(&(had | x).to_le_bytes());
            }
        }
        Some(Pack { words, n, stride, columns })
    }

    /// The bytes row `i` has for the column `k`.
    #[inline(always)]
    fn bytes(&self, k: &Column, i: usize) -> u64 {
        let at = i * self.stride + k.at;
        let b = crate::mesh::image::bytes(&self.words);
        assert!(at + 8 <= b.len());
        // SAFETY: eight bytes from `at` on lie in `b`, as just asked
        u64::from_le(unsafe { b.as_ptr().add(at).cast::<u64>().read_unaligned() }) & k.mask
    }

    /// The value row `i` has in the column `k`.
    #[inline(always)]
    fn read(&self, k: &Column, i: usize) -> Val {
        let x = self.bytes(k, i);
        match &k.how {
            How::Whole => x,
            How::Of(of) => of[x as usize],
            How::Run(runs) => runs.top(i) | x,
        }
    }

    /// Column `c` of row `i`.
    #[inline]
    pub fn get(&self, i: usize, c: usize) -> Val {
        self.read(&self.columns[c], i)
    }

    /// Row `i`, written to the front of `to`.
    #[inline]
    pub fn row<'a>(&self, i: usize, to: &'a mut [Val; WIDE]) -> &'a [Val] {
        for (x, k) in to.iter_mut().zip(&self.columns) {
            *x = self.read(k, i);
        }
        &to[..self.columns.len()]
    }

    /// The first row that begins with `key`, looked for from row `near` outward, where the first column lies by runs: the
    /// runs say the upper bytes, and among the rows of one the lower bytes alone are read.
    #[inline]
    pub fn first(&self, near: usize, key: &[Val]) -> Option<Option<usize>> {
        let c = &self.columns[0];
        let How::Run(runs) = &c.how else { return None };
        let (high, low) = (key[0] & !c.mask, key[0] & c.mask);
        let near = near.min(self.n - 1);
        let r = line::from(runs.near[near / NEAR] as usize, runs.top.len(), |r| runs.top[r] < high);
        if runs.top.get(r) != Some(&high) {
            return Some(None);
        }
        let (from, to) = (runs.at[r] as usize, (runs.at[r + 1] as usize).min(self.n));
        let mut i = from;
        if c.mask != 0 {
            i += line::from(near.clamp(from, to) - from, to - from, |i| self.bytes(c, from + i) < low);
            if i == to || self.bytes(c, i) != low {
                return Some(None);
            }
        }
        if key.len() > 1 {
            i = line::from(i, self.n, |i| self.less(i, key));
            return Some((i < self.n && self.begins(i, key)).then_some(i));
        }
        Some(Some(i))
    }

    /// Each row from the `start`-th on that begins with `key` as that one does, with its place. A key's bytes are the same
    /// in all of them, and its values are not read again.
    #[inline]
    pub fn each(&self, start: usize, key: &[Val], mut f: impl FnMut(usize, &[Val])) {
        let (k, w) = (key.len(), self.columns.len());
        let mut buf = [0; WIDE];
        buf[..k].copy_from_slice(key);
        if k == w {
            return f(start, key);
        }
        let till = if let How::Run(runs) = &self.columns[0].how { runs.till(start).min(self.n) } else { self.n };
        let b = crate::mesh::image::bytes(&self.words);
        let of = |i: usize| &b[i * self.stride..i * self.stride + self.columns[k].at];
        let first = of(start);
        for i in start..till {
            if i > start && !alike(of(i), first) {
                break;
            }
            for (x, c) in buf[k..w].iter_mut().zip(&self.columns[k..]) {
                *x = self.read(c, i);
            }
            f(i, &buf[..w]);
        }
    }

    /// Whether row `i` begins with `key`.
    #[inline]
    pub fn begins(&self, i: usize, key: &[Val]) -> bool {
        key.iter().zip(&self.columns).all(|(x, k)| *x == self.read(k, i))
    }

    /// Whether row `i` begins with less than `key`.
    #[inline]
    pub fn less(&self, i: usize, key: &[Val]) -> bool {
        for (x, k) in key.iter().zip(&self.columns) {
            let v = self.read(k, i);
            if v != *x {
                return v < *x;
            }
        }
        false
    }

    /// Bytes of its lists of values.
    pub fn lists(&self) -> usize {
        self.columns.iter().map(|k| k.how.beside()).sum()
    }

    /// The rows as they were.
    pub fn whole(&self) -> Vec<Val> {
        let mut out = Vec::with_capacity(self.n * self.columns.len());
        let mut buf = [0; WIDE];
        (0..self.n).for_each(|i| out.extend_from_slice(self.row(i, &mut buf)));
        out
    }
}

/// The same bytes: a few, compared here and not by a call.
#[inline(always)]
fn alike(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

impl How {
    /// The bytes it takes beside the rows.
    fn beside(&self) -> usize {
        match self {
            How::Whole => 0,
            How::Of(of) => of.capacity() * 8,
            How::Run(runs) => runs.at.capacity() * 4 + runs.top.capacity() * 8 + runs.near.capacity() * 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_packed_are_the_rows() {
        let n = MIN as u64;
        let mut rows: Vec<[u64; 4]> = (0..n).map(|i| [crate::mesh::val::fin(i), i % 7, i % 2_000, 5]).collect();
        rows.sort_unstable();
        let flat = rows.as_flattened();
        let p = Pack::of(flat, 4).expect("three columns of few values");
        assert_eq!(p.stride, 7 + 1 + 2 + 1);
        assert!(p.whole() == flat);
        let mut buf = [0; WIDE];
        for i in (0..n as usize).step_by(97) {
            assert_eq!(p.row(i, &mut buf), rows[i]);
            assert!(p.begins(i, &rows[i][..3]) && !p.less(i, &rows[i]) && p.less(i, &[u64::MAX]));
            assert_eq!(p.less(i, &rows[5]), rows[i] < rows[5]);
            for k in 1..=4 {
                let mut got = Vec::new();
                let first = rows.partition_point(|r| r[..k] < rows[i][..k]);
                p.each(first, &rows[i][..k], |at, r| got.push((at, r.to_vec())));
                let want: Vec<_> = (first..).zip(&rows[first..]).take_while(|(_, r)| r[..k] == rows[i][..k]).map(|(at, r)| (at, r.to_vec())).collect();
                assert_eq!(got, want);
            }
            for k in 1..4 {
                let first = rows.partition_point(|r| r[..k] < rows[i][..k]);
                for near in [0, i, i + 90, n as usize] {
                    assert_eq!(p.first(near, &rows[i][..k]), Some(Some(first)));
                    assert_eq!(p.first(near, &[rows[i][0] + 1, 3, 3][..k]), Some(None));
                }
            }
        }
        // (one column, its values in heaps far from each other, some at the very ends)
        let mut one: Vec<u64> = (0..n).map(|i| (i % 5) << 61 | crate::mesh::val::fin(i) >> 30).chain([0, u64::MAX - 1, u64::MAX]).collect();
        one.sort_unstable();
        let p = Pack::of(&one, 1).expect("four bytes of eight");
        assert!(p.stride == 4 && p.whole() == one);
        // (many rows of a value: it is said once for them)
        let many: Vec<[u64; 2]> = (0..n).map(|i| [(i / 40) << 20, crate::mesh::val::fin(i / 40) + i % 40]).collect();
        let p = Pack::of(many.as_flattened(), 2).expect("the first column said by its runs");
        assert_eq!(p.stride, 8);
        assert!(p.whole() == many.as_flattened());
        for i in (0..n as usize).step_by(97) {
            assert_eq!(p.first(i + 50, &many[i][..1]), Some(Some(i / 40 * 40)));
            let mut got = 0;
            p.each(i / 40 * 40, &many[i][..1], |at, r| got += (r == many[at]) as usize);
            assert_eq!(got, 40.min(n as usize - i / 40 * 40));
            assert_eq!(p.first(i + 50, &many[i]), Some(Some(i)));
            assert_eq!(p.first(i, &[many[i][0] + 1]), Some(None));
        }
    }
}
