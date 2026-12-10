//! THE PROCESSES OF ONE WORLD FIND EACH OTHER ON UDP BROADCAST (`ROFL_STORE=lan`, src/bin/rofl/lan.rs): three
//! processes given no addresses, each with a key of its own, find each other, number themselves by their keys and
//! answer as one process does; a process that says its run has another number of nodes, or runs another number of
//! workers, is refused.
//! Every run is bounded and kills what it started. The run's name is this test's process id, so that two runs of the
//! test on one network do not meet.
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(30);

fn spawn(dir: &Path, node: Option<(usize, String)>) -> Child {
    spawn_w(dir, node, 2)
}

fn spawn_w(dir: &Path, node: Option<(usize, String)>, w: usize) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
    c.args(["mesh", "-w", &w.to_string(), "--world", "--print", "path[main]"]).arg(dir.join("w.rofl")).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some((k, node)) = node {
        c.env("XDG_CONFIG_HOME", dir.join(format!("key{k}"))).env("ROFL_STORE", "lan").env("ROFL_NODE", node).env("ROFL_NODE_WAIT", "20");
    }
    c.spawn().unwrap()
}

/// Each process's exit, stdout and stderr, the pipes drained as they run; all killed past the limit.
fn finish(mut kids: Vec<Child>) -> Vec<(bool, String, String)> {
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
    while kids.iter_mut().any(|k| k.try_wait().unwrap().is_none()) {
        if t0.elapsed() > LIMIT {
            for k in kids.iter_mut() {
                let _ = k.kill();
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    kids.iter_mut().zip(readers).map(|(k, r)| (k.wait().unwrap().success(), r.join().unwrap())).map(|(ok, (o, e))| (ok, o, e)).collect()
}

fn rows(out: &str) -> Vec<String> {
    let mut r: Vec<String> = out.lines().filter(|l| l.starts_with("path[main](")).map(str::to_string).collect();
    r.sort();
    r
}

#[test]
fn processes_found_on_broadcast_answer_as_one() {
    let dir = std::env::temp_dir().join(format!("rofl-mesh-lan-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut w = String::new();
    for i in 0..300 {
        w += &format!("edge(n{i}, n{}).\nedge(n{i}, n{}).\n", (i * 7 + 1) % 300, (i * 13 + 5) % 300);
    }
    w += "path(X, Y) :- edge(X, Y).\npath(X, Z) :- path(X, Y), edge(Y, Z).\n";
    std::fs::write(dir.join("w.rofl"), w).unwrap();
    let one = finish(vec![spawn(&dir, None)]);
    assert!(one[0].0, "{}", one[0].2);
    let alone = rows(&one[0].1);
    assert!(alone.len() > 1000);

    let run = format!("*/3/t{}", std::process::id());
    let three = finish((0..3).map(|k| spawn(&dir, Some((k, run.clone())))).collect());
    for (k, (ok, _, err)) in three.iter().enumerate() {
        assert!(ok, "process {k}: {err}");
    }
    let first = three.iter().find(|p| p.2.contains("lan: node 0 of 3")).expect("a node 0");
    assert_eq!(rows(&first.1), alone);

    // another number of nodes for the same run: refused at once, both
    let run = format!("t{}x", std::process::id());
    let two = finish(vec![spawn(&dir, Some((0, format!("*/2/{run}")))), spawn(&dir, Some((1, format!("*/3/{run}"))))]);
    // (the one that hears the other first leaves at once; the other may then hear no one and is refused at its wait)
    assert!(two.iter().all(|p| !p.0), "{:?}", two);
    assert!(two.iter().any(|p| p.2.contains("has 3 nodes") || p.2.contains("has 2 nodes")), "{:?}", two);

    // another number of workers on one node: refused with what to do, not a panic in the channels
    let run = format!("*/2/t{}w", std::process::id());
    let two = finish(vec![spawn_w(&dir, Some((0, run.clone())), 2), spawn_w(&dir, Some((1, run)), 3)]);
    assert!(two.iter().all(|p| !p.0), "{:?}", two);
    assert!(two.iter().any(|p| p.2.contains("the same -w")), "{:?}", two);
    let _ = std::fs::remove_dir_all(&dir);
}
