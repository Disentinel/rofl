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

/// the macros a text calls, as it writes them: `m`, `a::m`, `$crate::m`
pub fn calls(text: &str) -> Vec<&str> {
    let part = |c: char| c == '_' || c == ':' || c == '$' || c.is_alphanumeric();
    text.match_indices('!')
        .filter(|(i, _)| text[i + 1..].trim_start().starts_with(['(', '[', '{']))
        .map(|(i, _)| &text[text[..i].rfind(|c| !part(c)).map_or(0, |j| j + text[j..].chars().next().unwrap().len_utf8())..i])
        .filter(|n| !n.is_empty() && !n.ends_with(':'))
        .collect()
}
