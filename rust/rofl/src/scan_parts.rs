//! THE ANSWER OF A SCAN RUN AGAIN, IN PARTS (docs/cli.md, *A scan is kept*). A scanner may say whose what follows is, a
//! `-- of: NAME` line before it, a source by its path; told its previous answer, it writes `-- same: NAME` for a part
//! that stands. A scan run again for a kept world is held as a folder of files, each part in one of them by its name:
//! an edit of one source reads, writes and hands on the file its part is in, however many sources the scan read. What a
//! scanner names no part of is one part whole, so one that knows nothing of this is told and asked as before.

use crate::rofl_parse::{is_columns, scanned_facts, COLUMNS};
use crate::session::{scan_stamp, stamps_agree};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

const OF: &str = "-- of: ";
const SAME: &str = "-- same: ";
const KEPT: &str = "-- kept: ";
const PART: &str = "-- part: ";
const READS: &str = "-- reads: ";

/// About how much of a scan one file of the folder holds, and how many there are at most.
const FILE: usize = 1 << 20;
const FILES: usize = 512;

/// The scan held in a folder: what it read, what it says above its parts, and the parts by name.
#[derive(Default)]
pub struct Held {
    dir: PathBuf,
    files: usize,
    /// Each path read and its stamp then.
    kept: Vec<(String, String)>,
    /// The comments of the answer: its form, what it read, what it was refused.
    pub head: String,
    /// By name, the facts of the part.
    parts: BTreeMap<String, usize>,
}

impl Held {
    fn head_at(dir: &Path) -> PathBuf {
        dir.join("head")
    }

    fn read(dir: &Path) -> Option<Held> {
        let mut h = Held { dir: dir.into(), ..Default::default() };
        for l in std::fs::read_to_string(Self::head_at(dir)).ok()?.lines() {
            if let Some((stamp, p)) = l.strip_prefix(KEPT).and_then(|l| l.split_once(' ')) {
                h.kept.push((p.into(), stamp.into()));
            } else if let Some((n, name)) = l.strip_prefix(PART).and_then(|l| l.split_once(' ')) {
                h.parts.insert(name.into(), n.parse().ok()?);
            } else if let Some(n) = l.strip_prefix("-- files: ") {
                h.files = n.parse().ok()?;
            } else {
                h.head += l;
                h.head.push('\n');
            }
        }
        (h.files > 0).then_some(h)
    }

    /// The facts the scan brings.
    pub fn facts(&self) -> usize {
        self.parts.values().sum()
    }

    /// The files its facts are in.
    pub fn paths(&self) -> Vec<PathBuf> {
        (0..self.files).map(|k| self.path(k)).collect()
    }

    fn path(&self, k: usize) -> PathBuf {
        self.dir.join(format!("{k}.rofl"))
    }

    fn file_of(&self, name: &str) -> usize {
        file_of(name, self.files)
    }

    /// The parts in file `k`.
    fn parts_in(&self, k: usize) -> Result<BTreeMap<String, String>, String> {
        let p = self.path(k);
        std::fs::read_to_string(&p).map(|t| cut(&t).1).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// The whole answer.
    pub fn text(&self) -> Result<String, String> {
        let mut out = self.head.clone();
        for k in 0..self.files {
            for (n, t) in self.parts_in(k)? {
                put(&mut out, &n, &t);
            }
        }
        Ok(out)
    }

    /// The answer as the scanner run again is told it: the parts of what is `stale` whole, the others by name.
    fn told(&self, stale: &HashSet<&str>) -> Result<String, String> {
        let whole: BTreeSet<&String> = self.parts.keys().filter(|n| n.is_empty() || stale.contains(n.as_str())).collect();
        let mut out = self.head.clone();
        self.parts.keys().filter(|n| !whole.contains(n)).for_each(|n| out += &format!("{SAME}{n}\n"));
        for k in whole.iter().map(|n| self.file_of(n)).collect::<BTreeSet<_>>() {
            self.parts_in(k)?.iter().filter(|(n, _)| whole.contains(n)).for_each(|(n, t)| put(&mut out, n, t));
        }
        Ok(out)
    }

    /// Takes `answer`, stamped `kept`; the head goes first and is written last, so that one cut short is no scan held.
    fn take(&mut self, answer: &str, kept: Vec<(String, String)>) -> Result<(), String> {
        let (above, came) = cut(answer);
        let (mut head, mut now) = (String::new(), BTreeMap::new());
        for l in above.lines() {
            match l.strip_prefix(SAME) {
                Some(n) => now.insert(n.to_string(), *self.parts.get(n).ok_or_else(|| format!("the scanner says {n} is the same, of which nothing is kept"))?),
                None => {
                    head = head + l + "\n";
                    None
                }
            };
        }
        let form = form(&head);
        now.extend(came.iter().map(|(n, t)| (n.clone(), scanned_facts(&(form.clone() + t)))));
        let fresh = self.files == 0;
        if fresh {
            self.files = files(answer);
            std::fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        }
        let mut by: BTreeMap<usize, BTreeMap<String, String>> = Default::default();
        if fresh {
            by.extend((0..self.files).map(|k| (k, BTreeMap::new())));
        }
        self.parts.keys().filter(|n| !now.contains_key(*n)).for_each(|n| _ = by.entry(self.file_of(n)).or_default());
        came.into_iter().for_each(|(n, t)| _ = by.entry(self.file_of(&n)).or_default().insert(n, t));
        let _ = std::fs::remove_file(Self::head_at(&self.dir));
        for (k, came) in by {
            let was = if fresh { BTreeMap::new() } else { self.parts_in(k)? };
            let mut parts = was.clone();
            parts.retain(|n, _| now.contains_key(n));
            parts.extend(came);
            if fresh || parts != was {
                write(&self.path(k), &file(&form, &parts))?;
            }
        }
        (self.head, self.parts, self.kept) = (head, now, kept);
        let mut out: String = self.kept.iter().map(|(p, s)| format!("{KEPT}{s} {p}\n")).collect();
        out += &format!("-- files: {}\n", self.files);
        self.parts.iter().for_each(|(n, c)| out += &format!("{PART}{c} {n}\n"));
        out += &self.head;
        write(&Self::head_at(&self.dir), &out)
    }
}

/// The answer of a scan from nothing as a scan held is: what it says above its parts, and the files their facts are in,
/// alike to those of the folder until a source moves, so that the world evaluated from them and the one raised after an
/// edit differ by the files it touched. None where it names no part.
pub fn laid(answer: &str) -> Option<(String, Vec<String>)> {
    let (above, parts) = cut(answer);
    parts.keys().any(|n| !n.is_empty()).then(|| {
        let mut by = vec![BTreeMap::new(); files(answer)];
        let of = by.len();
        parts.into_iter().for_each(|(n, t)| _ = by[file_of(&n, of)].insert(n, t));
        let form = form(&above);
        (above, by.iter().map(|parts| file(&form, parts)).collect())
    })
}

/// How many files the parts of `answer` go in, and which of them holds the part `name`.
fn files(answer: &str) -> usize {
    (answer.len() / FILE).clamp(1, FILES)
}

fn file_of(name: &str, files: usize) -> usize {
    (crate::mesh::text_hash(name.as_bytes()) % files as u64) as usize
}

fn form(head: &str) -> String {
    if is_columns(head) { format!("{COLUMNS}\n") } else { String::new() }
}

fn file(form: &str, parts: &BTreeMap<String, String>) -> String {
    let mut out = form.to_string();
    parts.iter().for_each(|(n, t)| put(&mut out, n, t));
    out
}

/// What an answer says above its parts, with every line of it that tells of the scan, and the parts by name; what no name
/// stands above is the part of no name.
fn cut(text: &str) -> (String, BTreeMap<String, String>) {
    let mut above = String::new();
    let mut parts: BTreeMap<String, String> = BTreeMap::new();
    let mut at: Option<&str> = None;
    // (what is met of the part at hand, taken in one piece)
    let (mut from, mut to) = (0, 0);
    let mut take = |name: Option<&str>, piece: &str| if !piece.is_empty() {
        *parts.entry(name.unwrap_or_default().to_string()).or_default() += piece;
    };
    for l in text.split_inclusive('\n') {
        let (line, end) = (l.trim_end_matches(['\n', '\r']), to + l.len());
        let of = line.strip_prefix(OF);
        let tells = l.starts_with("--") && (of.is_some() || at.is_none() && from == to || [SAME, READS, crate::session::REFUSED].iter().any(|t| line.starts_with(t)));
        if tells {
            take(at, &text[from..to]);
            from = end;
            match of {
                Some(_) => at = of,
                None => above = above + line + "\n",
            }
        }
        to = end;
    }
    take(at, &text[from..to]);
    (above, parts)
}

/// (the part of no name comes first: a map's keys are in order)
fn put(out: &mut String, name: &str, text: &str) {
    if !name.is_empty() {
        *out += &format!("{OF}{name}\n");
    }
    *out += text;
    if !out.ends_with('\n') {
        out.push('\n');
    }
}

fn write(p: &Path, text: &str) -> Result<(), String> {
    let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, p)).map_err(|e| format!("{}: {e}", p.display()))
}

/// The folder of the scan whose answer from nothing is kept at `kept`.
fn folder(kept: &Path) -> PathBuf {
    kept.with_extension("parts")
}

/// The answer in the folder beside `kept` is no longer the last one given.
pub fn passed(kept: &Path) {
    let _ = std::fs::remove_file(Held::head_at(&folder(kept)));
}

/// The scan kept at `kept` as it is now: as it was held while what it read is as it was, else what `run` gives, told the
/// answer before and which paths of it are stale (none where they are too many to say).
pub fn again(kept: &Path, run: impl Fn(Option<&Path>, Option<&str>) -> Result<String, String>) -> Result<Held, String> {
    let mut h = Held::read(&folder(kept)).unwrap_or_else(|| Held { dir: folder(kept), ..Default::default() });
    // (one held in no parts yet is the answer from nothing, or the last of an engine before)
    let whole = if h.files == 0 { std::fs::read_to_string(kept).ok() } else { None };
    if let Some(t) = &whole {
        h.kept = t.lines().take_while(|l| l.starts_with("--")).filter_map(|l| l.strip_prefix(KEPT)?.split_once(' ')).map(|(s, p)| (p.to_string(), s.to_string())).collect();
    }
    let stamps = crate::mesh::image::threads(h.kept.len(), |i| scan_stamp(&h.kept[i].0, Some(&h.kept[i].1)));
    let now: Vec<(String, String)> = h.kept.iter().map(|k| k.0.clone()).zip(stamps).collect();
    let stale: Vec<String> = h.kept.iter().zip(&now).filter(|(a, b)| !stamps_agree(&a.1, &b.1)).map(|(a, _)| a.0.clone()).collect();
    let began = !h.kept.is_empty();
    if began {
        if let Some(t) = &whole {
            let text: String = t.split_inclusive('\n').skip_while(|l| l.starts_with(KEPT) || l.starts_with("-- inherited")).collect();
            h.take(&text, h.kept.clone())?;
        }
        if stale.is_empty() {
            return Ok(h);
        }
    }
    let list = stale.join("\n");
    // (a list too long to hand over in the environment is not: the scanner reads every file)
    let list = (began && list.len() < 1 << 16).then_some(list);
    let told = h.dir.with_extension(format!("{}.told", std::process::id()));
    let before = began && crate::brk!("scan_previous_ignored" => false; true);
    if before {
        let of: HashSet<&str> = if list.is_some() { stale.iter().map(String::as_str).collect() } else { h.parts.keys().map(String::as_str).collect() };
        std::fs::write(&told, h.told(&of)?).map_err(|e| format!("{}: {e}", told.display()))?;
    }
    let ran = run(before.then_some(&*told), list.as_deref());
    let _ = std::fs::remove_file(&told);
    let answer = ran?;
    // (stamped as they were before the scanner ran: one changed under it is stale still)
    let stamps: std::collections::HashMap<String, String> = now.into_iter().collect();
    let reads: BTreeSet<&str> = answer.lines().filter_map(|l| l.strip_prefix(READS)).collect();
    let stamped = reads.into_iter().map(|p| (p.to_string(), stamps.get(p).cloned().unwrap_or_else(|| scan_stamp(p, None)))).collect();
    h.take(&answer, stamped)?;
    let _ = std::fs::remove_file(kept);
    Ok(h)
}
