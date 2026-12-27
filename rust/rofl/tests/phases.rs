// What a run held and took is said by phase, resident memory and heap apart, and a scanner that held more than the engine is
// named: one number for the whole run told nobody which part of it passed a small machine's memory.

#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn the_peak_is_said_by_phase() {
    let dir = std::env::temp_dir().join(format!("rofl-phases-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // (`tail` of a pipe holds what it is to print: 600 MB, past what is worth a line)
    let scanner = dir.join("scanner.sh");
    std::fs::write(&scanner, "#!/bin/sh\nhead -c 600000000 /dev/zero | tail -c 600000000 | wc -c >/dev/null\necho \"-- reads: $0\"\necho 'got(a).'\n").unwrap();
    std::fs::set_permissions(&scanner, std::fs::Permissions::from_mode(0o755)).unwrap();
    for (f, path) in [("w.rofl", "x"), ("v.rofl", "y")] {
        std::fs::write(dir.join(f), format!("edb(got).\nscanner(big, \"{}\").\nscan_request(big, \"{path}\").\ns(X) :- got(X).\n", scanner.display())).unwrap();
    }
    std::fs::write(dir.join("small.rofl"), "e(1).\np(X) :- e(X).\n").unwrap();
    let rofl = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_rofl")).args(args).current_dir(&dir).env("HOME", &dir).env_remove("XDG_CACHE_HOME").output().unwrap();
        (String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    };
    let (out, err) = rofl(&["ask", "s(X)", "w.rofl", "--kept", "K"]);
    // (a world kept by itself is written behind the answer: its line comes when it is)
    let behind = rofl(&["ask", "s(X)", "v.rofl"]).1;
    let runs = dir.join(".cache/rofl/runs/runs.jsonl");
    let t = std::time::Instant::now();
    while !runs.exists() && t.elapsed().as_secs() < 30 { std::thread::sleep(std::time::Duration::from_millis(20)); }
    std::thread::sleep(std::time::Duration::from_millis(100));
    let line = std::fs::read_to_string(&runs).unwrap_or_default();
    let small = rofl(&["ask", "p(X)", "small.rofl"]).1;
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.contains("X = a"), "{out}{err}");
    let peak = err.lines().find(|l| l.starts_with("peak: ")).unwrap_or_else(|| panic!("no peak: {err}"));
    let phases: Vec<&str> = peak.split_once("By phase: ").unwrap().1.split("; ").collect();
    let names: Vec<&str> = phases.iter().map(|p| p.split(' ').next().unwrap()).collect();
    assert_eq!(names, ["scan", "open", "evaluate", "keep", "answer"], "{peak}");
    assert!(phases.iter().all(|p| p.contains(" s, ") && p.contains(" MB resident, ") && p.contains(" MB heap")), "{peak}");
    let held = |s: &str| s.split_once("scanner ").unwrap().1.split(' ').next().unwrap().parse::<u64>().unwrap();
    assert!(held(peak) >= 550 && held(phases[0]) >= 550, "{peak}");
    let writer = behind.split_once("behind the answer in process ").unwrap_or_else(|| panic!("{behind}")).1.split(',').next().unwrap();
    assert!(line.contains(&format!("\"pid\":{writer},")) && line.contains("\"peak_rss_mb\":"), "{line}");
    assert!(!small.contains("peak: "), "{small}");
}
