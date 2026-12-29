// ts_tree — source of many languages through tree-sitter, each tree as facts in the [ast_ts] perspective, without
// judgement. What a kind of node means is said by the language's description (domains/cs/software/code/<lang>/
// desc.rofl), read by domains/cs/software/code/roles/ts-roles.rofl; this program knows grammars, not languages.
//
//   ts_tree DIR [PREFIX] [--out OUT] [--lang L,...] [--skip GLOB]...
//                                                     every file under DIR whose extension a grammar here reads, named
//                                                     PREFIX + its path under DIR; facts on stdout, the same bytes for
//                                                     the same tree, files in parallel on every core
//                                                     a `.h` is read as the language of most of the scanned
//                                                     tree's C (c), C++ (cc cpp cxx hpp hh hxx) and Objective-C
//                                                     (m mm) sources: c on a tie with either, cpp on a tie with
//                                                     objc. `.mm` is Objective-C++, which no grammar here reads: it
//                                                     is read as objc and counts for objc. The vote is taken before
//                                                     `--lang`, so `--lang c` over a C++ tree drops its headers;
//                                                     `--skip` leaves out the paths a glob names (`skipped`, below)
//   --outline                                         what the files declare without what their functions do: the body of a
//                                                     function is left out, every other node keeps its id. A corpus cut in
//                                                     slices is asked a slice at a time, each beside the outlines of the
//                                                     others, and no call from one slice into another is lost
//                                                     what cannot be read (a link to nothing, a shut folder) is
//                                                     named on stderr and as `-- refused: PATH: why`, the rest is
//                                                     scanned, and the exit is 2
//   ts_tree --langs                                   the languages and the extensions each reads; `h` is listed
//                                                     under c, its reading when C sources win the vote
//   ts_tree --kinds                                   every named kind each grammar can write, as grammar_kind(Lang,
//                                                     Kind), the words of each kind's name, as kind_word(Kind, W),
//                                                     and the last, as kind_head(Kind, W)
//
//   file[ast_ts](RootId, File, Lang)               one per parsed file
//   node[ast_ts](Id, Lang, Kind, File)             one per named node of the grammar; comments are left out
//   line[ast_ts](Id, Line)                         the line it starts on
//   last[ast_ts](Id, Line)                         the line it ends on, when that is another line
//   child[ast_ts](Parent, Field, Index, Child)     the tree; Field is the grammar's field, `c` where it names none;
//                                                  Index counts the children of that field
//   attr[ast_ts](Id, Key, Value)                   `text` of a leaf; an unnamed token the grammar keeps beside its
//                                                  children (an operator, a modifier), keyed by its field or `token`
//   parse_error[ast_ts](Id, Line)                  a node the grammar could not read: ERROR or MISSING
//
// A kind is an atom where it is a lower-case word (`call`, `function_definition`), a string otherwise (`"ERROR"`).
//
// Ids: the file's prefix as the engine reads a volume's (`n`, 16 hex digits, `_`) and a hash of the parent's id and
// the child's step (its field, its kind and its name when it has one, else its text outside the bodies it holds), so
// a node keeps its id when code is added beside it or inside a body under it.
#[path = "../../skip.rs"]
mod skip;

use skip::skipped;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use tree_sitter::{Language, Node, Parser};

fn language(name: &str) -> Option<Language> {
    Some(match name {
        "python" => tree_sitter_python::LANGUAGE.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "c" => tree_sitter_c::LANGUAGE.into(),
        "cpp" => tree_sitter_cpp::LANGUAGE.into(),
        "csharp" => tree_sitter_c_sharp::LANGUAGE.into(),
        "ruby" => tree_sitter_ruby::LANGUAGE.into(),
        "php" => tree_sitter_php::LANGUAGE_PHP.into(),
        "javascript" => tree_sitter_javascript::LANGUAGE.into(),
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "rust" => tree_sitter_rust::LANGUAGE.into(),
        "kotlin" => tree_sitter_kotlin_ng::LANGUAGE.into(),
        "scala" => tree_sitter_scala::LANGUAGE.into(),
        "bash" => tree_sitter_bash::LANGUAGE.into(),
        "lua" => tree_sitter_lua::LANGUAGE.into(),
        "swift" => tree_sitter_swift::LANGUAGE.into(),
        "dart" => tree_sitter_dart::LANGUAGE.into(),
        "elixir" => tree_sitter_elixir::LANGUAGE.into(),
        "haskell" => tree_sitter_haskell::LANGUAGE.into(),
        "ocaml" => tree_sitter_ocaml::LANGUAGE_OCAML.into(),
        "zig" => tree_sitter_zig::LANGUAGE.into(),
        "objc" => tree_sitter_objc::LANGUAGE.into(),
        "html" => tree_sitter_html::LANGUAGE.into(),
        "css" => tree_sitter_css::LANGUAGE.into(),
        _ => return None,
    })
}

const EXTS: &[(&str, &[&str])] = &[
    ("python", &["py", "pyi"]),
    ("go", &["go"]),
    ("java", &["java"]),
    ("c", &["c", "h"]),
    ("cpp", &["cc", "cpp", "cxx", "hpp", "hh", "hxx"]),
    ("csharp", &["cs"]),
    ("ruby", &["rb"]),
    ("php", &["php"]),
    ("javascript", &["js", "mjs", "cjs", "jsx"]),
    ("typescript", &["ts", "mts", "cts"]),
    ("tsx", &["tsx"]),
    ("rust", &["rs"]),
    ("kotlin", &["kt", "kts"]),
    ("scala", &["scala", "sc"]),
    ("bash", &["sh", "bash"]),
    ("lua", &["lua"]),
    ("swift", &["swift"]),
    ("dart", &["dart"]),
    ("elixir", &["ex", "exs"]),
    ("haskell", &["hs"]),
    ("ocaml", &["ml"]),
    ("zig", &["zig"]),
    ("objc", &["m", "mm"]),
    ("html", &["html", "htm"]),
    ("css", &["css"]),
];

fn lang_of(path: &str) -> Option<&'static str> {
    let ext = path.rsplit_once('.')?.1;
    if path.ends_with(".d.ts") {
        return None;
    }
    EXTS.iter().find(|(_, es)| es.contains(&ext)).map(|(l, _)| *l)
}

/// tokens the grammar keeps unnamed that say nothing a child does not: punctuation
const DELIMS: &[&str] = &["(", ")", "{", "}", "[", "]", ",", ";", ":", "::", ".", "=>", "->", "\"", "'", "`", "#", "@", "\n", "$", "${", "#{", "\\"];
/// unnamed words that change what a node is: modifiers and word operators
const WORDS: &[&str] = &[
    "async", "await", "static", "const", "final", "abstract", "public", "private", "protected", "internal", "export",
    "default", "yield", "new", "not", "and", "or", "in", "is", "let", "var", "mut", "ref", "override", "virtual",
    "readonly", "sealed", "open", "suspend", "go", "defer", "from", "import", "as", "global", "nonlocal", "self",
    "this", "super", "nil", "null", "none", "true", "false", "lambda", "fn", "func", "def", "qualified", "hiding", "using",
];

fn fnv(parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for p in parts {
        for b in *p {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn q(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if c.is_control() => {}
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// a kind as the facts write it: a lower-case word bare, anything else quoted
fn kind(k: &str) -> String {
    let word = k.starts_with(|c: char| c.is_ascii_lowercase()) && k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if word { k.to_string() } else { q(k) }
}

fn is_body(n: Node) -> bool {
    let k = n.kind();
    k.contains("block") || k.ends_with("body") || k == "declaration_list" || k == "field_declaration_list" || k == "compound_statement"
}

/// The text of a node outside the bodies under it, hashed: what an edit inside a body leaves as it was.
fn shape(n: Node, src: &[u8]) -> u64 {
    fn cut<'a>(n: Node, src: &'a [u8], from: &mut usize, out: &mut Vec<&'a [u8]>) {
        let mut c = n.walk();
        for ch in n.children(&mut c) {
            if is_body(ch) {
                out.push(&src[*from..ch.start_byte().max(*from)]);
                *from = ch.end_byte();
            } else {
                cut(ch, src, from, out);
            }
        }
    }
    if is_body(n) {
        return 0;
    }
    let (mut from, mut out) = (n.start_byte(), Vec::new());
    cut(n, src, &mut from, &mut out);
    out.push(&src[from..n.end_byte().max(from)]);
    fnv(&out)
}

fn bump(counts: &mut Vec<(String, usize)>, key: &str) -> usize {
    match counts.iter_mut().find(|(k, _)| k == key) {
        Some((_, k)) => {
            *k += 1;
            *k - 1
        }
        None => {
            counts.push((key.to_string(), 1));
            0
        }
    }
}

struct Scan<'a> {
    out: String,
    file: String,
    lang: &'a str,
    prefix: String,
    src: &'a [u8],
    starts: Vec<usize>,
    outline: bool,
}

/// Whether a node of this kind has a body that runs when it is called, by the words of the grammars' own names.
fn runs(kind: &str) -> bool {
    kind.split('_').any(|w| matches!(w, "function" | "method" | "constructor" | "destructor" | "arrow" | "lambda" | "closure" | "func" | "getter" | "setter" | "def" | "init"))
}

impl Scan<'_> {
    fn line_of(&self, byte: usize) -> usize {
        self.starts.partition_point(|&s| s <= byte)
    }

    fn fact(&mut self, rel: &str, args: &[&str]) {
        writeln!(self.out, "{rel}[ast_ts]({}).", args.join(", ")).unwrap();
    }

    fn node(&mut self, n: Node, id: &str) {
        let (a, b) = (n.start_byte(), n.end_byte());
        let (l1, l2) = (self.line_of(a), self.line_of(b.saturating_sub(1).max(a)));
        let (qid, file, lang) = (q(id), q(&self.file), self.lang);
        self.fact("node", &[&qid, lang, &kind(n.kind()), &file]);
        self.fact("line", &[&qid, &l1.to_string()]);
        if l2 != l1 {
            self.fact("last", &[&qid, &l2.to_string()]);
        }
        if n.is_error() || n.is_missing() {
            self.fact("parse_error", &[&qid, &l1.to_string()]);
        }
        let text = std::str::from_utf8(&self.src[a..b]).unwrap_or("");
        if n.named_child_count() == 0 && text.len() <= 120 {
            self.fact("attr", &[&qid, "text", &q(text)]);
        }
        let mut counts: Vec<(String, usize)> = Vec::new();
        let mut like: Vec<(String, usize)> = Vec::new();
        let mut c = n.walk();
        for (i, ch) in n.children(&mut c).enumerate() {
            let f = n.field_name_for_child(i as u32);
            if !ch.is_named() {
                if ch.is_missing() {
                    self.fact("parse_error", &[&qid, &self.line_of(ch.start_byte()).to_string()]);
                    continue;
                }
                let t = std::str::from_utf8(&self.src[ch.start_byte()..ch.end_byte()]).unwrap_or("");
                let word = t.chars().all(|c| c.is_alphanumeric() || c == '_');
                if t.is_empty() || DELIMS.contains(&t) && f.is_none() {
                    continue;
                }
                if f.is_some() || !word || WORDS.contains(&t) {
                    self.fact("attr", &[&qid, f.unwrap_or("token"), &q(t)]);
                }
                continue;
            }
            if ch.is_extra() && ch.kind().contains("comment") || ch.kind().ends_with("comment") {
                continue;
            }
            let f = f.unwrap_or("c");
            if self.outline && f == "body" && runs(n.kind()) {
                continue;
            }
            let at = bump(&mut counts, f);
            let cid = self.child_id(id, f, ch, &mut like);
            self.fact("child", &[&qid, f, &at.to_string(), &q(&cid)]);
            self.node(ch, &cid);
        }
    }

    fn child_id(&self, parent: &str, field: &str, ch: Node, like: &mut Vec<(String, usize)>) -> String {
        let name = ch.child_by_field_name("name").filter(|x| x.named_child_count() == 0).map(|x| &self.src[x.start_byte()..x.end_byte()]);
        let step = match name {
            Some(nm) => format!("{field}/{}/{}", ch.kind(), String::from_utf8_lossy(nm)),
            None => format!("{field}/{}~{:x}", ch.kind(), shape(ch, self.src)),
        };
        let step = match bump(like, &step) {
            0 => step,
            nth => format!("{step}#{nth}"),
        };
        format!("{}{:012x}", self.prefix, fnv(&[parent.as_bytes(), step.as_bytes()]) & 0xffff_ffff_ffff)
    }
}

/// One file's facts, and the lines of what its grammar could not read; why, where the file cannot be read.
fn scan(dir: &Path, rel: &str, prefix: &str, lang: &'static str, outline: bool) -> Result<(String, Vec<usize>), String> {
    let file = format!("{prefix}{rel}");
    let bytes = std::fs::read(dir.join(rel)).map_err(|e| e.to_string())?;
    let mut parser = Parser::new();
    parser.set_language(&language(lang).unwrap()).unwrap();
    let Some(tree) = parser.parse(&bytes, None) else { return Ok((String::new(), vec![])) };
    let mut starts = vec![0];
    starts.extend(bytes.iter().enumerate().filter(|(_, b)| **b == b'\n').map(|(i, _)| i + 1));
    let p = format!("n{:016x}_", fnv(&[file.as_bytes()]));
    let mut s = Scan { out: String::new(), file: file.clone(), lang, prefix: p.clone(), src: &bytes, starts, outline };
    let root = format!("{p}root");
    s.fact("file", &[&q(&root), &q(&file), lang]);
    s.node(tree.root_node(), &root);
    let mut errs = Vec::new();
    if tree.root_node().has_error() {
        let mut st = vec![tree.root_node()];
        while let Some(x) = st.pop() {
            if x.is_error() || x.is_missing() {
                errs.push(x.start_position().row + 1);
                continue;
            }
            let mut w = x.walk();
            st.extend(x.children(&mut w).filter(|c| c.has_error()));
        }
    }
    Ok((s.out, errs))
}

/// where a tree's `.h` goes: to the language of most of the tree's C, C++ and Objective-C sources (C on a tie with
/// either, C++ on a tie with Objective-C), so one C++ file beside a C library leaves its headers C
fn header_lang(files: &[(String, &'static str)]) -> &'static str {
    let n = |l: &str| files.iter().filter(|(r, x)| *x == l && !r.ends_with(".h")).count();
    let (c, p, o) = (n("c"), n("cpp"), n("objc"));
    if c >= p && c >= o {
        "c"
    } else if p >= o {
        "cpp"
    } else {
        "objc"
    }
}

/// `refused`: the folders that cannot be read, each with why.
fn walk(dir: &Path, rel: &str, skip: &[String], files: &mut Vec<(String, &'static str)>, dirs: &mut Vec<String>, declared: &mut usize, refused: &mut Vec<(String, String)>) {
    dirs.push(rel.to_string());
    let rd = match std::fs::read_dir(dir.join(rel)) {
        Ok(rd) => rd,
        Err(e) => return refused.push((rel.to_string(), e.to_string())),
    };
    let mut es: Vec<_> = rd.filter_map(|e| e.ok()).collect();
    es.sort_by_key(|e| e.file_name());
    for e in es {
        let name = e.file_name().to_string_lossy().to_string();
        let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        let Ok(t) = e.file_type() else { continue };
        if skipped(&r, skip) {
            continue;
        }
        if t.is_dir() {
            if name != "target" && name != "node_modules" && !name.starts_with('.') {
                walk(dir, &r, skip, files, dirs, declared, refused);
            }
        // (a link to a file is that file once more; a link to nothing goes with the files, to be named among the refused)
        } else if t.is_file() || !dir.join(&r).exists() {
            if let Some(l) = lang_of(&name) {
                files.push((r, l));
            } else if name.ends_with(".d.ts") {
                *declared += 1;
            }
        }
    }
}

/// The cores this process may use, and no more than `ROFL_JOBS`, as the engine takes them.
fn cores() -> usize {
    let given = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::env::var("ROFL_JOBS").ok().and_then(|v| v.parse::<usize>().ok()).filter(|&n| n > 0).map_or(given, |n| n.min(given))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut opt = |flag: &str| args.iter().position(|a| a == flag).map(|i| {
        args.remove(i);
        args.remove(i)
    });
    let out = opt("--out");
    let skip: Vec<String> = std::iter::from_fn(|| opt("--skip")).collect();
    let langs: Vec<String> = opt("--lang").map(|l| l.split(',').map(String::from).collect()).unwrap_or_default();
    let outline = args.iter().position(|a| a == "--outline").map(|i| args.remove(i)).is_some();
    if args.first().map(|a| a.as_str()) == Some("--langs") {
        for (l, es) in EXTS {
            println!("{l}\t{}", es.join(" "));
        }
        return;
    }
    if args.first().map(|a| a.as_str()) == Some("--kinds") {
        let mut kinds = std::collections::BTreeSet::new();
        let mut words = std::collections::BTreeSet::new();
        let mut heads = std::collections::BTreeSet::new();
        for (l, _) in EXTS {
            let g = language(l).unwrap();
            for id in 0..g.node_kind_count() as u16 {
                let k = g.node_kind_for_id(id).unwrap_or("");
                if g.node_kind_is_named(id) && g.node_kind_is_visible(id) && !k.is_empty() && k != "ERROR" && !k.contains("comment") {
                    kinds.insert((l.to_string(), kind(k)));
                    for w in k.split('_').filter(|w| !w.is_empty()) {
                        words.insert((kind(k), q(w)));
                    }
                    if let Some(h) = k.rsplit('_').find(|w| !w.is_empty()) {
                        heads.insert((kind(k), q(h)));
                    }
                }
            }
        }
        for (l, k) in kinds {
            println!("grammar_kind({l}, {k}).");
        }
        for (k, w) in words {
            println!("kind_word({k}, {w}).");
        }
        for (k, w) in heads {
            println!("kind_head({k}, {w}).");
        }
        return;
    }
    const USAGE: &str = "usage: ts_tree DIR [PREFIX] [--out OUT] [--lang L,...] [--skip GLOB]... [--outline]   every file under DIR a grammar reads, as facts for\n\
        \x20      @cs/software/code/graph (`rofl scan DIR --out OUT @cs/software/code/graph` from the npm package); then\n\
        \x20      rofl ask 'call_named[graph](From, To, How, Line)' @cs/software/code/graph OUT\n\
        \x20      --outline   declarations without the bodies of functions: the other slices beside the one asked\n\
        \x20      ts_tree --langs   the languages and their extensions   |   ts_tree --kinds   every kind each grammar writes";
    if args.first().is_some_and(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return;
    }
    if args.is_empty() {
        eprintln!("{USAGE}");
        std::process::exit(1);
    }
    if let Some(l) = langs.iter().find(|l| language(l).is_none()) {
        eprintln!("ts_tree: no grammar for {l}; `ts_tree --langs` lists them");
        std::process::exit(1);
    }
    let dir = Path::new(&args[0]);
    let prefix = args.get(1).cloned().unwrap_or_default();
    let (mut files, mut dirs, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    let mut declared = 0;
    walk(dir, "", &skip, &mut files, &mut dirs, &mut declared, &mut refused);
    if let Some((_, why)) = refused.iter().find(|r| r.0.is_empty()) {
        eprintln!("ts_tree: {}: {why}", dir.display());
        std::process::exit(1);
    }
    let heads = header_lang(&files);
    for (r, l) in files.iter_mut() {
        if r.ends_with(".h") {
            *l = heads;
        }
    }
    files.retain(|(_, l)| langs.is_empty() || langs.iter().any(|x| x == l));
    let next = AtomicUsize::new(0);
    let workers = cores().min(files.len().max(1));
    let scanned: Vec<(usize, Result<(String, Vec<usize>), String>)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..workers)
            .map(|_| {
                sc.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((rel, lang)) = files.get(i) else { break };
                        mine.push((i, scan(dir, rel, &prefix, lang, outline)));
                    }
                    mine
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut done = Vec::new();
    for (i, r) in scanned {
        match r {
            Ok((text, errs)) => done.push((i, text, errs)),
            Err(why) => refused.push((files[i].0.clone(), why)),
        }
    }
    done.sort_by_key(|d| d.0);
    refused.sort();
    for (f, why) in &refused {
        eprintln!("{prefix}{f}: refused, it cannot be read: {why}");
    }
    let mut unread = 0;
    for (i, _, errs) in &done {
        if let Some(l) = errs.first() {
            unread += 1;
            eprintln!("ts_tree: {prefix}{}:{l}: the grammar could not read this; the tree holds an ERROR node here ({} in the file)", files[*i].0, errs.len());
        }
    }
    let facts: usize = done.iter().map(|(_, t, _)| t.bytes().filter(|&b| b == b'\n').count()).sum();
    eprintln!("ts_tree: {} files, {facts} facts, {} with a part the grammar could not read", done.len(), unread);
    if declared > 0 && (langs.is_empty() || langs.iter().any(|x| x == "typescript")) {
        eprintln!("ts_tree: not scanned: {declared} files of declarations (.d.ts)");
    }
    // what was read, so that a kept world knows when the scan is stale: each file, and each folder for a file added
    let abs = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let write = |w: &mut dyn std::io::Write| {
        for f in files.iter().map(|(r, _)| r).chain(dirs.iter()) {
            writeln!(w, "-- reads: {}", abs.join(f).display()).unwrap();
        }
        for (f, why) in &refused {
            writeln!(w, "-- refused: {prefix}{f}: {why}").unwrap();
        }
        for (_, text, _) in &done {
            w.write_all(text.as_bytes()).unwrap();
        }
    };
    match out {
        Some(o) => write(&mut std::io::BufWriter::new(std::fs::File::create(o).unwrap())),
        None => write(&mut std::io::BufWriter::new(std::io::stdout().lock())),
    }
    if !refused.is_empty() {
        std::process::exit(2);
    }
}
