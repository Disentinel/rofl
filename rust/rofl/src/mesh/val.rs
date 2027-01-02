//! A value is named by what it is: an integer by itself, a name, a string or a compound term by the hash of its
//! content. No counter is shared, so any thread or node names the same value the same way.

use crate::mesh::HashMap;
use std::sync::{Mutex, OnceLock, RwLock};

pub type Val = u64;

const ATOM: u64 = 1;
const STR: u64 = 2;
pub const FUNC: u64 = 3;
const INT: u64 = 4;

/// A relation's name and its book, of `rel[book]`; `rel` alone is of `main`.
pub fn book_of(name: &str) -> (&str, &str) {
    name.split_once('[').map_or((name, "main"), |(r, b)| (r, b.trim_end_matches(']')))
}

/// Two sorted runs as one.
pub fn merged(a: &[[u64; 2]], b: &[[u64; 2]], mut out: Vec<[u64; 2]>) -> Vec<[u64; 2]> {
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            out.push(a[i]);
            i += 1;
        } else {
            out.push(b[j]);
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

#[inline]
pub fn mix(h: u64, v: u64) -> u64 {
    // the shift carries the high bits a multiply leaves alone down, so the next word cannot cancel them
    let x = (h.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
    x ^ (x >> 29)
}

#[inline]
pub fn fin(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}

pub fn hash_row(seed: u64, row: &[Val]) -> u64 {
    fin(row.iter().fold(seed, |h, v| mix(h, *v)))
}

fn hash_bytes(tag: u64, s: &[u8]) -> u64 {
    let mut h = tag;
    for c in s.chunks(8) {
        let mut w = [0u8; 8];
        w[..c.len()].copy_from_slice(c);
        h = fin(mix(h, u64::from_le_bytes(w)));
    }
    fin(mix(h, s.len() as u64))
}

/// The homes there are. Two values of one home differ in what a value has beside its home alone, so a home more is a bit
/// less there: with 65536 of them 44 bits were left, and the nodes and terms of one bundle of 3.7 MB met in them
/// (yarnpkg/berry, `two values share the hash`). Of these 52 are left, 0.1 % for the 3 M values of such a file.
pub const HOMES: usize = 1 << HOME_BITS;
const HOME_BITS: u32 = 8;
const REST: u32 = 60 - HOME_BITS;

/// A hash with the home of what it names in it: the top of the value marks it, and `HOME_BITS` under the mark say it.
fn homed(h: u64, home: Option<u64>) -> u64 {
    match home {
        Some(m) => (h & ((1 << REST) - 1)) | (m & (HOMES as u64 - 1)) << REST | 1 << 60,
        None => h & !(1 << 60),
    }
}

/// The home of a value: of a scanner's node its file's, of a term its first argument's; a world on several
/// processes keeps what one home names together.
#[inline]
pub fn home(v: Val) -> Option<u64> {
    (matches!(v & 7, ATOM | FUNC) && v >> 63 == 1).then_some((v >> (REST + 3)) & (HOMES as u64 - 1))
}

#[inline]
pub fn int(v: i64) -> Val {
    ((v as u64) << 3) | INT
}

#[inline]
pub fn as_int(v: Val) -> Option<i64> {
    (v & 7 == INT).then_some((v as i64) >> 3)
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Entry {
    Atom(String),
    Str(String),
    Func(Val, Vec<Val>),
}

const SHARDS: usize = 64;

/// A term as a thread keeps it by it: its value, its name, how many arguments, the arguments.
type Near = (Val, Val, usize, [Val; NEAR_ARGS]);
const NEAR_ARGS: usize = 4;
const NEAR: usize = 1 << 14;
thread_local! {
    /// THE TERMS A THREAD MADE OR TOOK APART LAST, a place for each by its hash: what a value names never changes, so
    /// they are read here without the dictionary's lock, and without its disk.
    static LAST: std::cell::RefCell<Vec<Near>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn near(v: Val) -> Option<Near> {
    LAST.with_borrow(|l| l.get(fin(v) as usize >> 8 & (NEAR - 1)).copied()).filter(|e| e.0 == v)
}

fn keep_near(v: Val, name: Val, args: &[Val]) {
    if args.len() <= NEAR_ARGS {
        LAST.with_borrow_mut(|l| {
            if l.is_empty() {
                l.resize(NEAR, Near::default());
            }
            let e = &mut l[fin(v) as usize >> 8 & (NEAR - 1)];
            (e.0, e.1, e.2) = (v, name, args.len());
            e.3[..args.len()].copy_from_slice(args);
        });
    }
}

/// While on, each value this process comes to know is noted, for the processes of the world that may not know it:
/// with the process it came from, or `OWN` for one made here.
pub static LOGGING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static LOG: Mutex<Vec<(Val, u32)>> = Mutex::new(Vec::new());
/// A value made here, as the log has it.
pub const OWN: u32 = u32::MAX;
/// A value defined that no process is to be told of: what a process gathers at the end, an image read.
const SILENT: u32 = u32::MAX - 1;
thread_local! {
    static FROM: std::cell::Cell<u32> = const { std::cell::Cell::new(OWN) };
}

pub struct Dict(Vec<Mutex<Shard>>);

/// A value as a shard holds it, read where it lies. A text is the letter and the file a scanner's node names first, where
/// it is one, and the rest.
enum Seen<'a> {
    Func(Val, &'a [Val]),
    Text(u64, &'a [u8]),
    Node([u8; NODE_HEAD], [u8; 5], &'a [u8]),
}

/// A scanner's node: a letter, the sixteen hex digits of its file, `_`.
const NODE_HEAD: usize = 18;
const NODE: u64 = 5;

/// The file of a node's name, where it is written as `Seen::Node` gives it back: its sixteen digits as one word.
fn file_of(b: &[u8]) -> Option<u64> {
    if b.len() < NODE_HEAD || b.len() > NODE_HEAD + 255 || !b[0].is_ascii_lowercase() || b[NODE_HEAD - 1] != b'_' {
        return None;
    }
    b[1..NODE_HEAD - 1].iter().try_fold(0u64, |x, &c| Some(x << 4 | match c { b'0'..=b'9' => c - b'0', b'a'..=b'f' => c - b'a' + 10, _ => return None } as u64))
}

/// Bytes as words, the last filled up with zeros.
fn words_of(b: &[u8]) -> impl Iterator<Item = u64> + '_ {
    b.chunks(8).map(|c| {
        let mut w = [0u8; 8];
        w[..c.len()].copy_from_slice(c);
        u64::from_le_bytes(w)
    })
}

impl Seen<'_> {
    fn text(&self) -> Option<String> {
        let b = match self {
            Seen::Func(..) => return None,
            Seen::Text(_, b) => b.to_vec(),
            Seen::Node(head, five, b) => [&head[..], &five[..five.len().min(five.iter().position(|&c| c == 0).unwrap_or(5))], b].concat(),
        };
        Some(String::from_utf8(b).expect("a text the dictionary wrote"))
    }

    fn entry(&self) -> Entry {
        match self {
            Seen::Func(n, a) => Entry::Func(*n, a.to_vec()),
            Seen::Text(STR, _) => Entry::Str(self.text().unwrap()),
            _ => Entry::Atom(self.text().unwrap()),
        }
    }

    /// Whether it is `e`.
    fn is(&self, e: &New) -> bool {
        match (self, e) {
            (Seen::Func(n, a), New::Func(m, b)) => n == m && a == b,
            (Seen::Text(k, a), New::Text(l, b)) => k == l && *a == b.as_bytes(),
            (Seen::Node(head, five, b), New::Text(ATOM, s)) => {
                let s = s.as_bytes();
                let n = five.iter().position(|&c| c == 0).unwrap_or(5);
                s.len() == NODE_HEAD + n + b.len() && s[..NODE_HEAD] == *head && s[NODE_HEAD..NODE_HEAD + n] == five[..n] && s[NODE_HEAD + n..] == **b
            }
            _ => false,
        }
    }

    /// The value it is, which is made of nothing else.
    fn value(&self) -> Val {
        match self {
            Seen::Func(n, a) => func_val(*n, a),
            Seen::Text(STR, b) => (hash_bytes(STR, b) << 3) | STR,
            _ => atom_val(self.text().unwrap().as_bytes()),
        }
    }

    /// The words that make it again, as `Dict::encode` writes them, without its value.
    fn encode(&self, out: &mut Vec<u64>) {
        match self {
            Seen::Func(n, a) => {
                out.push((a.len() as u64) << 3 | FUNC);
                out.push(*n);
                out.extend_from_slice(a);
            }
            _ => {
                let s = self.text().unwrap();
                let k = if matches!(self, Seen::Text(STR, _)) { STR } else { ATOM };
                out.push((s.len() as u64) << 3 | k);
                out.extend(words_of(s.as_bytes()));
            }
        }
    }
}

/// A value to be put in the dictionary.
#[derive(Debug)]
enum New<'a> {
    Func(Val, &'a [Val]),
    Text(u64, &'a str),
}

fn atom_val(b: &[u8]) -> Val {
    // a scanner's node, `n<16 hex digits of its file>_...`, keeps its file in its name: its home
    let home = (b.len() > 18 && b[0].is_ascii_lowercase() && b[17] == b'_' && b[1..17].iter().all(u8::is_ascii_hexdigit)).then(|| hash_bytes(ATOM, &b[..17]));
    (homed(hash_bytes(ATOM, b), home) << 3) | ATOM
}

fn func_val(name: Val, args: &[Val]) -> Val {
    let h = fin(args.iter().fold(mix(FUNC, name), |h, v| mix(h, *v)));
    (homed(h, args.first().and_then(|a| home(*a))) << 3) | FUNC
}

/// A SHARD OF THE DICTIONARY: its values one after the other in `words`, each its kind and length and, after them, a
/// term's arguments or a text's bytes; the value itself is not written, for it is the hash of these. A value is found
/// by half of its hash, which the table holds beside its place, so that the table grows without reading them. Past the
/// memory wall the words go to disk a block at a time, and the table stays.
#[derive(Default)]
pub struct Shard {
    at: crate::mesh::dense::Dense<u64>,
    blocks: Vec<Vec<u64>>,
    /// The blocks moved to disk, and the values in them.
    cold: (usize, usize),
    /// The names of terms, numbered here.
    names: Vec<Val>,
    numbers: HashMap<Val, u32>,
}

/// The words of a block: the first are small, a longer value has one of its own.
const BLOCK: usize = 1 << BLOCK_BITS;
const BLOCK_BITS: u32 = 16;

/// The hash a shard's table knows `v` by. (the shard is told by the lowest bits)
#[inline]
fn short(v: Val) -> u64 {
    fin(v) & !0xffff_ffff
}

impl Shard {
    #[inline]
    fn read(&self, at: u32) -> Seen<'_> {
        let of = &self.blocks[(at >> BLOCK_BITS) as usize][at as usize & (BLOCK - 1)..];
        let h = of[0];
        match h & 7 {
            FUNC => Seen::Func(self.names[(h >> 32) as usize], &of[1..1 + (h >> 3) as usize % (1 << 29)]),
            NODE => {
                let mut head = [b'_'; NODE_HEAD];
                head[0] = (h >> 16) as u8;
                (0..16).for_each(|i| head[1 + i] = b"0123456789abcdef"[(of[1] >> (60 - 4 * i)) as usize & 15]);
                let five: [u8; 5] = std::array::from_fn(|i| (h >> (24 + 8 * i)) as u8);
                Seen::Node(head, five, &crate::mesh::image::bytes(&of[2..])[..(h >> 8) as usize & 255])
            }
            k => Seen::Text(k, &crate::mesh::image::bytes(&of[1..])[..(h >> 3) as usize]),
        }
    }

    /// The place of `v`.
    #[inline]
    fn place(&self, v: Val) -> Option<u32> {
        self.at.find(short(v), |&x| self.read(x as u32).value() == v).map(|x| x as u32)
    }

    /// The entry of `v`, read where it lies.
    #[inline]
    fn with<R>(&self, v: Val, f: impl FnOnce(&Seen) -> R) -> Option<R> {
        Some(f(&self.read(self.place(v)?)))
    }

    /// Whether `e`, whose value is `v`, is held. Another value of the same hash stops the run.
    fn holds(&self, v: Val, e: &New) -> bool {
        let is = |x: &u64| {
            let old = self.read(*x as u32);
            old.is(e) || old.value() == v && panic!("two values share the hash {v:#x}: {:?} and {e:?}", old.entry())
        };
        self.at.find(short(v), is).is_some()
    }

    fn put(&mut self, v: Val, e: &New) {
        let (head, body): ([u64; 2], Body) = match *e {
            New::Func(name, args) => {
                let of = &mut self.names;
                let n = *self.numbers.entry(name).or_insert_with(|| {
                    of.push(name);
                    of.len() as u32 - 1
                });
                ([(n as u64) << 32 | (args.len() as u64) << 3 | FUNC, 0], Body::Words(args))
            }
            New::Text(ATOM, s) if file_of(s.as_bytes()).is_some() && !s.as_bytes()[NODE_HEAD..].contains(&0) => {
                let b = s.as_bytes();
                let (five, rest) = b[NODE_HEAD..].split_at(5.min(b.len() - NODE_HEAD));
                let five = five.iter().enumerate().fold(0, |x, (i, &c)| x | (c as u64) << (24 + 8 * i));
                ([five | (b[0] as u64) << 16 | (rest.len() as u64) << 8 | NODE, file_of(b).unwrap()], Body::Bytes(rest))
            }
            New::Text(k, s) => ([(s.len() as u64) << 3 | k, 0], Body::Bytes(s.as_bytes())),
        };
        let heads = if head[0] & 7 == NODE { 2 } else { 1 };
        let need = heads + match body { Body::Words(w) => w.len(), Body::Bytes(b) => b.len().div_ceil(8) };
        if self.blocks.last().is_none_or(|b| b.len() + need > b.capacity().min(BLOCK)) {
            assert!(self.blocks.len() < 1 << (32 - BLOCK_BITS), "the dictionary is full");
            let room = (BLOCK >> 8usize.saturating_sub(self.blocks.len())).max(need);
            self.blocks.push(crate::arena::appended(|| Vec::with_capacity(room)));
        }
        let (k, of) = (self.blocks.len() - 1, self.blocks.last_mut().unwrap());
        let at = (k as u64) << BLOCK_BITS | of.len() as u64;
        of.extend_from_slice(&head[..heads]);
        match body {
            Body::Words(w) => of.extend_from_slice(w),
            Body::Bytes(b) => of.extend(words_of(b)),
        }
        self.at.insert(short(v) | at);
    }

    /// Every value it holds.
    fn each(&self) -> impl Iterator<Item = Seen<'_>> + '_ {
        self.at.iter().map(|x| self.read(x as u32))
    }

    /// Its full blocks moved to disk, where they are `min` words or more: how many values went with them.
    fn freeze(&mut self, min: usize) -> usize {
        let full = self.blocks.len().saturating_sub(1);
        if full <= self.cold.0 || self.blocks[self.cold.0..full].iter().map(Vec::len).sum::<usize>() < min {
            return 0;
        }
        for b in &mut self.blocks[self.cold.0..full] {
            let mut to = crate::arena::appended(|| Vec::with_capacity(b.len()));
            to.extend_from_slice(b);
            *b = to;
        }
        let was = self.cold.1;
        self.cold = (full, self.at.iter().filter(|&x| ((x as u32) >> BLOCK_BITS) < full as u32).count());
        self.cold.1 - was
    }
}

enum Body<'a> {
    Words(&'a [u64]),
    Bytes(&'a [u8]),
}

/// Where values not yet defined are found (`Dict::lazily`).
#[allow(clippy::type_complexity)]
static LAZY: RwLock<Vec<Box<dyn Fn(Val) -> Option<Vec<u64>> + Send + Sync>>> = RwLock::new(Vec::new());

pub fn dict() -> &'static Dict {
    static D: OnceLock<Dict> = OnceLock::new();
    D.get_or_init(|| Dict((0..SHARDS).map(|_| Mutex::new(Shard::default())).collect()))
}

/// A filter of the terms named `$unk` or `$by`, the labels' names: a term not in it is surely no label, found
/// without the dictionary's lock.
static LABELS: [std::sync::atomic::AtomicU64; LABEL_BITS / 64] = [const { std::sync::atomic::AtomicU64::new(0) }; LABEL_BITS / 64];
/// A world of code says hundreds of thousands of labels: a megabyte of it tells most other terms from them.
const LABEL_BITS: usize = 1 << 23;

fn label_names() -> &'static [Val; 2] {
    static N: OnceLock<[Val; 2]> = OnceLock::new();
    // as `atom` names them: neither name is a scanner's node, so neither has a home
    N.get_or_init(|| ["$unk", "$by"].map(|s| (homed(hash_bytes(ATOM, s.as_bytes()), None) << 3) | ATOM))
}

/// Whether `v` may be a term named as a label is: false surely means not.
#[inline]
pub fn maybe_label(v: Val) -> bool {
    let b = (fin(v) >> 20) as usize & (LABEL_BITS - 1);
    LABELS[b / 64].load(std::sync::atomic::Ordering::Relaxed) >> (b % 64) & 1 == 1
}

impl Dict {
    fn put(&self, v: Val, e: New) -> Val {
        if let New::Func(n, _) = &e {
            if label_names().contains(n) {
                let b = (fin(v) >> 20) as usize & (LABEL_BITS - 1);
                LABELS[b / 64].fetch_or(1 << (b % 64), std::sync::atomic::Ordering::Relaxed);
            }
        }
        let mut m = self.0[(fin(v) as usize) % SHARDS].lock().unwrap();
        if !m.holds(v, &e) {
            // (nor does it share it with one of a world read in place)
            let old = LAZY.read().unwrap().iter().find_map(|f| f(v));
            m.put(v, &e);
            if let Some(old) = old {
                let mut new = vec![v];
                m.with(v, |e| e.encode(&mut new));
                assert!(old == new, "two values share the hash {v:#x}: one of the kept world and {e:?}");
            }
            // noted before the shard is let go: a value another thread finds here is in the log already, so the
            // rows it sends with it are told of it (noted after, a thread that found the value first sent rows
            // naming it to a process that was never told). The order is the shard, then the log: a process
            // telling its values copies the log and lets it go before it reads the shards.
            let from = FROM.with(|q| q.get());
            if LOGGING.load(std::sync::atomic::Ordering::Relaxed) && from != SILENT {
                LOG.lock().unwrap().push((v, from));
            }
        }
        v
    }

    /// The words that make `v` again in another process: its tag and length, then its text or its name and
    /// arguments.
    pub fn encode(&self, v: Val, out: &mut Vec<u64>) {
        // (a value only a kept world holds is copied from there, not defined here)
        let here = |e: &Seen| {
            out.push(v);
            e.encode(out);
        };
        if self.0[(fin(v) as usize) % SHARDS].lock().unwrap().with(v, here).is_none() {
            out.extend(LAZY.read().unwrap().iter().find_map(|f| f(v)).unwrap_or_default());
        }
    }

    /// The words every value held takes written, at the least: itself, its tag and one of its text or arguments.
    pub fn least_words(&self) -> u64 {
        self.0.iter().map(|m| m.lock().unwrap()).map(|m| m.at.len() as u64 * 3).sum()
    }

    /// Every value held, as `encode` writes it, handed to `put` a shard at a time: the whole dictionary written
    /// without a copy of it (mesh/checkpoint.rs).
    pub fn put_all(&self, put: &mut dyn FnMut(&[u64])) {
        let mut buf = Vec::new();
        for m in &self.0 {
            let m = m.lock().unwrap();
            for e in m.each() {
                buf.push(e.value());
                e.encode(&mut buf);
                if buf.len() >= 1 << 16 {
                    put(&buf);
                    buf.clear();
                }
            }
        }
        put(&buf);
    }
}

/// How many words follow a value's number where the first of them is `h`, and whether they name other values.
pub fn span(h: u64) -> (usize, bool) {
    let n = (h >> 3) as usize;
    if h & 7 == FUNC { (2 + n, true) } else { (1 + n.div_ceil(8), false) }
}

impl Dict {
    /// The values another process made, as `encode` wrote them; no process is told of them from here.
    pub fn define(&self, words: &[u64]) {
        self.define_from(words, SILENT)
    }

    /// The values process `from` told this one of, as `encode` wrote them. Those new here are noted as from it: a
    /// row naming one may go on to a third process, which `from` never told, and this process tells it then.
    pub fn define_from(&self, words: &[u64], from: u32) {
        // (a long table is defined on threads, cut where a value starts)
        let parts = crate::engine::cores().min(8);
        if parts == 1 || words.len() < 1 << 16 {
            return self.define_run(words, from);
        }
        let (step, mut cuts, mut i) = (words.len() / parts, vec![0], 0);
        while i + 1 < words.len() {
            if i >= cuts[cuts.len() - 1] + step {
                cuts.push(i);
            }
            i += 1 + span(words[i + 1]).0;
        }
        cuts.push(words.len());
        std::thread::scope(|sc| {
            for w in cuts.windows(2) {
                let part = &words[w[0]..w[1].min(words.len())];
                sc.spawn(move || self.define_run(part, from));
            }
        });
    }

    fn define_run(&self, words: &[u64], from: u32) {
        FROM.with(|q| q.set(from));
        let mut i = 0;
        while i + 1 < words.len() {
            let (v, h) = (words[i], words[i + 1]);
            let n = (h >> 3) as usize;
            i += 2;
            let made = match h & 7 {
                FUNC => {
                    let r = self.func(words[i], &words[i + 1..i + 1 + n]);
                    i += 1 + n;
                    r
                }
                k => {
                    let nw = n.div_ceil(8);
                    let bytes: Vec<u8> = words[i..i + nw].iter().flat_map(|w| w.to_le_bytes()).take(n).collect();
                    i += nw;
                    let s = String::from_utf8(bytes).expect("a text another process made");
                    if k == ATOM { self.atom(&s) } else { self.str(&s) }
                }
            };
            assert_eq!(made, v, "a value another process made names another value here");
        }
        FROM.with(|q| q.set(OWN));
    }

    pub fn get(&self, v: Val) -> Option<Entry> {
        self.held(v, |e| e.entry())
    }

    /// `f` of the value `v`. One of a world read from disk is defined when it is first asked for (mesh/image.rs).
    fn held<R>(&self, v: Val, mut f: impl FnMut(&Seen) -> R) -> Option<R> {
        let at = &self.0[(fin(v) as usize) % SHARDS];
        let here = at.lock().unwrap().with(v, &mut f);
        here.or_else(|| {
            let words = LAZY.read().unwrap().iter().find_map(|find| find(v))?;
            self.define(&words);
            at.lock().unwrap().with(v, &mut f)
        })
    }

    /// `find` asked for a value this process does not hold: the words `encode` wrote of it, where it has them.
    pub fn lazily(&self, find: Box<dyn Fn(Val) -> Option<Vec<u64>> + Send + Sync>) {
        LAZY.write().unwrap().push(find);
    }

    /// Whether a world read in place names labels, which `maybe_label` tells without reading a value.
    pub fn lazy_labels(&self) -> bool {
        label_names().iter().any(|&n| LAZY.read().unwrap().iter().any(|f| f(n).is_some()))
    }

    /// The values of every shard moved to disk where a shard holds `min` or more (`spill`): how many moved.
    pub fn freeze(&self, min: usize) -> usize {
        self.0.iter().map(|m| m.lock().unwrap().freeze(min)).sum()
    }

    /// How many values are held, in the heap and on disk.
    pub fn len(&self) -> (usize, usize) {
        self.0.iter().map(|m| {
            let m = m.lock().unwrap();
            (m.at.len() - m.cold.1, m.cold.1)
        }).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    }

    /// Bytes it takes, in the heap and on disk.
    pub fn bytes(&self) -> (usize, usize) {
        self.0.iter().map(|m| {
            let m = m.lock().unwrap();
            let words = |of: &[Vec<u64>]| of.iter().map(|b| b.capacity() * 8).sum::<usize>();
            (m.at.bytes() + words(&m.blocks[m.cold.0..]), words(&m.blocks[..m.cold.0]))
        }).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    }

    pub fn atom(&self, s: &str) -> Val {
        self.put(atom_val(s.as_bytes()), New::Text(ATOM, s))
    }

    pub fn str(&self, s: &str) -> Val {
        self.put((hash_bytes(STR, s.as_bytes()) << 3) | STR, New::Text(STR, s))
    }

    pub fn list(&self, vs: &[Val]) -> Val {
        vs.iter().rev().fold(self.atom("$nil"), |l, &v| self.func(self.atom("$cons"), &[v, l]))
    }

    /// `$fact(Rel, Book, Args)`, the fact `row` of the relation `name` (`rel[book]`).
    pub fn fact(&self, name: &str, row: &[Val]) -> Val {
        let (rel, book) = book_of(name);
        self.func(self.atom("$fact"), &[self.atom(rel), self.atom(book), self.list(row)])
    }

    pub fn func(&self, name: Val, args: &[Val]) -> Val {
        let v = func_val(name, args);
        if near(v).is_some_and(|(_, n, k, a)| n == name && a[..k] == *args) {
            return v;
        }
        self.put(v, New::Func(name, args));
        keep_near(v, name, args);
        v
    }

    /// Whether one of `vs` is a term nested deeper than `most`: read a level at a time, each term once a level.
    pub fn nested_past(&self, mut vs: Vec<Val>, most: usize) -> bool {
        for _ in 0..most {
            vs = vs.into_iter().flat_map(|v| self.args_of(v)).collect();
            vs.sort_unstable();
            vs.dedup();
            if vs.is_empty() {
                return false;
            }
        }
        vs.into_iter().any(is_func)
    }

    /// The name of term `v`, None if it is no term held.
    pub fn name_of(&self, v: Val) -> Option<Val> {
        if let Some((_, n, ..)) = near(v) {
            return Some(n);
        }
        self.held(v, |e| match e {
            Seen::Func(n, _) => Some(*n),
            _ => None,
        })?
    }

    /// The name of term `v` and how many arguments it has, its arguments written to the front of `out`; None if
    /// `v` is no term held or has more arguments than `out` holds.
    pub fn func_into(&self, v: Val, out: &mut [Val]) -> Option<(Val, usize)> {
        if let Some((_, n, k, a)) = near(v).filter(|e| e.2 <= out.len()) {
            out[..k].copy_from_slice(&a[..k]);
            return Some((n, k));
        }
        let found = self.held(v, |e| match e {
            Seen::Func(n, a) if a.len() <= out.len() => {
                out[..a.len()].copy_from_slice(a);
                Some((*n, a.len()))
            }
            _ => None,
        })?;
        if let Some((n, k)) = found {
            keep_near(v, n, &out[..k]);
        }
        found
    }

    pub fn text(&self, v: Val) -> Option<String> {
        self.held(v, |e| e.text())?
    }

    pub fn show(&self, v: Val, out: &mut String) {
        self.show_sep(v, out, ", ", |_| None)
    }

    /// The term as the engine keys it: no space after a comma.
    pub fn canon(&self, v: Val, out: &mut String) {
        self.show_sep(v, out, ",", |_| None)
    }

    /// `canon` where `said` knows the text of some terms: a part of `v` it knows is copied from there.
    pub fn canon_from<'a>(&self, v: Val, out: &mut String, said: impl Fn(Val) -> Option<&'a str>) {
        self.show_sep(v, out, ",", said)
    }

    fn show_sep<'a>(&self, v: Val, out: &mut String, sep: &str, said: impl Fn(Val) -> Option<&'a str>) {
        crate::walk::write(v, out, sep, |v, out| {
            if let Some(t) = is_func(v).then(|| said(v)).flatten() {
                out.push_str(t);
                return None;
            }
            if let Some(i) = as_int(v) {
                out.push_str(&i.to_string());
                return None;
            }
            match self.get(v) {
                Some(Entry::Atom(s)) => out.push_str(&s),
                Some(Entry::Str(s)) => crate::term::json_string(&s, out),
                Some(Entry::Func(n, args)) => {
                    self.show(n, out);
                    return Some(args.into_iter());
                }
                None => out.push_str(&format!("?{v:#x}")),
            }
            None
        })
    }

    /// The arguments of `v`, a term held; none of anything else.
    pub fn args_of(&self, v: Val) -> Vec<Val> {
        if !is_func(v) {
            return Vec::new();
        }
        self.held(v, |e| match e {
            Seen::Func(_, a) => a.to_vec(),
            _ => Vec::new(),
        }).unwrap_or_default()
    }

    /// What a `walk::fold` that maps a value's leaves reads of `v`.
    pub fn parts(&self, v: Val) -> crate::walk::Node<Val, Val, Val> {
        match self.get(v) {
            Some(Entry::Func(n, args)) => crate::walk::Node::In(n, args),
            _ => crate::walk::Node::Is(v),
        }
    }
}

pub fn is_func(v: Val) -> bool {
    v & 7 == FUNC
}
pub fn is_str(v: Val) -> bool {
    v & 7 == STR
}
pub fn is_atom(v: Val) -> bool {
    v & 7 == ATOM
}

#[cfg(test)]
mod tests {
    /// Two nodes of the 914 000 of one bundle, whose hashes agree in 44 bits: a value holds more of a node than that.
    #[test]
    fn two_nodes_of_one_large_file_are_two_values() {
        let (a, b) = ("n7b6fbd8e7003f227_3olke9gc482ic", "n7b6fbd8e7003f227_h0gq14qunsrt3");
        let (x, y) = (super::dict().atom(a), super::dict().atom(b));
        assert_ne!(x, y);
        assert!(super::home(x).is_some() && super::home(x) == super::home(y));
    }

    /// Chains `f(f(...a))`, `f(f(..., a), a)` and lists of many leaves: the dictionary stops the run where two of its
    /// terms share a hash.
    #[test]
    fn terms_nested_deep_are_values_of_their_own() {
        let d = super::dict();
        let f = d.atom("nested");
        for leaf in 0..64 {
            let a = d.atom(&format!("leaf{leaf}"));
            let (mut one, mut two, mut list) = (a, a, d.atom("$nil"));
            for _ in 0..10_000 {
                (one, two, list) = (d.func(f, &[one]), d.func(f, &[two, a]), d.func(f, &[a, list]));
            }
            assert!(d.nested_past(vec![one], 9_999) && !d.nested_past(vec![one, two, list], 10_000));
        }
    }
}
