//! A WORLD LARGER THAN ITS MEMORY FINISHES BY SPILLING (bin/rofl/mesh/spill.rs). With the budget forced far below
//! what the world needs (`ROFL_MEMORY`), `rofl mesh` puts its columns on disk and answers whole: the rows of the
//! unbudgeted run, byte for byte, no `memory_exhausted`, and spill bytes said on stderr. The gate can say no: the
//! same world with the spill off (`ROFL_SPILL=0`, the engine as it was before the spill) stops at the memory wall,
//! and `spilled_whole` must reject that run. A full disk (`ROFL_SPILL_FILES=0`: no spill file may be made) ends the
//! world partial with a sentence naming the disk, never a kill. Spill files leave nothing in their directory. A
//! cluster of two processes, one of them budgeted, answers as one process.
//! Every interval the runs wait on is set to milliseconds (`ROFL_WATCH_MS=1`); each run is bounded by `LIMIT`.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);
const PRINT: [&str; 3] = ["reach[main]", "tag[main]", "pair[main]"];

/// A world whose closure makes some ten thousand rows per relation: columns well past the smallest a test spills.
fn world(dir: &Path) -> PathBuf {
    let mut seed: u64 = 777;
    let mut rnd = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed >> 33
    };
    let mut out = String::new();
    let n = 400u64;
    for i in 0..n {
        out += &format!("edge(n{i}, n{}).\n", (i + 1) % n);
        out += &format!("edge(n{i}, n{}).\n", rnd() % n);
        out += &format!("label(n{i}, \"l{}\").\n", rnd() % 13);
    }
    out += "reach(X, Y, 1) :- edge(X, Y).\n";
    out += "reach(X, Z, D1) :- reach(X, Y, D), D < 6, edge(Y, Z), D1 is D + 1.\n";
    out += "tag(X, t(X, Y, N, D)) :- reach(X, Y, D), label(Y, N).\n";
    out += "pair(X, Y) :- label(X, N), label(Y, N), reach(X, Y, _).\n";
    let p = dir.join("spill.rofl");
    std::fs::write(&p, out).unwrap();
    p
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rofl-mesh-spill-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

struct Run {
    rows: Vec<String>,
    err: String,
    ok: bool,
}

fn spawn(file: &Path, env: &[(&str, String)], node: Option<(usize, usize, &str)>) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
    c.env("ROFL_WATCH_MS", "1").env_remove("ROFL_MEMORY").env_remove("ROFL_SPILL");
    for (k, v) in env {
        c.env(k, v);
    }
    if let Some((i, n, store)) = node {
        c.env("ROFL_NODE", format!("{i}/{n}")).env("ROFL_STORE", store);
    }
    c.args(["mesh", "-w", "2", "--world"]);
    for r in PRINT {
        c.args(["--print", r]);
    }
    c.arg(file).stdout(Stdio::piped()).stderr(Stdio::piped());
    c.spawn().unwrap()
}

/// The processes run to their end (killed past `LIMIT`): the first one's printed rows, sorted, and every stderr.
fn wait(mut kids: Vec<Child>) -> Run {
    let readers: Vec<_> = kids
        .iter_mut()
        .map(|k| {
            let (mut o, mut e) = (k.stdout.take().unwrap(), k.stderr.take().unwrap());
            std::thread::spawn(move || {
                let (mut a, mut b) = (String::new(), String::new());
                let _ = o.read_to_string(&mut a);
                let _ = e.read_to_string(&mut b);
                (a, b)
            })
        })
        .collect();
    let t0 = Instant::now();
    let mut codes = vec![None; kids.len()];
    while codes.iter().any(Option::is_none) {
        for (i, k) in kids.iter_mut().enumerate() {
            if codes[i].is_none() {
                codes[i] = k.try_wait().unwrap();
            }
        }
        if t0.elapsed() > LIMIT {
            for k in kids.iter_mut() {
                let _ = k.kill();
                let _ = k.wait();
            }
            panic!("not done in {LIMIT:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let outs: Vec<(String, String)> = readers.into_iter().map(|r| r.join().unwrap()).collect();
    let mut rows: Vec<String> = outs[0].0.lines().filter(|l| PRINT.iter().any(|r| l.starts_with(&format!("{r}(")))).map(str::to_string).collect();
    rows.sort();
    let err = outs.iter().enumerate().map(|(i, o)| format!("[process {i}, {}]\n{}", codes[i].unwrap(), o.1)).collect::<Vec<_>>().join("\n");
    Run { rows, err, ok: codes.iter().all(|c| c.unwrap().success()) }
}

fn run(file: &Path, env: &[(&str, String)]) -> Run {
    wait(vec![spawn(file, env, None)])
}

/// The bytes the spill says it wrote (0 where it says nothing).
fn spilled(err: &str) -> u64 {
    err.lines().filter_map(|l| l.strip_prefix("spill: ")?.split_once('(')?.1.split(' ').next()?.parse::<u64>().ok()).sum()
}

/// The number the spill's line says right after `after`.
fn said(err: &str, after: &str) -> u64 {
    err.lines().filter_map(|l| l.strip_prefix("spill: ")?.split_once(after)?.1.split(' ').next()?.parse::<u64>().ok()).sum()
}

/// The bytes the spill says the workers moved from the heap.
fn moved_bytes(err: &str) -> u64 {
    err.lines().filter_map(|l| l.strip_prefix("spill: ")?.split_once(", ")?.1.split(' ').next()?.parse::<u64>().ok()).sum()
}

/// THE GATE: a budgeted run finished whole by spilling, or why not.
fn spilled_whole(base: &Run, r: &Run) -> Result<u64, String> {
    let tail = || r.err.lines().rev().take(6).collect::<Vec<_>>().join(" | ");
    if !r.ok {
        return Err(format!("the budgeted run failed: {}", tail()));
    }
    if r.err.contains("memory wall") || r.err.contains("memory_exhausted") {
        return Err(format!("the budgeted run stopped at the memory wall: {}", tail()));
    }
    let n = spilled(&r.err);
    if n == 0 {
        return Err(format!("no spill said: {}", tail()));
    }
    if r.rows != base.rows {
        return Err(format!("the budgeted run answers {} rows, the unbudgeted {}", r.rows.len(), base.rows.len()));
    }
    Ok(n)
}

fn budget(spill_dir: &Path) -> Vec<(&'static str, String)> {
    vec![("ROFL_MEMORY", "1M".into()), ("ROFL_SPILL_MIN", "4K".into()), ("ROFL_SPILL_RESERVE", "0".into()), ("ROFL_SPILL_DIR", spill_dir.display().to_string())]
}

#[test]
fn a_world_past_its_budget_spills_and_answers_whole() {
    let d = dir("one");
    let file = world(&d);
    let spill = d.join("spill");
    std::fs::create_dir_all(&spill).unwrap();
    let base = run(&file, &[]);
    assert!(base.ok, "the unbudgeted run failed: {}", base.err);
    for r in PRINT {
        assert!(base.rows.iter().filter(|l| l.starts_with(&format!("{r}("))).count() > 100, "{r} has few rows unbudgeted");
    }
    assert_eq!(spilled(&base.err), 0, "the unbudgeted run spilled: {}", base.err);

    let small = run(&file, &budget(&spill));
    let n = spilled_whole(&base, &small).unwrap_or_else(|e| panic!("{e}"));
    assert!(n >= 64 << 10, "the spill wrote only {n} bytes");
    // a budget met midway, the world's columns made before it moved by their workers: tried over a range, as where
    // the wall falls depends on the machine; every run answers whole, and some moved columns
    let mut moved = 0;
    for m in (4..=24).step_by(2) {
        let mut b = budget(&spill);
        b[0].1 = format!("{m}M");
        let r = run(&file, &b);
        if spilled(&r.err) > 0 {
            spilled_whole(&base, &r).unwrap_or_else(|e| panic!("budget {m}M: {e}"));
            moved += moved_bytes(&r.err);
        } else {
            assert!(r.ok && r.rows == base.rows, "budget {m}M, unspilled: {}", r.err);
        }
    }
    assert!(moved > 0, "no budget made a worker move a column it made before the wall");
    // the residual heap goes too: the dedup tables' places and the dictionary's values, read back from disk
    assert!(said(&small.err, "dedup tables: ") > 0, "no dedup table went to disk: {}", small.err);
    assert!(said(&small.err, "values in the heap, ") > 0, "no value of the dictionary went to disk: {}", small.err);
    assert_eq!(std::fs::read_dir(&spill).unwrap().count(), 0, "spill files left behind");

    // the gate says no: the spill off is the engine before it, stopped at the wall
    let mut off = budget(&spill);
    off.push(("ROFL_SPILL", "0".into()));
    let walled = run(&file, &off);
    assert!(spilled_whole(&base, &walled).is_err(), "the gate passed a run with the spill off: {}", walled.err);
    assert!(walled.err.contains("memory wall"), "the spill off did not stop at the wall: {}", walled.err);

    // the disk full: partial, said, no kill
    let mut full = budget(&spill);
    full.push(("ROFL_SPILL_FILES", "0".into()));
    let r = run(&file, &full);
    assert!(r.err.contains("is full too") && r.err.contains("memory wall"), "a full disk was not said: {}", r.err);
    assert!(!r.err.contains("signal"), "a full disk killed the process: {}", r.err);
    assert!(r.rows.len() < base.rows.len(), "a full disk at once still answered whole");
    // some files first, then the disk full: whatever was spilled is read back, the rest stops
    let mut later = budget(&spill);
    later.push(("ROFL_SPILL_FILES", "3".into()));
    let r = run(&file, &later);
    assert!(r.rows.len() <= base.rows.len() && r.rows.iter().all(|l| base.rows.binary_search(l).is_ok()), "a disk filled midway gave rows the world does not hold: {}", r.err);
    assert_eq!(std::fs::read_dir(&spill).unwrap().count(), 0, "spill files left behind");
    let _ = std::fs::remove_dir_all(&d);
}

/// Two free ports, `p` and `p + 1`, for each of `n` processes.
fn ports(n: usize) -> Vec<u16> {
    let mut out = Vec::new();
    let mut held = Vec::new();
    while out.len() < n {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let p = l.local_addr().unwrap().port();
        if p < u16::MAX && !out.iter().any(|&q: &u16| q.abs_diff(p) < 2) {
            if let Ok(l2) = std::net::TcpListener::bind(("127.0.0.1", p + 1)) {
                out.push(p);
                held.push(l2);
            }
        }
        held.push(l);
    }
    out
}

#[test]
fn a_cluster_spills_each_process_on_its_own() {
    let d = dir("two");
    let file = world(&d);
    let spill = d.join("spill");
    std::fs::create_dir_all(&spill).unwrap();
    let base = run(&file, &[]);
    assert!(base.ok, "the unbudgeted run failed: {}", base.err);
    // both budgeted, then only the first: a peer that does not spill reads one that does
    for both in [true, false] {
        let store = format!("tcp://{}", ports(2).iter().map(|p| format!("127.0.0.1:{p}")).collect::<Vec<_>>().join(","));
        let b = budget(&spill);
        let kids = (0..2).map(|i| spawn(&file, if i == 0 || both { &b[..] } else { &[] }, Some((i, 2, &store)))).collect();
        let r = wait(kids);
        let n = spilled_whole(&base, &r).unwrap_or_else(|e| panic!("two processes, both budgeted {both}: {e}"));
        let each = r.err.split("[process ").filter(|e| spilled(e) > 0).count();
        assert_eq!(each, if both { 2 } else { 1 }, "two processes, both budgeted {both}: {each} said a spill ({n} bytes): {}", r.err);
        assert_eq!(std::fs::read_dir(&spill).unwrap().count(), 0, "spill files left behind");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A process killed while it spills leaves no file: each is unlinked as it is made.
#[test]
fn a_killed_spill_leaves_no_file() {
    let d = dir("kill");
    let file = world(&d);
    let spill = d.join("spill");
    std::fs::create_dir_all(&spill).unwrap();
    for after in [30, 120] {
        let mut k = spawn(&file, &budget(&spill), None);
        std::thread::sleep(Duration::from_millis(after));
        let _ = k.kill();
        let _ = k.wait();
        assert_eq!(std::fs::read_dir(&spill).unwrap().count(), 0, "a kill after {after} ms left spill files");
    }
    let _ = std::fs::remove_dir_all(&d);
}
