// rs_tree — Rust source through tree-sitter, its tree as facts in the [ast_rs] perspective, without judgement.
//
//   rs_tree DIR [--out OUT]   every .rs file under DIR, paths said from DIR's parent as PREFIX gives them (see below),
//                             facts on stdout, the same bytes for the same tree
//   rs_tree DIR --columns     the same facts in the column form (docs/cli.md, *The scanner's contract*), a fifth of the bytes
//                             and read at once: the form for a world that is evaluated
//   rs_tree DIR --skip GLOB   without the paths the glob names (`skipped`, ../../../graph/scanner/skip.rs)
//   rs_tree DIR PREFIX        the files are named PREFIX + their path under DIR (`rust/rofl/` for the engine)
//
// A file or a folder that cannot be read is named on stderr and in a line `-- refused: PATH: why` of the output, the rest is
// scanned, and the exit code is 2.
//
//   node[ast_rs](Id, Kind, File)                 one per named node of the grammar; comments are left out
//   line[ast_rs](Id, Line)                       the line it starts on
//   last[ast_rs](Id, Line)                       the line it ends on, when that is another line
//   child[ast_rs](Parent, Field, Index, Child)   the tree; Field is the grammar's field, `c` where it names none;
//                                                Index counts the children of that field
//   attr[ast_rs](Id, Key, Value)                 `text` of a leaf; `value` of a string, a char or a decimal integer, as
//                                                it evaluates;
//                                                `hole` a name a format string interpolates (`{cmd}`); `token` an
//                                                operator or modifier the grammar keeps unnamed (`+`, `&`, `mut`, `?`);
//                                                `open` on a range that starts with its dots (`..n`);
//                                                `upper` on an identifier that starts with a capital
//   file[ast_rs](RootId, File)                   one per parsed file
//   extern_crate(Name, File)                     a crate scanned, by the name its Cargo.toml gives it, and the file of its
//                                                library's root
//   expanded[ast_rs](Id)                         a call of a macro_rules! of the tree, or of a package it is built with
//                                                (packages.rs) whose arguments are no plain expressions: its `arg`
//                                                children are what it writes, items, or one expression (a block where
//                                                it writes more)
//   written[ast_rs](Id, File, From, To)          a node a macro wrote: the lines of its tokens in the macro's body; its
//                                                `line` is the call's, or its own where the call wrote its first token
//   has_manifest(Root), feature_on(Root, "std")  a Cargo.toml stands over the file, and it has the feature on by default
//   built_for("target_os", "linux")              what `cfg` holds on this machine: the system, the processor, its features
//   edition(File, 2021)                          the edition its package is written in, the workspace's where it says so
//
// A `_` the grammar keeps unnamed is a node of kind `wildcard`, so the places after it keep their index.
//
// The arguments of a macro and of an attribute are tokens to the grammar. Where they read as expressions (`format!`,
// `vec!`, `cfg(test)`), or as items, or piece by piece between their top separators (`json!`), they are given as
// `arg` children, parsed as such; the second argument of `matches!` is its `pattern`. Where nothing of them reads,
// the grammar's token tree stands. A branch of `select!` is the `if let` it does: `x = f() => { .. }` is `if let x = (f()).await { .. }`.
// An arm of `cfg_if!` or `cfg_select!` gives each of its items under an attribute: `#[cfg(all(not(the arms before), its own))]`.
//
// Ids: the file's prefix as the engine reads a volume's (`n`, 16 hex digits, `_`) and a hash of the parent's id and the child's step (its field and its name when it has one,
// its kind and place among its like otherwise), so a node keeps its id when code is added above it.
mod expand;
mod far;
mod packages;
#[path = "../../../../graph/scanner/skip.rs"]
mod skip;

#[path = "../../../../twins/twins.rs"]
mod twins;

use expand::{At, Macro};
use packages::Package;
use skip::skipped;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use tree_sitter::{Node, Parser, Tree};

const BODIES: &[&str] = &["block", "declaration_list", "field_declaration_list", "enum_variant_list", "match_block"];

/// The text of a node outside the bodies under it, hashed: what an edit inside a body leaves as it was.
fn shape(n: Node, src: &str) -> u64 {
    fn cut<'a>(n: Node, src: &'a str, from: &mut usize, out: &mut Vec<&'a [u8]>) {
        let mut c = n.walk();
        for ch in n.children(&mut c) {
            if BODIES.contains(&ch.kind()) {
                out.push(&src.as_bytes()[*from..ch.start_byte().max(*from)]);
                *from = ch.end_byte();
            } else {
                cut(ch, src, from, out);
            }
        }
    }
    if BODIES.contains(&n.kind()) {
        return 0;
    }
    let (mut from, mut out) = (n.start_byte(), Vec::new());
    cut(n, src, &mut from, &mut out);
    out.push(&src.as_bytes()[from..n.end_byte().max(from)]);
    fnv(&out)
}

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

/// One file's facts in the column form: the terms it names, and by relation and arity a column of them an argument.
#[derive(Default)]
struct Columns {
    terms: Vec<String>,
    at: HashMap<String, usize>,
    blocks: Vec<(&'static str, Vec<Vec<usize>>)>,
}

impl Columns {
    fn fact(&mut self, rel: &'static str, args: &[&str]) {
        let b = self.blocks.iter().position(|(r, c)| *r == rel && c.len() == args.len()).unwrap_or_else(|| {
            self.blocks.push((rel, vec![Vec::new(); args.len()]));
            self.blocks.len() - 1
        });
        for (i, a) in args.iter().enumerate() {
            let k = self.at.get(*a).copied().unwrap_or_else(|| {
                self.terms.push(a.to_string());
                self.at.insert(a.to_string(), self.terms.len() - 1);
                self.terms.len() - 1
            });
            self.blocks[b].1[i].push(k);
        }
    }

    fn write(&self, out: &mut String) {
        writeln!(out, "T {}", self.terms.len()).unwrap();
        for t in &self.terms {
            // (a string's escapes are the two forms' own alike, but for the quote)
            match t.strip_prefix('"') {
                Some(s) => writeln!(out, "s {}", s[..s.len() - 1].replace("\\\"", "\"")),
                None if t.parse::<i64>().is_ok() => writeln!(out, "i {t}"),
                None => writeln!(out, "a {t}"),
            }
            .unwrap();
        }
        for (rel, cols) in &self.blocks {
            let book = if *rel == "extern_crate" { "main" } else { "ast_rs" };
            writeln!(out, "R {rel} {book} {} {}", cols.len(), cols[0].len()).unwrap();
            for c in cols {
                for (i, k) in c.iter().enumerate() {
                    if i > 0 {
                        out.push(' ');
                    }
                    base36(*k, out);
                }
                out.push('\n');
            }
        }
    }
}

fn base36(n: usize, out: &mut String) {
    if n >= 36 {
        base36(n / 36, out);
    }
    out.push(char::from_digit((n % 36) as u32, 36).unwrap());
}

fn q(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            '\r' => o.push_str("\\r"),
            // the other control characters are said by their number, as the source writes them
            c if c.is_control() => o.push_str(&format!("\\\\u{{{:x}}}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn numbered(hex: &str) -> Option<char> {
    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
}

/// a string literal's text as it evaluates, for the escapes a name or a flag can hold
fn cooked(raw: &str) -> String {
    let mut o = String::new();
    let mut it = raw.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
            // a character by its number, `\x41` and `\u{29B6}`; a line broken in the text joins the next one's first word
            Some('x') => o.extend(numbered(&it.by_ref().take(2).collect::<String>())),
            Some('u') => o.extend(numbered(&it.by_ref().skip(1).take_while(|c| *c != '}').filter(|c| *c != '_').collect::<String>())),
            Some('\n') => while it.next_if(|c| c.is_whitespace()).is_some() {},
            Some('n') => o.push('\n'),
            Some('t') => o.push('\t'),
            Some('r') => o.push('\r'),
            Some('0') => o.push('\0'),
            Some(x) => o.push(x),
            None => {}
        }
    }
    o
}

/// the names a format string interpolates: `{cmd}`, `{cmd:?}`; `{{` is a brace, `{}` and `{0}` name nothing
fn holes(s: &str) -> Vec<String> {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        if b[i] == b'{' {
            if b.get(i + 1) == Some(&b'{') {
                i += 2;
                continue;
            }
            let st = i + 1;
            let mut j = st;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            if j > st && !b[st].is_ascii_digit() && matches!(b.get(j), Some(b'}') | Some(b':')) {
                out.push(s[st..j].to_string());
            }
            i = j;
        }
        i += 1;
    }
    out
}

const DELIMS: [&str; 22] = ["(", ")", "{", "}", "[", "]", ",", ";", ":", "::", ".", "=>", "->", "<", ">", "|", "=", "#", "!", "'", "\"", "$"];
/// the macros of std, which every crate has by name
const STD: [&str; 38] = ["assert", "assert_eq", "assert_ne", "cfg", "column", "compile_error", "concat", "dbg", "debug_assert", "debug_assert_eq", "debug_assert_ne", "env", "eprint", "eprintln", "file", "format", "format_args", "include", "include_bytes", "include_str", "line", "macro_rules", "matches", "module_path", "option_env", "panic", "print", "println", "stringify", "thread_local", "todo", "try", "unimplemented", "unreachable", "vec", "write", "writeln", "addr_of"];

const WORDS: [&str; 12] = ["mut", "ref", "move", "async", "unsafe", "const", "dyn", "pub", "static", "await", "default", "extern"];

fn only_items(list: Node) -> bool {
    let mut c = list.walk();
    list.named_child_count() > 0 && list.named_children(&mut c).all(|x| x.kind().ends_with("_item") || matches!(x.kind(), "use_declaration" | "attribute_item" | "line_comment" | "block_comment"))
}

struct Scan<'a> {
    out: String,
    /// the facts, where they are asked for in the column form
    columns: Option<Columns>,
    file: &'a str,
    prefix: String,
    /// the file, among those of the tree
    nr: usize,
    tree: &'a Sources,
    parser: Parser,
    /// inside what a macro wrote: the text it wrote stands for these places
    made: Option<Rc<Made>>,
    /// the condition of the arm of `cfg_if!` whose items are given next: its tree, its text and where it stands
    arm: Option<(Tree, String, isize)>,
    /// inside `cfg_select! { windows => { .. } _ => { .. } }`
    select: bool,
}

/// every file of the tree, then those of other packages a macro called here is declared in; a macro is known by its
/// package (0 is the tree) and name
struct Sources {
    files: Vec<Source>,
    packages: Vec<Package>,
    macros: HashMap<(usize, String), Vec<Macro>>,
    /// those with `#[macro_export]`
    exported: HashSet<(usize, String)>,
    /// the package whose macro a call means, where it is not of the package that calls
    links: HashMap<(usize, String), usize>,
    /// the packages read, and of those looked into the files that declare macros
    read: HashSet<usize>,
    unread: HashMap<usize, Vec<(String, String)>>,
    /// where the declarations of a file stand, in order
    declared: HashMap<usize, Vec<(usize, usize)>>,
}

const TWINS: twins::Words = twins::Words {
    blocks: &["block"],
    lists: &["c"],
    branch: ["if_expression", "condition", "consequence", "alternative"],
    binary: &["binary_expression", "let_chain"],
    both: &["&&", "||"],
    wraps: &["parenthesized_expression", "expression_statement"],
    skip: &["line_comment", "block_comment", "attribute_item"],
};

struct Source {
    name: String,
    package: usize,
    /// the library of the tree it is a file of; a test, an example or a program is of none
    lib: Option<String>,
    text: String,
    /// where each line starts, to say the line of a byte
    starts: Vec<usize>,
}

impl Source {
    fn new(name: String, package: usize, text: String) -> Source {
        let starts = std::iter::once(0).chain(text.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1)).collect();
        Source { name, package, lib: None, text, starts }
    }

    fn line_of(&self, byte: usize) -> usize {
        self.starts.partition_point(|&s| s <= byte)
    }
}

struct Made {
    from: Vec<(usize, At)>,
    /// the line of the call in the file, and its byte
    line: usize,
    byte: usize,
}

impl Made {
    fn at(&self, byte: usize) -> At {
        self.from[self.from.partition_point(|(b, _)| *b <= byte).saturating_sub(1)].1
    }
}

impl Sources {
    /// the place is in the declaration of a macro: a token of its body, not of a call
    fn in_macro(&self, a: At) -> bool {
        self.declared.get(&a.0).is_some_and(|d| d[..d.partition_point(|s| s.0 <= a.1)].last().is_some_and(|s| a.1 < s.1))
    }

    /// the macro a call of `name` in file `f` means: the last declared above it, else one of the tree
    fn macro_named(&self, name: &str, f: usize, byte: usize) -> Option<&Macro> {
        let (path, word) = name.rsplit_once("::").unwrap_or(("crate", name));
        let head = path.split("::").next()?.trim_start_matches('$').trim();
        // `rofl::brk!`: another crate of the tree, where the macro is exported to it
        if !matches!(head, "crate" | "self" | "super") && (matches!(head, "std" | "core" | "alloc") || !self.exported.contains(&(0, word.trim().to_string()))) {
            return None;
        }
        let all = self.macros.get(&(0, word.trim().to_string()))?;
        let sees = |m: &Macro| m.block.is_none_or(|b| m.file == f && b.0 <= byte && byte < b.1);
        let open = || all.iter().filter(|m| sees(m) && (!m.gated || all.iter().filter(|m| sees(m)).all(|m| m.gated)));
        open().rfind(|m| m.file == f && m.span.0 < byte).or_else(|| open().find(|m| m.block.is_none()))
    }

    /// the macro a call in file `f` means whose name was written at `at`: in `f`, or in the body of a macro
    fn meant(&self, name: &str, at: At, f: usize, byte: usize) -> Option<&Macro> {
        let p = self.files[at.0].package;
        if p == 0 {
            if let Some(m) = self.macro_named(name, f, byte) {
                return Some(m);
            }
        }
        let (own, word) = self.said(p, name);
        let of = if own && p > 0 && self.macros.contains_key(&(p, word.to_string())) { p } else { *self.links.get(&(p, name.to_string())).or_else(|| self.links.get(&(0, name.to_string())))? };
        let all = self.macros.get(&(of, word.to_string()))?;
        all.iter().find(|m| !m.gated).or(all.first())
    }

    /// whether package `p` calls a macro as its own, and the macro's name
    fn said<'n>(&self, p: usize, name: &'n str) -> (bool, &'n str) {
        let (head, word) = name.rsplit_once("::").unwrap_or(("crate", name));
        (matches!(head, "crate" | "$crate" | "self" | "super") || head == self.packages[p].name, word)
    }

    /// Finds the macros of other packages that the tree calls, and those they call in turn.
    fn link(&mut self) {
        let mut todo: Vec<(usize, String)> = self.files.iter().flat_map(|f| packages::calls(&f.text)).map(|n| (0, n.to_string())).collect();
        let mut seen = HashSet::new();
        // the packages the tree names
        let named: Vec<usize> = self.packages[0].deps.iter().copied().filter(|d| self.files.iter().any(|f| f.text.contains(&*self.packages[*d].name))).collect();
        while let Some((p, name)) = todo.pop() {
            if !seen.insert((p, name.clone())) {
                continue;
            }
            let (own, word) = self.said(p, &name);
            let word = word.to_string();
            let known = own && self.macros.contains_key(&(p, word.clone()));
            let of = if known {
                Some(p)
            } else if let Some((head, _)) = name.split_once("::").filter(|_| !own) {
                let d = self.packages[p].deps.iter().copied().find(|d| self.packages[*d].name == head);
                if let Some(d) = d.filter(|d| self.packages[*d].dir.is_none()) {
                    eprintln!("rs_tree: {name}!: the sources of {} are not on this machine; the call keeps its arguments, not what it writes", self.packages[d].full);
                }
                d.and_then(|d| self.exports(d, &word, 2))
            } else if p == 0 && !STD.contains(&&*word) {
                // by its name alone, brought in by a `use` or a `#[macro_use]`, which name its package
                let mut of: Vec<usize> = named.iter().filter_map(|&d| self.exports(d, &word, 1)).collect();
                of.dedup();
                if of.len() == 1 { of.pop() } else { None }
            } else {
                None
            };
            // `bitflags::bitflags!` in the body of a macro is a path of the crate that calls it
            if of.is_none() && p > 0 && name.contains("::") {
                todo.push((0, name));
                continue;
            }
            let Some(of) = of.filter(|of| p > 0 || *of > 0) else { continue };
            if of != p {
                self.links.insert((p, name), of);
            }
            for m in &self.macros[&(of, word)] {
                todo.extend(packages::calls(&self.files[m.file].text[m.span.0..m.span.1]).into_iter().map(|n| (of, n.to_string())));
            }
        }
    }

    /// the package that declares the macro `word` which package `p` gives: `p`, or one it gives on, `deep` steps away
    fn exports(&mut self, p: usize, word: &str, deep: usize) -> Option<usize> {
        self.read_package(p, word);
        if self.exported.contains(&(p, word.to_string())) {
            return Some(p);
        }
        if deep == 0 { None } else { self.packages[p].deps.clone().into_iter().find_map(|d| self.exports(d, word, deep - 1)) }
    }

    /// the files of package `p` that declare macros, read where one of them is `word`
    fn read_package(&mut self, p: usize, word: &str) {
        let Some(dir) = self.packages[p].dir.clone().filter(|_| !self.read.contains(&p)) else { return };
        let texts = self.unread.remove(&p).unwrap_or_else(|| {
            let mut files = Vec::new();
            walk(&dir, "", &[], &mut files, &mut Vec::new(), &mut Vec::new());
            let text = |f: String| Some((std::fs::read_to_string(dir.join(&f)).ok().filter(|t| t.contains("macro_rules!"))?, f));
            files.into_iter().filter_map(text).collect()
        });
        let declares = |t: &str| t.split("macro_rules!").skip(1).any(|r| r.trim_start().strip_prefix(word).is_some_and(|r| !r.starts_with(|c: char| c == '_' || c.is_alphanumeric())));
        if !texts.iter().any(|(t, _)| declares(t)) {
            self.unread.insert(p, texts);
            return;
        }
        self.read.insert(p);
        let trees = each(texts.len(), |i| parser().parse(&texts[i].0, None).unwrap());
        for ((text, f), tree) in texts.into_iter().zip(trees) {
            self.files.push(Source::new(format!("{}/{f}", self.packages[p].full), p, text));
            self.collect(tree.root_node(), self.files.len() - 1);
        }
    }

    /// what `m!(ts)` in file `f` comes to, the calls of the tree's macros in it written out too, and those a macro of
    /// another package makes
    fn whole(&self, m: &Macro, ts: &[expand::T], f: usize, byte: usize, name: &str) -> Option<Vec<expand::T>> {
        let mut fuel = 20_000;
        let inner = |name: &str, at: At| self.meant(name, at, f, byte).filter(|m| self.files[at.0].package > 0 || self.files[m.file].package == 0);
        let out = expand::deep(expand::expand(m, ts)?, &inner, &mut fuel, 0)?;
        // `$crate` is the crate the macro is of: this one, or the one its call names
        let home = name.split("::").next().filter(|h| name.contains("::") && !matches!(h.trim(), "self" | "super")).unwrap_or("crate").trim();
        Some(expand::homed(out, &|a| match self.files[a.0].package {
            0 => match &self.files[a.0].lib {
                Some(lib) if self.files[f].lib.as_ref() != Some(lib) => lib,
                Some(_) => "crate",
                None => home,
            },
            p => &self.packages[p].name,
        }))
    }

    /// the macros a call of a macro declares: they are called by name after it, as any other
    fn declared_by_calls(&mut self, n: Node, f: usize) {
        let mut st = vec![n];
        while let Some(n) = st.pop() {
            let mut w = n.walk();
            let kids: Vec<_> = n.children(&mut w).collect();
            if n.kind() != "macro_invocation" {
                st.extend(kids.into_iter().rev());
                continue;
            }
            let (Some(name), Some(tt)) = (n.child_by_field_name("macro"), kids.iter().find(|x| x.kind() == "token_tree")) else { continue };
            let text = &self.files[f].text;
            let Some(m) = self.meant(&text[name.byte_range()], At(f, n.start_byte()), f, n.start_byte()).filter(|m| m.declares()) else { continue };
            let Some(ts) = expand::lex(&text[tt.start_byte() + 1..tt.end_byte() - 1], f, tt.start_byte() + 1) else { continue };
            let Some(out) = self.whole(m, &ts, f, n.start_byte(), &text[name.byte_range()]) else { continue };
            for (name, rules) in expand::declared(&out) {
                if let Some(mut m) = expand::macro_of(&rules, f, (n.start_byte(), n.end_byte()), false) {
                    m.made = true;
                    m.block = around(n);
                    self.macros.entry((0, name.to_string())).or_default().push(m);
                }
            }
        }
    }

    fn collect(&mut self, n: Node, f: usize) {
        let mut w = n.walk();
        let (mut gated, mut exported) = (false, false);
        for c in n.children(&mut w).collect::<Vec<_>>() {
            let text = &self.files[f].text[c.byte_range()];
            match c.kind() {
                "attribute_item" => {
                    gated |= text.contains("cfg(feature");
                    exported |= text.contains("macro_export");
                }
                // a doc between `#[macro_export]` and its macro
                "line_comment" | "block_comment" => {}
                "macro_definition" => {
                    let name = c.child_by_field_name("name").map(|x| self.files[f].text[x.byte_range()].to_string());
                    let rules = expand::lex(text, f, c.start_byte()).and_then(|ts| ts.into_iter().find_map(|t| if let expand::T::Group(_, g, ..) = t { Some(g) } else { None }));
                    if let (Some(name), Some(mut m)) = (name, rules.and_then(|g| expand::macro_of(&g, f, (c.start_byte(), c.end_byte()), gated))) {
                        m.block = around(c);
                        let name = (self.files[f].package, name);
                        if exported {
                            self.exported.insert(name.clone());
                        }
                        self.declared.entry(f).or_default().push(m.span);
                        self.macros.entry(name).or_default().push(m);
                    }
                    (gated, exported) = (false, false);
                }
                _ => {
                    (gated, exported) = (false, false);
                    self.collect(c, f);
                }
            }
        }
    }
}

impl Scan<'_> {
    /// the line of a byte of the text read: in what a macro wrote, the line of the call for a token of the macro's own
    fn line_of(&self, byte: usize) -> usize {
        let Some(m) = &self.made else { return self.tree.files[self.nr].line_of(byte) };
        let a = m.at(byte);
        if a.0 != self.nr || self.tree.in_macro(a) { m.line } else { self.tree.files[a.0].line_of(a.1) }
    }

    /// where the macro has the lines a node stands for: its first token and its last there
    fn written(&mut self, a: usize, b: usize, id: &str) {
        let Some(m) = self.made.clone() else { return };
        let (from, to) = (m.from.partition_point(|(x, _)| *x < a), m.from.partition_point(|(x, _)| *x < b));
        let own: Vec<At> = m.from[from..to].iter().map(|x| x.1).filter(|x| self.tree.in_macro(*x)).collect();
        let Some(first) = own.first() else { return };
        let f = &self.tree.files[first.0];
        let lines = own.iter().filter(|x| x.0 == first.0).map(|x| f.line_of(x.1));
        let (l, z) = (f.line_of(first.1), lines.max().unwrap());
        self.fact("written", &[&q(id), &q(&f.name), &l.to_string(), &z.max(l).to_string()]);
    }

    /// What the macro called here wrote, one of the tree or (`foreign`) of another package, given as its `arg` children: items where items stand, else one
    /// expression, a block where it is more than one.
    fn expanded(&mut self, n: Node, src: &str, base: isize, id: &str, foreign: bool) -> bool {
        let Some(mac) = n.child_by_field_name("macro") else { return false };
        let name = &src[mac.byte_range()];
        let mut c = n.walk();
        let Some(tt) = n.children(&mut c).find(|x| x.kind() == "token_tree") else { return false };
        let at = (n.start_byte() as isize + base) as usize;
        let byte = self.made.as_ref().map_or(at, |m| m.byte);
        let name: String = name.chars().filter(|c| !c.is_whitespace()).collect();
        let said = self.made.as_ref().map_or(At(self.nr, at), |m| m.at(mac.end_byte() - 1));
        let tree = self.tree;
        let meant = tree.meant(&name, said, self.nr, byte);
        let own: Option<fn(&[expand::T]) -> Option<Vec<expand::T>>> = match &*name {
            _ if meant.is_some() || foreign => None,
            "thread_local" | "std::thread_local" => Some(expand::statics),
            "paste" | "paste::paste" | "::paste::paste" | "paste::item" | "paste::expr" | "pastey::paste" => Some(expand::paste),
            _ => None,
        };
        let meant = meant.filter(|m| foreign == (tree.files[m.file].package > 0));
        if meant.is_none() && own.is_none() {
            return false;
        }
        let (a, z) = (tt.start_byte() + 1, tt.end_byte() - 1);
        let Some(mut ts) = expand::lex(&src[a..z], self.nr, (a as isize + base) as usize) else { return false };
        if let Some(m) = &self.made {
            ts = expand::moved(ts, &|x| m.at(x.1));
        }
        let Some(out) = meant.map_or_else(|| own.and_then(|w| w(&ts)), |m| tree.whole(m, &ts, self.nr, byte, &name)) else { return false };
        let line = self.line_of(at);
        let items = n.parent().is_none_or(|p| matches!(p.kind(), "source_file" | "declaration_list") || p.kind() == "expression_statement" && p.parent().is_some_and(|g| g.kind() == "source_file"));
        let ty = n.parent().is_some_and(|p| {
            matches!(p.kind(), "tuple_type" | "type_arguments" | "reference_type" | "pointer_type" | "array_type" | "generic_type" | "field_declaration" | "ordered_field_declaration_list" | "type_item" | "parameter" | "impl_item" | "type_binding")
                || ["type", "return_type", "trait"].iter().any(|f| p.child_by_field_name(f) == Some(n))
        });
        const HEAD: [&str; 2] = ["fn f(){g(", "fn f(){g({"];
        let ways = if items { vec![("", "")] } else if ty { vec![("type A=(", ",);")] } else { vec![(HEAD[0], ")}"), (HEAD[1], "})}")] };
        // items a statement writes stand in the function's own block, where what follows names them
        let stands = n.parent().is_some_and(|p| p.kind() == "block" || p.kind() == "expression_statement");
        let ways = if stands { [vec![("", "")], ways].concat() } else { ways };
        // an attribute on a closure's parameter, or on a block, is not in the grammar: read once more without any
        let out = expand::typed(&out, ty);
        let bare = expand::bare(&out);
        for (out, (head, tail)) in ways.iter().map(|w| (&out, w)).chain(ways.iter().map(|w| (&bare, w))) {
            let (mut t, mut from) = (head.to_string(), vec![(0, meant.map_or(At(self.nr, at), |m| At(m.file, m.span.0)))]);
            expand::text(out, &mut t, &mut from);
            t.push_str(tail);
            if t.len() > 1 << 20 {
                return false;
            }
            let Some(tree) = self.parse(&t) else { continue };
            let plain = head.is_empty();
            let list = if plain { Some(tree.root_node()) } else { find(tree.root_node(), if ty { "tuple_type" } else { "arguments" }) };
            let Some(list) = list.filter(|l| if plain { items || only_items(*l) } else { l.named_child_count() == 1 }) else { continue };
            let before = self.made.replace(Rc::new(Made { from, line, byte }));
            self.fact("expanded", &[&q(id)]);
            let mut all = Vec::new();
            if items { spread(list, &[], &mut all) } else { all = stand(list) }
            self.give_each(all, &t, 0, id, &mut 0);
            self.made = before;
            return true;
        }
        false
    }

    /// The branches of tokio's and futures' `select!`, an `arg` each (`expand::select`).
    fn selected(&mut self, n: Node, src: &str, base: isize, id: &str) -> bool {
        let Some(mac) = n.child_by_field_name("macro").filter(|m| src[m.byte_range()].rsplit("::").next().is_some_and(|w| w.starts_with("select"))) else { return false };
        let mut c = n.walk();
        let Some(tt) = n.children(&mut c).find(|x| x.kind() == "token_tree") else { return false };
        let (a, z) = (tt.start_byte() + 1, tt.end_byte() - 1);
        let at = (mac.start_byte() as isize + base) as usize;
        let Some(mut ts) = expand::lex(&src[a..z], self.nr, (a as isize + base) as usize) else { return false };
        if let Some(m) = &self.made {
            ts = expand::moved(ts, &|x| m.at(x.1));
        }
        let Some(out) = expand::select(&ts) else { return false };
        let (line, byte) = (self.line_of(at), self.made.as_ref().map_or(at, |m| m.byte));
        const HEAD: &str = "fn f(){g(";
        let (mut t, mut from) = (HEAD.to_string(), vec![(0, self.made.as_ref().map_or(At(self.nr, at), |m| m.at(at)))]);
        expand::text(&out, &mut t, &mut from);
        t.push_str(");}");
        let Some(tree) = self.parse(&t) else { return false };
        let Some(list) = find(tree.root_node(), "arguments") else { return false };
        let before = self.made.replace(Rc::new(Made { from, line, byte }));
        self.give(list, &t, 0, id, &mut 0);
        self.made = before;
        true
    }

    fn fact(&mut self, rel: &'static str, args: &[&str]) {
        if let Some(c) = &mut self.columns {
            return c.fact(rel, args);
        }
        writeln!(self.out, "{rel}[ast_rs]({}).", args.join(", ")).unwrap();
    }

    /// `base` is where `src` starts in the file: 0 for the file itself, the place of a macro's arguments for them
    fn node(&mut self, n: Node, src: &str, base: isize, id: &str) {
        // a part the grammar could not read is the atom `error`: `ERROR` would read as a variable and refuse the file
        // `v[..=i]`: the grammar reads it as `..` with `i` assigned to it
        let upto = n.kind() == "assignment_expression" && src[n.start_byte()..].starts_with("..=");
        let kind = if n.is_error() { "error" } else if upto { "range_expression" } else if n.kind() == "generic_type_with_turbofish" { "generic_type" } else { n.kind() };
        if let Some(cl) = n.child_by_field_name("left").filter(|l| l.kind() == "closure_expression" && n.kind().contains("assignment")) {
            return self.closure_that_assigns(n, cl, src, base, id);
        }
        self.stands(id, kind, n.start_byte(), n.end_byte(), base);
        let text = &src[n.start_byte()..n.end_byte()];
        // `b"x"` is bytes and `c"x"` a CStr, no text
        if kind.ends_with("_literal") && text.starts_with(['b', 'c']) {
            self.fact("attr", &[&q(id), "of", &q(&text[..1])]);
        }
        if let Some(end) = n.child_by_field_name("right").filter(|_| upto) {
            self.fact("attr", &[&q(id), "token", "\"..=\""]);
            let cid = self.child_id(id, "c", end, src, &mut Vec::new());
            self.fact("child", &[&q(id), "c", "0", &q(&cid)]);
            self.node(end, src, base, &cid);
            return;
        }
        if kind == "string_literal" || kind == "raw_string_literal" {
            let inner = match (text.find('"'), text.rfind('"')) {
                (Some(i), Some(j)) if j > i => &text[i + 1..j],
                _ => "",
            };
            let v = if kind == "string_literal" { cooked(inner) } else { inner.to_string() };
            self.fact("attr", &[&q(id), "value", &q(&v)]);
            for h in holes(inner) {
                self.fact("attr", &[&q(id), "hole", &q(&h)]);
            }
            return;
        }
        if kind == "char_literal" {
            let inner = text.trim_start_matches('b').trim_matches('\'');
            self.fact("attr", &[&q(id), "value", &q(&cooked(inner))]);
            return;
        }
        if kind == "integer_literal" {
            let digits: String = text.chars().filter(|c| *c != '_').take_while(|c| c.is_ascii_digit()).collect();
            if !text.starts_with("0x") && !text.starts_with("0b") && !text.starts_with("0o") && !digits.is_empty() && digits.len() < 16 {
                self.fact("attr", &[&q(id), "value", digits.trim_start_matches('0').chars().next().map_or("0", |_| digits.trim_start_matches('0'))]);
            }
        }
        if kind == "identifier" && text.starts_with(|c: char| c.is_uppercase()) {
            self.fact("attr", &[&q(id), "upper", "true"]);
        }
        if n.named_child_count() == 0 && text.len() <= 120 {
            // `r#type` is the name `type`
            self.fact("attr", &[&q(id), "text", &q(if kind.ends_with("identifier") { text.trim_start_matches("r#") } else { text })]);
        }
        if (kind == "macro_invocation" || kind == "attribute") && (self.expanded(n, src, base, id, false) || self.selected(n, src, base, id) || self.macro_args(n, src, base, id, true) || self.expanded(n, src, base, id, true) || self.macro_args(n, src, base, id, false)) {
            // the macro's name is still its child; its token tree is replaced by the expressions it reads as
            let mut c = n.walk();
            for (i, ch) in n.children(&mut c).enumerate() {
                if ch.is_named() && ch.kind() != "token_tree" {
                    let f = n.field_name_for_child(i as u32).unwrap_or("c");
                    let cid = self.child_id(id, f, ch, src, &mut Vec::new());
                    self.fact("child", &[&q(id), f, "0", &q(&cid)]);
                    self.node(ch, src, base, &cid);
                }
            }
            return;
        }
        let mut counts: Vec<(String, usize)> = Vec::new();
        let mut like: Vec<(String, usize)> = Vec::new();
        let mut c = n.walk();
        for (i, ch) in n.children(&mut c).enumerate() {
            let f = n.field_name_for_child(i as u32);
            if !ch.is_named() {
                let t = &src[ch.start_byte()..ch.end_byte()];
                if kind == "range_expression" && i == 0 {
                    self.fact("attr", &[&q(id), "open", "\"start\""]);
                }
                if t == "_" {
                    let f = f.unwrap_or("c");
                    let at = bump(&mut counts, f);
                    let nth = bump(&mut like, &format!("{f}/_"));
                    let cid = format!("{}{:012x}", self.prefix, fnv(&[id.as_bytes(), format!("{f}/_#{nth}").as_bytes()]) & 0xffff_ffff_ffff);
                    self.fact("child", &[&q(id), f, &at.to_string(), &q(&cid)]);
                    self.fact("node", &[&q(&cid), "wildcard", &q(self.file)]);
                    self.fact("line", &[&q(&cid), &self.line_of((ch.start_byte() as isize + base) as usize).to_string()]);
                    continue;
                }
                if kind == "unary_expression" && t == "!" {
                    self.fact("attr", &[&q(id), "token", &q(t)]);
                    continue;
                }
                if kind == "expression_statement" && t == ";" {
                    self.fact("attr", &[&q(id), "token", &q(t)]);
                    continue;
                }
                let word = t.chars().all(|c| c.is_ascii_alphabetic());
                if (word && WORDS.contains(&t)) || (!word && !DELIMS.contains(&t)) || f == Some("operator") || f.is_some() && !DELIMS.contains(&t) {
                    self.fact("attr", &[&q(id), f.unwrap_or("token"), &q(t)]);
                }
                continue;
            }
            if ch.is_extra() || ch.kind().ends_with("comment") {
                continue;
            }
            if ch.kind() == "mutable_specifier" {
                self.fact("attr", &[&q(id), "token", "\"mut\""]);
                continue;
            }
            let f = f.unwrap_or("c");
            let at = bump(&mut counts, f);
            let cid = self.child_id(id, f, ch, src, &mut like);
            self.fact("child", &[&q(id), f, &at.to_string(), &q(&cid)]);
            self.node(ch, src, base, &cid);
        }
    }

    fn stands(&mut self, id: &str, kind: &str, from: usize, to: usize, base: isize) {
        let (a, b) = ((from as isize + base) as usize, (to as isize + base) as usize);
        let (l1, l2) = (self.line_of(a), self.line_of(b.saturating_sub(1).max(a)));
        self.fact("node", &[&q(id), kind, &q(self.file)]);
        self.fact("line", &[&q(id), &l1.to_string()]);
        if l2 > l1 {
            self.fact("last", &[&q(id), &l2.to_string()]);
        }
        self.written(a, b, id);
    }

    /// `|b| x = f(b)`: the grammar reads it as `(|b| x) = f(b)`; the assignment is what the closure does.
    fn closure_that_assigns(&mut self, n: Node, cl: Node, src: &str, base: isize, id: &str) {
        self.stands(id, "closure_expression", n.start_byte(), n.end_byte(), base);
        let mut like = Vec::new();
        let mut c = cl.walk();
        for ch in cl.children(&mut c).filter(|c| c.end_byte() <= cl.child_by_field_name("body").map_or(0, |b| b.start_byte())) {
            let f = if ch.kind() == "closure_parameters" { "parameters" } else { "return_type" };
            if ch.is_named() && !ch.is_extra() {
                let cid = self.child_id(id, f, ch, src, &mut like);
                self.fact("child", &[&q(id), f, "0", &q(&cid)]);
                self.node(ch, src, base, &cid);
            } else if WORDS.contains(&&src[ch.byte_range()]) {
                self.fact("attr", &[&q(id), "token", &q(&src[ch.byte_range()])]);
            }
        }
        let part = |of: &str, step: &str| format!("{}{:012x}", self.prefix, fnv(&[of.as_bytes(), step.as_bytes()]) & 0xffff_ffff_ffff);
        let does = part(id, "body/assigns");
        let left = part(&does, "left");
        self.fact("child", &[&q(id), "body", "0", &q(&does)]);
        let Some(to) = cl.child_by_field_name("body") else { return };
        self.stands(&does, n.kind(), to.start_byte(), n.end_byte(), base);
        self.fact("child", &[&q(&does), "left", "0", &q(&left)]);
        if to.is_named() {
            self.node(to, src, base, &left);
        } else {
            self.stands(&left, "wildcard", to.start_byte(), to.end_byte(), base);
        }
        if let Some(op) = n.child_by_field_name("operator") {
            self.fact("attr", &[&q(&does), "operator", &q(&src[op.byte_range()])]);
        }
        if let Some(r) = n.child_by_field_name("right") {
            let cid = self.child_id(&does, "right", r, src, &mut like);
            self.fact("child", &[&q(&does), "right", "0", &q(&cid)]);
            self.node(r, src, base, &cid);
        }
    }

    /// A child's id: its parent's and its step. The step is its name where it has one, else its shape outside the
    /// bodies it holds (`shape`), each counted among its siblings alike: code added beside a node, or inside the body
    /// of one, leaves the ids of the others as they were.
    fn child_id(&self, parent: &str, field: &str, ch: Node, src: &str, like: &mut Vec<(String, usize)>) -> String {
        let name = ch.child_by_field_name("name").filter(|x| x.named_child_count() == 0).map(|x| &src[x.start_byte()..x.end_byte()]);
        let step = match name {
            Some(nm) => format!("{field}/{}/{nm}", ch.kind()),
            None => format!("{field}/{}~{:x}", ch.kind(), shape(ch, src)),
        };
        let step = match bump(like, &step) {
            0 => step,
            nth => format!("{step}#{nth}"),
        };
        format!("{}{:012x}", self.prefix, fnv(&[parent.as_bytes(), step.as_bytes()]) & 0xffff_ffff_ffff)
    }

    /// The arguments of a macro read as expressions: true when they parse as such, and then they are given.
    fn macro_args(&mut self, n: Node, src: &str, base: isize, id: &str, whole: bool) -> bool {
        let mut c = n.walk();
        let Some(tt) = n.children(&mut c).find(|x| x.kind() == "token_tree") else { return false };
        if tt.end_byte() - tt.start_byte() < 2 {
            return false;
        }
        let inner = &src[tt.start_byte() + 1..tt.end_byte() - 1];
        if inner.trim().is_empty() {
            return true;
        }
        let name = n.child_by_field_name("macro").map(|m| &src[m.start_byte()..m.end_byte()]).unwrap_or("");
        if name == "macro_rules" {
            return false;
        }
        if name == "stringify" {
            return true; // it is the text it is given, and runs nothing
        }
        let mut i = 0;
        let mut tc = tt.walk();
        if whole && name == "vec" && tt.children(&mut tc).any(|t| t.kind() == ";" || (t.kind() != "token_tree" && &src[t.start_byte()..t.end_byte()] == ";")) {
            self.fact("attr", &[&q(id), "token", &q(";")]);
        }
        self.select = name.rsplit("::").next() == Some("cfg_select");
        self.tokens(inner, base + tt.start_byte() as isize + 1, id, &mut i, name == "matches", whole && !name.ends_with("json"))
    }

    /// `inner` (at `at` in the file) as a list of expressions, else as items, else piece by piece between its top
    /// separators, a bracketed piece opened in its turn. False when nothing of it reads.
    /// `whole`: no piece by piece.
    fn tokens(&mut self, inner: &str, at: isize, id: &str, i: &mut usize, pat: bool, whole: bool) -> bool {
        const HEAD: &str = "fn f(){g(";
        if !pat {
            if let Some(tree) = self.parse(&format!("{HEAD}{inner});}}")) {
                let wrapped = format!("{HEAD}{inner});}}");
                if let Some(args) = find(tree.root_node(), "arguments") {
                    self.give(args, &wrapped, at - HEAD.len() as isize, id, i);
                    return true;
                }
            }
            if inner.contains(';') || inner.contains("fn ") {
                if let Some(tree) = self.parse(inner) {
                    self.give(tree.root_node(), inner, at, id, i);
                    return true;
                }
            }
        }
        // `cfg_if! { if #[cfg(unix)] { mod unix; pub use unix::*; } else { .. } }`: each braced group of items, every branch
        if !pat && (inner.contains(';') || inner.contains("fn ")) {
            let (mut any, mut end, mut before) = (false, 0, Vec::new());
            for (a, b) in groups(inner) {
                let t = &inner[a..b];
                // the arm's own condition, and that of no arm before it, as an attribute on each item of the arm
                let head = inner[end..a - 1].trim();
                let own = if self.select { head.strip_suffix("=>").map(|x| x.trim_matches([',', ' ', '\n'])).filter(|x| *x != "_") } else { head.split_once("#[cfg(").and_then(|(_, x)| x.strip_suffix(")]")) };
                let arm = (own.is_some() || !before.is_empty()).then(|| format!("#[cfg(all({}))]", before.iter().map(|c| format!("not({c})")).chain(own.map(str::to_string)).collect::<Vec<_>>().join(",")));
                self.arm = arm.and_then(|c| Some((self.parse(&c)?, c, at + end as isize)));
                before.extend(own);
                end = b + 1;
                if t.contains(';') || t.contains("fn ") {
                    if let Some(tree) = self.parse(t) {
                        self.give(tree.root_node(), t, at + a as isize, id, i);
                        any = true;
                    } else {
                        // a branch that ends in its value: `{ let s = read()?; Ok(s) }`
                        const BODY: &str = "fn f(){";
                        let wrapped = format!("{BODY}{t}}}");
                        if let Some(tree) = self.parse(&wrapped) {
                            if let Some(body) = find(tree.root_node(), "block") {
                                self.give(body, &wrapped, at + a as isize - BODY.len() as isize, id, i);
                                any = true;
                            }
                        }
                    }
                }
            }
            self.arm = None;
            if any {
                return true;
            }
        }
        if whole {
            return false;
        }
        let mut pieces = pieces(inner);
        if pat {
            // `matches!(Span::<_, u8>::new(x), Err(_))`: the first comma after which an expression is whole
            let whole = (0..pieces.len().saturating_sub(1)).find(|&k| self.parse(&format!("{HEAD}{});}}", &inner[..pieces[k].1])).is_some());
            if let Some(k) = whole.filter(|&k| k > 0) {
                let end = pieces[k].1;
                pieces.splice(..=k, [(0, end)]);
            }
        }
        if pieces.len() == 1 && !pat {
            let (a, b) = pieces[0];
            let t = inner[a..b].trim();
            let lead = a + (inner[a..b].len() - inner[a..b].trim_start().len());
            return t.len() >= 2 && "([{".contains(&t[..1]) && self.tokens(&t[1..t.len() - 1], at + lead as isize + 1, id, i, false, false);
        }
        let mut any = false;
        for (k, (a, b)) in pieces.into_iter().enumerate() {
            if pat && k == 1 {
                const PH: &str = "fn f(){match x{";
                let wrapped = format!("{PH}{}=>(),}}}}", &inner[a..]);
                if let Some(tree) = self.parse(&wrapped) {
                    if let Some(arm) = find(tree.root_node(), "match_arm") {
                        if let Some(p) = arm.child_by_field_name("pattern") {
                            let cid = format!("{}{:012x}", self.prefix, fnv(&[id.as_bytes(), b"pat"]) & 0xffff_ffff_ffff);
                            self.fact("child", &[&q(id), "pattern", "0", &q(&cid)]);
                            self.node(p, &wrapped, at + a as isize - PH.len() as isize, &cid);
                            any = true;
                        }
                    }
                }
                break;
            }
            any |= self.tokens(&inner[a..b], at + a as isize, id, i, false, false);
        }
        any
    }

    fn parse(&mut self, text: &str) -> Option<Tree> {
        self.parser.parse(text, None).filter(|t| !t.root_node().has_error())
    }

    fn give(&mut self, list: Node, src: &str, shift: isize, id: &str, i: &mut usize) {
        self.give_each(stand(list), src, shift, id, i);
    }

    fn give_each(&mut self, list: Vec<Node>, src: &str, shift: isize, id: &str, i: &mut usize) {
        let arm = self.arm.take();
        for a in list {
            let on = arm.as_ref().and_then(|(t, c, s)| Some((t.root_node().named_child(0)?, c.as_str(), *s)));
            for (a, src, shift) in on.into_iter().chain([(a, src, shift)]) {
                let cid = format!("{}{:012x}", self.prefix, fnv(&[id.as_bytes(), format!("arg#{i}").as_bytes()]) & 0xffff_ffff_ffff);
                self.fact("child", &[&q(id), "arg", &i.to_string(), &q(&cid)]);
                self.node(a, src, shift, &cid);
                *i += 1;
            }
        }
    }
}

fn stand(list: Node) -> Vec<Node> {
    let mut w = list.walk();
    list.children(&mut w).filter(|a| a.is_named() && !a.is_extra() && !a.kind().ends_with("comment")).collect()
}

/// Items of a macro whose own macro wrote some of them: `#[cfg(unix)] { mod a; mod b; }` is each of the two under the attribute.
fn spread<'t>(list: Node<'t>, over: &[Node<'t>], out: &mut Vec<Node<'t>>) {
    let mut on = over.to_vec();
    for a in stand(list) {
        let inner = Some(a).filter(|a| a.kind() == "expression_statement").and_then(|a| a.named_child(0)).unwrap_or(a);
        if a.kind() == "attribute_item" {
            on.push(a);
            continue;
        }
        if inner.kind() == "block" {
            spread(inner, &on, out);
        } else {
            out.extend(on.iter().copied().chain([a]));
        }
        on.truncate(over.len());
    }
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

fn find<'t>(root: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut stack = vec![root];
    while let Some(x) = stack.pop() {
        if x.kind() == kind {
            return Some(x);
        }
        let mut w = x.walk();
        let mut ch: Vec<_> = x.children(&mut w).collect();
        ch.reverse();
        stack.extend(ch);
    }
    None
}

/// where the string or the character begun at `i` ends; `i` itself at a lifetime
fn text_end(s: &str, i: usize) -> usize {
    let b = s.as_bytes();
    let mut j = i + 1;
    if b[i] == b'\'' && b.get(j) != Some(&b'\\') {
        j += s[j..].chars().next().map_or(0, char::len_utf8);
        return if b.get(j) == Some(&b'\'') { j } else { i };
    }
    while j < b.len() && b[j] != b[i] {
        j += if b[j] == b'\\' { 2 } else { 1 };
    }
    j
}

/// the insides of the top `{ }` groups of `s`, strings kept whole
fn groups(s: &str) -> Vec<(usize, usize)> {
    let b = s.as_bytes();
    let (mut out, mut depth, mut from, mut i) = (Vec::new(), 0i32, 0, 0);
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' => i = text_end(s, i),
            b'{' => {
                if depth == 0 {
                    from = i + 1;
                }
                depth += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    out.push((from, i));
                }
            }
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    out
}

/// the spans of `s` between its top `,` `;` `=>` and `:` (not `::`), brackets and strings kept whole
fn pieces(s: &str) -> Vec<(usize, usize)> {
    let b = s.as_bytes();
    let (mut out, mut depth, mut from, mut i) = (Vec::new(), 0i32, 0, 0);
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' => i = text_end(s, i),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' | b';' if depth == 0 => {
                out.push((from, i));
                from = i + 1;
            }
            b'=' if depth == 0 && b.get(i + 1) == Some(&b'>') => {
                out.push((from, i));
                from = i + 2;
                i += 1;
            }
            b':' if depth == 0 => {
                if b.get(i + 1) == Some(&b':') {
                    i += 1;
                } else {
                    out.push((from, i));
                    from = i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    if from < b.len() {
        out.push((from, b.len()));
    }
    out.retain(|(a, z)| !s[*a..*z].trim().is_empty());
    out
}

/// the block a node stands in, the nearest
fn around(n: Node) -> Option<(usize, usize)> {
    std::iter::successors(n.parent(), Node::parent).find(|p| p.kind() == "block").map(|p| (p.start_byte(), p.end_byte()))
}

/// `refused`: the folders that cannot be read, each with why.
fn walk(dir: &Path, rel: &str, skip: &[String], files: &mut Vec<String>, dirs: &mut Vec<String>, refused: &mut Vec<(String, String)>) {
    dirs.push(rel.to_string());
    let mut es: Vec<_> = match std::fs::read_dir(dir.join(rel)) {
        Ok(es) => es.filter_map(|e| e.ok()).collect(),
        Err(e) => return refused.push((rel.to_string(), e.to_string())),
    };
    es.sort_by_key(|e| e.file_name());
    for e in es {
        let name = e.file_name().to_string_lossy().to_string();
        let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if skipped(&r, skip) {
            continue;
        }
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if name != "target" && !name.starts_with('.') {
                walk(dir, &r, skip, files, dirs, refused);
            }
        } else if name.ends_with(".rs") {
            files.push(r);
        }
    }
}

/// The files read, each a `-- reads: PATH` line the engine finds a place's text by, and the libraries of the tree:
/// `extern_crate(Name, File)`, the name another crate says for each and the file of its root, by the manifests under
/// `dir` and the nearest above it.
fn roots(dir: &Path, prefix: &str, files: &[String]) -> (String, String) {
    let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    // (the directory the files are named from: `dir` less the prefix, where it ends with it)
    let named_from = if prefix.is_empty() { Some(dir.clone()) } else { dir.to_str().and_then(|d| format!("{d}/").strip_suffix(&format!("/{prefix}")).map(std::path::PathBuf::from)) };
    let mut reads: String = named_from.iter().map(|d| format!("-- root: {}\n", d.display())).chain(files.iter().map(|f| format!("-- reads: {}\n", dir.join(f).display()))).collect();
    let mut at: Vec<std::path::PathBuf> = files.iter().flat_map(|f| dir.join(f).ancestors().skip(1).take_while(|d| d.starts_with(&dir)).map(Path::to_path_buf).collect::<Vec<_>>()).collect();
    at.extend(dir.ancestors().skip(1).find(|d| d.join("Cargo.toml").is_file()).map(Path::to_path_buf));
    at.sort();
    at.dedup();
    let mut crates = String::new();
    for d in at {
        let Ok(text) = std::fs::read_to_string(d.join("Cargo.toml")) else { continue };
        reads.push_str(&format!("-- reads: {}\n", d.join("Cargo.toml").display()));
        let says = |table: &str, key: &str| {
            let body = text.split_once(&format!("[{table}]"))?.1;
            let body = body.split("\n[").next()?;
            body.lines().find_map(|l| Some(l.trim().strip_prefix(key)?.trim_start().strip_prefix('=')?.trim().strip_prefix('"')?.split('"').next()?.to_string()))
        };
        let Some(name) = says("lib", "name").or_else(|| says("package", "name")) else { continue };
        let root = d.join(says("lib", "path").unwrap_or_else(|| "src/lib.rs".into()));
        let Some(root) = root.strip_prefix(&dir).ok().map(|r| r.to_string_lossy().replace('\\', "/")) else { continue };
        if files.contains(&root) {
            crates.push_str(&format!("extern_crate({}, {}).\n", q(&name.replace('-', "_")), q(&format!("{prefix}{root}"))));
        }
    }
    (reads, crates)
}

fn main() {
    // a macro that calls itself goes deep
    std::thread::Builder::new().stack_size(STACK).spawn(scan).unwrap().join().unwrap();
}

const STACK: usize = 1 << 30;

/// `of` each of `n`, over the cores (no more than ROFL_JOBS), in order.
fn each<T: Send>(n: usize, of: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let cores = std::thread::available_parallelism().map_or(1, |c| c.get());
    let jobs = std::env::var("ROFL_JOBS").ok().and_then(|j| j.parse().ok()).map_or(cores, |j: usize| j.clamp(1, cores)).min(n);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut all: Vec<(usize, T)> = std::thread::scope(|sc| {
        let run = || {
            let mut mine = Vec::new();
            loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= n {
                    return mine;
                }
                mine.push((i, of(i)));
            }
        };
        let kids: Vec<_> = (0..jobs).map(|_| std::thread::Builder::new().stack_size(STACK).spawn_scoped(sc, run).unwrap()).collect();
        kids.into_iter().flat_map(|k| k.join().unwrap()).collect()
    });
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

fn parser() -> Parser {
    let mut p = Parser::new();
    p.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    p
}

fn scan() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.iter().position(|a| a == "--out").map(|i| {
        args.remove(i);
        args.remove(i)
    });
    let same = args.iter().position(|a| a == "--twins").map(|i| args.remove(i)).is_some();
    // (@twins reads the facts as text, and writes its own)
    let columns = args.iter().position(|a| a == "--columns").map(|i| args.remove(i)).is_some() && !same;
    let mut skip = Vec::new();
    while let Some(i) = args.iter().position(|a| a == "--skip").filter(|i| i + 1 < args.len()) {
        args.remove(i);
        skip.push(args.remove(i));
    }
    if args.is_empty() {
        eprintln!("usage: rs_tree DIR [PREFIX] [--columns] [--skip GLOB]... [--out OUT] [--twins]");
        std::process::exit(1);
    }
    let dir = Path::new(&args[0]);
    let prefix = args.get(1).cloned().unwrap_or_default();
    let (mut files, mut dirs, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    walk(dir, "", &skip, &mut files, &mut dirs, &mut refused);
    if let Some((_, why)) = refused.iter().find(|r| r.0.is_empty()) {
        eprintln!("rs_tree: {}: {why}", dir.display());
        std::process::exit(1);
    }
    // (a link to nothing, bytes that are no text)
    let texts = each(files.len(), |i| std::fs::read_to_string(dir.join(&files[i])));
    let (mut read, mut kept) = (Vec::new(), Vec::new());
    for (f, text) in files.into_iter().zip(texts) {
        match text {
            Ok(t) => {
                read.push(t);
                kept.push(f);
            }
            Err(e) => refused.push((f, e.to_string())),
        }
    }
    let files = kept;
    let manifests = packages::manifests(dir, &dirs);
    let abs = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let mut all = String::new();
    // the Cargo.toml of each file, and the features it has by default
    let mut known: HashMap<PathBuf, Vec<String>> = HashMap::new();
    let mut libs: HashMap<PathBuf, String> = HashMap::new();
    let mut sets: HashMap<PathBuf, Vec<String>> = HashMap::new();
    let mut editions: HashMap<PathBuf, (u32, Option<PathBuf>)> = HashMap::new();
    let built: Vec<Option<(PathBuf, Vec<String>)>> = files
        .iter()
        .map(|f| {
            let m = packages::manifest(&abs.join(f))?;
            let on = known.entry(m.clone()).or_insert_with(|| {
                let toml = std::fs::read_to_string(&m).unwrap_or_default();
                libs.extend(packages::library(&m).map(|(name, root)| (root, name)));
                sets.insert(m.clone(), packages::build_cfgs(&std::fs::read_to_string(m.with_file_name("build.rs")).unwrap_or_default()));
                editions.extend(packages::edition(&m).map(|e| (m.clone(), e)));
                packages::features(&toml)
            }).clone();
            Some((m, on))
        })
        .collect();
    if columns {
        all.push_str("-- rofl columns 1\n");
        // what was read, so that a kept world knows when the scan is stale: each file, each folder for a file added, and
        // the lock that says the packages
        let mut tomls: Vec<_> = built.iter().flatten().map(|(m, _)| m.clone()).chain(manifests.iter().cloned()).collect();
        tomls.sort();
        tomls.dedup();
        for f in files.iter().chain(&dirs).map(|f| abs.join(f)).chain(packages::lock(dir)).chain(tomls) {
            writeln!(all, "-- reads: {}", f.display()).unwrap();
        }
    }
    let mut sources = Sources { files: Vec::new(), macros: HashMap::new(), exported: HashSet::new(), declared: HashMap::new(), packages: packages::locked(dir), links: HashMap::new(), read: HashSet::new(), unread: HashMap::new() };
    let parsed = each(read.len(), |i| parser().parse(&read[i], None).unwrap());
    let mut trees = Vec::new();
    for (i, (text, tree)) in read.into_iter().zip(parsed).enumerate() {
        let mut file = Source::new(format!("{prefix}{}", files[i]), 0, text);
        file.lib = built[i].as_ref().and_then(|(toml, _)| packages::of_library(&abs.join(&files[i]), toml, &libs));
        sources.files.push(file);
        sources.collect(tree.root_node(), i);
        trees.push(tree);
    }
    sources.link();
    for (i, tree) in trees.iter().enumerate() {
        sources.declared_by_calls(tree.root_node(), i);
    }
    let said = each(trees.len(), |nr| {
        let tree = &trees[nr];
        let mut errs = String::new();
        let (file, src) = (sources.files[nr].name.clone(), &sources.files[nr].text);
        let p = format!("n{:016x}_", fnv(&[file.as_bytes()]));
        let mut s = Scan { out: String::new(), file: &file, prefix: p.clone(), nr, tree: &sources, parser: parser(), made: None, arm: None, select: false, columns: columns.then(Columns::default) };
        let root = format!("{p}root");
        s.fact("file", &[&q(&root), &q(&file)]);
        if let Some((toml, on)) = &built[nr] {
            s.fact("has_manifest", &[&q(&root)]);
            for f in on {
                s.fact("feature_on", &[&q(&root), &q(f)]);
            }
            for c in &sets[toml] {
                s.fact("may_cfg", &[&q(&root), &q(c)]);
            }
            if let Some((year, _)) = editions.get(toml) {
                s.fact("edition", &[&q(&file), &year.to_string()]);
            }
        }
        s.node(tree.root_node(), src, 0, &root);
        if tree.root_node().has_error() {
            let mut st = vec![tree.root_node()];
            while let Some(x) = st.pop() {
                if x.is_error() || x.is_missing() {
                    let _ = writeln!(errs, "rs_tree: {file}:{}: the grammar could not read this; the tree holds an ERROR node here", x.start_position().row + 1);
                    if x.parent().is_some() { continue; }
                }
                let mut w = x.walk();
                st.extend(x.children(&mut w).filter(|c| c.has_error()));
            }
        }
        let mut out = std::mem::take(&mut s.out);
        if let Some(c) = &s.columns {
            c.write(&mut out);
        }
        (if same { twins::of(&out, &TWINS) } else { out }, errs)
    });
    for (out, errs) in said {
        all.push_str(&out);
        eprint!("{errs}");
    }
    let mut crates = Columns::default();
    let words: HashSet<&str> = sources.files.iter().filter(|f| f.package == 0).flat_map(|f| far::words(&f.text)).collect();
    let direct = sources.packages[0].deps.iter().map(|d| &sources.packages[*d]).filter(|p| words.contains(&*p.name));
    for row in direct.flat_map(|p| far::read(p, &words)) {
        let (rel, args) = match row {
            far::Row::Gives(o, n, within, what) => ("far_fn", vec![q(&o), q(&n), q(&within), q(&what)]),
            far::Row::Hands(o, n, i, j, what) => ("far_hands", vec![q(&o), q(&n), i.to_string(), j.to_string(), q(&what)]),
            far::Row::Trait(o) => ("far_trait", vec![q(&o)]),
            far::Row::Alias(o, j) => ("far_alias", vec![q(&o), j.to_string()]),
            far::Row::Part(o, n, part, what) => ("far_part", vec![q(&o), q(&n), q(&part), q(&what)]),
            far::Row::HandsPart(o, n, i, j, part) => ("far_hands_part", vec![q(&o), q(&n), i.to_string(), j.to_string(), q(&part)]),
        };
        if columns {
            crates.fact(rel, &args.iter().map(|a| &**a).collect::<Vec<_>>());
        } else {
            writeln!(all, "{rel}[ast_rs]({}).", args.join(", ")).unwrap();
        }
    }
    for (name, root) in manifests.iter().filter_map(|m| packages::library(m)) {
        let Some(f) = root.strip_prefix(&abs).ok().and_then(|f| f.to_str()).filter(|f| files.iter().any(|g| g == f)) else { continue };
        let file = format!("{prefix}{f}");
        if columns {
            crates.fact("extern_crate", &[&q(&name), &q(&file)]);
        } else {
            writeln!(all, "extern_crate({}, {}).", q(&name), q(&file)).unwrap();
        }
    }
    for (key, value) in env!("SCANNER_TARGET").split(';').filter_map(|c| c.split_once('=')) {
        if columns {
            crates.fact("built_for", &[&q(key), &q(value)]);
        } else {
            writeln!(all, "built_for[ast_rs]({}, {}).", q(key), q(value)).unwrap();
        }
    }
    if !crates.blocks.is_empty() {
        crates.write(&mut all);
    }
    let (mut reads, crates) = roots(dir, &prefix, &files);
    let workspaces: std::collections::BTreeSet<_> = editions.values().filter_map(|(_, w)| w.as_ref()).collect();
    for w in workspaces {
        writeln!(reads, "-- reads: {}", w.display()).unwrap();
    }
    for (f, why) in &refused {
        writeln!(reads, "-- reads: {}\n-- refused: {prefix}{f}: {why}", abs.join(f).display()).unwrap();
        eprintln!("{prefix}{f}: refused, it cannot be read: {why}");
    }
    let all = reads + &all + &crates;
    match out {
        Some(o) => std::fs::write(o, all).unwrap(),
        None => print!("{all}"),
    }
    if !refused.is_empty() {
        std::process::exit(2);
    }
}
