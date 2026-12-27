//! THE ALGEBRA OF A CELL: what each aggregate operation folds, and the laws
//! that make the fold a function of the members and not of their order.
//!
//! The invertible class accumulates in i128 and checks the term range once,
//! on the total (`finish`): a range check on every partial sum made the same
//! members a value in one order and a hole in another
//! (f_a_checked_partial_sum_made_overflow_depend_on_member_order).
//!
//! A cell maps a key to a value and merges a contribution in with ⊕
//! (docs/aggregates.md, "One cell engine, two syntaxes"). The class decides
//! everything else: an invertible ⊕ (count, sum) needs a projection key and
//! keeps every member as a Group, so a retraction can subtract; an idempotent
//! total order (min, max, or, and) keeps only the members that reach the final
//! value, as a Best. The laws are checked below over seeded random inputs, in
//! the shape of grafema's `derive/tag.rs` battery.
//!
//! The threshold `at_least(N, X : body)` is a class of its own: it folds no
//! value, it asks whether N distinct projection tuples exist, and that
//! question is monotone — a set that reaches N is reached by every superset —
//! so it may recurse. Its witness is a Quorum: the first N members in the
//! canonical order (`quorum`), whatever order they arrived in.
//!
//! The holistic class (median, quantile, rank) has no ⊕ at all: its value is
//! a function of the whole multiset of members, recomputed from the sorted
//! values (`holistic`), so it is stratified, keeps every member as a Group,
//! and is the same whatever order the members came in.
//!
//! The idempotent JOIN class (union, hull, bitor) is the lattice whose ⊕
//! builds a value no contribution was: `set(a) ⊔ set(b)` is `set(a,b)`. Its
//! values are terms, each in ONE canonical spelling (`join_canon`), so that
//! two equal values are one hash-consed term and one fact key: a set is
//! `set(E, ...)` with its elements in the kernel's order (the order of their
//! canonical text, `cmp_js`) and no repeat; an interval `iv(Lo, Hi)` with
//! `Lo <= Hi`; a bitset an Int of [0, 2^60). The join is computed on the
//! canonical forms and is canonical again; `join_leq` is its order, `a ⊑ b`
//! exactly when `a ⊔ b = b`. The laws below hold it to that.
use crate::reflect::Vocab;
use crate::term::{cmp_js, parts, remade, Heap, Sym, Term, TermK};
use crate::walk::{any, fold};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
/// `Dominance` is no aggregate a program writes: it is the algebra of a
/// subsumptive relation (docs/aggregates.md, "Subsumption, as built"), whose
/// cell is an antichain its dominance rules decide, held beside the lattices.
pub enum AggOp { Count, Sum, Min, Max, Or, And, AtLeast, Median, Quantile, Rank, Union, Hull, BitOr, Dominance }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class { Invertible, IdempotentOrder, IdempotentJoin, Threshold, Holistic, PartialOrder }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WitnessKind { Group, Best, Quorum, Cover, Antichain }

/// The algebra of a cell as flags: what a delta engine needs to know to
/// maintain it, never what `class` alone says (a join lattice is idempotent and
/// a lattice; a quantile is neither). `tag` is a semiring tag's own cell, set
/// by `Algebra::tag`, since a tag is no `AggOp`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Algebra(pub u8);

/// How a delta engine updates a cell when one contribution is retracted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strategy {
    /// `AggOp::subtract` the member's value from the total
    Subtract,
    /// derive the cell again from the facts that support it
    Rederive,
    /// the value is a function of the whole group: recompute the group
    Recompute,
    /// no delta can promise the value a fresh evaluation reaches (a widening
    /// depends on the order its iterations ran in): evaluate again
    Full,
}

impl Algebra {
    pub const IDEMPOTENT: u8 = 1;
    pub const INVERTIBLE: u8 = 2;
    pub const HOLISTIC: u8 = 4;
    pub const LATTICE: u8 = 8;
    pub const TAG: u8 = 16;
    pub const WIDENING: u8 = 32;
    pub fn has(self, f: u8) -> bool {
        self.0 & f != 0
    }
    /// A semiring tag's cell: its ⊕ is idempotent (boolean, tropical) or
    /// invertible (counting).
    pub fn tag(idempotent: bool) -> Algebra {
        Algebra(Self::TAG | if idempotent { Self::IDEMPOTENT | Self::LATTICE } else { Self::INVERTIBLE })
    }
    /// The strategy the flags give, in the order a delta engine prefers: an
    /// invertible cell subtracts, a holistic one recomputes its group, and
    /// anything else (an idempotent cell has no inverse) derives again.
    pub fn strategy(self) -> Strategy {
        if self.has(Self::WIDENING) {
            Strategy::Full
        } else if self.has(Self::INVERTIBLE) {
            Strategy::Subtract
        } else if self.has(Self::HOLISTIC) {
            Strategy::Recompute
        } else {
            Strategy::Rederive
        }
    }
    /// The flags `text` spells; a name that is none of them is dropped.
    pub fn from_text(t: &str) -> Algebra {
        let all = [(Self::IDEMPOTENT, "idempotent"), (Self::INVERTIBLE, "invertible"), (Self::HOLISTIC, "holistic"), (Self::LATTICE, "lattice"), (Self::TAG, "tag"), (Self::WIDENING, "widening")];
        Algebra(t.split(',').filter_map(|n| all.iter().find(|(_, x)| *x == n).map(|(b, _)| *b)).fold(0, |a, b| a | b))
    }
    /// `idempotent,lattice`, in a fixed order; `-` for none.
    pub fn text(self) -> String {
        let names = [(Self::IDEMPOTENT, "idempotent"), (Self::INVERTIBLE, "invertible"), (Self::HOLISTIC, "holistic"), (Self::LATTICE, "lattice"), (Self::TAG, "tag"), (Self::WIDENING, "widening")];
        let v: Vec<&str> = names.iter().filter(|(b, _)| self.has(*b)).map(|(_, n)| *n).collect();
        if v.is_empty() { "-".into() } else { v.join(",") }
    }
}

impl Strategy {
    pub fn name(self) -> &'static str {
        match self {
            Strategy::Subtract => "subtract",
            Strategy::Rederive => "rederive",
            Strategy::Recompute => "recompute",
            Strategy::Full => "full",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Val { Int(i128), Bool(bool) }

/// What one contribution did to the accumulator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step { Unchanged, Tied, Improved(Val) }

/// The term range, which is also the value range: past it there is no term,
/// so an aggregate that would leave it writes a hole and has no value.
pub const INT_MIN: i64 = -(1 << 60);
pub const INT_MAX: i64 = (1 << 60) - 1;

impl AggOp {
    pub fn name(self) -> &'static str {
        match self {
            AggOp::Count => "count",
            AggOp::Sum => "sum",
            AggOp::Min => "min",
            AggOp::Max => "max",
            AggOp::Or => "or",
            AggOp::And => "and",
            AggOp::AtLeast => "at_least",
            AggOp::Median => "median",
            AggOp::Quantile => "quantile",
            AggOp::Rank => "rank",
            AggOp::Union => "union",
            AggOp::Hull => "hull",
            AggOp::BitOr => "bitor",
            AggOp::Dominance => "subsumption",
        }
    }
    pub fn from_name(s: &str) -> Option<AggOp> {
        Some(match s {
            "count" => AggOp::Count,
            "sum" => AggOp::Sum,
            "min" => AggOp::Min,
            "max" => AggOp::Max,
            "or" => AggOp::Or,
            "and" => AggOp::And,
            "at_least" => AggOp::AtLeast,
            "median" => AggOp::Median,
            "quantile" => AggOp::Quantile,
            "rank" => AggOp::Rank,
            "union" => AggOp::Union,
            "hull" => AggOp::Hull,
            "bitor" => AggOp::BitOr,
            _ => return None,
        })
    }
    pub fn class(self) -> Class {
        match self {
            AggOp::Count | AggOp::Sum => Class::Invertible,
            AggOp::AtLeast => Class::Threshold,
            AggOp::Median | AggOp::Quantile | AggOp::Rank => Class::Holistic,
            AggOp::Union | AggOp::Hull | AggOp::BitOr => Class::IdempotentJoin,
            AggOp::Dominance => Class::PartialOrder,
            _ => Class::IdempotentOrder,
        }
    }
    /// Count, sum and the holistic operations are sets of projection tuples:
    /// two solutions with one tuple are one member. The idempotent orders
    /// merge equal values anyway, so a member there is a derivation.
    pub fn dedup_by_projection(self) -> bool {
        matches!(self.class(), Class::Invertible | Class::Threshold | Class::Holistic)
    }
    /// How many of the written terms come before the projection: quantile's
    /// percent and rank's subject, read from outside and never a member's.
    pub fn params(self) -> usize {
        match self {
            AggOp::Quantile | AggOp::Rank => 1,
            _ => 0,
        }
    }

    /// A member's value as the fold reads it. Count reads no value (every
    /// member is one); sum, min and max read an integer; or and and read the
    /// atoms `true` and `false`. Anything else is `agg_type_error`.
    pub fn lift(self, v: &Vocab, t: Term) -> Result<Val, Sym> {
        match self {
            AggOp::Count | AggOp::AtLeast => Ok(Val::Int(1)),
            AggOp::Sum | AggOp::Min | AggOp::Max | AggOp::Median | AggOp::Quantile | AggOp::Rank => match t.kind() {
                TermK::Int(n) => Ok(Val::Int(n as i128)),
                _ => Err(v.agg_type_reason),
            },
            AggOp::Or | AggOp::And => match t.as_atom() {
                Some(a) if a == v.a_true => Ok(Val::Bool(true)),
                Some(a) if a == v.a_false => Ok(Val::Bool(false)),
                _ => Err(v.agg_type_reason),
            },
            // a join's value is a term, read by `join_canon`; a subsumptive
            // relation's is a tuple its dominance rules compare
            AggOp::Union | AggOp::Hull | AggOp::BitOr | AggOp::Dominance => Err(v.agg_type_reason),
        }
    }

    /// ⊕: merge one contribution into the accumulator. A count or sum is
    /// carried in i128, where no partial sum of term-range members can wrap,
    /// and is range-checked only by `finish`.
    pub fn insert(self, v: &Vocab, acc: Option<Val>, x: Val) -> Result<Step, Sym> {
        let Some(a) = acc else { return Ok(Step::Improved(x)) };
        match (self, a, x) {
            (AggOp::Count | AggOp::Sum, Val::Int(a), Val::Int(b)) => match a.checked_add(b) {
                Some(s) if s == a => Ok(Step::Unchanged),
                Some(s) => Ok(Step::Improved(Val::Int(s))),
                None => Err(v.agg_overflow_reason),
            },
            (AggOp::Min, Val::Int(a), Val::Int(b)) => Ok(order(b.cmp(&a), x)),
            (AggOp::Max, Val::Int(a), Val::Int(b)) => brk!("max" => Ok(order(b.cmp(&a), x)); Ok(order(a.cmp(&b), x))),
            (AggOp::Or, Val::Bool(a), Val::Bool(b)) => Ok(order(a.cmp(&b), x)),
            (AggOp::And, Val::Bool(a), Val::Bool(b)) => Ok(order(b.cmp(&a), x)),
            _ => Err(v.agg_type_reason),
        }
    }

    /// THE ALGEBRA FLAGS a delta engine picks its strategy from, mechanically
    /// (docs/aggregates.md, "Ready for the incremental engine"). Recorded with
    /// every cell (`CellRec::alg`), and printed in `canonical_state`.
    pub fn algebra(self) -> Algebra {
        let bits = match self.class() {
            Class::Invertible => Algebra::INVERTIBLE,
            Class::IdempotentOrder | Class::IdempotentJoin | Class::Threshold => Algebra::IDEMPOTENT | Algebra::LATTICE,
            Class::Holistic => Algebra::HOLISTIC,
            Class::PartialOrder => Algebra::IDEMPOTENT,
        };
        Algebra(bits)
    }
}

impl AggOp {
}

/// A holistic group's values sorted ascending, and its distinct values. A
/// rank over a tuple (`rank(S1, S2 ; K1, desc(K2) : body)`) has no integers:
/// `tup` holds its distinct key tuples in the order `rank_cmp` gives them.
#[derive(Clone, Debug)]
pub struct Sorted {
    pub values: Vec<i128>,
    pub distinct: Vec<i128>,
    pub tup: Vec<Vec<KeyAtom>>,
    pub desc: Vec<bool>,
}

/// One element of a rank key. Int sorts before Atom and Atom before Str; Ints
/// by value, Atoms and Strs by their text in the kernel's order (`cmp_js`).
/// Anything else (a compound term) is no key: `agg_type_error`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum KeyAtom { Int(i128), Atom(String), Str(String) }

impl KeyAtom {
}

/// A rank key element as the source writes it: `(descending, wrapped)` for
/// `desc(T)`, `asc(T)` and a bare `T`.
pub fn key_dir(h: &Heap, t: Term) -> (bool, bool) {
    if let TermK::Func(i) = t.kind() {
        if h.fargs(i).len() == 1 {
            match h.name(h.fname(i)) {
                "desc" => return (true, true),
                "asc" => return (false, true),
                _ => {}
            }
        }
    }
    (false, false)
}

impl Sorted {
}

/// THE JOIN CARRIERS. Every function here reads and returns canonical terms
/// (`join_canon`); `join` and `join_leq` assume both sides are canonical.
/// `keys` caches each element's canonical text, the key of the kernel's
/// order: a set is merged and searched in that order, never re-sorted.
impl AggOp {
    pub fn is_join(self) -> bool {
        self.class() == Class::IdempotentJoin
    }

    /// A contribution as its carrier's canonical value, or `agg_type_error`
    /// for a term outside the carrier: a set is `set(E, ...)` with at least
    /// one ground element, returned sorted and without repeats; an interval
    /// `iv(Lo, Hi)` of two integers with `Lo <= Hi`; a bitset an integer of
    /// [0, 2^60). There is no empty set and no empty interval: the bottom of
    /// a join lattice is a cell with no fact.
    pub fn join_canon(self, h: &mut Heap, v: &Vocab, keys: &mut KeyCache, t: Term) -> Result<Term, Sym> {
        match self {
            AggOp::Union => {
                let Some(xs) = set_elems(h, v, t) else { return Err(v.agg_type_reason) };
                if xs.is_empty() || !xs.iter().all(|x| h.is_ground(*x)) {
                    return Err(v.agg_type_reason);
                }
                let xs = xs.to_vec();
                let xs = sort_terms(h, keys, xs);
                Ok(mk_set(h, v, xs))
            }
            AggOp::Hull => match iv_bounds(h, v, t) {
                Some((lo, hi)) if brk!("join_iv_inverted" => true; lo <= hi) => Ok(t),
                _ => Err(v.agg_type_reason),
            },
            AggOp::BitOr => match t.kind() {
                TermK::Int(n) if n >= 0 => Ok(t),
                _ => Err(v.agg_type_reason),
            },
            _ => Err(v.agg_type_reason),
        }
    }

    /// `a ⊑ b`: every element of a is one of b's, a's interval inside b's,
    /// every bit of a set in b. Exactly when `join(a, b) == b`.
    ///
    /// Two canonical sets are sorted in one order without repeats and their
    /// equal elements are one hash-consed term, so a ⊆ b is one forward walk
    /// comparing term identities: no text, linear in |a| + |b|.
    pub fn join_leq(self, h: &Heap, v: &Vocab, a: Term, b: Term) -> Result<bool, OffCarrier> {
        match self {
            AggOp::Union => {
                let (xs, ys) = (set_elems(h, v, a).ok_or(OffCarrier)?, set_elems(h, v, b).ok_or(OffCarrier)?);
                let mut j = 0;
                for x in xs {
                    while j < ys.len() && ys[j] != *x {
                        j += 1;
                    }
                    if j == ys.len() {
                        return Ok(false);
                    }
                    j += 1;
                }
                Ok(true)
            }
            AggOp::Hull => {
                let ((l1, h1), (l2, h2)) = (iv_bounds(h, v, a).ok_or(OffCarrier)?, iv_bounds(h, v, b).ok_or(OffCarrier)?);
                Ok(l2 <= l1 && h1 <= h2)
            }
            AggOp::BitOr => {
                let (x, y) = (bits_of(a).ok_or(OffCarrier)?, bits_of(b).ok_or(OffCarrier)?);
                Ok(x & !y == 0)
            }
            _ => Err(OffCarrier),
        }
    }

    /// Which join carrier a term is spelled in, by its shape alone: a `set`
    /// term, an `iv` term, an integer. Whether it is a VALUE of that carrier
    /// is `join_canon`'s to say.
    pub fn join_carrier_of(h: &Heap, v: &Vocab, t: Term) -> Option<AggOp> {
        match t.kind() {
            TermK::Func(i) if h.fname(i) == v.f_set => Some(AggOp::Union),
            TermK::Func(i) if h.fname(i) == v.f_iv => Some(AggOp::Hull),
            TermK::Int(_) => Some(AggOp::BitOr),
            _ => None,
        }
    }
}

/// A join or an order test was handed a term outside the lattice's carrier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OffCarrier;

/// A bitset's bits, or None for what is no bitset.
fn bits_of(t: Term) -> Option<i64> {
    match t.kind() {
        TermK::Int(n) if n >= 0 => Some(n),
        _ => None,
    }
}

/// Each term's canonical text, the key of the kernel's order, kept once.
pub type KeyCache = std::collections::HashMap<Term, String>;

pub fn cache_keys(h: &Heap, keys: &mut KeyCache, xs: &[Term]) {
    for x in xs {
        keys.entry(*x).or_insert_with(|| h.canon(*x));
    }
}

/// Whether the canonical set `xs` holds `e`: a binary search in the kernel's
/// order, keyed by canonical text cached per element. The text is injective
/// on ground terms (an atom is an identifier, a string is quoted), so the
/// element found by text is `e` itself, which is checked rather than assumed.
pub fn set_contains(h: &Heap, keys: &mut KeyCache, xs: &[Term], e: Term) -> bool {
    let ke = h.canon(e);
    let mut key = |t: Term| -> String { keys.entry(t).or_insert_with(|| h.canon(t)).clone() };
    xs.binary_search_by(|x| cmp_js(&key(*x), &ke)).is_ok_and(|i| xs[i] == e)
}

/// A term with every ground set in it written as its canonical value, inner
/// sets first: what a program writes is the value it names, wherever it
/// stands (a fact, a body pattern, an operand, an explain request, a query),
/// so `set(b, a, b)` and `set(a, b)` are one term. A set with a variable is
/// left as written; `open_set` says where one may stand.
pub fn canon_set_literals(h: &mut Heap, v: &Vocab, keys: &mut KeyCache, t: Term) -> Term {
    if !has_set(h, v, t) {
        return t;
    }
    fold(h, t, |h, t| parts(h, t), |h, i, args| {
        if h.fname(i) == v.f_set && args.iter().all(|x| h.is_ground(*x)) {
            let xs = sort_terms(h, keys, args);
            return mk_set(h, v, xs);
        }
        remade(h, i, args)
    })
}

fn has_set(h: &Heap, v: &Vocab, t: Term) -> bool {
    any(t, |t, todo| match t.kind() {
        TermK::Func(i) => {
            todo.extend(h.fargs(i));
            h.fname(i) == v.f_set
        }
        _ => false,
    })
}

/// The first set in `t` written with a variable and more than one element:
/// which of its spellings is canonical depends on what the variables are
/// bound to, so as a pattern or a stored term it would hold only in the order
/// it is written. `set(X)` is one spelling whatever X is.
pub fn open_set(h: &Heap, v: &Vocab, t: Term) -> Option<Term> {
    let mut open = None;
    any(t, |t, todo| {
        let TermK::Func(i) = t.kind() else { return false };
        let args = h.fargs(i);
        todo.extend(args.iter().rev());
        if h.fname(i) == v.f_set && args.len() > 1 && !h.is_ground(t) {
            open = Some(t);
        }
        open.is_some()
    });
    open
}

/// `open_set` of a term the kernel canonicalises when it reads it (a join
/// head's value, an operand of `in` or `subset`): a set there may be open,
/// its elements may not.
pub fn open_set_below(h: &Heap, v: &Vocab, t: Term) -> Option<Term> {
    match set_elems(h, v, t) {
        Some(xs) => xs.iter().find_map(|x| open_set(h, v, *x)),
        None => open_set(h, v, t),
    }
}

/// The elements of a `set(...)` term as written, or None for any other term.
pub fn set_elems<'h>(h: &'h Heap, v: &Vocab, t: Term) -> Option<&'h [Term]> {
    match t.kind() {
        TermK::Func(i) if h.fname(i) == v.f_set => Some(h.fargs(i)),
        _ => None,
    }
}

/// An interval's infinite ends as `iv_bounds` reads them: outside the term
/// range, so no finite end is ever one of them, and the hull's `min`, `max`
/// and comparisons need no case of their own.
pub const NINF: i64 = i64::MIN;
pub const PINF: i64 = i64::MAX;

/// The bounds of an `iv(Lo, Hi)`: Lo an integer or `ninf`, Hi an integer or
/// `inf` (`NINF`, `PINF`), or None for any other term.
pub fn iv_bounds(h: &Heap, v: &Vocab, t: Term) -> Option<(i64, i64)> {
    let TermK::Func(i) = t.kind() else { return None };
    if h.fname(i) != v.f_iv {
        return None;
    }
    let end = |x: Term, inf: Sym, sentinel: i64| match x.kind() {
        TermK::Int(n) => Some(n),
        TermK::Atom(a) if a == inf => Some(sentinel),
        _ => None,
    };
    match h.fargs(i) {
        [lo, hi] => Some((end(*lo, v.a_ninf, NINF)?, end(*hi, v.a_inf, PINF)?)),
        _ => None,
    }
}

pub fn mk_set(h: &mut Heap, v: &Vocab, xs: Vec<Term>) -> Term {
    h.mkf(v.f_set, &xs)
}

pub fn mk_iv(h: &mut Heap, v: &Vocab, lo: i64, hi: i64) -> Term {
    let end = |x: i64| match x {
        NINF => Term::atom(v.a_ninf),
        PINF => Term::atom(v.a_inf),
        _ => Term::int(x),
    };
    h.mkf(v.f_iv, &[end(lo), end(hi)])
}

/// THE INTERVAL FUNCTIONS of `is` (docs/aggregates.md, "Widening, as
/// built"): `ivadd(A, B)`, `ivsub(A, B)`, `ivmul(A, K)` and `ivmeet(A, B)`,
/// each operand an interval or an integer (the interval of one point), `K`
/// an integer. Each is monotone in every interval operand, which is what lets
/// safety.rofl carry a hull's value through one inside its recursion; an
/// infinite end stays infinite, and a finite end past the term range is
/// `IvFault::Overflow`, never a wrapped or a clamped one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IvFn { Add, Sub, Mul, Meet }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IvFault { Type, Overflow }

impl IvFn {
    pub fn from_name(s: &str) -> Option<IvFn> {
        Some(match s {
            "ivadd" => IvFn::Add,
            "ivsub" => IvFn::Sub,
            "ivmul" => IvFn::Mul,
            "ivmeet" => IvFn::Meet,
            _ => return None,
        })
    }

    /// The function over two intervals given as their bounds. `Ok(None)` is
    /// the empty interval, which only `ivmeet` makes: no value, and no fault.
    pub fn apply(self, a: (i64, i64), b: (i64, i64)) -> Result<Option<(i64, i64)>, IvFault> {
        let fin = |x: i128| -> Result<i64, IvFault> {
            if (INT_MIN as i128..=INT_MAX as i128).contains(&x) { Ok(x as i64) } else { Err(IvFault::Overflow) }
        };
        let (a0, a1, b0, b1) = (a.0 as i128, a.1 as i128, b.0 as i128, b.1 as i128);
        Ok(Some(match self {
            IvFn::Add => (
                if a.0 == NINF || b.0 == NINF { NINF } else { fin(a0 + b0)? },
                if a.1 == PINF || b.1 == PINF { PINF } else { fin(a1 + b1)? },
            ),
            IvFn::Sub => (
                if a.0 == NINF || b.1 == PINF { NINF } else { fin(a0 - b1)? },
                if a.1 == PINF || b.0 == NINF { PINF } else { fin(brk!("ivsub_same_ends" => a1 - b1; a1 - b0))? },
            ),
            IvFn::Mul => {
                if b.0 != b.1 || b.0 == NINF || b.0 == PINF {
                    return Err(IvFault::Type);
                }
                let k = b0;
                match k.cmp(&0) {
                    std::cmp::Ordering::Equal => (0, 0),
                    std::cmp::Ordering::Greater => (
                        if a.0 == NINF { NINF } else { fin(a0 * k)? },
                        if a.1 == PINF { PINF } else { fin(a1 * k)? },
                    ),
                    std::cmp::Ordering::Less => (
                        if a.1 == PINF { NINF } else { fin(a1 * k)? },
                        if a.0 == NINF { PINF } else { fin(a0 * k)? },
                    ),
                }
            }
            IvFn::Meet => {
                let (lo, hi) = (a.0.max(b.0), brk!("ivmeet_keeps_high" => a.1; a.1.min(b.1)));
                if lo > hi {
                    return Ok(None);
                }
                (lo, hi)
            }
        }))
    }
}

/// A SEMIRING TAG (docs/aggregates.md, "Tags, as built"): `tag p(K..., alg
/// T).` keys a cell by the whole head, T its tag, and ⊗ runs through the
/// body: a firing's tag is its weight ⊗ the tags of the premises of the same
/// algebra, and ⊕ merges the firings of one fact. The carriers are integers:
///
/// | alg | carrier | ⊕ | ⊗ | one |
/// | tropical | Int | min | + | 0 |
/// | viterbi | [0, TAG_UNIT], a probability in millionths | max | ⌊a·b / TAG_UNIT⌋ | TAG_UNIT |
/// | trust | [0, TAG_UNIT] | max | min | TAG_UNIT |
/// | counting | Int >= 1, a number of derivations | + | · | 1 |
///
/// The flags decide: an idempotent ⊕ (every one but counting) recurses as an
/// order lattice of `order()`; counting is invertible, stratified, and refused
/// inside recursion (a derivation count over a cycle is no fixpoint).
/// Viterbi's ⊗ rounds down, so it is associative only to within one unit per
/// step; it is exactly commutative, monotone and distributive over ⊕, which
/// is what the fixpoint needs (the laws below).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TagAlg { Tropical, Viterbi, Trust, Counting }

/// Viterbi's and trust's one: a probability or a trust of 1, in millionths.
pub const TAG_UNIT: i64 = 1_000_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TagFault { Carrier, Overflow }

impl TagAlg {
    pub const ALL: [TagAlg; 4] = [TagAlg::Tropical, TagAlg::Viterbi, TagAlg::Trust, TagAlg::Counting];

    fn names(self) -> (&'static str, &'static str) {
        match self {
            TagAlg::Tropical => ("tropical", "$tropical"),
            TagAlg::Viterbi => ("viterbi", "$viterbi"),
            TagAlg::Trust => ("trust", "$trust"),
            TagAlg::Counting => ("counting", "$counting"),
        }
    }
    pub fn name(self) -> &'static str {
        self.names().0
    }
    pub fn from_name(s: &str) -> Option<TagAlg> {
        TagAlg::ALL.into_iter().find(|a| a.name() == s)
    }
    /// The engine's function of `is` for ⊗, `$tropical(A, B)` and so on: a
    /// name no program writes, which safety.rofl reads as a monotone step.
    pub fn times_name(self) -> &'static str {
        self.names().1
    }
    pub fn from_times_name(s: &str) -> Option<TagAlg> {
        TagAlg::ALL.into_iter().find(|a| a.times_name() == s)
    }
    pub fn idempotent(self) -> bool {
        self != TagAlg::Counting
    }
    /// The order lattice an idempotent tag is: the cell keeps the best
    /// firing, min for a cost, max for a probability or a trust.
    pub fn order(self) -> Option<AggOp> {
        match self {
            TagAlg::Tropical => Some(brk!("tropical_max" => AggOp::Max; AggOp::Min)),
            TagAlg::Viterbi | TagAlg::Trust => Some(AggOp::Max),
            TagAlg::Counting => None,
        }
    }
    pub fn one(self) -> i64 {
        match self {
            TagAlg::Tropical => 0,
            TagAlg::Viterbi | TagAlg::Trust => TAG_UNIT,
            TagAlg::Counting => 1,
        }
    }
    pub fn in_carrier(self, x: i64) -> bool {
        match self {
            TagAlg::Tropical => (INT_MIN..=INT_MAX).contains(&x),
            TagAlg::Viterbi | TagAlg::Trust => brk!("tag_carrier_open" => true; (0..=TAG_UNIT).contains(&x)),
            TagAlg::Counting => brk!("count_carrier_open" => true; (1..=INT_MAX).contains(&x)),
        }
    }
    fn fin(x: i128) -> Result<i64, TagFault> {
        if (INT_MIN as i128..=INT_MAX as i128).contains(&x) { Ok(x as i64) } else { Err(TagFault::Overflow) }
    }
    /// ⊗, on two values of the carrier; anything else is a fault, and a
    /// result past the term range an overflow, never a wrapped value.
    pub fn times(self, a: i64, b: i64) -> Result<i64, TagFault> {
        if !self.in_carrier(a) || !self.in_carrier(b) {
            return Err(TagFault::Carrier);
        }
        let (x, y) = (a as i128, b as i128);
        TagAlg::fin(match self {
            TagAlg::Tropical => x + y,
            TagAlg::Viterbi => brk!("viterbi_rounds_up" => (x * y + TAG_UNIT as i128 - 1) / TAG_UNIT as i128; x * y / TAG_UNIT as i128),
            TagAlg::Trust => brk!("trust_max" => x.max(y); x.min(y)),
            TagAlg::Counting => x * y,
        })
    }
    /// ⊕, as the engine folds it: the order lattice's insert for an
    /// idempotent tag, the sum of its derivations for counting.
    pub fn plus(self) -> AggOp {
        self.order().unwrap_or(AggOp::Sum)
    }
}

/// Terms in the kernel's order, the order of their canonical text, with
/// every repeat dropped (hash-consing makes an equal term the same term).
pub fn sort_terms(h: &Heap, keys: &mut KeyCache, mut xs: Vec<Term>) -> Vec<Term> {
    cache_keys(h, keys, &xs);
    // Most sets arrive canonical already (a cell's value passed on): one
    // pass to see that, instead of a sort.
    if xs.windows(2).all(|w| cmp_js(&keys[&w[0]], &keys[&w[1]]) == std::cmp::Ordering::Less) {
        return xs;
    }
    xs.sort_by(|a, b| cmp_js(&keys[a], &keys[b]));
    xs.dedup();
    xs
}

/// `Less` means the new value is better, `Equal` a tie.
fn order(o: std::cmp::Ordering, x: Val) -> Step {
    match o {
        std::cmp::Ordering::Less => Step::Improved(x),
        std::cmp::Ordering::Equal => Step::Tied,
        std::cmp::Ordering::Greater => Step::Unchanged,
    }
}

/// THE QUORUM: of members given as (height, canonical text), the first `n`
/// in the canonical order — height, then text — as indices into `ms`, or none
/// while fewer than `n` exist. A function of the SET: the order the members
/// are handed over in decides nothing, and a text given twice is one member.
pub fn quorum(ms: &[(u32, String)], n: usize) -> Option<Vec<usize>> {
    let mut order: Vec<usize> = (0..ms.len()).collect();
    order.sort_by(|a, b| ms[*a].0.cmp(&ms[*b].0).then_with(|| crate::term::cmp_js(&ms[*a].1, &ms[*b].1)).then(a.cmp(b)));
    order.dedup_by(|b, a| ms[*a].1 == ms[*b].1);
    if order.len() < n {
        return None;
    }
    order.truncate(n);
    Some(order)
}

#[cfg(test)]
mod laws {
    use super::*;

    const OPS: [AggOp; 6] = [AggOp::Count, AggOp::Sum, AggOp::Min, AggOp::Max, AggOp::Or, AggOp::And];

    #[test]
    fn a_value_of_the_wrong_type_is_a_type_error() {
        let mut h = Heap::default();
        let v = Vocab::new(&mut h);
        let a = h.atom("banana");
        assert_eq!(AggOp::Sum.lift(&v, a), Err(v.agg_type_reason));
        assert_eq!(AggOp::Or.lift(&v, Term::int(1)), Err(v.agg_type_reason));
        assert_eq!(AggOp::Count.lift(&v, a), Ok(Val::Int(1)), "count reads no value");
        assert_eq!(AggOp::And.lift(&v, Term::atom(v.a_true)), Ok(Val::Bool(true)));
        for op in OPS {
            assert_eq!(AggOp::from_name(op.name()), Some(op));
        }
    }
}
