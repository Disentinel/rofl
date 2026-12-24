//! Where an answer's nodes stand, said as a person reads code: `File:Line` from the plan's site
//! (`Session::places`) and the text of that line, read where the world's scans say they read the file.
use std::collections::HashMap;
use std::io::BufRead;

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

    /// The file on disk that a place names: as named, else the one a scan read whose path ends with it.
    pub fn path(&self, file: &str) -> Option<String> {
        let tail = format!("/{file}");
        std::iter::once(file).chain(self.reads.iter().map(String::as_str).filter(|p| p.ends_with(&tail))).find(|p| std::path::Path::new(p).is_file()).map(String::from)
    }

    /// The files under `root` the world's scans read, by their paths from it.
    pub fn scanned(&self, root: &std::path::Path) -> std::collections::HashSet<String> {
        self.reads.iter().filter_map(|p| {
            let p = std::path::Path::new(p);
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
