//! A WORLD KEPT ON DISK (docs/cli.md): `rofl ... --kept F` evaluates the world once and keeps it at F; a later run,
//! a new process, answers from F without evaluating, and refuses F, naming what moved, once anything it was kept
//! from has moved (the owner, 2026-10-21: stale is refused, never loaded and never silently evaluated again).
//!
//! Each case is a function that is Ok when the binary does what docs/cli.md says, and names itself where it fails.
//! The faults planted in the kept path (`brk!("kept_...")`, `volume_unknowns_dropped`) are switched on one at a
//! time by scripts/agg_breaks.ts, which requires the cases it names to fail: a check that cannot fail is not one.
//!
//!   cargo test --test kept                                    the cases
//!   npm run test:agg:breaks -- kept_stale_files ...           each planted fault seen to turn its cases red
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_rofl");

const RULES: &str = r#"
edb(calls).
edb(down).
calls(a, b).
calls(b, c).
calls(c, zebra).
down(c).
reaches(A, B) :- calls(A, B).
reaches(A, C) :- reaches(A, B), calls(B, C).
live(X) :- reaches(_, X), not down(X).
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

/// A directory of its own, with boot.rofl and facts/phrases.rofl copied in: a tree, so a `.rofl.md` in it reads
/// its vocabulary from there.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("rofl-kept-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("facts")).unwrap();
        std::fs::copy(root().join("boot.rofl"), d.join("boot.rofl")).unwrap();
        std::fs::copy(root().join("facts/phrases.rofl"), d.join("facts/phrases.rofl")).unwrap();
        std::fs::write(d.join("rules.rofl"), RULES).unwrap();
        Dir(d)
    }
    fn p(&self, f: &str) -> String {
        self.0.join(f).to_string_lossy().into_owned()
    }
    fn write(&self, f: &str, text: &str) {
        std::fs::write(self.0.join(f), text).unwrap();
    }
    fn append(&self, f: &str, text: &str) {
        let old = std::fs::read_to_string(self.0.join(f)).unwrap();
        self.write(f, &format!("{old}{text}"));
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Ran {
    out: String,
    err: String,
    code: i32,
}

/// The binary `bin` in `dir` with `args`, the fault `brk` switched on.
fn rofl_with(bin: &str, dir: &Dir, brk: Option<&str>, args: &[&str]) -> Ran {
    rofl_in(bin, dir, &dir.0.join("cache"), brk, args)
}

/// The binary `bin` in `dir` with `args`, its cache under `cache`.
fn rofl_in(bin: &str, dir: &Dir, cache: &Path, brk: Option<&str>, args: &[&str]) -> Ran {
    rofl_env(bin, dir, cache, &[], brk, args)
}

fn rofl_env(bin: &str, dir: &Dir, cache: &Path, env: &[(&str, String)], brk: Option<&str>, args: &[&str]) -> Ran {
    let mut c = Command::new(bin);
    c.args(args).current_dir(&dir.0).env("XDG_CACHE_HOME", cache).env_remove("ROFL_BREAK").env_remove("ROFL_CACHE_GB").envs(env.iter().map(|(k, v)| (*k, v)));
    if let Some(b) = brk { c.env("ROFL_BREAK", b); }
    // the memory is the machine's: a neighbour's run that fills it stops this one, which keeps nothing and is run
    // again; thirty times in all the runs of this process, so that a world short of memory by itself ends
    static AGAIN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(30);
    let mut o = c.output().unwrap();
    while String::from_utf8_lossy(&o.stderr).contains("reached the memory this process may use") {
        if AGAIN.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |n| n.checked_sub(1)).is_err() { break }
        std::thread::sleep(std::time::Duration::from_secs(2));
        o = c.output().unwrap();
    }
    Ran { out: String::from_utf8_lossy(&o.stdout).into(), err: String::from_utf8_lossy(&o.stderr).into(), code: o.status.code().unwrap_or(-1) }
}

fn rofl(dir: &Dir, brk: Option<&str>, args: &[&str]) -> Ran {
    rofl_with(BIN, dir, brk, args)
}

/// The run computed from the files: a cache of its own, empty.
fn fresh(dir: &Dir, brk: Option<&str>, args: &[&str]) -> Ran {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    rofl_in(BIN, dir, &dir.0.join(format!("fresh-{n}")), brk, args)
}

/// The kept worlds the question verbs keep by themselves under `cache`, each by its file's identity.
fn implicit(cache: &Path) -> Vec<(PathBuf, u64)> {
    use std::os::unix::fs::MetadataExt;
    let Ok(rd) = std::fs::read_dir(cache.join("rofl/worlds")) else { return Vec::new() };
    let mut v: Vec<(PathBuf, u64)> = rd.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "vol")).map(|e| (e.path(), e.metadata().unwrap().ino())).collect();
    v.sort();
    v
}

fn ensure(ok: bool, what: impl FnOnce() -> String) -> Result<(), String> {
    if ok { Ok(()) } else { Err(what()) }
}

/// The run was answered from the kept world: exit 0 and `want` among the rows.
fn answered(r: &Ran, want: &str, what: &str) -> Result<(), String> {
    ensure(r.code == 0 && r.out.contains(want), || format!("{what}: wanted an answer holding {want:?}, got exit {} out {:?} err {:?}", r.code, r.out, r.err))
}

/// The run refused the kept world as stale, naming `moved`, and printed no answer.
fn stale(r: &Ran, moved: &str, what: &str) -> Result<(), String> {
    ensure(r.code == 2 && r.err.contains("is stale") && r.err.contains(moved) && r.err.contains("--anew") && r.out.is_empty(),
        || format!("{what}: wanted a refusal naming {moved:?}, got exit {} out {:?} err {:?}", r.code, r.out, r.err))
}

/// Keeps the world of boot.rofl and `files` at `w.vol`, answering `reaches(a, X)`.
fn keep(d: &Dir, brk: Option<&str>, files: &[&str]) -> Result<(), String> {
    let mut args = vec!["ask", "reaches(a, X)", "--kept", "w.vol", "boot.rofl"];
    args.extend_from_slice(files);
    let r = rofl(d, brk, &args);
    ensure(r.code == 0 && r.err.contains("kept w.vol"), || format!("keeping: exit {} err {:?}", r.code, r.err))
}

fn ask_kept(d: &Dir, brk: Option<&str>, files: &[&str]) -> Ran {
    let mut args = vec!["ask", "reaches(a, X)", "--kept", "w.vol", "boot.rofl"];
    args.extend_from_slice(files);
    rofl(d, brk, &args)
}

/// From a new process every verb answers from the kept world as from the files, refusals and exit codes included,
/// with the files named and without them.
fn answers_as_fresh(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("same");
    let qs: [&[&str]; 9] = [
        &["ask", "reaches(a, X)"], &["ask", "live(X)"], &["why", "reaches(a, zebra)"], &["why", "--all", "live(b)"],
        &["why", "reaches(zebra, a)"], &["whynot", "live(c)"], &["excise", "calls(b, c)"], &["excise", "reaches(a, b)"],
        &["ask", "reaches(a"],
    ];
    keep(&d, brk, &["rules.rofl"])?;
    for q in qs {
        let fresh = fresh(&d, brk, &[q, &["boot.rofl", "rules.rofl"]].concat());
        for named in [true, false] {
            let mut args = [q, &["--kept", "w.vol"]].concat();
            if named { args.extend(["boot.rofl", "rules.rofl"]); }
            let kept = rofl(&d, brk, &args);
            ensure(kept.out == fresh.out && kept.code == fresh.code, || format!("{q:?} (files named: {named}): fresh {} {:?}, kept {} {:?} {:?}", fresh.code, fresh.out, kept.code, kept.out, kept.err))?;
        }
    }
    Ok(())
}

fn a_rule_file_edited(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("rule");
    keep(&d, brk, &["rules.rofl"])?;
    d.append("rules.rofl", "calls(zebra, yak).\n");
    stale(&ask_kept(&d, brk, &["rules.rofl"]), "rules.rofl changed since it was kept", "an edited rule file")?;
    stale(&rofl(&d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol"]), "rules.rofl changed since it was kept", "an edited rule file, no files named")
}

fn boot_edited(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("boot");
    keep(&d, brk, &["rules.rofl"])?;
    d.append("boot.rofl", "\n-- a line more\n");
    stale(&ask_kept(&d, brk, &["rules.rofl"]), "boot.rofl changed since it was kept", "an edited boot.rofl")
}

const MD: &str = "---\nreads: lib.rofl\n---\n# A world in Markdown\n\n```datalog\nedge_twice(X) :- edge(X, _).\n```\n";

/// A `.rofl.md`, the file its `reads:` names, and the vocabulary of its tree, each edited.
fn markdown_and_what_it_reads(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("md");
    d.write("lib.rofl", "edb(edge).\nedge(p, q).\n");
    d.write("w.rofl.md", MD);
    let ask = |brk| rofl(&d, brk, &["ask", "edge_twice(X)", "--kept", "w.vol", "w.rofl.md"]);
    let r = ask(brk);
    ensure(r.code == 0 && r.out.contains("X = p") && r.err.contains("kept w.vol"), || format!("keeping a .rofl.md: {} {:?} {:?}", r.code, r.out, r.err))?;
    answered(&ask(brk), "X = p", "a .rofl.md kept")?;
    let unchanged = d.0.join("lib.rofl");
    d.append("lib.rofl", "edge(r, s).\n");
    stale(&ask(brk), "lib.rofl changed since it was kept", "the file a .rofl.md reads")?;
    std::fs::write(&unchanged, "edb(edge).\nedge(p, q).\n").unwrap();
    answered(&ask(brk), "X = p", "the file read put back")?;
    d.append("w.rofl.md", "\nMore prose.\n");
    stale(&ask(brk), "w.rofl.md changed since it was kept", "the .rofl.md itself")?;
    d.write("w.rofl.md", MD);
    answered(&ask(brk), "X = p", "the .rofl.md put back")?;
    d.append("facts/phrases.rofl", "\n-- a word more\n");
    stale(&ask(brk), "facts/phrases.rofl changed since it was kept", "the vocabulary of the tree")
}

/// What a scanner named as read, edited; the kept world answers without running the scanner.
fn a_scan_read_edited(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("scan");
    d.write("input", "one");
    d.write("scan.sh", &format!("echo run >> {}\necho '-- reads: input'\necho \"seen($(cat input)).\"\n", d.p("runs")));
    d.write("scan.rofl", "edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nscanner(t, \"sh scan.sh\").\nscan_request(t, \"x\").\n");
    let ask = |brk| rofl(&d, brk, &["ask", "seen(X)", "--kept", "w.vol", "boot.rofl", "scan.rofl"]);
    let runs = || std::fs::read_to_string(d.0.join("runs")).unwrap_or_default().lines().count();
    let r = ask(brk);
    ensure(r.code == 0 && r.out.contains("X = one"), || format!("keeping a scanned world: {} {:?} {:?}", r.code, r.out, r.err))?;
    answered(&ask(brk), "X = one", "a scanned world kept")?;
    ensure(runs() == 1, || format!("the scanner ran {} times, once to keep the world and never to answer from it", runs()))?;
    d.write("input", "two");
    stale(&ask(brk), "input changed since it was kept", "what a scanner read")
}

/// A scanner that names nothing it read leaves a world that could not be told stale: it is not kept.
fn a_blind_scan_is_not_kept(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("blind");
    d.write("scan.rofl", "edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nscanner(t, \"echo\").\nscan_request(t, \"seen(a).\").\n");
    let r = rofl(&d, brk, &["ask", "seen(X)", "--kept", "w.vol", "boot.rofl", "scan.rofl"]);
    ensure(r.code == 2 && r.err.contains("named nothing it read") && !d.0.join("w.vol").exists(), || format!("a blind scan: {} {:?}", r.code, r.err))
}

/// A scanner that cannot be started, or exits non-zero, leaves the world without the facts it would have brought: a
/// question over it is answered partial (exit 5) with the failure said, never whole with exit 0, and the world is not
/// kept for want of what the scan would have read, which is said as the failure it is.
fn a_failed_scan_answers_partial(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("failed");
    d.write("fail.sh", "echo 'it broke' >&2\nexit 3\n");
    for (scanner, said) in [("rofl-no-such-scanner", "rofl-no-such-scanner: "), ("sh fail.sh", "exited 3: it broke")] {
        d.write("scan.rofl", &format!("edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nedb(seen).\nseen(z).\nscanner(t, \"{scanner}\").\nscan_request(t, \"x\").\n"));
        let r = rofl(&d, brk, &["ask", "seen(X)", "boot.rofl", "scan.rofl"]);
        ensure(r.code == 5 && r.out.contains("X = z") && r.out.contains("[partial: a scan failed") && r.err.contains(said) && r.err.contains("failed") && !r.err.contains("named nothing it read"),
            || format!("{scanner}: {} {:?} {:?}", r.code, r.out, r.err))?;
        let j = rofl(&d, brk, &["ask", "seen(X)", "--json", "boot.rofl", "scan.rofl"]);
        ensure(j.code == 5 && j.out.contains("\"partial\":true"), || format!("{scanner} --json: {} {:?}", j.code, j.out))?;
    }
    Ok(())
}

fn walls_changed(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("walls");
    d.write("other.rofl", "edb(x).\nx(1).\n");
    keep(&d, brk, &["rules.rofl"])?;
    stale(&rofl(&d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol", "--budget", "5000", "boot.rofl", "rules.rofl"]), "--budget 5000", "another budget")?;
    stale(&rofl(&d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol", "--space", "100000", "boot.rofl", "rules.rofl"]), "--space 100000", "a space wall")?;
    stale(&rofl(&d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol", "--strata", "boot.rofl", "rules.rofl"]), "--strata", "the stock evaluator")?;
    stale(&ask_kept(&d, brk, &["rules.rofl", "other.rofl"]), "other.rofl", "another set of files")?;
    // a question's own bounds are not the world's
    answered(&rofl(&d, brk, &["whynot", "live(c)", "--depth", "3", "--kept", "w.vol", "boot.rofl", "rules.rofl"]), "whynot live[main](c)", "a whynot's bounds")
}

/// The same binary by everything but its bytes, as another build is.
fn another_binary(d: &Dir) -> String {
    let p = d.p("rofl-other");
    let mut b = std::fs::read(BIN).unwrap();
    b.extend_from_slice(b"\0another build\0");
    std::fs::write(&p, b).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    p
}

fn the_engine_changed(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("engine");
    let other = another_binary(&d);
    let r = rofl_with(&other, &d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol", "boot.rofl", "rules.rofl"]);
    ensure(r.code == 0 && r.err.contains("kept w.vol"), || format!("keeping with another binary: {} {:?}", r.code, r.err))?;
    answered(&rofl_with(&other, &d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol"]), "X = b", "the binary that kept it")?;
    stale(&ask_kept(&d, brk, &["rules.rofl"]), "the engine changed since it was kept", "another binary")
}

/// A kept file cut short, or with one byte of a name changed, is refused with a sentence: never a crash and never
/// an answer.
fn a_damaged_file(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("damaged");
    keep(&d, brk, &["rules.rofl"])?;
    // found whole once it has settled, it is noted so and not read whole again while it is as it was
    std::thread::sleep(std::time::Duration::from_millis(1100));
    answered(&ask_kept(&d, brk, &["rules.rofl"]), "X = b", "settled and found whole")?;
    let w = d.0.join("w.vol");
    let whole = std::fs::read(&w).unwrap();
    let damaged = |r: &Ran, what: &str| ensure(r.code == 2 && r.err.contains("w.vol") && r.out.is_empty(), || format!("{what}: exit {} out {:?} err {:?}", r.code, r.out, r.err));
    std::fs::write(&w, &whole[..whole.len() / 2]).unwrap();
    damaged(&ask_kept(&d, brk, &["rules.rofl"]), "cut in half")?;
    std::fs::write(&w, &whole[..whole.len() - 3]).unwrap();
    damaged(&ask_kept(&d, brk, &["rules.rofl"]), "three bytes short")?;
    let at = whole.windows(5).rposition(|x| x == b"zebra").expect("the name zebra in the volume");
    let mut flipped = whole.clone();
    flipped[at] = b'y';
    std::fs::write(&w, &flipped).unwrap();
    damaged(&ask_kept(&d, brk, &["rules.rofl"]), "a name changed")?;
    std::fs::write(&w, b"not a volume at all").unwrap();
    damaged(&ask_kept(&d, brk, &["rules.rofl"]), "not a volume")
}

/// A run whose files are far from every kept world's is evaluated whole, not taken by delta from the nearest.
fn a_far_world_is_no_base(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("far");
    for i in 0..10 {
        d.write(&format!("f{i}.rofl"), &format!("edb(calls).\ncalls(zebra, n{i}).\n"));
    }
    answered(&rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl", "f0.rofl"]), "X = b", "kept")?;
    let far: Vec<String> = (1..10).map(|i| format!("f{i}.rofl")).collect();
    let args: Vec<&str> = ["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"].into_iter().chain(far.iter().map(String::as_str)).collect();
    let (got, want) = (rofl(&d, brk, &args), fresh(&d, brk, &args));
    ensure(got.out == want.out && got.code == want.code && !got.err.contains("by delta"), || format!("ten files away: {} {:?}", got.code, got.err))
}

/// A run that trades the file holding most of a kept world's facts for another is evaluated whole, not by delta.
fn a_traded_facts_file_is_no_base(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("traded");
    for k in ["a", "b"] {
        d.write(&format!("{k}.rofl"), &("edb(calls).\n".to_string() + &(0..200).map(|i| format!("calls(n{k}{i}, n{k}{}).\n", i + 1)).collect::<String>()));
    }
    rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl", "a.rofl"]);
    let args = ["ask", "reaches(a, X)", "boot.rofl", "rules.rofl", "b.rofl"];
    let (got, want) = (rofl(&d, brk, &args), fresh(&d, brk, &args));
    ensure(got.out == want.out && got.code == want.code && !got.err.contains("by delta"), || format!("traded: {} {:?}", got.code, got.err))
}

/// A nearest moved by an edit both ways is followed by the delta: a mark gone puts rows in for what stood under it, a
/// mark come takes rows out, and each time what read the rows equals the evaluation anew.
fn a_nearest_moved_goes_by_delta(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("nearest");
    d.write("near.rofl", "edb(parent). edb(mark). edb(leaf).\nnearest near(A, D) of parent(A, D) where mark(A).\nowner(D, A) :- leaf(D), near(A, D).\n");
    let tree = "parent(r, x). parent(x, y). parent(y, z). parent(r, w).\nleaf(z). leaf(y). leaf(w).\n";
    let args = ["ask", "owner(D, A)", "boot.rofl", "near.rofl", "t.rofl"];
    d.write("t.rofl", &format!("{tree}mark(r). mark(x).\n"));
    answered(&rofl(&d, brk, &args), "D = z, A = x", "kept")?;
    for (marks, want) in [("mark(r).", "D = z, A = r"), ("mark(r). mark(y).", "D = z, A = y"), ("mark(r). mark(x). mark(y).", "D = y, A = x")] {
        d.write("t.rofl", &format!("{tree}{marks}\n"));
        let (got, fresh) = (rofl(&d, brk, &args), fresh(&d, brk, &args));
        ensure(got.out == fresh.out && got.out.contains(want) && got.err.contains("by delta"), || format!("{marks}: wanted {:?} by delta, got {:?} {:?}", fresh.out, got.out, got.err))?;
    }
    Ok(())
}

/// A world cut below a book (`cut[fixpointplan]`) takes by delta a file of facts only the rules above the cut read,
/// put in and taken out again, though the records the cut dropped are most of its records.
fn a_cut_world_takes_a_file_read_above_the_cut(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("cut_overlay");
    let raw: String = (0..40).map(|i| format!("node[raw](n{i}, {}).\n", if i % 2 == 0 { "call" } else { "fn" })).collect();
    d.write("cut.rofl", &format!("cut[fixpointplan](raw).\nedb(node). edb(off).\nimports(main, assume).\ncall(N) :- node[raw](N, call).\nlive(N) :- call(N), not off[assume](N).\n{raw}"));
    let args = ["ask", "live(N)", "boot.rofl", "cut.rofl", "ov.rofl"];
    d.write("ov.rofl", "");
    answered(&rofl(&d, brk, &args), "N = n2", "kept")?;
    for ov in ["off[assume](n2). off[assume](n4).\n", ""] {
        d.write("ov.rofl", ov);
        let (got, fresh) = (rofl(&d, brk, &args), fresh(&d, brk, &args));
        ensure(fresh.code == 0 && got.out == fresh.out && got.err.contains("took 1 file by delta"), || format!("{ov:?}: wanted {:?} by delta, got {:?} {:?}", fresh.out, got.out, got.err))?;
    }
    Ok(())
}

/// A nearest row gone and back within a retraction (its tree's edges are concluded, and derived again where a fact
/// below them lost one of two firings) leaves the nearest as it stood: the edit goes by delta.
fn a_nearest_row_gone_and_back_goes_by_delta(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("nearest-back");
    d.write("near.rofl", "edb(e). edb(root). edb(alt). edb(mark). edb(leaf).\nlive(X) :- root(X).\nlive(X) :- alt(X).\nlive(X) :- live(Y), e(Y, X).\nparent(A, D) :- e(A, D), live(A).\nnearest near(A, D) of parent(A, D) where mark(A).\nowner(D, A) :- leaf(D), near(A, D).\n");
    let tree = "root(r). e(r, x). e(x, y). e(y, z). mark(r). mark(x). leaf(z). leaf(y).\n";
    let args = ["ask", "owner(D, A)", "boot.rofl", "near.rofl", "t.rofl"];
    d.write("t.rofl", &format!("{tree}alt(x).\n"));
    answered(&rofl(&d, brk, &args), "D = z, A = x", "kept")?;
    d.write("t.rofl", tree);
    let (got, fresh) = (rofl(&d, brk, &args), fresh(&d, brk, &args));
    ensure(got.out == fresh.out && got.err.contains("by delta"), || format!("a nearest row gone and back: wanted {:?} by delta, got {:?} {:?}", fresh.out, got.out, got.err))
}

/// AN EDIT WRITES THE TEXTS OF ITS FILES ALONE: a world by levels kept with its files' texts, a whynot thawing a file
/// below the cut, then one file edited again and again: each edit writes a segment of about that file's text, the
/// segments stay at most twice the texts, and the whynot from the kept units after each edit is the world's with
/// nothing cut over the edited files. A segment or a source changed outside rofl, the length kept, is found.
fn an_edit_writes_its_files_texts_alone(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("texts");
    let model = "own[fixpointplan](node, 0). own[fixpointplan](child, 0). own[fixpointplan](child, 1). own[fixpointplan](name, 0). own[fixpointplan](pad, 0).\n\
        edb(node). edb(child). edb(name). edb(pad).\n\
        kind(N, K) :- node[raw](N, K).\nedge(P, C) :- child[raw](P, C).\nnamed(N, S) :- name[raw](N, S).\n\
        has_child(P) :- edge(P, _).\nleaf(N) :- kind(N, _), not has_child(N).\n\
        same(A, B) :- named(A, S), named(B, S).\ntwin(A) :- same(A, B), leaf(B).\nlonely(N) :- leaf(N), not twin(N).\n";
    let n = |i: usize| format!("n{i:016x}");
    let file = |i: usize, name: &str| {
        let f = n(i);
        let mut t = format!("node[raw](\"{f}_1\", fn).\nnode[raw](\"{f}_2\", call).\nchild[raw](\"{f}_1\", \"{f}_2\").\nname[raw](\"{f}_2\", \"{name}\").\n");
        t += &(0..200).map(|j| format!("pad[raw](\"{f}_p{j}\", {j}).\n")).collect::<String>();
        // (names enough that the dictionary is larger than what an edit names)
        t += &(0..200).map(|j| format!("node[raw](\"{f}_q{j}\", k{j}).\n")).collect::<String>();
        t
    };
    let names = ["go", "stop", "go", "run"];
    let corpus = |three: &str| (0..12).map(|i| file(i, if i == 3 { three } else { names[i % 4] })).collect::<String>();
    d.write("cut.rofl", &format!("cut[fixpointplan](raw).\n{model}"));
    d.write("whole.rofl", model);
    let levels = [("ROFL_VOLUMES", "1".to_string()), ("ROFL_FAN", "3".to_string()), ("ROFL_LEAF", "2".to_string())];
    let whole = [("ROFL_VOLUMES", "0".to_string())];
    // (the name the file held when kept: where it holds no more, the walk goes below the cut into the edited file,
    // thawed from its text, and a text kept as it was would hold it)
    let q = format!("named(\"{}_2\", \"stop\")", n(3));
    let mut below = 0;
    let ask = |world: &str, cache: &str, env: &[(&str, String)]| rofl_env(BIN, &d, &d.0.join(cache), env, brk, &["whynot", "--all", &q, "boot.rofl", world, "f.rofl"]);
    let kept_as = |mark: &str| -> Vec<(String, u64)> {
        let dir = d.0.join("levels/rofl/worlds");
        let mut v: Vec<(String, u64)> = std::fs::read_dir(&dir).map(|r| r.flatten().filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let (_, n) = name.rsplit_once(mark)?;
            n.parse::<u64>().ok().map(|_| (name.clone(), e.metadata().unwrap().len()))
        }).collect()).unwrap_or_default();
        v.sort();
        v
    };
    let segments = || kept_as(".t");
    let units = || kept_as(".u");
    let dict = || -> Vec<(String, u64)> {
        let dir = d.0.join("levels/rofl/worlds");
        let mut v: Vec<(String, u64)> = std::fs::read_dir(&dir).map(|r| r.flatten().filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            (name.ends_with(".names") || name.ends_with(".names+")).then(|| (name.clone(), e.metadata().unwrap().len()))
        }).collect()).unwrap_or_default();
        v.sort();
        v
    };
    d.write("f.rofl", &corpus("stop"));
    let first = ask("cut.rofl", "levels", &levels);
    ensure(first.code == 0 && first.err.contains("settled by levels"), || format!("not kept by levels: {} {:?}", first.code, first.err))?;
    let all: u64 = segments().iter().map(|s| s.1).sum();
    let one = file(3, "stop").len() as u64;
    // the writer notes what it wrote whole, so the first question sums none of it again
    let notes = std::fs::read_dir(d.0.join("levels/rofl/seen")).map(|r| r.flatten().filter(|e| e.path().is_file()).count()).unwrap_or(0);
    ensure(notes >= 4, || format!("the kept files written are not noted whole: {notes} notes"))?;
    ensure(all > 10 * one, || format!("the texts kept: {:?}, a file's {one}; {:?} {:?}", segments(), first.err, std::fs::read_dir(d.0.join("levels/rofl/worlds")).map(|r| r.flatten().map(|e| e.file_name()).collect::<Vec<_>>())))?;
    let units_whole: u64 = units().iter().map(|s| s.1).sum();
    let (base, mut seen_names) = (dict(), vec!["go", "stop", "run"]);
    ensure(base.len() == 1, || format!("the dictionary kept: {base:?}"))?;
    let mut most = 0;
    for (step, three) in ["walk", "stop", "zebra", "go", "walk", "stop", "yak", "go"].iter().enumerate() {
        d.write("f.rofl", &corpus(three));
        let before: Vec<String> = segments().into_iter().map(|s| s.0).collect();
        let (dict_before, was_named) = (dict(), seen_names.contains(three));
        let edit = ask("cut.rofl", "levels", &levels);
        ensure(edit.err.contains("units settled again"), || format!("edit {step} not taken by delta: {:?}", edit.err))?;
        let new: Vec<(String, u64)> = segments().into_iter().filter(|s| !before.contains(&s.0)).collect();
        let total: u64 = segments().iter().map(|s| s.1).sum();
        ensure(new.len() == 1 && new[0].1 < all / 2 && total <= 2 * all + 2 * one && segments().len() <= 2, || format!("edit {step} wrote {new:?}; kept {:?}, the texts whole {all}", segments()))?;
        // the units: what an edit replaced and nothing kept cites goes, and the segments only it held with it
        let us = units();
        most = most.max(us.last().map_or(0, |u| u.1));
        let held: u64 = us.iter().map(|s| s.1).sum();
        ensure(held <= units_whole + 2 * most && us.len() <= 3, || format!("edit {step}: the units kept {us:?}, whole {units_whole}"))?;
        // the dictionary: the base as it lay, and a name the edit named appended beside it
        let now = dict();
        ensure(now[0] == base[0] && (was_named || now.len() == 2 && now[1].1 > dict_before.get(1).map_or(0, |x| x.1)) && (!was_named || now == dict_before),
            || format!("edit {step} ({three}): the dictionary {dict_before:?} -> {now:?}"))?;
        seen_names.push(three);
        let truth = ask("whole.rofl", "truth", &whole);
        let kept = ask("cut.rofl", "levels", &levels);
        ensure(truth.code == 0, || format!("edit {step}: {}", truth.err))?;
        below += truth.out.contains("[raw]") as usize;
        ensure(kept.out == truth.out && kept.err.contains("answered from the kept units"), || format!("edit {step}, from the kept units:\n{}\nthe world with nothing cut:\n{}\n{}", kept.out, truth.out, kept.err))?;
    }
    ensure(below >= 3, || format!("the question went below the cut after {below} of 5 edits"))?;
    // a segment changed in place outside rofl, its length kept, is summed again and refused: the files are read
    let dir = d.0.join("levels/rofl/worlds");
    for (name, _) in segments() {
        let p = dir.join(&name);
        let mut b = std::fs::read(&p).unwrap();
        let at = b.len() / 2;
        b[at] ^= 1;
        std::fs::write(&p, &b).unwrap();
    }
    let truth = ask("whole.rofl", "truth", &whole);
    let kept = ask("cut.rofl", "levels", &levels);
    ensure(kept.out == truth.out, || format!("a damaged segment:\n{}\nthe world with nothing cut:\n{}\n{}", kept.out, truth.out, kept.err))?;
    // a source changed outside rofl, its length kept, is found by the first question
    d.write("f.rofl", &corpus("goes"));
    let truth = ask("whole.rofl", "truth", &whole);
    let kept = ask("cut.rofl", "levels", &levels);
    ensure(kept.out == truth.out && !kept.err.contains("answered from the kept units"), || format!("a source edited outside:\n{}\nthe world with nothing cut:\n{}\n{}", kept.out, truth.out, kept.err))
}

/// AN EDIT WRITES ITS UNITS AS WHAT MOVED: a group that concluded what it had, one firing more or less, is a patch over
/// the body it stood on; a stretch replaced goes with the segment only it held; a name the edit named is appended
/// beside the dictionary. Edit after edit, every proof from the kept units is the world whole's.
fn an_edit_writes_its_units_as_what_moved(brk: Option<&str>) -> Result<(), String> {
    // file i and file 11-i share their kinds, so most of what files meet over meets in the top units; file 3, edited,
    // holds a name and a few kinds: a name no other file has moves its leaf alone, every unit above concludes what
    // it had, and the top ones hold firings of file 3's facts, now at other ids
    let d = Dir::new("patch");
    let model = "own[fixpointplan](node, 0). own[fixpointplan](name, 0).\nedb(node). edb(name).\n\
        named(N, S) :- name[raw](N, S).\nkind(N, K) :- node[raw](N, K).\n\
        paired(S) :- named(A, S), named(B, S), A != B.\nsorts(K) :- kind(A, K), kind(B, K), A != B.\n\
        out(X) :- paired(X).\nout(X) :- sorts(X).\nout(z3) :- kind(N, z3).\n";
    let file = |i: usize, name: &str| {
        let f = format!("n{i:016x}");
        let mut t = format!("name[raw](\"{f}_1\", \"{name}\").\n");
        t += &(0..if i == 3 { 4 } else { 200 }).map(|j| format!("node[raw](\"{f}_q{j}\", m{}_k{j}).\n", i.min(11 - i))).collect::<String>();
        if i == 3 {
            t += &format!("node[raw](\"{f}_z\", z3).\n");
        }
        t
    };
    let corpus = |three: &str| (0..12).map(|i| file(i, if i == 3 { three } else if i % 2 == 0 { "go" } else { "stop" })).collect::<String>();
    d.write("cut.rofl", &format!("cut[fixpointplan](raw).\n{model}"));
    d.write("whole.rofl", model);
    let levels = [("ROFL_VOLUMES", "1".to_string()), ("ROFL_FAN", "3".to_string()), ("ROFL_LEAF", "1".to_string())];
    let whole = [("ROFL_VOLUMES", "0".to_string())];
    let run = |q: &[&str], world: &str, cache: &str, env: &[(&str, String)]| rofl_env(BIN, &d, &d.0.join(cache), env, brk, &[q, &["boot.rofl", world, "f.rofl"]].concat());
    let ask = |world: &str, cache: &str, env: &[(&str, String)]| run(&["ask", "out(X)"], world, cache, env);
    let kept_as = |end: &dyn Fn(&str) -> bool| -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = std::fs::read_dir(d.0.join("levels/rofl/worlds")).map(|r| r.flatten().filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            end(&name).then(|| (name, e.metadata().unwrap().len()))
        }).collect()).unwrap_or_default();
        v.sort();
        v
    };
    let units = || kept_as(&|n| n.rsplit_once(".u").is_some_and(|(_, k)| k.parse::<u32>().is_ok()));
    let dict = || kept_as(&|n| n.ends_with(".names") || n.ends_with(".names+"));
    d.write("f.rofl", &corpus("ant"));
    let first = ask("cut.rofl", "levels", &levels);
    ensure(first.code == 0 && first.err.contains("settled by levels"), || format!("not kept by levels: {} {:?}", first.code, first.err))?;
    let (whole_units, base) = (units().iter().map(|u| u.1).sum::<u64>(), dict());
    ensure(base.len() == 1, || format!("the dictionary kept: {base:?}"))?;
    let (mut named, mut was) = (vec!["ant", "go", "stop"], "ant");
    for (step, three) in ["zebra", "yak", "zebra", "go", "emu", "yak", "ant", "gnu"].into_iter().enumerate() {
        d.write("f.rofl", &corpus(three));
        let (dict_before, new_name) = (dict(), !named.contains(&three));
        let edit = ask("cut.rofl", "levels", &levels);
        ensure(edit.err.contains("units settled again"), || format!("edit {step} not taken by delta: {:?}", edit.err))?;
        let truth = ask("whole.rofl", &format!("truth-{step}"), &whole);
        let kept = ask("cut.rofl", "levels", &levels);
        ensure(truth.code == 0 && !truth.out.is_empty() && edit.out == truth.out && kept.out == truth.out && kept.err.contains("answered from the kept units"),
            || format!("edit {step} ({three}), out(X) by the edit and from the kept units:\n{}\n{}\nthe world with nothing cut:\n{}\n{}", edit.out, kept.out, truth.out, kept.err))?;
        // a fact of the top units whose firings cite file 3, and one only file 3 holds, found by the directories
        // above it: proved from the units the edits kept as from a twin kept anew from the files
        let twin = format!("twin-{step}");
        ask("cut.rofl", &twin, &levels);
        for q in [["why", "out(m3_k1)"], ["why", "out(z3)"]] {
            let (got, want) = (run(&q, "cut.rofl", "levels", &levels), run(&q, "cut.rofl", &twin, &levels));
            ensure(got.code == 0 && !got.out.is_empty() && got.out == want.out && got.err.contains("answered from the kept units"),
                || format!("edit {step} ({three}), {q:?} from the units the edits kept:\n{}\n{}\nfrom a twin kept anew:\n{}", got.out, got.err, want.out))?;
        }
        // the units: the first as it lay, beside it what the edits moved; where an edit moved the leaf alone, the
        // segment it wrote is small beside the first
        let us = units();
        let (newest, rest) = (us.last().map_or(0, |u| u.1), us.iter().skip(1).map(|u| u.1).sum::<u64>());
        let alone = ![was, three].iter().any(|n| ["go", "stop"].contains(n));
        ensure(us[0].1 == whole_units && us.len() <= 4 && rest * 10 < whole_units && (!alone || newest * 20 < whole_units), || format!("edit {step} ({was} -> {three}): the units kept {us:?}, the first whole {whole_units}"))?;
        // the dictionary: its base as it lay; a name the edit named, and only such, appended beside it
        let now = dict();
        let grew = now.get(1).map_or(0, |x| x.1) > dict_before.get(1).map_or(0, |x| x.1);
        ensure(now[0] == base[0] && grew == new_name, || format!("edit {step} ({three}): the dictionary {dict_before:?} -> {now:?}"))?;
        named.push(three);
        was = three;
    }
    Ok(())
}

/// A DELTA OF VOLUMES, a corpus of 24 files small enough to read: `model` over the files' facts `was`, kept by the
/// question, then `now` taken by delta, and the answers are those of the files evaluated anew. Files 0 and 1 are the
/// widest, so they stand in two volumes wherever there are two; every other file reads what they make.
fn volumes_delta(name: &str, model: &str, each: &dyn Fn(usize, &dyn Fn(usize) -> String) -> String, was: &str, now: &str, brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new(name);
    let n = |i: usize| format!("n{i:016x}");
    let mut text = String::new();
    for i in 0..24 {
        text += &format!("here(\"{}_z\").\n", n(i));
        if i < 2 {
            text += &(0..4).map(|k| format!("pad(\"{}_{k}\").\n", n(i))).collect::<String>();
        } else {
            text += &each(i, &n);
        }
    }
    d.write("m.rofl", &format!("edb(here). edb(pad).\n{model}"));
    let args = ["ask", "t(Z, X)", "boot.rofl", "m.rofl", "f.rofl"];
    let env = [("ROFL_VOLUMES", "1".to_string())];
    let fill = |t: &str| t.replace("F0", &n(0)).replace("F1", &n(1));
    d.write("f.rofl", &format!("{text}{}", fill(was)));
    let kept = rofl_env(BIN, &d, &d.0.join("cache"), &env, brk, &args);
    ensure(kept.code == 0 && kept.err.contains("volumes: 24 files"), || format!("{name}: not kept by volumes: {} {:?}", kept.code, kept.err))?;
    d.write("f.rofl", &format!("{text}{}", fill(now)));
    let got = rofl_env(BIN, &d, &d.0.join("cache"), &env, brk, &args);
    let anew = rofl_env(BIN, &d, &d.0.join("anew"), &env, brk, &args);
    ensure(got.out == anew.out && got.err.contains("units settled again"), || format!("{name}: a delta of volumes answers otherwise than the files anew: {} lines against {}; {:?}", got.out.lines().count(), anew.out.lines().count(), got.err))
}

/// A book of facts alone, naming no file, laid over a world kept by volumes: put in, edited and taken out by delta,
/// the units it may meet settled again, each answer that of the files evaluated anew. Read by a file's own rule, and
/// by a rule that crosses files through a closure.
fn a_book_laid_over_volumes_goes_by_delta(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("laid_over");
    let n = |i: usize| format!("n{i:016x}");
    let mut text = String::new();
    for i in 0..24 {
        text += &format!("here(\"{}_z\").\ncolor(\"{}_1\", blue).\ncolor(\"{}_2\", {}).\nlink(\"{}_1\", \"{}_1\").\n", n(i), n(i), n(i), ["red", "green", "blue"][i % 3], n(i), n((i + 1) % 24));
    }
    d.write("f.rofl", &text);
    d.write("m.rofl", "edb(here). edb(color). edb(link). edb(off).\nimports(main, assume).\n\
        shown(N) :- color(N, C), not off[assume](C).\n\
        reach(A, B) :- link(A, B).\nreach(A, C) :- reach(A, B), link(B, C).\n\
        seen(A) :- reach(A, B), color(B, C), not off[assume](C).\n");
    let env = [("ROFL_VOLUMES", "1".to_string())];
    for q in ["shown(N)", "seen(A)"] {
        let args = ["ask", q, "boot.rofl", "m.rofl", "f.rofl", "ov.rofl"];
        d.write("ov.rofl", "");
        let kept = rofl_env(BIN, &d, &d.0.join(format!("cache-{q}")), &env, brk, &args);
        ensure(kept.code == 0 && kept.err.contains("volumes: 24 files"), || format!("{q}: not kept by volumes: {} {:?}", kept.code, kept.err))?;
        for ov in ["off[assume](red).\n", "off[assume](red).\noff[assume](blue).\n", "off[assume](green).\n", ""] {
            d.write("ov.rofl", ov);
            let got = rofl_env(BIN, &d, &d.0.join(format!("cache-{q}")), &env, brk, &args);
            let anew = rofl_env(BIN, &d, &d.0.join(format!("anew-{q}-{}", ov.len())), &env, brk, &args);
            let by_delta = got.err.contains("the facts laid over them moved");
            ensure(anew.code == 0 && got.out == anew.out && (by_delta || q != "shown(N)"), || format!("{q}, {ov:?}: wanted {:?} by delta, got {:?} {:?}", anew.out, got.out, got.err))?;
        }
    }
    Ok(())
}

/// A copy with no original goes: a fact a volume made for the length of a round (its `not` read a copy not yet laid)
/// was copied to the others, and goes from them when the copy that takes it out is laid.
fn a_copy_with_no_original_goes(brk: Option<&str>) -> Result<(), String> {
    let model = "edb(q). edb(link). edb(bad). edb(uses).\nr(X) :- link(Y, X), bad(Y).\np(X) :- q(X), not r(X).\nt(Z, X) :- uses(Z, X), here(Z), p(X).\n";
    let each = |i: usize, n: &dyn Fn(usize) -> String| format!("uses(\"{0}_z\", \"{1}_x\").\nuses(\"{0}_z\", \"{2}_x\").\n", n(i), n(0), n(5));
    let was = format!("link(\"F1_y\", \"F0_x\").\nq(\"n{:016x}_x\").\n", 5);
    volumes_delta("orphan", model, &each, &was, &format!("{was}q(\"F0_x\").\nbad(\"F1_y\").\n"), brk)
}

/// A volume waits for its copy: the copy was taken out while a firing of the volume's own held the fact up, that
/// firing went as copies were laid, and the original, standing all along, is laid there again.
fn a_volume_waits_for_its_copy(brk: Option<&str>) -> Result<(), String> {
    let model = "edb(q1). edb(q2). edb(link). edb(bad). edb(uses).\nr(Z) :- link(Y, Z), bad(Y).\nw(Z) :- here(Z), not r(Z).\np(X) :- q1(X).\np(X) :- q2(X).\np(X) :- uses(Z, X), w(Z).\nt(Z, X) :- uses(Z, X), here(Z), p(X).\n";
    let each = |i: usize, n: &dyn Fn(usize) -> String| format!("uses(\"{0}_z\", \"{1}_x\").\nlink(\"{2}_y\", \"{0}_z\").\n", n(i), n(0), n(1));
    volumes_delta("waits", model, &each, "q2(\"F0_x\").\nq1(\"F0_x\").\n", "q2(\"F0_x\").\nbad(\"F1_y\").\n", brk)
}

/// Volumes taken by delta are kept over the volumes they were opened from, and the next edit is taken by delta from
/// those: a nearest moved one way and back again, each time the files' answer anew.
fn deltas_of_volumes_one_after_another(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("volumes-again");
    let n = |i: usize| format!("n{i:016x}");
    let text: String = (0..24).map(|i| format!("parent(\"{0}_r\", \"{0}_x\").\nparent(\"{0}_x\", \"{0}_y\").\nmark(\"{0}_r\").\nleaf(\"{0}_y\").\nnext(\"{0}_r\", \"{1}_r\").\n", n(i), n((i + 1) % 24))).collect();
    // (`u` makes a term in the volume of one file that `v` joins in the volume of the next: it crosses as it is)
    d.write("m.rofl", "edb(parent). edb(mark). edb(leaf). edb(next).\nnearest near(A, D) of parent(A, D) where mark(A).\nt(D, A) :- leaf(D), near(A, D).\nu(B, at(A)) :- next(A, B), mark(A).\nv(C, W) :- next(B, C), u(B, W).\n");
    let args = |q: &'static str| ["ask", q, "boot.rofl", "m.rofl", "f.rofl"];
    let env = [("ROFL_VOLUMES", "1".to_string())];
    d.write("f.rofl", &text);
    let kept = rofl_env(BIN, &d, &d.0.join("cache"), &env, brk, &args("t(D, A)"));
    ensure(kept.code == 0 && kept.err.contains("volumes: 24 files"), || format!("not kept by volumes: {} {:?}", kept.code, kept.err))?;
    for (step, more) in [format!("mark(\"{}_x\").\n", n(0)), String::new(), format!("mark(\"{}_x\").\n", n(3))].iter().enumerate() {
        d.write("f.rofl", &format!("{text}{more}"));
        let got = rofl_env(BIN, &d, &d.0.join("cache"), &env, brk, &args("t(D, A)"));
        let anew = rofl_env(BIN, &d, &d.0.join(format!("anew-{step}")), &env, brk, &args("t(D, A)"));
        ensure(got.out == anew.out && got.err.contains("units settled again"), || format!("edit {step} of volumes one after another: {:?} against {:?}; {:?}", got.out.lines().count(), anew.out.lines().count(), got.err))?;
    }
    // a term a volume made is read by its neighbour and by the kept volumes opened again under the number it was given
    let crossed = rofl_env(BIN, &d, &d.0.join("cache"), &env, brk, &args("v(C, W)"));
    let whole = rofl_env(BIN, &d, &d.0.join("whole"), &[], brk, &args("v(C, W)"));
    ensure(crossed.code == 0 && crossed.out.lines().count() >= 24 && sorted(&crossed.out) == sorted(&whole.out), || format!("a term made in one volume and joined in another: {:?} against {:?}; {:?}", crossed.out.lines().count(), whole.out.lines().count(), crossed.err))?;
    // the volumes are a kept world while their registry names them: without it they are computed anew
    let worlds = d.0.join("cache/rofl/worlds");
    let regs: Vec<std::path::PathBuf> = std::fs::read_dir(&worlds).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "scroll")).collect();
    ensure(!regs.is_empty(), || "the kept volumes have no registry".to_string())?;
    for r in regs {
        std::fs::remove_file(r).unwrap();
    }
    let again = rofl_env(BIN, &d, &d.0.join("cache"), &env, brk, &args("t(D, A)"));
    let anew = rofl_env(BIN, &d, &d.0.join("anew-last"), &env, brk, &args("t(D, A)"));
    ensure(again.out == anew.out && again.err.contains("volumes: 24 files"), || format!("volumes with no registry were read: {:?}", again.err))
}

fn sorted(s: &str) -> Vec<&str> {
    let mut l: Vec<&str> = s.lines().collect();
    l.sort_unstable();
    l
}

/// Touched without a change, or beside a file that changed and was never read, the world is not stale.
fn touched_is_not_stale(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("touch");
    d.write("unrelated.rofl", "edb(u).\nu(1).\n");
    keep(&d, brk, &["rules.rofl"])?;
    let f = std::fs::OpenOptions::new().write(true).open(d.0.join("rules.rofl")).unwrap();
    f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(3600)).unwrap();
    drop(f);
    d.write("boot.rofl", &std::fs::read_to_string(d.0.join("boot.rofl")).unwrap());
    d.append("unrelated.rofl", "u(2).\n");
    answered(&ask_kept(&d, brk, &["rules.rofl"]), "X = b", "touched, unchanged")
}

/// `--anew` evaluates a stale world again and keeps it; the next question reads it from disk.
fn anew_recomputes(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("anew");
    keep(&d, brk, &["rules.rofl"])?;
    d.append("rules.rofl", "calls(zebra, yak).\n");
    stale(&ask_kept(&d, brk, &["rules.rofl"]), "rules.rofl", "before --anew")?;
    let r = rofl(&d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol", "--anew", "boot.rofl", "rules.rofl"]);
    ensure(r.code == 0 && r.out.contains("X = yak") && r.err.contains("kept w.vol"), || format!("--anew: {} {:?} {:?}", r.code, r.out, r.err))?;
    let r = ask_kept(&d, brk, &["rules.rofl"]);
    ensure(r.code == 0 && r.out.contains("X = yak") && !r.err.contains("kept w.vol"), || format!("after --anew: {} {:?} {:?}", r.code, r.out, r.err))?;
    // with no files named, --anew evaluates the files the kept world was kept from
    d.append("rules.rofl", "calls(yak, gnu).\n");
    let r = rofl(&d, brk, &["ask", "reaches(a, X)", "--kept", "w.vol", "--anew"]);
    ensure(r.code == 0 && r.out.contains("X = gnu"), || format!("--anew, no files: {} {:?} {:?}", r.code, r.out, r.err))
}

/// A world that keeps no witness refuses a why from disk as it does fresh; a world with a cone refuses outside it;
/// a negation unfolded at a call reads what a hole left unknown from disk as it does fresh.
fn sealed_cone_and_holes_as_fresh(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("sealed");
    d.write("sealed.rofl", &format!("sealed(provenance).\n{RULES}"));
    d.write("cone.rofl", &std::fs::read_to_string(root().join("examples/checks/asks-outside.rofl")).unwrap());
    d.write("holes.rofl", &std::fs::read_to_string(root().join("examples/checks/demand-neg-hole.rofl")).unwrap());
    for (file, qs) in [
        ("sealed.rofl", vec![["why", "reaches(a, c)"], ["ask", "reaches(a, X)"], ["whynot", "live(c)"]]),
        ("cone.rofl", vec![["ask", "ot_a(X, N)"], ["ask", "ot_b(X)"], ["whynot", "ot_b(1)"], ["excise", "ot_src(1)"]]),
        ("holes.rofl", vec![["ask", "dh_h(X, Y)"], ["ask", "dh_r(X)"], ["whynot", "dh_r(c)"]]),
    ] {
        let vol = format!("{file}.vol");
        for q in qs {
            let fresh = fresh(&d, brk, &[&q[..], &["boot.rofl", file]].concat());
            let kept = rofl(&d, brk, &[&q[..], &["--kept", &vol, "boot.rofl", file]].concat());
            let again = rofl(&d, brk, &[&q[..], &["--kept", &vol]].concat());
            for (k, which) in [(&kept, "keeping"), (&again, "from disk")] {
                ensure(k.out == fresh.out && k.code == fresh.code, || format!("{file} {q:?} {which}: fresh {} {:?}, kept {} {:?} {:?}", fresh.code, fresh.out, k.code, k.out, k.err))?;
            }
        }
    }
    Ok(())
}

/// A question verb keeps its world by itself: the second run of a question is answered from it, the file kept by the
/// first untouched; an edited source is said in one line and computed anew, the answer the new one.
fn a_verb_keeps_its_world_by_itself(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit");
    let cache = d.0.join("cache");
    let ask = |brk| rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]);
    let first = ask(brk);
    let kept = implicit(&cache);
    ensure(first.code == 0 && first.out.contains("X = zebra") && kept.len() == 1, || format!("first run: {} {:?} {:?}, kept {kept:?}", first.code, first.out, first.err))?;
    let second = ask(brk);
    ensure(second.out == first.out && second.code == 0 && second.err.is_empty() && implicit(&cache) == kept,
        || format!("second run, wanted the kept world as it was: {} {:?} {:?}, kept {:?} then {kept:?}", second.code, second.out, second.err, implicit(&cache)))?;
    d.append("rules.rofl", "calls(zebra, yak).\n");
    let third = ask(brk);
    ensure(third.code == 0 && third.out.contains("X = yak") && third.err.contains("took 1 file by delta: rules.rofl") && implicit(&cache) != kept,
        || format!("after an edit: {} {:?} {:?}", third.code, third.out, third.err))?;
    let fourth = ask(brk);
    ensure(fourth.out == third.out && fourth.err.is_empty(), || format!("after the edit, again: {:?} {:?}", fourth.out, fourth.err))
}

/// Walls are part of a kept world's name: the same files under another budget are another world, computed as such.
fn walls_name_another_world(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-walls");
    let q = |b: &str| ["ask", "reaches(a, X)", "--budget", b, "boot.rofl", "rules.rofl"].map(String::from);
    let cut = ["1", "3", "10", "50", "200", "1000"].into_iter().find(|b| fresh(&d, brk, &q(b).iter().map(String::as_str).collect::<Vec<_>>()).code == 5)
        .ok_or("no budget cuts this world, so the test could not tell walls apart")?;
    rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]);
    let args = q(cut);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (want, got) = (fresh(&d, brk, &args), rofl(&d, brk, &args));
    ensure(got.code == want.code && got.out == want.out, || format!("--budget {cut} after the default budget: fresh {} {:?}, got {} {:?}", want.code, want.out, got.code, got.out))
}

/// A sealed world kept by itself answers a why from disk as it does fresh: a firing solved again, or a refusal.
fn a_sealed_world_kept_by_itself_whys_as_fresh(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-sealed");
    d.write("sealed.rofl", &format!("sealed(provenance).\n{RULES}"));
    let args = ["why", "reaches(a, c)", "boot.rofl", "sealed.rofl"];
    let want = fresh(&d, brk, &args);
    rofl(&d, brk, &args);
    let got = rofl(&d, brk, &args);
    ensure(got.code == want.code && got.out == want.out && implicit(&d.0.join("cache")).len() == 1,
        || format!("sealed why: fresh {} {:?}, from the kept world {} {:?}", want.code, want.out, got.code, got.out))
}

/// A cache that cannot be written is said on stderr and the question answered all the same.
fn an_unwritable_cache_still_answers(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-ro");
    let cache = d.0.join("ro");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("rofl"), "a file where the cache's directory goes: no user, root included, writes under it").unwrap();
    let r = rofl_in(BIN, &d, &cache, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]);
    ensure(r.code == 0 && r.out.contains("X = zebra") && r.err.contains("the world is not kept"), || format!("unwritable cache: {} {:?} {:?}", r.code, r.out, r.err))
}

/// `rofl load` and `rofl serve` never read nor write what the verbs keep: a gate computes.
fn load_and_serve_keep_nothing(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-load");
    let cache = d.0.join("cache");
    rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]);
    let kept = implicit(&cache);
    d.append("rules.rofl", "calls(zebra, yak).\n");
    let r = rofl(&d, brk, &["load", "--ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]);
    ensure(r.code == 0 && r.out.contains("X = yak") && r.err.is_empty() && implicit(&cache) == kept, || format!("rofl load: {} {:?} {:?}", r.code, r.out, r.err))?;
    let mut c = Command::new(BIN);
    c.arg("serve").current_dir(&d.0).env("XDG_CACHE_HOME", d.0.join("serve-cache")).env_remove("ROFL_BREAK");
    if let Some(b) = brk { c.env("ROFL_BREAK", b); }
    let mut p = c.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    {
        use std::io::Write;
        let mut i = p.stdin.take().unwrap();
        for l in [r#"{"op":"fresh"}"#.to_string(), format!(r#"{{"op":"load","session":1,"path":"{}"}}"#, d.p("rules.rofl")), r#"{"op":"evaluate","session":1}"#.into(), r#"{"op":"ask","session":1,"query":"reaches(a, X)"}"#.into()] {
            writeln!(i, "{l}").unwrap();
        }
    }
    let o = p.wait_with_output().unwrap();
    ensure(String::from_utf8_lossy(&o.stdout).contains("yak") && !d.0.join("serve-cache").exists(), || "rofl serve kept a world, or did not answer".into())
}

/// The cap (`ROFL_CACHE_GB`) is hard: a world larger than it is answered and not kept, said on stderr; a world that
/// fits takes the place of the older ones it pushes over.
fn the_cache_cap_is_hard(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-cap");
    let cache = d.0.join("cache");
    let gb = |bytes: f64| vec![("ROFL_CACHE_GB", format!("{}", bytes / (1u64 << 30) as f64))];
    let ask = |file: &str, env: &[(&str, String)]| rofl_env(BIN, &d, &cache, env, brk, &["ask", "reaches(a, X)", "boot.rofl", file]);
    let tiny = ask("rules.rofl", &gb(1000.0));
    ensure(tiny.code == 0 && tiny.out.contains("X = zebra") && tiny.err.contains("larger than") && implicit(&cache).is_empty(),
        || format!("a cap smaller than the world: {} {:?} {:?}, kept {:?}", tiny.code, tiny.out, tiny.err, implicit(&cache)))?;
    let first = ask("rules.rofl", &[]);
    let kept = implicit(&cache);
    ensure(first.code == 0 && kept.len() == 1, || format!("the default cap: {:?} kept {kept:?}", first.err))?;
    let size = std::fs::metadata(&kept[0].0).unwrap().len() as f64;
    d.write("other.rofl", &format!("{RULES}calls(zebra, yak).\n"));
    let second = ask("other.rofl", &gb(size * 1.5));
    let now = implicit(&cache);
    ensure(second.code == 0 && second.out.contains("X = yak") && now.len() == 1 && now[0].0 != kept[0].0,
        || format!("two worlds over the cap, wanted the older gone: {:?}, kept {now:?}", second.err))
}

/// Every file in the directory the verbs keep their worlds in, with its size.
fn files_in(cache: &Path) -> Vec<(String, u64)> {
    let Ok(rd) = std::fs::read_dir(cache.join("rofl/worlds")) else { return Vec::new() };
    let mut v: Vec<(String, u64)> = rd.flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.metadata().map_or(0, |m| m.len()))).collect();
    v.sort();
    v
}

/// Cold runs of one question at once each write under a name of their own: all answer alike and quietly, one world
/// is kept and nothing else is left, and the next run is answered from it.
fn concurrent_cold_runs_keep_one_world(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-concurrent");
    let cache = d.0.join("cache");
    // a world large enough that the eight writes overlap: one written in an instant could take turns by chance
    let big: String = (0..60_000).map(|i| format!("big({i}, \"a fact of some length to fill the volume {i}\").\n")).collect();
    d.append("rules.rofl", &big);
    let (temps, runs): (std::collections::BTreeSet<String>, Vec<Ran>) = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..8).map(|_| sc.spawn(|| rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]))).collect();
        // what the writers write under while they write (`<world>.<pid>.new.<pid>.part`): each its own name, or two
        // write one file
        let mut temps = std::collections::BTreeSet::new();
        while !hs.iter().all(|h| h.is_finished()) {
            temps.extend(files_in(&cache).into_iter().map(|f| f.0).filter(|n| n.ends_with(".part")));
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        (temps, hs.into_iter().map(|h| h.join().unwrap()).collect())
    });
    let own = |n: &String| n.trim_end_matches(".part").rsplit_once('.').is_some_and(|(new, pid)| new.ends_with(&format!(".{pid}.new")));
    ensure(!temps.is_empty() && temps.iter().all(own), || format!("the writers wrote under {temps:?}, not each under its own name"))?;
    for r in &runs {
        ensure(r.code == 0 && r.out == runs[0].out && r.err.is_empty(), || format!("a cold run among eight: {} {:?} {:?}", r.code, r.out, r.err))?;
    }
    let left = files_in(&cache);
    ensure(left.len() == 1 && left[0].0.ends_with(".vol"), || format!("eight cold runs left {left:?}"))?;
    let kept = implicit(&cache);
    let next = rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]);
    ensure(next.out == runs[0].out && next.err.is_empty() && implicit(&cache) == kept, || format!("the run after: {:?} {:?}", next.out, next.err))
}

/// A world over the cap is never written past the cap: the writer stops at it, watched while the run writes.
fn the_writer_stops_at_the_cap(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-bound");
    let cache = d.0.join("cache");
    let facts: String = (0..60_000).map(|i| format!("big({i}, \"a fact of some length to fill the volume {i}\").\n")).collect();
    d.write("big.rofl", &format!("edb(big).\n{facts}"));
    let cap: u64 = 1 << 20;
    let done = std::sync::atomic::AtomicBool::new(false);
    let (r, most) = std::thread::scope(|sc| {
        let watch = sc.spawn(|| {
            let mut most = 0u64;
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                most = most.max(files_in(&cache).iter().map(|f| f.1).max().unwrap_or(0));
                std::thread::sleep(std::time::Duration::from_micros(200));
            }
            most
        });
        let env = [("ROFL_CACHE_GB", format!("{}", cap as f64 / (1u64 << 30) as f64))];
        let r = rofl_env(BIN, &d, &cache, &env, brk, &["ask", "big(1, X)", "boot.rofl", "big.rofl"]);
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        (r, watch.join().unwrap())
    });
    ensure(r.code == 0 && r.out.contains("X = ") && r.err.contains("larger than") && files_in(&cache).is_empty() && most <= cap,
        || format!("a world over a 1 MB cap: {} {:?} {:?}, the largest file seen {most} bytes, left {:?}", r.code, r.out, r.err, files_in(&cache)))
}

/// A source gone since the world was kept is said missing, not computed anew.
fn a_missing_source_is_said_missing(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-missing");
    d.write("other.rofl", RULES);
    rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "other.rofl"]);
    std::fs::remove_file(d.0.join("other.rofl")).unwrap();
    let r = rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "other.rofl"]);
    ensure(r.code != 0 && r.err.contains("other.rofl is missing") && !r.err.contains("computed anew"), || format!("a source gone: {} {:?}", r.code, r.err))
}

/// Edits one after another, each taken by delta from the world the one before kept, each the fresh world: a fact
/// taken out of a file, a fact put back, the same file again, a file gone, a file come.
fn edits_by_delta_are_the_fresh_world(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-series");
    d.write("more.rofl", "edb(calls).\ncalls(zebra, yak).\n");
    let gone = Dir::new("implicit-gone");
    gone.write("more.rofl", "edb(calls).\ncalls(zebra, yak).\n");
    let files = |more: bool| -> Vec<&str> { if more { vec!["boot.rofl", "rules.rofl", "more.rofl"] } else { vec!["boot.rofl", "rules.rofl"] } };
    let check_in = |d: &Dir, what: &str, more: bool, took: &str| -> Result<(), String> {
        let args: Vec<&str> = ["ask", "reaches(a, X)", "--state"].into_iter().chain(files(more)).collect();
        let got = rofl(d, brk, &args);
        let want = fresh(d, brk, &["load", "--ask", "reaches(a, X)", "--state"].into_iter().chain(files(more)).collect::<Vec<_>>());
        ensure(got.out == want.out && got.code == want.code, || format!("{what}: by delta {} lines, fresh {} lines; {:?}", got.out.lines().count(), want.out.lines().count(), got.err))?;
        ensure(took.is_empty() || got.err.contains(&format!("took 1 file by delta: {took}")), || format!("{what}: wanted one file taken, {took:?}; {:?}", got.err))
    };
    let check = |what: &str, more: bool, took: &str| check_in(&d, what, more, took);
    check("kept", false, "")?;
    d.write("rules.rofl", &RULES.replace("calls(b, c).\n", ""));
    check("a fact taken out", false, "rules.rofl")?;
    d.write("rules.rofl", &RULES.replace("calls(c, zebra).\n", ""));
    check("one put back, another taken out", false, "rules.rofl")?;
    d.write("rules.rofl", &format!("{RULES}calls(zebra, gnu).\n"));
    check("a fact added", false, "rules.rofl")?;
    d.write("rules.rofl", &RULES.replace("calls(c, zebra).\n", ""));
    check("the fact added taken out", false, "rules.rofl")?;
    check("a file come", true, "more.rofl")?;
    d.write("rules.rofl", RULES);
    check("the file edited back", true, "rules.rofl")?;
    // (the world without more.rofl stands under the one kept over it while the overlays are small beside it, and is
    // taken from; else the file goes from the world with it: so a file gone is asked of a world kept with it alone)
    check("the world kept without more.rofl", false, "")?;
    check_in(&gone, "kept with more.rofl", true, "")?;
    check_in(&gone, "a file gone", false, "more.rofl (gone)")
}

/// Files that hold facts and rules mixed, edited, removed and added at random, each step asked of the kept world and
/// of a fresh one: a file gone with its rules, a rule file renamed, a rule added in a new file.
fn mixed_files_at_random(brk: Option<&str>) -> Result<(), String> {
    const RULE: [&str; 5] = [
        "reach(X, Y) :- edge(X, Y).\n",
        "reach(X, Z) :- reach(X, Y), edge(Y, Z).\n",
        "reach(X, Y) :- edge(Y, X).\n",
        "node(X) :- edge(X, _).\nfar(X) :- node(X), not reach(a, X).\n",
        "node(X) :- edge(X, _).\ndeg(X, N) :- node(X), N is count(Y : edge(X, Y)).\n",
    ];
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut below = move |n: u64| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed % n };
    let d = Dir::new("mixed");
    let text = |below: &mut dyn FnMut(u64) -> u64| {
        let n = ["a", "b", "c", "d", "e"];
        let mut t = String::new();
        for _ in 0..1 + below(4) {
            t.push_str(&format!("edge({}, {}).\n", n[below(5) as usize], n[below(5) as usize]));
        }
        if below(3) == 0 {
            t.push_str(RULE[below(RULE.len() as u64) as usize]);
        }
        t
    };
    let mut held: Vec<Option<String>> = vec![None; 4];
    held[0] = Some(format!("edge(a, b).\nedge(b, c).\n{}", RULE[0]));
    held[1] = Some(RULE[1].to_string());
    let ask = |held: &[Option<String>], step: usize| -> Result<String, String> {
        let mut files = vec!["boot.rofl".to_string()];
        for (k, h) in held.iter().enumerate() {
            let f = format!("m{k}.rofl");
            match h {
                Some(t) => { d.write(&f, t); files.push(f); }
                None => { let _ = std::fs::remove_file(d.0.join(&f)); }
            }
        }
        let names: Vec<&str> = files.iter().map(String::as_str).collect();
        let got = rofl(&d, brk, &["ask", "reach(a, X)", "--state"].into_iter().chain(names.iter().copied()).collect::<Vec<_>>());
        let want = fresh(&d, brk, &["load", "--ask", "reach(a, X)", "--state"].into_iter().chain(names.iter().copied()).collect::<Vec<_>>());
        ensure(got.out == want.out && got.code == want.code, || format!("step {step}: by delta {} lines, fresh {} lines; {:?}", got.out.lines().count(), want.out.lines().count(), got.err))?;
        Ok(got.err)
    };
    let (mut gone_rules, mut dead, mut longest) = (0, 0, 0);
    for step in 0..40 {
        let i = below(4) as usize;
        held[i] = match (&held[i], below(4)) {
            (Some(_), 0) => None,
            _ => Some(text(&mut below)),
        };
        let err = ask(&held, step)?;
        gone_rules += err.contains("is gone and held rules") as usize;
        dead += err.contains("are of facts gone") as usize;
        longest = longest.max(chained(&d.0.join("cache"))?);
    }
    // and once for certain, whichever kept world the random steps left beside
    held[0] = Some(format!("edge(a, d).\n{}", RULE[3]));
    ask(&held, 40)?;
    held[0] = None;
    gone_rules += ask(&held, 41)?.contains("is gone and held rules") as usize;
    // a file of many facts rewritten again and again leaves its old records dead, until the world is evaluated whole
    for round in 0..4 {
        held[0] = Some((0..300).map(|k| format!("edge(p{round}_{k}, q{k}).\n")).collect());
        dead += ask(&held, 42 + round)?.contains("are of facts gone") as usize;
    }
    ensure(gone_rules > 0 || brk.is_some(), || "no step took a file with rules away".into())?;
    ensure(longest > 2 || brk.is_some(), || format!("no edit was kept over an overlay (the longest chain {longest})"))?;
    ensure(dead > 0 || brk.is_some(), || "no world was evaluated whole for the records of facts gone".into())
}

/// The most volumes an overlay under `cache` is kept over, once every volume set aside there is found named by an
/// overlay and every volume an overlay names is there.
fn chained(cache: &Path) -> Result<usize, String> {
    let vols: Vec<String> = implicit(cache).into_iter().map(|(p, _)| p.to_string_lossy().into_owned()).collect();
    let chains: Vec<Vec<String>> = vols.iter().map(|v| rofl::volume::chain_named(v)).collect();
    for c in chains.iter().flatten() {
        ensure(vols.contains(c), || format!("an overlay is kept over {c}, which is gone"))?;
    }
    let aside = |v: &str| Path::new(v).file_name().is_some_and(|n| n.to_string_lossy().split('.').count() == 3);
    for v in vols.iter().filter(|v| aside(v)) {
        ensure(chains.iter().flatten().any(|c| c == v), || format!("{v} is set aside and no overlay is kept over it"))?;
    }
    Ok(chains.iter().map(Vec::len).max().unwrap_or(0))
}

/// Writers killed while they write leave their half-written worlds; the next run that keeps a world removes them,
/// and the cap counts every file of the cache.
fn orphans_of_killed_writers_are_swept(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("orphans");
    let mut big = String::new();
    for i in 0..60_000 {
        big.push_str(&format!("edge(n{i}, n{}).\n", i + 1));
    }
    d.write("big.rofl", &format!("{big}reach(X, Y) :- edge(X, Y).\n"));
    let worlds = d.0.join("cache/rofl/worlds");
    let temps = || -> Vec<String> {
        std::fs::read_dir(&worlds).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.ends_with(".vol")).collect()).unwrap_or_default()
    };
    let mut killed = 0;
    for tries in 0..40 {
        if killed == 5 {
            break;
        }
        // a world of its own each time (other walls), so each run writes
        let b = format!("{}", 300_000_000 + tries);
        let mut c = Command::new(BIN);
        c.args(["ask", "reach(n1, X)", "--budget", &b, "big.rofl"]).current_dir(&d.0).env("XDG_CACHE_HOME", d.0.join("cache")).env_remove("ROFL_BREAK").env_remove("ROFL_CACHE_GB");
        if let Some(b) = brk { c.env("ROFL_BREAK", b); }
        let mut child = c.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        let t0 = std::time::Instant::now();
        let mine = format!(".vol.{}.", child.id());
        loop {
            if temps().iter().any(|n| n.contains(&mine)) {
                let _ = child.kill();
                let _ = child.wait();
                killed += 1;
                // a writer sweeps what dead ones left before it writes: only its own is left
                let left = temps();
                if left.len() > 1 {
                    return Err(format!("after kill {killed}: {} temp files {left:?}", left.len()));
                }
                break;
            }
            if child.try_wait().ok().flatten().is_some() || t0.elapsed().as_secs() > 60 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
    }
    ensure(killed == 5, || format!("killed {killed} writers mid-write"))?;
    ensure(!temps().is_empty(), || "the killed writers left nothing".into())?;
    let all = |w: &Path| -> u64 { std::fs::read_dir(w).map(|rd| rd.flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum()).unwrap_or(0) };
    let r = rofl(&d, brk, &["ask", "reach(n1, X)", "--budget", "300000099", "big.rofl"]);
    ensure(r.code == 0, || format!("the next run: {} {:?}", r.code, r.err))?;
    ensure(temps().is_empty(), || format!("left after the next run: {:?}", temps()))?;
    // a cap the kept worlds fit and the kept worlds and orphans together do not
    let vols = all(&worlds);
    for tries in 100..110 {
        if !temps().is_empty() { break; }
        let mut c = Command::new(BIN);
        c.args(["ask", "reach(n1, X)", "--budget", &format!("{}", 300_000_000 + tries), "big.rofl"]).current_dir(&d.0).env("XDG_CACHE_HOME", d.0.join("cache")).env_remove("ROFL_BREAK").env_remove("ROFL_CACHE_GB");
        if let Some(b) = brk { c.env("ROFL_BREAK", b); }
        let mut child = c.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        loop {
            if !temps().is_empty() { let _ = child.kill(); let _ = child.wait(); break; }
            if child.try_wait().ok().flatten().is_some() { break; }
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
    }
    let cap = (vols + all(&worlds)) / 2 + 1;
    let gb = format!("{}", cap as f64 / (1u64 << 30) as f64);
    let r = rofl_env(BIN, &d, &d.0.join("cache"), &[("ROFL_CACHE_GB", gb)], brk, &["ask", "reach(n1, X)", "--budget", "300000199", "big.rofl"]);
    // the world may stop at the disk wall under this cap (w_disk_wall): what is asked of it is that the cap holds
    ensure(r.code == 0 || r.code == 5, || format!("the run under the cap: {} {:?}", r.code, r.err))?;
    ensure(all(&worlds) <= cap, || format!("the cache holds {} over a cap of {cap}: {:?}", all(&worlds), temps()))
}

/// The disk cap stops a world where its volume would pass what the cache gives it (w_disk_wall): the answers are
/// partial (exit 5), the world is kept with its disk hole and asked again from it; a larger cap goes on from where it
/// stopped, to the answer a world never stopped gives, and is kept.
fn the_disk_cap_stops_and_a_larger_one_goes_on(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-disk");
    // a recursion the closure kernel does not take (it counts), so the wall falls where it can be gone on from
    let edges: String = (1..200).map(|i| format!("e(n{i}, n{}).\n", i + 1)).collect();
    d.write("chain.rofl", &format!("edb(e).\n{edges}start(X) :- e(X, _).\ndist(X, X, 0) :- start(X).\ndist(X, Z, M) :- dist(X, Y, N), e(Y, Z), M = N + 1.\n"));
    let ask = |cache: &str, env: &[(&str, String)]| rofl_env(BIN, &d, &d.0.join(cache), env, brk, &["ask", "dist(n1, X, N)", "boot.rofl", "chain.rofl"]);
    let whole = ask("whole", &[]);
    let size = files_in(&d.0.join("whole")).first().map(|k| k.1).ok_or("the whole world was not kept")?;
    let cap = size / 2;
    let gb = vec![("ROFL_CACHE_GB", format!("{}", cap as f64 / (1u64 << 30) as f64))];
    let cut = ask("cache", &gb);
    let kept = files_in(&d.0.join("cache"));
    ensure(cut.code == 5 && cut.err.contains("stopped there") && kept.len() == 1 && kept[0].1 <= cap && cut.out.contains("X = n2") && !cut.out.contains("X = n200") && whole.out.contains("X = n200"),
        || format!("a cap of half the world: {} {:?}, kept {kept:?} under {cap}", cut.code, cut.err))?;
    let again = ask("cache", &gb);
    ensure(again.code == 5 && again.out == cut.out && again.err.contains("its answers are partial"), || format!("the same cap again: {} {:?}", again.code, again.err))?;
    let on = ask("cache", &[]);
    ensure(on.code == 0 && on.out == whole.out && on.err.contains("went on from where it stopped") && on.err.contains("to its end"),
        || format!("a larger cap: {} {:?}", on.code, on.err))?;
    let after = ask("cache", &[]);
    ensure(after.code == 0 && after.out == whole.out && after.err.is_empty(), || format!("the run after: {} {:?}", after.code, after.err))
}

/// A world that cuts a book, kept for one question, answers a wider one as fresh: the lemmas the grown cone needs below
/// the cut, which the world dropped, are proved again from its files and come in by delta, said on stderr.
fn a_cone_grown_below_the_cut_takes_its_lemmas_again(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("below-cut");
    let raw: String = (0..4).map(|i| format!("node[raw](p{i}, fn). node[raw](c{i}, call). child[raw](p{i}, c{i}). name[raw](c{i}, {}).\n", ["go", "go", "stop", "end"][i])).collect();
    d.write("cut.rofl", &format!("cut[fixpointplan](raw).\nedb(node). edb(child). edb(name).\n\
        kind(N, K) :- node[raw](N, K).\nedge(P, C) :- child[raw](P, C).\nnamed(N, S) :- name[raw](N, S).\n\
        has_child(P) :- edge(P, _).\nleaf(N) :- kind(N, _), not has_child(N).\n\
        twin(A) :- named(A, S), named(B, S), A != B, leaf(B).\nlonely(N) :- leaf(N), not twin(N).\n{raw}"));
    let q = |rel: &str| ["ask", rel, "boot.rofl", "cut.rofl"].map(String::from);
    let run = |f: &dyn Fn(&Dir, Option<&str>, &[&str]) -> Ran, rel: &str| f(&d, brk, &q(rel).iter().map(String::as_str).collect::<Vec<_>>());
    run(&rofl, "leaf(N)");
    let (want, got) = (run(&fresh, "lonely(N)"), run(&rofl, "lonely(N)"));
    ensure(want.code == 0 && want.out.contains("N = c2") && !want.out.contains("N = c0"), || format!("fresh lonely: {} {:?} {:?}", want.code, want.out, want.err))?;
    ensure(got.code == want.code && got.out == want.out && got.err.contains("lemmas proved again"),
        || format!("lonely after leaf: fresh {:?}, from the world kept for leaf {} {:?} {:?}", want.out, got.code, got.out, got.err))?;
    let again = run(&rofl, "leaf(N)");
    ensure(again.code == 0 && again.out.contains("N = c0"), || format!("leaf again: {} {:?} {:?}", again.code, again.out, again.err))?;
    // a lemma that nothing above read was dropped with the book: a rule above that comes to read it takes it again too
    d.append("cut.rofl", "top(P) :- node[raw](P, fn), edge(P, _).\nparent(P) :- edge(P, _).\n");
    run(&rofl, "top(N)");
    let (want, got) = (run(&fresh, "parent(N)"), run(&rofl, "parent(N)"));
    ensure(want.code == 0 && want.out.contains("N = p0") && got.code == 0 && got.out == want.out && got.err.contains("lemmas proved again"),
        || format!("parent after top: fresh {:?}, from the world kept for top {} {:?} {:?}", want.out, got.code, got.out, got.err))
}

type Case = fn(Option<&str>) -> Result<(), String>;

const CASES: [(&str, Case); 38] = [
    ("answers_as_fresh", answers_as_fresh),
    ("a_rule_file_edited", a_rule_file_edited),
    ("boot_edited", boot_edited),
    ("markdown_and_what_it_reads", markdown_and_what_it_reads),
    ("a_scan_read_edited", a_scan_read_edited),
    ("a_blind_scan_is_not_kept", a_blind_scan_is_not_kept),
    ("a_failed_scan_answers_partial", a_failed_scan_answers_partial),
    ("walls_changed", walls_changed),
    ("the_engine_changed", the_engine_changed),
    ("a_damaged_file", a_damaged_file),
    ("touched_is_not_stale", touched_is_not_stale),
    ("anew_recomputes", anew_recomputes),
    ("sealed_cone_and_holes_as_fresh", sealed_cone_and_holes_as_fresh),
    ("a_verb_keeps_its_world_by_itself", a_verb_keeps_its_world_by_itself),
    ("walls_name_another_world", walls_name_another_world),
    ("a_sealed_world_kept_by_itself_whys_as_fresh", a_sealed_world_kept_by_itself_whys_as_fresh),
    ("an_unwritable_cache_still_answers", an_unwritable_cache_still_answers),
    ("load_and_serve_keep_nothing", load_and_serve_keep_nothing),
    ("the_cache_cap_is_hard", the_cache_cap_is_hard),
    ("concurrent_cold_runs_keep_one_world", concurrent_cold_runs_keep_one_world),
    ("the_writer_stops_at_the_cap", the_writer_stops_at_the_cap),
    ("a_missing_source_is_said_missing", a_missing_source_is_said_missing),
    ("edits_by_delta_are_the_fresh_world", edits_by_delta_are_the_fresh_world),
    ("mixed_files_at_random", mixed_files_at_random),
    ("orphans_of_killed_writers_are_swept", orphans_of_killed_writers_are_swept),
    ("the_disk_cap_stops_and_a_larger_one_goes_on", the_disk_cap_stops_and_a_larger_one_goes_on),
    ("a_far_world_is_no_base", a_far_world_is_no_base),
    ("a_traded_facts_file_is_no_base", a_traded_facts_file_is_no_base),
    ("a_nearest_moved_goes_by_delta", a_nearest_moved_goes_by_delta),
    ("a_cut_world_takes_a_file_read_above_the_cut", a_cut_world_takes_a_file_read_above_the_cut),
    ("a_book_laid_over_volumes_goes_by_delta", a_book_laid_over_volumes_goes_by_delta),
    ("a_nearest_row_gone_and_back_goes_by_delta", a_nearest_row_gone_and_back_goes_by_delta),
    ("a_copy_with_no_original_goes", a_copy_with_no_original_goes),
    ("a_volume_waits_for_its_copy", a_volume_waits_for_its_copy),
    ("deltas_of_volumes_one_after_another", deltas_of_volumes_one_after_another),
    ("a_cone_grown_below_the_cut_takes_its_lemmas_again", a_cone_grown_below_the_cut_takes_its_lemmas_again),
    ("an_edit_writes_its_files_texts_alone", an_edit_writes_its_files_texts_alone),
    ("an_edit_writes_its_units_as_what_moved", an_edit_writes_its_units_as_what_moved),
];

/// What a hole left unknown is kept by an image as by a volume: a negation unfolded at a call reads it after opening.
#[test]
fn a_holes_unknowns_survive_an_image_and_a_volume() {
    use rofl::session::Session;
    let text = std::fs::read_to_string(root().join("examples/checks/demand-neg-hole.rofl")).unwrap();
    let mut s = Session::fresh(200_000_000);
    s.load(&std::fs::read_to_string(root().join("boot.rofl")).unwrap(), None).unwrap();
    s.load(&text, None).unwrap();
    s.evaluate().unwrap();
    let rows = |s: &mut Session| s.ask("dh_h(X, Y)").unwrap().rows;
    let want = rows(&mut s);
    assert!(!want.iter().any(|r| r[0] == "c"), "dh_h(c, _) is a shrug, never a row: {want:?}");
    let image = s.keep();
    let path = std::env::temp_dir().join(format!("rofl-kept-holes-{}.vol", std::process::id()));
    s.keep_volume(path.to_str().unwrap()).unwrap();
    let mut from_image = Session::open_kept(&image, 200_000_000).unwrap();
    let mut from_volume = Session::open_volume(path.to_str().unwrap(), 200_000_000).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(rows(&mut from_image), want, "from a kept image");
    assert_eq!(rows(&mut from_volume), want, "from a volume");
}

/// The facts of a state, sorted, each node id of the JS scanner written `#`: a file scanned again for a kept world
/// keeps the ids of its previous scan where its nodes match (scanners/js_inherit.ts), so its facts are a fresh run's
/// but for the ids, and its memo cells and witnesses, named and chosen by those ids, are not compared.
fn but_ids(state: &str) -> Vec<String> {
    let mut v: Vec<String> = state.lines().filter(|l| !l.starts_with("mem ") && !l.starts_with("wit ")).map(|l| {
        let (b, mut out, mut i) = (l.as_bytes(), Vec::new(), 0);
        while i < b.len() {
            let hex = b.len() > i + 18 && b[i] == b'n' && b[i + 1..i + 17].iter().all(u8::is_ascii_hexdigit) && b[i + 17] == b'_';
            if hex && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) {
                i += 18;
                while i < b.len() && b[i].is_ascii_alphanumeric() { i += 1; }
                out.push(b'#');
            } else {
                out.push(b[i]);
                i += 1;
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }).collect();
    v.sort();
    v
}

/// JS SOURCES BY DELTA: a world that scans its JS (the scanner of domains/cs/software/code/lang/js/scanner/cli.ts, the model of domains/cs/software/code/lang/js/js.files) kept
/// by a question; an edit of one source scans that file again alone and the world takes it by delta; an import
/// added asks for a file no scan had, scanned and taken; the import taken away again lets that scan go. Each step's
/// answer and state are a fresh run's, but for the ids of nodes kept from a file's previous scan. (The JS model in a
/// debug build is too slow for a test: optimised builds only.)
#[test]
fn js_sources_edited_go_by_delta() {
    if cfg!(debug_assertions) {
        return;
    }
    let planted = std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty());
    let brk = planted.as_deref();
    let d = Dir::new("js-sources");
    std::fs::create_dir_all(d.0.join("src/lib")).unwrap();
    for f in ["main.js", "lib/greet.js", "lib/shout.js", "lib/unused.js"] {
        std::fs::copy(root().join("examples/scan/src").join(f), d.0.join("src").join(f)).unwrap();
    }
    let cli = root().join("domains/cs/software/code/lang/js/scanner/cli.ts");
    d.write("scan.rofl", &format!("edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nscanner(js, \"node --experimental-strip-types {} src\").\nscan_request(js, \"main.js\").\nscan_request(js, F) :- depends[code](_, F).\n", cli.display()));
    let model = "@js".to_string();
    let q = ["ask", "calls(A, B)", "--state", &model, "scan.rofl"];
    let step = |what: &str, want_delta: Option<&str>| -> Result<(), String> {
        let got = rofl(&d, brk, &q);
        let fresh = fresh(&d, brk, &["load", "--ask", "calls(A, B)", "--state", &model, "scan.rofl"]);
        ensure(got.code == fresh.code && but_ids(&got.out) == but_ids(&fresh.out), || format!("{what}: from the kept world {} lines, fresh {} lines, exit {} and {}; {:?}", got.out.lines().count(), fresh.out.lines().count(), got.code, fresh.code, got.err))?;
        if let Some(w) = want_delta {
            ensure(got.err.contains("by delta") && got.err.contains(w), || format!("{what}: wanted a delta taking {w:?}, got {:?}", got.err))?;
        }
        Ok(())
    };
    step("kept", None).and_then(|_| {
        d.append("src/lib/shout.js", "export function whisper(s) { return s.toLowerCase(); }\n");
        step("shout.js edited", Some("lib/shout.js (scanned again)"))
    }).and_then(|_| {
        d.write("src/lib/unused.js", "export function quiet(s) { return `${s}`.trim(); }\n");
        d.write("src/lib/greet.js", "import { shout } from './shout.js';\nimport { quiet } from './unused.js';\nexport function greet(name) { return quiet(shout(`hello ${name}`)); }\n");
        step("an import of unused.js added", Some("lib/unused.js (scanned)"))
    }).and_then(|_| {
        std::fs::copy(root().join("examples/scan/src/lib/greet.js"), d.0.join("src/lib/greet.js")).unwrap();
        step("the import taken away", Some("lib/unused.js (no longer asked)"))
    }).unwrap_or_else(|e| panic!("{e}"));
}

/// A STRING EDITED GOES BY DELTA (w_au_string_edit_by_delta): a JS corpus scanned by domains/cs/software/code/lang/js/scanner/cli.ts
/// and kept by levels; an import's specifier and a plain string edited are each a fact of that file alone, so the
/// edit is taken by delta, and the answers are those of the world whole. The control: a fact naming no file, such as
/// the host's string cuts were, moves the core and the edit is computed anew.
#[test]
fn a_string_edited_goes_by_delta() {
    if cfg!(debug_assertions) {
        return;
    }
    let planted = std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty());
    let brk = planted.as_deref();
    let d = Dir::new("strings");
    std::fs::create_dir_all(d.0.join("src/lib")).unwrap();
    for (f, t) in [("b", "s"), ("c", "s + 1"), ("d", "s * 2"), ("e", "-s")] {
        d.write(&format!("src/lib/{f}.js"), &format!("export function f(s) {{ return {t}; }}\n"));
    }
    let main = |from: &str, word: &str| d.write("src/main.js", &format!("import {{ f }} from './lib/{from}.js';\nexport function g() {{ return f('{word}'); }}\n"));
    let cli = root().join("domains/cs/software/code/lang/js/scanner/cli.ts");
    let model = "@js".to_string();
    let levels = [("ROFL_VOLUMES", "1".to_string()), ("ROFL_FAN", "3".to_string()), ("ROFL_LEAF", "2".to_string())];
    let whole = [("ROFL_VOLUMES", "0".to_string())];
    let step = |what: &str, delta: bool| -> Result<(), String> {
        let scan = Command::new("node").args(["--experimental-strip-types", &cli.to_string_lossy(), "src", "--out", "f.rofl"]).current_dir(&d.0).output().unwrap();
        ensure(scan.status.success(), || format!("{what}: the scan failed: {}", String::from_utf8_lossy(&scan.stderr)))?;
        let got = rofl_env(BIN, &d, &d.0.join("cache"), &levels, brk, &["ask", "calls[code](A, B)", &model, "f.rofl", "x.rofl"]);
        // (the world whole from nothing: a kept one that cut [ast_oxc] takes a cut file and a rule file edited together
        // wrong, f_a_kept_world_that_cut_takes_an_edit_below_the_cut_beside_a_rule_file_wrong)
        let truth = rofl_env(BIN, &d, &d.0.join(format!("truth-{what}")), &whole, brk, &["ask", "calls[code](A, B)", &model, "f.rofl", "x.rofl"]);
        ensure(got.code == 0 && got.out == truth.out, || format!("{what}: by levels\n{}\nwhole\n{}\n{}", got.out, truth.out, got.err))?;
        ensure(got.err.contains("units settled again") == delta, || format!("{what}: wanted {} by delta: {:?}", if delta { "taken" } else { "not taken" }, got.err))
    };
    let core = |n: u32| d.write("x.rofl", &format!("edb(seen).\nseen({n}).\nseen_twice(X) :- seen(X), seen(X).\n"));
    core(1);
    main("b", "x");
    step("kept", false).and_then(|_| {
        main("b", "y");
        step("a string edited", true)
    }).and_then(|_| {
        main("c", "y");
        step("an import's specifier edited", true)
    }).and_then(|_| {
        core(2);
        main("e", "y");
        step("the control: a fact naming no file moved", false)
    }).unwrap_or_else(|e| panic!("{e}"));
}

/// A LOCAL RENAMED KEEPS ITS IDS (f_a_rename_gives_new_ids_to_every_statement_naming_it): the file scanned again for
/// a kept world is matched to its previous scan and its declaration keeps its id, where a scan from nothing gives it a
/// new one; the answers are a fresh run's but for ids, and a world evaluated from its files after it is still the
/// fresh one, whatever the storeroom holds.
#[test]
fn a_renamed_local_keeps_its_ids() {
    let planted = std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty());
    let brk = planted.as_deref();
    let d = Dir::new("rename");
    std::fs::create_dir_all(d.0.join("src")).unwrap();
    let cli = root().join("domains/cs/software/code/lang/js/scanner/cli.ts");
    d.write("scan.rofl", &format!("edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nscanner(js, \"node --experimental-strip-types {} src\").\nscan_request(js, \"a.js\").\nimports(main, ast_oxc).\ndecl(I) :- node[ast_oxc](I, variable_declarator, _).\nnamed(N) :- node[ast_oxc](I, binding_identifier, _), attr[ast_oxc](I, name, N).\nnamed(N) :- node[ast_oxc](I, identifier_reference, _), attr[ast_oxc](I, name, N).\n", cli.display()));
    let a = |local: &str| d.write("src/a.js", &format!("export function f(s) {{\n  const {local} = s * 2;\n  return {local} + 1;\n}}\n"));
    let files = ["boot.rofl", "scan.rofl"];
    let ask = |q: &str| rofl(&d, brk, &["ask", q, files[0], files[1]]);
    let load = |cache: &Path, q: &str| rofl_in(BIN, &d, cache, brk, &["load", "--ask", q, files[0], files[1]]).out;
    a("d");
    let before = ask("decl(I)");
    a("e");
    let after = ask("decl(I)");
    let cold = d.0.join("cold");
    let check = || -> Result<(), String> {
        ensure(before.code == 0 && after.err.contains("a.js (scanned again)"), || format!("wanted the kept world to scan a.js again: {} {:?} {:?}", before.code, before.err, after.err))?;
        ensure(after.out == before.out, || format!("the declaration's id moved: {:?} -> {:?}", before.out, after.out))?;
        let fresh = load(&cold, "decl(I)");
        ensure(fresh != before.out, || format!("a scan from nothing kept the id too, so the case proves nothing: {fresh:?}"))?;
        ensure(ask("named(N)").out == load(&cold, "named(N)"), || "the names answered from the kept world are not the fresh ones".into())?;
        ensure(load(&d.0.join("cache"), "decl(I)") == fresh, || "a fresh load read the inherited scan of the storeroom".into())
    };
    check().unwrap_or_else(|e| panic!("{e}"));
}

/// A WORLD BY LEVELS (`engine/levels.rs`) answers as the world whole: files of functions that call one another by
/// name, absences asked above the files (`dead`, `leaf`), rules above an absence, recursive ones too (`up`, `rlive`),
/// an absence of what read an absence (`noleaf`), two premises of one layer (`cnl2`), a premise the core states
/// (`sp`), two facts of two files that meet only through a fact of a layer below (`via`), one that any file or a library
/// states (`via2`), facts two rules join at one value with two relations (`aliased` and `adef` beside `resolves`, asked together by `ac`), a
/// premise of a relation nothing concludes until an edit (`marked`). Every rule is fired in the units, and narrow groups make the tree deep.
#[test]
fn a_world_by_levels_answers_as_the_world_whole() {
    let planted = std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty());
    let d = Dir::new("levels");
    let model = "anc(P, C) :- parent(C, P).\nanc(A, C) :- parent(C, P), anc(A, P), parent(P, Q).\nin_fn(F, N) :- anc(F, N), func(F).\n\
        resolves(C, F) :- refers(C, Nm), defines(F, Nm).\ncalls(F, G) :- in_fn(F, C), resolves(C, G).\n\
        reach(F, G) :- calls(F, G).\nreach(F, H) :- reach(F, G), calls(G, H), func(H).\ncalled(G) :- calls(F, G).\ncaller(F) :- calls(F, G).\n\
        dead(F) :- func(F), not called(F).\nleaf(F) :- func(F), not caller(F).\ntoleaf(F, L) :- calls(F, L), leaf(L).\n\
        up(L, F) :- toleaf(F, L).\nup(L, G) :- up(L, F), calls(G, F), func(G).\nhasleaf(F) :- toleaf(F, L).\nlive(F) :- func(F), not dead(F).\n\
        lcalls(F, G) :- calls(F, G), live(G).\nrlive(F, G) :- lcalls(F, G).\nrlive(F, H) :- rlive(F, G), lcalls(G, H), func(H).\n\
        noleaf(F) :- func(F), not hasleaf(F).\ncnl(F, G) :- calls(F, G), noleaf(G).\ncnl2(F, H) :- cnl(F, G), cnl(G, H).\n\
        special(nm_0_0).\nsp(F) :- special(Nm), defines(F, Nm), not dead(F).\n\
        hascnl2(F) :- cnl2(F, H).\nquiet(F) :- func(F), not hascnl2(F).\nqc(F, G) :- quiet(G), calls(F, G).\nqq(F, G) :- quiet(F), qc(F, G).\n\
        nearest nfn(F, X) of edge(F, X) where func(F).\nheld_by(F, X) :- stmt(X), nfn(F, X), not dead(F).\n\
        lcalled(G, F) :- lcalls(F, G).\nvia(F, H) :- lcalls(F, G), calls(G, G2), lcalled(G2, H).\n\
        uses(F, Nm) :- in_fn(F, C), refers(C, Nm), live(F).\ndefd(Nm, H) :- defines(H, Nm), live(H).\n\
        via2(F, H) :- uses(F, Nm), alias(S, Nm, Nm2), defd(Nm2, H).\n\
        aliased(C, S) :- refers(C, Nm), alias(S, Nm, Nm2).\nadef(F, S) :- defines(F, Nm), alias(S, Nm, Nm2).\n\
        ac(C, F) :- resolves(C, F), aliased(C, S), adef(F, S2).\nmk(Nm) :- mark(X, Nm).\nmarked(G) :- defd(Nm, G), mk(Nm).\n";
    let (files, fns, mut seed) = (64usize, 3usize, 7u64);
    let mut rnd = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let mut text = String::new();
    for f in 0..files {
        let node = |k: usize| format!("n{:016x}_{k}", f + 1);
        let mut k = 0;
        for g in 0..fns {
            let fun = node(k);
            k += 1;
            text += &format!("func({fun}).\ndefines({fun}, nm_{f}_{g}).\n");
            let mut stack = vec![fun];
            // (one function long enough for its statements to be solved a run at a time)
            for _ in 0..if f == 2 && g == 0 { 300 } else { 8 } {
                let s = node(k);
                k += 1;
                for _ in 0..rnd(3).min(stack.len() - 1) {
                    stack.pop();
                }
                text += &format!("parent({s}, {p}).\nedge({p}, {s}).\nstmt({s}).\n", p = stack.last().unwrap());
                if stack.len() < 4 {
                    stack.push(s.clone());
                }
                if rnd(6) == 0 {
                    text += &format!("alias({s}, nm_{}_{}, nm_{}_{}).\n", rnd(files), rnd(fns), rnd(files), rnd(fns));
                }
                if rnd(4) == 0 {
                    // (the first file is a library: most of the others call into it; some call far away, so that a
                    // chain of calls crosses the widest groups more than once)
                    let to = if rnd(100) < 60 { f } else if rnd(2) == 0 { 0 } else if rnd(3) == 0 { (f + files / 2 + rnd(3)) % files } else { (f + 1 + rnd(3)).min(files - 1) };
                    text += &format!("refers({s}, nm_{to}_{}).\n", rnd(fns));
                }
            }
        }
    }
    // every relation in a book: a rule of the units names its book
    let booked = |t: &str| {
        let mut out = String::new();
        let mut word = String::new();
        for c in t.chars() {
            if c == '(' && !word.is_empty() {
                out += "[d]";
            }
            if c.is_ascii_alphanumeric() || c == '_' { word.push(c) } else { word.clear() }
            out.push(c);
        }
        out
    };
    d.write("w.rofl", &format!("tree edge(P, C).\n{}", booked(&format!("{model}{text}"))));
    for q in ["qq[d](A, B)", "held_by[d](A, B)", "cnl2[d](A, B)", "rlive[d](A, B)", "up[d](A, B)", "sp[d](A)", "noleaf[d](A)", "reach[d](A, B)", "via[d](A, B)", "via2[d](A, B)", "ac[d](A, B)"] {
        let args = ["ask", q, "boot.rofl", "w.rofl"];
        let whole = rofl_env(BIN, &d, &d.0.join("whole"), &[("ROFL_VOLUMES", "0".to_string())], None, &args);
        let got = rofl_env(BIN, &d, &d.0.join("levels"), &[("ROFL_VOLUMES", "1".to_string()), ("ROFL_FAN", "3".to_string()), ("ROFL_LEAF", "2".to_string())], planted.as_deref(), &args);
        assert!(whole.code == 0 && !whole.out.is_empty(), "{q}: the world whole: {} {:?}", whole.code, whole.err);
        let all_below = got.err.lines().find(|l| l.contains("levels: of ")).is_some_and(|l| {
            let n: Vec<&str> = l.split("levels: of ").nth(1).unwrap().split(' ').collect();
            n[0] == n[2] && !l.contains(" 0 in 0 layers") || q.starts_with("reach") || q.starts_with("ac[")
        });
        assert!(got.code == 0 && sorted(&got.out) == sorted(&whole.out), "{q}: by levels {} lines against {} whole; {:?}", got.out.lines().count(), whole.out.lines().count(), got.err);
        assert!(all_below && !got.err.contains("evaluated whole") && !got.err.contains("panicked"), "{q}: not every rule was fired in the units: {:?}", got.err);
    }
    // the units are kept, each stretch's own facts and firings, and a question asked again is answered from them
    let levels = [("ROFL_VOLUMES", "1".to_string()), ("ROFL_FAN", "3".to_string()), ("ROFL_LEAF", "2".to_string())];
    let again = rofl_env(BIN, &d, &d.0.join("levels"), &levels, planted.as_deref(), &["ask", "qq[d](A, B)", "boot.rofl", "w.rofl"]);
    let whole = rofl_env(BIN, &d, &d.0.join("whole"), &[("ROFL_VOLUMES", "0".to_string())], None, &["ask", "qq[d](A, B)", "boot.rofl", "w.rofl"]);
    assert!(again.err.contains("answered from the kept units") && sorted(&again.out) == sorted(&whole.out), "qq[d](A, B) asked again: {:?} {:?}", again.out.lines().count(), again.err);
    let one = whole.out.lines().next().expect("an answer").replace("A = ", "qq[d](").replace(", B = ", ", ") + ")";
    let why = |cache: &str| rofl_env(BIN, &d, &d.0.join(cache), &levels, planted.as_deref(), &["why", &one, "boot.rofl", "w.rofl"]);
    let (fresh, kept) = (why("why"), why("why"));
    let whole = rofl_env(BIN, &d, &d.0.join("whole"), &[("ROFL_VOLUMES", "0".to_string())], None, &["why", &one, "boot.rofl", "w.rofl"]);
    assert!(whole.out == fresh.out, "why {one}: by levels {:?}\nthe world whole {:?}", fresh.out, whole.out);
    assert!(fresh.code == 0 && kept.err.contains("kept units") && kept.out == fresh.out && fresh.out.lines().count() > 2, "why {one}: from the kept units {:?} {:?}\nfresh {:?}", kept.out, kept.err, fresh.out);
    // AN EDIT OF ONE FILE settles again the units that asked what moved, and the world answers as it does whole: a
    // call taken out of a file, then a function put into another that calls into a third
    let gone = text.lines().find(|l| l.starts_with("refers(n0000000000000006_")).expect("a call in the sixth file").to_string();
    let less = text.replacen(&format!("{gone}\n"), "", 1);
    let n = |k: usize| format!("n{:016x}_{k}", 10);
    let more = format!("{less}func({f}).\ndefines({f}, nm_new).\nparent({s}, {f}).\nedge({f}, {s}).\nstmt({s}).\nrefers({s}, nm_3_0).\nrefers({s}, nm_new).\n", f = n(1000), s = n(1001));
    // (and the first facts of a relation no unit saw a fact of, which name functions of files the edit leaves alone)
    let more = format!("{more}{}", [20, 41].iter().flat_map(|f| (0..fns).map(move |g| format!("mark({}, nm_{f}_{g}).\n", n(1001)))).collect::<String>());
    let before = rofl_env(BIN, &d, &d.0.join("levels"), &levels, planted.as_deref(), &["ask", "marked[d](A)", "boot.rofl", "w.rofl"]);
    assert!(before.code == 0 && before.out.starts_with("(empty)"), "marked[d](A) before a file states a mark: {:?} {:?}", before.out, before.err);
    // (and a call taken out of the library, which most units read)
    let lib_gone = text.lines().find(|l| l.starts_with("refers(n0000000000000001_")).expect("a call in the library").to_string();
    let lib_less = format!("{more}{gone}\n").replacen(&format!("{lib_gone}\n"), "", 1);
    for (name, text) in [("a call gone", &less), ("a function come", &more), ("the call back", &format!("{more}{gone}\n")), ("a call gone from the library", &lib_less)] {
        d.write("w.rofl", &format!("tree edge(P, C).\n{}", booked(&format!("{model}{text}"))));
        for (i, q) in ["qq[d](A, B)", "held_by[d](A, B)", "cnl2[d](A, B)", "rlive[d](A, B)", "up[d](A, B)", "sp[d](A)", "noleaf[d](A)", "reach[d](A, B)", "marked[d](A)"].iter().enumerate() {
            let args = ["ask", q, "boot.rofl", "w.rofl"];
            let whole = rofl_env(BIN, &d, &d.0.join("whole"), &[("ROFL_VOLUMES", "0".to_string())], None, &args);
            let got = rofl_env(BIN, &d, &d.0.join("levels"), &levels, planted.as_deref(), &args);
            assert!(whole.code == 0 && got.code == 0 && sorted(&got.out) == sorted(&whole.out), "{name}, {q}: by levels {} lines against {} whole; {:?}", got.out.lines().count(), whole.out.lines().count(), got.err);
            assert!(*q != "marked[d](A)" || name == "a call gone" || !whole.out.starts_with("(empty)"), "{name}: no function is marked");
            if i == 0 {
                let said = got.err.lines().find(|l| l.contains("units settled again")).unwrap_or_else(|| panic!("{name}: the edit was not taken by the units: {:?}", got.err));
                let nums: Vec<usize> = said.split(' ').filter_map(|w| w.parse().ok()).collect();
                assert!(nums[2] > 0 && (nums[2] * 2 < nums[3] || name.ends_with("library")), "{name}: {said}");
            } else {
                assert!(got.err.contains("units settled again") || got.err.contains("kept units"), "{name}, {q}: neither taken by the units nor answered from them: {:?}", got.err);
            }
        }
        // (and a why after it, through an absence and through the joins, quotes what the world whole quotes)
        for (q, head) in [("noleaf[d](A)", "noleaf[d]("), ("qq[d](A, B)", "qq[d](")] {
            let whole = rofl_env(BIN, &d, &d.0.join("whole"), &[("ROFL_VOLUMES", "0".to_string())], None, &["ask", q, "boot.rofl", "w.rofl"]);
            for line in whole.out.lines().take(3) {
                let fact = format!("{head}{})", line.replace("A = ", "").replace(", B = ", ", "));
                let args = ["why", fact.as_str(), "boot.rofl", "w.rofl"];
                let want = rofl_env(BIN, &d, &d.0.join("whole"), &[("ROFL_VOLUMES", "0".to_string())], None, &args);
                let got = rofl_env(BIN, &d, &d.0.join("levels"), &levels, planted.as_deref(), &args);
                assert!(want.code == 0 && got.out == want.out, "{name}, why {fact}: by levels {:?}\nthe world whole {:?}", got.out, want.out);
            }
        }
    }
}

/// A FACT A CHILD HOLDS, WHICH ITS GROUP CONCLUDED AGAIN THROUGH ITS OWN, STANDS IN THE CHILD AFTER AN EDIT. The first
/// file's unit concludes `p(nm)`; the group meets it with the second file's `link` and concludes `q(nm)`, and from
/// that `p(nm)` again, a firing of a fact of the child's stretch. An edit the answer does not move settles the
/// first file's unit again, and the group, mended, carried that firing waiting on `q(nm)`, which waits on `p(nm)`:
/// neither was put back, and `q` answered nothing (f_a_mended_group_waited_on_a_fact_its_child_holds).
#[test]
fn a_fact_a_child_holds_stands_where_its_group_concluded_it_again() {
    let planted = std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty());
    let d = Dir::new("far-held");
    let world = |v: usize| format!("p[d](N) :- base[d](X, N).\nq[d](N) :- p[d](N), link[d](Y, N).\np[d](N) :- q[d](N).\n\
        base[d](n0000000000000001_1, nm).\nother[d](n0000000000000001_2, {v}).\nlink[d](n0000000000000002_1, nm).\n");
    let levels = [("ROFL_VOLUMES", "1".to_string()), ("ROFL_LEAF", "1".to_string())];
    let args = ["ask", "q[d](A)", "boot.rofl", "w.rofl"];
    for v in [1, 2] {
        d.write("w.rofl", &world(v));
        let got = rofl_env(BIN, &d, &d.0.join("levels"), &levels, planted.as_deref(), &args);
        assert!(got.code == 0 && got.out.trim() == "A = nm", "other = {v}: q[d](A) by levels {:?} {:?}", got.out, got.err);
        assert!(v == 1 || got.err.contains("units settled again"), "the edit was not taken by the units: {:?}", got.err);
    }
}

/// AN ABSENCE BELOW THE CUT IS WALKED IN ITS FILE, THAWED (`Eval::explain_thawed`). A world that cut a book holds its
/// lemmas and not what they were proved from: a `whynot` whose walk reaches a rule of the lower stage reads the
/// file's text again and goes on in it alone. Judged against the same world with nothing cut, text for text: the
/// corpus by levels, asked anew and from the kept units, and the cut world whole. An open question that holds is a
/// table of files read off the units, and a row opens with `--in`.
#[test]
fn an_absence_below_the_cut_is_walked_in_its_file_thawed() {
    let d = Dir::new("thaw");
    let model = "own[fixpointplan](node, 0). own[fixpointplan](child, 0). own[fixpointplan](child, 1). own[fixpointplan](name, 0).\n\
        edb(node). edb(child). edb(name).\n\
        kind(N, K) :- node[raw](N, K).\nedge(P, C) :- child[raw](P, C).\nnamed(N, S) :- name[raw](N, S).\n\
        has_child(P) :- edge(P, _).\nleaf(N) :- kind(N, _), not has_child(N).\n\
        same(A, B) :- named(A, S), named(B, S).\ntwin(A) :- same(A, B), leaf(B).\nlonely(N) :- leaf(N), not twin(N).\n\
        callsite(N, S) :- node[raw](N, call), name[raw](N, S).\n\
        block_kid(C) :- child[raw](P, C), node[raw](P, block), node[raw](C, fn).\n\
        calls(A, B) :- callsite(A, S), named(B, S), kind(B, fn).\n";
    let n = |i: usize| format!("n{i:016x}");
    let mut facts = String::new();
    for i in 0..12 {
        let f = n(i);
        for (k, kind) in [(1, "fn"), (2, "block"), (3, "call"), (4, "call")] {
            facts += &format!("node[raw](\"{f}_{k}\", {kind}).\n");
        }
        facts += &format!("child[raw](\"{f}_1\", \"{f}_2\").\nchild[raw](\"{f}_2\", \"{f}_3\").\nchild[raw](\"{f}_2\", \"{f}_4\").\n");
        let names: &[(usize, &str)] = match i % 4 { 0 => &[(3, "go"), (1, "main")], 1 => &[(4, "go")], 2 => &[(3, "stop")], _ => &[] };
        for (k, s) in names {
            facts += &format!("name[raw](\"{f}_{k}\", \"{s}\").\n");
        }
    }
    d.write("cut.rofl", &format!("cut[fixpointplan](raw).\n{model}"));
    d.write("whole.rofl", model);
    d.write("f.rofl", &facts);
    let levels = [("ROFL_VOLUMES", "1".to_string()), ("ROFL_FAN", "3".to_string()), ("ROFL_LEAF", "2".to_string())];
    let whole = [("ROFL_VOLUMES", "0".to_string())];
    let rel = |q: &str| q.split('(').next().unwrap().to_string();
    let run = |q: &str, more: &[&str], world: &str, cache: &str, env: &[(&str, String)]| {
        let args: Vec<&str> = ["whynot", "--all", q].iter().chain(more).chain(&["boot.rofl", world, "f.rofl"]).copied().collect();
        rofl_env(BIN, &d, &d.0.join(format!("{cache}-{}", rel(q))), env, None, &args)
    };
    let (mut below, mut absent, mut fewer) = (0, 0, 0);
    for i in [0, 1, 3, 6] {
        for k in 1..5 {
            let x = format!("\"{}_{k}\"", n(i));
            for q in [format!("callsite({x}, S)"), format!("block_kid({x})"), format!("calls({x}, B)"), format!("lonely({x})"), format!("leaf({x})"), format!("twin({x})")] {
                let truth = run(&q, &[], "whole.rofl", "truth", &whole);
                assert_eq!(truth.code, 0, "{q}: {}", truth.err);
                if truth.out.contains("nothing to demonstrate") {
                    continue;
                }
                absent += 1;
                below += truth.out.contains("[raw]") as usize;
                let (anew, kept, cut) = (run(&q, &[], "cut.rofl", "levels", &levels), run(&q, &[], "cut.rofl", "levels", &levels), run(&q, &[], "cut.rofl", "cut", &whole));
                assert!(anew.out == truth.out, "{q} by levels:\n{}\nthe world with nothing cut:\n{}\n{}", anew.out, truth.out, anew.err);
                assert!(kept.out == truth.out && kept.err.contains("answered from the kept units"), "{q} from the kept units:\n{}\n{}", kept.out, kept.err);
                // a question bound to a node reads the units that may hold it, not every unit
                let read: Vec<usize> = kept.err.split("reading ").nth(1).and_then(|r| r.split(" stretches").next()).map(|r| r.split(" of their ").filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
                assert!(read.len() == 2 && read[0] <= read[1], "{q} from the kept units says what it read: {}", kept.err);
                fewer += (read[0] < read[1]) as usize;
                assert!(cut.out == truth.out, "{q} in the cut world whole:\n{}\nthe world with nothing cut:\n{}", cut.out, truth.out);
            }
        }
    }
    assert!(absent > 40 && below > 20, "the corpus asks too little below the cut: {below} of {absent} absences");
    // a question bound to a node reads the units that may hold it, not every unit, unless what it reads joins by a
    // value of every file (`twin` reads `same`, a name of any file)
    assert!(fewer * 2 > absent, "a bound question read every unit: {fewer} of {absent} read fewer");
    // a failure of the lower stage that names no file is said, not walked over the lemmas
    let q = format!("calls(A, \"{}_1\")", n(0));
    let open = run(&q, &[], "cut.rofl", "levels", &levels);
    assert!(open.out.contains("which this world cut; it names no one file"), "{q}:\n{}", open.out);
    // an open question that holds: the files and how many answers each holds, off the units
    let table = run("twin(A)", &[], "cut.rofl", "levels", &levels);
    assert!(table.out.contains("holds: 9 answers in 9 of 12 files") && table.out.contains("none in 3 files:") && table.out.contains(&format!("{}  0", n(3))), "the table of files:\n{}\n{}", table.out, table.err);
    // and a row opened: the question in that file alone, as the world with nothing cut answers it there
    for q in ["twin(A)", "calls(A, B)", "block_kid(A)", "callsite(A, S)", "lonely(A)"] {
        for i in [0, 3] {
            let file = n(i);
            let truth = run(q, &["--in", &file], "whole.rofl", "truth", &whole);
            let row = run(q, &["--in", &file], "cut.rofl", "levels", &levels);
            assert!(truth.code == 0 && truth.out.contains(&format!(" in {file}:")), "{q} in {file}: {} {}", truth.out, truth.err);
            assert!(row.out == truth.out, "{q} in {file} by levels:\n{}\nthe world with nothing cut:\n{}\n{}", row.out, truth.out, row.err);
        }
    }
}

/// WHY OF A COUNT BY LEVELS is the world whole's: the count is the reader's unit's, its cells are read there and its
/// members' firings, written in the files' units, cite rows of a tree by those units' keys.
#[test]
fn why_of_a_count_by_levels_answers_as_the_world_whole() {
    let d = Dir::new("levels_count");
    let mut w = String::from("tree edge(P, C).\nnearest nfn[d](F, X) of edge[d](F, X) where func[d](F).\n\
        m[d](X) :- stmt[d](X), nfn[d](F, X).\nm[d](X) :- stmt[d](X), deep[d](X).\ndeep[d](X) :- far[d](X, Y), deep[d](Y).\n\
        deep[d](X) :- seed[d](X).\nn[d](F, N) :- func[d](F), N is count(X : m[d](X), nfn[d](F, X)).\n");
    for f in 1..=24u64 {
        let node = |k: u64| format!("n{f:016x}_{k}");
        for g in 0..3 {
            let fun = node(g * 11);
            w += &format!("func[d]({fun}).\n");
            for i in 1..=10 {
                // (a statement is under the function or one deeper, and reached two ways: its nearest and a chain)
                let (s, p) = (node(g * 11 + i), if i % 3 == 0 { node(g * 11 + i - 1) } else { fun.clone() });
                w += &format!("edge[d]({p}, {s}).\nstmt[d]({s}).\n");
                w += &if i == 1 { format!("seed[d]({s}).\n") } else { format!("far[d]({s}, {}).\n", node(g * 11 + i - 1)) };
            }
        }
    }
    d.write("w.rofl", &w);
    let levels = [("ROFL_VOLUMES", "1".to_string()), ("ROFL_FAN", "3".to_string()), ("ROFL_LEAF", "2".to_string())];
    let whole = [("ROFL_VOLUMES", "0".to_string())];
    let ask = rofl_env(BIN, &d, &d.0.join("whole"), &whole, None, &["ask", "n[d](F, N)", "boot.rofl", "w.rofl"]);
    let line = ask.out.lines().find(|l| l.contains("_11,")).expect("a count").to_string();
    let fact = format!("n[d]({})", line.replace("F = ", "").replace(", N = ", ", "));
    let args = ["why", "--all", fact.as_str(), "boot.rofl", "w.rofl"];
    let want = rofl_env(BIN, &d, &d.0.join("whole"), &whole, None, &args);
    assert!(want.code == 0 && want.out.contains("[aggregate"), "why {fact} whole: {:?} {:?}", want.out, want.err);
    for run in ["fresh", "from the kept units"] {
        let got = rofl_env(BIN, &d, &d.0.join("levels"), &levels, None, &args);
        assert!(got.code == 0 && got.out == want.out, "why {fact} by levels, {run}: {:?}\nthe world whole {:?}\n{:?}", got.out, want.out, got.err);
        assert!(got.err.contains(if run == "fresh" { "settled by levels" } else { "kept units" }), "{run}: {:?}", got.err);
    }
}

#[test]
fn a_kept_world_answers_and_refuses_as_docs_cli_says() {
    // a fault planted by scripts/agg_breaks.ts reaches every binary a case runs
    let planted = std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty());
    let bad: Vec<String> = CASES.iter().filter_map(|(name, f)| f(planted.as_deref()).err().map(|e| format!("{name}: {e}"))).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

