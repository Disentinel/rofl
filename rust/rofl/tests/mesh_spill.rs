//! A WORLD LARGER THAN ITS MEMORY FINISHES BY SPILLING (mesh/spill.rs). With the budget forced far below
//! what the world needs (`ROFL_MEMORY`), `rofl mesh` puts its columns on disk and answers whole: the rows of the
//! unbudgeted run, byte for byte, no `memory_exhausted`, and spill bytes said on stderr. The gate can say no: the
//! same world with the spill off (`ROFL_SPILL=0`, the engine as it was before the spill) stops at the memory wall,
//! and `spilled_whole` must reject that run. A full disk (`ROFL_SPILL_FILES=0`: no spill file may be made) ends the
//! world partial with a sentence naming the disk, never a kill. Spill files leave nothing in their directory. A
//! cluster of two processes, one of them budgeted, answers as one process.
//! Every interval the runs wait on is set to milliseconds (`ROFL_WATCH_MS=1`); each run is bounded by `LIMIT`.
#[path = "common/ports.rs"]
mod ports;
use ports::ports;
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
    vec![("ROFL_MEMORY", "1M".into()), ("ROFL_SPILL_MIN", "4K".into()), ("ROFL_SPILL_RESERVE", "0".into()), ("TMPDIR", spill_dir.display().to_string())]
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
    let end = r.err.lines().find(|l| l.contains("the world stopped at the memory wall")).unwrap_or_default();
    assert!(end.contains("THE DISK RAN OUT, THEN THE MEMORY"), "the world's end blames the memory alone: {}", r.err);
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

/// The same world with its facts in the column form a scanner writes (rofl_parse::COLUMNS), its rules as text lines
/// beside them: what mesh reads itself, mapped, without the session holding it.
fn columns(text: &Path, dir: &Path) -> PathBuf {
    let src = std::fs::read_to_string(text).unwrap();
    let (mut terms, mut blocks): (Vec<String>, std::collections::BTreeMap<String, Vec<Vec<usize>>>) = (Vec::new(), Default::default());
    let mut rules = String::new();
    for l in src.lines() {
        let Some((rel, args)) = l.strip_suffix(").").and_then(|l| l.split_once('(')).filter(|_| !l.contains(":-")) else {
            rules += l;
            rules.push('\n');
            continue;
        };
        let row = args.split(", ").map(|a| {
            let t = a.strip_prefix('"').map_or(format!("a {a}"), |s| format!("s {}", s.trim_end_matches('"')));
            terms.iter().position(|x| *x == t).unwrap_or_else(|| {
                terms.push(t);
                terms.len() - 1
            })
        });
        blocks.entry(rel.to_string()).or_default().push(row.collect());
    }
    let b36 = |mut n: usize| {
        let mut s = Vec::new();
        loop {
            s.push(std::char::from_digit((n % 36) as u32, 36).unwrap());
            n /= 36;
            if n == 0 {
                return s.iter().rev().collect::<String>();
            }
        }
    };
    let mut out = format!("-- rofl columns 1\nT {}\n{}\n", terms.len(), terms.join("\n"));
    for (rel, rows) in &blocks {
        out += &format!("R {rel} - {} {}\n", rows[0].len(), rows.len());
        for j in 0..rows[0].len() {
            out += &rows.iter().map(|r| b36(r[j])).collect::<Vec<_>>().join(" ");
            out.push('\n');
        }
    }
    let p = dir.join("spill-columns.rofl");
    std::fs::write(&p, out + &rules).unwrap();
    p
}

#[test]
fn a_world_in_columns_answers_as_its_text_and_spills() {
    let d = dir("columns");
    let text = world(&d);
    let cols = columns(&text, &d);
    let spill = d.join("spill");
    std::fs::create_dir_all(&spill).unwrap();
    let base = run(&text, &[]);
    assert!(base.ok, "the text world failed: {}", base.err);
    let r = run(&cols, &[]);
    assert!(r.ok && r.rows == base.rows, "the world in columns answers otherwise than its text: {}", r.err);
    let small = run(&cols, &budget(&spill));
    spilled_whole(&base, &small).unwrap_or_else(|e| panic!("in columns: {e}"));
    let _ = std::fs::remove_dir_all(&d);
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

/// A spill that meets its floor takes the disk back from the worlds the cache kept by itself, oldest first, and goes
/// on; one a process has open, one a person keeps by a name of their own beside them or elsewhere, and one it did not
/// need stay. With none to take it stops as it did, and takes none where all of them would not do.
#[cfg(target_os = "linux")]
#[test]
fn a_spill_at_its_floor_takes_the_oldest_kept_worlds_nobody_has_open() {
    const PART: i64 = 256 << 20;
    let d = dir("way");
    let file = world(&d);
    let (spill, cache) = (d.join("spill"), d.join("cache"));
    let worlds = cache.join("rofl/worlds");
    std::fs::create_dir_all(&spill).unwrap();
    std::fs::create_dir_all(&worlds).unwrap();
    // a file that has its space, last asked `ago` minutes ago
    let make = |p: PathBuf, ago: u64| {
        let f = std::fs::File::create(&p).unwrap();
        // SAFETY: a descriptor of an open file
        assert_eq!(unsafe { libc::posix_fallocate(std::os::fd::AsRawFd::as_raw_fd(&f), 0, PART) }, 0);
        f.set_modified(std::time::SystemTime::now() - Duration::from_secs(60 * ago)).unwrap();
        p
    };
    let kept = |n: &str| Command::new(env!("CARGO_BIN_EXE_rofl")).args(["load", "--kept"]).arg(d.join(n)).arg(&file).env("XDG_CACHE_HOME", &cache).output().unwrap();
    let raised = kept("mine.kept");
    let named = d.join("mine.kept");
    assert!(named.exists(), "{}", String::from_utf8_lossy(&raised.stderr));
    // a world the cache kept, read in place by this process: what the engine opens it holds
    let open = worlds.join("00000000000000aa.mesh");
    std::fs::copy(&named, &open).unwrap();
    std::fs::File::options().append(true).open(&open).unwrap().set_modified(std::time::SystemTime::UNIX_EPOCH).unwrap();
    let _held = rofl::mesh::image::read(&open.to_string_lossy()).unwrap();
    let mine = [make(worlds.join("mine.mesh"), 90), make(worlds.join("0123456789abcdef.rofl"), 90), make(d.join("0123456789abcdef.mesh"), 90), named];
    let old = make(worlds.join("0123456789abcdef.mesh"), 60);
    let new = make(worlds.join("fedcba9876543210.mesh"), 5);
    let base = run(&file, &[]);
    let budgeted = |above_free: i64| {
        let c = std::ffi::CString::new(spill.to_str().unwrap()).unwrap();
        // SAFETY: a valid C string and a zeroed statvfs written by the call
        let free = unsafe {
            let mut st: libc::statvfs = std::mem::zeroed();
            assert_eq!(libc::statvfs(c.as_ptr(), &mut st), 0);
            st.f_bavail as i64 * st.f_frsize as i64
        };
        let mut b = budget(&spill);
        b[2].1 = (free + above_free).to_string();
        b.push(("XDG_CACHE_HOME", cache.display().to_string()));
        run(&file, &b)
    };
    // half of the old one is what is short: it goes alone
    let r = budgeted(PART / 2);
    spilled_whole(&base, &r).unwrap_or_else(|e| panic!("{e}"));
    assert!(r.err.contains("make way") && r.err.contains("spill: 1 kept world made way"), "not said: {}", r.err);
    assert!(!old.exists() && new.exists() && open.exists(), "the oldest nobody has open was to go, and it alone: {}", r.err);
    // more than all of them would give: none goes, and the disk is full as before
    let r = budgeted(4 * PART);
    assert!(r.err.contains("is full too") && new.exists(), "{}", r.err);
    assert!(mine.iter().all(|p| p.exists()), "a file a person kept was taken");
    let _ = std::fs::remove_dir_all(&d);
}

/// A process killed while it spills leaves no file, whenever the kill comes: a file never has a name.
#[test]
fn a_killed_spill_leaves_no_file() {
    let d = dir("kill");
    let file = world(&d);
    let spill = d.join("spill");
    std::fs::create_dir_all(&spill).unwrap();
    for after in (20..140).step_by(8) {
        let mut k = spawn(&file, &budget(&spill), None);
        std::thread::sleep(Duration::from_millis(after));
        let _ = k.kill();
        let _ = k.wait();
        assert_eq!(std::fs::read_dir(&spill).unwrap().count(), 0, "a kill after {after} ms left spill files");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A question over a world whose explanations fit neither the memory nor the disk, no file of its own kept elsewhere
/// (it reads a join, so they are recorded and not sought).
fn asked(verb: &str, file: &Path, dir: &Path, small: bool) -> std::process::Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
    c.args([verb, "q(n1)"]).arg(file).env("XDG_CACHE_HOME", dir).env("ROFL_WATCH_MS", "1").env_remove("ROFL_MEMORY");
    if small {
        c.env("ROFL_MEMORY", "190M").env("ROFL_SPILL_RESERVE", "100T");
    }
    c.output().unwrap()
}

#[test]
fn explanations_that_do_not_fit_are_left_out_and_said() {
    let d = dir("unproved");
    let file = d.join("w.rofl");
    let mut text = String::from("edb(e).\nr(X, Y) :- e(X, Y).\nr(X, Z) :- r(X, Y), e(Y, Z).\nq(X) :- r(X, X), all(all, _).\nlattice all(K, union S).\nall(all, set(X)) :- e(X, n0).\n");
    for i in 0..1300 {
        (1..4).for_each(|k| text += &format!("e(n{i}, n{}).\n", (i + k * 7) % 1300));
    }
    std::fs::write(&file, text).unwrap();
    let said = |o: &std::process::Output| (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
    let left_out = "it is answered without them";
    let (code, whole, err) = said(&asked("ask", &file, &d.join("roomy"), false));
    assert!(code == Some(0) && !err.contains(left_out), "a world that fits: {err}");
    let (code, out, err) = said(&asked("ask", &file, &d.join("small"), true));
    assert!(code == Some(0) && err.contains(left_out), "a world that does not: {code:?} {err}");
    assert_eq!(out, whole);
    // kept so, it is asked again without an evaluation
    let (code, out, err) = said(&asked("ask", &file, &d.join("small"), true));
    assert!(code == Some(0) && err.contains("nothing evaluated") && out == whole, "{err}");
    // a question that reads them is not answered as though it had them
    let (code, out, _) = said(&asked("why", &file, &d.join("small"), true));
    assert!(code == Some(5) && out.starts_with("[partial: "), "{code:?} {out}");
    let _ = std::fs::remove_dir_all(&d);
}

/// The heights and proofs a rule reads (`agg_cell`, `explained`) are facts of the world, so short memory never cuts them.
#[test]
fn heights_and_proofs_that_rules_read_are_whole_in_short_memory() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (args, reads) in [
        (["--world", "examples/checks/agg-rank-tuple-data.rofl", "examples/checks/agg-rank-tuple-witness-check.rofl"], "agg_cell[$kernel]"),
        (["--explain", "examples/minimax/minimax.rofl", "examples/checks/agg-minimax-demo-check.rofl"], "explained[$explain]"),
    ] {
        let state = |memory: Option<&str>| {
            let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
            c.current_dir(&root).env("ROFL_WATCH_MS", "1").env_remove("ROFL_MEMORY").env_remove("ROFL_SPILL");
            if let Some(m) = memory {
                c.env("ROFL_MEMORY", m);
            }
            let o = c.args(["mesh", "-w", "1", "--world", "--state", "boot.rofl"]).args(args).output().unwrap();
            String::from_utf8(o.stdout).unwrap()
        };
        let whole = state(None);
        assert!(whole.contains(reads), "the world reads no {reads}");
        assert!(whole == state(Some("16M")), "{reads} was cut by the memory wall");
    }
}

/// An edit of a kept world finds its rows by indexes made on first look. The census names each with its bytes and the
/// last layer that reads it; past that layer they are held where there is room and let go of where there is not.
#[test]
fn an_edit_lets_go_of_the_indexes_no_layer_reads_any_more() {
    let d = dir("indexes");
    let (file, kept) = (d.join("w.rofl"), d.join("w.mesh"));
    let n = 300_000u64;
    let mut text = String::from("edb(e).\nedb(hub).\nlow(X, Z) :- e(X, Y), hub(Y), e(Y, Z).\nbig(X) :- hub(X), low(X, _).\nmid(X) :- low(X, Y), not big(Y).\ntop(X) :- mid(X), not big(X).\n");
    (0..n).for_each(|i| text += &format!("e(n{i}, n{}).\n", i * 7919 % n));
    (0..200).for_each(|i| text += &format!("hub(n{i}).\n"));
    std::fs::write(&file, &text).unwrap();
    let rofl = || {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        c.env("ROFL_WATCH_MS", "1").env("ROFL_JOBS", "2").env("TMPDIR", &d);
        c
    };
    let o = rofl().args(["load", "--kept"]).args([&kept, &file]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    (1000..1300).for_each(|i| text += &format!("hub(n{i}).\n"));
    std::fs::write(&file, &text).unwrap();
    // (the layers that start with an index of `e` held that none from them on reads, and the rows of `top`)
    let edited = |memory: &str| {
        let o = rofl().envs([("ROFL_MEMORY", memory), ("ROFL_SPILL_RESERVE", "0"), ("MESH_TRACE", "1")]).args(["mesh", "-w", "2", "--world", "--print", "top[main]", "--resume"]).args([&kept, &file]).output().unwrap();
        let (out, err) = (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned());
        assert!(o.status.success() && err.contains("placed e[main]"), "{err}");
        let (mut layer, mut held) = (0, 0);
        for l in err.lines() {
            if let Some((_, s)) = l.split_once(" census layer ") {
                layer = s.split(':').next().unwrap().parse::<u32>().unwrap();
            } else if l.contains(" MB: e[main] by ") {
                held += (l.rsplit(' ').next().unwrap().parse::<u32>().unwrap() < layer) as usize;
            }
        }
        (held, out)
    };
    let (roomy, whole) = edited("100G");
    let (short, out) = edited("1M");
    assert!(roomy > 0, "the census names no index held past its last reader where there is room");
    assert_eq!(short, 0, "an index no layer reads is held in short memory");
    assert!(whole.lines().count() > 100);
    assert_eq!(out, whole);
    let _ = std::fs::remove_dir_all(&d);
}
