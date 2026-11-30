//! DECLARED DATA STRUCTURES (docs/data-structures.md); the Rust side of
//! src/structure.ts. A declaration changes no fact: it is a promise about one
//! relation's data, checked after every evaluation, and a licence this engine
//! may use. `function ast_name(N, to Name).` promises one Name for each N, in
//! each book; the planner reads it as "at most one match per bound key"
//! (`Eval::delta_stat`). The facts, `why` and `whynot` are the same with and
//! without the declaration.

use crate::reflect::Vocab;
use crate::rofl_parse::{decl_text, Clause};
use crate::store::{FxMap, Store};
use crate::term::{cmp_js, Heap, Sym, Term, TermK};
use std::collections::{HashMap, HashSet};

/// A declared function: the relation, and the positions of its key and of the
/// values the key determines, from 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub rel: Sym,
    pub key: Vec<usize>,
    pub to: Vec<usize>,
}

/// A declared tree: its edge relation, and the closure it stands for, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    pub rel: Sym,
    pub closure: Option<Sym>,
}

/// The variables of a declaration's head, each written once; `roles` says what the arguments are.
pub(crate) fn head_vars(h: &Heap, args: &[Term], what: &str, roles: &str) -> Result<Vec<Sym>, String> {
    let mut seen: Vec<Sym> = Vec::new();
    for a in args {
        match a.kind() {
            TermK::Var(x) if !seen.contains(&x) => seen.push(x),
            TermK::Var(x) => return Err(format!("{what}: '{}' is written twice; a declaration names each argument once", h.name(x))),
            _ => return Err(format!("{what}: a declaration's arguments are variables, {roles}")),
        }
    }
    Ok(seen)
}

/// A STRUCTURE DECLARATION AT THE DOOR (`checkStructureDecl`, src/structure.ts):
/// the refusal, or nothing. `concluded` says what already concludes a relation
/// (a rule, or its facts).
pub fn check_decl(h: &Heap, v: &Vocab, c: &Clause, declared: &HashSet<Sym>, taken: &HashSet<Sym>, concluded: &dyn Fn(Sym) -> Option<String>) -> Result<(), String> {
    let st = c.structure.as_ref().expect("a structure");
    let (rel, what, kind) = (c.head.rel, decl_text(h, c), h.name(st.kind));
    if v.is_reserved(rel) || h.name(rel).starts_with('$') || v.arity_of(rel).is_some() {
        return Err(format!("{what}: '{}' is a kernel relation and cannot be declared {kind}", h.name(rel)));
    }
    head_vars(h, &c.head.args, &what, "each a key or marked with its role")?;
    if kind == "function" {
        let Some(first_to) = st.roles.iter().position(|r| r.is_some()) else {
            return Err(format!("{what}: a function names the value its key determines, marked `to`: function {}(N, to V)", h.name(rel)));
        };
        if st.roles[first_to..].iter().any(|r| r.is_none()) {
            return Err(format!("{what}: the values a key determines come last, after the key: function {}(N, to V)", h.name(rel)));
        }
    }
    if kind == "graph" && c.head.args.len() != 2 {
        return Err(format!("{what}: a graph has two arguments, the edge's ends: graph {}(X, Y)", h.name(rel)));
    }
    if kind == "tree" && c.head.args.len() != 2 && !brk!("tree_arity_unchecked" => true; false) {
        return Err(format!("{what}: a tree has two arguments, the parent and the child: tree {}(P, C)", h.name(rel)));
    }
    if kind == "alias" {
        return check_alias(h, v, c, &what, taken, concluded);
    }
    if kind == "nearest" {
        return check_nearest(h, v, c, &what, declared, concluded);
    }
    if brk!("function_twice_admitted" => false; declared.contains(&rel)) {
        return Err(format!("{what}: '{}' is declared a structure twice", h.name(rel)));
    }
    if let Some(cl) = st.closure {
        let cn = h.name(cl);
        if kind != "tree" && kind != "graph" {
            return Err(format!("{what}: only a tree or a graph has a closure"));
        }
        if cl == rel {
            return Err(format!("{what}: a tree's closure is another relation than its edges"));
        }
        if v.is_reserved(cl) || cn.starts_with('$') || v.arity_of(cl).is_some() {
            return Err(format!("{what}: '{cn}' is a kernel relation and cannot be the closure of a tree"));
        }
        if declared.contains(&cl) {
            return Err(format!("{what}: '{cn}' is declared a structure twice"));
        }
        if let Some(other) = concluded(cl) {
            return Err(format!("{what}: '{cn}' is also concluded by {other}; a closure has no other conclusion"));
        }
    }
    Ok(())
}

/// A NEAREST AT THE DOOR (`checkNearest`, src/structure.ts): `nearest R(A, D) of E(A, D) where S(A)`, its own relation,
/// read at the ancestor and the descendant, each literal in a book named and at no other tick, nothing else concluding it.
fn check_nearest(h: &Heap, v: &Vocab, c: &Clause, what: &str, declared: &HashSet<Sym>, concluded: &dyn Fn(Sym) -> Option<String>) -> Result<(), String> {
    let st = c.structure.as_ref().expect("a structure");
    let (e, w) = (st.source.as_ref().expect("edges"), st.cond.as_ref().expect("a condition"));
    let shape = "nearest R(A, D) of E(A, D) where S(A)";
    let rel = c.head.rel;
    if c.head.args.len() != 2 {
        return Err(format!("{what}: a nearest has two arguments, the ancestor and the descendant: {shape}"));
    }
    for l in [&c.head, e, w] {
        if matches!(l.book, crate::rofl_parse::Book::Var(_)) || l.tense != crate::rofl_parse::Tense::Now {
            return Err(format!("{what}: each literal names its book and no tick"));
        }
    }
    let (a, d) = (c.head.args[0], c.head.args[1]);
    if e.args.len() != 2 || e.args[0] != a || e.args[1] != d {
        return Err(format!("{what}: the edges are read at the ancestor and the descendant: {shape}"));
    }
    if w.args.len() != 1 || w.args[0] != a {
        return Err(format!("{what}: the condition is read at the ancestor alone: {shape}"));
    }
    for x in [e.rel, w.rel] {
        if x == rel {
            return Err(format!("{what}: a nearest reads other relations than itself"));
        }
        if v.is_reserved(x) || h.name(x).starts_with('$') || v.arity_of(x).is_some() {
            return Err(format!("{what}: '{}' is a kernel relation and a nearest reads the program's relations", h.name(x)));
        }
    }
    if declared.contains(&rel) {
        return Err(format!("{what}: '{}' is declared a structure twice", h.name(rel)));
    }
    if let Some(other) = concluded(rel) {
        return Err(format!("{what}: '{}' is also concluded by {other}; a nearest has no other conclusion", h.name(rel)));
    }
    Ok(())
}

/// THE LOWERING OF `nearest` (`lowerNearest`, src/structure.ts): the two rules the author would have written, the edge
/// into the descendant from an ancestor `S` holds of, and the walk up past one it does not. TypeScript evaluates them;
/// this engine answers the relation from the tree (engine/vclosure.rs).
pub fn lower_nearest(h: &Heap, c: &Clause) -> Vec<String> {
    use crate::rofl_parse::lit_book_src;
    let st = c.structure.as_ref().expect("a structure");
    let (e, w) = (st.source.as_ref().expect("edges"), st.cond.as_ref().expect("a condition"));
    let names: Vec<String> = c.head.args.iter().filter_map(var_of).map(|x| h.name(x).to_string()).collect();
    let mut p = String::from("P");
    while names.contains(&p) {
        p.push('P');
    }
    let (r, a, d) = (lit_book_src(h, &c.head), names[0].clone(), names[1].clone());
    let at = |l: &crate::rofl_parse::Lit, args: &str| format!("{}({args})", lit_book_src(h, l).split('(').next().unwrap());
    vec![
        format!("{r} :- {}, {}.", lit_book_src(h, e), lit_book_src(h, w)),
        format!("{r} :- {}, not {}, {}.", at(&c.head, &format!("{a}, {p}")), at(w, &p), at(e, &format!("{p}, {d}"))),
    ]
}

/// AN ALIAS AT THE DOOR: the relation is new (no rule or fact concludes it, no other alias or closure is `taken` by it), and the
/// literal it reads is another relation's, each argument of the alias in it and nothing else named.
fn check_alias(h: &Heap, v: &Vocab, c: &Clause, what: &str, taken: &HashSet<Sym>, concluded: &dyn Fn(Sym) -> Option<String>) -> Result<(), String> {
    let rel = c.head.rel;
    let src = c.structure.as_ref().and_then(|s| s.source.as_ref()).expect("an alias reads a literal");
    let sn = h.name(src.rel);
    if taken.contains(&rel) {
        return Err(format!("{what}: '{}' is declared a structure twice", h.name(rel)));
    }
    if src.rel == rel {
        return Err(format!("{what}: an alias reads another relation than itself"));
    }
    if v.is_reserved(src.rel) || sn.starts_with('$') || v.arity_of(src.rel).is_some() {
        return Err(format!("{what}: '{sn}' is a kernel relation and an alias reads the program's relations"));
    }
    let head: Vec<Sym> = c.head.args.iter().filter_map(var_of).collect();
    for a in &src.args {
        match a.kind() {
            TermK::Var(x) if head.contains(&x) || h.name(x).starts_with("_$") => {}
            TermK::Var(x) => return Err(format!("{what}: '{}' is not an argument of the alias; a column it drops is written _", h.name(x))),
            TermK::Func(_) => return Err(format!("{what}: an alias reads a column, a constant or _, not a compound term")),
            _ => {}
        }
    }
    for x in &head {
        if !src.args.iter().any(|a| var_of(a) == Some(*x)) {
            return Err(format!("{what}: '{}' is not read from {sn}; each argument of the alias is a column of it", h.name(*x)));
        }
    }
    if let Some(other) = concluded(rel) {
        return Err(format!("{what}: '{}' is also concluded by {other}; an alias has no other conclusion", h.name(rel)));
    }
    Ok(())
}

fn var_of(t: &Term) -> Option<Sym> {
    match t.kind() {
        TermK::Var(x) => Some(x),
        _ => None,
    }
}

/// THE CLOSURE OF A TREE IS THE DECLARATION'S, and nothing else concludes it
/// (`checkClosureHead`, src/structure.ts): the refusal of a clause that does.
pub fn check_closure_head(h: &Heap, c: &crate::reflect::Clause, closures: &HashMap<Sym, Sym>, aliases: &HashSet<Sym>, nearests: &HashSet<Sym>) -> Option<String> {
    for (set, kind) in [(aliases, "an alias"), (nearests, "a nearest")] {
        if set.contains(&c.head.rel) {
            return Some(format!(
                "{} rejected: '{}' is declared {kind} and has no other conclusion: {}",
                if c.body.is_empty() { "fact" } else { "rule" },
                h.name(c.head.rel),
                crate::reflect::canon_clause(h, c)
            ));
        }
    }
    let tree = closures.get(&c.head.rel).filter(|_| !brk!("tree_closure_head_open" => true; false))?;
    Some(format!(
        "{} rejected: '{}' is the closure of the tree {} and has no other conclusion: {}",
        if c.body.is_empty() { "fact" } else { "rule" },
        h.name(c.head.rel),
        h.name(*tree),
        crate::reflect::canon_clause(h, c)
    ))
}

/// The relations a rule concludes, as `concludes` rows say.
pub fn concluded_by_rules(h: &Heap, v: &Vocab, store: &mut Store) -> HashSet<Sym> {
    let mut out = HashSet::new();
    for f in store.rel_persp(h, v.concludes, v.kernel_persp) {
        if let Some(rel) = store.args(f).get(1).and_then(|a| a.as_atom()) {
            out.insert(rel);
        }
    }
    out
}

/// THE LOWERING OF `closure` (`lowerClosure`, src/structure.ts): the two rules the author would have written, in every
/// book `B`. TypeScript evaluates them; this engine reads them for what they say (reflection, `why`) and answers the
/// relation from the tree.
pub fn lower_closure(h: &Heap, c: &Clause) -> Vec<String> {
    let st = c.structure.as_ref().expect("a structure");
    let (rel, cl) = (h.name(c.head.rel), h.name(st.closure.expect("a closure")));
    let base = format!("{cl}[B](P, C) :- {rel}[B](P, C).");
    let step = format!("{cl}[B](P, D) :- {cl}[B](P, X), {rel}[B](X, D).");
    if brk!("tree_lowering_base_only" => true; false) { vec![base] } else { vec![base, step] }
}

/// THE LOWERING OF `alias` (`lowerAlias`, src/structure.ts): the rule the author would have written, in every book `B`
/// (a name no argument of the alias takes). TypeScript evaluates it; this engine reads the source in its place where
/// no witness is kept (engine/alias.rs).
pub fn lower_alias(h: &Heap, c: &Clause) -> String {
    let src = c.structure.as_ref().and_then(|s| s.source.as_ref()).expect("an alias reads a literal");
    let names: Vec<String> = c.head.args.iter().chain(&src.args).filter_map(var_of).map(|x| h.name(x).to_string()).collect();
    let mut b = String::from("B");
    while names.contains(&b) {
        b.push('B');
    }
    let mut head = format!("{}[{b}](", h.name(c.head.rel));
    for (k, t) in c.head.args.iter().enumerate() {
        if k > 0 {
            head.push_str(", ");
        }
        crate::rofl_parse::src_term(h, *t, &mut head);
    }
    let body = crate::rofl_parse::lit_src(h, src);
    let (rel, rest) = body.split_once('(').expect("a literal has arguments");
    format!("{head}) :- {rel}[{b}]({rest}.")
}

/// The structure declarations: relation, its argument count term, and kind.
fn decls(h: &Heap, v: &Vocab, store: &mut Store) -> Vec<(Sym, Term, Sym)> {
    let mut out = Vec::new();
    for f in store.rel_persp(h, v.structure_decl, v.kernel_persp) {
        if let [r, n, kind] = store.args(f) {
            if let (Some(r), Some(kind)) = (r.as_atom(), kind.as_atom()) {
                out.push((r, *n, kind));
            }
        }
    }
    out
}

/// The relations declared an alias.
pub fn aliased(h: &Heap, v: &Vocab, store: &mut Store) -> HashSet<Sym> {
    decls(h, v, store).into_iter().filter(|d| h.name(d.2) == "alias").map(|d| d.0).collect()
}

/// The relations declared a graph.
pub fn graphs(h: &Heap, v: &Vocab, store: &mut Store) -> HashSet<Sym> {
    decls(h, v, store).into_iter().filter(|d| h.name(d.2) == "graph").map(|d| d.0).collect()
}

/// The relations declared a nearest.
pub fn nearests(h: &Heap, v: &Vocab, store: &mut Store) -> HashSet<Sym> {
    decls(h, v, store).into_iter().filter(|d| h.name(d.2) == "nearest").map(|d| d.0).collect()
}

/// The relations declared a view.
pub fn viewed(h: &Heap, v: &Vocab, store: &mut Store) -> HashSet<Sym> {
    decls(h, v, store).into_iter().filter(|d| h.name(d.2) == "view").map(|d| d.0).collect()
}

/// The closure each declared tree stands for, by the closure's name.
pub fn closures(h: &Heap, v: &Vocab, store: &mut Store) -> HashMap<Sym, Sym> {
    let mut out = HashMap::new();
    for f in store.rel_persp(h, v.structure_closure, v.kernel_persp) {
        if let [r, c] = store.args(f) {
            if let (Some(r), Some(c)) = (r.as_atom(), c.as_atom()) {
                out.insert(c, r);
            }
        }
    }
    out
}

/// The relations the program declares a structure of, and the closures of its trees; not an alias, of which a promise
/// (a tree, a function) may be declared too.
pub fn declared(h: &Heap, v: &Vocab, store: &mut Store) -> HashSet<Sym> {
    let mut out: HashSet<Sym> = decls(h, v, store).into_iter().filter(|d| h.name(d.2) != "alias").map(|d| d.0).collect();
    for f in store.rel_persp(h, v.structure_closure, v.kernel_persp) {
        if let Some(c) = store.args(f).get(1).and_then(|a| a.as_atom()) {
            out.insert(c);
        }
    }
    out
}

/// The functions the program declares, by relation name.
pub fn functions(h: &Heap, v: &Vocab, store: &mut Store) -> Vec<Function> {
    let mut roles: HashMap<Sym, HashMap<usize, Sym>> = HashMap::new();
    for f in store.rel_persp(h, v.structure_role, v.kernel_persp) {
        if let [r, p, role] = store.args(f) {
            if let (Some(r), Some(p), Some(role)) = (r.as_atom(), p.as_int(), role.as_atom()) {
                roles.entry(r).or_default().insert(p as usize - 1, role);
            }
        }
    }
    let mut out = Vec::new();
    for (r, n, kind) in decls(h, v, store) {
        if let Some(n) = n.as_int() {
            if h.name(kind) == "function" {
                let m = roles.get(&r);
                let (mut key, mut vals) = (Vec::new(), Vec::new());
                for i in 0..n as usize {
                    if m.and_then(|m| m.get(&i)).is_some_and(|x| h.name(*x) == "to") { vals.push(i) } else { key.push(i) }
                }
                out.push(Function { rel: r, key, to: vals });
            }
        }
    }
    out
}

/// What follows the first of `n` breaks: nothing, or how many more there are.
fn more(n: usize, one: &str, many: &str) -> String {
    match n { 1 => String::new(), 2 => format!("; 1 more {one}"), m => format!("; {} more {many}", m - 1) }
}

#[derive(Hash, PartialEq, Eq)]
enum Key {
    One(Sym, u64),
    Two(Sym, u64, u64),
    Many(Sym, Vec<u64>),
}

/// THE PROMISE OF EVERY DECLARED FUNCTION, checked over the facts an
/// evaluation left, one book at a time (a hypothetical book is judged like any
/// other, and refuses the whole run): two facts with one key and different
/// values refuse, naming the relation, the book, the key and both values. The
/// smallest key and the two smallest values by their canonical text, so both
/// engines name the same ones.
pub fn check_functions(h: &Heap, store: &Store, fs: &[Function]) -> Result<(), String> {
    let mut fs: Vec<&Function> = fs.iter().collect();
    fs.sort_by(|a, b| cmp_js(h.name(a.rel), h.name(b.rel)));
    for f in fs {
        let n = f.key.len() + f.to.len();
        // an alias's rows are read from its source (engine/alias.rs), each once
        let owned = store.alias_view(f.rel).map(|a| store.alias_rows(h, a));
        let mut rows: Vec<(Sym, &[Term])> = Vec::new();
        match &owned {
            Some(o) => rows.extend(o.iter().map(|(p, a)| (*p, a.as_slice()))),
            None => store.each_row(f.rel, |persp, id| rows.push((persp, store.args(id)))),
        }
        let mut first: FxMap<Key, usize> = FxMap::default();
        let mut bad: Vec<(Sym, usize)> = Vec::new();
        for (i, (persp, a)) in rows.iter().enumerate() {
            if a.len() != n {
                continue;
            }
            let kp = brk!("function_book_ignored" => 0; *persp);
            let key = match f.key.as_slice() {
                [i] => Key::One(kp, a[*i].bits()),
                [i, j] => Key::Two(kp, a[*i].bits(), a[*j].bits()),
                ks => Key::Many(kp, ks.iter().map(|i| a[*i].bits()).collect()),
            };
            match first.get(&key) {
                None => {
                    first.insert(key, i);
                }
                Some(&o) => {
                    let b = rows[o].1;
                    if brk!("function_value_unread" => false; f.to.iter().any(|j| a[*j] != b[*j])) {
                        bad.push((*persp, i));
                    }
                }
            }
        }
        if brk!("function_check_off" => true; bad.is_empty()) {
            continue;
        }
        // the first book, by name, with a break; in it the smallest key
        let book = bad.iter().map(|(p, _)| *p).min_by(|a, b| cmp_js(h.name(*a), h.name(*b))).unwrap();
        let text = |a: &[Term], ps: &[usize]| ps.iter().map(|i| h.canon(a[*i])).collect::<Vec<_>>().join(", ");
        let mut keys: Vec<(String, usize)> = bad.iter().filter(|(p, _)| *p == book).map(|(_, i)| (text(rows[*i].1, &f.key), *i)).collect();
        keys.sort_by(|a, b| cmp_js(&a.0, &b.0));
        keys.dedup_by(|a, b| a.0 == b.0);
        let (k, at) = (&keys[0].0, rows[keys[0].1].1);
        let mut vals: Vec<String> = rows
            .iter()
            .filter(|(persp, a)| *persp == book && a.len() == n && f.key.iter().all(|i| a[*i] == at[*i]))
            .map(|(_, a)| text(a, &f.to))
            .collect();
        vals.sort_by(|a, b| cmp_js(a, b));
        vals.dedup();
        let more = more(keys.len(), "key breaks it too", "keys break it too");
        return Err(format!("program rejected: function {}: key ({k}) has two values in the book {}: ({}) and ({}){more}", h.name(f.rel), h.name(book), vals[0], vals[1]));
    }
    Ok(())
}

/// The trees the program declares.
pub fn trees(h: &Heap, v: &Vocab, store: &mut Store) -> Vec<Tree> {
    let by_tree: HashMap<Sym, Sym> = closures(h, v, store).iter().map(|(c, r)| (*r, *c)).collect();
    decls(h, v, store).into_iter().filter(|d| h.name(d.2) == "tree").map(|d| Tree { rel: d.0, closure: by_tree.get(&d.0).copied() }).collect()
}

/// THE PROMISE OF EVERY DECLARED TREE, a forest (`checkTrees`, src/structure.ts): each child has one parent and no node
/// is its own ancestor, in each book. A child with two parents refuses first (the smallest child by its canonical text,
/// its two smallest parents), then a cycle (the one through the smallest node, each node the parent of the one before
/// it); both engines name the same ones.
pub fn check_trees(h: &Heap, store: &Store, ts: &[Tree], threads: usize) -> Result<(), String> {
    let mut ts: Vec<&Tree> = ts.iter().collect();
    ts.sort_by(|a, b| cmp_js(h.name(a.rel), h.name(b.rel)));
    let read = crate::engine::par::Read((h, store, &ts));
    let judged = crate::engine::par::spread(threads, ts.len(), ts.len() > 1, |k| {
        let &(h, store, ts) = read.get();
        check_tree(h, store, ts[k])
    });
    judged.into_iter().collect()
}

fn check_tree(h: &Heap, store: &Store, t: &Tree) -> Result<(), String> {
    let mut books: FxMap<Sym, Vec<(Term, Term)>> = FxMap::default();
    store.each_args(h, t.rel, |persp, args| {
        if let [p, c] = args {
            books.entry(brk!("tree_book_ignored" => 0; persp)).or_default().push((*p, *c));
        }
    });
    let mut books: Vec<(Sym, Vec<(Term, Term)>)> = books.into_iter().collect();
    books.sort_by(|a, b| cmp_js(h.name(a.0), h.name(b.0)));
    for (book, edges) in books {
        let mut parents: FxMap<u64, (Term, Vec<Term>)> = FxMap::default();
        for (p, c) in &edges {
            parents.entry(c.bits()).or_insert_with(|| (*c, Vec::new())).1.push(*p);
        }
        let canon = |t: Term| h.canon(t);
        let mut two: Vec<(String, &Vec<Term>)> = parents.values().filter(|(_, ps)| ps.len() > brk!("tree_parents_unjudged" => 99; 1)).map(|(c, ps)| (canon(*c), ps)).collect();
        if !two.is_empty() {
            two.sort_by(|a, b| cmp_js(&a.0, &b.0));
            let mut ps: Vec<String> = two[0].1.iter().map(|p| canon(*p)).collect();
            ps.sort_by(|a, b| cmp_js(a, b));
            ps.dedup();
            let more = more(two.len(), "child breaks it too", "children break it too");
            return Err(format!("program rejected: tree {}: node ({}) has two parents in the book {}: ({}) and ({}){more}", h.name(t.rel), two[0].0, h.name(book), ps[0], ps[1]));
        }
        let up: FxMap<u64, u64> = parents.iter().map(|(c, (_, ps))| (*c, ps[0].bits())).collect();
        // (a node has one parent here: the cycles are the same in whatever order the nodes are walked)
        let nodes: Vec<u64> = up.keys().copied().collect();
        let mut mark: FxMap<u64, u32> = FxMap::default();
        let mut cycles: Vec<Vec<u64>> = Vec::new();
        let mut stamp = 0u32;
        for n in nodes {
            if mark.contains_key(&n) {
                continue;
            }
            stamp += 1;
            let mut path: Vec<u64> = Vec::new();
            let mut x = Some(n);
            while let Some(y) = x {
                if mark.contains_key(&y) {
                    break;
                }
                mark.insert(y, stamp);
                path.push(y);
                x = up.get(&y).copied();
            }
            if let Some(y) = x {
                if mark[&y] == stamp {
                    let at = path.iter().position(|z| *z == y).unwrap();
                    cycles.push(path[at..].to_vec());
                }
            }
        }
        if cycles.is_empty() || brk!("tree_cycle_unchecked" => true; false) {
            continue;
        }
        let text: FxMap<u64, String> = cycles.iter().flatten().map(|x| (*x, canon(Term::from_bits(*x)))).collect();
        let least = |cy: &Vec<u64>| cy.iter().map(|x| text[x].clone()).min_by(|a, b| cmp_js(a, b)).unwrap();
        cycles.sort_by(|a, b| cmp_js(&least(a), &least(b)));
        let cy = &cycles[0];
        let l = least(cy);
        let i = cy.iter().position(|x| text[x] == l).unwrap();
        let through: Vec<String> = cy[i..].iter().chain(cy[..i].iter()).map(|x| format!("({})", text[x])).collect();
        let more = more(cycles.len(), "cycle", "cycles");
        return Err(format!("program rejected: tree {}: node ({l}) is its own ancestor in the book {}: through {}{more}", h.name(t.rel), h.name(book), through.join(", ")));
    }
    Ok(())
}
