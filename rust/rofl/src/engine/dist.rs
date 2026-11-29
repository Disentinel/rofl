//! ONE WORLD ON SEVERAL NODES. Every node loads the same files, so the names and terms it has when the pass starts are
//! numbered alike on each (a digest says so, or the run is refused). The work is split by the facts of one premise of
//! each rule, the first read from the pages: a fact is met there by the node the block of its first argument falls to,
//! so what is near in the world is met on one node. A rule with no such premise is fired by the node its name falls to.
//!
//! A node does not wait for the others between rounds: what a round concluded goes out as a page
//! (`run/<run>/<node>/<seq>`), and the others' pages are put beside its own facts as they come, news of a later round.
//! A positive rule meets every fact so, whatever the order the facts come in. Only before a rule that asks that a
//! relation be whole (a negation, an aggregate, a closure answered from its tree) do the nodes wait for one another:
//! each, when it has nothing left, says how many pages it gave and took (`run/<run>/m/<phase>/<node>`), and the phase
//! is over when every page given was taken and two readings of all of it agree. A term born during the pass travels
//! by its content, every other by its number.
use super::*;

/// Where the nodes leave their pages: a store's keys.
pub trait Exchange: Send + Sync {
    fn put(&self, key: &str, bytes: &[u8]) -> Result<(), String>;
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, String>;
}

#[derive(Clone)]
pub struct Dist {
    pub node: u32,
    pub n: u32,
    pub run: String,
    pub ex: std::sync::Arc<dyn Exchange>,
    pub(super) part: Part,
    digest: u64,
    /// the pages this node gave, all phases
    seq: u64,
    /// the phase, and in it the pages given and taken from each node, and what the last word said of them
    phase: u64,
    given: u64,
    taken: Vec<u64>,
    said_at: Option<(u64, Vec<u64>)>,
    word: u64,
    /// pages come of later phases, by node
    later: Vec<std::collections::VecDeque<Vec<u8>>>,
    link: Option<std::sync::Arc<Link>>,
    pub said: Said,
    pub(super) began: Option<std::time::Instant>,
    /// The relations the question reads when this node answers it; given, the others' facts of a relation every rule
    /// meets only where its own split it are not put here
    pub answer: Option<Vec<String>>,
    pub(super) whole: Option<FxSet<Sym>>,
}

/// The threads that give this node's pages and take the others': one gives in order, one per node takes its pages in
/// order as they appear.
struct Link {
    out: std::sync::Mutex<std::sync::mpsc::Sender<(String, Vec<u8>)>>,
    inbox: std::sync::Mutex<std::sync::mpsc::Receiver<(u32, Vec<u8>)>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    fault: std::sync::Arc<std::sync::Mutex<Option<String>>>,
}

impl Drop for Link {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// What the exchanges cost, said at the end of a run.
#[derive(Default, Clone, Copy)]
pub struct Said {
    pub rounds: u64,
    pub phases: u64,
    pub sent: u64,
    pub kept: u64,
    pub taken: u64,
    /// the others' facts not put here: nothing here reads them
    pub left: u64,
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

/// Which node meets what: a fact by its content, a rule by its name.
#[derive(Clone, Copy)]
pub(super) struct Part {
    node: u32,
    n: u32,
    /// the names and functors below these were made before the pass, alike on every node
    s0: Sym,
    f0: u32,
}

impl Part {
    fn base(&self, t: Term) -> bool {
        match t.kind() {
            TermK::Atom(s) | TermK::Str(s) => s < self.s0,
            TermK::Func(f) => f < self.f0,
            _ => true,
        }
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

    /// Whether this node meets the fact `id` as news.
    pub(super) fn mine(&self, h: &Heap, store: &Store, id: FactId) -> bool {
        self.owns(h, store.args(id).first().copied().unwrap_or(Term::atom(store.rec(id).persp)))
    }

    /// Whether this node meets what has `t` where it splits: a term made before the pass by the block of numbers it
    /// is in, so that what is near in the world, as a file's names and nodes are, is met on one node.
    pub(super) fn owns(&self, h: &Heap, t: Term) -> bool {
        let k = if self.base(t) { mix(0, t.bits() >> 13) } else { self.hash(h, t) };
        (k % self.n as u64) as u32 == self.node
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
            part: Part { node, n, s0: 0, f0: 0 },
            digest: 0,
            seq: 0,
            phase: 0,
            given: 0,
            taken: vec![0; n as usize],
            said_at: None,
            word: 0,
            later: vec![Default::default(); n as usize],
            link: None,
            said: Said::default(),
            began: None,
            answer: None,
            whole: None,
        }
    }

    /// The heap as the pass found it: what every node must hold alike.
    pub(super) fn start(&mut self, h: &Heap) {
        if self.began.is_some() {
            return;
        }
        self.began = Some(std::time::Instant::now());
        let p = &mut self.part;
        p.s0 = h.syms.len().min(crate::dict::SHARED0 as usize) as Sym;
        p.f0 = h.funcs_len();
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
            let (ex, f, stop, comes, run) = (self.ex.clone(), fault.clone(), stop.clone(), comes.clone(), self.run.clone());
            std::thread::spawn(move || {
                let mut seq = 1 + lane;
                let mut nap = std::time::Duration::from_millis(1);
                while !stop.load(Relaxed) {
                    match ex.get(&format!("run/{run}/{j}/{seq}")) {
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
        Link { out: Mutex::new(out), inbox: Mutex::new(inbox), stop, fault }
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

    /// The round's page of this node: the facts `ids`, a term born in the pass by its content.
    fn encode(&self, h: &Heap, store: &Store, ids: &[FactId]) -> Vec<u8> {
        let mut table: Vec<u8> = Vec::new();
        let mut n_table = 0u32;
        let mut seen: FxMap<u64, u64> = FxMap::default();
        let mut facts: Vec<u8> = Vec::with_capacity(ids.len() * 40);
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
        for &id in ids {
            let r = store.rec(id);
            let args = store.args(id);
            facts.extend_from_slice(&(args.len() as u32).to_le_bytes());
            for t in [Term::atom(r.rel), Term::atom(r.persp)].into_iter().chain(args.iter().copied()) {
                let x = put(&self.part, h, t, &mut table, &mut n_table, &mut seen);
                facts.extend_from_slice(&x.to_le_bytes());
            }
        }
        let mut out = Vec::with_capacity(36 + table.len() + facts.len());
        out.extend_from_slice(b"RX2\0");
        out.extend_from_slice(&self.digest.to_le_bytes());
        out.extend_from_slice(&self.phase.to_le_bytes());
        out.extend_from_slice(&n_table.to_le_bytes());
        out.extend_from_slice(&(table.len() as u64).to_le_bytes());
        out.extend_from_slice(&(ids.len() as u32).to_le_bytes());
        out.extend_from_slice(&table);
        out.extend_from_slice(&facts);
        out
    }

    /// Another node's page as facts of this heap: (relation, book, arguments).
    fn decode(&self, h: &mut Heap, b: &[u8], from: u32) -> Result<Vec<(Sym, Sym, Vec<Term>)>, String> {
        let bad = || format!("the page of node {from} is damaged");
        let mut at = 0usize;
        let mut take = |n: usize| -> Result<&[u8], String> {
            let s = b.get(at..at + n).ok_or_else(bad)?;
            at += n;
            Ok(s)
        };
        if take(4)? != b"RX2\0" {
            return Err(bad());
        }
        let u64_of = |s: &[u8]| u64::from_le_bytes(s.try_into().unwrap());
        let u32_of = |s: &[u8]| u32::from_le_bytes(s.try_into().unwrap());
        let digest = u64_of(take(8)?);
        if digest != self.digest {
            return Err(format!("node {from} began the pass with other names or terms than node {}: the nodes loaded different worlds, or loaded them in another order", self.node));
        }
        let _phase = take(8)?;
        let n_table = u32_of(take(4)?);
        let _ = u64_of(take(8)?);
        let n_facts = u32_of(take(4)?);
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
        let mut out = Vec::with_capacity(n_facts as usize);
        for _ in 0..n_facts {
            let n = u32_of(take(4)?) as usize;
            let rel = term(u64_of(take(8)?), &table)?.as_atom().ok_or_else(bad)?;
            let persp = term(u64_of(take(8)?), &table)?.as_atom().ok_or_else(bad)?;
            let mut args = Vec::with_capacity(n);
            for _ in 0..n {
                args.push(term(u64_of(take(8)?), &table)?);
            }
            out.push((rel, persp, args));
        }
        Ok(out)
    }
}

/// The pages given or taken at once, of each node.
const LANES: u64 = 2;

fn phase_of(b: &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(12..20)?.try_into().ok()?))
}

impl Eval {
    /// The end of a round on several nodes: this node's conclusions `news` given as its page, and the others' pages
    /// come so far put beside its facts, those new here noted as news.
    pub(super) fn dist_round(&mut self, news: &mut Front) -> Result<(), Halt> {
        let Some(mut d) = self.dist.take() else { return Ok(()) };
        let done = self.dist_give(&mut d, news).and_then(|_| self.dist_take(&mut d, news, false));
        self.dist = Some(d);
        done.map(|_| ()).map_err(|e| Halt::Bug(format!("the nodes could not meet: {e}")))
    }

    /// The others' pages come since, as news; with `wait`, until one comes or a short while has gone. Whether one came.
    pub(super) fn dist_news(&mut self, news: &mut Front, wait: bool) -> Result<bool, Halt> {
        let Some(mut d) = self.dist.take() else { return Ok(false) };
        let done = self.dist_take(&mut d, news, wait);
        self.dist = Some(d);
        done.map_err(|e| Halt::Bug(format!("the nodes could not meet: {e}")))
    }

    /// With nothing left here: whether every node has nothing left and every page given was taken, the phase then over.
    pub(super) fn dist_settled(&mut self) -> Result<bool, Halt> {
        let Some(mut d) = self.dist.take() else { return Ok(true) };
        let done = d.settled();
        self.dist = Some(d);
        done.map_err(|e| Halt::Bug(format!("the nodes could not meet: {e}")))
    }

    fn dist_give(&mut self, d: &mut Dist, news: &Front) -> Result<(), String> {
        // (the kernel's ledgers of a firing, `derived_by`, stay with the node that fired, as its witnesses do)
        let mut ids: Vec<FactId> = news.keys.iter().copied().filter(|&id| !is_kernel_ledger(&self.h, self.store.rec(id).persp)).collect();
        d.said.kept += news.keys.len() as u64 - ids.len() as u64;
        d.said.pass_ms = d.began.map_or(0, |t| t.elapsed().as_millis() as u64);
        d.said.rounds += 1;
        if ids.is_empty() {
            return Ok(());
        }
        ids.sort_unstable();
        let page = d.encode(&self.h, &self.store, &ids);
        d.seq += 1;
        d.given += 1;
        d.said.sent += ids.len() as u64;
        d.said.bytes += page.len() as u64;
        d.give(format!("run/{}/{}/{}", d.run, d.node, d.seq), page)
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
            if phase_of(&b) == Some(d.phase) {
                pages.push((j, b));
            } else {
                d.later[j as usize].push_back(b);
            }
        }
        d.said.talk_ms += t.elapsed().as_millis() as u64;
        let t = std::time::Instant::now();
        let came = !pages.is_empty();
        for (j, page) in pages {
            d.taken[j as usize] += 1;
            d.said.bytes += page.len() as u64;
            for (rel, persp, args) in d.decode(&mut self.h, &page, j)? {
                // (a relation read only where an order splits is read here by the facts this node meets, whoever made them)
                if d.whole.as_ref().is_some_and(|w| !w.contains(&rel)) && !d.part.owns(&self.h, args.first().copied().unwrap_or(Term::atom(persp))) {
                    d.said.left += 1;
                    continue;
                }
                let (id, is_new) = self.store.put(&self.h, rel, persp, &args, F_TICK);
                if is_new {
                    news.note(rel, id);
                    d.said.taken += 1;
                }
            }
        }
        d.said.take_ms += t.elapsed().as_millis() as u64;
        Ok(came)
    }
}

impl Dist {
    /// This node's word for the phase: how many pages it gave, and took of each node.
    fn word(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(16 + 8 * self.n as usize);
        b.extend_from_slice(&self.word.to_le_bytes());
        b.extend_from_slice(&self.given.to_le_bytes());
        for t in &self.taken {
            b.extend_from_slice(&t.to_le_bytes());
        }
        b
    }

    fn settled(&mut self) -> Result<bool, String> {
        let t = std::time::Instant::now();
        let now = (self.given, self.taken.clone());
        if self.said_at.as_ref() != Some(&now) {
            self.word += 1;
            self.said_at = Some(now);
            // (put here, not by the lanes: two lanes could land an older word over a newer one)
            self.ex.put(&format!("run/{}/m/{}/{}", self.run, self.phase, self.node), &self.word())?;
        }
        let read = || -> Result<Option<Vec<(u64, u64, Vec<u64>)>>, String> {
            let ex = &*self.ex;
            let keys: Vec<String> = (0..self.n).filter(|&j| j != self.node).map(|j| format!("run/{}/m/{}/{}", self.run, self.phase, j)).collect();
            let words: Vec<Result<Option<Vec<u8>>, String>> = std::thread::scope(|sc| {
                let hs: Vec<_> = keys.iter().map(|k| sc.spawn(move || ex.get(k))).collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            let mut all = Vec::with_capacity(self.n as usize);
            let mut words = words.into_iter();
            for j in 0..self.n {
                if j == self.node {
                    all.push((self.word, self.given, self.taken.clone()));
                    continue;
                }
                let Some(b) = words.next().unwrap()? else { return Ok(None) };
                let u = |k: usize| b.get(k * 8..k * 8 + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap()));
                let bad = || format!("the word of node {j} is damaged");
                let taken = (0..self.n as usize).map(|k| u(2 + k).ok_or_else(bad)).collect::<Result<Vec<u64>, String>>()?;
                all.push((u(0).ok_or_else(bad)?, u(1).ok_or_else(bad)?, taken));
            }
            Ok(Some(all))
        };
        let whole = |all: &[(u64, u64, Vec<u64>)]| (0..all.len()).all(|i| (0..all.len()).all(|j| i == j || all[i].2[j] == all[j].1));
        let first = read()?;
        let done = match &first {
            Some(a) if whole(a) => read()?.is_some_and(|b| b.iter().zip(a).all(|(x, y)| x.0 == y.0)),
            _ => false,
        };
        self.said.talk_ms += t.elapsed().as_millis() as u64;
        if done {
            self.said.phases += 1;
            self.phase += 1;
            self.given = 0;
            self.taken.iter_mut().for_each(|t| *t = 0);
            self.said_at = None;
        }
        Ok(done)
    }
}
