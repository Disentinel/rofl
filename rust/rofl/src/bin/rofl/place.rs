//! Where an answer's nodes stand, said as a person reads code: `File:Line` from the plan's site
//! (`Session::places`) and the text of that line, read where the world's scans say they read the file.
use std::collections::HashMap;
use std::io::BufRead;

/// A definition up to this many lines is said whole; a longer one by its signature.
const SHORT: usize = 30;

/// A place: the site's arguments (`[File, Line]`) and the text of its line where the file was found.
pub struct Place {
    pub at: Vec<String>,
    pub text: Option<String>,
    /// the last line of a definition said whole
    pub end: Option<usize>,
}

/// The files the world's scans read, each named by a `-- reads: PATH` line at the head of a file of facts or by a scan
/// the world asked for, and the lines of each source read so far.
pub struct Sources {
    reads: Vec<String>,
    lines: HashMap<String, Option<Vec<String>>>,
}

impl Sources {
    pub fn of(files: &[String], scanned: &[String]) -> Sources {
        let mut reads = scanned.to_vec();
        for f in files.iter().filter(|f| !f.ends_with(".md")) {
            let Ok(h) = std::fs::File::open(f) else { continue };
            for l in std::io::BufReader::new(h).lines().map_while(Result::ok) {
                if let Some(p) = l.strip_prefix("-- reads: ") {
                    reads.push(p.to_string());
                } else if !l.starts_with("--") && !l.trim().is_empty() {
                    break;
                }
            }
        }
        Sources { reads, lines: HashMap::new() }
    }

    /// The text of line `line` of `file`: the file as named, else the one a scan read whose path ends with it.
    fn text(&mut self, file: &str, line: usize) -> Option<String> {
        if !self.lines.contains_key(file) {
            let tail = format!("/{file}");
            let path = std::iter::once(file).chain(self.reads.iter().map(String::as_str).filter(|p| p.ends_with(&tail))).find(|p| std::path::Path::new(p).is_file());
            let lines = path.and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.lines().map(str::to_string).collect());
            self.lines.insert(file.to_string(), lines);
        }
        let l = self.lines[file].as_ref()?.get(line.checked_sub(1)?)?.trim();
        Some(if l.chars().count() > 100 { format!("{}…", l.chars().take(100).collect::<String>()) } else { l.to_string() })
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
    /// many lines follow.
    pub fn placed(&mut self, at: Vec<(String, Vec<String>)>) -> HashMap<String, Place> {
        at.into_iter().map(|(v, at)| {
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
            (v, Place { at: at.into_iter().take(2).collect(), text, end })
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
