//! The memory wall's watcher: `rofl::engine::MEMORY_FULL` set while the process is near the memory it may use, so an
//! evaluation stops and answers partial (`memory_exhausted`) instead of being killed. What it may use is, in order:
//! the memory limit of its cgroup (v2 `memory.max`, v1 `memory.limit_in_bytes`, the least on the way to the root) less
//! a quarter, against the cgroup's anonymous and shared memory, which is what neither a cache nor a file gives back
//! (a segment cooled to a `/tmp` of tmpfs is shared memory); else what the machine has available (Linux
//! `MemAvailable`) down to a quarter of it; else, on macOS, four fifths of the machine against this process's physical
//! footprint, what the system counts against it (twice its live heap at 493 vscode files). Siblings in the same cgroup
//! (the Node of a notebook) count against it.
//!
//! THE EDGE. The kernel kills at the limit itself, and an evaluation stops only at its next step or premise: a step
//! that takes more than the quarter left passes the wall. So the watcher keeps the largest rise it has seen between
//! two looks, and when the next such rise would reach the edge while the evaluation has not stopped, it says so and
//! ends the process itself, exit 5, before the kernel does it without a word.
use rofl::engine::{MEMORY_EDGE, MEMORY_FULL, MEMORY_LIMIT, MEMORY_OWN, MEMORY_USED, MEMORY_WHOSE};
use std::sync::atomic::Ordering::Relaxed;

const RESERVE_MIN: i64 = 256 << 20;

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
    let _ = MEMORY_WHOSE.set(format!("the budget ROFL_MEMORY gives this process ({})", if budget < 1 << 30 { format!("{} MB", budget >> 20) } else { crate::load::gb(budget) }));
    let sys = system();
    Some(Box::new(move || {
        let u = own_footprint()?;
        let edge = sys.as_ref().and_then(|m| m()).map_or(i64::MAX, |(used, _, edge, mine)| edge - (used - mine).max(0));
        Some((u, budget, edge.max(budget), u))
    }))
}

fn measure() -> Option<Measure> {
    forced().or_else(system)
}

fn system() -> Option<Measure> {
    if let Some((dir, limit, v2)) = cgroup() {
        let keys: &[&str] = if v2 { &["anon", "shmem"] } else { &["total_rss", "total_shmem"] };
        stat(&dir, keys)?;
        let may = limit - (limit / 4).max(RESERVE_MIN.min(limit / 2));
        let _ = MEMORY_WHOSE.set(format!("the memory limit of this container (cgroup {dir}, {}), which every process in it shares,", crate::load::gb(limit)));
        return Some(Box::new(move || stat(&dir, keys).map(|u| (u, may, limit, own()))));
    }
    if let (Some(_), Some(total)) = (meminfo("MemAvailable:"), meminfo("MemTotal:")) {
        let reserve = (total / 4).max(RESERVE_MIN);
        let _ = MEMORY_WHOSE.set(format!("the memory of this machine ({}), which every process on it shares,", crate::load::gb(total)));
        return Some(Box::new(move || meminfo("MemAvailable:").map(|a| (total - a, total - reserve, total, own()))));
    }
    let total = machine()?;
    footprint()?;
    let _ = MEMORY_WHOSE.set(format!("the share of this machine's memory ({}) one process may hold", crate::load::gb(total)));
    Some(Box::new(move || footprint().map(|u| (u, total / 5 * 4, total, u))))
}

/// Whether this process, or what shares its memory, is near what it may use.
pub fn near() -> bool {
    let (used, may) = (MEMORY_USED.load(Relaxed), MEMORY_LIMIT.load(Relaxed));
    may > 0 && used >= may / 8 * 7
}

/// Starts the watcher; without a measure there is no wall, as before. `answers`: whether stdout carries a question
/// verb's answers, and in JSON, so that a process ended at the edge leaves a partial answer there.
pub fn watch(answers: Option<bool>) {
    let Some(m) = measure() else { return };
    std::thread::spawn(move || {
        let (mut last, mut leap, mut held) = (i64::MAX, 0i64, true);
        loop {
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
                if used >= may && used + leap >= edge {
                    let gb = crate::load::gb;
                    let answered = crate::load::ANSWERED.load(Relaxed);
                    if answered > 0 {
                        eprintln!("{}; the answers above are all there are{}, and the memory ran out after them, while the world was being kept: it is not kept, the next run evaluates it again", rofl::engine::memory_said(), if answered == 2 { " (partial, as they say)" } else { "" });
                        std::process::exit(if answered == 2 { crate::load::PARTIAL } else { 0 });
                    }
                    eprintln!("{}; the world did not stop before the edge where the system kills it ({}, rising up to {} between two looks): the process ends here, without an answer", rofl::engine::memory_said(), gb(edge), gb(leap));
                    if let Some(n) = crate::load::narrowing() { eprintln!("{n}"); }
                    match answers {
                        Some(true) => println!("{}", serde_json::json!({ "ok": true, "vars": [], "rows": [], "partial": true })),
                        Some(false) => println!("{}\n(empty)\n[partial: the memory ran out before the world could stop; no answer]", crate::load::PARTIAL_HEAD),
                        None => {}
                    }
                    std::process::exit(crate::load::PARTIAL);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(rofl::engine::watch_every_ms()));
        }
    });
}
