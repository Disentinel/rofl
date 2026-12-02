//! `--why FACT` and `--why-all FACT`: how a fact was derived, in the text of the current engine's `rofl why`.

use crate::eval::{AXIOM, FOLDED, PAIR};
use crate::plan::Program;
use crate::store::Set;
use crate::val;
use std::collections::{HashMap, HashSet};

pub struct Why<'a> {
    prog: &'a Program,
    sets: &'a [Vec<Set>],
    /// Each fact by its id: worker, relation, row.
    at: HashMap<u64, (u32, u32, u32)>,
    seen: HashSet<u64>,
    out: String,
}

/// The fact's text as the current engine writes it: `name[book](a,b)`.
pub fn text(prog: &Program, rel: usize, row: &[val::Val]) -> String {
    let r = &prog.rels[rel];
    let mut s = r.name.clone();
    if r.arity > 0 {
        s.push('(');
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            val::dict().show(*v, &mut s);
        }
        s.push(')');
    }
    s
}

/// The asked fact in that text: spaces gone, `[main]` where it names no book.
fn normal(ask: &str) -> String {
    let s: String = ask.chars().filter(|c| !c.is_whitespace()).collect();
    let s = s.trim_end_matches('.').to_string();
    let name_end = s.find('(').unwrap_or(s.len());
    if s[..name_end].contains('[') {
        s
    } else {
        format!("{}[main]{}", &s[..name_end], &s[name_end..])
    }
}

impl<'a> Why<'a> {
    pub fn new(prog: &'a Program, sets: &'a [Vec<Set>]) -> Why<'a> {
        let mut at = HashMap::new();
        for (w, sh) in sets.iter().enumerate() {
            for (rel, set) in sh.iter().enumerate() {
                for i in 0..set.n {
                    let row = if set.w == 0 { &[][..] } else { set.row(i) };
                    at.insert(crate::eval::fid(rel, row), (w as u32, rel as u32, i as u32));
                }
            }
        }
        Why { prog, sets, at, seen: HashSet::new(), out: String::new() }
    }

    /// The answer, and whether the fact holds.
    pub fn ask(mut self, ask: &str, all: bool) -> (String, bool) {
        let want = normal(ask);
        let name = want.split('(').next().unwrap();
        let found = self.at.iter().map(|(&f, &(_, rel, _))| (f, rel)).find(|&(f, rel)| {
            self.prog.rels[rel as usize].name == name && self.show(f) == want
        });
        match found {
            Some((f, _)) => {
                self.tell(f, 0, all);
                self.out.push('\n');
                (self.out, true)
            }
            None => (format!("{want} does not hold; try: whynot {want}\n\n"), false),
        }
    }

    fn show(&self, f: u64) -> String {
        let (w, rel, i) = self.at[&f];
        let set = &self.sets[w as usize][rel as usize];
        text(self.prog, rel as usize, if set.w == 0 { &[] } else { set.row(i as usize) })
    }

    fn rule_id(&self, wit: &[u64]) -> &str {
        let r = (wit[0] & 0xffff_ffff) as usize;
        self.prog.rules[r].text.split_whitespace().next().unwrap_or("?")
    }

    fn line(&mut self, depth: usize, s: &str) {
        for _ in 0..depth {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    /// An aggregate's value with the members it folded, each with its derivation.
    fn aggregate(&mut self, w: u32, rel: usize, i: usize, depth: usize, all: bool) {
        let prog = self.prog;
        let Some(ag) = prog.aggs.iter().find(|a| a.into == rel) else { return };
        let key = self.sets[w as usize][rel].row(i).to_vec();
        let (g, v) = (&key[..ag.group], key[ag.group]);
        let mut members: Vec<(String, u64)> = Vec::new();
        for sh in self.sets {
            let set = &sh[ag.of];
            for j in 0..set.n {
                let row = if set.w == 0 { &[][..] } else { set.row(j) };
                if &row[..ag.group] == g {
                    let mut s = String::from("(");
                    for (k, x) in row[ag.group..].iter().enumerate() {
                        if k > 0 {
                            s.push(',');
                        }
                        val::dict().show(*x, &mut s);
                    }
                    s.push(')');
                    members.push((s, crate::eval::fid(ag.of, row)));
                }
            }
        }
        members.sort();
        let mut vs = String::new();
        val::dict().show(v, &mut vs);
        self.line(depth, &format!("{} = {vs} [aggregate: {} members]", ag.text, members.len()));
        for (k, (m, f)) in members.into_iter().enumerate() {
            self.line(depth + 1, &format!("#{} {m}", k + 1));
            let Some(&(mw, mr, mi)) = self.at.get(&f) else { continue };
            let wit = self.sets[mw as usize][mr as usize].witnesses(mi as usize).first().map(|x| x.to_vec()).unwrap_or_default();
            if !wit.is_empty() {
                self.premises(&wit[1..], depth + 2, all);
            }
        }
    }

    fn premises(&mut self, ps: &[u64], depth: usize, all: bool) {
        let mut i = 0;
        while i < ps.len() {
            if ps[i] & PAIR != 0 {
                self.pair((ps[i] & !PAIR) as usize, ps[i + 1], ps[i + 2], depth, all);
                i += 3;
            } else {
                self.tell(ps[i], depth, all);
                i += 1;
            }
        }
    }

    /// A pair of a tree's closure, by the edges up from the descendant to the ancestor.
    fn pair(&mut self, t: usize, p: val::Val, d: val::Val, depth: usize, all: bool) {
        let def = &self.prog.trees[t];
        let head = text(self.prog, def.rel, &[p, d]);
        if !self.seen.insert(crate::eval::fid(def.rel, &[p, d])) {
            return self.line(depth, &format!("{head} [above]"));
        }
        let Some(q) = def.ix.get().and_then(|ix| ix.parent(d)) else {
            return self.line(depth, &format!("{head} [no edge kept]"));
        };
        if q == p {
            self.line(depth, &format!("{head}  <= {} @tick 0", def.edge));
        } else {
            self.line(depth, &format!("{head}  <= {} @tick 0", def.step));
            self.pair(t, p, q, depth + 1, all);
        }
        self.tell(crate::eval::fid(def.of, &[q, d]), depth + 1, all);
    }

    fn tell(&mut self, f: u64, depth: usize, all: bool) {
        let Some(&(w, rel, i)) = self.at.get(&f) else {
            self.line(depth, "[a fact no worker holds]");
            return;
        };
        let head = self.show(f);
        let wits: Vec<Vec<u64>> = self.sets[w as usize][rel as usize].witnesses(i as usize).into_iter().map(|x| x.to_vec()).collect();
        let Some(first) = wits.first() else {
            self.line(depth, &format!("{head} [no witness kept]"));
            return;
        };
        match first[0] & 0xffff_ffff {
            AXIOM => return self.line(depth, &format!("{head} [axiom]")),
            FOLDED => return self.aggregate(w, rel as usize, i as usize, depth, all),
            _ => {}
        }
        if !self.seen.insert(f) {
            return self.line(depth, &format!("{head} [above]"));
        }
        let id = self.rule_id(first).to_string();
        self.line(depth, &format!("{head}  <= {id} @tick 0"));
        self.premises(&first[1..], depth + 1, all);
        if wits.len() > 1 && !all && depth == 0 {
            let n = wits.len() - 1;
            self.line(depth + 1, &format!("[{n} more derivation{}: why all {head}]", if n == 1 { "" } else { "s" }));
        }
        if all {
            for (k, wit) in wits.iter().enumerate().skip(1) {
                let id = match wit[0] & 0xffff_ffff {
                    AXIOM => "[axiom]".to_string(),
                    _ => self.rule_id(wit).to_string(),
                };
                self.line(depth + 1, &format!("#{} <= {id} @tick 0 [another derivation]", k + 1));
                self.premises(&wit[1..], depth + 2, all);
            }
        }
    }
}
