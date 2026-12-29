//! An empty answer that could not have been anything else: the question, or every rule that could answer it, reads a
//! relation nothing concludes, no fact has and nothing declares, or reads it by a number of arguments or in a book it
//! does not have. Read from the files' text, before a world is evaluated and after an answer came empty.

use rofl::rofl_parse::{self as rp, Book, Clause, Elem, Lit};
use rofl::term::Heap;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// The books and the numbers of arguments a relation is found with; a book or a count not known fits every one.
type Forms = BTreeSet<(Option<String>, Option<usize>)>;

struct Rule { file: usize, clause: Clause }

#[derive(Default)]
struct World {
    h: Heap,
    rules: Vec<Rule>,
    heads: HashMap<String, Vec<usize>>,
    facts: BTreeMap<String, Forms>,
    declared: HashSet<String>,
    /// files of facts alone, not read clause by clause
    data: Vec<String>,
}

/// A literal as it is looked for: a bare question asks every book, a bare premise reads `main`.
#[derive(Clone)]
struct Want { name: String, book: Option<String>, n: usize }

fn fits(w: &Want, book: Option<&str>, n: Option<usize>) -> bool {
    n.is_none_or(|n| n == w.n) && (book.is_none() || w.book.is_none() || book == w.book.as_deref())
}

impl World {
    /// None where what the world holds is not all in its files: a scan or an adapter brings the rest.
    fn read(files: &[(String, String)]) -> Option<World> {
        let mut w = World::default();
        for (i, (_, text)) in files.iter().enumerate() {
            if rp::is_columns(text) || !(text.contains(":-") || text.contains("edb(")) {
                let asks = |l: &str| ["scan_request(", "permit(", "want "].iter().any(|w| l.starts_with(w));
                if text.lines().any(asks) { return None; }
                w.data.push(text.clone());
                continue;
            }
            for c in rp::parse(&mut w.h, text).ok()? {
                let name = w.h.name(c.head.rel).to_string();
                if c.want || name == "scan_request" || name == "permit" { return None; }
                if name == "edb" {
                    if let Some(a) = c.head.args.first().and_then(|a| a.as_atom()) { w.declared.insert(w.h.name(a).to_string()); }
                }
                if let Some(st) = &c.structure {
                    if let Some(cl) = st.closure { w.declared.insert(w.h.name(cl).to_string()); }
                }
                if c.structure.is_some() || c.lattice.is_some() || c.ord.is_some() || c.dom.is_some() || c.tag {
                    w.declared.insert(name);
                } else if c.body.is_empty() {
                    let book = w.book(&c.head);
                    w.facts.entry(name).or_default().insert((book, Some(c.head.args.len())));
                } else {
                    w.heads.entry(name).or_default().push(w.rules.len());
                    w.rules.push(Rule { file: i, clause: c });
                }
            }
        }
        Some(w)
    }

    /// The book a literal of a file names; None is one by a variable.
    fn book(&self, l: &Lit) -> Option<String> {
        match l.book { Book::Bare => Some("main".into()), Book::Named(b) => Some(self.h.name(b).to_string()), Book::Var(_) => None }
    }

    fn want(&self, l: &Lit) -> Want {
        Want { name: self.h.name(l.rel).to_string(), book: self.book(l), n: l.args.len() }
    }

    fn known(&self, name: &str) -> bool {
        self.heads.contains_key(name) || self.facts.contains_key(name) || self.declared.contains(name)
    }

    /// Whether something but a rule can put a row there.
    fn given(&self, w: &Want) -> bool {
        match self.facts.get(&w.name) {
            Some(f) => f.iter().any(|(b, n)| fits(w, b.as_deref(), *n)),
            None => self.declared.contains(&w.name),
        }
    }

    fn rules_of<'a>(&'a self, w: &'a Want) -> impl Iterator<Item = usize> + 'a {
        self.heads.get(&w.name).into_iter().flatten().copied().filter(move |&r| {
            let head = &self.rules[r].clause.head;
            fits(w, self.book(head).as_deref(), Some(head.args.len()))
        })
    }

    fn premises(&self, r: usize) -> Vec<Want> {
        self.rules[r].clause.body.iter().filter_map(|e| if let Elem::Pos(l) = e { Some(self.want(l)) } else { None })
            .filter(|w| !self.kernel(&w.name) && !w.book.as_deref().is_some_and(|b| rofl::mesh::prof::asked(&format!("{}[{b}]", w.name)))).collect()
    }

    /// A relation the engine fills: the kernel's own, and one of the profile, whose evaluation writes it.
    fn kernel(&self, name: &str) -> bool { rofl::reflect::kernel_name(name) }

    /// The rules that may fire: each positive premise is given, or concluded by a rule that may.
    fn live(&self) -> Vec<bool> {
        let premises: Vec<Vec<Want>> = (0..self.rules.len()).map(|r| self.premises(r)).collect();
        let mut live = vec![false; self.rules.len()];
        loop {
            let mut moved = false;
            for r in 0..live.len() {
                if !live[r] && premises[r].iter().all(|w| self.may(w, &live)) {
                    live[r] = true;
                    moved = true;
                }
            }
            if !moved { return live; }
        }
    }

    fn may(&self, w: &Want, live: &[bool]) -> bool { self.given(w) || self.rules_of(w).any(|r| live[r]) }

    /// What the files of facts have of the relations named so; None where one is damaged and does not say.
    fn read_data(&mut self, names: &HashSet<String>) -> Option<()> {
        for text in std::mem::take(&mut self.data) {
            let columns = rp::is_columns(&text);
            let mut lines = text.lines();
            while let Some(l) = lines.next() {
                if columns && l.starts_with(['T', 'R']) {
                    let p: Vec<&str> = l.split(' ').collect();
                    let n = |k: usize| p.get(k).and_then(|n| n.parse::<usize>().ok());
                    // (past a table's terms and a block's columns, which are no lines of text)
                    let past = match (p[0], n(1), n(3)) {
                        ("T", Some(terms), _) => terms,
                        ("R", _, Some(arity)) => {
                            self.facts.entry(p[1].into()).or_default().insert((Some(if p[2] == "-" { "main" } else { p[2] }.into()), Some(arity)));
                            arity
                        }
                        _ => return None,
                    };
                    if past > 0 {
                        lines.nth(past - 1)?;
                    }
                    continue;
                }
                let end = l.find(['(', '[']).unwrap_or(0);
                if !names.contains(&l[..end]) { continue; }
                let (book, args) = match l[end..].strip_prefix('[').and_then(|r| r.split_once(']')) { Some((b, a)) => (b, a), None => ("main", &l[end..]) };
                self.facts.entry(l[..end].into()).or_default().insert((Some(book.into()), count(args)));
            }
        }
        Some(())
    }

    /// Every relation the question's rules may come to, and its own.
    fn reach(&self, w: &Want) -> HashSet<String> {
        let (mut seen, mut todo) = (HashSet::from([w.name.clone()]), vec![w.name.clone()]);
        while let Some(n) = todo.pop() {
            for &r in self.heads.get(&n).into_iter().flatten() {
                for p in self.premises(r) { if seen.insert(p.name.clone()) { todo.push(p.name); } }
            }
        }
        seen
    }

    /// A relation as something writes it: `resolves[code](C, F)`, or `resolves/2` of facts.
    fn shapes(&self, name: &str) -> Vec<String> {
        let mut by: BTreeMap<(Option<String>, usize), String> = BTreeMap::new();
        for &r in self.heads.get(name).into_iter().flatten() {
            let head = &self.rules[r].clause.head;
            by.entry((self.book(head), head.args.len())).or_insert_with(|| rp::lit_book_src(&self.h, head));
        }
        for (b, n) in self.facts.get(name).into_iter().flatten() {
            let Some(n) = n else { continue };
            let book = b.as_deref().filter(|b| *b != "main").map_or(String::new(), |b| format!("[{b}]"));
            by.entry((b.clone(), *n)).or_insert_with(|| format!("{name}{book}({})", vec!["_"; *n].join(", ")));
        }
        by.into_values().take(3).collect()
    }

    /// Why nothing puts a row at `w`, where it is the relation itself; None where it has rules, and each is stopped below.
    fn wrong(&self, w: &Want) -> Option<String> {
        if self.rules_of(w).next().is_some() { return None; }
        let shapes = self.shapes(&w.name).join(" or ");
        if !self.known(&w.name) {
            let near = self.near(&w.name).iter().map(|n| self.shapes(n).first().cloned().unwrap_or_else(|| n.clone())).collect::<Vec<_>>();
            let near = if near.is_empty() { String::new() } else { format!("; the nearest: {}", near.join(", ")) };
            return Some(format!("there is no relation {}: no rule concludes it, no fact has it and no `edb({})` declares it{near}", w.name, w.name));
        }
        let any_book = Want { book: None, ..w.clone() };
        if self.given(&any_book) || self.rules_of(&any_book).next().is_some() {
            return Some(format!("{} is not in the book [{}]: it is {shapes}", w.name, w.book.as_deref().unwrap_or("main")));
        }
        Some(format!("{} is read with {} argument{}: it is {shapes}", w.name, w.n, if w.n == 1 { "" } else { "s" }))
    }

    fn near(&self, name: &str) -> Vec<String> {
        let most = (name.len() / 4).clamp(1, 3);
        let names: BTreeSet<&String> = self.heads.keys().chain(self.facts.keys()).chain(&self.declared).collect();
        let mut by: Vec<(usize, &String)> = names.into_iter().map(|n| (distance(name, n), n)).filter(|(d, _)| *d <= most).collect();
        by.sort();
        by.into_iter().take(3).map(|(_, n)| n.clone()).collect()
    }

    /// The rules that would answer `w`, each to the premise that stops it, down to a relation that is wrong itself.
    fn stops(&self, w: &Want, live: &[bool], files: &[(String, String)], seen: &mut HashSet<usize>, out: &mut Vec<String>) {
        for r in self.rules_of(w) {
            if !seen.insert(r) { continue; }
            for p in self.premises(r).iter().filter(|p| !self.may(p, live)) {
                match self.wrong(p) {
                    Some(why) => {
                        let rule = &self.rules[r];
                        out.push(format!("{why}\n    read by {}  ({})", rp::rule_line(&self.h, &rule.clause), files[rule.file].0));
                    }
                    None => self.stops(p, live, files, seen, out),
                }
            }
        }
    }
}

/// Why the question `q` over these files (each its name and its text) can have no answer but an empty one; None where
/// it could have had one, or where the files do not say.
pub fn why(files: &[(String, String)], q: &str) -> Option<String> {
    let mut w = World::read(files)?;
    let cs = rp::parse(&mut w.h, &format!("{}.", q.trim().trim_end_matches('.'))).ok()?;
    let [c] = cs.as_slice() else { return None };
    let want = Want { book: if c.head.book == Book::Bare { None } else { w.book(&c.head) }, ..w.want(&c.head) };
    if w.kernel(&want.name) || want.book.as_deref().is_some_and(|b| rofl::mesh::prof::asked(&format!("{}[{b}]", want.name))) { return None; }
    if w.may(&want, &w.live()) && w.heads.contains_key(&want.name) { return None; }
    let names = w.reach(&want);
    w.read_data(&names)?;
    let live = w.live();
    if w.may(&want, &live) { return None; }
    if let Some(why) = w.wrong(&want) { return Some(why); }
    let mut out = Vec::new();
    w.stops(&want, &live, files, &mut HashSet::new(), &mut out);
    out.dedup();
    let more = out.len().saturating_sub(3);
    out.truncate(3);
    if out.is_empty() { return Some(format!("{} can hold nothing: each of its rules reads what only it concludes, and no rule or fact begins it", want.name)); }
    let more = if more > 0 { format!("\n  and {more} more") } else { String::new() };
    Some(format!("{} can hold nothing over these files:\n  {}{more}", want.name, out.join("\n  ")))
}

/// The arguments of `(a, f(b, c), "d, e").`; None where the line does not close them.
pub fn count(s: &str) -> Option<usize> {
    let (mut depth, mut n, mut quoted, mut esc, mut some) = (0, 1, false, false, false);
    for c in s.bytes() {
        if quoted {
            match c { _ if esc => esc = false, b'\\' => esc = true, b'"' => quoted = false, _ => {} }
            continue;
        }
        match c {
            b'"' => { quoted = true; some = true; }
            b'(' | b'[' | b'{' => { some |= depth > 0; depth += 1; }
            b')' | b']' | b'}' => { depth -= 1; if depth == 0 { return Some(if some { n } else { 0 }); } }
            b',' if depth == 1 => n += 1,
            b' ' => {}
            _ => some = true,
        }
    }
    None
}

/// Letters to change, add, drop or swap with the next to make one of the other.
fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() { row[0] = i; }
    for (j, x) in d[0].iter_mut().enumerate() { *x = j; }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let c = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + c);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1); }
        }
    }
    d[a.len()][b.len()]
}
