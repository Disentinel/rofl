//! A RUN STOPPED IS TAKEN UP WHERE ITS LAST WHOLE LAYER LEFT IT. With `--checkpoint F`, as a layer starts every
//! worker of the process waits for the others; then, where writing the state costs no more than the time gone since
//! the last was written, each writes its sets and what it holds beside them to `F.wN` and F names the layer, the
//! workers and the facts and rules it was evaluated from, `F.dict` the values the rows name, written once. A later run over the same files and rules with the same F
//! makes the arrangements again from the sets and goes on from that layer.

use super::eval::{time, Cx};
use super::plan::Program;
use super::resume::{self, Held};
use super::store::Set;
use std::io::{Read, Write};
use std::sync::{Barrier, Mutex};
use std::time::{Duration, Instant};

const MAGIC: u64 = u64::from_le_bytes(*b"meshckp4");
const PART: u64 = u64::from_le_bytes(*b"meshckw3");

pub type Gone = Vec<Option<(usize, u64)>>;

/// A run that writes its layers: shared by the workers of the process.
pub struct Ckpt {
    path: String,
    /// The facts and the rules the run evaluates, as a hash: a state is taken up only by the same.
    of: u64,
    workers: usize,
    meet: Barrier,
    all_can: Mutex<bool>,
    /// The layer the workers write now, decided by the first to see them all met.
    now: Mutex<Option<u64>>,
    /// When the last state was written, how long it took, and its layer.
    last: Mutex<(Instant, Duration, u64)>,
    /// `MESH_CHECKPOINT_AT=k`: the layer written, and none other; `MESH_CHECKPOINT_STOP`: the run ends once it is.
    /// Oracles of the check that a run taken up answers as one run whole.
    at: Option<u64>,
    stop: bool,
}

/// What a worker takes up: its sets, what it held, the relations no layer reads any more.
pub struct Part {
    pub sets: Vec<Set>,
    pub held: Held,
    pub gone: Gone,
}

fn part_path(path: &str, me: usize) -> String {
    format!("{path}.w{me}")
}

/// The hash of the facts given and the rules, as the state is taken up only from them.
pub fn hash_of(prog: &Program, facts: &[(String, usize, Vec<u64>)]) -> u64 {
    let mut ws = Vec::new();
    resume::shape(prog, &mut ws);
    for (n, a, rows) in facts {
        resume::text(&mut ws, n);
        ws.extend([*a as u64, super::val::hash_row(13, rows)]);
    }
    super::val::hash_row(11, &ws)
}

impl Ckpt {
    pub fn new(path: String, of: u64, workers: usize, from: u64) -> Ckpt {
        let at = std::env::var("MESH_CHECKPOINT_AT").ok().and_then(|s| s.parse().ok());
        Ckpt { path, of, workers, meet: Barrier::new(workers), all_can: Mutex::new(true), now: Mutex::new(None), last: Mutex::new((Instant::now(), Duration::ZERO, from)), at, stop: std::env::var_os("MESH_CHECKPOINT_STOP").is_some() }
    }

    /// At the start of layer `s`, before the worker starts it: every worker meets here, and writes its part where the
    /// layer is written.
    pub fn layer(&self, s: u64, cx: &mut Cx, prog: &Program, strata: u64) {
        // (a world a wall of the machine stopped holds less than its layers: what was written stays)
        let walled = super::eval::stopped();
        let can = cx.can_checkpoint() && !walled;
        if !can {
            *self.all_can.lock().unwrap() = false;
        }
        if self.meet.wait().is_leader() {
            let mut all = self.all_can.lock().unwrap();
            let (end, took, was) = *self.last.lock().unwrap();
            let due = match self.at {
                Some(k) => k == s,
                None => end.elapsed() >= took,
            };
            *self.now.lock().unwrap() = (*all && due && s > was && s < strata).then_some(s);
            *all = true;
        }
        self.meet.wait();
        let Some(s) = *self.now.lock().unwrap() else { return };
        let t0 = Instant::now();
        let me = cx.me;
        if let Err(e) = self.write_part(s, cx, prog) {
            eprintln!("checkpoint: worker {me} could not write layer {s}: {e}");
            *self.all_can.lock().unwrap() = false;
        }
        if !self.meet.wait().is_leader() {
            return;
        }
        let ok = std::mem::replace(&mut *self.all_can.lock().unwrap(), true);
        let r = if ok { self.seal(s) } else { Err(std::io::Error::other("a worker's part failed")) };
        match r {
            Ok(()) => {
                let took = t0.elapsed();
                *self.last.lock().unwrap() = (Instant::now(), took, s);
                eprintln!("checkpoint: layer {s} of {strata} written in {:.1} s", took.as_secs_f64());
                if self.stop {
                    eprintln!("checkpoint: stopped as MESH_CHECKPOINT_STOP asks");
                    std::process::exit(0);
                }
            }
            Err(e) => eprintln!("checkpoint: layer {s} not written: {e}"),
        }
    }

    fn write_part(&self, s: u64, cx: &mut Cx, prog: &Program) -> std::io::Result<()> {
        let tmp = format!("{}.tmp", part_path(&self.path, cx.me));
        let mut f = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(&tmp)?);
        let mut err = Ok(());
        let mut sum = super::image::Sum::default();
        let mut put = |ws: &[u64]| {
            if err.is_ok() {
                sum.add(ws);
                err = ws.iter().try_for_each(|w| f.write_all(&w.to_le_bytes()));
            }
        };
        let mut head = vec![PART, s, cx.gone.len() as u64];
        for g in &cx.gone {
            head.extend(match g {
                Some((n, h)) => [1, *n as u64, *h],
                None => [0, 0, 0],
            });
        }
        put(&head);
        let held = Held { founded: std::mem::take(&mut cx.founded), folded: std::mem::take(&mut cx.folded), counts: std::mem::take(&mut cx.counts), ..Default::default() };
        resume::put(prog, &Vec::new(), &[cx.sets.as_slice()], &[&held], false, &mut put, &mut Vec::new());
        (cx.founded, cx.folded, cx.counts) = (held.founded, held.folded, held.counts);
        err?;
        f.write_all(&sum.end().to_le_bytes())?;
        f.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        // (the values the rows name, once for all the workers: each naming its own held nearly all of them)
        if cx.me == 0 {
            let mut f = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(format!("{}.dict.tmp", self.path))?);
            let (mut err, mut sum) = (Ok(()), super::image::Sum::default());
            super::val::dict().put_all(&mut |ws| {
                if err.is_ok() {
                    sum.add(ws);
                    err = ws.iter().try_for_each(|w| f.write_all(&w.to_le_bytes()));
                }
            });
            err?;
            f.write_all(&sum.end().to_le_bytes())?;
            f.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        }
        Ok(())
    }

    /// The parts written made the state of layer `s`: the one before is taken out first, so that a run stopped
    /// between finds no state rather than one of two layers.
    fn seal(&self, s: u64) -> std::io::Result<()> {
        let _ = std::fs::remove_file(&self.path);
        for p in (0..self.workers).map(|me| part_path(&self.path, me)).chain([format!("{}.dict", self.path)]) {
            std::fs::rename(format!("{p}.tmp"), p)?;
        }
        let tmp = format!("{}.tmp", self.path);
        let mut f = std::fs::File::create(&tmp)?;
        for w in [MAGIC, s, self.workers as u64, self.of] {
            f.write_all(&w.to_le_bytes())?;
        }
        f.sync_all()?;
        std::fs::rename(tmp, &self.path)
    }
}

impl Ckpt {
    /// The run reached its end: its state is taken out.
    pub fn done(&self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_file(format!("{}.dict", self.path));
        for me in 0..self.workers {
            let _ = std::fs::remove_file(part_path(&self.path, me));
        }
    }
}

/// `rofl checkpoint drop F`: the state written at F taken out, the manifest, the dictionary, every worker's part and
/// what a write left half done beside them; the bytes freed. A file at F that is no state is refused, kept.
pub fn take_out(path: &str) -> Result<u64, String> {
    if let Ok(b) = std::fs::read(path) {
        if b.get(..8).map(|m| u64::from_le_bytes(m.try_into().unwrap())) != Some(MAGIC) {
            return Err(format!("{path} is not a state a run wrote; nothing taken out"));
        }
    }
    let p = std::path::Path::new(path);
    let dir = match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => std::path::Path::new("."),
    };
    let name = p.file_name().and_then(|n| n.to_str()).ok_or_else(|| format!("{path}: no file name"))?;
    let ours = |f: &str| {
        let Some(rest) = f.strip_prefix(name) else { return false };
        let rest = rest.strip_suffix(".tmp").unwrap_or(rest);
        rest.is_empty() || rest == ".dict" || rest.strip_prefix(".w").is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
    };
    let mut freed = 0;
    let mut found = false;
    for e in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten() {
        let f = e.file_name();
        let Some(f) = f.to_str() else { continue };
        if !ours(f) {
            continue;
        }
        found = true;
        let len = e.metadata().map(|m| m.len()).unwrap_or(0);
        std::fs::remove_file(e.path()).map_err(|err| format!("{}: {err}", e.path().display()))?;
        freed += len;
    }
    if !found {
        return Err(format!("no state at {path}"));
    }
    Ok(freed)
}

/// The layer the state at `path` was written at and each worker's part, where it was written by a run of these
/// facts and rules on as many workers; `Ok(None)` where there is none.
pub fn read(path: &str, prog: &Program, of: u64, workers: usize) -> Result<Option<(u64, Vec<Part>)>, String> {
    let Ok(b) = std::fs::read(path) else { return Ok(None) };
    let w: Vec<u64> = b.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let [magic, s, n, h] = w[..] else { return Err("the state is damaged".into()) };
    if magic != MAGIC {
        return Err("not a state a run wrote".into());
    }
    if h != of {
        return Err("it was written from other facts or rules".into());
    }
    if n as usize != workers {
        return Err(format!("it was written by {n} workers, this run has {workers}"));
    }
    let values = words(&format!("{path}.dict")).map_err(|e| format!("its values: {e}"))?;
    super::val::dict().define(&values);
    drop(values);
    let mut parts = Vec::with_capacity(workers);
    for me in 0..workers {
        let ws = words(&part_path(path, me)).map_err(|e| format!("worker {me}'s part: {e}"))?;
        let bad = || format!("worker {me}'s part is damaged");
        let ([magic, at, ng], rest) = ws.split_first_chunk::<3>().map(|(h, r)| (*h, r)).ok_or_else(bad)?;
        if magic != PART || at != s || ng as usize != prog.rels.len() || rest.len() < 3 * ng as usize {
            return Err(bad());
        }
        let gone = rest[..3 * ng as usize].chunks(3).map(|g| (g[0] == 1).then_some((g[1] as usize, g[2]))).collect();
        let st = resume::fit(prog, 1, resume::read(prog, &rest[3 * ng as usize..], None)?)?;
        if st.rules != (0, 0) {
            return Err("its rules are not these".into());
        }
        let (Some(sets), Some(held)) = (st.sets.into_iter().next(), st.held.into_iter().next()) else { return Err(bad()) };
        parts.push(Part { sets, held, gone });
    }
    Ok(Some((s, parts)))
}

/// The words of a file, read in pieces into a column: a state larger than the heap is read as it is written.
/// The words of the file at `path` before the sum that ends it, which is theirs.
fn words(path: &str) -> std::io::Result<Vec<u64>> {
    let mut f = std::fs::File::open(path)?;
    let n = f.metadata()?.len() as usize / 8;
    let mut out = super::spill::column(|| Vec::with_capacity(n));
    let mut b = vec![0u8; 1 << 20];
    loop {
        let k = f.read(&mut b)?;
        if k == 0 {
            break;
        }
        let mut k = k;
        while k % 8 != 0 {
            let m = f.read(&mut b[k..k + 8 - k % 8])?;
            if m == 0 {
                return Err(std::io::Error::other("the file ends inside a word"));
            }
            k += m;
        }
        out.extend(b[..k].chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())));
    }
    if out.pop() != Some(super::image::sum(&out)) {
        return Err(std::io::Error::other("the file is damaged: its bytes are not the ones written"));
    }
    Ok(out)
}

/// The tag the arrangements made again from the sets are sealed at: below layer `s`, as the rows were.
pub fn tag(s: u64) -> u64 {
    time(s, 0, 0) - 1
}
