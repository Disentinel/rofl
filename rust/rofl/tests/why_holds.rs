//! What a question says of a fact that holds, where the rows alone do not say it: a tree's closure, a tick, a relation
//! answered on demand, the cone of `asks`, an atom left undefined.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const TREE: &str = "e(n1, n2). e(n2, n3).\nedge(P, C) :- e(P, C).\ntree edge(P, C) closure reach.\n";
const TICKS: &str = "d(x, y).\nd(x, z)@next :- d(x, y).\nsaid(X, Y) :- d(X, Y).\ntag n(A, counting N).\nn(A, N) :- d(A, _).\nn(A, N)@next :- n(A, _).\n";

fn write(name: &str, text: &str) -> String {
    let d = std::env::temp_dir().join(format!("rofl-why-holds-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join(name);
    std::fs::write(&f, text).unwrap();
    f.to_string_lossy().into_owned()
}

fn rofl(args: &[&str]) -> (i32, String) {
    let cache = std::env::temp_dir().join(format!("rofl-why-holds-{}/cache", std::process::id()));
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).env("XDG_CACHE_HOME", cache).output().unwrap();
    (o.status.code().unwrap_or(-1), String::from_utf8(o.stdout).unwrap())
}

#[test]
fn a_trees_closure_is_answered_anew_and_from_the_kept_world() {
    let f = write("tree.rofl", TREE);
    let k = write("tree.mesh", "");
    std::fs::remove_file(&k).unwrap();
    for _ in 0..2 {
        assert_eq!(rofl(&["load", "--kept", &k, "--ask", "reach(n1, X)", &f]).1.trim(), "X = n2\nX = n3");
        let (code, why) = rofl(&["load", "--kept", &k, "--why", "reach(n1, n3)", &f]);
        assert_eq!(code, 0, "{why}");
        assert!(why.starts_with("reach[main](n1,n3)  <= ") && why.contains("\n  edge[main](n2,n3)  <= "), "{why}");
        assert_eq!(rofl(&["load", "--kept", &k, "--whynot", "reach(n1, n3)", &f]).1.trim(), "reach(n1, n3) holds; nothing to demonstrate");
    }
    // a premise that is a pair of the closure is met, and the walk stops at the one after it
    let g = write("tree-read.rofl", &format!("{TREE}far(X) :- reach(n1, X), last(X).\n"));
    let (_, t) = rofl(&["whynot", "far(n3)", &g]);
    assert!(t.contains("failed premise: last[main](n3)"), "{t}");
}

#[test]
fn the_last_tick_is_asked_with_its_rules_run() {
    let f = write("ticks.rofl", TICKS);
    let at = |q: &str, l: &str| rofl(&["load", "--ticks", "1", q, l, &f]).1;
    assert_eq!(at("--ask", "said(x, Y)").trim(), "Y = z");
    assert!(at("--why", "said(x, z)").starts_with("said[main](x,z)  <= "));
    // the derivation the first tick staged counts beside the one of this tick
    assert_eq!(at("--ask", "n(x, N)").trim(), "N = 2");
    assert!(at("--why", "n(x, 2)").starts_with("n[main](x,2) [tag counting: the sum of 2 derivations]"));
}

fn serve(reqs: &[Value]) -> Vec<Value> {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut i = c.stdin.take().unwrap();
    for r in reqs {
        writeln!(i, "{r}").unwrap();
    }
    drop(i);
    let a = BufReader::new(c.stdout.take().unwrap()).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect();
    c.wait().unwrap();
    a
}

#[test]
fn serve_tells_of_the_tick_it_is_at() {
    let why = |l: &str| json!({ "op": "why", "session": 1, "query": l });
    let a = serve(&[json!({ "op": "fresh" }), json!({ "op": "load", "session": 1, "rofl": TICKS }), why("said(x, y)"), json!({ "op": "tick", "session": 1 }), why("said(x, z)"), why("n(x, 2)"), why("said(x, y)")]);
    assert_eq!([2, 4, 5, 6].map(|n| a[n]["ok"].as_bool().unwrap()), [true, true, true, false], "{a:?}");
}

#[test]
fn a_question_outside_the_cone_is_refused_and_one_a_rule_asks_is_in_it() {
    let f = write("asks.rofl", "asks(a).\ns(1).\na(X) :- s(X).\nb(X) :- s(X).\ny(X) :- s(X).\nexplain_request(why, y(X)) :- a(X).\n");
    for q in ["--why", "--whynot"] {
        let (code, t) = rofl(&["load", q, "b(1)", &f]);
        assert!(code == 4 && t.starts_with("'b' is outside the asked cone"), "{code} {t}");
    }
    assert_eq!(rofl(&["load", "--ask", "y(X)", &f]).1.trim(), "X = 1");
}

#[test]
fn a_call_answered_on_demand_holds_what_it_unfolds_to() {
    let f = write("demand.rofl", "node(a). node(b).\nany(X, Y) :- node(X).\nr(X) :- any(X, 5).\n");
    let (code, t) = rofl(&["load", "--why", "any(a, 7)", &f]);
    assert!(code == 0 && t.starts_with("any[main](a,7)  <= "), "{code} {t}");
}

#[test]
fn a_why_of_an_undefined_atom_walks_the_circle_that_left_it_so() {
    let f = write("win.rofl", "semantics(well_founded).\nm(a, b). m(b, a).\nwin(X) :- m(X, Y), not win(Y).\n");
    let (code, t) = rofl(&["load", "--why", "unknown(win(a))", &f]);
    assert_eq!(code, 0, "{t}");
    for part in ["not win[main](b) [undefined]", "unknown[main](win(a)) [cycle]", "unfounded set: win[main](a), win[main](b)"] {
        assert!(t.contains(part), "{t}");
    }
}

#[test]
fn an_excise_of_a_sealed_world_names_what_rested_on_the_fact() {
    let f = write("sealed.rofl", "sealed(provenance).\nedb(p).\np(a). p(b).\nq(X) :- p(X).\nr(X) :- q(X).\n");
    assert_eq!(rofl(&["load", "--excise", "p(a)", &f]).1.trim(), "- p[main](a)\n- q[main](a)\n- r[main](a)");
}

#[test]
fn serve_goes_on_after_a_retraction_that_leaves_an_unknown() {
    // the short edge gone, the sum over the long one passes the integers
    let w = "edb(e).\ne(h, i, 1).\ne(h, i, 1152921504606846975).\ne(i, j, 5).\nlattice far(A, C, min D).\nfar(A, C, D) :- e(A, C, D).\nfar(A, C, D) :- far(A, B, D1), e(B, C, W), D is D1 + W.\n";
    let a = serve(&[json!({ "op": "fresh" }), json!({ "op": "load", "session": 1, "rofl": w }), json!({ "op": "evaluate", "session": 1 }),
        json!({ "op": "retract", "session": 1, "query": "e(h, i, 1)" }), json!({ "op": "ask", "session": 1, "query": "far(h, X, D)" })]);
    assert!(a.iter().all(|r| r["ok"] == json!(true)), "{a:?}");
    assert_eq!((a[4]["rows"].as_array().unwrap().len(), a[4]["shrugs"].as_array().unwrap().len()), (1, 1), "{a:?}");
}

#[test]
fn an_excise_after_ticks_names_only_what_rested_on_the_fact() {
    let f = write("ticks-excise.rofl", "p(a). q(a).\np(X)@next :- p(X).\nq(X)@next :- q(X).\nr(X) :- p(X).\ns(X)@next :- p(X).\ns(X)@next :- s(X).\nt(X)@next :- q(X).\n");
    for q in [&[][..], &["--ask", "r(X)"][..]] {
        let (_, t) = rofl(&[&["load", "--ticks", "2"][..], q, &["--excise", "p(a)", &f][..]].concat());
        let said: Vec<&str> = t.lines().filter(|l| l.starts_with(['-', '+'])).collect();
        assert!(said.contains(&"- p[main](a)") && said.contains(&"- r[main](a)") && said.iter().all(|l| l.starts_with('-') && !l.contains("t[main]") && !l.contains("sees")), "{t}");
    }
}

/// One edge of the tree has an end no one knows (its child overflows): beside it stands a second tree.
const HOLED: &str = "b(1152921504606846975).\ne(a, b). e(b, c). e(x, y).\nedge(P, C) :- e(P, C).\nedge(c, G) :- b(X), G is X + 1.\ntree edge(P, C) closure reach.\nfrom_x(D) :- reach(x, D).\nno_way(X) :- e(X, _), not reach(y, X).\n";

#[test]
fn an_edge_with_an_unknown_end_leaves_unknown_what_it_may_reach_and_no_more() {
    let f = write("holed.rofl", HOLED);
    let k = write("holed.mesh", "");
    std::fs::remove_file(&k).unwrap();
    let asks = ["reach(a, X)", "reach(c, b)", "reach(x, D)", "from_x(D)", "no_way(x)"];
    let args: Vec<&str> = ["load", "--kept", &k].into_iter().chain(asks.iter().flat_map(|q| ["--ask", q])).chain([f.as_str()]).collect();
    for _ in 0..2 {
        let (_, t) = rofl(&args);
        let told: Vec<&str> = t.split("\n\n").map(str::trim).collect();
        assert!(told[0].starts_with("X = b\nX = c\n? X = _  reach(a, _) is a shrug: "), "{t}");
        assert!(told[1].starts_with("? true  reach(c, b) is a shrug: "), "{t}");
        assert_eq!(told[2..5], ["D = y", "D = y", "true"], "{t}");
    }
    let (_, t) = rofl(&["load", "--whynot", "reach(c, b)", &f]);
    assert!(t.starts_with("whynot reach[main](c,b): no answer, a shrug\n"), "{t}");
}

#[test]
fn what_a_rule_that_reads_shrugs_leaves_unknown_is_a_shrug() {
    let f = write("reads-shrug.rofl", "v(a, oops). n(z).\nw(X, Y) :- v(X, V), Y is V + 1.\nseen(R) :- n(R), shrug[$kernel](w(_, _), _, _).\nbad(R) :- n(R), not seen(R).\nbad(z) :- w(_, _).\n");
    let (_, t) = rofl(&["load", "--why", "bad(z)", "--ask", "bad(X)", &f]);
    assert!(t.starts_with("bad(z) is a shrug: "), "{t}");
    assert!(t.contains("\n? X = z  bad(z) is a shrug: "), "{t}");
}

#[test]
fn an_answer_for_any_value_is_one_however_the_world_is_asked() {
    let text = "n(c). v(c, 1).\nd(C, Y) :- n(C), v(C, D).\nr(C) :- n(C), d(C, C).\n";
    let f = write("any.rofl", text);
    // anew, from the world kept, and from the one that stays live
    for q in ["r(C)", "d(c, zz)", "d(c, zz)"] {
        assert_eq!(rofl(&["ask", q, &f]).1.trim(), if q == "r(C)" { "C = c" } else { "true" });
    }
    rofl(&["down"]);
    let k = write("any.mesh", "");
    std::fs::remove_file(&k).unwrap();
    for _ in 0..2 {
        assert_eq!(rofl(&["load", "--kept", &k, "--ask", "d(c, zz)", &f]).1.trim(), "true");
    }
    let a = serve(&[json!({"op": "fresh"}), json!({"op": "load", "session": 1, "rofl": text}), json!({"op": "evaluate", "session": 1}), json!({"op": "ask", "session": 1, "query": "d(c, zz)"})]);
    assert_eq!(a[3]["rows"], json!([[]]), "{a:?}");
}

#[test]
fn a_variable_inside_a_term_is_asked_like_any_other() {
    let text = "u(f(a), a). u(f(b), 1). u(c, 1). u(g(f(a), b), a).\nlattice m(K, max D).\nm(f(X), 1) :- u(f(X), _).\nn(c). v(c, 1).\nd(f(C), Y) :- n(C), v(C, D).\n";
    let want = [
        ("u(f(X), Y)", "X = a, Y = a\nX = b, Y = 1"),
        ("u(f(X), X)", "X = a"),
        ("u(g(f(X), Y), X)", "X = a, Y = b"),
        ("u(g(X, Y), Z)", "X = f(a), Y = b, Z = a"),
        ("m(f(X), Y)", "X = a, Y = 1\nX = b, Y = 1"),
        // no rule calls it, and it is answered for any value all the same
        ("d(f(X), zz)", "X = c"),
    ];
    let f = write("inside.rofl", text);
    let k = write("inside.mesh", "");
    std::fs::remove_file(&k).unwrap();
    let args: Vec<&str> = ["load", "--kept", &k].into_iter().chain(want.iter().flat_map(|q| ["--ask", q.0])).chain([f.as_str()]).collect();
    for _ in 0..2 {
        let (_, t) = rofl(&args);
        assert_eq!(t.split("\n\n").map(str::trim).filter(|x| !x.is_empty()).collect::<Vec<_>>(), want.map(|q| q.1), "{t}");
    }
    for (q, a) in want {
        // anew, and from the world that stays live
        for _ in 0..2 {
            assert_eq!(rofl(&["ask", q, &f]).1.trim(), a, "{q}");
        }
        let s = serve(&[json!({"op": "fresh"}), json!({"op": "load", "session": 1, "rofl": text}), json!({"op": "evaluate", "session": 1}), json!({"op": "ask", "session": 1, "query": q})]);
        assert_eq!(s[3]["rows"].as_array().map(Vec::len), Some(a.lines().count()), "{q}: {s:?}");
    }
    let v = write("inside.vol", "");
    rofl(&["load", "--out", &v, "--ask", "u(f(X), Y)", &f]);
    assert_eq!(std::fs::read_to_string(&v).unwrap().lines().filter(|l| l.contains("u[main]")).count(), 2);
}

#[test]
fn what_is_written_only_for_a_reader_is_written_for_a_question() {
    let text = "e(a, b). e(b, c). w(a, 1). w(a, 2).\np(X, Y) :- e(X, Y).\np(X, Z) :- e(X, Y), p(Y, Z).\ns(X, N) :- e(X, _), N is sum(W ; W : w(X, W)).\n";
    let f = write("ledgers.rofl", text);
    let asks = [("derived_by($fact(p, B, L), R, T)", 3), ("agg_cell(C, V, H)", 2), ("agg_sealed(C, R, T)", 2)];
    for (q, n) in asks {
        for _ in 0..2 {
            let (_, t) = rofl(&["ask", q, &f]);
            assert_eq!(t.trim().lines().filter(|l| !l.starts_with(' ')).count(), n, "{q}: {t}");
        }
        let s = serve(&[json!({"op": "fresh"}), json!({"op": "load", "session": 1, "rofl": text}), json!({"op": "evaluate", "session": 1}), json!({"op": "ask", "session": 1, "query": q})]);
        assert_eq!(s[3]["rows"].as_array().map(Vec::len), Some(n), "{q}: {s:?}");
    }
    // a world that says it keeps none answers that, not that there are none
    let f = write("sealed-ledger.rofl", &format!("sealed(provenance).\n{text}"));
    for _ in 0..2 {
        let (code, t) = rofl(&["ask", "derived_by(F, R, T)", &f]);
        assert_eq!(code, 5, "{t}");
        assert!(t.contains("[partial: the world says sealed(provenance), so it keeps no rows of this relation"), "{t}");
    }
}

#[test]
fn an_excise_a_budget_cut_short_says_so() {
    let text = "n(0). gate(on).\nn(Y) :- n(X), X < 200, not off(X), Y is X + 1.\noff(3) :- gate(on).\n";
    let f = write("cut-excise.rofl", text);
    let (code, t) = rofl(&["load", "--budget", "60", "--excise", "gate(on)", &f]);
    assert_eq!(code, 5, "{t}");
    assert!(t.contains("[partial: a world stopped at its budget, spent("), "{t}");
    let (code, t) = rofl(&["load", "--excise", "gate(on)", &f]);
    assert_eq!(code, 0, "{t}");
    assert!(!t.contains("[partial"), "{t}");
}

#[test]
fn a_set_is_asked_however_it_is_written() {
    let text = "h(set(a, b)).\n";
    let f = write("sets.rofl", text);
    for _ in 0..2 {
        assert_eq!(rofl(&["ask", "h(set(b, a))", &f]).1.trim(), "true");
        // which spelling a set with a variable has is not known before the variable is
        let (code, t) = rofl(&["ask", "h(set(X, a))", &f]);
        assert_eq!(code, 4, "{t}");
        assert!(t.contains("is a set written with a variable"), "{t}");
    }
}

#[test]
fn an_excise_of_a_world_with_ticks_begins_at_its_first() {
    // what the last tick held as unknown is read by the next one: left to the excise's own first tick, it refused it
    let text = "edb(k). edb(v). edb(spare).\nk(a). v(a, oops). spare(x).\nn(K, N) :- k(K), N is sum(X ; K2 : v(K, X), K2 = K).\nwas(A)@next :- shrug(A, _, _).\nwas(A)@next :- was(A).\nk(X)@next :- k(X).\nv(X, Y)@next :- v(X, Y).\n";
    let f = write("tick-excise.rofl", text);
    let (code, t) = rofl(&["load", "--ticks", "2", "--excise", "spare(x)", "--ask", "k(X)", &f]);
    assert_eq!(code, 0, "{t}");
    assert!(t.ends_with("X = a\n\n"), "{t}");
}

#[test]
fn an_excise_refused_leaves_the_other_questions_their_answers() {
    // a row of the world's own profile: the evaluation without it has another
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fs = ["models/engine/profile.rofl", "examples/checks/profile-hub.rofl"].map(|f| root.join(f).to_string_lossy().into_owned());
    let (_, t) = rofl(&["load", "--ask", "read[profile](R, 2, 0)", &fs[0], &fs[1]]);
    let r = t.lines().find_map(|l| l.strip_prefix("R = ")).expect(&t);
    let (code, t) = rofl(&["load", "--excise", &format!("read[profile]({r},2,0)"), "--ask", "edb(rule)", &fs[0], &fs[1]]);
    assert_eq!(code, 4, "{t}");
    assert!(t.contains(" is not a base fact") && t.ends_with("true\n\n"), "{t}");
}

#[test]
fn what_is_written_for_a_question_is_of_the_tick_it_is_asked_at() {
    let f = write("ledger-tick.rofl", "e(0).\ne(Y)@next :- e(X), Y is X + 1.\np(X) :- e(X).\n");
    let (_, t) = rofl(&["load", "--ticks", "2", "--ask", "derived_by($fact(p, B, L), R, T)", &f]);
    assert!(t.lines().rfind(|l| l.starts_with("B = ")).is_some_and(|l| l.ends_with("T = 2")), "{t}");
}

#[test]
fn a_run_with_explain_keeps_the_derivations_of_the_ticks_before() {
    let f = write("ledger-explain.rofl", "e(0).\ne(Y)@next :- e(X), Y is X + 1.\np(X) :- e(X).\n");
    let (_, t) = rofl(&["load", "--ticks", "2", "--explain", "--ask", "derived_by($fact(p, B, L), R, T)", &f]);
    assert!(["T = 0", "T = 1", "T = 2"].iter().all(|x| t.contains(x)), "{t}");
}

const HOLE: &str = "k(a, 1). k(b, oops).\nw(X, Y)@next :- k(X, N), Y is N + 1.\nr(X) :- w(X, Y), Y > 0.\nr1(X)@next :- r(X).\nk(c, Y)@next :- k(a, N), Y is N + 1.\n";

#[test]
fn what_the_first_tick_left_unknown_is_not_a_fact_of_the_ticks_after() {
    let f = write("hole-ticks.rofl", HOLE);
    let row = |v: &Value| -> Vec<String> {
        let mut r: Vec<String> = v["rows"].as_array().unwrap_or(&vec![]).iter().map(|x| x.to_string()).collect();
        r.sort();
        r
    };
    for ticks in 0..3 {
        // serve that ticked and serve that was raised at the tick say one thing
        let mut reqs = vec![json!({ "op": "fresh" }), json!({ "op": "load", "session": 1, "rofl": HOLE })];
        reqs.extend((0..ticks).map(|_| json!({ "op": "tick", "session": 1 })));
        reqs.push(json!({ "op": "ask", "session": 1, "query": "shrug[$kernel](A, B, C)" }));
        let asked = row(serve(&reqs).last().unwrap());
        let (_, t) = rofl(&["load", "--ticks", &ticks.to_string(), "--ask", "shrug[$kernel](A, B, C)", &f]);
        let loaded = t.lines().filter(|l| l.starts_with("A = ")).count();
        assert_eq!(asked.len(), loaded, "tick {ticks}: {asked:?}\n{t}");
    }
}

#[test]
fn a_call_of_a_proof_is_proved_and_no_engine_word_is_said() {
    let f = write("open-proof.rofl", "n(a). n(b). m(b).\np(X, Y) :- m(X).\nq(X) :- n(X), p(X, c).\n");
    let (code, t) = rofl(&["load", "--why", "q(b)", &f]);
    assert_eq!(code, 0, "{t}");
    assert!(t.contains("m[main](b) [axiom]") && !t.contains("[builtin]"), "{t}");
}

#[test]
fn a_why_that_is_no_literal_is_refused() {
    let f = write("unparsed.rofl", "p() :- q(a).\nq(a).\n");
    assert_eq!(rofl(&["load", "--why", "p", &f]).0, 4);
    assert_eq!(rofl(&["load", "--why", "p()", &f]).0, 0);
}

#[test]
fn a_group_a_hole_holds_is_a_cell() {
    let f = write("held-cell.rofl", "m(g1, 1). m(g2, oops).\nv(G, Y) :- m(G, X), Y is X + 1.\nc(G, N) :- N is count(Y : v(G, Y)).\n");
    let (_, t) = rofl(&["load", "--ask", "agg_sealed[$kernel](C, R, N)", &f]);
    assert!(t.contains("$cons(g1,$nil)") && t.contains("$cons(g2,$nil)"), "{t}");
}

/// What a world given in columns (`rofl scan`, a scanner) answers on demand is asked, and told why, from its kept file
/// without an evaluation: over a graph with cycles, whose proof goes round none.
#[test]
fn a_recursion_on_demand_is_told_from_the_kept_world() {
    let edges = [("a", "b"), ("b", "c"), ("c", "a0"), ("a0", "c"), ("c", "b"), ("c", "z")];
    let names = ["a", "b", "c", "a0", "z"];
    let rows = |of: fn(&(&'static str, &'static str)) -> &'static str| edges.iter().map(|e| names.iter().position(|n| *n == of(e)).unwrap().to_string()).collect::<Vec<_>>().join(" ");
    let facts = format!("-- rofl columns 1\nT {}\n{}\nR edge - 2 {}\n{}\n{}\n", names.len(), names.iter().map(|n| format!("s {n}")).collect::<Vec<_>>().join("\n"), edges.len(), rows(|e| e.0), rows(|e| e.1));
    let f = write("facts.rofl", &facts);
    let r = write("from.rofl", "from(N, Y) :- _ is type_of(N), edge(N, Y).\nfrom(N, Y) :- _ is type_of(N), edge(X, Y), from(N, X).\nlast(X) :- edge(_, X), X != \"c\".\n");
    let tree = write("under.rofl", "once(X, Y) :- edge(X, Y), X = \"a\".\ntree once(X, Y) closure under.\nleaf(X) :- under(\"a\", X).\n");
    let of = |rules: &str, verb: &str, q: &str| {
        let cache = std::env::temp_dir().join(format!("rofl-why-holds-{}/called", std::process::id()));
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args([verb, q, rules, &f]).env("XDG_CACHE_HOME", cache).output().unwrap();
        (String::from_utf8(o.stdout).unwrap().trim().to_string(), String::from_utf8(o.stderr).unwrap())
    };
    let all = "Y = \"a0\"\nY = \"b\"\nY = \"c\"\nY = \"z\"";
    assert_eq!(of(&r, "ask", "from(\"a\", Y)").0, all);
    let kept = |rules: &str, verb: &str, q: &str| {
        let (out, err) = of(rules, verb, q);
        assert!(err.contains("in place: nothing evaluated"), "{verb} {q}: {err}");
        out
    };
    assert_eq!(kept(&r, "ask", "from(\"a\", Y)"), all);
    let why = kept(&r, "why", "from(\"a\", \"z\")");
    let through: Vec<&str> = why.lines().filter_map(|l| l.trim().strip_prefix("from[main](\"a\",")).filter_map(|l| l.split(')').next()).collect();
    assert_eq!(through, ["\"z\"", "\"c\"", "\"b\""], "{why}");
    assert!(kept(&r, "why", "from(\"a\", \"q\")").contains("does not hold"));
    assert!(kept(&r, "whynot", "from(\"a\", \"q\")").contains("failed premise: edge[main]("));
    // a question the kept rules leave out takes the world on once, and the next such question walks it in place
    let (out, err) = of(&r, "whynot", "last(\"c\")");
    assert!(err.contains("1 relation evaluated again (the change is in last[main])"), "{err}");
    assert_eq!(kept(&r, "whynot", "last(\"c\")"), out);
    assert_eq!(kept(&r, "why", "from(\"a\", \"z\")"), why);
    // and a world that declares a tree is walked in place as any other
    assert_eq!(of(&tree, "ask", "leaf(X)").0, "X = \"b\"");
    assert!(kept(&tree, "why", "leaf(\"b\")").contains("under[main](\"a\",\"b\")"));
}

/// A fact two rules staged is cited by both once its tick is over, each derivation at the tick it holds in.
#[test]
fn a_past_fact_names_every_rule_that_held_it() {
    let f = write("held-twice.rofl", "edb(a). edb(b).\na(1). b(1).\na(X)@next :- a(X).\nb(X)@next :- b(X).\nh(X)@next :- a(X).\nh(X)@next :- b(X).\nlast(X)@next :- h(X).\n");
    let (_, t) = rofl(&["load", "--ticks", "2", "--why", "last(1)", &f]);
    let past = t.lines().nth(1).unwrap_or_default();
    assert!(past.trim_start().starts_with("h[main](1)  <= r") && past.contains(", r") && past.ends_with("@tick 1 [past tick]"), "{t}");
    let (_, t) = rofl(&["load", "--ticks", "2", "--why-all", "h(1)", &f]);
    assert!(t.lines().any(|l| l.starts_with("  #2 <= r") && l.ends_with("@tick 2 [another derivation]")), "{t}");
}

/// A cell decided though a member's group is not known says the unknown it does not depend on.
#[test]
fn a_cell_decided_over_an_unknown_says_so() {
    let f = write("same-under.rofl", "edb(la). edb(big).\nbig(1152921504606846975).\nla(g1, a, 5).\nl(G, X, V) :- la(G, X, V).\nl(G, c, 4) :- big(B), G is B + 1.\nn(G, S) :- S is sum(W ; X : l(G, X, W)).\ntot(S) :- S is sum(N ; G : n(G, N)).\n");
    let (_, t) = rofl(&["load", "--why", "tot(9)", &f]);
    assert!(t.contains("[aggregate: no member known, the same under every value of _[l(_, c, 4).0], sealed n]"), "{t}");
}

#[test]
fn a_sealed_world_told_facts_in_columns_says_why_as_load_does() {
    let rules = "sealed(provenance).\nedb(e).\nview v(X, Y).\nv(X, Y) :- e(X, Y).\np(X) :- v(X, _).\nq(X) :- p(X).\n";
    let columns = "-- rofl columns 1\nT 2\na a\na b\nR e - 2 1\n0\n1\n";
    let (r, c) = (write("sealed.rofl", rules), write("columns.rofl", columns));
    let why = |l: &str| json!({ "op": "why", "session": 1, "query": l });
    let asked = ["q(a)", "e(a, b)", "v(a, b)"];
    let mut said = vec![json!({ "op": "fresh" }), json!({ "op": "load", "session": 1, "rofl": rules }), json!({ "op": "load", "session": 1, "rofl": columns })];
    said.extend(asked.map(why));
    // (and of the world as it stands after a change)
    said.extend([json!({ "op": "assert", "session": 1, "rofl": "e(b, a)." }), why("q(b)"), why("q(c)")]);
    let a = serve(&said);
    for (q, a) in asked.iter().zip(&a[3..]) {
        assert_eq!(a["text"].as_str().unwrap_or_default().trim(), rofl(&["load", "--why", q, &r, &c]).1.trim(), "{q}: {a}");
    }
    assert!(a[7]["text"].as_str().is_some_and(|t| t.contains("e[main](b,a) [axiom]")), "{}", a[7]);
    assert!(a[8]["error"].as_str().is_some_and(|t| t.starts_with("q(c) does not hold") || t.starts_with("q[main](c) does not hold")), "{}", a[8]);
}
