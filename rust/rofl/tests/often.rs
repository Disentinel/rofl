// The questions a model says are asked often (`asked_often[fixpointplan]`) are evaluated together, once, by whichever run
// asks first; and a run that finds another evaluating its world answers from that one's rows.

#![cfg(unix)]

use std::process::{Command, Stdio};

struct Dir(std::path::PathBuf);

impl Dir {
    fn new(name: &str, facts: usize) -> Dir {
        let d = std::env::temp_dir().join(format!("rofl-often-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("rules.rofl"), "edb(e).\nimports(main, m). imports(m, main).\nasked_often[fixpointplan](p, m).\nasked_often[fixpointplan](q, m).\nshort_by[fixpointplan](q, m, \"lost[m]($1)\", \"not known\").\np[m](X) :- e(X).\nq[m](X, Y) :- e(X), Y is X + 1.\nlost[m](X) :- e(X), X > 2.\nrare[m](X) :- e(X), X > 1.\n").unwrap();
        std::fs::write(d.join("facts.rofl"), (0..facts).map(|i| format!("e({i}).\n")).collect::<String>()).unwrap();
        Dir(d)
    }

    fn ask(&self, l: &str) -> std::process::Child {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        c.args(["ask", l, "rules.rofl", "facts.rofl"]).current_dir(&self.0).env("HOME", &self.0).env_remove("XDG_CACHE_HOME").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
    }

    fn said(c: std::process::Child) -> (String, String) {
        let o = c.wait_with_output().unwrap();
        (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("down").env("HOME", &self.0).env_remove("XDG_CACHE_HOME").output();
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_first_question_of_another_common_kind_evaluates_nothing() {
    let d = Dir::new("kinds", 5);
    Dir::said(d.ask("p[m](1)"));
    let (out, err) = Dir::said(d.ask("q[m](4, Y)"));
    assert!(out.starts_with("Y = 5\n") && out.contains("NOT KNOWN, 1"), "{out}");
    assert!(err.contains("nothing evaluated"), "{err}");
    // (one nobody named so is still evaluated when it is asked)
    let (out, err) = Dir::said(d.ask("rare[m](X)"));
    assert!(out.starts_with("X = 2\n") && !err.contains("nothing evaluated"), "{out}{err}");
}

#[test]
fn a_question_of_no_common_kind_brings_none_in() {
    let d = Dir::new("rare", 5);
    Dir::said(d.ask("rare[m](X)"));
    let (_, err) = Dir::said(d.ask("p[m](X)"));
    assert!(!err.contains("nothing evaluated"), "{err}");
}

#[test]
fn questions_asked_at_once_evaluate_their_world_once() {
    let d = Dir::new("once", 60_000);
    let asked: Vec<_> = ["p[m](7)", "q[m](7, Y)", "p[m](8)", "q[m](8, Y)"].iter().map(|l| d.ask(l)).collect();
    let said: Vec<_> = asked.into_iter().map(Dir::said).collect();
    assert_eq!(said.iter().map(|(o, _)| o.lines().next().unwrap_or("")).collect::<Vec<_>>(), ["true", "Y = 8", "true", "Y = 9"]);
    assert_eq!(said.iter().filter(|(_, e)| !e.contains("nothing evaluated")).count(), 1, "{said:?}");
}

/// A question by a fact is answered over the rows its model names: of the world kept for another question, evaluating
/// nothing of it, the same after an edit, and said as short where the rows are.
#[test]
fn a_question_by_a_fact_is_answered_over_the_kept_rows() {
    let d = Dir::new("over", 5);
    let rules = std::fs::read_to_string(d.0.join("rules.rofl")).unwrap();
    std::fs::write(d.0.join("rules.rofl"), rules + "imports(main, search). imports(search, m). imports(search, main).\nasked_often[fixpointplan](does, search).\nword[m](X, W) :- e(X), W is X * 2.\n").unwrap();
    // (a file of its own, evaluated alone: the count is of the rows given, and the code is not there)
    std::fs::write(d.0.join("search.rofl"), "imports(search, m). imports(m, main).\nasked_over[fixpointplan](does, search, \"word[m](X, W)\").\nedb(word).\ndoes[search](Q, N, all) :- seek[search](Q), N is count(X : word[m](X, _)).\n").unwrap();
    let ask = |l: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        Dir::said(c.args(["ask", l, "rules.rofl", "search.rofl", "facts.rofl"]).current_dir(&d.0).env("HOME", &d.0).env_remove("XDG_CACHE_HOME").stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap())
    };
    ask("p[m](1)");
    let (out, err) = ask("does[search](\"x\", N, F)");
    assert!(out.starts_with("N = 5, F = all") && err.contains("nothing evaluated"), "{out}{err}");
    std::fs::write(d.0.join("facts.rofl"), "e(1).\ne(2).\n").unwrap();
    for _ in 0..2 {
        let (out, err) = ask("does[search](\"x\", N, F)");
        assert!(out.starts_with("N = 2, F = all"), "{out}{err}");
    }
}
