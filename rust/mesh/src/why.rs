//! `--why FACT` and `--why-all FACT`: how a fact was derived, in the text of the current engine's `rofl why`.

use crate::eval::{AXIOM, FOLDED, NONE, PAIR};
use crate::plan::{B, T};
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
    heights: HashMap<u64, u32>,
    /// The current engine's world with what was derived, which says why a negated fact does not hold.
    session: Option<&'a mut rofl::session::Session>,
    /// The aggregate about to be told, as its rule reads it here.
    agg_text: Option<String>,
    rounds: Option<HashMap<String, u32>>,
    /// The fact asked, which a digest names to ask for the rest.
    query: String,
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
    pub fn new(prog: &'a Program, sets: &'a [Vec<Set>], session: Option<&'a mut rofl::session::Session>) -> Why<'a> {
        let mut at = HashMap::new();
        for (w, sh) in sets.iter().enumerate() {
            for (rel, set) in sh.iter().enumerate() {
                for i in 0..set.n {
                    let row = if set.w == 0 { &[][..] } else { set.row(i) };
                    at.insert(crate::eval::fid(rel, row), (w as u32, rel as u32, i as u32));
                }
            }
        }
        Why { prog, sets, at, seen: HashSet::new(), out: String::new(), heights: HashMap::new(), session, agg_text: None, rounds: None, query: String::new() }
    }

    /// The answer, and whether the fact holds.
    pub fn ask(mut self, ask: &str, all: bool) -> (String, bool) {
        let want = normal(ask);
        self.query = want.clone();
        let name = want.split('(').next().unwrap();
        let found = self.at.iter().map(|(&f, &(w, rel, i))| (f, w, rel, i)).find(|&(f, w, rel, i)| {
            self.prog.rels[rel as usize].name == name && !self.sets[w as usize][rel as usize].superseded(i as usize) && self.show(f) == want
        }).map(|(f, _, rel, _)| (f, rel));
        match found {
            Some((f, _)) => {
                self.tell(f, 0, all);
                self.out.push('\n');
                (self.out, true)
            }
            None => match self.shrug(&want) {
                Some(t) => (t, false),
                None => (format!("{want} does not hold; try: whynot {want}\n\n"), false),
            },
        }
    }

    /// The shrug rows, `[target, reason, meta]`.
    fn shrugs(&self) -> Vec<[val::Val; 3]> {
        let Some(&rel) = self.prog.rel_ix.get(&("shrug[$kernel]".to_string(), 3)) else { return Vec::new() };
        self.sets.iter().flat_map(|sh| (0..sh[rel].n).map(move |i| {
            let r = sh[rel].row(i);
            [r[0], r[1], r[2]]
        })).collect()
    }

    /// A fact that is a shrug, and the roots it rests on, as `rofl why` says them.
    fn shrug(&self, want: &str) -> Option<String> {
        let rows = self.shrugs();
        let d = val::dict();
        let key = |t: val::Val| -> String {
            // `in(Book, Atom)` is the atom in its book; anything else is in main
            let (book, atom) = match d.get(t) {
                Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("in") && a.len() == 2 => (d.text(a[0]).unwrap_or_default(), a[1]),
                _ => ("main".to_string(), t),
            };
            let s: String = pretty(atom).chars().filter(|c| !c.is_whitespace()).collect();
            let end = s.find('(').unwrap_or(s.len());
            format!("{}[{book}]{}", &s[..end], &s[end..])
        };
        // an unknown value in a target stands for any value asked there
        let row = rows.iter().find(|r| key(r[0]) == want).or_else(|| rows.iter().find(|r| fits(&key(r[0]), want)))?;
        let say = |r: &[val::Val; 3]| -> String {
            let reason = d.text(r[1]).unwrap_or_default();
            let mut meta = pretty(r[2]);
            if let Some(t) = d.text(r[2]).as_deref().and_then(rofl::shrug::cause_text) {
                meta = format!("{meta}, {t}");
            }
            format!("{} is a shrug: {reason}, {}; {meta}", pretty(r[0]), rofl::shrug::reason_text(&reason).unwrap_or(""))
        };
        let mut out = say(row) + "\n";
        out.push_str(&self.widened_lines(row[0], "  "));
        if let Some(val::Entry::Func(n, a)) = d.get(row[2]) {
            if d.text(n).as_deref() == Some("from") && a.len() == 1 {
                for root in list_of(a[0]) {
                    if let Some(r) = rows.iter().find(|r| r[0] == root) {
                        out.push_str(&format!("  root {}\n", say(r)));
                        out.push_str(&self.widened_lines(root, "    "));
                        // a rule's own fault: the rule
                        if let Some(val::Entry::Func(n, a)) = d.get(root) {
                            if d.text(n).as_deref() == Some("$rule") && a.len() == 1 {
                                let id = d.text(a[0]).unwrap_or_default();
                                if let Some(rule) = self.prog.rules.iter().find(|x| x.text.split(' ').next() == Some(id.as_str())) {
                                    out.push_str(&format!("    {}\n", rule.text.split_once(' ').map_or("", |x| x.1)));
                                }
                            }
                        }
                    }
                }
            }
        }
        out.push('\n');
        Some(out)
    }

    /// The widened witness of a cell's hole: the declared N, each widening it took and each narrowing.
    fn widened_lines(&self, target: val::Val, pad: &str) -> String {
        let Some(((r, k), (steps, narrowed))) = self.prog.wmarks.iter().find(|((r, k), _)| crate::eval::lattice_term(&self.prog.rels[*r].name, k) == target) else { return String::new() };
        let Some(v) = self.prog.frozen.get(&(*r, k.clone())) else { return String::new() };
        let n = self.prog.widen.get(r).map_or(0, |w| w.0);
        let mut out = format!(
            "{pad}[widened: after {n} improvement{} each end the join moved went to the next bound its rules write, or to its infinity; the least value lies within {}, which is an over-approximation of it]\n",
            if n == 1 { "" } else { "s" },
            pretty(*v)
        );
        for [o, c, j, w] in steps {
            out.push_str(&format!("{pad}  {} joined with {} is {}, widened to {}\n", pretty(*o), pretty(*c), pretty(*j), pretty(*w)));
        }
        for [b, f, a] in narrowed {
            out.push_str(&format!("{pad}  narrowed {} to {} by {}, the join of what its rules contribute from it\n", pretty(*b), pretty(*a), pretty(*f)));
        }
        out
    }

    fn show(&self, f: u64) -> String {
        let (w, rel, i) = self.at[&f];
        let set = &self.sets[w as usize][rel as usize];
        text(self.prog, rel as usize, if set.w == 0 { &[] } else { set.row(i as usize) })
    }

    fn rule_id(&self, wit: &[u64]) -> &str {
        let r = (wit[0] & 0xffff_ffff) as usize;
        if r >= self.prog.rules.len() {
            return "";
        }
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
                    for (k, x) in row[ag.group + ag.params..].iter().enumerate() {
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
        let mut members: Vec<(u32, String, u64)> = members.into_iter().map(|(m, f)| (self.height(f), m, f)).collect();
        members.sort();
        let mut vs = String::new();
        val::dict().show(v, &mut vs);
        let n = members.len();
        let what = if n == 0 { "empty group".to_string() } else { format!("{n} member{}", if n == 1 { "" } else { "s" }) };
        let seals: Vec<String> = ag.reads.iter().map(|r| format!("{r}@{}", self.stratum(r))).collect();
        let text = self.agg_text.take().unwrap_or_else(|| ag.text.clone());
        self.line(depth, &format!("{text} = {vs} [aggregate: {what}, sealed {}]", seals.join(", ")));
        for (k, (h, m, f)) in members.into_iter().enumerate() {
            if k == 5 && !all {
                self.line(depth + 1, &format!("[{} more members: why all {}]", n - 5, self.query));
                break;
            }
            self.line(depth + 1, &format!("#{} {m} h={h}", k + 1));
            let Some(&(mw, mr, mi)) = self.at.get(&f) else { continue };
            let wit = self.sets[mw as usize][mr as usize].witnesses(mi as usize).first().map(|x| x.to_vec()).unwrap_or_default();
            if !wit.is_empty() && (wit[0] & 0xffff_ffff) < FOLDED {
                self.body(ag.skip, &wit, depth + 2, all);
            }
        }
    }

    /// The premises of a derivation by rule `wit[0]`, in the body's order: each fact read, each builtin with its
    /// values, each negation.
    fn body(&mut self, skip: usize, wit: &[u64], depth: usize, all: bool) {
        let prog = self.prog;
        let rule = &prog.rules[(wit[0] & 0xffff_ffff) as usize];
        let ps = &wit[1..];
        let mut slots = vec![0u64; rule.nvars.max(1)];
        let mut bound = vec![false; rule.nvars.max(1)];
        let mut i = 0;
        for (bi, b) in rule.body.iter().enumerate() {
            // the premises an aggregate's members share with the rule before it are the rule's, not the member's
            if bi < skip {
                match b {
                    B::Pos(a) => {
                        if let Some(row) = ps.get(i).and_then(|&p| self.row(p)) {
                            unify(&a.args, &row, &mut slots, &mut bound);
                        }
                        i += 1;
                    }
                    B::Op(op, T::Var(v), r) if (op == "is" || op == "=") && !bound[*v as usize] => {
                        let x = if op == "is" { crate::eval::is_value(r, &slots) } else { Some(crate::eval::build(r, &slots)) };
                        if let Some(x) = x {
                            slots[*v as usize] = x;
                            bound[*v as usize] = true;
                        }
                    }
                    _ => {}
                }
                continue;
            }
            match b {
                B::Pos(a) if prog.thrs.iter().any(|t| t.cnt == a.rel) => {
                    let Some(&p) = ps.get(i) else { continue };
                    i += 1;
                    if let Some(row) = self.row(p) {
                        unify(&a.args, &row, &mut slots, &mut bound);
                        let t = prog.thrs.iter().position(|t| t.cnt == a.rel).unwrap();
                        self.quorum(t, &row, &rule.names, &slots, &bound, depth, all);
                    }
                }
                B::Pos(_) | B::Agg(..) => {
                    let args = match b {
                        B::Pos(a) => &a.args,
                        B::Agg(_, args) => args,
                        _ => unreachable!(),
                    };
                    let Some(&p) = ps.get(i) else { continue };
                    if p == NONE {
                        i += 1;
                    } else if p & PAIR != 0 {
                        let (t, x, y) = ((p & !PAIR) as usize, ps[i + 1], ps[i + 2]);
                        unify(args, &[x, y], &mut slots, &mut bound);
                        self.pair(t, x, y, depth, all);
                        i += 3;
                    } else {
                        // an aggregate is said with its correlation's values, bound before it
                        if let B::Agg(n, _) = b {
                            self.agg_text = Some(subst(&prog.aggs[*n].text, &rule.names, &slots, &bound));
                        }
                        if let Some(row) = self.row(p) {
                            unify(args, &row, &mut slots, &mut bound);
                        }
                        self.tell(p, depth, all);
                        i += 1;
                    }
                }
                B::Neg(a) => {
                    let row: Vec<val::Val> = a.args.iter().map(|t| crate::eval::build(t, &slots)).collect();
                    let fact = text(prog, a.rel, &row);
                    self.line(depth, &format!("not {fact} [finite failure]"));
                    if let Some(s) = self.session.as_deref_mut() {
                        let (t, _) = crate::whynot::ask(s, &fact, false, 1);
                        for l in t.lines().filter(|l| !l.is_empty()) {
                            self.line(depth + 1, l);
                        }
                    }
                }
                B::Op(op, l, r) => {
                    if op == "is" || op == "=" {
                        if let T::Var(v) = l {
                            if !bound[*v as usize] {
                                let x = if op == "is" { crate::eval::is_value(r, &slots) } else { Some(crate::eval::build(r, &slots)) };
                                if let Some(x) = x {
                                    slots[*v as usize] = x;
                                    bound[*v as usize] = true;
                                }
                            }
                        }
                    }
                    let mut s = String::new();
                    render(l, &slots, &mut s);
                    s.push_str(&format!(" {op} "));
                    render(r, &slots, &mut s);
                    s.push_str(" [builtin]");
                    self.line(depth, &s);
                }
            }
        }
    }

    /// The members of a threshold's group, each with its height, lowest first.
    fn thr_members(&mut self, t: usize, g: &[val::Val]) -> Vec<(u32, Vec<val::Val>, u64)> {
        let def = &self.prog.thrs[t];
        let (of, n) = (def.of, def.group);
        let mut ms = Vec::new();
        for sh in self.sets {
            let set = &sh[of];
            for j in 0..set.n {
                let row = set.row(j);
                if &row[..n] == g {
                    ms.push((0, row[n..].to_vec(), crate::eval::fid(of, row)));
                }
            }
        }
        for m in &mut ms {
            m.0 = self.height(m.2);
        }
        let show = |vs: &[val::Val]| vs.iter().map(|v| {
            let mut s = String::new();
            val::dict().show(*v, &mut s);
            s
        }).collect::<Vec<_>>();
        ms.sort_by_cached_key(|m| (m.0, show(&m.1)));
        ms
    }

    /// The round the current engine ranks a relation in, which it seals an aggregate's reads at.
    fn stratum(&mut self, rel: &str) -> u32 {
        if self.rounds.is_none() {
            self.rounds = Some(self.session.as_deref_mut().map(|s| s.eval.rounds_by_name()).unwrap_or_default());
        }
        self.rounds.as_ref().and_then(|r| r.get(rel)).copied().unwrap_or(0)
    }

    /// `at_least(N, ...)` held: the first N of its members.
    #[allow(clippy::too_many_arguments)]
    fn quorum(&mut self, t: usize, row: &[val::Val], names: &[String], slots: &[val::Val], bound: &[bool], depth: usize, all: bool) {
        let g = row[..row.len() - 1].to_vec();
        let n = val::as_int(row[row.len() - 1]).unwrap_or(0).max(0) as usize;
        let text = subst(&self.prog.thrs[t].text, names, slots, bound);
        self.line(depth, &format!("{text} [quorum: the first {n} member{}]", if n == 1 { "" } else { "s" }));
        let ms = self.thr_members(t, &g);
        for (k, (h, vals, f)) in ms.into_iter().take(n).enumerate() {
            let mut s = String::from("(");
            for (j, v) in vals.iter().enumerate() {
                if j > 0 {
                    s.push(',');
                }
                val::dict().show(*v, &mut s);
            }
            s.push(')');
            self.line(depth + 1, &format!("#{} {s} h={h}", k + 1));
            if let Some(&(w, rel, i)) = self.at.get(&f) {
                let wit = self.sets[w as usize][rel as usize].witnesses(i as usize).first().map(|x| x.to_vec()).unwrap_or_default();
                if !wit.is_empty() && (wit[0] & 0xffff_ffff) < FOLDED {
                    self.body(0, &wit, depth + 2, all);
                }
            }
        }
    }

    /// How far a fact is from the given ones: 0 given, else one more than its premises, the least of its
    /// derivations.
    fn height(&mut self, f: u64) -> u32 {
        if let Some(&h) = self.heights.get(&f) {
            return h;
        }
        let Some(&(w, rel, i)) = self.at.get(&f) else { return 0 };
        self.heights.insert(f, u32::MAX);
        if let Some(t) = self.prog.thrs.iter().position(|t| t.cnt == rel as usize) {
            let row = self.sets[w as usize][rel as usize].row(i as usize).to_vec();
            let n = val::as_int(row[row.len() - 1]).unwrap_or(0).max(1) as usize;
            let ms = self.thr_members(t, &row[..row.len() - 1]);
            let h = ms.get(n - 1).map(|m| m.0).unwrap_or(0);
            self.heights.insert(f, h);
            return h;
        }
        let wits: Vec<Vec<u64>> = self.sets[w as usize][rel as usize].witnesses(i as usize).into_iter().map(|x| x.to_vec()).collect();
        let h = wits.iter().map(|wt| self.wit_height(wt)).min().unwrap_or(0);
        self.heights.insert(f, h);
        h
    }

    fn wit_height(&mut self, wt: &[u64]) -> u32 {
        if (wt[0] & 0xffff_ffff) >= FOLDED {
            return 0;
        }
        let mut h = 0u32;
        let mut i = 1;
        while i < wt.len() {
            let p = wt[i];
            if p == NONE {
                i += 1;
            } else if p & PAIR != 0 {
                h = h.max(self.pair_height((p & !PAIR) as usize, wt[i + 1], wt[i + 2]));
                i += 3;
            } else {
                h = h.max(self.height(p));
                i += 1;
            }
        }
        h.saturating_add(1)
    }

    fn pair_height(&mut self, t: usize, p: val::Val, d: val::Val) -> u32 {
        let def = &self.prog.trees[t];
        let Some(q) = def.ix.get().and_then(|ix| ix.parent(d)) else { return 0 };
        let e = self.height(crate::eval::fid(def.of, &[q, d]));
        let up = if q == p { 0 } else { self.pair_height(t, p, q) };
        e.max(up).saturating_add(1)
    }

    /// The fact ids a witness reads (a tree's pairs left out).
    fn prems(wt: &[u64]) -> Vec<u64> {
        let mut out = Vec::new();
        let mut i = 1;
        while i < wt.len() {
            if wt[i] == NONE {
                i += 1;
            } else if wt[i] & PAIR != 0 {
                i += 3;
            } else {
                out.push(wt[i]);
                i += 1;
            }
        }
        out
    }

    fn superseded(&self, f: u64) -> bool {
        self.at.get(&f).is_some_and(|&(w, rel, i)| self.sets[w as usize][rel as usize].superseded(i as usize))
    }

    /// A lattice cell's members: its derivations that read closed values where some do, and none that reads
    /// a fact every derivation of which reads the cell itself.
    fn members(&mut self, f: u64, wits: Vec<Vec<u64>>) -> Vec<Vec<u64>> {
        let fin: Vec<bool> = wits.iter().map(|wt| Self::prems(wt).iter().all(|&p| !self.superseded(p))).collect();
        let any_fin = fin.contains(&true);
        let hf = self.height(f);
        let mut out = Vec::new();
        for (wt, ok) in wits.into_iter().zip(fin) {
            if any_fin && !ok {
                continue;
            }
            // a premise lower than the cell is founded without it
            let high: Vec<u64> = Self::prems(&wt).into_iter().filter(|&p| p == f || self.height(p) >= hf).collect();
            if high.iter().all(|&p| self.founded_without(p, f)) {
                out.push(wt);
            }
        }
        out
    }

    /// Whether fact `p` has a derivation that does not read `f`: the least fixpoint over the facts it reaches.
    fn founded_without(&self, p: u64, f: u64) -> bool {
        if p == f {
            return false;
        }
        let mut seen: HashMap<u64, Vec<Vec<u64>>> = HashMap::new();
        let mut todo = vec![p];
        while let Some(x) = todo.pop() {
            if x == f || seen.contains_key(&x) {
                continue;
            }
            let Some(&(w, rel, i)) = self.at.get(&x) else { continue };
            let ws: Vec<Vec<u64>> = self.sets[w as usize][rel as usize].witnesses(i as usize).into_iter().map(|wt| if (wt[0] & 0xffff_ffff) >= FOLDED { Vec::new() } else { Self::prems(wt) }).collect();
            for wt in &ws {
                todo.extend(wt.iter().copied());
            }
            seen.insert(x, ws);
        }
        let mut ok: HashSet<u64> = HashSet::new();
        loop {
            let before = ok.len();
            for (x, ws) in &seen {
                if !ok.contains(x) && ws.iter().any(|wt| wt.iter().all(|q| *q != f && (ok.contains(q) || !seen.contains_key(q) && self.at.contains_key(q)))) {
                    ok.insert(*x);
                }
            }
            if ok.contains(&p) {
                return true;
            }
            if ok.len() == before {
                return false;
            }
        }
    }

    fn row(&self, f: u64) -> Option<Vec<val::Val>> {
        let &(w, rel, i) = self.at.get(&f)?;
        let set = &self.sets[w as usize][rel as usize];
        Some(if set.w == 0 { Vec::new() } else { set.row(i as usize).to_vec() })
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
        // a lattice's closed value is its cell
        if let Some(l) = self.prog.rels.iter().position(|r| r.fin == Some(rel as usize)) {
            let row = self.row(f).unwrap_or_default();
            return self.tell(crate::eval::fid(l, &row), depth, all);
        }
        let head = self.show(f);
        let wits: Vec<Vec<u64>> = self.sets[w as usize][rel as usize].witnesses(i as usize).into_iter().map(|x| x.to_vec()).collect();
        if let Some(op) = self.prog.rels[rel as usize].lat.clone() {
            if !self.seen.insert(f) {
                return self.line(depth, &format!("{head} [above]"));
            }
            let wits = self.members(f, wits);
            let mut ms: Vec<(u32, String, Vec<u64>)> = wits.iter().map(|wt| (self.wit_height(wt), self.rule_id(wt).to_string(), wt.clone())).collect();
            ms.sort();
            let n = ms.len();
            self.line(depth, &format!("{head} [lattice {op}: {n} member{}]", if n == 1 { "" } else { "s" }));
            for (k, (h, id, wt)) in ms.into_iter().enumerate() {
                if k > 0 && depth > 0 {
                    break;
                }
                if (wt[0] & 0xffff_ffff) == AXIOM {
                    self.line(depth + 1, &format!("#{} h=0 [axiom]", k + 1));
                    continue;
                }
                self.line(depth + 1, &format!("#{} h={h} <= {id} @tick 0", k + 1));
                self.body(0, &wt, depth + 2, all);
            }
            return;
        }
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
        self.body(0, first, depth + 1, all);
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
                self.body(0, wit, depth + 2, all);
            }
        }
    }
}

/// Bind the variables of `args` from `row`, a compound term taken apart where the argument is one.
fn unify(args: &[T], row: &[val::Val], slots: &mut [val::Val], bound: &mut [bool]) {
    for (t, &v) in args.iter().zip(row) {
        match t {
            T::Var(x) => {
                slots[*x as usize] = v;
                bound[*x as usize] = true;
            }
            T::Const(_) => {}
            T::Func(_, a) => {
                if let Some(val::Entry::Func(_, vs)) = val::dict().get(v) {
                    unify(a, &vs, slots, bound);
                }
            }
        }
    }
}

/// A term with its variables' values, as the current engine writes a builtin: `+(3,4)`.
fn render(t: &T, slots: &[val::Val], out: &mut String) {
    match t {
        T::Var(v) => val::dict().show(slots[*v as usize], out),
        T::Const(c) => val::dict().show(*c, out),
        T::Func(name, args) => {
            val::dict().show(*name, out);
            out.push('(');
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                render(a, slots, out);
            }
            out.push(')');
        }
    }
}

/// The text with each bound `?Name` replaced by its value, `@now` left out.
fn subst(text: &str, names: &[String], slots: &[val::Val], bound: &[bool]) -> String {
    let text = text.replace("@now", "");
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(q) = rest.find('?') {
        out.push_str(&rest[..q]);
        let tail = &rest[q + 1..];
        let end = tail.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')).unwrap_or(tail.len());
        let name = &tail[..end];
        match names.iter().position(|n| n == name || n.trim_start_matches('?') == name) {
            Some(v) if bound.get(v).copied().unwrap_or(false) => val::dict().show(slots[v], &mut out),
            _ => {
                out.push('?');
                out.push_str(name);
            }
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

fn list_of(mut l: val::Val) -> Vec<val::Val> {
    let d = val::dict();
    let mut out = Vec::new();
    while let Some(val::Entry::Func(n, a)) = d.get(l) {
        if d.text(n).as_deref() != Some("$cons") || a.len() != 2 {
            break;
        }
        out.push(a[0]);
        l = a[1];
    }
    out
}

/// A term as `rofl why` writes it: a list in brackets.
pub fn pretty(v: val::Val) -> String {
    let d = val::dict();
    match d.get(v) {
        Some(val::Entry::Func(n, a)) if d.text(n).as_deref() == Some("$cons") && a.len() == 2 => {
            format!("[{}]", list_of(v).into_iter().map(pretty).collect::<Vec<_>>().join(", "))
        }
        Some(val::Entry::Func(n, a)) => {
            let mut s = String::new();
            d.show(n, &mut s);
            format!("{s}({})", a.iter().map(|x| pretty(*x)).collect::<Vec<_>>().join(", "))
        }
        Some(val::Entry::Atom(s)) if s == "$nil" => "[]".to_string(),
        Some(val::Entry::Atom(s)) if s == "$unknown_value" => "_".to_string(),
        _ => {
            let mut s = String::new();
            d.show(v, &mut s);
            s
        }
    }
}

/// Whether `s` is `pat` with each `_` argument some term.
fn fits(pat: &str, s: &str) -> bool {
    let p: Vec<char> = pat.chars().collect();
    let t: Vec<char> = s.chars().collect();
    fn go(p: &[char], t: &[char]) -> bool {
        match p.first() {
            None => t.is_empty(),
            Some('_') if p.get(1).is_none_or(|c| *c == ',' || *c == ')') => {
                // one term: up to a comma or close at depth 0
                let mut depth = 0i32;
                for i in 0..=t.len() {
                    if i > 0 && depth == 0 && go(&p[1..], &t[i..]) {
                        return true;
                    }
                    match t.get(i) {
                        Some('(') | Some('[') => depth += 1,
                        Some(')') | Some(']') if depth > 0 => depth -= 1,
                        Some(',') | Some(')') if depth == 0 => return false,
                        None => return false,
                        _ => {}
                    }
                }
                false
            }
            Some(c) => t.first() == Some(c) && go(&p[1..], &t[1..]),
        }
    }
    pat.contains('_') && go(&p, &t)
}
