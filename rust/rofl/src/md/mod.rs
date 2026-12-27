//! A world written as executable Markdown (`X.rofl.md`), read into rules natively: the port of the path
//! `scripts/read.ts FILE.rofl.md --out OUT.rofl` takes (notebook/front.ts, notebook/world.ts, notebook/book.ts,
//! scripts/read_md.ts), byte for byte (`npm run mdcheck`).
//!
//! The vocabulary and the model files are the tree's: the nearest directory above the `.rofl.md` that holds
//! `boot.rofl` and `facts/phrases.rofl`, else the one above the binary (`rust/target/<profile>/rofl`). The JS model
//! (`model: js`) is the list `domains/cs/software/code/js/js.files`, which `npm test` holds to notebook/front.ts `MODEL_FILES`.
mod blind;
mod blocks;
mod omap;
#[macro_use]
pub mod reader;
mod rx;
mod say;
pub mod vocab;
pub mod nb;
pub mod code;
pub mod libs;

use reader::{read_md, R};
use rx::g;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

const INQUIRY: [&str; 6] = ["epistemic", "intents", "obligations", "ontology", "perspectives", "terminology"];

/// A `reads:` name's file from the root of the tree: None for a path; Some(None) for a `rofl:` name ROFL does not ship.
fn builtin(name: &str) -> Option<Option<String>> {
    let rest = name.strip_prefix("rofl:")?;
    let shipped = INQUIRY.iter().map(|r| format!("rules/inquiry/{r}.rofl"));
    Some(shipped.into_iter().find(|v| v == rest))
}

pub struct Front { pub js: bool, pub code: Vec<String>, pub reads: Vec<String> }

fn unq(v: &str) -> String {
    let v = v.trim();
    let b = v.as_bytes();
    if b.len() >= 2 && (b[0] == b'"' || b[0] == b'\'') && b[b.len() - 1] == b[0] { v[1..v.len() - 1].to_string() } else { v.to_string() }
}

/// `key: value`, `key: [a, b]`, or `key:` followed by `- item` lines, between the two `---`.
pub fn parse_front(text: &str) -> Front {
    let mut keys: HashMap<String, Vec<String>> = HashMap::new();
    let mut scalar: HashMap<String, String> = HashMap::new();
    let lines: Vec<&str> = text.trim_start_matches('\n').split('\n').collect();
    if lines[0] == "---" {
        let mut last = String::new();
        for l in lines.iter().skip(1).take_while(|l| **l != "---") {
            if let Some(item) = rx::exec(r"^\s+-\s+(.*)$", l) {
                if !last.is_empty() {
                    let mut v = keys.remove(&last).unwrap_or_default();
                    if v.is_empty() { if let Some(s) = scalar.remove(&last).filter(|s| !s.is_empty()) { v.push(s); } }
                    v.push(unq(rx::g(&item, 1)));
                    scalar.remove(&last);
                    keys.insert(last.clone(), v);
                    continue;
                }
            }
            let Some(m) = rx::exec(r"^(\w+):\s*(.*)$", l) else { continue };
            last = rx::g(&m, 1).to_string();
            let v = rx::g(&m, 2).trim().to_string();
            keys.remove(&last);
            scalar.remove(&last);
            if rx::test(r"^\[.*\]$", &v) { keys.insert(last.clone(), v[1..v.len() - 1].split(',').map(unq).filter(|x| !x.is_empty()).collect()); }
            else { scalar.insert(last.clone(), unq(&v)); }
        }
    }
    let list = |k: &str| -> Vec<String> { keys.get(k).cloned().unwrap_or_else(|| scalar.get(k).filter(|s| !s.is_empty()).map(|s| vec![s.clone()]).unwrap_or_default()) };
    Front { js: scalar.get("model").is_some_and(|m| m == "js"), code: list("code"), reads: list("reads") }
}

/// The files, from the root of the tree, the reading needs: the model and the vocabulary it is read in.
fn lib_files(root: &Path, path: &str, front: &Front) -> Result<(Vec<PathBuf>, Vec<PathBuf>), String> {
    let mut phrases = vec!["facts/phrases.rofl"];
    if front.js || rx::test(r"(^|\/)lang\/js\/docs\/", path) { phrases.push("domains/cs/software/code/js/facts/js-phrases.rofl"); }
    if rx::test(r"(^|\/)docs\/rings\/", path) { phrases.push("facts/kernel-phrases.rofl"); phrases.push("facts/ring1-phrases.rofl"); }
    let model = if front.js {
        let mut m = libs::files_of(&libs::resolve(&[libs::parse_ask("js")?], &[root.to_path_buf()], engine_version())?)?;
        // a cell's own rules may still name ast_node, ast_child, ast_attr, ast_line and ast_file (notebook/front.ts NB_MODEL_FILES)
        m.push(root.join("domains/cs/software/code/js/oxc-to-code.rofl"));
        m
    } else { vec![root.join("boot.rofl")] };
    Ok((model, phrases.iter().map(|f| root.join(f)).collect()))
}

#[derive(PartialEq, Clone, Copy)]
pub enum Kind { Prose, Rofl, Datalog, Natural }
/// `line`: the file's line of the cell's first line; the prose cell is the whole file.
pub struct Cell { pub kind: Kind, pub line: usize, pub text: String }

/// The prose (the whole file), then every fenced rofl and datalog cell in order; a natural cell asks and is no part of a world.
pub fn cells_of(text: &str) -> Vec<Cell> {
    let mut cells = vec![Cell { kind: Kind::Prose, line: 1, text: text.to_string() }];
    let lines: Vec<&str> = text.split('\n').collect();
    let mut i = 0;
    while i < lines.len() {
        if let Some(m) = rx::exec(r"^```\s*(\w*)\s*$", lines[i]) {
            let start = i + 1;
            let mut j = start;
            while j < lines.len() && !rx::test(r"^```\s*$", lines[j]) { j += 1; }
            let kind = match rx::g(&m, 1) { "rofl" => Some(Kind::Rofl), "datalog" => Some(Kind::Datalog), "natural" => Some(Kind::Natural), _ => None };
            if let Some(kind) = kind { cells.push(Cell { kind, line: start + 1, text: lines[start..j.min(lines.len())].join("\n") }); }
            i = j;
        }
        i += 1;
    }
    cells
}

/// A line of a sentence cell that asks in English (read_md.ts `english`).
fn english(l: &str) -> bool {
    rx::test(r"^[A-Za-z].*\?$", l) || (rx::test(r"^(?:No|Nothing|Nobody|None|Every|Each|There (?:is|are) no)\s", l) && !rx::test(reader::TAG_DECL, l) && !rx::test(reader::TREE_DECL, l))
}
/// A line of the prose that asks as a cell's prefixed line does (read_md.ts `ASKING`): its word and what follows it.
fn asking(l: &str) -> Option<(String, String)> {
    let c = rx::re(r"^(\?|never|whynot|why)\s+(.+?)\.?\s*$").captures(l)?;
    rx::test(r#"(?:`[^`]+`|"[^"]*"|\b[A-Z]\d*\b)"#, &l[c.get(2).unwrap().start()..]).then(|| (c[1].to_string(), c[2].to_string()))
}
fn prose_asks(md: &str) -> Vec<usize> {
    let lines: Vec<&str> = md.split('\n').collect();
    let mut out: Vec<usize> = Vec::new();
    let mut fenced = false;
    for (k, raw) in lines.iter().enumerate() {
        if raw.starts_with("```") { fenced = !fenced; continue; }
        let l = raw.trim();
        let above = if k > 0 { lines[k - 1].trim() } else { "" };
        if fenced || rx::test(r"^(?: {4}|\t)", raw) || !(asking(l).is_some() || (english(l) && rx::test(r"[.?]$", l))) { continue; }
        if above.is_empty() || rx::test(r"[.?:!]$", above) || rx::test(r"^(?:[-*>#|]|\d+\. )", above) || (k > 0 && out.contains(&(k - 1))) { out.push(k); }
    }
    out
}

/// The lines [from, to) of `md` the reader reads as sentences, whatever the words, and each line of the prose that asks (read_md.ts `sentenceSpans`).
pub fn sentence_spans(md: &str) -> Vec<(usize, usize)> {
    let asks = prose_asks(md);
    let blanked = md.split('\n').enumerate().map(|(k, l)| if asks.contains(&k) { "" } else { l }).collect::<Vec<_>>().join("\n");
    let mut out = reader::read_md(&blanked, "", &HashMap::new()).spans;
    out.extend(asks.iter().map(|&k| (k, k + 1)));
    out.sort_by_key(|s| s.0);
    out
}

/// The questions of the prose that are not asked: a sentence of a plain paragraph or a list item that asks with a question word and ends in
/// `?`, not a line of its own (`prose_asks`). Each with the line, from 0, it starts on (read_md.ts `proseLooks`).
fn prose_looks(md: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = md.split('\n').collect();
    let asked: HashSet<usize> = prose_asks(md).into_iter().collect();
    let mut out: Vec<(usize, String)> = Vec::new();
    let (mut fenced, mut para): (bool, Vec<(usize, String)>) = (false, Vec::new());
    let asks = r"^(?:Which|What|Who|Whom|Why|How many|Is|Are|Does|Do|Did|Can|Must|May|Will|Should|Could|Would|Has|Have|Was|Were)\b.*\?$";
    let flush = |para: &mut Vec<(usize, String)>, out: &mut Vec<(usize, String)>| {
        let text = para.iter().map(|p| p.1.clone()).collect::<Vec<_>>().join(" ");
        let mut from = 0usize;
        let mut found: omap::OMap<(usize, String)> = omap::OMap::default();
        // a sentence ends at a `.`, `?` or `!` and the whitespace after it
        let mut sentences: Vec<&str> = Vec::new();
        let mut start = 0;
        let cs: Vec<(usize, char)> = text.char_indices().collect();
        let mut i = 0;
        while i < cs.len() {
            if cs[i].1.is_whitespace() && i > 0 && ".?!".contains(cs[i - 1].1) {
                let mut j = i;
                while j < cs.len() && cs[j].1.is_whitespace() { j += 1; }
                sentences.push(&text[start..cs[i].0]);
                start = if j < cs.len() { cs[j].0 } else { text.len() };
                i = j;
            } else { i += 1; }
        }
        sentences.push(&text[start..]);
        for s in sentences {
            let at = text[from..].find(s).map(|x| x + from).unwrap_or(from);
            from = at + s.len();
            let mut n = 0;
            while n + 1 < para.len() && text.find(&para[n + 1].1).is_none_or(|x| x <= at) { n += 1; }
            if rx::test(asks, s) { found.set(s, (para[n].0, s.to_string())); }
        }
        for p in para.iter() {
            if rx::test(asks, &p.1) && !found.values().any(|f| f.1.ends_with(&p.1)) { found.set(&p.1, p.clone()); }
        }
        out.extend(found.values().cloned());
        para.clear();
    };
    for (k, raw) in lines.iter().enumerate() {
        if raw.starts_with("```") { fenced = !fenced; flush(&mut para, &mut out); continue; }
        let l = raw.trim();
        let item = rx::exec(r"^(?:[-*+]|\d+\.) (.*)$", l);
        if fenced || l.is_empty() || asked.contains(&k) || rx::test(r"^[>#|]", l) || rx::test(r"^(?: {4}|\t)", raw) { flush(&mut para, &mut out); continue; }
        if let Some(m) = item { flush(&mut para, &mut out); para.push((k, g(&m, 1).to_string())); flush(&mut para, &mut out); continue; }
        para.push((k, l.to_string()));
    }
    flush(&mut para, &mut out);
    out
}

/// `kind`: answers, never, why, whynot, unsure, extends, excise or draw. `n`: the number of the promise or question its rule was made under.
#[derive(Clone, Debug)]
pub struct Ask { pub kind: String, pub lit: String, pub text: String, pub english: bool, pub at: usize, pub n: Option<usize> }
pub struct PartC { pub form_md: bool, pub prose: bool, pub clauses: String, pub asks: Vec<Ask>, pub looks: Vec<(usize, String)> }

fn prose_split(text: &str) -> PartC {
    let asks = prose_asks(text);
    let lines: Vec<&str> = text.split('\n').collect();
    let clauses = lines.iter().enumerate().map(|(k, l)| if asks.contains(&k) { "" } else { l }).collect::<Vec<_>>().join("\n");
    let asks = asks.iter().map(|&k| {
        let l = lines[k].trim();
        match asking(l) {
            Some((w, lit)) => Ask { kind: if w == "?" { "answers".into() } else { w }, lit, text: l.into(), english: false, at: k, n: None },
            None => Ask { kind: "answers".into(), lit: l.into(), text: l.into(), english: true, at: k, n: None },
        }
    }).collect();
    PartC { form_md: true, prose: true, clauses, asks, looks: prose_looks(text) }
}
fn split(text: &str, md: bool) -> PartC {
    let (mut clauses, mut asks) = (Vec::new(), Vec::new());
    for (at, raw) in text.split('\n').enumerate() {
        let l = raw.trim();
        let m = rx::exec(r"^(\?|never|whynot|why|unsure|extends|excise|draw)\s+(.+?)\.?\s*$", l);
        let en = m.is_none() && md && english(l);
        if let Some(m) = &m { asks.push(Ask { kind: if g(m, 1) == "?" { "answers".into() } else { g(m, 1).into() }, lit: g(m, 2).into(), text: l.into(), english: false, at, n: None }); }
        else if en { asks.push(Ask { kind: "answers".into(), lit: l.into(), text: l.into(), english: true, at, n: None }); }
        clauses.push(if m.is_some() || en || l.starts_with('>') { "" } else { raw });
    }
    PartC { form_md: md, prose: false, clauses: clauses.join("\n"), asks, looks: Vec::new() }
}

/// A sentence as a pattern: a hole and a name are blanks; `named` also blanks a noun a name stands beside (`a mark \`shop\``), the constant-for-noun mistake.
fn skeleton(p: &str, named: bool) -> String {
    let p = if named { rx::sub(r"\b(?:an?|the|some) [a-z][\w-]*(?: [a-z][\w-]*)? `[^`]*`", p, true, "_") } else { p.to_string() };
    let s = rx::replace(r#"^phrase\(\w+, "(.*)"\)\.$"#, &p, false, |c| c[1].to_string());
    let s = rx::sub(r#"<\d+:[\w ]+>|`[^`]*`|"[^"]*"|\b\d+\b"#, &s, true, "_");
    rx::sub(r"\s+", &s, true, " ").trim().to_string()
}
/// The prefix of a relation a notebook introduces: nothing outside a notebook is named with it, so what it introduces is its own.
pub const OWN: &str = "nb__";
/// The prefix of a picture's word where the model the notebook stands on names a relation so too (notebook/book.ts `PIC`).
pub const PIC: &str = "pic__";
/// Every relation a picture reads (notebook/draw.ts `VIEW_RELS`).
pub const VIEW_RELS: [&str; 80] = ["node", "link", "inside", "tagged", "link_tagged", "labelled", "level", "placed", "above", "left_of", "frame", "collapsed", "icon",
    "icon_drawing", "tag_colour", "note", "points_at", "contract", "laid_out", "sits", "subtitled", "heat", "lane", "during", "happens", "message", "in_state", "lane_group",
    "value", "draws", "shows", "named", "born", "partner", "child", "lesson_node", "lesson_link", "link_says", "badge", "meter", "changed", "appeared", "doing", "meter_unit",
    "meter_order", "piece_text", "stage_view", "view_kind", "view_gap", "piece_at", "cell_at", "stands_for", "block_at", "arrow", "boxed", "says", "motion_of", "motion_order",
    "scene_node", "scene_layer", "terrain_land", "terrain_height", "terrain_river", "terrain_lake", "terrain_site", "terrain_summit", "terrain_leg", "shape", "node_height", "block_xyz", "block_whd", "at", "box", "corner", "axis", "projection", "style_of", "kind_reads", "kind_marks", "kind_like"];

/// `t` with `before` put before each word that `hit` takes, by the word, the char after it and what follows, where no `$`
/// stands before it.
fn words_at(t: &str, before: &str, mut hit: impl FnMut(&str, Option<char>, &str) -> bool) -> String {
    let w = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let (cs, mut out, mut i) = (t.chars().collect::<Vec<_>>(), String::new(), 0);
    while i < cs.len() {
        if !w(cs[i]) { out.push(cs[i]); i += 1; continue; }
        let mut j = i;
        while j < cs.len() && w(cs[j]) { j += 1; }
        let word: String = cs[i..j].iter().collect();
        let rest: String = cs[j..].iter().take(64).collect();
        if !(i > 0 && cs[i - 1] == '$') && hit(&word, cs.get(j).copied(), &rest) { out.push_str(before); }
        out.push_str(&word);
        i = j;
    }
    out
}

/// The text with each of `names` written as the picture's: `node(` and `node[b](` are `pic__node(`, `phrase(node,` and `edb(node)` likewise
/// (notebook/book.ts `pictured`).
pub fn pictured(t: &str, names: &[String]) -> String {
    if names.is_empty() { return t.to_string(); }
    let out = words_at(t, PIC, |word, next, _| matches!(next, Some('(' | '[')) && names.iter().any(|n| n == word));
    let alt = names.iter().map(|n| rx::esc(n)).collect::<Vec<_>>().join("|");
    rx::replace(&format!(r"\b(phrase|edb)\(({alt})([,)])"), &out, true, |c| format!("{}({PIC}{}{}", &c[1], &c[2], &c[3]))
}

/// The pictures' words the notebook reads (`said`, the phrases of what it reads) that the model names too: a relation of its rules or a
/// structure it declares, its comments aside (notebook/world.ts `clashes`).
pub fn clashes(model: &str, said: &str) -> Vec<String> {
    let t = model.split('\n').map(|l| l.find("--").map_or(l, |i| &l[..i])).collect::<Vec<_>>().join("\n");
    let mut found: HashSet<String> = HashSet::new();
    words_at(&t, PIC, |word, next, rest| {
        if VIEW_RELS.contains(&word) && (next == Some('(') || rx::test(r"^\[\w+\]\(", rest)) { found.insert(word.to_string()); }
        false
    });
    for m in rx::each(r"\b(?:closure|alias|nearest) (\w+)\b", &t) { if VIEW_RELS.contains(&g(&m, 1)) { found.insert(g(&m, 1).to_string()); } }
    let mut out: Vec<String> = found.into_iter().filter(|w| rx::test(&format!(r"\bphrase\({w},"), said)).collect();
    out.sort();
    out
}
/// A head the reader knew no sentence for gets an anchor named from its words, so the sentence declares a relation.
fn anchored(md: &str, heads: &[String], prefix: &str) -> String {
    let mut lines: Vec<String> = md.split('\n').map(str::to_string).collect();
    for h in heads {
        let name = reader::head_slug(h);
        if name.is_empty() { continue; }
        let id = format!("{prefix}{name}");
        let i = lines.iter().position(|l| rx::sub(r"^\s*- ", l, false, "").starts_with(h.as_str()));
        if let Some(i) = i {
            if !lines[i].contains("<a id=") { lines[i] = rx::replace(r"^(\s*- )?", &lines[i], false, |c| format!("{}<a id=\"{id}\"></a>", &c[0])); }
        }
    }
    lines.join("\n")
}

fn heads(r: &R) -> Vec<String> { r.heads() }

fn said(p: &str) -> String { rx::replace(r"<\d+:([\w ]+)>", p, true, |c| format!("a {}", &c[1])) }
/// What each new sentence a cell declares is close to (notebook/book.ts `closeBy`): the relation it is about and what is said.
fn close_by(learned: &[String], vocab: &str) -> Vec<(String, String)> {
    let phrase = |l: &str| rx::exec(r#"^phrase\((\w+), "(.*)"\)\.$"#, l).map(|m| (g(&m, 1).to_string(), g(&m, 2).to_string()));
    let known: Vec<(String, String, String)> = rx::each(r#"(?m)^phrase\((\w+), "(.*)"\)\.$"#, vocab).iter().map(|m| (g(m, 1).to_string(), g(m, 2).to_string(), skeleton(g(m, 2), false))).collect();
    let own: Vec<(String, String, String)> = learned.iter().filter_map(|l| phrase(l)).map(|(r, t)| { let k = skeleton(&t, false); (r, t, k) }).collect();
    let mut out: Vec<(String, String)> = Vec::new();
    for (i, a) in own.iter().enumerate() {
        for b in own[i + 1..].iter().filter(|b| b.0 != a.0 && b.2 == a.2) {
            out.push((a.0.clone(), format!("\"{}\" and \"{}\" read as one sentence: a row can't tell them apart; say one of them in other words", said(&a.1), said(&b.1))));
        }
    }
    for l in learned {
        let Some((rel, text)) = phrase(l) else { continue };
        let k = skeleton(&text, true);
        if let Some(near) = known.iter().find(|x| x.0 != rel && x.2 == k) {
            out.push((rel.clone(), format!("\"{}\" makes a new relation, {}, close to the declared sentence \"{}\" ({}): to write into {}, say that sentence with your terms in its holes and no anchor, a name in place of a noun and its letter (`X is inside `shop``)", said(&text), rel.replacen(OWN, "", 1), said(&near.1), near.0, near.0)));
        }
    }
    out
}

/// The heads of a cell that read as a sentence of a vocabulary the notebook reads, but about other things: such a head is the notebook's own
/// relation, never a row of the vocabulary's (notebook/book.ts `misbound`).
fn misbound(text: &str, phrases: &str) -> Vec<String> {
    let read = phrases.find("\n-- read:").map(|at| &phrases[at..]).unwrap_or("");
    let said: Vec<(String, Vec<String>)> = rx::each(r#"(?m)^phrase\((\w+), "(.*)"\)\.$"#, read).iter().map(|m| (rx::sub(r"<\d+:[\w ]+>", g(m, 2), true, "_"), rx::each(r"<\d+:([\w ]+)>", g(m, 2)).iter().map(|x| g(x, 1).to_string()).collect())).collect();
    let mut out = Vec::new();
    for m in rx::each(r"(?:^|\n\s*)((?:An?|The) [^\n.]*?) (?:if|unless|either)\b", text) {
        let head = g(&m, 1);
        let mut nouns: Vec<Option<String>> = Vec::new();
        let first = rx::replace(r"^(?:An?|The) ", head, false, |c| c[0].to_lowercase());
        let k = rx::replace(r#"\b(?:an?|the|some) ([a-z][\w-]*(?: [a-z][\w-]*)?) [A-Z]\w*\b|`[^`]*`|"[^"]*"|\b[A-Z]\w*\b"#, &first, true, |c| { nouns.push(c.get(1).map(|x| x.as_str().to_string())); "_".to_string() });
        if said.iter().any(|x| x.0 == k && nouns.iter().enumerate().any(|(i, n)| n.as_ref().is_some_and(|n| x.1.get(i).is_none_or(|xn| xn != "node") && x.1.get(i) != Some(n)))) { out.push(head.to_string()); }
    }
    out
}

/// What the book reads: per cell its reading, the sentences learned, and with `own` what each new sentence is close to.
pub struct Book { pub read: Vec<Option<R>>, pub learned: Vec<String>, pub vocab: String, pub close: Vec<Vec<String>> }

/// The cells as the reader reads them (notebook/book.ts `readBook`). Markdown cells are read twice: once to name the heads nobody had a sentence
/// for and learn their sentences, then against every cell's sentences at once. `own`: the cells are a notebook's, whose relations are its own.
pub fn read_book(parts: &mut [PartC], phrases: &str, home: &HashMap<String, String>, own: bool) -> Book {
    let first: Vec<Option<R>> = parts.iter().map(|p| p.form_md.then(|| read_md(&p.clauses, phrases, home))).collect();
    let mut md: Vec<Option<(String, Vec<String>, Vec<String>)>> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        let Some(f) = &first[i] else { md.push(None); continue };
        let others: Vec<String> = first.iter().enumerate().filter(|(j, _)| *j != i).filter_map(|(_, f)| f.as_ref()).flat_map(|f| f.phrases.clone()).collect();
        let known: HashSet<String> = others.iter().map(|p| skeleton(p, false)).collect();
        let again = heads(f).iter().any(|h| {
            let s = rx::replace(r"^(?:An?|The) ", h, false, |c| c[0].to_lowercase());
            let s = rx::sub(r"\$?[a-z_]\w*\([^()]*\)|\b[A-Z][A-Za-z0-9]*\b", &s, true, "_");
            known.contains(&rx::sub(r"\b(?:an?|the|some) [a-z][\w-]*(?: [a-z][\w-]*)? _", &skeleton(&s, false), true, "_"))
        });
        let unread = if again { heads(&read_md(&p.clauses, &format!("{phrases}\n{}", others.join("\n")), home)) } else { heads(f) };
        let mis = if own { misbound(&p.clauses, phrases) } else { Vec::new() };
        let all: Vec<String> = unread.iter().chain(mis.iter()).cloned().collect();
        let text = anchored(&p.clauses, &all, if own { OWN } else { "" });
        let meant: HashSet<String> = mis.iter().map(|h| format!("{OWN}{}", reader::head_slug(h))).collect();
        let learned = read_md(&text, phrases, home).phrases.clone();
        let close = close_by(&learned.iter().filter(|l| !meant.contains(&rx::exec(r"^phrase\((\w+),", l).map(|m| g(&m, 1).to_string()).unwrap_or_default())).cloned().collect::<Vec<_>>(), phrases);
        md.push(Some((text, learned, close.into_iter().map(|c| c.1).collect())));
    }
    let mut learned: Vec<String> = md.iter().flatten().flat_map(|m| m.1.clone()).collect();
    let mut vocab = format!("{phrases}\n{}", learned.join("\n"));
    // an English line that says more than one sentence makes a rule, read in its cell: numbered in the book's order, its head's sentence learned
    let mut n: HashMap<String, usize> = HashMap::new();
    let mut over: Option<R> = None;
    for (i, p) in parts.iter_mut().enumerate() {
        for a in p.asks.iter_mut() {
            if md[i].is_none() || !a.english || !rx::test(r"^(?:Every|Each)\b|\b(?:and|or)\b", &a.text) { continue; }
            let o = over.get_or_insert_with(|| read_md("", &vocab, home));
            let mut number = |what: &str| { let c = n.entry(what.to_string()).or_default(); *c += 1; a.n = Some(*c); *c };
            let q = o.question(&a.text, &mut number);
            let Ok(q) = q else { continue };
            let Some(rules) = q.rules else { continue };
            md[i].as_mut().unwrap().0.push_str(&format!("\n\n{}\n", rules.join("\n\n")));
            learned.push(q.phrase.unwrap());
        }
    }
    if n.values().sum::<usize>() > 0 { vocab = format!("{phrases}\n{}", learned.join("\n")); }
    let read = md.iter().map(|m| m.as_ref().map(|(text, _, _)| read_md(text, &vocab, home))).collect();
    Book { read, learned, vocab, close: md.iter().map(|m| m.as_ref().map(|m| m.2.clone()).unwrap_or_default()).collect() }
}

/// A world written as Markdown, read the way a notebook's cells are (notebook/world.ts `worldOf`).
/// What a world written as Markdown reads to: its rules, the sentences it learned, the reader's reports, what it could not read, and the
/// relations of the rules it left out (notebook/world.ts `worldOf`).
#[allow(clippy::type_complexity)]
fn world_of(text: &str, phrases: &str, home: &HashMap<String, String>) -> (String, Vec<String>, Vec<String>, Vec<String>, Vec<String>) {
    let mut parts: Vec<PartC> = cells_of(text).into_iter().filter(|c| c.kind != Kind::Natural).map(|c| match c.kind {
        Kind::Prose => prose_split(&c.text),
        Kind::Rofl | Kind::Natural => split(&c.text, true),
        Kind::Datalog => split(&c.text, false),
    }).collect();
    let b = read_book(&mut parts, phrases, home, false);
    let rofl = parts.iter().zip(&b.read).map(|(p, r)| r.as_ref().map(|r| r.rofl.clone()).unwrap_or_else(|| p.clauses.clone())).collect::<Vec<_>>().join("\n");
    let reports = b.read.iter().flatten().map(|r| r.report.clone()).collect();
    let problems = b.read.iter().flatten().flat_map(|r| r.unparsed.iter().map(|u| format!("not read: {}", rx::sub("^(LIST|HEAD) ", u, false, ""))).chain(r.dropped.iter().map(|d| format!("left out: {d}")))).collect();
    let left_out = b.read.iter().flatten().flat_map(|r| r.left_out.clone()).collect();
    (rofl, b.learned, reports, problems, left_out)
}

/// The books a model's relations live in (notebook/book.ts `homeOf`).
fn home_of(model: &str) -> HashMap<String, String> {
    let mut home: HashMap<String, String> = ["ast_node", "ast_line", "ast_child", "ast_attr", "ast_file"].iter().map(|r| (r.to_string(), "code".to_string())).collect();
    let mut books: omap::OMap<Vec<String>> = omap::OMap::default();
    for m in rx::each(r"(?m)^([a-z_]\w*)(?:\[(\w+)\])?\([^\n]*?:-", model) {
        let b = if rx::has(&m, 2) { rx::g(&m, 2) } else { "main" }.to_string();
        let mut v = books.get(rx::g(&m, 1)).cloned().unwrap_or_default();
        if !v.contains(&b) { v.push(b); }
        books.set(rx::g(&m, 1), v);
    }
    for (rel, bs) in books.iter() { if bs.len() == 1 { home.insert(rel.clone(), bs[0].clone()); } }
    for m in rx::each(r"(?m)^([a-z_]\w*)(?:\[(\w+)\])?\([^\n]*\)\.[ \t]*$", model) {
        if rx::g(&m, 0).contains(":-") { continue; }
        home.entry(rx::g(&m, 1).to_string()).or_insert_with(|| if rx::has(&m, 2) { rx::g(&m, 2) } else { "main" }.to_string());
    }
    for m in rx::each(r"(?m)^alias ([a-z_]\w*)\([^)]*\) is ([a-z_]\w*)\(", model) {
        if let Some(b) = home.get(rx::g(&m, 2)).cloned() { home.entry(rx::g(&m, 1).to_string()).or_insert(b); }
    }
    home
}

/// A library a front matter reads as `@NAME` (a library of pictures, domains/cs/hci/visual/NAME): its notebook. What it reads in
/// turn its own front matter says.
fn library_notebook(root: &Path, ask: &str) -> Result<PathBuf, String> {
    let (mut name, req) = libs::parse_ask(ask)?;
    // (another domain may have a library of the name: cs/software/code/graph beside cs/hci/visual/graph)
    let picture = format!("cs/hci/visual/{}", name.rsplit('/').next().unwrap_or(&name));
    if (!name.contains('/') || picture.ends_with(&name)) && root.join("domains").join(&picture).join("library.rofl").is_file() { name = picture; }
    let chosen = libs::resolve(&[(name.clone(), req)], &[root.to_path_buf()], engine_version())?;
    let lib = chosen.into_iter().find(|l| l.name == name || l.domain == name || l.domain.ends_with(&format!("/{name}"))).ok_or_else(|| format!("@{ask}: no such library"))?;
    libs::files_of(std::slice::from_ref(&lib))?.into_iter().find(|f| f.to_string_lossy().ends_with(".rofl.md")).ok_or_else(|| format!("@{ask}: the library holds no notebook"))
}

/// `a/b/../c` -> `a/c`, as `path.resolve` writes it.
fn normal(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c { Component::ParentDir => { out.pop(); } Component::CurDir => {} c => out.push(c) }
    }
    out
}
pub(crate) fn absolute(p: &Path) -> PathBuf { if p.is_absolute() { normal(p) } else { normal(&std::env::current_dir().unwrap_or_default().join(p)) } }
/// `path.relative(from, to)` for two absolute paths.
fn relative(from: &Path, to: &Path) -> String {
    let (a, b): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let k = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    std::iter::repeat_n("..".to_string(), a.len() - k).chain(b[k..].iter().map(|c| c.as_os_str().to_string_lossy().into_owned())).collect::<Vec<_>>().join("/")
}

fn tree_above(p: &Path) -> Option<PathBuf> {
    let is_tree = |d: &Path| d.join("boot.rofl").is_file() && d.join("facts/phrases.rofl").is_file();
    p.ancestors().find(|d| is_tree(d)).map(Path::to_path_buf)
}

/// The tree this command came with: the one above the path it was called by, else the one above the binary.
/// The npm package's `rofl` runs its platform package's binary by a path inside the package, so the binary
/// finds the package's tree the way git finds its runtime prefix.
pub fn installed_tree() -> Option<PathBuf> {
    let called = std::env::args_os().next().map(PathBuf::from).filter(|p| p.components().count() > 1);
    called.and_then(|p| tree_above(&absolute(&p))).or_else(|| std::env::current_exe().ok().and_then(|p| tree_above(&p)))
}

/// This command, to be run again: the same binary called by the same path, so that it finds the same tree.
pub fn this_command() -> std::io::Result<std::process::Command> {
    let mut c = std::process::Command::new(std::env::current_exe()?);
    #[cfg(unix)]
    if let Some(called) = std::env::args_os().next() {
        std::os::unix::process::CommandExt::arg0(&mut c, called);
    }
    Ok(c)
}

/// The tree whose vocabulary a file is read in: the nearest directory above it with `boot.rofl` and
/// `facts/phrases.rofl`, else the tree this command came with.
pub fn tree_of(file: &Path) -> Option<PathBuf> {
    tree_above(&absolute(file)).or_else(installed_tree)
}

thread_local! { static READ: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) }; }

fn read_file(p: &Path) -> Result<String, String> {
    READ.with(|r| r.borrow_mut().push(p.to_path_buf()));
    std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Every file the reader read on this thread since it was last asked: what a world read from Markdown depends on,
/// the vocabulary of its tree included (a kept world is stale by them, docs/cli.md).
pub fn files_read() -> Vec<PathBuf> {
    READ.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

/// What a `.rofl.md` reads to: its rules, the sentences it declares as phrase facts, and the reader's report.
pub struct Read { pub rofl: String, pub phrases: Vec<String>, pub report: String, pub root: PathBuf }

/// What a notebook is read over: the model and the words it is read in (notebook/world.ts `assemble`).
pub struct Assembled { pub text: String, pub front: Front, pub root: PathBuf, pub model: String, pub phrases: String, pub home: HashMap<String, String>, pub parts: Vec<(String, String)>, pub errors: Vec<String>, pub pictures: Vec<String> }

impl Assembled {
    /// A line of the model as the file it came from and its line there.
    pub fn source(&self, mut line: usize) -> String {
        for (name, t) in &self.parts {
            let n = t.split('\n').count();
            if line <= n { return format!("{name}:{line}"); }
            line -= n;
        }
        format!("line {line}")
    }
}

pub fn assemble(file: &Path) -> Result<Assembled, String> {
    let root = tree_of(file).ok_or_else(|| format!("{}: no tree above it holds boot.rofl and facts/phrases.rofl", file.display()))?;
    let path = absolute(file);
    let text = read_file(&path)?;
    let rel = relative(&root, &path);
    let front = parse_front(&text);
    let (model, phrase_files) = lib_files(&root, &rel, &front)?;
    let mut parts = model.iter().map(|f| Ok((relative(&root, f), read_file(f)?))).collect::<Result<Vec<_>, String>>()?;
    let mut phrases = phrase_files.iter().map(|f| read_file(f)).collect::<Result<Vec<_>, _>>()?.join("\n");
    let home = home_of(&parts.iter().map(|p| p.1.clone()).collect::<Vec<_>>().join("\n"));
    let mut errors = Vec::new();
    let (models, said) = (parts.len(), phrases.len());
    read_before(&root, &path, "", &text, &home, &mut HashSet::new(), &mut parts, &mut phrases, &mut errors)?;
    let pictures = clashes(&parts[..models].iter().map(|p| p.1.clone()).collect::<Vec<_>>().join("\n"), &phrases[said..]);
    // what the notebook reads, in the pictures' words where the model names them too
    for p in parts.iter_mut().skip(models) { p.1 = pictured(&p.1, &pictures); }
    let phrases = format!("{}{}", &phrases[..said], pictured(&phrases[said..], &pictures));
    let model = parts.iter().map(|p| p.1.clone()).collect::<Vec<_>>().join("\n");
    let home = home_of(&model);
    Ok(Assembled { text, front, root, model, phrases, home, parts, errors, pictures })
}

/// The reading of a world written as Markdown, as `scripts/read.ts FILE --out OUT` reads it.
pub fn read_world(file: &Path) -> Result<Read, String> {
    let a = assemble(file)?;
    let (rofl, learned, reports, _, _) = world_of(&a.text, &a.phrases, &a.home);
    Ok(Read { rofl: pictured(&rofl, &a.pictures), phrases: learned.iter().map(|p| pictured(p, &a.pictures)).collect(), report: reports.join("\n"), root: a.root })
}

/// What `text`, read as `from`, reads, each file once and before the file that reads it (notebook/world.ts `assemble`).
#[allow(clippy::too_many_arguments)]
fn read_before(root: &Path, md: &Path, from: &str, text: &str, home: &HashMap<String, String>, seen: &mut HashSet<String>, parts: &mut Vec<(String, String)>, phrases: &mut String, errors: &mut Vec<String>) -> Result<(), String> {
    for r in parse_front(text).reads {
        let k = read_key(from, &r);
        if !seen.insert(k.clone()) { continue; }
        let t = read_file(&reads_path(root, md, &k)?)?;
        if k.ends_with(".rofl.md") || k.starts_with('@') {
            read_before(root, md, &k, &t, home, seen, parts, phrases, errors)?;
            let (rofl, learned, _, problems, left_out) = world_of(&t, phrases, home);
            errors.extend(problems.iter().map(|p| format!("{k}: {p}")));
            // a rule left out is said where its conclusion is asked why not, rather than taken for one no file has
            let left = left_out.iter().map(|rel| format!("unit_concludes({:?}, {rel}).", format!("the rule left out of {k}")));
            parts.push((format!("the rules read from {k}"), std::iter::once(rofl).chain(left).collect::<Vec<_>>().join("\n")));
            phrases.push_str(&format!("\n-- read: {k}\n{}", learned.join("\n")));
        } else {
            parts.push((k.clone(), t.clone()));
            phrases.push_str(&format!("\n-- read: {k}\n{t}"));
        }
    }
    Ok(())
}

/// A `reads:` name of the file read as `from` as a path from the notebook's folder (notebook/front.ts `readKey`).
fn read_key(from: &str, name: &str) -> String {
    if name.starts_with("rofl:") || name.starts_with('@') || name.starts_with('/') || name.starts_with('~') { return name.to_string(); }
    let dir = &from[..from.rfind('/').map_or(0, |i| i + 1)];
    match dir.strip_prefix("rofl:") { Some(d) => format!("rofl:{}", normal_str(&format!("{d}{name}"))), None => normal_str(&format!("{dir}{name}")) }
}

/// `a/b/../c` -> `a/c`, as notebook/front.ts `normal`.
fn normal_str(p: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for s in p.split('/') {
        if s == ".." && out.last().is_some_and(|l| *l != "..") { out.pop(); } else if s != "." && !s.is_empty() { out.push(s); }
    }
    format!("{}{}", if p.starts_with('/') { "/" } else { "" }, out.join("/"))
}

fn reads_path(root: &Path, md: &Path, r: &str) -> Result<PathBuf, String> {
    if let Some(ask) = r.strip_prefix('@') { return library_notebook(root, ask); }
    match builtin(r) {
        Some(Some(b)) => Ok(root.join(b)),
        Some(None) => Err(format!("{r}: not a file shipped with ROFL")),
        None => Ok(normal(&md.parent().unwrap_or(Path::new("/")).join(r))),
    }
}

/// The phrase facts a reading declares, as the file `rofl render` reads beside the rules.
pub fn phrases_file(shown: &str, phrases: &[String]) -> String {
    let mut out = vec![format!("-- the sentences {shown} declares, read by scripts/read.ts; a phrase is what the renderer reads"), "edb(phrase).".to_string()];
    out.extend(phrases.iter().cloned());
    out.join("\n") + "\n"
}

/// What a loaded world is: a file by its path, or the rules a `.rofl.md` reads to.
pub enum Source { File(PathBuf), Md(PathBuf) }

/// A world written as Markdown with the worlds it reads before it (scripts/md_world.ts `worldFiles`); the model its
/// front matter names is read in its words but not loaded.
pub fn world_files(md: &Path) -> Result<Vec<Source>, String> {
    let path = absolute(md);
    let root = tree_of(&path).ok_or_else(|| format!("{}: no tree above it holds boot.rofl and facts/phrases.rofl", md.display()))?;
    let mut out = Vec::new();
    for r in parse_front(&read_file(&path)?).reads {
        let p = reads_path(&root, &path, &r)?;
        if r.ends_with(".rofl.md") || r.starts_with('@') { out.extend(world_files(&p)?); } else { out.push(Source::File(p)); }
    }
    out.push(Source::Md(path));
    let mut seen = HashSet::new();
    Ok(out.into_iter().filter(|s| seen.insert(match s { Source::File(p) | Source::Md(p) => p.clone() })).collect())
}

/// What the reader could not read, said where the world is loaded (scripts/md_world.ts `roflFromMd`), or None.
pub fn unread(report: &str) -> Option<String> {
    let lines: Vec<&str> = report.split('\n').collect();
    let mut said: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].starts_with("  dropped: ") { said.push(lines[i].trim().to_string()); i += 1; continue; }
        let m = rx::exec(r"^(used with nowhere to link|alternatives not starting with if or unless|vocabulary collisions|ambiguities|unparsed)[^(]*\((\d+)\)", lines[i]);
        if m.is_some_and(|m| rx::g(&m, 2) != "0") {
            said.push(rx::sub(":$", lines[i], false, ""));
            let mut j = i + 1;
            while j < lines.len() && lines[j].starts_with("  ") { said.push(lines[j].trim().to_string()); j += 1; }
        }
        i += 1;
    }
    (!said.is_empty()).then(|| format!("not everything was read\n{}", said.iter().map(|l| format!("  {l}")).collect::<Vec<_>>().join("\n")))
}

/// The engine's version: the tree's package.json it was built in.
pub fn engine_version() -> &'static str {
    let pkg = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../package.json"));
    pkg.split("\"version\"").nth(1).and_then(|s| s.split('"').nth(1)).unwrap_or("0.0.0")
}

fn version_key(v: &str) -> Vec<u64> {
    v.split(['.', '-']).map(|p| p.parse().unwrap_or(0)).collect()
}

/// MODEL LIBRARIES (docs/cli.md, *Model libraries*; md/libs.rs): each ask `NAME`, `DOMAIN`, `NAME@REQ`, resolved together
/// over the tree above the current directory and the tree this command came with, to the files of one version of each
/// library and of what it needs, each file once, dependencies first.
pub fn libraries(asks: &[String]) -> Result<Vec<PathBuf>, String> {
    let asks: Vec<(String, libs::Req)> = asks.iter().map(|a| libs::parse_ask(a)).collect::<Result<_, _>>()?;
    let chosen = libs::resolve(&asks, &tree_roots(), engine_version())?;
    libs::files_of(&chosen)
}

/// The trees libraries are looked for in: the one above the current directory, then the one this command came with.
fn tree_roots() -> Vec<PathBuf> {
    let here = std::env::current_dir().ok().and_then(|d| tree_above(&d));
    let mut roots: Vec<PathBuf> = Vec::new();
    for t in here.into_iter().chain(installed_tree()) {
        let c = t.canonicalize().unwrap_or(t);
        if !roots.contains(&c) { roots.push(c); }
    }
    roots
}

/// A WORLD FILE (docs/cli.md, *A world file*), `world.rofl` or `NAME.world.rofl`: a file of facts that names the rest of its world. `uses(NAME)` (or
/// `uses(NAME, "^1")`) loads the library NAME as `@NAME` (`@NAME@^1`) does, `loads(PATH)` a file by its path from the world file's folder (a folder: every `.rofl` file and volume under it, by path), and `scan_root(NAME,
/// DIR)` asks the library's scanner (or the world's own `scanner(NAME, Command)`) for the facts of the folder DIR, by
/// the scan the world asks for its own input with; `skip(NAME, GLOB)` hands that scanner `--skip GLOB`, a path it leaves
/// out. The files to load in order: the libraries, the files loaded, the
/// world file itself and, where it scans, the requests written beside the kept worlds. None for a file that is no
/// world file.
pub fn world_file(path: &Path) -> Result<Option<Vec<PathBuf>>, String> {
    let text = read_file(path)?;
    if !["uses(", "loads(", "scan_root(", "packages("].iter().any(|w| text.contains(w)) { return Ok(None); }
    let mut h = crate::term::Heap::default();
    let Ok(clauses) = crate::rofl_parse::parse(&mut h, &text) else { return Ok(None) };
    let facts = |rel: &str| facts_named(&h, &clauses, rel);
    let (uses, loads, roots, packages) = (facts("uses"), facts("loads"), facts("scan_root"), facts("packages"));
    if uses.is_empty() && loads.is_empty() && roots.is_empty() && packages.is_empty() { return Ok(None); }
    let dir = absolute(path.parent().unwrap_or(Path::new("")));
    let mut out = Vec::new();
    let (chosen, scanners) = libraries_and_scanners(&uses, facts("scanner"))?;
    out.extend(libs::files_of(&chosen)?);
    for l in &loads {
        let at = normal(&dir.join(&l[0]));
        if at.is_dir() { out.extend(rofl_files(&at)?) } else { out.push(at) }
    }
    for p in &packages { out.extend(package_books(path, &dir, p)?); }
    out.push(absolute(path));
    let scans = scans_of(path, &dir, &roots, &facts("skip"), &scanners)?;
    if !scans.is_empty() {
        let mut req = String::from("-- the scans of a world file, written by the engine\n");
        for (name, cmd, root) in &scans {
            req += &format!("scanner({name}, {cmd:?}).\nscan_request({name}, {:?}).\n", root.display().to_string());
        }
        let at = cache_home().join("rofl/worlds").join(format!("{}.scan.rofl", crate::store::fnv64(&format!("{}", absolute(path).display()))));
        std::fs::create_dir_all(at.parent().unwrap_or(Path::new("."))).map_err(|e| format!("{}: {e}", at.display()))?;
        if std::fs::read_to_string(&at).ok().as_deref() != Some(req.as_str()) {
            std::fs::write(&at, &req).map_err(|e| format!("{}: {e}", at.display()))?;
        }
        out.push(at);
    }
    Ok(Some(out))
}

/// The arguments of each fact of `rel` a world file states.
fn facts_named(h: &crate::term::Heap, clauses: &[crate::rofl_parse::Clause], rel: &str) -> Vec<Vec<String>> {
    clauses.iter().filter(|c| c.body.is_empty() && h.name(c.head.rel) == rel).map(|c| {
        c.head.args.iter().map(|t| match t.kind() { crate::term::TermK::Atom(s) | crate::term::TermK::Str(s) => h.name(s).to_string(), _ => h.canon(*t) }).collect()
    }).collect()
}

/// The libraries `uses` names, and the scanner of each name: the world's own, then its library's.
#[allow(clippy::type_complexity)]
fn libraries_and_scanners(uses: &[Vec<String>], own: Vec<Vec<String>>) -> Result<(Vec<libs::Lib>, Vec<(String, String)>), String> {
    let mut scanners: Vec<(String, String)> = own.into_iter().filter(|a| a.len() == 2).map(|a| (a[0].clone(), a[1].clone())).collect();
    if uses.is_empty() { return Ok((Vec::new(), scanners)); }
    let asks: Vec<(String, libs::Req)> = uses.iter().map(|u| Ok((u[0].clone(), u.get(1).map_or(Ok(libs::Req::any()), |r| libs::Req::parse(r))?))).collect::<Result<_, String>>()?;
    let chosen = libs::resolve(&asks, &tree_roots(), engine_version())?;
    for l in &chosen {
        if let Some(c) = l.scanner.clone().filter(|_| !scanners.iter().any(|(k, _)| *k == l.name)) { scanners.push((l.name.clone(), c)); }
    }
    Ok((chosen, scanners))
}

/// Each `scan_root(NAME, DIR)` of a world file as the scan it asks for: the library, the scanner's command with its
/// `--skip GLOB` words, and the folder.
fn scans_of(path: &Path, dir: &Path, roots: &[Vec<String>], skips: &[Vec<String>], scanners: &[(String, String)]) -> Result<Vec<(String, String, PathBuf)>, String> {
    let skips: Vec<&Vec<String>> = skips.iter().filter(|g| g.len() == 2).collect();
    if let Some(g) = skips.iter().find(|g| !roots.iter().any(|r| r.first() == g.first())) {
        return Err(format!("{}: skip({}, ..) names no scan_root({}, ..) of this world", path.display(), g[0], g[0]));
    }
    let mut out = Vec::new();
    for r in roots.iter().filter(|r| r.len() == 2) {
        let mut cmd = scanners.iter().find(|(k, _)| *k == r[0]).map(|(_, c)| c.clone()).ok_or_else(|| format!("{}: scan_root({}, ..) has no scanner: no library it uses names one, and no scanner({}, Command)", path.display(), r[0], r[0]))?;
        for g in skips.iter().filter(|g| g[0] == r[0]) {
            if g[1].is_empty() || g[1].contains(char::is_whitespace) {
                return Err(format!("{}: skip({}, {:?}): a glob is one word, no spaces", path.display(), g[0], g[1]));
            }
            cmd += &format!(" --skip {}", g[1]);
        }
        out.push((r[0].clone(), cmd, normal(&dir.join(&r[1]))));
    }
    Ok(out)
}

/// The scans a world file asks for (`scan_root`), each as its library, the scanner's command and the folder: what
/// `rofl explain --scale` cuts into slices.
pub fn world_scans(path: &Path) -> Result<Vec<(String, String, PathBuf)>, String> {
    let text = read_file(path)?;
    let mut h = crate::term::Heap::default();
    let clauses = crate::rofl_parse::parse(&mut h, &text).map_err(|e| format!("{}: {e:?}", path.display()))?;
    let facts = |rel: &str| facts_named(&h, &clauses, rel);
    let (_, scanners) = libraries_and_scanners(&facts("uses"), facts("scanner"))?;
    let dir = absolute(path.parent().unwrap_or(Path::new("")));
    scans_of(path, &dir, &facts("scan_root"), &facts("skip"), &scanners)
}

/// Every `.rofl` file and every volume (by its header, whatever its name) under `dir`, in its subfolders too, by path: a
/// folder of volumes a world file loads whole. What else lies there is said once on stderr: no rule reads it.
fn rofl_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    static SAID: std::sync::Mutex<std::collections::BTreeSet<PathBuf>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
    let (mut out, mut left) = (Vec::new(), Vec::new());
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
            let p = e.map_err(|e| format!("{}: {e}", d.display()))?.path();
            if p.is_dir() { todo.push(p) } else if crate::rofl_parse::is_world_text(&p) { out.push(p) } else { left.push(p) }
        }
    }
    out.sort();
    left.sort();
    if !left.is_empty() && SAID.lock().unwrap().insert(dir.to_path_buf()) {
        let some: Vec<String> = left.iter().take(3).map(|p| p.strip_prefix(dir).unwrap_or(p).display().to_string()).collect();
        eprintln!("loads({:?}): {} not read, neither .rofl nor a volume: {}{}", dir.display().to_string(), left.len(), some.join(", "), if left.len() > 3 { ", ..." } else { "" });
    }
    Ok(out)
}

/// `packages(npm, "package-lock.json", "enox://HOST/IDENTITY")`: the book of each package and version the lockfile
/// holds, read from the node (npm/debug/4.4.3 of Disentinel/rofl-packages is the book npm.debug.4.4.3), and a file of
/// `pkg_in_lock(npm, Name, Version)` facts, so a package the node holds no book of is said, not silently unknown.
/// `packages(pypi, "uv.lock", ..)` reads a Python lock the same way: uv.lock, poetry.lock, pylock.toml or a
/// requirements file of `name==version` lines, each project named as PyPI normalizes it (pypi.requests.2.34.2).
/// `packages(crates, "Cargo.lock", ..)` reads the crates a Cargo.lock took from crates.io (crates.memchr.2.8.4).
/// `packages(packagist, "composer.lock", ..)` reads Composer's lock, `packages` and `packages-dev`, a version without
/// its `v` (packagist.symfony.console.7.4.0).
/// `packages(nuget, "packages.lock.json", ..)` reads NuGet's lock, every package each target framework resolves, its id
/// lowercased as NuGet compares ids (nuget.newtonsoft.json.13.0.4).
fn package_books(world: &Path, dir: &Path, p: &[String]) -> Result<Vec<PathBuf>, String> {
    let [eco, lock, node] = p else { return Err(format!("{}: packages(Ecosystem, Lockfile, \"enox://HOST/IDENTITY\")", world.display())) };
    let lock = normal(&dir.join(lock));
    let held = match eco.as_str() {
        "npm" => npm_lock(&lock)?,
        "pypi" => pypi_lock(&read_file(&lock)?),
        "packagist" => composer_lock(&lock)?,
        "crates" => cargo_lock(&read_file(&lock)?),
        "nuget" => nuget_lock(&lock)?,
        _ => return Err(format!("{}: packages({eco}, ..): npm, pypi, crates, packagist and nuget lockfiles are read", world.display())),
    };
    let parts: Vec<&str> = node.strip_prefix("enox://").unwrap_or("").split('/').collect();
    let [host, identity] = parts[..] else { return Err(format!("{}: packages(.., .., {node:?}): the node is enox://HOST/IDENTITY", world.display())) };
    let names: Vec<String> = held.iter().map(|(n, ver)| format!("{eco}.{}.{ver}", n.replace('/', "."))).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (mut files, note) = crate::enox::books(host, identity, &refs)?;
    if let Some(n) = note { eprintln!("{n}"); }
    let mut facts = format!("-- the packages {} holds, written by the engine\n", lock.display());
    for (n, ver) in &held { facts += &format!("pkg_in_lock({eco}, {n:?}, {ver:?}).\n"); }
    let at = cache_home().join("rofl/worlds").join(format!("{}.lock.rofl", crate::store::fnv64(&format!("{}", lock.display()))));
    std::fs::create_dir_all(at.parent().unwrap_or(Path::new("."))).map_err(|e| format!("{}: {e}", at.display()))?;
    if std::fs::read_to_string(&at).ok().as_deref() != Some(facts.as_str()) { std::fs::write(&at, &facts).map_err(|e| format!("{}: {e}", at.display()))?; }
    files.push(at);
    Ok(files)
}

type Held = std::collections::BTreeSet<(String, String)>;

fn npm_lock(lock: &Path) -> Result<Held, String> {
    let v: serde_json::Value = serde_json::from_str(&read_file(lock)?).map_err(|e| format!("{}: {e}", lock.display()))?;
    let mut held = Held::new();
    if let Some(pk) = v["packages"].as_object() {
        for (k, e) in pk {
            let Some(name) = k.rsplit_once("node_modules/").map(|(_, n)| n) else { continue };
            if let Some(ver) = e["version"].as_str().filter(|_| e["link"].as_bool() != Some(true)) { held.insert((name.to_string(), ver.to_string())); }
        }
    } else {
        fn walk(d: &serde_json::Value, held: &mut Held) {
            for (n, e) in d.as_object().into_iter().flatten() {
                if let Some(ver) = e["version"].as_str() { held.insert((n.clone(), ver.to_string())); }
                walk(&e["dependencies"], held);
            }
        }
        walk(&v["dependencies"], &mut held);
    }
    Ok(held)
}

fn composer_lock(lock: &Path) -> Result<Held, String> {
    let v: serde_json::Value = serde_json::from_str(&read_file(lock)?).map_err(|e| format!("{}: {e}", lock.display()))?;
    Ok(["packages", "packages-dev"].iter().flat_map(|k| v[k].as_array().into_iter().flatten())
        .filter_map(|e| Some((e["name"].as_str()?.to_lowercase(), e["version"].as_str()?.trim_start_matches('v').to_string())))
        .collect())
}

fn nuget_lock(lock: &Path) -> Result<Held, String> {
    let v: serde_json::Value = serde_json::from_str(&read_file(lock)?).map_err(|e| format!("{}: {e}", lock.display()))?;
    Ok(v["dependencies"].as_object().into_iter().flat_map(|fw| fw.values()).filter_map(|d| d.as_object()).flatten()
        .filter(|(_, e)| e["type"].as_str() != Some("Project"))
        .filter_map(|(n, e)| Some((n.to_lowercase(), e["resolved"].as_str()?.to_string())))
        .collect())
}

/// The value of the TOML line `k = "value"`.
fn val(l: &str, k: &str) -> Option<String> {
    l.strip_prefix(k).map(str::trim_start).and_then(|r| r.strip_prefix('=')).map(|r| r.trim().trim_matches('"').to_string())
}

/// the crates of a Cargo.lock: each `[[package]]` crates.io gave (`source = "registry+.."`), not the workspace's own
fn cargo_lock(text: &str) -> Held {
    let mut held = Held::new();
    let (mut name, mut ver, mut reg): (Option<String>, Option<String>, bool) = (None, None, false);
    for l in text.lines().map(str::trim).chain(["[end]"]) {
        if l.starts_with('[') {
            if let (true, Some(n), Some(v)) = (reg, name.take(), ver.take()) { held.insert((n, v)); }
            (name, ver, reg) = (None, None, false);
        } else if let Some(n) = val(l, "name") {
            name = Some(n);
        } else if let Some(v) = val(l, "version") {
            ver = Some(v);
        } else if let Some(src) = val(l, "source") {
            reg = src.starts_with("registry+");
        }
    }
    held
}

/// the projects of a Python lock: each `[[package]]` (uv, poetry) or `[[packages]]` (PEP 751) table's name and version,
/// or a requirement pinned `name==version`; a name as PyPI normalizes it (PEP 503: `Typing_Extensions` is typing-extensions)
fn pypi_lock(text: &str) -> Held {
    let norm = |n: &str| n.trim().split(['-', '_', '.']).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-").to_lowercase();
    let mut held = Held::new();
    let (mut table, mut name, mut ver): (bool, Option<String>, Option<String>) = (false, None, None);
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') {
            if let (true, Some(n), Some(v)) = (table, name.take(), ver.take()) { held.insert((norm(&n), v)); }
            table = l == "[[package]]" || l == "[[packages]]";
            (name, ver) = (None, None);
        } else if table {
            if let Some(n) = val(l, "name") { name.get_or_insert(n); }
            if let Some(v) = val(l, "version") { ver.get_or_insert(v); }
        } else if let Some((n, v)) = l.split(['#', ';']).next().unwrap_or("").split_once("==") {
            let n = n.split('[').next().unwrap_or(n);
            if !n.trim().is_empty() && !l.starts_with('-') { held.insert((norm(n), v.trim().to_string())); }
        }
    }
    if let (true, Some(n), Some(v)) = (table, name, ver) { held.insert((norm(&n), v)); }
    held
}

fn cache_home() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache")))
        .unwrap_or_else(std::env::temp_dir)
}

#[cfg(test)]
mod pypi_lock_tests {
    #[test]
    fn reads_cargo_lock() {
        let lock = "version = 4\n[[package]]\nname = \"regex-syntax\"\nversion = \"0.8.12\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"x\"\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\n \"regex-syntax\",\n]\n";
        let held: Vec<_> = super::cargo_lock(lock).into_iter().collect();
        assert_eq!(held, vec![("regex-syntax".to_string(), "0.8.12".to_string())]);
    }

    #[test]
    fn reads_uv_poetry_pylock_and_requirements() {
        let uv = "version = 1\n[[package]]\nname = \"Typing_Extensions\"\nversion = \"4.16.0\"\nsource = { registry = \"x\" }\ndependencies = [{ name = \"idna\" }]\n[package.optional-dependencies]\nx = []\n[[package]]\nname = \"app\"\nsource = { editable = \".\" }\n";
        let held: Vec<_> = super::pypi_lock(uv).into_iter().collect();
        assert_eq!(held, vec![("typing-extensions".to_string(), "4.16.0".to_string())]);
        let req = "# pinned\nrequests[socks]==2.34.2 ; python_version >= '3.9'\n-e .\nidna>=3\n";
        let held: Vec<_> = super::pypi_lock(req).into_iter().collect();
        assert_eq!(held, vec![("requests".to_string(), "2.34.2".to_string())]);
    }

    #[test]
    fn reads_composer_lock() {
        let at = crate::tmp::at("composer.lock");
        std::fs::write(&at, r#"{"packages":[{"name":"Symfony/Console","version":"v7.4.0"}],"packages-dev":[{"name":"psr/log","version":"3.0.2"}]}"#).unwrap();
        let held: Vec<_> = super::composer_lock(&at).unwrap().into_iter().collect();
        let _ = std::fs::remove_file(&at);
        assert_eq!(held, vec![("psr/log".to_string(), "3.0.2".to_string()), ("symfony/console".to_string(), "7.4.0".to_string())]);
    }

    #[test]
    fn reads_nuget_lock() {
        let at = crate::tmp::at("packages.lock.json");
        std::fs::write(&at, r#"{"version":1,"dependencies":{"net8.0":{"Newtonsoft.Json":{"type":"Direct","requested":"[13.0.4, )","resolved":"13.0.4"},"App.Core":{"type":"Project"}},"net10.0":{"Serilog":{"type":"Transitive","resolved":"4.4.2"}}}}"#).unwrap();
        let held: Vec<_> = super::nuget_lock(&at).unwrap().into_iter().collect();
        let _ = std::fs::remove_file(&at);
        assert_eq!(held, vec![("newtonsoft.json".to_string(), "13.0.4".to_string()), ("serilog".to_string(), "4.4.2".to_string())]);
    }
}
