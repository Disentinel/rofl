//! `--why FACT` and `--why-all FACT`: how a fact was derived, in the text of the current engine's `rofl why`.

use crate::mesh::eval::{AXIOM, FOLDED, NONE, PAIR};
use crate::mesh::plan::{Asked, B, T};
use crate::mesh::plan::Program;
use crate::mesh::store::{Set, Shard};
use crate::mesh::val;
use crate::walk::{listed, say, Piece};
use crate::mesh::{HashMap, HashSet};

/// A lattice fact's member: height, premises said and sorted, rule, premises as terms, the facts it read.
type Member = (u32, Vec<String>, val::Val, Vec<val::Val>, Vec<u64>);
/// A lattice fact with its members, and its lowest derivation.
type Fact = (val::Val, u64, String, Vec<Member>, Option<Member>);

/// How a derivation's height comes of its premises': a rule one above the highest, an aggregate's cell as high as its
/// highest member, a quorum as its n-th; `None` is no derivation, only read.
#[derive(Clone, Copy)]
enum Fold {
    Rule,
    Max,
    Nth(usize),
    None,
}

/// A derivation as the heights see it: its fold and its premises, each its place and how far above it the derivation
/// reads it (an edge of a tree, by the edges between it and the pair read).
struct Der {
    k: Fold,
    on: Vec<(u32, u32)>,
}

impl Der {
    fn given() -> Der {
        Der { k: Fold::Max, on: Vec::new() }
    }

    /// Its height, its premises settled; None where they do not found it.
    fn height(&self, s: &Settled) -> Option<u32> {
        match self.k {
            Fold::Nth(n) => {
                let mut hs: Vec<u32> = self.on.iter().filter_map(|&(p, _)| s.get(p)).collect();
                hs.sort_unstable();
                hs.get(n - 1).copied()
            }
            Fold::None => None,
            k => {
                let h = self.on.iter().try_fold(0, |h, &(p, up)| Some(h.max(s.get(p)? + up)))?;
                Some(h + matches!(k, Fold::Rule) as u32)
            }
        }
    }
}

/// The heights settled, by a fact's place in `At` (a contribution's after them): columns of zeros whose pages are had
/// as they are written.
#[derive(Default)]
struct Settled {
    /// The order the walk met it in; 0 not met, `CLOSED` settled, or found to stand on nothing.
    order: Vec<u32>,
    /// One above its height; 0 none.
    h: Vec<u32>,
}

impl Settled {
    const CLOSED: u32 = u32::MAX;

    fn of(mut self, n: usize) -> Settled {
        if self.order.is_empty() {
            self = Settled { order: vec![0; n], h: vec![0; n] };
        } else if self.order.len() < n {
            self.order.resize(n, 0);
            self.h.resize(n, 0);
        }
        self
    }

    fn get(&self, v: u32) -> Option<u32> {
        self.h.get(v as usize)?.checked_sub(1)
    }

    /// The order `v` was met in; a fact met since the columns were made has its place in them now.
    fn order(&mut self, v: u32) -> &mut u32 {
        if self.order.len() <= v as usize {
            let n = (v as usize + 1).next_power_of_two();
            self.order.resize(n, 0);
            self.h.resize(n, 0);
        }
        &mut self.order[v as usize]
    }

    fn set(&mut self, v: u32, h: u32) {
        self.h[v as usize] = h + 1;
    }

    fn met(&self, v: u32) -> bool {
        self.order.get(v as usize).is_some_and(|&o| o == Settled::CLOSED)
    }
}

/// A height as it is said, `?` where a wall stopped it.
fn said(h: u32) -> String {
    if h == u32::MAX { "?".into() } else { h.to_string() }
}

/// The text a why tells before it stops, in bytes: each line is as wide as it is deep, so a proof a hundred thousand
/// steps deep is ten gigabytes of it.
const TEXT: usize = 64 << 20;

/// The facts a question's search for the lowest derivations walks, which a why answers in about the second the goal
/// gives a question asked again (CLAUDE.md, The goal): in a recursion a corpus wide every fact stands on tens of
/// millions, and to rank two derivations of one all of them would be read.
const RANKED: usize = 1 << 20;

/// What a why that stopped short says last.
const SHORT: &str = "[partial: ";

/// Whether the text of a why stopped short.
pub fn partial(text: &str) -> bool {
    text.trim_end().rsplit('\n').next().is_some_and(|l| l.starts_with(SHORT))
}

/// Dominance over one recursion's derivation graph (`Why::dominators`).
struct Doms {
    at: HashMap<u64, usize>,
    tin: Vec<u32>,
    tout: Vec<u32>,
    reached: Vec<bool>,
}

pub struct Why<'a> {
    /// The dominators of each recursion's derivations, by stratum.
    doms: HashMap<u32, Option<Doms>>,
    prog: &'a Program,
    sets: &'a [Shard<'a>],
    /// Each fact by its id: worker, relation, row.
    at: std::sync::Arc<At>,
    seen: HashSet<u64>,
    path: HashSet<u64>,
    out: String,
    /// The current engine's world with what was derived, which says why a negated fact does not hold.
    session: Option<&'a mut crate::session::Session>,
    /// The aggregate about to be told, as its rule reads it here.
    agg_text: Option<String>,
    /// A shared group's cells as the firings read them, by the group's row: the subject and its value, in order.
    shared: HashMap<u64, std::collections::VecDeque<(val::Val, val::Val)>>,
    rounds: Option<std::collections::HashMap<String, u32>>,
    /// The fact asked, which a digest names to ask for the rest.
    query: String,
    /// What is told becomes facts of the world (`explain_request`), so the memory wall does not cut it.
    reflected: bool,
    /// A why of a past tick says a negation without its whynot, and tells a staged fact by the firing that staged it first.
    past: Option<&'a mut First>,
    joins: Option<Joins>,
    /// What the whynots of the negations told so far read the rows by.
    made: Option<super::wn::Made>,
    /// The cells told under each header, in the order told: a second is told apart by `(cell 2)`.
    headers: HashMap<String, Vec<u64>>,
    /// Each rule's premises, as written, by their place in the current engine's plan of it.
    places: HashMap<usize, Option<Vec<usize>>>,
    /// The fact the next body told concludes: what its head binds.
    head: Option<u64>,
    /// An aggregate's or a threshold's members by their group: (relation, group width) to the group's hash and a
    /// member's id and place, sorted.
    groups: HashMap<(usize, usize), Vec<(u64, u64, (u32, u32))>>,
    /// The heights settled: of what was asked and all it stands on.
    settled: Settled,
    /// The facts settled so far in a world with join lattices, where each cover is chosen again over all of them.
    roots: Vec<u32>,
    /// The facts walked for heights.
    ranked: usize,
    /// The wall that stopped the heights.
    stopped: Option<&'static str>,
    /// The fact told last, and whether the text ended there (`TEXT`).
    last: u64,
    full: bool,
    /// The facts met by `derived_from` that do not derive from the fact it asks.
    apart: (u64, HashSet<u64>),
    /// Every fact's height settled at once.
    whole: bool,
    /// Where the plan's `site[fixpointplan]` places each value: `File:Line`.
    sites: Option<HashMap<val::Val, (val::Val, val::Val)>>,
    /// The lattice facts whose members chosen above cited each other round: each said by its lowest derivation.
    lowered: HashSet<u64>,
    /// The atoms the alternating fixpoint left undefined, read when one is told.
    paradox: Option<paradox::Paradox>,
    /// The telling the running one waits for: a derivation is told on the heap, a frame a future, not a call.
    pending: Option<Told<'a>>,
}

type Told<'a> = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + 'a>>;

/// The world the tellers share. Only the running teller touches it, the others wait at an `await`, and each takes it
/// anew (`get`) after one.
#[derive(Clone, Copy)]
struct Wp<'a>(*mut Why<'a>);

impl<'a> Wp<'a> {
    fn get<'b>(self) -> &'b mut Why<'a> {
        // SAFETY: tellers run one at a time on one thread (`Why::drive`), and none keeps a borrow across an `await`.
        unsafe { &mut *self.0 }
    }

    /// Wait for `told` to be told, on the heap beside this one.
    async fn call(self, told: Told<'a>) {
        self.get().pending = Some(told);
        let mut yielded = false;
        std::future::poll_fn(move |_| if std::mem::replace(&mut yielded, true) { std::task::Poll::Ready(()) } else { std::task::Poll::Pending }).await
    }
}

macro_rules! call {
    ($me:ident, $p:ident, $told:expr) => {{
        $p.call(Box::pin($told)).await;
        #[allow(unused_assignments)]
        {
            $me = $p.get();
        }
    }};
}

mod first;
mod paradox;
pub use first::First;

impl<'a> Why<'a> {
    /// Tell `first` and what it waits for, each on a stack of its own on the heap, as deep as the derivation goes.
    fn drive(wp: Wp<'a>, first: impl std::future::Future<Output = ()> + 'a) {
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let mut stack: Vec<Told<'a>> = vec![Box::pin(first)];
        while let Some(top) = stack.last_mut() {
            let told = top.as_mut().poll(&mut cx).is_ready();
            if wp.get().full {
                return;
            }
            if told {
                stack.pop();
            } else {
                stack.push(wp.get().pending.take().expect("a teller that waits names what for"));
            }
        }
    }
}

/// The join lattices' histories: each contribution a fact of its own (`L@join`) with its firings, each value taken
/// by the contribution that made it and the value before it, and each value held by its cover.
#[derive(Default)]
struct Joins {
    /// the contributions in a column, and each one's place there
    ids: Vec<u64>,
    node: HashMap<u64, u32>,
    /// the contributions in a cover
    covering: HashSet<u64>,
    /// a contribution by its id: the relation, its row (the key and the value contributed), its firings
    contribs: HashMap<u64, (usize, Vec<val::Val>, Vec<Vec<u64>>)>,
    /// what the values count, each by its key: the contributions that count it
    atom: HashMap<(u64, u8, i128), u32>,
    counted_by: Vec<Vec<u64>>,
    /// a value's step: the value before it (none where the contribution is the value) and the contribution
    step: HashMap<u64, (Option<u64>, u64)>,
    /// a key's contributions, by its value held
    of_live: HashMap<u64, Vec<u64>>,
    /// a value held: its cover, the canonical irredundant contributions below it that join to it
    cover: HashMap<u64, Vec<u64>>,
}

impl Joins {
    /// The places after the facts': the contributions, then what the values count.
    fn nodes(&self) -> usize {
        self.ids.len() + self.counted_by.len()
    }

    fn key(rel: usize, key: &[val::Val]) -> u64 {
        crate::mesh::eval::fid(rel + JOINC, key)
    }

    /// What a value counts: a set's elements, a bitset's bits, an interval's ends, each told from the other.
    fn counts(op: crate::mesh::join::Join, v: val::Val) -> Vec<(u8, i128)> {
        match op {
            crate::mesh::join::Join::Hull => crate::mesh::join::interval(v).map(|(l, h)| vec![(0, l), (1, h)]).unwrap_or_default(),
            _ => cover_atoms(op, v, v).into_iter().map(|a| (0, a as i128)).collect(),
        }
    }
}

/// A contribution's id: as a fact's, of a relation no program has.
const JOINC: usize = 1 << 30;

fn is_join(prog: &Program, rel: usize) -> bool {
    matches!(prog.rels[rel].lat.as_deref(), Some("union" | "hull" | "bitor"))
}

/// What a cover counts of contribution `c` to a cell holding `v`: a set's elements, a bitset's bits, and the ends
/// of `v` an interval reaches (0 the low, 1 the high).
fn cover_atoms(op: crate::mesh::join::Join, c: val::Val, v: val::Val) -> Vec<val::Val> {
    use crate::mesh::join::Join;
    match op {
        Join::Union => crate::mesh::join::members(c).unwrap_or_default(),
        Join::Bitor => {
            let n = val::as_int(c).unwrap_or(0);
            (0..60).filter(|b| n >> b & 1 == 1).map(val::int).collect()
        }
        Join::Hull => {
            let ((l1, h1), (l2, h2)) = (crate::mesh::join::interval(c).unwrap_or((1, 0)), crate::mesh::join::interval(v).unwrap_or((0, 0)));
            let mut out = Vec::new();
            if l1 == l2 {
                out.push(val::int(0));
            }
            if h1 == h2 {
                out.push(val::int(1));
            }
            out
        }
    }
}

pub(crate) fn canon_text(v: val::Val) -> String {
    let mut s = String::new();
    val::dict().canon(v, &mut s);
    s
}

/// The fact's text as the current engine writes it: `name[book](a,b)`.
pub fn text(prog: &Program, rel: usize, row: &[val::Val]) -> String {
    let r = &prog.rels[rel];
    let mut s = r.name.clone();
    s.push('(');
    for (i, v) in row.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        val::dict().canon(*v, &mut s);
    }
    s.push(')');
    s
}

/// The asked fact in that text: spaces gone, `[main]` where it names no book.
/// The why of each fact a past tick staged, as that tick said it: read where it is asked again.
pub static PAST: crate::mesh::Slot<HashMap<String, String>> = crate::mesh::Slot::new();

/// The relations a tag's order lattice holds, by their semiring: a why names the tag.
pub static TAGS: std::sync::Mutex<std::collections::BTreeMap<String, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// The key of a past why: the fact, and whether every derivation was asked.
pub fn past_key(fact: &str, all: bool) -> String {
    if all { format!("all {fact}") } else { fact.to_string() }
}

/// The key of what a why of a staged fact says of its other derivations, told where the fact is the one asked.
pub fn past_more(fact: &str) -> String {
    format!("more {fact}")
}

/// The key of the rules that staged a fact, each a premise of a tick that is over is cited by.
pub fn past_rules(fact: &str) -> String {
    format!("rules {fact}")
}

/// A staged fact's why at the tick that staged it (`at`), with the rules that staged it, as the next tick says it: the fact concluded at the next
/// tick, each premise of the past tick so marked, and nothing below a premise of the past.
pub fn carried(text: &str, at: i64) -> Option<(String, String, String, String)> {
    let mut lines = text.trim_end().lines();
    let first = lines.next()?.replacen("@next[", "[", 1);
    let key = normal(first.split("  <=").next()?);
    let now = format!(" @tick {at}");
    // (the first names every rule that staged it, the one told below first)
    let by = first.split_once("  <= ").and_then(|(_, l)| l.strip_suffix(&now)).unwrap_or_default().to_string();
    let first = if by.contains(", ") { first.replacen(&by, by.split(", ").next().unwrap_or_default(), 1) } else { first };
    let mut out = vec![first.replacen(&now, &format!(" @tick {}", at + 1), 1)];
    let mut past: Option<usize> = None;
    let mut more = String::new();
    let lines: Vec<&str> = lines.collect();
    for (j, &l) in lines.iter().enumerate() {
        let ind = l.len() - l.trim_start().len();
        if past.is_some_and(|p| ind > p) {
            continue;
        }
        past = None;
        // the more derivations of the past are not told again
        if l.trim_start().starts_with('[') && l.contains(" more derivation") {
            if ind == 2 {
                more = l.replacen("@next[", "[", 1) + "\n";
            }
            continue;
        }
        // another derivation staged it for the same tick the first did
        if ind == 2 && l.ends_with(&format!("{now} [another derivation]")) {
            out.push(l.replacen(&now, &format!(" @tick {}", at + 1), 1));
            continue;
        }
        // a cell of the past is its fact and the rule of its first member
        if let (Some((head, _)), Some(next)) = (l.split_once(" ["), lines.get(j + 1)) {
            if !l.ends_with(&now) && next.trim_start().starts_with('#') && next.ends_with(&now) {
                if let Some((_, rid)) = next.split_once(" <= ") {
                    out.push(format!("{head}  <= {rid} [past tick]"));
                    past = Some(ind);
                    continue;
                }
            }
        }
        if l.ends_with(&now) {
            // a premise of the past is its fact and the rule that concluded it, without how this tick sums it
            let l = match (l.find(" ["), l.rfind("] <= ")) {
                (Some(a), Some(b)) if a < b && !l[..a].contains("] <= ") => format!("{} {}", &l[..a], &l[b + 1..]),
                _ => l.to_string(),
            };
            out.push(format!("{l} [past tick]"));
            past = Some(ind);
        } else if let Some(f) = l.strip_suffix(" [axiom]") {
            out.push(format!("{f} [past tick]"));
        } else {
            out.push(l.to_string());
        }
    }
    Some((key, by, out.join("\n") + "\n", more))
}


fn normal(ask: &str) -> String {
    // spaces go, but not those inside a string
    let mut quoted = false;
    let mut escaped = false;
    let s: String = ask
        .chars()
        .filter(|&c| {
            if quoted {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    quoted = false;
                }
                return true;
            }
            quoted = c == '"';
            !c.is_whitespace()
        })
        .collect();
    let s = s.trim_end_matches('.').to_string();
    let name_end = s.find('(').unwrap_or(s.len());
    let args = if name_end == s.len() { "()" } else { &s[name_end..] };
    if s[..name_end].contains('[') {
        format!("{}{args}", &s[..name_end])
    } else {
        format!("{}[main]{args}", &s[..name_end])
    }
}

pub const UNGROUND: &str = "why needs a ground literal";

/// Whether a question names one fact: no variable in it, nor in its book.
fn named_whole(want: &str) -> bool {
    use crate::rofl_parse::{self, Book};
    let mut h = crate::term::Heap::default();
    let Ok(cs) = rofl_parse::parse(&mut h, &format!("{want}.")) else { return true };
    let [c] = cs.as_slice() else { return true };
    !matches!(c.head.book, Book::Var(_)) && c.head.args.iter().all(|a| h.is_ground(*a))
}

impl<'a> Why<'a> {
    pub fn new(prog: &'a Program, sets: &'a [Shard<'a>], session: Option<&'a mut crate::session::Session>) -> Why<'a> {
        Why::with(prog, sets, At::of_shards(sets), session)
    }

    pub fn with(prog: &'a Program, sets: &'a [Shard<'a>], at: std::sync::Arc<At>, session: Option<&'a mut crate::session::Session>) -> Why<'a> {
        Why { prog, sets, at, seen: HashSet::default(), path: HashSet::default(), out: String::new(), session, agg_text: None, shared: HashMap::default(), ranked: 0, rounds: None, query: String::new(), reflected: false, past: None, joins: None, made: None, paradox: None, pending: None, headers: HashMap::default(), places: HashMap::default(), head: None, groups: HashMap::default(), settled: Settled::default(), roots: Vec::new(), stopped: None, last: 0, full: false, apart: Default::default(), whole: false, sites: None, lowered: HashSet::default(), doms: HashMap::default() }
    }

    /// The same, for a fact of a tick gone by.
    pub fn past(mut self, first: &'a mut First) -> Self {
        self.past = Some(first);
        self
    }

    /// The same, each relation ranked in the round `rounds` says.
    pub fn ranked(mut self, rounds: std::collections::HashMap<String, u32>) -> Self {
        self.rounds = Some(rounds);
        self
    }

    /// The same, told into the world as facts.
    pub fn reflected(mut self) -> Self {
        self.reflected = true;
        self
    }

    /// The answer, and whether the fact holds.
    pub fn ask(mut self, ask: &str, all: bool) -> (String, bool) {
        // (a set is asked by its value: the world holds it in one spelling)
        let spelled = if ask.contains("set(") { self.session.as_deref_mut().and_then(|s| s.spelled(ask)) } else { None };
        let want = normal(spelled.as_deref().unwrap_or(ask));
        self.query = want.clone();
        if !named_whole(&want) {
            return (format!("{UNGROUND}\n\n"), false);
        }
        if let Some(s) = self.session.as_deref_mut() {
            s.eval.renames_from(0);
        }
        let name = want.split('(').next().unwrap();
        let direct = self.direct(&want);
        let found = direct.or_else(|| self.at.iter().find(|&(f, w, rel, i)| {
            self.prog.rels[rel as usize].name == name && !self.sets[w as usize][rel as usize].superseded(i as usize) && self.show(f) == want
        }).map(|(f, _, rel, _)| (f, rel)));
        match found {
            Some((_, rel)) if self.prog.rels[rel as usize].lat.is_none() && PAST.get().is_some_and(|m| m.contains_key(&past_key(&want, all))) => {
                let past = PAST.get().unwrap();
                let more = past.get(&past_more(&want)).filter(|_| !all).cloned().unwrap_or_default();
                (format!("{}{more}\n", past[&past_key(&want, all)]), true)
            },
            Some((f, _)) => {
                // (a join's cover is chosen over all that was asked: asked at once, it is chosen once)
                if (0..self.prog.rels.len()).any(|r| is_join(self.prog, r)) {
                    self.height(f);
                }
                let wp = Wp(&mut self);
                Why::drive(wp, Why::tell(wp, f, 0, all));
                if self.query.starts_with("unknown[") {
                    self.unfounded();
                }
                // (an instance of an open answer is told as asked)
                let head = self.show(f);
                if head.contains("$any_value") && self.out.starts_with(&head) {
                    self.out.replace_range(..head.len(), &want);
                }
                self.short(all);
                self.out.push('\n');
                (self.out, true)
            }
            None if self.walked(&want).is_some() => {
                let (t, p, d) = self.walked(&want).unwrap();
                let w = Wp(&mut self);
                Why::drive(w, Why::pair(w, t, p, d, 0, all));
                self.short(all);
                self.out.push('\n');
                (self.out, true)
            }
            None => match self.shrug(&want) {
                Some(t) => (t, false),
                None if super::eval::stopped() => (format!("{SHORT}the world stopped before it was whole, so whether {want} holds is not known]\n\n"), false),
                None => (format!("{want} does not hold; try: whynot {want}\n\n"), false),
            },
        }
    }

    /// Where the telling stopped short, what was not looked at, and the question that goes on from there.
    fn short(&mut self, all: bool) {
        // (the proof is whole all the same: each fact by a derivation that was found before anything read it)
        if let Some(wall) = self.stopped {
            self.out.push_str(&format!("[perhaps not the shortest: {wall} ended the search for each fact's lowest derivation; a fact is told by the first one found, `h=?` where its height was not reached]\n"));
        }
        if self.full {
            let next = self.show(self.last);
            self.out.push_str(&format!("{SHORT}the proof is longer than the {} MB one answer tells; it goes on with: why {}{next}]\n", TEXT >> 20, if all { "all " } else { "" }));
        }
    }

    /// The fact asked, found by its id where it is ground: a value's number is made from its text.
    fn direct(&self, want: &str) -> Option<(u64, u32)> {
        use crate::rofl_parse::{self, Book};
        let mut h = crate::term::Heap::default();
        let cs = rofl_parse::parse(&mut h, &format!("{want}.")).ok()?;
        let [c] = cs.as_slice() else { return None };
        let Book::Named(b) = c.head.book else { return None };
        let name = format!("{}[{}]", h.name(c.head.rel), h.name(b));
        let &rel = self.prog.rel_ix.get(&(name, c.head.args.len()))?;
        let mut row = Vec::with_capacity(c.head.args.len());
        for a in &c.head.args {
            if matches!(a.kind(), crate::term::TermK::Var(_)) {
                return None;
            }
            row.push(super::wn::val_of(&h, *a));
        }
        let f = self.at.meet_row(self.sets, rel, &row);
        let Some((w, r, i)) = self.at.get(f) else {
            // an instance of an open answer holds by the answer
            let any = crate::mesh::eval::any();
            return self.prog.rels[rel].open.then(|| self.sets.iter().find_map(|sh| {
                let set = &sh[rel];
                (0..set.n).map(|j| set.row(j)).find(|r| r.contains(&any) && r.iter().zip(&row).all(|(a, b)| *a == any || a == b)).map(|r| (crate::mesh::eval::fid(rel, r), rel as u32))
            })).flatten();
        };
        (!self.sets[w as usize][r as usize].superseded(i as usize) && self.show(f) == want).then_some((f, r))
    }

    fn shrug(&self, want: &str) -> Option<String> {
        let mut h = crate::term::Heap::default();
        let cs = crate::rofl_parse::parse(&mut h, &format!("{want}.")).ok()?;
        let [c] = cs.as_slice() else { return None };
        let crate::rofl_parse::Book::Named(b) = c.head.book else { return None };
        shrug_text(self.prog, self.sets, &h, (h.name(c.head.rel), Some(h.name(b)), &c.head.args))
    }

    fn show(&self, f: u64) -> String {
        let (w, rel, i) = self.at.get(f).unwrap();
        let set = &self.sets[w as usize][rel as usize];
        text(self.prog, rel as usize, if set.w == 0 { &[] } else { set.row(i as usize) })
    }

    /// The rules that concluded a derivation's premises: derivations of one height and value in the order the
    /// current engine made their premises.
    fn prem_rules(&self, wt: &[u64]) -> Vec<String> {
        Self::prems(wt).into_iter().map(|p| {
            let Some((pw, pr, pi)) = self.at.get(p) else { return String::new() };
            self.sets[pw as usize].wits(pr as usize, pi as usize).iter().map(|x| self.rule_id(x).to_string()).min().unwrap_or_default()
        }).collect()
    }

    fn rule_id(&self, wit: &[u64]) -> &str {
        let r = (wit[0] & 0xffff_ffff) as usize;
        if r >= self.prog.rules.len() {
            return "";
        }
        self.prog.rules[r].text.split_whitespace().next().unwrap_or("?")
    }

    fn line(&mut self, depth: usize, s: &str) {
        if self.out.len() + 2 * depth + s.len() > TEXT {
            self.full = true;
        }
        if self.full {
            return;
        }
        for _ in 0..depth {
            self.out.push_str("  ");
        }
        // a firing of this tick is said at it, where the line ends (a string of the fact may hold the same words)
        let t = crate::mesh::eval::TICK.load(std::sync::atomic::Ordering::Relaxed);
        let (said, more) = s.strip_suffix(" [another derivation]").map_or((s, ""), |h| (h, " [another derivation]"));
        if let Some(h) = said.strip_suffix(" @tick 0").filter(|_| t > 0) {
            self.out.push_str(&format!("{h} @tick {t}{more}\n"));
            return;
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    /// A negated premise that held, and the whynot of what it negates.
    fn fails(&mut self, depth: usize, fact: &str) {
        let (prog, sets) = (self.prog, self.sets);
        let t = match self.session.as_deref_mut().filter(|_| self.past.is_none() && !fact.contains('?')) {
            Some(s) => neg_demo(&mut s.eval, fact, prog, sets, &mut self.made).unwrap_or_default(),
            None => String::new(),
        };
        // (a rule may say that a fact is not known where no derivation of it was found: that is no failure)
        let how = if t.lines().next().is_some_and(|l| l.ends_with(": no answer, a shrug")) { "undefined" } else { "finite failure" };
        self.line(depth, &format!("not {fact} [{how}]"));
        for l in t.lines().filter(|l| !l.is_empty()) {
            self.line(depth + 1, l);
        }
    }

    /// An aggregate's value with the members it folded, each with its derivation.
    async fn aggregate(wp: Wp<'a>, w: u32, rel: usize, i: usize, depth: usize, all: bool) {
        let mut me = wp.get();
        let prog = me.prog;
        let Some(ag) = prog.aggs.iter().find(|a| a.into == rel) else { return };
        let key = me.sets[w as usize][rel].row(i).to_vec();
        let (g, mut v) = (&key[..ag.group], key[ag.group]);
        // a group its cells share is told per cell: its subject's
        let mut id = crate::mesh::eval::fid(rel, &key);
        if ag.share.is_some() {
            if let Some((s, x)) = me.shared.get_mut(&id).and_then(|q| q.pop_front()) {
                v = x;
                id = val::hash_row(id, &[s]);
            }
        }
        let members: Vec<(String, u64)> = me.group(ag.of, ag.group, g).into_iter().map(|f| {
            let row = me.row(f).unwrap_or_default();
            let mut s = String::from("(");
            for (k, x) in row[ag.group + ag.params..].iter().enumerate() {
                if k > 0 {
                    s.push(',');
                }
                val::dict().canon(*x, &mut s);
            }
            s.push(')');
            (s, f)
        }).collect();
        // an extreme's members are the derivations that reach its value, each its own
        let mut ties: HashMap<(u64, usize), Vec<String>> = HashMap::default();
        let mut members: Vec<(u32, String, u64, usize)> = if extreme_of(&ag.op) {
            let mut out = Vec::new();
            for (m, f) in members {
                let Some(row) = me.row(f) else { continue };
                if row.get(ag.group + ag.params) != Some(&v) {
                    continue;
                }
                let (mw, mr, mi) = me.at.get(f).unwrap();
                let wits: Vec<Vec<u64>> = me.sets[mw as usize].wits(mr as usize, mi as usize);
                for (wi, wt) in wits.iter().enumerate() {
                    if wits[..wi].contains(wt) {
                        continue;
                    }
                    out.push((me.member_height(wt, ag.skip), m.clone(), f, wi));
                    ties.insert((f, wi), me.prem_rules(wt));
                }
            }
            out
        } else {
            members
                .into_iter()
                .map(|(m, f)| {
                    let (mw, mr, mi) = me.at.get(f).unwrap();
                    let wits: Vec<Vec<u64>> = me.sets[mw as usize].wits(mr as usize, mi as usize);
                    let h = wits.iter().map(|wt| me.member_height(wt, ag.skip)).min().unwrap_or(0);
                    (h, m, f, 0)
                })
                .collect()
        };
        // a member's derivations, the least signature first: it is the member's, the rest are another
        let mut alts: HashMap<u64, Vec<usize>> = HashMap::default();
        if !extreme_of(&ag.op) {
            for x in members.iter_mut() {
                let Some((mw, mr, mi)) = me.at.get(x.2) else { continue };
                let wits: Vec<Vec<u64>> = me.sets[mw as usize].wits(mr as usize, mi as usize);
                // (derivations that read the same are told once: what tells them apart is not shown)
                let mut ranked: Vec<(u32, Vec<String>, usize)> = Vec::new();
                let mut read = HashSet::default();
                for (wi, wt) in wits.iter().enumerate() {
                    if wits[..wi].contains(wt) || (wt[0] & 0xffff_ffff) >= FOLDED {
                        continue;
                    }
                    // (nor what the asking premises gave it)
                    let mut own = wt[..1].to_vec();
                    own.extend_from_slice(&wt[me.begins(wt, ag.skip).min(wt.len())..]);
                    let mut sig: Vec<String> = Self::prems(&own).into_iter().map(|p| me.show(p)).collect();
                    sig.sort();
                    if !read.insert(sig.clone()) {
                        continue;
                    }
                    ranked.push((me.member_height(wt, ag.skip), sig, wi));
                }
                ranked.sort();
                if let Some(first) = ranked.first() {
                    x.3 = first.2;
                }
                alts.insert(x.2, ranked.into_iter().skip(1).map(|r| r.2).collect());
            }
        }
        // in the order the cell lists them: height, then the projection, each key of a rank its own way
        let proj = |w: &Self, f: u64| w.row(f).map(|r| r[ag.group + ag.params..].to_vec()).unwrap_or_default();
        // (members alike in all that, by their text and what their derivation read: where each sits among the
        // workers, and the order a change brought them in, is no order)
        let told_as: HashMap<(u64, usize), String> = members
            .iter()
            .map(|m| {
                let mut t = me.show(m.2);
                if let Some((mw, mr, mi)) = me.at.get(m.2) {
                    let wt = me.sets[mw as usize].wits(mr as usize, mi as usize).get(m.3).map(|x| x.to_vec()).unwrap_or_default();
                    if !wt.is_empty() && (wt[0] & 0xffff_ffff) < FOLDED {
                        for p in Self::prems(&wt) {
                            t.push('|');
                            t.push_str(&me.show(p));
                        }
                    }
                }
                ((m.2, m.3), t)
            })
            .collect();
        members.sort_by(|a, b| {
            if ag.desc.is_empty() {
                return (a.0, &a.1, ties.get(&(a.2, a.3)), &told_as[&(a.2, a.3)], a.3).cmp(&(b.0, &b.1, ties.get(&(b.2, b.3)), &told_as[&(b.2, b.3)], b.3));
            }
            let (pa, pb) = (proj(me, a.2), proj(me, b.2));
            let keys = pa.iter().zip(&pb).enumerate().map(|(i, (&x, &y))| {
                let c = term_key(x).cmp(&term_key(y));
                if ag.desc.get(i) == Some(&true) { c.reverse() } else { c }
            });
            a.0.cmp(&b.0).then(keys.fold(std::cmp::Ordering::Equal, |o, c| o.then(c))).then(told_as[&(a.2, a.3)].cmp(&told_as[&(b.2, b.3)])).then(a.3.cmp(&b.3))
        });
        let mut vs = String::new();
        val::dict().show(v, &mut vs);
        let n = members.len();
        let s = if n == 1 { "" } else { "s" };
        let decided = prog.regions_decided.lock().unwrap().get(&(rel, g.to_vec())).map(|ls| ls.iter().map(|l| pretty(*l)).collect::<Vec<_>>().join(", "));
        let what = match decided {
            Some(by) if n == 0 => format!("no member known, the same under every value of {by}"),
            Some(by) => format!("{n} known member{s}, the same under every value of {by}"),
            None if n == 0 => "empty group".to_string(),
            None => format!("{n} member{s}"),
        };
        let seals = &ag.reads;
        let text = me.agg_text.take().unwrap_or_else(|| ag.text.clone());
        let told = me.headers.entry(format!("{text} = {vs}")).or_default();
        let at = told.iter().position(|x| *x == id).unwrap_or_else(|| {
            told.push(id);
            told.len() - 1
        });
        let mark = if at == 0 { String::new() } else { format!(" (cell {})", at + 1) };
        // a cell told once is referred to after
        if !me.seen.insert(id) {
            return me.line(depth, &format!("{text} = {vs} [above]{mark}"));
        }
        me.line(depth, &format!("{text} = {vs} [aggregate: {what}, sealed {}]{mark}", seals.join(", ")));
        for (k, (h, m, f, wi)) in members.into_iter().enumerate() {
            if k == 5 && !all {
                me.line(depth + 1, &format!("[{} more members: why all {}]", n - 5, me.query));
                break;
            }
            me.line(depth + 1, &format!("#{} {m} h={}", k + 1, said(h)));
            let Some((mw, mr, mi)) = me.at.get(f) else { continue };
            let wit = me.sets[mw as usize].wits(mr as usize, mi as usize).get(wi).map(|x| x.to_vec()).unwrap_or_default();
            if !wit.is_empty() && (wit[0] & 0xffff_ffff) < FOLDED {
                call!(me, wp, Why::body(wp, ag.skip, wit.to_vec(), depth + 2, all));
            }
            if all {
                for (j, wi) in alts.get(&f).cloned().unwrap_or_default().into_iter().enumerate() {
                    me.line(depth + 1, &format!("#{}.{} {m} [another derivation]", k + 1, j + 2));
                    let wit = me.sets[mw as usize].wits(mr as usize, mi as usize)[wi].to_vec();
                    call!(me, wp, Why::body(wp, ag.skip, wit.to_vec(), depth + 2, all));
                }
            }
        }
    }

    /// THE CELLS AS FACTS, as the current engine reflects them for rules to read: `agg_cell` (cell, value, height),
    /// `agg_sealed` (cell, relation, round), `agg_member` (cell, n, projection, height) and `agg_member_prem` (cell, n,
    /// premise). `next` picks the cells of the rules that conclude `@next`, which are data in the tick after.
    pub fn cells(&mut self, next: bool, asked: &HashSet<(usize, Vec<val::Val>, bool)>) -> [Vec<val::Val>; 4] {
        if !self.whole {
            self.settle_heights();
        }
        let prog = self.prog;
        let d = val::dict();
        let mut out: [Vec<val::Val>; 4] = Default::default();
        // a cell whose members' own body faulted never had them all: it is not sealed
        let mut unsealed: HashSet<val::Val> = HashSet::default();
        for set in prog.hole.iter().flat_map(|&h| self.sets.iter().map(move |sh| &sh[h])) {
            for i in (0..set.n).filter(|&i| !set.dead(i)) {
                let why = d.text(set.row(i)[1]).unwrap_or_default();
                if crate::shrug::reason_of(&why) == Some("fault") && !why.starts_with("agg_") {
                    unsealed.insert(set.row(i)[0]);
                }
            }
        }
        for (ai, ag) in prog.aggs.iter().enumerate() {
            let Some(cell) = &ag.cell else { continue };
            let reader = |r: &&crate::mesh::plan::Rule| r.body.iter().any(|b| matches!(b, B::Agg(i, _) if *i == ai));
            if prog.rules.iter().filter(reader).any(|r| prog.rels[r.head.rel].name.contains("@next[")) != next {
                continue;
            }
            let mut members: HashMap<Vec<val::Val>, Vec<(Vec<val::Val>, u64)>> = HashMap::default();
            let mut keys: Vec<Vec<val::Val>> = Vec::new();
            for sh in self.sets {
                let set = &sh[ag.of];
                for j in 0..set.n {
                    if set.dead(j) {
                        continue;
                    }
                    let row = if set.w == 0 { &[][..] } else { set.row(j) };
                    members.entry(row[..ag.group].to_vec()).or_insert_with_key(|k| {
                        keys.push(k.clone());
                        Vec::new()
                    }).push((row.to_vec(), crate::mesh::eval::fid(ag.of, row)));
                }
            }
            // a group whose value is a hole is a cell with no value, its members and seals said all the same
            let mut groups: Vec<(Vec<val::Val>, Option<val::Val>)> = Vec::new();
            let mut seen = HashSet::default();
            for sh in self.sets {
                let set = &sh[ag.into];
                for i in 0..set.n {
                    if set.dead(i) {
                        continue;
                    }
                    let key = set.row(i);
                    if seen.insert(key[..ag.group].to_vec()) {
                        groups.push((key[..ag.group].to_vec(), Some(key[ag.group]).filter(|&v| v != crate::mesh::eval::unk())));
                    }
                }
            }
            for key in keys {
                if seen.insert(key.clone()) {
                    groups.push((key, None));
                }
            }
            // a group asked and found empty, or held by a hole, is a cell all the same
            let mut more: Vec<(&Vec<val::Val>, bool)> = asked.iter().filter(|a| a.0 == ai).map(|a| (&a.1, a.2)).collect();
            more.sort();
            // a group its cells share is asked by each cell, the subject in its key
            let rest = |k: &[val::Val]| -> Vec<val::Val> {
                let mut k = k.to_vec();
                if let Some((_, at)) = &ag.share {
                    k.remove(*at);
                }
                k
            };
            for (g, holed) in more {
                if seen.insert(rest(g)) {
                    groups.push((rest(g), if holed { None } else { ag.empty }));
                }
            }
            // where the rule binds the group first, a group it never asked is no cell of the world
            if ag.share.is_none() && prog.looks_up(ai) && brk!("cells_unasked" => false; true) {
                groups.retain(|(g, _)| asked.contains(&(ai, g.clone(), false)) || asked.contains(&(ai, g.clone(), true)));
            }
            // an empty group has no row: the rules that read it say which, in the derivations that read none
            for (ri, r) in prog.rules.iter().enumerate().filter(|(_, r)| r.body.iter().any(|b| matches!(b, B::Agg(i, _) if *i == ai))) {
                for sh in self.sets {
                    let set = &sh[r.head.rel];
                    for i in 0..set.n {
                        for wit in set.witnesses(i) {
                            if (wit[0] & 0xffff_ffff) as usize == ri {
                                if let Some(g) = empty_group(prog, &*self, ai, &wit) {
                                    if seen.insert(g.clone()) {
                                        groups.push((g, ag.empty));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            {
                let shared = ag.share.as_ref().map(|_| more_of(asked, ai)).unwrap_or_default();
                for (g, v) in &groups {
                  let g = &g[..];
                  let members = members.get(g).map_or(&[][..], Vec::as_slice);
                  let cells: Vec<(Vec<val::Val>, Option<val::Val>)> = match &ag.share {
                      None => vec![(g.to_vec(), *v)],
                      Some((_, at)) => shared.iter().filter(|(k, _)| rest(k) == g).cloned().map(|(k, holed)| {
                          let p = val::as_int(k[*at]);
                          let v = if holed { None } else { v.zip(p).and_then(|(h, p)| crate::mesh::eval::shared_value(&ag.op, h, p)).map(val::int) };
                          (k, v)
                      }).collect(),
                  };
                  // (a cell without a value stages nothing: the tick after does not know it)
                  for (full, v) in cells.iter().filter(|c| !next || c.1.is_some()) {
                    let c = crate::mesh::eval::cell_term(cell, full);
                    let mut ms: Vec<(u32, String, Vec<val::Val>, u64)> = members.iter().map(|(row, f)| {
                        let proj = row[ag.group + ag.params..].to_vec();
                        let mut s = String::from("(");
                        for (k, x) in proj.iter().enumerate() {
                            if k > 0 {
                                s.push(',');
                            }
                            d.show(*x, &mut s);
                        }
                        s.push(')');
                        (0, s, proj, *f)
                    }).collect();
                    for m in &mut ms {
                        m.0 = self.height(m.3);
                    }
                    // an extreme's members are the derivations that reach its value, each its own
                    let mut ties: HashMap<(u64, usize), (Vec<String>, Vec<String>)> = HashMap::default();
                    let mut ms: Vec<(u32, String, Vec<val::Val>, u64, usize)> = if extreme_of(&ag.op) && v.is_some() {
                        let mut out = Vec::new();
                        for (_, s, proj, f) in ms.into_iter().filter(|m| m.2.first() == v.as_ref()) {
                            let Some((mw, mr, mi)) = self.at.get(f) else { continue };
                            let wits: Vec<Vec<u64>> = self.sets[mw as usize].wits(mr as usize, mi as usize);
                            for (wi, wt) in wits.iter().enumerate() {
                                // the same derivation found twice is one
                                if wits[..wi].contains(wt) {
                                    continue;
                                }
                                out.push((self.wit_height(wt), s.clone(), proj.clone(), f, wi));
                                ties.insert((f, wi), (self.prem_rules(wt), Self::said(&self.prem_terms(ag.skip, wt))));
                            }
                        }
                        out
                    } else {
                        ms.into_iter().map(|(h, s, p, f)| (h, s, p, f, 0)).collect()
                    };
                    // a rank over a tuple lists them in its order, each key its own way
                    ms.sort_by(|a, b| {
                        let keys = a.2.iter().zip(&b.2).enumerate().map(|(i, (&x, &y))| {
                            let c = term_key(x).cmp(&term_key(y));
                            if ag.desc.get(i) == Some(&true) { c.reverse() } else { c }
                        });
                        brk!("order_proj" => std::cmp::Ordering::Equal; a.0.cmp(&b.0)).then(keys.fold(std::cmp::Ordering::Equal, |o, c| o.then(c))).then(ties.get(&(a.3, a.4)).cmp(&ties.get(&(b.3, b.4))))
                    });
                    let h = ms.iter().map(|m| m.0).max().unwrap_or(0);
                    if let Some(v) = v {
                        out[0].extend([c, *v, val::int(h as i64)]);
                    }
                    for r in ag.reads.iter().filter(|_| brk!("no_seal" => false; !unsealed.contains(&c))) {
                        let n = self.stratum(r);
                        out[1].extend([c, d.atom(r.split('[').next().unwrap_or(r)), val::int(n as i64)]);
                    }
                    let keep = brk!("one_member" => 1; usize::MAX);
                    for (k, (h, _, proj, f, wi)) in ms.into_iter().take(keep).enumerate() {
                        let n = val::int(k as i64 + 1);
                        let list = d.list(&proj);
                        out[2].extend([c, n, list, val::int(h as i64)]);
                        let Some((mw, mr, mi)) = self.at.get(f) else { continue };
                        let wits: Vec<Vec<u64>> = self.sets[mw as usize].wits(mr as usize, mi as usize);
                        // one derivation of a member stands for it: the one reached, or the least by its premises' keys
                        let pick: Vec<Vec<val::Val>> = wits.iter().enumerate().filter(|(i, w)| !w.is_empty() && (w[0] & 0xffff_ffff) < FOLDED && (extreme_of(&ag.op) == (*i == wi) || !extreme_of(&ag.op))).map(|(_, w)| self.prem_terms(ag.skip, w)).collect();
                        if let Some(ps) = brk!("first_rep" => pick.into_iter().next(); pick.into_iter().min_by_key(|ps| Self::said(ps))) {
                            for p in ps {
                                out[3].extend([c, n, p]);
                            }
                        }
                    }
                  }
                }
            }
        }
        // a threshold's cell is each quorum a rule read: the first N members, its height the N-th's
        for (t, def) in prog.thrs.iter().enumerate() {
            let mut seen = HashSet::default();
            for (ri, r) in prog.rules.iter().enumerate().filter(|(_, r)| r.body.iter().any(|b| matches!(b, B::Pos(a) if a.rel == def.cnt))) {
                if prog.rels[r.head.rel].name.contains("@next[") != next {
                    continue;
                }
                let mut quorums = Vec::new();
                let mut zero = Vec::new();
                // where it needs none, the rule of its own that holds it: a quorum of no member
                for (zi, z) in prog.rules.iter().enumerate().filter(|(_, z)| z.rid == r.rid && z.head.rel == r.head.rel && !z.body.iter().any(|b| matches!(b, B::Pos(a) if a.rel == def.cnt))) {
                    for sh in self.sets {
                        let set = &sh[z.head.rel];
                        for i in 0..set.n {
                            for wit in set.witnesses(i) {
                                if (wit[0] & 0xffff_ffff) as usize == zi {
                                    let slots = slots_of(prog, &*self, &wit);
                                    let mut row: Vec<val::Val> = def.by.iter().map(|t| crate::mesh::eval::build(t, &slots)).collect();
                                    row.push(crate::mesh::eval::build(&def.need, &slots));
                                    if seen.insert(row.clone()) {
                                        zero.push(row);
                                    }
                                }
                            }
                        }
                    }
                }
                for sh in self.sets {
                    let set = &sh[r.head.rel];
                    for i in 0..set.n {
                        for wit in set.witnesses(i) {
                            if (wit[0] & 0xffff_ffff) as usize == ri {
                                if let Some(row) = premise_of(prog, ri, &wit, |b| matches!(b, B::Pos(a) if a.rel == def.cnt)).and_then(|p| self.row(p)) {
                                    if seen.insert(row.clone()) {
                                        quorums.push(row);
                                    }
                                }
                            }
                        }
                    }
                }
                for row in quorums.into_iter().chain(zero) {
                    let (g, n) = (&row[..def.group], val::as_int(row[def.group]).unwrap_or(0).max(0) as usize);
                    let mut key = def.cell.2.clone();
                    key.push(def.group);
                    let c = crate::mesh::eval::cell_term(&(def.cell.0, def.cell.1, key), &row);
                    let ms: Vec<_> = self.thr_members(t, g).into_iter().take(n).collect();
                    let h = ms.last().map(|m| m.0).unwrap_or(0);
                    out[0].extend([c, d.atom("true"), val::int(h as i64)]);
                    for (k, (h, proj, f)) in ms.into_iter().enumerate() {
                        let k = val::int(k as i64 + 1);
                        let list = d.list(&proj);
                        out[2].extend([c, k, list, val::int(h as i64)]);
                        let Some((mw, mr, mi)) = self.at.get(f) else { continue };
                        // the member's lowest derivation, the first by its premises' text
                        let wits = self.sets[mw as usize].wits(mr as usize, mi as usize);
                        let ps = wits.iter().filter(|w| (w[0] & 0xffff_ffff) < FOLDED).map(|w| (self.member_height(w, def.skip), self.prem_terms(def.skip, w))).min_by_key(|(h, ps)| (*h, Self::said(ps)));
                        for p in ps.into_iter().flat_map(|x| x.1) {
                            out[3].extend([c, k, p]);
                        }
                    }
                }
            }
        }
        out
    }

    /// Each value given to a front that holds another in its place, with the member that dominates it, the last word
    /// on it at the close, and the dominance rule that says so.
    fn dominations(&self) -> HashMap<(usize, Vec<val::Val>), (Vec<val::Val>, String)> {
        let given = self.prog.sub_given.lock().unwrap();
        self.prog.beaten.lock().unwrap().iter().filter(|b| given.contains(&(b.0, b.1.clone()))).map(|b| ((b.0, b.1.clone()), (b.2.clone(), b.3.clone()))).collect()
    }

    /// `dominated_by[$kernel]($fact(Rel, Book, V), $fact(Rel, Book, By), Rule)`.
    pub fn dominated(&self) -> Vec<val::Val> {
        let d = val::dict();
        let fact = |rel: usize, row: &[val::Val]| {
            let (name, book) = val::book_of(&self.prog.rels[rel].name);
            d.func(d.atom("$fact"), &[d.atom(name), d.atom(book), d.list(row)])
        };
        self.dominations().iter().flat_map(|((rel, v), (by, rule))| [fact(*rel, v), fact(*rel, by), d.atom(rule)]).collect()
    }

    /// THE LATTICES' MEMBERS AS FACTS: `lattice_member` (fact, n, height, rule) for each derivation that gives a
    /// lattice fact its value, lowest first, and `lattice_member_prem` (fact, n, premise).
    pub fn lattice_members(&mut self) -> [Vec<val::Val>; 2] {
        if !self.whole {
            self.settle_heights();
        }
        let prog = self.prog;
        let d = val::dict();
        let mut out: [Vec<val::Val>; 2] = Default::default();
        // a subsumptive value dominated is no member: its firings are the cell's history
        let beaten: HashSet<(usize, Vec<val::Val>)> = prog.beaten.lock().unwrap().iter().map(|b| (b.0, b.1.clone())).collect();
        let mut facts: Vec<Fact> = Vec::new();
        for (rel, r) in prog.rels.iter().enumerate().filter(|(_, r)| r.lat.is_some() && !r.name.starts_with('$') && !r.name.contains("[$")) {
            let (name, book) = val::book_of(&r.name);
            for w in 0..self.sets.len() {
                let set = &self.sets[w][rel];
                for i in 0..set.n {
                    if set.superseded(i) {
                        continue;
                    }
                    let row = set.row(i).to_vec();
                    if beaten.contains(&(rel, row.clone())) {
                        continue;
                    }
                    let list = d.list(&row);
                    let fact = d.func(d.atom("$fact"), &[d.atom(name), d.atom(book), list]);
                    // a join's value is one member: the join of every contribution, each said as a fact of its own
                    if matches!(r.lat.as_deref(), Some("union" | "hull" | "bitor")) {
                        let wits: Vec<Vec<u64>> = set.witnesses(i).into_iter().filter(|x| !x.is_empty() && (x[0] & 0xffff_ffff) < FOLDED).collect();
                        if wits.is_empty() {
                            continue;
                        }
                        let key = r.own.unwrap_or(row.len().saturating_sub(1));
                        let mut ps: Vec<val::Val> = Vec::new();
                        let mut h = 0u32;
                        // the value's cover, where it has one: its contributions, each a fact of its own
                        let me = crate::mesh::eval::fid(rel, &row);
                        let cover: Vec<(u32, Vec<val::Val>)> = self.joins.as_ref().and_then(|j| j.cover.get(&me).map(|cs| cs.iter().filter_map(|c| j.contribs.get(c).map(|x| (self.known(*c).unwrap_or(0), x.1.clone()))).collect())).unwrap_or_default();
                        for (hc, c) in &cover {
                            h = h.max(*hc);
                            let cl = d.list(c);
                            let p = d.func(d.atom("$fact"), &[d.atom(&format!("{name}@join")), d.atom(book), cl]);
                            if !ps.contains(&p) {
                                ps.push(p);
                            }
                        }
                        for wt in wits.iter().filter(|_| cover.is_empty()) {
                            h = h.max(self.wit_height(wt));
                            let head = &prog.rules[(wt[0] & 0xffff_ffff) as usize].head;
                            for slots in in_bound(prog, &*self, wt) {
                                let args: Vec<val::Val> = head.args.iter().map(|t| crate::mesh::eval::build(t, &slots)).collect();
                                let mut c = row[..key].to_vec();
                                c.extend_from_slice(&args[key..]);
                                let cl = d.list(&c);
                                let p = d.func(d.atom("$fact"), &[d.atom(&format!("{name}@join")), d.atom(book), cl]);
                                if !ps.contains(&p) {
                                    ps.push(p);
                                }
                            }
                        }
                        let one = val::int(1);
                        out[0].extend([fact, one, val::int(h as i64 + 1), d.atom(&format!("{name}@join"))]);
                        for p in ps {
                            out[1].extend([fact, one, p]);
                        }
                        continue;
                    }
                    // a derivation that reads the fact itself gives it nothing
                    let me = crate::mesh::eval::fid(rel, &row);
                    let wits: Vec<Vec<u64>> = set.witnesses(i).into_iter().filter(|x| !x.is_empty() && (x[0] & 0xffff_ffff) < FOLDED).collect();
                    // nor one that read a value the lattice has since improved on, unless the value was reached only
                    // through the cell's own earlier values
                    let key = &row[..r.own.unwrap_or(row.len())];
                    let own_past = |s: &Self, p: u64| s.at.get(p).is_some_and(|(pw, pr, pi)| pr as usize == rel && s.sets[pw as usize][rel].row(pi as usize).starts_with(key));
                    let fresh: Vec<Vec<u64>> = wits.iter().filter(|x| !Self::prems(x).iter().any(|&p| self.stale(p) || self.selfish(p, me))).cloned().collect();
                    let wits: Vec<Vec<u64>> = if fresh.is_empty() {
                        let past: Vec<Vec<u64>> = wits.iter().filter(|x| Self::prems(x).iter().all(|&p| if self.stale(p) { own_past(self, p) } else { !self.selfish(p, me) })).cloned().collect();
                        // a value reached only through another lattice's earlier value keeps that history
                        if past.is_empty() {
                            wits.into_iter().filter(|x| Self::prems(x).iter().all(|&p| self.stale(p) || !self.selfish(p, me))).collect()
                        } else {
                            past
                        }
                    } else {
                        fresh
                    };
                    let mut ms: Vec<Member> = wits.iter().map(|wt| self.member(wt)).collect();
                    ms.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
                    ms.dedup_by(|a, b| a.1 == b.1 && a.2 == b.2);
                    // the lowest derivation that does not read the fact itself: where the members chosen above cite
                    // each other round, one of them is said by it
                    let mut all: Vec<Member> = set.witnesses(i).into_iter().filter(|x| !x.is_empty() && (x[0] & 0xffff_ffff) < FOLDED && !Self::prems(x).contains(&me)).map(|wt| self.member(&wt)).collect();
                    all.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
                    let mut shown = String::new();
                    d.show(fact, &mut shown);
                    facts.push((fact, me, shown, ms, all.into_iter().next()));
                }
            }
        }
        // member #1 of each fact cites no fact whose member #1 cites it back, down any chain
        let ix: HashMap<u64, usize> = facts.iter().enumerate().map(|(k, f)| (f.1, k)).collect();
        let mut order: Vec<usize> = (0..facts.len()).collect();
        order.sort_by(|a, b| facts[*a].2.cmp(&facts[*b].2));
        let mut lowered = vec![false; facts.len()];
        loop {
            let next = |k: usize| -> Vec<usize> { facts[k].3.first().map(|m| m.4.iter().filter_map(|p| ix.get(p).copied()).collect()).unwrap_or_default() };
            let mut on_cycle: Option<usize> = None;
            let mut state = vec![0u8; facts.len()];
            for &s in &order {
                if state[s] != 0 || on_cycle.is_some() {
                    continue;
                }
                let mut stack: Vec<(usize, Vec<usize>)> = vec![(s, next(s))];
                state[s] = 1;
                while let Some((k, rest)) = stack.last_mut() {
                    let k = *k;
                    match rest.pop() {
                        Some(n) if state[n] == 1 => {
                            // the cycle's first fact by its text
                            let at = stack.iter().position(|x| x.0 == n).unwrap_or(0);
                            on_cycle = stack[at..].iter().map(|x| x.0).filter(|x| !lowered[*x]).min_by(|a, b| facts[*a].2.cmp(&facts[*b].2));
                            break;
                        }
                        Some(n) if state[n] == 0 => {
                            state[n] = 1;
                            let nn = next(n);
                            stack.push((n, nn));
                        }
                        Some(_) => {}
                        None => {
                            state[k] = 2;
                            stack.pop();
                        }
                    }
                }
            }
            let Some(k) = on_cycle else { break };
            lowered[k] = true;
            // the members that cited round are no derivations of it
            if let Some(low) = facts[k].4.clone() {
                facts[k].3 = vec![low];
            }
        }
        // a member's height is above its premises' own members'
        let mut ch: HashMap<usize, u32> = HashMap::default();
        fn height(k: usize, facts: &[Fact], ix: &HashMap<u64, usize>, ch: &mut HashMap<usize, u32>, seen: &mut HashSet<usize>) -> u32 {
            if let Some(h) = ch.get(&k) {
                return *h;
            }
            let Some(m) = facts[k].3.first() else { return 0 };
            let mut h = m.0;
            if seen.insert(k) {
                for p in &m.4 {
                    if let Some(&q) = ix.get(p) {
                        h = h.max(height(q, facts, ix, ch, seen) + 1);
                    }
                }
            }
            ch.insert(k, h);
            h
        }
        for k in 0..facts.len() {
            height(k, &facts, &ix, &mut ch, &mut HashSet::default());
        }
        for (k, (fact, _, _, ms, _)) in facts.into_iter().enumerate() {
            for (j, (h, _, rid, ps, _)) in ms.into_iter().enumerate() {
                let n = val::int(j as i64 + 1);
                let h = if j == 0 { ch[&k] } else { h };
                out[0].extend([fact, n, val::int(h as i64), rid]);
                for p in ps {
                    out[1].extend([fact, n, p]);
                }
            }
        }
        out
    }

    /// A derivation's premises by their text, in its order: what one of several is chosen by.
    fn said(ps: &[val::Val]) -> Vec<String> {
        let mut out: Vec<String> = ps.iter().map(|&p| {
            let mut s = String::new();
            val::dict().show(p, &mut s);
            s
        }).collect();
        out.sort();
        out
    }

    /// A derivation as a lattice fact's member: its height, its premises said and sorted, its rule, its premises as
    /// terms, and the facts it read.
    fn member(&mut self, wt: &[u64]) -> Member {
        let ps = self.prem_terms(self.lead(wt), wt);
        (self.wit_height(wt), Self::said(&ps), self.prog.rules[(wt[0] & 0xffff_ffff) as usize].rid, ps, Self::prems(wt))
    }

    /// A fact a better value of its lattice took the place of.
    fn stale(&self, f: u64) -> bool {
        self.prog.withdrawn.read().unwrap().contains(&f) || self.at.get(f).is_some_and(|(w, rel, i)| self.sets[w as usize][rel as usize].superseded(i as usize))
    }

    /// Whether premise `p` of a derivation of `me` is self-support: `me` itself, or a fact higher than `me` every
    /// derivation of which uses `me`, judged by existence and not by which derivation is lowest.
    fn selfish(&mut self, p: u64, me: u64) -> bool {
        p == me || (self.height(p) > self.height(me) && !self.founded_apart(me, p))
    }

    fn live(&self, f: u64) -> bool {
        !self.prog.withdrawn.read().unwrap().contains(&f) && self.at.get(f).is_some_and(|(w, rel, i)| {
            let s = &self.sets[w as usize][rel as usize];
            !s.dead(i as usize) && !s.superseded(i as usize)
        })
    }

    /// Does `q` have a derivation that does not use `f`? Over the dominators of the recursion `f` is in where
    /// they cover both, else by a least fixpoint over the facts higher than `f` that `q` reaches.
    fn founded_apart(&mut self, f: u64, q: u64) -> bool {
        let Some((_, rel, _)) = self.at.get(f) else { return true };
        let stratum = self.prog.rels[rel as usize].stratum;
        if !self.doms.contains_key(&stratum) {
            let d = self.dominators(rel as usize);
            self.doms.insert(stratum, d);
        }
        if let Some(Some(d)) = self.doms.get(&stratum) {
            if let (Some(&a), Some(&b)) = (d.at.get(&f), d.at.get(&q)) {
                return d.reached[b] && a != b && !(d.reached[a] && d.tin[a] <= d.tin[b] && d.tout[b] <= d.tout[a]);
            }
        }
        let hf = self.height(f);
        let mut region: Vec<u64> = Vec::new();
        let mut ix: HashMap<u64, usize> = HashMap::default();
        let mut stack = vec![q];
        while let Some(g) = stack.pop() {
            if g == f || ix.contains_key(&g) || !self.live(g) || self.height(g) <= hf {
                continue;
            }
            ix.insert(g, region.len());
            region.push(g);
            for wt in self.wits(g) {
                if (wt[0] & 0xffff_ffff) < FOLDED {
                    stack.extend(Self::prems(&wt));
                }
            }
        }
        let Some(&qi) = ix.get(&q) else { return q != f && self.live(q) };
        let mut users: Vec<Vec<usize>> = vec![Vec::new(); region.len()];
        let mut need: Vec<(usize, usize)> = Vec::new();
        let mut founded = vec![false; region.len()];
        let mut queue: Vec<usize> = Vec::new();
        for (i, &g) in region.iter().enumerate() {
            for wt in self.wits(g) {
                if (wt[0] & 0xffff_ffff) >= FOLDED {
                    queue.push(i);
                    continue;
                }
                let ps = Self::prems(&wt);
                if ps.iter().any(|&p| p == f || !self.live(p)) {
                    continue;
                }
                let inside: Vec<usize> = ps.iter().filter_map(|p| ix.get(p).copied()).collect();
                if inside.is_empty() {
                    queue.push(i);
                } else {
                    for &j in &inside {
                        users[j].push(need.len());
                    }
                    need.push((i, inside.len()));
                }
            }
        }
        while let Some(i) = queue.pop() {
            if std::mem::replace(&mut founded[i], true) {
                continue;
            }
            for &k in &users[i] {
                need[k].1 -= 1;
                if need[k].1 == 0 {
                    queue.push(need[k].0);
                }
            }
        }
        founded[qi]
    }

    /// DOMINATORS OF THE DERIVATION GRAPH of the recursion `rel` is in, its facts reached from `rel`'s: `x`
    /// dominates `y` when every derivation of `y` uses `x`. A premise outside the recursion is founded apart, so a
    /// derivation with none inside hangs from the root. `None` where a derivation reads two facts inside: it is
    /// then a tree, not a path. Cooper, Harvey and Kennedy's iteration over reverse postorder.
    fn dominators(&mut self, rel: usize) -> Option<Doms> {
        let stratum = self.prog.rels[rel].stratum;
        let mut nodes: Vec<u64> = Vec::new();
        let mut at: HashMap<u64, usize> = HashMap::default();
        let mut stack: Vec<u64> = self.sets.iter().flat_map(|sh| {
            let s = &sh[rel];
            (0..s.n).map(move |j| crate::mesh::eval::fid(rel, if s.w == 0 { &[][..] } else { s.row(j) }))
        }).collect();
        let mut wits: Vec<Vec<Vec<u64>>> = Vec::new();
        while let Some(g) = stack.pop() {
            if at.contains_key(&g) || !self.live(g) || self.at.get(g).is_none_or(|(_, r, _)| self.prog.rels[r as usize].stratum != stratum) {
                continue;
            }
            at.insert(g, nodes.len() + 1);
            nodes.push(g);
            let ws = self.wits(g);
            for wt in ws.iter().filter(|wt| (wt[0] & 0xffff_ffff) < FOLDED) {
                stack.extend(Self::prems(wt));
            }
            wits.push(ws);
        }
        let n = nodes.len() + 1;
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, ws) in wits.iter().enumerate() {
            for wt in ws {
                if (wt[0] & 0xffff_ffff) >= FOLDED {
                    preds[i + 1].push(0);
                    continue;
                }
                let mut inside: Option<usize> = None;
                let mut usable = true;
                for p in Self::prems(wt) {
                    if !self.live(p) {
                        usable = false;
                        break;
                    }
                    if let Some(&j) = at.get(&p) {
                        match inside {
                            Some(k) if k != j => return None,
                            _ => inside = Some(j),
                        }
                    }
                }
                if usable {
                    preds[i + 1].push(inside.unwrap_or(0));
                }
            }
        }
        let mut succ: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (x, ps) in preds.iter().enumerate() {
            for &p in ps {
                succ[p].push(x);
            }
        }
        const NO: usize = usize::MAX;
        let mut post = vec![NO; n];
        let mut order: Vec<usize> = Vec::with_capacity(n);
        let mut visited = vec![false; n];
        let mut st: Vec<(usize, usize)> = vec![(0, 0)];
        visited[0] = true;
        while let Some(&mut (x, ref mut k)) = st.last_mut() {
            if *k < succ[x].len() {
                let y = succ[x][*k];
                *k += 1;
                if !visited[y] {
                    visited[y] = true;
                    st.push((y, 0));
                }
            } else {
                post[x] = order.len();
                order.push(x);
                st.pop();
            }
        }
        let mut idom = vec![NO; n];
        idom[0] = 0;
        let mut changed = true;
        while changed {
            changed = false;
            for &x in order.iter().rev().skip(1) {
                let mut new = NO;
                for &p in &preds[x] {
                    if idom[p] == NO {
                        continue;
                    }
                    new = if new == NO {
                        p
                    } else {
                        let (mut a, mut b) = (p, new);
                        while a != b {
                            while post[a] < post[b] {
                                a = idom[a];
                            }
                            while post[b] < post[a] {
                                b = idom[b];
                            }
                        }
                        a
                    };
                }
                if new != NO && idom[x] != new {
                    idom[x] = new;
                    changed = true;
                }
            }
        }
        let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
        for x in 1..n {
            if idom[x] != NO {
                kids[idom[x]].push(x);
            }
        }
        let (mut tin, mut tout) = (vec![0u32; n], vec![0u32; n]);
        let mut t = 0u32;
        let mut st: Vec<(usize, usize)> = vec![(0, 0)];
        while let Some(&mut (x, ref mut k)) = st.last_mut() {
            if *k < kids[x].len() {
                let y = kids[x][*k];
                *k += 1;
                t += 1;
                tin[y] = t;
                st.push((y, 0));
            } else {
                tout[x] = t;
                st.pop();
            }
        }
        let reached = idom.iter().map(|d| *d != NO).collect();
        Some(Doms { at, tin, tout, reached })
    }

    /// A member's premises as terms, as the current engine reflects them: `$fact(rel, book, args)`, `$neg("fact")`,
    /// `$bi("l op r")`.
    fn prem_terms(&mut self, skip: usize, wit: &[u64]) -> Vec<val::Val> {
        let prog = self.prog;
        let d = val::dict();
        let rule = &prog.rules[(wit[0] & 0xffff_ffff) as usize];
        let ps = &wit[1..];
        let mut slots = vec![0u64; rule.nvars.max(1)];
        let mut bound = vec![false; rule.nvars.max(1)];
        let mut out = Vec::new();
        let mut i = 0;
        for (bi, b) in rule.body.iter().enumerate() {
            match b {
                B::Pos(_) | B::Agg(..) => {
                    let args = match b {
                        B::Pos(a) => &a.args,
                        B::Agg(_, args) => args,
                        _ => unreachable!(),
                    };
                    let Some(&p) = ps.get(i) else { continue };
                    if p == NONE {
                        i += 1;
                        continue;
                    }
                    if p & PAIR != 0 {
                        unify(args, &[ps[i + 1], ps[i + 2]], &mut slots, &mut bound);
                        i += 3;
                        continue;
                    }
                    i += 1;
                    let Some(row) = self.row(p) else { continue };
                    unify(args, &row, &mut slots, &mut bound);
                    if bi >= skip {
                        let (_, rel, _) = self.at.get(p).unwrap();
                        // a lattice's closed value is the lattice's fact
                        let rel = prog.rels.iter().position(|r| r.fin == Some(rel as usize)).unwrap_or(rel as usize);
                        let name = &prog.rels[rel].name;
                        out.push(d.fact(name, &row));
                    }
                }
                B::Neg(a) if bi >= skip => {
                    let row: Vec<val::Val> = a.args.iter().map(|t| crate::mesh::eval::build(t, &slots)).collect();
                    out.push(d.func(d.atom("$neg"), &[d.str(&text(prog, a.rel, &row))]));
                }
                B::Neg(_) => {}
                B::Op(op, l, r) => {
                    solve(op, l, r, &mut slots, &mut bound);
                    if bi >= skip {
                        let mut s = String::new();
                        render(l, &slots, &mut s);
                        s.push_str(&format!(" {op} "));
                        // a tag's operation is said as a term, its arguments spaced
                        match r {
                            T::Func(f, args) if d.text(*f).is_some_and(|t| t.starts_with('$')) => {
                                d.show(*f, &mut s);
                                s.push('(');
                                for (i, a) in args.iter().enumerate() {
                                    if i > 0 {
                                        s.push_str(", ");
                                    }
                                    render(a, &slots, &mut s);
                                }
                                s.push(')');
                            }
                            _ => render(r, &slots, &mut s),
                        }
                        out.push(d.func(d.atom("$bi"), &[d.str(&s)]));
                    }
                }
            }
        }
        out
    }

    /// The premises of a derivation by rule `wit[0]`, in the body's order: each fact read, each builtin with its
    /// values, each negation.
    async fn body(wp: Wp<'a>, skip: usize, wit: Vec<u64>, depth: usize, all: bool) {
        let mut me = wp.get();
        let prog = me.prog;
        let rule = &prog.rules[(wit[0] & 0xffff_ffff) as usize];
        let ps = &wit[1..];
        let mut slots = vec![0u64; rule.nvars.max(1)];
        let mut bound = vec![false; rule.nvars.max(1)];
        let mut i = 0;
        // in a world with no aggregate a fact read is walked after the body's negations are shown, which number
        // their variables in that order
        let plain = me.session.as_deref().is_none_or(|s| s.eval.plain);
        let before = std::mem::take(&mut me.out);
        let mut parts: Vec<(usize, String, Option<(u64, Option<String>)>)> = Vec::new();
        let mut opens: Vec<crate::mesh::plan::Atom> = Vec::new();
        // the premise being said: its lines are told in the order the current engine's firing keeps the premises
        let mut now: Option<usize> = None;
        // what the whole firing binds: a builtin is said with the values the premises after it give
        let (mut fin, mut fb) = (slots.clone(), bound.clone());
        if let Some(row) = me.head.take().and_then(|f| me.row(f)) {
            unify(&rule.head.args, &row, &mut fin, &mut fb);
        }
        let mut j = 0;
        for b in &rule.body {
            match b {
                B::Pos(a) => {
                    match ps.get(j) {
                        Some(&p) if p != NONE && p & PAIR != 0 => j += 2,
                        Some(&p) => {
                            if let Some(row) = me.row(p) {
                                unify(&a.args, &row, &mut fin, &mut fb);
                            }
                        }
                        None => {}
                    }
                    j += 1;
                }
                B::Agg(..) => j += if ps.get(j).is_some_and(|&p| p != NONE && p & PAIR != 0) { 3 } else { 1 },
                B::Op(op, l, r) => solve(op, l, r, &mut fin, &mut fb),
                _ => {}
            }
        }
        for (bi, b) in rule.body.iter().enumerate() {
            // the premises an aggregate's members share with the rule before it are the rule's, not the member's;
            // a call and the equalities a rule answered on demand was given are not its own
            let given = bi >= rule.body.len() - rule.added || bi == 0 && matches!(b, B::Pos(a) if prog.rels[a.rel].name.starts_with("$call"));
            if bi < skip || given {
                match b {
                    B::Pos(a) => {
                        if let Some(row) = ps.get(i).and_then(|&p| me.row(p)) {
                            unify(&a.args, &row, &mut slots, &mut bound);
                        }
                        i += 1;
                    }
                    B::Op(op, l, r) => solve(op, l, r, &mut slots, &mut bound),
                    _ => {}
                }
                continue;
            }
            if let Some(was) = now.replace(bi) {
                parts.push((was, std::mem::take(&mut me.out), None));
            }
            match b {
                B::Pos(a) if prog.thrs.iter().any(|t| t.cnt == a.rel) => {
                    let Some(&p) = ps.get(i) else { continue };
                    i += 1;
                    if let Some(row) = me.row(p) {
                        unify(&a.args, &row, &mut slots, &mut bound);
                        let t = prog.thrs.iter().position(|t| t.cnt == a.rel).unwrap();
                        call!(me, wp, Why::quorum(wp, t, row.clone(), rule, slots.clone(), bound.clone(), depth, all));
                    }
                }
                B::Pos(_) | B::Agg(..) => {
                    let args = match b {
                        B::Pos(a) => &a.args,
                        B::Agg(_, args) => args,
                        _ => unreachable!(),
                    };
                    let Some(&p) = ps.get(i) else { continue };
                    if p == NONE {
                        i += 1;
                        // an empty group: the value it has where no member is
                        if let B::Agg(n, args) = b {
                            let ag = &prog.aggs[*n];
                            if let Some(v) = ag.empty {
                                unify(&args[ag.group..], &[v], &mut slots, &mut bound);
                                let text = books(prog, rule, &subst(&ag.text, &rule.names, &slots, &bound));
                                let mut vs = String::new();
                                val::dict().show(v, &mut vs);
                                let seals = &ag.reads;
                                me.line(depth, &format!("{text} = {vs} [aggregate: empty group, sealed {}]", seals.join(", ")));
                            }
                        }
                    } else if p & PAIR != 0 {
                        let (t, x, y) = ((p & !PAIR) as usize, ps[i + 1], ps[i + 2]);
                        unify(args, &[x, y], &mut slots, &mut bound);
                        call!(me, wp, Why::pair(wp, t, x, y, depth, all));
                        i += 3;
                    } else {
                        if let Some(mut row) = me.row(p) {
                            // a group its cells share has the value of this cell's subject
                            if let B::Agg(n, _) = b {
                                let ag = &prog.aggs[*n];
                                if let Some((t, _)) = &ag.share {
                                    let s = crate::mesh::eval::build(t, &slots);
                                    let v = val::as_int(s).and_then(|x| crate::mesh::eval::shared_value(&ag.op, row[ag.group], x)).map(val::int).unwrap_or(crate::mesh::eval::unk());
                                    me.shared.entry(p).or_default().push_back((s, v));
                                    row[ag.group] = v;
                                }
                            }
                            unify(args, &row, &mut slots, &mut bound);
                        }
                        // an aggregate is said with the values of its group
                        let at = if let B::Agg(n, _) = b { Some(books(prog, rule, &subst(&prog.aggs[*n].text, &rule.names, &slots, &bound))) } else { None };
                        // an open answer is said open, not walked, with the values the rest of the body gives it
                        if let (true, B::Pos(a)) = (me.row(p).is_some_and(|r| r.contains(&crate::mesh::eval::any())), b) {
                            me.line(depth, &format!("\u{0}{}\u{0}", opens.len()));
                            opens.push(a.clone());
                        } else if plain {
                            parts.push((bi, std::mem::take(&mut me.out), Some((p, at))));
                        } else {
                            me.agg_text = at.or(me.agg_text.take());
                            call!(me, wp, Why::tell(wp, p, depth, all));
                        }
                        i += 1;
                    }
                }
                B::Neg(a) => {
                    // (it waited for the premise that binds it, which may be written after it)
                    let (vals, set): (Vec<val::Val>, Vec<bool>) = (0..slots.len()).map(|v| if bound[v] { (slots[v], true) } else { (fin[v], fb[v]) }).unzip();
                    let fact = neg_text(prog, a.rel, &a.args, &vals, &set);
                    me.fails(depth, &fact);
                }
                // a threshold that asks for none holds with no member (plan.rs writes it as a test of its need)
                B::Op(op, _, T::Const(nth)) if op == "<=thr" => {
                    let id = crate::mesh::plan::rule_id(&rule.text);
                    if let Some(t) = prog.thrs.iter().find(|t| t.cell.0 == id && Some(t.cell.1) == val::as_int(*nth)) {
                        let text = books(prog, rule, &subst(&t.text, &rule.names, &slots, &bound));
                        me.line(depth, &format!("{text} [quorum: the first 0 members]"));
                    }
                }
                B::Op(op, l, r) => {
                    solve(op, l, r, &mut slots, &mut bound);
                    // a pattern matched against a value binds what it leaves open
                    if op == "=" && ground(l, &bound) != ground(r, &bound) {
                        let (pat, v) = if ground(l, &bound) { (r, l) } else { (l, r) };
                        unify(std::slice::from_ref(pat), &[crate::mesh::eval::build(v, &slots)], &mut slots, &mut bound);
                    }
                    for v in 0..slots.len() {
                        if !bound[v] && fb[v] {
                            slots[v] = fin[v];
                        }
                    }
                    let mut s = String::new();
                    render(l, &slots, &mut s);
                    s.push_str(&format!(" {op} "));
                    render(r, &slots, &mut s);
                    s.push_str(" [builtin]");
                    me.line(depth, &s);
                }
            }
        }
        let tail = std::mem::replace(&mut me.out, before);
        parts.push((now.unwrap_or(0), tail, None));
        if parts.iter().any(|p| p.0 != parts[0].0) {
            let r = (wit[0] & 0xffff_ffff) as usize;
            let places = match me.places.get(&r) {
                Some(p) => p.clone(),
                None => {
                    let id = rule.text.split_whitespace().next().unwrap_or("");
                    let p = me.session.as_deref().and_then(|s| s.eval.plan_places(id)).filter(|p| p.len() + rule.added == rule.body.len());
                    me.places.insert(r, p.clone());
                    p
                }
            };
            if let Some(places) = places {
                parts.sort_by_key(|p| places[p.0]);
            }
        }
        for v in 0..slots.len() {
            if !bound[v] && fb[v] {
                (slots[v], bound[v]) = (fin[v], true);
            }
        }
        for (k, a) in opens.iter().enumerate() {
            let said = format!("open {} [builtin]", neg_text(prog, a.rel, &a.args, &slots, &bound));
            let mark = format!("\u{0}{k}\u{0}");
            parts.iter_mut().for_each(|p| p.1 = p.1.replace(&mark, &said));
        }
        for (_, text, read) in parts {
            me.out.push_str(&text);
            let Some((p, at)) = read else { continue };
            if at.is_some() {
                me.agg_text = at;
            }
            call!(me, wp, Why::tell(wp, p, depth, all));
        }
    }

    /// The members of threshold `t`'s group `g`, each with its height, lowest first.
    pub fn members_of(&mut self, t: usize, g: &[val::Val]) -> Vec<(u32, Vec<val::Val>)> {
        self.thr_members(t, g).into_iter().map(|(h, vs, _)| (h, vs)).collect()
    }

    /// The members of a threshold's group, each with its height, lowest first.
    fn thr_members(&mut self, t: usize, g: &[val::Val]) -> Vec<(u32, Vec<val::Val>, u64)> {
        let def = &self.prog.thrs[t];
        let (of, n) = (def.of, def.group);
        let mut ms = Vec::new();
        for (w, sh) in self.sets.iter().enumerate() {
            let set = &sh[of];
            for j in 0..set.n {
                if set.dead(j) {
                    continue;
                }
                let row = set.row(j);
                if &row[..n] == g {
                    let f = crate::mesh::eval::fid(of, row);
                    self.at.meet(f, (w as u32, of as u32, j as u32));
                    ms.push((0, row[n..].to_vec(), f));
                }
            }
        }
        for m in &mut ms {
            m.0 = self.height(m.2);
        }
        let show = |vs: &[val::Val]| vs.iter().map(|v| {
            let mut s = String::new();
            val::dict().show(*v, &mut s);
            s
        }).collect::<Vec<_>>();
        ms.sort_by_cached_key(|m| (m.0, show(&m.1)));
        ms
    }

    /// The round the current engine ranks a relation in, which it seals an aggregate's reads at.
    fn stratum(&mut self, rel: &str) -> u32 {
        if self.rounds.is_none() {
            self.rounds = Some(self.session.as_deref_mut().map(|s| s.eval.rounds_by_name()).unwrap_or_default());
        }
        self.rounds.as_ref().and_then(|r| r.get(rel)).copied().unwrap_or(0)
    }

    /// `at_least(N, ...)` held: the first N of its members.
    #[allow(clippy::too_many_arguments)]
    async fn quorum(wp: Wp<'a>, t: usize, row: Vec<val::Val>, rule: &'a crate::mesh::plan::Rule, slots: Vec<val::Val>, bound: Vec<bool>, depth: usize, all: bool) {
        let mut me = wp.get();
        let g = row[..row.len() - 1].to_vec();
        let n = val::as_int(row[row.len() - 1]).unwrap_or(0).max(0) as usize;
        let text = books(me.prog, rule, &subst(&me.prog.thrs[t].text, &rule.names, &slots, &bound));
        me.line(depth, &format!("{text} [quorum: the first {n} member{}]", if n == 1 { "" } else { "s" }));
        let ms = me.thr_members(t, &g);
        for (k, (h, vals, f)) in ms.into_iter().take(n).enumerate() {
            let mut s = String::from("(");
            for (j, v) in vals.iter().enumerate() {
                if j > 0 {
                    s.push(',');
                }
                val::dict().show(*v, &mut s);
            }
            s.push(')');
            me.line(depth + 1, &format!("#{} {s} h={}", k + 1, said(h)));
            if let Some((w, rel, i)) = me.at.get(f) {
                // (the member's lowest derivation, by what it reads: whichever came first is the world's history)
                let wits: Vec<Vec<u64>> = me.sets[w as usize].wits(rel as usize, i as usize);
                let wit = match wits.iter().all(|wt| !wt.is_empty() && (wt[0] & 0xffff_ffff) < FOLDED) {
                    true => {
                        let keys: Vec<(u32, Vec<String>)> = wits.iter().map(|wt| {
                            let m = me.member(wt);
                            (m.0, m.1)
                        }).collect();
                        (0..wits.len()).min_by(|&a, &b| keys[a].cmp(&keys[b])).map(|k| wits[k].clone())
                    }
                    false => wits.into_iter().next(),
                }
                .unwrap_or_default();
                if !wit.is_empty() && (wit[0] & 0xffff_ffff) < FOLDED {
                    call!(me, wp, Why::body(wp, me.prog.thrs[t].skip, wit.to_vec(), depth + 2, all));
                }
            }
        }
    }

    /// Every fact's height at once: a fact is settled by its first derivation whose premises all are, so a recursion
    /// through a fact still open never stands for it.
    fn settle_heights(&mut self) {
        let n = self.at.len();
        self.build_joins();
        let all = 0..(n + self.joins.as_ref().unwrap().nodes()) as u32;
        self.whole = self.settle_over(all.collect());
    }

    /// The heights of `roots` and of all they stand on, as the world gives them, beside those settled before; false
    /// where a wall stopped it, what was settled by then kept.
    fn settle_over(&mut self, roots: Vec<u32>) -> bool {
        self.build_joins();
        let n = self.at.len();
        let mut joins = self.joins.take().unwrap();
        joins.cover = HashMap::default();
        let whole = if joins.ids.is_empty() {
            let mut s = std::mem::take(&mut self.settled).of(n);
            let whole = self.settle(&joins, None, &roots, &mut s, None);
            self.settled = s;
            whole
        } else {
            // a value's cover is chosen by the heights its history gives, over all that was asked
            self.roots.extend(roots);
            let n = n + joins.nodes();
            let (mut first, mut met) = (Settled::default().of(n), Vec::new());
            let roots = std::mem::take(&mut self.roots);
            let mut whole = self.settle(&joins, None, &roots, &mut first, Some(&mut met));
            self.roots = roots;
            joins.cover = self.covers(&joins, &first);
            joins.covering = joins.cover.values().flatten().copied().collect();
            let mut s = Settled::default().of(n);
            whole &= self.settle(&joins, Some(&first), &met, &mut s, None);
            self.settled = s;
            whole
        };
        self.joins = Some(joins);
        whole
    }

    /// A fact's or a contribution's place in the columns the heights are kept in.
    fn node(&self, joins: Option<&Joins>, f: u64) -> Option<u32> {
        if let Some(&k) = joins.and_then(|j| j.node.get(&f)) {
            return Some(self.at.len() as u32 + k);
        }
        self.at.pos(f).map(|p| p as u32)
    }

    /// The members of an aggregate's or a threshold's group: the facts of `of` whose first `n` values are `g`.
    fn group(&mut self, of: usize, n: usize, g: &[val::Val]) -> Vec<u64> {
        let sets = self.sets;
        let by = self.groups.entry((of, n)).or_insert_with(|| {
            let mut by: Vec<(u64, u64, (u32, u32))> = Vec::new();
            for (w, sh) in sets.iter().enumerate() {
                let s = &sh[of];
                for j in (0..s.n).filter(|&j| !s.dead(j)) {
                    let r = if s.w == 0 { &[][..] } else { s.row(j) };
                    by.push((val::hash_row(0, &r[..n]), crate::mesh::eval::fid(of, r), (w as u32, j as u32)));
                }
            }
            // (stable: a group's members stay in the order the workers hold them)
            by.sort_by_key(|x| x.0);
            by
        });
        let h = val::hash_row(0, g);
        let from = by.partition_point(|x| x.0 < h);
        by[from..].iter().take_while(|x| x.0 == h).map(|&(_, f, (w, j))| {
            self.at.meet(f, (w, of as u32, j));
            f
        }).collect()
    }

    /// What `node` stands on: each derivation with how it folds its premises, the height it has before them and its
    /// premises. A join's value stands on its history, or (`first`, the heights that gives) on its cover, a
    /// contribution in a cover on its firings that read only what is lower than it.
    fn stands_on(&mut self, joins: &Joins, first: Option<&Settled>, node: u32) -> Vec<Der> {
        let prog = self.prog;
        let at = self.at.clone();
        let n = if joins.ids.is_empty() { usize::MAX } else { at.len() };
        let of = |k: Fold, ps: Vec<(u64, u32)>| -> Option<Der> {
            let mut on: Vec<(u32, u32)> = Vec::with_capacity(ps.len());
            for (p, up) in ps {
                match (joins.node.get(&p), &k) {
                    (Some(&c), _) => on.push((n as u32 + c, up)),
                    (None, _) => match at.pos(p) {
                        Some(p) => on.push((p as u32, up)),
                        // (a premise no worker holds founds nothing)
                        None if matches!(k, Fold::Nth(_)) => {}
                        None => return None,
                    },
                }
            }
            on.sort_unstable();
            on.dedup();
            Some(Der { k, on })
        };
        let flat = |ps: Vec<u64>| ps.into_iter().map(|p| (p, 0)).collect::<Vec<_>>();
        if node as usize >= n + joins.ids.len() {
            // (what a value counts is as high as the lowest contribution that counts it)
            return joins.counted_by[node as usize - n - joins.ids.len()].iter().filter_map(|&c| of(Fold::Max, vec![(c, 0)])).collect();
        }
        if node as usize >= n {
            let c = joins.ids[node as usize - n];
            let hc = first.filter(|_| joins.covering.contains(&c)).map(|h1| (h1, h1.get(node).unwrap_or(u32::MAX)));
            let mut out = Vec::new();
            let (rel, row, wits) = &joins.contribs[&c];
            let staged = PAST.get().is_some_and(|m| m.contains_key(&text(prog, *rel, row)));
            for wt in wits {
                if (wt[0] & 0xffff_ffff) >= FOLDED {
                    if staged {
                        out.extend(of(Fold::Rule, Vec::new()));
                        continue;
                    }
                    return vec![Der::given()];
                }
                let ps = Self::prems(wt);
                // a cover's contribution is explained by its firings below it
                if hc.is_some_and(|(h1, hc)| ps.iter().any(|&p| self.node(Some(joins), p).and_then(|p| h1.get(p)).is_none_or(|h| h >= hc))) {
                    continue;
                }
                out.extend(of(Fold::Rule, self.reads(wt, 0)));
            }
            return out;
        }
        let (f, (w, rel, i)) = at.entry(node as usize);
        let (rel, i) = (rel as usize, i as usize);
        let sets = self.sets;
        let set = &sets[w as usize][rel];
        if let Some(t) = prog.thrs.iter().position(|t| t.cnt == rel) {
            let row = set.row(i);
            let k = val::as_int(row[row.len() - 1]).unwrap_or(0).max(1) as usize;
            let ms = self.group(prog.thrs[t].of, row.len() - 1, &row[..row.len() - 1]);
            return of(Fold::Nth(k), flat(ms)).into_iter().collect();
        }
        // (a cell its data's layer released is the cell)
        if let Some(ag) = prog.aggs.iter().find(|a| a.into == rel || a.read == rel) {
            let ms = self.group(ag.of, ag.group, &set.row(i)[..ag.group]);
            return of(Fold::Max, flat(ms)).into_iter().collect();
        }
        if first.is_some() {
            if let Some(cv) = joins.cover.get(&f) {
                return of(Fold::Rule, flat(cv.clone())).into_iter().collect();
            }
        }
        if let Some(&(prev, c)) = joins.step.get(&f) {
            // a value stands on what it counts, whichever contributions brought it first
            if let Some(crate::mesh::store::Order::Join(op)) = set.lat {
                let row = set.row(i);
                let (key, v) = (Joins::key(rel, &row[..row.len() - 1]), row[row.len() - 1]);
                let was: HashSet<_> = prev.and_then(|p| self.row(p)).map(|r| Joins::counts(op, r[r.len() - 1])).into_iter().flatten().collect();
                let new = Joins::counts(op, v).into_iter().filter(|a| !was.contains(a)).map(|(k, a)| joins.atom.get(&(key, k, a)).map(|&x| ((n + joins.ids.len()) as u32 + x, 1)));
                if let Some(mut on) = new.collect::<Option<Vec<_>>>().filter(|on| !on.is_empty()) {
                    on.extend(prev.and_then(|p| at.pos(p)).map(|p| (p as u32, 0)));
                    return vec![Der { k: Fold::Max, on }];
                }
            }
            return of(Fold::Rule, flat(prev.into_iter().chain([c]).collect())).into_iter().collect();
        }
        // a lattice's closed value is its cell
        if let Some(l) = prog.rels.iter().position(|r| r.fin == Some(rel)) {
            return of(Fold::Max, vec![(at.meet_row(sets, l, set.row(i)), 0)]).into_iter().collect();
        }
        let mut wits = self.wits(f);
        let mut out = Vec::new();
        if self.staged_in(rel, f) {
            wits.retain(|wt| (wt[0] & 0xffff_ffff) != AXIOM);
            out.extend(of(Fold::Rule, Vec::new()));
        }
        if out.is_empty() && wits.is_empty() || wits.iter().any(|wt| (wt[0] & 0xffff_ffff) >= FOLDED) {
            return vec![Der::given()];
        }
        // (an aggregate's member stands on what is its own, not on what the rule read before the aggregate)
        let skip = prog.aggs.iter().find(|a| a.of == rel).map_or(0, |a| a.skip);
        out.extend(wits.iter().filter_map(|wt| of(Fold::Rule, self.reads(wt, skip))));
        out
    }

    /// The least heights of `roots` and of all below them, written into `s`: the facts that stand on one another
    /// round (a component of the derivation graph, by Tarjan's walk) are settled together once all below them is, so
    /// what is held at once is the walk's path and one component, never the graph. False where a wall stopped it.
    fn settle(&mut self, joins: &Joins, first: Option<&Settled>, roots: &[u32], s: &mut Settled, mut met: Option<&mut Vec<u32>>) -> bool {
        struct Frame {
            v: u32,
            low: u32,
            ders: Vec<Der>,
            /// The next premise to walk: a derivation and its premise.
            at: (usize, usize),
        }
        let (mut open, mut path): (Vec<u32>, Vec<Frame>) = (Vec::new(), Vec::new());
        let mut order = 0u32;
        let mut n = 0usize;
        for &r in roots {
            if *s.order(r) != 0 {
                continue;
            }
            let mut enter = Some(r);
            loop {
                if let Some(v) = enter.take() {
                    n += 1;
                    if n.is_multiple_of(1024) && self.halted() {
                        return false;
                    }
                    order += 1;
                    *s.order(v) = order;
                    open.push(v);
                    if let Some(m) = met.as_deref_mut() {
                        m.push(v);
                        // (every contribution of a value held is there to be chosen for its cover)
                        if (v as usize) < self.at.len() {
                            let more = joins.of_live.get(&self.at.entry(v as usize).0).into_iter().flatten();
                            let more: Vec<(u32, u32)> = more.filter_map(|c| joins.node.get(c)).map(|c| (self.at.len() as u32 + c, 0)).collect();
                            let mut ders = self.stands_on(joins, first, v);
                            ders.push(Der { k: Fold::None, on: more });
                            path.push(Frame { v, low: order, ders, at: (0, 0) });
                            continue;
                        }
                    }
                    let ders = self.stands_on(joins, first, v);
                    path.push(Frame { v, low: order, ders, at: (0, 0) });
                }
                let Some(top) = path.last_mut() else { break };
                while let Some(d) = top.ders.get(top.at.0) {
                    let Some(&(p, _)) = d.on.get(top.at.1) else {
                        top.at = (top.at.0 + 1, 0);
                        continue;
                    };
                    top.at.1 += 1;
                    match *s.order(p) {
                        0 => {
                            enter = Some(p);
                            break;
                        }
                        Settled::CLOSED => {}
                        o => top.low = top.low.min(o),
                    }
                }
                if enter.is_some() {
                    continue;
                }
                let done = path.pop().unwrap();
                if let Some(up) = path.last_mut() {
                    up.low = up.low.min(done.low);
                }
                if done.low != *s.order(done.v) {
                    continue;
                }
                let from = open.iter().rposition(|&x| x == done.v).unwrap();
                let part = open.split_off(from);
                match part.as_slice() {
                    [v] if !done.ders.iter().any(|d| d.on.iter().any(|p| p.0 == *v)) => {
                        if let Some(h) = done.ders.iter().filter_map(|d| d.height(s)).min() {
                            s.set(*v, h);
                        }
                    }
                    _ => {
                        drop(done);
                        if !self.settle_part(joins, first, &part, s) {
                            return false;
                        }
                    }
                }
                for v in part {
                    *s.order(v) = Settled::CLOSED;
                }
            }
        }
        true
    }

    /// The facts of one component, lowest first (Knuth's generalisation of Dijkstra), all below them settled.
    fn settle_part(&mut self, joins: &Joins, first: Option<&Settled>, part: &[u32], s: &mut Settled) -> bool {
        use std::cmp::Reverse;
        let here: HashMap<u32, u32> = part.iter().enumerate().map(|(k, &v)| (v, k as u32)).collect();
        // each derivation: the fact it derives, how it folds, how many premises are open, the highest so far
        let mut ders: Vec<(u32, Fold, u32, u32)> = Vec::new();
        // a premise inside, the derivation that reads it, and how far above
        let mut reads: Vec<(u32, u32, u32)> = Vec::new();
        const COMES: u32 = 1 << 31;
        let mut heap = std::collections::BinaryHeap::new();
        for (k, &v) in part.iter().enumerate() {
            if k % 1024 == 1023 && self.halted() {
                return false;
            }
            for d in self.stands_on(joins, first, v) {
                let id = ders.len() as u32;
                let inside = d.on.iter().filter(|p| here.contains_key(&p.0)).count();
                if inside == 0 {
                    heap.extend(d.height(s).map(|h| Reverse((h, k as u32))));
                    continue;
                }
                let mut high = 0;
                let mut founded = true;
                for (p, up) in &d.on {
                    match (here.get(p), &d.k) {
                        (Some(&p), _) => reads.push((p, id, *up)),
                        // (the n-th to come is the height of a quorum: those below come at their heights)
                        (None, Fold::Nth(_)) => heap.extend(s.get(*p).map(|h| Reverse((h, COMES | id)))),
                        (None, _) => match s.get(*p) {
                            Some(h) => high = high.max(h + up),
                            None => founded = false,
                        },
                    }
                }
                let need = match d.k {
                    Fold::Nth(n) => n as u32,
                    Fold::None => 0,
                    _ if founded => inside as u32,
                    _ => 0,
                };
                ders.push((k as u32, d.k, need, high));
            }
        }
        reads.sort_unstable();
        let mut done = vec![false; part.len()];
        while let Some(Reverse((h, x))) = heap.pop() {
            let mut come = |d: u32, up: u32, heap: &mut std::collections::BinaryHeap<Reverse<(u32, u32)>>| {
                let der = &mut ders[d as usize];
                if der.2 == 0 {
                    return;
                }
                der.2 -= 1;
                der.3 = der.3.max(h + up);
                if der.2 == 0 {
                    heap.push(Reverse((if matches!(der.1, Fold::Rule) { der.3 + 1 } else { der.3 }, der.0)));
                }
            };
            if x & COMES != 0 {
                come(x & !COMES, 0, &mut heap);
                continue;
            }
            if std::mem::replace(&mut done[x as usize], true) {
                continue;
            }
            s.set(part[x as usize], h);
            let from = reads.partition_point(|r| r.0 < x);
            for r in reads[from..].iter().take_while(|r| r.0 == x) {
                come(r.1, r.2, &mut heap);
            }
        }
        true
    }

    /// Whether what the machine gives (the clock of `--budget`, the memory the process may use) stops the heights
    /// here. What was told goes on by each fact's first derivation, and the answer says so. Heights a rule reads
    /// (no question, or one a rule asks) have no answer to say it in: past the memory the evaluation spills, and they are settled whole.
    fn halted(&mut self) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        self.ranked += 1024;
        if self.stopped.is_none() {
            let until = crate::mesh::DEADLINE.load(Relaxed);
            if until > 0 && crate::mesh::trace_start().elapsed().as_millis() as u64 >= until {
                self.stopped = Some("the clock wall that --budget set");
            } else if !self.query.is_empty() && !self.reflected && crate::engine::MEMORY_FULL.load(Relaxed) {
                self.stopped = Some("the memory the process may use");
            } else if self.ranked > RANKED && !self.query.is_empty() {
                self.stopped = Some("a limit of 1 M facts read to rank derivations");
            }
        }
        self.stopped.is_some()
    }

    /// Each join lattice's history: its contributions, each value's step, each key's value held.
    fn build_joins(&mut self) {
        if self.joins.is_some() {
            return;
        }
        let prog = self.prog;
        let sets = self.sets;
        let mut j = Joins::default();
        for rel in (0..prog.rels.len()).filter(|&r| is_join(prog, r)) {
            for sh in sets {
                let set = &sh[rel];
                let Some(crate::mesh::store::Order::Join(op)) = set.lat else { continue };
                let mut last: HashMap<Vec<val::Val>, u64> = HashMap::default();
                let mut keys: HashMap<Vec<val::Val>, Vec<u64>> = HashMap::default();
                for i in 0..set.n {
                    let row = set.row(i).to_vec();
                    let (key, v) = (row[..row.len() - 1].to_vec(), row[row.len() - 1]);
                    let f = crate::mesh::eval::fid(rel, &row);
                    for (k, wt) in set.witnesses(i).into_iter().enumerate() {
                        let cvs: Vec<val::Val> = if (wt[0] & 0xffff_ffff) >= FOLDED {
                            vec![v]
                        } else {
                            let head = &prog.rules[(wt[0] & 0xffff_ffff) as usize].head;
                            in_bound(prog, &*self, &wt).iter().map(|slots| {
                                let x = crate::mesh::eval::build(head.args.last().unwrap(), slots);
                                crate::mesh::join::value(op, x).unwrap_or(x)
                            }).collect()
                        };
                        for cv in cvs {
                        let mut c = key.clone();
                        c.push(cv);
                        let cid = crate::mesh::eval::fid(rel + JOINC, &c);
                        let e = j.contribs.entry(cid).or_insert_with(|| (rel, c, Vec::new()));
                        if !e.2.iter().any(|x| x[..] == *wt) {
                            e.2.push(wt.to_vec());
                        }
                        let ks = keys.entry(key.clone()).or_default();
                        if !ks.contains(&cid) {
                            ks.push(cid);
                        }
                        if k == 0 && !j.step.contains_key(&f) {
                            let prev = last.get(&key).copied().filter(|_| v != cv);
                            j.step.insert(f, (prev, cid));
                        }
                        }
                    }
                    last.insert(key, f);
                }
                for (key, f) in last {
                    j.of_live.insert(f, keys.remove(&key).unwrap_or_default());
                }
            }
        }
        j.ids = j.contribs.keys().copied().collect();
        j.ids.sort_unstable();
        for &c in &j.ids {
            let (rel, row, _) = &j.contribs[&c];
            let Some(op) = prog.rels[*rel].lat.as_deref().and_then(crate::mesh::join::Join::of) else { continue };
            let key = Joins::key(*rel, &row[..row.len() - 1]);
            for (k, a) in Joins::counts(op, row[row.len() - 1]) {
                let x = *j.atom.entry((key, k, a)).or_insert(j.counted_by.len() as u32);
                if x as usize == j.counted_by.len() {
                    j.counted_by.push(Vec::new());
                }
                j.counted_by[x as usize].push(c);
            }
        }
        j.node = j.ids.iter().enumerate().map(|(k, &c)| (c, k as u32)).collect();
        self.joins = Some(j);
    }

    /// Each value held's cover: of the contributions lower than it, by height and then text, each that counts
    /// something the ones before it did not, then none that the rest count in full.
    fn covers(&self, j: &Joins, h1: &Settled) -> HashMap<u64, Vec<u64>> {
        let h1 = |f: u64| self.node(Some(j), f).and_then(|v| h1.get(v));
        let mut out = HashMap::default();
        for (&f, cids) in &j.of_live {
            let Some(hf) = h1(f) else { continue };
            let Some((w, rel, i)) = self.at.get(f) else { continue };
            let set = &self.sets[w as usize][rel as usize];
            let Some(crate::mesh::store::Order::Join(op)) = set.lat else { continue };
            let v = *set.row(i as usize).last().unwrap();
            let mut order: Vec<(u32, String, u64)> = cids.iter().filter_map(|c| {
                let hc = h1(*c)?;
                (hc < hf).then(|| (hc, j.contribs[c].1.iter().map(|x| canon_text(*x)).collect::<Vec<_>>().join(","), *c))
            }).collect();
            order.sort();
            let want = cover_atoms(op, v, v);
            let mut count: HashMap<val::Val, usize> = HashMap::default();
            let mut chosen: Vec<(u64, Vec<val::Val>)> = Vec::new();
            if want.is_empty() {
                chosen.extend(order.first().map(|x| (x.2, Vec::new())));
            }
            for (_, _, c) in order {
                let atoms = cover_atoms(op, *j.contribs[&c].1.last().unwrap(), v);
                if !want.is_empty() && atoms.iter().any(|a| !count.contains_key(a)) {
                    for a in &atoms {
                        *count.entry(*a).or_default() += 1;
                    }
                    chosen.push((c, atoms));
                }
            }
            if want.iter().any(|a| !count.contains_key(a)) || chosen.is_empty() {
                continue;
            }
            let mut k = 0;
            while k < chosen.len() && !want.is_empty() {
                if chosen[k].1.iter().all(|a| count[a] >= 2) {
                    for a in &chosen[k].1 {
                        *count.get_mut(a).unwrap() -= 1;
                    }
                    chosen.remove(k);
                } else {
                    k += 1;
                }
            }
            out.insert(f, chosen.into_iter().map(|x| x.0).collect());
        }
        out
    }

    /// A height settled.
    fn known(&self, f: u64) -> Option<u32> {
        self.node(self.joins.as_ref(), f).and_then(|v| self.settled.get(v))
    }

    /// How far a fact is from the given ones: 0 given, else one more than its premises, the least of its
    /// derivations; past any where a wall stopped it, or no derivation founds it.
    fn height(&mut self, f: u64) -> u32 {
        if self.stopped.is_none() {
            if let Some(v) = self.at.pos(f).filter(|&v| !self.settled.met(v as u32)) {
                self.settle_over(vec![v as u32]);
            }
        }
        self.known(f).unwrap_or(if self.at.pos(f).is_some() { u32::MAX } else { 0 })
    }

    /// Whether fact `p` is derived, through any of its derivations, from fact `f`.
    fn derived_from(&mut self, p: u64, f: u64) -> bool {
        if self.apart.0 != f {
            self.apart = (f, HashSet::default());
        }
        let mut apart = std::mem::take(&mut self.apart.1);
        let mut todo = vec![p];
        while let Some(x) = todo.pop() {
            if x == f {
                // (what this walk met may derive from `f`: only a walk that ends without it says they do not)
                return true;
            }
            if apart.insert(x) {
                todo.extend(self.wits(x).iter().filter(|wt| ((wt[0] & 0xffff_ffff) as usize) < self.prog.rules.len()).flat_map(|wt| Self::prems(wt)));
            }
        }
        self.apart.1 = apart;
        false
    }

    /// Whether a premise is the call a rule answered on demand: no premise of the rule as written.
    fn call(&self, p: u64) -> bool {
        self.at.get(p).is_some_and(|(_, rel, _)| self.prog.rels[rel as usize].name.starts_with("$call"))
    }

    /// A fact's derivations. An instance of an open answer, taken where a reader bound its open places, holds by
    /// the answer's derivations.
    fn wits(&self, f: u64) -> Vec<Vec<u64>> {
        let Some((w, rel, i)) = self.at.get(f) else { return Vec::new() };
        let mut wits: Vec<Vec<u64>> = Vec::new();
        // (the same derivation found twice is one: a change that took it out and found it again keeps both)
        let mut once: HashSet<Vec<u64>> = HashSet::default();
        wits.extend(self.sets[w as usize].wits(rel as usize, i as usize).into_iter().filter(|wt| once.insert(wt.clone())));
        if self.prog.rels[rel as usize].open && wits.iter().any(|wt| wt[0] & 0xffff_ffff == AXIOM) {
            let row = self.row(f).unwrap_or_default();
            let any = crate::mesh::eval::any();
            let general: Vec<Vec<u64>> = self
                .sets
                .iter()
                .flat_map(|sh| {
                    let set = &sh[rel as usize];
                    (0..set.n).filter(|&j| set.row(j).contains(&any) && set.row(j).iter().zip(&row).all(|(a, b)| *a == any || a == b)).flat_map(|j| set.witnesses(j).into_iter()).collect::<Vec<_>>()
                })
                .collect();
            if !general.is_empty() {
                wits.retain(|wt| wt[0] & 0xffff_ffff != AXIOM);
                wits.extend(general);
            }
        }
        wits
    }

    fn wit_height(&mut self, wt: &[u64]) -> u32 {
        self.member_height(wt, 0)
    }

    /// A derivation's height, the first `skip` body elements left out: an aggregate member's premises shared with
    /// the rule it stands in are that rule's.
    fn member_height(&mut self, wt: &[u64], skip: usize) -> u32 {
        if (wt[0] & 0xffff_ffff) >= FOLDED {
            return 0;
        }
        self.reads(wt, skip).into_iter().fold(0, |h, (p, up)| h.max(self.height(p).saturating_add(up))).saturating_add(1)
    }

    /// How many body elements of a threshold's member are the rule's before it: no premise of the member.
    fn lead(&self, wt: &[u64]) -> usize {
        let head = self.prog.rules[(wt[0] & 0xffff_ffff) as usize].head.rel;
        self.prog.thrs.iter().find(|t| t.of == head).map_or(0, |t| t.skip)
    }

    /// Where the premises of a derivation begin, the first `skip` body elements left out.
    fn begins(&self, wt: &[u64], skip: usize) -> usize {
        1 + self.prog.rules[(wt[0] & 0xffff_ffff) as usize].body.iter().take(skip.max(self.lead(wt))).filter(|b| matches!(b, B::Pos(_))).count()
    }

    /// Whether a premise stands at no height: an open answer read is said as a builtin, a call is no premise.
    fn free(&self, p: u64) -> bool {
        self.at.get(p).is_some_and(|(w, rel, i)| {
            let set = &self.sets[w as usize][rel as usize];
            self.call(p) || set.w > 0 && set.row(i as usize).contains(&crate::mesh::eval::any())
        })
    }

    /// The facts a derivation's height is read from, each with how far above it: a tree's pair the edges up it.
    fn reads(&self, wt: &[u64], skip: usize) -> Vec<(u64, u32)> {
        let mut out = Vec::new();
        if (wt[0] & 0xffff_ffff) >= FOLDED {
            return out;
        }
        let mut i = self.begins(wt, skip);
        while i < wt.len() {
            let p = wt[i];
            if p == NONE {
                i += 1;
            } else if p & PAIR != 0 {
                out.extend(self.edges((p & !PAIR) as usize, wt[i + 1], wt[i + 2]).into_iter().zip(1..));
                i += 3;
            } else {
                if !self.free(p) {
                    out.push((p, 0));
                }
                i += 1;
            }
        }
        out
    }

    /// The edges of tree `t` from `d` up to `p`.
    fn edges(&self, t: usize, p: val::Val, mut d: val::Val) -> Vec<u64> {
        let mut out = Vec::new();
        let def = &self.prog.trees[t];
        while let Some(q) = self.prog.closure(t, self.sets).parent(d) {
            out.push(self.at.meet_row(self.sets, def.of, &[q, d]));
            if q == p {
                break;
            }
            d = q;
        }
        out
    }

    /// The fact ids a witness reads (a tree's pairs left out).
    fn prems(wt: &[u64]) -> Vec<u64> {
        let mut out = Vec::new();
        let mut i = 1;
        while i < wt.len() {
            if wt[i] == NONE {
                i += 1;
            } else if wt[i] & PAIR != 0 {
                i += 3;
            } else {
                out.push(wt[i]);
                i += 1;
            }
        }
        out
    }

    /// A lattice cell's members: its derivations that read closed values where some do, and none that reads
    /// a fact every derivation of which reads the cell itself.
    fn members(&mut self, f: u64, wits: Vec<Vec<u64>>) -> Vec<Vec<u64>> {
        // where the members chosen cite round, the first fact of the round by its text is said by its lowest derivation
        while !self.lowered.contains(&f) {
            let Some(round) = self.round_through(f) else { break };
            let Some(k) = round.into_iter().filter(|x| !self.lowered.contains(x)).min_by_key(|x| self.show(*x)) else { break };
            self.lowered.insert(k);
        }
        if self.lowered.contains(&f) {
            return self.lowest(f).into_iter().collect();
        }
        self.chosen(f, wits)
    }

    /// The lowest derivation of a lattice fact that does not read it.
    fn lowest(&mut self, f: u64) -> Option<Vec<u64>> {
        let mut ws: Vec<(u32, String, Vec<u64>)> = self.wits(f).into_iter().filter(|wt| (wt[0] & 0xffff_ffff) < FOLDED && !Self::prems(wt).contains(&f)).map(|wt| {
            let sig: String = Self::prems(&wt).into_iter().map(|p| format!("|fact:{}", self.show(p))).collect();
            (self.wit_height(&wt), sig, wt)
        }).collect();
        ws.sort();
        ws.into_iter().next().map(|x| x.2)
    }

    /// The lattice facts of a round of chosen members through `f`, if there is one.
    fn round_through(&mut self, f: u64) -> Option<Vec<u64>> {
        let mut path: Vec<(u64, Vec<u64>)> = vec![(f, self.cited(f))];
        let mut done: HashSet<u64> = HashSet::default();
        while let Some((_, next)) = path.last_mut() {
            match next.pop() {
                Some(n) if n == f => return Some(path.into_iter().map(|x| x.0).collect()),
                Some(n) if done.contains(&n) || path.iter().any(|x| x.0 == n) => {}
                Some(n) => {
                    let c = self.cited(n);
                    path.push((n, c));
                }
                None => {
                    let (n, _) = path.pop().unwrap();
                    done.insert(n);
                }
            }
        }
        None
    }

    /// The lattice facts a lattice fact's chosen members read.
    fn cited(&mut self, f: u64) -> Vec<u64> {
        let ms = if self.lowered.contains(&f) { self.lowest(f).into_iter().collect() } else { let w = self.wits(f); self.chosen(f, w) };
        let mut out: Vec<u64> = ms.iter().flat_map(|wt| Self::prems(wt)).filter(|&p| self.at.get(p).is_some_and(|(_, rel, _)| self.prog.rels[rel as usize].lat.is_some())).collect();
        out.sort();
        out.dedup();
        out
    }

    fn chosen(&mut self, f: u64, wits: Vec<Vec<u64>>) -> Vec<Vec<u64>> {
        let hf = self.height(f);
        // a derivation that reads the cell back is none; a premise lower than the cell is founded without it
        let mut kept = Vec::new();
        for wt in wits {
            let high: Vec<u64> = Self::prems(&wt).into_iter().filter(|&p| p == f || self.height(p) >= hf).collect();
            if high.iter().all(|&p| self.founded_without(p, f)) {
                kept.push(wt);
            }
        }
        let wits = kept;
        // of those, one that read no value since improved on stands for the cell, the rest are its history
        let fin: Vec<bool> = wits.iter().map(|wt| Self::prems(wt).iter().all(|&p| !self.stale(p))).collect();
        let any_fin = fin.contains(&true);
        wits.into_iter().zip(fin).filter(|(_, ok)| !any_fin || *ok).map(|(wt, _)| wt).collect()
    }

    /// Whether fact `p` has a derivation that does not read `f`: the least fixpoint over the facts it reaches.
    fn founded_without(&self, p: u64, f: u64) -> bool {
        if p == f {
            return false;
        }
        let mut seen: HashMap<u64, Vec<Vec<u64>>> = HashMap::default();
        let mut todo = vec![p];
        while let Some(x) = todo.pop() {
            if x == f || seen.contains_key(&x) {
                continue;
            }
            let Some((w, rel, i)) = self.at.get(x) else { continue };
            let ws: Vec<Vec<u64>> = self.sets[w as usize].wits(rel as usize, i as usize).into_iter().map(|wt| if (wt[0] & 0xffff_ffff) >= FOLDED { Vec::new() } else { Self::prems(&wt) }).collect();
            for wt in &ws {
                todo.extend(wt.iter().copied());
            }
            seen.insert(x, ws);
        }
        // each derivation waits for the premises not yet founded, and founds its fact when it waits for none
        let mut waits: HashMap<u64, Vec<usize>> = HashMap::default();
        let mut need: Vec<(u64, usize)> = Vec::new();
        let mut todo: Vec<u64> = Vec::new();
        for (&x, ws) in &seen {
            for wt in ws.iter().filter(|wt| wt.iter().all(|q| seen.contains_key(q))) {
                if wt.is_empty() {
                    todo.push(x);
                }
                for &q in wt {
                    waits.entry(q).or_default().push(need.len());
                }
                need.push((x, wt.len()));
            }
        }
        let mut ok: HashSet<u64> = HashSet::default();
        while let Some(x) = todo.pop() {
            if x == p {
                return true;
            }
            if ok.insert(x) {
                for &k in waits.get(&x).into_iter().flatten() {
                    need[k].1 -= 1;
                    if need[k].1 == 0 {
                        todo.push(need[k].0);
                    }
                }
            }
        }
        false
    }

    fn row(&self, f: u64) -> Option<Vec<val::Val>> {
        let (w, rel, i) = self.at.get(f)?;
        let set = &self.sets[w as usize][rel as usize];
        Some(if set.w == 0 { Vec::new() } else { set.row(i as usize).to_vec() })
    }

    /// A join's value: held, the cover of its contributions; since improved on, its step, from the value before it
    /// and a contribution. Each with its height, a value held at the top with up to five, below with one.
    async fn join_value(wp: Wp<'a>, f: u64, depth: usize, all: bool) {
        let mut me = wp.get();
        me.build_joins();
        if let Some(v) = me.at.pos(f).filter(|&v| !me.whole && !me.settled.met(v as u32)) {
            me.settle_over(vec![v as u32]);
        }
        let head = me.show(f);
        let rel = me.at.get(f).unwrap().1 as usize;
        let r = &me.prog.rels[rel];
        let name = r.name.split('[').next().unwrap_or(&r.name).to_string();
        let op = r.lat.clone().unwrap_or_default();
        let live = !me.stale(f);
        let j = me.joins.as_ref().unwrap();
        let (facts, what) = match (live, j.cover.get(&f), j.step.get(&f)) {
            (true, Some(c), _) => (c.clone(), format!("a cover of {} contribution{}", c.len(), if c.len() == 1 { "" } else { "s" })),
            (_, _, Some(&(Some(p), c))) => (vec![p, c], "an earlier value, improved on since: the join of the value before it and a contribution".to_string()),
            (_, _, Some(&(None, c))) => (vec![c], "an earlier value, improved on since: its first contribution".to_string()),
            _ => return me.line(depth, &format!("{head} [no witness kept]")),
        };
        me.line(depth, &format!("{head} [lattice {op}: {what}] <= {name}@join @tick 0"));
        let limit = if !live {
            facts.len()
        } else if depth == 0 {
            if all { usize::MAX } else { 5 }
        } else {
            1
        };
        let n = facts.len();
        for (k, c) in facts.into_iter().enumerate() {
            if k >= limit {
                let rest = n - limit;
                let q = me.query.clone();
                me.line(depth + 1, &if depth == 0 { format!("[{rest} more contributions: why all {q}]") } else { format!("[{rest} more contribution{}]", if rest == 1 { "" } else { "s" }) });
                break;
            }
            let mut h = me.known(c).unwrap_or(0);
            let v = match me.joins.as_ref().unwrap().contribs.get(&c) {
                Some(x) => *x.1.last().unwrap(),
                None => *me.row(c).unwrap_or_default().last().unwrap_or(&0),
            };
            if let Some((rel, row, wits)) = me.joins.as_ref().unwrap().contribs.get(&c) {
                let r = &me.prog.rels[*rel];
                let (name, book) = r.name.split_once('[').map(|(n, b)| (n.to_string(), b.trim_end_matches(']').to_string())).unwrap_or((r.name.clone(), "main".into()));
                if h == 0 && wits.iter().all(|w| (w[0] & 0xffff_ffff) >= FOLDED) && Self::staged(&name, &book, row).is_some() {
                    h = 1;
                }
            }
            me.line(depth + 1, &format!("#{} {} h={}", k + 1, canon_text(v), said(h)));
            if me.joins.as_ref().unwrap().contribs.contains_key(&c) {
                call!(me, wp, Why::contribution(wp, c, depth + 2, all));
            } else {
                call!(me, wp, Why::tell(wp, c, depth + 2, all));
            }
        }
    }

    /// A counting tag's fact: the derivations of `p@count` it sums, each with the count it contributes; at the top
    /// up to five, below one.
    async fn counting(wp: Wp<'a>, f: u64, wit: Vec<u64>, depth: usize, all: bool) {
        let mut me = wp.get();
        let prog = me.prog;
        let head = me.show(f);
        let id = me.rule_id(&wit).to_string();
        let rule = &prog.rules[(wit[0] & 0xffff_ffff) as usize];
        let Some(ag) = rule.body.iter().find_map(|b| if let B::Agg(ai, _) = b { Some(&prog.aggs[*ai]) } else { None }) else {
            return me.line(depth, &format!("{head} [tag counting] <= {id} @tick 0"));
        };
        let row = me.row(f).unwrap_or_default();
        let g = &row[..row.len().saturating_sub(1)];
        let mut ms: Vec<(u32, Vec<(u8, i64, Vec<u16>)>, u64)> = Vec::new();
        for sh in me.sets {
            let set = &sh[ag.of];
            for j in 0..set.n {
                if set.dead(j) {
                    continue;
                }
                let r = set.row(j);
                if r.len() > g.len() && r[..g.len()] == *g {
                    // the member is the fact of `p@count` its projection was read from
                    let m = crate::mesh::eval::fid(ag.of, r);
                    let m = sh.wits(ag.of, j).first().and_then(|w| Self::prems(w).first().copied()).unwrap_or(m);
                    ms.push((0, r[g.len()..].iter().map(|x| term_key(*x)).collect(), m));
                }
            }
        }
        // a member stands as high as its projection, one above the fact
        for m in ms.iter_mut() {
            m.0 = me.height(m.2) + 1;
        }
        ms.sort();
        let n = ms.len();
        me.line(depth, &format!("{head} [tag counting: the sum of {n} derivation{}] <= {id} @tick 0", if n == 1 { "" } else { "s" }));
        let limit = if depth == 0 { if all { usize::MAX } else { 5 } } else { 1 };
        for (k, (h, _, m)) in ms.into_iter().enumerate() {
            if k >= limit {
                let rest = n - limit;
                let q = me.query.clone();
                me.line(depth + 1, &if depth == 0 { format!("[{rest} more derivations: why all {q}]") } else { format!("[{rest} more derivation{}]", if rest == 1 { "" } else { "s" }) });
                break;
            }
            let v = me.row(m).and_then(|r| r.last().copied()).unwrap_or(0);
            me.line(depth + 1, &format!("#{} x{} h={}", k + 1, canon_text(v), said(h)));
            call!(me, wp, Why::tell(wp, m, depth + 2, all));
        }
    }

    /// A subsumptive fact's place: in the front of its cell, or dominated since.
    fn place(&self, rel: usize, f: u64) -> String {
        let prog = self.prog;
        let row = self.row(f).unwrap_or_default();
        let k = prog.rels[rel].own.unwrap_or(0);
        let fin = prog.rels[rel].fin.unwrap_or(rel);
        let mut front: Vec<String> = Vec::new();
        for sh in self.sets {
            let set = &sh[fin];
            for j in 0..set.n {
                if set.dead(j) {
                    continue;
                }
                let r = set.row(j);
                if r[..k] == row[..k] {
                    front.push(text(prog, rel, r));
                }
            }
        }
        front.sort();
        front.dedup();
        let me = text(prog, rel, &row);
        match front.iter().position(|x| *x == me) {
            Some(i) => format!("; {} of {} in the front of its cell", i + 1, front.len()),
            None => match prog.beaten.lock().unwrap().iter().rfind(|b| b.0 == rel && b.1 == row) {
                Some(b) => format!("; an earlier value, dominated since by {}", text(prog, rel, &b.2)),
                None => "; an earlier value, dominated since".to_string(),
            },
        }
    }

    /// The values a subsumptive fact dominated, each with the rule that says so; five, the rest a digest.
    fn dominates(&mut self, rel: usize, f: u64) {
        let row = self.row(f).unwrap_or_default();
        let mut beat: Vec<(String, String)> = self.dominations().into_iter().filter(|((r, _), (by, _))| *r == rel && *by == row).map(|((_, v), (_, r))| (text(self.prog, rel, &v), r)).collect();
        beat.sort();
        let n = beat.len();
        for (i, (t, r)) in beat.into_iter().enumerate() {
            if i >= 5 {
                let q = self.query.clone();
                self.line(1, &format!("[{} more values it dominates: why all {q}]", n - 5));
                break;
            }
            self.line(1, &format!("dominates {t} by {r}"));
        }
    }

    /// Whether a past tick staged this value of a lattice: a contribution to its cell beside those of its rules.
    fn staged_in(&self, rel: usize, f: u64) -> bool {
        self.prog.rels[rel].lat.is_some() && PAST.get().is_some_and(|m| self.row(f).is_some_and(|r| m.contains_key(&text(self.prog, rel, &r))))
    }

    /// The past tick's why of a fact it staged into a join.
    fn staged(name: &str, book: &str, row: &[val::Val]) -> Option<String> {
        let fact = format!("{name}[{book}]({})", row.iter().map(|x| canon_text(*x)).collect::<Vec<_>>().join(","));
        PAST.get()?.get(&fact).cloned()
    }

    /// A contribution to a join, `L@join`, by its least firing.
    async fn contribution(wp: Wp<'a>, c: u64, depth: usize, all: bool) {
        let mut me = wp.get();
        let (rel, row, wits) = me.joins.as_ref().unwrap().contribs[&c].clone();
        let r = &me.prog.rels[rel];
        let (name, book) = r.name.split_once('[').map(|(n, b)| (n.to_string(), b.trim_end_matches(']').to_string())).unwrap_or((r.name.clone(), "main".into()));
        let head = format!("{name}@join[{book}]({})", row.iter().map(|x| canon_text(*x)).collect::<Vec<_>>().join(","));
        if me.path.contains(&c) {
            return me.line(depth, &format!("{head} [cycle]"));
        }
        if !me.seen.insert(c) {
            return me.line(depth, &format!("{head} [above]"));
        }
        let mut ranked: Vec<(u32, String, Vec<u64>)> = wits.into_iter().map(|wt| {
            if (wt[0] & 0xffff_ffff) >= FOLDED && Self::staged(&name, &book, &row).is_some() {
                return (1, format!("{name}@next"), wt);
            }
            let mut sig = me.rule_id(&wt).to_string();
            for p in Self::prems(&wt) {
                sig.push('|');
                sig.push_str(&me.show(p));
            }
            (me.wit_height(&wt), sig, wt)
        }).collect();
        ranked.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        let Some((_, _, wt)) = ranked.into_iter().next() else { return me.line(depth, &format!("{head} [no witness kept]")) };
        if (wt[0] & 0xffff_ffff) >= FOLDED {
            // a contribution a past tick staged, as that tick said it
            if let Some(t) = Self::staged(&name, &book, &row) {
                me.line(depth, &format!("{head}  <= {name}@next @tick 0"));
                for (j, l) in t.trim_end().lines().enumerate() {
                    let l = if j == 0 { l.replacen('[', "@next[", 1) } else { l.to_string() };
                    me.out.push_str(&"  ".repeat(depth + 1));
                    me.out.push_str(&l);
                    me.out.push('\n');
                }
                return;
            }
            return me.line(depth, &format!("{head} [axiom]"));
        }
        let id = me.rule_id(&wt).to_string();
        me.line(depth, &format!("{head}  <= {id} @tick 0"));
        me.path.insert(c);
        call!(me, wp, Why::body(wp, 0, wt.to_vec(), depth + 1, all));
        me.path.remove(&c);
    }

    /// The pair of a walked closure a question names.
    /// Where the plan's `site[fixpointplan](Rel, Book)` places a value: the other places of the first row of
    /// `Rel[Book]` it is the first of, joined by `:` (`at[tree](N, File, Line)`: `File:Line`).
    fn site(&mut self, v: val::Val) -> Option<String> {
        let d = val::dict();
        let text = |v: val::Val| {
            let mut s = String::new();
            d.show(v, &mut s);
            s.trim_matches('"').to_string()
        };
        if self.sites.is_none() {
            let rows = |name: &str, arity: usize| -> Vec<val::Val> {
                let Some(r) = self.prog.rels.iter().position(|r| r.name == name && r.arity == arity) else { return Vec::new() };
                self.sets.iter().flat_map(|w| w[r].rows.words().copied()).collect()
            };
            // (the texts are made of the value asked alone: a kept world's values are defined as they are shown)
            let mut at: HashMap<val::Val, (val::Val, val::Val)> = HashMap::default();
            for s in rows("site[fixpointplan]", 2).chunks(2) {
                let name = format!("{}[{}]", text(s[0]), text(s[1]));
                for r in rows(&name, 3).chunks(3) {
                    at.entry(r[0]).or_insert((r[1], r[2]));
                }
            }
            self.sites = Some(at);
        }
        self.sites.as_ref().and_then(|m| m.get(&v)).map(|&(f, l)| format!("{}:{}", text(f), text(l)))
    }

    fn walked(&self, want: &str) -> Option<(usize, val::Val, val::Val)> {
        let name = want.split('(').next()?;
        let (t, def) = self.prog.trees.iter().enumerate().find(|(_, d)| self.prog.rels[d.rel].name == name)?;
        let ix = self.prog.closure(t, self.sets);
        let mut below = String::from(",");
        ix.nodes().find_map(|d| {
            below.truncate(1);
            val::dict().canon(d, &mut below);
            below.push(')');
            if !want.ends_with(&below) {
                return None;
            }
            let mut hit = None;
            ix.each(None, Some(d), None, |p, d| {
                if hit.is_none() && text(self.prog, def.rel, &[p, d]) == want {
                    hit = Some((t, p, d));
                }
            });
            hit
        })
    }

    /// A pair of a tree's closure, by the edges up from the descendant to the ancestor.
    async fn pair(wp: Wp<'a>, t: usize, p: val::Val, d: val::Val, depth: usize, all: bool) {
        let mut me = wp.get();
        let def = &me.prog.trees[t];
        let head = text(me.prog, def.rel, &[p, d]);
        if !me.seen.insert(crate::mesh::eval::fid(def.rel, &[p, d])) {
            return me.line(depth, &format!("{head} [above]"));
        }
        let Some(q) = me.prog.closure(t, me.sets).parent(d) else {
            return me.line(depth, &format!("{head} [no edge kept]"));
        };
        if q == p {
            me.line(depth, &format!("{head}  <= {} @tick 0", def.edge));
        } else {
            me.line(depth, &format!("{head}  <= {} @tick 0", def.step));
            call!(me, wp, Why::pair(wp, t, p, q, depth + 1, all));
        }
        call!(me, wp, Why::tell(wp, me.at.meet_row(me.sets, def.of, &[q, d]), depth + 1, all));
    }

    async fn tell(wp: Wp<'a>, f: u64, depth: usize, all: bool) {
        let mut me = wp.get();
        let Some((w, rel, i)) = me.at.get(f) else {
            me.line(depth, "[a fact no worker holds]");
            return;
        };
        me.last = f;
        if is_join(me.prog, rel as usize) {
            let head = me.show(f);
            if me.path.contains(&f) {
                return me.line(depth, &format!("{head} [cycle]"));
            }
            if !me.seen.insert(f) {
                return me.line(depth, &format!("{head} [above]"));
            }
            me.path.insert(f);
            call!(me, wp, Why::join_value(wp, f, depth, all));
            me.path.remove(&f);
            return;
        }
        // a lattice's closed value is its cell
        if let Some(l) = me.prog.rels.iter().position(|r| r.fin == Some(rel as usize)) {
            let row = me.row(f).unwrap_or_default();
            return call!(me, wp, Why::tell(wp, me.at.meet_row(me.sets, l, &row), depth, all));
        }
        // a cell the data stratified is read as given; it is the aggregate's own
        if let Some(&(into, _)) = me.prog.ds.iter().find(|x| x.1 == rel as usize) {
            let into = me.at.meet_row(me.sets, into, &me.row(f).unwrap_or_default());
            if me.at.get(into).is_some() {
                return call!(me, wp, Why::tell(wp, into, depth, all));
            }
            // (a cell of no member has its value from the operator)
            let (ag, v) = (me.prog.aggs.iter().find(|a| a.read == rel as usize), me.row(f).and_then(|r| r.last().copied()));
            if let (Some(ag), Some(v)) = (ag, v) {
                let text = me.agg_text.take().unwrap_or_else(|| ag.text.clone());
                return me.line(depth, &format!("{text} = {} [aggregate: empty group, sealed {}]", canon_text(v), ag.reads.join(", ")));
            }
        }
        let head = me.show(f);
        // a fact of a book the plan cuts is a lemma: its proof is the lower stage's, told by `why all`
        if !all && me.prog.lemma.get(rel as usize).copied().unwrap_or(false) {
            let at = me.row(f).unwrap_or_default().into_iter().find_map(|v| me.site(v));
            return me.line(depth, &format!("{head} [lemma{}]", at.map(|a| format!(" {a}")).unwrap_or_default()));
        }
        if me.is_paradox(rel, f) {
            return call!(me, wp, Why::tell_undefined(wp, f, head, depth, all));
        }
        let mut wits = me.wits(f);
        // a fact given and derived is told by a derivation that does not rest on itself, as the current engine's
        // firings are
        let rule = |wt: &Vec<u64>| ((wt[0] & 0xffff_ffff) as usize) < me.prog.rules.len();
        let staged = me.staged_in(rel as usize, f);
        if !staged && wits.iter().any(|wt| wt[0] & 0xffff_ffff == AXIOM) && wits.iter().filter(|wt| rule(wt)).any(|wt| !Self::prems(wt).into_iter().any(|p| me.derived_from(p, f))) {
            wits.retain(|wt| wt[0] & 0xffff_ffff != AXIOM);
        }
        if let Some(op) = me.prog.rels[rel as usize].lat.clone() {
            if !me.seen.insert(f) {
                return me.line(depth, &format!("{head} [above]"));
            }
            let wits = me.members(f, wits);
            // by height, then rule, then the premises' keys, as the current engine lists a cell's members
            let mut ms: Vec<(u32, String, String, Vec<u64>)> = wits.iter().map(|wt| {
                let sig: String = Self::prems(wt).into_iter().map(|p| format!("|fact:{}", me.show(p))).collect();
                // (a member a past tick staged stands on the fact it staged)
                if staged && (wt[0] & 0xffff_ffff) == AXIOM {
                    return (1, format!("{}@next", head.split('[').next().unwrap_or(&head)), sig, wt.clone());
                }
                (me.wit_height(wt), me.rule_id(wt).to_string(), sig, wt.clone())
            }).collect();
            ms.sort();
            let ms: Vec<(u32, String, Vec<u64>)> = ms.into_iter().map(|(h, r, _, w)| (h, r, w)).collect();
            let n = ms.len();
            let label = match TAGS.lock().unwrap().get(&me.prog.rels[rel as usize].name) {
                Some(a) => format!("tag {a}"),
                None if op == "dom" => "subsumption".to_string(),
                None => format!("lattice {op}"),
            };
            let place = if op == "dom" { me.place(rel as usize, f) } else { String::new() };
            let gone = if op != "dom" && me.stale(f) { "; an earlier value, improved on since" } else { "" };
            me.line(depth, &format!("{head} [{label}: {n} member{}{place}{gone}]", if n == 1 { "" } else { "s" }));
            let limit = if depth > 0 { 1 } else if all { usize::MAX } else { 5 };
            for (k, (h, id, wt)) in ms.into_iter().enumerate() {
                if k >= limit {
                    if depth == 0 {
                        let q = me.query.clone();
                        me.line(depth + 1, &format!("[{} more members: why all {q}]", n - limit));
                    }
                    break;
                }
                if (wt[0] & 0xffff_ffff) == AXIOM {
                    // a member a past tick staged, as that tick said it
                    if let Some(t) = PAST.get().and_then(|m| m.get(&head).cloned()) {
                        let name = head.split('[').next().unwrap_or(&head).to_string();
                        me.line(depth + 1, &format!("#{} h=1 <= {name}@next @tick 0", k + 1));
                        for (j, l) in t.trim_end().lines().enumerate() {
                            let l = if j == 0 { l.replacen('[', "@next[", 1) } else { l.to_string() };
                            me.out.push_str(&"  ".repeat(depth + 2));
                            me.out.push_str(&l);
                            me.out.push('\n');
                        }
                        continue;
                    }
                    me.line(depth + 1, &format!("#{} h=0 [axiom]", k + 1));
                    continue;
                }
                me.line(depth + 1, &format!("#{} h={} <= {id} @tick 0", k + 1, said(h)));
                call!(me, wp, Why::body(wp, 0, wt.to_vec(), depth + 2, all));
            }
            if op == "dom" && depth == 0 && !me.stale(f) {
                me.dominates(rel as usize, f);
            }
            return;
        }
        // one derivation found again (by another worker, in another round, by a rule's variant) is one derivation
        let mut once = HashSet::default();
        let sigs: Vec<(String, Vec<Vec<val::Val>>)> = wits.iter().map(|wt| (me.rule_id(wt).to_string(), Self::prems(wt).into_iter().filter(|&p| !me.call(p)).map(|p| me.row(p).unwrap_or_default()).collect())).collect();
        let mut k = 0;
        wits.retain(|_| {
            k += 1;
            once.insert(sigs[k - 1].clone())
        });
        // (where a wall stopped the heights, the derivation found first stands: it read what was derived before it)
        if wits.len() > 1 && me.stopped.is_none() {
            let mut ranked: Vec<(u32, String, Vec<u64>)> = wits.into_iter().map(|wt| {
                let mut sig = me.rule_id(&wt).to_string();
                for p in Self::prems(&wt).into_iter().filter(|&p| !me.call(p)) {
                    sig.push('|');
                    sig.push_str(&me.show(p));
                }
                (me.wit_height(&wt), sig, wt)
            }).collect();
            ranked.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
            wits = ranked.into_iter().map(|x| x.2).collect();
            if depth == 0 && me.stopped.is_none() && brk!("staged_by_height" => false; true) {
                if let Some(first) = me.past.take() {
                    let at = (0..wits.len()).min_by_key(|&i| me.first(&wits[i], first)).unwrap_or(0);
                    wits[..=at].rotate_right(1);
                    me.past = Some(first);
                }
            }
        }
        let Some(first) = wits.first() else {
            me.line(depth, &format!("{head} [no witness kept]"));
            return;
        };
        if me.path.contains(&f) {
            return me.line(depth, &format!("{head} [cycle]"));
        }
        // a counting tag's fact is the sum of its derivations
        if (first[0] & 0xffff_ffff) < FOLDED && me.rule_id(first).ends_with("@count") {
            if !me.seen.insert(f) {
                return me.line(depth, &format!("{head} [above]"));
            }
            let first = first.clone();
            me.path.insert(f);
            call!(me, wp, Why::counting(wp, f, first.to_vec(), depth, all));
            me.path.remove(&f);
            return;
        }
        // (a premise of a tick that is over is cited by every rule that concluded it)
        if me.past.is_some() && depth > 0 && (first[0] & 0xffff_ffff) != FOLDED {
            let staged = PAST.get().and_then(|m| m.get(&past_rules(&head)).cloned()).unwrap_or_default();
            let ids: std::collections::BTreeSet<&str> = wits.iter().map(|w| me.rule_id(w)).chain(staged.split(", ")).filter(|r| !r.is_empty()).collect();
            if !ids.is_empty() {
                let cited = format!("{head}  <= {} @tick 0", ids.into_iter().collect::<Vec<_>>().join(", "));
                return me.line(depth, &cited);
            }
        }
        // a fact a past tick staged, as that tick said it
        if (first[0] & 0xffff_ffff) == AXIOM {
            if let Some(t) = PAST.get().and_then(|m| m.get(&head).cloned()) {
                // a leaf of the past is said again where it is read again
                if !me.seen.insert(f) && t.trim_end().contains('\n') {
                    return me.line(depth, &format!("{head} [above]"));
                }
                for l in t.trim_end().lines() {
                    // a cell of the past tick is another cell than this tick's under the same header
                    if let Some((h, _)) = l.trim_start().split_once(" [aggregate: ") {
                        let told = me.headers.entry(h.to_string()).or_default();
                        let id = val::hash_row(9, &[told.len() as u64, depth as u64]);
                        told.push(id);
                    }
                    for _ in 0..depth {
                        me.out.push_str("  ");
                    }
                    me.out.push_str(l);
                    me.out.push('\n');
                }
                return;
            }
        }
        match first[0] & 0xffff_ffff {
            // what the engine wrote between its rounds, the current engine's past ticks
            AXIOM => me.line(depth, &format!("{head} [axiom]")),
            FOLDED => return call!(me, wp, Why::aggregate(wp, w, rel as usize, i as usize, depth, all)),
            _ => {
                if !me.seen.insert(f) {
                    return me.line(depth, &format!("{head} [above]"));
                }
                let mut id = me.rule_id(first).to_string();
                if me.past.is_some() {
                    let more: std::collections::BTreeSet<&str> = wits.iter().map(|w| me.rule_id(w)).filter(|r| !r.is_empty() && *r != id).collect();
                    id = std::iter::once(id.as_str()).chain(more).collect::<Vec<_>>().join(", ");
                }
                me.line(depth, &format!("{head}  <= {id} @tick 0"));
                me.path.insert(f);
                me.head = Some(f);
                call!(me, wp, Why::body(wp, 0, first.to_vec(), depth + 1, all));
            }
        }
        if depth == 0 && wits.len() > 1 {
            if all {
                me.path.insert(f);
                for (k, wit) in wits.iter().enumerate().skip(1) {
                    let id = match wit[0] & 0xffff_ffff {
                        AXIOM => "[axiom]".to_string(),
                        _ => me.rule_id(wit).to_string(),
                    };
                    me.line(depth + 1, &format!("#{} <= {id} @tick 0 [another derivation]", k + 1));
                    me.head = Some(f);
                    call!(me, wp, Why::body(wp, 0, wit.to_vec(), depth + 2, all));
                }
            } else {
                let n = wits.len() - 1;
                me.line(depth + 1, &format!("[{n} more derivation{}: why all {head}]", if n == 1 { "" } else { "s" }));
            }
        }
        me.path.remove(&f);
    }
}

/// The variable `V is E` or `V = E` gives a value to, where it has none yet.
fn solve(op: &str, l: &T, r: &T, slots: &mut [val::Val], bound: &mut [bool]) {
    let T::Var(v) = l else { return };
    let v = *v as usize;
    if bound[v] {
        return;
    }
    let x = match op {
        "is" => crate::mesh::eval::is_value(r, slots),
        "=" => Some(crate::mesh::eval::build(r, slots)),
        _ => None,
    };
    if let Some(x) = x {
        slots[v] = x;
        bound[v] = true;
    }
}

/// Bind the variables of `args` from `row`, a compound term taken apart where the argument is one.
fn unify(args: &[T], row: &[val::Val], slots: &mut [val::Val], bound: &mut [bool]) {
    for (t, &v) in args.iter().zip(row) {
        match t {
            // an open place binds nothing: what the body reads after says its value
            T::Var(_) if v == crate::mesh::eval::any() => {}
            T::Var(x) => {
                slots[*x as usize] = v;
                bound[*x as usize] = true;
            }
            T::Const(_) => {}
            T::Func(_, a) => {
                if let Some(val::Entry::Func(_, vs)) = val::dict().get(v) {
                    unify(a, &vs, slots, bound);
                }
            }
        }
    }
}

/// A term with its variables' values, as the current engine writes a builtin: `+(3,4)`.
fn render(t: &T, slots: &[val::Val], out: &mut String) {
    match t {
        T::Var(v) => val::dict().canon(slots[*v as usize], out),
        T::Const(c) => val::dict().canon(*c, out),
        T::Func(name, args) => {
            val::dict().show(*name, out);
            out.push('(');
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                render(a, slots, out);
            }
            out.push(')');
        }
    }
}

fn ground(t: &T, bound: &[bool]) -> bool {
    match t {
        T::Var(v) => bound[*v as usize],
        T::Func(_, args) => args.iter().all(|a| ground(a, bound)),
        T::Const(_) => true,
    }
}

/// A negated literal as its key: an unbound variable named by its place among them, `?0` the first.
fn neg_text(prog: &Program, rel: usize, args: &[T], slots: &[val::Val], bound: &[bool]) -> String {
    fn go(t: &T, slots: &[val::Val], bound: &[bool], free: &mut Vec<u16>, out: &mut String) {
        match t {
            T::Var(v) if !bound[*v as usize] => {
                let k = free.iter().position(|x| x == v).unwrap_or_else(|| {
                    free.push(*v);
                    free.len() - 1
                });
                out.push_str(&format!("?{k}"));
            }
            T::Func(name, args) if !ground(t, bound) => {
                val::dict().show(*name, out);
                out.push('(');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    go(a, slots, bound, free, out);
                }
                out.push(')');
            }
            _ => val::dict().canon(crate::mesh::eval::build(t, slots), out),
        }
    }
    // a lattice's settled values are read as the lattice
    let rel = prog.rels.iter().position(|r| r.fin == Some(rel)).unwrap_or(rel);
    let mut s = prog.rels[rel].name.replacen("$wfs[", "[", 1);
    s.push('(');
    let mut free = Vec::new();
    for (i, t) in args.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        go(t, slots, bound, &mut free, &mut s);
    }
    s.push(')');
    s
}

/// The text with each book a variable names, `thm[?G]`, written as the book the rule stands in: the book of a
/// relation of that name the rule reads or concludes.
fn books(prog: &Program, rule: &crate::mesh::plan::Rule, text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(q) = rest.find("[?") {
        let name_at = rest[..q].rfind(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')).map_or(0, |x| x + 1);
        let name = &rest[name_at..q];
        let Some(end) = rest[q..].find(']') else { break };
        let atoms = std::iter::once(&rule.head).chain(rule.body.iter().filter_map(|b| match b {
            B::Pos(a) | B::Neg(a) => Some(a),
            _ => None,
        }));
        let book = atoms.filter_map(|a| prog.rels[a.rel].name.strip_prefix(name)?.strip_prefix('[')?.strip_suffix(']').map(str::to_string)).find(|b| !b.starts_with('?'));
        out.push_str(&rest[..q]);
        match book {
            Some(b) => out.push_str(&format!("[{b}]")),
            None => out.push_str(&rest[q..q + end + 1]),
        }
        rest = &rest[q + end + 1..];
    }
    out.push_str(rest);
    out
}

/// The text with each bound `?Name` replaced by its value, `@now` left out.
fn subst(text: &str, names: &[String], slots: &[val::Val], bound: &[bool]) -> String {
    let text = text.replace("@now", "");
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(q) = rest.find('?') {
        out.push_str(&rest[..q]);
        let tail = &rest[q + 1..];
        let end = tail.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')).unwrap_or(tail.len());
        let name = &tail[..end];
        match names.iter().position(|n| n == name || n.trim_start_matches('?') == name) {
            Some(v) if bound.get(v).copied().unwrap_or(false) => val::dict().canon(slots[v], &mut out),
            _ => {
                out.push('?');
                out.push_str(name);
            }
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

pub(crate) fn list_of(mut l: val::Val) -> Vec<val::Val> {
    let d = val::dict();
    let mut out = Vec::new();
    while let Some(val::Entry::Func(n, a)) = d.get(l) {
        if d.text(n).as_deref() != Some("$cons") || a.len() != 2 {
            break;
        }
        out.push(a[0]);
        l = a[1];
    }
    out
}

/// The cases `c(Is, Value)` of a value that depends on one not known.
pub(crate) fn cases_of(l: val::Val) -> Vec<(val::Val, val::Val)> {
    list_of(l).into_iter().filter_map(|c| match val::dict().get(c) {
        Some(val::Entry::Func(_, a)) if a.len() == 2 => Some((a[0], a[1])),
        _ => None,
    }).collect()
}

/// A term as `rofl why` writes it: a list in brackets.
pub fn pretty(v: val::Val) -> String {
    say(v, pretty_at)
}

fn pretty_at(v: val::Val) -> Vec<Piece<val::Val>> {
    let d = val::dict();
    let text = |s: &str| Piece::Text(s.to_string());
    match d.get(v) {
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("$cons") && a.len() == 2 => listed("[".into(), list_of(v), "]"),
        // a value not known: `_[` its label `]`, and what it is known not to be
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("$unk") && a.len() == 3 => {
            let ex = list_of(a[1]);
            let ex = if ex.is_empty() { Vec::new() } else { listed(" != ".into(), ex, "") };
            [vec![text("_[")], label_text(a[0]), ex, vec![text("]")]].concat()
        }
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("$lbl") && a.len() >= 2 => [vec![text("_[")], label_text(v), vec![text("]")]].concat(),
        // a value that depends on one not known: `[label: case -> value, else value]`
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("$by") && a.len() == 4 => {
            let mut out = [vec![text("[")], label_text(a[0]), vec![text(": ")]].concat();
            for (i, (c, v)) in cases_of(a[2]).into_iter().enumerate() {
                out.extend([text(if i == 0 { "" } else { ", " }), Piece::Node(c), text(" -> "), Piece::Node(v)]);
            }
            out.extend([text(", else "), Piece::Node(a[1]), text("]")]);
            out
        }
        Some(val::Entry::Func(n, a)) => {
            let mut s = String::new();
            d.show(n, &mut s);
            listed(s + "(", a, ")")
        }
        Some(val::Entry::Atom(s)) if s == "$nil" => vec![text("[]")],
        Some(val::Entry::Atom(s)) if s == "$unknown_value" => vec![text("_")],
        _ => {
            let mut s = String::new();
            d.show(v, &mut s);
            vec![Piece::Text(s)]
        }
    }
}

/// A label as a reader writes it: the tuple it stands in and the place, `t.N`.
fn label_text(l: val::Val) -> Vec<Piece<val::Val>> {
    let d = val::dict();
    match d.get(l) {
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("$lbl") && a.len() >= 2 => vec![Piece::Node(a[0]), Piece::Text(format!(".{}", val::as_int(a[1]).unwrap_or(0)))],
        _ => vec![Piece::Node(l)],
    }
}

/// The cells of aggregate `ai` a rule asked, in key order: each key and whether it was holed.
fn more_of(asked: &HashSet<(usize, Vec<val::Val>, bool)>, ai: usize) -> Vec<(Vec<val::Val>, bool)> {
    let mut v: Vec<(Vec<val::Val>, bool)> = asked.iter().filter(|a| a.0 == ai).map(|a| (a.1.clone(), a.2)).collect();
    v.sort();
    v
}

/// The cells the rules of a world asked, off the rows that say them (`Program::says_asked`), none of them holed.
pub fn asked(prog: &Program, sets: &[Shard]) -> HashSet<(usize, Vec<val::Val>, bool)> {
    let mut out = HashSet::default();
    for (ai, ag) in prog.aggs.iter().enumerate() {
        match &ag.asks {
            Asked::Untold => {}
            Asked::Once(key) => _ = out.insert((ai, key.iter().map(|t| crate::mesh::eval::build(t, &[])).collect(), false)),
            Asked::Rows(r) => out.extend(sets.iter().flat_map(|sh| {
                let set = &sh[*r];
                (0..set.n).filter(|&i| !set.dead(i)).map(move |i| (ai, set.row(i).to_vec(), false))
            })),
        }
    }
    out
}

/// The group of aggregate `ai` that a derivation read empty, if it read one.
fn empty_group(prog: &Program, w: &Why, ai: usize, wit: &[u64]) -> Option<Vec<val::Val>> {
    let rule = &prog.rules[(wit[0] & 0xffff_ffff) as usize];
    let ps = &wit[1..];
    let mut slots = vec![0u64; rule.nvars.max(1)];
    let mut bound = vec![false; rule.nvars.max(1)];
    let mut i = 0;
    for b in &rule.body {
        match b {
            B::Pos(_) | B::Agg(..) => {
                let args = match b {
                    B::Pos(a) => &a.args,
                    B::Agg(_, args) => args,
                    _ => unreachable!(),
                };
                let &p = ps.get(i)?;
                if p == NONE {
                    if matches!(b, B::Agg(n, _) if *n == ai) {
                        return Some(args[..prog.aggs[ai].group].iter().map(|t| crate::mesh::eval::build(t, &slots)).collect());
                    }
                    i += 1;
                } else if p & PAIR != 0 {
                    unify(args, &[ps[i + 1], ps[i + 2]], &mut slots, &mut bound);
                    i += 3;
                } else {
                    if let Some(row) = w.row(p) {
                        unify(args, &row, &mut slots, &mut bound);
                    }
                    i += 1;
                }
            }
            B::Op(op, l, r) => solve(op, l, r, &mut slots, &mut bound),
            _ => {}
        }
    }
    None
}

/// The premise of a derivation by rule `ri` at the first body element `at` picks.
fn premise_of(prog: &Program, ri: usize, wit: &[u64], at: impl Fn(&B) -> bool) -> Option<u64> {
    let ps = &wit[1..];
    let mut i = 0;
    for b in &prog.rules[ri].body {
        if !matches!(b, B::Pos(_) | B::Agg(..)) {
            continue;
        }
        let &p = ps.get(i)?;
        if at(b) {
            return Some(p);
        }
        i += if p != NONE && p & PAIR != 0 { 3 } else { 1 };
    }
    None
}

/// The values a derivation bound: its premises unified with what they read, and each `is` and `=` it computed.
/// The slots of a derivation, once for each element an `E in S` its witness does not keep could have bound: each
/// that the rest of the body admits.
fn in_bound(prog: &Program, w: &Why, wit: &[u64]) -> Vec<Vec<val::Val>> {
    let rule = &prog.rules[(wit[0] & 0xffff_ffff) as usize];
    let mut out = vec![slots_of(prog, w, wit)];
    for (k, b) in rule.body.iter().enumerate() {
        let B::Op(op, T::Var(v), r) = b else { continue };
        if op != "in" {
            continue;
        }
        let mut next = Vec::new();
        for slots in out {
            if slots[*v as usize] != 0 {
                next.push(slots);
                continue;
            }
            let Some(es) = crate::mesh::eval::elements(crate::mesh::eval::build(r, &slots)) else { continue };
            for e in es {
                let mut s2 = slots.clone();
                s2[*v as usize] = e;
                // the rest of the body after it holds under the element
                let holds = rule.body[k + 1..].iter().all(|x| match x {
                    B::Neg(a) => {
                        let row: Vec<val::Val> = a.args.iter().map(|t| crate::mesh::eval::build(t, &s2)).collect();
                        w.at.get(w.at.meet_row(w.sets, a.rel, &row)).is_none()
                    }
                    B::Op(o, l, rr) if o != "is" && o != "in" => crate::mesh::eval::test(o, l, rr, &s2),
                    _ => true,
                });
                if holds {
                    next.push(s2);
                }
            }
        }
        out = next;
    }
    out
}

fn slots_of(prog: &Program, w: &Why, wit: &[u64]) -> Vec<val::Val> {
    let rule = &prog.rules[(wit[0] & 0xffff_ffff) as usize];
    let ps = &wit[1..];
    let mut slots = vec![0u64; rule.nvars.max(1)];
    let mut bound = vec![false; rule.nvars.max(1)];
    let mut i = 0;
    for b in &rule.body {
        match b {
            B::Pos(_) | B::Agg(..) => {
                let args = match b {
                    B::Pos(a) => &a.args,
                    B::Agg(_, args) => args,
                    _ => unreachable!(),
                };
                let Some(&p) = ps.get(i) else { break };
                if p != NONE && p & PAIR != 0 {
                    unify(args, &[ps[i + 1], ps[i + 2]], &mut slots, &mut bound);
                    i += 3;
                } else {
                    if let Some(row) = w.row(p) {
                        unify(args, &row, &mut slots, &mut bound);
                    }
                    i += 1;
                }
            }
            B::Op(op, l, r) => solve(op, l, r, &mut slots, &mut bound),
            _ => {}
        }
    }
    slots
}

/// A value's place in the order the current engine lists members in: an integer before an atom before a string
/// before any other term, integers by value, the rest by their text in UTF-16 order.
fn term_key(v: val::Val) -> (u8, i64, Vec<u16>) {
    let d = val::dict();
    if let Some(i) = val::as_int(v) {
        return (0, i, Vec::new());
    }
    let k = if val::is_atom(v) { 1 } else if val::is_str(v) { 2 } else { 3 };
    let mut s = String::new();
    match d.text(v) {
        Some(t) if k < 3 => s = t,
        _ => d.show(v, &mut s),
    }
    (k, 0, s.encode_utf16().collect())
}

/// An aggregate whose members are the derivations that reach its value.
fn extreme_of(op: &str) -> bool {
    matches!(op, "min" | "max" | "or" | "and")
}

/// Each fact of a world by its id (worker, relation, row), sorted by id and read by halving: a column, so past the
/// memory wall it lies on disk; made once for the whys asked of one evaluation, or read in place from a world kept
/// (mesh/resume.rs `View`), each of its 256 parts checked against its sum when first read.
pub struct At {
    own: Vec<[u64; 2]>,
    kept: Option<(&'static [[u64; 2]], &'static [u64], Vec<std::sync::OnceLock<std::ops::Range<usize>>>)>,
    /// Of a world kept without derivations, the facts a walk met, in the order it did (mesh/sought.rs).
    met: Option<std::sync::Mutex<Met>>,
    /// The facts come since it was made, where a world held takes its changes itself (mesh/warm.rs): each stands for the
    /// same fact among `own`, taken out before it came again.
    news: Met,
}

#[derive(Default)]
struct Met {
    at: HashMap<u64, u32>,
    facts: Vec<(u64, (u32, u32, u32))>,
}

/// The place of `f` in a column sorted by ids, which are hashes and so lie evenly: looked for about where its value puts
/// it, a stretch doubled until it holds it.
fn find(pairs: &[[u64; 2]], f: u64) -> Option<usize> {
    let n = pairs.len();
    let guess = ((f as u128 * n as u128) >> 63) as usize;
    let id = |i: usize| pairs[i][0] >> 1;
    let (mut lo, mut hi, mut step) = (guess.min(n), guess.min(n), 64);
    while lo > 0 && id(lo - 1) >= f {
        lo = lo.saturating_sub(step);
        step *= 2;
    }
    step = 64;
    while hi < n && id(hi) < f {
        hi = (hi + step).min(n);
        step *= 2;
    }
    let i = lo + pairs[lo..hi].partition_point(|x| x[0] >> 1 < f);
    pairs.get(i).filter(|x| x[0] >> 1 == f).map(|_| i)
}

impl At {
    pub fn of(sets: &[Vec<Set>]) -> std::sync::Arc<At> {
        At::of_shards(&Shard::of(sets))
    }

    pub fn of_shards(sets: &[Shard]) -> std::sync::Arc<At> {
        let n: usize = sets.iter().flat_map(|sh| sh.iter().map(|s| s.n)).sum();
        // a value held live somewhere stands for its superseded copies: sorted before them, the first kept
        let mut v: Vec<[u64; 2]> = crate::arena::appended(|| Vec::with_capacity(n));
        for (w, sh) in sets.iter().enumerate() {
            for (rel, set) in sh.iter().enumerate() {
                for i in 0..set.n {
                    let row = if set.w == 0 { &[][..] } else { set.row(i) };
                    let f = crate::mesh::eval::fid(rel, row);
                    v.push([f << 1 | set.superseded(i) as u64, (w as u64) << 56 | (rel as u64) << 32 | i as u64]);
                }
            }
        }
        v.sort_unstable();
        v.dedup_by_key(|x| x[0] >> 1);
        std::sync::Arc::new(At { own: v, kept: None, met: None, news: Met::default() })
    }

    /// The index kept in a file: its pairs and the sums of its parts.
    pub fn of_map(pairs: &'static [u64], sums: &'static [u64]) -> std::sync::Arc<At> {
        // SAFETY: two words make a pair, laid out as the words are and aligned as they are
        let pairs = unsafe { std::slice::from_raw_parts(pairs.as_ptr().cast::<[u64; 2]>(), pairs.len() / 2) };
        std::sync::Arc::new(At { own: Vec::new(), kept: Some((pairs, sums, (0..256).map(|_| std::sync::OnceLock::new()).collect())), met: None, news: Met::default() })
    }

    /// An index of no fact yet, each put in as a walk meets it.
    pub fn found() -> std::sync::Arc<At> {
        std::sync::Arc::new(At { own: Vec::new(), kept: None, met: Some(Default::default()), news: Met::default() })
    }

    fn met(&self) -> Option<std::sync::MutexGuard<'_, Met>> {
        self.met.as_ref().map(|m| m.lock().unwrap())
    }

    /// Fact `f` come at `place` since the index was made.
    pub fn came(&mut self, f: u64, place: (u32, u32, u32)) {
        self.news.at.insert(f, self.news.facts.len() as u32);
        self.news.facts.push((f, place));
    }

    /// Fact `f`, at `place`, met by a walk.
    pub fn meet(&self, f: u64, place: (u32, u32, u32)) {
        if let Some(mut m) = self.met() {
            let Met { at, facts } = &mut *m;
            at.entry(f).or_insert_with(|| {
                facts.push((f, place));
                facts.len() as u32 - 1
            });
        }
    }

    /// The fact `row` of `rel`, met now where a walk meets the facts one by one.
    pub fn meet_row(&self, sets: &[Shard], rel: usize, row: &[val::Val]) -> u64 {
        let f = crate::mesh::eval::fid(rel, row);
        if self.met.is_some() {
            if let Some((w, i)) = sets.iter().enumerate().find_map(|(w, sh)| Some((w, sh[rel].find(row)?))) {
                self.meet(f, (w as u32, rel as u32, i as u32));
            }
        }
        f
    }

    /// How many facts it holds: of one that grows, any more a walk may meet.
    pub fn len(&self) -> usize {
        self.met().map_or(self.pairs().len() + self.news.facts.len(), |m| m.facts.len())
    }

    pub fn pairs(&self) -> &[[u64; 2]] {
        self.kept.as_ref().map_or(&self.own, |k| k.0)
    }

    /// The part of `pairs` whose ids begin with the byte `b`.
    fn part(pairs: &[[u64; 2]], b: usize) -> std::ops::Range<usize> {
        let top = |x: &[u64; 2]| (x[0] >> 56) as usize;
        let from = pairs.partition_point(|x| top(x) < b);
        from..pairs.partition_point(|x| top(x) <= b).max(from)
    }

    fn place(x: u64) -> (u32, u32, u32) {
        ((x >> 56) as u32, (x >> 32 & 0xff_ffff) as u32, x as u32)
    }

    pub fn get(&self, f: u64) -> Option<(u32, u32, u32)> {
        self.pos(f).map(|i| self.entry(i).1)
    }

    /// A fact's place in the column.
    pub fn pos(&self, f: u64) -> Option<usize> {
        if let Some(m) = self.met() {
            return m.at.get(&f).map(|&i| i as usize);
        }
        let pairs = self.pairs();
        if let Some(&i) = self.news.at.get(&f) {
            return Some(pairs.len() + i as usize);
        }
        if self.kept.is_some() {
            // (within its part alone: the others are not checked)
            let at = self.whole_part((f >> 55) as usize);
            let i = at.start + pairs[at.clone()].partition_point(|x| x[0] >> 1 < f);
            return (i < at.end && pairs[i][0] >> 1 == f).then_some(i);
        }
        find(pairs, f)
    }

    /// Where the pairs of a kept index whose ids begin with the byte `b` lie, once they are found as they were written.
    fn whole_part(&self, b: usize) -> std::ops::Range<usize> {
        let (p, sums, checked) = self.kept.as_ref().expect("an index kept in a file");
        checked[b].get_or_init(|| {
            let at = At::part(p, b);
            if crate::mesh::image::sum(p[at.clone()].as_flattened()) != sums[b] {
                crate::mesh::resume::stop_damaged();
            }
            at
        }).clone()
    }

    /// The fact at place `i`: its id, and its worker, relation and row.
    pub fn entry(&self, i: usize) -> (u64, (u32, u32, u32)) {
        if let Some(m) = self.met() {
            return m.facts[i];
        }
        let Some(x) = self.pairs().get(i) else { return self.news.facts[i - self.pairs().len()] };
        (x[0] >> 1, At::place(x[1]))
    }

    pub fn iter(&self) -> impl Iterator<Item = (u64, u32, u32, u32)> + '_ {
        (0..self.kept.as_ref().map_or(0, |k| k.1.len())).for_each(|b| _ = self.whole_part(b));
        self.pairs().iter().map(|x| {
            let (w, rel, i) = At::place(x[1]);
            (x[0] >> 1, w, rel, i)
        }).chain(self.news.facts.iter().map(|&(f, (w, rel, i))| (f, w, rel, i)))
    }
}

/// The shrug rows, `[target, reason, meta]`.
fn shrugs(prog: &Program, sets: &[Shard]) -> Vec<[val::Val; 3]> {
    let Some(&rel) = prog.rel_ix.get(&("shrug[$kernel]".to_string(), 3)) else { return Vec::new() };
    sets.iter().flat_map(|sh| (0..sh[rel].n).filter(move |&i| !sh[rel].dead(i)).map(move |i| {
        let r = sh[rel].row(i);
        [r[0], r[1], r[2]]
    })).collect()
}

/// Whether a shrug's target names the question: one with a variable in it names every value there, a value not
/// known is any it is not known to differ from, and `every(R)` is each tuple of R in any book.
fn shrug_names(h: &crate::term::Heap, asked: (&str, Option<&str>, &[crate::term::Term]), target: val::Val) -> bool {
    shrug_binds(h, asked, target).is_some()
}

/// What the question's variables are in the target that names it; None where it does not.
fn shrug_binds(h: &crate::term::Heap, (name, asked_book, asked): (&str, Option<&str>, &[crate::term::Term]), target: val::Val) -> Option<crate::mesh::HashMap<crate::term::Sym, val::Val>> {
    let d = val::dict();
    let (book, at) = match d.get(target) {
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("in") && a.len() == 2 => (d.text(a[0]).unwrap_or_default(), a[1]),
        _ => ("main".to_string(), target),
    };
    let mut bound = crate::mesh::HashMap::default();
    let (rel, args) = match d.get(at) {
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("every") && a.len() == 1 => return (d.text(a[0]).as_deref() == Some(name)).then_some(bound),
        Some(val::Entry::Func(n, a)) => (d.text(n), a.to_vec()),
        _ => (d.text(at), Vec::new()),
    };
    (asked_book.is_none_or(|b| b == book) && rel.as_deref() == Some(name) && args.len() == asked.len() && asked.iter().zip(&args).all(|(a, v)| super::wn::may_match(h, *a, *v, &mut bound))).then_some(bound)
}

/// The shrugs of a question over the shrug `rows`, as `Session::shrugs_for` says them: what each of `vars` is, `_`
/// where it is not known, and the line; one for each reading and reason, with every root its rows rest on.
pub fn shrugs_asked(rows: &[val::Val], h: &crate::term::Heap, asked: (&str, Option<&str>, &[crate::term::Term]), vars: &[(String, crate::term::Sym)]) -> Vec<(Vec<String>, String)> {
    let mut by: std::collections::BTreeMap<String, (Vec<String>, crate::mesh::HashMap<crate::term::Sym, val::Val>, Vec<[val::Val; 3]>)> = Default::default();
    for r in rows.chunks(3) {
        let Some(bound) = shrug_binds(h, asked, r[0]) else { continue };
        let row: Vec<String> = vars.iter().map(|v| bound.get(&v.1).map_or_else(|| "_".to_string(), |x| pretty(super::wn::unlabelled(*x)))).collect();
        let key = if vars.is_empty() { "true".to_string() } else { vars.iter().zip(&row).map(|(v, x)| format!("{} = {x}", v.0)).collect::<Vec<_>>().join(", ") };
        by.entry(key).or_insert_with(|| (row, bound, Vec::new())).2.push([r[0], r[1], r[2]]);
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by(|a, b| crate::term::cmp_js(&a.0, &b.0));
    by.into_iter().flat_map(|(_, (row, bound, rows))| {
        let mut least: std::collections::BTreeMap<String, String> = Default::default();
        for (r, _) in asked_shrugs(&rows, &shown_asked(h, asked, &bound)) {
            let (reason, line) = r;
            let l = least.entry(reason).or_insert_with(|| line.clone());
            if crate::term::cmp_js(&line, l).is_lt() {
                *l = line;
            }
        }
        least.into_values().map(move |l| (row.clone(), l)).collect::<Vec<_>>()
    }).collect()
}

/// The atom a question asks as a shrug's line names it, `_` at each place it leaves open.
fn shown_asked(h: &crate::term::Heap, (name, book, args): (&str, Option<&str>, &[crate::term::Term]), bound: &crate::mesh::HashMap<crate::term::Sym, val::Val>) -> String {
    let args: Vec<String> = args.iter().map(|a| pretty(super::wn::asked_val(h, *a, bound))).collect();
    let atom = if args.is_empty() { name.to_string() } else { format!("{name}({})", args.join(", ")) };
    match book {
        Some(b) if b != "main" => format!("in({b}, {atom})"),
        _ => atom,
    }
}

/// The roots a shrug row rests on; a row with a cause of its own is a root.
pub(crate) fn roots_of(r: &[val::Val]) -> Vec<val::Val> {
    let d = val::dict();
    match d.get(r[2]) {
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("from") && a.len() == 1 => list_of(a[0]),
        _ => vec![r[0]],
    }
}

/// The rows that name a question, as it is told: those that rest on other shrugs are one, the question's own, with
/// every root of theirs (which of a tuple's readings the evaluation kept is not the answer's); a row with a cause of
/// its own is itself. Each is its reason and line, and what follows it: its target, or the roots.
#[allow(clippy::type_complexity)]
fn asked_shrugs(rows: &[[val::Val; 3]], asked: &str) -> Vec<((String, String), Result<val::Val, Vec<val::Val>>)> {
    let d = val::dict();
    let mut out: Vec<((String, String), Result<val::Val, Vec<val::Val>>)> = Vec::new();
    let mut roots: Option<(val::Val, Vec<val::Val>)> = None;
    for r in rows {
        match d.get(r[2]) {
            Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("from") && a.len() == 1 => roots.get_or_insert_with(|| (r[1], Vec::new())).1.extend(list_of(a[0])),
            _ => {
                let one = ((d.text(r[1]).unwrap_or_default(), shrug_line(r)), Ok(r[0]));
                if !out.iter().any(|x| x.0 == one.0) {
                    out.push(one);
                }
            }
        }
    }
    if let Some((reason, mut v)) = roots {
        v.sort_by_cached_key(|x| pretty(*x));
        v.dedup();
        let reason = d.text(reason).unwrap_or_default();
        let from: Vec<String> = v.iter().map(|x| pretty(*x)).collect();
        let line = format!("{asked} is a shrug: {reason}, {}; from([{}])", crate::shrug::reason_text(&reason).unwrap_or(""), from.join(", "));
        out.insert(0, ((reason, line), Err(v)));
    }
    out
}

/// A question that is a shrug, and the roots it rests on, as `rofl why` says them.
pub fn shrug_text(prog: &Program, sets: &[Shard], h: &crate::term::Heap, asked: (&str, Option<&str>, &[crate::term::Term])) -> Option<String> {
    let d = val::dict();
    let mut rows = shrugs(prog, sets);
    rows.sort_by_cached_key(|r| {
        let mut k = String::new();
        for v in r {
            d.canon(*v, &mut k);
            k.push(',');
        }
        k.encode_utf16().collect::<Vec<u16>>()
    });
    let named: Vec<[val::Val; 3]> = rows.iter().filter(|r| shrug_names(h, asked, r[0])).copied().collect();
    let mut out = String::new();
    for ((_, line), rest) in asked_shrugs(&named, &shown_asked(h, asked, &Default::default())) {
        out.push_str(&format!("{line}\n"));
        let roots = match rest {
            Ok(target) => {
                out.push_str(&widened_lines(prog, target, "  "));
                continue;
            }
            Err(roots) => roots,
        };
        for root in roots {
            for r in rows.iter().filter(|r| r[0] == root) {
                out.push_str(&format!("  root {}\n", shrug_line(r)));
            }
            out.push_str(&widened_lines(prog, root, "    "));
            // a rule's own fault: the rule
            let Some(val::Entry::Func(n, a)) = d.get(root) else { continue };
            if d.text(n).as_deref() == Some("$rule") && a.len() == 1 {
                let id = d.text(a[0]).unwrap_or_default();
                if let Some(rule) = prog.rules.iter().find(|x| x.text.split(' ').next() == Some(id.as_str())) {
                    out.push_str(&format!("    {}\n", rule.text.split_once(' ').map_or("", |x| x.1)));
                }
            }
        }
    }
    (!out.is_empty()).then(|| out + "\n")
}

/// One shrug row as a line: its target, the reason and what it says, the rest.
fn shrug_line(r: &[val::Val; 3]) -> String {
    let d = val::dict();
    let reason = d.text(r[1]).unwrap_or_default();
    let mut meta = pretty(r[2]);
    if let Some(t) = d.text(r[2]).as_deref().and_then(crate::shrug::cause_text) {
        meta = format!("{meta}, {t}");
    }
    format!("{} is a shrug: {reason}, {}; {meta}", pretty(r[0]), crate::shrug::reason_text(&reason).unwrap_or(""))
}

/// The widened witness of a cell's hole: the declared N, each widening it took and each narrowing.
pub fn widened_lines(prog: &Program, target: val::Val, pad: &str) -> String {
    let Some(((r, k), (steps, narrowed))) = prog.wmarks.iter().find(|((r, k), _)| crate::mesh::eval::lattice_term(&prog.rels[*r].name, k) == target) else { return String::new() };
    let Some(v) = prog.frozen.get(&(*r, k.clone())) else { return String::new() };
    let n = prog.widen.get(r).map_or(0, |w| w.0);
    let mut out = format!(
        "{pad}[widened: after {n} improvement{} each end the join moved went to the next bound its rules write, or to its infinity; the least value lies within {}, which is an over-approximation of it]\n",
        if n == 1 { "" } else { "s" },
        pretty(*v)
    );
    for [o, c, j, w] in steps {
        out.push_str(&format!("{pad}  {} joined with {} is {}, widened to {}\n", pretty(*o), pretty(*c), pretty(*j), pretty(*w)));
    }
    for [b, f, a] in narrowed.iter().filter(|_| crate::brk!("narrow_why_bare" => false; true)) {
        out.push_str(&format!("{pad}  narrowed {} to {} by {}, the join of what its rules contribute from it\n", pretty(*b), pretty(*a), pretty(*f)));
    }
    out
}

/// The single-step whynot a why inlines under a negation that held, walked over the rows, its variables numbered on
/// from the engine's.
pub(crate) fn neg_demo(e: &mut crate::engine::Eval, key: &str, prog: &Program, sets: &[Shard], made: &mut Option<super::wn::Made>) -> Option<String> {
    let lit = e.parse_lit(key).ok()?;
    let b = crate::engine::WhynotBounds { max_depth: 1, max_nodes: 64, all: true };
    let mut counter = e.rename_counter;
    let mut rows = super::wn::Rows::over(e, prog, sets, made.take());
    let r = crate::wn::whynot_from(&mut rows, &lit, &b, None, &mut counter);
    *made = Some(rows.keep());
    e.rename_counter = counter;
    r.ok().map(|(_, t)| t)
}
