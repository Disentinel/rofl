//! ONE UNKNOWN IN A WORLD costs only what reads it (mesh/ask.rs, `shrugs`): a question is answered from the rows, with
//! the unknowns that name its relation, the rule that made it is said by its place, and an edit is taken by delta: what
//! is unknown is said anew, and the answers are those of the files evaluated from nothing.
use std::process::{Command, Stdio};

const RULES: &str = "edb(name).\nedb(e).\nfirst(X, C) :- name(X), C is str_char(X, 0).\nplain(X) :- e(X).\nrests(X) :- first(X, _).\nall(X, C) :- first(X, C), rests(X), plain(_).\nno(X) :- e(X), not rests(X).\n";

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
    // an edit raises the world, and each next one is taken by it: one that leaves the unknown be, one that brings a
    // second, one that mends both, one that brings one back
    for (i, f) in ["name(\"abc\"). name(7).\ne(a). e(b).", "name(\"abc\"). name(7). name(8).\ne(b).", "name(\"abc\").\ne(b). e(7).", "name(\"xyz\"). name(9).\ne(9). e(c)."].iter().enumerate() {
        std::fs::write(dir.join("f.rofl"), f).unwrap();
        for (k, q) in ["all(X, C)", "no(X)", "rests(X)", "plain(X)"].iter().enumerate() {
            let (got, how) = ask(q);
            assert_eq!(got, rofl(&format!("fresh{i}"), &["ask", q, "r.rofl", "f.rofl"]).0, "edit {i}: {q}\n{how}");
            assert!(i == 0 || k > 0 || how.contains("the live world took [\"f.rofl\"] by delta"), "edit {i}: {q}\n{how}");
        }
    }
    rofl("cache", &["down"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A group with a member unknown is folded again by a change, and by a world raised as it was; an unknown a lattice reads is
/// not said again by one: such an edit is evaluated anew, and said so.
#[test]
fn an_unknown_in_an_aggregate_is_folded_again_and_in_a_lattice_evaluated_anew() {
    let dir = std::env::temp_dir().join(format!("rofl-unknown-agg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let boot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../boot.rofl");
    let said = |rules: &str| {
        let f = dir.join("w.rofl");
        std::fs::write(&f, format!("edb(w).\nw(a, 0). w(b, 2). w(c, 5).\nt(X, V) :- w(X, W), V is 10 / W.\n{rules}\n")).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "-w", "2", "--world", "--state", "--hold", "2", boot]).arg(&f).output().unwrap();
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    let (fold, cell) = (said("n(N) :- N is count(X : t(X, _))."), said("lattice best(A, max V).\nbest(X, V) :- t(X, V)."));
    assert!(!fold.contains("not by delta"), "{fold}");
    assert!(cell.contains("not by delta: an unknown reaches"), "{cell}");
    // the kept world, raised with no edit, explains its group as it did
    let [data, check] = ["data", "check"].map(|f| format!("{}/../../examples/checks/agg-label-sound-{f}.rofl", env!("CARGO_MANIFEST_DIR")));
    let why = || {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["why", "ls_tot(3)", &data, &check]).env("XDG_CACHE_HOME", dir.join("cache")).stdin(Stdio::null()).stderr(Stdio::null()).output().unwrap();
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let first = why();
    assert!(first.contains("no member known"), "{first}");
    assert_eq!(first, why());
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("down").env("XDG_CACHE_HOME", dir.join("cache")).status();
    let _ = std::fs::remove_dir_all(&dir);
}

/// A rule that only passes on what another left unknown says so too, and a rule that asks what is unknown reads it:
/// `load` has layers of its own, where the one was asked before the other had said it.
#[test]
fn what_is_unknown_is_asked_once_every_rule_has_said_it() {
    let f = std::env::temp_dir().join(format!("rofl-unknown-late-{}.rofl", std::process::id()));
    std::fs::write(&f, "edb(n).\nedb(w).\nn(c).\nw(f, 3).\np(X, M) :- w(X, N), M is 6 / (N - 3).\nq(X, Y) :- p(X, Y).\nu(X, W) :- n(X), hole[$kernel](_, W).\n").unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("load").arg(&f).output().unwrap();
    let _ = std::fs::remove_file(&f);
    let said = String::from_utf8_lossy(&o.stdout);
    assert!(["u[main](c,arith_zero_divisor)", "u[main](c,support_withdrawn)"].iter().all(|u| said.contains(u)), "{said}");
}
