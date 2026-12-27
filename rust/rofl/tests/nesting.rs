//! THE NESTING WALL: a rule that wraps a term in itself without end stops the world by name (`nesting_exhausted`, the
//! rule said, exit 5), whatever the workers; a nesting that ends, and a recursion of many rounds, are answered whole.
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

fn ask(name: &str, world: &str, q: &str, jobs: &str) -> (Option<i32>, String) {
    let dir = std::env::temp_dir().join(format!("rofl-nesting-{}-{name}-{jobs}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), world).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", q, "w.rofl"]).current_dir(&dir).env("ROFL_JOBS", jobs).env("XDG_CACHE_HOME", &dir).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn an_endless_nesting_is_stopped_by_name() {
    let two = "t(a, b).\nu(X) :- t(X, _).\njobs(X, Y) :- t(X, Y).\njobs(nm(T), nm(U)) :- jobs(T, U).\n";
    let list = "t(a).\nl(nil) :- t(a).\nl(c(X, L)) :- l(L), t(X).\n";
    for (name, world, q, rule) in [("two", two, "jobs(a, b)", "jobs[main](nm(?T),nm(?U))"), ("list", list, "l(nil)", "l[main](c(?X,?L))")] {
        for jobs in ["1", "4"] {
            let (code, said) = ask(name, world, q, jobs);
            assert_eq!(code, Some(5), "{said}");
            assert!(said.contains("\ntrue\n") && said.contains("nesting wall") && said.contains(rule), "{said}");
        }
    }
    // a question that does not read it is answered whole
    assert_eq!(ask("aside", two, "u(X)", "4"), (Some(0), "X = a\n\n".into()));
}

#[test]
fn a_nesting_that_ends_is_whole() {
    let world = "p(0, a).\np(M, nm(T)) :- p(N, T), N < 9000, M is N + 1.\np(M, a) :- p(N, T), N >= 9000, N < 30000, M is N + 1.\ntop(N) :- p(N, a), N > 29999.\n";
    assert_eq!(ask("ends", world, "top(X)", "4"), (Some(0), "X = 30000\n\n".into()));
}

#[test]
fn a_server_says_the_nesting_and_goes_on() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut inp = child.stdin.take().unwrap();
    for r in [
        json!({ "op": "fresh" }),
        json!({ "op": "load", "session": 1, "rofl": "p(a).\np(nm(T)) :- p(T).\n" }),
        json!({ "op": "evaluate", "session": 1 }),
        json!({ "op": "fresh" }),
        json!({ "op": "load", "session": 2, "rofl": "p(a).\nq(X) :- p(X).\n" }),
        json!({ "op": "evaluate", "session": 2 }),
    ] {
        writeln!(inp, "{r}").unwrap();
    }
    drop(inp);
    let out = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    let said: Vec<Value> = out.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!((&said[2]["stopped"], &said[2]["partial"]), (&json!("nesting"), &json!(true)), "{out}");
    assert!(said[5].get("stopped").is_none() && said[5]["partial"] == json!(false), "{out}");
}
