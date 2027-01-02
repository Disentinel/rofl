//! A WORLD KEPT TAKES AN EDIT BY DELTA INTO ITS FILE (mesh/resume.rs): a question verb keeps its world with the
//! workers' state; a file edited since is taken on from that state by delta (`took 1 file by delta: F`), answered
//! as the world evaluated whole from the files as they are, and kept again. Edits one after another, each taking
//! facts out and giving others, under a negation and through a recursion: a derivation a change broke is no
//! support for the next (two edits in a row once left `live(zebra)` standing on one).
use std::path::{Path, PathBuf};
use std::process::Command;

const STEPS: [&str; 4] = [
    "calls(a, b).\ncalls(b, c).\ncalls(c, zebra).\n",
    "calls(a, b).\ncalls(c, zebra).\n",
    "calls(a, b).\ncalls(b, c).\n",
    "calls(a, b).\ncalls(b, c).\ncalls(c, zebra).\ncalls(zebra, gnu).\n",
];
const RULES: &str = "edb(calls).\nedb(down).\ndown(c).\nreaches(A, B) :- calls(A, B).\nreaches(A, C) :- reaches(A, B), calls(B, C).\nlive(X) :- reaches(_, X), not down(X).\n";

/// Whether the run took the edit by delta: from the kept state, or into the world an earlier edit left live; the
/// first edit of a file of facts may start that live world instead (evaluated from the files).
fn by_delta(i: usize, said: &str) -> bool {
    said.contains("took 1 file by delta") || said.contains("the live world took") || (i == 1 && said.contains("to stay live"))
}

fn rofl(dir: &Path, cache: &Path, args: &[&str]) -> (String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(dir).env("XDG_CACHE_HOME", cache).output().unwrap();
    assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
    (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
}

#[test]
fn edits_in_a_row_are_taken_by_delta_into_the_kept_world() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), RULES).unwrap();
    let cache = dir.join("cache");
    for (i, facts) in STEPS.iter().enumerate() {
        std::fs::write(dir.join("facts.rofl"), facts).unwrap();
        for q in ["live(X)", "reaches(a, X)"] {
            let (got, said) = rofl(&dir, &cache, &["ask", q, "rules.rofl", "facts.rofl"]);
            let (want, _) = rofl(&dir, &dir.join(format!("fresh-{i}")), &["load", "--ask", q, "rules.rofl", "facts.rofl"]);
            assert_eq!(got, want, "step {i}, {q}: {said}");
            if i > 0 && q == "live(X)" {
                assert!(by_delta(i, &said), "step {i}: {said}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// An aggregate's group moved by an edit taken on from the kept state: its old value goes (each worker's folded
/// values are kept with its sets), the new one comes.
#[test]
fn an_aggregate_moved_by_an_edit_into_the_kept_world_drops_its_old_value() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-agg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "edge(c, e).\nedge(d, a).\nnode(X) :- edge(X, _).\ndeg(X, N) :- node(X), N is count(Y : edge(X, Y)).\n").unwrap();
    let cache = dir.join("cache");
    for (i, facts) in ["edge(c, c).\nedge(d, b).\n", "edge(a, b).\nedge(d, a).\n", "edge(c, c).\n"].iter().enumerate() {
        std::fs::write(dir.join("facts.rofl"), facts).unwrap();
        let (got, said) = rofl(&dir, &cache, &["ask", "deg(X, N)", "rules.rofl", "facts.rofl"]);
        let (want, _) = rofl(&dir, &dir.join(format!("fresh-{i}")), &["load", "--ask", "deg(X, N)", "rules.rofl", "facts.rofl"]);
        assert_eq!(got, want, "step {i}: {said}");
        assert!(i == 0 || by_delta(i, &said), "step {i}: {said}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Rules come and gone, taken on from the kept state: a derivation by a rule gone no longer stands (through a
/// recursion and under a negation), a rule come reads every row once; a relation come moves every other's place,
/// and the aggregate a rule come feeds is folded again.
#[test]
fn rules_come_and_gone_are_taken_by_delta_into_the_kept_world() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-rules-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("facts.rofl"), "edge(a, b). edge(b, c). edge(c, d). edge(x, y).\nnode(a). node(b). node(c). node(d). node(x). node(y). node(z).\n").unwrap();
    let cache = dir.join("cache");
    let path = "path(X, Y) :- edge(X, Y).\n";
    let step = "path(X, Z) :- path(X, Y), edge(Y, Z).\n";
    let rest = "lonely(N) :- node(N), not reach(N).\nreach(N) :- path(_, N).\nfan(X, N) :- node(X), N is count(Y : path(X, Y)).\n";
    let steps = [
        format!("{path}{step}{rest}"),
        format!("{path}{rest}"),
        format!("{path}{rest}{step}reach(N) :- node(N), N = z.\n"),
        format!("{path}{rest}{step}"),
    ];
    for (i, rules) in steps.iter().enumerate() {
        std::fs::write(dir.join("rules.rofl"), rules).unwrap();
        for q in ["lonely(N)", "path(X, Y)", "fan(X, N)"] {
            let (got, said) = rofl(&dir, &cache, &["ask", q, "facts.rofl", "rules.rofl"]);
            let (want, _) = rofl(&dir, &dir.join(format!("fresh-{i}")), &["load", "--ask", q, "facts.rofl", "rules.rofl"]);
            assert_eq!(got, want, "step {i}, {q}: {said}");
            if i > 0 && q == "lonely(N)" {
                assert!(said.contains("raised to stay live") && !said.contains("it could not be raised so"), "step {i}: {said}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// An aggregate's own rows are its rule's, whatever rules come or go beside it: a rule gone once left the folds of
/// the next aggregate standing under its name, and the kept world said `heavy(f, 5)` with no fact below it.
#[test]
fn an_aggregate_gone_leaves_the_folds_of_the_others_theirs() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-folds-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cache = dir.join("cache");
    let heavy = "edb(n).\nedb(w).\nedb(e).\nheavy(X, M) :- n(X), M is max(C : w(X, C)).\n";
    let deg = "deg(X, N) :- n(X), N is count(Y : e(X, Y)).\n";
    for (i, src) in [format!("{deg}{heavy}n(f).\nw(f, 5).\n"), heavy.to_string(), format!("{heavy}{deg}n(f).\ne(f, g).\n"), format!("{deg}n(f).\n")].iter().enumerate() {
        std::fs::write(dir.join("w.rofl"), src).unwrap();
        for q in ["heavy(X, M)", "deg(X, N)"].iter().filter(|q| src.contains(q.split('(').next().unwrap())) {
            let (got, said) = rofl(&dir, &cache, &["ask", q, "w.rofl"]);
            let (want, _) = rofl(&dir, &dir.join(format!("fresh-{i}")), &["load", "--ask", q, "w.rofl"]);
            assert_eq!(got, want, "step {i}, {q}: {said}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A lattice's cells and a threshold's counts kept with the workers' state: an edit that takes a cell's best
/// value out, lowers a group under its threshold and raises another is taken on by delta and answers as the world
/// evaluated whole.
#[test]
fn a_lattice_and_a_threshold_are_taken_on_by_delta_from_the_kept_world() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-lat-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("rules.rofl"),
        "edb(cost). edb(backs).\nlattice best(A, min C).\nlattice most(A, max C).\nbest(A, C) :- cost(A, C).\nmost(A, C) :- cost(A, C).\nheld(X) :- backs(_, X), at_least(2, S : backs(S, X)).\n",
    )
    .unwrap();
    let cache = dir.join("cache");
    let steps = [
        "cost(a, 3). cost(a, 5). cost(b, 2).\nbacks(s1, x). backs(s2, x). backs(s1, y).\n",
        "cost(a, 5). cost(b, 2). cost(b, 1).\nbacks(s1, x). backs(s1, y). backs(s2, y).\n",
        "cost(a, 5). cost(a, 3). cost(a, 7).\nbacks(s1, x). backs(s2, x). backs(s3, x).\n",
    ];
    for (i, facts) in steps.iter().enumerate() {
        std::fs::write(dir.join("facts.rofl"), facts).unwrap();
        for q in ["best(A, C)", "most(A, C)", "held(X)"] {
            let (got, said) = rofl(&dir, &cache, &["ask", q, "rules.rofl", "facts.rofl"]);
            let (want, _) = rofl(&dir, &dir.join(format!("fresh-{i}")), &["load", "--ask", q, "rules.rofl", "facts.rofl"]);
            assert_eq!(got, want, "step {i}, {q}: {said}");
            if i > 0 && q == "best(A, C)" {
                assert!(by_delta(i, &said), "step {i}: {said}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A delta every worker declines (the change made unknowns) runs the world anew once: the answer is said once,
/// not once a worker.
#[test]
fn a_delta_every_worker_declines_answers_once() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-decline-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let cache = dir.join("cache");
    std::fs::write(dir.join("a.rofl"), "edb(cw_v).\n").unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/checks/agg-carry-plain-data.rofl");
    std::fs::copy(data, dir.join("b.rofl")).unwrap();
    rofl(&dir, &cache, &["why", "edb(cw_v)", "a.rofl"]);
    let (out, said) = rofl(&dir, &cache, &["why", "edb(cw_v)", "b.rofl"]);
    assert_eq!(out.matches("[axiom]").count(), 1, "{out}\n{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A world that seals its derivations away and asks a cone of itself: its facts edited, it stays live and takes the
/// edits after by delta (it once died on the second, and refused every question for the cone).
#[test]
fn a_sealed_world_of_a_cone_takes_the_edits_of_its_facts_live() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-sealed-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), format!("sealed(provenance).\nasks(live).\n{RULES}")).unwrap();
    let cache = dir.join("cache");
    for (i, facts) in STEPS.iter().enumerate() {
        std::fs::write(dir.join("facts.rofl"), facts).unwrap();
        let args = ["ask", "live(X)", "rules.rofl", "facts.rofl"];
        let (got, said) = rofl(&dir, &cache, &args);
        let (want, _) = rofl(&dir, &dir.join(format!("fresh-{i}")), &args);
        assert_eq!(got, want, "step {i}: {said}");
        assert!(!said.contains("computed anew"), "step {i}: {said}");
        assert!(i == 0 || by_delta(i, &said), "step {i}: {said}");
    }
    let _ = rofl(&dir, &cache, &["down"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// One fact many calls hold, each of them reading it: a call that goes takes out what stood on it and no more. So where
/// the rows of a recursion were held by name while the world was evaluated, each saying on which derivation it stands;
/// and where the fact's rule reads of the call only that there is one, by which all its derivations are one.
#[test]
fn a_call_that_goes_does_not_withdraw_what_others_hold() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-hub-{}", std::process::id()));
    let n = 2000;
    let calls = |gone: usize| -> String {
        let of = |i: usize| format!("edge({i}, {}).\n{}want({i}, 0).\ngoes({i}, 0, {}).\n", i + 1, if i == gone { String::new() } else { format!("tag({i}, 0).\n") }, i + n + 1);
        (0..n).map(of).chain(["start(0).\n".to_string()]).collect()
    };
    for (i, hub) in ["key(X, K) :- reach(X), tag(X, K).\nhub(K, 1) :- key(X, K).\nfar(X, Z) :- start(X), key(X, Z), not near(X).\n", "hub(K, 1) :- tag(_, K).\nhub(K, 1) :- lead(X, K), near(X).\n"].into_iter().enumerate() {
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let rules = "sealed(provenance).\nreach(Y) :- start(X), edge(X, Y).\nreach(Y) :- reach(X), edge(X, Y).\nlead(X, K) :- reach(X), want(X, K), hub(K, 1).\nreach(Y) :- lead(X, K), goes(X, K, Y).\n\
                     far(K, Z) :- start(K), hub(K, Z), not near(K).\nfar(X, Z) :- start(X), lead(X, Z), not near(X).\nnear(X) :- start(X), edge(X, X).\n";
        std::fs::write(dir.join("rules.rofl"), format!("{rules}{hub}")).unwrap();
        let cache = dir.join("cache");
        let asked = |cache: &Path| {
            let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "far(X, Y)", "rules.rofl", "facts.rofl"]).current_dir(&dir).env("XDG_CACHE_HOME", cache).env("MESH_TRACE", "1").output().unwrap();
            String::from_utf8(o.stdout).unwrap()
        };
        std::fs::write(dir.join("facts.rofl"), calls(n)).unwrap();
        let first = asked(&cache);
        // (the world is kept behind the answer, and the live one is raised from it)
        let of = |ends: &str| std::fs::read_dir(cache.join("rofl/worlds")).ok()?.map(|f| f.unwrap().path()).find(|f| f.extension().is_some_and(|x| x == ends));
        (0..300).find(|_| of("mesh").is_some() || { std::thread::sleep(std::time::Duration::from_millis(100)); false }).expect("the world was not kept");
        std::fs::write(dir.join("facts.rofl"), calls(n / 2)).unwrap();
        assert_eq!(asked(&cache), first, "{hub}");
        // (the rows each round of the change brought or took, as the live world's trace says them once it is raised)
        let said = std::fs::read_to_string(of("err").expect("the live world's own words")).unwrap();
        let moved: usize = said.split("live: raised").last().unwrap().lines().filter(|l| l.contains(" round ")).filter_map(|l| l.split(" news").next()?.rsplit(' ').next()?.parse::<usize>().ok()).sum();
        let _ = rofl(&dir, &cache, &["down"]);
        assert!(said.contains("live: raised") && moved < 100, "{i}: one call of {n} moved {moved} rows: {said}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A conclusion whose derivation went is looked for another by the order that reads the fewest rows at each premise: here
/// the ring a throw goes up by holds 2000 places, and the handler it is caught by stands at two of them.
#[test]
fn what_still_stands_is_looked_for_by_the_fewest_rows() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-fewest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "sealed(provenance).\ncaught(F, S, H) :- throws(S, _, F), into(S, R), over(R, T), handler(T, H).\nover(R, T) :- ring(R), place(T).\nfar(S) :- caught(_, S, 1), caught(_, S, 2).\n").unwrap();
    let facts = |rings: &str| (0..300).map(|s| format!("throws({s}, 0, f{s}).\ninto({s}, 1).\ninto({s}, 2).\n")).chain((0..2000).map(|t| format!("place({t}).\n"))).chain((0..4).map(|t| format!("handler({t}, {}).\n", t / 2 + 1))).chain([rings.to_string()]).collect::<String>();
    let cache = dir.join("cache");
    let asked = || {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "far(S)", "rules.rofl", "facts.rofl"]).current_dir(&dir).env("XDG_CACHE_HOME", &cache).env("MESH_TRACE", "1").output().unwrap();
        String::from_utf8(o.stdout).unwrap()
    };
    std::fs::write(dir.join("facts.rofl"), facts("ring(1).\nring(2).\n")).unwrap();
    let first = asked();
    let of = |ends: &str| std::fs::read_dir(cache.join("rofl/worlds")).ok()?.map(|f| f.unwrap().path()).find(|f| f.extension().is_some_and(|x| x == ends));
    (0..300).find(|_| of("mesh").is_some() || { std::thread::sleep(std::time::Duration::from_millis(100)); false }).expect("the world was not kept");
    std::fs::write(dir.join("facts.rofl"), facts("ring(1).\n")).unwrap();
    assert_eq!(asked(), first);
    let said = std::fs::read_to_string(of("err").expect("the live world's own words")).unwrap();
    let reads = said.split("live: raised").last().unwrap().lines().filter_map(|l| l.rsplit_once(" reads ")?.1.parse::<usize>().ok()).max().unwrap();
    let _ = rofl(&dir, &cache, &["down"]);
    assert!(reads < 50_000, "what still stands was looked for in {reads} rows");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An edit that puts much of the world in doubt is not carried through by delta: the run that meets it evaluates the world
/// anew and keeps it, and the next edit goes by delta into that one.
#[test]
fn a_change_that_shakes_much_of_the_world_is_evaluated_anew() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-kept-delta-wide-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "sealed(provenance).\np(X, Y) :- e(X, Y).\np(X, Z) :- p(X, Y), e(Y, Z).\n").unwrap();
    std::fs::write(dir.join("ring.rofl"), (1..1500).map(|n| format!("e({n}, {}).\n", (n + 1) % 1500)).collect::<String>()).unwrap();
    let cache = dir.join("cache");
    let asked = |rest: &str, cache: &Path| {
        std::fs::write(dir.join("rest.rofl"), rest).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "p(7, X)", "rules.rofl", "ring.rofl", "rest.rofl"]).current_dir(&dir).env("XDG_CACHE_HOME", cache).env("ROFL_JOBS", "1").output().unwrap();
        (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    };
    for (i, (rest, anew)) in [("e(0, 1).\n", false), ("e(3, 3).\n", true), ("e(3, 3).\ne(4, 4).\n", false), ("e(0, 1).\n", false), ("e(3, 3).\n", true)].into_iter().enumerate() {
        let (got, said) = asked(rest, &cache);
        assert_eq!(got, asked(rest, &dir.join("fresh").join(i.to_string())).0, "{said}");
        assert_eq!(said.contains("dearer by delta than anew"), anew, "edit {i}: {said}");
        assert!(i == 0 || anew || by_delta(usize::from(i == 2), &said), "edit {i}: {said}");
    }
    let _ = rofl(&dir, &cache, &["down"]);
    let _ = std::fs::remove_dir_all(&dir);
}
