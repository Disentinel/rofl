//! THE POST (docs/intents.md D3): a world whose caller does not wait sends its wants and goes on; the answers come
//! back by delta whenever they come, and a want in flight is sent once. A node script stands in for a slow program:
//! it answers the edges of a small tree after a pause, and counts its runs.
//! Planted: `post_resends_flying` sends again a want still in flight, and the count is red.
use rofl::adapter::Post;
use rofl::session::Session;
use std::io::{BufRead, Write};
use std::path::Path;
use std::time::{Duration, Instant};

const SLOW: &str = r#"
const fs = require('fs');
const batch = JSON.parse(fs.readFileSync(0, 'utf8'));
fs.appendFileSync(process.argv[2], batch.wants.map(w => w.args.from).join(' ') + '\n');
const edges = { a: ['b', 'c'], b: ['d'] };
setTimeout(() => {
  for (const w of batch.wants) {
    const next = edges[w.args.from] || [];
    for (const y of next) console.log(`next(${w.key}, ${y}).`);
    if (next.length === 0) console.log(`answered(${w.key}).`);
  }
}, 2000);
"#;

fn world(d: &Path) -> String {
    format!(
        "adapter(graph, exec, \"node {} {}\").
capability(next_of, graph, reads).
arg(next_of, 1, from, atom).
answers(next_of, next, 2).
reach(a).
reach(Y) :- next[graph](_, Y).
want next_of(X) :- reach(X).
pending(W) :- want_key(W), not answered(W).
",
        d.join("slow.cjs").display(),
        d.join("runs").display()
    )
}

#[test]
fn a_world_that_does_not_wait_goes_on_and_takes_its_answers_when_they_come() {
    let d = std::env::temp_dir().join(format!("rofl-post-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("slow.cjs"), SLOW).unwrap();
    let runs = || std::fs::read_to_string(d.join("runs")).unwrap_or_default().lines().map(str::to_string).collect::<Vec<_>>();
    let mut s = Session::fresh(1_000_000);
    s.post = Some(Post::default());
    s.load(&world(&d), None).unwrap();
    let t0 = Instant::now();
    s.evaluate().unwrap();
    assert!(t0.elapsed() < Duration::from_millis(1500), "the evaluation did not wait for the program: {:?}", t0.elapsed());
    assert!(s.holds("pending($want(next_of, a))").unwrap(), "a want in flight is pending");
    s.evaluate().unwrap();
    assert_eq!(s.collect(None).unwrap(), 0, "nothing has come back yet");
    let deadline = Instant::now() + Duration::from_secs(30);
    while s.post.as_ref().unwrap().flying() > 0 && Instant::now() < deadline {
        s.collect(Some(Duration::from_secs(2))).unwrap();
    }
    for n in ["a", "b", "c", "d"] {
        assert!(s.holds(&format!("reach({n})")).unwrap(), "reach({n}) {:?}", runs());
    }
    assert!(s.ask("pending(W)").unwrap().rows.is_empty(), "nothing is pending");
    assert_eq!(runs(), vec!["a", "b c", "d"], "a want in flight is sent once, a batch a round");
    std::fs::remove_dir_all(&d).ok();
}

/// The same world behind `rofl serve`, asked over its pipe: an `evaluate` that does not wait answers with the want in
/// flight, `inbox` loads what came, and an `evaluate` that waits ends with nothing in flight.
#[test]
fn a_served_world_does_not_wait_and_its_inbox_brings_the_answers() {
    let d = std::env::temp_dir().join(format!("rofl-post-served-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("slow.cjs"), SLOW).unwrap();
    let mut kid = std::process::Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    let (mut to, mut from) = (kid.stdin.take().unwrap(), std::io::BufReader::new(kid.stdout.take().unwrap()));
    let mut ask = |r: serde_json::Value| -> serde_json::Value {
        writeln!(to, "{r}").unwrap();
        let mut line = String::new();
        from.read_line(&mut line).unwrap();
        let v: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["ok"], true, "{r}: {v}");
        v
    };
    use serde_json::json;
    for waits in [false, true] {
        std::fs::write(d.join("runs"), "").unwrap();
        let s = ask(json!({"op": "fresh"}))["session"].clone();
        ask(json!({"op": "load", "session": s, "rofl": world(&d)}));
        let t0 = Instant::now();
        let v = ask(json!({"op": "evaluate", "session": s, "wait": false}));
        assert!(t0.elapsed() < Duration::from_millis(1500), "it did not wait for the program: {:?}", t0.elapsed());
        assert_eq!(v["flying"], 1, "{v}");
        assert_eq!(ask(json!({"op": "ask", "session": s, "query": "pending(W)"}))["rows"].as_array().unwrap().len(), 1, "a want in flight is pending");
        if waits {
            assert_eq!(ask(json!({"op": "evaluate", "session": s}))["flying"], 0);
        } else {
            assert_eq!(ask(json!({"op": "inbox", "session": s}))["loaded"], 0, "nothing has come back yet");
            let v = ask(json!({"op": "inbox", "session": s, "waitMs": 20000}));
            assert!(v["loaded"].as_u64().unwrap() > 0, "{v}");
            assert_eq!(v["flying"], 2, "what the answer led to is asked: {v}");
            // a change while wants fly neither sends them again nor loses them
            ask(json!({"op": "assert", "session": s, "rofl": "reach(b)."}));
            let deadline = Instant::now() + Duration::from_secs(30);
            while ask(json!({"op": "inbox", "session": s, "waitMs": 5000}))["flying"] != 0 && Instant::now() < deadline {}
        }
        assert_eq!(ask(json!({"op": "ask", "session": s, "query": "reach(X)"}))["rows"].as_array().unwrap().len(), 4);
        assert!(ask(json!({"op": "ask", "session": s, "query": "pending(W)"}))["rows"].as_array().unwrap().is_empty(), "nothing is pending");
        let runs = std::fs::read_to_string(d.join("runs")).unwrap();
        assert_eq!(runs.lines().collect::<Vec<_>>(), ["a", "b c", "d"], "a want in flight is sent once, a batch a round");
    }
    drop(to);
    kid.wait().unwrap();
    std::fs::remove_dir_all(&d).ok();
}
