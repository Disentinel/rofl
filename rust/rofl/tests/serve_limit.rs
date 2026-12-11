//! A CALLER'S CLOCK AND HEAP (`rofl serve`, any op's `"limit":{"ms":n,"bytes":n}`): a rule that climbs for ever stops past n
//! milliseconds as at the step budget, the answer says `"stopped":"clock"` and partial, the world's hole is
//! `budget_exhausted` with what it spent in ms; past n bytes held it stops at the memory wall, `"stopped":"heap"`,
//! `memory_exhausted`; and the next request without a limit runs unbounded again.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn a_runaway_stops_at_the_callers_clock_and_says_so() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let (mut inp, mut out) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
    let mut send = |r: Value| -> Value {
        writeln!(inp, "{r}").unwrap();
        let mut line = String::new();
        out.read_line(&mut line).unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["ok"], json!(true), "{r} answered {v}");
        v
    };
    let climb = send(json!({ "op": "fresh" }))["session"].clone();
    send(json!({ "op": "load", "session": climb, "rofl": "n(0).\nn(Y) :- n(X), Y is X + 1.\n" }));
    let t = std::time::Instant::now();
    let v = send(json!({ "op": "evaluate", "session": climb, "limit": { "ms": 300 } }));
    assert!(t.elapsed().as_secs() < 30, "the clock did not stop it: {:?}", t.elapsed());
    assert_eq!(v["stopped"], json!("clock"), "{v}");
    assert_eq!(v["partial"], json!(true), "{v}");
    let hole = send(json!({ "op": "ask", "session": climb, "query": "hole(X, budget_exhausted)" }));
    assert!(hole["rows"].to_string().contains("$adhoc"), "{hole}");
    assert!(hole["shrugs"].to_string().contains("spent(ms, 301, 300)"), "{hole}");

    let heavy = send(json!({ "op": "fresh" }))["session"].clone();
    send(json!({ "op": "load", "session": heavy, "rofl": "n(0).\nn(Y) :- n(X), Y is X + 1.\n" }));
    let v = send(json!({ "op": "evaluate", "session": heavy, "limit": { "bytes": 1 } }));
    assert_eq!(v["stopped"], json!("heap"), "{v}");
    assert_eq!(v["partial"], json!(true), "{v}");
    let hole = send(json!({ "op": "ask", "session": heavy, "query": "hole(X, memory_exhausted)" }));
    assert!(hole["rows"].to_string().contains("$adhoc"), "{hole}");

    let calm = send(json!({ "op": "fresh" }))["session"].clone();
    send(json!({ "op": "load", "session": calm, "rofl": "p(a).\nq(X) :- p(X).\n" }));
    let v = send(json!({ "op": "evaluate", "session": calm }));
    assert!(v.get("stopped").is_none() && v["partial"] == json!(false), "a request without a limit was stopped: {v}");
    let _ = child.kill();
    let _ = child.wait();
}
