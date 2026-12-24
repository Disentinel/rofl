//! What grep would add is said under an answer by a name (src/bin/rofl/mentions.rs), over a toy model that writes the words
//! of the JS one: the rows' calls and the definitions are counted, every other line that writes the name is said by its kind.
use std::path::Path;
use std::process::Command;

const RULES: &str = "site[fixpointplan](at, tree).
callers[code](N, S, F) :- call(N, S, F, _).
runs_named[code](N, S, D) :- call(N, S, _, D).
defined[code](N, D) :- def(N, D).
unused_export[code](N, D, unused) :- def(N, D), not call(N, _, _, _).
";

fn ask(dir: &Path, more: &[&str]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(dir).env("XDG_CACHE_HOME", dir.join(".cache")).args(more).args(["js-callgraph.rofl", "code.rofl"]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn repository(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rofl-mentions-{name}-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let dir = dir.canonicalize().unwrap();
    let write = |f: &str, t: &str| std::fs::write(dir.join(f), t).unwrap();
    write("src/a.js", "export function send(x) { return x; }\nexport function alone() {}\n");
    write("src/b.js", "import { send } from './a.js';\nfunction go() {\n  send(1);\n  // send is called above\n  other.send(2);\n  return 'send';\n}\n");
    write("c.js", "send(3); resend(4);\n");
    write("README.md", "send it\n");
    write(".gitignore", ".cache\n*.rofl\n");
    write("ignored.rofl", "send\n");
    write("js-callgraph.rofl", RULES);
    write("code.rofl", &format!("-- reads: {0}/src/a.js\n-- reads: {0}/src/b.js\n{1}", dir.display(),
        "at[tree](d1, \"src/a.js\", 1). at[tree](d2, \"src/a.js\", 2). at[tree](c1, \"src/b.js\", 3). at[tree](f1, \"src/b.js\", 2).\ndef(\"send\", d1). def(\"alone\", d2).\ncall(\"send\", c1, f1, d1).\n"));
    assert!(Command::new("git").args(["init", "-q"]).current_dir(&dir).status().unwrap().success());
    dir
}

#[test]
fn every_line_that_writes_the_name_is_a_row_a_definition_or_said() {
    let dir = repository("callers");
    let said = ask(&dir, &["ask", "callers[code](\"send\", S, F)"]);
    let js: serde_json::Value = serde_json::from_str(ask(&dir, &["ask", "--json", "callers[code](\"send\", S, F)"]).trim()).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(said.split_once("text: ").expect("the text").1.trim_end(), "\"send\" is written on 8 lines in 4 files of this repository: 1 in the rows above, 1 of its definition, 6 more, all counted here, so grep adds nothing:
  1 called there, and no row: another function of the name, or a call the model does not see
    src/b.js:5  other.send(2);
      in 2 function go() {
  1 called, in files the scan left out
    c.js:1  send(3); resend(4);
  1 in an import, an export or a list: src/b.js:1
  1 in a string
    src/b.js:6  return 'send';
  1 in comments and docs: src/b.js:4
  1 in comments and docs, in files the scan left out: README.md:1");
    assert_eq!((&js["text"]["lines"], &js["text"]["in_rows"], js["text"]["more"].as_array().map(Vec::len)), (&8.into(), &1.into(), Some(6)), "{js}");
}

#[test]
fn an_unused_export_says_where_its_name_is_still_written() {
    let dir = repository("exports");
    let said = ask(&dir, &["ask", "unused_export[code](N, D, H)"]);
    std::fs::write(dir.join("src/b.js"), "import * as a from './a.js';\na['alone']();\n").unwrap();
    let elsewhere = ask(&dir, &["ask", "unused_export[code](N, D, H)"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(said.contains("text: the name is written in no other file"), "{said}");
    assert!(elsewhere.contains("text: the name is on 1 line of other files: src/b.js:2"), "{elsewhere}");
}

#[test]
fn outside_a_repository_nothing_is_said_of_the_text() {
    let dir = repository("bare");
    std::fs::remove_dir_all(dir.join(".git")).unwrap();
    let said = ask(&dir, &["ask", "callers[code](\"send\", S, F)"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(said.contains("src/b.js:3") && !said.contains("text:"), "{said}");
}

/// A scan of `src/` names its files from there; the reader stands above it, and a question may name a file as they open it.
#[test]
fn a_file_is_named_by_the_path_that_opens_it() {
    let dir = repository("paths");
    let code = std::fs::read_to_string(dir.join("code.rofl")).unwrap().replace("\"src/", "\"");
    std::fs::write(dir.join("code.rofl"), format!("-- root: {}/src\n{code}in(d1, \"a.js\"). in(d2, \"a.js\").\n", dir.display())).unwrap();
    std::fs::write(dir.join("js-callgraph.rofl"), RULES.replace("unused_export", "in_file[code](F, D) :- in(D, F).\nunused_export")).unwrap();
    let by_scan = ask(&dir, &["ask", "in_file[code](\"a.js\", D)"]);
    let by_reader = ask(&dir, &["ask", "in_file[code](\"src/a.js\", D)"]);
    let o = Command::new(env!("CARGO_BIN_EXE_rofl")).current_dir(&dir).env("XDG_CACHE_HOME", dir.join(".cache")).args(["ask", "in_file[code](\"c.js\", D)", "js-callgraph.rofl", "code.rofl"]).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(by_scan.contains("D: src/a.js:1  export function send"), "{by_scan}");
    assert_eq!(by_scan, by_reader);
    assert!(String::from_utf8_lossy(&o.stderr).contains("c.js is not among the files"), "{}", String::from_utf8_lossy(&o.stderr));
}
