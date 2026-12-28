//! A DAMAGED FILE OF COLUMNS is refused by its line, by every door that reads one, and never ends the process.
//! Planted: `split_at` for `split_at_checked` in mesh/world.rs panics on the first; a block made before `cells`
//! is asked ends at the memory limit on the second.
use std::io::Write;
use std::process::{Command, Stdio};

const WHOLE: &str = "-- rofl columns 1\nT 2\na x\ni 5\nR p - 2 1\n0\n1\n";

#[test]
fn a_damaged_file_of_columns_is_refused_by_its_line() {
    let dir = std::env::temp_dir().join(format!("rofl-columns-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("w.rofl");
    for (from, to, says) in [
        ("a x", "€", "line 3: a term is"),
        ("a x", "ё x", "line 3: a term is"),
        ("2 1", "2 99999999999", "line 5: a block of more rows than the text holds"),
        ("2 1", "2 9999999999999999999", "line 5: a block of more rows than the text holds"),
        ("2 1", "99999999999 1", "line 5: a block of more rows than the text holds"),
        ("T 2", "T 99999999999", "line 5: a term is"),
        ("R p - 2 1", "R p", "line 5: R takes REL BOOK ARITY ROWS"),
        ("\n0\n", "\n7\n", "line 6: a number past the table"),
        ("\n0\n1\n", "\n0\n", "the block ends early"),
    ] {
        let text = WHOLE.replace(from, to);
        std::fs::write(&file, &text).unwrap();
        for verb in [&["load"][..], &["ask", "p(X, Y)"]] {
            let o = Command::new(env!("CARGO_BIN_EXE_rofl")).env("XDG_CACHE_HOME", dir.join("cache")).args(verb).arg(&file).output().unwrap();
            let err = String::from_utf8_lossy(&o.stderr);
            assert_eq!(o.status.code(), Some(2), "{verb:?} {to}: {err}");
            assert!(err.contains(says), "{verb:?} {to}: {err}");
        }
        for op in ["load", "volumes"] {
            let mut c = Command::new(env!("CARGO_BIN_EXE_rofl")).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
            let asked = format!("{}\n{}\n", serde_json::json!({ "op": "fresh" }), serde_json::json!({ "op": op, "session": 1, "rofl": text }));
            c.stdin.take().unwrap().write_all(asked.as_bytes()).unwrap();
            let o = c.wait_with_output().unwrap();
            let out = String::from_utf8_lossy(&o.stdout);
            assert!(o.status.success() && out.contains(says), "serve {op} {to}: {:?} {out}", o.status);
        }
    }
    std::fs::remove_dir_all(&dir).ok();
}
