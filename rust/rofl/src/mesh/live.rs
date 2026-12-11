//! A WORLD KEPT LIVE (`rofl mesh --live`): the workers stay after the fixpoint, each change of the base facts given
//! to them is evaluated by delta (eval::epoch_pass), and between changes the world is read from the sets they hand
//! over. Requests come one JSON line each on stdin, answers one line each on stdout:
//!   {"op":"edit","path":F,"rofl":TEXT}  file F now reads TEXT: what it gives and takes is a change -> {"ok",out,added,ms}
//!   {"op":"rows","rel":"name[book]"}    every row the relation holds, each as `rofl load` prints it
//!   {"op":"ask","q":L}                  one literal answered as `rofl ask --json` answers it
//!   {"op":"census"}                     each relation's count and hash, as `rofl mesh` prints them

use super::eval::any;
use super::plan::Program;
use super::store::Set;
use super::{delta, val, world};
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};

/// What a change takes out and gives, this worker's share: (relation, rows).
pub(crate) type Change = [Vec<(usize, Vec<u64>)>; 2];

type Facts = Vec<(String, usize, Vec<u64>)>;

/// Each file read alone, and how many files state each fact: an edit is read in proportion to its file, and a fact
/// it drops goes only where no other file states it.
pub(crate) struct Vols {
    by_file: Vec<(Facts, String)>,
    count: crate::mesh::HashMap<u64, u32>,
}

fn key(n: &str, a: usize, row: &[u64]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    (n, a, row).hash(&mut h);
    h.finish()
}

fn rows(fs: &Facts) -> impl Iterator<Item = (&str, usize, &[u64])> {
    fs.iter().flat_map(|(n, a, rows)| {
        let rs: Vec<&[u64]> = if *a == 0 { vec![&rows[..0]] } else { rows.chunks(*a).collect() };
        rs.into_iter().map(move |r| (n.as_str(), *a, r))
    })
}

/// A file read alone: its facts, and what besides facts it says (rules, trees, lattices), which an edit must leave.
fn alone(f: &str) -> Result<(Facts, String), String> {
    let w = world::load(&[f.to_string()], &[], None)?;
    let says = format!("{:?}{:?}{:?}{:?}{}{}", w.rules.iter().map(|r| &r.text).collect::<Vec<_>>(), w.trees, w.lattices, w.widens, w.doms.len(), w.wfs.is_some());
    Ok((w.facts, says))
}

impl Vols {
    /// Every file read alone.
    pub fn read(files: &[String]) -> Result<Vols, String> {
        let by_file = files.iter().map(|f| alone(f)).collect::<Result<Vec<_>, _>>()?;
        let mut count: crate::mesh::HashMap<u64, u32> = Default::default();
        for (fs, _) in &by_file {
            for (n, a, r) in rows(fs) {
                *count.entry(key(n, a, r)).or_default() += 1;
            }
        }
        Ok(Vols { by_file, count })
    }

    /// Whether the files read alone state together what the world's base facts are.
    fn holds(&self, base: &Facts) -> bool {
        let held: crate::mesh::HashSet<u64> = rows(base).map(|(n, a, r)| key(n, a, r)).collect();
        held.len() == self.count.len() && held.iter().all(|k| self.count.contains_key(k))
    }
}

/// The volumes, read beside the first evaluation.
pub(crate) enum Reading {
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
}

impl Resident {
    pub fn new(workers: usize) -> Arc<Resident> {
        Arc::new(Resident { inbox: (0..workers).map(|_| Mutex::default()).collect(), acts: Mutex::default(), done: Mutex::new(0), cv: Condvar::new(), workers })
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
    pub base: Vec<(String, usize, Vec<u64>)>,
    pub evals: u64,
    /// the relations a lower stage lets go: their census is of the facts given, as `rofl mesh` prints it
    pub let_go: std::collections::BTreeSet<String>,
    pub vols: Reading,
    /// a hash of the text each file holds in the world
    pub texts: Vec<u64>,
    /// an edit the world could not take: it no longer follows its files
    pub broken: bool,
}

fn text_hash(t: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

impl Live {
    /// Requests on stdin, or with `socket` on a Unix socket, one connection after another, until none comes for
    /// `idle` seconds; an edit the world cannot take ends it, since it no longer follows its files.
    pub fn serve(mut self, socket: Option<&str>, idle: u64) {
        let mut temps: Vec<std::path::PathBuf> = Vec::new();
        self.texts = self.files.iter().map(|f| std::fs::read(f).map(|t| text_hash(&t)).unwrap_or(0)).collect();
        match socket {
            None => {
                self.session(std::io::stdin().lock(), std::io::stdout(), &mut temps);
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
        while !self.broken && last.elapsed().as_secs() < idle {
            match l.accept() {
                Ok((c, _)) => {
                    let _ = c.set_nonblocking(false);
                    if let Ok(r) = c.try_clone() {
                        self.session(std::io::BufReader::new(r), c, temps);
                    }
                    last = std::time::Instant::now();
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let _ = std::fs::remove_file(p);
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
            let answer = match r["op"].as_str() {
                Some("edit") => self.edit(r["path"].as_str().unwrap_or(""), r["rofl"].as_str().unwrap_or(""), temps),
                Some("sync") => self.sync(temps),
                Some("rows") => serde_json::json!({ "ok": true, "rows": self.rows(r["rel"].as_str().unwrap_or("")) }),
                Some("census") => serde_json::json!({ "ok": true, "census": self.census() }),
                Some("ask") => self.ask(r["q"].as_str().unwrap_or("")),
                _ => serde_json::json!({ "ok": false, "error": "the ops are edit, sync, ask, rows and census" }),
            };
            let _ = writeln!(out, "{answer}");
            let _ = out.flush();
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
            let Ok(text) = std::fs::read_to_string(&f) else {
                self.broken = true;
                return serde_json::json!({ "ok": false, "error": format!("{f} can not be read") });
            };
            if text_hash(text.as_bytes()) == self.texts[i] {
                continue;
            }
            let a = self.edit(&f, &text, temps);
            if a["ok"] != true {
                self.broken = true;
                return a;
            }
            edited.push(f);
        }
        serde_json::json!({ "ok": true, "edited": edited, "ms": t0.elapsed().as_millis() as u64 })
    }

    fn edit(&mut self, path: &str, text: &str, temps: &mut Vec<std::path::PathBuf>) -> serde_json::Value {
        let t0 = std::time::Instant::now();
        let real = |f: &str| std::fs::canonicalize(f).ok();
        let Some(at) = self.files.iter().position(|f| f == path || real(f).is_some_and(|r| Some(r) == real(path))) else {
            return serde_json::json!({ "ok": false, "error": format!("{path} is no file of the world") });
        };
        let ext = if path.ends_with(".rofl.md") { "rofl.md" } else { "rofl" };
        let tmp = std::env::temp_dir().join(format!("mesh-live-{}-{}.{ext}", std::process::id(), temps.len()));
        if let Err(e) = std::fs::write(&tmp, text) {
            return serde_json::json!({ "ok": false, "error": e.to_string() });
        }
        temps.push(tmp.clone());
        let mut files = self.paths.clone();
        files[at] = tmp.to_string_lossy().into_owned();
        if let Reading::Now(_) = self.vols {
            let Reading::Now(h) = std::mem::replace(&mut self.vols, Reading::No(String::new())) else { unreachable!() };
            self.vols = match h.join() {
                Ok(Ok(v)) if v.holds(&self.base) => Reading::Done(v),
                Ok(Ok(_)) => Reading::No("the files read alone are not the world".into()),
                Ok(Err(e)) => Reading::No(e),
                Err(_) => Reading::No("the files could not be read alone".into()),
            };
            if let Reading::No(e) = &self.vols {
                eprintln!("live: {e}; an edit reads the whole world again");
            }
        }
        // by the edited file alone, where it says no more than facts the edit changes
        let mut by_vol: Option<(Facts, String)> = None;
        let (out, add) = match (&self.vols, alone(&files[at])) {
            (Reading::Done(v), Ok(new)) if new.1 == v.by_file[at].1 => {
                let was = &v.by_file[at].0;
                let only = |fs: Facts, n: u32| -> Facts {
                    let mut kept: Facts = Vec::new();
                    for (name, a, r) in rows(&fs).filter(|(name, a, r)| v.count.get(&key(name, *a, r)).copied().unwrap_or(0) == n) {
                        match kept.iter_mut().find(|l| l.0 == name && l.1 == a) {
                            Some(l) => l.2.extend_from_slice(r),
                            None => kept.push((name.to_string(), a, r.to_vec())),
                        }
                    }
                    kept
                };
                let (out, add) = (only(super::added(&new.0, was), 1), only(super::added(was, &new.0), 0));
                by_vol = Some(new);
                (out, add)
            }
            _ => {
                let after = match world::load(&files, &self.retract, None) {
                    Ok(w) => w,
                    Err(e) => return serde_json::json!({ "ok": false, "error": e.to_string() }),
                };
                if !after.rules.iter().map(|r| &r.text).eq(self.rules.iter()) {
                    return serde_json::json!({ "ok": false, "error": "the edit changes the rules: not by delta" });
                }
                (super::added(&after.facts, &self.base), super::added(&self.base, &after.facts))
            }
        };
        let mut rels: [Vec<usize>; 2] = Default::default();
        for (k, (n, a, _)) in out.iter().map(|x| (0, x)).chain(add.iter().map(|x| (1, x))) {
            match self.prog.rel_ix.get(&(n.clone(), *a)) {
                Some(&r) if !super::shapes(n) => rels[k].push(r),
                _ => return serde_json::json!({ "ok": false, "error": format!("{n} shapes the program or is none of it: not by delta") }),
            }
        }
        if !delta::can_add(&self.prog, &rels[1], &rels[0], false) {
            return serde_json::json!({ "ok": false, "error": "what it changes reaches what a delta cannot change" });
        }
        if delta::history_read(&self.prog, &delta::Gate::new(&self.prog, false), &[rels[0].as_slice(), rels[1].as_slice()].concat()) {
            return serde_json::json!({ "ok": false, "error": "a lattice keeps the history of a superseded value: not by delta" });
        }
        let w = self.res.workers;
        let mut by: Vec<Change> = vec![Default::default(); w];
        for (k, side) in [&out, &add].into_iter().enumerate() {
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
        let read_ms = t0.elapsed().as_millis() as u64;
        self.res.give(by);
        self.evals += 1;
        self.res.wait(self.evals);
        self.paths[at] = files[at].clone();
        self.texts[at] = text_hash(text.as_bytes());
        for (n, a, rows) in &out {
            let gone: crate::mesh::HashSet<&[u64]> = rows.chunks((*a).max(1)).collect();
            for e in self.base.iter_mut().filter(|e| e.0 == *n && e.1 == *a && *a > 0) {
                e.2 = e.2.chunks(*a).filter(|r| !gone.contains(r)).flatten().copied().collect();
            }
            self.base.retain(|e| *a > 0 || e.0 != *n || e.1 != 0);
        }
        self.base.extend(add.iter().cloned());
        match (&mut self.vols, by_vol) {
            (Reading::Done(v), Some(new)) => {
                for (n, a, r) in rows(&v.by_file[at].0) {
                    *v.count.entry(key(n, a, r)).or_default() -= 1;
                }
                for (n, a, r) in rows(&new.0) {
                    *v.count.entry(key(n, a, r)).or_default() += 1;
                }
                v.count.retain(|_, c| *c > 0);
                v.by_file[at] = new;
            }
            (vols, _) => *vols = Reading::No("an edit read the whole world".into()),
        }
        let count = |rs: &[(String, usize, Vec<u64>)]| rs.iter().map(|(_, a, r)| r.len().checked_div(*a).unwrap_or(1)).sum::<usize>();
        serde_json::json!({ "ok": true, "out": count(&out), "added": count(&add), "ms": t0.elapsed().as_millis() as u64, "read_ms": read_ms })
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
    fn ask(&self, q: &str) -> serde_json::Value {
        let rel = q.split('(').next().unwrap_or("").trim();
        let sets = self.sets.lock().unwrap();
        let fill = |results: &mut Vec<(usize, u64, Vec<u64>)>, pick: &dyn Fn(&str) -> bool| {
            for (i, r) in self.prog.rels.iter().enumerate().filter(|(_, r)| pick(&r.name)) {
                let rows = self.held(&sets, i);
                results[r.fin.unwrap_or(i)] = (rows.len(), 0, rows.concat());
            }
        };
        let mut results: Vec<(usize, u64, Vec<u64>)> = vec![(0, 0, Vec::new()); self.prog.rels.len()];
        fill(&mut results, &|n| n == rel || n.split('[').next() == Some(rel) || n == "site[fixpointplan]");
        // where the world places a value: the relations its sites name
        let d = val::dict();
        let sites: Vec<String> = self.prog.rels.iter().enumerate().filter(|(_, r)| r.name == "site[fixpointplan]" && r.arity == 2).flat_map(|(i, _)| results[i].2.chunks(2).map(|r| {
            let mut s = String::new();
            d.canon(r[0], &mut s);
            s.push('[');
            d.canon(r[1], &mut s);
            s.push(']');
            s
        }).collect::<Vec<_>>()).collect();
        fill(&mut results, &|n| sites.iter().any(|s| s == n));
        let rels = super::ask::rows(&self.prog, &results);
        match super::ask::answer(&rels, self.prog.coned.is_some(), false, q) {
            Some(a) => serde_json::json!({ "ok": true, "vars": a.vars, "rows": a.rows, "keys": a.keys, "at": super::ask::places(&rels, &a) }),
            None => serde_json::json!({ "ok": false, "error": "a question of one literal over a relation the world holds as rows" }),
        }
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
            if r.name.split('[').next().is_some_and(|n| self.let_go.contains(n)) {
                let mut seen = std::collections::HashSet::new();
                let (mut n, mut h) = (0usize, 0u64);
                for (_, a, rows) in self.base.iter().filter(|(n, a, _)| *n == r.name && *a == r.arity) {
                    for row in rows.chunks((*a).max(1)).filter(|row| seen.insert(row.to_vec())) {
                        n += 1;
                        h = h.wrapping_add(val::hash_row(7, if *a == 0 { &[] } else { row }));
                    }
                }
                if !seen.is_empty() {
                    lines.push(format!("{}\t{}\t{:016x}", r.name, n, val::fin(h)));
                }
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
