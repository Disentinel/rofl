//! A WORLD FILE (docs/cli.md, *A world file*): `world.rofl` names its rules by `loads` and its input by `scan_root`;
//! `rofl ask` answers over it, the next question is answered from the kept world, and a source file edited is scanned
//! again and taken by delta.
use std::process::Command;

fn ask(dir: &std::path::Path, cache: &std::path::Path) -> (String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(dir).env("XDG_CACHE_HOME", cache).args(["ask", "seen(X)", "world.rofl"]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

#[test]
fn a_world_file_loads_its_rules_scans_its_root_and_takes_an_edit_by_delta() {
    let dir = std::env::temp_dir().join(format!("rofl-world-file-{}", std::process::id()));
    let (cache, src) = (dir.join("cache"), dir.join("src"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(dir.join("scan.sh"), "for f in \"$1\"/*.txt; do echo \"-- reads: $f\"; done\nfor f in \"$1\"/*.txt; do echo \"word(\\\"$(cat \"$f\")\\\").\"; done\n").unwrap();
    std::fs::write(dir.join("rules.rofl"), "seen(X) :- word(X).\n").unwrap();
    std::fs::write(dir.join("world.rofl"), format!("loads(\"rules.rofl\").\nscanner(toy, \"sh {}\").\nscan_root(toy, \"src\").\n", dir.join("scan.sh").display())).unwrap();
    std::fs::write(src.join("a.txt"), "alpha").unwrap();
    std::fs::write(src.join("b.txt"), "beta").unwrap();
    let (first, _) = ask(&dir, &cache);
    assert_eq!(first.trim(), "X = \"alpha\"\nX = \"beta\"");
    let (again, said) = ask(&dir, &cache);
    assert_eq!(again, first, "{said}");
    std::fs::write(src.join("b.txt"), "gamma").unwrap();
    let (edited, said) = ask(&dir, &cache);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(edited.trim(), "X = \"alpha\"\nX = \"gamma\"", "{said}");
    assert!(said.contains("by delta"), "{said}");
}

#[test]
fn a_world_file_hands_its_scanner_the_paths_to_skip() {
    let dir = std::env::temp_dir().join(format!("rofl-world-skip-{}", std::process::id()));
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(dir.join("scan.sh"), "echo \"-- reads: $5\"\necho \"given(\\\"$1 $2 $3 $4\\\").\"\n").unwrap();
    let world = format!("scanner(toy, \"sh {}\").\nscan_root(toy, \"src\").\nskip(toy, \"*.test.ts\").\nskip(toy, \"gen/**\").\n", dir.join("scan.sh").display());
    std::fs::write(dir.join("world.rofl"), &world).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).args(["ask", "given(X)", "world.rofl"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "X = \"--skip *.test.ts --skip gen/**\"", "{}", String::from_utf8_lossy(&o.stderr));
    std::fs::write(dir.join("world.rofl"), world.replace("skip(toy, \"gen/**\")", "skip(other, \"gen/**\")")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).args(["ask", "given(X)", "world.rofl"]).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("names no scan_root(other"), "{}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn a_sealed_world_file_that_scans_answers_the_same_when_asked_again() {
    let dir = std::env::temp_dir().join(format!("rofl-world-sealed-{}", std::process::id()));
    let (cache, src) = (dir.join("cache"), dir.join("src"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(dir.join("scan.sh"), "for f in \"$1\"/*.txt; do echo \"-- reads: $f\"; done\nfor f in \"$1\"/*.txt; do echo \"word(\\\"$(cat \"$f\")\\\").\"; done\n").unwrap();
    std::fs::write(dir.join("rules.rofl"), "seen(X) :- word(X).\n").unwrap();
    std::fs::write(dir.join("world.rofl"), format!("loads(\"rules.rofl\").\nscanner(toy, \"sh {}\").\nscan_root(toy, \"src\").\nsealed(provenance).\n", dir.join("scan.sh").display())).unwrap();
    std::fs::write(src.join("a.txt"), "alpha").unwrap();
    let answers: Vec<String> = (0..3).map(|_| ask(&dir, &cache).0).collect();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(answers.iter().all(|a| a.trim() == "X = \"alpha\""), "{answers:?}");
}

/// `loads("dir/")` read only what is named `.rofl`, and left out a volume `--out x.vol` wrote without a word.
#[test]
fn a_folder_loaded_gives_its_volumes_whatever_their_name_and_says_what_it_left_out() {
    let dir = std::env::temp_dir().join(format!("rofl-world-vol-{}", std::process::id()));
    let vols = dir.join("vols");
    std::fs::create_dir_all(&vols).unwrap();
    std::fs::write(dir.join("a.rofl"), "word(alpha). word(beta).\nkept(X) :- word(X).\n").unwrap();
    let rofl = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).args(args).output().unwrap();
    let out = rofl(&["ask", "kept(X)", "a.rofl", "--out", "vols/a.vol"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    std::fs::write(vols.join("README.md"), "notes\n").unwrap();
    std::fs::write(dir.join("world.rofl"), "loads(\"vols/\").\nseen(X) :- kept(X).\n").unwrap();
    let (got, said) = ask(&dir, &dir.join("cache"));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(got.trim(), "X = alpha\nX = beta", "{said}");
    assert!(said.contains("README.md"), "{said}");
}

/// Started under a limit of its address space or its data the engine ends in words, whole or partial, and never by the
/// abort of an allocation that failed or the panic of a thread the system would not make (`-v` 100 000 and near 300 000).
#[cfg(target_os = "linux")]
#[test]
fn under_a_limit_of_the_shell_the_engine_ends_in_words() {
    let dir = std::env::temp_dir().join(format!("rofl-ulimit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let edges: String = (0..3000).map(|i| format!("e({i}, {}).\n", i + 1)).collect();
    std::fs::write(dir.join("w.rofl"), format!("{edges}p(X, Y) :- e(X, Y).\np(X, Z) :- p(X, Y), e(Y, Z).\n")).unwrap();
    for (flag, kb) in [("-v", 1_200_000), ("-v", 320_000), ("-v", 303_000), ("-v", 290_000), ("-v", 100_000), ("-d", 500_000), ("-d", 250_000), ("-d", 100_000)] {
        let sh = format!("ulimit {flag} {kb}; exec \"$0\" ask 'p(0, Y)' w.rofl");
        let o = Command::new("sh").current_dir(&dir).env("XDG_CACHE_HOME", dir.join("cache")).env("ROFL_JOBS", "4").args(["-c", &sh, env!("CARGO_BIN_EXE_rofl")]).output().unwrap();
        let said = String::from_utf8_lossy(&o.stderr);
        assert!(matches!(o.status.code(), Some(0 | 5)), "ulimit {flag} {kb}: {:?}: {said}", o.status);
        assert!(o.status.success() || said.contains(&format!("ulimit {flag}")), "{said}");
        let _ = std::fs::remove_dir_all(dir.join("cache"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A world that scans stays live like one of files: each scan's answer is a file of it, told again when a source
/// moved. Edited, added to, a scan asked anew by what an edit said, a scan that fails: every answer as from nothing.
#[test]
fn a_world_that_scans_takes_its_edits_live() {
    let dir = std::env::temp_dir().join(format!("rofl-world-live-{}", std::process::id()));
    let (cache, src) = (dir.join("cache"), dir.join("src"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(dir.join("scan.sh"), "[ -f \"$1/broken\" ] && exit 1\necho \"-- reads: $1\"\nfor f in \"$1\"/*.txt; do echo \"-- reads: $f\"; echo \"word(\\\"$(cat \"$f\")\\\").\"; done\n").unwrap();
    std::fs::write(dir.join("rules.rofl"), "seen(X) :- word(X), not hushed(X).\nhushed(\"hush\").\nscan_request(toy, \"more\") :- word(\"more\").\n").unwrap();
    std::fs::write(dir.join("world.rofl"), format!("loads(\"rules.rofl\").\nscanner(toy, \"sh {}\").\nscan_root(toy, \"src\").\n", dir.join("scan.sh").display())).unwrap();
    std::fs::create_dir_all(dir.join("more")).unwrap();
    std::fs::write(dir.join("more/z.txt"), "deep").unwrap();
    std::fs::write(src.join("a.txt"), "alpha").unwrap();
    let ask = |cache: &std::path::Path| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", cache).args(["ask", "seen(X)", "world.rofl"]).output().unwrap();
        (String::from_utf8_lossy(&o.stdout).into_owned(), o.status.code(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let mut live = Vec::new();
    let mut wrong = Vec::new();
    ask(&cache);
    for (i, (file, text)) in [("a.txt", "beta"), ("a.txt", "gamma"), ("b.txt", "delta"), ("a.txt", "hush"), ("b.txt", "more"), ("a.txt", "omega"), ("b.txt", "less"), ("broken", ""), ("a.txt", "last")].iter().enumerate() {
        std::fs::write(src.join(file), text).unwrap();
        let (got, code, said) = ask(&cache);
        let (want, code_new, _) = ask(&dir.join(format!("fresh-{i}")));
        if (&got, code) != (&want, code_new) {
            wrong.push(format!("{i} {file}={text}: {got:?} {code:?}, from nothing {want:?} {code_new:?}; {said}"));
        }
        if said.contains("the live world took") && said.contains("src\"] by delta") {
            live.push(i);
        }
    }
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", &cache).arg("down").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!([1, 2, 3].iter().all(|i| live.contains(i)), "taken live: {live:?}");
}

/// The first edit is taken by a world raised from the kept one with the cone it was kept with, a name of two arities
/// asked by one of them alone; a question outside that cone ends it, and the next one raised holds both.
#[test]
fn a_live_world_is_raised_with_the_cone_kept_and_widened_by_what_it_is_asked() {
    let dir = std::env::temp_dir().join(format!("rofl-world-cone-{}", std::process::id()));
    let cache = dir.join("cache");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "edb(word).\nseen(X) :- word(X), not off(X).\noff(X) :- word(X), word(no(X)).\noff(N, X) :- many(N), word(X).\nmany(N) :- N is count(X : word(X)).\nlong(X, N) :- off(N, X).\n").unwrap();
    let ask = |cache: &std::path::Path, q: &str| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", cache).args(["ask", q, "rules.rofl", "facts.rofl"]).output().unwrap();
        (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let said_by_live = || {
        let worlds = std::fs::read_dir(cache.join("rofl/worlds")).unwrap();
        worlds.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".live.err")).map(|e| std::fs::read_to_string(e.path()).unwrap()).collect::<String>()
    };
    let steps = [("word(a).", "seen(X)"), ("word(a). word(b).", "seen(X)"), ("word(a). word(b).", "long(X, N)"), ("word(a). word(c). word(d).", "long(X, N)"), ("word(a). word(c). word(no(a)).", "seen(X)"), ("word(c).", "long(X, N)")];
    let mut wrong = Vec::new();
    let mut raised = String::new();
    let mut last = String::new();
    for (i, (facts, q)) in steps.iter().enumerate() {
        std::fs::write(dir.join("facts.rofl"), format!("{facts}\n")).unwrap();
        let (got, said) = ask(&cache, q);
        let (want, _) = ask(&dir.join(format!("fresh-{i}")), q);
        if got != want {
            wrong.push(format!("{i} {facts} {q}: {got:?}, from nothing {want:?}; {said}"));
        }
        if i == 1 {
            raised = said_by_live();
        }
        last = said;
    }
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", &cache).arg("down").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(raised.contains("raised from the kept world"), "{raised}");
    assert!(last.contains("the live world took") && !last.contains("could not answer"), "{last}");
}

/// A world whose rules read the cells of its aggregates and the members of its lattices stays live too, and says of
/// each edit what one from nothing says.
#[test]
fn a_world_whose_rules_read_its_cells_takes_its_edits_live() {
    let dir = std::env::temp_dir().join(format!("rofl-world-cells-{}", std::process::id()));
    let cache = dir.join("cache");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("rules.rofl"), "meter(X, N) :- step(X), N is count(Y : of(X, Y)).\nstep(a).\nstep(b).\nseen(X, V) :- agg_cell[$kernel](C, V, H), meter(X, V).\n").unwrap();
    let ask = |cache: &std::path::Path| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", cache).args(["ask", "seen(X, V)", "rules.rofl", "facts.rofl"]).output().unwrap();
        (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let mut wrong = Vec::new();
    for (i, facts) in ["of(a, 1).", "of(a, 1). of(a, 2).", "of(a, 1). of(a, 2). of(b, 1).", "of(b, 1).", "of(a, 3). of(b, 1). of(b, 2). of(b, 3)."].iter().enumerate() {
        std::fs::write(dir.join("facts.rofl"), format!("{facts}\n")).unwrap();
        let (got, said) = ask(&cache);
        let (want, _) = ask(&dir.join(format!("fresh-{i}")));
        if got != want || !want.contains("V = ") || (i > 1 && !said.contains("the live world took")) {
            wrong.push(format!("{i} {facts}: {got:?}, from nothing {want:?}; {said}"));
        }
    }
    let _ = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", &cache).arg("down").output();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
