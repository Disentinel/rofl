//! A TABLE KEPT IN THE ORDER OF ITS HASHES. An entry lies at its home, the share of the table its hash is of all hashes,
//! or after it, with no gap between, the entries in the order of their hashes. So a table grows by being read once from
//! end to end, by a seventh and not to twice its room: six sevenths of it are full on the average, where a table of a
//! power of two places stands at two thirds.

/// What a table holds: an entry of some words, the hash it lies by, and one that is none.
pub trait Slot: Copy + PartialEq {
    const NONE: Self;
    fn hash(&self) -> u64;
}

/// A hash of 80 bits.
impl Slot for [u16; 5] {
    const NONE: Self = [0; 5];
    #[inline]
    fn hash(&self) -> u64 {
        (self[3] as u64) << 48 | (self[2] as u64) << 32 | (self[1] as u64) << 16 | self[0] as u64
    }
}

/// Half a hash and a place.
impl Slot for u64 {
    const NONE: Self = u64::MAX;
    #[inline]
    fn hash(&self) -> u64 {
        self & !0xffff_ffff
    }
}

#[derive(Clone)]
struct Piece<T> {
    at: Vec<T>,
    /// The homes, fewer than the places by what the last of them may push past the end.
    homes: usize,
    n: usize,
}

impl<T: Slot> Piece<T> {
    fn of(n: usize, held: impl Iterator<Item = T>, bits: u32) -> Piece<T> {
        let homes = n + n / 4 + 8;
        let mut at = Vec::with_capacity(homes + 32);
        let mut count = 0;
        for x in held {
            let home = home(x.hash() << bits, homes);
            while at.len() < home {
                at.push(T::NONE);
            }
            at.push(x);
            count += 1;
        }
        at.resize(at.len().max(homes) + 1, T::NONE);
        Piece { at, homes, n: count }
    }

    fn held(&self) -> impl Iterator<Item = T> + '_ {
        self.at.iter().copied().filter(|x| *x != T::NONE)
    }

    /// Where an entry of this hash is to be put: after those of a hash no greater.
    fn insert(&mut self, x: T, bits: u32) {
        if (self.n + 1) * 25 > self.homes * 23 {
            *self = Self::of(self.n + 1, self.held(), bits);
        }
        loop {
            let (h, mut i) = (x.hash(), home(x.hash() << bits, self.homes));
            while i < self.at.len() && self.at[i] != T::NONE && self.at[i].hash() <= h {
                i += 1;
            }
            let Some(j) = (i..self.at.len()).find(|&j| self.at[j] == T::NONE) else {
                // (the last of them full to the end)
                *self = Self::of(self.n + 1, self.held(), bits);
                continue;
            };
            self.at.copy_within(i..j, i + 1);
            self.at[i] = x;
            self.n += 1;
            return;
        }
    }
}

#[inline]
fn home(h: u64, homes: usize) -> usize {
    ((h as u128 * homes as u128) >> 64) as usize
}

/// The table: one piece, or many by the leading bits of the hash once it is large, so that one that grows holds only a
/// piece of itself twice.
#[derive(Clone, Default)]
pub struct Dense<T> {
    pieces: Vec<Piece<T>>,
    bits: u32,
    n: usize,
}

const PIECES: u32 = 5;
const LARGE: usize = 1 << 13;

impl<T: Slot> Dense<T> {
    pub fn len(&self) -> usize {
        self.n
    }

    /// The bytes it takes.
    pub fn bytes(&self) -> usize {
        self.pieces.iter().map(|p| p.at.capacity()).sum::<usize>() * std::mem::size_of::<T>()
    }

    pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
        self.pieces.iter().flat_map(Piece::held)
    }

    #[inline]
    fn piece(&self, h: u64) -> usize {
        h.checked_shr(64 - self.bits).unwrap_or(0) as usize
    }

    /// The place of the hash `h` brought near, to be looked at soon.
    #[inline]
    pub fn fetch(&self, h: u64) {
        if let Some(p) = self.pieces.get(self.piece(h)) {
            prefetch(&p.at[home(h << self.bits, p.homes)]);
        }
    }

    /// The first entry of the hash `h` that `is` holds of.
    #[inline]
    pub fn find(&self, h: u64, mut is: impl FnMut(&T) -> bool) -> Option<T> {
        let p = self.pieces.get(self.piece(h))?;
        for x in &p.at[home(h << self.bits, p.homes)..] {
            if *x == T::NONE || x.hash() > h {
                return None;
            }
            if x.hash() == h && is(x) {
                return Some(*x);
            }
        }
        None
    }

    /// `x`, not held yet, put in.
    pub fn insert(&mut self, x: T) {
        debug_assert!(x != T::NONE);
        if self.pieces.is_empty() {
            self.pieces.push(Piece::of(4, std::iter::empty(), 0));
        }
        if self.bits == 0 && self.n >= LARGE {
            let of = self.pieces.pop().unwrap();
            let mut held = of.held().peekable();
            self.bits = PIECES;
            for k in 0..1u64 << PIECES {
                let mine: Vec<T> = std::iter::from_fn(|| held.next_if(|x| x.hash() >> (64 - PIECES) == k)).collect();
                self.pieces.push(Piece::of(mine.len(), mine.into_iter(), PIECES));
            }
        }
        let k = self.piece(x.hash());
        self.pieces[k].insert(x, self.bits);
        self.n += 1;
    }
}

/// WHERE THE KEYS OF SORTED ROWS BEGIN, made once of them all: the number of a row and sixteen bits of its key's hash
/// beside each other, so that a look reads one line of memory and then the row. Four fifths full.
#[derive(Clone, Default)]
pub struct Finder {
    at: Vec<[u16; 3]>,
    homes: usize,
    /// The place among the key lengths of the one whose index this length is read by: its own, or a shorter one's.
    pub via: usize,
}

const FREE: [u16; 3] = [u16::MAX; 3];

impl Finder {
    /// Room for `n` keys, of the length read by `via`.
    pub fn of(n: usize, via: usize) -> Finder {
        let homes = n + n / 4 + 1;
        Finder { at: vec![FREE; if n == 0 { 0 } else { homes + 1 }], homes, via }
    }

    /// Row `i` begins the key of hash `h`, which no other does.
    pub fn put(&mut self, h: u64, i: u32) {
        let mut k = home(h, self.homes);
        while self.at[k] != FREE {
            k += 1;
            // (one place past the homes stays free, where a look ends)
            if k == self.at.len() - 1 {
                self.at.push(FREE);
            }
        }
        self.at[k] = [i as u16, (i >> 16) as u16, h as u16];
    }

    #[inline]
    pub fn fetch(&self, h: u64) {
        if let Some(x) = self.at.get(home(h, self.homes)) {
            prefetch(x);
        }
    }

    /// The row that begins the key of hash `h`, of which `is` says whether it does.
    #[inline]
    pub fn find(&self, h: u64, mut is: impl FnMut(u32) -> bool) -> Option<u32> {
        let mut k = home(h, self.homes);
        while let Some(&x) = self.at.get(k).filter(|x| **x != FREE) {
            let i = x[0] as u32 | (x[1] as u32) << 16;
            if x[2] == h as u16 && is(i) {
                return Some(i);
            }
            k += 1;
        }
        None
    }

    pub fn bytes(&self) -> usize {
        self.at.capacity() * 6
    }
}

/// The line of memory `x` lies in asked for, and not waited for.
#[inline(always)]
pub fn prefetch<T>(x: &T) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: a hint, which reads nothing
    unsafe {
        std::arch::x86_64::_mm_prefetch::<{ std::arch::x86_64::_MM_HINT_T0 }>((x as *const T).cast())
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: a hint, which reads nothing
    unsafe {
        std::arch::asm!("prfm pldl1keep, [{}]", in(reg) x as *const T, options(nostack, preserves_flags, readonly))
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let _ = x;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Entries at random, many of one hash and many near the end: each is found, and nothing else is.
    #[test]
    fn what_was_put_in_is_found() {
        let mut t = Dense::<[u16; 5]>::default();
        let mut x = 7u64;
        let mut put = Vec::new();
        for i in 1..60_000u16 {
            x = crate::mesh::val::fin(x.wrapping_add(i as u64));
            let h = match i % 7 {
                0 => u64::MAX - (i as u64 % 90),
                1 => 1 << 40,
                _ => x,
            };
            // (so many of one hash that they are looked through one by one, no more)
            if i % 7 == 1 && i > 2_000 {
                continue;
            }
            let e = [h as u16, (h >> 16) as u16, (h >> 32) as u16, (h >> 48) as u16, i];
            assert!(t.find(h, |y| *y == e).is_none());
            t.insert(e);
            put.push(e);
            if i % 1_000 == 0 {
                assert!(put.iter().all(|e| t.find(e.hash(), |y| y == e).is_some()));
            }
        }
        assert_eq!((t.len(), t.iter().count()), (put.len(), put.len()));
        assert!(t.iter().zip(t.iter().skip(1)).all(|(a, b)| a.hash() <= b.hash()));
    }

    #[test]
    fn a_key_is_found_where_it_begins() {
        for n in [0u32, 1, 2, 7, 50_000] {
            let h = |i: u32| if i.is_multiple_of(5) { u64::MAX - (i % 40) as u64 } else { crate::mesh::val::fin(i as u64 + 1) };
            let mut f = Finder::of(n as usize, 0);
            (0..n).filter(|i| i % 5 != 0 || *i < 200).for_each(|i| f.put(h(i), i));
            assert!((0..n).filter(|i| i % 5 != 0 || *i < 200).all(|i| f.find(h(i), |j| j == i) == Some(i)));
            assert_eq!(f.find(crate::mesh::val::fin(1 << 40), |_| true).filter(|_| n < 8), None);
        }
    }
}
