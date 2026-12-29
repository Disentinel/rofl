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

/// The lock of the directory the verbs keep their worlds in, which a world written behind its answer holds; `wait`,
/// until it is free; whether it was.
fn free_lock(cache: &Path, wait: bool) -> bool {
    use std::os::fd::AsRawFd;
    let Ok(f) = std::fs::File::open(cache.join("rofl/worlds/keeping.lock")) else { return true };
    // SAFETY: a descriptor of an open file
    unsafe { libc::flock(f.as_raw_fd(), if wait { libc::LOCK_SH } else { libc::LOCK_SH | libc::LOCK_NB }) == 0 }
}

/// The kept worlds the question verbs keep by themselves under `cache`, each by its file's identity, once written.
fn implicit(cache: &Path) -> Vec<(PathBuf, u64)> {
    use std::os::unix::fs::MetadataExt;
    free_lock(cache, true);
    let Ok(rd) = std::fs::read_dir(cache.join("rofl/worlds")) else { return Vec::new() };
    let mut v: Vec<(PathBuf, u64)> = rd.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "vol" || x == "mesh")).map(|e| (e.path(), e.metadata().unwrap().ino())).collect();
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
    // (a part is checked when a question reads it: the name is changed where the values are, after the note)
    let note_end = 24 + (u64::from_le_bytes(whole[16..24].try_into().unwrap()) as usize).div_ceil(8) * 8;
    let at = note_end + whole[note_end..].windows(5).position(|x| x == b"zebra").expect("the name zebra in the volume");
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
    ensure(got.out == want.out && got.code == want.code && !got.err.contains("took "), || format!("traded: {} {:?}", got.code, got.err))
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
        // (an edited file of facts leaves the world live: the edit after it is taken there)
        ensure(fresh.code == 0 && got.out == fresh.out && ["took 1 file by delta", "to stay live", "the live world took"].iter().any(|s| got.err.contains(s)), || format!("{ov:?}: wanted {:?} by delta, got {:?} {:?}", fresh.out, got.out, got.err))?;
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

/// Files edited or named otherwise that change no fact: the world is kept again under what it is now, and the question
/// after that is answered from it, nothing evaluated.
fn an_edit_of_no_fact_is_kept_again(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("no-fact");
    d.write("more.rofl", RULES);
    let ask = |files: &[&str]| rofl(&d, brk, &[&["ask", "reaches(a, X)", "boot.rofl"], files].concat());
    answered(&ask(&["rules.rofl"]), "X = zebra", "kept")?;
    d.append("boot.rofl", "-- said, and nothing in it\n");
    for files in [["rules.rofl"], ["more.rofl"]] {
        answered(&ask(&files), "X = zebra", "no fact changed")?;
        let again = ask(&files);
        ensure(said_kept(&again.err), || format!("{files:?}, asked again: {:?} {:?}", again.out, again.err))?;
    }
    Ok(())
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
    ensure(second.out == first.out && second.code == 0 && said_kept(&second.err) && implicit(&cache) == kept,
        || format!("second run, wanted the kept world as it was: {} {:?} {:?}, kept {:?} then {kept:?}", second.code, second.out, second.err, implicit(&cache)))?;
    d.append("rules.rofl", "calls(zebra, yak).\n");
    let third = ask(brk);
    // (the old engine's volume takes the file by delta and is kept again; mesh's rows are stale, the live world takes it)
    let by_delta = third.err.contains("took 1 file by delta: rules.rofl") && implicit(&cache) != kept;
    let live = third.err.contains("rules.rofl changed since it was kept") && third.err.contains("to stay live");
    ensure(third.code == 0 && third.out.contains("X = yak") && (by_delta || live),
        || format!("after an edit: {} {:?} {:?}", third.code, third.out, third.err))?;
    let fourth = ask(brk);
    ensure(fourth.out == third.out && said_kept(&fourth.err), || format!("after the edit, again: {:?} {:?}", fourth.out, fourth.err))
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

/// A question given a time stops at it: a partial answer that says the clock (exit 5), and no world kept from the cut.
fn a_time_budget_cuts_a_question(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("clock");
    let chain: String = (0..4000).map(|i| format!("edge(n{i}, n{}).\n", i + 1)).collect();
    d.write("long.rofl", &format!("{chain}reach(X, Y) :- edge(X, Y).\nreach(X, Z) :- reach(X, Y), edge(Y, Z).\n"));
    let t0 = std::time::Instant::now();
    let r = rofl(&d, brk, &["ask", "reach(n0, n4000)", "--budget", "1s", "long.rofl"]);
    let took = t0.elapsed().as_secs();
    ensure(r.code == 5 && r.out.contains("[partial: the clock wall of 1 s"), || format!("after {took} s: {} {:?} {:?}", r.code, r.out, r.err))?;
    let worlds = d.0.join("cache/rofl/worlds");
    let kept = std::fs::read_dir(&worlds).map(|rd| rd.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".mesh")).count()).unwrap_or(0);
    ensure(kept == 0, || format!("{kept} worlds kept from a cut"))
}

/// The time is given to the run once, a rule come or a fact come that the kept or the live world would take by delta
/// included; and once it is out again, the world answers as before.
fn a_time_budget_cuts_a_delta(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("clock-delta");
    let chain: String = (0..4000).map(|i| format!("edge(n{i}, n{}).\n", i + 1)).collect();
    d.write("long.rofl", &format!("edb(on).\nsealed(provenance).\n{chain}reach(X, Y) :- edge(X, Y).\n"));
    let more = "reach(X, Z) :- on(yes), reach(X, Y), edge(Y, Z).\n";
    let ask = |t: &[&str]| rofl(&d, brk, &[&["ask", "reach(n0, X)"], t, &["long.rofl", "more.rofl"]].concat());
    let cut = |said: &str, r: Ran| ensure(r.code == 5 && r.out.contains("[partial: the clock wall of 1 s"), || format!("{said}: {} {:?} {:?}", r.code, r.out, r.err));
    let whole = |said: &str, r: Ran| ensure(r.code == 0 && r.out.trim() == "X = n1", || format!("{said}: {} {:?} {:?}", r.code, r.out, r.err));
    d.write("more.rofl", "on(no).\n");
    whole("the world", ask(&[]))?;
    d.write("more.rofl", &format!("on(yes).\n{more}"));
    cut("a rule come", ask(&["--budget", "1s"]))?;
    d.write("more.rofl", &format!("on(no).\n{more}"));
    whole("the rule idle", ask(&[]))?;
    d.write("more.rofl", &format!("on(no).\non(so).\n{more}"));
    whole("the world left live", ask(&[]))?;
    d.write("more.rofl", &format!("on(yes).\n{more}"));
    cut("a fact come to the live world", ask(&["--budget", "1s"]))?;
    d.write("more.rofl", &format!("on(no).\n{more}"));
    whole("the fact gone", ask(&[]))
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
    ensure(r.code == 0 && r.out.contains("X = yak") && said_kept(&r.err) && implicit(&cache) == kept, || format!("rofl load: {} {:?} {:?}", r.code, r.out, r.err))?;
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

/// Every file in the directory the verbs keep their worlds in, with its size, its lock left out.
fn files_in(cache: &Path) -> Vec<(String, u64)> {
    let Ok(rd) = std::fs::read_dir(cache.join("rofl/worlds")) else { return Vec::new() };
    let mut v: Vec<(String, u64)> = rd.flatten().filter(|e| e.file_name() != "keeping.lock").map(|e| (e.file_name().to_string_lossy().into_owned(), e.metadata().map_or(0, |m| m.len()))).collect();
    v.sort();
    v
}

/// Cold runs of one question at once each write under a name of their own: all answer alike and quietly, one world
/// is kept and nothing else is left, and the next run is answered from it. The first evaluates it, the rest wait for that.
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
        while !hs.iter().all(|h| h.is_finished()) || !free_lock(&cache, false) {
            temps.extend(files_in(&cache).into_iter().map(|f| f.0).filter(|n| n.ends_with(".part")));
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        (temps, hs.into_iter().map(|h| h.join().unwrap()).collect())
    });
    // (mesh's rows are written under `<world>.<pid>.part`)
    let own = |n: &String| n.trim_end_matches(".part").rsplit_once('.').is_some_and(|(new, pid)| new.ends_with(&format!(".{pid}.new")) || (new.ends_with(".mesh") && pid.parse::<u32>().is_ok()));
    ensure(!temps.is_empty() && temps.iter().all(own), || format!("the writers wrote under {temps:?}, not each under its own name"))?;
    for r in &runs {
        ensure(r.code == 0 && r.out == runs[0].out && (said_kept(&r.err) || r.err.contains("nothing evaluated")), || format!("a cold run among eight: {} {:?} {:?}", r.code, r.out, r.err))?;
    }
    free_lock(&cache, true);
    let left = files_in(&cache);
    ensure(left.len() == 1 && (left[0].0.ends_with(".vol") || left[0].0.ends_with(".mesh")), || format!("eight cold runs left {left:?}"))?;
    let kept = implicit(&cache);
    let next = rofl(&d, brk, &["ask", "reaches(a, X)", "boot.rofl", "rules.rofl"]);
    ensure(next.out == runs[0].out && said_kept(&next.err) && implicit(&cache) == kept, || format!("the run after: {:?} {:?}", next.out, next.err))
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
    free_lock(&cache, true);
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
    let mut gone_rules = 0;
    for step in 0..40 {
        let i = below(4) as usize;
        held[i] = match (&held[i], below(4)) {
            (Some(_), 0) => None,
            _ => Some(text(&mut below)),
        };
        let err = ask(&held, step)?;
        gone_rules += (err.contains(" rule out") || err.contains(" rules out")) as usize;
    }
    // and once for certain, whichever kept world the random steps left beside
    held[0] = Some(format!("edge(a, d).\n{}", RULE[3]));
    ask(&held, 40)?;
    held[0] = None;
    let e = ask(&held, 41)?;
    gone_rules += (e.contains(" rule out") || e.contains(" rules out")) as usize;
    // a file of many facts rewritten again and again leaves its old records dead: they are let go on the way
    for round in 0..4 {
        held[0] = Some((0..300).map(|k| format!("edge(p{round}_{k}, q{k}).\n")).collect());
        let e = ask(&held, 42 + round)?;
        ensure(round == 0 || brk.is_some() || e.contains("by delta") || e.contains("live"), || format!("round {round} was not taken by delta: {e}"))?;
    }
    ensure(gone_rules > 0 || brk.is_some(), || "no step took a rule out by delta".into())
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
        std::fs::read_dir(&worlds).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.ends_with(".vol") && !n.ends_with(".mesh") && n != "keeping.lock").collect()).unwrap_or_default()
    };
    // a writer, by the process named in what it writes (`<world>.<pid>.new.<pid>.part`): the run, or the child it left
    let writer = |n: &str| n.split_once(".vol.").or_else(|| n.split_once(".mesh.")).and_then(|(_, r)| r.split('.').next()?.parse::<i32>().ok());
    let kill = |n: &str| if let Some(pid) = writer(n) {
        // SAFETY: a signal to a process of this test's, then signal 0 until it is gone
        unsafe {
            libc::kill(pid, libc::SIGKILL);
            // (the writer may be the run itself, a child of this test's: reaped here, or it stays a zombie)
            while libc::waitpid(pid, std::ptr::null_mut(), libc::WNOHANG) != pid && libc::kill(pid, 0) == 0 {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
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
        loop {
            // a writer still alive: one killed before is what the next writer is to sweep, not to be killed again
            // SAFETY: signal 0 only asks whether the process is there
            if let Some(n) = temps().into_iter().find(|n| n.ends_with(".part") && writer(n).is_some_and(|p| unsafe { libc::kill(p, 0) } == 0)) {
                kill(&n);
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
            if (child.try_wait().ok().flatten().is_some() && free_lock(&d.0.join("cache"), false)) || t0.elapsed().as_secs() > 60 {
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
    free_lock(&d.0.join("cache"), true);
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
            if let Some(n) = temps().first() { kill(n); let _ = child.kill(); let _ = child.wait(); break; }
            if child.try_wait().ok().flatten().is_some() && free_lock(&d.0.join("cache"), false) { break; }
            std::thread::sleep(std::time::Duration::from_micros(200));
        }
    }
    let cap = (vols + all(&worlds)) / 2 + 1;
    let gb = format!("{}", cap as f64 / (1u64 << 30) as f64);
    let r = rofl_env(BIN, &d, &d.0.join("cache"), &[("ROFL_CACHE_GB", gb)], brk, &["ask", "reach(n1, X)", "--budget", "300000199", "big.rofl"]);
    // the world may stop at the disk wall under this cap (w_disk_wall): what is asked of it is that the cap holds
    ensure(r.code == 0 || r.code == 5, || format!("the run under the cap: {} {:?}", r.code, r.err))?;
    free_lock(&d.0.join("cache"), true);
    ensure(all(&worlds) <= cap, || format!("the cache holds {} over a cap of {cap}: {:?}", all(&worlds), temps()))
}

/// The disk cap holds the world kept, never its answers (mesh evaluates in memory and keeps its world whole at the
/// end): a world past the cap is answered whole, said not kept, and nothing is left under the cache; a larger cap keeps
/// it, and the run after answers from it.
fn the_disk_cap_holds_the_kept_world_not_its_answers(brk: Option<&str>) -> Result<(), String> {
    let d = Dir::new("implicit-disk");
    let edges: String = (1..200).map(|i| format!("e(n{i}, n{}).\n", i + 1)).collect();
    d.write("chain.rofl", &format!("edb(e).\n{edges}start(X) :- e(X, _).\ndist(X, X, 0) :- start(X).\ndist(X, Z, M) :- dist(X, Y, N), e(Y, Z), M = N + 1.\n"));
    let ask = |cache: &str, env: &[(&str, String)]| rofl_env(BIN, &d, &d.0.join(cache), env, brk, &["ask", "dist(n1, X, N)", "boot.rofl", "chain.rofl"]);
    let whole = ask("whole", &[]);
    // (each world is kept behind its answer: the listing waits for the writer)
    free_lock(&d.0.join("whole"), true);
    let size = files_in(&d.0.join("whole")).first().map(|k| k.1).ok_or("the whole world was not kept")?;
    let cap = size / 2;
    let gb = vec![("ROFL_CACHE_GB", format!("{}", cap as f64 / (1u64 << 30) as f64))];
    let cut = ask("cache", &gb);
    free_lock(&d.0.join("cache"), true);
    let kept = files_in(&d.0.join("cache"));
    ensure(cut.code == 0 && cut.out == whole.out && cut.err.contains("the world is not kept") && kept.is_empty() && whole.out.contains("X = n200"),
        || format!("a cap of half the world: {} {:?}, kept {kept:?} under {cap}", cut.code, cut.err))?;
    let on = ask("cache", &[]);
    free_lock(&d.0.join("cache"), true);
    ensure(on.code == 0 && on.out == whole.out && files_in(&d.0.join("cache")).len() == 1, || format!("a larger cap: {} {:?}", on.code, on.err))?;
    let after = ask("cache", &[]);
    ensure(after.code == 0 && after.out == whole.out && said_kept(&after.err), || format!("the run after: {} {:?}", after.code, after.err))
}

/// A world that cuts a book, kept for one question, answers a wider one as fresh: what the grown cone needs below the
/// cut is not lost with the book.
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
    ensure(got.code == want.code && got.out == want.out,
        || format!("lonely after leaf: fresh {:?}, from the world kept for leaf {} {:?} {:?}", want.out, got.code, got.out, got.err))?;
    let again = run(&rofl, "leaf(N)");
    ensure(again.code == 0 && again.out.contains("N = c0"), || format!("leaf again: {} {:?} {:?}", again.code, again.out, again.err))?;
    // a lemma that nothing above read was dropped with the book: a rule above that comes to read it takes it again too
    d.append("cut.rofl", "top(P) :- node[raw](P, fn), edge(P, _).\nparent(P) :- edge(P, _).\n");
    run(&rofl, "top(N)");
    let (want, got) = (run(&fresh, "parent(N)"), run(&rofl, "parent(N)"));
    ensure(want.code == 0 && want.out.contains("N = p0") && got.code == 0 && got.out == want.out,
        || format!("parent after top: fresh {:?}, from the world kept for top {} {:?} {:?}", want.out, got.code, got.out, got.err))
}

type Case = fn(Option<&str>) -> Result<(), String>;

const CASES: [(&str, Case); 35] = [
    ("a_time_budget_cuts_a_question", a_time_budget_cuts_a_question),
    ("a_time_budget_cuts_a_delta", a_time_budget_cuts_a_delta),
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
    ("the_disk_cap_holds_the_kept_world_not_its_answers", the_disk_cap_holds_the_kept_world_not_its_answers),
    ("a_far_world_is_no_base", a_far_world_is_no_base),
    ("a_traded_facts_file_is_no_base", a_traded_facts_file_is_no_base),
    ("a_nearest_moved_goes_by_delta", a_nearest_moved_goes_by_delta),
    ("a_cut_world_takes_a_file_read_above_the_cut", a_cut_world_takes_a_file_read_above_the_cut),
    ("a_nearest_row_gone_and_back_goes_by_delta", a_nearest_row_gone_and_back_goes_by_delta),
    ("an_edit_of_no_fact_is_kept_again", an_edit_of_no_fact_is_kept_again),
    ("a_cone_grown_below_the_cut_takes_its_lemmas_again", a_cone_grown_below_the_cut_takes_its_lemmas_again),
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

/// JS SOURCES BY DELTA: a world that scans its JS (the scanner of domains/cs/software/code/js/scanner/cli.ts, the model of @js) kept
/// by a question, and its sources edited. Each step's answer and state are those of a run that keeps nothing of an earlier
/// one, but for the ids of nodes kept from a file's previous scan. (The JS model in a debug build is too slow for a test:
/// optimised builds only.)
struct JsSources {
    d: Dir,
    brk: Option<String>,
}

const JS_ASK: [&str; 5] = ["ask", "calls(A, B)", "--state", "@js", "scan.rofl"];

impl JsSources {
    fn new(name: &str) -> JsSources {
        let d = Dir::new(name);
        std::fs::create_dir_all(d.0.join("src/lib")).unwrap();
        for f in ["main.js", "lib/greet.js", "lib/shout.js", "lib/unused.js"] {
            std::fs::copy(root().join("examples/scan/src").join(f), d.0.join("src").join(f)).unwrap();
        }
        let cli = root().join("domains/cs/software/code/js/scanner/cli.ts");
        // (asked for at once: a file found by the import of another is one more evaluation of the model in every run)
        d.write("scan.rofl", &format!("edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nscanner(js, \"node --experimental-strip-types {} src\").\nscan_request(js, \"main.js\").\nscan_request(js, \"lib/greet.js\").\nscan_request(js, \"lib/shout.js\").\nscan_request(js, F) :- depends[code](_, F).\n", cli.display()));
        JsSources { d, brk: std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty()) }
    }

    fn ask(&self) -> Ran {
        rofl(&self.d, self.brk.as_deref(), &JS_ASK)
    }

    fn same(&self, what: &str, got: &Ran, truth: &[&str]) {
        let fresh = fresh(&self.d, self.brk.as_deref(), truth);
        assert!(got.code == fresh.code && but_ids(&got.out) == but_ids(&fresh.out), "{what}: from the kept world {} lines, fresh {} lines, exit {} and {}; {:?}", got.out.lines().count(), fresh.out.lines().count(), got.code, fresh.code, got.err);
    }

    fn edited(&self, what: &str, took: &str) {
        let got = self.ask();
        self.same(what, &got, &JS_ASK);
        assert!(got.err.contains("by delta") && got.err.contains(took), "{what}: wanted a delta taking {took:?}, got {:?}", got.err);
    }
}

/// An edit of one source scans that file again alone and the world takes it by delta. The question that keeps the world
/// answers as `rofl load` does, so an `ask` from an empty cache stands for it at every other step, at half its time.
#[test]
fn js_sources_edited_go_by_delta() {
    if cfg!(debug_assertions) {
        return;
    }
    let w = JsSources::new("js-sources");
    w.same("kept", &w.ask(), &["load", "--ask", "calls(A, B)", "--state", "@js", "scan.rofl"]);
    w.d.append("src/lib/shout.js", "export function whisper(s) { return s.toLowerCase(); }\n");
    w.edited("shout.js edited", "lib/shout.js");
}

/// An import added asks for a file no scan had, scanned and taken; the import taken away again lets that scan go.
#[test]
fn js_sources_imports_come_and_go_by_delta() {
    if cfg!(debug_assertions) {
        return;
    }
    let w = JsSources::new("js-imports");
    w.ask();
    w.d.write("src/lib/unused.js", "export function quiet(s) { return `${s}`.trim(); }\n");
    w.d.write("src/lib/greet.js", "import { shout } from './shout.js';\nimport { quiet } from './unused.js';\nexport function greet(name) { return quiet(shout(`hello ${name}`)); }\n");
    w.edited("an import of unused.js added", "lib/greet.js");
    std::fs::copy(root().join("examples/scan/src/lib/greet.js"), w.d.0.join("src/lib/greet.js")).unwrap();
    w.edited("the import taken away", "lib/greet.js");
}

/// A link to nothing among the sources is named with why, beside the files refused, and the rest is scanned as without it;
/// the world of that scan is kept and answers again.
#[cfg(unix)]
#[test]
fn a_dead_link_is_refused_and_the_rest_scanned() {
    let d = Dir::new("dead-link");
    std::fs::create_dir_all(d.0.join("src/node_modules/@gone")).unwrap();
    d.write("src/a.js", "import { f } from './b.js';\nexport function g() { return f(); }\n");
    d.write("src/b.js", "export function f() { return 1; }\n");
    let cli = root().join("domains/cs/software/code/js/scanner/cli.ts");
    let scan = |out: &str| {
        let o = Command::new("node").args(["--experimental-strip-types", &cli.to_string_lossy(), "src", "--out", out]).current_dir(&d.0).output().unwrap();
        (o.status.code(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let facts = |f: &str| std::fs::read_to_string(d.0.join(f)).unwrap().lines().filter(|l| !l.starts_with("-- reads: ")).map(str::to_string).collect::<std::collections::BTreeSet<_>>();
    let (code, err) = scan("whole.rofl");
    assert!(code == Some(0), "{err}");
    std::os::unix::fs::symlink("nowhere.js", d.0.join("src/x.js")).unwrap();
    std::os::unix::fs::symlink("nowhere", d.0.join("src/node_modules/@dead")).unwrap();
    let (code, err) = scan("f.rofl");
    assert!(code == Some(2) && err.contains("x.js: refused, it cannot be read: No such file"), "{code:?} {err}");
    let (whole, with) = (facts("whole.rofl"), facts("f.rofl"));
    let tree = |s: &std::collections::BTreeSet<String>| s.iter().filter(|l| l.starts_with("R ") && l.contains("ast_oxc") && !l.contains("parse_error")).cloned().collect::<Vec<_>>();
    assert!(!tree(&whole).is_empty() && tree(&whole) == tree(&with) && with.iter().any(|l| l.contains("parse_error")), "{with:?}");
    if cfg!(debug_assertions) {
        return;
    }
    let ask = |f: &str| rofl(&d, None, &["ask", "calls[code](A, B)", "@js", f]);
    let (first, again, truth) = (ask("f.rofl"), ask("f.rofl"), ask("whole.rofl"));
    assert!(truth.code == 0 && truth.out.lines().count() > 0 && first.out == truth.out && again.out == truth.out, "{} {} | {} {}", first.out, first.err, again.err, truth.out);
    assert!(said_kept(&again.err), "{}", again.err);
}

/// Every scanner of a person's code goes on past what it cannot read: a link to nothing, a folder shut (where the user
/// is held to it), and bytes that are no text where it needs text. Each is named on stderr and in the output, the exit is 2,
/// and the facts are those of the folder without them; a world that scans it has them too, and says what it lacks
/// each time it is asked.
#[cfg(unix)]
#[test]
fn every_scanner_names_what_it_cannot_read_and_scans_the_rest() {
    use std::os::unix::fs::PermissionsExt;
    let at = root().join("domains/cs/software/code");
    for (scanner, lib, ext, text, file) in [
        ("js/scanner/oxc_scan", "js", "js", true, "file[ast_oxc](R, F)"),
        ("rust/scanner/rs_tree", "rust", "rs", true, "file[ast_rs](R, F)"),
        ("graph/scanner/ts_tree", "graph", "py", false, "file[ast_ts](R, F, L)"),
    ] {
        let bin = at.join(scanner).join("target/release").join(scanner.rsplit('/').next().unwrap());
        // (as it is written now: a binary left from before would be tried in its stead)
        let built = Command::new("cargo").args(["build", "--release", "--quiet"]).current_dir(at.join(scanner)).env_remove("CARGO_TARGET_DIR").output().unwrap();
        assert!(built.status.success(), "{scanner}: {}", String::from_utf8_lossy(&built.stderr));
        let d = Dir::new(&format!("unread-{lib}"));
        let src = d.0.join("src");
        std::fs::create_dir_all(&src).unwrap();
        d.write(&format!("src/a.{ext}"), if ext == "py" { "def f(): pass\n" } else if ext == "rs" { "fn f() {}\n" } else { "function f() {}\n" });
        let scan = || {
            let o = Command::new(&bin).arg("src").current_dir(&d.0).output().unwrap();
            let out = String::from_utf8_lossy(&o.stdout).into_owned();
            let facts: Vec<String> = out.lines().filter(|l| !l.starts_with("-- ") && !l.starts_with("parse_error")).map(str::to_string).collect();
            (o.status.code(), facts, out, String::from_utf8_lossy(&o.stderr).into_owned())
        };
        let whole = scan();
        assert!(whole.0 == Some(0) && !whole.1.is_empty() && !whole.2.contains("-- refused: "), "{scanner}: {whole:?}");
        std::os::unix::fs::symlink("nowhere", src.join(format!("dead.{ext}"))).unwrap();
        let mut names = vec![format!("dead.{ext}")];
        if text {
            std::fs::write(src.join(format!("bytes.{ext}")), b"//\xff\n").unwrap();
            names.push(format!("bytes.{ext}"));
        }
        let shut = src.join("shut");
        std::fs::create_dir(&shut).unwrap();
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).unwrap();
        // (root reads it all the same)
        if std::fs::read_dir(&shut).is_err() {
            names.push("shut".into());
        }
        let part = scan();
        assert!(part.0 == Some(2) && part.1 == whole.1, "{scanner}: {part:?}, wanted {whole:?}");
        for n in &names {
            assert!(part.3.contains(&format!("{n}: refused, it cannot be read")) && part.2.contains(&format!("-- refused: {n}: ")), "{scanner} does not name {n}: {part:?}");
        }
        // the world that runs the scanner itself: its facts, not a scan failed; said again from the kept world
        d.write("w.rofl", &format!("edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nscanner({lib}, \"{}\").\nscan_request({lib}, \"src\").\n", bin.display()));
        for time in ["computed", "kept"] {
            let r = rofl(&d, None, &["ask", file, "boot.rofl", "w.rofl"]);
            assert!(r.code == 0 && r.out.contains(&format!("a.{ext}")) && names.iter().all(|n| r.err.contains(&format!("{n}: "))) && r.err.contains("not scanned under"), "{scanner}, {time}: {} {} {}", r.code, r.out, r.err);
            assert!(r.err.contains("answered from the kept world") == (time == "kept"), "{scanner}, {time}: {}", r.err);
        }
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// A file edited into one the engine refuses is refused as it is with nothing kept: the exit 2, the file and why, in the
/// same words, and no row; where the world was kept, where it is live, and for a question of what the file does not touch.
#[test]
fn a_file_refused_is_refused_by_a_kept_world_too() {
    let was = [("f.rofl", "e(a, b).\ne(b, c).\nlattice lt(K, min V).\nlt(X, 1) :- e(X, Y).\np(X, Y) :- e(X, Y).\n"), ("r.rofl", "p(Y, X) :- e(X, Y).\n"), ("d.rofl", "e(k, l).\n")];
    let bad = [("q(X) :- e(X, Y), not e(Z, X).\n", "Z appears nowhere but inside"), ("q(X :- e(X, Y).\n", "line "), ("e(X, b).\n", "refused"), ("q(X) :- not q(X), e(X, Y).\n", "can be settled first"), ("lt(a, 3).\n", "is a lattice")];
    let d = Dir::new("refused-kept");
    let said = |r: &Ran| (r.code, r.out.clone(), r.err.lines().skip_while(|l| !l.contains("refused:")).map(str::to_string).collect::<Vec<_>>());
    for (n, (text, why)) in bad.iter().enumerate() {
        for f in ["r.rofl", "d.rofl"] {
            for live in [false, true] {
                was.iter().for_each(|(f, t)| d.write(f, t));
                let cache = d.0.join(format!("c-{n}-{f}-{live}"));
                let ask = |q: &str| rofl_in(BIN, &d, &cache, None, &["ask", q, "f.rofl", "r.rofl", "d.rofl"]);
                assert!(ask("p(X, Y)").code == 0 && ask("e(X, Y)").code == 0);
                if live {
                    d.write("d.rofl", "e(k, l).\ne(m, n).\n");
                    assert!(ask("e(X, Y)").out.contains("X = m"));
                }
                let good = std::fs::read_to_string(d.0.join(f)).unwrap();
                d.write(f, &format!("{good}{text}"));
                for q in ["e(X, Y)", "p(X, Y)"] {
                    let (got, want) = (ask(q), fresh(&d, None, &["ask", q, "f.rofl", "r.rofl", "d.rofl"]));
                    assert!(want.code == 2 && want.err.contains(why), "{text}: {} {}", want.code, want.err);
                    assert!(said(&got) == said(&want), "{text} in {f}, live {live}, {q}: {} {} {}", got.code, got.out, got.err);
                }
                d.write(f, &good);
                assert!(ask("e(X, Y)").code == 0, "{text} taken out of {f}");
                rofl_in(BIN, &d, &cache, None, &["down"]);
            }
        }
    }
}

/// A STRING EDITED GOES BY DELTA (w_au_string_edit_by_delta): a JS corpus scanned by domains/cs/software/code/js/scanner/cli.ts
/// and kept; an import's specifier and a plain string edited are each a fact of that file alone, so the
/// edit is taken by delta, and the answers are those of the world whole. The control: a fact naming no file, such as
/// the host's string cuts were, is taken by delta too.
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
    let cli = root().join("domains/cs/software/code/js/scanner/cli.ts");
    let model = "@js".to_string();
    let step = |what: &str, delta: bool| -> Result<(), String> {
        let scan = Command::new("node").args(["--experimental-strip-types", &cli.to_string_lossy(), "src", "--out", "f.rofl"]).current_dir(&d.0).output().unwrap();
        ensure(scan.status.success(), || format!("{what}: the scan failed: {}", String::from_utf8_lossy(&scan.stderr)))?;
        let got = rofl_env(BIN, &d, &d.0.join("cache"), &[], brk, &["ask", "calls[code](A, B)", &model, "f.rofl", "x.rofl"]);
        // (the world whole from nothing: a kept one that cut [ast_oxc] takes a cut file and a rule file edited together
        // wrong, f_a_kept_world_that_cut_takes_an_edit_below_the_cut_beside_a_rule_file_wrong)
        let truth = rofl_env(BIN, &d, &d.0.join(format!("truth-{what}")), &[], brk, &["ask", "calls[code](A, B)", &model, "f.rofl", "x.rofl"]);
        ensure(got.code == 0 && got.out == truth.out, || format!("{what}: kept\n{}\nanew\n{}\n{}", got.out, truth.out, got.err))?;
        ensure(got.err.contains("by delta") == delta, || format!("{what}: wanted {} by delta: {:?}", if delta { "taken" } else { "not taken" }, got.err))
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
        step("the control: a fact naming no file moved", true)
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
    let cli = root().join("domains/cs/software/code/js/scanner/cli.ts");
    d.write("scan.rofl", &format!("edb(scanner).\nedb(scan_done).\nedb(scan_failed).\nscanner(js, \"node --experimental-strip-types {} src\").\nscan_request(js, \"a.js\").\nimports(main, ast_oxc).\ndecl(I) :- node[ast_oxc](I, variable_declarator, _).\nnamed(N) :- node[ast_oxc](I, binding_identifier, _), attr[ast_oxc](I, name, N).\nnamed(N) :- node[ast_oxc](I, identifier_reference, _), attr[ast_oxc](I, name, N).\nstray(N) :- end[ast_oxc](N, _), not ends(N).\nends(N) :- node[ast_oxc](N, _, _).\nended(K) :- end[ast_oxc](N, _), node[ast_oxc](N, K, _).\n", cli.display()));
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
        ensure(before.code == 0 && ["by delta: src/a.js", "to stay live"].iter().any(|w| after.err.contains(w)), || format!("wanted the kept world to scan a.js again: {} {:?} {:?}", before.code, before.err, after.err))?;
        ensure(after.out == before.out, || format!("the declaration's id moved: {:?} -> {:?}", before.out, after.out))?;
        let fresh = load(&cold, "decl(I)");
        ensure(fresh != before.out, || format!("a scan from nothing kept the id too, so the case proves nothing: {fresh:?}"))?;
        ensure(ask("stray(N)").out.contains("(empty)") && ask("ended(K)").out == load(&cold, "ended(K)") && !ask("ended(K)").out.contains("(empty)"), || format!("an end is of no node: {:?}", ask("stray(N)").out))?;
        ensure(ask("named(N)").out == load(&cold, "named(N)"), || "the names answered from the kept world are not the fresh ones".into())?;
        ensure(load(&d.0.join("cache"), "decl(I)") == fresh, || "a fresh load read the inherited scan of the storeroom".into())
    };
    check().unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_kept_world_answers_and_refuses_as_docs_cli_says() {
    // a fault planted by scripts/agg_breaks.ts reaches every binary a case runs
    let planted = std::env::var("ROFL_BREAK").ok().filter(|b| !b.is_empty());
    let bad: Vec<String> = CASES.iter().filter_map(|(name, f)| {
        f(planted.as_deref()).err().map(|e| format!("{name}: {e}"))
    }).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}


/// What a repeat answers on stderr: nothing, or the one line that says it came from the kept world.
fn said_kept(err: &str) -> bool {
    err.lines().all(|l| l.starts_with("answered from the kept world")) && err.lines().count() <= 1
}

/// A question about what the asks of the world's own files leave out is refused by every world: one evaluated, one
/// kept, one left live; the ones they hold are answered (f_ask_said_empty_for_what_the_asks_left_out).
#[test]
fn a_question_outside_a_worlds_own_asks_is_refused() {
    let d = Dir::new("own-asks");
    d.write("w.rofl", "asks(p).\nedb(e).\ne(1).\nc[walk](X) :- e(X).\nc[taint](X) :- q(X).\np(X) :- c[walk](X).\nq(X) :- e(X).\n");
    let ask = |q: &str| rofl(&d, None, &["ask", q, "boot.rofl", "w.rofl"]);
    let check = |how: &str| {
        for (q, said) in [("q(X)", "'q'"), ("q(7)", "'q'"), ("c[taint](X)", "'c[taint]'"), ("c(X)", "'c'")] {
            let r = ask(q);
            assert!(r.code == 4 && r.out.starts_with(&format!("error: {said} is outside the asked cone")), "{how}, {q}: {} {:?} {:?}", r.code, r.out, r.err);
        }
        for q in ["p(X)", "e(X)", "c[walk](X)"] {
            let r = ask(q);
            assert!(r.code == 0 && r.out.trim() == "X = 1", "{how}, {q}: {} {:?} {:?}", r.code, r.out, r.err);
        }
    };
    check("evaluated");
    check("kept");
    d.write("w.rofl", &(std::fs::read_to_string(d.0.join("w.rofl")).unwrap() + "e(1).\n-- read again\n"));
    check("edited");
}

/// A point of `rofl explain --scale` holds every file it counts: one that can not be copied stops the walk by name.
#[test]
fn a_file_the_scale_walk_can_not_copy_stops_it() {
    let d = Dir::new("scale-copy");
    std::fs::create_dir_all(d.0.join("src")).unwrap();
    d.write("src/a.js", "export function f(x) { return x }\n");
    d.write("afile", "");
    let cli = root().join("domains/cs/software/code/js/scanner/cli.ts");
    d.write("my.world.rofl", &format!("edb(scan_root).\nedb(scanner).\nedb(scan_failed).\nscanner(js, \"node --experimental-strip-types {}\").\nscan_root(js, \"src\").\nimports(main, ast_oxc).\nfn(N) :- node[ast_oxc](N, function, _).\n", cli.display()));
    let walk = |tmp: &str| rofl_env(BIN, &d, &d.0.join("cache"), &[("TMPDIR", d.p(tmp))], None, &["explain", "--scale", "boot.rofl", "my.world.rofl"]);
    let whole = walk("");
    assert!(whole.code == 0 && whole.out.contains("1 files:"), "{} {} {}", whole.code, whole.out, whole.err);
    let r = walk("afile");
    assert!(r.code == 2 && r.err.contains("a.js is not copied") && !r.out.contains("1 files:"), "{} {} {}", r.code, r.out, r.err);
}
