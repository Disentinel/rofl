//! THE PAGES CORE: a pass as meetings by key. A fact is filed under each key a premise asks it by (the relation, and
//! the values of the arguments bound when that premise is reached); a rule's partial instance meets only the facts
//! under its own key. Relations settle by strongly connected components, lowest first, each to its fixpoint by news:
//! the facts a round made new meet every rule of the component that reads them, at that premise, the rest of the body
//! read over all that stands. Conclusions go through `conclude`, so the store, its firings and the state are what any
//! pass writes. A pass this core cannot evaluate yet (`pages_unfit` says why) is evaluated by the rounds.
use super::*;


impl Sealed {
}




impl Eval {


















}

impl Eval {

}



/// The keys of the news a firing begun here reads at the nodes that met them, by their tags.
pub(super) type Sieves = Vec<(dist::Tag, dist::Sieve)>;

#[cfg(test)]
mod tests {
    use super::*;

    fn put(pg: &mut Pages, x: usize, id: FactId, key: impl Fn(FactId) -> u64) {
        pg.ix[x].put(key(id), id);
    }

    #[test]
    fn a_sealed_index_answers_below_what_it_took_since() {
        let key = |id: FactId| {
            let mut h = KeyHash::default();
            h.add(Term::int((id % 200_000) as i64));
            h.0
        };
        let mut pg = Pages::default();
        let x = pg.want(7, 1);
        for id in 0..400_000 {
            put(&mut pg, x, id, key);
        }
        assert!(pg.ix[x].pages.len() > 1);
        assert!(pg.seal() > 0);
        assert!(pg.ix[x].many.is_empty() && pg.ix[x].keys == 0);
        for id in 400_000..500_000 {
            put(&mut pg, x, id, key);
        }
        for j in [0, 1, 99_999, 100_000, 199_999] {
            let got: Vec<FactId> = pg.under(7, x, key(j), false).flatten().copied().collect();
            let want: Vec<FactId> = (0..500_000).filter(|id| id % 200_000 == j).collect();
            assert_eq!(got, want);
        }
        assert_eq!(pg.under(7, x, 12345, false).flatten().count(), 0);
    }
}
