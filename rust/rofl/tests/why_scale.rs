//! What a question answers over a world too deep or too wide to be told whole, and what a program refused for a cycle
//! says of where it is written: run as an agent runs them, through the binary.

use std::process::Command;

fn write(name: &str, text: &str) -> String {
    let d = std::env::temp_dir().join(format!("rofl-why-scale-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join(name);
    std::fs::write(&f, text).unwrap();
    f.to_string_lossy().into_owned()
}

/// Exit code, stdout, stderr of `rofl ARGS`, its main thread's stack held to `kb`.
fn rofl(kb: usize, args: &[&str]) -> (i32, String, String) {
    let cache = std::env::temp_dir().join(format!("rofl-why-scale-{}/cache", std::process::id()));
    let o = Command::new("sh")
        .args(["-c", &format!("ulimit -s {kb}; exec \"$0\" \"$@\""), env!("CARGO_BIN_EXE_rofl")])
        .args(args)
        .env("XDG_CACHE_HOME", cache)
        .output()
        .unwrap();
    (o.status.code().unwrap_or(-1), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
}

/// A chain of `n` steps, each found two ways, so that a derivation is chosen at each.
fn chain(n: usize) -> String {
    let mut t = String::from("start(0).\nr(X) :- start(X).\nr(Y) :- r(X), e(X, Y).\nr(Y) :- r(X), g(X, Y).\n");
    for i in 0..n {
        t += &format!("e({i}, {}). g({i}, {}).\n", i + 1, i + 1);
    }
    t
}

#[test]
#[cfg(unix)]
fn a_deep_proof_is_walked_on_the_heap_and_stops_where_it_says() {
    let f = write("chain.rofl", &chain(20_000));
    let (code, out, err) = rofl(1024, &["why", "r(20000)", &f]);
    assert_eq!(code, 5, "{err}");
    assert!(out.starts_with("r[main](20000)"), "{}", &out[..200]);
    let last = out.trim_end().lines().last().unwrap();
    assert!(last.starts_with("[partial: the proof is longer than the 64 MB"), "{last}");
    // the question it names goes on from there
    let next = last.split("why ").nth(1).unwrap().trim_end_matches(']');
    let (code, more, err) = rofl(1024, &["why", next, &f]);
    assert!(code == 0 || code == 5, "{code}: {err}");
    assert!(more.starts_with(next), "{}", &more[..200]);
}

#[test]
#[cfg(unix)]
fn a_whynot_of_a_deep_world_is_walked_on_the_heap() {
    let f = write("chain2.rofl", &chain(20_000));
    let (code, out, err) = rofl(1024, &["whynot", "r(20001)", &f]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("failed premise"), "{out}");
}

#[test]
fn a_cycle_names_the_rules_it_goes_through_where_they_are_written() {
    // the library's negation is innocent: the author's second rule closes the cycle
    let lib = write("lib.rofl", "arr(X) :- val(X), not str(X).\nstr(X) :- lit(X), not num(X).\nnum(X) :- n(X).\nval(1). lit(2). n(1).\n");
    let mine = write("mine.rofl", "\nseen(X) :- arr(X).\nnum(X) :- seen(X), big(X).\nbig(1).\n");
    let (code, _, err) = rofl(8192, &["ask", "arr(X)", &lib, &mine]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("nothing on the cycle"), "{err}");
    assert!(err.contains("mine.rofl:3  num(X) :- seen(X), big(X)."), "{err}");
    assert!(err.contains("every such cycle goes through"), "{err}");
    assert!(!err.contains("num(X) :- n(X)."), "{err}");
}

#[test]
fn a_cycle_is_blamed_on_the_rules_no_way_round_leaves_out() {
    // two ways from p to q, one way back: only the way back is on every cycle
    let f = write("two.rofl", "p(X) :- a(X), not q(X).\nq(X) :- u(X).\nq(X) :- w(X), b(X), a(X).\nu(X) :- p(X).\nw(X) :- p(X).\na(1). b(1).\n");
    let (_, _, err) = rofl(8192, &["ask", "p(X)", &f]);
    let last = err.lines().find(|l| l.contains("every such cycle")).unwrap_or_else(|| panic!("{err}"));
    assert!(last.contains("two.rofl:1:") || last.contains("two.rofl:1"), "{last}");
    assert!(!last.contains("two.rofl:4"), "{last}");
}

#[test]
fn load_runs_the_cone_of_its_questions_and_hears_the_clock() {
    let f = write("cone.rofl", "a(1).\nb(X) :- a(X).\nother(X, Y) :- a(X), a(Y).\n");
    let (code, out, err) = rofl(8192, &["load", "--ask", "b(X)", &f]);
    assert_eq!((code, out.trim()), (0, "X = 1"), "{err}");
    let f = write("chain3.rofl", &chain(60_000));
    let (_, _, err) = rofl(8192, &["load", "--budget", "1s", &f]);
    assert!(err.contains("budget_exhausted"), "{err}");
}

#[test]
fn the_negations_of_a_proof_read_a_relation_once_for_all() {
    // a proof through 2000 negations over a relation of 100 000: what one costs to be told, they all do together
    let mut t = String::from("r(0).\nr(Y) :- e(X, Y), r(X), not bad(X, X).\n");
    for i in 0..2_000 {
        t += &format!("e({i}, {}).\n", i + 1);
    }
    for i in 0..100_000 {
        t += &format!("bad({i}, {}).\n", i + 1);
    }
    let f = write("negations.rofl", &t);
    let took = |q: &str| {
        let t = std::time::Instant::now();
        let (code, out, err) = rofl(8192, &["why", q, &f]);
        assert_eq!(code, 0, "{err}");
        (t.elapsed(), out.matches("[finite failure]").count())
    };
    took("r(1)");
    let (one, n) = took("r(1)");
    assert_eq!(n, 1);
    let (all, n) = took("r(2000)");
    assert_eq!(n, 2_000);
    assert!(all < one * 20, "one negation {one:?}, 2000 of them {all:?}");
}
