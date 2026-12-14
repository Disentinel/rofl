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
