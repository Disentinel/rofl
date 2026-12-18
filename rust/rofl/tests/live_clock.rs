// A world kept live counts its changes on a clock of so many epochs: past the last it refuses a change in words,
// it does not die (a walk of `explain --scale` took one file at a time and the 256th killed it).

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn a_live_world_past_its_last_epoch_refuses_a_change_and_still_answers() {
    let dir = std::env::temp_dir().join(format!("rofl-live-clock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let rules = dir.join("rules.rofl");
    std::fs::write(&rules, "seen(X) :- item(X).\n").unwrap();
    let facts = dir.join("facts.rofl");
    std::fs::write(&facts, "item(0).\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rofl"))
        .args(["mesh", "--live", "-w", "1", "--world"]).arg(&rules).arg(&facts)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut ask = |r: Value| -> Value {
        writeln!(input, "{r}").unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap_or_else(|_| panic!("the live world answered {line:?} to {r}"))
    };
    let path = facts.display().to_string();
    let mut refused = None;
    for i in 1..300 {
        let a = ask(json!({ "op": "edit", "path": path, "rofl": format!("item({i}).\n") }));
        if a["ok"] != true {
            refused = Some((i, a["error"].as_str().unwrap_or("").to_string()));
            break;
        }
    }
    let (i, why) = refused.expect("300 changes all taken: the clock has more epochs than this test knows");
    assert!(why.contains("start it again"), "refused for another reason: {why}");
    let rows = ask(json!({ "op": "rows", "rel": "seen[main]" }));
    assert!(rows.to_string().contains(&format!("seen[main]({})", i - 1)), "the world after the refusal: {rows}");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}
