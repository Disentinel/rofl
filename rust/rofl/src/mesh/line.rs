//! WHERE A VALUE BEGINS IN SORTED ROWS, BY A FORMULA. A value is a hash of what it is, so within one kind and one file the
//! sorted values of a large batch lie evenly: a row's place is all but a straight line over its first value. Some
//! hundreds of rows are told by one piece of sixteen bytes, where a table would hold six bytes or more for each, and the
//! place it gives is a few rows off at most: the look ends among the rows it came for.

use crate::mesh::val::Val;

/// How many rows a place may be off.
const OFF: f64 = 32.0;

#[derive(Clone, Copy)]
struct Piece {
    from: Val,
    at: u32,
    slope: f32,
}

#[derive(Clone, Default)]
pub struct Line {
    pieces: Vec<Piece>,
    /// Whether few rows begin with one value: then a longer key too is looked for from where its first value begins.
    pub few: bool,
}

impl Line {
    /// Of each value in order and the row it begins at; None where the pieces are no less than a table would be.
    pub fn of(firsts: impl Iterator<Item = (Val, u32)>, n: usize) -> Option<Line> {
        let mut pieces: Vec<Piece> = Vec::new();
        let (mut low, mut high, mut keys, mut among, mut last) = (0.0, f64::MAX, 0, 0, 0);
        let close = |pieces: &mut Vec<Piece>, low: f64, high: f64| {
            if let Some(p) = pieces.last_mut() {
                p.slope = if high == f64::MAX { 0.0 } else { (low + high) / 2.0 } as f32;
            }
        };
        for (v, at) in firsts {
            keys += 1;
            among += (at - last) as usize * (at - last) as usize;
            last = at;
            if let Some(p) = pieces.last() {
                let (x, y) = ((v - p.from) as f64, (at - p.at) as f64);
                let (l, h) = (f64::max(low, (y - OFF) / x), f64::min(high, (y + OFF) / x));
                if l <= h {
                    (low, high) = (l, h);
                    continue;
                }
            }
            close(&mut pieces, low, high);
            (low, high) = (0.0, f64::MAX);
            pieces.push(Piece { from: v, at, slope: 0.0 });
        }
        close(&mut pieces, low, high);
        among += (n - last as usize) * (n - last as usize);
        pieces.shrink_to_fit();
        (pieces.len() * 8 <= keys).then_some(Line { pieces, few: among <= 4 * n })
    }

    /// About where `v` begins.
    #[inline]
    pub fn about(&self, v: Val) -> usize {
        match self.pieces.partition_point(|p| p.from <= v) {
            0 => 0,
            i => {
                let p = &self.pieces[i - 1];
                let at = p.at as usize + ((v - p.from) as f32 * p.slope) as usize;
                self.pieces.get(i).map_or(at, |next| at.min(next.at as usize))
            }
        }
    }

    pub fn bytes(&self) -> usize {
        self.pieces.capacity() * 16
    }
}

/// The first of `n` things in order that is not `less`, looked for from `at` outward.
#[inline]
pub fn from(at: usize, n: usize, less: impl Fn(usize) -> bool) -> usize {
    let (mut lo, mut hi, mut step) = (at.min(n), at.min(n), 1);
    if lo < n && less(lo) {
        lo += 1;
        hi = lo;
        while hi < n && less(hi) {
            lo = hi + 1;
            hi = (hi + step).min(n);
            step *= 2;
        }
    } else {
        while lo > 0 && !less(lo - 1) {
            hi = lo - 1;
            lo = lo.saturating_sub(step);
            step *= 2;
        }
    }
    while lo < hi {
        let m = (lo + hi) / 2;
        if less(m) { lo = m + 1 } else { hi = m }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values spread evenly, in heaps, one beside the other and with many rows each: each begins where it is found.
    #[test]
    fn a_value_begins_where_it_is_found() {
        let mut x = 5u64;
        let mut next = |m: u64| {
            x = crate::mesh::val::fin(x.wrapping_add(1));
            x % m
        };
        let mut rows: Vec<Val> = (0..40_000).map(|_| next(u64::MAX)).collect();
        rows.extend((0..40_000).map(|_| 7 << 50 | next(1 << 30)));
        rows.extend((0..40_000).map(|i| (9 << 52) | (i / 3)));
        rows.extend([0, 0, u64::MAX, u64::MAX]);
        rows.sort_unstable();
        let firsts = (0..rows.len()).filter(|&i| i == 0 || rows[i] != rows[i - 1]).map(|i| (rows[i], i as u32));
        let line = Line::of(firsts, rows.len()).unwrap();
        assert!(line.few && line.pieces.len() < 2_000);
        for v in rows.iter().flat_map(|&v| [v.saturating_sub(1), v, v.saturating_add(1)]) {
            assert_eq!(from(line.about(v), rows.len(), |i| rows[i] < v), rows.partition_point(|&r| r < v));
        }
    }
}
