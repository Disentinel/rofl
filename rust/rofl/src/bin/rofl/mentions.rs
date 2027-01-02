//! An answer by a name set against the text of the repository: every place the name is written that no row holds, said
//! under the answer by what stands there (a call the model gives no row, a file the scan left out, an import, a string).
//! An agent that is told what grep would add has no need to run it (facts/findings.rofl, f_an_answer_says_what_grep_would_add).
use crate::place::{Place, Sources};
use rofl::session::Answer;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The words that answer for one name, with the model's rules that say its definitions.
const BY_NAME: [&str; 3] = ["callers", "uses", "callers_unsure"];
/// Lines said of one kind, and in all; the rest is counted.
const KIND_LINES: usize = 12;
const ALL_LINES: usize = 40;
/// Past so many mentions beside the rows the name is a common word: its calls are said, the rest counted.
const COMMON: usize = 80;

/// The relation, the perspective and the quoted first argument of a question by a name: `callers[code]("f", S, C)`.
fn asked(q: &str) -> Option<(&str, &str, &str)> {
    let (rel, rest) = q.trim().split_once('[')?;
    let (persp, rest) = rest.split_once("](\"")?;
    let name = rest.split('"').next()?;
    (BY_NAME.contains(&rel) && !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || "_$.:#/-".contains(c))).then_some((rel, persp, name))
}

/// The word of a name as the text writes it: `f` of `IFoo.f` and of `whynot::f`.
fn word(name: &str) -> &str {
    name.rsplit(['.', ':']).next().unwrap_or(name)
}

/// What is asked beside a question by a name, for the reading of its answer: which functions have the name, and which of
/// them each call runs.
pub fn beside(q: &str, files: &[String]) -> Vec<String> {
    let Some((rel, persp, name)) = asked(q) else { return Vec::new() };
    let has = |f: &str| files.iter().any(|p| p.ends_with(f));
    // (a long name leaves out the calls of the others so named: they are known, and said so)
    // (and callers_unsure leaves out the calls that are sure)
    let others = (word(name) != name || rel == "callers_unsure").then(|| format!("runs_named[{persp}](\"{}\", C, D)", word(name)));
    let defined = format!("defined[{persp}](\"{}\", D)", word(name));
    match persp {
        // (whoever reads the module whole may take the name by one put together at run time)
        "code" if has("js-callgraph.rofl") => vec![defined, format!("runs_named[code](\"{name}\", C, D)")].into_iter().chain(others).chain(has("js-modules.rofl").then(|| "read_whole[code](Module, ReadAt)".to_string())).collect(),
        "rust" if has("rust/calls.rofl") => vec![defined, format!("runs_named[rust](\"{name}\", C, D)")].into_iter().chain(others).collect(),
        "graph" if has("graph/graph.rofl") => vec![defined],
        _ => Vec::new(),
    }
}

/// What the text adds to an answer.
pub struct Checked {
    /// by the value a row's first column holds, the definition it runs, where the name has several
    pub runs: HashMap<String, String>,
    pub said: String,
    pub json: serde_json::Value,
}

/// The kinds of a mention, in the order they are said.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind { Call, Other, Defined, Value, Import, Text, Comment, Foreign }

/// What a mention at byte `at` of `line` is, by the line alone.
fn kind(file: &str, line: &str, at: usize, word: &str) -> Kind {
    let ext = file.rsplit('.').next().unwrap_or("");
    if matches!(ext, "md" | "mdx" | "txt" | "html" | "css" | "scss" | "csv" | "svg" | "rst") { return Kind::Comment; }
    let (head, after) = (&line[..at], line[at + word.len()..].trim_start());
    let start = line.trim_start();
    if start.starts_with("//") || start.starts_with("/*") || start.starts_with("* ") || start.starts_with("*/") || start.starts_with('#') && !matches!(ext, "js" | "ts" | "rs") { return Kind::Comment; }
    // the quotes open before the mention: a `//` outside them opens a comment, an open one makes a string
    let (mut open, mut prev) = (None, ' ');
    for (i, c) in head.char_indices() {
        match open {
            Some(q) if c == q && prev != '\\' => open = None,
            Some(_) => {}
            None if c == '"' || c == '`' || c == '\'' && ext != "rs" => open = Some(c),
            None if c == '/' && head[i..].starts_with("//") => return Kind::Comment,
            None => {}
        }
        prev = c;
    }
    // (in a template `${f(x)}` is code)
    if open.is_some() && !(open == Some('`') && head.rfind("${") > head.rfind('}')) { return Kind::Text; }
    let imports = ["import ", "export {", "export * ", "export type {", "use ", "pub use ", "pub(crate) use ", "from "];
    if imports.iter().any(|w| start.starts_with(w)) || listed(start) { return Kind::Import; }
    let after = after.strip_prefix("::").unwrap_or(after).trim_start_matches(['?', '!']);
    let called = after.starts_with('(') || after.starts_with(".(") || after.starts_with('<') && after.contains(">(");
    let before = head.trim_start();
    let opens = before.is_empty() || ["fn ", "function ", "async ", "get ", "set ", "static ", "def "].iter().any(|w| before.ends_with(w));
    if called && opens && (line.trim_end().ends_with('{') || !before.is_empty()) { return Kind::Defined; }
    if called { Kind::Call } else { Kind::Value }
}

/// The perspective of the model that reads a file of code by its extension; None for what is no code of a language known here.
fn code_of(file: &str) -> Option<&'static str> {
    Some(match file.rsplit_once('.')?.1 {
        "rs" => "rust",
        "js" | "ts" | "tsx" | "jsx" | "mjs" | "cjs" | "mts" | "cts" | "vue" | "svelte" => "code",
        "py" | "rb" | "go" | "java" | "kt" | "swift" | "c" | "h" | "cc" | "cpp" | "hpp" | "cs" | "php" | "sh" | "rofl" | "lua" | "dart" | "scala" | "zig" | "ex" | "hs" | "ml" => "other",
        _ => return None,
    })
}

/// A line of an import that names alone stand on: `a, b as c,` or `} from "./x"`.
fn listed(line: &str) -> bool {
    let line = line.trim_end();
    line.starts_with('}') && line.contains(" from ") || line.ends_with([',', '}']) && line.split([',', '{', '}']).all(|w| {
        let w = w.trim();
        w.split(" as ").all(|w| w.trim_start_matches("type ").chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$' || c == ':'))
    })
}

fn said(k: Kind) -> &'static str {
    match k {
        Kind::Call => "called there, and no row: another function of the name, or a call the model does not see",
        Kind::Other => "called there, and runs another function of the name (ask by the bare name)",
        Kind::Defined => "a definition of its own there",
        Kind::Value => "written, not called",
        Kind::Import => "in an import, an export or a list",
        Kind::Text => "in a string",
        Kind::Comment => "in comments and docs",
        Kind::Foreign => "in files of other languages",
    }
}

/// Every line of the repository around `at` that writes `word` as a word: `git grep` over what git tracks and what it
/// would (never what it ignores).
fn grep(at: &Path, word: &str) -> Option<(PathBuf, Vec<(String, usize, String)>)> {
    let git = |dir: &Path, args: &[&str]| std::process::Command::new("git").arg("-C").arg(dir).args(args).stderr(std::process::Stdio::null()).output().ok();
    let top = git(at, &["rev-parse", "--show-toplevel"]).filter(|o| o.status.success())?;
    let root = PathBuf::from(String::from_utf8_lossy(&top.stdout).trim().to_string());
    let out = git(&root, &["grep", "--untracked", "-nIwFz", "--no-color", "-e", word, "--", ".", ":(exclude).rofl"])?;
    // (1: no line; more: git would not say)
    if out.status.code().is_none_or(|c| c > 1) { return None; }
    let lines = out.stdout.split(|b| *b == b'\n').filter_map(|l| {
        let mut p = l.splitn(3, |b| *b == 0).map(|x| String::from_utf8_lossy(x).into_owned());
        Some((p.next()?, p.next()?.parse().ok()?, p.next()?))
    }).collect();
    Some((root, lines))
}

/// The answer to `q`, whose nodes stand at `places`, set against the text; `beside`, the answers of what was asked beside it, with their places.
pub fn check(q: &str, places: &HashMap<String, Place>, beside: &[(Answer, HashMap<String, Place>)], sources: &mut Sources) -> Option<Checked> {
    let (rel, persp, name) = asked(q)?;
    let word = word(name);
    let line_of = |p: &Place| Some((p.at.first()?.clone(), p.at.get(1)?.parse::<usize>().ok()?));
    // the definitions, and which one each call runs where the name has several
    let mut runs: HashMap<String, Vec<String>> = HashMap::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut defs: Vec<(String, usize)> = Vec::new();
    let mut others: Vec<(String, usize)> = Vec::new();
    let mut whole: Vec<(String, &Place)> = Vec::new();
    for (i, (b, at)) in beside.iter().enumerate() {
        if b.vars.iter().any(|v| v == "ReadAt") {
            whole.extend(b.rows.iter().zip(&b.keys).filter_map(|(r, k)| Some((k.split('"').nth(1)?.to_string(), r.iter().find_map(|v| at.get(v))?))));
            continue;
        }
        if i == 2 {
            others.extend(b.rows.iter().filter_map(|r| line_of(at.get(r.first()?)?)));
            continue;
        }
        for r in &b.rows {
            let Some(p) = r.last().and_then(|d| at.get(d)) else { continue };
            defs.extend(line_of(p));
            if let [c, _] = &r[..] {
                let first = p.text.as_deref().unwrap_or("").lines().next().unwrap_or("").trim().to_string();
                runs.entry(c.clone()).or_default().push(p.at.join(":"));
                texts.insert(p.at.join(":"), first);
            }
        }
    }
    defs.sort();
    defs.dedup();
    // (which one is said at each row by its place, and what stands there once, under them)
    let mut which = String::new();
    if texts.len() > 1 {
        which = format!("{} functions so named are run above:", texts.len());
        for (at, t) in &texts { which.push_str(&format!("\n  {at}  {t}")); }
        which.push_str("\n\n");
    }
    let runs = if texts.len() > 1 { runs.into_iter().map(|(c, mut d)| { d.sort(); d.dedup(); (c, format!("runs: {}", d.join(" | "))) }).collect() } else { HashMap::new() };

    // where the text has it
    let any = defs.first().map(|d| d.0.clone()).or_else(|| places.values().find_map(|p| p.at.first().cloned()));
    let here = any.and_then(|f| sources.path(&f)).and_then(|p| std::fs::canonicalize(p).ok()).and_then(|p| p.parent().map(Path::to_path_buf)).or_else(|| std::env::current_dir().ok())?;
    let (root, lines) = grep(&here, word)?;
    let real = |f: &str, sources: &mut Sources| sources.path(f).and_then(|p| std::fs::canonicalize(p).ok()).and_then(|p| p.strip_prefix(&root).ok().map(|p| p.to_string_lossy().into_owned()));
    let mut rows: HashMap<String, Vec<usize>> = HashMap::new();
    // (a row's site and the function around it, which for a function that calls itself is the name's own line)
    for p in places.values() {
        if let Some((f, l)) = line_of(p) { if let Some(f) = real(&f, sources) { rows.entry(f).or_default().push(l); } }
    }
    let defs: HashSet<(String, usize)> = defs.into_iter().filter_map(|(f, l)| Some((real(&f, sources)?, l))).collect();
    let others: HashSet<(String, usize)> = others.into_iter().filter_map(|(f, l)| Some((real(&f, sources)?, l))).collect();
    let said_whole = by_a_built_name(word, whole.into_iter().filter(|(m, _)| real(m, sources).is_some_and(|m| defs.iter().any(|(f, _)| *f == m))).map(|(_, p)| p).collect());
    let scanned = sources.scanned(&root);
    let (mut in_rows, mut in_defs, mut total, mut files) = (0, 0, 0, HashSet::new());
    let mut left: BTreeMap<(Kind, bool), Vec<(String, usize, String)>> = BTreeMap::new();
    // a call that opens on a line above (`scene\n  .f(x)`) is said by the line it opens at
    let opens = |row: usize, l: usize, text: &str| row == l || row < l && l - row <= 6 && text.trim_start().starts_with(['.', '?']);
    for (f, l, text) in lines {
        total += 1;
        files.insert(f.clone());
        let row = rows.get(&f).is_some_and(|ls| ls.iter().any(|r| opens(*r, l, &text)));
        if defs.contains(&(f.clone(), l)) { in_defs += 1; continue; }
        if row { in_rows += 1; continue; }
        // (a definition with its decorators or comment is placed at the line it opens at, its name a line or more under it)
        if defs.iter().any(|(g, d)| *g == f && *d < l && l - d <= 4) && ["pub ", "fn ", "export ", "function ", "async ", "const ", "class "].iter().any(|w| text.trim_start().starts_with(w)) { in_defs += 1; continue; }
        let at = text.match_indices(word).map(|(i, _)| i).find(|i| {
            let id = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
            !text[..*i].chars().next_back().is_some_and(id) && !text[i + word.len()..].chars().next().is_some_and(id)
        }).unwrap_or(0);
        let k = if text.is_char_boundary(at) && text[at..].starts_with(word) { kind(&f, &text, at, word) } else { Kind::Value };
        let k = if persp != "graph" && k != Kind::Comment && code_of(&f).is_some_and(|c| c != persp) { Kind::Foreign } else { k };
        let k = if others.iter().any(|(g, r)| *g == f && opens(*r, l, &text)) { Kind::Other } else { k };
        let out = !scanned.is_empty() && !scanned.contains(&f);
        left.entry((k, out)).or_default().push((f, l, text));
    }
    Some(Checked { runs, said: which + &tell(&root, rel, word, total, files.len(), in_rows, in_defs, &left) + &said_whole, json: as_json(total, in_rows, in_defs, &left) })
}

/// Where the module of the definition is read whole: a name built there at run time is one no search finds.
fn by_a_built_name(word: &str, mut at: Vec<&Place>) -> String {
    at.sort_by_key(|p| (p.at.first().is_some_and(|f| is_test(f)), p.at.clone()));
    at.dedup_by_key(|p| p.at.clone());
    if at.is_empty() { return String::new(); }
    let more = if at.len() > KIND_LINES { format!("\n  … and {} more: rofl ask 'read_whole[code](Module, At)'", at.len() - KIND_LINES) } else { String::new() };
    format!("\nits module is read whole on {}, where {word:?} may be taken by a name built at run time (`ns[k]`), which neither the rows nor grep show:{}{more}", lines(at.len()), at.iter().take(KIND_LINES).map(|p| format!("\n  {}", crate::place::said(p))).collect::<String>())
}

fn lines(n: usize) -> String { format!("{n} line{}", if n == 1 { "" } else { "s" }) }

/// What is left beside the rows, code first and the files the scan left out before the rest: a call or a value at its line,
/// what is no code by its files alone.
fn tell(root: &Path, rel: &str, word: &str, total: usize, files: usize, in_rows: usize, in_defs: usize, left: &BTreeMap<(Kind, bool), Vec<(String, usize, String)>>) -> String {
    let mut own = Vec::new();
    if in_rows > 0 { own.push(format!("{in_rows} in the rows above")); }
    if in_defs > 0 { own.push(format!("{in_defs} of its definition")); }
    let rest: usize = left.values().map(Vec::len).sum();
    let head = format!("text: {word:?} is written on {} in {files} file{} of this repository", lines(total), if files == 1 { "" } else { "s" });
    if total == 0 { return format!("text: {word:?} is written nowhere in this repository."); }
    if rest == 0 { return format!("{head}: {}. grep finds nothing more.", own.join(", ")); }
    own.push(format!("{rest} more, all counted here, so grep adds nothing:"));
    let mut out = format!("{head}: {}", own.join(", "));
    let mut room = ALL_LINES;
    for ((k, unscanned), ms) in left {
        let place = if *unscanned { ", in files the scan left out" } else { "" };
        let tests = if *unscanned { ms.iter().filter(|m| is_test(&m.0)).count() } else { 0 };
        out.push_str(&format!("\n  {} {}{place}{}", ms.len(), match k { Kind::Call if *unscanned => "called", Kind::Other if rel == "callers_unsure" => "called there, and what runs is known (`callers` says it)", _ => said(*k) }, if tests > 0 { format!(" ({tests} in tests)") } else { String::new() }));
        // (the code a person ships before its tests)
        let mut ms: Vec<_> = ms.clone();
        ms.sort_by_key(|m| is_test(&m.0));
        if rest > COMMON && *k != Kind::Call { continue; }
        if matches!(k, Kind::Call | Kind::Value | Kind::Text) {
            let n = ms.len().min(KIND_LINES).min(room);
            for (f, l, t) in &ms[..n] {
                let t = t.trim();
                out.push_str(&format!("\n    {f}:{l}  {}{}", t.chars().take(100).collect::<String>(), if t.chars().count() > 100 { "…" } else { "" }));
                // (a call with no row says what a row would: the function it is in, and what it stands under there)
                if *k == Kind::Call && !is_test(f) && matches!(code_of(f), Some("code" | "rust")) {
                    for h in std::fs::read_to_string(root.join(f)).map(|t| crate::around::held(&t, *l, f.ends_with(".rs"))).unwrap_or_default() { out.push_str(&format!("\n      {}", h.replace("\n", "\n      "))); }
                }
            }
            room -= n;
            if n < ms.len() { out.push_str(&format!("\n    … and {} more in {}", ms.len() - n, by_file(&ms[n..]))); }
        } else {
            out.push_str(&format!(": {}", by_file(&ms)));
        }
    }
    out
}

pub fn is_test(f: &str) -> bool {
    f.contains(".test.") || f.contains(".spec.") || f.contains("_test.") || f.split('/').any(|d| matches!(d, "test" | "tests" | "__tests__" | "__mocks__" | "e2e"))
}

/// Mentions by their files, `a.ts:3,9`, the first eight.
fn by_file(ms: &[(String, usize, String)]) -> String {
    let mut of: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (f, l, _) in ms { of.entry(f).or_default().push(l.to_string()); }
    let n = of.len();
    let mut said: Vec<String> = of.into_iter().take(8).map(|(f, ls)| format!("{f}:{}{}", ls[..ls.len().min(6)].join(","), if ls.len() > 6 { ",…" } else { "" })).collect();
    if n > 8 { said.push(format!("{} more files", n - 8)); }
    said.join(" ")
}

fn as_json(total: usize, in_rows: usize, in_defs: usize, left: &BTreeMap<(Kind, bool), Vec<(String, usize, String)>>) -> serde_json::Value {
    let word = |k: Kind| match k { Kind::Call => "call", Kind::Other => "other", Kind::Defined => "definition", Kind::Value => "value", Kind::Import => "import", Kind::Text => "string", Kind::Comment => "comment", Kind::Foreign => "other language" };
    let more: Vec<_> = left.iter().flat_map(|((k, out), ms)| ms.iter().map(move |(f, l, t)| serde_json::json!({ "file": f, "line": l, "text": t.trim().chars().take(200).collect::<String>(), "kind": word(*k), "scanned": !out }))).take(500).collect();
    serde_json::json!({ "lines": total, "in_rows": in_rows, "definitions": in_defs, "more": more })
}

/// What the text says of the rows of `unused_export`.
#[derive(Default)]
pub struct Exports {
    /// by the place a row exports at
    pub said: HashMap<String, String>,
    /// of those, the ones that code the scan left out writes: their rows' places, and all of them in words
    pub outside: HashSet<String>,
    /// (and what `read_whole` means, where a row says it)
    pub outside_said: String,
}

/// Where the text writes each of `names` as a word, by file and line: what git tracks and what it would, less binaries and
/// docs. One pass that looks each word up; `git grep -f` tries every name at every line, which over the 3 000 names of a
/// repository of 4 600 files did not end in nine minutes (f_git_grep_of_many_names_tries_each).
fn written<'a>(root: &Path, names: &HashSet<&'a str>) -> Option<HashMap<&'a str, Vec<(String, String)>>> {
    let ls = std::process::Command::new("git").arg("-C").arg(root).args(["ls-files", "-coz", "--exclude-standard", "--", ".", ":(exclude).rofl", ":(exclude)*.md"]).stderr(std::process::Stdio::null()).output().ok().filter(|o| o.status.success())?;
    let mut files: Vec<_> = ls.stdout.split(|b| *b == 0).filter(|f| !f.is_empty()).map(|f| String::from_utf8_lossy(f).into_owned()).collect();
    files.sort();
    files.dedup();
    let mut at: HashMap<&str, Vec<(String, String)>> = HashMap::new();
    for f in files {
        // (a link is not followed, as git grep does not)
        if !std::fs::symlink_metadata(root.join(&f)).is_ok_and(|m| m.is_file()) { continue; }
        let Ok(b) = std::fs::read(root.join(&f)) else { continue };
        if b[..b.len().min(8000)].contains(&0) { continue; }
        for (i, line) in String::from_utf8_lossy(&b).split('\n').enumerate() {
            let mut seen: Vec<&str> = Vec::new();
            for w in line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')) {
                if let Some(w) = names.get(w) { if !seen.contains(w) { seen.push(w); at.entry(w).or_default().push((f.clone(), (i + 1).to_string())); } }
            }
        }
    }
    Some(at)
}

/// For the rows of `unused_export[code](Name, File, At, How)`, by the place each exports at: where the text still writes the
/// name, in its own file and elsewhere. An export the model calls unused is one to delete where the text has it nowhere else;
/// one that a file the scan left out writes is not known to be unused, and is said apart.
pub fn exports(q: &str, a: &Answer, places: &HashMap<String, Place>, sources: &mut Sources) -> Exports {
    let mut ex = Exports::default();
    if !q.trim().starts_with("unused_export[code](") { return ex; }
    let mut rows: Vec<(String, String, String, String)> = Vec::new();
    for (r, k) in a.rows.iter().zip(&a.keys) {
        let (Some(name), Some((v, p))) = (k.split('"').nth(1), r.iter().find_map(|v| places.get(v).map(|p| (v, p)))) else { continue };
        if let [f, l] = &p.at[..] { rows.push((name.into(), v.clone(), f.clone(), l.clone())); }
    }
    if a.keys.iter().any(|k| k.contains("read_whole")) {
        ex.outside_said = "\n\nread_whole: nobody uses the export by its name, and some code reads the module whole (`ns[k]`, `require`, the namespace handed on) and may take any: that code is `rofl ask 'read_whole[code](\"FILE\", Site)'`".into();
    }
    let Some(first) = rows.first().and_then(|r| sources.path(&r.2)).and_then(|p| std::fs::canonicalize(p).ok()) else { return ex };
    let git = |dir: &Path, args: &[&str]| std::process::Command::new("git").arg("-C").arg(dir).args(args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn();
    let Some(top) = first.parent().and_then(|d| git(d, &["rev-parse", "--show-toplevel"]).ok()).and_then(|c| c.wait_with_output().ok()).filter(|o| o.status.success()) else { return ex };
    let root = PathBuf::from(String::from_utf8_lossy(&top.stdout).trim().to_string());
    let names: HashSet<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    let Some(at) = written(&root, &names) else { return ex };
    let scanned = sources.scanned(&root);
    let mut outside: Vec<String> = Vec::new();
    for (name, v, file, line) in &rows {
        let real = sources.path(file).and_then(|p| std::fs::canonicalize(p).ok()).and_then(|p| p.strip_prefix(&root).ok().map(|p| p.to_string_lossy().into_owned())).unwrap_or_default();
        let (own, mut other): (Vec<_>, Vec<_>) = at.get(name.as_str()).into_iter().flatten().partition(|(f, _)| *f == real);
        other.sort_by_key(|(f, _)| is_test(f));
        let tests = other.iter().filter(|(f, _)| is_test(f)).count();
        let own: Vec<&str> = own.iter().filter(|(_, l)| l != line).map(|(_, l)| l.as_str()).collect();
        let mut t = String::from("text: ");
        if !own.is_empty() { t.push_str(&format!("in this file also on {}; ", own.iter().take(6).copied().collect::<Vec<_>>().join(", "))); }
        if other.is_empty() { t.push_str("the name is written in no other file"); } else {
            t.push_str(&format!("the name is on {} of other files{}: {}{}", lines(other.len()), if tests == other.len() { ", all tests" } else { "" }, other.iter().take(8).map(|(f, l)| format!("{f}:{l}")).collect::<Vec<_>>().join(" "), if other.len() > 8 { " …" } else { "" }));
        }
        let left: Vec<_> = other.iter().filter(|(f, _)| !is_test(f) && code_of(f) == Some("code") && !scanned.contains(f)).collect();
        if !left.is_empty() && !scanned.is_empty() && ex.outside.insert(v.clone()) {
            outside.push(format!("{name} ({file}:{line}): {} in {}:{}", lines(left.len()), left[0].0, left[0].1));
        }
        ex.said.insert(v.clone(), t);
    }
    if !outside.is_empty() {
        outside.sort();
        ex.outside_said = format!("{}\n\nNOT KNOWN TO BE UNUSED, {}: no file of the scan uses them, and code the scan left out writes the name (a wider scan would tell):\n  {}", ex.outside_said, outside.len(), outside.join("\n  "));
    }
    ex
}
