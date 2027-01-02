//! The memory wall's watcher: `rofl::engine::MEMORY_FULL` set while the process is near the memory it may use, so an
//! evaluation stops and answers partial (`memory_exhausted`) instead of being killed. What it may use is, in order:
//! the memory limit of its cgroup (v2 `memory.max`, v1 `memory.limit_in_bytes`, the least on the way to the root) less
//! a quarter, against the cgroup's anonymous and shared memory, which is what neither a cache nor a file gives back
//! (a segment cooled to a `/tmp` of tmpfs is shared memory); else what the machine has available (Linux
//! `MemAvailable`) down to a quarter of it; else, on macOS, four fifths of the machine against this process's physical
//! footprint, what the system counts against it (twice its live heap at 493 vscode files). Siblings in the same cgroup
//! (the Node of a notebook) count against it. A limit the process was started under (`ulimit -v`, `ulimit -d`) that is
//! lower than that is the one it goes by.
//!
//! THE EDGE. The kernel kills at the limit itself, and an evaluation stops only at its next step or premise: a step
//! that takes more than the quarter left passes the wall. So the watcher keeps the largest rise it has seen between
//! two looks, and when the next such rise would reach the edge while the evaluation has not stopped, it says so and
//! ends the process itself, exit 5, before the kernel does it without a word. Under a limit of the shell the system
//! refuses the block and kills nothing: the thread it refused waits here for the same words (`end_refused`).
use rofl::engine::{MEMORY_EDGE, MEMORY_FULL, MEMORY_LIMIT, MEMORY_OWN, MEMORY_USED, MEMORY_WHOSE};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static WATCHED: AtomicBool = AtomicBool::new(false);
static REFUSED: AtomicBool = AtomicBool::new(false);

std::thread_local! { static WATCHER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

/// The system refused this thread a block: the watcher ends the process in its words. Where there is no watcher, it was
/// the watcher that was refused, or it could not speak in ten seconds, this thread ends it in fewer (`end_bare`).
pub fn end_refused() {
    if WATCHED.load(Relaxed) && !WATCHER.with(|w| w.get()) {
        REFUSED.store(true, Relaxed);
        std::thread::sleep(std::time::Duration::from_secs(10));
    }
    #[cfg(unix)]
    end_bare();
}

/// The process ended as by `end`, in words that take no block to say.
#[cfg(unix)]
fn end_bare() -> ! {
    // SAFETY: bytes that live as long as the program, to the process's own two outputs
    let say = |to: libc::c_int, words: &str| _ = unsafe { libc::write(to, words.as_ptr().cast(), words.len()) };
    let under = [(limit(libc::RLIMIT_AS), " under ulimit -v"), (limit(libc::RLIMIT_DATA), " under ulimit -d")];
    say(2, "the system refused the process a block of memory");
    under.iter().filter(|u| u.0.is_some()).for_each(|u| say(2, u.1));
    say(2, ": ");
    say(2, ENDS);
    say(2, "\n");
    let answered = crate::load::ANSWERED.load(Relaxed);
    match ANSWERS.get().copied().flatten().filter(|_| answered == 0) {
        Some(true) => say(1, "{\"ok\":true,\"partial\":true,\"rows\":[],\"vars\":[]}\n"),
        Some(false) => {
            say(1, crate::load::PARTIAL_HEAD);
            say(1, "\n(empty)\n[partial: the memory ran out before the world could stop; no answer]\n");
        }
        None => {}
    }
    // SAFETY: ends the process; nothing of it is read again
    unsafe { libc::_exit(if answered == 1 { 0 } else { crate::load::PARTIAL }) }
}

/// What a process says last that the memory ran out for.
pub const ENDS: &str = "the process ends here";

/// What `watch` was told of the answers.
static ANSWERS: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();

/// The process ended without an answer, or with those it has given: `met` is the wall, `why` how it was met. Said once.
fn end(met: &str, why: &str) -> ! {
    static SAID: AtomicBool = AtomicBool::new(false);
    while SAID.swap(true, Relaxed) {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    let answered = crate::load::ANSWERED.load(Relaxed);
    if answered > 0 {
        eprintln!("{met}; the answers above are all there are{}, and the memory ran out after them, while the world was being kept: it is not kept, the next run evaluates it again", if answered == 2 { " (partial, as they say)" } else { "" });
        std::process::exit(if answered == 2 { crate::load::PARTIAL } else { 0 });
    }
    eprintln!("{met}; {why}: {ENDS}, without an answer");
    if let Some(p) = rofl::phase::said() { eprintln!("{p}"); }
    if let Some(n) = crate::load::narrowing() { eprintln!("{n}"); }
    match ANSWERS.get().copied().flatten() {
        Some(true) => println!("{}", serde_json::json!({ "ok": true, "vars": [], "rows": [], "partial": true })),
        Some(false) => println!("{}\n(empty)\n[partial: the memory ran out before the world could stop; no answer]", crate::load::PARTIAL_HEAD),
        None => {}
    }
    std::process::exit(crate::load::PARTIAL);
}

/// A panic by a thread the system would not make (its stack is memory too), or by a worker whose peer was that thread:
/// the process ends as at the memory it may use. `said` is the panic's text.
pub fn thread_refused(said: &str) {
    if ["failed to spawn thread", "Failed to recv buzzer", "Failed to send buzzer", "no thread for the workers", "failed to allocate an alternative stack"].iter().any(|m| said.starts_with(m)) {
        let whose = MEMORY_WHOSE.lock().map(|w| w.clone()).unwrap_or_default();
        end(&format!("the system refused the process one more thread{}{whose}", if whose.is_empty() { "" } else { ", under " }), "fewer workers take less (ROFL_JOBS=1)");
    }
}

const RESERVE_MIN: i64 = 256 << 20;

/// The limit is this process's alone (`ulimit`): the end of another process gives it nothing.
static ALONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn whose(w: String) {
    *MEMORY_WHOSE.lock().unwrap() = w;
}

/// Used, may-use, the edge where the system takes the memory back by killing, and what of the used is this
/// process's own, in bytes, as measured now.
type Measure = Box<dyn Fn() -> Option<(i64, i64, i64, i64)> + Send>;

fn read(p: &str) -> Option<String> {
    std::fs::read_to_string(p).ok()
}

/// The sum of the keys of the cgroup's `memory.stat`, each of which it must hold.
fn stat(dir: &str, keys: &[&str]) -> Option<i64> {
    let text = read(&format!("{dir}/memory.stat"))?;
    keys.iter().map(|k| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(' ')?.trim().parse::<i64>().ok())).sum()
}

/// The cgroup directory holding the least memory limit above this process, with the limit.
fn cgroup() -> Option<(String, i64, bool)> {
    let own = read("/proc/self/cgroup")?;
    let (root, path, v2) = own.lines().find_map(|l| {
        let mut f = l.splitn(3, ':');
        let (_, ctl, path) = (f.next()?, f.next()?, f.next()?);
        if ctl.split(',').any(|c| c == "memory") {
            Some(("/sys/fs/cgroup/memory", path, false))
        } else if ctl.is_empty() && std::path::Path::new("/sys/fs/cgroup/cgroup.controllers").exists() {
            Some(("/sys/fs/cgroup", path, true))
        } else {
            None
        }
    })?;
    let mut dir = format!("{root}{}", path.trim_end_matches('/'));
    let mut best: Option<(String, i64)> = None;
    loop {
        let limit = read(&format!("{dir}/{}", if v2 { "memory.max" } else { "memory.limit_in_bytes" })).and_then(|t| t.trim().parse::<i64>().ok());
        if let Some(l) = limit.filter(|l| *l < 1 << 60) {
            if best.as_ref().is_none_or(|(_, b)| l < *b) {
                best = Some((dir.clone(), l));
            }
        }
        if dir.len() <= root.len() {
            break;
        }
        dir.truncate(dir.rfind('/').unwrap_or(root.len()).max(root.len()));
    }
    best.map(|(d, l)| (d, l, v2))
}

/// This process's anonymous and shared memory, resident or swapped out (Linux).
fn own() -> i64 {
    let Some(text) = read("/proc/self/status") else { return 0 };
    ["RssAnon:", "RssShmem:", "VmSwap:"].iter().filter_map(|k| text.lines().find_map(|l| l.strip_prefix(k)?.trim().strip_suffix("kB")?.trim().parse::<i64>().ok())).sum::<i64>() << 10
}

fn meminfo(key: &str) -> Option<i64> {
    read("/proc/meminfo")?.lines().find_map(|l| l.strip_prefix(key)?.trim().strip_suffix("kB")?.trim().parse::<i64>().ok().map(|k| k << 10))
}

#[cfg(target_os = "macos")]
fn machine() -> Option<i64> {
    let (mut n, mut len) = (0i64, std::mem::size_of::<i64>());
    let ok = unsafe { libc::sysctlbyname(c"hw.memsize".as_ptr(), &mut n as *mut i64 as *mut libc::c_void, &mut len, std::ptr::null_mut(), 0) };
    (ok == 0).then_some(n)
}

/// What the system counts against this process: its physical footprint.
#[cfg(target_os = "macos")]
fn footprint() -> Option<i64> {
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    let ok = unsafe { libc::proc_pid_rusage(std::process::id() as i32, libc::RUSAGE_INFO_V2, &mut info as *mut _ as *mut libc::rusage_info_t) };
    (ok == 0).then_some(info.ri_phys_footprint as i64)
}

#[cfg(not(target_os = "macos"))]
fn machine() -> Option<i64> {
    None
}

#[cfg(not(target_os = "macos"))]
fn footprint() -> Option<i64> {
    None
}

/// What this process alone holds that the system counts against it: its physical footprint (macOS), its anonymous
/// and shared memory (Linux), resident or swapped out. A page of a file mapped shared, a spilled column's, is neither.
fn own_footprint() -> Option<i64> {
    footprint().or_else(|| Some(own()).filter(|&b| b > 0))
}

/// THE BUDGET FORCED (`ROFL_MEMORY=2G`): the memory this process may use is that, against what it alone holds,
/// whatever the machine or its container has; the edge where the system kills stays the system's. So the spill (and
/// any wall) is met on any machine, as a test and a small box need.
fn forced() -> Option<Measure> {
    let budget = rofl::engine::parse_bytes(&std::env::var("ROFL_MEMORY").ok()?).filter(|&b| b > 0)?;
    own_footprint()?;
    whose(format!("the budget ROFL_MEMORY gives this process ({})", if budget < 1 << 30 { format!("{} MB", budget >> 20) } else { crate::load::gb(budget) }));
    let sys = system();
    Some(Box::new(move || {
        let u = own_footprint()?;
        let edge = sys.as_ref().and_then(|m| m()).map_or(i64::MAX, |(used, _, edge, mine)| edge - (used - mine).max(0));
        Some((u, budget, edge.max(budget), u))
    }))
}

fn measure() -> Option<Measure> {
    forced().or_else(|| {
        let sys = system();
        let limit = sys.as_ref().and_then(|m| m()).map_or(i64::MAX, |x| x.2);
        started_under(limit).or(sys)
    })
}

/// A limit of this process (`getrlimit`), where it has one.
#[cfg(unix)]
pub fn limit(what: Resource) -> Option<i64> {
    let mut l: libc::rlimit = unsafe { std::mem::zeroed() };
    // SAFETY: a zeroed rlimit written by the call
    (unsafe { libc::getrlimit(what, &mut l) } == 0 && l.rlim_cur != libc::RLIM_INFINITY).then(|| i64::try_from(l.rlim_cur).unwrap_or(i64::MAX))
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
type Resource = libc::__rlimit_resource_t;
#[cfg(all(unix, not(all(target_os = "linux", target_env = "gnu"))))]
type Resource = libc::c_int;

/// The limit this process was started under, where it is lower than `than`: of its address space (RLIMIT_AS) or its
/// data (RLIMIT_DATA), the lower. Past it an allocation fails and the process aborts. Against it counts what is mapped
/// or what is held; a file mapped, a column put on disk among them, counts against the first and not the second. What
/// the allocator has mapped and not touched it gives out before it maps more, so it counts only where
/// half the limit is held and all but a tenth of it mapped. On macOS, which keeps the limit and does not enforce it, the footprint.
#[cfg(unix)]
fn started_under(than: i64) -> Option<Measure> {
    let (limit, space) = [(limit(libc::RLIMIT_AS), true), (limit(libc::RLIMIT_DATA), false)].into_iter().filter_map(|(l, s)| Some((l?, s))).min_by_key(|x| x.0)?;
    if limit >= than {
        return None;
    }
    let used = move || match footprint() {
        Some(u) => Some(u),
        None => {
            let text = read("/proc/self/status")?;
            let kb = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.trim().strip_suffix("kB")?.trim().parse::<i64>().ok());
            let anon = kb("RssAnon:")? << 10;
            let data = kb("VmData:")? << 10;
            if !space {
                return Some(if anon > limit / 2 && data > limit / 10 * 9 { data } else { anon });
            }
            let mapped = kb("VmSize:")? << 10;
            let held = mapped - (data - anon).max(0);
            Some(if held > limit / 2 && mapped > limit / 10 * 9 { mapped } else { held })
        }
    };
    used()?;
    ALONE.store(true, Relaxed);
    whose(format!("the limit this process was started under (ulimit {}, {})", if space { "-v" } else { "-d" }, crate::load::gb(limit)));
    let may = limit - (limit / 4).max(RESERVE_MIN.min(limit / 2));
    Some(Box::new(move || used().map(|u| (u, may, limit, u))))
}

#[cfg(not(unix))]
fn started_under(_: i64) -> Option<Measure> {
    None
}

fn system() -> Option<Measure> {
    if let Some((dir, limit, v2)) = cgroup() {
        let keys: &[&str] = if v2 { &["anon", "shmem"] } else { &["total_rss", "total_shmem"] };
        stat(&dir, keys)?;
        let may = limit - (limit / 4).max(RESERVE_MIN.min(limit / 2));
        whose(format!("the memory limit of this container (cgroup {dir}, {}), which every process in it shares,", crate::load::gb(limit)));
        return Some(Box::new(move || stat(&dir, keys).map(|u| (u, may, limit, own()))));
    }
    if let (Some(_), Some(total)) = (meminfo("MemAvailable:"), meminfo("MemTotal:")) {
        let reserve = (total / 4).max(RESERVE_MIN);
        whose(format!("the memory of this machine ({}), which every process on it shares,", crate::load::gb(total)));
        return Some(Box::new(move || meminfo("MemAvailable:").map(|a| (total - a, total - reserve, total, own()))));
    }
    let total = machine()?;
    footprint()?;
    whose(format!("the share of this machine's memory ({}) one process may hold", crate::load::gb(total)));
    Some(Box::new(move || footprint().map(|u| (u, total / 5 * 4, total, u))))
}

/// Starts the watcher; without a measure there is no wall, as before. `answers`: whether stdout carries a question
/// verb's answers, and in JSON, so that a process ended at the edge leaves a partial answer there.
pub fn watch(answers: Option<bool>) {
    let _ = ANSWERS.set(answers);
    let Some(m) = measure() else { return };
    WATCHED.store(true, Relaxed);
    // (a world that starts past its wall knows it from its first round)
    if let Some((used, may, _, _)) = m() {
        MEMORY_FULL.store(used >= may, Relaxed);
    }
    let watcher = std::thread::Builder::new().spawn(move || {
        WATCHER.with(|w| w.set(true));
        let (mut last, mut leap, mut held) = (i64::MAX, 0i64, true);
        loop {
            rofl::phase::look();
            if let Some((used, may, edge, mine)) = m() {
                // (what is freed is held while the process is well under what it may use, and given back near it)
                if held != (used < may / 8 * 7) {
                    held = !held;
                    crate::hold_freed(held);
                }
                leap = leap.max(used - last);
                last = used;
                MEMORY_USED.store(used, Relaxed);
                MEMORY_LIMIT.store(may, Relaxed);
                MEMORY_EDGE.store(edge, Relaxed);
                MEMORY_OWN.store(mine, Relaxed);
                MEMORY_FULL.store(used >= may, Relaxed);
                if answers.is_some() && used >= may / 8 * 7 && !ALONE.load(Relaxed) { crate::kept::lower_oldest(); }
                let refused = REFUSED.load(Relaxed);
                if refused || used >= may && used + leap >= edge {
                    let gb = crate::load::gb;
                    end(&rofl::engine::memory_said(), &if refused {
                        "the system refused the process more memory before the world could stop".to_string()
                    } else {
                        format!("the world did not stop before the edge where the system kills it ({}, rising up to {} between two looks)", gb(edge), gb(leap))
                    });
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(rofl::engine::watch_every_ms()));
        }
    });
    if let Err(e) = watcher {
        eprintln!("{} has no room for one more thread ({e}): nothing was read", MEMORY_WHOSE.lock().unwrap());
        std::process::exit(crate::load::PARTIAL);
    }
}
