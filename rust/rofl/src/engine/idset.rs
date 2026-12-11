//! A set of fact ids as bitmaps of 2^10 ids each: an id put or asked in one step, the set walked in id order.

use crate::store::{FactId, FxMap};

const BITS: u32 = 10;
const WORDS: usize = 1 << (BITS - 6);

#[derive(Clone, Default, Debug)]
pub(crate) struct IdSet {
    pages: FxMap<u32, Box<[u64; WORDS]>>,
    n: usize,
}

impl IdSet {
    pub fn insert(&mut self, id: FactId) -> bool {
        let p = self.pages.entry(id >> BITS).or_insert_with(|| Box::new([0; WORDS]));
        let (w, b) = ((id as usize & ((1 << BITS) - 1)) >> 6, 1u64 << (id & 63));
        let new = p[w] & b == 0;
        p[w] |= b;
        self.n += new as usize;
        new
    }

    pub fn contains(&self, id: &FactId) -> bool {
        self.pages.get(&(id >> BITS)).is_some_and(|p| p[(*id as usize & ((1 << BITS) - 1)) >> 6] >> (id & 63) & 1 != 0)
    }

    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The ids in their order.
    pub fn iter(&self) -> impl Iterator<Item = FactId> + '_ {
        let mut at: Vec<u32> = self.pages.keys().copied().collect();
        at.sort_unstable();
        at.into_iter().flat_map(move |k| {
            let p = &self.pages[&k];
            (0..WORDS).flat_map(move |w| {
                let mut x = p[w];
                std::iter::from_fn(move || {
                    (x != 0).then(|| {
                        let b = x.trailing_zeros();
                        x &= x - 1;
                        (k << BITS) | (w as u32) << 6 | b
                    })
                })
            })
        })
    }

    pub fn retain(&mut self, mut f: impl FnMut(&FactId) -> bool) {
        let gone: Vec<FactId> = self.iter().filter(|id| !f(id)).collect();
        for id in gone {
            self.remove(id);
        }
    }

    pub fn remove(&mut self, id: FactId) -> bool {
        let Some(p) = self.pages.get_mut(&(id >> BITS)) else { return false };
        let (w, b) = ((id as usize & ((1 << BITS) - 1)) >> 6, 1u64 << (id & 63));
        let was = p[w] & b != 0;
        p[w] &= !b;
        self.n -= was as usize;
        if was && p.iter().all(|x| *x == 0) {
            self.pages.remove(&(id >> BITS));
        }
        was
    }
}

impl<'a> IntoIterator for &'a IdSet {
    type Item = FactId;
    type IntoIter = Box<dyn Iterator<Item = FactId> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

impl IntoIterator for IdSet {
    type Item = FactId;
    type IntoIter = std::vec::IntoIter<FactId>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter().collect::<Vec<_>>().into_iter()
    }
}

impl Extend<FactId> for IdSet {
    fn extend<I: IntoIterator<Item = FactId>>(&mut self, ids: I) {
        for id in ids {
            self.insert(id);
        }
    }
}

impl<'a> Extend<&'a FactId> for IdSet {
    fn extend<I: IntoIterator<Item = &'a FactId>>(&mut self, ids: I) {
        self.extend(ids.into_iter().copied());
    }
}

impl FromIterator<FactId> for IdSet {
    fn from_iter<I: IntoIterator<Item = FactId>>(ids: I) -> Self {
        let mut s = IdSet::default();
        s.extend(ids);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_come_back_in_order_once() {
        let mut s = IdSet::default();
        for id in [70_000, 3, 64, 3, 16_383, 16_384, 0] {
            s.insert(id);
        }
        assert_eq!(s.len(), 6);
        assert_eq!(s.iter().collect::<Vec<_>>(), vec![0, 3, 64, 16_383, 16_384, 70_000]);
        assert!(s.contains(&64) && !s.contains(&65));
        s.retain(|&id| id % 2 == 0);
        assert_eq!(s.iter().collect::<Vec<_>>(), vec![0, 64, 16_384, 70_000]);
    }
}
