//! WHY AN ATOM IS UNKNOWN THAT RESTS ON ITS OWN NEGATION: the alternating fixpoint left it undefined, so no row says
//! how; the firings that would conclude it are found over the rows, its premises undefined too told in their turn, until
//! the circle closes, and the atoms the telling met are the unfounded set.
use super::*;
use crate::reflect::BodyElem;
use crate::term::{Subst, Sym};

/// A firing told: its rule, and each premise.
pub(super) type Firing = (Sym, Vec<Prem>);

#[derive(Clone)]
pub(super) enum Prem {
    /// a fact the world holds, or the `unknown` row of an undefined atom
    Fact(u64),
    /// a fact no worker holds (one answered on demand): its text
    Said(String),
    Undefined(String, u64),
    Fails(String),
    Builtin(String),
}

/// The atoms left undefined: each by its key, its `unknown` row; and by relation, for a premise to match.
#[derive(Default)]
pub(super) struct Paradox {
    rows: HashMap<String, u64>,
    atoms: HashMap<u64, (String, String)>,
    pub(super) by_rel: HashMap<String, Vec<Vec<val::Val>>>,
    firings: HashMap<u64, std::rc::Rc<Vec<Firing>>>,
    hit: std::collections::BTreeSet<String>,
}

/// The atoms whose firings are weighed to say the lowest: past it a firing is told as found.
const WEIGHED: usize = 10_000;

impl<'a> Why<'a> {
    fn paradox(&mut self) -> &mut Paradox {
        if self.paradox.is_none() {
            let mut p = Paradox::default();
            let d = val::dict();
            for (i, r) in self.prog.rels.iter().enumerate().filter(|(_, r)| r.name.starts_with("unknown[") && r.arity == 1) {
                let book = &r.name["unknown".len()..];
                for sh in self.sets {
                    for row in sh[i].held() {
                        let (name, args) = match d.get(row[0]) {
                            Some(val::Entry::Func(n, a)) => (d.text(n), a.to_vec()),
                            _ => (d.text(row[0]), Vec::new()),
                        };
                        let Some(rel) = name.map(|n| format!("{n}{book}")) else { continue };
                        let mut key = rel.clone();
                        let of: Vec<String> = args.iter().map(|a| { let mut t = String::new(); d.canon(*a, &mut t); t }).collect();
                        key.push_str(&format!("({})", of.join(",")));
                        let f = crate::mesh::eval::fid(i, row);
                        p.atoms.insert(f, (rel.clone(), key.clone()));
                        p.rows.insert(key, f);
                        p.by_rel.entry(rel).or_default().push(args);
                    }
                }
            }
            self.paradox = Some(p);
        }
        self.paradox.as_mut().unwrap()
    }

    /// The firings that would conclude the atom of the `unknown` row `f`; none for a row that is given.
    fn undefined_firings(&mut self, f: u64) -> std::rc::Rc<Vec<Firing>> {
        if let Some(x) = self.paradox().firings.get(&f) {
            return x.clone();
        }
        let found = self.find_firings(f).unwrap_or_default();
        let found = std::rc::Rc::new(found);
        self.paradox().firings.insert(f, found.clone());
        found
    }

    fn find_firings(&mut self, f: u64) -> Option<Vec<Firing>> {
        let key = self.paradox().atoms.get(&f)?.1.clone();
        let by_rel = std::mem::take(&mut self.paradox().by_rel);
        let (prog, sets) = (self.prog, self.sets);
        let made = self.made.take();
        let Some(s) = self.session.as_deref_mut() else {
            self.paradox().by_rel = by_rel;
            return None;
        };
        let e = &mut s.eval;
        let mut counter = e.rename_counter;
        let mut rows = crate::mesh::wn::Rows::over(e, prog, sets, made).undefined(&by_rel);
        let got = rows.e.parse_lit(&key).ok().and_then(|lit| crate::wn::undefined_firings(&mut rows, &lit, &mut counter).ok());
        self.made = Some(rows.keep());
        let h = &mut s.eval.h;
        let mut text = |b: &BodyElem| match b {
            BodyElem::Pos(l) | BodyElem::Neg(l) => {
                let mut k = String::new();
                crate::store::resolved_lit_key(h, l.rel, l.persp, &l.args, &Subst::default(), &mut k);
                k
            }
            BodyElem::Bi { op, l, r } => format!("{} {} {}", h.canon(*l), h.name(*op), h.canon(*r)),
            BodyElem::Agg(_) => String::new(),
        };
        let said: Vec<(Sym, Vec<(String, BodyElem)>)> = got?.into_iter().map(|(r, body)| (r, body.into_iter().map(|b| (text(&b), b)).collect())).collect();
        self.paradox().by_rel = by_rel;
        Some(said.into_iter().map(|(r, body)| {
            let prems = body.into_iter().map(|(t, b)| {
                let undefined = self.paradox().rows.get(&t).copied();
                match b {
                    BodyElem::Pos(_) => match undefined.or_else(|| self.direct(&t).map(|x| x.0)) {
                        Some(f) => Prem::Fact(f),
                        None => Prem::Said(t),
                    },
                    BodyElem::Neg(_) => match undefined {
                        Some(f) => Prem::Undefined(t, f),
                        None => Prem::Fails(t),
                    },
                    _ => Prem::Builtin(t),
                }
            }).collect();
            (r, prems)
        }).collect())
    }

    /// The firings of `f`, the lowest first: one that rests on no undefined atom it does not negate, then one above it.
    fn weighed(&mut self, f: u64) -> Vec<Firing> {
        let mine = self.undefined_firings(f);
        if mine.len() < 2 {
            return mine.to_vec();
        }
        let on = |me: &mut Self, x: &Firing| -> Vec<u64> {
            x.1.iter().filter_map(|p| match p { Prem::Fact(g) if me.paradox().atoms.contains_key(g) => Some(*g), _ => None }).collect()
        };
        let mut below: HashMap<u64, Vec<Vec<u64>>> = HashMap::default();
        let mut todo = vec![f];
        while let Some(a) = todo.pop() {
            if below.len() >= WEIGHED || below.contains_key(&a) {
                continue;
            }
            let fs = self.undefined_firings(a);
            let reads: Vec<Vec<u64>> = fs.iter().map(|x| on(self, x)).collect();
            todo.extend(reads.iter().flatten());
            below.insert(a, reads);
        }
        let mut high: HashMap<u64, u32> = HashMap::default();
        let of = |high: &HashMap<u64, u32>, r: &[u64]| r.iter().map(|g| high.get(g).copied()).try_fold(0, |m, h| Some(m.max(h?)));
        loop {
            let new: Vec<(u64, u32)> = below.iter().filter(|(a, _)| !high.contains_key(a)).filter_map(|(a, rs)| Some((*a, rs.iter().filter_map(|r| of(&high, r)).min()? + 1))).collect();
            if new.is_empty() {
                break;
            }
            high.extend(new);
        }
        let mut out: Vec<(u32, String, Firing)> = mine.iter().map(|x| {
            let r = on(self, x);
            let name = self.session.as_ref().map(|s| s.eval.h.name(x.0).to_string()).unwrap_or_default();
            (of(&high, &r).unwrap_or(u32::MAX), name, x.clone())
        }).collect();
        out.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        out.into_iter().map(|x| x.2).collect()
    }

    /// The `unknown` row `f`, told by a rule that concludes it: its atom is one of the set the telling met.
    pub(super) fn meets(&mut self, rel: u32, f: u64) {
        if self.prog.rels[rel as usize].name.starts_with("unknown[") {
            if let Some((_, key)) = self.paradox().atoms.get(&f).cloned() {
                self.paradox().hit.insert(key);
            }
        }
    }

    /// Whether `f` is the `unknown` row of an atom some firing would conclude.
    pub(super) fn is_paradox(&mut self, rel: u32, f: u64) -> bool {
        self.prog.rels[rel as usize].name.starts_with("unknown[") && self.session.is_some() && !self.undefined_firings(f).is_empty()
    }

    pub(super) async fn tell_undefined(wp: Wp<'a>, f: u64, head: String, depth: usize, all: bool) {
        let mut me = wp.get();
        if me.path.contains(&f) {
            return me.line(depth, &format!("{head} [cycle]"));
        }
        if !me.seen.insert(f) {
            return me.line(depth, &format!("{head} [above]"));
        }
        me.path.insert(f);
        let key = me.paradox().atoms[&f].1.clone();
        me.paradox().hit.insert(key);
        let firings = me.weighed(f);
        let n = firings.len();
        for (k, (rule, prems)) in firings.into_iter().enumerate() {
            let rule = me.session.as_ref().map(|s| s.eval.h.name(rule).to_string()).unwrap_or_default();
            let mut at = depth + 1;
            if k == 0 {
                me.line(depth, &format!("{head}  <= {rule} @tick 0"));
            } else if depth > 0 {
                break;
            } else if !all {
                let q = me.query.clone();
                me.line(1, &format!("[{} more derivation{}: why all {q}]", n - 1, if n == 2 { "" } else { "s" }));
                break;
            } else {
                me.line(1, &format!("#{} <= {rule} @tick 0 [another derivation]", k + 1));
                at += 1;
            }
            for p in prems {
                match p {
                    Prem::Fact(g) => call!(me, wp, Why::tell(wp, g, at, all)),
                    Prem::Said(t) => me.line(at, &t),
                    Prem::Undefined(t, g) => {
                        me.line(at, &format!("not {t} [undefined]"));
                        call!(me, wp, Why::tell(wp, g, at + 1, all));
                    }
                    Prem::Fails(t) => me.fails(at, &t),
                    Prem::Builtin(t) => me.line(at, &format!("{t} [builtin]")),
                }
            }
        }
        me.path.remove(&f);
    }

    /// The atoms the telling met: the circle that left the one asked undefined.
    pub(super) fn unfounded(&mut self) {
        let Some(hit) = self.paradox.as_ref().map(|p| p.hit.iter().cloned().collect::<Vec<_>>()).filter(|h| !h.is_empty()) else { return };
        self.line(0, &format!("unfounded set: {}", hit.join(", ")));
    }
}
