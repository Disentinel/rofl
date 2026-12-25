//! MODEL LIBRARIES BY NAME, PATH AND VERSION (docs/cli.md, *Model libraries*). A library is a folder with a manifest,
//! `library.rofl`, under `domains/` of a tree (its path there is its domain: `cs/software/code/rust`) or, the old
//! place, `models/lang/NAME/`. `@NAME`, `@DOMAIN` and either with `@REQ` after it (`@rust@^1.2`, `@cs/net@=1.0.0`) ask
//! for one; the manifest's `needs(Name, Other, Req)` asks for others. The answer is one version of each library, its
//! dependencies before it, every file once.
//!
//! The rules are those of Cargo and Go, where they agree, and a refusal where the asking is unclear:
//! - a requirement is Cargo's: `1.2` and `^1.2` up to the next breaking version, `~1.2` the next minor, `=1.2.3` the
//!   one, `>= < <= >` and `*`, joined by commas;
//! - a world holds ONE version of a library (Go's rule, not npm's): two copies would conclude the same relations;
//! - of the versions that meet every requirement on it the highest is taken (Cargo), the tree's own before the
//!   installed one's at the same version (a workspace before the registry);
//! - a name two domains answer is ambiguous and refused, naming both and how to ask for each (pip and Cargo refuse a
//!   name two sources give; npm's silent shadowing is what this avoids); a domain is never ambiguous;
//! - no version meeting every requirement is refused, naming each requirement and who made it (Cargo's report);
//! - a cycle of needs is refused (Cargo), and so is a library whose engine is newer than this one.
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::term::{Heap, TermK};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ver(pub u64, pub u64, pub u64);

impl Ver {
    pub fn parse(s: &str) -> Option<Ver> {
        let s = s.trim().split(['-', '+']).next()?;
        let mut p = s.split('.').map(|x| x.parse::<u64>().ok());
        let a = p.next()??;
        let b = p.next().unwrap_or(Some(0))?;
        let c = p.next().unwrap_or(Some(0))?;
        if p.next().is_some() { return None; }
        Some(Ver(a, b, c))
    }
}

impl std::fmt::Display for Ver {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}.{}.{}", self.0, self.1, self.2) }
}

/// One bound of a requirement: the version compared, and how.
#[derive(Clone, Debug)]
struct Bound { op: &'static str, v: Ver }

/// A requirement as written, and its bounds, all of which a version meets.
#[derive(Clone, Debug)]
pub struct Req { pub text: String, bounds: Vec<Bound> }

impl Req {
    pub fn any() -> Req { Req { text: "*".into(), bounds: Vec::new() } }

    pub fn parse(text: &str) -> Result<Req, String> {
        let text = text.trim();
        let mut bounds = Vec::new();
        for part in text.split(',').map(str::trim) {
            if part == "*" || part.is_empty() && text.is_empty() { continue; }
            let (op, rest) = ["=", ">=", "<=", ">", "<", "^", "~"].iter()
                .filter_map(|o| part.strip_prefix(o).map(|r| (*o, r)))
                .max_by_key(|(o, _)| o.len())
                .unwrap_or(("^", part));
            let bad = || format!("`{text}` is no version requirement: write 1.2, ^1.2, ~1.2, =1.2.3, >=1.2, <2, * or several joined by commas");
            let v = Ver::parse(rest).ok_or_else(bad)?;
            let given = rest.trim().split(['-', '+']).next().unwrap_or("").split('.').count();
            match op {
                "^" => {
                    let upper = if v.0 > 0 || given == 1 { Ver(v.0 + 1, 0, 0) } else if v.1 > 0 || given == 2 { Ver(0, v.1 + 1, 0) } else { Ver(0, 0, v.2 + 1) };
                    bounds.push(Bound { op: ">=", v });
                    bounds.push(Bound { op: "<", v: upper });
                }
                "~" => {
                    let upper = if given == 1 { Ver(v.0 + 1, 0, 0) } else { Ver(v.0, v.1 + 1, 0) };
                    bounds.push(Bound { op: ">=", v });
                    bounds.push(Bound { op: "<", v: upper });
                }
                o => bounds.push(Bound { op: o, v }),
            }
        }
        Ok(Req { text: if text.is_empty() { "*".into() } else { text.into() }, bounds })
    }

    pub fn meets(&self, v: &Ver) -> bool {
        self.bounds.iter().all(|b| match b.op {
            "=" => v == &b.v,
            ">=" => v >= &b.v,
            "<=" => v <= &b.v,
            ">" => v > &b.v,
            _ => v < &b.v,
        })
    }
}

/// A library found in a tree.
#[derive(Clone, Debug)]
pub struct Lib {
    pub name: String,
    pub version: Ver,
    /// its path under `domains/`, or `models/lang/NAME` in the old place
    pub domain: String,
    pub dir: PathBuf,
    pub needs_engine: Option<String>,
    pub files: Option<String>,
    pub needs: Vec<(String, Req)>,
    pub scanner: Option<String>,
}

fn fact_args(h: &Heap, args: &[crate::term::Term]) -> Vec<String> {
    args.iter().map(|t| match t.kind() {
        TermK::Atom(s) | TermK::Str(s) => h.name(s).to_string(),
        TermK::Int(i) => i.to_string(),
        _ => String::new(),
    }).collect()
}

/// The manifest at `dir/library.rofl`, its domain said by the caller.
pub fn read_manifest(dir: &Path, domain: &str) -> Result<Lib, String> {
    let path = dir.join("library.rofl");
    let text = super::read_file(&path)?;
    let mut h = Heap::default();
    let clauses = crate::rofl_parse::parse(&mut h, &text).map_err(|e| format!("{}: {e}", path.display()))?;
    let facts: Vec<(String, Vec<String>)> = clauses.iter().filter(|c| c.body.is_empty())
        .map(|c| (h.name(c.head.rel).to_string(), fact_args(&h, &c.head.args))).collect();
    let one = |rel: &str| facts.iter().find(|(r, _)| r == rel).map(|(_, a)| a.clone());
    let lib = one("library").ok_or_else(|| format!("{}: no library(Name, Version)", path.display()))?;
    let (name, version) = (lib.first().cloned().unwrap_or_default(), lib.get(1).cloned().unwrap_or_default());
    let version = Ver::parse(&version).ok_or_else(|| format!("{}: `{version}` is no version (write 1.2.3)", path.display()))?;
    let mut needs = Vec::new();
    for (r, a) in &facts {
        if r == "needs" && a.first() == Some(&name) {
            let other = a.get(1).cloned().ok_or_else(|| format!("{}: needs({name}, Other, Req) names no Other", path.display()))?;
            let req = match a.get(2) { Some(t) => Req::parse(t).map_err(|e| format!("{}: needs({name}, {other}): {e}", path.display()))?, None => Req::any() };
            needs.push((other, req));
        }
    }
    Ok(Lib {
        needs_engine: one("needs_engine").and_then(|a| a.get(1).cloned()),
        files: one("files").and_then(|a| a.get(1).cloned()),
        scanner: one("scanner").and_then(|a| a.get(1).cloned()),
        name, version, domain: domain.to_string(), dir: dir.to_path_buf(), needs,
    })
}

fn walk(dir: &Path, root: &Path, depth: usize, out: &mut Vec<Result<Lib, String>>) {
    if depth == 0 { return; }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut subs: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    subs.sort();
    if dir.join("library.rofl").is_file() {
        let domain = dir.strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        out.push(read_manifest(dir, &domain));
    }
    for s in subs {
        let n = s.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if n.starts_with('.') || n == "target" || n == "node_modules" { continue; }
        walk(&s, root, depth - 1, out);
    }
}

/// Every library of the trees, in their order: `domains/**/library.rofl`, then `models/lang/*/library.rofl`.
pub fn found(roots: &[PathBuf]) -> Result<Vec<(usize, Lib)>, String> {
    let mut out = Vec::new();
    for (i, root) in roots.iter().enumerate() {
        let mut libs = Vec::new();
        let d = root.join("domains");
        walk(&d, &d, 10, &mut libs);
        if let Ok(rd) = std::fs::read_dir(root.join("models/lang")) {
            let mut dirs: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.join("library.rofl").is_file()).collect();
            dirs.sort();
            for dir in dirs {
                let domain = format!("models/lang/{}", dir.file_name().unwrap().to_string_lossy());
                libs.push(read_manifest(&dir, &domain));
            }
        }
        for l in libs { out.push((i, l?)); }
    }
    Ok(out)
}

/// What a request names: a domain (a path, or a name only one domain answers).
fn domain_of(libs: &[(usize, Lib)], ask: &str, who: &str) -> Result<String, String> {
    if ask.contains('/') {
        return if libs.iter().any(|(_, l)| l.domain == ask) { Ok(ask.to_string()) } else {
            Err(format!("{who}: no library at the domain {ask} (domains/{ask}/library.rofl) in this tree or the one rofl came with"))
        };
    }
    let mut ds: Vec<&str> = libs.iter().filter(|(_, l)| l.name == ask).map(|(_, l)| l.domain.as_str()).collect();
    ds.sort();
    ds.dedup();
    match ds.as_slice() {
        [] => Err(format!("{who}: no library named {ask} in this tree or the one rofl came with")),
        [d] => Ok(d.to_string()),
        many => Err(format!("{who}: the name {ask} is ambiguous, {} domains have a library of that name: {}; ask for one by its domain: {}",
            many.len(), many.join(", "), many.iter().map(|d| format!("@{d}")).collect::<Vec<_>>().join(" or "))),
    }
}

/// The libraries a world asks for, each with what it asks (`*` for any), resolved: the chosen libraries, their
/// dependencies before them.
pub fn resolve(asks: &[(String, Req)], roots: &[PathBuf], engine: &str) -> Result<Vec<Lib>, String> {
    let libs = found(roots)?;
    let top: Vec<(String, Req, String)> = asks.iter().map(|(a, r)| {
        let who = if r.text == "*" { format!("@{a}") } else { format!("@{a}@{}", r.text) };
        domain_of(&libs, a, &who).map(|d| (d, r.clone(), who))
    }).collect::<Result<_, _>>()?;
    let mut chosen: HashMap<String, usize> = HashMap::new();
    for _ in 0..64 {
        // every requirement on a domain: what was asked, and what each chosen library needs
        let mut reqs: Vec<(String, Req, String)> = top.clone();
        let mut order: Vec<String> = top.iter().map(|(d, _, _)| d.clone()).collect();
        let mut seen: HashSet<String> = order.iter().cloned().collect();
        let mut k = 0;
        while k < order.len() {
            if let Some(&i) = chosen.get(&order[k]) {
                let l = &libs[i].1;
                for (other, req) in &l.needs {
                    let who = format!("{} {} (domains/{}) needs {other} {}", l.name, l.version, l.domain, req.text);
                    let d = domain_of(&libs, other, &who)?;
                    reqs.push((d.clone(), req.clone(), who));
                    if seen.insert(d.clone()) { order.push(d); }
                }
            }
            k += 1;
        }
        let mut next: HashMap<String, usize> = HashMap::new();
        for d in &order {
            let on: Vec<&(String, Req, String)> = reqs.iter().filter(|(x, _, _)| x == d).collect();
            let pick = libs.iter().enumerate().filter(|(_, (_, l))| &l.domain == d && on.iter().all(|(_, r, _)| r.meets(&l.version)))
                .max_by(|(_, (ra, a)), (_, (rb, b))| a.version.cmp(&b.version).then(rb.cmp(ra))).map(|(i, _)| i);
            match pick {
                Some(i) => { next.insert(d.clone(), i); }
                None => {
                    let have: Vec<String> = libs.iter().filter(|(_, l)| &l.domain == d).map(|(r, l)| format!("{} in {}", l.version, roots[*r].display())).collect();
                    return Err(format!("no version of the library at {d} meets every requirement on it:\n{}\n  versions there: {}",
                        on.iter().map(|(_, r, w)| format!("  {} (by {w})", r.text)).collect::<Vec<_>>().join("\n"), have.join(", ")));
                }
            }
        }
        if next == chosen {
            return order_and_check(&libs, &chosen, &top, engine);
        }
        chosen = next;
    }
    Err("the libraries asked for do not settle on one version each: a requirement moves with the version chosen".into())
}

fn order_and_check(libs: &[(usize, Lib)], chosen: &HashMap<String, usize>, top: &[(String, Req, String)], engine: &str) -> Result<Vec<Lib>, String> {
    let mut by_name: HashMap<&str, &str> = HashMap::new();
    // (in order, so that one world is refused in one way)
    let mut named: Vec<(&String, &usize)> = chosen.iter().collect();
    named.sort();
    for (_, i) in &named {
        let l = &libs[**i].1;
        if let Some(other) = by_name.insert(l.name.as_str(), l.domain.as_str()) {
            return Err(format!("two libraries named {} in one world, at {other} and at {}: their relations would be one; ask for one", l.name, l.domain));
        }
    }
    for (_, i) in &named {
        let l = &libs[**i].1;
        if let Some(needs) = &l.needs_engine {
            if super::version_key(engine) < super::version_key(needs) {
                return Err(format!("@{}: the library {} needs the engine {needs} or later, and this is {engine}", l.name, l.dir.join("library.rofl").display()));
            }
        }
    }
    // dependencies first: a depth-first walk from what was asked, in the order asked
    let dom = |name: &str| libs.iter().map(|(_, l)| l).find(|l| l.name == name || l.domain == name).map(|l| l.domain.clone());
    let mut out: Vec<String> = Vec::new();
    let mut path: Vec<String> = Vec::new();
    fn visit(d: &str, libs: &[(usize, Lib)], chosen: &HashMap<String, usize>, dom: &dyn Fn(&str) -> Option<String>, path: &mut Vec<String>, out: &mut Vec<String>) -> Result<(), String> {
        if out.iter().any(|x| x == d) { return Ok(()); }
        if let Some(k) = path.iter().position(|x| x == d) {
            let mut cyc: Vec<String> = path[k..].iter().map(|x| libs[chosen[x]].1.name.clone()).collect();
            cyc.push(libs[chosen[d]].1.name.clone());
            return Err(format!("the libraries need each other in a cycle: {}", cyc.join(" -> ")));
        }
        path.push(d.to_string());
        let l = &libs[chosen[d]].1;
        let mut ds: Vec<String> = Vec::new();
        for (other, _) in &l.needs {
            let od = if other.contains('/') { Some(other.clone()) } else { chosen.keys().find(|k| libs[chosen[*k]].1.name == *other).cloned().or_else(|| dom(other)) };
            if let Some(od) = od { ds.push(od); }
        }
        for od in ds { visit(&od, libs, chosen, dom, path, out)?; }
        path.pop();
        out.push(d.to_string());
        Ok(())
    }
    for (d, _, _) in top { visit(d, libs, chosen, &dom, &mut path, &mut out)?; }
    Ok(out.iter().map(|d| libs[chosen[d]].1.clone()).collect())
}

/// The files of the libraries, in order, each once. Libraries chosen from two trees share files by their path in the
/// tree (boot.rofl): such a file is one, the installed tree's, whose engine reads it.
pub fn files_of(chosen: &[Lib]) -> Result<Vec<PathBuf>, String> {
    let ours = super::installed_tree().map(|t| t.canonicalize().unwrap_or(t));
    let mut out: Vec<PathBuf> = Vec::new();
    let mut seen: HashMap<PathBuf, usize> = HashMap::new();
    for l in chosen {
        let Some(list) = &l.files else { continue };
        let tree = l.dir.ancestors().nth(Path::new("domains").join(&l.domain).components().count());
        let text = super::read_file(&l.dir.join(list))?;
        for f in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("--")) {
            let p = super::normal(&l.dir.join(f));
            let of_tree = tree.and_then(|t| p.strip_prefix(t).ok()).map_or_else(|| p.clone(), Path::to_path_buf);
            match seen.get(&of_tree) {
                None => { seen.insert(of_tree, out.len()); out.push(p); }
                Some(&at) if out[at] != p && ours.as_deref().is_some_and(|o| p.starts_with(o)) => out[at] = p,
                Some(_) => {}
            }
        }
    }
    Ok(out)
}

/// `NAME`, `DOMAIN`, `NAME@REQ` or `DOMAIN@REQ`: what is asked and the requirement on it.
pub fn parse_ask(a: &str) -> Result<(String, Req), String> {
    match a.split_once('@') {
        Some((n, r)) => Ok((n.to_string(), Req::parse(r).map_err(|e| format!("@{a}: {e}"))?)),
        None => Ok((a.to_string(), Req::any())),
    }
}
