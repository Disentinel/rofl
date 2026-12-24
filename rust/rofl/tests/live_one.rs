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

/// A world of unknowns can not stay live: one edit learns it, the next do not try, and it is live again when it has none.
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
    assert_eq!(raised, [false, true, false, false, true]);
}

/// Another project's facts beside the same rules are another world: the one live is not turned into it, which took the
/// whole of one out and the whole of the other in by delta (818 s where evaluating it took 18).
#[test]
fn a_world_of_one_project_is_not_turned_into_anothers() {
    let dir = std::env::temp_dir().join(format!("rofl-live-two-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "p(X) :- item(X).\nq(X) :- item(X).\n").unwrap();
    let facts = |n: u32| (n..n + 200).map(|i| format!("item({i}).\n")).collect::<String>();
    let ask = |f: &str| {
        let c = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "p(X)", "rules.rofl", f]).current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").output().unwrap();
        (String::from_utf8(c.stdout).unwrap().lines().filter(|l| !l.is_empty()).count(), String::from_utf8(c.stderr).unwrap())
    };
    std::fs::write(dir.join("one.rofl"), facts(0)).unwrap();
    std::fs::write(dir.join("two.rofl"), facts(1000)).unwrap();
    ask("one.rofl");
    std::fs::write(dir.join("one.rofl"), facts(1)).unwrap();
    let raised = ask("one.rofl").1;
    let (rows, said) = ask("two.rofl");
    // memory short, the world of the first makes room for a question of the second
    let short = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "q(X)", "rules.rofl", "two.rofl"]).current_dir(&dir).env("HOME", &dir).env("ROFL_MEMORY", "1M").env_remove("XDG_CACHE_HOME").output().unwrap();
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("down").current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(raised.contains("to stay live"), "{raised}");
    assert!(String::from_utf8_lossy(&short.stderr).contains("asked longest ago is lowered"), "{}", String::from_utf8_lossy(&short.stderr));
    assert_eq!(rows, 200, "{said}");
    assert!(!said.contains("come and gone") && !said.contains("by delta"), "{said}");
}
