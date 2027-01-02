//! One worker of the evaluation, the same on a thread and on a node. A time is (layer, round, hop): a new fact
//! of round r is put into the arrangements at hop 0 of round r+1 and starts its plans when every worker is past
//! that hop; a partial solution goes to the worker of the next key at the next hop; a derived fact goes to the
//! worker of its hash, which drops it if it is held already. Timely says when a time is over everywhere.

use crate::mesh::form::BRIEF;
use crate::mesh::plan::{AggDef, Program, Step, Ver, B, M, T};
use crate::mesh::store::{Arrangement, Ins, Order, Set};
use crate::mesh::dense::prefetch;
use crate::mesh::pack::WIDE;
use crate::mesh::val::{self, Val};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Msg {
    pub to: u32,
    pub data: Vec<u64>,
}

const DER: u64 = 1 << 60;
const INS: u64 = 2 << 60;
const PRB: u64 = 3 << 60;
/// The words a worker's outboxes hold before it stops firing to send them.
const OUT_CAP: usize = 1 << 22;

/// The news of round `r`, with room for one more: past the memory wall they grow on disk.
#[inline]
fn news_in<'a>(news: &'a mut BTreeMap<u64, Vec<(u32, u32)>>, spare: &mut Vec<(u32, u32)>, r: u64) -> &'a mut Vec<(u32, u32)> {
    let v = news.entry(r).or_insert_with(|| std::mem::take(spare));
    crate::mesh::spill::room(v, 1);
    v
}

/// The rows of a round's inserts, each `[INS | store, row]`, put in the arrangements they are of.
fn put_in(mine: &mut [Arrangement], recs: &[u64]) {
    let mut i = 0;
    while i < recs.len() {
        let a = (recs[i] & !KIND) as usize;
        if recs[i] & KIND == FAR {
            let n = mine[a].ks.len();
            mine[a].far.extend(&recs[i + 1..i + 1 + n]);
            i += 1 + n;
            continue;
        }
        let w = mine[a].w;
        let to = if recs[i] & KIND == KIL { &mut mine[a].kills } else { &mut mine[a].pending };
        crate::mesh::spill::room(to, 1 + w);
        if w == 0 {
            // a fact of no columns: one mark that it holds
            to.push(0);
        } else {
            to.extend_from_slice(&recs[i + 1..i + 1 + w]);
        }
        i += 1 + w;
    }
}

/// Of a round's values of a join lattice's cell, the last: the join of what the round brought. (A cell is one
/// worker's, and its rows come in the order it said them.)
fn joined_once(rows: &mut Vec<Val>, w: usize, at: usize) {
    if rows.len() < 2 * w {
        return;
    }
    let mut cells: crate::mesh::HashMap<Vec<Val>, usize> = Default::default();
    let mut n = 0;
    for i in (0..rows.len()).step_by(w) {
        let mut key = rows[i..i + w].to_vec();
        let v = key.remove(at);
        let to = *cells.entry(key).or_insert(n);
        if to == n {
            rows.copy_within(i..i + w, n);
            n += w;
        } else {
            rows[to + at] = v;
        }
    }
    rows.truncate(n);
}

/// What the outboxes may hold now: past the memory wall an eighth, so that a round's messages in flight stay small.
#[inline]
fn out_cap() -> usize {
    if crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) { OUT_CAP >> 3 } else { OUT_CAP }
}
const DCT: u64 = 4 << 60;
/// The key hashes of a row placed in another process, for a reader's presence check.
const FAR: u64 = 5 << 60;
/// A fact a change took out (or held after all), told to every worker: [MARK | held, its id].
const MARK: u64 = 6 << 60;
/// A row a change takes out of an arrangement: [KILL | store, row].
const KIL: u64 = 7 << 60;
/// An aggregate's group whose members a change moved, told to the worker that folds it: [RFD | into, key].
const RFD: u64 = 8 << 60;
/// A lattice's cell a change emptied, told to every worker: its rules' premises that name its key fire again in the
/// layer's ADD (`[RSD | rel, key]`).
const RSD: u64 = 9 << 60;
const KIND: u64 = 15 << 60;
/// On a derived fact sent: it is not known to hold, only that a hole may have left it out.
const UNKBIT: u64 = 1 << 59;
/// A derivation a negation broke, sent to its fact's owner.
const NEGBIT: u64 = 1 << 58;
/// In a news entry: the row is of the relation's unknowns.
const UNEWS: u32 = 1 << 31;
/// In a news entry: the row starts the plans that negate its relation.
const NNEWS: u32 = 1 << 30;
/// In a round's news, a pair of a tree's closure a change took out or brought, by its place in the tree's `gone` then `come`.
const PNEWS: u32 = 1 << 29;
/// A row a rule come since the world was kept fires: only that rule's plan reads it.
const FNEWS: u32 = 1 << 28;
/// In a news entry: the row fires only the plans that conclude a lattice, for the cells a change emptied.
const RNEWS: u32 = 1 << 27;

/// The tick this evaluation is of, as a hole names a cell or a staged conclusion.
pub static TICK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

pub fn tick() -> i64 {
    TICK.load(std::sync::atomic::Ordering::Relaxed)
}

/// The value a hole left unknown: where a tuple's argument was not bound, or a group's value could not be had.
pub fn unk() -> Val {
    static U: std::sync::OnceLock<Val> = std::sync::OnceLock::new();
    *U.get_or_init(|| val::dict().atom("$unknown_value"))
}

/// An open argument: what an answer on demand leaves unbound holds for any value. A row of it matches every value there.
pub fn any() -> Val {
    static A: std::sync::OnceLock<Val> = std::sync::OnceLock::new();
    *A.get_or_init(|| val::dict().atom("$any_value"))
}

fn has_unk(t: &T, slots: &[Val]) -> bool {
    match t {
        T::Var(v) => crate::mesh::label::wild(slots[*v as usize]),
        T::Const(c) => *c == unk(),
        T::Func(_, a) => a.iter().any(|x| has_unk(x, slots)),
    }
}

/// A term with an unknown somewhere in it.
fn unk_in(v: Val) -> bool {
    crate::walk::any(v, |v, todo| {
        todo.extend(val::dict().args_of(v));
        crate::mesh::label::wild(v)
    })
}

/// An unknown no label tells from another: any number of values. A labeled one is one value, whichever it is.
fn any_number(v: Val) -> bool {
    crate::walk::any(v, |v, todo| {
        if !crate::mesh::label::is_label(v) {
            todo.extend(val::dict().args_of(v));
        }
        v == unk()
    })
}

fn reads_unk(t: &T, slots: &[Val]) -> bool {
    match t {
        T::Var(v) => unk_in(slots[*v as usize]),
        T::Const(c) => *c == unk(),
        T::Func(_, a) => a.iter().any(|x| reads_unk(x, slots)),
    }
}

/// Whether an unknown row's value `r` could be what a premise asks, `k`: equal, or either not known, a labeled one
/// unless it is known not to be the other.
fn meets(r: Val, k: Val) -> bool {
    use crate::mesh::label::{admits, is_label};
    !crate::walk::any((r, k), |(r, k), todo| {
        let may = r == k || r == unk() || k == unk() || is_label(k) || is_label(r) && admits(r, k)
            || val::is_func(r) && val::is_func(k) && match (val::dict().get(r), val::dict().get(k)) {
                (Some(val::Entry::Func(f, xs)), Some(val::Entry::Func(g, ys))) => {
                    let same = f == g && xs.len() == ys.len();
                    todo.extend(xs.into_iter().zip(ys));
                    same
                }
                _ => false,
            };
        !may
    })
}

/// `pattern` over a value with unknowns in it: one matches anything there, and what it would bind is unknown.
fn pattern_unk(t: &T, v: Val, fresh: &[u16], set: &mut u64, slots: &mut [Val]) -> bool {
    match t {
        T::Const(c) => meets(v, *c),
        T::Var(x) => match fresh.iter().position(|f| f == x) {
            Some(i) if *set & (1 << i) == 0 => {
                *set |= 1 << i;
                slots[*x as usize] = v;
                true
            }
            _ => meets(v, slots[*x as usize]),
        },
        T::Func(_, args) if crate::mesh::label::wild(v) => args.iter().all(|a| pattern_unk(a, unk(), fresh, set, slots)),
        T::Func(name, args) => matches!(val::dict().get(v), Some(val::Entry::Func(n, vs)) if n == *name && vs.len() == args.len() && args.iter().zip(vs.iter()).all(|(a, x)| pattern_unk(a, *x, fresh, set, slots))),
    }
}

/// A row of unknowns against what a premise asks: its unknown value matches anything, and binds unknown.
fn matches_unk(m: &M, v: Val, slots: &mut [Val]) -> bool {
    match m {
        M::Bind(s) => {
            slots[*s as usize] = v;
            true
        }
        M::Eq(s) => meets(v, slots[*s as usize]),
        M::Is(c) => meets(v, *c),
        M::Pat(t, fresh) => pattern_unk(t, v, fresh, &mut 0, slots),
    }
}

/// Marks a relation of the facts given whose rows are unknown.
pub const UNKNOWN_FACT: usize = 1 << 40;
/// An unknown fact a tick before staged: a lattice's cell it falls in is a hole of this tick.
pub const STAGED_UNKNOWN: usize = 1 << 41;

/// The store of a relation's unknowns: after every arrangement, one per relation, all of it with one worker.
pub fn ustore(prog: &Program, rel: usize) -> usize {
    prog.stores.len() + rel
}

/// THE MEMORY WALL met (`crate::engine::MEMORY_FULL`, set by the watcher) is answered by the spill (mesh/spill.rs):
/// the world goes on with its columns on disk. Only where the spill cannot (the disk full too, or `ROFL_SPILL=0`)
/// is no fact derived after it, and the world ends as at a step wall, its answers partial, with the hole
/// `memory_exhausted`.
pub static MEM_WALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// THE CLOCK WALL: a caller's `limit.ms` (rofl serve), the milliseconds after `trace_start` past which the world
/// stops as at the step budget, its hole `budget_exhausted`, what it spent `spent(ms, ..)`; 0, none. It is the
/// run's own (mesh::Scope): the kernel's policy evaluated inside it has none.
pub static DEADLINE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The caller's limit in milliseconds, said by the wall's shrug.
pub static CLOCK_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static CLOCK_WALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// THE NESTING WALL: a rule that wraps a term in itself without end (`p(f(T)) :- p(T)`) makes a term a level deeper
/// each round. One nested deeper than `NEST_MOST` stops the world as at the step budget, its hole `nesting_exhausted`;
/// what is said of it names the rule. News are looked at each
/// `NEST_EACH` rounds, `NEST_NEWS` of them: a layer of fewer rounds, as nearly every one is, pays nothing.
pub static NEST_WALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The nesting wall was met since the caller last took this (rofl serve says `"stopped":"nesting"`), and by which rule.
pub static NEST_STOPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static NEST_BY: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
pub const NEST_MOST: usize = 10_000;
const NEST_EACH: u64 = 256;
const NEST_NEWS: usize = 64;

/// What the nesting wall says.
pub fn nest_said() -> String {
    format!("a term is nested over {NEST_MOST} deep, which a rule that wraps it without end does: {}", NEST_BY.lock().unwrap())
}

/// Whether `t`, written in a rule, builds a term named `name` around a variable.
fn wraps(t: &T, name: Val) -> bool {
    fn open(t: &T) -> bool {
        match t {
            T::Var(_) => true,
            T::Const(_) => false,
            T::Func(_, a) => a.iter().any(open),
        }
    }
    matches!(t, T::Func(n, a) if *n == name && a.iter().any(open) || a.iter().any(|x| wraps(x, name)))
}

/// A caller's `limit.bytes` (rofl serve): past this many bytes the process holds, the world stops at the memory
/// wall; 0, none. The run's own, as `DEADLINE`.
pub static BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// A scoped run that meets the memory wall of the machine as a run of its own does (rofl serve's world); the kernel's
/// policy, scoped inside it, does not.
pub static WALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Told to stop by whoever watches it (`kill -USR1`): the clock wall, met now.
pub static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// From here on SIGUSR1 stops the world as its time run out would: it answers what it has whole, and keeps it.
#[cfg(unix)]
pub fn hear() {
    extern "C" fn told(_: libc::c_int) {
        TOLD.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // SAFETY: the handler only stores an atomic
    unsafe { libc::signal(libc::SIGUSR1, told as *const () as libc::sighandler_t) };
}

#[cfg(not(unix))]
pub fn hear() {}

/// The clock wall was met since the caller last took this (rofl serve says `"stopped":"clock"`).
pub static CLOCK_STOPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The layer the evaluation is in: every one below it whole, no wall having stopped it before the layer began.
pub static WHOLE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Whether a wall of what the machine gives, or the nesting wall, already stopped the world, nothing measured anew.
#[inline]
pub fn stopped() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    MEM_WALL.load(Relaxed) || CLOCK_WALL.load(Relaxed) || NEST_WALL.load(Relaxed)
}

/// Whether a wall of what the machine gives (memory, the caller's clock) stops the world here.
#[inline]
pub fn walled() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    if stopped() {
        return true;
    }
    let d = DEADLINE.load(Relaxed);
    if d > 0 && elapsed_ms() >= d || TOLD.load(Relaxed) {
        CLOCK_WALL.store(true, Relaxed);
        CLOCK_STOPPED.store(true, Relaxed);
        return true;
    }
    let b = BYTES.load(Relaxed);
    if b > 0 && crate::engine::MEMORY_OWN.load(Relaxed).max(crate::engine::HEAP_LIVE.load(Relaxed) as i64) >= b as i64 {
        MEM_WALL.store(true, Relaxed);
        crate::engine::MEMORY_STOPPED.store(true, Relaxed);
        return true;
    }
    // the kernel's policy (scoped) is small and the world's load needs all of it: the world's own run meets the wall,
    // a run scoped in another process's server too where it says so (WALLED)
    if crate::mesh::INNER.load(Relaxed) > 0 && !WALLED.load(Relaxed) {
        return false;
    }
    if crate::engine::MEMORY_FULL.load(Relaxed) {
        if crate::mesh::spill::press() {
            return false;
        }
        if crate::engine::SPILL_DISK_FULL.load(Relaxed) && !MEM_WALL.load(Relaxed) {
            eprintln!("spill: the disk under {} is full too (or would keep less than its {} GiB floor free): the world stops at the memory wall and answers what it has", crate::engine::spill_dir().display(), crate::engine::spill_reserve() >> 30);
        }
        MEM_WALL.store(true, Relaxed);
        crate::engine::MEMORY_STOPPED.store(true, Relaxed);
        return true;
    }
    false
}

pub fn trace() -> bool {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *T.get_or_init(|| std::env::var("MESH_TRACE").is_ok())
}

/// The start of the run: of the run that made this one again, where one did (`ROFL_MESH_SINCE`, the milliseconds it had
/// taken), so that a time given to a run is given once.
pub fn trace_start() -> &'static std::time::Instant {
    static T: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let now = std::time::Instant::now();
        let since = std::env::var("ROFL_MESH_SINCE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        now.checked_sub(std::time::Duration::from_millis(since)).unwrap_or(now)
    })
}

/// The milliseconds since the run began.
pub fn elapsed_ms() -> u64 {
    trace_start().elapsed().as_millis() as u64
}

pub fn time(s: u64, r: u64, h: u64) -> u64 {
    (s << 40) | (r << 8) | h
}
/// The rounds of one layer of the data, in the bits of a round below its number (Worker::ds_release).
pub const DS_BITS: u32 = 18;
pub fn round_of(t: u64) -> u64 {
    t & !0xff
}
pub fn stratum_of(t: u64) -> u64 {
    (t >> 40) & 0xffff
}
/// A change given after the fixpoint: its time is above every layer's.
pub fn epoch_of(t: u64) -> u64 {
    t >> 56
}
/// A change goes each layer five times: what may go (OVER), what of it is held after all (HELD), what goes leaves
/// (KILL), what comes (ADD), and what a hole leaves unknown, said anew over what is known then (UNK). Before the first
/// change every time is ADD.
pub const OVER: u64 = 0;
pub const HELD: u64 = 1;
pub const KILL: u64 = 2;
pub const ADD: u64 = 3;
pub const UNK: u64 = 4;
/// How often a change goes each layer.
pub const PHASES: u64 = 5;
pub fn phase(t: u64) -> u64 {
    if epoch_of(t) > 0 {
        stratum_of(t) % PHASES
    } else {
        ADD
    }
}
/// The layer of rules time `t` is in.
pub fn rule_layer(t: u64) -> u64 {
    if epoch_of(t) > 0 {
        stratum_of(t) / PHASES
    } else {
        stratum_of(t)
    }
}
/// Whether the value of `row` is none a min, max or join lattice `rel` orders or joins.
fn off_carrier(prog: &Program, rel: usize, row: &[Val]) -> bool {
    let r = &prog.rels[rel];
    let (Some(op), Some(v)) = (r.lat.as_deref(), row.last().filter(|v| r.own == Some(row.len() - 1) && **v != unk())) else { return false };
    match crate::mesh::join::Join::of(op) {
        Some(j) => crate::mesh::join::value(j, *v).is_none(),
        None => matches!(op, "min" | "max") && val::as_int(*v).is_none() && !crate::mesh::why::TAGS.lock().unwrap().contains_key(&r.name),
    }
}
/// Whether what is unknown is said at `t`: in a change only once what is known of the layer is settled.
fn says_unknown(t: u64) -> bool {
    epoch_of(t) == 0 || phase(t) == UNK
}
/// A derivation of fact `f` a negation broke, by the fact and the derivation.
pub fn broken_key(f: u64, w: &[u64]) -> u64 {
    val::hash_row(11, w).rotate_left(17) ^ f
}

/// The derivation of a rule by its variables, in two bytes: what a fact of a world kept without derivations keeps of the
/// one it stands on. Two derivations told alike let a fact go that is then held again; a fact never stays on one gone.
fn stand(prog: &Program, rule: usize, slots: &[Val]) -> u16 {
    let (tag, vars) = &prog.said[rule];
    let mut h = *tag;
    for &v in vars {
        h = (h.rotate_left(23) ^ slots[v as usize]).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
    (h >> 48).max(2) as u16
}
/// What a fact given, or a group folded, stands on.
pub const GIVEN: u16 = 1;

/// The rows a worker remembers it sent.
const SIEVE: usize = 1 << 20;
/// How many rows before its turn a row of a round is asked for.
const ROW_AHEAD: usize = 8;
/// The rows concluded that wait for each other (`Cx::gather`).
const GATHERED: usize = 32;

/// Whether a solution found at `cur` says the facts it was made of: where derivations are kept, and where a change
/// asks whether one still stands.
fn told(prog: &Program, cur: u64) -> bool {
    prog.wit || epoch_of(cur) > 0 && phase(cur) < KILL
}

/// Whether `cur` is where a change finds what may go, and what of it still stands.
fn going(cur: u64) -> bool {
    epoch_of(cur) > 0 && phase(cur) < KILL
}

/// `Program::loose` of the premise at `at` of `rule`.
fn loose_at(prog: &Program, rule: usize, at: usize) -> u64 {
    prog.loose.get(rule).and_then(|l| l.get(at)).copied().unwrap_or(0)
}

/// How a negation reads at `cur`: as the world stood before the change while what may go is found, else as it is.
fn view(cur: u64) -> (Ver, u64) {
    if phase(cur) < ADD {
        (Ver::Before, cur & !((1 << 56) - 1))
    } else {
        (Ver::All, 0)
    }
}
/// What a premise read as old reads at `cur`: in a change's round 0 everything before the change, else its round.
fn old_at(cur: u64) -> u64 {
    if epoch_of(cur) > 0 && (cur >> 8) & 0xffff_ffff == 0 {
        cur & !((1 << 56) - 1)
    } else {
        cur
    }
}
fn next_round(t: u64) -> u64 {
    round_of(t) + 256
}

/// Where a layer's first pass is: the plan, the row known and the row unknown it reads next, and how many rows
/// each relation had when the layer started.
pub struct Pass {
    s: u64,
    at: usize,
    i: usize,
    u: usize,
    ns: Vec<usize>,
    us: Vec<usize>,
    /// The relations of the layer a kept world gives (mesh/layers.rs), and the next row to take of the last.
    kept: Vec<usize>,
    k: usize,
    picks: Picks,
}

/// THE ROWS A CONSTANT PICKS. Of a language's roles hundreds of rules start from one relation, each at a constant of
/// its own (`node(N, jsx_element, _)`), and each read every row of it. Where two plans or more of the layer do so at
/// one column, the relation is read once and the rows of each constant asked are written down, in their order.
#[derive(Default)]
struct Picks {
    asked: Option<crate::mesh::HashMap<(usize, usize), Vec<Val>>>,
    rows: crate::mesh::HashMap<(usize, usize), crate::mesh::HashMap<Val, Vec<u32>>>,
}

/// The sets told by name made whole again, each of the store beside it (`Worker::told_back`), which goes: the workers are
/// done. A row goes to the set of the worker it is of, as when it came.
pub fn rows_back(prog: &Program, shards: &[std::sync::RwLock<Vec<Arrangement>>], sets: &mut [Vec<Set>], back: &[(usize, usize)]) {
    let peers = sets.len();
    for &(r, st) in back {
        let (w, perm) = (prog.rels[r].arity, &prog.stores[st].perm);
        // the rows of one shard, by the worker each is of
        let dealt = |shard: &std::sync::RwLock<Vec<Arrangement>>| {
            let a = std::mem::replace(&mut shard.write().unwrap()[st], Arrangement::new(w, prog.stores[st].ks.clone()));
            let (mut of, mut row) = (vec![Vec::new(); peers], vec![0; w]);
            a.each(|x| {
                perm.iter().zip(x).for_each(|(&c, &v)| row[c] = v);
                let to = &mut of[fact_owner(prog, r, &row, peers)];
                if to.capacity() < to.len() + w {
                    crate::mesh::spill::column(|| to.reserve(w));
                }
                to.extend_from_slice(&row);
            });
            of
        };
        let whole = |k: usize, of: &[Vec<Vec<Val>>]| {
            let mut rows = crate::mesh::spill::column(|| Vec::with_capacity(of.iter().map(|x| x[k].len()).sum()));
            of.iter().for_each(|x| rows.extend_from_slice(&x[k]));
            Set::of_rows(w, rows)
        };
        let again = |s: &mut Set, all: Set| {
            let was = std::mem::replace(s, all);
            brk!("stands_forgotten" => (); s.stand_as(was))
        };
        if shards.iter().map(|s| s.read().unwrap()[st].words().sum::<usize>()).sum::<usize>() < 1 << 16 {
            let of: Vec<_> = shards.iter().map(dealt).collect();
            sets.iter_mut().enumerate().for_each(|(k, s)| again(&mut s[r], whole(k, &of)));
            continue;
        }
        let of: Vec<_> = std::thread::scope(|t| shards.iter().map(|s| t.spawn(|| dealt(s))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let (of, whole) = (&of, &whole);
        std::thread::scope(|t| {
            let made: Vec<_> = sets.iter_mut().enumerate().map(|(k, s)| t.spawn(move || again(&mut s[r], whole(k, of)))).collect();
            made.into_iter().for_each(|h| h.join().unwrap());
        });
    }
}

/// A relation done whose rows this worker reads from its store alone, the set of them let go: every worker reads the
/// store of all, blocks of its rows in turn, so that a store cut unevenly by its key is read evenly.
#[derive(Default)]
struct Lean {
    store: usize,
    /// The columns of the relation in the store's order.
    perm: Vec<usize>,
    /// Where the rows of each batch begin among those of all: (its first, the shard, the batch).
    starts: Vec<(usize, u32, u32)>,
    /// The batch last read: (its first, the first of the next, the shard, the batch). Rows are read in turn.
    last: std::cell::Cell<(usize, usize, u32, u32)>,
    /// How many of them are this worker's.
    n: usize,
    turn: (usize, usize),
    /// Its set is asked for after the run: made again of the store (`rows_back`).
    back: bool,
}

/// The rows of a block (`Lean`).
const BLOCK: usize = 1 << 10;

impl Lean {
    fn new(store: usize, perm: &[usize], sh: &[&Vec<Arrangement>], me: usize) -> Lean {
        let (mut all, mut starts) = (0, Vec::new());
        for (k, arrs) in sh.iter().enumerate() {
            for (b, words) in arrs[store].words().enumerate() {
                starts.push((all, k as u32, b as u32));
                all += words / perm.len();
            }
        }
        let all = brk!("a_store_read_but_one_row" => all.saturating_sub(1); all);
        let (round, over) = (all / (BLOCK * sh.len()), all % (BLOCK * sh.len()));
        Lean { store, perm: perm.to_vec(), starts, n: round * BLOCK + over.saturating_sub(me * BLOCK).min(BLOCK), turn: (me, sh.len()), ..Default::default() }
    }

    /// The one of `rel`, read by a rule of layer `s`.
    fn of<'a>(all: &'a [Option<Lean>], prog: &Program, rel: usize, s: u64) -> Option<&'a Lean> {
        all[rel].as_ref().filter(|_| (prog.rels[rel].stratum as u64) < s)
    }

    /// Row `i` of this worker's, as the store orders its columns.
    #[inline]
    fn row<'a>(&self, sh: &[&'a Vec<Arrangement>], i: usize, buf: &'a mut [Val; WIDE]) -> &'a [Val] {
        let (k, b, i) = self.place(i);
        sh[k][self.store].at(b, i, buf)
    }

    /// Column `c` of it, as the relation orders them.
    #[inline]
    fn cell(&self, sh: &[&Vec<Arrangement>], i: usize, c: usize) -> Val {
        let (k, b, i) = self.place(i);
        sh[k][self.store].cell(b, i, self.perm.iter().position(|&x| x == c).unwrap())
    }

    /// The shard, the batch and the place there.
    #[inline]
    fn place(&self, i: usize) -> (usize, usize, usize) {
        let at = (i / BLOCK * self.turn.1 + self.turn.0) * BLOCK + i % BLOCK;
        let (mut from, mut to, mut k, mut b) = self.last.get();
        if at < from || at >= to {
            let n = self.starts.partition_point(|x| x.0 <= at);
            (from, k, b) = self.starts[n - 1];
            to = self.starts.get(n).map_or(usize::MAX, |x| x.0);
            self.last.set((from, to, k, b));
        }
        (k as usize, b as usize, at - from)
    }
}

impl Picks {
    /// The column and constant whose rows the plan that starts from `rel` as `src` tells reads: `at`, a column of a row.
    fn of(&mut self, prog: &Program, naive: &[usize], rel: usize, src: &[M], n: usize, at: impl Fn(usize, usize) -> Val) -> Option<((usize, usize), Val)> {
        let consts = |src: &[M]| src.iter().enumerate().filter_map(|(j, m)| if let M::Is(c) = m { Some((j, *c)) } else { None }).collect::<Vec<_>>();
        let asked = self.asked.get_or_insert_with(|| {
            let mut by: crate::mesh::HashMap<(usize, usize), Vec<Val>> = Default::default();
            for (rel, src) in naive.iter().filter_map(|&p| prog.plans[p].src.as_ref()) {
                consts(src).into_iter().for_each(|(j, c)| by.entry((*rel, j)).or_default().push(c));
            }
            by
        });
        let (j, c) = consts(src).into_iter().max_by_key(|&(j, _)| asked[&(rel, j)].len())?;
        let of = &asked[&(rel, j)];
        if of.len() < 2 || n < 1 << 10 {
            return None;
        }
        self.rows.entry((rel, j)).or_insert_with(|| {
            let mut by: crate::mesh::HashMap<Val, Vec<u32>> = of.iter().map(|&c| (c, Vec::new())).collect();
            for i in 0..n {
                let v = at(i, j);
                if v == any() {
                    by.values_mut().for_each(|l| l.push(i as u32));
                } else if let Some(l) = by.get_mut(&v) {
                    l.push(i as u32);
                }
            }
            by
        });
        Some(((rel, j), c))
    }
}

#[derive(Default, Clone)]
pub struct Stats {
    pub rounds: u64,
    pub firings: u64,
    /// When it last said the rows it holds.
    pub told: Option<std::time::Instant>,
    /// Firings already added to `engine::STEPS_DONE`, which a run's progress and a live world's change say.
    pub said: u64,
    /// Reads already added to `engine::READS_DONE`.
    pub read_said: u64,
    pub derived: u64,
    /// Firings not yet charged to the budget, which counts steps.
    pub charged: u64,
    /// Steps that carried an unknown: a firing that concluded one, or a carry to a reader.
    pub carried: u64,
    /// The same, by the relation each concluded.
    pub carried_by: Vec<u64>,
    pub sent: u64,
    pub probes: u64,
    pub reads: u64,
    pub seal_ns: u64,
    /// Rows read by each plan, under MESH_TRACE.
    pub by_plan: Vec<u64>,
    /// Facts each relation gained, where `by_plan` is counted.
    pub by_rel: Vec<u64>,
    /// Rows read of each relation, where `by_plan` is counted.
    pub by_read: Vec<u64>,
    /// What each rule and premise cost, where a rule reads the book `profile`.
    pub prof: Option<Box<Prof>>,
}

/// The profile's counts: per plan and step the partial rows that reached it, the rows read there and its widest
/// read; per plan the solutions concluded; per rule the rows new and the solutions that added nothing; the rounds
/// each rule fired in, and whether over the whole store.
#[derive(Default, Clone)]
pub struct Prof {
    pub steps: Vec<Vec<[u64; 3]>>,
    pub conc: Vec<u64>,
    pub fresh: Vec<u64>,
    pub again: Vec<u64>,
    pub fired: crate::mesh::HashSet<(usize, u64, bool)>,
    pub whole: bool,
    /// per plan and step the keys that read the most rows there: a key asked N times that reads M rows each is the
    /// N x M of a join, said with its values
    pub hot: Vec<Vec<Hot>>,
}

/// The keys a step read rows at, by how many values are said of each and the values: how often asked, the rows read.
#[derive(Default, Clone)]
pub struct Hot(pub crate::mesh::HashMap<(u8, [Val; HOT_VALS]), (u64, u64)>);

/// The first values of a key said.
pub const HOT_VALS: usize = 4;
/// The keys counted at a step, all of them up to here, so that the heaviest is the same however the workers share them.
const HOT_KEPT: usize = 1024;

impl Hot {
    pub fn note(&mut self, key: &[Val], rows: u64) {
        let n = key.len().min(HOT_VALS);
        let mut k = [0; HOT_VALS];
        k[..n].copy_from_slice(&key[..n]);
        let c = self.0.entry((n as u8, k)).or_default();
        (c.0, c.1) = (c.0 + 1, c.1 + rows);
        if self.0.len() > HOT_KEPT {
            let mut by: Vec<u64> = self.0.values().map(|c| c.1).collect();
            let half = *by.select_nth_unstable(HOT_KEPT / 2).1;
            self.0.retain(|_, c| c.1 > half);
        }
    }
}

pub static PROFILE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A world kept live counts the rows each rule's joins read, so that a change says which rules it cost.
pub static BY_RULE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The rows each rule read since the live world last told them, the workers' counts added at the end of a round.
pub static RULE_READS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
/// The facts each relation gained since the live world last told them, beside `RULE_READS`.
pub static REL_ROWS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
/// The rows of each relation the joins read since the live world last told them.
pub static REL_READS: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

impl Prof {
    pub fn new(prog: &Program) -> Prof {
        Prof {
            steps: prog.plans.iter().map(|p| vec![[0; 3]; p.steps.len()]).collect(),
            conc: vec![0; prog.plans.len()],
            fresh: vec![0; prog.rules.len()],
            again: vec![0; prog.rules.len()],
            hot: prog.plans.iter().map(|p| vec![Hot::default(); p.steps.len()]).collect(),
            ..Prof::default()
        }
    }
}

/// A rule by its marker, and a conclusion it left out for reading what is not known.
pub type Late = (Val, usize, Vec<Val>);

/// The holes of `late` whose conclusions do not hold by `holds`, as rows of `hole`.
pub fn late_holes(prog: &Program, late: &[Late], mut holds: impl FnMut(usize, &[Val]) -> bool) -> Vec<Val> {
    let why = val::dict().atom("support_withdrawn");
    let mut said = crate::mesh::HashSet::default();
    late.iter().filter(|(a, r, row)| !holds(*r, row) && said.insert(*a)).flat_map(|(a, _, _)| {
        prog.holed_now.lock().unwrap().insert((*a, why));
        [*a, why]
    }).collect()
}

pub struct Cx {
    /// Per worker, how much of the values this process made it was told of.
    pub told: Vec<usize>,
    /// The workers of this process: `me` and its neighbours read one another's arrangements; any other is reached
    /// by a message.
    pub threads: usize,
    /// Per store, whether every process keeps all of its rows: a closure's edges, which its walk reads whole.
    pub repl: Vec<bool>,
    /// The open answer a plan started from, and the variable each of its open places bound: a key it meets one at
    /// asks the instances its rows name.
    open_src: Option<(usize, Vec<Val>, Vec<(u16, usize)>)>,
    /// Per widened hull's cell: the improvements its recursion made, the ends the widening raised, and in a
    /// descent the join of what the rules contribute to it from its held value.
    pub wsteps: crate::mesh::HashMap<(usize, Vec<Val>), u64>,
    pub widened: crate::mesh::HashMap<(usize, Vec<Val>), (bool, bool)>,
    /// Each widening a cell took: the value before, the contribution, their join and what it was widened to.
    pub wlog: crate::mesh::HashMap<(usize, Vec<Val>), Vec<[Val; 4]>>,
    pub fresh: crate::mesh::HashMap<(usize, Vec<Val>), Val>,
    /// In a descent, the relations whose rules faulted: what they would have given is unknown.
    pub faulted: crate::mesh::HashSet<usize>,
    /// The conclusions for the next tick a hole left unknown, and whether a fault did.
    pub next_holes: Vec<(usize, Vec<Val>)>,
    /// Where in the rule's body, as written, the fault at hand was met.
    pub fault_at: usize,
    /// The groups each aggregate was asked for, found or not, where the cells are reflected.
    pub asked: crate::mesh::HashSet<(usize, Vec<Val>, bool)>,
    pub me: usize,
    pub peers: usize,
    pub sets: Vec<Set>,
    /// The census (rows, hash) of a relation whose rows were let go once no layer above read it.
    pub gone: Vec<Option<(usize, u64)>>,
    /// New facts by the round they start in.
    pub news: BTreeMap<u64, Vec<(u32, u32)>>,
    /// The round's firing stopped to send and goes on at the next call.
    pub resumed: bool,
    /// Each relation's rows when the change now evaluated came, and the layer its rows were last fired at.
    pub epoch_n: Vec<usize>,
    pub epoch_at: u64,
    pub epoch: u64,
    /// In a change that takes facts out: every fact a derivation of which reads one taken out, the ones of them held
    /// by another derivation (by id, as every worker is told), this worker's of them, and the given ones taken out.
    pub over: crate::mesh::HashSet<u64>,
    pub held: crate::mesh::HashSet<u64>,
    pub over_rows: Vec<(u32, u32)>,
    pub retracted: crate::mesh::HashSet<u64>,
    /// The derivations a fact added under a negation broke (by the fact and the derivation), the rows this change
    /// took out, and whether the firing now is one a negated premise started.
    pub broken: crate::mesh::HashSet<u64>,
    /// A fact that stands on nothing of its own layer goes only when every derivation of it is broken: the
    /// derivations found broken, and how many of each fact.
    counted: crate::mesh::HashSet<u64>,
    nbroken: crate::mesh::HashMap<u64, u32>,
    /// A fact of a recursion stands on one derivation whose premises stood before it, each so in turn: its first,
    /// or the one a change held it by. It may go only when that one breaks.
    pub founded: crate::mesh::HashMap<u64, u64>,
    /// The rows a derivation of which this change found gone: at its end each keeps only its derivations that stand.
    touched: Vec<(u32, u32)>,
    pub gone_rows: Vec<(u32, u32)>,
    /// Holes are said as their readers' layer begins (`settle_wd`).
    settling: bool,
    pub negseed: bool,
    /// The rules a value not known come under a negation runs whole, as its layer begins and once what goes is gone.
    neg_whole: std::collections::BTreeSet<usize>,
    /// The lattice cells held unknown, and those of them this change came to hold.
    pub holed: crate::mesh::HashSet<(usize, Vec<Val>)>,
    pub hold_come: Vec<(usize, Vec<Val>)>,
    /// What tells the derivation at hand (`stand`), for the fact it concludes.
    pub stands_on: u16,
    /// The fact a derivation of which is looked for, and whether one was found.
    pub hunt: Option<u64>,
    pub hunted: bool,
    /// Or those one of which each is looked for, `hunt` then none of them.
    pub hunts: crate::mesh::HashSet<u64>,
    /// Where every derivation of `hunt` is looked for (mesh/sought.rs), those found: what tells each (`stand`), then its rule
    /// and three words a premise. And where in the image the row of each premise at hand lies.
    pub sought: Option<Vec<(u16, Vec<u64>)>>,
    places: [usize; 64],
    /// In a world kept live, the value each group this worker folded was given, by the relation and the group.
    pub folded: crate::mesh::HashMap<(usize, Vec<Val>), Vec<Val>>,
    /// A world kept and taken on by other rules: the rows a derivation of which a rule gone made, and a plan of
    /// each rule come, which reads every row of its source once.
    pub removed: Vec<(u32, u32)>,
    pub fresh_plans: Vec<usize>,
    /// The groups a change moved, folded again as the layer takes what comes.
    pub refold: crate::mesh::HashSet<(usize, Vec<Val>)>,
    /// The groups a change gave members to, and those it left with none: what reads them empty goes, or comes, in
    /// the reader's layer.
    pub empty_gone: Vec<(usize, Vec<Val>)>,
    pub empty_come: Vec<(usize, Vec<Val>)>,
    /// A layer's first pass, where it stopped to send.
    pub pass: Option<Pass>,
    /// The kept world the layers a change does not move are taken from, and the relations taken.
    pub again: Option<Arc<crate::mesh::layers::Again>>,
    pub took: Vec<bool>,
    /// Rows for the arrangements, by the round they join them: records of [arrangement, row].
    pub inserts: BTreeMap<u64, Vec<u64>>,
    /// The rows of a round's arrangements other workers sent, each message as it came.
    pub sent_in: BTreeMap<u64, Vec<Vec<u64>>>,
    /// A round's buffers of news and inserts once read, kept for the next round's: a buffer grown anew each round
    /// is copied as it doubles, and faults its pages in again.
    spare_ins: Vec<u64>,
    spare_news: Vec<(u32, u32)>,
    /// The last ask of the spill to move columns to disk this worker answered (mesh/spill.rs).
    pub spill_seen: u64,
    pub out_hop: Vec<Vec<u64>>,
    /// The lattice cells a change emptied, to be derived again from what is left.
    reseed: crate::mesh::HashSet<(usize, Vec<Val>)>,
    pub out_round: Vec<Vec<u64>>,
    pub stats: Stats,
    row: Vec<Val>,
    /// The premises of the solution at hand, by their place in the rule's body.
    prem: Vec<Prem>,
    wbuf: Vec<u64>,
    /// The hashes of rows sent lately, a place for each (`just_told`), and the layer they are of with its number.
    sieve: Vec<u64>,
    sieved: (u64, u64),
    gathering: bool,
    gathered: Vec<u64>,
    gathered_n: usize,
    /// Per relation the tuples a hole left unknown, each once; how deep the solution at hand reads one.
    pub usets: Vec<Set>,
    /// The same as the change now evaluated found them.
    uold: Vec<Set>,
    /// The rules of the layer at hand a change ran whole for what they leave unknown.
    said_whole: crate::mesh::HashSet<usize>,
    unk: u32,
    /// How many undecided negations the solution at hand passed: its conclusion's support is withdrawn.
    wd: u32,
    /// How many unknowns not plain the solution at hand read.
    np: u32,
    /// How many plain unknowns, no withdrawn value, the solution at hand read positively: what it concludes withdraws nothing.
    pp: u32,
    /// How many withdrawn values the solution at hand read positively: what it concludes is withdrawn as well.
    wdp: u32,
    /// The lattice cells read unknown by the solution at hand.
    ulat: Vec<(usize, Vec<Val>)>,
    /// The unknown tuples the solution at hand read.
    uread: Vec<(usize, Vec<Val>)>,
    /// The fault at hand came before its lattice head's key was bound: it holes every cell.
    fault_whole: bool,
    /// The fault of a builtin the solution at hand passed, unknown: said as a hole where it concludes.
    fault: Option<&'static str>,
    /// The unknowns the solution at hand read, as shrug targets: what an unknown it concludes is reached from.
    usrc: Vec<Val>,
    /// The labeled unknowns the solution at hand read, and the undecided steps it passed.
    ulabs: Vec<Val>,
    unsure: u32,
    /// Each threshold group's members so far.
    pub counts: crate::mesh::HashMap<(usize, Vec<Val>), i64>,
    /// Per relation, whether it is a threshold's count; and the groups whose members a change took out, counted
    /// again in their count's layer.
    is_cnt: Vec<bool>,
    /// Per relation, whether it gathers the members of an aggregate or a threshold for the rule that asks.
    gathers: Vec<bool>,
    thr_moved: crate::mesh::HashSet<(usize, Vec<Val>)>,
    /// Each threshold group's members not known to be there.
    ucounts: crate::mesh::HashMap<(usize, Vec<Val>), i64>,
    /// The groups a member not known by value may give any number of.
    umany: crate::mesh::HashSet<(usize, Vec<Val>)>,
    /// The members of each group that may be there, as shrug nodes: what a count that may be rests on.
    umembers: crate::mesh::HashMap<(usize, Vec<Val>), Vec<Val>>,
    /// Per key of a subsumptive relation, the values no other value given here dominates.
    fronts: crate::mesh::HashMap<(usize, Vec<Val>), Vec<Vec<Val>>>,
    /// The values each cell's front dominated, as they came.
    dom_seen: crate::mesh::HashMap<(usize, Vec<Val>), Vec<Vec<Val>>>,
    /// The rows a dominance body reads, by relation name, taken whole once the layers below are done.
    dom_rows: DomRows,
    /// A withdrawn support whose conclusion may yet hold another way: its hole, said once the conclusion's layer is
    /// done and it does not.
    pub pending_wd: Vec<Late>,
    /// The rules sure to be noted as leaving a conclusion out.
    left_out: crate::mesh::HashSet<Val>,
    /// The subsumptive relations whose dominance bodies' rows are read; a value that comes before is held for then.
    dom_ready: crate::mesh::HashSet<usize>,
    /// The `unknown(A)` notes held until A's layer is done.
    pending_meta: Vec<(usize, Vec<Val>, usize)>,
    /// A threshold's groups with members that may be there, read in a layer above: counted once their layer is done.
    pending_thr: Vec<(usize, Vec<Val>)>,
    dom_wait: Vec<(usize, Vec<Val>, u64, Vec<u64>)>,
}

pub type DomRows = crate::mesh::HashMap<String, crate::mesh::HashSet<Vec<Val>>>;

/// A premise of a solution: a row read (in the order of store `st`, or of its relation for `u32::MAX`) or a pair
/// of tree `t`'s closure.
#[derive(Clone, Copy)]
enum Prem {
    None,
    Row(*const Val, u32, u32),
    Pair(u32, Val, Val),
    /// A premise read in another process, by its id.
    Fid(u64),
}

/// The solution at hand sent on to worker `o` of another process, which holds what step `k` reads: its variables,
/// and in a witnessed world the premises read so far, by their ids.
fn probe(prog: &Program, cx: &mut Cx, p: usize, k: usize, slots: &[Val], o: usize) {
    cx.stats.probes += 1;
    let rule = &prog.rules[prog.plans[p].rule];
    let mut out = std::mem::take(&mut cx.out_hop[o]);
    out.push(PRB | if cx.negseed { NEGBIT } else { 0 } | (p as u64) << 16 | k as u64);
    out.extend_from_slice(&slots[..rule.nvars]);
    if prog.wit {
        let mut row = [0u64; 32];
        // only the premises this solution has read: the others hold what an earlier solution read, and a row of
        // one may be gone (a pointer into a store grown since, or into a row made for that solution alone)
        let plan = &prog.plans[p];
        let read = |i: usize| (plan.src.is_some() && plan.src_at == i) || plan.steps[..k].iter().any(|s| s.at() == i);
        for i in 0..rule.body.len() {
            match if read(i) { cx.prem[i] } else { Prem::None } {
                Prem::None => out.extend([0, 0, 0]),
                Prem::Fid(f) => out.extend([1, f, 0]),
                Prem::Row(ptr, st, rel) => {
                    let w = prog.rels[rel as usize].arity;
                    let r = unsafe { std::slice::from_raw_parts(ptr, w) };
                    let f = if st == u32::MAX {
                        fid(rel as usize, r)
                    } else {
                        for (j, &c) in prog.stores[st as usize].perm.iter().enumerate() {
                            row[c] = r[j];
                        }
                        fid(rel as usize, &row[..w])
                    };
                    out.extend([1, f, 0]);
                }
                Prem::Pair(t, a, b) => out.extend([2 | (t as u64) << 8, a, b]),
            }
        }
    }
    cx.out_hop[o] = out;
}

/// The id of a fact in a witness: its hash, the top bit clear for the marks below.
#[inline]
pub fn fid(rel: usize, row: &[Val]) -> u64 {
    val::hash_row((rel as u64) << 32 | 7, row) >> 1
}

/// The rule of a fact that was given, and of one an aggregate folded.
pub const AXIOM: u64 = u32::MAX as u64;
pub const FOLDED: u64 = u32::MAX as u64 - 1;
/// The rule of a derivation by a rule gone since the world was kept: it no longer stands.
pub const REMOVED: u64 = u32::MAX as u64 - 2;
/// In a witness, a pair of tree `t`'s closure: `PAIR | t`, then the ancestor and the descendant.
pub const PAIR: u64 = 1 << 63;
/// In a witness, a premise of no fact: an aggregate's empty group.
pub const NONE: u64 = PAIR | 0xffff_ffff;
/// In a derivation sought (mesh/sought.rs), a premise that is a row.
pub const ROW: u64 = NONE - 1;

/// Whether `rel` is a fold's value: an aggregate's or a threshold's count.
fn folded(prog: &Program, rel: usize) -> bool {
    prog.rels[rel].lat.is_some() || prog.aggs.iter().any(|a| a.into == rel) || prog.rels.iter().any(|r| r.thr == Some(rel)) || prog.agg_heads.contains(&rel)
}

/// Whether the unknown `row` of `rel` exists in every completion, and the labeled unknowns it rests on.
fn row_labels(prog: &Program, rel: usize, row: &[Val]) -> (bool, Vec<Val>) {
    if !crate::mesh::label::ON.load(std::sync::atomic::Ordering::Relaxed) {
        return (false, Vec::new());
    }
    match prog.row_labels.lock().unwrap().get(&fid(rel, row)) {
        Some((labs, sure)) => (*sure, labs.clone()),
        None => (crate::mesh::label::sure_row(row), crate::mesh::label::unks_in(row)),
    }
}

/// Whether a premise asks a value a labeled one of the unknown `row` meets: the solution holds only where it is.
fn src_cond(src: &[M], row: &[Val]) -> bool {
    src.iter().zip(row).any(|(m, v)| matches!(m, M::Is(c) if c != v && crate::mesh::label::is_label(*v)))
}

/// Whether a round before `cur` said it of the unknown `row` of `rel`.
fn said(of: &std::sync::Mutex<crate::mesh::HashMap<u64, u64>>, rel: usize, row: &[Val], cur: u64) -> bool {
    of.lock().unwrap().get(&fid(rel, row)).is_some_and(|&at| at < cur)
}

fn say(of: &std::sync::Mutex<crate::mesh::HashMap<u64, u64>>, rel: usize, row: &[Val], cur: u64) {
    of.lock().unwrap().entry(fid(rel, row)).and_modify(|at| *at = cur.min(*at)).or_insert(cur);
}

/// Whether the unknown `row` of `rel` only faults reached.
fn plain(prog: &Program, rel: usize, row: &[Val], cur: u64) -> bool {
    said(&prog.plain, rel, row, cur)
}

/// What reading the unknown `row` of `rel` withdraws: a lattice's value always, a fold's where not only faults
/// reached it, as the current engine carries a plain unknown with no hole on what reads it.
fn withdraws(prog: &Program, rel: usize, row: &[Val], cur: u64) -> u32 {
    (lat_of(prog, rel).is_some() || folded(prog, rel) && !plain(prog, rel, row, cur) || said(&prog.wd_rows, rel, row, cur)) as u32
}

/// The lattice whose value `rel` holds, and its key's length.
fn lat_of(prog: &Program, rel: usize) -> Option<(usize, usize)> {
    let r = prog.rels.iter().position(|x| x.fin == Some(rel)).unwrap_or(rel);
    prog.rels[r].lat.as_ref().and(prog.rels[r].own).map(|k| (r, k))
}

/// Plan `p` started at `row` of its source, a row left unknown.
fn start_unknown(prog: &Program, sh: &[&Vec<Arrangement>], cx: &mut Cx, p: usize, row: &[Val], slots: &mut [Val], t: u64) {
    let plan = &prog.plans[p];
    let Some((rel, src)) = plan.src.as_ref().map(|(r, x)| (*r, x)) else { return };
    if !src.iter().zip(row).all(|(m, v)| matches_unk(m, *v, slots)) {
        return;
    }
    cx.unk = 1;
    cx.wd = withdraws(prog, rel, row, t);
    cx.wdp = cx.wd;
    cx.np = !plain(prog, rel, row, t) as u32;
    cx.pp = 1 - cx.np.max(cx.wd);
    cx.ulat.clear();
    cx.uread.clear();
    cx.uread.push((rel, row.to_vec()));
    let (sure, labs) = row_labels(prog, rel, row);
    cx.ulabs = labs;
    cx.unsure = (!sure || src_cond(src, row)) as u32;
    if let Some((l, k)) = lat_of(prog, rel).filter(|&(_, k)| k <= row.len() && !row[..k].contains(&unk())) {
        cx.ulat.push((l, row[..k].to_vec()));
    }
    cx.prem[plan.src_at] = Prem::None;
    if prog.edges_on {
        cx.usrc.push(crate::mesh::shrug::node(prog, rel, row));
    }
    exec(prog, sh, cx, p, 0, slots, t);
    cx.usrc.clear();
    cx.unk = 0;
    cx.wd = 0;
    cx.wdp = 0;
    cx.np = 0;
    cx.pp = 0;
    cx.ulat.clear();
    cx.uread.clear();
    cx.ulabs.clear();
    cx.unsure = 0;
}

/// Whether what a rule says unknown hangs on which of its premises is read first: a value not known that two places of its
/// body meet at is the one read before the other.
fn meets_unknown(prog: &Program, rule: &crate::mesh::plan::Rule, at: usize) -> bool {
    let B::Pos(a) = &rule.body[at] else { return false };
    let mask = prog.wild_at[a.rel].load(std::sync::atomic::Ordering::Relaxed);
    let mut all = Vec::new();
    rule.body.iter().for_each(|b| if let B::Pos(a) = b { a.args.iter().for_each(|t| t.vars(&mut all)) });
    a.args.iter().enumerate().filter(|(i, _)| mask >> (i % 64) & 1 == 1).any(|(_, t)| {
        let mut vs = Vec::new();
        t.vars(&mut vs);
        vs.iter().any(|v| all.iter().filter(|x| *x == v).count() > 1)
    })
}

/// The columns of `row` that hold a value not known, among those of the rows of `rel` left unknown.
fn note_wild(prog: &Program, rel: usize, row: &[Val]) {
    let mask = row.iter().enumerate().filter(|(_, v)| crate::mesh::label::holds(**v)).fold(0u64, |m, (i, _)| m | 1 << (i % 64));
    if mask != 0 {
        prog.wild_at[rel].fetch_or(mask, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether variable `v` is named once in the rule: any value stands for it.
fn alone(rule: &crate::mesh::plan::Rule, v: u16) -> bool {
    let mut vs = Vec::new();
    rule.head.args.iter().for_each(|t| t.vars(&mut vs));
    for b in &rule.body {
        match b {
            B::Pos(a) | B::Neg(a) => a.args.iter().for_each(|t| t.vars(&mut vs)),
            B::Op(_, l, r) => [l, r].into_iter().for_each(|t| t.vars(&mut vs)),
            B::Agg(_, args) => args.iter().for_each(|t| t.vars(&mut vs)),
        }
    }
    vs.into_iter().filter(|x| *x == v).count() == 1
}

/// Row `i` of `set`, one of no column too.
fn at_row(set: &Set, i: usize) -> &[Val] {
    if set.w == 0 { &[] } else { set.row(i) }
}

/// Whether every worker's arrangements hold `row` of `rel`.
fn known_in(prog: &Program, arrs: &[&Vec<Arrangement>], peers: usize, rel: usize, row: &[Val]) -> bool {
    let Some(&st) = prog.rels[rel].stores.first() else { return false };
    let srow: Vec<Val> = prog.stores[st].perm.iter().map(|&c| row[c]).collect();
    let k0 = prog.stores[st].ks[0];
    let o = brk!("known_asked_of_one" => 0; owner_key(prog, st, &srow, peers).min(arrs.len() - 1));
    let mut known = false;
    arrs[o][st].look(0, &srow[..k0], Ver::All, 0, |r| known |= r == &srow[..]);
    known
}

/// The ways the premise a step looks up is found, where what is known before it says its key.
fn finds(step: Option<&Step>) -> impl Iterator<Item = (usize, &[T])> {
    let ways = if let Some(Step::Look { arr, key, neg: false, or, .. }) = step { Some((*arr, &key[..], or)) } else { None };
    ways.into_iter().flat_map(|(a, k, or)| std::iter::once((a, k)).chain(or.iter().map(|o| (o.arr, &o.key[..]))))
}

/// Plan `p` or the one of `others` whose first premise is found in the fewest rows, what is known in `slots`.
fn way(prog: &Program, arrs: &[&Vec<Arrangement>], peers: usize, slots: &[Val], p: usize, others: &[usize]) -> usize {
    if others.is_empty() {
        return p;
    }
    fewest(prog, arrs, peers, slots, p, others, |p| prog.plans[p].first())
}

/// Plan `p` or the one of `others`, each as it up to step `k`, that finds the fewest rows there.
fn turn(prog: &Program, arrs: &[&Vec<Arrangement>], peers: usize, slots: &[Val], p: usize, k: usize, others: &[usize]) -> usize {
    brk!("stands_by_one_order" => p; fewest(prog, arrs, peers, slots, p, others, |p| prog.plans[p].steps.get(k)))
}

fn fewest<'a>(prog: &'a Program, arrs: &[&Vec<Arrangement>], peers: usize, slots: &[Val], p: usize, others: &[usize], step: impl Fn(usize) -> Option<&'a Step>) -> usize {
    let all: Vec<(usize, usize, &[T])> = std::iter::once(&p).chain(others).flat_map(|&p| finds(step(p)).map(move |(a, k)| (p, a, k))).collect();
    all.get(cheapest(prog, arrs, peers, slots, all.iter().map(|&(_, a, k)| (a, k)))).map_or(p, |f| f.0)
}

/// Which of the arrangements `ways` finds its key in the fewest rows, of those that are made: one that is not costs
/// its whole relation read and sorted, and is taken once the rows read for the want of it come to as many.
fn cheapest<'a>(prog: &Program, arrs: &[&Vec<Arrangement>], peers: usize, slots: &[Val], ways: impl Iterator<Item = (usize, &'a [T])>) -> usize {
    let (mut best, mut unmade): (Option<(usize, usize)>, Option<(usize, usize, usize)>) = (None, None);
    let mut kb = [0u64; 32];
    for (i, (arr, key)) in ways.enumerate() {
        let (st, ki) = (prog.arrs[arr].store, prog.arrs[arr].ki);
        if let Some(n) = arrs[0][st].unmade(ki) {
            if unmade.is_none_or(|(_, len, _)| key.len() > len) {
                unmade = Some((i, key.len(), arr));
            }
            // (as many rows as it holds, where nothing is made)
            if best.is_none() && n == 0 {
                return i;
            }
            continue;
        }
        key.iter().enumerate().for_each(|(i, t)| kb[i] = build(t, slots));
        let n = arrs[owner_key(prog, st, &kb[..key.len()], peers)][st].width(ki, &kb[..key.len()]);
        if best.is_none_or(|(_, b)| n < b) {
            best = Some((i, n));
        }
    }
    match (best, unmade) {
        (Some((i, n)), Some((j, _, wide))) => {
            let a = &arrs[0][prog.arrs[wide].store];
            let read = a.rent.fetch_add(n, std::sync::atomic::Ordering::Relaxed) + n;
            if a.unmade(prog.arrs[wide].ki).is_some_and(|all| read < all) { i } else { j }
        }
        (Some((i, _)), None) | (None, Some((i, _, _))) => i,
        (None, None) => 0,
    }
}

/// The arrangements of every worker of this process, by worker: each writes its own between rounds, and all
/// read all of them during a round.
pub type Shards = Arc<Vec<RwLock<Vec<Arrangement>>>>;

/// A worker's sets before any row: one a relation, a lattice's ordered by its operation.
pub fn fresh_sets(prog: &Program) -> Vec<Set> {
    prog.rels
        .iter()
        .map(|r| match r.lat.as_deref() {
            None => Set::new(r.arity),
            Some("min") => Set::lattice(r.arity, Order::Min),
            Some("max") => Set::lattice(r.arity, Order::Max),
            Some("dom") => Set::new(r.arity),
            Some(op) if crate::mesh::join::Join::of(op).is_some() => Set::lattice(r.arity, Order::Join(crate::mesh::join::Join::of(op).unwrap())),
            Some(op) => Set::lattice(r.arity, Order::Bool(val::dict().atom(if op == "or" { "true" } else { "false" }))),
        })
        .enumerate()
        .map(|(i, mut s)| {
            s.first = prog.stands.get(i).is_some_and(|&x| x).then(Default::default);
            s.forms = Arc::clone(&prog.forms);
            s
        })
        .collect()
}

/// The arrangements of one process made again from the rows its workers' sets hold (a world kept and taken on,
/// mesh/resume.rs): each row in every store of its relation, at the worker its key is kept by, sealed as the
/// fixpoint's.
/// What a kept world left unknown, in the stores its readers find it by.
pub fn rebuild_unknown(prog: &Program, unknown: &[(usize, Vec<Val>)], shards: &Shards, tag: u64) {
    for (rel, rows) in unknown {
        let st = ustore(prog, *rel);
        let mut sh = shards[owner_key(prog, st, &[], shards.len())].write().unwrap();
        sh[st].pending.extend_from_slice(if prog.rels[*rel].arity == 0 { &[0] } else { rows });
        sh[st].seal(tag);
        prog.unk_rows[*rel].store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn rebuild(prog: &Program, sets: &[Vec<Set>], shards: &Shards, tag: u64, gone: &[bool]) {
    let peers = shards.len();
    let mut g: Vec<_> = shards.iter().map(|l| l.write().unwrap()).collect();
    // a store's shards, one worker's job; the relations with the most rows first
    let mut parts: Vec<Vec<&mut Arrangement>> = prog.stores.iter().map(|_| Vec::with_capacity(peers)).collect();
    for shard in g.iter_mut() {
        parts.iter_mut().zip(shard.iter_mut()).for_each(|(p, a)| p.push(a));
    }
    let mut parts: Vec<_> = parts.into_iter().map(Some).collect();
    // (rows that lie in the image a world was kept in stay there: what joins them makes the arrangement when it does)
    let later = |r: usize, st: usize, parts: &mut Vec<Option<Vec<&mut Arrangement>>>| -> Option<()> {
        let w = prog.rels[r].arity;
        let rows = sets.iter().map(|sh| sh[r].in_image()).collect::<Option<Vec<_>>>().filter(|_| w > 0)?;
        let (perm, k) = (prog.stores[st].perm.clone(), prog.stores[st].ks[0]);
        let cut = move |l: &crate::mesh::store::Late, of: usize| {
            let mut out: Vec<Vec<Val>> = vec![Vec::new(); peers];
            let mut row = Vec::new();
            for r in l.held(of) {
                row.clear();
                row.extend(perm.iter().map(|&c| r[c]));
                let o = owner_at(st, k, &row, peers);
                crate::mesh::spill::room(&mut out[o], w);
                out[o].extend_from_slice(&row);
            }
            out
        };
        let late = Arc::new(crate::mesh::store::Late { name: prog.rels[r].name.clone(), tag, w, ks: prog.stores[st].ks.clone(), perm: prog.stores[st].perm.clone(), places: prog.stores[st].ks.iter().map(|_| Default::default()).collect(), rows, cut: Arc::new(cut), parts: Default::default(), sought: prog.wit && !prog.back.is_empty(), bare: Default::default(), used: Default::default() });
        parts[st].take()?.into_iter().enumerate().for_each(|(me, a)| a.later(Arc::clone(&late), me));
        Some(())
    };
    let mut rels: Vec<usize> = (0..prog.rels.len()).filter(|&r| !gone.get(r).copied().unwrap_or(false)).collect();
    rels.sort_by_cached_key(|&r| sets.iter().map(|sh| sh[r].rows.len()).sum::<usize>());
    let jobs: Vec<_> = rels.iter().flat_map(|&r| prog.rels[r].stores.iter().map(move |&st| (r, st))).filter_map(|(r, st)| if later(r, st, &mut parts).is_some() { None } else { Some((r, st, parts[st].take()?)) }).collect();
    let jobs = std::sync::Mutex::new(jobs);
    std::thread::scope(|s| {
        for _ in 0..peers {
            s.spawn(|| {
                let mut row = Vec::new();
                loop {
                    let Some((rel, st, mut to)) = jobs.lock().unwrap().pop() else { break };
                    for r in sets.iter().flat_map(|sh| sh[rel].held()) {
                        row.clear();
                        row.extend(prog.stores[st].perm.iter().map(|&c| r[c]));
                        let o = owner_key(prog, st, &row, peers);
                        if row.is_empty() {
                            to[o].pending.push(0);
                        } else {
                            crate::mesh::spill::room(&mut to[o].pending, row.len());
                            to[o].pending.extend_from_slice(&row);
                        }
                    }
                    to.iter_mut().for_each(|a| a.seal(tag));
                }
            });
        }
    });
}

pub struct Worker {
    pub prog: Arc<Program>,
    pub shards: Shards,
    pub cx: Cx,
    /// Per relation, as new and as negated: the plans its new rows start in the layer last fired.
    starts: Vec<Option<(u32, Starts)>>,
    /// The time the facts given are loaded at: the first layer's, or the one a kept world's layers are gone on from.
    pub given_at: u64,
    /// The cells of the groups a layer of the data gave that no cell of their own named.
    ds_given: crate::mesh::HashSet<(usize, Vec<Val>)>,
    /// The stores of the layers below this one are one batch each.
    whole_to: u64,
    /// `Program::store_read`.
    store_read: Vec<Option<u32>>,
    /// The relations read from a store alone.
    lean: Vec<Option<Lean>>,
    /// `Program::change_reads`.
    change_reads: Vec<u32>,
    /// The arrangements of the join lattices, each with where the value stands.
    join_stores: Vec<(usize, usize)>,
}

/// The plans a relation's new rows start in one layer, in their order; those that ask a constant at column `col`
/// also by that constant, so that a known row is set against only the plans whose constant it has.
/// What every worker lets go of as one layer of a change starts (`Worker::let_read_go`), and what of it the memory last
/// looked at does not show yet.
#[derive(Default)]
pub struct LetGo {
    at: u64,
    stores: Vec<usize>,
    tables: bool,
    used: i64,
    gone: usize,
}

/// Of the relations a premise reads loosely (`Program::loose`), the rows change `e` took out and brought, told by every
/// worker as it is done with their layer; and by the columns not read, those of them it only swapped, one for another.
#[derive(Default)]
pub struct Swaps {
    e: u64,
    moved: crate::mesh::HashMap<usize, [Vec<Val>; 2]>,
    of: crate::mesh::HashMap<(usize, u64), Arc<Swapped>>,
}

/// The rows out and those in their place, by id.
type Swapped = [crate::mesh::HashSet<u64>; 2];

/// What change `e` swapped of `rel` for a premise that does not read the columns `loose`: a row out with another in its
/// place, come or there before, moves nothing.
fn swapped(prog: &Program, arrs: &[&Vec<Arrangement>], rel: usize, loose: u64, e: u64) -> Arc<Swapped> {
    let mut all = prog.swaps.lock().unwrap();
    if all.e != e {
        return Default::default();
    }
    if let Some(x) = all.of.get(&(rel, loose)) {
        return Arc::clone(x);
    }
    let w = prog.rels[rel].arity;
    let mut out = Swapped::default();
    if let Some(m) = all.moved.get(&rel) {
        let is_read = |c: usize| loose >> c.min(63) & 1 == 0;
        let read = |r: &[Val]| r.iter().enumerate().filter(|(i, _)| is_read(*i)).map(|(_, v)| *v).collect::<Vec<_>>();
        let [went, came] = [0, 1].map(|k| m[k].chunks(w).map(read).collect::<crate::mesh::HashSet<_>>());
        for (k, other) in [came, went].iter().enumerate() {
            out[k].extend(m[k].chunks(w).filter(|r| other.contains(&read(r))).map(|r| fid(rel, r)));
        }
        // (the store whose key names the most of what is read, and nothing else)
        let by = prog.rels[rel].stores.iter().flat_map(|&st| prog.stores[st].ks.iter().enumerate().map(move |(ki, &k)| (k, st, ki)));
        let by = by.filter(|&(k, st, _)| k > 0 && prog.stores[st].perm[..k].iter().all(|&c| is_read(c))).max();
        if let Some((k, st, ki)) = by.filter(|_| prog.rels[rel].lat.is_none() && brk!("alike_goes_alone" => false; true)) {
            let perm = &prog.stores[st].perm;
            let gone: crate::mesh::HashSet<u64> = m[0].chunks(w).map(|r| fid(rel, r)).collect();
            let mut there = crate::mesh::HashMap::<Vec<Val>, bool>::default();
            for r in m[0].chunks(w) {
                let held = *there.entry(read(r)).or_insert_with(|| {
                    let key: Vec<Val> = perm[..k].iter().map(|&c| r[c]).collect();
                    let (mut held, mut row) = (false, vec![0; w]);
                    arrs[owner_key(prog, st, &key, arrs.len())][st].look(ki, &key, Ver::All, 0, |x| if !held {
                        perm.iter().zip(x).for_each(|(&c, &v)| row[c] = v);
                        held = read(&row) == read(r) && !gone.contains(&fid(rel, &row));
                    });
                    held
                });
                if held {
                    out[0].insert(fid(rel, r));
                }
            }
        }
    }
    let out = Arc::new(out);
    all.of.insert((rel, loose), Arc::clone(&out));
    out
}

struct Starts {
    all: Vec<usize>,
    col: usize,
    by: crate::mesh::HashMap<Val, Vec<usize>>,
    rest: Vec<usize>,
}

impl Starts {
    fn new(prog: &Program, plans: &[usize], s: u32) -> Starts {
        let all: Vec<usize> = plans.iter().copied().filter(|&p| prog.rules[prog.plans[p].rule].stratum == s).collect();
        let src = |p: usize| &prog.plans[p].src.as_ref().unwrap().1;
        let width = all.iter().map(|&p| src(p).len()).max().unwrap_or(0);
        let is_at = |p: usize, c: usize| match src(p).get(c) {
            Some(M::Is(v)) => Some(*v),
            _ => None,
        };
        let col = (0..width).max_by_key(|&c| all.iter().filter(|&&p| is_at(p, c).is_some()).count()).filter(|&c| all.iter().filter(|&&p| is_at(p, c).is_some()).count() > 1).unwrap_or(usize::MAX);
        let (mut by, mut rest) = (crate::mesh::HashMap::<Val, Vec<usize>>::default(), Vec::new());
        if col != usize::MAX {
            for &p in &all {
                match is_at(p, col) {
                    Some(v) => by.entry(v).or_default().push(p),
                    None => rest.push(p),
                }
            }
        }
        Starts { all, col, by, rest }
    }

    /// The plans a row starts, in their order: of a known row only those whose constant at `col` it has.
    fn of(&self, row: &[Val], known: bool, out: &mut Vec<usize>) {
        out.clear();
        if !known || self.col == usize::MAX || self.col >= row.len() {
            out.extend_from_slice(&self.all);
            return;
        }
        let (a, b) = (self.by.get(&row[self.col]).map_or(&[][..], |v| &v[..]), &self.rest[..]);
        let (mut i, mut j) = (0, 0);
        while i < a.len() || j < b.len() {
            if j == b.len() || i < a.len() && a[i] < b[j] {
                out.push(a[i]);
                i += 1;
            } else {
                out.push(b[j]);
                j += 1;
            }
        }
    }
}

pub fn shards(prog: &Program, peers: usize) -> Shards {
    Arc::new((0..peers).map(|_| RwLock::new(prog.stores.iter().map(|s| Arrangement::new(prog.rels[s.rel].arity, s.ks.clone())).chain(prog.rels.iter().map(|r| Arrangement::new(r.arity, vec![0]))).collect())).collect())
}

/// Every derivation of the fact `row`, `cx.hunt`, by `rules` read backwards from it, into `cx.sought`.
pub fn seek(prog: &Program, arrs: &[&Vec<Arrangement>], cx: &mut Cx, rules: &[crate::mesh::plan::Back], row: &[Val], slots: &mut [Val]) {
    for b in rules {
        if b.head.iter().zip(row).all(|(m, v)| matches_known(m, *v, slots)) {
            let p = way(prog, arrs, 1, slots, b.plans[0], &b.plans[1..]);
            exec(prog, arrs, cx, p, 0, slots, time(prog.strata as u64, 1, 0));
        }
    }
}

macro_rules! read_all {
    ($shards:expr, $g:ident, $sh:ident) => {
        let $g: Vec<_> = $shards.iter().map(|s| s.read().unwrap()).collect();
        let $sh: Vec<&Vec<Arrangement>> = $g.iter().map(|x| &**x).collect();
    };
}

/// Facts of `rel` given, or taken out: of a relation rules conclude too, which are given is known by this alone where
/// no derivation is kept.
pub fn given(prog: &Program, rel: usize, rows: &[Val], comes: bool) {
    if !comes {
        let mut given = prog.given.write().unwrap();
        ids(prog, rel, rows).for_each(|f| _ = given.remove(&f));
    } else if prog.back.get(rel).is_some_and(|b| !b.is_empty()) {
        give(prog, rel, rows);
    }
}

/// Facts of `rel` given, whether a rule concludes it or not.
pub fn give(prog: &Program, rel: usize, rows: &[Val]) {
    prog.given.write().unwrap().extend(ids(prog, rel, rows));
}

/// The ids of `rows` of `rel`: a fact of no column is one row of no word.
fn ids<'a>(prog: &Program, rel: usize, rows: &'a [Val]) -> impl Iterator<Item = u64> + 'a {
    let w = prog.rels[rel].arity;
    (w == 0).then(|| fid(rel, &[])).into_iter().chain(rows.chunks(w.max(1)).filter(move |_| w > 0).map(move |r| fid(rel, r)))
}

/// Whether a row left unknown of `rel` may be of group `key`.
fn holds_unknown(prog: &Program, sh: &[&Vec<Arrangement>], peers: usize, rel: usize, key: &[Val]) -> bool {
    use crate::mesh::label::{admits, wild};
    let st = ustore(prog, rel);
    let mut held = false;
    sh[owner_key(prog, st, &[], peers).min(sh.len() - 1)][st].look(0, &[], Ver::All, 0, |row| held |= key.iter().zip(row).all(|(k, v)| k == v || wild(*v) && admits(*v, *k)));
    held
}

/// The rules that read group `key` of aggregate value `rel` as empty, fired: as derivations a change broke (`broken`,
/// the group now has members) or as new ones (it has none left).
fn fire_empty(prog: &Program, sh: &[&Vec<Arrangement>], cx: &mut Cx, rel: usize, key: &[Val], r: u64, broken: bool) {
    let s = rule_layer(r) as u32;
    let mut slots = vec![0u64; 64];
    for &p in &prog.rels[rel].deltas {
        let plan = &prog.plans[p];
        let B::Agg(ai, _) = prog.rules[plan.rule].body[plan.src_at] else { continue };
        let Some(empty) = prog.aggs[ai].empty.filter(|_| prog.aggs[ai].read == rel && prog.rules[plan.rule].stratum == s) else { continue };
        let (_, src) = plan.src.as_ref().unwrap();
        // (a group left without a value by what is unknown is not empty)
        if !broken && holds_unknown(prog, sh, cx.peers, rel, key) {
            continue;
        }
        let row: Vec<Val> = key.iter().copied().chain([empty]).collect();
        if src.iter().zip(&row).all(|(m, v)| matches_known(m, *v, &mut slots)) {
            cx.negseed = broken;
            cx.prem[plan.src_at] = Prem::None;
            exec(prog, sh, cx, p, 0, &mut slots, r);
            cx.negseed = false;
        }
    }
}

#[inline]
/// The worker a store's rows of `key` are kept by: cut by its shortest key.
fn owner_key(prog: &Program, store: usize, key: &[Val], peers: usize) -> usize {
    owner_at(store, prog.stores.get(store).map_or(0, |s| s.ks[0]), key, peers)
}

/// `owner_key`, of a store cut among the workers by its first `k` columns.
fn owner_at(store: usize, k: usize, key: &[Val], peers: usize) -> usize {
    if peers == 1 {
        return 0;
    }
    placed(val::hash_row(store as u64 + 1, &key[..k]), key.first().filter(|_| k > 0).copied(), peers)
}

fn far_key(st: usize, key: &[Val]) -> u64 {
    val::hash_row((st as u64 + 1) << 32, key)
}

/// The processes of the world: a value with a home is placed in its home's process.
pub static PROCS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

/// The process of each home, as `place_homes` dealt them: read on every placement, written once before a run.
static HOME_PROC: [std::sync::atomic::AtomicU16; val::HOMES] = [const { std::sync::atomic::AtomicU16::new(0) }; val::HOMES];

/// Deals the homes to `procs` processes by what the world gives of each, `weight[m]` the values of home `m` in
/// the given facts: the heaviest first, each to the process holding least so far. A home is a file, and files
/// are of very unequal size: dealt by its hash alone, the few largest fall where they fall, and one process holds
/// half again what another does (vs/platform on 3: 1.95 M nodes against 1.37 M). Every process reads the same
/// world, so every process deals the same; a home the world does not give is dealt by its hash. Returns a
/// fingerprint of the deal, for the processes to see they agree.
pub fn place_homes(weight: &[u64], procs: usize) -> u64 {
    use std::sync::atomic::Ordering::Relaxed;
    let procs = procs.max(1);
    for (m, p) in HOME_PROC.iter().enumerate() {
        p.store((m % procs) as u16, Relaxed);
    }
    let mut homes: Vec<usize> = (0..HOME_PROC.len()).filter(|&m| weight.get(m).is_some_and(|&w| w > 0)).collect();
    homes.sort_unstable_by(|&a, &b| weight[b].cmp(&weight[a]).then(a.cmp(&b)));
    // a home too large to be dealt whole is spread over every process by its keys' hashes: what is derived of a
    // file grows faster than the file, so a deal of whole files even in what is given is not even in what is
    // derived (vs/platform on 3, every file whole: nodes 1.57 M in each process, may_be[flow] 3.78 M in the one
    // holding the largest file against 1.63 M and 1.66 M)
    let total: u64 = homes.iter().map(|&m| weight[m]).sum();
    let limit = total / (procs as u64 * home_split());
    let mut load = vec![0u64; procs];
    for m in homes {
        if procs > 1 && weight[m] > limit {
            HOME_PROC[m].store(SPREAD, Relaxed);
            continue;
        }
        let p = (0..procs).min_by_key(|&p| (load[p], p)).unwrap();
        load[p] += weight[m];
        HOME_PROC[m].store(p as u16, Relaxed);
    }
    val::hash_row(procs as u64, &HOME_PROC.iter().map(|p| p.load(Relaxed) as u64).collect::<Vec<_>>())
}

/// A home dealt to no one process: its keys are placed by their hashes alone.
const SPREAD: u16 = u16::MAX;

/// How many whole homes of the largest size a process's share holds at least: a home of more than 1/k of a share
/// is spread. ROFL_HOME_SPLIT, 8 by default: with every home dealt whole under an eighth of a share, the deal of
/// the given facts is within an eighth of even, and what is derived has room to grow unevenly within that.
fn home_split() -> u64 {
    std::env::var("ROFL_HOME_SPLIT").ok().and_then(|v| v.parse().ok()).filter(|&k| k > 0).unwrap_or(8)
}

/// The worker of hash `h`, its process the home of `first` where it has one.
#[inline]
fn placed(h: u64, first: Option<Val>, peers: usize) -> usize {
    // (asked at every look: a division is a tenth of it)
    let of = |n: usize| if n.is_power_of_two() { h as usize & (n - 1) } else { (h % n as u64) as usize };
    let procs = PROCS.load(std::sync::atomic::Ordering::Relaxed);
    match first.and_then(val::home) {
        Some(m) if procs > 1 => match HOME_PROC[m as usize].load(std::sync::atomic::Ordering::Relaxed) {
            SPREAD => of(peers),
            p => {
                let threads = peers / procs;
                p as usize * threads + of(threads)
            }
        },
        _ => of(peers),
    }
}
#[inline]
/// The worker that holds fact `row` of `rel`, and the one that folds group `key` of aggregate value `rel`.
pub fn fact_owner(prog: &Program, rel: usize, row: &[Val], peers: usize) -> usize {
    owner_fact(rel, &row[..prog.rels[rel].own.unwrap_or(row.len())], peers)
}

pub fn group_owner(prog: &Program, rel: usize, key: &[Val], peers: usize) -> Option<usize> {
    let a = prog.aggs.iter().find(|a| a.into == rel)?;
    let st = prog.arrs[a.arr].store;
    let srow: Vec<Val> = prog.stores[st].perm.iter().map(|&c| key.get(c).copied().unwrap_or(0)).collect();
    Some(owner_key(prog, st, &srow, peers))
}

fn owner_fact(rel: usize, row: &[Val], peers: usize) -> usize {
    if peers == 1 {
        return 0;
    }
    placed(val::hash_row((rel as u64) << 32 | 7, row), row.first().copied(), peers)
}

struct Ops {
    add: Val,
    sub: Val,
    mul: Val,
    div: Val,
    modulo: Val,
    min: Val,
    max: Val,
}

fn ops() -> &'static Ops {
    static O: std::sync::OnceLock<Ops> = std::sync::OnceLock::new();
    O.get_or_init(|| {
        let d = val::dict();
        Ops { add: d.atom("+"), sub: d.atom("-"), mul: d.atom("*"), div: d.atom("/"), modulo: d.atom("mod"), min: d.atom("min"), max: d.atom("max") }
    })
}

/// A term's value: a compound term is built, never computed.
#[inline]
pub fn build(t: &T, slots: &[Val]) -> Val {
    match t {
        T::Var(v) => slots[*v as usize],
        T::Const(c) => *c,
        T::Func(name, args) if args.len() <= 16 => {
            let mut vs = [0 as Val; 16];
            for (x, a) in vs.iter_mut().zip(args) {
                *x = build(a, slots);
            }
            val::dict().func(*name, &vs[..args.len()])
        }
        T::Func(name, args) => {
            let vs: Vec<Val> = args.iter().map(|a| build(a, slots)).collect();
            val::dict().func(*name, &vs)
        }
    }
}

/// A builtin's expression written with constants alone (`N is 1 + 1`), which the plan wrote as one ground value: the
/// expression again, to compute.
fn opened(t: &T) -> Option<T> {
    let T::Const(c) = t else { return None };
    if !val::is_func(*c) {
        return None;
    }
    match val::dict().get(*c) {
        Some(val::Entry::Func(f, args)) => Some(T::Func(f, args.iter().map(|a| T::Const(*a)).collect())),
        _ => None,
    }
}

fn arith(t: &T, slots: &[Val]) -> Option<i64> {
    match t {
        T::Var(v) => val::as_int(slots[*v as usize]),
        T::Const(c) => val::as_int(*c).or_else(|| arith(&opened(t)?, slots)),
        T::Func(name, args) if args.len() == 2 => {
            let o = ops();
            let l = arith(&args[0], slots)?;
            let r = arith(&args[1], slots)?;
            let v = if *name == o.add {
                l.checked_add(r)
            } else if *name == o.sub {
                l.checked_sub(r)
            } else if *name == o.mul {
                l.checked_mul(r)
            } else if *name == o.div {
                if r == 0 {
                    return None;
                }
                brk!("div_floor" => l.checked_div(r).map(|q| if l % r != 0 && (l < 0) != (r < 0) { q - 1 } else { q }); l.checked_div(r))
            } else if *name == o.modulo {
                if r == 0 {
                    return None;
                }
                brk!("mod_floor" => Some(l.rem_euclid(r)); l.checked_div(r).and_then(|q| r.checked_mul(q)).and_then(|m| l.checked_sub(m)))
            } else if *name == o.min {
                Some(l.min(r))
            } else if *name == o.max {
                Some(l.max(r))
            } else {
                None
            };
            brk!("arith_wraps" => Some((v.unwrap_or_else(|| l.wrapping_add(r)) << 3) >> 3); v.filter(|x| (-(1i64 << 60)..(1i64 << 60)).contains(x)))
        }
        _ => None,
    }
}

/// Why a builtin could not compute `t`: the cause a hole names, as the current engine names it.
/// An arithmetic whose operand, known, is no number.
fn typed_unk(t: &T, slots: &[Val]) -> bool {
    let T::Func(name, args) = t else { return false };
    let o = ops();
    if args.len() != 2 || ![o.add, o.sub, o.mul, o.div, o.modulo, o.min, o.max].contains(name) {
        return false;
    }
    args.iter().any(|a| match a {
        T::Var(v) => !crate::mesh::label::wild(slots[*v as usize]) && val::as_int(slots[*v as usize]).is_none(),
        T::Const(c) => val::as_int(*c).is_none(),
        f => typed_unk(f, slots),
    })
}

fn fault(t: &T, slots: &[Val]) -> &'static str {
    if let Some(o) = opened(t) {
        return fault(&o, slots);
    }
    let d = val::dict();
    match t {
        T::Func(name, args) => {
            if let Some(n) = d.text(*name).filter(|n| ["str_len", "concat", "str_char", "str_pre", "str_segs", "str_sub", "str_seg", "type_of", "functor_of", "atom_of"].contains(&n.as_str())) {
                if n == "atom_of" && str_text(&args[0], slots).is_some() {
                    return "atom_unwritable";
                }
                if str_text(&args[0], slots).is_none() || (["concat", "str_pre", "str_segs", "str_seg"].contains(&n.as_str()) && args.len() > 1 && str_text(&args[1], slots).is_none()) {
                    return "str_type_error";
                }
                if ["str_pre", "str_segs", "str_seg"].contains(&n.as_str()) && args.len() > 1 && str_text(&args[1], slots).is_some_and(|x| x.is_empty()) {
                    return "str_empty_separator";
                }
                return "str_index_error";
            }
            if args.len() != 2 {
                return "arith_type_error";
            }
            for a in args {
                if int_of(a, slots).is_none() {
                    return fault(a, slots);
                }
            }
            let o = ops();
            if (*name == o.div || *name == o.modulo) && int_of(&args[1], slots) == Some(0) {
                return "arith_zero_divisor";
            }
            "arith_overflow"
        }
        _ => "arith_type_error",
    }
}

enum Str {
    NotOne,
    Refused,
    Value(Val),
}

/// A scalar as `hash` reads it: its kind's letter, then its text.
fn scalar_text(t: &T, slots: &[Val]) -> Option<String> {
    let v = match strop(t, slots) {
        Str::Refused => return None,
        Str::Value(v) => v,
        Str::NotOne => match t {
            T::Func(..) => return arith(t, slots).map(|i| format!("i{i}")),
            _ => build(t, slots),
        },
    };
    let d = val::dict();
    if let Some(i) = val::as_int(v) {
        Some(format!("i{i}"))
    } else if val::is_atom(v) {
        d.text(v).map(|x| format!("a{x}"))
    } else if val::is_str(v) {
        d.text(v).map(|x| format!("s{x}"))
    } else {
        None
    }
}

fn str_text(t: &T, slots: &[Val]) -> Option<String> {
    let v = match strop(t, slots) {
        Str::Refused => return None,
        Str::Value(v) => v,
        Str::NotOne => build(t, slots),
    };
    if val::is_str(v) { val::dict().text(v) } else { None }
}

fn int_of(t: &T, slots: &[Val]) -> Option<i64> {
    match strop(t, slots) {
        Str::Refused => None,
        Str::Value(v) => val::as_int(v),
        Str::NotOne => arith(t, slots),
    }
}

/// The string functions of `is`, as the current engine reads them (engine.rs, `eval_str_op`).
/// The text of a builtin's name, read from the dictionary once a thread: a name is asked at every call of its rule.
fn name_text(name: Val) -> Option<std::rc::Rc<str>> {
    thread_local! {
        static NAMES: std::cell::RefCell<std::collections::HashMap<Val, Option<std::rc::Rc<str>>>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    NAMES.with(|m| m.borrow_mut().entry(name).or_insert_with(|| val::dict().text(name).map(std::rc::Rc::from)).clone())
}

fn strop(t: &T, slots: &[Val]) -> Str {
    if let Some(o) = opened(t) {
        return strop(&o, slots);
    }
    let T::Func(name, args) = t else { return Str::NotOne };
    let Some(n) = name_text(*name) else { return Str::NotOne };
    let want = match &*n {
        "str_len" | "type_of" | "functor_of" | "atom_of" => 1,
        "concat" | "str_char" | "str_pre" | "str_segs" | "hash" => 2,
        "str_sub" | "str_seg" => 3,
        _ => return Str::NotOne,
    };
    if args.len() != want {
        return Str::Refused;
    }
    let d = val::dict();
    if &*n == "functor_of" {
        return Str::Value(d.name_of(build(&args[0], slots)).unwrap_or_else(|| d.str("")));
    }
    if &*n == "type_of" {
        let v = build(&args[0], slots);
        let name = if val::is_str(v) {
            "string"
        } else if val::as_int(v).is_some() {
            "int"
        } else if val::is_atom(v) {
            "atom"
        } else {
            "term"
        };
        return Str::Value(d.atom(name));
    }
    if &*n == "hash" {
        return match (scalar_text(&args[0], slots), scalar_text(&args[1], slots)) {
            (Some(a), Some(b)) => Str::Value(d.atom(&crate::engine::hash_name(&a, &b))),
            _ => Str::Refused,
        };
    }
    let Some(st) = str_text(&args[0], slots) else { return Str::Refused };
    let cp: Vec<char> = st.chars().collect();
    let r = match &*n {
        "atom_of" => {
            let mut it = st.chars();
            let ok = it.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$') && it.all(|c| c.is_ascii_alphanumeric() || c == '_');
            ok.then(|| d.atom(&st))
        }
        "str_len" => Some(val::int(cp.len() as i64)),
        "concat" => str_text(&args[1], slots).map(|b| d.str(&(st.clone() + &b))),
        "str_char" => int_of(&args[1], slots).filter(|k| *k >= 0 && (*k as usize) < cp.len()).map(|k| d.str(&cp[k as usize].to_string())),
        "str_sub" => match (int_of(&args[1], slots), int_of(&args[2], slots)) {
            (Some(a), Some(l)) if a >= 0 && l >= 0 && ((a + l) as usize) <= cp.len() => Some(d.str(&cp[a as usize..(a + l) as usize].iter().collect::<String>())),
            _ => None,
        },
        _ => {
            let Some(sep) = str_text(&args[1], slots) else { return Str::Refused };
            if sep.is_empty() {
                return Str::Refused;
            }
            if &*n == "str_pre" {
                Some(d.str(match st.find(&sep) {
                    Some(at) => &st[..at],
                    None => "",
                }))
            } else {
                let parts: Vec<&str> = st.split(sep.as_str()).collect();
                if &*n == "str_segs" {
                    Some(val::int(parts.len() as i64))
                } else {
                    int_of(&args[2], slots).filter(|k| *k >= 0 && (*k as usize) < parts.len()).map(|k| d.str(parts[k as usize]))
                }
            }
        }
    };
    match r {
        Some(v) => Str::Value(v),
        None => Str::Refused,
    }
}

/// The value `is` gives its right side: a string function, else arithmetic.
/// An interval function on the right of `is`, if it is one: its value, none for an empty meet, or its fault.
fn iv_value(t: &T, slots: &[Val]) -> Option<Result<Option<Val>, &'static str>> {
    // written with constants, the call is a constant term
    let (name, a, b) = match t {
        T::Func(name, args) if args.len() == 2 => (*name, &args[0], &args[1]),
        T::Const(v) if val::is_func(*v) => {
            return match val::dict().get(*v) {
                Some(val::Entry::Func(n, args)) if args.len() == 2 => iv_named(&name_text(n)?, args[0], args[1]),
                _ => None,
            };
        }
        _ => return None,
    };
    let n = name_text(name)?;
    if !(n.starts_with('$') || n.starts_with("iv")) {
        return None;
    }
    iv_named(&n, build(a, slots), build(b, slots))
}

fn iv_named(n: &str, a: Val, b: Val) -> Option<Result<Option<Val>, &'static str>> {
    if let Some(alg) = n.strip_prefix('$').filter(|a| matches!(*a, "tropical" | "viterbi" | "trust" | "counting")) {
        return Some(tag_times(alg, a, b).map(Some));
    }
    crate::mesh::join::iv_fn(n, a, b)
}

/// A tag's ⊗, checking both operands are of its carrier.
fn tag_times(alg: &str, a: Val, b: Val) -> Result<Val, &'static str> {
    let on = |v: Val| -> Result<i128, &'static str> {
        let x = val::as_int(v).ok_or("tag_off_carrier")? as i128;
        let ok = match alg {
            "tropical" => true,
            "counting" => x >= 1 || brk!("count_carrier_open" => true; false),
            _ => (0..=1_000_000).contains(&x) || brk!("tag_carrier_open" => true; false),
        };
        if ok { Ok(x) } else { Err("tag_off_carrier") }
    };
    let (x, y) = (on(a)?, on(b)?);
    let r = match alg {
        "tropical" => brk!("tropical_times_max" => x.max(y); x + y),
        "viterbi" => brk!("viterbi_rounds_up" => (x * y + 999_999) / 1_000_000; x * y / 1_000_000),
        "trust" => brk!("trust_max" => x.max(y); x.min(y)),
        _ => x * y,
    };
    if (-(1i128 << 60)..(1i128 << 60)).contains(&r) { Ok(val::int(r as i64)) } else { Err("arith_overflow") }
}

pub fn is_value(t: &T, slots: &[Val]) -> Option<Val> {
    if let Some(r) = iv_value(t, slots) {
        return r.ok().flatten();
    }
    match strop(t, slots) {
        Str::Refused => None,
        Str::Value(v) => Some(v),
        Str::NotOne => arith(t, slots).map(val::int),
    }
}

thread_local! {
    /// A dominance comparison met a value that is no number: its cell is a hole.
    static DOM_FAULT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The dominance rules whose comparison so faulted.
    static DOM_FAULTED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Its reason, the first met.
    static DOM_REASON: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    /// What a hole left unknown that a dominance body read and could hold by: it is undecided there.
    static DOM_UNDECIDED: std::cell::RefCell<Vec<Val>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether fact `x` of a subsumptive relation is dominated by fact `y`: a dominance rule's body holds of the two.
pub fn dominated(doms: &[crate::mesh::plan::Dom], rows: &DomRows, x: &[Val], y: &[Val]) -> bool {
    dominator(doms, rows, x, y).is_some()
}

/// The dominance rule by which `y` dominates `x`.
pub fn dominator<'a>(doms: &'a [crate::mesh::plan::Dom], rows: &DomRows, x: &[Val], y: &[Val]) -> Option<&'a str> {
    'rule: for d in doms {
        let mut slots = vec![0u64; d.nvars.max(1)];
        let mut bound = vec![false; d.nvars.max(1)];
        for (ts, row) in [(&d.lo, x), (&d.hi, y)] {
            for (t, v) in ts.iter().zip(row) {
                match t {
                    T::Var(i) if !bound[*i as usize] => {
                        slots[*i as usize] = *v;
                        bound[*i as usize] = true;
                    }
                    t => {
                        if build(t, &slots) != *v {
                            continue 'rule;
                        }
                    }
                }
            }
        }
        let was = DOM_FAULT.with(|f| f.replace(false));
        let holds = dom_body(&d.body, rows, &mut slots, &mut bound);
        if DOM_FAULT.with(|f| f.get()) {
            DOM_FAULTED.with(|v| v.borrow_mut().push(d.id.clone()));
        }
        DOM_FAULT.with(|f| f.set(was || f.get()));
        if holds {
            return Some(&d.id);
        }
    }
    None
}

/// Whether a dominance body holds under the slots bound: left to right, a premise read binding what it may.
fn dom_body(body: &[crate::mesh::plan::RB], rows: &DomRows, slots: &mut Vec<u64>, bound: &mut Vec<bool>) -> bool {
    use crate::mesh::plan::RB;
    let Some((b, rest)) = body.split_first() else { return true };
    let free = |t: &T, bound: &[bool]| matches!(t, T::Var(i) if !bound[*i as usize]);
    match b {
        RB::Op(op, l, r) => {
            let (sv, bv) = (slots.clone(), bound.clone());
            if (op == "=" || op == "is") && free(l, bound) {
                let T::Var(i) = l else { unreachable!() };
                let Some(v) = (if op == "is" { is_value(r, slots) } else { Some(build(r, slots)) }) else {
                    DOM_FAULT.with(|f| f.set(true));
                    let why = fault(r, slots);
                    DOM_REASON.with(|x| if x.get().is_none() { x.set(Some(why)) });
                    return false;
                };
                slots[*i as usize] = v;
                bound[*i as usize] = true;
            } else if op == "=" && free(r, bound) {
                let T::Var(i) = r else { unreachable!() };
                slots[*i as usize] = build(l, slots);
                bound[*i as usize] = true;
            } else if !test(op, l, r, slots) {
                if matches!(op.as_str(), "<" | ">" | "<=" | "=<" | ">=") && (int_of(l, slots).is_none() || int_of(r, slots).is_none()) {
                    DOM_FAULT.with(|f| f.set(true));
                    DOM_REASON.with(|x| if x.get().is_none() { x.set(Some("arith_type_error")) });
                }
                return false;
            }
            let ok = dom_body(rest, rows, slots, bound);
            *slots = sv;
            *bound = bv;
            ok
        }
        RB::Neg(a) => {
            let Some(set) = rows.get(&a.rel) else { return dom_body(rest, rows, slots, bound) };
            let hit = set.iter().any(|row| {
                let (mut s2, mut b2) = (slots.clone(), bound.clone());
                unify(&a.args, row, &mut s2, &mut b2)
            });
            !hit && dom_body(rest, rows, slots, bound)
        }
        RB::Pos(a) => {
            // what a hole left unknown that the premise could be: the body is undecided there
            if let Some(us) = rows.get(&format!("?{}", a.rel)) {
                let could = us.iter().filter(|row| a.args.iter().zip(*row).all(|(t, v)| *v == unk() || has_free(t, bound) || build(t, slots) == *v));
                DOM_UNDECIDED.with(|f| f.borrow_mut().extend(could.map(|row| crate::mesh::shrug::target(&a.rel, row))));
            }
            let Some(set) = rows.get(&a.rel) else { return false };
            if a.args.iter().all(|t| !has_free(t, bound)) {
                let row: Vec<Val> = a.args.iter().map(|t| build(t, slots)).collect();
                return set.contains(&row) && dom_body(rest, rows, slots, bound);
            }
            set.iter().any(|row| {
                let (mut s2, mut b2) = (slots.clone(), bound.clone());
                unify(&a.args, row, &mut s2, &mut b2) && dom_body(rest, rows, &mut s2, &mut b2)
            })
        }
        RB::Agg(_) => false,
    }
}

fn has_free(t: &T, bound: &[bool]) -> bool {
    match t {
        T::Var(i) => !bound[*i as usize],
        T::Func(_, xs) => xs.iter().any(|x| has_free(x, bound)),
        _ => false,
    }
}

/// A premise's terms against a row: each free variable bound, each other term built and compared.
fn unify(args: &[T], row: &[Val], slots: &mut [u64], bound: &mut [bool]) -> bool {
    args.iter().zip(row).all(|(t, v)| match t {
        T::Var(i) if !bound[*i as usize] => {
            slots[*i as usize] = *v;
            bound[*i as usize] = true;
            true
        }
        t if !has_free(t, bound) => build(t, slots) == *v,
        _ => false,
    })
}

/// A rank key's element: an integer before an atom before a string, integers by value, the others by their text
/// in UTF-16 order.
#[derive(Clone, PartialEq, Eq)]
pub struct RankKey(u8, i64, Vec<u16>);

fn rank_key(vs: &[Val]) -> Option<Vec<RankKey>> {
    let d = val::dict();
    vs.iter()
        .map(|&v| match val::as_int(v) {
            Some(i) => Some(RankKey(0, i, Vec::new())),
            None if val::is_atom(v) => Some(RankKey(brk!("rank_kind_order" => 2; 1), 0, d.text(v)?.encode_utf16().collect())),
            None if val::is_str(v) => Some(RankKey(brk!("rank_kind_order" => 1; 2), 0, d.text(v)?.encode_utf16().collect())),
            None => brk!("rank_compound_key" => Some(RankKey(1, 0, Vec::new())); None),
        })
        .collect()
}

/// Whether an unknown member `row` (its subject, then its keys) could move the place of the subject among `known`:
/// a tuple not held that sorts before the subject, or the subject itself where it is no member.
fn rank_moved(desc: &[bool], known: Option<&(Vec<RankKey>, Vec<Vec<RankKey>>)>, row: &[Val]) -> bool {
    let n = desc.len();
    if row.contains(&unk()) {
        return true;
    }
    let (Some(sj), Some(u)) = (rank_key(&row[..n]), rank_key(&row[n..2 * n])) else { return true };
    let Some((_, ks)) = known else { return u == sj };
    if ks.contains(&u) {
        return false;
    }
    if ks.contains(&sj) { rank_cmp(desc, &u, &sj).is_lt() } else { u == sj }
}

fn rank_cmp(desc: &[bool], a: &[RankKey], b: &[RankKey]) -> std::cmp::Ordering {
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        let c = (x.0, x.1, &x.2).cmp(&(y.0, y.1, &y.2));
        let c = if brk!("rank_dir_ignored" => false; desc[i]) { c.reverse() } else { c };
        if c.is_ne() || brk!("rank_first_key_only" => true; false) {
            return c;
        }
    }
    std::cmp::Ordering::Equal
}

/// The key a cell of an aggregate's group is named by, from the group's key `kb` in its store's order: with the
/// subject the group is shared over, where the aggregate writes it.
fn cell_by(share: Option<&(T, usize)>, kb: &[Val], perm: &[usize], slots: &[Val]) -> Vec<Val> {
    let mut by = vec![0; kb.len()];
    (0..kb.len()).for_each(|i| by[perm[i]] = kb[i]);
    if let Some((t, at)) = share {
        by.insert(*at, build(t, slots));
    }
    by
}

/// A group its cells share, as its holes wait for them.
fn group_key(agg: usize, key: &[Val]) -> Val {
    let d = val::dict();
    let mut args = vec![val::int(agg as i64)];
    args.extend_from_slice(key);
    d.func(d.atom("$group"), &args)
}

/// A group's values sorted, as its cells read them: `$sorted(X1, .., Xn)`.
fn sorted(ns: &[i64]) -> Val {
    let d = val::dict();
    let vs: Vec<Val> = ns.iter().map(|&n| val::int(n)).collect();
    d.func(d.atom("$sorted"), &vs)
}

/// The value at subject or percent `p` of a group its cells share (`sorted`): a rank by the distinct values, a
/// quantile by the nearest rank; None where the subject is no member.
pub fn shared_value(op: &str, group: Val, p: i64) -> Option<i64> {
    static SEEN: std::sync::LazyLock<std::sync::Mutex<crate::mesh::HashMap<Val, Arc<(Vec<i64>, Vec<i64>)>>>> = std::sync::LazyLock::new(Default::default);
    let got = SEEN.lock().unwrap().get(&group).cloned();
    let ns = match got {
        Some(ns) => ns,
        None => {
            let Some(val::Entry::Func(_, a)) = val::dict().get(group) else { return None };
            let all: Vec<i64> = a.iter().filter_map(|v| val::as_int(*v)).collect();
            let mut distinct = all.clone();
            distinct.dedup();
            let ns = Arc::new((all, distinct));
            SEEN.lock().unwrap().insert(group, Arc::clone(&ns));
            ns
        }
    };
    let n = ns.0.len() as i64;
    match op {
        "quantile" if n > 0 => Some(ns.0[(brk!("quantile_floor" => (p * n) / 100; ((p * n + 99) / 100).max(1)).clamp(1, n) - 1) as usize]),
        "rank" => match ns.1.binary_search(&p) {
            Ok(i) => Some(i as i64 + 1),
            Err(i) if brk!("rank_insertion" => true; false) => Some(i as i64 + 1),
            Err(_) => None,
        },
        _ => None,
    }
}

/// Whether the kind folds a set of projections: a member whose projection the group holds adds nothing.
fn by_projection(op: &str) -> bool {
    matches!(op, "count" | "sum" | "median" | "quantile" | "rank")
}

/// WHETHER A GROUP'S UNKNOWN MEMBERS `rows` COULD CHANGE ITS VALUE, over the known members' count or total `n`, least
/// or greatest `m` and holistic values `xs` (docs/aggregates.md, "Precise holes, as built"): a member a negation may
/// take away (`away`) or whose projection is not known could; else each kind's algebra decides every subset of them.
fn moved(ag: &AggDef, g: usize, rows: &[Vec<Val>], m: Option<i64>, xs: Option<&(i64, Vec<i64>)>, away: impl Fn(&[Val]) -> bool) -> bool {
    if rows.iter().any(|r| r[g..].iter().any(|v| crate::mesh::label::holds(*v)) || away(r)) {
        return true;
    }
    if !ag.desc.is_empty() {
        return true;
    }
    let p0 = g + ag.params;
    let d = val::dict();
    let vals: Option<Vec<i64>> = rows.iter().map(|r| r.get(p0).and_then(|v| val::as_int(*v))).collect();
    match ag.op.as_str() {
        "count" => !rows.is_empty(),
        "sum" if brk!("agg_reach_sum_zero" => true; false) => false,
        "sum" => vals.is_none_or(|vs| vs.iter().any(|v| *v != 0)),
        "min" | "max" if brk!("agg_reach_bound_any" => true; false) => false,
        "min" | "max" => match (vals, m) {
            (Some(vs), Some(m)) => vs.iter().any(|v| if ag.op == "min" { *v < m } else { *v > m }),
            _ => true,
        },
        "or" | "and" => {
            let bits: Option<Vec<i64>> = rows.iter().map(|r| [d.atom("false"), d.atom("true")].iter().position(|b| *b == r[p0]).map(|x| x as i64)).collect();
            match (bits, m) {
                (Some(bs), Some(m)) => bs.iter().any(|b| if ag.op == "and" { *b < m } else { *b > m }),
                _ => true,
            }
        }
        // a group shared by its cells is read at each with its own subject: any unknown member may move one
        "quantile" | "rank" if ag.share.is_some() => true,
        "median" | "quantile" | "rank" => {
            let (Some(vs), Some((p, known))) = (vals, xs) else { return true };
            let at = |extra: &[i64]| -> Option<i64> {
                let mut ns: Vec<i64> = known.iter().chain(extra).copied().collect();
                ns.sort_unstable();
                let n = ns.len() as i64;
                let nth = |r: i64| ns[(r.clamp(1, n) - 1) as usize];
                match ag.op.as_str() {
                    "median" => Some(nth((n + 1) / 2)),
                    "quantile" => Some(nth(((p * n + 99) / 100).max(1))),
                    _ => {
                        ns.dedup();
                        ns.binary_search(p).ok().map(|i| i as i64 + 1)
                    }
                }
            };
            let now = at(&[]);
            if ag.op == "rank" {
                return at(&vs) != now;
            }
            let Some(v) = now else { return true };
            let lo: Vec<i64> = vs.iter().copied().filter(|x| *x < v).collect();
            let hi: Vec<i64> = vs.iter().copied().filter(|x| *x > v).collect();
            at(&lo) != Some(v) || at(&hi) != Some(v)
        }
        _ => true,
    }
}

/// `E in S`: E an element of the set S, an integer inside the interval S, or a bit set in the bitset S.
fn member(e: Val, s: Val) -> Option<bool> {
    use crate::mesh::join::Join;
    let (j, s) = crate::mesh::join::read(s)?;
    Some(match j {
        Join::Union => brk!("in_first_only" => crate::mesh::join::members(s)?.first() == Some(&e); crate::mesh::join::members(s)?.contains(&e)),
        Join::Hull => {
            let (lo, hi) = crate::mesh::join::interval(s)?;
            val::as_int(e).is_some_and(|n| lo <= n as i128 && n as i128 <= hi)
        }
        Join::Bitor => {
            let bits = val::as_int(s)?;
            val::as_int(e).is_some_and(|b| (0..60).contains(&b) && bits >> b & 1 == 1)
        }
    })
}

/// What `E in S` enumerates: a set's elements in their order, an interval's integers from its low end (none for an
/// infinite end), a bitset's bits from 0.
pub fn elements(s: Val) -> Option<Vec<Val>> {
    if let Some(xs) = crate::mesh::join::members(s) {
        return Some(xs);
    }
    if let Some((lo, hi)) = crate::mesh::join::interval(s) {
        if lo == i128::MIN || hi == i128::MAX {
            return Some(Vec::new());
        }
        return Some((lo..=brk!("in_iv_open_high" => hi - 1; hi)).map(|n| val::int(n as i64)).collect());
    }
    let n = val::as_int(s).filter(|&n| n >= 0)?;
    Some((0..60).filter(|b| n >> b & 1 == 1).map(val::int).collect())
}

pub fn test(op: &str, l: &T, r: &T, slots: &[Val]) -> bool {
    match op {
        "=" => build(l, slots) == build(r, slots),
        "!=" => build(l, slots) != build(r, slots),
        "is" => is_value(r, slots) == Some(build(l, slots)),
        "in" => member(build(l, slots), build(r, slots)) == Some(true),
        "subset" => crate::mesh::join::below(build(l, slots), build(r, slots)) == Some(true),
        _ => match (int_of(l, slots), int_of(r, slots)) {
            (Some(x), Some(y)) => match op {
                "<" => x < y,
                ">" => x > y,
                "<=" | "=<" => x <= y,
                ">=" => x >= y,
                _ => false,
            },
            _ => false,
        },
    }
}

/// A value against a pattern: the variables in `fresh` are bound where first met, the others compared.
fn pattern(t: &T, v: Val, fresh: &[u16], set: &mut u64, slots: &mut [Val]) -> bool {
    match t {
        T::Const(c) => *c == v,
        T::Var(x) => match fresh.iter().position(|f| f == x) {
            Some(i) if *set & (1 << i) == 0 => {
                *set |= 1 << i;
                slots[*x as usize] = v;
                true
            }
            _ => slots[*x as usize] == v,
        },
        T::Func(name, args) => {
            if !val::is_func(v) {
                return false;
            }
            let mut vs = [0 as Val; 16];
            if args.len() > vs.len() {
                return match val::dict().get(v) {
                    Some(val::Entry::Func(n, vs)) if n == *name && vs.len() == args.len() => args.iter().zip(vs).all(|(a, x)| pattern(a, x, fresh, set, slots)),
                    _ => false,
                };
            }
            match val::dict().func_into(v, &mut vs) {
                Some((n, len)) if n == *name && len == args.len() => args.iter().zip(vs).all(|(a, x)| pattern(a, x, fresh, set, slots)),
                _ => false,
            }
        }
    }
}

#[inline]
fn matches(m: &M, v: Val, slots: &mut [Val]) -> bool {
    match m {
        M::Bind(s) => {
            slots[*s as usize] = v;
            true
        }
        M::Eq(s) => slots[*s as usize] == v || v == any(),
        M::Is(c) => *c == v || v == any(),
        M::Pat(t, fresh) => {
            if v == any() {
                fresh.iter().for_each(|f| slots[*f as usize] = v);
                true
            } else {
                pattern(t, v, fresh, &mut 0, slots)
            }
        }
    }
}

impl Cx {
    /// Whether all this worker holds as a layer starts is its sets and what mesh/resume.rs keeps beside them: no
    /// unknown, nothing a later layer settles, no change under way (mesh/checkpoint.rs).
    pub fn can_checkpoint(&self) -> bool {
        self.epoch == 0
            && self.pass.is_none()
            && self.usets.iter().all(|u| u.n == 0)
            && self.next_holes.is_empty()
            && self.asked.is_empty()
            && self.pending_wd.is_empty()
            && self.pending_meta.is_empty()
            && self.pending_thr.is_empty()
            && self.dom_wait.is_empty()
            && self.fronts.is_empty()
            && self.dom_seen.is_empty()
            && self.wsteps.is_empty()
            && self.widened.is_empty()
            && self.faulted.is_empty()
            && self.fault.is_none()
            && self.ucounts.is_empty()
            && self.umembers.is_empty()
            && self.thr_moved.is_empty()
            && self.reseed.is_empty()
            && self.refold.is_empty()
            && self.ulat.is_empty()
            && self.uread.is_empty()
    }

    /// The worker whose arrangements answer a read of `key` owned by `o`: a key with no home is kept in every
    /// process, and read in this one.
    #[inline]
    pub fn reader(&self, o: usize, key: &[Val], st: usize) -> usize {
        if self.threads == self.peers || (!self.repl[st] && key.first().is_some_and(|v| val::home(*v).is_some())) {
            return o;
        }
        (self.me / self.threads) * self.threads + o % self.threads
    }

    /// The words waiting in the outboxes.
    pub fn out_words(&self) -> usize {
        self.out_hop.iter().chain(&self.out_round).map(|b| b.len()).sum()
    }

    /// Whether the key surely has no row at worker `o` of another process: no process told this one of it, and
    /// nothing unknown or open may stand for it.
    fn far_none(&self, prog: &Program, arrs: &[&Vec<Arrangement>], o: usize, st: usize, rel: usize, key: &[Val]) -> bool {
        if prog.rels[rel].open || prog.unk_rows.get(rel).is_none_or(|f| f.load(std::sync::atomic::Ordering::Relaxed)) {
            return false;
        }
        let (u, an) = (unk(), any());
        if key.iter().any(|&v| v == u || v == an || crate::mesh::label::is_label(v)) {
            return false;
        }
        let here = (self.me / self.threads) * self.threads + o % self.threads;
        !arrs[here][st].far.contains(&far_key(st, key))
    }

    /// Whether worker `o` is of this process.
    #[inline]
    pub fn local(&self, o: usize) -> bool {
        self.threads == self.peers || o / self.threads == self.me / self.threads
    }

    pub fn new(me: usize, peers: usize, prog: &Program) -> Cx {
        Cx {
            told: vec![0; peers],
            threads: peers,
            repl: (0..prog.stores.len()).map(|st| prog.trees.iter().any(|t| prog.arrs[t.arr].store == st)).collect(),
            me,
            peers,
            sets: fresh_sets(prog),
            gone: vec![None; prog.rels.len()],
            news: BTreeMap::new(),
            epoch_n: Vec::new(),
            epoch_at: 0,
            epoch: 0,
            over: Default::default(),
            held: Default::default(),
            over_rows: Vec::new(),
            retracted: Default::default(),
            broken: Default::default(),
            counted: Default::default(),
            nbroken: Default::default(),
            founded: Default::default(),
            touched: Vec::new(),
            holed: prog.held_holes.clone(),
            hold_come: Vec::new(),
            gone_rows: Vec::new(),
            settling: false,
            reseed: Default::default(),
            negseed: false,
            neg_whole: Default::default(),
            stands_on: 0,
            hunt: None,
            hunted: false,
            hunts: Default::default(),
            sought: None,
            places: [0; 64],
            folded: Default::default(),
            removed: Vec::new(),
            fresh_plans: Vec::new(),
            refold: Default::default(),
            empty_gone: Vec::new(),
            empty_come: Vec::new(),
            resumed: false,
            pass: None,
            again: None,
            took: vec![false; prog.rels.len()],
            inserts: BTreeMap::new(),
            sent_in: BTreeMap::new(),
            spare_ins: Vec::new(),
            spare_news: Vec::new(),
            spill_seen: 0,
            out_hop: vec![Vec::new(); peers],
            out_round: vec![Vec::new(); peers],
            stats: Stats {
                by_plan: if trace() || BY_RULE.load(std::sync::atomic::Ordering::Relaxed) { vec![0; prog.plans.len()] } else { Vec::new() },
                by_rel: if BY_RULE.load(std::sync::atomic::Ordering::Relaxed) { vec![0; prog.rels.len()] } else { Vec::new() },
                by_read: if BY_RULE.load(std::sync::atomic::Ordering::Relaxed) { vec![0; prog.rels.len()] } else { Vec::new() },
                prof: PROFILE.load(std::sync::atomic::Ordering::Relaxed).then(|| Box::new(Prof::new(prog))),
                ..Stats::default()
            },
            row: Vec::new(),
            wbuf: Vec::new(),
            sieve: Vec::new(),
            sieved: (0, 0),
            gathering: false,
            gathered: Vec::new(),
            gathered_n: 0,
            usets: prog.rels.iter().map(|r| Set::new(r.arity)).collect(),
            uold: prog.rels.iter().map(|r| Set::new(r.arity)).collect(),
            said_whole: Default::default(),
            unk: 0,
            wd: 0,
            np: 0,
            pp: 0,
            wdp: 0,
            ulat: Vec::new(),
            uread: Vec::new(),
            fault_whole: false,
            fault: None,
            usrc: Vec::new(),
            ulabs: Vec::new(),
            unsure: 0,
            counts: crate::mesh::HashMap::default(),
            gathers: (0..prog.rels.len()).map(|r| prog.thrs.iter().any(|t| t.of == r) || prog.aggs.iter().any(|a| a.of == r)).collect(),
            is_cnt: (0..prog.rels.len()).map(|r| prog.thrs.iter().any(|t| t.cnt == r)).collect(),
            thr_moved: Default::default(),
            ucounts: crate::mesh::HashMap::default(),
            umany: Default::default(),
            umembers: crate::mesh::HashMap::default(),
            fronts: crate::mesh::HashMap::default(),
            dom_seen: crate::mesh::HashMap::default(),
            dom_rows: DomRows::default(),
            pending_wd: Vec::new(),
            left_out: Default::default(),
            dom_ready: Default::default(),
            pending_meta: Vec::new(),
            pending_thr: Vec::new(),
            dom_wait: Vec::new(),
            prem: vec![Prem::None; prog.rules.iter().map(|r| r.body.len()).max().unwrap_or(0)],
            open_src: None,
            wsteps: Default::default(),
            widened: Default::default(),
            wlog: Default::default(),
            fresh: Default::default(),
            faulted: Default::default(),
            next_holes: Vec::new(),
            fault_at: usize::MAX,
            asked: Default::default(),
        }
    }

    /// The lattice values the solution at hand read.
    fn lattice_reads(&self, prog: &Program, rule: usize) -> Vec<(usize, Vec<Val>)> {
        let mut out = Vec::new();
        for (i, b) in prog.rules[rule].body.iter().enumerate().take(self.fault_at) {
            if !matches!(b, crate::mesh::plan::B::Pos(_)) {
                continue;
            }
            if let Prem::Row(p, st, rel) = self.prem[i] {
                let rel = rel as usize;
                if prog.rels[rel].lat.is_none() {
                    continue;
                }
                let w = prog.rels[rel].arity;
                let r = unsafe { std::slice::from_raw_parts(p, w) };
                let mut row = r.to_vec();
                if st != u32::MAX {
                    for (j, &c) in prog.stores[st as usize].perm.iter().enumerate() {
                        row[c] = r[j];
                    }
                }
                out.push((rel, row));
            }
        }
        out
    }

    /// The columns of premise `i` of the solution at hand, as its store orders them: the row lives there, which the plan
    /// holds for as long as the solution.
    fn prem_row(&self, prog: &Program, i: usize) -> &[Val] {
        let Prem::Row(p, _, rel) = self.prem[i] else { return &[] };
        unsafe { std::slice::from_raw_parts(p, prog.rels[rel as usize].arity) }
    }

    fn prem_id(&self, prog: &Program, i: usize) -> u64 {
        match self.prem[i] {
            Prem::Row(_, u32::MAX, rel) => fid(rel as usize, self.prem_row(prog, i)),
            Prem::Row(_, st, rel) => {
                let mut by = [0u64; 32];
                let row = self.prem_row(prog, i);
                prog.stores[st as usize].perm.iter().zip(row).for_each(|(&c, &v)| by[c] = v);
                fid(rel as usize, &by[..row.len()])
            }
            Prem::Fid(f) => f,
            Prem::None | Prem::Pair(..) => NONE,
        }
    }

    /// The derivation at hand whole: the rule, then the id of each premise in the body's order.
    fn premises(&self, prog: &Program, rule: usize, out: &mut Vec<u64>) {
        out.clear();
        out.push(rule as u64);
        for (i, _) in prog.rules[rule].body.iter().enumerate().filter(|(_, b)| matches!(b, B::Pos(_) | B::Agg(..))) {
            match self.prem[i] {
                Prem::Pair(t, a, b) => out.extend_from_slice(&[PAIR | t as u64, a, b]),
                _ => out.push(self.prem_id(prog, i)),
            }
        }
        out[0] |= ((out.len() - 1) as u64) << 32;
    }

    /// The derivation at hand, each premise three words: a row by its relation and where the image holds it, a pair of a
    /// closure, or none.
    fn places_of(&self, prog: &Program, rule: usize) -> Vec<u64> {
        let mut out = vec![rule as u64];
        for (i, _) in prog.rules[rule].body.iter().enumerate().filter(|(_, b)| matches!(b, B::Pos(_) | B::Agg(..))) {
            match self.prem[i] {
                Prem::Row(_, _, rel) => out.extend([ROW, rel as u64, self.places[i] as u64]),
                Prem::Pair(t, a, b) => out.extend([PAIR | t as u64, a, b]),
                Prem::None | Prem::Fid(_) => out.extend([NONE; 3]),
            }
        }
        out
    }

    /// How the solution at hand derived `fact`: what its rule's form keeps (mesh/form.rs). Whole where a change
    /// looks for what it takes out: that is told by the ids of the premises.
    fn witness(&self, prog: &Program, rule: usize, cur: u64, fact: &[Val], out: &mut Vec<u64>) {
        let form = prog.forms[rule].as_ref().filter(|_| phase(cur) >= ADD && !crate::mesh::label::ON.load(std::sync::atomic::Ordering::Relaxed));
        let Some(form) = form else { return self.premises(prog, rule, out) };
        let of = |i: usize| match self.prem[i] {
            Prem::Row(_, _, rel) => Some((false, rel as usize)),
            Prem::Pair(t, ..) => Some((true, t as usize)),
            Prem::None | Prem::Fid(_) => None,
        };
        let col = |i: usize, c: usize| match self.prem[i] {
            Prem::Pair(_, a, b) => [a, b][c],
            Prem::Row(_, st, _) if st != u32::MAX => self.prem_row(prog, i)[prog.stores[st as usize].perm.iter().position(|&x| x == c).expect("a store holds every column")],
            _ => self.prem_row(prog, i)[c],
        };
        out.clear();
        out.push(BRIEF | (form.len() as u64) << 32 | rule as u64);
        if !form.tell(of, col, |i| self.prem_id(prog, i), out) {
            return self.premises(prog, rule, out);
        }
        if cfg!(debug_assertions) {
            let mut whole = Vec::new();
            self.premises(prog, rule, &mut whole);
            assert_eq!(form.whole(fact, out[1..].iter().copied()), whole, "the form of {}", prog.rules[rule].text);
        }
    }

    /// A derivation found in a change, as the world stood before it. Found from what the change takes out (or, under a
    /// negation, adds), its fact may go; found from a fact held after all, the fact is held when it may go and each
    /// premise of the derivation is held.
    fn derive_gone(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64, wit: &[u64]) {
        // a join's cell holds every contribution joined, each a row of its own no more: one gone, the cell is joined
        // again from what is left; and a threshold's count is counted again
        let lat_join = matches!(self.sets[rel].lat, Some(crate::mesh::store::Order::Join(_)));
        let joined = lat_join || self.is_cnt[rel];
        let found = if lat_join { self.sets[rel].cell_row(&row[..row.len() - 1]) } else { self.sets[rel].find(row) };
        let Some(i) = found else { return };
        let row = &self.sets[rel].row(i).to_vec()[..];
        let f = fid(rel, row);
        if phase(cur) == HELD {
            if joined || self.holds(prog, rel, row) || !self.over.contains(&f) || self.held.contains(&f) || !self.supported(prog, f, wit) {
                return;
            }
            self.mark(f, true);
            self.hunted = self.hunt == Some(f);
            self.sets[rel].stand(i, self.stands_on);
            if prog.wit && prog.rec[rel] {
                self.founded.insert(f, broken_key(f, wit));
            }
        } else {
            if wit.len() == 1 && (wit[0] & 0xffff_ffff == AXIOM || wit[0] & 0xffff_ffff == FOLDED) {
                self.retracted.insert(f);
            }
            if self.negseed {
                self.broken.insert(broken_key(f, wit));
            }
            if prog.wit {
                self.touched.push((rel as u32, i as u32));
            }
            if self.over.contains(&f) {
                return;
            }
            // a fact of no recursion goes when its last derivation breaks; one that may stand on itself may go
            // at the first, and is held again if a derivation stands (DRed)
            if joined {
                // goes at the first
            } else if !prog.wit {
                // goes as the one it stands on breaks, where that is told, else at the first: what of its derivations
                // still stands is looked for (Worker::hold)
                let on = self.sets[rel].first.as_ref().map_or(0, |f| f.get(i));
                if on != 0 && on != self.stands_on && wit[0] & 0xffff_ffff != REMOVED {
                    return;
                }
            } else if prog.rec[rel] {
                let first = self.founded.get(&f).copied().unwrap_or_else(|| broken_key(f, &self.sets[rel].witnesses(i)[0]));
                if broken_key(f, wit) != first {
                    return;
                }
            } else {
                if !self.counted.insert(broken_key(f, wit)) {
                    return;
                }
                let n = self.nbroken.entry(f).or_default();
                *n += 1;
                // (a derivation found twice is kept twice: counted once)
                let mut ks: Vec<u64> = self.sets[rel].witnesses(i).iter().map(|w| broken_key(f, w)).collect();
                ks.sort_unstable();
                ks.dedup();
                if (*n as usize) < ks.len() {
                    return;
                }
            }
            self.over_rows.push((rel as u32, i as u32));
            self.mark(f, false);
            // a threshold's member: every count of its group may go, and is counted again
            if let Some(c) = prog.rels[rel].thr {
                let g = prog.rels[rel].own.unwrap_or(0);
                let key = row[..g].to_vec();
                if self.thr_moved.insert((rel, key.clone())) {
                    let n = self.counts.get(&(rel, key.clone())).copied().unwrap_or(0);
                    let mut cnt = key;
                    cnt.push(0);
                    for k in 1..=n {
                        cnt[g] = val::int(k);
                        self.emit(prog, c, &cnt, cur, &[FOLDED]);
                    }
                }
            }
            // and every value it held before, each of which went into the value now: what read those may go too
            if lat_join {
                for j in self.sets[rel].key_rows(i).into_iter().filter(|&j| j != i) {
                    let g = fid(rel, self.sets[rel].row(j));
                    if self.over.contains(&g) {
                        continue;
                    }
                    self.over_rows.push((rel as u32, j as u32));
                    self.mark(g, false);
                    news_in(&mut self.news, &mut Vec::new(), next_round(cur)).push((rel as u32, j as u32));
                }
            }
        }
        news_in(&mut self.news, &mut self.spare_news, next_round(cur)).push((rel as u32, i as u32));
    }

    /// A group of aggregate value `rel` a change moved: its value may go, and it is folded again.
    /// True where the group had no value: what read it as empty may go.
    fn refold_old(&mut self, prog: &Program, rel: usize, key: Vec<Val>, cur: u64) -> bool {
        let old = self.folded.get(&(rel, key.clone())).cloned();
        if !self.refold.insert((rel, key)) {
            return false;
        }
        match old {
            Some(old) => {
                self.emit(prog, rel, &old, cur, &[FOLDED]);
                false
            }
            None => true,
        }
    }

    /// Whether `row` of `rel` is a value of a lattice's cell held unknown.
    fn holds(&self, prog: &Program, rel: usize, row: &[Val]) -> bool {
        !self.holed.is_empty() && prog.rels[rel].lat.is_some() && prog.rels[rel].own.is_some_and(|k| k < row.len() && (self.holed.contains(&(rel, row[..k].to_vec())) || self.holed.contains(&(rel, Vec::new()))))
    }

    /// Past the layer of `hole` every hole of the change is said: those said before it and not again go.
    fn holes_gone(&mut self, prog: &Program, s: u32, t: u64) {
        let Some(h) = prog.hole.filter(|&h| prog.rels[h].stratum < s) else { return };
        // (the hole of a rule that reads holes is said later)
        let said = |row: &[Val; 2]| hole_rule(row[0]).and_then(|r| prog.holes_late.get(&r)).is_none_or(|&l| l <= s);
        let gone: Vec<usize> = prog.stale_holes.lock().unwrap().iter().filter(|row| said(row)).filter_map(|row| self.sets[h].find(row)).collect();
        for i in gone {
            let row = [self.sets[h].row(i)[0], self.sets[h].row(i)[1]];
            unsettled(prog, row[0], row[1], t);
            prog.stale_holes.lock().unwrap().remove(&row);
            self.kill_hole(prog, h, i, next_round(t));
            if brk!("hole_gone_unread" => false; true) {
                self.mark(fid(h, &row), false);
                self.gone_rows.push((h as u32, i as u32));
            }
        }
    }

    /// Row `i` of `hole` is held no more, nor in any store, from round `r`.
    fn kill_hole(&mut self, prog: &Program, h: usize, i: usize, r: u64) {
        let row = self.sets[h].row(i).to_vec();
        self.sets[h].kill(i);
        for &st in &prog.rels[h].stores {
            let srow: Vec<Val> = prog.stores[st].perm.iter().map(|&c| row[c]).collect();
            self.take_out(st, owner_key(prog, st, &srow, self.peers), &srow, r);
        }
    }

    /// `row` goes from store `st`, held by worker `o`, in round `r`.
    fn take_out(&mut self, st: usize, o: usize, row: &[Val], r: u64) {
        let buf = if o == self.me { self.inserts.entry(r).or_default() } else { &mut self.out_round[o] };
        buf.push(KIL | st as u64);
        buf.extend_from_slice(row);
    }

    /// The cells of layer `s` this change came to hold go, with every value they held.
    fn hold_cells(&mut self, prog: &Program, s: u32) {
        for (rel, key) in self.hold_come.clone().into_iter().filter(|c| prog.rels[c.0].stratum == s && brk!("held_cell_keeps_its_value" => false; true)) {
            let Some(i) = self.sets[rel].cell_row(&key) else { continue };
            for i in self.sets[rel].key_rows(i) {
                let f = fid(rel, self.sets[rel].row(i));
                if prog.given.read().unwrap().contains(&f) || prog.wit && self.sets[rel].witnesses(i).iter().any(|w| w[0] & 0xffff_ffff == AXIOM) {
                    crate::mesh::declined("a value given of a lattice's cell is held back by an unknown");
                }
                if !self.over.contains(&f) {
                    self.over_rows.push((rel as u32, i as u32));
                    self.mark(f, false);
                }
            }
        }
    }

    /// Fact `f` may go (or is held after all): every worker is told.
    fn mark(&mut self, f: u64, held: bool) {
        if held { &mut self.held } else { &mut self.over }.insert(f);
        for o in (0..self.peers).filter(|&o| o != self.me) {
            self.out_hop[o].extend_from_slice(&[MARK | held as u64, f]);
        }
    }

    /// Whether derivation `w` of fact `f` still stands: given and not taken out, or no premise of it gone.
    fn supported(&self, prog: &Program, f: u64, w: &[u64]) -> bool {
        let r = w[0] & 0xffff_ffff;
        if r == REMOVED {
            return false;
        }
        if r == AXIOM || r as usize >= prog.rules.len() {
            return !self.retracted.contains(&f);
        }
        if !self.broken.is_empty() && self.broken.contains(&broken_key(f, w)) {
            return false;
        }
        let mut j = 1;
        while j < w.len() {
            if w[j] != NONE && w[j] & PAIR != 0 {
                let t = (w[j] & 0xffff_ffff) as usize;
                if prog.trees[t].ix.get().is_some_and(|x| x.get().went(self.epoch, w[j + 1], w[j + 2])) {
                    return false;
                }
                j += 3;
                continue;
            }
            if w[j] != NONE && self.over.contains(&w[j]) && !self.held.contains(&w[j]) {
                return false;
            }
            j += 1;
        }
        true
    }

    /// At the end of a change, a row held after all keeps only the derivations that stand: one a change broke is no
    /// support for the next (a fact of no recursion goes when its last standing derivation breaks).
    pub fn prune_witnesses(&mut self, prog: &Program) {
        for (rel, i) in std::mem::take(&mut self.touched) {
            let (rel, i) = (rel as usize, i as usize);
            // (an earlier value of a lattice cell too: what stands for it is explained)
            if self.sets[rel].dead(i) {
                continue;
            }
            let f = fid(rel, if self.sets[rel].w == 0 { &[] } else { self.sets[rel].row(i) });
            let cx = &*self;
            let keep: Vec<bool> = cx.sets[rel].witnesses(i).iter().map(|w| cx.supported(prog, f, w)).collect();
            let mut k = keep.into_iter().rev();
            // (the chain is walked from its last derivation: `witnesses` gives them first to last)
            self.sets[rel].retain_witnesses(i, || k.next().unwrap_or(true));
        }
    }

    /// What of layer `s` may go and is not held goes, from its set and (sealed in the next round) its arrangements.
    pub fn kill_gone(&mut self, prog: &Program, s: u32, cur: u64) {
        let r = next_round(cur);
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.over_rows).into_iter().partition(|&(rel, _)| prog.rels[rel as usize].stratum == s);
        self.over_rows = later;
        for (rel, i) in now {
            let (rel, i) = (rel as usize, i as usize);
            let row = if self.sets[rel].w == 0 { Vec::new() } else { self.sets[rel].row(i).to_vec() };
            // (a value beaten before stands, but its cell goes with the one that beat it: it comes again with the cell)
            let set = &self.sets[rel];
            let cell_goes = || set.better(i).is_some_and(|j| !self.held.contains(&fid(rel, set.row(j))) && self.reseed.contains(&(rel, row[..prog.rels[rel].own.unwrap_or(0)].to_vec())));
            if self.held.contains(&fid(rel, &row)) && !cell_goes() {
                continue;
            }
            self.sets[rel].kill(i);
            self.gone_rows.push((rel as u32, i as u32));
            if prog.rels[rel].thr.is_some() {
                let g = prog.rels[rel].own.unwrap_or(0);
                if let Some(n) = self.counts.get_mut(&(rel, row[..g].to_vec())) {
                    *n -= 1;
                }
            }
            for &st in &prog.rels[rel].stores {
                self.row.clear();
                self.row.extend(prog.stores[st].perm.iter().map(|&c| row[c]));
                let o = owner_key(prog, st, &self.row, self.peers);
                let owners: Vec<usize> = if self.threads < self.peers && (self.repl[st] || prog.stores[st].ks[0] == 0 || self.row.first().is_none_or(|v| val::home(*v).is_none())) {
                    (0..self.peers / self.threads).map(|p| p * self.threads + o % self.threads).collect()
                } else {
                    vec![o]
                };
                for o in owners {
                    let buf = if o == self.me { self.inserts.entry(r).or_insert_with(|| std::mem::take(&mut self.spare_ins)) } else { &mut self.out_round[o] };
                    crate::mesh::spill::room(buf, 1024);
                    buf.push(KIL | st as u64);
                    buf.extend_from_slice(&self.row);
                }
            }
        }
    }

    /// Whether the fact at hand was given, no rule's: a change that says anew what is unknown would not come by it.
    fn is_given(&self, prog: &Program, wit: &[u64]) -> bool {
        if prog.wit { wit.first().is_some_and(|w| w & 0xffff_ffff == AXIOM) } else { self.stands_on == GIVEN }
    }

    /// A fact this worker owns: held already, or new for the next round.
    pub fn derive(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64, wit: &[u64], unknown: bool) {
        // (a hole given goes in the layers below, as any fact does)
        if prog.hole == Some(rel) && epoch_of(cur) > 0 && (phase(cur) >= ADD || rule_layer(cur) >= prog.rels[rel].stratum.max(1) as u64) {
            prog.stale_holes.lock().unwrap().remove(row);
        } else if phase(cur) < ADD {
            return self.derive_gone(prog, rel, row, cur, wit);
        }
        if walled() {
            return;
        }
        if self.spent(prog, rel) {
            return;
        }
        if unknown {
            self.carry(rel);
            return self.derive_unknown(prog, rel, row, cur);
        }
        // a value off a lattice's carrier holes its cell
        if off_carrier(prog, rel, row) {
            if self.is_given(prog, wit) {
                prog.deep_met.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            let k = row.len() - 1;
            self.hole_fact(prog, lattice_term(&prog.rels[rel].name, &row[..k]), "agg_type_error", cur);
            let cell: Vec<Val> = row[..k].iter().copied().chain([unk()]).collect();
            self.derive_unknown(prog, rel, &cell, cur);
            return;
        }
        // a cell left a hole takes no known value
        if self.holds(prog, rel, row) && !prog.doms.contains_key(&rel) {
            // (a value given is told by no rule: a change that holds the cell no more would not find it)
            if self.is_given(prog, wit) {
                prog.deep_met.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            return;
        }
        // a subsumptive relation: a value its key's front dominates starts nothing; one that dominates a member of
        // the front takes its place there
        if let Some(doms) = (!prog.doms.is_empty()).then(|| prog.doms.get(&rel)).flatten() {
            let key = row[..prog.rels[rel].own.unwrap_or(0)].to_vec();
            let front = self.fronts.entry((rel, key.clone())).or_default();
            // a comparison over no number faults: the cell is a hole, its value unknown
            DOM_FAULT.with(|f| f.set(false));
            DOM_REASON.with(|f| f.set(None));
            DOM_UNDECIDED.with(|f| f.borrow_mut().clear());
            DOM_FAULTED.with(|v| v.borrow_mut().clear());
            // whether a value dominates itself is asked too
            dominator(doms, &self.dom_rows, row, row);
            for y in front.iter().filter(|y| y.as_slice() != row) {
                dominator(doms, &self.dom_rows, row, y);
                dominator(doms, &self.dom_rows, y, row);
            }
            let faulted = DOM_FAULT.with(|f| f.get()) && brk!("dominance_fault_is_no" => false; true);
            let undecided = DOM_UNDECIDED.with(|f| std::mem::take(&mut *f.borrow_mut()));
            if faulted || !undecided.is_empty() && brk!("dominance_unknown_decides" => false; true) {
                let d = val::dict();
                let why = if faulted { DOM_REASON.with(|f| f.get()).unwrap_or("arith_type_error") } else { "support_withdrawn" };
                for id in DOM_FAULTED.with(|v| std::mem::take(&mut *v.borrow_mut())) {
                    self.hole_fact(prog, d.func(d.atom("$rule"), &[d.atom(&id)]), why, cur);
                }
                let at = lattice_term(&prog.rels[rel].name, &key);
                self.hole_fact(prog, at, why, cur);
                if prog.edges_on && !faulted {
                    prog.edges.lock().unwrap().extend(undecided.into_iter().map(|u| (at, u)));
                }
                let cell: Vec<Val> = key.iter().copied().chain(std::iter::repeat_n(unk(), row.len() - key.len())).collect();
                self.derive_unknown(prog, rel, &cell, cur);
                return;
            }
            // a held cell's values are kept to compare, never given
            if prog.held_holes.contains(&(rel, key.clone())) || prog.held_holes.contains(&(rel, Vec::new())) {
                let front = self.fronts.entry((rel, key)).or_default();
                if !front.iter().any(|y| y.as_slice() == row) {
                    front.push(row.to_vec());
                }
                return;
            }
            let front = self.fronts.entry((rel, key.clone())).or_default();
            if let Some((y, by)) = front.iter().filter(|y| y.as_slice() != row && brk!("dominance_keep_dominated" => false; true)).find_map(|y| dominator(doms, &self.dom_rows, row, y).map(|r| (y.clone(), r))) {
                if prog.wit {
                    prog.beaten.lock().unwrap().push((rel, row.to_vec(), y.clone(), by.to_string()));
                    prog.late.lock().unwrap().push((rel, row.to_vec(), crate::mesh::form::whole(prog, row, wit)));
                }
                self.dom_seen.entry((rel, key)).or_default().push(row.to_vec());
                return;
            }
            let dom_rows = &self.dom_rows;
            let mut beat = Vec::new();
            front.retain(|y| match dominator(doms, dom_rows, y, row).filter(|_| brk!("dominance_no_retire" => false; true)) {
                Some(by) => {
                    beat.push((y.clone(), by));
                    false
                }
                None => true,
            });
            if !front.iter().any(|y| y.as_slice() == row) {
                front.push(row.to_vec());
            }
            for (y, by) in beat {
                if prog.wit {
                    prog.beaten.lock().unwrap().push((rel, y.clone(), row.to_vec(), by.to_string()));
                }
                self.dom_seen.entry((rel, key.clone())).or_default().push(y);
            }
        }
        let wrow;
        let row = match (!prog.widen.is_empty()).then(|| prog.widen.get(&rel)).flatten() {
            Some(wd) => match self.widen(prog, rel, row, wit, wd) {
                None => return,
                Some(Some(r)) => {
                    wrow = r;
                    &wrow[..]
                }
                Some(None) => row,
            },
            None => row,
        };
        let i = match self.sets[rel].insert(row) {
            Ins::New(i) => i,
            Ins::Held(i) => {
                if let (Some(pf), Some(&r)) = (self.stats.prof.as_deref_mut(), wit.first()) {
                    if let Some(a) = pf.again.get_mut((r & 0xffff_ffff) as usize) {
                        *a += 1;
                    }
                }
                if prog.wit {
                    self.sets[rel].witness(i, wit);
                }
                if !matches!(prog.rels[rel].lat.as_deref(), Some("union" | "hull" | "bitor")) {
                    self.derived_by(prog, rel, row, cur, wit);
                }
                return;
            }
            Ins::Worse => return,
        };
        // a fact a change took out and derives again is back: what stands on it stands (prune_witnesses, supported),
        // and it is founded on its derivation now, not on one of the fact it was before
        if !self.over.is_empty() || !self.founded.is_empty() {
            let f = fid(rel, row);
            self.founded.remove(&f);
            if self.over.contains(&f) && !self.held.contains(&f) {
                self.mark(f, true);
            }
        }
        self.derived_by(prog, rel, row, cur, wit);
        self.sets[rel].stand(i, self.stands_on);
        if prog.wit {
            self.sets[rel].witness(i, wit);
        }
        self.stats.derived += 1;
        if let Some(c) = self.stats.by_rel.get_mut(rel) {
            *c += 1;
        }
        if let (Some(pf), Some(&r)) = (self.stats.prof.as_deref_mut(), wit.first()) {
            if let Some(a) = pf.fresh.get_mut((r & 0xffff_ffff) as usize) {
                *a += 1;
            }
        }
        // a join's contribution makes the cell's new value, which is the fact
        let joined;
        let row = if matches!(prog.rels[rel].lat.as_deref(), Some("union" | "hull" | "bitor")) {
            joined = self.sets[rel].row(i).to_vec();
            &joined[..]
        } else {
            row
        };
        // past the wall a fact is held but starts nothing; one given is given all the same, or `not` would miss it
        if prog.budget > 0 && prog.wall == "space_exhausted" && !prog.unspaced.get(rel).copied().unwrap_or(false) && prog.spent.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= prog.budget {
            prog.cut(rel);
            if !prog.given_alone(rel) { return; }
        }
        let r = next_round(cur);
        news_in(&mut self.news, &mut self.spare_news, r).push((rel as u32, i as u32));
        for &st in &prog.rels[rel].stores {
            self.row.clear();
            self.row.extend(prog.stores[st].perm.iter().map(|&c| row[c]));
            let o = owner_key(prog, st, &self.row, self.peers);
            if self.threads < self.peers && (self.repl[st] || prog.stores[st].ks[0] == 0 || self.row.first().is_none_or(|v| val::home(*v).is_none())) {
                for p in 0..self.peers / self.threads {
                    let o = p * self.threads + o % self.threads;
                    let buf = if o == self.me { self.inserts.entry(r).or_insert_with(|| std::mem::take(&mut self.spare_ins)) } else { &mut self.out_round[o] };
                    crate::mesh::spill::room(buf, 1024);
                    buf.push(INS | st as u64);
                    buf.extend_from_slice(&self.row);
                }
                continue;
            }
            let buf = if o == self.me { self.inserts.entry(r).or_insert_with(|| std::mem::take(&mut self.spare_ins)) } else { &mut self.out_round[o] };
            crate::mesh::spill::room(buf, 1024);
            buf.push(INS | st as u64);
            buf.extend_from_slice(&self.row);
            // every other process learns that its keys have a row, so that it asks only where one may be
            if self.threads < self.peers {
                for p in (0..self.peers / self.threads).filter(|&p| p != o / self.threads) {
                    let to = p * self.threads + o % self.threads;
                    let buf = if to == self.me { self.inserts.entry(r).or_insert_with(|| std::mem::take(&mut self.spare_ins)) } else { &mut self.out_round[to] };
                    crate::mesh::spill::room(buf, 1024);
                    buf.push(FAR | st as u64);
                    buf.extend(prog.stores[st].ks.iter().map(|&l| far_key(st, &self.row[..l])));
                }
            }
        }
        // a threshold's member raises its group's count
        if let Some(c) = prog.rels[rel].thr {
            let g = prog.rels[rel].own.unwrap_or(0);
            let n = self.counts.entry((rel, row[..g].to_vec())).or_insert(0);
            *n += 1;
            let n = *n;
            let mut cnt = row[..g].to_vec();
            cnt.push(val::int(n));
            self.emit(prog, c, &cnt, cur, &[FOLDED | 1 << 32, fid(rel, row)]);
            if brk!("thr_n_minus_one" => true; false) {
                cnt[g] = val::int(n + 1);
                self.emit(prog, c, &cnt, cur, &[FOLDED | 1 << 32, fid(rel, row)]);
                cnt[g] = val::int(n);
            }
            // with the members that may be there, the count may reach further
            if let Some(&u) = self.ucounts.get(&(rel, row[..g].to_vec())).filter(|_| prog.rels[c].stratum <= prog.rels[rel].stratum) {
                cnt[g] = val::int(n + u);
                self.emit_unknown(prog, c, &cnt, cur);
                self.count_rests(prog, rel, c, &cnt);
            }
        }
    }

    /// A contribution to a widened hull: None when its cell is held, the widened row once the cell improved N times
    /// along its recursion and an end moved, else as it is.
    fn widen(&mut self, prog: &Program, rel: usize, row: &[Val], wit: &[u64], (n, th): &(u64, Vec<i64>)) -> Option<Option<Vec<Val>>> {
        use crate::mesh::join::{interval, iv, join, widen_iv, Join};
        let w = row.len();
        let rid = wit.first().map(|&x| x & 0xffff_ffff).unwrap_or(AXIOM);
        let ck = (rel, row[..w - 1].to_vec());
        if prog.frozen.contains_key(&ck) {
            // a descent seeds the cell at its value and gathers what the rules give it; once closed it takes nothing
            if prog.narrowing && rid == AXIOM {
                return Some(None);
            }
            if prog.narrowing {
                let f = self.fresh.entry(ck).or_insert(row[w - 1]);
                if let Some(j) = join(Join::Hull, *f, row[w - 1]) {
                    *f = j;
                }
            }
            return None;
        }
        if rid >= FOLDED || !prog.widen_rec.contains(&(rid as usize)) {
            return Some(None);
        }
        let Some(o) = self.sets[rel].cell(&ck.1) else { return Some(None) };
        let Some(j) = join(Join::Hull, o, row[w - 1]).filter(|&j| j != o) else { return Some(None) };
        let s = self.wsteps.entry(ck.clone()).or_default();
        let due = brk!("widen_late" => *s > *n; *s >= *n);
        *s += 1;
        let (Some(oi), Some(ji)) = (interval(o), interval(j)) else { return Some(None) };
        if !due {
            return Some(None);
        }
        let wi = widen_iv(oi, ji, th);
        if wi == ji {
            return Some(None);
        }
        let r = self.widened.entry(ck.clone()).or_default();
        *r = (r.0 || wi.0 != ji.0, r.1 || wi.1 != ji.1);
        self.wlog.entry(ck.clone()).or_default().push([o, row[w - 1], j, iv(wi.0, wi.1)]);
        let mut out = ck.1;
        out.push(iv(wi.0, wi.1));
        Some(Some(out))
    }

    /// A tuple a hole left unknown: kept apart, unless it holds; new ones start the plans as facts do.
    fn derive_unknown(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64) {
        // an unknown contribution to a lattice leaves its cell's value unknown, whatever it would have been
        let cell;
        if prog.rels[rel].lat.is_some() && brk!("lattice_poison_off" => true; false) {
            return;
        }
        let row = match (&prog.rels[rel].lat, prog.rels[rel].own) {
            (Some(_), Some(k)) if k < row.len() && row[k..].iter().any(|&v| v != unk()) => {
                cell = row[..k].iter().copied().chain(std::iter::repeat_n(unk(), row.len() - k)).collect::<Vec<_>>();
                &cell[..]
            }
            _ => row,
        };
        if self.sets[rel].contains(row) {
            return;
        }
        if epoch_of(cur) > 0 {
            again_or_not(prog, Some(rel), cur);
        }
        let Ins::New(i) = self.usets[rel].insert(row) else { return };
        note_wild(prog, rel, row);
        // what a hole left out is noted `unknown(A)`, itself unknown; where it is read above, once its layer is done
        // and only if nothing concluded it since
        if brk!("shrug_meta_off" => true; false) {
        } else if let Some(Some(u)) = prog.meta_unk.get(rel).filter(|u| u.is_some_and(|u| prog.rels[u].stratum > prog.rels[rel].stratum) && !row.contains(&unk())) {
            self.pending_meta.push((rel, row.to_vec(), *u));
        } else if let Some(Some(u)) = prog.meta_unk.get(rel) {
            let d = val::dict();
            let name = prog.rels[rel].name.split('[').next().unwrap_or_default().trim_end_matches("@next");
            let a = if row.is_empty() { d.atom(name) } else { d.func(d.atom(name), row) };
            self.emit_unknown(prog, *u, &[a], cur);
            if prog.edges_on {
                let t = crate::mesh::shrug::node(prog, rel, row);
                prog.edges.lock().unwrap().push((crate::mesh::shrug::node(prog, *u, &[a]), t));
            }
        }
        // a member that may be there: its group's count may be one more
        if let Some(c) = prog.rels[rel].thr.filter(|_| brk!("shrug_thr_bound_off" => false; true)) {
            let g = prog.rels[rel].own.unwrap_or(0);
            if !row[..g].contains(&unk()) {
                if prog.edges_on {
                    self.umembers.entry((rel, row[..g].to_vec())).or_default().push(crate::mesh::shrug::node(prog, rel, row));
                }
                if row[g..].iter().any(|&v| any_number(v)) {
                    self.umany.insert((rel, row[..g].to_vec()));
                }
                let u = self.ucounts.entry((rel, row[..g].to_vec())).or_insert(0);
                *u += 1;
                // read above: counted once the members are all in, so the known ones are counted first in any order
                if prog.rels[c].stratum > prog.rels[rel].stratum {
                    if *u == 1 {
                        self.pending_thr.push((rel, row[..g].to_vec()));
                    }
                } else {
                    let n = *u + self.counts.get(&(rel, row[..g].to_vec())).copied().unwrap_or(0);
                    let mut cnt = row[..g].to_vec();
                    cnt.push(if row[g..].iter().any(|&v| any_number(v)) { unk() } else { val::int(n) });
                    self.emit_unknown(prog, c, &cnt, cur);
                    self.count_rests(prog, rel, c, &cnt);
                }
            }
        }
        // an unknown row is held as a fact is: past the wall it starts nothing
        if prog.budget > 0 && prog.wall == "space_exhausted" && !prog.unspaced.get(rel).copied().unwrap_or(false) && prog.spent.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= prog.budget {
            prog.cut(rel);
            return;
        }
        let r = next_round(cur);
        news_in(&mut self.news, &mut self.spare_news, r).push((rel as u32 | UNEWS, i as u32));
        if let Some(f) = prog.unk_rows.get(rel) {
            f.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let st = ustore(prog, rel);
        let o = owner_key(prog, st, &[], self.peers);
        let buf = if o == self.me { self.inserts.entry(r).or_insert_with(|| std::mem::take(&mut self.spare_ins)) } else { &mut self.out_round[o] };
        crate::mesh::spill::room(buf, 1024);
        buf.push(INS | st as u64);
        buf.extend_from_slice(row);
    }

    /// A count that may be: it rests on the members of its group that may be there.
    fn count_rests(&self, prog: &Program, rel: usize, c: usize, cnt: &[Val]) {
        if let Some(ms) = self.umembers.get(&(rel, cnt[..cnt.len() - 1].to_vec())) {
            let n = crate::mesh::shrug::node(prog, c, cnt);
            prog.edges.lock().unwrap().extend(ms.iter().map(|m| (n, *m)));
        }
    }

    /// The budget counts steps, a carried unknown's as a firing's, the members of a cell a layer of the data gives none:
    /// past it a step derives nothing.
    fn spent(&mut self, prog: &Program, rel: usize) -> bool {
        // past the space wall a stratum above the one it cut does not run, as past the budget
        if prog.budget > 0 && prog.wall == "space_exhausted" {
            let c = prog.cut_from.load(std::sync::atomic::Ordering::Relaxed);
            return c > 0 && prog.stops_readers && !prog.unspaced.get(rel).copied().unwrap_or(false) && prog.rels[rel].stratum > u32::MAX - c as u32 && prog.reads_the_cut(rel);
        }
        if prog.budget == 0 || prog.wall != "budget_exhausted" || prog.unspaced.get(rel).copied().unwrap_or(false) || prog.members.get(rel).copied().unwrap_or(false) {
            return false;
        }
        if brk!("wall_spares_folds" => prog.aggs.iter().any(|a| a.into == rel) || prog.rules.iter().any(|r| r.head.rel == rel && r.body.iter().any(|b| matches!(b, crate::mesh::plan::B::Agg(..)))); false) {
            return false;
        }
        use std::sync::atomic::Ordering::Relaxed;
        self.stats.charged += 1;
        if self.stats.charged == 64 {
            prog.spent.fetch_add(64, Relaxed);
            self.stats.charged = 0;
        }
        if prog.spent.load(Relaxed) >= prog.budget {
            prog.spent.fetch_max(prog.budget + 1, Relaxed);
            prog.cut(rel);
            return true;
        }
        false
    }

    fn carry(&mut self, rel: usize) {
        self.stats.carried += 1;
        if self.stats.carried_by.len() <= rel {
            self.stats.carried_by.resize(rel + 1, 0);
        }
        self.stats.carried_by[rel] += 1;
    }

    fn emit_unknown(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64) {
        if let Some(m) = prog.met.get(rel) {
            m.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        if self.spent(prog, rel) {
            return;
        }
        self.carry(rel);
        let o = owner_fact(rel, &row[..prog.rels[rel].own.unwrap_or(row.len())], self.peers);
        if o == self.me {
            self.derive_unknown(prog, rel, row, cur);
        } else {
            self.stats.sent += 1;
            self.out_hop[o].push(DER | UNKBIT | rel as u64);
            self.out_hop[o].extend_from_slice(row);
        }
    }

    /// `hole[$kernel](At, Why)`: what could not be computed, and why.
    fn hole_fact(&mut self, prog: &Program, at: Val, why: &str, cur: u64) {
        if let Some(h) = prog.hole.filter(|_| self.hunt.is_none()) {
            if !said_again(prog, at) {
                prog.deep_met.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            if why != "support_withdrawn" {
                prog.faulted_rules.lock().unwrap().insert(at);
            }
            if let Some((rel, key)) = cell_of(prog, at) {
                prog.cells_said.lock().unwrap().insert((rel, key, why == "agg_type_error"));
            }
            if epoch_of(cur) > 0 && !self.settling {
                again_or_not(prog, None, cur);
            }
            if rule_layer(cur) > prog.rels[h].stratum as u64 && prog.rels[h].negs.iter().chain(prog.rels[h].deltas.iter().filter(|_| !self.settling)).any(|&p| prog.rules[prog.plans[p].rule].stratum as u64 == rule_layer(cur)) {
                prog.deep_met.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            // (what fires as the change takes facts out is the world before it)
            if epoch_of(cur) > 0 && phase(cur) < ADD && !self.settling {
                return;
            }
            let why = val::dict().atom(why);
            unsettled(prog, at, why, cur);
            if tick() > 0 {
                prog.holed_now.lock().unwrap().insert((at, why));
            }
            self.emit(prog, h, &[at, why], cur, &[AXIOM]);
        }
    }

    /// The hole of a lattice's cell an unknown contribution withdrew, said once its layer is done: a cell a fault holed
    /// says the fault alone.
    fn withdrawn_cell(&mut self, prog: &Program, rel: usize, key: &[Val], cell: Val, cur: u64) {
        if self.hunt.is_some() || brk!("cell_two_reasons" => true; false) {
            return self.hole_fact(prog, cell, "support_withdrawn", cur);
        }
        if prog.deep.get(rel) != Some(&false) {
            prog.deep_met.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        if self.left_out.insert(cell) {
            self.pending_wd.push((cell, rel, key.iter().copied().chain([unk()]).collect()));
        }
    }

    /// `derived_by[$kernel]($fact(Rel, Book, Args), Rule, Tick)` of a fact a rule derived, where a rule reads it.
    fn derived_by(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64, wit: &[u64]) {
        let Some(db) = prog.derived_by else { return };
        let Some(&w) = wit.first() else { return };
        let ri = (w & 0xffff_ffff) as usize;
        let name = &prog.rels[rel].name;
        // (what holds of any value is an answer to a call, and no fact)
        if ri >= FOLDED as usize || rel == db || row.contains(&any()) || name.starts_with('$') || name.contains("[$") {
            return;
        }
        // (a fact of the next tick is told there, by its own name)
        let mut plain = String::new();
        let (db, name, at) = match (name.split_once("@next["), prog.derived_next) {
            (Some((n, b)), Some(dn)) if !n.contains('@') => {
                plain.extend([n, "[", b]);
                (dn, &plain, tick() + 1)
            }
            _ if name.contains('@') => return,
            _ => (db, name, tick()),
        };
        let d = val::dict();
        self.emit(prog, db, &[d.fact(name, row), prog.rules[ri].rid, val::int(at)], cur, &[AXIOM]);
    }

    /// Each subsumptive cell of a layer just closed, checked against every value it was given: a value that
    /// dominates itself (`dominance_cycle`), or one dominated by no member of the front, or a member dominated
    /// (`dominance_intransitive`), is a conflict, and the cell a hole whose parties are those values.
    fn sub_check(&mut self, prog: &Program, s: u64, cur: u64) {
        let mut keys: Vec<(usize, Vec<Val>)> = self.fronts.keys().filter(|(r, _)| prog.rels[*r].stratum as u64 + 1 == s && prog.doms.contains_key(r)).cloned().collect();
        keys.sort();
        let d = val::dict();
        for (rel, key) in keys {
            let doms = &prog.doms[&rel];
            let held = prog.held_holes.contains(&(rel, key.clone())) || prog.held_holes.contains(&(rel, Vec::new()));
            let mut all: Vec<Vec<Val>> = self.fronts[&(rel, key.clone())].clone();
            all.extend(self.dom_seen.get(&(rel, key.clone())).into_iter().flatten().cloned());
            all.sort();
            all.dedup();
            let dom = |x: &[Val], y: &[Val]| dominator(doms, &self.dom_rows, x, y).is_some();
            let mut parties: Vec<Vec<Val>> = all.iter().filter(|v| dom(v, v)).cloned().collect();
            let mut why = "dominance_cycle";
            if parties.is_empty() {
                why = "dominance_intransitive";
                // the front: as the cell holds it, or for a held cell as inserting the values in order makes it
                let front: Vec<Vec<Val>> = if held {
                    let mut f: Vec<Vec<Val>> = Vec::new();
                    for v in &all {
                        if f.iter().any(|y| dom(v, y)) {
                            continue;
                        }
                        f.retain(|y| !dom(y, v));
                        f.push(v.clone());
                    }
                    f
                } else {
                    self.fronts[&(rel, key.clone())].clone()
                };
                for v in all.iter().filter(|v| !front.contains(v)) {
                    if !front.iter().any(|a| dom(v, a)) {
                        parties.push(v.clone());
                        parties.extend(all.iter().filter(|x| dom(v, x)).cloned());
                    }
                }
                for a in &front {
                    for x in all.iter().filter(|x| *x != a) {
                        if dom(a, x) {
                            parties.push(a.clone());
                            parties.push(x.clone());
                        }
                    }
                }
            }
            if parties.is_empty() {
                // each value not on the front is witnessed by the first member, in canonical order, that dominates it
                if prog.wit && !held {
                    let mut front: Vec<(String, Vec<Val>)> = self.fronts[&(rel, key.clone())].iter().map(|y| (crate::mesh::why::text(prog, rel, y), y.clone())).collect();
                    front.sort();
                    let mut beaten = Vec::new();
                    for v in all.iter().filter(|v| !front.iter().any(|(_, y)| y == *v)) {
                        if let Some((y, by)) = front.iter().find_map(|(_, y)| dominator(doms, &self.dom_rows, v, y).map(|r| (y, r))) {
                            beaten.push((rel, v.clone(), y.clone(), by.to_string()));
                        }
                    }
                    prog.beaten.lock().unwrap().extend(beaten);
                }
                continue;
            }
            let name = &prog.rels[rel].name;
            let cell = lattice_term(name, &key);
            let mut cs = prog.conflicts.lock().unwrap();
            let ps = cs.entry(cell).or_default();
            for p in &parties {
                let f = d.fact(name, p);
                if !ps.contains(&f) {
                    ps.push(f);
                }
            }
            drop(cs);
            self.hole_fact(prog, cell, why, cur);
            let w = prog.rels[rel].arity;
            let ucell: Vec<Val> = key.iter().copied().chain(std::iter::repeat_n(unk(), w - key.len())).collect();
            if prog.edges_on {
                prog.edges.lock().unwrap().push((crate::mesh::shrug::node(prog, rel, &ucell), cell));
            }
            self.derive_unknown(prog, rel, &ucell, cur);
        }
    }

    fn note_read(&mut self, p: usize, k: usize, n: u64, key: &[Val]) {
        if let Some(pf) = self.stats.prof.as_deref_mut() {
            if let Some(c) = pf.steps[p].get_mut(k) {
                c[1] += n;
                c[2] = c[2].max(n);
            }
            if !key.is_empty() && n > 0 {
                pf.hot[p][k].note(key, n);
            }
        }
    }

    /// Whether what a rule concludes may wait a little (`gather`): not where a derivation beside the first is kept or
    /// counted, nor while a change is evaluated, which takes rows out. Made once the world is large, so a small one pays
    /// nothing for it, and where all the workers' sieves are a 64th of the memory.
    fn gathers(&mut self, prog: &Program, cur: u64) -> bool {
        if prog.wit || epoch_of(cur) > 0 || prog.derived_by.is_some() || self.stats.prof.is_some() || !self.hunts.is_empty() {
            return false;
        }
        if self.sieve.is_empty() {
            let may = crate::engine::MEMORY_LIMIT.load(std::sync::atomic::Ordering::Relaxed);
            if self.stats.firings < SIEVE as u64 || may > 0 && (SIEVE * 8 * 64 * self.threads) as i64 > may {
                return false;
            }
            self.sieve.resize(SIEVE, 0);
        }
        // (a layer begun is another one: what was said in the one before is not said in it)
        if self.sieved.0 != stratum_of(cur) {
            self.sieved = (stratum_of(cur), self.sieved.1 + 1);
        }
        true
    }

    /// A row concluded, held until some are: what each of them reads, far apart in memory, is fetched at once.
    fn gather(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64) {
        let h = val::hash_row(self.sieved.1 << 32 | rel as u64, row);
        prefetch(&self.sieve[h as usize & (SIEVE - 1)]);
        self.gathered.extend([(self.stands_on as u64) << 32 | rel as u64, h]);
        self.gathered.extend_from_slice(row);
        self.gathered_n += 1;
        if self.gathered_n == GATHERED {
            self.scatter(prog, cur);
        }
    }

    /// The rows gathered go to their owners, but for one this worker sent a little while ago, in this layer: a ring gives
    /// one row by many ways at once, and only the first need go there.
    fn scatter(&mut self, prog: &Program, cur: u64) {
        let mut of = std::mem::take(&mut self.gathered);
        self.gathered_n = 0;
        let (mut i, mut mine) = (0, 0);
        while i < of.len() {
            let (rel, h) = (of[i] as u32 as usize, of[i + 1]);
            let end = i + 2 + prog.rels[rel].arity;
            if std::mem::replace(&mut self.sieve[h as usize & (SIEVE - 1)], h) != h {
                let row = &of[i + 2..end];
                let o = owner_fact(rel, row, self.peers);
                if o == self.me {
                    self.sets[rel].fetch(row);
                    of.copy_within(i..end, mine);
                    mine += end - i;
                } else {
                    self.stats.sent += 1;
                    self.out_hop[o].push(DER | of[i]);
                    self.out_hop[o].extend_from_slice(row);
                }
            }
            i = end;
        }
        i = 0;
        while i < mine {
            let rel = of[i] as u32 as usize;
            let end = i + 2 + prog.rels[rel].arity;
            self.stands_on = (of[i] >> 32) as u16;
            self.derive(prog, rel, &of[i + 2..end], cur, &[], false);
            i = end;
        }
        // (what was derived may have concluded more)
        if self.gathered.is_empty() {
            of.clear();
            self.gathered = of;
        }
    }

    fn emit(&mut self, prog: &Program, rel: usize, row: &[Val], cur: u64, wit: &[u64]) {
        // a lattice's cell is owned by its key, so one worker holds its value; a threshold's members by their group
        let o = owner_fact(rel, &row[..prog.rels[rel].own.unwrap_or(row.len())], self.peers);
        if matches!(wit, [AXIOM | FOLDED]) {
            self.stands_on = GIVEN;
        }
        if o == self.me {
            self.derive(prog, rel, row, cur, wit, false);
        } else {
            self.stats.sent += 1;
            self.out_hop[o].push(DER | if self.negseed { NEGBIT } else { 0 } | (self.stands_on as u64) << 32 | rel as u64);
            self.out_hop[o].extend_from_slice(row);
            if told(prog, cur) {
                self.out_hop[o].extend_from_slice(wit);
            }
        }
    }
}

/// A declared function's key with two values among the rows the workers let go: the world is then evaluated again
/// with every such row kept, for the refusal to name them.
pub static PROMISE_BROKE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
type Seen = crate::mesh::HashMap<usize, (usize, crate::mesh::HashMap<u64, u64>)>;
static PROMISE_SEEN: std::sync::Mutex<Option<Seen>> = std::sync::Mutex::new(None);

/// One worker's rows of `rel` set against a declared function's promise before they are let go: each key's value
/// by its hash, across the workers; the hashes are dropped once every worker gave its rows.
pub fn promise_rows(name: &str, arity: usize, rel: usize, set: &Set, peers: usize) {
    let Some(ps) = crate::mesh::world::PROMISES.get() else { return };
    let Some(p) = ps.iter().find(|p| !p.tree && p.of(name, arity)) else { return };
    let mut g = PROMISE_SEEN.lock().unwrap();
    let all = g.get_or_insert_with(Default::default);
    let (n, by) = all.entry(rel).or_default();
    let mut kb = Vec::with_capacity(p.key.len());
    let mut vb = Vec::with_capacity(p.to.len());
    // (a row a change took out holds no value)
    for row in set.held().filter(|_| set.w > 0) {
        if row.contains(&any()) {
            continue;
        }
        kb.clear();
        kb.extend(p.key.iter().map(|&i| row[i]));
        vb.clear();
        vb.extend(p.to.iter().map(|&i| row[i]));
        let v = val::hash_row(5, &vb);
        if *by.entry(val::hash_row(4, &kb)).or_insert(v) != v && brk!("function_check_off" => false; true) {
            PROMISE_BROKE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    *n += 1;
    if *n == peers {
        all.remove(&rel);
    }
}

/// Bind the premise a plan starts at from one of its rows; false if the row does not match.
#[inline]
fn bind(src: &[M], row: &[Val], slots: &mut [Val]) -> bool {
    src.iter().zip(row).all(|(m, v)| matches(m, *v, slots))
}

/// A row no open place is in against what a premise asks.
#[inline]
fn matches_known(m: &M, v: Val, slots: &mut [Val]) -> bool {
    match m {
        M::Bind(s) => {
            slots[*s as usize] = v;
            true
        }
        M::Eq(s) => slots[*s as usize] == v,
        M::Is(c) => *c == v,
        M::Pat(t, fresh) => pattern(t, v, fresh, &mut 0, slots),
    }
}

/// The open places of a row a plan starts from, by the variable that binds each.
fn open_places(src: &[M], row: &[Val]) -> Vec<(u16, usize)> {
    src.iter().zip(row).enumerate().filter_map(|(j, (m, v))| match m {
        M::Bind(s) if *v == any() => Some((*s, j)),
        _ => None,
    }).collect()
}

/// The instance a premise takes of an open answer, where it asks a value at an open place: a fact of its own.
fn instance(src: &[M], row: &[Val], slots: &[Val]) -> Option<Vec<Val>> {
    let mut it: Option<Vec<Val>> = None;
    for (j, (m, v)) in src.iter().zip(row).enumerate() {
        let c = match m {
            M::Eq(s) if *v == any() && slots[*s as usize] != any() => slots[*s as usize],
            M::Is(c) if *v == any() => *c,
            _ => continue,
        };
        it.get_or_insert_with(|| row.to_vec())[j] = c;
    }
    it
}

/// The parents of a walked closure's edges open below: each reaches any node.
fn tree_open(prog: &Program, arrs: &[&Vec<Arrangement>], tree: usize) -> Vec<Val> {
    let d = &prog.trees[tree];
    if !prog.rels[d.of].open {
        return Vec::new();
    }
    let st = prog.arrs[d.arr].store;
    let perm = &prog.stores[st].perm;
    let (pc, cc) = (perm.iter().position(|&x| x == 0).unwrap(), perm.iter().position(|&x| x == 1).unwrap());
    let mut out = Vec::new();
    for sh in arrs {
        sh[st].look(0, &[], Ver::All, 0, |row| {
            if row[cc] == any() && row[pc] != any() {
                out.push(row[pc]);
            }
        });
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The pairs of a walked closure an edge with an unknown end makes, the unknown end `unk()`, each with the edges it
/// stands on.
fn tree_unknowns(prog: &Program, arrs: &[&Vec<Arrangement>], cx: &Cx, tree: usize, ix: &crate::mesh::tree::Tree) -> std::collections::BTreeMap<(Val, Val), Vec<(Val, Val)>> {
    let of = prog.trees[tree].of;
    let us = &arrs[owner_key(prog, ustore(prog, of), &[], cx.peers).min(arrs.len() - 1)][ustore(prog, of)];
    let mut out: std::collections::BTreeMap<(Val, Val), Vec<(Val, Val)>> = Default::default();
    if us.batches().is_empty() {
        return out;
    }
    us.look(0, &[], Ver::All, 0, |row| {
        for pair in unknown_pairs(ix, std::iter::once((row[0], row[1]))) {
            out.entry(pair).or_default().push((row[0], row[1]));
        }
    });
    out
}

/// A pair of a closure read unknown rests on the edges it stands on: noted as what the reader read, and on its way
/// back to them. Says how much of `uread` and `usrc` to take off after.
fn pair_read(prog: &Program, cx: &mut Cx, tree: usize, pair: (Val, Val), edges: &[(Val, Val)]) -> (usize, usize) {
    let at = (cx.uread.len(), cx.usrc.len());
    let t = &prog.trees[tree];
    for &(p, c) in edges {
        // (the open end is told by the label of the edge's)
        let row = vec![if pair.0 == unk() { p } else { pair.0 }, if pair.1 == unk() { c } else { pair.1 }];
        if prog.hole.is_some() {
            let step = val::dict().atom(&t.step);
            prog.unk_via.lock().unwrap().entry((false, t.rel, row.clone())).or_default().insert(((false, t.of, vec![p, c]), step));
        }
        cx.uread.push((t.rel, row));
        if prog.edges_on {
            cx.usrc.push(crate::mesh::shrug::node(prog, t.of, &[p, c]));
        }
    }
    at
}

/// The pairs of a closure the edges with an unknown end make: every ancestor of a known parent reaches an unknown
/// descendant, every descendant of a known child has an unknown ancestor; an edge that may not be there, both ends
/// known, may join each ancestor of the one to each descendant of the other.
pub fn unknown_pairs(ix: &crate::mesh::tree::Tree, edges: impl Iterator<Item = (Val, Val)>) -> Vec<(Val, Val)> {
    let mut out = Vec::new();
    for (p, c) in edges {
        // (a labeled unknown is one: taken for a node it left every pair of the closure unknown)
        let [p, c] = [p, c].map(|v| if crate::mesh::label::wild(v) { unk() } else { v });
        if p != unk() && c == unk() {
            out.extend(ix.and_up(p, None).into_iter().map(|a| (a, unk())));
        } else if p == unk() && c != unk() {
            out.extend(ix.and_down(c, None).into_iter().map(|d| (unk(), d)));
        } else if p != unk() {
            let down = ix.and_down(c, None);
            for a in ix.and_up(p, None) {
                out.extend(down.iter().map(|&d| (a, d)).filter(|&(a, d)| {
                    let mut held = false;
                    ix.each(Some(a), Some(d), None, |_, _| held = true);
                    !held
                }));
            }
        } else {
            out.push((unk(), unk()));
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

pub fn exec(prog: &Program, arrs: &[&Vec<Arrangement>], cx: &mut Cx, p: usize, k: usize, slots: &mut [Val], cur: u64) {
    // (one that goes through an unknown is no derivation of the fact looked for)
    if cx.hunted || cx.hunt.is_some() && cx.unk > 0 {
        return;
    }
    let plan = &prog.plans[p];
    if let Some(pf) = cx.stats.prof.as_deref_mut() {
        if k == 0 {
            pf.fired.insert((plan.rule, round_of(cur), pf.whole));
        }
        match pf.steps[p].get_mut(k) {
            Some(c) => c[0] += 1,
            None if cx.unk == 0 => pf.conc[p] += 1,
            None => {}
        }
    }
    if k == plan.steps.len() {
        let rule = &prog.rules[plan.rule];
        let mut row = [0u64; 32];
        let n = rule.head.args.len();
        let made = cx.unk > 0 && (prog.rels[rule.head.rel].lat.is_some() || prog.rels[rule.head.rel].name.starts_with('$'));
        for (i, a) in rule.head.args.iter().enumerate() {
            row[i] = match a {
                _ if cx.unk == 0 && !crate::mesh::label::ON.load(std::sync::atomic::Ordering::Relaxed) => build(a, slots),
                T::Var(v) if crate::mesh::label::is_label(slots[*v as usize]) => slots[*v as usize],
                // (a cell's or a group's key is known or it is not)
                _ if (made || matches!(a, T::Var(_)) && has_unk(a, slots)) && reads_unk(a, slots) => unk(),
                _ => build(a, slots),
            };
        }
        cx.stats.firings += 1;
        if cx.sought.is_some() {
            let d = (cx.hunt == Some(fid(rule.head.rel, &row[..n]))).then(|| (stand(prog, plan.rule, slots), cx.places_of(prog, plan.rule)));
            if let Some(s) = &mut cx.sought { s.extend(d) }
            return;
        }
        if cx.unk > 0 {
            conclude_unknown(prog, cx, p, cur, &mut row, n);
            return;
        }
        // (what is known is settled when the unknown is said: a value off its lattice's carrier among it, by its rule run again)
        let off = prog.rels[rule.head.rel].lat.is_some() && off_carrier(prog, rule.head.rel, &row[..n]);
        if off && phase(cur) >= ADD {
            if let Some(at) = prog.faulted_at.get(plan.rule) {
                at.fetch_max(epoch_of(cur) + says_unknown(cur) as u64, std::sync::atomic::Ordering::Relaxed);
            }
        }
        if off != (phase(cur) == UNK) && epoch_of(cur) > 0 {
            return;
        }
        let one = if cx.hunts.is_empty() { None } else { Some(fid(rule.head.rel, &row[..n])) };
        if one.is_some_and(|f| !cx.hunts.contains(&f)) {
            return;
        }
        if prog.stands.get(rule.head.rel).is_some_and(|&x| x) {
            cx.stands_on = stand(prog, plan.rule, slots);
        } else {
            cx.stands_on = 0;
        }
        let to = &prog.rels[rule.head.rel];
        if cx.gathering && cx.unk == 0 && !cx.negseed && to.own.is_none() && to.lat.is_none() && !prog.doms.contains_key(&rule.head.rel) {
            return cx.gather(prog, rule.head.rel, &row[..n], cur);
        }
        let mut wit = std::mem::take(&mut cx.wbuf);
        if told(prog, cur) {
            cx.witness(prog, plan.rule, cur, &row[..n], &mut wit);
        }
        cx.emit(prog, rule.head.rel, &row[..n], cur, &wit);
        cx.wbuf = wit;
        if let Some(f) = one.filter(|f| cx.held.contains(f)) {
            cx.hunts.remove(&f);
            cx.hunted = cx.hunts.is_empty();
        }
        return;
    }
    match &plan.steps[k] {
        Step::Look { arr, key, acts, ver, neg, at, seek, or } => {
            if let Some(others) = plan.turns.get(k).filter(|o| !o.is_empty() && cx.threads >= cx.peers) {
                let other = turn(prog, arrs, cx.peers, slots, p, k, others);
                if other != p {
                    return exec(prog, arrs, cx, other, k, slots, cur);
                }
            }
            let (arr, key, acts) = if or.is_empty() || cx.threads < cx.peers {
                (arr, key, acts)
            } else {
                match cheapest(prog, arrs, cx.peers, slots, std::iter::once((*arr, &key[..])).chain(or.iter().map(|o| (o.arr, &o.key[..])))) {
                    0 => (arr, key, acts),
                    i => (&or[i - 1].arr, &or[i - 1].key, &or[i - 1].acts),
                }
            };
            let mut kb = [0u64; 32];
            let n = key.len();
            for (i, t) in key.iter().enumerate() {
                kb[i] = build(t, slots);
                // (a key not known whole is looked for among all)
                if cx.unk > 0 && val::is_func(kb[i]) && !crate::mesh::label::is_label(kb[i]) && unk_in(kb[i]) {
                    kb[i] = unk();
                }
            }
            let (st, ki) = (prog.arrs[*arr].store, prog.arrs[*arr].ki);
            let o = cx.reader(owner_key(prog, st, &kb[..n], cx.peers), &kb[..n], st);
            if !cx.local(o) {
                if !*neg && cx.far_none(prog, arrs, o, st, prog.arrs[*arr].rel, &kb[..n]) {
                    return;
                }
                probe(prog, cx, p, k, slots, o);
                return;
            }
            let a = &arrs[o][st];
            let rel = prog.arrs[*arr].rel;
            let open = prog.arrs[*arr].open;
            let side = *neg || open || {
                let (u, an) = (unk(), any());
                kb[..n].iter().any(|&v| v == u || v == an || crate::mesh::label::is_label(v))
            } || says_unknown(cur) && prog.unk_rows.get(rel).is_none_or(|f| f.load(std::sync::atomic::Ordering::Relaxed)) && {
                let us = ustore(prog, rel);
                !arrs[owner_key(prog, us, &[], cx.peers).min(arrs.len() - 1)][us].batches().is_empty()
            };
            if side && look_side(prog, arrs, cx, p, k, slots, cur, (key, acts, *ver, *neg, *at), &kb, st, ki, a, rel) {
                return;
            }
            let ver = *ver;
            let mut nr = 0u64;
            // (what may go is found in the world as it stood before the change)
            // in a change, what came below the layer comes at its round 0 together, as a layer's first pass reads
            // it: a pair of it is found from the premise the rule names first, which binds the rest, so a source
            // read late does not walk all of it once per row. And what may go: a derivation that read several facts
            // gone is found from the first of them, a premise before it read as what the change left; but one a
            // group no longer empty breaks is broken though a fact gone beside it comes back
            let loose = if epoch_of(cur) == 0 || *neg { 0 } else { loose_at(prog, plan.rule, *at) };
            // (a row swapped starts no plan of a premise that reads both alike: it is found where the others start)
            let (ver, vc) = if phase(cur) == UNK {
                (Ver::All, 0)
            } else if loose != 0 && phase(cur) != HELD {
                if phase(cur) < ADD { (Ver::Before, cur & !((1 << 56) - 1)) } else { (Ver::New, cur) }
            } else if phase(cur) < ADD {
                (if matches!(ver, Ver::New) && !*neg && !cx.negseed { Ver::Kept } else { Ver::Before }, cur & !((1 << 56) - 1))
            } else {
                match ver {
                    Ver::New if epoch_of(cur) > 0 => (Ver::Old, old_at(cur)),
                    Ver::Old if epoch_of(cur) > 0 => (Ver::New, cur),
                    Ver::Old => (ver, old_at(cur)),
                    v => (v, cur),
                }
            };
            let perm = &prog.stores[st].perm;
            let sk = seek.as_ref().filter(|_| cx.sought.is_none()).and_then(|(cv, cu, t)| Some((perm.iter().position(|c| c == cv)?, perm.iter().position(|c| c == cu)?, int_of(t, slots)?)));
            // (nothing is made here outside a change: this is the innermost loop of every evaluation)
            let back = (loose != 0 && phase(cur) == HELD).then(|| swapped(prog, arrs, rel, loose, epoch_of(cur))).filter(|b| !b[0].is_empty());
            let only_back = std::cell::Cell::new(false);
            let mut each = |row: &[Val]| {
                if let Some(back) = back.as_ref().filter(|_| only_back.get()) {
                    let mut whole = [0; 64];
                    perm.iter().zip(row).for_each(|(&c, v)| whole[c] = *v);
                    if !back[0].contains(&fid(rel, &whole[..row.len()])) {
                        return;
                    }
                }
                cx.stats.reads += 1;
                if let Some(c) = cx.stats.by_plan.get_mut(p) {
                    *c += 1;
                    if let Some(r) = cx.stats.by_read.get_mut(rel) {
                        *r += 1;
                    }
                }
                nr += 1;
                if open && row.contains(&any()) {
                    return;
                }
                for (i, m) in acts.iter().enumerate() {
                    if !matches_known(m, row[n + i], slots) {
                        return;
                    }
                }
                cx.prem[*at] = if loose != 0 && going(cur) { Prem::None } else { Prem::Row(row.as_ptr(), st as u32, rel as u32) };
                if cx.sought.is_some() {
                    cx.places[*at] = crate::mesh::store::LIES.take();
                }
                exec(prog, arrs, cx, p, k + 1, slots, cur);
            };
            match sk {
                Some((pv, pu, t)) if pv == n => a.seek(ki, &kb[..n], ver, vc, (pv, pu, t), &mut each),
                _ => a.look(ki, &kb[..n], ver, vc, &mut each),
            }
            if back.is_some() {
                only_back.set(true);
                a.look(ki, &kb[..n], Ver::Before, vc, &mut each);
            }
            // (a trace counts a look that found nothing as a row read: it costs as much, and no other number shows it)
            if nr == 0 && trace() {
                cx.stats.by_plan[p] += 1;
            }
            cx.note_read(p, k, nr, &kb[..n]);
        }
        Step::Tree { tree, args, known, acts, neg, at } => {
            let ix = prog.tree(*tree, arrs);
            let before = matches!(view(cur).0, Ver::Before).then_some(epoch_of(cur));
            let up = known[0].then(|| build(&args[0], slots));
            let down = known[1].then(|| build(&args[1], slots));
            if *neg {
                let mut any = false;
                ix.each(up, down, before, |_, _| any = true);
                if !any {
                    // a pair an unknown edge could make: undecided
                    let met: Vec<_> = tree_unknowns(prog, arrs, cx, *tree, ix).into_iter().filter(|&((pv, dv), _)| (pv == unk() || up.is_none_or(|u| u == pv)) && (dv == unk() || down.is_none_or(|d| d == dv))).collect();
                    let maybe = !met.is_empty() as u32;
                    let at = (cx.uread.len(), cx.usrc.len());
                    for (pair, edges) in &met {
                        pair_read(prog, cx, *tree, *pair, edges);
                    }
                    cx.unk += maybe;
                    cx.wd += maybe;
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                    cx.uread.truncate(at.0);
                    cx.usrc.truncate(at.1);
                    cx.unk -= maybe;
                    cx.wd -= maybe;
                }
                return;
            }
            let mut nr = 0u64;
            ix.each(up, down, before, |pv, dv| {
                cx.stats.reads += 1;
                if let Some(c) = cx.stats.by_plan.get_mut(p) {
                    *c += 1;
                    if let Some(r) = cx.stats.by_read.get_mut(prog.trees[*tree].rel) {
                        *r += 1;
                    }
                }
                nr += 1;
                if matches(&acts[0], pv, slots) && matches(&acts[1], dv, slots) {
                    cx.prem[*at] = Prem::Pair(*tree as u32, pv, dv);
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                }
            });
            cx.note_read(p, k, nr, &[]);
            // an edge open below a known parent: the parent and its ancestors reach every node
            if !tree_open(prog, arrs, *tree).is_empty() {
                let opens = tree_open(prog, arrs, *tree);
                let mut s2 = slots.to_vec();
                let pairs: Vec<(Val, Val)> = match (up, down) {
                    (Some(u), Some(d)) if opens.iter().any(|o| ix.and_up(*o, None).contains(&u)) => vec![(u, d)],
                    (Some(u), None) if opens.iter().any(|o| ix.and_up(*o, None).contains(&u)) => vec![(u, any())],
                    (None, d) => opens.iter().flat_map(|o| ix.and_up(*o, None)).map(|a| (a, d.unwrap_or(any()))).collect(),
                    _ => Vec::new(),
                };
                for (pv, dv) in pairs {
                    s2.copy_from_slice(slots);
                    if matches(&acts[0], pv, &mut s2) && matches(&acts[1], dv, &mut s2) {
                        cx.prem[*at] = Prem::None;
                        exec(prog, arrs, cx, p, k + 1, &mut s2, cur);
                    }
                }
            }
            // an edge with an unknown end: every ancestor of its known parent reaches an unknown descendant, every
            // descendant of its known child an unknown ancestor
            for ((pv, dv), edges) in tree_unknowns(prog, arrs, cx, *tree, ix) {
                if up.is_some_and(|u| pv != unk() && u != pv) || down.is_some_and(|d| dv != unk() && d != dv) {
                    continue;
                }
                let mut s2 = slots.to_vec();
                if matches_unk(&acts[0], pv, &mut s2) && matches_unk(&acts[1], dv, &mut s2) {
                    cx.prem[*at] = Prem::None;
                    let at = pair_read(prog, cx, *tree, (pv, dv), &edges);
                    cx.unk += 1;
                    exec(prog, arrs, cx, p, k + 1, &mut s2, cur);
                    cx.unk -= 1;
                    cx.uread.truncate(at.0);
                    cx.usrc.truncate(at.1);
                }
            }
        }
        // an equality over values all known: passes or fails, never a fault
        Step::Test { op, l, r, .. } if cx.unk == 0 && !crate::mesh::label::ON.load(std::sync::atomic::Ordering::Relaxed) && matches!(op.as_str(), "=" | "!=") && !has_unk(l, slots) && !has_unk(r, slots) => {
            if (build(l, slots) == build(r, slots)) == (op == "=") {
                exec(prog, arrs, cx, p, k + 1, slots, cur);
            }
        }
        Step::Test { op, l, r, .. } if op == "<=thr" => {
            // a threshold that needs no member: its need is none or less, or no number at all and its cell a hole
            let (T::Func(_, key), T::Const(at)) = (l, r) else { return };
            let vals: Vec<Val> = key.iter().map(|t| build(t, slots)).collect();
            match val::as_int(*vals.last().unwrap()) {
                Some(n) if n <= 0 => exec(prog, arrs, cx, p, k + 1, slots, cur),
                Some(_) => {}
                None => {
                    let d = val::dict();
                    let list = d.list(&vals);
                    let cell = d.func(d.atom("$cell"), &[prog.rules[plan.rule].rid, *at, val::int(tick()), list]);
                    cx.hole_fact(prog, cell, "agg_type_error", cur);
                }
            }
        }
        Step::Test { op, l, r, .. } => {
            // a builtin reading an unknown passes, unknown
            if has_unk(l, slots) || has_unk(r, slots) || cx.unk > 0 && (reads_unk(l, slots) || reads_unk(r, slots)) {
                // a test binds nothing: what is read after it is read as it is, under the unknown; the rule's
                // support is withdrawn
                let wd = (cx.fault.is_none() && cx.np > 0) as u32;
                cx.unk += 1;
                cx.wd += wd;
                cx.unsure += 1;
                exec(prog, arrs, cx, p, k + 1, slots, cur);
                cx.unsure -= 1;
                cx.unk -= 1;
                cx.wd -= wd;
            } else if test(op, l, r, slots) {
                exec(prog, arrs, cx, p, k + 1, slots, cur);
            } else if op == "is" {
                // a value that is not the one asked is no fault; one that cannot be computed is
                match iv_value(r, slots) {
                    Some(Ok(_)) => {}
                    Some(Err(why)) => hole(prog, arrs, cx, p, k, slots, cur, why),
                    None if is_value(r, slots).is_none() => hole(prog, arrs, cx, p, k, slots, cur, fault(r, slots)),
                    None => {}
                }
            } else if op == "in" && member(build(l, slots), build(r, slots)).is_none()
                || op == "subset" && crate::mesh::join::below(build(l, slots), build(r, slots)).is_none()
            {
                hole(prog, arrs, cx, p, k, slots, cur, "set_type_error");
            } else if !matches!(op.as_str(), "=" | "!=" | "in" | "subset") && (int_of(l, slots).is_none() || int_of(r, slots).is_none()) {
                let why = fault(if int_of(l, slots).is_none() { l } else { r }, slots);
                hole(prog, arrs, cx, p, k, slots, cur, why);
            }
        }
        Step::Let { op, l, e, at } => {
            // what the body binds after a fault, in the order it is written, the fault left unknown
            if cx.fault.is_some() && *at > cx.fault_at && matches!(l, M::Bind(_) | M::Pat(..)) {
                if let M::Bind(v) = l {
                    if crate::mesh::label::is_label(slots[*v as usize]) {
                        cx.unk += 1;
                        exec(prog, arrs, cx, p, k + 1, slots, cur);
                        cx.unk -= 1;
                        return;
                    }
                }
                let mut s2 = slots.to_vec();
                if matches_unk(l, unk(), &mut s2) {
                    slots.copy_from_slice(&s2);
                    cx.unk += 1;
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                    cx.unk -= 1;
                }
                return;
            }
            if has_unk(e, slots) || cx.unk > 0 && reads_unk(e, slots) {
                // a number met with what is no number faults, whatever the unknown beside it
                if op == "is" && typed_unk(e, slots) {
                    return hole(prog, arrs, cx, p, k, slots, cur, "arith_type_error");
                }
                let mut s2 = slots.to_vec();
                if matches_unk(l, unk(), &mut s2) {
                    slots.copy_from_slice(&s2);
                    cx.unk += 1;
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                    cx.unk -= 1;
                }
                return;
            }
            if op == "in" {
                // each element of the set, bound in turn; an interval without an end has more than any rule reads
                let s = build(e, slots);
                if crate::mesh::join::interval(s).is_some_and(|(lo, hi)| lo == i128::MIN || hi == i128::MAX) {
                    return hole(prog, arrs, cx, p, k, slots, cur, "unbounded_members");
                }
                let Some(xs) = elements(s) else { return hole(prog, arrs, cx, p, k, slots, cur, "set_type_error") };
                for x in xs {
                    if matches(l, x, slots) {
                        exec(prog, arrs, cx, p, k + 1, slots, cur);
                    }
                }
                return;
            }
            if let Some(r) = iv_value(e, slots) {
                match r {
                    Ok(Some(v)) => {
                        if matches(l, v, slots) {
                            exec(prog, arrs, cx, p, k + 1, slots, cur);
                        }
                    }
                    Ok(None) => {}
                    Err(why) => hole(prog, arrs, cx, p, k, slots, cur, why),
                }
                return;
            }
            let v = if op == "is" { is_value(e, slots) } else { Some(build(e, slots)) };
            match v {
                Some(v) => {
                    if matches(l, v, slots) {
                        exec(prog, arrs, cx, p, k + 1, slots, cur);
                    }
                }
                // a builtin's error holes the rule: its conclusion under this solution is unknown
                None => hole(prog, arrs, cx, p, k, slots, cur, fault(e, slots)),
            }
        }
        Step::Agg { arr, key, result, empty, at, agg } => {
            // past an unknown an aggregate is not asked: its value is unknown, as the current engine carries it
            if cx.unk > 0 {
                if matches_unk(result, unk(), slots) {
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                }
                return;
            }
            let mut kb = [0u64; 32];
            let n = key.len();
            for (i, t) in key.iter().enumerate() {
                kb[i] = build(t, slots);
                // (a key not known whole is looked for among all)
                if cx.unk > 0 && val::is_func(kb[i]) && !crate::mesh::label::is_label(kb[i]) && unk_in(kb[i]) {
                    kb[i] = unk();
                }
            }
            let (st, ki) = (prog.arrs[*arr].store, prog.arrs[*arr].ki);
            let o = cx.reader(owner_key(prog, st, &kb[..n], cx.peers), &kb[..n], st);
            if !cx.local(o) {
                probe(prog, cx, p, k, slots, o);
                return;
            }
            let mut found = None;
            let (ver, vc) = view(cur);
            // (the row outlives the look)
            let mut lies = [0u64; 64];
            arrs[o][st].look(ki, &kb[..n], ver, vc, |row| {
                cx.places[*at] = crate::mesh::store::LIES.take();
                lies[..row.len()].copy_from_slice(row);
                found = Some(row[n]);
            });
            cx.prem[*at] = match found {
                Some(_) => Prem::Row(lies.as_ptr(), st as u32, prog.arrs[*arr].rel as u32),
                None => Prem::None,
            };
            // a group a hole left without a value: what reads it is unknown
            let rel = prog.arrs[*arr].rel;
            let us = &arrs[owner_key(prog, ustore(prog, rel), &[], cx.peers).min(arrs.len() - 1)][ustore(prog, rel)];
            let perm = &prog.stores[st].perm;
            let mut holed = false;
            let mut open = false;
            let mut np = 0;
            let mut member: Option<Vec<Val>> = None;
            us.look(0, &[], Ver::All, 0, |row| {
                let own = (0..n).all(|i| row[perm[i]] == kb[i]);
                // a member of no known group leaves a group unknown only where the fold gave it no value
                if holed && !(open && own) || !own && (found.is_some() || !(0..n).all(|i| row[perm[i]] == kb[i] || crate::mesh::label::wild(row[perm[i]]) && crate::mesh::label::admits(row[perm[i]], kb[i]))) {
                    return;
                }
                // a member both unknown and known is known
                if prog.aggs[*agg].exact && !row.contains(&unk()) {
                    let srow: Vec<Val> = perm.iter().map(|&c| row[c]).collect();
                    let mut known = false;
                    arrs[o][st].look(ki, &kb[..n], Ver::All, 0, |r| known |= r == &srow[..]);
                    if known {
                        return;
                    }
                }
                np = !plain(prog, rel, row, cur) as u32;
                holed = true;
                open = !own;
                member = Some(row.to_vec());
            });
            let ag = &prog.aggs[*agg];
            if let (None, false, Some(pt)) = (found, holed, &ag.pct) {
                // a percent outside 0..=100 holes the group even where no member is
                if !val::as_int(build(pt, slots)).is_some_and(|x| (0..=100).contains(&x)) {
                    holed = true;
                    if let Some(c) = &ag.cell {
                        cx.hole_fact(prog, cell_term(c, &cell_by(ag.share.as_ref(), &kb[..n], perm, slots)), "agg_type_error", cur);
                    }
                }
            }
            if let Some((t, _)) = &ag.share {
                let p = val::as_int(build(t, slots));
                if found.is_some() && (ag.op == "quantile" && !p.is_some_and(|x| brk!("quantile_domain" => true; (0..=100).contains(&x))) || p.is_none()) {
                    // a percent outside 0..=100, or a subject no number: the cell is holed
                    found = None;
                    holed = true;
                    if let Some(c) = &ag.cell {
                        cx.hole_fact(prog, cell_term(c, &cell_by(ag.share.as_ref(), &kb[..n], perm, slots)), "agg_type_error", cur);
                    }
                } else {
                    found = found.and_then(|g| shared_value(&ag.op, g, p?)).map(val::int);
                }
            }
            // (one a fact looked for reads is asked by nothing yet: the rule that finds it so asks it)
            if prog.asked_cells && cx.hunt.is_none() {
                cx.asked.insert((*agg, cell_by(ag.share.as_ref(), &kb[..n], perm, slots), holed));
            }
            if let Some(v) = found.or(if holed { None } else { *empty }) {
                if matches(result, v, slots) {
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                }
            }
            if holed && !says_unknown(cur) {
                return;
            }
            if holed && matches_unk(result, unk(), slots) {
                // what reads a holed group rests on its cell
                let src = match (&ag.cell, prog.edges_on) {
                    (Some(c), true) => {
                        Some(cell_term(c, &cell_by(ag.share.as_ref(), &kb[..n], perm, slots)))
                    }
                    _ => None,
                };
                if let Some(c) = &ag.cell {
                    let cell = cell_term(c, &cell_by(ag.share.as_ref(), &kb[..n], perm, slots));
                    // a shared group's holes wait under the group for each cell that asks it
                    let at = if ag.share.is_some() { group_key(*agg, &cell_by(None, &kb[..n], perm, slots)) } else { cell };
                    asked_cell(prog, cx, ag, cell, at, cur);
                    if let (true, false, Some(r)) = (open, ag.share.is_some(), &member) {
                        cx.hole_fact(prog, cell, "support_withdrawn", cur);
                        if prog.edges_on {
                            prog.edges.lock().unwrap().push((cell, crate::mesh::shrug::node(prog, rel, r)));
                        }
                    }
                }
                cx.usrc.extend(src);
                let ud = cx.uread.len();
                cx.uread.extend(member.map(|r| (rel, r)));
                cx.unk += 1;
                cx.wd += np;
                cx.np += np;
                exec(prog, arrs, cx, p, k + 1, slots, cur);
                cx.uread.truncate(ud);
                cx.np -= np;
                cx.wd -= np;
                cx.unk -= 1;
                if src.is_some() {
                    cx.usrc.pop();
                }
            }
        }
    }
}

/// Which variables of plan `p` are bound before its step `k`.
fn bound_at(prog: &Program, p: usize, k: usize) -> Vec<bool> {
    let plan = &prog.plans[p];
    let mut bound = vec![false; prog.rules[plan.rule].nvars.max(1)];
    let mut mark = |m: &M| match m {
        M::Bind(s) => bound[*s as usize] = true,
        M::Pat(_, fresh) => fresh.iter().for_each(|f| bound[*f as usize] = true),
        _ => {}
    };
    if let Some((_, src)) = &plan.src {
        src.iter().for_each(&mut mark);
    }
    for st in &plan.steps[..k] {
        match st {
            Step::Look { acts, neg: false, .. } | Step::Tree { acts, neg: false, .. } => acts.iter().for_each(&mut mark),
            Step::Let { l, .. } => mark(l),
            Step::Agg { result, .. } => mark(result),
            _ => {}
        }
    }
    bound
}

/// Whether a change says a hole of `at` again: one of a rule, or of a group a change folds with what is unknown of it.
fn said_again(prog: &Program, at: Val) -> bool {
    let d = val::dict();
    let Some(val::Entry::Func(f, args)) = d.get(at) else { return false };
    match d.text(f).as_deref() {
        Some("$rule") => true,
        Some("$cell") => prog.aggs.iter().any(|a| a.cell.as_ref().is_some_and(|c| c.0 == args[0] && val::int(c.1) == args[1]) && prog.deep.get(a.into) == Some(&false)),
        Some("$lattice") => cell_of(prog, at).is_some_and(|(r, key)| !key.is_empty() && prog.deep.get(r) == Some(&false)),
        _ => false,
    }
}

/// The rule whose hole `at` is.
fn hole_rule(at: Val) -> Option<Val> {
    let d = val::dict();
    let Some(val::Entry::Func(f, args)) = d.get(at) else { return None };
    matches!(d.text(f).as_deref(), Some("$rule" | "$cell")).then(|| args[0])
}

/// A hole said, or gone, where what asks for it had to be settled before: a change is evaluated whole, and a whole
/// evaluation refused, for the answer would be silent.
fn unsettled(prog: &Program, at: Val, why: Val, cur: u64) {
    if prog.hole_ring.is_empty() || brk!("hole_ring_unrefused" => true; false) {
        return;
    }
    let Some(rid) = hole_rule(at) else { return };
    use crate::mesh::shrug::fits;
    let Some((_, says)) = prog.hole_ring.get(&rid).into_iter().flatten().find(|(a, _)| fits(&a[0], at) && fits(&a[1], why)) else { return };
    if epoch_of(cur) > 0 {
        crate::mesh::declined("a rule asks for a hole that waits for it");
    }
    crate::mesh::quit(2, format!("refused: {says}"));
}

/// The lattice cell of this tick that `at` names, by its relation and its key: no key where every cell of it is meant.
pub fn cell_of(prog: &Program, at: Val) -> Option<(usize, Vec<Val>)> {
    let d = val::dict();
    let Some(val::Entry::Func(f, a)) = d.get(at) else { return None };
    if d.text(f).as_deref() != Some("$lattice") {
        return None;
    }
    let n = d.text(*a.first()?)?;
    if a.len() == 1 {
        return Some((prog.rels.iter().position(|r| r.lat.is_some() && r.name.split('[').next() == Some(n.as_str()))?, Vec::new()));
    }
    if a.len() != 4 || val::as_int(a[2]) != Some(tick()) {
        return None;
    }
    let name = format!("{n}[{}]", d.text(a[1])?);
    let mut key = Vec::new();
    let mut l = a[3];
    while let Some(val::Entry::Func(c, xs)) = d.get(l) {
        if xs.len() != 2 || d.text(c).as_deref() != Some("$cons") {
            break;
        }
        key.push(xs[0]);
        l = xs[1];
    }
    Some((prog.rels.iter().position(|r| r.name == name && r.lat.is_some() && r.own.unwrap_or(r.arity - 1) == key.len())?, key))
}

/// A hole of an aggregate's cell, said when its rule asks the cell: at once for the first of its rule's body.
fn cell_hole(prog: &Program, cx: &mut Cx, ag: &AggDef, cell: Val, why: &str, cur: u64) {
    if !ag.waits() {
        cx.hole_fact(prog, cell, why, cur);
    } else if prog.hole.is_some() {
        let mut m = prog.cell_holes.lock().unwrap();
        let v = m.entry(cell).or_default();
        if !v.iter().any(|w| w == why) {
            v.push(why.to_string());
        }
    }
}

/// The holes that waited under `at` for `cell` to be asked.
fn asked_cell(prog: &Program, cx: &mut Cx, ag: &AggDef, cell: Val, at: Val, cur: u64) {
    let whys = prog.cell_holes.lock().unwrap().get(&at).cloned().unwrap_or_default();
    for why in whys {
        cx.hole_fact(prog, cell, &why, cur);
        // (what a member could not compute the rule could not)
        if let (true, None, false, Some("fault"), Some(c)) = (ag.waits(), &ag.share, why.starts_with("agg_"), crate::shrug::reason_of(&why), &ag.cell) {
            cx.hole_fact(prog, val::dict().func(val::dict().atom("$rule"), &[c.0]), &why, cur);
        }
    }
}

/// `$cell(Id, At, 0, Key)`: an aggregate's group as a hole names it.
/// `$lattice(Rel, Book, Tick, Key)`: a lattice's cell, as a hole names it.
/// Every cell of a lattice, as a hole names it.
pub fn lattice_whole(rel: &str) -> Val {
    let d = val::dict();
    d.func(d.atom("$lattice"), &[d.atom(rel.split('[').next().unwrap_or(rel))])
}

pub fn lattice_term(rel: &str, key: &[Val]) -> Val {
    let d = val::dict();
    let (name, book) = val::book_of(rel);
    let list = d.list(key);
    d.func(d.atom("$lattice"), &[d.atom(name), d.atom(book), val::int(tick()), list])
}

pub fn cell_term((rid, at, key): &(Val, i64, Vec<usize>), row: &[Val]) -> Val {
    let d = val::dict();
    let list = key.iter().rev().fold(d.atom("$nil"), |l, &i| d.func(d.atom("$cons"), &[row[i], l]));
    d.func(d.atom("$cell"), &[*rid, val::int(*at), val::int(tick()), list])
}

/// A builtin of step `k` could not compute: the head under the solution so far is unknown, what is not bound yet
/// the unknown value.
fn hole(prog: &Program, arrs: &[&Vec<Arrangement>], cx: &mut Cx, p: usize, k: usize, slots: &[Val], cur: u64, why: &'static str) {
    // (read backwards a rule computes before its other premises hold, what its own order never does)
    if cx.hunt.is_some() {
        return;
    }
    // a call with a place open gives a builtin nothing to compute: what is asked with a value computes, or faults, there
    if let Step::Let { e: x, .. } | Step::Test { r: x, .. } = &prog.plans[p].steps[k] {
        let mut vs = Vec::new();
        x.vars(&mut vs);
        if let Step::Test { l, .. } = &prog.plans[p].steps[k] {
            l.vars(&mut vs);
        }
        if vs.iter().any(|v| slots[*v as usize] == any()) && brk!("open_call_faults" => false; true) {
            return;
        }
    }
    // what the step would have bound is unknown; the rest of the body still has to hold and binds as it reads, and
    // what it concludes is unknown, the hole said there
    let (before, after) = (bound_at(prog, p, k), bound_at(prog, p, k + 1));
    let mut s2 = slots.to_vec();
    for i in 0..before.len() {
        if after[i] && !before[i] {
            s2[i] = unk();
        }
    }
    // met past a fact not known it is no fault: whether it is met at all is what is not known, and that is the reason
    if past_unknown(prog, cx, p, k) {
        cx.unk += 1;
        exec(prog, arrs, cx, p, k + 1, &mut s2, cur);
        cx.unk -= 1;
        return;
    }
    // a change says every fault anew once what is known is settled: here only that the rule met one
    if cx.unk == 0 && phase(cur) >= ADD {
        if let Some(at) = prog.faulted_at.get(prog.plans[p].rule) {
            at.fetch_max(epoch_of(cur) + says_unknown(cur) as u64, std::sync::atomic::Ordering::Relaxed);
        }
    }
    if !says_unknown(cur) {
        return;
    }
    label_fault(prog, p, k, &before, slots, &mut s2, why);
    let head = &prog.rules[prog.plans[p].rule].head;
    let whole = prog.rels[head.rel].own.filter(|_| prog.rels[head.rel].lat.is_some()).is_some_and(|own| {
        // (what the body names before the fault binds it, though the plan joins it later)
        let mut named = Vec::new();
        for b in prog.rules[prog.plans[p].rule].body.iter().take(step_at(&prog.plans[p].steps[k])).filter(|_| brk!("key_bound_late" => false; true)) {
            match b {
                B::Pos(a) => a.args.iter().for_each(|t| t.vars(&mut named)),
                B::Op(_, l, _) => l.vars(&mut named),
                B::Agg(_, args) => args.iter().for_each(|t| t.vars(&mut named)),
                B::Neg(_) => {}
            }
        }
        head.args[..own].iter().any(|a| {
            let mut vs = Vec::new();
            a.vars(&mut vs);
            vs.iter().any(|v| !before[*v as usize] && !named.contains(v))
        })
    });
    let was_whole = std::mem::replace(&mut cx.fault_whole, whole);
    let was = cx.fault.replace(why);
    let at = step_at(&prog.plans[p].steps[k]);
    let was_at = std::mem::replace(&mut cx.fault_at, at);
    cx.unk += 1;
    exec(prog, arrs, cx, p, k + 1, &mut s2, cur);
    cx.unk -= 1;
    cx.fault = was;
    cx.fault_at = was_at;
    cx.fault_whole = was_whole;
}

/// Whether step `k` is read past a fact not known: one the body names before it. What a recursion through a lattice
/// read before it closed, and an atom the alternating fixpoint left undefined, are read by a firing that ran on the way,
/// and what it met stands.
fn past_unknown(prog: &Program, cx: &Cx, p: usize, k: usize) -> bool {
    if cx.unk == 0 || cx.fault.is_some() {
        return false;
    }
    let (rule, at) = (&prog.rules[prog.plans[p].rule], step_at(&prog.plans[p].steps[k]));
    let layer = prog.rels[rule.head.rel].stratum;
    rule.body.iter().take(at).any(|b| matches!(b, B::Pos(a) | B::Neg(a) if cx.uread.iter().any(|(r, _)| *r == a.rel)))
        && (prog.undefined.is_empty() || !cx.uread.iter().any(|(r, row)| crate::mesh::shrug::undecided(prog, crate::mesh::shrug::node(prog, *r, row))))
        && !(cx.uread.iter().any(|(r, _)| prog.rels[*r].stratum == layer) && prog.rels.iter().any(|r| r.lat.is_some() && r.stratum == layer))
}

fn step_at(s: &Step) -> usize {
    match s {
        Step::Test { at, .. } | Step::Let { at, .. } | Step::Look { at, .. } | Step::Agg { at, .. } | Step::Tree { at, .. } => *at,
    }
}

/// A FAULT LEAVES A HEAD VARIABLE UNKNOWN, AND NAMES IT (docs/aggregates.md, "Labeled unknowns, as built"): each
/// head variable not bound before the faulting step `k` is bound to a labeled unknown, the label the head with the
/// unknown value where not known, the position and the firing. The tuple is sure when the fault is an overflow in
/// the last thing the body asks, and the firing then names what the rule's variables were.
fn label_fault(prog: &Program, p: usize, k: usize, before: &[bool], slots: &[Val], s2: &mut [Val], why: &str) {
    let plan = &prog.plans[p];
    let rule = &prog.rules[plan.rule];
    // a lattice decides its own cells' faults
    if prog.rels[rule.head.rel].lat.is_some() {
        return;
    }
    let open: Vec<usize> = rule.head.args.iter().enumerate().filter_map(|(i, a)| matches!(a, T::Var(v) if !before[*v as usize]).then_some(i)).collect();
    if open.is_empty() {
        return;
    }
    let bound = |t: &T| {
        let mut vs = Vec::new();
        t.vars(&mut vs);
        vs.iter().all(|v| before[*v as usize])
    };
    let args: Vec<Val> = rule.head.args.iter().map(|a| if bound(a) { build(a, slots) } else { unk() }).collect();
    let last = matches!(&plan.steps[k], Step::Let { op, .. } | Step::Test { op, .. } if op == "is") && k + 1 == plan.steps.len();
    let sure = why == "arith_overflow" && last;
    let binds = sure.then(|| (0..before.len()).filter(|&i| before[i] && rule.names.get(i).is_some_and(|n| n.starts_with(|c: char| c.is_ascii_uppercase()))).map(|i| (rule.names[i].clone(), slots[i])).collect());
    let name = prog.rels[rule.head.rel].name.split('[').next().unwrap_or_default().trim_end_matches("@next");
    for pos in open {
        if let T::Var(v) = &rule.head.args[pos] {
            s2[*v as usize] = crate::mesh::label::born(name, &args, pos, rule.rid, binds.clone(), sure);
        }
    }
}

/// The reads of a premise past the plain one: a negation, an open relation, an unknown or labeled key, the unknowns
/// stored of its relation. True when the plain read is not to follow.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn look_side(prog: &Program, arrs: &[&Vec<Arrangement>], cx: &mut Cx, p: usize, k: usize, slots: &mut [Val], cur: u64, look: (&[T], &[M], Ver, bool, usize), kb: &[Val; 32], st: usize, ki: usize, a: &Arrangement, rel: usize) -> bool {
    let rel = rel as u32;
    let (key, acts, ver, neg, at) = look;
    let ver = if phase(cur) == UNK { Ver::All } else { ver };
    let n = key.len();
    let neg = &neg;
    let at = &at;
    let us = &arrs[owner_key(prog, ustore(prog, rel as usize), &[], cx.peers).min(arrs.len() - 1)][ustore(prog, rel as usize)];
    let perm = &prog.stores[st].perm;
    // an open relation's row with an open key column is where any key may be: read by every key it could be
    let open = prog.rels[rel as usize].open;
    let open_key = |row: &[Val]| row.contains(&any()) && (0..n).all(|i| row[i] == any() || row[i] == kb[i]);
    if *neg {
        let (vv, vc) = view(cur);
        let mut held = false;
        if open {
            for shard in arrs.iter() {
                shard[st].look(0, &[], Ver::All, 0, |row| held |= open_key(row));
            }
        }
        if !held && !acts.is_empty() {
            // the rows of the key, each matched where a column is partly bound
            let mut buf = [0u64; 64];
            let s2 = &mut buf[..slots.len()];
            a.look(ki, &kb[..n], vv, vc, |row| {
                if !held {
                    s2.copy_from_slice(slots);
                    held = acts.iter().enumerate().all(|(i, m)| matches(m, row[n + i], s2));
                }
            });
        }
        if !held && (!acts.is_empty() || !a.any_at(ki, &kb[..n], vv, vc)) {
            // a negation that an unknown could match is undecided: what it gives is unknown
            let mut maybe = false;
            let mut from = Vec::new();
            // (each is a way to what the rule concludes; past a few they are told by those)
            let mut read: Vec<(usize, Vec<Val>)> = Vec::new();
            us.look(0, &[], vv, vc, |row| {
                if (0..n).all(|i| meets(row[perm[i]], kb[i])) {
                    maybe = true;
                    if read.len() < 64 {
                        read.push((rel as usize, row.to_vec()));
                    }
                    if prog.edges_on {
                        from.push(crate::mesh::shrug::node(prog, rel as usize, row));
                    }
                }
            });
            if brk!("plain_neg_decides" => true; false) {
                maybe = false;
            }
            if maybe && !says_unknown(cur) {
                return true;
            }
            let depth = cx.usrc.len();
            cx.usrc.extend(from);
            let ud = cx.uread.len();
            cx.uread.extend(read);
            cx.unk += maybe as u32;
            cx.wd += maybe as u32;
            cx.unsure += maybe as u32;
            exec(prog, arrs, cx, p, k + 1, slots, cur);
            cx.uread.truncate(ud);
            cx.usrc.truncate(depth);
            cx.unsure -= maybe as u32;
            cx.unk -= maybe as u32;
            cx.wd -= maybe as u32;
        }
        return true;
    }
    if says_unknown(cur) && !us.batches().is_empty() && brk!("plain_tuple_unspread" => false; true) {
        us.look(0, &[], ver, cur, |row| {
            if !(0..n).all(|i| meets(row[perm[i]], kb[i])) {
                return;
            }
            for (i, m) in acts.iter().enumerate() {
                if !matches_unk(m, row[perm[n + i]], slots) {
                    return;
                }
            }
            if known_in(prog, arrs, cx.peers, rel as usize, row) {
                return;
            }
            cx.prem[*at] = Prem::None;
            cx.unk += 1;
            // a fold's value read unknown withdraws the support, as an undecided negation does
            let folded = withdraws(prog, rel as usize, row, cur);
            let np = !plain(prog, rel as usize, row, cur) as u32;
            cx.wd += folded;
            cx.wdp += folded;
            cx.np += np;
            cx.pp += 1 - np.max(folded);
            if prog.edges_on {
                cx.usrc.push(crate::mesh::shrug::node(prog, rel as usize, row));
            }
            // a value asked met by a labeled one holds only where the label is that value
            let cond = (0..n).any(|i| row[perm[i]] != kb[i] && (crate::mesh::label::is_label(row[perm[i]]) || crate::mesh::label::is_label(kb[i])))
                || acts.iter().enumerate().any(|(i, m)| matches!(m, M::Is(c) if *c != row[perm[n + i]] && crate::mesh::label::is_label(row[perm[n + i]])));
            let (sure, labs) = row_labels(prog, rel as usize, row);
            let sure = sure && !cond;
            let depth = cx.ulabs.len();
            cx.ulabs.extend(labs);
            cx.unsure += !sure as u32;
            let lat = lat_of(prog, rel as usize).filter(|&(_, k)| k <= row.len() && !row[..k].contains(&unk()));
            if let Some((l, k)) = lat {
                cx.ulat.push((l, row[..k].to_vec()));
            }
            cx.uread.push((rel as usize, row.to_vec()));
            exec(prog, arrs, cx, p, k + 1, slots, cur);
            cx.uread.pop();
            if lat.is_some() {
                cx.ulat.pop();
            }
            if prog.edges_on {
                cx.usrc.pop();
            }
            cx.ulabs.truncate(depth);
            cx.unsure -= !sure as u32;
            cx.wd -= folded;
            cx.wdp -= folded;
            cx.np -= np;
            cx.pp -= 1 - np.max(folded);
            cx.unk -= 1;
        });
    }
    // a key an open place of the answer the plan started from binds: the instances the rows there name
    if kb[..n].contains(&any()) && !*neg {
        if let Some((orel, orow, places)) = cx.open_src.clone() {
            let at: Vec<(usize, usize)> = key.iter().enumerate().filter_map(|(i, t)| match t {
                T::Var(v) if kb[i] == any() => places.iter().find(|(w, _)| w == v).map(|&(_, j)| (i, j)),
                _ => None,
            }).collect();
            let mut inst: std::collections::BTreeSet<Vec<Val>> = Default::default();
            for shard in arrs.iter() {
                shard[st].look(0, &[], Ver::All, 0, |row| {
                    if !(0..n).all(|i| kb[i] == any() || row[i] == kb[i]) {
                        return;
                    }
                    if at.iter().all(|&(i, _)| row[i] != any()) {
                        inst.insert(at.iter().map(|&(i, _)| row[i]).collect());
                    }
                });
            }
            // a call that binds the open place asks that instance of the answer; any other premise reads
            // the answer at each value it has there
            let call = prog.rels[rel as usize].name.starts_with("$call");
            // no open place binds the key: read as any other open read
            let none = inst.is_empty() || at.is_empty();
            for vs in inst.into_iter().filter(|_| !at.is_empty()) {
                if call {
                    let mut it = orow.clone();
                    for (&(_, j), v) in at.iter().zip(&vs) {
                        it[j] = *v;
                    }
                    cx.emit(prog, orel, &it, cur, &[AXIOM]);
                } else {
                    for (&(i, _), v) in at.iter().zip(&vs) {
                        if let T::Var(w) = &key[i] {
                            slots[*w as usize] = *v;
                        }
                    }
                    exec(prog, arrs, cx, p, k, slots, cur);
                    for &(i, _) in &at {
                        if let T::Var(w) = &key[i] {
                            slots[*w as usize] = any();
                        }
                    }
                }
            }
            if !none {
                return true;
            }
        }
    }
    // a key a labeled unknown binds reads every row it could be, in the completions where it is that row's; a label
    // a known row holds is a value told, as `shrug` tells it, and is read as itself
    if !*neg && cx.unk > 0 && !kb[..n].contains(&unk()) && kb[..n].iter().any(|v| crate::mesh::label::is_label(*v)) {
        for shard in arrs.iter() {
            shard[st].look(0, &[], ver, cur, |row| {
                if !(0..n).all(|i| row[i] == kb[i] || crate::mesh::label::is_label(kb[i]) && crate::mesh::label::admits(kb[i], row[i])) {
                    return;
                }
                let mut s2 = slots.to_vec();
                for (i, m) in acts.iter().enumerate() {
                    if !matches_unk(m, row[n + i], &mut s2) {
                        return;
                    }
                }
                cx.prem[*at] = Prem::None;
                cx.unk += 1;
                cx.unsure += 1;
                exec(prog, arrs, cx, p, k + 1, &mut s2, cur);
                cx.unsure -= 1;
                cx.unk -= 1;
            });
        }
    }
    // a key an unknown binds reads every row it could be: each what it gives, unknown (an open place of an unknown
    // row is unknown too)
    let unknown = |v: Val| v == unk() || v == any() && cx.unk > 0;
    if kb[..n].iter().any(|v| unknown(*v)) {
        let kn: Vec<bool> = kb[..n].iter().map(|v| unknown(*v)).collect();
        for shard in arrs.iter() {
            shard[st].look(0, &[], ver, cur, |row| {
                // (a label beside it, as where it stands alone, is no more than what it could be)
                let labeled = |i: usize| cx.unk > 0 && row[i] != kb[i] && crate::mesh::label::is_label(kb[i]);
                if !(0..n).all(|i| if kn[i] { kb[i] == any() || meets(build(&key[i], slots), row[i]) } else { row[i] == kb[i] || labeled(i) && brk!("label_beside_unknown_unread" => false; crate::mesh::label::admits(kb[i], row[i])) }) {
                    return;
                }
                let cond = (0..n).any(|i| !kn[i] && labeled(i)) as u32;
                let mut s2 = [0u64; 64];
                let s2 = &mut s2[..slots.len()];
                s2.copy_from_slice(slots);
                // the unknown is, here, the value of the row it reads
                for (i, t) in key.iter().enumerate() {
                    if let (T::Var(v), true) = (t, kn[i]) {
                        s2[*v as usize] = row[i];
                    }
                }
                for (i, m) in acts.iter().enumerate() {
                    if !matches_unk(m, row[n + i], s2) {
                        return;
                    }
                }
                cx.prem[*at] = Prem::None;
                cx.unk += 1;
                cx.unsure += cond;
                exec(prog, arrs, cx, p, k + 1, s2, cur);
                cx.unsure -= cond;
                cx.unk -= 1;
            });
        }
        return true;
    }
    if open {
        for shard in arrs.iter() {
            let mut inst: Vec<Vec<Val>> = Vec::new();
            shard[st].look(0, &[], ver, cur, |row| {
                if !open_key(row) {
                    return;
                }
                for (i, m) in acts.iter().enumerate() {
                    if !matches(m, row[n + i], slots) {
                        return;
                    }
                }
                // the instance this read takes of the open answer is a fact of its own
                let mut it = vec![0; row.len()];
                for (j, &c) in perm.iter().enumerate() {
                    it[c] = if row[j] != any() {
                        row[j]
                    } else if j < n {
                        kb[j]
                    } else {
                        match &acts[j - n] {
                            M::Eq(s) => slots[*s as usize],
                            M::Is(c) => *c,
                            _ => any(),
                        }
                    };
                }
                if it.contains(&any()) {
                    cx.prem[*at] = Prem::Row(row.as_ptr(), st as u32, rel);
                    exec(prog, arrs, cx, p, k + 1, slots, cur);
                } else {
                    inst.push(it);
                }
            });
            for it in inst {
                cx.emit(prog, rel as usize, &it, cur, &[AXIOM]);
            }
        }
    }
    false
}

/// What a change leaves unknown of `rel` (or a hole it says) where the next change could not say it again: the world is
/// evaluated anew.
/// Plan `p` run from every row this worker holds of what it starts from, as the change leaves it or (`before`) found it.
fn run_whole(prog: &Program, arrs: &[&Vec<Arrangement>], cx: &mut Cx, p: usize, slots: &mut [u64], t: u64, before: bool) {
    let plan = &prog.plans[p];
    let Some((rel, src)) = &plan.src else {
        if cx.me == 0 {
            exec(prog, arrs, cx, p, 0, slots, t);
        }
        return;
    };
    let to = if before { cx.epoch_n[*rel] } else { cx.sets[*rel].n };
    let gone: Vec<usize> = cx.gone_rows.iter().filter(|g| before && g.0 as usize == *rel).map(|g| g.1 as usize).collect();
    let mut row = Vec::new();
    for i in (0..to).filter(|&i| !cx.sets[*rel].superseded(i)).collect::<Vec<_>>().into_iter().chain(gone) {
        row.clear();
        row.extend_from_slice(at_row(&cx.sets[*rel], i));
        if bind(src, &row, slots) {
            cx.prem[plan.src_at] = Prem::Row(row.as_ptr(), u32::MAX, *rel as u32);
            exec(prog, arrs, cx, p, 0, slots, t);
        }
    }
}

#[cold]
fn again_or_not(prog: &Program, rel: Option<usize>, cur: u64) {
    if rel.is_some_and(|r| prog.deep.get(r) == Some(&true)) || prog.deep_met.load(std::sync::atomic::Ordering::Relaxed) || !says_unknown(cur) {
        crate::mesh::declined(crate::mesh::delta::why_deep(prog));
    }
}

/// A conclusion reached through an unknown: kept apart with what it rests on.
#[cold]
#[inline(never)]
fn conclude_unknown(prog: &Program, cx: &mut Cx, p: usize, cur: u64, row: &mut [Val; 32], n: usize) {
    let plan = &prog.plans[p];
    let rule = &prog.rules[plan.rule];
    // a lattice's cell whose key is not known may be any: every cell is
    if let (Some(_), Some(k)) = (&prog.rels[rule.head.rel].lat, prog.rels[rule.head.rel].own) {
        // an overflow over a value since improved on is no fault: the firing fails
        if cx.fault == Some("arith_overflow") && !cx.fault_whole && !prog.moot.is_empty() && prog.moot.contains(&(rule.head.rel, row[..k].to_vec())) {
            return;
        }
        if cx.fault_whole && cx.fault.is_some() || row[..k].iter().any(|&v| v == unk() || crate::mesh::label::wild(v)) {
            row[..n].fill(unk());
        }
    }
    // a group read as a row, not by the premise that asks it, is asked by what concludes from it
    if prog.agg_heads.contains(&rule.head.rel) {
        let asked: Vec<(&AggDef, Val)> = cx.uread.iter().flat_map(|(rel, row)| {
            prog.aggs.iter().filter(move |a| a.waits() && a.share.is_none() && a.into == *rel).filter_map(move |a| a.cell.as_ref().filter(|c| c.0 == rule.rid).map(|c| (a, cell_term(c, row))))
        }).collect();
        for (ag, cell) in asked {
            asked_cell(prog, cx, ag, cell, cell, cur);
        }
    }
    if cx.fault.is_some() && crate::mesh::label::ON.load(std::sync::atomic::Ordering::Relaxed) {
        crate::mesh::label::named(prog.rels[rule.head.rel].name.split('[').next().unwrap_or_default().trim_end_matches("@next"), &mut row[..n]);
    }
    if cx.unk > 0 && crate::mesh::label::ON.load(std::sync::atomic::Ordering::Relaxed) {
        // a conclusion through an undecided step may not exist; what labels it rests on is kept with it
        if cx.unsure > 0 {
            for v in row[..n].iter_mut() {
                *v = crate::mesh::label::desure(*v);
            }
        }
        let mut labs = crate::mesh::label::unks_in(&row[..n]);
        labs.extend(cx.ulabs.iter().copied());
        if !labs.is_empty() {
            labs.sort_unstable();
            labs.dedup();
            let sure = cx.unsure == 0 && (crate::mesh::label::unks_in(&row[..n]).is_empty() || crate::mesh::label::sure_row(&row[..n]));
            prog.row_labels.lock().unwrap().insert(fid(rule.head.rel, &row[..n]), (labs, sure));
        }
    }
    if prog.narrowing && cx.fault.is_some() {
        cx.faulted.insert(rule.head.rel);
    }
    if prog.rels[rule.head.rel].name.contains("@next[") {
        cx.next_holes.push((rule.head.rel, row[..n].to_vec()));
    }
    if trace() && std::env::var("MESH_UNK").is_ok() && prog.rels[rule.head.rel].name.starts_with(&std::env::var("MESH_UNK").unwrap()) {
        eprintln!("  unknown by {} unk {} wd {} np {} fault {:?} plan {p}", rule.text, cx.unk, cx.wd, cx.np, cx.fault);
    }
    // a lattice's fault over a value it read withdraws that value: no plain unknown
    let read_lat = cx.fault.is_some() && prog.rels[rule.head.rel].lat.is_some() && !cx.lattice_reads(prog, plan.rule).is_empty();
    if cx.fault.is_none() && cx.wdp > 0 && cx.pp == 0 {
        say(&prog.wd_rows, rule.head.rel, &row[..n], cur);
    }
    if cx.wd == 0 && cx.np == 0 && !read_lat {
        say(&prog.plain, rule.head.rel, &row[..n], cur);
    }
    cx.emit_unknown(prog, rule.head.rel, &row[..n], cur);
    if prog.hole.is_some() {
        let r = &prog.rels[rule.head.rel];
        let to = match (&r.lat, r.own) {
            (Some(_), Some(k)) if k < n && !row[..k].contains(&unk()) => (true, rule.head.rel, row[..k].to_vec()),
            _ => (false, rule.head.rel, row[..n].to_vec()),
        };
        if cx.fault.is_some() || cx.uread.is_empty() {
            prog.unk_own.lock().unwrap().insert(to);
        } else {
            let from: Vec<_> = cx.uread.iter().map(|(rel, row)| match lat_of(prog, *rel).filter(|&(_, k)| k <= row.len()) {
                Some((l, k)) if !row[..k].contains(&unk()) => (true, l, row[..k].to_vec()),
                // every cell of a lattice
                Some((l, _)) if cx.holed.contains(&(l, Vec::new())) => (true, l, Vec::new()),
                _ => (false, *rel, row.clone()),
            }).filter(|f| *f != to).collect();
            if !from.is_empty() {
                prog.unk_via.lock().unwrap().entry(to).or_default().extend(from.into_iter().map(|f| (f, rule.rid)));
            }
        }
    }
    let head = prog.edges_on.then(|| crate::mesh::shrug::node(prog, rule.head.rel, &row[..n]));
    let mut edges: Vec<(Val, Val)> = Vec::new();
    if let Some(h) = head {
        edges.extend(cx.usrc.iter().map(|s| (h, *s)));
        // (a widened cell keeps its value and is told by it unknown, whatever value came)
        if let Some(k) = prog.rels[rule.head.rel].own.filter(|&k| k < n && prog.frozen.contains_key(&(rule.head.rel, row[..k].to_vec()))) {
            let u: Vec<Val> = row[..k].iter().copied().chain(std::iter::repeat_n(unk(), n - k)).collect();
            let c = crate::mesh::shrug::node(prog, rule.head.rel, &u);
            edges.extend(cx.usrc.iter().map(|s| (c, *s)));
        }
    }
    if let (Some(why), Some(_)) = (cx.fault, prog.hole) {
        // in an aggregate's members the hole is its group's cell's, else the rule's
        let d = val::dict();
        let at = match prog.aggs.iter().enumerate().find(|(_, a)| a.of == rule.head.rel).and_then(|(i, a)| a.cell.as_ref().map(|c| (i, a, c))) {
            // a shared group's cells are said where a rule asks them
            Some((ai, ag, c)) if ag.share.is_some() => {
                let group = group_key(ai, &row[..ag.group]);
                {
                    let mut m = prog.cell_holes.lock().unwrap();
                    let v = m.entry(group).or_default();
                    if !v.iter().any(|w| w == why) {
                        v.push(why.to_string());
                    }
                }
                let at = d.func(d.atom("$rule"), &[c.0]);
                cx.hole_fact(prog, at, why, cur);
                edges.push((at, group));
                group
            }
            Some((_, ag, c)) => {
                let cell = cell_term(c, &row[..n]);
                cell_hole(prog, cx, ag, cell, why, cur);
                let at = d.func(d.atom("$rule"), &[c.0]);
                if !ag.waits() {
                    cx.hole_fact(prog, at, why, cur);
                }
                edges.push((at, cell));
                cell
            }
            None => {
                let at = d.func(d.atom("$rule"), &[rule.rid]);
                cx.hole_fact(prog, at, why, cur);
                at
            }
        };
        // a lattice's contribution that faulted: its cell's hole too, which the unknown rests on
        let r = &prog.rels[rule.head.rel];
        let mut root = at;
        if let (Some(_), Some(k)) = (&r.lat, r.own) {
            // a fault before the key is bound: every cell of the lattice
            if cx.fault_whole || row[..k].contains(&unk()) {
                let cell = lattice_whole(&r.name);
                cx.hole_fact(prog, cell, why, cur);
                edges.push((at, cell));
                root = cell;
            } else {
                let cell = lattice_term(&r.name, &row[..k]);
                let reads = cx.lattice_reads(prog, plan.rule);
                prog.lat_faults.lock().unwrap().push((cell, rule.rid, why, reads, (rule.head.rel, row[..k].to_vec())));
                cx.hole_fact(prog, cell, why, cur);
                edges.push((at, cell));
                root = cell;
            }
        }
        if let Some(h) = head {
            edges.push((h, root));
        }
    }
    // WHAT A RULE LEFT OUT, one meaning in both engines (src/aggeval.ts `leftOut`): a firing of it read what is not
    // known, and what it concludes there holds in no other way: judged once its layer is done. What it concludes into a
    // lattice is that cell's hole, and what an aggregate's members leave out is its cell's
    // (what the alternating fixpoint left undefined no hole left out)
    let undecided = !prog.undefined.is_empty() && crate::mesh::shrug::undecided(prog, crate::mesh::shrug::node(prog, rule.head.rel, &row[..n]));
    if cx.fault.is_none() && prog.hole.is_some() && prog.rels[rule.head.rel].lat.is_none() && !cx.gathers[rule.head.rel] && !undecided {
        let at = val::dict().func(val::dict().atom("$rule"), &[rule.rid]);
        // (a row not known by value holds in no way: once is enough, unless an undefined atom may be all it rests on)
        let sure = row[..n].contains(&unk()) && prog.undefined.is_empty();
        if !cx.left_out.contains(&at) {
            cx.pending_wd.push((at, rule.head.rel, row[..n].to_vec()));
            // (its tables stay till every worker has asked them whether it is known)
            prog.unk_rows[rule.head.rel].store(true, std::sync::atomic::Ordering::Relaxed);
            if sure {
                cx.left_out.insert(at);
            }
        }
        if prog.edges_on {
            edges.extend(cx.usrc.iter().map(|s| (at, *s)));
        }
    }
    // an unknown contribution to a lattice withdraws its cell's value: the cell is a hole
    let r = &prog.rels[rule.head.rel];
    if let (None, Some(_), Some(_), Some(k)) = (cx.fault, prog.hole, &r.lat, r.own) {
        if k < n && row[..k].contains(&unk()) {
            // what the key is not known: every cell
            let cell = lattice_whole(&r.name);
            cx.hole_fact(prog, cell, "support_withdrawn", cur);
            if prog.edges_on {
                edges.extend(cx.usrc.iter().map(|s| (cell, *s)));
            }
        } else if k < n && !prog.frozen.contains_key(&(rule.head.rel, row[..k].to_vec())) {
            let cell = lattice_term(&r.name, &row[..k]);
            cx.withdrawn_cell(prog, rule.head.rel, &row[..k], cell, cur);
            if !cx.ulat.is_empty() {
                let mut reached = prog.reached.lock().unwrap();
                reached.extend(cx.ulat.iter().map(|(l, key)| (rule.head.rel, row[..k].to_vec(), *l, key.clone(), rule.rid)));
            }
            if prog.edges_on {
                edges.extend(cx.usrc.iter().map(|s| (cell, *s)));
            }
        }
    }
    if !edges.is_empty() {
        prog.edges.lock().unwrap().extend(edges);
    }
}

impl Worker {
    pub fn new(me: usize, peers: usize, prog: Arc<Program>, shards: Shards) -> Worker {
        let cx = Cx::new(me, peers, &prog);
        let joins = prog.rels.iter().filter(|r| r.lat.as_deref().and_then(crate::mesh::join::Join::of).is_some());
        let join_stores = joins.flat_map(|r| r.stores.iter().map(|&st| (st, prog.stores[st].perm.iter().position(|&c| c + 1 == r.arity).unwrap()))).collect();
        Worker { join_stores, starts: (0..prog.rels.len() * 2).map(|_| None).collect(), whole_to: 0, store_read: prog.store_read(), lean: prog.rels.iter().map(|_| None).collect(), change_reads: prog.change_reads(), prog, shards, cx, given_at: 0, ds_given: Default::default() }
    }

    /// The layers of the data of stratum `s`, walked once its relations below are closed: the first worker to ask
    /// walks them, the others wait for it.
    fn ds_layers(&self, s: u64) -> Arc<Result<crate::mesh::dscycle::Layers, String>> {
        let prog = &self.prog;
        let mut m = prog.ds_layers.lock().unwrap();
        if let Some(l) = m.get(&(s as u32)) {
            return Arc::clone(l);
        }
        let comp = crate::mesh::dscycle::comp(prog);
        let reads = crate::mesh::dscycle::reads(prog, &comp);
        let mut rows: Vec<Vec<Val>> = vec![Vec::new(); prog.rels.len()];
        {
            read_all!(self.shards, g, sh);
            for (r, _) in reads.iter().enumerate().filter(|x| *x.1) {
                let Some(&st) = prog.rels[r].stores.first() else { continue };
                let perm = &prog.stores[st].perm;
                let mut seen: crate::mesh::HashSet<Vec<Val>> = Default::default();
                for sh in &sh {
                    sh[st].look(0, &[], Ver::All, 0, |row| {
                        let mut nat = vec![0; row.len()];
                        for (j, &c) in perm.iter().enumerate() {
                            nat[c] = row[j];
                        }
                        if seen.insert(nat.clone()) {
                            rows[r].extend(nat);
                        }
                    });
                }
            }
        }
        let rows_of = |r: usize| (rows[r].len() / prog.rels[r].arity.max(1), &rows[r][..]);
        let l = Arc::new(crate::mesh::dscycle::layers(prog, &comp, &rows_of, s as u32));
        m.insert(s as u32, Arc::clone(&l));
        l
    }

    /// THE CELLS OF LAYER `k - 1` OF THE DATA, given at time `t` to the layer of the recursion that reads them: each
    /// folded over its members, which the layers below gave whole, and set as the cell the rules read; a cell of no
    /// member is its aggregate's empty value. True while a layer of the data is left above it.
    pub fn ds_release(&mut self, s: u64, k: u64, t: u64) -> bool {
        let layers = self.ds_layers(s);
        let Ok(layers) = &*layers else { return false };
        let Some(cells) = layers.cells.get(k as usize - 1) else { return false };
        let prog = Arc::clone(&self.prog);
        let named = |ai: usize, key: &[Val]| layers.cells.iter().flatten().any(|(a, kk)| *a == ai && kk.iter().zip(key).all(|(x, v)| *x == Some(*v)));
        let mut out: Vec<(usize, Vec<Val>, Option<Val>)> = Vec::new();
        {
            read_all!(self.shards, g, sh);
            for (ai, key) in cells {
                let ag = &prog.aggs[*ai];
                let ar = &prog.arrs[ag.arr];
                let st = ar.store;
                let perm = &prog.stores[st].perm;
                let mut groups: Vec<Vec<Val>> = Vec::new();
                if key.iter().all(|x| x.is_some()) {
                    groups.push(key.iter().map(|x| x.unwrap()).collect());
                } else {
                    // every group of the rows here the walk named by no cell of its own
                    let a = &sh[self.cx.me][st];
                    let mut seen: crate::mesh::HashSet<Vec<Val>> = Default::default();
                    a.each(|row| {
                        let mut g: Vec<Val> = vec![0; ag.group];
                        for (j, &c) in perm.iter().enumerate().filter(|x| *x.1 < ag.group) {
                            g[c] = row[j];
                        }
                        if key.iter().zip(&g).all(|(x, v)| x.is_none_or(|x| x == *v)) && !named(*ai, &g) && seen.insert(g.clone()) && self.ds_given.insert((*ai, g.clone())) {
                            groups.push(g);
                        }
                    });
                }
                for g in groups {
                    let kb: Vec<Val> = (0..ag.group).map(|i| g[perm[i]]).collect();
                    if owner_key(&prog, st, &kb, self.cx.peers) != self.cx.me {
                        continue;
                    }
                    let (mut n, mut sum, mut m, mut bad) = (0i128, 0i128, None::<i64>, false);
                    let d = val::dict();
                    sh[self.cx.me][st].look(ar.ki, &kb, Ver::All, 0, |row| {
                        let at = perm.iter().position(|&c| c == ag.group).unwrap_or(0);
                        let v = row[at];
                        n += 1;
                        let x = match ag.op.as_str() {
                            "or" | "and" => [d.atom("false"), d.atom("true")].iter().position(|b| *b == v).map(|x| x as i64),
                            "count" => Some(0),
                            _ => val::as_int(v),
                        };
                        match x {
                            None => bad = true,
                            Some(x) => {
                                sum += x as i128;
                                m = Some(match (m, ag.op.as_str()) {
                                    (None, _) => x,
                                    (Some(y), "min" | "and") => y.min(x),
                                    (Some(y), _) => y.max(x),
                                });
                            }
                        }
                    });
                    // a member a hole left unknown leaves the cell unknown
                    let us = ustore(&prog, ag.of);
                    if prog.unk_rows[ag.of].load(std::sync::atomic::Ordering::Relaxed) {
                        let o = owner_key(&prog, us, &[], self.cx.peers).min(sh.len() - 1);
                        sh[o][us].look(0, &[], Ver::All, 0, |row| bad |= (0..ag.group).all(|i| row[i] == g[i] || crate::mesh::label::wild(row[i]) && crate::mesh::label::admits(row[i], g[i])));
                    }
                    let v = match ag.op.as_str() {
                        _ if bad || n == 0 => None,
                        "count" => Some(val::int(n as i64)),
                        "sum" if (-(1i128 << 60)..(1i128 << 60)).contains(&sum) => Some(val::int(sum as i64)),
                        "sum" => None,
                        "or" | "and" => m.map(|x| d.atom(if x == 1 { "true" } else { "false" })),
                        _ => m.map(val::int),
                    };
                    match (v, n) {
                        (Some(v), _) => out.push((*ai, g, Some(v))),
                        (None, 0) if !bad => {
                            if let Some(e) = ag.empty {
                                out.push((*ai, g, Some(e)));
                            }
                        }
                        (None, _) => out.push((*ai, g, None)),
                    }
                }
            }
        }
        for (ai, mut row, v) in out {
            let dsv = prog.aggs[ai].read;
            row.push(v.unwrap_or(unk()));
            if v.is_some() {
                self.cx.emit(&prog, dsv, &row, t, &[AXIOM]);
            } else {
                self.cx.emit_unknown(&prog, dsv, &row, t);
            }
        }
        (k as usize) < layers.cells.len()
    }

    /// The facts of the texts this worker read.
    /// The world's facts given in their order, a piece at a time: each relation's rows let go once sent, and the
    /// outboxes sent whenever they hold `OUT_CAP` words, so the facts are never held twice over; `at` is where the
    /// next piece starts (a relation, a word of its rows). True while some are left.
    pub fn load_some(&mut self, facts: &mut [(usize, Vec<Val>)], at: &mut (usize, usize)) -> bool {
        while let Some((rel, rows)) = facts.get_mut(at.0) {
            let rel = *rel;
            let w = if rel & UNKNOWN_FACT != 0 { 0 } else { self.prog.rels[rel].arity };
            if w == 0 || rows.len() - at.1 <= OUT_CAP {
                let rows = std::mem::take(rows);
                self.load(&[(rel, if at.1 == 0 { rows } else { rows[at.1..].to_vec() })]);
                *at = (at.0 + 1, 0);
            } else {
                let end = at.1 + OUT_CAP / w * w;
                self.load(&[(rel, rows[at.1..end].to_vec())]);
                at.1 = end;
            }
            if self.cx.out_words() > out_cap() {
                return at.0 < facts.len();
            }
        }
        false
    }

    pub fn load(&mut self, facts: &[(usize, Vec<Val>)]) {
        let (prog, at) = (Arc::clone(&self.prog), self.given_at);
        for (rel, rows) in facts {
            // a fact given as unknown (what a round left a cell): read as a hole leaves it
            if rel & UNKNOWN_FACT != 0 {
                if rel & STAGED_UNKNOWN != 0 && brk!("carry_drops_hole" => true; false) {
                    continue;
                }
                let staged = rel & STAGED_UNKNOWN != 0;
                let rel = rel & !UNKNOWN_FACT & !STAGED_UNKNOWN;
                let r = &prog.rels[rel];
                // (a nullary relation given unknown is one row with no values)
                let none: [&[Val]; 1] = [&[]];
                let rows: Vec<&[Val]> = if r.arity == 0 { none.to_vec() } else { rows.chunks(r.arity).collect() };
                for row in rows {
                    if let (true, Some(_), Some(_), Some(k)) = (staged, prog.hole, &r.lat, r.own) {
                        if k < row.len() && !row[..k].contains(&unk()) {
                            self.cx.hole_fact(&prog, lattice_term(&r.name, &row[..k]), "support_withdrawn", at);
                        }
                    }
                    self.cx.emit_unknown(&prog, rel, row, at);
                }
                continue;
            }
            let w = prog.rels[*rel].arity;
            if w == 0 {
                self.cx.emit(&prog, *rel, &[], at, &[AXIOM]);
                continue;
            }
            for row in rows.chunks(w) {
                self.cx.emit(&prog, *rel, row, at, &[AXIOM]);
            }
        }
    }

    /// What this worker holds unknown now: a row since concluded holds.
    pub fn unknown_now(&self) -> Vec<(usize, Vec<Val>)> {
        let of = |(r, u): (usize, &Set)| {
            let rows: Vec<&[Val]> = (0..u.n).map(|i| at_row(u, i)).filter(|x| !self.cx.sets[r].contains(x)).collect();
            (!rows.is_empty()).then(|| (r, rows.concat()))
        };
        self.cx.usets.iter().enumerate().filter_map(of).collect()
    }

    /// What a kept world left unknown, this worker's share.
    pub fn hold_unknown(&mut self, unknown: &[(usize, Vec<Val>)]) {
        for (rel, rows) in unknown {
            let r = &self.prog.rels[*rel];
            let none: [&[Val]; 1] = [&[]];
            for row in rows.chunks(r.arity.max(1)).filter(|_| r.arity > 0).chain(none.into_iter().filter(|_| r.arity == 0)) {
                if fact_owner(&self.prog, *rel, row, self.cx.peers) == self.cx.me {
                    note_wild(&self.prog, *rel, row);
                    self.cx.usets[*rel].insert(row);
                }
            }
        }
    }

    /// The facts given after the fixpoint, as change `e`: fired in its layer 0 as a world's first facts are.
    pub fn load_epoch(&mut self, e: u64, facts: &[(usize, Vec<Val>)]) {
        let prog = Arc::clone(&self.prog);
        self.enter_epoch(e);
        // a derivation by a rule gone is broken as one by a fact taken out
        for (rel, i) in std::mem::take(&mut self.cx.removed) {
            let set = &self.cx.sets[rel as usize];
            let row = if set.w == 0 { Vec::new() } else { set.row(i as usize).to_vec() };
            if !prog.wit {
                self.cx.derive_gone(&prog, rel as usize, &row, e << 56, &[REMOVED]);
                continue;
            }
            let gone: Vec<Vec<u64>> = set.witnesses(i as usize).into_iter().filter(|w| w[0] & 0xffff_ffff == REMOVED).collect();
            for w in gone {
                self.cx.derive_gone(&prog, rel as usize, &row, e << 56, &w);
            }
        }
        for (rel, rows) in facts {
            given(&prog, *rel, rows, false);
            for row in rows.chunks(prog.rels[*rel].arity.max(1)) {
                self.cx.emit(&prog, *rel, if prog.rels[*rel].arity == 0 { &[] } else { row }, e << 56, &[AXIOM]);
            }
        }
    }

    /// What the change told of what it moved let go, its room too: the next begins with none of it.
    pub fn forget(&mut self) {
        let c = &mut self.cx;
        for x in [&mut c.over, &mut c.held, &mut c.retracted, &mut c.broken, &mut c.counted] {
            *x = Default::default();
        }
        (c.nbroken, c.gone_rows, c.over_rows, c.touched, c.reseed) = Default::default();
        (c.spare_ins, c.spare_news) = Default::default();
    }

    /// What each relation held before change `e`, taken before the first row of it comes, from here or another worker.
    fn enter_epoch(&mut self, e: u64) {
        if e > self.cx.epoch {
            // (the rules come with the change before are rules like any other to this one)
            if self.cx.epoch > 0 {
                self.cx.fresh_plans.clear();
            }
            self.cx.epoch = e;
            for x in [&mut self.cx.over, &mut self.cx.held, &mut self.cx.retracted, &mut self.cx.broken, &mut self.cx.counted] {
                x.clear();
            }
            self.cx.nbroken.clear();
            self.cx.gone_rows.clear();
            self.cx.reseed.clear();
            self.cx.thr_moved.clear();
            self.cx.epoch_n = self.cx.sets.iter().map(|s| s.n).collect();
            for (st, a) in self.shards[self.cx.me].read().unwrap().iter().enumerate() {
                a.late().into_iter().for_each(|l| self.cx.sets[self.prog.stores[st].rel].stand_beside(st, l, e));
            }
            self.cx.empty_gone.clear();
            self.cx.empty_come.clear();
            let hold = Arc::clone(&self.prog.hold.lock().unwrap());
            if hold.at == e {
                self.cx.holed = hold.cells.clone();
                self.cx.hold_come = hold.come.clone();
                self.cx.reseed.extend(hold.back.iter().filter(|_| brk!("cell_held_no_more_lost" => false; true)).cloned());
            }
            self.unsay(e);
        }
    }

    /// As change `e` begins what was unknown is unsaid: its rows are kept aside for what a negation read of them, and each
    /// layer says anew what is unknown of it now (`say_unknown`).
    fn unsay(&mut self, e: u64) {
        let prog = Arc::clone(&self.prog);
        {
            let mut at = prog.said_anew.lock().unwrap();
            if *at < e {
                *at = e;
                prog.edges.lock().unwrap().clear();
                prog.unk_via.lock().unwrap().clear();
                prog.unk_own.lock().unwrap().clear();
                prog.faulted_rules.lock().unwrap().clear();
                prog.plain.lock().unwrap().clear();
                prog.wd_rows.lock().unwrap().clear();
                prog.row_labels.lock().unwrap().clear();
                prog.cell_holes.lock().unwrap().clear();
                prog.regions_capped.lock().unwrap().clear();
                prog.regions_decided.lock().unwrap().clear();
                prog.lat_faults.lock().unwrap().clear();
                prog.reached.lock().unwrap().clear();
                prog.cells_said.lock().unwrap().clear();
                prog.wild_at.iter().for_each(|m| m.store(0, std::sync::atomic::Ordering::Relaxed));
            }
        }
        self.cx.pending_wd.clear();
        self.cx.left_out.clear();
        let r = next_round(e << 56);
        for rel in 0..prog.rels.len() {
            self.cx.uold[rel] = Set::new(prog.rels[rel].arity);
            if self.cx.usets[rel].n == 0 {
                continue;
            }
            let was = std::mem::replace(&mut self.cx.usets[rel], Set::new(prog.rels[rel].arity));
            let st = ustore(&prog, rel);
            let o = owner_key(&prog, st, &[], self.cx.peers);
            for i in 0..was.n {
                self.cx.take_out(st, o, at_row(&was, i), r);
            }
            self.cx.uold[rel] = was;
        }
        let Some(h) = prog.hole else { return };
        // (where rules read holes, one said again is no news to them: those that are not go once all are said)
        let read = crate::mesh::delta::reads(&prog, "hole[$kernel]");
        for i in 0..self.cx.sets[h].n {
            let row = [self.cx.sets[h].row(i)[0], self.cx.sets[h].row(i)[1]];
            if self.cx.sets[h].dead(i) || prog.holes_given.contains(&row) {
                continue;
            }
            if read {
                prog.stale_holes.lock().unwrap().insert(row);
            } else {
                self.cx.kill_hole(&prog, h, i, r);
            }
        }
    }

    /// Whether what is unknown reaches the groups of `ag`, or did before the change: they are folded all.
    fn folds_unknown(&self, ag: &AggDef) -> bool {
        [ag.of, ag.into].iter().any(|&r| self.prog.unk_rows[r].load(std::sync::atomic::Ordering::Relaxed))
    }

    /// What a change moved of the rows left unknown below layer `s`, read under a negation there: one come (`come`) leaves
    /// undecided what stood on its absence, which may go; one gone no longer does, and what it held back comes.
    fn unknown_negs(&mut self, s: u32, t: u64, come: bool) {
        let prog = Arc::clone(&self.prog);
        read_all!(self.shards, g, sh);
        let mut slots = vec![0u64; 64];
        let mut whole = if come { Default::default() } else { std::mem::take(&mut self.cx.neg_whole) };
        for (r, rel) in prog.rels.iter().enumerate().filter(|(_, x)| x.stratum < s) {
            let plans: Vec<usize> = rel.negs.iter().copied().filter(|&p| prog.rules[prog.plans[p].rule].stratum == s).collect();
            if plans.is_empty() || !prog.unk_rows[r].load(std::sync::atomic::Ordering::Relaxed) {
                continue;
            }
            // (a value not known that the rest of the rule reads stands for any it may meet there: every worker runs the rule whole)
            let wild = |p: usize, row: &[Val]| {
                let plan = &prog.plans[p];
                plan.src.as_ref().unwrap().1.iter().zip(row).any(|(m, &v)| (v == any() || crate::mesh::label::holds(v)) && !matches!(m, M::Bind(x) if alone(&prog.rules[plan.rule], *x))) && brk!("negated_unknown_by_key" => false; true)
            };
            let st = ustore(&prog, r);
            let us = &sh[owner_key(&prog, st, &[], self.cx.peers).min(sh.len() - 1)][st];
            let rows = |v: Ver| {
                let mut out: crate::mesh::HashSet<Vec<Val>> = Default::default();
                us.look(0, &[], v, epoch_of(t) << 56, |row| {
                    out.insert(row.to_vec());
                });
                out
            };
            let (now, was) = (rows(Ver::All), rows(Ver::Before));
            for row in if come { now.difference(&was) } else { was.difference(&now) } {
                whole.extend(plans.iter().filter(|&&p| wild(p, row)).map(|&p| prog.plans[p].rule));
            }
            let (now, was) = (&self.cx.usets[r], &self.cx.uold[r]);
            let (of, not) = if come { (now, was) } else { (was, now) };
            let rows: Vec<Vec<Val>> = (0..of.n).map(|i| at_row(of, i)).filter(|x| !not.contains(x)).map(<[Val]>::to_vec).collect();
            for row in rows {
                for &p in plans.iter().filter(|&&p| !wild(p, &row)) {
                    let plan = &prog.plans[p];
                    let (_, src) = plan.src.as_ref().unwrap();
                    if src.iter().zip(&row).all(|(m, v)| matches_known(m, *v, &mut slots)) {
                        self.cx.negseed = true;
                        self.cx.prem[plan.src_at] = Prem::None;
                        exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, t);
                        self.cx.negseed = false;
                    }
                }
            }
        }
        for &p in prog.naive[s as usize].iter().filter(|&&p| whole.contains(&prog.plans[p].rule)) {
            self.cx.negseed = come;
            run_whole(&prog, &sh, &mut self.cx, p, &mut slots, t, come);
            self.cx.negseed = false;
        }
        if come {
            self.cx.neg_whole = whole;
        }
    }

    /// The cells of layer `s` held unknown, said so; and, in the first, the faults of the change before that stand.
    fn say_cells(&mut self, s: u32, t: u64) {
        let prog = Arc::clone(&self.prog);
        let hold = Arc::clone(&prog.hold.lock().unwrap());
        if hold.at != epoch_of(t) {
            return;
        }
        if let (0, 0, Some(h)) = (s, self.cx.me, prog.hole) {
            for f in hold.faults.chunks(2) {
                prog.faulted_rules.lock().unwrap().insert(f[0]);
                self.cx.emit(&prog, h, f, t, &[AXIOM]);
            }
        }
        for (rel, key) in hold.cells.iter().filter(|c| prog.rels[c.0].stratum == s) {
            if owner_fact(*rel, key, self.cx.peers) != self.cx.me {
                continue;
            }
            let r = &prog.rels[*rel];
            let row: Vec<Val> = key.iter().copied().chain(std::iter::repeat_n(unk(), r.arity - key.len())).collect();
            if prog.edges_on {
                prog.edges.lock().unwrap().push((crate::mesh::shrug::target(&r.name, &row), lattice_term(&r.name, key)));
            }
            self.cx.derive_unknown(&prog, *rel, &row, t);
        }
    }

    /// What is unknown of layer `s` said anew, all that is known of it settled: every rule that met a fault, that negates
    /// what may be, or that says otherwise by which premise it reads first, run whole as the layer's first pass runs it; by
    /// any other every row left unknown below read as new.
    fn say_unknown(&mut self, s: u32, t: u64) -> Vec<(u32, u32)> {
        use std::sync::atomic::Ordering::Relaxed;
        let prog = Arc::clone(&self.prog);
        let e = epoch_of(t);
        self.cx.said_whole.clear();
        self.say_cells(s, t);
        self.fold(s as u64, t);
        let maybe = |r: usize| prog.unk_rows.get(r).is_some_and(|f| f.load(Relaxed));
        {
            read_all!(self.shards, g, sh);
            let mut slots = vec![0u64; 64];
            let peers = self.cx.peers;
            let some = |r: usize| !sh[owner_key(&prog, ustore(&prog, r), &[], peers).min(sh.len() - 1)][ustore(&prog, r)].batches().is_empty();
            for &p in &prog.naive[s as usize] {
                let plan = &prog.plans[p];
                let rule = &prog.rules[plan.rule];
                let faulted = prog.faulted_at.get(plan.rule).is_some_and(|x| x.load(Relaxed) >= e);
                let computes = rule.body.iter().any(|b| matches!(b, B::Agg(..)) || matches!(b, B::Op(op, ..) if !matches!(op.as_str(), "=" | "!=")));
                let whole = |(i, b): (usize, &B)| match b {
                    B::Neg(a) => maybe(a.rel) && some(a.rel),
                    B::Pos(a) => prog.rels[a.rel].stratum < s && maybe(a.rel) && some(a.rel) && (computes || meets_unknown(&prog, rule, i)),
                    B::Agg(ai, _) => maybe(prog.aggs[*ai].read) && some(prog.aggs[*ai].read),
                    _ => false,
                };
                if !faulted && !rule.body.iter().enumerate().any(whole) {
                    continue;
                }
                self.cx.said_whole.insert(plan.rule);
                run_whole(&prog, &sh, &mut self.cx, p, &mut slots, t, false);
                let Some((rel, _)) = &plan.src else { continue };
                for i in (0..self.cx.usets[*rel].n).filter(|_| prog.rels[*rel].stratum < s) {
                    let row = at_row(&self.cx.usets[*rel], i).to_vec();
                    start_unknown(&prog, &sh, &mut self.cx, p, &row, &mut slots, t);
                }
            }
        }
        let fires = |r: usize| prog.rels[r].deltas.iter().any(|&p| prog.rules[prog.plans[p].rule].stratum == s);
        (0..prog.rels.len()).filter(|&r| self.cx.usets[r].n > 0 && prog.rels[r].stratum < s && fires(r)).flat_map(|r| (0..self.cx.usets[r].n).map(move |i| (r as u32 | UNEWS, i as u32))).collect()
    }

    /// Layer `t` of a change starts: every row the change brought to the layers below, and given to this one, runs
    /// the plans of this layer it starts; true when it is not done.
    pub fn epoch_pass(&mut self, t: u64, adds: &mut Option<Vec<(usize, Vec<Val>)>>) -> bool {
        if self.cx.epoch_at != t {
            self.cx.epoch_at = t;
            if trace() && self.cx.me == 0 && !self.cx.stats.by_plan.is_empty() {
                let by = std::mem::replace(&mut self.cx.stats.by_plan, vec![0; self.prog.plans.len()]);
                let mut top: Vec<usize> = (0..by.len()).filter(|&i| by[i] > 0).collect();
                top.sort_by_key(|&i| std::cmp::Reverse(by[i]));
                for &i in top.iter().take(3) {
                    let pl = &self.prog.plans[i];
                    eprintln!("  looks {} plan {} from {:?}: {}", by[i], i, pl.src.as_ref().map(|x| &self.prog.rels[x.0].name), &self.prog.rules[pl.rule].text[..self.prog.rules[pl.rule].text.len().min(300)]);
                }
            }
            self.seal_upto(t);
            let s = rule_layer(t) as u32;
            let prog = Arc::clone(&self.prog);
            if phase(t) == OVER {
                self.let_read_go(s, t);
                if trace() && self.cx.me == 0 {
                    self.census(s as u64);
                }
            }
            self.trees_moved(s, epoch_of(t));
            if phase(t) == UNK {
                self.tell_moved(s, epoch_of(t));
            }
            let fires = |r: usize, negs: bool| (if negs { &prog.rels[r].negs } else { &prog.rels[r].deltas }).iter().any(|&p| prog.rules[prog.plans[p].rule].stratum == s);
            let at = |cx: &Cx, r: u32, i: u32| {
                let set = &cx.sets[r as usize];
                fid(r as usize, if set.w == 0 { &[] } else { set.row(i as usize) })
            };
            // the rows this change added below this layer (or given to it)
            let added = |cx: &Cx, upto: u32, negs: bool| -> Vec<(u32, u32)> {
                let mut out = Vec::new();
                for (r, rel) in prog.rels.iter().enumerate() {
                    if rel.stratum > upto || !fires(r, negs) {
                        continue;
                    }
                    out.extend((cx.epoch_n.get(r).copied().unwrap_or(0)..cx.sets[r].n).filter(|&i| !cx.sets[r].superseded(i)).map(|i| (r as u32 | if negs { NNEWS } else { 0 }, i as u32)));
                }
                out
            };
            let mut news = Vec::new();
            match phase(t) {
                OVER => {
                    self.cx.holes_gone(&prog, s, t);
                    // (what a rule left out below is read by this layer as the hole it is)
                    if prog.hole.is_some_and(|h| prog.rels[h].stratum <= s && crate::mesh::delta::reads(&prog, "hole[$kernel]")) {
                        self.settle_wd(Some(s as u64), t);
                    }
                    self.cx.hold_cells(&prog, s);
                    self.unknown_negs(s, t, true);
                    // the groups of this layer's aggregates whose members came or went: told to the worker that folds them
                    let mut moved: crate::mesh::HashSet<(usize, Vec<Val>)> = Default::default();
                    for ag in prog.aggs.iter().filter(|ag| prog.rels[ag.into].stratum == s) {
                        let set = &self.cx.sets[ag.of];
                        let whole = self.folds_unknown(ag) && brk!("fold_unknown_unmoved" => false; true);
                        let rows = self.cx.gone_rows.iter().filter(|&&(r, _)| r as usize == ag.of).map(|&(_, i)| i as usize).chain((self.cx.epoch_n.get(ag.of).copied().unwrap_or(0)..set.n).filter(|&i| !set.superseded(i)));
                        let st = prog.arrs[ag.arr].store;
                        for i in rows {
                            let row = if set.w == 0 { &[][..] } else { set.row(i) };
                            let srow: Vec<Val> = prog.stores[st].perm.iter().map(|&c| row[c]).collect();
                            let o = owner_key(&prog, st, &srow, self.cx.peers);
                            if o == self.cx.me {
                                moved.insert((ag.into, row[..ag.group].to_vec()));
                            } else {
                                self.cx.out_hop[o].push(RFD | ag.into as u64);
                                self.cx.out_hop[o].extend_from_slice(&row[..ag.group]);
                            }
                        }
                        // (where what is unknown reached it, or reaches it now, every group: which it moves only the fold says)
                        if !whole {
                            continue;
                        }
                        let (was, now) = (&self.cx.uold[ag.of], &self.cx.usets[ag.of]);
                        let open = |row: &[Val]| row[..ag.group].iter().any(|&v| crate::mesh::label::wild(v));
                        for (of, not) in [(was, now), (now, was)] {
                            for row in (0..of.n).map(|i| at_row(of, i)) {
                                if open(row) {
                                    if ag.empty.is_some() && !not.contains(row) {
                                        crate::mesh::declined("a member of no known group comes or goes, and a group is read empty");
                                    }
                                    continue;
                                }
                                let srow: Vec<Val> = prog.stores[st].perm.iter().map(|&c| row[c]).collect();
                                let o = owner_key(&prog, st, &srow, self.cx.peers);
                                if o == self.cx.me {
                                    moved.insert((ag.into, row[..ag.group].to_vec()));
                                } else {
                                    self.cx.out_hop[o].push(RFD | ag.into as u64);
                                    self.cx.out_hop[o].extend_from_slice(&row[..ag.group]);
                                }
                            }
                        }
                        let mine = self.shards[self.cx.me].read().unwrap();
                        let (a, perm) = (&mine[st], &prog.stores[st].perm);
                        let at: Vec<usize> = (0..ag.group).map(|c| perm.iter().position(|&x| x == c).unwrap()).collect();
                        a.look(0, &[], Ver::All, 0, |row| {
                            moved.insert((ag.into, at.iter().map(|&i| row[i]).collect()));
                        });
                    }
                    for (rel, key) in moved {
                        if self.cx.refold_old(&prog, rel, key.clone(), t) {
                            self.cx.empty_gone.push((rel, key));
                        }
                    }
                    for (rel, key) in self.cx.empty_gone.clone() {
                        self.fire_empty(rel, &key, t, true);
                    }
                    // what may go: read from what went below and the given facts of this layer taken out, and blocked
                    // by what came below under a negation
                    if s > 0 {
                        news.extend(self.cx.gone_rows.iter().filter(|&&(r, _)| prog.rels[r as usize].stratum < s && fires(r as usize, false)).copied());
                        news.extend(self.cx.over_rows.iter().filter(|&&(r, _)| prog.rels[r as usize].stratum == s && fires(r as usize, false)).copied());
                        news.extend(added(&self.cx, s - 1, true));
                        news.extend(self.pair_news(s, false));
                    }
                }
                HELD => {
                    // what is held: a fact of this layer that may go, with a derivation that still stands
                    if !prog.wit {
                        self.hold(s, t);
                        return false;
                    }
                    let seeds: Vec<(u32, u32, u64, u64)> = self.cx.over_rows.iter().filter(|&&(r, _)| prog.rels[r as usize].stratum == s).filter_map(|&(r, i)| {
                        let f = at(&self.cx, r, i);
                        if self.cx.held.contains(&f) || self.cx.is_cnt[r as usize] || self.cx.holds(&prog, r as usize, self.cx.sets[r as usize].row(i as usize)) || matches!(self.cx.sets[r as usize].lat, Some(crate::mesh::store::Order::Join(_))) {
                            return None;
                        }
                        self.cx.sets[r as usize].witnesses(i as usize).into_iter().find(|w| self.cx.supported(&prog, f, w)).map(|w| (r, i, f, broken_key(f, &w)))
                    }).collect();
                    for (r, i, f, k) in seeds {
                        if prog.rec[r as usize] {
                            self.cx.founded.insert(f, k);
                        }
                        self.cx.mark(f, true);
                        news_in(&mut self.cx.news, &mut Vec::new(), next_round(t)).push((r, i));
                    }
                    return false;
                }
                KILL => {
                    self.cells_gone(s);
                    self.cx.kill_gone(&prog, s, t);
                    // the kills put in by every worker before a later layer reads
                    if self.cx.inserts.contains_key(&next_round(t)) || self.cx.sent_in.contains_key(&next_round(t)) {
                        self.cx.news.entry(next_round(t)).or_default();
                    }
                    return false;
                }
                UNK => news = self.say_unknown(s, t),
                _ => {
                    self.unknown_negs(s, t, false);
                    // what comes: the facts given, the rows a rule come reads, then what came below, and what a
                    // negation no longer blocks
                    let fresh: Vec<usize> = self.cx.fresh_plans.iter().copied().filter(|&p| prog.rules[prog.plans[p].rule].stratum == s).collect();
                    // (a relation several rules come read is given once: each row of it fires them all)
                    let read: std::collections::BTreeSet<usize> = fresh.iter().map(|&p| prog.plans[p].src.as_ref().unwrap().0).collect();
                    for r in read {
                        news.extend((0..self.cx.sets[r].n).filter(|&i| !self.cx.sets[r].superseded(i)).map(|i| (r as u32 | FNEWS, i as u32)));
                    }
                    if s == 0 {
                        if let Some(fs) = adds.take() {
                            for (rel, rows) in &fs {
                                given(&prog, *rel, rows, true);
                                for row in rows.chunks(prog.rels[*rel].arity.max(1)) {
                                    self.cx.emit(&prog, *rel, if prog.rels[*rel].arity == 0 { &[] } else { row }, t, &[AXIOM]);
                                }
                            }
                        }
                        if news.is_empty() {
                            return false;
                        }
                        self.cx.news.insert(t, news);
                        return self.fire(t);
                    }
                    self.recount(s, t);
                    news.extend(added(&self.cx, s, false));
                    news.extend(self.reseed_news(s));
                    news.extend(self.cx.gone_rows.iter().filter(|&&(r, _)| prog.rels[r as usize].stratum < s && fires(r as usize, true)).map(|&(r, i)| (r | NNEWS, i)));
                    news.extend(self.pair_news(s, true));
                    // the groups the change moved, folded again: their values come as new in the next round
                    if !self.cx.refold.is_empty() {
                        let keys: Vec<(usize, Vec<Val>)> = self.cx.refold.iter().cloned().collect();
                        self.fold(s as u64, t);
                        // a group left with no member is read as empty again
                        for k in keys {
                            if !self.cx.folded.contains_key(&k) {
                                self.cx.empty_come.push(k);
                            }
                        }
                    }
                    for (rel, key) in self.cx.empty_come.clone() {
                        self.fire_empty(rel, &key, t, false);
                    }
                }
            }
            if news.is_empty() {
                return false;
            }
            self.cx.news.insert(t, news);
        }
        self.fire(t)
    }

    /// The facts of layer `s` that may go and still stand, in a world that keeps no derivations: each is given still,
    /// or a rule read backwards from it finds a derivation no premise of which may go. One that rests on another held
    /// only later is found from that one, as it is held.
    fn hold(&mut self, s: u32, t: u64) {
        let prog = Arc::clone(&self.prog);
        let rows: Vec<(u32, u32)> = self.cx.over_rows.iter().filter(|&&(r, _)| prog.rels[r as usize].stratum == s && !self.cx.is_cnt[r as usize] && !matches!(self.cx.sets[r as usize].lat, Some(crate::mesh::store::Order::Join(_)))).copied().collect();
        read_all!(self.shards, g, sh);
        let given = prog.given.read().unwrap();
        let mut slots = vec![0u64; 64];
        let mut took: crate::mesh::HashMap<usize, std::time::Duration> = Default::default();
        let mut alike: crate::mesh::HashMap<(usize, Vec<Val>), Vec<u64>> = Default::default();
        for (r, i) in rows {
            let row = if self.cx.sets[r as usize].w == 0 { Vec::new() } else { self.cx.sets[r as usize].row(i as usize).to_vec() };
            let f = fid(r as usize, &row);
            if self.cx.held.contains(&f) || self.cx.holds(&prog, r as usize, &row) {
                continue;
            }
            if given.contains(&f) {
                self.cx.mark(f, true);
                self.cx.sets[r as usize].stand(i as usize, GIVEN);
                news_in(&mut self.cx.news, &mut Vec::new(), next_round(t)).push((r, i));
                continue;
            }
            self.cx.hunt = Some(f);
            self.cx.negseed = false;
            for b in prog.back[r as usize].iter().filter(|_| brk!("held_by_no_rule" => false; true)) {
                if !self.cx.hunted && b.head.iter().zip(&row).all(|(m, v)| matches_known(m, *v, &mut slots)) {
                    let p = if self.cx.threads < self.cx.peers { b.plans[0] } else { way(&prog, &sh, self.cx.peers, &slots, b.plans[0], &b.plans[1..]) };
                    if let Some((_, known)) = prog.alike.get(&p) {
                        alike.entry((p, known.iter().map(|&v| slots[v as usize]).collect())).or_default().push(f);
                        continue;
                    }
                    let t0 = trace().then(std::time::Instant::now);
                    exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, t);
                    t0.into_iter().for_each(|t0| *took.entry(p).or_default() += t0.elapsed());
                }
            }
            (self.cx.hunt, self.cx.hunted) = (None, false);
        }
        for (p, d) in took.into_iter().filter(|x| x.1.as_millis() > 200) {
            eprintln!("  worker {} looked {d:?} for what still stands by {}", self.cx.me, prog.rules[prog.plans[p].rule].text);
        }
        for ((p, known), fs) in alike {
            self.cx.hunts.extend(fs.into_iter().filter(|f| !self.cx.held.contains(f)));
            if self.cx.hunts.is_empty() {
                continue;
            }
            (self.cx.hunt, self.cx.negseed) = (Some(u64::MAX), false);
            let (p, vars) = &prog.alike[&p];
            vars.iter().zip(known).for_each(|(&v, x)| slots[v as usize] = x);
            let t0 = trace().then(std::time::Instant::now);
            exec(&prog, &sh, &mut self.cx, *p, 0, &mut slots, t);
            if let Some(d) = t0.map(|t| t.elapsed()).filter(|d| d.as_millis() > 200) {
                eprintln!("  worker {} looked {d:?} for what still stands, alike, by {}", self.cx.me, prog.rules[prog.plans[*p].rule].text);
            }
            (self.cx.hunt, self.cx.hunted) = (None, false);
            self.cx.hunts.clear();
        }
    }

    /// The lattice cells of layer `s` a change empties: every value a cell held goes with the one it holds now, and
    /// every worker is told the cell, to derive it again from what is left.
    fn cells_gone(&mut self, s: u32) {
        let prog = Arc::clone(&self.prog);
        let mut cells: crate::mesh::HashMap<(usize, Vec<Val>), usize> = Default::default();
        for &(r, i) in &self.cx.over_rows {
            let r = r as usize;
            let (Some(_), Some(k)) = (&prog.rels[r].lat, prog.rels[r].own) else { continue };
            if prog.rels[r].stratum != s {
                continue;
            }
            let row = self.cx.sets[r].row(i as usize);
            if !self.cx.held.contains(&fid(r, row)) {
                cells.insert((r, row[..k].to_vec()), i as usize);
            }
        }
        if cells.is_empty() {
            return;
        }
        // (only the cells that go: a cell whose rows that may go are all held keeps the value it holds)
        let more: Vec<(u32, u32)> = cells.iter().flat_map(|(c, &i)| self.cx.sets[c.0].key_rows(i).into_iter().map(|j| (c.0 as u32, j as u32))).collect();
        self.cx.over_rows.extend(more);
        self.cx.over_rows.sort_unstable();
        self.cx.over_rows.dedup();
        for (rel, key) in cells.into_keys() {
            for o in (0..self.cx.peers).filter(|&o| o != self.cx.me) {
                self.cx.out_hop[o].push(RSD | rel as u64);
                self.cx.out_hop[o].extend_from_slice(&key);
            }
            self.cx.reseed.insert((rel, key));
        }
    }

    /// The counts of layer `s` whose groups a change took members out of, given again as the members left make them.
    fn recount(&mut self, s: u32, t: u64) {
        let prog = Arc::clone(&self.prog);
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.cx.thr_moved).into_iter().partition(|(r, _)| prog.rels[prog.rels[*r].thr.unwrap()].stratum == s);
        self.cx.thr_moved = later.into_iter().collect();
        for (rel, key) in now {
            let c = prog.rels[rel].thr.unwrap();
            let n = self.cx.counts.get(&(rel, key.clone())).copied().unwrap_or(0);
            let mut cnt = key;
            cnt.push(0);
            let g = cnt.len() - 1;
            for k in 1..=n {
                cnt[g] = val::int(k);
                self.cx.emit(&prog, c, &cnt, t, &[FOLDED]);
            }
        }
    }

    /// The rows that derive again the lattice cells of layer `s` a change emptied: of each rule concluding one, the
    /// rows of a premise that names the cell's key, with that key.
    fn reseed_news(&mut self, s: u32) -> Vec<(u32, u32)> {
        let prog = Arc::clone(&self.prog);
        if !self.cx.reseed.iter().any(|(r, _)| prog.rels[*r].stratum == s) {
            return Vec::new();
        }
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.cx.reseed).into_iter().partition(|(r, _)| prog.rels[*r].stratum == s);
        self.cx.reseed = later.into_iter().collect();
        let mut out = Vec::new();
        for (ri, rule) in prog.rules.iter().enumerate().filter(|(_, r)| r.stratum == s) {
            if !now.iter().any(|(l, _)| *l == rule.head.rel) {
                continue;
            }
            let Some((j, at)) = crate::mesh::delta::names_key(&prog, ri) else { continue };
            let keys: crate::mesh::HashSet<Vec<Val>> = now.iter().filter(|(l, _)| *l == rule.head.rel).map(|(_, k)| at.iter().map(|&(c, _)| k[c]).collect()).collect();
            let B::Pos(a) = &rule.body[j] else { continue };
            let set = &self.cx.sets[a.rel];
            let mut k = vec![0; at.len()];
            for i in (0..set.n).filter(|&i| !set.superseded(i)) {
                let row = if set.w == 0 { &[][..] } else { set.row(i) };
                for (x, (_, p)) in k.iter_mut().zip(&at) {
                    *x = row[*p];
                }
                if keys.contains(&k) {
                    out.push((a.rel as u32 | RNEWS, i as u32));
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The rows of layer `s` change `e` took out and brought, of the relations a premise above reads loosely.
    fn tell_moved(&self, s: u32, e: u64) {
        let prog = &self.prog;
        if self.cx.threads < self.cx.peers {
            return;
        }
        for (r, _) in prog.loosed.iter().enumerate().filter(|&(r, &l)| l && prog.rels[r].stratum == s) {
            let set = &self.cx.sets[r];
            let went: Vec<Val> = self.cx.gone_rows.iter().filter(|g| g.0 as usize == r).flat_map(|g| set.row(g.1 as usize)).copied().collect();
            let came: Vec<Val> = (self.cx.epoch_n.get(r).copied().unwrap_or(0)..set.n).filter(|&i| !set.superseded(i)).flat_map(|i| set.row(i)).copied().collect();
            if went.is_empty() && came.is_empty() {
                continue;
            }
            let mut all = prog.swaps.lock().unwrap();
            if all.e != e {
                *all = Swaps { e, ..Default::default() };
            }
            let m = all.moved.entry(r).or_default();
            m[0].extend(went);
            m[1].extend(came);
        }
    }

    /// The trees whose edges change `e` moved below layer `s`, laid out again by the first worker to start a layer
    /// above them: the others wait for it, and nothing reads a tree meanwhile.
    fn trees_moved(&mut self, s: u32, e: u64) {
        let prog = Arc::clone(&self.prog);
        for (ti, d) in prog.trees.iter().enumerate() {
            if prog.rels[d.of].stratum >= s {
                continue;
            }
            read_all!(self.shards, g, sh);
            let tree = prog.tree_at(ti, &sh, Some(e));
            let mut done = tree.1.lock().unwrap();
            if *done >= e {
                continue;
            }
            *done = e;
            let st = prog.arrs[d.arr].store;
            let perm = &prog.stores[st].perm;
            let (pc, cc) = (perm.iter().position(|&x| x == 0).unwrap(), perm.iter().position(|&x| x == 1).unwrap());
            let (mut out, mut add) = (Vec::new(), Vec::new());
            for a in &sh {
                let (o, n) = a[st].changed(e);
                out.extend(o.iter().map(|r| (r[cc], r[pc])));
                add.extend(n.iter().map(|r| (r[cc], r[pc])));
            }
            if out.is_empty() && add.is_empty() {
                continue;
            }
            if out.iter().chain(&add).any(|&(c, p)| c == any() || p == any()) {
                crate::mesh::declined("an edge of a tree open at an end changed");
            }
            // SAFETY: every worker starts this layer only past this lock, and none reads the tree below it
            if let Err(why) = unsafe { tree.get_mut() }.update(e, &out, &add) {
                super::quit(2, format!("refused: the tree {} is broken: {why}", prog.rels[d.of].name));
            }
        }
    }

    /// The pairs of a closure a change took out and brought, this worker's share, as news of layer `s`: what read a
    /// pair that went and what a pair that came blocks may go (`add` false); what reads a pair that came and what one
    /// that went no longer blocks comes (`add`).
    fn pair_news(&self, s: u32, add: bool) -> Vec<(u32, u32)> {
        let prog = &self.prog;
        let e = self.cx.epoch;
        let mut news = Vec::new();
        for (ti, d) in prog.trees.iter().enumerate() {
            if prog.rels[d.of].stratum >= s {
                continue;
            }
            let Some(tree) = prog.trees[ti].ix.get().map(|x| x.get()).filter(|t| t.ov() == e) else { continue };
            let fires = |negs: bool| (if negs { &prog.rels[d.rel].negs } else { &prog.rels[d.rel].deltas }).iter().any(|&p| prog.rules[prog.plans[p].rule].stratum == s);
            let g = tree.gone.len();
            let mine = |i: &usize| i % self.cx.peers == self.cx.me;
            let r = d.rel as u32 | PNEWS;
            // the pairs that went, then those that came
            for (from, to, negs) in [(0, g, add), (g, g + tree.come.len(), !add)] {
                if fires(negs) {
                    news.extend((from..to).filter(mine).map(|i| (r | if negs { NNEWS } else { 0 }, i as u32)));
                }
            }
        }
        news
    }

    fn fire_empty(&mut self, rel: usize, key: &[Val], r: u64, broken: bool) {
        read_all!(self.shards, g, sh);
        fire_empty(&self.prog, &sh, &mut self.cx, rel, key, r, broken);
    }

    /// Put every row bound for round `r` or earlier into its arrangement.
    pub fn seal_upto(&mut self, r: u64) {
        while let Some(t) = [self.cx.inserts.keys().next(), self.cx.sent_in.keys().next()].into_iter().flatten().min().copied() {
            if t > r {
                break;
            }
            let recs = self.cx.inserts.remove(&t).unwrap_or_default();
            let mut mine = self.shards[self.cx.me].write().unwrap();
            put_in(&mut mine, &recs);
            for m in self.cx.sent_in.remove(&t).unwrap_or_default() {
                put_in(&mut mine, &m);
            }
            // (a buffer kept is one this round filled: the first round's, all the given facts, is not kept past the next)
            if recs.capacity() <= 4 * recs.len() && recs.capacity() > self.cx.spare_ins.capacity() {
                let mut recs = recs;
                recs.clear();
                self.cx.spare_ins = recs;
            }
            if epoch_of(t) == 0 {
                for &(st, at) in &self.join_stores {
                    let a = &mut mine[st];
                    joined_once(&mut a.pending, a.w, at);
                }
            }
            let t0 = std::time::Instant::now();
            for a in mine.iter_mut() {
                a.seal(t);
            }
            // (every worker is past the pass of its layer, which read the stores by their batches: `Lean`)
            let s = stratum_of(t);
            if epoch_of(t) == 0 && (t >> 8) & 0xffff_ffff > 0 && s > self.whole_to && !walled() && !crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) {
                for (st, a) in self.prog.stores.iter().zip(mine.iter_mut()) {
                    let of = self.prog.rels[st.rel].stratum as u64;
                    if of >= self.whole_to && of < s {
                        a.whole(t);
                    }
                }
                self.whole_to = s;
            }
            self.cx.stats.seal_ns += t0.elapsed().as_nanos() as u64;
        }
        // a row concluded in the round it was left unknown in is known, whichever came first
        if let Some(news) = self.cx.news.get_mut(&r) {
            let (sets, usets) = (&self.cx.sets, &self.cx.usets);
            news.retain(|&(rel, i)| rel & UNEWS == 0 || !sets[(rel & !UNEWS) as usize].contains(usets[(rel & !UNEWS) as usize].row(i as usize)));
            // a join's value the rest of its round added to is read by nothing: how it came is the workers' order
            if epoch_of(r) == 0 && !self.join_stores.is_empty() {
                let bare = |rel: u32| rel & (UNEWS | NNEWS | PNEWS | FNEWS | RNEWS) == 0;
                news.retain(|&(rel, i)| !bare(rel) || !matches!(sets[rel as usize].lat, Some(Order::Join(_))) || !sets[rel as usize].superseded(i as usize));
            }
        }
        // past the memory wall, this worker's columns made before it go to disk, by the worker itself
        if crate::mesh::spill::due(&mut self.cx.spill_seen) {
            let mut mine = self.shards[self.cx.me].write().unwrap();
            crate::mesh::spill::arrangements(&mut mine);
            drop(mine);
            crate::mesh::spill::sets(&mut self.cx.sets);
            crate::mesh::spill::dictionary();
        }
    }

    /// Meets the nesting wall where one of the news holds a term nested past it; each look, `nth`, takes other news.
    fn nested(&self, news: &[(u32, u32)], nth: u64) {
        let step = news.len() / NEST_NEWS + 1;
        let looked = || news.iter().skip(nth as usize % step).step_by(step).filter(|x| x.0 & (UNEWS | PNEWS) == 0).flat_map(|&(rel, i)| {
            let rel = (rel & !NNEWS & !FNEWS & !RNEWS) as usize;
            let set = &self.cx.sets[rel];
            let row = if set.w == 0 { &[] } else { set.row(i as usize) };
            row.iter().filter(|&&v| val::is_func(v)).map(move |&v| (rel, v))
        });
        let d = val::dict();
        if !d.nested_past(looked().map(|x| x.1).collect(), NEST_MOST) {
            return;
        }
        let Some((rel, v)) = looked().find(|x| d.nested_past(vec![x.1], NEST_MOST)) else { return };
        let name = d.name_of(v).unwrap_or_default();
        let by = || self.prog.rules.iter().filter(|x| x.head.args.iter().any(|t| wraps(t, name)));
        let rule = by().find(|x| x.head.rel == rel).or_else(|| by().next());
        let mut said = NEST_BY.lock().unwrap();
        if !NEST_WALL.swap(true, std::sync::atomic::Ordering::Relaxed) {
            NEST_STOPPED.store(true, std::sync::atomic::Ordering::Relaxed);
            *said = match rule {
                Some(x) => format!("rule {}", x.text.replacen(' ', ": ", 1)),
                None => format!("the rules of {}", self.prog.rels[rel].name),
            };
        }
    }

    /// The rows of layer `s` read as new before this round, whose `news` are these, let go where a set tells them by name.
    fn read_go(&mut self, s: u64, news: &[(u32, u32)]) {
        let mut first: Vec<usize> = self.cx.sets.iter().map(|x| x.n).collect();
        for &(rel, i) in self.cx.news.values().flatten().chain(news).filter(|x| x.0 & (UNEWS | PNEWS) == 0) {
            let f = &mut first[(rel & !NNEWS & !FNEWS & !RNEWS) as usize];
            *f = (*f).min(i as usize);
        }
        let prog = &self.prog;
        self.cx.sets.iter_mut().zip(first).zip(&prog.rels).filter(|(_, r)| r.stratum as u64 == s).for_each(|((set, i), _)| set.read_upto(i));
    }

    /// Round `r` starts: every new fact of it runs the plans it starts.
    /// Fires the round's news until the outboxes hold `OUT_CAP` words; true when news are left for another call.
    pub fn fire(&mut self, r: u64) -> bool {
        let Some(mut news) = self.cx.news.remove(&r) else { return false };
        if !self.cx.resumed {
            // the rows of a relation fired together, by their first value: the plans' reads of alike keys follow
            // each other while what they read is still at hand
            let first = |&(rel, i): &(u32, u32)| {
                // (a closure's pair a change moved is no row of a set)
                if rel & PNEWS != 0 {
                    return 0;
                }
                let r = (rel & !UNEWS & !NNEWS & !FNEWS & !RNEWS) as usize;
                let set = if rel & UNEWS != 0 { &self.cx.usets[r] } else { &self.cx.sets[r] };
                if set.w == 0 { 0 } else { set.row(i as usize)[0] }
            };
            let mut keyed: Vec<(u32, u64, u32)> = news.iter().map(|x| (x.0, first(x), x.1)).collect();
            keyed.sort_unstable();
            news.clear();
            news.extend(keyed.into_iter().map(|(rel, _, i)| (rel, i)));
        }
        let begins = !std::mem::replace(&mut self.cx.resumed, false);
        if begins {
            self.read_go(stratum_of(r), &news);
        }
        self.cx.stats.rounds += begins as u64;
        let prog = Arc::clone(&self.prog);
        if epoch_of(r) > 0 && phase(r) == OVER {
            let over = &self.cx.over_rows;
            if crate::mesh::resume::too_wide(over.len(), over.iter().filter(|x| prog.rec[x.0 as usize]).count(), self.cx.sets.iter().map(|s| s.n).sum()) {
                crate::mesh::declined(&format!("much of the world rests on what it takes out, {}", crate::mesh::resume::DEARER));
            }
        }
        let f = self.cx.stats.firings;
        crate::engine::STEPS_DONE.fetch_add(f.saturating_sub(self.cx.stats.said) as i64, std::sync::atomic::Ordering::Relaxed);
        self.cx.stats.said = f;
        let read = self.cx.stats.reads;
        crate::engine::READS_DONE.fetch_add(read.saturating_sub(self.cx.stats.read_said) as i64, std::sync::atomic::Ordering::Relaxed);
        self.cx.stats.read_said = read;
        if !trace() && !self.cx.stats.by_plan.is_empty() {
            let mut all = RULE_READS.lock().unwrap();
            all.resize(prog.rules.len(), 0);
            for (p, c) in self.cx.stats.by_plan.iter_mut().enumerate().filter(|x| *x.1 > 0) {
                all[prog.plans[p].rule] += std::mem::take(c);
            }
        }
        for (from, to) in [(&mut self.cx.stats.by_rel, &REL_ROWS), (&mut self.cx.stats.by_read, &REL_READS)] {
            if !from.is_empty() {
                let mut all = to.lock().unwrap();
                all.resize(prog.rels.len(), 0);
                for (r, c) in from.iter_mut().enumerate().filter(|x| *x.1 > 0) {
                    all[r] += std::mem::take(c);
                }
            }
        }
        let round = (r >> 8) & 0xffff_ffff;
        if begins && round >= NEST_EACH && round.is_multiple_of(NEST_EACH) {
            self.nested(&news, round / NEST_EACH);
        }
        // (a round that stopped to send goes on here with what is left of its news: it is said once)
        if self.cx.me == 0 && begins {
            let mut by = vec![0usize; prog.rels.len()];
            for (rel, _) in &news {
                by[(*rel & !UNEWS & !NNEWS & !PNEWS & !FNEWS & !RNEWS) as usize] += 1;
            }
            let mut top: Vec<(&str, usize)> = by.iter().enumerate().filter(|x| *x.1 > 0).map(|(r, &n)| (prog.rels[r].name.as_str(), n)).collect();
            top.sort_unstable_by_key(|x| std::cmp::Reverse(x.1));
            top.truncate(4);
            super::live::round(rule_layer(r), (r >> 8) & 0xffffffff);
            super::series::round(stratum_of(r), (r >> 8) & 0xffffffff, news.len(), &top, self.cx.stats.firings, self.cx.stats.reads);
        }
        if trace() && self.cx.me == 0 {
            let mut by: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            for (rel, _) in &news {
                *by.entry(if *rel & UNEWS != 0 { "?" } else { "" }.to_string() + &prog.rels[(*rel & !UNEWS & !NNEWS & !PNEWS & !FNEWS & !RNEWS) as usize].name).or_default() += 1;
            }
            let mut v: Vec<_> = by.into_iter().collect();
            v.sort_by_key(|x| std::cmp::Reverse(x.1));
            v.truncate(4);
            eprintln!("{:?} layer {} round {}: {} news {:?} firings {} reads {}", trace_start().elapsed(), stratum_of(r), (r >> 8) & 0xffffffff, news.len(), v, self.cx.stats.firings, self.cx.stats.reads);
            // a long layer: what it holds, once a minute at most
            static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let now = trace_start().elapsed().as_secs();
            if now >= LAST.load(std::sync::atomic::Ordering::Relaxed) + 60 {
                LAST.store(now, std::sync::atomic::Ordering::Relaxed);
                self.census(stratum_of(r));
                let by = &self.cx.stats.by_plan;
                let mut top: Vec<usize> = (0..by.len()).filter(|&i| by[i] > 0).collect();
                top.sort_by_key(|&i| std::cmp::Reverse(by[i]));
                for &i in top.iter().take(12) {
                    let pl = &self.prog.plans[i];
                    eprintln!("  so far looks {} plan {} from {:?}: {}", by[i], i, pl.src.as_ref().map(|x| &self.prog.rels[x.0].name), &self.prog.rules[pl.rule].text[..self.prog.rules[pl.rule].text.len().min(200)]);
                }
            }
            if std::env::var("MESH_UNK").is_ok() {
                for (rel, i) in news.iter().filter(|x| x.0 & UNEWS != 0).take(3) {
                    let rel = (rel & !UNEWS) as usize;
                    let mut t = prog.rels[rel].name.clone();
                    for v in self.cx.usets[rel].row(*i as usize) {
                        t.push(' ');
                        val::dict().show(*v, &mut t);
                    }
                    eprintln!("  ? {t}");
                }
            }
        }
        read_all!(self.shards, g, sh);
        let s = rule_layer(r) as u32;
        let mut slots = vec![0u64; 64];
        let mut row = Vec::new();
        let mut cand = Vec::new();
        let mut swaps: crate::mesh::HashMap<(usize, u64), Arc<Swapped>> = Default::default();
        let mut at = 0;
        self.cx.gathering = self.cx.gathers(&prog, r);
        while at < news.len() {
            if at.is_multiple_of(64) && walled() {
                break;
            }
            if at.is_multiple_of(64) && self.cx.out_words() > out_cap() {
                self.cx.news.insert(r, news.split_off(at));
                self.cx.resumed = true;
                break;
            }
            // (a round's rows lie apart: each is asked for some time before its turn)
            if let Some(&(rel, i)) = news.get(at + ROW_AHEAD).filter(|x| x.0 < RNEWS && !self.cx.took[x.0 as usize]) {
                if self.cx.sets[rel as usize].w > 0 {
                    prefetch(&self.cx.sets[rel as usize].row(i as usize)[0]);
                }
            }
            let (rel, i) = news[at];
            at += 1;
            let unknown = rel & UNEWS != 0;
            self.cx.negseed = rel & NNEWS != 0;
            let pair = rel & PNEWS != 0;
            let reseed = rel & RNEWS != 0;
            let fresh = rel & FNEWS != 0;
            let rel = (rel & !UNEWS & !NNEWS & !PNEWS & !FNEWS & !RNEWS) as usize;
            let plans = if self.cx.negseed { &prog.rels[rel].negs } else { &prog.rels[rel].deltas };
            if plans.is_empty() || self.cx.took[rel] && stratum_of(r) == prog.rels[rel].stratum as u64 {
                continue;
            }
            let si = rel * 2 + self.cx.negseed as usize;
            if self.starts[si].as_ref().is_none_or(|(at, _)| *at != s) {
                self.starts[si] = Some((s, Starts::new(&prog, plans, s)));
            }
            row.clear();
            if pair {
                let t = prog.rels[rel].tree.unwrap();
                let tree = prog.trees[t].ix.get().unwrap().get();
                let g = tree.gone.len();
                let (a, d) = if (i as usize) < g { tree.gone[i as usize] } else { tree.come[i as usize - g] };
                row.extend([a, d]);
            } else {
                row.extend_from_slice(if unknown { self.cx.usets[rel].row(i as usize) } else { self.cx.sets[rel].row(i as usize) });
            }
            if fresh {
                let ps: Vec<usize> = self.cx.fresh_plans.iter().copied().filter(|&p| prog.plans[p].src.as_ref().is_some_and(|x| x.0 == rel) && prog.rules[prog.plans[p].rule].stratum == s).collect();
                for p in ps {
                    let (_, src) = prog.plans[p].src.as_ref().unwrap();
                    if src.iter().zip(&row).all(|(m, v)| matches_known(m, *v, &mut slots)) {
                        self.cx.prem[prog.plans[p].src_at] = Prem::Row(row.as_ptr(), u32::MAX, rel as u32);
                        exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, r);
                    }
                }
                continue;
            }
            self.cx.unk = unknown as u32;
            self.cx.wd = if unknown { withdraws(&prog, rel, &row, r) } else { 0 };
            self.cx.wdp = self.cx.wd;
            self.cx.np = (unknown && !plain(&prog, rel, &row, r)) as u32;
            self.cx.pp = unknown as u32 - self.cx.np.max(self.cx.wd);
            self.cx.ulat.clear();
            self.cx.uread.clear();
            if unknown {
                self.cx.uread.push((rel, row.clone()));
            }
            let (sure, labs) = if unknown { row_labels(&prog, rel, &row) } else { (true, Vec::new()) };
            self.cx.ulabs = labs;
            if let Some((l, k)) = unknown.then(|| lat_of(&prog, rel)).flatten().filter(|&(_, k)| k <= row.len() && !row[..k].contains(&unk())) {
                self.cx.ulat.push((l, row[..k].to_vec()));
            }
            // a constant a known row does not have at the column its plans are told by: no plan of it matches
            self.starts[si].as_ref().unwrap().1.of(&row, !unknown && !prog.rels[rel].open, &mut cand);
            for &p in &cand {
                let plan = &prog.plans[p];
                // (a rule come has read the layers below as they stand now, what this change brought them with it; but what
                // no longer lets it say a row is told, where no derivations are kept and `hold` asks it for that row)
                let told = !prog.wit && phase(r) < ADD && brk!("rule_come_holds_what_a_fact_blocks" => false; true);
                if !told && !unknown && !reseed && prog.rels[rel].stratum < prog.rules[plan.rule].stratum && self.cx.fresh_plans.iter().any(|&f| prog.plans[f].rule == plan.rule) {
                    continue;
                }
                if unknown && phase(r) == UNK {
                    if prog.rels[rel].stratum < s {
                        if self.cx.said_whole.contains(&plan.rule) {
                            continue;
                        }
                    } else if meets_unknown(&prog, &prog.rules[plan.rule], plan.src_at) {
                        crate::mesh::declined("a recursion joins on a value not known");
                    }
                }
                if reseed && prog.rels[prog.rules[plan.rule].head.rel].lat.is_none() {
                    continue;
                }
                // the layer is told by `starts`; an aggregate's source in the first epoch is folded by group, not here
                if plan.agg_src && epoch_of(r) == 0 && !(prog.ds_linear && prog.ds.iter().any(|x| x.1 == rel)) {
                    continue;
                }
                let loose = if epoch_of(r) == 0 { 0 } else { loose_at(&prog, plan.rule, plan.src_at) };
                if loose != 0 && !unknown && !reseed && !self.cx.negseed && !plan.agg_src {
                    let sw = swaps.entry((rel, loose)).or_insert_with(|| swapped(&prog, &sh, rel, loose, epoch_of(r)));
                    if sw[(phase(r) >= ADD) as usize].contains(&fid(rel, &row)) {
                        continue;
                    }
                }
                let (_, src) = plan.src.as_ref().unwrap();
                let ok = if unknown {
                    src.iter().zip(&row).all(|(m, v)| matches_unk(m, *v, &mut slots))
                } else if prog.rels[rel].open {
                    bind(src, &row, &mut slots)
                } else {
                    src.iter().zip(&row).all(|(m, v)| matches_known(m, *v, &mut slots))
                };
                self.cx.unsure = (unknown && (!sure || src_cond(src, &row))) as u32;
                if ok && prog.rels[rel].open && !unknown {
                    if let Some(it) = instance(src, &row, &slots) {
                        self.cx.emit(&prog, rel, &it, r, &[AXIOM]);
                        continue;
                    }
                }
                if ok {
                    // a negated premise is named in no derivation
                    self.cx.prem[plan.src_at] = if self.cx.negseed || loose != 0 && going(r) {
                        Prem::None
                    } else if pair {
                        Prem::Pair(prog.rels[rel].tree.unwrap() as u32, row[0], row[1])
                    } else {
                        Prem::Row(row.as_ptr(), u32::MAX, rel as u32)
                    };
                    if prog.rels[rel].open && !unknown && row.contains(&any()) {
                        self.cx.open_src = Some((rel, row.clone(), open_places(src, &row)));
                    }
                    if unknown && prog.edges_on {
                        self.cx.usrc.push(crate::mesh::shrug::node(&prog, rel, &row));
                    }
                    // (a row of a change: the premise that finds the fewest rows of it first)
                    let p = match prog.ways.get(&p) {
                        Some(o) if epoch_of(r) > 0 && !unknown && !prog.rels[rel].open && self.cx.threads >= self.cx.peers => way(&prog, &sh, self.cx.peers, &slots, p, o),
                        _ => p,
                    };
                    exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, r);
                    self.cx.usrc.clear();
                    self.cx.open_src = None;
                }
            }
        }
        if std::mem::take(&mut self.cx.gathering) {
            self.cx.scatter(&prog, r);
        }
        self.cx.unk = 0;
        self.cx.wd = 0;
        self.cx.wdp = 0;
        self.cx.np = 0;
        self.cx.pp = 0;
        self.cx.ulat.clear();
        self.cx.uread.clear();
        self.cx.ulabs.clear();
        self.cx.unsure = 0;
        self.cx.negseed = false;
        if news.capacity() <= 4 * news.len() && news.capacity() > self.cx.spare_news.capacity() {
            news.clear();
            self.cx.spare_news = news;
        }
        self.cx.resumed
    }

    /// The rules that left out what the layers below `below` conclude (all for None): each a hole where its conclusion
    /// did not hold another way. Returns, at the end, those no layer is left to say.
    pub fn settle_wd(&mut self, below: Option<u64>, t: u64) -> Vec<Late> {
        let prog = Arc::clone(&self.prog);
        // (a relation nothing reads is kept in no order to look a row up by: judged by its rows once all are in)
        let by_rows = |r: usize, row: &[Val]| prog.rels[r].stores.is_empty() && !row.contains(&unk());
        let (now, later): (Vec<Late>, Vec<Late>) = std::mem::take(&mut self.cx.pending_wd).into_iter().partition(|(_, r, row)| below.is_none_or(|s| (prog.rels[*r].stratum as u64) < s && !by_rows(*r, row)));
        self.cx.pending_wd = later;
        if now.is_empty() {
            return Vec::new();
        }
        // (a rule that faulted says its fault alone, and so does a lattice's cell)
        let mut said = prog.faulted_rules.lock().unwrap().clone();
        let left: Vec<Late> = {
            read_all!(self.shards, g, sh);
            let known = |r: usize, row: &[Val]| !row.contains(&unk()) && known_in(&prog, &sh, self.cx.peers, r, row);
            now.into_iter().filter(|(a, r, row)| !said.contains(a) && !known(*r, row) && (by_rows(*r, row) || said.insert(*a))).collect()
        };
        let on = crate::mesh::shrug::on_a_hole(&prog, left.iter().map(|x| x.0).collect());
        let left = left.into_iter().filter(|x| (on.contains(&x.0) || prog.rels[x.1].lat.is_some()) && brk!("left_out_unsaid" => false; true));
        if below.is_none() {
            let left: Vec<Late> = left.collect();
            prog.cells_said.lock().unwrap().extend(left.iter().filter_map(|x| cell_of(&prog, x.0)).map(|(r, k)| (r, k, false)));
            return left;
        }
        self.cx.settling = true;
        for (a, _, _) in left {
            self.cx.hole_fact(&prog, a, "support_withdrawn", t);
        }
        self.cx.settling = false;
        Vec::new()
    }

    /// The `unknown(A)` notes of the layers below `s`: each A not concluded since.
    fn settle_meta(&mut self, s: u64, t: u64) {
        let prog = Arc::clone(&self.prog);
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.cx.pending_meta).into_iter().partition(|(r, _, _)| (prog.rels[*r].stratum as u64) < s);
        self.cx.pending_meta = later;
        let d = val::dict();
        for (rel, row, u) in now {
            if self.cx.sets[rel].contains(&row) {
                continue;
            }
            let name = prog.rels[rel].name.split('[').next().unwrap_or_default().trim_end_matches("@next");
            let a = if row.is_empty() { d.atom(name) } else { d.func(d.atom(name), &row) };
            self.cx.emit_unknown(&prog, u, &[a], t);
            if prog.edges_on {
                let n = crate::mesh::shrug::node(&prog, rel, &row);
                prog.edges.lock().unwrap().push((crate::mesh::shrug::node(&prog, u, &[a]), n));
            }
        }
    }

    /// The counts of the thresholds of the layers below `s` with members that may be there: the known count and each
    /// one more that may be.
    fn settle_thr(&mut self, s: u64, t: u64) {
        let prog = Arc::clone(&self.prog);
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.cx.pending_thr).into_iter().partition(|(r, _)| (prog.rels[*r].stratum as u64) < s);
        self.cx.pending_thr = later;
        for (rel, g) in now {
            let Some(c) = prog.rels[rel].thr else { continue };
            let n = self.cx.counts.get(&(rel, g.clone())).copied().unwrap_or(0);
            let u = self.cx.ucounts.get(&(rel, g.clone())).copied().unwrap_or(0);
            let many = self.cx.umany.contains(&(rel, g.clone()));
            for k in 1..=if many { 1 } else { u } {
                let mut cnt = g.clone();
                cnt.push(if many { unk() } else { val::int(n + k) });
                self.cx.emit_unknown(&prog, c, &cnt, t);
                self.cx.count_rests(&prog, rel, c, &cnt);
            }
        }
    }

    /// Layer `s` starts: its rules run over every fact there is.
    pub fn start(&mut self, s: u64, keep: &[bool], indexes: bool) {
        let t = time(s, 0, 0);
        self.seal_upto(t);
        let prog = Arc::clone(&self.prog);
        let mut kept = self.cx.again.clone().map_or_else(Vec::new, |a| a.layer(&prog, s, &mut self.cx));
        kept.iter().for_each(|&r| self.cx.took[r] = true);
        kept.retain(|&r| self.cx.gone[r].is_none());
        self.settle_wd(Some(s), t);
        self.settle_meta(s, t);
        self.settle_thr(s, t);
        if !self.prog.doms.is_empty() {
            let prog = Arc::clone(&self.prog);
            self.cx.sub_check(&prog, s, t);
        }
        self.let_go(s, keep, indexes);
        self.thin(s);
        prog.rels.iter().zip(&mut self.cx.sets).filter(|(r, _)| r.stratum as u64 + 1 == s).for_each(|(_, set)| set.settle());
        if trace() && self.cx.me == 0 {
            self.census(s);
        }
        if trace() && self.cx.me == 0 && !self.cx.stats.by_plan.is_empty() {
            let by = std::mem::replace(&mut self.cx.stats.by_plan, vec![0; self.prog.plans.len()]);
            let mut top: Vec<usize> = (0..by.len()).filter(|&i| by[i] > 0).collect();
            top.sort_by_key(|&i| std::cmp::Reverse(by[i]));
            for &i in top.iter().take(25) {
                let pl = &self.prog.plans[i];
                eprintln!("  looks {} plan {} from {:?}: {}", by[i], i, pl.src.as_ref().map(|x| &self.prog.rels[x.0].name), &self.prog.rules[pl.rule].text[..self.prog.rules[pl.rule].text.len().min(200)]);
            }
        }
        let prog = Arc::clone(&self.prog);
        self.fold(s, t);
        // a walked closure's facts were derived too: by its edge rule from a parent, by its step rule further up
        if let Some(db) = prog.derived_by.filter(|&db| prog.rels[db].stratum as u64 == s && self.cx.me == 0 && !prog.trees.is_empty()) {
            let d = val::dict();
            let mut out: Vec<[Val; 3]> = Vec::new();
            {
                read_all!(self.shards, g, sh);
                for (i, def) in prog.trees.iter().enumerate() {
                    let ix = prog.tree(i, &sh);
                    let name = &prog.rels[def.rel].name;
                    let (r, book) = val::book_of(name);
                    let (edge, step) = (d.atom(&def.edge), d.atom(&def.step));
                    ix.each(None, None, None, |a, x| {
                        let list = d.list(&[a, x]);
                        out.push([d.func(d.atom("$fact"), &[d.atom(r), d.atom(book), list]), if ix.parent(x) == Some(a) { edge } else { step }, val::int(tick())]);
                    });
                }
            }
            for row in out {
                self.cx.emit(&prog, db, &row, t, &[AXIOM]);
            }
        }
        if let Some(pf) = self.cx.stats.prof.as_deref_mut() {
            pf.whole = true;
        }
        // a first pass reads what the layer started with: a row another first pass derives comes in as new
        let mut ns: Vec<usize> = self.cx.sets.iter().enumerate().map(|(r, x)| Lean::of(&self.lean, &prog, r, s).map_or(x.n, |l| l.n)).collect();
        let mut us: Vec<usize> = self.cx.usets.iter().map(|x| x.n).collect();
        // (one that a worker ahead of this one derived and sent has come already: read here too, before what is said of
        // it can be, it named one hole more by chance)
        for &(rel, i) in self.cx.news.get(&next_round(t)).into_iter().flatten() {
            if rel & (NNEWS | PNEWS | FNEWS | RNEWS) != 0 {
                continue;
            }
            let r = (rel & !UNEWS) as usize;
            if prog.rels[r].stratum as u64 == s && prog.rels[r].lat.is_none() {
                let n = if rel & UNEWS != 0 { &mut us[r] } else { &mut ns[r] };
                *n = (*n).min(i as usize);
            }
        }
        self.cx.pass = Some(Pass { s, at: 0, i: 0, u: 0, ns, us, kept, k: 0, picks: Picks::default() });
    }

    /// Each second a worker says how many rows of each relation it holds, and every five the series is told the most
    /// held by all of them: in a round of minutes too.
    fn say_held(&mut self, layer: u64) {
        if self.cx.stats.told.is_some_and(|t| t.elapsed().as_secs() < 1) || crate::mesh::INNER.load(std::sync::atomic::Ordering::Relaxed) > 0 {
            return;
        }
        self.cx.stats.told = Some(std::time::Instant::now());
        static HELD: std::sync::Mutex<Vec<Vec<usize>>> = std::sync::Mutex::new(Vec::new());
        let mut by = HELD.lock().unwrap();
        by.resize(self.cx.peers, Vec::new());
        by[self.cx.me] = self.cx.sets.iter().map(|x| x.n).collect();
        if self.cx.me == 0 {
            let all = |r: usize| by.iter().filter_map(|w| w.get(r)).sum::<usize>();
            let mut top: Vec<(&str, usize)> = self.prog.rels.iter().enumerate().map(|(r, x)| (x.name.as_str(), all(r))).filter(|x| x.1 > 0).collect();
            top.sort_unstable_by_key(|x| std::cmp::Reverse(x.1));
            top.truncate(20);
            super::series::held(layer, &top);
        }
    }

    /// Goes on with the layer's first pass until the outboxes hold `OUT_CAP` words; true when it is not done.
    pub fn pass(&mut self) -> bool {
        let Some(c) = self.cx.pass.take() else { return false };
        let (prog, t) = (Arc::clone(&self.prog), time(c.s, 0, 0));
        self.cx.gathering = self.cx.gathers(&prog, t);
        let more = self.pass_on(c);
        if std::mem::take(&mut self.cx.gathering) {
            self.cx.scatter(&prog, t);
        }
        more
    }

    fn pass_on(&mut self, mut c: Pass) -> bool {
        self.say_held(c.s);
        let prog = Arc::clone(&self.prog);
        read_all!(self.shards, g, sh);
        let mut slots = vec![0u64; 64];
        let mut row = Vec::new();
        let t = time(c.s, 0, 0);
        let naive = &prog.naive[c.s as usize];
        let mut n = 0u32;
        while let Some(&r) = c.kept.last() {
            let img = Arc::clone(&self.cx.again.as_ref().expect("a kept world gave it").img);
            let w = prog.rels[r].arity;
            let none: [&[Val]; 1] = [&[]];
            let rows = img.at(r);
            let at = c.k;
            // (what a row taken stands on is not told: a change that breaks any derivation of it looks for another)
            self.cx.stands_on = 0;
            for (i, row) in rows.chunks(w.max(1)).chain(none.into_iter().filter(|_| w == 0 && img.rows_at(r) > 0)).enumerate().skip(at) {
                if i.is_multiple_of(1024) && self.cx.out_words() > out_cap() && i > at {
                    c.k = i;
                    self.cx.pass = Some(c);
                    return true;
                }
                if fact_owner(&prog, r, row, self.cx.peers) == self.cx.me {
                    self.cx.derive(&prog, r, row, t, &[AXIOM], false);
                }
            }
            c.kept.pop();
            c.k = 0;
        }
        let mut picked: Option<(usize, Option<((usize, usize), Val)>)> = None;
        let mut buf = [0; WIDE];
        while c.at < naive.len() {
            n += 1;
            // (a world a wall stopped derives nothing more: a later layer's pass would only read its sets back from disk)
            if n.is_multiple_of(64) && stopped() {
                return false;
            }
            if n.is_multiple_of(64) && self.cx.out_words() > out_cap() {
                self.cx.pass = Some(c);
                return true;
            }
            let p = naive[c.at];
            let plan = &prog.plans[p];
            if self.cx.took[prog.rules[plan.rule].head.rel] {
                c.at += 1;
                continue;
            }
            // what layer 0 starts from comes in as new in its first round
            let Some((rel, src)) = plan.src.as_ref().filter(|_| c.s != 0).map(|(r, x)| (*r, x)) else {
                if plan.src.is_none() && self.cx.me == 0 {
                    exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, t);
                }
                c.at += 1;
                continue;
            };
            if picked.is_none_or(|(at, _)| at != c.at) {
                picked = Some((c.at, match Lean::of(&self.lean, &prog, rel, c.s) {
                    Some(l) => c.picks.of(&prog, naive, rel, src, c.ns[rel], |i, j| l.cell(&sh, i, j)),
                    None => c.picks.of(&prog, naive, rel, src, c.ns[rel], |i, j| self.cx.sets[rel].row(i)[j]),
                }));
            }
            // (`c.i` counts the rows picked, where the plan's constant picks them)
            let list = picked.and_then(|(_, k)| k).map(|(k, v)| &c.picks.rows[&k][&v]);
            let nth = |i: usize| list.map_or((i < c.ns[rel]).then_some(i), |l| l.get(i).map(|&i| i as usize));
            if let Some(i) = nth(c.i) {
                row.clear();
                match Lean::of(&self.lean, &prog, rel, c.s) {
                    Some(l) => {
                        row.resize(l.perm.len(), 0);
                        l.perm.iter().zip(l.row(&sh, i, &mut buf)).for_each(|(&c, &v)| row[c] = v);
                    }
                    None => row.extend_from_slice(self.cx.sets[rel].row(i)),
                }
                c.i += 1;
                if bind(src, &row, &mut slots) {
                    if prog.rels[rel].open {
                        if let Some(it) = instance(src, &row, &slots) {
                            self.cx.emit(&prog, rel, &it, t, &[AXIOM]);
                            continue;
                        }
                    }
                    self.cx.prem[plan.src_at] = Prem::Row(row.as_ptr(), u32::MAX, rel as u32);
                    if prog.rels[rel].open && row.contains(&any()) {
                        self.cx.open_src = Some((rel, row.clone(), open_places(src, &row)));
                    }
                    exec(&prog, &sh, &mut self.cx, p, 0, &mut slots, t);
                    self.cx.open_src = None;
                }
                continue;
            }
            if c.u < c.us[rel] {
                row.clear();
                row.extend_from_slice(self.cx.usets[rel].row(c.u));
                c.u += 1;
                // (of the layer's own a row known since starts it as news)
                if prog.rels[rel].stratum as u64 != c.s && self.cx.sets[rel].contains(&row) {
                    continue;
                }
                start_unknown(&prog, &sh, &mut self.cx, p, &row, &mut slots, t);
                continue;
            }
            c.at += 1;
            c.i = 0;
            c.u = 0;
        }
        if let Some(pf) = self.cx.stats.prof.as_deref_mut() {
            pf.whole = false;
        }
        false
    }

    /// The rows of every relation no layer from `s` on reads, but for those `keep` names: their census is kept.
    /// Under MESH_TRACE, as layer `s` starts: what this worker's share holds, the widest relations first.
    fn census(&self, s: u64) {
        let prog = &self.prog;
        let mut by: Vec<(usize, usize, usize)> = (0..prog.rels.len()).map(|r| (0, 0, r)).collect();
        for (r, set) in self.cx.sets.iter().enumerate() {
            let (a, b) = set.bytes();
            by[r].0 += a + b;
        }
        // (an index: its bytes, the store, and the last layer that reads it)
        let mut indexes: Vec<(usize, usize, u32)> = Vec::new();
        let mut places = 0;
        {
            let sh = self.shards[self.cx.me].read().unwrap();
            for (i, a) in sh.iter().enumerate() {
                if let Some(st) = prog.stores.get(i) {
                    let ((x, y), z) = (a.bytes(), a.places_bytes());
                    by[st.rel].1 += x + y + z;
                    places += z;
                    if x + y + z > 0 {
                        let last = if self.cx.epoch > 0 { self.change_reads[i] } else { self.store_read[i].unwrap_or(prog.rels[st.rel].last_read) };
                        indexes.push((x + y + z, i, last));
                    }
                }
            }
        }
        let tot: usize = by.iter().map(|b| b.0 + b.1).sum();
        let rss = std::fs::read_to_string("/proc/self/status").ok().and_then(|t| t.lines().find(|l| l.starts_with("VmRSS:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())).unwrap_or(0) >> 10;
        by.sort_by_key(|b| std::cmp::Reverse(b.0 + b.1));
        let (used, spilled) = (crate::engine::MEMORY_USED.load(std::sync::atomic::Ordering::Relaxed) >> 20, crate::engine::SPILL_HELD.load(std::sync::atomic::Ordering::Relaxed) >> 20);
        let mut heap = [0usize; 4];
        for set in &self.cx.sets {
            let (a, b) = set.heap();
            heap[0] += a;
            heap[1] += b;
        }
        for a in self.shards[self.cx.me].read().unwrap().iter() {
            let (x, y) = a.heap();
            heap[2] += x;
            heap[3] += y;
        }
        let (hot, _) = crate::mesh::val::dict().len();
        eprintln!("{:?} census layer {s}: rss {rss} MB, measured {used} MB, spilled {spilled} MB, worker 0 holds {} MB; in its heap: set columns {} tables {}, batch rows {} indexes {} MB, places of kept rows {} MB (every worker's); dictionary {hot} values in the heap", trace_start().elapsed(), tot >> 20, heap[0] >> 20, heap[1] >> 20, heap[2] >> 20, heap[3] >> 20, places >> 20);
        // by what the bytes are, wherever they lie: of relations no layer from here on concludes, and of the rest
        let mut kinds = [[0usize; 7]; 2];
        let mut add = |rel: usize, from: usize, ks: &[usize]| ks.iter().enumerate().for_each(|(i, k)| kinds[(prog.rels[rel].stratum as u64 >= s) as usize][from + i] += k);
        self.cx.sets.iter().enumerate().for_each(|(r, set)| add(r, 0, &set.kinds()));
        self.shards[self.cx.me].read().unwrap().iter().enumerate().filter_map(|(i, a)| Some((prog.stores.get(i)?.rel, a))).for_each(|(r, a)| add(r, 3, &a.kinds()));
        let (warm, cold) = val::dict().bytes();
        for (what, k) in ["done", "running"].iter().zip(kinds.map(|k| k.map(|b| b >> 20))) {
            eprintln!("    kinds, {what}: rows {} derivations {} places {} arranged {} indexes {} filters {} waiting {} MB", k[0], k[1], k[2], k[3], k[4], k[5], k[6]);
        }
        eprintln!("    kinds, dictionary: {} MB in the heap, {} MB on disk; whatever it is of, {} MB asked for of the allocator, on disk or not", warm >> 20, cold >> 20, crate::engine::HEAP_LIVE.load(std::sync::atomic::Ordering::Relaxed) >> 20);
        indexes.sort_unstable_by_key(|x| std::cmp::Reverse(x.0));
        for &(n, st, last) in indexes.iter().take(8).filter(|x| x.0 >= 1 << 20) {
            let s = &prog.stores[st];
            eprintln!("    index {} MB: {} by {:?} of {:?}, last read in layer {last}", n >> 20, prog.rels[s.rel].name, s.ks, s.perm);
        }
        for b in by.iter().take(8).filter(|b| b.0 + b.1 > 0) {
            let set = &self.cx.sets[b.2];
            eprintln!("    {} MB set {} MB arr {} rows {} layer {}: {}", (b.0 + b.1) >> 20, b.0 >> 20, b.1 >> 20, set.rows.len() / set.w.max(1), prog.rels[b.2].stratum, prog.rels[b.2].name);
            // a wide one: per column, how many values and the commonest
            if set.w > 0 && !set.told_by_name() && set.rows.len() / set.w >= 1 << 20 && std::env::var_os("MESH_CENSUS_COLS").is_some() {
                for c in 0..set.w {
                    let mut n: crate::mesh::HashMap<Val, u32> = Default::default();
                    for row in (0..set.n).map(|i| set.row(i)) {
                        *n.entry(row[c]).or_default() += 1;
                    }
                    let mut top: Vec<(u32, Val)> = n.iter().map(|(v, k)| (*k, *v)).collect();
                    top.sort_by_key(|x| std::cmp::Reverse(x.0));
                    let mut t = String::new();
                    for (k, v) in top.iter().take(4) {
                        let mut s = String::new();
                        val::dict().show(*v, &mut s);
                        t.push_str(&format!(" {k}x {}", &s[..s.len().min(60)]));
                    }
                    eprintln!("      col {c}: {} values;{t}", n.len());
                }
            }
        }
    }

    /// Where the memory fills as layer `s` of a change starts, at `t`: as many of the places of the kept rows go as make
    /// room, and where they do not, the tables of what the layers below conclude. The first worker here says which.
    fn let_read_go(&mut self, s: u32, t: u64) {
        let prog = Arc::clone(&self.prog);
        let (go, tables) = {
            let mut said = prog.let_go.lock().unwrap();
            if said.at != t {
                self.to_let_go(s, t, &mut said);
            }
            (said.stores.clone(), said.tables)
        };
        if !go.is_empty() {
            let mut mine = self.shards[self.cx.me].write().unwrap();
            for st in go {
                mine[st].let_places_go();
                self.cx.sets[prog.stores[st].rel].stand_beside(st, mine[st].late().unwrap(), epoch_of(t));
            }
        }
        if tables {
            prog.rels.iter().zip(&mut self.cx.sets).filter(|(r, _)| r.stratum < s).for_each(|(_, set)| set.let_table_go());
        }
    }

    /// The places no layer from `s` on reads and those no change asked since the one before; the longest unasked first,
    /// then those the next change comes to last.
    fn to_let_go(&self, s: u32, t: u64, said: &mut LetGo) {
        use crate::engine::{MEMORY_LIMIT, MEMORY_USED};
        let used = MEMORY_USED.load(std::sync::atomic::Ordering::Relaxed);
        // (what went is not seen to have gone before the memory is next looked at)
        let gone = if said.used == used { said.gone } else { 0 };
        *said = LetGo { at: t, used, gone, ..Default::default() };
        // (places are not moved to disk but laid out again by the next change, the dearest of all it does: they stay longer
        // than what the spill moves)
        let sixteenth = MEMORY_LIMIT.load(std::sync::atomic::Ordering::Relaxed) / 16;
        let over = used - gone as i64 - sixteenth * 11;
        if sixteenth == 0 || used < sixteenth * 12 || over <= 0 {
            return;
        }
        let mine = self.shards[self.cx.me].read().unwrap();
        let past = |a: &(usize, &Arrangement)| self.change_reads.get(a.0).is_some_and(|&l| l < s) || (a.1.places_used() as u64) + 1 < epoch_of(t);
        let mut of: Vec<_> = mine.iter().enumerate().filter(|a| a.1.places_bytes() > 0 && past(a)).map(|(st, a)| (a.places_used(), std::cmp::Reverse(self.change_reads.get(st).copied()), st, a.places_bytes())).collect();
        of.sort_unstable();
        let mut room = 0;
        for (_, _, st, bytes) in of {
            if room as i64 >= over {
                break;
            }
            room += bytes;
            said.stores.push(st);
        }
        said.gone += room;
        said.tables = (room as i64) < over;
    }

    /// THE SETS TOLD BY NAME. A row of a relation lies in its set, as it came, and in each of its stores, by the key each
    /// is read by. The set's copy is read as new, once; after that it only says that the row is held, which its name does
    /// (`Set::by_name`), and a later layer's first pass reads one of the stores (`Lean`). So a set lets each row go once it
    /// was read. One asked for after the run, `keep`, is made again of that store then, where the run is one that hands
    /// its sets on (`back`). Not where the rows are asked for otherwise: a derivation kept, an order lattice's cells, a
    /// relation walked as a tree or open at a place, a promise judged by them.
    pub fn by_name(&mut self, keep: &[bool], back: bool) {
        let prog = Arc::clone(&self.prog);
        // (an aggregate over cells of the data and a dominance read the sets)
        if prog.wit || !prog.ds.is_empty() || !prog.doms.is_empty() || PROCS.load(std::sync::atomic::Ordering::Relaxed) > 1 {
            return;
        }
        let promised = |r: &crate::mesh::plan::Rel| crate::mesh::world::PROMISES.get().is_some_and(|ps| ps.iter().any(|p| p.of(&r.name, r.arity)));
        for (r, rel) in prog.rels.iter().enumerate() {
            let walked = rel.tree.is_some() || prog.trees.iter().any(|t| t.of == r) || prog.thrs.iter().any(|t| t.cnt == r);
            if keep[r] && (!back || rel.arity == 1) || rel.arity == 0 || rel.open || rel.lat.is_some() || walked || prog.hole == Some(r) || promised(rel) {
                continue;
            }
            // the store that is read the longest: every worker takes the same
            let last = |st: usize| self.store_read[st].unwrap_or(u32::MAX);
            let from = rel.stores.iter().copied().filter(|&st| prog.stores[st].ks[0] > 0 && last(st) > rel.stratum).max_by_key(|&st| (last(st), std::cmp::Reverse(st)));
            if let Some(st) = from.filter(|_| keep[r] || rel.last_read > rel.stratum) {
                self.store_read[st] = None;
            }
            if from.is_some() || !keep[r] && rel.last_read <= rel.stratum {
                // (a row of one column is no longer than its name: such a set lets its rows go once they are all there)
                if rel.arity > 1 {
                    let told = keep[r] && prog.stands.get(r).is_some_and(|&x| x);
                    self.cx.sets[r] = if told { Set::by_name_told(rel.arity) } else { Set::by_name(rel.arity) };
                }
                self.lean[r] = Some(Lean { store: from.unwrap_or(0), back: keep[r], ..Default::default() });
            }
        }
    }

    /// The relations whose sets are made again of a store after the run, each with it; what came last put in it.
    pub fn told_back(&mut self) -> Vec<(usize, usize)> {
        let back: Vec<_> = self.lean.iter().enumerate().filter_map(|(r, l)| l.as_ref().filter(|l| l.back).map(|l| (r, l.store))).collect();
        if !back.is_empty() {
            self.seal_upto(u64::MAX);
        }
        back
    }

    /// The relations the layer before `s` ended let their sets' rows go, and are read from their stores.
    fn thin(&mut self, s: u64) {
        let prog = Arc::clone(&self.prog);
        read_all!(self.shards, g, sh);
        // (a store made one batch since is read by the places it has now)
        for l in self.lean.iter_mut().flatten().filter(|l| l.starts.windows(2).any(|x| x[0].1 == x[1].1)) {
            *l = Lean { back: l.back, ..Lean::new(l.store, &prog.stores[l.store].perm, &sh, self.cx.me) };
        }
        for (r, rel) in prog.rels.iter().enumerate().filter(|(_, rel)| rel.stratum as u64 + 1 == s) {
            if let Some(l) = self.lean[r].as_mut().filter(|_| self.cx.gone[r].is_none()) {
                if !l.back {
                    self.cx.gone[r] = Some(self.cx.sets[r].census());
                }
                self.cx.sets[r].read_all(self.cx.usets[r].n > 0 || prog.unk_rows[r].load(std::sync::atomic::Ordering::Relaxed));
                if rel.last_read as u64 >= s {
                    *l = Lean { back: l.back, ..Lean::new(l.store, &prog.stores[l.store].perm, &sh, self.cx.me) };
                }
            }
        }
    }

    /// What no later layer reads: a relation whole, or, where its rows are kept, its `indexes`.
    fn let_go(&mut self, s: u64, keep: &[bool], indexes: bool) {
        let prog = Arc::clone(&self.prog);
        let mut mine = None;
        for (st, _) in self.store_read.iter().enumerate().filter(|(_, l)| l.is_some_and(|l| l as u64 + 1 == s)) {
            let rel = prog.stores[st].rel;
            // (where a row of it is unknown, whether it is known is asked of its first store)
            let asked = prog.rels[rel].stores.first() == Some(&st) && prog.unk_rows[rel].load(std::sync::atomic::Ordering::Relaxed);
            if (indexes || !keep[rel]) && !asked {
                let mine = mine.get_or_insert_with(|| self.shards[self.cx.me].write().unwrap());
                mine[st] = Arrangement::new(prog.rels[rel].arity, prog.stores[st].ks.clone());
            }
        }
        for (r, rel) in prog.rels.iter().enumerate() {
            // (every worker asks, as it starts the layer after it, whether a row left unknown is known)
            let asked = prog.unk_rows[r].load(std::sync::atomic::Ordering::Relaxed);
            let last = (rel.last_read as u64).max(if asked { rel.stratum as u64 + 1 } else { 0 });
            if last < s && !keep[r] && self.lean[r].take().is_some() {
                let mine = mine.get_or_insert_with(|| self.shards[self.cx.me].write().unwrap());
                for &st in &rel.stores {
                    mine[st] = Arrangement::new(rel.arity, prog.stores[st].ks.clone());
                }
            }
            if last >= s || rel.open || self.cx.gone[r].is_some() || rel.tree.is_some() || prog.trees.iter().any(|t| t.of == r) {
                continue;
            }
            if keep[r] {
                if indexes && last + 1 == s {
                    let mine = mine.get_or_insert_with(|| self.shards[self.cx.me].write().unwrap());
                    let back = self.lean[r].as_ref().map(|l| l.store);
                    for &st in &rel.stores {
                        if back == Some(st) {
                            mine[st].rows_alone();
                        } else {
                            mine[st] = Arrangement::new(rel.arity, prog.stores[st].ks.clone());
                        }
                    }
                }
                continue;
            }
            promise_rows(&rel.name, rel.arity, r, &self.cx.sets[r], self.cx.peers);
            let mine = mine.get_or_insert_with(|| self.shards[self.cx.me].write().unwrap());
            for &st in &rel.stores {
                mine[st] = Arrangement::new(rel.arity, prog.stores[st].ks.clone());
            }
            self.cx.gone[r] = Some(self.cx.sets[r].census());
            // a witnessed world keeps every fact a why may name
            if !prog.wit {
                self.cx.sets[r] = Set::new(rel.arity);
            }
        }
        drop(mine);
        // what is only kept (for the questions to come, and the edits) goes to disk before the wall is met
        if crate::mesh::spill::warm() {
            for (r, rel) in prog.rels.iter().enumerate().filter(|(_, rel)| (rel.stratum as u64) < s && !rel.open) {
                let unread = (rel.last_read as u64) < s && rel.tree.is_none() && !prog.trees.iter().any(|t| t.of == r);
                crate::mesh::spill::cool(&mut self.cx.sets[r], unread);
            }
        }
    }

    /// The aggregates whose value is of layer `s`: each worker folds the groups its share of the members holds.
    /// In a change the groups it moved, their values where what is known settles and what is left unknown of them apart, as
    /// the layer says it.
    fn fold(&mut self, s: u64, t: u64) {
        let prog = Arc::clone(&self.prog);
        let apart = epoch_of(t) > 0 && says_unknown(t);
        if apart && !prog.aggs.iter().any(|ag| prog.rels[ag.into].stratum as u64 == s && self.folds_unknown(ag)) {
            return;
        }
        let refold = (epoch_of(t) > 0 && !apart).then(|| std::mem::take(&mut self.cx.refold));
        // a dominance body's premises are done below the relation it compares: read whole as its layer starts
        for &(l, b) in &prog.dom_reads {
            if prog.rels[l].stratum as u64 != s {
                continue;
            }
            read_all!(self.shards, g_d, sh_d);
            let set = self.cx.dom_rows.entry(prog.rels[b].name.clone()).or_default();
            if let Some(&st) = prog.rels[b].stores.first() {
                let perm = &prog.stores[st].perm;
                for sh in &sh_d {
                    sh[st].look(0, &[], Ver::All, 0, |row| {
                        let mut r = vec![0; row.len()];
                        for (j, &c) in perm.iter().enumerate() {
                            r[c] = row[j];
                        }
                        set.insert(r);
                    });
                }
            }
            // and what a hole left unknown in it, natural order
            let us = ustore(&prog, b);
            let mut unknown = crate::mesh::HashSet::default();
            for sh in &sh_d {
                sh[us].look(0, &[], Ver::All, 0, |row| {
                    unknown.insert(row.to_vec());
                });
            }
            if !unknown.is_empty() {
                self.cx.dom_rows.entry(format!("?{}", prog.rels[b].name)).or_default().extend(unknown);
            }
        }
        for &l in prog.doms.keys() {
            if prog.rels[l].stratum as u64 <= s {
                self.cx.dom_ready.insert(l);
            }
        }
        let waiting: Vec<_> = std::mem::take(&mut self.cx.dom_wait);
        for (rel, row, cur, wit) in waiting {
            if self.cx.dom_ready.contains(&rel) {
                self.cx.derive(&prog, rel, &row, cur, &wit, false);
            } else {
                self.cx.dom_wait.push((rel, row, cur, wit));
            }
        }
        let mut out: Vec<(usize, Vec<Val>)> = Vec::new();
        let mut holes: Vec<(usize, Vec<Val>, &str)> = Vec::new();
        // the groups an unknown not plain holed
        let mut np_keys: crate::mesh::HashSet<(usize, Vec<Val>)> = crate::mesh::HashSet::default();
        // per hole, the unknown members it rests on
        let mut srcs: crate::mesh::HashMap<(usize, Vec<Val>), Vec<Val>> = crate::mesh::HashMap::default();
        let mut named: crate::mesh::HashSet<Val> = crate::mesh::HashSet::default();
        // a group's value as a table over labels, a group whose regions were too many, a group a member makes
        let mut hole_val: crate::mesh::HashMap<(usize, Vec<Val>), Val> = crate::mesh::HashMap::default();
        let mut capped: Vec<(usize, Vec<Val>, i64)> = Vec::new();
        let mut newrows: Vec<(usize, Vec<Val>, Val, bool)> = Vec::new();
        // where the cells are told: a group its fold finds, which no premise of the rule asks by its key
        let found = |ai: usize, k: &[Val]| prog.asked_cells && prog.aggs[ai].share.is_none() && !prog.looks_up(ai) && !k.iter().any(|&v| crate::mesh::label::wild(v) || v == unk());
        {
            read_all!(self.shards, g_h, sh_h);
            if let Some(&st) = prog.hole.and_then(|h| prog.rels[h].stores.first()) {
                let c0 = prog.stores[st].perm.iter().position(|&c| c == 0).unwrap_or(0);
                let unsaid = prog.stale_holes.lock().unwrap();
                for sh in &sh_h {
                    sh[st].look(0, &[], Ver::All, 0, |r| {
                        if !unsaid.contains(&[r[c0], r[1 - c0]]) {
                            named.insert(r[c0]);
                        }
                    });
                }
            }
        }
        {
            read_all!(self.shards, g_all, sh_all);
            let mine = self.shards[self.cx.me].read().unwrap();
            for (ai, ag) in prog.aggs.iter().enumerate() {
                if prog.rels[ag.into].stratum as u64 != s || self.cx.took[ag.into] || apart && !self.folds_unknown(ag) {
                    continue;
                }
                let store = &prog.stores[prog.arrs[ag.arr].store];
                let a = &mine[prog.arrs[ag.arr].store];
                let w = a.w;
                let g = ag.group;
                // where each column of `of` is in the store's order
                let mut at = vec![0; w];
                for (i, &c) in store.perm.iter().enumerate() {
                    at[c] = i;
                }
                let boolean = ag.op == "or" || ag.op == "and";
                let join = crate::mesh::join::Join::of(&ag.op);
                let mut joins: crate::mesh::HashMap<Vec<Val>, Val> = crate::mesh::HashMap::default();
                let mut fronts: crate::mesh::HashMap<Vec<Val>, Vec<Vec<Val>>> = crate::mesh::HashMap::default();
                let d = val::dict();
                let tru = d.atom("true");
                let mut acc: crate::mesh::HashMap<Vec<Val>, (i128, Option<i64>)> = crate::mesh::HashMap::default();
                let mut bad: crate::mesh::HashMap<Vec<Val>, &str> = crate::mesh::HashMap::default();
                // the holistic ones: a group's parameter and its members' values
                let mut xs: crate::mesh::HashMap<Vec<Val>, (i64, Vec<i64>)> = crate::mesh::HashMap::default();
                let mut tups: crate::mesh::HashMap<Vec<Val>, (Vec<RankKey>, Vec<Vec<RankKey>>)> = crate::mesh::HashMap::default();
                // per group, the members a hole left unknown that could be in it
                let mut poss: crate::mesh::HashMap<Vec<Val>, Vec<Vec<Val>>> = crate::mesh::HashMap::default();
                // the members whose group is open at a labeled place, and the groups the regions decided
                let mut newg: Vec<Vec<Val>> = Vec::new();
                let mut only: crate::mesh::HashMap<Vec<Val>, Vec<Vec<Val>>> = crate::mesh::HashMap::default();
                let mut decided: crate::mesh::HashMap<Vec<Val>, Val> = crate::mesh::HashMap::default();
                {
                    let mut member = |srow: &[Val]| {
                        let row: Vec<Val> = if w == 0 { Vec::new() } else { at.iter().map(|&i| srow[i]).collect() };
                        let key = row[..g].to_vec();
                        let e = acc.entry(key.clone()).or_insert((0, None));
                        if ag.op == "dom" {
                            fronts.entry(key).or_default().push(row);
                            return;
                        }
                        if let Some(j) = join {
                            let v = match joins.get(&key) {
                                None => crate::mesh::join::value(j, row[g]),
                                Some(o) => crate::mesh::join::join(j, *o, row[g]),
                            };
                            match v {
                                Some(v) => {
                                    joins.insert(key, v);
                                }
                                None => {
                                    bad.insert(key, "agg_type_error");
                                }
                            }
                            return;
                        }
                        if !ag.desc.is_empty() {
                            let n = ag.desc.len();
                            match (rank_key(&row[g..g + n]), rank_key(&row[g + n..g + 2 * n])) {
                                (Some(sj), Some(k)) => tups.entry(key).or_insert((sj, Vec::new())).1.push(k),
                                _ => {
                                    bad.insert(key, "agg_type_error");
                                }
                            }
                            return;
                        }
                        match ag.op.as_str() {
                            "count" => e.0 += 1,
                            "median" | "quantile" | "rank" => {
                                let (p, v) = if ag.op == "median" || ag.share.is_some() { (Some(0), row[g]) } else { (val::as_int(row[g]), row[g + 1]) };
                                match (p, val::as_int(v)) {
                                    (Some(p), Some(x)) if ag.op != "quantile" || brk!("quantile_domain" => true; (0..=100).contains(&p)) => {
                                        let h = xs.entry(key).or_insert((p, Vec::new()));
                                        h.1.push(x);
                                    }
                                    _ => {
                                        bad.insert(key, "agg_type_error");
                                    }
                                }
                            }
                            "sum" => match val::as_int(row[g]) {
                                Some(x) => e.0 += x as i128,
                                None => {
                                    bad.insert(key, "agg_type_error");
                                }
                            },
                            _ => match if boolean { [d.atom("false"), tru].iter().position(|b| *b == row[g]).map(|x| x as i64) } else { val::as_int(row[g]) } {
                                Some(x) => {
                                    e.1 = Some(match e.1 {
                                        None => x,
                                        Some(y) if ag.op == "min" || ag.op == "and" => y.min(x),
                                        Some(y) => brk!("max" => y.min(x); y.max(x)),
                                    })
                                }
                                None => {
                                    bad.insert(key, "agg_type_error");
                                }
                            },
                        }
                    };
                    match &refold {
                        None if apart => a.look(0, &[], Ver::All, 0, &mut member),
                        None => a.each(&mut member),
                        // a change: only the groups whose members it changed, and only what is held
                        Some(o) => {
                            let ar = &prog.arrs[ag.arr];
                            for (_, k) in o.iter().filter(|(r, _)| *r == ag.into) {
                                let kb: Vec<Val> = (0..ar.key.len()).map(|i| k[store.perm[i]]).collect();
                                a.look(ar.ki, &kb, Ver::All, 0, &mut member);
                            }
                        }
                    }
                }
                // a member a hole left unknown holes the groups it could be in; a group of none but such members is
                // holed by the first worker
                let uo = owner_key(&prog, ustore(&prog, ag.of), &[], self.cx.peers);
                let sti = prog.arrs[ag.arr].store;
                // the groups a member of a known group could be in: its own, and a group of an unknown key
                let unk_keys: Vec<&Vec<Val>> = acc.keys().filter(|k| k.iter().any(|v| crate::mesh::label::wild(*v) || *v == unk())).collect();
                sh_all[uo][ustore(&prog, ag.of)].look(0, &[], Ver::All, 0, |row| {
                    // a member both unknown and known is known
                    if (ag.exact || by_projection(&ag.op)) && !row.iter().any(|v| crate::mesh::label::wild(*v)) {
                        let srow: Vec<Val> = store.perm.iter().map(|&c| row[c]).collect();
                        let k0 = store.ks[0];
                        let mut known = false;
                        sh_all[owner_key(&prog, sti, &srow, self.cx.peers)][sti].look(0, &srow[..k0], Ver::All, 0, |r| known |= r == &srow[..]);
                        if known {
                            return;
                        }
                    }
                    let uk = &row[..g];
                    let open = uk.iter().any(|v| crate::mesh::label::wild(*v));
                    // a member whose group is known is the group's owner's to judge
                    if !open {
                        let srow: Vec<Val> = store.perm.iter().map(|&c| row[c]).collect();
                        if owner_key(&prog, sti, &srow, self.cx.peers) != self.cx.me {
                            return;
                        }
                    }
                    let fits = |k: &Vec<Val>| crate::mesh::label::fits(uk, k);
                    let np = !plain(&prog, ag.of, row, t);
                    let mut any = false;
                    let cands: Vec<&Vec<Val>> = if open {
                        acc.keys().filter(|k| fits(k)).collect()
                    } else {
                        acc.get_key_value(uk).map(|(k, _)| k).into_iter().chain(unk_keys.iter().copied().filter(|k| k.as_slice() != uk && fits(k))).collect()
                    };
                    for k in cands {
                        // a rank over a tuple is moved only by a tuple that sorts before its subject, or that is it
                        if !ag.desc.is_empty() && !rank_moved(&ag.desc, tups.get(k), &row[g..]) {
                            any = true;
                            continue;
                        }
                        any = true;
                        // a projection the group holds already adds nothing, whatever the member's group is
                        if by_projection(&ag.op) && open && !row[g..].iter().any(|v| crate::mesh::label::holds(*v)) {
                            let full: Vec<Val> = k.iter().chain(&row[g..]).copied().collect();
                            let srow: Vec<Val> = store.perm.iter().map(|&c| full[c]).collect();
                            let mut known = false;
                            a.look(0, &srow[..store.ks[0]], Ver::All, 0, |r| known |= r == &srow[..]);
                            if known {
                                continue;
                            }
                        }
                        poss.entry(k.clone()).or_default().push(row.to_vec());
                    }
                    // a group only unknowns could make: a rank there only where one is its subject, a correlated sum
                    // only where one is not 0
                    let makes = match ag.op.as_str() {
                        "rank" if ag.desc.is_empty() && ag.share.is_none() => row[g + 1] == row[g] || row[g..].iter().any(|v| crate::mesh::label::holds(*v)),
                        "sum" if ag.empty.is_some() => row[g] != val::int(0),
                        _ => true,
                    };
                    // a member whose group is open at one labeled place makes a group no sealed group names, said
                    // with the keys of every sealed group it is known not to be
                    let at: Vec<usize> = (0..g).filter(|&i| crate::mesh::label::wild(uk[i])).collect();
                    if at.len() == 1 && crate::mesh::label::unk_parts(uk[at[0]]).is_some() {
                        if self.cx.me == 0 {
                            newg.push(row.to_vec());
                        }
                        return;
                    }
                    // (a member that could make no value of its group is no less a member of it)
                    if !makes && !open && found(ai, uk) && brk!("cells_unknown_group" => false; true) {
                        self.cx.asked.insert((ai, uk.to_vec(), true));
                    }
                    if (open || !any) && makes && (self.cx.me == 0 || !open) && (ag.desc.is_empty() || open || rank_moved(&ag.desc, None, &row[g..])) {
                        if open {
                            holes.push((ai, uk.to_vec(), "support_withdrawn"));
                        } else {
                            only.entry(uk.to_vec()).or_default().push(row.to_vec());
                        }
                        if np {
                            np_keys.insert((ai, uk.to_vec()));
                        }
                        if prog.edges_on {
                            srcs.entry((ai, uk.to_vec())).or_default().push(crate::mesh::shrug::node(&prog, ag.of, row));
                        }
                    }
                });
                for (k, why) in &bad {
                    holes.push((ai, k.clone(), why));
                }
                // a group only unknowns make, decided by their labels' regions where they rest on labels alone
                for (k, rows) in only.drain() {
                    let p0 = g + ag.params;
                    if ag.desc.is_empty() && ag.share.is_none() && rows.iter().all(|r| row_labels(&prog, ag.of, r).0 && plain(&prog, ag.of, r, t)) {
                        let ps: Vec<crate::mesh::label::Poss> = rows.iter().map(|r| crate::mesh::label::Poss::of(&r[..g], &r[p0..], r, &row_labels(&prog, ag.of, r).1)).collect();
                        let mine: Vec<&crate::mesh::label::Poss> = ps.iter().collect();
                        let param = if ag.params > 0 { val::as_int(rows[0][g]) } else { None };
                        match crate::mesh::label::region_decide(&ag.op, param, &k, &[], &[], &mine) {
                            crate::mesh::label::Regions::Decided(v, by) => {
                                prog.regions_decided.lock().unwrap().insert((ag.into, k.clone()), by);
                                let mut row = k;
                                row.push(v);
                                out.push((ag.into, row));
                                continue;
                            }
                            crate::mesh::label::Regions::Cond(v) => {
                                hole_val.insert((ai, k.clone()), v);
                            }
                            crate::mesh::label::Regions::Capped(n) => {
                                if let Some(c) = &ag.cell {
                                    prog.regions_capped.lock().unwrap().insert(cell_term(c, &k), n);
                                }
                                holes.push((ai, k, "regions_capped"));
                                continue;
                            }
                            crate::mesh::label::Regions::No => {}
                        }
                    }
                    holes.push((ai, k, "support_withdrawn"));
                }
                // the front: every value given that no value given dominates
                if let Some(doms) = prog.doms.get(&ag.of) {
                    for (_, rows) in fronts.drain() {
                        for x in &rows {
                            if !rows.iter().any(|y| y != x && dominated(doms, &self.cx.dom_rows, x, y)) {
                                out.push((ag.into, x.clone()));
                            }
                        }
                    }
                    continue;
                }
                // a group whose known members faulted keeps its fault; else the unknowns that could change it hole it
                for (k, rows) in &poss {
                    if bad.contains_key(k) {
                        continue;
                    }
                    let (n, m) = acc[k];
                    // a sum's overflow every completion keeps: out of range at both ends of what the unknowns add
                    if ag.op == "sum" && brk!("wrap" => false; !(-(1i128 << 60)..(1i128 << 60)).contains(&n)) && rows.iter().all(|r| !r[g..].contains(&unk())) {
                        let (mut lo, mut hi) = (n, n);
                        let mut known = true;
                        for r in rows {
                            match val::as_int(r[g]) {
                                Some(v) if !plain(&prog, ag.of, r, t) => {
                                    lo -= (v as i128).abs();
                                    hi += (v as i128).abs();
                                }
                                Some(v) => {
                                    lo += (v as i128).min(0);
                                    hi += (v as i128).max(0);
                                }
                                None => known = false,
                            }
                        }
                        if known && (hi < -(1i128 << 60) || lo >= 1i128 << 60) {
                            continue;
                        }
                    }
                    // members that exist in every completion and rest on labels alone: decided by the regions
                    let p0 = g + ag.params;
                    if ag.desc.is_empty() && ag.share.is_none() && rows.iter().all(|r| row_labels(&prog, ag.of, r).0 && plain(&prog, ag.of, r, t)) {
                        let ps: Vec<crate::mesh::label::Poss> = rows.iter().map(|r| crate::mesh::label::Poss::of(&r[..g], &r[p0..], r, &row_labels(&prog, ag.of, r).1)).collect();
                        let mut known: Vec<Vec<Val>> = Vec::new();
                        let srow: Vec<Val> = store.perm.iter().filter(|&&c| c < g).map(|&c| k[c]).collect();
                        a.look(0, &srow[..store.ks[0].min(srow.len())], Ver::All, 0, |r| {
                            let row: Vec<Val> = at.iter().map(|&i| r[i]).collect();
                            if row[..g] == k[..] {
                                known.push(row);
                            }
                        });
                        let projs: Vec<&[Val]> = known.iter().map(|r| &r[p0..]).collect();
                        let vals: Vec<Val> = known.iter().map(|r| r[p0]).collect();
                        let param = if ag.params > 0 { known.first().or(rows.first()).and_then(|r| val::as_int(r[g])) } else { None };
                        let mine: Vec<&crate::mesh::label::Poss> = ps.iter().collect();
                        match crate::mesh::label::region_decide(&ag.op, param, k, &projs, &vals, &mine) {
                            crate::mesh::label::Regions::Decided(v, by) => {
                                // (members that could not move it whatever their unknowns leave nothing to say)
                                if moved(ag, g, rows, m, xs.get(k), |r| !plain(&prog, ag.of, r, t)) {
                                    prog.regions_decided.lock().unwrap().insert((ag.into, k.clone()), by);
                                }
                                decided.insert(k.clone(), v);
                                continue;
                            }
                            crate::mesh::label::Regions::Cond(v) => {
                                hole_val.insert((ai, k.clone()), v);
                            }
                            crate::mesh::label::Regions::Capped(n) => {
                                capped.push((ai, k.clone(), n));
                            }
                            crate::mesh::label::Regions::No => {}
                        }
                    }
                    if hole_val.contains_key(&(ai, k.clone())) || capped.iter().any(|c| c.0 == ai && &c.1 == k) || moved(ag, g, rows, m, xs.get(k), |r| !plain(&prog, ag.of, r, t)) {
                        bad.insert(k.clone(), "support_withdrawn");
                        // the group rests on the members that move it, each alone, or on all where none does alone
                        let alone: Vec<bool> = rows.iter().map(|r| moved(ag, g, std::slice::from_ref(r), m, xs.get(k), |r| !plain(&prog, ag.of, r, t))).collect();
                        let any_alone = alone.contains(&true);
                        for (row, alone) in rows.iter().zip(alone) {
                            if !plain(&prog, ag.of, row, t) {
                                np_keys.insert((ai, k.clone()));
                            }
                            if prog.edges_on && (alone || !any_alone) {
                                srcs.entry((ai, k.clone())).or_default().push(crate::mesh::shrug::node(&prog, ag.of, row));
                            }
                        }
                        let capped_at = capped.iter().find(|c| c.0 == ai && &c.1 == k).map(|c| c.2);
                        if let (Some(n), Some(c)) = (capped_at, &ag.cell) {
                            prog.regions_capped.lock().unwrap().insert(cell_term(c, k), n);
                        }
                        holes.push((ai, k.clone(), if capped_at.is_some() { "regions_capped" } else { "support_withdrawn" }));
                    } else if found(ai, k) && brk!("cells_unknown_group" => false; true) {
                        // (a group of no known member, its value none for certain, is sealed all the same)
                        self.cx.asked.insert((ai, k.clone(), true));
                    }
                }
                // the group each member open at a labeled place makes
                if !newg.is_empty() {
                    let mut sealed: Vec<Vec<Val>> = Vec::new();
                    for sh in &sh_all {
                        sh[sti].look(0, &[], Ver::All, 0, |r| {
                            let key: Vec<Val> = at.iter().take(g).map(|&i| r[i]).collect();
                            if !sealed.contains(&key) {
                                sealed.push(key);
                            }
                        });
                    }
                    let p0 = g + ag.params;
                    let ps: Vec<(crate::mesh::label::Poss, bool)> = newg.iter().map(|r| {
                        let (sure, labs) = row_labels(&prog, ag.of, r);
                        (crate::mesh::label::Poss::of(&r[..g], &r[p0..], r, &labs), sure && plain(&prog, ag.of, r, t))
                    }).collect();
                    let mut made: Vec<Vec<Val>> = Vec::new();
                    for (r, (p, _)) in newg.iter().zip(&ps) {
                        let at = (0..g).find(|&i| p.pat[i].is_none()).unwrap();
                        let Some((l, ex, sure)) = crate::mesh::label::unk_parts(r[at]) else { continue };
                        let mut ex = ex;
                        ex.extend(sealed.iter().filter(|s| (0..g).all(|i| i == at || p.pat[i] == Some(s[i]))).map(|s| s[at]));
                        let mut key = r[..g].to_vec();
                        key[at] = crate::mesh::label::mk_unk(l, &ex, sure);
                        let same: Vec<(&crate::mesh::label::Poss, bool)> = ps.iter().filter(|(q, _)| q.pat == p.pat).map(|(q, s)| (q, *s)).collect();
                        let v = crate::mesh::label::new_group_value(&ag.op, l, at, &same).unwrap_or(unk());
                        key.push(v);
                        key.resize(prog.rels[ag.into].arity, unk());
                        if made.contains(&key) {
                            continue;
                        }
                        made.push(key.clone());
                        newrows.push((ai, key, crate::mesh::shrug::node(&prog, ag.of, r), plain(&prog, ag.of, r, t)));
                    }
                }
                for (key, (n, m)) in acc {
                    if bad.contains_key(&key) {
                        continue;
                    }
                    if let Some(v) = decided.remove(&key) {
                        let mut row = key;
                        row.push(v);
                        out.push((ag.into, row));
                        continue;
                    }
                    let v = match ag.op.as_str() {
                        _ if join.is_some() => match joins.get(&key) {
                            Some(v) => *v,
                            None => continue,
                        },
                        "rank" if !ag.desc.is_empty() => {
                            let Some((sj, mut ks)) = tups.remove(&key) else { continue };
                            let cmp = |a: &Vec<RankKey>, b: &Vec<RankKey>| rank_cmp(&ag.desc, a, b);
                            ks.sort_by(cmp);
                            ks.dedup();
                            match ks.binary_search_by(|k| cmp(k, &sj)) {
                                Ok(i) => val::int(i as i64 + 1),
                                Err(i) if brk!("rank_tuple_insertion" => true; false) => val::int(i as i64 + 1),
                                Err(_) => continue,
                            }
                        }
                        "quantile" | "rank" if ag.share.is_some() => {
                            let Some((_, mut ns)) = xs.remove(&key) else { continue };
                            brk!("holistic_unsorted" => (); ns.sort_unstable());
                            sorted(&ns)
                        }
                        "median" | "quantile" | "rank" => {
                            let Some((p, mut ns)) = xs.remove(&key) else { continue };
                            brk!("holistic_unsorted" => (); ns.sort_unstable());
                            let n = ns.len() as i64;
                            let nth = |r: i64| ns[(r.clamp(1, n) - 1) as usize];
                            val::int(match ag.op.as_str() {
                                "median" => brk!("median_upper" => nth(n / 2 + 1); nth((n + 1) / 2)),
                                "quantile" => brk!("quantile_floor" => nth((p * n) / 100); nth(((p * n + 99) / 100).max(1))),
                                _ => {
                                    ns.dedup();
                                    match ns.binary_search(&p) {
                                        Ok(i) => i as i64 + 1,
                                        Err(i) if brk!("rank_insertion" => true; false) => i as i64 + 1,
                                        Err(_) => continue,
                                    }
                                }
                            })
                        }
                        "count" | "sum" => {
                            if brk!("wrap" => false; !(-(1i128 << 60)..(1i128 << 60)).contains(&n)) {
                                holes.push((ai, key, "agg_overflow"));
                                continue;
                            }
                            val::int(n as i64)
                        }
                        _ => match m {
                            Some(x) if boolean => d.atom(if x == 1 { "true" } else { "false" }),
                            Some(x) => val::int(x),
                            None => continue,
                        },
                    };
                    let mut row = key;
                    row.push(v);
                    out.push((ag.into, row));
                }
            }
        }
        for k in refold.iter().flatten() {
            self.cx.folded.remove(k);
        }
        let live = crate::mesh::plan::LIVE.load(std::sync::atomic::Ordering::Relaxed);
        // (said where what is known settles)
        out.retain(|_| !apart);
        if !says_unknown(t) {
            holes.iter().map(|h| h.0).chain(newrows.iter().map(|n| n.0)).for_each(|ai| prog.unk_rows[prog.aggs[ai].into].store(true, std::sync::atomic::Ordering::Relaxed));
            holes.clear();
            newrows.clear();
        }
        for (rel, row) in out {
            if live {
                self.cx.folded.insert((rel, row[..row.len() - 1].to_vec()), row.clone());
            }
            self.cx.emit(&prog, rel, &row, t, &[FOLDED]);
        }
        for (ai, mut row, why) in holes {
            let ag = &prog.aggs[ai];
            if let (Some(_), true) = (&ag.cell, ag.share.is_some()) {
                // a shared group's cells are said where a rule asks them, each with its subject
                let mut m = prog.cell_holes.lock().unwrap();
                let v = m.entry(group_key(ai, &row)).or_default();
                if !v.iter().any(|w| w == why) {
                    v.push(why.to_string());
                }
            } else if let Some(c) = &ag.cell {
                let cell = cell_term(c, &row);
                // a member's own fault named the cell already
                if why != "support_withdrawn" || !named.contains(&cell) && !prog.cell_holes.lock().unwrap().contains_key(&cell) {
                    cell_hole(&prog, &mut self.cx, ag, cell, why, t);
                }
                if let Some(ns) = srcs.get(&(ai, row.clone())) {
                    prog.edges.lock().unwrap().extend(ns.iter().map(|n| (cell, *n)));
                }
            } else if why == "agg_type_error" && prog.rels[ag.of].fin == Some(ag.into) && prog.rels[ag.of].lat.is_some() {
                // a value off a lattice's carrier holes its cell
                let cell = lattice_term(&prog.rels[ag.of].name, &row);
                self.cx.hole_fact(&prog, cell, why, t);
            }
            // a group a hole holds is a cell with no value
            if found(ai, &row) {
                self.cx.asked.insert((ai, row.clone(), true));
            }
            let np = np_keys.contains(&(ai, row.clone()));
            let rests: Vec<Val> = match &ag.cell {
                Some(_) if ag.share.is_some() => vec![group_key(ai, &row)],
                Some(c) => vec![cell_term(c, &row)],
                None => srcs.get(&(ai, row.clone())).cloned().unwrap_or_default(),
            };
            row.push(hole_val.get(&(ai, row.clone())).copied().unwrap_or(unk()));
            // (a subsumptive cell may hold more than one value column, all of them unknown)
            row.resize(prog.rels[ag.into].arity, unk());
            if prog.edges_on {
                let n = crate::mesh::shrug::node(&prog, ag.into, &row);
                prog.edges.lock().unwrap().extend(rests.into_iter().map(|r| (n, r)));
            }
            if !np {
                say(&prog.plain, ag.into, &row, t);
            }
            self.cx.emit_unknown(&prog, ag.into, &row, t);
        }
        for (ai, row, src, plain_src) in newrows {
            let into = prog.aggs[ai].into;
            if prog.edges_on {
                let n = crate::mesh::shrug::node(&prog, into, &row);
                prog.edges.lock().unwrap().push((n, src));
            }
            if plain_src {
                say(&prog.plain, into, &row, t);
            }
            self.cx.emit_unknown(&prog, into, &row, t);
        }
    }

    /// Messages that arrived for time `t`, whose round has started here, from word `i`; returns where it stopped
    /// when the outboxes filled, or the end.
    pub fn take(&mut self, t: u64, data: &[u64], mut i: usize) -> usize {
        self.enter_epoch(epoch_of(t));
        self.say_held(stratum_of(t));
        let prog = Arc::clone(&self.prog);
        let cur = round_of(t);
        read_all!(self.shards, g, sh);
        let mut slots = vec![0u64; 64];
        let mut n = 0u32;
        let (mut ahead, mut fetched) = (i, 0u32);
        while i < data.len() {
            n += 1;
            while fetched < n + GATHERED as u32 / 2 && !told(&prog, cur) && ahead < data.len() && data[ahead] & KIND == DER {
                let rel = (data[ahead] & 0xffff_ffff) as usize;
                let end = ahead + 1 + prog.rels[rel].arity;
                self.cx.sets[rel].fetch(&data[ahead + 1..end]);
                (ahead, fetched) = (end, fetched + 1);
            }
            if n.is_multiple_of(64) && self.cx.out_words() > out_cap() {
                return i;
            }
            let h = data[i];
            match h & KIND {
                DER if h & UNKBIT != 0 => {
                    let rel = (h & !KIND & !UNKBIT) as usize;
                    let w = prog.rels[rel].arity;
                    self.cx.derive_unknown(&prog, rel, &data[i + 1..i + 1 + w], cur);
                    i += 1 + w;
                }
                DER => {
                    let rel = (h & 0xffff_ffff) as usize;
                    self.cx.stands_on = (h >> 32) as u16;
                    self.cx.negseed = h & NEGBIT != 0;
                    let w = prog.rels[rel].arity;
                    let nw = if told(&prog, cur) { 1 + ((data[i + 1 + w] & !BRIEF) >> 32) as usize } else { 0 };
                    if !prog.doms.is_empty() && prog.doms.contains_key(&rel) && !self.cx.dom_ready.contains(&rel) {
                        // a value of a subsumptive relation sent before this worker read its dominance's rows
                        self.cx.dom_wait.push((rel, data[i + 1..i + 1 + w].to_vec(), cur, data[i + 1 + w..i + 1 + w + nw].to_vec()));
                    } else {
                        self.cx.derive(&prog, rel, &data[i + 1..i + 1 + w], cur, &data[i + 1 + w..i + 1 + w + nw], false);
                    }
                    self.cx.negseed = false;
                    i += 1 + w + nw;
                }
                RSD => {
                    let rel = (h & !KIND) as usize;
                    let g = prog.rels[rel].own.unwrap_or(0);
                    self.cx.reseed.insert((rel, data[i + 1..i + 1 + g].to_vec()));
                    i += 1 + g;
                }
                RFD => {
                    let rel = (h & !KIND) as usize;
                    let g = prog.rels[rel].arity - 1;
                    let key = data[i + 1..i + 1 + g].to_vec();
                    if self.cx.refold_old(&prog, rel, key.clone(), cur) {
                        // (a reader of this very layer may have fired its list already)
                        fire_empty(&prog, &sh, &mut self.cx, rel, &key, cur, true);
                        self.cx.empty_gone.push((rel, key));
                    }
                    i += 1 + g;
                }
                MARK => {
                    if h & 1 == 1 { &mut self.cx.held } else { &mut self.cx.over }.insert(data[i + 1]);
                    i += 2;
                }
                PRB => {
                    self.cx.negseed = h & NEGBIT != 0;
                    let p = ((h & !KIND & !NEGBIT) >> 16) as usize;
                    let k = (h & 0xffff) as usize;
                    let nv = prog.rules[prog.plans[p].rule].nvars;
                    slots[..nv].copy_from_slice(&data[i + 1..i + 1 + nv]);
                    i += 1 + nv;
                    if prog.wit {
                        for j in 0..prog.rules[prog.plans[p].rule].body.len() {
                            let (a, b, c) = (data[i], data[i + 1], data[i + 2]);
                            self.cx.prem[j] = match a & 0xff {
                                1 => Prem::Fid(b),
                                2 => Prem::Pair((a >> 8) as u32, b, c),
                                _ => Prem::None,
                            };
                            i += 3;
                        }
                    }
                    exec(&prog, &sh, &mut self.cx, p, k, &mut slots[..nv], cur);
                    self.cx.negseed = false;
                }
                _ => panic!("a record of no kind"),
            }
        }
        i
    }

    /// Insert records that arrived for round `r`.
    pub fn take_inserts(&mut self, r: u64, data: Vec<u64>) {
        // a round's inserts are held until it is sealed: past the wall, on disk
        let data = if crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) { crate::arena::appended(|| data.to_vec()) } else { data };
        self.cx.sent_in.entry(r).or_default().push(data);
    }

    /// The values this process made that worker `o` was not yet told of, as a message for it.
    pub fn told(&mut self, o: usize) -> Option<Vec<u64>> {
        if self.cx.local(o) {
            return None;
        }
        // a value process `o` told this one of is not told back
        let theirs = (o / self.cx.threads) as u32;
        let new: Vec<Val> = {
            let log = val::LOG.lock().unwrap();
            let from = std::mem::replace(&mut self.cx.told[o], log.len());
            log[from..].iter().filter(|e| e.1 != theirs).map(|e| e.0).collect()
        };
        if new.is_empty() {
            return None;
        }
        let d = val::dict();
        let mut out = vec![DCT | (self.cx.me / self.cx.threads) as u64];
        for &v in &new {
            d.encode(v, &mut out);
        }
        Some(out)
    }

    pub fn is_told(data: &[u64]) -> bool {
        data.first().is_some_and(|h| h & KIND == DCT)
    }

    /// The process a message of values came from.
    pub fn told_by(data: &[u64]) -> u32 {
        (data[0] & !KIND) as u32
    }

    pub fn is_inserts(data: &[u64]) -> bool {
        data.first().is_some_and(|h| h & KIND == INS || h & KIND == FAR || h & KIND == KIL)
    }
}

/// The premises a derivation names, by their facts.
pub fn prems(wt: &[u64]) -> Vec<u64> {
    let mut out = Vec::new();
    if wt.is_empty() || (wt[0] & 0xffff_ffff) >= FOLDED {
        return out;
    }
    let mut k = 1;
    while k < wt.len() {
        if wt[k] != NONE && wt[k] & PAIR != 0 {
            k += 3;
            continue;
        }
        if wt[k] != NONE {
            out.push(wt[k]);
        }
        k += 1;
    }
    out
}

