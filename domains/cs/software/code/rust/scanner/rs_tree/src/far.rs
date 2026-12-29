//! What the public functions of the packages a tree is built with give, by their signatures: `far_fn(Owner, Name, In, What)`,
//! what they hand to a function given to them as the I-th argument, `far_hands(Owner, Name, I, J, What)`, and the traits
//! among the owners, `far_trait(Owner)`.
//! Owner is the type or trait whose function it is, "" of a function of its own; What the type given, by its last word,
//! "Self" for the owner, `I` for the function's own I-th type parameter, `@I` for the I-th argument of the owner, a type or a trait, `=I` for what the function
//! given as the I-th argument gives; In the one type it stands in, `Option`, or "".
//! `far_part(Trait, Name, Part, What)`: what a method of a trait gives has for its associated type Part what the function
//! given as the I-th argument gives, `=I`, or what the owner has, "Self": `fn prop_map(self, f: F) -> Map<Self, F>`, where
//! the impl for `Map<S, F>` says `type Value = O` of `F: Fn(..) -> O`. `far_hands_part(Trait, Name, I, J, Part)`: the given
//! function is handed the owner's `Self::Part`.
//! `far_alias(Name, J)`: the alias Name is its own J-th argument, a borrow of it, whatever the others are:
//! `type Reference<'a, M, T> = <Address<M, T> as Referential<'a>>::Ref`, where each impl says `type Ref = &'a T`.
use crate::packages::Package;
use std::collections::{BTreeSet, HashSet};
use tree_sitter::Node;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum Row {
    Gives(String, String, String, String),
    Hands(String, String, usize, usize, String),
    Trait(String),
    Alias(String, usize),
    Part(String, String, String, String),
    HandsPart(String, String, usize, usize, String),
}

/// What an impl says of an associated type, by its place among the arguments of the type: `Address`, `Ref`, 1; and whether
/// it is that argument's own: `type Item = I::Item`.
type Says = (String, String, Option<(usize, bool)>);
/// An alias of what a type says: the alias, the type, what it says, and which parameter stands at each argument of the type.
type Alias = (String, String, String, Vec<Option<usize>>);

#[derive(Default)]
struct Found {
    rows: Vec<Row>,
    says: Vec<Says>,
    aliases: Vec<Alias>,
    /// a method that gives what it is asked of in a type: `fn bidi(self, ..) -> Bidi<Self::IntoIter>`
    wraps: Vec<(String, String, String)>,
    /// an associated type that is what a function gives, by the place of the function among the arguments of the type
    made: Vec<(String, String, usize)>,
    /// a method of a trait that gives a type made of itself and of what it is given
    around: Vec<Around>,
}

/// The trait, its method, the type it gives and what stands at each argument of that type: `Self`, or `=I`, the I-th given.
type Around = (String, String, String, Vec<Option<String>>);

/// The words of a text, by which only what the tree names is written.
pub fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c != '_' && !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

pub fn read(p: &Package, said: &HashSet<&str>) -> BTreeSet<Row> {
    let mut out = BTreeSet::new();
    let Some(dir) = p.dir.as_ref().map(|d| d.join("src")).filter(|d| d.is_dir()) else { return out };
    let mut files = Vec::new();
    crate::walk(&dir, "", &[], &mut files, &mut Vec::new(), &mut Vec::new());
    let read = crate::each(files.len(), |i| {
        let mut found = Found::default();
        let Ok(text) = std::fs::read_to_string(dir.join(&files[i])) else { return found };
        if text.contains("fn ") || text.contains("type ") {
            items(crate::parser().parse(&text, None).unwrap().root_node(), &text, &Owner::default(), said, &mut found);
        }
        found
    });
    for (name, of, assoc, args) in read.iter().flat_map(|f| &f.aliases) {
        let places: BTreeSet<_> = read.iter().flat_map(|f| &f.says).filter(|(d, a, _)| d == of && a == assoc).map(|(_, _, j)| *j).collect();
        if let (1, Some(Some((j, false)))) = (places.len(), places.first()) {
            out.extend(args.get(*j).copied().flatten().map(|j| Row::Alias(name.clone(), j)));
        }
    }
    let walks = |w: &str| read.iter().flat_map(|f| &f.says).any(|(of, a, j)| of == w && a == "Item" && *j == Some((0, true)));
    let same = read.iter().flat_map(|f| &f.wraps).filter(|(_, _, w)| walks(w));
    out.extend(same.map(|(o, n, _)| Row::Gives(o.clone(), n.clone(), String::new(), "Self".to_string())));
    for (owner, name, of, args) in read.iter().flat_map(|f| &f.around) {
        let own = |a: &str| args.iter().position(|x| x.as_deref() == Some(a));
        let kept = read.iter().flat_map(|f| &f.says).filter(|(w, _, j)| w == of && j.is_some_and(|(j, part)| part && own("Self") == Some(j))).map(|(_, a, _)| (a, "Self".to_string()));
        let made = read.iter().flat_map(|f| &f.made).filter(|(w, ..)| w == of).filter_map(|(_, a, j)| Some((a, args.get(*j)?.clone().filter(|x| x != "Self")?)));
        let parts: BTreeSet<_> = kept.chain(made).collect();
        let once = parts.iter().filter(|(a, _)| parts.iter().filter(|(b, _)| a == b).count() == 1);
        out.extend(once.map(|(a, x)| Row::Part(owner.clone(), name.clone(), a.to_string(), x.clone())));
    }
    out.extend(read.into_iter().flat_map(|f| f.rows));
    out
}

/// what stands around a function: the type or trait, its arguments and the parameters of the impl; `open`, all of it is public
#[derive(Default)]
struct Owner<'s> {
    name: &'s str,
    args: Vec<Option<&'s str>>,
    params: Vec<&'s str>,
    open: bool,
    tr: bool,
}

fn items(n: Node, src: &str, owner: &Owner, said: &HashSet<&str>, out: &mut Found) {
    let mut w = n.walk();
    for c in n.named_children(&mut w) {
        let Some(body) = c.child_by_field_name("body").filter(|_| !c.kind().starts_with("function")) else {
            if c.kind() == "function_signature_item" {
                rows(c, src, owner, said, out);
            } else if c.kind() == "type_item" {
                out.aliases.extend(alias(c, src).filter(|(name, ..)| said.contains(name.as_str())));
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
                for t in each(body, |t| (t.kind() == "type_item").then_some(t)) {
                    let (Some(assoc), Some(of)) = (named(t, src), t.child_by_field_name("type")) else { continue };
                    let of = lent(of);
                    let part = of.kind() == "scoped_type_identifier";
                    let whose = if part { of.child_by_field_name("path").map(asked) } else { Some(of) };
                    let place = whose.filter(|t| matches!(t.kind(), "type_identifier" | "identifier")).map(|t| &src[t.byte_range()]).and_then(|h| args.iter().position(|a| *a == Some(h)));
                    let given = head(of, src).filter(|h| params.contains(h)).and_then(|o| args.iter().position(|a| a.and_then(|f| bound(c, f, src)).and_then(|s| s.child_by_field_name("return_type")).is_some_and(|r| &src[r.byte_range()] == o)));
                    out.made.extend(given.map(|j| (name.to_string(), assoc.to_string(), j)));
                    out.says.push((name.to_string(), assoc.to_string(), place.map(|j| (j, part))));
                }
                items(body, src, &Owner { name, args, params, open: c.child_by_field_name("trait").is_some(), tr: false }, said, out);
            }
            "trait_item" => {
                let name = c.child_by_field_name("name").map_or("", |t| &src[t.byte_range()]);
                if said.contains(name) {
                    out.rows.push(Row::Trait(name.to_string()));
                }
                let params = params(c, src);
                items(body, src, &Owner { name, args: params.iter().copied().map(Some).collect(), params, open: true, tr: true }, said, out);
            }
            "mod_item" => items(body, src, &Owner::default(), said, out),
            _ => {}
        }
    }
    for c in each(n, |c| (c.kind() == "function_item").then_some(c)) {
        rows(c, src, owner, said, out);
    }
}

fn named<'s>(n: Node, src: &'s str) -> Option<&'s str> {
    n.child_by_field_name("name").map(|t| &src[t.byte_range()])
}

/// `I` of `<I as Iterator>`
fn asked(n: Node) -> Node {
    n.named_child(0).filter(|q| q.kind() == "qualified_type").and_then(|q| q.child_by_field_name("type")).unwrap_or(n)
}

/// `type Reference<'a, M, T> = <Address<M, T> as Referential<'a>>::Ref`
fn alias(n: Node, src: &str) -> Option<Alias> {
    let of = n.child_by_field_name("type").filter(|t| t.kind() == "scoped_type_identifier")?;
    let t = of.child_by_field_name("path").filter(|p| p.kind() == "bracketed_type").map(asked)?;
    let own = params(n, src);
    let args = each(t.child_by_field_name("type_arguments")?, |a| (a.kind() != "lifetime").then(|| own.iter().position(|p| Some(*p) == head(a, src))));
    Some((named(n, src)?.to_string(), head(t, src)?.to_string(), named(of, src)?.to_string(), args))
}

fn each<'t, T>(n: Node<'t>, of: impl Fn(Node<'t>) -> Option<T>) -> Vec<T> {
    let mut w = n.walk();
    n.named_children(&mut w).filter_map(of).collect()
}

fn params<'s>(n: Node, src: &'s str) -> Vec<&'s str> {
    let named = |p: Node| Some(&src[p.child_by_field_name("name").filter(|_| p.kind() == "type_parameter")?.byte_range()]);
    n.child_by_field_name("type_parameters").map(|ps| each(ps, named)).unwrap_or_default()
}

fn rows(f: Node, src: &str, owner: &Owner, said: &HashSet<&str>, found: &mut Found) {
    let text = |n: Node| &src[n.byte_range()];
    let out = &mut found.rows;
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
            let part = lent(t);
            if owner.tr && part.kind() == "scoped_type_identifier" && part.child_by_field_name("path").is_some_and(|p| text(p) == "Self") {
                out.extend(named(part, src).map(|a| Row::HandsPart(owner.name.to_string(), name.to_string(), *i, j, a.to_string())));
            }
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
    if let Some(t) = f.child_by_field_name("return_type").filter(|t| t.kind() == "generic_type" && owner.tr) {
        let args = f.child_by_field_name("parameters").map(|ps| each(ps, |p| if p.kind() == "parameter" { p.child_by_field_name("type") } else { None })).unwrap_or_default();
        let whose = |a: Node| if text(a) == "Self" { Some("Self".to_string()) } else { args.iter().position(|p| own.contains(&text(a)) && text(*p) == text(a)).map(|i| format!("={i}")) };
        let of = t.child_by_field_name("type_arguments").map(|a| each(a, |a| (a.kind() != "lifetime").then(|| whose(a)))).unwrap_or_default();
        if of.iter().flatten().any(|x| x == "Self") {
            found.around.extend(head(t, src).map(|w| (owner.name.to_string(), name.to_string(), w.to_string(), of)));
        }
    }
    if let Some(t) = f.child_by_field_name("return_type").filter(|t| t.kind() == "generic_type" && owner.open) {
        let holds = t.child_by_field_name("type_arguments").and_then(|a| each(a, |a| (a.kind() != "lifetime").then(|| text(a))).into_iter().next());
        if holds.is_some_and(|h| h == "Self" || h == "Self::IntoIter") {
            found.wraps.extend(head(t, src).map(|w| (owner.name.to_string(), name.to_string(), w.to_string())));
        }
    }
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

/// what a borrow lends, a pointer points at
fn lent(n: Node) -> Node {
    if matches!(n.kind(), "reference_type" | "pointer_type") { n.child_by_field_name("type").map_or(n, lent) } else { n }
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
