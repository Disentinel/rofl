//! A PROOF IS SOUGHT WHEN IT IS ASKED (mesh/sought.rs, docs/cli.md): a world an ask kept holds its rows and no
//! derivation, and a why over it finds the derivations backwards from the fact. Each proof is the one the derivations
//! recorded tell, which a why of a world not kept evaluates with.
use std::path::{Path, PathBuf};
use std::process::Command;

/// Each world, its question, and the facts whose proofs are told.
const WORLDS: [(&str, &str, &str, &[&str]); 8] = [
    ("recursion", "edge(a,b). edge(b,c). edge(c,d). edge(b,d). edge(d,a).\npath(X,Y) :- edge(X,Y).\npath(X,Z) :- path(X,Y), edge(Y,Z).\nfar(X,Y) :- path(X,Y), not edge(X,Y).\n", "far(X, Y)", &["far(a, d)", "far(a, a)"]),
    ("given-too", "p(a). p(c). q(a). q(b).\np(X) :- q(X).\nr(X) :- p(X), not q(X).\ns(X, Y) :- p(X), p(Y), X != Y.\n", "s(X, Y)", &["s(a, b)", "s(c, a)"]),
    ("shortest", "e(a,b,4). e(b,c,1). e(a,c,9). e(c,a,1).\nlattice d(X, min D).\no(a, 0).\nd(X, D) :- o(X, D).\nd(Y, E) :- d(X, D), e(X, Y, W), E is D + W.\nnear(X) :- d(X, D), D < 5.\n", "near(X)", &["near(b)", "near(a)"]),
    // (each step takes one away: a value since improved on gave the one that holds, and only the derivations say so)
    ("taken-away", "s(a, 3).\nlattice m(X, min D).\nm(X, D) :- s(X, D).\nm(X, E) :- m(X, D), F is D - 1, E is max(F, 0).\nz(X) :- m(X, 0).\n", "z(X)", &["z(a)"]),
    ("folded", "w(a, 1). w(a, 2). w(b, 5). e(a, x). e(b, y).\ns(X, N) :- e(X, _), N is sum(W ; W : w(X, W)).\nbig(X) :- s(X, N), N > 2.\nmany(X) :- e(X, _), N is count(W : w(X, W)), N >= 2.\nboth(X) :- big(X), many(X).\n", "both(X)", &["both(a)"]),
    // (`late(c)` may hold, for a value that is no number: nothing rests on its absence)
    ("unknown", "n(a, 1). n(b, 7). n(c, x). t(a). t(b). t(c).\nlate(X) :- n(X, V), M is V + 1, M > 5.\nsoon(X) :- t(X), not late(X).\n", "soon(X)", &["soon(a)"]),
    ("on-demand", "e(n0, n1). e(n1, n2). e(n2, n0). dom(c0).\np(X, Y, W) :- e(X, Y).\np(X, Z, W) :- e(X, Y), p(Y, Z, W).\nr(Y, W) :- p(n0, Y, W), dom(W).\n", "r(Y, W)", &["r(n2, c0)"]),
    ("text", "f(\"src/a.ts\"). f(\"b.ts\").\nin(F, D) :- f(F), D is str_pre(F, \"/\"), D != F.\nk(g(F, D)) :- in(F, D).\n", "k(X)", &["k(g(\"src/a.ts\", \"src\"))"]),
];

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("rofl-sought-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    /// The run in this directory over its world, its worlds kept under `cache`: its exit code, answer and stderr.
    fn rofl(&self, cache: &str, args: &[&str]) -> (i32, String, String) {
        let boot = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../boot.rofl");
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).arg(boot).arg("w.rofl").current_dir(&self.0).env("XDG_CACHE_HOME", self.0.join(cache)).output().unwrap();
        (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into(), String::from_utf8_lossy(&o.stderr).into())
    }

    fn kept(&self, cache: &str) -> PathBuf {
        let dir = self.0.join(cache).join("rofl/worlds");
        // (the world is written behind the answer)
        drop(std::fs::File::open(dir.join("keeping.lock")).inspect(|l| l.lock_shared().unwrap()));
        std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "mesh")).expect("a kept world")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_proof_sought_is_the_proof_recorded() {
    for (name, text, ask, facts) in WORLDS {
        let d = Dir::new(name);
        std::fs::write(d.0.join("w.rofl"), text).unwrap();
        let (code, out, err) = d.rofl("asked", &["ask", ask]);
        assert_eq!(code, 0, "{name}: {out} {err}");
        for (k, fact) in facts.iter().enumerate() {
            for all in [&["why"][..], &["why", "--all"]] {
                let args = [all, &[*fact]].concat();
                let (code, sought, err) = d.rofl("asked", &args);
                let recorded = d.rofl(&format!("recorded-{k}-{}", all.len()), &args);
                assert_eq!((code, &sought), (recorded.0, &recorded.1), "{name} {args:?}: {err}");
                assert!(code == 0 && sought.contains("<="), "{name} {args:?}: {sought} {err}");
                assert!(err.contains("raised from the kept world") && (name == "on-demand" || err.contains("in place: nothing evaluated")), "{name} {args:?}: {err}");
            }
        }
    }
}

#[test]
fn a_why_after_an_edit_is_sought_too() {
    let (_, text, ask, facts) = WORLDS[0];
    let d = Dir::new("edit");
    std::fs::write(d.0.join("w.rofl"), text).unwrap();
    d.rofl("asked", &["ask", ask]);
    d.kept("asked");
    std::fs::write(d.0.join("w.rofl"), text.replace("edge(b,d). ", "")).unwrap();
    let (code, sought, err) = d.rofl("asked", &["why", facts[0]]);
    let recorded = d.rofl("recorded", &["why", facts[0]]);
    assert_eq!((code, &sought), (0, &recorded.1), "{err}");
    assert!(err.contains("by delta") && err.contains("in place: nothing evaluated"), "{err}");
}

/// A world that says `kept(provenance)` records its derivations as it is asked, from its first question, or, kept
/// without them before it said so, from its first why, and its proofs are the ones sought.
#[test]
fn a_world_that_keeps_its_provenance_records_it() {
    let (_, text, ask, facts) = WORLDS[0];
    let d = Dir::new("kept");
    let keeps = format!("{text}kept(provenance).\n");
    let records = |cache: &str| {
        let bytes = std::fs::read(d.kept(cache)).unwrap();
        assert!(bytes.windows(8).any(|w| w == b"meshsttA") != bytes.windows(8).any(|w| w == b"meshrow4"), "{cache}: neither or both");
        bytes.windows(8).any(|w| w == b"meshsttA")
    };
    std::fs::write(d.0.join("w.rofl"), text).unwrap();
    let plain = d.rofl("asked", &["ask", ask]);
    assert!(!records("asked"));
    std::fs::write(d.0.join("w.rofl"), &keeps).unwrap();
    for (cache, verb) in [("asked", &["why", facts[0]]), ("first", &["ask", ask])] {
        assert_eq!(d.rofl(cache, &["ask", ask]).1, plain.1);
        d.rofl(cache, verb);
        assert!(records(cache), "{cache}");
    }
    for fact in facts {
        let (code, told, err) = d.rofl("first", &["why", fact]);
        assert!(code == 0 && err.contains("in place: nothing evaluated"), "{fact}: {err}");
        std::fs::write(d.0.join("w.rofl"), text).unwrap();
        d.rofl("sought", &["ask", ask]);
        assert_eq!(d.rofl("sought", &["why", fact]).1, told, "{fact}");
        std::fs::write(d.0.join("w.rofl"), &keeps).unwrap();
    }
}

/// The file `p` with a byte changed in one word of every `step`, each time in another place of the word, kept as the
/// world of a run of `args`: it answers `told`, or says that the file is damaged, and never dies on it.
fn damaged(d: &Dir, p: &Path, step: usize, args: &[&str], told: &str) {
    let whole = std::fs::read(p).unwrap();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let one = |n: usize| {
        let at = n * step * 8 + n % 8;
        let cache = format!("{at}-{}", args[0]);
        let to = d.0.join(&cache).join("rofl/worlds").join(p.file_name().unwrap());
        let mut bytes = whole.clone();
        bytes[at] ^= 0x55;
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(&to, &bytes).unwrap();
        let (code, out, err) = d.rofl(&cache, args);
        assert!(code == 0 && out == told || code == 2 && err.contains("damaged"), "byte {at} of {}: {code} {out} {err}", whole.len());
        assert!(!err.contains("panicked"), "byte {at} of {}: {err}", whole.len());
        d.kept(&cache);
        std::fs::remove_dir_all(d.0.join(&cache)).unwrap();
        err.contains("damaged")
    };
    let take = || Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).filter(|n| n * step * 8 + 8 <= whole.len());
    let said: usize = std::thread::scope(|sc| {
        let ts: Vec<_> = (0..4).map(|_| sc.spawn(|| std::iter::from_fn(&take).filter(|&n| one(n)).count())).collect();
        ts.into_iter().map(|t| t.join().unwrap()).sum()
    });
    assert!(said * 4 > whole.len() / 8 / step, "{said} of the changed files are said to be damaged");
}

#[test]
fn a_damaged_part_is_said_and_never_read() {
    let (_, text, ask, facts) = WORLDS[0];
    let d = Dir::new("damaged");
    std::fs::write(d.0.join("w.rofl"), text).unwrap();
    // a world of its rows alone, and one of its derivations: walked in place, then taken on by an edit
    d.rofl("rows", &["ask", ask]);
    let recorded = d.rofl("wits", &["why", facts[0]]).1;
    damaged(&d, &d.kept("rows"), 23, &["why", facts[0]], &recorded);
    damaged(&d, &d.kept("wits"), 41, &["why", facts[0]], &recorded);
    std::fs::write(d.0.join("w.rofl"), format!("{text}edge(x,y).\n")).unwrap();
    damaged(&d, &d.kept("wits"), 41, &["why", facts[0]], &recorded);
}
