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
