//! A WORLD MESH EVALUATED, KEPT ON DISK: the note of what it was kept from (kept.rs), every value its rows name, and
//! each relation's rows; a question over the same files is answered from it without evaluating again.
//!
//! The file is read in place (mapped): a question reads the rows of the relations it names and the values of the rows
//! it answers with, not the world. Each part carries the sum of its words, checked before the part is first read; what
//! says where the parts lie is summed too, and checked when the file is opened.

use super::ask::{Rows, Told};
use super::val;
use std::io::{Read, Write};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

const MAGIC: u64 = u64::from_le_bytes(*b"meshimgB");

/// Where values were placed, and of which relations.
const PLAN: [&str; 2] = ["site[fixpointplan]", "whole[fixpointplan]"];

enum Words {
    /// A world evaluated: each relation holds its own.
    None,
    /// The file, held while its rows are read in place.
    Map(memmap2::Mmap, #[allow(dead_code)] std::fs::File),
}

impl Words {
    fn all(&self) -> &[u64] {
        match self {
            Words::None => &[],
            // SAFETY: a map starts on a page, so on a word; its length is checked a multiple of 8 when it is made
            Words::Map(m, _) => unsafe { std::slice::from_raw_parts(m.as_ptr().cast::<u64>(), m.len() / 8) },
        }
    }
}

struct Rel {
    name: String,
    arity: usize,
    plain: bool,
    settled: bool,
    outside: bool,
    read_by: u64,
    n: usize,
    at: Range<usize>,
    /// Its rows, where the world was evaluated and not read from a file.
    own: super::store::Words,
    sum: Option<u64>,
    told: Told,
    whole: OnceLock<bool>,
}

impl Rel {
    fn rows<'a>(&'a self, all: &'a [u64]) -> &'a [u64] {
        if self.own.is_empty() { &all[self.at.clone()] } else { &self.own }
    }
}

/// A world read back: the note, whether it was asked under a cone, and each relation's name, arity, plainness, count
/// and rows.
pub struct Image {
    pub note: String,
    pub coned: bool,
    /// A change taken by delta made a history of a lattice (delta.rs, `ages`): nothing is explained through it.
    pub aged: bool,
    /// Its rules read the cells of its aggregates, and a world live says them of what it holds (warm::cells_apart).
    pub apart: bool,
    /// A wall stopped the world: only the relations told by a hash are whole, and it answers nothing.
    pub cut: bool,
    words: Arc<Words>,
    rels: Vec<Rel>,
    /// The workers' state, where the world was kept to be taken on by delta (mesh/resume.rs): its words and sum.
    state: (Range<usize>, Option<u64>),
    /// What each file of the world states of its facts (mesh/files.rs): the words, or where the file holds them, and
    /// their sum.
    files: (Vec<u64>, Range<usize>, u64),
    /// The values the file holds: their words, where the world was read from a file.
    vals: Option<Range<usize>>,
}

impl Image {
    /// The rows mesh derived, taken.
    pub fn of(prog: &super::plan::Program, mut results: Vec<super::store::Gathered>) -> Image {
        let plain: Vec<(bool, bool, bool, u64, Told)> = super::ask::rows(prog, &results).iter().map(|r| (r.plain, r.settled, r.outside, r.read_by, r.told)).collect();
        // (a lattice's closed values are its fin's: copied before the fin's own rows are taken)
        let mut copied: Vec<Option<super::store::Words>> = prog.rels.iter().enumerate().map(|(i, r)| r.fin.filter(|&f| f != i).map(|f| results[f].2.clone())).collect();
        let mut rels: Vec<Rel> = prog.rels.iter().enumerate().map(|(i, r)| {
            let n = results[r.fin.unwrap_or(i)].0;
            let own = copied[i].take().unwrap_or_else(|| std::mem::take(&mut results[i].2));
            Rel { name: r.name.clone(), arity: r.arity, plain: plain[i].0, settled: plain[i].1, outside: plain[i].2, read_by: plain[i].3, n, at: 0..0, own, sum: None, told: plain[i].4, whole: OnceLock::new() }
        }).collect();
        rels.extend(super::ask::unheld_calls(prog).map(|n| Rel { name: n.to_string(), arity: 0, plain: false, settled: false, outside: prog.coned.is_some(), read_by: 0, n: 0, at: 0..0, own: Default::default(), sum: None, told: Told::default(), whole: OnceLock::new() }));
        Image { note: String::new(), coned: prog.coned.is_some(), aged: false, apart: false, cut: false, words: Arc::new(Words::None), rels, state: (0..0, None), files: Default::default(), vals: None }
    }

    /// Its relations by name and arity, in the order the world held them.
    pub fn names(&self) -> impl Iterator<Item = (&str, usize)> {
        // (a call no rule makes is kept by its bare name, no relation of the program: `ask::unheld_calls`)
        self.rels.iter().filter(|r| r.name.contains(['[', '$', '@'])).map(|r| (r.name.as_str(), r.arity))
    }

    /// Whether a rule of the world reads the cells of its aggregates, or its lattices' members, as facts.
    pub fn reads_cells(&self) -> bool {
        use super::wfs::{CELLS, NOW};
        self.names().any(|(n, _)| CELLS[..NOW].iter().any(|c| c.0 == n))
    }

    /// Whether it holds the relation `name` whole, in every book of it that it knows.
    pub fn holds(&self, name: &str) -> bool {
        let mut of = self.rels.iter().filter(|r| r.name.split('[').next() == Some(name)).peekable();
        of.peek().is_some() && of.all(|r| !r.outside)
    }

    /// Whether a relation `name` of it has this many arguments.
    pub fn takes(&self, name: &str, arity: usize) -> bool {
        self.rels.iter().any(|r| r.arity == arity && r.name.split('[').next() == Some(name))
    }

    /// A relation the cone of `prog` reads that it does not hold as that cone reads it: left out by the cone it was
    /// kept under, or cut to what other readers match. One no rule concludes, unfolded where it is asked, holds no rows.
    pub fn lacks(&self, prog: &super::plan::Program) -> Option<&str> {
        let read = |i: usize| prog.coned.as_ref().is_none_or(|c| c[i]);
        let same = |i: usize, r: &Rel| r.read_by != 0 && prog.read_by.get(i) == Some(&r.read_by);
        let unfolded = |i: usize, r: &Rel| super::wn::unfolds(prog, r.name.split('[').next().unwrap_or(&r.name)) && !prog.rules.iter().any(|x| x.head.rel == i);
        self.rels.iter().take(prog.rels.len()).enumerate().find(|(i, r)| r.outside && read(*i) && !same(*i, r) && !unfolded(*i, r)).map(|x| x.1.name.as_str())
    }

    /// Whether the world has the relation `name` at all, held or left out by its cone.
    pub fn knows(&self, name: &str) -> bool {
        self.rels.iter().any(|r| r.name.split('[').next() == Some(name))
    }

    /// What its `r`-th relation was kept told by, where that is `name` of `arity`.
    pub fn told_by(&self, r: usize, name: &str, arity: usize) -> Told {
        self.rels.get(r).filter(|x| x.name == name && x.arity == arity).map_or_else(Told::default, |x| x.told)
    }

    pub fn name_at(&self, r: usize) -> &str {
        &self.rels[r].name
    }

    pub fn told_at(&self, r: usize) -> Told {
        self.rels.get(r).map_or_else(Told::default, |x| x.told)
    }

    /// The rows of its `r`-th relation.
    pub fn at(&self, r: usize) -> &[u64] {
        let r = &self.rels[r];
        let rows = r.rows(self.words.all());
        if let Some(s) = r.sum {
            // (a part the sum does not hold was damaged after it was written: what it says is not trusted)
            assert!(*r.whole.get_or_init(|| sum(rows) == s), "{}: the rows of {} are damaged: their bytes are not the ones written", self.note.lines().next().unwrap_or(""), r.name);
        }
        rows
    }

    /// How many rows its `r`-th relation holds.
    pub fn rows_at(&self, r: usize) -> usize {
        self.rels.get(r).map_or(0, |x| x.n)
    }

    /// The relations `keep` does not take are no more told by their hashes: a wall or an unknown left them less
    /// than their rules say.
    pub fn told(&mut self, keep: impl Fn(usize) -> bool) {
        self.rels.iter_mut().enumerate().filter(|(r, _)| !keep(*r)).for_each(|(_, x)| x.told = Told::default());
    }

    /// Of each relation, what a hole left unknown of it (`layers::unknown`).
    pub fn unknown(&mut self, of: impl Fn(usize) -> u64) {
        self.rels.iter_mut().enumerate().for_each(|(r, x)| x.told.unk = of(r));
    }

    /// How many rows the world holds of `rel`, in `persp` or every book; None where it holds no such relation.
    pub fn count(&self, rel: &str, persp: Option<&str>) -> Option<usize> {
        let of: Vec<_> = self.rels.iter().filter(|r| r.name.split_once('[').is_some_and(|(n, b)| n == rel && persp.is_none_or(|p| b.strip_suffix(']') == Some(p)))).collect();
        (!of.is_empty()).then(|| of.iter().map(|r| r.n).sum())
    }

    /// The relations of the world's own: plain rows, none of the kernel's (a `$` book, or a name `reserved` lists).
    pub fn own(&self) -> Vec<Rows<'_>> {
        let d = val::dict();
        let reserved: std::collections::HashSet<String> = self.rows_of(|n| n == "reserved[main]").iter().filter(|r| r.arity == 1).flat_map(|r| r.rows.iter().map(|&v| {
            let mut s = String::new();
            d.canon(v, &mut s);
            s
        })).collect();
        self.rows().into_iter().filter(|r| r.plain && !r.name.contains('$') && !reserved.contains(r.name.split('[').next().unwrap_or(r.name))).collect()
    }

    /// Every relation's rows.
    pub fn rows(&self) -> Vec<Rows<'_>> {
        self.rows_of(|_| true)
    }

    /// The rows of the relations whose name (with its book) `keep` takes; only those are read from the file.
    pub fn rows_of(&self, keep: impl Fn(&str) -> bool) -> Vec<Rows<'_>> {
        self.rels.iter().enumerate().filter(|(_, r)| keep(&r.name)).map(|(i, r)| {
            let rows = self.at(i);
            Rows { name: &r.name, arity: r.arity, plain: r.plain, settled: r.settled, outside: r.outside, read_by: r.read_by, n: r.n, rows, told: r.told }
        }).collect()
    }

    /// Whether the rows a question over `qs` reads are the ones written; why not.
    pub fn whole_for(&self, qs: &[&str]) -> Result<(), String> {
        // (which relations it reads is told by the rows of these)
        self.whole_of(|n| PLAN.contains(&n))?;
        self.whole_of(self.read_for(qs))
    }

    /// Whether the rows of the relations `keep` takes are the ones written; why not.
    pub fn whole_of(&self, keep: impl Fn(&str) -> bool) -> Result<(), String> {
        let all = self.words.all();
        let mut of: Vec<&Rel> = self.rels.iter().filter(|r| keep(&r.name)).collect();
        of.sort_by_key(|r| std::cmp::Reverse(r.at.len()));
        let whole = threads(of.len(), |i| of[i].sum.is_none_or(|s| *of[i].whole.get_or_init(|| sum(of[i].rows(all)) == s)));
        match whole.iter().position(|w| !w) {
            Some(i) => Err(format!("the file is damaged: the rows of {} are not the ones written", of[i].name)),
            None => Ok(()),
        }
    }

    /// The rows a question over the relations `qs` name reads: theirs in every book, what says the world was cut
    /// (`shrug`), and where values were placed (`site[fixpointplan]` and the relations it names), for its places.
    pub fn rows_for(&self, qs: &[&str]) -> Vec<Rows<'_>> {
        self.rows_of(self.read_for(qs))
    }

    fn read_for(&self, qs: &[&str]) -> impl Fn(&str) -> bool {
        let named = |n: &str| n.split('[').next().unwrap_or(n).to_string();
        let asked: std::collections::HashSet<String> = qs.iter().map(|q| named(q.split('(').next().unwrap_or(q).trim())).collect();
        let d = val::dict();
        let canon = |v: u64| {
            let mut s = String::new();
            d.canon(v, &mut s);
            s
        };
        let plan = self.rows_of(|n| PLAN.contains(&n));
        let sites: std::collections::HashSet<String> = plan.iter().filter(|r| r.arity == 2 || r.arity == 4)
            .flat_map(|r| r.rows.chunks(r.arity).map(|p| format!("{}[{}]", canon(p[r.arity - 2]), canon(p[r.arity - 1])))).collect();
        move |n: &str| n.starts_with("shrug[") || PLAN.contains(&n) || sites.contains(n) || asked.contains(&named(n))
    }

    /// The workers' state kept with the world (mesh/resume.rs); empty where it was kept without; None where its words
    /// are not the ones written.
    pub fn state(&self) -> Option<&[u64]> {
        let w = &self.words.all()[self.state.0.clone()];
        self.state.1.is_none_or(|s| sum(w) == s).then_some(w)
    }

    /// The workers' state as the file holds it and the sum it was written with, for a reader that checks it beside
    /// reading it.
    pub fn state_unchecked(&self) -> (&[u64], Option<u64>) {
        (&self.words.all()[self.state.0.clone()], self.state.1)
    }

    /// Whether it keeps its rows and no derivation.
    pub fn rows_alone(&self) -> bool {
        super::resume::is_rows(self.state_in_place())
    }

    /// The workers' state as the file holds it, read in place for the rest of the process and not checked whole:
    /// its parts carry their own sums (mesh/resume.rs `View`).
    pub fn state_in_place(&self) -> &'static [u64] {
        let words: &'static Arc<Words> = Box::leak(Box::new(Arc::clone(&self.words)));
        &words.all()[self.state.0.clone()]
    }

    /// Keep with it what its files state.
    pub fn stated(&mut self, words: Vec<u64>) {
        self.files.0 = words;
    }

    /// What its files state, to be written with it.
    pub fn files(&self) -> &[u64] {
        &self.files.0
    }

    /// What its files state, read in place for the rest of the process; None where it was kept without, or its words are
    /// not the ones written.
    pub fn files_in_place(&self) -> Option<super::files::Kept> {
        let words: &'static Arc<Words> = Box::leak(Box::new(Arc::clone(&self.words)));
        let ws = &words.all()[self.files.1.clone()];
        (sum(ws) == self.files.2).then(|| super::files::Kept::read(ws)).flatten()
    }

    /// The rows of its `r`-th relation where the file holds them, for the rest of the process: whether they are the ones
    /// written is seen when they are first read (`sound`).
    pub fn at_in_place(&self, r: usize) -> &'static [u64] {
        let words: &'static Arc<Words> = Box::leak(Box::new(Arc::clone(&self.words)));
        let (r, rows) = (&self.rels[r], &words.all()[self.rels[r].at.clone()]);
        if let (Some(sum), None, false) = (r.sum, r.whole.get(), rows.is_empty()) {
            UNREAD.write().unwrap().insert(rows.as_ptr() as usize, Arc::new((rows, sum, r.name.clone(), OnceLock::new())));
        }
        rows
    }

    /// The values of the file ready for a world evaluated on from it: each is read from the file when it is first asked
    /// for (whole vscode: all of them were 7 GB of the heap, then as much of the disk), but where it holds labels,
    /// which are told without a look at the value.
    pub fn define_labelled(&self) {
        if let Some(v) = self.vals.as_ref().filter(|_| val::dict().lazy_labels()) {
            if super::eval::trace() { eprintln!("every value of the file defined: it holds labels"); }
            val::dict().define(&self.words.all()[v.clone()]);
        }
    }
}

/// The words of the file of a world: its note, its values in the order of their numbers with an index of where each
/// starts, its rows, the workers' state where it was kept, and what its files state; each part with its sum, and one of
/// all that says where they lie and what they are.
pub fn encode(note: &str, coned: bool, aged: bool, rels: &[Rows], state: &[u64]) -> Vec<u64> {
    let mut out = parts(note, coned as u64 | (aged as u64) << 1, rels);
    let (told, files) = ([state.len() as u64, sum(state)], [0, sum(&[])]);
    out.extend([&told[..], state, &files[..]].map(std::borrow::Cow::Borrowed));
    out.concat()
}

/// The words of `encode` written at `path`, synced, the rows lent where they lie and the state handed over, then what each file states: a world
/// larger than the heap is written as it is held, never copied whole. The state goes as it is written, so its length
/// and its sum, which come before it, are put in their place last. The bytes written.
pub fn write(path: &str, img: &Image, state: super::resume::Given) -> std::io::Result<u64> {
    use std::io::Seek;
    let mut f = create(path)?;
    let mut at = 0;
    for p in parts(&img.note, img.coned as u64 | (img.aged as u64) << 1 | (img.apart as u64) << 2, &img.rows()) {
        put(&mut f, &p)?;
        at += p.len() as u64 * 8;
    }
    put(&mut f, &[0, 0])?;
    let (mut sum, mut done) = (Sum::default(), Ok(()));
    state.put(&mut |w| {
        if done.is_ok() {
            sum.add(w);
            done = put(&mut f, w);
        }
    });
    done?;
    let files = img.files();
    put(&mut f, &[files.len() as u64, self::sum(files)])?;
    put(&mut f, files)?;
    f.seek(std::io::SeekFrom::Start(at))?;
    put(&mut f, &[sum.n as u64, sum.end()])?;
    f.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    Ok(at + 32 + (sum.n + files.len()) as u64 * 8)
}

/// The words of `encode` before the state's in pieces, the rows lent where they lie.
fn parts<'a>(note: &str, how: u64, rels: &[Rows<'a>]) -> Vec<std::borrow::Cow<'a, [u64]>> {
    use std::borrow::Cow;
    let mut head = vec![MAGIC, 0];
    super::resume::text(&mut head, note);
    head[1] = sum(&head[2..]);
    head.push(how);
    // every value the rows name, and every value those name, once: the rows shared among the threads, each block's
    // values kept only where no block before it named them (whole vscode: 6 GB of them, block by block)
    let blocks: Vec<&[u64]> = rels.iter().flat_map(|r| r.rows.chunks(1 << 20)).collect();
    let seen: Vec<std::sync::Mutex<crate::mesh::HashSet<u64>>> = (0..64).map(|_| Default::default()).collect();
    let unseen = |vs: &mut dyn Iterator<Item = u64>| {
        let mut by = vec![Vec::new(); seen.len()];
        vs.filter(|&v| val::as_int(v).is_none()).for_each(|v| by[(val::fin(v) >> 58) as usize].push(v));
        by.iter().zip(&seen).flat_map(|(vs, seen)| {
            let mut seen = seen.lock().unwrap();
            vs.iter().copied().filter(|&v| seen.insert(v)).collect::<Vec<_>>()
        }).collect::<Vec<u64>>()
    };
    let mut new = threads(blocks.len(), |i| {
        let some: crate::mesh::HashSet<u64> = blocks[i].iter().copied().collect();
        unseen(&mut some.into_iter())
    }).concat();
    let (mut vals, mut index) = (Vec::new(), Vec::new());
    while !new.is_empty() {
        // (which thread met a value first is chance: the file is the same)
        new.sort_unstable();
        let told: Vec<Vec<u64>> = threads(new.len().div_ceil(1 << 14), |i| {
            let mut out = Vec::new();
            new[i << 14..new.len().min((i + 1) << 14)].iter().for_each(|&v| val::dict().encode(v, &mut out));
            out
        });
        let mut todo = Vec::new();
        for t in told {
            let (base, mut at) = (vals.len() as u64, 0);
            while at < t.len() {
                index.push([t[at], base + at as u64]);
                let (n, func) = val::span(t[at + 1]);
                if func {
                    todo.extend_from_slice(&t[at + 2..at + 1 + n]);
                }
                at += 1 + n;
            }
            vals.extend(t);
        }
        new = unseen(&mut todo.into_iter());
    }
    drop(seen);
    index.sort_unstable();
    head.extend([index.len() as u64, vals.len() as u64]);
    let mut said = Sum::default();
    said.add(&head);
    let s = head.len();
    super::spill::column(|| {
        head.reserve_exact(2 * index.len() + vals.len());
        head.extend(index.into_iter().flatten());
        head.extend(vals);
    });
    let s = sum(&head[s..]);
    // (summed from here on: a relation's words are said after its rows are)
    let mut from = head.len();
    head.push(s);
    head.push(rels.len() as u64);
    let mut out = Vec::with_capacity(2 * rels.len() + 3);
    let sums = threads(rels.len(), |i| sum(rels[i].rows));
    for (r, s) in rels.iter().zip(&sums) {
        super::resume::text(&mut head, r.name);
        head.extend([r.arity as u64, r.plain as u64 | (r.outside as u64) << 1 | (r.settled as u64) << 2, r.read_by, r.n as u64, r.rows.len() as u64, *s, r.told.all, r.told.own, r.told.sum, r.told.unk]);
        said.add(&head[std::mem::take(&mut from)..]);
        out.push(Cow::Owned(std::mem::take(&mut head)));
        out.push(Cow::Borrowed(r.rows));
    }
    said.add(&head[from..]);
    head.push(said.end());
    out.push(Cow::Owned(head));
    out
}

/// The sum of a part's words: a file cut short or with a byte changed is told from the one written. Four lanes, so
/// that it runs at the speed memory is read.
type Unread = Arc<(&'static [u64], u64, String, OnceLock<bool>)>;

/// The relations read in place and not yet looked through, by where they begin.
static UNREAD: std::sync::RwLock<std::collections::BTreeMap<usize, Unread>> = std::sync::RwLock::new(std::collections::BTreeMap::new());

/// The rows `rows` lie among, where they were given unread (`Image::at_in_place`), are the ones written: no change is
/// taken by others.
pub fn sound(rows: &[u64]) {
    let at = rows.as_ptr() as usize;
    let of = UNREAD.read().unwrap().range(..=at).next_back().map(|x| Arc::clone(x.1));
    if let Some(x) = of.filter(|x| !rows.is_empty() && at < x.0.as_ptr_range().end as usize) {
        if !*x.3.get_or_init(|| sum(x.0) == x.1) {
            // (met while the state is still being read, too: the kept world is not taken on)
            *super::RESUMED.lock().unwrap() = Some(Ok(String::new()));
            super::declined(&format!("the file is damaged: the rows of {} are not the ones written", x.2));
        }
    }
}

pub(crate) fn sum(words: &[u64]) -> u64 {
    let mut s = Sum::default();
    s.add(words);
    s.end()
}

/// `sum` of the words given a piece after another: a word's lane is its place among them all.
pub(super) struct Sum {
    s: [u64; 4],
    n: usize,
}

impl Default for Sum {
    fn default() -> Sum {
        Sum { s: [0x243F_6A88_85A3_08D3, 0x1319_8A2E_0370_7344, 0xA409_3822_299F_31D0, 0x082E_FA98_EC4E_6C89], n: 0 }
    }
}

impl Sum {
    fn mix(s: u64, w: u64) -> u64 {
        (s ^ w).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
    }

    pub fn add(&mut self, words: &[u64]) {
        let (first, rest) = words.split_at((self.n.wrapping_neg() & 3).min(words.len()));
        for &w in first {
            self.s[self.n & 3] = Sum::mix(self.s[self.n & 3], w);
            self.n += 1;
        }
        // (the lanes in locals: they stay in registers)
        let mut s = self.s;
        let mut it = rest.chunks_exact(4);
        for c in &mut it {
            for k in 0..4 {
                s[k] = Sum::mix(s[k], c[k]);
            }
        }
        for (k, &w) in it.remainder().iter().enumerate() {
            s[k] = Sum::mix(s[k], w);
        }
        self.s = s;
        self.n += rest.len();
    }

    pub fn end(&self) -> u64 {
        self.s.iter().fold(self.n as u64, |a, &b| Sum::mix(a, b))
    }
}

/// `f` of every number below `n`, in order, computed on as many threads as there are cores.
pub(crate) fn threads<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut got: Vec<(usize, T)> = std::thread::scope(|sc| {
        let ts: Vec<_> = (0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(n)).map(|_| sc.spawn(|| {
            let take = || Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|&i| i < n);
            std::iter::from_fn(take).map(|i| (i, f(i))).collect::<Vec<_>>()
        })).collect();
        ts.into_iter().flat_map(|t| t.join().expect("a part of the kept world")).collect()
    });
    got.sort_unstable_by_key(|g| g.0);
    got.into_iter().map(|g| g.1).collect()
}

/// The words written at `path`, synced. The bytes written.
pub fn write_words(path: &str, words: &[u64]) -> std::io::Result<u64> {
    let mut f = create(path)?;
    put(&mut f, words)?;
    f.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    Ok(words.len() as u64 * 8)
}

fn create(path: &str) -> std::io::Result<std::io::BufWriter<std::fs::File>> {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    Ok(std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path)?))
}

fn put(f: &mut impl Write, words: &[u64]) -> std::io::Result<()> {
    f.write_all(bytes(words))
}

/// Words as they lie, which is how a file of them is written and read back.
pub(super) fn bytes(words: &[u64]) -> &[u8] {
    // SAFETY: a word is eight bytes, any of them a byte
    unsafe { std::slice::from_raw_parts(words.as_ptr().cast::<u8>(), std::mem::size_of_val(words)) }
}

pub(super) fn bytes_mut(words: &mut [u64]) -> &mut [u8] {
    // SAFETY: a word is eight bytes, any of them a byte, and any eight bytes are a word
    unsafe { std::slice::from_raw_parts_mut(words.as_mut_ptr().cast::<u8>(), std::mem::size_of_val(words)) }
}

/// The note of the world at `path` alone, or why it cannot be read.
pub fn note(path: &str) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let most = f.metadata().map_err(|e| e.to_string())?.len() / 8;
    let mut w = [0u64; 3];
    f.read_exact(bytes_mut(&mut w)).map_err(|e| e.to_string())?;
    let [magic, s, n] = w;
    if magic != MAGIC {
        return Err("not a world mesh kept".into());
    }
    if n.div_ceil(8) > most {
        return Err(damaged("its note"));
    }
    let mut b = vec![n; 1 + n.div_ceil(8) as usize];
    f.read_exact(bytes_mut(&mut b[1..])).map_err(|e| e.to_string())?;
    if sum(&b) != s {
        return Err(damaged("its note"));
    }
    super::resume::Cursor(&b, 0).text()
}

fn damaged(what: &str) -> String {
    format!("the file is damaged: {what} is not as it was written")
}

/// The world at `path`, read in place: its values are defined in this process as a question first names them, the
/// rows of a relation are checked before they are first read (`whole_of`).
pub fn read(path: &str) -> Result<Image, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    // SAFETY: a kept world is written whole beside its place and renamed into it; it is not written in place
    let map = unsafe { memmap2::Mmap::map(&file) }.map_err(|e| e.to_string())?;
    crate::tmp::hold(&file);
    let words = Arc::new(Words::Map(map, file));
    let Words::Map(map, _) = &*words else { unreachable!() };
    if map.first_chunk().map(|m| u64::from_le_bytes(*m)) != Some(MAGIC) {
        return Err("not a world mesh kept".into());
    }
    if map.len() % 8 != 0 || cfg!(target_endian = "big") {
        return Err(damaged("its length"));
    }
    parsed(&words)?.ok_or_else(|| damaged("what says where its parts lie"))
}

/// The world in `words`; none where what says where its parts lie is not as it was written.
fn parsed(words: &Arc<Words>) -> Result<Option<Image>, String> {
    let all = words.all();
    let mut c = super::resume::Cursor(all, 2);
    let mut said = Sum::default();
    macro_rules! read { ($e:expr) => { match $e { Ok(x) => x, Err(_) => return Ok(None) } } }
    let note = read!(c.text());
    let how = read!(c.word());
    let (nv, lv) = (read!(c.word()) as usize, read!(c.word()) as usize);
    said.add(&all[..c.1]);
    let index = read!(c.take(nv.saturating_mul(2)));
    let vals = read!(c.take(lv));
    let mut from = c.1;
    if sum(&all[index.start..vals.end]) != read!(c.word()) {
        return Err("the file is damaged: its values are not the ones written".into());
    }
    let nr = read!(c.word()) as usize;
    let mut rels = Vec::with_capacity(nr.min(1 << 20));
    for _ in 0..nr {
        let name = read!(c.text());
        let [arity, how, read_by, n, len, s, own @ ..] = <[u64; 10]>::try_from(&all[read!(c.take(10))]).unwrap();
        said.add(&all[from..c.1]);
        let (at, name) = (read!(c.take(len as usize)), crate::brk!("kept_unknown_unread" => name.replace("shrug[", "unread["); name));
        from = c.1;
        let told = Told { all: own[0], own: own[1], sum: own[2], unk: own[3] };
        rels.push(Rel { name, arity: arity as usize, plain: how & 1 != 0, settled: how & 4 != 0, outside: how & 2 != 0, read_by, n: n as usize, at, own: Default::default(), sum: Some(s), told, whole: OnceLock::new() });
    }
    said.add(&all[from..c.1]);
    if read!(c.word()) != said.end() {
        return Ok(None);
    }
    let (ns, ss) = (read!(c.word()) as usize, read!(c.word()));
    let state = read!(c.take(ns));
    let (nf, sf) = (read!(c.word()) as usize, read!(c.word()));
    let stated = read!(c.take(nf));
    if c.1 != all.len() {
        return Ok(None);
    }
    if !super::resume::sound(&all[state.clone()]) {
        return Err(damaged("the state kept"));
    }
    // the values, found by their numbers in the index when the dictionary is asked for one it does not hold
    let (w, ix, vs) = (words.clone(), index.clone(), vals.start);
    val::dict().lazily(Box::new(move |v| {
        let all = w.all();
        let ix = &all[ix.clone()];
        let (mut lo, mut hi) = (0, ix.len() / 2);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if ix[2 * mid] < v { lo = mid + 1 } else { hi = mid }
        }
        if ix.get(2 * lo) != Some(&v) {
            return None;
        }
        let s = vs + ix[2 * lo + 1] as usize;
        let h = *all.get(s + 1)?;
        let n = (h >> 3) as usize;
        let len = if h & 7 == val::FUNC { 3 + n } else { 2 + n.div_ceil(8) };
        all.get(s..s + len).map(<[u64]>::to_vec)
    }));
    Ok(Some(Image { note, coned: how & 1 != 0, aged: how & 2 != 0, apart: how & 4 != 0, cut: false, words: words.clone(), rels, state: (state, Some(ss)), files: (Vec::new(), stated, sf), vals: Some(vals) }))
}
