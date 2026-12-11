//! LEMMA STAGES, held to the whole world (`engine/stages.rs`): the JS model over the 19 files of examples/vscode/mini
//! and split, its raw tree cut (`cut[fixpointplan](ast_oxc)`, domains/cs/software/code/lang/js/oxc-roles.rofl) and not. Every fact
//! outside the cut book is the uncut world's, `why` stops at a lemma and `why --all` unfolds it, and a retraction is
//! refused.
use rofl::session::Session;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const BUDGET: i64 = 4_000_000_000;
const CUT: &str = "cut[fixpointplan](ast_oxc).";
/// Whether the world is staged by the old evaluator's lemma stages, which the asserts on the stage itself read: mesh
/// evaluates the cut world whole, and holds it to the same facts outside the cut.
const STAGED: bool = cfg!(feature = "old_engine");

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
    let (whole, mut cut) = (world(false), world(true));
    if !STAGED {
        let (a, b) = (keys(&whole), keys(&cut));
        let lost: Vec<_> = a.difference(&b).take(5).collect();
        let more: Vec<_> = b.difference(&a).take(5).collect();
        assert!(lost.is_empty() && more.is_empty(), "lost {lost:?}, more {more:?}");
        return;
    }
    assert!(cut.eval.diags.iter().any(|d| d.starts_with("stage: ")), "the world was staged: {:?}", cut.eval.diags);
    let st = &cut.eval.store;
    assert!(!(0..st.len_ids()).any(|id| st.alive(id) && st.key(&cut.eval.h, id).contains("[ast_oxc]")), "the cut book is dropped");
    let (a, b) = (keys(&whole), keys(&cut));
    // what the lower stage concluded and nothing above reads is dropped with the cut book
    let st = cut.eval.cut_stage().expect("a stage");
    let unread: BTreeSet<String> = st.heads.iter().filter(|r| !st.given.contains(r)).map(|r| format!("{}[", cut.eval.h.name(*r))).collect();
    let lost: Vec<_> = a.difference(&b).filter(|k| !unread.iter().any(|u| k.starts_with(u.as_str()))).take(5).collect();
    let more: Vec<_> = b.difference(&a).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "lost {lost:?}, more {more:?}");

    let q = "held[flow](A)";
    let row = &cut.ask(q).unwrap().rows[0][0];
    let fact = format!("held[flow]({row})");
    let short = cut.why(&fact).unwrap();
    assert!(short.contains("[lemma "), "why stops at a lemma:\n{short}");
    let texts = texts(true);
    let parts = rofl::engine::volumes::cut(&texts.iter().map(String::as_str).collect::<Vec<_>>());
    cut.eval.lower_texts = Some(std::sync::Arc::new(parts.files.into_iter().map(|(f, t)| (f, t.into_text())).collect()));
    let all = cut.why_all(&fact).unwrap();
    assert!(!all.contains("[lemma"), "why --all unfolds every lemma:\n{all}");
    assert!(all.contains("[ast_oxc]"), "down to the raw tree:\n{all}");

    // a lemma: proved from the cut book, which is gone
    let heads = cut.eval.cut_stage().expect("a stage").heads;
    let some = (0..cut.eval.store.len_ids()).find(|&id| cut.eval.store.alive(id) && cut.eval.store.rec(id).base() && heads.contains(&cut.eval.store.rec(id).rel)).expect("a lemma");
    let refused = cut.retract_set_delta(&[some]).unwrap();
    assert!(refused.is_err_and(|why| why.contains("lemmas")), "a staged world takes no retraction of a lemma");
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
    assert!(!STAGED || with.eval.diags.iter().any(|d| d.starts_with("stage: ")), "the world was staged");
    assert!(with.ask("dead_site[code](C)").unwrap().rows.len() > without.ask("dead_site[code](C)").unwrap().rows.len(), "the assumption kills a site");
    with.retract_delta(fact).unwrap();
    let (a, b) = (keys(&with), keys(&without));
    let lost: Vec<_> = b.difference(&a).take(5).collect();
    let more: Vec<_> = a.difference(&b).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "lost {lost:?}, more {more:?}");
}

/// A FILE EDITED IN A STAGED WORLD (`Session::swap_delta`, rofl serve `edit` with `was`): its old text swapped for the
/// new by delta, the lemmas of its lower stage proved again, is the world evaluated whole from the new text; and back.
#[test]
#[cfg_attr(not(feature = "old_engine"), ignore = "f_a_file_swapped_by_delta_on_mesh_keeps_rows_the_fresh_world_has_not")]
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
    assert!(!STAGED || w.eval.diags.iter().any(|d| d.starts_with("stage: ")), "the world was staged");
    assert!(!STAGED || !w.lemmas_by_file().is_empty(), "the world holds lemmas by file");
    let (before, after) = (keys(&w), keys(&fresh(&facts.replacen(&format!("{line}\n"), "", 1))));
    assert!(before != after, "taking a call out moves the world");
    let (out, _) = w.swap_delta(&was, &now).unwrap().expect("by delta");
    assert!(out > 0, "the file's facts and lemmas went");
    let got = keys(&w);
    let lost: Vec<_> = after.difference(&got).take(5).collect();
    let more: Vec<_> = got.difference(&after).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "edited: lost {lost:?}, more {more:?}");
    w.swap_delta(&now, &was).unwrap().expect("by delta");
    let got = keys(&w);
    let lost: Vec<_> = before.difference(&got).take(5).collect();
    let more: Vec<_> = got.difference(&before).take(5).collect();
    assert!(lost.is_empty() && more.is_empty(), "back: lost {lost:?}, more {more:?}");
}
