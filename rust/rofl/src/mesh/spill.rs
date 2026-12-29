//! THE SPILL (owner, 2026-12-06: "if the whole world does not fit in memory, spill to disk and go on counting: slower,
//! but an engine that needs 128 GB finishes on 16 GB"). Past the memory it may use (`crate::engine::MEMORY_FULL`, the
//! watcher's word, bin/rofl/memory.rs; `ROFL_MEMORY` forces the budget) the mesh engine does not stop while there is
//! disk. What a worker wrote once and only reads after goes to files mapped shared (bin/rofl/seed.rs, `large`):
//! - every sealed batch of an arrangement, its rows sorted: read by a binary search over those rows once on disk,
//!   with no hash index beside them in the heap (a table on disk thrashes; a sorted run read by halving touches
//!   log n pages, the first ones hot);
//! - every relation's rows and its derivations, written at their end and read in place.
//!
//! The heap keeps what is written anywhere: the dedup table of each relation, the dictionary, the round's buffers.
//! From the wall met on, every column a worker makes is a file from the start (`DATA_ON_DISK`), until a quarter of the
//! memory is free again (`due`); the columns it made before are moved by the worker itself, under its own shard's write lock, at its next seal (`due`), never
//! from another thread under a writer's feet. While the wall stays met the workers are asked to move again, at most
//! every few looks of the watcher. Only a full disk (`SPILL_DISK_FULL`: no spill file could be had, or not without
//! eating the reserve) lets the wall stop the world as before, its hole `memory_exhausted`.
//!
//! Spill files have no name (`O_TMPFILE`), or are unlinked as they are made where the system makes none so: it takes
//! their space back when the process ends, whatever way it ends (a panic, exit 70 at a lost peer, a kill). Each process
//! of a cluster spills on its own.
use crate::mesh::store::{Arrangement, Set};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicU64};

/// Bumped each time the workers are asked to move their columns to disk.
static EPOCH: AtomicU64 = AtomicU64::new(0);
/// When the last ask was made, in milliseconds since the first.
static ASKED_AT: AtomicU64 = AtomicU64::new(0);
/// The bytes moved by the workers (the rest of `SPILL_WRITTEN` was made on disk from the start).
pub static MOVED: AtomicU64 = AtomicU64::new(0);
static SAID: AtomicBool = AtomicBool::new(false);
/// The mesh engine met the wall and spills.
static STARTED: AtomicBool = AtomicBool::new(false);

fn clock() -> u64 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// Whether the spill is off: `ROFL_SPILL=0` (the wall then stops the world at once, as before the spill).
pub fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("ROFL_SPILL").is_ok_and(|v| v == "0" || v == "off"))
}

/// The memory wall met: true where the spill answers it and the world goes on, false where it cannot (no spill, or
/// the disk is full too) and the world must stop.
pub fn press() -> bool {
    use crate::engine::{DATA_ON_DISK, SPILL_DISK_FULL};
    if off() || SPILL_DISK_FULL.load(Relaxed) || cfg!(not(unix)) {
        return false;
    }
    let now = clock();
    // (the flag of its own: the data may be on disk already, put there by the kernel's engine at the same wall)
    if !STARTED.swap(true, Relaxed) {
        DATA_ON_DISK.store(true, Relaxed);
        ASKED_AT.store(now, Relaxed);
        EPOCH.fetch_add(1, Relaxed);
        if !SAID.swap(true, Relaxed) && crate::mesh::eval::trace() {
            eprintln!("spill: the memory wall met ({}): columns go to disk from here", crate::engine::memory_said());
        }
        return true;
    }
    DATA_ON_DISK.store(true, Relaxed);
    let at = ASKED_AT.load(Relaxed);
    if now >= at + 5 * crate::engine::watch_every_ms() && ASKED_AT.compare_exchange(at, now, Relaxed, Relaxed).is_ok() {
        EPOCH.fetch_add(1, Relaxed);
    }
    true
}

/// Whether this worker has columns to move since it last looked (`seen`: the last ask it answered). Where what was moved
/// left a quarter of the memory free, the columns made from here on stay in the heap until the wall is met again.
#[inline]
pub fn due(seen: &mut u64) -> bool {
    use crate::engine::{DATA_ON_DISK, MEMORY_LIMIT, MEMORY_USED};
    let e = EPOCH.load(Relaxed);
    if e == *seen && STARTED.load(Relaxed) && DATA_ON_DISK.load(Relaxed) && MEMORY_USED.load(Relaxed) < MEMORY_LIMIT.load(Relaxed) / 4 * 3 {
        DATA_ON_DISK.store(false, Relaxed);
    }
    if e == *seen {
        return false;
    }
    *seen = e;
    true
}

#[cfg(unix)]
fn on_disk<T>(v: &[T]) -> bool {
    crate::engine::on_disk(v.as_ptr() as *const u8)
}

/// `v` moved to a column made now: on disk where it is large enough and the disk has room.
#[cfg(unix)]
fn moved<T: Copy>(v: &mut Vec<T>) {
    let bytes = v.capacity() * std::mem::size_of::<T>();
    if v.is_empty() || bytes < crate::engine::spill_min() || on_disk(v) {
        return;
    }
    let mut n: Vec<T> = crate::arena::appended(|| Vec::with_capacity(v.len()));
    if !on_disk(&n) {
        return;
    }
    n.extend_from_slice(v);
    MOVED.fetch_add((v.len() * std::mem::size_of::<T>()) as u64, Relaxed);
    *v = n;
}

/// A worker's arrangements, its batches' rows moved to disk and their indexes let go.
#[cfg(unix)]
pub fn arrangements(arrs: &mut [Arrangement]) {
    for a in arrs {
        a.spill(&mut |rows| {
            moved(rows);
            on_disk(rows)
        });
    }
}

/// Rows read before the wall was met, moved to disk.
#[cfg(unix)]
pub fn rows(v: &mut Vec<u64>) {
    moved(v);
}

/// A worker's relations, their rows and derivations moved to disk.
#[cfg(unix)]
pub fn sets(sets: &mut [Set]) {
    for s in sets {
        s.spill(&mut |v| moved(v));
    }
}

/// Whether the memory is filled so far that what the evaluation reads no more is moved out before the wall is met: at
/// the wall everything goes, the dictionary and the rows the running layer reads among it.
pub fn warm() -> bool {
    use crate::engine::{MEMORY_LIMIT, MEMORY_USED, SPILL_DISK_FULL};
    let may = MEMORY_LIMIT.load(Relaxed);
    may > 0 && MEMORY_USED.load(Relaxed) >= may / 8 * 5 && !off() && !SPILL_DISK_FULL.load(Relaxed)
}

/// A relation no layer concludes any more: its derivations moved to disk, and its rows too where none reads them.
#[cfg(unix)]
pub fn cool(s: &mut Set, unread: bool) {
    crate::arena::cooled(|| if unread { s.spill(&mut |v| moved(v)) } else { s.spill_derivations(&mut |v| moved(v)) });
}
#[cfg(not(unix))]
pub fn cool(_: &mut Set, _: bool) {}

/// The dictionary's values moved to disk, once per ask, by the first worker to answer it (the shards are shared).
pub fn dictionary() {
    static DONE: AtomicU64 = AtomicU64::new(0);
    let e = EPOCH.load(Relaxed);
    let d = DONE.load(Relaxed);
    if d < e && DONE.compare_exchange(d, e, Relaxed, Relaxed).is_ok() {
        let n = crate::mesh::val::dict().freeze((crate::engine::spill_min() / 64).max(16));
        DICT_MOVED.fetch_add(n as u64, Relaxed);
    }
}

/// The places of rows the relations' dedup tables moved to disk (`Set::freeze`).
pub static TABLE_MOVED: AtomicU64 = AtomicU64::new(0);
/// The values of the dictionary moved to disk.
pub static DICT_MOVED: AtomicU64 = AtomicU64::new(0);

#[cfg(not(unix))]
pub fn arrangements(_: &mut [Arrangement]) {}
#[cfg(not(unix))]
pub fn sets(_: &mut [Set]) {}
#[cfg(not(unix))]
pub fn rows(_: &mut Vec<u64>) {}

/// Whether a batch made now keeps its rows on disk, read without an index.
#[inline]
pub fn unindexed(rows: &[u64]) -> bool {
    #[cfg(unix)]
    {
        crate::engine::DATA_ON_DISK.load(Relaxed) && crate::engine::on_disk(rows.as_ptr() as *const u8)
    }
    #[cfg(not(unix))]
    {
        let _ = rows;
        false
    }
}

/// `f`, whose new or grown vector is a column, on disk past the wall.
#[inline]
pub fn column<R>(f: impl FnOnce() -> R) -> R {
    crate::arena::appended(f)
}

/// `f`, a copy of `bytes` made after the evaluation (the state kept, the rows of the image): a column, on disk where
/// the spill has started or where the copy would pass the memory it may use. The evaluation's own walls are no longer
/// looked at then, and a copy that passed them would meet the edge where the system kills.
pub fn copy<R>(bytes: usize, f: impl FnOnce() -> R) -> R {
    ahead(bytes);
    column(f)
}

/// The rows of the facts given, held from before the evaluation to its end for nobody but the world kept, laid in a file
/// meanwhile; few of them, or where no file can be written, stay where they are.
pub struct Aside(Option<(std::fs::File, std::path::PathBuf, Vec<usize>)>);

impl Aside {
    pub fn put(facts: &mut crate::mesh::resume::Facts) -> Aside {
        use std::io::Write;
        if facts.iter().map(|f| f.2.len()).sum::<usize>() < 1 << 20 {
            return Aside(None);
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = crate::tmp::at(&format!("given-{}", NEXT.fetch_add(1, Relaxed)));
        let written = || -> std::io::Result<std::fs::File> {
            let mut f = std::fs::File::options().read(true).write(true).create_new(true).open(&path)?;
            facts.iter().try_for_each(|x| f.write_all(crate::mesh::image::bytes(&x.2)))?;
            Ok(f)
        };
        let f = written();
        // (a file open and without a name goes with the process, however that ends; one the system keeps goes when read)
        let _ = std::fs::remove_file(&path);
        Aside(f.ok().map(|f| (f, path, facts.iter_mut().map(|x| std::mem::take(&mut x.2).len()).collect())))
    }

    /// The rows back in their places.
    pub fn back(self, facts: &mut crate::mesh::resume::Facts) -> std::io::Result<()> {
        use std::io::{Read, Seek};
        let Some((mut f, path, lens)) = self.0 else { return Ok(()) };
        f.rewind()?;
        for (x, n) in facts.iter_mut().zip(lens) {
            x.2 = vec![0; n];
            f.read_exact(crate::mesh::image::bytes_mut(&mut x.2))?;
        }
        drop(f);
        let _ = std::fs::remove_file(path);
        Ok(())
    }
}

/// `bytes` are about to be made at once, between two looks at the memory: the spill starts now where they would pass it.
pub fn ahead(bytes: usize) {
    use crate::engine::{DATA_ON_DISK, MEMORY_LIMIT, MEMORY_USED};
    let may = MEMORY_LIMIT.load(Relaxed);
    if !DATA_ON_DISK.load(Relaxed) && may > 0 && MEMORY_USED.load(Relaxed).saturating_add(bytes as i64) >= may {
        press();
    }
}

/// Whether a copy of `bytes` fits the memory the process may use, or the disk under it above the spill's reserve. Where
/// nothing measures the memory, it is taken to.
pub fn room_for(bytes: usize) -> bool {
    use crate::engine::{MEMORY_LIMIT, MEMORY_USED};
    let may = MEMORY_LIMIT.load(Relaxed);
    if may <= 0 || MEMORY_USED.load(Relaxed).saturating_add(bytes as i64) < may {
        return true;
    }
    !off() && (disk_free() > bytes as u64 + crate::engine::spill_reserve() || crate::engine::way_for(bytes as u64))
}

/// The free bytes of the disk the spill writes to; 0 where they are not known.
fn disk_free() -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(crate::engine::spill_dir().as_os_str().as_bytes()) else { return 0 };
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: a valid C string and a zeroed statvfs written by the call
        #[allow(clippy::unnecessary_cast)]
        return if unsafe { libc::statvfs(c.as_ptr(), &mut st) } == 0 { st.f_bavail as u64 * st.f_frsize as u64 } else { 0 };
    }
    #[cfg(not(unix))]
    0
}

/// The run asks why the world is slow and names no question (`rofl explain` without `--ask`): every layer of it runs, and
/// it leaves half of the disk that is free now, for the rules that filled the other half are the answer.
pub fn keep_half() {
    crate::engine::SPILL_KEEPS.fetch_max(disk_free() / 2, Relaxed);
}

/// Room for `n` more in `v`, a buffer a round fills: past the wall it grows as a column, on disk.
#[inline]
pub fn room<T>(v: &mut Vec<T>, n: usize) {
    if v.capacity() < v.len() + n && crate::engine::DATA_ON_DISK.load(Relaxed) {
        let more = v.len().max(n);
        column(|| v.reserve(more));
    }
}

/// What the spill did, said once at the end on stderr where it did anything: the bytes written to disk, moved
/// there by the workers, on disk at most.
pub fn report() {
    static SAID_END: AtomicBool = AtomicBool::new(false);
    let w = crate::engine::SPILL_WRITTEN.load(Relaxed);
    // the policy's own run (scoped) ends before the world's: the world's end says it
    if w == 0 || crate::mesh::INNER.load(Relaxed) > 0 || SAID_END.swap(true, Relaxed) {
        return;
    }
    let mb = |b: u64| format!("{:.1} MB", b as f64 / (1u64 << 20) as f64);
    eprintln!(
        "spill: {} written to disk ({} bytes, {} of them moved from the heap), {} on disk at most, in {}{}",
        mb(w),
        w,
        MOVED.load(Relaxed),
        mb(crate::engine::SPILL_PEAK.load(Relaxed).max(0) as u64),
        crate::engine::spill_dir().display(),
        if crate::engine::SPILL_DISK_FULL.load(Relaxed) { "; the disk filled" } else { "" }
    );
    let worlds = crate::engine::WAY_WORLDS.load(Relaxed);
    if worlds > 0 {
        eprintln!("spill: {worlds} kept world{} made way for it on that disk, {}, asked longest ago; a question of one computes it again", if worlds == 1 { "" } else { "s" }, mb(crate::engine::WAY_BYTES.load(Relaxed)));
    }
    if let Some((r, w)) = device_io() {
        eprintln!("spill: the device read {} and wrote {} for this process (what a file let go before its pages were written back never reaches the disk)", mb(r), mb(w));
    }
    let (hot, cold) = crate::mesh::val::dict().len();
    eprintln!("spill: dictionary {hot} values in the heap, {cold} on disk ({} moved); dedup tables: {} rows' places moved to disk", DICT_MOVED.load(Relaxed), TABLE_MOVED.load(Relaxed));
}

/// The bytes this process made the storage device read and write, as the system counts them.
#[cfg(target_os = "macos")]
fn device_io() -> Option<(u64, u64)> {
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    // SAFETY: a zeroed rusage_info_v2 the call writes
    let ok = unsafe { libc::proc_pid_rusage(std::process::id() as i32, libc::RUSAGE_INFO_V2, &mut info as *mut _ as *mut libc::rusage_info_t) };
    (ok == 0).then_some((info.ri_diskio_bytesread, info.ri_diskio_byteswritten))
}
#[cfg(target_os = "linux")]
fn device_io() -> Option<(u64, u64)> {
    let t = std::fs::read_to_string("/proc/self/io").ok()?;
    let f = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.trim().parse::<u64>().ok());
    Some((f("read_bytes:")?, f("write_bytes:")?))
}
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn device_io() -> Option<(u64, u64)> {
    None
}
