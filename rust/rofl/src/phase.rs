//! WHERE THE TIME AND THE MEMORY OF A RUN WENT, BY PHASE: what a scanner took (`scan`), the files or the kept world read
//! and the rules planned (`open`), the fixpoint (`evaluate`), the rows written to be asked again (`keep`), and the
//! answers told (`answer`). Of each its time, the most that was resident in it and the most the heap held: the two are
//! not one number (a vector's room never written is in the heap and not resident, a kept file mapped is resident and
//! not in the heap). `rofl load` and the question verbs say it on stderr (`peak:`), a live world of each edit.
//!
//! The heap's peak is the allocator's own count (`HEAP_PEAK`), set back as a phase begins. The resident peak is what
//! the system counted where the phase raised the process's own record, and else what the memory watcher saw.
use crate::engine::{HEAP_LIVE, HEAP_PEAK};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Scan, Open, Evaluate, Keep, Answer }

const NAMES: [&str; 5] = ["scan", "open", "evaluate", "keep", "answer"];

/// A run that held less than this and took less time says nothing.
const SAID_FROM: i64 = 512 << 20;
const SAID_AFTER: f64 = 10.0;

#[derive(Clone, Copy, Default)]
struct Part {
    secs: f64,
    resident: i64,
    heap: i64,
}

pub struct Run {
    now: Phase,
    /// when it began; none of a process that tells no phases
    since: Option<Instant>,
    /// the process's resident record as it began
    record: i64,
    parts: [Part; 5],
    /// the most a scanner held, a process of its own, where that is more than this one ever did
    scanner: i64,
}

static RUN: Mutex<Run> = Mutex::new(Run { now: Phase::Open, since: None, record: 0, parts: [Part { secs: 0.0, resident: 0, heap: 0 }; 5], scanner: 0 });

/// The process that keeps the world behind the answer, where one was left to.
pub static KEEPER: AtomicU32 = AtomicU32::new(0);

/// The run held as it is, over a fork: the child's copy is then no other thread's.
pub fn hold() -> MutexGuard<'static, Run> {
    RUN.lock().unwrap_or_else(|e| e.into_inner())
}

/// The process tells its phases from now on, `p` the first; what was told before is left out.
pub fn begin(p: Phase) {
    let mut r = hold();
    r.parts = Default::default();
    r.scanner = 0;
    r.start(p);
}

/// This process writes the world behind the answer from now on: whether the run it was left by says its phases.
pub fn behind() -> bool {
    let told = {
        let mut r = hold();
        r.close();
        r.worth_a_line()
    };
    begin(Phase::Keep);
    told
}

/// The phase is `p` from now on; the one it was before.
pub fn enter(p: Phase) -> Phase {
    let mut r = hold();
    let was = r.now;
    if r.since.is_some() {
        r.close();
        r.start(p);
    }
    was
}

/// What is resident now, seen by the memory watcher between two phases.
pub fn look() {
    if let Ok(mut r) = RUN.try_lock() {
        if r.since.is_some() {
            r.see(resident());
        }
    }
}

impl Run {
    fn see(&mut self, resident: i64) {
        let p = &mut self.parts[self.now as usize];
        p.resident = p.resident.max(resident);
    }

    fn start(&mut self, p: Phase) {
        self.now = p;
        self.since = Some(Instant::now());
        self.record = record();
        HEAP_PEAK.store(HEAP_LIVE.load(Relaxed) as i64, Relaxed);
        self.see(resident());
    }

    fn close(&mut self) {
        let Some(t) = self.since else { return };
        let top = record();
        self.see(if top > self.record { top } else { resident() });
        let p = &mut self.parts[self.now as usize];
        p.secs += t.elapsed().as_secs_f64();
        p.heap = p.heap.max(HEAP_PEAK.load(Relaxed));
        if self.now == Phase::Scan {
            self.scanner = self.scanner.max(scanners()).max(0);
            // (a process started from this one is counted from what this one held)
            if self.scanner <= top { self.scanner = 0 }
        }
    }

    fn list(&self) -> String {
        let told = |(i, p): (usize, &Part)| {
            let scanner = if i == Phase::Scan as usize && self.scanner > 0 { format!(", its scanner {} MB", self.scanner >> 20) } else { String::new() };
            (p.secs > 0.0).then(|| format!("{} {:.1} s, {}{scanner}", NAMES[i], p.secs, held(p.resident, p.heap)))
        };
        self.parts.iter().enumerate().filter_map(told).collect::<Vec<_>>().join("; ")
    }

    fn worth_a_line(&self) -> bool {
        self.most(|p| p.resident).0.max(self.most(|p| p.heap).0).max(self.scanner) >= SAID_FROM || self.parts.iter().map(|p| p.secs).sum::<f64>() >= SAID_AFTER
    }

    fn most(&self, of: fn(&Part) -> i64) -> (i64, &'static str) {
        let i = (0..NAMES.len()).max_by_key(|&i| of(&self.parts[i])).unwrap_or(0);
        (of(&self.parts[i]), NAMES[i])
    }
}

/// Memory as it is told: resident and heap apart, each where the system or the allocator counts it.
pub fn held(resident: i64, heap: i64) -> String {
    let one = |b: i64, what: &str| (b > 0).then(|| format!("{} MB {what}", b >> 20));
    [one(resident, "resident"), one(heap, "heap")].into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// `peak:` of the run so far, where it held or took enough to be said.
pub fn said() -> Option<String> {
    let mut r = RUN.try_lock().ok()?;
    let now = r.now;
    r.close();
    r.start(now);
    if !r.worth_a_line() {
        return None;
    }
    let ((resident, at), (heap, heap_at)) = (r.most(|p| p.resident), r.most(|p| p.heap));
    let at = if at == heap_at { format!("{} in {at}", held(resident, heap)) } else { format!("{} in {at}, {} in {heap_at}", held(resident, 0), held(0, heap)) };
    let scanner = if r.scanner > resident { format!("; the scanner {} MB", r.scanner >> 20) } else { String::new() };
    let keeper = match KEEPER.load(Relaxed) {
        0 => String::new(),
        pid => format!("; keep goes on behind the answer in process {pid}, its time and peak a line of runs.jsonl"),
    };
    Some(format!("peak: {at}{scanner}. By phase: {}{keeper}", r.list()))
}

/// The phases since they were last taken, which begin anew at `p`: what an edit of a live world took.
pub fn taken(p: Phase) -> String {
    let said = {
        let mut r = hold();
        r.close();
        r.list()
    };
    begin(p);
    said
}

/// What this process holds now: resident, and its heap.
pub fn now() -> (i64, i64) {
    (resident(), HEAP_LIVE.load(Relaxed) as i64)
}

/// What the writer left behind an answer took, a line of `runs.jsonl` as a run's end is: where the run it was left by
/// said `peak:` (`told`, of `behind`), or the writing alone is worth it.
pub fn kept_behind(kept: &str, told: bool) {
    let mut r = hold();
    r.close();
    let p = r.parts[Phase::Keep as usize];
    if told || r.worth_a_line() {
        crate::mesh::series::line(&serde_json::json!({ "kept": kept, "pid": std::process::id(), "seconds": (p.secs * 100.0).round() / 100.0, "peak_rss_mb": p.resident >> 20, "peak_heap_mb": p.heap >> 20 }).to_string());
    }
}

#[cfg(target_os = "linux")]
fn resident() -> i64 {
    let pages = std::fs::read_to_string("/proc/self/statm").ok().and_then(|t| t.split(' ').nth(1)?.parse::<i64>().ok()).unwrap_or(0);
    // SAFETY: a constant of the system
    pages * unsafe { libc::sysconf(libc::_SC_PAGESIZE) }
}

/// The most this process was resident. (Not `getrusage` here: it counts what the process that started this one held.)
#[cfg(target_os = "linux")]
fn record() -> i64 {
    std::fs::read_to_string("/proc/self/status").ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix("VmHWM:")?.trim().strip_suffix("kB")?.trim().parse::<i64>().ok())).unwrap_or(0) << 10
}

#[cfg(target_os = "macos")]
fn resident() -> i64 {
    // SAFETY: a zeroed struct the call writes
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    let ok = unsafe { libc::proc_pid_rusage(std::process::id() as i32, libc::RUSAGE_INFO_V2, &mut info as *mut _ as *mut libc::rusage_info_t) };
    if ok == 0 { info.ri_resident_size as i64 } else { 0 }
}

#[cfg(target_os = "macos")]
fn record() -> i64 {
    usage(libc::RUSAGE_SELF)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn resident() -> i64 {
    0
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn record() -> i64 {
    0
}

#[cfg(unix)]
fn usage(whose: libc::c_int) -> i64 {
    // SAFETY: getrusage writes the struct it is given and reads nothing else
    let mut u: libc::rusage = unsafe { std::mem::zeroed() };
    if unsafe { libc::getrusage(whose, &mut u) } != 0 {
        return 0;
    }
    u.ru_maxrss as i64 * if cfg!(target_os = "macos") { 1 } else { 1024 }
}

/// The most a process this one started and waited for was resident.
fn scanners() -> i64 {
    #[cfg(unix)]
    return usage(libc::RUSAGE_CHILDREN);
    #[cfg(not(unix))]
    0
}
