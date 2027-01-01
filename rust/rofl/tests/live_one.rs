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

/// A world that holds an unknown is raised by its first edit and stays live, whether an edit brings one or mends it.
#[test]
fn a_world_of_unknowns_stays_live() {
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
    assert_eq!(raised, [false, true, false, false, false]);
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

/// A file edited while a live world reads and evaluates it is one it does not hold yet, whenever the edit falls: it took
/// the text at the end of that for the one it had read, and answered from the old facts for good.
#[test]
fn an_edit_while_a_live_world_is_raised_is_taken() {
    use std::io::{BufRead, BufReader, Write};
    let dir = std::env::temp_dir().join(format!("rofl-live-race-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "far(X) :- item(X), X > 59990.\n").unwrap();
    let facts = |last: u32| (0..60000).chain([last]).map(|i| format!("item({i}).\n")).collect::<String>();
    let mut wrong = Vec::new();
    for (i, after) in [20u64, 60, 120, 200, 300, 450].into_iter().enumerate() {
        let last = 70000 + i as u32;
        std::fs::write(dir.join("facts.rofl"), facts(0)).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "--live", "-w", "2", "--world", "rules.rofl", "facts.rofl"]).current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(after));
        // (as an editor saves: the new text takes the file's place whole)
        std::fs::write(dir.join("new"), facts(last)).unwrap();
        std::fs::rename(dir.join("new"), dir.join("facts.rofl")).unwrap();
        let (mut w, mut r) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
        let mut said = String::new();
        for op in [r#"{"op":"sync"}"#, r#"{"op":"ask","q":"far(X)"}"#] {
            writeln!(w, "{op}").unwrap();
            said.clear();
            r.read_line(&mut said).unwrap();
        }
        drop(w);
        c.wait().unwrap();
        if !said.contains(&last.to_string()) {
            wrong.push(format!("{after} ms: {said}"));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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
    // (by a thread nothing waits for: a question that small may end before it lowers the world or says so, so others ask again)
    let live = || -> Vec<_> { std::fs::read_dir(dir.join(".cache/rofl/worlds")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "live")).collect() };
    let first = raised.split_once("worlds/").and_then(|(_, r)| r.split_once(".live")).map(|(n, _)| dir.join(".cache/rofl/worlds").join(format!("{n}.live"))).expect("the first world says where it is live");
    let stood = live().contains(&first);
    let lowered = (0..50).any(|n| {
        let f = format!("more-{n}.rofl");
        std::fs::write(dir.join(&f), facts(2000 + n)).unwrap();
        let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "q(X)", "rules.rofl", &f]).current_dir(&dir).env("HOME", &dir).env("ROFL_MEMORY", "1M").env_remove("XDG_CACHE_HOME").output().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));
        !live().contains(&first)
    });
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("down").current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(raised.contains("to stay live"), "{raised}");
    assert!(stood && lowered, "stood {stood}, lowered {lowered}");
    assert_eq!(rows, 200, "{said}");
    assert!(!said.contains("come and gone") && !said.contains("by delta"), "{said}");
}

/// The live world is raised by the path the command was called by: a binary the npm package runs from its platform's
/// package finds its libraries by that path alone, and its live world, called by the binary's own, found none.
#[test]
fn a_live_world_reads_the_tree_the_command_was_called_in() {
    use std::os::unix::process::CommandExt;
    let dir = std::env::temp_dir().join(format!("rofl-live-tree-{}", std::process::id()));
    let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for d in ["facts", "domains/mine"] { std::fs::create_dir_all(dir.join(d)).unwrap() }
    for f in ["boot.rofl", "facts/phrases.rofl"] { std::fs::copy(tree.join(f), dir.join(f)).unwrap(); }
    std::fs::write(dir.join("domains/mine/library.rofl"), "library(mine, \"1.0.0\").\nfiles(mine, \"mine.files\").\n").unwrap();
    std::fs::write(dir.join("domains/mine/mine.files"), "mine.rofl\n").unwrap();
    std::fs::write(dir.join("domains/mine/mine.rofl"), "p(X) :- item(X).\n").unwrap();
    let work = dir.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let rofl = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_rofl")).arg0(dir.join("rofl")).args(args).current_dir(&work).env("HOME", &work).env_remove("XDG_CACHE_HOME").output().unwrap();
    let said: Vec<(String, String)> = ["item(1).\n", "item(1).\nitem(2).\n"].iter().map(|facts| {
        std::fs::write(work.join("facts.rofl"), facts).unwrap();
        let o = rofl(&["ask", "p(X)", "@mine", "facts.rofl"]);
        (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    }).collect();
    rofl(&["down"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(said[1].1.contains("is raised to stay live") && !said[1].1.contains("could not be raised"), "{said:?}");
}

/// `rofl down` ends a live world wherever it is, the one still being raised and the one taking an edit, and names its
/// process and what it was at; the question it was raised for is answered all the same. It said `0 live worlds lowered`
/// while such a world held 13 GB.
#[test]
fn a_busy_world_is_named_and_lowered() {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    let dir = std::env::temp_dir().join(format!("rofl-live-busy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "p(X, Y) :- e(X, Y).\np(X, Z) :- p(X, Y), e(Y, Z).\n").unwrap();
    // (a chain cut in its middle takes a second or more to go by delta)
    let facts = |cut: usize| std::fs::write(dir.join("facts.rofl"), (0..2600).filter(|i| *i != cut).map(|i| format!("e(n{i}, n{}).\n", i + 1)).collect::<String>()).unwrap();
    let rofl = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        c.args(args).current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").stdout(Stdio::piped()).stderr(Stdio::piped());
        c
    };
    let ask = || rofl(&["ask", "p(n0, X)", "rules.rofl", "facts.rofl"]);
    let found = || std::fs::read_dir(dir.join(".cache/rofl/worlds")).ok()?.flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with(".live.at"));
    let until = |what: &dyn Fn() -> bool| {
        let t = std::time::Instant::now();
        while !what() {
            assert!(t.elapsed().as_secs() < 60, "waited a minute");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    let at = || {
        let mut c = UnixStream::connect(found()?).ok()?;
        writeln!(c).ok()?;
        let mut l = String::new();
        BufReader::new(c).read_line(&mut l).ok()?;
        Some(l)
    };
    let down = || String::from_utf8(rofl(&["down"]).output().unwrap().stderr).unwrap();
    facts(9999);
    ask().output().unwrap();
    facts(1300);
    let asked = ask().spawn().unwrap();
    until(&|| at().is_some());
    let raising = down();
    let answer = asked.wait_with_output().unwrap();
    facts(1200);
    ask().output().unwrap();
    let sock = found().unwrap().with_extension("");
    facts(9999);
    let mut c = UnixStream::connect(sock).unwrap();
    writeln!(c, "{{\"op\":\"sync\"}}").unwrap();
    until(&|| at().is_some_and(|l| l.contains("taking the edit")));
    let taking = down();
    let left = found();
    let _ = std::fs::remove_dir_all(&dir);
    for (said, what) in [(&raising, "being raised"), (&taking, "taking the edit of facts.rofl")] {
        assert!(said.contains(what) && said.contains("process ") && said.contains("1 live world lowered"), "{said}");
    }
    assert_eq!(String::from_utf8_lossy(&answer.stdout).lines().filter(|l| l.starts_with("X = ")).count(), 1300, "{}", String::from_utf8_lossy(&answer.stderr));
    assert!(left.is_none(), "{left:?}");
}

/// A LIVE WORLD HOLDS WHAT A FRESH ONE DOES: after two dozen edits that take an edge of a ring out and put it back, half of
/// all the paths each time, its memory is that of the world evaluated from its files, and so are its rows. What an edit took
/// out stayed in its sets with its derivations, and the world held twice as much by the last of them.
#[test]
fn a_live_world_does_not_grow_by_its_edits() {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    const N: usize = 500;
    let dir = std::env::temp_dir().join(format!("rofl-live-grows-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "p(X, Y) :- e(X, Y).\np(X, Z) :- p(X, Y), e(Y, Z).\n").unwrap();
    let facts = |cut: usize| (0..N).filter(|i| *i != cut).map(|i| format!("e(n{i}, n{}).\n", (i + 1) % N)).collect::<String>();
    std::fs::write(dir.join("facts.rofl"), facts(N)).unwrap();
    let sock = dir.join("world").to_string_lossy().into_owned();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "--live", "--socket", &sock, "-w", "2", "--world", "rules.rofl", "facts.rofl"]).current_dir(&dir).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let say = |sock: &str, line: String| -> Option<serde_json::Value> {
        let mut s = UnixStream::connect(sock).ok()?;
        writeln!(s, "{line}").ok()?;
        let mut l = String::new();
        BufReader::new(s).read_line(&mut l).ok()?;
        serde_json::from_str(&l).ok()
    };
    let t = std::time::Instant::now();
    while say(&sock, r#"{"op":"steps"}"#.into()).is_none() {
        assert!(t.elapsed().as_secs() < 60, "waited a minute");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // (a question is taken once the world is done with what it does after the one before)
    let held = || -> i64 {
        say(&sock, r#"{"op":"steps"}"#.into()).unwrap();
        let said = say(&format!("{sock}.at"), String::new()).unwrap()["held"].as_str().unwrap().to_string();
        said.split(", ").find_map(|x| x.strip_suffix(" MB heap")).unwrap_or("0").parse().unwrap()
    };
    let census = || say(&sock, r#"{"op":"census"}"#.into()).unwrap()["census"].clone();
    let fresh = (held(), census());
    let after: Vec<i64> = (0..24).map(|k| {
        let cut = if k % 2 == 0 { k * 37 % N } else { N };
        let a = say(&sock, serde_json::json!({ "op": "edit", "path": "facts.rofl", "rofl": facts(cut) }).to_string()).unwrap();
        assert_eq!(a["ok"], true, "{a}");
        held()
    }).collect();
    let now = census();
    say(&sock, r#"{"op":"close"}"#.into());
    let _ = c.wait();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(now, fresh.1);
    // (a megabyte: what each thread allocated and has not told yet)
    assert!(after.iter().all(|&h| h <= fresh.0 * 11 / 10 + 1), "{} MB fresh, after each edit {after:?}", fresh.0);
}
