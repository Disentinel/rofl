//! A world read by the current loader (the kernel, books, declarations lowered to rules): its rules and base facts
//! handed to the plans. A literal whose book is a variable reads every book of its name, so its rule is written
//! once per book.

use crate::mesh::files::{self, Files, Stated, EDB};
use crate::mesh::plan::{rb_rels, rel_name, term, RAgg, RB, RRule, RawLit, T};
use crate::mesh::val::{self, Val};
use crate::reflect::{BodyElem, Lit, Temporal};
use crate::term::{Heap, TermK};
use std::collections::{BTreeMap, BTreeSet};
use hashbrown::HashTable;

pub struct World {
    pub rules: Vec<RRule>,
    pub facts: Vec<(String, usize, Vec<Val>)>,
    pub skipped: usize,
    /// The closures of declared trees, each (closure, tree) by relation name: walked, not evaluated.
    pub trees: Vec<(String, String, String, String)>,
    /// The order lattices: relation, arity, operation.
    pub lattices: Vec<(String, usize, String)>,
    /// The current engine's world, loaded and not evaluated: a whynot walks its rules over what was derived.
    pub session: crate::session::Session,
    /// The relations the lower stage concludes: their facts are lemmas, as the current engine says them in a why.
    pub lemmas: BTreeSet<String>,
    /// Under `semantics(well_founded)`: the relations a negation reads through the alternation's assumption.
    pub wfs: Option<Wfs>,
    /// The dominance rules of the subsumptive relations.
    pub doms: Vec<crate::mesh::plan::Dom>,
    /// The hulls declared `widen N`: relation, N.
    pub widens: Vec<(String, u64)>,
    /// The relations answered on demand, by name and arity, and what their rules read: where no rule calls them, the
    /// world holds none of their rules, and a question of one is solved over what they read.
    pub on_demand: BTreeMap<(String, usize), Vec<String>>,
    /// Whether it holds facts of its own tick, which the next one holds no more.
    pub ticked: bool,
    /// The facts to take out that no file gave: each the retraction, its relation and its row. A world below may.
    pub not_given: Vec<(String, String, Vec<Val>)>,
    /// Which file states which of its facts; none where they are not its files' as they were read.
    pub files: Option<Files>,
}

/// The alternating fixpoint's part of a world: each relation a rule concludes and a negation reads is read, under
/// the negation, from its assumed rows (`wfs_name`), which the driver feeds each round.
#[derive(Default)]
pub struct Wfs {
    /// Each by its arity.
    pub negated: BTreeMap<String, usize>,
    /// The relations rules conclude.
    pub derived: BTreeSet<String>,
    /// The rules that read `unknown`, and what reads them: the level above, run once the rest is settled.
    pub cone: BTreeSet<String>,
}

/// A declared function (its key and value places) or tree (parent, child): a promise the evaluation must keep.
#[derive(Debug, Clone)]
pub struct Promise {
    pub rel: String,
    pub key: Vec<usize>,
    pub to: Vec<usize>,
    pub tree: bool,
}

impl Promise {
    /// Whether it is of this relation: of its name and arity, in every book (docs/data-structures.md).
    pub fn of(&self, name: &str, arity: usize) -> bool {
        name.split('[').next() == Some(self.rel.as_str()) && arity == if self.tree { 2 } else { self.key.len() + self.to.len() }
    }
}

/// a file of the world was refused and left out: `rofl load` exits 2 for it
pub static REFUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `rofl load`: a file refused stops the load, exit 2, as its door says
pub static DOOR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// a refusal at the door is said as a JSON line on stdout too (`rofl load --json`)
pub static JSON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static PROMISES: crate::mesh::Slot<Vec<Promise>> = crate::mesh::Slot::new();

/// The first row of each key, by its number: five bytes a row, the rows read where they lie.
fn first_rows(rows: &[Val], ar: usize, key: &[usize], mut again: impl FnMut(&[Val], &[Val]) -> bool) -> Option<HashTable<u32>> {
    let at = |i: u32| &rows[i as usize * ar..][..ar];
    let hash = |r: &[Val]| val::fin(key.iter().fold(7, |h, &k| val::mix(h, r[k])));
    let mut seen: HashTable<u32> = HashTable::with_capacity(rows.len() / ar);
    for (i, r) in rows.chunks(ar).enumerate() {
        match seen.find(hash(r), |&j| key.iter().all(|&k| at(j)[k] == r[k])) {
            Some(&j) if !again(at(j), r) => return None,
            Some(_) => {}
            None => {
                seen.insert_unique(hash(r), i as u32, |&j| hash(at(j)));
            }
        }
    }
    Some(seen)
}

/// Whether parent-child rows make a forest: one parent a node, and no cycle; the texts are made only where not.
fn tree_holds(rows: &[Val]) -> bool {
    let Some(up) = first_rows(rows, 2, &[1], |a, b| a[0] == b[0]) else { return false };
    let row_of = |c: Val| up.find(val::fin(val::mix(7, c)), |&j| rows[j as usize * 2 + 1] == c).copied();
    // by row, the walk that came to its child first
    let mut mark = vec![0u32; rows.len() / 2];
    for i in 0..mark.len() as u32 {
        let mut x = row_of(rows[i as usize * 2 + 1]);
        while let Some(y) = x {
            match mark[y as usize] {
                0 => mark[y as usize] = i + 1,
                m if m == i + 1 => return false,
                _ => break,
            }
            x = row_of(rows[y as usize * 2]);
        }
    }
    true
}

/// THE PROMISES BROKEN, as the current engine words the first (`crate::structure`): a function's key with two values,
/// a tree's child with two parents, then a node its own ancestor; the smallest by canonical text, the first book by name.
pub fn broken(rels: &[(&str, usize, &[Val])]) -> Option<String> {
    let d = val::dict();
    let canon = |v: Val| {
        let mut s = String::new();
        d.canon(v, &mut s);
        s
    };
    let more = |n: usize, one: &str, many: &str| match n {
        1 => String::new(),
        2 => format!("; 1 more {one}"),
        m => format!("; {} more {many}", m - 1),
    };
    let all = PROMISES.get()?;
    let mut ps: Vec<&Promise> = all.iter().collect();
    ps.sort_by(|a, b| a.rel.cmp(&b.rel));
    let mut of: Vec<(&Promise, &str, usize, &[Val])> = Vec::new();
    for p in ps {
        let mut books: Vec<(&str, usize, &[Val])> = rels.iter().filter(|(n, a, _)| p.of(n, *a)).copied().collect();
        books.sort_by_key(|(n, _, _)| n.split('[').nth(1).unwrap_or("").trim_end_matches(']').to_string());
        of.extend(books.into_iter().map(|(name, ar, rows)| (p, name, ar, rows)));
    }
    // (each is asked by itself: the largest first, over the threads there are)
    let mut by_size: Vec<usize> = (0..of.len()).collect();
    by_size.sort_by_key(|&i| std::cmp::Reverse(of[i].3.len()));
    let asked = |k: usize| {
        let (p, _, ar, rows) = of[by_size[k]];
        match p.tree {
            _ if rows.is_empty() || ar == 0 => true,
            true => tree_holds(rows) || brk!("tree_check_off" => true; false),
            false => brk!("function_check_off" => true; false) || first_rows(rows, ar, &p.key, |a, b| p.to.iter().all(|&k| a[k] == b[k])).is_some(),
        }
    };
    let held = if of.iter().map(|x| x.3.len()).sum::<usize>() < 1 << 16 { (0..of.len()).map(asked).collect() } else { super::image::threads(of.len(), asked) };
    let mut holds = vec![true; of.len()];
    by_size.iter().zip(held).for_each(|(&i, h)| holds[i] = h);
    for ((p, name, ar, rows), holds) in of.into_iter().zip(holds) {
        let book = name.split('[').nth(1).unwrap_or("").trim_end_matches(']');
        if holds {
            continue;
        }
        let rows: Vec<&[Val]> = rows.chunks(ar).collect();
        let text = |r: &[Val], at: &[usize]| at.iter().map(|i| canon(r[*i])).collect::<Vec<_>>().join(", ");
        if !p.tree {
            let mut by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for r in &rows {
                by.entry(text(r, &p.key)).or_default().insert(text(r, &p.to));
            }
            let bad: Vec<(&String, &BTreeSet<String>)> = by.iter().filter(|(_, v)| v.len() > 1).collect();
            if let Some((k, v)) = bad.first() {
                let v: Vec<&String> = v.iter().collect();
                return Some(format!("program rejected: function {}: key ({k}) has two values in the book {book}: ({}) and ({}){}", p.rel, v[0], v[1], more(bad.len(), "key breaks it too", "keys break it too")));
            }
            continue;
        }
        let mut up: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for r in &rows {
            up.entry(canon(r[1])).or_default().insert(canon(r[0]));
        }
        let two: Vec<(&String, &BTreeSet<String>)> = up.iter().filter(|(_, v)| v.len() > 1).collect();
        if let Some((c, v)) = two.first() {
            let v: Vec<&String> = v.iter().collect();
            return Some(format!("program rejected: tree {}: node ({c}) has two parents in the book {book}: ({}) and ({}){}", p.rel, v[0], v[1], more(two.len(), "child breaks it too", "children break it too")));
        }
        let up: BTreeMap<&String, &String> = up.iter().map(|(c, v)| (c, v.iter().next().unwrap())).collect();
        let mut mark: BTreeMap<&String, u32> = BTreeMap::new();
        let mut cycles: Vec<Vec<&String>> = Vec::new();
        for (stamp, n) in up.keys().enumerate() {
            if mark.contains_key(n) {
                continue;
            }
            let mut path = Vec::new();
            let mut x = Some(*n);
            while let Some(y) = x {
                if mark.contains_key(y) {
                    break;
                }
                mark.insert(y, stamp as u32);
                path.push(y);
                x = up.get(y).copied();
            }
            if let Some(y) = x {
                if mark[y] == stamp as u32 {
                    let at = path.iter().position(|z| *z == y).unwrap();
                    cycles.push(path[at..].to_vec());
                }
            }
        }
        if cycles.is_empty() {
            continue;
        }
        let least = |cy: &Vec<&String>| (*cy.iter().min().unwrap()).clone();
        cycles.sort_by_key(least);
        let cy = &cycles[0];
        let l = least(cy);
        let i = cy.iter().position(|x| **x == l).unwrap();
        let through: Vec<String> = cy[i..].iter().chain(cy[..i].iter()).map(|x| format!("({x})")).collect();
        return Some(format!("program rejected: tree {}: node ({l}) is its own ancestor in the book {book}: through {}{}", p.rel, through.join(", "), more(cycles.len(), "cycle", "cycles")));
    }
    None
}

pub fn wfs_name(rel: &str) -> String {
    rel.replacen('[', "$wfs[", 1)
}

fn book_var(l: &Lit) -> Option<u32> {
    match l.persp.kind() {
        TermK::Var(v) => Some(v),
        _ => None,
    }
}

fn lits<'a>(b: &'a [BodyElem], out: &mut Vec<&'a Lit>) {
    for e in b {
        match e {
            BodyElem::Pos(l) | BodyElem::Neg(l) => out.push(l),
            BodyElem::Agg(a) => lits(&a.body, out),
            BodyElem::Bi { .. } => {}
        }
    }
}

/// A head whose book is a variable no premise's book binds, but a premise's argument of the base facts does: the
/// variable, and the atoms that argument holds.
fn data_books(h: &Heap, c: &crate::reflect::Clause, by: &BTreeMap<(String, usize), Vec<Val>>, declared: &BTreeSet<String>) -> Option<(u32, BTreeSet<String>, bool)> {
    let hv = book_var(&c.head)?;
    let mut ls = Vec::new();
    lits(&c.body, &mut ls);
    if ls.iter().any(|l| book_var(l) == Some(hv)) {
        return None;
    }
    let d = val::dict();
    for b in &c.body {
        let BodyElem::Pos(l) = b else { continue };
        let TermK::Atom(bk) = l.persp.kind() else { continue };
        let Some(i) = l.args.iter().position(|a| matches!(a.kind(), TermK::Var(v) if v == hv)) else { continue };
        let _ = bk;
        if let Some(rows) = by.get(&(rel_name(h.name(l.rel), h.name(bk)), l.args.len())) {
            if !rows.is_empty() {
                return Some((hv, rows.chunks(l.args.len()).filter_map(|r| d.text(r[i]).filter(|_| val::as_int(r[i]).is_none())).collect(), false));
            }
        }
        // a value the evaluation derives: any book the world names, and a value naming none is refused (`$book_missing`)
        return Some((hv, declared.clone(), true));
    }
    None
}

/// How the facts of a world say which books its rules are over: whether a rule is over any book (every one its premises
/// are in), and the relations a book is read off the rows of (`data_books`).
#[derive(Default)]
pub struct Books {
    pub any: bool,
    pub data: BTreeSet<String>,
}

pub fn books_of(e: &crate::engine::Eval) -> Books {
    let (h, mut out) = (&e.h, Books::default());
    for c in e.rules.iter().chain(e.alias_rules()).map(|r| &r.clause) {
        let mut ls = Vec::new();
        lits(&c.body, &mut ls);
        out.any |= ls.iter().copied().chain([&c.head]).any(|l| book_var(l).is_some());
        let Some(hv) = book_var(&c.head) else { continue };
        for l in ls {
            if let (TermK::Atom(b), true) = (l.persp.kind(), l.args.iter().any(|a| matches!(a.kind(), TermK::Var(v) if v == hv))) {
                out.data.insert(rel_name(h.name(l.rel), h.name(b)));
            }
        }
    }
    out
}

struct Conv<'a> {
    h: &'a Heap,
    vars: Vec<u32>,
    fixed: Vec<(u32, Val)>,
    books: Vec<(u32, String)>,
    /// The books of each variable only an aggregate names.
    within: &'a [(u32, Vec<String>)],
}

impl Conv<'_> {
    fn lit(&mut self, l: &Lit) -> Result<RawLit, String> {
        if l.temporal != Temporal::Now {
            return Err("a premise in another tense".into());
        }
        let book = match l.persp.kind() {
            TermK::Atom(b) => self.h.name(b).to_string(),
            TermK::Var(v) => self.books.iter().find(|(x, _)| *x == v).map(|(_, b)| b.clone()).ok_or("a book no premise binds")?,
            _ => return Err("a book that is no name".into()),
        };
        Ok(RawLit { rel: rel_name(self.h.name(l.rel), &book), args: l.args.iter().map(|a| term(self.h, *a, &mut self.vars, &self.fixed)).collect() })
    }

    fn t(&mut self, t: crate::term::Term) -> T {
        term(self.h, t, &mut self.vars, &self.fixed)
    }

    fn body(&mut self, b: &[BodyElem]) -> Result<Vec<RB>, String> {
        let mut out = Vec::new();
        for e in b {
            out.push(match e {
                BodyElem::Pos(l) => RB::Pos(self.lit(l)?),
                BodyElem::Neg(l) => RB::Neg(self.lit(l)?),
                BodyElem::Bi { op, l, r } => RB::Op(self.h.name(*op).to_string(), self.t(*l), self.t(*r)),
                BodyElem::Agg(a) => RB::Agg(self.agg(a)?),
            });
        }
        Ok(out)
    }

    /// An aggregate, its members read in each book of a variable it alone names.
    fn agg(&mut self, a: &crate::reflect::Agg) -> Result<RAgg, String> {
        let books: Vec<(usize, Val)> = a.shared.iter().enumerate().filter_map(|(i, v)| Some((i, self.fixed.iter().find(|x| x.0 == *v)?.1))).collect();
        let mut out = RAgg { op: format!("{:?}", a.op).to_lowercase(), result: self.t(a.result), vals: Vec::new(), keys: Vec::new(), body: Vec::new(), parts: Vec::new(), books };
        let mut ways: Vec<Vec<(u32, String)>> = vec![Vec::new()];
        for v in own_books(a) {
            let bs = self.within.iter().find(|x| x.0 == v).map(|x| x.1.clone()).unwrap_or_default();
            ways = ways.into_iter().flat_map(|w| bs.iter().map(move |b| [w.clone(), vec![(v, b.clone())]].concat())).collect();
        }
        for w in &ways {
            let (books, fixed) = (self.books.len(), self.fixed.len());
            self.fixed.extend(w.iter().map(|(v, b)| (*v, val::dict().atom(b))));
            self.books.extend(w.iter().cloned());
            let (vals, keys): (Vec<T>, Vec<T>) = (a.vals.iter().map(|x| self.t(*x)).collect(), a.keys.iter().map(|x| self.t(*x)).collect());
            out.body.extend(self.body(&a.body)?);
            self.books.truncate(books);
            self.fixed.truncate(fixed);
            (out.vals, out.keys) = (vals.clone(), keys.clone());
            if ways.len() > 1 {
                out.parts.push((vals, keys, out.body.len()));
            }
        }
        Ok(out)
    }
}

/// The variables of an aggregate that name a book of a premise of its own and occur nowhere else in the rule.
fn own_books(a: &crate::reflect::Agg) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for b in &a.body {
        if let Some(v) = (if let BodyElem::Pos(l) = b { book_var(l) } else { None }).filter(|v| brk!("agg_book_split" => false; true) && !a.shared.contains(v) && !out.contains(v)) {
            out.push(v);
        }
    }
    out
}

/// Whether the old engine's session must hold the base facts too: a question walks it (why, whynot, explain, a
/// world that asks the outside). Else the column form's rows are read straight into rows and the session holds
/// only what is written as text: the world is never held twice while it is read.
pub static SESSION_WHOLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A text of the column form (`rofl_parse::COLUMNS`) read into rows by relation, and what of it is text (its
/// comments and lines of clauses) for the session.
fn columns(src: &str, by: &mut BTreeMap<(String, usize), Vec<Val>>, states: &mut States) -> Result<String, String> {
    let d = val::dict();
    let skim = SKIM.load(std::sync::atomic::Ordering::Relaxed);
    let (mut text, mut table, mut terms) = (String::new(), Vec::<Val>::new(), Vec::<(usize, &str)>::new());
    let mut lines = src.lines().enumerate();
    let bad = |n: usize, why: &str| format!("line {}: {why}", n + 1);
    let term = |n: usize, t: &str| -> Result<Val, String> {
        let (k, v) = t.split_at_checked(2).unwrap_or_default();
        Ok(match k {
            "a " => d.atom(v),
            "s " => d.str(&crate::rofl_parse::unescape_col(v)),
            "i " => v.parse::<i64>().ok().filter(|i| crate::term::Term::try_int(*i).is_some()).map(val::int).ok_or_else(|| bad(n, "not an integer term"))?,
            _ => return Err(bad(n, "a term is `a NAME`, `s TEXT` or `i N`")),
        })
    };
    while let Some((n, l)) = lines.next() {
        let mut w = l.split(' ');
        match w.next() {
            Some("T") => {
                let size: usize = w.next().and_then(|x| x.parse().ok()).ok_or_else(|| bad(n, "T takes the number of terms"))?;
                table.clear();
                terms.clear();
                for _ in 0..size {
                    let (n, t) = lines.next().ok_or_else(|| bad(n, "the table ends early"))?;
                    if skim {
                        terms.push((n, t));
                    } else {
                        table.push(term(n, t)?);
                    }
                }
            }
            Some("R") => {
                let (Some(rel), Some(book), Some(arity), Some(rows)) = (w.next(), w.next(), w.next(), w.next()) else { return Err(bad(n, "R takes REL BOOK ARITY ROWS")) };
                let arity: usize = arity.parse().map_err(|_| bad(n, "arity"))?;
                let rows: usize = rows.parse().map_err(|_| bad(n, "rows"))?;
                crate::rofl_parse::cells(arity, rows, src.len()).ok_or_else(|| bad(n, "a block of more rows than the text holds"))?;
                // a relation given facts is `edb(R)`, as a load writes it
                if rows > 0 {
                    by.entry((EDB.to_string(), 1)).or_default().push(d.atom(rel));
                    states.edb.insert(d.atom(rel));
                }
                let name = rel_name(rel, if book == "-" { "main" } else { book });
                // (a world walked in place has its rows in its image: what shapes the program is read all the same)
                if skim && !super::shapes(&name) {
                    by.entry((name, arity)).or_default();
                    for _ in 0..arity {
                        lines.next().ok_or_else(|| bad(n, "the block ends early"))?;
                    }
                    continue;
                }
                if skim && table.len() < terms.len() {
                    table = terms.iter().map(|&(n, t)| term(n, t)).collect::<Result<_, _>>()?;
                }
                // past the memory wall, met as the world is read, its rows go to disk as they are read
                super::eval::walled();
                if crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) {
                    super::spill::dictionary();
                }
                let ent = by.entry((name.clone(), arity)).or_default();
                let at = ent.len();
                states.rows.entry((name, arity)).or_default().push(at..at + rows * arity);
                super::spill::column(|| ent.resize(at + rows * arity, 0));
                for j in 0..arity {
                    let (n, col) = lines.next().ok_or_else(|| bad(n, "the block ends early"))?;
                    let xs = crate::rofl_parse::base36(col, rows).ok_or_else(|| bad(n, "a column holds numbers in base 36"))?;
                    if xs.len() != rows {
                        return Err(bad(n, "a column of another length than its block"));
                    }
                    for (k, x) in xs.into_iter().enumerate() {
                        let k = if j == 0 { brk!("volume_column_shifted" => k.saturating_sub(1); k) } else { k };
                        ent[at + k * arity + j] = *table.get(x).ok_or_else(|| bad(n, "a number past the table"))?;
                    }
                }
            }
            _ => {
                text.push_str(l);
                text.push('\n');
            }
        }
    }
    Ok(text)
}

/// What the file being read states, so far: its rows among those read of each relation, and the relations it gives.
#[derive(Default)]
struct States {
    rows: BTreeMap<(String, usize), Vec<std::ops::Range<usize>>>,
    edb: BTreeSet<Val>,
}

/// The column form's rows are not read, but those that shape the program: a why walks them in the image kept.
pub static SKIM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The relations a world walked in place was given facts of (`resume::given`): its scans answered them once, and are
/// not asked again.
pub static GIVEN_ONCE: std::sync::Mutex<Vec<(String, usize)>> = std::sync::Mutex::new(Vec::new());

/// A ground fact taken out of the rows the column form gave, if it is one of them.
fn take_out(e: &mut crate::engine::Eval, q: &str, by: &mut BTreeMap<(String, usize), Vec<Val>>) -> bool {
    let Ok(l) = e.parse_lit(q) else { return false };
    let h = &e.h;
    let book = match l.persp.kind() {
        TermK::Atom(b) => h.name(b).to_string(),
        _ => return false,
    };
    let mut vars = Vec::new();
    let mut want = Vec::new();
    for a in l.args.iter() {
        match term(h, *a, &mut vars, &[]) {
            T::Const(v) => want.push(v),
            _ => return false,
        }
    }
    let Some(rows) = by.get_mut(&(rel_name(h.name(l.rel), &book), want.len())) else { return false };
    let n = want.len().max(1);
    let before = rows.len();
    *rows = rows.chunks(n).filter(|r| *r != want.as_slice()).flatten().copied().collect();
    rows.len() < before
}

/// What the kernel writes of an evaluation only where a rule or a question reads it, each with its arity.
pub const LEDGERS: [(&str, u16); 9] = [
    ("derived_by", 3), ("asserted_by", 3), ("dominated_by", 3), ("agg_cell", 3), ("agg_member", 4), ("agg_member_prem", 3), ("agg_sealed", 3), ("lattice_member", 4), ("lattice_member_prem", 3),
];

/// The relations this run's question asks (`--asks`), so that a view among them has rows (engine/view.rs).
pub static ASKED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// `tick`: Some(false) keeps only the timeless facts (past a tick's boundary), Some(true) only the tick's own.
/// A session handed in place of files: the next world loaded is its own (`policy`).
pub static GIVEN: std::sync::Mutex<Option<crate::engine::Eval>> = std::sync::Mutex::new(None);

pub fn load(files: &[String], retract: &[String], tick: Option<bool>) -> Result<World, String> {
    // (kept for a round of the same world made again in this process)
    // (a tick's staged facts are a file of their own, never the world given)
    let given = if tick == Some(true) { None } else { GIVEN.lock().unwrap().clone() };
    if let Some(e) = given {
        // (beside it, what a round of it wrote: the answers, the profile)
        let mut s = crate::session::Session::of_eval(e);
        // (a view this run asks has its rules prepared so)
        let asked: Vec<String> = ASKED.lock().unwrap().iter().filter(|n| !s.eval.asked_views.contains(n)).cloned().collect();
        if !asked.is_empty() {
            s.eval.asked_views.extend(asked);
            s.eval.reprepare();
        }
        for f in files {
            let text = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
            s.load(&text, None).map_err(|e| format!("{f}: {}", e.join("; ")))?;
        }
        // (a session's facts in the order they were told: given in one order, as the same facts told otherwise are,
        // so that what is derived first, and so the history of a lattice's cell, is the facts' and not the telling's)
        // (under a wall of steps or rows in the order told, for the wall to cut where it cuts the same texts loaded)
        let walled = s.eval.budget < crate::engine::DEFAULT_BUDGET || s.eval.space < crate::engine::DEFAULT_SPACE;
        // (a world taken on by a session held says itself what its facts were, but those that moved)
        let on = super::GOES_ON.lock().unwrap();
        let again = s.asks_gone().iter().filter_map(|q| again(&mut s, q)).collect();
        let mut w = of_files(s, BTreeMap::new(), again, tick, Vec::new(), on.as_ref())?;
        drop(on);
        for (_, a, rows) in w.facts.iter_mut().filter(|(_, a, _)| *a > 0 && !walled) {
            let mut rs: Vec<&[Val]> = rows.chunks(*a).collect();
            if !rs.is_sorted() {
                rs.sort_unstable();
                *rows = rs.concat();
            }
        }
        return Ok(w);
    }
    let mut s;
    // the column form's rows, read here and not by the session (a tick's own facts are none of them); the file is
    // mapped, so its text is the system's cache and never the heap's
    let mut by: BTreeMap<(String, usize), Vec<Val>> = BTreeMap::new();
    if SKIM.load(std::sync::atomic::Ordering::Relaxed) {
        by.extend(GIVEN_ONCE.lock().unwrap().iter().filter(|g| !super::shapes(&g.0)).map(|g| (g.clone(), Vec::new())));
    }
    let native = !SESSION_WHOLE.load(std::sync::atomic::Ordering::Relaxed) && tick != Some(true);
    // what each text states; of a file that reads as it did when the world was kept, what it stated then, unread
    let mut stated: Vec<(Stated, States)> = Vec::new();
    let kept = files::KEPT.lock().unwrap().clone().filter(|_| native && retract.is_empty() && tick.is_none());
    let find: std::collections::HashMap<&str, usize> = kept.iter().flat_map(|k| k.of.iter().enumerate()).filter(|(_, f)| f.plain).map(|(i, f)| (f.path.as_str(), i)).collect();
    // (by its place, or by its text alone: a scan's answer is told again in files of its own)
    let texts_kept: std::collections::HashMap<u64, usize> = find.values().map(|&i| (kept.as_ref().unwrap().of[i].hash, i)).collect();
    let still: Vec<Option<usize>> = super::image::threads(files.len(), |i| match find.get(files[i].as_str()) {
        Some(&k) => kept.as_ref().unwrap().of[k].still().then_some(k),
        None if texts_kept.is_empty() => None,
        None => std::fs::read(&files[i]).ok().and_then(|t| texts_kept.get(&files::text_hash(&t)).copied()),
    });
    let mut read = |p: &std::path::Path, states: &mut States, hash: &mut u64| -> Result<String, String> {
        let at = |e: &dyn std::fmt::Display| format!("{}: {e}", p.display());
        if native {
            let file = std::fs::File::open(p).map_err(|e| at(&e))?;
            if file.metadata().is_ok_and(|m| m.len() > 0) {
                let map = unsafe { memmap2::Mmap::map(&file) }.map_err(|e| at(&e))?;
                let src = std::str::from_utf8(&map).map_err(|e| at(&e))?;
                *hash = files::text_hash(&map);
                if crate::rofl_parse::is_columns(src) {
                    let text = columns(src, &mut by, states).map_err(|e| at(&e))?;
                    // (what was read before the wall was met goes after it)
                    if crate::engine::DATA_ON_DISK.load(std::sync::atomic::Ordering::Relaxed) {
                        by.values_mut().for_each(super::spill::rows);
                    }
                    return Ok(text);
                }
                return Ok(src.to_string());
            }
        }
        std::fs::read_to_string(p).map_err(|e| at(&e)).inspect(|t| *hash = files::text_hash(t.as_bytes()))
    };
    let mut read = |p: &std::path::Path| -> Result<(String, (Stated, States)), String> {
        let mut st = (Stated { path: p.display().to_string(), stamp: files::stamp(p), ..Default::default() }, States::default());
        let text = read(p, &mut st.1, &mut st.0.hash)?;
        Ok((text, st))
    };
    // a world written as Markdown is read into its rules, after the worlds it reads, as `rofl load` reads it
    let mut names: Vec<String> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    let mut unread: Vec<(String, usize)> = Vec::new();
    for (f, still) in files.iter().zip(still) {
        if let Some(k) = still {
            unread.push((f.clone(), k));
            continue;
        }
        if !f.ends_with(".rofl.md") {
            let (text, st) = read(std::path::Path::new(f))?;
            texts.push(text);
            stated.push(st);
            names.push(f.clone());
            continue;
        }
        for w in crate::md::world_files(std::path::Path::new(f))? {
            let path = match &w {
                crate::md::Source::File(p) | crate::md::Source::Md(p) => p.display().to_string(),
            };
            match w {
                crate::md::Source::File(p) => {
                    let (text, st) = read(&p)?;
                    texts.push(text);
                    stated.push(st);
                }
                crate::md::Source::Md(p) => {
                    let r = crate::md::read_world(&p)?;
                    if let Some(u) = crate::md::unread(&r.report) {
                        eprintln!("{}: {u}", p.display());
                    }
                    let hash = std::fs::read(&p).map_or(0, |t| files::text_hash(&t));
                    stated.push((Stated { path: p.display().to_string(), hash, ..Default::default() }, States::default()));
                    texts.push(r.rofl);
                }
            }
            names.push(path);
        }
    }
    if let Some(k) = kept.as_ref().filter(|_| !unread.is_empty()) {
        for (path, i) in unread {
            let f = &k.of[i];
            let mut st = States { edb: f.edb.iter().copied().collect(), ..Default::default() };
            by.entry((EDB.to_string(), 1)).or_default().extend(f.edb);
            for (n, a, rows) in &f.rows {
                let ent = by.entry((n.clone(), *a)).or_default();
                st.rows.entry((n.clone(), *a)).or_default().push(ent.len()..ent.len() + rows.len());
                ent.extend_from_slice(rows);
            }
            stated.push((Stated { stamp: if path == f.path { f.stamp } else { files::stamp(std::path::Path::new(&path)) }, path, hash: f.hash, plain: true, ticked: f.ticked, kept: Some(i), ..Default::default() }, st));
        }
    }
    let files = &names;
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    // a file refused is left out and said, the rest is the world, as `rofl load` does
    let mut refs: Vec<(usize, &str)> = refs.into_iter().enumerate().collect();
    let loaded;
    loop {
        let mut s1 = crate::session::Session::fresh(i64::MAX);
        s1.eval.asked_views = ASKED.lock().unwrap().clone();
        s1.eval.facts_apart = by.keys().map(|(n, _)| val::book_of(n)).map(|(r, b)| (s1.eval.h.intern(r), s1.eval.h.intern(b))).collect();
        match s1.load_each(&refs.iter().map(|x| x.1).collect::<Vec<_>>(), None) {
            Ok(all) => {
                s = s1;
                loaded = all;
                break;
            }
            Err((i, d)) => {
                // (at the door the run ends, said as `rofl load` says a file refused)
                if DOOR.load(std::sync::atomic::Ordering::Relaxed) {
                    let m = format!("{} refused:\n  {}", files[refs[i].0], crate::session::few(&d, "\n  "));
                    if JSON.load(std::sync::atomic::Ordering::Relaxed) {
                        println!("{}", serde_json::json!({ "ok": false, "error": m, "exit": 2 }));
                    }
                    super::quit(2, m);
                }
                eprintln!("{} refused: {}", files[refs[i].0], crate::session::few(&d, "; "));
                REFUSED.store(true, std::sync::atomic::Ordering::Relaxed);
                refs.remove(i);
            }
        }
    }
    // a world the kernel's evaluation cut as it was loaded (the disk full too: else it spills)
    // is not the world: what mesh derives from it is partial, and said so
    if s.eval.memory_hit() {
        eprintln!("the world was cut at the memory wall as it was loaded: {}", crate::engine::memory_said());
        super::eval::MEM_WALL.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // a fact retracted is a world without it, as `rofl load --retract` must leave it
    let mut asked_no_more = Vec::new();
    let mut not_given = Vec::new();
    for q in retract.iter().filter(|_| brk!("retract_ignored" => false; true)) {
        asked_no_more.extend(again(&mut s, q));
        if !take_out(&mut s.eval, q, &mut by) {
            match s.retract(q) {
                Err(e) if e.starts_with("no such fact") => {
                    let l = s.eval.parse_lit(q).map_err(|e| format!("retract {q}: {e}"))?;
                    let h = &s.eval.h;
                    let book = l.persp.as_atom().map_or("main", |b| h.name(b));
                    not_given.push((format!("{q}: {e}"), rel_name(h.name(l.rel), book), l.args.iter().map(|a| super::wn::val_of(h, *a)).collect()));
                }
                r => {
                    r.map_err(|e| format!("retract {q}: {e}"))?;
                }
            }
        }
    }
    // (a fact taken out, a file refused: the facts are not what the files state)
    let told = retract.is_empty() && tick.is_none() && refs.len() == texts.len();
    let told: Vec<Told> = if !told { Vec::new() } else {
        let mut loaded = loaded.into_iter().zip(&texts);
        stated.into_iter().map(|(mut f, states)| {
            let Some((l, text)) = loaded.next().filter(|_| f.kept.is_none()) else { return Told { file: f, states, facts: Vec::new() } };
            let (h, v) = (&s.eval.h, &s.eval.v);
            f.plain = l.rules.is_empty() && !f.path.ends_with(".md");
            f.text = (!f.plain).then(|| text.as_str().into());
            f.ticked = states.rows.values().flatten().any(|r| !r.is_empty());
            let mut rels: crate::mesh::HashSet<(crate::term::Sym, crate::term::Sym)> = Default::default();
            for &id in &l.facts {
                let r = s.eval.store.rec(id);
                f.ticked |= r.flags() & crate::store::F_TICK != 0;
                rels.insert((r.rel, r.persp));
            }
            let mut states = states;
            f.plain &= !rels.iter().any(|(r, b)| v.is_reserved(*r) || files::says(&rel_name(h.name(*r), h.name(*b)))) && !states.rows.keys().any(|k| files::says(&k.0));
            states.edb.extend(rels.iter().filter(|x| !v.is_reserved(x.0)).map(|x| val::dict().atom(h.name(x.0))));
            Told { file: f, states, facts: l.facts }
        }).collect()
    };
    Ok(World { not_given, ..of_files(s, by, asked_no_more, tick, told, None)? })
}

/// What a world asks names the rules it runs: `q`, one of those taken out, has the world evaluated again, which the
/// kernel's book says.
fn again(s: &mut crate::session::Session, q: &str) -> Option<[crate::term::Term; 2]> {
    let l = s.eval.parse_lit(q).ok()?;
    let h = &mut s.eval.h;
    if !["asks", "explain_request"].contains(&h.name(l.rel)) || !h.is_ground(l.persp) {
        return None;
    }
    let (fact, nil, cons, rt) = (h.intern("$fact"), h.intern("$nil"), h.intern("$cons"), h.intern("retract"));
    let list = l.args.iter().rev().fold(crate::term::Term::atom(nil), |t, a| h.mkf(cons, &[*a, t]));
    let rel = crate::term::Term::atom(l.rel);
    let f = h.mkf(fact, &[rel, l.persp, list]);
    Some([h.mkf(rt, &[f]), crate::term::Term::str(h.intern("asks names the rules the world runs"))])
}

/// A file read: what of it is told already, and the facts the session holds of it.
struct Told {
    file: Stated,
    states: States,
    facts: Vec<crate::store::FactId>,
}

/// A world of a session loaded and not evaluated: its rules and base facts as mesh evaluates them. `by` holds the
/// rows read in column form, `again` the requests to evaluate again it says in the kernel's book.
/// `told` is what each file read states, where that is told; `on` the world held whose facts stand but where they moved.
fn of_files(mut s: crate::session::Session, mut by: BTreeMap<(String, usize), Vec<Val>>, again: Vec<[crate::term::Term; 2]>, tick: Option<bool>, told: Vec<Told>, on: Option<&super::warm::Left>) -> Result<World, String> {
    if let Some(m) = s.eval.judged_refusal() {
        return Err(m);
    }
    // the kernel's policy reads the declarations of the program it judges as its data: none of them is its own
    let own = !s.eval.is_bootstrap();
    let mut dom_refused = Vec::new();
    let dom_rules = if !own { Vec::new() } else {
        let ev = &mut s.eval;
        crate::reflect::decode_dominances(&mut ev.h, &ev.v, &mut ev.store, &mut dom_refused)
    };
    let e = &s.eval;
    let h = &e.h;
    // the base facts, by relation; the column form's are of the tick they are given in, as every fact told
    if tick == Some(false) {
        by.clear();
    }
    let mut ticked = if told.is_empty() { by.values().any(|rows| !rows.is_empty()) } else { told.iter().any(|t| t.file.ticked) };
    let mut vars = Vec::new();
    // (each relation's rows looked up once: a world has millions of facts of a few hundred relations)
    let mut slots: crate::mesh::HashMap<(crate::term::Sym, crate::term::Sym, usize), usize> = Default::default();
    let mut ents: Vec<((String, usize), Vec<Val>)> = Vec::new();
    // (what the change a world held goes on by tells is not read off the session)
    let on = on.filter(|_| tick.is_none());
    if let Some(on) = on {
        ents.extend(on.tells().into_iter().map(|(n, a, rows)| ((n, a), rows)));
    }
    let facts = match on {
        None => e.store.all_facts(),
        Some(on) => {
            let told: std::collections::HashSet<&str> = ents.iter().map(|x| x.0.0.as_str()).collect();
            let who = on.asserted() || e.reads_assertions;
            let groups = e.store.groups().into_iter().filter(|&(r, p)| (who || r != e.v.asserted_by) && !told.contains(rel_name(h.name(r), h.name(p)).as_str()));
            groups.flat_map(|(r, p)| e.store.group(r, p)).collect()
        }
    };
    ents.retain(|x| !x.1.is_empty());
    // where each fact of the session went, for what each file states
    let mut went: crate::mesh::HashMap<crate::store::FactId, (u32, u32)> = Default::default();
    for f in facts {
        let r = e.store.rec(f);
        ticked |= tick.is_none() && r.flags() & crate::store::F_TICK != 0;
        // past a tick's boundary only the timeless facts stay
        if tick.is_some_and(|t| t != (r.flags() & crate::store::F_TICK != 0)) {
            continue;
        }
        let args = e.store.args(f);
        let k = *slots.entry((r.rel, r.persp, args.len())).or_insert_with(|| {
            let key = (rel_name(h.name(r.rel), h.name(r.persp)), args.len());
            let rows = by.remove(&key).unwrap_or_default();
            ents.push((key, rows));
            ents.len() - 1
        });
        let ent = &mut ents[k].1;
        if !told.is_empty() {
            went.insert(f, (k as u32, ent.len() as u32));
        }
        for a in args {
            match term(h, *a, &mut vars, &[]) {
                T::Const(v) => ent.push(v),
                _ => return Err("a base fact with a variable".into()),
            }
        }
    }
    let files = (!told.is_empty()).then(|| {
        let mut files = Files::default();
        let mut at: crate::mesh::HashMap<(String, usize), usize> = Default::default();
        let mut key = |keys: &mut Vec<(String, usize)>, k: &(String, usize)| *at.entry(k.clone()).or_insert_with(|| {
            keys.push(k.clone());
            keys.len() - 1
        });
        for Told { mut file, states, facts } in told {
            file.edb = states.edb.into_iter().collect();
            let mut of: BTreeMap<usize, Vec<std::ops::Range<usize>>> = states.rows.iter().map(|(k, rs)| (key(&mut files.keys, k), rs.clone())).collect();
            let mut runs: BTreeMap<u32, Vec<std::ops::Range<usize>>> = BTreeMap::new();
            for f in facts {
                let Some(&(k, i)) = went.get(&f) else { continue };
                let (i, a) = (i as usize, ents[k as usize].0.1);
                let rs = runs.entry(k).or_default();
                match rs.last_mut() {
                    Some(r) if r.end == i => r.end += a,
                    _ => rs.push(i..i + a),
                }
            }
            for (k, rs) in runs {
                of.entry(key(&mut files.keys, &ents[k as usize].0)).or_default().extend(rs);
            }
            file.rows = of.into_iter().collect();
            files.of.push(file);
        }
        files
    });
    by.extend(ents);
    for row in &again {
        let ent = by.entry(("evaluated_again[$kernel]".to_string(), 2)).or_default();
        for a in row {
            if let T::Const(v) = term(h, *a, &mut vars, &[]) {
                ent.push(v);
            }
        }
    }
    // the books each name is in
    let mut books: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, _) in by.keys() {
        let (n, b) = name.split_once('[').unwrap();
        books.entry(n.to_string()).or_default().insert(b.trim_end_matches(']').to_string());
    }
    for r in e.rules.iter().chain(e.alias_rules()) {
        if let TermK::Atom(b) = r.clause.head.persp.kind() {
            books.entry(h.name(r.clause.head.rel).to_string()).or_default().insert(h.name(b).to_string());
        }
    }
    // the books the world names: of its facts and rules, and those an authority is declared over
    let mut declared: BTreeSet<String> = books.values().flatten().filter(|b| !b.starts_with('$')).cloned().collect();
    if let Some(rows) = by.get(&("authority[main]".to_string(), 2)) {
        declared.extend(rows.chunks(2).filter_map(|r| val::dict().text(r[0])));
    }
    for r in e.rules.iter().chain(e.alias_rules()) {
        if let Some((_, bs, _)) = data_books(h, &r.clause, &by, &declared) {
            books.entry(h.name(r.clause.head.rel).to_string()).or_default().extend(bs);
        }
    }
    // a head whose book is a variable is in every book its premises with that variable are in
    loop {
        let mut grew = false;
        for r in e.rules.iter().chain(e.alias_rules()) {
            let c = &r.clause;
            let Some(hv) = book_var(&c.head) else { continue };
            let mut ls = Vec::new();
            lits(&c.body, &mut ls);
            let mut add: BTreeSet<String> = BTreeSet::new();
            for l in ls.iter().filter(|l| book_var(l) == Some(hv)) {
                if let Some(bs) = books.get(h.name(l.rel)) {
                    add.extend(bs.iter().cloned());
                }
            }
            let ent = books.entry(h.name(c.head.rel).to_string()).or_default();
            for b in add {
                grew |= ent.insert(b);
            }
        }
        if !grew {
            break;
        }
    }
    // a tree declared with its closure: the closure's rules (the edge and the step) are the walk's
    let d = val::dict();
    let text = |v: &Val| d.text(*v).unwrap_or_default();
    let kernel = |n: &'static str| by.iter().filter(move |((x, _), _)| own && x.starts_with(n) && x.ends_with("[$kernel]")).flat_map(|((_, a), rows)| rows.chunks(*a));
    let trees_of: BTreeSet<String> = kernel("structure_decl[").filter(|r| text(&r[2]) == "tree").map(|r| text(&r[0])).collect();
    // the promises a declared function or tree makes, judged over what the evaluation left
    let roles: Vec<(String, i64, String)> = kernel("structure_role[").map(|r| (text(&r[0]), val::as_int(r[1]).unwrap_or(0), text(&r[2]))).collect();
    let promises: Vec<Promise> = kernel("structure_decl[")
        .filter_map(|r| {
            let (rel, n, kind) = (text(&r[0]), val::as_int(r[1])? as usize, text(&r[2]));
            match kind.as_str() {
                "tree" => Some(Promise { rel, key: Vec::new(), to: Vec::new(), tree: true }),
                "function" => {
                    let to: Vec<usize> = (0..n).filter(|i| roles.iter().any(|x| x.0 == rel && x.1 == *i as i64 + 1 && x.2 == "to")).collect();
                    Some(Promise { key: (0..n).filter(|i| !to.contains(i)).collect(), to, rel, tree: false })
                }
                _ => None,
            }
        })
        .collect();
    PROMISES.set(promises);
    // (a closure whose edges a rule concludes from the closure, in the same book, is its rules' to evaluate: no tree is
    // walked first)
    let book_of = |l: &Lit| match l.persp.kind() {
        TermK::Atom(b) => h.name(b),
        _ => "*",
    };
    let mut reads: BTreeMap<(&str, &str), BTreeSet<(&str, &str)>> = BTreeMap::new();
    for r in e.rules.iter().chain(e.alias_rules()) {
        let mut ls = Vec::new();
        lits(&r.clause.body, &mut ls);
        reads.entry((h.name(r.clause.head.rel), book_of(&r.clause.head))).or_default().extend(ls.iter().map(|l| (h.name(l.rel), book_of(l))));
    }
    let meets = |a: &str, b: &str| a == b || a == "*" || b == "*";
    let rests_on = |from: (&str, &str), on: (&str, &str)| {
        let (mut seen, mut todo) = (BTreeSet::new(), vec![from]);
        while let Some((x, xb)) = todo.pop() {
            for (&(hn, hb), ys) in reads.range((x, "")..).take_while(|((n, _), _)| *n == x) {
                if hn != x || !meets(hb, xb) {
                    continue;
                }
                for &(y, yb) in ys {
                    if y == on.0 && meets(yb, on.1) {
                        return true;
                    }
                    if seen.insert((y, yb)) {
                        todo.push((y, yb));
                    }
                }
            }
        }
        false
    };
    let walked: BTreeMap<String, String> = kernel("structure_closure[")
        .filter(|r| trees_of.contains(&text(&r[0])) && !books.get(&text(&r[1])).into_iter().flatten().any(|b| rests_on((&text(&r[0]), b), (&text(&r[1]), b))))
        .map(|r| (text(&r[1]), text(&r[0])))
        .collect();
    // the closure's two rules by their ids, which a why names: the edge and the step
    let mut ids: BTreeMap<&str, (String, String)> = BTreeMap::new();
    for r in &e.rules {
        let c = &r.clause;
        if let Some(e) = walked.get_key_value(h.name(c.head.rel)).map(|x| ids.entry(x.0.as_str()).or_default()) {
            let id = h.name(r.id).to_string();
            if c.body.len() == 1 { e.0 = id } else { e.1 = id }
        }
    }
    let mut trees = Vec::new();
    for (c, t) in &walked {
        let (edge, step) = ids.get(c.as_str()).cloned().unwrap_or_default();
        for b in books.get(c).into_iter().flatten() {
            trees.push((rel_name(c, b), rel_name(t, b), edge.clone(), step.clone()));
        }
    }
    let mut rules = Vec::new();
    let mut unsafe_rules: Vec<RRule> = Vec::new();
    let mut skipped = 0;
    let mut refused = Vec::new();
    let mut lattices = Vec::new();
    let wfs = by.get(&("semantics[main]".to_string(), 1)).is_some_and(|rows| rows.iter().any(|v| text(v) == "well_founded"));
    if wfs {
        const COMPOSE: &str = "evaluate the well-founded world below and feed its true and unknown rows to a stratified world that aggregates them (rofl load --below)";
        let not_wf = |what: String, reason: &str| Err(format!("program rejected: {what} is not evaluated under well_founded semantics: {reason}; {COMPOSE}"));
        if let Some(t) = kernel("tag_decl[").map(|r| format!("{} ({})", text(&r[0]), text(&r[2]))).min().filter(|_| brk!("wfs_admits_tag" => false; true)) {
            return not_wf(format!("tag {t}"), "a tag is a cell, and a cell merged under an assumption holds a value no model may have");
        }
        if let Some(t) = kernel("dominance[").map(|r| text(&r[1])).min().filter(|_| brk!("wfs_admits_subsumption" => false; true)) {
            return not_wf(format!("subsumption {t}"), "a value dominated under an assumption is dropped for a fact no model may have");
        }
        if let Some(t) = kernel("lattice_decl[").filter(|r| val::as_int(r[1]).unwrap_or(0) > 0).map(|r| text(&r[0])).min().filter(|_| brk!("wfs_admits_lattice" => false; true)) {
            return not_wf(format!("lattice {t}"), "a cell improved under an assumption holds a value no model may have");
        }
        for r in &e.rules {
            if let Some(a) = r.clause.body.iter().find_map(|b| if let BodyElem::Agg(a) = b { Some(a) } else { None }).filter(|a| brk!("wfs_admits_body_aggregate" => format!("{:?}", a.op) == "AtLeast", "wfs_admits_threshold" => format!("{:?}", a.op) != "AtLeast"; { let _ = a; true })) {
                let op = match format!("{:?}", a.op).to_lowercase().as_str() {
                    "atleast" => "at_least".to_string(),
                    o => o.to_string(),
                };
                return Err(format!(
                    "program rejected: {op} is not evaluated under well_founded semantics (rule {}): a cell sealed under an assumption counts facts that may not hold; {COMPOSE}",
                    h.name(r.id)
                ));
            }
        }
        let demanded: BTreeSet<&str> = e.rules.iter().filter(|r| !r.safe).map(|r| h.name(r.clause.head.rel)).collect();
        if !demanded.is_empty() {
            return Err(format!("program rejected: the alternating fixpoint cannot assume a demand-backed relation ({})", demanded.into_iter().collect::<Vec<_>>().join(", ")));
        }
    }
    refused.extend(dom_refused);
    let mut doms = Vec::new();
    for dr in &dom_rules {
        for b in books.get(h.name(dr.rel)).into_iter().flatten() {
            let mut cv = Conv { h, vars: Vec::new(), fixed: Vec::new(), books: Vec::new(), within: &[] };
            let (lo, hi) = (cv.lit(&dr.lo), cv.lit(&dr.hi));
            let body = cv.body(&dr.body);
            match (lo, hi, body) {
                (Ok(lo), Ok(hi), Ok(body)) if body.iter().all(|x| !matches!(x, RB::Agg(..))) => {
                    doms.push(crate::mesh::plan::Dom { id: h.name(dr.id).to_string(), rel: rel_name(h.name(dr.rel), b), key: dr.keylen, lo: lo.args, hi: hi.args, body, nvars: cv.vars.len() })
                }
                _ => refused.push(format!("not built yet, a dominance whose body aggregates: {}", dr.canon)),
            }
        }
    }
    let mut widen_decl: Vec<(String, u64)> = Vec::new();
    let mut widens: Vec<(String, u64)> = Vec::new();
    for r in kernel("lattice_widen[") {
        widen_decl.push((text(&r[0]), val::as_int(r[1]).unwrap_or(0) as u64));
    }
    for r in kernel("lattice_decl[") {
        let (n, a, op) = (text(&r[0]), val::as_int(r[1]).unwrap_or(0) as usize, text(&r[2]));
        if a == 0 {
            continue;
        }
        if !["min", "max", "or", "and", "union", "hull", "bitor"].contains(&op.as_str()) {
            refused.push(format!("not built yet, the join lattice {op}: {n}"));
            continue;
        }
        for b in books.get(&n).into_iter().flatten() {
            lattices.push((rel_name(&n, b), a, op.clone()));
            if let Some((_, w)) = widen_decl.iter().find(|x| x.0 == n) {
                widens.push((rel_name(&n, b), *w));
            }
        }
    }
    // a relation reading one answered on demand is answered on demand too, unless every answer it gives is ground
    let on_demand = e.demand_relations();
    let plain_demand = crate::mesh::knob("MESH_DEMAND_PLAIN");
    let demand_names: BTreeSet<&str> = on_demand.iter().filter(|r| !e.demand.of(**r).closed).map(|r| h.name(*r)).collect();
    // an alias the current engine reads from its source where no witness is kept: its rule, kept aside, is a rule here
    struct Of<'a> {
        id: crate::term::Sym,
        clause: &'a crate::reflect::Clause,
        canon: &'a str,
        safe: bool,
    }
    let all: Vec<Of> = e.rules.iter().map(|r| Of { id: r.id, clause: &r.clause, canon: &r.canon, safe: r.safe }).chain(e.alias_rules().iter().map(|r| Of { id: r.id, clause: &r.clause, canon: &r.canon, safe: true })).collect();
    for r in &all {
        let c = r.clause;
        if walked.contains_key(h.name(c.head.rel)) {
            continue;
        }
        let safe = r.safe && !(plain_demand.is_none() && on_demand.contains(&c.head.rel) && !e.demand.of(c.head.rel).closed && c.head.temporal != Temporal::Next);
        // a rule no premise range-restricts is answered on demand: kept apart, asked by its callers below
        // a book named by a variable nothing written before it bound ranges over the books of the data, not the kernel's
        let mut bound: Vec<u32> = book_var(&c.head).into_iter().collect();
        let mut unbound_books: Vec<u32> = Vec::new();
        for b in &c.body {
            match b {
                BodyElem::Pos(l) | BodyElem::Neg(l) => {
                    if let Some(v) = book_var(l).filter(|v| !bound.contains(v)) {
                        unbound_books.push(v);
                    }
                    if matches!(b, BodyElem::Pos(_)) {
                        bound.extend(l.args.iter().filter_map(|a| if let TermK::Var(v) = a.kind() { Some(v) } else { None }));
                    }
                }
                BodyElem::Bi { l, r, .. } => bound.extend([*l, *r].iter().filter_map(|a| if let TermK::Var(v) = a.kind() { Some(v) } else { None })),
                BodyElem::Agg(_) => {}
            }
        }
        // a book named by a variable: one copy of the rule for each book of the literal's name
        let mut ls = Vec::new();
        lits(&c.body, &mut ls);
        let from_data = data_books(h, c, &by, &declared);
        let guard = from_data.as_ref().filter(|x| x.2).map(|x| x.0);
        let mut choices: Vec<Vec<(u32, String)>> = match from_data {
            Some((v, bs, _)) => bs.into_iter().map(|b| vec![(v, b)]).collect(),
            None => vec![Vec::new()],
        };
        // (one only an aggregate names ranges inside it: the members of every book are of one cell)
        let within: Vec<(u32, Vec<String>)> = c.body.iter().filter_map(|b| if let BodyElem::Agg(a) = b { Some(a) } else { None }).flat_map(|a| own_books(a).into_iter().map(|v| {
            let set = a.body.iter().filter_map(|b| if let BodyElem::Pos(l) = b { Some(l) } else { None }).filter(|l| book_var(l) == Some(v)).map(|l| books.get(h.name(l.rel)).cloned().unwrap_or_default()).min_by_key(|s| s.len()).unwrap_or_default();
            let mut bs: Vec<String> = set.into_iter().filter(|b| !b.starts_with('$')).collect();
            if bs.is_empty() {
                bs.push("main".into());
            }
            (v, bs)
        })).collect();
        for l in ls.iter().copied() {
            let Some(v) = book_var(l).filter(|v| !within.iter().any(|w| w.0 == *v)) else { continue };
            if choices.is_empty() {
                break;
            }
            if choices[0].iter().any(|(x, _)| *x == v) {
                continue;
            }
            let pos: Vec<&Lit> = c.body.iter().filter_map(|b| if let BodyElem::Pos(x) = b { Some(x) } else { None }).filter(|x| book_var(x) == Some(v)).collect();
            let of = |x: &Lit| books.get(h.name(x.rel)).cloned().unwrap_or_default();
            let set = pos.iter().map(|x| of(x)).min_by_key(|s| s.len()).unwrap_or_else(|| of(l));
            let bs: Vec<String> = set.into_iter().filter(|b| !(unbound_books.contains(&v) && b.starts_with('$'))).collect();
            choices = choices.into_iter().flat_map(|c| bs.iter().map(move |b| [c.clone(), vec![(v, b.clone())]].concat())).collect();
        }
        // the head's book a derived value names: one the world does not name is refused, not dropped
        if let Some(v) = guard {
            let others: Vec<(u32, String)> = choices.first().map(|c| c.iter().filter(|x| x.0 != v).cloned().collect()).unwrap_or_default();
            let fixed = others.iter().map(|(x, b)| (*x, val::dict().atom(b))).collect();
            let mut cv = Conv { h, vars: Vec::new(), fixed, books: others, within: &within };
            if let Ok(mut body) = cv.body(&c.body) {
                if let Some(i) = cv.vars.iter().position(|x| *x == v) {
                    body.extend(declared.iter().map(|b| RB::Op("!=".into(), T::Var(i as u16), T::Const(val::dict().atom(b)))));
                    let head = RawLit { rel: "$book_missing[$kernel]".into(), args: vec![T::Var(i as u16)] };
                    rules.push(RRule { text: format!("{} names its head's book", h.name(r.id)), head, body, nvars: cv.vars.len(), names: cv.vars.iter().map(|v| h.name(*v).to_string()).collect(), added: 0 });
                }
            }
        }
        for books_of in choices {
            let fixed = books_of.iter().map(|(v, b)| (*v, val::dict().atom(b))).collect();
            let mut cv = Conv { h, vars: Vec::new(), fixed, books: books_of, within: &within };
            let text = format!("{} {}", h.name(r.id), r.canon);
            let rule = (|| -> Result<RRule, String> {
                // a conclusion of the next tick goes to a relation of its own, staged for it
                let mut hl = c.head.clone();
                hl.temporal = Temporal::Now;
                let mut head = cv.lit(&hl)?;
                if c.head.temporal == Temporal::Next {
                    head.rel = head.rel.replacen('[', "@next[", 1);
                }
                let body = cv.body(&c.body)?;
                Ok(RRule { text: text.clone(), head, body, nvars: cv.vars.len(), names: cv.vars.iter().map(|v| h.name(*v).to_string()).collect(), added: 0 })
            })();
            match rule {
                // a range-restricted rule of a relation answered on demand fires on the facts its calls made, too
                Ok(x) if !safe && r.safe => {
                    unsafe_rules.push(x.clone());
                    // only on facts: an open answer it reads holds for any value, and is none
                    let mut x = x;
                    let mut vs = Vec::new();
                    for b in &x.body {
                        if let RB::Pos(l) = b {
                            if demand_names.contains(l.rel.split('[').next().unwrap_or("")) {
                                l.args.iter().for_each(|t| t.vars(&mut vs));
                            }
                        }
                    }
                    vs.sort();
                    vs.dedup();
                    x.added = vs.len();
                    x.body.extend(vs.into_iter().map(|v| RB::Op("!=".into(), T::Var(v), T::Const(crate::mesh::eval::any()))));
                    rules.push(x);
                }
                Ok(x) if !safe => unsafe_rules.push(x),
                Ok(x) => rules.push(x),
                Err(_) if !safe => skipped += 1,
                Err(e) => refused.push(format!("{e}: rule {text}")),
            }
        }
    }
    let mut on_demand: BTreeMap<(String, usize), Vec<String>> = BTreeMap::new();
    for r in &unsafe_rules {
        rb_rels(&r.body, on_demand.entry((r.head.rel.clone(), r.head.args.len())).or_default());
    }
    demand(&mut rules, unsafe_rules, &trees.iter().map(|t| t.1.clone()).collect::<Vec<_>>());
    let decls: Vec<(String, String)> = kernel("tag_decl[").map(|r| (text(&r[0]), text(&r[2]))).collect();
    if let Err(e) = tags(&mut rules, &decls, &books, &mut lattices) {
        refused.push(e);
    }
    if !refused.is_empty() {
        return Err(refused.join("\n"));
    }
    let wfs = wfs.then(|| {
        // the strata are not computed under well_founded semantics, as the current engine says
        rules.retain(|r| !r.head.rel.starts_with("stratum["));
        let mut w = Wfs { derived: rules.iter().map(|r| r.head.rel.clone()).chain(trees.iter().map(|t| t.0.clone())).collect(), ..Default::default() };
        for r in rules.iter_mut() {
            for b in r.body.iter_mut() {
                if let RB::Neg(l) = b {
                    if w.derived.contains(&l.rel) {
                        w.negated.insert(l.rel.clone(), l.args.len());
                        l.rel = wfs_name(&l.rel);
                    }
                }
            }
        }
        let mut reads: BTreeSet<String> = BTreeSet::new();
        loop {
            let mut grew = false;
            for r in rules.iter() {
                let hit = r.body.iter().any(|b| match b {
                    RB::Pos(l) | RB::Neg(l) => l.rel.starts_with("unknown[") || reads.contains(&l.rel) || reads.contains(&l.rel.replacen("$wfs[", "[", 1)),
                    _ => false,
                });
                if hit && w.cone.insert(r.text.clone()) {
                    reads.insert(r.head.rel.clone());
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        w
    });
    let lemmas = s.eval.cut_stage().map_or_else(BTreeSet::new, |st| st.heads.iter().map(|r| s.eval.h.name(*r).to_string()).collect());
    // the kernel writes shrugs where a rule reads them: a base relation, whatever it holds
    let reads_shrug = rules.iter().any(|r| r.reads(&|n| n.starts_with("shrug[")));
    let reads_unknown = rules.iter().any(|r| r.body.iter().any(|b| rb_reads(b, "unknown[")));
    if reads_unknown {
        let row = vec![val::dict().atom("unknown")];
        let ent = by.entry(("edb[main]".to_string(), 1)).or_default();
        if !ent.chunks(1).any(|r| r == row.as_slice()) {
            ent.extend(row);
            // a fact the kernel gives, as the current engine holds it
            let _ = s.assert("edb(unknown).");
        }
    }
    if reads_shrug {
        let row = vec![val::dict().atom("shrug")];
        let ent = by.entry(("edb[main]".to_string(), 1)).or_default();
        if !ent.chunks(1).any(|r| r == row.as_slice()) {
            ent.extend(row);
            // a fact the kernel gives, as the current engine holds it
            let _ = s.assert("edb(shrug).");
        }
    }
    // (what a tick staged into a lattice is read: the session holds what its cells close on)
    s.eval.staged_to_cells();
    Ok(World { rules, facts: by.into_iter().map(|((n, a), rows)| (n, a, rows)).collect(), skipped, trees, lattices, session: s, lemmas, wfs, doms, widens, on_demand, ticked, not_given: Vec::new(), files })
}

/// THE RULES ANSWERED ON DEMAND, as magic sets: a rule no premise range-restricts holds for the calls its readers make.
/// A reader's literal with the positions its premises before it bind is a call, `$call<mask>|<rel>(those)`, concluded
/// from those premises; the rule, with the call as its first premise, answers it. A call that leaves a head variable
/// unbound cannot be answered so, and the rule is left out for it.
fn demand(rules: &mut Vec<RRule>, unsafe_rules: Vec<RRule>, walked: &[String]) {
    if unsafe_rules.is_empty() {
        return;
    }
    let on_demand: BTreeSet<String> = unsafe_rules.iter().map(|r| r.head.rel.clone()).collect();
    // a call names the positions it binds and those it asks equal (`p(X, X)`): `$call<mask>[=i.j]*|<rel>`
    let call_name = |rel: &str, mask: u64, eqs: &[(usize, usize)]| format!("$call{mask:x}{}|{rel}", eqs.iter().map(|(i, j)| format!("={i}.{j}")).collect::<String>());
    // the positions of a relation on demand its rules need bound: not bound by their own premises, and read by a
    // test, a negation or an aggregate, or passed to a position a call needs (a value only passed through needs none)
    let mut needed: BTreeMap<String, u64> = BTreeMap::new();
    loop {
        let mut grew = false;
        for u in &unsafe_rules {
            let own: Vec<RB> = u.body.iter().filter(|b| !matches!(b, RB::Pos(l) if on_demand.contains(&l.rel))).cloned().collect();
            let ground = bound_by(&own, Vec::new());
            let mut read = Vec::new();
            for b in &u.body {
                match b {
                    RB::Op(_, l, r) => {
                        l.vars(&mut read);
                        r.vars(&mut read);
                    }
                    RB::Neg(l) => l.args.iter().for_each(|t| t.vars(&mut read)),
                    RB::Agg(_) => crate::mesh::plan::rb_vars(b, &mut read),
                    RB::Pos(l) => {
                        let m = needed.get(&l.rel).copied().unwrap_or(0);
                        l.args.iter().enumerate().filter(|(i, _)| m & (1 << i) != 0).for_each(|(_, t)| t.vars(&mut read));
                    }
                }
            }
            let mut m = needed.get(&u.head.rel).copied().unwrap_or(0);
            for (i, t) in u.head.args.iter().enumerate() {
                let mut vs = Vec::new();
                t.vars(&mut vs);
                if vs.iter().any(|v| !ground.contains(v) && read.contains(v)) {
                    m |= 1 << i;
                }
            }
            if needed.get(&u.head.rel).copied().unwrap_or(0) != m {
                needed.insert(u.head.rel.clone(), m);
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    // the calls each rule makes, given what is bound as it starts: a call waits for the premises written after it that
    // bind a position it needs
    // (an aggregate's body calls as the rule's own does, with what the rule bound before it: a count of what is on
    // demand asks it, though no other premise of the rule does)
    #[allow(clippy::too_many_arguments)]
    fn walk(body: &[RB], mut bound: Vec<u16>, mut before: Vec<RB>, r: &RRule, on_demand: &BTreeSet<String>, needed: &BTreeMap<String, u64>, call_name: &dyn Fn(&str, u64, &[(usize, usize)]) -> String, out: &mut Vec<RRule>) {
        use crate::mesh::plan::pos_binds;
        for (k, b) in body.iter().enumerate() {
            if let RB::Agg(a) = b {
                a.each().iter().for_each(|p| walk(&p.body, bound.clone(), before.clone(), r, on_demand, needed, call_name, out));
            }
            if let RB::Pos(l) | RB::Neg(l) = b {
                if on_demand.contains(&l.rel) {
                    let mut bound = bound.clone();
                    let mut before = before.clone();
                    let need = needed.get(&l.rel).copied().unwrap_or(0);
                    for (_, t) in l.args.iter().enumerate().filter(|(i, _)| need & (1 << i) != 0) {
                        let mut vs = Vec::new();
                        t.vars(&mut vs);
                        for v in vs {
                            if bound.contains(&v) {
                                continue;
                            }
                            if let Some(c) = body[k + 1..].iter().find(|c| matches!(c, RB::Pos(m) if !on_demand.contains(&m.rel) && m.args.iter().any(|t| { let mut ws = Vec::new(); t.vars(&mut ws); ws.contains(&v) }))) {
                                pos_binds(c, &mut bound);
                                before.push(c.clone());
                            }
                        }
                    }
                    let mut mask = 0u64;
                    let mut args = Vec::new();
                    let mut eqs = Vec::new();
                    for (i, t) in l.args.iter().enumerate() {
                        let mut vs = Vec::new();
                        t.vars(&mut vs);
                        if vs.iter().all(|v| bound.contains(v)) {
                            mask |= 1 << i;
                            args.push(t.clone());
                        } else if let T::Var(v) = t {
                            if let Some(j) = l.args[..i].iter().position(|u| matches!(u, T::Var(w) if w == v)) {
                                eqs.push((i, j));
                            }
                        }
                    }
                    let name = call_name(&l.rel, mask, &eqs);
                    out.push(RRule { text: format!("{} of {}", name, r.text), head: RawLit { rel: name, args }, body: before.clone(), nvars: r.nvars, names: r.names.clone(), added: 0 });
                }
            }
            if matches!(b, RB::Pos(_) | RB::Op(..)) {
                pos_binds(b, &mut bound);
                before.push(b.clone());
            }
        }
    }
    let calls_of = |r: &RRule, bound0: &[u16], pre: Option<RB>| -> Vec<RRule> {
        let mut out = Vec::new();
        walk(&r.body, bound0.to_vec(), pre.into_iter().collect(), r, &on_demand, &needed, &call_name, &mut out);
        out
    };
    let mut todo: Vec<RRule> = rules.iter().flat_map(|r| calls_of(r, &[], None)).collect();
    // a tree walked reads its edges whole: asked with nothing bound
    for t in walked.iter().filter(|t| on_demand.contains(*t)) {
        let name = call_name(t, 0, &[]);
        todo.push(RRule { text: format!("{name} of the walk"), head: RawLit { rel: name, args: Vec::new() }, body: Vec::new(), nvars: 0, names: Vec::new(), added: 0 });
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut made: Vec<RRule> = Vec::new();
    let mut answered: BTreeSet<(String, String)> = BTreeSet::new();
    while let Some(c) = todo.pop() {
        // one call rule for each body it is made from: the same reader under another call, or in another book,
        // asks other values
        if !seen.insert(format!("{}|{}|{:?}", c.head.rel, c.text, c.body)) {
            continue;
        }
        let (name, mask) = (c.head.rel.clone(), c.head.args.len());
        let _ = mask;
        let (m, rel) = name.trim_start_matches("$call").split_once('|').unwrap();
        let mut parts = m.split('=');
        let mask = u64::from_str_radix(parts.next().unwrap(), 16).unwrap();
        let eqs: Vec<(usize, usize)> = parts.map(|e| e.split_once('.').map(|(i, j)| (i.parse().unwrap(), j.parse().unwrap())).unwrap()).collect();
        made.push(c);
        // each rule of the relation, asked with those positions bound
        for u in unsafe_rules.iter().filter(|u| u.head.rel == rel) {
            if !answered.insert((name.clone(), u.text.clone())) {
                continue;
            }
            let args: Vec<T> = u.head.args.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, t)| t.clone()).collect();
            let mut bound = Vec::new();
            args.iter().for_each(|t| t.vars(&mut bound));
            let call = RB::Pos(RawLit { rel: name.clone(), args });
            let mut body = vec![call.clone()];
            body.extend(u.body.iter().cloned());
            let answered_rule = RRule { text: u.text.clone(), head: u.head.clone(), body, nvars: u.nvars, names: u.names.clone(), added: 0 };
            // a negation still unsafe under this call: left out for it
            let mut all = bound_by(&answered_rule.body, bound.clone());
            let mut need = Vec::new();
            for b in &u.body {
                if let RB::Neg(l) = b {
                    l.args.iter().for_each(|t| t.vars(&mut need));
                }
            }
            let free = |v: &u16| all.contains(v) || u.names.get(*v as usize).is_some_and(|n| n.starts_with('_'));
            if !need.iter().all(free) {
                continue;
            }
            // the positions the call asks equal are equal in the answer: bound by one another where one is
            let mut answered_rule = answered_rule;
            let mut eqs: Vec<(T, T)> = eqs.iter().map(|&(i, j)| (u.head.args[i].clone(), u.head.args[j].clone())).filter(|(a, b)| a != b).collect();
            let known = |t: &T, all: &[u16]| {
                let mut vs = Vec::new();
                t.vars(&mut vs);
                vs.iter().all(|v| all.contains(v))
            };
            while let Some(k) = eqs.iter().position(|(a, b)| known(a, &all) || known(b, &all)) {
                let (a, b) = eqs.remove(k);
                a.vars(&mut all);
                b.vars(&mut all);
                answered_rule.body.push(RB::Op("=".into(), a, b));
            }
            // a head variable the call and the body leave unbound is open: the answer holds for any value there
            let mut open: Vec<u16> = Vec::new();
            u.head.args.iter().for_each(|t| t.vars(&mut open));
            open.retain(|v| !all.contains(v));
            open.sort();
            open.dedup();
            // an open place inside a term of the head has no instance a reader can take: left out for this call
            let mut nested = Vec::new();
            u.head.args.iter().filter(|t| !matches!(t, T::Var(_))).for_each(|t| t.vars(&mut nested));
            if open.iter().any(|v| nested.contains(v)) {
                continue;
            }
            for v in open {
                answered_rule.body.push(RB::Op("=".into(), T::Var(v), T::Const(crate::mesh::eval::any())));
            }
            answered_rule.body.extend(eqs.into_iter().map(|(a, b)| RB::Op("=".into(), a, b)));
            answered_rule.added = answered_rule.body.len() - u.body.len() - 1;
            todo.extend(calls_of(u, &bound, Some(call)));
            rules.push(answered_rule);
        }
    }
    rules.extend(made);
}

fn rb_reads(b: &RB, prefix: &str) -> bool {
    match b {
        RB::Pos(l) | RB::Neg(l) => l.rel.starts_with(prefix),
        RB::Agg(a) => a.body.iter().any(|x| rb_reads(x, prefix)),
        RB::Op(..) => false,
    }
}

/// The variables a body binds, given those bound as it starts: a test binds a side only once the other is known.
fn bound_by(body: &[RB], mut all: Vec<u16>) -> Vec<u16> {
    let known = |t: &T, all: &[u16]| {
        let mut vs = Vec::new();
        t.vars(&mut vs);
        vs.iter().all(|v| all.contains(v))
    };
    loop {
        let n = all.len();
        for b in body {
            match b {
                RB::Pos(_) | RB::Agg(_) => crate::mesh::plan::pos_binds(b, &mut all),
                RB::Op(op, l, r) if (op == "is" || op == "in") && known(r, &all) => l.vars(&mut all),
                RB::Op(op, l, r) if op == "=" && known(r, &all) => l.vars(&mut all),
                RB::Op(op, l, r) if op == "=" && known(l, &all) => r.vars(&mut all),
                _ => {}
            }
        }
        all.sort();
        all.dedup();
        if all.len() == n {
            return all;
        }
    }
}

/// THE TAGS, as the current engine has lowered them (`tag::lower`, before its rules reach here): each rule into a tag
/// multiplies its tags by its semiring's function of `is`, a counting tag sums the derivations of `p@count`. An
/// idempotent tag is then the order lattice of its sum; counting is refused inside its own recursion.
fn tags(rules: &mut [RRule], decls: &[(String, String)], books: &BTreeMap<String, BTreeSet<String>>, lattices: &mut Vec<(String, usize, String)>) -> Result<(), String> {
    // an idempotent tag is the order lattice of its sum; counting is refused inside its own recursion
    for (name, a) in decls {
        for b in books.get(name).into_iter().flatten() {
            let rel = rel_name(name, b);
            // (one only a tick stages into folds as any other)
            let next = rel.replacen('[', "@next[", 1);
            let Some(ar) = rules.iter().find(|r| r.head.rel == rel || r.head.rel == next).map(|r| r.head.args.len()) else { continue };
            if ar == 0 {
                return Err(format!("program rejected: tag_decl({name}, 0, {a}) declares nothing: a tag needs its last argument"));
            }
            if matches!(a.as_str(), "tropical" | "viterbi" | "trust") {
                crate::mesh::why::TAGS.lock().unwrap().insert(rel.clone(), a.clone());
            }
            match a.as_str() {
                "tropical" => lattices.push((rel, ar, brk!("tropical_max" => "max"; "min").into())),
                "viterbi" | "trust" => lattices.push((rel, ar, "max".into())),
                _ => {
                    let c = rel.replacen('[', "@count[", 1);
                    let mut reach: BTreeSet<String> = BTreeSet::new();
                    let mut todo = vec![c.clone()];
                    while let Some(x) = todo.pop() {
                        for r in rules.iter().filter(|r| r.head.rel == x) {
                            let mut ls = Vec::new();
                            for b in &r.body {
                                match b {
                                    RB::Pos(l) | RB::Neg(l) => ls.push(l.rel.clone()),
                                    RB::Agg(g) => g.body.iter().for_each(|b| if let RB::Pos(l) | RB::Neg(l) = b { ls.push(l.rel.clone()) }),
                                    _ => {}
                                }
                            }
                            for l in ls {
                                if (l == rel || l == c) && brk!("counting_recursion_admitted" => false; true) {
                                    return Err(format!("program rejected: tag {name} ({a}) is inside its own recursion: the counting semiring is not p-stable, so a derivation count through a recursion need not settle"));
                                }
                                if reach.insert(l.clone()) {
                                    todo.push(l);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
