//! A WORLD OF TICKS, asked through a session and through `rofl load --ticks`: what a tick stages is the next tick's,
//! a fact of no arguments too, and a tick that stages nothing new does not advance.
use rofl::session::Session;
use std::path::Path;

const W: &str = "edb(q). edb(go). q(1). q(2). go(1).\nflag()@next :- N is count(B : q(B)), N > 1.\nq(3)@next :- go(1).\nq(B)@next :- q(B).\n";

fn boot() -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../boot.rofl")).unwrap()
}

#[test]
fn a_session_ticks_until_nothing_new_is_staged() {
    let mut s = Session::fresh(50_000_000);
    s.load(&boot(), None).unwrap();
    s.load(W, None).unwrap();
    assert!(s.tick().unwrap().advanced, "the first tick stages q(3) and flag()");
    assert_eq!(s.ask("q(X)").unwrap().rows, vec![vec!["1".to_string()], vec!["2".into()], vec!["3".into()]]);
    assert_eq!(s.ask("flag()").unwrap().rows.len(), 1, "a staged fact of no arguments holds in the next tick");
    let t = s.tick().unwrap();
    assert!(!t.advanced && t.quiescent, "the second tick stages what the first held");
    assert_eq!(s.ask("q(X)").unwrap().rows.len(), 3);
}

#[test]
fn load_runs_the_ticks_a_fact_of_no_arguments_staged() {
    let dir = std::env::temp_dir().join(format!("rofl-ticks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("w.rofl");
    std::fs::write(&f, W).unwrap();
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_rofl"))
        .args(["load", "--ticks", "2", "--ask", "flag()"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../boot.rofl"))
        .arg(&f)
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .output()
        .unwrap();
    let (out, err) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert_eq!(o.status.code(), Some(0), "{out}{err}");
    assert!(!err.contains("refused"), "{err}");
    assert!(out.contains("true"), "{out}");
}

/// `rofl serve` over one world, a request a line.
struct Serve(std::process::Child, std::io::BufReader<std::process::ChildStdout>, serde_json::Value);

impl Serve {
    fn of(world: &str) -> Serve {
        use std::process::{Command, Stdio};
        let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let out = std::io::BufReader::new(c.stdout.take().unwrap());
        let mut s = Serve(c, out, serde_json::Value::Null);
        s.2 = s.say(serde_json::json!({ "op": "fresh" }))["session"].clone();
        s.say(serde_json::json!({ "op": "load", "rofl": world }));
        s
    }
    fn say(&mut self, mut r: serde_json::Value) -> serde_json::Value {
        use std::io::{BufRead, Write};
        r["session"] = self.2.clone();
        writeln!(self.0.stdin.as_mut().unwrap(), "{r}").unwrap();
        let mut line = String::new();
        self.1.read_line(&mut line).unwrap();
        let v: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["ok"], true, "{r}: {v}");
        v
    }
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

const CELLS: [(&str, &str, usize, usize); 5] = [
    ("fold", "lattice best(A, min C).\nbest(k, Y)@next :- n(Y).\nbest(A, C)@next :- best(A, C).\n", 1, 0),
    ("fault", "edb(m). m(a).\nlattice best(A, min C).\nbest(k, Y)@next :- n(Y).\nbest(Y, Y)@next :- m(Y).\n", 1, 1),
    ("join", "lattice best(A, union S).\nbest(k, set(Y))@next :- n(Y).\n", 1, 0),
    ("tag", "tag best(A, tropical C).\nbest(k, Y)@next :- n(Y).\n", 1, 0),
    ("front", "best(k, Y)@next :- n(Y).\nbest(A, X) <= best(A, Y) :- Y < X.\n", 1, 0),
];

/// What a tick stages into a lattice is folded by its cell: `rofl serve` answers what the cell closed on, as
/// `rofl ask --ticks` does, and not each value staged.
#[test]
fn a_cell_a_tick_staged_into_is_answered_alike_by_serve_and_ask() {
    for (name, rules, rows, shrugs) in CELLS {
        let world = format!("edb(n). n(1). n(2).\n{rules}sees(Y) :- best(k, Y).\n");
        let dir = std::env::temp_dir().join(format!("rofl-ticks-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("w.rofl"), &world).unwrap();
        let mut s = Serve::of(&world);
        for t in 1..3 {
            s.say(serde_json::json!({ "op": "tick" }));
            for q in ["best(X, Y)", "sees(Y)"] {
                let o = std::process::Command::new(env!("CARGO_BIN_EXE_rofl"))
                    .args(["ask", q, "w.rofl", "--json", "--ticks", &t.to_string()])
                    .current_dir(&dir)
                    .env("XDG_CACHE_HOME", dir.join("cache"))
                    .output()
                    .unwrap();
                let asked: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{name}: {e}: {o:?}"));
                let served = s.say(serde_json::json!({ "op": "ask", "query": q }));
                for k in ["rows", "shrugs", "partial"] {
                    assert_eq!(served[k], asked[k], "{name}, tick {t}, {q}: {k}");
                }
                if (t, q) == (1, "best(X, Y)") {
                    assert_eq!((served["rows"].as_array().unwrap().len(), served["shrugs"].as_array().unwrap().len()), (rows, shrugs), "{name}: {served}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// The values staged stay the world's own: a change, a seed, a volume and a value taken out are evaluated with them.
#[test]
fn a_world_goes_on_with_the_values_its_cells_folded() {
    let best = |s: &mut Session| s.ask("best(k, Y)").unwrap().rows.into_iter().flatten().collect::<Vec<_>>();
    for (name, rules, _, _) in CELLS.iter().filter(|c| c.0 != "join") {
        let mut s = Session::fresh(50_000_000);
        s.load(&boot(), None).unwrap();
        s.load(&format!("edb(n). n(1). n(2).\n{rules}"), None).unwrap();
        assert!(s.tick().unwrap().advanced);
        let mut f = s.fork();
        f.load("edb(o). o(1).", None).unwrap();
        assert_eq!(best(&mut f), ["1"], "{name}: a fact told");
        let p = std::env::temp_dir().join(format!("rofl-ticks-{}-{name}.vol", std::process::id()));
        f.keep_volume(&p.to_string_lossy()).unwrap();
        let mut v = Session::open_volume(&p.to_string_lossy(), 50_000_000).unwrap();
        assert_eq!(best(&mut v), ["1"], "{name}: a volume");
        v.load("o(2).", None).unwrap();
        assert_eq!(best(&mut v), ["1"], "{name}: a volume and a fact told");
        let _ = std::fs::remove_file(&p);
        let seed = s.save();
        assert_eq!(best(&mut Session::open(&seed, 50_000_000).unwrap()), ["1"], "{name}: a seed");
        let mut f = s.fork();
        f.retract("best(k, 1)").unwrap();
        assert_eq!(best(&mut f), ["2"], "{name}: the least taken out");
        s.retract_delta("best(k, 1)").unwrap();
        assert_eq!(best(&mut s), ["2"], "{name}: the least taken out, by delta");
    }
}

/// What `derived_by` tells of the world's own relations: `rel arg tick`, sorted, and whether it says it is short.
fn derivations(s: &mut Serve, tick: &str) -> (Vec<String>, serde_json::Value) {
    let a = s.say(serde_json::json!({ "op": "ask", "query": format!("derived_by($fact(R, main, $cons(X, $nil)), _, {tick})") }));
    let mut rows: Vec<String> = a["rows"].as_array().unwrap_or_else(|| panic!("{a}")).iter().map(|r| r.as_array().unwrap().iter().enumerate().filter(|(i, _)| *i != 2).map(|(_, x)| x.as_str().unwrap()).collect::<Vec<_>>().join(" ")).filter(|r| r.starts_with("d_")).collect();
    rows.sort();
    assert_eq!(a["partial"], !a["short"].is_null(), "{a}");
    (rows, a["short"].clone())
}

const D: &str = "edb(d_e). edb(d_n).\nd_p(X) :- d_e(X).\nd_q(X)@next :- d_p(X).\nd_n(M)@next :- d_n(N), N < 9, M is N + 1.\n";

fn moved(world: &str) -> Serve {
    let mut s = Serve::of(world);
    assert_eq!(s.say(serde_json::json!({ "op": "tick" }))["advanced"], true);
    s.say(serde_json::json!({ "op": "edit", "out": ["d_q(X)@next :- d_p(X)."], "rofl": "d_h(X)@next :- d_p(X).\n" }));
    s.say(serde_json::json!({ "op": "load", "rofl": "d_e(b). d_e(c)." }));
    s.say(serde_json::json!({ "op": "retract", "query": "d_e(c)" }));
    assert_eq!(s.say(serde_json::json!({ "op": "tick" }))["advanced"], true);
    s
}

const ALL: [&str; 6] = ["d_h b 2", "d_n 1 1", "d_n 2 2", "d_p a 0", "d_p b 1", "d_q a 1"];

#[test]
fn a_session_tells_the_derivations_of_every_tick() {
    let mut s = moved(&format!("{D}d_n(0). d_e(a).\n"));
    let of = |t: &str| ALL.iter().filter(|r| r.ends_with(t)).map(|r| r[..r.len() - 2].to_string()).collect::<Vec<_>>();
    for _ in 0..2 {
        assert_eq!(derivations(&mut s, "T"), (ALL.map(String::from).to_vec(), serde_json::Value::Null));
        for t in ["0", "1", "2"] {
            assert_eq!(derivations(&mut s, t), (of(t), serde_json::Value::Null), "tick {t}");
        }
    }
}

#[test]
fn facts_in_columns_end_with_their_tick_and_are_told_of() {
    let mut s = Serve::of(&format!("{D}d_n(0).\n"));
    s.say(serde_json::json!({ "op": "load", "rofl": "-- rofl columns 1\nT 1\na a\nR d_e - 1 1\n0\n" }));
    s.say(serde_json::json!({ "op": "tick" }));
    assert_eq!(s.say(serde_json::json!({ "op": "ask", "query": "d_e(X)" }))["rows"], serde_json::json!([]));
    assert_eq!(derivations(&mut s, "T"), (["d_n 1 1", "d_p a 0", "d_q a 1"].map(String::from).to_vec(), serde_json::Value::Null));
    assert_eq!(derivations(&mut s, "0").0, ["d_p a"]);
}

#[test]
fn a_world_opened_from_an_image_names_the_ticks_it_cannot_tell() {
    let f = std::env::temp_dir().join(format!("rofl-ticks-{}.kept", std::process::id()));
    let mut s = moved(&format!("{D}d_n(0). d_e(a).\n"));
    s.say(serde_json::json!({ "op": "keep", "path": f }));
    s.2 = s.say(serde_json::json!({ "op": "open", "keptPath": f }))["session"].clone();
    let short = derivations(&mut s, "T").1;
    assert!(short.as_str().is_some_and(|w| w.contains("in the ticks before 2") && w.contains("seed or an image")), "{short}");
    std::fs::remove_file(&f).ok();
}

#[test]
fn a_past_tick_asked_scans_nothing_again() {
    let dir = std::env::temp_dir().join(format!("rofl-ticks-scan-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (sh, log) = (dir.join("scan.sh"), dir.join("log"));
    std::fs::write(&sh, format!("echo x >> {0}\necho \"d_e(s$(grep -c x {0})).\"\n", log.display())).unwrap();
    let mut s = Serve::of(&format!("{D}scanner(k, \"sh {}\"). scan_request(k, \"a\").\n", sh.display()));
    s.say(serde_json::json!({ "op": "tick" }));
    assert_eq!(derivations(&mut s, "T"), (["d_p s1 0", "d_q s1 1"].map(String::from).to_vec(), serde_json::Value::Null));
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "x\n");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_declaration_outlives_the_facts_retracted_after_a_tick() {
    let mut s = Serve::of("edb(d_e). edb(d_s).\nd_p(X) :- d_e(X).\nd_r(X) :- d_s(X).\nd_e(a).\n");
    s.say(serde_json::json!({ "op": "retract", "query": "d_e(a)" }));
    s.say(serde_json::json!({ "op": "tick" }));
    s.say(serde_json::json!({ "op": "load", "rofl": "d_s(b)." }));
    s.say(serde_json::json!({ "op": "retract", "query": "d_s(b)" }));
    assert_eq!(s.say(serde_json::json!({ "op": "ask", "query": "edb(d_s)" }))["rows"].as_array().unwrap().len(), 1);
}
