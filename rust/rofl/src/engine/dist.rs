//! ONE WORLD ON SEVERAL NODES. Every node loads the same files, so the names and terms it has when the pass starts are
//! numbered alike on each (a digest says so, or the run is refused). A fact is held only by the nodes that a rule
//! asks it on: a premise read by a key goes to the node the value at one argument of that key falls to (the first
//! keyed argument a variable fills), so the facts of a relation are held by those of its arguments its rules ask it
//! by (`Route`). A firing goes on where the facts it reads next are: at a premise held elsewhere, what it bound so far
//! is sent to that node, which goes on from that premise (`Carry`). A fact concluded goes from one of its holders to
//! the next, and the last meets it as news: when it does, every holder has it, so of the facts of one firing the one
//! held last finds the others.
//!
//! A node does not wait for the others between rounds: what a round sends a node goes out as a page
//! (`run/<run>/<from>/<to>/<seq>`), and the pages come in as they are taken. Only before a rule that asks that a
//! relation be whole (a negation, an aggregate, a closure answered from its tree) do the nodes wait for one another:
//! each, when it has nothing left, says how many pages it gave each node and took of each
//! (`run/<run>/m/<phase>/<node>`), and the phase is over when every page given was taken and two readings of all of
//! it agree. Until then a node meets news with every rule of the phase, as a fact can come before the node reaches
//! the rule that reads it. A term born during the pass travels by its content, every other by its number.
use super::*;

/// Where the nodes leave their pages: a store's keys.
pub trait Exchange: Send + Sync {
    fn put(&self, key: &str, bytes: &[u8]) -> Result<(), String>;
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, String>;
    /// This node is done: a channel to the others closes once every node said so.
    fn close(&self) {}
}

#[derive(Clone)]
pub struct Dist {
    /// the edges made here of a closure held in parts whose ends fall to two nodes
    pub(super) crossed: u64,
    /// some node made such an edge, as the last meeting found: every closure's tree is then held whole
    pub(super) trees_whole: bool,
    crossed_any: bool,
    /// the trees went whole at the last meeting: their readers fire again over them once the edges came
    pub(super) refire: bool,
    /// of each order begun on every node for the news met here: the news it was begun for, and the firings that came
    /// back to read them; the news go with it where they are fewer than what came back
    pub(super) begun: FxMap<((u32, u32), u16), (u64, u64)>,
    pub node: u32,
    pub n: u32,
    pub run: String,
    pub ex: std::sync::Arc<dyn Exchange>,
    pub(super) part: Part,
    digest: u64,
    /// the pages given to each node, all phases
    seq: Vec<u64>,
    /// the phase, and in it the pages given to each node and taken of each, and what the last word said of them
    phase: u64,
    given: Vec<u64>,
    taken: Vec<u64>,
    said_at: Option<(Vec<u64>, Vec<u64>, u64)>,
    word: u64,
    /// pages come of later phases, by node
    later: Vec<std::collections::VecDeque<Vec<u8>>>,
    link: Option<std::sync::Arc<Link>>,
    pub said: Said,
    pub(super) began: Option<std::time::Instant>,
    /// The relations the question reads, which node 0 holds whole to answer it; none, every relation
    pub answer: Option<Vec<String>>,
    /// what the next page to each node takes: facts, each with the holders it still goes to (`FILL`: a fact of a page
    /// that node asked for), and firings to go on there
    out: Vec<Vec<(FactId, u64)>>,
    out_c: Vec<(Vec<Carry>, Vec<Option<Term>>)>,
    /// the firings the others sent here, to go on, their slots one after the other
    pub(super) came: (Vec<Carry>, Vec<Option<Term>>),
    /// where each node loaded only its own files: which node loads each, and the given facts it gives the others
    pub files: Option<Files>,
    /// the facts taken are given ones, of files another node loaded
    pub(super) take_given: bool,
    /// PAGES FETCHED: a firing that reads a page another node holds asks that node for the page and waits here
    /// (`park`); the page comes with every fact under it, and from then on every fact that comes to it, as the node
    /// that holds it sends each new one on to the nodes that asked (`subs`). The pages this node was answered, as
    /// `page_key`s; the firings waiting, by the page, their slots one after the other
    pub(super) cached: FxSet<u64>,
    parked: FxMap<(Sym, u8, Term), Vec<Carry>>,
    parked_slots: Vec<Option<Term>>,
    /// the pages to ask of each node, and the answers to give each
    asks: Vec<Vec<(Sym, u8, Term)>>,
    answers: Vec<Vec<(Sym, u8, Term)>>,
    /// taken: the pages the others asked of this node, and the answers to what this node asked
    pub(super) asked_in: Vec<(u32, Sym, u8, Term)>,
    pub(super) answered_in: Vec<(Sym, u8, Term)>,
    /// of the pages this node holds, the nodes that asked for them, by the page; and the relations of those
    pub(super) subs: FxMap<(Sym, u8, Term), u64>,
    pub(super) subs_rel: FxSet<Sym>,
    /// the facts taken that go on, each with the holders it still goes to; and those that came of a page asked
    pub(super) todo_in: FxMap<FactId, u64>,
    pub(super) fill_in: FxSet<FactId>,
}

/// A fact sent as part of a page asked for: it goes no further.
pub(super) const FILL: u64 = u64::MAX;

/// A page by its relation, the place its value is at, and the value: what `Dist::cached` holds.
pub(super) fn page_key(rel: Sym, at: u8, v: Term) -> u64 {
    mix(mix(rel as u64, at as u64), v.bits())
}

/// THE FILES SPLIT: every node loads the core (the model, the facts that name no one file) alike, then only the files
/// that fall to it, the largest first to the node that has the fewest bytes so far; a name of its files is then made
/// after the core, and travels by its content.
#[derive(Clone, Default)]
pub struct Files {
    pub(super) node_of: std::sync::Arc<FxMap<Box<str>, u32>>,
    /// the relations a file has facts of: held by their keys, not whole
    pub(super) rels: FxSet<Box<str>>,
    s0: Sym,
    f0: u32,
    /// the first of this node's own files' facts
    pub(super) own: FactId,
}

impl Files {
    /// Each file (its name, its bytes, the relations it has facts of) to a node; and what this node loads.
    pub fn split(n: u32, node: u32, files: &[(String, usize, Vec<String>)]) -> (Files, Vec<usize>) {
        let mut by: Vec<usize> = (0..files.len()).collect();
        by.sort_by(|&a, &b| files[b].1.cmp(&files[a].1).then(files[a].0.cmp(&files[b].0)));
        let mut load = vec![0usize; n as usize];
        let (mut node_of, mut mine) = (FxMap::default(), Vec::new());
        for i in by {
            let k = (0..n as usize).min_by_key(|&k| load[k]).unwrap();
            load[k] += files[i].1;
            node_of.insert(files[i].0.clone().into_boxed_str(), k as u32);
            if k as u32 == node {
                mine.push(i);
            }
        }
        mine.sort_unstable();
        let rels = files.iter().flat_map(|f| f.2.iter().map(|r| r.clone().into_boxed_str())).collect();
        (Files { node_of: std::sync::Arc::new(node_of), rels, ..Files::default() }, mine)
    }

    /// The core is loaded: what is made from here on is this node's own.
    pub fn core_loaded(&mut self, h: &Heap, facts: FactId) {
        self.s0 = h.syms.len().min(crate::dict::SHARED0 as usize) as Sym;
        self.f0 = h.funcs_len();
        self.own = facts;
    }
}

/// A firing sent to go on at another node: its rule (component, place), its order and step, and where the slots
/// bound stand among those of the firings it came with.
#[derive(Clone)]
pub(super) struct Carry {
    pub(super) rule: (u32, u32),
    pub(super) ord: u16,
    pub(super) pos: u16,
    pub(super) slots: (u32, u32),
    pub(super) tag: Tag,
    /// a firing begun here for news another node met, sent with them: the news it reads here
    pub(super) news: Option<Vec<FactId>>,
    /// or the keys of those news, by the mask its news step asks them by: a firing whose key is none of them ends here
    pub(super) sieve: Option<Sieve>,
}

/// The keys of a round's news, in order.
pub(super) type Sieve = std::sync::Arc<[u64]>;

impl Carry {
    pub(super) fn slots<'a>(&self, all: &'a [Option<Term>]) -> &'a [Option<Term>] {
        &all[self.slots.0 as usize..(self.slots.0 + self.slots.1) as usize]
    }
}

/// The node and round whose news a firing meets: a firing begun where other premises are fewer than the news goes
/// back to the node that met them, and reads the news of that round.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tag {
    pub(super) node: u32,
    pub(super) round: u32,
}

/// The tag of a firing begun once for several nodes that met news: each news step goes to those of them its key may
/// hold (`Eval::news_pending`).
pub(super) const MULTI: u32 = u32::MAX;

/// The threads that give this node's pages and take the others': one gives in order, one per node takes its pages in
/// order as they appear.
struct Link {
    ex: std::sync::Arc<dyn Exchange>,
    out: std::sync::Mutex<std::sync::mpsc::Sender<(String, Vec<u8>)>>,
    inbox: std::sync::Mutex<std::sync::mpsc::Receiver<(u32, Vec<u8>)>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    fault: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        self.ex.close();
    }
}

/// What the exchanges cost, said at the end of a run.
#[derive(Default, Clone, Copy)]
pub struct Said {
    pub rounds: u64,
    pub phases: u64,
    /// the facts given and taken, those of the kernel's ledgers kept here, and the facts held here
    pub sent: u64,
    pub kept: u64,
    pub taken: u64,
    pub held: u64,
    /// the firings sent to go on elsewhere, and taken to go on here
    pub carried: u64,
    pub carried_in: u64,
    /// the pages asked of the others and answered here, the facts that came with them, and the firings that waited
    pub asked: u64,
    pub answered: u64,
    pub filled: u64,
    pub parked: u64,
    pub bytes: u64,
    pub talk_ms: u64,
    pub take_ms: u64,
    pub pass_ms: u64,
}

const TOP: u64 = 1 << 63;

fn mix(h: u64, x: u64) -> u64 {
    let mut z = (h ^ x).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn text_hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x1000_0000_01b3))
}

/// Where a relation's facts are held: by the values at `pos` (places of its pattern, 1 its first argument), the first
/// saying the node that meets a fact as news; on every node; and on node 0 too, which answers the question.
#[derive(Clone, Default, Debug)]
pub(super) struct Route {
    pub(super) pos: Vec<u8>,
    pub(super) all: bool,
    pub(super) zero: bool,
    /// the edges or condition of a closure held in parts
    pub(super) tree: bool,
}

/// Which node holds and meets what: a fact by the values its rules ask it by, a rule nothing splits by its name.
#[derive(Clone)]
pub(super) struct Part {
    pub(super) node: u32,
    pub(super) n: u32,
    /// the names and functors below these were made before the pass, alike on every node
    s0: Sym,
    f0: u32,
    pub(super) routes: std::sync::Arc<FxMap<Sym, Route>>,
    /// node 0 holds every relation: the question reads them all
    zero_all: bool,
    /// the node each name made before the pass falls to, `BY_FILE` where its file placed it
    place: std::sync::Arc<Vec<u32>>,
    /// where the files are split, the node each falls to
    files: std::sync::Arc<FxMap<Box<str>, u32>>,
}

const BY_FILE: u32 = 1 << 31;
const NOWHERE: u32 = u32::MAX;

impl Part {
    fn base(&self, t: Term) -> bool {
        match t.kind() {
            TermK::Atom(s) | TermK::Str(s) => s < self.s0,
            TermK::Func(f) => f < self.f0,
            _ => true,
        }
    }

    /// What places `t`: a name made before the pass, itself or of those inside it one a file placed, else the last
    /// made, so that a term built of a file's nodes falls where they do; as (by a file, number, node).
    fn anchor(&self, h: &Heap, t: Term) -> Option<(bool, u64, u32)> {
        match t.kind() {
            TermK::Atom(s) | TermK::Str(s) if s < self.s0 => {
                let p = self.place[s as usize];
                Some((p & BY_FILE != 0, s as u64, p & !BY_FILE))
            }
            // (a name of a file loaded on one node, by its file and its content)
            TermK::Atom(s) | TermK::Str(s) if !self.files.is_empty() => Some((true, TOP | text_hash(h.name(s)), self.late(h, s)?)),
            TermK::Func(f) => h.fargs(f).iter().filter_map(|a| self.anchor(h, *a)).max().or_else(|| (f < self.f0).then(|| (false, 0, (mix(4, f as u64 >> 10) % self.n as u64) as u32))),
            _ => None,
        }
    }

    /// The node a name made after the core falls to by its file, where the files are split.
    fn late(&self, h: &Heap, s: Sym) -> Option<u32> {
        match self.place.get(s as usize) {
            Some(&p) => (p != NOWHERE).then_some(p & !BY_FILE),
            None => super::volumes::node_file(h.name(s)).and_then(|f| self.files.get(f)).copied(),
        }
    }

    /// A hash of the terms `ts` that every node gives alike.
    pub(super) fn key(&self, h: &Heap, ts: impl Iterator<Item = Term>) -> u64 {
        ts.fold(5, |a, t| mix(a, self.hash(h, t)))
    }

    /// A hash of `t` that every node gives alike.
    fn hash(&self, h: &Heap, t: Term) -> u64 {
        if self.base(t) {
            return mix(0, t.bits());
        }
        match t.kind() {
            TermK::Atom(s) => mix(1, text_hash(h.name(s))),
            TermK::Str(s) => mix(2, text_hash(h.name(s))),
            TermK::Func(f) => h.fargs(f).iter().fold(mix(3, self.hash(h, Term::atom(h.fname(f)))), |a, x| mix(a, self.hash(h, *x))),
            _ => unreachable!(),
        }
    }

    /// The node a value falls to: a name made before the pass by its file where it names one (a file is a volume,
    /// docs/cli.md), else by the block of numbers it is in, as what is near in the world falls to one node; a term
    /// by what places it.
    pub(super) fn owner(&self, h: &Heap, t: Term) -> u32 {
        if let TermK::Atom(s) | TermK::Str(s) = t.kind() {
            if s >= self.s0 && !self.files.is_empty() {
                return self.late(h, s).unwrap_or_else(|| (self.hash(h, t) % self.n as u64) as u32);
            }
        }
        match self.anchor(h, t) {
            Some((_, _, p)) => p,
            None => (self.hash(h, t) % self.n as u64) as u32,
        }
    }

    /// Where each name made before the pass falls: the files the names of nodes name, the largest first, each to
    /// the node that holds the fewest names so far; any other name by its block of numbers.
    fn places(h: &Heap, s0: Sym, n: u32, split: &FxMap<Box<str>, u32>) -> Vec<u32> {
        // (where the files are split, and of the names made after the core and before the pass, the file of each)
        if !split.is_empty() {
            return (0..h.syms.len() as Sym)
                .map(|s| match super::volumes::node_file(h.name(s)).and_then(|f| split.get(f)) {
                    Some(&k) => k | BY_FILE,
                    None if s >= s0 => NOWHERE,
                    None => (mix(0, s as u64 >> 10) % n as u64) as u32,
                })
                .collect();
        }
        let mut files: FxMap<&str, (u32, u32)> = FxMap::default();
        for s in 0..s0 {
            if let Some(f) = super::volumes::node_file(h.name(s)) {
                files.entry(f).or_default().0 += 1;
            }
        }
        let mut by: Vec<(&str, u32)> = files.iter().map(|(f, c)| (*f, c.0)).collect();
        by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        let mut load = vec![0u64; n as usize];
        for (f, c) in by {
            let k = (0..n as usize).min_by_key(|&k| load[k]).unwrap();
            load[k] += c as u64;
            files.get_mut(f).unwrap().1 = k as u32;
        }
        (0..s0)
            .map(|s| match super::volumes::node_file(h.name(s)) {
                Some(f) => files[f].1 | BY_FILE,
                None => (mix(0, s as u64 >> 10) % n as u64) as u32,
            })
            .collect()
    }

    /// The nodes that hold a fact, as bits, and the one of them that meets it as news.
    pub(super) fn holders(&self, h: &Heap, rel: Sym, persp: Sym, args: &[Term]) -> (u64, u32) {
        // (a place past a fact's arguments is of a relation of the name read at another arity)
        let at = |p: u8| if p == 0 { Some(Term::atom(persp)) } else { args.get(p as usize - 1).copied() };
        let r = self.routes.get(&rel);
        let first = r.and_then(|r| r.pos.first().copied()).filter(|&p| at(p).is_some()).unwrap_or(u8::from(!args.is_empty()));
        let last = self.owner(h, at(first).unwrap());
        let mut m = 1u64 << last;
        if let Some(r) = r {
            if r.all {
                m = (1u64 << self.n) - 1;
            }
            for t in r.pos.iter().skip(1).filter_map(|&p| at(p)) {
                m |= 1 << self.owner(h, t);
            }
        }
        if self.zero_all || r.is_some_and(|r| r.zero) {
            m |= 1;
        }
        (m, last)
    }

    /// The node a fact goes to next of the holders `todo` it has still to go to: by number, `last` the last; none
    /// where it has been to every one.
    pub(super) fn hop(todo: u64, last: u32) -> Option<u32> {
        let rest = todo & !(1 << last);
        if rest != 0 {
            Some(rest.trailing_zeros())
        } else {
            (todo >> last & 1 != 0).then_some(last)
        }
    }

    /// The pages of fact (`rel`, `persp`, `args`) that this node holds and others asked for: the nodes that asked.
    pub(super) fn asked_of(&self, h: &Heap, subs: &FxMap<(Sym, u8, Term), u64>, rel: Sym, persp: Sym, args: &[Term]) -> u64 {
        let Some(r) = self.routes.get(&rel) else { return 0 };
        let at = |p: u8| if p == 0 { Some(Term::atom(persp)) } else { args.get(p as usize - 1).copied() };
        r.pos.iter().filter_map(|&p| Some((p, at(p)?))).filter(|&(_, v)| self.owner(h, v) == self.node).filter_map(|(p, v)| subs.get(&(rel, p, v))).fold(0, |m, s| m | s)
    }

    /// Whether a fact of `rel` is of a closure held in parts; and an edge whose ends fall to two nodes.
    pub(super) fn tree(&self, h: &Heap, rel: Sym, args: &[Term]) -> (bool, bool) {
        if !self.routes.get(&rel).is_some_and(|r| r.tree) {
            return (false, false);
        }
        (true, matches!(args, [p, c] if self.owner(h, *p) != self.owner(h, *c)))
    }

    /// Whether a fact of `rel` is held by the node its argument at place `j` falls to.
    pub(super) fn held_by(&self, rel: Sym, j: u8) -> bool {
        self.routes.get(&rel).filter(|r| !r.pos.is_empty()).map_or(j == 1, |r| r.pos.contains(&j))
    }

    /// Whether every node holds the facts of `rel`.
    pub(super) fn whole(&self, rel: Sym) -> bool {
        self.routes.get(&rel).is_some_and(|r| r.all)
    }

    /// Whether this node fires rule `id` where nothing it reads splits it.
    pub(super) fn fires(&self, h: &Heap, id: Sym) -> bool {
        (self.hash(h, Term::atom(id)) % self.n as u64) as u32 == self.node
    }
}

impl Dist {
    pub fn new(node: u32, n: u32, run: String, ex: std::sync::Arc<dyn Exchange>) -> Dist {
        Dist {
            node,
            n,
            run,
            ex,
            part: Part { node, n, s0: 0, f0: 0, routes: Default::default(), zero_all: false, place: Default::default(), files: Default::default() },
            digest: 0,
            seq: vec![0; n as usize],
            phase: 0,
            given: vec![0; n as usize],
            taken: vec![0; n as usize],
            said_at: None,
            word: 0,
            later: vec![Default::default(); n as usize],
            link: None,
            said: Said::default(),
            began: None,
            answer: None,
            out: vec![Vec::new(); n as usize],
            out_c: vec![(Vec::new(), Vec::new()); n as usize],
            came: (Vec::new(), Vec::new()),
            crossed: 0,
            trees_whole: false,
            crossed_any: false,
            refire: false,
            begun: FxMap::default(),
            files: None,
            take_given: false,
            cached: FxSet::default(),
            parked: FxMap::default(),
            parked_slots: Vec::new(),
            asks: vec![Vec::new(); n as usize],
            answers: vec![Vec::new(); n as usize],
            asked_in: Vec::new(),
            answered_in: Vec::new(),
            subs: FxMap::default(),
            subs_rel: FxSet::default(),
            todo_in: FxMap::default(),
            fill_in: FxSet::default(),
        }
    }

    /// The heap as the pass found it: what every node must hold alike; and where each relation is held.
    pub(super) fn start(&mut self, h: &Heap, routes: FxMap<Sym, Route>) {
        self.began = Some(std::time::Instant::now());
        let p = &mut self.part;
        p.routes = std::sync::Arc::new(routes);
        p.zero_all = self.answer.is_none();
        match &self.files {
            Some(f) => {
                (p.s0, p.f0) = (f.s0, f.f0);
                p.files = f.node_of.clone();
            }
            None => {
                p.s0 = h.syms.len().min(crate::dict::SHARED0 as usize) as Sym;
                p.f0 = h.funcs_len();
            }
        }
        p.place = std::sync::Arc::new(Part::places(h, p.s0, p.n, &p.files));
        let mut d = mix(p.s0 as u64, p.f0 as u64);
        for s in 0..p.s0 {
            d = mix(d, text_hash(h.name(s)));
        }
        for f in 0..p.f0 {
            d = mix(d, h.fname(f) as u64);
            for a in h.fargs(f) {
                d = mix(d, a.bits());
            }
        }
        self.digest = d;
        self.link = Some(std::sync::Arc::new(self.connect()));
    }

    fn connect(&self) -> Link {
        use std::sync::{atomic::Ordering::Relaxed, Arc, Mutex};
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let fault: Arc<Mutex<Option<String>>> = Arc::default();
        let (out, gives) = std::sync::mpsc::channel::<(String, Vec<u8>)>();
        let (comes, inbox) = std::sync::mpsc::channel::<(u32, Vec<u8>)>();
        // (pages and words are given and taken on several threads at once: over a store far away each is a round trip,
        // and a page waits for none before it; what a page is part of says its header, not its place)
        let gives = Arc::new(Mutex::new(gives));
        for _ in 0..LANES {
            let (ex, f, gives) = (self.ex.clone(), fault.clone(), gives.clone());
            std::thread::spawn(move || loop {
                let next = gives.lock().unwrap().recv();
                let Ok((key, b)) = next else { return };
                if let Err(e) = ex.put(&key, &b) {
                    *f.lock().unwrap() = Some(e);
                    return;
                }
            });
        }
        for (j, lane) in (0..self.n).filter(|&j| j != self.node).flat_map(|j| (0..LANES).map(move |l| (j, l))) {
            let (ex, f, stop, comes, run, me) = (self.ex.clone(), fault.clone(), stop.clone(), comes.clone(), self.run.clone(), self.node);
            std::thread::spawn(move || {
                let mut seq = 1 + lane;
                let mut nap = std::time::Duration::from_millis(1);
                while !stop.load(Relaxed) {
                    match ex.get(&format!("run/{run}/{j}/{me}/{seq}")) {
                        Ok(Some(b)) => {
                            if comes.send((j, b)).is_err() {
                                return;
                            }
                            seq += LANES;
                            nap = std::time::Duration::from_millis(1);
                        }
                        Ok(None) => {
                            std::thread::sleep(nap);
                            nap = (nap * 2).min(std::time::Duration::from_millis(8));
                        }
                        Err(e) => {
                            *f.lock().unwrap() = Some(e);
                            return;
                        }
                    }
                }
            });
        }
        Link { ex: self.ex.clone(), out: Mutex::new(out), inbox: Mutex::new(inbox), stop, fault }
    }

    fn link(&self) -> Result<&Link, String> {
        let l = self.link.as_deref().ok_or("the nodes were never met")?;
        match l.fault.lock().unwrap().take() {
            Some(e) => Err(e),
            None => Ok(l),
        }
    }

    fn give(&self, key: String, b: Vec<u8>) -> Result<(), String> {
        self.link()?.out.lock().unwrap().send((key, b)).map_err(|_| "the thread that gives pages is gone".to_string())
    }

    /// A page to one node: the facts `ids` and the firings `carries`, a term born in the pass by its content.
    #[allow(clippy::type_complexity)]
    fn encode(&self, h: &Heap, store: &Store, ids: &[(FactId, u64)], (carries, slots): &(Vec<Carry>, Vec<Option<Term>>), asks: &[(Sym, u8, Term)], answers: &[(Sym, u8, Term)]) -> Vec<u8> {
        let mut table: Vec<u8> = Vec::new();
        let mut n_table = 0u32;
        let mut seen: FxMap<u64, u64> = FxMap::default();
        let mut body: Vec<u8> = Vec::with_capacity(ids.len() * 40 + carries.len() * 48);
        fn put(d: &Part, h: &Heap, t: Term, table: &mut Vec<u8>, n: &mut u32, seen: &mut FxMap<u64, u64>) -> u64 {
            if d.base(t) {
                return t.bits();
            }
            if let Some(&r) = seen.get(&t.bits()) {
                return r;
            }
            match t.kind() {
                TermK::Atom(s) | TermK::Str(s) => {
                    table.push(if t.is_atom() { 0 } else { 1 });
                    let b = h.name(s).as_bytes();
                    table.extend_from_slice(&(b.len() as u32).to_le_bytes());
                    table.extend_from_slice(b);
                }
                TermK::Func(f) => {
                    let name = put(d, h, Term::atom(h.fname(f)), table, n, seen);
                    let args: Vec<u64> = h.fargs(f).iter().map(|a| put(d, h, *a, table, n, seen)).collect();
                    table.push(2);
                    table.extend_from_slice(&name.to_le_bytes());
                    table.extend_from_slice(&(args.len() as u32).to_le_bytes());
                    for a in args {
                        table.extend_from_slice(&a.to_le_bytes());
                    }
                }
                _ => unreachable!(),
            }
            let r = TOP | *n as u64;
            *n += 1;
            seen.insert(t.bits(), r);
            r
        }
        // (the news a firing begun elsewhere reads go as facts of the page, the firing naming them by place)
        let mut facts: Vec<(FactId, u64)> = ids.to_vec();
        let mut at: FxMap<FactId, u32> = ids.iter().enumerate().map(|(k, &(id, _))| (id, k as u32)).collect();
        let places: Vec<Option<Vec<u32>>> = carries.iter().map(|c| c.news.as_ref().map(|ns| ns.iter().map(|&id| *at.entry(id).or_insert_with(|| { facts.push((id, FILL)); facts.len() as u32 - 1 })).collect())).collect();
        for &(id, todo) in &facts {
            let r = store.rec(id);
            let args = store.args(id);
            body.extend_from_slice(&todo.to_le_bytes());
            body.extend_from_slice(&(args.len() as u32).to_le_bytes());
            for t in [Term::atom(r.rel), Term::atom(r.persp)].into_iter().chain(args.iter().copied()) {
                let x = put(&self.part, h, t, &mut table, &mut n_table, &mut seen);
                body.extend_from_slice(&x.to_le_bytes());
            }
        }
        // (the sieves go once a page, before the firings that name them by place)
        let mut sv: Vec<&Sieve> = Vec::new();
        let sv_at: Vec<u32> = carries
            .iter()
            .map(|c| match &c.sieve {
                None => u32::MAX,
                Some(s) => sv.iter().position(|x| std::sync::Arc::ptr_eq(x, s)).unwrap_or_else(|| {
                    sv.push(s);
                    sv.len() - 1
                }) as u32,
            })
            .collect();
        body.extend_from_slice(&(sv.len() as u32).to_le_bytes());
        for s in &sv {
            body.extend_from_slice(&(s.len() as u32).to_le_bytes());
            for k in s.iter() {
                body.extend_from_slice(&k.to_le_bytes());
            }
        }
        for ((c, places), at) in carries.iter().zip(&places).zip(sv_at) {
            body.extend_from_slice(&at.to_le_bytes());
            body.extend_from_slice(&places.as_ref().map_or(u32::MAX, |p| p.len() as u32).to_le_bytes());
            for p in places.iter().flatten() {
                body.extend_from_slice(&p.to_le_bytes());
            }
            body.extend_from_slice(&c.rule.0.to_le_bytes());
            body.extend_from_slice(&c.rule.1.to_le_bytes());
            body.extend_from_slice(&c.ord.to_le_bytes());
            body.extend_from_slice(&c.pos.to_le_bytes());
            body.extend_from_slice(&c.tag.node.to_le_bytes());
            body.extend_from_slice(&c.tag.round.to_le_bytes());
            let sl = c.slots(slots);
            body.extend_from_slice(&(sl.len() as u32).to_le_bytes());
            for t in sl {
                let x = t.map_or(NONE, |t| put(&self.part, h, t, &mut table, &mut n_table, &mut seen));
                body.extend_from_slice(&x.to_le_bytes());
            }
        }
        for ps in [asks, answers] {
            body.extend_from_slice(&(ps.len() as u32).to_le_bytes());
            for &(rel, at, v) in ps {
                for t in [Term::atom(rel), v] {
                    let x = put(&self.part, h, t, &mut table, &mut n_table, &mut seen);
                    body.extend_from_slice(&x.to_le_bytes());
                }
                body.push(at);
            }
        }
        let mut out = Vec::with_capacity(40 + table.len() + body.len());
        out.extend_from_slice(b"RX7\0");
        out.extend_from_slice(&self.digest.to_le_bytes());
        out.extend_from_slice(&self.phase.to_le_bytes());
        out.extend_from_slice(&n_table.to_le_bytes());
        out.extend_from_slice(&(table.len() as u64).to_le_bytes());
        out.extend_from_slice(&(facts.len() as u32).to_le_bytes());
        out.extend_from_slice(&(carries.len() as u32).to_le_bytes());
        out.extend_from_slice(&table);
        out.extend_from_slice(&body);
        out
    }

    /// Another node's page as facts of this heap (relation, book, and how many arguments of `args` are theirs, one
    /// after the other) and firings to go on, their slots put in `slots`.
    #[allow(clippy::type_complexity)]
    fn decode(&self, h: &mut Heap, b: &[u8], from: u32, args: &mut Vec<Term>, slots: &mut Vec<Option<Term>>) -> Result<(Vec<(Sym, Sym, usize, u64)>, Vec<Carry>, Vec<(Sym, u8, Term)>, Vec<(Sym, u8, Term)>), String> {
        let bad = || format!("the page of node {from} is damaged");
        let mut at = 0usize;
        let mut take = |n: usize| -> Result<&[u8], String> {
            let s = b.get(at..at + n).ok_or_else(bad)?;
            at += n;
            Ok(s)
        };
        if take(4)? != b"RX7\0" {
            return Err(bad());
        }
        let u64_of = |s: &[u8]| u64::from_le_bytes(s.try_into().unwrap());
        let u32_of = |s: &[u8]| u32::from_le_bytes(s.try_into().unwrap());
        let u16_of = |s: &[u8]| u16::from_le_bytes(s.try_into().unwrap());
        let digest = u64_of(take(8)?);
        if digest != self.digest {
            return Err(format!("node {from} began the pass with other names or terms than node {}: the nodes loaded different worlds, or loaded them in another order", self.node));
        }
        let _phase = take(8)?;
        let n_table = u32_of(take(4)?);
        let _ = u64_of(take(8)?);
        let n_facts = u32_of(take(4)?);
        let n_carries = u32_of(take(4)?);
        let mut table: Vec<Term> = Vec::with_capacity(n_table as usize);
        let term = |x: u64, table: &[Term]| -> Result<Term, String> { if x & TOP != 0 { table.get((x & !TOP) as usize).copied().ok_or_else(bad) } else { Ok(Term::from_bits(x)) } };
        for _ in 0..n_table {
            let k = take(1)?[0];
            let t = match k {
                0 | 1 => {
                    let len = u32_of(take(4)?) as usize;
                    let s = std::str::from_utf8(take(len)?).map_err(|_| bad())?;
                    if k == 0 { h.atom(s) } else { h.string(s) }
                }
                2 => {
                    let name = term(u64_of(take(8)?), &table)?.as_atom().ok_or_else(bad)?;
                    let n = u32_of(take(4)?) as usize;
                    let mut args = Vec::with_capacity(n);
                    for _ in 0..n {
                        args.push(term(u64_of(take(8)?), &table)?);
                    }
                    h.mkf(name, &args)
                }
                _ => return Err(bad()),
            };
            table.push(t);
        }
        let mut facts = Vec::with_capacity(n_facts as usize);
        for _ in 0..n_facts {
            let todo = u64_of(take(8)?);
            let n = u32_of(take(4)?) as usize;
            let rel = term(u64_of(take(8)?), &table)?.as_atom().ok_or_else(bad)?;
            let persp = term(u64_of(take(8)?), &table)?.as_atom().ok_or_else(bad)?;
            for _ in 0..n {
                args.push(term(u64_of(take(8)?), &table)?);
            }
            facts.push((rel, persp, n, todo));
        }
        let n_sv = u32_of(take(4)?);
        let mut sv: Vec<Sieve> = Vec::with_capacity(n_sv as usize);
        for _ in 0..n_sv {
            let n = u32_of(take(4)?) as usize;
            sv.push(take(8 * n)?.chunks_exact(8).map(u64_of).collect());
        }
        let mut carries = Vec::with_capacity(n_carries as usize);
        for _ in 0..n_carries {
            let sieve = match u32_of(take(4)?) {
                u32::MAX => None,
                k => Some(sv.get(k as usize).ok_or_else(bad)?.clone()),
            };
            let k = u32_of(take(4)?);
            let news = match k {
                u32::MAX => None,
                k => Some((0..k).map(|_| take(4).map(u32_of).and_then(|p| if p < n_facts { Ok(p) } else { Err(bad()) })).collect::<Result<Vec<u32>, String>>()?),
            };
            let rule = (u32_of(take(4)?), u32_of(take(4)?));
            let (ord, pos) = (u16_of(take(2)?), u16_of(take(2)?));
            let tag = Tag { node: u32_of(take(4)?), round: u32_of(take(4)?) };
            let n = u32_of(take(4)?);
            let at = slots.len() as u32;
            for _ in 0..n {
                let x = u64_of(take(8)?);
                slots.push(if x == NONE { None } else { Some(term(x, &table)?) });
            }
            carries.push(Carry { rule, ord, pos, slots: (at, n), tag, news, sieve });
        }
        let mut pages = [Vec::new(), Vec::new()];
        for ps in &mut pages {
            for _ in 0..u32_of(take(4)?) {
                let rel = term(u64_of(take(8)?), &table)?.as_atom().ok_or_else(bad)?;
                let v = term(u64_of(take(8)?), &table)?;
                ps.push((rel, take(1)?[0], v));
            }
        }
        let [asks, answers] = pages;
        Ok((facts, carries, asks, answers))
    }

    /// A firing to go on at node `to`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn carry(&mut self, to: u32, rule: (u32, u32), ord: u16, pos: u16, slots: &[Option<Term>], tag: Tag, news: Option<Vec<FactId>>, sieve: Option<Sieve>) {
        self.said.carried += 1;
        let (cs, sl) = &mut self.out_c[to as usize];
        cs.push(Carry { rule, ord, pos, slots: (sl.len() as u32, slots.len() as u32), tag, news, sieve });
        sl.extend_from_slice(slots);
    }

    /// A fact to go to node `to`, and from there to the holders `todo` (`FILL`: nowhere).
    pub(super) fn send(&mut self, to: u32, id: FactId, todo: u64) {
        self.said.sent += 1;
        self.out[to as usize].push((id, todo));
    }

    /// A firing that reads `page`, which node `to` holds, waits here for it: asked for, where it was not yet.
    pub(super) fn park(&mut self, to: u32, page: (Sym, u8, Term), rule: (u32, u32), ord: u16, pos: u16, slots: &[Option<Term>], tag: Tag) {
        self.said.parked += 1;
        let e = self.parked.entry(page).or_insert_with(|| {
            self.said.asked += 1;
            self.asks[to as usize].push(page);
            Vec::new()
        });
        e.push(Carry { rule, ord, pos, slots: (self.parked_slots.len() as u32, slots.len() as u32), tag, news: None, sieve: None });
        self.parked_slots.extend_from_slice(slots);
    }

    /// Page `page` answered: from here on it is held here, and the firings that waited for it go on here.
    pub(super) fn answered(&mut self, page: (Sym, u8, Term)) {
        self.cached.insert(page_key(page.0, page.1, page.2));
        for mut c in self.parked.remove(&page).unwrap_or_default() {
            let at = self.came.1.len() as u32;
            self.came.1.extend_from_slice(c.slots(&self.parked_slots));
            c.slots.0 = at;
            self.came.0.push(c);
        }
        if self.parked.is_empty() {
            self.parked_slots.clear();
        }
    }

    /// Whether something taken waits to be met: firings, pages asked of this node, answers to its asks.
    pub(super) fn waiting(&self) -> bool {
        !self.came.0.is_empty() || !self.asked_in.is_empty() || !self.answered_in.is_empty()
    }

    /// A page this node holds asked for by node `from`: what comes to it from here on goes to `from` too, and the
    /// page is answered.
    pub(super) fn answer(&mut self, from: u32, page: (Sym, u8, Term)) {
        self.said.answered += 1;
        *self.subs.entry(page).or_default() |= 1 << from;
        self.subs_rel.insert(page.0);
        self.answers[from as usize].push(page);
    }
}

/// A slot not bound, in a page.
const NONE: u64 = u64::MAX;

/// The pages given or taken at once, of each node.
const LANES: u64 = 2;

fn phase_of(b: &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(12..20)?.try_into().ok()?))
}

impl Eval {
    /// The end of a round on several nodes: of this node's conclusions `news`, those whose first holder is another
    /// sent it, the rest kept as news here; what is to go out given; and the others' pages come so far taken.
    pub(super) fn dist_round(&mut self, news: &mut Front) -> Result<(), Halt> {
        let Some(mut d) = self.dist.take() else { return Ok(()) };
        d.said.rounds += 1;
        let mut keep = Front::default();
        for (rel, ids) in news.by_rel.drain() {
            for id in ids {
                let r = self.store.rec(id);
                // (the kernel's ledgers of a firing, `derived_by`, stay with the node that fired, as its witnesses do)
                if is_kernel_ledger(&self.h, r.persp) {
                    d.said.kept += 1;
                    keep.note(rel, id);
                    continue;
                }
                let (m, last) = d.part.holders(&self.h, rel, r.persp, self.store.args(id));
                let (tree, cross) = d.part.tree(&self.h, rel, self.store.args(id));
                d.crossed += cross as u64;
                if tree && m >> d.node & 1 == 0 {
                    self.vc.foreign.insert(id);
                }
                if m >> d.node & 1 != 0 {
                    keep.note(rel, id);
                } else {
                    d.send(Part::hop(m, last).unwrap(), id, m);
                }
            }
        }
        *news = keep;
        let done = self.dist_give(&mut d).and_then(|_| self.dist_take(&mut d, news, false));
        self.dist = Some(d);
        done.map(|_| ()).map_err(|e| Halt::Bug(format!("the nodes could not meet: {e}")))
    }

    /// What is to go out given, and the others' pages come since taken, their facts as news; with `wait`, until one
    /// comes or a short while has gone. Whether one came.
    pub(super) fn dist_news(&mut self, news: &mut Front, wait: bool) -> Result<bool, Halt> {
        let Some(mut d) = self.dist.take() else { return Ok(false) };
        let done = self.dist_give(&mut d).and_then(|_| self.dist_take(&mut d, news, wait));
        self.dist = Some(d);
        done.map_err(|e| Halt::Bug(format!("the nodes could not meet: {e}")))
    }

    /// With nothing left here: whether every node has nothing left and every page given was taken, the phase then over.
    pub(super) fn dist_settled(&mut self) -> Result<bool, Halt> {
        let Some(mut d) = self.dist.take() else { return Ok(true) };
        let done = self.dist_give(&mut d).and_then(|_| d.settled());
        self.dist = Some(d);
        done.map_err(|e| Halt::Bug(format!("the nodes could not meet: {e}")))
    }

    fn dist_give(&mut self, d: &mut Dist) -> Result<(), String> {
        d.said.pass_ms = d.began.map_or(0, |t| t.elapsed().as_millis() as u64);
        for to in 0..d.n as usize {
            if d.out[to].is_empty() && d.out_c[to].0.is_empty() && d.asks[to].is_empty() && d.answers[to].is_empty() {
                continue;
            }
            let mut ids = std::mem::take(&mut d.out[to]);
            ids.sort_unstable();
            // (one fact twice: the holders it goes to are both's; a fact of a page asked for and that goes on, goes on)
            ids.dedup_by(|a, b| {
                if a.0 != b.0 {
                    return false;
                }
                b.1 = if b.1 == FILL { a.1 } else if a.1 == FILL { b.1 } else { a.1 | b.1 };
                true
            });
            let carries = std::mem::take(&mut d.out_c[to]);
            let (asks, answers) = (std::mem::take(&mut d.asks[to]), std::mem::take(&mut d.answers[to]));
            let page = d.encode(&self.h, &self.store, &ids, &carries, &asks, &answers);
            d.seq[to] += 1;
            d.given[to] += 1;
            d.said.bytes += page.len() as u64;
            d.give(format!("run/{}/{}/{}/{}", d.run, d.node, to, d.seq[to]), page)?;
        }
        Ok(())
    }

    fn dist_take(&mut self, d: &mut Dist, news: &mut Front, wait: bool) -> Result<bool, String> {
        let t = std::time::Instant::now();
        let mut pages: Vec<(u32, Vec<u8>)> = Vec::new();
        for j in 0..d.n {
            let q = &mut d.later[j as usize];
            for _ in 0..q.len() {
                let b = q.pop_front().unwrap();
                if phase_of(&b) == Some(d.phase) {
                    pages.push((j, b));
                } else {
                    q.push_back(b);
                }
            }
        }
        let mut come = Vec::new();
        {
            let l = d.link()?;
            let inbox = l.inbox.lock().unwrap();
            let mut first = pages.is_empty() && wait;
            loop {
                let got = if first { inbox.recv_timeout(std::time::Duration::from_millis(2)).ok() } else { inbox.try_recv().ok() };
                first = false;
                let Some(x) = got else { break };
                come.push(x);
            }
        }
        for (j, b) in come {
            match phase_of(&b) {
                Some(p) if p == d.phase => pages.push((j, b)),
                Some(p) if p < d.phase => return Err(format!("a page of node {j} came after its phase {p} was over")),
                _ => d.later[j as usize].push_back(b),
            }
        }
        d.said.talk_ms += t.elapsed().as_millis() as u64;
        let t = std::time::Instant::now();
        let came = !pages.is_empty();
        let mut args = Vec::new();
        for (j, page) in pages {
            d.taken[j as usize] += 1;
            d.said.bytes += page.len() as u64;
            let mut sl = std::mem::take(&mut d.came.1);
            args.clear();
            let got = d.decode(&mut self.h, &page, j, &mut args, &mut sl);
            d.came.1 = sl;
            let (facts, mut carries, asks, answers) = got?;
            let mut ids = Vec::with_capacity(facts.len());
            let mut at = 0;
            for (rel, persp, n, todo) in facts {
                // (a fact had here already may still be one to hold and pass on: the pages say)
                let (id, is_new) = self.store.put(&self.h, rel, persp, &args[at..at + n], if d.take_given { F_BASE } else { F_TICK });
                at += n;
                news.note(rel, id);
                ids.push(id);
                d.said.taken += is_new as u64;
                if todo == FILL {
                    d.said.filled += 1;
                    d.fill_in.insert(id);
                } else {
                    *d.todo_in.entry(id).or_default() |= todo;
                }
            }
            d.asked_in.extend(asks.into_iter().map(|(r, p, v)| (j, r, p, v)));
            d.answered_in.extend(answers);
            for ns in carries.iter_mut().filter_map(|c| c.news.as_mut()) {
                ns.iter_mut().for_each(|p| *p = ids[*p as usize]);
            }
            d.said.carried_in += carries.len() as u64;
            d.came.0.extend(carries);
        }
        d.said.take_ms += t.elapsed().as_millis() as u64;
        Ok(came)
    }
}

impl Dist {
    /// This node's word for the phase: how many pages it gave each node and took of each, and how many edges of a
    /// tree held in parts it made across two nodes.
    fn word(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(16 + 16 * self.n as usize);
        b.extend_from_slice(&self.word.to_le_bytes());
        for t in self.given.iter().chain(&self.taken).chain([&self.crossed]) {
            b.extend_from_slice(&t.to_le_bytes());
        }
        b
    }

    /// Whether a meeting just found an edge made across two nodes of a tree held in parts: from here on every tree
    /// is held whole.
    pub(super) fn trees_go_whole(&mut self) -> Vec<Sym> {
        if !self.crossed_any || self.trees_whole {
            return Vec::new();
        }
        self.trees_whole = true;
        let mut went = Vec::new();
        for (rel, r) in std::sync::Arc::make_mut(&mut self.part.routes).iter_mut().filter(|(_, r)| r.tree) {
            r.all = true;
            r.tree = false;
            went.push(*rel);
        }
        went
    }

    fn settled(&mut self) -> Result<bool, String> {
        let t = std::time::Instant::now();
        let now = (self.given.clone(), self.taken.clone(), self.crossed);
        if self.said_at.as_ref() != Some(&now) {
            self.word += 1;
            self.said_at = Some(now);
            // (put here, not by the lanes: two lanes could land an older word over a newer one)
            self.ex.put(&format!("run/{}/m/{}/{}", self.run, self.phase, self.node), &self.word())?;
        }
        let n = self.n as usize;
        #[allow(clippy::type_complexity)]
        let read = || -> Result<Option<Vec<(u64, Vec<u64>, Vec<u64>, u64)>>, String> {
            let ex = &*self.ex;
            let keys: Vec<String> = (0..self.n).filter(|&j| j != self.node).map(|j| format!("run/{}/m/{}/{}", self.run, self.phase, j)).collect();
            let words: Vec<Result<Option<Vec<u8>>, String>> = std::thread::scope(|sc| {
                let hs: Vec<_> = keys.iter().map(|k| sc.spawn(move || ex.get(k))).collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            let mut all = Vec::with_capacity(n);
            let mut words = words.into_iter();
            for j in 0..self.n {
                if j == self.node {
                    all.push((self.word, self.given.clone(), self.taken.clone(), self.crossed));
                    continue;
                }
                let Some(b) = words.next().unwrap()? else { return Ok(None) };
                let bad = || format!("the word of node {j} is damaged");
                let u: Vec<u64> = (0..2 + 2 * n).map(|k| b.get(k * 8..k * 8 + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap())).ok_or_else(bad)).collect::<Result<_, String>>()?;
                all.push((u[0], u[1..1 + n].to_vec(), u[1 + n..1 + 2 * n].to_vec(), u[1 + 2 * n]));
            }
            Ok(Some(all))
        };
        let whole = |all: &[(u64, Vec<u64>, Vec<u64>, u64)]| (0..n).all(|i| (0..n).all(|j| i == j || all[i].2[j] == all[j].1[i]));
        let first = read()?;
        let done = match &first {
            Some(a) if whole(a) => read()?.is_some_and(|b| b.iter().zip(a).all(|(x, y)| x.0 == y.0)),
            _ => false,
        };
        self.said.talk_ms += t.elapsed().as_millis() as u64;
        if done {
            self.crossed_any |= first.iter().flatten().any(|w| w.3 > 0);
            self.said.phases += 1;
            self.phase += 1;
            self.given.iter_mut().for_each(|t| *t = 0);
            self.taken.iter_mut().for_each(|t| *t = 0);
            self.said_at = None;
        }
        Ok(done)
    }
}

