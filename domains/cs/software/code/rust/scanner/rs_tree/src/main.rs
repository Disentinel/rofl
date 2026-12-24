// rs_tree — Rust source through tree-sitter, its tree as facts in the [ast_rs] perspective, without judgement.
//
//   rs_tree DIR [--out OUT]   every .rs file under DIR, paths said from DIR's parent as PREFIX gives them (see below),
//                             facts on stdout, the same bytes for the same tree
//   rs_tree DIR PREFIX        the files are named PREFIX + their path under DIR (`rust/rofl/` for the engine)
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
//                                                `upper` on an identifier that starts with a capital
//   file[ast_rs](RootId, File)                   one per parsed file
//   expanded[ast_rs](Id)                         a call of a macro_rules! of the tree: its `arg` children are what it
//                                                writes, items, or one expression (a block where it writes more)
//   written[ast_rs](Id, File, From, To)          a node a macro wrote: the lines of its tokens in the macro's body; its
//                                                `line` is the call's, or its own where the call wrote its first token
//
// A `_` the grammar keeps unnamed is a node of kind `wildcard`, so the places after it keep their index.
//
// The arguments of a macro and of an attribute are tokens to the grammar. Where they read as expressions (`format!`,
// `vec!`, `cfg(test)`), or as items, or piece by piece between their top separators (`json!`), they are given as
// `arg` children, parsed as such; the second argument of `matches!` is its `pattern`. Where nothing of them reads,
// the grammar's token tree stands.
//
// Ids: the file's prefix as the engine reads a volume's (`n`, 16 hex digits, `_`) and a hash of the parent's id and the child's step (its field and its name when it has one,
// its kind and place among its like otherwise), so a node keeps its id when code is added above it.
mod expand;

use expand::{At, Macro};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;
use std::rc::Rc;
use tree_sitter::{Node, Parser};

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

/// a string literal's text as it evaluates, for the escapes a name or a flag can hold
fn cooked(raw: &str) -> String {
    let mut o = String::new();
    let mut it = raw.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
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
const WORDS: [&str; 12] = ["mut", "ref", "move", "async", "unsafe", "const", "dyn", "pub", "static", "await", "default", "extern"];

struct Scan<'a> {
    out: String,
    file: &'a str,
    prefix: String,
    /// the file, among those of the tree
    nr: usize,
    tree: &'a Sources,
    parser: Parser,
    /// inside what a macro wrote: the text it wrote stands for these places
    made: Option<Rc<Made>>,
}

/// every file of the tree, its macros by name
struct Sources {
    files: Vec<Source>,
    macros: HashMap<String, Vec<Macro>>,
    /// those with `#[macro_export]`
    exported: HashSet<String>,
    /// where the declarations of a file stand, in order
    declared: HashMap<usize, Vec<(usize, usize)>>,
}

struct Source {
    name: String,
    text: String,
    /// where each line starts, to say the line of a byte
    starts: Vec<usize>,
}

impl Source {
    fn line_of(&self, byte: usize) -> usize {
        self.starts.partition_point(|&s| s <= byte)
    }
}

struct Made {
    from: Vec<(usize, At)>,
    /// the line of the call in the file
    line: usize,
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
        if !matches!(head, "crate" | "self" | "super") && (matches!(head, "std" | "core" | "alloc") || !self.exported.contains(word.trim())) {
            return None;
        }
        let all = self.macros.get(word.trim())?;
        let open = || all.iter().filter(|m| !m.gated || all.iter().all(|m| m.gated));
        open().rfind(|m| m.file == f && m.span.0 < byte).or_else(|| open().next())
    }

    /// what `m!(ts)` in file `f` comes to, the calls of the tree's macros in it written out too
    fn whole(&self, m: &Macro, ts: &[expand::T], f: usize, name: &str) -> Option<Vec<expand::T>> {
        let mut fuel = 20_000;
        let out = expand::deep(expand::expand(m, ts)?, &|name| self.macro_named(name, f, usize::MAX), &mut fuel, 0)?;
        // `$crate` is the crate the macro is of: this one, or the one its call names
        let home = name.split("::").next().filter(|h| name.contains("::") && !matches!(h.trim(), "self" | "super")).unwrap_or("crate").trim();
        Some(expand::homed(out, home))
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
            let Some(m) = self.macro_named(&text[name.byte_range()], f, n.start_byte()).filter(|m| m.declares()) else { continue };
            let Some(ts) = expand::lex(&text[tt.start_byte() + 1..tt.end_byte() - 1], f, tt.start_byte() + 1) else { continue };
            let Some(out) = expand::expand(m, &ts) else { continue };
            for (name, rules) in expand::declared(&out) {
                if let Some(mut m) = expand::macro_of(&rules, f, (n.start_byte(), n.end_byte()), false) {
                    m.made = true;
                    self.macros.entry(name.to_string()).or_default().push(m);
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
                "macro_definition" => {
                    let name = c.child_by_field_name("name").map(|x| self.files[f].text[x.byte_range()].to_string());
                    let rules = expand::lex(text, f, c.start_byte()).and_then(|ts| ts.into_iter().find_map(|t| if let expand::T::Group(_, g, ..) = t { Some(g) } else { None }));
                    if let (Some(name), Some(m)) = (name, rules.and_then(|g| expand::macro_of(&g, f, (c.start_byte(), c.end_byte()), gated))) {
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

    /// What the macro of the tree called here wrote, given as its `arg` children: items where items stand, else one
    /// expression, a block where it is more than one.
    fn expanded(&mut self, n: Node, src: &str, base: isize, id: &str) -> bool {
        let Some(name) = n.child_by_field_name("macro").map(|m| &src[m.byte_range()]) else { return false };
        let mut c = n.walk();
        let Some(tt) = n.children(&mut c).find(|x| x.kind() == "token_tree") else { return false };
        let at = (n.start_byte() as isize + base) as usize;
        let byte = self.made.as_ref().map_or(at, |_| usize::MAX);
        let Some(m) = self.tree.macro_named(name, self.nr, byte) else { return false };
        let (a, z) = (tt.start_byte() + 1, tt.end_byte() - 1);
        let Some(mut ts) = expand::lex(&src[a..z], self.nr, (a as isize + base) as usize) else { return false };
        if let Some(m) = &self.made {
            ts = expand::moved(ts, &|x| m.at(x.1));
        }
        let Some(out) = self.tree.whole(m, &ts, self.nr, name) else { return false };
        let line = self.line_of(at);
        let items = n.parent().is_none_or(|p| matches!(p.kind(), "source_file" | "declaration_list") || p.kind() == "expression_statement" && p.parent().is_some_and(|g| g.kind() == "source_file"));
        let ty = n.parent().is_some_and(|p| {
            matches!(p.kind(), "tuple_type" | "type_arguments" | "reference_type" | "pointer_type" | "array_type" | "generic_type" | "field_declaration" | "ordered_field_declaration_list" | "type_item" | "parameter" | "impl_item" | "type_binding")
                || ["type", "return_type", "trait"].iter().any(|f| p.child_by_field_name(f) == Some(n))
        });
        const HEAD: [&str; 2] = ["fn f(){g(", "fn f(){g({"];
        let ways = if items { vec![("", "")] } else if ty { vec![("type A=(", ",);")] } else { vec![(HEAD[0], ")}"), (HEAD[1], "})}")] };
        // an attribute on a closure's parameter, or on a block, is not in the grammar: read once more without any
        let bare = expand::bare(&out);
        for (out, (head, tail)) in ways.iter().map(|w| (&out, w)).chain(ways.iter().map(|w| (&bare, w))) {
            let (mut t, mut from) = (head.to_string(), vec![(0, At(m.file, m.span.0))]);
            expand::text(out, &mut t, &mut from);
            t.push_str(tail);
            if t.len() > 1 << 20 {
                return false;
            }
            let Some(tree) = self.parse(&t) else { continue };
            let list = if items { Some(tree.root_node()) } else { find(tree.root_node(), if ty { "tuple_type" } else { "arguments" }) };
            let Some(list) = list.filter(|l| items || l.named_child_count() == 1) else { continue };
            let before = self.made.replace(Rc::new(Made { from, line }));
            self.fact("expanded", &[&q(id)]);
            self.give(list, &t, 0, id, &mut 0);
            self.made = before;
            return true;
        }
        false
    }

    fn fact(&mut self, rel: &str, args: &[&str]) {
        writeln!(self.out, "{rel}[ast_rs]({}).", args.join(", ")).unwrap();
    }

    /// `base` is where `src` starts in the file: 0 for the file itself, the place of a macro's arguments for them
    fn node(&mut self, n: Node, src: &str, base: isize, id: &str) {
        // a part the grammar could not read is the atom `error`: `ERROR` would read as a variable and refuse the file
        let kind = if n.is_error() { "error" } else { n.kind() };
        let (a, b) = ((n.start_byte() as isize + base) as usize, (n.end_byte() as isize + base) as usize);
        let (l1, l2) = (self.line_of(a), self.line_of(b.saturating_sub(1).max(a)));
        self.fact("node", &[&q(id), kind, &q(self.file)]);
        self.fact("line", &[&q(id), &l1.to_string()]);
        if l2 > l1 {
            self.fact("last", &[&q(id), &l2.to_string()]);
        }
        self.written(a, b, id);
        let text = &src[n.start_byte()..n.end_byte()];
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
            self.fact("attr", &[&q(id), "text", &q(text)]);
        }
        if (kind == "macro_invocation" || kind == "attribute") && (self.expanded(n, src, base, id) || self.macro_args(n, src, base, id)) {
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
    fn macro_args(&mut self, n: Node, src: &str, base: isize, id: &str) -> bool {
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
        let mut i = 0;
        let mut tc = tt.walk();
        if name == "vec" && tt.children(&mut tc).any(|t| t.kind() == ";" || (t.kind() != "token_tree" && &src[t.start_byte()..t.end_byte()] == ";")) {
            self.fact("attr", &[&q(id), "token", &q(";")]);
        }
        self.tokens(inner, base + tt.start_byte() as isize + 1, id, &mut i, name == "matches")
    }

    /// `inner` (at `at` in the file) as a list of expressions, else as items, else piece by piece between its top
    /// separators, a bracketed piece opened in its turn. False when nothing of it reads.
    fn tokens(&mut self, inner: &str, at: isize, id: &str, i: &mut usize, pat: bool) -> bool {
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
            let mut any = false;
            for (a, b) in groups(inner) {
                let t = &inner[a..b];
                if t.contains(';') || t.contains("fn ") {
                    if let Some(tree) = self.parse(t) {
                        self.give(tree.root_node(), t, at + a as isize, id, i);
                        any = true;
                    }
                }
            }
            if any {
                return true;
            }
        }
        let pieces = pieces(inner);
        if pieces.len() == 1 && !pat {
            let (a, b) = pieces[0];
            let t = inner[a..b].trim();
            let lead = a + (inner[a..b].len() - inner[a..b].trim_start().len());
            return t.len() >= 2 && "([{".contains(&t[..1]) && self.tokens(&t[1..t.len() - 1], at + lead as isize + 1, id, i, false);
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
            any |= self.tokens(&inner[a..b], at + a as isize, id, i, false);
        }
        any
    }

    fn parse(&mut self, text: &str) -> Option<tree_sitter::Tree> {
        self.parser.parse(text, None).filter(|t| !t.root_node().has_error())
    }

    fn give(&mut self, list: Node, src: &str, shift: isize, id: &str, i: &mut usize) {
        let mut w = list.walk();
        for a in list.children(&mut w) {
            if !a.is_named() || a.is_extra() || a.kind().ends_with("comment") {
                continue;
            }
            let cid = format!("{}{:012x}", self.prefix, fnv(&[id.as_bytes(), format!("arg#{i}").as_bytes()]) & 0xffff_ffff_ffff);
            self.fact("child", &[&q(id), "arg", &i.to_string(), &q(&cid)]);
            self.node(a, src, shift, &cid);
            *i += 1;
        }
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

/// the insides of the top `{ }` groups of `s`, strings kept whole
fn groups(s: &str) -> Vec<(usize, usize)> {
    let b = s.as_bytes();
    let (mut out, mut depth, mut from, mut i) = (Vec::new(), 0i32, 0, 0);
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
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
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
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

fn walk(dir: &Path, rel: &str, files: &mut Vec<String>) {
    let mut es: Vec<_> = std::fs::read_dir(dir.join(rel)).unwrap().filter_map(|e| e.ok()).collect();
    es.sort_by_key(|e| e.file_name());
    for e in es {
        let name = e.file_name().to_string_lossy().to_string();
        let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if name != "target" && !name.starts_with('.') {
                walk(dir, &r, files);
            }
        } else if name.ends_with(".rs") {
            files.push(r);
        }
    }
}

fn main() {
    // a macro that calls itself goes deep
    std::thread::Builder::new().stack_size(1 << 30).spawn(scan).unwrap().join().unwrap();
}

fn scan() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.iter().position(|a| a == "--out").map(|i| {
        args.remove(i);
        args.remove(i)
    });
    if args.is_empty() {
        eprintln!("usage: rs_tree DIR [PREFIX] [--out OUT]");
        std::process::exit(1);
    }
    let dir = Path::new(&args[0]);
    let prefix = args.get(1).cloned().unwrap_or_default();
    let mut files = Vec::new();
    walk(dir, "", &mut files);
    let mut all = String::new();
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let mut sources = Sources { files: Vec::new(), macros: HashMap::new(), exported: HashSet::new(), declared: HashMap::new() };
    let mut trees = Vec::new();
    for (i, f) in files.iter().enumerate() {
        let text = match std::fs::read_to_string(dir.join(f)) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("rs_tree: {f}: {e}");
                std::process::exit(2);
            }
        };
        let tree = parser.parse(&text, None).unwrap();
        let mut starts = vec![0];
        starts.extend(text.bytes().enumerate().filter(|(_, b)| *b == b'\n').map(|(i, _)| i + 1));
        sources.files.push(Source { name: format!("{prefix}{f}"), text, starts });
        sources.collect(tree.root_node(), i);
        trees.push(tree);
    }
    for (i, tree) in trees.iter().enumerate() {
        sources.declared_by_calls(tree.root_node(), i);
    }
    for (nr, tree) in trees.iter().enumerate() {
        let (file, src) = (sources.files[nr].name.clone(), &sources.files[nr].text);
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let p = format!("n{:016x}_", fnv(&[file.as_bytes()]));
        let mut s = Scan { out: String::new(), file: &file, prefix: p.clone(), nr, tree: &sources, parser, made: None };
        let root = format!("{p}root");
        s.fact("file", &[&q(&root), &q(&file)]);
        s.node(tree.root_node(), src, 0, &root);
        if tree.root_node().has_error() {
            let mut st = vec![tree.root_node()];
            while let Some(x) = st.pop() {
                if x.is_error() || x.is_missing() {
                    eprintln!("rs_tree: {file}:{}: the grammar could not read this; the tree holds an ERROR node here", x.start_position().row + 1);
                    if x.parent().is_some() { continue; }
                }
                let mut w = x.walk();
                st.extend(x.children(&mut w).filter(|c| c.has_error()));
            }
        }
        all.push_str(&s.out);
    }
    match out {
        Some(o) => std::fs::write(o, all).unwrap(),
        None => print!("{all}"),
    }
}
