//! AN EDIT IN ONE REQUEST (`rofl serve`'s `edit`): a set of base facts out and a set in, by delta, held after every
//! request to the world evaluated whole from the facts that remain (the rows of every relation, every book), and its
//! watch's `changes` held to the diff of `rows` before and after. A run in which no edit was taken by delta fails.
//! Planted: `edit_last_kept` (the last fact named out stays) turns it red.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Serve {
    child: Child,
    inp: ChildStdin,
    out: BufReader<ChildStdout>,
}

impl Serve {
    fn new() -> Serve {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (inp, out) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
        Serve { child, inp, out }
    }
    fn send(&mut self, r: &Value) -> Value {
        writeln!(self.inp, "{r}").unwrap();
        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }
    fn ask(&mut self, r: Value) -> Value {
        let v = self.send(&r);
        assert_eq!(v["ok"], json!(true), "{r} answered {v}");
        v
    }
    fn world(&mut self, text: &str) -> u64 {
        let id = self.ask(json!({ "op": "fresh" }))["session"].as_u64().unwrap();
        self.ask(json!({ "op": "load", "session": id, "rofl": text }));
        self.ask(json!({ "op": "evaluate", "session": id }));
        id
    }
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

type Rows = BTreeMap<(String, String), BTreeSet<String>>;
type Diff = BTreeMap<(String, String), (BTreeSet<String>, BTreeSet<String>)>;

fn read(s: &mut Serve, id: u64, rels: &[&str]) -> Rows {
    let mut out = Rows::new();
    for rel in rels {
        for f in s.ask(json!({ "op": "rows", "session": id, "rel": rel }))["facts"].as_array().unwrap() {
            out.entry((rel.to_string(), f["persp"].as_str().unwrap().to_string())).or_default().insert(f["args"].to_string());
        }
    }
    out
}

fn diff(before: &Rows, after: &Rows) -> Diff {
    let (mut out, empty) = (Diff::new(), BTreeSet::new());
    for k in before.keys().chain(after.keys()) {
        let (b, a) = (before.get(k).unwrap_or(&empty), after.get(k).unwrap_or(&empty));
        let (added, removed): (BTreeSet<String>, BTreeSet<String>) = (a.difference(b).cloned().collect(), b.difference(a).cloned().collect());
        if !added.is_empty() || !removed.is_empty() {
            out.insert(k.clone(), (added, removed));
        }
    }
    out
}

fn told(v: &Value) -> Diff {
    let mut out = Diff::new();
    for c in v["changes"].as_array().map_or(&[][..], |a| a.as_slice()) {
        let set = |k: &str| c[k].as_array().unwrap().iter().map(|x| x.to_string()).collect::<BTreeSet<_>>();
        let k = (c["rel"].as_str().unwrap().to_string(), c["book"].as_str().unwrap().to_string());
        assert!(out.insert(k, (set("added"), set("removed"))).is_none(), "a relation and book told twice: {v}");
    }
    out
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The programs, their relations, and one random base fact of each.
struct Program {
    rules: &'static str,
    rels: &'static [&'static str],
    fact: fn(&mut Rng) -> String,
}

const N: [&str; 5] = ["a", "b", "c", "d", "e"];

const PROGRAMS: [Program; 3] = [
    Program {
        rules: "node(a). node(b). node(c). node(d). node(e).\nreach(X, Y) :- edge(X, Y).\nreach(X, Z) :- reach(X, Y), edge(Y, Z).\nreached(Y) :- reach(_, Y).\nlonely(X) :- node(X), not reached(X).\nseen[ana](X) :- reach(a, X).\nseen[bo](X) :- reach(b, X).\n",
        rels: &["edge", "reach", "reached", "lonely", "seen"],
        fact: |r| format!("edge({}, {})", N[r.below(5)], N[r.below(5)]),
    },
    Program {
        rules: "grp(a). grp(b). grp(c).\ntotal(G, S) :- grp(G), S is sum(V ; K : sale(K, G, V)).\nn(G, M) :- grp(G), M is count(J : sale(J, G, _)).\nbig(G) :- total(G, S), S > 6.\n",
        rels: &["sale", "total", "n", "big"],
        fact: |r| format!("sale(k{}, {}, {})", r.below(9), ["a", "b", "c"][r.below(3)], 1 + r.below(5)),
    },
    Program {
        rules: "r(A, B) :- e(A, B).\nr(A, C) :- r(A, B), e(B, C).\nfree(A, B) :- r(A, B), not hit(B).\nhit(X) :- mark(X).\nhit(Y) :- mark(X), e(X, Y).\n",
        rels: &["e", "mark", "r", "free", "hit"],
        fact: |r| if r.below(4) == 0 { format!("mark({})", N[r.below(5)]) } else { format!("e({}, {})", N[r.below(5)], N[r.below(5)]) },
    },
];

/// serve on mesh evaluates the world whole on every change (`full` says so) until it takes changes by delta
/// (facts/worklist.rofl w_mesh20_serve_delta, owner's card 2026-12-10): the delta's own promises wait for it, the
/// rows held to the world evaluated whole do not.
const BY_DELTA: bool = true;
#[test]
fn an_edit_is_the_world_evaluated_whole_and_its_watch_the_diff() {
    let mut s = Serve::new();
    let (mut steps, mut by_delta) = (0, 0);
    for (p, prog) in PROGRAMS.iter().enumerate() {
        let mut r = Rng(0x9e3779b97f4a7c15 ^ ((p as u64 + 1) * 0x2545f4914f6cdd1d));
        let mut held: BTreeSet<String> = (0..8).map(|_| (prog.fact)(&mut r)).collect();
        let text = |held: &BTreeSet<String>| format!("{}{}", prog.rules, held.iter().map(|f| format!("{f}.\n")).collect::<String>());
        let id = s.world(&text(&held));
        let rels: Vec<Value> = prog.rels.iter().map(|r| json!({ "rel": r })).collect();
        s.ask(json!({ "op": "watch", "session": id, "rels": rels }));
        for _ in 0..25 {
            // a few of the facts held out, a few in, some of them the same
            let list: Vec<String> = held.iter().cloned().collect();
            let out: BTreeSet<String> = (0..r.below(5)).filter(|_| !list.is_empty()).map(|_| list[r.below(list.len())].clone()).collect();
            let mut add: BTreeSet<String> = (0..r.below(5)).map(|_| (prog.fact)(&mut r)).collect();
            if r.below(4) == 0 {
                add.extend(out.iter().take(1).cloned());
            }
            let req = json!({ "op": "edit", "session": id, "out": out, "rofl": add.iter().map(|f| format!("{f}.\n")).collect::<String>() });
            let before = read(&mut s, id, prog.rels);
            let v = s.ask(req.clone());
            let after = read(&mut s, id, prog.rels);
            assert_eq!(told(&v), diff(&before, &after), "{req}: told {v}");
            held.retain(|f| !out.contains(f));
            held.extend(add);
            let whole = s.world(&text(&held));
            assert_eq!(after, read(&mut s, whole, prog.rels), "{req} answered {v}: the rows differ from the world evaluated whole");
            s.ask(json!({ "op": "close", "session": whole }));
            steps += 1;
            if v["full"].is_null() {
                by_delta += 1;
            }
        }
    }
    eprintln!("{by_delta} of {steps} edits by delta");
    assert!(!BY_DELTA || by_delta * 2 > steps, "{by_delta} of {steps} edits by delta");
}

/// ONE PATH FOR A FACT OUT: `retract` of a fact is `edit` with that one fact in `out`, the same pass, so it answers the
/// same (`full`, `touched`) and its watch is told the same `changes`; both are the world evaluated whole without the
/// fact, and in these programs the pass is the set's.
#[test]
fn a_retract_is_an_edit_of_one_fact() {
    let mut s = Serve::new();
    let mut steps = 0;
    for (p, prog) in PROGRAMS.iter().enumerate() {
        let mut r = Rng(0x5851f42d4c957f2d ^ ((p as u64 + 1) * 0x2545f4914f6cdd1d));
        let mut held: BTreeSet<String> = (0..12).map(|_| (prog.fact)(&mut r)).collect();
        let text = |held: &BTreeSet<String>| format!("{}{}", prog.rules, held.iter().map(|f| format!("{f}.\n")).collect::<String>());
        let (a, b) = (s.world(&text(&held)), s.world(&text(&held)));
        let rels: Vec<Value> = prog.rels.iter().map(|r| json!({ "rel": r })).collect();
        for id in [a, b] {
            s.ask(json!({ "op": "watch", "session": id, "rels": rels }));
        }
        while held.len() > 2 {
            let list: Vec<String> = held.iter().cloned().collect();
            let f = list[r.below(list.len())].clone();
            let before = read(&mut s, a, prog.rels);
            let va = s.ask(json!({ "op": "retract", "session": a, "query": f }));
            let vb = s.ask(json!({ "op": "edit", "session": b, "out": [f] }));
            for k in ["full", "touched", "pass", "changes"] {
                assert_eq!(va[k], vb[k], "{f}: retract answered {va}, edit {vb}: {k} differs");
            }
            // (none of these programs is one the set's pass refuses: each fact goes by it)
            if BY_DELTA {
                assert_eq!(va["pass"], json!("set"), "{f}: retract answered {va}: the pass differs");
            }
            held.remove(&f);
            let after = read(&mut s, a, prog.rels);
            assert_eq!(told(&va), diff(&before, &after), "retract {f}: told {va}");
            let whole = s.world(&text(&held));
            assert_eq!(after, read(&mut s, whole, prog.rels), "retract {f} answered {va}: the rows differ from the world evaluated whole");
            s.ask(json!({ "op": "close", "session": whole }));
            steps += 1;
        }
    }
    assert!(steps > 20, "{steps} retractions");
}

#[test]
fn an_edit_naming_no_fact_is_refused_and_touches_nothing() {
    let mut s = Serve::new();
    let id = s.world("edge(a, b). edge(b, c).\nreach(X, Y) :- edge(X, Y).\n");
    let v = s.send(&json!({ "op": "edit", "session": id, "out": ["edge(a, b)", "edge(z, z)"], "rofl": "edge(c, d)." }));
    assert_ne!(v["ok"], json!(true), "{v}");
    let v = s.send(&json!({ "op": "edit", "session": id, "out": ["reach(a, b)"] }));
    assert_ne!(v["ok"], json!(true), "a derived fact named out: {v}");
    let rows = read(&mut s, id, &["edge", "reach"]);
    assert_eq!(rows.values().map(|r| r.len()).sum::<usize>(), 4, "{rows:?}");
}

/// FACTS TAKEN OUT IN ONE PASS go with what each alone takes: the marks a load wrote for the last of a relation or a book.
#[test]
fn facts_out_in_one_pass_leave_what_each_alone_does() {
    let text = "q(X) :- a(X).\nr(X) :- b[k1](X), not a(X).\na(x1). a(x2). b[k1](x1). b[k1](x2). b[k1](x3). c[k2](x1).\n";
    for out in [&["a(x1)", "a(x2)"][..], &["a(x1)", "b[k1](x1)"], &["b[k1](x1)", "b[k1](x2)", "b[k1](x3)", "c[k2](x1)"]] {
        let state = |once: bool| {
            let mut s = rofl::session::Session::fresh(1_000_000);
            s.load(text, None).unwrap();
            if once {
                assert!(s.retract_plain(out), "{out:?}");
            } else {
                out.iter().for_each(|q| s.retract(q).unwrap());
            }
            s.evaluate().unwrap();
            s.eval.canonical_state()
        };
        assert_eq!(state(true), state(false), "{out:?}");
    }
    let mut s = rofl::session::Session::fresh(1_000_000);
    s.load(text, None).unwrap();
    for out in [&["a(x1)", "a(x1)"][..], &["a(x1)", "q(x2)"], &["a(x1)", "a(x9)"]] {
        assert!(!s.retract_plain(out), "{out:?}");
    }
}
