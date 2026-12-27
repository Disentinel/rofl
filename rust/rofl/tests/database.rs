//! ROFL AS A DATABASE (docs/cli.md, *A world raised, a volume of conclusions*): `rofl load --kept F FILES` raises a
//! world and says what it holds, not every fact; `--out V` writes the rows an ask names, whole, as a volume of base
//! facts in the column form; several volumes named beside a rule file are one world, answered as the world the
//! conclusions came from; a volume written again is taken by the world that names it.
use std::path::{Path, PathBuf};
use std::process::Command;

const WORLD: &str = "edge(a, b). edge(b, c). edge(c, \"d e\"). edge(c, 42). edge(x, f(y)).\n\
reach(X, Y) :- edge(X, Y).\nreach(X, Z) :- reach(X, Y), edge(Y, Z).\n\
calls[code](m, n, \"src/a.ts\").\ndone() :- edge(a, b).\n";

fn rofl(dir: &Path, args: &[&str]) -> (String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(dir).env("XDG_CACHE_HOME", dir.join("cache")).output().unwrap();
    assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
    (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
}

#[test]
fn a_world_is_raised_and_its_conclusions_kept_as_volumes() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-database-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), WORLD).unwrap();

    // raised: nothing on stdout, a line of what it holds; raised again, checked and not evaluated
    let (out, err) = rofl(&dir, &["load", "--kept", "w.mesh", "w.rofl"]);
    assert!(out.is_empty() && err.contains("kept w.mesh: 4 relations, 17 rows"), "{out:?} {err:?}");
    let (out, err) = rofl(&dir, &["load", "--kept", "w.mesh", "w.rofl"]);
    assert!(out.is_empty() && err.contains("w.mesh is fresh: 4 relations, 17 rows"), "{out:?} {err:?}");
    assert!(rofl(&dir, &["load", "--kept", "w.mesh", "--state", "w.rofl"]).0.contains("reach[main](a,b)"));

    // the conclusions, whole: a compound value as text, the rest in columns, a bound argument filtering
    let whole = rofl(&dir, &["ask", "reach(X, Y)", "w.rofl"]).0;
    rofl(&dir, &["ask", "reach(X, Y)", "w.rofl", "--out", "reach.rofl"]);
    let v = std::fs::read_to_string(dir.join("reach.rofl")).unwrap();
    assert!(v.starts_with("-- rofl columns 1\n") && v.contains("R reach - 2 9\n") && v.contains("reach[main](x, f(y)).\n"), "{v}");
    assert_eq!(rofl(&dir, &["ask", "reach(X, Y)", "reach.rofl"]).0, whole);
    rofl(&dir, &["load", "--ask", "calls[code](A, B, F)", "--ask", "done()", "--ask", "reach(a, Y)", "w.rofl", "--out", "more.rofl"]);
    assert_eq!(rofl(&dir, &["ask", "reach(X, Y)", "more.rofl"]).0, rofl(&dir, &["ask", "reach(a, Y)", "w.rofl"]).0.replace("Y = ", "X = a, Y = "));
    // from the world kept: the same volume
    rofl(&dir, &["ask", "reach(X, Y)", "--kept", "w.mesh", "--out", "kept.rofl"]);
    assert_eq!(rofl(&dir, &["ask", "reach(X, Y)", "kept.rofl"]).0, whole);

    // two volumes and a rule file, one world; a volume written again is the world's next answer
    std::fs::write(dir.join("use.rofl"), "far(X) :- reach(a, X).\ncallee(B) :- calls[code](A, B, F).\nboth(B) :- far(B), callee(B).\n").unwrap();
    let ask = |q: &str| rofl(&dir, &["ask", q, "reach.rofl", "more.rofl", "use.rofl"]).0;
    assert_eq!(ask("far(X)"), "X = \"d e\"\nX = 42\nX = b\nX = c\n\n");
    assert_eq!(ask("callee(B)"), "B = n\n\n");
    assert_eq!(ask("both(B)"), "(empty)\n\n");
    std::fs::write(dir.join("w.rofl"), format!("{WORLD}edge(c, n).\n")).unwrap();
    rofl(&dir, &["ask", "reach(X, Y)", "w.rofl", "--out", "reach.rofl"]);
    assert_eq!(ask("both(B)"), "B = n\n\n");

    // a folder of volumes, loaded whole by a world file: a volume come is in the next answer
    std::fs::create_dir_all(dir.join("vols/more")).unwrap();
    std::fs::copy(dir.join("reach.rofl"), dir.join("vols/reach.rofl")).unwrap();
    std::fs::write(dir.join("db.world.rofl"), "loads(\"vols/\").\nloads(\"use.rofl\").\n").unwrap();
    // (the volume of `calls` not come yet: the question says what it lacks, not `(empty)`)
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "both(B)", "db.world.rofl"]).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).output().unwrap();
    assert!(o.status.code() == Some(4) && String::from_utf8_lossy(&o.stdout).contains("there is no relation calls"), "{o:?}");
    std::fs::copy(dir.join("more.rofl"), dir.join("vols/more/more.rofl")).unwrap();
    assert_eq!(rofl(&dir, &["ask", "both(B)", "db.world.rofl"]).0, "B = n\n\n");

    // the places of the values exported go with them: the answer read from the volume says file and line
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/a.ts"), "x\nx\ncall a()\n").unwrap();
    std::fs::write(dir.join("p.rofl"), "site[fixpointplan](at, tree).\nat[tree](n1, \"src/a.ts\", 3).\nat[tree](n9, \"src/a.ts\", 1).\nuses(n1, n2).\n").unwrap();
    rofl(&dir, &["ask", "uses(A, B)", "p.rofl", "--out", "placed.rofl"]);
    let v = std::fs::read_to_string(dir.join("placed.rofl")).unwrap();
    assert!(v.contains("R at tree 3 1\n") && !v.contains("n9"), "{v}");
    assert_eq!(rofl(&dir, &["ask", "uses(A, B)", "placed.rofl"]).0, "B = n2\n  A: src/a.ts:3  call a()\n\n");

    // --out takes asks alone
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["why", "reach(a, b)", "w.rofl", "--out", "x.rofl"]).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).output().unwrap();
    assert!(!o.status.success() && !dir.join("x.rofl").exists());
    // lowered: every world left live under the cache ends, its socket gone
    let (_, err) = rofl(&dir, &["down"]);
    let live = |d: &Path| std::fs::read_dir(d.join("cache/rofl/worlds")).unwrap().flatten().any(|e| e.path().extension().is_some_and(|x| x == "live"));
    assert!(err.contains("lowered") && !live(&dir), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What a process killed left in its temporary directory (`$TMPDIR/rofl-PID/`, src/tmp.rs) goes with the next run of
/// `rofl`; the directory of a process still running stays.
#[test]
fn a_killed_process_leaves_nothing_the_next_run_keeps() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-tmpsweep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("tmp")).unwrap();
    std::fs::write(dir.join("w.rofl"), WORLD).unwrap();
    let mut gone = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("--help").stdout(std::process::Stdio::null()).spawn().unwrap();
    let dead = gone.id();
    gone.wait().unwrap();
    let (left, running) = (dir.join(format!("tmp/rofl-{dead}")), dir.join(format!("tmp/rofl-{}", std::process::id())));
    for d in [&left, &running] {
        std::fs::create_dir_all(d).unwrap();
        std::fs::write(d.join("serve-1.mesh"), "a world held").unwrap();
    }
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", "reach(a, X)", "w.rofl"]).current_dir(&dir)
        .env("XDG_CACHE_HOME", dir.join("cache")).env("TMPDIR", dir.join("tmp")).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(!left.exists() && running.join("serve-1.mesh").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A why and a whynot over a world kept are told from the derivations kept with it: the world is raised, nothing
/// evaluated, and the text is the one a world evaluated anew tells; a file edited since is taken by delta first.
#[test]
fn a_why_is_told_from_the_world_kept() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-keptwhy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("w.rofl"), WORLD).unwrap();
    std::fs::write(dir.join("r.rofl"), "far(X) :- reach(a, X), not edge(X, b).\n").unwrap();
    let anew = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("fresh")).output().unwrap();
        let _ = std::fs::remove_dir_all(dir.join("fresh"));
        String::from_utf8(o.stdout).unwrap()
    };
    let asks: [&[&str]; 3] = [&["why", "far(c)", "w.rofl", "r.rofl"], &["why", "--all", "reach(a, c)", "w.rofl", "r.rofl"], &["whynot", "far(x)", "w.rofl", "r.rofl"]];
    rofl(&dir, &["ask", "far(X)", "w.rofl", "r.rofl"]);
    for a in asks {
        let (out, err) = rofl(&dir, a);
        assert!(err.contains("raised from the kept world") && err.contains("in place: nothing evaluated"), "{a:?}: {err}");
        assert_eq!(out, anew(a), "{a:?}");
    }
    // --kept F
    rofl(&dir, &["load", "--kept", "w.mesh", "w.rofl", "r.rofl"]);
    let (out, err) = rofl(&dir, &["why", "far(c)", "--kept", "w.mesh"]);
    assert!(err.contains("raised from the kept world w.mesh in place"), "{err}");
    assert_eq!(out, anew(asks[0]));
    // a part of the image damaged: the walk is not taken, the answer is the same
    let mut bytes = std::fs::read(dir.join("w.mesh")).unwrap();
    let k = bytes.len() - 100;
    bytes[k] ^= 0xff;
    std::fs::write(dir.join("w.mesh"), bytes).unwrap();
    let (out, _) = rofl(&dir, &["why", "far(c)", "--kept", "w.mesh"]);
    assert_eq!(out, anew(asks[0]));
    // a file edited: taken by delta, then told
    std::fs::write(dir.join("w.rofl"), format!("{WORLD}edge(b, n).\n")).unwrap();
    let a: &[&str] = &["why", "far(n)", "w.rofl", "r.rofl"];
    let (out, err) = rofl(&dir, a);
    assert!(err.contains("took 1 file by delta"), "{err}");
    assert_eq!(out, anew(a));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A world whose facts a scan brought is walked in place too: its scans are not asked again, and a declared tree, an
/// alias over any book, the instance of a rule in each book and facts no rule reads are told as they were kept.
#[test]
fn a_why_walks_a_scanned_world_in_place() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-keptscan-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("src.txt"), "one\n").unwrap();
    std::fs::write(dir.join("scan.sh"), "echo run >> runs\ncat scan.out\n").unwrap();
    std::fs::write(dir.join("scan.out"), "-- rofl columns 1\n-- reads: src.txt\nT 5\na r\na m\na x\na kind\na call\nR up t 2 2\n0 1\n1 2\nR attr t 3 1\n2\n3\n4\nR idle t 1 1\n2\n").unwrap();
    std::fs::write(dir.join("w.rofl"), "scanner(t, \"sh scan.sh\").\nscan_request(t, \"x\").\n\
        tree up(P, C) closure above.\nalias has(N, K, V) is attr(N, K, V).\nkind[B](N, V) :- attr[B](N, kind, V).\n\
        calls(A, N) :- has[t](N, kind, call), above[t](A, N), not kind[t](A, call).\n").unwrap();
    let anew = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("fresh")).output().unwrap();
        let _ = std::fs::remove_dir_all(dir.join("fresh"));
        String::from_utf8(o.stdout).unwrap()
    };
    let runs = || std::fs::read_to_string(dir.join("runs")).unwrap().lines().count();
    assert!(rofl(&dir, &["ask", "calls(A, x)", "w.rofl"]).0.contains("A = r"));
    let ran = runs();
    for a in [["why", "calls(r, x)", "w.rofl"], ["whynot", "calls(x, x)", "w.rofl"]] {
        let (out, err) = rofl(&dir, &a);
        assert!(err.contains("in place: nothing evaluated"), "{a:?}: {err}");
        assert_eq!(runs(), ran, "{a:?} scanned again");
        assert_eq!(out, anew(&a), "{a:?}");
        std::fs::write(dir.join("runs"), "run\n".repeat(ran)).unwrap();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the kernel answers of a world's rules is kept by what it judged: the next load of the same rules reads it and
/// answers the same, a refusal too; a file cut short is no answer, and other rules have another.
#[test]
fn the_kernels_answer_is_kept_by_the_rules_it_judged() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rofl-judged-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let run = |files: &[&str], q: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(["ask", q]).args(files).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).output().unwrap();
        // (the world evaluated again, the kernel's answer read: what the run left writing the world is done first)
        if let Ok(f) = std::fs::File::open(dir.join("cache/rofl/worlds/keeping.lock")) {
            f.lock_shared().unwrap();
        }
        let _ = std::fs::remove_dir_all(dir.join("cache/rofl/worlds"));
        (o.status.code(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    };
    let judged = || std::fs::read_dir(dir.join("cache/rofl/seen/judged")).map_or_else(|_| Vec::new(), |d| d.flatten().map(|e| e.path()).collect::<Vec<_>>());
    std::fs::write(dir.join("w.rofl"), format!("{WORLD}size(N) :- N is count(X : reach(a, X)).\nbig(X, Y) :- X != Y.\nfar(X) :- reach(a, X), big(X, b).\n")).unwrap();
    std::fs::write(dir.join("bad.rofl"), "n(1).\nbad(X) :- n(Y), not m(X).\nm(2).\ns(T) :- T is count(X ; X : n(X)).\n").unwrap();
    for (w, q) in [("w.rofl", "size(N)"), ("w.rofl", "far(X)"), ("bad.rofl", "s(T)")] {
        let _ = std::fs::remove_dir_all(dir.join("cache"));
        let first = run(&[w], q);
        let kept = judged();
        assert!(!kept.is_empty() && (w == "bad.rofl") == (first.0 != Some(0)), "{q}: {first:?}");
        let said = |r: &(Option<i32>, String, String)| (r.0, r.1.clone(), r.2.lines().filter(|l| l.contains("refused") || l.contains("rejected")).map(str::to_string).collect::<Vec<_>>());
        assert_eq!(said(&run(&[w], q)), said(&first), "{q}");
        assert_eq!(judged().len(), kept.len(), "{q}: judged again");
        for p in &kept {
            std::fs::write(p, "{\"unsafe_rules\":[").unwrap();
        }
        assert_eq!(said(&run(&[w], q)), said(&first), "{q}: a file cut short");
        assert!(kept.iter().any(|p| std::fs::read_to_string(p).unwrap().ends_with('}')), "{q}: not kept again");
    }
    let n = judged().len();
    std::fs::write(dir.join("more.rofl"), "near(X) :- n(X).\n").unwrap();
    run(&["bad.rofl", "more.rofl"], "near(X)");
    assert!(judged().len() > n);
    let _ = std::fs::remove_dir_all(&dir);
}
