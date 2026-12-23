//! A FILE THE ENGINE CANNOT READ OR WRITE IS NAMED, and the run ends with no answer (1 for a file of the call, 2 for
//! one of the engine's own): what it would have held is
//! never taken for nothing (a round of a well-founded world whose rows were lost once gave 301 facts for 313, exit 0),
//! and a full disk is no defect of the engine (exit 70 and a panic).
#![cfg(unix)]
use std::process::{Command, Stdio};

const ROFL: &str = env!("CARGO_BIN_EXE_rofl");

/// A directory nothing can be written in, whoever runs the test.
const NOWHERE: &str = "/dev/null/x";

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(ROFL).current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).env("TMPDIR", NOWHERE).args(args).output().unwrap();
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

fn refused_naming(want: i32, args: &[&str], name: &str) {
    let (code, out, err) = run(args);
    assert_eq!(code, want, "{args:?}: {err}");
    assert!(out.is_empty(), "{args:?} answered: {out}");
    assert!(err.contains(name) && err.contains("os error") && !err.contains("panicked"), "{args:?} does not name {name}: {err}");
}

#[test]
fn a_round_that_cannot_write_names_its_file() {
    for (world, file) in [
        ("examples/checks/agg-sub-shrug.rofl", "mesh--shrug-round-0-in"),
        ("examples/checks/holes-negation-wfs.rofl", "mesh--wfs-round-1-in"),
        ("examples/checks/agg-incr-widen.rofl", "mesh--widen-round-0-in"),
        ("examples/checks/agg-cell-ticks.rofl", "mesh--cells-round-0-in"),
    ] {
        refused_naming(2, &["load", world], file);
    }
    refused_naming(2, &["load", "examples/checks/agg-cell-ticks.rofl", "--ticks", "1"], NOWHERE);
}

/// What a round was to go on from is gone: the round says so to the run that made it by a code of its own (74), since
/// a world refused ends with 2 and some rounds may be refused.
#[test]
fn a_round_that_cannot_read_what_it_is_given_is_not_a_round_given_nothing() {
    let boot = "boot.rofl";
    for round in ["--wfs-round", "--widen-round", "--ds-round"] {
        let (code, _, err) = run(&["mesh", "--world", boot, "examples/checks/agg-incr-widen.rofl", round, "/dev/null/given", "/dev/null/out"]);
        assert_eq!(code, 74, "{round}: {err}");
        assert!(err.contains("/dev/null/"), "{round}: {err}");
    }
}

#[test]
fn what_is_asked_to_be_written_or_read_is_named() {
    refused_naming(1, &["render", "--out", NOWHERE, "examples/checks/agg-incr-widen.rofl"], NOWHERE);
    refused_naming(1, &["load", "--seed", "/dev/null/seed.json"], "/dev/null/seed.json");
    refused_naming(1, &["mesh", "/dev/null/world.rofl"], "/dev/null/world.rofl");
}

#[test]
fn a_reader_that_left_and_a_full_stdout_are_no_defect() {
    let load = |out: Stdio| Command::new(ROFL).current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).args(["load", "examples/checks/agg-incr-widen.rofl"]).stdout(out).stderr(Stdio::piped()).spawn().unwrap();
    let (from, to) = std::io::pipe().unwrap();
    drop(from);
    let o = load(to.into()).wait_with_output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(5), "{err}");
    assert!(!err.contains("panicked") && !err.contains("not written whole"), "{err}");
    if let Ok(full) = std::fs::OpenOptions::new().write(true).open("/dev/full") {
        let o = load(full.into()).wait_with_output().unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(5), "{err}");
        assert!(err.contains("the answer was not written whole") && !err.contains("panicked"), "{err}");
    }
}

/// The sign-ins kept, where the file is damaged: not an empty store, which the next sign-in would write over.
#[test]
#[cfg(feature = "net")]
fn a_damaged_store_of_sign_ins_is_named() {
    let dir = std::env::temp_dir().join(format!("rofl-test-logins-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("rofl")).unwrap();
    std::fs::write(dir.join("rofl/logins.json"), "{\"https://a\": ").unwrap();
    std::env::set_var("XDG_CONFIG_HOME", &dir);
    let e = rofl::login::token("https://a", false).unwrap_err();
    assert!(e.contains("logins.json") && !e.contains("no one has signed in"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}
