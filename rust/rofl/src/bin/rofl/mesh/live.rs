//! A WORLD KEPT LIVE (`rofl mesh --live`): the workers stay after the fixpoint, each change of the base facts given
//! to them is evaluated by delta (eval::epoch_pass), and between changes the world is read from the sets they hand
//! over. Requests come one JSON line each on stdin, answers one line each on stdout:
//!   {"op":"edit","path":F,"rofl":TEXT}  file F now reads TEXT: what it gives and takes is a change -> {"ok",out,added,ms}
//!   {"op":"rows","rel":"name[book]"}    every row the relation holds, each as `rofl load` prints it
//!   {"op":"census"}                     each relation's count and hash, as `rofl mesh` prints them

use super::eval::any;
use super::plan::Program;
use super::store::Set;
use super::{delta, val, world};
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};

/// What a change takes out and gives, this worker's share: (relation, rows).
pub type Change = [Vec<(usize, Vec<u64>)>; 2];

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
}

impl Live {
    pub fn serve(mut self) {
        use std::io::{BufRead, Write};
        let stdin = std::io::stdin();
        let mut out = std::io::stdout();
        let mut temps: Vec<std::path::PathBuf> = Vec::new();
        for line in stdin.lock().lines() {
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
                Some("edit") => self.edit(r["path"].as_str().unwrap_or(""), r["rofl"].as_str().unwrap_or(""), &mut temps),
                Some("rows") => serde_json::json!({ "ok": true, "rows": self.rows(r["rel"].as_str().unwrap_or("")) }),
                Some("census") => serde_json::json!({ "ok": true, "census": self.census() }),
                _ => serde_json::json!({ "ok": false, "error": "the ops are edit, rows and census" }),
            };
            let _ = writeln!(out, "{answer}");
            let _ = out.flush();
        }
        for t in temps {
            let _ = std::fs::remove_file(t);
        }
    }

    fn edit(&mut self, path: &str, text: &str, temps: &mut Vec<std::path::PathBuf>) -> serde_json::Value {
        let t0 = std::time::Instant::now();
        let real = |f: &str| std::fs::canonicalize(f).ok();
        let Some(at) = self.files.iter().position(|f| f == path || real(f).is_some_and(|r| Some(r) == real(path))) else {
            return serde_json::json!({ "ok": false, "error": format!("{path} is no file of the world") });
        };
        let tmp = std::env::temp_dir().join(format!("mesh-live-{}-{}.rofl", std::process::id(), temps.len()));
        if let Err(e) = std::fs::write(&tmp, text) {
            return serde_json::json!({ "ok": false, "error": e.to_string() });
        }
        temps.push(tmp.clone());
        let mut files = self.paths.clone();
        files[at] = tmp.to_string_lossy().into_owned();
        let after = match world::load(&files, &self.retract, None) {
            Ok(w) => w,
            Err(e) => return serde_json::json!({ "ok": false, "error": e.to_string() }),
        };
        if !after.rules.iter().map(|r| &r.text).eq(self.rules.iter()) {
            return serde_json::json!({ "ok": false, "error": "the edit changes the rules: not by delta" });
        }
        let out = super::added(&after.facts, &self.base);
        let add = super::added(&self.base, &after.facts);
        let mut rels = Vec::new();
        for (n, a, _) in out.iter().chain(&add) {
            match self.prog.rel_ix.get(&(n.clone(), *a)) {
                Some(&r) if !super::shapes(n) => rels.push(r),
                _ => return serde_json::json!({ "ok": false, "error": format!("{n} shapes the program or is none of it: not by delta") }),
            }
        }
        if !delta::can_add(&self.prog, &rels, false) {
            return serde_json::json!({ "ok": false, "error": "what it changes reaches what a delta cannot change" });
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
        self.base = after.facts;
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
