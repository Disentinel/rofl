//! What the public functions of the packages a tree is built with give, by their signatures: `far_fn(Owner, Name, In, What)`,
//! what they hand to a function given to them as the I-th argument, `far_hands(Owner, Name, I, J, What)`, and the traits
//! among the owners, `far_trait(Owner)`.
//! Owner is the type or trait whose function it is, "" of a function of its own; What the type given, by its last word,
//! "Self" for the owner, `I` for the function's own I-th type parameter, `@I` for the owner's I-th argument, `=I` for what the function
//! given as the I-th argument gives; In the one type it stands in, `Option`, or "".
use crate::packages::Package;
use std::collections::{BTreeSet, HashSet};
use tree_sitter::Node;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum Row {
    Gives(String, String, String, String),
    Hands(String, String, usize, usize, String),
    Trait(String),
}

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
                rows(c, src, owner, said, out);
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
                if said.contains(name) {
                    out.push(Row::Trait(name.to_string()));
                }
                items(body, src, &Owner { name, args: Vec::new(), params: params(c, src), open: true }, said, out);
            }
            "mod_item" => items(body, src, &Owner::default(), said, out),
            _ => {}
        }
    }
    for c in each(n, |c| (c.kind() == "function_item").then_some(c)) {
        rows(c, src, owner, said, out);
    }
}

fn each<'t, T>(n: Node<'t>, of: impl Fn(Node<'t>) -> Option<T>) -> Vec<T> {
    let mut w = n.walk();
    n.named_children(&mut w).filter_map(of).collect()
}

fn params<'s>(n: Node, src: &'s str) -> Vec<&'s str> {
    let named = |p: Node| Some(&src[p.child_by_field_name("name").filter(|_| p.kind() == "type_parameter")?.byte_range()]);
    n.child_by_field_name("type_parameters").map(|ps| each(ps, named)).unwrap_or_default()
}

fn rows(f: Node, src: &str, owner: &Owner, said: &HashSet<&str>, out: &mut Vec<Row>) {
    let text = |n: Node| &src[n.byte_range()];
    let Some(name) = f.child_by_field_name("name").map(text) else { return };
    if !said.contains(name) || !(owner.open || !each(f, |c| (c.kind() == "visibility_modifier").then_some(())).is_empty()) {
        return;
    }
    let own = params(f, src);
    // the functions it is given: at which argument, and by which signature
    let mut given: Vec<(usize, Node)> = Vec::new();
    let args = f.child_by_field_name("parameters").map(|ps| each(ps, |p| if p.kind() == "parameter" { p.child_by_field_name("type") } else { None })).unwrap_or_default();
    for (i, t) in args.into_iter().enumerate() {
        given.extend(function(t).or_else(|| bound(f, text(t), src)).map(|s| (i, s)));
    }
    let what = |n: Node| {
        let h = head(n, src)?;
        if h == owner.name || h == "Self" {
            return Some("Self".to_string());
        }
        if let Some((i, _)) = given.iter().find(|(_, s)| own.contains(&h) && s.child_by_field_name("return_type").is_some_and(|r| text(r) == h)) {
            return Some(format!("={i}"));
        }
        if let Some(i) = own.iter().position(|p| *p == h) {
            return Some(i.to_string());
        }
        if owner.params.contains(&h) {
            return Some(format!("@{}", owner.args.iter().position(|a| *a == Some(h))?));
        }
        // a type a type names, `V::Value`, and one that holds others are not said by a word; nor is `fmt::Result`
        let part = n.kind() == "scoped_type_identifier" && n.child_by_field_name("path").is_some_and(|p| text(p).rsplit("::").next().is_some_and(|w| w.starts_with(char::is_uppercase)));
        (n.kind() != "generic_type" && !part && h != "Result").then(|| h.to_string())
    };
    for (i, s) in &given {
        for (j, t) in s.child_by_field_name("parameters").map(|ps| each(ps, Some)).unwrap_or_default().into_iter().enumerate() {
            out.extend(what(lent(t)).map(|w| Row::Hands(owner.name.to_string(), name.to_string(), *i, j, w)));
        }
    }
    let gives = || {
        let gives = lent(f.child_by_field_name("return_type")?);
        if let Some(w) = what(gives) {
            return Some((String::new(), w));
        }
        Some((head(gives, src)?.to_string(), what(lent(gives.child_by_field_name("type_arguments")?.named_child(0)?))?))
    };
    out.extend(gives().map(|(within, w)| Row::Gives(owner.name.to_string(), name.to_string(), within, w)));
}

/// `FnOnce(A) -> R` of `impl FnOnce(A) -> R`
fn function(t: Node) -> Option<Node> {
    match t.kind() {
        "function_type" => Some(t),
        "abstract_type" => t.child_by_field_name("trait").and_then(function),
        "trait_bounds" | "bounded_type" => each(t, function).into_iter().next(),
        _ => None,
    }
}

/// and of an `F: FnOnce(A) -> R`, by its name
fn bound<'t>(f: Node<'t>, name: &str, src: &str) -> Option<Node<'t>> {
    let asks = |n: Node<'t>, field: &str| n.child_by_field_name(field).filter(|l| &src[l.byte_range()] == name).and_then(|_| n.child_by_field_name("bounds")).and_then(function);
    let at = |list: Node<'t>, field: &'static str| each(list, |p| asks(p, field)).into_iter().next();
    let whole = each(f, |c| (c.kind() == "where_clause").then_some(c)).into_iter().next();
    f.child_by_field_name("type_parameters").and_then(|ps| at(ps, "name")).or_else(|| at(whole?, "left"))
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
