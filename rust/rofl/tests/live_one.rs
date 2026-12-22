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
