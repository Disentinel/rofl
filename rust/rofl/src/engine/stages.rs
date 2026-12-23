//! LEMMA STAGES (`cut[fixpointplan](B)`). A book B named so is a world of simpler lemmas: the rules that read or
//! conclude it, with every rule below them, are the lower stage, evaluated first and whole; what they concluded outside
//! B are its lemmas, kept as given facts whose proof is in B; then B's facts are dropped and the rest of the program is
//! evaluated over the lemmas. A lower stage is closed downward, so it reads nothing the upper one concludes, and the
//! answers are the whole world's. `why` stops at a lemma (`[lemma]`).

use super::*;

/// The stage of one evaluation: the rules of the lower stage, the books it cuts.
pub struct Stage {
    pub rules: Rc<FxSet<Sym>>,
    /// the relations its rules conclude: what of them stands outside the cut books is a lemma
    pub heads: FxSet<Sym>,
    /// the heads a rule above the stage reads: only these are lemmas, the rest goes with the cut books
    pub given: FxSet<Sym>,
    pub cut: Vec<Sym>,
    /// the rules of the lower stage whose own cone is widest, said with it
    pub wide: Vec<String>,
}

impl Eval {
    /// Whether the plan cuts a book (`cut[fixpointplan](B)`): the world is evaluated in two stages.
    pub fn staged(&mut self) -> bool {
        !self.cut_books().is_empty()
    }

    /// The books the plan cuts: `cut[fixpointplan](B)`.
    fn cut_books(&mut self) -> Vec<Sym> {
        let (rel, book) = (self.h.intern("cut"), self.h.intern("fixpointplan"));
        let mut out: Vec<Sym> = self.store.rel_persp(&self.h, rel, book).into_iter().filter_map(|f| self.store.args(f).first().and_then(|t| t.as_atom())).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The lower stage of the books the plan cuts: every rule reading or concluding one, and downward from them every
    /// rule concluding what a rule of the stage reads, and beside each every rule concluding what it concludes. None
    /// when the plan cuts nothing.
    /// Where asks prunes the program, the lower stage is the whole program's (`lower_full`), as the cone has it: what is
    /// a lemma does not hang on what is asked.
    pub fn cut_stage(&mut self) -> Option<Stage> {
        let all = self.rules.clone();
        let refs: Vec<&ERule> = all.iter().map(|r| &**r).collect();
        let mut st = self.lower_of(&refs)?;
        if let Some(full) = &self.lower_full {
            let lower: Vec<&ERule> = refs.into_iter().filter(|r| full.contains(&(r.clause.head.rel, r.clause.head.persp.as_atom()))).collect();
            st.heads = lower.iter().map(|r| r.clause.head.rel).collect();
            st.rules = Rc::new(lower.iter().map(|r| r.id).collect());
        }
        // what a rule above reads, and what the world asks, is given
        let asked: Vec<Sym> = self.store.rel_all(&self.h, self.v.asks).into_iter().filter_map(|f| self.store.args(f).first().and_then(|t| t.as_atom())).collect();
        st.given = all.iter().filter(|r| !st.rules.contains(&r.id)).flat_map(|r| r.clause.body.iter().flat_map(BodyElem::lits_deep).map(|l| l.rel).collect::<Vec<_>>()).chain(asked).filter(|rel| st.heads.contains(rel)).collect();
        Some(st)
    }

    /// The lower stage of the whole program, by the relation and book of each rule's head, noted before asks prunes it.
    pub(super) fn note_lower_full(&mut self, rules: &[ERule]) {
        let refs: Vec<&ERule> = rules.iter().collect();
        self.lower_full = None;
        self.lower_full = self.lower_of(&refs).map(|st| rules.iter().filter(|r| st.rules.contains(&r.id)).map(|r| (r.clause.head.rel, r.clause.head.persp.as_atom())).collect());
    }

    fn lower_of(&mut self, rules: &[&ERule]) -> Option<Stage> {
        let cut = self.cut_books();
        if cut.is_empty() || self.well_founded {
            return None;
        }
        let rules: Vec<&ERule> = rules.iter().copied().filter(|r| r.safe && r.clause.head.temporal != Temporal::Next).collect();
        let mut by_head: HashMap<Sym, Vec<usize>> = HashMap::new();
        for (i, r) in rules.iter().enumerate() {
            by_head.entry(r.clause.head.rel).or_default().push(i);
        }
        let cut_rels: HashSet<Sym> = rules.iter().filter(|r| r.clause.head.persp.as_atom().is_some_and(|b| cut.contains(&b))).map(|r| r.clause.head.rel).collect();
        let mut taken = vec![false; rules.len()];
        let mut todo: Vec<usize> = Vec::new();
        for (i, r) in rules.iter().enumerate() {
            let head = r.clause.head.persp.as_atom().is_some_and(|b| cut.contains(&b));
            let reads = r.clause.body.iter().flat_map(BodyElem::lits_deep).any(|l| match l.persp.as_atom() {
                Some(b) => cut.contains(&b),
                None => cut_rels.contains(&l.rel) || cut.iter().any(|b| self.store.any_in(&self.h, l.rel, *b)),
            });
            if head || reads {
                taken[i] = true;
                todo.push(i);
            }
        }
        if todo.is_empty() {
            return None;
        }
        let below = |seeds: &[usize]| -> Vec<bool> {
            let mut taken = vec![false; rules.len()];
            let mut todo = seeds.to_vec();
            for &i in seeds {
                taken[i] = true;
            }
            while let Some(i) = todo.pop() {
                // a relation is below or above whole: every rule concluding it goes with the one taken
                let head = &rules[i].clause.head;
                for &j in by_head.get(&head.rel).into_iter().flatten() {
                    if !taken[j] && rules[j].clause.head.persp == head.persp {
                        taken[j] = true;
                        todo.push(j);
                    }
                }
                for l in rules[i].clause.body.iter().flat_map(BodyElem::lits_deep) {
                    for &j in by_head.get(&l.rel).into_iter().flatten() {
                        let same_book = match (l.persp.as_atom(), rules[j].clause.head.persp.as_atom()) {
                            (Some(x), Some(y)) => x == y,
                            _ => true,
                        };
                        if same_book && !taken[j] {
                            taken[j] = true;
                            todo.push(j);
                        }
                    }
                }
            }
            taken
        };
        let taken = below(&todo);
        // what pulls the most into the lower stage: the seeds whose own cone is widest
        let mut wide: Vec<(usize, usize)> = todo.iter().map(|&i| (below(&[i]).iter().filter(|t| **t).count(), i)).collect();
        wide.sort_unstable_by(|a, b| b.cmp(a));
        let wide: Vec<String> = wide
            .iter()
            .take(3)
            .map(|(n, i)| {
                let h = &rules[*i].clause.head;
                let book = h.persp.as_atom().map(|b| format!("[{}]", self.h.name(b))).unwrap_or_default();
                format!("{}{} ({} rules)", self.h.name(h.rel), book, n)
            })
            .collect();
        let lower: Vec<&&ERule> = rules.iter().zip(&taken).filter(|(_, t)| **t).map(|(r, _)| r).collect();
        let heads = lower.iter().map(|r| r.clause.head.rel).collect();
        let rules = Rc::new(lower.iter().map(|r| r.id).collect());
        Some(Stage { rules, heads, given: FxSet::default(), cut, wide })
    }




    /// Whether a fact is a lemma: given, in a relation the lower stage concludes.
    pub(super) fn is_lemma(&mut self, id: FactId) -> bool {
        let r = self.store.rec(id);
        if !r.base() {
            return false;
        }
        let key = (self.rules.len(), self.cut_books());
        if self.lemma_heads.as_ref().is_none_or(|(k, _)| *k != key) {
            let heads = self.cut_stage().map(|st| Rc::new(st.heads)).unwrap_or_default();
            self.lemma_heads = Some((key, heads));
        }
        self.lemma_heads.as_ref().is_some_and(|(_, h)| h.contains(&r.rel))
    }

    /// What `why` says of a lemma's place, `File:Line` or empty where the plan names no site; none when `id` is no lemma.
    pub fn lemma_mark(&mut self, id: FactId) -> Option<String> {
        (self.store.alive(id) && self.is_lemma(id)).then(|| self.lemma_site(id).unwrap_or_default())
    }

    /// Where a lemma stands, by the plan's `site[fixpointplan](Rel, Book)`: the first fact of `Rel[Book]` whose first
    /// argument is one of the lemma's, its other arguments joined by `:` (`at[tree](N, File, Line)`: `File:Line`).
    pub(super) fn lemma_site(&mut self, id: FactId) -> Option<String> {
        let args: Vec<Term> = self.store.args(id).to_vec();
        args.into_iter().find_map(|a| self.site_of(a)).map(|rest| rest.join(":"))
    }

    /// Where the plan's `site[fixpointplan](Rel, Book)` places a term: the other arguments of the first fact of
    /// `Rel[Book]` whose first argument it is (`at[tree](N, File, Line)`: `[File, Line]`); none for a term no site names.
    pub fn site_of(&mut self, a: Term) -> Option<Vec<String>> {
        if !matches!(a.kind(), TermK::Atom(_) | TermK::Str(_)) { return None; }
        let (rel, book) = (self.h.intern("site"), self.h.intern("fixpointplan"));
        let site: Vec<(Sym, Sym)> = self
            .store
            .rel_persp(&self.h, rel, book)
            .into_iter()
            .filter_map(|f| match self.store.args(f) {
                [r, b] => Some((r.as_atom()?, b.as_atom()?)),
                _ => None,
            })
            .collect();
        for (r, b) in site {
            // (a relation the store keeps no index of is walked)
            let fs = self.store.arg_matches(&self.h, r, Some(b), 3, &[0], &[a]).unwrap_or_else(|| self.store.rel_persp(&self.h, r, b));
            if let Some(&f) = fs.iter().find(|&&f| self.store.alive(f) && self.store.args(f).len() == 3 && self.store.args(f)[0] == a) {
                return Some(self.store.args(f)[1..].iter().map(|t| match t.kind() {
                    TermK::Str(s) => self.h.name(s).to_string(),
                    _ => self.h.canon(*t),
                }).collect());
            }
        }
        None
    }

    /// Where the plan's site places each of these names (`site_of`): mesh keeps the cut book, so the store holds them.
    pub fn sites_of(&mut self, names: &[String]) -> Vec<(String, Vec<String>)> {
        // (a node a scanner names by a string, as rs_tree does, is said quoted in the answer)
        names.iter().filter_map(|v| {
            let t = match v.strip_prefix('"').and_then(|q| q.strip_suffix('"')) {
                Some(q) => Term::str(self.h.syms.find(q)?),
                None => Term::atom(self.h.syms.find(v)?),
            };
            self.site_of(t).map(|at| (v.clone(), at))
        }).collect()
    }

    /// Of the records of facts gone, those the cut dropped (`cut_away`): an evaluation of the files anew leaves them too.
    pub fn gone_by_the_cut(&mut self) -> usize {
        let Some(st) = self.cut_stage() else { return 0 };
        (0..self.store.len_ids()).filter(|&id| {
            let r = self.store.rec(id);
            r.dead() && (st.cut.contains(&r.persp) || (!r.base() && st.heads.contains(&r.rel) && !st.given.contains(&r.rel)))
        }).count()
    }

    /// Why a retraction of these facts is refused here: the world cut a book and holds lemmas, given facts no file
    /// names, whose proof is gone, so nothing could take out the lemmas a fact taken out had proved. A fact of a
    /// relation no rule of the lower stage reads or concludes proved no lemma, so taking it out leaves none behind (a runtime assumption read above the cut).
    pub fn refuses_retracting(&mut self, facts: Option<&[FactId]>) -> Option<String> {
        let st = self.cut_stage()?;
        // (mesh evaluates a world with its cut books whole: what they prove is then proved again, not given)
        if st.cut.iter().any(|&b| self.store.book_base_outside(b, &Default::default())) {
            return None;
        }
        let held = st.heads.iter().any(|&rel| self.store.rel_all(&self.h, rel).into_iter().any(|f| self.store.rec(f).base()));
        if let (true, Some(facts)) = (held, facts) {
            let read: FxSet<Sym> = self.rules.iter().filter(|r| st.rules.contains(&r.id)).flat_map(|r| r.clause.body.iter().flat_map(BodyElem::lits_deep).map(|l| l.rel).collect::<Vec<_>>()).collect();
            if facts.iter().all(|&f| { let rel = self.store.rec(f).rel; !read.contains(&rel) && !st.heads.contains(&rel) }) {
                return None;
            }
        }
        held.then(|| {
            let books: Vec<String> = st.cut.iter().map(|b| format!("[{}]", self.h.name(*b))).collect();
            format!("the world cut {} and holds the lemmas proved from it: a fact taken out would leave the lemmas it proved; evaluate the files anew", books.join(" "))
        })
    }
}

