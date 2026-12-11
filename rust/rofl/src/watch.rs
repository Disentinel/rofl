//! THE ROWS OF A QUESTION, AS THEY MOVE: what `rofl serve`'s `watch` tells a subscriber after each answer.
//!
//! A watch is a list of relations, each in one book or in all. The store notes each fact of them that comes or goes
//! (`store::Tap`): by its id, and whether it held before it was first touched. Told, the watcher gets the rows whose
//! holding changed, in the encoding `rows` answers, and the notes are dropped. So what a watch costs is what an
//! operation touched of the watched relations, and what it keeps between operations is its selectors:
//!
//! - an addition or a retraction taken by delta touches the facts the delta made, took out or derived again
//!   (`by: "delta"`);
//! - a whole evaluation takes every derived fact out and derives it again, so it touches every derived fact of the
//!   watched relations: the cost of a diff, said as `by: "whole"`;
//! - a relation answered from a structure (a tree's closure, an alias) has no stored rows to note: its rows are read
//!   and compared with those read the last time the world changed (`by: "diff"`), and held between, which is the
//!   one place a watch keeps rows;
//! - a fact taken out and derived again holds as it held, under the same id (`find_rec`): no change.
use crate::session::Session;
use crate::store::{Tap, TapSlot};
use crate::term::Sym;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

/// A watched relation: its name and its book, or every book.
pub(crate) type Sel = (String, Option<String>);

fn resolve(s: &mut Session, sel: &[Sel]) -> Vec<(Sym, Option<Sym>)> {
    sel.iter().map(|(r, b)| (s.eval.h.intern(r), b.as_ref().map(|b| s.eval.h.intern(b)))).collect()
}


/// The notes of a store the world is about to leave, written by key so the store it goes to can take them
/// (`Session::cool_round`): its ids and its heap stay behind.
pub fn leave(s: &Session) -> Option<(Vec<(String, Option<String>)>, Box<Tap>)> {
    let t = s.eval.store.tap.0.as_ref()?;
    let (h, st) = (&s.eval.h, &s.eval.store);
    let sel = t.sel.iter().map(|(r, b)| (h.name(*r).to_string(), b.map(|b| h.name(b).to_string()))).collect();
    let mut left: HashMap<String, (String, String, Value, bool, bool)> = t.left.clone();
    for (&id, &before) in &t.seen {
        let key = st.key(h, id);
        let r = st.rec(id);
        let row = (h.name(r.rel).to_string(), h.name(r.persp).to_string(), crate::seed::fact_json(h, st, id)["args"].clone(), before, st.alive(id));
        left.entry(key).and_modify(|e| e.4 = row.4).or_insert(row);
    }
    Some((sel, Box::new(Tap { sel: Vec::new(), seen: Default::default(), whole: t.whole, left })))
}

/// The notes `leave` wrote, set in the store the world went to.
pub(crate) fn arrive(s: &mut Session, left: Option<(Vec<(String, Option<String>)>, Box<Tap>)>) {
    if let Some((sel, mut t)) = left {
        t.sel = resolve(s, &sel);
        s.eval.store.tap = TapSlot(Some(t));
    }
}
