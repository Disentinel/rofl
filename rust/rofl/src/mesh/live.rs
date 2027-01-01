//! A WORLD KEPT LIVE (`rofl mesh --live`): the workers stay after the fixpoint, each change of the base facts given
//! to them is evaluated by delta (eval::epoch_pass), and between changes the world is read from the sets they hand
//! over. Requests come one JSON line each on stdin, answers one line each on stdout:
//!   {"op":"edit","path":F,"rofl":TEXT}  file F now reads TEXT: what it gives and takes is a change -> {"ok",out,added,ms,steps}
//!   {"op":"rows","rel":"name[book]"}    every row the relation holds, each as `rofl load` prints it
//!   {"op":"ask","q":L}                  one literal answered as `rofl ask --json` answers it
//!   {"op":"census"}                     each relation's count and hash, as `rofl mesh` prints them
//!   {"op":"steps"}                      the steps every worker fired since the world began, and the rows they read
//!   {"op":"rules","top":N,"relations":M}  the N rules whose joins read the most rows, and the M (N) relations that gained the most facts,
//!                                       since the last time asked -> {"ok",rules:[[text,rows]],relations:[[name,facts,held]],read:[[name,rows]]}
//!   {"op":"sync"}                       every file whose text on disk moved, taken as an edit -> {"ok",edited,ms}
//!   {"op":"files","files":[..],"socket":S}  the world's files now: those come and gone a change, found at S too
//!   {"op":"close"}                      the world ends once it is done with what came before, its memory given back -> {"ok",pid}
//! Beside its socket S a second one, `S.at`, is there from the start of the process and is answered at any moment, by a
//! thread of its own: a line sent there gets what the world is at, and `down` ends it wherever it is (`rofl down`).

use super::eval::any;
use super::plan::Program;
use super::store::{Set, Shard};
use super::files::{self, stamp, text_hash, Files, Part, Stamp, EDB};
use super::{delta, val, world};
use crate::phase::{enter, Phase};
use std::collections::VecDeque;
use std::io::BufRead as _;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};

/// The sockets this world answers on: the one it began on, and one more for each set of files it was moved to.
#[cfg_attr(not(unix), allow(dead_code))]
static SOCKETS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// What the world is at, and since when.
static AT: Mutex<Option<(String, std::time::Instant)>> = Mutex::new(None);
/// The layer of rules its evaluation is in and the round of it, from 1; 0 where none is under way.
static LAYER: AtomicU64 = AtomicU64::new(0);
static ROUND: AtomicU64 = AtomicU64::new(0);

const IDLE: &str = "idle";

fn at(what: String) {
    LAYER.store(0, Relaxed);
    *AT.lock().unwrap() = Some((what, std::time::Instant::now()));
}

/// Worker 0 begins round `round` of layer `layer`.
pub fn round(layer: u64, round: u64) {
    ROUND.store(round + 1, Relaxed);
    LAYER.store(layer + 1, Relaxed);
}

/// What a file is called where it is told: its name alone.
fn called(f: &str) -> &str {
    f.rsplit('/').next().unwrap_or(f)
}

/// The world to answer at `sock` is on its way, and is found at `sock.at` from now on.
#[cfg(unix)]
pub fn found_at(sock: &str) {
    use std::io::{BufRead, Write};
    at("being raised".into());
    let p = format!("{sock}.at");
    let _ = std::fs::remove_file(&p);
    let l = match std::os::unix::net::UnixListener::bind(&p) {
        Ok(l) => l,
        Err(e) => return eprintln!("live: {p}: {e}; `rofl down` finds this world only between two questions"),
    };
    SOCKETS.lock().unwrap().extend([sock.to_string(), p]);
    std::thread::spawn(move || {
        for mut c in l.incoming().flatten() {
            // (nobody holds this thread by a line not sent)
            let _ = c.set_read_timeout(Some(std::time::Duration::from_secs(2)));
            let mut line = String::new();
            let Ok(r) = c.try_clone() else { continue };
            if std::io::BufReader::new(r).read_line(&mut line).is_err() {
                continue;
            }
            let (what, secs) = AT.lock().unwrap().as_ref().map(|(w, t)| (w.clone(), t.elapsed().as_secs_f64())).unwrap_or_default();
            let layer = LAYER.load(Relaxed);
            let place = if layer > 0 { format!(" (layer {layer}, round {})", ROUND.load(Relaxed)) } else { String::new() };
            let at = format!("{what} for {secs:.0} s{place}");
            let (resident, heap) = crate::phase::now();
            let down = line.trim() == "down";
            if down {
                gone();
                eprintln!("live: ended by `rofl down` while {at}");
            }
            let _ = writeln!(c, "{}", serde_json::json!({ "pid": std::process::id(), "at": at, "held": crate::phase::held(resident, heap) }));
            if down {
                std::process::exit(0);
            }
        }
    });
}

/// The world is found no more.
#[cfg(unix)]
fn gone() {
    for s in std::mem::take(&mut *SOCKETS.lock().unwrap()) {
        let _ = std::fs::remove_file(s);
    }
}

/// What a change takes out and gives, this worker's share: (relation, rows).
pub type Change = [Vec<(usize, Vec<u64>)>; 2];

type Facts = Vec<(String, usize, Vec<u64>)>;

/// Each file read alone: an edit is read in proportion to its file, and a fact it drops goes only where no other file
/// states it.
pub struct Vols {
    by_file: Vec<Vol>,
    /// How many facts they stated when they were read.
    held: usize,
    of: Option<Told>,
}

/// What the files state where they were not read alone: those taken from the kept world unread state it there.
struct Told {
    files: Files,
    /// The facts `files` numbers of the others, and what shapes the program.
    facts: Facts,
    kept: Option<Arc<super::files::Kept>>,
}

impl Told {
    fn new(mut files: Files, all: &Facts, kept: Option<Arc<super::files::Kept>>) -> Told {
        let shapes = |n: &str| super::shapes(n) && n != EDB;
        let at = super::files::by_key(all);
        let mut rows: Vec<Vec<u64>> = vec![Vec::new(); files.keys.len()];
        for f in &mut files.of {
            if f.kept.is_some() && kept.is_some() {
                f.rows.clear();
            }
            for (k, runs) in f.rows.iter_mut().filter(|x| !shapes(&files.keys[x.0].0)) {
                let (n, a) = &files.keys[*k];
                for r in runs {
                    let from = rows[*k].len();
                    rows[*k].extend_from_slice(at.get(&(n.as_str(), *a)).map_or(&[], |rows| &rows[r.clone()]));
                    *r = from..rows[*k].len();
                }
            }
        }
        let own = files.keys.iter().zip(rows).filter(|x| !x.1.is_empty()).map(|((n, a), rows)| (n.clone(), *a, rows));
        let facts = all.iter().filter(|f| shapes(&f.0)).cloned().chain(own).collect();
        Told { files, facts, kept }
    }

    /// The facts file `i` states.
    fn parts(&self, i: usize) -> Vec<Part<'_>> {
        let f = &self.files.of[i];
        let mut all = match (&self.kept, f.kept) {
            (Some(k), Some(i)) => k.of[i].rows.iter().map(|(n, a, rows)| (n.as_str(), *a, *rows)).collect(),
            _ => self.files.parts(i, &self.facts),
        };
        all.push((EDB, 1, &f.edb));
        all
    }
}

enum Vol {
    /// Its facts, and what it says besides them.
    Read(Facts, String),
    /// What the world was read with states of it (`Files::of`), its relations given among them.
    Stated(usize),
}

/// How many facts.
fn count(rs: &Facts) -> usize {
    rs.iter().map(|(_, a, r)| r.len().checked_div(*a).unwrap_or(1)).sum()
}

fn key(n: &str, a: usize, row: &[u64]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    (n, a, row).hash(&mut h);
    h.finish()
}

fn rows(fs: &Facts) -> impl Iterator<Item = Part<'_>> {
    rows_of(parts(fs))
}

fn parts(fs: &Facts) -> Vec<Part<'_>> {
    fs.iter().map(|(n, a, rows)| (n.as_str(), *a, rows.as_slice())).collect()
}

/// Each row of the parts, alone.
fn rows_of(parts: Vec<Part>) -> impl Iterator<Item = Part> {
    parts.into_iter().flat_map(|(n, a, rows)| {
        let one = (a == 0).then_some(&rows[..0]);
        one.into_iter().chain(rows.chunks(a.max(1)).filter(move |_| a > 0)).map(move |r| (n, a, r))
    })
}

/// What the facts of one file `now` state more often than `was` did, and less: each fact as often as it moved. A
/// relation's rows are compared from both ends first, so a file edited in one place costs the place.
fn moved(was: Vec<Part>, now: Vec<Part>) -> Vec<(String, usize, Vec<u64>, i64)> {
    let mut rels: std::collections::BTreeMap<(&str, usize), [Vec<&[u64]>; 2]> = Default::default();
    for (k, fs) in [was, now].into_iter().enumerate() {
        for (n, a, rows) in fs {
            rels.entry((n, a)).or_default()[k].push(rows);
        }
    }
    let mut out = Vec::new();
    for ((n, a), [w, x]) in rels {
        if a == 0 {
            if w.len() != x.len() {
                out.push((n.to_string(), 0, Vec::new(), x.len() as i64 - w.len() as i64));
            }
            continue;
        }
        let (w, x) = (whole(&w), whole(&x));
        let least = w.len().min(x.len()) / a;
        let head = (0..least).position(|i| w[i * a..(i + 1) * a] != x[i * a..(i + 1) * a]).unwrap_or(least);
        let tail = (0..least - head).position(|i| w[w.len() - (i + 1) * a..w.len() - i * a] != x[x.len() - (i + 1) * a..x.len() - i * a]).unwrap_or(least - head);
        let mut by: crate::mesh::HashMap<&[u64], i64> = Default::default();
        for (rows, d) in [(&w, -1), (&x, 1)] {
            for r in rows[head * a..rows.len() - tail * a].chunks(a) {
                *by.entry(r).or_default() += d;
            }
        }
        out.extend(by.into_iter().filter(|m| m.1 != 0).map(|(r, d)| (n.to_string(), a, r.to_vec(), d)));
    }
    out
}

/// The rows of a relation given in parts, in one piece.
fn whole<'a>(parts: &[&'a [u64]]) -> std::borrow::Cow<'a, [u64]> {
    match parts {
        [one] => (*one).into(),
        _ => parts.concat().into(),
    }
}

/// A row more in a relation of `to`.
fn put(to: &mut Facts, n: &str, a: usize, r: &[u64]) {
    match to.iter_mut().find(|l| l.0 == n && l.1 == a) {
        Some(l) => l.2.extend_from_slice(r),
        None => to.push((n.to_string(), a, r.to_vec())),
    }
}

/// A file read alone: its facts, and what besides facts it says (rules, trees, lattices), which an edit must leave.
fn alone(f: &str) -> Result<(Facts, String), String> {
    let mut w = world::load(&[f.to_string()], &[], None)?;
    w.facts.iter_mut().for_each(|x| x.2.shrink_to_fit());
    let says = format!("{:?}{:?}{:?}{:?}{}{}", w.rules.iter().map(|r| &r.text).collect::<Vec<_>>(), w.trees, w.lattices, w.widens, w.doms.len(), w.wfs.is_some());
    Ok((w.facts, says))
}

/// `alone`, of a file of facts alone what it states itself, without what the kernel says beside it.
fn itself(f: &str) -> Result<(Facts, String), String> {
    let mut w = world::load(&[f.to_string()], &[], None)?;
    let Some(of) = w.files.take().filter(|x| x.of.len() == 1 && x.of[0].plain) else { return alone(f) };
    let mut facts: Facts = of.parts(0, &w.facts).into_iter().filter(|p| p.0 != EDB).map(|(n, a, r)| (n.to_string(), a, r.to_vec())).collect();
    facts.push((EDB.to_string(), 1, of.of[0].edb.clone()));
    Ok((facts, FACTS_ALONE.to_string()))
}

/// What a file of facts alone says besides its facts (`alone`): nothing.
const FACTS_ALONE: &str = "[][][][]0false";

/// Whether the file at `f` is one of facts alone, which a live world takes by delta: a `.rofl` file or a volume with no rule,
/// tree, lattice or declaration of its own (a source a scanner reads is no such file).
pub fn facts_alone(f: &str) -> bool {
    crate::rofl_parse::is_world_text(std::path::Path::new(f)) && alone(f).is_ok_and(|(_, says)| says == FACTS_ALONE)
}

/// The files a world's command line names: each file, and each library's (`@NAME`) files.
fn world_files(args: &[String]) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    for a in args {
        match a.strip_prefix('@') {
            Some(l) => files.extend(crate::md::libraries(&[l.to_string()]).map_err(|e| e.to_string())?.into_iter().map(|f| f.to_string_lossy().into_owned())),
            None => files.push(a.clone()),
        }
    }
    Ok(files)
}

impl Vols {
    /// Every file read alone.
    pub fn read(files: &[String]) -> Result<Vols, String> {
        let by_file = files.iter().map(|f| alone(f).map(|(fs, says)| Vol::Read(fs, says))).collect::<Result<Vec<_>, _>>()?;
        Ok(Vols { by_file, held: 0, of: None })
    }

    /// The facts file `i` states.
    fn parts(&self, i: usize) -> Vec<Part<'_>> {
        match &self.by_file[i] {
            Vol::Read(fs, _) => parts(fs),
            Vol::Stated(k) => self.of.as_ref().expect("a file stated is one of the world's").parts(*k),
        }
    }

    /// How many times the files state each of `these`, by its key: they are looked for in all of them, for an edit names
    /// few, and to hold a count of each of the tens of millions would be the largest table of a live world.
    fn stating<'a>(&self, these: impl Iterator<Item = Part<'a>>) -> crate::mesh::HashMap<u64, i64> {
        let mut by: crate::mesh::HashMap<(&str, usize), crate::mesh::HashSet<&[u64]>> = Default::default();
        these.for_each(|(n, a, r)| _ = by.entry((n, a)).or_default().insert(r));
        let found = super::image::threads(self.by_file.len(), |i| {
            let mut found = Vec::new();
            for (n, a, rows) in self.parts(i) {
                if let Some(these) = by.get(&(n, a)) {
                    found.extend(rows_of(vec![(n, a, rows)]).filter(|x| these.contains(x.2)).map(|(n, a, r)| key(n, a, r)));
                }
            }
            found
        });
        let mut count: crate::mesh::HashMap<u64, i64> = Default::default();
        found.into_iter().flatten().for_each(|k| *count.entry(k).or_default() += 1);
        count
    }

    /// Whether file `i` says facts alone.
    fn plain(&self, i: usize) -> bool {
        match &self.by_file[i] {
            Vol::Read(_, says) => says == FACTS_ALONE,
            Vol::Stated(k) => self.of.as_ref().is_some_and(|w| w.files.of[*k].plain),
        }
    }

    /// What of file `i` a text of it read alone is held against: its facts and what it says besides them, a file of
    /// rules read alone now as it was. `at` its place, for a text of its own kind.
    fn was(&mut self, i: usize, at: &std::path::Path) -> Result<(Vec<Part<'_>>, String), String> {
        if let Vol::Stated(k) = self.by_file[i] {
            let text = self.of.as_ref().and_then(|w| w.files.of[k].text.clone());
            if let Some(t) = text {
                std::fs::write(at, t.as_bytes()).map_err(|e| e.to_string())?;
                let (fs, says) = alone(&at.to_string_lossy())?;
                self.by_file[i] = Vol::Read(fs, says);
            }
        }
        let says = match &self.by_file[i] {
            Vol::Read(_, says) => says.clone(),
            Vol::Stated(_) => FACTS_ALONE.to_string(),
        };
        Ok((self.parts(i), says))
    }

    /// Whether the files read alone state together what the world's base facts are.
    fn holds(&mut self, base: &Facts) -> bool {
        let mut left: crate::mesh::HashSet<u64> = (0..self.by_file.len()).flat_map(|i| rows_of(self.parts(i))).map(|(n, a, r)| key(n, a, r)).collect();
        self.held = left.len();
        // (a fact the base holds twice is one)
        let mut seen: crate::mesh::HashSet<u64> = Default::default();
        rows(base).map(|(n, a, r)| key(n, a, r)).all(|k| left.remove(&k) && seen.insert(k) || seen.contains(&k)) && left.is_empty()
    }
}

/// The volumes, read beside the first evaluation.
pub enum Reading {
    Now(std::thread::JoinHandle<Result<Vols, String>>),
    Done(Vols),
    No(String),
}

pub struct Resident {
    pub inbox: Vec<Mutex<VecDeque<Change>>>,
    pub acts: Mutex<Vec<timely::scheduling::SyncActivator>>,
    done: Mutex<u64>,
    cv: Condvar,
    workers: usize,
    /// What each worker holds unknown after the change it is done with.
    pub unknown: Mutex<Vec<(usize, Vec<u64>)>>,
    /// The holes of the rules that left out what its last layer concluded, which no worker says as rows.
    pub late: Mutex<Vec<super::eval::Late>>,
}

impl Resident {
    pub fn new(workers: usize) -> Arc<Resident> {
        Arc::new(Resident { inbox: (0..workers).map(|_| Mutex::default()).collect(), acts: Mutex::default(), done: Mutex::new(0), cv: Condvar::new(), workers, unknown: Mutex::default(), late: Mutex::default() })
    }

    /// A worker is done with a change (or the first evaluation) and handed its sets over.
    pub fn done(&self) {
        *self.done.lock().unwrap() += 1;
        self.cv.notify_all();
    }

    /// Until every worker is done with `n` evaluations, the first counted.
    pub fn wait(&self, n: u64) {
        let mut d = self.done.lock().unwrap();
        while *d < n * self.workers as u64 {
            d = self.cv.wait(d).unwrap();
        }
    }

    fn give(&self, by_worker: Vec<Change>) {
        for (w, c) in by_worker.into_iter().enumerate() {
            self.inbox[w].lock().unwrap().push_back(c);
        }
        for a in self.acts.lock().unwrap().iter() {
            let _ = a.activate();
        }
    }
}

/// The world the requests change: its files, each file's text where an edit replaced it, and its base facts now.
pub struct Live {
    pub res: Arc<Resident>,
    pub prog: Arc<Program>,
    pub sets: Arc<Mutex<Vec<Vec<Set>>>>,
    pub shards: super::eval::Shards,
    pub files: Vec<String>,
    /// where each file is read from now: itself, or the text an edit gave it
    pub paths: Vec<String>,
    pub retract: Vec<String>,
    pub rules: Vec<String>,
    pub base: Arc<Facts>,
    pub evals: u64,
    /// How many of them it had taken when it last looked at what they took out.
    pub renewed: u64,
    pub vols: Reading,
    /// how often the files were read alone again
    pub again: u8,
    /// a hash of the text each file holds in the world
    pub texts: Vec<u64>,
    /// each file's length and change time when its text was last found to be the one the world holds: a file whose
    /// stamp is the same is not read again
    pub seen: Vec<Option<Stamp>>,
    /// an edit the world could not take: it no longer follows its files
    pub broken: bool,
    /// when the change asked for now is to stop, in milliseconds since the run began; 0, never
    pub until: u64,
    /// the rules as a session reads them, no fact in its store: what a relation answered on demand is unfolded by
    pub session: Option<crate::session::Session>,
    pub shrugs: Shrugs,
    /// Its rules read the cells of its aggregates as facts: each change is followed by what it moved of them.
    pub cells: Option<super::why::Cells>,
}

/// What the shrugs are written from beside the rows (`shrug::rows`).
pub struct Shrugs {
    pub rules: Vec<super::plan::RRule>,
    pub undefined: crate::mesh::HashSet<(String, u64)>,
    pub stated: crate::mesh::HashSet<(String, u64)>,
}

/// The steps every worker fired so far, and since `s0`: what a change cost, in the units of `rofl load`'s cost.
fn steps_now() -> i64 {
    crate::engine::STEPS_DONE.load(std::sync::atomic::Ordering::Relaxed)
}

fn steps_since(s0: i64) -> i64 {
    steps_now() - s0
}

/// The rows the joins of every worker read so far.
fn reads_now() -> i64 {
    crate::engine::READS_DONE.load(std::sync::atomic::Ordering::Relaxed)
}

/// The stamp and the text of each file as the world is about to read them: a file edited while it is evaluated is then
/// one whose text is not the one it holds.
pub fn as_read(files: &[String]) -> (Vec<Option<Stamp>>, Vec<u64>) {
    files.iter().map(|f| (stamp(f.as_ref()), std::fs::read(f).map(|t| text_hash(&t)).unwrap_or(0))).unzip()
}

/// The files read alone, on a thread of their own.
pub fn reading(files: Vec<String>) -> Reading {
    Reading::Now(std::thread::spawn(move || Vols::read(&files)))
}

/// What the files of a world state as it was read with them, in the order of `files`; read alone where one of them is not
/// among those it was read from.
pub fn stated(mut of: Files, files: &[String], facts: &Facts, kept: Option<Arc<super::files::Kept>>) -> Reading {
    // (a world written as Markdown reads others, which no file of the command line names)
    if files.iter().any(|f| f.ends_with(".md")) {
        return reading(files.to_vec());
    }
    let mut by: std::collections::HashMap<String, files::Stated> = of.of.drain(..).map(|f| (f.path.clone(), f)).collect();
    of.of = files.iter().filter_map(|f| by.remove(f)).collect();
    if of.of.len() < files.len() {
        return reading(files.to_vec());
    }
    let (by_file, held) = ((0..of.of.len()).map(Vol::Stated).collect(), count(facts));
    Reading::Done(Vols { by_file, held, of: Some(Told::new(of, facts, kept)) })
}

impl Live {
    /// Requests on stdin, or with `socket` on a Unix socket, one connection after another, until none comes for
    /// `idle` seconds; an edit the world cannot take ends it, since it no longer follows its files.
    pub fn serve(mut self, socket: Option<&str>, idle: u64) {
        // (`--door` was for the raise: an edit that has a file refused is answered so, and asked no more)
        for flag in [&world::DOOR, &world::REFUSED] {
            flag.store(false, std::sync::atomic::Ordering::Relaxed);
        }
        let mut temps: Vec<std::path::PathBuf> = Vec::new();
        match socket {
            None => {
                for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                    self.session(line.as_bytes(), std::io::stdout(), &mut temps);
                    if self.broken {
                        break;
                    }
                    self.renew();
                }
            }
            #[cfg(unix)]
            Some(p) => self.listen(p, idle, &mut temps),
            #[cfg(not(unix))]
            Some(_) => {
                super::quit(2, "live: a socket is a Unix one".into());
            }
        }
        for t in temps {
            let _ = std::fs::remove_file(t);
        }
    }

    /// What the changes took out let go, nobody waiting for an answer.
    fn renew(&mut self) {
        let mut sets = self.sets.lock().unwrap();
        // (what the cells are is told by the places of the rows: read whole again after it)
        if self.evals == self.renewed || self.broken || self.cells.is_some() && !super::resume::worn(&sets) {
            return;
        }
        self.renewed = self.evals;
        at("letting go of what was taken out".into());
        let t0 = std::time::Instant::now();
        if super::resume::renew(&mut sets, &self.shards) && super::eval::trace() {
            eprintln!("live: its sets made anew in {:.3} s", t0.elapsed().as_secs_f64());
        }
        // (what the change worked with is free too)
        if let Some(f) = crate::engine::GIVE_BACK.get() {
            f();
        }
        at(IDLE.into());
    }

    #[cfg(unix)]
    fn listen(&mut self, p: &str, idle: u64, temps: &mut Vec<std::path::PathBuf>) {
        let _ = std::fs::remove_file(p);
        let l = match std::os::unix::net::UnixListener::bind(p) {
            Ok(l) => l,
            Err(e) => {
                super::quit(2, format!("live: {p}: {e}"));
            }
        };
        let _ = l.set_nonblocking(true);
        let mut last = std::time::Instant::now();
        at(IDLE.into());
        let mut told = false;
        while !self.broken && last.elapsed().as_secs() < idle {
            match l.accept() {
                Ok((c, _)) => {
                    let _ = c.set_nonblocking(false);
                    // (what raising it took is told with the first edit it is asked for, each one after by itself)
                    if std::mem::replace(&mut told, true) {
                        crate::phase::begin(Phase::Open);
                    }
                    if let Ok(r) = c.try_clone() {
                        self.session(std::io::BufReader::new(r), c, temps);
                    }
                    self.renew();
                    last = std::time::Instant::now();
                    at(IDLE.into());
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        gone();
    }

    fn session(&mut self, input: impl std::io::BufRead, mut out: impl std::io::Write, temps: &mut Vec<std::path::PathBuf>) {
        for line in input.lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let r: serde_json::Value = match serde_json::from_str(&line) {
                Ok(r) => r,
                Err(e) => {
                    let _ = writeln!(out, "{}", serde_json::json!({ "ok": false, "error": e.to_string() }));
                    continue;
                }
            };
            // (`ms`: the time whoever asks still has; a change past it is stopped, and the world with it)
            self.until = r["ms"].as_u64().map_or(0, |ms| super::eval::elapsed_ms() + ms.max(1));
            at(match (r["op"].as_str(), r["q"].as_str()) {
                (Some("ask"), Some(q)) => format!("answering {q}"),
                (Some("sync"), _) => "looking for edited files".into(),
                (Some("files"), _) => "taking the files come and gone".into(),
                (op, _) => format!("answering `{}`", op.unwrap_or("?")),
            });
            let answer = match r["op"].as_str() {
                Some("edit") => self.edit(r["path"].as_str().unwrap_or(""), r["rofl"].as_str().unwrap_or(""), temps),
                Some("sync") => self.sync(temps),
                Some("files") => {
                    let args: Vec<String> = r["files"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
                    self.refile(&args, r["socket"].as_str())
                }
                Some("rows") => serde_json::json!({ "ok": true, "rows": self.rows(r["rel"].as_str().unwrap_or("")) }),
                Some("census") => serde_json::json!({ "ok": true, "census": self.census() }),
                Some("steps") => serde_json::json!({ "ok": true, "steps": steps_now(), "reads": reads_now() }),
                Some("rules") => {
                    let by = std::mem::take(&mut *super::eval::RULE_READS.lock().unwrap());
                    let mut top: Vec<(usize, u64)> = by.into_iter().enumerate().filter(|x| x.1 > 0).collect();
                    top.sort_by_key(|x| std::cmp::Reverse(x.1));
                    let n = r["top"].as_u64().unwrap_or(10) as usize;
                    let by = std::mem::take(&mut *super::eval::REL_ROWS.lock().unwrap());
                    let mut rels: Vec<(usize, u64)> = by.into_iter().enumerate().filter(|x| x.1 > 0).collect();
                    rels.sort_by_key(|x| std::cmp::Reverse(x.1));
                    let rel = |i: usize| self.prog.rels[i].name.clone();
                    let by = std::mem::take(&mut *super::eval::REL_READS.lock().unwrap());
                    let mut read: Vec<(usize, u64)> = by.into_iter().enumerate().filter(|x| x.1 > 0).collect();
                    read.sort_by_key(|x| std::cmp::Reverse(x.1));
                    let grown: Vec<serde_json::Value> = {
                        let sets = self.sets.lock().unwrap();
                        let held = |i: usize| sets.iter().map(|sh| sh[i].n.saturating_sub(sh[i].dead_n) as u64).sum::<u64>();
                        rels.iter().take(r["relations"].as_u64().map_or(n, |m| m as usize)).map(|&(i, c)| serde_json::json!([rel(i), c, held(i)])).collect()
                    };
                    serde_json::json!({ "ok": true, "rules": top.iter().take(n).map(|&(i, c)| serde_json::json!([self.prog.rules[i].text, c])).collect::<Vec<_>>(), "relations": grown, "read": read.iter().take(n).map(|&(i, c)| serde_json::json!([rel(i), c])).collect::<Vec<_>>() })
                }
                Some("ask") => self.ask(r["q"].as_str().unwrap_or("")),
                Some("close") => {
                    self.broken = true;
                    // (gone once it says so: whoever closed it may start another there at once)
                    #[cfg(unix)]
                    gone();
                    serde_json::json!({ "ok": true, "pid": std::process::id() })
                }
                _ => serde_json::json!({ "ok": false, "error": "the ops are edit, sync, files, ask, rows, census, steps, rules and close" }),
            };
            let _ = writeln!(out, "{answer}");
            let _ = out.flush();
            at(IDLE.into());
            if self.broken {
                break;
            }
        }
    }

    /// Every file of the world whose text on disk is not the one the world holds, taken as an edit.
    fn sync(&mut self, temps: &mut Vec<std::path::PathBuf>) -> serde_json::Value {
        let t0 = std::time::Instant::now();
        let mut edited = Vec::new();
        for i in 0..self.files.len() {
            let f = self.files[i].clone();
            let now = stamp(f.as_ref());
            if now.is_some() && now == self.seen[i] {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&f) else {
                self.broken = true;
                return serde_json::json!({ "ok": false, "error": format!("{f} can not be read") });
            };
            if text_hash(text.as_bytes()) == self.texts[i] {
                self.seen[i] = now;
                continue;
            }
            at(format!("taking the edit of {}", called(&f)));
            let a = self.edit(&f, &text, temps);
            if a["ok"] != true {
                self.broken = true;
                return a;
            }
            self.seen[i] = now;
            edited.push(f);
        }
        serde_json::json!({ "ok": true, "edited": edited, "coned": self.prog.coned.is_some(), "ms": t0.elapsed().as_millis() as u64, "phases": crate::phase::taken(Phase::Answer), "pid": std::process::id() })
    }

    fn edit(&mut self, path: &str, text: &str, temps: &mut Vec<std::path::PathBuf>) -> serde_json::Value {
        let t0 = std::time::Instant::now();
        let (s0, r0) = (steps_now(), reads_now());
        enter(Phase::Open);
        let real = |f: &str| std::fs::canonicalize(f).ok();
        let Some(at) = self.files.iter().position(|f| f == path || real(f).is_some_and(|r| Some(r) == real(path))) else {
            return serde_json::json!({ "ok": false, "error": format!("{path} is no file of the world") });
        };
        let ext = if path.ends_with(".rofl.md") { "rofl.md" } else { "rofl" };
        let tmp = crate::tmp::at(&format!("mesh-live-{}.{ext}", temps.len()));
        if let Err(e) = std::fs::write(&tmp, text) {
            return serde_json::json!({ "ok": false, "error": e.to_string() });
        }
        temps.push(tmp.clone());
        let mut files = self.paths.clone();
        files[at] = tmp.to_string_lossy().into_owned();
        self.ready();
        // by the edited file alone, where it says no more than facts the edit changes
        let mut by_vol: Option<(Facts, String)> = None;
        let new = self.alone(&files[at]);
        let old = crate::tmp::at(&format!("mesh-live-{}-was.{ext}", temps.len()));
        let was = if let (Reading::Done(v), Ok(new)) = (&mut self.vols, &new) {
            v.was(at, &old).ok().filter(|w| w.1 == new.1).map(|w| moved(w.0, parts(&new.0)))
        } else {
            None
        };
        let _ = std::fs::remove_file(&old);
        let (out, add) = match (&self.vols, new, was) {
            (Reading::Done(v), Ok(new), Some(moved)) => {
                let (mut out, mut add): (Facts, Facts) = Default::default();
                let held = v.stating(moved.iter().map(|(n, a, r, _)| (n.as_str(), *a, r.as_slice())));
                for (n, a, r, d) in moved {
                    let held = held.get(&key(&n, a, &r)).copied().unwrap_or(0);
                    match (held > 0, held + d > 0) {
                        (true, false) => put(&mut out, &n, a, &r),
                        (false, true) => put(&mut add, &n, a, &r),
                        _ => {}
                    }
                }
                by_vol = Some(new);
                (out, add)
            }
            _ => {
                let after = match world::load(&files, &self.retract, None) {
                    Ok(w) => w,
                    Err(e) => return serde_json::json!({ "ok": false, "error": e.to_string() }),
                };
                // (what is left without a file refused is another world)
                if world::REFUSED.swap(false, std::sync::atomic::Ordering::Relaxed) {
                    return serde_json::json!({ "ok": false, "error": "the edit has a file refused" });
                }
                if !after.rules.iter().map(|r| &r.text).eq(self.rules.iter()) {
                    return serde_json::json!({ "ok": false, "error": "the edit changes the rules: not by delta" });
                }
                let base = self.base_now();
                (super::added(&after.facts, &base), super::added(&base, &after.facts))
            }
        };
        let read_ms = t0.elapsed().as_millis() as u64;
        // (the facts now are the files' while each is held alone, and the base's from here on)
        if by_vol.is_none() {
            self.base = Arc::new(self.base_now().into_owned());
        }
        if let Err(e) = self.give_change(&out, &add) {
            return e;
        }
        self.paths[at] = files[at].clone();
        self.texts[at] = text_hash(text.as_bytes());
        self.seen[at] = None;
        match (&mut self.vols, by_vol) {
            (Reading::Done(v), Some(new)) => v.by_file[at] = Vol::Read(new.0, new.1),
            // (a file edited while they were read alone: they are read again, and where that is not why, twice more at most)
            (vols, _) if self.retract.is_empty() && self.again < 3 => {
                self.again += 1;
                *vols = reading(self.paths.clone());
            }
            (vols, _) => *vols = Reading::No("an edit read the whole world".into()),
        }
        serde_json::json!({ "ok": true, "out": count(&out), "added": count(&add), "ms": t0.elapsed().as_millis() as u64, "read_ms": read_ms, "steps": steps_since(s0), "reads": reads_now() - r0 })
    }

    /// The world's files now those `args` names (its command line's files and libraries): a file gone takes out the
    /// facts no other file states, a file come gives those no file stated, each file read alone; with `socket` the
    /// world is asked there from now on.
    fn refile(&mut self, args: &[String], socket: Option<&str>) -> serde_json::Value {
        let t0 = std::time::Instant::now();
        let (s0, r0) = (steps_now(), reads_now());
        enter(Phase::Open);
        let no = |e: String| serde_json::json!({ "ok": false, "error": e });
        let files = match world_files(args) {
            Ok(f) => f,
            Err(e) => return no(e),
        };
        if files.iter().all(|f| self.files.contains(f)) && self.files.iter().all(|f| files.contains(f)) {
            return serde_json::json!({ "ok": true, "out": 0, "added": 0, "ms": t0.elapsed().as_millis() as u64 });
        }
        self.ready();
        let Reading::Done(v) = &self.vols else { return no("the files are not read alone: not by delta".into()) };
        let gone: Vec<usize> = (0..self.files.len()).filter(|&i| !files.contains(&self.files[i])).collect();
        let come: Vec<String> = files.iter().filter(|f| !self.files.contains(f)).cloned().collect();
        // (as a world kept is taken on from one kept beside it: a few files away, or an eighth of them)
        let away = gone.len() + come.len();
        if away > 8 && away * 8 > files.len().max(self.files.len()) {
            return no(format!("{away} files come and gone: not by delta"));
        }
        if let Some(&i) = gone.iter().find(|&&i| !v.plain(i)) {
            return no(format!("{} says more than facts: not by delta", self.files[i]));
        }
        let mut news = Vec::new();
        for f in &come {
            match self.alone(f) {
                Ok(n) if n.1 == FACTS_ALONE => news.push(n),
                Ok(_) => return no(format!("{f} says more than facts: not by delta")),
                Err(e) => return no(e),
            }
        }
        // a fact goes where every file that states it went, and comes where no file stated it
        let held = v.stating(gone.iter().flat_map(|&i| rows_of(v.parts(i))).chain(news.iter().flat_map(|n| rows(&n.0))));
        let held = |k: &u64| held.get(k).copied().unwrap_or(0);
        let mut moved: crate::mesh::HashMap<u64, i64> = Default::default();
        let (mut out, mut add): (Facts, Facts) = Default::default();
        for &i in &gone {
            for (n, a, r) in rows_of(v.parts(i)) {
                let k = key(n, a, r);
                let m = moved.entry(k).or_default();
                *m -= 1;
                if held(&k) + *m == 0 {
                    put(&mut out, n, a, r);
                }
            }
        }
        for (fs, _) in &news {
            for (n, a, r) in rows(fs) {
                let k = key(n, a, r);
                let m = moved.entry(k).or_default();
                if held(&k) + *m == 0 {
                    put(&mut add, n, a, r);
                }
                *m += 1;
            }
        }
        // (a fact of a file gone that a file come states again neither goes nor comes)
        let back: crate::mesh::HashSet<u64> = rows(&add).map(|(n, a, r)| key(n, a, r)).filter(|k| held(k) > 0).collect();
        if !back.is_empty() {
            for side in [&mut out, &mut add] {
                for l in side.iter_mut() {
                    let a = l.1.max(1);
                    l.2 = l.2.chunks(a).filter(|r| !back.contains(&key(&l.0, l.1, r))).flatten().copied().collect();
                }
                side.retain(|l| l.1 == 0 || !l.2.is_empty());
            }
        }
        if let Err(e) = self.give_change(&out, &add) {
            return e;
        }
        let Reading::Done(v) = &mut self.vols else { unreachable!() };
        for &i in gone.iter().rev() {
            v.by_file.remove(i);
            for l in [&mut self.files, &mut self.paths] {
                l.remove(i);
            }
            self.texts.remove(i);
            self.seen.remove(i);
        }
        for (f, n) in come.into_iter().zip(news) {
            self.seen.push(stamp(f.as_ref()));
            self.texts.push(std::fs::read(&f).map(|t| text_hash(&t)).unwrap_or(0));
            v.by_file.push(Vol::Read(n.0, n.1));
            self.files.push(f.clone());
            self.paths.push(f);
        }
        // (the world is found at the socket of the files it holds now too; a run that finds it at another names its
        // own files first)
        let mut held = SOCKETS.lock().unwrap();
        if let (Some(new), Some(cur)) = (socket, held.first()) {
            if !held.iter().any(|s| s == new) {
                let _ = std::fs::remove_file(new);
                if std::fs::hard_link(cur, new).is_ok() {
                    held.push(new.to_string());
                }
            }
        }
        serde_json::json!({ "ok": true, "out": count(&out), "added": count(&add), "ms": t0.elapsed().as_millis() as u64, "steps": steps_since(s0), "reads": reads_now() - r0 })
    }

    /// The base facts now: what the files read alone state together, or the ones held where they are not held alone.
    fn base_now(&self) -> std::borrow::Cow<'_, Facts> {
        let Reading::Done(v) = &self.vols else { return std::borrow::Cow::Borrowed(&self.base) };
        // (what the kernel says of the rules is no file's where the files were not read alone)
        let kernel = v.of.iter().flat_map(|w| w.facts.iter()).filter(|f| super::shapes(&f.0) && f.0 != EDB).cloned().collect();
        std::borrow::Cow::Owned((0..v.by_file.len()).fold(kernel, |mut all: Facts, i| {
            let fs: Facts = v.parts(i).into_iter().map(|(n, a, r)| (n.to_string(), a, r.to_vec())).collect();
            let new = super::added(&all, &fs);
            all.extend(new);
            all
        }))
    }

    /// The file at `f` read alone, as the files it goes among are held.
    fn alone(&self, f: &str) -> Result<(Facts, String), String> {
        match &self.vols {
            Reading::Done(v) if v.of.is_some() => itself(f),
            _ => alone(f),
        }
    }

    /// The files read alone, once the reading begun beside the first evaluation is done.
    fn ready(&mut self) {
        if let Reading::Now(_) = self.vols {
            let Reading::Now(h) = std::mem::replace(&mut self.vols, Reading::No(String::new())) else { unreachable!() };
            self.vols = match h.join() {
                Ok(Ok(mut v)) => {
                    // (said by the files from now on)
                    if v.holds(&self.base) {
                        self.base = Default::default();
                        Reading::Done(v)
                    } else {
                        Reading::No("the files read alone are not the world".into())
                    }
                }
                Ok(Err(e)) => Reading::No(e),
                Err(_) => Reading::No("the files could not be read alone".into()),
            };
            if let Reading::No(e) = &self.vols {
                eprintln!("live: {e}; an edit reads the whole world again");
            }
        }
    }

    fn give_change(&mut self, out: &Facts, add: &Facts) -> Result<(), serde_json::Value> {
        let held = if let Reading::Done(v) = &self.vols { v.held } else { count(&self.base) };
        if super::resume::too_many(count(add), held) {
            return Err(serde_json::json!({ "ok": false, "error": format!("{} facts come to the {held} it holds: dearer by delta than anew", count(add)) }));
        }
        self.evaluate(out, add, false)?;
        self.rebase(out, add);
        Ok(())
    }

    /// The world now this many facts fewer and more, evaluated by delta, or why it can not be. `placed`: the first change
    /// of a world raised, whose state was placed by the rules as they are now, the facts that say them among the change.
    pub fn evaluate(&mut self, out: &Facts, add: &Facts, placed: bool) -> Result<(), serde_json::Value> {
        if self.evals > super::eval::epoch_of(u64::MAX) {
            return Err(serde_json::json!({ "ok": false, "error": format!("the live world took {} changes, the most its clock counts: start it again", self.evals - 1) }));
        }
        let mut rels: [Vec<usize>; 2] = Default::default();
        for (k, (n, a, _)) in out.iter().map(|x| (0, x)).chain(add.iter().map(|x| (1, x))) {
            match self.prog.rel_ix.get(&(n.clone(), *a)) {
                Some(&r) if (!super::shapes(n) || placed && super::says_rules(n)) && !self.prog.view_turns.contains(val::book_of(n).0) => rels[k].push(r),
                _ => return Err(serde_json::json!({ "ok": false, "error": format!("{n} shapes the program or is none of it: not by delta") })),
            }
        }
        let gate = delta::Gate::new(&self.prog, false);
        if let Some(why) = gate.blocked(&rels[1], &rels[0]) {
            return Err(serde_json::json!({ "ok": false, "error": format!("what it changes reaches {why}") }));
        }
        if self.prog.derived_by.is_some() && gate.takes_out(&rels[1], &rels[0]) {
            return Err(serde_json::json!({ "ok": false, "error": "the world reads its derivations as facts" }));
        }
        self.give(out, add)?;
        if let Some(mut cells) = self.cells.take() {
            let moved = self.cells_moved(&mut cells);
            self.cells = Some(cells);
            if let Ok([out, add]) = &moved {
                if !out.is_empty() || !add.is_empty() {
                    self.give(out, add)?;
                }
            }
            if let Err(e) = moved {
                self.broken = true;
                return Err(serde_json::json!({ "ok": false, "error": e }));
            }
        }
        Ok(())
    }

    /// Its rules read the cells of its aggregates, and those it was given are the ones it holds.
    pub fn reads_cells(&mut self, rounds: super::warm::Rounds) -> Result<(), String> {
        let mut cells = super::why::Cells::new(rounds);
        let [out, add] = self.cells_moved(&mut cells)?;
        if !out.is_empty() || !add.is_empty() {
            return Err("the cells of its aggregates are not told of what it holds".into());
        }
        self.cells = Some(cells);
        Ok(())
    }

    fn cells_moved(&self, cells: &mut super::why::Cells) -> Result<[Facts; 2], String> {
        let mut sets = self.sets.lock().unwrap();
        // (an unknown holds back a cell its rule asks for: only an evaluation whole says which)
        if self.prog.hole.is_some_and(|h| sets.iter().any(|sh| sh[h].n > sh[h].dead_n)) {
            return Err("its rules read the cells of its aggregates, and it holds an unknown".into());
        }
        Ok(cells.moved(&self.prog, &mut sets))
    }

    fn give(&mut self, out: &Facts, add: &Facts) -> Result<(), serde_json::Value> {
        let w = self.res.workers;
        let mut by: Vec<Change> = vec![Default::default(); w];
        for (k, side) in [out, add].into_iter().enumerate() {
            for (n, a, rows) in side {
                let rel = self.prog.rel_ix[&(n.clone(), *a)];
                let m = rows.len().checked_div(*a).unwrap_or(1);
                let per = m.div_ceil(w).max(1);
                for (i, c) in by.iter_mut().enumerate() {
                    let (x, y) = ((i * per).min(m), ((i + 1) * per).min(m));
                    if x < y {
                        c[k].push((rel, if *a == 0 { Vec::new() } else { rows[x * a..y * a].to_vec() }));
                    }
                }
            }
        }
        // (set for the change alone: the files read alone beside it evaluate too)
        if self.until > 0 {
            super::eval::DEADLINE.store(self.until, std::sync::atomic::Ordering::Relaxed);
        }
        let was = enter(Phase::Evaluate);
        self.res.give(by);
        self.evals += 1;
        self.res.wait(self.evals);
        enter(was);
        super::eval::DEADLINE.store(0, std::sync::atomic::Ordering::Relaxed);
        // (its rows are the cut's now, neither the world before the change nor the one after it)
        if super::eval::stopped() {
            self.broken = true;
            return Err(serde_json::json!({ "ok": false, "error": "the change met a wall" }));
        }
        let late = std::mem::take(&mut *self.res.late.lock().unwrap());
        self.say_unknown(&late);
        Ok(())
    }

    /// The shrugs of the world as it is now, in the place of those it held; `late`: holes no row says yet, made rows where they stand.
    pub fn say_unknown(&mut self, late: &[super::eval::Late]) {
        let unknown = std::mem::take(&mut *self.res.unknown.lock().unwrap());
        let Some(h) = self.prog.hole else { return };
        let mut sets = self.sets.lock().unwrap();
        let late = super::eval::late_holes(&self.prog, late, |r, row| sets.iter().any(|sh| sh[r].contains(row)));
        for row in late.chunks(2) {
            if !sets.iter().any(|sh| sh[h].contains(row)) {
                sets[0][h].insert(row);
                let i = sets[0][h].n - 1;
                sets[0][h].witness(i, &[super::eval::AXIOM]);
            }
        }
        let Some(&r) = self.prog.rel_ix.get(&("shrug[$kernel]".to_string(), 3)) else { return };
        let mut results: Vec<super::store::Gathered> = vec![Default::default(); self.prog.rels.len()];
        results[h].2 = sets.iter().flat_map(|sh| sh[h].held()).flatten().copied().collect::<Vec<_>>().into();
        let rows = super::shrug::rows(&self.prog, &self.shrugs.rules, &results, &unknown, &self.shrugs.undefined, &self.shrugs.stated);
        if sets.iter().map(|sh| sh[r].n - sh[r].dead_n).sum::<usize>() * 3 == rows.len() && rows.chunks(3).all(|row| sets.iter().any(|sh| sh[r].contains(row))) {
            return;
        }
        for set in sets.iter_mut().map(|sh| &mut sh[r]) {
            (0..set.n).for_each(|i| if !set.dead(i) { set.kill(i) });
        }
        for row in rows.chunks(3) {
            sets[0][r].insert(row);
            let i = sets[0][r].n - 1;
            sets[0][r].witness(i, &[super::eval::AXIOM]);
        }
    }

    /// What `evaluate` gave, in the base facts of a world whose files are not read alone yet.
    fn rebase(&mut self, out: &Facts, add: &Facts) {
        if let Reading::Done(_) = self.vols {
            return;
        }
        let base = Arc::make_mut(&mut self.base);
        for (n, a, rows) in out {
            let gone: crate::mesh::HashSet<&[u64]> = rows.chunks((*a).max(1)).collect();
            for e in base.iter_mut().filter(|e| e.0 == *n && e.1 == *a && *a > 0) {
                e.2 = e.2.chunks(*a).filter(|r| !gone.contains(r)).flatten().copied().collect();
            }
            base.retain(|e| *a > 0 || e.0 != *n || e.1 != 0);
        }
        base.extend(add.iter().cloned());
    }

    /// The rows relation `r` holds: in the workers' sets, or a closure walked off its tree.
    fn held(&self, sets: &[Vec<Set>], r: usize) -> Vec<Vec<u64>> {
        if let Some(t) = self.prog.trees.iter().position(|d| d.rel == r) {
            let g: Vec<_> = self.shards.iter().map(|l| l.read().unwrap()).collect();
            let sh: Vec<&Vec<super::store::Arrangement>> = g.iter().map(|x| &**x).collect();
            let mut rows = Vec::new();
            self.prog.tree(t, &sh).each(None, None, None, |p, d| rows.push(vec![p, d]));
            return rows;
        }
        let rel = &self.prog.rels[r];
        sets.iter().flat_map(|sh| sh[r].held()).filter(|row| rel.open || !row.contains(&any())).map(|r| r.to_vec()).collect()
    }

    /// A question of one literal, answered from the rows of its relation as `rofl ask` answers it.
    fn ask(&mut self, q: &str) -> serde_json::Value {
        let rel = q.split('(').next().unwrap_or("").trim();
        // (what the world's own asks left out is refused, and the world stays up)
        let base = rel.split('[').next().unwrap_or(rel);
        let node = rel.trim_end_matches(']').replace('[', "/");
        if self.prog.left_out.iter().any(|n| *n == node || n == base || rel == base && n.split('/').next() == Some(base)) {
            let said = if self.prog.left_out.contains(base) { base } else { rel };
            return serde_json::json!({ "ok": true, "outside": crate::engine::outside_said(said, base) });
        }
        let called = self.called(q);
        // (a view's rows are never stored: a run whose question asks it holds them, this world does not)
        if called.is_none() && !self.prog.rels.iter().any(|r| r.name == rel || r.name.split('[').next() == Some(rel)) && rel != "scan_failed" {
            return serde_json::json!({ "ok": false, "error": format!("the live world holds no rows of {rel}") });
        }
        let sets = self.sets.lock().unwrap();
        let held = |r: usize, of: Option<&super::ask::Wanted>| {
            if self.prog.trees.iter().any(|d| d.rel == r) {
                let rows = self.held(&sets, r);
                return (rows.len(), rows.concat());
            }
            super::ask::held_in(&sets, r, self.prog.rels[r].open, of)
        };
        let coned = self.prog.coned.is_some();
        match super::ask::of_sets(&self.prog, q, held, |rels| called.or_else(|| super::ask::answer(rels, coned, false, q).or_else(|| super::ask::unheld(&self.prog, q)))) {
            Some((_, a, at)) => serde_json::json!({ "ok": true, "vars": a.vars, "rows": a.rows, "keys": a.keys, "shrugs": a.shrugs, "at": at }),
            None => serde_json::json!({ "ok": false, "error": format!("{q}: it answers a question of one literal over a relation the world holds as rows") }),
        }
    }

    /// A question of a relation answered on demand, unfolded over the rows held; none of a world that holds an unknown.
    fn called(&mut self, q: &str) -> Option<crate::session::Answer> {
        let s = self.session.as_mut()?;
        let sets = self.sets.lock().unwrap();
        let shards = Shard::of(&sets);
        if self.prog.hole.is_some_and(|h| shards.iter().any(|sh| sh[h].n > sh[h].dead_n)) {
            return None;
        }
        s.ask_called(q, |e, l| super::wn::unfold(e, &self.prog, &shards, l))
    }

    fn rows(&self, name: &str) -> Vec<String> {
        let sets = self.sets.lock().unwrap();
        let d = val::dict();
        let mut lines = Vec::new();
        for (i, r) in self.prog.rels.iter().enumerate().filter(|(_, r)| r.name == name || r.name.split('[').next() == Some(name)) {
            let src = r.fin.unwrap_or(i);
            if r.arity == 0 {
                if sets.iter().any(|sh| sh[src].n > sh[src].dead_n) {
                    lines.push(format!("{}()", r.name));
                }
                continue;
            }
            for row in self.held(&sets, src) {
                let mut s = format!("{}(", r.name);
                for (j, v) in row.iter().enumerate().take(r.arity) {
                    if j > 0 {
                        s.push(',');
                    }
                    d.canon(*v, &mut s);
                }
                s.push(')');
                lines.push(s);
            }
        }
        lines.sort();
        lines
    }

    fn census(&self) -> Vec<String> {
        let sets = self.sets.lock().unwrap();
        let mut lines = Vec::new();
        for (i, r) in self.prog.rels.iter().enumerate() {
            if r.name.starts_with("$lat") || r.name.contains("$wfs[") {
                continue;
            }
            let src = r.fin.unwrap_or(i);
            let (n, h) = if r.arity == 0 {
                (sets.iter().any(|sh| sh[src].n > sh[src].dead_n) as usize, 0)
            } else {
                let rows = self.held(&sets, src);
                (rows.len(), rows.iter().fold(0u64, |h, row| h.wrapping_add(val::hash_row(7, row))))
            };
            lines.push(format!("{}\t{}\t{:016x}", r.name, n, val::fin(h)));
        }
        lines.sort();
        lines
    }
}
