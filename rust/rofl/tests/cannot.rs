//! AN EMPTY ANSWER THAT COULD NOT HAVE BEEN ANOTHER IS REFUSED (docs/cli.md, exit 4): a name nothing concludes, holds or
//! declares, a number of arguments or a book the relation does not have, asked or read by a rule the question comes to.
//! A relation that is there and empty still answers `(empty)`.
use std::process::Command;

const WORLD: &str = r#"
edb(waits).
resolves(c1, f1). callee(c1, a1). said[book]("a, (b", x).
ok(F, A)    :- resolves(C, F), callee(C, A).
typo(F, A)  :- resolvez(C, F), callee(C, A).
deep(F)     :- typo(F, _).
width(F)    :- resolves(C, F, X), callee(C, X).
ledger(X)   :- said[main](X, _).
swapped(F, A) :- resolves(F, C), callee(C, A).
either(F)   :- typo(F, _).
either(F)   :- resolves(_, F), waits(F).
unless(F)   :- resolves(none, F), not resolvez(F, F).
counted(N)  :- N is count(F : resolvez(_, F)), N > 0.
round(X)    :- round(X).
tree up(P, C) closure within.
"#;

fn ask(files: &[&str], q: &str, more: &[&str]) -> (String, i32) {
    let dir = std::env::temp_dir().join(format!("rofl-cannot-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), WORLD).unwrap();
    std::fs::write(dir.join("data.rofl"), "resolvez(c1, f1).\nsaid(\"a\", b).\n").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache"))
        .arg("ask").arg(q).args(more).args(files).output().unwrap();
    (String::from_utf8(o.stdout).unwrap(), o.status.code().unwrap())
}

fn refused(q: &str, says: &[&str]) {
    let (t, code) = ask(&["w.rofl"], q, &[]);
    assert_eq!(code, 4, "{q}: {t}");
    for s in says { assert!(t.contains(s), "{q} does not say `{s}`: {t}"); }
}

#[test]
fn a_question_that_names_nothing_is_refused_and_says_why() {
    refused("resolvs(A, B)", &["there is no relation resolvs", "the nearest: resolves(_, _)"]);
    refused("resolves(A)", &["resolves is read with 1 argument: it is resolves(_, _)"]);
    refused("ok[code](A, B)", &["ok is not in the book [code]: it is ok(F, A)"]);
    refused("typo(F, A)", &["there is no relation resolvez", "read by typo(F, A) :- resolvez(C, F), callee(C, A).", "w.rofl"]);
    refused("deep(F)", &["there is no relation resolvez", "read by typo"]);
    refused("width(F)", &["resolves is read with 3 arguments: it is resolves(_, _)"]);
    refused("ledger(X)", &["said is not in the book [main]: it is said[book](_, _)"]);
    refused("round(X)", &["round can hold nothing"]);
    let (t, code) = ask(&["w.rofl"], "resolvs(A, B)", &["--json"]);
    assert_eq!((serde_json::from_str::<serde_json::Value>(&t).unwrap()["ok"].as_bool(), code), (Some(false), 4));
}

#[test]
fn an_empty_answer_that_could_have_been_another_is_empty() {
    for q in ["resolves(zz, X)", "resolves[main](zz, X)", "said(zz, X)", "waits(X)", "swapped(F, A)", "either(F)", "unless(F)", "counted(N)", "within(A, B)", "concludes(R, zz)"] {
        assert_eq!(ask(&["w.rofl"], q, &[]), ("(empty)\n\n".to_string(), 0), "{q}");
    }
    // (another file has what the first lacks)
    assert_eq!(ask(&["w.rofl", "data.rofl"], "deep(zz)", &[]), ("(empty)\n\n".to_string(), 0));
    assert_eq!(ask(&["w.rofl", "data.rofl"], "ledger(zz)", &[]), ("(empty)\n\n".to_string(), 0));
}

#[test]
fn a_question_over_the_profile_is_answered() {
    // the profile's relations are written by the evaluation: no rule, fact or edb of the files has them
    let dir = std::env::temp_dir().join(format!("rofl-cannot-profile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("p.rofl"), "e(1, 2). e(2, 3).\np(X, Z) :- e(X, Y), e(Y, Z).\nwide(K, W) :- width[profile](R, K, W), concludes(R, p).\n").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).args(["ask", "wide(K, W)", "p.rofl"]).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stdout));
}

#[test]
fn a_notebook_reads_the_pictures_library_of_a_name_two_domains_have() {
    // "@graph" of a front matter is cs/hci/visual/graph, and cs/software/code/graph is another library
    let dir = std::env::temp_dir().join(format!("rofl-cannot-graph-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("g.rofl.md"), "---\nreads:\n  - \"@graph\"\n---\n\n```datalog\nq(1).\n```\n").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).args(["render", "--out", ".", "g.rofl.md"]).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
}
