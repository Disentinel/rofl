//! A WORLD KEPT ON DISK (docs/cli.md, "A world kept on disk"): `--kept F` names a volume that holds the world the
//! run's files make, evaluated. With no file at F the world is evaluated and kept there; with one, the questions are
//! answered from it in a new process without evaluating again, but only while it is the world the files make now.
//!
//! The volume's note (`volume::check`) is the record of what it was kept from: the world's files and walls as the
//! run gave them, every file read on the way to its rules (a `.rofl.md` and what it reads, the vocabulary of its
//! tree), every path its scanners named as read, the engine's binary and the environment the engine reads. A kept
//! world one of those moved under is STALE AND IS REFUSED, naming what moved (the owner, 2026-10-21): it is never
//! loaded and never silently evaluated again; `--anew` evaluates it again and keeps it over the old one.
use rofl::arena::Sum;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// What the engine reads from the environment that changes a world (`kernel.rs`, `engine/vclosure.rs`).
const ENV: [&str; 2] = ["ROFL_KERNEL_OVERRIDE", "ROFL_NO_VCLOSURE"];

/// What a kept world was kept from, as its volume's note holds it.
pub struct Record {
    /// the world's walls and files, canonical (`load::world_args`)
    pub args: Vec<String>,
    /// of `args`, the files
    pub files: Vec<String>,
    engine: String,
    env: Vec<String>,
    cwd: Option<String>,
    pub read: Vec<(String, String)>,
    /// each file loaded, in order: its path, its rules and declarations one a line, and the base facts it asserted
    /// (`Session::facts_of`), what a delta takes out when the file changes
    pub units: Vec<Unit>,
    /// each scan the world loaded, and what it brought
    pub scans: Vec<ScanUnit>,
    /// the bytes it was given when it stopped at the disk wall (`rofl::engine::Eval::disk`), if it did
    pub cut: Option<u64>,
}

#[derive(Clone)]
pub struct Unit {
    pub path: String,
    pub rules: String,
    pub facts: Vec<u32>,
    /// in a world that cut a book, the files of the nodes it names, each with the lemmas it gave
    pub parts: Vec<rofl::session::Part>,
}

impl Record {
    /// Of `args`, what is not a file: the walls.
    pub fn walls(&self) -> &[String] {
        &self.args[..self.args.len() - self.files.len()]
    }
    pub fn engine_env_hold(&self, this_build: bool) -> Option<String> {
        if rofl::brk!("kept_stale_engine" => false; !this_build || self.engine != engine()) {
            return Some("the engine changed since it was kept: this rofl binary is not the one that kept it".into());
        }
        (self.env != env_now()).then(|| format!("the environment the engine reads changed since it was kept: [{}] then, [{}] now", self.env.join(" "), env_now().join(" ")))
    }
    /// The directory the world's scanners ran in, where it has any.
    pub fn scanned_in(&self) -> Option<&str> {
        self.cwd.as_deref()
    }
}


/// Whether `p` holds what was stamped `s`.
pub fn holds(p: &str, s: &str) -> bool {
    rofl::brk!("kept_stale_files" => true; stamp(Path::new(p)) == s)
}

/// A file by its bytes, a directory by the names in it, a path that is gone as gone.
fn stamp(p: &Path) -> String {
    if let Some(names) = rofl::session::names_in(p) {
        return format!("dir {}", Sum::of(names.as_bytes()));
    }
    rofl::brk!("kept_stamp_mtime" => std::fs::metadata(p).and_then(|m| m.modified()).map_or_else(|_| "gone".into(), |t| format!("{t:?}"));
        summed(p))
}

/// The sum of a file's bytes, read again only when its length or change time moved since the sum was noted under
/// `seen()`; a file changed less than a second ago is not noted, as a volume is not (`volume::check_seen`).
fn summed(p: &Path) -> String {
    let Ok(m) = std::fs::metadata(p) else { return "gone".into() };
    let at = m.modified().ok();
    let key = at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| format!("{} {}", m.len(), d.as_nanos()));
    let mark = key.as_ref().and(seen()).map(|d| d.join("files").join(Sum::of(p.as_os_str().as_encoded_bytes())));
    if let (Some(k), Some(f)) = (&key, &mark) {
        if let Some(sum) = std::fs::read_to_string(f).ok().and_then(|x| x.strip_prefix(&format!("{k} ")).map(str::to_string)) {
            return sum;
        }
    }
    let Ok(b) = std::fs::read(p) else { return "gone".into() };
    let sum = Sum::of(&b);
    if let (Some(k), Some(f), true) = (&key, &mark, at.is_some_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() >= 1))) {
        let tmp = f.with_extension(format!("{}.new", std::process::id()));
        if f.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&tmp, format!("{k} {sum}")).is_ok() && std::fs::rename(&tmp, f).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    sum
}

/// The binary answering, by its bytes.
fn engine() -> String {
    static E: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    E.get_or_init(|| std::env::current_exe().map_or_else(|_| "unknown".into(), |p| summed(&p))).clone()
}

/// What the kept worlds of the question verbs may hold on disk together, in GB, unless `ROFL_CACHE_GB` says
/// otherwise, and no more than a tenth of the disk they are kept on (a laptop's disk is not the cache's): a safety
/// net, and a hard one. Two worlds of the reference scale (11 100 JS/TS files, ~23 GB of
/// memory evaluated) fit: a volume was measured at 0.36 and 0.80 of the evaluation's peak memory (cost_shapes_model
/// 27.7 MB of 77 MB, 89 bytes a fact; agg_minmax_strata 58.2 MB of 72 MB, 76 bytes a fact), the fixed part of the
/// memory weighing less the larger the world, so up to about 23 GB each (docs/cli.md).
const CACHE_GB: f64 = 50.0;

/// The free space a kept world never takes from its disk.
const FLOOR: u64 = rofl::engine::DISK_FLOOR;

const GB: f64 = (1u64 << 30) as f64;

/// A size as a reader reads it: in GB from 1 GB up, else in MB, else in KB.
fn size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= GB { format!("{:.2} GB", b / GB) } else if b >= (1u64 << 20) as f64 { format!("{:.1} MB", b / (1u64 << 20) as f64) } else { format!("{:.0} KB", b / 1024.0) }
}

fn cap() -> u64 {
    if let Some(gb) = std::env::var("ROFL_CACHE_GB").ok().and_then(|v| v.parse::<f64>().ok()).filter(|g| *g >= 0.0) {
        return (gb * GB) as u64;
    }
    let tenth = cache_home().and_then(|h| h.ancestors().find_map(disk)).map_or(u64::MAX, |d| d.1 / 10);
    ((CACHE_GB * GB) as u64).min(tenth)
}

/// The bytes free to this process on the disk holding `dir`.
fn free(dir: &Path) -> Option<u64> {
    disk(dir).map(|d| d.0)
}

/// The bytes free to this process on the disk holding `dir`, and the disk's size.
#[cfg(unix)]
fn disk(dir: &Path) -> Option<(u64, u64)> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: a NUL-terminated path and a struct statvfs fills
    (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0).then(|| (s.f_bavail as u64 * s.f_frsize as u64, s.f_blocks as u64 * s.f_frsize as u64))
}

#[cfg(windows)]
fn disk(dir: &Path) -> Option<(u64, u64)> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let (mut avail, mut total, mut all) = (0u64, 0u64, 0u64);
    // SAFETY: a NUL-terminated wide path and three counters the call fills
    (unsafe { win::GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut all) } != 0).then_some((avail, total))
}

/// The kernel32 call the cache needs, declared here rather than through a crate.
#[cfg(windows)]
mod win {
    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetDiskFreeSpaceExW(dir: *const u16, avail: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }
}

/// The most a world kept at `kept` may take: the cap less what live writers are writing, and no more than the disk
/// gives above its floor. Older kept worlds are not counted: they go to make room.
pub fn most(kept: &str) -> Result<u64, String> {
    let dir = Path::new(kept).parent().ok_or("no directory")?;
    let room = free(dir).map(|f| f.saturating_sub(FLOOR));
    if room == Some(0) {
        return Err(format!("the disk has less than the {} free a kept world never takes", size(FLOOR)));
    }
    Ok(cap().saturating_sub(writing(dir, true)).min(room.unwrap_or(u64::MAX)))
}

/// What processes writing a kept world beside `dir`'s worlds have written so far; `live`, only those still alive
/// (what a dead one left goes before a world is written: `sweep_orphans`).
fn writing(dir: &Path, live: bool) -> u64 {
    let dead = |name: &str| name.split_once(".vol.").and_then(|(_, r)| r.split('.').next()?.parse::<u32>().ok()).is_some_and(|pid| pid != std::process::id() && !rofl::tmp::alive(pid));
    std::fs::read_dir(dir).map(|rd| rd.flatten().filter(|e| e.path().extension().is_none_or(|x| x != "vol"))
        .filter(|e| !live || !dead(&e.file_name().to_string_lossy())).filter_map(|e| e.metadata().ok()).filter(|m| m.is_file()).map(|m| m.len()).sum()).unwrap_or(0)
}

/// A size as `size` says it, for a message of another module.
pub fn said_size(bytes: u64) -> String {
    size(bytes)
}

/// The world of `s` kept at `kept` as a question verb keeps it: written no further than the cap and than the disk
/// can give above its floor, so a world too large stops the writer at that size and is not kept; then the older
/// kept worlds go, least recently used first, until all fit the cap. Why it was not kept, otherwise.
/// A world kept by delta is written as an overlay over the volumes it was opened from, while they are no more than this
/// many overlays and these together are at most `1/OVER_PART` of the whole volume under them; past either it is
/// written whole again, and their dead weight with it.
const OVER_PART: u64 = 4;
const OVER_MOST: usize = 64;

/// `keep` run by a child this run leaves behind, so the question is answered and the run ends while the world is
/// written: the child holds the lock of the slot's directory until it is (`wait`), and says nothing. Here, where the
/// lock or the child cannot be had, where a shared store takes the world from the slot once it is kept, and where the
/// world's tables (`tables`) do not fit the cap: why it is not kept is said then. Whether it went behind.
pub fn behind(slot: &str, tables: u64, keep: impl FnOnce()) -> bool {
    let here = std::env::var_os("ROFL_STORE").is_some() || fits(slot, tables).is_err();
    let Some(_lock) = (!here).then(|| lock(slot, true)).flatten() else {
        keep();
        return false;
    };
    fork_keep(slot, keep)
}

/// `keep` in a child forked from this process; whether it was.
#[cfg(unix)]
fn fork_keep(slot: &str, keep: impl FnOnce()) -> bool {
    let held = (std::io::stdout().lock(), std::io::stderr().lock(), rofl::phase::hold());
    // SAFETY: the threads besides this one wait on their channels or sleep; the child keeps on the threads it makes
    match unsafe { libc::fork() } {
        0 => {
            drop(held);
            if let Ok(null) = std::fs::OpenOptions::new().read(true).write(true).open("/dev/null") {
                for fd in 0..3 {
                    // SAFETY: the standard descriptors made /dev/null
                    unsafe { libc::dup2(std::os::fd::AsRawFd::as_raw_fd(&null), fd) };
                }
            }
            // SAFETY: a new session, so the run's terminal and its group's signals do not reach the writer
            unsafe { libc::setsid() };
            rofl::engine::forked();
            let told = rofl::phase::behind();
            crate::memory::watch(None);
            keep();
            rofl::phase::kept_behind(slot, told);
            // SAFETY: nothing of the parent's is to run at exit in the child
            unsafe { libc::_exit(0) }
        }
        -1 => {
            drop(held);
            keep();
            false
        }
        pid => {
            rofl::phase::KEEPER.store(pid as u32, std::sync::atomic::Ordering::Relaxed);
            true
        }
    }
}

#[cfg(not(unix))]
fn fork_keep(_: &str, keep: impl FnOnce()) -> bool {
    keep();
    false
}

/// The bytes of the tables of the world `s`: about what keeping it writes.
pub fn tables(s: &rofl::session::Session) -> u64 {
    s.eval.store.bytes().iter().map(|b| b.1 as u64).sum()
}

/// Until a world a run left behind in the directory of `slot` is written (`behind`).
pub fn wait(slot: &str) {
    drop(lock(slot, false));
}

/// This run's turn to evaluate the world kept at `p`, held until it ends and the world it leaves behind is written.
static TURN: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);

/// When the world kept at `p` was written.
pub fn written(p: &str) -> Option<std::time::SystemTime> {
    std::fs::metadata(p).ok()?.modified().ok()
}

/// The turn taken: whether another run has written the world since `seen`, waited for where it was at it. A run with a
/// clock waits for none, and one a run started over again in its own place has that run's turn.
#[cfg(unix)]
pub fn turn(p: &str, seen: Option<std::time::SystemTime>) -> bool {
    if std::env::var_os("ROFL_MESH_ANEW").is_some() { return false; }
    let made = || {
        let dir = cache_home()?.join("rofl/turns");
        std::fs::create_dir_all(&dir).ok()?;
        let at = dir.join(Path::new(p).file_name()?);
        *TURN_AT.lock().unwrap() = Some(at.clone());
        // (what stands in it is how far the run that holds the turn is)
        std::fs::File::options().write(true).create(true).truncate(false).open(at).ok()
    };
    let Some(f) = made() else { return false };
    if matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock)) {
        if rofl::mesh::CLOCK.load(std::sync::atomic::Ordering::Relaxed) > 0 { return false; }
        eprintln!("another run (`rofl scan` starts one behind it) is evaluating this world: this question waits for it and evaluates nothing itself");
        crate::progress::doing(crate::progress::WAITING);
        if f.lock().is_err() { return false; }
        crate::progress::doing("reading the kept world");
    }
    let _ = f.set_len(0);
    *TURN.lock().unwrap() = Some(f);
    written(p) != seen
}

#[cfg(not(unix))]
pub fn turn(_: &str, _: Option<std::time::SystemTime>) -> bool {
    false
}

/// The file of this world's turn.
static TURN_AT: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// How far this run is, said to those that wait for its turn to end.
pub fn say_turn(how: &str) {
    use std::io::{Seek, Write};
    if let Some(f) = TURN.lock().unwrap().as_mut() { let _ = f.rewind().and_then(|()| f.write_all(format!("{how}\n").as_bytes())); }
}

/// How far the run is that holds the turn waited for.
pub fn turn_said() -> Option<String> {
    let at = TURN_AT.lock().unwrap().clone()?;
    let t = std::fs::read_to_string(&at).ok()?;
    // (it says so every 5 s while it evaluates; what is left then is to write the world)
    let done = written(at.to_str()?)?.elapsed().is_ok_and(|e| e.as_secs() > 8);
    t.lines().next().filter(|l| !l.is_empty()).map(|l| format!("{l}{}", if done { ", and now writes it to disk" } else { "" }))
}

/// The turn given up: what this run asks of other runs may need it.
pub fn end_turn() {
    TURN.lock().unwrap().take();
}

/// The lock of the directory of `slot`, held: alone to write, shared to read; made only to write.
#[cfg(not(unix))]
fn lock(_: &str, _: bool) -> Option<std::fs::File> {
    None
}

#[cfg(unix)]
fn lock(slot: &str, write: bool) -> Option<std::fs::File> {
    let dir = Path::new(slot).parent()?;
    if write {
        std::fs::create_dir_all(dir).ok()?;
    }
    let f = std::fs::OpenOptions::new().read(true).write(true).create(write).truncate(false).open(dir.join("keeping.lock")).ok()?;
    // SAFETY: a descriptor of an open file
    (unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&f), if write { libc::LOCK_EX } else { libc::LOCK_SH }) } == 0).then_some(f)
}

/// `keep_capped`; with `over`, as an overlay over the volumes the world was opened from, while they are there and
/// the overlays stay few and small beside the whole one. Whether it was written as one.
pub fn keep_capped_over(s: &mut rofl::session::Session, kept: &str, note: &str, over: bool) -> Result<(u64, bool), String> {
    let mut chain = s.kept.files.clone();
    let laid: u64 = chain.iter().skip(1).map(|k| k.size).sum();
    let room = chain.first().map_or(0, |w| (w.size / OVER_PART).saturating_sub(laid));
    let layer = over && room > 0 && chain.len() <= OVER_MOST && chain.iter().all(|k| Path::new(&k.path).exists());
    // the world's own slot holds the last of them: it goes beside it under its sum, and the overlay takes the slot
    if let Some(b) = chain.last_mut().filter(|b| layer && b.path == kept) {
        let aside = format!("{}.{:016x}.vol", kept.trim_end_matches(".vol"), b.id);
        match std::fs::rename(kept, &aside) {
            Ok(()) => {
                rofl::volume::moved(kept, &aside, seen().as_deref());
                b.path = aside;
                s.kept.files = chain.clone();
            }
            Err(_) => chain.clear(),
        }
    }
    if layer && !chain.is_empty() {
        match keep_bounded(s, kept, note, &chain, Some(room)) {
            Err(e) if e == rofl::arena::TOO_LARGE => {}
            r => return r.map(|n| (n, true)),
        }
    }
    let n = keep_bounded(s, kept, note, &[], None)?;
    // what no overlay is kept over any more is the world this one replaces
    for b in chain.iter().rev().filter(|b| b.path != kept) {
        remove_unless_under(&b.path);
    }
    Ok((n, false))
}

/// A world kept whole at `kept`: the volumes set aside under the overlay it replaces go with it, unless another
/// overlay is kept over them.
pub fn keep_capped(s: &mut rofl::session::Session, kept: &str, note: &str) -> Result<u64, String> {
    let under = rofl::volume::chain_named(kept);
    let n = keep_bounded(s, kept, note, &[], None)?;
    for b in under.iter().rev().filter(|b| set_aside(b)) {
        remove_unless_under(b);
    }
    Ok(n)
}

/// A volume moved beside its slot under its sum (`keep_capped_over`): `<key>.<sum>.vol`, the key a world's or a
/// volume's of a world by volumes (`<key>.q<sum>.w0`).
fn set_aside(p: &str) -> bool {
    Path::new(p).file_name().is_some_and(|n| {
        let n = n.to_string_lossy();
        let parts: Vec<&str> = n.split('.').collect();
        parts.len() >= 3 && parts[parts.len() - 2].len() == 16 && parts[parts.len() - 2].bytes().all(|b| b.is_ascii_hexdigit())
    })
}

/// The kept world at `p` removed, unless an overlay is kept over it.
pub fn remove_unless_under(p: &str) {
    let p = Path::new(p);
    if p.parent().is_some_and(|d| overlays_of(d, p).is_empty()) {
        let _ = std::fs::remove_file(p);
    }
}

/// The volumes beside `p` kept as overlays over it.
fn overlays_of(dir: &Path, p: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    rd.flatten().map(|e| e.path()).filter(|q| q.extension().is_some_and(|x| x == "vol") && rofl::volume::chain_named(&q.to_string_lossy()).iter().any(|b| Path::new(b) == p)).collect()
}

/// Whether a world of at least `least` bytes may be kept at `kept`: the refusal `keep_bounded` would give once written.
pub fn fits(kept: &str, least: u64) -> Result<(), String> {
    // (the disk of the nearest directory there is: the cache's own may not be made yet)
    let (cap, room) = (cap(), Path::new(kept).ancestors().skip(1).find_map(free).map(|f| f.saturating_sub(FLOOR)));
    let most = cap.min(room.unwrap_or(u64::MAX));
    if least <= most || rofl::brk!("kept_cap_ignored" => true, "kept_write_unbounded" => true; false) {
        return Ok(());
    }
    Err(format!("the world is larger than {}, the most it may take: the cap is {} (ROFL_CACHE_GB){}", size(most), size(cap), room.filter(|r| *r < cap).map_or(String::new(), |r| format!(" and the disk gives {} above its {} floor", size(r), size(FLOOR)))))
}

/// `keep_capped` over `chain`; with `part`, an overlay larger than it is not kept (`arena::TOO_LARGE`, said as is).
fn keep_bounded(s: &mut rofl::session::Session, kept: &str, note: &str, chain: &[rofl::volume::Kept], part: Option<u64>) -> Result<u64, String> {
    let dir = Path::new(kept).parent().ok_or("no directory")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // what writers killed before this one left goes before this one writes: it may be killed too
    let orphans = rofl::brk!("kept_orphans_ignored" => false; true);
    if orphans {
        sweep_orphans(dir);
    }
    let (cap, ignored) = (cap(), rofl::brk!("kept_cap_ignored" => true; false));
    let room = free(dir).map(|f| f.saturating_sub(FLOOR));
    if room == Some(0) {
        return Err(format!("the disk has less than the {} free a kept world never takes", size(FLOOR)));
    }
    // what live writers have written so far is taken from the cap before this one writes
    let writing: u64 = if orphans { writing(dir, false) } else { 0 };
    let most = cap.saturating_sub(writing).min(room.unwrap_or(u64::MAX));
    let bound = rofl::brk!("kept_write_unbounded" => None; (!ignored).then_some(most as usize));
    let bound = match (bound, part) {
        (Some(b), Some(p)) => Some(b.min(p as usize)),
        (b, p) => b.or(p.map(|p| p as usize)),
    };
    let new = format!("{kept}.{}.new", std::process::id());
    let bytes = match s.keep_volume_as(&new, note, bound, chain) {
        Ok(n) => n as u64,
        Err(e) if part.is_some() && e.to_string() == rofl::arena::TOO_LARGE => return Err(rofl::arena::TOO_LARGE.into()),
        Err(e) if e.to_string() == rofl::arena::TOO_LARGE || (bound.is_none() && !ignored) => {
            let _ = std::fs::remove_file(&new);
            return Err(format!("the world is larger than {}, the most it may take: the cap is {} (ROFL_CACHE_GB){}",
                size(most), size(cap), room.filter(|r| *r < cap).map_or(String::new(), |r| format!(" and the disk gives {} above its {} floor", size(r), size(FLOOR)))));
        }
        Err(e) => return Err(e.to_string()),
    };
    if bound.is_none() && !ignored && bytes > most {
        let _ = std::fs::remove_file(&new);
        return Err(format!("the world is larger than {}, the most it may take: the cap is {} (ROFL_CACHE_GB)", size(most), size(cap)));
    }
    make_room(dir, kept, &new, bytes, chain, orphans).inspect_err(|_| {
        let _ = std::fs::remove_file(&new);
    })?;
    std::fs::rename(&new, kept).map_err(|e| format!("{kept}: {e}"))?;
    rofl::volume::note_written(kept, seen().as_deref());
    Ok(bytes)
}

/// A world of mesh's rows (mesh/image.rs) kept at `kept`, of about `words` words, which `write` writes beside it and
/// which is renamed over it once whole; `capped`, a question verb's, under the cache's cap, the older worlds pushed
/// out. The bytes written.
pub fn keep_words(kept: &str, words: usize, capped: bool, write: impl FnOnce(&str) -> std::io::Result<u64>) -> Result<u64, String> {
    let dir = Path::new(kept).parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if rofl::brk!("kept_orphans_ignored" => false; true) {
        sweep_orphans(dir);
    }
    if capped {
        fits(kept, words as u64 * 8)?;
    }
    let new = rofl::brk!("kept_shared_temp" => format!("{kept}.part"); format!("{kept}.{}.part", std::process::id()));
    let bytes = write(&new).map_err(|e| {
        let _ = std::fs::remove_file(&new);
        format!("{kept}: {e}")
    })?;
    if capped {
        make_room(dir, kept, &new, bytes, &[], true).inspect_err(|_| {
            let _ = std::fs::remove_file(&new);
        })?;
    }
    std::fs::rename(&new, kept).map_err(|e| format!("{kept}: {e}"))?;
    Ok(bytes)
}

/// The cache under its cap with a world of `bytes` written at `new` to be kept at `kept`: the older worlds pushed
/// out, oldest first; refused where what other processes are writing leaves no room.
fn make_room(dir: &Path, kept: &str, new: &str, bytes: u64, chain: &[rofl::volume::Kept], orphans: bool) -> Result<(), String> {
    let (cap, ignored) = (cap(), rofl::brk!("kept_cap_ignored" => true; false));
    // every file of the directory counts, a world another process is writing too
    let (mut older, mut others): (Vec<(std::time::SystemTime, u64, PathBuf)>, u64) = (Vec::new(), 0);
    // the storeroom of scans beside the cache's worlds is under the same cap: a scan pushed out is run again
    let scans = (dir.file_name().is_some_and(|n| n == "worlds")).then(|| dir.with_file_name("scans")).and_then(|d| std::fs::read_dir(d).ok());
    for e in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().chain(scans.into_iter().flatten().flatten()) {
        let (p, Ok(m)) = (e.path(), e.metadata()) else { continue };
        // (a scan run again is a folder, its parts in files)
        if m.is_dir() && p.extension().is_some_and(|x| x == "parts") {
            let len = std::fs::read_dir(&p).into_iter().flatten().flatten().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum();
            older.push((m.modified().unwrap_or(std::time::UNIX_EPOCH), len, p));
            continue;
        }
        if chain.iter().any(|b| p == Path::new(&b.path)) {
            others += m.len();
            continue;
        }
        if p == Path::new(kept) || p == Path::new(&new) || !m.is_file() {
            continue;
        }
        if p.extension().is_some_and(|x| x == "vol" || x == "mesh") || p.parent().and_then(Path::file_name).is_some_and(|d| d == "scans") {
            older.push((m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), p));
        } else if orphans {
            others += m.len();
        }
    }
    older.sort();
    let mut total: u64 = older.iter().map(|o| o.1).sum::<u64>() + others + bytes;
    for (_, len, p) in older {
        if total <= cap || ignored { break; }
        if !p.exists() { continue; }
        total = total.saturating_sub(push_out(dir, &p, len));
    }
    if total > cap && !ignored {
        return Err(format!("with what other processes are writing the cache would hold {}, over the cap of {} (ROFL_CACHE_GB)", size(total), size(cap)));
    }
    Ok(())
}

/// The kept world at `p`, of `len` bytes, removed, and the overlays read with it; the bytes gone.
fn push_out(dir: &Path, p: &Path, len: u64) -> u64 {
    let mut gone = 0;
    for o in overlays_of(dir, p) {
        let n = std::fs::metadata(&o).map(|m| m.len()).unwrap_or(0);
        if std::fs::remove_file(&o).is_ok() { gone += n; }
    }
    if std::fs::remove_file(p).is_ok() || p.is_dir() && std::fs::remove_dir_all(p).is_ok() { gone += len; }
    gone
}

/// Whether the cache named the file at `p` itself (`slot`, and what stands beside it): a world it makes again.
#[cfg(unix)]
fn own_name(p: &Path) -> bool {
    p.extension().is_some_and(|x| x == "vol" || x == "mesh")
        && p.file_name().and_then(|n| n.to_str()).and_then(|n| n.split('.').next()).is_some_and(|k| k.len() == 16 && k.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Whether a world is live from the slot at `p`, or being raised.
#[cfg(unix)]
fn is_live(p: &Path) -> bool {
    [".live", ".live.at"].iter().any(|e| std::os::unix::net::UnixStream::connect(format!("{}{e}", p.display())).is_ok())
}

/// `want` bytes free on the disk of the spill, for a run whose spill met its floor: where the cache is on that disk its
/// worlds go, the one asked longest ago first, but for those a process has open; none goes where all of them would not
/// do. A file a person named is never one of them, wherever it lies. Whether the disk has them now. The allocator calls
/// it: nothing here may go on disk itself.
#[cfg(unix)]
pub fn make_way(want: u64) -> bool {
    use std::os::unix::fs::MetadataExt;
    use std::sync::atomic::Ordering::Relaxed;
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    rofl::arena::in_heap(|| {
        let spill = rofl::engine::spill_dir();
        let short = || want.saturating_sub(free(spill).unwrap_or(0));
        if short() == 0 { return true; }
        let Some(dir) = cache_home().map(|h| h.join("rofl/worlds")) else { return false };
        let on = |p: &Path| std::fs::metadata(p).map(|m| m.dev()).ok();
        if on(&dir).is_none() || on(&dir) != on(spill) { return false; }
        let mut worlds: Vec<(std::time::SystemTime, u64, PathBuf)> = std::fs::read_dir(&dir).into_iter().flatten().flatten()
            .filter_map(|e| Some((e.path(), e.metadata().ok().filter(|m| m.is_file())?)))
            .filter(|(p, _)| own_name(p) && !is_live(p) && rofl::tmp::unheld(p))
            .map(|(p, m)| (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.blocks() * 512, p)).collect();
        if worlds.iter().map(|w| w.1).sum::<u64>() < short() { return false; }
        worlds.sort();
        for (_, len, p) in worlds {
            if short() == 0 { break; }
            let gone = push_out(&dir, &p, len);
            if gone == 0 { continue; }
            if rofl::engine::WAY_WORLDS.fetch_add(1, Relaxed) == 0 {
                eprintln!("spill: the disk under {} is at its floor: the kept worlds of {} nobody has open make way, the one asked longest ago first", spill.display(), dir.display());
            }
            rofl::engine::WAY_BYTES.fetch_add(gone, Relaxed);
        }
        short() == 0
    })
}

/// A world half written by a process that is gone (killed while it wrote): `<key>.vol.<pid>.new`, and the `.part`
/// its volume was written under. Nothing else removes it, and each may be a world's size.
fn sweep_orphans(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        // what a live world said on stderr, the world gone
        if let Some(sock) = name.strip_suffix(".live.err") {
            if !dir.join(format!("{sock}.live")).exists() {
                let _ = std::fs::remove_file(e.path());
            }
            continue;
        }
        // where a live world said what it was at, the world gone
        #[cfg(unix)]
        if name.ends_with(".live.at") {
            if std::os::unix::net::UnixStream::connect(e.path()).is_err() {
                let _ = std::fs::remove_file(e.path());
            }
            continue;
        }
        // an answer of a scan a live world read, or what it was asked and did not hold, the world gone (one just written
        // is of a world being raised)
        if let Some((sock, _)) = name.split_once(".live.scan").or_else(|| name.split_once(".live.asks")) {
            let old = || e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() > 600);
            if !dir.join(format!("{sock}.live")).exists() && old() {
                let _ = std::fs::remove_file(e.path());
            }
            continue;
        }
        let Some((_, rest)) = name.split_once(".vol.").or_else(|| name.split_once(".mesh.")) else { continue };
        let Some(pid) = rest.split('.').next().and_then(|p| p.parse::<u32>().ok()) else { continue };
        if !(name.ends_with(".new") || name.ends_with(".part")) || pid == std::process::id() {
            continue;
        }
        if !rofl::tmp::alive(pid) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Where a question verb keeps the world of `world` (the canonical walls and files) by itself: a file named by
/// that, the environment the engine reads and the engine, under `$XDG_CACHE_HOME/rofl/worlds` (else
/// `~/.cache/rofl/worlds`), beside the storeroom of scans. What else the world read is in the file's record,
/// compared when it is opened (`moved`).
pub fn slot(world: &[String], _files: &[String]) -> Option<String> {
    let home = cache_home()?;
    let key: &[String] = rofl::brk!("kept_key_ignores_walls" => _files; world);
    let named = format!("{}\0{}\0{}", key.join("\0"), env_now().join("\0"), engine());
    Some(home.join("rofl/worlds").join(format!("{}.vol", Sum::of(named.as_bytes()))).to_string_lossy().into_owned())
}

/// A kept world used again is the most recently used.
pub fn touch(kept: &str) {
    rofl::volume::touch(kept, seen().as_deref());
}

/// Where the volumes found whole are noted (`volume::check_seen`): beside the kept worlds.
pub fn seen() -> Option<PathBuf> {
    Some(cache_home()?.join("rofl/seen"))
}

/// `rofl down`: every world a question verb left live under the cache (`<slot>.mesh.live`) ended, its memory given back:
/// one that is being raised or takes a change too, wherever it is. What it ended, a line each: its process, what it
/// held and what it was at. A socket no world answers is taken out.
#[cfg(unix)]
pub fn down() {
    let Some(dir) = cache_home().map(|h| h.join("rofl/worlds")) else { return };
    let listed = |end: &str| -> Vec<PathBuf> {
        std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(end)).collect()
    };
    let mut n = 0;
    for p in listed(".live.at") {
        let Some(a) = end_now(&p) else { continue };
        n += 1;
        let said = |k: &str| a[k].as_str().unwrap_or("").to_string();
        eprintln!("lowered {}: process {}, {}, {}", p.with_extension("").display(), a["pid"], said("held"), said("at"));
    }
    // (one an engine before this one left live is asked where questions are, and hears it between two of them)
    for p in listed(".live") {
        match lower(&p, Some(std::time::Duration::from_secs(5))) {
            Some(true) => {
                n += 1;
                eprintln!("lowered {}", p.display());
            }
            Some(false) => eprintln!("{} is busy and another build's: it ends once it is done with what it is at", p.display()),
            None => {}
        }
    }
    rofl::tmp::sweep();
    eprintln!("{n} live world{} lowered", if n == 1 { "" } else { "s" });
}

/// The live world found at `at` ended where it is, and what it said it was at; back once its memory is the system's.
#[cfg(unix)]
fn end_now(at: &Path) -> Option<serde_json::Value> {
    use std::io::{BufRead, Read, Write};
    let Ok(mut c) = std::os::unix::net::UnixStream::connect(at) else {
        let _ = std::fs::remove_file(at);
        return None;
    };
    writeln!(c, "down").ok()?;
    let mut r = std::io::BufReader::new(c);
    let mut line = String::new();
    r.read_line(&mut line).ok()?;
    let _ = r.read_to_end(&mut Vec::new());
    serde_json::from_str(&line).ok()
}

/// The live world at `sock` told to end once it is done with what it is at: whether it did within `wait`, or none there.
#[cfg(unix)]
fn lower(sock: &Path, wait: Option<std::time::Duration>) -> Option<bool> {
    use std::io::{BufRead, Write};
    let Ok(mut c) = std::os::unix::net::UnixStream::connect(sock) else {
        let _ = std::fs::remove_file(sock);
        return None;
    };
    let mut line = String::new();
    let _ = c.set_read_timeout(wait);
    writeln!(c, "{{\"op\":\"close\"}}").ok()?;
    Some(std::io::BufReader::new(c).read_line(&mut line).is_ok())
}

/// The socket this run's own world is live at, or would be.
#[cfg(unix)]
pub static MINE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// The memory is short: of the worlds of other projects left live, the one asked longest ago is told to end (asked when
/// its lock was last touched). The looks at the memory go on meanwhile.
#[cfg(unix)]
pub fn lower_oldest() {
    static AT_IT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering::Relaxed;
    let Some(mine) = MINE.lock().unwrap().clone() else { return };
    if AT_IT.swap(true, Relaxed) { return; }
    std::thread::spawn(move || {
        let asked = |p: &Path| std::fs::metadata(format!("{}.lock", p.display())).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
        let mut others: Vec<PathBuf> = Path::new(&mine).parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "live") && p != Path::new(&mine)).collect();
        others.sort_by_key(|p| asked(p));
        if let Some(p) = others.iter().find(|p| lower(p, None) == Some(true)) {
            eprintln!("the memory is short: the live world asked longest ago is lowered ({})", p.display());
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
        AT_IT.store(false, Relaxed);
    });
}

#[cfg(not(unix))]
pub fn lower_oldest() {}

fn cache_home() -> Option<PathBuf> {
    std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache")))
}

fn env_now() -> Vec<String> {
    ENV.iter().filter_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()).map(|v| format!("{k}={v}"))).collect()
}

pub fn absolute(p: &str) -> String {
    std::env::current_dir().map_or_else(|_| p.to_string(), |d| d.join(p).to_string_lossy().into_owned())
}

/// A path as the reader of a message knows it: from the working directory when it lies below it.
pub fn shown(p: &str) -> String {
    let cwd = std::env::current_dir().unwrap_or_default();
    Path::new(p).strip_prefix(&cwd).map_or_else(|_| p.to_string(), |r| r.to_string_lossy().into_owned())
}

/// The record of a world evaluated from `args` that read `files` and whose scans are `scans`: refused when a scan
/// named nothing it read, since whether the world it brought in is stale could not be told.
pub fn record(args: &[String], world_files: &[String], units: &[Unit], files: &[String], scans: &[ScanUnit], cut: Option<u64>) -> Result<String, String> {
    scans_known(scans)?;
    Ok(stamped(args, world_files, units, stamps(files, scans), scans, cut))
}

/// The files a world read, `files` and what its scans read, each with its stamp as it stands now.
pub fn stamps(files: &[String], scans: &[ScanUnit]) -> Vec<Value> {
    let mut paths: Vec<PathBuf> = files.iter().map(|f| PathBuf::from(absolute(f))).collect();
    paths.extend(rofl::md::files_read().into_iter().map(|p| PathBuf::from(absolute(&p.to_string_lossy())))
        .filter(|_| rofl::brk!("kept_md_unread" => false; true)));
    if rofl::brk!("kept_scans_unread" => false; true) {
        paths.extend(scans.iter().flat_map(|s| s.read.iter().map(PathBuf::from)));
    }
    if let Ok(k) = std::env::var("ROFL_KERNEL_OVERRIDE") {
        if !k.is_empty() { paths.push(PathBuf::from(absolute(&k))); }
    }
    paths.sort();
    paths.dedup();
    paths.iter().map(|p| json!([p.to_string_lossy(), stamp(p)])).collect()
}

/// `record`, its files stamped before (`stamps`).
pub fn stamped(args: &[String], world_files: &[String], units: &[Unit], read: Vec<Value>, scans: &[ScanUnit], cut: Option<u64>) -> String {
    let cwd = (!scans.is_empty()).then(|| std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default());
    let units: Vec<Value> = units.iter().map(|u| json!([u.path, u.rules, runs(&u.facts), u.parts.iter().map(|p| json!([p.file, p.sum.to_string(), runs(&p.lemmas)])).collect::<Vec<_>>()])).collect();
    let scans: Vec<Value> = scans.iter().map(|s| json!([s.kind, s.path, s.text, s.cmd, s.read, runs(&s.facts), s.refused])).collect();
    json!({ "kept": 4, "args": args, "files": world_files, "engine": engine(), "env": env_now(), "cwd": cwd, "read": read, "units": units, "scans": scans, "cut": cut }).to_string()
}

/// Why a world whose scans are `scans` cannot be kept: a scan failed, or named nothing it read.
pub fn scans_known(scans: &[ScanUnit]) -> Result<(), String> {
    if let Some(s) = scans.iter().find(|s| s.cmd.is_some() && s.failed) {
        return Err(format!("the scan `{} {}` failed, so what it would have read is not known", s.cmd.as_deref().unwrap_or(""), s.text));
    }
    if let Some(s) = scans.iter().find(|s| s.cmd.is_some() && rofl::brk!("kept_blind_scans" => false; s.read.is_empty())) {
        return Err(format!("the scan `{} {}` named nothing it read (`-- reads: PATH`), so whether a kept world is stale could not be told", s.cmd.as_deref().unwrap_or(""), s.text));
    }
    Ok(())
}

/// What a kept world records of a scan it loaded: the request, the command, what it read, and the base facts it
/// brought (its `scan_done` row among them).
#[derive(Clone)]
pub struct ScanUnit {
    pub kind: String,
    pub path: String,
    pub text: String,
    pub cmd: Option<String>,
    pub read: Vec<String>,
    pub facts: Vec<u32>,
    /// the scan failed, and brought no facts
    pub failed: bool,
    /// what it left out, with why
    pub refused: Vec<String>,
}

impl ScanUnit {
    /// What the session's scan `r` brought, read against it.
    pub fn of(s: &mut rofl::session::Session, r: &rofl::engine::ScanRec) -> ScanUnit {
        ScanUnit { facts: s.facts_of(&r.unit).map(|f| f.0).unwrap_or_default(), ..ScanUnit::read(r) }
    }

    /// The scan `r` without what it brought.
    pub fn read(r: &rofl::engine::ScanRec) -> ScanUnit {
        ScanUnit { kind: r.kind.clone(), path: r.path.clone(), text: r.text.clone(), cmd: r.cmd.clone(), read: r.read.clone(), facts: Vec::new(), failed: r.unit.starts_with("scan_failed("), refused: rofl::session::refused(&r.unit) }
    }
}

/// Fact ids as runs of consecutive ids, each its first id and its length: a file's facts are mostly one run, so a
/// world's record grows with its files, not with its facts.
fn runs(ids: &[u32]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for &id in ids {
        match out.len() {
            l if l >= 2 && out[l - 2].checked_add(out[l - 1]) == Some(id) => out[l - 1] += 1,
            _ => out.extend([id, 1]),
        }
    }
    out
}

fn unruns(v: &Value) -> Option<Vec<u32>> {
    let w = v.as_array()?.iter().map(|x| x.as_u64().and_then(|n| u32::try_from(n).ok())).collect::<Option<Vec<u32>>>()?;
    if w.len() % 2 != 0 { return None; }
    Some(w.chunks_exact(2).flat_map(|r| r[0]..r[0].saturating_add(r[1])).collect())
}

pub fn parse(note: &str) -> Option<Record> {
    let v: Value = serde_json::from_str(note).ok()?;
    if v.get("kept")? != 4 { return None; }
    let strs = |k: &str| -> Option<Vec<String>> { v.get(k)?.as_array()?.iter().map(|x| x.as_str().map(str::to_string)).collect() };
    let read = v.get("read")?.as_array()?.iter().map(|r| Some((r.get(0)?.as_str()?.to_string(), r.get(1)?.as_str()?.to_string()))).collect::<Option<Vec<_>>>()?;
    let units = v.get("units")?.as_array()?.iter().map(|u| Some(Unit {
        path: u.get(0)?.as_str()?.to_string(),
        rules: u.get(1)?.as_str()?.to_string(),
        facts: unruns(u.get(2)?)?,
        parts: match u.get(3) {
            None => Vec::new(),
            Some(ps) => ps.as_array()?.iter().map(|p| Some(rofl::session::Part { file: p.get(0)?.as_str()?.to_string(), sum: p.get(1)?.as_str()?.parse().ok()?, lemmas: unruns(p.get(2)?)? })).collect::<Option<Vec<_>>>()?,
        },
    })).collect::<Option<Vec<_>>>()?;
    let (args, files) = (strs("args")?, strs("files")?);
    if files.len() > args.len() { return None; }
    let scans = v.get("scans")?.as_array()?.iter().map(|s| Some(ScanUnit {
        kind: s.get(0)?.as_str()?.to_string(),
        path: s.get(1)?.as_str()?.to_string(),
        text: s.get(2)?.as_str()?.to_string(),
        cmd: s.get(3)?.as_str().map(str::to_string),
        read: s.get(4)?.as_array()?.iter().map(|x| x.as_str().map(str::to_string)).collect::<Option<Vec<_>>>()?,
        facts: unruns(s.get(5)?)?,
        failed: false,
        refused: s.get(6).and_then(Value::as_array).into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect(),
    })).collect::<Option<Vec<_>>>()?;
    let cut = v.get("cut").and_then(|c| c.as_u64());
    Some(Record { args, files, engine: v.get("engine")?.as_str()?.to_string(), env: strs("env")?, cwd: v.get("cwd")?.as_str().map(str::to_string), read, units, scans, cut })
}

/// The header of the kept world at `p`, its sum not read: to choose among kept worlds before opening one.
pub fn peek(p: &str) -> Option<Record> {
    parse(&rofl::volume::note(p).ok()?)
}

/// What moved since the world was kept, as a sentence; None when nothing did.
pub fn moved(r: &Record, this_build: bool) -> Option<String> {
    if let Some(m) = r.engine_env_hold(this_build) {
        return Some(m);
    }
    if let Some(cwd) = &r.cwd {
        if std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default() != *cwd {
            return Some(format!("its scanners ran in {cwd}, and this run is in another directory"));
        }
    }
    let now: Vec<(String, String)> = r.read.iter().map(|(p, s)| (p.clone(), if holds(p, s) { String::new() } else { stamp(Path::new(p)) })).collect();
    let said = |gone: bool| -> Vec<String> { now.iter().filter(|(_, s)| !s.is_empty() && (s == "gone") == gone).map(|(p, _)| shown(p)).collect() };
    let list = |v: Vec<String>| if v.len() > 5 { format!("{} and {} more", v[..5].join(", "), v.len() - 5) } else { v.join(", ") };
    let (missing, changed) = (said(true), said(false));
    if !missing.is_empty() {
        return Some(format!("{} {} missing", list(missing.clone()), if missing.len() == 1 { "is" } else { "are" }));
    }
    (!changed.is_empty()).then(|| format!("{} changed since it was kept", list(changed)))
}

/// The files read by a kept world whose text changed since, where nothing else it was kept from moved (no file
/// gone, the engine, its environment and the directory the same): what a delta takes. None where something else moved.
pub fn changed(r: &Record, keep: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    if r.engine_env_hold(true).is_some() {
        return None;
    }
    if r.cwd.as_ref().is_some_and(|cwd| std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default() != *cwd) {
        return None;
    }
    let mut out = Vec::new();
    for (p, _) in r.read.iter().filter(|(p, s)| keep(p) && !holds(p, s)) {
        if stamp(Path::new(p)) == "gone" {
            return None;
        }
        out.push(shown(p));
    }
    Some(out)
}

/// Whether what `moved` said is a file gone: a run computing anew would only fail to read it.
pub fn missing(said: &str) -> bool {
    said.ends_with(" missing")
}
