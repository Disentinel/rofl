//! EVERY WAY TO ONE ANSWER GIVES THAT ANSWER. Worlds made at random, with faults and unknowns in them: evaluated by one
//! worker and by several, with their statements in another order and another file, asked relation by relation over the
//! world kept for the question before, and made step by step in `rofl serve`. Then the worlds this found, each a place
//! where the engine said less than it knew, said it without a word, or never ended.
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// How long a run of a world this small may take before it counts as one that never ends.
const ENDS: Duration = Duration::from_secs(20);

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
    fn of<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
    fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            xs.swap(i, self.below(i + 1));
        }
    }
}

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("rofl-one-answer-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn write(&self, file: &str, text: &str) -> &Dir {
        std::fs::write(self.0.join(file), text).unwrap();
        self
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        c.args(args).current_dir(&self.0).env("XDG_CACHE_HOME", self.0.join("cache"));
        c
    }
    /// The exit, stdout and stderr of `rofl ARGS`; a run that does not end is red.
    fn rofl_on(&self, workers: usize, args: &[&str]) -> (i32, String, String) {
        // (to files: a world raised to stay live holds what it was started with)
        let (o, e) = (self.0.join("said.out"), self.0.join("said.err"));
        let file = |p| std::fs::File::create(p).unwrap();
        let mut c = self.command(args).env("ROFL_JOBS", workers.to_string()).stdout(file(&o)).stderr(file(&e)).spawn().unwrap();
        let t0 = std::time::Instant::now();
        let code = loop {
            if let Some(s) = c.try_wait().unwrap() {
                break s.code().unwrap_or(-1);
            }
            if t0.elapsed() > ENDS {
                let _ = c.kill();
                let _ = c.wait();
                panic!("{}: rofl {args:?} on {workers} workers does not end", self.0.display());
            }
            std::thread::sleep(Duration::from_millis(2));
        };
        let text = |p| String::from_utf8_lossy(&std::fs::read(p).unwrap()).into_owned();
        (code, text(&o), text(&e))
    }
    fn rofl(&self, args: &[&str]) -> (i32, String, String) {
        self.rofl_on(4, args)
    }
    /// What the state says of the world's own relations, its holes and its shrugs.
    fn state(&self, workers: usize, files: &[&str]) -> BTreeSet<String> {
        let args: Vec<&str> = std::iter::once("load").chain(files.iter().copied()).collect();
        let (code, out, err) = self.rofl_on(workers, &args);
        assert_eq!(code, 0, "{}: {args:?}: {err}", self.0.display());
        own(&out)
    }
    fn keys(&self, question: &str, file: &str) -> BTreeSet<String> {
        let (code, out, err) = self.rofl(&["ask", "--json", question, file]);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|_| panic!("{}: {question}: exit {code}: {out}{err}", self.0.display()));
        v["keys"].as_array().unwrap_or(&Vec::new()).iter().map(|k| k.as_str().unwrap().to_string()).collect()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = self.command(&["down"]).output();
        if !std::thread::panicking() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn own(state: &str) -> BTreeSet<String> {
    let line = |l: &str| [" timeless ", " tick "].iter().find_map(|w| l.split_once(w)).map_or(l, |x| x.0).to_string();
    state.lines().filter(|l| l.split('(').next().is_some_and(|n| n.ends_with("[main]") && !n.contains(' ')) && !["edb[", "authority[", "reserved[", "mode["].iter().any(|k| l.starts_with(k)) || l.starts_with("hole[") || l.starts_with("shrug[")).map(line).collect()
}

/// `rofl serve` over one file, a request at a time.
struct Serve(Child, ChildStdin, Receiver<String>);

impl Serve {
    fn over(d: &Dir, file: &str) -> Serve {
        let mut c = d.command(&["serve", file]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let (inp, out) = (c.stdin.take().unwrap(), c.stdout.take().unwrap());
        let (tx, rx) = channel();
        std::thread::spawn(move || BufReader::new(out).lines().map_while(Result::ok).try_for_each(|l| tx.send(l)));
        Serve(c, inp, rx)
    }
    fn says(&mut self, request: serde_json::Value) -> serde_json::Value {
        let v = self.told(request.clone());
        assert_eq!(v["ok"], true, "{request}: {v}");
        v
    }
    fn told(&mut self, mut request: serde_json::Value) -> serde_json::Value {
        if request["session"].is_null() {
            request["session"] = 1.into();
        }
        writeln!(self.1, "{request}").unwrap();
        let said = self.2.recv_timeout(ENDS).unwrap_or_else(|_| panic!("rofl serve does not answer {request}"));
        serde_json::from_str(&said).unwrap()
    }
    fn state(&mut self) -> BTreeSet<String> {
        own(self.says(serde_json::json!({ "op": "state" }))["state"].as_str().unwrap())
    }
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn fact(r: &mut Rng) -> String {
    let v = ["a", "b", "c", "d", "0", "2", "k(a, b)", "\"a\""];
    match r.below(4) {
        0 | 1 => format!("e({}, {}).", r.of(&v[..4]), r.of(&v[..4])),
        2 => format!("t({}, {}).", r.of(&v), r.of(&v)),
        _ => format!("w({}, {}).", r.of(&v[..4]), r.of(&["0", "1", "2", "3", "c"])),
    }
}

/// A rule of `p0`..`p3` or of `best`: a negation and a fold read what is below, so that every world has its strata.
/// Arithmetic over an atom, a division by 0 and a fold over mixed values leave holes.
fn rule(r: &mut Rng) -> String {
    let h = r.below(4);
    let mut upto = |n: usize| match r.below(n + 3) { 0 => "e".to_string(), 1 => "t".to_string(), 2 => "w".to_string(), i => format!("p{}", i - 3) };
    let (b, c, low) = (upto(h + 1), upto(h + 1), upto(h));
    match r.below(13) {
        0 => format!("p{h}(X, Z) :- {b}(X, Y), {c}(Y, Z)."),
        1 => format!("p{h}(X, Y) :- {b}(Y, X), not {low}(X, Y)."),
        2 => format!("p{h}(X, N) :- {b}(X, Y), N is Y * 0."),
        3 => format!("p{h}(X, N) :- {b}(X, Y), N is 6 / Y."),
        4 => format!("p{h}(X, M) :- e(X, _), M is max(C : {low}(X, C))."),
        5 => format!("p{h}(X, N) :- e(X, _), N is count(C : {low}(C, X))."),
        6 => format!("p{h}(X, X) :- {b}(X, _), at_least(2, C : {low}(X, C))."),
        7 => format!("p{h}(b, X) :- {b}(X, b)."),
        8 => format!("p{h}(X, Z) :- {b}(X, X), {c}(Z, X)."),
        9 => format!("p{h}(X, T) :- {low}(X, Y), T = k(Y, X)."),
        10 => "best(X, C) :- w(X, C).".into(),
        11 => format!("p{h}(X, C) :- best(X, C)."),
        _ => "best(Y, C) :- e(X, Y), w(X, C), not t(X, Y).".to_string(),
    }
}

const HEAD: &str = "edb(e).\nedb(t).\nedb(w).\nlattice best(A, max C).\n";

fn worlds(from: u64, to: u64) {
    for seed in from..to {
        let r = &mut Rng(seed);
        let d = Dir::new(&format!("made-{seed}"));
        let mut said: Vec<String> = (0..4 + r.below(5)).map(|_| rule(r)).collect();
        let rules = said.len();
        said.extend((0..6 + r.below(8)).map(|_| fact(r)));
        said.sort();
        said.dedup();
        said.sort_by_key(|s| !s.contains(":-"));
        d.write("w.rofl", &format!("{HEAD}{}\n", said.join("\n")));
        let whole = d.state(4, &["w.rofl"]);
        let same = |what: &str, other: &BTreeSet<String>| {
            let only = |a: &BTreeSet<String>, b: &BTreeSet<String>| a.difference(b).take(4).cloned().collect::<Vec<_>>().join(" | ");
            assert!(whole == *other, "{} {what}\n  the world whole alone: {}\n  this way alone: {}", d.0.display(), only(&whole, other), only(other, &whole));
        };
        same("on one worker", &d.state(1, &["w.rofl"]));
        // cut by a wall, it holds nothing the whole one does not, and says it is cut (a lattice left open says that)
        for (wall, n) in [("--space", 40 + r.below(120)), ("--budget", 1 + r.below(60))] {
            let (code, out, err) = d.rofl(&["load", wall, &n.to_string(), "w.rofl"]);
            assert_eq!(code, 0, "{} {wall} {n}: {err}", d.0.display());
            let cut = own(&out);
            let rows = |x: &BTreeSet<String>| x.iter().filter(|l| !l.starts_with("hole[") && !l.starts_with("shrug[") && !l.starts_with("best[")).cloned().collect::<BTreeSet<_>>();
            let more: Vec<String> = rows(&cut).difference(&rows(&whole)).cloned().collect();
            assert!(more.is_empty(), "{} {wall} {n}: does not hold: {more:?}", d.0.display());
            assert!(rows(&cut) == rows(&whole) || out.contains("_exhausted"), "{} {wall} {n}: short and silent", d.0.display());
        }
        let mut moved = said.clone();
        r.shuffle(&mut moved);
        let cut = r.below(moved.len());
        d.write("a.rofl", &format!("{HEAD}{}\n", moved[..cut].join("\n"))).write("b.rofl", &format!("{}\n", moved[cut..].join("\n")));
        same("in another order", &d.state(3, &["a.rofl", "b.rofl"]));
        // each relation asked over the world kept for the one before, some with an argument given
        let mut rels = ["p0", "p1", "p2", "p3", "best", "e", "t", "w"].map(String::from).to_vec();
        r.shuffle(&mut rels);
        for rel in rels.iter().filter(|rel| said.iter().any(|s| s.starts_with(&format!("{rel}(")))).take(4) {
            let of = |head: &str| whole.iter().filter(|l| l.starts_with(head)).cloned().collect::<BTreeSet<_>>();
            assert_eq!(d.keys(&format!("{rel}(A, B)"), "w.rofl"), of(&format!("{rel}[main](")), "{}: {rel} asked", d.0.display());
            assert_eq!(d.keys(&format!("{rel}(b, B)"), "w.rofl"), of(&format!("{rel}[main](b,")), "{}: {rel} asked at b", d.0.display());
        }
        // a part of the world served, the rest come a statement at a time, one of them out and in again
        let part = r.below(moved.len());
        d.write("p.rofl", &format!("{HEAD}{}\n", moved[..part].join("\n")));
        let mut s = Serve::over(&d, "p.rofl");
        for (i, x) in moved[part..].iter().enumerate() {
            s.says(serde_json::json!({ "op": "load", "rofl": format!("{x}\n") }));
            if i % 3 == 0 && !x.contains(":-") {
                s.says(serde_json::json!({ "op": "retract", "query": x.trim_end_matches('.') }));
                s.says(serde_json::json!({ "op": "assert", "rofl": format!("{x}\n") }));
            }
        }
        s.says(serde_json::json!({ "op": "evaluate" }));
        // (which unknown a shrug names first may be told by another way there)
        let holes = |x: &BTreeSet<String>| x.iter().filter(|l| !l.starts_with("shrug[")).cloned().collect::<BTreeSet<_>>();
        assert_eq!(holes(&s.state()), holes(&whole), "{}: served from {part} of {rules} rules and {} facts", d.0.display(), said.len() - rules);
    }
}

#[test]
fn made_worlds_1_of_4() {
    worlds(0, 25);
}

#[test]
fn made_worlds_2_of_4() {
    worlds(25, 50);
}

#[test]
fn made_worlds_3_of_4() {
    worlds(50, 75);
}

#[test]
fn made_worlds_4_of_4() {
    worlds(75, 100);
}

/// A search over many more, for a change of how a world is kept or an unknown told.
#[test]
#[ignore]
fn many_made_worlds() {
    std::thread::scope(|s| (0..4).for_each(|k| { s.spawn(move || worlds(1000 + k * 250, 1250 + k * 250)); }));
}

fn set(xs: &[&str]) -> BTreeSet<String> {
    xs.iter().map(|x| x.to_string()).collect()
}

/// Past the wall of rows a fact given was held and not told to `not`, which then held of it.
#[test]
fn a_world_cut_by_rows_negates_nothing_given() {
    let d = Dir::new("cut-by-rows");
    let facts: String = (0..20).map(|i| format!("e({i}, {}).\n", i + 1)).collect();
    d.write("w.rofl", &format!("{facts}p(X) :- e(X, Y), not e(X, Y).\nq(X, N) :- e(X, _), N is count(Y : e(X, Y)).\n"));
    for rows in (1..60).step_by(3) {
        let (_, out, err) = d.rofl(&["load", "--space", &rows.to_string(), "w.rofl"]);
        assert!(!out.lines().any(|l| l.starts_with("p[main](") || l.starts_with("q[main](") && !l.contains(",1)")), "{rows} rows: {out}");
        assert!(out.contains("space_exhausted") || out.matches("q[main](").count() == 20, "{rows} rows: {err}");
    }
}

/// `load --kept F` of a world a wall cut keeps nothing and prints no state: it said so and ended as if it had.
#[test]
fn a_world_cut_and_so_not_kept_is_no_success() {
    let d = Dir::new("cut-not-kept");
    let facts: String = (0..200).map(|i| format!("e({i}, {}).\n", i + 1)).collect();
    d.write("w.rofl", &format!("{facts}p(X, Y) :- e(X, Y).\np(X, Z) :- p(X, Y), e(Y, Z).\n"));
    let (code, _, err) = d.rofl(&["load", "--kept", "K", "--budget", "100", "w.rofl"]);
    assert_eq!(code, 5, "{err}");
    assert!(err.contains("K is not kept") && err.contains("[partial: "), "{err}");
    assert_eq!(d.rofl(&["load", "--kept", "K", "w.rofl"]).0, 0);
}

/// A tree's closure is walked, not stored: asked by itself, over a kept world and in `rofl serve`, it said `(empty)`.
#[test]
fn the_closure_of_a_tree_is_answered() {
    let d = Dir::new("closure");
    d.write("w.rofl", "tree par(P, C) closure anc.\npar(a, b).\npar(b, c).\np(X) :- anc(X, c).\n");
    let all = set(&["anc[main](a,b)", "anc[main](a,c)", "anc[main](b,c)"]);
    for _ in 0..2 {
        assert_eq!(d.keys("anc(A, B)", "w.rofl"), all);
        assert_eq!(d.keys("anc(a, B)", "w.rofl"), set(&["anc[main](a,b)", "anc[main](a,c)"]));
        assert_eq!(d.keys("p(A)", "w.rofl"), set(&["p[main](a)", "p[main](b)"]));
    }
    // read by a rule, and by none
    for more in ["p(X) :- anc(X, c).\n", "p(X) :- par(X, c).\n"] {
        d.write("s.rofl", &format!("tree par(P, C) closure anc.\npar(a, b).\n{more}"));
        let mut s = Serve::over(&d, "s.rofl");
        s.says(serde_json::json!({ "op": "assert", "rofl": "par(b, c).\n" }));
        assert_eq!(s.state().into_iter().filter(|l| l.starts_with("anc[")).collect::<BTreeSet<_>>(), all, "{more}");
    }
}

/// A question's world leaves out the facts no premise of its rules can match; the next question reads that relation whole.
#[test]
fn a_world_kept_for_one_question_answers_the_next_whole() {
    let d = Dir::new("cut");
    d.write("w.rofl", "e(a, b).\ne(b, c).\ne(c, d).\np(X) :- e(X, b).\nview v(X).\nv(X) :- e(X, _).\n");
    assert_eq!(d.keys("p(A)", "w.rofl"), set(&["p[main](a)"]));
    let (code, _, err) = d.rofl(&["ask", "v(X)", "--out", "v.rofl", "w.rofl"]);
    assert!(code == 0 && err.contains("3 rows"), "{code} {err}");
    assert_eq!(d.keys("e(A, B)", "w.rofl"), set(&["e[main](a,b)", "e[main](b,c)", "e[main](c,d)"]));
    let d = Dir::new("cut-out");
    d.write("w.rofl", "e(a, b).\ne(b, c).\ne(c, d).\np(X) :- e(X, b).\n");
    d.keys("p(A)", "w.rofl");
    let (code, _, err) = d.rofl(&["ask", "e(A, B)", "--out", "v.rofl", "w.rofl"]);
    assert!(code == 0 && err.contains("3 rows"), "{code} {err}");
}

/// A world kept for a question whose rules read `w` at one key holds no other row of it: a `why` of another is not told
/// from it.
#[test]
fn a_why_is_not_told_from_rows_another_question_cut() {
    let d = Dir::new("another");
    d.write("w.rofl", "p(X) :- e(X), not w(b, _).\ne(a).\nw(d, 0).\nw(c, 3).\n");
    assert_eq!(d.rofl(&["ask", "p(X)", "w.rofl"]).1.trim(), "X = a");
    for _ in 0..2 {
        assert!(d.rofl(&["why", "w(d, 0)", "w.rofl"]).1.contains("w[main](d,0) [axiom]"));
        assert!(d.rofl(&["whynot", "w(d, 0)", "w.rofl"]).1.contains("holds"));
    }
    // (what the same rules read is told in place)
    let (_, out, err) = d.rofl(&["why", "p(a)", "w.rofl"]);
    assert!(out.contains("e[main](a) [axiom]") && err.contains("in place"), "{out} {err}");
}

/// A volume of conclusions holds a lattice's settled values, and says what it holds no row of.
#[test]
fn a_volume_says_what_is_not_in_it() {
    let d = Dir::new("volume");
    d.write("w.rofl", "lattice best(A, max C).\nw(a, 1).\nw(a, 5).\nw(b, 2).\nbest(A, C) :- w(A, C).\n");
    // (evaluated, then written from the world kept)
    for _ in 0..2 {
        let (code, _, err) = d.rofl(&["ask", "best(A, C)", "--out", "v.rofl", "w.rofl"]);
        assert!(code == 0 && err.contains("wrote v.rofl: 2 rows"), "{code} {err}");
        assert_eq!(d.keys("best(A, C)", "v.rofl"), set(&["best[main](a,5)", "best[main](b,2)"]));
    }
    d.write("h.rofl", "n(1).\nn(a).\np(X, Y) :- n(X), Y is X + 1.\n");
    for _ in 0..2 {
        let (code, _, err) = d.rofl(&["ask", "p(X, Y)", "--out", "v.rofl", "h.rofl"]);
        assert!(code == 5 && err.contains("wrote v.rofl: 1 rows") && err.contains("not in it, being unknown (1)"), "{code} {err}");
    }
    assert_eq!(d.rofl(&["ask", "p(1, Y)", "--out", "v.rofl", "h.rofl"]).0, 0);
}

/// A fact taken out takes the unknown it made with it, and the row that withheld comes.
#[test]
fn an_excise_says_what_an_unknown_withheld() {
    let d = Dir::new("excise");
    d.write("w.rofl", "lattice best(A, max C).\nw(a, 4).\nw(a, c).\nw(b, 2).\nbest(A, C) :- w(A, C).\n");
    let (_, out, _) = d.rofl(&["excise", "w(a, c)", "--json", "w.rofl"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v["removed"].as_array().unwrap().iter().any(|x| x == "w[main](a,c)"), "{out}");
    assert!(v["added"].as_array().unwrap().iter().any(|x| x == "best[main](a,4)"), "{out}");
}

/// A world kept and opened again is its facts and rules: a fact taken out of it takes what rested on it.
#[test]
fn an_opened_world_is_not_given_its_conclusions() {
    let d = Dir::new("opened");
    d.write("w.rofl", "tree par(P, C) closure anc.\npar(d, b).\npar(b, e).\np(X) :- anc(d, X).\n");
    for (volume, how) in [(false, "keptPath"), (true, "volumePath")] {
        let mut s = Serve::over(&d, "w.rofl");
        let kept = d.0.join("kept");
        s.says(serde_json::json!({ "op": "evaluate" }));
        s.says(serde_json::json!({ "op": "keep", "path": kept, "volume": volume }));
        let mut on_opened = |req: serde_json::Value| -> serde_json::Value {
            writeln!(s.1, "{req}").unwrap();
            serde_json::from_str(&s.2.recv_timeout(ENDS).unwrap()).unwrap()
        };
        assert_eq!(on_opened(serde_json::json!({ "op": "open", how: kept }))["session"], 2);
        let ask = |q: &str| serde_json::json!({ "op": "ask", "session": 2, "query": q });
        assert_eq!(on_opened(ask("anc(X, Y)"))["rows"], serde_json::json!([["b", "e"], ["d", "b"], ["d", "e"]]));
        on_opened(serde_json::json!({ "op": "retract", "session": 2, "query": "par(b, e)" }));
        assert_eq!(on_opened(ask("anc(X, Y)"))["rows"], serde_json::json!([["d", "b"]]));
        assert_eq!(on_opened(ask("p(X)"))["rows"], serde_json::json!([["b"]]));
    }
}

/// A world a tick moved is changed, and forked, at the tick it reached.
#[test]
fn a_change_after_a_tick_is_made_at_that_tick() {
    let d = Dir::new("after-tick");
    d.write("w.rofl", "e(a).\nq(X)@next :- e(X).\nr(X)@next :- q(X).\n");
    let mut s = Serve::over(&d, "w.rofl");
    let ask = |s: &mut Serve, q: &str| s.says(serde_json::json!({ "op": "ask", "query": q }))["rows"].clone();
    s.says(serde_json::json!({ "op": "tick" }));
    s.says(serde_json::json!({ "op": "assert", "rofl": "q(z)." }));
    assert_eq!(s.says(serde_json::json!({ "op": "facts" }))["tick"], 1);
    assert_eq!(ask(&mut s, "q(X)"), serde_json::json!([["a"], ["z"]]));
    s.says(serde_json::json!({ "op": "tick" }));
    assert_eq!(ask(&mut s, "r(X)"), serde_json::json!([["a"], ["z"]]));
    s.says(serde_json::json!({ "op": "load", "rofl": "v(X) :- r(X)." }));
    s.says(serde_json::json!({ "op": "retract", "query": "r(a)" }));
    assert_eq!(ask(&mut s, "v(X)"), serde_json::json!([["z"]]));
    s.says(serde_json::json!({ "op": "fork" }));
    writeln!(s.1, r#"{{"op":"ask","session":2,"query":"v(X)"}}"#).unwrap();
    let said: serde_json::Value = serde_json::from_str(&s.2.recv_timeout(ENDS).unwrap()).unwrap();
    assert_eq!(said["rows"], serde_json::json!([["z"]]));
}

/// The last edge of a tree taken out of an opened world takes the rows of its closure with it.
#[test]
fn an_opened_tree_that_loses_its_edges_keeps_no_closure() {
    let d = Dir::new("opened-tree");
    d.write("w.rofl", "tree par(P, C) closure anc.\npar(a, b).\ne(a).\n");
    let mut s = Serve::over(&d, "w.rofl");
    s.says(serde_json::json!({ "op": "evaluate" }));
    s.says(serde_json::json!({ "op": "keep", "path": d.0.join("kept") }));
    s.says(serde_json::json!({ "op": "open", "keptPath": d.0.join("kept") }));
    s.says(serde_json::json!({ "op": "retract", "session": 2, "query": "par(a, b)" }));
    let said = s.says(serde_json::json!({ "op": "state", "session": 2 }));
    assert_eq!(own(said["state"].as_str().unwrap()), set(&["e[main](a)"]));
}

/// An excise of a world that is a session and no texts (a tick reached it, or it was opened from a file) is that
/// world's: the fact goes, and what it holds up.
#[test]
fn an_excise_after_a_tick_or_an_opening_is_of_that_world() {
    let d = Dir::new("excise-later");
    d.write("w.rofl", "e(a).\ne(b).\ne(X)@next :- e(X).\nr(X) :- e(X).\nf(X)@next :- e(X).\n");
    let gone = serde_json::json!(["e[main](a)", "r[main](a)"]);
    let excise = |session: u32| serde_json::json!({ "op": "excise", "session": session, "query": "e(a)" });
    let mut s = Serve::over(&d, "w.rofl");
    assert_eq!(s.says(excise(1))["removed"], gone);
    s.says(serde_json::json!({ "op": "keep", "path": d.0.join("kept") }));
    s.says(serde_json::json!({ "op": "tick" }));
    assert_eq!(s.says(excise(1))["removed"], gone);
    // (a fact only a tick staged is a rule's conclusion)
    let staged = s.told(serde_json::json!({ "op": "excise", "query": "f(a)" }));
    assert!(staged.to_string().contains("f[main](a) is not a base fact"), "{staged}");
    s.says(serde_json::json!({ "op": "open", "keptPath": d.0.join("kept") }));
    let opened = s.says(excise(2));
    assert_eq!(opened["removed"], gone, "{opened}");
}

/// A front one of whose values cannot be compared has no known member: its cell is a hole, and what reads it unknown.
#[test]
fn a_front_with_a_value_of_no_order_gives_none() {
    let d = Dir::new("front");
    d.write("w.rofl", "pareto best(A, min C, max T).\nbest(X, C, C) :- w(X, C).\nw(a, 3).\nw(a, 4).\nw(a, c).\nw(b, 1).\nr(X, C) :- best(X, C, _).\nf(X) :- w(X, _), M is count(C : best(X, C, _)), M > 0.\n");
    for workers in [1, 4] {
        let s = d.state(workers, &["w.rofl"]);
        assert_eq!(s.iter().filter(|l| ["best[", "r[", "f["].iter().any(|k| l.starts_with(k))).cloned().collect::<BTreeSet<_>>(), set(&["best[main](b,1,1)", "r[main](b,1)", "f[main](b)"]));
        assert!(s.contains("hole[$kernel]($lattice(best,main,0,$cons(a,$nil)),arith_type_error)"), "{s:?}");
    }
}

/// A change that leaves something unknown is not taken by delta: one worker met that, and the others waited for it.
#[test]
fn a_served_world_takes_a_change_that_makes_an_unknown() {
    let d = Dir::new("decline");
    d.write("w.rofl", "p3(Z, M) :- n(2), e(Z, Z), M is max(C : w(C, a)).\np0(M) :- e(Z, k(Y, Z)), w(Y, X), t(Z, Z), M is max(C : t(_, C)).\np4(Z, N) :- t(Z, X), N is X + 1.\nw(d, 3).\nt(d, 0).\ne(d, b).\n");
    let mut s = Serve::over(&d, "w.rofl");
    s.says(serde_json::json!({ "op": "assert", "rofl": "e(c, c).\n" }));
    s.says(serde_json::json!({ "op": "assert", "rofl": "t(k(d, d), a).\n" }));
    let said = s.state();
    assert!(said.iter().any(|l| l.starts_with("hole[") && l.ends_with("arith_type_error)")) && said.contains("p4[main](d,1)"), "{said:?}");
}

/// A view asked in `rofl serve` is answered and explained as any relation, and goes on being so after a change.
#[test]
fn a_view_is_served_as_a_relation() {
    let d = Dir::new("view");
    d.write("w.rofl", "view v(X).\nv(X) :- e(X, Y), e(Y, _).\ne(a, b).\ne(b, c).\n");
    let asked = |s: &mut Serve, op: &str, q: &str| s.says(serde_json::json!({ "op": op, "query": q }));
    for first in ["ask", "why", "whynot"] {
        let mut s = Serve::over(&d, "w.rofl");
        asked(&mut s, first, "v(a)");
        assert_eq!(asked(&mut s, "ask", "v(X)")["rows"], serde_json::json!([["a"]]));
        assert!(asked(&mut s, "why", "v(a)")["text"].as_str().unwrap().contains("e[main](b,c) [axiom]"));
        assert_eq!(asked(&mut s, "whynot", "v(b)")["holds"], false);
        s.says(serde_json::json!({ "op": "assert", "rofl": "e(c, d).\n" }));
        assert_eq!(asked(&mut s, "ask", "v(X)")["rows"], serde_json::json!([["a"], ["b"]]));
        assert_eq!(asked(&mut s, "whynot", "v(b)")["holds"], true);
        assert!(asked(&mut s, "why", "v(b)")["text"].as_str().unwrap().contains("e[main](c,d) [axiom]"));
        assert!(asked(&mut s, "whynot", "v(c)")["text"].as_str().unwrap().contains("failed premise"));
        asked(&mut s, "retract", "e(a, b)");
        assert_eq!(asked(&mut s, "ask", "v(X)")["rows"], serde_json::json!([["b"]]));
    }
}

/// A world served and not evaluated yet, a fork, says that its state is what it was given.
#[test]
fn a_state_not_evaluated_says_so() {
    let d = Dir::new("given");
    d.write("w.rofl", "e(a, b).\np(X) :- e(X, _).\n");
    let mut s = Serve::over(&d, "w.rofl");
    assert!(s.says(serde_json::json!({ "op": "state" })).get("evaluated").is_none());
    s.says(serde_json::json!({ "op": "fork" }));
    writeln!(s.1, r#"{{"op":"state","session":2}}"#).unwrap();
    let said: serde_json::Value = serde_json::from_str(&s.2.recv_timeout(ENDS).unwrap()).unwrap();
    assert!(said["evaluated"] == false || said["state"].as_str().unwrap().contains("p[main](a)"), "{said}");
}

/// Unknowns that rest on one another round a cycle: the roots of each were looked for along every way round it.
#[test]
fn unknowns_round_a_cycle_are_told() {
    let d = Dir::new("round");
    d.write("w.rofl", "p(X, S) :- w(X, Y), S is str_seg(X, \"/\", 1).\np(X, Z) :- p(X, X), p(Z, X).\nw(a, 1).\nw(b, 1).\nw(c, 1).\nw(d, 1).\n");
    assert_eq!(d.state(1, &["w.rofl"]), d.state(4, &["w.rofl"]));
}

/// A tick that holds facts of its own goes on to the next, though it stages none.
#[test]
fn a_tick_that_stages_nothing_is_left() {
    let d = Dir::new("ticks");
    d.write("w.rofl", "e(a, b).\nq(X)@next :- e(X, _).\nr(X)@next :- q(X).\n");
    let at = |n: &str| own(&d.rofl(&["load", "--ticks", n, "w.rofl"]).1);
    assert_eq!(at("1"), set(&["q[main](a)"]));
    assert_eq!(at("2"), set(&["r[main](a)"]));
    assert_eq!(at("3"), set(&[]));
}

/// The state after the ticks asked for holds what the rules conclude in the last of them.
#[test]
fn the_state_after_ticks_holds_its_conclusions() {
    let d = Dir::new("last-tick");
    d.write("w.rofl", "p(X)@next :- w(X).\nq(X) :- p(X).\nw(a).\n");
    assert_eq!(own(&d.rofl(&["load", "--ticks", "1", "w.rofl"]).1), set(&["p[main](a)", "q[main](a)"]));
}

/// A promise is of a relation and its arity: another of the same name breaks none and is not read as it.
#[test]
fn a_promise_holds_for_its_arity_alone() {
    let d = Dir::new("arity");
    d.write("w.rofl", "function f(K, to V).\nf(a, 1).\nf(b, 2).\nf(a).\nf(a, 1, x).\nf(a, 2, x).\np(X, V) :- f(X, V).\n");
    let s = d.state(4, &["w.rofl"]);
    assert!(s.contains("p[main](a,1)") && s.contains("f[main](a,2,x)"), "{s:?}");
    d.write("b.rofl", "function f(K, to V).\nf(a, 1).\nf(a, 2).\n");
    assert_eq!(d.rofl(&["load", "b.rofl"]).0, 2);
}

/// `explain` over a file that does not read explains nothing.
#[test]
fn explain_refuses_a_file_that_does_not_read() {
    let d = Dir::new("explain");
    d.write("w.rofl", "e(a, b).\np(X) :- e(X, Y.\n");
    let (code, out, err) = d.rofl(&["explain", "w.rofl"]);
    assert!(code == 2 && format!("{out}{err}").contains("w.rofl"), "{code} {out} {err}");
    let (code, out, _) = d.rofl(&["explain", "--json", "w.rofl"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(code == 2 && v["ok"] == false, "{code} {out}");
}

/// Two projects asked in turn each keep a live world of their own.
#[test]
fn two_projects_keep_two_live_worlds() {
    let d = Dir::new("projects");
    for p in ["one", "two"] {
        std::fs::create_dir_all(d.0.join(p).join(".rofl")).unwrap();
        d.write(&format!("{p}/.rofl/world.rofl"), &format!("loads(\"../w.rofl\").\nof({p}).\n"));
    }
    let ask = |p: &str, args: &[&str]| {
        let o = d.command(args).current_dir(d.0.join(p)).output().unwrap();
        assert!(o.status.success(), "{o:?}");
        String::from_utf8(o.stdout).unwrap()
    };
    for i in 0..3 {
        for p in ["one", "two"] {
            d.write(&format!("{p}/w.rofl"), &format!("e({p}{i}, b).\np(X) :- e(X, _).\n"));
            assert_eq!(ask(p, &["ask", "e(X, b)"]).trim(), format!("X = {p}{i}"));
            assert_eq!(ask(p, &["ask", "p(X)"]).trim(), format!("X = {p}{i}"));
        }
    }
    let down = d.rofl(&["down"]);
    assert!(format!("{}{}", down.1, down.2).contains("2 live worlds lowered"), "{down:?}");
}
