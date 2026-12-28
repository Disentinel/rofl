//! A VIEW (`view step_in(S, X).`): a relation whose rows are never stored. Every rule that reads it reads its rules'
//! bodies in its place, unfolded before the rules are judged and planned: one copy of the reader for each rule of the
//! view, the view's variables renamed apart and its head unified with the premise. A negated read unfolds only where the
//! view is one rule of one positive premise. The view's own rules are kept aside (`view_drules`), unfired.
//!
//! WHEN NOT. A view that reads itself, through other views or not, one read inside an aggregate or in another tense, one
//! negated past one literal, one with a rule that stages or that aggregates, a lattice, one with facts given of it
//! (its readers' copies read its rules alone): its rows are stored as any relation's, and `view_reason` says why.
//!
//! ASKED. A view the world asks (`asks`, or the question of a run: `asked_views`) has its rows stored as well, its
//! readers unfolded as before: a kept world then answers the question again from them.

use super::*;

const FACTS_GIVEN: &str = "facts are given of it";

impl Eval {
    pub(super) fn view_unfold(&mut self, rules: Vec<DRule>) -> Vec<DRule> {
        self.view_reason.clear();
        self.view_drules.clear();
        self.view_rels.clear();
        self.view_given.clear();
        self.view_turns.clear();
        let decl = crate::structure::viewed(&self.h, &self.v, &mut self.store);
        if decl.is_empty() {
            return rules;
        }
        let mut views: HashMap<Sym, Vec<DRule>> = HashMap::new();
        for r in rules.iter().filter(|r| decl.contains(&r.clause.head.rel)) {
            views.entry(r.clause.head.rel).or_default().push(r.clone());
        }
        // the rules a declared walk lowers to: the engine walks it from its declaration, which names the view's rows
        let walked: HashSet<Sym> = crate::structure::nearests(&self.h, &self.v, &mut self.store).into_iter().chain(crate::structure::closures(&self.h, &self.v, &mut self.store).into_keys()).collect();
        let mut names: Vec<Sym> = decl.into_iter().collect();
        names.sort_by(|a, b| cmp_js(self.h.name(*a), self.h.name(*b)));
        self.view_given = names.iter().map(|r| (*r, self.books_given(*r))).collect();
        for (rel, books) in &self.view_given {
            let why = match views.get(rel) {
                None => Some("it has no rule"),
                Some(_) if self.lat.lattice_rows.iter().any(|l| l.0 == *rel) => Some("it is a lattice"),
                Some(_) if self.well_founded => Some("the world is well-founded"),
                Some(rs) if rs.iter().any(|r| r.clause.head.temporal != Temporal::Now) => Some("a rule of it stages"),
                Some(rs) if rs.iter().any(|r| r.clause.body.iter().any(|b| matches!(b, BodyElem::Agg(_)))) => Some("a rule of it aggregates"),
                Some(rs) if self.facts_join(*rel, books, rs, &rules) => Some(FACTS_GIVEN),
                _ => None,
            };
            if let Some(why) = why {
                self.view_reason.push(format!("{}: {why}", self.h.name(*rel)));
                views.remove(rel);
                if why == FACTS_GIVEN {
                    self.view_turns.insert(*rel);
                }
            }
        }
        // a view read back by its own unfolding, or read where it cannot unfold, is rows; refusing one can refuse another
        loop {
            let mut refuse: Vec<(Sym, &str)> = Vec::new();
            let reach = |from: Sym| -> HashSet<Sym> {
                reachable(std::iter::once(from), |r| views.get(&r).into_iter().flatten().flat_map(|d| d.clause.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel)).filter(|x| views.contains_key(x)).collect::<Vec<_>>())
            };
            for rel in views.keys() {
                let below: HashSet<Sym> = views[rel].iter().flat_map(|d| d.clause.body.iter().flat_map(|b| b.lits_deep()).map(|l| l.rel)).collect();
                if below.iter().any(|x| views.contains_key(x) && reach(*x).contains(rel)) {
                    refuse.push((*rel, "it reads itself"));
                }
            }
            for r in &rules {
                if walked.contains(&r.clause.head.rel) {
                    for l in r.clause.body.iter().flat_map(|b| b.lits_deep()).filter(|l| views.contains_key(&l.rel)) {
                        refuse.push((l.rel, "a nearest or a closure is walked over it"));
                    }
                }
                for b in &r.clause.body {
                    match b {
                        BodyElem::Pos(l) if views.contains_key(&l.rel) && l.temporal != Temporal::Now => refuse.push((l.rel, "a rule reads it in another tense")),
                        BodyElem::Neg(l) if views.contains_key(&l.rel) => {
                            let one = matches!(views[&l.rel].as_slice(), [d] if matches!(d.clause.body.as_slice(), [BodyElem::Pos(_)]));
                            if !one || l.temporal != Temporal::Now {
                                refuse.push((l.rel, "a rule reads it negated and it is more than one literal"));
                            }
                        }
                        BodyElem::Agg(a) => {
                            for l in a.body.iter().flat_map(|b| b.lits_deep()) {
                                if views.contains_key(&l.rel) {
                                    refuse.push((l.rel, "an aggregate reads it"));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            if refuse.is_empty() {
                break;
            }
            refuse.sort_by(|a, b| cmp_js(self.h.name(a.0), self.h.name(b.0)));
            refuse.dedup_by_key(|r| r.0);
            for (rel, why) in refuse {
                self.view_reason.push(format!("{}: {why}", self.h.name(rel)));
                views.remove(&rel);
            }
        }
        if views.is_empty() {
            return rules;
        }
        let mut asked: HashSet<Sym> = self.store.rel_all(&self.h, self.v.asks).into_iter().filter_map(|f| self.store.args(f).first().and_then(|t| t.as_atom())).collect();
        asked.extend(self.asked_views.clone().iter().map(|r| self.h.intern(r)));
        self.view_turns.extend(views.keys());
        self.view_rels = views.keys().filter(|r| !asked.contains(r)).copied().collect();
        let mut out = Vec::with_capacity(rules.len());
        for r in rules {
            self.rule_fresh = Some(0);
            if self.view_rels.contains(&r.clause.head.rel) {
                let copies = self.view_copies(&r, &views);
                self.view_drules.extend(copies);
                continue;
            }
            for c in self.view_copies(&r, &views) {
                if c.canon != r.canon {
                    self.tag_changed.insert(c.id);
                }
                out.push(c);
            }
        }
        self.rule_fresh = None;
        out
    }

    /// The books facts of `rel` are given in: those the store holds, and those read apart from it (`facts_apart`).
    fn books_given(&self, rel: Sym) -> Vec<Sym> {
        let mut books = self.store.books_given(rel);
        books.extend(self.facts_apart.iter().filter(|x| x.0 == rel).map(|x| x.1));
        books.sort_unstable();
        books.dedup();
        books
    }

    /// Whether facts given in `books` stand among the rows the view's rules conclude: in a book one of them concludes,
    /// or beside it where a rule reads both, its book a variable.
    fn facts_join(&self, rel: Sym, books: &[Sym], of: &[DRule], rules: &[DRule]) -> bool {
        let meets = |a: Term, b: Term| unify_into(&self.h, a, b, &mut Vec::new());
        let concluded = |book: Term| of.iter().any(|d| meets(book, d.clause.head.persp));
        books.iter().map(|b| Term::atom(*b)).any(|b| {
            concluded(b) || rules.iter().flat_map(|r| &r.clause.body).flat_map(|e| e.lits_deep()).any(|l| l.rel == rel && meets(l.persp, b) && concluded(l.persp))
        })
    }

    /// Whether facts came to a declared view, or left it, since the program was prepared.
    pub(super) fn view_facts_moved(&self) -> bool {
        self.view_given.iter().any(|(r, books)| self.books_given(*r) != *books)
    }

    /// The views a fact given of them would turn into rows, or, taken out, back: by name.
    pub fn view_turns(&self) -> std::collections::HashSet<String> {
        self.view_turns.iter().map(|r| self.h.name(*r).to_string()).collect()
    }

    /// The names of the relations no store holds whole: the views, and those answered on demand at a call.
    pub fn view_names(&self) -> std::collections::HashSet<String> {
        let open = self.demand.by_rel.keys().filter(|r| self.demand.answers_open(**r));
        self.view_rels.iter().chain(open).map(|r| self.h.name(*r).to_string()).collect()
    }

    pub fn is_view(&self, rel: Sym) -> bool {
        self.view_rels.contains(&rel)
    }

    /// The rules of a view renamed apart, each with its head unified with the question: what a solver solves.
    pub fn view_bodies(&mut self, rel: Sym, book: Option<Sym>, args: &[Term]) -> Vec<(Clause, Subst)> {
        let persp = match book {
            Some(b) => Term::atom(b),
            None => self.fresh_var("v"),
        };
        let rules: Vec<Clause> = self.view_drules.iter().filter(|r| r.clause.head.rel == rel).map(|r| r.clause.clone()).collect();
        let mut out = Vec::new();
        for c in rules {
            let d = self.view_rename(&c);
            let mut s: Subst = Vec::new();
            if unify_into(&self.h, persp, d.head.persp, &mut s) && args.len() == d.head.args.len() && args.iter().zip(&d.head.args).all(|(a, b)| unify_into(&self.h, *a, *b, &mut s)) {
                out.push((d, s));
            }
        }
        out
    }

    /// The rule with every read of a view unfolded: one rule per combination of the views' rules that unify.
    fn view_copies(&mut self, r: &DRule, views: &HashMap<Sym, Vec<DRule>>) -> Vec<DRule> {
        if !r.clause.body.iter().any(|b| b.lit().is_some_and(|l| self.unfolds(l, views))) {
            return vec![r.clone()];
        }
        // each copy with the ids of the views' rules it holds
        let mut done: Vec<(Clause, Vec<Sym>)> = Vec::new();
        let mut work: Vec<(Clause, Vec<Sym>)> = vec![(r.clause.clone(), Vec::new())];
        while let Some((c, by)) = work.pop() {
            let Some(i) = c.body.iter().position(|b| b.lit().is_some_and(|l| self.unfolds(l, views))) else {
                done.push((c, by));
                continue;
            };
            let (neg, l) = match &c.body[i] {
                BodyElem::Pos(l) => (false, l.clone()),
                BodyElem::Neg(l) => (true, l.clone()),
                _ => unreachable!(),
            };
            for d in views[&l.rel].iter().rev() {
                let of = d.id;
                let d = self.view_rename(&d.clause);
                let mut s: Subst = Vec::new();
                let unifies = unify_into(&self.h, l.persp, d.head.persp, &mut s) && l.args.len() == d.head.args.len() && l.args.iter().zip(&d.head.args).all(|(a, b)| unify_into(&self.h, *a, *b, &mut s));
                if !unifies {
                    continue;
                }
                let mut body: Vec<BodyElem> = Vec::with_capacity(c.body.len() + d.body.len());
                body.extend(c.body[..i].iter().cloned());
                if neg {
                    let BodyElem::Pos(inner) = &d.body[0] else { unreachable!() };
                    body.push(BodyElem::Neg(inner.clone()));
                } else {
                    body.extend(d.body.iter().cloned());
                }
                body.extend(c.body[i + 1..].iter().cloned());
                let mut nc = Clause { head: c.head.clone(), body };
                self.view_resolve(&mut nc, &s);
                work.push((nc, by.iter().copied().chain([of]).collect()));
            }
        }
        done.reverse();
        done.into_iter().enumerate().map(|(k, (mut clause, by))| {
            annotate_aggs(&self.h, &mut clause);
            let id = if k == 0 { r.id } else { self.h.intern(&format!("{}_v{k}", self.h.name(r.id))) };
            // (a kept world knows a rule by its text: a view's rule that changed changes its readers)
            let by: Vec<&str> = by.iter().map(|i| self.h.name(*i)).collect();
            DRule { id, clause, canon: format!("{}~view{k} {}", r.canon, by.join(" ")) }
        }).collect()
    }

    /// Whether a read is of a view's rows: of its relation, in a book one of its rules concludes. The same name read in
    /// another book (`step_in[whatwg]` beside a view `step_in[code]`) is another relation's facts, read as they are stored.
    fn unfolds(&self, l: &Lit, views: &HashMap<Sym, Vec<DRule>>) -> bool {
        views.get(&l.rel).is_some_and(|ds| ds.iter().any(|d| unify_into(&self.h, l.persp, d.clause.head.persp, &mut Vec::new())))
    }

    /// A view's rule with every variable renamed to one no other clause holds.
    fn view_rename(&mut self, c: &Clause) -> Clause {
        let mut vs: Vec<Sym> = Vec::new();
        for t in c.head.args.iter().chain([&c.head.persp]) {
            self.h.vars_of(*t, &mut vs);
        }
        for b in &c.body {
            b.vars(&self.h, &mut vs);
        }
        vs.sort();
        vs.dedup();
        let s: Subst = vs.into_iter().map(|x| (x, self.fresh_var("v"))).collect();
        let mut out = c.clone();
        self.view_resolve(&mut out, &s);
        out
    }

    fn view_resolve(&mut self, c: &mut Clause, s: &Subst) {
        let h = &mut self.h;
        let lit = |h: &mut Heap, l: &mut Lit| {
            l.persp = resolve(h, l.persp, s);
            for a in l.args.iter_mut() {
                *a = resolve(h, *a, s);
            }
        };
        lit(h, &mut c.head);
        fn elems(h: &mut Heap, bs: &mut [BodyElem], s: &Subst, lit: &dyn Fn(&mut Heap, &mut Lit)) {
            for b in bs.iter_mut() {
                match b {
                    BodyElem::Pos(l) | BodyElem::Neg(l) => lit(h, l),
                    BodyElem::Bi { l, r, .. } => {
                        *l = resolve(h, *l, s);
                        *r = resolve(h, *r, s);
                    }
                    BodyElem::Agg(a) => {
                        a.result = resolve(h, a.result, s);
                        for t in a.vals.iter_mut().chain(a.keys.iter_mut()) {
                            *t = resolve(h, *t, s);
                        }
                        elems(h, &mut a.body, s, lit);
                    }
                }
            }
        }
        elems(h, &mut c.body, s, &lit);
    }
}
