//! LOADING A ROFL PROGRAM INTO THE ENGINE, which is the last thing that made
//! the port an accelerator rather than an engine.
//!
//! Until this file, `open()` meant `open(seed)`: the only way into the Rust
//! world was a snapshot the TypeScript kernel had already produced, so the
//! port could not be handed to anyone without handing them the pair. The
//! parser closed half of that (`rofl_parse`); this closes the other half by
//! porting `Rofl.load` (src/api.ts:268) and `addClause` (src/api.ts:481).
//!
//! WHAT A LOAD IS, AND WHY IT IS NOT "PARSE AND INSERT". Every check below is
//! load-bearing and each was paid for on the JS side; a port that kept the
//! parsing and dropped the door would accept programs the reference refuses
//! and would do it silently, which is the worst available outcome for a second
//! implementation. In order:
//!
//!   * THE KERNEL CLAIM. `$kernel_authority` as the FIRST clause of the FIRST
//!     load says the text is the kernel's own. Both conditions carry weight —
//!     a file cannot slip it in halfway, and it can only be made into a store
//!     holding nothing but the bootstrap tables. A second claim is REFUSED
//!     rather than ignored, because silently dropping it would let a program
//!     believe it is privileged when it is not.
//!   * THE `$` RING, IN BOTH SLOTS. A caller may not spell a `$` PRINCIPAL
//!     (`check_who`) and a clause may not write a `$` LEDGER the author typed
//!     (`check_kernel_book`). Same sentence, two slots.
//!   * ARITY. A kernel relation written at a width the kernel does not read it
//!     at is a CRASH on the JS side, not an inertness — the readers
//!     destructure positionally. It is refused at the door there and here.
//!   * ORDERABILITY. A negation no premise ever binds is refused, but ONLY
//!     when the head is range-restricted, because an unsafe head is already
//!     the audit's business and refusing it here would take away the programs
//!     that audit needs to find.
//!   * NOBODY MAY GRANT THE KERNEL. `authority(P, $anything)` from a program
//!     would be a program electing itself into the ring it is outside of.
//!
//! AND WHAT IS DELIBERATELY *NOT* REFUSED: a forgery. It is AUDITED, not
//! rejected — `forged[audit]` has to be plantable or it can never be shown to
//! fire, and a gate that cannot be made red is indistinguishable from an
//! absent one. The kernel reports; the host decides to stop.
//!
//! ATOMICITY: a load that produces any diagnostic restores the store it
//! started from, so a rejected program leaves nothing behind. That is a
//! `Store` clone, which is the same copy `fork` makes.

use std::collections::HashMap;

use crate::store::FactId;

use crate::cell::AggOp;
use crate::engine::{plan_body, plan_elems, plan_order, Eval};
use crate::reflect::{
    annotate_aggs, canon_clause, encode_dominance, encode_rule, is_kernel_ledger, register_persp,
    resolve_clause_books, sealed_bodies, Agg, BodyElem, Clause, Lit, Temporal, Vocab,
};
use crate::rofl_parse::{self, Book, Tense};
use crate::store::{F_BASE, F_FROZEN, F_TICK};
use crate::term::{Heap, Sym, Term, TermK};

pub const KERNEL_CLAIM: &str = "$kernel_authority";

/// `LoadResult` (src/api.ts). A refusal is a LIST of diagnostics, not one
/// message: a program with three bad clauses should hear about all three.
pub struct Loaded {
    pub ok: bool,
    pub diagnostics: Vec<String>,
    /// Clauses actually admitted. Zero on a refusal, by construction.
    pub admitted: usize,
    /// What `Session::facts_of` reads of the text, read as it was loaded: the base facts it gave, each once, in its
    /// order, and the text of every clause that is not a ground fact of now
    pub facts: Vec<FactId>,
    pub rules: String,
}

/// One parsed clause, in the engine's own vocabulary.
///
/// THIS USED TO INTERN EVERY NAME IN THE PROGRAM, because `rofl_parse` carried
/// a `String` per name and something had to turn it into a `Sym`. The parser
/// interns directly now, so the terms arrive finished and what is left is the
/// part that was always this function's job: turning a SOURCE literal into an
/// ENGINE one, where a book resolves and a tense becomes a `Temporal`.
///
/// The move was worth 5 to 7 per cent of a load, measured by running both
/// builds at once — not the three fifths its share of the profile implied. See
/// the note on `rofl_parse::Term` for why a share is not a saving.
///
/// The two clause types stay separate even though the terms are now shared.
/// `rofl_parse::Clause` is what the SOURCE says — a book that is absent is
/// different from a book that is `main` — and `reflect::Clause` is what the
/// engine runs. Collapsing them would put the parser inside the evaluator's
/// type and make a syntax change an evaluator change.
pub fn to_clause(h: &mut Heap, v: &Vocab, c: &rofl_parse::Clause) -> Result<Clause, String> {
    if c.lattice.is_some() {
        return Err(format!("{} is a lattice declaration, not a clause", rofl_parse::decl_text(h, c)));
    }
    if c.dom.is_some() {
        return Err(format!("dominance {}: a dominance rule is loaded with its program, not asserted", h.name(c.head.rel)));
    }
    let head = to_lit(h, v, &c.head)?;
    let body = to_body(h, v, &c.body)?;
    let mut c = Clause { head, body };
    annotate_aggs(h, &mut c);
    Ok(c)
}

fn to_body(h: &mut Heap, v: &Vocab, es: &[rofl_parse::Elem]) -> Result<Vec<BodyElem>, String> {
    let mut body = Vec::with_capacity(es.len());
    for e in es {
        body.push(match e {
            rofl_parse::Elem::Pos(l) => BodyElem::Pos(to_lit(h, v, l)?),
            rofl_parse::Elem::Neg(l) => BodyElem::Neg(to_lit(h, v, l)?),
            rofl_parse::Elem::Builtin(op, l, r) => {
                let (l, r) = (canon_sets(h, v, *l), canon_sets(h, v, *r));
                BodyElem::Bi { op: *op, l, r }
            }
            rofl_parse::Elem::Agg(a) => {
                let op = AggOp::from_name(h.name(a.op)).ok_or("aggregate: no such operation")?;
                BodyElem::Agg(Box::new(Agg {
                    op,
                    result: a.res,
                    vals: a.vals.iter().map(|t| canon_sets(h, v, *t)).collect(),
                    keys: a.keys.iter().map(|t| canon_sets(h, v, *t)).collect(),
                    body: to_body(h, v, &a.body)?,
                    at: 0,
                    shared: Vec::new(),
                }))
            }
        });
    }
    Ok(body)
}

/// A term as the program means it: every ground set its canonical value.
pub fn canon_sets(h: &mut Heap, v: &Vocab, t: Term) -> Term {
    crate::cell::canon_set_literals(h, v, &mut Default::default(), t)
}

fn to_lit(h: &mut Heap, v: &Vocab, l: &rofl_parse::Lit) -> Result<Lit, String> {
    // `persp_explicit` is what `check_kernel_book` reads, so it must record
    // whether the AUTHOR typed a bracket — not whether the clause ends up with
    // a book, which after `resolve_clause_books` is always true.
    let (persp, explicit) = match l.book {
        Book::Bare => (Term::atom(v.main), false),
        Book::Named(n) => (Term::atom(n), true),
        Book::Var(n) => (Term::var(n), true),
    };
    Ok(Lit {
        rel: l.rel,
        persp,
        persp_explicit: explicit,
        args: l.args.iter().map(|t| canon_sets(h, v, *t)).collect(),
        temporal: match l.tense {
            Tense::Now => Temporal::Now,
            Tense::Init => Temporal::Init,
            Tense::Next => Temporal::Next,
        },
    })
}

// ------------------------------------------------------------------ the door

/// `checkKernelBook` (src/api.ts:446). DELIBERATELY NARROW: it fires on a
/// bracket the author typed and says nothing about a bare `concludes(r, x).`,
/// which the resolver also sends into the kernel's book. Typing `[$kernel]` is
/// reaching for the kernel's book on purpose; a bare kernel-vocabulary fact is
/// somebody who did not know the relation HAD a book, and refusing that would
/// delete a property this kernel documents and tests.
fn check_kernel_book(h: &Heap, c: &Clause) -> Option<String> {
    let p = c.head.persp.as_atom()?;
    if !c.head.persp_explicit || !is_kernel_ledger(h, p) {
        return None;
    }
    let kind = if c.body.is_empty() { "fact" } else { "rule" };
    Some(format!(
        "{kind} {}: '$' marks a kernel ledger and cannot be written by a program: {}",
        canon_clause(h, c),
        h.name(p)
    ))
}

/// `checkWho` (src/api.ts:403). `$` marks a kernel principal and a caller
/// outside the ring may not claim one.
fn check_who(h: &Heap, who: Option<&str>, c: &Clause) -> Option<String> {
    let w = who?;
    if w == "user" || !w.starts_with('$') {
        return None;
    }
    Some(format!(
        "assertion by '{w}' rejected: '$' marks a kernel principal and cannot be claimed by a caller: {}",
        canon_clause(h, c)
    ))
}

/// `checkArity` (src/api.ts). A CRASH GATE, not tidiness: the kernel's readers
/// destructure positionally, so a row of the wrong width dereferences nothing
/// on the JS side rather than sitting inert.
///
/// A PREMISE HAS AN ARITY TOO, and both engines read only the head until
/// 2026-09-12: `w(F, R) :- derived_by[$kernel](F, R).` loaded clean on both and
/// answered zero, `derived_by` being arity three, with no diagnostic and
/// nothing from `undefined_premise[audit]`, which reads a relation NAME and
/// this name is correct. The gate inherited the shape of the crashes it was
/// built to stop -- a premise cannot crash a reader, it just matches nothing
/// for ever.
fn check_arity(h: &Heap, v: &Vocab, c: &Clause) -> Option<String> {
    let kind = if c.body.is_empty() { "fact" } else { "rule" };
    let at = |l: &Lit, where_: &str| -> Option<String> {
        let want = v.arity_of(l.rel)?;
        if l.args.len() == want {
            return None;
        }
        Some(format!(
            "{kind} {}: '{}' is a kernel relation of arity {want}, written here with {}{where_}",
            canon_clause(h, c),
            h.name(l.rel),
            l.args.len()
        ))
    };
    if let Some(d) = at(&c.head, "") {
        return Some(d);
    }
    for b in &c.body {
        let d = match b {
            BodyElem::Pos(l) => at(l, " in a premise"),
            BodyElem::Neg(l) => at(l, " in a negated premise"),
            BodyElem::Bi { .. } => None,
            BodyElem::Agg(_) => b.lits_deep().into_iter().find_map(|l| at(l, " inside an aggregate")),
        };
        if d.is_some() {
            return d;
        }
    }
    None
}

/// `'@next' is not allowed in rule bodies` — src/parser.ts refuses it while it
/// parses; here the door does, for the outer body and an aggregate's alike.
fn check_next_in_body(h: &Heap, c: &Clause) -> Option<String> {
    let nexted = c.body.iter().flat_map(|b| b.lits_deep()).any(|l| l.temporal == Temporal::Next);
    nexted.then(|| format!("rule {}: '@next' is not allowed in rule bodies", canon_clause(h, c)))
}

/// A rank over a tuple reads its subject from outside, a constant or a
/// variable bound before it, with no direction; each key is a variable or a
/// constant, in `asc(..)` or `desc(..)` for its direction.
fn check_rank_tuple(h: &Heap, a: &Agg, before: &[Sym]) -> Option<String> {
    for p in &a.vals {
        let bound_before = matches!(p.kind(), TermK::Var(n) if before.contains(&n));
        if brk!("rank_door_subject_wrapped" => false; crate::cell::key_dir(h, *p).1) {
            return Some(format!("rank's subject has no direction, only its keys do: {}", h.canon(*p)));
        }
        if !bound_before && !matches!(p.kind(), TermK::Int(_) | TermK::Atom(_) | TermK::Str(_)) {
            return Some(format!("rank's subject is a constant or a variable bound before it, not {}", h.canon(*p)));
        }
    }
    for k in &a.keys {
        let inner = match (crate::cell::key_dir(h, *k).1, k.kind()) {
            (true, TermK::Func(f)) => h.fargs(f)[0],
            _ => *k,
        };
        if brk!("rank_door_key_compound" => false; inner.is_func()) {
            return Some(format!("a rank key is a variable or a constant, in asc(..) or desc(..) for its direction, not {}", h.canon(*k)));
        }
    }
    None
}

/// THE DOOR OF AN AGGREGATE: pure functions of the clause, run before any
/// write. The per-operation shape (a key on sum, none on count, one value on
/// min) is NOT here: it is safety.rofl's judgement, so that file is what a
/// wrong shape is refused by.
fn check_aggregates(h: &Heap, c: &Clause) -> Option<String> {
    for (k, b) in c.body.iter().enumerate() {
        let BodyElem::Agg(a) = b else { continue };
        let canon = || canon_clause(h, c);
        let (_, _, _, before) = plan_elems(h, &[], &c.body[..k], &[], &[]);
        // A THRESHOLD READS N: an integer, or a variable bound before it.
        if a.op == AggOp::AtLeast {
            let bound_before = matches!(a.result.kind(), TermK::Var(n) if before.contains(&n));
            if brk!("thr_door_n" => false && !bound_before && !matches!(a.result.kind(), TermK::Int(_));
                    !bound_before && !matches!(a.result.kind(), TermK::Int(_))) {
                return Some(format!(
                    "rule {}: at_least's threshold is an integer or a variable bound before it, not {}",
                    canon(),
                    h.canon(a.result)
                ));
            }
        } else if a.result.is_func() {
            return Some(format!("rule {}: an aggregate's result is a variable or a constant", canon()));
        }
        // QUANTILE'S PERCENT AND RANK'S SUBJECT are read from outside, like
        // a threshold's N: an integer, or a variable bound before it. The
        // count of terms is safety.rofl's (`param_and_value`).
        if a.rank_tuple() {
            if let Some(why) = check_rank_tuple(h, a, &before) {
                return Some(format!("rule {}: {why}", canon()));
            }
        } else if a.op.params() == 1 && a.vals.len() == 2 {
            let p = a.vals[0];
            let bound_before = matches!(p.kind(), TermK::Var(n) if before.contains(&n));
            let what = if a.op == AggOp::Quantile { "quantile's percent" } else { "rank's subject" };
            if brk!("hol_door_param" => false && !bound_before; !bound_before && !matches!(p.kind(), TermK::Int(_))) {
                return Some(format!(
                    "rule {}: {what} is an integer or a variable bound before it, not {}",
                    canon(),
                    h.canon(p)
                ));
            }
            if let (AggOp::Quantile, TermK::Int(n)) = (a.op, p.kind()) {
                if brk!("hol_door_percent_range" => false; !(0..=100).contains(&n)) {
                    return Some(format!("rule {}: quantile's percent is an integer from 0 to 100, not {n}", canon()));
                }
            }
        }
        if let (TermK::Var(r), false) = (a.result.kind(), a.op == AggOp::AtLeast) {
            let mut inner = Vec::new();
            a.inner_vars(h, &mut inner);
            if inner.contains(&r) {
                return Some(format!("rule {}: '{}' is the aggregate's result and also appears inside it", canon(), h.name(r)));
            }
        }
        if a.body.iter().any(|x| matches!(x, BodyElem::Agg(_))) {
            return Some(format!("rule {}: an aggregate inside an aggregate is not supported", canon()));
        }
        // WRITTEN ORDER DECIDES CORRELATION, so a variable the aggregate
        // shares must not be bound only after it: whether an empty group
        // reads 0 would then depend on where a premise is written.
        for v in &a.shared {
            if before.contains(v) {
                continue;
            }
            for later in &c.body[k + 1..] {
                if let Some(by) = binder_of(h, later, *v) {
                    let n = h.name(*v);
                    return Some(format!(
                        "rule {}: {n} is bound by {by} after the aggregate, so whether the aggregate is asked per {n} \
                         or groups by {n} would depend on where it is written; bind {n} before the aggregate (an empty \
                         group then counts 0) or leave {n} to the aggregate (only groups with members appear)",
                        canon()
                    ));
                }
            }
        }
        // AN INNER NEGATION MUST BE ORDERABLE INSIDE, over what the inner
        // body and the premises before the aggregate bind.
        let mut outside: Vec<Sym> = Vec::new();
        for t in a.vals.iter().chain(a.keys.iter()) {
            h.vars_of(*t, &mut outside);
        }
        for t in c.head.args.iter().chain(std::iter::once(&c.head.persp)) {
            h.vars_of(*t, &mut outside);
        }
        for (j, x) in c.body.iter().enumerate() {
            if j != k {
                x.vars(h, &mut outside);
            }
        }
        let (_, stuck, _, bound) = plan_elems(h, &[], &a.body, &before, &outside);
        if let Some(i) = stuck {
            if let BodyElem::Neg(l) = &a.body[i] {
                return Some(format!("{} inside the aggregate", stuck_message(h, c, l, &bound)));
            }
        }
    }
    None
}

/// What would bind `v` in a later element: a positive premise, an `=` or
/// `is`, or another aggregate. A negation or a comparison never binds.
fn binder_of(h: &Heap, b: &BodyElem, v: Sym) -> Option<String> {
    let mut vs = Vec::new();
    match b {
        BodyElem::Pos(l) => {
            b.vars(h, &mut vs);
            vs.contains(&v).then(|| format!("{}/{}", h.name(l.rel), l.args.len()))
        }
        BodyElem::Bi { op, .. } if matches!(h.name(*op), "=" | "is") => {
            b.vars(h, &mut vs);
            vs.contains(&v).then(|| format!("'{}'", h.name(*op)))
        }
        BodyElem::Agg(a) => {
            if a.op != AggOp::AtLeast {
                h.vars_of(a.result, &mut vs);
            }
            vs.extend(a.shared.iter().copied());
            vs.contains(&v).then(|| "another aggregate".to_string())
        }
        BodyElem::Bi { .. } | BodyElem::Neg(_) => None,
    }
}

/// A SET HAS ONE SPELLING, and a set written with a variable has none until
/// it is bound: `set(Y, b)` matches `set(a, b)` and not `set(b, c)`, by the
/// order the variables fall in. So one stands only where the kernel makes it
/// canonical as it reads it: the value of a head (a join's contribution;
/// any other head is refused by the safety pass, which knows the lattices)
/// and an operand of `subset` or the right of `in`. `checkSetPatterns`
/// (src/api.ts) says the same words.
fn check_set_patterns(h: &Heap, v: &Vocab, c: &Clause) -> Option<String> {
    if brk!("set_pattern_admitted" => true; false) {
        return None;
    }
    let (hl, n) = (&c.head, c.head.args.len());
    let head = hl.args.iter().enumerate().find_map(|(i, a)| {
        if i + 1 == n { crate::cell::open_set_below(h, v, *a) } else { crate::cell::open_set(h, v, *a) }
    });
    let found = head.or_else(|| body_open_set(h, v, &c.body));
    found.map(|t| set_pattern_message(h, &canon_clause(h, c), t))
}

fn body_open_set(h: &Heap, v: &Vocab, body: &[BodyElem]) -> Option<Term> {
    use crate::cell::{open_set, open_set_below};
    body.iter().find_map(|b| match b {
        BodyElem::Pos(l) | BodyElem::Neg(l) => l.args.iter().find_map(|a| open_set(h, v, *a)),
        BodyElem::Bi { op, l, r } if *op == v.op_in => open_set(h, v, *l).or_else(|| open_set_below(h, v, *r)),
        BodyElem::Bi { op, l, r } if *op == v.op_subset => open_set_below(h, v, *l).or_else(|| open_set_below(h, v, *r)),
        BodyElem::Bi { l, r, .. } => open_set(h, v, *l).or_else(|| open_set(h, v, *r)),
        BodyElem::Agg(a) => std::iter::once(&a.result)
            .chain(a.vals.iter())
            .chain(a.keys.iter())
            .find_map(|t| open_set(h, v, *t))
            .or_else(|| body_open_set(h, v, &a.body)),
    })
}

/// A question or a request is one literal and no place the kernel builds a
/// set: a set in it with a variable is refused wherever it stands.
pub fn check_query_sets(h: &Heap, v: &Vocab, args: &[Term]) -> Result<(), String> {
    match args.iter().find_map(|a| crate::cell::open_set(h, v, *a)) {
        Some(t) if !brk!("set_pattern_admitted" => true; false) => Err(set_pattern_reason(&h.canon(t))),
        _ => Ok(()),
    }
}

/// The refusal of a set written with a variable, in both engines' words.
pub fn set_pattern_message(h: &Heap, what: &str, t: Term) -> String {
    format!("rule {what}: {}", set_pattern_reason(&h.canon(t)))
}

pub fn set_pattern_reason(set: &str) -> String {
    format!(
        "{set} is a set written with a variable, so which spelling it has depends on what the variable is bound to, \
         and it would match or be stored only in the order it is written: a set with a variable stands only as a join \
         lattice's value in a head, as either side of `subset` and as the right of `in`; elsewhere name the set with a \
         variable and read its members with `in`"
    )
}

/// `checkOrderable` (src/api.ts:98). ONLY A RULE THAT WOULD OTHERWISE PASS
/// SILENTLY: a rule whose head is not range-restricted is already unsafe,
/// already reported by the audit that computes range restriction IN ROFL, and
/// already unfolded top-down where the goal binds. Refusing it here would take
/// away the one thing that audit needs — a program that violates it and loads.
fn check_orderable(h: &Heap, c: &Clause) -> Option<String> {
    let (_, stuck, head_ground, bound) = plan_body(h, c);
    if let (Some(i), true) = (stuck, head_ground) {
        if let BodyElem::Neg(l) = &c.body[i] {
            return Some(stuck_message(h, c, l, &bound));
        }
    }
    loose_neg_message(h, c)
}

/// A named variable written once in the whole clause, inside a negation: it
/// binds nothing and asks nothing, `_` is what it reads as.
fn loose_neg_message(h: &Heap, c: &Clause) -> Option<String> {
    fn count(h: &Heap, t: Term, seen: &mut HashMap<Sym, u32>) {
        match t.kind() {
            TermK::Var(v) => *seen.entry(v).or_default() += 1,
            TermK::Func(i) => for a in h.fargs(i) { count(h, *a, seen) },
            _ => {}
        }
    }
    fn count_elem(h: &Heap, b: &BodyElem, seen: &mut HashMap<Sym, u32>) {
        match b {
            BodyElem::Pos(l) | BodyElem::Neg(l) => {
                for a in &l.args {
                    count(h, *a, seen);
                }
                count(h, l.persp, seen);
            }
            BodyElem::Bi { l, r, .. } => { count(h, *l, seen); count(h, *r, seen) }
            BodyElem::Agg(a) => {
                for t in std::iter::once(&a.result).chain(&a.vals).chain(&a.keys) {
                    count(h, *t, seen);
                }
                for b in &a.body {
                    count_elem(h, b, seen);
                }
            }
        }
    }
    fn negs<'a>(b: &'a BodyElem, out: &mut Vec<&'a Lit>) {
        match b {
            BodyElem::Neg(l) => out.push(l),
            BodyElem::Agg(a) => for b in &a.body { negs(b, out) },
            _ => {}
        }
    }
    let mut seen = HashMap::new();
    for a in &c.head.args {
        count(h, *a, &mut seen);
    }
    count(h, c.head.persp, &mut seen);
    let mut ls = Vec::new();
    for b in &c.body {
        count_elem(h, b, &mut seen);
        negs(b, &mut ls);
    }
    for l in ls {
        let mut vs = Vec::new();
        for a in &l.args {
            h.vars_of(*a, &mut vs);
        }
        h.vars_of(l.persp, &mut vs);
        let loose: Vec<&str> =
            vs.iter().filter(|v| seen[*v] == 1).map(|v| h.name(*v)).filter(|n| !n.starts_with('_')).collect();
        if loose.is_empty() {
            continue;
        }
        let vars = loose.join(", ");
        return Some(format!(
            "rule {}: {vars} appears nowhere but inside 'not {}/{}', so it is bound to nothing and \
             the negation asks whether ANY such fact exists. Bind {vars} in a positive premise or \
             the head, or write '_' if that is what is meant.",
            canon_clause(h, c),
            h.name(l.rel),
            l.args.len()
        ));
    }
    None
}

fn stuck_message(h: &Heap, c: &Clause, l: &Lit, bound: &[Sym]) -> String {
    let mut vs: Vec<Sym> = Vec::new();
    for a in &l.args {
        h.vars_of(*a, &mut vs);
    }
    h.vars_of(l.persp, &mut vs);
    let mut names: Vec<String> = Vec::new();
    for x in &vs {
        if bound.contains(x) {
            continue;
        }
        // A wildcard reports as `_`: the parser's `_$3` is an implementation
        // detail and quoting it back at an author would name something they
        // never wrote.
        let n = h.name(*x);
        let n = if n.starts_with("_$") { "_".to_string() } else { n.to_string() };
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let vars = names.join(", ");
    format!(
        "rule {}: no premise binds {vars} before 'not {}/{}', so what the negation asks \
         would depend on where it is written -- unbound it asks whether ANY such fact exists, \
         bound it asks about that one. Bind {vars} in a positive premise, or write '_' if the \
         existential reading is what is meant.",
        canon_clause(h, c),
        h.name(l.rel),
        l.args.len()
    )
}

/// EVERY REASON A CLAUSE CAN BE REFUSED, and nothing that changes the world.
///
/// `addClause` (src/api.ts:481) interleaves its checks with its writes and
/// undoes the writes from a `store.clone()` when a later clause is refused.
/// That is correct and it costs a FULL COPY OF THE WORLD PER LOAD — which on a
/// 5.7M-fact world is the difference between an ingest path and a toy, since a
/// caller loading 1426 files would copy the world 1426 times.
///
/// It is avoidable here because EVERY refusal in `addClause` is a pure
/// function of the clause: the kernel ledger, the `$` author, the arity, the
/// orderability, a non-atom perspective, a non-ground fact, `@next`, granting
/// a `$` principal, and a rule concluding into a kernel relation. Not one of
/// them reads the store. The only store read on any refusal path is
/// `store.tick` for `@init`, and that is a DIAGNOSTIC rather than a refusal
/// and the tick does not move during a load.
///
/// So the two are split: this decides, `admit_clause` writes, and `load`
/// checks every clause before admitting any. Admission then has no refusal in
/// it at all, which is a stronger guarantee than a rollback — there is nothing
/// to roll back FROM. The gate that proves it is
/// `a_refused_load_is_atomic_and_complete`: a good clause sharing a file with
/// three bad ones must leave no trace.
/// Returns the RESOLVED clause on success, so admission does not resolve it a
/// second time, and the planner is skipped for a clause with no body.
///
/// BOTH OF THOSE WERE MEASURED AND NEITHER HELPED, which is the note worth
/// keeping. A first profile said the phase between parsing and admission was
/// 56 per cent of a load, and "between" is not a place you can optimise — so
/// these two were changed on a guess about which half it was. The ratios did
/// not move. Splitting the phase in two then gave the answer: over 120 000
/// facts a load is 20 per cent parse, 44 per cent `to_clause`, 11 per cent
/// THESE CHECKS, and 25 per cent admission. The eleven is what was optimised.
///
/// The changes stay because they are correct and do less work — a clause is
/// cloned once instead of twice, and `planBody` returns `stuck: null` for an
/// empty body every time, so skipping it there is exactly equivalent rather
/// than a narrowing. But they are not the repair, and the repair is not here:
/// it is that `rofl_parse::Term` carries a `String` per name and `to_clause`
/// interns every one of them, so the parser and the bridge pay for the same
/// names twice. Collapsing those two phases means the parser interning
/// directly, and that is a change to its public type.
fn check_clause(h: &Heap, v: &Vocab, c0: &Clause, who: Option<&str>, trusted: bool) -> Result<Clause, String> {
    if let Some(d) = check_kernel_book(h, c0) {
        return Err(d);
    }
    let mut c = c0.clone();
    resolve_clause_books(v, &mut c);
    if !trusted {
        if let Some(d) = check_who(h, who, &c) {
            return Err(d);
        }
    }
    if !trusted && [v.want, v.want_of, v.want_arg].contains(&c.head.rel) {
        return Err(format!("{}: '{}' is written only by a want head (`want Cap(Args) :- Body.`)", canon_clause(h, &c), h.name(c.head.rel)));
    }
    if let Some(d) = check_arity(h, v, &c) {
        return Err(d);
    }
    if let Some(d) = check_next_in_body(h, &c) {
        return Err(d);
    }
    if let Some(d) = check_aggregates(h, &c) {
        return Err(d);
    }
    if let Some(d) = check_set_patterns(h, v, &c) {
        return Err(d);
    }
    // `checkOrderable` plans the body to find a negation nothing binds. A
    // clause with NO body has no negation and `planBody` returns `stuck: null`
    // for it every time — so skipping it here is exactly equivalent and not a
    // narrowing. It matters because the planner allocates a map and a vector
    // per call, and a scanner's output is entirely body-less facts.
    if !c.body.is_empty() {
        if let Some(d) = check_orderable(h, &c) {
            return Err(d);
        }
    }
    if c.body.is_empty() {
        let head = &c.head;
        let Some(_) = head.persp.as_atom() else {
            return Err(format!("fact {}: perspective must be an atom", canon_clause(h, &c)));
        };
        if !head.args.iter().all(|a| h.is_ground(*a)) {
            return Err(format!("fact {}: must be ground", canon_clause(h, &c)));
        }
        if head.temporal == Temporal::Next {
            return Err(format!("fact {}: '@next' facts are not assertable", canon_clause(h, &c)));
        }
        // NOBODY MAY GRANT THE KERNEL. The `$` prefix is the test, not the
        // single name `$kernel`: a program may not hand standing to ANY kernel
        // principal, which is the line `check_who` draws for the author slot,
        // said about the other slot. The kernel grants itself from
        // `register_persp` and never through this path.
        if head.rel == v.authority && head.args.len() == 2 {
            if let Some(w) = head.args[1].as_atom() {
                if h.name(w).starts_with('$') {
                    return Err(format!(
                        "fact {}: '{}' is a kernel principal and cannot be granted authority by a program",
                        canon_clause(h, &c),
                        h.name(w)
                    ));
                }
            }
        }
        return Ok(c);
    }
    if v.is_reserved(c.head.rel) {
        return Err(format!(
            "rule rejected: '{}' is a kernel relation (write-protected): {}",
            h.name(c.head.rel),
            canon_clause(h, &c)
        ));
    }
    Ok(c)
}

/// The writing half of `addClause` (src/api.ts:481). NO REFUSAL LIVES HERE —
/// `check_clause` has already run over every clause in the load, so anything
/// that reaches this function is admissible. It returns nothing for the same
/// reason.
fn admit_clause(e: &mut Eval, c: &Clause, who: Option<&str>) {
    if c.body.is_empty() {
        let h = &c.head;
        add_facts(e, h.rel, h.persp, h.args.len(), 1, &h.args, h.temporal, who, &mut Admitted::default());
        return;
    }
    if let Some(p) = c.head.persp.as_atom() {
        register_persp(&mut e.h, &e.v, &mut e.store, p);
    }
    for b in &c.body {
        for l in b.lits_deep() {
            if let Some(p) = l.persp.as_atom() {
                register_persp(&mut e.h, &e.v, &mut e.store, p);
            }
        }
    }
    // A SEALED BODY IS WITHHELD HERE AND NOWHERE ELSE. `encode_rule` still
    // computes every row — it is the kernel's one statement of what a rule is,
    // and a second, shorter version would be a second thing to keep true — and
    // the door decides which rows the store keeps.
    let drop = sealed_rels(e);
    let (_, facts) = encode_rule(&mut e.h, &e.v, c);
    for f in facts {
        if drop.contains(&f.rel) {
            continue;
        }
        let kp = e.v.kernel_persp;
        e.store.add(&e.h, f.rel, kp, &f.args, F_BASE);
    }
    e.store.dirty = true;
}

/// What a load has written once and need not write again for each of its facts: the relations a sealed body
/// withholds (read again after a `sealed` fact), the books registered, the relations given as `edb`.
#[derive(Default)]
pub(crate) struct Admitted {
    sealed: Option<Vec<Sym>>,
    persps: crate::store::FxSet<Sym>,
    edb: crate::store::FxSet<Sym>,
}

/// `n` facts of one relation, book and tense, their arguments one after another in `args`: a run of many put at once
/// (`Store::put_many`), one at a time where writing one reads what came before it (assertions read as they are made,
/// a `sealed` declaration).
#[allow(clippy::too_many_arguments)]
fn add_facts(e: &mut Eval, rel: Sym, persp_t: Term, arity: usize, n: usize, args: &[Term], temporal: Temporal, who: Option<&str>, done: &mut Admitted) -> Vec<FactId> {
    let persp = persp_t.as_atom().expect("checked");
    let row = |k: usize| &args[k * arity..(k + 1) * arity];
    // NOT A REFUSAL: an `@init` fact arriving after tick 0 is IGNORED with a
    // diagnostic, which is why it is here and not in `check_clause`.
    if temporal == Temporal::Init && e.store.tick != 0 {
        for k in 0..n {
            let c = Clause { head: crate::reflect::Lit { rel, persp: persp_t, persp_explicit: true, args: row(k).to_vec(), temporal }, body: Vec::new() };
            e.diags.push(format!("fact {}: '@init' ignored after tick 0", canon_clause(&e.h, &c)));
        }
        return Vec::new();
    }
    if done.persps.insert(persp) {
        register_persp(&mut e.h, &e.v, &mut e.store, persp);
    }

    // The kernel's own relations are timeless, and so is the semantics
    // declaration: WHICH FIXPOINT the evaluator runs is a property of the
    // PROGRAM, not a fact about the world at tick 0. Tick-scoped, it is dropped
    // at the first boundary and the store silently reverts to two-valued
    // negation on a program written around a negative cycle. `sealed` joins it
    // for the same reason: a declaration about how the world is KEPT must not
    // be droppable, or the world quietly starts keeping again.
    let timeless = timeless(e, rel);
    let flags = if timeless { F_BASE } else { F_BASE | F_TICK };
    if n >= 64 && !e.reads_assertions && rel != e.v.sealed {
        let mut heads = Vec::with_capacity(n * (arity + 1));
        for k in 0..n {
            heads.push(persp_t);
            heads.extend_from_slice(row(k));
        }
        let ids: Vec<FactId> = e.store.put_many(&e.h, e.par.threads, rel, &heads, arity, flags).into_iter().map(|x| x.0).collect();
        admit_facts(e, rel, &ids, who, done);
        return ids;
    }
    let mut ids = Vec::with_capacity(n);
    for k in 0..n {
        let (id, _) = e.store.put(&e.h, rel, persp, row(k), flags);
        admit_facts(e, rel, &[id], who, done);
        // THE REFUSAL, WRITTEN DOWN AT THE MOMENT THE DECLARATION ARRIVES. A sealed
        // body's rows are missing on purpose, and a question about them must REFUSE
        // rather than answer empty — an empty audit and a clean one are the same
        // two characters. Frozen, so re-evaluation cannot clear it.
        if rel == e.v.sealed {
            done.sealed = None;
            if let [b] = row(k) {
                if let Some(b) = b.as_atom().filter(|&b| is_sealed_body(&e.v, b)) {
                    let marker = e.h.mkf_named("$sealed", &[Term::atom(b)]);
                    let reason = e.h.atom("reflection_sealed");
                    let (hole, kp) = (e.v.hole, e.v.kernel_persp);
                    e.store.add(&e.h, hole, kp, &[marker, reason], F_BASE | F_FROZEN);
                }
            }
        }
        ids.push(id);
    }
    ids
}

fn timeless(e: &Eval, rel: Sym) -> bool {
    e.v.is_reserved(rel) || rel == e.v.semantics || rel == e.v.sealed
}

/// Facts a load gave to the evaluation alone (the column form) and the store holds as conclusions: its own from here,
/// as a load of them in text leaves it.
pub fn given_by_load(e: &mut Eval, ids: &[FactId]) {
    e.store.journal.begin(crate::journal::Verb::Load, false);
    for &id in ids {
        let scope = if timeless(e, e.store.rec(id).rel) { 0 } else { F_TICK };
        e.store.give(id, scope);
        e.store.journal.loaded(id, None);
    }
    e.store.journal.end();
}

/// What a load writes beside facts it put: who loaded them, their relation as given, the assertions to say.
fn admit_facts(e: &mut Eval, rel: Sym, ids: &[FactId], who: Option<&str>, done: &mut Admitted) {
    let author = who.map(|w| e.h.intern(w));
    for &id in ids {
        e.store.journal.loaded(id, author);
    }
    note_given(e, rel, ids, who, done);
}

/// What the kernel says of facts given: their relation is, and, noted to be written when it is read, who gave them.
pub(crate) fn note_given(e: &mut Eval, rel: Sym, ids: &[FactId], who: Option<&str>, done: &mut Admitted) {
    if !e.v.is_reserved(rel) && done.edb.insert(rel) {
        let (edb, main) = (e.v.edb, e.v.main);
        e.store.add(&e.h, edb, main, &[Term::atom(rel)], F_BASE);
    }

    // The tick of the ASSERTION: read now, at the call, never at evaluation.
    // The trail is the kernel's own writing about this call, so it goes in the
    // kernel's book — not in the ledger the fact went to.
    // ONE ROW, NOT TWO. `in_perspective(f, persp)` stood beside this and was a
    // projection of its own left-hand side — `f` IS `$fact(rel, persp, args)`.
    // 41 722 rows on 16 eslint files, a third of the world, for the second
    // argument of the term it was keyed by. Noted, and written when something
    // reads it (prov.rs).
    let sealed_now = match &mut done.sealed {
        Some(s) => s,
        None => done.sealed.insert(sealed_rels(e)),
    };
    if !sealed_now.contains(&e.v.asserted_by) {
        let (who, tick) = (e.h.intern(who.unwrap_or("user")), e.store.tick);
        for &id in ids {
            e.pending_assert.push((id, who, tick));
        }
        if e.reads_assertions {
            e.settle_assertions();
        }
    }
    e.store.dirty = true;
}

/// A WANT IS ITS ROWS (docs/intents.md 4.1): `want Cap(A1..An) :- Body.` is the rule
/// `want_key($want(Cap, A1..An)) :- Body.`, its key the want's row, and `want_of(W, Cap)` and a `want_arg(W, I, Ai)`
/// for each argument read from the key; written by these rules alone, in the main book.
fn lower_want(h: &mut Heap, v: &Vocab, c: &rofl_parse::Clause) -> Result<(rofl_parse::Clause, Vec<String>), String> {
    let cap = c.head.rel;
    if c.head.book != rofl_parse::Book::Bare || c.head.tense != rofl_parse::Tense::Now {
        return Err(format!("want {}: a want names no book and no tense", h.name(cap)));
    }
    let mut key_args = vec![Term::atom(cap)];
    key_args.extend(c.head.args.iter().copied());
    let key = h.mkf_named("$want", &key_args);
    let mut w = String::new();
    rofl_parse::src_term(h, key, &mut w);
    let (rk, ro, ra) = (h.name(v.want).to_string(), h.name(v.want_of).to_string(), h.name(v.want_arg).to_string());
    let mut texts = vec![format!("{ro}({w}, {}) :- {rk}({w}).", h.name(cap))];
    for (i, a) in c.head.args.iter().enumerate() {
        let mut t = String::new();
        rofl_parse::src_term(h, *a, &mut t);
        texts.push(format!("{ra}({w}, {}, {t}) :- {rk}({w}).", i + 1));
    }
    let head = rofl_parse::Lit { rel: v.want, book: rofl_parse::Book::Bare, args: vec![key], tense: rofl_parse::Tense::Now };
    let rule = rofl_parse::Clause { head, body: c.body.clone(), lattice: None, widen: None, tag: false, dom: None, ord: None, structure: None, want: false };
    Ok((rule, texts))
}

/// A LATTICE DECLARATION AT THE DOOR: `lattice dist(A, C, min D).` names a
/// relation the program may write, and its key and value as distinct
/// variables. Which operation may recurse is safety.rofl's judgement (the
/// algebra flag), not this function's.
fn check_lattice_decl(h: &Heap, v: &Vocab, c: &rofl_parse::Clause) -> Result<(Sym, usize, Sym, Option<i64>), String> {
    let op = c.lattice.expect("a declaration");
    let rel = c.head.rel;
    let what = || rofl_parse::decl_text(h, c);
    if v.is_reserved(rel) || h.name(rel).starts_with('$') || v.arity_of(rel).is_some() {
        return Err(format!("{}: '{}' is a kernel relation and cannot be {}", what(), h.name(rel), if c.tag { "tagged" } else { "a lattice" }));
    }
    crate::structure::head_vars(h, &c.head.args, &what(), "the key and then the value")?;
    Ok((rel, c.head.args.len(), op, c.widen))
}

/// A DECLARED ORDER AT THE DOOR (docs/aggregates.md, "Declared orders, as
/// built"): `pareto route(A, B, min C, min T).` and `lex route(A, B, min C,
/// max Q).` name a relation, its key (every argument before the first
/// direction) and the values the order compares, each a distinct variable. The
/// order is lowered to the dominance rules it stands for, as source text the
/// ordinary door then reads, one rule strict in each value (the Pareto rule
/// of value j is no worse in every value and better in j; the lexicographic
/// rule of j is equal in the values before it and better in j), so the
/// dominance is a strict partial order by construction.
fn lower_order(h: &Heap, v: &Vocab, c: &rofl_parse::Clause) -> Result<Vec<String>, String> {
    let kind = brk!("order_lex_as_pareto" => "pareto".to_string(); h.name(c.lattice.expect("a declaration")).to_string());
    let dirs: Vec<&str> = c.ord.as_ref().expect("an order").iter()
        .map(|d| brk!("order_max_as_min" => "min"; h.name(*d)))
        .collect();
    let rel = c.head.rel;
    let what = rofl_parse::decl_text(h, c);
    if v.is_reserved(rel) || h.name(rel).starts_with('$') || v.arity_of(rel).is_some() {
        return Err(format!("{what}: '{}' is a kernel relation and cannot be ordered", h.name(rel)));
    }
    let mut names: Vec<String> = crate::structure::head_vars(h, &c.head.args, &what, "the key and then each value with its direction")?.into_iter().map(|x| h.name(x).to_string()).collect();
    // a wildcard is a value no rule reads, and a name of its own in a rule
    let named = names.clone();
    for (i, x) in names.iter_mut().enumerate() {
        if x.starts_with("_$") {
            let mut y = format!("Any{}", i + 1);
            while named.contains(&y) { y.push('_'); }
            *x = y;
        }
    }
    let (n, m) = (names.len(), dirs.len());
    let (key, lo) = names.split_at(n - m);
    let hi: Vec<String> = lo.iter().map(|x| { let mut y = format!("{x}_"); while names.contains(&y) { y.push('_'); } y }).collect();
    let fact = |vs: &[String]| format!("{}({})", h.name(rel), key.iter().chain(vs.iter()).cloned().collect::<Vec<_>>().join(", "));
    let cmp = |i: usize, strict: bool| {
        let strict = brk!("order_pareto_weak" => false; strict);
        let op = match (dirs[i], strict) { ("min", true) => "<", ("min", false) => "<=", (_, true) => ">", (_, false) => ">=" };
        format!("{} {op} {}", hi[i], lo[i])
    };
    let mut out = Vec::new();
    for j in 0..m {
        let body: Vec<String> = (0..m)
            .filter(|i| kind == "pareto" || *i <= j)
            .map(|i| if i == j { cmp(i, true) } else if kind == "pareto" { cmp(i, false) } else { format!("{} = {}", hi[i], lo[i]) })
            .collect();
        out.push(format!("{} <= {} :- {}.", fact(lo), fact(&hi), body.join(", ")));
    }
    Ok(out)
}

/// A DOMINANCE RULE AT THE DOOR (docs/aggregates.md, "Subsumption, as
/// built"): `p(K..., V1...) <= p(K..., V2...) :- Body.` compares two facts of
/// one relation, never a kernel one, now, in no book the author names. The
/// key is the longest prefix where both write the same variable, and the rest
/// are the values, a distinct variable each and none shared; there is at
/// least one. The body is ordinary rofl over the two facts: every variable it
/// uses is bound by them or by one of its literals, it reads neither the
/// relation itself nor anything `@next`, and it folds no aggregate (a count
/// or a min belongs in a rule of its own, which the body then reads).
fn check_dominance(h: &mut Heap, v: &Vocab, c: &rofl_parse::Clause, who: Option<&str>) -> Result<(Lit, Lit, Vec<BodyElem>, usize), String> {
    let rel = c.head.rel;
    let what = format!("dominance {}", h.name(rel));
    let hi = c.dom.as_ref().expect("a dominance rule");
    check_dominance_shape(h, v, c, hi, &what)?;
    let lo = to_lit(h, v, &c.head)?;
    let hi_lit = to_lit(h, v, hi)?;
    let (k, seen) = dominance_key(h, &lo, &hi_lit, &what)?;
    let body = to_body(h, v, &c.body)?;
    let probe = Clause { head: lo.clone(), body: body.clone() };
    check_dominance_body(h, v, &probe, who, &what)?;
    check_dominance_bound(h, &body, &seen, &what)?;
    Ok((lo, hi_lit, body, k))
}

/// The two facts of a dominance rule: a relation of its own, two facts of one arity, written in the bare book, now.
fn check_dominance_shape(h: &Heap, v: &Vocab, c: &rofl_parse::Clause, hi: &rofl_parse::Lit, what: &str) -> Result<(), String> {
    let rel = c.head.rel;
    if v.is_reserved(rel) || h.name(rel).starts_with('$') || v.arity_of(rel).is_some() {
        return Err(format!("{what}: '{}' is a kernel relation, and its facts are the kernel's to keep", h.name(rel)));
    }
    if hi.rel != rel {
        return Err(format!("{what}: a dominance rule compares two facts of one relation, and the right of `<=` is {}", h.name(hi.rel)));
    }
    if c.head.args.len() != hi.args.len() {
        return Err(format!("{what}: its two facts are written at two arities, {} and {}", c.head.args.len(), hi.args.len()));
    }
    if c.head.book != Book::Bare || hi.book != Book::Bare {
        return Err(format!("{what}: a dominance rule names the relation, not a book; it orders the facts of every book"));
    }
    if c.head.tense != Tense::Now || hi.tense != Tense::Now {
        return Err(format!("{what}: a dominance rule compares facts that hold now; it takes no tense"));
    }
    Ok(())
}

/// The key the two facts share (the prefix both are written with), and the variables the facts name, the key's first.
fn dominance_key(h: &Heap, lo: &Lit, hi: &Lit, what: &str) -> Result<(usize, Vec<Sym>), String> {
    let n = lo.args.len();
    let var = |t: &Term| match t.kind() { TermK::Var(x) => Some(x), _ => None };
    if !lo.args.iter().chain(&hi.args).all(|t| var(t).is_some()) {
        return Err(format!("{what}: a dominance rule's facts are written with variables, the key they share and then each one's values"));
    }
    let k = (0..n).take_while(|i| lo.args[*i] == hi.args[*i]).count();
    if k == n {
        return Err(format!("{what}: the two facts are one: a dominance rule compares two values at one key, so the facts differ after the key"));
    }
    let mut seen: Vec<Sym> = lo.args[..k].iter().filter_map(var).collect();
    for t in lo.args[k..].iter().chain(&hi.args[k..]) {
        let x = var(t).unwrap();
        if seen.contains(&x) {
            return Err(format!(
                "{what}: '{}' is written twice; the key is the prefix both facts share, and each value after it is a variable of its own \
                 (compare them in the body: `V1 = V2`)",
                h.name(x)
            ));
        }
        seen.push(x);
    }
    Ok((k, seen))
}

/// The body of a dominance rule: a kernel book, who it is by, its arity, no aggregate, facts now, not its own relation.
fn check_dominance_body(h: &Heap, v: &Vocab, probe: &Clause, who: Option<&str>, what: &str) -> Result<(), String> {
    let (rel, body) = (probe.head.rel, &probe.body);
    if let Some(d) = check_kernel_book(h, probe).or_else(|| check_who(h, who, probe)).or_else(|| check_arity(h, v, probe)) {
        return Err(d);
    }
    if body.iter().any(|b| matches!(b, BodyElem::Agg(_))) {
        return Err(format!("{what}: a dominance body folds no aggregate; conclude the count or the min in a rule of its own and read it"));
    }
    if body.iter().flat_map(|b| b.lits_deep()).any(|l| l.temporal != Temporal::Now) {
        return Err(format!("{what}: a dominance body reads facts that hold now; '@next' and '@init' are not read there"));
    }
    if body.iter().flat_map(|b| b.lits_deep()).any(|l| l.rel == rel) {
        return Err(format!(
            "{what}: its body reads {} itself; which of two facts dominates is decided before either is kept, from the two facts and what lies below",
            h.name(rel)
        ));
    }
    match check_set_patterns(h, v, probe) {
        Some(d) => Err(d),
        None => Ok(()),
    }
}

/// RANGE-RESTRICTED over the two facts, in the order the engine solves the body (`plan_order`, as it plans it): a
/// positive literal binds its variables, `is` and `in` bind their left from a bound right, `=` one side from the other,
/// and every other element reads only what is bound.
fn check_dominance_bound(h: &mut Heap, body: &[BodyElem], seen: &[Sym], what: &str) -> Result<(), String> {
    let (order, stuck, _, _) = plan_order(h, &[], body, seen, &[]);
    let vars = |t: Term| {
        let mut v = Vec::new();
        h.vars_of(t, &mut v);
        v
    };
    let mut bound = seen.to_vec();
    let mut free: Option<Vec<Sym>> = None;
    for i in order {
        if free.is_some() {
            break;
        }
        let unbound = |ts: &[Sym], bound: &[Sym]| -> Vec<Sym> { ts.iter().copied().filter(|x| !bound.contains(x)).collect() };
        let binds: Result<Vec<Sym>, Vec<Sym>> = match &body[i] {
            BodyElem::Pos(l) => Ok(l.args.iter().flat_map(|a| vars(*a)).collect()),
            BodyElem::Neg(_) => Ok(Vec::new()),
            BodyElem::Bi { op, l, r } => {
                let (lv, rv) = (vars(*l), vars(*r));
                let (lu, ru) = (unbound(&lv, &bound), unbound(&rv, &bound));
                match h.name(*op) {
                    "is" | "in" if ru.is_empty() => Ok(lv),
                    "=" if ru.is_empty() => Ok(lv),
                    "=" if lu.is_empty() => Ok(rv),
                    "is" | "in" | "=" => Err(ru),
                    _ if lu.is_empty() && ru.is_empty() => Ok(Vec::new()),
                    _ => Err([lu, ru].concat()),
                }
            }
            BodyElem::Agg(_) => Ok(Vec::new()),
        };
        match binds {
            Ok(bs) => {
                for x in bs {
                    if !bound.contains(&x) {
                        bound.push(x);
                    }
                }
            }
            Err(vs) => free = brk!("dominance_body_unordered" => None; Some(vs)),
        }
    }
    if let (None, Some(i)) = (&free, stuck) {
        let mut vs = Vec::new();
        for l in body[i].lits_deep() {
            for a in &l.args {
                h.vars_of(*a, &mut vs);
            }
        }
        free = Some(vs.into_iter().filter(|x| !h.name(*x).starts_with("_$")).collect());
    }
    if let Some(vs) = free {
        let mut names: Vec<&str> = Vec::new();
        for x in vs.iter().filter(|x| !bound.contains(x)) {
            if !names.contains(&h.name(*x)) {
                names.push(h.name(*x));
            }
        }
        return Err(format!(
            "{what}: its body uses {} bound neither by the two facts nor by a literal of the body before it",
            if names.is_empty() { "a variable".to_string() } else { names.join(", ") }
        ));
    }
    Ok(())
}

fn is_sealed_body(v: &Vocab, b: Sym) -> bool {
    b == v.sealed_provenance || b == v.sealed_rules || b == v.sealed_assertions
}

pub(crate) fn sealed_rels(e: &mut Eval) -> Vec<Sym> {
    let bodies = sealed_bodies(&mut e.h, &e.v, &mut e.store);
    let mut out = Vec::new();
    for b in bodies {
        out.extend(e.v.sealed_body_rels(b));
    }
    out
}

/// How many rows a store holds with the kernel's bootstrap tables and
/// nothing else: the only store a kernel claim may enter.
fn bootstrap_rows() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        let mut h = Heap::default();
        let v = Vocab::new(&mut h);
        let mut store = crate::store::Store::new();
        crate::reflect::bootstrap_kernel(&mut h, &v, &mut store);
        store.fact_count()
    })
}

/// `Rofl.load` (src/api.ts:268). Parse, check the kernel claim, admit every
/// clause, and evaluate — or restore the store and return every diagnostic.
pub fn load_program(e: &mut Eval, text: &str, who: Option<&str>) -> Loaded {
    // A LARGE TEXT IS READ A PIECE AT A TIME: the parser holds four bytes a character and forty a token, ten times
    // the text, so a pack is cut between clauses and each piece parsed and checked before the next. A piece the
    // parser refuses is refused as the whole text is, with the whole text's line.
    let mut cols = rofl_parse::is_columns(text).then(|| rofl_parse::Columns::new(text));
    if cols.is_some() {
        let n = rofl_parse::scanned_facts(text).min(text.len());
        e.store.reserve(n, 3 * n);
    }
    let mut pieces = Pieces { all: if cols.is_some() { Vec::new() } else { rofl_parse::pieces(text, 1 << 20) }, at: 0, threads: e.par.threads.max(1), lexed: Default::default() };
    let mut next = |e: &mut Eval| match &mut cols {
        Some(c) => c.next_rows(&mut e.h),
        None => pieces.next_piece().map(|p| rofl_parse::parse_lexed(&mut e.h, p).map(|cs| (None, cs))),
    };
    let (first, mut clauses) = match next(e).unwrap_or(Ok((None, Vec::new()))) {
        Ok(cs) => cs,
        Err(d) => return refused(e, text, d),
    };
    // (the first block's rows are clauses: the kernel's claim is the first of them)
    if let Some(r) = first {
        clauses = (0..r.n).map(|k| r.clause(k)).chain(clauses).collect();
    }
    let mut rows: Option<rofl_parse::Rows> = None;
    let trusted = match claim_kernel(e, &mut clauses, who) {
        Ok(trusted) => trusted,
        Err(loaded) => return loaded,
    };
    let who_owned = if trusted { Some("$kernel".to_string()) } else { who.map(|s| s.to_string()) };
    let claim = e.h.intern(KERNEL_CLAIM);

    // ATOMIC, WITHOUT COPYING THE WORLD. A program with three bad clauses
    // hears about all three and leaves nothing behind — and it leaves nothing
    // behind because nothing was written, not because a backup was restored.
    // See `check_clause` for why every refusal can be decided before any write.
    let mut p = Pending::new(e);
    let mut claimed_late = false;
    loop {
        if let Some(r) = rows.take() {
            claimed_late |= !trusted && r.rel == claim && r.n > 0;
            p.rows(e, &r, who_owned.as_deref(), trusted);
        }
        claimed_late |= !trusted && clauses.iter().any(|c| c.head.rel == claim);
        for pc in std::mem::take(&mut clauses) {
            p.take(e, &pc, who_owned.as_deref(), trusted);
        }
        let Some(piece) = next(e) else { break };
        (rows, clauses) = match piece {
            Ok(cs) => cs,
            Err(d) => return refused(e, text, d),
        };
    }
    if claimed_late {
        return rejected(vec![format!("'{KERNEL_CLAIM}' must be the FIRST clause of the FIRST load, or it is not a claim at all")]);
    }
    p.diags.append(&mut p.unready);
    // THE RULES A CLOSURE OR AN ALIAS LOWERS TO are the declaration's, trusted as the kernel's own writing is
    let low = lower_declared(e, &p.lowered, &mut p.diags);
    if !p.diags.is_empty() {
        return rejected(p.diags);
    }
    let mark = e.store.journal.mark();
    let who_owned = who_owned.as_deref();
    let mut done = Admitted::default();
    let mut fact = 0;
    let mut gave: Vec<FactId> = Vec::new();
    let mut seen = vec![0u64; 0];
    let mut once = |id: FactId, gave: &mut Vec<FactId>| {
        let (w, b) = (id as usize / 64, id % 64);
        if seen.len() <= w {
            seen.resize(w + 1, 0);
        }
        if seen[w] >> b & 1 == 0 {
            seen[w] |= 1 << b;
            gave.push(id);
        }
    };
    let mut facts_to = |e: &mut Eval, end: usize, done: &mut Admitted, gave: &mut Vec<FactId>| {
        while fact < end {
            // (a run of facts of one relation, book and tense, written at once)
            let f = p.facts[fact];
            let run = p.facts[fact..end].iter().enumerate().take_while(|(k, g)| g.rel == f.rel && g.persp == f.persp && g.temporal == f.temporal && g.now == f.now && g.len == f.len && g.at == f.at + *k as u32 * f.len).count();
            let args = &p.fact_args[f.at as usize..(f.at + run as u32 * f.len) as usize];
            let ids = add_facts(e, f.rel, f.persp, f.len as usize, run, args, f.temporal, who_owned, done);
            if f.now {
                ids.into_iter().for_each(|id| once(id, gave));
            }
            fact += run;
        }
    };
    for (c, &before) in p.ready.iter().zip(&p.rule_at) {
        facts_to(e, before, &mut done, &mut gave);
        admit_clause(e, c, who_owned);
    }
    facts_to(e, p.facts.len(), &mut done, &mut gave);
    for c in &low {
        admit_clause(e, c, who_owned);
    }
    // a load that brings a program is kept whole, its facts in it
    if trusted || !(low.is_empty() && p.decls.is_empty() && p.tags.is_empty() && p.doms.is_empty() && p.structs.is_empty()) || p.ready.iter().any(|c| !c.body.is_empty()) {
        let author = who.map(|w| e.h.intern(w));
        e.store.journal.text(mark, text, author);
    }
    write_lattice_rows(e, &p.decls);
    write_tag_rows(e, &p.tags);
    let dom_ids = write_dominance_rows(e, &p.doms);
    write_order_rows(e, &p.ords, &dom_ids);
    write_structure_rows(e, &p.structs);
    // a declaration written as a ground fact is the fact of that name where the store holds one
    for l in &p.looked {
        let persp = match l.book {
            rofl_parse::Book::Bare => e.v.main,
            rofl_parse::Book::Named(n) => n,
            rofl_parse::Book::Var(_) => continue,
        };
        let args: Vec<Term> = l.args.iter().map(|t| canon_sets(&mut e.h, &e.v, *t)).collect();
        if let Some(id) = e.store.get(l.rel, persp, &args).filter(|&f| e.store.alive(f) && e.store.rec(f).base()) {
            once(id, &mut gave);
        }
    }
    let admitted = p.ready.len() + p.facts.len() + low.len() + p.decls.len() + p.tags.len() + p.doms.len() + p.structs.len();
    Loaded { ok: true, diagnostics: Vec::new(), admitted, facts: gave, rules: p.rules }
}

fn rejected(diagnostics: Vec<String>) -> Loaded {
    Loaded { ok: false, diagnostics, admitted: 0, facts: Vec::new(), rules: String::new() }
}

/// A refusal of a text the parser cannot read: the whole text's diagnostic, the line it is on in the whole text.
fn refused(e: &mut Eval, text: &str, d: String) -> Loaded {
    rejected(vec![rofl_parse::parse(&mut e.h, text).err().unwrap_or(d)])
}

/// The pieces of a load's text, lexed a window at a time: the pieces of a window are lexed on threads together, then
/// handed out one at a time.
struct Pieces<'a> {
    all: Vec<&'a str>,
    at: usize,
    threads: usize,
    lexed: std::collections::VecDeque<rofl_parse::Lexed>,
}

impl Pieces<'_> {
    fn next_piece(&mut self) -> Option<rofl_parse::Lexed> {
        if self.lexed.is_empty() && self.at < self.all.len() {
            let end = (self.at + self.threads).min(self.all.len());
            let window = &self.all[self.at..end];
            self.at = end;
            if let [one] = window {
                return Some(rofl_parse::lex(one));
            }
            self.lexed.extend(std::thread::scope(|sc| window.iter().map(|p| sc.spawn(move || rofl_parse::lex(p))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>()));
        }
        self.lexed.pop_front()
    }
}

/// Checks the first clause of a load against `who`, and takes the kernel's claim when the load makes it. Returns
/// whether the load is the kernel's.
fn claim_kernel(e: &mut Eval, clauses: &mut Vec<rofl_parse::Clause>, who: Option<&str>) -> Result<bool, Loaded> {
    // THE KERNEL DECLARES ITSELF, IN ITS OWN FILE, AT THE TOP. Two conditions,
    // both load-bearing: FIRST CLAUSE, so a file cannot slip the claim in
    // halfway; FIRST LOAD, so it can only be made into a store holding nothing
    // but the bootstrap tables — the way init runs before there is anyone to
    // stop it. After that the door is shut for the life of the store.
    let claim = e.h.intern(KERNEL_CLAIM);
    if let Some(first) = clauses.first().filter(|c| c.lattice.is_none() && c.dom.is_none() && c.structure.is_none()) {
        let first = to_clause(&mut e.h, &e.v, first).map_err(|d| rejected(vec![d]))?;
        if let Some(d) = check_who(&e.h, who, &first) {
            return Err(rejected(vec![d]));
        }
    }
    let claims = |c: &rofl_parse::Clause| c.head.rel == claim && c.body.is_empty() && c.lattice.is_none() && c.dom.is_none() && c.structure.is_none();
    if !clauses.first().is_some_and(claims) {
        return Ok(false);
    }
    if e.kernel_claimed {
        return Err(rejected(vec![format!("'{KERNEL_CLAIM}' is already claimed: only the first load of a store may be the kernel's")]));
    }
    // the door is the store's, not this session's: a store reopened from
    // a snapshot, or one a load already wrote into, holds more than the
    // bootstrap tables, and the claim is too late for it
    if e.store.fact_count() > bootstrap_rows() {
        return Err(rejected(vec![format!("'{KERNEL_CLAIM}' comes too late: this store holds more than the bootstrap tables, and only the first load of a store may be the kernel's")]));
    }
    e.kernel_claimed = true;
    clauses.remove(0);
    Ok(true)
}

/// What a load has classified so far: the clauses it admits, the declarations it writes as kernel rows, and the
/// relations its declarations make known to the rest of the load.
#[derive(Default)]
struct Pending {
    /// the rules, and before each how many of the facts were written ahead of it
    ready: Vec<Clause>,
    rule_at: Vec<usize>,
    /// the facts, their arguments in one list: a load of millions holds no clause of each
    facts: Vec<PendingFact>,
    fact_args: Vec<Term>,
    /// the clause being classified is a ground fact of now; the text of the others; the heads of declarations
    /// written as ground facts
    now: bool,
    rules: String,
    looked: Vec<rofl_parse::Lit>,
    unready: Vec<String>,
    diags: Vec<String>,
    decls: Vec<(Sym, usize, Sym, Option<i64>)>,
    tags: Vec<(Sym, usize, Sym)>,
    doms: Vec<(Lit, Lit, Vec<BodyElem>, usize)>,
    ords: Vec<(Sym, Sym, Vec<Sym>, usize)>,
    structs: Vec<rofl_parse::Clause>,
    lowered: Vec<String>,
    declared: std::collections::HashSet<Sym>,
    closure_of: HashMap<Sym, Sym>,
    aliased: std::collections::HashSet<Sym>,
    nearests: std::collections::HashSet<Sym>,
    batch_rules: std::collections::HashSet<Sym>,
    batch_facts: std::collections::HashSet<Sym>,
}

#[derive(Clone, Copy)]
struct PendingFact {
    rel: Sym,
    persp: Term,
    temporal: Temporal,
    now: bool,
    at: u32,
    len: u32,
}

impl Pending {
    fn new(e: &mut Eval) -> Pending {
        Pending {
            declared: crate::structure::declared(&e.h, &e.v, &mut e.store),
            closure_of: crate::structure::closures(&e.h, &e.v, &mut e.store),
            aliased: crate::structure::aliased(&e.h, &e.v, &mut e.store),
            nearests: crate::structure::nearests(&e.h, &e.v, &mut e.store),
            ..Default::default()
        }
    }

    fn ready_push(&mut self, c: Clause) {
        if c.body.is_empty() {
            let h = c.head;
            self.facts.push(PendingFact { rel: h.rel, persp: h.persp, temporal: h.temporal, now: self.now, at: self.fact_args.len() as u32, len: h.args.len() as u32 });
            self.fact_args.extend(h.args);
        } else {
            self.rule_at.push(self.facts.len());
            self.ready.push(c);
        }
    }

    /// A clause of the load taken in.
    fn take(&mut self, e: &mut Eval, pc: &rofl_parse::Clause, who: Option<&str>, trusted: bool) {
        let fact = pc.body.is_empty() && pc.lattice.is_none() && pc.head.tense == rofl_parse::Tense::Now && pc.head.args.iter().all(|t| e.h.is_ground(*t));
        if !fact {
            self.rules.push_str(&rofl_parse::rule_line(&e.h, pc));
            self.rules.push('\n');
        }
        let plain = !pc.want && pc.structure.is_none() && pc.ord.is_none() && pc.dom.is_none() && pc.lattice.is_none();
        if fact && !plain {
            self.looked.push(pc.head.clone());
        }
        self.now = fact;
        self.classify(e, pc, who, trusted);
    }

    /// A block of rows: its first taken as a clause is, and where that made it a fact as written, the others taken as
    /// facts like it, without a clause each: what a fact is checked for is its relation's and book's, the same for
    /// every row of a block, but for `authority`, whose check reads its arguments.
    fn rows(&mut self, e: &mut Eval, r: &rofl_parse::Rows, who: Option<&str>, trusted: bool) {
        if r.n == 0 {
            return;
        }
        let (facts, diags, unready) = (self.facts.len(), self.diags.len(), self.unready.len());
        self.take(e, &r.clause(0), who, trusted);
        let row = |k: usize| &r.args[k * r.arity..(k + 1) * r.arity];
        let alike = self.facts.len() == facts + 1
            && self.diags.len() == diags
            && self.unready.len() == unready
            && r.rel != e.v.authority
            && self.fact_args[self.facts[facts].at as usize..] == *row(0);
        if !alike {
            for k in 1..r.n {
                self.take(e, &r.clause(k), who, trusted);
            }
            return;
        }
        let f = self.facts[facts];
        self.facts.reserve(r.n - 1);
        self.fact_args.reserve((r.n - 1) * r.arity);
        for k in 1..r.n {
            self.facts.push(PendingFact { at: self.fact_args.len() as u32, ..f });
            self.fact_args.extend_from_slice(row(k));
        }
    }

    fn classify(&mut self, e: &mut Eval, pc: &rofl_parse::Clause, who: Option<&str>, trusted: bool) {
        if pc.want {
            self.want(e, pc);
        } else if let Some(st) = &pc.structure {
            self.structure(e, pc, st);
        } else if pc.ord.is_some() {
            self.order(e, pc, who);
        } else if pc.dom.is_some() {
            match check_dominance(&mut e.h, &e.v, pc, who) {
                Ok(d) => self.doms.push(d),
                Err(d) => self.diags.push(d),
            }
        } else if pc.lattice.is_some() {
            self.lattice(e, pc);
        } else {
            self.clause(e, pc, who, trusted);
        }
    }

    fn want(&mut self, e: &mut Eval, pc: &rofl_parse::Clause) {
        match lower_want(&mut e.h, &e.v, pc) {
            Ok((rule, texts)) => {
                match to_clause(&mut e.h, &e.v, &rule).and_then(|c| check_clause(&e.h, &e.v, &c, None, true)) {
                    Ok(r) => self.ready_push(r),
                    Err(d) => self.diags.push(d),
                }
                self.lowered.extend(texts);
            }
            Err(d) => self.diags.push(d),
        }
    }

    fn structure(&mut self, e: &mut Eval, pc: &rofl_parse::Clause, st: &rofl_parse::Structure) {
        let stored = if st.closure.is_some() || st.source.is_some() { crate::structure::concluded_by_rules(&e.h, &e.v, &mut e.store) } else { Default::default() };
        let (batch_rules, batch_facts, store) = (&self.batch_rules, &self.batch_facts, &e.store);
        let concluded = |cl: Sym| -> Option<String> {
            if stored.contains(&cl) || batch_rules.contains(&cl) {
                Some("a rule".to_string())
            } else if batch_facts.contains(&cl) || store.rel_count(cl) > 0 {
                Some("a fact".to_string())
            } else {
                None
            }
        };
        // a name an alias cannot take: another alias's, or a tree's closure
        let taken: std::collections::HashSet<Sym> = self.aliased.iter().chain(self.closure_of.keys()).copied().collect();
        match crate::structure::check_decl(&e.h, &e.v, pc, &self.declared, &taken, &concluded) {
            Ok(()) if st.cond.is_some() => {
                self.declared.insert(pc.head.rel);
                self.nearests.insert(pc.head.rel);
                self.lowered.extend(crate::structure::lower_nearest(&e.h, pc));
                self.structs.push(pc.clone());
            }
            Ok(()) if st.source.is_some() => {
                self.aliased.insert(pc.head.rel);
                self.batch_rules.insert(pc.head.rel);
                self.lowered.push(crate::structure::lower_alias(&e.h, pc));
                self.structs.push(pc.clone());
            }
            Ok(()) => {
                self.declared.insert(pc.head.rel);
                if let Some(cl) = st.closure {
                    self.declared.insert(cl);
                    self.closure_of.insert(cl, pc.head.rel);
                    self.lowered.extend(crate::structure::lower_closure(&e.h, pc));
                }
                self.structs.push(pc.clone());
            }
            Err(d) => self.diags.push(d),
        }
    }

    fn order(&mut self, e: &mut Eval, pc: &rofl_parse::Clause, who: Option<&str>) {
        match lower_order(&e.h, &e.v, pc) {
            Ok(texts) => {
                let first = self.doms.len();
                for t in &texts {
                    let lowered = rofl_parse::parse(&mut e.h, t).expect("a lowered order reads");
                    match check_dominance(&mut e.h, &e.v, &lowered[0], who) {
                        Ok(d) => self.doms.push(d),
                        Err(d) => self.diags.push(d),
                    }
                }
                self.ords.push((pc.head.rel, pc.lattice.unwrap(), pc.ord.clone().unwrap(), first));
            }
            Err(d) => self.diags.push(d),
        }
    }

    fn lattice(&mut self, e: &mut Eval, pc: &rofl_parse::Clause) {
        match check_lattice_decl(&e.h, &e.v, pc) {
            Ok((r, n, alg, _)) if pc.tag => self.tags.push((r, n, alg)),
            Ok(d) => self.decls.push(d),
            Err(d) => self.diags.push(d),
        }
    }

    fn clause(&mut self, e: &mut Eval, pc: &rofl_parse::Clause, who: Option<&str>, trusted: bool) {
        match to_clause(&mut e.h, &e.v, pc) {
            Ok(c) => {
                if let Some(d) = crate::structure::check_closure_head(&e.h, &c, &self.closure_of, &self.aliased, &self.nearests) {
                    self.diags.push(d);
                    return;
                }
                if c.body.is_empty() {
                    self.batch_facts.insert(c.head.rel);
                } else {
                    self.batch_rules.insert(c.head.rel);
                }
                // The RESOLVED clauses come back from the checker, so admission does not
                // resolve a second time.
                match check_clause(&e.h, &e.v, &c, who, trusted) {
                    Ok(r) => self.ready_push(r),
                    Err(d) => self.unready.push(d),
                }
            }
            Err(d) => self.diags.push(d),
        }
    }
}

/// THE RULES A TEXT NAMES, each as a load of it writes it: its id and the rows of it the store keeps (a sealed body
/// withheld as `admit_clause` withholds it). Nothing is written. Refused where the text holds anything but rules.
pub fn rules_named(e: &mut Eval, text: &str) -> Result<Vec<NamedRule>, String> {
    let mut stored = None;
    rules_named_in(e, text, &mut stored)
}

type NamedRule = (Sym, Vec<(Sym, Vec<Term>)>);

/// The program's rules as texts are named against them, read from the kernel's book once for all the texts of a run.
struct Stored {
    sealed: Vec<Sym>,
    rules: Vec<crate::reflect::DRule>,
    ids: std::collections::HashSet<Sym>,
    /// by the text without its variables' names, filled where a text is not written as the program holds it
    like: std::cell::OnceCell<HashMap<String, Vec<usize>>>,
}

impl Stored {
    fn read(e: &mut Eval) -> Stored {
        let sealed = sealed_rels(e);
        let (rules, _) = crate::reflect::decode_rules(&mut e.h, &e.v, &mut e.store);
        Stored { sealed, ids: rules.iter().map(|d| d.id).collect(), rules, like: Default::default() }
    }

    fn like(&self, key: &str) -> &[usize] {
        let by = self.like.get_or_init(|| {
            let mut by: HashMap<String, Vec<usize>> = HashMap::new();
            for (i, d) in self.rules.iter().enumerate() {
                by.entry(crate::reflect::alpha_key(&d.canon)).or_default().push(i);
            }
            by
        });
        by.get(key).map_or(&[], |v| v)
    }
}

/// `rules_named` against a program read by the first text that needs it.
fn rules_named_in(e: &mut Eval, text: &str, stored: &mut Option<Stored>) -> Result<Vec<NamedRule>, String> {
    let clauses = rofl_parse::parse(&mut e.h, text)?;
    let mut p = Pending::new(e);
    for pc in &clauses {
        let plain = !pc.want && pc.structure.is_none() && pc.ord.is_none() && pc.dom.is_none() && pc.lattice.is_none() && !pc.tag && !pc.body.is_empty();
        if !plain {
            return Err(format!("a rule is named by its text as written in the program: {} is not a rule", rofl_parse::show(&e.h, pc)));
        }
        p.clause(e, pc, None, false);
    }
    p.diags.append(&mut p.unready);
    if !p.diags.is_empty() {
        return Err(p.diags.join("; "));
    }
    let stored = &*stored.get_or_insert_with(|| Stored::read(e));
    let mut out = Vec::new();
    for c in &p.ready {
        let (id, facts) = encode_rule(&mut e.h, &e.v, c);
        let id = e.h.intern(&id);
        // as written, or else the one rule the program holds that differs from it only by its variables' names
        let (id, facts) = if brk!("rule_named_as_written_only" => true; stored.ids.contains(&id)) {
            (id, facts)
        } else {
            let mut r = c.clone();
            resolve_clause_books(&e.v, &mut r);
            let key = crate::reflect::alpha_key(&canon_clause(&e.h, &r));
            let like = stored.like(&key);
            match *like {
                [] => (id, facts),
                [i] => {
                    let d = &stored.rules[i];
                    let (did, dfacts) = encode_rule(&mut e.h, &e.v, &d.clause);
                    if e.h.intern(&did) != d.id {
                        return Err(format!("the rule {} does not read back as written", e.h.name(d.id)));
                    }
                    (d.id, dfacts)
                }
                _ => return Err(format!("{} names {} rules that differ only by their variables; name one as the program writes it", canon_clause(&e.h, c), like.len())),
            }
        };
        let rows = facts.into_iter().filter(|f| !stored.sealed.contains(&f.rel)).map(|f| (f.rel, f.args)).collect();
        out.push((id, rows));
    }
    Ok(out)
}

fn lower_declared(e: &mut Eval, lowered: &[String], diags: &mut Vec<String>) -> Vec<Clause> {
    let mut low: Vec<Clause> = Vec::with_capacity(lowered.len());
    for t in lowered {
        let pcs = rofl_parse::parse(&mut e.h, t).expect("a lowered declaration reads");
        match to_clause(&mut e.h, &e.v, &pcs[0]).and_then(|c| check_clause(&e.h, &e.v, &c, None, true)) {
            Ok(r) => low.push(r),
            Err(d) => diags.push(d),
        }
    }
    low
}

// THE DECLARATION IS ONE KERNEL ROW, timeless like the semantics
// declaration: which algebra a relation has is a property of the program.
fn write_lattice_rows(e: &mut Eval, decls: &[(Sym, usize, Sym, Option<i64>)]) {
    for (rel, n, op, widen) in decls {
        let (ld, kp) = (e.v.lattice_decl, e.v.kernel_persp);
        let args = brk!("lattice_op_min" => [Term::atom(*rel), Term::int(*n as i64), Term::atom(e.v.op_sym(AggOp::Min))],
                        "lattice_arity_short" => [Term::atom(*rel), Term::int(*n as i64 - 1), Term::atom(*op)];
                        [Term::atom(*rel), Term::int(*n as i64), Term::atom(*op)]);
        e.store.add(&e.h, ld, kp, &args, F_BASE);
        // a declared widening is a row of its own: `lattice_widen(Rel, N)`
        if let Some(w) = widen {
            let w = brk!("widen_row_late" => *w + 1; *w);
            e.store.add(&e.h, e.v.lattice_widen, kp, &[Term::atom(*rel), Term::int(w)], F_BASE);
        }
        e.store.dirty = true;
    }
}

// A TAG IS ONE KERNEL ROW too, `tag_decl(Rel, Arity, Alg)`
// (docs/aggregates.md, "Tags, as built").
fn write_tag_rows(e: &mut Eval, tags: &[(Sym, usize, Sym)]) {
    for (rel, n, alg) in tags {
        let n = brk!("tag_arity_short" => *n as i64 - 1; *n as i64);
        e.store.add(&e.h, e.v.tag_decl, e.v.kernel_persp, &[Term::atom(*rel), Term::int(n), Term::atom(*alg)], F_BASE);
        e.store.dirty = true;
    }
}

// A DOMINANCE RULE IS ITS REFLECTION (docs/aggregates.md, "Subsumption,
// as built"): rows in the kernel's book, the body a rule body's
fn write_dominance_rows(e: &mut Eval, doms: &[(Lit, Lit, Vec<BodyElem>, usize)]) -> Vec<Sym> {
    let mut dom_ids: Vec<Sym> = Vec::new();
    for (lo, hi, body, k) in doms {
        for b in body {
            for l in b.lits_deep() {
                if let Some(p) = l.persp.as_atom() {
                    register_persp(&mut e.h, &e.v, &mut e.store, p);
                }
            }
        }
        let drop = sealed_rels(e);
        let k = brk!("dominance_key_long" => *k + 1; *k);
        let (id, facts) = encode_dominance(&mut e.h, &e.v, lo, hi, body, k);
        dom_ids.push(e.h.intern(&id));
        for f in facts {
            if drop.contains(&f.rel) {
                continue;
            }
            e.store.add(&e.h, f.rel, e.v.kernel_persp, &f.args, F_BASE);
        }
        e.store.dirty = true;
    }
    dom_ids
}

// A DECLARED ORDER is a row for each value it compares: its kind, place,
// direction and the dominance rule strict in it
fn write_order_rows(e: &mut Eval, ords: &[(Sym, Sym, Vec<Sym>, usize)], dom_ids: &[Sym]) {
    for (rel, kind, dirs, first) in ords {
        for (i, d) in dirs.iter().enumerate() {
            let row = [Term::atom(*rel), Term::atom(*kind), Term::int(i as i64 + 1), Term::atom(*d), Term::atom(brk!("order_row_rule_first" => dom_ids[*first]; dom_ids[first + i]))];
            e.store.add(&e.h, e.v.order_comp, e.v.kernel_persp, &row, F_BASE);
        }
        e.store.dirty = true;
    }
}

// A DECLARED STRUCTURE is its kernel rows, timeless: `structure_decl(Rel, Arity, Kind)` and a
// `structure_role(Rel, Pos, Role)` for each marked argument (docs/data-structures.md)
fn write_structure_rows(e: &mut Eval, structs: &[rofl_parse::Clause]) {
    for c in structs {
        let st = c.structure.as_ref().unwrap();
        let kp = e.v.kernel_persp;
        let row = [Term::atom(c.head.rel), Term::int(brk!("function_arity_short" => c.head.args.len() as i64 - 1; c.head.args.len() as i64)), Term::atom(st.kind)];
        e.store.add(&e.h, e.v.structure_decl, kp, &row, F_BASE);
        if let Some(cl) = st.closure.filter(|_| !brk!("tree_closure_row_unwritten" => true; false)) {
            e.store.add(&e.h, e.v.structure_closure, kp, &[Term::atom(c.head.rel), Term::atom(cl)], F_BASE);
        }
        for (i, r) in st.roles.iter().enumerate() {
            if let Some(r) = r.filter(|_| !brk!("function_roles_unread" => true; false)) {
                e.store.add(&e.h, e.v.structure_role, kp, &[Term::atom(c.head.rel), Term::int(i as i64 + 1), Term::atom(r)], F_BASE);
            }
        }
        e.store.dirty = true;
    }
}

/// Where a rule is written, and the rule as the parser read it.
pub struct Written {
    pub file: String,
    pub line: usize,
    pub clause: rofl_parse::Clause,
}

/// Each of the rules `ids`, by the file and line it is written at: only a clause with the head and the body's length of
/// one of them is named, so a world of thousands of rules names a handful.
/// A rule the engine rewrote (`r…_v5`) is named by the rule it was written as.
pub fn written(e: &mut Eval, sources: &[(String, String)], ids: &[Sym], copies: &HashMap<Sym, usize>) -> HashMap<Sym, Written> {
    let mut by: HashMap<Sym, Sym> = HashMap::new();
    for &id in ids {
        let name = e.h.name(id).to_string();
        by.insert(name.split_once("_v").map_or(id, |(b, _)| e.h.intern(b)), id);
    }
    // (a rule folded from its copies is found by any of them, its length as written not known from one)
    let copy_of = |r: Sym, id: Sym| r == id || e.h.name(r).strip_prefix(e.h.name(id)).is_some_and(|t| t.starts_with("_v"));
    let shapes: Vec<(Sym, Option<usize>)> = ids.iter().filter_map(|id| e.rules.iter().find(|r| copy_of(r.id, *id)).map(|r| (r.clause.head.rel, (r.id == *id && copies.get(id).is_none_or(|&n| n == 1) && !e.h.name(r.id).contains("_v")).then_some(r.clause.body.len())))).collect();
    let (mut at, mut stored) = (HashMap::new(), None);
    for (file, text) in sources {
        if !text.contains(":-") { continue; }
        let Ok(cs) = rofl_parse::clause_lines(&mut e.h, text) else { continue };
        for (line, clause) in cs.into_iter().filter(|(_, c)| plain_rule(c) && shapes.iter().any(|&(r, n)| r == c.head.rel && n.is_none_or(|n| n == c.body.len()))) {
            let text = rofl_parse::rule_line(&e.h, &clause);
            let named = rules_named_in(e, &text, &mut stored).ok().and_then(|v| v.first().map(|x| x.0));
            if let Some(&id) = named.and_then(|n| by.get(&n)) { at.entry(id).or_insert(Written { file: file.clone(), line, clause }); }
        }
    }
    at
}

/// Each rule of a file's text: its line, its name in the kernel's book and its text.
pub fn rules_at(e: &mut Eval, text: &str) -> Vec<(usize, String, String)> {
    let Ok(cs) = rofl_parse::clause_lines(&mut e.h, text) else { return Vec::new() };
    let (mut out, mut stored) = (Vec::new(), None);
    for (line, c) in cs.into_iter().filter(|(_, c)| plain_rule(c)) {
        let said = rofl_parse::rule_line(&e.h, &c);
        for (id, _) in rules_named_in(e, &said, &mut stored).unwrap_or_default() {
            out.push((line, e.h.name(id).to_string(), said.clone()));
        }
    }
    out
}

fn plain_rule(c: &rofl_parse::Clause) -> bool {
    !c.want && c.structure.is_none() && c.ord.is_none() && c.dom.is_none() && c.lattice.is_none() && !c.tag && !c.body.is_empty() && matches!(c.head.tense, Tense::Now | Tense::Next)
}
