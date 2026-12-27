//! A world answers the same however many workers evaluate it: the values a front dominated are those the rules conclude
//! from what stands, never what one of the workers met on its way there (docs/aggregates.md, "Subsumption, as built").

use std::path::PathBuf;
use std::process::Command;

fn state(workers: &str, files: &[PathBuf]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["mesh", "-w", workers, "--world", "--state"]).args(files).output().expect("rofl mesh");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}

/// Asked by eight at once, so that the workers of each are held up in other places every time.
fn agree(files: &[PathBuf]) -> String {
    let one = state("1", files);
    std::thread::scope(|s| {
        for k in 0..8 {
            let one = &one;
            s.spawn(move || {
                for workers in ["2", "4", "4", "1", "4"] {
                    let it = state(workers, files);
                    let differ: Vec<&str> = one.lines().filter(|l| !it.lines().any(|x| x == *l)).chain(it.lines().filter(|l| !one.lines().any(|x| x == *l))).take(5).collect();
                    assert!(it == *one, "run {k}, {workers} workers: {differ:#?}");
                }
            });
        }
    });
    one
}

fn tree(f: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(f)
}

#[test]
fn the_values_a_front_dominated_are_the_same_on_any_workers() {
    for (data, check) in [("agg-sub-data", "agg-sub-witness-check"), ("agg-sub-order-data", "agg-sub-order-witness-check")] {
        let dominated = agree(&[tree("boot.rofl"), tree(&format!("examples/checks/{data}.rofl")), tree(&format!("examples/checks/{check}.rofl"))]);
        assert!(dominated.contains("dominated_by[$kernel]("), "{check} names what its fronts dominated");
    }
}

/// Shortest paths through a plain copy inside the recursion, so that a value may be reached only from one since
/// dominated, or from a fact withdrawn with one: `dominated_by` is what one step from the paths that stand gives and
/// is not a path itself, no more and no less.
#[test]
fn a_dominated_value_is_named_where_what_stands_gives_it() {
    let mut s = String::from(
        "edb(e).\nd(X, Y, N) <= d(X, Y, M) :- M < N.\nd(X, Y, N) :- e(X, Y, N).\nq(X, Y, N) :- d(X, Y, N).\nd(X, Z, N) :- q(X, Y, M), e(Y, Z, W), N is M + W.\n\
         gives(X, Y, N) :- e(X, Y, N).\ngives(X, Z, N) :- d(X, Y, M), e(Y, Z, W), N is M + W.\n\
         named(X, Y, N) :- dominated_by[$kernel]($fact(d, main, $cons(X, $cons(Y, $cons(N, $nil)))), _, _).\n\
         missing(X, Y, N) :- gives(X, Y, N), not d(X, Y, N), not named(X, Y, N).\n\
         extra(X, Y, N) :- named(X, Y, N), not gives(X, Y, N).\n",
    );
    for i in 0..14 {
        for (k, step) in [1, 3, 5].into_iter().enumerate() {
            s.push_str(&format!("e(n{i}, n{}, {}).\n", (i + step) % 14, 1 + (i * 7 + k * 5) % 19));
        }
    }
    let f = std::env::temp_dir().join(format!("workers-agree-{}.rofl", std::process::id()));
    std::fs::write(&f, s).unwrap();
    let state = agree(&[tree("boot.rofl"), f.clone()]);
    let _ = std::fs::remove_file(f);
    let rows = |r: &str| state.lines().filter(|l| l.starts_with(r)).count();
    assert!(rows("named[main](") > 100, "{}", rows("named[main]("));
    assert_eq!((rows("missing[main]("), rows("extra[main](")), (0, 0));
}

/// A member of a cell given by several facts is said by the lowest of them, the first by its text.
#[test]
fn the_members_of_a_cell_are_the_same_on_any_workers() {
    for files in [&["agg-threshold-data", "agg-threshold-raft", "agg-threshold-eval-check"][..], &["agg-threshold-data", "agg-threshold-raft", "agg-threshold-witness-check"], &["agg-minmax-data", "agg-minmax-oracle", "agg-minmax-witness-check"], &["agg-join-data", "agg-join-witness-check"]] {
        let files: Vec<PathBuf> = std::iter::once(tree("boot.rofl")).chain(files.iter().map(|f| tree(&format!("examples/checks/{f}.rofl")))).collect();
        assert!(agree(&files).contains("agg_member_prem[$kernel]("), "{files:?}");
    }
}

/// Joins round a graph of cycles: which values a cell passes through is said by the rounds, not by the workers, so its
/// cover, and the height of what reads it, is one; and each cover joins to its value.
#[test]
fn the_cover_of_a_join_is_the_same_on_any_workers() {
    let mut s = String::from(
        "edb(e).\nedb(flag).\nedb(reach).\nlattice near(X, union S).\nnear(X, set(X)) :- e(X, _).\nnear(X, S) :- e(X, Y), near(Y, S).\n\
         lattice bits(X, bitor B).\nbits(X, B) :- flag(X, B).\nflag(n1, 1).\nflag(n5, 6).\nbits(X, B) :- e(X, Y), bits(Y, B).\n\
         lattice span(X, hull I).\nspan(X, I) :- reach(X, I).\nreach(n2, iv(3, 4)).\nreach(n9, iv(-2, 0)).\nspan(X, I) :- e(X, Y), span(Y, I).\n\
         seen_from(X, Y) :- near(X, S), Y in S.\nmany(X, N) :- e(X, _), N is count(Y : seen_from(X, Y)).\n\
         cover(X, V, C) :- near(X, V), lattice_member_prem[$kernel]($fact(near, main, $cons(X, $cons(V, $nil))), 1, $fact(_, main, $cons(_, $cons(C, $nil)))).\n\
         has(X, E) :- cover(X, _, C), E in C.\nshort(X, E) :- seen_from(X, E), not has(X, E).\n",
    );
    for i in 0..14 {
        for step in [1, 4, 9] {
            if (i * step) % 5 != 2 {
                s.push_str(&format!("e(n{i}, n{}).\n", (i + step) % 14));
            }
        }
    }
    let f = std::env::temp_dir().join(format!("workers-agree-join-{}.rofl", std::process::id()));
    std::fs::write(&f, s).unwrap();
    let state = agree(&[tree("boot.rofl"), f.clone()]);
    let _ = std::fs::remove_file(f);
    let rows = |r: &str| state.lines().filter(|l| l.starts_with(r)).count();
    assert!(rows("cover[main](") > 14 && rows("agg_member[$kernel](") > 100, "{} {}", rows("cover[main]("), rows("agg_member[$kernel]("));
    assert_eq!(rows("short[main]("), 0);
}
