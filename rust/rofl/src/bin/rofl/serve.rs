//! `rofl serve`, THE ENGINE AS A SERVICE: one JSON object per line in, one out.
//!
//! The owner asked for the port to be usable "as a library or as a DBMS" from
//! node. Two ways to do that, and this is the second on purpose:
//!
//!   * a native addon (napi/neon) — no serialisation, and a compiled artifact
//!     per node version and per platform that has to be built before anything
//!     can be tried;
//!   * a child process speaking newline-delimited JSON — one binary, `cargo
//!     build`, and a client that is fifty lines of TypeScript with no
//!     dependencies and no build step.
//!
//! The second is chosen because of WHAT THE SURFACE ALREADY COSTS. A question
//! here is 5.5 ms with its key bound and 12 469 ms scanning a million rows
//! (docs/port-surface.md, measurement 1); a pipe round-trip is tens of
//! microseconds. Serialisation is under a percent of the cheapest verb this
//! surface has, and it buys away an entire build system. If a workload ever
//! appears whose asks are dominated by the pipe, the numbers will say so and
//! the addon can be written then — against this protocol, which is the thing
//! worth fixing early.
//!
//! WHAT IS DELIBERATELY NOT SENT DOWN THE PIPE: the whole state. `canonicalState`
//! is one string and V8 caps a string at about 512 MB, which is what makes the
//! port unjudged above roughly 3M facts. So `state` writes to a PATH by default
//! and only returns the text when asked, and `ask` is the verb meant to be
//! used — it returns rows, and rows are what a caller wanted anyway.
//!
//! A WORLD EVALUATED STAYS IN MEMORY AND TAKES ITS CHANGES ITSELF (mesh/warm.rs): an edit, an `assert`, a `load` or a
//! `retract` of facts costs what it moves, and so do the first `ask`, `why`, `whynot` and what a `watch` is told after
//! it; a rule in or out is taken on from the same memory. docs/cli.md, *What an edit costs*, names the worlds that do not.
//!
//! Sessions are numbered and held here. `fork` is the cheap verb (measurement
//! 2) and the protocol makes it the obvious one: `open` takes a seed, `fork`
//! takes a session id.
//!
//! `rofl serve FILE...` opens session 1 on the world of the files, evaluated, before the first request.
//!
//!   {"op":"open","seedPath":"x.seed.json"}   -> {"ok":true,"session":1,...}; `keptPath` opens a kept image,
//!     `volumePath` maps a volume
//!     `open` and `fresh` also take the walls a snapshot does not carry:
//!     `space` (rows), `retainTicks` and `mode` ("rounds" or "strata")
//!   {"op":"fork","session":1}                -> {"ok":true,"session":2}
//!     `fresh` and `fork` take `name`: the world is kept by it among the kept worlds (kept.rs `slot`), and each
//!     evaluation, in any process, is taken on by delta from what was last kept there (docs/cli.md)
//!   {"op":"assert","session":2,"rofl":"p(a)."}     -> {"added":n,"full":null|"why"}: into an evaluated
//!                                                        world by delta (Session::assert_delta), else evaluated again
//!   {"op":"load","session":2,"path":"pack.rofl"}      -> {"admitted":n,"full":null|"why"}: the same for facts and rules
//!                                                        (`rofl` the text itself; `paths`: many files, the program
//!                                                        prepared once after the last)
//!   {"op":"evaluate","session":2}                  -> waits for the world's adapters; with "wait":false it answers at
//!                                                        once, "flying":k wants in flight, their answers loaded later;
//!                                                        "again": what the world held whole and this pass derived again
//!                                                        (what nothing touched is kept, engine/layer.rs)
//!   {"op":"resume","session":2,"steps":n}            -> as evaluate, and "resumed": went on from where the budget
//!                                                        stopped the last evaluation, or evaluated again
//!   {"op":"ask","session":2,"query":"p(X)"}            -> {"vars","rows","shrugs","places","partial","unpopulatable",...}:
//!                                                        unpopulatable as src/api.ts `query` says it; "short":
//!                                                        why the question itself was cut, where it was
//!   {"op":"unpopulatable","session":2,"query":"p(X)"}  -> {"unpopulatable":...}: that alone, no row read
//!   {"op":"why","session":2,"query":"p(a)"}            -> {"text":...}
//!   {"op":"why","session":2,"query":"c(a)","all":true} -> every member of every cell
//!   {"op":"whynot","session":2,"query":"p(b)","depth":6,"nodes":64}
//!                                                     -> {"holds":false,"text":...}
//!   {"op":"whynot","session":2,"query":"p(X)","files":[["na","a.ts"],...]}
//!                                                     -> {"files":[{"file","found","stops","text"}]}: a row a file,
//!                                                        a file being the key prefix its nodes share
//!   {"op":"excise","session":2,"query":"q(a)"}         -> {"removed":[...],"added":[...]}
//!   {"op":"retract","session":2,"query":"q(a)"}       -> {"full":null|"why","touched":k,"pass":"set"|null}:
//!                                                        the base fact out by the pass `edit` takes it by (the set's),
//!                                                        evaluated again where it refuses
//!   {"op":"volumes","session":1,"path":"corpus.rofl"} -> {"session":n,"files":n,"facts":n,"ms":n}: the corpus
//!     evaluated whole over the program of session 1 (forked), its files by the key prefix their nodes share
//!   {"op":"volumes_edit","session":n,"files":[{"at":3,"rofl":"..."}]} -> {"files":[3],"ms":n}: files edited by
//!     their place, taken out and in by delta
//!   {"op":"edit","session":2,"was":TEXT,"rofl":TEXT} -> {"out":n,"added":n,"full":null|"why","partial":b}: a text
//!                                                        swapped for another by delta (a file edited), in a world that
//!                                                        cut a book its lemmas proved again
//!   {"op":"edit","session":2,"out":["q(a)","q(b)"],"rofl":"q(c)."} -> {"out":n,"added":n,"touched":k,"full":null|"why"}:
//!                                                        an edit in one request: the base facts `out` names taken out
//!                                                        in one pass by delta (Session::retract_queries_delta), then
//!                                                        the facts of `rofl` in by delta; either may be left out. Refused
//!                                                        whole, nothing touched, if `out` names no fact or a derived
//!                                                        one; where a delta is refused, `full` says why and the world
//!                                                        is evaluated once, at the end. A watch is told its net change.
//!                                                        An entry of `out` written as a rule (`p(X) :- q(X).`) takes
//!                                                        that rule out (Session::retract_rules_delta); `rofl` with a
//!                                                        rule in it is loaded, as `load` with `who`
//!   {"op":"dispatch","session":2,"journal":"dir"}  -> {"loaded":n}: the permitted `does` wants sent, each in the
//!                                                        append-only journal dir/does.journal, never twice
//!                                                        (docs/intents.md D6); `assert` and `load` refuse what
//!                                                        `permit` reads
//!   {"op":"inbox","session":2,"waitMs":n}   -> {"loaded":n,"flying":k}: what the world's adapters answered since,
//!                                                        loaded by delta, waiting up to n ms for a first answer;
//!                                                        every other request loads it too before it is answered
//!                                                        (src/adapter.rs `Post`)
//!   {"op":"tick","session":2}
//!   {"op":"state","session":2,"path":"out.txt"}   (as `rows`: of a world not evaluated yet, a fork or one just
//!                                                        loaded, what was given alone, and "evaluated":false says so)
//!   {"op":"keep","session":2,"path":"w.kept"}  -> {"path":...,"bytes":n}: the world as a kept image; an evaluated
//!                                                        world opens evaluated (`open` with `keptPath`); with
//!                                                        "volume":true, as a volume (`open` with `volumePath`)
//!   {"op":"close","session":2}
//!   {"op":"fresh","budget":n}                  -> {"session":n}: an empty world, no seed; `load` fills it
//!   {"op":"facts","session":2}                 -> {"facts":n,"tick":t}
//!   {"op":"watch","session":2,"rels":[{"rel":"red","book":"b1"},{"rel":"p"}]} -> {"watching":n}: from then on every
//!                                                        answer on the session carries "changes":[{"rel","book",
//!                                                        "added":[args...],"removed":[args...]}] for the watched rows
//!                                                        that came or went (args as `rows` writes them; no book: every
//!                                                        book), and "changes_by": "delta", "whole", "diff" or "lost"
//!                                                        (src/watch.rs); absent where nothing moved
//!   {"op":"unwatch","session":2,"rels":[...]}  -> {"watching":n}: those no longer watched; without "rels", none
//!   {"op":"spans","text":"..."}                -> {"spans":[[a,b],...]}: no session; the lines [a,b), from 0, of a
//!                                                        `.rofl.md` the reader reads as sentences, and each line of
//!                                                        its prose that asks (md `sentence_spans`)
//!
//!   any op on a session may carry "limit":{"ms":n,"bytes":n}: past n milliseconds, or n live bytes in this
//!   process, its evaluation stops as at the step budget, and the answer says "stopped":"clock"|"heap"|"nesting"
//!
//! THE STORE, READ PIECE BY PIECE, for a host that keeps the world here and reads only what it renders
//! (playground/rust.ts RustStore), each answer in a snapshot's own form:
//!   {"op":"rows","session":2,"rel":"r","persp":"main","at":{"0":"a"}} -> {"facts":[...]}: the facts of a relation, in one
//!                                                        book or all, those whose argument at each position is spelled so
//!   {"op":"fact","session":2,"key":"r[main](a)"}      -> {"fact":{...}|null}
//!   {"op":"firings","session":2,"key":"r[main](a)"}   -> {"firings":[...]}: ranked, the witness first
//!   {"op":"cell","session":2,"key":"$cell(...)"}      -> {"cell":{...}|null}
//!   {"op":"books","session":2,"rel":"r"}              -> {"books":[...]}
//!   {"op":"holding","session":2,"atom":"a","limit":1} -> {"facts":[...]}: the facts holding the atom anywhere in their terms,
//!                                                        or with "string" the string, in the order they were added
use rofl::engine::{WhynotBounds, DEFAULT_BUDGET, DEFAULT_SPACE};
use rofl::session::Session;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{BufRead, Write};
use std::sync::Arc;
use rofl::mesh::warm::Left;

/// The request's `limit.ms` as the instant (ms after mesh's `trace_start`) its evaluation stops; 0, none.
static UNTIL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Whether the request's own time (`limit`) is over.
fn past_limit() -> bool {
    let until = UNTIL.load(std::sync::atomic::Ordering::Relaxed);
    until > 0 && rofl::mesh::trace_start().elapsed().as_millis() as u64 >= until
}
/// The request's `limit.bytes`; 0, none.
static LIMIT_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The directories a world's texts are written to, one an evaluation.
static NEXT_DIR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// What `full` says of a change to a world mesh evaluated.
/// What the kernel writes of a world's evaluation, which no rule concludes.
const KERNEL_WRITES: [&str; 7] = ["hole", "derived_by", "shrug", "unknown", "stratum", "unstratified", "dominated_by"];
const WHOLE: &str = "mesh evaluated the world whole again";

fn str_of<'a>(r: &'a Value, k: &str, missing: &'static str) -> Result<&'a str, &'static str> {
    r.get(k).and_then(|v| v.as_str()).ok_or(missing)
}
fn session_id(r: &Value) -> Result<u64, &'static str> {
    r.get("session").and_then(|v| v.as_u64()).ok_or("`session` is required")
}
/// An optional array of strings.
fn strings(r: &Value, k: &str) -> Result<Option<Vec<String>>, String> {
    match r.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(a)) => a
            .iter()
            .map(|v| v.as_str().map(|s| s.to_string()).ok_or_else(|| format!("`{k}` is an array of strings")))
            .collect::<Result<Vec<_>, _>>()
            .map(Some),
        Some(_) => Err(format!("`{k}` is an array of strings")),
    }
}

/// A world's facts and rows by key, a relation at a time as one is first read, and its cells by key.
#[derive(Default)]
struct Keys {
    rels: HashMap<String, (HashMap<String, u32>, HashMap<String, (u32, u32, Vec<rofl::term::Term>)>)>,
    cells: Option<HashMap<String, u32>>,
    /// the live facts by each atom (true) and string (false) anywhere in their terms, in the store's order
    holding: Option<HashMap<(bool, u32), Vec<rofl::store::FactId>>>,
}

/// Where the rows alone of the named world kept at `p` lie, beside it.
fn rows_beside(p: &std::path::Path) -> String {
    format!("{}.rows.mesh", p.to_string_lossy().strip_suffix(".mesh").unwrap_or(&p.to_string_lossy()))
}

/// What a world kept by name was given, as texts: mesh reads them as the files of `rofl load`, for the world on disk
/// is told by its files. The facts taken out are named by key; the rules taken out, by id.
#[derive(Clone, Default)]
struct Texts {
    /// the sum of what was told while the world had no name, whose texts nobody reads again
    before: Option<String>,
    texts: Vec<String>,
    out: BTreeSet<String>,
    rules_out: BTreeSet<String>,
}

impl Texts {
    /// What the world was given, summed: a world kept with the same sum is the one these texts evaluate to.
    fn sum(&self) -> String {
        let all: Vec<&str> = self.before.iter().chain(&self.texts).map(String::as_str).chain(["\0out"]).chain(self.out.iter().map(String::as_str))
            .chain(["\0rules out"]).chain(self.rules_out.iter().map(String::as_str)).collect();
        rofl::store::fnv64(&all.join("\0"))
    }

    /// The texts let go, their sum kept.
    fn summed(&mut self) {
        *self = Texts { before: Some(self.sum()), ..Texts::default() };
    }

    /// The texts written as files in `dir`, a rule taken out left out of its text; None where one is not found
    /// alone on a line of a text, or some were let go.
    fn write(&self, front: &mut Session, dir: &std::path::Path) -> Option<Vec<String>> {
        if self.before.is_some() {
            return None;
        }
        let mut found = BTreeSet::new();
        let mut files = Vec::new();
        for (i, t) in self.texts.iter().enumerate() {
            let text = if self.rules_out.is_empty() {
                t.clone()
            } else {
                let mut kept = String::with_capacity(t.len());
                for l in t.lines() {
                    let id = l.contains(":-").then(|| rofl::program::rules_named(&mut front.eval, l).ok()).flatten();
                    match id.as_deref() {
                        Some([(id, _)]) if self.rules_out.contains(front.eval.h.name(*id)) => {
                            found.insert(front.eval.h.name(*id).to_string());
                        }
                        _ => {
                            kept.push_str(l);
                            kept.push('\n');
                        }
                    }
                }
                kept
            };
            let f = dir.join(format!("{i}.rofl"));
            std::fs::write(&f, text).ok()?;
            files.push(f.to_string_lossy().into_owned());
        }
        (found.len() == self.rules_out.len()).then_some(files)
    }
}

/// What one evaluation on mesh handed back: the session filled (none where mesh went to a child of its own), the
/// world held for its questions, the keys of its facts and the excises it took by delta, where asked.
struct Ran {
    session: Option<Session>,
    held: Option<rofl::mesh::held::Held>,
    keys: Option<rofl::mesh::Keys>,
    excised: Vec<rofl::mesh::Excised>,
    /// the workers' state, for the next run to take a change on by delta
    state: Option<Vec<u64>>,
    /// whether the run took the world kept on by delta (Ok) or evaluated it whole, and why (Err)
    resumed: Option<Result<String, String>>,
}

/// A world given `texts` over `front` evaluated as `rofl serve` evaluates one kept under `name` (on every core, taken on by delta from
/// what any process last kept under that name, and kept there again), its session filled: what `rofl nb` asks.
pub fn evaluated_named(front: Session, texts: Vec<String>, name: String) -> Result<Session, String> {
    let mut w = World::told_all(front, Some(name));
    if let Some(t) = &mut w.texts { t.texts = texts }
    w.settle()?;
    let mut s = w.seen.take().expect("a world settled holds its session");
    s.eval.held = w.held.take();
    Ok(s)
}

/// A session's world: what it was given, its program and base facts as the front end reads them and never evaluated,
/// and what mesh evaluated of them, held until the next change.
struct World {
    front: Session,
    /// the front was told all it holds: not so of a world opened from a seed, an image or a volume, or past a tick
    from_start: bool,
    /// what it was given, as texts where it is kept by name; none where the front was not told all it holds
    texts: Option<Texts>,
    /// the world mesh evaluated: every fact and derivation, as the question verbs read them
    seen: Option<Session>,
    held: Option<Arc<rofl::mesh::held::Held>>,
    /// a world that seals its provenance evaluated once more with its derivations, for the whys asked of this version;
    /// and the view its rows were kept for, where the why asks one
    proofs: Option<((u64, Option<String>), Session, rofl::mesh::held::Held)>,
    /// how its last evaluation went, as `evaluate` answers it
    last: Value,
    /// how many times it changed or was evaluated: what a watcher was last told of
    version: u64,
    /// whether `seen` holds every row and derivation (`Held::fill`): filled on the first read that needs it
    filled: bool,
    /// the name its caller keeps it under among the kept worlds (`kept::slot`): its evaluation is taken on by delta
    /// from what any process last kept under that name, and kept there again
    name: Option<String>,
    /// the world as mesh last kept it with its workers' state, which a change is taken on from by delta
    kept: Option<std::path::PathBuf>,
    /// how the last change was taken: None by delta, else why the world was evaluated whole
    whole: Option<String>,
    /// the rows of a named world raised as it was kept, its texts unchanged since: questions its rows answer are
    /// answered from them, and anything else evaluates it (`evaluated`), by delta from what was kept
    raised: Option<(String, rofl::mesh::image::Image)>,
    /// the world held before, where it did not take the change itself, for the run that evaluates it to go on from
    before: Option<Arc<rofl::mesh::held::Held>>,
    /// the world held by the session this one was forked of, while that takes no change: this one goes on from a copy
    lent: std::sync::Weak<rofl::mesh::held::Held>,
    /// the facts gone and come by the change it did not take
    shaped: Option<[rofl::mesh::warm::Facts; 2]>,
    /// the version the world held took a change to itself, and tells what it moved of (`Held::moved_of`)
    moved: Option<u64>,
    /// where its wants go once an `evaluate` said `"wait":false`, until one waits for their answers
    post: Option<rofl::adapter::Post>,
}

/// The kept state a world leaves in the temporary directory goes with it.
impl Drop for World {
    fn drop(&mut self) {
        if let Some(k) = self.kept.take() {
            let _ = std::fs::remove_file(k);
        }
    }
}

impl World {
    /// A world of a front told all it holds, kept under `name` where it has one.
    fn told_all(front: Session, name: Option<String>) -> World {
        let mut w = World::of(front, true);
        (w.texts, w.name) = (Some(Texts::default()), name);
        w
    }

    fn of(front: Session, from_start: bool) -> World {
        World { front, from_start, texts: None, seen: None, held: None, proofs: None, last: Value::Null, version: 0, filled: true, name: None, kept: None, whole: None, raised: None, before: None, lent: Default::default(), shaped: None, moved: None, post: None }
    }

    /// A text loaded or asserted: the facts and rules it states are no longer out.
    fn given(&mut self, text: &str) {
        let Some(t) = self.texts.as_mut() else { return };
        let s = &mut self.front;
        if let Some(Ok((ids, _, _))) = (!t.out.is_empty()).then(|| s.facts_of(text)) {
            for f in ids {
                t.out.remove(&s.eval.store.key(&s.eval.h, f));
            }
        }
        if !t.rules_out.is_empty() {
            for l in text.lines().filter(|l| l.contains(":-")) {
                for (id, _) in rofl::program::rules_named(&mut s.eval, l).unwrap_or_default() {
                    t.rules_out.remove(s.eval.h.name(id));
                }
            }
        }
        t.texts.push(text.to_string());
        self.unread();
    }

    /// How many of its wants are in flight.
    fn flying(&self) -> usize {
        self.post.as_ref().map_or(0, |p| p.flying())
    }

    /// What its adapters answered since, given to the world, which is evaluated with it and sends what it then wants;
    /// `wait`, how long for a first answer while any want is in flight. How many facts came.
    fn collect(&mut self, wait: Option<std::time::Duration>) -> Result<usize, String> {
        self.front.post = self.post.take();
        let got = self.front.arrived(wait);
        self.post = self.front.post.take();
        let text = got?;
        if text.is_empty() {
            return Ok(0);
        }
        self.front.load(&text, None).map_err(|d| format!("an adapter's answer was refused: {}", d.join("; ")))?;
        self.given(&text);
        self.changed()?;
        Ok(text.lines().count())
    }

    /// A base fact taken out, by its query: its key noted before the front takes it out.
    fn fact_out(&mut self, q: &str) -> Result<(), String> {
        let s = &mut self.front;
        let ids = s.facts_of(&format!("{}.", q.trim().trim_end_matches('.')))?.0;
        s.retract(q)?;
        if let Some(t) = self.texts.as_mut() {
            t.out.extend(ids.iter().map(|f| s.eval.store.key(&s.eval.h, *f)));
        }
        self.unread();
        Ok(())
    }

    /// `fact_out` of each.
    fn facts_out(&mut self, qs: &[&str]) -> Result<(), String> {
        if qs.len() < 2 || !self.front.retract_plain(qs) {
            return qs.iter().try_for_each(|q| self.fact_out(q));
        }
        if let Some(t) = self.texts.as_mut() {
            for q in qs {
                let ids = self.front.facts_of(&format!("{}.", q.trim().trim_end_matches('.')))?.0;
                t.out.extend(ids.iter().map(|f| self.front.eval.store.key(&self.front.eval.h, *f)));
            }
        }
        self.unread();
        Ok(())
    }

    /// Rules taken out, each written as in the program: the rows a load wrote for them go, and the program is
    /// prepared again.
    fn rules_out(&mut self, text: &str) -> Result<(), String> {
        if rofl::brk!("rule_out_unprepared" => true; false) {
            return Ok(());
        }
        let s = &mut self.front;
        let ids = s.rules_out(text)?;
        if let Some(t) = self.texts.as_mut() {
            t.rules_out.extend(ids.iter().map(|id| s.eval.h.name(*id).to_string()));
        }
        self.unread();
        Ok(())
    }

    /// The world evaluated, by mesh, where a change left it to be, its session filled.
    fn settle(&mut self) -> Result<&mut Session, String> {
        self.evaluated()?;
        self.full();
        Ok(self.seen.as_mut().unwrap())
    }

    /// The world evaluated, by mesh, where a change left it to be; its session is filled only by a read that needs
    /// it (`full`).
    fn evaluated(&mut self) -> Result<(), String> {
        self.evaluated_from(true)
    }

    /// The world settled to explain `rel`, evaluated afresh first where its changes made a history that is read
    /// (`reads`), and taken on where facts of `rel` came to it from outside.
    fn afresh_where(&mut self, rel: &str, reads: impl Fn(&rofl::mesh::held::Held) -> bool) -> Result<(), String> {
        self.evaluated()?;
        if self.held.as_ref().is_some_and(|h| h.outside(rel)) {
            (self.seen, self.before, self.shaped) = (None, self.held.take(), Some(Default::default()));
            // (who gave the facts is written for the world to be told it, all of it news)
            if rel == "asserted_by" {
                self.front.eval.settle_provenance();
                self.before = None;
            }
            let version = self.version;
            self.evaluated()?;
            (self.version, self.moved) = (version, None);
        }
        if self.held.as_ref().is_some_and(|h| h.aged() && reads(h)) {
            (self.seen, self.held) = (None, None);
            let version = self.version;
            self.evaluated_from(false)?;
            (self.version, self.moved) = (version, None);
        }
        // (an explanation is walked over the rows mesh holds: the session is filled where they do not tell it)
        match self.held.as_ref().filter(|h| h.warm() && !self.filled) {
            Some(h) => h.marks(self.seen.as_mut().unwrap()),
            None => self.full(),
        }
        Ok(())
    }

    /// The derivations a why reads, of a world that keeps none: evaluated again from all it was given. The session
    /// alone cannot be: a file of columns is read by mesh and never by it.
    fn prove(&mut self, q: &str) -> Result<Option<(&mut Session, &rofl::mesh::held::Held)>, String> {
        if self.held.as_ref().is_none_or(|h| h.proven()) {
            return Ok(None);
        }
        let s = self.seen.as_mut().unwrap();
        let view = if s.of_view(q)? { Some(s.why_lit(q)?.rel) } else { None };
        let at = (self.version, view.map(|r| s.eval.h.name(r).to_string()));
        if self.proofs.as_ref().is_none_or(|p| p.0 != at) {
            let asks: Vec<String> = at.1.iter().flat_map(|v| ["--asks".to_string(), v.clone()]).collect();
            rofl::mesh::WITNESS.store(true, std::sync::atomic::Ordering::Relaxed);
            let ran = self.run(&asks);
            rofl::mesh::WITNESS.store(false, std::sync::atomic::Ordering::Relaxed);
            let ran = ran?;
            self.proofs = ran.session.zip(ran.held).map(|(s, h)| (at, s, h));
        }
        Ok(self.proofs.as_mut().map(|(_, s, h)| (s, &*h)))
    }

    /// `evaluated`, taken on from the world kept before where `on`.
    fn evaluated_from(&mut self, on: bool) -> Result<(), String> {
        if self.seen.is_none() {
            // (a world raised as it was kept, opened now for a question its rows do not answer, cost what it cost then)
            let cost = self.raised.take().filter(|(sum, _)| Some(sum) == self.sum().as_ref()).map(|_| self.last["steps"].clone());
            let t = std::time::Instant::now();
            let s0 = rofl::engine::STEPS_DONE.load(std::sync::atomic::Ordering::Relaxed);
            let named = self.named();
            let kept = self.kept.take().filter(|_| self.from_start).or_else(|| named.clone().filter(|p| p.exists())).filter(|_| on);
            let mut extra = vec!["--keep-state".to_string()];
            let moved = self.shaped.take();
            // (what a world asks names the rules it runs)
            let asked_less = self.from_start && !self.front.asks_gone().is_empty();
            let left = match (self.before.take(), std::mem::take(&mut self.lent).upgrade()) {
                _ if !on || asked_less || kept.is_some() => None,
                (Some(h), _) => Arc::into_inner(h).and_then(|h| h.left()).map(|l| Left { moved, ..l }),
                (None, Some(h)) => rofl::mesh::warm::noted(&mut self.front.eval, h.told_who()).and_then(|moved| Some(Left { moved: Some(moved), ..h.lent()? })),
                (None, None) => None,
            };
            let goes_on = left.is_some();
            *rofl::mesh::GOES_ON.lock().unwrap() = left;
            if goes_on {
                extra.extend(["--resume".to_string(), rofl::mesh::ON_HELD.to_string()]);
            } else if let Some(k) = &kept {
                extra.extend(["--resume".to_string(), k.to_string_lossy().into_owned()]);
            }
            // (a change mesh declines only as it evaluates it is evaluated again whole)
            let ran = self.run(&extra);
            *rofl::mesh::GOES_ON.lock().unwrap() = None;
            // (what a whole evaluation freed is many times what the changes after it will ask for)
            if !goes_on {
                crate::give_back();
            }
            let ran = match ran {
                Err(e) if (kept.is_some() || goes_on) && e.contains("not by delta") => {
                    let ran = self.run(&extra[..1]);
                    ran.map(|mut r| {
                        r.resumed = Some(Err(e.trim_start_matches("then: ").to_string()));
                        r
                    })
                }
                r => r,
            };
            if let Some(k) = kept.as_ref().filter(|k| Some(*k) != named.as_ref()) {
                let _ = std::fs::remove_file(k);
            }
            let ran = ran?;
            self.whole = match &ran.resumed {
                Some(Ok(_)) => None,
                Some(Err(e)) => Some(format!("{WHOLE}: {e}")),
                None => Some(WHOLE.to_string()),
            };
            // (a world whose wants are in flight is not kept under its name: they fly in this process alone)
            let keep = named.as_ref().filter(|_| self.flying() == 0);
            if let (Some(h), Some(st), Some(p)) = (&ran.held, ran.state.as_ref().filter(|st| !st.is_empty()), keep) {
                if let Some(Err(e)) = h.words(st).map(|w| crate::kept::keep_words(&p.to_string_lossy(), w.len(), true, |f| rofl::mesh::image::write_words(f, &w))) {
                    eprintln!("the world {} is not kept: {e}", self.name.as_deref().unwrap_or_default());
                }
            } else if let (Some(h), Some(st)) = (&ran.held, ran.state.as_ref().filter(|st| !st.is_empty())) {
                let p = rofl::tmp::at(&format!("serve-{}.mesh", NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
                if h.keep(&p.to_string_lossy(), st) {
                    self.kept = Some(p);
                }
            }
            let s = match ran.session {
                Some(s) => s,
                // (a world mesh evaluates again in a child of its own is the current engine's, as `rofl load` has it)
                None => {
                    let mut s = self.front.fork();
                    s.evaluate().map_err(|e| rofl::describe(&e))?;
                    s
                }
            };
            self.filled = ran.held.is_none();
            self.held = ran.held.map(Arc::new);
            // (a world taken on tells what the rules moved, as one that took a change itself)
            self.moved = self.held.as_ref().filter(|h| h.moves().is_some()).map(|_| self.version + 1);
            let space = self.front.eval.space;
            self.last = json!({
                "partial": s.eval.store.partial_eval, "staged": false, "steps": cost.unwrap_or_else(|| json!(rofl::engine::STEPS_DONE.load(std::sync::atomic::Ordering::Relaxed) - s0)), "peakRows": s.eval.store.fact_count(),
                "space": (space != i64::MAX).then_some(space), "flying": 0, "again": [], "hot": [],
                "ms": t.elapsed().as_millis() as u64, "by": if self.whole.is_none() { "delta" } else { "whole" },
                "kept": named.filter(|p| p.exists()).map(|p| p.to_string_lossy().into_owned()),
            });
            let kept = self.named().filter(|p| self.flying() == 0 && p.exists());
            if let (Some(h), Some((p, sum))) = (&self.held, kept.and_then(|p| Some((p, self.sum()?)))) {
                let note = format!("{sum}\n{}", self.last);
                if let Some(Err(e)) = h.rows_words(&note).map(|w| crate::kept::keep_words(&rows_beside(&p), w.len(), true, |f| rofl::mesh::image::write_words(f, &w))) {
                    eprintln!("the rows of the world {} are not kept: {e}", self.name.as_deref().unwrap_or_default());
                }
            }
            self.seen = Some(s);
            self.version += 1;
            rofl::mesh::warm::note(&mut self.front.eval, self.held.as_ref().is_some_and(|h| h.warm()));
        }
        Ok(())
    }

    /// The world evaluated, or a named one whose texts did not change since it was kept raised from its rows alone:
    /// nothing is read or evaluated until a question its rows do not answer.
    fn evaluated_or_raised(&mut self) -> Result<(), String> {
        if self.seen.is_some() || self.raised.is_some() {
            return Ok(());
        }
        let t = std::time::Instant::now();
        let raised = self.named().zip(self.sum()).and_then(|(p, sum)| {
            let rows = rows_beside(&p);
            let note = rofl::mesh::image::note(&rows).ok()?;
            let (kept, last) = note.split_once('\n')?;
            let last: Value = serde_json::from_str(last).ok().filter(|_| kept == sum && p.exists())?;
            Some((rofl::mesh::image::read(&rows).ok()?, last))
        });
        let Some((img, mut last)) = raised else { return self.evaluated() };
        last["ms"] = json!(t.elapsed().as_millis() as u64);
        last["by"] = json!("kept");
        self.last = last;
        self.raised = self.sum().map(|sum| (sum, img));
        self.version += 1;
        Ok(())
    }

    /// The rows of the world raised, while what it was given is what they were kept from.
    fn raised(&mut self) -> Option<&rofl::mesh::image::Image> {
        if self.seen.is_some() || self.raised.as_ref().is_some_and(|(sum, _)| Some(sum) != self.sum().as_ref()) {
            self.raised = None;
        }
        self.raised.as_ref().map(|(_, img)| img)
    }

    /// `Texts::sum`; none of a world not told all it holds.
    fn sum(&self) -> Option<String> {
        self.texts.as_ref().map(Texts::sum)
    }

    /// The texts of a world with no name let go: it is evaluated from its session.
    fn unread(&mut self) {
        if let Some(t) = self.texts.as_mut().filter(|_| self.name.is_none()) {
            t.summed();
        }
    }

    /// Where the world of the name it is kept under lies, its walls beside the name; none for a world not named or
    /// not given as texts.
    fn named(&self) -> Option<std::path::PathBuf> {
        let name = self.name.as_ref().filter(|_| self.from_start)?;
        let e = &self.front.eval;
        let key = [format!("serve:{name}"), e.budget.to_string(), e.space.to_string(), matches!(e.mode, rofl::engine::Mode::Strata).to_string()];
        let slot = crate::kept::slot(&key, &[])?;
        Some(std::path::PathBuf::from(format!("{}.mesh", slot.strip_suffix(".vol").unwrap_or(&slot))))
    }

    /// One evaluation of the world on mesh, `extra` beside its walls; a refusal ends it, not the server, and says why.
    fn run(&mut self, extra: &[String]) -> Result<Ran, String> {
        let e = &self.front.eval;
        let workers = if e.budget < DEFAULT_BUDGET { 1 } else { rofl::engine::cores() };
        let mut args = vec!["-w".to_string(), workers.to_string(), "--world".into()];
        if e.budget != DEFAULT_BUDGET {
            args.extend(["--budget".into(), e.budget.to_string()]);
        }
        if e.space != DEFAULT_SPACE {
            args.extend(["--space".into(), e.space.to_string()]);
        }
        if matches!(e.mode, rofl::engine::Mode::Strata) {
            args.push("--strata".into());
        }
        args.extend(extra.iter().cloned());
        // the session as it stands; of a world kept by name its texts as files, which its image is kept by
        let dir = rofl::tmp::at(&format!("serve-{}", NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        // (a world held is taken on by the session itself: what it holds is not read again from its texts)
        let on_held = extra.iter().any(|a| a == rofl::mesh::ON_HELD);
        let files = match self.texts.as_ref().filter(|_| !on_held && self.name.is_some()) {
            Some(t) => std::fs::create_dir_all(&dir).ok().and_then(|_| t.write(&mut self.front, &dir)).map(|f| (f, t.out.clone())),
            None => None,
        };
        let front = match files {
            Some((files, out)) => {
                args.extend(out.into_iter().flat_map(|k| ["--retract".to_string(), k]));
                args.extend(files);
                None
            }
            None => Some(&mut self.front),
        };
        let posted = self.post.is_some();
        let warm = !posted && self.from_start && self.name.is_none();
        if posted {
            *rofl::adapter::POSTED.lock().unwrap() = self.post.take();
        }
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            rofl::mesh::scoped(|| {
                rofl::mesh::HOLD.store(true, std::sync::atomic::Ordering::Relaxed);
                rofl::mesh::WARM.store(warm, std::sync::atomic::Ordering::Relaxed);
                rofl::mesh::DEADLINE.store(UNTIL.load(std::sync::atomic::Ordering::Relaxed), std::sync::atomic::Ordering::Relaxed);
                rofl::mesh::BYTES.store(LIMIT_BYTES.load(std::sync::atomic::Ordering::Relaxed), std::sync::atomic::Ordering::Relaxed);
                rofl::mesh::WALLED.store(true, std::sync::atomic::Ordering::Relaxed);
                let session = rofl::mesh::evaluate_given(front, args);
                let held = rofl::mesh::HELD.lock().unwrap().take();
                let keys = rofl::mesh::HANDED_KEYS.lock().unwrap().take();
                let excised = std::mem::take(&mut *rofl::mesh::HANDED_EXCISE.lock().unwrap());
                let state = rofl::mesh::HANDED_RESUME.lock().unwrap().take().and_then(Result::ok).map(|s| s.whole());
                let resumed = rofl::mesh::RESUMED.lock().unwrap().take();
                Ran { session, held, keys, excised, state, resumed }
            })
        }));
        if posted {
            self.post = Some(rofl::adapter::POSTED.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default());
        }
        let _ = std::fs::remove_dir_all(&dir);
        match run.map_err(|p| p.downcast::<rofl::mesh::Quit>()) {
            Ok(r) => Ok(r),
            Err(Ok(q)) => Err(match q.1.strip_prefix("refused: ").unwrap_or(&q.1) {
                "" => "mesh refused the world".to_string(),
                m => m.to_string(),
            }),
            Err(Err(p)) => Err(format!("mesh failed on the world: {}", p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())),
        }
    }

    /// The world as it stands: evaluated, or as given where it is not yet.
    fn now(&mut self) -> &mut Session {
        if self.raised.is_some() && self.seen.is_none() {
            if let Err(e) = self.evaluated() {
                eprintln!("{e}");
            }
        }
        self.full();
        self.seen.as_mut().unwrap_or(&mut self.front)
    }

    /// Whether the relation `q` asks is one no rule concludes: its rows are the facts given, which the session
    /// holds before it is filled.
    fn given_only(&mut self, q: &str) -> bool {
        let s = self.seen.as_mut().unwrap_or(&mut self.front);
        let name = q.split(['(', '[']).next().unwrap_or("").trim();
        // (what the kernel writes of an evaluation, a hole or a derivation, is put in the session as it is filled)
        if KERNEL_WRITES.contains(&name) || name.starts_with("agg_") || name.starts_with("lattice_") {
            return false;
        }
        let rel = s.eval.h.intern(name);
        !s.eval.rules.iter().any(|r| r.clause.head.rel == rel) && !s.eval.view_names().iter().any(|v| v == name)
    }

    /// An answer read off the world as it stands, which says where that is the world as given and not evaluated yet.
    fn as_given(&self, mut told: Value) -> Value {
        if self.seen.is_none() && self.raised.is_none() {
            told["evaluated"] = json!(false);
        }
        told
    }

    /// The world evaluated, its session filled with every row and derivation where it was not yet.
    fn full(&mut self) {
        if let (false, Some(s), Some(h)) = (self.filled, self.seen.as_mut(), self.held.as_ref()) {
            h.fill(s);
        }
        self.filled = true;
    }

    /// A world a tick moved is from there on the session that reached it: a change, or a fork, begins at its tick and
    /// not at the texts it was made of.
    fn goes_on(&mut self) {
        let Some(s) = self.seen.as_mut() else { return };
        self.front = s.fork();
        (self.from_start, self.texts, self.name, self.raised) = (false, None, None, None);
        if let Some(k) = self.kept.take() {
            let _ = std::fs::remove_file(k);
        }
        self.version += 1;
    }

    /// The front took an addition: a world evaluated is evaluated again now, one not yet is left to be. What
    /// `full` says.
    fn added(&mut self) -> Result<Option<String>, String> {
        if self.seen.is_none() && self.raised.is_none() {
            self.version += 1;
            return Ok(None);
        }
        self.changed()
    }

    /// The front changed by a fact or rule out: the world evaluated again now. What `full` says.
    fn changed(&mut self) -> Result<Option<String>, String> {
        self.version += 1;
        let was = self.seen.take().is_some() | self.raised.take().is_some();
        self.before = self.held.take();
        let left = match self.taken() {
            Ok(true) => return Ok(None),
            Ok(false) => None,
            Err(why) => Some(format!("{WHOLE}: {why}")),
        };
        self.evaluated()?;
        self.whole = self.whole.take().map(|w| left.unwrap_or(w));
        Ok(if was { self.whole.clone() } else { None })
    }

    /// The change taken by the world held itself, where it is one of facts the world takes so (mesh/warm.rs): its
    /// session is filled by what next reads all of it. Why it left the change half taken, where it did.
    fn taken(&mut self) -> Result<bool, String> {
        let t = std::time::Instant::now();
        let s0 = rofl::engine::STEPS_DONE.load(std::sync::atomic::Ordering::Relaxed);
        let Some(mut held) = self.before.take_if(|h| h.warm()).and_then(Arc::into_inner) else { return Ok(false) };
        let Some([gone, come]) = rofl::mesh::warm::noted(&mut self.front.eval, held.told_who()) else {
            self.before = Some(Arc::new(held));
            return Ok(false);
        };
        let walls = rofl::mesh::warm::Walls { deadline: UNTIL.load(std::sync::atomic::Ordering::Relaxed), bytes: LIMIT_BYTES.load(std::sync::atomic::Ordering::Relaxed) };
        match held.change(gone, come, &walls) {
            Ok(()) => {}
            Err(rofl::mesh::warm::Not::Taken(moved)) => {
                (self.before, self.shaped) = (Some(Arc::new(held)), Some(moved));
                return Ok(false);
            }
            Err(rofl::mesh::warm::Not::Whole(why)) => return Err(why),
        }
        let mut s = self.front.fork_noted();
        s.eval.store.dirty = false;
        self.last["steps"] = json!(rofl::engine::STEPS_DONE.load(std::sync::atomic::Ordering::Relaxed) - s0);
        self.last["peakRows"] = json!(s.eval.store.fact_count());
        self.last["ms"] = json!(t.elapsed().as_millis() as u64);
        self.last["by"] = json!("delta");
        (self.seen, self.held, self.filled, self.whole) = (Some(s), Some(Arc::new(held)), false, None);
        self.version += 1;
        self.moved = Some(self.version);
        Ok(true)
    }

    /// The rows of the relations `sel` names, by relation and book, each as `rows` writes its arguments: read off the
    /// world held, the session filled only where that does not tell them.
    fn rows_of(&mut self, sel: &[(String, Option<String>)]) -> BTreeMap<(String, String), BTreeSet<String>> {
        let mut out: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (rel, book) in sel {
            let held = self.held.as_ref().filter(|_| !self.filled).zip(self.seen.as_mut()).and_then(|(held, s)| {
                let h = &mut s.eval.h;
                let sym = h.intern(rel);
                let by = held.rows_of(h, rel, book.as_deref())?;
                Some(by.into_iter().map(|(b, rows)| {
                    let bs = h.intern(&b);
                    (b, rows.iter().map(|args| rofl::seed::virtual_json(h, sym, bs, args)["args"].to_string()).collect::<Vec<_>>())
                }).collect::<Vec<_>>())
            });
            if let Some(by) = held {
                by.into_iter().filter(|(_, rows)| !rows.is_empty()).for_each(|(b, rows)| out.entry((rel.clone(), b)).or_default().extend(rows));
                continue;
            }
            let s = if self.only_given(rel, book.as_deref()) { self.seen.as_mut().unwrap() } else { self.now() };
            for f in facts_of_rel(s, rel, book.as_deref(), &[]) {
                out.entry((rel.clone(), f["persp"].as_str().unwrap_or("").to_string())).or_default().insert(f["args"].to_string());
            }
        }
        out
    }

    /// Whether the world held knows no relation `rel` and nothing concludes it: what is given of it is all there is.
    fn only_given(&mut self, rel: &str, book: Option<&str>) -> bool {
        self.held.as_ref().is_some_and(|h| h.warm() && !h.holds(rel, book)) && self.given_only(rel)
    }

    /// The rows gone and come of the relations `sel` names in the change the world held took itself, by relation and
    /// book, each as `rows` writes its arguments; None where one is not told so.
    fn moved_of(&mut self, sel: &[(String, Option<String>)]) -> Option<BTreeMap<(String, String), [Vec<Value>; 2]>> {
        let mut out = BTreeMap::new();
        for (rel, book) in sel {
            if self.only_given(rel, book.as_deref()) && !self.held.as_ref().is_some_and(|h| h.outside(rel)) {
                // (a run that took other rules on holds no news of a relation it does not name)
                if self.held.as_ref().is_some_and(|h| h.moves() == Some(true)) {
                    continue;
                }
                return None;
            }
            let (held, s) = (self.held.as_ref()?, self.seen.as_mut()?);
            let h = &mut s.eval.h;
            let sym = h.intern(rel);
            for (b, moved) in held.moved_of(h, rel, book.as_deref())? {
                let bs = h.intern(&b);
                out.insert((rel.clone(), b), moved.map(|rows| {
                    let mut said: Vec<Value> = rows.iter().map(|args| rofl::seed::virtual_json(h, sym, bs, args)["args"].take()).collect();
                    said.sort_by_cached_key(Value::to_string);
                    said
                }));
            }
        }
        Some(out)
    }

    /// What a change answers of how it was taken: `full`, and the pass that took it.
    fn told(&self, full: Option<String>) -> (Value, Value) {
        let pass = if full.is_none() && self.whole.is_none() { json!("set") } else { Value::Null };
        (json!(full), pass)
    }
}

/// What a session's watcher watches, and the rows of it as last told.
#[derive(Default)]
struct Watched {
    sel: Vec<(String, Option<String>)>,
    rows: BTreeMap<(String, String), BTreeSet<String>>,
    version: u64,
}

/// The facts of a relation, in one book or all, whose argument at each position is spelled so, as `rows` answers.
fn facts_of_rel(s: &mut Session, rel: &str, persp: Option<&str>, at: &[(usize, String)]) -> Vec<Value> {
    let e = &mut s.eval;
    let rel = e.h.intern(rel);
    let ids = match persp {
        Some(p) => {
            let p = e.h.intern(p);
            e.store.rel_persp(&e.h, rel, p)
        }
        None => e.store.rel_all(&e.h, rel),
    };
    let book = persp.map(|p| e.h.intern(p));
    let mut facts: Vec<Value> = ids
        .into_iter()
        .filter(|id| at.iter().all(|(k, v)| e.store.args(*id).get(*k).is_some_and(|a| e.h.canon(*a) == *v)))
        .map(|id| rofl::seed::fact_json(&e.h, &e.store, id))
        .collect();
    for (rel, b, args) in e.store.virtual_facts(&e.h, Some(rel)) {
        if book.is_none_or(|x| x == b) && at.iter().all(|(k, v)| args.get(*k).is_some_and(|t| e.h.canon(*t) == *v)) {
            facts.push(rofl::seed::virtual_json(&e.h, rel, b, &args));
        }
    }
    facts
}

/// The relation a question names.
fn name_of(q: &str) -> &str {
    q.split(['(', '[']).next().unwrap_or("").trim()
}

struct Server {
    sessions: HashMap<u64, World>,
    next: u64,
    /// a session's facts and cells by key, built on the first read by key and dropped by anything that may change a world
    keys: HashMap<u64, Keys>,
    watches: HashMap<u64, Watched>,
    /// a world `volumes` made: its files by place, for its edits
    volumes: HashMap<u64, Vec<String>>,
}

impl Server {
    fn world(&mut self, r: &Value) -> Result<&mut World, String> {
        let id = session_id(r)?;
        self.sessions.get_mut(&id).ok_or_else(|| format!("no such session: {id}"))
    }

    /// The session's world as mesh evaluated it.
    fn get(&mut self, r: &Value) -> Result<&mut Session, String> {
        self.world(r)?.settle()
    }

    /// The session's world as it stands, read as it is: not evaluated where it is not yet.
    fn now(&mut self, r: &Value) -> Result<&mut Session, String> {
        Ok(self.world(r)?.now())
    }

    fn keep(&mut self, w: World) -> u64 {
        let id = self.next;
        self.next += 1;
        self.sessions.insert(id, w);
        id
    }

    /// THE WALLS A SNAPSHOT DOES NOT CARRY (f_a_snapshot_carries_the_world_not_its_walls):
    /// a world saved under a row limit above the default comes back holed
    /// unless its opener gives the limit again.
    fn walls(r: &Value, s: &mut Session) -> Result<(), String> {
        if let Some(v) = r.get("space").filter(|v| !v.is_null()) {
            s.eval.space = v.as_i64().filter(|n| *n > 0).ok_or("`space` is a positive number of rows")?;
        }
        if let Some(v) = r.get("retainTicks").filter(|v| !v.is_null()) {
            s.eval.retain_ticks = Some(v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or("`retainTicks` is a number of ticks")?);
        }
        if let Some(v) = r.get("mode").filter(|v| !v.is_null()) {
            s.eval.mode = match v.as_str() {
                Some("rounds") => rofl::engine::Mode::Rounds,
                Some("strata") => rofl::engine::Mode::Strata,
                _ => return Err("`mode` is \"rounds\" or \"strata\"".into()),
            };
        }
        Ok(())
    }

    /// The name a world is kept under among the kept worlds, where the request gives one (`name`).
    fn name_of(r: &Value) -> Result<Option<String>, String> {
        match r.get("name").filter(|v| !v.is_null()) {
            None => Ok(None),
            Some(v) => v.as_str().filter(|n| !n.is_empty()).map(|n| Some(n.to_string())).ok_or_else(|| "`name` is the text a world is kept under".into()),
        }
    }

    fn handle(&mut self, r: &Value) -> Result<Value, String> {
        let op = str_of(r, "op", "`op` is required")?;
        if op != "close" && rofl::engine::MEMORY_FULL.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(format!("{op} refused: {}; closing a session frees what it holds", rofl::engine::memory_said()));
        }
        // what came back to the post since the last request is loaded before this one is answered
        if op != "close" && op != "inbox" {
            if let Ok(w) = self.world(r) {
                if w.post.is_some() && w.collect(None)? > 0 {
                    self.keys.clear();
                }
            }
        }
        if !matches!(op, "rows" | "fact" | "firings" | "cell" | "books" | "holding" | "ask" | "why" | "whynot" | "state" | "facts") {
            self.keys.clear();
        }
        match op {
            "watch" | "unwatch" => self.op_watch(op, r),
            "rows" => self.op_rows(r),
            "holding" => self.op_holding(r),
            "books" => self.op_books(r),
            "fact" | "firings" | "cell" => self.op_key(op, r),
            "open" => self.op_open(r),
            "fresh" | "spans" | "load" | "fork" | "keep" => self.op_world(op, r),
            "volumes" => self.op_volumes(r),
            "volumes_edit" => self.op_volumes_edit(r),
            _ => self.op_change(op, r),
        }
    }

    /// Worlds made, loaded, forked and kept: the operations that change which world a session is.
    fn op_world(&mut self, op: &str, r: &Value) -> Result<Value, String> {
        match op {
            // An empty world with the kernel's bootstrap tables and nothing
            // else — `new Rofl()`. With `load` beside it, a caller never needs
            // a seed, and therefore never needs the TypeScript kernel.
            "fresh" => {
                let budget = r.get("budget").and_then(|v| v.as_i64()).unwrap_or(DEFAULT_BUDGET);
                let mut s = Session::fresh(budget);
                Self::walls(r, &mut s)?;
                let facts = s.eval.store.fact_count();
                let w = World::told_all(s, Self::name_of(r)?);
                let id = self.keep(w);
                Ok(json!({ "session": id, "facts": facts, "dangling": 0 }))
            }
            "spans" => {
                let text = str_of(r, "text", "spans needs `text`")?;
                Ok(json!({ "spans": rofl::md::sentence_spans(text) }))
            }
            "load" => self.op_load(r),
            "fork" => {
                let w = self.world(r)?;
                let (f, from_start, texts) = (w.front.fork_noted(), w.from_start, w.texts.clone());
                let facts = f.eval.store.fact_count();
                let lent = w.held.as_ref().filter(|h| h.warm() && w.name.is_none() && w.seen.is_some()).map(Arc::downgrade).unwrap_or_default();
                let mut w = World::of(f, from_start);
                w.name = Self::name_of(r)?;
                w.texts = texts;
                w.unread();
                rofl::mesh::warm::note(&mut w.front.eval, w.name.is_none() && lent.strong_count() > 0);
                w.lent = lent;
                let id = self.keep(w);
                Ok(json!({ "session": id, "facts": facts }))
            }
            // Written to a path unless the caller insists. See the module note:
            // the whole state is exactly the thing a pipe should not carry.
            "keep" => {
                let p = str_of(r, "path", "keep needs `path`")?.to_string();
                if r.get("volume").and_then(|v| v.as_bool()) == Some(true) {
                    let bytes = self.get(r)?.keep_volume(&p).map_err(|e| format!("{p}: {e}"))?;
                    return Ok(json!({ "path": p, "bytes": bytes }));
                }
                let image = self.get(r)?.keep();
                std::fs::write(&p, &image).map_err(|e| format!("{p}: {e}"))?;
                Ok(json!({ "path": p, "bytes": image.len() }))
            }
            _ => Err(format!("unknown op: {op}")),
        }
    }

    /// The operations that assert, evaluate, retract, ask or close: the rest of the session's protocol.
    fn op_change(&mut self, op: &str, r: &Value) -> Result<Value, String> {
        match op {
            "assert" => {
                let text = str_of(r, "rofl", "assert needs `rofl`")?.to_string();
                let w = self.world(r)?;
                w.front.guard_permit(&text)?;
                let n = w.front.assert(&text)?;
                w.given(&text);
                let full = w.added()?;
                Ok(json!({ "added": n, "full": full }))
            }
            "inbox" => {
                let wait = r.get("waitMs").and_then(|v| v.as_u64()).map(std::time::Duration::from_millis);
                let w = self.world(r)?;
                let n = w.collect(wait)?;
                Ok(json!({ "loaded": n, "flying": w.flying() }))
            }
            "dispatch" => {
                let dir = str_of(r, "journal", "dispatch needs `journal`, the directory of its journal")?.to_string();
                let n = self.get(r)?.dispatch(std::path::Path::new(&dir))?;
                Ok(json!({ "loaded": n }))
            }
            "evaluate" => {
                let wait = r.get("wait").and_then(|v| v.as_bool()) != Some(false);
                let w = self.world(r)?;
                if !wait && w.post.is_none() {
                    w.post = Some(rofl::adapter::Post::default());
                }
                w.evaluated_or_raised()?;
                while wait && w.flying() > 0 && !past_limit() {
                    w.collect(Some(std::time::Duration::from_millis(50)))?;
                }
                if wait && w.flying() == 0 {
                    w.post = None;
                }
                let mut told = w.last.clone();
                told["flying"] = json!(w.flying());
                Ok(told)
            }
            "resume" => {
                let more = r.get("steps").and_then(|v| v.as_i64()).ok_or("resume needs `steps`")?;
                let w = self.world(r)?;
                let was_partial = w.seen.as_ref().is_some_and(|s| s.eval.store.partial_eval);
                w.front.eval.budget = w.front.eval.budget.saturating_add(more);
                w.seen = None;
                w.settle()?;
                let mut v = w.last.clone();
                v["resumed"] = json!(was_partial);
                Ok(v)
            }
            "retract" => {
                let q = str_of(r, "query", "retract needs `query`")?.to_string();
                let w = self.world(r)?;
                w.fact_out(&q)?;
                let full = w.changed()?;
                let (full, pass) = w.told(full);
                Ok(json!({ "full": full, "touched": 0, "pass": pass }))
            }
            "edit" => self.op_edit(r),
            "tick" => {
                let w = self.world(r)?;
                let t = w.settle()?.tick().map_err(|e| rofl::describe(&e))?;
                // (what is asked now is of the tick reached, which the session holds, not of the world it began as)
                w.held = None;
                w.goes_on();
                Ok(json!({ "advanced": t.advanced, "quiescent": t.quiescent, "partial": t.partial }))
            }
            "ask" => self.op_ask(r),
            "unpopulatable" => {
                let q = str_of(r, "query", "unpopulatable needs `query`")?.to_string();
                Ok(json!({ "unpopulatable": self.world(r)?.front.unpopulatable(&q)? }))
            }
            "why" => self.op_why(r),
            "whynot" => self.op_whynot(r),
            "excise" => self.op_excise(r),
            "state" => self.op_state(r),
            "facts" => {
                let s = self.now(r)?;
                Ok(json!({ "facts": s.eval.store.fact_count(), "tick": s.eval.store.tick }))
            }
            "close" => {
                let id = session_id(r)?;
                self.watches.remove(&id);
                self.volumes.remove(&id);
                match self.sessions.remove(&id) {
                    Some(_) => Ok(json!({ "closed": id })),
                    None => Err(format!("no such session: {id}")),
                }
            }
            _ => Err(format!("unknown op: {op}")),
        }
    }

    /// `edit`: the base facts `out` names and the rules it writes taken out, then the facts and rules of `rofl` in, or
    /// the text `was` swapped for `rofl`; the world then evaluated again.
    fn op_edit(&mut self, r: &Value) -> Result<Value, String> {
        let out = strings(r, "out")?.unwrap_or_default();
        let who = r.get("who").and_then(|v| v.as_str()).map(str::to_string);
        let text = r.get("rofl").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let w = self.world(r)?;
        if !text.is_empty() {
            w.front.guard_permit(&text)?;
        }
        let was = r.get("was").and_then(|v| v.as_str());
        if was.is_some() && !out.is_empty() {
            return Err("edit takes `was` or `out`, not both".into());
        }
        let n_out = if let Some(was) = was {
            // the facts `was` gives that `rofl` does not, and the rules it writes that `rofl` does not
            let s = &mut w.front;
            let (was_ids, was_rules, _) = s.facts_of(was)?;
            let (now_ids, now_rules, _) = s.facts_of(&text)?;
            let stays: HashSet<_> = now_ids.into_iter().collect();
            let keys: Vec<String> = was_ids.iter().filter(|f| !stays.contains(*f)).map(|f| s.eval.store.key(&s.eval.h, *f)).collect();
            let now: HashSet<&str> = now_rules.lines().collect();
            let rules: Vec<&str> = was_rules.lines().filter(|l| !l.trim().is_empty() && !now.contains(l)).collect();
            // a text the world was given, swapped for the new one where it stands
            let at = w.texts.as_ref().and_then(|t| t.texts.iter().position(|x| x == was));
            if !rules.is_empty() {
                w.rules_out(&rules.join("\n"))?;
            }
            let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
            w.facts_out(&keys[..keys.len() - usize::from(rofl::brk!("edit_last_kept" => !keys.is_empty(); false))])?;
            if let (Some(at), Some(t)) = (at, w.texts.as_mut()) {
                t.texts.remove(at);
            }
            keys.len() + rules.len()
        } else {
            // a rule is named by its text as written in the program; anything else in `out` is a base fact
            let s = &mut w.front;
            let (rules, queries): (Vec<&str>, Vec<&str>) = out.iter().map(String::as_str).partition(|q| s.is_rule_text(q));
            let rules = rules.join("\n");
            if !rules.is_empty() {
                s.rules_held(&rules)?;
            }
            // refused whole, nothing touched, where one names no base fact
            for q in &queries {
                if s.facts_of(&format!("{}.", q.trim().trim_end_matches('.')))?.0.is_empty() {
                    return Err(format!("no such base fact: {q} (a derived fact is taken out by `excise`)"));
                }
            }
            if !rules.is_empty() {
                w.rules_out(&rules)?;
            }
            w.facts_out(&queries[..queries.len() - usize::from(rofl::brk!("edit_last_kept" => !queries.is_empty(); false))])?;
            out.len()
        };
        let mut added = 0;
        if !text.is_empty() {
            let s = &mut w.front;
            added = if text.contains(":-") { s.load(&text, who.as_deref()).map_err(|d| d.join("; "))? } else { s.assert(&text)? };
            w.given(&text);
        }
        let full = w.changed()?;
        let partial = w.seen.as_ref().is_some_and(|s| s.eval.store.partial_eval);
        let (full, pass) = w.told(full);
        Ok(json!({ "out": n_out, "added": added, "touched": 0, "full": full, "pass": pass, "partial": partial }))
    }

    /// `watch` adds relations to what the session's watcher is told of, `unwatch` takes them out (all, without `rels`).
    fn op_watch(&mut self, op: &str, r: &Value) -> Result<Value, String> {
        let id = session_id(r)?;
        let given = match r.get("rels") {
            None | Some(Value::Null) if op == "unwatch" => None,
            Some(Value::Array(a)) => Some(
                a.iter()
                    .map(|x| {
                        let rel = str_of(x, "rel", "a watched relation needs `rel`")?.to_string();
                        let book = x.get("book").or_else(|| x.get("persp")).filter(|b| !b.is_null());
                        let book = book.map(|b| b.as_str().map(str::to_string).ok_or("`book` is a string")).transpose()?;
                        Ok((rel, book))
                    })
                    .collect::<Result<Vec<_>, &str>>()?,
            ),
            _ => return Err(format!("{op} needs `rels`, an array of {{\"rel\", \"book\"}}")),
        };
        let w = self.sessions.get_mut(&id).ok_or_else(|| format!("no such session: {id}"))?;
        let mut sel = self.watches.get(&id).map(|x| x.sel.clone()).unwrap_or_default();
        match (op, given) {
            ("watch", Some(g)) => sel.extend(g.into_iter().filter(|x| !sel.contains(x)).collect::<Vec<_>>()),
            (_, Some(g)) => sel.retain(|x| !g.contains(x)),
            (_, None) => sel.clear(),
        }
        sel.dedup();
        let (n, version) = (sel.len(), w.version);
        // (what the watcher was last told of the relations it goes on with is not read again)
        let was = self.watches.remove(&id).filter(|x| x.version == version);
        let (kept, new): (Vec<_>, Vec<_>) = sel.iter().cloned().partition(|x| was.as_ref().is_some_and(|o| o.sel.contains(x)));
        let mut rows = was.map(|o| o.rows).unwrap_or_default();
        rows.retain(|(rel, book), _| kept.iter().any(|(r, b)| r == rel && b.as_ref().is_none_or(|b| b == book)));
        rows.extend(w.rows_of(&new));
        self.watches.insert(id, Watched { sel, rows, version });
        Ok(json!({ "watching": n }))
    }

    /// What the session's watcher is told with this answer: the rows of its relations that came or went since the
    /// world was last told of, read off the world evaluated again.
    fn told(&mut self, r: &Value, v: &mut Value) {
        let Ok(id) = session_id(r) else { return };
        let (Some(w), Some(s)) = (self.watches.get_mut(&id), self.sessions.get_mut(&id)) else { return };
        if s.version == w.version {
            return;
        }
        let by = if s.whole.is_none() { "delta" } else { "whole" };
        // (what the world held moved by a change it took itself is told of it, the rows not read again)
        if s.moved == Some(s.version) && w.version + 2 == s.version {
            if let Some(changes) = s.moved_of(&w.sel) {
                w.version = s.version;
                let mut told = Vec::new();
                for (k, [gone, come]) in changes {
                    let rows = w.rows.entry(k.clone()).or_default();
                    gone.iter().for_each(|x| _ = rows.remove(&x.to_string()));
                    rows.extend(come.iter().map(Value::to_string));
                    let removed = rofl::brk!("watch_removals_dropped" => Vec::new(), "watch_rederived_removed" => rows.iter().map(|x| serde_json::from_str(x).unwrap_or(Value::Null)).collect(); gone);
                    if !come.is_empty() || !removed.is_empty() {
                        told.push(json!({ "rel": k.0, "book": k.1, "added": come, "removed": removed }));
                    }
                }
                if !told.is_empty() {
                    v["changes"] = json!(told);
                    v["changes_by"] = json!(by);
                }
                return;
            }
        }
        let now = s.rows_of(&w.sel);
        w.version = s.version;
        let empty = BTreeSet::new();
        let keys: BTreeSet<&(String, String)> = w.rows.keys().chain(now.keys()).collect();
        let parse = |x: &String| serde_json::from_str::<Value>(x).unwrap_or(Value::Null);
        let mut changes = Vec::new();
        for k in keys {
            let (b, a) = (w.rows.get(k).unwrap_or(&empty), now.get(k).unwrap_or(&empty));
            let added: Vec<Value> = a.difference(b).map(parse).collect();
            let removed: Vec<Value> = rofl::brk!("watch_removals_dropped" => Vec::new(),
                "watch_rederived_removed" => b.iter().map(parse).collect();
                b.difference(a).map(parse).collect());
            if !added.is_empty() || !removed.is_empty() {
                changes.push(json!({ "rel": k.0, "book": k.1, "added": added, "removed": removed }));
            }
        }
        w.rows = now;
        if !changes.is_empty() {
            v["changes"] = json!(changes);
            v["changes_by"] = json!(by);
        }
    }

    fn op_rows(&mut self, r: &Value) -> Result<Value, String> {
        let rel = str_of(r, "rel", "rows needs `rel`")?.to_string();
        let at: Vec<(usize, String)> = match r.get("at").and_then(|v| v.as_object()) {
            Some(m) => m.iter().map(|(k, v)| Ok((k.parse::<usize>().map_err(|_| "`at` is keyed by position")?, v.as_str().ok_or("`at` spells each argument")?.to_string()))).collect::<Result<_, String>>()?,
            None => Vec::new(),
        };
        let persp = r.get("persp").and_then(|v| v.as_str()).map(|p| p.to_string());
        let w = self.world(r)?;
        // (a relation the kept rows hold none of is read without filling the session)
        let raised = w.raised().and_then(|img| img.count(&rel, persp.as_deref()));
        if raised == Some(0) || !w.filled && w.held.as_ref().and_then(|h| h.count(&rel, persp.as_deref())) == Some(0) {
            return Ok(w.as_given(json!({ "facts": [] })));
        }
        let facts = facts_of_rel(w.now(), &rel, persp.as_deref(), &at);
        Ok(w.as_given(json!({ "facts": facts })))
    }

    fn op_holding(&mut self, r: &Value) -> Result<Value, String> {
        let limit = r.get("limit").and_then(|v| v.as_u64()).map_or(usize::MAX, |n| n as usize);
        let (atom, text) = match (r.get("atom").and_then(|v| v.as_str()), r.get("string").and_then(|v| v.as_str())) {
            (Some(a), _) => (true, a.to_string()),
            (None, Some(t)) => (false, t.to_string()),
            _ => return Err("holding needs `atom` or `string`".into()),
        };
        let id = session_id(r)?;
        let s = self.sessions.get_mut(&id).ok_or_else(|| format!("no such session: {id}"))?.now();
        let e = &mut s.eval;
        let sym = e.h.intern(&text);
        fn held(h: &rofl::term::Heap, t: rofl::term::Term, out: &mut Vec<(bool, u32)>) {
            rofl::walk::any(t, |t, todo| {
                match t.kind() {
                    rofl::term::TermK::Atom(x) => out.push((true, x)),
                    rofl::term::TermK::Str(x) => out.push((false, x)),
                    rofl::term::TermK::Func(i) => todo.extend(h.fargs(i)),
                    _ => {}
                }
                false
            });
        }
        let by = self.keys.entry(id).or_default().holding.get_or_insert_with(|| {
            let mut by: HashMap<(bool, u32), Vec<rofl::store::FactId>> = HashMap::new();
            let mut syms = Vec::new();
            for f in e.store.live_ids() {
                syms.clear();
                e.store.args(f).iter().for_each(|a| held(&e.h, *a, &mut syms));
                syms.sort_unstable();
                syms.dedup();
                for k in &syms {
                    by.entry(*k).or_default().push(f);
                }
            }
            by
        });
        let facts: Vec<Value> = by.get(&(atom, sym)).map_or(&[][..], |v| &v[..]).iter().take(limit).map(|f| rofl::seed::fact_json(&e.h, &e.store, *f)).collect();
        Ok(json!({ "facts": facts }))
    }

    fn op_books(&mut self, r: &Value) -> Result<Value, String> {
        let rel = str_of(r, "rel", "books needs `rel`")?;
        let s = self.now(r)?;
        let e = &mut s.eval;
        let rel = e.h.intern(rel);
        let mut books: Vec<String> = Vec::new();
        let virt: Vec<u32> = e.store.virtual_facts(&e.h, Some(rel)).into_iter().map(|x| x.1).collect();
        for b in e.store.rel_all(&e.h, rel).into_iter().map(|id| e.store.rec(id).persp).chain(virt) {
            let b = e.h.name(b).to_string();
            if !books.contains(&b) {
                books.push(b);
            }
        }
        Ok(json!({ "books": books }))
    }

    fn op_key(&mut self, op: &str, r: &Value) -> Result<Value, String> {
        let key = str_of(r, "key", "needs `key`")?.to_string();
        let id = session_id(r)?;
        let s = self.sessions.get_mut(&id).ok_or_else(|| format!("no such session: {id}"))?.now();
        let e = &mut s.eval;
        let keys = self.keys.entry(id).or_default();
        if op == "cell" {
            let cells = keys.cells.get_or_insert_with(|| e.store.cells_in_order(&e.h).into_iter().map(|(c, _)| { let mut k = String::new(); e.store.write_cell_key(&e.h, c, &mut k); (k, c) }).collect());
            return Ok(json!({ "cell": cells.get(&key).map(|c| rofl::seed::cell_json(&e.h, &e.store, *c, None)) }));
        }
        let (facts, rows) = keys.rels.entry(key[..key.find('[').unwrap_or(key.len())].to_string()).or_insert_with_key(|rel| {
            let rel = e.h.intern(rel);
            let facts = e.store.rel_all(&e.h, rel).into_iter().map(|f| (e.store.key(&e.h, f), f)).collect();
            let rows = e.store.virtual_facts(&e.h, Some(rel)).into_iter().map(|r| { let mut k = String::new(); rofl::store::write_fact_key(&e.h, r.0, r.1, &r.2, &mut k); (k, r) }).collect();
            (facts, rows)
        });
        let row = rows.get(&key).cloned();
        Ok(match op {
            "fact" => {
                let fact = facts.get(&key).map(|&f| {
                    let mut j = rofl::seed::fact_json(&e.h, &e.store, f);
                    if let Some(at) = e.lemma_mark(f) {
                        j["lemma"] = json!(at);
                    }
                    j
                });
                json!({ "fact": fact.or_else(|| row.map(|(r, b, args)| rofl::seed::virtual_json(&e.h, r, b, &args))) })
            }
            _ => json!({ "firings": match (facts.get(&key), row) {
                (Some(f), _) => rofl::seed::firings_json(&e.h, &e.store, *f),
                (None, Some((r, b, args))) if args.len() == 2 => e.store.virtual_firing(&e.h, r, b, args[0], args[1]).map(|(rule, tick, prems)| {
                    vec![json!({ "ruleId": e.h.name(rule), "tick": tick, "prems": prems.iter().map(|(t, k)| json!({ "t": t, "key": k })).collect::<Vec<_>>() })]
                }).unwrap_or_default(),
                _ => Vec::new(),
            } }),
        })
    }

    // A seed arrives by path: a 5.7M-fact snapshot has no business going
    // through a pipe and a JSON string escape when both ends can read a file.
    // What it opens is the world given: mesh evaluates it when it is first read.
    fn op_open(&mut self, r: &Value) -> Result<Value, String> {
        let budget = r.get("budget").and_then(|v| v.as_i64()).unwrap_or(DEFAULT_BUDGET);
        let path = |k: &str| r.get(k).and_then(|v| v.as_str());
        let mut s = match (path("keptPath"), path("volumePath"), path("seedPath")) {
            (Some(p), _, _) => Session::open_kept(&std::fs::read(p).map_err(|e| format!("{p}: {e}"))?, budget)?,
            (None, Some(p), _) => Session::open_volume(p, budget)?,
            (None, None, Some(p)) => Session::open(&std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?, budget)?,
            _ => return Err("open needs `keptPath`, `volumePath` or `seedPath`".into()),
        };
        Self::walls(r, &mut s)?;
        let facts = s.eval.store.fact_count();
        let dangling = s.dangling;
        let id = self.keep(World::of(s, false));
        Ok(json!({ "session": id, "facts": facts, "dangling": dangling }))
    }

    /// A corpus evaluated whole over the program of `session` (forked, so the program stays as it is): a new session,
    /// its files kept by place for `volumes_edit`.
    fn op_volumes(&mut self, r: &Value) -> Result<Value, String> {
        let text = match (r.get("path").and_then(|v| v.as_str()), r.get("rofl").and_then(|v| v.as_str())) {
            (Some(p), _) => std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?,
            (None, Some(t)) => t.to_string(),
            (None, None) => return Err("volumes needs `path` or `rofl`".into()),
        };
        let t = std::time::Instant::now();
        let cut = rofl::engine::volumes::cut(&[text.as_str()]);
        let files: Vec<String> = cut.files.into_iter().map(|(_, t)| t.into_text()).collect();
        let w = self.world(r)?;
        let (mut f, from_start) = (w.front.fork(), w.from_start);
        let mut all: Vec<&str> = vec![cut.core.as_str()];
        all.extend(cut.over.iter().map(String::as_str));
        all.extend(files.iter().map(String::as_str));
        f.load_all(&all, None).map_err(|d| d.1.join("\n"))?;
        let mut w = World::of(f, from_start);
        let facts = w.settle()?.eval.store.fact_count();
        let id = self.keep(w);
        let n = files.len();
        self.volumes.insert(id, files);
        Ok(json!({ "session": id, "files": n, "facts": facts, "ms": t.elapsed().as_millis() as u64 }))
    }

    /// Files of a world `volumes` made edited (`files`: `{at, rofl}`, `at` the file's place in the corpus): the facts
    /// each held and holds no more out, its new ones in, and the world evaluated again.
    fn op_volumes_edit(&mut self, r: &Value) -> Result<Value, String> {
        let id = session_id(r)?;
        let edits: Vec<(usize, String)> = match r.get("files").and_then(|v| v.as_array()) {
            Some(fs) => fs.iter().map(|f| {
                let at = f.get("at").and_then(|v| v.as_u64()).ok_or("a file edited needs `at`")?;
                let t = f.get("rofl").and_then(|v| v.as_str()).ok_or("a file edited needs `rofl`, its facts now")?;
                Ok((at as usize, t.to_string()))
            }).collect::<Result<_, String>>()?,
            None => return Err("volumes_edit needs `files`".into()),
        };
        let files = self.volumes.get(&id).ok_or_else(|| format!("session {id} is not a world by volumes"))?;
        if let Some((at, _)) = edits.iter().find(|(at, _)| *at >= files.len()) {
            return Err(format!("no file at {at}: a world by volumes takes edits of its files, not new files"));
        }
        let was: Vec<String> = edits.iter().map(|(at, _)| files[*at].clone()).collect();
        let t = std::time::Instant::now();
        let w = self.sessions.get_mut(&id).ok_or_else(|| format!("no such session: {id}"))?;
        let s = &mut w.front;
        let mut out = Vec::new();
        let mut stays = HashSet::new();
        let mut add = String::new();
        for ((_, text), was) in edits.iter().zip(&was) {
            out.extend(s.facts_of(was)?.0);
            stays.extend(s.facts_of(text)?.0);
            add.push_str(text);
            add.push('\n');
        }
        out.retain(|f| !stays.contains(f));
        let keys: Vec<String> = out.iter().map(|f| s.eval.store.key(&s.eval.h, *f)).collect();
        for k in &keys {
            w.fact_out(k)?;
        }
        w.front.load(&add, None).map_err(|d| d.join("\n"))?;
        w.given(&add);
        w.changed()?;
        let files = self.volumes.get_mut(&id).expect("a world by volumes");
        for (at, text) in edits.iter() {
            files[*at] = text.clone();
        }
        Ok(json!({ "session": id, "files": edits.iter().map(|e| e.0).collect::<Vec<_>>(), "ms": t.elapsed().as_millis() as u64 }))
    }

    // A refusal returns EVERY diagnostic and leaves the store as it
    // was. It is an `ok:false` answer rather than a transport error,
    // because a rejected program is a normal outcome of loading one.
    fn op_load(&mut self, r: &Value) -> Result<Value, String> {
        let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
        let who = r.get("who").and_then(|v| v.as_str()).map(|s| s.to_string());
        if let Some(paths) = r.get("paths").and_then(|v| v.as_array()) {
            let paths = paths.iter().map(|p| p.as_str().ok_or("`paths` is a list of file names")).collect::<Result<Vec<_>, _>>()?;
            let texts = paths.iter().map(|p| read(p)).collect::<Result<Vec<_>, _>>()?;
            let w = self.world(r)?;
            for t in &texts { w.front.guard_permit(t)?; }
            let loaded = w.front.load_all(&texts.iter().map(String::as_str).collect::<Vec<_>>(), who.as_deref());
            // (what loaded before a refused file stays, as when they load one by one)
            let kept = loaded.as_ref().map_or_else(|(i, _)| *i, |_| texts.len());
            for t in &texts[..kept] { w.given(t); }
            let full = if kept > 0 { w.added()? } else { None };
            let n = loaded.map_err(|(i, d)| format!("{}: {}", paths[i], d.join("\n")))?;
            return Ok(json!({ "admitted": n, "full": full }));
        }
        let text = match (r.get("path").and_then(|v| v.as_str()), r.get("rofl").and_then(|v| v.as_str())) {
            (Some(p), _) => read(p)?,
            (None, Some(t)) => t.to_string(),
            (None, None) => return Err("load needs `path`, `paths` or `rofl`".into()),
        };
        let w = self.world(r)?;
        w.front.guard_permit(&text)?;
        let n = w.front.load(&text, who.as_deref()).map_err(|d| d.join("\n"))?;
        w.given(&text);
        let full = w.added()?;
        Ok(json!({ "admitted": n, "full": full }))
    }

    fn op_ask(&mut self, r: &Value) -> Result<Value, String> {
        let q = str_of(r, "query", "ask needs `query`")?.to_string();
        let w = self.world(r)?;
        if let Some(Err(e)) = w.raised().map(|img| img.whole_for(&[&q])) {
            eprintln!("{e}; computed anew");
            w.raised = None;
        }
        if let Some(img) = w.raised() {
            let rels = img.rows_for(&[&q]);
            let told = rofl::mesh::ask::answer(&rels, img.coned, false, &q).map(|a| {
                let at = rofl::mesh::ask::places(&rels, &a, &q);
                (a, crate::place::Sources::of(&[], &[]).placed(at))
            });
            let told = match told {
                Some(t) => Some(t),
                None if w.given_only(&q) => w.front.ask_given(&q).ok().map(|a| {
                    let places = crate::place::Sources::of(&[], &[]).places(&mut w.front, &a);
                    (a, places)
                }),
                None => None,
            };
            if let Some((a, places)) = told {
                let keys = if r.get("keys").and_then(|v| v.as_bool()).unwrap_or(false) { json!(a.keys) } else { Value::Null };
                let partial = a.partial || w.last["partial"].as_bool().unwrap_or(false);
                let unpopulatable = w.front.unpopulatable(&q).unwrap_or(false);
                return Ok(json!({
                    "vars": a.vars, "rows": a.rows, "keys": keys, "unpopulatable": unpopulatable, "places": crate::place::json(&places),
                    "scanned": a.scanned, "probed": a.probed, "micros": a.micros, "partial": partial,
                    "shrugs": a.shrugs.iter().map(|(row, line)| json!({ "row": row, "line": line })).collect::<Vec<_>>(),
                }));
            }
        }
        w.evaluated()?;
        // (answered from the rows mesh kept, the session is not filled; else it is, and answers)
        let told = w.held.as_ref().and_then(|h| h.ask(&q));
        if told.is_none() && !w.given_only(&q) {
            w.full();
        }
        let s = w.seen.as_mut().unwrap();
        let (a, places) = match told {
            Some((_, a, at)) => {
                let places = crate::place::Sources::of(&[], &[]).placed(at);
                (a, places)
            }
            None => {
                let a = s.ask(&q)?;
                let places = crate::place::Sources::of(&[], &[]).places(s, &a);
                (a, places)
            }
        };
        let keys = if r.get("keys").and_then(|v| v.as_bool()).unwrap_or(false) { json!(a.keys) } else { Value::Null };
        let partial = a.partial || s.eval.store.partial_eval;
        let unpopulatable = w.front.unpopulatable(&q).unwrap_or(false);
        Ok(json!({
            "vars": a.vars, "rows": a.rows, "keys": keys, "unpopulatable": unpopulatable, "places": crate::place::json(&places),
            "scanned": a.scanned, "probed": a.probed, "micros": a.micros, "partial": partial,
            "short": a.short.as_ref().map(rofl::session::Short::said),
            "shrugs": a.shrugs.iter().map(|(row, line)| json!({ "row": row, "line": line })).collect::<Vec<_>>(),
        }))
    }

    // The explanation verbs, answering in the reference's own text
    // (rust/rofl/tests/explain.rs, scripts/whycheck.ts). A `why` of a
    // fact that does not hold is an error carrying that text, as the
    // reference's `ok: false` is; a `whynot` of one that holds is not.
    // Each is told as `rofl why` tells it: by mesh off what it derived, and
    // where mesh does not tell it, off the world it handed back.
    fn op_why(&mut self, r: &Value) -> Result<Value, String> {
        let q = str_of(r, "query", "why needs `query`")?.to_string();
        // absent or null is a plain `why`; anything but a boolean is
        // refused, as a whynot bound that is not an integer is
        let all = match r.get("all") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(b)) => *b,
            Some(v) => return Err(format!("why `all` takes true or false, not {v}")),
        };
        let w = self.world(r)?;
        w.afresh_where(name_of(&q), |h| !h.explains(&q))?;
        if let Some((s, h)) = w.prove(&q)? {
            let lit = s.why_lit(&q)?;
            if let Some(t) = s.why_by(h, &lit, &q, all) {
                return Ok(json!({ "text": t? }));
            }
        }
        let s = w.seen.as_mut().unwrap();
        let view = s.of_view(&q)?;
        if let Some(h) = w.held.as_ref().filter(|_| !view) {
            let lit = s.why_lit(&q)?;
            if let Some(t) = s.why_by(h, &lit, &q, all) {
                return Ok(json!({ "text": t? }));
            }
        }
        w.full();
        let s = w.seen.as_mut().unwrap();
        Ok(json!({ "text": if all { s.why_all(&q)? } else { s.why(&q)? } }))
    }

    fn op_whynot(&mut self, r: &Value) -> Result<Value, String> {
        let q = str_of(r, "query", "whynot needs `query`")?.to_string();
        // A bound below 1 counts as 1, as the reference's `Math.max`
        // makes it; one that is not an integer is refused rather than
        // replaced by the default. JSON has one number type, as JS
        // does: a whole number written `3.0` or `1e3` IS the integer
        // the reference reads, and one past i64 is as large a bound
        // as can be asked, so it saturates.
        let bound = |k: &str| -> Result<Option<i64>, String> {
            match r.get(k) {
                None | Some(Value::Null) => Ok(None),
                Some(v) => v
                    .as_i64()
                    .or_else(|| v.as_u64().map(|_| i64::MAX))
                    .or_else(|| v.as_f64().filter(|f| f.is_finite() && f.fract() == 0.0).map(|f| f as i64))
                    .map(Some)
                    .ok_or_else(|| format!("whynot `{k}` takes an integer, not {v}")),
            }
        };
        let all = match r.get("all") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(b)) => *b,
            Some(v) => return Err(format!("whynot `all` takes true or false, not {v}")),
        };
        let b = WhynotBounds { all, ..WhynotBounds::clamped(bound("depth")?, bound("nodes")?) };
        let w = self.world(r)?;
        w.afresh_where(name_of(&q), |h| !h.explains(&q))?;
        let s = w.seen.as_mut().unwrap();
        if let Some(v) = r.get("files") {
            let vols: Vec<(String, String)> = serde_json::from_value(v.clone()).map_err(|_| "whynot `files` takes [[prefix, file], ...]".to_string())?;
            let rows = s.whynot_files_over(w.held.as_deref(), &q, &b, &vols)?;
            return Ok(json!({ "files": rows.iter().map(|f| json!({ "file": f.file, "found": f.found, "stops": f.stops, "text": f.text })).collect::<Vec<_>>() }));
        }
        if let Some(e) = s.outside(&q) {
            return Err(e);
        }
        let view = s.of_view(&q)?;
        let walked = w.held.as_ref().filter(|_| !view).and_then(|h| h.whynot(s, &q, &b));
        let (holds, text) = match walked {
            Some(t) => t,
            None => {
                w.full();
                w.seen.as_mut().unwrap().whynot(&q, &b)?
            }
        };
        Ok(json!({ "holds": holds, "text": text }))
    }

    /// `excise`: the world evaluated again without the base fact, and what that took away and gave, by key.
    fn op_excise(&mut self, r: &Value) -> Result<Value, String> {
        let q = str_of(r, "query", "excise needs `query`")?.to_string();
        let w = self.world(r)?;
        let s = w.settle()?;
        s.excisable(&q)?;
        let hide = s.ledgers();
        let shown = |rel: &str| !hide.contains(rel);
        // what the kernel gives, it gives again
        let k: String = q.chars().filter(|c| !c.is_whitespace()).collect();
        if matches!(k.as_str(), "edb(shrug)" | "edb[main](shrug)" | "edb(unknown)" | "edb[main](unknown)") {
            return Ok(json!({ "removed": [], "added": [] }));
        }
        // as `rofl load --excise` has it: by mesh's delta where its witnesses say what goes, else the world again
        let ran = w.run(&["--keys".into(), "--excise".into(), q.clone()])?;
        let mut partial = false;
        let (removed, added) = match ran.excised.into_iter().find(|(l, _)| *l == q).and_then(|(_, d)| d) {
            Some((removed, added)) => {
                let of = |ks: Vec<String>| ks.into_iter().filter(|k| shown(k.split(['[', '(']).next().unwrap_or(""))).collect::<Vec<_>>();
                (of(removed), of(added))
            }
            None => {
                let before = ran.keys.ok_or("mesh kept no keys of the world")?;
                let mut without = World::of(w.front.fork(), w.from_start);
                // (a fact a tick staged is a rule's conclusion, not one the world was given)
                without.fact_out(&q).map_err(|e| e.strip_prefix("no such fact: ").map(|k| format!("{k} is not a base fact")).unwrap_or(e))?;
                let after = without.run(&["--keys".into()])?.keys.ok_or("mesh kept no keys of the world")?;
                partial = after.cut_at().or_else(|| before.cut_at()).is_some();
                (before.less(&after, shown), after.less(&before, shown))
            }
        };
        Ok(json!({ "removed": removed, "added": added, "partial": partial }))
    }

    fn op_state(&mut self, r: &Value) -> Result<Value, String> {
        let path = r.get("path").and_then(|v| v.as_str()).map(|s| s.to_string());
        let w = self.world(r)?;
        if w.held.as_ref().is_some_and(|h| h.aged()) {
            w.afresh_where("", |_| true)?;
        }
        let s = w.now();
        let cs = s.eval.canonical_state();
        let told = match path {
            Some(p) => {
                std::fs::write(&p, &cs).map_err(|e| format!("{p}: {e}"))?;
                json!({ "path": p, "bytes": cs.len() })
            }
            None => json!({ "bytes": cs.len(), "state": cs }),
        };
        Ok(w.as_given(told))
    }
}

/// A client that is killed while a request evaluates is not seen by the loop that reads its requests, and the evaluation
/// would go on for nobody: the process ends once whoever read its answers is gone.
#[cfg(unix)]
fn ends_with_its_reader() {
    let mut out = libc::pollfd { fd: 1, events: 0, revents: 0 };
    // SAFETY: one pollfd, owned by this frame.
    while unsafe { libc::poll(&mut out, 1, -1) } < 0 || out.revents == 0 {}
    std::process::exit(0)
}

/// While no request comes for a second, its worlds let go of what their changes took out, and what was freed is given
/// back to the system: a served world is asked in bursts and rests between them, and at rest it holds what it is made of.
#[cfg(unix)]
fn rests(asked: &std::io::BufReader<std::io::StdinLock>, srv: &mut Server) {
    let mut on = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd that outlives the call
    if asked.buffer().is_empty() && unsafe { libc::poll(&mut on, 1, 1000) } == 0 {
        srv.sessions.values_mut().filter_map(|w| Arc::get_mut(w.held.as_mut()?)).for_each(|h| h.renew());
        crate::give_back();
    }
}

/// `rofl serve FILE...` serves a world: the files loaded and evaluated as session 1 before the first request, which
/// another world's `rofl` adapter asks (src/adapter.rs `Served`).
pub fn main(files: Vec<String>) {
    // a refusal of mesh's ends the evaluation of one world, not the server: answered, and quiet on stderr
    let said = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if !p.payload().is::<rofl::mesh::Quit>() {
            said(p);
        }
    }));
    let mut srv = Server { sessions: HashMap::new(), next: 1, keys: HashMap::new(), watches: HashMap::new(), volumes: HashMap::new() };
    if !files.is_empty() {
        let mut text = String::new();
        for f in &files {
            text.push_str(&std::fs::read_to_string(f).unwrap_or_else(|e| { eprintln!("{f}: {e}"); std::process::exit(crate::load::FILE_REFUSED) }));
            text.push('\n');
        }
        let mut s = Session::fresh(DEFAULT_BUDGET);
        if let Err(d) = s.load(&text, None) {
            eprintln!("{}", d.join("\n"));
            std::process::exit(crate::load::FILE_REFUSED);
        }
        let mut w = World::told_all(s, None);
        w.given(&text);
        if let Err(e) = w.settle() {
            eprintln!("{e}");
            std::process::exit(crate::load::WORLD_REFUSED);
        }
        srv.keep(w);
    }
    #[cfg(unix)]
    std::thread::spawn(ends_with_its_reader);
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    let mut asked = std::io::BufReader::new(stdin.lock());
    loop {
        #[cfg(unix)]
        rests(&asked, &mut srv);
        let mut line = String::new();
        match asked.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                let _ = writeln!(out, "{}", json!({ "ok": false, "error": e.to_string() }));
                break;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        // The request id is echoed back on every answer INCLUDING an error, so
        // a client may pipeline without matching answers by arrival order. A
        // protocol whose errors lose their correlation deadlocks the client
        // that was waiting for them.
        let (id, res, req) = match serde_json::from_str::<Value>(&line) {
            Ok(r) => {
                let id = r.get("id").cloned().unwrap_or(Value::Null);
                let ms = r.get("limit").and_then(|l| l.get("ms")).and_then(Value::as_u64);
                rofl::mesh::CLOCK_MS.store(ms.unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
                UNTIL.store(ms.map_or(0, |ms| rofl::mesh::trace_start().elapsed().as_millis() as u64 + ms.max(1)), std::sync::atomic::Ordering::Relaxed);
                LIMIT_BYTES.store(r.get("limit").and_then(|l| l.get("bytes")).and_then(Value::as_u64).unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
                let res = srv.handle(&r);
                UNTIL.store(0, std::sync::atomic::Ordering::Relaxed);
                LIMIT_BYTES.store(0, std::sync::atomic::Ordering::Relaxed);
                (id, res, Some(r))
            }
            Err(e) => (Value::Null, Err(format!("bad json: {e}")), None),
        };
        let mut v = match res {
            Ok(mut v) => {
                v.as_object_mut().unwrap().insert("ok".into(), json!(true));
                if rofl::engine::MEMORY_STOPPED.swap(false, std::sync::atomic::Ordering::Relaxed) {
                    v["stopped"] = json!("heap");
                }
                if rofl::mesh::CLOCK_STOPPED.swap(false, std::sync::atomic::Ordering::Relaxed) {
                    v["stopped"] = json!("clock");
                }
                if rofl::mesh::NEST_STOPPED.swap(false, std::sync::atomic::Ordering::Relaxed) {
                    v["stopped"] = json!("nesting");
                }
                v
            }
            Err(e) => json!({ "ok": false, "error": e }),
        };
        v.as_object_mut().unwrap().insert("id".into(), id);
        if let Some(r) = req {
            srv.told(&r, &mut v);
        }
        let _ = writeln!(out, "{v}");
        let _ = out.flush();
    }
}

