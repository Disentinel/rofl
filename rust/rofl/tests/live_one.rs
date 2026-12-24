// Questions asked at once of one world start one live world, not one each: every one of them held the whole world.

#![cfg(unix)]

use std::process::{Command, Stdio};

#[test]
fn questions_asked_at_once_start_one_live_world() {
    let dir = std::env::temp_dir().join(format!("rofl-live-one-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "p(X) :- item(X).\nq(X) :- item(X).\nr(X) :- item(X).\n").unwrap();
    std::fs::write(dir.join("facts.rofl"), "item(0).\n").unwrap();
    let rofl = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        c.args(args).current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").stdout(Stdio::null()).stderr(Stdio::piped());
        c.spawn().unwrap()
    };
    let ask = |l: &str| rofl(&["ask", l, "rules.rofl", "facts.rofl"]);
    ask("item(X)").wait().unwrap();
    let asked: Vec<_> = ["p(X)", "q(X)", "r(X)"].iter().map(|l| ask(l)).collect();
    let said: String = asked.into_iter().map(|c| String::from_utf8(c.wait_with_output().unwrap().stderr).unwrap()).collect();
    rofl(&["down"]).wait().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(said.matches("to stay live").count(), 1, "{said}");
}

/// A world of unknowns can not stay live: its kept file says so and no edit tries, and it is live again when it has none.
#[test]
fn a_world_of_unknowns_is_not_raised_at_every_edit() {
    let dir = std::env::temp_dir().join(format!("rofl-live-unknown-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "edb(e).\np(X, V) :- e(X, N), V is 10 / N.\n").unwrap();
    let rofl = |args: &[&str]| {
        let c = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").output().unwrap();
        String::from_utf8(c.stderr).unwrap()
    };
    let raised: Vec<bool> = ["e(a, 0).", "e(a, 0). e(b, 1).", "e(a, 0). e(b, 2).", "e(a, 5). e(b, 2).", "e(a, 2). e(b, 2)."].iter().map(|facts| {
        std::fs::write(dir.join("facts.rofl"), facts).unwrap();
        rofl(&["ask", "p(X, V)", "rules.rofl", "facts.rofl"]).contains("is raised to stay live")
    }).collect();
    rofl(&["down"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(raised, [false, false, false, false, true]);
}

/// A rule of a sealed world that reads derivations reads none, though the live world keeps them for the next change.
#[test]
fn a_sealed_world_raised_live_reads_no_derivation() {
    let dir = std::env::temp_dir().join(format!("rofl-live-sealed-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "edb(e).\nsealed(provenance).\na(X) :- e(X).\nfired(R) :- derived_by[$kernel]($fact(a, main, _), R, _).\n").unwrap();
    let rofl = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").output().unwrap();
    let said: Vec<(String, bool)> = ["e(1).", "e(1). e(2)."].iter().map(|facts| {
        std::fs::write(dir.join("facts.rofl"), facts).unwrap();
        let o = rofl(&["ask", "fired(R)", "rules.rofl", "facts.rofl"]);
        (String::from_utf8(o.stdout).unwrap().trim().to_string(), String::from_utf8(o.stderr).unwrap().contains("is raised to stay live"))
    }).collect();
    rofl(&["down"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(said, [("(empty)".to_string(), false), ("(empty)".to_string(), true)]);
}
