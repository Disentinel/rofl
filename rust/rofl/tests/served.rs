//! ANOTHER WORLD IN ANOTHER PROCESS (docs/intents.md 7, scenario 5): a `rofl` adapter whose address is a command,
//! `rofl serve FILE...`, asks the world that process serves, as session 1, instead of evaluating the files itself.
//! Planted: `served_other_session` asks another session than the served world's, and the pages are red.
use rofl::session::Session;

const COLLEAGUE: &str = "owns(ana, billing). owns(ana, ledger). owns(bo, search).\nowner(S, P) :- owns(P, S).\n";

fn world(address: &str) -> String {
    format!("adapter(team, rofl, \"{address}\").
capability(owner_of, team, reads).
arg(owner_of, 1, service, atom).
answers(owner_of, owner, 3).
incident(i1, billing). incident(i2, search). incident(i3, payroll).
want owner_of(S) :- incident(_, S).
page(I, P) :- incident(I, S), want_arg(W, 1, S), owner[team](W, S, P).
")
}

fn rows(text: &str, q: &str) -> Vec<Vec<String>> {
    let mut s = Session::fresh(1_000_000);
    s.load(text, None).unwrap();
    s.evaluate().unwrap();
    let mut r = s.ask(q).unwrap().rows;
    r.sort();
    r
}

#[test]
fn a_world_another_process_serves_answers_its_wants() {
    let d = std::env::temp_dir().join(format!("rofl-served-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let file = d.join("colleague.rofl");
    std::fs::write(&file, COLLEAGUE).unwrap();
    let served = rows(&world(&format!("{} serve {}", env!("CARGO_BIN_EXE_rofl"), file.display())), "page(I, P)");
    assert_eq!(served, [["i1", "ana"], ["i2", "bo"]], "the pages of a served world");
    assert_eq!(rows(&world(&file.display().to_string()), "page(I, P)"), served, "the same world in this process");
}

#[test]
fn a_served_world_that_cannot_start_fails_its_wants() {
    let r = rows(&world("/nonexistent/rofl serve x.rofl"), "failed(W, Why)");
    assert_eq!(r.len(), 3, "{r:?}");
    assert!(r[0][1].contains("/nonexistent/rofl"), "{r:?}");
}

/// A WORLD SERVED LETS GO, WHILE NOTHING IS ASKED, OF WHAT ITS CHANGES TOOK OUT: eight edges of twenty rings out and back, and
/// at rest it holds next to nothing of the two fifths of its paths that went; its rows are those of a world evaluated afresh.
#[cfg(unix)]
#[test]
fn a_served_world_at_rest_holds_nothing_of_what_went() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    const N: usize = 60;
    let edge = |g: usize, i: usize| format!("e(r{g}n{i}, r{g}n{})", (i + 1) % N);
    let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").env("MESH_TRACE", "1").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let (told, rests) = std::sync::mpsc::channel();
    let heard = BufReader::new(c.stderr.take().unwrap());
    std::thread::spawn(move || heard.lines().map_while(Result::ok).filter(|l| l.starts_with("at rest: ")).for_each(|l| _ = told.send(l)));
    let (mut to, mut from) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
    let mut say = |r: serde_json::Value| -> serde_json::Value {
        writeln!(to, "{r}").unwrap();
        let mut l = String::new();
        from.read_line(&mut l).unwrap();
        let a: serde_json::Value = serde_json::from_str(&l).unwrap();
        assert_eq!(a["ok"], true, "{a}");
        a
    };
    let text = "edb(e).\np(X, Y) :- e(X, Y).\np(X, Z) :- p(X, Y), e(Y, Z).\n".to_string() + &(0..20).flat_map(|g| (0..N).map(move |i| edge(g, i) + ".\n")).collect::<String>();
    let mut world = || {
        let s = say(serde_json::json!({ "op": "fresh" }))["session"].clone();
        say(serde_json::json!({ "op": "load", "session": s, "rofl": text }));
        say(serde_json::json!({ "op": "evaluate", "session": s }));
        s
    };
    let (edited, fresh) = (world(), world());
    for g in 0..8 {
        rests.try_iter().for_each(drop);
        say(serde_json::json!({ "op": "edit", "session": edited, "out": [edge(g, 7)], "rofl": "" }));
        say(serde_json::json!({ "op": "edit", "session": edited, "out": [], "rofl": edge(g, 7) + "." }));
    }
    let rest = std::iter::once(rests.recv_timeout(std::time::Duration::from_secs(60)).unwrap()).chain(rests.try_iter()).last().unwrap();
    let words: Vec<usize> = rest.split(' ').filter_map(|w| w.parse().ok()).collect();
    let (gone, all) = (words[0], words[1]);
    let mut rows = |s| {
        let mut r: Vec<String> = say(serde_json::json!({ "op": "ask", "session": s, "query": "p(X, Y)" }))["rows"].as_array().unwrap().iter().map(|r| r.to_string()).collect();
        r.sort();
        r
    };
    let now = rows(edited);
    assert_eq!(now.len(), 20 * N * N);
    assert!(now == rows(fresh), "its rows are not those of a fresh world");
    let _ = c.kill();
    let _ = c.wait();
    assert!(gone * 16 <= all, "{gone} words of {all} are of what went");
}
