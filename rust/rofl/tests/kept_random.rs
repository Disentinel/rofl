//! A KEPT WORLD ANSWERS AS ONE EVALUATED FROM THE SAME FILES, WHATEVER WAS EDITED. Worlds made at random, and the worlds
//! of `examples/checks` with statements taken out and put back at random: after each edit the kept world is asked, and
//! what it says is set beside a world evaluated from nothing over the files as they are. The edits follow from the
//! seed alone, so a red is made again by the same test; the files of its last step are left where it says.
use serde_json::json;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// A world without one of its statements may have no end: it is left there, where the files have none either.
const ENDS: Duration = Duration::from_secs(5);

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn of<'a, T: ?Sized>(&mut self, xs: &[&'a T]) -> &'a T {
        xs[self.below(xs.len())]
    }
    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

/// One world in a directory of its own: asked over its kept worlds, and from nothing.
struct Asked {
    dir: PathBuf,
    /// The kept world has far less memory than it takes, so an edit lets go of its indexes layer by layer.
    short: bool,
}

impl Asked {
    fn new(name: &str) -> Asked {
        let dir = std::env::temp_dir().join(format!("rofl-kept-random-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Asked { dir, short: false }
    }
    fn run(&self, cache: &str, args: &[&str], ends: Duration) -> (Option<i32>, String, String) {
        // (to files: a world raised to stay live holds what it was started with)
        let (o, e) = (self.dir.join("said.out"), self.dir.join("said.err"));
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl"));
        if self.short && cache == "kept" {
            c.envs([("ROFL_MEMORY", "1M"), ("ROFL_SPILL_RESERVE", "0"), ("ROFL_WATCH_MS", "1")]);
        }
        let mut c = c.args(args).current_dir(&self.dir).env("XDG_CACHE_HOME", self.dir.join(cache)).stdout(File::create(&o).unwrap()).stderr(File::create(&e).unwrap()).spawn().unwrap();
        let t0 = Instant::now();
        let code = loop {
            match c.try_wait().unwrap() {
                Some(s) => break s.code(),
                None if t0.elapsed() > ends => {
                    let _ = c.kill();
                    let _ = c.wait();
                    break None;
                }
                None => std::thread::sleep(Duration::from_millis(2)),
            }
        };
        let text = |p| String::from_utf8_lossy(&std::fs::read(p).unwrap()).into_owned();
        (code, text(&o), text(&e))
    }
    /// Where the kept world says otherwise than the files.
    fn differs(&self, args: &[&str]) -> Option<String> {
        let mut kept = self.run("kept", args, ENDS);
        let _ = std::fs::remove_dir_all(self.dir.join("fresh"));
        let mut fresh = self.run("fresh", args, ENDS);
        // (one ended and the other not: it is slow, or it hangs)
        match (kept.0, fresh.0) {
            (None, None) => return None,
            (None, _) => kept = self.run("kept", args, 8 * ENDS),
            (_, None) => fresh = self.run("fresh", args, 8 * ENDS),
            _ => {}
        }
        if (kept.0, &kept.1) == (fresh.0, &fresh.1) {
            return None;
        }
        // (the kept world is the whole one, refused for a rule the question alone never runs)
        if kept.0 == Some(2) && kept.2.contains("each waits for the other") && !args.contains(&"--state") {
            let whole: Vec<&str> = ["ask", "e(X, Y)", "--state"].into_iter().chain(args.iter().copied().filter(|a| a.ends_with(".rofl"))).collect();
            if self.run("fresh", &whole, ENDS).2.contains("each waits for the other") {
                return None;
            }
        }
        let only = |a: &str, b: &str| a.lines().filter(|l| !b.lines().any(|x| x == *l)).take(4).collect::<Vec<_>>().join(" | ");
        Some(format!("{}: {args:?}\n  exit {:?}, from the files {:?}\n  the kept world alone: {}\n  the files alone: {}\n  it said: {}", self.dir.display(), kept.0, fresh.0, only(&kept.1, &fresh.1), only(&fresh.1, &kept.1), kept.2.trim()))
    }
    fn done(self) {
        self.run("kept", &["down"], ENDS);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const NAMES: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

#[derive(Clone, Copy, PartialEq)]
enum Of {
    Plain,
    Lattice,
    Tree,
    Sealed,
    Unknown,
    Hole,
    Asks,
    Cells,
    /// A lattice whose own recursion asks whether a cell of it is there, under `sealed(provenance)`.
    There,
    /// Rules that ask of a row only that it is there (`w(X, _)`), and edits that change what they do not read of it.
    Swaps,
}

fn fact(r: &mut Rng) -> String {
    let (x, y) = (r.of(&NAMES), r.of(&NAMES));
    match r.below(5) {
        0..=2 => format!("e({x}, {y})."),
        3 => format!("n({x})."),
        _ => format!("w({x}, {}).", 1 + r.below(5)),
    }
}

fn rule(r: &mut Rng, of: Of) -> String {
    if of == Of::Unknown {
        return faulty(r);
    }
    if of == Of::Hole {
        return if r.chance(40) { faulty(r) } else { holed(r) };
    }
    if of == Of::Asks {
        return if r.chance(45) { faulty(r) } else { asking(r) };
    }
    if of == Of::There && r.chance(45) {
        return ["best(X, C) :- w(X, C).", "best(Y, D) :- best(X, C), e(X, Y), D is C + 1.", "some(all) :- n(X), best(X, _).", "some(X) :- e(X, Y), best(Y, _).", "best(X, 0) :- e(X, _), some(all).", "best(Y, 0) :- some(X), e(X, Y), n(Y).", "p0(X, C) :- best(X, C), some(X)."][r.below(7)].into();
    }
    let h = r.below(6);
    let to = format!("p{h}");
    if of == Of::Swaps && r.chance(70) {
        let below = |r: &mut Rng, n: usize| match r.below(n + 2) { 0 => "e".to_string(), 1 => "w".to_string(), i => format!("p{}", i - 2) };
        let (b, c, low, low2) = (below(r, h + 1), below(r, h + 1), below(r, h), below(r, h));
        return match r.below(11) {
            0 | 1 => format!("{to}(X, Y) :- {b}(X, Y), {low}(X, _)."),
            2 => format!("{to}(X, Y) :- {low}(X, _), {b}(X, Y), {low2}(Y, _)."),
            3 => format!("{to}(X, Z) :- {b}(X, Y), w(Y, _), {c}(Y, Z)."),
            4 => format!("{to}(X, Y) :- w(X, _), e(X, Y), not {low}(Y, _)."),
            5 => format!("{to}(X, N) :- n(X), N is count(Y : e(X, Y), {low}(Y, _))."),
            6 => "best(X, C) :- w(X, C).".into(),
            7 => format!("best(Y, C) :- best(X, C), e(X, Y), {low}(Y, _)."),
            8 => format!("{to}(X, Y) :- best(X, _), e(X, Y), not {low}(X, Y)."),
            9 => format!("{to}(X, Y) :- {low}(X, _), {low2}(X, _), {b}(Y, X)."),
            _ => format!("{to}(X, X) :- {low}(X, _), {low2}(_, X)."),
        };
    }
    // (a negation and a count read what is below, so that every world made has its strata)
    let upto = |r: &mut Rng, n: usize| match r.below(n + 1) { 0 => "e".to_string(), i => format!("p{}", i - 1) };
    let (b, c, low) = (upto(r, h + 1), upto(r, h + 1), upto(r, h));
    match r.below(if [Of::Plain, Of::Sealed, Of::Cells, Of::There, Of::Swaps].contains(&of) { 13 } else { 17 }) {
        0 => format!("{to}(X, Y) :- {b}(X, Y)."),
        1 => format!("{to}(X, Z) :- {b}(X, Y), {c}(Y, Z)."),
        2 => format!("{to}(X, Y) :- {b}(Y, X)."),
        3 => format!("{to}(X, Y) :- e(X, Y), not {low}(Y, X)."),
        4 => format!("{to}(X, X) :- n(X), not {low}(X, _)."),
        5 => format!("{to}(X, N) :- n(X), N is count(Y : {low}(X, Y))."),
        6 => format!("{to}(X, Y) :- {b}(X, Y), n(X)."),
        7 => format!("{to}(X, M) :- n(X), M is max(C : w(X, C))."),
        8 => format!("fn(k(X, Y), Y) :- {b}(X, Y)."),
        9 => "fn(k(Y, 1), Z) :- fn(k(X, Y), Z).".into(),
        10 => format!("q{h}(X, Z) :- fn(k(X, Y), Z), not fn(k(Y, _), X)."),
        11 => format!("q{h}(Z, X) :- fn(k(X, _), Z)."),
        12 => format!("open(X, Y) :- {b}(X, _)."),
        _ if of == Of::Tree => match r.below(3) {
            0 => format!("{to}(X, Y) :- anc(X, Y)."),
            1 => format!("{to}(X, Y) :- {b}(X, Z), anc(Z, Y)."),
            _ => format!("{to}(X, Y) :- e(X, Y), not anc(X, Y)."),
        },
        _ => match r.below(4) {
            0 => "best(X, C) :- w(X, C).".into(),
            1 => format!("best(Y, C) :- best(X, C), {b}(X, Y)."),
            2 => format!("{to}(X, C) :- best(X, C)."),
            _ => format!("{to}(X, {}) :- {low}(X, _), at_least(2, Y : {low}(X, Y)).", r.below(3)),
        },
    }
}

/// A rule among such as meet a fault: an addition over a name, a division by nought.
fn faulty(r: &mut Rng) -> String {
    let h = r.below(6);
    let to = format!("p{h}");
    let upto = |r: &mut Rng, n: usize| match r.below(n + 1) { 0 => "w".to_string(), i => format!("p{}", i - 1) };
    let (b, c, low) = (upto(r, h + 1), upto(r, h + 1), upto(r, h));
    match r.below(10) {
        0 => format!("{to}(X, M) :- {low}(X, N), M is N + 1."),
        1 => format!("{to}(X, M) :- w(X, N), M is 6 / (N - 3)."),
        2 => format!("{to}(X, Y) :- {b}(X, Y)."),
        3 => format!("{to}(X, Z) :- {b}(X, Y), {c}(Y, Z)."),
        4 => format!("{to}(X, Y) :- {b}(Y, X)."),
        5 => format!("{to}(X, Y) :- e(X, Y), not {low}(Y, X)."),
        6 => format!("{to}(X, X) :- n(X), not {low}(X, _)."),
        7 => format!("{to}(X, Y) :- {b}(X, Y), n(X)."),
        8 => format!("q{h}(Z, X) :- {b}(X, Z), {c}(X, _)."),
        _ => format!("{to}(X, Y) :- e(X, Y), {b}(X, _)."),
    }
}

/// A rule of a lattice whose cell a fault, or a value that is no number, leaves unknown, or one that reads it.
fn holed(r: &mut Rng) -> String {
    let h = r.below(6);
    match r.below(12) {
        0 => "best(X, C) :- w(X, C).".into(),
        1 => "best(X, M) :- w(X, N), M is 6 / (N - 3).".into(),
        2 => "best(Y, C) :- best(X, C), e(X, Y).".into(),
        3 | 4 => "best(Y, D) :- best(X, C), e(X, Y), w(Y, N), _ is 6 / (N - 2), D is C + N.".into(),
        5 => "best(X, Y) :- e(X, Y), n(X).".into(),
        6 => "best(Y, 0) :- close(X), e(X, Y).".into(),
        7 | 8 => format!("p{h}(X, C) :- best(X, C)."),
        9 => format!("p{h}(X, X) :- n(X), not best(X, _)."),
        10 => "q0(X, N) :- n(X), N is count(Y : best(Y, X)).".into(),
        _ => format!("p{h}(X, Y) :- e(X, Y), best(X, C), best(Y, C)."),
    }
}

/// A rule that asks what is unknown, or reads one that does.
fn asking(r: &mut Rng) -> String {
    let why = r.of(&["arith_type_error", "support_withdrawn", "W"]);
    let b = format!("p{}", r.below(6));
    match r.below(13) {
        0 => format!("u0(X, {}) :- hole[$kernel](_, {why}), n(X).", if why == "W" { "W" } else { "0" }),
        1 => format!("u0(X, Y) :- {b}(X, Y), hole[$kernel](_, {why})."),
        2 | 3 => format!("u1(X, Y) :- e(X, Y), not hole[$kernel](_, {}).", if why == "W" { "_" } else { why }),
        4 => "u1(X, X) :- n(X), hole[$kernel](R, _), not hole[$kernel](R, support_withdrawn).".into(),
        5 => format!("u2(X, Y) :- u0(X, Y), not {b}(X, _)."),
        6 => "u2(X, Y) :- u1(X, Y), n(X).".into(),
        7 => "u2(X, Z) :- u1(X, Y), u2(Y, Z).".into(),
        8 => "u2(X, W) :- e(X, _), not u0(X, _), hole[$kernel](_, W).".into(),
        // (one that asks and itself leaves a hole: a fault, or an unknown passed on)
        9 => format!("{b}(X, Y) :- e(X, Y), hole[$kernel](_, arith_zero_divisor), X != Y."),
        10 => "u1(X, Y) :- n(X), hole[$kernel](_, arith_zero_divisor), Y is X + 1.".into(),
        11 => format!("u1(X, Y) :- p0(X, Y), {}hole[$kernel](_, {}).", r.of(&["", "not "]), r.of(&["arith_zero_divisor", "arith_type_error"])),
        _ => format!("u2(X, Y) :- e(X, Y), not u1({}, _).", r.of(&["X", "Y"])),
    }
}

/// A question of the world: its rows, sometimes the whole state, or why a pair holds or does not.
fn question(r: &mut Rng) -> Vec<String> {
    let rel = r.of(&["p0", "p1", "p2", "p3", "p4", "p5", "q3", "fn", "best", "open", "e"]);
    let at = |r: &mut Rng| format!("{rel}({}, {})", r.of(&NAMES), r.of(&["a", "b", "c", "d", "1", "2", "3"]));
    match r.below(10) {
        0 => vec!["why".into(), at(r)],
        1 => vec!["whynot".into(), at(r)],
        2..=5 => vec!["ask".into(), format!("{rel}(X, Y)"), "--state".into()],
        _ => vec!["ask".into(), format!("{rel}(X, Y)")],
    }
}

fn made(of: Of, seed: u64, worlds: u64) {
    made_in(of, seed, worlds, false);
}

fn made_in(of: Of, seed: u64, worlds: u64, short: bool) {
    let mut bad = Vec::new();
    for s in seed..seed + worlds {
        let r = &mut Rng(s);
        let mut w = Asked::new(&format!("made-{s}"));
        w.short = short;
        let mut facts: Vec<Vec<String>> = (0..2).map(|_| (0..2 + r.below(7)).map(|_| fact(r)).collect()).collect();
        let mut rules: Vec<String> = (0..3 + r.below(6)).map(|_| rule(r, of)).collect();
        if of == Of::Asks {
            rules.extend(["p0(X, M) :- w(X, N), M is 6 / (N - 3).", "p5(X, Y) :- e(X, Y), not p0(X, _).", "u0(X, W) :- n(X), hole[$kernel](_, W)."].map(String::from));
        }
        if of == Of::Hole {
            rules.extend(["best(X, C) :- w(X, C).", "best(Y, C) :- best(X, C), e(X, Y).", "close(X) :- best(X, C), C < 3."].map(String::from));
        }
        let mut parent = [None; NAMES.len()];
        for step in 0..6 {
            for _ in 0..if step == 0 || of != Of::Swaps { 0 } else { r.below(4) } {
                let f = &mut facts[r.below(2)];
                let ws: Vec<usize> = (0..f.len()).filter(|&i| f[i].starts_with("w(")).collect();
                if !ws.is_empty() {
                    let i = ws[r.below(ws.len())];
                    f[i] = format!("{}, {}).", f[i].split(',').next().unwrap(), 1 + r.below(5));
                }
            }
            for _ in 0..if step == 0 { 0 } else { r.below(3) } {
                match r.below(10) {
                    0..=4 => {
                        let f = &mut facts[r.below(2)];
                        if f.is_empty() || r.chance(50) { f.push(fact(r)) } else { f.remove(r.below(f.len())); }
                    }
                    5..=6 if rules.len() > 1 => { rules.remove(r.below(rules.len())); }
                    7 => { let i = r.below(rules.len()); rules[i] = rule(r, of) }
                    _ => rules.push(rule(r, of)),
                }
            }
            let mut head = String::from("edb(e).\nedb(n).\nedb(w).\n");
            let mut tree = String::new();
            match of {
                Of::Lattice => head += "lattice best(A, min C).\n",
                Of::Sealed => head += "sealed(provenance).\n",
                Of::There | Of::Swaps => head += "lattice best(A, min C).\nsealed(provenance).\n",
                Of::Tree => {
                    head += "edb(par).\ntree par(P, C) closure anc.\n";
                    let x = 1 + r.below(NAMES.len() - 1);
                    parent[x] = r.chance(70).then(|| NAMES[r.below(x)]);
                    tree = NAMES.iter().zip(&parent).filter_map(|(x, p)| Some(format!("par({}, {x}).\n", (*p)?))).collect();
                }
                Of::Unknown | Of::Asks if s % 2 == 0 => head += "sealed(provenance).\n",
                Of::Hole => head += if s % 2 == 0 { "sealed(provenance).\nlattice best(A, min C).\n" } else { "lattice best(A, min C).\n" },
                Of::Cells => head = cells(s),
                Of::Plain | Of::Unknown | Of::Asks => {}
            }
            let write = |f: &str, t: String| std::fs::write(w.dir.join(f), t).unwrap();
            let mut said = rules.clone();
            said.sort();
            said.dedup();
            write("r.rofl", head + &said.join("\n") + "\n");
            write("a.rofl", facts[0].join("\n") + "\n");
            write("b.rofl", facts[1].join("\n") + "\n" + &tree);
            let q = if of == Of::Asks && r.chance(80) {
                vec!["ask".into(), format!("u{}(X, Y)", r.below(3)), "--state".into()]
            } else if of == Of::Hole {
                let at = format!("best({}, {})", r.of(&NAMES), r.below(6));
                match r.below(6) { 0 => vec!["whynot".into(), at], 1 => vec!["ask".into(), "best(X, Y)".into()], _ => vec!["ask".into(), "best(X, Y)".into(), "--state".into()] }
            } else if of == Of::Cells && r.chance(80) { vec!["ask".into(), format!("c{}(X, Y)", r.below(6))] } else { question(r) };
            let args: Vec<&str> = q.iter().map(String::as_str).chain(["r.rofl", "a.rofl", "b.rofl"]).collect();
            if let Some(d) = w.differs(&args) {
                bad.push(format!("seed {s}, step {step}: {d}"));
                break;
            }
        }
        if bad.last().is_none_or(|b| !b.starts_with(&format!("seed {s},"))) {
            w.done();
        }
    }
    assert!(bad.is_empty(), "{} of {worlds} worlds:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn worlds_of_plain_rules() {
    made(Of::Plain, 1000, 30);
}

#[test]
fn worlds_whose_rules_read_their_cells() {
    made(Of::Cells, 5500, 40);
}

#[test]
fn worlds_with_a_lattice() {
    made(Of::Lattice, 2000, 30);
}

#[test]
fn worlds_with_a_tree() {
    made(Of::Tree, 3000, 30);
}

#[test]
fn worlds_that_seal_their_derivations() {
    made(Of::Sealed, 4000, 30);
}

#[test]
fn worlds_that_hold_an_unknown() {
    made(Of::Unknown, 5000, 30);
}

#[test]
fn worlds_whose_lattice_cells_are_unknown() {
    made(Of::Hole, 7000, 40);
}

#[test]
fn worlds_whose_rules_ask_what_is_unknown() {
    made(Of::Asks, 8040, 40);
    // (a hole said by a layer of no relation of its own, a ring a change breaks or mends)
    for seed in [30092, 40043, 70076] {
        made(Of::Asks, seed, 1);
    }
}

#[test]
fn worlds_edited_in_short_memory() {
    for (of, seed) in [(Of::Plain, 6000), (Of::Lattice, 6100), (Of::Tree, 6200), (Of::Sealed, 6300)] {
        made_in(of, seed, 10, true);
    }
}

#[test]
fn worlds_that_ask_a_cell_of_their_own_recursion_is_there() {
    made(Of::There, 8000, 30);
}

#[test]
fn worlds_whose_edits_change_what_no_rule_reads() {
    made(Of::Swaps, 9000, 40);
}

/// One `rofl serve`, asked line by line.
struct Serve {
    child: std::process::Child,
    out: std::io::BufReader<std::process::ChildStdout>,
}

impl Serve {
    fn new() -> Serve {
        use std::process::Stdio;
        let mut child = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        Serve { child, out }
    }
    fn ask(&mut self, r: serde_json::Value) -> serde_json::Value {
        use std::io::{BufRead, Write};
        writeln!(self.child.stdin.as_mut().unwrap(), "{r}").unwrap();
        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("{r} answered {line:?}: {e}"))
    }
    /// A world of its own given `text` and evaluated, or why it is refused.
    fn world(&mut self, text: &str) -> Result<u64, String> {
        let id = self.ask(json!({ "op": "fresh" }))["session"].as_u64().unwrap();
        for r in [json!({ "op": "load", "session": id, "rofl": text }), json!({ "op": "evaluate", "session": id })] {
            let a = self.ask(r);
            if a["ok"] != json!(true) {
                self.ask(json!({ "op": "close", "session": id }));
                return Err(a["error"].to_string());
            }
        }
        Ok(id)
    }
    /// The rows of `rel`, or what is said instead.
    fn rows(&mut self, id: u64, rel: &str) -> (std::collections::BTreeSet<String>, String) {
        let a = self.ask(json!({ "op": "ask", "session": id, "query": format!("{rel}(X, Y)") }));
        (a["rows"].as_array().into_iter().flatten().map(|r| r.to_string()).collect(), format!("{}{}", a["error"], a["partial"]))
    }
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

const SERVED: [&str; 24] = ["t", "low", "far", "a7", "a9", "g", "p0", "p1", "p2", "p3", "p4", "p5", "q1", "q3", "fn", "best", "open", "e", "c0", "c1", "c2", "c3", "c4", "c5"];

/// Rules that read as facts the cells of the aggregates beside them: a group asked for by what stands before it, found or
/// empty, one there is always one of, one its members make, one two cells share, one after another, a quorum, a lattice.
const CELLS: &str = "edb(e).\nedb(n).\nedb(w).\nlattice low(A, min C).\nlow(A, C) :- w(A, C).\n\
a0(X, N) :- n(X), N is count(Y : e(X, Y)).\na1(N) :- N is count(X : n(X)).\na2(X, M) :- M is max(W : w(X, W)).\n\
a3(X, R) :- w(X, C), R is rank(C, D : w(_, D)).\na4(X) :- n(X), at_least(2, Y : e(X, Y)).\n\
a5(X, N) :- n(X), e(X, Y), N is sum(W ; Y : w(Y, W)), N > 1.\n\
a6(X, N, M) :- n(X), N is count(Y : e(X, Y)), N > 0, M is count(Z : e(Z, X)).\n\
t(X, Y) :- e(X, Y).\nt(X, Z) :- t(X, Y), e(Y, Z).\nt(X, X) :- a4(X).\na7(X, N) :- n(X), N is count(Y : t(X, Y)).\n\
a8(X) :- n(X), at_least(3, Y : t(X, Y)).\na9(X, M) :- M is max(W : t(X, Y), w(Y, W)).\nup(X) :- a7(X, N), N > 1, t(X, X).\nb0(N) :- N is count(X : up(X)).\n\
lattice far(A, max C).\nfar(A, C) :- t(A, B), w(B, C).\nfar(A, C) :- low(A, C), up(A).\n\
c0(C, v(V, H)) :- agg_cell[$kernel](C, V, H).\nc1(C, v(R, N)) :- agg_sealed[$kernel](C, R, N).\nc2(C, v(K, L, H)) :- agg_member[$kernel](C, K, L, H).\n\
c3(C, v(K, P)) :- agg_member_prem[$kernel](C, K, P).\nc4(F, v(N, H, R)) :- lattice_member[$kernel](F, N, H, R).\nc5(F, v(N, P)) :- lattice_member_prem[$kernel](F, N, P).\n";

/// The rules that read cells; in every other world none folds a group its cells share, which takes no change by delta.
fn cells(seed: u64) -> String {
    CELLS.lines().filter(|l| seed % 2 == 1 || !l.starts_with("a3(")).map(|l| format!("{l}\n")).collect()
}

/// A WORLD SERVED AND EDITED ANSWERS AS ONE SERVED ANEW: facts and rules come and go at random, and after each edit every
/// relation, a few proofs and refusals and what the watcher was told are set beside a world given the same statements.
fn served(of: Of, seed: u64, worlds: u64) {
    let mut bad = Vec::new();
    let (mut edits, mut by_delta) = (0, 0);
    let mut serve = Serve::new();
    'worlds: for s in seed..seed + worlds {
        let r = &mut Rng(s);
        let mut facts: std::collections::BTreeSet<String> = (0..4 + r.below(10)).map(|_| fact(r)).collect();
        let mut rules: std::collections::BTreeSet<String> = (0..3 + r.below(6)).map(|_| rule(r, of)).collect();
        let head = match of {
            Of::Lattice => "edb(e).\nedb(n).\nedb(w).\nlattice best(A, min C).\n",
            Of::Sealed => "edb(e).\nedb(n).\nedb(w).\nsealed(provenance).\n",
            Of::There | Of::Swaps => "edb(e).\nedb(n).\nedb(w).\nlattice best(A, min C).\nsealed(provenance).\n",
            Of::Tree => "edb(e).\nedb(n).\nedb(w).\nedb(par).\ntree par(P, C) closure anc.\npar(a, b).\npar(b, c).\n",
            Of::Cells => &cells(s),
            Of::Plain | Of::Unknown | Of::Hole | Of::Asks => "edb(e).\nedb(n).\nedb(w).\n",
        };
        let text = |facts: &std::collections::BTreeSet<String>, rules: &std::collections::BTreeSet<String>| head.to_string() + &rules.iter().chain(facts).cloned().collect::<Vec<_>>().join("\n") + "\n";
        let Ok(id) = serve.world(&text(&facts, &rules)) else { continue };
        let rels: Vec<_> = SERVED.iter().map(|x| json!({ "rel": x })).collect();
        serve.ask(json!({ "op": "watch", "session": id, "rels": rels }));
        let mut before: Vec<_> = SERVED.iter().map(|x| serve.rows(id, x).0).collect();
        for step in 1..16 {
            let (mut out, mut come) = (Vec::new(), Vec::new());
            let of_rules = r.chance(15);
            for _ in 0..1 + r.below(3) {
                let (all, new) = if of_rules { (&mut rules, rule(r, of)) } else { (&mut facts, if r.chance(8) { format!("g({}, {}).", r.of(&NAMES), r.of(&NAMES)) } else { fact(r) }) };
                if all.len() > 1 && r.chance(50) {
                    let x = all.iter().nth(r.below(all.len())).unwrap().clone();
                    all.remove(&x);
                    if come.contains(&x) { come.retain(|y| *y != x) } else { out.push(x) }
                } else if !out.contains(&new) && all.insert(new.clone()) {
                    come.push(new);
                }
            }
            let named: Vec<&str> = out.iter().map(|x| if of_rules { x.as_str() } else { x.trim_end_matches('.') }).collect();
            let edit = |id: u64| json!({ "op": "edit", "session": id, "out": named, "rofl": come.join("\n") });
            // (a fork takes the edit first, as one tries it there)
            let fork = r.chance(25).then(|| serve.ask(json!({ "op": "fork", "session": id }))["session"].as_u64().unwrap());
            if let Some(f) = fork {
                serve.ask(edit(f));
            }
            let a = serve.ask(edit(id));
            let all = text(&facts, &rules);
            let mut red = |what: String| bad.push(format!("seed {s}, step {step}, out {out:?}, in {come:?}: {what}\n{all}"));
            let fresh = match (serve.world(&all), a["ok"] == json!(true)) {
                (Ok(f), true) => f,
                (Err(_), false) => continue 'worlds,
                (f, _) => {
                    red(format!("the edit answered {a}, the world anew {f:?}"));
                    continue 'worlds;
                }
            };
            if !of_rules {
                edits += 1;
                by_delta += usize::from(a["full"].is_null());
            }
            let mut told: std::collections::BTreeMap<String, [std::collections::BTreeSet<String>; 2]> = Default::default();
            for c in a["changes"].as_array().into_iter().flatten() {
                for (k, x) in ["added", "removed"].iter().enumerate() {
                    told.entry(c["rel"].as_str().unwrap().to_string()).or_default()[k].extend(c[x].as_array().unwrap().iter().map(|r| r.to_string()));
                }
            }
            for (i, rel) in SERVED.iter().enumerate() {
                let (here, there) = (serve.rows(id, rel), serve.rows(fresh, rel));
                if let Some(tried) = fork.map(|f| serve.rows(f, rel)).filter(|x| *x != there) {
                    red(format!("{rel} of a fork: {tried:?}\n  anew: {there:?}"));
                    continue 'worlds;
                }
                if here != there {
                    red(format!("{rel}: {here:?}\n  anew: {there:?}"));
                    continue 'worlds;
                }
                let moved = [here.0.difference(&before[i]).count(), before[i].difference(&here.0).count()];
                let said = told.get(*rel).map_or([0, 0], |t| [t[0].len(), t[1].len()]);
                // (a relation left open holds no rows to tell of)
                if moved != said && *rel != "open" {
                    red(format!("{rel}: the watcher was told {said:?} of {moved:?}: {}", a["changes"]));
                    continue 'worlds;
                }
                before[i] = here.0;
                let at = |r: &mut Rng| [r.of(&NAMES), r.of(&["a", "b", "c", "d", "1", "2", "3"])].map(|x| x.to_string());
                let row = before[i].iter().nth(r.below(before[i].len().max(1))).map(|x| serde_json::from_str::<Vec<String>>(x).unwrap());
                for (op, args) in row.map(|x| ("why", x)).into_iter().chain(r.chance(30).then(|| ("whynot", at(r).to_vec()))) {
                    let q = format!("{rel}({})", args.join(", "));
                    let [x, y] = [id, fresh].map(|w| serve.ask(json!({ "op": op, "session": w, "query": q })));
                    if x != y {
                        red(format!("{op} {q}: {x}\n  anew: {y}"));
                        continue 'worlds;
                    }
                }
            }
            for f in [fork, Some(fresh)].into_iter().flatten() {
                serve.ask(json!({ "op": "close", "session": f }));
            }
        }
        serve.ask(json!({ "op": "close", "session": id }));
    }
    assert!(bad.is_empty(), "{} of {worlds} worlds:\n{}", bad.len(), bad.join("\n"));
    assert!(2 * by_delta > edits, "{by_delta} of {edits} edits of facts by delta");
}

#[test]
fn served_worlds_of_plain_rules() {
    served(Of::Plain, 7000, 20);
}

/// A cell whose best value goes takes the next one, though that one was held before and still stands.
#[test]
fn a_lattice_cell_falls_back_to_a_value_it_held() {
    let rules = "edb(e).\nedb(n).\nlow(A, C) :- w(A, C).\nt(X, Y) :- e(X, Y).\nt(X, Z) :- t(X, Y), e(Y, Z).\na7(X, N) :- n(X), N is count(Y : t(X, Y)).\n\
a9(X, M) :- M is max(W : t(X, Y), w(Y, W)).\nup(X) :- a7(X, N), N > 1, t(X, X).\nlattice far(A, max C).\nfar(A, C) :- t(A, B), w(B, C).\nfar(A, C) :- low(A, C), up(A).\n\
e(a, f).\ne(b, d).\ne(e, a).\ne(f, e).\nw(a, 1).\nw(d, 5).\n";
    let mut serve = Serve::new();
    let id = serve.world(&format!("{rules}e(f, b).\n")).unwrap();
    for r in [json!({ "op": "edit", "session": id, "out": [], "rofl": "n(a)." }), json!({ "op": "edit", "session": id, "out": ["e(f, b)"], "rofl": "" })] {
        assert_eq!(serve.ask(r)["ok"], json!(true));
    }
    let anew = serve.world(&format!("{rules}n(a).\n")).unwrap();
    assert_eq!(serve.rows(id, "far"), serve.rows(anew, "far"));
}

#[test]
fn served_worlds_whose_rules_read_their_cells() {
    served(Of::Cells, 7400, 20);
}

#[test]
fn served_worlds_with_a_lattice() {
    served(Of::Lattice, 7100, 20);
}

#[test]
fn served_worlds_with_a_tree() {
    served(Of::Tree, 7200, 20);
}

#[test]
fn served_worlds_that_seal_their_derivations() {
    served(Of::Sealed, 7300, 20);
}

/// Facts as a file says them, in text or in the column form.
fn told(facts: &[String], columns: bool) -> String {
    if !columns {
        return facts.join("\n") + "\n";
    }
    let terms: Vec<&str> = NAMES.into_iter().chain(["1", "2", "3", "4", "5"]).collect();
    let table: String = terms.iter().map(|t| format!("{} {t}\n", if t.as_bytes()[0].is_ascii_digit() { "i" } else { "a" })).collect();
    let mut out = format!("-- rofl columns 1\nT {}\n{table}", terms.len());
    for (rel, n) in [("e", 2), ("n", 1), ("w", 2)] {
        let rows: Vec<Vec<&str>> = facts.iter().filter_map(|f| f.strip_prefix(rel)?.strip_prefix('(')?.strip_suffix(").")).map(|a| a.split(", ").collect()).collect();
        if !rows.is_empty() {
            out += &format!("R {rel} - {n} {}\n", rows.len());
            for j in 0..n {
                let col: Vec<String> = rows.iter().map(|r| std::char::from_digit(terms.iter().position(|t| *t == r[j]).unwrap() as u32, 36).unwrap().to_string()).collect();
                out += &(col.join(" ") + "\n");
            }
        }
    }
    out
}

/// A WORLD OF MANY FILES OF FACTS, which often state the same fact: of those an edit leaves as they were a run takes
/// what the kept world says they state, unread (mesh/files.rs). Files are edited, come and go; the kept world is asked
/// at once after each edit, live, and now and then once no live world is left, from its file.
#[test]
fn worlds_of_many_files() {
    let mut bad = Vec::new();
    for s in 6000..6040 {
        let r = &mut Rng(s);
        let w = Asked::new(&format!("files-{s}"));
        let of = if s % 4 == 0 { Of::Sealed } else { Of::Plain };
        // (what is asked reads all of them)
        let mut rules: Vec<String> = ["p0(X, Y) :- e(X, Y).".into()].into_iter().chain((0..6).map(|h| format!("all({h}, X, Y) :- p{h}(X, Y)."))).collect();
        rules.extend((0..4 + r.below(5)).map(|_| rule(r, of)));
        let mut files: Vec<Vec<String>> = (0..6).map(|_| (0..1 + r.below(6)).map(|_| fact(r)).collect()).collect();
        let mut among: Vec<bool> = (0..files.len()).map(|i| i < 4).collect();
        for step in 0..7 {
            for _ in 0..if step == 0 { 0 } else { 1 + r.below(2) } {
                let i = r.below(files.len());
                match r.below(12) {
                    0..=7 if files[i].is_empty() || r.chance(50) => files[i].push(fact(r)),
                    0..=7 => { let k = r.below(files[i].len()); files[i].remove(k); }
                    8..=9 => among[i] = !among[i],
                    10 => rules.push(rule(r, of)),
                    _ => files[i] = vec![fact(r)],
                }
            }
            if r.chance(25) {
                w.run("kept", &["down"], ENDS);
            }
            let write = |f: &str, t: String| std::fs::write(w.dir.join(f), t).unwrap();
            // (a rule's file may state facts too)
            write("r.rofl", format!("{}edb(e).\nedb(n).\nedb(w).\ne(a, b).\nn(c).\n{}\n", if of == Of::Sealed { "sealed(provenance).\n" } else { "" }, rules.join("\n")));
            let names: Vec<String> = (0..files.len()).map(|i| format!("f{i}.rofl")).collect();
            for (i, f) in files.iter().enumerate() {
                write(&names[i], told(f, i % 2 == 1));
            }
            let named = names.iter().zip(&among).filter(|x| *x.1).map(|x| x.0.as_str());
            let args: Vec<&str> = ["ask", "all(H, X, Y)", "r.rofl"].into_iter().chain(named).collect();
            if let Some(d) = w.differs(&args) {
                bad.push(format!("seed {s}, step {step}: {d}"));
                break;
            }
        }
        if bad.last().is_none_or(|b| !b.starts_with(&format!("seed {s},"))) {
            w.done();
        }
    }
    assert!(bad.is_empty(), "{} worlds:\n{}", bad.len(), bad.join("\n"));
}

/// What the edits above found, each the least world that shows it: its rules at each step, asked one question.
#[test]
fn worlds_the_random_edits_found() {
    const TREE: &str = "within_in(a, b).\nwithin_in(b, c).\nwithin_in(c, d).\npair(X, Y) :- within(X, Y), within_in(Y, _).\n";
    const SHRUG: &str = "w(a, 1).\nw(b, 0).\ntenth(K, V) :- w(K, W), V is 10 / W.\n";
    const TAG: &str = "edb(p).\ntag pr(A, B, viterbi P).\npr(A, B, W) :- p(A, B, W).\npr(A, C, T) :- pr(A, B, _), pr(B, C, _).\nfault(K, C) :- shrug[$kernel]($lattice(pr, main, 0, K), fault, C).\n";
    let with = |a: &str, b: &str| format!("{a}{b}");
    // (what it is, the question, the rules and the facts at each step)
    let cases: Vec<(&str, &str, Vec<(String, &str)>)> = vec![
        ("an answer that is not ground, asked twice", "u(X, Y)", vec![("q(3).\nu(X, Y) :- q(X).\n".into(), ""); 2]),
        ("one of a world with no derivations, its rules edited", "u(X, Y)", ["", "r(X) :- q(X).\n"].map(|r| (format!("sealed(provenance).\np(X) :- q(X).\nu(X, Y) :- p(X).\n{r}"), "q(3).\n")).to_vec()),
        ("a relation answered on demand that is not so any more", "v(X)", vec![("u(X, Y) :- q(X).\nv(X) :- u(X, 5).\n".into(), "q(3).\n"), ("u(X, Y) :- q(X), q(Y).\nv(X) :- u(X, 5).\n".into(), "q(3).\n")]),
        ("a closure walked as a tree after it was not", "pair(X, Y)", vec![(TREE.into(), ""), (with("tree within_in(P, C) closure within.\n", TREE), ""), (TREE.into(), "")]),
        ("a lattice declared after its rows were kept", "best(X, C)", vec![("best(X, C) :- w(X, C).\n".into(), "w(a, 1).\nw(a, 2).\n"), ("lattice best(X, min C).\nbest(X, C) :- w(X, C).\n".into(), "w(a, 1).\nw(a, 2).\n")]),
        ("a rule that reads the shrugs, gone and back", "why_not(T, C)", ["", "why_not(T, C) :- shrug[$kernel](T, fault, C).\n", "", "why_not(T, C) :- shrug[$kernel](T, fault, C).\n"].map(|r| (with(SHRUG, r), "")).to_vec()),
        ("a world that comes to ask for less", "x(X)", vec![("x(X) :- s(X).\ny(X) :- s(X).\nexplain_request(why, y(X)) :- x(X).\n".into(), "s(1).\n"), ("asks(x).\nx(X) :- s(X).\ny(X) :- s(X).\nexplain_request(why, y(X)) :- x(X).\n".into(), "s(1).\n")]),
        ("a world that reads its derivations", "by(R)", ["s(1).\ns(2).\n", "s(1).\ns(2).\ns(3).\n", "", "s(1).\n"].map(|f| ("p(X) :- s(X).\nby(R) :- derived_by[$kernel]($fact(p, main, _), R, _).\n".into(), f)).to_vec()),
        ("a world judged in rounds, made live", "pr(A, B, P)", vec![(TAG.into(), "p(a, b, 500000).\np(b, c, 2000000).\n"), (TAG.into(), "p(a, b, 500000).\n"), (TAG.into(), "p(a, b, 500000).\np(b, c, 200000).\n")]),
    ];
    let bad: Vec<String> = cases.iter().enumerate().filter_map(|(k, (what, q, steps))| {
        let w = Asked::new(&format!("found-{k}"));
        let bad = steps.iter().enumerate().find_map(|(i, (rules, facts))| {
            std::fs::write(w.dir.join("r.rofl"), rules).unwrap();
            std::fs::write(w.dir.join("f.rofl"), facts).unwrap();
            w.differs(&["ask", q, "--state", "r.rofl", "f.rofl"]).or_else(|| w.differs(&["ask", q, "r.rofl", "f.rofl"])).map(|d| format!("{what}, step {i}: {d}"))
        });
        if bad.is_none() {
            w.done();
        }
        bad
    }).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A change that takes a fact out and gives it back another way, and breaks beside it what was read with it: a group
/// that was empty, or a name that was denied. And the cells of the aggregates read as facts, a group's value moved and a
/// group no rule asks for any more. Each world kept, taken on from its files, and live.
#[test]
fn what_a_change_breaks_beside_a_fact_that_comes_back() {
    const EMPTY: &str = "edb(old).\nedb(new).\nedb(of).\nstep(X) :- old(X).\nstep(X) :- new(X).\nmeter(X, N) :- step(X), N is count(Y : of(X, Y)).\n";
    const DENIED: &str = "edb(old).\nedb(new).\nedb(of).\nstep(X) :- old(X).\nstep(X) :- new(X).\nmeter(X, 0) :- step(X), not of(X, _).\n";
    const CELLS: &str = "edb(root).\nedb(of).\ntold(X, N) :- root(X), N is count(Y : of(X, Y)).\nmeter(C, N) :- agg_cell[$kernel](C, N, _).\n";
    let moves = ["old(a).\n", "new(a).\nof(a, b).\n", "old(a).\n", "new(a).\nof(a, b).\nof(a, c).\n"];
    let cells = ["root(a).\nroot(b).\nof(a, b).\n", "root(a).\nroot(b).\nof(a, b).\nof(a, c).\n", "root(a).\nroot(b).\n", "root(a).\n", "root(a).\nof(a, d).\n"];
    let mut bad = Vec::new();
    for (k, (rules, steps)) in [(EMPTY, &moves[..]), (DENIED, &moves), (CELLS, &cells)].into_iter().enumerate() {
        for sealed in [false, true] {
            for (how, args) in [("live", &["ask", "meter(X, N)", "r.rofl", "f.rofl"][..]), ("kept", &["ask", "meter(X, N)", "--state", "r.rofl", "f.rofl"])] {
                let w = Asked::new(&format!("back-{k}-{sealed}-{how}"));
                std::fs::write(w.dir.join("r.rofl"), if sealed { "sealed(provenance).\n" } else { "" }.to_string() + rules).unwrap();
                let d = steps.iter().enumerate().find_map(|(i, facts)| {
                    std::fs::write(w.dir.join("f.rofl"), facts).unwrap();
                    w.differs(args).map(|d| format!("{how}, sealed {sealed}, step {i}: {d}"))
                });
                w.run("kept", &["down"], ENDS);
                match d {
                    Some(d) => bad.push(d),
                    None => w.done(),
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The rules of a relation answered on demand that no rule calls are not in the world: a question of it needs what
/// they read all the same.
#[test]
fn a_question_answered_on_demand_runs_what_its_rules_read() {
    let w = Asked::new("on-demand");
    std::fs::write(w.dir.join("r.rofl"), "e(1, 2).\np(X, Y) :- e(Y, X).\nu(X, Y) :- p(X, _).\n").unwrap();
    assert_eq!(w.run("fresh", &["ask", "u(X, Y)", "r.rofl"], ENDS).1.trim(), "X = 2, Y = ?Y");
    w.done();
}

/// The statements of a file, each with the comments before it.
fn statements(text: &str) -> Vec<String> {
    let (mut out, mut cur) = (Vec::new(), String::new());
    for l in text.lines() {
        cur += l;
        cur.push('\n');
        let code = l.split(" %").next().unwrap_or("").split(" --").next().unwrap_or("").trim();
        if code.ends_with('.') && !code.starts_with('%') && !code.starts_with("--") {
            out.push(std::mem::take(&mut cur));
        }
    }
    out.push(cur);
    out
}

/// A world whose own files say what a run of it measured, which two evaluations say otherwise.
const NOT_ONE_ANSWER: [&str; 1] = ["plan-world.rofl"];

/// ONE WORLD SAYS ONE THING, whichever worker comes first and however many there are: its rows, its holes, its shrugs.
/// Over a cell that faults (10 / 0), each rule that read it, or what rests on it, is named.
#[test]
fn one_world_says_one_thing() {
    let w = Asked::new("one-thing");
    let base = "edb(we).\nwe(b, 0).\nwe(b, 2).\nlattice lw(K, min V).\nlw(K, V) :- we(K, W), V is 10 / W.\nwq(K) :- lw(K, _).\n";
    for (i, (more, named)) in [("", 1), ("lw(K, V) :- wq(K), we(K, V).\n", 1), ("z(K) :- wq(K).\nw2(K, V) :- lw(K, V).\n", 3), ("lw(K, V) :- wq(K), we(K, V).\nz(K) :- wq(K).\nw2(K, V) :- lw(K, V).\n", 3)].into_iter().enumerate() {
        let f = w.dir.join(format!("w{i}.rofl"));
        std::fs::write(&f, format!("{base}{more}")).unwrap();
        let mut first = None;
        for k in 0..24 {
            let out = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("load").arg(&f).env("ROFL_JOBS", (k % 4 + 1).to_string()).output().unwrap();
            let said = String::from_utf8(out.stdout).unwrap();
            let first = first.get_or_insert_with(|| said.clone());
            assert_eq!(*first, said, "world {i}, run {k}");
            assert_eq!(said.lines().filter(|l| l.starts_with("hole[$kernel]($rule(") && l.ends_with(",support_withdrawn)")).count(), named, "world {i}: {said}");
        }
    }
}

/// A name no rule, fact or `edb` has is said at once, over a world with no end and over one kept, and the world kept
/// answers what it did.
#[test]
fn a_name_the_world_lacks_evaluates_nothing() {
    let w = Asked::new("lacks");
    std::fs::write(w.dir.join("w.rofl"), "edb(s). s(0).\np(X) :- s(X).\np(Y) :- p(X), Y is X + 1.\nq(X) :- s(X).\n").unwrap();
    let ask = |q: &str| w.run("kept", &["ask", q, "w.rofl"], ENDS);
    for q in ["nosuch(X)", "q(X)", "nosuch(X)", "q(X)"] {
        let (code, out, err) = ask(q);
        let said = if q == "q(X)" { code == Some(0) && out.contains("X = 0") } else { code == Some(4) && (out.clone() + &err).contains("there is no relation nosuch") };
        assert!(said, "{q}: exit {code:?}\n{out}{err}");
    }
    // nor is a world whose rules read its shrugs refused for what they, run by nobody, would have read
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/checks/agg-shrug-join.rofl"), w.dir.join("w.rofl")).unwrap();
    let (code, out, err) = ask("nosuch(X)");
    assert!(code == Some(4), "exit {code:?}\n{out}{err}");
    w.done();
}

/// Every `shards`-th world of `examples/checks` from the `shard`-th: three edits, its statements in two files, the
/// plain facts apart, as a live world takes them; `sealed`, keeping no derivation, as mesh/layers.rs takes them.
fn of_the_tree(shard: u64, shards: u64, sealed: bool) {
    let checks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/checks");
    let mut files: Vec<PathBuf> = std::fs::read_dir(checks).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "rofl") && std::fs::metadata(p).unwrap().len() < 8_000).collect();
    files.sort();
    let (mut bad, mut asked) = (Vec::new(), 0);
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        // (by its name: a world added does not deal the others other edits)
        let k = name.bytes().fold(0u64, |k, b| k.wrapping_mul(31).wrapping_add(b as u64));
        if k % shards != shard {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let all = statements(&text);
        let heads: Vec<String> = all.iter().filter(|s| s.contains(":-")).filter_map(|s| {
            let l = s.lines().find(|l| l.contains(":-"))?;
            let head = l.split(":-").next()?.trim();
            let (rel, args) = head.split_once('(')?;
            let args = args.strip_suffix(')')?;
            let plain = rel.chars().all(|c| c.is_alphanumeric() || c == '_') && !args.contains(['(', ':', '"']);
            plain.then(|| format!("{rel}({})", (0..=args.matches(',').count()).map(|i| format!("V{i}")).collect::<Vec<_>>().join(", ")))
        }).collect();
        if NOT_ONE_ANSWER.contains(&name.as_str()) || heads.is_empty() {
            continue;
        }
        let r = &mut Rng(k);
        let fact = |s: &String| !s.contains(":-") && s.lines().any(|l| l.contains('(') && l.trim_end().ends_with(").") && l.starts_with(|c: char| c.is_ascii_lowercase()) && !["edb(", "tree ", "sealed", "function ", "lattice ", "import"].iter().any(|d| l.starts_with(d)));
        let w = Asked::new(&format!("tree-{sealed}-{name}"));
        let mut out = vec![false; all.len()];
        let q = &heads[r.below(heads.len())];
        let mut args = vec!["ask", q.as_str()];
        if r.chance(60) {
            args.push("--state");
        }
        args.extend(["rules.rofl", "facts.rofl"]);
        for step in 0..4 {
            for _ in 0..if step == 0 { 0 } else { r.below(3) } {
                let i = r.below(all.len());
                out[i] = !out[i];
            }
            let part = |facts: bool| all.iter().zip(&out).filter(|(s, o)| !**o && fact(s) == facts).map(|(s, _)| s.as_str()).collect::<String>();
            std::fs::write(w.dir.join("rules.rofl"), if sealed { "sealed(provenance).\n" } else { "" }.to_string() + &part(false)).unwrap();
            std::fs::write(w.dir.join("facts.rofl"), part(true)).unwrap();
            asked += 1;
            if let Some(d) = w.differs(&args) {
                bad.push(format!("{name}, step {step}: {d}"));
                break;
            }
        }
        if bad.last().is_none_or(|b| !b.starts_with(&name)) {
            w.done();
        }
    }
    assert!(asked > 0);
    assert!(bad.is_empty(), "{} worlds:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn worlds_of_the_tree_1_of_4() {
    of_the_tree(0, 24, false);
}

#[test]
fn worlds_of_the_tree_2_of_4() {
    of_the_tree(1, 24, false);
}

#[test]
fn worlds_of_the_tree_3_of_4() {
    of_the_tree(2, 24, false);
}

#[test]
fn worlds_of_the_tree_4_of_4() {
    of_the_tree(3, 24, false);
}

/// All of them, some ten minutes: after a change of how a world is kept or taken on.
#[test]
#[ignore]
fn every_world_of_the_tree() {
    std::thread::scope(|sc| (4..24).step_by(5).for_each(|k| {
        sc.spawn(move || (k..k + 5).for_each(|i| of_the_tree(i, 24, false)));
    }));
}

#[test]
fn sealed_worlds_of_the_tree() {
    of_the_tree(4, 24, true);
}

/// All of them keeping no derivation, some ten minutes.
#[test]
#[ignore]
fn every_sealed_world_of_the_tree() {
    std::thread::scope(|sc| (0..24).step_by(6).for_each(|k| {
        sc.spawn(move || (k..k + 6).for_each(|i| of_the_tree(i, 24, true)));
    }));
}
