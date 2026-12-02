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
