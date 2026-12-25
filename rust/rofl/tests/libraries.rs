//! Model libraries resolved by name, domain and version (rust/rofl/src/md/libs.rs, docs/cli.md *Model libraries*):
//! one version each, dependencies first, every file once, and a refusal wherever the asking is unclear.
use rofl::md::libs::{resolve, files_of, parse_ask, Req, Ver};
use std::path::{Path, PathBuf};

struct Tree(PathBuf);

impl Tree {
    fn new(tag: &str) -> Tree {
        let d = std::env::temp_dir().join(format!("rofl-libs-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Tree(d)
    }
    /// a library at domains/DOMAIN: its manifest's facts beyond library/files, and one rule file named after it
    fn lib(&self, domain: &str, name: &str, version: &str, more: &str) -> &Tree {
        let dir = self.0.join("domains").join(domain);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("library.rofl"), format!("library({name}, \"{version}\").\nfiles({name}, \"{name}.files\").\n{more}")).unwrap();
        std::fs::write(dir.join(format!("{name}.files")), format!("{name}.rofl\n../shared.rofl\n")).unwrap();
        std::fs::write(dir.join(format!("{name}.rofl")), "").unwrap();
        self
    }
}

impl Drop for Tree {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn ask(asks: &[&str], roots: &[&Tree]) -> Result<Vec<String>, String> {
    let asks: Vec<(String, Req)> = asks.iter().map(|a| parse_ask(a).unwrap()).collect();
    let roots: Vec<PathBuf> = roots.iter().map(|t| t.0.clone()).collect();
    resolve(&asks, &roots, "9.9.9").map(|ls| ls.iter().map(|l| format!("{} {}", l.name, l.version)).collect())
}

fn rel(root: &Path, p: &Path) -> String { p.strip_prefix(root).unwrap().to_string_lossy().into_owned() }

#[test]
fn a_requirement_reads_as_cargo_reads_it() {
    let m = |r: &str, v: &str| Req::parse(r).unwrap().meets(&Ver::parse(v).unwrap());
    assert!(m("1.2", "1.9.0") && !m("1.2", "2.0.0") && !m("1.2", "1.1.9"));
    assert!(m("^0.2", "0.2.5") && !m("^0.2", "0.3.0"));
    assert!(m("^0.0.3", "0.0.3") && !m("^0.0.3", "0.0.4"));
    assert!(m("~1.2", "1.2.9") && !m("~1.2", "1.3.0"));
    assert!(m("=1.2.3", "1.2.3") && !m("=1.2.3", "1.2.4"));
    assert!(m(">=1.2, <1.5", "1.4.0") && !m(">=1.2, <1.5", "1.5.0"));
    assert!(m("*", "0.0.1"));
    assert!(Req::parse("one").is_err());
}

#[test]
fn a_dependency_comes_first_and_once() {
    let t = Tree::new("diamond");
    t.lib("cs/roles", "roles", "1.0.0", "")
        .lib("cs/lang/js", "js", "1.0.0", "needs(js, roles, \"^1.0\").\n")
        .lib("cs/lang/rust", "rust", "1.0.0", "needs(rust, roles).\n");
    std::fs::write(t.0.join("domains/cs/shared.rofl"), "").unwrap();
    std::fs::write(t.0.join("domains/cs/lang/shared.rofl"), "").unwrap();
    assert_eq!(ask(&["js", "rust"], &[&t]).unwrap(), ["roles 1.0.0", "js 1.0.0", "rust 1.0.0"]);
    let roots = [t.0.clone()];
    let chosen = resolve(&[parse_ask("js").unwrap(), parse_ask("rust").unwrap()], &roots, "9.9.9").unwrap();
    let files: Vec<String> = files_of(&chosen).unwrap().iter().map(|p| rel(&t.0, p)).collect();
    assert_eq!(files, ["domains/cs/roles/roles.rofl", "domains/cs/shared.rofl", "domains/cs/lang/js/js.rofl", "domains/cs/lang/shared.rofl", "domains/cs/lang/rust/rust.rofl"]);
}

#[test]
fn a_name_two_domains_answer_is_refused_and_a_domain_is_not() {
    let t = Tree::new("ambiguous");
    t.lib("cs/net", "net", "1.0.0", "").lib("bio/net", "net", "2.0.0", "");
    let e = ask(&["net"], &[&t]).unwrap_err();
    assert!(e.contains("ambiguous") && e.contains("@bio/net") && e.contains("@cs/net"), "{e}");
    assert_eq!(ask(&["cs/net"], &[&t]).unwrap(), ["net 1.0.0"]);
    let e = ask(&["cs/net", "bio/net"], &[&t]).unwrap_err();
    assert!(e.contains("two libraries named net"), "{e}");
}

#[test]
fn the_highest_version_that_meets_every_requirement_is_taken() {
    let (here, installed) = (Tree::new("here"), Tree::new("installed"));
    here.lib("cs/x", "x", "1.0.0", "");
    installed.lib("cs/x", "x", "1.2.0", "");
    assert_eq!(ask(&["x"], &[&here, &installed]).unwrap(), ["x 1.2.0"]);
    assert_eq!(ask(&["x@=1.0.0"], &[&here, &installed]).unwrap(), ["x 1.0.0"]);
    let e = ask(&["x@^2"], &[&here, &installed]).unwrap_err();
    assert!(e.contains("^2 (by @x@^2)") && e.contains("1.0.0 in") && e.contains("1.2.0 in"), "{e}");
}

#[test]
fn the_same_version_is_the_trees_own() {
    let (here, installed) = (Tree::new("same-here"), Tree::new("same-installed"));
    here.lib("cs/x", "x", "1.0.0", "");
    installed.lib("cs/x", "x", "1.0.0", "");
    let roots = [here.0.clone(), installed.0.clone()];
    let chosen = resolve(&[parse_ask("x").unwrap()], &roots, "9.9.9").unwrap();
    assert!(chosen[0].dir.starts_with(&here.0));
}

/// An engine newer than the checkout it is asked in: one library of each tree, and one file both name.
#[test]
fn a_file_two_trees_share_is_read_once() {
    let (here, installed) = (Tree::new("share-here"), Tree::new("share-installed"));
    here.lib("x", "x", "1.0.0", "needs(x, base, \"^1\").\n").lib("base", "base", "1.0.0", "");
    installed.lib("x", "x", "1.1.0", "needs(x, base, \"^1\").\n").lib("base", "base", "1.0.0", "");
    let files = files_of(&resolve(&[parse_ask("x").unwrap()], &[here.0.clone(), installed.0.clone()], "9.9.9").unwrap()).unwrap();
    assert_eq!(files, [here.0.join("domains/base/base.rofl"), here.0.join("domains/shared.rofl"), installed.0.join("domains/x/x.rofl")]);
}

#[test]
fn requirements_no_version_meets_are_refused_naming_who_made_them() {
    let t = Tree::new("conflict");
    t.lib("cs/c", "c", "1.4.0", "").lib("cs/a", "a", "1.0.0", "needs(a, c, \"^1.2\").\n").lib("cs/b", "b", "1.0.0", "needs(b, c, \">=1.5\").\n");
    let e = ask(&["a", "b"], &[&t]).unwrap_err();
    assert!(e.contains("^1.2 (by a 1.0.0") && e.contains(">=1.5 (by b 1.0.0") && e.contains("versions there: 1.4.0"), "{e}");
    assert_eq!(ask(&["a"], &[&t]).unwrap(), ["c 1.4.0", "a 1.0.0"]);
}

#[test]
fn a_cycle_of_needs_is_refused() {
    let t = Tree::new("cycle");
    t.lib("cs/a", "a", "1.0.0", "needs(a, b).\n").lib("cs/b", "b", "1.0.0", "needs(b, a).\n");
    let e = ask(&["a"], &[&t]).unwrap_err();
    assert!(e.contains("cycle: a -> b -> a"), "{e}");
}

#[test]
fn a_library_for_a_newer_engine_is_refused_saying_both() {
    let t = Tree::new("engine");
    t.lib("cs/a", "a", "1.0.0", "needs_engine(a, \"10.0.0\").\n");
    let e = ask(&["a"], &[&t]).unwrap_err();
    assert!(e.contains("needs the engine 10.0.0") && e.contains("this is 9.9.9"), "{e}");
}

#[test]
fn nothing_by_that_name_or_domain_is_said() {
    let t = Tree::new("none");
    t.lib("cs/a", "a", "1.0.0", "needs(a, zz).\n");
    assert!(ask(&["q"], &[&t]).unwrap_err().contains("no library named q"));
    assert!(ask(&["cs/q"], &[&t]).unwrap_err().contains("no library at the domain cs/q"));
    let e = ask(&["a"], &[&t]).unwrap_err();
    assert!(e.contains("a 1.0.0 (domains/cs/a) needs zz") && e.contains("no library named zz"), "{e}");
}
