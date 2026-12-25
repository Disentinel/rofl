//! ONE UNKNOWN IN A WORLD costs only what reads it (mesh/ask.rs, `shrugs`): a question is answered from the rows, with
//! the unknowns that name its relation, the rule that made it is said by its place, and no world is raised live for an
//! edit it would decline.
use std::process::Command;

const RULES: &str = "edb(name).\nedb(e).\nfirst(X, C) :- name(X), C is str_char(X, 0).\nplain(X) :- e(X).\nrests(X) :- first(X, _).\nall(X, C) :- first(X, C), rests(X), plain(_).\n";

#[test]
fn an_unknown_is_said_where_it_is_and_costs_no_other_question() {
    let dir = std::env::temp_dir().join(format!("rofl-unknown-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let rofl = |cache: &str, args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(&dir).env("XDG_CACHE_HOME", dir.join(cache)).output().unwrap();
        (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    };
    std::fs::write(dir.join("r.rofl"), RULES).unwrap();
    std::fs::write(dir.join("f.rofl"), "name(\"abc\"). name(7).\ne(a).\n").unwrap();
    let ask = |q: &str| rofl("cache", &["ask", q, "r.rofl", "f.rofl"]);
    // (a question keeps the world its cone needs: `all` reads every relation)
    let (_, said) = ask("all(X, C)");
    assert!(said.contains("unknown: r.rofl:3: a string builtin read a value that is not a string"), "{said}");
    // the relations the unknown reaches say it, the others do not, and all are answered from the kept rows
    for (q, says) in [("all(X, C)", "? X = 7"), ("all(X, C)", "abc"), ("first(X, C)", "? X = 7"), ("rests(X)", "is a shrug: inherited"), ("plain(X)", "X = a")] {
        let (got, how) = ask(q);
        assert!(got.contains(says) && got.contains("shrug") == (q != "plain(X)"), "{q}: {got}");
        assert!(q != "all(X, C)" || how.contains("nothing evaluated"), "{q}: {how}");
    }
    // an edit is evaluated once, by the run itself
    std::fs::write(dir.join("f.rofl"), "name(\"abc\"). name(7).\ne(a). e(b).\n").unwrap();
    let (all, how) = ask("rests(X)");
    assert!(all.contains("? X = 7") && !how.contains("raised to stay live"), "{all}{how}");
    rofl("cache", &["down"]);
    let _ = std::fs::remove_dir_all(&dir);
}
