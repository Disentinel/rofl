//! THE NESTING WALL: a rule that wraps a term in itself without end stops the world by name (`nesting_exhausted`, the
//! rule said, exit 5), whatever the workers; a nesting that ends, and a recursion of many rounds, are answered whole. A term
//! deeper than a thread's stack is printed, read and asked for as any other; a rule may not write one, and is told so.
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

const DEEP: usize = 60_000;

/// A term `DEEP` levels deep made by rules in few rounds, one written, and what reads them.
fn deep() -> (String, String) {
    let nested = |n: usize, t: &str| format!("{}{t}{}", "nm(".repeat(n), ")".repeat(n));
    let term = nested(DEEP, "b");
    let rules = format!("p(0, b).\np(M, {}) :- p(N, T), N < 240, M is N + 1.\nlast(T) :- p(240, T).\nsame(X) :- last(X), text(X).\nout(X) :- text(nm(X)), not last(X).\nn(N) :- N is count(X : last(X)).\n", nested(DEEP / 240, "T"));
    (format!("{rules}text({term}).\n"), term)
}

fn run(dir: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(dir).env("ROFL_JOBS", "4").env("XDG_CACHE_HOME", dir).output().unwrap();
    (o.status.code(), String::from_utf8(o.stdout).unwrap(), String::from_utf8_lossy(&o.stderr).chars().take(400).collect())
}

#[test]
fn a_term_deeper_than_a_stack_is_printed_at_every_door() {
    let dir = std::env::temp_dir().join(format!("rofl-deep-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (world, term) = deep();
    std::fs::write(dir.join("w.rofl"), world).unwrap();
    for (args, holds) in [
        (vec!["ask", "last(X)"], &term[..]),
        (vec!["ask", "--json", "same(X)"], &term),
        (vec!["ask", "out(X)"], &term[3..term.len() - 1]),
        (vec!["ask", "n(X)"], "X = 1"),
        (vec!["whynot", "last(nm(c))"], "failed premise: p[main](240,nm(c))"),
        (vec!["excise", "p(0, b)"], &term),
        (vec!["load"], &term),
        (vec!["load", "--ticks", "2"], "writes_to[$kernel]("),
        (vec!["render"], &term[..3 * DEEP]),
        (vec!["render", "--facts"], "text"),
    ] {
        let (code, said, err) = run(&dir, &[&args[..], &["w.rofl"]].concat());
        assert!(code == Some(0) && said.contains(holds), "{args:?}: {code:?} {err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_rule_that_writes_a_term_too_deep_is_refused_in_words() {
    let dir = std::env::temp_dir().join(format!("rofl-deep-rule-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (n, want) in [(900, 0), (8_000, 2), (DEEP, 2)] {
        std::fs::write(dir.join("w.rofl"), format!("p(a).\nq({}X{}) :- p(X).\n", "nm(".repeat(n), ")".repeat(n))).unwrap();
        let (code, _, err) = run(&dir, &["load", "w.rofl"]);
        assert!(code == Some(want) && err.contains("nested over 1000 deep") == (want == 2), "{n}: {code:?} {err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The rows of a server held a list of 64 at most: its JSON is nested deeper than its own reader went.
#[test]
fn a_server_answers_with_deep_terms_and_long_lists() {
    let (world, term) = deep();
    let list = format!("{}nil{}", "c(1, ".repeat(200), ")".repeat(200));
    let ops = [
        json!({ "op": "fresh" }),
        json!({ "op": "load", "session": 1, "rofl": format!("{world}list({list}).\n") }),
        json!({ "op": "evaluate", "session": 1 }),
        json!({ "op": "rows", "session": 1, "rel": "list" }),
        json!({ "op": "rows", "session": 1, "rel": "last" }),
        json!({ "op": "why", "session": 1, "query": format!("same({term})") }),
    ];
    let mut child = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut inp = child.stdin.take().unwrap();
    let asks = std::thread::spawn(move || ops.iter().for_each(|r| writeln!(inp, "{r}").unwrap()));
    let out = child.wait_with_output().unwrap();
    asks.join().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let said: Vec<&str> = text.lines().collect();
    assert!(out.status.success() && said.len() == 6, "{:?}: {} answers", out.status, said.len());
    assert_eq!(said[3].matches(r#""name":"c""#).count(), 200, "{}", said[3]);
    assert!(said[4].contains(&format!(r#"{{"k":"deep","v":"{term}"}}"#)));
    assert!(said[5].contains(r#""ok":true"#) && said[5].contains(&term));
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

/// Ten thousand facts, each a term a level deeper than the last: a question that names none of them writes none of them.
/// Their texts are 200 MB, and with them each of these took 17 to 38 s; the bound is some twenty times what they take.
#[test]
fn a_question_beside_deep_terms_does_not_pay_for_them() {
    let world = "n(0, a).\nn(M, nm(T)) :- n(N, T), N < 10000, M is N + 1.\np(T) :- n(_, T).\nq(1).\nq(2).\nr(X) :- q(X).\n";
    let dir = std::env::temp_dir().join(format!("rofl-deep-beside-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), world).unwrap();
    let t0 = std::time::Instant::now();
    for (args, want) in [(["ask", "hole(X, R)"], "(empty)\n\n"), (["ask", "shrug(X, R, S)"], "(empty)\n\n"), (["excise", "q(1)"], "- q[main](1)\n- r[main](1)\n\n")] {
        let (code, said, err) = run(&dir, &[&args[..], &["w.rofl"]].concat());
        assert!(code == Some(0) && said == want, "{args:?}: {code:?} {} {err}", said.chars().take(200).collect::<String>());
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(t0.elapsed().as_secs() < 30, "{:?}", t0.elapsed());
}
