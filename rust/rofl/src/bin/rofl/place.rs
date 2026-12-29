//! Where an answer's nodes stand, said as a person reads code: `File:Line` from the plan's site
//! (`Session::places`) and the text of that line, read where the world's scans say they read the file.
use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};

/// A definition up to this many lines is said whole; a longer one by its signature.
const SHORT: usize = 30;
/// A line longer than this many letters is cut: past it a line is generated or data, and a call written on one line is whole.
const WIDE: usize = 200;

/// A place: the site's arguments (`[File, Line]`) and the text of its line where the file was found.
pub struct Place {
    pub at: Vec<String>,
    pub text: Option<String>,
    /// the last line of a definition said whole
    pub end: Option<usize>,
}

/// The files the world's scans read, each named by a `-- reads: PATH` line at the head of a file of facts or by a scan
/// the world asked for (`-- root: DIR` the directory of a scan), and the lines of each source read so far.
pub struct Sources {
    reads: Vec<String>,
    /// the directories the scans were of: a file they name is named from there
    roots: Vec<PathBuf>,
    lines: HashMap<String, Option<Vec<String>>>,
    here: HashMap<String, String>,
}

impl Sources {
    pub fn of(files: &[String], scanned: &[String]) -> Sources {
        let (mut reads, mut roots) = (scanned.to_vec(), Vec::new());
        for l in Sources::heads(files).lines() {
            if let Some(p) = l.strip_prefix("-- reads: ") {
                reads.push(p.to_string());
            } else if let Some(p) = l.strip_prefix("-- root: ") {
                roots.push(PathBuf::from(p));
            }
        }
        Sources { reads, roots, lines: HashMap::new(), here: HashMap::new() }
    }

    /// What the heads of the files say of the code their facts are of, as they say it.
    pub fn heads(files: &[String]) -> String {
        let mut out = String::new();
        for f in files.iter().filter(|f| !f.ends_with(".md")) {
            let Ok(h) = std::fs::File::open(f) else { continue };
            for l in std::io::BufReader::new(h).lines().map_while(Result::ok).take_while(|l| l.starts_with("--") || l.trim().is_empty()) {
                if l.starts_with("-- reads: ") || l.starts_with("-- root: ") { out.push_str(&l); out.push('\n'); }
            }
        }
        out
    }

    /// The file on disk that a place names: under the directory of its scan, as named, else the one a scan read whose path
    /// ends with it (the shortest: the others are deeper files of the same name).
    pub fn path(&self, file: &str) -> Option<String> {
        if let Some(p) = self.roots.iter().map(|r| r.join(file)).find(|p| p.is_file()) { return Some(p.to_string_lossy().into_owned()); }
        if Path::new(file).is_file() { return Some(file.to_string()); }
        let tail = format!("/{file}");
        self.reads.iter().filter(|p| p.ends_with(&tail) && Path::new(p).is_file()).min_by_key(|p| p.len()).cloned()
    }

    /// The path a reader standing here opens the file by: as the scan named it, unless it is found only elsewhere under
    /// this directory (`shared/months.ts` of a scan of `packages/loot-core/src`).
    fn here(&mut self, file: &str) -> String {
        if let Some(h) = self.here.get(file) { return h.clone(); }
        let cwd = std::env::current_dir().ok().and_then(|d| std::fs::canonicalize(d).ok());
        let found = self.path(file).and_then(|p| std::fs::canonicalize(p).ok());
        let h = found.zip(cwd).and_then(|(p, d)| p.strip_prefix(d).ok().map(|p| p.to_string_lossy().into_owned())).unwrap_or_else(|| file.to_string());
        self.here.insert(file.to_string(), h.clone());
        h
    }

    /// The question with every file it names by its path from here said as the scan names it; a file that is there and that
    /// no scan read is said on stderr, for an answer about it would be empty for that alone.
    pub fn in_words_of_the_scan(&self, q: &str) -> String {
        q.split('"').enumerate().map(|(i, c)| {
            if i % 2 == 1 && c.contains('/') && self.roots.is_empty() && !self.reads.is_empty() && Path::new(c).is_file() {
                eprintln!("the facts do not say which directory they are a scan of (an older `rofl scan` wrote them), so {c} may be named in them by another path and the answer be empty for that: scan again");
            }
            if i % 2 == 0 || !c.contains(['/', '.']) || self.roots.is_empty() { return c.to_string(); }
            let Some(p) = std::fs::canonicalize(c).ok().filter(|p| p.is_file()) else { return c.to_string() };
            if !self.reads.iter().any(|r| Path::new(r) == p) { eprintln!("{c} is not among the files this world's scan read: an answer about it says nothing of it"); }
            self.roots.iter().find_map(|r| p.strip_prefix(r).ok()).map_or(c.to_string(), |p| p.to_string_lossy().into_owned())
        }).collect::<Vec<_>>().join("\"")
    }

    /// The files under `root` the world's scans read, by their paths from it.
    pub fn scanned(&self, root: &Path) -> std::collections::HashSet<String> {
        self.reads.iter().filter_map(|p| {
            let p = Path::new(p);
            let p = if p.starts_with(root) { p.to_path_buf() } else { std::fs::canonicalize(p).ok()? };
            p.strip_prefix(root).ok().map(|p| p.to_string_lossy().into_owned())
        }).collect()
    }

    /// The text of line `line` of `file`: the file as named, else the one a scan read whose path ends with it.
    fn text(&mut self, file: &str, line: usize) -> Option<String> {
        if !self.lines.contains_key(file) {
            let lines = self.path(file).and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.lines().map(str::to_string).collect());
            self.lines.insert(file.to_string(), lines);
        }
        let l = self.lines[file].as_ref()?.get(line.checked_sub(1)?)?.trim();
        Some(if l.chars().count() > WIDE { format!("{}…", l.chars().take(WIDE).collect::<String>()) } else { l.to_string() })
    }

    pub fn places(&mut self, s: &mut rofl::session::Session, a: &rofl::session::Answer) -> HashMap<String, Place> {
        self.placed(s.places(a))
    }

    /// Lines `from..=to` of `file` as written, indentation kept; None where the file is not found.
    fn lines(&mut self, file: &str, from: usize, to: usize) -> Option<String> {
        self.text(file, from)?;
        let ls = self.lines[file].as_ref()?;
        Some(ls.get(from.checked_sub(1)?..to.min(ls.len()))?.join("\n"))
    }

    /// Each value at its place, with the line of the file there; a definition (`[File, Line, Body, End]`) with its
    /// lines: whole up to SHORT lines, else its signature (the lines before its body opens, and that line) and how
    /// many lines follow. An argument (`[File, Line, Name, N]`: argument N of the call of Name on that line) with its own
    /// text; a module (`[File, Line, module, _]`), which is the user of what no function of it uses, in words.
    pub fn placed(&mut self, at: Vec<(String, Vec<String>)>) -> HashMap<String, Place> {
        at.into_iter().map(|(v, mut at)| {
            let handed = match &at[..] {
                [_, _, how, _] if how == "module" => Some((1, "(the module itself, outside every function)".to_string())),
                [f, l, name, n] if !name.starts_with(|c: char| c.is_ascii_digit()) => (|| {
                    let (l, n) = (l.parse().ok()?, n.parse().ok()?);
                    self.text(f, l)?;
                    crate::around::handed(&self.lines[f].as_ref()?.join("\n"), l, name, n)
                })(),
                _ => None,
            };
            if at.len() == 4 && !at[2].starts_with(|c: char| c.is_ascii_digit()) { at.truncate(2); }
            if let Some((l, said)) = handed {
                return (v, Place { at: vec![self.here(&at[0]), l.to_string()], text: Some(said), end: None });
            }
            let (text, end) = match &at[..] {
                [f, l] => (l.parse().ok().and_then(|l| self.text(f, l)), None),
                [f, l, b, e] => match (l.parse::<usize>(), b.parse::<usize>(), e.parse::<usize>()) {
                    (Ok(l), Ok(_), Ok(e)) if e < l + SHORT => (self.lines(f, l, e), Some(e)),
                    (Ok(l), Ok(b), Ok(e)) => {
                        let b = b.clamp(l, e);
                        (self.lines(f, l, b).map(|t| format!("{t}\n… {} lines more, to line {e}", e - b)), Some(e))
                    }
                    _ => (None, None),
                },
                _ => (None, None),
            };
            let mut at: Vec<String> = at.into_iter().take(2).collect();
            if text.is_some() { at[0] = self.here(&at[0]); }
            (v, Place { at, text, end })
        }).collect()
    }
}

/// Whether a value may be the name of a rule: `r` and eight hex digits, as the kernel's book names them.
fn names_rule(v: &str) -> bool {
    v.len() == 9 && v.starts_with('r') && v[1..].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The rules an answer names, each at the file and line it is written at with its text; a rule no file writes (one the
/// kernel made of another) keeps its name.
pub fn rules(files: &[String], a: &rofl::session::Answer, places: &mut HashMap<String, Place>) {
    let want: std::collections::HashSet<&str> = a.rows.iter().flatten().map(String::as_str).filter(|v| names_rule(v) && !places.contains_key(*v)).collect();
    if want.is_empty() { return; }
    let mut e = rofl::session::Session::fresh(i64::MAX).eval;
    let mut left = want.len();
    for f in files.iter().filter(|f| f.ends_with(".rofl")) {
        let Ok(text) = std::fs::read_to_string(f) else { continue };
        if !text.contains(":-") { continue; }
        for (line, id, said) in rofl::program::rules_at(&mut e, &text) {
            if want.contains(id.as_str()) && !places.contains_key(&id) {
                places.insert(id, Place { at: vec![f.clone(), line.to_string()], text: Some(said), end: None });
                left -= 1;
                if left == 0 { return; }
            }
        }
    }
}

/// A place as the text answer says it: `File:Line  text`; a definition `File:Line-End` and its lines under it.
pub fn said(p: &Place) -> String {
    match (&p.text, p.end) {
        (Some(t), Some(e)) => format!("{}-{e}\n{}", p.at.join(":"), t.lines().map(|l| format!("    {l}")).collect::<Vec<_>>().join("\n")),
        (Some(t), None) if !t.is_empty() => format!("{}  {t}", p.at.join(":")),
        _ => p.at.join(":"),
    }
}

/// The places as `--json` and `rofl serve` carry them: each node by its id, `{"file", "line", "text"}` for a site of
/// a file and a line, else `{"at"}`.
pub fn json(places: &HashMap<String, Place>) -> serde_json::Value {
    places.iter().map(|(v, p)| {
        let mut o = match &p.at[..] {
            [f, l] => serde_json::json!({ "file": f, "line": l.parse::<i64>().map_or(serde_json::json!(l), |n| serde_json::json!(n)) }),
            _ => serde_json::json!({ "at": p.at.join(":") }),
        };
        if let Some(t) = &p.text { o["text"] = serde_json::json!(t); }
        if let Some(e) = p.end { o["end"] = serde_json::json!(e); }
        (v.clone(), o)
    }).collect::<serde_json::Map<_, _>>().into()
}
