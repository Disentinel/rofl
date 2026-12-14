//! A ROUND'S DELTA SPLIT OVER THREADS (w_workers_by_key, docs/staged-evaluation.md decision 7).
//!
//! A rule body is solved a premise at a time over every partial solution so far (`solve_body_seeds`). A premise that
//! only reads the store is, for each partial solution, a set of candidate rows read and unified. Both are cut over
//! threads: the partial solutions into runs, each run finding its candidates on its own thread, and the candidates
//! into pieces, each unified on its own thread; the matches are put back in the order of the solutions and of the
//! candidates, which is the order one thread finds them in. Nothing is written while the threads read: a firing
//! concludes once its body is solved, and what a read would merge or index first is merged and indexed before the
//! threads start, as the first read would. A read the threads still find unprepared gives the premise back to the
//! written path of `solve_body_seeds`.
//!
//! The walls and the watcher stay on one thread: the rows held are counted solution by solution as one thread counts
//! them, and every read is noted with its solution, in order. So a wall falls where it fell and the answers are the
//! same, byte for byte, on any number of threads.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

/// How a premise's matching is split: over how many threads, from how many partial solutions (finding the
/// candidates) and candidate rows (unifying them), in pieces of how many rows.
#[derive(Clone, Copy, Debug)]
pub struct Split {
    pub threads: usize,
    pub sols: usize,
    pub rows: usize,
    pub piece: usize,
}

impl Default for Split {
    fn default() -> Split {
        Split { threads: std::thread::available_parallelism().map_or(1, |n| n.get()), sols: 256, rows: 4096, piece: 1024 }
    }
}

// SAFETY: the store and the heap share their bases through `Rc`, which is why neither is `Sync`. The threads only
// dereference them: nothing on the read path below clones or drops an `Rc`, so no reference count is touched, and
// nothing writes the store or the heap until every thread has returned (`std::thread::scope`).

/// The threads kept for `spread`, each waiting for a batch.
static POOL: Mutex<Vec<std::sync::mpsc::Sender<Arc<Batch>>>> = Mutex::new(Vec::new());

/// The kept threads forgotten: a forked child has none of them, and their channels' locks may be held as they were
/// at the fork, so not even dropped.
pub(crate) fn forget_threads() {
    std::mem::forget(std::mem::take(&mut *POOL.lock().unwrap_or_else(|e| e.into_inner())));
}

/// One `spread` call: the tasks, the next to take, the threads still holding it, and whether a task panicked.
struct Batch {
    f: *const (dyn Fn(usize) + Sync),
    n: usize,
    next: AtomicUsize,
    held: Mutex<usize>,
    gone: Condvar,
    panicked: AtomicBool,
}

// SAFETY: `f` is a `Sync` closure that `spread` keeps alive until no thread holds the batch.
unsafe impl Send for Batch {}
unsafe impl Sync for Batch {}

impl Batch {
    fn work(&self) {
        loop {
            let k = self.next.fetch_add(1, Ordering::Relaxed);
            if k >= self.n {
                break;
            }
            // SAFETY: as for the type.
            unsafe { (*self.f)(k) };
        }
    }

    fn help(&self) {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.work())).is_err() {
            self.panicked.store(true, Ordering::Relaxed);
        }
        let mut held = self.held.lock().unwrap();
        *held -= 1;
        if *held == 0 {
            self.gone.notify_one();
        }
    }
}

/// `f` over `0..n`, on `threads` threads when `wide`, the results in the order of the indexes.
pub(crate) fn spread<T: Send>(threads: usize, n: usize, wide: bool, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if !wide || threads < 2 || n < 2 {
        return (0..n).map(f).collect();
    }
    // (the kept threads serve one batch at a time: where another unit has them, this one goes alone)
    let Ok(mut pool) = POOL.try_lock() else { return (0..n).map(f).collect() };
    let out: Vec<Mutex<Option<T>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let task = |k: usize| *out[k].lock().unwrap() = Some(f(k));
    let task: &(dyn Fn(usize) + Sync) = &task;
    // SAFETY: the lifetime is erased for the kept threads; this call returns only once none of them holds the batch.
    let task: *const (dyn Fn(usize) + Sync) = unsafe { std::mem::transmute(task) };
    while pool.len() + 1 < threads {
        let (tx, rx) = std::sync::mpsc::channel::<Arc<Batch>>();
        std::thread::spawn(move || rx.into_iter().for_each(|b| b.help()));
        pool.push(tx);
    }
    let helpers = (threads - 1).min(n - 1);
    let b = Arc::new(Batch { f: task, n, next: AtomicUsize::new(0), held: Mutex::new(helpers), gone: Condvar::new(), panicked: AtomicBool::new(false) });
    for tx in &pool[..helpers] {
        tx.send(b.clone()).unwrap();
    }
    let mine = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| b.work()));
    let mut held = b.held.lock().unwrap();
    while *held > 0 {
        held = b.gone.wait(held).unwrap();
    }
    drop(held);
    drop(pool);
    if let Err(p) = mine {
        std::panic::resume_unwind(p);
    }
    assert!(!b.panicked.load(Ordering::Relaxed), "a thread matching a premise panicked");
    out.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

/// What the threads only read.
pub(crate) struct Read<T>(pub(crate) T);

impl<T> Read<T> {
    pub(crate) fn get(&self) -> &T {
        &self.0
    }
}
// SAFETY: nothing is written while a batch reads it (`Frozen`).
unsafe impl<T> Sync for Read<T> {}
