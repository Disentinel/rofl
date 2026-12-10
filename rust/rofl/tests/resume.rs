//! H5 OF docs/staged-evaluation.md: A RESUMED EVALUATION IS A WHOLE ONE.
//!
//! Every world of `examples/` and `rules/` that evaluates alone is evaluated
//! whole, then again cut by a step wall every `b` steps and resumed each time
//! with `b` more (`Session::resume`), for several `b`. Each chain must reach
//! the whole world byte for byte, `canonical_state` and the staged facts, in
//! no fewer steps (a pages pass goes on by firing its component again). A wall the engine cannot go on from evaluates the world
//! again, which must also be equal; those are counted, so a resume that
//! quietly stopped going on fails as much as one that went on wrongly.
#![cfg(feature = "old_engine")]
mod common;
use common::{build, first_diff, state, worlds, BUDGET};
use rofl::session::Session;
use std::time::{Duration, Instant};

#[test]
fn a_resumed_evaluation_is_a_whole_one() {
    let (mut checked, mut chains, mut went_on, mut again, mut kept) = (0, 0, 0, 0, 0);
    let vol = std::env::temp_dir().join(format!("rofl-resume-{}", std::process::id()));
    std::fs::create_dir_all(&vol).unwrap();
    let mut bad = Vec::new();
    let mut slowest = (Duration::ZERO, String::new());
    for (name, files) in worlds() {
        let t = Instant::now();
        let Some(mut whole) = build(&files, BUDGET) else { continue };
        let Ok(w) = whole.evaluate() else { continue };
        if w.partial || w.steps < 10 || t.elapsed() > Duration::from_secs(2) {
            continue;
        }
        let want = state(&mut whole);
        // a world that reads the profile of its evaluation reads what the run cost, which a run cut and resumed costs otherwise
        if want.contains("[profile](") {
            continue;
        }
        checked += 1;
        for k in [2, 3, 7, 40] {
            let b = (w.steps / k).max(1);
            let mut s = build(&files, b).unwrap();
            let mut e = s.evaluate().unwrap();
            let (mut n, mut chain_again) = (0, false);
            while e.partial && n < 100 {
                // every other cut goes through a volume: kept, opened in a session of its own, and gone on from there
                if n % 2 == 1 {
                    let path = vol.join(format!("{}-{k}.vol", name.replace('/', "_")));
                    let path = path.to_str().unwrap();
                    s.keep_volume(path).unwrap();
                    s = Session::open_volume(path, b).unwrap_or_else(|e| panic!("{name}: {e}"));
                    std::fs::remove_file(path).unwrap();
                    kept += 1;
                }
                let (r, on) = s.resume(b).unwrap_or_else(|h| panic!("{name}: {}", rofl::describe(&h)));
                if on { went_on += 1 } else { again += 1; chain_again = true }
                e = r;
                n += 1;
            }
            chains += 1;
            let got = state(&mut s);
            if e.partial || got != want {
                bad.push(format!("{name} b={b}: {}", if e.partial { "still partial".into() } else { first_diff(&want, &got) }));
            } else if !chain_again && e.steps < w.steps {
                // (a pass of the pages core goes on by firing its component again over what stands: it may spend more)
                bad.push(format!("{name} b={b}: {} steps resumed, fewer than the {} whole", e.steps, w.steps));
            }
        }
        if t.elapsed() > slowest.0 {
            slowest = (t.elapsed(), name.clone());
        }
    }
    std::fs::remove_dir_all(&vol).unwrap();
    eprintln!("{checked} worlds, {chains} chains, {went_on} resumed ({kept} from a volume), {again} evaluated again; slowest {} {:?}", slowest.1, slowest.0);
    assert!(bad.is_empty(), "{} chains differ:\n{}", bad.len(), bad.join("\n"));
    assert!(went_on > again, "most walls must be gone on from: {went_on} resumed, {again} evaluated again");
}
