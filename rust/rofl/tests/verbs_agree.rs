//! One world said the same by every verb: a flag no verb drops, a refusal told in the form asked for, a kept world
//! asked twice, a run that ends with who reads it.
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A directory of its own, away from the tree, with these files; the kept worlds are in it too.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str, files: &[(&str, &str)]) -> Dir {
        let d = std::env::temp_dir().join(format!("rofl-verbs-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for (f, text) in files {
            std::fs::write(d.join(f), text).unwrap();
        }
        Dir(d)
    }
    fn rofl(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        c.args(args).current_dir(&self.0).env("XDG_CACHE_HOME", self.0.join("cache"));
        c
    }
    fn said(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let o = self.rofl(args).output().unwrap();
        (o.status.code(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_well_founded_world_is_asked_whynot_twice() {
    let d = Dir::new("whynot", &[("w.rofl", "semantics(well_founded).\nmove(a, b). move(b, a). move(b, c).\nwin(X) :- move(X, Y), not win(Y).\n")]);
    let first = d.said(&["whynot", "win(c)", "w.rofl"]);
    assert!(first.0 == Some(0) && first.1.contains("failed premise: move[main](c"), "{first:?}");
    let again = d.said(&["whynot", "win(c)", "w.rofl"]);
    assert_eq!((first.0, &first.1), (again.0, &again.1), "{}", again.2);
}

#[test]
fn a_rejected_program_is_refused_in_json() {
    let d = Dir::new("json", &[("w.rofl", "semantics(well_founded).\nv(a, 1).\nm(M) :- M is max(V : v(_, V)).\n")]);
    for verb in ["ask", "why", "whynot"] {
        let (code, out, _) = d.said(&[verb, "m(1)", "w.rofl", "--json"]);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{verb}: {e}: {out:?}"));
        assert_eq!((v["ok"].as_bool(), v["exit"].as_i64()), (Some(false), code.map(i64::from)), "{verb}: {out}");
        assert!(v["error"].as_str().is_some_and(|e| e.contains("max")), "{verb}: {out}");
    }
}

#[test]
fn explain_takes_the_flags_of_the_world() {
    let steps = |s: &str| s.split("its rules took ").nth(1).and_then(|x| x.split(' ').next()?.parse::<u64>().ok()).unwrap_or_else(|| panic!("{s}"));
    let d = Dir::new("explain", &[
        ("t.rofl", "edb(s). s(0).\ns(Y)@next :- s(X), X < 5, Y is X + 1.\ns(X)@next :- s(X).\n"),
        ("low.rofl", "edb(a). a(1). a(2).\nb(X) :- a(X), not c(X).\nc(1).\n"),
        ("up.rofl", "d(X) :- b(X).\n"),
    ]);
    let one = steps(&d.said(&["explain", "t.rofl"]).1);
    let ticked = d.said(&["explain", "t.rofl", "--ticks", "5"]).1;
    assert!(steps(&ticked) > one, "{ticked}");
    // (a rule of the next tick is said by its line, as every other)
    assert!(ticked.contains("t.rofl:2") && ticked.contains("t.rofl:3"), "{ticked}");
    // a world below, away from the tree the engine came with
    let (code, out, err) = d.said(&["load", "up.rofl", "--below", "low.rofl", "--ask", "d(X)"]);
    assert!(code == Some(0) && out.contains('2'), "{out}{err}");
    let (alone, over) = (d.said(&["explain", "up.rofl"]).1, d.said(&["explain", "up.rofl", "--below", "low.rofl"]).1);
    assert!(steps(&over) > steps(&alone), "{over}");
}

#[test]
fn serve_ends_with_who_reads_it() {
    let d = Dir::new("serve", &[]);
    let mut c = d.rofl(&["serve"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut to = c.stdin.take().unwrap();
    let mut from = c.stdout.take().unwrap();
    writeln!(to, r#"{{"op":"fresh"}}"#).unwrap();
    let mut b = [0u8; 256];
    let n = from.read(&mut b).unwrap();
    let v: serde_json::Value = serde_json::from_slice(&b[..n]).unwrap();
    writeln!(to, r#"{{"op":"load","session":{},"rofl":"edb(n). n(0). n(Y) :- n(X), Y is X + 1."}}"#, v["session"]).unwrap();
    let n = from.read(&mut b).unwrap();
    assert!(String::from_utf8_lossy(&b[..n]).contains("\"ok\":true"), "{}", String::from_utf8_lossy(&b[..n]));
    writeln!(to, r#"{{"op":"evaluate","session":{}}}"#, v["session"]).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert!(c.try_wait().unwrap().is_none(), "a world with no end is evaluated");
    // (its requests still come: only who reads the answers has gone)
    drop(from);
    let t0 = Instant::now();
    while c.try_wait().unwrap().is_none() {
        if t0.elapsed() > Duration::from_secs(20) {
            let _ = c.kill();
            panic!("the server outlives who reads it");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(to);
}

/// The world has no end, so only a question read before it is evaluated can be told what is wrong with it.
#[test]
fn a_name_the_world_lacks_is_refused_before_it_is_evaluated() {
    let d = Dir::new("name", &[("w.rofl", "n(0).\nn(Y) :- n(X), Y is X + 1.\n")]);
    for (q, says) in [("m(X)", "there is no relation m"), ("n(X, Y)", "n is read with 2 arguments")] {
        let (code, out, err) = d.said(&["ask", q, "w.rofl"]);
        assert!(code == Some(4) && out.contains(says), "{code:?} {out} {err}");
    }
    // a pipe is read once: the question's check leaves it to the evaluation
    let mut c = d.rofl(&["load", "--ask", "y(X)", "/dev/stdin"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(b"x(7). y(X) :- x(X).").unwrap();
    let out = c.wait_with_output().unwrap();
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("X = 7"), "{out:?}");
}

/// What a scan brings is not in the files: a relation of its own is no mistyped name, empty or not.
#[test]
fn an_empty_answer_over_a_scan_is_not_a_name_the_world_lacks() {
    let d = Dir::new("scan", &[("scan.sh", "echo 'word(a).'\n"), ("world.rofl", "scanner(toy, \"sh scan.sh\").\nscan_root(toy, \".\").\n")]);
    for (q, says) in [("word(X)", "X = a"), ("word(b)", "(empty)")] {
        let (code, out, err) = d.said(&["ask", q, "world.rofl"]);
        assert!(code == Some(0) && out.contains(says), "{code:?} {out} {err}");
    }
}
