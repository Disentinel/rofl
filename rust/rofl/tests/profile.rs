//! THE PROFILE OF AN EVALUATION, READ BY RULES (examples/profile/chain.rofl; docs/cli.md, *The profile of an
//! evaluation*). A rule that reads a relation of the book `profile` is answered after the evaluation with what each rule and premise
//! cost (`Eval::profile_text`), and runs in the round after; a world that reads none pays nothing and holds nothing of it.
use rofl::session::Session;
use std::path::Path;

const BUDGET: i64 = 10_000_000;

fn chain() -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/profile/chain.rofl");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn rows(s: &mut Session, q: &str) -> Vec<Vec<String>> {
    s.ask(q).unwrap_or_else(|e| panic!("{q}: {e}")).rows
}

#[test]
fn a_world_that_reads_no_profile_holds_none() {
    let whole = chain();
    let src = whole.split("-- The questions over the profile").next().unwrap().to_string();
    let mut s = Session::fresh(BUDGET);
    s.load(&src, None).unwrap();
    s.evaluate().unwrap();
    assert!(rows(&mut s, "fires[profile](R, N)").is_empty());
    assert!(rows(&mut s, "rows[profile](Rel, B, N)").is_empty());
}

#[test]
fn the_profile_is_the_same_on_every_run() {
    let state = || {
        let mut s = Session::fresh(BUDGET);
        s.load(&chain(), None).unwrap();
        s.evaluate().unwrap();
        s.eval.canonical_state()
    };
    assert_eq!(state(), state());
}

#[test]
fn the_kernels_own_program_is_profiled_beside_the_worlds() {
    let mut s = Session::fresh(BUDGET);
    s.load(&chain(), None).unwrap();
    s.evaluate().unwrap();
    // safety.rofl judged the world in an evaluation of its own: each of its rules is named, with its head and
    // premises reified as premise_lit would carry them, and its firings counted with the world's
    let program = rows(&mut s, "program[profile](R, safety)");
    assert!(program.len() > 100, "{}", program.len());
    let r = program[0][0].clone();
    assert_eq!(rows(&mut s, &format!("kernel_head[profile]({r}, L)")).len(), 1);
    assert!(!rows(&mut s, &format!("kernel_premise[profile]({r}, K, L)")).is_empty());
    assert!(s.holds(&format!("fires[profile]({r}, N)")).unwrap());
    // the profile's reader asks the kernel's rules as it asks the world's
    s.load("kh(R, Rel) :- kernel_head[profile](R, L), L = $lit(Rel, _, _, _).", None).unwrap();
    s.evaluate().unwrap();
    let heads = rows(&mut s, "kh(R, agg_refused)");
    assert!(heads.len() > 5, "{heads:?}");
    // a world's own rules are not of the kernel's program
    s.load("kw(R) :- program[profile](R, safety), premise_lit(R, _, _).", None).unwrap();
    s.evaluate().unwrap();
    assert!(rows(&mut s, "kw(R)").is_empty());
}

/// `rofl explain` says which rule concludes a fact again, counts it alike in a witnessed world and a sealed one, and
/// names what the head drops.
#[test]
fn explain_names_the_rule_that_concludes_a_fact_again() {
    let src = "call(a, b). call(a, c). call(d, b). call(d, c). name(b, x). name(c, x).\nuses(F, N) :- call(F, G), name(G, N).\nboth(F, N) :- uses(F, N).\n";
    let f = std::env::temp_dir().join(format!("rofl-explain-again-{}.rofl", std::process::id()));
    for sealed in ["", "sealed(provenance).\n"] {
        std::fs::write(&f, format!("{src}{sealed}")).unwrap();
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_rofl")).args(["explain", "--json"]).arg(&f).output().unwrap();
        let d: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        let again = d["repeats"].as_array().unwrap();
        assert_eq!(again.len(), 1, "{sealed}{d}");
        assert_eq!((again[0]["concluded"].as_u64(), again[0]["new"].as_u64()), (Some(4), Some(2)), "{d}");
        assert_eq!(again[0]["dropped"], serde_json::json!(["G"]));
        assert_eq!((d["concluded"].as_u64(), d["again"].as_u64()), (Some(6), Some(2)), "{d}");
    }
    let _ = std::fs::remove_file(&f);
}
