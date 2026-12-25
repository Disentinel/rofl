//! The [twin] facts of one file, made of the facts of its tree (rs_tree and oxc_scan with `--twins`), for the library
//! `@twins`: what is written the same is said by a hash, which no rule could make as cheaply. Comments and attributes
//! are left out of a hash, names are in it.
//!
//!   step[twin](N, Nr, Block, I, Same, Size)   the statement N, the I-th of its block; two with one Same are written alike, of
//!                                         Size nodes; Nr is a number of its own, to order two by
//!   place[twin](N, File, Line)            where it starts
//!   within[twin](Block, N)                the innermost statement the block is part of
//!   guard[twin](N)                        N is an `if` with no `else`
//!   branch[twin](If, Same, Size)          what an `if` does when it holds; its place is said as a statement's
//!   tests[twin](If, Same)                  one of the parts of its condition, cut at `&&` and `||`
use std::collections::HashMap;
use std::fmt::Write;

pub struct Words {
    pub blocks: &'static [&'static str],
    pub lists: &'static [&'static str],
    /// An `if`: its kind, and the fields of its condition, what it does and what it does otherwise.
    pub branch: [&'static str; 4],
    pub binary: &'static [&'static str],
    pub both: &'static [&'static str],
    /// A wrapper with one child that says nothing: a parenthesis, an expression as a statement.
    pub wraps: &'static [&'static str],
    pub skip: &'static [&'static str],
}

#[derive(Default)]
struct Node<'a> { kind: &'a str, line: usize, attrs: Vec<(&'a str, &'a str)>, kids: Vec<(&'a str, usize, usize)>, same: u64, size: usize }

fn hash(parts: &[&[u8]]) -> u64 {
    parts.iter().flat_map(|p| p.iter().chain(&[0xff])).fold(0xcbf29ce484222325, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

/// The facts one by one: a text in one may run over lines.
fn sayings(facts: &str) -> impl Iterator<Item = &str> {
    let (mut quoted, mut escaped) = (false, false);
    facts.split_terminator(move |c| {
        let ends = c == '\n' && !quoted;
        if c == '"' && !escaped { quoted = !quoted; }
        escaped = c == '\\' && !escaped;
        ends
    })
}

pub fn of(facts: &str, w: &Words) -> String {
    let (mut ix, mut ns, mut file): (HashMap<&str, usize>, Vec<Node>, &str) = Default::default();
    for l in sayings(facts) {
        let Some((rel, args)) = l.split_once('[').and_then(|(r, x)| Some((r, x.split_once("](")?.1.strip_suffix(").")?))) else { continue };
        let mut a = args.splitn(if rel == "child" { 4 } else { 3 }, ", ");
        let Some(id) = a.next() else { continue };
        if rel == "file" { file = a.next().unwrap_or(""); continue; }
        if !["node", "line", "attr", "child"].contains(&rel) { continue; }
        let n = *ix.entry(id).or_insert_with(|| { ns.push(Node::default()); ns.len() - 1 });
        match (rel, a.next(), a.next()) {
            ("node", Some(kind), _) => ns[n].kind = kind,
            ("line", Some(x), _) => ns[n].line = x.parse().unwrap_or(0),
            ("attr", Some(k), Some(v)) => ns[n].attrs.push((k, v)),
            ("child", Some(f), Some(i)) => {
                let c = *ix.entry(a.next().unwrap_or("")).or_insert_with(|| { ns.push(Node::default()); ns.len() - 1 });
                ns[n].kids.push((f, i.parse().unwrap_or(0), c));
            }
            _ => {}
        }
    }
    let Some(root) = ns.iter().position(|n| n.kind == "source_file" || n.kind == "program") else { return String::new() };
    let mut out = String::new();
    // the children first, the tree may be deep
    let (mut order, mut todo) = (Vec::new(), vec![root]);
    while let Some(n) = todo.pop() {
        order.push(n);
        let kids = std::mem::take(&mut ns[n].kids);
        ns[n].kids = kids.into_iter().filter(|k| !w.skip.contains(&ns[k.2].kind)).collect();
        ns[n].attrs.sort_unstable();
        todo.extend(ns[n].kids.iter().map(|k| k.2));
    }
    for &n in order.iter().rev() {
        let x = &ns[n];
        let kids: Vec<(&str, [u8; 8])> = x.kids.iter().map(|k| (k.0, ns[k.2].same.to_le_bytes())).collect();
        let parts: Vec<&[u8]> = std::iter::once(x.kind.as_bytes()).chain(x.attrs.iter().flat_map(|a| [a.0.as_bytes(), a.1.as_bytes()])).chain(kids.iter().flat_map(|k| [k.0.as_bytes(), &k.1[..]])).collect();
        (ns[n].same, ns[n].size) = (hash(&parts), 1 + x.kids.iter().map(|k| ns[k.2].size).sum::<usize>());
    }
    // of this file alone, whatever is scanned beside it
    let base = (hash(&[file.as_bytes()]) & 0xffff_ffff) << 20;
    let bare = |mut n: usize| { while w.wraps.contains(&ns[n].kind) && ns[n].kids.len() == 1 { n = ns[n].kids[0].2; } n };
    let mut todo = vec![(root, None::<usize>)];
    let mut say = |t: std::fmt::Arguments| { let _ = writeln!(out, "{t}"); };
    while let Some((n, inner)) = todo.pop() {
        let x = &ns[n];
        let id = |n: usize| format!("t{:x}", base + n as u64);
        let block = w.blocks.contains(&x.kind);
        if let (true, Some(s)) = (block, inner) { say(format_args!("within[twin]({}, {}).", id(n), id(s))); }
        let mut i = 0;
        for &(f, _, c) in &x.kids {
            let step = block && w.lists.contains(&f);
            todo.push((c, if step { Some(c) } else { inner }));
            if !step { continue; }
            let s = &ns[c];
            say(format_args!("step[twin]({}, {}, {}, {i}, x{:016x}, {}).", id(c), base + c as u64, id(n), s.same, s.size));
            say(format_args!("place[twin]({}, {file}, {}).", id(c), s.line));
            i += 1;
            let b = bare(c);
            if ns[b].kind == w.branch[0] && !ns[b].kids.iter().any(|k| k.0 == w.branch[3]) { say(format_args!("guard[twin]({}).", id(c))); }
        }
        if x.kind != w.branch[0] { continue; }
        let part = |f: &str| x.kids.iter().find(|k| k.0 == f).map(|k| k.2);
        let (Some(c), Some(t)) = (part(w.branch[1]), part(w.branch[2])) else { continue };
        say(format_args!("branch[twin]({}, x{:016x}, {}).", id(n), ns[t].same, ns[t].size));
        say(format_args!("place[twin]({}, {file}, {}).", id(n), x.line));
        let mut parts = vec![c];
        while let Some(c) = parts.pop() {
            let c = bare(c);
            let y = &ns[c];
            if w.binary.contains(&y.kind) && (y.attrs.is_empty() || y.attrs.iter().any(|a| w.both.contains(&a.1.trim_matches('"')))) { parts.extend(y.kids.iter().map(|k| k.2)); } else { say(format_args!("tests[twin]({}, x{:016x}).", id(n), y.same)); }
        }
    }
    out
}
