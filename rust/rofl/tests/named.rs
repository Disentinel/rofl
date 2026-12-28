//! A WORLD KEPT BY NAME (`rofl serve`'s `fresh` with `name`, docs/cli.md): a new process given the same texts raises
//! the world from the rows kept and evaluates nothing (`"by":"kept"`); a question the rows do not answer, a `why`, or a
//! change evaluates it, by delta from what was kept, and the answers are the world's as it now stands.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Serve {
    child: Child,
    inp: ChildStdin,
    out: BufReader<ChildStdout>,
}

impl Serve {
    fn new(cache: &std::path::Path) -> Serve {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").env("XDG_CACHE_HOME", cache)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (inp, out) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
        Serve { child, inp, out }
    }
    fn ask(&mut self, r: Value) -> Value {
        writeln!(self.inp, "{r}").unwrap();
        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["ok"], json!(true), "{r} answered {v}");
        v
    }
    /// A world named `w` given `text`, evaluated: how it was taken.
    fn world(&mut self, text: &str) -> (u64, String) {
        let id = self.ask(json!({ "op": "fresh", "name": "w" }))["session"].as_u64().unwrap();
        self.ask(json!({ "op": "load", "session": id, "rofl": text }));
        let by = self.ask(json!({ "op": "evaluate", "session": id }))["by"].as_str().unwrap().to_string();
        (id, by)
    }
    fn rows(&mut self, id: u64, q: &str) -> Vec<String> {
        let mut r: Vec<String> = self.ask(json!({ "op": "ask", "session": id, "query": q }))["rows"].as_array().unwrap().iter().map(|r| r.to_string()).collect();
        r.sort();
        r
    }
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

const WORLD: &str = "p(a). p(b).\nq(X) :- p(X).\n";

#[test]
fn a_world_kept_by_name_is_raised_unchanged_and_evaluated_on_a_change() {
    let cache = std::env::temp_dir().join(format!("rofl-named-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);

    let mut s = Serve::new(&cache);
    let (id, by) = s.world(WORLD);
    assert_eq!(by, "whole", "the first evaluation");
    assert_eq!(s.rows(id, "q(X)"), [r#"["a"]"#, r#"["b"]"#]);
    drop(s);

    let mut s = Serve::new(&cache);
    let (id, by) = s.world(WORLD);
    assert_eq!(by, "kept", "the same texts in a new process are raised from the rows kept");
    assert_eq!(s.rows(id, "q(X)"), [r#"["a"]"#, r#"["b"]"#], "a derived relation, from the rows");
    assert_eq!(s.rows(id, "p(X)"), [r#"["a"]"#, r#"["b"]"#], "a relation no rule concludes");
    let why = s.ask(json!({ "op": "why", "session": id, "query": "q(a)" }));
    assert!(why["text"].as_str().unwrap().contains("p[main](a)"), "a why evaluates the world raised: {why}");
    s.ask(json!({ "op": "assert", "session": id, "rofl": "p(c)." }));
    assert_eq!(s.rows(id, "q(X)"), [r#"["a"]"#, r#"["b"]"#, r#"["c"]"#], "a change is answered, not the rows kept");
    drop(s);

    let mut s = Serve::new(&cache);
    let (id, by) = s.world("p(a).\nq(X) :- p(X).\n");
    assert_ne!(by, "kept", "other texts are evaluated");
    assert_eq!(s.rows(id, "q(X)"), [r#"["a"]"#]);
    drop(s);

    let mut s = Serve::new(&cache);
    let (id, by) = s.world(WORLD);
    assert_ne!(by, "kept", "the rows kept are of the texts last evaluated under the name");
    s.ask(json!({ "op": "assert", "session": id, "rofl": "p(d)." }));
    assert_eq!(s.rows(id, "q(X)"), [r#"["a"]"#, r#"["b"]"#, r#"["d"]"#]);
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn a_fork_named_of_a_world_not_named_is_kept_and_taken_on() {
    let cache = std::env::temp_dir().join(format!("rofl-named-fork-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    let mut s = Serve::new(&cache);
    let base = s.ask(json!({ "op": "fresh" }))["session"].as_u64().unwrap();
    s.ask(json!({ "op": "load", "session": base, "rofl": WORLD }));
    s.ask(json!({ "op": "evaluate", "session": base }));
    let id = s.ask(json!({ "op": "fork", "session": base, "name": "w" }))["session"].as_u64().unwrap();
    s.ask(json!({ "op": "assert", "session": id, "rofl": "p(c)." }));
    assert_eq!(s.rows(id, "q(X)"), [r#"["a"]"#, r#"["b"]"#, r#"["c"]"#]);
    assert_eq!(s.rows(base, "q(X)"), [r#"["a"]"#, r#"["b"]"#]);
    drop(s);

    let mut s = Serve::new(&cache);
    let (id, by) = s.world(WORLD);
    assert_eq!(by, "delta", "taken on from what the fork kept");
    assert_eq!(s.rows(id, "q(X)"), [r#"["a"]"#, r#"["b"]"#]);
    drop(s);

    // told the same again in another process, it is raised from its rows, and says what it cost as it was evaluated
    let again = |s: &mut Serve| {
        let base = s.ask(json!({ "op": "fresh" }))["session"].as_u64().unwrap();
        s.ask(json!({ "op": "load", "session": base, "rofl": WORLD }));
        let id = s.ask(json!({ "op": "fork", "session": base, "name": "f" }))["session"].as_u64().unwrap();
        s.ask(json!({ "op": "load", "session": id, "rofl": "p(c)." }));
        let e = s.ask(json!({ "op": "evaluate", "session": id }));
        // (opened for a question its rows do not answer, it is kept again)
        s.ask(json!({ "op": "whynot", "session": id, "query": "q(d)" }));
        (e["by"].as_str().unwrap().to_string(), e["steps"].as_i64().unwrap())
    };
    let (first, steps) = again(&mut Serve::new(&cache));
    assert!(first != "kept" && steps > 0, "{first}, {steps} steps");
    for _ in 0..3 {
        assert_eq!(again(&mut Serve::new(&cache)), ("kept".to_string(), steps));
    }
    let _ = std::fs::remove_dir_all(&cache);
}
