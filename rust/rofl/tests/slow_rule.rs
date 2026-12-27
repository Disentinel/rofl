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
    assert!(first["where"].as_str().unwrap().ends_with("flow.rofl:4"), "{v:#}");
    let hint = first["hint"].as_str().unwrap_or_else(|| panic!("no rewrite: {v:#}"));
    assert!(hint.contains("p_store_pts(X, F, O) :- p_store(X, F, S), pts(S, O)."), "{hint}");
    assert!(hint.contains("hpts(B, F, O) :- p_store_pts(X, F, O), pts(X, B)."), "{hint}");
}

/// A WORLD WALLED BY A CARRY (f_reading_ast_ts_above_the_cut_walled_zig): a rule holed by a builtin's fault leaves what
/// it concludes unknown, and the carry of that unknown through its readers spends the budget, rows no premise reads.
/// At the wall the rules come by the steps the budget counted for each, the reader that carried most first, and the
/// rule whose hole began it is named where it is written, with why.
#[test]
fn at_a_wall_the_rules_that_spent_the_budget_come_first_and_the_hole_that_began_it() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/carry/");
    // (mesh's budget counts the facts derived and the unknowns carried: reach's 1 830 come first, then tagged's carry of
    // as many, and past them far's, the widest)
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["explain", "--json", "--budget", "8000", &format!("{dir}carry.rofl"), &format!("{dir}facts.rofl")]).output().unwrap();
    assert_eq!(out.status.code(), Some(3), "{}", String::from_utf8_lossy(&out.stderr));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v["carried"].as_i64().unwrap() * 2 > v["budget"].as_i64().unwrap(), "{v:#}");
    let first = &v["rules"][0];
    assert!(first["where"].as_str().unwrap().ends_with("carry.rofl:9"), "{v:#}");
    assert!(v["rules"].as_array().unwrap().iter().all(|r| r["budget"].as_u64() <= first["budget"].as_u64()), "{v:#}");
    let hole = &v["holes"][0];
    assert!(hole["where"].as_str().unwrap().ends_with("carry.rofl:5"), "{v:#}");
    assert_eq!(hole["hole"], "str_index_error", "{v:#}");
    // (and the answer cut by it says so, and where to look: past the 1 830 steps of reach, which mesh takes first, the
    // carry spends the rest)
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["load", "--budget", "5000", "--ask", "far(X, Y)", &format!("{dir}carry.rofl"), &format!("{dir}facts.rofl")]).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("most of it carrying what a rule's hole (str_index_error) left unknown"), "{said}");
}

/// A RULE READ THROUGH VIEWS IS ONE RULE: the engine unfolds a rule reading a view of two rules twice into four copies,
/// and explain sums them into the rule as written, where it is written, saying how many copies it was made of
/// (vscode/src/vs/base: keyed_put 396 M steps in 9 copies, none of them in the five dearest alone).
#[test]
fn a_rule_unfolded_through_views_is_named_once_with_its_copies() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/views/");
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["explain", "--json", &format!("{dir}views.rofl")]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let first = &v["rules"][0];
    assert!(first["where"].as_str().unwrap().ends_with("views.rofl:11"), "{v:#}");
    assert_eq!(first["copies"], 4, "{v:#}");
    assert!(v["rules"].as_array().unwrap().iter().all(|r| !r["id"].as_str().unwrap().contains("_v")), "{v:#}");
}
