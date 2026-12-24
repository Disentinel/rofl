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

/// `view step_in` of the JS model beside `step_in[whatwg]` of the HTML standard's facts: a rule over the facts was
/// unfolded into the view's rules, of another book, matched none, and was dropped (an iframe lost its navigation).
#[test]
fn facts_of_a_views_name_in_another_book_are_read_as_stored() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/views/books.rofl");
    let boot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../boot.rofl");
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["load", "--ask", "reads(P, X)", boot, dir]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "P = 10, X = 11\nP = 10, X = 12\n\n");
}

/// A view of a book other than main asked twice by `rofl ask`: the first run answered it `(empty)`, and where the first
/// solved it over its rows, the kept world of the second held none.
#[test]
fn a_view_asked_again_is_answered_from_the_kept_world() {
    let dir = std::env::temp_dir().join(format!("rofl-view-again-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let world = dir.join("w.rofl");
    std::fs::write(&world, "edb(a). edb(b).\na(1, 2). a(3, 4). b(3).\nview v(X, Y).\nv[g](X, Y) :- a(X, Y), not b(X).\nw(X) :- v[g](X, _).\nimports(main, g). imports(g, main).\n").unwrap();
    let run = |q: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).args(["ask", q]).arg(&world).output().unwrap();
        (String::from_utf8_lossy(&o.stdout).trim().to_string(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let answers = [run("v[g](X, Y)"), run("v[g](X, Y)"), run("v(X, Y)"), run("w(X)")];
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).arg("down").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(answers.each_ref().map(|a| a.0.as_str()), ["X = 1, Y = 2", "X = 1, Y = 2", "X = 1, Y = 2", "X = 1"], "{answers:?}");
    assert!(answers[1].1.contains("answered from the kept world"), "{}", answers[1].1);
}

/// A view's rule edited under a kept world: the view is unfolded into its readers, whose own text the edit leaves as it
/// was, and the kept world went on answering by the rule as it had been.
#[test]
fn a_views_rule_edited_changes_what_its_readers_kept() {
    let dir = std::env::temp_dir().join(format!("rofl-view-edit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let world = dir.join("w.rofl");
    let run = |body: &str| {
        std::fs::write(&world, format!("e(1). e(2). v(2).\nview g(E).\nview h(E).\nh(E) :- {body}.\ng(E) :- h(E).\ns(E) :- g(E), e(E).\n")).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).args(["ask", "s(X)"]).arg(&world).output().unwrap();
        (String::from_utf8_lossy(&o.stdout).trim().to_string(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    assert_eq!(run("e(E)").0, "X = 1\nX = 2");
    let (said, how) = run("e(E), not v(E)");
    assert!(how.contains("by delta"), "{how}");
    assert_eq!(said, "X = 1");
    assert_eq!(run("e(E)").0, "X = 1\nX = 2");
    let _ = std::fs::remove_dir_all(&dir);
}
