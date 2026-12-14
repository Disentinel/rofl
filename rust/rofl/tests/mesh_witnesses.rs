//! Mesh keeps a fact's derivations only where the run reads them.
//!
//! Every derivation of every derived fact, kept for no reader, cost vs_platform 18.2 GB of peak memory against 7.7
//! GB without them (-w16). A run that asks nothing of the derivations keeps none; one that asks a why, or takes a
//! change by delta, keeps them all, as before. Counted from `MESH_TRACE`'s `N derivations kept`.

use std::process::Command;

/// A closure with many derivations per fact: each node reaches the next three.
fn world() -> std::path::PathBuf {
    let mut s = String::new();
    for i in 0..40 {
        for j in i + 1..(i + 4).min(40) {
            s.push_str(&format!("edge(n{i}, n{j}).\n"));
        }
    }
    s.push_str("path(X, Y) :- edge(X, Y).\npath(X, Z) :- path(X, Y), edge(Y, Z).\n");
    let f = std::env::temp_dir().join(format!("mesh-witnesses-{}.rofl", std::process::id()));
    std::fs::write(&f, s).unwrap();
    f
}

/// The rows printed, the derivations kept, and the exit code.
fn run(f: &std::path::Path, extra: &[&str]) -> (Vec<String>, usize, String, i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl"))
        .args(["mesh", "-w", "2", "--world", "--print", "path[main]"])
        .args(extra)
        .arg(f)
        .env("MESH_TRACE", "1")
        .output()
        .expect("rofl mesh");
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    let err = String::from_utf8_lossy(&o.stderr);
    let kept = err
        .lines()
        .find_map(|l| l.strip_prefix("bytes: witnesses ").and_then(|r| r.split(", ").nth(1)).and_then(|r| r.strip_suffix(" derivations kept")))
        .unwrap_or_else(|| panic!("no count of derivations in:\n{err}"))
        .parse()
        .unwrap();
    let mut rows: Vec<String> = out.lines().filter(|l| l.starts_with("path[main](") && l.ends_with(").")).map(str::to_string).collect();
    rows.sort();
    (rows, kept, out, o.status.code().unwrap_or(-1))
}

#[test]
fn derivations_kept_only_for_a_reader() {
    let f = world();
    // asked nothing of: none kept
    let (plain, kept, _, code) = run(&f, &[]);
    assert_eq!(code, 0);
    assert_eq!(plain.len(), 40 * 39 / 2, "every pair i < j is a path");
    assert_eq!(kept, 0, "a run that reads no derivation keeps none");

    // asked a why: every derivation kept, the same rows, and the why answered
    let (rows, kept, out, code) = run(&f, &["--why", "path(n0, n9)"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(rows, plain);
    assert!(kept > plain.len(), "a why keeps every derivation, more than one per fact: {kept}");
    assert!(out.contains("path[main](n0,n9)  <= "), "the why is told:\n{out}");

    // a change taken by delta reads the derivations
    let (rows, kept, _, code) = run(&f, &["--hold", "3"]);
    assert_eq!(code, 0);
    assert_eq!(rows, plain);
    assert!(kept > 0, "delta keeps the derivations it reads");
    let _ = std::fs::remove_file(&f);
}
