//! A QUESTION OF A VIEW (`view node_of(E, N).`, no store holds its rows) is answered by solving its rules' bodies
//! over what the world derived: `rofl load --ask` of one said `(empty)` while mesh answered from its rows alone.
use std::process::Command;

fn ask(q: &str) -> String {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/views/views.rofl");
    let boot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../boot.rofl");
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["load", "--ask", q, boot, dir]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn a_view_is_asked_over_the_rows_its_rules_read() {
    assert_eq!(ask("node_of(5, N)"), "N = 6\nN = 7\n\n");
    assert_eq!(ask("node_of(E, 7)"), "E = 5\nE = 6\n\n");
}

/// `view step_in` of the JS model beside `step_in[whatwg]` of the HTML standard's facts: a rule over the facts was
/// unfolded into the view's rules, of another book, matched none, and was dropped (an iframe lost its navigation).
#[test]
fn facts_of_a_views_name_in_another_book_are_read_as_stored() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/views/books.rofl");
    let boot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../boot.rofl");
    let out = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["load", "--ask", "reads(P, X)", boot, dir]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "P = 10, X = 11\nP = 10, X = 12\n\n");
}

/// A view of a book other than main asked twice by `rofl ask`: the first run answered it `(empty)`, and where the first
/// solved it over its rows, the kept world of the second held none.
#[test]
fn a_view_asked_again_is_answered_from_the_kept_world() {
    let dir = std::env::temp_dir().join(format!("rofl-view-again-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let world = dir.join("w.rofl");
    std::fs::write(&world, "edb(a). edb(b).\na(1, 2). a(3, 4). b(3).\nview v(X, Y).\nv[g](X, Y) :- a(X, Y), not b(X).\nw(X) :- v[g](X, _).\nimports(main, g). imports(g, main).\n").unwrap();
    let run = |q: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).args(["ask", q]).arg(&world).output().unwrap();
        (String::from_utf8_lossy(&o.stdout).trim().to_string(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let answers = [run("v[g](X, Y)"), run("v[g](X, Y)"), run("v(X, Y)"), run("w(X)")];
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).arg("down").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(answers.each_ref().map(|a| a.0.as_str()), ["X = 1, Y = 2", "X = 1, Y = 2", "X = 1, Y = 2", "X = 1"], "{answers:?}");
    assert!(answers[1].1.contains("answered from the kept world"), "{}", answers[1].1);
}

/// A view's rule edited under a kept world: the view is unfolded into its readers, whose own text the edit leaves as it
/// was, and the kept world went on answering by the rule as it had been.
#[test]
fn a_views_rule_edited_changes_what_its_readers_kept() {
    let dir = std::env::temp_dir().join(format!("rofl-view-edit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let world = dir.join("w.rofl");
    let run = |body: &str| {
        std::fs::write(&world, format!("e(1). e(2). v(2).\nview g(E).\nview h(E).\nh(E) :- {body}.\ng(E) :- h(E).\ns(E) :- g(E), e(E).\n")).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).args(["ask", "s(X)"]).arg(&world).output().unwrap();
        (String::from_utf8_lossy(&o.stdout).trim().to_string(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    assert_eq!(run("e(E)").0, "X = 1\nX = 2");
    let (said, how) = run("e(E), not v(E)");
    assert!(how.contains("by delta"), "{how}");
    assert_eq!(said, "X = 1");
    assert_eq!(run("e(E)").0, "X = 1\nX = 2");
    let _ = std::fs::remove_dir_all(&dir);
}

const OWN: &str = "aa(1). n(1). n(5). n(7).\nview st2(H).\nst2(H) :- aa(H).\ngg(S) :- st2(S).\nleft(S) :- n(S), not st2(S).\nall(P, S) :- st2[P](S).\n";

/// Facts given of a view beside its rules: its readers' copies read the rules alone and the facts were lost, `gg(5)`
/// missing and `left(5)` concluded, with nothing said. Given in the world's file, in a file edited under a kept and a
/// live world, in column form, and in another book, which a rule over any book reads.
#[test]
fn facts_given_of_a_view_count_beside_its_rules() {
    let dir = std::env::temp_dir().join(format!("rofl-view-own-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), OWN).unwrap();
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).args(args).args(["rules.rofl", "facts.rofl"]).output().unwrap();
        assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
        (String::from_utf8_lossy(&o.stdout).split_whitespace().collect::<Vec<_>>().join(" "), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let columns = "-- rofl columns 1\nT 2\ni 5\ni 6\nR st2 - 1 2\n0 1\n";
    let steps = [
        ("m(1).\n", "1", "5 7", "main 1"),
        ("st2(5).\n", "1 5", "7", "main 1 main 5"),
        ("st2(5). st2(6).\n", "1 5 6", "7", "main 1 main 5 main 6"),
        ("st2(6).\n", "1 6", "5 7", "main 1 main 6"),
        ("m(1).\n", "1", "5 7", "main 1"),
        (columns, "1 5 6", "7", "main 1 main 5 main 6"),
        ("st2[other](5).\n", "1", "5 7", "main 1 other 5"),
        ("m(1).\n", "1", "5 7", "main 1"),
    ];
    let bare = |s: &str| s.replace(['=', ','], " ").split_whitespace().filter(|w| !["S", "P", "X"].contains(w)).collect::<Vec<_>>().join(" ");
    for (i, (facts, gg, left, all)) in steps.iter().enumerate() {
        std::fs::write(dir.join("facts.rofl"), facts).unwrap();
        for (q, want) in [("gg(S)", gg), ("left(S)", left), ("all(P, S)", all), ("st2(X)", gg)] {
            for verb in [&["load", "--ask", q][..], &["ask", q]] {
                // (a question that names no book asks every book)
                let want = if q == "st2(X)" && i == 6 { "1 5" } else { *want };
                let (said, how) = run(verb);
                assert_eq!(bare(&said), want, "step {i}, {verb:?}: {how}");
            }
        }
    }
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).arg("down").output();
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same through the library: each fact given to an evaluated world or taken out of it, by delta or whole, leaves
/// the state a fresh world of the same facts holds.
#[test]
fn a_fact_of_a_view_given_or_taken_out_leaves_the_state_of_a_fresh_world() {
    use rofl::session::Session;
    let state = |s: &mut Session| {
        s.evaluate().unwrap_or_else(|e| panic!("{}", rofl::describe(&e)));
        s.eval.canonical_state().lines().filter(|l| ["st2[", "gg[", "left[", "all["].iter().any(|r| l.starts_with(r))).collect::<Vec<_>>().join("\n")
    };
    for how in 0..3 {
        let mut s = Session::fresh(1 << 40);
        s.load(OWN, None).unwrap();
        state(&mut s);
        let mut facts: Vec<&str> = Vec::new();
        for (come, f) in [(true, "st2(5)"), (true, "st2(7)"), (false, "st2(5)"), (false, "st2(7)"), (true, "st2[other](7)"), (false, "st2[other](7)")] {
            match (come, how) {
                (true, 0) => assert_eq!(s.assert(&format!("{f}.")).unwrap(), 1),
                (true, 1) => drop(s.assert_delta(&format!("{f}.")).unwrap()),
                (true, _) => drop(s.load_delta(&format!("{f}."), None).unwrap()),
                (false, 0) => s.retract(f).unwrap(),
                (false, _) => drop(s.retract_delta(f).unwrap()),
            }
            if come { facts.push(f) } else { facts.retain(|x| x != &f) }
            let mut fresh = Session::fresh(1 << 40);
            fresh.load(OWN, None).unwrap();
            let facts = facts.iter().map(|f| format!("{f}.\n")).collect::<String>();
            // (a load gives a fact to its tick, an assert to every one)
            if how == 2 { fresh.load(&facts, None).unwrap() } else { fresh.assert(&facts).unwrap() };
            assert_eq!(state(&mut s), state(&mut fresh), "{how}: {f} {}", if come { "given" } else { "taken out" });
        }
    }
}
