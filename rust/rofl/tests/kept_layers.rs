//! THE LAYERS OF A KEPT WORLD NOTHING MOVED ARE TAKEN AS THEY ARE (mesh/layers.rs), where a delta does not take the
//! change: a rule come beside a lattice, a hole, a world a wall stopped. Each step's answer is the one of the world
//! evaluated anew from the files as they are.
use std::path::Path;
use std::process::Command;

fn rofl(dir: &Path, cache: &str, args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(dir).env("XDG_CACHE_HOME", dir.join(cache)).output().unwrap();
    (o.status.code(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
}

/// A lattice whose rule each step says otherwise (`steps`): one gone is not taken by delta.
const LATTICE: &str = "edb(cost).\nlattice best(A, min C).\ncost(a, 1).\nbest(A, C) :- cost(A, C).\n";

const TAKEN: &str = "every other taken from it as it was";

/// Each of `steps` written as the world's file and asked `ask`; what each run said of the kept world.
fn steps(name: &str, steps: &[String], ask: &[&str]) -> Vec<String> {
    let dir = std::env::temp_dir().join(format!("rofl-layers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let args: Vec<&str> = ["ask"].iter().chain(ask).chain(&["w.rofl"]).copied().collect();
    let said = steps.iter().enumerate().map(|(i, text)| {
        let text = if text.contains("sealed(") { text.replace("best(A, C) :- cost(A, C).", &format!("best(A, C) :- cost(A, C), C != 90{i}.")).replace("least(k, N) :- many(N).", &format!("least(k, N) :- many(N), N != 90{i}.")) } else { text.clone() };
        std::fs::write(dir.join("w.rofl"), text).unwrap();
        let (code, got, said) = rofl(&dir, "cache", &args);
        let (want_code, want, _) = rofl(&dir, &format!("fresh-{i}"), &args);
        assert_eq!((code, &got), (want_code, &want), "{name}, step {i}: {said}");
        let (_, again, _) = rofl(&dir, "cache", &args);
        assert_eq!(again, want, "{name}, step {i}, asked again");
        said
    }).collect();
    let _ = std::fs::remove_dir_all(&dir);
    said
}

/// A term a rule above takes apart is one only the kept file holds.
#[test]
fn a_world_kept_without_derivations_gives_its_terms_to_the_layers_above() {
    let w = |m: &str| format!("{LATTICE}edb(e).\nedb(g).\nsealed(provenance).\ne(a, b).\ne(b, c).\ng(b).\nj(k(X), Y) :- e(X, Y).\n{m}\no(Y) :- m(Y).\no(X) :- o(Y), j(k(X), Y).\no(X) :- best(X, 0).\n");
    let said = steps("terms", &[w("m(X) :- g(X)."), w("m(X) :- g(X), X != c."), w("m(X) :- g(X).")], &["o(X)"]);
    assert!(said[1..].iter().all(|s| s.contains(TAKEN)), "{said:?}");
}

/// A relation evaluated again that holds what it held stops the change: what reads it, by a join, a recursion, a
/// negation, a count or a lattice, is taken from the kept world.
#[test]
fn what_an_edit_does_not_move_is_not_evaluated_again() {
    let w = |more: &str, cond: &str| format!("edb(e).\nsealed(provenance).\ne(a, b).\ne(b, c).\ne(c, d).\n{more}\nfrom(X) :- e(X, _){cond}.\nto(Y) :- from(X), e(X, Y), from(Y).\nreach(X, Y) :- to(Y), from(X), X != Y.\nreach(X, Z) :- reach(X, Y), to(Z), from(Y).\nend(X) :- from(X), not to(X).\nmany(N) :- N is count(X, Y : reach(X, Y)).\nlattice least(K, min N).\nleast(k, N) :- many(N).\nsmall() :- least(k, N), N < 100.\nout(N) :- small(), many(N).\n");
    let state = &["out(N)", "--state"];
    let said = steps("equal", &[w("", ""), w("", ", X != zz"), w("e(a, zz).", ", X != zy"), w("e(a, zz).\ne(d, a).", ", X != zz"), w("e(a, zz).", ", X != zy"), w("", "")], state);
    let again = |i: usize| said[i].split(" relation").next().and_then(|x| x.rsplit(' ').next()).and_then(|x| x.parse::<usize>().ok()).unwrap_or_else(|| panic!("{}", said[i]));
    // (`from` and the lattice, which is always evaluated; of the fact come `to` that reads it too)
    assert_eq!((again(1), again(3) > 6), (2, true), "{said:?}");
    assert!(again(2) <= 3, "{said:?}");
}

/// A place a rule can not compute is said again, and what it does not reach is taken from the kept world; so it is
/// where the rows a hole left unknown are as they were, and not where one more is unknown. (A rule reads the hole,
/// or each edit is taken by delta.)
#[test]
fn a_hole_is_evaluated_again_and_no_layer_it_does_not_reach() {
    let w = |more: &str, cond: &str| format!("edb(e).\nedb(z).\nsealed(provenance).\nbad(R) :- hole[$kernel](R, _).\ne(a, 2).\ne(b, 0).\nz(c).\n{more}\nper(X, V) :- e(X, N), V is 10 / N.\nbig(X) :- per(X, V), V > 1.\nsome(X) :- big(X), e(X, _).\nmany(1) :- at_least(1, X : big(X)).\nplain(X) :- e(X, _){cond}.\nnext(X) :- plain(X), e(X, _).\nlast(X) :- next(X), not z(X).\nboth(X) :- last(X), some(X).\n");
    let asked = &["both(X)", "--state"];
    let said = steps("hole", &[w("", ""), w("", ", X != q"), w("", ""), w("z(d).", ""), w("e(d, 0).", ""), w("e(d, 1).", ""), w("", "")], asked);
    let again = |i: usize| said[i].split(" relation").next().and_then(|x| x.rsplit(' ').next()).and_then(|x| x.parse::<usize>().ok()).unwrap_or_else(|| panic!("{}", said[i]));
    // (the quorum of what may be is why no delta takes it; `plain` is evaluated again, and what a hole reaches)
    assert_eq!((again(1), again(2)), (6, 6), "{said:?}");
    assert!(again(4) > 6, "{said:?}");
}

/// A question the rows alone do not answer, of a relation left in the kept file: a lattice, a closure, a set of terms.
#[test]
fn a_question_asked_twice_is_answered_twice() {
    let w = "edb(cost).\nedb(par).\nsealed(provenance).\nlattice best(A, min C).\ncost(a, 1).\ncost(a, 5).\nbest(A, C) :- cost(A, C).\ntree par(P, C) closure anc.\npar(a, b).\npar(b, c).\ntop(X) :- anc(a, X).\nsmall() :- best(a, 1).\n";
    for (i, q) in ["best(A, C)", "anc(X, Y)", "top(X)", "small()"].iter().enumerate() {
        steps(&format!("twice-{i}"), &[w.to_string()], &[q]);
    }
}

/// A recursion taken as it was, then a rule under it gone by delta: a row taken says nothing of what it stands on, so it
/// goes with the one derivation it had. It was marked with the derivation some other rule fired last, and stayed.
#[test]
fn a_recursion_taken_as_it_was_goes_with_what_it_stands_on() {
    let w = |more: &str| format!("edb(e).\nedb(n).\nedb(up).\nedb(wt).\nsealed(provenance).\nlattice low(F, max W).\ne(f, g).\nn(x).\nup(x, y).\nwt(f, 5).\nwt(g, 3).\nlow(F, W) :- wt(F, W).\nring(F) :- e(F, G), low(F, W), low(G, W).\nv(X) :- a(X).\nh(X) :- ring(X).\nh(X) :- v(X).\nh(Y) :- h(X), up(X, Y).\n{more}\n");
    let (a, l) = ("a(X) :- n(X).", "low(F, W) :- e(F, G), low(G, W).");
    let said = steps("stands", &[w(&format!("{a}\n{l}")), w(a), w("")], &["h(X)", "--state"]);
    assert!(said[1].contains(TAKEN) && said[2].contains("by delta"), "{said:?}");
}

/// A closure walked as a tree holds no rows: it is walked again over its edges, not taken beside them.
#[test]
fn a_walked_closure_is_taken_as_its_edges() {
    let w = |r: &str| format!("{LATTICE}edb(par).\nsealed(provenance).\ntree par(P, C) closure anc.\npar(a, b).\npar(b, c).\npar(b, d).\ntop(X) :- anc(a, X).\n{r}\n");
    let said = steps("tree", &[w("low(X) :- top(X)."), w("low(X) :- top(X), X != b.")], &["low(X)", "--state"]);
    assert!(said[1].contains(TAKEN), "{said:?}");
}

/// A rule come beside a lattice, after an edit of facts whose rows a delta took out.
#[test]
fn a_rule_come_beside_a_lattice_is_evaluated_alone() {
    let w = |c: &str, r: &str| format!("edb(cost).\nlattice best(A, min C).\n{c}\nbest(A, C) :- cost(A, C).\nlow(A) :- best(A, C), C < 3.\n{r}\n");
    let said = steps("lattice", &[w("cost(a, 1). cost(a, 5). cost(b, 2).", ""), w("cost(a, 5). cost(b, 2).", ""), w("cost(a, 5). cost(b, 2).", "high(A) :- best(A, _), not low(A).")], &["low(A)", "--state"]);
    assert!(said[2].contains("(1 rule in)"), "{said:?}");
}

/// A rule come that reads a walked closure alone has no row to start from: a delta left it saying nothing.
#[test]
fn a_rule_come_over_a_walked_closure_says_its_pairs() {
    let w = |r: &str| format!("edb(par).\nedb(p).\ntree par(P, C) closure anc.\npar(a, b).\npar(b, c).\n{r}\n");
    steps("closure-rule", &[w(""), w("p(X, Y) :- anc(X, Y).")], &["p(X, Y)"]);
}

/// `--state` prints every relation of the world, though the question before it kept only those it reads.
#[test]
fn the_state_after_a_question_is_whole() {
    let dir = std::env::temp_dir().join(format!("rofl-layers-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), "edb(e).\ne(a, b).\nmine(X) :- e(X, _).\nother(X) :- e(_, X).\n").unwrap();
    rofl(&dir, "cache", &["ask", "mine(X)", "w.rofl"]);
    let (_, got, _) = rofl(&dir, "cache", &["ask", "mine(X)", "--state", "w.rofl"]);
    let (_, want, _) = rofl(&dir, "fresh", &["ask", "mine(X)", "--state", "w.rofl"]);
    assert!(want.contains("other[main](b)"), "{want}");
    assert_eq!(got, want);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A declared function an edit breaks refuses the world, taken on or evaluated anew.
#[test]
fn a_promise_an_edit_breaks_is_refused() {
    let w = |f: &str| format!("edb(own).\nfunction own(X, Y).\nown(a, b).\n{f}\nsees(X) :- own(X, _).\n");
    steps("promise", &[w(""), w("own(a, c).")], &["sees(X)"]);
}

/// A world the clock stopped is kept with its whole layers, and the next question goes on from them.
#[test]
fn a_world_the_clock_stopped_is_gone_on_with() {
    let dir = std::env::temp_dir().join(format!("rofl-layers-clock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let chain: String = (0..3500).map(|i| format!("c({i}, {}).\n", i + 1)).collect();
    std::fs::write(dir.join("w.rofl"), format!("edb(c).\nsealed(provenance).\n{chain}from(X) :- c(X, _).\nt(X, Y) :- from(X), c(X, Y).\nt(X, Z) :- t(X, Y), c(Y, Z).\nn(N) :- N is count(Y : t(0, Y)).\n")).unwrap();
    let (code, _, cut) = rofl(&dir, "cache", &["ask", "n(N)", "--budget", "1s", "w.rofl"]);
    let (_, got, said) = rofl(&dir, "cache", &["ask", "n(N)", "w.rofl"]);
    assert_eq!(got.trim(), "N = 3500", "{cut}\n{said}");
    // (a machine that is done within the second has nothing left to go on with)
    assert!(code == Some(0) || said.contains(TAKEN), "{code:?} {cut}\n{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A dominated value is withdrawn by the derivations that rest on it: a world that seals them has them for that.
#[test]
fn a_sealed_world_withdraws_what_is_dominated() {
    let dir = std::env::temp_dir().join(format!("rofl-layers-dominated-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), "sealed(provenance).\nedb(v).\nv(a, 2).\nv(a, 1).\nbest(K, V) :- v(K, V).\nbest(K, V1) <= best(K, V2) :- V2 < V1.\n").unwrap();
    for _ in 0..2 {
        assert_eq!(rofl(&dir, "cache", &["ask", "best(K, V)", "w.rofl"]).1.trim(), "K = a, V = 1");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A rule edited, and in the same edit the fact that stops it: the row the rule said before goes. It was held by the rule as
/// it reads now, asked of the world before the fact.
#[test]
fn a_rule_edited_beside_the_fact_that_stops_it() {
    let w = |r: &str, more: &str| format!("edb(e).\nedb(p).\np(z).\nq(X) :- p(X).\ne(a).\ne(b).\nout(X) :- e(X), not q(X), X != {r}.\nseen(X) :- out(X).\n{more}\n");
    let said = steps("stops", &[w("r1", ""), w("r2", "p(a)."), w("r3", ""), w("r4", "p(b).")], &["seen(X)", "--state"]);
    assert!(said[1..].iter().all(|s| s.contains("by delta")), "{said:?}");
}

/// THE FILE OF A KEPT WORLD HOLDS WHAT THE WORLD HOLDS: after each of ten edits, of facts and of rules, it is as large as
/// that of the world evaluated anew. The rows an edit took out and their derivations stayed in it, a wave of them each time an
/// edge of the ring went and came back; and a rule edited after one row went wrote each derivation of its relation twice as long.
#[test]
fn a_kept_world_does_not_grow_by_its_edits() {
    const N: usize = 60;
    for keeps in ["kept(provenance).", ""] {
        let dir = std::env::temp_dir().join(format!("rofl-layers-grows-{}-{}", keeps.len(), std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let size = |cache: &str| -> u64 {
            std::fs::read_dir(dir.join(cache).join("rofl/worlds")).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|x| x == "mesh")).map(|f| f.metadata().unwrap().len()).sum()
        };
        let size_of = |cache: &str| {
            rofl(&dir, cache, &["ask", "pair(n0, Y)", "w.rofl"]);
            size(cache)
        };
        let mut said = Vec::new();
        for i in 0..=10 {
            // (an edge of the ring goes at each odd edit, another each time; a rule beside the lattice is edited at each third)
            let edges: String = (0..N).filter(|&k| i % 2 == 0 || k != 5 * i).map(|k| format!("e(n{k}, n{}).\n", (k + 1) % N)).collect();
            let text = format!("{LATTICE}{keeps}\nedb(e).\nedb(far).\nfar(n0, n1).\nreach(X, Y) :- e(X, Y).\nreach(X, Z) :- reach(X, Y), e(Y, Z).\npair(X, Y) :- reach(X, Y), reach(Y, X).\nout(X) :- e(X, _), not pair(X, X), X != r{}.\nlow(A) :- best(A, C), C < 3.\n{edges}", i / 3);
            std::fs::write(dir.join("w.rofl"), text).unwrap();
            // (a whynot is answered by the run that takes the edit, and the world is written again)
            let args = ["whynot", "reach(n0, nowhere)", "w.rofl"];
            let (_, got, how) = rofl(&dir, "cache", &args);
            let (_, want, _) = rofl(&dir, &format!("fresh-{i}"), &args);
            assert_eq!(got, want, "edit {i}: {how}");
            let (_, got, _) = rofl(&dir, "cache", &["ask", "pair(n0, Y)", "--state", "w.rofl"]);
            let (_, want, _) = rofl(&dir, &format!("fresh-{i}"), &["ask", "pair(n0, Y)", "--state", "w.rofl"]);
            assert_eq!(got, want, "edit {i}, the world");
            // (a question waits for the world the one before left to be written)
            let both = [size_of("cache"), size_of(&format!("fresh-{i}"))];
            said.push((i, both[0], both[1], how));
        }
        assert!(said.iter().filter(|s| s.3.contains("by delta")).count() > 6, "{said:#?}");
        assert!(said.iter().all(|s| s.1 * 100 <= s.2 * 105), "{said:#?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
