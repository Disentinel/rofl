//! `rofl bugreport`: a report of a run in which nothing the person wrote is left (their relations, the words of their
//! strings, their paths) and what the engine said is (docs/cli.md, *A bug report*).

use std::process::Command;

fn report(dir: &std::path::Path, args: &[&str]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("bugreport").args(args).current_dir(dir).output().expect("rofl bugreport");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn a_report_keeps_the_trace_and_hides_what_the_person_wrote() {
    let dir = std::env::temp_dir().join(format!("rofl-bugreport-test-{}", std::process::id())).join("zorblax_private");
    std::fs::create_dir_all(&dir).unwrap();
    let world = dir.join("zorblax_payroll.rofl");
    std::fs::write(&world, "zorblax_pays(\"quuxcorp_ltd\", 5000).\nzorblax_due(X) :- zorblax_pays(X, N), N > 100, X != \"glimmerfen_secret\".\n").unwrap();
    let w = world.to_string_lossy().into_owned();
    let r = report(&dir, &["ask", "zorblax_due(X)", &w]);
    for secret in ["zorblax", "quuxcorp", "glimmerfen", "private"] {
        assert!(!r.contains(secret), "{secret} left in the report:\n{r}");
    }
    assert!(r.contains("exit 0"), "{r}");
    // a string's code in the dictionary is a hash of it: no number that long is left
    assert!(!r.split(|c: char| !c.is_ascii_digit()).any(|d| d.len() > 12), "{r}");
    assert!(r.contains(" layer ") && r.contains(" round "), "the trace is missing:\n{r}");
    assert!(r.contains("5000") || r.contains("100"), "the numbers are kept:\n{r}");

    // a profile is reported whole, its rules named by pseudonyms
    let p = report(&dir, &["explain", &w]);
    assert!(p.contains("## the profile") && p.contains("steps"), "{p}");
    assert!(!p.contains("zorblax") && !p.contains("glimmerfen"), "{p}");
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}
