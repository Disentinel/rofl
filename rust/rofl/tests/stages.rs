//! LEMMA STAGES, held to the whole world (`engine/stages.rs`): the JS model over the 19 files of examples/vscode/mini
//! and split, its raw tree cut (`cut[fixpointplan](ast_oxc)`, domains/cs/software/code/js/oxc-roles.rofl) and not. Every fact
//! outside the cut book is the uncut world's, `why` stops at a lemma and `why --all` unfolds it, and a retraction is
//! refused.
use rofl::session::Session;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const BUDGET: i64 = 4_000_000_000;
const CUT: &str = "cut[fixpointplan](ast_oxc).";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn texts(cut: bool) -> Vec<String> {
    // the JS model as `@js` resolves it: its library and those it reads (the roles)
    let libs = rofl::md::libs::resolve(&[rofl::md::libs::parse_ask("js").unwrap()], &[root()], rofl::md::engine_version()).unwrap();
    let mut files: Vec<PathBuf> = rofl::md::libs::files_of(&libs).unwrap();
    files.push(root().join("examples/checks/vscode-split-facts.rofl"));
    let ts: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{}: {e}", f.display()))).collect();
    assert!(ts.iter().any(|t| t.contains(CUT)), "the JS model cuts its raw tree");
    ts.into_iter().map(|t| if cut { t } else { t.replace(CUT, "") }).collect()
}

fn world(cut: bool) -> Session {
    let ts = texts(cut);
    let refs: Vec<&str> = ts.iter().map(String::as_str).collect();
    let mut s = Session::fresh(BUDGET);
    s.load_all(&refs, None).unwrap();
    s.evaluate().unwrap();
    s
}

fn keys(s: &Session) -> BTreeSet<String> {
    let st = &s.eval.store;
    (0..st.len_ids()).filter(|&id| st.alive(id)).map(|id| st.key(&s.eval.h, id)).filter(|k| !k.contains("[$kernel]") && !k.contains("[ast_oxc]") && !k.contains("[fixpointplan]") && k != "edb[main](cut)").collect()
}

#[test]
fn a_cut_world_holds_what_the_whole_world_holds_outside_the_cut() {
    let (whole, cut) = (world(false), world(true));
    let (a, b) = (keys(&whole), keys(&cut));
    let lost: Vec<_> = a.difference(&b).take(5).collect();
    let more: Vec<_> = b.difference(&a).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "lost {lost:?}, more {more:?}");
}

/// A fact no rule below the cut reads proved no lemma: a runtime assumption is taken out of a staged world by delta,
/// and the world is the one evaluated without it.
#[test]
fn a_fact_read_only_above_the_cut_is_retracted_as_fresh() {
    let fact = r#"assumed_export[assume]("platform.ts", "isWindows", false)"#;
    let world_with = |more: &str| {
        let mut ts = texts(true);
        ts.pop();
        ts.push(std::fs::read_to_string(root().join("examples/checks/assume-facts.rofl")).unwrap());
        ts.push(more.to_string());
        let refs: Vec<&str> = ts.iter().map(String::as_str).collect();
        let mut s = Session::fresh(BUDGET);
        s.load_all(&refs, None).unwrap();
        s.evaluate().unwrap();
        s
    };
    let (mut with, mut without) = (world_with(&format!("{fact}.")), world_with(""));
    assert!(with.ask("dead_site[code](C)").unwrap().rows.len() > without.ask("dead_site[code](C)").unwrap().rows.len(), "the assumption kills a site");
    with.retract_delta(fact).unwrap();
    let (a, b) = (keys(&with), keys(&without));
    let lost: Vec<_> = b.difference(&a).take(5).collect();
    let more: Vec<_> = a.difference(&b).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "lost {lost:?}, more {more:?}");
}

/// A FILE EDITED IN A STAGED WORLD (`Session::swap_delta`, rofl serve `edit` with `was`): its old text swapped for the
/// new, the lemmas of its lower stage proved again, is the world evaluated whole from the new text; and back. The JS
/// model holds lattices that keep the history of their changes, so a session, whose derivations are read as they are,
/// evaluates it whole and says so; `rofl ask` takes the same edit by delta (tests/kept.rs).
#[test]
fn a_file_swapped_in_a_staged_world_is_the_world_evaluated_with_it() {
    let ts = texts(true);
    let facts = ts.last().unwrap().clone();
    let parts = rofl::engine::volumes::cut(&[facts.as_str()]);
    let (_, file) = parts.files.into_iter().max_by_key(|(_, t)| t.text().len()).expect("a file");
    let was = file.into_text();
    let line = was.lines().find(|l| l.starts_with("node[ast_oxc](") && l.contains("call_expression")).expect("a call").to_string();
    let now = was.replacen(&format!("{line}\n"), "", 1);
    let fresh = |text: &str| {
        let mut ts = texts(true);
        *ts.last_mut().unwrap() = text.to_string();
        let refs: Vec<&str> = ts.iter().map(String::as_str).collect();
        let mut s = Session::fresh(BUDGET);
        s.load_all(&refs, None).unwrap();
        s.evaluate().unwrap();
        s
    };
    let mut w = world(true);
    let (before, after) = (keys(&w), keys(&fresh(&facts.replacen(&format!("{line}\n"), "", 1))));
    assert!(before != after, "taking a call out moves the world");
    let swap = |w: &mut Session, was: &str, now: &str| match w.swap_delta(was, now).unwrap() {
        Ok((out, _)) => assert!(out > 0, "the file's facts and lemmas went"),
        Err(why) => {
            assert!(why.contains("history"), "{why}");
            w.evaluate().unwrap();
        }
    };
    swap(&mut w, &was, &now);
    let got = keys(&w);
    let lost: Vec<_> = after.difference(&got).take(5).collect();
    let more: Vec<_> = got.difference(&after).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "edited: lost {lost:?}, more {more:?}");
    swap(&mut w, &now, &was);
    let got = keys(&w);
    let lost: Vec<_> = before.difference(&got).take(5).collect();
    let more: Vec<_> = got.difference(&before).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "back: lost {lost:?}, more {more:?}");
}
