//! A QUESTION OF A VIEW (`view node_of(E, N).`, no store holds its rows) is answered by solving its rules' bodies
//! over what the world derived: `rofl load --ask` of one said `(empty)` while mesh answered from its rows alone.
use std::process::Command;

fn ask(q: &str) -> String {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/views/views.rofl");
    let boot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../boot.rofl");
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["load", "--ask", q, boot, dir]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn a_view_is_asked_over_the_rows_its_rules_read() {
    assert_eq!(ask("node_of(5, N)"), "N = 6\nN = 7\n\n");
    assert_eq!(ask("node_of(E, 7)"), "E = 5\nE = 6\n\n");
}
