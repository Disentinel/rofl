//! What the public functions of the packages a tree is built with give, by their signatures: `far_fn(Owner, Name, In, What)`.
//! Owner is the type or trait whose function it is, "" of a function of its own; What the type given, by its last word,
//! "Self" for the owner, `I` for the function's own I-th type parameter, `@I` for the owner's I-th argument; In the one type it stands in, `Option`, or "".
use crate::packages::Package;
use std::collections::{BTreeSet, HashSet};
use tree_sitter::Node;

pub type Row = (String, String, String, String);

/// The words of a text, by which only what the tree names is written.
pub fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c != '_' && !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

pub fn read(p: &Package, said: &HashSet<&str>) -> BTreeSet<Row> {
    let mut out = BTreeSet::new();
    let Some(dir) = p.dir.as_ref().map(|d| d.join("src")).filter(|d| d.is_dir()) else { return out };
    let mut files = Vec::new();
    crate::walk(&dir, "", &[], &mut files, &mut Vec::new());
    let read = crate::each(files.len(), |i| {
        let mut rows = Vec::new();
        let Ok(text) = std::fs::read_to_string(dir.join(&files[i])) else { return rows };
        if text.contains("fn ") {
            items(crate::parser().parse(&text, None).unwrap().root_node(), &text, &Owner::default(), said, &mut rows);
        }
        rows
    });
    out.extend(read.into_iter().flatten());
    out
}

/// what stands around a function: the type or trait, its arguments and the parameters of the impl; `open`, all of it is public
#[derive(Default)]
struct Owner<'s> {
    name: &'s str,
    args: Vec<Option<&'s str>>,
    params: Vec<&'s str>,
    open: bool,
}

fn items(n: Node, src: &str, owner: &Owner, said: &HashSet<&str>, out: &mut Vec<Row>) {
    let mut w = n.walk();
    for c in n.named_children(&mut w) {
        let Some(body) = c.child_by_field_name("body").filter(|_| !c.kind().starts_with("function")) else {
            if c.kind() == "function_signature_item" {
                out.extend(row(c, src, owner, said));
            }
            continue;
        };
        match c.kind() {
            "impl_item" => {
                let Some(t) = c.child_by_field_name("type").map(lent) else { continue };
                let Some(name) = head(t, src) else { continue };
                let params = params(c, src);
                if params.contains(&name) {
                    continue;
                }
                let args = t.child_by_field_name("type_arguments").map(|a| each(a, |a| (a.kind() != "lifetime").then(|| head(a, src)))).unwrap_or_default();
                items(body, src, &Owner { name, args, params, open: c.child_by_field_name("trait").is_some() }, said, out);
            }
            "trait_item" => {
                let name = c.child_by_field_name("name").map_or("", |t| &src[t.byte_range()]);
                items(body, src, &Owner { name, args: Vec::new(), params: params(c, src), open: true }, said, out);
            }
            "mod_item" => items(body, src, &Owner::default(), said, out),
            _ => {}
        }
    }
    let mut w = n.walk();
    out.extend(n.named_children(&mut w).filter(|c| c.kind() == "function_item").filter_map(|c| row(c, src, owner, said)));
}

fn each<T>(n: Node, of: impl Fn(Node) -> Option<T>) -> Vec<T> {
    let mut w = n.walk();
    n.named_children(&mut w).filter_map(of).collect()
}

fn params<'s>(n: Node, src: &'s str) -> Vec<&'s str> {
    let named = |p: Node| Some(&src[p.child_by_field_name("name").filter(|_| p.kind() == "type_parameter")?.byte_range()]);
    n.child_by_field_name("type_parameters").map(|ps| each(ps, named)).unwrap_or_default()
}

fn row(f: Node, src: &str, owner: &Owner, said: &HashSet<&str>) -> Option<Row> {
    let text = |n: Node| &src[n.byte_range()];
    let name = text(f.child_by_field_name("name")?);
    let mut w = f.walk();
    if !said.contains(name) || !(owner.open || f.children(&mut w).any(|c| c.kind() == "visibility_modifier")) {
        return None;
    }
    let own = params(f, src);
    let what = |n: Node| {
        let h = head(n, src)?;
        if h == owner.name || h == "Self" {
            return Some("Self".to_string());
        }
        if let Some(i) = own.iter().position(|p| *p == h) {
            return Some(i.to_string());
        }
        if owner.params.contains(&h) {
            return Some(format!("@{}", owner.args.iter().position(|a| *a == Some(h))?));
        }
        // a type a type names, `V::Value`, and one that holds others are not said by a word
        let part = n.kind() == "scoped_type_identifier" && n.child_by_field_name("path").is_some_and(|p| src[p.byte_range()].rsplit("::").next().is_some_and(|w| w.starts_with(char::is_uppercase)));
        // nor is `fmt::Result`
        (n.kind() != "generic_type" && !part && h != "Result").then(|| h.to_string())
    };
    let gives = lent(f.child_by_field_name("return_type")?);
    let (within, what) = match what(gives) {
        Some(w) => (String::new(), w),
        None => (head(gives, src)?.to_string(), what(lent(gives.child_by_field_name("type_arguments")?.named_child(0)?))?),
    };
    Some((owner.name.to_string(), name.to_string(), within, what))
}

/// what a borrow lends
fn lent(n: Node) -> Node {
    if n.kind() == "reference_type" { n.child_by_field_name("type").map_or(n, lent) } else { n }
}

/// the last word a type is named by
fn head<'s>(n: Node, src: &'s str) -> Option<&'s str> {
    match n.kind() {
        "type_identifier" | "primitive_type" => Some(&src[n.byte_range()]),
        "scoped_type_identifier" => head(n.child_by_field_name("name")?, src),
        "generic_type" | "reference_type" => head(n.child_by_field_name("type")?, src),
        _ => None,
    }
}
