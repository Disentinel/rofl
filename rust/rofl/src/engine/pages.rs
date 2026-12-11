//! THE PAGES CORE: a pass as meetings by key. A fact is filed under each key a premise asks it by (the relation, and
//! the values of the arguments bound when that premise is reached); a rule's partial instance meets only the facts
//! under its own key. Relations settle by strongly connected components, lowest first, each to its fixpoint by news:
//! the facts a round made new meet every rule of the component that reads them, at that premise, the rest of the body
//! read over all that stands. Conclusions go through `conclude`, so the store, its firings and the state are what any
//! pass writes. A pass this core cannot evaluate yet (`pages_unfit` says why) is evaluated by the rounds.
use super::*;

/// The facts a pass reads, each a row of its book and arguments, filed under every key a premise asks it by.
#[derive(Default)]
struct Pages {
    /// the books that are the kernel's ledgers, which a book left open does not range over
    kernel: FxSet<Sym>,
    all: FxMap<Sym, Vec<FactId>>,
    /// the facts of a relation by the hash of the values a key binds, in pages by the key: what a hash shares by
    /// chance a meeting drops; a fact's id where the key holds one, else `MANY` and the place of its list in `many`
    ix: Vec<Paged>,
    /// what each index held when the memory wall sealed it, below what it took since (`Sealed`)
    sealed: Vec<Vec<Sealed>>,
    /// each index's relation and mask, and whether it is open: filled and kept up while a component reads it
    ix_rel: Vec<(Sym, u64)>,
    open: Vec<bool>,
    ix_of: FxMap<(Sym, u64), usize>,
    masks: FxMap<Sym, Vec<(u64, usize)>>,
    /// the round of news each fact came in, by its id (`NO_ROW` for a fact not filed), and the round being met
    news_of: Vec<u32>,
    round: u32,
    /// the round's news by relation, and by the key a step that meets them asks them by
    news: FxMap<Sym, Vec<FactId>>,
    news_by: FxMap<(Sym, u64), std::sync::OnceLock<FxMap<u64, Vec<FactId>>>>,
    /// ON SEVERAL NODES: the keys of the round's news by those masks, sent with an order begun on the others
    news_keys: FxMap<(Sym, u64), std::sync::OnceLock<dist::Sieve>>,
    /// ON SEVERAL NODES: which node holds and meets what, and the facts this one meets as news, by id and of `all`
    part: Option<dist::Part>,
    /// ON SEVERAL NODES: the pages held elsewhere that this node asked for and holds since (`dist::page_key`)
    cached: FxSet<u64>,
    mine: Vec<u64>,
    all_mine: FxMap<Sym, Vec<FactId>>,
    /// AN EDIT: facts filed that died are skipped; the facts a negation meets as news, by relation; whether a firing
    /// found is withdrawn instead of concluded (and a negation met as news is not asked again), and those withdrawn
    edit: bool,
    neg_news: FxMap<Sym, Vec<FactId>>,
    withdraw: bool,
    withdrawn: std::cell::RefCell<Vec<(FactId, Sym, Vec<PremRef>)>>,
    /// the facts the news filed, in an edit
    made: Vec<FactId>,
}

/// An index in pages: a key's page is bits of its hash that the tables within leave alone (the low bits place a key
/// in its page's table, the top seven tell keys apart in a group), so a page is a table of its own, as small as
/// `PAGE` keys, which a step reads whole and the memory wall can lay down whole. A key that holds more than one fact
/// holds `MANY` and the place of their list among its page's, so that a page is filled alone.
#[derive(Default)]
struct Paged {
    pages: Vec<hashbrown::HashTable<(FactId, u32)>>,
    many: Vec<Vec<Vec<FactId>>>,
    keys: usize,
    /// the ids in the lists, counted as they come so that the bytes are said without walking them
    listed: usize,
}

impl Paged {
    fn capacity(&self) -> usize {
        self.pages.iter().map(|t| t.capacity()).sum()
    }
    fn lists(&self) -> usize {
        self.many.iter().map(|m| m.len()).sum()
    }
}

/// An index as the memory wall sealed it: its pages copied once as a column (`arena::appended`), so that they lie on
/// disk and only what a step reads comes back; a key that held more than one fact holds `MANY` and the place in
/// `many` of their count, the facts after it.
struct Sealed {
    pages: Vec<hashbrown::HashTable<(FactId, u32)>>,
    many: Vec<FactId>,
}

impl Sealed {
}

impl Pages {


    /// The index of the facts of `rel` by the arguments `mask` binds.
    fn want(&mut self, rel: Sym, mask: u64) -> usize {
        if mask == 0 {
            return usize::MAX;
        }
        if let Some(&x) = self.ix_of.get(&(rel, mask)) {
            return x;
        }
        let x = self.ix.len();
        self.ix.push(Paged::default());
        self.sealed.push(Vec::new());
        self.ix_rel.push((rel, mask));
        self.open.push(false);
        self.ix_of.insert((rel, mask), x);
        x
    }



    /// Index `x` emptied: nothing read later asks it.
    fn close_ix(&mut self, x: usize) {
        if !self.open[x] {
            return;
        }
        self.open[x] = false;
        let (rel, _) = self.ix_rel[x];
        if let Some(ms) = self.masks.get_mut(&rel) {
            ms.retain(|&(_, y)| y != x);
        }
        self.ix[x] = Paged::default();
        self.sealed[x].clear();
    }

    /// What `seal` would move: the open indexes and their lists.
    fn sealable(&self) -> usize {
        self.ix.iter().map(|m| m.capacity() * 9 + m.listed * 4).sum::<usize>()
    }





    /// Whether this node met fact `id` as news.
    fn met(&self, id: FactId) -> bool {
        self.mine.get(id as usize / 64).is_some_and(|w| w & (1 << (id % 64)) != 0)
    }

    /// Fact `id` met as news here.
    fn meet(&mut self, rel: Sym, id: FactId) {
        let w = id as usize / 64;
        if self.mine.len() <= w {
            self.mine.resize(w + 1, 0);
        }
        self.mine[w] |= 1 << (id % 64);
        self.all_mine.entry(rel).or_default().push(id);
    }

    /// Whether another node meets fact `id` as news.
    fn theirs(&self, id: FactId) -> bool {
        self.part.is_some() && self.mine.get(id as usize / 64).is_none_or(|w| w & (1 << (id % 64)) == 0)
    }





}

#[derive(Default)]
struct KeyHash(u64);

impl KeyHash {
}

/// One element of a body in the order a firing reads it, and the arguments bound when it is read (bit 0 the book,
/// bit i + 1 argument i).
#[derive(Clone, Copy)]
struct Step {
    at: usize,
    mask: u64,
    ix: usize,
    /// a premise written before the one a new fact met: it reads only the facts older than this round's news, so
    /// that a conclusion of two new facts is found once
    old: bool,
    /// the premise the round's news meets: it reads only the news
    news: bool,
    /// ON SEVERAL NODES: the first step of the whole order, which reads the facts this node meets; the place of the
    /// argument whose value says the node that holds what the step reads (`NO_ROUTE`: this one); the step's order
    /// (`Fired::order`) and place in it
    mine: bool,
    route: u8,
    ord: u16,
    pos: u16,
    /// ON SEVERAL NODES: an aggregate over one premise asked by a variable bound before it, the place of that
    /// argument (`NO_ROUTE`: none)
    agg: u8,
}

/// A rule and the orders its body is read in: whole, and from a new fact at each premise.
struct Fired {
    r: Rc<ERule>,
    whole: Vec<Step>,
    from: Vec<(usize, Vec<Step>)>,
    /// from news at a premise not first in its order, the order that begins at them: taken where they are fewer than
    /// what the first step reads
    ahead: Vec<(usize, Vec<Step>)>,
    /// the rule's variables, a slot each
    vars: Vec<Sym>,
    /// each premise and negation as patterns over the slots: its book, then its arguments
    pats: Vec<Vec<Pat>>,
    /// each premise whose book is a variable not bound where it is written: it does not range over the kernel's books
    open_book: Vec<bool>,
    /// each premise and negation on a closure answered from its trees: the closure
    closure: Vec<Option<usize>>,
    /// each negation's slots that nothing else in the rule names (`not r(_, X)`): another row may block it
    alone: Vec<Vec<usize>>,
    /// solved without writing (`pure`), so on the threads
    pure: bool,
    /// its component and place there, alike on every node
    id: (u32, u32),
}

impl Fired {




    fn steps(&self, at: Option<usize>) -> &[Step] {
        match at {
            None => &self.whole[..],
            Some(i) => &self.from.iter().find(|(k, _)| *k == i).unwrap().1[..],
        }
    }


    fn orders_mut(&mut self) -> impl Iterator<Item = &mut Vec<Step>> {
        std::iter::once(&mut self.whole).chain(self.from.iter_mut().chain(self.ahead.iter_mut()).map(|(_, o)| o))
    }

    fn subst(&self, b: &[Option<Term>]) -> Subst {
        self.vars.iter().zip(b).filter_map(|(v, t)| t.map(|t| (*v, t))).collect()
    }
}

/// Why the core hands a pass back: a part of the language it does not evaluate yet met on the way.
struct Back;

impl Eval {
    /// Whether the pages core evaluates this pass: a fresh pass of a world whose rules read and conclude plain
    /// relations, by premises, negations and builtins.
    /// What of this pass the pages core does not evaluate yet, if anything.
    fn pages_unfit(&self, rules: &[Rc<ERule>]) -> Option<&'static str> {
        // (a premise of the first tick is read as one of this tick, in the first; a conclusion of the next is staged,
        // its firing the least where the order is not observed)
        let plain = |l: &Lit| l.temporal != Temporal::Next && !self.demand.on(l.rel);
        let head = |l: &Lit| !self.demand.on(l.rel) && (l.temporal == Temporal::Now || l.temporal == Temporal::Next && self.store.unordered);
        let world = [
            (self.mode != Mode::Rounds, "strata"),
            (self.store.tick != 0, "tick"),
            (self.well_founded, "well_founded"),
            (self.lat.has_cells(), "cells"),
            (!self.demand.by_rel.is_empty(), "demand"),
            (!self.shrug_readers.is_empty(), "shrug"),
            (self.add.adding, "adding"),
            (self.wall.resume_at.is_some(), "resume"),
            (!self.store.kept_layer.is_empty(), "kept_layer"),
            (self.answer.reads_provenance, "provenance"),
        ];
        if let Some((_, why)) = world.iter().find(|(c, _)| *c) {
            return Some(why);
        }
        for r in rules {
            let why = if r.has_thr {
                "threshold"
            } else if !r.lattice_outer.is_empty() {
                "lattice"
            } else if r.demand_strict {
                "demand"
            } else if !head(&r.clause.head)
                || !r.plan.iter().all(|b| match b {
                    BodyElem::Pos(l) | BodyElem::Neg(l) => plain(l),
                    BodyElem::Bi { .. } => true,
                    BodyElem::Agg(a) => a.op != AggOp::AtLeast && a.body.iter().flat_map(|b| b.lits_deep()).all(plain),
                })
            {
                "temporal"
            } else {
                continue;
            };
            return Some(why);
        }
        None
    }

    /// A world that reads its own profile or gives its rules' orders as facts is the planner's: its rounds evaluate it.
    fn planned_by_profile(&mut self) -> bool {
        let (p, plan, fp) = (self.h.intern("profile"), self.h.intern("plan"), self.h.intern("fixpointplan"));
        self.rules.iter().any(|r| r.clause.body.iter().flat_map(|b| b.lits_deep()).any(|l| l.persp.as_atom() == Some(p))) || !self.store.rel_persp(&self.h, plan, fp).is_empty()
    }















    /// The premises of an instance named, the positive first: a negation or a builtin is said lazily from them, a row
    /// of a closure among them; the substitution, where one was made to say a premise.
    fn name_prems(&mut self, f: &Fired, b: &[Option<Term>], ps: &mut [PremRef]) -> Option<Subst> {
        let r = &f.r;
        let mut sb: Option<Subst> = None;
        for (j, p) in ps.iter_mut().enumerate() {
            if matches!(r.plan[j], BodyElem::Pos(_)) && !matches!(p.kind(), Prem::Fact(_)) {
                let s = sb.get_or_insert_with(|| f.subst(b));
                *p = self.record_prem(&r.plan[j], *p, s);
            }
        }
        for j in 0..ps.len() {
            if !matches!(r.plan[j], BodyElem::Neg(_) | BodyElem::Bi { .. }) {
                continue;
            }
            ps[j] = match &r.plan[j] {
                _ if !self.store.lazy.as_ref().is_some_and(|z| z.sayable(r.id, ps, j)) => {
                    let s = sb.get_or_insert_with(|| f.subst(b));
                    self.record_prem(&r.plan[j], ps[j], s)
                }
                BodyElem::Neg(_) => PremRef::Neg(crate::store::LAZY),
                _ => PremRef::Bi(crate::store::LAZY),
            };
        }
        sb
    }




}

impl Eval {

}

#[derive(Default)]
struct Scratch {
    b: Vec<Option<Term>>,
    trail: Vec<usize>,
    prems: Vec<PremRef>,
}

/// The firings of a task solved on a thread of its own: each instance's slots and premises, one after the other, and
/// what it read.
#[derive(Default)]
struct Found {
    n: usize,
    slots: Vec<Option<Term>>,
    prems: Vec<PremRef>,
    read: u64,
    /// the rows of closures read
    vread: u64,
    /// the memory wall was met while solving, or a builtin met what only the main thread says (a value no integer):
    /// the instances are dropped and the firing made on the main thread
    full: bool,
    /// by premise: the rows read, the widest read and the slots bound there
    /// by premise: the rows read, the widest read and the slots bound there, the partial rows that asked and those a row met
    reads: Vec<(u64, usize, Option<Vec<Option<Term>>>, u64, u64)>,
    /// ON SEVERAL NODES: the firings to go on at another node (`dist::Carry`), their slots one after the other
    carries: Vec<(u32, u16, u16, dist::Tag)>,
    cslots: Vec<Option<Term>>,
    /// the node and round whose news it meets, and with MULTI those it was begun for
    tag: dist::Tag,
    pending: Vec<dist::Tag>,
    /// the news it reads, sent with it (`dist::Carry::news`)
    ship: Option<Ship>,
    /// the keys of the news of the node and round of each tag, sent with it (`dist::Carry::sieve`)
    sieves: Sieves,
    /// a piece of a wide firing: the places, among what its first step reads, of the facts it begins at
    range: Option<(usize, usize)>,
    /// a firing sent to every node at a step (`HERE`): that step, read here
    here: Option<u16>,
    /// joined, the pieces' instances: the first instance of each, its slots and its premises
    parts: Vec<(usize, Vec<Option<Term>>, Vec<PremRef>)>,
}

impl Found {

}


/// The keys of the news a firing begun here reads at the nodes that met them, by their tags.
pub(super) type Sieves = Vec<(dist::Tag, dist::Sieve)>;

/// What a firing solved on the threads reads beside the store: the vocabulary, and the trees of the closures by
/// their number as the round began.
struct Ro<'a> {
    v: &'a Vocab,
    trees: Vec<&'a [(Sym, Rc<crate::forest::Forest>)]>,
}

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
