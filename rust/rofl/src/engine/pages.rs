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

const NO_ROW: u32 = u32::MAX;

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

/// Fact `id` filed under `k` in a page and its lists: whether the key is new, and the ids its lists took.
fn page_put(t: &mut hashbrown::HashTable<(FactId, u32)>, many: &mut Vec<Vec<FactId>>, k: u64, id: FactId) -> (bool, usize) {
    let v = match t.entry(spread(k), |e| e.1 == high(k), |e| placed(e.1)) {
        hashbrown::hash_table::Entry::Occupied(o) => &mut o.into_mut().0,
        hashbrown::hash_table::Entry::Vacant(v) => {
            v.insert((id, high(k)));
            return (true, 0);
        }
    };
    if *v & MANY == 0 {
        many.push(vec![*v, id]);
        *v = MANY | (many.len() - 1) as FactId;
        return (false, 2);
    }
    many[(*v & !MANY) as usize].push(id);
    (false, 1)
}

/// The keys a page holds before the index doubles its pages.
const PAGE: usize = 1 << 17;
/// The lowest bit of a key that says its page.
const PAGE_BIT: u32 = 40;

impl Paged {
    fn page(&self, k: u64) -> usize {
        (k >> PAGE_BIT) as usize & (self.pages.len() - 1)
    }
    fn capacity(&self) -> usize {
        self.pages.iter().map(|t| t.capacity()).sum()
    }
    fn lists(&self) -> usize {
        self.many.iter().map(|m| m.len()).sum()
    }
    fn find(&self, k: u64) -> &[FactId] {
        if self.pages.is_empty() {
            return &[];
        }
        let p = self.page(k);
        match self.pages[p].find(spread(k), |e| e.1 == high(k)) {
            None => &[],
            Some((x, _)) if x & MANY == 0 => std::slice::from_ref(x),
            Some((x, _)) => &self.many[p][(x & !MANY) as usize],
        }
    }
    /// Fact `id` filed under `k`.
    fn put(&mut self, k: u64, id: FactId) {
        self.reserve(1);
        let p = self.page(k);
        let (new, listed) = page_put(&mut self.pages[p], &mut self.many[p], k, id);
        self.keys += new as usize;
        self.listed += listed;
    }
    /// Room for `n` keys more, in as many pages as they take, so that filling an index grows nothing; with `n` 0, the
    /// pages its keys take.
    fn reserve(&mut self, n: usize) {
        if self.pages.is_empty() {
            self.pages.push(hashbrown::HashTable::new());
            self.many.push(Vec::new());
        }
        while (self.keys + n) > self.pages.len() * PAGE {
            self.double();
        }
        if n <= 1 {
            return;
        }
        let each = (self.keys + n).div_ceil(self.pages.len());
        for t in &mut self.pages {
            t.reserve(each.saturating_sub(t.len()), |e| placed(e.1));
        }
    }
    /// Twice the pages, each split by the next bit of its keys, a list going with its key.
    fn double(&mut self) {
        let n = self.pages.len() * 2;
        let each = self.keys.div_ceil(n) * 9 / 8;
        let mut pages: Vec<hashbrown::HashTable<(FactId, u32)>> = (0..n).map(|_| hashbrown::HashTable::with_capacity(each)).collect();
        let mut many: Vec<Vec<Vec<FactId>>> = (0..n).map(|_| Vec::new()).collect();
        for (t, mut ms) in std::mem::take(&mut self.pages).into_iter().zip(std::mem::take(&mut self.many)) {
            for mut e in t {
                let p = (e.1 >> (PAGE_BIT - 32)) as usize & (n - 1);
                if e.0 & MANY != 0 {
                    let l = std::mem::take(&mut ms[(e.0 & !MANY) as usize]);
                    e.0 = MANY | many[p].len() as FactId;
                    many[p].push(l);
                }
                pages[p].insert_unique(placed(e.1), e, |e| placed(e.1));
            }
        }
        self.pages = pages;
        self.many = many;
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
    fn of(top: Paged) -> Sealed {
        let mut flat = Vec::new();
        let pages = top
            .pages
            .into_iter()
            .zip(top.many)
            .map(|(t, many)| {
                let mut c = t.clone();
                drop(t);
                for e in c.iter_mut().filter(|e| e.0 & MANY != 0) {
                    let l = &many[(e.0 & !MANY) as usize];
                    e.0 = MANY | flat.len() as FactId;
                    flat.push(l.len() as FactId);
                    flat.extend_from_slice(l);
                }
                c
            })
            .collect();
        Sealed { pages, many: flat }
    }
    fn bytes(&self) -> usize {
        self.pages.iter().map(|t| t.capacity() * 9).sum::<usize>() + self.many.capacity() * 4
    }
    fn under(&self, k: u64) -> &[FactId] {
        let t = &self.pages[(k >> PAGE_BIT) as usize & (self.pages.len() - 1)];
        match t.find(spread(k), |e| e.1 == high(k)) {
            None => &[],
            Some((x, _)) if x & MANY == 0 => std::slice::from_ref(x),
            Some((x, _)) => {
                let at = (x & !MANY) as usize;
                &self.many[at + 1..at + 1 + self.many[at] as usize]
            }
        }
    }
}

impl Pages {
    fn key_of(persp: Sym, args: &[Term], mask: u64) -> u64 {
        let mut k = KeyHash::default();
        for (j, t) in std::iter::once(Term::atom(persp)).chain(args.iter().copied()).enumerate() {
            if mask >> j & 1 != 0 {
                k.add(t);
            }
        }
        k.0
    }

    /// A fact's key by `mask`.
    fn keyer(store: &Store, mask: u64) -> impl Fn(FactId) -> u64 + '_ {
        move |id| Self::key_of(store.rec(id).persp, store.args(id), mask)
    }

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

    /// The indexes `xs` filled with every fact of their relations filed so far, each on a thread of its own, and kept up
    /// from here on.
    fn open_all(&mut self, store: &Store, threads: usize, xs: &[usize]) {
        let mut shut: Vec<usize> = xs.iter().copied().filter(|&x| !self.open[x]).collect();
        shut.sort_unstable();
        shut.dedup();
        for &x in &shut {
            self.open[x] = true;
            let (rel, m) = self.ix_rel[x];
            self.masks.entry(rel).or_default().push((m, x));
        }
        let all = &self.all;
        let jobs = self.ix.iter_mut().zip(&self.ix_rel).enumerate()
            .filter(|(x, _)| shut.binary_search(x).is_ok())
            .map(|(_, (ix, &(rel, m)))| (ix, m, all.get(&rel).map_or(&[][..], |v| &v[..])))
            .collect();
        Self::fill(store, threads, jobs, true);
    }

    /// Each index of `jobs` given its facts: its pages made (`room`: and the room for every fact as a key of its own)
    /// and their keys said by page, an index to a thread, then each page filled on a thread of its own.
    fn fill(store: &Store, threads: usize, mut jobs: Vec<(&mut Paged, u64, &[FactId])>, room: bool) {
        let wide = jobs.iter().map(|j| j.2.len()).sum::<usize>() > 4096;
        {
            let cell: Vec<_> = jobs.iter_mut().map(std::sync::Mutex::new).collect();
            // (an index past its room doubles here, each on a thread)
            par::spread(threads, cell.len(), wide, |j| {
                let mut g = cell[j].lock().unwrap();
                let (ix, _, ids) = &mut **g;
                ix.reserve(if room { ids.len() } else { 0 });
            });
        }
        // (each index's facts cut in pieces, each piece put by page on a thread: one index is no longer one thread's)
        const PIECE: usize = 1 << 14;
        let pieces: Vec<(usize, usize, usize)> = jobs.iter().enumerate().flat_map(|(j, x)| (0..x.2.len().div_ceil(PIECE)).map(move |c| (j, c * PIECE, ((c + 1) * PIECE).min(x.2.len())))).collect();
        let by: Vec<Vec<Vec<(u64, FactId)>>> = {
            let shared: Vec<(&Paged, u64, &[FactId])> = jobs.iter().map(|(ix, m, ids)| (&**ix, *m, *ids)).collect();
            let read = par::Read((store, &shared[..], &pieces[..]));
            par::spread(threads, pieces.len(), wide, |p| {
                let &(store, shared, pieces) = read.get();
                let (j, lo, hi) = pieces[p];
                let (ix, m, ids) = shared[j];
                let key = Self::keyer(store, m);
                let mut by = vec![Vec::new(); ix.pages.len()];
                for &id in &ids[lo..hi] {
                    let k = key(id);
                    by[ix.page(k)].push((k, id));
                }
                by
            })
        };
        // (a page's entries from every piece of its index, in the order of the pieces)
        let mut of_page: Vec<Vec<Vec<&[(u64, FactId)]>>> = jobs.iter().map(|(ix, _, _)| vec![Vec::new(); ix.pages.len()]).collect();
        for (&(j, _, _), part) in pieces.iter().zip(&by) {
            for (q, v) in part.iter().enumerate().filter(|(_, v)| !v.is_empty()) {
                of_page[j][q].push(&v[..]);
            }
        }
        let mut cell = Vec::new();
        for (j, ((ix, _, _), pages)) in jobs.iter_mut().zip(of_page).enumerate() {
            for ((t, ms), b) in ix.pages.iter_mut().zip(ix.many.iter_mut()).zip(pages) {
                let n: usize = b.iter().map(|x| x.len()).sum();
                if n > 0 {
                    cell.push((j, n, std::sync::Mutex::new((t, ms, b))));
                }
            }
        }
        cell.sort_by_key(|c| std::cmp::Reverse(c.1));
        let took = par::spread(threads, cell.len(), wide, |c| {
            let mut g = cell[c].2.lock().unwrap();
            let (t, ms, b) = &mut *g;
            b.iter().flat_map(|x| x.iter()).fold((0, 0), |(n, l), &(k, id)| {
                let (new, listed) = page_put(t, ms, k, id);
                (n + new as usize, l + listed)
            })
        });
        let at: Vec<usize> = cell.iter().map(|c| c.0).collect();
        drop(cell);
        for (j, (n, l)) in at.into_iter().zip(took) {
            jobs[j].0.keys += n;
            jobs[j].0.listed += l;
        }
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

    /// Every open index sealed (`Sealed`), each to go on in a layer of its own above: the bytes sealed.
    fn seal(&mut self) -> usize {
        let mut bytes = 0;
        for x in 0..self.ix.len() {
            if self.ix[x].keys == 0 {
                continue;
            }
            let top = std::mem::take(&mut self.ix[x]);
            let s = crate::arena::appended(|| Sealed::of(top));
            bytes += s.bytes();
            self.sealed[x].push(s);
        }
        bytes
    }

    fn filed(&self, id: FactId) -> bool {
        self.news_of.get(id as usize).is_some_and(|&r| r != NO_ROW)
    }

    /// The facts `ids` filed under every key their relation is asked by, each index on a thread of its own; on several
    /// nodes, `mine` says where this node meets one as news.
    fn file(&mut self, h: &Heap, store: &Store, threads: usize, ids: &[FactId], mine: &[bool]) {
        let mut by: FxMap<Sym, Vec<FactId>> = FxMap::default();
        for (k, &id) in ids.iter().enumerate() {
            let rel = store.rec(id).rel;
            if !self.note(h, store, rel, id, mine.get(k).copied().unwrap_or(false)) {
                continue;
            }
            match self.masks.get(&rel) {
                Some(ms) if threads < 2 => {
                    for &(m, x) in ms {
                        let key = Self::keyer(store, m);
                        self.ix[x].put(key(id), id);
                    }
                }
                Some(_) => by.entry(rel).or_default().push(id),
                None => {}
            }
        }
        let jobs = self.ix.iter_mut().zip(&self.ix_rel).zip(&self.open)
            .filter(|(_, open)| **open)
            .filter_map(|((ix, &(rel, m)), _)| by.get(&rel).map(|ids| (ix, m, &ids[..])))
            .collect();
        Self::fill(store, threads, jobs, false);
    }

    /// Fact `id` noted as filed, in its round and among all of its relation: whether it was not filed before.
    fn note(&mut self, h: &Heap, store: &Store, rel: Sym, id: FactId, mine: bool) -> bool {
        if self.news_of.len() <= id as usize {
            crate::arena::appended(|| self.news_of.resize(id as usize + 1, NO_ROW));
        }
        let filed = self.news_of[id as usize] != NO_ROW;
        self.news_of[id as usize] = self.round;
        if filed {
            return false;
        }
        if mine {
            let w = id as usize / 64;
            if self.mine.len() <= w {
                self.mine.resize(w + 1, 0);
            }
            self.mine[w] |= 1 << (id % 64);
            self.all_mine.entry(rel).or_default().push(id);
        }
        let persp = store.rec(id).persp;
        if is_kernel_ledger(h, persp) {
            self.kernel.insert(persp);
        }
        crate::arena::appended(|| self.all.entry(rel).or_default().push(id));
        true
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

    /// What the pages hold, as `mem_parts` counts it: a hash slot is its entry and a byte of control.
    fn bytes(&self) -> usize {
        let map = |cap: usize, entry: usize| cap * (entry + 1);
        self.all.values().map(|v| v.capacity() * 4 + 24).sum::<usize>()
            + self.ix.iter().map(|m| map(m.capacity(), 8) + m.lists() * 40 + m.listed * 4).sum::<usize>()
            + self.news_of.capacity() * 4
            + self.news.values().map(|v| v.capacity() * 4 + 24).sum::<usize>()
            + self.sealed.iter().flatten().map(Sealed::bytes).sum::<usize>()
    }

    /// What step `st` reads under `key` and how many: a news step its key's facts or the round's news, the fewer; on
    /// several nodes, the news, and where the whole order begins, the facts this node meets.
    /// The facts step `st` reads under `key`; a step that reads the news of an earlier round (not `now`) reads them
    /// among all, by the key.
    fn under_news(&self, store: &Store, rel: Sym, st: &Step, key: u64, now: bool) -> (impl Iterator<Item = &[FactId]> + Clone, usize) {
        if st.mine && st.mask == 0 {
            let v = self.all_mine.get(&rel).map_or(&[][..], |v| &v[..]);
            return (Self::layers(&[], v, key), v.len());
        }
        let (sealed, top) = self.parts(rel, st.ix, key, st.news && st.mask == 0 && now);
        let n = top.len() + sealed.iter().map(|s| s.under(key).len()).sum::<usize>();
        if st.news && st.mask != 0 && now {
            let m = self.news.get(&rel).map_or(&[][..], |v| &v[..]);
            // (the news by the key, put once in a round where a step asks them so)
            if let Some(by) = self.news_by.get(&(rel, st.mask)).filter(|_| m.len() < n) {
                let by = by.get_or_init(|| {
                    let mut by: FxMap<u64, Vec<FactId>> = FxMap::default();
                    for &id in m {
                        by.entry(Self::key_of(store.rec(id).persp, store.args(id), st.mask)).or_default().push(id);
                    }
                    by
                });
                let m = by.get(&key).map_or(&[][..], |v| &v[..]);
                return (Self::layers(&[], m, key), m.len());
            }
            if m.len() < n {
                return (Self::layers(&[], m, key), m.len());
            }
        }
        (Self::layers(sealed, top, key), n)
    }

    /// The facts under `key` of index `ix`, layer by layer (all of `rel` without an index, its round's news with `news`).
    fn under(&self, rel: Sym, ix: usize, key: u64, news: bool) -> impl Iterator<Item = &[FactId]> + Clone {
        let (sealed, top) = self.parts(rel, ix, key, news);
        Self::layers(sealed, top, key)
    }

    fn parts(&self, rel: Sym, ix: usize, key: u64, news: bool) -> (&[Sealed], &[FactId]) {
        if news {
            (&[], self.news.get(&rel).map_or(&[][..], |v| &v[..]))
        } else if ix == usize::MAX {
            (&[], self.all.get(&rel).map_or(&[][..], |v| &v[..]))
        } else {
            (&self.sealed[ix][..], self.ix[ix].find(key))
        }
    }

    fn layers<'a>(sealed: &'a [Sealed], top: &'a [FactId], key: u64) -> impl Iterator<Item = &'a [FactId]> + Clone {
        sealed.iter().map(move |s| s.under(key)).chain(std::iter::once(top))
    }
}

/// The pages sealed where the memory wall asked it (`SEAL_PAGES`), at a round's filing, when nothing reads them.
fn seal_due(pg: &mut Pages) {
    use std::sync::atomic::Ordering::Relaxed;
    if !crate::engine::SEAL_PAGES.load(Relaxed) {
        return;
    }
    let moved = pg.seal();
    crate::engine::PAGES_SEALABLE.store(0, Relaxed);
    crate::engine::LARGE_MOVED.fetch_add(moved, Relaxed);
    crate::engine::SEAL_PAGES.store(false, Relaxed);
    crate::engine::MEMORY_FULL.store(false, Relaxed);
    std::thread::sleep(std::time::Duration::from_millis(3 * crate::engine::watch_every_ms()));
}

/// The half of a key an index keeps beside the fact, and all that places it: an index grows without saying a fact's
/// key again. What two keys share by chance a meeting drops.
fn high(k: u64) -> u32 {
    (k >> 32) as u32
}

/// Where a table places a key of high half `h`: a product, whose low bits a table reads, mixed of all of `h`.
fn placed(h: u32) -> u64 {
    (h as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// Where a table places key `k`.
fn spread(k: u64) -> u64 {
    placed(high(k))
}

/// The components each index is open over: from the first whose rule reads it to the last in which a rule reading it
/// can fire again, the last that concludes a relation the rule reads (news meets every rule fired so far).
fn ix_spans(pg: &Pages, fired: &[Vec<Fired>]) -> (Vec<usize>, Vec<usize>) {
    let mut last_head: FxMap<Sym, usize> = FxMap::default();
    for (k, fs) in fired.iter().enumerate() {
        for f in fs {
            last_head.insert(f.r.clause.head.rel, k);
        }
    }
    let (mut first, mut last) = (vec![usize::MAX; pg.ix.len()], vec![0; pg.ix.len()]);
    for (k, fs) in fired.iter().enumerate() {
        for f in fs {
            let until = f.r.plan.iter().filter_map(|b| b.lit()).filter_map(|l| last_head.get(&l.rel)).fold(k, |a, &b| a.max(b));
            let mut ixs: Vec<usize> = f.whole.iter().chain(f.from.iter().chain(&f.ahead).flat_map(|(_, o)| o.iter())).map(|st| st.ix).filter(|&x| x != usize::MAX).collect();
            ixs.extend(f.r.plan.iter().filter_map(|b| if let BodyElem::Neg(l) = b { pg.ix_of.get(&(l.rel, (1u64 << (l.args.len() + 1).min(63)) - 1)).copied() } else { None }));
            for x in ixs {
                first[x] = first[x].min(k);
                last[x] = last[x].max(until);
            }
        }
    }
    (first, last)
}

/// The mark of a key that holds more than one fact (an id never has its top bit).
const MANY: FactId = 1 << 31;

#[derive(Default)]
struct KeyHash(u64);

impl KeyHash {
    fn add(&mut self, t: Term) {
        self.0 = (self.0.rotate_left(5) ^ t.bits()).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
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

const NO_ROUTE: u8 = u8::MAX;
/// The route of a premise met from news, not first in its order: the node whose news the firing meets.
const ORIGIN: u8 = u8::MAX - 1;
/// The route of a premise asked by an argument its relation is not held by: every node reads the part it holds.
const SPREAD: u8 = u8::MAX - 2;
/// In a firing sent on (`dist::Carry::pos`): the step it goes on at reads what this node holds, sent to every node.
const HERE: u16 = 0x8000;
/// The orders that begin at news, after the others (`Fired::order`).
const AHEAD: u16 = 0x4000;
/// The order of a firing sent to another node that says: fire the rule whole there.
const WHOLE: u16 = u16::MAX;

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

/// A firing of a round: a rule fired whole or from its news at one premise.
enum Task<'a> {
    Fire(&'a Fired, Option<usize>),
    /// firings sent from other nodes, alike in order, step and news
    Carry(&'a Fired, &'a [dist::Carry]),
}

/// An argument of a literal: a value, a variable's slot, or a term with variables inside, matched by unification.
#[derive(Clone, Copy)]
enum Pat {
    Val(Term),
    Slot(usize),
    Open(Term),
}

impl Fired {
    fn new(h: &Heap, r: &Rc<ERule>) -> Fired {
        let mut vars: Vec<Sym> = Vec::new();
        for b in &r.plan {
            b.vars(h, &mut vars);
        }
        term_vars(h, r.clause.head.persp, &mut vars);
        for a in &r.clause.head.args {
            term_vars(h, *a, &mut vars);
        }
        let mut seen = FxSet::default();
        vars.retain(|v| seen.insert(*v));
        let pat = |t: Term| match t.kind() {
            TermK::Var(v) => Pat::Slot(vars.iter().position(|x| *x == v).unwrap()),
            _ if h.is_ground(t) => Pat::Val(t),
            _ => Pat::Open(t),
        };
        let pats = r
            .plan
            .iter()
            .map(|b| b.lit().map_or_else(Vec::new, |l| std::iter::once(l.persp).chain(l.args.iter().copied()).map(pat).collect()))
            .collect();
        let mut from: Vec<(usize, Vec<Step>)> = (0..r.plan.len())
            .filter(|&i| matches!(&r.plan[i], BodyElem::Pos(_) | BodyElem::Neg(_)))
            .map(|i| (i, order(h, r, Some(i), false)))
            .collect();
        let mut ahead: Vec<(usize, Vec<Step>)> = from.iter().filter(|(i, o)| matches!(r.plan[*i], BodyElem::Pos(_)) && o[0].at != *i).map(|&(i, _)| (i, order(h, r, Some(i), true))).collect();
        let mut whole = order(h, r, None, false);
        let ords = std::iter::once((0, &mut whole)).chain(from.iter_mut().map(|(i, o)| (*i + 1, o))).chain(ahead.iter_mut().map(|(i, o)| (AHEAD as usize + *i + 1, o)));
        for (ord, o) in ords {
            for (pos, st) in o.iter_mut().enumerate() {
                (st.ord, st.pos) = (ord as u16, pos as u16);
            }
        }
        let mut bound: FxSet<Sym> = FxSet::default();
        let mut open_book = Vec::with_capacity(r.plan.len());
        for b in &r.plan {
            let mut vs = Vec::new();
            if let Some(l) = b.lit() {
                term_vars(h, l.persp, &mut vs);
            }
            open_book.push(!h.is_ground(b.lit().map_or(Term::int(0), |l| l.persp)) && !vs.iter().all(|v| bound.contains(v)));
            vs.clear();
            b.vars(h, &mut vs);
            bound.extend(vs);
        }
        let alone = (0..r.plan.len())
            .map(|i| {
                let BodyElem::Neg(_) = &r.plan[i] else { return Vec::new() };
                let mut elsewhere = Vec::new();
                for (_, b) in r.plan.iter().enumerate().filter(|(j, _)| *j != i) {
                    b.vars(h, &mut elsewhere);
                }
                term_vars(h, r.clause.head.persp, &mut elsewhere);
                for a in &r.clause.head.args {
                    term_vars(h, *a, &mut elsewhere);
                }
                let mut mine = Vec::new();
                r.plan[i].vars(h, &mut mine);
                mine.iter().filter(|v| !elsewhere.contains(v)).map(|v| vars.iter().position(|x| x == v).unwrap()).collect()
            })
            .collect();
        Fired { r: r.clone(), whole, from, ahead, vars, pats, open_book, closure: Vec::new(), alone, pure: false, id: (0, 0) }
    }

    /// The order `ord` names: 0 whole, else from news at premise `ord - 1`.
    fn order(&self, ord: u16) -> &[Step] {
        if ord == 0 {
            &self.whole
        } else if ord > AHEAD {
            &self.ahead.iter().find(|(k, _)| *k + 1 + AHEAD as usize == ord as usize).unwrap().1
        } else {
            &self.from.iter().find(|(k, _)| *k + 1 == ord as usize).unwrap().1
        }
    }

    /// ON SEVERAL NODES: the steps that read a relation held by a key, other than where an order begins at the facts
    /// this node meets; each with the place of the key's argument that says where (none: the relation is held whole).
    fn routed(&self) -> Vec<(usize, Sym, Option<u8>)> {
        let plain = |i: usize| matches!(self.r.plan[i], BodyElem::Pos(_) | BodyElem::Neg(_));
        let mut out = Vec::new();
        let orders = std::iter::once(&self.whole).chain(self.from.iter().chain(&self.ahead).filter(|(i, _)| matches!(self.r.plan[*i], BodyElem::Pos(_))).map(|(_, o)| o));
        for o in orders {
            for (s, st) in o.iter().enumerate() {
                if let (BodyElem::Agg(a), true) = (&self.r.plan[st.at], st.agg != NO_ROUTE) {
                    out.push((st.ord as usize * 1024 + s, a.body[0].lit().unwrap().rel, Some(st.agg)));
                    continue;
                }
                if !plain(st.at) || s == 0 && matches!(self.r.plan[st.at], BodyElem::Pos(_)) {
                    continue;
                }
                let pats = &self.pats[st.at];
                let keyed = |j: &usize| st.mask >> *j & 1 != 0;
                let by = (1..pats.len().min(63)).filter(keyed).find(|&j| matches!(pats[j], Pat::Slot(_))).or_else(|| (1..pats.len().min(63)).filter(keyed).find(|&j| matches!(pats[j], Pat::Val(_))));
                out.push((st.ord as usize * 1024 + s, self.r.plan[st.at].lit().unwrap().rel, by.map(|j| j as u8)));
            }
        }
        out
    }

    fn step_mut(&mut self, code: usize) -> &mut Step {
        let (ord, s) = (code / 1024, code % 1024);
        if ord == 0 {
            &mut self.whole[s]
        } else if ord > AHEAD as usize {
            &mut self.ahead.iter_mut().find(|(k, _)| *k + 1 + AHEAD as usize == ord).unwrap().1[s]
        } else {
            &mut self.from.iter_mut().find(|(k, _)| *k + 1 == ord).unwrap().1[s]
        }
    }

    fn steps(&self, at: Option<usize>) -> &[Step] {
        match at {
            None => &self.whole[..],
            Some(i) => &self.from.iter().find(|(k, _)| *k == i).unwrap().1[..],
        }
    }

    /// The order to solve from news at `at` by: the one that begins at them where they are fewer than its first step reads.
    fn steps_in(&self, h: &Heap, store: &Store, pg: &Pages, at: Option<usize>) -> &[Step] {
        let pos = self.steps(at);
        let Some(i) = at else { return pos };
        let Some((_, ahead)) = self.ahead.iter().find(|(k, _)| *k == i) else { return pos };
        let (Some(l0), Some(li)) = (self.r.plan[pos[0].at].lit(), self.r.plan[i].lit()) else { return pos };
        // (on several nodes an order not begun at the news is begun on every node, at the facts each meets)
        let n = pg.part.as_ref().map_or(1, |p| p.n as usize);
        if n > 1 && !pos[0].mine {
            return ahead;
        }
        let first = pg.under_news(store, l0.rel, &pos[0], key(h, self, pos[0].at, pos[0].mask, &vec![None; self.vars.len()]), true).1;
        if pg.news.get(&li.rel).map_or(0, |v| v.len()) < first * n {
            ahead
        } else {
            pos
        }
    }

    fn orders_mut(&mut self) -> impl Iterator<Item = &mut Vec<Step>> {
        std::iter::once(&mut self.whole).chain(self.from.iter_mut().chain(self.ahead.iter_mut()).map(|(_, o)| o))
    }

    fn subst(&self, b: &[Option<Term>]) -> Subst {
        self.vars.iter().zip(b).filter_map(|(v, t)| t.map(|t| (*v, t))).collect()
    }
}

/// Whether ground `v` has the shape of `t`, binding the slots of `t`'s variables it fills.
fn match_open(h: &Heap, t: Term, v: Term, vars: &[Sym], b: &mut [Option<Term>], trail: &mut Vec<usize>) -> bool {
    match t.kind() {
        TermK::Var(x) => {
            let k = vars.iter().position(|y| *y == x).unwrap();
            match b[k] {
                Some(w) => w == v,
                None => {
                    b[k] = Some(v);
                    trail.push(k);
                    true
                }
            }
        }
        TermK::Func(i) => match v.kind() {
            TermK::Func(j) if h.fname(i) == h.fname(j) => {
                let (ta, va) = (h.fargs(i), h.fargs(j));
                ta.len() == va.len() && ta.iter().zip(va).all(|(a, c)| match_open(h, *a, *c, vars, b, trail))
            }
            _ => false,
        },
        _ => t == v,
    }
}

/// The ground term `t` is under the slots, if one was ever built; none means no fact holds it.
fn build_open(h: &Heap, t: Term, vars: &[Sym], b: &[Option<Term>]) -> Option<Term> {
    match t.kind() {
        TermK::Var(x) => b[vars.iter().position(|y| *y == x).unwrap()],
        TermK::Func(i) if !h.is_ground(t) => {
            let args = h.fargs(i).iter().map(|a| build_open(h, *a, vars, b)).collect::<Option<Vec<_>>>()?;
            h.find_f(h.fname(i), &args)
        }
        _ => Some(t),
    }
}

fn term_vars(h: &Heap, t: Term, out: &mut Vec<Sym>) {
    match t.kind() {
        TermK::Var(v) => out.push(v),
        TermK::Func(i) => {
            for a in h.fargs(i) {
                term_vars(h, *a, out);
            }
        }
        _ => {}
    }
}

/// The order of `r`'s body read, and the arguments bound at each premise: as written, but that a premise sharing no
/// variable with what is bound waits for one that binds it. Met from a new fact at `first`, the premises written
/// before it read only what is older.
fn order(h: &Heap, r: &ERule, first: Option<usize>, ahead: bool) -> Vec<Step> {
    let mut bound: FxSet<Sym> = FxSet::default();
    let mut steps = Vec::with_capacity(r.plan.len());
    let mut vs = Vec::new();
    // (a premise sharing no variable with what is bound is held until something binds one, as the plain planner holds it)
    let mut seq = plan_order_with(h, &[], &r.plan, &[], &[], Hold::Cross, &HashMap::new()).0;
    if seq.len() != r.plan.len() {
        seq = (0..r.plan.len()).collect();
    }
    // (an order from news begins at them, and goes on to the premise they key best: a premise before them would be read
    // whole at every round. A builtin or negation comes once all before it in the whole order has)
    if let Some(i) = first.filter(|&i| ahead && matches!(r.plan[i], BodyElem::Pos(_))) {
        let pos = |k: usize| matches!(r.plan[k], BodyElem::Pos(_));
        let mut placed = vec![false; seq.len()];
        let mut out = vec![i];
        placed[i] = true;
        let mut bound: FxSet<Sym> = FxSet::default();
        r.plan[i].vars(h, &mut vs);
        bound.extend(vs.drain(..));
        while out.len() < seq.len() {
            let ready = seq.iter().enumerate().find(|&(p, &k)| !placed[k] && !pos(k) && seq[..p].iter().all(|&j| placed[j])).map(|(_, &k)| k);
            let keyed = |k: usize| {
                r.plan[k].lit().map_or(0, |l| {
                    l.args.iter().filter(|&&t| {
                        let mut v = Vec::new();
                        term_vars(h, t, &mut v);
                        !v.is_empty() && v.iter().all(|x| bound.contains(x))
                    }).count()
                })
            };
            let best = seq.iter().copied().filter(|&k| !placed[k] && pos(k)).map(|k| (keyed(k), k)).filter(|x| x.0 > 0).fold(None, |a: Option<(usize, usize)>, x| if a.is_none_or(|a| x.0 > a.0) { Some(x) } else { a });
            let k = match (ready, best) {
                (Some(k), _) => k,
                (None, Some((_, k))) => k,
                (None, None) => seq.iter().copied().find(|&k| !placed[k] && pos(k)).unwrap_or_else(|| seq.iter().copied().find(|&k| !placed[k]).unwrap()),
            };
            placed[k] = true;
            out.push(k);
            if !matches!(r.plan[k], BodyElem::Neg(_)) {
                r.plan[k].vars(h, &mut vs);
                bound.extend(vs.drain(..));
            }
        }
        seq = out;
    }
    for k in seq {
        let b = &r.plan[k];
        let mut mask = 0u64;
        if let Some(l) = b.lit() {
            for (j, t) in std::iter::once(l.persp).chain(l.args.iter().copied()).enumerate().take(63) {
                vs.clear();
                term_vars(h, t, &mut vs);
                if vs.iter().all(|v| bound.contains(v)) {
                    mask |= 1 << j;
                }
            }
        }
        let agg = match b {
            BodyElem::Agg(a) => match &a.body[..] {
                [BodyElem::Pos(l)] => l.args.iter().position(|t| matches!(t.kind(), TermK::Var(v) if bound.contains(&v))).map_or(NO_ROUTE, |j| (j + 1).min(NO_ROUTE as usize - 2) as u8),
                _ => NO_ROUTE,
            },
            _ => NO_ROUTE,
        };
        steps.push(Step { at: k, mask, ix: usize::MAX, old: first.is_some_and(|i| k < i), news: first == Some(k), mine: false, route: NO_ROUTE, ord: 0, pos: 0, agg });
        vs.clear();
        b.vars(h, &mut vs);
        bound.extend(vs.iter().copied());
    }
    steps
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

    /// The pass evaluated by the pages core; false when it handed the pass back, the store as the pass found it.
    /// None: handed back; else the pass's outcome, a wall's included.
    pub(super) fn run_pages(&mut self, rules: &[Rc<ERule>], mono: &[Rc<ERule>], strat: &[Rc<ERule>]) -> Result<Option<Result<(), Halt>>, Halt> {
        if self.pages_unfit(rules).is_some() || self.planned_by_profile() {
            return Ok(None);
        }
        // (on several nodes the engines meet before the rounds are peeled: where each loaded its own files, the given
        // facts go first to the engines that hold them, so that every engine peels what it holds)
        if self.dist.is_some() {
            let not_yet = [(self.lat.has_cells(), "cells"), (self.pages_from > 0, "a pass a wall stopped")];
            if let Some((_, what)) = not_yet.iter().find(|x| x.0) {
                return Err(Halt::Bug(format!("{what}: not yet evaluated on several nodes")));
            }
        }
        if self.dist.as_ref().is_some_and(|d| d.began.is_none()) {
            let routes = self.dist_routes();
            self.dist.as_mut().unwrap().start(&self.h, routes);
            self.dist_scatter()?;
        }
        // THE ROUNDS ARE THE LEVELS' OWN: peeled by book, a negation or an aggregate reading a round below its own
        if self.peel_levels(mono, strat).is_err() || !self.ds.comps.is_empty() {
            self.pages_declined = true;
            return Ok(None);
        }
        let mut by_round: std::collections::BTreeMap<u32, Vec<Rc<ERule>>> = Default::default();
        for r in rules {
            let k = if r.clause.head.temporal == Temporal::Next { u32::MAX } else { self.round_of.get(&self.books.head(&r.clause.head)).copied().unwrap_or(0) };
            by_round.entry(k).or_default().push(r.clone());
        }
        // A CLOSURE ANSWERED FROM ITS TREE is not fired: its rows are read from the tree, its readers fired whole again
        // when its edges have news
        if self.vc.any {
            for rs in by_round.values_mut() {
                rs.retain(|r| !self.vc.skip.get(&r.id).is_some_and(|&ci| self.vc.vclosures[ci].active));
            }
        }
        let rounds: Vec<u32> = by_round.keys().copied().collect();
        let comps: Vec<Vec<Rc<ERule>>> = by_round
            .into_values()
            .map(|mut c| {
                c.sort_by(|a, b| cmp_js(&a.canon, &b.canon));
                c
            })
            .collect();
        let passed = self.pages_pass(&comps, &rounds);
        self.pages_bytes = 0;
        let out = match passed {
            Ok(()) => Ok(()),
            Err(Err(e @ Halt::Budget(..))) => {
                let tail = self.wall.cut_tail.take();
                if let Some(c) = self.wall.cutting.as_mut() {
                    c.pages = true;
                    c.comp = self.pages_at;
                    c.news_from = self.pages_mark;
                    c.fl = Some(InFlight::Rest { sols: Vec::new(), out: Front::default(), tail });
                }
                Err(e)
            }
            Err(Ok(Back)) => {
                self.pages_declined = true;
                return Ok(None);
            }
            Err(Err(e)) => return Err(e),
        };
        let mut sorted = rules.to_vec();
        sorted.sort_by(|a, b| cmp_js(&a.canon, &b.canon));
        self.active = sorted;
        Ok(Some(out))
    }

    fn pages_pass(&mut self, comps: &[Vec<Rc<ERule>>], rounds: &[u32]) -> Result<(), Result<Back, Halt>> {
        let (mut pg, fired) = self.pages_build(comps).map_err(Err)?;
        let mut sc = Scratch::default();
        // (news meets every rule fired so far, as the levels deliver it to every rule active)
        // (a pass a wall stopped goes on from the component it stopped in: those below it are whole)
        let from = std::mem::take(&mut self.pages_from);
        let (first, last) = ix_spans(&pg, &fired);
        // (on several nodes the components between two meetings are a phase: news meets every rule of it, as a fact
        // may come before this node reaches the rule that reads it, and an index is kept open until the nodes meet)
        // (and where a closure opens, at the round of its step: one opened within a phase would answer on one node
        // and not yet on another)
        let opens: Vec<u32> = (0..self.vc.vclosures.len())
            .filter(|&ci| self.vc.vclosures[ci].active && !self.vc.vclosures[ci].open)
            .filter_map(|ci| self.rules.iter().find(|r| r.id == self.store.virtuals[ci].step_rule))
            .map(|r| self.round_of.get(&self.books.head(&r.clause.head)).copied().unwrap_or(0))
            .collect();
        let meets: Vec<bool> = (0..fired.len())
            .map(|k| self.dist.is_some() && (fired[k].iter().any(|f| asks_whole(&self.vc, f)) || opens.iter().any(|&o| (k == 0 || rounds[k - 1] < o) && o <= rounds[k])))
            .collect();
        let mut shut: Vec<usize> = Vec::new();
        for (k, fs) in fired.iter().enumerate().skip(from) {
            self.pages_at = k;
            if meets[k] {
                self.dist_meet(&mut pg, &fired[..k], &mut sc)?;
                for x in shut.drain(..) {
                    pg.close_ix(x);
                }
            }
            let end = if self.dist.is_some() { (k + 1..fired.len()).find(|&j| meets[j]).unwrap_or(fired.len()) } else { k + 1 };
            let opens: Vec<usize> = (0..first.len()).filter(|&x| first[x] < end && k <= last[x]).collect();
            pg.open_all(&self.store, self.par.threads, &opens);
            // a nearest answers from the round of its step on, which negates its condition
            if self.vc.any {
                let k = rounds[k];
                self.vopen_where(&|e, r| e.round_of.get(&e.books.head(&r.clause.head)).copied().unwrap_or(0) <= k);
            }
            let mut news = Front::default();
            let mark = match self.pages_mark_from.take().filter(|_| k == from) {
                // (a component the wall stopped after it fired whole meets the news in flight again, and what it
                // made since; met twice, a firing makes nothing new)
                Some(m) => {
                    for id in m..self.store.len_ids() {
                        if self.store.alive(id) {
                            news.note(self.store.rec(id).rel, id);
                        }
                    }
                    m
                }
                None => {
                    self.pages_mark = None;
                    let m = self.store.len_ids();
                    let tasks: Vec<Task> = fs.iter().map(|f| Task::Fire(f, None)).collect();
                    self.pages_round(&pg, &tasks, &mut sc, &mut news)?;
                    m
                }
            };
            self.pages_news(&mut pg, &fired[..end], &mut sc, news, mark)?;
            for (x, _) in last.iter().enumerate().filter(|(_, &b)| b == k) {
                if self.dist.is_some() {
                    shut.push(x);
                } else {
                    pg.close_ix(x);
                }
            }
        }
        if self.dist.is_some() {
            self.dist_meet(&mut pg, &fired, &mut sc)?;
        }
        // what a fault or an unknown left to be carried to its readers is carried by the levels
        if !self.lat.pass.plain_pending.is_empty() || !self.lat.pass.plain_undecided.is_empty() || !self.lat.carry.undecided.is_empty() {
            return Err(Ok(Back));
        }
        Ok(())
    }

    /// ON SEVERAL NODES, where each loaded its own files, before the first pass: each given fact of them goes to the
    /// nodes that hold it, and the nodes meet.
    fn dist_scatter(&mut self) -> Result<(), Halt> {
        let Some(d) = self.dist.as_mut() else { return Ok(()) };
        let Some(own) = d.files.as_ref().map(|f| f.own) else { return Ok(()) };
        let me = d.node;
        for id in own..self.store.len_ids() {
            let r = self.store.rec(id);
            if !self.store.alive(id) || !r.base() || is_kernel_ledger(&self.h, r.persp) {
                continue;
            }
            let (m, _) = d.part.holders(&self.h, r.rel, r.persp, self.store.args(id));
            for to in (0..d.n).filter(|&to| to != me && m >> to & 1 != 0) {
                d.send(to, id, dist::FILL);
            }
        }
        d.take_given = true;
        let mut wait = false;
        let out = loop {
            let mut news = Front::default();
            match self.dist_news(&mut news, wait) {
                Ok(true) => {
                    wait = false;
                    continue;
                }
                Ok(false) => {}
                Err(e) => break Err(e),
            }
            match self.dist_settled() {
                Ok(true) => break Ok(()),
                Ok(false) => wait = true,
                Err(e) => break Err(e),
            }
        };
        let d = self.dist.as_mut().unwrap();
        d.take_given = false;
        d.fill_in.clear();
        d.todo_in.clear();
        out
    }

    /// ON SEVERAL NODES, until every node has nothing left: the others' pages met by `rules` as they come.
    fn dist_meet(&mut self, pg: &mut Pages, rules: &[Vec<Fired>], sc: &mut Scratch) -> Result<(), Result<Back, Halt>> {
        let mut wait = false;
        loop {
            let mark = self.store.len_ids();
            let mut news = Front::default();
            let came = self.dist_news(&mut news, wait).map_err(Err)?;
            if !news.keys.is_empty() || self.dist.as_ref().is_some_and(|d| d.waiting()) {
                self.pages_news(pg, rules, sc, news, mark)?;
            }
            if came {
                wait = false;
                continue;
            }
            if self.dist_settled().map_err(Err)? {
                if self.dist.as_mut().is_some_and(|d| std::mem::take(&mut d.refire)) {
                    let mark = self.store.len_ids();
                    let mut news = Front::default();
                    let tasks: Vec<Task> = rules.iter().flatten().filter(|f| f.closure.iter().any(Option::is_some)).map(|f| Task::Fire(f, None)).collect();
                    self.pages_round(pg, &tasks, sc, &mut news)?;
                    self.pages_news(pg, rules, sc, news, mark)?;
                    wait = false;
                    continue;
                }
                // (an edge of a tree held in parts made across two nodes: each node gives every node the edges it
                // meets, the trees are held whole, and their readers fire again over them once the edges came)
                let went = self.dist.as_mut().map(|d| d.trees_go_whole()).unwrap_or_default();
                if went.is_empty() {
                    return Ok(());
                }
                self.vc.vforget_trees();
                let d = self.dist.as_mut().unwrap();
                d.refire = true;
                pg.part = Some(d.part.clone());
                for id in 0..self.store.len_ids() {
                    let r = self.store.rec(id);
                    if self.store.alive(id) && pg.filed(id) && went.contains(&r.rel) && d.part.holders(&self.h, r.rel, r.persp, self.store.args(id)).1 == d.node {
                        let me = d.node;
                        for to in (0..d.n).filter(|&to| to != me) {
                            d.send(to, id, dist::FILL);
                        }
                    }
                }
                wait = false;
                continue;
            }
            wait = true;
        }
    }

    /// ON SEVERAL NODES: of the firings the others sent on to read here, those that read a page as many times as it
    /// has facts: the page is given to the node that sent them, which from then on holds it and reads it itself.
    fn dist_hot(&mut self, pg: &mut Pages, rules: &[Vec<Fired>]) {
        let Some(d) = self.dist.as_mut() else { return };
        let mut due = Vec::new();
        for c in d.came.0.iter().filter(|c| c.ord != WHOLE && c.pos & HERE == 0 && c.from != d.node && c.news.is_none()) {
            let f = &rules[c.rule.0 as usize][c.rule.1 as usize];
            let Some(page) = f.order(c.ord).get(c.pos as usize).and_then(|st| fetch_page(f, st, c.slots(&d.came.1))) else { continue };
            if d.subs.get(&page).is_some_and(|m| m >> c.from & 1 != 0) {
                continue;
            }
            let n = d.hot.entry((page, c.from)).or_default();
            *n += 1;
            if n.is_power_of_two() {
                due.push((page, c.from, *n));
            }
        }
        if due.is_empty() {
            return;
        }
        let mut xs: Vec<usize> = due.iter().map(|&((rel, at, _), _, _)| pg.want(rel, 1 << at)).collect();
        xs.sort_unstable();
        xs.dedup();
        pg.open_all(&self.store, self.par.threads, &xs);
        for ((rel, at, v), from, n) in due {
            let mut k = KeyHash::default();
            k.add(v);
            let size: usize = pg.under(rel, pg.ix_of[&(rel, 1u64 << at)], k.0, false).map(|p| p.len()).sum();
            if size <= n as usize && !d.asked_in.contains(&(from, rel, at, v)) {
                d.asked_in.push((from, rel, at, v));
            }
        }
    }

    /// ON SEVERAL NODES: the pages given this node held from then on; and the pages due to the others given, with every
    /// fact under them that it holds.
    fn dist_serve(&mut self, pg: &mut Pages) {
        let Some(d) = self.dist.as_mut() else { return };
        for page in std::mem::take(&mut d.answered_in) {
            pg.cached.insert(dist::page_key(page.0, page.1, page.2));
            d.cached.insert(dist::page_key(page.0, page.1, page.2));
        }
        let asked = std::mem::take(&mut d.asked_in);
        if asked.is_empty() {
            return;
        }
        let mut xs: Vec<usize> = asked.iter().map(|&(_, rel, at, _)| pg.want(rel, 1 << at)).collect();
        xs.sort_unstable();
        xs.dedup();
        pg.open_all(&self.store, self.par.threads, &xs);
        for (from, rel, at, v) in asked {
            let x = pg.ix_of[&(rel, 1u64 << at)];
            let mut k = KeyHash::default();
            k.add(v);
            for part in pg.under(rel, x, k.0, false) {
                for &id in part {
                    let here = if at == 0 { Term::atom(self.store.rec(id).persp) == v } else { self.store.args(id).get(at as usize - 1) == Some(&v) };
                    if here && self.store.alive(id) {
                        d.send(from, id, dist::FILL);
                    }
                }
            }
            d.answer(from, (rel, at, v));
        }
    }

    /// ON SEVERAL NODES: where each relation is held, over every rule of the world, in any stage: by the arguments its
    /// steps are asked by, the most asked first; whole where a step reads it unkeyed, an aggregate or a closure reads
    /// it, or the session reads it after the pass; and on node 0 where the question reads it.
    fn dist_routes(&mut self) -> FxMap<Sym, dist::Route> {
        let mut by: FxMap<Sym, FxMap<u8, usize>> = FxMap::default();
        let mut all: FxSet<Sym> = FxSet::default();
        for name in ["scan_request", "want_of", "permit"] {
            all.extend(self.h.syms.find(name));
        }
        let heads: FxSet<Sym> = self.rules.iter().map(|r| r.clause.head.rel).collect();
        for r in &self.rules {
            let mut f = Fired::new(&self.h, r);
            f.closure = r.plan.iter().map(|b| b.lit().and_then(|l| self.vc.vclosure_for(l.rel))).collect();
            for b in &r.plan {
                if let (BodyElem::Agg(a), false) = (b, f.whole.iter().chain(f.from.iter().chain(&f.ahead).flat_map(|(_, o)| o)).filter(|st| r.plan[st.at].lit().is_none() && std::ptr::eq(&r.plan[st.at], b)).all(|st| st.agg != NO_ROUTE)) {
                    all.extend(a.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel));
                }
            }
            for (code, rel, p) in f.routed() {
                // (a premise read in an order begun at news of what no rule concludes, as given facts come, is read where
                // each node holds it: it does not hold the relation by another argument)
                let (ord, st) = ((code / 1024) as u16, &f.order((code / 1024) as u16)[code % 1024]);
                let began = if ord > AHEAD { ord - AHEAD - 1 } else { ord.wrapping_sub(1) } as usize;
                if ord != 0 && matches!(r.plan[st.at], BodyElem::Pos(_)) && f.closure[st.at].is_none() && r.plan[began].lit().is_some_and(|l| !heads.contains(&l.rel)) {
                    continue;
                }
                match p {
                    Some(p) => *by.entry(rel).or_default().entry(p).or_default() += 1,
                    None => {
                        all.insert(rel);
                    }
                }
            }
        }
        // (and what says where an answer's nodes are: the relations the plan's sites name)
        let mut zero: FxSet<Sym> = self.dist.as_ref().and_then(|d| d.answer.as_ref()).into_iter().flatten().filter_map(|n| self.h.syms.find(n)).collect();
        if let (Some(site), Some(plan)) = (self.h.syms.find("site"), self.h.syms.find("fixpointplan")) {
            zero.insert(site);
            zero.extend(self.store.rel_persp(&self.h, site, plan).into_iter().filter_map(|f| self.store.args(f).first()?.as_atom()));
        }
        // (a closure of a tree every rule asks by an end is held in parts: an edge by its child, a nearest's
        // condition by its node, each node's trees of the edges it holds; else whole by every node)
        let mut tree: FxSet<Sym> = FxSet::default();
        for (ci, c) in self.vc.vclosures.iter().enumerate() {
            let cond = self.store.virtuals.get(ci).and_then(|v| v.near).map(|n| n.cond);
            let rels: Vec<Sym> = [c.rel, c.edge, c.src].into_iter().chain(cond).collect();
            if self.vc.vparts(ci) && !self.dist.as_ref().is_some_and(|d| d.trees_whole) && !rels.iter().any(|r| all.contains(r) || zero.contains(r)) {
                *by.entry(c.src).or_default().entry(2).or_default() += 1;
                tree.extend([c.src, c.edge].into_iter().chain(cond));
                if let Some(x) = cond {
                    *by.entry(x).or_default().entry(1).or_default() += 1;
                }
            } else {
                all.extend(rels);
            }
        }
        // (a relation no rule concludes is loaded whole by every node: each reads it where it stands; where each node
        // loaded its own files, one a file has facts of is held by its keys)
        let files = self.dist.as_ref().and_then(|d| d.files.as_ref());
        all.extend(by.keys().copied().filter(|r| !heads.contains(r) && !files.is_some_and(|f| f.rels.contains(self.h.name(*r)))));
        let mut out: FxMap<Sym, dist::Route> = FxMap::default();
        for (rel, ps) in by {
            let mut ps: Vec<(u8, usize)> = ps.into_iter().collect();
            ps.sort_by_key(|&(p, n)| (std::cmp::Reverse(n), p));
            out.entry(rel).or_default().pos = ps.into_iter().map(|x| x.0).collect();
        }
        for rel in all {
            out.entry(rel).or_default().all = true;
        }
        for rel in zero {
            out.entry(rel).or_default().zero = true;
        }
        for rel in tree {
            out.entry(rel).or_default().tree = true;
        }
        out
    }

    /// The pages of the facts `comps` read, and each rule as it fires.
    fn pages_build(&mut self, comps: &[Vec<Rc<ERule>>]) -> Result<(Pages, Vec<Vec<Fired>>), Halt> {
        let mut pg = Pages { part: self.dist.as_ref().map(|d| d.part.clone()), cached: self.dist.as_ref().map(|d| d.cached.clone()).unwrap_or_default(), ..Default::default() };
        let mut read: FxSet<Sym> = FxSet::default();
        let mut fired: Vec<Vec<Fired>> = Vec::with_capacity(comps.len());
        for comp in comps {
            let mut fs: Vec<Fired> = comp
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let mut f = Fired::new(&self.h, r);
                    f.closure = r.plan.iter().map(|b| b.lit().and_then(|l| self.vc.vclosure_for(l.rel))).collect();
                    f.pure = pure(&self.h, &self.v, &f);
                    f.id = (fired.len() as u32, i as u32);
                    if let Some(p) = &pg.part {
                        place(&mut f, p);
                    }
                    f
                })
                .collect();
            for f in &mut fs {
                let r = f.r.clone();
                for st in f.orders_mut().flat_map(|o| o.iter_mut()) {
                    if let Some(l) = r.plan[st.at].lit() {
                        read.insert(l.rel);
                        st.ix = pg.want(l.rel, st.mask);
                    }
                }
                // (a negation met by an edit's news is asked whole)
                for b in &r.plan {
                    if let BodyElem::Neg(l) = b {
                        pg.want(l.rel, (1u64 << (l.args.len() + 1).min(63)) - 1);
                    }
                }
            }
            fired.push(fs);
        }
        // (filing a world's facts is no step, and a world at the wall takes gigabytes to file: the wall is met as it goes)
        let part = pg.part.clone();
        for rel in read {
            let (mut ids, mut mine) = (self.store.rel_all(&self.h, rel), Vec::new());
            // (on several nodes, the facts this node holds)
            if let Some(p) = &part {
                ids.retain(|&id| {
                    let persp = self.store.rec(id).persp;
                    if is_kernel_ledger(&self.h, persp) {
                        mine.push(true);
                        return true;
                    }
                    let (m, last) = p.holders(&self.h, rel, persp, self.store.args(id));
                    let held = m >> p.node & 1 != 0;
                    if held {
                        mine.push(last == p.node);
                    }
                    held
                });
            } else {
                mine = vec![true; ids.len()];
            }
            for (c, ids) in ids.chunks(1 << 16).enumerate() {
                self.memory_met()?;
                pg.file(&self.h, &self.store, self.par.threads, ids, &mine[c << 16..]);
            }
        }
        if let Some(d) = self.dist.as_mut() {
            d.said.held = pg.all.values().map(|v| v.len() as u64).sum();
        }
        self.pages_bytes = pg.bytes();
        Ok((pg, fired))
    }

    /// `news` to its fixpoint, each round of it meeting `rules` at each premise that reads it.
    fn pages_news(&mut self, pg: &mut Pages, rules: &[Vec<Fired>], sc: &mut Scratch, mut news: Front, mut mark: FactId) -> Result<(), Result<Back, Halt>> {
        loop {
            // (every fact from `mark` on is this round's news, or made by it)
            self.pages_mark = Some(mark);
            mark = self.store.len_ids();
            let mut fresh: Vec<FactId> = news.keys.iter().collect();
            pg.round += 1;
            // (on several nodes a fact not filed here yet is filed, and goes on to its next holder; the last meets it
            // as news)
            let mut cur = std::mem::take(&mut news);
            let mut mine = Vec::new();
            if let Some(d) = self.dist.as_mut() {
                let me = d.part.node;
                cur = Front::default();
                self.dist_hot(pg, rules);
                self.dist_serve(pg);
                let d = self.dist.as_mut().unwrap();
                // (a fact goes from holder to holder, each that holds a page of it others asked for adding them, and the
                // last it comes to meets it as news; one of a page asked for is held, and goes no further)
                let (fill, mut todo_in) = (std::mem::take(&mut d.fill_in), std::mem::take(&mut d.todo_in));
                let mut met = Vec::new();
                fresh.retain(|&id| {
                    let filed = pg.filed(id);
                    let r = self.store.rec(id);
                    let came = todo_in.remove(&id);
                    if came.is_none() && fill.contains(&id) {
                        mine.push(false);
                        return !filed;
                    }
                    let (m, last) = if is_kernel_ledger(&self.h, r.persp) { (1 << me, me) } else { d.part.holders(&self.h, r.rel, r.persp, self.store.args(id)) };
                    if came.is_none() && (filed || m >> me & 1 == 0) {
                        if !filed && d.part.tree(&self.h, r.rel, self.store.args(id)).0 {
                            self.vc.foreign.insert(id);
                        }
                        return false;
                    }
                    // (the low half the nodes still to go to, the high half those it went through; the last holder
                    // meets it, after every other, so it goes through each other node once)
                    let c = came.unwrap_or(m);
                    let seen = (c >> 32) | if me == last { 0 } else { 1 << me };
                    let mut todo = c & 0xffff_ffff & !(1 << me);
                    if d.subs_rel.contains(&r.rel) {
                        todo |= d.part.asked_of(&self.h, &d.subs, r.rel, r.persp, self.store.args(id)) & !(1 << me);
                    }
                    todo &= !seen;
                    if me == last && todo != 0 {
                        todo |= 1 << me;
                    }
                    match dist::Part::hop(todo, last) {
                        Some(to) => d.send(to, id, todo | seen << 32),
                        None if !pg.met(id) => met.push((r.rel, id)),
                        None => {}
                    }
                    if filed {
                        return false;
                    }
                    mine.push(false);
                    true
                });
                d.said.held += fresh.len() as u64;
                // (one filed here before, as it went on to the others, is this round's news now)
                for (rel, id) in met {
                    cur.note(rel, id);
                    pg.meet(rel, id);
                    if let Some(r) = pg.news_of.get_mut(id as usize).filter(|r| **r != NO_ROW) {
                        *r = pg.round;
                    }
                }
            }
            for (c, ids) in fresh.chunks(1 << 16).enumerate() {
                self.memory_met().map_err(Err)?;
                seal_due(pg);
                pg.file(&self.h, &self.store, self.par.threads, ids, mine.get(c << 16..).unwrap_or(&[]));
            }
            self.pages_bytes = pg.bytes();
            crate::engine::PAGES_SEALABLE.store(pg.sealable(), std::sync::atomic::Ordering::Relaxed);
            if pg.edit {
                pg.made.extend_from_slice(&fresh);
            }
            self.peak_rows = self.peak_rows.max(fresh.len() as i64);
            let (carries, cslots) = self.dist.as_mut().map(|d| std::mem::take(&mut d.came)).unwrap_or_default();
            if cur.keys.is_empty() && carries.is_empty() {
                // (what goes on to another node goes now, and what came since is met)
                if self.dist.is_none() {
                    return Ok(());
                }
                self.dist_news(&mut news, false).map_err(Err)?;
                if news.keys.is_empty() && self.dist.as_ref().is_some_and(|d| !d.waiting()) {
                    return Ok(());
                }
                continue;
            }
            pg.news = cur
                .by_rel
                .iter()
                .map(|(rel, ids)| (*rel, ids.iter().collect()))
                .collect();
            pg.news_by.clear();
            pg.news_keys.clear();
            for f in rules.iter().flatten() {
                for st in f.from.iter().chain(&f.ahead).flat_map(|(_, o)| o).filter(|st| st.news && st.mask != 0) {
                    let Some(l) = f.r.plan[st.at].lit() else { continue };
                    if pg.news.contains_key(&l.rel) {
                        pg.news_by.entry((l.rel, st.mask)).or_default();
                        if self.dist.is_some() {
                            pg.news_keys.entry((l.rel, st.mask)).or_default();
                        }
                    }
                }
            }
            let pg = &*pg;
            let mut tasks = Vec::new();
            for f in rules.iter().flatten() {
                // (a reader of a closure is fired whole once its edges moved since it last was, else from its news)
                if self.vc.any && self.vc.vreader_due(&self.store, &f.r, &cur) {
                    // (on several nodes a closure's edges are met as news by one node: every node fires the reader
                    // whole over the facts it meets, once every node holds what made it due)
                    if let Some(d) = self.dist.as_mut() {
                        let me = d.node;
                        for to in (0..d.n).filter(|&j| j != me) {
                            d.carry(to, f.id, WHOLE, 0, &[], dist::Tag::default(), None, None);
                        }
                    }
                    tasks.push(Task::Fire(f, None));
                    continue;
                }
                for (i, _) in &f.from {
                    if matches!(&f.r.plan[*i], BodyElem::Pos(l) if pg.news.contains_key(&l.rel)) {
                        tasks.push(Task::Fire(f, Some(*i)));
                    }
                }
            }
            let mut carries = carries;
            if let Some(d) = self.dist.as_mut() {
                let me = d.node;
                for c in carries.iter().filter(|c| c.tag.node == me && c.ord != WHOLE && c.pos & !HERE > 0) {
                    let f = &rules[c.rule.0 as usize][c.rule.1 as usize];
                    if f.order(c.ord)[(c.pos & !HERE) as usize].route == ORIGIN {
                        d.begun.entry((c.rule, c.ord)).or_default().1 += 1;
                    }
                }
            }
            carries.sort_by_key(|c| (c.rule, c.ord, c.pos, c.news.is_some(), c.tag.round, c.tag.node));
            self.carry_slots = cslots;
            // (firings begun for several nodes' news of one round are begun once)
            let alike = |a: &dist::Carry, b: &dist::Carry| (a.rule, a.ord, a.pos) == (b.rule, b.ord, b.pos) && a.news == b.news && (a.tag == b.tag || a.news.is_none() && a.pos == 0 && a.ord != WHOLE && a.tag.round == b.tag.round);
            tasks.extend(carries.chunk_by(alike).map(|cs| Task::Carry(&rules[cs[0].rule.0 as usize][cs[0].rule.1 as usize], cs)));
            self.pages_round(pg, &tasks, sc, &mut news)?;
        }
    }

    /// Whether this node fires `f` in the order `at`: from news it met, or whole where it begins at the facts each
    /// node meets; else the node the rule's name falls to.
    fn takes(&self, pg: &Pages, f: &Fired, at: Option<usize>) -> bool {
        pg.part.as_ref().is_none_or(|p| at.is_some() || f.whole.first().is_some_and(|s| s.mine) || p.fires(&self.h, f.r.id))
    }

    /// The pure firings of a round cut for the threads: a firing whose first step reads more than its share of the
    /// round's work is solved in pieces, each beginning at a stretch of what that step reads (one node only); each piece
    /// with the width of its firing.
    fn pieces(&self, pg: &Pages, tasks: &[Task], ro: &[usize]) -> Vec<(usize, Option<(usize, usize)>, usize)> {
        let first = |k: usize| -> usize {
            let Task::Fire(f, at) = tasks[ro[k]] else { return 0 };
            let Some(st) = f.steps_in(&self.h, &self.store, pg, at).first() else { return 0 };
            match &f.r.plan[st.at] {
                BodyElem::Pos(l) if pg.part.is_none() && f.closure[st.at].is_none() => {
                    pg.under_news(&self.store, l.rel, st, key(&self.h, f, st.at, st.mask, &vec![None; f.vars.len()]), true).1
                }
                _ => 0,
            }
        };
        let n: Vec<usize> = (0..ro.len()).map(first).collect();
        let size = (n.iter().sum::<usize>() / (self.par.threads * 32)).max(1 << 8);
        let mut out = Vec::with_capacity(ro.len());
        for (k, &n) in n.iter().enumerate() {
            let m = n.div_ceil(size).max(1);
            out.extend((0..m).map(|j| (k, (m > 1).then_some((j * n / m, (j + 1) * n / m)), n)));
        }
        out
    }

    /// A round's firings, the pure ones solved first on the threads, then concluded in their order with the rest.
    fn pages_round(&mut self, pg: &Pages, tasks: &[Task], sc: &mut Scratch, news: &mut Front) -> Result<(), Result<Back, Halt>> {
        let ro: Vec<usize> = (0..tasks.len())
            .filter(|&k| match tasks[k] {
                Task::Fire(f, at) => f.pure && self.takes(pg, f, at),
                Task::Carry(f, cs) => f.pure && cs[0].ord != WHOLE,
            })
            .collect();
        let wide = !pg.edit && ro.len() > 1;
        // (the trees of the closures they read, as the round begins: a reader fired whole has seen their edges as they
        // stand now, and what the round adds to them makes it due again)
        let mut trees: Vec<Rc<[(Sym, Rc<crate::forest::Forest>)]>> = Vec::new();
        if wide && self.vc.any {
            trees = vec![Rc::from(Vec::new()); self.vc.vclosures.len()];
            for &k in &ro {
                let f = tasks_rule(&tasks[k]);
                for &ci in f.closure.iter().flatten() {
                    trees[ci] = self.vc.vforests(&mut self.store, ci);
                }
                if matches!(tasks[k], Task::Fire(_, None)) {
                    self.vc.vreader_fired(&self.store, &f.r);
                }
            }
        }
        let v = Ro { v: &self.v, trees: trees.iter().map(|t| &t[..]).collect() };
        let pieces = if wide { self.pieces(pg, tasks, &ro) } else { Vec::new() };
        // (the widest firings begun first, so that no thread is left with one when the others are done)
        let mut by_width: Vec<usize> = (0..pieces.len()).collect();
        by_width.sort_by_key(|&q| std::cmp::Reverse(pieces[q].2));
        let read = par::Read((&self.h, &v, &self.store, pg, tasks, &ro, &self.carry_slots[..], &pieces[..], &by_width[..]));
        let solved: Vec<Found> = par::spread(self.par.threads, pieces.len(), wide, |q| {
            let &(h, v, store, pg, tasks, ro, cslots, pieces, by_width) = read.get();
            let (k, range, _) = pieces[by_width[q]];
            let me = pg.part.as_ref().map_or(0, |p| p.node);
            let mut out = Found { tag: dist::Tag { node: me, round: pg.round }, range, ..Found::default() };
            let (mut trail, mut prems) = (Vec::new(), vec![PremRef::Bi(0); tasks_rule(&tasks[ro[k]]).r.plan.len()]);
            match tasks[ro[k]] {
                Task::Fire(f, at) => solve_ro(h, v, store, pg, f, f.steps_in(h, store, pg, at), &mut vec![None; f.vars.len()], &mut trail, &mut prems, &mut out),
                Task::Carry(f, cs) => {
                    out.tag = cs[0].tag;
                    out.ship = shipped(store, f, cs);
                    out.sieves = sieves(cs);
                    let cs = match begun(cs) {
                        Some(p) => {
                            out.tag = dist::Tag { node: dist::MULTI, round: cs[0].tag.round };
                            out.pending = p;
                            &cs[..1]
                        }
                        None => cs,
                    };
                    out.here = (cs[0].pos & HERE != 0).then_some(cs[0].pos & !HERE);
                    let steps = &f.order(cs[0].ord)[(cs[0].pos & !HERE) as usize..];
                    let mut b = Vec::with_capacity(f.vars.len());
                    for c in cs {
                        b.clear();
                        b.extend_from_slice(c.slots(cslots));
                        solve_ro(h, v, store, pg, f, steps, &mut b, &mut trail, &mut prems, &mut out);
                    }
                }
            }
            out
        });
        // (back in the firings' order, a firing's pieces joined)
        let mut solved: Vec<(usize, Found)> = by_width.into_iter().zip(solved).collect();
        solved.sort_unstable_by_key(|x| x.0);
        let mut by_task: Vec<Vec<Found>> = Vec::with_capacity(ro.len());
        for (q, x) in solved {
            match by_task.last_mut() {
                Some(last) if pieces[q - 1].0 == pieces[q].0 => last.push(x),
                _ => by_task.push(vec![x]),
            }
        }
        let mut found: Vec<Option<Found>> = by_task.into_iter().rev().map(|xs| Some(Found::join(xs))).collect();
        for (k, t) in tasks.iter().enumerate() {
            match *t {
                Task::Fire(f, at) => {
                    let fd = if wide && ro.binary_search(&k).is_ok() { found.pop().unwrap() } else { None };
                    self.pages_fire(pg, f, at, fd, sc, news, None)?;
                }
                Task::Carry(f, cs) if cs[0].ord == WHOLE => self.pages_fire(pg, f, None, None, sc, news, None)?,
                Task::Carry(f, cs) => {
                    let fd = if wide && ro.binary_search(&k).is_ok() { found.pop().unwrap() } else { None };
                    self.pages_fire(pg, f, None, fd, sc, news, Some(cs))?;
                }
            }
        }
        self.dist_round(news).map_err(Err)
    }

    /// `f` fired whole, or from one new fact at premise `at`, or gone on from where another node sent it (`carry`),
    /// its conclusions concluded into `news`.
    #[allow(clippy::too_many_arguments)]
    fn pages_fire(&mut self, pg: &Pages, f: &Fired, at: Option<usize>, found: Option<Found>, sc: &mut Scratch, news: &mut Front, carry: Option<&[dist::Carry]>) -> Result<(), Result<Back, Halt>> {
        let whole = at.is_none() && carry.is_none();
        if carry.is_none() && !self.takes(pg, f, at) {
            if at.is_none() && self.vc.any {
                self.vc.vreader_fired(&self.store, &f.r);
            }
            return Ok(());
        }
        let r = &f.r;
        let (b, trail, prems) = (&mut sc.b, &mut sc.trail, &mut sc.prems);
        b.clear();
        match carry {
            Some(cs) => b.extend_from_slice(cs[0].slots(&self.carry_slots)),
            None => b.resize(f.vars.len(), None),
        }
        trail.clear();
        prems.clear();
        prems.resize(r.plan.len(), PremRef::Bi(0));
        let steps = match carry {
            Some(cs) => &f.order(cs[0].ord)[(cs[0].pos & !HERE) as usize..],
            None => f.steps_in(&self.h, &self.store, pg, at),
        };
        *self.cost.fires_by_rule.entry(r.id).or_insert(0) += 1;
        let me = pg.part.as_ref().map_or(0, |p| p.node);
        let mut tag = carry.map_or(dist::Tag { node: me, round: pg.round }, |cs| cs[0].tag);
        let pending = carry.and_then(begun);
        let outer_ship = std::mem::replace(&mut self.news_ship, carry.and_then(|cs| shipped(&self.store, f, cs)));
        let outer_sieves = std::mem::replace(&mut self.news_sieves, carry.map(sieves).unwrap_or_default());
        let carry = match (&pending, carry) {
            (Some(_), Some(cs)) => {
                tag.node = dist::MULTI;
                Some(&cs[..1])
            }
            _ => carry,
        };
        let outer_pending = std::mem::replace(&mut self.news_pending, pending.unwrap_or_default());
        // (an order begun elsewhere than at the news is begun on every node: each reads what it meets, and comes
        // back here to read the news)
        // (the news go with it where fewer than the firings that came back to read them before, news for news)
        if let (None, Some(i), Some(d)) = (carry, at, self.dist.as_mut()) {
            if steps[0].at != i {
                let rel = r.plan[i].lit().unwrap().rel;
                let ids = pg.news.get(&rel).map_or(&[][..], |v| &v[..]);
                let b = d.begun.entry((f.id, i as u16 + 1)).or_default();
                let ship = b.0 > 0 && b.0 * (d.n as u64 - 1) < b.1;
                b.0 += if ship { 0 } else { ids.len() as u64 };
                // (else the keys of the news go with it: a firing whose key no news has ends there)
                let mask = f.order(i as u16 + 1).iter().find(|st| st.news).map_or(0, |st| st.mask);
                let sieve = pg.news_keys.get(&(rel, mask)).filter(|_| !ship).map(|c| {
                    c.get_or_init(|| {
                        let (h, store) = (&self.h, &self.store);
                        let mut k: Vec<u64> = ids.iter().map(|&id| d.part.key(h, std::iter::once(Term::atom(store.rec(id).persp)).chain(store.args(id).iter().copied()).enumerate().filter(|(j, _)| mask >> j & 1 != 0).map(|x| x.1))).collect();
                        k.sort_unstable();
                        k.dedup();
                        k.into()
                    })
                    .clone()
                });
                for to in (0..d.n).filter(|&to| to != me) {
                    d.carry(to, f.id, i as u16 + 1, 0, &vec![None; f.vars.len()], tag, ship.then(|| ids.to_vec()), sieve.clone());
                }
            }
        }
        let outer_tag = std::mem::replace(&mut self.news_tag, tag);
        let outer_here = std::mem::replace(&mut self.news_here, carry.and_then(|cs| (cs[0].pos & HERE != 0).then_some(cs[0].pos & !HERE)));
        let fresh0 = news.keys.len();
        if whole {
            if self.vc.any && found.is_none() {
                self.vc.vreader_fired(&self.store, r);
            }
            let n = self.cost.activation_by_rule.len() as u64 + 1;
            self.cost.activation_by_rule.entry(r.id).or_insert(n);
        }
        let read0 = self.cost.read_rows;
        let outer_reads = std::mem::replace(&mut self.pages_reads, vec![(0, 0, None, 0, 0); r.plan.len()]);
        let outer = self.cur_rule.replace(r.id);
        let was = std::mem::replace(&mut self.firing, true);
        let mark = self.cost.steps_mark(self.spent_steps());
        let done = match found.filter(|fd| !fd.full) {
            None => match carry {
                Some(cs) => cs.iter().try_for_each(|c| {
                    b.clear();
                    b.extend_from_slice(c.slots(&self.carry_slots));
                    trail.clear();
                    self.pages_solve(pg, f, steps, b, trail, prems, news)
                }),
                None => self.pages_solve(pg, f, steps, b, trail, prems, news),
            },
            Some(fd) => {
                if let Some(d) = self.dist.as_mut() {
                    for (k, &(to, ord, pos, tag)) in fd.carries.iter().enumerate() {
                        let sl = &fd.cslots[k * f.vars.len()..(k + 1) * f.vars.len()];
                        d.carry(to, f.id, ord, pos, sl, tag, None, None);
                    }
                }
                self.cost.read_rows += fd.read;
                self.vc.rows_read += fd.vread;
                for (e, (n, w, at, k, m)) in self.pages_reads.iter_mut().zip(&fd.reads) {
                    *e = (*n, *w, at.as_ref().map(|b| f.subst(b)), *k, *m);
                }
                let put = self.heads_put(pg, f, &fd);
                let (v, p) = (f.vars.len(), r.plan.len());
                let mut done = Ok(());
                match &put {
                    Some(put) if !pg.withdraw && !self.add.adding && !self.ds.check => done = self.pages_conclude_many(f, &fd, put, news),
                    _ => {
                        for k in 0..fd.n {
                            let (sl, ps) = fd.at(k, v, p);
                            done = self.pages_leaf(pg, f, sl, ps, news, put.as_ref().map(|x| x[k]));
                            if done.is_err() {
                                // (the facts put for the instances after a wall are taken out again: nothing concluded them)
                                if let Some(put) = &put {
                                    let after: Vec<FactId> = put[k + 1..].iter().filter(|x| x.1).map(|x| x.0).collect();
                                    self.store.remove_many(&after);
                                }
                                break;
                            }
                        }
                    }
                }
                done
            }
        };
        // (what the firing wrote of itself, a sealed cell's reflection, is news too)
        for (rel, ids) in std::mem::take(&mut self.cur_front).by_rel {
            for id in ids {
                news.note(rel, id);
            }
        }
        // (the reads of a firing noted at once: by premise, and the rule's at the premise that read the most)
        let reads = std::mem::replace(&mut self.pages_reads, outer_reads);
        let read = self.cost.read_rows - read0;
        for (i, (n, w, at, asked, met)) in reads.iter().enumerate().filter(|(_, x)| x.3 > 0) {
            let Some(key) = cost::prem_key(&r.plan[i]) else { continue };
            let widest = match (at, r.plan[i].lit()) {
                (Some(sb), Some(l)) if *w > self.cost.prem_cost.get(&(r.id, key)).map_or(0, |c| c.widest.n) => Some(cost::Widest { n: *w, at: l.args.iter().map(|a| resolve(&mut self.h, *a, sb)).collect() }),
                _ => None,
            };
            let c = self.cost.prem_cost.entry((r.id, key)).or_default();
            c.read += n;
            c.rows_in += asked;
            c.rows_out += met;
            if let Some(wd) = widest {
                c.widest = wd;
            }
        }
        if read > 0 {
            let best = (0..reads.len()).max_by_key(|&i| reads[i].0).unwrap_or(0);
            if let Some(l) = r.plan.get(best).and_then(|b| b.lit()) {
                self.cost.read_rows = read0;
                let sb = reads[best].2.clone().unwrap_or_default();
                self.note_read(l, &sb, read as usize);
            }
        }
        if whole {
            self.cost.fresh_whole_by_rule.entry(r.id).or_insert((news.keys.len() - fresh0) as u64);
        }
        self.cost.steps_note(r.id, mark, self.spent_steps());
        self.firing = was;
        self.cur_rule = outer;
        self.news_tag = outer_tag;
        self.news_here = outer_here;
        self.news_pending = outer_pending;
        self.news_ship = outer_ship;
        self.news_sieves = outer_sieves;
        done
    }

    /// An instance found: concluded, or in an edit's withdrawing withdrawn.
    /// The facts of `fd`'s instances put at once (`Store::put_many`), on several threads, where each head is made of
    /// slots and values and no wall of steps, rows or disk can fall among them; None where each is put as it is
    /// concluded.
    fn heads_put(&mut self, pg: &Pages, f: &Fired, fd: &Found) -> Option<Vec<(FactId, bool)>> {
        let head = &f.r.clause.head;
        let n = fd.n as i64;
        if n < 64
            || pg.withdraw
            || head.temporal == Temporal::Next
            || self.lat.algebra(head.rel).cell.is_some()
            || !(self.prov.no_provenance || self.defers(head.rel))
            || self.steps.saturating_add(n) > self.budget
            || self.rows.saturating_add(n) > self.space
            || self.disk != i64::MAX && self.budget != i64::MAX && self.disk_bytes().saturating_add(n * (256 + 32 * head.args.len() as i64)) > self.disk
        {
            return None;
        }
        let at = |t: Term| match t.kind() {
            TermK::Var(x) => Some(Err(f.vars.iter().position(|y| *y == x)?)),
            _ if self.h.is_ground(t) => Some(Ok(t)),
            _ => None,
        };
        let terms: Vec<Result<Term, usize>> = std::iter::once(head.persp).chain(head.args.iter().copied()).map(at).collect::<Option<_>>()?;
        if matches!(terms[0], Ok(p) if p.as_atom().is_none_or(|p| is_kernel_ledger(&self.h, p))) {
            return None;
        }
        let v = f.vars.len();
        let made = |h: &Heap, k: usize, j: usize| match terms[j] {
            Ok(t) => Some(t),
            Err(i) => fd.at(k, v, f.r.plan.len()).0[i].filter(|&t| h.is_ground(t) && (j > 0 || t.as_atom().is_some_and(|p| !is_kernel_ledger(h, p)))),
        };
        // (the heads checked and made on the threads, each its chunk of one list)
        const CH: usize = 1 << 12;
        let w = terms.len();
        let mut heads: Vec<Term> = Vec::with_capacity(fd.n * w);
        let jobs: Vec<_> = heads.spare_capacity_mut()[..fd.n * w].chunks_mut(CH * w).map(std::sync::Mutex::new).collect();
        let read = par::Read(&self.h);
        let made = par::spread(self.par.threads, jobs.len(), fd.n >= 2 * CH, |c| {
            let (h, mut out) = (*read.get(), jobs[c].lock().unwrap());
            for (i, k) in (c * CH..((c + 1) * CH).min(fd.n)).enumerate() {
                for j in 0..w {
                    out[i * w + j].write(made(h, k, j)?);
                }
            }
            Some(())
        });
        drop(jobs);
        made.into_iter().collect::<Option<()>>()?;
        // SAFETY: every slot of every instance was written above.
        unsafe { heads.set_len(fd.n * w) };
        // (a piece at a time, so that what the store holds while it puts them stays small)
        let mut put = Vec::with_capacity(fd.n);
        for piece in heads.chunks(terms.len() << 16) {
            put.extend(self.store.put_many(&self.h, self.par.threads, head.rel, piece, head.args.len(), F_TICK));
        }
        Some(put)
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

    /// `pages_conclude_many` for a wide batch that keeps witnesses and meets no wall: the premises named and the
    /// witnesses told on threads (`Store::support_many`), the rest one at a time; false where it does not apply.
    fn conclude_wide(&mut self, f: &Fired, fd: &Found, put: &[(FactId, bool)], news: &mut Front) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        use std::sync::Mutex;
        const PIECE: usize = 1 << 10;
        let r = &f.r;
        let n = put.len();
        let (v, p, rel, threads) = (f.vars.len(), r.plan.len(), r.clause.head.rel, self.par.threads);
        let defers = self.defers(rel);
        if self.prov.no_witness
            || self.lat.has_cells()
            || threads < 2
            || n < 2 * PIECE
            || !(defers || self.prov.no_provenance)
            || self.steps.saturating_add(n as i64) >= self.budget
            || self.rows.saturating_add(n as i64) >= self.space
            || self.disk != i64::MAX && self.budget != i64::MAX
            || crate::engine::MEMORY_FULL.load(Relaxed)
            || self.halted()
        {
            return false;
        }
        // (each instance's premises, and whether they are named from it alone: no closure row or element to write)
        let mut prems = vec![PremRef::Bi(0); n * p];
        let mut own = vec![true; n];
        let jobs: Vec<_> = prems.chunks_mut(PIECE * p).zip(own.chunks_mut(PIECE)).map(Mutex::new).collect();
        let lazy = par::Read(self.store.lazy.as_deref());
        par::spread(threads, n.div_ceil(PIECE), true, |c| {
            let mut g = jobs[c].lock().unwrap();
            let (pb, ob) = &mut *g;
            let lazy = *lazy.get();
            for (i, k) in (c * PIECE..((c + 1) * PIECE).min(n)).enumerate() {
                let ps = &mut pb[i * p..(i + 1) * p];
                ps.copy_from_slice(fd.at(k, v, p).1);
                ob[i] = (0..p).all(|j| !matches!(r.plan[j], BodyElem::Pos(_)) || matches!(ps[j].kind(), Prem::Fact(_)));
                for j in 0..p {
                    if !ob[i] || !matches!(r.plan[j], BodyElem::Neg(_) | BodyElem::Bi { .. }) {
                        continue;
                    }
                    if !lazy.is_some_and(|z| z.sayable(r.id, ps, j)) {
                        ob[i] = false;
                    } else {
                        ps[j] = if matches!(r.plan[j], BodyElem::Neg(_)) { PremRef::Neg(crate::store::LAZY) } else { PremRef::Bi(crate::store::LAZY) };
                    }
                }
            }
        });
        drop(jobs);
        let ids: Vec<FactId> = put.iter().map(|x| x.0).collect();
        let tick = self.store.tick;
        let told = self.store.support_many(threads, r.id, tick, &ids, &prems, &own);
        drop(prems);
        let (mut fresh, mut again, mut held_n) = (0u64, 0u64, 0i64);
        let mut ps = vec![PremRef::Bi(0); p];
        let mut noted = Vec::with_capacity(n);
        for (k, &(id, is_new)) in put.iter().enumerate() {
            fresh += is_new as u64;
            let held = match told[k] {
                Some(h) => h,
                None => {
                    let (sl, pr) = fd.at(k, v, p);
                    ps.copy_from_slice(pr);
                    self.name_prems(f, sl, &mut ps);
                    self.store.support_of(id, r.id, tick, &ps)
                }
            };
            if held {
                held_n += 1;
                if defers {
                    self.prov.defer_derived_by(&self.store, id, r.id);
                }
            } else {
                again += 1;
            }
            if is_new {
                noted.push(id);
            }
        }
        let steps = held_n + if self.ds.charge { again as i64 } else { 0 };
        let crossed = (self.steps + steps) / 0x400 - self.steps / 0x400;
        self.steps += steps;
        if crossed > 0 {
            self.note_heap();
            crate::engine::STEPS_DONE.fetch_add(0x400 * crossed, Relaxed);
        }
        self.rows += held_n;
        self.peak_rows = self.peak_rows.max(self.rows);
        news.keys.extend(&noted);
        news.by_rel.entry(rel).or_default().extend(noted);
        if fresh > 0 {
            *self.cost.new_by_rule.entry(r.id).or_insert(0) += fresh;
        }
        if again > 0 {
            *self.cost.again_by_rule.entry(r.id).or_insert(0) += again;
        }
        true
    }

    /// The instances of `fd`, whose heads `put` holds, concluded in their order: each witness written from one buffer
    /// of the batch's premises, and what is counted by rule counted once for the batch.
    fn pages_conclude_many(&mut self, f: &Fired, fd: &Found, put: &[(FactId, bool)], news: &mut Front) -> Result<(), Result<Back, Halt>> {
        if self.conclude_wide(f, fd, put, news) {
            return Ok(());
        }
        let r = &f.r;
        let (v, p, rel) = (f.vars.len(), r.plan.len(), r.clause.head.rel);
        let mut ps = vec![PremRef::Bi(0); p];
        let (tick, keep, defers) = (self.store.tick, !self.prov.no_witness || self.lat.has_cells(), self.defers(rel));
        let (mut fresh, mut again) = (0, 0);
        let mut noted = Vec::with_capacity(fd.n);
        let mut done = Ok(());
        for (k, &(id, is_new)) in put.iter().enumerate() {
            fresh += is_new as u64;
            let held = if keep {
                let (sl, pr) = fd.at(k, v, p);
                ps.copy_from_slice(pr);
                self.name_prems(f, sl, &mut ps);
                self.store.support_of(id, r.id, tick, &ps)
            } else {
                is_new
            };
            if !held {
                again += 1;
                if self.ds.charge {
                    done = self.bump_steps();
                }
            } else if let Err(e) = self.bump_steps() {
                self.wall.cut_tail = Some(Tail::Fact { rule: r.id, rel, persp: self.store.rec(id).persp, args: self.store.args(id).to_vec(), id, is_new });
                done = Err(e);
            } else {
                done = self.charge_row(Some(r.id), true);
                if done.is_ok() {
                    if defers {
                        self.prov.defer_derived_by(&self.store, id, r.id);
                    } else if !self.prov.no_provenance {
                        let (persp, args) = (self.store.rec(id).persp, self.store.args(id).to_vec());
                        self.write_derived_by(r.id, rel, persp, &args, id, news);
                    }
                }
            }
            if done.is_err() {
                // (the facts put for the instances after a wall are taken out again: nothing concluded them)
                let after: Vec<FactId> = put[k + 1..].iter().filter(|x| x.1).map(|x| x.0).collect();
                self.store.remove_many(&after);
                break;
            }
            if is_new {
                noted.push(id);
            }
        }
        news.keys.extend(&noted);
        news.by_rel.entry(rel).or_default().extend(noted);
        if fresh > 0 {
            *self.cost.new_by_rule.entry(r.id).or_insert(0) += fresh;
        }
        if again > 0 {
            *self.cost.again_by_rule.entry(r.id).or_insert(0) += again;
        }
        done.map_err(Err)
    }

    #[allow(clippy::too_many_arguments)]
    fn pages_leaf(&mut self, pg: &Pages, f: &Fired, b: &[Option<Term>], prems: &[PremRef], news: &mut Front, put: Option<(FactId, bool)>) -> Result<(), Result<Back, Halt>> {
        let r = &f.r;
        // (the substitution is made only where a premise is said by it)
        let mut ps = prems.to_vec();
        let sb = self.name_prems(f, b, &mut ps);
        if let (Some((id, is_new)), false) = (put, pg.withdraw) {
            let persp = self.store.rec(id).persp;
            return self.concluded(r, persp, None, ps, id, is_new, news).map_err(Err);
        }
        let s = sb.unwrap_or_else(|| f.subst(b));
        if pg.withdraw {
            let head = &r.clause.head;
            let persp = walk(&self.h, head.persp, &s).as_atom();
            let args: Vec<Term> = head.args.iter().map(|a| resolve(&mut self.h, *a, &s)).collect();
            if let Some(y) = persp.and_then(|p| self.store.get(head.rel, p, &args)) {
                pg.withdrawn.borrow_mut().push((y, r.id, ps));
            }
            return Ok(());
        }
        self.conclude_put(r, Sol { s, prems: ps }, news, put).map_err(Err)
    }

    #[allow(clippy::too_many_arguments)]
    fn pages_solve(&mut self, pg: &Pages, f: &Fired, steps: &[Step], b: &mut Vec<Option<Term>>, trail: &mut Vec<usize>, prems: &mut Vec<PremRef>, news: &mut Front) -> Result<(), Result<Back, Halt>> {
        let r = &f.r;
        let Some((st, rest)) = steps.split_first() else {
            return self.pages_leaf(pg, f, b, prems, news, None);
        };
        let i = st.at;
        let mark = trail.len();
        if let (true, Some(ship)) = (st.news && matches!(r.plan[i], BodyElem::Pos(_)), self.news_ship.clone()) {
            for &id in ship.get(&key(&self.h, f, i, st.mask, b)).map_or(&[][..], |v| &v[..]) {
                if meet(&self.h, &self.store, pg, f, i, id, b, trail) {
                    prems[i] = PremRef::Fact(id);
                    let done = self.pages_solve(pg, f, rest, b, trail, prems, news);
                    undo(b, trail, mark);
                    done?;
                }
            }
            return Ok(());
        }
        if st.route == SPREAD && self.news_here != Some(st.pos) && passes(&self.h, pg, f, st, b, &self.news_sieves, self.news_tag) {
            let d = self.dist.as_mut().unwrap();
            let (n, me) = (d.n, d.node);
            for to in (0..n).filter(|&j| j != me) {
                d.carry(to, f.id, st.ord, st.pos | HERE, b, self.news_tag, None, None);
            }
        }
        if let Some(to) = elsewhere(&self.h, pg, f, st, b, self.news_tag) {
            match fetched(pg, f, st, b) {
                Some(true) => {}
                _ => {
                    if passes(&self.h, pg, f, st, b, &self.news_sieves, self.news_tag) {
                        self.dist.as_mut().unwrap().carry(to, f.id, st.ord, st.pos, b, self.news_tag, None, None);
                    }
                    return Ok(());
                }
            }
        }
        if st.route == ORIGIN && self.news_tag.node == dist::MULTI {
            for t in news_dests(&self.h, pg, f, st, b, &self.news_pending) {
                if passes(&self.h, pg, f, st, b, &self.news_sieves, t) {
                    self.dist.as_mut().unwrap().carry(t.node, f.id, st.ord, st.pos, b, t, None, None);
                }
            }
            return Ok(());
        }
        match &r.plan[i] {
            BodyElem::Pos(l) if f.closure[i].is_some() => {
                let ci = f.closure[i].unwrap();
                let found = self.vmatch(ci, l, &f.subst(b));
                for (s2, pr) in found {
                    for (k, var) in f.vars.iter().enumerate() {
                        if b[k].is_none() {
                            let w = resolve(&mut self.h, Term::var(*var), &s2);
                            if self.h.is_ground(w) {
                                b[k] = Some(w);
                                trail.push(k);
                            }
                        }
                    }
                    prems[i] = pr;
                    let done = self.pages_solve(pg, f, rest, b, trail, prems, news);
                    undo(b, trail, mark);
                    done?;
                }
                Ok(())
            }
            BodyElem::Pos(l) => {
                let key = key(&self.h, f, i, st.mask, b);
                let (under, n) = pg.under_news(&self.store, l.rel, st, key, self.news_tag.round == pg.round);
                // (on several nodes a premise before the news reads only what is older than them where it is read on the
                // node that met them: a fact met there in their round meets the news itself; one only held there, and
                // every fact elsewhere, is read whole)
                let here = pg.part.as_ref().is_none_or(|p| p.node == self.news_tag.node);
                self.cost.read_rows += n as u64;
                let e = &mut self.pages_reads[i];
                (e.0, e.3) = (e.0 + n as u64, e.3 + 1);
                if n > e.1 {
                    e.1 = n;
                    e.2 = Some(f.subst(b));
                }
                for part in under {
                    for &id in part {
                        if (st.old && here && !pg.theirs(id) || st.news) && (pg.news_of[id as usize] == self.news_tag.round) != st.news || pg.edit && !self.store.alive(id) || st.mine && pg.theirs(id) {
                            continue;
                        }
                        if meet(&self.h, &self.store, pg, f, i, id, b, trail) {
                            self.pages_reads[i].4 += 1;
                            prems[i] = PremRef::Fact(id);
                            let done = self.pages_solve(pg, f, rest, b, trail, prems, news);
                            undo(b, trail, mark);
                            done?;
                        }
                    }
                }
                Ok(())
            }
            BodyElem::Neg(l) if f.closure[i].is_some() => {
                let ci = f.closure[i].unwrap();
                let held = !self.vmatch(ci, l, &f.subst(b)).is_empty();
                if brk!("vclosure_neg_inverted" => !held; held) {
                    return Ok(());
                }
                prems[i] = PremRef::Neg(0);
                self.pages_solve(pg, f, rest, b, trail, prems, news)
            }
            BodyElem::Neg(l) if st.news => {
                // (a fact an edit added or took out, met where the negation is written: a firing it blocks is
                // withdrawn, one it lets through is found)
                for &id in pg.neg_news.get(&l.rel).map_or(&[][..], |v| &v[..]) {
                    if meet(&self.h, &self.store, pg, f, i, id, b, trail) {
                        for &k in &f.alone[i] {
                            b[k] = None;
                        }
                        let done = if pg.withdraw || !held(&self.h, &self.store, pg, f, i, b, trail) {
                            prems[i] = PremRef::Neg(0);
                            self.pages_solve(pg, f, rest, b, trail, prems, news)
                        } else {
                            Ok(())
                        };
                        undo(b, trail, mark);
                        done?;
                    }
                }
                Ok(())
            }
            BodyElem::Neg(_) => {
                if held(&self.h, &self.store, pg, f, i, b, trail) {
                    return Ok(());
                }
                prems[i] = PremRef::Neg(0);
                self.pages_solve(pg, f, rest, b, trail, prems, news)
            }
            BodyElem::Bi { op, l, r: rr } => {
                let faults = self.fault_count;
                let s = f.subst(b);
                let s2s = self.eval_builtins(*op, *l, *rr, &s, Some(r.id)).map_err(Err)?;
                if self.fault_count > faults {
                    return Err(Ok(Back));
                }
                for s2 in s2s {
                    for (k, var) in f.vars.iter().enumerate() {
                        if b[k].is_none() {
                            let w = resolve(&mut self.h, Term::var(*var), &s2);
                            if self.h.is_ground(w) {
                                b[k] = Some(w);
                                trail.push(k);
                            }
                        }
                    }
                    prems[i] = PremRef::Bi(0);
                    let done = self.pages_solve(pg, f, rest, b, trail, prems, news);
                    undo(b, trail, mark);
                    done?;
                }
                Ok(())
            }
            BodyElem::Agg(ag) => {
                // (an aggregate reads relations closed below: it is solved over the store, as any pass solves it)
                let a = Sol { s: f.subst(b), prems: prems.clone() };
                let mut next = Vec::new();
                self.solve_agg(ag, &a, i, 0, Some(r.id), &mut next).map_err(Err)?;
                for sol in next {
                    for (k, var) in f.vars.iter().enumerate() {
                        if b[k].is_none() {
                            let w = resolve(&mut self.h, Term::var(*var), &sol.s);
                            if self.h.is_ground(w) {
                                b[k] = Some(w);
                                trail.push(k);
                            }
                        }
                    }
                    prems[i] = *sol.prems.last().unwrap();
                    let done = self.pages_solve(pg, f, rest, b, trail, prems, news);
                    undo(b, trail, mark);
                    done?;
                }
                Ok(())
            }
        }
    }
}

impl Eval {
    /// AN EDIT BY THE FIRINGS KEPT: the base facts `added` (put in) and `removed` (taken out) worked into an evaluated
    /// world, round by round, lowest first. What rests on a fact taken out may go; of it, what still has a firing on
    /// what stands stays, found over the firings the store keeps, so no rule fires again for it and a circle of facts
    /// that hold each other up goes once the firing under it went; the rest is taken out. A fact an edit put in, or
    /// that a rule now concludes, is news; it withdraws the firings its negation let through; one taken out for good
    /// lets through the firings its negation blocked. Whether the core works an edit of this
    /// world out, decided before the store is touched (an aggregate or a closure that `reach`, the relations the edit
    /// moves, does not hold is not in its way; a hole it reaches is, as the pages do not take one out):
    pub(super) fn pages_edits(&mut self, reach: &HashSet<Sym>) -> bool {
        let rules: Vec<Rc<ERule>> = self.rules.iter().filter(|r| r.safe).cloned().collect();
        !(self.pages_unfit(&rules).is_some()
            || self.vc.any
            || !self.store.virtuals.is_empty()
            || self.hole_cone().iter().any(|r| reach.contains(r))
            || self.clo.closures.iter().any(|c| reach.contains(&c.rel) || reach.contains(&c.edge))
            || rules.iter().any(|r| reach.contains(&r.clause.head.rel) && (r.has_agg || r.clause.head.temporal == Temporal::Next))
            || self.peel_levels(&[], &[]).is_err()
            || !self.ds.comps.is_empty())
    }

    /// `added` and `removed` worked in, as `pages_edits` said the core can.
    pub(super) fn pages_delta(&mut self, added: &[FactId], removed: &[FactId]) -> Result<AddDelta, String> {
        let rules: Vec<Rc<ERule>> = self.rules.iter().filter(|r| r.safe).cloned().collect();
        let mut by_round: std::collections::BTreeMap<u32, Vec<Rc<ERule>>> = Default::default();
        for r in &rules {
            by_round.entry(self.round_of.get(&self.books.head(&r.clause.head)).copied().unwrap_or(0)).or_default().push(r.clone());
        }
        let index: FxMap<u32, usize> = by_round.keys().enumerate().map(|(i, k)| (*k, i)).collect();
        let comps: Vec<Vec<Rc<ERule>>> = by_round.into_values().collect();
        let n = comps.len();
        let blind = self.prov.no_witness && !self.lat.has_cells();
        if !blind && !self.store.has_citers() {
            self.store.index_citers();
        }
        let round = |e: &Eval, id: FactId| {
            let r = e.store.rec(id);
            e.round_of.get(&e.books.fact(r.rel, r.persp)).and_then(|k| index.get(k)).copied().unwrap_or(0)
        };
        let (mut pg, fired) = self.pages_build(&comps).map_err(|h| crate::describe(&h))?;
        let xs: Vec<usize> = (0..pg.ix.len()).collect();
        pg.open_all(&self.store, self.par.threads, &xs);
        pg.edit = true;
        // (what was taken out is met where a negation reads it, so it is filed though dead; where no witness is kept,
        // where any rule reads it, to find by the rules what rested on it)
        for &x in removed {
            let rel = self.store.rec(x).rel;
            if blind || pg.masks.contains_key(&rel) || pg.all.contains_key(&rel) {
                pg.file(&self.h, &self.store, 1, &[x], &[false]);
            }
        }
        let mut sc = Scratch::default();
        let mut d = AddDelta { facts: added.len(), ..AddDelta::default() };
        // what came and what went for good, below the round at hand; the facts of each round that lost a firing
        let mut came: Vec<FactId> = added.to_vec();
        let mut went: Vec<FactId> = removed.to_vec();
        let mut lost: Vec<FxSet<FactId>> = vec![FxSet::default(); n];
        for y in self.edit_citers(&mut pg, &fired, removed, &mut sc)? {
            lost[round(self, y)].insert(y);
        }
        let mut gone: FxSet<FactId> = FxSet::default();
        for j in 0..n {
            let by_rel = |e: &Eval, ids: &[FactId]| {
                let mut m: FxMap<Sym, Vec<FactId>> = FxMap::default();
                for &id in ids {
                    m.entry(e.store.rec(id).rel).or_default().push(id);
                }
                m
            };
            // THE FIRINGS THAT NO LONGER HOLD: one citing a fact dead, and one a fact come blocks under a negation
            let mut cand: Vec<FactId> = std::mem::take(&mut lost[j]).into_iter().collect();
            cand.sort_unstable();
            // (each firing taken out, for the row of `derived_by` that goes with the last of its rule)
            let mut unfired: Vec<(FactId, Sym, u32)> = Vec::new();
            for &y in cand.iter().filter(|_| !blind) {
                for (rule, tick, prems) in self.store.firings(y) {
                    if prems.iter().any(|p| matches!(p.kind(), Prem::Fact(g) if !self.store.alive(g))) && self.store.remove_firing(y, rule, &prems) {
                        unfired.push((y, rule, tick));
                    }
                }
            }
            // (what stands is read whole beside the negation's news: older than this round)
            pg.round += 1;
            pg.neg_news = by_rel(self, &came);
            pg.withdraw = true;
            for f in &fired[j] {
                for (i, _) in &f.from {
                    if matches!(&f.r.plan[*i], BodyElem::Neg(l) if pg.neg_news.contains_key(&l.rel)) {
                        d.negated += 1;
                        if let Err(e) = self.pages_fire(&pg, f, Some(*i), None, &mut sc, &mut Front::default(), None) {
                            return Err(self.pages_delta_failed(e));
                        }
                    }
                }
            }
            pg.withdraw = false;
            for (y, rule, prems) in std::mem::take(&mut *pg.withdrawn.borrow_mut()) {
                let tick = self.store.firings(y).into_iter().find(|(r, _, ps)| *r == rule && *ps == prems).map(|f| f.1);
                if blind || self.store.remove_firing(y, rule, &prems) {
                    unfired.extend(tick.map(|t| (y, rule, t)));
                    cand.push(y);
                }
            }
            // THE FACTS THAT MAY GO: each that lost a firing and what rests on it, in this round; a fact of a round
            // above is looked at there
            let mut wave: Vec<FactId> = Vec::new();
            cand.sort_unstable();
            cand.dedup();
            for y in cand {
                if self.store.alive(y) && !self.store.rec(y).base() && gone.insert(y) {
                    wave.push(y);
                }
            }
            let mut went_here: Vec<FactId> = Vec::new();
            while !wave.is_empty() {
                went_here.extend(&wave);
                for y in self.edit_citers(&mut pg, &fired, &std::mem::take(&mut wave), &mut sc)? {
                    if round(self, y) != j {
                        lost[round(self, y)].insert(y);
                    } else if !self.store.rec(y).base() && gone.insert(y) {
                        wave.push(y);
                    }
                }
            }
            // WHAT HAS A FIRING ON WHAT STANDS STAYS, by the firings the store keeps (no rule fired again): a firing waits
            // for each premise that may go, and its fact stays when none is left to wait for; a circle of facts that
            // hold each other up waits for ever
            let mut waits: FxMap<FactId, Vec<(FactId, usize)>> = FxMap::default();
            let mut open: Vec<usize> = Vec::new();
            let mut back: Vec<FactId> = Vec::new();
            for &y in &went_here {
                let mut free = false;
                for (_, _, ps) in if blind { self.firings_again(y) } else { self.store.firings(y) } {
                    let k = open.len();
                    let mut n = 0;
                    for p in &ps {
                        if let Prem::Fact(g) = p.kind() {
                            if gone.contains(&g) {
                                n += 1;
                                waits.entry(g).or_default().push((y, k));
                            }
                        }
                    }
                    open.push(n);
                    free |= n == 0;
                }
                if free {
                    back.push(y);
                }
            }
            let mut i = 0;
            while i < back.len() {
                let g = back[i];
                i += 1;
                if !gone.remove(&g) {
                    continue;
                }
                for (y, k) in waits.remove(&g).unwrap_or_default() {
                    open[k] -= 1;
                    if open[k] == 0 && gone.contains(&y) {
                        back.push(y);
                    }
                }
            }
            // the rest is taken out, and the firings that cite it
            let out: Vec<FactId> = went_here.iter().copied().filter(|x| gone.contains(x)).collect();
            for &x in out.iter().filter(|_| !blind) {
                for y in self.store.citers_one(x) {
                    if self.store.alive(y) && !gone.contains(&y) && round(self, y) == j {
                        for (rule, tick, prems) in self.store.firings(y) {
                            if prems.contains(&PremRef::Fact(x)) && self.store.remove_firing(y, rule, &prems) {
                                unfired.push((y, rule, tick));
                            }
                        }
                    }
                }
            }
            for x in &out {
                gone.remove(x);
            }
            d.rederived += went_here.len() - out.len();
            let mut news = Front::default();
            d.overdeleted += went_here.len();
            for &x in out.iter().filter(|_| !blind) {
                unfired.extend(self.store.firings(x).into_iter().map(|(r, t, _)| (x, r, t)));
            }
            self.store.remove_many(&out);
            self.retire_rows(&unfired);
            // THE NEWS OF THE ROUND: what came below and what came back here, met at each premise that reads it; and
            // what went for good below, met where a negation is written
            for &x in &came {
                if self.store.alive(x) {
                    news.note(self.store.rec(x).rel, x);
                }
            }
            // (what a negation lets through comes as what rules make here: news to the rounds above)
            let before: super::IdSet = news.keys.clone();
            pg.made.clear();
            pg.round += 1;
            pg.neg_news = by_rel(self, &went);
            for f in &fired[j] {
                for (i, _) in &f.from {
                    if matches!(&f.r.plan[*i], BodyElem::Neg(l) if pg.neg_news.contains_key(&l.rel)) {
                        d.negated += 1;
                        if let Err(e) = self.pages_fire(&pg, f, Some(*i), None, &mut sc, &mut news, None) {
                            return Err(self.pages_delta_failed(e));
                        }
                    }
                }
            }
            if let Err(e) = self.pages_news(&mut pg, &fired[j..=j], &mut sc, news, 0) {
                return Err(self.pages_delta_failed(e));
            }
            let out_set: FxSet<FactId> = out.iter().copied().collect();
            came.extend(pg.made.iter().copied().filter(|id| !before.contains(id) && !out_set.contains(id)));
            went.extend(out.into_iter().filter(|x| !self.store.alive(*x)));
        }
        if !self.lat.pass.plain_pending.is_empty() || !self.lat.pass.plain_undecided.is_empty() || !self.lat.carry.undecided.is_empty() {
            self.store.dirty = true;
            return Err("an edit met a fault or an unknown".into());
        }
        Ok(d)
    }

    /// The facts standing that a firing citing one of `xs` concludes: by the witnesses, or where none is kept, by
    /// firing every rule again from them as news, finding the instances and concluding none.
    fn edit_citers(&mut self, pg: &mut Pages, fired: &[Vec<Fired>], xs: &[FactId], sc: &mut Scratch) -> Result<Vec<FactId>, String> {
        let mut ys: Vec<FactId> = if !self.prov.no_witness || self.lat.has_cells() {
            xs.iter().flat_map(|&x| self.store.citers_one(x)).collect()
        } else if brk!("sealed_edit_blind" => true; false) {
            Vec::new()
        } else {
            pg.round += 1;
            pg.file(&self.h, &self.store, 1, xs, &[]);
            let mut news: FxMap<Sym, Vec<FactId>> = FxMap::default();
            for &x in xs {
                news.entry(self.store.rec(x).rel).or_default().push(x);
            }
            for v in news.values_mut() {
                v.sort_unstable();
                v.dedup();
            }
            pg.news = news;
            pg.news_by.clear();
            pg.news_keys.clear();
            for f in fired.iter().flatten() {
                for st in f.from.iter().chain(&f.ahead).flat_map(|(_, o)| o).filter(|st| st.news && st.mask != 0) {
                    if let Some(l) = f.r.plan[st.at].lit().filter(|l| pg.news.contains_key(&l.rel)) {
                        pg.news_by.entry((l.rel, st.mask)).or_default();
                    }
                }
            }
            // (what rested on them is read as it stood: a fact taken out is read beside them)
            (pg.withdraw, pg.edit) = (true, false);
            let mut done = Ok(());
            'fire: for f in fired.iter().flatten() {
                for (i, _) in &f.from {
                    if matches!(&f.r.plan[*i], BodyElem::Pos(l) if pg.news.contains_key(&l.rel)) {
                        done = self.pages_fire(pg, f, Some(*i), None, sc, &mut Front::default(), None);
                        if done.is_err() {
                            break 'fire;
                        }
                    }
                }
            }
            (pg.withdraw, pg.edit) = (false, true);
            pg.news.clear();
            if let Err(e) = done {
                return Err(self.pages_delta_failed(e));
            }
            std::mem::take(&mut *pg.withdrawn.borrow_mut()).into_iter().map(|w| w.0).collect()
        };
        ys.sort_unstable();
        ys.dedup();
        ys.retain(|&y| self.store.alive(y));
        Ok(ys)
    }

    /// The rows of `derived_by` of the firings taken out whose fact went or kept no firing of their rule.
    fn retire_rows(&mut self, unfired: &[(FactId, Sym, u32)]) {
        if self.prov.no_provenance {
            return;
        }
        let mut rows = Vec::new();
        for &(y, rule, tick) in unfired {
            if self.store.alive(y) && self.store.fired_by(y, rule) {
                continue;
            }
            let rec = self.store.rec(y);
            let (rel, persp) = (rec.rel, rec.persp);
            let args = self.store.args(y).to_vec();
            let ft = fact_term(&mut self.h, &self.v, rel, persp, &args);
            rows.extend(self.store.get(self.v.derived_by, self.v.kernel_persp, &[ft, Term::atom(rule), Term::int(tick as i64)]).filter(|r| self.store.alive(*r)));
        }
        self.store.remove_many(&rows);
    }

    fn pages_delta_failed(&mut self, e: Result<Back, Halt>) -> String {
        self.store.dirty = true;
        match e {
            Ok(Back) => "an edit met a part of the language the pages do not evaluate yet".into(),
            Err(h) => format!("the edit stopped at {}, and the world is evaluated again", crate::describe(&h)),
        }
    }
}

#[derive(Default)]
struct Scratch {
    b: Vec<Option<Term>>,
    trail: Vec<usize>,
    prems: Vec<PremRef>,
}

/// Whether fact `id` meets premise `i` of `f` under the slots `b`, binding the slots it fills (noted on `trail`).
fn meet(h: &Heap, store: &Store, pg: &Pages, f: &Fired, i: usize, id: FactId, b: &mut [Option<Term>], trail: &mut Vec<usize>) -> bool {
    let mark = trail.len();
    let pats = &f.pats[i];
    let persp = store.rec(id).persp;
    if f.open_book[i] && !pg.kernel.is_empty() && pg.kernel.contains(&persp) {
        return false;
    }
    let args = store.args(id);
    let ok = pats.len() == args.len() + 1
        && std::iter::once(Term::atom(persp)).chain(args.iter().copied()).zip(pats).all(|(v, p)| match *p {
            Pat::Val(c) => c == v,
            Pat::Slot(k) => match b[k] {
                Some(x) => x == v,
                None => {
                    b[k] = Some(v);
                    trail.push(k);
                    true
                }
            },
            Pat::Open(t) => match_open(h, t, v, &f.vars, b, trail),
        });
    if !ok {
        undo(b, trail, mark);
    }
    ok
}

/// The key premise `i` of `f` is asked by under `b`, by the arguments `mask` names bound.
fn key(h: &Heap, f: &Fired, i: usize, mask: u64, b: &[Option<Term>]) -> u64 {
    let mut key = KeyHash::default();
    for (j, p) in f.pats[i].iter().enumerate() {
        if mask >> j & 1 != 0 {
            key.add(match *p {
                Pat::Val(c) => c,
                Pat::Slot(k) => b[k].unwrap(),
                Pat::Open(t) => build_open(h, t, &f.vars, b).unwrap_or(Term::var(Sym::MAX)),
            });
        }
    }
    key.0
}

/// Whether a fact stands that negation `i` of `f` meets under `b`.
fn held(h: &Heap, store: &Store, pg: &Pages, f: &Fired, i: usize, b: &mut [Option<Term>], trail: &mut Vec<usize>) -> bool {
    let mark = trail.len();
    let mut mask = 0u64;
    for (j, p) in f.pats[i].iter().enumerate() {
        let bound = match *p {
            Pat::Val(_) => true,
            Pat::Slot(k) => b[k].is_some(),
            Pat::Open(t) => {
                let mut vs = Vec::new();
                term_vars(h, t, &mut vs);
                vs.iter().all(|v| b[f.vars.iter().position(|x| x == v).unwrap()].is_some())
            }
        };
        mask |= (bound as u64) << j;
    }
    let BodyElem::Neg(l) = &f.r.plan[i] else { unreachable!() };
    let ix = pg.ix_of.get(&(l.rel, mask)).copied().filter(|&x| pg.open[x]).unwrap_or(usize::MAX);
    let key = if ix == usize::MAX { 0 } else { key(h, f, i, mask, b) };
    for &id in pg.under(l.rel, ix, key, false).flatten() {
        if pg.edit && !store.alive(id) {
            continue;
        }
        if meet(h, store, pg, f, i, id, b, trail) {
            undo(b, trail, mark);
            return true;
        }
    }
    false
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
    /// Instance `k`'s slots (`v` an instance) and premises (`p`).
    fn at(&self, k: usize, v: usize, p: usize) -> (&[Option<Term>], &[PremRef]) {
        let (k0, s, ps) = &self.parts[self.parts.partition_point(|x| x.0 <= k) - 1];
        let i = k - k0;
        (&s[i * v..(i + 1) * v], &ps[i * p..(i + 1) * p])
    }

    /// The pieces of one firing, solved apart, joined in their order: what the firing solved whole finds, its
    /// instances left where each piece put them (`at`).
    fn join(xs: Vec<Found>) -> Found {
        let mut xs = xs.into_iter();
        let mut a = xs.next().unwrap();
        let first = Found { n: std::mem::take(&mut a.n), slots: std::mem::take(&mut a.slots), prems: std::mem::take(&mut a.prems), ..Found::default() };
        xs.fold(a.and(first), Found::and)
    }

    fn and(mut self, mut o: Found) -> Found {
        if o.n > 0 {
            self.parts.push((self.n, std::mem::take(&mut o.slots), std::mem::take(&mut o.prems)));
        }
        self.n += o.n;
        self.read += o.read;
        self.vread += o.vread;
        self.full |= o.full;
        if self.reads.len() < o.reads.len() {
            self.reads.resize(o.reads.len(), (0, 0, None, 0, 0));
        }
        for (e, x) in self.reads.iter_mut().zip(o.reads) {
            (e.0, e.3, e.4) = (e.0 + x.0, e.3 + x.3, e.4 + x.4);
            if x.1 > e.1 {
                (e.1, e.2) = (x.1, x.2);
            }
        }
        self
    }
}

/// Whether `f` is solved without writing: no aggregate, a builtin `=` or `!=` over variables and values or an integer
/// compared or summed, and a closure read by variables and values.
fn pure(h: &Heap, v: &Vocab, f: &Fired) -> bool {
    let plain = |t: &Term| matches!(t.kind(), TermK::Var(_)) || h.is_ground(*t);
    f.r.plan.iter().enumerate().all(|(i, b)| match b {
            BodyElem::Pos(l) | BodyElem::Neg(l) => f.closure[i].is_none() || std::iter::once(&l.persp).chain(&l.args).all(plain),
            BodyElem::Bi { op, l, r } if *op == v.op_eq || *op == v.op_ne => [*l, *r].iter().all(|t| matches!(t.kind(), TermK::Var(_)) || h.is_ground(*t)),
            // (an integer compared, or made by + - * min max: solved on the threads; where a value is no integer or a sum
            // leaves the range, the firing is made on the main thread, which says the fault)
            BodyElem::Bi { op, l, r } if !cfg!(feature = "breaks") && compares(v, *op) => [*l, *r].iter().all(|t| matches!(t.kind(), TermK::Var(_) | TermK::Int(_))),
            BodyElem::Bi { op, l, r } if !cfg!(feature = "breaks") && *op == v.op_is => matches!(l.kind(), TermK::Var(_) | TermK::Int(_)) && sum(h, *r),
            BodyElem::Bi { .. } | BodyElem::Agg(_) => false,
        })
}

fn compares(v: &Vocab, op: Sym) -> bool {
    op == v.op_lt || op == v.op_le || op == v.op_gt || op == v.op_ge
}

/// Whether `t` is an integer sum of variables and integers (`+ - * min max`).
fn sum(h: &Heap, t: Term) -> bool {
    match t.kind() {
        TermK::Var(_) | TermK::Int(_) => true,
        TermK::Func(i) => h.fargs(i).len() == 2 && matches!(h.name(h.fname(i)), "+" | "-" | "*" | "min" | "max") && h.fargs(i).iter().all(|a| sum(h, *a)),
        _ => false,
    }
}

/// The value of the sum `t` (`sum`) under `b`; None where a value is no integer or one leaves the term range.
fn sum_of(h: &Heap, f: &Fired, t: Term, b: &[Option<Term>]) -> Option<i64> {
    match t.kind() {
        TermK::Func(i) => {
            let (x, y) = (sum_of(h, f, h.fargs(i)[0], b)?, sum_of(h, f, h.fargs(i)[1], b)?);
            let v = match h.name(h.fname(i)) {
                "+" => x.checked_add(y),
                "-" => x.checked_sub(y),
                "*" => x.checked_mul(y),
                "min" => Some(x.min(y)),
                _ => Some(x.max(y)),
            };
            Term::try_int(v?)?.as_int()
        }
        _ => side(f, t, b)?.as_int(),
    }
}

/// ON SEVERAL NODES: where each step of `f` reads, by where its relation is held (`Pages::part`); the whole order,
/// where it begins at a premise read from the pages, begins at the facts this node meets.
fn place(f: &mut Fired, p: &dist::Part) {
    let r = f.r.clone();
    // (a closure held in parts begins on every node over its trees here)
    let local = |i: usize| f.closure[i].is_none() || r.plan[i].lit().is_some_and(|l| !p.whole(l.rel));
    let local: Vec<bool> = (0..r.plan.len()).map(local).collect();
    if let Some(st) = f.whole.first_mut().filter(|st| matches!(r.plan[st.at], BodyElem::Pos(_)) && local[st.at]) {
        st.mine = true;
    }
    let closure = f.closure.clone();
    for (code, rel, by) in f.routed() {
        let st = f.step_mut(code);
        let spread = matches!(r.plan[st.at], BodyElem::Pos(_)) && closure[st.at].is_none() && !p.whole(rel);
        st.route = match by.filter(|_| !p.whole(rel)) {
            _ if st.news => ORIGIN,
            Some(j) if spread && !p.held_by(rel, j) => SPREAD,
            None if spread => SPREAD,
            by => by.unwrap_or(NO_ROUTE),
        };
    }
    for (_, o) in &mut f.from {
        if let Some(st) = o.first_mut().filter(|st| !st.news && matches!(r.plan[st.at], BodyElem::Pos(_)) && local[st.at]) {
            st.mine = true;
        }
    }
}

/// ON SEVERAL NODES: the node that holds what step `st` reads under `b`, where that is another.
fn elsewhere(h: &Heap, pg: &Pages, f: &Fired, st: &Step, b: &[Option<Term>], tag: dist::Tag) -> Option<u32> {
    if st.route == NO_ROUTE || st.route == SPREAD {
        return None;
    }
    let p = pg.part.as_ref()?;
    if st.route == ORIGIN {
        return (tag.node != p.node && tag.node != dist::MULTI).then_some(tag.node);
    }
    if let BodyElem::Agg(a) = &f.r.plan[st.at] {
        let TermK::Var(v) = a.body[0].lit()?.args[st.route as usize - 1].kind() else { return None };
        let o = p.owner(h, b[f.vars.iter().position(|x| *x == v)?]?);
        return (o != p.node).then_some(o);
    }
    let t = match f.pats[st.at][st.route as usize] {
        Pat::Slot(k) => b[k]?,
        Pat::Val(c) => c,
        Pat::Open(_) => return None,
    };
    let o = p.owner(h, t);
    (o != p.node).then_some(o)
}


/// ON SEVERAL NODES: the page step `st` reads under `b` where another node holds it and a page of it can be asked
/// for: its relation, the place of the value that says where it is held, and the value. A closure's rows or an
/// aggregate's are read where they are held.
fn fetch_page(f: &Fired, st: &Step, b: &[Option<Term>]) -> Option<(Sym, u8, Term)> {
    if st.news || st.route == ORIGIN || st.route == NO_ROUTE || st.route == SPREAD || f.closure[st.at].is_some() {
        return None;
    }
    let l = match &f.r.plan[st.at] {
        BodyElem::Pos(l) | BodyElem::Neg(l) => l,
        _ => return None,
    };
    let v = match f.pats[st.at][st.route as usize] {
        Pat::Slot(k) => b[k]?,
        Pat::Val(c) => c,
        Pat::Open(_) => return None,
    };
    Some((l.rel, st.route, v))
}

/// Whether the page step `st` reads under `b`, held elsewhere, is held here too; none where it is not to be asked for.
fn fetched(pg: &Pages, f: &Fired, st: &Step, b: &[Option<Term>]) -> Option<bool> {
    let (rel, at, v) = fetch_page(f, st, b)?;
    Some(pg.cached.contains(&dist::page_key(rel, at, v)))
}

/// ON SEVERAL NODES: for a firing begun once for several nodes that met news, those of them whose news the news step
/// `st` may read under `b`: the node its key falls to, where the key is bound, else all.
fn news_dests(h: &Heap, pg: &Pages, f: &Fired, st: &Step, b: &[Option<Term>], pending: &[dist::Tag]) -> Vec<dist::Tag> {
    let p = pg.part.as_ref().unwrap();
    let rel = f.r.plan[st.at].lit().unwrap().rel;
    let j = p.routes.get(&rel).and_then(|r| r.pos.first().copied()).unwrap_or(1) as usize;
    let k = (st.mask >> j & 1 != 0).then(|| f.pats[st.at].get(j)).flatten().and_then(|x| match *x {
        Pat::Slot(s) => b[s],
        Pat::Val(c) => Some(c),
        Pat::Open(_) => None,
    });
    match k {
        Some(t) => {
            let o = p.owner(h, t);
            pending.iter().copied().filter(|x| x.node == o).collect()
        }
        None => pending.to_vec(),
    }
}

/// The nodes and rounds of firings sent to begin here, where they are more than one (begun once for all).
fn begun(cs: &[dist::Carry]) -> Option<Vec<dist::Tag>> {
    let mut v: Vec<dist::Tag> = cs.iter().map(|c| c.tag).collect();
    v.dedup();
    (cs[0].pos == 0 && cs[0].ord != WHOLE && v.len() > 1).then_some(v)
}

/// The news a firing begun here for another node's news reads here, where they came with it, by the key its news
/// step asks them by.
type Ship = std::sync::Arc<FxMap<u64, Vec<FactId>>>;

fn shipped(store: &Store, f: &Fired, cs: &[dist::Carry]) -> Option<Ship> {
    let ids = cs[0].news.as_ref()?;
    let mask = f.order(cs[0].ord).iter().find(|st| st.news)?.mask;
    let mut by: FxMap<u64, Vec<FactId>> = FxMap::default();
    for &id in ids {
        by.entry(Pages::key_of(store.rec(id).persp, store.args(id), mask)).or_default().push(id);
    }
    Some(std::sync::Arc::new(by))
}

/// The keys of the news a firing begun here reads at the nodes that met them, by their tags.
pub(super) type Sieves = Vec<(dist::Tag, dist::Sieve)>;

fn sieves(cs: &[dist::Carry]) -> Sieves {
    let mut v: Sieves = cs.iter().filter_map(|c| Some((c.tag, c.sieve.clone()?))).collect();
    v.dedup_by_key(|x| x.0);
    v
}

/// Whether the news step `st` of `f` may meet news under `b` at the node and round of `t`: its key is among the keys of
/// those news, where they came with the firing.
fn passes(h: &Heap, pg: &Pages, f: &Fired, st: &Step, b: &[Option<Term>], sv: &Sieves, t: dist::Tag) -> bool {
    let Some(x) = sv.iter().find(|x| x.0 == t).filter(|_| st.route == ORIGIN) else { return true };
    let ts = f.pats[st.at].iter().enumerate().filter(|(j, _)| st.mask >> j & 1 != 0).map(|(_, p)| match *p {
        Pat::Val(c) => c,
        Pat::Slot(k) => b[k].unwrap(),
        Pat::Open(t) => build_open(h, t, &f.vars, b).unwrap_or(Term::var(Sym::MAX)),
    });
    x.1.binary_search(&pg.part.as_ref().unwrap().key(h, ts)).is_ok()
}

fn tasks_rule<'a>(t: &Task<'a>) -> &'a Fired {
    match *t {
        Task::Fire(f, _) | Task::Carry(f, _) => f,
    }
}

/// Whether `f` reads a relation that must be whole when it fires: a negation, an aggregate, a closure.
fn asks_whole(vc: &VClosureState, f: &Fired) -> bool {
    vc.readers.contains_key(&f.r.id) || f.closure.iter().any(Option::is_some) || f.r.plan.iter().any(|b| matches!(b, BodyElem::Neg(_) | BodyElem::Agg(_)))
}

/// A side of a pure builtin under the slots.
fn side(f: &Fired, t: Term, b: &[Option<Term>]) -> Option<Term> {
    match t.kind() {
        TermK::Var(x) => b[f.vars.iter().position(|y| *y == x).unwrap()],
        _ => Some(t),
    }
}

/// What a firing solved on the threads reads beside the store: the vocabulary, and the trees of the closures by
/// their number as the round began.
struct Ro<'a> {
    v: &'a Vocab,
    trees: Vec<&'a [(Sym, Rc<crate::forest::Forest>)]>,
}

/// The rows of closure `ci` that `l` meets under `b`, each with the slots it binds (`VClosureState::vmatch`, read
/// only, from the trees as the round began).
fn closure_rows(h: &Heap, v: &Ro, store: &Store, f: &Fired, ci: usize, l: &Lit, b: &[Option<Term>], out: &mut Found) -> Vec<(Sym, Term, Term)> {
    if l.args.len() != 2 || (l.temporal == Temporal::Init && store.tick != 0) {
        return Vec::new();
    }
    let persp = side(f, l.persp, b).and_then(|t| t.as_atom());
    let mut rows = super::vclosure::rows_in(v.trees.get(ci).copied().unwrap_or(&[]), persp, side(f, l.args[0], b), side(f, l.args[1], b));
    if persp.is_none() {
        rows.retain(|r| !is_kernel_ledger(h, r.0));
    }
    out.vread += rows.len() as u64;
    // (the rows in the order a stored closure's are read: by key, unless a firing's order is unobservable)
    if !store.unordered {
        let rel = l.rel;
        let mut keyed: Vec<(String, (Sym, Term, Term))> = rows.into_iter().map(|r| (fact_key(h, rel, r.0, &[r.1, r.2]), r)).collect();
        keyed.sort_by(|p, q| cmp_js(&p.0, &q.0));
        rows = keyed.into_iter().map(|x| x.1).collect();
    }
    rows
}

/// The slots a row of a closure binds where `l` holds variables: false where a value bound already differs.
fn bind_row(f: &Fired, l: &Lit, (book, x, y): (Sym, Term, Term), b: &mut [Option<Term>], trail: &mut Vec<usize>) -> bool {
    [(l.persp, Term::atom(book)), (l.args[0], x), (l.args[1], y)].into_iter().all(|(t, val)| match t.kind() {
        TermK::Var(x) => {
            let k = f.vars.iter().position(|y| *y == x).unwrap();
            match b[k] {
                Some(w) => w == val,
                None => {
                    b[k] = Some(val);
                    trail.push(k);
                    true
                }
            }
        }
        _ => t == val,
    })
}

/// `pages_solve` over a pure rule, read only: the instances found go to `out`, to be concluded in their order.
#[allow(clippy::too_many_arguments)]
fn solve_ro(h: &Heap, v: &Ro, store: &Store, pg: &Pages, f: &Fired, steps: &[Step], b: &mut Vec<Option<Term>>, trail: &mut Vec<usize>, prems: &mut Vec<PremRef>, out: &mut Found) {
    let r = &f.r;
    if out.full {
        return;
    }
    let Some((st, rest)) = steps.split_first() else {
        out.n += 1;
        out.slots.extend_from_slice(b);
        out.prems.extend_from_slice(prems);
        out.full = out.n & 0xfff == 0 && crate::engine::MEMORY_FULL.load(std::sync::atomic::Ordering::Relaxed);
        return;
    };
    let i = st.at;
    let mark = trail.len();
    if let (true, Some(ship)) = (st.news && matches!(r.plan[i], BodyElem::Pos(_)), out.ship.clone()) {
        for &id in ship.get(&key(h, f, i, st.mask, b)).map_or(&[][..], |v| &v[..]) {
            if meet(h, store, pg, f, i, id, b, trail) {
                prems[i] = PremRef::Fact(id);
                solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
                undo(b, trail, mark);
            }
        }
        return;
    }
    if st.route == SPREAD && out.here != Some(st.pos) && passes(h, pg, f, st, b, &out.sieves, out.tag) {
        let p = pg.part.as_ref().unwrap();
        for to in (0..p.n).filter(|&j| j != p.node) {
            out.carries.push((to, st.ord, st.pos | HERE, out.tag));
            out.cslots.extend_from_slice(b);
        }
    }
    if let Some(to) = elsewhere(h, pg, f, st, b, out.tag) {
        match fetched(pg, f, st, b) {
            Some(true) => {}
            _ => {
                if passes(h, pg, f, st, b, &out.sieves, out.tag) {
                    out.carries.push((to, st.ord, st.pos, out.tag));
                    out.cslots.extend_from_slice(b);
                }
                return;
            }
        }
    }
    if st.route == ORIGIN && out.tag.node == dist::MULTI {
        for t in news_dests(h, pg, f, st, b, &out.pending) {
            if passes(h, pg, f, st, b, &out.sieves, t) {
                out.carries.push((t.node, st.ord, st.pos, t));
                out.cslots.extend_from_slice(b);
            }
        }
        return;
    }
    match &r.plan[i] {
        BodyElem::Pos(l) if f.closure[i].is_some() => {
            for row in closure_rows(h, v, store, f, f.closure[i].unwrap(), l, b, out) {
                if bind_row(f, l, row, b, trail) {
                    prems[i] = PremRef::VRow(0);
                    solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
                }
                undo(b, trail, mark);
            }
        }
        BodyElem::Neg(l) if f.closure[i].is_some() => {
            let held = closure_rows(h, v, store, f, f.closure[i].unwrap(), l, b, out).into_iter().any(|row| {
                let ok = bind_row(f, l, row, b, trail);
                undo(b, trail, mark);
                ok
            });
            if brk!("vclosure_neg_inverted" => held; !held) {
                prems[i] = PremRef::Neg(0);
                solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
            }
        }
        BodyElem::Pos(l) => {
            let k = key(h, f, i, st.mask, b);
            let (under, n) = pg.under_news(store, l.rel, st, k, out.tag.round == pg.round);
            let here = pg.part.as_ref().is_none_or(|p| p.node == out.tag.node);
            out.read += n as u64;
            if out.reads.len() < r.plan.len() {
                out.reads.resize(r.plan.len(), (0, 0, None, 0, 0));
            }
            let e = &mut out.reads[i];
            (e.0, e.3) = (e.0 + n as u64, e.3 + 1);
            if n > e.1 {
                (e.1, e.2) = (n, Some(b.to_vec()));
            }
            let (lo, hi) = out.range.take().unwrap_or((0, usize::MAX));
            let mut at = 0usize;
            'parts: for part in under {
                if at + part.len() <= lo {
                    at += part.len();
                    continue;
                }
                if at >= hi {
                    break;
                }
                let skip = lo.saturating_sub(at);
                let part = &part[skip..part.len().min(hi - at)];
                at += skip + part.len();
                for &id in part {
                    if (st.old && here && !pg.theirs(id) || st.news) && (pg.news_of[id as usize] == out.tag.round) != st.news {
                        continue;
                    }
                    if pg.edit && !store.alive(id) || st.mine && pg.theirs(id) {
                        continue;
                    }
                    if meet(h, store, pg, f, i, id, b, trail) {
                        out.reads[i].4 += 1;
                        prems[i] = PremRef::Fact(id);
                        solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
                        undo(b, trail, mark);
                    }
                    if out.full {
                        break 'parts;
                    }
                }
            }
        }
        BodyElem::Neg(l) if st.news => {
            for &id in pg.neg_news.get(&l.rel).map_or(&[][..], |v| &v[..]) {
                if meet(h, store, pg, f, i, id, b, trail) {
                    for &k in &f.alone[i] {
                        b[k] = None;
                    }
                    if pg.withdraw || !held(h, store, pg, f, i, b, trail) {
                        prems[i] = PremRef::Neg(0);
                        solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
                    }
                    undo(b, trail, mark);
                }
            }
        }
        BodyElem::Neg(_) => {
            if !held(h, store, pg, f, i, b, trail) {
                prems[i] = PremRef::Neg(0);
                solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
            }
        }
        BodyElem::Bi { op, l, r } if compares(v.v, *op) => {
            let (Some(x), Some(y)) = (side(f, *l, b).and_then(|t| t.as_int()), side(f, *r, b).and_then(|t| t.as_int())) else {
                out.full = true;
                return;
            };
            let vo = v.v;
            if *op == vo.op_lt && x < y || *op == vo.op_le && x <= y || *op == vo.op_gt && x > y || *op == vo.op_ge && x >= y {
                prems[i] = PremRef::Bi(0);
                solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
            }
        }
        BodyElem::Bi { op, l, r } if *op == v.v.op_is => {
            let Some(t) = sum_of(h, f, *r, b).and_then(Term::try_int) else {
                out.full = true;
                return;
            };
            let go = match (side(f, *l, b), l.kind()) {
                (Some(x), _) => x == t,
                (None, TermK::Var(a)) => {
                    let k = f.vars.iter().position(|z| *z == a).unwrap();
                    b[k] = Some(t);
                    trail.push(k);
                    true
                }
                _ => false,
            };
            if go {
                prems[i] = PremRef::Bi(0);
                solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
            }
            undo(b, trail, mark);
        }
        BodyElem::Bi { op, l, r } => {
            let (x, y) = (side(f, *l, b), side(f, *r, b));
            let go = if *op == v.v.op_ne {
                x.is_some() && y.is_some() && x != y
            } else {
                match (x, y, l.kind(), r.kind()) {
                    (Some(x), Some(y), _, _) => x == y,
                    (None, Some(y), TermK::Var(a), _) | (Some(y), None, _, TermK::Var(a)) => {
                        let k = f.vars.iter().position(|z| *z == a).unwrap();
                        b[k] = Some(y);
                        trail.push(k);
                        true
                    }
                    _ => true,
                }
            };
            if go {
                prems[i] = PremRef::Bi(0);
                solve_ro(h, v, store, pg, f, rest, b, trail, prems, out);
            }
            undo(b, trail, mark);
        }
        BodyElem::Agg(_) => unreachable!(),
    }
}

fn undo(b: &mut [Option<Term>], trail: &mut Vec<usize>, mark: usize) {
    for k in trail.drain(mark..) {
        b[k] = None;
    }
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
