//! The code a notebook reads (`code:`): the files its globs name, scanned by oxc_scan in one run, the host's facts of their paths, and
//! a node as the code writes it. The port of notebook/cli.ts `inputs` and playground/host.ts `codeFacts` and `labelNodes`.
use super::rx;
use crate::session::Session;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The code files by their name in the notebook, in the order the globs found them, and the data files beside them.
pub struct Code { pub files: Vec<(String, String)>, pub data: Vec<String>, pub errors: Vec<String>, pub outside: Vec<String> }

fn normal(p: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for s in p.split('/') {
        if s == ".." && out.last().is_some_and(|l| *l != "..") { out.pop(); } else if s != "." && !s.is_empty() { out.push(s); }
    }
    format!("{}{}", if p.starts_with('/') { "/" } else { "" }, out.join("/"))
}

fn home() -> String { std::env::var("HOME").unwrap_or_default() }

/// A path the front matter names, from the notebook's folder: relative to it, absolute, or from home.
fn at(dir: &str, p: &str) -> String {
    let p = if p == "~" || p.starts_with("~/") { format!("{}{}", home(), &p[1..]) } else { p.to_string() };
    normal(&if p.starts_with('/') { p } else { format!("{dir}/{p}") })
}

/// notebook/front.ts `globRe`: `*`, `?` and `**` as a pattern over paths.
fn glob_re(g: &str) -> regex::Regex {
    let segs: Vec<String> = normal(g).split('/').map(|s| if s == "**" { "\u{0}".to_string() } else {
        regex::escape(s).replace("\\*", "[^/]*").replace("\\?", "[^/]")
    }).collect();
    let body = segs.join("/").replace("\u{0}/", "(?:.*/)?").replace('\u{0}', ".*");
    regex::Regex::new(&format!("^{body}$")).unwrap()
}

/// The files a glob names, sorted.
fn glob(pattern: &str) -> Vec<String> {
    let segs: Vec<&str> = pattern.split('/').collect();
    let fixed = segs.iter().take_while(|s| !s.contains(['*', '?'])).count();
    if fixed == segs.len() { return if Path::new(pattern).is_file() { vec![pattern.to_string()] } else { Vec::new() }; }
    let base = segs[..fixed].join("/");
    let deep = segs[fixed..].contains(&"**");
    let depth = segs.len() - fixed;
    let re = glob_re(pattern);
    let mut out = Vec::new();
    fn walk(dir: &Path, left: usize, deep: bool, re: &regex::Regex, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') { continue; }
            let p = e.path();
            let s = p.to_string_lossy().into_owned();
            let Ok(ft) = std::fs::metadata(&p) else { continue };
            if ft.is_file() && re.is_match(&s) { out.push(s); } else if ft.is_dir() && (deep || left > 1) { walk(&p, left.saturating_sub(1), deep, re, out); }
        }
    }
    walk(Path::new(if base.is_empty() { "/" } else { &base }), depth, deep, &re, &mut out);
    out.sort();
    out
}

/// notebook/front.ts `codeNames`: a file's path from the deepest folder holding the notebook and every code file.
fn code_names(nb: &str, paths: &[String]) -> Vec<String> {
    let dirs: Vec<Vec<String>> = std::iter::once(nb).chain(paths.iter().map(String::as_str)).map(|p| {
        let v: Vec<String> = normal(p).split('/').map(str::to_string).collect();
        v[..v.len() - 1].to_vec()
    }).collect();
    let mut n = 0;
    while dirs.iter().all(|d| n < d.len() && d[n] == dirs[0][n]) { n += 1; }
    paths.iter().map(|p| normal(p).split('/').skip(n).collect::<Vec<_>>().join("/")).collect()
}

/// Every file `code:` names, read; what could not be read is said. `reads`: the notebook's `reads:` that are paths.
pub fn code_of(nb: &Path, code: &[String], reads: &[String], root: &Path) -> Code {
    let nb_s = nb.to_string_lossy().into_owned();
    let dir = normal(&nb_s[..nb_s.rfind('/').unwrap_or(0)]);
    let (mut errors, mut found) = (Vec::new(), Vec::new());
    for g in code {
        let hits = glob(&at(&dir, g));
        if hits.is_empty() { errors.push(format!("code: {g} names no file")); }
        found.extend(hits);
    }
    let names = code_names(&nb_s, &found);
    let mut files: Vec<(String, String)> = Vec::new();
    let mut paths: HashMap<String, String> = HashMap::new();
    for (p, name) in found.iter().zip(&names) {
        match std::fs::read_to_string(p) {
            Ok(t) => { files.retain(|f| f.0 != *name); files.push((name.clone(), t)); }
            Err(e) => {
                let r = p.strip_prefix(&format!("{}/", root.display())).unwrap_or(p);
                errors.push(format!("{r}: {e}"));
            }
        }
        paths.insert(name.clone(), p.clone());
    }
    let reaches = |p: &str| { let r = normal(&at(&dir, p)); !(r == dir || r.starts_with(&format!("{dir}/"))) };
    let outside = reads.iter().filter(|r| !r.starts_with("rofl:") && !r.starts_with('@')).chain(code).filter(|p| reaches(p)).cloned().collect();
    let data = data_files(&paths, &files);
    Code { files, data, errors, outside }
}

/// notebook/cli.ts `dataFiles`: the files a relative specifier names that exist and are not code, by their name in the notebook.
fn data_files(paths: &HashMap<String, String>, code: &[(String, String)]) -> Vec<String> {
    let is_code = |f: &str| rx::test(r"\.[cm]?[jt]sx?$", f);
    let mut out: Vec<String> = Vec::new();
    for (name, text) in code {
        let p = &paths[name];
        let root = &p[..p.len() - name.len()];
        let here = &p[..p.rfind('/').unwrap_or(0)];
        let specs = [r#"(?:\brequire\s*\(\s*|\bimport\s*\(\s*|\bfrom\s+|\bimport\s+)'(\.\.?(?:/[^'"]*)?)'"#, r#"(?:\brequire\s*\(\s*|\bimport\s*\(\s*|\bfrom\s+|\bimport\s+)"(\.\.?(?:/[^'"]*)?)""#];
        let mut found: Vec<(usize, String)> = specs.iter().flat_map(|re| regex::Regex::new(re).unwrap().captures_iter(text).map(|c| (c.get(0).unwrap().start(), c[1].to_string())).collect::<Vec<_>>()).collect();
        found.sort();
        for (_, spec) in found {
            let p = normal(&format!("{here}/{spec}"));
            for f in [p.clone(), format!("{p}.json")] {
                let Some(rel) = f.strip_prefix(root) else { continue };
                if is_code(&f) || !Path::new(&f).is_file() { continue; }
                if !out.iter().any(|x| x == rel) { out.push(rel.to_string()); }
            }
        }
    }
    out.sort();
    out
}

/// oxc_scan: beside the scanner's sources in the tree, in the tree's `bin`, beside the engine, or on the PATH.
fn scanner(root: &Path) -> PathBuf {
    let exe = format!("oxc_scan{}", std::env::consts::EXE_SUFFIX);
    let tree = [root.join("domains/cs/software/code/js/scanner/oxc_scan/target/release").join(&exe), root.join("bin").join(&exe)];
    let beside = std::env::current_exe().ok().and_then(|m| m.parent().map(|d| d.join(&exe)));
    tree.into_iter().chain(beside).find(|p| p.is_file()).unwrap_or_else(|| exe.into())
}

/// The facts of the code in the column form, every file scanned in one run (`oxc_scan --no-start --columns`), each file a table of its own.
pub fn scan(root: &Path, files: &[(String, String)]) -> Result<String, String> {
    if files.is_empty() { return Ok(String::new()); }
    let dir = std::env::temp_dir().join(format!("rofl-nb-{}-{}", std::process::id(), crate::store::fnv64(&files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>().join("\0"))));
    let run = || -> Result<String, String> {
        for (name, src) in files {
            let t = dir.join(name);
            if let Some(p) = t.parent() { std::fs::create_dir_all(p).map_err(|e| e.to_string())?; }
            std::fs::write(&t, src).map_err(|e| e.to_string())?;
        }
        let o = std::process::Command::new(scanner(root)).arg("--no-start").arg("--columns").arg(&dir).args(files.iter().map(|f| &f.0))
            .stdin(std::process::Stdio::null()).output().map_err(|e| format!("oxc_scan: {e}"))?;
        if !matches!(o.status.code(), Some(0) | Some(2)) {
            let err = String::from_utf8_lossy(&o.stderr);
            return Err(format!("oxc_scan: {}", if err.trim().is_empty() { format!("exit {:?}", o.status.code()) } else { err.trim().to_string() }));
        }
        let out = String::from_utf8(o.stdout).map_err(|_| "oxc_scan printed bytes that are not UTF-8".to_string())?;
        let from = regex::Regex::new(r"(?m)^T \d+$").unwrap().find(&out).map_or(out.len(), |m| m.start());
        Ok(format!("{}\n{}", crate::rofl_parse::COLUMNS, &out[from..]))
    };
    let r = run();
    let _ = std::fs::remove_dir_all(&dir);
    r
}

/// domains/cs/software/code/js/scanner/host_facts.ts: the files and folders there are, which no AST sees.
pub fn host_facts(paths: &[String]) -> String {
    let q = |x: &str| format!("\"{}\"", x.replace('\\', "\\\\").replace('"', "\\\""));
    let dir_of = |p: &str| p.rfind('/').map_or(".".to_string(), |i| p[..i].to_string());
    let base = |p: &str| p[p.rfind('/').map_or(0, |i| i + 1)..].to_string();
    let mut dirs: Vec<String> = vec![".".into()];
    for p in paths {
        let mut d = dir_of(p);
        while d != "." { if !dirs.contains(&d) { dirs.push(d.clone()); } d = dir_of(&d); }
    }
    let mut out: Vec<String> = dirs.iter().filter(|d| *d != ".").map(|d| format!("has_dir[fs]({}, {}).", q(&dir_of(d)), q(&base(d)))).collect();
    out.extend(paths.iter().map(|p| format!("has_file[fs]({}, {}).", q(&dir_of(p)), q(&base(p)))));
    out.join("\n")
}

/// A string term's text, as JSON reads it.
pub fn unquote(s: &str) -> String {
    if !(s.len() >= 2 && s.starts_with('"') && s.ends_with('"')) { return s.to_string(); }
    let mut out = String::new();
    let mut it = s[1..s.len() - 1].chars();
    while let Some(c) = it.next() {
        if c != '\\' { out.push(c); continue; }
        match it.next() {
            Some('n') => out.push('\n'), Some('t') => out.push('\t'), Some('r') => out.push('\r'), Some('b') => out.push('\u{8}'), Some('f') => out.push('\u{c}'),
            Some('u') => { let h: String = it.by_ref().take(4).collect(); if let Some(c) = u32::from_str_radix(&h, 16).ok().and_then(char::from_u32) { out.push(c); } }
            Some(c) => out.push(c),
            None => {}
        }
    }
    out
}

#[derive(Clone)]
pub struct Node { pub kind: String, pub file: String, pub line: i64, pub label: String }

/// The nodes of the code, read from the world's oxc facts as an answer names one.
#[derive(Default)]
pub struct Nodes { known: HashMap<String, Option<Node>>, rows: HashMap<String, Vec<Vec<String>>> }

pub const NODE_ID: &str = r"^n[0-9a-f]{8,16}_[0-9a-z]+$";

impl Nodes {
    fn ask(&mut self, f: &mut Session, lit: String) -> Vec<Vec<String>> {
        if let Some(r) = self.rows.get(&lit) { return r.clone(); }
        let rows = f.ask(&lit).map(|a| a.rows).unwrap_or_default();
        self.rows.insert(lit, rows.clone());
        rows
    }
    fn kind(&mut self, f: &mut Session, id: &str) -> Option<(String, String)> {
        self.ask(f, format!("node[ast_oxc]({id}, K, F)")).first().map(|r| (r[0].clone(), unquote(&r[1])))
    }
    fn kid(&mut self, f: &mut Session, id: &str, field: &str) -> Option<String> {
        self.ask(f, format!("child[ast_oxc]({id}, {field}, 0, C)")).first().map(|r| r[0].clone())
    }
    fn attr(&mut self, f: &mut Session, id: &str, key: &str) -> Option<String> {
        self.ask(f, format!("attr[ast_oxc]({id}, {key}, V)")).first().map(|r| if r[0].starts_with('"') { unquote(&r[0]) } else { r[0].clone() })
    }
    fn label(&mut self, f: &mut Session, id: Option<String>, d: usize) -> String {
        let Some(id) = id else { return "…".into() };
        let Some((kd, file)) = self.kind(f, &id) else { return "…".into() };
        if d > 4 { return "…".into(); }
        let mut k = |s: &mut Self, field: &str| s.kid(f, &id, field);
        match kd.as_str() {
            "identifier_reference" | "binding_identifier" | "identifier_name" => self.attr(f, &id, "name").unwrap_or_else(|| "name".into()),
            "private_identifier" => format!("#{}", self.attr(f, &id, "name").unwrap_or_default()),
            "this_expression" => "this".into(),
            "string_literal" => serde_json::to_string(&self.attr(f, &id, "value").unwrap_or_default()).unwrap_or_default(),
            "numeric_literal" | "boolean_literal" => self.attr(f, &id, "value").unwrap_or_else(|| "undefined".into()),
            "static_member_expression" => { let (o, p) = (k(self, "object"), k(self, "property")); format!("{}.{}", self.label(f, o, d + 1), self.label(f, p, d + 1)) }
            "private_field_expression" => { let (o, p) = (k(self, "object"), k(self, "field")); format!("{}.{}", self.label(f, o, d + 1), self.label(f, p, d + 1)) }
            "computed_member_expression" => { let o = k(self, "object"); format!("{}[…]", self.label(f, o, d + 1)) }
            "call_expression" => { let c = k(self, "callee"); format!("{}()", self.label(f, c, d + 1)) }
            "new_expression" => { let c = k(self, "callee"); format!("new {}()", self.label(f, c, d + 1)) }
            "await_expression" => { let a = k(self, "argument"); format!("await {}", self.label(f, a, d + 1)) }
            "parenthesized_expression" => { let e = k(self, "expression"); self.label(f, e, d + 1) }
            "class" => { let i = k(self, "id"); format!("class {}", if i.is_some() { self.label(f, i, d + 1) } else { String::new() }) }
            "function" => { let i = k(self, "id"); format!("function {}()", if i.is_some() { self.label(f, i, d + 1) } else { String::new() }) }
            "arrow_function_expression" => "() =>".into(),
            "method_definition" => { let key = k(self, "key"); format!("{}()", self.label(f, key, d + 1)) }
            "property_definition" | "object_property" => {
                let (key, method) = (k(self, "key"), self.attr(f, &id, "method"));
                format!("{}{}", self.label(f, key, d + 1), if method.as_deref() == Some("true") { "()" } else { "" })
            }
            "variable_declarator" => {
                let (i, init) = (k(self, "id"), k(self, "init"));
                let l = self.label(f, i, d + 1);
                if init.is_some() { format!("{l} = {}", self.label(f, init, d + 1)) } else { l }
            }
            "assignment_expression" => { let (l, r) = (k(self, "left"), k(self, "right")); format!("{} = {}", self.label(f, l, d + 1), self.label(f, r, d + 1)) }
            "program" => file,
            _ => rx::sub(r"_(expression|declaration|statement)$", &kd, false, "").replace('_', " "),
        }
    }

    /// The node `id`, if the code has one by that id.
    pub fn get(&mut self, f: &mut Session, id: &str) -> Option<Node> {
        if let Some(n) = self.known.get(id) { return n.clone(); }
        let n = self.kind(f, id).map(|(kind, file)| {
            let line = self.ask(f, format!("line[ast_oxc]({id}, L)")).first().and_then(|r| r[0].parse().ok()).unwrap_or(0);
            let l = self.label(f, Some(id.to_string()), 0);
            let label = if l.encode_utf16().count() > 40 { format!("{}…", l.chars().take(39).collect::<String>()) } else { l };
            Node { kind, file, line, label }
        });
        self.known.insert(id.to_string(), n.clone());
        n
    }

    /// kernel.ts `labelled`: each node in a sentence as the code writes it, with where it is.
    pub fn labelled(&mut self, f: &mut Session, s: &str) -> String {
        rx::replace(r"`?(n[0-9a-f]{8,16}_[0-9a-z]+)`?", s, true, |c| match self.get(f, &c[1]) {
            Some(n) => format!("[{} at {}:{}]", n.label, n.file, n.line),
            None => c[0].to_string(),
        })
    }
}

