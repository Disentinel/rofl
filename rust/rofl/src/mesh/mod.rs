//! `rofl-mesh [-w N] [--print REL]... FILE...`: the world of the files, evaluated by N workers.

pub mod ask;
mod cycle;
mod delta;
mod dense;
mod line;
mod eval;
mod form;
pub use why::partial as why_partial;
pub use eval::{elapsed_ms, trace_start, TOLD, BYTES, CLOCK_MS, CLOCK_STOPPED, DEADLINE, NEST_STOPPED, WALLED, nest_said};
mod files;
pub use files::text_hash;
pub mod image;
pub mod layers;
mod join;
mod dscycle;
mod label;
pub mod live;
pub use live::facts_alone;
pub mod held;
mod pack;
mod plan;
mod resume;
pub mod checkpoint;
pub mod prof;
mod pump;
mod shrug;
mod sought;
pub(crate) mod series;
pub use resume::DEARER;
pub use series::{layers as series_layers, Layer as SeriesLayer};
pub mod spill;
mod store;
pub use store::Words;
mod survey;
mod tree;
pub(crate) mod val;
pub mod warm;
mod wfs;
pub(crate) mod why;
pub use why::{named_whole, UNGROUND};
mod text_order;
mod whynot;
pub(crate) mod wn;
mod world;
pub use world::LEDGERS;

use store::Shard;
use eval::{epoch_of, stratum_of, time, Msg, Worker};
use plan::{Piece, Program};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use timely::container::CapacityContainerBuilder;
use timely::dataflow::channels::pact::Exchange;
use timely::dataflow::operators::generic::operator::Operator;
use timely::dataflow::operators::{Capability, ConnectLoop, Feedback};

/// Maps and sets that iterate in one order on every run, so that an evaluation on one thread is the same each time.
pub(crate) type HashMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<crate::store::Fx>>;
pub(crate) type HashSet<K> = std::collections::HashSet<K, std::hash::BuildHasherDefault<crate::store::Fx>>;

/// The world handed to the caller in place of printed: `evaluate` sets it, and takes the session it leaves.
/// The unknowns the evaluation carried (rows a hole left unknown, and their readers'), and the holes of rules that
/// began them: what a wall's sentence says the budget went to.
pub static CARRIED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static RULE_HOLES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
/// The rules a hole cut, each with why (`rofl explain` names them where they are written).
pub static RULE_HOLED: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());
/// What CARRIED counts, by the relation each unknown row is of.
pub static CARRIED_BY: std::sync::Mutex<std::collections::BTreeMap<String, u64>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
/// The facts by id the whys of this evaluation are told from, made once for all of them.
static WHY_AT: std::sync::Mutex<Option<std::sync::Arc<why::At>>> = std::sync::Mutex::new(None);
static HAND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static HANDED: std::sync::Mutex<Option<crate::session::Session>> = std::sync::Mutex::new(None);
/// The whys asked of a world handed, told from what mesh derived: (the fact, all) to its text and whether it holds.
/// The whynots walked over the rows in this run, by question: the text and whether the fact holds; none where the walk
/// could not read the world.
pub static HANDED_WHYNOT: std::sync::Mutex<Vec<((String, bool), Option<(String, bool)>)>> = std::sync::Mutex::new(Vec::new());
pub static HANDED_WHY: std::sync::Mutex<Vec<((String, bool), (String, bool))>> = std::sync::Mutex::new(Vec::new());
/// Under `--keys`, every fact of the world handed, as `--state` prints it: what an excise compares.
pub static HANDED_KEYS: std::sync::Mutex<Option<Keys>> = std::sync::Mutex::new(None);
/// The facts of a world by relation (`rel[book]`), a value by its number, which names it in every world of a process.
#[derive(Default)]
pub struct Keys(std::collections::BTreeMap<String, HashSet<Vec<u64>>>);

impl Keys {
    /// The facts held here and not in `other`, of the relations `shown` says yes of, in the order of their texts.
    pub fn less(&self, other: &Keys, shown: impl Fn(&str) -> bool) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (name, rows) in self.0.iter().filter(|(n, _)| shown(n.split('[').next().unwrap_or(n))) {
            let was = other.0.get(name);
            let gone: Vec<&Vec<u64>> = rows.iter().filter(|r| !was.is_some_and(|w| w.contains(*r))).collect();
            out.extend(texts(name, gone.iter().map(|r| r.as_slice())));
        }
        out.sort();
        out.dedup();
        out
    }

    /// What the world spent on the wall that cut it (`shrug[$kernel]($adhoc,budget,spent(..))`).
    pub fn cut_at(&self) -> Option<String> {
        let shrugs = self.0.get("shrug[$kernel]")?;
        let (adhoc, budget) = (val::dict().atom("$adhoc"), val::dict().atom("budget"));
        let mut spent: Vec<String> = shrugs.iter().filter(|r| r.len() == 3 && r[0] == adhoc && r[1] == budget).map(|r| {
            let mut s = String::new();
            val::dict().canon(r[2], &mut s);
            s
        }).collect();
        spent.sort();
        spent.into_iter().next()
    }
}

/// The questions asked of a world handed that mesh answered from its rows: the question, its answer and where its
/// values are placed.
pub type Told = (String, crate::session::Answer, Vec<(String, Vec<String>)>);
pub static HANDED_ASK: std::sync::Mutex<Vec<Told>> = std::sync::Mutex::new(Vec::new());
/// The rows of the world handed, for the caller to keep (image.rs).
/// The excises asked of a world handed, taken by delta where mesh's witnesses say what goes: the fact, and the
/// keys it takes out and gives (None where the world is to be evaluated again without it).
pub type Excised = (String, Option<(Vec<String>, Vec<String>)>);
pub static HANDED_EXCISE: std::sync::Mutex<Vec<Excised>> = std::sync::Mutex::new(Vec::new());
/// How a world evaluated for a question verb is made ready to be kept, once its questions are answered, and about how
/// many bytes it is.
type Keep = (u64, Box<dyn FnOnce() -> Option<image::Image> + Send>);
static KEEP_DUE: std::sync::Mutex<Option<Keep>> = std::sync::Mutex::new(None);

/// About how many bytes the world left to be made ready is; None where none is.
pub fn keep_due() -> Option<u64> {
    KEEP_DUE.lock().unwrap().as_ref().map(|k| k.0)
}

/// The rows of the world evaluated, made ready now where that was left for after the answer (`HANDED_ROWS`,
/// `HANDED_RESUME`).
pub fn made_ready() {
    let due = KEEP_DUE.lock().unwrap().take();
    if let Some((_, keep)) = due {
        *HANDED_ROWS.lock().unwrap() = keep();
    }
}

pub static HANDED_ROWS: std::sync::Mutex<Option<image::Image>> = std::sync::Mutex::new(None);
/// The relations a world's asks reach (by name, no book), where it asks: the session's cone.
/// A tick a session reached: the facts the tick before staged and the cells and holes it carried, read as files.
pub struct Staged {
    pub staged: Vec<u8>,
    pub carried: Vec<u8>,
    pub at: u32,
}
/// the last tick a held world handed on to in this process, for a session to go on from
static HANDED_TICK: std::sync::Mutex<Option<Staged>> = std::sync::Mutex::new(None);
pub static HANDED_CONE: std::sync::Mutex<Option<Vec<String>>> = std::sync::Mutex::new(None);
/// A hand that keeps the world mesh evaluated, for questions asked of it after (`rofl serve`): set by its caller.
pub static HOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// With `HOLD`: the world held takes its changes itself where it can (mesh/warm.rs), its workers' state kept in memory
/// and not written.
pub static WARM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// A world held (`HELD`) that this run takes on where `--resume` names it `ON_HELD`.
pub const ON_HELD: &str = "$held";
pub static GOES_ON: std::sync::Mutex<Option<warm::Left>> = std::sync::Mutex::new(None);
/// The world is evaluated again to say a why of a world that keeps no derivations (`sealed(provenance)`): this run keeps them.
pub static WITNESS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static HELD: std::sync::Mutex<Option<held::Held>> = std::sync::Mutex::new(None);
/// A hand whose caller makes the rounds of what the world asks of the outside (a library's `Session::evaluate`, which
/// sends wants by its own post and limits and shares the budget across them): mesh evaluates the world once.
static ROUNDS_BY_CALLER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct ByCaller;

impl ByCaller {
    fn set() -> ByCaller {
        ROUNDS_BY_CALLER.store(true, std::sync::atomic::Ordering::Relaxed);
        ByCaller
    }
}

impl Drop for ByCaller {
    fn drop(&mut self) {
        ROUNDS_BY_CALLER.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// A value one evaluation sets once and reads many times, taken out while another is evaluated inside it (`scoped`).
pub(crate) struct Slot<T>(std::sync::RwLock<Option<std::sync::Arc<T>>>);

impl<T> Slot<T> {
    pub const fn new() -> Slot<T> {
        Slot(std::sync::RwLock::new(None))
    }

    pub fn get(&self) -> Option<std::sync::Arc<T>> {
        self.0.read().unwrap().clone()
    }

    /// The value, where none is set yet in this evaluation (the first world it loads sets it, not a tick's).
    pub fn set(&self, v: T) {
        self.0.write().unwrap().get_or_insert_with(|| std::sync::Arc::new(v));
    }

    /// The value, whatever was set: a tick's own, in the evaluation of the ticks before it.
    pub fn put(&self, v: T) {
        *self.0.write().unwrap() = Some(std::sync::Arc::new(v));
    }

    fn swap(&self, v: Option<std::sync::Arc<T>>) -> Option<std::sync::Arc<T>> {
        std::mem::replace(&mut *self.0.write().unwrap(), v)
    }
}

/// Everything an evaluation keeps process-wide: its arguments, what it hands back, the walls it met, what it read of
/// the world. `scoped` takes it out for an evaluation inside another (the kernel's policy, judged as a world loads)
/// and puts it back after.
#[derive(Default)]
struct Scope {
    argv: Vec<String>,
    given: Option<crate::engine::Eval>,
    again: std::collections::BTreeMap<&'static str, String>,
    hand: bool,
    handed: Option<crate::session::Session>,
    handed_whynot: Vec<((String, bool), Option<(String, bool)>)>,
    handed_why: Vec<((String, bool), (String, bool))>,
    handed_keys: Option<Keys>,
    handed_ask: Vec<Told>,
    handed_excise: Vec<Excised>,
    handed_rows: Option<image::Image>,
    handed_resume: Option<Result<resume::Given, &'static str>>,
    req_round: u32,
    carried: u64,
    rule_holes: Vec<String>,
    rule_holed: Vec<(String, String)>,
    carried_by: std::collections::BTreeMap<String, u64>,
    why_at: Option<std::sync::Arc<why::At>>,
    kernel_heads: Option<std::sync::Arc<crate::mesh::HashSet<String>>>,
    refused: bool,
    door: bool,
    whole: bool,
    promises: Option<std::sync::Arc<Vec<world::Promise>>>,
    live: bool,
    handed_on: bool,
    tick: i64,
    mem_wall: bool,
    clock_wall: bool,
    nest_wall: bool,
    deadline: u64,
    bytes: u64,
    walled: bool,
    profile: bool,
    procs: usize,
    promise_broke: bool,
    past_holes: Option<std::sync::Arc<crate::mesh::HashSet<(val::Val, val::Val)>>>,
    past: Option<std::sync::Arc<crate::mesh::HashMap<String, String>>>,
    tags: std::collections::BTreeMap<String, String>,
    labels: bool,
    hold: bool,
    warm: bool,
    held: Option<held::Held>,
}

impl Scope {
    /// What is in place, `with` put there instead.
    fn swap(mut with: Scope) -> Scope {
        use std::sync::atomic::Ordering::Relaxed;
        let m = |x: &mut Scope| {
            std::mem::swap(&mut *ARGV.lock().unwrap(), &mut x.argv);
            std::mem::swap(&mut *world::GIVEN.lock().unwrap(), &mut x.given);
            std::mem::swap(&mut *AGAIN.lock().unwrap(), &mut x.again);
            std::mem::swap(&mut *HANDED.lock().unwrap(), &mut x.handed);
            std::mem::swap(&mut *HANDED_WHYNOT.lock().unwrap(), &mut x.handed_whynot);
            std::mem::swap(&mut *HANDED_WHY.lock().unwrap(), &mut x.handed_why);
            std::mem::swap(&mut *HANDED_KEYS.lock().unwrap(), &mut x.handed_keys);
            std::mem::swap(&mut *HANDED_ASK.lock().unwrap(), &mut x.handed_ask);
            std::mem::swap(&mut *HANDED_EXCISE.lock().unwrap(), &mut x.handed_excise);
            std::mem::swap(&mut *HANDED_ROWS.lock().unwrap(), &mut x.handed_rows);
            std::mem::swap(&mut *HANDED_RESUME.lock().unwrap(), &mut x.handed_resume);
            std::mem::swap(&mut *RULE_HOLES.lock().unwrap(), &mut x.rule_holes);
            std::mem::swap(&mut *RULE_HOLED.lock().unwrap(), &mut x.rule_holed);
            std::mem::swap(&mut *CARRIED_BY.lock().unwrap(), &mut x.carried_by);
            x.hold = HOLD.swap(x.hold, Relaxed);
            x.warm = WARM.swap(x.warm, Relaxed);
            std::mem::swap(&mut *HELD.lock().unwrap(), &mut x.held);
            std::mem::swap(&mut *WHY_AT.lock().unwrap(), &mut x.why_at);
            std::mem::swap(&mut *why::TAGS.lock().unwrap(), &mut x.tags);
            x.kernel_heads = KERNEL_HEADS.swap(x.kernel_heads.take());
            x.promises = world::PROMISES.swap(x.promises.take());
            x.past_holes = shrug::PAST_HOLES.swap(x.past_holes.take());
            x.past = why::PAST.swap(x.past.take());
            x.hand = HAND.swap(x.hand, Relaxed);
            x.req_round = REQ_ROUND.swap(x.req_round, Relaxed);
            x.carried = CARRIED.swap(x.carried, Relaxed);
            x.refused = world::REFUSED.swap(x.refused, Relaxed);
            x.door = world::DOOR.swap(x.door, Relaxed);
            x.whole = world::SESSION_WHOLE.swap(x.whole, Relaxed);
            x.live = plan::LIVE.swap(x.live, Relaxed);
            x.handed_on = plan::HANDED_ON.swap(x.handed_on, Relaxed);
            x.tick = eval::TICK.swap(x.tick, Relaxed);
            x.mem_wall = eval::MEM_WALL.swap(x.mem_wall, Relaxed);
            x.clock_wall = eval::CLOCK_WALL.swap(x.clock_wall, Relaxed);
            x.nest_wall = eval::NEST_WALL.swap(x.nest_wall, Relaxed);
            x.deadline = eval::DEADLINE.swap(x.deadline, Relaxed);
            x.bytes = eval::BYTES.swap(x.bytes, Relaxed);
            x.walled = eval::WALLED.swap(x.walled, Relaxed);
            x.profile = eval::PROFILE.swap(x.profile, Relaxed);
            x.procs = eval::PROCS.swap(x.procs, Relaxed);
            x.promise_broke = eval::PROMISE_BROKE.swap(x.promise_broke, Relaxed);
            x.labels = label::ON.swap(x.labels, Relaxed);
        };
        m(&mut with);
        with
    }
}

/// Each row of a relation as a fact is written.
fn texts<'a>(name: &str, rows: impl Iterator<Item = &'a [u64]>) -> Vec<String> {
    let d = val::dict();
    let mut lines: Vec<String> = Vec::new();
    // (a long term written is a part of others: the line it is in, and where)
    let mut long: HashMap<u64, (usize, std::ops::Range<usize>)> = HashMap::default();
    let mut here = Vec::new();
    for row in rows {
        let mut s = format!("{name}(");
        for (j, v) in row.iter().enumerate() {
            if j > 0 {
                s.push(',');
            }
            let from = s.len();
            d.canon_from(*v, &mut s, |v| if long.is_empty() { None } else { long.get(&v).map(|(l, at)| &lines[*l][at.clone()]) });
            if val::is_func(*v) && s.len() - from > 256 {
                here.push((*v, (lines.len(), from..s.len())));
            }
        }
        s.push(')');
        lines.push(s);
        long.extend(here.drain(..));
    }
    lines
}

/// A relation's rows as the state says them: a fact a line, sorted; none for mesh's own relations.
fn state_lines(name: &str, arity: usize, n: usize, rows: &[u64]) -> Vec<String> {
    if name.contains('@') || name.starts_with('$') {
        return Vec::new();
    }
    if arity == 0 {
        return if n > 0 { vec![format!("{name}()")] } else { Vec::new() };
    }
    let mut lines = texts(name, rows.chunks(arity));
    lines.sort();
    lines
}

/// The state of a world as `rofl load` prints it: every relation's rows, one a line, by relation and then by text.
pub fn state_text(rels: &[(&str, usize, usize, &[u64])]) -> String {
    let mut by: Vec<&(&str, usize, usize, &[u64])> = rels.iter().filter(|r| !r.0.starts_with("$lat") && !r.0.contains("$wfs[")).collect();
    by.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    let mut text = String::new();
    for (name, arity, n, rows) in by {
        for l in state_lines(name, *arity, *n, rows) {
            text.push_str(&l);
            text.push('\n');
        }
    }
    text
}

/// The state of a world handed back where the run asks for it beside its questions (`rofl load --state`).
pub static HANDED_STATE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// The detection report over the rows (`rofl load --propose-structures`), handed back.
pub static HANDED_PROPOSE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// The workers' state as the run left it (`--keep-state`, mesh/resume.rs), for the world kept to hold.
pub static HANDED_RESUME: std::sync::Mutex<Option<Result<resume::Given, &'static str>>> = std::sync::Mutex::new(None);
/// Whether a world kept was taken on by delta (`--resume`), and if not, why.
pub static RESUMED: std::sync::Mutex<Option<Result<String, String>>> = std::sync::Mutex::new(None);
/// `--budget`'s value: a time (`90s`, `30m`, `1h`) in milliseconds, else the steps.
pub fn clock_ms(v: &str) -> Result<u64, u64> {
    let refused = || -> ! { quit(1, format!("--budget takes steps, or a time as 90s, 30m, 1h, not {v:?}")) };
    let unit = match v.chars().last() {
        Some('s') => 1_000,
        Some('m') => 60_000,
        Some('h') => 3_600_000,
        _ => return Err(v.parse().unwrap_or_else(|_| refused())),
    };
    Ok(v[..v.len() - 1].parse::<u64>().unwrap_or_else(|_| refused()) * unit)
}

/// `rofl load --budget 1h`: the clock wall of the first world evaluated, in milliseconds.
pub static CLOCK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Where the world `rofl load --kept F` evaluates writes its layers (mesh/checkpoint.rs): taken by the first world
/// evaluated.
pub static CHECKPOINT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Whether a worker of the evaluation left it by unwinding (a change declined, a promise broken, a fault of the
/// engine): the others would wait for what it never sends, so each leaves as it sees it.
#[derive(Default)]
struct LeftOff(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl Drop for LeftOff {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// `f`, an evaluation of its own inside the one under way: what that one keeps process-wide is put aside for it
/// and back after.
pub fn scoped<R>(f: impl FnOnce() -> R) -> R {
    let outer = Scope::swap(Scope { procs: 1, ..Scope::default() });
    INNER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    INNER.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    Scope::swap(outer);
    match r {
        Ok(r) => r,
        // a worker's quit reaches here as the join's own panic: the quit is what goes on
        Err(p) => {
            let q = QUIT.lock().unwrap_or_else(|e| e.into_inner()).take();
            std::panic::resume_unwind(q.map_or(p, |q| Box::new(q) as Box<dyn std::any::Any + Send>))
        }
    }
}

/// One evaluation handed to mesh at a time in this process (threads of a library caller, tests): what a run keeps
/// process-wide is one run's. A run inside one under way is that run's own and does not wait. A caller that times a
/// run holds it first, so the time is the run's and not the wait for another's.
pub fn alone() -> Option<Alone> {
    static RUN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    if HOLDS.get() {
        return None;
    }
    let g = RUN.lock().unwrap_or_else(|e| e.into_inner());
    HOLDS.set(true);
    Some(Alone(g))
}

thread_local! {
    /// Whether this thread holds the run (`alone`).
    static HOLDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub struct Alone(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

impl Drop for Alone {
    fn drop(&mut self) {
        HOLDS.set(false);
    }
}

/// What a run made again in this process is told, as a process of its own is told it in its environment.
static AGAIN: std::sync::Mutex<std::collections::BTreeMap<&'static str, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// A setting of a round: the environment's, or the one this process made the run again with.
pub(crate) fn knob(k: &'static str) -> Option<String> {
    std::env::var(k).ok().or_else(|| AGAIN.lock().unwrap().get(k).cloned())
}

/// The world evaluated again in this process with `args` and the setting `k` (a verb's run, handed back).
fn again(args: Vec<String>, k: Option<(&'static str, String)>) {
    if let Some((k, v)) = k {
        AGAIN.lock().unwrap().insert(k, v);
    }
    main(args);
}

/// A round of this run (`rofl mesh ARGS`, its stdout dropped): a process of its own, or in this process inside a run
/// inside another (a library's, the kernel's policy) or a live world. Err says how it ended.
pub(crate) fn round_run(args: Vec<String>) -> Result<(), String> {
    // (a live world, which a process of its own could not hand back, also makes its rounds here)
    if INNER.load(std::sync::atomic::Ordering::SeqCst) > 0 || plan::LIVE.load(std::sync::atomic::Ordering::Relaxed) {
        let code = inside(args);
        if code == IO_IN_ROUND {
            quit(unread_code(), String::new());
        }
        return (code == 0).then_some(()).ok_or_else(|| format!("exit status: {code}"));
    }
    let st = me("a round").args(args).stdout(std::process::Stdio::null()).status().map_err(|e| e.to_string())?;
    if st.code() == Some(IO_IN_ROUND) {
        quit(unread_code(), String::new());
    }
    st.success().then_some(()).ok_or_else(|| st.to_string())
}

/// A round run inside this one as a process of its own would run (`rofl mesh ARGS`): its exit code.
pub(crate) fn inside(args: Vec<String>) -> i32 {
    let given = world::GIVEN.lock().unwrap().clone();
    let again = AGAIN.lock().unwrap().clone();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        scoped(|| {
            *world::GIVEN.lock().unwrap() = given;
            *AGAIN.lock().unwrap() = again;
            main(args)
        })
    }));
    match r {
        Ok(()) => 0,
        Err(p) => match p.downcast::<Quit>() {
            Ok(q) => {
                if !q.1.is_empty() {
                    eprintln!("{}", q.1);
                }
                q.0
            }
            Err(p) => std::panic::resume_unwind(p),
        },
    }
}

/// A run inside another (`scoped`) that ended as a process would have: its exit code and what it said.
#[derive(Debug)]
pub struct Quit(pub i32, pub String);

static QUIT: std::sync::Mutex<Option<Quit>> = std::sync::Mutex::new(None);

/// The run ends with `code`, having said `msg`; inside `scoped` it unwinds to the caller instead (`Quit`).
pub(crate) fn quit(code: i32, msg: String) -> ! {
    if INNER.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        QUIT.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(Quit(code, msg.clone()));
        std::panic::resume_unwind(Box::new(Quit(code, msg)));
    }
    if !msg.is_empty() {
        if SAID_AS_JSON.load(std::sync::atomic::Ordering::Relaxed) {
            println!("{}", serde_json::json!({ "ok": false, "error": msg, "exit": code }));
        }
        eprintln!("{msg}");
    }
    std::process::exit(code)
}

/// `--json` of a question verb: a run that ends without an answer says so on stdout as well.
pub static SAID_AS_JSON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The run ends as the process it handed its work to did.
fn exit_as(st: std::io::Result<std::process::ExitStatus>) -> ! {
    std::process::exit(st.ok().and_then(|s| s.code()).unwrap_or(70))
}

/// A flag's value, given after it as `usage` says; without one the run is refused.
fn given<T>(v: Option<T>, usage: &str) -> T {
    v.unwrap_or_else(|| quit(1, format!("usage: {usage}")))
}

/// Where the cycle a program was refused for is written: its rules in the order they read one another, and those every
/// such cycle goes through, one of which the last change to the program added.
fn blamed(s: &mut crate::session::Session, files: &[String]) -> String {
    let on = std::mem::take(&mut *plan::BLAMED.lock().unwrap());
    if on.is_empty() {
        return String::new();
    }
    let sources: Vec<(String, String)> = files.iter().filter_map(|f| Some((f.clone(), std::fs::read_to_string(f).ok()?))).collect();
    let ids: Vec<crate::term::Sym> = on.iter().map(|(r, _)| s.eval.h.intern(r)).collect();
    let at = crate::program::written(&mut s.eval, &sources, &ids, &std::collections::HashMap::new());
    let mut out = "\n  one such cycle, rule by rule, each reading the one after it:".to_string();
    let mut must = Vec::new();
    for ((r, all), id) in on.iter().zip(&ids) {
        let (place, text) = at.get(id).map_or_else(|| (format!("rule {r}"), String::new()), |w| (format!("{}:{}", w.file, w.line), crate::rofl_parse::rule_line(&s.eval.h, &w.clause)));
        out += &format!("\n    {place}  {text}");
        if *all {
            must.push(place);
        }
    }
    out + &match must[..] {
        [] => "\n  there are several such cycles and no one rule is on all of them".to_string(),
        _ if must.len() == on.len() => "\n  every such cycle goes through each of these: the last of them written closed it, and any one taken out opens it".to_string(),
        _ => format!("\n  every such cycle goes through {}: the last of these written closed it, and any one taken out opens it", must.join(" and ")),
    }
}

/// How a round says to the run that made it that a file failed, which it has named on stderr: a refusal of the world
/// ends with 2 too, and some rounds may be refused.
const IO_IN_ROUND: i32 = 74;

fn unread_code() -> i32 {
    let round = ["--wfs-round", "--shrug-round", "--cells-round", "--ds-round", "--widen-round", "--below-of"];
    if argv().any(|a| round.contains(&a.as_str())) { IO_IN_ROUND } else { 2 }
}

/// The run ends naming the file it could not read or write: what it would have held is never taken for nothing.
pub(crate) fn file_failed(f: &std::path::Path, e: impl std::fmt::Display) -> ! {
    quit(unread_code(), format!("{}: {e}", f.display()))
}

/// The text of a file the evaluation goes on from.
pub(crate) fn text_of_file(f: impl AsRef<std::path::Path>) -> String {
    std::fs::read_to_string(&f).unwrap_or_else(|e| file_failed(f.as_ref(), e))
}

/// A file the evaluation goes on from, written whole.
pub(crate) fn put(f: impl AsRef<std::path::Path>, text: impl AsRef<[u8]>) {
    std::fs::write(&f, text).unwrap_or_else(|e| file_failed(f.as_ref(), e));
}

/// This binary, to be run again: its clock goes on from this run's, so that a `--budget 90s` is given once.
pub fn this_binary() -> std::process::Command {
    let mut c = crate::md::this_command().unwrap_or_else(|e| file_failed(std::path::Path::new("the rofl binary itself"), e));
    c.env("ROFL_MESH_SINCE", eval::elapsed_ms().to_string());
    c
}

/// How many `scoped` evaluations are under way: one runs in this process alone, never as a process of a cluster.
pub(crate) static INNER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What taking base fact `l` out of the world takes out and gives, by delta (delta.rs): the keys as `--keys` says
/// them; None where the delta declines.
/// Each whynot walked over the rows of the sets: its text and whether the fact holds, or None where the walk cannot
/// tell it.
fn walk_whynots(s: &mut crate::session::Session, prog: &Program, shards: &[Shard], unk: &[(usize, Vec<u64>)], staged: &std::collections::BTreeMap<String, Vec<u64>>, whynots: &[(String, bool)], bounds: &crate::engine::WhynotBounds) -> Vec<Option<(String, bool)>> {
    let lits: Vec<Option<crate::reflect::Lit>> = whynots.iter().map(|(f, _)| s.eval.parse_lit(f).ok()).collect();
    let bare: Vec<Option<String>> = lits.iter().map(|l| l.as_ref().filter(|l| !l.persp_explicit).and_then(|l| held::bare_name_in_other_books(prog, s.eval.h.name(l.rel)))).collect();
    let mut rows = wn::Rows::new(&mut s.eval, prog, shards, unk).staged(staged);
    let mut native = vec![None; whynots.len()];
    for (i, (f, all)) in whynots.iter().enumerate() {
        let Some(lit) = &lits[i] else { continue };
        if let Some(t) = &bare[i] {
            native[i] = Some((format!("{t}\n\n"), false));
            continue;
        }
        let b = crate::engine::WhynotBounds { all: *all, ..*bounds };
        if let Ok((holds, text)) = crate::wn::whynot(&mut rows, lit, &b, Some(f.trim())) {
            native[i] = Some((format!("{text}\n\n"), holds));
        }
    }
    native
}

/// The whys told from the rows, a fact of a relation answered on demand by what its call unfolds to, which no row keeps;
/// an error names the one the rows cannot tell.
fn tell_whys(s: &mut crate::session::Session, prog: &Program, shards: &[Shard], at: &Arc<why::At>, whys: &[(String, bool)]) -> Result<Vec<ToldWhy>, String> {
    let mut told = Vec::new();
    for (q, all) in whys {
        let mut said = why::Why::with(prog, shards, at.clone(), Some(&mut *s)).ask(q, *all);
        if !said.1 && s.on_demand(q) {
            let lit = s.eval.parse_lit(q)?;
            let held = wn::unfold(&mut s.eval, prog, shards, &lit).ok_or_else(|| q.clone())?;
            if !held.subs.is_empty() || !held.unknown.is_empty() || held.wall.is_some() {
                said = (held::why_called(prog, shards, &[], at, s, &lit, *all).ok_or_else(|| q.clone())?, true);
            }
        } else if said.1 && crate::session::reads_open(&said.0) {
            let told = |s: &mut crate::session::Session, l: &crate::reflect::Lit| wn::unfolds(prog, s.eval.h.name(l.rel)).then(|| held::why_called(prog, shards, &[], at, s, l, *all)).flatten();
            let whole = if s.on_demand(q) { let lit = s.eval.parse_lit(q)?; told(s, &lit) } else { None };
            said.0 = whole.unwrap_or_else(|| s.closed(&said.0, told));
        }
        told.push(((q.clone(), *all), said));
    }
    Ok(told)
}

/// A why asked, with whether every member is; its text and whether it holds.
type ToldWhy = ((String, bool), (String, bool));

/// A WORLD KEPT, WALKED IN PLACE: the whys and whynots of a world kept with its state, nothing changed since it was
/// kept, told from the sets as the file holds them (resume::View), each read when the walk first reads it; the
/// engine is not run. An error where it cannot be: the world is then taken on as any world kept.
fn in_place(f: &str, prog: &Program, questions: &[String], whys: &[(String, bool)], whynots: &[(String, bool)], bounds: &crate::engine::WhynotBounds, session: &mut Option<crate::session::Session>) -> Result<(), String> {
    let s = session.as_mut().ok_or("no session")?;
    let img = image::read(f)?;
    if img.aged && whys.iter().chain(whynots).any(|(q, _)| delta::told_by_history(prog, q)) {
        return Err("a lattice keeps the history of its changes, which the question goes through".into());
    }
    img.whole_for(&questions.iter().map(String::as_str).collect::<Vec<_>>())?;
    let rels = img.rows_for(&questions.iter().map(String::as_str).collect::<Vec<_>>());
    if let Some(r) = img.lacks(prog) {
        return Err(format!("{r} is not whole there: it was kept for another question"));
    }
    let (view, sought) = if resume::is_rows(img.state_in_place()) { (None, Some(sought::Sought::new(prog, &img)?)) } else { (Some(resume::view(prog, img.state_in_place())?), None) };
    let workers = view.as_ref().map(resume::View::workers).unwrap_or_default();
    let shards: Vec<Shard> = workers.iter().map(|w| Shard::Lazy(w)).chain(sought.iter().map(|s| Shard::Lazy(s))).collect();
    let at = view.as_ref().map(|v| &v.at).or(sought.as_ref().map(|s| &s.at)).expect("one of them");
    if (sought.is_none() || !whynots.is_empty()) && prog.hole.is_some_and(|h| shards.iter().any(|sh| sh[h].n > sh[h].dead_n)) {
        return Err("it holds unknowns".into());
    }
    let mut asked = Vec::new();
    for q in questions {
        let a = ask::answer(&rels, img.coned, false, q)
            .or_else(|| s.ask_called(q, |e, l| wn::unfold(e, prog, &shards, l)))
            .or_else(|| ask::unheld(prog, q))
            .ok_or_else(|| format!("{q} is not in its rows"))?;
        let at = ask::places(&rels, &a, q);
        asked.push((q.clone(), a, at));
    }
    let native = walk_whynots(s, prog, &shards, &[], &Default::default(), whynots, bounds);
    whynot::vias(s, prog, &shards);
    whynot::marks(s, prog);
    let told = tell_whys(s, prog, &shards, at, whys).map_err(|q| format!("why of {q} is not told in place"))?;
    *HANDED_WHY.lock().unwrap() = told;
    *HANDED_WHYNOT.lock().unwrap() = whynots.iter().cloned().zip(native).collect();
    *HANDED_ASK.lock().unwrap() = asked;
    Ok(())
}

/// The rows of every relation as the detection report reads them: a fact given when the world gave it, its
/// derivations those its rules found, the bytes the workers' tables hold.
fn census(prog: &Program, sets: &[Vec<store::Set>], base0: &[(String, usize, Vec<u64>)], h: &mut crate::term::Heap) -> crate::structures::Census {
    let given: HashSet<(&str, &[u64])> = base0.iter().flat_map(|(n, a, rows)| rows.chunks((*a).max(1)).filter(|_| *a > 0).map(move |r| (n.as_str(), r))).collect();
    let order = text_order::TextOrder::new(prog, &Shard::of(sets));
    let kept = whynot::Facts::of(prog);
    let mut facts = Vec::new();
    let mut terms = whynot::Terms::default();
    let mut bytes = 0;
    for (rel, r) in prog.rels.iter().enumerate() {
        let Some((name, book)) = r.name.strip_suffix(']').and_then(|n| n.split_once('[')) else { continue };
        if name.starts_with('$') {
            continue;
        }
        let (rs, ps) = (h.intern(name), h.intern(book));
        // in the order of their keys, as the session's store walks a relation (whynot::fill)
        let mut walk: Vec<(usize, usize)> = Vec::new();
        for (k, sh) in sets.iter().enumerate() {
            bytes += sh[rel].bytes().0 + sh[rel].bytes().1;
            walk.extend((0..sh[rel].n).filter(|&i| !sh[rel].superseded(i)).map(|i| (k, i)));
        }
        let key = |&(k, i): &(usize, usize)| -> Vec<u32> {
            let row = if sets[k][rel].w == 0 { &[][..] } else { sets[k][rel].row(i) };
            row.iter().enumerate().map(|(c, v)| order.rank(*v, c + 1 == row.len())).collect()
        };
        walk.sort_by_cached_key(key);
        {
            for (k, i) in walk {
                let set = &sets[k][rel];
                let row = if set.w == 0 { &[][..] } else { set.row(i) };
                if !kept.has(rel, set, row) {
                    continue;
                }
                // a derivation two workers or two rounds both found is one
                let mut ws: Vec<Vec<u64>> = set.witnesses(i).into_iter().filter(|w| ((w[0] & 0xffff_ffff) as usize) < prog.rules.len()).collect();
                ws.sort_unstable();
                ws.dedup();
                let firings = ws.len();
                let args = row.iter().map(|v| whynot::term_of(&mut (&mut *h, &mut terms), *v)).collect();
                facts.push(crate::structures::Fact { rel: rs, persp: ps, args, base: given.contains(&(r.name.as_str(), row)), firings });
            }
        }
    }
    crate::structures::Census::new(facts, Vec::new(), bytes)
}

/// Whether `n` holds what the kernel says of the rules, of which relations are given and of who may write a book.
fn says_rules(n: &str) -> bool {
    n.ends_with("[$kernel]") || n.starts_with("edb[") || n.starts_with("authority[")
}

/// The binary's own run of a question, which may be made again from its command line (`without_proofs`).
pub static VERB: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// This world is evaluated without its derivations though it seals none: they fitted neither the memory nor the disk,
/// and nothing here reads them.
static UNPROVED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether nothing the program says reads a derivation.
fn reads_no_proof(rules: &[plan::RRule], doms: usize, widens: usize) -> bool {
    let mut read = Vec::new();
    rules.iter().for_each(|r| plan::rb_rels(&r.body, &mut read));
    let book = ["derived_by", "dominated_by", "agg_cell", "agg_member", "agg_member_prem", "agg_sealed", "lattice_member", "lattice_member_prem"];
    doms + widens == 0 && !shrug::judged(rules) && !rules.iter().any(|r| r.head.rel == "explain_request[main]") && !read.iter().any(|r| book.contains(&r.split('[').next().unwrap_or_default()))
}

/// The run made again by its command line, keeping no derivation: they are what filled the machine.
fn without_proofs() {
    eprintln!("the explanations of this world fit neither the memory nor the disk: it is answered without them, and `rofl why` over it needs a larger machine");
    let mut c = this_binary();
    c.args(std::env::args().skip(1)).env("ROFL_MESH_UNPROVED", "1").env("ROFL_MESH_ANEW", "1");
    #[cfg(unix)]
    let e = std::os::unix::process::CommandExt::exec(&mut c);
    #[cfg(not(unix))]
    let e = match c.status() {
        Ok(st) => std::process::exit(st.code().unwrap_or(70)),
        Err(e) => e,
    };
    eprintln!("the run could not be made again: {e}");
}

/// Whether the world keeps no derivation: it says `sealed(provenance)`, or they do not fit.
fn seals(facts: &[(String, usize, Vec<u64>)]) -> bool {
    UNPROVED.load(std::sync::atomic::Ordering::Relaxed) || says_of_provenance(facts, "sealed[main]")
}

/// Whether the world says `sealed(provenance)`, or `kept(provenance)`: its derivations are recorded, not sought.
fn says_of_provenance(facts: &[(String, usize, Vec<u64>)], word: &str) -> bool {
    facts.iter().any(|(n, a, rows)| n == word && *a == 1 && rows.iter().any(|v| val::dict().text(*v).as_deref() == Some("provenance")))
}

fn excised(prog: &Program, sets: &[Vec<store::Set>], files: &[String], base0: &[(String, usize, Vec<u64>)], l: &str) -> Option<(Vec<String>, Vec<String>)> {
    // (what rests on a fact is read off the derivations, which a sealed world keeps none of)
    if !prog.wit {
        return None;
    }
    // (a fact taken out may take an unknown with it, and what that withheld comes: the world is evaluated without the fact)
    if prog.hole.is_some_and(|h| sets.iter().any(|w| w[h].n > 0)) {
        return None;
    }
    // (a world handed as a session has no texts to be read again without the fact: its files are what a round of it wrote)
    if files.is_empty() || world::GIVEN.lock().unwrap().is_some() {
        return None;
    }
    let after = world::load(files, &[l.to_string()], None).ok().filter(|w| w.not_given.is_empty())?;
    let rows = |fs: &[(String, usize, Vec<u64>)]| -> std::collections::BTreeSet<(String, usize, Vec<u64>)> {
        fs.iter().flat_map(|(n, a, rows)| {
            let a = *a;
            let rs: Vec<Vec<u64>> = if a == 0 { if rows.is_empty() { vec![] } else { vec![vec![]] } } else { rows.chunks(a).map(<[u64]>::to_vec).collect() };
            rs.into_iter().map(move |r| (n.clone(), a, r))
        }).collect()
    };
    let (b0, mut b1) = (rows(base0), rows(&after.facts));
    // (taking a fact out settles who asserted the rest, which the world as given does not hold)
    if !b0.iter().any(|x| x.0 == "asserted_by[$kernel]") {
        b1.retain(|x| x.0 != "asserted_by[$kernel]");
    }
    // a fact the world gains is fired, which a delta here does not yet
    if b1.difference(&b0).next().is_some() {
        return None;
    }
    let out: Vec<(usize, Vec<u64>)> = b0.difference(&b1).map(|(n, a, r)| prog.rel_ix.get(&(n.clone(), *a)).map(|&i| (i, r.clone()))).collect::<Option<_>>()?;
    let gone = delta::retract(prog, sets, &out)?;
    let mut by: BTreeMap<&str, Vec<&[u64]>> = BTreeMap::new();
    for (rel, row) in &gone {
        let n = &prog.rels[*rel].name;
        if !(n.starts_with('$') || n.contains("$lat") || n.contains("$wfs[") || n.contains('@')) {
            by.entry(n).or_default().push(row);
        }
    }
    let mut removed: Vec<String> = by.into_iter().flat_map(|(n, rows)| texts(n, rows.into_iter())).collect();
    removed.sort();
    removed.dedup();
    Some((removed, Vec::new()))
}

/// The facts `after` gives that `before` did not, and those `before` gave that `after` does not: `added` both
/// ways; a relation whose rows now are its rows then and more has none gone, and only its new rows are looked for.
fn diff(before: &[(String, usize, Vec<u64>)], after: &[(String, usize, Vec<u64>)]) -> (Vec<(String, usize, Vec<u64>)>, Vec<(String, usize, Vec<u64>)>) {
    let side = |fs: &[(String, usize, Vec<u64>)]| -> Vec<(String, usize)> {
        let mut keys: Vec<(String, usize)> = fs.iter().map(|(n, a, _)| (n.clone(), *a)).collect();
        keys.sort();
        keys.dedup();
        keys
    };
    let rows_of = |fs: &[(String, usize, Vec<u64>)], n: &str, a: usize| -> Vec<u64> {
        let parts: Vec<&Vec<u64>> = fs.iter().filter(|x| x.0 == n && x.1 == a).map(|x| &x.2).collect();
        if parts.len() == 1 { parts[0].clone() } else { parts.into_iter().flatten().copied().collect() }
    };
    let (mut come, mut went) = (Vec::new(), Vec::new());
    let mut keys = side(before);
    keys.extend(side(after));
    keys.sort();
    keys.dedup();
    for (n, a) in keys {
        let (was, now) = (rows_of(before, &n, a), rows_of(after, &n, a));
        let had = before.iter().any(|x| x.0 == n && x.1 == a);
        let has = after.iter().any(|x| x.0 == n && x.1 == a);
        if a == 0 {
            // a fact of no argument is the relation's entry itself
            if has && !had { come.push((n.clone(), 0, Vec::new())); }
            if had && !has { went.push((n.clone(), 0, Vec::new())); }
            continue;
        }
        if was == now {
            continue;
        }
        let new_of = |from: &[u64], held: &[u64]| -> Vec<u64> {
            let held: crate::mesh::HashSet<&[u64]> = held.chunks(a).collect();
            let mut seen: crate::mesh::HashSet<&[u64]> = Default::default();
            from.chunks(a).filter(|r| !held.contains(r) && seen.insert(r)).flatten().copied().collect()
        };
        // (rows then, and after them the rows come: only these are looked for among the rows then)
        let (c, g) = match now.strip_prefix(was.as_slice()) {
            Some(tail) => {
                // (the few rows come looked for among the many there were, not these among those)
                let mut t: crate::mesh::HashSet<&[u64]> = tail.chunks(a).collect();
                for r in was.chunks(a) {
                    if t.is_empty() {
                        break;
                    }
                    t.remove(r);
                }
                (tail.chunks(a).filter(|r| t.remove(r)).flatten().copied().collect(), Vec::new())
            }
            None => (new_of(&now, &was), new_of(&was, &now)),
        };
        if !c.is_empty() { come.push((n.clone(), a, c)); }
        if !g.is_empty() { went.push((n, a, g)); }
    }
    (come, went)
}

/// The relations of which `given` holds more or fewer rows than `read`, each as `given` has it.
fn engine_gave(read: &[(String, usize, Vec<u64>)], given: &[(String, usize, Vec<u64>)]) -> Vec<(String, usize, Vec<u64>)> {
    let sizes = |fs: &[(String, usize, Vec<u64>)]| {
        let mut by: BTreeMap<(String, usize), usize> = BTreeMap::new();
        for (n, a, rows) in fs {
            *by.entry((n.clone(), *a)).or_default() += rows.len();
        }
        by
    };
    let (was, now) = (sizes(read), sizes(given));
    let moved = was.keys().chain(now.keys()).filter(|k| was.get(k) != now.get(k)).cloned().collect::<std::collections::BTreeSet<_>>();
    moved.into_iter().map(|(n, a)| {
        let rows = given.iter().filter(|f| f.0 == n && f.1 == a).flat_map(|f| f.2.iter().copied()).collect();
        (n, a, rows)
    }).collect()
}

/// The rows `after` gives that `before` does not, by relation.
fn added(before: &[(String, usize, Vec<u64>)], after: &[(String, usize, Vec<u64>)]) -> Vec<(String, usize, Vec<u64>)> {
    let mut by: crate::mesh::HashMap<(&str, usize), Vec<&Vec<u64>>> = Default::default();
    for (n, a, rows) in before {
        by.entry((n.as_str(), *a)).or_default().push(rows);
    }
    let mut out: Vec<(String, usize, Vec<u64>)> = Vec::new();
    for (n, a, rows) in after {
        let was = by.get(&(n.as_str(), *a)).map(Vec::as_slice).unwrap_or_default();
        if was.len() == 1 && was[0] == rows {
            continue;
        }
        let w = (*a).max(1);
        let held: crate::mesh::HashSet<&[u64]> = was.iter().flat_map(|r| r.chunks(w)).collect();
        let mut seen: crate::mesh::HashSet<&[u64]> = Default::default();
        // a fact of no argument is the relation's entry itself
        let new: Vec<u64> = if *a == 0 {
            if was.is_empty() { vec![] } else { continue }
        } else {
            rows.chunks(w).filter(|r| !held.contains(r) && seen.insert(r)).flatten().copied().collect()
        };
        if *a == 0 || !new.is_empty() {
            match out.iter_mut().find(|l| l.0 == *n && l.1 == *a) {
                Some(l) => l.2.extend(new),
                None => out.push((n.clone(), *a, new)),
            }
        }
    }
    out
}

/// Whether the facts of relation `n` shape the program itself (its cone, its strata, its walls, what the engine says
/// of itself): a change to them is no delta.
pub(crate) fn shapes(n: &str) -> bool {
    ["asks[", "authority[", "edb[", "semantics[", "sealed[", "explain_request[", "stratum[", "unknown[", "shrug[", "scan_request[", "want_key["].iter().any(|p| n.starts_with(p)) || n.contains("[$") || n.contains("[profile]") || n.starts_with('?')
}

/// The N of `--hold N` or `--drop N`, or `^P` (then N is 1 and P kept).
fn pick_arg(args: &mut impl Iterator<Item = String>, pre: &mut Option<String>) -> u64 {
    let a = given(args.next(), "--hold|--drop|--drop-fresh N|^P");
    if let Some(p) = a.strip_prefix('^') {
        *pre = Some(p.to_string());
        return 1;
    }
    given(a.parse().ok(), "--hold|--drop|--drop-fresh N|^P")
}

/// Whether a base fact is held back or taken out: its hash divided by `n`, or a value of it begins with `pre`.
fn picked(row: &[u64], n: u64, pre: &Option<String>) -> bool {
    match pre {
        Some(p) => row.iter().any(|&v| {
            let mut s = String::new();
            val::dict().show(v, &mut s);
            s.starts_with(p.as_str())
        }),
        None => val::hash_row(9, row).is_multiple_of(n),
    }
}

/// Whether a wall cut the world: the step or row budget spent, or the memory, clock or nesting wall met.
fn cut_by_wall(prog: &plan::Program) -> bool {
    brk!("wall_unsaid" => false; true) && (eval::stopped() || prog.budget > 0 && prog.spent.load(std::sync::atomic::Ordering::Relaxed) > prog.budget)
}

fn wall_name(prog: &plan::Program) -> &'static str {
    if eval::MEM_WALL.load(std::sync::atomic::Ordering::Relaxed) {
        "memory_exhausted"
    } else if eval::CLOCK_WALL.load(std::sync::atomic::Ordering::Relaxed) {
        "budget_exhausted"
    } else if eval::NEST_WALL.load(std::sync::atomic::Ordering::Relaxed) {
        "nesting_exhausted"
    } else {
        prog.wall
    }
}

/// Says on stderr, by what bars them, the facts a `--hold` or `--drop` leaves in the world because a delta could not
/// take them: the declines a sweep would otherwise not see.
fn given_at_once(prog: &plan::Program, rows: &[(String, usize, Vec<u64>)], removes: bool) {
    let gate = delta::Gate::new(prog, false);
    let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
    for (n, a, r) in rows {
        let Some(why) = prog.rel_ix.get(&(n.clone(), *a)).and_then(|&x| if removes { gate.blocked(&[], &[x]) } else { gate.blocked(&[x], &[]) }) else { continue };
        *by.entry(why).or_default() += r.len().checked_div(*a).unwrap_or(1);
    }
    for (why, k) in by {
        eprintln!("then: {k} facts left as they are, not by delta: {why}");
    }
}

/// The facts a tick staged for the next, read from their file: a counting tag's derivations back under `p@count`.
fn staged_facts(f: &String) -> Result<Vec<(String, usize, Vec<u64>)>, String> {
    let st = world::load(std::slice::from_ref(f), &[], Some(true))?;
    let d = val::dict();
    let firing = (d.atom(&STAGED_FIRING[..STAGED_FIRING.len() - 1]), d.atom("$firing"));
    Ok(st.facts.into_iter().map(|(n, a, rows)| match n.split_once(STAGED_COUNT) {
        Some((r, b)) => {
            let rows = rows.into_iter().map(|v| match d.get(v) {
                Some(val::Entry::Func(f, args)) if f == firing.0 => d.func(firing.1, &args),
                _ => v,
            }).collect();
            (format!("{r}@count{b}"), a, rows)
        }
        None => (n, a, rows),
    }).collect())
}

pub fn declined(why: &str) -> ! {
    // a verb's kept world taken on by delta, declined only as the change is evaluated: the run is made again anew
    if HAND.load(std::sync::atomic::Ordering::Relaxed) && INNER.load(std::sync::atomic::Ordering::Relaxed) == 0 && matches!(*RESUMED.lock().unwrap(), Some(Ok(_))) {
        // (every worker meets the decline: the first runs the world anew, the rest wait for the process to end)
        static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if ONCE.swap(true, std::sync::atomic::Ordering::SeqCst) {
            loop {
                std::thread::park();
            }
        }
        eprintln!("the kept world is not taken on ({why}): computed anew");
        let st = this_binary().args(std::env::args().skip(1)).env("ROFL_MESH_ANEW", "1").status();
        exit_as(st);
    }
    quit(3, format!("then: not by delta: {why}"));
}

/// The world evaluated on mesh and handed back as a session holding every fact and derivation, for the question
/// verbs to answer and keep; `None` where mesh would evaluate it again in a child (the old engine then evaluates it),
/// and the process ended where the evaluation refused it.
pub fn evaluate(args: Vec<String>) -> Option<crate::session::Session> {
    HAND.store(true, std::sync::atomic::Ordering::Relaxed);
    AGAIN.lock().unwrap().clear();
    // (one evaluation after another in this process, an excise's: each begins at the first tick, with no tick before it)
    eval::TICK.store(0, std::sync::atomic::Ordering::Relaxed);
    shrug::PAST_HOLES.swap(None);
    why::PAST.swap(None);
    // (a file read alone to see what it says, an edited one, set the promises to its own)
    world::PROMISES.swap(None);
    label::ON.store(false, std::sync::atomic::Ordering::Relaxed);
    main(args);
    HANDED.lock().unwrap().take()
}

/// A world evaluated on mesh in this process (`rofl serve`), of its files or, given, of a session loaded and not
/// evaluated: the session handed back filled, and with `HOLD` set, the world kept in `HELD` for the questions asked
/// of it after. A run mesh would evaluate again in a child is run again here, the session given again. (A round
/// mesh runs in a child, `wfs::round_by`, reads the files: a world given has none.)
pub fn evaluate_given(front: Option<&mut crate::session::Session>, args: Vec<String>) -> Option<crate::session::Session> {
    let Some(f) = front else { return evaluate(args) };
    let on = On::of(&f.eval);
    // (a session opened from a world kept holds its conclusions: they are not given)
    // (who gave its facts a world is told where that is written, or the world held it goes on from was told it)
    let told = f.eval.store.rel_count(f.eval.v.asserted_by) > 0 || GOES_ON.lock().unwrap().as_ref().is_some_and(|l| l.asserted());
    let mut given = if told { f.fork() } else { f.fork_noted() }.eval;
    given.leave_given();
    *world::GIVEN.lock().unwrap() = Some(given);
    let r = evaluate(on.args().into_iter().chain(args).collect());
    world::GIVEN.lock().unwrap().take();
    r.map(|mut s| {
        (s.eval.mesh_tick_at, s.eval.mesh_from) = (f.eval.mesh_tick_at, f.eval.mesh_from.clone());
        s
    })
}

/// The tick a session is evaluated at, and what the ticks before left it (`Eval::mesh_from`), in files mesh reads.
struct On {
    at: u32,
    left: Option<(std::path::PathBuf, std::path::PathBuf)>,
}

impl On {
    fn of(e: &crate::engine::Eval) -> On {
        let Some(st) = &e.mesh_from else {
            // (a session's, or one opened again from a volume whose staged facts are its base)
            return On { at: e.store.tick, left: None };
        };
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let f = crate::tmp::at(&format!("rofl-tick-{n}.rofl"));
        let cf = crate::tmp::at(&format!("rofl-tick-{n}.carried"));
        // (what it staged is base in the session's store, as a volume keeps it, but for the derivations a counting tag
        // staged, no fact of that store, and the values staged into a lattice, contributions a whynot tells)
        let lattice = |l: &[u8]| std::str::from_utf8(l).ok().and_then(|l| l.split(['(', '[']).next()).and_then(|n| e.h.syms.find(n.trim())).is_some_and(|n| e.lat.algebra(n).cell.is_some());
        let counts: Vec<&[u8]> = st.staged.split_inclusive(|b| *b == b'\n').filter(|l| l.windows(STAGED_COUNT.len()).any(|w| w == STAGED_COUNT.as_bytes()) || lattice(l)).collect();
        put(&f, counts.concat());
        put(&cf, &st.carried);
        On { at: st.at, left: Some((f, cf)) }
    }

    fn args(&self) -> Vec<String> {
        let mut args = vec!["--tick-at".to_string(), self.at.to_string()];
        if let Some((f, cf)) = &self.left {
            args.extend(["--carried".to_string(), cf.to_string_lossy().into_owned(), "--staged-counts".into(), f.to_string_lossy().into_owned()]);
        }
        args
    }
}

impl Drop for On {
    fn drop(&mut self) {
        for f in self.left.iter().flat_map(|(f, cf)| [f, cf]) {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// THE KERNEL'S POLICY (safety.rofl) evaluated on mesh: the policy's store, its rules prepared, evaluated as a world
/// of its own inside the one being loaded, and handed back holding what it derives.
pub fn policy(mut e: crate::engine::Eval) -> crate::engine::Eval {
    let _one = alone();
    // (the world is held, so that a session's why and whynot are mesh's)
    let hold = true;
    // a world of its own keeps its workers' state, and takes a change on from the state kept before by delta (one
    // mesh declines so is the caller's to evaluate whole)
    let keep = hold && e.mesh_world && e.mesh_ticks == 0;
    let from = e.mesh_kept.clone().ok().filter(|_| keep);
    let from = from.as_deref().map(|k| k.0.as_path());
    let ticks = e.mesh_ticks;
    let went_on = e.mesh_from.clone();
    let on = On::of(&e);
    // (a world's walls and mode, as `rofl serve` gives them: one worker below the serve default, so a wall falls alike)
    let mut walls: Vec<String> = Vec::new();
    if e.mesh_world {
        if e.budget < i64::MAX {
            if e.budget < 200_000_000 {
                walls.extend(["-w".into(), "1".into()]);
            }
            walls.extend(["--budget".into(), e.budget.to_string()]);
        }
        if e.space < i64::MAX {
            walls.extend(["--space".into(), e.space.to_string()]);
        }
        if matches!(e.mode, crate::engine::Mode::Strata) {
            walls.push("--strata".into());
        }
    }
    let views: std::collections::HashSet<String> = crate::structure::viewed(&e.h, &e.v, &mut e.store).into_iter().map(|r| e.h.name(r).to_string()).collect();
    walls.extend(e.asked_views.iter().filter(|n| views.contains(*n) || LEDGERS.iter().any(|l| l.0 == n.as_str())).flat_map(|n| ["--asks".to_string(), n.clone()]));
    let (s, mut held, rows, at, (state, taken), cone) = scoped(|| {
        *world::GIVEN.lock().unwrap() = Some(e);
        HOLD.store(hold, std::sync::atomic::Ordering::Relaxed);
        let _rounds = ByCaller::set();
        let mut args = walls;
        args.push("--world".into());
        if hold {
            // (the store filled as a question mesh cannot answer from its rows fills it: what the session asks on demand reads it)
            args.push("--fill".into());
        }
        if ticks > 0 {
            args.extend(["--ticks".to_string(), ticks.to_string()]);
        }
        args.extend(on.args());
        HANDED_TICK.lock().unwrap().take();
        if keep {
            args.push("--keep-state".into());
        }
        // (a world kept by `--kept F` and evaluated anew writes its layers beside F, and a run of it stopped is taken up)
        let clock = CLOCK.swap(0, std::sync::atomic::Ordering::Relaxed);
        if clock > 0 {
            args.extend(["--budget".to_string(), format!("{}s", clock.div_ceil(1000))]);
        }
        if let Some(c) = CHECKPOINT.lock().unwrap().take().filter(|_| from.is_none()) {
            args.extend(["--checkpoint".to_string(), c]);
        }
        if let Some(f) = from {
            args.extend(["--resume".to_string(), f.to_string_lossy().into_owned()]);
        }
        // (a change declined leaves its own behind, and the run made anew after it takes nothing on)
        RESUMED.lock().unwrap().take();
        HANDED_CONE.lock().unwrap().take();
        let s = evaluate(args);
        let state = (HANDED_RESUME.lock().unwrap().take().map(|s| s.map(resume::Given::whole)), from.and_then(|_| RESUMED.lock().unwrap().take()));
        (s, HELD.lock().unwrap().take(), HANDED_ROWS.lock().unwrap().take(), eval::TICK.load(std::sync::atomic::Ordering::Relaxed), state, HANDED_CONE.lock().unwrap().take())
    });
    drop(on);
    let reached = HANDED_TICK.lock().unwrap().take().map(Arc::new);
    let rows = rows.or_else(|| held.as_mut().and_then(|h| h.rows.take()));
    // (a world a wall cut keeps no rows of its own: the store mesh filled is what it holds)
    let (Some(mut s), true) = (s, rows.is_some() || hold) else { panic!("the kernel's policy was handed to mesh and not evaluated there") };
    let mut h = std::mem::take(&mut s.eval.h);
    let (mut args, mut terms) = (Vec::new(), whynot::Terms::default());
    for r in rows.iter().flat_map(|r| r.rows()) {
        let Some((rel, book)) = r.name.split_once('[') else { continue };
        if rel.contains(['$', '@']) {
            continue;
        }
        let (rel, persp) = (h.intern(rel), h.intern(book.trim_end_matches(']')));
        for row in r.rows.chunks(r.arity.max(1)).take(if r.arity == 0 { r.n.min(1) } else { usize::MAX }) {
            args.clear();
            args.extend(row.iter().take(r.arity).map(|v| whynot::term_of(&mut (&mut h, &mut terms), *v)));
            s.eval.store.put(&h, rel, persp, &args, 0);
        }
    }
    // mesh's own cone where it cut one; else the front end's, which left out what the asks do not reach
    if let Some(c) = cone {
        // (a relation a book of which the front end left out is not in the cone whole, as one mesh left a book of is not)
        s.eval.cone = Some(c.iter().map(|n| h.intern(n)).filter(|r| !s.eval.left_out_of(*r)).collect());
    }
    s.eval.h = h;
    (s.eval.mesh_ticks, s.eval.mesh_tick_at) = (ticks, at as u32);
    s.eval.mesh_from = reached.or(went_on);
    s.eval.held = held.map(|mut h| {
        h.rows = rows;
        Arc::new(h)
    });
    s.eval.mesh_taken = taken;
    s.eval.mesh_kept = match (&s.eval.held, state) {
        (Some(h), Some(Ok(st))) if !st.is_empty() => {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let p = crate::tmp::at(&format!("rofl-kept-{}.mesh", NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
            match h.keep(&p.to_string_lossy(), &st) {
                true => Ok(Arc::new(held::Kept(p))),
                false => Err("its rows were not kept"),
            }
        }
        (_, Some(Err(why))) => Err(why),
        _ => Err("it was evaluated in ticks or as the kernel's own"),
    };
    s.eval
}

/// Whether the rows ask nothing more of the outside: no want, and every scan requested done or failed. The session is
/// then not filled with every row only to be told so (excalidraw 220 files: 25 s of 37).
fn asks_nothing(prog: &Program, results: &[store::Gathered]) -> bool {
    fn rows<'a>(prog: &'a Program, results: &'a [store::Gathered], base: &'static str) -> impl Iterator<Item = (&'a str, usize, &'a [u64])> + 'a {
        prog.rels.iter().enumerate().filter_map(move |(i, r)| {
            let (name, book) = r.name.strip_suffix(']')?.split_once('[')?;
            (name == base).then(|| (book, r.arity.max(1), &results[r.fin.unwrap_or(i)].2[..]))
        })
    }
    let rows = |base| rows(prog, results, base);
    if rows("want_of").chain(rows("want_key")).any(|(_, _, v)| !v.is_empty()) {
        return false;
    }
    let done: std::collections::HashSet<(&str, u64, u64)> = rows("scan_done").chain(rows("scan_failed")).filter(|x| x.1 >= 2).flat_map(|(b, a, v)| v.chunks(a).map(move |r| (b, r[0], r[1]))).collect();
    rows("scan_request").filter(|x| x.1 == 2).all(|(b, a, v)| v.chunks(a).all(|r| done.contains(&(b, r[0], r[1]))))
}

/// Whether the profile asked for is what the rules spent alone, without the census of the rows (`rofl explain`).
pub static COSTS_ALONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The profile of an evaluation handed back (`--profile-hand`).
pub static PROFILED: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// The kernel's policy evaluated again on mesh and profiled: its profile's facts, the relations of its own book
/// censused under the book `safety` (engine/cost.rs, `kernel_profile_text`).
pub fn policy_profile(e: crate::engine::Eval) -> (crate::engine::Eval, String) {
    let _one = alone();
    let (s, text) = scoped(|| {
        *world::GIVEN.lock().unwrap() = Some(e);
        (evaluate(vec!["--world".into(), "--profile-hand".into()]), PROFILED.lock().unwrap().take())
    });
    let (Some(s), Some(text)) = (s, text) else { panic!("the kernel's policy was handed to mesh and not profiled there") };
    // a relation's census names its book second: the policy's own are the book `safety`
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = ["rows[profile](", "base[profile](", "selects[profile](", "distinct[profile]("].iter().filter_map(|p| rest.find(p).map(|i| (i, p.len()))).min() {
        let (i, n) = at;
        out.push_str(&rest[..i + n]);
        rest = &rest[i + n..];
        let r = rest.find(", ").unwrap_or(0);
        out.push_str(&rest[..r]);
        rest = &rest[r..];
        if let Some(b) = rest[2..].find(", ") {
            out.push_str(", safety");
            rest = &rest[2 + b..];
        }
    }
    out.push_str(rest);
    (s.eval, out)
}

/// The round of a world that asks the outside, evaluated again in this process with the answers of the last.
static REQ_ROUND: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

static ARGV: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// the arguments `rofl mesh` was given, which a round run in a child is given again
fn argv() -> std::vec::IntoIter<String> {
    ARGV.lock().unwrap().clone().into_iter()
}

/// The first of the processes of a world goes on without the others, who are done.
fn left_alone(why: &str) {
    eprintln!("the first process evaluates the world alone: {why}");
    std::env::remove_var("ROFL_NODE");
    std::env::remove_var("ROFL_STORE");
}

/// this binary as `rofl mesh`, for a round run in a child
fn me(kind: &str) -> std::process::Command {
    if plan::LIVE.load(std::sync::atomic::Ordering::Relaxed) {
        declined(&format!("it is evaluated in rounds of processes of its own: {kind}"));
    }
    if INNER.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        quit(70, format!("a run inside another went to a round of its own process ({:?})", ARGV.lock().unwrap()));
    }
    let mut c = this_binary();
    c.arg("mesh");
    c
}

const STAGED_COUNT: &str = "__staged_count";
const STAGED_FIRING: &str = "staged__firing(";

/// How many relations a world evaluated again, the others taken as a kept one holds them (`--layers`), and which of
/// them the change is in; or why none was taken.
#[allow(clippy::type_complexity)]
pub static TAKEN: std::sync::Mutex<Option<Result<(usize, Vec<String>), String>>> = std::sync::Mutex::new(None);

/// What `RESUMED` says of a world walked in place, its image read only where the answer goes.
pub const IN_PLACE: &str = "in place";


pub fn main(args: Vec<String>) {
    // (a world inside another is of the phase it is evaluated in)
    let phase = |p| if INNER.load(std::sync::atomic::Ordering::SeqCst) == 0 { crate::phase::enter(p); };
    phase(crate::phase::Phase::Open);
    let given_args = args.clone();
    *ARGV.lock().unwrap() = args;
    eval::hear();
    // past the memory wall this process spills, the kernel's evaluation of the world it loads included
    if !spill::off() {
        crate::engine::WALL_SPILLS.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let mut workers = 1usize;
    let mut print: Vec<String> = Vec::new();
    let mut use_world = false;
    let mut state = false;
    let mut keys = false;
    let mut ask: Vec<String> = Vec::new();
    // the relations the requests of an explained world name: in its cone beside what it asks
    let mut questions: Vec<String> = Vec::new();
    let mut excises: Vec<String> = Vec::new();
    // the base facts as the world gave them, which an excise takes one out of
    let mut base0: Vec<(String, usize, Vec<u64>)> = Vec::new();
    let mut fill = false;
    // `--then F`: the facts F adds given after the fixpoint, evaluated by delta (a check's oracle)
    let mut then: Option<String> = None;
    let mut resume_from: Option<String> = None;
    let mut layers_from: Option<String> = None;
    let mut raise = false;
    let mut seek = false;
    let mut keep_state = false;
    let mut checkpoint: Option<String> = None;
    let mut beside = false;
    let mut resumed: Option<resume::State> = None;
    let mut then_rows: Vec<(String, usize, Vec<u64>)> = Vec::new();
    let mut gone_rows: Vec<(String, usize, Vec<u64>)> = Vec::new();
    let mut hold = 0u64;
    let mut drop_n = 0u64;
    let mut churn = 0u64;
    let mut churned: Vec<[Vec<(String, usize, Vec<u64>)>; 2]> = Vec::new();
    // `--live`: the world stays after the fixpoint and takes edits of its files on stdin (live.rs)
    let mut resident = false;
    // `--socket P --idle N`: the live world answers on a Unix socket until none comes for N seconds (`rofl ask`)
    let mut socket: Option<String> = None;
    let mut idle: u64 = 600;
    let mut live_base: Arc<resume::Facts> = Default::default();
    let mut live_rules: Vec<String> = Vec::new();
    let mut pick_pre: Option<String> = None;
    let mut drop_fresh = false;
    let mut asked_also: Vec<String> = Vec::new();
    let mut asks_given: Vec<String> = Vec::new();
    let mut verb_cone = false;
    let mut kept_ask = 0..0;
    let mut whys: Vec<(String, bool)> = Vec::new();
    let mut budget = 0u64;
    let mut space = 0u64;
    // the stock evaluator: a program its stratum table cannot order is refused
    let mut strata = false;
    let mut asks_out = false;
    let mut whynots: Vec<(String, bool)> = Vec::new();
    let mut bounds = crate::engine::WhynotBounds::default();
    // `explain_request(Kind, Atom)` answered after the evaluation and read by a second one, as `rofl load --explain`
    let mut explain = false;
    let mut retract: Vec<String> = Vec::new();
    // `--ticks N`: N boundaries crossed, each tick's `@next` conclusions the next one's facts, as `rofl load --ticks`;
    // the last is evaluated as the harness's tickAdvance leaves it
    let mut ticks = 0u32;
    let mut hand_state = false;
    let mut propose: Option<usize> = None;
    let mut staged: Option<String> = None;
    let mut carried: Option<String> = None;
    let mut staged_counts: Option<String> = None;
    let mut explained: Option<String> = None;
    // under `semantics(well_founded)`: a round of the alternation, its assumption read from a file and what it
    // concludes written to another, and whether the level that reads `unknown` is left out
    let mut wfs_child: Option<(String, String)> = None;
    let mut wfs_lower = false;
    let mut ds_child: Option<(String, String)> = None;
    // `--shrug-round IN OUT`: the evaluation whose holes and unknowns the shrug rows are written from, for the
    // evaluation whose rules read them
    let mut shrug_child: Option<(String, String)> = None;
    let mut cells_child: Option<(String, String)> = None;
    // `--profile-round OUT`: the evaluation whose profile the rules that read the book `profile` read, written to OUT
    let mut profile_child: Option<String> = None;
    // `--widen-round GIVEN OUT`: an evaluation that widens the hulls declared `widen N`, or under a descent holds
    // the widened cells GIVEN names and gathers what the rules give them; OUT says which and what
    let mut widen_child: Option<(String, String)> = None;
    // `--holed F`: the lattice cells an evaluation before left holes, held unknown in this one
    let mut holed: Option<String> = None;
    // the holes of the ticks before this one: in its answer, not in what its rules or shrugs read
    let mut past_holes: Vec<u64> = Vec::new();
    // `--below F`: a world of its own (boot and F) evaluated first, what its own rules conclude and what it leaves
    // undefined fed to this one as base facts, as `rofl load --below`; `--below-of RULES OUT` is that evaluation
    let mut below: Vec<String> = Vec::new();
    let mut below_of: Option<(String, String)> = None;
    let mut wfs: Option<world::Wfs> = None;
    // the relations a question unfolds: views, and those answered on demand with an answer that is not ground
    let mut on_demand: BTreeMap<(String, usize), Vec<String>> = Default::default();
    let mut session: Option<crate::session::Session> = None;
    // what a world that takes its changes itself says its cells sealed at
    let mut rounds: Option<warm::Rounds> = None;
    let mut called: std::collections::HashSet<String> = Default::default();
    let mut left_out: std::collections::HashSet<String> = Default::default();
    let mut view_turns: std::collections::HashSet<String> = Default::default();
    let mut files = Vec::new();
    let mut args = argv();
    while let Some(a) = args.next() {
        match a.as_str() {
            "-w" => workers = given(args.next().and_then(|n| n.parse().ok()), "-w N"),
            "--print" => print.push(given(args.next(), "--print REL")),
            "--world" => use_world = true,
            "--keys" => keys = true,
            // every row of the world, as `rofl load` prints it, in place of the census
            "--hand-state" => hand_state = true,
            // `--propose MIN`: the detection report over the rows, relations of at least MIN rows
            "--propose" => propose = args.next().and_then(|n| n.parse().ok()),
            // a file refused ends the run (exit 2), as `rofl load` says it; `--door-json` says it as a JSON line too
            "--door" => world::DOOR.store(true, std::sync::atomic::Ordering::Relaxed),
            "--door-json" => {
                world::DOOR.store(true, std::sync::atomic::Ordering::Relaxed);
                world::JSON.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            "--state" => {
                state = true;
                world::DOOR.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            "--ask" => ask.push(given(args.next(), "--ask REL")),
            "--question" => questions.push(given(args.next(), "--question L")),
            // the session handed is to hold every fact: a question mesh does not answer yet reads it
            "--fill" => fill = true,
            "--then" => then = Some(given(args.next(), "--then FILE")),
            // `--resume F`: the world kept at F, its state taken on by delta where its rules are this run's
            // `--layers F`: where the world is not taken on by delta, what no change reaches is taken from the kept F
            // and the rest evaluated (mesh/layers.rs)
            "--layers" => layers_from = Some(given(args.next(), "--layers F")),
            "--resume" => resume_from = Some(given(args.next(), "--resume F")),
            // `--raise F`: the world kept at F, nothing it was computed from changed since
            "--raise" => {
                resume_from = Some(given(args.next(), "--raise F"));
                raise = true;
            }
            // `--resume-beside F`: the same, F kept from other files, so no base where the facts gone are many
            "--resume-beside" => {
                resume_from = Some(given(args.next(), "--resume-beside F"));
                beside = true;
            }
            // the workers' state handed back, for the world kept to hold
            // `--seek`: its derivations are not kept but sought when a why asks them (mesh/sought.rs)
            "--seek" => seek = true,
            "--keep-state" => keep_state = true,
            // `--checkpoint F`: each layer's state written to F where it costs no more than the time since the last,
            // and a run stopped taken up from it (mesh/checkpoint.rs)
            "--checkpoint" => checkpoint = Some(given(args.next(), "--checkpoint F")),
            "--live" => {
                resident = true;
                use_world = true;
                eval::BY_RULE.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            "--socket" => socket = Some(given(args.next(), "--socket P")),
            "--idle" => idle = given(args.next().and_then(|n| n.parse().ok()), "--idle N"),
            // `--churn N`: four changes after the fixpoint, every base fact whose hash N divides taken out and given
            // back, then so by another hash; the world must end as it began
            "--churn" => churn = given(args.next().and_then(|n| n.parse().ok()), "--churn N"),
            // `--hold N`: every base fact whose hash N divides is held back and given after the fixpoint
            // (`^P` for N: every base fact a value of which begins with P, as the nodes of one file)
            "--hold" => hold = pick_arg(&mut args, &mut pick_pre),
            // `--drop N`: every base fact whose hash N divides is taken out after the fixpoint
            "--drop" => drop_n = pick_arg(&mut args, &mut pick_pre),
            "--drop-fresh" => {
                drop_n = pick_arg(&mut args, &mut pick_pre);
                drop_fresh = true;
            }
            "--asked" => asked_also.push(given(args.next(), "--asked REL")),
            "--asks" => asks_given.push(given(args.next(), "--asks REL")),
            "--strata" => strata = true,
            // `--budget 1h` (s, m, h): the clock wall, the world stopped there as at the step wall, what it derived printed
            "--budget" => match args.next().as_deref().map(clock_ms) {
                Some(Ok(ms)) => eval::DEADLINE.store(ms, std::sync::atomic::Ordering::Relaxed),
                Some(Err(n)) => budget = n,
                None => quit(1, "usage: --budget N".into()),
            },
            "--space" => space = given(args.next().and_then(|n| n.parse().ok()), "--space N"),
            "--why" => whys.push((given(args.next(), "--why FACT"), false)),
            "--why-all" => whys.push((given(args.next(), "--why-all FACT"), true)),
            "--whynot" => whynots.push((given(args.next(), "--whynot FACT"), false)),
            "--whynot-all" => whynots.push((given(args.next(), "--whynot-all FACT"), true)),
            "--whynot-bounds" => {
                let mut n = || given(args.next().and_then(|n| n.parse().ok()), "--whynot-bounds DEPTH NODES");
                (bounds.max_depth, bounds.max_nodes) = (n(), n());
            }
            "--explain" => explain = true,
            "--retract" => retract.push(given(args.next(), "--retract FACT")),
            "--excise" => excises.push(given(args.next(), "--excise FACT")),
            // the mesh engine keeps no tick behind the one it evaluates: every retention is none
            "--retain" => {
                args.next();
            }
            "--ticks" => ticks = given(args.next().and_then(|n| n.parse().ok()), "--ticks N"),
            "--staged" => staged = Some(given(args.next(), "--staged FILE")),
            // the tick a staged world is, and the holes the tick before it left in what it staged
            "--tick-at" => eval::TICK.store(given(args.next().and_then(|n| n.parse().ok()), "--tick-at N"), std::sync::atomic::Ordering::Relaxed),
            "--carried" => carried = Some(given(args.next(), "--carried FILE")),
            // of a session's world, which holds the staged facts as its own
            "--staged-counts" => staged_counts = Some(given(args.next(), "--staged-counts FILE")),
            "--explained" => explained = Some(given(args.next(), "--explained FILE")),
            "--wfs-round" => wfs_child = Some((given(args.next(), "--wfs-round ASSUMED OUT"), given(args.next(), "--wfs-round ASSUMED OUT"))),
            "--wfs-lower" => wfs_lower = true,
            "--shrug-round" => shrug_child = Some((given(args.next(), "--shrug-round IN OUT"), given(args.next(), "--shrug-round IN OUT"))),
            "--cells-round" => cells_child = Some((given(args.next(), "--cells-round IN OUT"), given(args.next(), "--cells-round IN OUT"))),
            "--widen-round" => widen_child = Some((given(args.next(), "--widen-round GIVEN OUT"), given(args.next(), "--widen-round GIVEN OUT"))),
            "--profile-round" => profile_child = Some(given(args.next(), "--profile-round OUT")),
            // the profile handed to the caller (`policy_profile`), not written
            "--profile-hand" => profile_child = Some(String::new()),
            "--holed" => holed = Some(given(args.next(), "--holed FILE")),
            "--ds-round" => ds_child = Some((given(args.next(), "--ds-round GIVEN OUT"), given(args.next(), "--ds-round GIVEN OUT"))),
            "--below" => below.push(given(args.next(), "--below FILE")),
            "--below-of" => below_of = Some((given(args.next(), "--below-of RULES OUT"), given(args.next(), "--below-of RULES OUT"))),
            "--survey" => {
                let rest: Vec<String> = args.collect();
                survey::survey(&rest);
                return;
            }
            _ if a.starts_with('@') => match crate::md::libraries(&[a[1..].to_string()]) {
                Ok(fs) => files.extend(fs.into_iter().map(|f| f.to_string_lossy().into_owned())),
                Err(e) => {
                    quit(2, e.to_string());
                }
            },
            _ => files.push(a),
        }
    }
    #[cfg(unix)]
    if let Some(s) = socket.as_deref().filter(|_| resident) {
        crate::phase::begin(crate::phase::Phase::Open);
        live::found_at(s);
    }
    let t0 = Instant::now();
    let as_read = if resident { live::as_read(&files) } else { Default::default() };
    let mut trees: Vec<(String, String, String, String)> = Vec::new();
    let mut lemmas: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut lattices: Vec<(String, usize, String)> = Vec::new();
    let mut doms: Vec<plan::Dom> = Vec::new();
    let mut widens: Vec<(String, u64)> = Vec::new();
    let mut reads_holes = false;
    // what this tick began with, staged by the one before: a tick that stages it again is quiescent
    let mut staged_in: std::collections::BTreeMap<String, Vec<u64>> = Default::default();
    // whether this tick holds facts the next one does not
    let mut holds = false;
    // the same questions that keep the current engine's world below (a world that asks the outside is read again)
    // (a whynot walks the rows; where it falls back to the store, the fill puts the base rows there too)
    // (an ask comes here where the rows do not answer it: of a relation answered on demand)
    let in_place_tried = raise && (!whys.is_empty() || !whynots.is_empty() || questions.iter().any(|q| !q.starts_with("scan_failed")));
    world::SKIM.store(in_place_tried, std::sync::atomic::Ordering::Relaxed);
    *world::GIVEN_ONCE.lock().unwrap() = resume_from.as_deref().filter(|_| in_place_tried).and_then(|f| image::read(f).ok()).and_then(|img| resume::given(img.state_in_place()).ok()).unwrap_or_default();
    let whole = (HAND.load(std::sync::atomic::Ordering::Relaxed) && fill) || (!whys.is_empty() && !in_place_tried) || explain || cells_child.is_some() || profile_child.is_some() || strata;
    world::SESSION_WHOLE.store(whole, std::sync::atomic::Ordering::Relaxed);
    let mut fed_out = Vec::new();
    // (what the files that read as they did state is taken from the world kept, and they are not read)
    let kept_files = resume_from.as_deref().filter(|_| !in_place_tried && !whole).and_then(|f| image::read(f).ok()).and_then(|i| i.files_in_place()).map(Arc::new);
    *files::KEPT.lock().unwrap() = kept_files.clone();
    let mut by_file: Option<files::Files> = None;
    let (mut facts, mut rules): (Vec<(String, usize, Vec<u64>)>, Vec<plan::RRule>) = if use_world {
        *world::ASKED.lock().unwrap() = asks_given.iter().map(|r| r.split('[').next().unwrap_or(r).to_string()).collect();
        let mut w = world::load(&files, &retract, staged.is_some().then_some(false)).and_then(|w| match w.not_given.first() {
            Some((said, ..)) if below.is_empty() => Err(format!("retract {said}")),
            _ => Ok(w),
        });
        files::KEPT.lock().unwrap().take();
        fed_out = w.as_mut().map(|w| std::mem::take(&mut w.not_given)).unwrap_or_default();
        by_file = w.as_mut().ok().and_then(|w| w.files.take());
        if let Ok(w) = &mut w {
            called = w.session.eval.view_names();
            view_turns = w.session.eval.view_turns();
            // (and those a declaration keeps no rows of: that there are none is no answer)
            let sealed = crate::program::sealed_rels(&mut w.session.eval);
            called.extend(sealed.iter().map(|r| w.session.eval.h.name(*r).to_string()));
            // (nor of what is written of the evaluation only where something reads it: the session writes it to be asked)
            called.extend(LEDGERS.map(|l| l.0.to_string()));
            // (nor of what the world's own asks left out: the session refuses it)
            left_out = w.session.eval.left_out();
            called.extend(left_out.iter().filter(|n| !n.contains('/')).cloned());
        }
        world::SKIM.store(false, std::sync::atomic::Ordering::Relaxed);
        if eval::trace() {
            eprintln!("the world loaded in {:.2} s: rss {} MB, dictionary {:?}", t0.elapsed().as_secs_f64(), rss_mb(), val::dict().len());
        }
        let loaded = w.and_then(|mut w| {
            if let Some(f) = &staged {
                let facts = staged_facts(f)?;
                staged_in = facts.iter().map(|(n, a, rows)| {
                    let mut rs: Vec<&[u64]> = rows.chunks((*a).max(1)).collect();
                    rs.sort();
                    (n.clone(), rs.concat())
                }).filter(|x| !x.1.is_empty()).collect();
                w.facts.extend(facts);
            }
            Ok(w)
        });
        match loaded {
            Ok(mut w) => {
                holds = if staged.is_some() { !staged_in.is_empty() } else { w.ticked };
                if drop_n > 0 {
                    for (n, a, rows) in w.facts.iter().filter(|(n, a, _)| !shapes(n) && *a > 0) {
                        let gone: Vec<&[u64]> = rows.chunks(*a).filter(|r| picked(r, drop_n, &pick_pre)).collect();
                        if !gone.is_empty() {
                            gone_rows.push((n.clone(), *a, gone.concat()));
                        }
                    }
                    then = Some(String::new());
                    plan::LIVE.store(!drop_fresh, std::sync::atomic::Ordering::Relaxed);
                }
                // (one kept so is taken on so)
                let kept_rows = || resume_from.as_deref().and_then(|f| image::read(f).ok()).is_some_and(|i| resume::is_rows(i.state_in_place()));
                let ledger = |q: &String| LEDGERS.iter().any(|l| q.split(['(', '[']).next().is_some_and(|n| n.trim() == l.0));
                let asks_none = !says_of_provenance(&w.facts, "kept[main]") && whys.is_empty() && whynots.is_empty() && excises.is_empty() && !questions.iter().any(ledger) && propose.is_none() && !explain && !w.facts.iter().any(|(n, _, rows)| n == "explain_request[main]" && !rows.is_empty());
                let seeks = asks_none && seek && resume_from.is_none() && ticks == 0 && {
                    let why = sought::refused(&w.rules, &w.lattices);
                    if let Some(why) = why.as_ref().filter(|_| eval::trace()) {
                        eprintln!("its derivations are kept: {why}");
                    }
                    why.is_none()
                };
                let unproved = asks_none && (std::env::var_os("ROFL_MESH_UNPROVED").is_some() || kept_rows() || seeks) && reads_no_proof(&w.rules, w.doms.len(), w.widens.len());
                if INNER.load(std::sync::atomic::Ordering::SeqCst) == 0 {
                    UNPROVED.store(unproved, std::sync::atomic::Ordering::Relaxed);
                }
                if keep_state || resume_from.is_some() {
                    // (a world raised to stay live holds its facts once, for its edits)
                    if !resident {
                        base0 = w.facts.clone();
                    }
                    // (a world that keeps its rows alone is taken on from them: its evaluation prepares nothing)
                    plan::LIVE.store(resume_from.is_some() || !seals(&w.facts), std::sync::atomic::Ordering::Relaxed);
                }
                plan::HANDED_ON.store(keep_state && resume_from.is_none() && then.is_none() && staged.is_none() && !resident && churn == 0 && hold == 0, std::sync::atomic::Ordering::Relaxed);
                if resident {
                    live_base = Arc::new(w.facts.clone());
                    live_rules = w.rules.iter().map(|r| r.text.clone()).collect();
                    then = Some(String::new());
                    plan::LIVE.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                if churn > 0 {
                    for seed in [9, 10] {
                        let mut out = Vec::new();
                        for (n, a, rows) in w.facts.iter().filter(|(n, a, _)| !shapes(n) && *a > 0) {
                            let gone: Vec<&[u64]> = rows.chunks(*a).filter(|r| val::hash_row(seed, r).is_multiple_of(churn)).collect();
                            if !gone.is_empty() {
                                out.push((n.clone(), *a, gone.concat()));
                            }
                        }
                        churned.push([out.clone(), Vec::new()]);
                        churned.push([Vec::new(), out]);
                    }
                    then = Some(String::new());
                    plan::LIVE.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                if hold > 0 {
                    for (n, a, rows) in w.facts.iter_mut().filter(|(n, _, _)| !shapes(n)) {
                        let (keep, held): (Vec<&[u64]>, Vec<&[u64]>) = rows.chunks((*a).max(1)).partition(|r| !picked(r, hold, &pick_pre));
                        if !held.is_empty() && *a > 0 {
                            then_rows.push((n.clone(), *a, held.concat()));
                            *rows = keep.concat();
                        }
                    }
                    then = Some(String::new());
                    plan::LIVE.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                // what the front end said of the program, as `rofl load` says it (a hand's caller says it itself)
                if !HAND.load(std::sync::atomic::Ordering::Relaxed) && state {
                    for d in &w.session.eval.diags {
                        eprintln!("diag: {d}");
                    }
                }
                if w.skipped > 0 {
                    eprintln!("left out: {} rules that are unsafe or conclude in the next tick, as the current engine leaves them", w.skipped);
                }
                trees = w.trees;
                lattices = w.lattices;
                doms = w.doms;
                widens = w.widens;
                reads_holes = w.session.eval.pruned_reads_hole;
                lemmas = w.lemmas;
                wfs = w.wfs;
                on_demand = w.on_demand;
                // the current engine's world is kept only for a question that walks it
                // a world that asks the outside (a scan, a want of an adapter) is answered round by round, as the current engine does
                let out = |n: &str| n.starts_with("want_key[") || n.starts_with("scan_request[");
                asks_out = w.rules.iter().any(|r| out(&r.head.rel)) || w.facts.iter().any(|(n, _, rows)| out(n) && !rows.is_empty());
                if (resident || WARM.load(std::sync::atomic::Ordering::Relaxed)) && w.rules.iter().any(|r| r.reads(&warm::is_cell)) {
                    rounds = Some(w.session.eval.rounds_by_name());
                }
                if HAND.load(std::sync::atomic::Ordering::Relaxed) || !whys.is_empty() || !whynots.is_empty() || explain || cells_child.is_some() || profile_child.is_some() || strata || asks_out {
                    session = Some(w.session);
                }
                if !excises.is_empty() || propose.is_some() {
                    base0 = w.facts.clone();
                }
                if let Some(f) = then.as_ref().filter(|_| hold == 0 && drop_n == 0 && churn == 0 && !resident) {
                    let mut all = files.clone();
                    all.push(f.clone());
                    (then_rows, gone_rows) = match world::load(&all, &retract, None) {
                        Ok(after) if after.rules.iter().map(|r| &r.text).eq(w.rules.iter().map(|r| &r.text)) => (added(&w.facts, &after.facts), added(&after.facts, &w.facts)),
                        Ok(_) => declined("it changes the rules"),
                        Err(e) => declined(&e.to_string()),
                    };
                    plan::LIVE.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                (w.facts, w.rules)
            }
            Err(e) => {
                quit(2, format!("refused: {e}"));
            }
        }
    } else {
        read_texts(&files, workers)
    };
    let mut staged_said = staged_in.clone();
    if let Some(f) = staged_counts.filter(|f| !text_of_file(f).is_empty()) {
        match staged_facts(&f) {
            Ok(more) => {
                let (counts, values): (Vec<_>, Vec<_>) = more.into_iter().partition(|x| x.0.contains("@count["));
                facts.extend(counts);
                staged_said = values.into_iter().map(|(n, _, rows)| (n, rows)).collect();
            }
            Err(e) => quit(2, format!("refused: {e}")),
        }
    }
    if let Some(f) = &carried {
        let d = val::dict();
        let (why, rest): (Vec<_>, Vec<_>) = wfs::read(f).into_iter().partition(|x| x.0 == "$why");
        let past = why.iter().flat_map(|x| x.2.chunks(2).filter_map(|r| Some((d.text(r[0])?, d.text(r[1])?)))).collect();
        why::PAST.put(past);
        let (past, rest): (Vec<_>, Vec<_>) = rest.into_iter().partition(|x| x.0 == "$past_holes");
        past_holes = past.into_iter().flat_map(|x| x.2).collect();
        shrug::PAST_HOLES.put(past_holes.chunks(2).map(|r| (r[0], r[1])).collect());
        facts.push(("hole[$kernel]".to_string(), 2, past_holes.clone()));
        facts.extend(rest);
    }
    let mut fed_below = Vec::new();
    for f in below.iter().filter(|_| wfs_child.is_none()) {
        match wfs::below(&files, f, &rules) {
            Ok(more) => fed_below.extend(more),
            Err(e) => {
                quit(2, format!("refused: below: {f}: {e}"));
            }
        }
    }
    for (said, rel, row) in &fed_out {
        let mut out = false;
        for (_, a, rows) in fed_below.iter_mut().filter(|x| x.0 == *rel && x.1 == row.len() && x.1 > 0) {
            let kept: Vec<u64> = rows.chunks(*a).filter(|r| r != row).flatten().copied().collect();
            out |= kept.len() < rows.len();
            *rows = kept;
        }
        if !out {
            quit(2, format!("refused: retract {said}"));
        }
    }
    facts.extend(fed_below.iter().cloned());
    // what the world below concludes comes in by the door, signed `below`, where a rule reads who asserted it
    if !fed_below.is_empty() && rules.iter().any(|r| r.text.contains("asserted_by")) {
        let d = val::dict();
        let mut rows = Vec::new();
        for (name, a, rs) in fed_below.iter().filter(|x| !x.0.starts_with('?') && x.0 != "edb[main]" && x.0 != "hole[$kernel]") {
            for row in rs.chunks(*a.max(&1)).filter(|_| *a > 0) {
                rows.extend([d.fact(name, row), d.atom("below"), val::int(0)]);
            }
        }
        facts.push(("asserted_by[$kernel]".to_string(), 3, rows));
    }
    // the relations a world below feeds: what its own rules conclude, a declaration the kernel reads left out
    let fed: std::collections::BTreeSet<String> = match &below_of {
        Some((theirs, _)) => {
            let theirs: std::collections::BTreeSet<String> = text_of_file(theirs).lines().map(String::from).collect();
            rules
                .iter()
                .filter(|r| !theirs.contains(&r.text) && !r.head.rel.starts_with('$') && !r.head.rel.contains("$wfs[") && !["semantics[", "sealed[", "stratum["].iter().any(|d| r.head.rel.starts_with(d)))
                .map(|r| r.head.rel.clone())
                .collect()
        }
        None => Default::default(),
    };
    let mut wfs_undefined: crate::mesh::HashSet<(String, u64)> = Default::default();
    let mut declared: Vec<(String, usize)> = on_demand.keys().cloned().collect();
    if let Some(w) = &wfs {
        // a nullary relation is its presence: declared, not given
        for (n, a) in &w.negated {
            if *a > 0 {
                facts.push((world::wfs_name(n), *a, Vec::new()));
            } else {
                declared.push((world::wfs_name(n), 0));
            }
        }
        match &wfs_child {
            Some((assumed, _)) => {
                facts.extend(wfs::read(assumed));
                if wfs_lower {
                    rules.retain(|r| !w.cone.contains(&r.text));
                }
            }
            None => match wfs::drive(w, &facts, &fed_below) {
                Ok(more) => {
                    let d = val::dict();
                    for (n, _, rows) in more.iter().filter(|x| x.0.starts_with("unknown[")) {
                        wfs_undefined.extend(rows.iter().map(|v| (n.clone(), *v)));
                    }
                    let _ = d;
                    facts.extend(more)
                }
                Err(e) => {
                    quit(2, format!("refused: {e}"));
                }
            },
        }
    }
    // the shrug rows the rules that read them read: written from an evaluation of the world before them
    // and for a why, which says a shrug's
    let asks_why = !whys.is_empty() || (!whynots.is_empty() && !widens.is_empty()) || explain || facts.iter().any(|(n, _, rows)| n == "explain_request[main]" && !rows.is_empty());
    let hand = HAND.load(std::sync::atomic::Ordering::Relaxed);
    let rules_read_shrug = rules.iter().any(|r| r.reads(&|n| n == "shrug[$kernel]"));
    let reads_shrug = asks_why || state || hand || keys || resident || rules_read_shrug;
    let first = shrug_child.is_none() && wfs_child.is_none() && ds_child.is_none() && below_of.is_none() && widen_child.is_none() && cells_child.is_none();
    // what no rule reads is written from this evaluation itself, after it: no evaluation before it is needed
    let shrug_after = reads_shrug && first && !rules_read_shrug && !facts.iter().any(|f| f.0 == "shrug[$kernel]" && !f.2.is_empty());
    if reads_shrug {
        facts.retain(|f| f.0 != "shrug[$kernel]");
        if first && !shrug_after {
            match wfs::shrug_round() {
                Ok(more) => facts.extend(more),
                Err(e) => {
                    quit(2, format!("refused: {e}"));
                }
            }
        }
        // (a round for the cells is given those of the run it is for: a count of them is a cell too)
        if let Some((given, _)) = cells_child.as_ref().filter(|_| brk!("cells_round_unshrugged" => false; true)) {
            facts.extend(wfs::read(given));
        }
        if !facts.iter().any(|f| f.0 == "shrug[$kernel]") {
            facts.push(("shrug[$kernel]".to_string(), 3, Vec::new()));
        }
        // the holes are what the rows are written from
        if !facts.iter().any(|f| f.0 == "hole[$kernel]" && f.1 == 2) {
            facts.push(("hole[$kernel]".to_string(), 2, Vec::new()));
        }
    }
    // a rule that reads the book `profile` of a world given none: the world is evaluated once to be profiled, and
    // again with its profile as facts, as `rofl load` writes it after the evaluation and reads it in the round after
    let given_profile = facts.iter().any(|f| prof::asked(&f.0) && !f.2.is_empty());
    let reads_profile = rules.iter().any(|r| r.reads(&|n| prof::asked(n)));
    if reads_profile && !given_profile && use_world && profile_child.is_none() && cells_child.is_none() && shrug_child.is_none() && wfs_child.is_none() && ds_child.is_none() && below_of.is_none() && widen_child.is_none() {
        let out = crate::tmp::at("mesh-profile.rofl");
        if hand {
            let code = inside(argv().chain(["--profile-round".to_string(), out.to_string_lossy().into_owned()]).collect());
            if code != 0 {
                let _ = std::fs::remove_file(&out);
                quit(code, "refused: the evaluation to be profiled failed".into());
            }
            again(argv().chain([out.to_string_lossy().into_owned()]).collect(), None);
            let _ = std::fs::remove_file(&out);
            return;
        }
        let st = me("--profile-round").args(argv()).arg("--profile-round").arg(&out).stdout(std::process::Stdio::null()).status();
        if !st.as_ref().is_ok_and(|s| s.success()) {
            quit(st.as_ref().ok().and_then(|s| s.code()).unwrap_or(70), format!("refused: the evaluation to be profiled failed ({st:?})"));
        }
        if hand {
            return;
        }
        let st = me("--profile-round").args(argv()).arg(&out).status();
        let _ = std::fs::remove_file(&out);
        exit_as(st);
    }
    let base_rows: BTreeMap<String, usize> = facts.iter().map(|(n, a, rows)| (n.clone(), if *a == 0 { 1 } else { rows.len() / a })).collect();
    if profile_child.is_some() {
        eval::PROFILE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // the cells as facts, for the rules that read them: written from an evaluation of the world before them; the
    // cells of the rules that conclude `@next` are the next tick's
    // (a question of what is written only where a rule reads it is such a reader)
    let names = |q: &String| q.split(['(', '[']).next().unwrap_or("").trim().to_string();
    let asked: std::collections::BTreeSet<String> = asks_given.iter().chain(&questions).map(names).collect();
    rules.extend(LEDGERS.into_iter().filter(|(n, _)| asked.contains(*n)).map(|(n, a)| plan::RRule {
        text: format!("{n} is asked"),
        head: plan::RawLit { rel: "$asked[$kernel]".into(), args: Vec::new() },
        body: vec![plan::RB::Pos(plan::RawLit { rel: plan::rel_name(n, "$kernel"), args: (0..a).map(plan::T::Var).collect() })],
        nvars: a as usize,
        names: (0..a).map(|i| format!("V{i}")).collect(),
        added: 0,
    }));
    let reads_cells = rules.iter().any(|r| r.reads(&|n| wfs::CELLS[..wfs::NOW].iter().any(|c| c.0 == n)));
    let mut next_cells: Vec<(String, usize, Vec<u64>)> = Vec::new();
    if reads_cells {
        if cells_child.is_none() && shrug_child.is_none() && wfs_child.is_none() && ds_child.is_none() && below_of.is_none() && widen_child.is_none() {
            let shrugs: Vec<_> = facts.iter().filter(|f| f.0 == "shrug[$kernel]" && rules_read_shrug).cloned().collect();
            match wfs::cells_round(&shrugs) {
                Ok(more) => {
                    for (n, a, rows) in more {
                        match wfs::CELLS.iter().position(|c| c.0 == n) {
                            Some(i) if i >= wfs::NOW => next_cells.push((wfs::CELLS[i - wfs::NOW].0.to_string(), a, rows)),
                            _ => facts.push((n, a, rows)),
                        }
                    }
                }
                Err(e) => {
                    quit(2, format!("refused: {e}"));
                }
            }
        }
        for (n, a) in &wfs::CELLS[..wfs::NOW] {
            if !facts.iter().any(|f| f.0 == *n) {
                facts.push((n.to_string(), *a, Vec::new()));
            }
        }
    }
    let given_shrugs: Vec<u64> = facts.iter().filter(|f| f.0 == "shrug[$kernel]").flat_map(|f| f.2.iter().copied()).collect();
    let stated: crate::mesh::HashSet<(String, u64)> = facts.iter().filter(|x| x.0.starts_with("unknown[") && x.1 == 1).flat_map(|x| x.2.iter().map(|v| (x.0.clone(), *v))).collect();
    if let Some(f) = &explained {
        let d = val::dict();
        let mut rows = Vec::new();
        for l in text_of_file(f).lines() {
            let x: Vec<&str> = l.splitn(4, '\t').collect();
            let line = String::from_utf8((0..x[3].len() / 2).map(|i| u8::from_str_radix(&x[3][2 * i..2 * i + 2], 16).unwrap()).collect()).unwrap();
            rows.extend([x[0].parse::<u64>().unwrap(), x[1].parse().unwrap(), val::int(x[2].parse().unwrap()), d.str(&line)]);
        }
        facts.push(("explained[$explain]".to_string(), 4, rows));
    }
    // a world that asks (`asks(R).`) runs only the rules its asked relations need, as the current engine does
    if ask.is_empty() {
        let d = val::dict();
        for (n, a, rows) in &facts {
            if n == "asks[main]" && *a == 1 {
                ask.extend(rows.iter().filter_map(|v| d.text(*v)));
            }
        }
        // and what the question verbs ask of a world they did not load into the session themselves
        verb_cone = ask.is_empty() && !asks_given.is_empty();
        ask.append(&mut asks_given);
        // (a world taken on from one kept under a cone keeps that cone and widens it by the question's: its rules are
        // the ones kept, and a why walks it in place; one that asks by its own `asks(R)` holds what they ask alone)
        if verb_cone && !ask.is_empty() {
            if let Some(heads) = resume_from.as_deref().and_then(|f| image::read(f).ok()).and_then(|img| resume::heads(img.state_in_place()).ok()) {
                kept_ask = ask.len()..ask.len() + heads.len();
                ask.extend(heads);
            }
        }
        // what a world asks is read before its rules run: a rule that concludes it keeps every rule
        if rules.iter().any(|r| r.head.rel == "asks[main]") {
            ask.clear();
        }
        // a relation the kernel writes of every rule's evaluation is asked: every rule is kept
        if ask.iter().any(|a| ["hole", "derived_by", "shrug", "unknown", "stratum", "unstratified", "edb", "dominated_by", "agg_cell", "agg_member", "agg_member_prem", "agg_sealed", "lattice_member", "lattice_member_prem"].contains(&a.split('[').next().unwrap_or(a))) {
            ask.clear();
        }
        // a relation `why` or `whynot` is asked of is in the cone, and so is a rule that asks one
        // whose request's relation is asked too (one it leaves to a variable may be any)
        let made: Vec<Option<String>> = rules.iter().filter(|r| r.head.rel == "explain_request[main]").map(|r| match r.head.args.get(1)? {
            plan::T::Func(name, _) => d.text(*name),
            plan::T::Const(v) => match d.get(*v) {
                Some(val::Entry::Func(name, _)) => d.text(name),
                _ => d.text(*v),
            },
            _ => None,
        }).collect();
        if made.contains(&None) {
            ask.clear();
        }
        if !ask.is_empty() && !made.is_empty() {
            ask.push("explain_request".to_string());
            ask.extend(made.into_iter().flatten());
        }
        // a relation answered on demand is solved over what its rules read
        let mut i = 0;
        while i < ask.len() {
            for ((n, _), reads) in &on_demand {
                if *n == ask[i] || n.split('[').next() == Some(ask[i].as_str()) {
                    let more: Vec<String> = reads.iter().filter(|r| !ask.contains(r)).cloned().collect();
                    ask.extend(more);
                }
            }
            i += 1;
        }
        if !ask.is_empty() {
            ask.append(&mut asked_also);
            // the plan's site places a value of the answer, whatever is asked
            for (n, a, rows) in &facts {
                if n == "site[fixpointplan]" && *a == 2 {
                    // (and the site itself, which a volume of the answer carries beside the rows that place it)
                    ask.push(n.clone());
                    ask.extend(rows.chunks(2).filter_map(|r| Some(brk!("asks_by_name" => d.text(r[0])?; format!("{}[{}]", d.text(r[0])?, d.text(r[1])?)))));
                }
                // (and the lines a definition is answered whole by)
                if n == "whole[fixpointplan]" && *a == 4 {
                    ask.push(n.clone());
                    ask.extend(rows.chunks(4).filter_map(|r| Some(format!("{}[{}]", d.text(r[2])?, d.text(r[3])?))));
                }
            }
            for (n, a, rows) in &facts {
                if n == "explain_request[main]" && *a == 2 {
                    ask.extend(rows.chunks(2).map(|r| {
                        let mut t = String::new();
                        d.show(r[1], &mut t);
                        t.split('(').next().unwrap_or("").trim().to_string()
                    }));
                }
            }
        }
    }
    // a level or a round run for another evaluation, with nothing of what is asked, is read by that one: it keeps every rule
    // (but the round of the shrugs, which is this evaluation's own program with its own cone)
    let is_asked = |n: &str| ask.iter().any(|a| a == n || n.split('[').next() == Some(a));
    if !first && shrug_child.is_none() && !rules.iter().any(|r| is_asked(&r.head.rel)) && !facts.iter().any(|f| is_asked(&f.0)) {
        ask.clear();
    }
    // a relation answered on demand is unfolded over a cone's rows where the cone was asked for all its rules read
    let mut unfolds: std::collections::HashSet<String> = on_demand.keys().map(|(n, _)| n.clone()).collect();
    if !ask.is_empty() {
        let held = |r: &String| ask.iter().any(|a| a == r || a.strip_prefix(r.as_str()).is_some_and(|n| n.starts_with('/')) || r.split('[').next() == Some(a.as_str()));
        while let Some(n) = on_demand.iter().find(|((n, _), reads)| unfolds.contains(n) && !held(n) && reads.iter().any(|r| !held(r) && !unfolds.contains(r))).map(|x| x.0.0.clone()) {
            unfolds.remove(&n);
        }
    }
    // the stock evaluator over a stratum table the program gives: a negation inside its own recursion is cut, its
    // answer undecided, and what rests on it unknown
    if strata && knob("MESH_CUT_NEG").is_some() {
        let mut reads: BTreeMap<String, Vec<String>> = BTreeMap::new();
        fn lits(b: &[plan::RB], out: &mut Vec<String>) {
            for x in b {
                match x {
                    plan::RB::Pos(l) | plan::RB::Neg(l) => out.push(l.rel.clone()),
                    plan::RB::Agg(a) => lits(&a.body, out),
                    plan::RB::Op(..) => {}
                }
            }
        }
        for r in &rules {
            lits(&r.body, reads.entry(r.head.rel.clone()).or_default());
        }
        let reaches = |a: &str, b: &str| {
            let mut seen = std::collections::BTreeSet::new();
            let mut todo = vec![a.to_string()];
            while let Some(x) = todo.pop() {
                if x == b {
                    return true;
                }
                if seen.insert(x.clone()) {
                    todo.extend(reads.get(&x).into_iter().flatten().cloned());
                }
            }
            false
        };
        let mut cut: BTreeMap<String, usize> = BTreeMap::new();
        // the rule whose negation came round is the root of what rests on it: `cut`, its cause `demand_cycle`
        let mut holes: Vec<u64> = Vec::new();
        let d = val::dict();
        for r in rules.iter_mut() {
            for b in r.body.iter_mut() {
                if let plan::RB::Neg(l) = b {
                    if reaches(&l.rel, &r.head.rel) {
                        let name = format!("$cut|{}", l.rel);
                        cut.insert(name.clone(), l.args.len());
                        *b = plan::RB::Pos(plan::RawLit { rel: name, args: l.args.clone() });
                        let h = [d.func(d.atom("$rule"), &[plan::rule_id(&r.text)]), d.atom("demand_cycle")];
                        if !holes.chunks(2).any(|x| x == h) {
                            holes.extend(h);
                        }
                    }
                }
            }
        }
        for (n, a) in cut {
            facts.push((format!("?{n}"), a, vec![eval::unk(); a]));
        }
        facts.push(("hole[$kernel]".to_string(), 2, holes));
    }
    let named: Vec<(String, usize)> = facts.iter().map(|(n, a, _)| (n.trim_start_matches('?').to_string(), *a)).chain(declared).collect();
    // provenance is kept unless the world seals it away
    let sealed = seals(&facts);
    // (or a walk over a world that keeps none: mesh/sought.rs)
    let sought = in_place_tried && resume_from.as_deref().and_then(|f| image::read(f).ok()).is_some_and(|i| resume::is_rows(i.state_in_place()));
    plan::BACK.store(sought || sealed && plan::LIVE.load(std::sync::atomic::Ordering::Relaxed) && (then.is_some() || resume_from.is_some()), std::sync::atomic::Ordering::Relaxed);
    let mut stood: Option<warm::Stood> = None;
    let mut goes_on = GOES_ON.lock().unwrap().take_if(|_| resume_from.as_deref() == Some(ON_HELD));
    let told = goes_on.as_mut().and_then(|l| l.moved.take());
    let says_asked = reads_cells && first && (resident || WARM.load(std::sync::atomic::Ordering::Relaxed));
    let build = |named: &[(String, usize)]| Program::build(named, &rules, &trees, &lattices, &doms, &ask, reads_holes, cells_child.is_some(), says_asked);
    // a world kept before keeps its relations in their places, one gone since a place no rule reads: what is kept of
    // them names them by it
    let kept_img = layers_from.as_deref().or(resume_from.as_deref()).and_then(|f| image::read(f).ok()).map(Arc::new);
    let built = build(&named).and_then(|p| {
        let names: Vec<(&str, usize)> = match (&goes_on, &kept_img) {
            (Some(h), _) => h.kept.rels.iter().map(|r| (r.0.as_str(), r.1)).collect(),
            (_, Some(img)) => img.names().collect(),
            _ => return Ok(p),
        };
        if names.iter().zip(&p.rels).all(|(x, r)| *x == (r.name.as_str(), r.arity)) && names.len() <= p.rels.len() {
            return Ok(p);
        }
        let was: Vec<(String, usize)> = names.into_iter().enumerate().map(|(i, (n, a))| (if p.rel_ix.contains_key(&(n.to_string(), a)) { n.to_string() } else { format!("$was{i}") }, a)).collect();
        build(&[was, named.clone()].concat())
    });
    let prog = match built {
        Ok(mut p) => {
            // the space is the rows held, the budget the steps taken: one wall, at the nearer; neither counts the
            // kernel's own rules
            if space > 0 || budget > 0 {
                if let Some(f) = files.iter().find(|f| std::path::Path::new(f).file_name().is_some_and(|n| n == "boot.rofl")) {
                    KERNEL_HEADS.set(kernel_heads(f, &rules));
                }
                p.unspaced = p.rels.iter().enumerate().map(|(i, r)| p.rels.iter().any(|l| l.fin == Some(i)) || r.name.contains("[$kernel]") || r.name.contains("[audit]") || KERNEL_HEADS.get().is_some_and(|k| k.contains(r.name.split('[').next().unwrap_or_default()))).collect();
            }
            p.stops_readers = !strata;
            if space > 0 && (budget == 0 || space < budget) {
                (p.budget, p.wall) = (space, "space_exhausted");
            } else {
                (p.budget, p.wall) = (budget, "budget_exhausted");
            }
            p.lemma = p.rels.iter().map(|r| r.name.split('[').next().is_some_and(|n| lemmas.contains(n))).collect();
            p.edges_on = shrug_child.is_some() || reads_shrug;
            // a why asked of a sealed world is answered all the same, as the current engine derives it again
            // (its rules read none either, however many this run keeps for a change to come)
            p.derived_by = p.derived_by.filter(|_| !sealed);
            p.derived_next = p.derived_next.filter(|_| !sealed);
            // a derivation is kept only where this run reads one: a why, a whynot, a cell's members, a change taken
            // by delta, an excise, rules that read derivations as facts, a dominance's refusals. Kept for no reader
            // they cost more than the rows (vs_platform -w16: 18.2 GB against 7.7 GB)
            let reads_wit = !whynots.is_empty()
                || cells_child.is_some()
                || then.is_some()
                || hold > 0
                || drop_n > 0
                || !excises.is_empty()
                || p.derived_by.is_some()
                // a world whose rules read the shrug rows is judged for a shrug read too early (shrug::late) on the
                // facts it let go, which only a witnessed run keeps (agg-shrug-late-withdrawn.rofl)
                || propose.is_some()
                || keep_state
                || resume_from.is_some()
                || shrug::judged(&rules);
            // (a change of a world that seals them finds what still stands by its rules: plan::BACK)
            // a lattice a wall may cut is judged for improving cycles by its first derivations
            let walled_lattice = p.budget > 0 && p.rels.iter().any(|r| r.lat.is_some());
            p.wit = std::env::var("MESH_NOWIT").is_err() && (asks_why || (then.is_some() && !sealed) || WITNESS.load(std::sync::atomic::Ordering::Relaxed) || (!sealed && (reads_wit || walled_lattice || HOLD.load(std::sync::atomic::Ordering::Relaxed))));
            p.set_widen(&widens);
            // a widening counts the improvements of its recursion's rules, which the witness names
            p.wit |= !p.widen.is_empty() || profile_child.is_some();
            // (what rested on a value since dominated is taken out by its derivations, sealed or not)
            p.wit |= !p.doms.is_empty();
            p.forms = form::forms(&p);
            if sought || sealed && !p.wit && (keep_state || then.is_some() || resume_from.is_some()) {
                p.standing(!sought);
            }
            let none = || (0..p.rels.len()).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
            (p.unk_rows, p.met) = (none(), none());
            p.unk_sum = (0..p.rels.len()).map(|_| Default::default()).collect();
            p.wild_at = (0..p.rels.len()).map(|_| Default::default()).collect();
            p.faulted_at = (0..p.rules.len()).map(|_| Default::default()).collect();
            p.called = std::mem::take(&mut called);
            p.left_out = std::mem::take(&mut left_out);
            p.unfolds = std::mem::take(&mut unfolds);
            p.view_turns = std::mem::take(&mut view_turns);
            p
        }
        // the calls of a relation answered on demand that a reader beside them asks under a negation make a cycle
        // the current engine, unfolding each call, has not: such readers are evaluated on what the calls answered
        Err(e) if e.contains("can be settled first") && knob("MESH_DEMAND_PLAIN").is_none() => {
            if hand {
                return again(argv().collect(), Some(("MESH_DEMAND_PLAIN", "1".into())));
            }
            let st = me("demand plain").args(argv()).env("MESH_DEMAND_PLAIN", "1").status();
            exit_as(st);
        }
        Err(e) => {
            // the stock evaluator judges the program by its table before it orders anything
            let mut e = e;
            if strata && e.contains("can be settled first") && knob("MESH_CUT_NEG").is_none() {
                if hand {
                    return again(argv().collect(), Some(("MESH_CUT_NEG", "1".into())));
                }
                let st = me("a cut negation").args(argv()).env("MESH_CUT_NEG", "1").status();
                exit_as(st);
            }
            if let (true, Some(s)) = (strata, session.as_mut()) {
                let d = val::dict();
                let table: Vec<(crate::term::Sym, i64)> = facts
                    .iter()
                    .filter(|(n, a, _)| n.starts_with("stratum[") && *a == 2)
                    .flat_map(|(_, _, rows)| rows.chunks(2).filter_map(|r| Some((d.text(r[0])?, val::as_int(r[1])?))).collect::<Vec<_>>())
                    .map(|(n, k)| (s.eval.h.intern(&n), k))
                    .collect();
                if let Some(m) = s.eval.strata_refusal(&table) {
                    e = m;
                }
            }
            // (a world evaluated inside another run says its refusal to that run, which has its own words)
            if let Some(s) = session.as_mut().filter(|_| INNER.load(std::sync::atomic::Ordering::SeqCst) == 0) {
                e += &blamed(s, &files);
            }
            quit(2, format!("refused: {e}"));
        }
    };
    if HAND.load(std::sync::atomic::Ordering::Relaxed) {
        *HANDED_CONE.lock().unwrap() = prog.coned.as_ref().map(|need| {
            // (a relation is in the cone where each of its books is: the cone runs a book a rule reads, not the others)
            let base = |n: &str| n.split('[').next().unwrap_or(n).to_string();
            let left: crate::mesh::HashSet<String> = prog.rels.iter().zip(need).filter(|(_, &n)| !n).map(|(r, _)| base(&r.name)).collect();
            let mut v: Vec<String> = prog.rels.iter().zip(need).filter(|(r, &n)| n && !r.name.starts_with('$') && !r.name.contains('@') && !left.contains(&base(&r.name))).map(|(r, _)| base(&r.name)).collect();
            v.sort_unstable();
            v.dedup();
            v
        });
    }
    let mut prog = prog;
    prog.undefined = shrug::undefined_atoms(&wfs_undefined);
    if let Some(f) = &holed {
        // a cell by its key: what is beside it is the value, one column of a lattice or the several of a front
        let of_key = |prog: &Program, n: &str, ar: usize| prog.rels.iter().position(|r| r.name == n && r.lat.is_some() && r.own.unwrap_or(r.arity - 1) == ar);
        for (name, ar, rows) in wfs::read(f) {
            if let Some((&(_, w), &i)) = name.strip_prefix('*').and_then(|n| prog.rel_ix.iter().find(|x| x.0 .0 == n && prog.rels[*x.1].lat.is_some())) {
                prog.held_holes.insert((i, Vec::new()));
                facts.push((format!("?{}", &name[1..]), w, vec![eval::unk(); w]));
                continue;
            }
            if let Some(i) = name.strip_prefix('!').and_then(|n| of_key(&prog, n, ar)) {
                prog.moot.extend(rows.chunks(ar.max(1)).map(|k| (i, k.to_vec())));
                continue;
            }
            if name == "$faults" {
                prog.faulted_rules.lock().unwrap().extend(rows.chunks(2).map(|f| f[0]));
                prog.ring_faults = rows.clone();
                if let Some(h) = prog.hole {
                    facts.push((prog.rels[h].name.clone(), 2, rows));
                }
                continue;
            }
            let Some(i) = of_key(&prog, &name, ar) else { continue };
            for key in rows.chunks(ar.max(1)).filter(|_| ar > 0) {
                prog.held_holes.insert((i, key.to_vec()));
                let w = prog.rels[i].arity;
                let row: Vec<u64> = key.iter().copied().chain(std::iter::repeat_n(eval::unk(), w - ar)).collect();
                if prog.edges_on {
                    prog.edges.lock().unwrap().push((shrug::target(&name, &row), eval::lattice_term(&name, key)));
                }
                facts.push((format!("?{name}"), w, row));
            }
        }
    }
    if !prog.widen.is_empty() {
        match &widen_child {
            Some((given, _)) => {
                let (frozen, narrowing) = wfs::widen_given(given);
                // what a world below fed this one comes with the round
                facts.extend(wfs::read(given).into_iter().filter(|f| !f.0.starts_with('$') && prog.rel_ix.contains_key(&(f.0.clone(), f.1))));
                // the held cells stand at their values, as facts the rules read
                for (r, k, v) in &frozen {
                    if let Some((&(_, ar), _)) = prog.rel_ix.iter().find(|x| &x.0 .0 == r) {
                        facts.push((r.clone(), ar, k.iter().copied().chain([*v]).collect()));
                    }
                }
                prog.frozen = frozen.into_iter().filter_map(|(r, k, v)| Some(((*prog.rel_ix.iter().find(|x| x.0 .0 == r)?.1, k), v))).collect();
                prog.narrowing = narrowing;
            }
            None => match wfs::widen_drive(&fed_below) {
                Ok((cells, faults, marks)) => {
                    for (r, k, m) in marks {
                        if let Some(&i) = prog.rel_ix.iter().find(|x| x.0 .0 == r).map(|x| x.1) {
                            prog.wmarks.insert((i, k), m);
                        }
                    }
                    if let (Some(h), false) = (prog.hole, faults.is_empty()) {
                        // (a rule that faulted on the way says its fault alone)
                        prog.faulted_rules.lock().unwrap().extend(faults.chunks(2).map(|f| f[0]));
                        facts.push((prog.rels[h].name.clone(), 2, faults));
                    }
                    // the widened cells are holes: withdrawn, unknown, with what rested on them
                    let d = val::dict();
                    let faulted = prog.faulted_rules.lock().unwrap().clone();
                    for (r, k, v) in cells {
                        let Some((&(_, ar), &i)) = prog.rel_ix.iter().find(|x| x.0 .0 == r) else { continue };
                        let mut row = k.clone();
                        row.push(eval::unk());
                        if prog.edges_on {
                            prog.edges.lock().unwrap().push((shrug::target(&r, &row), eval::lattice_term(&r, &k)));
                        }
                        facts.push((format!("?{r}"), ar, row));
                        if let Some(h) = prog.hole.filter(|_| !faulted.contains(&eval::lattice_term(&r, &k)) || brk!("cell_two_reasons" => true; false)) {
                            facts.push((prog.rels[h].name.clone(), 2, vec![eval::lattice_term(&r, &k), d.atom("widening_forced")]));
                        }
                        prog.frozen.insert((i, k), v);
                    }
                }
                Err(e) => {
                    quit(2, format!("refused: {e}"));
                }
            },
        }
    }
    // under a cone a question verb asked, a fact no premise of its rules can match is never read: it is left out
    // before it is stored, where the run answers questions and does not print the world; a world that asks by its own
    // `asks(R)` is a session's, which answers every relation of the cone whole
    if verb_cone && prog.coned.is_some() && !state && !hand_state {
        // (what the host reads is asked: the questions, what places their values)
        // (a walk in place is of the question the world was kept for: what its rules conclude is read by its rules alone)
        let host: Vec<String> = ask.iter().enumerate().filter(|(i, _)| !in_place_tried || !kept_ask.contains(i)).map(|x| x.1.clone()).collect();
        let pats = prog.read_patterns(&prog.named(&host));
        let mut cut = vec![false; prog.rels.len()];
        for (name, ar, rows) in facts.iter_mut() {
            let Some(&i) = prog.rel_ix.get(&(name.clone(), *ar)) else { continue };
            let Some(ps) = pats[i].as_ref().filter(|p| !p.is_empty() && *ar > 0) else { continue };
            let kept: Vec<u64> = rows.chunks(*ar).filter(|row| ps.iter().any(|p| p.iter().zip(row.iter()).all(|(c, v)| c.is_none_or(|c| c == *v)))).flatten().copied().collect();
            cut[i] = kept.len() < rows.len();
            *rows = kept;
        }
        prog.cut_from(cut, &pats);
    }
    // (a kept world tells each relation by the hash of what it follows from)
    if hand && (keep_state || layers_from.is_some()) && layers::refused(&prog).is_none() && !shrug::judged(&rules) {
        prog.sigs = layers::sigs(&prog, &facts);
    }
    prog.holes_given = facts.iter().filter(|f| f.0 == "hole[$kernel]").flat_map(|f| f.2.chunks_exact(2).map(|x| [x[0], x[1]])).collect();
    prog.deep = delta::deep(&prog);
    let mut prog = Arc::new(prog);
    // an aggregate stratified by its data: its cells come from rounds, or, in a round, from the file given
    let mut ds_first = false;
    if !prog.ds.is_empty() && !prog.ds_linear {
        let pairs: Vec<(String, String, usize)> = prog.ds.iter().map(|&(i, d)| (prog.rels[i].name.clone(), prog.rels[d].name.clone(), prog.rels[d].arity)).collect();
        match &ds_child {
            Some((given, _)) => {
                let g = wfs::read(given);
                ds_first = g.iter().all(|x| x.2.is_empty());
                facts.extend(g);
            }
            None => match wfs::ds_drive(&pairs, &prog.ds_refusal) {
                Ok(more) => facts.extend(more),
                Err(e) => {
                    quit(2, format!("refused: {e}"));
                }
            },
        }
    }
    if std::env::var("MESH_ARRS").is_ok() {
        for a in &prog.arrs {
            eprintln!("arr\t{}\t{:?}\t{:?}", prog.rels[a.rel].name, a.key, prog.stores[a.store].perm);
        }
    }
    if let Ok(f) = std::env::var("MESH_RULES") {
        let mut out = String::new();
        for r in &prog.rules {
            out.push_str(&prog.rels[r.head.rel].name);
            for b in &r.body {
                match b {
                    plan::B::Pos(a) => out.push_str(&format!("\t+{}", prog.rels[a.rel].name)),
                    plan::B::Neg(a) => out.push_str(&format!("\t-{}", prog.rels[a.rel].name)),
                    plan::B::Agg(i, _) => out.push_str(&format!("\t+{}", prog.rels[prog.aggs[*i].into].name)),
                    plan::B::Op(..) => {}
                }
            }
            out.push_str(&format!("\t#{}\n", r.text));
        }
        put(f, out);
    }
    if eval::trace() {
        eprintln!("rss after reading: {} MB", rss_mb());
    }
    // (a verb's answer is its stdout alone: what the evaluation took is `rofl mesh`'s to say)
    if !HAND.load(std::sync::atomic::Ordering::Relaxed) && INNER.load(std::sync::atomic::Ordering::Relaxed) == 0 { eprintln!(
        "read: {:.2} s, {} relations, {} rules, {} plans, {} arrangements, {} layers",
        t0.elapsed().as_secs_f64(),
        prog.rels.len(),
        prog.rules.len(),
        prog.plans.len(),
        prog.stores.len(),
        prog.strata
    ); }
    let gate = delta::Gate::new(&prog, false);
    // a world kept with its state is taken on by delta: what its files give now against what it was given
    // (a why or a whynot of a world nothing changed in is walked over its image in place; where it can not be, the
    // world is raised from its state, its files read whole)
    if let (Some(f), true) = (resume_from.as_deref(), in_place_tried) {
        let eligible = !fill && !hand_state && propose.is_none() && !explain && ticks == 0 && staged.is_none() && wfs.is_none() && (if whys.is_empty() && whynots.is_empty() { prog.wit || sought } else { prog.wit && (!sought || sought::refused(&rules, &lattices).is_none()) }) && resume::refused(&prog).is_none() && std::env::var_os("ROFL_NODE").is_none() && !facts.iter().any(|(n, _, rows)| n.starts_with('?') && !rows.is_empty());
        match if eligible { resume::walked(|| in_place(f, &prog, &questions, &whys, &whynots, &bounds, &mut session)) } else { Err("the run asks more than a walk".into()) } {
            Ok(()) => {
                *RESUMED.lock().unwrap() = Some(Ok(IN_PLACE.into()));
                *HANDED.lock().unwrap() = session.take();
                return;
            }
            Err(e) => {
                if eval::trace() || e.contains("damaged") {
                    eprintln!("{f} is not walked in place: {e}");
                }
                let again = given_args.into_iter().map(|a| if a == "--raise" { "--resume".to_string() } else { a }).collect();
                return main(again);
            }
        }
    }
    // what the engine gave beside the facts read, before the evaluation (the shrugs a rule reads, the cells): given to
    // the world kept too, for a change after which it gives others
    let mut gave = if keep_state { engine_gave(&base0, &facts) } else { Vec::new() };
    // whether what is explained through a lattice's history would differ from the world evaluated afresh (delta.rs)
    let mut aged = false;
    let mut first_change: Option<(resume::Facts, resume::Facts)> = None;
    let by_history = |prog: &Program| whys.iter().chain(&whynots).any(|(q, _)| delta::told_by_history(prog, q));
    if let Some(f) = resume_from.as_deref() {
        // (the scans it asks again are told what they gave the kept world, whether or not its state is taken on)
        crate::session::SCANS_INHERIT.store(true, std::sync::atomic::Ordering::Relaxed);
        let r = (|| -> Result<(resume::State, resume::Facts, resume::Facts), String> {
            if let Some(why) = resume::refused(&prog) {
                return Err(why.into());
            }
            // (a wall the change meets declines it: the world is evaluated whole)
            if ticks > 0 || staged.is_some() || wfs.is_some() || explain || std::env::var_os("ROFL_NODE").is_some() {
                return Err("the run has ticks or a question that walks the world".into());
            }
            if facts.iter().any(|(n, _, rows)| n.starts_with('?') && !rows.is_empty()) {
                return Err("the world says what it does not know".into());
            }
            let mut st = if let Some(h) = goes_on.take() {
                aged = h.aged;
                let was = warm::stood(&h.kept.sets);
                let st = resume::go_on(&prog, workers, &h.kinds, h.kept)?;
                // (rows placed anew are not told from those a rule made)
                let same = warm::stood(&st.sets).iter().zip(&was).all(|(now, was)| now.starts_with(was)) && st.sets.len() == was.len();
                stood = same.then_some(was);
                st
            } else {
            let img = image::read(f)?;
            aged = img.aged;
            img.define_labelled();
            let (ws, sum) = img.state_unchecked();
            if resume::is_rows(ws) {
                if prog.wit {
                    return Err("it keeps no derivations, and a question asks them".into());
                }
                resume::of_rows(&prog, workers, &img)?
            } else {
            // (the state summed whole beside its reading)
            std::thread::scope(|sc| {
                let whole = sc.spawn(|| sum.is_none_or(|s| image::sum(ws) == s));
                let kept = resume::read(&prog, ws, Some(img.state_in_place()));
                if !whole.join().unwrap_or(false) {
                    return Err("the state kept is damaged: its bytes are not the ones written".to_string());
                }
                resume::fit(&prog, workers, kept?)
            })?
            }
            };
            st.tell_unknown(&prog)?;
            // (a world kept from other files is a base while what it is to lose is a small part of it)
            let count = |fs: &resume::Facts| fs.iter().map(|(_, a, r)| r.len().checked_div(*a).unwrap_or(1)).sum::<usize>();
            let held = st.given().iter().map(|(_, a, r)| r.len().checked_div(*a).unwrap_or(1)).sum::<usize>();
            let (come, went) = match (&kept_files, &by_file) {
                (Some(k), Some(now)) => files::moved(k, &st.given(), now, if resident { &live_base } else { &base0 }, &facts),
                _ if st.lies.is_empty() => warm::between(told.as_ref(), &st.base, &facts),
                _ => warm::between(told.as_ref(), &st.given().into_iter().map(|(n, a, rows)| {
                    image::sound(rows);
                    (n.to_string(), a, rows.to_vec())
                }).collect(), &facts),
            };
            if resume::too_many(count(&come), held) {
                return Err(format!("{} facts come to the {held} it holds", count(&come)));
            }
            if beside && count(&went) * 8 > held {
                return Err("the facts it would lose are more than an eighth of it".into());
            }
            // (a world kept with its scans' answers, taken up in the round before they answer: all they gave reads as
            // gone, to be given again a round later; the round they answer takes it up)
            if asks_out && REQ_ROUND.load(std::sync::atomic::Ordering::Relaxed) == 0 && std::env::var_os("MESH_REQ_ROUND").is_none() && count(&went) * 8 > held {
                return Err("its scans answer first".into());
            }
            for (n, a, _) in come.iter().chain(&went) {
                // (the rules said as facts move with the rules, which the state was placed by again; which relations
                // are given and who may write a book check a world, and evaluate nothing)
                let said = says_rules(n);
                match prog.rel_ix.get(&(n.clone(), *a)) {
                    None => {}
                    Some(&r) if (said || !shapes(n)) && delta::can_add(&prog, &[r], &[r], false) => {}
                    _ => return Err(format!("{n} shapes the program or reaches what a delta cannot change")),
                }
            }
            Ok((st, come, went))
        })();
        match r {
            Ok((mut st, come, went)) => {
                // (what the change is told by, and no more after it)
                st.base = Vec::new();
                then_rows = come;
                gone_rows = went;
                then_rows.retain(|(n, a, _)| prog.rel_ix.contains_key(&(n.clone(), *a)));
                gone_rows.retain(|(n, a, _)| prog.rel_ix.contains_key(&(n.clone(), *a)));
                then = Some(String::new());
                // (a world raised to stay live takes the change once it is up, as it takes every one after)
                if resident {
                    first_change = Some((std::mem::take(&mut gone_rows), std::mem::take(&mut then_rows)));
                }
                let (come, gone) = st.rules;
                resumed = Some(st);
                let say = |n: usize, what: &str| match n {
                    0 => None,
                    1 => Some(format!("1 rule {what}")),
                    n => Some(format!("{n} rules {what}")),
                };
                let note: Vec<String> = [say(come, "in"), say(gone, "out")].into_iter().flatten().collect();
                *RESUMED.lock().unwrap() = Some(Ok(if note.is_empty() { String::new() } else { format!(" ({})", note.join(", ")) }));
            }
            Err(e) => {
                if resident {
                    // (what of a world kept by other rules its layers still give, a run beside it takes: `layers`; rules
                    // come alone are a wider question's)
                    if kept_img.as_ref().is_some_and(|i| !i.state_in_place().is_empty() && resume::rule_gone(&prog, i.state_in_place())) {
                        quit(3, format!("live: not raised from the kept world: {e}"));
                    }
                    eprintln!("live: not raised from the kept world: {e}");
                }
                *RESUMED.lock().unwrap() = Some(Err(e));
            }
        }
    }
    // where it is not, the layers no change reaches are taken from it as they are
    let mut taken: Option<layers::Taken> = None;
    let asks_first = asks_out && REQ_ROUND.load(std::sync::atomic::Ordering::Relaxed) == 0 && std::env::var_os("MESH_REQ_ROUND").is_none();
    if let Some(img) = kept_img.as_ref().filter(|_| resumed.is_none() && !prog.sigs.is_empty()) {
        // (and a world held is walked by whatever is asked of it next)
        let walks = HOLD.load(std::sync::atomic::Ordering::Relaxed) || fill || questions.iter().any(|q| prog.called.contains(q.split(['(', '[']).next().unwrap_or("").trim())) || !whys.is_empty() || !whynots.is_empty() || !excises.is_empty() || propose.is_some() || explain;
        let r = if budget > 0 || space > 0 || ticks > 0 || staged.is_some() || wfs.is_some() || std::env::var_os("ROFL_NODE").is_some() {
            Err("the run has a budget, ticks or several processes".to_string())
        } else if asks_first {
            Err("its scans answer first".into())
        } else if img.aged && by_history(&prog) {
            Err("a lattice of it keeps the history of its changes, which the question goes through".into())
        } else {
            layers::take(Arc::get_mut(&mut prog).expect("the program is not shared yet"), img, workers, walks)
        };
        *TAKEN.lock().unwrap() = Some(match r {
            Ok(t) => {
                layers::given(&prog, &mut facts, t.from);
                let said = (t.heads.len(), t.roots.clone());
                taken = Some(t);
                aged = img.aged;
                Ok(said)
            }
            Err(e) => Err(e),
        });
    }
    let aside = spill::Aside::put(&mut base0);
    // a promise the facts given break alone refuses the world before it is evaluated, wall or none
    if let Some(e) = world::broken(&facts.iter().map(|(n, a, r)| (n.as_str(), *a, r.as_slice())).collect::<Vec<_>>()) {
        quit(2, format!("refused: {e}"));
    }
    let mut requests: Vec<u64> = facts.iter().filter(|(n, a, _)| n == "explain_request[main]" && *a == 2).flat_map(|x| x.2.iter().copied()).collect();
    let request_rel = prog.rel_ix.get(&("explain_request[main]".to_string(), 2)).copied();
    // each worker emits a share of every relation's rows
    // one world on several processes, each `-w` workers: ROFL_NODE `i/n`, ROFL_STORE `tcp://HOST:PORT,...`
    let threads = workers;
    let mut node = node(threads);
    let walks = fill || questions.iter().any(|q| prog.called.contains(q.split(['(', '[']).next().unwrap_or("").trim())) || !whys.is_empty() || !whynots.is_empty() || !excises.is_empty() || propose.is_some() || explain;
    if let Some((i, _)) = node.take_if(|_| walks || ticks > 0 || staged.is_some()) {
        if i > 0 {
            quit(0, String::new());
        }
        left_alone(if ticks > 0 { "its ticks are not shared" } else { "the question walks all its rows" });
    }
    if let Some((i, addresses)) = &node {
        listen(*i, &addresses[*i], "its place in ROFL_STORE");
        if *i == 0 {
            listen(0, &next_port(&addresses[0]), AFTER);
        }
    }
    let workers = threads * node.as_ref().map_or(1, |n| n.1.len());
    let unknowns_given = facts.iter().any(|(n, _, rows)| n.starts_with('?') && !rows.is_empty());
    // what is held back where a delta can not add it is given at once
    if hold > 0 {
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut then_rows).into_iter().partition(|(n, a, _)| prog.rel_ix.get(&(n.clone(), *a)).is_none_or(|&r| gate.blocked(&[r], &[]).is_some()));
        then_rows = later;
        given_at_once(&prog, &now, false);
        facts.extend(now);
    }
    // what is dropped where a delta can take it out; `--drop-fresh N` the world evaluated without it, for the check
    if drop_n > 0 {
        let (keep, now): (Vec<_>, Vec<_>) = std::mem::take(&mut gone_rows).into_iter().partition(|(n, a, _)| prog.rel_ix.get(&(n.clone(), *a)).is_some_and(|&r| gate.blocked(&[], &[r]).is_none()));
        gone_rows = keep;
        given_at_once(&prog, &now, true);
        if drop_fresh {
            let gone: std::collections::HashSet<(String, Vec<u64>)> = gone_rows.iter().flat_map(|(n, a, rows)| rows.chunks(*a).map(|r| (n.clone(), r.to_vec()))).collect();
            for (n, a, rows) in facts.iter_mut().filter(|(_, a, _)| *a > 0) {
                *rows = rows.chunks(*a).filter(|r| !gone.contains(&(n.clone(), r.to_vec()))).flatten().copied().collect();
            }
            gone_rows.clear();
            then = None;
            plan::LIVE.store(false, std::sync::atomic::Ordering::Relaxed);
        }
    }
    for c in churned.iter_mut() {
        for side in c.iter_mut() {
            side.retain(|(n, a, _)| prog.rel_ix.get(&(n.clone(), *a)).is_some_and(|&r| gate.blocked(&[r], &[r]).is_none()));
        }
    }
    let ckpt_of = checkpoint.as_ref().map(|_| checkpoint::hash_of(&prog, &facts));
    // the homes are dealt to the processes by what the world gives of each, the same in every process
    let deal = node.as_ref().map(|n| {
        let mut weight = vec![0u64; val::HOMES];
        for v in facts.iter().flat_map(|(_, _, rows)| rows.iter()) {
            if let Some(m) = val::home(*v) {
                weight[m as usize] += 1;
            }
        }
        eval::place_homes(&weight, n.1.len())
    });
    let mut by_worker: Vec<Vec<(usize, Vec<u64>)>> = vec![Vec::new(); workers];
    for (name, ar, rows) in facts {
        let rel = match name.strip_prefix('?') {
            Some(n) if n.starts_with('?') => prog.rel_ix.get(&(n[1..].to_string(), ar)).map(|&r| r | eval::UNKNOWN_FACT | eval::STAGED_UNKNOWN),
            Some(n) => prog.rel_ix.get(&(n.to_string(), ar)).map(|&r| r | eval::UNKNOWN_FACT),
            None => prog.rel_ix.get(&(name.clone(), ar)).copied(),
        };
        let Some(rel) = rel else { continue };
        if rel < prog.rels.len() {
            eval::given(&prog, rel, &rows, true);
        }
        // (a world taken on holds them)
        if resumed.is_some() {
            continue;
        }
        let n = rows.len().checked_div(ar).unwrap_or(1);
        let per = n.div_ceil(workers).max(1);
        for (i, w) in by_worker.iter_mut().enumerate() {
            let (a, b) = ((i * per).min(n), ((i + 1) * per).min(n));
            if a < b {
                // (a share is a column: past the wall, on disk as the world's rows are)
                w.push((rel, if ar == 0 { Vec::new() } else { spill::column(|| rows[a * ar..b * ar].to_vec()) }));
            }
        }
    }
    if eval::trace() {
        eprintln!("the facts dealt by {:.2} s: rss {} MB", t0.elapsed().as_secs_f64(), rss_mb());
    }
    let by_worker: Vec<Mutex<Vec<(usize, Vec<u64>)>>> = by_worker.into_iter().map(Mutex::new).collect();
    let live = then.is_some();
    let changes: Vec<[Vec<(String, usize, Vec<u64>)>; 2]> = if resident {
        Vec::new()
    } else if churn > 0 { std::mem::take(&mut churned) } else { vec![[gone_rows.clone(), then_rows.clone()]] };
    let mut then_by: Vec<Vec<[Vec<(usize, Vec<u64>)>; 2]>> = vec![vec![Default::default(); changes.len()]; workers];
    if live {
        // (a cell held unknown is derived again by any change)
        let moved: Vec<usize> = changes.iter().flatten().flatten().filter_map(|(n, a, _)| prog.rel_ix.get(&(n.clone(), *a)).copied()).chain(prog.hold.lock().unwrap().back.iter().map(|c| c.0)).collect();
        aged |= delta::ages(&prog, &gate, &moved);
        // (a session filled tells of each row how many derivations it has, its history's among them)
        if aged && (by_history(&prog) || fill && HOLD.load(std::sync::atomic::Ordering::Relaxed)) {
            declined("a lattice keeps the history of its changes, which the question goes through");
        }
        if (budget > 0 || space > 0) && resume_from.is_none() || ticks > 0 || staged.is_some() || wfs.is_some() || (!whys.is_empty() || !whynots.is_empty()) && resume_from.is_none() || explain {
            declined("the world has a wall, ticks or a question that walks it");
        }
        if prog.rels.iter().any(|r| r.name.contains("[profile]")) {
            declined("the world reads its own profile");
        }
        if unknowns_given || !prog.ds.is_empty() {
            declined("the world says what it does not know");
        }
        // (they are read off an evaluation whole, which an edit of a live world does not make: off what it holds, where that says them)
        if resident && reads_cells && (sealed || !warm::cells_apart(&prog)) {
            declined("its rules read the cells of its aggregates as facts");
        }
        let mut rels: [Vec<usize>; 2] = Default::default();
        for (ci, (k, (name, ar, rows))) in changes.iter().enumerate().flat_map(|(ci, [g, t])| g.iter().map(|x| (0, x)).chain(t.iter().map(|x| (1, x))).map(move |x| (ci, x))) {
            if shapes(name) && !(resumed.is_some() && says_rules(name)) {
                declined(&format!("{name} shapes the program"));
            }
            let Some(&rel) = prog.rel_ix.get(&(name.clone(), *ar)) else { declined(&format!("{name} is no relation of the world")) };
            rels[k].push(rel);
            let n = rows.len().checked_div(*ar).unwrap_or(1);
            let per = n.div_ceil(workers).max(1);
            for (i, w) in then_by.iter_mut().enumerate() {
                let (a, b) = ((i * per).min(n), ((i + 1) * per).min(n));
                if a < b {
                    w[ci][k].push((rel, if *ar == 0 { Vec::new() } else { rows[a * ar..b * ar].to_vec() }));
                }
            }
        }
        let count = |rs: &[(String, usize, Vec<u64>)]| rs.iter().map(|(_, a, r)| r.len().checked_div(*a).unwrap_or(1)).sum::<usize>();
        if churn > 0 {
            eprintln!("then: {} changes, {} facts taken out and given back", changes.len(), changes.iter().map(|c| count(&c[0])).sum::<usize>());
        } else if !HAND.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!("then: {} facts held, {} taken out", count(&then_rows), count(&gone_rows));
        }
        if let Some(why) = gate.blocked(&rels[1], &rels[0]) {
            declined(&format!("what it changes reaches {why}"));
        }
        // what goes is found by the derivations kept: a change that only adds needs none
        let takes_out = gate.takes_out(&rels[1], &rels[0]);
        if !prog.wit && prog.back.is_empty() && takes_out {
            declined("the world keeps no derivations");
        }
        if prog.derived_by.is_some() && takes_out {
            declined("the world reads its derivations as facts");
        }
    }
    let then_by: Vec<Mutex<Vec<[Vec<(usize, Vec<u64>)>; 2]>>> = then_by.into_iter().map(Mutex::new).collect();
    let then_by = Arc::new(then_by);
    let keep_all = Arc::new(vec![true; prog.rels.len()]);
    let by_worker = Arc::new(by_worker);
    // by relation: how many rows, a hash of them in no order, and the rows themselves where they are printed
    // (each worker's rows of a relation stand together, the workers in the order they gave them)
    let order: Arc<Mutex<Vec<usize>>> = Default::default();
    let order2 = Arc::clone(&order);
    // the rows left in the sets kept, by worker and relation, to be gathered of them
    let still_in: Arc<Mutex<Vec<(usize, usize)>>> = Default::default();
    let still_in2 = Arc::clone(&still_in);
    // the relations whose sets are told by name, and the store each is made again of
    let told_back: Arc<Mutex<Vec<(usize, usize)>>> = Default::default();
    let told_back2 = Arc::clone(&told_back);
    let results: Arc<Mutex<Vec<store::Gathered>>> = Arc::new(Mutex::new(vec![Default::default(); prog.rels.len()]));
    // a lattice is answered by its closed values
    // a world whose rules read the shrug rows: they are written again from what it concluded, which must be what
    // they read
    let judge_shrug = shrug_child.is_none() && cells_child.is_none() && wfs_child.is_none() && ds_child.is_none() && below_of.is_none() && shrug::judged(&rules);
    // a declared function's rows are set against its promise as they are let go; a tree's are kept for its walk
    let keep_promises = knob("MESH_KEEP_PROMISES").is_some();
    let mut shown: Vec<bool> = prog.rels.iter().map(|r| print.contains(&r.name) || (ticks > 0 && (r.name.contains("@next[") || r.name == "agg_cell[$kernel]" || r.name == "derived_by[$kernel]")) || r.name == "hole[$kernel]" || r.name == "$book_missing[$kernel]" || (explain && r.name == "explain_request[main]")).collect();
    for r in &prog.rels {
        if let Some(f) = r.fin {
            shown[f] |= print.contains(&r.name);
        }
    }
    for (i, r) in prog.rels.iter().enumerate() {
        shown[i] |= fed.contains(&r.name) || (below_of.is_some() && r.name.starts_with("unknown["));
        shown[i] |= (shrug_child.is_some() || judge_shrug || shrug_after) && (prog.hole == Some(i) || r.name.starts_with("unknown["));
        shown[i] |= widen_child.is_some() && prog.hole == Some(i);
    }
    // (what the rules spent is said without the rows, which no wall that stopped the world has room for)
    let costs_alone = COSTS_ALONE.load(std::sync::atomic::Ordering::Relaxed);
    if profile_child.is_some() && !costs_alone {
        shown.iter_mut().for_each(|x| *x = true);
    }
    let ds_comp = if ds_first { dscycle::comp(&prog) } else { Vec::new() };
    if ds_child.is_some() {
        for &(i, _) in &prog.ds {
            shown[i] = true;
        }
        // the first round walks the data for a cell that reads itself: what the components read outside is kept
        if ds_first {
            for (i, r) in dscycle::reads(&prog, &ds_comp).into_iter().enumerate() {
                shown[i] |= r;
            }
        }
    }
    if let (Some(w), Some(_)) = (&wfs, &wfs_child) {
        for (i, r) in prog.rels.iter().enumerate() {
            shown[i] |= w.derived.contains(&r.name);
        }
    }
    // a world handed whole that a wall of the machine stops keeps no image: its rows are gathered for the questions
    // alone, what places their answers and what the run prints (whole vscode: 5.6 -> 13.2 GB gathering every
    // relation after the clock, then the kernel's kill)
    let mut cut_shown = shown.clone();
    for (i, r) in prog.rels.iter().enumerate() {
        // (a question names its relation with its book, or without it where the book is the world's own)
        let asked = questions.iter().any(|q| q.split('(').next().map(str::trim).is_some_and(|n| n == r.name || (!n.contains('[') && r.name.split('[').next() == Some(n))));
        if asked || r.name.ends_with("[fixpointplan]") || r.name.ends_with("[tree]") {
            cut_shown[i] = true;
            if let Some(f) = r.fin {
                cut_shown[f] = true;
            }
        }
    }
    if state || hand {
        shown.iter_mut().for_each(|s| *s = true);
    }
    if state {
        cut_shown.iter_mut().for_each(|s| *s = true);
    }
    let printed = shown.clone();
    // a promise's rows are gathered to be judged, not printed
    for (i, r) in prog.rels.iter().enumerate() {
        shown[i] |= world::PROMISES.get().is_some_and(|ps| ps.iter().any(|p| (keep_promises || p.tree) && p.of(&r.name, r.arity)));
    }
    // a fault over a lattice's value is judged at the end by its closed values
    if prog.hole.is_some() {
        for r in &prog.rels {
            if let (Some(_), Some(f)) = (&r.lat, r.fin) {
                shown[f] = true;
            }
        }
    }
    for (i, r) in prog.rels.iter().enumerate() {
        shown[i] |= strata && r.name.starts_with("stratum[") || asks_out && !r.name.starts_with('$');
    }
    for (c, s) in cut_shown.iter_mut().zip(&shown) {
        *c &= *s;
    }
    let shown = Arc::new(shown);
    let cut_shown = Arc::new(cut_shown);
    let cut_shown_end = Arc::clone(&cut_shown);
    let stats: Arc<Mutex<Vec<eval::Stats>>> = Arc::new(Mutex::new(Vec::new()));
    // what a round of cells stratified by data left unknown, for the next round
    let unk_rows: Arc<Mutex<Vec<(usize, Vec<u64>)>>> = Arc::new(Mutex::new(Vec::new()));
    let unk_rows2 = Arc::clone(&unk_rows);
    let sets_bytes: Arc<Mutex<Vec<(usize, usize, usize)>>> = Arc::new(Mutex::new(Vec::new()));
    let sets_bytes2 = Arc::clone(&sets_bytes);
    let wit_bytes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let wit_bytes2 = Arc::clone(&wit_bytes);
    let wit_n = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let wit_n2 = Arc::clone(&wit_n);
    let kept_sets: Arc<Mutex<Vec<Vec<store::Set>>>> = Arc::new(Mutex::new((0..workers).map(|_| Vec::new()).collect()));
    // each worker's founded derivations (eval::Cx::founded), kept with its sets for the state of a world kept
    let kept_founded: Arc<Mutex<Vec<resume::Held>>> = Arc::new(Mutex::new(vec![Default::default(); workers]));
    let kept_founded2 = Arc::clone(&kept_founded);
    let kept_sets2 = Arc::clone(&kept_sets);
    // a widening round's cells: (relation, key, value, raised ends) widened, (relation, key, value) gathered
    type Cells = Vec<(usize, Vec<u64>, u64, u64)>;
    type Steps = Vec<(usize, Vec<u64>, Vec<[u64; 4]>)>;
    let wide: Arc<Mutex<(Cells, Cells, crate::mesh::HashSet<usize>, Steps)>> = Arc::new(Mutex::new(Default::default()));
    let wide2 = Arc::clone(&wide);
    let in_wfs_round = wfs_child.is_some();
    let late_holes: Arc<Mutex<Vec<eval::Late>>> = Arc::new(Mutex::new(Vec::new()));
    let late_holes2 = Arc::clone(&late_holes);
    let next_holes: Arc<Mutex<Vec<(usize, Vec<u64>)>>> = Arc::new(Mutex::new(Vec::new()));
    let next_holes2 = Arc::clone(&next_holes);
    let asked: Arc<Mutex<crate::mesh::HashSet<(usize, Vec<u64>, bool)>>> = Arc::new(Mutex::new(Default::default()));
    let asked2 = Arc::clone(&asked);
    let shrug_writes = shrug_child.is_some() || judge_shrug || shrug_after;
    let keep_sets = resident || hand || prog.budget > 0 && prog.rels.iter().any(|r| r.lat.is_some()) || !whys.is_empty() || !whynots.is_empty() || explain || cells_child.is_some() || (prog.wit && !prog.doms.is_empty());
    let t1 = Instant::now();
    phase(crate::phase::Phase::Evaluate);
    let (prog2, results2, stats2, shown2) = (Arc::clone(&prog), Arc::clone(&results), Arc::clone(&stats), Arc::clone(&shown));
    let shards2 = eval::shards(&prog, workers);
    // a run that writes its layers, and takes up the last one written where there is one
    let mut resume_at = prog.strata as u64;
    let ckpt = checkpoint.and_then(|f| {
        let why = if resident || live || ticks > 0 || staged.is_some() || budget > 0 || space > 0 || prog.budget > 0 || node.is_some() || resume_from.is_some() {
            Some("the run has ticks, walls, a change or several processes")
        } else if wfs_child.is_some() || shrug_child.is_some() || cells_child.is_some() || ds_child.is_some() || widen_child.is_some() || profile_child.is_some() || below_of.is_some() || INNER.load(std::sync::atomic::Ordering::SeqCst) > 1 {
            Some("it is a round of another evaluation")
        } else if !prog.widen.is_empty() || !prog.ds.is_empty() || !prog.doms.is_empty() || prog.derived_by.is_some() {
            Some("it widens, says what it does not know, holds a dominance or reads its derivations")
        } else {
            None
        };
        if let Some(why) = why {
            eprintln!("checkpoint: none written: {why}");
            return None;
        }
        let of = ckpt_of.unwrap_or_default();
        match checkpoint::read(&f, &prog, of, workers) {
            Ok(Some((s, mut parts))) => {
                eprintln!("checkpoint: taken up at layer {s} of {}", prog.strata);
                resume_at = brk!("checkpoint_layer_skipped" => s + 1; s);
                let gone: Vec<bool> = (0..prog.rels.len()).map(|r| parts.iter().any(|p| p.gone[r].is_some())).collect();
                let sets: Vec<Vec<store::Set>> = parts.iter_mut().map(|p| std::mem::take(&mut p.sets)).collect();
                eval::rebuild(&prog, &sets, &shards2, checkpoint::tag(s), &gone);
                resumed = Some(resume::State { base: Vec::new(), lies: Vec::new(), sets, held: parts.into_iter().map(|p| resume::Held { gone: p.gone, ..p.held }).collect(), rules: (0, 0), unknown: Vec::new() });
            }
            Ok(None) => {}
            Err(e) => eprintln!("checkpoint: not taken up, evaluated from the start: {e}"),
        }
        Some(Arc::new(checkpoint::Ckpt::new(f, of, workers, if resumed.is_some() { resume_at } else { 0 })))
    });
    // (a world raised as it was kept, no fact nor rule changed, joins nothing: its indexes are not made again)
    let mut left = taken.as_ref().map(|t| t.left.clone()).unwrap_or_default();
    let still_same = taken.as_ref().and_then(|t| t.again.clone());
    let again_heads = taken.as_ref().map(|t| t.heads.clone()).unwrap_or_default();
    let given_at = taken.as_ref().map_or(0, |t| time(t.from, 0, 0));
    let took = taken.is_some();
    if let Some(t) = taken {
        resume_at = t.from;
        // (what no layer above reads needs no index)
        let idle: Vec<bool> = prog.rels.iter().enumerate().map(|(r, x)| x.last_read as u64 <= t.from && !prog.trees.iter().any(|d| d.of == r)).collect();
        eval::rebuild(&prog, &t.sets, &shards2, given_at - 1, &idle);
        let gone = |me: usize| if left.contains(&true) { left.iter().enumerate().map(|(r, &l)| l.then(|| kept_img.as_ref().filter(|_| me == 0).map_or((0, 0), |i| (i.rows_at(r), i.told_at(r).sum)))).collect() } else { Vec::new() };
        resumed = Some(resume::State { base: Vec::new(), lies: Vec::new(), sets: t.sets, held: t.held.into_iter().enumerate().map(|(me, h)| resume::Held { gone: gone(me), ..h }).collect(), rules: (0, 0), unknown: Vec::new() });
    }
    let unknown: Vec<(usize, Vec<u64>)> = resumed.as_mut().map(|st| std::mem::take(&mut st.unknown)).unwrap_or_default().into_iter().filter_map(|(n, a, rows)| Some((*prog.rel_ix.get(&(n, a))?, rows))).collect();
    // (what an aggregate made of what is unknown is not kept: its groups are folded again)
    let folds_unknown = crate::brk!("raised_folds_nothing" => false; true) && prog.aggs.iter().any(|a| unknown.iter().any(|(r, _)| [a.of, a.into].contains(r)));
    let still = !took && then_rows.is_empty() && gone_rows.is_empty() && churn == 0 && !folds_unknown && resumed.as_ref().is_some_and(|st| st.rules == (0, 0));
    eval::rebuild_unknown(&prog, &unknown, &shards2, time(prog.strata as u64, 0, 0));
    let unknown = Arc::new(unknown);
    let resumed = resumed.map(|st| {
        if resume_at == prog.strata as u64 && (resident || !still) && !took {
            eval::rebuild(&prog, &st.sets, &shards2, time(prog.strata as u64, 0, 0), &[]);
        } else if still && !prog.trees.is_empty() {
            // (but a tree's edges are, which its walk is made of when the world is read)
            let mut not_edges = vec![true; prog.rels.len()];
            for t in &prog.trees {
                not_edges[t.of] = false;
            }
            eval::rebuild(&prog, &st.sets, &shards2, time(prog.strata as u64, 0, 0), &not_edges);
        }
        st.sets.into_iter().zip(st.held).map(Mutex::new).collect::<Vec<_>>()
    });
    let resumed2 = Arc::new(resumed);
    let shards_end = Arc::clone(&shards2);
    let debug: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(vec![String::new(); workers]));
    if std::env::var("MESH_DEBUG").is_ok() {
        let d = Arc::clone(&debug);
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(8));
            for l in d.lock().unwrap().iter() {
                eprintln!("{l}");
            }
        });
    }
    let debug2 = Arc::clone(&debug);
    let below_child = below_of.is_some();
    let config = match &node {
        None => timely::Config::process(threads),
        Some((i, addresses)) => timely::Config {
            communication: timely::CommunicationConfig::Cluster { threads, process: *i, addresses: addresses.clone(), report: false, zerocopy: false },
            worker: timely::WorkerConfig::default(),
        },
    };
    val::LOGGING.store(node.is_some(), std::sync::atomic::Ordering::Relaxed);
    if resident && node.is_some() {
        declined("a live world on several processes is not built yet");
    }
    let res = live::Resident::new(workers);
    if resident {
        // a worker that dies leaves the others waiting for it: the live world ends with it
        let said = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |p| {
            said(p);
            std::process::exit(70);
        }));
    }
    let res2 = Arc::clone(&res);
    eval::PROCS.store(workers / threads, std::sync::atomic::Ordering::Relaxed);
    // the communication says on stdout how it connects to the others: kept off the answer, said on stderr but its
    // "awaiting" every second
    #[cfg(unix)]
    let stdout_kept = node.is_some().then(|| unsafe {
        let (from, to) = std::io::pipe().expect("a pipe");
        let kept = dup(1);
        dup2(std::os::fd::AsRawFd::as_raw_fd(&to), 1);
        drop(to);
        std::thread::spawn(move || {
            for l in std::io::BufRead::lines(std::io::BufReader::new(from)).map_while(Result::ok) {
                if !l.starts_with("awaiting connections") {
                    eprintln!("connecting: {l}");
                }
            }
        });
        kept
    });
    // the processes of a world wait for each other a bounded time: one that never came is said, not waited on
    if let Some((i, addresses)) = &node {
        let (i, addresses, n, wait) = (*i, addresses.clone(), addresses.len(), node_wait());
        // a process of the world that goes away mid-run breaks its connections, and the threads of this one panic
        // on them, then again in each other's cleanup, which aborts: said once, and the process leaves at once as a defect
        let told = std::sync::atomic::AtomicBool::new(false);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !told.swap(true, std::sync::atomic::Ordering::Relaxed) {
                hook(info);
                eprintln!("process {i} of {n} stopped on a panic: where another process of the world went away, its connection broke");
            }
            // a panic is the engine's own fault, never a refusal, as `main` has it
            std::process::exit(70);
        }));
        std::thread::spawn(move || {
            let t0 = Instant::now();
            while t0.elapsed() < wait {
                std::thread::sleep(std::time::Duration::from_secs(10).min(wait.saturating_sub(t0.elapsed())));
                if CONNECTED.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                if t0.elapsed() < wait {
                    eprintln!("process {i} of {n}: not connected to the others after {} s", t0.elapsed().as_secs());
                }
            }
            let lost: Vec<String> = addresses.iter().filter_map(|a| std::net::ToSocketAddrs::to_socket_addrs(a.as_str()).err().map(|e| format!("; {a} of ROFL_STORE is not found: {e}"))).collect();
            quit(3, format!("refused: process {i} of {n} did not reach the others in {} s (ROFL_NODE_WAIT){}", wait.as_secs(), lost.concat()));
        });
    }
    let ckpt_end = ckpt.clone();
    let same_end = still_same.clone();
    eval::WHOLE.store(0, std::sync::atomic::Ordering::Relaxed);
    let left_off = LeftOff::default();
    let shared = node.is_some();
    let told_by_exit = resident || shared;
    let guards = timely::execute(config, move |w| {
        let _mine = LeftOff(Arc::clone(&left_off.0));
        // (an evaluation inside this one has workers of its own, and reaches no one)
        CONNECTED.fetch_or(shared, std::sync::atomic::Ordering::Relaxed);
        let me = w.index();
        let peers = w.peers();
        let prog = Arc::clone(&prog2);
        let facts = std::mem::take(&mut *by_worker[me].lock().unwrap());
        // (a world raised as it was kept has no change to go through its layers)
        let mut then_facts: std::collections::VecDeque<[Vec<(usize, Vec<u64>)>; 2]> = if live && !still { std::mem::take(&mut *then_by[me].lock().unwrap()).into() } else { Default::default() };
        let mut change_adds: Option<Vec<(usize, Vec<u64>)>> = None;
        let keep_all = Arc::clone(&keep_all);
        let results = Arc::clone(&results2);
        let order = Arc::clone(&order2);
        let still_in = Arc::clone(&still_in2);
        let told_back = Arc::clone(&told_back2);
        let shown = Arc::clone(&shown2);
        let cut_shown = Arc::clone(&cut_shown);
        let sets_bytes = Arc::clone(&sets_bytes2);
        let wit_bytes = Arc::clone(&wit_bytes2);
        let wit_n = Arc::clone(&wit_n2);
        let kept_sets = Arc::clone(&kept_sets2);
        let stats = Arc::clone(&stats2);
        let unk_rows = Arc::clone(&unk_rows2);
        let wide = Arc::clone(&wide2);
        let next_holes = Arc::clone(&next_holes2);
        let late_holes = Arc::clone(&late_holes2);
        let asked = Arc::clone(&asked2);
        let all_unk = shrug_writes || in_wfs_round;
        let why_unk = !all_unk && keep_sets;
        let shards = Arc::clone(&shards2);
        let debug = Arc::clone(&debug2);
        let resid = Arc::clone(&res2);
        let resumed = Arc::clone(&resumed2);
        let unknown = Arc::clone(&unknown);
        let ckpt = ckpt.clone();
        let still_same = still_same.clone();
        let kept_founded = Arc::clone(&kept_founded2);
        w.dataflow::<u64, _, _>(move |scope| {
            let (handle, stream) = scope.feedback::<Vec<Msg>>(1);
            let sc = scope;
            stream
                .unary_frontier::<CapacityContainerBuilder<Vec<Msg>>, _, _, _>(Exchange::new(|m: &Msg| m.to as u64), "rofl", move |cap0, info| {
                    // a worker that stopped to send comes back after it read what came meanwhile
                    let act = sc.activator_for(info.address.clone());
                    if resident {
                        resid.acts.lock().unwrap().push(sc.worker().sync_activator_for(info.address.to_vec()));
                    }
                    let mut parked = false;
                    let takes = live || resident;
                    let (mut late, mut held_rounds) = (Vec::new(), 0);
                    let mut wk = pump::Pump::new(Worker::new(me, peers, prog, shards));
                    wk.cx.threads = threads;
                    wk.cx.again = still_same;
                    wk.hold_unknown(&unknown);
                    let mut facts = Some(facts);
                    let mut fed = (0, 0);
                    let mut layer: Option<Capability<u64>> = Some(cap0);
                    // a world kept and taken on: its sets as the fixpoint left them, the layers already gone
                    if let Some((sets, held)) = resumed.as_ref().as_ref().map(|v| std::mem::take(&mut *v[me].lock().unwrap())) {
                        wk.cx.sets = sets;
                        wk.cx.founded = held.founded;
                        wk.cx.folded = held.folded;
                        wk.cx.counts = held.counts;
                        wk.cx.removed = held.removed;
                        wk.cx.fresh_plans = held.fresh;
                        if !held.gone.is_empty() {
                            wk.cx.gone = held.gone;
                        }
                        if !took {
                            facts = None;
                        }
                        wk.given_at = given_at;
                        if let Some(c) = layer.as_mut() {
                            c.downgrade(&time(resume_at, 0, 0));
                        }
                    } else if !live && !resident && ckpt.is_none() && wk.cx.again.is_none() && ticks == 0 {
                        wk.by_name(&shown, keep_sets);
                    }
                    move |(input, frontier), output| {
                        // a change is in every worker's inbox before any is woken: what the others send of it finds the sets back
                        if parked && wk.cx.sets.is_empty() && !resid.inbox[me].lock().unwrap().is_empty() {
                            wk.cx.sets = std::mem::take(&mut kept_sets.lock().unwrap()[me]);
                        }
                        input.for_each(|cap, data| wk.came(cap, data));
                        loop {
                            let f = frontier.frontier().first().copied().unwrap_or(u64::MAX);
                            if let pump::Went::Later = wk.rounds(f, output) {
                                act.activate();
                                break;
                            }
                            // a layer starts when every worker is past the one below
                            if let Some(c) = &mut layer {
                                let s = stratum_of(*c.time());
                                if f >= *c.time() {
                                    // a change given after the fixpoint: fired in its layer 0 as a world's first facts are
                                    // (every worker says so, whichever holds the unknown, or the rest wait for it)
                                    if live && epoch_of(*c.time()) == 0 && delta::holds_deep(&wk.prog) {
                                        declined(delta::why_deep(&wk.prog));
                                    }
                                    // a change: what it takes out marked as it is given, what it adds given in the first layer's
                                    // last passes; each layer then goes five times (eval::phase)
                                    let t = *c.time();
                                    let end = if epoch_of(t) > 0 { eval::PHASES * wk.prog.strata as u64 } else { wk.prog.strata as u64 };
                                    // (what a cell of a lattice left a hole is held by the change after: told once every
                                    // worker has said its own)
                                    if s == end && takes {
                                        if epoch_of(t) > 0 {
                                            let p = Arc::clone(&wk.prog);
                                            wk.cx.prune_witnesses(&p);
                                        }
                                        late = wk.settle_wd(None, t);
                                        c.downgrade(&(t + time(1, 0, 0)));
                                        continue;
                                    }
                                    let end = end + takes as u64;
                                    if s == end && !parked && takes && holds_next(&wk.prog, epoch_of(t), held_rounds) {
                                        held_rounds += 1;
                                        let e = epoch_of(t) + 1;
                                        wk.load_epoch(e, &[]);
                                        let c2 = c.delayed(&(e << 56));
                                        wk.flush(&c2, output);
                                        c.downgrade(&((e << 56) | time(1, 0, 0)));
                                        continue;
                                    }
                                    if s == end && parked {
                                        let Some(ch) = resid.inbox[me].lock().unwrap().pop_front() else { break };
                                        then_facts.push_back(ch);
                                        parked = false;
                                        continue;
                                    }
                                    if s == end && !then_facts.is_empty() {
                                        let [gone, adds] = then_facts.pop_front().unwrap();
                                        let e = epoch_of(t) + 1;
                                        held_rounds = 0;
                                        wk.load_epoch(e, &gone);
                                        change_adds = Some(adds);
                                        let c2 = c.delayed(&(e << 56));
                                        wk.flush(&c2, output);
                                        c.downgrade(&((e << 56) | time(1, 0, 0)));
                                        continue;
                                    }
                                    if s < end && epoch_of(t) > 0 {
                                        let t = *c.time();
                                        let more = wk.epoch_pass(t, &mut change_adds);
                                        let c2 = c.clone();
                                        wk.flush(&c2, output);
                                        if more {
                                            act.activate();
                                            break;
                                        }
                                        c.downgrade(&(t + time(1, 0, 0)));
                                        continue;
                                    }
                                    if s == end {
                                        if epoch_of(t) > 0 && !still && !wk.cx.next_holes.is_empty() {
                                            declined("the change made unknowns");
                                        }
                                        if resident {
                                            resid.unknown.lock().unwrap().extend(wk.unknown_now());
                                        }
                                        if resident && epoch_of(t) > 0 {
                                            resid.late.lock().unwrap().append(&mut late);
                                            kept_sets.lock().unwrap()[me] = std::mem::take(&mut wk.cx.sets);
                                            wk.forget();
                                            parked = true;
                                            resid.done();
                                            break;
                                        }
                                        late_holes.lock().unwrap().extend(if takes { std::mem::take(&mut late) } else { wk.settle_wd(None, 0) });
                                        let back = wk.told_back();
                                        *told_back.lock().unwrap() = back;
                                        let mut res = results.lock().unwrap();
                                        order.lock().unwrap().push(me);
                                        if std::env::var("MESH_SHARE_HOMES").is_ok() {
                                            let mut hs = SHARE_HOMES.lock().unwrap();
                                            hs.resize(val::HOMES, 0);
                                            for set in wk.cx.sets.iter().filter(|s| s.w > 0) {
                                                for row in (0..set.n).map(|i| set.row(i)) {
                                                    if let Some(m) = val::home(row[0]) {
                                                        hs[m as usize] += 1;
                                                    }
                                                }
                                            }
                                        }
                                        let stopped = eval::stopped();
                                        for (u, sum) in wk.cx.usets.iter().zip(&wk.prog.unk_sum).filter(|(u, _)| u.n > 0) {
                                            sum.fetch_add(u.census_all(), std::sync::atomic::Ordering::Relaxed);
                                        }
                                        // (whole vscode: a second copy of 6.4 GB in the heap, where the rows themselves lie on disk)
                                        let wanted = |r: usize| !resident && if stopped { cut_shown[r] } else { shown[r] };
                                        let bytes = wk.cx.sets.iter().enumerate().filter(|x| !keep_sets && wanted(x.0) && wk.cx.gone[x.0].is_none()).map(|(_, s)| s.n * s.w * 8).sum();
                                        spill::copy(bytes, || {
                                            for (r, set) in wk.cx.sets.iter().enumerate() {
                                                let e = &mut res[r];
                                                let gather = wanted(r);
                                                if wk.cx.gone[r].is_none() && !shown[r] {
                                                    eval::promise_rows(&wk.prog.rels[r].name, wk.prog.rels[r].arity, r, set, wk.cx.peers);
                                                }
                                                // (a world kept live is read from its sets)
                                                if resident {
                                                    continue;
                                                }
                                                if let Some((n, h)) = wk.cx.gone[r] {
                                                    e.0 = if set.w == 0 { e.0 | n } else { e.0 + n };
                                                    e.1 = e.1.wrapping_add(h);
                                                    continue;
                                                }
                                                if set.w == 0 {
                                                    e.0 |= (set.n > set.dead_n) as usize;
                                                    continue;
                                                }
                                                // (what is kept is gathered of the sets once they are given back)
                                                if keep_sets {
                                                    still_in.lock().unwrap().push((me, r));
                                                } else {
                                                    gather_rows(&wk.prog, r, set, gather, e);
                                                }
                                            }
                                        });
                                        for &(i, _) in &wk.prog.ds {
                                            let u = &wk.cx.usets[i];
                                            unk_rows.lock().unwrap().push((i, u.rows.words().copied().collect()));
                                        }
                                        if below_child {
                                            for (i, u) in wk.cx.usets.iter().enumerate().filter(|(_, u)| u.n > 0 && u.w > 0) {
                                                unk_rows.lock().unwrap().push((i | 1 << 42, (0..u.n).map(|k| u.row(k)).filter(|r| !wk.cx.sets[i].contains(r)).flatten().copied().collect()));
                                            }
                                        }
                                        if all_unk || why_unk {
                                            // an unknown since concluded holds
                                            for (i, u) in wk.cx.usets.iter().enumerate().filter(|(_, u)| u.n > 0) {
                                                let rows: Vec<u64> = if u.w == 0 {
                                                    if wk.cx.sets[i].n > 0 { continue } else { Vec::new() }
                                                } else {
                                                    (0..u.n).map(|k| u.row(k)).filter(|r| !wk.cx.sets[i].contains(r)).flatten().copied().collect()
                                                };
                                                if u.w == 0 || !rows.is_empty() {
                                                    unk_rows.lock().unwrap().push((i | if all_unk { 1 << 40 } else { 1 << 41 }, rows));
                                                }
                                            }
                                        }
                                        if !wk.prog.widen.is_empty() {
                                            let mut w = wide.lock().unwrap();
                                            for ((r, k), f) in &wk.cx.widened {
                                                let v = wk.cx.sets[*r].cell(k).unwrap_or(0);
                                                w.0.push((*r, k.clone(), v, f.0 as u64 | (f.1 as u64) << 1));
                                            }
                                            for ((r, k), s) in &wk.cx.wlog {
                                                w.3.push((*r, k.clone(), s.clone()));
                                            }
                                            // a cell whose recursion faulted in a descent is left as it was
                                            let held: crate::mesh::HashSet<usize> = wk.prog.frozen.keys().map(|x| x.0).collect();
                                            for &p in &held {
                                                if wk.cx.faulted.iter().any(|&c| c == p || wk.prog.reaches(p, c)) {
                                                    w.2.insert(p);
                                                }
                                            }
                                            for ((r, k), v) in &wk.cx.fresh {
                                                w.1.push((*r, k.clone(), *v, 0));
                                            }
                                        }
                                        next_holes.lock().unwrap().extend(std::mem::take(&mut wk.cx.next_holes));
                                        asked.lock().unwrap().extend(std::mem::take(&mut wk.cx.asked));
                                        stats.lock().unwrap().push(wk.cx.stats.clone());
                                        CARRIED.fetch_add(wk.cx.stats.carried.max(wk.cx.usets.iter().map(|u| u.n as u64).sum()), std::sync::atomic::Ordering::Relaxed);
                                        {
                                            let mut by = CARRIED_BY.lock().unwrap();
                                            for (i, u) in wk.cx.usets.iter().enumerate() {
                                                let n = (u.n as u64).max(wk.cx.stats.carried_by.get(i).copied().unwrap_or(0));
                                                if n > 0 {
                                                    *by.entry(wk.prog.rels[i].name.clone()).or_default() += n;
                                                }
                                            }
                                        }
                                        sets_bytes.lock().unwrap().extend(wk.cx.sets.iter().enumerate().map(|(i, s)| (i, s.bytes().0, s.bytes().1)));
                                        wit_bytes.fetch_add(wk.cx.sets.iter().map(|s| s.wit_bytes()).sum::<usize>(), std::sync::atomic::Ordering::Relaxed);
                                        wit_n.fetch_add(wk.cx.sets.iter().map(|s| s.wit_n()).sum::<usize>(), std::sync::atomic::Ordering::Relaxed);
                                        if keep_sets {
                                            kept_sets.lock().unwrap()[me] = std::mem::take(&mut wk.cx.sets);
                                            // (a world kept live reads them again at its next change: copied, not taken)
                                            let c = &mut wk.cx;
                                            kept_founded.lock().unwrap()[me] = if resident {
                                                resume::Held { founded: c.founded.clone(), folded: c.folded.clone(), counts: c.counts.clone(), ..Default::default() }
                                            } else {
                                                resume::Held { founded: std::mem::take(&mut c.founded), folded: std::mem::take(&mut c.folded), counts: std::mem::take(&mut c.counts), ..Default::default() }
                                            };
                                        }
                                        if resident {
                                            parked = true;
                                            resid.done();
                                            break;
                                        }
                                        layer = None;
                                        break;
                                    }
                                    if let Some(fs) = facts.as_mut() {
                                        if wk.load_some(fs, &mut fed) {
                                            let c2 = c.clone();
                                            wk.flush(&c2, output);
                                            act.activate();
                                            break;
                                        }
                                        facts = None;
                                    }
                                    // a layer of the data settled: the cells of the next given
                                    let k = ((t >> 8) & 0xffff_ffff) >> eval::DS_BITS;
                                    if k > 0 && epoch_of(t) == 0 {
                                        let more = wk.ds_release(s, k, t);
                                        let c2 = c.clone();
                                        wk.flush(&c2, output);
                                        c.downgrade(&if more { time(s, (k + 1) << eval::DS_BITS, 0) } else { time(s + 1, 0, 0) });
                                        continue;
                                    }
                                    if wk.cx.pass.is_none() {
                                        if let Some(k) = ckpt.as_deref() {
                                            let p = Arc::clone(&wk.prog);
                                            k.layer(s, &mut wk.cx, &p, p.strata as u64);
                                        }
                                        if !eval::stopped() {
                                            eval::WHOLE.fetch_max(s, std::sync::atomic::Ordering::Relaxed);
                                        }
                                        wk.start(s, if live { &keep_all } else { &shown }, hand && !live && !resident && ticks == 0);
                                    }
                                    let more = wk.pass();
                                    let c2 = c.clone();
                                    wk.flush(&c2, output);
                                    if more {
                                        act.activate();
                                        break;
                                    }
                                    c.downgrade(&if epoch_of(t) == 0 && wk.prog.ds_at(s) { time(s, 1 << eval::DS_BITS, 0) } else { time(s + 1, 0, 0) });
                                    continue;
                                }
                            }
                            break;
                        }
                        if eval::trace() {
                            let f = frontier.frontier().first().copied().unwrap_or(u64::MAX);
                            debug.lock().unwrap()[me] = format!(
                                "w{me} f={f:x} layer={:?} {}",
                                layer.as_ref().map(|c| format!("{:x}", c.time())),
                                wk.said()
                            );
                        }
                    }
                })
                .connect_loop(handle);
        });
        // (a worker that leaves off says nothing more to those that wait for it: they leave off as it did. A world that
        // stays, or one of several processes, ends its process at a panic instead, but inside another evaluation)
        while (!told_by_exit || INNER.load(std::sync::atomic::Ordering::SeqCst) > 0) && w.has_dataflows() {
            if left_off.0.load(std::sync::atomic::Ordering::Relaxed) || QUIT.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
                std::panic::resume_unwind(Box::new("another worker of the world left off"));
            }
            w.step_or_park(Some(std::time::Duration::from_millis(50)));
        }
    })
    .unwrap_or_else(|e| match e.strip_prefix("failed to initialize networking: ").filter(|_| shared && !e.contains("temporarily unavailable")) {
        Some(why) => quit(3, format!("refused: the processes of ROFL_STORE did not meet: {why}")),
        None => panic!("no thread for the workers: {e}"),
    });
    // a cell that reads itself in the data: the program's own refusal, and the cycle
    let ds_cycle = || {
        if let Some(c) = prog.ds_layers.lock().unwrap().values().filter_map(|l| (**l).as_ref().err()).min() {
            let said = if c.is_empty() { prog.ds_refusal.clone() } else { prog.ds_refusal.replace("in the data a cell reads itself", &format!("in the data the cell reads itself: {c}")) };
            quit(2, format!("refused: {said}"));
        }
    };
    if resident {
        res.wait(1);
        ds_cycle();
        let shrugs = live::Shrugs { rules: rules.clone(), undefined: wfs_undefined.clone(), stated: stated.clone() };
        eprintln!("live: {} in {:.2} s on {} workers; one request a line on stdin", if first_change.is_some() { "raised from the kept world" } else { "evaluated" }, t1.elapsed().as_secs_f64(), workers);
        let mut live = live::Live { res, prog: Arc::clone(&prog), sets: Arc::clone(&kept_sets), shards: Arc::clone(&shards_end), files: files.clone(), paths: files.clone(), retract: retract.clone(), rules: live_rules, base: live_base, evals: 1, renewed: 1, vols: live::Reading::No(String::new()), again: 0, texts: as_read.1, seen: as_read.0, broken: false, until: 0, session, shrugs, cells: None };
        live.say_unknown(&late_holes.lock().unwrap());
        if let Some(by) = by_file.take().filter(|b| b.of.len() == files.len()) {
            live.vols = live::stated(by, &files, &live.base, kept_files);
            if matches!(live.vols, live::Reading::Done(_)) {
                live.base = Default::default();
            }
        }
        if let Some((out, add)) = first_change {
            // (its base facts are read from the files as they are now)
            if let Err(e) = live.evaluate(&out, &add, true) {
                eprintln!("live: {}", e["error"].as_str().unwrap_or(""));
                std::process::exit(70);
            }
            eprintln!("live: the first change taken in {:.2} s", t1.elapsed().as_secs_f64());
            if eval::trace() {
                eprintln!("rss with the first change: {} MB, {} words of base facts", rss_mb(), live.base.iter().map(|x| x.2.len()).sum::<usize>());
            }
        }
        // (from here on each change says what it moved of them, by what the world holds: as they were given it so far)
        if reads_cells {
            if let Err(e) = live.reads_cells(rounds.take().unwrap_or_default()) {
                eprintln!("live: {e}");
                std::process::exit(70);
            }
        }
        eval::DEADLINE.store(0, std::sync::atomic::Ordering::Relaxed);
        // each file read alone once the evaluation is done, the change it was raised for too (a file of rules read
        // alone evaluates the kernel's policy, which puts aside what an evaluation keeps process-wide), so that an
        // edit reads only its own
        if matches!(live.vols, live::Reading::No(_)) {
            live.vols = if retract.is_empty() { live::reading(files.clone()) } else { live::Reading::No("a fact retracted is no file's".into()) };
        }
        live.serve(socket.as_deref(), idle);
        // (not `quit`: the thread reading each file alone evaluates inside this process, and a `quit` met then unwinds
        // into the workers' guards, which wait for workers that never end)
        std::process::exit(0);
    }
    // (a worker that left off has said why: a decline or a refusal to `scoped`, a fault on stderr)
    if guards.join().iter().any(Result::is_err) {
        std::panic::resume_unwind(Box::new("a worker of the world left off"));
    }
    let may_unprove = prog.wit && VERB.load(std::sync::atomic::Ordering::Relaxed) && INNER.load(std::sync::atomic::Ordering::SeqCst) == 0 && std::env::var_os("ROFL_MESH_UNPROVED").is_none();
    if may_unprove && eval::MEM_WALL.load(std::sync::atomic::Ordering::Relaxed) && !asks_why && whys.is_empty() && whynots.is_empty() && excises.is_empty() && propose.is_none() && reads_no_proof(&rules, prog.doms.len(), prog.widen.len()) {
        without_proofs();
    }
    let whole = eval::WHOLE.load(std::sync::atomic::Ordering::Relaxed);
    // (a run that reached its end is not taken up again; one a wall of the machine stopped is, from its last layer)
    if let Some(k) = ckpt_end.filter(|_| !eval::stopped()) {
        k.done();
    }
    ds_cycle();
    // (a world that takes its changes itself is read from its sets: the rows of its data are gathered for no reader)
    let spares = WARM.load(std::sync::atomic::Ordering::Relaxed) && resume_from.as_deref() == Some(ON_HELD) && !eval::stopped() && !cut_by_wall(&prog) && !(judge_shrug || asks_out || explain || keys || hand_state) && questions.is_empty() && whys.is_empty() && whynots.is_empty() && excises.is_empty() && propose.is_none();
    let spared: Vec<bool> = prog.rels.iter().map(|r| spares && !shapes(&r.name) && !r.open && r.lat.is_none() && r.tree.is_none() && r.fin.is_none() && !prog.rels.iter().any(|l| l.fin.is_some_and(|f| prog.rels[f].name == r.name)) && world::PROMISES.get().is_none_or(|ps| !ps.iter().any(|p| p.of(&r.name, r.arity)))).collect();
    eval::rows_back(&prog, &shards_end, &mut kept_sets.lock().unwrap(), &told_back.lock().unwrap());
    {
        let wanted = |r: usize| if eval::stopped() { cut_shown_end[r] } else { shown[r] };
        let (spared, left): (Vec<_>, Vec<_>) = still_in.lock().unwrap().iter().copied().partition(|x| spared[x.1]);
        let (mut sets, mut results) = (kept_sets.lock().unwrap(), results.lock().unwrap());
        spared.into_iter().for_each(|(w, r)| results[r].0 += sets[w][r].n - sets[w][r].dead_n);
        lend_rows(&prog, &mut sets, &left, wanted, &mut results);
    }
    #[cfg(unix)]
    if let Some(kept) = stdout_kept {
        unsafe { dup2(kept, 1) };
    }
    if let Some((i, _)) = &node {
        let st = stats.lock().unwrap();
        let sum = |f: fn(&eval::Stats) -> u64| st.iter().map(f).sum::<u64>();
        eprintln!("engine {i}: firings {}, facts {}, reads {}, probes {}, sent {}", sum(|s| s.firings), sum(|s| s.derived), sum(|s| s.reads), sum(|s| s.probes), sum(|s| s.sent));
        if std::env::var("MESH_SHARE_HOMES").is_ok() {
            let hs = SHARE_HOMES.lock().unwrap();
            let mut by: Vec<(u64, usize)> = hs.iter().enumerate().map(|(m, n)| (*n, m)).filter(|x| x.0 > 0).collect();
            by.sort_unstable_by(|a, b| b.cmp(a));
            eprintln!("engine {i} homes {} rows {}", by.len(), by.iter().map(|x| x.0).sum::<u64>());
            for (n, m) in by.iter().take(15) {
                eprintln!("engine {i} home {m}: {n}");
            }
        }
        if std::env::var("MESH_SHARE_RELS").is_ok() {
            let res = results.lock().unwrap();
            let mut by: Vec<(usize, &str)> = res.iter().enumerate().map(|(r, e)| (e.0, prog.rels[r].name.as_str())).filter(|x| x.0 > 0).collect();
            by.sort_unstable_by(|a, b| b.cmp(a));
            for (n, name) in by.iter().take(25) {
                eprintln!("engine {i} rel {name}: {n}");
            }
        }
    }
    // (a process past the first ends in `gather`: what it spilled is said before)
    spill::report();
    if let Some((i, addresses)) = &node {
        // (what is unknown is told by all of the world, which no process of several holds)
        if gather(*i, addresses, deal.unwrap_or(0), &prog, &results, &stats) && !crate::brk!("unknown_told_of_a_part" => true; false) {
            left_alone("it holds an unknown");
            if hand {
                return again(argv().collect(), None);
            }
            exit_as(me("alone").args(argv()).status());
        }
    }
    let wall = t1.elapsed().as_secs_f64();
    phase(crate::phase::Phase::Answer);
    let stats = stats.lock().unwrap();
    let sum = |f: fn(&eval::Stats) -> u64| stats.iter().map(f).sum::<u64>();
    // what `rofl load` says the evaluation cost, the units its walls count: firings, and the rows the world holds
    let cost = format!("cost: {} steps, {} rows at peak", sum(|s| s.firings), sum(|s| s.derived));
    let fired = sum(|s| s.firings) as i64;
    // (a round tells what the one before it fired: what the last ones did is told here)
    crate::engine::STEPS_DONE.fetch_add(fired - sum(|s| s.said) as i64, std::sync::atomic::Ordering::Relaxed);
    crate::engine::READS_DONE.fetch_add(sum(|s| s.reads) as i64 - sum(|s| s.read_said) as i64, std::sync::atomic::Ordering::Relaxed);
    series::done(workers, stats.iter().map(|s| s.rounds).max().unwrap_or(0), sum(|s| s.firings), sum(|s| s.derived));
    if !HAND.load(std::sync::atomic::Ordering::Relaxed) && INNER.load(std::sync::atomic::Ordering::Relaxed) == 0 { eprintln!(
        "evaluated: {:.2} s on {} workers; rounds {}, firings {}, facts {}, sent {}, probes {}, reads {}, seal {:.2} s",
        wall,
        workers,
        stats.iter().map(|s| s.rounds).max().unwrap_or(0),
        sum(|s| s.firings),
        sum(|s| s.derived),
        sum(|s| s.sent),
        sum(|s| s.probes),
        sum(|s| s.reads),
        sum(|s| s.seal_ns) as f64 / 1e9
    ); }
    if let Some(out) = &profile_child {
        let profs: Vec<&eval::Prof> = stats.iter().filter_map(|s| s.prof.as_deref()).collect();
        let walked: Vec<String> = trees.iter().flat_map(|t| [t.2.clone(), t.3.clone()]).filter(|x| !x.is_empty()).collect();
        let mut text = prof::text(&prog, &profs, if costs_alone { None } else { Some(results.lock().unwrap()) }.as_deref().map(Vec::as_slice), &base_rows, &walked);
        if out.is_empty() {
            *PROFILED.lock().unwrap() = Some(text);
        } else {
            if let Some(s) = session.as_mut() {
                text.push_str(&s.eval.kernel_profile());
            }
            put(out, text);
            quit(0, String::new());
        }
    }
    if eval::trace() {
        let mut by = vec![0u64; prog.plans.len()];
        for st in stats.iter() {
            for (i, c) in st.by_plan.iter().enumerate() {
                by[i] += c;
            }
        }
        let mut top: Vec<usize> = (0..by.len()).collect();
        top.sort_by_key(|&i| std::cmp::Reverse(by[i]));
        for &i in top.iter().take(12) {
            let pl = &prog.plans[i];
            eprintln!("{} reads, plan {} from {:?}: {}", by[i], i, pl.src.as_ref().map(|s| &prog.rels[s.0].name), prog.rules[pl.rule].text);
            for st in &pl.steps {
                match st {
                    plan::Step::Look { arr, key, neg, .. } => eprintln!("    {}{} key {:?} cols {:?}", if *neg { "not " } else { "" }, prog.rels[prog.arrs[*arr].rel].name, key, prog.arrs[*arr].key),
                    s => eprintln!("    {s:?}"),
                }
            }
        }
    }
    // the policy's own run (scoped) says nothing of its tables: what a trace reads is the world's
    if eval::trace() && INNER.load(std::sync::atomic::Ordering::Relaxed) == 0 {
        let g: Vec<_> = shards_end.iter().map(|l| l.read().unwrap()).collect();
        let mut by: Vec<(usize, usize, usize)> = vec![(0, 0, 0); prog.rels.len()];
        let (mut ar, mut ai) = (0, 0);
        for sh in &g {
            for (i, a) in sh.iter().enumerate() {
                let (r, x) = a.bytes();
                ar += r;
                ai += x;
                if let Some(st) = prog.stores.get(i) {
                    by[st.rel].1 += r + x;
                }
            }
        }
        let st = sets_bytes.lock().unwrap();
        let (sr, si) = st.iter().fold((0, 0), |a, (_, r, i)| (a.0 + r, a.1 + i));
        for (rel, r, i) in st.iter() {
            by[*rel].0 += r + i;
        }
        for (i, b) in by.iter_mut().enumerate() {
            b.2 = i;
        }
        by.sort_by_key(|b| std::cmp::Reverse(b.0 + b.1));
        eprintln!("bytes: witnesses {} MB of the sets, {} derivations kept", wit_bytes.load(std::sync::atomic::Ordering::Relaxed) >> 20, wit_n.load(std::sync::atomic::Ordering::Relaxed));
        eprintln!("bytes: sets rows {} MB table {} MB; arrangements rows {} MB index {} MB", sr >> 20, si >> 20, ar >> 20, ai >> 20);
        for b in by.iter().take(12) {
            eprintln!("    {} MB set {} MB arrangements {} ({} of them): {}", (b.0 + b.1) >> 20, b.0 >> 20, b.1 >> 20, prog.rels[b.2].stores.len(), prog.rels[b.2].name);
        }
    }
    if eval::trace() {
        eprintln!("rss at the end: {} MB", rss_mb());
    }
    let gathered = Arc::clone(&results);
    let mut results = results.lock().unwrap();
    if let Some(a) = same_end {
        let from = a.from();
        left.iter_mut().enumerate().for_each(|(r, l)| *l |= from[r] && !a.read(r));
        if let Some(Ok(said)) = TAKEN.lock().unwrap().as_mut() {
            said.0 -= again_heads.iter().filter(|&&r| from[r]).count();
        }
    }
    // what was left in the kept world's file is read from it for the questions and the world kept anew
    if let Some(img) = kept_img.as_ref().filter(|_| left.contains(&true)) {
        let rows = img.rows_of(|_| true);
        for (r, _) in left.iter().enumerate().filter(|x| *x.1) {
            results[r].2 = spill::copy(rows[r].rows.len() * 8, || rows[r].rows.to_vec()).into();
        }
    }
    // a request a rule concluded is answered too
    if let Some(r) = request_rel.filter(|_| explain) {
        requests = results[r].2.to_vec();
    }
    {
        let mut by: crate::mesh::HashMap<usize, HashSet<&[u64]>> = Default::default();
        past_holes.extend(eval::late_holes(&prog, &late_holes.lock().unwrap(), |r, row| {
            !row.is_empty() && by.entry(r).or_insert_with(|| results[r].2.chunks(prog.rels[r].arity).collect()).contains(row) || row.is_empty() && results[r].0 > 0
        }));
    }
    if let (Some(h), false) = (prog.hole, past_holes.is_empty()) {
        let e = &mut results[h];
        let mut sets = kept_sets.lock().unwrap();
        for row in past_holes.chunks(2) {
            if !e.2.chunks(2).any(|x| x == row) {
                e.0 += 1;
                e.1 = e.1.wrapping_add(val::hash_row(7, row));
                e.2.vec().extend_from_slice(row);
            }
            // (where its worker finds it: a change takes it out with the rest of what is unknown)
            let owner = eval::fact_owner(&prog, h, row, sets.len().max(1));
            if let Some(set) = sets.get_mut(owner).and_then(|sh| sh.get_mut(h)).filter(|set| !set.contains(row)) {
                set.insert(row);
                let i = set.n - 1;
                set.witness(i, &[eval::AXIOM]);
            }
        }
        // (a state kept as rows reads each worker's share where it lies among them: resume::rows_state)
        let lie: Vec<u64> = order.lock().unwrap().iter().filter_map(|&w| sets.get(w)?.get(h)).flat_map(|set| set.held().flatten().copied()).collect();
        if lie.len() == e.2.len() {
            e.2 = lie.into();
        }
    }
    // a world the wall cut holds the hole that says so, as the current engine writes it at its wall
    // (and every lattice it left open, each value it reached a bound, none final)
    if let (true, Some(h)) = (cut_by_wall(&prog), prog.hole) {
        let d = val::dict();
        let wall = d.atom(wall_name(&prog));
        let mut rows = vec![[d.atom("$adhoc"), wall]];
        rows.extend(prog.open_lattices().into_iter().map(|l| [d.func(d.atom("$lattice"), &[d.atom(l)]), wall]));
        let mut sets = kept_sets.lock().unwrap();

        for row in rows {
            if let Some(set) = sets.first_mut().and_then(|sh| sh.get_mut(h)).filter(|set| !set.contains(&row)) {
                set.insert(&row);
                let i = set.n - 1;
                set.witness(i, &[eval::AXIOM]);
            }
            let e = &mut results[h];
            if !e.2.chunks(2).any(|x| x == row) {
                e.0 += 1;
                e.1 = e.1.wrapping_add(val::hash_row(7, &row));
                e.2.vec().extend_from_slice(&row);
            }
        }
        // where the shrugs were written before the evaluation, for the rules that read them, the wall's comes after it
        if let (false, Some(&r)) = (shrug_after, prog.rel_ix.get(&("shrug[$kernel]".to_string(), 3))) {
            let row = [d.atom("$adhoc"), d.atom("budget"), shrug::spent(&prog, wall_name(&prog))];
            let e = &mut results[r];
            if !e.2.chunks(3).any(|x| x == row) {
                e.0 += 1;
                e.1 = e.1.wrapping_add(val::hash_row(7, &row));
                e.2.vec().extend_from_slice(&row);
            }
        }
    }
    // the pairs of a walked closure an edge with an unknown end leaves unknown: rows of the closure's own, as a stored one's
    for (n, t) in prog.trees.iter().enumerate() {
        let mut unk = unk_rows.lock().unwrap();
        for tag in [1 << 40, 1 << 41, 1 << 42] {
            let edges: Vec<(u64, u64)> = unk.iter().filter(|x| x.0 == t.of | tag).flat_map(|x| x.1.chunks(2).map(|r| (r[0], r[1]))).collect();
            if !edges.is_empty() {
                let g: Vec<_> = shards_end.iter().map(|l| l.read().unwrap()).collect();
                let ix = prog.tree(n, &g.iter().map(|x| &**x).collect::<Vec<_>>());
                let mut pairs = Vec::new();
                for e in edges {
                    let of_e = eval::unknown_pairs(ix, std::iter::once(e));
                    if prog.edges_on {
                        prog.edges.lock().unwrap().extend(of_e.iter().map(|&(p, c)| (shrug::node(&prog, t.rel, &[p, c]), shrug::node(&prog, t.of, &[e.0, e.1]))));
                    }
                    pairs.extend(of_e);
                }
                pairs.sort_unstable();
                pairs.dedup();
                unk.push((t.rel | tag, pairs.into_iter().flat_map(|(p, c)| [p, c]).collect()));
            }
        }
    }
    // written after the evaluation; and written again where the rules that read them ran before some of them (`late`
    // refuses the world whose rules would have read one that moved)
    let rewrite = judge_shrug && rules_read_shrug && !cut_by_wall(&prog);
    if shrug_after || rewrite {
        let unk: Vec<(usize, Vec<u64>)> = unk_rows.lock().unwrap().iter().filter(|x| x.0 & 1 << 40 != 0).map(|x| (x.0 & !(1 << 40), x.1.clone())).collect();
        let rows = shrug::rows(&prog, &rules, &results, &unk, &wfs_undefined, &stated);
        if let (Some(&r), false) = (prog.rel_ix.get(&("shrug[$kernel]".to_string(), 3)), rows.is_empty() && !rewrite) {
            let mut sets = kept_sets.lock().unwrap();
            let e = &mut results[r];
            if rewrite {
                let now: HashSet<&[u64]> = rows.chunks(3).collect();
                let (keep, gone): (Vec<&[u64]>, Vec<&[u64]>) = e.2.chunks(3).partition(|row| now.contains(row));
                for row in gone.iter() {
                    for set in sets.iter_mut().filter_map(|sh| sh.get_mut(r)) {
                        if let Some(i) = set.find(row) {
                            set.kill(i);
                        }
                    }
                }
                *e = (keep.len(), keep.iter().fold(0u64, |h, row| h.wrapping_add(val::hash_row(7, row))), keep.concat().into());
            }
            let mut have: HashSet<Vec<u64>> = e.2.chunks(3).map(<[u64]>::to_vec).collect();
            for row in rows.chunks(3) {
                let held = sets.iter().any(|sh| sh.get(r).is_some_and(|set| set.contains(row)));
                // (where its worker finds it: a change takes it out as a fact given)
                let owner = eval::fact_owner(&prog, r, row, sets.len().max(1));
                if let Some(set) = sets.get_mut(owner).and_then(|sh| sh.get_mut(r)).filter(|_| !held) {
                    set.insert(row);
                    let i = set.n - 1;
                    set.witness(i, &[eval::AXIOM]);
                }
                if keep_state {
                    gave.push(("shrug[$kernel]".to_string(), 3, row.to_vec()));
                }
                if have.insert(row.to_vec()) {
                    e.0 += 1;
                    e.1 = e.1.wrapping_add(val::hash_row(7, row));
                    e.2.vec().extend_from_slice(row);
                }
            }
            // (a state kept as rows reads each worker's share where it lies among them: resume::rows_state)
            let lie: Vec<u64> = order.lock().unwrap().iter().filter_map(|&w| sets.get(w)?.get(r)).flat_map(|set| set.held().flatten().copied()).collect();
            if lie.len() == e.2.len() {
                e.2 = lie.into();
            }
        }
    }
    if live && (cut_by_wall(&prog) || prog.budget > 0 && prog.spent.load(std::sync::atomic::Ordering::Relaxed) >= prog.budget) {
        declined("the change met a wall");
    }
    if prog.wit && !prog.beaten.lock().unwrap().is_empty() {
        if let Some(m) = withdraw(&prog, &kept_sets.lock().unwrap(), &mut results, &shown) {
            // past a wall the rows are the cut's: a dominance the cut left half-applied refuses nothing
            let walled = cut_by_wall(&prog) || prog.budget > 0 && prog.spent.load(std::sync::atomic::Ordering::Relaxed) >= prog.budget;
            if !walled {
                quit(3, format!("refused: {m}"));
            }
        }
    }
    let (moot, stand) = moot_faults(&prog, &mut results);
    one_reason(&prog, &mut results);
    // a lattice cell this evaluation left a hole withdraws its value from every reader: evaluated again with it held
    if !live && wfs_child.is_none() && ds_child.is_none() && shrug_child.is_none() && cells_child.is_none() && widen_child.is_none() && below_of.is_none() {
        let cells = lattice_holes(&prog, &results);
        let round: u32 = knob("MESH_HOLED_ROUND").and_then(|x| x.parse().ok()).unwrap_or(0);
        let cells: crate::mesh::HashSet<(usize, Vec<u64>)> = cells.into_iter().filter(|c| !moot.contains(c)).collect();
        if round < 4 && prog.widen.is_empty() && (cells.iter().any(|c| !prog.held_holes.contains(c)) || moot.iter().any(|c| !prog.moot.contains(c))) {
            let mut all: std::collections::BTreeMap<(String, usize), Vec<u64>> = Default::default();
            for (r, k) in cells.iter().chain(prog.held_holes.iter()).collect::<std::collections::BTreeSet<_>>() {
                if k.is_empty() {
                    all.entry((format!("*{}", prog.rels[*r].name), 1)).or_default().push(0);
                    continue;
                }
                all.entry((prog.rels[*r].name.clone(), k.len())).or_default().extend_from_slice(k);
            }
            for (r, k) in moot.iter().chain(prog.moot.iter()).collect::<std::collections::BTreeSet<_>>() {
                all.entry((format!("!{}", prog.rels[*r].name), k.len())).or_default().extend_from_slice(k);
            }
            let why = val::dict().atom("agg_type_error");
            let named: HashSet<u64> = prog.hole.map(|h| results[h].2.chunks(2).filter(|r| r[1] == why).map(|r| r[0]).collect()).unwrap_or_default();
            let off: Vec<(usize, u64)> = if named.is_empty() { Vec::new() } else { cells.iter().map(|c| (c.0, eval::lattice_term(&prog.rels[c.0].name, &c.1))).filter(|c| named.contains(&c.1)).collect() };
            let faults = ring_faults(&prog, &cells, &stand, &off, &prog.ring_faults);
            if !faults.is_empty() && brk!("ring_fault_lost" => false; true) {
                all.insert(("$faults".to_string(), 2), faults);
            }
            let f = crate::tmp::at("mesh-holed");
            wfs::write(f.to_str().unwrap(), all.iter().map(|((n, a), rows)| (n.as_str(), *a, rows.len() / (*a).max(1), rows)));
            let mut args: Vec<String> = Vec::new();
            let mut it = argv();
            while let Some(a) = it.next() {
                if a == "--holed" {
                    it.next();
                } else {
                    args.push(a);
                }
            }
            drop(results);
            if hand {
                args.extend(["--holed".to_string(), f.to_string_lossy().into_owned()]);
                again(args, Some(("MESH_HOLED_ROUND", (round + 1).to_string())));
                let _ = std::fs::remove_file(&f);
                return;
            }
            let st = me("holes").args(&args).arg("--holed").arg(&f).env("MESH_HOLED_ROUND", (round + 1).to_string()).status();
            let _ = std::fs::remove_file(&f);
            exit_as(st);
        }
    }
    // a cell a wall left on an improving cycle never settles: withdrawn, with every fact and cell that rested on it
    if cut_by_wall(&prog) && keep_sets {
        if let Some(h) = prog.hole {
            let open: Vec<usize> = (0..prog.rels.len()).filter(|&r| prog.rels[r].lat.is_some() && prog.open_lattices().contains(&prog.rels[r].name.split('[').next().unwrap_or_default())).collect();
            let mut sets = kept_sets.lock().unwrap();
            // a join grows by what it is given: only an order lattice improves round a cycle
            let order: Vec<usize> = open.iter().copied().filter(|&r| matches!(prog.rels[r].lat.as_deref(), Some("min" | "max" | "dom"))).collect();
            let cyc = cycle::cells(&prog, &sets, &order);
            // a cell widened before the wall encloses no least value: its recursion never settled on it
            let wide: Vec<(usize, Vec<u64>)> = prog.frozen.keys().filter(|(r, _)| open.contains(r)).cloned().collect();
            if !cyc.is_empty() || !wide.is_empty() {
                let d = val::dict();
                let cells: Vec<(usize, Vec<u64>)> = cyc.iter().chain(&wide).cloned().collect();
                let gone = cycle::withdraw(&prog, &mut sets, &mut results, &open, &cells);
                let rows: Vec<[u64; 2]> = cyc.iter().map(|(r, k)| (r, k, "improving_cycle")).chain(wide.iter().map(|(r, k)| (r, k, wall_name(&prog)))).chain(gone.iter().map(|(r, k)| (r, k, "support_withdrawn"))).map(|(r, k, why)| [eval::lattice_term(&prog.rels[*r].name, k), d.atom(why)]).collect();
                let e = &mut results[h];
                let mut have: HashSet<Vec<u64>> = e.2.chunks(2).map(<[u64]>::to_vec).collect();
                for row in rows {
                    if have.insert(row.to_vec()) {
                        e.0 += 1;
                        e.1 = e.1.wrapping_add(val::hash_row(7, &row));
                        e.2.vec().extend_from_slice(&row);
                    }
                    if let Some(set) = sets.first_mut().and_then(|sh| sh.get_mut(h)).filter(|set| !set.contains(&row)) {
                        set.insert(&row);
                        let i = set.n - 1;
                        set.witness(i, &[eval::AXIOM]);
                    }
                }
            }
        }
    }
    // an open answer holds for every value at its open places: it is no fact, the instances its readers took are
    for (i, r) in prog.rels.iter().enumerate().filter(|(_, r)| r.open && r.arity > 0) {
        let e = &mut results[i];
        let rows: Vec<&[u64]> = e.2.chunks(r.arity).collect();
        let mut kept = Vec::new();
        let (mut n, mut h) = (0usize, 0u64);
        for row in &rows {
            let covered = row.contains(&eval::any());
            if !covered {
                n += 1;
                h = h.wrapping_add(val::hash_row(7, row));
                if shown[i] {
                    kept.extend_from_slice(row);
                }
            }
        }
        *e = (n, h, kept.into());
    }
    // a head's book named by a value the world names as no book
    if let Some(i) = prog.rels.iter().position(|r| r.name == "$book_missing[$kernel]") {
        if let Some(v) = results[i].2.first() {
            let mut t = String::new();
            val::dict().show(*v, &mut t);
            quit(2, format!("refused: a head's book named by the value {t}, which the world names as no book"));
        }
    }
    // a declared function or tree that the evaluation broke refuses the world
    if eval::PROMISE_BROKE.load(std::sync::atomic::Ordering::Relaxed) && knob("MESH_KEEP_PROMISES").is_none() {
        if hand {
            return again(argv().collect(), Some(("MESH_KEEP_PROMISES", "1".into())));
        }
        let st = me("promises kept").args(argv()).env("MESH_KEEP_PROMISES", "1").status();
        exit_as(st);
    }
    if let Some(e) = world::broken(&prog.rels.iter().zip(results.iter()).map(|(r, e)| (r.name.as_str(), r.arity, &e.2[..])).collect::<Vec<_>>()) {
        quit(2, format!("refused: {e}"));
    }
    // a closure walked holds no rows: its census is read off its tree
    {
        let g: Vec<_> = shards_end.iter().map(|l| l.read().unwrap()).collect();
        let sh: Vec<&Vec<store::Arrangement>> = g.iter().map(|x| &**x).collect();
        for (t, def) in prog.trees.iter().enumerate() {
            let ix = prog.tree(t, &sh);
            let e = &mut results[def.rel];
            ix.each(None, None, None, |p, d| {
                e.0 += 1;
                e.1 = e.1.wrapping_add(val::hash_row(7, &[p, d]));
                if shown[def.rel] {
                    e.2.vec().extend_from_slice(&[p, d]);
                }
            });
        }
    }
    let d = val::dict();
    let mut by_name: Vec<usize> = (0..prog.rels.len()).collect();
    by_name.sort_by(|&a, &b| (&prog.rels[a].name, prog.rels[a].arity).cmp(&(&prog.rels[b].name, prog.rels[b].arity)));
    let walled = cut_by_wall(&prog) || prog.budget > 0 && prog.spent.load(std::sync::atomic::Ordering::Relaxed) >= prog.budget;
    // a tick that holds nothing and stages nothing is quiescent, and one a wall cut is no pause: the world does not advance, and this evaluation is its state
    if ticks > 0 && (!holds || walled) && next_holes.lock().unwrap().is_empty() && !prog.rels.iter().enumerate().any(|(i, r)| r.name.contains("@next[") && results[i].0 > 0) {
        ticks = 0;
    }
    if ticks > 0 && staged.is_some() && next_holes.lock().unwrap().is_empty() {
        let out: std::collections::BTreeMap<String, Vec<u64>> = prog.rels.iter().enumerate().filter_map(|(i, r)| {
            let name = r.name.split_once("@next[").filter(|_| prog.derived_next != Some(i)).map(|(n, b)| format!("{n}[{b}"))?;
            let mut rs: Vec<&[u64]> = results[i].2.chunks(r.arity.max(1)).collect();
            rs.sort();
            Some((name, rs.concat())).filter(|x| !x.1.is_empty())
        }).collect();
        if out == staged_in {
            ticks = 0;
        }
    }
    if let (Some(w), Some((_, out))) = (&wfs, &wfs_child) {
        // and what a hole left out of them, unknown: a negation of it is undecided in the next round
        let unk: Vec<(String, usize, usize, Vec<u64>)> = unk_rows.lock().unwrap().iter().filter(|x| x.0 & 1 << 40 != 0 && w.derived.contains(&prog.rels[x.0 & !(1 << 40)].name)).map(|x| {
            let r = &prog.rels[x.0 & !(1 << 40)];
            (format!("?{}", r.name), r.arity, 1, x.1.clone())
        }).collect();
        wfs::write(out, prog.rels.iter().enumerate().filter(|(_, r)| w.derived.contains(&r.name)).map(|(i, r)| (r.name.as_str(), r.arity, results[i].0, &results[i].2[..])).chain(unk.iter().map(|(n, a, c, rows)| (n.as_str(), *a, *c, &rows[..]))));
        quit(0, String::new());
    }
    if let Some((_, out)) = &widen_child {
        let w = wide.lock().unwrap();
        let fresh: Vec<_> = w.1.iter().filter(|x| !w.2.contains(&x.0)).cloned().collect();
        // the faults of the rules met on the way to the widened values, which the world then reads unknown
        let d = val::dict();
        // only a rule of a widened hull's recursion reads its cell before it closes
        let inside: crate::mesh::HashSet<u64> = prog
            .rules
            .iter()
            .filter(|r| prog.widen.keys().any(|&w| r.head.rel == w || (prog.reaches(w, r.head.rel) && prog.reaches(r.head.rel, w))))
            .map(|r| d.func(d.atom("$rule"), &[r.rid]))
            // (and a widened cell that took a fault says the fault: it has no value to enclose)
            .chain(w.0.iter().map(|(r, k, _, _)| eval::lattice_term(&prog.rels[*r].name, k)))
            .collect();
        let faults: Vec<u64> = prog.hole.map(|h| results[h].2.chunks(2).filter(|r| inside.contains(&r[0]) && d.text(r[1]).is_some_and(|c| c != "support_withdrawn")).flatten().copied().collect()).unwrap_or_default();
        wfs::widen_write(out, &prog, &w.0, &fresh, &faults, &w.3);
        quit(0, String::new());
    }
    if let Some((_, out)) = &cells_child {
        let sets = kept_sets.lock().unwrap();
        let asked = asked.lock().unwrap();
        let shards = Shard::of(&sets);
        let mut w = why::Why::new(&prog, &shards, session.as_mut());
        let now = w.cells(false, &asked);
        let lat = w.lattice_members();
        let dominated = w.dominated();
        let next = w.cells(true, &asked);
        wfs::write(out, wfs::CELLS.iter().zip(now.iter().chain(lat.iter()).chain([&dominated]).chain(next.iter())).map(|((n, a), rows)| (*n, *a, rows.len() / a, rows)));
        quit(0, String::new());
    }
    if let Some((_, out)) = &shrug_child {
        let unk: Vec<(usize, Vec<u64>)> = unk_rows.lock().unwrap().iter().filter(|x| x.0 & 1 << 40 != 0).map(|x| (x.0 & !(1 << 40), x.1.clone())).collect();
        let rows = shrug::rows(&prog, &rules, &results, &unk, &wfs_undefined, &stated);
        wfs::write(out, std::iter::once(("shrug[$kernel]", 3, rows.len() / 3, &rows)));
        quit(0, String::new());
    }
    // past a wall the rows are the cut's, which its hole says: nothing is refused over them
    if judge_shrug && !walled {
        let unk: Vec<(usize, Vec<u64>)> = unk_rows.lock().unwrap().iter().filter(|x| x.0 & 1 << 40 != 0).map(|x| (x.0 & !(1 << 40), x.1.clone())).collect();
        if let Some(e) = shrug::late(&prog, &rules, &results, &unk, &wfs_undefined, &stated, &given_shrugs) {
            quit(2, format!("refused: {e}"));
        }
    }
    if let Some((_, out)) = &ds_child {
        let into: crate::mesh::HashSet<usize> = prog.ds.iter().map(|d| d.0).collect();
        let unk = unk_rows.lock().unwrap();
        let unk: Vec<(String, usize, Vec<u64>)> = prog.ds.iter().map(|&(i, _)| (format!("?{}", prog.rels[i].name), prog.rels[i].arity, unk.iter().filter(|x| x.0 == i).flat_map(|x| x.1.iter().copied()).collect())).collect();
        let rows = |i: usize| (results[i].0, &results[i].2[..]);
        let cyc: Vec<u64> = if ds_first { dscycle::cycle(&prog, &ds_comp, &rows).map(|c| vec![val::dict().str(&c)]).unwrap_or_default() } else { Vec::new() };
        wfs::write(out, prog.rels.iter().enumerate().filter(|(i, _)| into.contains(i)).map(|(i, r)| (r.name.as_str(), r.arity, results[i].0, &results[i].2[..])).chain(unk.iter().map(|(n, a, rows)| (n.as_str(), *a, rows.len() / a.max(&1), &rows[..]))).chain(std::iter::once(("$ds_cycle", 1, cyc.len(), &cyc[..]))));
        quit(0, String::new());
    }
    if let (Some((_, out)), true) = (&below_of, cut_by_wall(&prog)) {
        // a world below the run's walls cut feeds no row: each relation it feeds is named, left out
        let d = val::dict();
        let names: Vec<u64> = fed.iter().map(|n| d.atom(n)).collect();
        wfs::write(out, std::iter::once((wfs::BELOW_CUT, 1, names.len(), &names)));
        quit(0, String::new());
    }
    if let Some((_, out)) = &below_of {
        // and what it has no answer for: a fed relation's unknown tuples, as `?rel`
        let unk = unk_rows.lock().unwrap();
        let unk: Vec<(String, usize, Vec<u64>)> = prog.rels.iter().enumerate().filter(|(_, r)| fed.contains(&r.name)).map(|(i, r)| (format!("?{}", r.name), r.arity, unk.iter().filter(|x| x.0 == i | 1 << 42).flat_map(|x| x.1.iter().map(|&v| if label::wild(v) { eval::unk() } else { v })).collect::<Vec<u64>>())).filter(|x| !x.2.is_empty()).collect();
        wfs::write(out, prog.rels.iter().enumerate().filter(|(_, r)| fed.contains(&r.name) || r.name.starts_with("unknown[")).map(|(i, r)| (r.name.as_str(), r.arity, results[i].0, &results[i].2[..])).chain(unk.iter().map(|(n, a, rows)| (n.as_str(), *a, rows.len() / a.max(&1), &rows[..]))));
        quit(0, String::new());
    }
    // what the world asked of the outside: its answers loaded, the world evaluated again with them, until it asks nothing more
    if asks_out && ticks == 0 && !ROUNDS_BY_CALLER.load(std::sync::atomic::Ordering::Relaxed) {
        let round: u32 = std::env::var("MESH_REQ_ROUND").ok().and_then(|r| r.parse().ok()).unwrap_or(0).max(REQ_ROUND.load(std::sync::atomic::Ordering::Relaxed));
        if let (Some(s), true, false) = (session.as_mut(), round < 32, asks_nothing(&prog, &results)) {
            for (i, r) in prog.rels.iter().enumerate() {
                let Some((name, book)) = r.name.strip_suffix(']').and_then(|n| n.split_once('[')) else { continue };
                if name.starts_with('$') || book.starts_with('$') || r.arity == 0 {
                    continue;
                }
                let (rs, ps) = (s.eval.h.intern(name), s.eval.h.intern(book));
                for row in results[r.fin.unwrap_or(i)].2.chunks(r.arity) {
                    let args: Vec<crate::term::Term> = row.iter().map(|v| whynot::term(s, *v)).collect();
                    let h = std::mem::take(&mut s.eval.h);
                    s.eval.store.put(&h, rs, ps, &args, 0);
                    s.eval.h = h;
                }
            }
            s.captured = Some(Default::default());
            crate::session::CAPTURE_ONLY.store(true, std::sync::atomic::Ordering::Relaxed);
            s.post = crate::adapter::POSTED.lock().unwrap().take();
            let asked = s.requests_round();
            *crate::adapter::POSTED.lock().unwrap() = s.post.take();
            crate::session::CAPTURE_ONLY.store(false, std::sync::atomic::Ordering::Relaxed);
            match asked {
                Ok(n) if n > 0 => {
                    let f = crate::tmp::at(&format!("mesh-answers-{round}.rofl"));
                    let crate::session::Captured { text, files } = s.captured.take().unwrap_or_default();
                    if std::env::var_os("MESH_TRACE").is_some() {
                        eprintln!("answers of round {round}:\n{text}");
                    }
                    put(&f, text);
                    let mut answers = vec![f];
                    for (k, text) in files.into_iter().enumerate() {
                        answers.push(crate::tmp::at(&format!("mesh-answers-{round}.{k}.rofl")));
                        put(&answers[k + 1], text);
                    }
                    let gone = |answers: &[std::path::PathBuf]| answers.iter().for_each(|f| _ = std::fs::remove_file(f));
                    if hand {
                        // (in this process: the world evaluated again with the answers is the one handed back)
                        let mut again: Vec<String> = argv().collect();
                        again.extend(answers.iter().map(|f| f.to_string_lossy().into_owned()));
                        REQ_ROUND.store(round + 1, std::sync::atomic::Ordering::Relaxed);
                        main(again);
                        gone(&answers);
                        // (what each round's scans read is the world's, kept with it)
                        if let Some(w) = HANDED.lock().unwrap().as_mut() {
                            let mut scans = std::mem::take(&mut s.eval.scans);
                            scans.append(&mut w.eval.scans);
                            w.eval.scans = scans;
                        }
                        return;
                    }
                    let st = me("a scan request").args(argv()).args(&answers).env("MESH_REQ_ROUND", (round + 1).to_string()).status();
                    gone(&answers);
                    exit_as(st);
                }
                Ok(_) => {}
                Err(m) => {
                    quit(3, format!("refused: {m}"));
                }
            }
        }
    }
    // a later tick runs the program the first one judged
    if strata && staged.is_none() {
        if let Some(s) = session.as_mut() {
            let d = val::dict();
            let mut table = Vec::new();
            for (i, r) in prog.rels.iter().enumerate().filter(|(_, r)| r.name.starts_with("stratum[") && r.arity == 2) {
                for row in results[r.fin.unwrap_or(i)].2.chunks(2) {
                    if let (Some(n), Some(k)) = (d.text(row[0]), val::as_int(row[1])) {
                        table.push((s.eval.h.intern(&n), k));
                    }
                }
            }
            if let Some(m) = s.eval.strata_refusal(&table) {
                quit(3, format!("refused: {m}"));
            }
        }
    }
    // under --explain the census is the second evaluation's
    for i in by_name.into_iter().filter(|_| !explain && ticks == 0 && !hand) {
        let r = &prog.rels[i];
        if r.name.starts_with("$lat") || r.name.contains("$wfs[") {
            continue;
        }
        let (n, h, rows) = &results[r.fin.unwrap_or(i)];
        if state {
            state_lines(&r.name, r.arity, *n, rows).iter().for_each(|l| println!("{l}"));
            continue;
        }
        println!("{}\t{}\t{:016x}", r.name, n, val::fin(*h));
        if printed[r.fin.unwrap_or(i)] {
            let mut lines: Vec<String> = Vec::new();
            for row in rows.chunks(r.arity.max(1)) {
                let mut s = format!("{}(", r.name);
                for (j, v) in row.iter().enumerate().take(r.arity) {
                    if j > 0 {
                        s.push_str(", ");
                    }
                    d.show(*v, &mut s);
                }
                s.push(')');
                lines.push(s);
            }
            lines.sort();
            for l in &lines {
                println!("{l}.");
            }
        }
    }
    let mut code = 0;
    let cut = cut_by_wall(&prog);
    if hand {
        let rels = ask::rows(&prog, &results);
        // (a view's rows are never stored: the session solves its rules' bodies over the rows)
        // (one answered on demand is unfolded over the rows as they lie, where they hold all it reads)
        let sets = kept_sets.lock().unwrap();
        let shards = Shard::of(&sets);
        let whole = !cut && ticks == 0 && !left.contains(&true) && unk_rows.lock().unwrap().is_empty();
        let mut unfolded = |q: &str| session.as_mut().filter(|_| whole)?.ask_called(q, |e, l| wn::unfold(e, &prog, &shards, l));
        let told: Vec<Told> = questions.iter().filter_map(|q| ask::answer(&rels, prog.coned.is_some(), cut, q).or_else(|| unfolded(q)).or_else(|| ask::unheld(&prog, q)).map(|a| {
            let at = ask::places(&rels, &a, q);
            (q.clone(), a, at)
        })).collect();
        drop(shards);
        drop(sets);
        fill |= told.len() < questions.len();
        if fill && node.is_some() {
            drop(results);
            left_alone("the question walks all its rows");
            return again(argv().collect(), None);
        }
        *HANDED_ASK.lock().unwrap() = told;
        // (a question its rows do not answer is asked of the session, which is given what the workers hold: what was
        // left in the kept world's file is put back among it)
        if fill && left.contains(&true) {
            let mut sets = kept_sets.lock().unwrap();
            for (r, rel) in prog.rels.iter().enumerate().filter(|(r, _)| left[*r]) {
                if rel.arity == 0 {
                    if results[r].0 > 0 {
                        sets[eval::fact_owner(&prog, r, &[], workers)][r].insert(&[]);
                    }
                    continue;
                }
                for row in results[r].2.chunks(rel.arity) {
                    sets[eval::fact_owner(&prog, r, row, workers)][r].insert(row);
                }
            }
        }
    }
    // a whynot is walked over the rows
    let mut native: Vec<Option<(String, bool)>> = vec![None; whynots.len()];
    if !whynots.is_empty() && !explain {
        if let Some(s) = session.as_mut() {
            let sets = kept_sets.lock().unwrap();
            native = walk_whynots(s, &prog, &Shard::of(&sets), &unk_rows.lock().unwrap(), &staged_said, &whynots, &bounds);
        }
    }
    if (hand && fill) || !whys.is_empty() || explain {
        if let Some(s) = session.as_mut() {
            // (a why tells its negations from mesh's own rows, why::neg_demo, and a whynot was walked over them: the session
            // is given the world's facts only for a question the rows cannot answer)
            if (hand && fill) || native.iter().any(Option::is_none) || explain || !prog.wit {
                let held_sets = kept_sets.lock().unwrap();
                let shards = Shard::of(&held_sets);
                whynot::fill(s, &prog, &shards, &staged_in);
            }
            let held_sets = kept_sets.lock().unwrap();
            let shards = Shard::of(&held_sets);
            whynot::unknowns(s, &prog, &shards, &unk_rows.lock().unwrap());
            whynot::vias(s, &prog, &shards);
            whynot::marks(s, &prog);
        }
    }
    aside.back(&mut base0).unwrap_or_else(|e| quit(70, format!("the facts given cannot be read back: {e}")));
    // (the delta follows what holds: a world with an unknown, whose reasons change too, is evaluated again without the fact)
    let known = unk_rows.lock().unwrap().iter().all(|x| x.1.is_empty()) && prog.hole.is_none_or(|h| results[prog.rels[h].fin.unwrap_or(h)].0 == 0);
    if hand && !excises.is_empty() && staged.is_none() && ticks == 0 && !cut && known && below.is_empty() {
        let sets = kept_sets.lock().unwrap();
        let told: Vec<Excised> = excises.iter().map(|l| (l.clone(), excised(&prog, &sets, &files, &base0, l))).collect();
        *HANDED_EXCISE.lock().unwrap() = told;
    }
    spill::report();
    if let Some(&h) = prog.rel_ix.get(&("hole[$kernel]".to_string(), 2)) {
        let d = val::dict();
        let rule = d.atom("$rule");
        let mut holed: Vec<(String, String)> = results[prog.rels[h].fin.unwrap_or(h)].2.chunks(2).filter(|r| d.name_of(r[0]) == Some(rule)).filter_map(|r| {
            let Some(val::Entry::Func(_, args)) = d.get(r[0]) else { return None };
            let mut id = String::new();
            d.show(*args.first()?, &mut id);
            Some((id, d.text(r[1])?))
        }).collect();
        holed.sort_unstable();
        holed.dedup();
        // (where a carry begins: a rule that left out what it read as unknown is one it went through)
        if holed.iter().any(|x| crate::shrug::reason_of(&x.1) != Some("inherited")) {
            holed.retain(|x| crate::shrug::reason_of(&x.1) != Some("inherited"));
        }
        if cut_by_wall(&prog) {
            let mut holes: Vec<String> = holed.iter().map(|x| x.1.clone()).collect();
            holes.sort_unstable();
            holes.dedup();
            *RULE_HOLES.lock().unwrap() = holes;
        }
        *RULE_HOLED.lock().unwrap() = holed;
    }
    // (a world of ticks is handed back as its last tick left it)
    if hand && ticks == 0 {
        // a world the wall cut is answered as a partial one
        if let Some(s) = session.as_mut() {
            s.eval.store.partial_eval |= cut_by_wall(&prog);
            if eval::MEM_WALL.load(std::sync::atomic::Ordering::Relaxed) {
                s.eval.memory_walled();
            }
            // evaluated: its questions are answered from what mesh derived, never by evaluating it again
            s.eval.store.dirty = false;
            // a view's question solved over the rows by the session
            let views = s.eval.view_names();
            let asked: Vec<String> = questions.iter().filter(|q| views.contains(q.split(['(', '[']).next().unwrap_or("").trim())).cloned().collect();
            if !asked.is_empty() && s.eval.held.is_none() {
                let tags = why::TAGS.lock().unwrap().clone();
                s.eval.held = Some(Arc::new(held::Held { prog: Arc::clone(&prog), sets: Arc::clone(&kept_sets), unk: unk_rows.lock().unwrap().clone(), rows: None, aged, tags, staged: staged_said.clone(), past: why::PAST.get(), at: eval::TICK.load(std::sync::atomic::Ordering::Relaxed), warm: None, moved: None, index: Default::default() }));
                let told: Vec<Told> = asked.into_iter().filter_map(|q| s.ask(&q).ok().map(|a| (q, a, Vec::new()))).collect();
                s.eval.held = None;
                HANDED_ASK.lock().unwrap().extend(told);
            }
            s.eval.steps = fired;
            // and whatever the session evaluates after holds the same walls
            if prog.budget > 0 {
                s.eval.budget = prog.budget as i64;
            }
        }
        if keys {
            let mut all = Keys::default();
            for (i, r) in prog.rels.iter().enumerate() {
                if r.name.starts_with("$lat") || r.name.contains("$wfs[") || r.name.contains('@') || r.name.starts_with('$') {
                    continue;
                }
                let (n, _, rows) = &results[r.fin.unwrap_or(i)];
                let held = all.0.entry(r.name.clone()).or_default();
                if r.arity == 0 {
                    held.extend((*n > 0).then(Vec::new));
                } else {
                    held.extend(rows.chunks(r.arity).map(<[u64]>::to_vec));
                }
            }
            *HANDED_KEYS.lock().unwrap() = Some(all);
        }
        if prog.wit && !whys.is_empty() {
            let sets = kept_sets.lock().unwrap();
            let at = WHY_AT.lock().unwrap().take().unwrap_or_else(|| why::At::of(&sets));
            let shards = Shard::of(&sets);
            let whole = !cut && ticks == 0 && !left.contains(&true) && unk_rows.lock().unwrap().is_empty();
            let whys_whole = session.as_mut().filter(|_| whole).and_then(|s| tell_whys(s, &prog, &shards, &at, &whys).ok());
            // (one answered on demand that the rows do not tell is the session's to tell)
            let told = whys_whole.unwrap_or_else(|| {
                let one = |(f, all): &(String, bool)| ((f.clone(), *all), why::Why::with(&prog, &shards, at.clone(), session.as_mut()).ask(f, *all));
                let told: Vec<ToldWhy> = whys.iter().map(one).collect();
                told.into_iter().filter(|x| x.1.1 || !session.as_mut().is_some_and(|s| s.on_demand(&x.0.0))).collect()
            });
            *HANDED_WHY.lock().unwrap() = told;
        }
        *HANDED_WHYNOT.lock().unwrap() = whynots.iter().cloned().zip(native.iter().cloned()).collect();
        if hand_state {
            let rels: Vec<(&str, usize, usize, &[u64])> = prog.rels.iter().enumerate().map(|(i, r)| {
                let (n, _, rows) = &results[r.fin.unwrap_or(i)];
                (r.name.as_str(), r.arity, *n, &rows[..])
            }).collect();
            *HANDED_STATE.lock().unwrap() = Some(state_text(&rels));
        }
        if let (Some(min_rows), Some(s)) = (propose, session.as_mut()) {
            let census = census(&prog, &kept_sets.lock().unwrap(), &base0, &mut s.eval.h);
            *HANDED_PROPOSE.lock().unwrap() = Some(crate::structures::propose(&census, &s.eval.h, &crate::structures::Options { min_rows }).render(min_rows));
        }
        // (what the world is kept as is made once its questions are answered: over claude-mem with its tests it took 33 s)
        let deferred = VERB.load(std::sync::atomic::Ordering::Relaxed) && INNER.load(std::sync::atomic::Ordering::Relaxed) == 0 && !HOLD.load(std::sync::atomic::Ordering::Relaxed) && !cut && excises.is_empty();
        let bytes = results.iter().map(|r| r.2.len() as u64 * 8).sum::<u64>() + kept_sets.lock().unwrap().iter().flatten().map(|s| s.wit_bytes() as u64).sum::<u64>() + val::dict().least_words() * 8;
        drop(results);
        // (what the engine says of an evaluation whole, an unknown, a cell read as a fact, a scan's answer, a change would
        // have to say again)
        let own = session.as_ref().filter(|_| WARM.load(std::sync::atomic::Ordering::Relaxed) && keep_state).filter(|_| {
            let why = [
                (!known, "it holds an unknown"),
                (cut, "a wall cut it"),
                (!prog.wit, "it keeps no derivations"),
                (reads_cells && !(warm::cells_apart(&prog) && rounds.as_ref().is_some_and(|by| warm::cells_given(&prog, &kept_sets.lock().unwrap(), by, &gave))), "a cell of its aggregates its rules read as a fact is not told of what it holds"),
                (rules_read_shrug, "its rules read what is not known"),
                (asks_out, "it asks the outside"),
                (ticks > 0 || staged.is_some(), "it has ticks"),
                (wfs.is_some(), "it negates in a cycle"),
                (!prog.held_holes.is_empty() || !prog.moot.is_empty() || !prog.ring_faults.is_empty(), "it was evaluated again with its unknowns told"),
                (gave.iter().any(|f| !(f.2.is_empty() || reads_cells && warm::is_cell(&f.0))), "what it was given is not all it read"),
                (prog.rels.iter().any(|r| r.name.contains("[profile]")), "it reads its own profile"),
            ];
            let why = why.into_iter().find(|w| w.0).map(|w| w.1).or_else(|| resume::refused(&prog));
            if let Some(why) = why.filter(|_| eval::trace()) {
                eprintln!("a change to it is not its own to take: {why}");
            }
            why.is_none()
        });
        let warm = own.map(|s| warm::Warm::new(std::mem::take(&mut base0), std::mem::take(&mut *kept_founded.lock().unwrap()), world::books_of(&s.eval), rounds.clone()));
        if warm.is_none() && spares {
            let mut rest = gathered.lock().unwrap();
            rest.iter_mut().zip(&spared).filter(|x| *x.1).for_each(|(e, _)| *e = Default::default());
            let left: Vec<(usize, usize)> = still_in.lock().unwrap().iter().copied().filter(|x| spared[x.1]).collect();
            lend_rows(&prog, &mut kept_sets.lock().unwrap(), &left, |_| true, &mut rest);
        }
        let keep_state = keep_state && warm.is_none();
        let keep = {
            let (prog, results, kept_sets, unk_rows, order) = (Arc::clone(&prog), Arc::clone(&gathered), Arc::clone(&kept_sets), Arc::clone(&unk_rows), Arc::clone(&order));
            let unheld = session.as_ref().is_none_or(|s| s.eval.held.is_none());
            let left = left.clone();
            move || {
                let mut results = results.lock().unwrap();
                let wall = val::dict().atom(wall_name(&prog));
                let holes: Vec<u64> = prog.hole.map(|h| results[h].2.to_vec()).unwrap_or_default();
                let faults: Vec<u64> = holes.chunks_exact(2).filter(|x| !prog.holes_given.contains(&[x[0], x[1]]) && (!cut || x[1] != wall)).map(|x| x[0]).collect();
                // (a rule's hole is said again by its relation, evaluated again; that of a lattice's or a count's cell is found by
                // evaluating the world anew with the cell held)
                let of_cells = faults.iter().any(|&at| !matches!(val::dict().get(at), Some(val::Entry::Func(f, _)) if val::dict().text(f).as_deref() == Some("$rule")));
                // a world a wall of the machine stopped keeps the layers it had whole, for a run of it with more
                let whole = if cut { whole } else { u64::MAX };
                let is_whole = |r: usize| (prog.rels[r].stratum as u64) < whole;
                let partly = cut && keep_state && !prog.sigs.is_empty() && prog.budget == 0 && prog.rules.iter().any(|r| is_whole(r.head.rel));
                // (a world raised as it was kept is not kept again: its rows make no image, and what it holds is left to the
                // process's end rather than freed piece by piece; files changed that change no fact are another record to keep)
                let holds = HOLD.load(std::sync::atomic::Ordering::Relaxed);
                let raised = raise && still && !holds;
                if raised {
                    std::mem::forget(Arc::clone(&kept_sets));
                    std::mem::forget(std::mem::take(&mut *results));
                }
                if partly {
                    let sets = kept_sets.lock().unwrap();
                    for (r, e) in results.iter_mut().enumerate() {
                        if !is_whole(r) {
                            (e.0, e.2) = (0, Default::default());
                        } else if e.2.is_empty() && prog.rels[r].arity > 0 {
                            let of = || sets.iter().filter_map(|sh| sh.get(r));
                            e.2 = spill::copy(of().map(|s| s.n * s.w * 8).sum(), || of().flat_map(|s| s.held().flatten().copied()).collect::<Vec<u64>>()).into();
                        }
                    }
                }
                let said = by_file.as_ref().filter(|_| keep_state && !cut).map(|s| {
                    s.words(&base0, |n, a| prog.rel_ix.contains_key(&(n.to_string(), a)) && !gave.iter().any(|f| f.0 == n && f.1 == a))
                });
                if keep_state {
                    *HANDED_RESUME.lock().unwrap() = match (cut, resume::refused(&prog)) {
                        (true, _) if !partly => Err("a wall cut it"),
                        _ if !partly && delta::holds_deep(&prog) => Err(delta::why_deep(&prog)),
                        (_, Some(why)) => Err(why),
                        _ if raised && sealed => Err("nothing of it changed"),
                        (true, _) if sealed => Err("a wall cut it"),
                        _ => {
                            base0.retain(|(n, a, _)| !gave.iter().any(|f| f.0 == *n && f.1 == *a));
                            base0.extend(gave);
                            let unk: Vec<(usize, Vec<u64>)> = unk_rows.lock().unwrap().iter().filter(|x| x.0 & (1 << 40 | 1 << 41) != 0).map(|x| (x.0 & !(1 << 40 | 1 << 41), x.1.clone())).collect();
                            base0.extend(resume::unknown_facts(&prog, &unk));
                            let held = kept_founded.lock().unwrap();
                            if sealed {
                                // (rows left in the kept world's file lie as its workers held them, not as this run's do)
                                let rows = |r: usize| if left.get(r) == Some(&true) || prog.rels[r].arity == 0 || prog.rels[r].fin.is_some_and(|f| f != r) { usize::MAX } else { results[r].2.len() / prog.rels[r].arity };
                                Ok(resume::Given::Words(resume::rows_state(&prog, &base0, &kept_sets.lock().unwrap(), &order.lock().unwrap(), &rows)))
                            } else if holds || raised {
                                let sets = kept_sets.lock().unwrap();
                                let bytes = sets.iter().flatten().map(|s| s.bytes().0).sum();
                                spill::copy(bytes, || resume::encode(&prog, &base0, &sets, &held)).map(resume::Given::Words).ok_or("neither the memory nor the disk has room for its derivations")
                            } else {
                                Ok(resume::give(&prog, std::mem::take(&mut base0), std::mem::take(&mut *kept_sets.lock().unwrap()), &held))
                            }
                        }
                    }
                    .into();
                }
                // the questions are answered, and what is kept is what was gathered: the sets go before a third copy is made
                // (whole vscode: three of 10 GB, where the disk had room for two and the third lay in the heap)
                if !raised && !HOLD.load(std::sync::atomic::Ordering::Relaxed) && unheld {
                    kept_sets.lock().unwrap().clear();
                }
                ((!cut || partly) && !raised).then(|| {
                    // (of a world a wall stopped only what is whole is taken by the next run: the rest, the rows that ran away
                    // among them, is not written)
                    if cut {
                        results.iter_mut().enumerate().filter(|(r, _)| !is_whole(*r) && !prog.rels[*r].name.contains('$')).for_each(|(_, x)| *x = Default::default());
                    }
                    let bytes = results.iter().map(|r| r.2.len() * 8).sum();
                    let mut img = spill::copy(bytes, || image::Image::of(&prog, std::mem::take(&mut *results)));
                    let lost = cut && !faults.is_empty() || of_cells;
                    if eval::trace() && lost {
                        eprintln!("no layer of it is told whole: {} holes", holes.len() / 2);
                    }
                    img.told(|r| r < prog.rels.len() && is_whole(r) && !lost);
                    img.unknown(|r| if r < prog.rels.len() { layers::unknown(&prog, r, prog.unk_sum[r].load(std::sync::atomic::Ordering::Relaxed)) } else { 0 });
                    (img.cut, img.aged, img.apart) = (cut, aged, reads_cells && !sealed && warm::cells_apart(&prog));
                    img.stated(said.unwrap_or_default());
                    img
                })
            }
        };
        if deferred {
            *KEEP_DUE.lock().unwrap() = Some((bytes, Box::new(keep)));
            *HANDED.lock().unwrap() = session.take();
            return;
        }
        let img = if warm.is_some() && spares { None } else { keep() };
        if HOLD.load(std::sync::atomic::Ordering::Relaxed) {
            let unk = unk_rows.lock().unwrap().clone();
            let moved = stood.filter(|_| warm.is_some()).map(|was| warm::moved_on(&prog, &was, &kept_sets.lock().unwrap()));
            *HELD.lock().unwrap() = Some(held::Held { prog: Arc::clone(&prog), sets: Arc::clone(&kept_sets), unk, rows: img, aged, tags: why::TAGS.lock().unwrap().clone(), staged: staged_said.clone(), past: why::PAST.get(), at: eval::TICK.load(std::sync::atomic::Ordering::Relaxed), warm, moved, index: Default::default() });
        } else {
            *HANDED_ROWS.lock().unwrap() = img;
        }

        *HANDED.lock().unwrap() = session.take();
        return;
    }
    if cut_by_wall(&prog) {
        if eval::MEM_WALL.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!("the world stopped at the memory wall, its answers partial and not kept: {}", crate::engine::memory_said());
        } else if eval::NEST_WALL.load(std::sync::atomic::Ordering::Relaxed) {
            eprintln!("the world stopped at the nesting wall, its answers partial: {}", eval::nest_said());
        } else {
            eprintln!("wall: {} ({} facts)", prog.wall, prog.budget);
        }
        // `rofl load` prints the state the wall cut, and the hole that says so
        if state {
            // where the world has no hole book, the lines alone; else the rows are among the state's rows
            if prog.hole.is_none() {
                println!("hole[$kernel]($adhoc,{})", wall_name(&prog));
                for l in prog.open_lattices() {
                    println!("hole[$kernel]($lattice({l}),{})", wall_name(&prog));
                }
            }
        } else {
            code = 3;
        }
    }
    if !hand && !whys.is_empty() {
        let sets = kept_sets.lock().unwrap();
        if !prog.wit {
            quit(4, "refused: the world seals its provenance away, so no derivation is kept to tell".into());
        }
        let at = WHY_AT.lock().unwrap().take().unwrap_or_else(|| why::At::of(&sets));
        for (f, all) in &whys {
            let shards = Shard::of(&sets);
            let (text, holds) = why::Why::with(&prog, &shards, at.clone(), session.as_mut()).ask(f, *all);
            print!("{text}");
            if !holds {
                code = 4;
            }
        }
    }
    if !hand && !whynots.is_empty() {
        if session.is_none() {
            quit(4, "refused: a whynot needs --world".into());
        }
        for (i, (f, _all)) in whynots.iter().enumerate() {
            let (text, holds) = native[i].take().unwrap_or_else(|| (format!("{f}: a whynot mesh's rows cannot tell\n\n"), false));
            print!("{text}");
            if holds {
                code = 4;
            }
        }
    }
    if ticks > 0 {
        // the next tick: the timeless facts and what this one staged
        let d = val::dict();
        let mut out = String::new();
        for (i, r) in prog.rels.iter().enumerate() {
            let Some(name) = r.name.split_once("@next[").filter(|_| prog.derived_next != Some(i)).map(|(n, b)| format!("{n}[{b}")) else { continue };
            if r.arity == 0 {
                if results[i].0 > 0 {
                    out.push_str(&format!("{name}().\n"));
                }
                continue;
            }
            // a counting tag's derivations carried go as they are, under names the reader can parse
            let name = match name.split_once("@count[") {
                Some((n, b)) => format!("{n}{STAGED_COUNT}[{b}"),
                None => name,
            };
            for row in results[i].2.chunks(r.arity.max(1)) {
                let mut t = name.clone();
                if r.arity > 0 {
                    t.push('(');
                    for (j, v) in row.iter().enumerate() {
                        if j > 0 {
                            t.push_str(", ");
                        }
                        d.show(*v, &mut t);
                    }
                    t.push(')');
                }
                let t = t.replace("$firing(", STAGED_FIRING);
                out.push_str(&t);
                out.push_str(".\n");
            }
        }
        let f = crate::tmp::at(&format!("mesh-staged-{ticks}.rofl"));
        put(&f, out);
        let mut args: Vec<String> = Vec::new();
        let mut it = argv();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--ticks" | "--staged" | "--staged-counts" | "--tick-at" | "--carried" | "--holed" => {
                    it.next();
                }
                _ => args.push(a),
            }
        }
        // what a hole left unknown of the next tick's facts: a hole there, named by the tick it is of
        let at = eval::TICK.load(std::sync::atomic::Ordering::Relaxed);
        let mut holes: Vec<u64> = Vec::new();
        // a label is a name in this tick's firings: past it, the value is plainly not known
        let plain_row = |row: &[u64]| -> Vec<u64> { row.iter().map(|&v| if label::wild(v) { eval::unk() } else { v }).collect() };
        let mut certain: crate::mesh::HashMap<usize, crate::mesh::HashSet<&[u64]>> = Default::default();
        for (rel, row) in next_holes.lock().unwrap().iter() {
            let row = &plain_row(row);
            // (what another firing stages for certain is no hole)
            if certain.entry(*rel).or_insert_with(|| results[*rel].2.chunks(prog.rels[*rel].arity.max(1)).collect()).contains(&row[..]) {
                continue;
            }
            let Some((name, book)) = prog.rels[*rel].name.split_once("@next[").map(|(n, b)| (n.to_string(), b.trim_end_matches(']').to_string())) else { continue };
            // a lattice's staged value is its cell's: the key
            let plain = format!("{name}[{book}]");
            let cell = prog.rels.iter().any(|r| r.name == plain && r.lat.is_some());
            let row = if cell { &row[..row.len().saturating_sub(1)] } else { &row[..] };
            let list = d.list(row);
            let t = d.func(d.atom("$next"), &[d.atom(&name), d.atom(&book), val::int(at + 1), list]);
            holes.extend([t, d.atom("fault_left_out")]);
        }
        // and the holes of this tick stay in the ticks after it
        let past: Vec<u64> = prog.hole.map(|h| results[h].2.to_vec()).unwrap_or_default();
        let mut seen = crate::mesh::HashSet::default();
        let holes: Vec<u64> = holes.chunks(2).filter(|x| seen.insert(x[0])).flatten().copied().collect();
        // a why asked of a staged fact in the next tick is said as this tick derived it
        let mut whys_past: Vec<u64> = Vec::new();
        if explain || !whys.is_empty() || (hand && prog.wit && HOLD.load(std::sync::atomic::Ordering::Relaxed)) {
            let sets = kept_sets.lock().unwrap();
            let shards = Shard::of(&sets);
            let places = why::At::of_shards(&shards);
            let mut first = why::First::of(&prog);
            for (i, r) in prog.rels.iter().enumerate().filter(|(i, r)| r.name.contains("@next[") && prog.derived_next != Some(*i)) {
                let none: &[u64] = &[];
                let rows: Vec<&[u64]> = if r.arity > 0 { results[i].2.chunks(r.arity).collect() } else { (results[i].0 > 0).then_some(none).into_iter().collect() };
                for row in rows {
                    let t = why::text(&prog, i, row);
                    for all in [false, true] {
                        let (txt, _) = why::Why::with(&prog, &shards, places.clone(), session.as_mut()).past(&mut first).ask(&t, all);
                        if let Some((k, by, c, more)) = why::carried(&txt, at) {
                            whys_past.extend([d.str(&why::past_rules(&k)), d.str(&by)]);
                            whys_past.extend([d.str(&why::past_key(&k, all)), d.str(&c)]);
                            if !more.is_empty() {
                                whys_past.extend([d.str(&why::past_more(&k)), d.str(&more)]);
                            }
                        }
                    }
                }
            }
        }
        // the cells of this tick's aggregates stay, named by their tick
        let cf = crate::tmp::at(&format!("mesh-carried-{ticks}"));
        // what derived the facts of the ticks so far, and what staged those of the next
        let fired: Vec<u64> = [prog.derived_by, prog.derived_next].into_iter().flatten().flat_map(|i| results[i].2.iter().copied()).collect();
        // and the facts themselves, unknown in the next tick
        let mut unknown: std::collections::BTreeMap<(String, usize), Vec<u64>> = Default::default();
        for (rel, row) in next_holes.lock().unwrap().iter() {
            if let Some((n, b)) = prog.rels[*rel].name.split_once("@next[") {
                unknown.entry((format!("??{n}[{b}"), row.len())).or_default().extend_from_slice(&plain_row(row));
            }
        }
        wfs::write(
            cf.to_str().unwrap(),
            [("hole[$kernel]", 2, holes.len() / 2, &holes), ("$why", 2, whys_past.len() / 2, &whys_past), ("$past_holes", 2, past.len() / 2, &past)]
                .into_iter()
                .chain((!fired.is_empty()).then_some(("derived_by[$kernel]", 3, fired.len() / 3, &fired)))
                .chain(next_cells.iter().filter(|_| brk!("carried_cells_unreflected" => false; true)).map(|(n, a, rows)| (n.as_str(), *a, rows.len() / a, rows)))
                .chain(unknown.iter().filter(|_| brk!("carry_drops_hole" => false; true)).map(|((n, a), rows)| (n.as_str(), *a, rows.len() / (*a).max(1), rows))),
        );
        let next = ["--ticks".to_string(), (ticks - 1).to_string(), "--staged".into(), f.to_string_lossy().into_owned(), "--tick-at".into(), (at + 1).to_string(), "--carried".into(), cf.to_string_lossy().into_owned()];
        if hand {
            // (in this process: the last tick's world is the one handed back)
            args.extend(next);
            main(args);
            // (a held world's last tick is where a session goes on from)
            if HOLD.load(std::sync::atomic::Ordering::Relaxed) && ticks == 1 {
                if let (Ok(staged), Ok(carried)) = (std::fs::read(&f), std::fs::read(&cf)) {
                    *HANDED_TICK.lock().unwrap() = Some(Staged { staged, carried, at: at as u32 + 1 });
                }
            }
            let _ = std::fs::remove_file(&cf);
            let _ = std::fs::remove_file(&f);
            return;
        }
        let st = me("ticks")
            .args(&args)
            .arg("--ticks")
            .arg((ticks - 1).to_string())
            .arg("--staged")
            .arg(&f)
            .arg("--tick-at")
            .arg((at + 1).to_string())
            .arg("--carried")
            .arg(&cf)
            .status();
        let _ = std::fs::remove_file(&cf);
        if std::env::var("MESH_KEEP").is_err() { let _ = std::fs::remove_file(&f); }
        exit_as(st);
    }
    if explain {
        let d = val::dict();
        let mut out = String::new();
        let sets = kept_sets.lock().unwrap();
        let shards = Shard::of(&sets);
        {
            for r in requests.chunks(2) {
                let (kind, mut q) = (d.text(r[0]).unwrap_or_default(), String::new());
                d.show(r[1], &mut q);
                let (text, ok) = match kind.as_str() {
                    // a fact that does not hold, or is a shrug, is answered all the same
                    "why" | "why_all" => (why::Why::new(&prog, &shards, session.as_mut()).reflected().ask(&q, kind == "why_all").0, true),
                    "whynot" => match session.as_mut() {
                        Some(s) => {
                            let b = crate::engine::EXPLAIN_WHYNOT_BOUNDS;
                            // walked over the rows, as a run's whynot is; the current engine's store where the walk cannot read it
                            let walked = s.eval.parse_lit(&q).ok().and_then(|lit| {
                                let shards = Shard::of(&sets);
                                let mut rows = wn::Rows::new(&mut s.eval, &prog, &shards, &unk_rows.lock().unwrap()).staged(&staged_said);
                                crate::wn::whynot(&mut rows, &lit, &b, Some(q.trim())).ok()
                            });
                            match walked {
                                Some((_, text)) => (format!("{text}\n\n"), true),
                                None => (format!("{q}: a whynot mesh's rows cannot tell\n\n"), true),
                            }
                        }
                        None => ("a whynot needs --world".to_string(), false),
                    },
                    _ => ("the kinds of explanation are why, why_all and whynot".to_string(), false),
                };
                let lines: Vec<(usize, &str)> = if ok { text.trim_end_matches('\n').lines().enumerate().map(|(i, l)| (i + 1, l)).collect() } else { vec![(0, text.trim_end())] };
                for (i, l) in lines {
                    let l: String = l.bytes().map(|b| format!("{b:02x}")).collect();
                    out.push_str(&format!("{}\t{}\t{i}\t{l}\n", r[0], r[1]));
                }
            }
        }
        // the world again, with the answers as facts its rules read
        let f = crate::tmp::at("mesh-explained");
        put(&f, out);
        let mut args: Vec<String> = argv().filter(|a| a != "--explain").collect();
        for r in requests.chunks(2) {
            let mut q = String::new();
            d.show(r[1], &mut q);
            args.extend(["--asked".to_string(), q.split('(').next().unwrap_or("").trim().to_string()]);
        }
        if hand {
            args.extend(["--explained".to_string(), f.to_string_lossy().into_owned()]);
            again(args, None);
            let _ = std::fs::remove_file(&f);
            return;
        }
        let st = me("explained").args(&args).arg("--explained").arg(&f).status();
        let _ = std::fs::remove_file(&f);
        exit_as(st);
    }
    if state {
        eprintln!("{cost}");
    }
    if state && code == 0 && world::REFUSED.load(std::sync::atomic::Ordering::Relaxed) {
        code = 2;
    }
    std::process::exit(code);
}

pub(crate) fn rss_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status").ok().and_then(|s| s.lines().find(|l| l.starts_with("RssAnon:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())).unwrap_or(0) >> 10
}

/// The relations only the kernel's own rules (boot.rofl) conclude: the space is the world's rows, not the kernel's.
static KERNEL_HEADS: Slot<crate::mesh::HashSet<String>> = Slot::new();

/// The heads of boot.rofl's rules that no rule of the world's own concludes.
fn kernel_heads(f: &str, rules: &[plan::RRule]) -> crate::mesh::HashSet<String> {
    let base = |r: &str| r.split('[').next().unwrap_or_default().to_string();
    let text = text_of_file(f);
    let mut boot = Vec::new();
    for chunk in crate::rofl_parse::pieces(&text, 1 << 18) {
        let mut h = crate::term::Heap::default();
        let mut piece = Piece::default();
        if let Ok(cs) = crate::rofl_parse::parse(&mut h, chunk) {
            let _ = plan::read(&h, &cs, &mut piece);
        }
        boot.extend(piece.rules);
    }
    let theirs: crate::mesh::HashSet<&str> = boot.iter().map(|r| r.text.as_str()).collect();
    let world: crate::mesh::HashSet<String> = rules.iter().filter(|r| !theirs.contains(r.text.as_str())).map(|r| base(&r.head.rel)).collect();
    boot.iter().map(|r| base(&r.head.rel)).filter(|h| !world.contains(h)).collect()
}

fn read_texts(files: &[String], workers: usize) -> (Vec<(String, usize, Vec<u64>)>, Vec<plan::RRule>) {
    let texts: Vec<String> = files.iter().map(text_of_file).collect();
    let mut chunks: Vec<&str> = Vec::new();
    for t in &texts {
        chunks.extend(crate::rofl_parse::pieces(t, 1 << 18));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let pieces: Vec<Mutex<Option<Piece>>> = chunks.iter().map(|_| Mutex::new(None)).collect();
    let threads = workers.max(crate::engine::cores()).min(chunks.len().max(1));
    let failed: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= chunks.len() {
                    break;
                }
                let mut h = crate::term::Heap::default();
                let mut piece = Piece::default();
                let r = crate::rofl_parse::parse(&mut h, chunks[i]).and_then(|cs| plan::read(&h, &cs, &mut piece));
                if let Err(e) = r {
                    *failed.lock().unwrap() = Some(e);
                }
                *pieces[i].lock().unwrap() = Some(piece);
            });
        }
    });
    if let Some(e) = failed.into_inner().unwrap() {
        quit(2, format!("refused: {e}"));
    }
    let pieces: Vec<Piece> = pieces.into_iter().map(|p| p.into_inner().unwrap().unwrap()).collect();
    let refused: Vec<&String> = pieces.iter().flat_map(|p| p.refused.iter()).collect();
    if !refused.is_empty() {
        for r in &refused {
            eprintln!("refused: {r}");
        }
        quit(2, format!("refused: {} clauses", refused.len()));
    }
    let mut facts: std::collections::BTreeMap<String, (usize, Vec<u64>)> = std::collections::BTreeMap::new();
    let mut rules = Vec::new();
    for p in pieces {
        for (n, (a, rows)) in p.facts {
            facts.entry(n).or_insert((a, Vec::new())).1.extend(rows);
        }
        rules.extend(p.rules);
    }
    (facts.into_iter().map(|(n, (a, r))| (n, a, r)).collect(), rules)
}

/// THE CONSEQUENCES OF A DOMINATED VALUE ARE WITHDRAWN: a fact that a value since dominated reached stands only by a
/// derivation that does not rest on one; what stands none is taken out of the answer, as the current engine leaves it.
fn withdraw(prog: &plan::Program, sets: &[Vec<store::Set>], results: &mut [store::Gathered], shown: &[bool]) -> Option<String> {
    use crate::mesh::{HashMap, HashSet};
    let mut at: HashMap<u64, (usize, usize, usize)> = HashMap::default();
    let mut users: HashMap<u64, Vec<u64>> = HashMap::default();
    for (w, sh) in sets.iter().enumerate() {
        for (r, set) in sh.iter().enumerate() {
            if set.w == 0 {
                continue;
            }
            for i in 0..set.n {
                let f = eval::fid(r, set.row(i));
                at.insert(f, (w, r, i));
                for wt in set.witnesses(i) {
                    for p in eval::prems(&wt) {
                        users.entry(p).or_default().push(f);
                    }
                }
            }
        }
    }
    let seeds: HashSet<u64> = prog.beaten.lock().unwrap().iter().map(|b| eval::fid(b.0, &b.1)).collect();
    prog.withdrawn.write().unwrap().extend(&seeds);
    let mut reach: HashSet<u64> = HashSet::default();
    let mut todo: Vec<u64> = seeds.iter().copied().collect();
    while let Some(f) = todo.pop() {
        for &u in users.get(&f).into_iter().flatten() {
            if !seeds.contains(&u) && reach.insert(u) {
                todo.push(u);
            }
        }
    }
    // the values that dominated each dominated one: what beat it, what beat that, and so on
    let mut by: HashMap<u64, Vec<u64>> = HashMap::default();
    for b in prog.beaten.lock().unwrap().iter() {
        by.entry(eval::fid(b.0, &b.1)).or_default().push(eval::fid(b.0, &b.2));
    }
    let ups: HashMap<u64, HashSet<u64>> = seeds
        .iter()
        .map(|&g| {
            let mut out = HashSet::default();
            let mut todo = vec![g];
            while let Some(x) = todo.pop() {
                for &y in by.get(&x).into_iter().flatten() {
                    if out.insert(y) {
                        todo.push(y);
                    }
                }
            }
            (g, out)
        })
        .collect();
    // a value of a front stands by any derivation, a dominated value it was reached through its history; any other
    // fact by one that rests on no dominated value
    let mut stands: HashSet<u64> = HashSet::default();
    loop {
        let before = stands.len();
        for &f in &reach {
            if stands.contains(&f) {
                continue;
            }
            let (w, r, i) = at[&f];
            let front = prog.doms.contains_key(&r);
            let wts: Vec<_> = sets[w][r].witnesses(i).into_iter().collect();
            // a firing on a dominated value its rule fired again on what dominates it: that value is its history
            let refired = |wt: &[u64]| {
                let ps = eval::prems(wt);
                wts.iter().any(|q| {
                    let qs = eval::prems(q);
                    q[0] & 0xffff_ffff == wt[0] & 0xffff_ffff && qs.len() == ps.len() && ps.iter().zip(&qs).all(|(p, q)| !seeds.contains(p) || ups.get(p).is_some_and(|u| u.contains(q)))
                })
            };
            if wts.iter().any(|wt| {
                let ps = eval::prems(wt);
                (front || ps.iter().all(|p| !seeds.contains(p)) || refired(wt)) && ps.iter().all(|p| !reach.contains(p) || stands.contains(p))
            }) {
                stands.insert(f);
            }
        }
        if stands.len() == before {
            break;
        }
    }
    let d = val::dict();
    let key = |r: usize, row: &[u64]| {
        let mut t = format!("{}(", prog.rels[r].name);
        for (k, v) in row.iter().enumerate() {
            if k > 0 {
                t.push(',');
            }
            d.show(*v, &mut t);
        }
        t.push(')');
        t
    };
    let mut fronts: Vec<u64> = reach.iter().copied().filter(|f| prog.doms.contains_key(&at[f].1)).collect();
    fronts.sort_by_key(|f| at[f]);
    if let Some(f) = fronts.iter().find(|f| !stands.contains(f)) {
        let (w, r, i) = at[f];
        return Some(format!("{} rests only on what a dominated value concluded: a consumer inside the recursion is not monotone in the dominance (docs/aggregates.md, \"Subsumption, as built\")", key(r, sets[w][r].row(i))));
    }
    // a value of a front concluded only from values since dominated: its rule is not monotone in the dominance
    let beaten = prog.beaten.lock().unwrap();
    for f in &fronts {
        let (w, r, i) = at[f];
        let wts: Vec<_> = sets[w][r].witnesses(i).into_iter().collect();
        if wts.iter().any(|wt| eval::prems(wt).iter().all(|p| !seeds.contains(p))) {
            continue;
        }
        let Some(wt) = wts.first() else { continue };
        let Some(g) = eval::prems(wt).into_iter().find(|p| seeds.contains(p)) else { continue };
        let Some(b) = beaten.iter().rev().find(|b| eval::fid(b.0, &b.1) == g) else { continue };
        let rule = prog.rules[(wt[0] & 0xffff_ffff) as usize].text.split_whitespace().next().unwrap_or("?").to_string();
        let x = key(r, sets[w][r].row(i));
        let rel = prog.rels[b.0].name.split('[').next().unwrap_or("").to_string();
        return Some(format!(
            "program rejected: rule {rule} is not monotone in the dominance of {rel}: it concluded {x} from {}, which {} dominates, and nothing its rules concluded from what dominates it is {x} or dominates it (docs/aggregates.md, \"Subsumption, as built\")",
            key(b.0, &b.1),
            key(b.0, &b.2)
        ));
    }
    drop(beaten);
    let falls = |f: &u64| {
        seeds.contains(f) || reach.contains(f) && !stands.contains(f) || at.get(f).is_some_and(|&(w, r, i)| sets[w][r].superseded(i))
    };
    let given = |wt: &[u64]| !eval::prems(wt).iter().any(falls);
    let mut from = prog.sub_given.lock().unwrap();
    from.extend(prog.late.lock().unwrap().iter().filter(|l| given(&l.2)).map(|l| (l.0, l.1.clone())));
    from.extend(seeds.iter().filter_map(|f| at.get(f)).filter(|&&(w, r, i)| sets[w][r].witnesses(i).into_iter().any(|wt| given(&wt))).map(|&(w, r, i)| (r, sets[w][r].row(i).to_vec())));
    drop(from);
    let mut gone = prog.withdrawn.write().unwrap();
    // the rows each relation prints, and those to take out of them, met once: a long chain withdrawn is no
    // search of the printed rows per fact
    let mut printed: HashMap<usize, HashSet<Vec<u64>>> = HashMap::default();
    let mut out: HashMap<usize, HashMap<Vec<u64>, usize>> = HashMap::default();
    for f in reach.into_iter().filter(|f| !stands.contains(f)) {
        let (w, r, i) = at[&f];
        let row = sets[w][r].row(i).to_vec();
        for rel in std::iter::once(r).chain(prog.rels[r].fin) {
            let a = prog.rels[rel].arity.max(1);
            let e = &mut results[rel];
            if rel != r && !printed.entry(rel).or_insert_with(|| e.2.chunks(a).map(<[u64]>::to_vec).collect()).contains(&row) && !sets.iter().any(|sh| sh[rel].contains(&row)) {
                continue;
            }
            e.0 = e.0.saturating_sub(1);
            e.1 = e.1.wrapping_sub(val::hash_row(7, &row));
            if shown[rel] {
                *out.entry(rel).or_default().entry(row.clone()).or_default() += 1;
            }
        }
        gone.insert(f);
    }
    for (rel, mut rows) in out {
        let a = prog.rels[rel].arity.max(1);
        let e = &mut results[rel];
        let kept: Vec<u64> = e.2.chunks(a).filter(|x| match rows.get_mut(*x) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        }).flatten().copied().collect();
        e.2 = kept.into();
    }
    None
}

/// The lattice cells of this tick the holes name: `hole[$kernel]($lattice(Rel, Book, Tick, Key), _)`.
/// A lattice's contribution that faulted over a value since improved on leaves no hole: its cell's hole and its
/// rule's go where no other fault stands for them. Those cells, and the faults that stand.
fn moot_faults(prog: &plan::Program, results: &mut [store::Gathered]) -> (Vec<(usize, Vec<u64>)>, Vec<plan::LatFault>) {
    let Some(h) = prog.hole else { return Default::default() };
    let faults = std::mem::take(&mut *prog.lat_faults.lock().unwrap());
    if faults.is_empty() {
        return Default::default();
    }
    // improved on: its cell holds another value
    let improved = |rel: usize, row: &[u64]| {
        let k = prog.rels[rel].own.unwrap_or(row.len().saturating_sub(1));
        results[prog.rels[rel].fin.unwrap_or(rel)].2.chunks(row.len().max(1)).any(|r| r[..k] == row[..k] && r != row)
    };
    // an overflow is of the value read; another fault would be the same over the better value
    let moot: Vec<bool> = faults.iter().map(|f| f.2 == "arith_overflow" && !prog.widen.contains_key(&f.4 .0) && f.3.iter().any(|(rel, row)| improved(*rel, row))).collect();
    let d = val::dict();
    let mut gone: Vec<[u64; 2]> = Vec::new();
    let mut cells = Vec::new();
    for (f, _) in faults.iter().zip(&moot).filter(|x| *x.1) {
        let why = d.atom(f.2);
        if !faults.iter().zip(&moot).any(|(g, m)| !m && g.0 == f.0) {
            gone.push([f.0, why]);
            cells.push(f.4.clone());
        }
        if !faults.iter().zip(&moot).any(|(g, m)| !m && g.1 == f.1) {
            gone.push([d.func(d.atom("$rule"), &[f.1]), why]);
        }
    }
    let stand = faults.iter().zip(&moot).filter(|x| !x.1).map(|x| x.0.clone()).collect();
    if gone.is_empty() {
        return (cells, stand);
    }
    keep_holes(&mut results[h], |r| !gone.iter().any(|g| g[..] == *r));
    cells.sort();
    cells.dedup();
    (cells, stand)
}

/// The rows of `hole` that `keep` takes, with their count and their hash.
fn keep_holes(e: &mut store::Gathered, keep: impl Fn(&[u64]) -> bool) {
    let rows: Vec<u64> = e.2.chunks(2).filter(|r| keep(r)).flatten().copied().collect();
    if rows.len() != e.2.len() {
        e.0 = rows.len() / 2;
        e.1 = rows.chunks(2).fold(0u64, |a, r| a.wrapping_add(val::hash_row(7, r)));
        e.2 = rows.into();
    }
}

/// A lattice cell's hole says one reason: a fault before its support withdrawn, that before its widening.
fn one_reason(prog: &plan::Program, results: &mut [store::Gathered]) {
    let Some(h) = prog.hole else { return };
    let d = val::dict();
    let rank = |r: u64| -> u8 {
        match d.text(r).as_deref() {
            Some("widening_forced") => 2,
            Some("support_withdrawn") => 1,
            _ => 0,
        }
    };
    let is_cell = |c: u64| matches!(d.get(c), Some(val::Entry::Func(f, a)) if a.len() == 4 && d.text(f).as_deref() == Some("$lattice"));
    let mut best: crate::mesh::HashMap<u64, u8> = Default::default();
    for r in results[h].2.chunks(2).filter(|r| is_cell(r[0])) {
        let b = best.entry(r[0]).or_insert(3);
        *b = (*b).min(rank(r[1]));
    }
    keep_holes(&mut results[h], |r| !is_cell(r[0]) || rank(r[1]) == best[&r[0]]);
}

fn lattice_holes(prog: &plan::Program, results: &[store::Gathered]) -> crate::mesh::HashSet<(usize, Vec<u64>)> {
    let Some(h) = prog.hole else { return Default::default() };
    let d = val::dict();
    // (a lattice a wall left open is a bound, not a hole to evaluate again with)
    let open = |row: &[u64], c: &(usize, Vec<u64>)| c.1.is_empty() && matches!(d.text(row[1]).as_deref(), Some("budget_exhausted" | "space_exhausted" | "memory_exhausted" | "nesting_exhausted"));
    results[h].2.chunks(2).filter_map(|row| eval::cell_of(prog, row[0]).filter(|c| !open(row, c))).collect()
}

/// The faults that stand though the value they were met over is held now, as rows of `hole`: those met round a lattice's own
/// recursion, unless what the recursion started from is a hole itself. `off` are the cells a value off their carrier holed.
fn ring_faults(prog: &plan::Program, cells: &crate::mesh::HashSet<(usize, Vec<u64>)>, stand: &[plan::LatFault], off: &[(usize, u64)], before: &[u64]) -> Vec<u64> {
    let held: std::collections::BTreeSet<usize> = cells.iter().map(|c| c.0).collect();
    let deps = if stand.is_empty() && off.is_empty() { Vec::new() } else { prog.deps() };
    let ring = |a: usize, b: usize| plan::reach(&deps, a, b) && plan::reach(&deps, b, a);
    let held_below = |l: usize| held.iter().any(|&c| plan::reach(&deps, l, c) && !ring(l, c));
    let faults: Vec<u64> = stand.iter().filter(|f| f.3.iter().any(|(rel, _)| ring(f.4 .0, *rel)) && !held_below(f.4 .0)).flat_map(|f| {
        let why = val::dict().atom(f.2);
        [f.0, why, val::dict().func(val::dict().atom("$rule"), &[f.1]), why]
    }).chain(off.iter().filter(|c| ring(c.0, c.0) && !held_below(c.0)).flat_map(|c| [c.1, val::dict().atom("agg_type_error")])).chain(before.iter().copied()).collect();
    let rows: std::collections::BTreeSet<&[u64]> = faults.chunks(2).collect();
    rows.into_iter().flatten().copied().collect()
}

/// What the change after `e` holds unknown, `e` done on every worker, said once by the first to ask: the cells `e` left holes
/// with those it held, evaluated again so; where it left none more, the next change of the facts holds none, and those held
/// are derived again. True where `e` is to be followed by such a change of no fact.
fn holds_next(prog: &plan::Program, e: u64, rounds: u32) -> bool {
    let mut at = prog.hold.lock().unwrap();
    if at.at <= e {
        let held = if at.at == e && e > 0 { at.cells.clone() } else { prog.held_holes.clone() };
        let said = prog.cells_said.lock().unwrap();
        let mut cells = held.clone();
        cells.extend(said.iter().map(|c| (c.0, c.1.clone())));
        *at = Arc::new(if cells.len() == held.len() {
            plan::Hold { at: e + 1, back: held.into_iter().collect(), ..Default::default() }
        } else {
            let faults = prog.lat_faults.lock().unwrap();
            // (in a change what is known is settled before a fault is said: over the values it holds)
            // (the cells and members read as facts were told of the world with none held)
            if prog.rels.iter().any(|r| warm::is_cell(&r.name)) {
                declined("a cell read as a fact is left a hole");
            }
            if e == 0 && faults.iter().any(|f| f.2 == "arith_overflow" && !f.3.is_empty()) || rounds >= 4 || delta::holds_deep(prog) {
                declined(delta::why_deep(prog));
            }
            let off: Vec<(usize, u64)> = said.iter().filter(|c| c.2).map(|c| (c.0, eval::lattice_term(&prog.rels[c.0].name, &c.1))).collect();
            let faults = ring_faults(prog, &cells, &faults, &off, if at.at == e { &at.faults } else { &prog.ring_faults });
            plan::Hold { at: e + 1, come: cells.iter().filter(|c| !held.contains(*c)).cloned().collect(), cells, back: Vec::new(), faults }
        });
    }
    !at.cells.is_empty()
}

/// Whether the processes of the world reached each other: the communication gave this one its workers.
static CONNECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// How long a process of a world waits for the others: to be reached at the start, and for what they concluded at
/// the end, once all of them are done. ROFL_NODE_WAIT seconds, 60 by default.
fn node_wait() -> std::time::Duration {
    std::time::Duration::from_secs(std::env::var("ROFL_NODE_WAIT").ok().and_then(|v| v.parse().ok()).unwrap_or(60))
}

/// MESH_SHARE_HOMES: the rows this process concluded, by the home of their first value.
static SHARE_HOMES: Mutex<Vec<u64>> = Mutex::new(Vec::new());

/// The process this run is of a world on several, and every process's address: ROFL_NODE `i/n`, ROFL_STORE
/// `tcp://HOST:PORT,...`; or ROFL_STORE `lan` (`lan:HOST,...`), where the processes find each other in the local network (lan.rs),
/// ROFL_NODE `i/n/run` or `*/n/run` (numbered by their keys).
fn node(threads: usize) -> Option<(usize, Vec<String>)> {
    if INNER.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        return None;
    }
    let n = std::env::var("ROFL_NODE").ok().filter(|n| !n.is_empty())?;
    let bad = || -> ! { quit(2, format!("refused: ROFL_NODE={n}: say it as node/nodes/run, as 0/3/r1")) };
    let mut it = n.split('/');
    let i = it.next().unwrap_or_default();
    let k: usize = it.next().and_then(|k| k.parse().ok()).unwrap_or_else(|| bad());
    let store = std::env::var("ROFL_STORE").unwrap_or_default();
    if store == "lan" || store.starts_with("lan:") {
        let seeds: Vec<String> = store.strip_prefix("lan:").unwrap_or("").split(',').filter(|s| !s.is_empty()).map(str::to_string).collect();
        let me = if i == "*" { None } else { Some(i.parse::<usize>().ok().filter(|&i| i < k).unwrap_or_else(|| bad())) };
        #[cfg(feature = "net")]
        return match crate::lan::find(me, k, threads, it.next().filter(|r| !r.is_empty()).unwrap_or("rofl"), &seeds, node_wait()) {
            Ok(found) => Some(found),
            Err(e) => {
                quit(2, format!("refused: {e}"));
            }
        };
        #[cfg(not(feature = "net"))]
        {
            let _ = (me, seeds, threads);
            quit(2, "refused: ROFL_STORE=lan needs the engine built with its `net` feature".into());
        }
    }
    let i: usize = i.parse().unwrap_or_else(|_| bad());
    let addresses: Vec<String> = store.strip_prefix("tcp://").unwrap_or("").split(',').filter(|a| !a.is_empty()).map(str::to_string).collect();
    if addresses.len() != k || i >= k {
        quit(2, format!("refused: ROFL_NODE={n} asks {k} processes, and ROFL_STORE={store} names {}: they meet at tcp://HOST:PORT,..., an address each, or by themselves with ROFL_STORE=lan", addresses.len()));
    }
    for (j, a) in addresses.iter().enumerate() {
        // (the first process listens at the port after its own too)
        let most = if j == 0 { u16::MAX - 1 } else { u16::MAX };
        if !a.rsplit_once(':').is_some_and(|(h, p)| !h.is_empty() && p.parse::<u16>().is_ok_and(|p| (1..=most).contains(&p))) {
            quit(2, format!("refused: ROFL_STORE names {a}: an address is HOST:PORT, the port from 1 to {most}"));
        }
    }
    Some((i, addresses))
}

/// The address at which the first process, itself at `a`, takes what the others concluded.
fn next_port(a: &str) -> String {
    let (h, p) = a.rsplit_once(':').expect("an address `node` has read");
    format!("{h}:{}", p.parse::<u16>().expect("a port `node` has read") + 1)
}

const AFTER: &str = "the port after its own, where it takes what the others concluded";

/// Process `i` listens at `a`; where it cannot, the run is refused, saying `what` the address is.
fn listen(i: usize, a: &str, what: &str) -> std::net::TcpListener {
    std::net::TcpListener::bind(a).unwrap_or_else(|e| quit(3, format!("refused: process {i} cannot listen at {a}, {what}: {e}")))
}

/// Whether each row of `set` is a fact of its relation: none a change took out, none an answer open at a place (which a
/// relation not open that reads one holds too).
fn all_facts(set: &store::Set, open: bool) -> bool {
    set.dead_n == 0 && (open || !set.rows.words().any(|&v| v == eval::any()))
}

/// The facts of relation `r` one worker holds, put with those of the workers before it.
fn gather_rows(prog: &plan::Program, r: usize, set: &store::Set, gather: bool, e: &mut store::Gathered) {
    if set.told_by_name() {
        let (n, h) = set.census();
        (e.0, e.1) = (e.0 + n, e.1.wrapping_add(h));
        return;
    }
    let open = prog.rels[r].open;
    if all_facts(set, open) {
        e.0 += set.n;
        for rows in set.rows.parts() {
            e.1 = hashed(rows, set.w, e.1);
            if gather || open {
                e.2.vec().extend_from_slice(rows);
            }
        }
        return;
    }
    for row in set.held().filter(|row| open || !row.contains(&eval::any())) {
        e.0 += 1;
        e.1 = hashed(row, set.w, e.1);
        if gather || open {
            e.2.vec().extend_from_slice(row);
        }
    }
}

fn hashed(rows: &[u64], w: usize, sum: u64) -> u64 {
    rows.chunks(w).fold(sum, |h, row| h.wrapping_add(val::hash_row(7, row)))
}

/// The facts of the relations `left` (by worker) in the sets kept, gathered. Where every row is one, the rows of the
/// relation lie once: each set reads its share where they are.
fn lend_rows(prog: &plan::Program, sets: &mut [Vec<store::Set>], left: &[(usize, usize)], wanted: impl Fn(usize) -> bool, results: &mut [store::Gathered]) {
    let mut by: Vec<Vec<usize>> = vec![Vec::new(); results.len()];
    left.iter().for_each(|&(w, r)| by[r].push(w));
    for (r, (e, of)) in results.iter_mut().zip(by).enumerate() {
        let open = prog.rels[r].open;
        if !(wanted(r) || open) || !of.iter().all(|&w| all_facts(&sets[w][r], open)) {
            of.iter().for_each(|&w| gather_rows(prog, r, &sets[w][r], wanted(r), e));
            continue;
        }
        let ends: Vec<usize> = of.iter().scan(0, |at, &w| {
            *at += sets[w][r].rows.len();
            Some(*at)
        }).collect();
        let len = ends.last().copied().unwrap_or(0);
        if len == 0 {
            continue;
        }
        let mut all = spill::copy(len * 8, || Vec::with_capacity(len));
        for &w in &of {
            let rows = std::mem::take(&mut sets[w][r].rows);
            rows.parts().iter().for_each(|p| all.extend_from_slice(p));
        }
        (e.0, e.1) = (len / prog.rels[r].arity, hashed(&all, prog.rels[r].arity, 0));
        let all = Arc::new(all);
        for (k, &w) in of.iter().enumerate() {
            sets[w][r].rows = store::Words::Lent(Arc::clone(&all), if k == 0 { 0 } else { ends[k - 1] }..ends[k]).into();
        }
        e.2 = store::Words::Lent(all, 0..len);
    }
}

/// What each process concluded, given to the first: by relation the rows, their hash and those printed, and the
/// counts of the evaluation; whether any of them met an unknown. Every process but the first leaves once it gave them.
fn gather(i: usize, addresses: &[String], deal: u64, prog: &plan::Program, results: &Mutex<Vec<store::Gathered>>, stats: &Mutex<Vec<eval::Stats>>) -> bool {
    use std::io::{Read, Write};
    let unknown = prog.unk_rows.iter().any(|f| f.load(std::sync::atomic::Ordering::Relaxed)) as u64;
    if i > 0 {
        let mut out: Vec<u64> = vec![unknown, deal, 0];
        // the values of the rows it gives, and of their arguments: a term made here and sent nowhere is known only
        // here, and the first process prints it
        {
            let d = val::dict();
            let mut seen: crate::mesh::HashSet<u64> = Default::default();
            let mut todo: Vec<u64> = results.lock().unwrap().iter().flat_map(|e| e.2.iter().copied()).collect();
            while let Some(v) = todo.pop() {
                if val::as_int(v).is_some() || !seen.insert(v) {
                    continue;
                }
                if let Some(val::Entry::Func(name, args)) = d.get(v) {
                    todo.push(name);
                    todo.extend(args);
                }
                d.encode(v, &mut out);
            }
            out[2] = out.len() as u64 - 3;
        }
        for (n, h, rows) in results.lock().unwrap().iter() {
            out.extend([*n as u64, *h, rows.len() as u64]);
            out.extend_from_slice(rows);
        }
        for s in stats.lock().unwrap().iter() {
            out.extend([s.rounds, s.firings, s.derived, s.sent, s.probes, s.reads, s.seal_ns]);
        }
        let bytes: Vec<u8> = out.iter().flat_map(|x| x.to_le_bytes()).collect();
        let t0 = Instant::now();
        while t0.elapsed() < node_wait() {
            // (a port no one listens at yet may be the one this end is given: it is then connected to itself)
            let to_first = std::net::TcpStream::connect(next_port(&addresses[0])).ok().filter(|c| c.local_addr().ok() != c.peer_addr().ok());
            if let Some(mut c) = to_first {
                // the first process says it has read all before this one exits: an exit with the socket open may reset it (Windows)
                let mut ack = [0u8];
                let sent = c
                    .write_all(&(i as u64).to_le_bytes())
                    .and_then(|_| c.write_all(&(bytes.len() as u64).to_le_bytes()))
                    .and_then(|_| c.write_all(&bytes))
                    .and_then(|_| c.set_read_timeout(Some(node_wait())))
                    .and_then(|_| c.read_exact(&mut ack));
                if let Err(e) = sent {
                    quit(3, format!("refused: the first process did not take what this one concluded ({e})"));
                }
                quit(0, String::new());
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        quit(3, "refused: the first process was not reached to give it what this one concluded".into());
    }
    let l = listen(0, &next_port(&addresses[0]), AFTER);
    l.set_nonblocking(true).expect("the first process's port + 1");
    let mut unknown = unknown;
    let deadline = Instant::now() + node_wait();
    for got in 1..addresses.len() {
        let mut c = loop {
            match l.accept() {
                Ok((c, _)) => break c,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => std::thread::sleep(std::time::Duration::from_millis(20)),
                Err(e) => {
                    quit(3, format!("refused: {} of {} processes gave what they concluded ({e})", got - 1, addresses.len() - 1));
                }
            }
        };
        let mut head = [0u8; 16];
        let mut buf = Vec::new();
        let read = c
            .set_nonblocking(false)
            .and_then(|_| c.set_read_timeout(Some(node_wait())))
            .and_then(|_| c.read_exact(&mut head))
            .and_then(|_| {
                buf = head[..8].to_vec();
                buf.resize(8 + u64::from_le_bytes(head[8..].try_into().unwrap()) as usize, 0);
                c.read_exact(&mut buf[8..])
            })
            .and_then(|_| c.write_all(&[1]));
        if let Err(e) = read {
            quit(3, format!("refused: a process's results were cut short ({e})"));
        }
        let v: Vec<u64> = buf.chunks(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
        let mut k = 1;
        unknown |= v[k];
        // a process that dealt the homes otherwise read another world: its rows are not this one's
        if v[k + 1] != deal {
            quit(3, format!("refused: process {} dealt the homes otherwise than this one: it read another world", v[0]));
        }
        k += 2;
        let nd = v[k] as usize;
        val::dict().define(&v[k + 1..k + 1 + nd]);
        k += 1 + nd;
        let mut res = results.lock().unwrap();
        for (r, e) in res.iter_mut().enumerate() {
            let (n, h, len) = (v[k], v[k + 1], v[k + 2] as usize);
            k += 3;
            e.0 = if prog.rels[r].arity == 0 { e.0 | n as usize } else { e.0 + n as usize };
            e.1 = e.1.wrapping_add(h);
            e.2.vec().extend_from_slice(&v[k..k + len]);
            k += len;
        }
        let mut st = stats.lock().unwrap();
        while k + 7 <= v.len() {
            let mut s = eval::Stats::default();
            (s.rounds, s.firings, s.derived, s.sent, s.probes, s.reads, s.seal_ns) = (v[k], v[k + 1], v[k + 2], v[k + 3], v[k + 4], v[k + 5], v[k + 6]);
            st.push(s);
            k += 7;
        }
    }
    unknown != 0
}

#[cfg(unix)]
extern "C" {
    fn dup(fd: i32) -> i32;
    fn dup2(fd: i32, to: i32) -> i32;
}

