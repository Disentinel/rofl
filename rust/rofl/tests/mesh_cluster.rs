//! ONE WORLD ON SEVERAL PROCESSES (`rofl mesh` with ROFL_NODE `i/n`, ROFL_STORE `tcp://...`): the answer of a world
//! run as 2 and as 3 processes on this machine must be the answer of the same world in one process.
//! The world is made here: files of very unequal size (scanner-named nodes `n<16 hex>_k`, so every value has a
//! home), edges within and across files, a closure that takes several rounds and makes a new term per row (each
//! made value is told to the other processes), and a join on a key with no home (kept in every process).
//! Every run is bounded: a process that does not finish within its limit is killed and the test fails; it never
//! waits on a process it started. Planted: with the value log read inside the dictionary's shard lock again (the
//! lock-order deadlock 65d93761 took out), the runs of several processes hang and this test fails by its limit;
//! with the first process given only the rows of the others and not their values, terms made in another process
//! print as `?0x...` and it fails on them.
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// The limit of one run, every process of it: the world takes about a second in one process.
const LIMIT: Duration = Duration::from_secs(15);

fn world(dir: &Path) -> PathBuf {
    let mut seed: u64 = 12345;
    let mut rnd = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed >> 33
    };
    let files = 60u64;
    let mut nodes: Vec<Vec<String>> = Vec::new();
    for f in 0..files {
        // a few files many times the size of most
        let k = 8 + rnd() % (4 + (f % 7) * f);
        let id = rnd().wrapping_mul(2654435761);
        nodes.push((0..k).map(|i| format!("n{id:016x}_{i}")).collect());
    }
    let mut out = String::new();
    for (f, ns) in nodes.iter().enumerate() {
        for (i, n) in ns.iter().enumerate() {
            out += &format!("label({n}, \"l{}\").\n", rnd() % 50);
            if i + 1 < ns.len() {
                out += &format!("edge({n}, {}).\n", ns[i + 1]);
            }
            for _ in 0..2 {
                let g = if rnd() % 3 == 0 { &nodes[(rnd() % files) as usize] } else { &nodes[f] };
                out += &format!("edge({n}, {}).\n", g[(rnd() % g.len() as u64) as usize]);
            }
        }
    }
    out += "reach(X, Y, 1) :- edge(X, Y).\n";
    out += "reach(X, Z, D1) :- reach(X, Y, D), D < 4, edge(Y, Z), D1 is D + 1.\n";
    out += "step(X, via(Y, D)) :- reach(X, Y, D).\n";
    out += "same(X, Y) :- label(X, N), label(Y, N), edge(X, Y).\n";
    let p = dir.join("cluster.rofl");
    std::fs::write(&p, out).unwrap();
    p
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

const PRINT: [&str; 3] = ["reach[main]", "step[main]", "same[main]"];

fn spawn(file: &Path, workers: usize, node: Option<(usize, &str)>, n: usize, split: Option<&str>) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
    if let Some(k) = split {
        c.env("ROFL_HOME_SPLIT", k);
    }
    c.args(["mesh", "-w", &workers.to_string(), "--world"]);
    for r in PRINT {
        c.args(["--print", r]);
    }
    c.arg(file).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some((i, store)) = node {
        c.env("ROFL_NODE", format!("{i}/{n}")).env("ROFL_STORE", store);
    }
    c.spawn().unwrap()
}

/// The printed rows of a world run as `n` processes of `workers` each, sorted; Err when a process failed or
/// outlived the limit (all are killed then).
fn run(file: &Path, n: usize, workers: usize, split: Option<&str>) -> Result<Vec<String>, String> {
    let store = format!("tcp://{}", ports(n).iter().map(|p| format!("127.0.0.1:{p}")).collect::<Vec<_>>().join(","));
    let mut kids: Vec<Child> = (0..n).map(|i| spawn(file, workers, (n > 1).then_some((i, store.as_str())), n, split)).collect();
    // the pipes are drained as the processes run, so none blocks on a full one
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
    let mut codes: Vec<Option<std::process::ExitStatus>> = vec![None; n];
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
            return Err(format!("{n} processes of {workers} workers: not done in {LIMIT:?}"));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let outs: Vec<(String, String)> = readers.into_iter().map(|r| r.join().unwrap()).collect();
    for (i, c) in codes.iter().enumerate() {
        if !c.unwrap().success() {
            return Err(format!("{n} processes: process {i} {}: {}", c.unwrap(), outs[i].1.lines().rev().take(5).collect::<Vec<_>>().join(" | ")));
        }
    }
    let mut rows: Vec<String> = outs[0].0.lines().filter(|l| PRINT.iter().any(|r| l.starts_with(&format!("{r}(")))).map(str::to_string).collect();
    rows.sort();
    Ok(rows)
}

#[test]
fn several_processes_answer_as_one() {
    let dir = std::env::temp_dir().join(format!("rofl-mesh-cluster-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = world(&dir);
    let one = run(&file, 1, 2, None).unwrap();
    // the world is not trivial: each printed relation has rows, the closure reaches past its first step
    for r in PRINT {
        assert!(one.iter().any(|l| l.starts_with(&format!("{r}("))), "{r} has no rows in one process");
    }
    assert!(one.iter().any(|l| l.starts_with("reach[main](") && l.ends_with(", 4).")), "the closure stopped short");
    // by default the largest files are spread over the processes; with ROFL_HOME_SPLIT=1 every file under a
    // process's share is kept whole, so most terms are made where no other process asks for them
    for (n, split) in [(2, None), (3, None), (3, Some("1"))] {
        let many = run(&file, n, 2, split).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(many.len(), one.len(), "{n} processes (split {split:?}): {} rows, one process {}", many.len(), one.len());
        let unknown = many.iter().filter(|l| l.contains("?0x")).count();
        assert!(unknown == 0, "{n} processes (split {split:?}): {unknown} rows print a value the first process does not know");
        assert!(many == one, "{n} processes (split {split:?}) answer otherwise than one");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
