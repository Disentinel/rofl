//! WHY A WORLD IS SLOW (`rofl explain`, docs/cli.md): over the points-to world of the page toy, the rule that spends the
//! most is the load rule, named by its file and line, and its rewrite is the one Differential Dataflow's points-to
//! takes: the load joined with the points-to of its base first, keeping the target, the field and the base.
use serde_json::Value;
use std::process::Command;

#[test]
fn the_rule_that_spends_most_is_named_where_written_with_its_rewrite() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/pts/");
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["explain", "--json", &format!("{dir}flow.rofl"), &format!("{dir}facts.rofl")]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let first = &v["rules"][0];
    assert!(first["where"].as_str().unwrap().ends_with("flow.rofl:5"), "{v:#}");
    let hint = first["hint"].as_str().unwrap_or_else(|| panic!("no rewrite: {v:#}"));
    assert!(hint.contains("p_load_pts(T, F, B) :- p_load(T, X, F), pts(X, B)."), "{hint}");
    assert!(hint.contains("pts(T, O) :- p_load_pts(T, F, B), hpts(B, F, O)."), "{hint}");
}
