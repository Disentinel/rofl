//! `why`, `whynot` and `excise` through the two binaries, held to `Session`.
//!
//! The text itself is pinned against the reference in `explain.rs` and, over
//! every world the tree loads, by `scripts/whycheck.ts`. What is left to show
//! here is that `rofl serve` and `rofl load` carry that text unchanged, and
//! that their contracts — the JSON fields, the error shape, the order of the
//! answers, the dump they replace, the exit code — are what they say.

use rofl::engine::WhynotBounds;
use rofl::session::Session;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const W: &str = r#"
edb(calls).
edb(down).
calls(a, b).
calls(b, c).
down(c).
reaches(A, B) :- calls(A, B).
reaches(A, C) :- reaches(A, B), calls(B, C).
live(X) :- reaches(_, X), not down(X).
"#;

fn world() -> Session {
    let mut s = Session::fresh(1_000_000);
    s.load(W, None).expect("load");
    s.evaluate().expect("evaluate");
    s
}

fn serve(reqs: &[Value]) -> Vec<Value> {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("rofl serve");
    let mut i = c.stdin.take().unwrap();
    for r in reqs {
        writeln!(i, "{r}").unwrap();
    }
    drop(i);
    let out: Vec<Value> = BufReader::new(c.stdout.take().unwrap())
        .lines()
        .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
        .collect();
    c.wait().unwrap();
    out
}

#[test]
fn serve_answers_in_the_sessions_own_text() {
    let mut s = world();
    let q = |op: &str, query: &str| json!({ "op": op, "session": 1, "query": query });
    let a = serve(&[
        json!({ "op": "fresh", "budget": 1_000_000 }),
        json!({ "op": "load", "session": 1, "rofl": W }),
        json!({ "op": "evaluate", "session": 1 }),
        q("why", "reaches(a, c)"),
        q("why", "reaches(c, a)"),
        q("whynot", "reaches(c, a)"),
        json!({ "op": "whynot", "session": 1, "query": "reaches(c, a)", "depth": 1 }),
        q("whynot", "reaches(a, c)"),
        q("excise", "calls(a, b)"),
        q("excise", "reaches(a, c)"),
        json!({ "op": "why", "session": 1 }),
    ]);
    assert!(a[..3].iter().all(|v| v["ok"] == json!(true)), "{a:?}");
    assert_eq!(a[3], json!({ "ok": true, "id": null, "text": s.why("reaches(a, c)").unwrap() }));
    // a fact that does not hold is the protocol's error, carrying the text
    assert_eq!(a[4], json!({ "ok": false, "id": null, "error": s.why("reaches(c, a)").unwrap_err() }));
    let (h, t) = s.whynot("reaches(c, a)", &WhynotBounds::default()).unwrap();
    assert_eq!(a[5], json!({ "ok": true, "id": null, "holds": h, "text": t }));
    let (_, t1) = s.whynot("reaches(c, a)", &WhynotBounds { max_depth: 1, max_nodes: 64, all: false }).unwrap();
    assert_eq!(a[6]["text"], json!(t1));
    assert_ne!(t1, t, "depth reached the engine");
    assert_eq!(a[7]["holds"], json!(true));
    let (removed, added) = s.excise("calls(a, b)").unwrap();
    assert_eq!(a[8], json!({ "ok": true, "id": null, "removed": removed, "added": added, "partial": false }));
    assert!(!removed.is_empty());
    assert_eq!(a[9], json!({ "ok": false, "id": null, "error": "reaches[main](a,c) is not a base fact" }));
    assert_eq!(a[10], json!({ "ok": false, "id": null, "error": "why needs `query`" }));
}

fn load(args: &[&str]) -> (String, i32) {
    run("load", args)
}

/// `rofl VERB ARGS... W.rofl`.
fn run(verb: &str, args: &[&str]) -> (String, i32) {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("rofl-why-bins-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join(format!("w{n}.rofl"));
    std::fs::write(&f, W).unwrap();
    // a cache of its own, so each run computes (a verb keeps its world by itself, docs/cli.md)
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).arg(verb)
        .env("XDG_CACHE_HOME", dir.join(format!("cache{n}")))
        .args(args)
        .arg(&f)
        .output()
        .expect("rofl load");
    (String::from_utf8(o.stdout).unwrap(), o.status.code().unwrap())
}

#[test]
fn load_prints_the_answers_in_flag_order_instead_of_the_state() {
    let mut s = world();
    let (out, code) = load(&["--budget", "1000000", "--why", "reaches(a, c)", "--whynot", "live(c)", "--excise", "calls(a, b)"]);
    let (removed, added) = s.excise("calls(a, b)").unwrap();
    let ex: Vec<String> = removed.iter().map(|k| format!("- {k}")).chain(added.iter().map(|k| format!("+ {k}"))).collect();
    let want = format!(
        "{}\n\n{}\n\n{}\n\n",
        s.why("reaches(a, c)").unwrap(),
        s.whynot("live(c)", &WhynotBounds::default()).unwrap().1,
        ex.join("\n")
    );
    assert_eq!(out, want);
    assert_eq!(code, 0);
}

#[test]
fn load_keeps_the_state_without_a_question_and_with_state() {
    // the state is mesh's rows, a fact a line (owner, 2026-12-06)
    let (state, code) = load(&["--budget", "1000000"]);
    assert_eq!(code, 0);
    assert!(state.lines().any(|l| l == "reaches[main](a,c)") && !state.contains("support="), "{state}");
    let (out, _) = load(&["--budget", "1000000", "--state", "--why", "calls(a, b)"]);
    assert_eq!(out, format!("{state}calls[main](a,b) [axiom]\n\n"));
}

#[test]
fn load_prints_a_refusal_as_the_answer_and_exits_four() {
    let mut s = world();
    let (out, code) = load(&["--why", "reaches(c, a)", "--excise", "reaches(a, c)", "--whynot", "reaches(a, c)"]);
    assert_eq!(
        out,
        format!(
            "{}\n\nerror: reaches[main](a,c) is not a base fact\n\nreaches(a, c) holds; nothing to demonstrate\n\n",
            s.why("reaches(c, a)").unwrap_err()
        )
    );
    assert_eq!(code, 4);
    // what an excise brings into being is printed too
    assert_eq!(load(&["--excise", "down(c)"]), ("- down[main](c)\n+ live[main](c)\n\n".into(), 0));
}

/// THE BOUNDS AS THE REFERENCE TAKES THEM: below 1 is 1 (`Math.max`), and a
/// value that is not an integer is refused rather than replaced by the
/// default. `all` prints every member, as `why all`.
#[test]
fn serve_clamps_whynot_bounds_and_refuses_a_bound_that_is_not_an_integer() {
    let mut s = world();
    let wn = |depth: Value, nodes: Value| json!({ "op": "whynot", "session": 1, "query": "reaches(c, a)", "depth": depth, "nodes": nodes });
    let a = serve(&[
        json!({ "op": "fresh", "budget": 1_000_000 }),
        json!({ "op": "load", "session": 1, "rofl": W }),
        wn(json!(-3), json!(-1)),
        wn(json!(1), json!(1)),
        wn(json!("3"), Value::Null),
        wn(json!(2.5), Value::Null),
        wn(Value::Null, json!(true)),
        json!({ "op": "why", "session": 1, "query": "reaches(a, c)", "all": true }),
        // JSON has one number type: a whole number written as a float is
        // the integer the reference reads, and one past i64 saturates
        wn(json!(1.0), json!(1e0)),
        wn(json!(1e3), json!(18446744073709551615u64)),
        json!({ "op": "why", "session": 1, "query": "reaches(a, c)", "all": "yes" }),
        json!({ "op": "why", "session": 1, "query": "reaches(a, c)", "all": 1 }),
        json!({ "op": "why", "session": 1, "query": "reaches(a, c)", "all": null }),
    ]);
    let (_, one) = s.whynot("reaches(c, a)", &WhynotBounds { max_depth: 1, max_nodes: 1, all: false }).unwrap();
    assert_eq!(a[2]["text"], json!(one), "{a:?}");
    assert_eq!(a[3]["text"], json!(one));
    assert_eq!(a[4], json!({ "ok": false, "id": null, "error": "whynot `depth` takes an integer, not \"3\"" }));
    assert_eq!(a[5], json!({ "ok": false, "id": null, "error": "whynot `depth` takes an integer, not 2.5" }));
    assert_eq!(a[6], json!({ "ok": false, "id": null, "error": "whynot `nodes` takes an integer, not true" }));
    assert_eq!(a[7]["text"], json!(s.why_all("reaches(a, c)").unwrap()));
    assert_eq!(a[8]["text"], json!(one));
    let (_, big) = s.whynot("reaches(c, a)", &WhynotBounds { max_depth: 1000, max_nodes: i64::MAX as usize, all: false }).unwrap();
    assert_eq!(a[9]["text"], json!(big), "{a:?}");
    assert_eq!(a[10], json!({ "ok": false, "id": null, "error": "why `all` takes true or false, not \"yes\"" }));
    assert_eq!(a[11], json!({ "ok": false, "id": null, "error": "why `all` takes true or false, not 1" }));
    assert_eq!(a[12]["text"], json!(s.why("reaches(a, c)").unwrap()));
}

/// `--depth` and `--nodes` bound every `--whynot` of the run, clamped as the
/// protocol's fields are; one that is not an integer stops the run.
#[test]
fn load_bounds_every_whynot_and_refuses_a_bound_that_is_not_an_integer() {
    let mut s = world();
    let (_, one) = s.whynot("reaches(c, a)", &WhynotBounds { max_depth: 1, max_nodes: 2, all: false }).unwrap();
    let (out, code) = load(&["--depth", "-4", "--nodes", "2", "--whynot", "reaches(c, a)", "--why-all", "calls(a, b)"]);
    assert_eq!((out, code), (format!("{one}\n\ncalls[main](a,b) [axiom]\n\n"), 0));
    let (out, code) = load(&["--depth", "2.5", "--whynot", "reaches(c, a)"]);
    assert_eq!((out.as_str(), code), ("", 1));
}

/// EVERY NUMERIC FLAG FAILS THE SAME WAY: exit 1 naming the flag, never a
/// panic (exit 101) and never a default.
#[test]
fn load_refuses_a_numeric_flag_that_does_not_parse() {
    for (flag, v) in [("--ticks", "x"), ("--ticks", "-1"), ("--budget", "1e6"), ("--retain", "-1"),
                      ("--retain", "99999999999"), ("--space", "abc"), ("--space", "0"), ("--nodes", "2.5")] {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("load").args([flag, v, "nowhere.rofl"]).output().expect("rofl load");
        let err = String::from_utf8(o.stderr).unwrap();
        assert_eq!(o.status.code(), Some(1), "{flag} {v}: {err}");
        assert!(err.starts_with(&format!("{flag} takes ")) && err.contains(&format!("{v:?}")), "{flag} {v}: {err}");
    }
}

/// A QUESTION VERB IS `rofl load` WITH THAT ONE QUESTION (docs/cli.md): the same text, the same exit code; an ask in
/// the REPL's words; `--json` in the protocol's shapes; a world the budget cut answers with exit 5.
#[test]
fn the_question_verbs_answer_as_load_does() {
    let mut s = world();
    assert_eq!(run("why", &["reaches(a, c)"]), load(&["--why", "reaches(a, c)"]));
    assert_eq!(run("why", &["--all", "reaches(a, c)"]), load(&["--why-all", "reaches(a, c)"]));
    assert_eq!(run("whynot", &["reaches(c, a)", "--depth", "1"]), load(&["--depth", "1", "--whynot", "reaches(c, a)"]));
    assert_eq!(run("whynot", &["--all", "reaches(c, a)"]), load(&["--whynot-all", "reaches(c, a)"]));
    assert_ne!(run("whynot", &["--all", "reaches(c, a)"]), run("whynot", &["reaches(c, a)"]));
    assert_eq!(run("excise", &["down(c)"]), ("- down[main](c)\n+ live[main](c)\n\n".into(), 0));
    assert_eq!(run("why", &["reaches(c, a)"]).1, 4);
    assert_eq!(run("ask", &["reaches(a, X)"]), ("X = b\nX = c\n\n".into(), 0));
    assert_eq!(run("ask", &["reaches(c, X)"]), ("(empty)\n\n".into(), 0));
    assert_eq!(run("ask", &["reaches(a, c)"]), ("true\n\n".into(), 0));
    let (out, code) = run("why", &["reaches(a, c)", "--json"]);
    assert_eq!((serde_json::from_str::<Value>(&out).unwrap(), code), (json!({ "ok": true, "partial": false, "text": s.why("reaches(a, c)").unwrap() }), 0));
    let (out, code) = run("ask", &["reaches(a, X)", "--json"]);
    let a: Value = serde_json::from_str(&out).unwrap();
    assert_eq!((a["rows"].clone(), a["vars"].clone(), code), (json!([["b"], ["c"]]), json!(["X"]), 0));
    let (out, code) = run("whynot", &["reaches(c, a)", "--json"]);
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["holds"], json!(false));
    assert_eq!(code, 0);
    let (out, code) = run("excise", &["reaches(a, c)", "--json"]);
    assert_eq!((serde_json::from_str::<Value>(&out).unwrap(), code), (json!({ "ok": false, "error": "reaches[main](a,c) is not a base fact" }), 4));
    assert_eq!(run("why", &["reaches(a, c)", "--budget", "2"]).1, 5);
    assert_eq!(load(&["--budget", "3"]).1, 0, "a dump of a cut world is whole: its holes are in it");
    assert_eq!(Command::new(env!("CARGO_BIN_EXE_rofl")).arg("why").output().unwrap().status.code(), Some(1));
}

/// `--sarif`: the rows of every ask of the run as the results of one SARIF 2.1.0 log, a rule per relation asked; a
/// question other than an ask is refused (exit 1).
#[test]
fn sarif_writes_the_rows_of_the_asks_as_one_log() {
    let (out, code) = run("ask", &["reaches(a, X)", "--sarif"]);
    let log: Value = serde_json::from_str(&out).unwrap();
    assert_eq!((log["version"].clone(), code), (json!("2.1.0"), 0));
    let r = &log["runs"][0];
    assert_eq!(r["tool"]["driver"]["rules"][0]["id"], json!("reaches"));
    let said: Vec<&str> = r["results"].as_array().unwrap().iter().map(|x| x["message"]["text"].as_str().unwrap()).collect();
    assert_eq!(said, ["reaches: X = b", "reaches: X = c"]);
    assert_eq!(run("why", &["reaches(a, c)", "--sarif"]).1, 1);
}

/// A question verb over a world whose sums are stratified by their data answers it: the rounds that settle the cells
/// run in the verb's own process (before, its live world declined them as rounds of processes of their own).
#[test]
fn a_verb_answers_a_world_stratified_by_its_data() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = std::env::temp_dir().join(format!("rofl-why-bins-ds-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("chain.rofl");
    let mut w = String::from("edb(seed). edb(sum_head). edb(in_range).\nseed(c0, 1).\nval(C, V) :- seed(C, V).\nval(N, V) :- sum_head(N, I), V is sum(X ; C : in_range(I, C), val(C, X)).\n");
    for k in 1..=3 {
        w.push_str(&format!("sum_head(c{k}, r{k}). in_range(r{k}, c{}). in_range(r{k}, c0).\n", k - 1));
    }
    std::fs::write(&f, w).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl"))
        .args(["ask", "val(c3, V)"])
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .arg(root.join("boot.rofl"))
        .arg(&f)
        .output()
        .expect("rofl ask");
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(String::from_utf8(o.stdout).unwrap().trim(), "V = 3");
}

/// A bare name is [main]'s: a relation with rules only in one other book is named by `whynot`, not read as a
/// statement about another relation (w_whynot_of_a_bare_name_reads_main).
#[test]
fn whynot_of_a_bare_name_held_in_another_book_names_the_book() {
    let dir = std::env::temp_dir().join(format!("rofl-bare-name-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("w.rofl");
    std::fs::write(&f, "e[code](a, b).\ncalls[code](X, Y) :- e[code](X, Y).\n").unwrap();
    let ask = |q: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["whynot", q]).arg(&f).env("XDG_CACHE_HOME", dir.join("cache")).output().unwrap();
        String::from_utf8(o.stdout).unwrap()
    };
    let said = ask("calls(a, c)");
    assert!(said.contains("calls[code]") && said.contains("a bare name is [main]'s"), "{said}");
    assert!(ask("calls[code](a, c)").contains("failed premise"), "an explicit book is asked as it was");
}

/// `rofl why --summary` says a proof as the source lines it touches, in order, and counts its negations
/// (w_au_why_for_a_reviewer).
#[test]
fn why_summary_says_the_source_lines_the_proof_touches() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = std::env::temp_dir().join(format!("rofl-why-summary-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(root.join("examples/vscode"))
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .args(["why", "--summary", r#"side_effect_value(n6ce3b3e159e9764b_mbhpkrske2b34, process, "git")"#, "@js", "side-effects.rofl", "../checks/vscode-mini-facts.rofl"])
        .output().unwrap();
    let out = String::from_utf8(o.stdout).unwrap();
    assert!(out.contains("touches 2 source lines") && out.contains("mini/node/main.ts:19  execFile('git', ['status']);"), "{out}");
    assert!(out.lines().count() < 8, "a summary, not the proof: {out}");
}
