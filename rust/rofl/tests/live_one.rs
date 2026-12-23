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

struct Home(std::path::PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let d = std::env::temp_dir().join(format!("rofl-live-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Home(d)
    }
    /// A project of its own: a world file and what it loads, `n` items.
    fn project(&self, name: &str, n: usize) -> std::path::PathBuf {
        let d = self.0.join(name);
        std::fs::create_dir_all(d.join(".rofl")).unwrap();
        std::fs::write(d.join(".rofl/world.rofl"), "loads(\"rules.rofl\").\nloads(\"facts.rofl\").\n").unwrap();
        std::fs::write(d.join(".rofl/rules.rofl"), "p(X) :- item(X).\nq(X) :- item(X).\n").unwrap();
        std::fs::write(d.join(".rofl/facts.rofl"), (0..n).map(|i| format!("item({name}_{i}).\n")).collect::<String>()).unwrap();
        d
    }
    fn rofl(&self, dir: &std::path::Path, args: &[&str]) -> (String, String) {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(dir).env("HOME", &self.0).env_remove("XDG_CACHE_HOME").stdin(Stdio::null()).output().unwrap();
        (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    }
    /// The cache's files with this ending.
    fn cached(&self, end: &str) -> Vec<std::path::PathBuf> {
        std::fs::read_dir(self.0.join(".cache/rofl/worlds")).unwrap().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(end)).collect()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        self.rofl(&self.0, &["down"]);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_projects_first_question_leaves_its_world_live_and_every_next_one_meets_it() {
    let h = Home::new("project");
    // (more facts than the rules they share: another project's world is no neighbour to take on)
    let (a, b) = (h.project("a", 40), h.project("b", 40));
    let (out, err) = h.rofl(&a, &["ask", "p(X)"]);
    assert!(out.contains("X = a_7\n") && err.contains("to stay live"), "{out}{err}");
    // another relation, and the project's files named one by one: the same world, nothing evaluated
    for args in [&["ask", "q(X)"][..], &["ask", "q(X)", ".rofl/rules.rofl", ".rofl/facts.rofl"]] {
        let (out, err) = h.rofl(&a, args);
        // (files named without a library or a world are the project's with those beside them, already in it)
        assert!(out.contains("X = a_7\n") && !err.contains("evaluated") && !err.contains("live"), "{args:?} {out}{err}");
    }
    // a second project has a live world of its own, and the first keeps its files
    let (out, err) = h.rofl(&b, &["ask", "p(X)"]);
    assert!(out.contains("X = b_7\n") && !out.contains("a_7") && err.contains("to stay live") && !err.contains("come and gone"), "{out}{err}");
    let (out, err) = h.rofl(&a, &["ask", "p(X)"]);
    assert!(out.contains("X = a_7\n") && !out.contains("b_7") && err.is_empty(), "{out}{err}");
    assert_eq!(h.cached(".live").len(), 2);
}

#[test]
fn a_live_world_no_question_comes_to_is_kept_on_disk() {
    let h = Home::new("idle");
    let a = h.project("a", 40);
    let (asked, _) = h.rofl(&a, &["ask", "p(X)"]);
    let sock = h.cached(".live").remove(0);
    let note = std::fs::read(format!("{}.note", sock.display())).unwrap();
    h.rofl(&a, &["down"]);
    assert!(h.cached(".mesh").is_empty() && h.cached(".note").is_empty());
    // the same world, live for a second
    std::fs::write(format!("{}.note", sock.display()), note).unwrap();
    let w = a.join(".rofl");
    let ended = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "--live", "-w", "2", "--idle", "1", "--socket"]).arg(&sock).arg("--world")
        .args(["rules.rofl", "facts.rofl", "world.rofl"].map(|f| w.join(f))).env("HOME", &h.0).env_remove("XDG_CACHE_HOME").stdin(Stdio::null()).stderr(Stdio::null()).status().unwrap();
    assert!(ended.success() && h.cached(".mesh").len() == 1 && h.cached(".note").is_empty());
    for (q, want) in [("p(X)", asked.clone()), ("q(X)", asked)] {
        let (out, err) = h.rofl(&a, &["ask", q]);
        assert!(out == want && err.contains("answered from the kept world"), "{q}: {out}{err}");
    }
}

#[test]
fn a_live_world_told_to_end_while_it_reads_its_files_ends() {
    use std::io::Write;
    let h = Home::new("close");
    let w = h.project("a", 40).join(".rofl");
    // (each file of rules read alone is an evaluation inside the live world's own)
    let rules: Vec<_> = (0..60).map(|i| {
        let f = w.join(format!("r{i}.rofl"));
        std::fs::write(&f, format!("r{i}(X) :- item(X).\nr{i}(X) :- p(X), q(X).\n")).unwrap();
        f
    }).collect();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "--live", "-w", "2", "--world"]).arg(w.join("facts.rofl")).arg(w.join("rules.rofl")).args(rules)
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(b"{\"op\":\"close\"}\n").unwrap();
    let t = std::time::Instant::now();
    while c.try_wait().unwrap().is_none() {
        if t.elapsed().as_secs() > 30 {
            let _ = c.kill();
            panic!("the live world was told to end and still stands");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
