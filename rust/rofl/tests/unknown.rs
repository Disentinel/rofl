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

/// A group with a member unknown is folded again by a change, and by a world raised as it was, and what a rule asks of the
/// holes goes and comes with them; one that asks why a hole stands is evaluated anew, and said so.
#[test]
fn an_unknown_is_folded_again_and_asked_for_by_a_change() {
    let dir = std::env::temp_dir().join(format!("rofl-unknown-agg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let boot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../boot.rofl");
    let said = |rules: &str| {
        let f = dir.join("w.rofl");
        std::fs::write(&f, format!("edb(w).\nw(a, 0). w(b, 2). w(c, 5).\nt(X, V) :- w(X, W), V is 10 / W.\n{rules}\n")).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "-w", "2", "--world", "--state", "--hold", "2", boot]).arg(&f).output().unwrap();
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    for by_delta in ["n(N) :- N is count(X : t(X, _)).", "bad(W) :- hole[$kernel](_, W).", "good(X) :- w(X, _), not hole[$kernel](_, support_withdrawn)."] {
        assert!(!said(by_delta).contains("not by delta"), "{by_delta}");
    }
    let why = said("bad(C) :- shrug[$kernel](_, C, _).");
    assert!(why.contains("not by delta: a rule reads shrug"), "{why}");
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

/// A lattice's cell left unknown, on every way by which an edit can find it or leave it so: the facts held back and given,
/// taken out, or taken out and given back after the fixpoint leave the world its files make.
#[test]
fn a_lattice_cell_left_unknown_is_derived_again_by_a_change() {
    // (c is reached by two ways, one over a weight that is no number; d and f through c, g by what c's value lets hold; e by a value off the carrier)
    let world = "edb(e).\nedb(n).\nedb(hop).\nhop(c, g). hop(b, h).\ne(a, b, 1). e(b, c, 2). e(a, c, 9). e(a, c, heavy). e(c, d, 1). e(d, f, 1). e(a, d, 30). e(a, e, tall). e(b, e, 4).\nn(c). n(d). n(e). n(f). n(g).\n\
        lattice far(X, min D).\nfar(X, D) :- e(a, X, D).\nfar(Y, D) :- far(X, C), e(X, Y, W), D is C + W.\nnear(X) :- far(X, D), D < 5.\nfar(Y, 7) :- near(X), hop(X, Y).\nlost(X) :- n(X), not far(X, _).\n";
    changed_as_made(world);
}

/// What rules ask of the holes, held or not, one that asks another, one that passes on what it was left, one that
/// negates a value not known: each goes and comes with a change of the facts.
#[test]
fn what_rules_ask_of_the_unknown_goes_and_comes_with_a_change() {
    changed_as_made("edb(w).\nedb(k).\nedb(pick).\nw(a, 0). w(b, 2). w(c, 0). w(d, 6). w(e, tall).\nk(a). k(b). k(c). k(d). k(e). k(f).\npick(a, 3). pick(b, 5). pick(c, 1). pick(d, 7).\n\
        t(X, V) :- w(X, W), V is 10 / W.\npassed(X, V) :- t(X, V).\nno(X, V) :- pick(X, V), not t(X, V).\n\
        why(X, W) :- k(X), hole[$kernel](_, W).\nsure(X) :- k(X), not hole[$kernel](_, arith_type_error).\nquiet(X) :- pick(X, _), not why(X, arith_zero_divisor).\n");
}

/// The world `world` changed after its fixpoint, its facts held back and given, taken out, or taken out and given back, is
/// the one its files make.
fn changed_as_made(world: &str) {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!("rofl-unknown-changed-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    let boot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../boot.rofl");
    for sealed in ["", "sealed(provenance).\n"] {
        let f = dir.join("w.rofl");
        std::fs::write(&f, format!("{sealed}{world}")).unwrap();
        let state = |args: &[&str]| {
            let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "-w", "2", "--world", "--state"]).args(args).arg(boot).arg(&f).output().unwrap();
            let e = String::from_utf8_lossy(&o.stderr).into_owned();
            assert!(o.status.success() && !e.contains("not by delta"), "{sealed}{args:?}: {e}");
            String::from_utf8_lossy(&o.stdout).into_owned()
        };
        let whole = state(&[]);
        for n in ["1", "2", "3", "4", "5"] {
            assert_eq!(whole, state(&["--hold", n]), "{sealed}held back by {n}");
            assert_eq!(whole, state(&["--churn", n]), "{sealed}taken out and given back by {n}");
            assert_eq!(state(&["--drop-fresh", n]), state(&["--drop", n]), "{sealed}taken out by {n}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
