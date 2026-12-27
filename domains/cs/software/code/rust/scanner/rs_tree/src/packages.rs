//! The packages a tree is built with, as its `Cargo.lock` says them, and where cargo keeps their sources.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Package {
    /// as code says it, `my_crate`
    pub name: String,
    /// `my-crate-1.2.3`
    pub full: String,
    pub deps: Vec<usize>,
    /// `None` where this machine has not its sources
    pub dir: Option<PathBuf>,
}

/// The `Cargo.lock` that stands over the tree.
pub fn lock(dir: &Path) -> Option<PathBuf> {
    dir.canonicalize().ok()?.ancestors().map(|d| d.join("Cargo.lock")).find(|f| f.is_file())
}

/// The packages, the tree itself first, with what every package of its own workspace names as a dependency. The tree
/// alone where no `Cargo.lock` stands over it.
pub fn locked(dir: &Path) -> Vec<Package> {
    let mut out = vec![Package { name: "crate".into(), full: String::new(), deps: Vec::new(), dir: None }];
    let Some(lock) = lock(dir).and_then(|f| std::fs::read_to_string(f).ok()) else { return out };
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cargo")));
    let kept: Vec<PathBuf> = home.and_then(|h| std::fs::read_dir(h.join("registry/src")).ok()).map(|es| es.filter_map(|e| Some(e.ok()?.path())).collect()).unwrap_or_default();
    let (mut at, mut wants) = (HashMap::new(), vec![Vec::new()]);
    for part in lock.split("[[package]]").skip(1) {
        let says = |key: &str| part.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(" = \"")?.strip_suffix('"'));
        let (Some(name), Some(version)) = (says("name"), says("version")) else { continue };
        let deps = part.lines().filter_map(|l| l.strip_prefix(" \"")?.strip_suffix("\","));
        if says("source").is_none() {
            wants[0].extend(deps);
            continue;
        }
        let full = format!("{name}-{version}");
        let dir = kept.iter().map(|k| k.join(&full)).find(|d| d.is_dir());
        at.insert(name.to_string(), out.len());
        at.insert(format!("{name} {version}"), out.len());
        out.push(Package { name: name.replace('-', "_"), full, deps: Vec::new(), dir });
        wants.push(deps.collect());
    }
    for (p, wants) in out.iter_mut().zip(wants) {
        // `name`, or `name version` where the lock holds two of the name, and the registry after them
        p.deps = wants.iter().filter_map(|w| at.get(w.split(" (").next()?).copied()).collect();
        p.deps.sort();
        p.deps.dedup();
    }
    out
}

/// The `Cargo.toml` a file is built by: the nearest over it.
pub fn manifest(file: &Path) -> Option<PathBuf> {
    file.ancestors().skip(1).map(|d| d.join("Cargo.toml")).find(|f| f.is_file())
}

/// The value of a key of a table of a manifest, as written: `edition = ".."`, and `edition.workspace = ..` by its whole key.
fn says<'a>(toml: &'a str, table: &str, key: &str) -> Option<&'a str> {
    let mut lines = toml.lines().map(|l| l.split('#').next().unwrap().trim()).skip_while(|l| *l != table).skip(1).take_while(|l| !l.starts_with('['));
    lines.find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim()))
}

/// The edition of the package of `toml`, 2015 where it says none, and the workspace's manifest where that one says it.
pub fn edition(toml: &Path) -> Option<(u32, Option<PathBuf>)> {
    let year = |v: &str| v.trim_matches(['"', '\'']).parse().ok();
    let text = std::fs::read_to_string(toml).ok()?;
    if !text.lines().any(|l| l.split('#').next().unwrap().trim() == "[package]") {
        return None;
    }
    let of_workspace = says(&text, "[package]", "edition.workspace").is_some();
    match says(&text, "[package]", "edition") {
        Some(v) if !v.starts_with('{') => return Some((year(v)?, None)),
        None if !of_workspace => return Some((2015, None)),
        _ => {}
    }
    let given = says(&text, "[package]", "workspace").map(|w| toml.with_file_name(w.trim_matches('"')).join("Cargo.toml"));
    let over = toml.ancestors().skip(1).map(|d| d.join("Cargo.toml"));
    given.into_iter().chain(over).find_map(|w| {
        let text = std::fs::read_to_string(&w).ok()?;
        Some((year(says(&text, "[workspace.package]", "edition")?)?, Some(w).filter(|w| w != toml)))
    })
}

/// The library of the package of `toml` that `file` is a part of: what lies beside its root, but for the programs
pub fn of_library(file: &Path, toml: &Path, libs: &HashMap<PathBuf, String>) -> Option<String> {
    let (root, name) = libs.iter().find(|(root, _)| toml.parent().is_some_and(|d| root.starts_with(d)) && root.parent().is_some_and(|d| file.starts_with(d)))?;
    let within = file.strip_prefix(root.parent()?).ok()?;
    let apart = ["bin", "tests", "benches", "examples", "main.rs", "build.rs"];
    (!apart.iter().any(|a| within.starts_with(a) && !root.ends_with(a))).then(|| name.clone())
}

/// The conditions a build script may set, `cargo:rustc-cfg=NAME`; `*` where it writes the name by a rule of its own.
pub fn build_cfgs(script: &str) -> Vec<String> {
    let word = |t: &str| t.chars().take_while(|c| *c == '_' || c.is_alphanumeric()).collect::<String>();
    let said = script.split("rustc-cfg=").skip(1).map(word).map(|w| if w.is_empty() { "*".into() } else { w });
    // autocfg's `emit_rustc_version(1, 75)` sets `rustc_1_75`, and `emit_path_cfg("..", "has_x")` its last word
    let version = script.split("emit_rustc_version(").skip(1).filter_map(|t| Some(format!("rustc_{}", t.split_once(')')?.0.replace(|c: char| c.is_whitespace(), "").replace(',', "_"))));
    let probed = script.split("_cfg(").skip(1).filter_map(|t| t.split_once(");")?.0.rsplit('"').nth(1).map(word));
    said.chain(version).chain(probed).collect()
}

/// The features a `Cargo.toml` has on where none is asked for: `default`, and what each of them turns on.
pub fn features(toml: &str) -> Vec<String> {
    let mut of: HashMap<&str, Vec<&str>> = HashMap::new();
    let (mut here, mut name) = (false, "");
    for line in toml.lines().map(|l| l.split('#').next().unwrap().trim()) {
        if line.starts_with('[') && name.is_empty() {
            here = line == "[features]";
            continue;
        }
        let list = match line.split_once('=') {
            Some((k, v)) if here && name.is_empty() => {
                name = k.trim().trim_matches('"');
                v
            }
            _ => line,
        };
        if name.is_empty() {
            continue;
        }
        of.entry(name).or_default().extend(list.split('"').skip(1).step_by(2));
        if list.contains(']') {
            name = "";
        }
    }
    let mut on = vec!["default"];
    let mut i = 0;
    while i < on.len() {
        // `dep:x` turns on a package, `x/f` a feature of one: neither is a feature of this crate, but `x/f` turns x on
        for f in of.get(on[i]).into_iter().flatten().filter(|f| !f.starts_with("dep:")).map(|f| f.split('/').next().unwrap()).filter(|f| !f.ends_with('?')) {
            if !on.contains(&f) {
                on.push(f);
            }
        }
        i += 1;
    }
    on.sort_unstable();
    on.into_iter().map(String::from).collect()
}

/// The manifests of the crates scanned: each folder's of the tree, and the nearest one above it.
pub fn manifests(dir: &Path, dirs: &[String]) -> Vec<PathBuf> {
    let Ok(abs) = dir.canonicalize() else { return Vec::new() };
    let of = |d: &Path| Some(d.join("Cargo.toml")).filter(|f| f.is_file());
    let mut out: Vec<PathBuf> = dirs.iter().filter_map(|d| of(&abs.join(d))).collect();
    if of(&abs).is_none() {
        out.extend(abs.ancestors().find_map(of));
    }
    out
}

/// The library a manifest makes: the name other crates call it by, and the file of its root.
pub fn library(manifest: &Path) -> Option<(String, PathBuf)> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let says = |section: &str, key: &str| {
        let lines = text.lines().map(str::trim).skip_while(|l| *l != section).skip(1).take_while(|l| !l.starts_with('['));
        let value = lines.filter_map(|l| l.strip_prefix(key)?.trim_start().strip_prefix('=')).next()?;
        value.trim().strip_prefix('"')?.split('"').next().map(str::to_string)
    };
    let name = says("[lib]", "name").or_else(|| says("[package]", "name"))?.replace('-', "_");
    Some((name, manifest.parent()?.join(says("[lib]", "path").unwrap_or("src/lib.rs".into()))))
}

/// the macros a text calls, as it writes them: `m`, `a::m`, `$crate::m`
pub fn calls(text: &str) -> Vec<&str> {
    let part = |c: char| c == '_' || c == ':' || c == '$' || c.is_alphanumeric();
    text.match_indices('!')
        .filter(|(i, _)| text[i + 1..].trim_start().starts_with(['(', '[', '{']))
        .map(|(i, _)| &text[text[..i].rfind(|c| !part(c)).map_or(0, |j| j + text[j..].chars().next().unwrap().len_utf8())..i])
        .filter(|n| !n.is_empty() && !n.ends_with(':'))
        .collect()
}
