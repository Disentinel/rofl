//! A RELATION IS RANKED BY ITS NAME, ITS BOOK AND ITS ARITY, as mesh ranks it. One the program writes in two books or
//! more, `delegates[value]` beside `delegates[flow]`, is two relations to the peel, and so is one of two arities,
//! `red/1` beside `red/3`: a rule may negate the one and conclude the other. A literal whose book is a variable reads
//! every book the relation is written in at its arity.

use crate::reflect::{BodyElem, Lit, Vocab};
use crate::term::{Heap, Sym};
use std::collections::{BTreeSet, HashMap};

use super::{ERule, Temporal};

#[derive(Default, Clone)]
pub struct Books {
    /// The node of a literal: by relation, book and arity, and by relation and arity those a variable book reads.
    node: HashMap<(Sym, Sym, usize), Sym>,
    read: HashMap<(Sym, usize), Vec<Sym>>,
    nodes: HashMap<Sym, Vec<Sym>>,
    rel_of: HashMap<Sym, Sym>,
}

impl Books {
    /// The relations of `rules` written in two books or arities or more, each its own node; `whole` keeps a relation
    /// one node whatever they are (what the kernel writes and ranks by its name).
    pub fn of<R: std::borrow::Borrow<ERule>>(rules: &[R], h: &mut Heap, v: &Vocab, whole: &dyn Fn(Sym) -> bool) -> Books {
        let mut seen: HashMap<Sym, (BTreeSet<Sym>, BTreeSet<usize>)> = HashMap::new();
        for r in rules {
            let r = r.borrow();
            if r.clause.head.temporal == Temporal::Next {
                continue;
            }
            let lits = std::iter::once(&r.clause.head).chain(r.clause.body.iter().flat_map(BodyElem::lits_deep));
            for l in lits {
                let (books, arities) = seen.entry(l.rel).or_default();
                books.extend(l.persp.as_atom());
                arities.insert(l.args.len());
            }
        }
        let mut out = Books::default();
        let mut split: Vec<_> = seen.into_iter().filter(|(rel, (bs, ns))| (bs.len() > 1 || ns.len() > 1) && !v.in_kernel_book(*rel) && !whole(*rel)).collect();
        split.sort_by_key(|(rel, _)| *rel);
        for (rel, (books, arities)) in split {
            for &n in &arities {
                let at = if arities.len() > 1 { format!("/{n}") } else { String::new() };
                let mut all: Vec<Sym> = Vec::new();
                for &b in &books {
                    let of = if books.len() > 1 { format!("[{}]", h.name(b)) } else { String::new() };
                    let name = format!("{}{of}{at}", h.name(rel));
                    let node = h.intern(&name);
                    out.node.insert((rel, b, n), node);
                    if !all.contains(&node) {
                        all.push(node);
                    }
                }
                if all.is_empty() {
                    let name = format!("{}{at}", h.name(rel));
                    all.push(h.intern(&name));
                }
                out.rel_of.extend(all.iter().map(|&x| (x, rel)));
                out.nodes.entry(rel).or_default().extend(&all);
                out.read.insert((rel, n), all);
            }
        }
        out
    }

    /// The nodes a literal reads or a head concludes: its book's, every book's for a variable one, else the relation.
    pub fn lit(&self, l: &Lit) -> Vec<Sym> {
        let n = l.args.len();
        match l.persp.as_atom() {
            Some(b) => vec![self.node.get(&(l.rel, b, n)).copied().unwrap_or(l.rel)],
            None => self.read.get(&(l.rel, n)).cloned().unwrap_or_else(|| vec![l.rel]),
        }
    }

    /// The nodes a literal may meet: `lit`'s, and for a variable book also the one of a book only `@next` rules write.
    pub fn met(&self, l: &Lit) -> Vec<Sym> {
        let mut v = self.lit(l);
        if l.persp.as_atom().is_none() && !v.contains(&l.rel) {
            v.push(l.rel);
        }
        v
    }

    /// Every node of a relation asked by its name alone.
    pub fn all(&self, rel: Sym) -> Vec<Sym> {
        self.nodes.get(&rel).into_iter().flatten().copied().chain([rel]).collect()
    }

    /// Its nodes a row of `book` may be of, whatever the arity.
    pub fn of_book(&self, rel: Sym, book: Sym, h: &Heap) -> Vec<Sym> {
        let of = format!("{}[{}]", h.name(rel), h.name(book));
        self.all(rel).into_iter().filter(|&n| !h.name(n).contains('[') || h.name(n).starts_with(&of)).collect()
    }

    /// The relation a node is of.
    pub fn rel(&self, node: Sym) -> Sym {
        self.rel_of.get(&node).copied().unwrap_or(node)
    }

    /// The round table by relation: each node's round, and a split relation's its last node's.
    pub fn rounds(&self, round: &HashMap<Sym, i64>) -> HashMap<Sym, u32> {
        let mut out: HashMap<Sym, u32> = round.iter().map(|(k, v)| (*k, *v as u32)).collect();
        for (rel, all) in &self.nodes {
            if let Some(m) = all.iter().filter_map(|n| round.get(n)).max() {
                out.insert(*rel, *m as u32);
            }
        }
        out
    }
}
