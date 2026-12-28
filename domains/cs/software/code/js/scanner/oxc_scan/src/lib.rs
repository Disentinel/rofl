// oxc_scan — JS/TS source through oxc, its tree as facts in the [ast_oxc] perspective, without judgement. The same scan
// is built for wasm (wasm.rs), which a notebook's host and a page call one file at a time.
//
//   oxc_scan DIR [FILE...] [--out OUT] [--no-start]  every JS/TS file under DIR (or the FILEs alone, paths from DIR), facts on stdout, the same bytes
//                                      for the same tree; a file oxc refuses is named on stderr and the exit code is 2
//
// The tree is oxc_ast's own (the Rust structs, not oxc's ESTree output), read through the Debug that oxc derives on
// every node, so nothing is chosen by hand: a struct with a span is a node, its struct name the kind, its field names
// the fields; an enum wrapper names the variant when it is not the struct's own name.
//
//   node[ast_oxc](Id, Kind, File)                one per oxc node
//   line[ast_oxc](Id, Line)                      the line it starts on
//   end[ast_oxc](Id, Line)                       the line it ends on, for a node that declares (ENDS: a function, a method, a class,
//                                                an interface, a type, an enum), so an answer can say its text whole
//   start[ast_oxc](Id, Offset)                   where it starts, in UTF-16 code units as a JS parser counts (left out by --no-start:
//                                                every edit above a node moves it, and only the parity check reads it)
//   child[ast_oxc](Parent, Field, Index, Child)  the tree; Index over the raw Vec, a None keeps its place
//   attr[ast_oxc](Id, Key, Value)                every scalar (--no-start: only the READ ones); a struct without span flattened as key_member
//                                                and Field_len, the length of a list with a hole, which its children do not say
//   file[ast_oxc](RootId, File)                  one per parsed file
//   parse_error[ast_oxc](File, Message)          instead of all of the above when oxc reports an error
//
// Ids: the file's prefix and a hash of the parent's id and the child's step (its
// name when it has one, its shallow shape in a list, its field when single), so a node keeps its id when code is
// added above it; the program itself is `<prefix>root`. Semantic slots (node_id, scope_id, symbol_id, reference_id) and the source text are left out.
use oxc_allocator::Allocator;
use oxc_span::SourceType;
use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::sync::atomic::Ordering;

#[cfg(target_arch = "wasm32")]
mod wasm;

pub const P: &str = "ast_oxc";
/// the attributes the model reads (domains/cs/software/code/js/oxc-roles.rofl, oxc-to-code.rofl, the rules and the notebooks); `--no-start` writes no other
const READ: [&str; 24] = ["accessibility", "async", "await", "computed", "declare", "delegate", "elements_len", "export_kind", "generator", "import_kind", "kind", "method", "name", "operator", "optional", "prefix", "readonly", "regex_flags", "regex_pattern_text", "static", "tail", "type", "value", "value_cooked"];
static NO_START: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The kinds whose last line is written (`end`): what an answer names as a definition.
const ENDS: [&str; 9] = ["Function", "ArrowFunctionExpression", "MethodDefinition", "Class", "TSInterfaceDeclaration", "TSInterfaceBody", "TSTypeAliasDeclaration", "TSTypeLiteral", "TSEnumDeclaration"];
/// The scan for the model: no `start`, and only the attributes in READ.
pub fn set_no_start() {
    NO_START.store(true, std::sync::atomic::Ordering::Relaxed);
}

// --- the Debug text of an oxc tree, read back into a generic tree ---------------------------------------------------

enum V {
    Node(Box<Node>),
    List(Vec<V>),
    Rec(Vec<(String, V)>),
    Str(String),
    Num(String),
    Bool(bool),
    Atom(String),
    Raw(String),
    None,
}

struct Node {
    kind: String,
    variant: Option<String>,
    start: u32,
    end: u32,
    fields: Vec<(String, V)>,
    shallow: u64,
}

struct Rd<'a> {
    b: &'a [u8],
    i: usize,
}

type R<T> = Result<T, String>;

impl<'a> Rd<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i] == b' ' {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> u8 {
        self.ws();
        *self.b.get(self.i).unwrap_or(&0)
    }
    fn eat(&mut self, c: u8) -> R<()> {
        if self.peek() == c {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected '{}' at {}", c as char, self.i))
        }
    }
    fn ident(&mut self) -> String {
        self.ws();
        let s = self.i;
        while self.i < self.b.len() && (self.b[self.i].is_ascii_alphanumeric() || self.b[self.i] == b'_' || self.b[self.i] == b'#') {
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.b[s..self.i]).unwrap();
        t.strip_prefix("r#").unwrap_or(t).to_string()
    }
    fn string(&mut self, quote: u8) -> R<String> {
        self.i += 1;
        let mut out = Vec::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?;
            self.i += 1;
            if c == quote {
                break;
            }
            if c != b'\\' {
                out.push(c);
                continue;
            }
            let e = self.b[self.i];
            self.i += 1;
            match e {
                b'n' => out.push(b'\n'),
                b'r' => out.push(b'\r'),
                b't' => out.push(b'\t'),
                b'0' => out.push(0),
                b'u' => {
                    let close = self.i + self.b[self.i..].iter().position(|&x| x == b'}').ok_or("bad \\u")?;
                    let hex = std::str::from_utf8(&self.b[self.i + 1..close]).unwrap();
                    let ch = char::from_u32(u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?).unwrap_or('\u{FFFD}');
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    self.i = close + 1;
                }
                x => out.push(x),
            }
        }
        Ok(String::from_utf8(out).map_err(|e| e.to_string())?)
    }
    fn value(&mut self) -> R<V> {
        let c = self.peek();
        if c == b'"' || c == b'\'' {
            return Ok(V::Str(self.string(c)?));
        }
        if c == b'[' {
            self.i += 1;
            let mut xs = Vec::new();
            while self.peek() != b']' {
                xs.push(self.value()?);
                if self.peek() == b',' {
                    self.i += 1;
                }
            }
            self.i += 1;
            return Ok(V::List(xs));
        }
        if c == b'-' || c.is_ascii_digit() {
            let s = self.i;
            while self.i < self.b.len() && !matches!(self.b[self.i], b',' | b')' | b']' | b'}' | b' ') {
                self.i += 1;
            }
            return Ok(V::Num(std::str::from_utf8(&self.b[s..self.i]).unwrap().to_string()));
        }
        let name = self.ident();
        if name.is_empty() {
            return Err(format!("unexpected '{}' at {}", c as char, self.i));
        }
        match self.peek() {
            b'{' => self.record(name),
            b'(' => self.tuple(name),
            _ => Ok(match name.as_str() {
                "true" => V::Bool(true),
                "false" => V::Bool(false),
                "None" => V::None,
                "inf" | "NaN" => V::Num(name),
                _ => V::Atom(name),
            }),
        }
    }
    fn record(&mut self, name: String) -> R<V> {
        self.eat(b'{')?;
        let mut fields = Vec::new();
        while self.peek() != b'}' {
            let f = self.ident();
            self.eat(b':')?;
            fields.push((f, self.value()?));
            if self.peek() == b',' {
                self.i += 1;
            }
        }
        self.i += 1;
        if name == "Cell" {
            return Ok(V::None);
        }
        if name == "Span" {
            return Ok(V::Rec(fields));
        }
        let span = fields.iter().position(|(f, _)| f == "span");
        let Some(at) = span else { return Ok(V::Rec(fields)) };
        let (_, sv) = fields.remove(at);
        let at = |key: &str| match &sv {
            V::Rec(s) => s.iter().find_map(|(f, v)| match (f.as_str(), v) {
                (k, V::Num(n)) if k == key => n.parse().ok(),
                _ => None,
            }),
            _ => None,
        };
        let (start, end) = (at("start").unwrap_or(0), at("end").unwrap_or(0));
        fields.retain(|(f, _)| f != "source_text");
        Ok(V::Node(Box::new(Node { kind: name, variant: None, start, end, fields, shallow: 0 })))
    }
    fn tuple(&mut self, name: String) -> R<V> {
        let open = self.i;
        self.eat(b'(')?;
        let inner = self.value().and_then(|v| if self.peek() == b')' { Ok(v) } else { Err("more".into()) });
        let v = match inner {
            Ok(v) => {
                self.i += 1;
                v
            }
            Err(_) => {
                // not one value (bitflags `G | I`): the text between the parentheses, as written
                let mut depth = 0;
                let mut j = open;
                loop {
                    match self.b[j] {
                        b'(' => depth += 1,
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                self.i = j + 1;
                return Ok(V::Raw(std::str::from_utf8(&self.b[open + 1..j]).unwrap().trim().to_string()));
            }
        };
        Ok(match v {
            V::Node(mut n) if !matches!(name.as_str(), "Some" | "Vec" | "Box") => {
                if n.kind != name {
                    n.variant = Some(name);
                }
                V::Node(n)
            }
            v => v,
        })
    }
}

// --- ids --------------------------------------------------------------------------------------------------------------

fn mix(h: u64, x: u64) -> u64 {
    let h = (h ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^ (h >> 29)
}

fn word(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

fn b32(mut x: u64) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuv";
    let mut s = String::new();
    loop {
        s.push(D[(x & 31) as usize] as char);
        x >>= 5;
        if x == 0 {
            return s;
        }
    }
}

// The kinds a shallow hash stops at: an edit inside a body leaves the ids of the statements around it alone.
const BODY: &[&str] = &["FunctionBody", "BlockStatement", "StaticBlock", "ClassBody", "TSModuleBlock", "Function", "ArrowFunctionExpression", "Class"];
// Kinds whose name a shallow hash leaves out: a statement keeps its id when a name it mentions is renamed.
const IDENT: &[&str] = &["IdentifierReference", "BindingIdentifier", "IdentifierName", "LabelIdentifier", "JSXIdentifier"];

fn scalar_hash(v: &V) -> Option<u64> {
    match v {
        V::Str(s) | V::Num(s) | V::Atom(s) | V::Raw(s) => Some(word(s)),
        V::Bool(b) => Some(*b as u64 + 1),
        _ => None,
    }
}

fn shallow(v: &mut V) -> u64 {
    match v {
        V::Node(n) => {
            let ident = IDENT.contains(&n.kind.as_str());
            let mut h = word(&n.kind);
            for (f, v) in n.fields.iter_mut() {
                if ident && f == "name" {
                    continue;
                }
                h = mix(mix(h, word(f)), shallow(v));
            }
            n.shallow = h;
            if BODY.contains(&n.kind.as_str()) {
                word(&n.kind)
            } else {
                h
            }
        }
        V::List(xs) => xs.iter_mut().fold(1, |h, x| mix(h, shallow(x))),
        V::Rec(fs) => fs.iter_mut().fold(2, |h, (f, x)| mix(mix(h, word(f)), shallow(x))),
        V::None => 0,
        v => scalar_hash(v).unwrap(),
    }
}

fn name_field(n: &Node) -> Option<&str> {
    n.fields.iter().find_map(|(f, v)| match (f.as_str(), v) {
        ("name", V::Str(s)) => Some(s.as_str()),
        _ => None,
    })
}

fn field<'n>(n: &'n Node, name: &str) -> Option<&'n V> {
    n.fields.iter().find(|(f, _)| f == name).map(|(_, v)| v)
}

/// The name a node is known by in its parent, if it has one.
fn name_of(n: &Node) -> Option<String> {
    if n.kind == "VariableDeclaration" {
        let Some(V::List(ds)) = field(n, "declarations") else { return None };
        let ns: Option<Vec<&str>> = ds
            .iter()
            .map(|d| match d {
                V::Node(d) => match field(d, "id") {
                    Some(V::Node(i)) if i.kind == "BindingIdentifier" => name_field(i),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        return ns.filter(|v| !v.is_empty()).map(|v| v.join(","));
    }
    if matches!(field(n, "computed"), Some(V::Bool(true))) {
        return None;
    }
    for f in ["id", "key"] {
        if let Some(V::Node(i)) = field(n, f) {
            if let Some(s) = name_field(i) {
                return Some(s.to_string());
            }
        }
    }
    None
}

// --- facts ------------------------------------------------------------------------------------------------------------

/// A ROFL string: only `\\` and `\"` escape; a newline stays raw (q).
pub fn q(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// CamelCase to the lower_snake atoms use, as js_ast.ts's atomise.
fn atomise(k: &str) -> String {
    let b = k.as_bytes();
    let mut o = String::with_capacity(k.len() + 4);
    for (i, &c) in b.iter().enumerate() {
        if c.is_ascii_uppercase() && i > 0 && (b[i - 1].is_ascii_lowercase() || b[i - 1].is_ascii_digit()) {
            o.push('_');
        }
        o.push(c.to_ascii_lowercase() as char);
    }
    o
}

/// A number bare when the grammar can spell it (a safe integer), else its text as a string.
fn num(s: &str) -> String {
    match s.parse::<f64>() {
        Ok(x) if x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0 => format!("{}", x as i64),
        _ => q(s),
    }
}

fn scalar(v: &V) -> Option<String> {
    match v {
        V::Str(s) | V::Raw(s) => Some(q(s)),
        V::Num(s) => Some(num(s)),
        V::Bool(b) => Some(b.to_string()),
        V::Atom(a) => Some(q(a)),
        _ => None,
    }
}

struct Scan<'a> {
    out: String,
    file: String,
    prefix: &'a str,
    lines: &'a [u32],
    utf16: &'a [u32],
    salt: u64,
    ids: Vec<u64>,
}

impl Scan<'_> {
    fn line(&self, at: u32) -> usize {
        self.lines.partition_point(|&s| s <= at)
    }

    fn node(&mut self, n: &Node, me: &str, hash: u64) {
        self.ids.push(hash);
        let kind = atomise(&n.kind);
        writeln!(self.out, "node[{P}]({me}, {kind}, {}).", self.file).unwrap();
        writeln!(self.out, "line[{P}]({me}, {}).", self.line(n.start)).unwrap();
        if ENDS.contains(&n.kind.as_str()) {
            writeln!(self.out, "end[{P}]({me}, {}).", self.line(n.end.saturating_sub(1).max(n.start))).unwrap();
        }
        let at = if self.utf16.is_empty() { n.start } else { self.utf16[n.start as usize] };
        if !NO_START.load(Ordering::Relaxed) {
            writeln!(self.out, "start[{P}]({me}, {at}).").unwrap();
        }
        if let (Some(v), false) = (&n.variant, NO_START.load(Ordering::Relaxed)) {
            writeln!(self.out, "attr[{P}]({me}, variant, {}).", q(v)).unwrap();
        }
        let mut equal: BTreeMap<u64, u64> = BTreeMap::new();
        for (f, v) in &n.fields {
            self.field(me, hash, f, v, &mut equal);
        }
    }

    fn field(&mut self, me: &str, hash: u64, f: &str, v: &V, equal: &mut BTreeMap<u64, u64>) {
        match v {
            V::Node(c) => self.child(me, hash, f, 0, c, false, equal),
            V::List(xs) => {
                for (i, x) in xs.iter().enumerate() {
                    if let V::Node(c) = x {
                        self.child(me, hash, f, i, c, true, equal);
                    }
                }
                let len = format!("{f}_len");
                if xs.iter().any(|x| matches!(x, V::None)) && (!NO_START.load(Ordering::Relaxed) || READ.contains(&len.as_str())) {
                    writeln!(self.out, "attr[{P}]({me}, {len}, {}).", xs.len()).unwrap();
                }
            }
            V::Rec(fs) => {
                for (k, x) in fs {
                    self.field(me, hash, &format!("{f}_{k}"), x, equal);
                }
            }
            V::None => {}
            _ if NO_START.load(Ordering::Relaxed) && !READ.contains(&f) => {}
            v => writeln!(self.out, "attr[{P}]({me}, {f}, {}).", scalar(v).unwrap()).unwrap(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn child(&mut self, me: &str, hash: u64, f: &str, i: usize, c: &Node, listed: bool, equal: &mut BTreeMap<u64, u64>) {
        let nm = name_of(c);
        let fw = word(f);
        let mode = if nm.is_some() { 1 } else if listed { 2 } else { 0 };
        let (mut disc, mut k) = (0, 0);
        if mode != 0 {
            disc = nm.as_deref().map(word).unwrap_or(c.shallow);
            let key = mix(mix(mix(0, fw), mode), disc);
            let e = equal.entry(key).or_insert(0);
            *e += 1;
            k = *e;
        }
        let h = mix(mix(mix(mix(mix(mix(self.salt, hash), fw), mode), disc), k), 3);
        let id = format!("{}{}", self.prefix, b32(h));
        self.node(c, &id, h);
        writeln!(self.out, "child[{P}]({me}, {f}, {i}, {id}).").unwrap();
    }
}

fn prefix(file: &str) -> String {
    use sha2::Digest;
    let d = sha2::Sha256::digest(file.as_bytes());
    let hex: String = d.iter().map(|b| format!("{b:02x}")).collect();
    format!("n{}_", &hex[..16])
}

fn source_type(file: &str) -> SourceType {
    let ts = [".ts", ".tsx", ".mts", ".cts"].iter().any(|e| file.ends_with(e));
    // a .js file may hold JSX (React writes it so); JavaScript reads the same with it on
    let jsx = file.ends_with(".tsx") || !ts;
    let st = if ts { SourceType::ts() } else { SourceType::mjs() };
    st.with_jsx(jsx)
}

/// One file's facts, or its refusal (Err).
pub fn scan(src: &str, file: &str) -> Result<String, String> {
    let a = Allocator::default();
    let r = oxc_parser::Parser::new(&a, src, source_type(file)).parse();
    let qf = q(file);
    if let Some(e) = r.diagnostics.errors().next() {
        let msg: String = e.to_string().chars().take(120).collect();
        return Err(format!("parse_error[{P}]({qf}, {}).\n", q(&msg)));
    }
    let text = format!("{:?}", r.program);
    drop(r);
    let mut root = Rd { b: text.as_bytes(), i: 0 }.value().map_err(|e| format!("parse_error[{P}]({qf}, {}).\n", q(&format!("oxc_scan: {e}"))))?;
    drop(text);
    shallow(&mut root);
    let V::Node(root) = root else { return Err(format!("parse_error[{P}]({qf}, \"oxc_scan: no program\").\n")) };
    let mut lines = vec![0u32];
    lines.extend(src.bytes().enumerate().filter(|&(_, b)| b == b'\n').map(|(i, _)| i as u32 + 1));
    // byte offset -> UTF-16 offset, only where the file is not ASCII
    let mut utf16 = Vec::new();
    if !src.is_ascii() {
        utf16 = vec![0u32; src.len() + 1];
        let mut u = 0u32;
        for (i, c) in src.char_indices() {
            for j in 0..c.len_utf8() {
                utf16[i + j] = u;
            }
            u += c.len_utf16() as u32;
        }
        utf16[src.len()] = u;
    }
    let pre = prefix(file);
    let mut s = Scan { out: String::new(), file: qf, prefix: &pre, lines: &lines, utf16: &utf16, salt: 0, ids: Vec::new() };
    loop {
        // the program is `<prefix>root` whatever the salt, a name a second parser can give its program too
        let rh = mix(s.salt, 7);
        let id = format!("{pre}root");
        s.node(&root, &id, rh);
        let mut seen = HashSet::with_capacity(s.ids.len());
        if s.ids.iter().all(|h| seen.insert(*h)) {
            writeln!(s.out, "file[{P}]({id}, {}).", s.file).unwrap();
            return Ok(s.out);
        }
        // a collision in this file: scanned again under the next salt, every id moves with it
        s.out.clear();
        s.ids.clear();
        s.salt += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::scan;

    fn ids(facts: &str) -> std::collections::BTreeSet<String> {
        facts.lines().filter_map(|l| l.strip_prefix("node[ast_oxc](")).map(|l| l.split(',').next().unwrap().to_string()).collect()
    }

    const SRC: &str = "function f(a) { return g(a, 1); }\nclass C { m() { return this.x; } }\nconst [p, , q] = f(2);\n";

    #[test]
    fn same_source_same_bytes() {
        assert_eq!(scan(SRC, "a.js").unwrap(), scan(SRC, "a.js").unwrap());
    }

    #[test]
    fn code_added_above_keeps_every_id() {
        let before = ids(&scan(SRC, "a.js").unwrap());
        let after = ids(&scan(&format!("let z = 0;\n{SRC}"), "a.js").unwrap());
        assert_eq!(before.difference(&after).count(), 0);
    }

    #[test]
    fn a_hole_keeps_its_index() {
        let f = scan(SRC, "a.js").unwrap();
        assert!(f.lines().any(|l| l.starts_with("child[ast_oxc](") && l.contains(", elements, 2, ")));
        assert!(!f.lines().any(|l| l.contains(", elements, 1, ")));
    }

    #[test]
    fn a_list_with_a_hole_says_its_length() {
        let f = scan("const [a, , ...r] = x; const [b, ...s] = y;", "a.js").unwrap();
        assert_eq!(f.lines().filter(|l| l.contains(", elements_len, ")).count(), 1);
        assert!(f.lines().any(|l| l.ends_with(", elements_len, 2).")));
    }

    #[test]
    fn a_refusal_is_a_fact_and_nothing_else() {
        let e = scan("let = = ;", "bad.js").unwrap_err();
        assert!(e.starts_with("parse_error[ast_oxc](\"bad.js\", ") && e.lines().count() == 1);
    }
}

// --- the column form (the engine's rofl_parse::columns) ---------------------------------------------------------------

/// One file's facts, as `scan` writes them, in the column form: a table of its terms, then a block a relation.
pub fn to_columns(text: &str) -> Result<String, String> {
    use std::collections::HashMap;
    #[derive(Hash, PartialEq, Eq, Clone)]
    enum T { A(String), S(String), I(i64) }
    let (mut terms, mut index): (Vec<T>, HashMap<T, usize>) = (Vec::new(), HashMap::new());
    let mut blocks: Vec<((String, String), Vec<Vec<usize>>)> = Vec::new();
    let mut at_block: HashMap<(String, String, usize), usize> = HashMap::new();
    let b = text.as_bytes();
    let mut i = 0;
    let skip_ws = |i: &mut usize| while *i < b.len() && (b[*i] as char).is_ascii_whitespace() { *i += 1 };
    loop {
        skip_ws(&mut i);
        if i >= b.len() { break; }
        if b[i..].starts_with(b"--") { while i < b.len() && b[i] != b'\n' { i += 1 } continue; }
        let s = i;
        while i < b.len() && b[i] != b'[' && b[i] != b'(' { i += 1 }
        let rel = text[s..i].to_string();
        let book = if b.get(i) == Some(&b'[') {
            let s = i + 1;
            while i < b.len() && b[i] != b']' { i += 1 }
            i += 1;
            text[s..i - 1].to_string()
        } else { "-".to_string() };
        if b.get(i) != Some(&b'(') { return Err(format!("to_columns: no ( after {rel}")); }
        i += 1;
        let mut row = Vec::new();
        loop {
            skip_ws(&mut i);
            let t = if b.get(i) == Some(&b'"') {
                i += 1;
                let mut o = String::new();
                let mut s = i;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' { o.push_str(&text[s..i]); o.push(b[i + 1] as char); i += 2; s = i; } else { i += 1 }
                }
                o.push_str(&text[s..i]);
                i += 1;
                T::S(o)
            } else {
                let s = i;
                while i < b.len() && b[i] != b',' && b[i] != b')' { i += 1 }
                let w = text[s..i].trim();
                match w.parse::<i64>() { Ok(n) => T::I(n), Err(_) => T::A(w.to_string()) }
            };
            let k = *index.entry(t.clone()).or_insert_with(|| { terms.push(t); terms.len() - 1 });
            row.push(k);
            skip_ws(&mut i);
            match b.get(i) { Some(b',') => i += 1, Some(b')') => { i += 1; break } _ => return Err(format!("to_columns: a fact of {rel} does not close")) }
        }
        if b.get(i) != Some(&b'.') { return Err(format!("to_columns: no . after a fact of {rel}")); }
        i += 1;
        let key = (rel.clone(), book.clone(), row.len());
        let at = *at_block.entry(key).or_insert_with(|| { blocks.push(((rel, book), vec![Vec::new(); row.len()])); blocks.len() - 1 });
        for (c, k) in blocks[at].1.iter_mut().zip(row) { c.push(k) }
    }
    let mut o = format!("T {}\n", terms.len());
    for t in &terms {
        match t {
            T::A(a) => { o.push_str("a "); o.push_str(a); }
            T::S(s) => { o.push_str("s "); o.push_str(&s.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r")); }
            T::I(n) => { o.push_str("i "); o.push_str(&n.to_string()); }
        }
        o.push('\n');
    }
    for ((rel, book), cols) in &blocks {
        o.push_str(&format!("R {rel} {book} {} {}\n", cols.len(), cols.first().map_or(0, Vec::len)));
        for c in cols {
            let line: Vec<String> = c.iter().map(|&k| radix36(k)).collect();
            o.push_str(&line.join(" "));
            o.push('\n');
        }
    }
    Ok(o)
}

fn radix36(mut n: usize) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 { return "0".into(); }
    let mut s = Vec::new();
    while n > 0 { s.push(D[n % 36]); n /= 36; }
    s.reverse();
    String::from_utf8(s).unwrap()
}
