//! `rofl load --seed SEED.json`: reads a seed, evaluates, prints
//! `canonicalState` on stdout; with `--bytes` the per-phase timing and the
//! measurements on stderr.
use mimalloc::MiMalloc;
use std::alloc::{GlobalAlloc, Layout};
use std::io::Read;
use std::sync::atomic::Ordering;

/// LIVE BYTES, measured by the allocator rather than estimated from
/// capacities. It is the reading directly comparable to node's `heapUsed`
/// after a collection, which is what `bench/mem_census.ts` reports on the JS
/// side — the two instruments then differ only in what they cannot see
/// (node's own object headers and the collector's slack, and this one's
/// allocator bookkeeping).
struct Counting;
pub(crate) use rofl::engine::HEAP_LIVE as LIVE;

/// What this thread allocated and freed since it last told `LIVE`: one counter written by every thread at every
/// allocation is a cache line the threads of a round fight over, so each tells it only past `SLACK` bytes.
const SLACK: isize = 1 << 16;
thread_local! {
    static OWN: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}

fn count(n: isize) {
    let told = OWN.try_with(|c| {
        let v = c.get() + n;
        if v.abs() < SLACK {
            c.set(v);
            0
        } else {
            c.set(0);
            v
        }
    });
    match told {
        Ok(0) => {}
        Ok(v) => {
            let now = LIVE.fetch_add(v, Ordering::Relaxed) + v;
            rofl::engine::HEAP_PEAK.fetch_max(now as i64, Ordering::Relaxed);
        }
        Err(_) => {
            LIVE.fetch_add(n, Ordering::Relaxed);
        }
    }
}

/// LARGE BLOCKS (`rofl::engine::DATA_ON_DISK`): a block of a megabyte or more is mapped by itself, so that its pages
/// are its own. Until the memory wall is met it is the heap's (anonymous); met, every large block of a column (written
/// at its end, read after: `rofl::arena::appending`) is written to a file of the temporary directory and that file
/// mapped shared at the same address, and every one made since is such a file: the pointers into it hold, and its pages
/// are the system's to write back, drop and read again. A table written anywhere stays in the heap: its pages, written
/// back and written again, made vscode/src/vs/platform a hundred times slower. A file's space is taken whole, so a full
/// disk leaves a block in the heap instead of failing a write into it.
#[cfg(unix)]
mod large {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    /// The blocks by address: their length, whether a file holds them, and whether they are a column's
    /// (`rofl::arena::appending`), which alone goes on disk.
    static BLOCKS: std::sync::Mutex<std::collections::BTreeMap<usize, (usize, bool, bool)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

    /// The least block mapped by itself, and where memory matters (`rofl::engine::memory_matters`).
    pub const LARGE: usize = 1 << 20;
    const LEAST: usize = LARGE / 4;

    /// THE SPILL'S SMALLER COLUMNS (`rofl::engine::spill_min`): with the data on disk, a column of `SPILL_MIN` bytes
    /// or more is a block too, so that a world of many relations, each column under a megabyte, still leaves the
    /// heap. `SMALL` is set once such a block is made: from then on a block smaller than `LARGE` is looked for when
    /// freed. Both are set before the allocator reads them (`init`): a lookup of the environment allocates.
    static SPILL_MIN: AtomicUsize = AtomicUsize::new(LARGE);
    static SMALL: AtomicBool = AtomicBool::new(false);

    pub fn init() {
        SPILL_MIN.store(rofl::engine::spill_min().min(LARGE), Ordering::Relaxed);
        let _ = rofl::engine::spill_dir();
        let _ = rofl::engine::spill_reserve();
        if let Some(n) = std::env::var("ROFL_SPILL_FILES").ok().and_then(|v| v.parse::<usize>().ok()) {
            FILES_LEFT.store(n.min(usize::MAX - 1), Ordering::Relaxed);
        }
    }

    fn blocks() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<usize, (usize, bool, bool)>> {
        BLOCKS.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn takes(size: usize, align: usize) -> bool {
        align <= 4096 && (size >= LARGE || size >= LEAST && rofl::engine::memory_matters())
    }

    /// Whether a block of `size` made now is a column that goes on disk although under `LARGE`.
    pub fn spills(size: usize, align: usize) -> bool {
        size >= SPILL_MIN.load(Ordering::Relaxed) && align <= 4096 && rofl::arena::to_disk()
    }

    /// The least size a block of this allocator may have: what a free below it never looks up.
    pub fn floor() -> usize {
        if SMALL.load(Ordering::Relaxed) { SPILL_MIN.load(Ordering::Relaxed).min(LEAST) } else { LEAST }
    }

    /// A file of `len` bytes, its space taken, unlinked: its descriptor. None, and the disk said full, where the
    /// space cannot be taken or taking it would leave less than the spill's reserve free: a page of a file mapped
    /// whose space was never taken is a SIGBUS when the disk fills, the process killed without a word.
    unsafe fn file(len: usize) -> Option<i32> {
        use std::os::unix::ffi::OsStrExt;
        static N: AtomicUsize = AtomicUsize::new(0);
        let full = || {
            rofl::engine::SPILL_DISK_FULL.store(true, Ordering::Relaxed);
            None
        };
        let dir = rofl::engine::spill_dir();
        // a file that never has a name: a kill between a file's making and its unlinking would leave it
        #[cfg(target_os = "linux")]
        let mut fd = libc::open(std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?.as_ptr(), libc::O_RDWR | libc::O_TMPFILE | libc::O_CLOEXEC, 0o600);
        #[cfg(not(target_os = "linux"))]
        let mut fd = -1;
        if fd < 0 {
            let path = dir.join(format!("rofl-block-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
            let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
            fd = libc::open(c.as_ptr(), libc::O_RDWR | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC, 0o600);
            if fd < 0 {
                return full();
            }
            libc::unlink(c.as_ptr());
        }
        let mut st: libc::statvfs = std::mem::zeroed();
        let free = if libc::fstatvfs(fd, &mut st) == 0 { st.f_bavail as u64 * st.f_frsize as u64 } else { u64::MAX };
        if (free < len as u64 + rofl::engine::spill_reserve() && !rofl::engine::way_for(len as u64)) || brk_disk_full() {
            libc::close(fd);
            return full();
        }
        #[cfg(target_os = "linux")]
        let sized = libc::posix_fallocate(fd, 0, len as libc::off_t) == 0;
        #[cfg(target_os = "macos")]
        let sized = {
            let mut fs = libc::fstore_t { fst_flags: libc::F_ALLOCATEALL, fst_posmode: libc::F_PEOFPOSMODE, fst_offset: 0, fst_length: len as libc::off_t, fst_bytesalloc: 0 };
            libc::fcntl(fd, libc::F_PREALLOCATE, &mut fs) != -1 && libc::ftruncate(fd, len as libc::off_t) == 0
        };
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let sized = libc::ftruncate(fd, len as libc::off_t) == 0;
        if !sized {
            libc::close(fd);
            return full();
        }
        Some(fd)
    }

    /// A planted full disk, for the test of the spill's last wall: `ROFL_SPILL_FILES=n` lets n spill files be made.
    static FILES_LEFT: AtomicUsize = AtomicUsize::new(usize::MAX);

    fn brk_disk_full() -> bool {
        let mut n = FILES_LEFT.load(Ordering::Relaxed);
        while n != usize::MAX {
            if n == 0 {
                return true;
            }
            match FILES_LEFT.compare_exchange(n, n - 1, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return false,
                Err(m) => n = m,
            }
        }
        false
    }

    fn spilled(len: usize) {
        use std::sync::atomic::Ordering::Relaxed;
        rofl::engine::SPILL_WRITTEN.fetch_add(len as u64, Relaxed);
        let now = rofl::engine::SPILL_HELD.fetch_add(len as i64, Relaxed) + len as i64;
        rofl::engine::SPILL_PEAK.fetch_max(now, Relaxed);
    }

    pub unsafe fn alloc(size: usize) -> *mut u8 {
        let len = size.next_multiple_of(4096);
        let column = rofl::arena::appending();
        let fd = if rofl::arena::to_disk() { file(len) } else { None };
        let p = match fd {
            Some(fd) => {
                let p = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, fd, 0);
                libc::close(fd);
                p
            }
            None => libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON, -1, 0),
        };
        if p == libc::MAP_FAILED {
            return std::ptr::null_mut();
        }
        #[cfg(target_os = "linux")]
        if fd.is_none() {
            libc::madvise(p, len, libc::MADV_HUGEPAGE);
        }
        if fd.is_some() {
            spilled(len);
        }
        if size < LEAST {
            SMALL.store(true, Ordering::Relaxed);
        }
        blocks().insert(p as usize, (len, fd.is_some(), column));
        p as *mut u8
    }

    /// Whether `p` is a block, let go if so.
    pub unsafe fn free(p: *mut u8) -> bool {
        let Some((len, disk, _)) = blocks().remove(&(p as usize)) else { return false };
        libc::munmap(p as *mut libc::c_void, len);
        if disk {
            rofl::engine::SPILL_HELD.fetch_sub(len as i64, Ordering::Relaxed);
        }
        true
    }

    /// Whether `p` is a large block a file holds.
    pub fn on_disk(p: *const u8) -> bool {
        blocks().get(&(p as usize)).is_some_and(|e| e.1)
    }

    /// The length of the block at `p`, if it is one.
    pub fn len(p: *mut u8) -> Option<usize> {
        blocks().get(&(p as usize)).map(|e| e.0)
    }

    /// A block of the heap grown in place where the system can (Linux), else None.
    #[cfg(target_os = "linux")]
    pub unsafe fn grow(p: *mut u8, n: usize) -> Option<*mut u8> {
        let mut b = blocks();
        let &(len, false, column) = b.get(&(p as usize))? else { return None };
        let to = n.next_multiple_of(4096);
        let q = libc::mremap(p as *mut libc::c_void, len, to, libc::MREMAP_MAYMOVE);
        if q == libc::MAP_FAILED {
            return None;
        }
        b.remove(&(p as usize));
        b.insert(q as usize, (to, false, column));
        Some(q as *mut u8)
    }
    #[cfg(not(target_os = "linux"))]
    pub unsafe fn grow(_: *mut u8, _: usize) -> Option<*mut u8> {
        None
    }

    /// Every column's large block of the heap written to a file and the file mapped where it lay: the bytes that left
    /// the heap.
    pub fn to_disk() -> usize {
        let (mut moved, mut from) = (0, 0);
        loop {
            // (the file is had with the blocks let go: making way for it allocates and frees)
            let next = blocks().range(from..).find(|(_, e)| !e.1 && e.2).map(|(&p, e)| (p, e.0));
            let Some((p, len)) = next else { break };
            from = p + 1;
            // SAFETY: a descriptor closed below
            let Some(fd) = (unsafe { file(len) }) else { continue };
            let mut b = blocks();
            let e = b.get_mut(&p).filter(|e| **e == (len, false, true));
            // SAFETY: the block is this allocator's, `len` bytes mapped at `p`; the file gets its bytes before it is
            // mapped over them, at the same address, so a reader sees the same values throughout.
            unsafe {
                let mut at = if e.is_some() { 0 } else { usize::MAX };
                while at < len {
                    let w = libc::pwrite(fd, (p + at) as *const libc::c_void, len - at, at as libc::off_t);
                    if w <= 0 {
                        break;
                    }
                    at += w as usize;
                }
                let q = if at == len { libc::mmap(p as *mut libc::c_void, len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED | libc::MAP_FIXED, fd, 0) } else { libc::MAP_FAILED };
                libc::close(fd);
                if let Some(e) = e.filter(|_| q != libc::MAP_FAILED) {
                    e.1 = true;
                    moved += len;
                    spilled(len);
                }
            }
        }
        moved
    }
}

/// A block the system refused is asked for once more after what was freed is given back; refused again, the process
/// ends in the watcher's words (memory.rs) and not by the abort of the allocation.
#[inline]
fn sure(ask: impl Fn() -> *mut u8) -> *mut u8 {
    let p = ask();
    if !p.is_null() { return p; }
    refused(ask)
}

extern "C" {
    /// This thread's heap (v3, include/mimalloc.h), which its Rust bindings do not name.
    fn mi_theap_get_default() -> *mut std::ffi::c_void;
}

#[cold]
#[inline(never)]
fn refused(ask: impl Fn() -> *mut u8) -> *mut u8 {
    crate::hold_freed(false);
    // (a thread the allocator had no room to begin for has no heap of its own, and asked again the allocator falls)
    // SAFETY: the allocator's own call, of this thread
    let begun = !unsafe { mi_theap_get_default() }.is_null();
    let p = if begun { ask() } else { std::ptr::null_mut() };
    if p.is_null() && !rofl::arena::may_be_refused() { crate::memory::end_refused(); }
    p
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count(l.size() as isize);
        #[cfg(unix)]
        if large::takes(l.size(), l.align()) || large::spills(l.size(), l.align()) {
            return sure(|| large::alloc(l.size()));
        }
        sure(|| MiMalloc.alloc(l))
    }
    /// A block of its own is zeros as the system maps it: a column of zeros touches no page until it is written.
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        #[cfg(unix)]
        if large::takes(l.size(), l.align()) || large::spills(l.size(), l.align()) {
            return self.alloc(l);
        }
        count(l.size() as isize);
        sure(|| MiMalloc.alloc_zeroed(l))
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        count(-(l.size() as isize));
        #[cfg(unix)]
        if l.size() >= large::floor() && l.align() <= 4096 && large::free(p) {
            return;
        }
        MiMalloc.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        #[cfg(unix)]
        {
            let was = if l.size() >= large::floor() && l.align() <= 4096 { large::len(p) } else { None };
            let block = large::takes(n, l.align()) || large::spills(n, l.align());
            if was.is_some() || block {
                // (kept in place while it fits and stays a block: a spilled column grown within its pages)
                if was.is_some_and(|len| n <= len && n >= large::floor()) {
                    count(n as isize - l.size() as isize);
                    return p;
                }
                if was.is_some() && large::takes(n, l.align()) && !rofl::arena::to_disk() {
                    if let Some(q) = large::grow(p, n) {
                        count(n as isize - l.size() as isize);
                        return q;
                    }
                }
                let q = self.alloc(Layout::from_size_align_unchecked(n, l.align()));
                if !q.is_null() {
                    std::ptr::copy_nonoverlapping(p, q, l.size().min(n));
                    self.dealloc(p, l);
                }
                return q;
            }
        }
        count(n as isize - l.size() as isize);
        sure(|| MiMalloc.realloc(p, l, n))
    }
}

/// The spill's knobs read before the allocator reads them.
#[cfg(unix)]
pub fn init_spill() {
    large::init();
}

/// Whether the block at `p` lies in a spill file (mesh/spill.rs asks before it moves a column).
#[cfg(unix)]
pub fn on_disk(p: *const u8) -> bool {
    large::on_disk(p)
}

/// What `rofl::engine::LARGE_TO_DISK` calls.
#[cfg(unix)]
pub fn large_to_disk() -> usize {
    large::to_disk()
}

#[global_allocator]
static A: Counting = Counting;

const USAGE: &str =
    "usage: rofl load --seed SEED.json [--bytes] [--derivations] [--budget N] [--space N] [--ticks N]";

/// WHY THIS REFUSES RATHER THAN IGNORES. The catch-all arm below used to be
/// `a => path = Some(a)`, so `--ticks 3` set the path to "--ticks", then to
/// "3", and the run succeeded on the seed named "3"... except that the harness
/// passes the seed LAST, so the flag was simply overwritten and the binary
/// evaluated one tick and printed a clean, wrong answer. Seven ticked cases
/// then failed on CONTENT, which reads as an engine bug; had the harness
/// passed the flag after the path they would have failed as "file not found",
/// which reads as a harness bug. Neither says "this binary does not implement
/// the flag you handed it", and that is the only true statement.
///
/// This is the same shape as a gate that is silently not running (CLAUDE.md,
/// "a gate inherits the scope of its INCIDENT"): an unrecognised instruction
/// that produces a PASS is indistinguishable from an implementation that
/// works. So an argument that is not understood ends the process before
/// anything is read, evaluated or printed.
#[derive(Debug)]
struct Args {
    path: Option<String>,
    budget: i64,
    /// The materialization wall, in rows; none unless given.
    ///
    /// SEPARATE FROM `--budget` BECAUSE THEY DEMAND OPPOSITE REPAIRS, which is
    /// the reason `budget_exhausted` and `space_exhausted` are two atoms
    /// (src/reflect.ts:249): told the first, raise it and finish; told the
    /// second, raising is the move that turns a refusal into a corpse — unless
    /// you have decided you can hold the answer. Added 2026-09-09 when the JS
    /// model over 32 files of eslint/lib refused here with `space_exhausted`
    /// and this binary had no way to say yes; the JS side gained the same
    /// setting the same day (`EvalOpts.space`, examples/reach).
    space: i64,
    ticks: u32,
    want_bytes: bool,
    /// Print `derivations` (scripts/derivations.ts) instead of
    /// `canonicalState`. Two oracles, one binary: the loose contract is what a
    /// second engine owes and the strict one is kept beside it, because a
    /// contract is loosened by measuring what the loosening costs.
    derivations: bool,
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut a = Args {
        path: None,
        budget: 100_000,
        space: i64::MAX,
        ticks: 0,
        want_bytes: false,
        derivations: false,
    };
    let mut i = 0;
    // A flag's value is fetched through this, so a trailing `--ticks` with
    // nothing after it is an error and not a panic on `args[i]`.
    fn value<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
        *i += 1;
        args.get(*i)
            .map(|s| s.as_str())
            .ok_or_else(|| format!("{flag} needs a value"))
    }
    while i < args.len() {
        match args[i].as_str() {
            "--budget" => {
                let v = value(args, &mut i, "--budget")?;
                a.budget = v
                    .parse()
                    .map_err(|_| format!("--budget: not an integer: {v}"))?;
            }
            "--space" => {
                let v = value(args, &mut i, "--space")?;
                a.space = v
                    .parse()
                    .map_err(|_| format!("--space: not an integer: {v}"))?;
            }
            "--ticks" => {
                let v = value(args, &mut i, "--ticks")?;
                a.ticks = v
                    .parse()
                    .map_err(|_| format!("--ticks: not an integer: {v}"))?;
            }
            "--bytes" => a.want_bytes = true,
            "--derivations" => a.derivations = true,
            "--help" | "-h" => return Err(USAGE.to_string()),
            f if f.starts_with('-') && f != "-" => {
                return Err(format!("unknown flag: {f}"));
            }
            p => {
                if let Some(had) = &a.path {
                    return Err(format!("two seeds given: {had} and {p}"));
                }
                a.path = Some(p.to_string());
            }
        }
        i += 1;
    }
    Ok(a)
}

pub fn main(argv: Vec<String>) {
    let Args {
        path,
        budget,
        space,
        ticks,
        want_bytes,
        derivations,
    } = match parse_args(&argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            eprintln!("{USAGE}");
            std::process::exit(64);
        }
    };
    let src = read_seed(path);
    let t0 = std::time::Instant::now();
    let mut l = match rofl::load(&src, budget) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("load failed: {e}");
            std::process::exit(2);
        }
    };
    // SET AFTER `load` AND BEFORE ANY EVALUATION. `rofl::load` builds the Eval
    // with the default; the field is public and this is the one caller that has
    // a reason to move it, so the library signature stays as it is.
    l.eval.space = space;
    let t_load = t0.elapsed();
    if l.dangling > 0 {
        eprintln!("warning: {} dangling witness reference(s)", l.dangling);
    }
    let t1 = std::time::Instant::now();
    evaluate(&mut l.eval, ticks);
    let t_eval = t1.elapsed();
    drop(src);
    let live = LIVE.load(Ordering::Relaxed);
    let cs = if derivations {
        l.eval.settle_provenance();
        l.eval.store.derivations(&l.eval.h)
    } else {
        l.eval.canonical_state()
    };
    print!("{cs}");
    if want_bytes {
        report_bytes(&l, live, t_load, t_eval);
    }
}

fn unread(f: &str, e: std::io::Error) -> ! {
    eprintln!("{f}: {e}");
    std::process::exit(crate::load::USAGE)
}

fn read_seed(path: Option<String>) -> String {
    let mut src = String::new();
    match path {
        Some(p) => src = std::fs::read_to_string(&p).unwrap_or_else(|e| unread(&p, e)),
        None => {
            std::io::stdin().read_to_string(&mut src).unwrap_or_else(|e| unread("stdin", e));
        }
    }
    src
}

/// `--ticks N` is the world run N ticks on mesh, as `rofl load --ticks N` runs it. A refusal ends the run.
fn evaluate(eval: &mut rofl::engine::Eval, ticks: u32) {
    eval.mesh_ticks = ticks;
    let out = eval.run().map(|_| ());
    eval.mesh_ticks = 0;
    if let Err(e) = out {
        eprintln!("evaluation refused: {}", rofl::describe(&e));
        std::process::exit(3);
    }
}

fn report_bytes(l: &rofl::Loaded, live: isize, t_load: std::time::Duration, t_eval: std::time::Duration) {
    let n = l.eval.store.fact_count();
    let mut total = l.eval.h.bytes();
    eprintln!("facts\t{n}");
    eprintln!("syms\t{}", l.eval.h.sym_count());
    eprintln!("funcs\t{}", l.eval.h.func_count());
    eprintln!("tuples\t{}", l.eval.store.tuple_count());
    for (k, b) in l.eval.h.parts() {
        eprintln!("{k}\t{b}");
    }
    for (k, b) in l.eval.store.bytes() {
        eprintln!("{k}\t{b}");
        total += b;
    }
    eprintln!("total\t{total}");
    eprintln!("counted_total\t{total}");
    eprintln!("live_bytes\t{live}");
    eprintln!("bytes_per_fact\t{:.1}", live as f64 / n as f64);
    eprintln!("counted_per_fact\t{:.1}", total as f64 / n as f64);
    eprintln!("load_ms\t{:.2}", t_load.as_secs_f64() * 1000.0);
    eprintln!("eval_ms\t{:.2}", t_eval.as_secs_f64() * 1000.0);
    eprintln!("steps\t{}", l.eval.steps);
    eprintln!("peak_rows\t{}", l.eval.peak_rows);
    // `absorb` is invisible to both counters above, which is why these
    // three are here: it sorts and merges rather than firing a rule.
    eprintln!("absorb_calls\t{}", l.eval.store.absorb_calls);
    eprintln!("absorb_fresh\t{}", l.eval.store.absorb_fresh);
    eprintln!("absorb_canon\t{}", l.eval.store.absorb_canon);
    eprintln!("absorb_ms\t{:.2}", l.eval.store.absorb_ns as f64 / 1e6);
    eprintln!("relp_calls\t{}", l.eval.store.relp_calls);
    eprintln!("relp_cloned\t{}", l.eval.store.relp_cloned);
    eprintln!("relp_dead\t{}", l.eval.store.relp_dead);
    eprintln!("argm_calls\t{}", l.eval.store.argm_calls);
    eprintln!("argm_cloned\t{}", l.eval.store.argm_cloned);
    rule_tables(l);
    round_lines(l);
}

/// THE COSTLIEST RULES, in probes and in time, the top twenty of each, each with its head relation beside its id, and
/// the rules that read most, each at its costliest premise.
fn rule_tables(l: &rofl::Loaded) {
    // PER RULE, so the question "which body asks for more probes as the
    // corpus grows" has an answer. Sorted, top twenty; the tail is long
    // and flat and printing it would bury the head.
    for (rid, n) in costliest(&l.eval.cost.argm_by_rule) {
        // The head relation beside the id, because a rule id is a hash and
        // the question this table answers is about a BODY someone has to
        // find and read.
        eprintln!("argm_rule\t{}\t{}\t{}", l.eval.h.name(rid), rule_head(l, rid), n);
    }
    // THE SAME TABLE IN TIME, and what firing the rules of a round side by
    // side could save: every round waits for its longest rule.
    for (rid, ns) in costliest(&l.eval.cost.ns_by_rule) {
        eprintln!("rule_ms\t{}\t{}\t{:.1}", l.eval.h.name(rid), rule_head(l, rid), ns as f64 / 1e6);
    }
    // WHERE THE ROWS ARE READ, deterministic: the rules that read most, each at its costliest premise
    for h in l.eval.hot_rules(10) {
        eprintln!("hot\t{}", h.sentence());
    }
}

fn costliest<S: std::hash::BuildHasher>(by: &std::collections::HashMap<rofl::term::Sym, u64, S>) -> Vec<(rofl::term::Sym, u64)> {
    let mut by: Vec<_> = by.iter().map(|(k, v)| (*k, *v)).collect();
    by.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
    by.truncate(20);
    by
}

fn rule_head(l: &rofl::Loaded, rid: rofl::term::Sym) -> String {
    l.eval.rules.iter().find(|r| r.id == rid).map(|r| l.eval.h.name(r.clause.head.rel).to_string()).unwrap_or_else(|| "?".to_string())
}

/// The rounds, the closures and the virtual rows: what a parallel round would save, and how the closures were read.
fn round_lines(l: &rofl::Loaded) {
    let (sum, mx): (u64, u64) = l.eval.rounds.iter().fold((0, 0), |(s, m), (a, b)| (s + a, m + b));
    let bound = |k: u64| l.eval.rounds.iter().map(|(s, m)| (*m).max(s / k)).sum::<u64>() as f64 / 1e6;
    for c in &l.eval.clo.closures {
        eprintln!("closure\t{}\t{}\t{}", l.eval.h.name(c.rel), l.eval.h.name(c.edge), if c.edge_fwd { "fwd" } else { "rev" });
    }
    for (rel, on) in l.eval.vc.vclosure_info(&l.eval.h) {
        eprintln!("vclosure\t{rel}\t{}", if on { "tree" } else { "rows" });
    }
    for r in &l.eval.vc.vclosure_reason {
        eprintln!("vclosure_off\t{r}");
    }
    eprintln!("vclosure_builds\t{}", l.eval.vc.builds);
    eprintln!("vclosure_rows_read\t{}", l.eval.vc.rows_read);
    eprintln!("virtual_rows\t{}", l.eval.store.virtual_rows());
    eprintln!("closure_rows\t{}", l.eval.clo.closure_rows);
    eprintln!("closure_runs\t{}", l.eval.clo.closure_runs);
    eprintln!("rounds\t{}", l.eval.rounds.len());
    eprintln!("joinplan_stats_ms\t{:.1}", l.eval.add.delta_ns as f64 / 1e6);
    eprintln!("rules_ms\t{:.1}", sum as f64 / 1e6);
    eprintln!("longest_rule_per_round_ms\t{:.1}", mx as f64 / 1e6);
    eprintln!("parallel_bound_2_ms\t{:.1}", bound(2));
    eprintln!("parallel_bound_4_ms\t{:.1}", bound(4));
    eprintln!("parallel_bound_inf_ms\t{:.1}", mx as f64 / 1e6);
}

#[cfg(test)]
mod tests {
    use super::parse_args;

    /// THE WALL PUTS THE COLUMNS ON DISK: a column's block moved to a file keeps its bytes and its address, a table's
    /// stays in the heap, and a column made or grown past the wall is a file from the start.
    #[cfg(unix)]
    #[test]
    fn the_wall_moves_a_column_to_disk_and_leaves_a_table() {
        use super::large;
        use std::sync::atomic::Ordering::Relaxed;
        let on_disk = |p: *const u32| large::on_disk(p as *const u8);
        let mut column: Vec<u32> = rofl::arena::appended(|| (0..1 << 20).collect());
        let table: Vec<u32> = (0..1 << 20).collect();
        let at = column.as_ptr();
        assert!(!on_disk(at) && !on_disk(table.as_ptr()), "before the wall both lie in the heap");
        assert!(large::to_disk() >= 4 << 20, "the column was not moved");
        rofl::engine::DATA_ON_DISK.store(true, Relaxed);
        assert!(on_disk(at) && column.as_ptr() == at, "the column moved, or did not go on disk");
        assert!(!on_disk(table.as_ptr()), "a table went on disk");
        assert!(column.iter().copied().eq(0..1 << 20), "the column's values changed on the way");
        rofl::arena::appended(|| column.extend(0..1 << 20));
        assert!(on_disk(column.as_ptr()), "a column grown past the wall lies in the heap");
        assert_eq!(column[(1 << 20) + 7], 7);
        let made: Vec<u32> = rofl::arena::appended(|| vec![1; 1 << 20]);
        assert!(on_disk(made.as_ptr()), "a column made past the wall lies in the heap");
    }

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    /// SWEEP THE BOUNDARY, DO NOT WIDEN THE GUESS (CLAUDE.md). Both halves
    /// are asserted: what is refused AND what is still accepted, so a refusal
    /// that grew teeth on the wrong thing prints by name rather than passing.
    ///
    /// AND THE REFUSAL IS CHECKED BY ITS REASON, not merely by `is_err`. The
    /// first version of this test passed every bad flag WITH a seed after it,
    /// so deleting the unknown-flag arm entirely left it green: `--ticks3`
    /// became a path, `s.json` became a second path, and "two seeds given" is
    /// an error too. A mutant found that (rust/mutants.sh, T13). A test that
    /// is green for the wrong reason is the same failure as a gate that is
    /// silently not running, which is the failure this whole flag exists to
    /// prevent.
    #[test]
    fn an_argument_that_is_not_understood_ends_the_run() {
        for bad in [
            "--ticks3",
            "--tick",
            "--Ticks",
            "--",
            "-t",
            "--bytes=1",
            "--budget=5",
            "--derivation",
        ] {
            // Alone, so that nothing else can supply the error.
            let e = parse_args(&v(&[bad])).expect_err("accepted a bad flag");
            assert!(e.contains("unknown flag"), "{bad} refused for: {e}");
            assert!(e.contains(bad), "{bad} refused without naming itself: {e}");
            // And with a seed after it, which is how a harness passes one.
            assert!(parse_args(&v(&[bad, "s.json"])).is_err(), "accepted {bad}");
        }
        for (args, why) in [
            (vec!["--ticks"], "needs a value"),
            (vec!["--ticks", "x"], "not an integer"),
            (vec!["--budget"], "needs a value"),
            (vec!["a.json", "b.json"], "two seeds given"),
        ] {
            let e = parse_args(&v(&args)).expect_err("accepted");
            assert!(e.contains(why), "{args:?} refused for: {e}");
        }
        assert!(parse_args(&v(&["--help"])).is_err(), "--help is not a run");
    }

    #[test]
    fn everything_the_harness_passes_is_still_accepted() {
        let a = parse_args(&v(&["--bytes", "--derivations", "--ticks", "3", "s.json"])).unwrap();
        assert!(a.want_bytes);
        assert!(a.derivations);
        assert_eq!(a.ticks, 3);
        assert_eq!(a.path.as_deref(), Some("s.json"));
        let b = parse_args(&v(&["--budget", "7", "s.json"])).unwrap();
        assert_eq!(b.budget, 7);
        assert_eq!(b.ticks, 0);
        // No seed at all is stdin, which is how `probe.ts` drives it.
        assert!(parse_args(&v(&[])).unwrap().path.is_none());
        // A lone "-" is a path, not a flag: a name that starts with a dash is
        // refused, and this is the one that must not be.
        assert_eq!(parse_args(&v(&["-"])).unwrap().path.as_deref(), Some("-"));
    }
}
