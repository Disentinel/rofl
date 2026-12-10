//! The fact store. A port of `src/store.ts` with a NUMERIC fact identity.
//!
//! WHAT THE KEY'S SPELLING DECIDES, and why it could not simply be dropped.
//! `canonicalState` emits facts in sorted KEY order and `witnessOf` picks the
//! LEAST FIRING SIGNATURE, where a signature spells every premise's key. Both
//! are functions of the rendering `rel[persp](arg,...)`. So the spelling is
//! kept as an ORDER — `cmp_fact` below — and never as a field:
//!
//!   * a group is one `(relation, perspective)` pair, and because neither a
//!     relation nor a perspective name may contain `[`, `]` or `(`, no group's
//!     prefix is a prefix of another's. Order between groups is therefore
//!     decided by the two names alone, compared with the delimiter that
//!     follows them (`[` after a relation, `]` after a perspective) — which is
//!     NOT plain name order: `a` vs `aB` sorts `aB` first, because `B` (0x42)
//!     is below `[` (0x5B).
//!   * inside a group the prefix is shared, so order is the argument rendering
//!     alone.
//!
//! WHAT IT COST: eight bytes a TUPLE. `sortkey` holds the first eight bytes of
//! the argument rendering, zero-padded and big-endian, so the common comparison
//! is one `u64` compare and only a tie renders anything. Zero means "the first
//! eight bytes are not ASCII" and forces the full comparison, which is what
//! keeps the fast path honest about JavaScript's UTF-16 string order.
//!
//! WHERE THE ARGUMENTS LIVE. A fact's arguments are ONE hash-consed handle into
//! `Tuples` and not a slice of a per-fact arena. Three consequences, and the
//! third is the one that paid:
//!
//!   * two facts with the same argument tuple — `edge(a,b)` in two
//!     perspectives, `p(x)` and `q(x)` — share the storage;
//!   * re-deriving a fact the alternating fixpoint has dropped allocates
//!     nothing, because the tuple it wants is already interned;
//!   * `sortkey` moves off the fact and onto the tuple, so `FactRec` is
//!     sixteen bytes rather than twenty-four, and a tuple identity makes
//!     `cmp_args` answer `Equal` without touching the sortkey at all.
//!
//! And it is what makes RESURRECTION cheap: `add` of a `(rel, persp, tuple)`
//! that is present but dead revives the record it already has instead of
//! appending another. That is the repair for the one case where this port was
//! WORSE than the JS reference — `semantics(well_founded)`, where a dropped
//! record must stay readable for its key to be spellable, so the record arena
//! could not be reclaimed and grew a copy of the world per alternation round.
//! Reviving is sound BECAUSE the key is a function of `(rel, persp, tuple)`:
//! a held `PremRef::Fact` spells exactly the string it spelled before, and the
//! fact identity becomes what the JS kernel's key already is — injective.
//!
//! A FORK IS A LAYER (`Store::freeze`, `Session::fork`). Every arena here is
//! append-only, so a world frozen at a mark is a base: its arenas and tables
//! go behind an `Rc`, a fork appends above the mark, and ids keep counting
//! from it, so an id below the mark is always the base's and a lookup that
//! misses the layer's table asks the base's. The base is never written; the
//! state a layer does change on a base record — its flags, its firing chain,
//! a group's run — is copied at the first write (a byte a record, a word a
//! record, a relation's runs), and named where it is. The base's arenas are
//! plain vectors, which is what lets one be a file mapped in later.

use crate::cell::{AggOp, Algebra};
use crate::term::{cmp_js, freeze_layer, Heap, Subst, Sym, Term, TermK};
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::ops::{Index, IndexMut, Range};
use crate::arena::{Arena, Pod};
use std::sync::Arc as Rc;

mod volume;

pub type FactId = u32;
pub type CellId = u32;

pub const F_BASE: u8 = 1;
pub const F_FROZEN: u8 = 2;
pub const F_TICK: u8 = 4;
pub const F_DEAD: u8 = 8;

/// Dominance over one recursion's derivation graph (`Store::dominators`).
pub struct Dominators {
    at: HashMap<FactId, usize>,
    tin: Vec<u32>,
    tout: Vec<u32>,
    reached: Vec<bool>,
}

impl Dominators {
    /// Is `q` one of the facts the graph is over?
    pub fn covers(&self, q: FactId) -> bool {
        self.at.contains_key(&q)
    }

    /// Does `q` have a derivation that does not use `f`? Both covered.
    pub fn founded_without(&self, f: FactId, q: FactId) -> bool {
        let (Some(&a), Some(&b)) = (self.at.get(&f), self.at.get(&q)) else { return false };
        self.reached[b] && a != b && !(self.reached[a] && self.tin[a] <= self.tin[b] && self.tout[b] <= self.tout[a])
    }
}

/// TWELVE BYTES, and no padding left in them: the relation, the perspective,
/// and one word holding the hash-consed argument tuple in the low 28 bits with
/// the four flag bits above it. `(rel, persp, tup)` is the key, injectively —
/// see the module note.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct FactRec {
    pub rel: Sym,
    pub persp: Sym,
    packed: u32,
}

const TUP_MASK: u32 = (1 << 28) - 1;

impl FactRec {
    #[inline]
    fn new(rel: Sym, persp: Sym, tup: TupId, flags: u8) -> FactRec {
        debug_assert!(tup <= TUP_MASK && flags & 0xf0 == 0);
        FactRec {
            rel,
            persp,
            packed: tup | ((flags as u32) << 28),
        }
    }
    /// A fact's record as another node says it: its arguments come beside it.
    pub fn said(rel: Sym, persp: Sym, flags: u8) -> FactRec {
        FactRec::new(rel, persp, 0, flags & 0xf)
    }
    #[inline]
    pub fn tup(&self) -> TupId {
        self.packed & TUP_MASK
    }
    #[inline]
    pub fn flags(&self) -> u8 {
        (self.packed >> 28) as u8
    }
    #[inline]
    fn set_flags(&mut self, f: u8) {
        debug_assert!(f & 0xf0 == 0);
        self.packed = (self.packed & TUP_MASK) | ((f as u32) << 28);
    }
    #[inline]
    pub fn base(&self) -> bool {
        self.flags() & F_BASE != 0
    }
    #[inline]
    pub fn frozen(&self) -> bool {
        self.flags() & F_FROZEN != 0
    }
    #[inline]
    pub fn tick_scope(&self) -> bool {
        self.flags() & F_TICK != 0
    }
    #[inline]
    pub fn dead(&self) -> bool {
        self.flags() & F_DEAD != 0
    }
}

/// What one tick's standing evaluation cost and was allowed (`EvalRecord`,
/// src/store.ts:29). `budget` and `steps` are what a replay needs in order to
/// REPRODUCE a past tick rather than approximate it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct EvalRecord {
    pub budget: i64,
    pub steps: i64,
    pub partial: bool,
}

/// What a witness's premise is, read out of the four bytes it is kept in (`PremRef::kind`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Prem {
    /// A fact that was matched: the identity, not the spelling.
    Fact(FactId),
    /// The canonical key of an ABSENT pattern, which is not a fact and can
    /// hold variables, so it is an interned string and nothing else.
    Neg(Sym),
    Bi(Sym),
    /// A sealed aggregate cell, the ONE premise an aggregate element records.
    /// Its members and what it sealed live in the cell record, so a witness
    /// keeps one premise per body element.
    Cell(CellId),
    /// A row of a closure answered from its tree (engine/vclosure.rs): no fact holds it, so the premise is the canonical key
    /// of the row, interned as a negation's is; `VRow(0)` is the unspelled form a match returns and a firing's record spells.
    VRow(Sym),
}

/// A premise as a witness and a partial solution keep it, in four bytes: a fact's id below 2^31, else the kind in the two
/// bits under the top one and a symbol or cell of 29 bits. An id past them refuses loudly rather than wrap.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct PremRef(u32);

const PREM_OTHER: u32 = 1 << 31;
const PREM_SHIFT: u32 = 29;
const PREM_LOW: u32 = (1 << PREM_SHIFT) - 1;
/// The name of a negated or builtin premise no key spells: the rule's element at its position, said again from the
/// facts the rule's positive premises matched (`Lazy`).
pub const LAZY: Sym = PREM_LOW;

#[allow(non_snake_case)]
impl PremRef {
    #[inline]
    pub fn Fact(f: FactId) -> PremRef {
        assert!(f < PREM_OTHER, "a fact id past 2^31 cannot be a witness's premise");
        PremRef(f)
    }
    #[inline]
    fn other(kind: u32, x: u32) -> PremRef {
        assert!(x <= PREM_LOW, "a symbol or cell past 2^29 cannot be a witness's premise");
        PremRef(PREM_OTHER | kind << PREM_SHIFT | x)
    }
    pub fn Neg(s: Sym) -> PremRef {
        PremRef::other(0, s)
    }
    pub fn Bi(s: Sym) -> PremRef {
        PremRef::other(1, s)
    }
    pub fn Cell(c: CellId) -> PremRef {
        PremRef::other(2, c)
    }
    pub fn VRow(s: Sym) -> PremRef {
        PremRef::other(3, s)
    }
    #[inline]
    pub fn kind(self) -> Prem {
        if self.0 & PREM_OTHER == 0 {
            return Prem::Fact(self.0);
        }
        let x = self.0 & PREM_LOW;
        match (self.0 >> PREM_SHIFT) & 3 {
            0 => Prem::Neg(x),
            1 => Prem::Bi(x),
            2 => Prem::Cell(x),
            _ => Prem::VRow(x),
        }
    }
}

impl From<Prem> for PremRef {
    fn from(p: Prem) -> PremRef {
        match p {
            Prem::Fact(f) => PremRef::Fact(f),
            Prem::Neg(s) => PremRef::Neg(s),
            Prem::Bi(s) => PremRef::Bi(s),
            Prem::Cell(c) => PremRef::Cell(c),
            Prem::VRow(s) => PremRef::VRow(s),
        }
    }
}

impl std::fmt::Debug for PremRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.kind().fmt(f)
    }
}

// ------------------------------------------------------------------ cells
//
// A CELL IS AN AGGREGATE'S VALUE AT ONE KEY, sealed when every relation it
// reads is closed (docs/aggregates.md, "The witness of a cell"). Its identity
// is `(owner, key)` and never its value; a record is an immutable sealed
// version, so `PremRef::Cell(id)` names the value a conclusion used.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CellOwner {
    /// The aggregate element at premise `at` (1-based) of `rule`.
    Body { rule: Sym, at: u32 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellValue {
    Value(Term),
    /// Sealed with no value: an empty group of an operation with no identity.
    Empty,
    /// Sealed with no value because the fold refused: `agg_overflow`,
    /// `agg_type_error`.
    Hole(Sym),
}

#[derive(Clone)]
pub struct CellRec {
    pub owner: CellOwner,
    pub op: AggOp,
    /// The values of the aggregate's shared variables, in their order.
    pub key: Box<[Term]>,
    pub value: CellValue,
    pub height: u32,
    pub tick: u32,
    /// The aggregate as written, with the correlation substituted: what `why`
    /// names the cell by.
    pub desc: Sym,
    /// The algebra flags a delta engine picks its strategy from, recorded
    /// with the cell (`AggOp::algebra`).
    pub alg: Algebra,
    /// Withdrawn by an incremental retraction: no reader sees it, and its id
    /// stays valid for the firings that still cite it until they go.
    dead: bool,
    members: (u32, u32),
    seals: (u32, u32),
}

/// One member: for count and sum a distinct projection tuple, for the
/// idempotent orders a distinct derivation. `prems` are its canonical
/// derivation's premises, one per inner body element; `others` are the
/// premises of every other derivation of the same tuple, in signature order
/// (`Store::member_derivs`).
#[derive(Clone)]
pub struct Member {
    pub proj: Box<[Term]>,
    pub value: Term,
    pub height: u32,
    prems: (u32, u32),
    others: (u32, u32),
}

/// A relation the cell read, and the round it was closed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seal {
    pub rel: Sym,
    pub round: u32,
}

/// A cell as the evaluator hands it over.
pub struct NewCell {
    pub owner: CellOwner,
    pub op: AggOp,
    pub key: Box<[Term]>,
    pub value: CellValue,
    pub height: u32,
    pub tick: u32,
    pub desc: Sym,
    pub members: Vec<NewMember>,
    pub seals: Vec<Seal>,
}

pub struct NewMember {
    pub proj: Box<[Term]>,
    pub value: Term,
    pub height: u32,
    pub prems: Vec<PremRef>,
    pub others: Vec<Vec<PremRef>>,
}

#[derive(Default, Clone)]
pub struct Cells {
    recs: Vec<CellRec>,
    members: Vec<Member>,
    prems: Vec<PremRef>,
    /// the ranges of `prems` that are a member's other derivations
    alts: Vec<(u32, u32)>,
    seals: Vec<Seal>,
    /// `(owner, key, tick)`: a cell is sealed once per evaluation of a tick.
    by_key: HashMap<(CellOwner, Box<[Term]>, u32), CellId>,
    /// where the arenas a volume holds them as were read from (`volume::Cells::write`)
    was: [Option<crate::arena::Span>; 7],
}

impl Cells {
    fn push_prems(&mut self, prems: &[PremRef]) -> (u32, u32) {
        let at = self.prems.len() as u32;
        self.prems.extend_from_slice(prems);
        (at, prems.len() as u32)
    }

    fn member_of(&mut self, m: NewMember) -> Member {
        let prems = self.push_prems(&m.prems);
        let first = self.alts.len() as u32;
        for o in &m.others {
            let r = self.push_prems(o);
            self.alts.push(r);
        }
        Member { proj: m.proj, value: m.value, height: m.height, prems, others: (first, m.others.len() as u32) }
    }
}

/// A tree row as a firing cites it: by its key in the store that wrote the firing, for a unit's keys are not its
/// readers' (`engine/levels.rs`).
type VKey = (usize, Sym);

fn vkey(src: &Store, k: Sym) -> VKey {
    (src as *const Store as usize, k)
}

/// Derivation heights by fact id, 4 bytes a fact: a walk of the firings below an aggregate's members reaches most
/// of a world, where a map paid about 30 bytes an entry.
#[derive(Clone, Default, Debug)]
pub struct Heights {
    v: Vec<u32>,
    n: usize,
}

impl Heights {
    const NONE: u32 = u32::MAX;
    #[inline]
    pub fn get(&self, f: &FactId) -> Option<&u32> {
        self.v.get(*f as usize).filter(|h| **h != Self::NONE)
    }
    #[inline]
    pub fn contains_key(&self, f: &FactId) -> bool {
        self.get(f).is_some()
    }
    pub fn insert(&mut self, f: FactId, h: u32) -> Option<u32> {
        let i = f as usize;
        if i >= self.v.len() {
            self.v.resize((i + 1).next_power_of_two(), Self::NONE);
        }
        let was = std::mem::replace(&mut self.v[i], h);
        if was == Self::NONE {
            self.n += 1;
            None
        } else {
            Some(was)
        }
    }
    pub fn remove(&mut self, f: &FactId) -> Option<u32> {
        let was = self.get(f).copied();
        if was.is_some() {
            self.v[*f as usize] = Self::NONE;
            self.n -= 1;
        }
        was
    }
    pub fn clear(&mut self) {
        self.v.clear();
        self.n = 0;
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    pub fn bytes(&self) -> usize {
        self.v.capacity() * 4
    }
    /// By fact id, `u32::MAX` where none is known: as a volume writes them.
    pub fn raw(&self) -> &[u32] {
        &self.v
    }
    pub fn from_raw(v: Vec<u32>) -> Heights {
        let n = v.iter().filter(|h| **h != Self::NONE).count();
        Heights { v, n }
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&FactId, &mut u32) -> bool) {
        for (i, h) in self.v.iter_mut().enumerate() {
            if *h != Self::NONE && !keep(&(i as FactId), h) {
                *h = Self::NONE;
                self.n -= 1;
            }
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = (FactId, u32)> + '_ {
        self.v.iter().enumerate().filter(|(_, h)| **h != Self::NONE).map(|(i, h)| (i as FactId, *h))
    }
}

impl std::ops::Index<&FactId> for Heights {
    type Output = u32;
    fn index(&self, f: &FactId) -> &u32 {
        self.get(f).expect("a height asked of a fact with none")
    }
}

#[derive(Clone)]
pub struct Witness {
    pub rule: Sym,
    pub tick: u32,
    pub prems: Vec<PremRef>,
}

#[derive(Default, Clone)]
struct KeyRun {
    canon: Arena<FactId>,
    arrived: Arena<FactId>,
    /// Facts holding a non-ground argument: they belong to no bucket and to
    /// every answer (`KeyRun.loose`, src/store.ts:68).
    loose: Vec<FactId>,
    by_pat: Option<Rc<ArgIndex>>,
    staged: Vec<FactId>,
    /// The run is in the engine's own order (tuple ids), which an evaluation in key order sorts first.
    by_tup: bool,
}

/// Argument indexes, keyed by BINDING PATTERN — the bitmask of argument
/// positions a premise had already bound when it asked — then by the tuple of
/// canonical VALUES at those positions (`KeyRun.byPat`, src/store.ts:75).
type ArgIndex = FxMap<u32, PatIndex>;

/// One pattern's index with no allocation per value: a fact's values at the
/// pattern's positions are read from the fact, so a slot holds only the last
/// entry of its value's chain and an entry the fact and the one before it. A
/// map of boxed values to vectors cost about 110 bytes a value, and most
/// patterns bind a node, whose value has one fact.
#[derive(Clone, Default)]
struct PatIndex {
    pos: Box<[usize]>,
    slots: Arena<u32>,
    ids: Arena<FactId>,
    prev: Arena<u32>,
    values: usize,
    /// An index mapped from a volume, under this one: a write starts a top over it rather than copying it.
    under: Option<Rc<PatIndex>>,
}

impl PatIndex {
    fn new(pos: &[usize]) -> PatIndex {
        PatIndex { pos: pos.into(), slots: vec![EMPTY; 8].into(), ..Default::default() }
    }

    fn hash(vals: impl Iterator<Item = Term>) -> usize {
        let mut f = Fx::default();
        for v in vals {
            f.write_u64(v.bits());
        }
        f.finish() as usize
    }

    /// The slot of the chain holding `vals`, or the empty slot where it would go.
    fn slot(&self, facts: &Facts, vals: &[Term]) -> usize {
        let mask = self.slots.len() - 1;
        let mut i = Self::hash(vals.iter().copied()) & mask;
        loop {
            let e = self.slots[i];
            if e == EMPTY {
                return i;
            }
            let args = facts.args(self.ids[e as usize]);
            if self.pos.iter().zip(vals).all(|(&p, v)| args[p] == *v) {
                return i;
            }
            i = (i + 1) & mask;
        }
    }

    /// `k` is in the chain of `vals`: a fact taken out stays in the index until it is put again.
    fn holds(&self, facts: &Facts, vals: &[Term], k: FactId) -> bool {
        let mut e = self.slots[self.slot(facts, vals)];
        while e != EMPTY {
            if self.ids[e as usize] == k {
                return true;
            }
            e = self.prev[e as usize];
        }
        self.under.as_ref().is_some_and(|u| u.holds(facts, vals, k))
    }

    /// Distinct keys, those of a mapped index under this one counted again where a write met them.
    fn keys(&self) -> usize {
        self.values + self.under.as_ref().map_or(0, |u| u.keys())
    }

    fn entries(&self) -> usize {
        self.ids.len() + self.under.as_ref().map_or(0, |u| u.entries())
    }

    fn put(&mut self, facts: &Facts, sig: &[Term], k: FactId) {
        if self.slots.is_mapped() {
            let base = std::mem::replace(self, PatIndex::new(&self.pos));
            self.under = Some(Rc::new(base));
        }
        if (self.values + 1) * 4 > self.slots.len() * 3 {
            self.grow(facts);
        }
        let i = self.slot(facts, sig);
        if self.slots[i] == EMPTY {
            self.values += 1;
        }
        let e = self.slots[i];
        self.prev.to_mut().push(e);
        self.ids.to_mut().push(k);
        self.slots.to_mut()[i] = self.ids.len() as u32 - 1;
    }

    /// The index over `rows`, as `put` would build it one row at a time: each slot's hash kept beside it while it is
    /// built, so neither a probe nor a growth reads a fact for a value it does not hold.
    fn build(h: &Heap, facts: &Facts, pos: &[usize], rows: &[FactId]) -> PatIndex {
        let mut ix = PatIndex::new(pos);
        let mut slots: Vec<u32> = vec![EMPTY; 8];
        let mut tags: Vec<u64> = vec![0; 8];
        let (mut ids, mut prev): (Vec<FactId>, Vec<u32>) = (Vec::new(), Vec::new());
        let mut sig = Vec::new();
        for &k in rows {
            if !facts.alive(k) || !pat_sig(h, pos, facts.args(k), &mut sig) {
                continue;
            }
            if (ix.values + 1) * 4 > slots.len() * 3 {
                let n = slots.len() * 2;
                let (mut s2, mut t2) = (vec![EMPTY; n], vec![0u64; n]);
                for (&e, &t) in slots.iter().zip(&tags).filter(|(&e, _)| e != EMPTY) {
                    let mut i = t as usize & (n - 1);
                    while s2[i] != EMPTY {
                        i = (i + 1) & (n - 1);
                    }
                    s2[i] = e;
                    t2[i] = t;
                }
                (slots, tags) = (s2, t2);
            }
            let hash = Self::hash(sig.iter().copied()) as u64;
            let mask = slots.len() - 1;
            let mut i = hash as usize & mask;
            loop {
                let e = slots[i];
                if e == EMPTY {
                    ix.values += 1;
                    break;
                }
                if tags[i] == hash {
                    let args = facts.args(ids[e as usize]);
                    if pos.iter().zip(&sig).all(|(&p, v)| args[p] == *v) {
                        break;
                    }
                }
                i = (i + 1) & mask;
            }
            prev.push(slots[i]);
            ids.push(k);
            slots[i] = ids.len() as u32 - 1;
            tags[i] = hash;
        }
        (ix.slots, ix.ids, ix.prev) = (slots.into(), ids.into(), prev.into());
        ix
    }

    fn grow(&mut self, facts: &Facts) {
        let n = self.slots.len() * 2;
        let mut slots = vec![EMPTY; n];
        let mask = n - 1;
        for &e in self.slots.iter().filter(|&&e| e != EMPTY) {
            let args = facts.args(self.ids[e as usize]);
            let mut i = Self::hash(self.pos.iter().map(|&p| args[p])) & mask;
            while slots[i] != EMPTY {
                i = (i + 1) & mask;
            }
            slots[i] = e;
        }
        self.slots = slots.into();
    }

    /// The facts holding `vals`, in the order they were put; false, the walk stopped, once there are more than `limit`.
    fn get(&self, facts: &Facts, vals: &[Term], out: &mut Vec<FactId>, limit: usize) -> bool {
        let at = out.len();
        if let Some(u) = &self.under {
            if !u.get(facts, vals, out, limit) {
                return false;
            }
        }
        let top = out.len();
        let mut e = self.slots[self.slot(facts, vals)];
        while e != EMPTY {
            let k = self.ids[e as usize];
            if facts.alive(k) {
                if out.len() - at == limit {
                    return false;
                }
                out.push(k);
            }
            e = self.prev[e as usize];
        }
        out[top..].reverse();
        true
    }

    /// The index at the bottom of this one: the one a volume mapped, if any.
    fn bottom(&self) -> &PatIndex {
        self.under.as_deref().map_or(self, |u| u.bottom())
    }

    /// The entries above the bottom as one top, in the order they were put: what an overlay holds over the bottom,
    /// made from the top a volume held over it, when one did.
    fn above_bottom(&self, facts: &Facts) -> PatIndex {
        fn was(ix: &PatIndex) -> Option<&PatIndex> {
            let u = ix.under.as_deref()?;
            if u.under.is_none() { Some(ix) } else { was(u) }
        }
        fn ids_above(ix: &PatIndex, out: &mut Vec<FactId>) {
            if let Some(u) = &ix.under {
                ids_above(u, out);
                out.extend(ix.ids.iter());
            }
        }
        let mut ids = Vec::new();
        ids_above(self, &mut ids);
        let (mut top, mut sig) = (PatIndex::new(&self.pos), Vec::new());
        for k in ids {
            sig.clear();
            sig.extend(self.pos.iter().map(|&p| facts.args(k)[p]));
            top.put(facts, &sig, k);
        }
        if let Some(w) = was(self) {
            top.slots = Arena::derived(top.slots.take(), w.slots.origin());
            top.ids = Arena::derived(top.ids.take(), w.ids.origin());
            top.prev = Arena::derived(top.prev.take(), w.prev.origin());
        }
        top
    }

    /// One index of the base's entries and the top's, in the order they were put: what a volume holds.
    fn flat(&self, facts: &Facts) -> PatIndex {
        let Some(u) = &self.under else {
            return self.clone();
        };
        let mut ix = u.flat(facts);
        ix.slots.to_mut();
        ix.ids.to_mut();
        ix.prev.to_mut();
        let mut sig = Vec::new();
        for &k in self.ids.iter() {
            sig.clear();
            sig.extend(self.pos.iter().map(|&p| facts.args(k)[p]));
            ix.put(facts, &sig, k);
        }
        ix
    }

    fn bytes(&self) -> usize {
        self.slots.capacity() * 4 + self.ids.capacity() * 4 + self.prev.capacity() * 4 + self.under.as_ref().map_or(0, |u| u.bytes())
    }
}

const MIN_INDEXED: usize = 16;
/// What the indexes of a kept volume take for one fact: its place in its relation's runs and in a pattern's table.
const IDX_PER_FACT: usize = 40;
const MAX_PATTERNS: usize = 8;

pub type TupId = u32;

const TUP_EMPTY: u32 = u32::MAX;

/// Asks the cache for the line at `p` ahead of a read of it.
#[inline(always)]
fn prefetch<T>(p: *const T) {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_mm_prefetch(p as *const i8, core::arch::x86_64::_MM_HINT_T0)
    };
    #[cfg(target_arch = "aarch64")]
    unsafe {
        core::arch::asm!("prfm pldl1keep, [{0}]", in(reg) p, options(nostack, readonly, preserves_flags))
    };
}

fn tup_hash(args: &[Term]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for a in args {
        h ^= a.bits();
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h ^ (args.len() as u64)
}

/// Hash-consed argument tuples: one flat arena of terms plus TWELVE BYTES per
/// DISTINCT tuple, and an open-addressed table holding nothing but the tuple's
/// own index — the same shape, and for the same reason, as the functor
/// hash-consing in `term.rs`. A table keyed by the tuple would hold a second
/// copy of every tuple, which is the cost this exists to avoid.
///
/// Twelve and not sixteen, because the pool is append-only and so the span is
/// one number: `ends[t - 1]` is where tuple `t` starts. A `(start, len)` pair
/// beside a `u64` sortkey pads to sixteen, and the padding is pure loss on a
/// case where nothing shares.
#[derive(Default, Clone)]
struct TupSeg {
    /// Where each tuple's arguments END in `args`.
    ends: Arena<u32>,
    /// The eight-byte order prefix — see the module note. It belongs to the
    /// TUPLE and not to the fact, because that is what it is a function of.
    sks: Arena<u64>,
    args: Arena<Term>,
    cons: Arena<u32>,
    /// Beside each slot of `cons`, seven bits of its tuple's hash and a high bit, or 0 where it is empty: a probe
    /// passes a slot of another tuple without reading its arguments. Built with `cons` here, not kept in a volume (a
    /// table mapped from one is probed by the arguments until it grows).
    tags: Vec<u8>,
}

/// Seven bits of a hash and a high bit: what a table keeps beside a slot, 0 where it is empty.
fn tag(hash: u64) -> u8 {
    (hash >> 57) as u8 | 0x80
}

/// Entries new to an open table (each its value and hash) placed where a probe from the hash finds them: the table
/// cut in stretches, each filled on a thread in the order of the entries' first slots, and what would run past its
/// stretch placed after, in order; so the table is the same on any number of threads.
fn place_all(threads: usize, keys: &mut [u32], tags: &mut [u8], empty: u32, new: &[(u32, u64)]) {
    const CUTS: usize = 64;
    let mask = keys.len() - 1;
    let tagged = tags.len() == keys.len();
    if threads < 2 || new.len() < 1 << 12 || keys.len() < CUTS * 64 {
        for &(v, h) in new {
            let mut i = h as usize & mask;
            while keys[i] != empty {
                i = (i + 1) & mask;
            }
            keys[i] = v;
            if tagged {
                tags[i] = tag(h);
            }
        }
        return;
    }
    let len = keys.len() / CUTS;
    // (each thread cuts its share of the entries; each stretch gathers its own from every share)
    let step = new.len().div_ceil(threads);
    let by: Vec<Vec<Vec<(usize, u32, u8)>>> = crate::engine::par::spread(threads, threads, true, |j| {
        let mut by = vec![Vec::new(); CUTS];
        for &(v, h) in &new[(j * step).min(new.len())..((j + 1) * step).min(new.len())] {
            let i = h as usize & mask;
            by[i / len].push((i, v, tag(h)));
        }
        by
    });
    let tags_cut: Vec<&mut [u8]> = if tagged { tags.chunks_mut(len).collect() } else { (0..CUTS).map(|_| &mut [][..]).collect() };
    let jobs: Vec<_> = keys.chunks_mut(len).zip(tags_cut).map(std::sync::Mutex::new).collect();
    let spill: Vec<Vec<(usize, u32, u8)>> = crate::engine::par::spread(threads, CUTS, true, |c| {
        let mut j = jobs[c].lock().unwrap();
        let (keys, tags) = &mut *j;
        let mut es: Vec<(usize, u32, u8)> = by.iter().flat_map(|b| b[c].iter().copied()).collect();
        es.sort_unstable();
        let mut spill = Vec::new();
        for &(i, v, t) in es.iter() {
            let mut i = i - c * len;
            while i < len && keys[i] != empty {
                i += 1;
            }
            if i == len {
                spill.push((c * len + len - 1, v, t));
                continue;
            }
            keys[i] = v;
            if tagged {
                tags[i] = t;
            }
        }
        spill
    });
    drop(jobs);
    for (i, v, t) in spill.into_iter().flatten() {
        let mut i = (i + 1) & mask;
        while keys[i] != empty {
            i = (i + 1) & mask;
        }
        keys[i] = v;
        if tagged {
            tags[i] = t;
        }
    }
}

/// The threads a table is built on.
fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// The `n` entries `f` gives (each its value and hash) placed in an empty table, hashed on threads a million at a
/// time.
fn rehash(n: usize, keys: &mut [u32], tags: &mut [u8], empty: u32, f: impl Fn(usize) -> (u32, u64) + Sync) {
    const PIECE: usize = 1 << 14;
    for lo in (0..n).step_by(1 << 20) {
        let hi = (lo + (1 << 20)).min(n);
        let some: Vec<(u32, u64)> = crate::engine::par::spread(cores(), (hi - lo).div_ceil(PIECE), hi - lo > PIECE, |c| (lo + c * PIECE..(lo + (c + 1) * PIECE).min(hi)).map(&f).collect::<Vec<_>>()).concat();
        place_all(cores(), keys, tags, empty, &some);
    }
}

/// Of `n` instances, where `key` gives a hash, each one's first instance of the same key (`same`), the instances cut
/// by the hash over threads; an instance without a hash is its own.
fn firsts(threads: usize, n: usize, key: impl Fn(usize) -> Option<u64> + Sync, same: impl Fn(usize, usize) -> bool + Sync) -> Vec<u32> {
    const PIECE: usize = 1 << 12;
    let cuts = if threads > 1 { 64 } else { 1 };
    // (each piece of the keys cut on a thread; a cut then reads its part of every piece, in order)
    let by: Vec<Vec<Vec<(u32, u64)>>> = crate::engine::par::spread(threads, n.div_ceil(PIECE), threads > 1, |p| {
        let mut by = vec![Vec::new(); cuts];
        for k in p * PIECE..((p + 1) * PIECE).min(n) {
            if let Some(h) = key(k) {
                by[(h >> 32) as usize % cuts].push((k as u32, h));
            }
        }
        by
    });
    let dup: Vec<Vec<(u32, u32)>> = crate::engine::par::spread(threads, cuts, threads > 1, |c| {
        let mut t: hashbrown::HashTable<(u32, u64)> = hashbrown::HashTable::with_capacity(by.iter().map(|b| b[c].len()).sum());
        let mut dup = Vec::new();
        for &(k, h) in by.iter().flat_map(|b| &b[c]) {
            match t.entry(h, |&(j, g)| g == h && same(j as usize, k as usize), |e| e.1) {
                hashbrown::hash_table::Entry::Occupied(o) => dup.push((k, o.get().0)),
                hashbrown::hash_table::Entry::Vacant(v) => {
                    v.insert((k, h));
                }
            }
        }
        dup
    });
    let mut first: Vec<u32> = (0..n as u32).collect();
    for (k, j) in dup.into_iter().flatten() {
        first[k as usize] = j;
    }
    first
}

impl TupSeg {
    #[inline(always)]
    fn span(&self, t: TupId) -> (usize, usize) {
        let end = self.ends[t as usize] as usize;
        let start = if t == 0 {
            0
        } else {
            self.ends[t as usize - 1] as usize
        };
        (start, end)
    }
    #[inline(always)]
    fn args(&self, t: TupId) -> &[Term] {
        let (a, b) = self.span(t);
        &self.args[a..b]
    }
    #[inline]
    fn len(&self) -> usize {
        self.ends.len()
    }
    #[inline]
    fn ahead(&self, hash: u64) {
        if !self.cons.is_empty() {
            let i = (hash as usize) & (self.cons.len() - 1);
            prefetch(&self.cons[i]);
            if let Some(g) = self.tags.get(i) {
                prefetch(g);
            }
        }
    }
    fn find(&self, args: &[Term], hash: u64) -> Option<TupId> {
        if self.cons.is_empty() {
            return None;
        }
        let s = self.cons[self.slot(args, hash)];
        (s != TUP_EMPTY).then_some(s)
    }
    #[inline]
    fn slot(&self, args: &[Term], hash: u64) -> usize {
        let mask = self.cons.len() - 1;
        let mut i = (hash as usize) & mask;
        if self.tags.len() == self.cons.len() {
            let t = tag(hash);
            loop {
                let g = self.tags[i];
                if g == 0 {
                    return i;
                }
                if g == t && self.args(self.cons[i]) == args {
                    return i;
                }
                i = (i + 1) & mask;
            }
        }
        loop {
            let s = self.cons[i];
            if s == TUP_EMPTY || self.args(s) == args {
                return i;
            }
            i = (i + 1) & mask;
        }
    }
    /// Doubling at three-quarters full, which is two `u32` slots per tuple on
    /// average. The quadrupling `Heap::cons_grow` uses would be four more bytes
    /// a tuple for nothing this table's probe lengths need.
    fn grow(&mut self) {
        let want = ((self.ends.len() + 1) * 2).next_power_of_two().max(64);
        let (mut cons, mut tags) = (vec![TUP_EMPTY; want], vec![0u8; want]);
        let read = crate::engine::par::Read(&*self);
        rehash(self.ends.len(), &mut cons, &mut tags, TUP_EMPTY, |k| (k as u32, tup_hash(read.get().args(k as TupId))));
        self.cons = cons.into();
        self.tags = tags;
    }
    /// Room for `n` more tuples of about `n_args` arguments, so a bulk load grows nothing.
    fn reserve(&mut self, n: usize, n_args: usize) {
        crate::arena::appended(|| {
            self.ends.to_mut().reserve(n);
            self.args.to_mut().reserve(n_args);
        });
        let want = ((self.ends.len() + n + 1) * 2).next_power_of_two().max(self.cons.len());
        if want > self.cons.len() {
            self.cons = vec![TUP_EMPTY; want].into();
            self.tags = vec![0; want];
            for k in 0..self.ends.len() {
                let h = tup_hash(self.args(k as TupId));
                let i = self.slot(self.args(k as TupId), h);
                self.cons.to_mut()[i] = k as u32;
                self.tags[i] = tag(h);
            }
        }
    }
    fn intern(&mut self, args: &[Term], hash: u64, sk: impl FnOnce() -> u64) -> TupId {
        if (self.ends.len() + 1) * 4 >= self.cons.len() * 3 {
            self.grow();
        }
        let slot = self.slot(args, hash);
        if self.cons[slot] != TUP_EMPTY {
            return self.cons[slot];
        }
        let i = self.push(args, sk());
        self.cons.to_mut()[slot] = i;
        if let Some(t) = self.tags.get_mut(slot) {
            *t = tag(hash);
        }
        i
    }
    /// A tuple appended, with its sort key where it has one (not 0): a store whose order nothing observes keeps none.
    fn push(&mut self, args: &[Term], sk: u64) -> TupId {
        let i = self.ends.len() as TupId;
        crate::arena::appended(|| {
            self.args.to_mut().extend_from_slice(args);
            self.ends.to_mut().push(self.args.len() as u32);
            if sk != 0 {
                let sks = self.sks.to_mut();
                sks.resize(i as usize, 0);
                sks.push(sk);
            }
        });
        i
    }
    fn sk(&self, t: TupId) -> u64 {
        self.sks.get(t as usize).copied().unwrap_or(0)
    }
    /// The tuples `new` pushed (each its id and hash) placed in the table, or the table grown over them.
    fn place(&mut self, threads: usize, new: &[(TupId, u64)]) {
        if self.ends.len() * 4 >= self.cons.len() * 3 {
            self.grow();
        } else if !new.is_empty() {
            place_all(threads, self.cons.to_mut(), &mut self.tags, TUP_EMPTY, new);
        }
    }
    /// FOUR NUMBERS AND NOT TWO, because the two hid a claim. Rolled up as one
    /// `tups` figure, this table reads as 16 bytes of metadata per tuple and
    /// invites the reader to attribute all of it to whatever they are arguing
    /// about; the sort key is HALF of it and the hash-cons table a quarter.
    /// Said the wrong way round once already, in a proposal that put `sks` at
    /// the whole 134 MB when it is 67.
    fn bytes(&self) -> (usize, usize, usize, usize) {
        (
            self.ends.capacity() * 4,
            self.sks.capacity() * 8,
            self.cons.capacity() * 4 + self.tags.capacity(),
            self.args.capacity() * 8,
        )
    }
}

/// The tuple pool of a layered store: tuples below `t0` are `base`'s, frozen
/// by `Store::freeze` and shared by every fork, and a fork interns above them.
/// A tuple is in exactly one of the two, so a tuple id means one tuple in the
/// base and in every layer over it.
#[derive(Default, Clone)]
pub struct Tuples {
    t0: TupId,
    base: Rc<TupSeg>,
    top: TupSeg,
}

impl Tuples {
    #[inline(always)]
    fn seg(&self, t: TupId) -> (&TupSeg, TupId) {
        let j = t.wrapping_sub(self.t0);
        if (j as usize) < self.top.len() {
            (&self.top, j)
        } else {
            (&self.base, t)
        }
    }
    #[inline(always)]
    pub fn args(&self, t: TupId) -> &[Term] {
        let (s, i) = self.seg(t);
        s.args(i)
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.t0 as usize + self.top.len()
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    #[inline]
    fn ahead(&self, hash: u64) {
        if self.t0 > 0 {
            self.base.ahead(hash);
        }
        self.top.ahead(hash);
    }
    fn find(&self, args: &[Term], hash: u64) -> Option<TupId> {
        if self.t0 > 0 {
            if let Some(t) = self.base.find(args, hash) {
                return Some(t);
            }
        }
        self.top.find(args, hash).map(|t| self.t0 + t)
    }
    /// A new tuple appended, its place in the table left to `TupSeg::place`.
    fn push(&mut self, args: &[Term], sk: u64) -> TupId {
        self.t0 + self.top.push(args, sk)
    }
    /// The tuple's identity, created if this is the first fact to carry it.
    fn intern(&mut self, h: &Heap, args: &[Term], ordered: bool) -> TupId {
        let hash = tup_hash(args);
        if self.t0 > 0 {
            if let Some(t) = self.base.find(args, hash) {
                return t;
            }
        }
        self.t0 + self.top.intern(args, hash, || if ordered { args_sortkey(h, args) } else { 0 })
    }
    fn reserve(&mut self, n: usize, n_args: usize) {
        self.top.reserve(n, n_args);
    }
    fn freeze(&mut self) {
        freeze_layer(&mut self.base, &mut self.top, TupSeg::len, |top, b| {
            for t in 0..top.len() as TupId {
                let a = top.args(t);
                b.intern(a, tup_hash(a), || top.sk(t));
            }
        });
        self.t0 = self.base.len() as TupId;
    }
    fn bytes(&self) -> (usize, usize, usize, usize) {
        let (b, t) = (self.base.bytes(), self.top.bytes());
        (b.0 + t.0, b.1 + t.1, b.2 + t.2, b.3 + t.3)
    }
}

/// ONE COLUMN OF A LAYERED STORE. Ids below `mark` read `base`, which every
/// fork of one world shares; ids from `mark` up are this layer's `own`, and
/// `freeze` moves them under the mark. A value written below the mark goes in
/// `low` over the base when the base is shared or mapped, so a layer that
/// changes the provenance of a record it shares (its firing chain head, a base
/// firing's link) copies that value and not the column; a span written there
/// copies the column once.
#[derive(Clone)]
struct Col<T: Pod> {
    mark: usize,
    base: Rc<Arena<T>>,
    own: Vec<T>,
    low: FxMap<usize, T>,
}

impl<T: Pod> Default for Col<T> {
    fn default() -> Self {
        Col { mark: 0, base: Rc::default(), own: Vec::new(), low: FxMap::default() }
    }
}

impl<T: Pod> From<Vec<T>> for Col<T> {
    fn from(own: Vec<T>) -> Self {
        Col { own, ..Col::default() }
    }
}

impl<T: Pod> Col<T> {
    #[inline]
    fn len(&self) -> usize {
        self.mark + self.own.len()
    }
    #[inline]
    fn push(&mut self, x: T) {
        self.own.push(x);
    }
    fn extend_from_slice(&mut self, xs: &[T]) {
        self.own.extend_from_slice(xs);
    }
    #[inline]
    fn below(&self, i: usize) -> &T {
        if self.low.is_empty() {
            &self.base[i]
        } else {
            self.low.get(&i).unwrap_or_else(|| &self.base[i])
        }
    }
    fn get(&self, i: usize) -> Option<&T> {
        if i < self.mark {
            Some(self.below(i))
        } else {
            self.own.get(i - self.mark)
        }
    }
    fn capacity(&self) -> usize {
        self.base.capacity() + self.own.capacity() + self.low.capacity() * (std::mem::size_of::<T>() + 16)
    }
    /// The base, the values written below the mark put in it: copied once.
    fn base_mut(&mut self) -> &mut Vec<T> {
        let b = Rc::make_mut(&mut self.base).to_mut();
        for (i, x) in self.low.drain() {
            b[i] = x;
        }
        b
    }
    /// The values written below the mark, in order.
    fn lows(&self) -> Vec<(usize, T)> {
        let mut v: Vec<(usize, T)> = self.low.iter().map(|(i, x)| (*i, *x)).collect();
        v.sort_unstable_by_key(|p| p.0);
        v
    }
    fn freeze(&mut self) {
        if self.own.is_empty() {
            return;
        }
        if self.mark == 0 {
            self.base = Rc::new(std::mem::take(&mut self.own).into());
        } else {
            let mut own = std::mem::take(&mut self.own);
            self.base_mut().append(&mut own);
        }
        self.mark = self.base.len();
    }
}

impl<T: Pod> Index<usize> for Col<T> {
    type Output = T;
    /// The layer's own first, whose bounds check is then the only test an
    /// unlayered store pays: below the mark the subtraction wraps and misses.
    #[inline(always)]
    fn index(&self, i: usize) -> &T {
        match self.own.get(i.wrapping_sub(self.mark)) {
            Some(x) => x,
            None => self.below(i),
        }
    }
}

impl<T: Pod> IndexMut<usize> for Col<T> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut T {
        if i >= self.mark {
            return &mut self.own[i - self.mark];
        }
        if !self.low.contains_key(&i) && Rc::get_mut(&mut self.base).is_some_and(|b| !b.is_mapped()) {
            return &mut Rc::get_mut(&mut self.base).unwrap().to_mut()[i];
        }
        let x = self.base[i];
        self.low.entry(i).or_insert(x)
    }
}

/// A span never straddles the mark: it was appended in one piece, and none of
/// it is written value by value below the mark.
impl<T: Pod> Index<Range<usize>> for Col<T> {
    type Output = [T];
    #[inline]
    fn index(&self, r: Range<usize>) -> &[T] {
        if r.start < self.mark {
            assert!(self.low.is_empty() || !r.clone().any(|i| self.low.contains_key(&i)), "a span below the mark read after a value of it was written");
            &self.base[r]
        } else {
            &self.own[r.start - self.mark..r.end - self.mark]
        }
    }
}

impl<T: Pod> IndexMut<Range<usize>> for Col<T> {
    fn index_mut(&mut self, r: Range<usize>) -> &mut [T] {
        if r.start < self.mark {
            &mut self.base_mut()[r]
        } else {
            &mut self.own[r.start - self.mark..r.end - self.mark]
        }
    }
}

/// The record vector and the tuple pool a fact lives in, kept apart from the
/// indexes so that sorting a key run can borrow the records immutably while the
/// run is taken mutably. No unsafe, and the split is the reason there is none.
///
/// The flag bits of a record below the mark are `bflags`', not the record's:
/// they are the one part of a record a layer changes, so the records stay
/// shared and the flags are copied, a byte a record, on the first change.
#[derive(Default, Clone)]
pub struct Facts {
    recs: Col<FactRec>,
    bflags: Rc<Arena<u8>>,
    tups: Tuples,
    /// A fact is found by its tuple: the last fact put of each tuple, and before each fact the one put of its tuple
    /// before it (EMPTY ends the chain). A tuple is carried by a fact and a half on average.
    by_tup: Col<u32>,
    next: Col<u32>,
}

/// The rows of a relation by the values of its constant positions (one or two, the bits of each), and how many
/// distinct values the bound positions take among them (`Store::probe_groups`).
pub type Counts = FxMap<(u64, u64), (usize, usize)>;

/// `Counts` of the rows `each` gives, each with its book and arguments.
fn count_groups(h: &Heap, each: impl FnOnce(&mut dyn FnMut(Sym, &[Term])), persp: Option<Sym>, cpos: &[usize], vpos: &[usize]) -> Counts {
    let mut rows: Counts = FxMap::default();
    let mut seen: FxSet<((u64, u64), u64)> = FxSet::default();
    each(&mut |p, a| {
        if persp.is_some_and(|q| q != p) {
            return;
        }
        let bits = |i: usize| cpos.get(i).map_or(Some(0), |&p| a.get(p).map(|t| t.bits()));
        let (Some(c0), Some(c1)) = (bits(0), bits(1)) else { return };
        let c = (c0, c1);
        rows.entry(c).or_default().0 += 1;
        if !vpos.is_empty() && vpos.iter().all(|&p| a.get(p).is_some_and(|&t| h.is_ground(t))) {
            let mut x: u64 = 0xcbf2_9ce4_8422_2325;
            for &p in vpos {
                x = (x ^ a[p].bits()).wrapping_mul(0x1000_0000_01b3);
            }
            seen.insert((c, x));
        }
    });
    for (c, _) in seen {
        rows.get_mut(&c).expect("a value seen is counted").1 += 1;
    }
    rows
}

impl Facts {
    #[inline(always)]
    pub fn rec(&self, id: FactId) -> FactRec {
        let i = id as usize;
        match self.recs.own.get(i.wrapping_sub(self.recs.mark)) {
            Some(r) => *r,
            None => {
                let r = *self.recs.below(i);
                FactRec { packed: r.tup() | (self.bflags[i] as u32) << 28, ..r }
            }
        }
    }
    /// The pool a fact's arguments lie in and their tuple there.
    #[inline(always)]
    fn tup_of(&self, id: FactId) -> (&TupSeg, TupId) {
        let i = id as usize;
        match self.recs.own.get(i.wrapping_sub(self.recs.mark)) {
            Some(r) => self.tups.seg(r.tup()),
            None => self.tups.seg(self.recs.below(i).tup()),
        }
    }
    #[inline(always)]
    pub fn args(&self, id: FactId) -> &[Term] {
        let (s, t) = self.tup_of(id);
        s.args(t)
    }
    #[inline]
    pub fn arity(&self, id: FactId) -> usize {
        self.args(id).len()
    }
    #[inline]
    pub fn alive(&self, id: FactId) -> bool {
        !self.rec(id).dead()
    }
    #[inline]
    fn len(&self) -> usize {
        self.recs.len()
    }
    fn push(&mut self, r: FactRec) {
        let (id, t) = (self.recs.len() as u32, r.tup() as usize);
        if self.by_tup.len() <= t {
            let mark = self.by_tup.mark;
            self.by_tup.own.resize(t + 1 - mark, EMPTY);
        }
        let prev = std::mem::replace(&mut self.by_tup[t], id);
        crate::arena::appended(|| {
            self.recs.push(r);
            self.next.push(prev);
        });
    }
    #[inline]
    fn ahead_tup(&self, t: TupId) {
        if let Some(x) = self.by_tup.get(t as usize) {
            prefetch(x);
        }
    }
    /// The fact of tuple `t` in `rel` and `persp`, alive or dead.
    #[inline]
    fn of_tup(&self, t: TupId, rel: Sym, persp: Sym) -> Option<FactId> {
        let mut id = *self.by_tup.get(t as usize)?;
        while id != EMPTY {
            let r = &self.recs[id as usize];
            if r.rel == rel && r.persp == persp {
                return Some(id);
            }
            id = self.next[id as usize];
        }
        None
    }
    fn reserve(&mut self, n: usize, n_args: usize) {
        crate::arena::appended(|| {
            self.recs.own.reserve(n);
            self.next.own.reserve(n);
            self.by_tup.own.reserve(n);
        });
        self.tups.reserve(n, n_args);
    }
    #[inline]
    fn set_flags(&mut self, id: FactId, f: u8) {
        let i = id as usize;
        if i < self.recs.mark {
            Rc::make_mut(&mut self.bflags).to_mut()[i] = f;
        } else {
            self.recs.own[i - self.recs.mark].set_flags(f);
        }
    }
    #[inline]
    fn add_flags(&mut self, id: FactId, f: u8) {
        self.set_flags(id, self.rec(id).flags() | f);
    }
    fn freeze(&mut self) {
        let m = self.recs.mark;
        crate::arena::appended(|| self.recs.freeze());
        if self.recs.mark > m {
            let fresh = self.recs.base[m..].iter().map(|r| r.flags());
            Rc::make_mut(&mut self.bflags).to_mut().extend(fresh);
        }
        crate::arena::appended(|| {
            self.by_tup.freeze();
            self.next.freeze();
        });
        self.tups.freeze();
    }
    /// The order the JS kernel's key strings compare in, inside one
    /// `(relation, perspective)` group where the whole prefix is shared. Tuples
    /// are hash-consed, so the same tuple is the same rendering and the
    /// comparison is over before it starts.
    pub fn cmp_args(&self, h: &Heap, a: FactId, b: FactId) -> Ordering {
        let ((sa, ia), (sb, ib)) = (self.tup_of(a), self.tup_of(b));
        if std::ptr::eq(sa, sb) && ia == ib {
            return Ordering::Equal;
        }
        let (ka, kb) = (sa.sk(ia), sb.sk(ib));
        if ka != 0 && kb != 0 && ka != kb {
            return ka.cmp(&kb);
        }
        cmp_args_rendered(h, sa.args(ia), sb.args(ib))
    }
}

/// A relation whose facts are lattice cells (an order or join lattice, a
/// widened one, a semiring tag, a subsumptive relation, the derivations of a
/// counting tag): its operation as a name and its algebra as flags.
#[derive(Clone, Debug)]
pub struct LatReg {
    pub rel: Sym,
    pub op: String,
    pub alg: Algebra,
}

/// FNV-1a (64 bit) over the UTF-8 of `text`, as 16 hex digits.
pub fn fnv64(text: &str) -> String {
    let mut x: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.as_bytes() {
        x ^= *b as u64;
        x = x.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{x:016x}")
}

/// A RELATION THE ENGINE ANSWERS FROM A STRUCTURE and stores no row of: the closure of a declared tree
/// (engine/vclosure.rs), one for each the program declares, its forests as the edges stand (none where it is
/// rows). The canonical state lists its rows, generated here from the forest of each book, and where witnesses
/// are kept the witness of each: the first lowered rule over the edge when the parent is the ancestor, else the
/// second over the row of the parent and the edge into the descendant.
#[derive(Clone)]
pub struct VirtualRel {
    pub rel: Sym,
    pub edge: Sym,
    pub base_rule: Sym,
    pub step_rule: Sym,
    pub forests: Rc<[(Sym, Rc<crate::forest::Forest>)]>,
    /// a declared `nearest`: the book of its edges, and what the ancestor is, in its book
    pub near: Option<NearSpec>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct NearSpec {
    pub rbook: Sym,
    pub ebook: Sym,
    pub cond: Sym,
    pub sbook: Sym,
}

/// A premise of a row's firing: a fact, the row above it, a negation.
pub enum VPrem {
    Fact(Sym, Sym, Vec<Term>),
    Row(Term, Term),
    Neg(Sym, Sym, Term),
}

impl VirtualRel {
    /// The firing of the row `(a, d)` of `book`, its premises in the order of the lowered rule's body
    /// (src/structure.ts): a closure's edge into `d`, after the row above in a step; a nearest's edge and what its
    /// ancestor is, or in a step the row above, the parent's not being it, and the edge.
    pub fn firing_prems(&self, book: Sym, a: Term, d: Term) -> Option<(Sym, Vec<VPrem>)> {
        let (rule, p, step) = self.firing(book, a, d)?;
        Some((rule, self.prems_of(book, a, p, d, step)))
    }

    /// Every firing of the row `(a, d)` of `book`, as `firing_prems` writes one.
    pub fn all_firing_prems(&self, book: Sym, a: Term, d: Term) -> Vec<(Sym, Vec<VPrem>)> {
        let Some(f) = self.forests.iter().find(|(b, f)| *b == book && f.is_ancestor(a, d)).map(|x| &x.1) else { return Vec::new() };
        f.firing_parents(a, d)
            .into_iter()
            .map(|(p, step)| (if step { self.step_rule } else { self.base_rule }, self.prems_of(book, a, p, d, step)))
            .collect()
    }

    fn prems_of(&self, book: Sym, a: Term, p: Term, d: Term, step: bool) -> Vec<VPrem> {
        let (ebook, near) = match self.near {
            Some(n) => (n.ebook, Some(n)),
            None => (book, None),
        };
        let edge = VPrem::Fact(self.edge, ebook, vec![p, d]);
        match (step, near) {
            (false, None) => vec![edge],
            (true, None) => vec![VPrem::Row(a, p), edge],
            (false, Some(n)) => vec![edge, VPrem::Fact(n.cond, n.sbook, vec![a])],
            (true, Some(n)) => vec![VPrem::Row(a, p), VPrem::Neg(n.cond, n.sbook, p), edge],
        }
    }

    /// The firings down the chain of the row `(a, d)`: `firing_prems` of `(a, d)`, then of the row above, up to the
    /// one an edge out of `a` makes.
    pub fn chain_prems(&self, forests: &[(Sym, Rc<crate::forest::Forest>)], book: Sym, a: Term, d: Term) -> Option<Vec<Vec<VPrem>>> {
        let f = &forests.iter().find(|(b, f)| *b == book && f.is_ancestor(a, d))?.1;
        let (ebook, near) = match self.near {
            Some(n) => (n.ebook, Some(n)),
            None => (book, None),
        };
        let steps = f.steps(a, d)?;
        Some(steps.windows(2).map(|w| {
            let (c, p) = (w[0], w[1]);
            let edge = VPrem::Fact(self.edge, ebook, vec![p, c]);
            match (p != a, near) {
                (false, None) => vec![edge],
                (true, None) => vec![VPrem::Row(a, p), edge],
                (false, Some(n)) => vec![edge, VPrem::Fact(n.cond, n.sbook, vec![a])],
                (true, Some(n)) => vec![VPrem::Row(a, p), VPrem::Neg(n.cond, n.sbook, p), edge],
            }
        }).collect())
    }

    /// A premise as a witness spells it.
    pub fn prem_key(&self, h: &Heap, book: Sym, p: &VPrem) -> String {
        let mut k = String::new();
        match p {
            VPrem::Fact(r, b, args) => {
                k.push_str("fact:");
                write_fact_key(h, *r, *b, args, &mut k);
            }
            VPrem::Row(a, p) => {
                k.push_str("fact:");
                write_fact_key(h, self.rel, book, &[*a, *p], &mut k);
            }
            VPrem::Neg(r, b, x) => {
                k.push_str("neg:");
                write_fact_key(h, *r, *b, &[*x], &mut k);
            }
        }
        k
    }

    /// The firing of the row `(a, d)` of `book`: its rule, and the parent of `d` when it is not `a`.
    pub fn firing(&self, book: Sym, a: Term, d: Term) -> Option<(Sym, Term, bool)> {
        let f = &self.forests.iter().find(|(b, f)| *b == book && f.is_ancestor(a, d))?.1;
        let p = f.step_of(a, d)?;
        Some(if p == a { (self.base_rule, p, false) } else { (self.step_rule, p, true) })
    }
}

/// One argument of the literal an alias reads: the alias's own argument at a position, a constant, or `_`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SrcArg {
    Head(usize),
    Const(Term),
    Anon,
}

/// A RELATION THAT IS ANOTHER READ AGAIN (`alias ast_in(P, C) is ast_child(P, _, _, C)`, engine/alias.rs): no row of it is
/// stored where no witness is kept; each is the row of the source it reads, projected, once however many source rows make it.
#[derive(Clone, Debug)]
pub struct AliasView {
    pub rel: Sym,
    pub arity: usize,
    pub src: Sym,
    pub pat: Vec<SrcArg>,
}

impl AliasView {
    /// The alias's row a source row makes, if it makes one: its constants and repeated columns hold.
    pub fn project(&self, args: &[Term]) -> Option<Vec<Term>> {
        if args.len() != self.pat.len() {
            return None;
        }
        let mut out: Vec<Option<Term>> = vec![None; self.arity];
        for (a, p) in args.iter().zip(&self.pat) {
            match p {
                SrcArg::Head(i) => match out[*i] {
                    Some(t) if t != *a => return None,
                    _ => out[*i] = Some(*a),
                },
                SrcArg::Const(c) if c != a => return None,
                _ => {}
            }
        }
        out.into_iter().collect()
    }
}

#[derive(Default)]
#[derive(Clone)]
pub struct Store {
    /// Facts in a group ordered by tuple id instead of by rendered key: the same
    /// facts, a cheaper comparator, candidate order observable. Set by the harness.
    pub unordered: bool,
    /// In a unit above the files', which reads a tree by the node from its file's unit: the size of each closure
    /// over every file (pairs, deep, internal, the second moment), for the planner, which would see it empty.
    pub tree_sizes: Option<std::sync::Arc<FxMap<usize, [u64; 4]>>>,
    pub tick: u32,
    pub dirty: bool,
    /// Where set, every fact `put` makes new (or brings back) is noted (`Session::load_delta`).
    pub arrivals: Option<Vec<FactId>>,
    /// every fact put alive since, new or revived, while a world keeps the heights of its facts (`Eval::heights_rec`)
    pub born: Option<Vec<FactId>>,
    /// What a watcher of `rofl serve` is told (`Tap`); never carried into a fork.
    pub tap: TapSlot,
    pub partial_eval: bool,
    pub tick_log: Vec<String>,
    /// what the world was told and when (`crate::journal`)
    pub journal: crate::journal::Journal,
    /// THE RELATIONS WHOSE FACTS ARE LATTICE CELLS, registered by the engine
    /// when it prepares a program (`Eval::prepare`): what `canonical_state`
    /// prints their algebra and every firing of their facts from.
    pub lat_regs: Vec<LatReg>,
    /// The relations answered from a structure, with the structure as the edges stand, by the closure's number.
    pub virtuals: Vec<VirtualRel>,
    /// The aliases read from their sources, none of their rows stored (engine/alias.rs).
    pub aliases: Vec<AliasView>,
    /// Whether the canonical state lists their rows: the last evaluation of this tick answered them.
    pub vlisted: bool,
    /// The facts below stand in every evaluation with their firings: a core settled them before it was frozen
    /// (`Eval::settle_core`), and no rule that concludes them fires again.
    pub settled: FactId,
    /// Whether the world keeps witnesses: a listed row is then a fact with one firing, written with its witness.
    pub vwit: bool,
    /// The row a `PremRef::VRow` key names: the closure's number, the book and the two ends.
    pub vrow_of: VRows,
    /// Facts of each relation retired since the store was made or opened: what tells a tree its edges went by a
    /// path that did not say so (`Eval::vextended`).
    pub deaths: FxMap<Sym, u64>,
    /// Facts of each relation put back under the id they had, in the order they came back.
    pub revived: FxMap<Sym, Vec<FactId>>,
    /// Facts retired, in the order they went, of the relations a nearest is told by (its edges, its condition).
    pub died: FxMap<Sym, Vec<FactId>>,
    /// The rules whose cells are a counting tag's (the engine's sum over the
    /// derivations `p@count`): their cells carry the `tag` flag.
    pub tag_rules: HashSet<Sym>,
    /// THE HOLE ROWS THE EVALUATION OF THIS TICK WROTE. A hole is a base,
    /// frozen row, which `clear_derived` keeps; an evaluation of the same tick
    /// again (after a retraction, an assertion) would keep the ones the world
    /// no longer earns. They go when the next evaluation starts, and stay for
    /// good once the tick ends (`advance_tick`): history.
    pub eval_holes: Vec<FactId>,
    /// WHAT EACH TICK'S STANDING EVALUATION WAS ALLOWED AND WHAT IT SPENT.
    ///
    /// `partial_eval` above answers the same question about the LAST
    /// evaluation only. A past tick is reconstructable exactly -- same
    /// program, same dated inputs, bit-identical fixpoint
    /// (docs/time-and-continuity.md) -- but ONLY if the replay is given the
    /// same budget: a tick cut short at 100 000 steps and replayed at 500 000
    /// derives more, and the replay disagrees with history while claiming to
    /// be it. So the number sits beside the boolean it completes.
    ///
    /// Ordered, because a snapshot writes it in tick order and a snapshot that
    /// depends on a hash map's iteration is a snapshot that differs from
    /// itself.
    pub eval_log: BTreeMap<u32, EvalRecord>,
    /// WHAT `absorb` COSTS, which nothing else in this engine can see.
    ///
    /// `steps` counts rule firings and `peak_rows` the join accumulator; both
    /// grow LINEARLY with facts over 8 to 64 files of eslint/lib, 16.6 times
    /// against 15.9 — while the clock grows 84.3. Sorting a run and merging it
    /// is not a rule firing, so it appears in neither counter, which makes it
    /// the one place a superlinear cost can hide from the engine's own
    /// accounting. Three numbers, because they separate three stories: how
    /// OFTEN a run is rebuilt, how much ARRIVES each time, and how much
    /// STANDING run is copied to accept it — the last being the one that turns
    /// quadratic if a group grows while its arrivals stay small.
    pub absorb_calls: u64,
    pub absorb_fresh: u64,
    pub absorb_canon: u64,
    /// `rel_persp` clones the whole canonical run, and both hot callers only
    /// iterate it — one of them (`match_exists`) stops at the first hit. That
    /// LOOKS like the `arg_matches` clone that was worth 256 000x, and it is
    /// not. Measured on eslint/lib at 64 files: 1 102 014 calls cloning
    /// 8 935 224 ids in total, an average run of 8.1. `arg_matches` cloned
    /// 369 484 155 486. The difference is which relations reach this path —
    /// it is the fallback for a literal with no usable index, and those are
    /// the SMALL relations; the big ones are served by `index_probe` and
    /// never arrive here.
    ///
    /// The counters stay because the negative is the finding. A resemblance
    /// between two pieces of code is not a resemblance between two costs, and
    /// this pair is four orders of magnitude apart.
    ///
    /// `relp_dead` is 0 over the whole run: the liveness filter removes
    /// nothing on a workload that never retracts. Kept — it is correctness,
    /// not optimisation — but recorded, because a filter that has never
    /// removed anything is a filter nothing has tested.
    /// TIME INSIDE `absorb`, MEASURED RATHER THAN INFERRED. `absorb_canon`
    /// grows x31.3 over 8 to 64 files where the work grows x15.9 and the
    /// clock x40.0 — which says the merge grows like the clock and says
    /// NOTHING about whether it IS the clock. Rows merged is not time; the
    /// comparator is `cmp_args`, which walks terms, and estimating its cost
    /// is exactly the arithmetic that has been wrong here twice.
    pub absorb_ns: u128,
    pub relp_calls: u64,
    pub relp_cloned: u64,
    pub relp_dead: u64,
    /// AND WHAT `arg_matches` COPIES BEFORE IT DECIDES ANYTHING. It clones the
    /// whole canonical run of the group on every call — before the branch that
    /// asks whether an index exists, whether one is worth building, or whether
    /// the pattern budget is spent. One premise match is ONE step to the
    /// engine's counter and O(group size) to the allocator, which is the shape
    /// this pair exists to expose.
    pub argm_calls: u64,
    pub argm_cloned: u64,
    facts: Facts,
    idx: Runs,
    /// Provenance, flattened. One `u32` per fact id for the head of its firing
    /// chain, one 20-byte node per firing, and every premise in one arena —
    /// against a `Map<key, Map<sig, Witness>>` of two hash tables and two
    /// strings per firing on the JS side.
    wit_head: Col<u32>,
    /// The head of the chain of firings this store holds for a fact of a stretch it reads.
    /// in the reader of a world by levels asked `why`: the rules a file settles alone, whose firings are not
    /// shown, so that what they conclude is a lemma as in the world whole
    pub lemma_cut: Option<Rc<FxSet<Sym>>>,
    far_heads: FxMap<FactId, u32>,
    wits: Col<WitNode>,
    /// How each rule's negations are said again from its premises, set by the engine with its rules.
    pub lazy: Option<Rc<Lazy>>,
    prem_arena: Col<PremRef>,
    /// `firing_hash` of every node on a chain of more than one, and of some that
    /// left one: such a firing whose hash is absent is new without walking its
    /// fact's chain.
    fired: Fired,
    /// While open (`open_dup_window`), the firings put on a chain since: a firing found again, or found anew on a
    /// chain begun since, is known without walking the chain. Any cut of a chain closes it.
    dup_window: Option<DupWindow>,
    wits_live: usize,
    n_live: usize,
    /// A number no other state of any store has had: it moves whenever a fact
    /// comes or goes (`bump`), save a provenance row coming and where the engine
    /// puts an answer it unfolded at a call. A table of answers found while it
    /// stood answers again while it stands (`Eval::demand_done`).
    pub version: u64,
    /// Shared with the base until this layer seals or drops a cell.
    cells: Rc<Cells>,
    /// Runs holding a record `retire` marked dead and did not yet drop.
    unswept: Vec<(Sym, Sym)>,
    /// The relations a base fact came into or left since the last whole evaluation noted it (`Eval::note_whole`).
    pub base_moved: FxSet<Sym>,
    /// The relations a full pass keeps (`Eval::finished_layer`): `clear_derived` leaves their facts and firings.
    pub kept_layer: FxSet<Sym>,
    /// The kernel's rows about what the full pass keeps (a `derived_by` row of a kept fact, a kept aggregate's cell).
    pub kept_rows: FxSet<FactId>,
    /// The rules concluding what the full pass keeps: their aggregates' cells stay, cited or not.
    pub kept_rules: FxSet<Sym>,
    /// Premise -> the facts with a firing that cites it, kept while a program
    /// with a lattice evaluates (`track_citers`), so a withdrawal visits the
    /// firings it touches and not the store. An entry can outlive its firing;
    /// every reader checks the firing itself.
    citers: Option<Rc<Citers>>,
    /// The facts with a firing that cites a row of a closure answered from its tree, by the row's descendant: what a
    /// retraction that takes an edge out of the tree looks at (`Eval::retract_set`). Kept beside `citers` by every
    /// firing put since; dropped (to be built again) when a firing cites a row whose ends this store does not know.
    pub vciters: Option<Rc<VCiters>>,
}

/// `Store::vciters`: rows `[descendant low, high, fact, row]` in order, as a volume maps them, and the citers put
/// since by descendant, so neither opening nor keeping a world walks the rows.
#[derive(Clone, Default)]
pub struct VCiters {
    pub rows: Arena<u32>,
    pub(crate) more: FxMap<u64, Vec<(FactId, Sym)>>,
    /// where the rows put since were read from: what a volume writes them as a change of
    pub(crate) more_was: Option<crate::arena::Span>,
}

impl VCiters {
    pub fn of(&self, d: u64) -> Vec<(FactId, Sym)> {
        let (r, at) = (&self.rows, (d as u32, (d >> 32) as u32));
        let (mut i, mut hi) = (0, r.len() / 4);
        while i < hi {
            let m = (i + hi) / 2;
            if (r[4 * m], r[4 * m + 1]) < at {
                i = m + 1;
            } else {
                hi = m;
            }
        }
        let mut out = Vec::new();
        while 4 * i < r.len() && (r[4 * i], r[4 * i + 1]) == at {
            out.push((r[4 * i + 2], r[4 * i + 3]));
            i += 1;
        }
        out.extend(self.more.get(&d).into_iter().flatten());
        out
    }

    pub fn put(&mut self, d: u64, id: FactId, k: Sym) {
        self.more.entry(d).or_default().push((id, k));
    }

    /// The rows put since, in order.
    pub(crate) fn more_rows(&self) -> Vec<u32> {
        let mut rows: Vec<[u32; 4]> = self.more.iter().flat_map(|(d, v)| v.iter().map(move |(f, k)| [*d as u32, (*d >> 32) as u32, *f, *k])).collect();
        rows.sort_unstable();
        rows.concat()
    }
}

/// The citer index: the facts citing each premise as one column by premise id (`offs`, `ids`), which a volume maps,
/// and the citations made since in a map beside it.
#[derive(Default, Clone)]
pub(crate) struct Citers {
    pub(crate) offs: Arena<u32>,
    pub(crate) ids: Arena<FactId>,
    more: HashMap<FactId, Vec<FactId>>,
    more_was: Option<crate::arena::Span>,
}

impl Citers {
    fn of(&self, g: FactId) -> impl Iterator<Item = &FactId> {
        let g = g as usize;
        let col: &[FactId] = if g + 1 < self.offs.len() { &self.ids[self.offs[g] as usize..self.offs[g + 1] as usize] } else { &[] };
        col.iter().chain(self.more.get(&(g as FactId)).into_iter().flatten())
    }

    /// The column of `n` premises from (premise, citer) pairs, given twice: once to count, once to place.
    fn column(n: usize, pairs: impl Fn(&mut dyn FnMut(FactId, FactId))) -> Citers {
        let mut offs = vec![0u32; n + 1];
        pairs(&mut |g, _| offs[g as usize + 1] += 1);
        for i in 0..n {
            offs[i + 1] += offs[i];
        }
        let mut at: Vec<u32> = offs[..n].to_vec();
        let mut ids = vec![0; offs[n] as usize];
        pairs(&mut |g, id| {
            ids[at[g as usize] as usize] = id;
            at[g as usize] += 1;
        });
        Citers { offs: offs.into(), ids: ids.into(), more: HashMap::new(), more_was: None }
    }

    /// One column of what the map and the column hold, for a volume.
    pub(crate) fn flat(&self, n: usize) -> Citers {
        Citers::column(n, |f| {
            for g in 0..n as FactId {
                for &id in self.of(g) {
                    f(g, id);
                }
            }
        })
    }
}

type Groups = FxMap<Sym, Vec<(Sym, KeyRun)>>;

/// The per-group runs of a layered store, copied out of the shared `base` a
/// relation at a time, the first time this layer writes one of its groups.
/// The copy shares the groups' pattern indexes until it changes one.
#[derive(Default, Clone)]
struct Runs {
    base: Rc<Groups>,
    own: Groups,
}

impl Runs {
    #[inline]
    fn get(&self, rel: &Sym) -> Option<&Vec<(Sym, KeyRun)>> {
        self.own.get(rel).or_else(|| self.base.get(rel))
    }
    fn contains_key(&self, rel: &Sym) -> bool {
        self.get(rel).is_some()
    }
    fn copy_up(&mut self, rel: &Sym) {
        if !self.base.is_empty() && !self.own.contains_key(rel) {
            if let Some(v) = self.base.get(rel) {
                self.own.insert(*rel, v.clone());
            }
        }
    }
    fn get_mut(&mut self, rel: &Sym) -> Option<&mut Vec<(Sym, KeyRun)>> {
        self.copy_up(rel);
        self.own.get_mut(rel)
    }
    fn entry(&mut self, rel: Sym) -> &mut Vec<(Sym, KeyRun)> {
        self.copy_up(&rel);
        self.own.entry(rel).or_default()
    }
    fn iter(&self) -> impl Iterator<Item = (&Sym, &Vec<(Sym, KeyRun)>)> {
        self.own.iter().chain(self.base.iter().filter(|(r, _)| !self.own.contains_key(r)))
    }
    fn values(&self) -> impl Iterator<Item = &Vec<(Sym, KeyRun)>> {
        self.iter().map(|(_, v)| v)
    }
    /// The groups with arrivals not yet merged into their run.
    fn arriving(&self) -> Vec<(Sym, Sym)> {
        self.iter().flat_map(|(r, v)| v.iter().filter(|(_, k)| !k.arrived.is_empty()).map(|(p, _)| (*r, *p))).collect()
    }
    fn capacity(&self) -> usize {
        self.base.capacity() + self.own.capacity()
    }
    fn freeze(&mut self) {
        if self.own.is_empty() {
            return;
        }
        if self.base.is_empty() {
            self.base = Rc::new(std::mem::take(&mut self.own));
        } else {
            Rc::make_mut(&mut self.base).extend(self.own.drain());
        }
    }
}

/// `Store::dup_window`: the node of each firing put on a chain while it is open, by its `firing_hash`, with its
/// fact; and the facts whose chain was empty when it was first given a firing, so that every node of their chain is
/// here (a hash met twice takes its facts out, and they walk their chains again).
#[derive(Default, Clone)]
struct DupWindow {
    nodes: FxMap<u64, (FactId, u32)>,
    begun: FxSet<FactId>,
}

/// `Store::fired`, layered as `Runs` is: a hash is in the shared base or in
/// this layer's own set.
#[derive(Default, Clone)]
struct Fired {
    base: Rc<HashSlots>,
    own: FxSet<u64>,
    /// where the firings since the base were read from
    own_was: Option<crate::arena::Span>,
}

impl Fired {
    #[inline]
    fn insert(&mut self, h: u64) -> bool {
        !self.base.contains(h) && self.own.insert(h)
    }
    fn clear(&mut self) {
        self.base = Rc::default();
        self.own.clear();
    }
    fn capacity(&self) -> usize {
        self.base.slots.capacity() + self.own.capacity()
    }
    fn freeze(&mut self) {
        if self.own.is_empty() {
            return;
        }
        let b = Rc::make_mut(&mut self.base);
        b.reserve(self.own.len());
        for h in self.own.drain() {
            b.insert(h);
        }
    }
}

/// Hashes in an open-addressed table, half full at most, 0 marking an empty slot: a set that reads the same
/// from a file as from the heap.
#[derive(Default, Clone)]
struct HashSlots {
    slots: Arena<u64>,
    n: usize,
    zero: bool,
}

impl HashSlots {
    #[inline]
    fn contains(&self, h: u64) -> bool {
        if h == 0 {
            return self.zero;
        }
        if self.slots.is_empty() {
            return false;
        }
        let mask = self.slots.len() - 1;
        let mut i = h as usize & mask;
        loop {
            match self.slots[i] {
                0 => return false,
                x if x == h => return true,
                _ => i = (i + 1) & mask,
            }
        }
    }
    fn insert(&mut self, h: u64) {
        if h == 0 {
            self.zero = true;
            return;
        }
        self.reserve(1);
        let slots = self.slots.to_mut();
        let mask = slots.len() - 1;
        let mut i = h as usize & mask;
        while slots[i] != 0 {
            if slots[i] == h {
                return;
            }
            i = (i + 1) & mask;
        }
        slots[i] = h;
        self.n += 1;
    }
    fn reserve(&mut self, more: usize) {
        let want = ((self.n + more) * 2).next_power_of_two().max(64);
        if want <= self.slots.len() {
            return;
        }
        let mut slots = vec![0u64; want];
        for &h in self.slots.iter().filter(|&&h| h != 0) {
            let mut i = h as usize & (want - 1);
            while slots[i] != 0 {
                i = (i + 1) & (want - 1);
            }
            slots[i] = h;
        }
        self.slots = slots.into();
    }
}

const EMPTY: u32 = u32::MAX;

unsafe impl Pod for FactRec {}
unsafe impl Pod for WitNode {}
// a mapped arena of premises is checked tag by tag when its volume is opened
unsafe impl Pod for PremRef {}

#[derive(Clone, Copy)]
#[repr(C)]
struct WitNode {
    rule: Sym,
    tick: u32,
    prems_at: u32,
    prems_len: u32,
    next: u32,
}

/// The frozen-layer retention policy: asked of one record and its arguments,
/// answers whether to keep it. `Rofl.frozenRetention` (src/api.ts:1024) is the
/// only producer; the store never builds one, because it knows what none of
/// those records mean.
pub type KeepFrozen<'a> = &'a dyn Fn(&FactRec, &[Term]) -> bool;

/// A provenance row read back as the firing it records: `rel[persp](args)`
/// concluded by `rule` at `tick`.
pub struct ProvRow {
    pub rel: Sym,
    pub persp: Sym,
    pub args: Vec<Term>,
    pub rule: Sym,
    pub tick: u32,
}

/// Reads a record as a provenance row, or none. The caller's, because the
/// store does not know which relation provenance is.
pub type RowOf<'a> = &'a dyn Fn(&FactRec, &[Term]) -> Option<ProvRow>;

/// The three fields `advanceTick` needs of a staged fact: the head it is to
/// install. The rule and the premises stay on the evaluator's side, because
/// the store is told what to install and never why — `Rofl.tickAdvance` writes
/// the witness and the `derived_by` row itself, after the boundary
/// (src/api.ts:1061).
pub struct StagedHead<'a> {
    pub rel: Sym,
    pub persp: Sym,
    pub args: &'a [Term],
}

/// A firing as the readers see it: no allocation, and the premises are the
/// arena's own slice.
/// A rule's negations and builtins said from its positive premises: for the element at a position, the positions of
/// the positive premises that bind its variables, and each as the rule writes it.
#[derive(Default)]
pub struct Lazy {
    pub rules: FxMap<Sym, LazyRule>,
}

#[derive(Default)]
pub struct LazyRule {
    /// (position, book, arguments) of each positive premise a negation reads its values from
    pub pos: Vec<(usize, Term, Box<[Term]>)>,
    /// (position, the element, the `pos` entries that bind it)
    pub said: Vec<(usize, Said, Box<[usize]>)>,
}

pub enum Said {
    /// `not rel[book](args)`
    Neg(Sym, Term, Box<[Term]>),
    /// `l op r`
    Bi(Sym, Term, Term),
}

impl Lazy {
    /// The element at `i` of a firing of `rule` with these premises can be said from them alone.
    pub fn sayable(&self, rule: Sym, prems: &[PremRef], i: usize) -> bool {
        let Some(r) = self.rules.get(&rule) else { return false };
        let Some(n) = r.said.iter().find(|n| n.0 == i) else { return false };
        n.2.iter().all(|&k| prems.get(r.pos[k].0).is_some_and(|p| matches!(p.kind(), Prem::Fact(_)) || matches!(p.kind(), Prem::VRow(x) if x != 0)))
    }
}

pub struct WitView<'a> {
    pub rule: Sym,
    pub tick: u32,
    pub prems: &'a [PremRef],
    /// the store that wrote it, whose names its premises' keys are
    pub src: &'a Store,
}

/// A tree row a `PremRef::VRow` names: the closure's number, the book and the two ends.
pub type VRow = (usize, Sym, Term, Term);

/// A row's place in `VRows`: what a snapshot named only by its text, read from the text when it is asked.
const TEXT: u64 = u64::MAX;
/// A row's closure number where the program read again declares its closure no more.
const NO_CLOSURE: u32 = u32::MAX;

/// The rows `PremRef::VRow` premises name, by number from 1, four words a row (the closure's number and relation,
/// the book, the ends): those the volume a world was opened from held, then those named since. A firing that
/// matches a row names it by its number, not by its text.
#[derive(Clone, Default)]
pub struct VRows {
    pub(crate) kept: Arena<u64>,
    own: Vec<u64>,
    /// the numbers of the rows, found by their words, made when a row is named
    of: hashbrown::HashTable<u32>,
    /// a row a snapshot named by its text, read since: its text still names it
    read_texts: FxMap<[u64; 4], u32>,
}

fn row_hash(w: &[u64; 4]) -> u64 {
    w.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &v| (h ^ v).wrapping_mul(0x1000_0000_01b3).rotate_left(23))
}

fn row_at(kept: &[u64], own: &[u64], k: Sym) -> Option<[u64; 4]> {
    let i = (k as usize).checked_sub(1)? * 4;
    let n = kept.len();
    let w = if i < n { kept.get(i..i + 4)? } else { own.get(i - n..i - n + 4)? };
    Some([w[0], w[1], w[2], w[3]])
}

impl VRows {
    fn at(&self, k: Sym) -> Option<[u64; 4]> {
        row_at(&self.kept, &self.own, k)
    }
    /// Every row numbered in the table again.
    fn index(&mut self) {
        let (kept, own) = (&self.kept[..], &self.own[..]);
        self.of = hashbrown::HashTable::with_capacity(self.len());
        for k in 1..=self.len() as u32 {
            let w = row_at(kept, own, k).unwrap();
            match self.of.find_mut(row_hash(&w), |&j| row_at(kept, own, j) == Some(w)) {
                Some(j) => *j = k,
                None => {
                    self.of.insert_unique(row_hash(&w), k, |&j| row_hash(&row_at(kept, own, j).unwrap()));
                }
            }
        }
    }
    pub fn get(&self, k: &Sym) -> Option<VRow> {
        self.at(*k).filter(|w| w[0] != TEXT && w[0] as u32 != NO_CLOSURE).map(|w| (w[0] as u32 as usize, w[1] as Sym, Term::from_bits(w[2]), Term::from_bits(w[3])))
    }
    /// Each row to the number its closure has in a program read again (`ci_of` its relation's), or to none.
    pub fn renumber(&mut self, ci_of: impl Fn(Sym) -> Option<usize>) {
        let to = |w: u64| (w & !0xffff_ffff) | ci_of((w >> 32) as Sym).map_or(NO_CLOSURE, |c| c as u32) as u64;
        let moved = |ws: &[u64]| ws.chunks_exact(4).any(|w| w[0] != TEXT && to(w[0]) != w[0]);
        if !moved(&self.kept) && !moved(&self.own) {
            return;
        }
        let mut all = [&self.kept[..], &self.own[..]].concat();
        for w in all.chunks_exact_mut(4).filter(|w| w[0] != TEXT) {
            w[0] = to(w[0]);
        }
        self.kept = Arena::default();
        self.own = all;
        self.read_texts.clear();
        self.index();
    }
    /// The text of row `k`, as a firing's premise spells it.
    pub fn spelled(&self, h: &Heap, k: Sym) -> String {
        match self.at(k) {
            Some([TEXT, t, ..]) => h.name(t as Sym).to_string(),
            Some([c, b, a, d]) => fact_key(h, (c >> 32) as Sym, b as Sym, &[Term::from_bits(a), Term::from_bits(d)]),
            None => String::new(),
        }
    }
    /// The text a snapshot named row `k` by, where it is not read yet.
    pub fn text(&self, k: Sym) -> Option<Sym> {
        self.at(k).filter(|w| w[0] == TEXT).map(|w| w[1] as Sym)
    }
    fn push(&mut self, w: [u64; 4]) -> Sym {
        if self.of.is_empty() && !self.is_empty() {
            self.index();
        }
        if let Some(&k) = self.read_texts.get(&w) {
            return k;
        }
        let h = row_hash(&w);
        let (kept, own) = (&self.kept[..], &self.own[..]);
        if let Some(&k) = self.of.find(h, |&j| row_at(kept, own, j) == Some(w)) {
            return k;
        }
        self.own.extend_from_slice(&w);
        let next = self.len() as u32;
        let (kept, own) = (&self.kept[..], &self.own[..]);
        self.of.insert_unique(h, next, |&j| row_hash(&row_at(kept, own, j).unwrap()));
        next
    }
    /// The number of row `v` of the closure of `rel`, named now where it was not.
    pub fn name(&mut self, rel: Sym, (ci, book, a, d): VRow) -> Sym {
        self.push([ci as u64 | (rel as u64) << 32, book as u64, a.bits(), d.bits()])
    }
    /// The number of a row a snapshot names by its text `t`.
    pub fn named_by(&mut self, t: Sym) -> Sym {
        self.push([TEXT, t as u64, 0, 0])
    }
    /// Row `k` of the closure of `rel`, named by its text, read from it.
    pub fn read(&mut self, k: Sym, rel: Sym, (ci, book, a, d): VRow) {
        let i = (k as usize - 1) * 4;
        let w = [ci as u64 | (rel as u64) << 32, book as u64, a.bits(), d.bits()];
        let n = self.kept.len();
        if i < n {
            let mut all = self.kept.to_vec();
            all.extend_from_slice(&self.own);
            self.kept = Arena::default();
            self.own = all;
            self.of.clear();
            return self.read(k, rel, (ci, book, a, d));
        }
        if self.of.is_empty() {
            self.index();
        }
        let was = self.at(k).unwrap();
        if let Ok(e) = self.of.find_entry(row_hash(&was), |&j| j == k) {
            e.remove();
        }
        self.read_texts.insert(was, k);
        self.own[i - n..i - n + 4].copy_from_slice(&w);
        let (kept, own) = (&self.kept[..], &self.own[..]);
        match self.of.find_mut(row_hash(&w), |&j| j != k && row_at(kept, own, j) == Some(w)) {
            Some(j) => *j = k,
            None => {
                self.of.insert_unique(row_hash(&w), k, |&j| row_hash(&row_at(kept, own, j).unwrap()));
            }
        }
    }
    /// Whether every row named is one a snapshot named by its text, not read yet: none came from a volume.
    pub fn only_texts(&self) -> bool {
        [&self.kept[..], &self.own[..]].iter().all(|ws| ws.chunks_exact(4).all(|w| w[0] == TEXT))
    }
    /// How many rows are named.
    pub fn len(&self) -> usize {
        (self.kept.len() + self.own.len()) / 4
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The rows named since the volume was opened, after those it held; None while there are none.
    pub(crate) fn grown(&self) -> Option<Vec<u64>> {
        (!self.own.is_empty()).then(|| [&self.kept[..], &self.own[..]].concat())
    }
}

impl Store {
    pub fn new() -> Store {
        Store {
            tree_sizes: None,
            dirty: true,
            ..Default::default()
        }
    }

    /// A FORK'S HALF OF THE WORK (`Session::fork`): everything this store
    /// holds goes under the mark of every column and table, shared from here
    /// on by this store and every clone of it, and written by none of them —
    /// a write below a mark copies first. A clone after this copies nothing
    /// but the small per-world fields (the logs, the lattice registrations,
    /// the unswept list). Groups with arrivals are absorbed first, so that a
    /// layer reading one does not copy it to sort it.
    ///
    /// It copies only in a store that is itself a layer and has written:
    /// its base and its own part become one new base.
    pub fn freeze(&mut self, h: &Heap) {
        for (rel, persp) in self.idx.arriving() {
            self.absorb(h, rel, persp);
        }
        self.freeze_as_is();
    }

    /// Everything under the mark, the runs with arrivals not yet merged included.
    fn freeze_as_is(&mut self) {
        self.facts.freeze();
        self.idx.freeze();
        self.wit_head.freeze();
        crate::arena::appended(|| {
            self.wits.freeze();
            self.prem_arena.freeze();
        });
        self.fired.freeze();
    }

    #[inline(always)]
    pub fn rec(&self, id: FactId) -> FactRec {
        self.facts.rec(id)
    }
    #[inline(always)]
    pub fn args(&self, id: FactId) -> &[Term] {
        self.facts.args(id)
    }
    #[inline]
    pub fn arity(&self, id: FactId) -> usize {
        self.facts.arity(id)
    }
    #[inline]
    pub fn alive(&self, id: FactId) -> bool {
        self.facts.alive(id)
    }
    #[inline]
    pub fn len_ids(&self) -> u32 {
        self.facts.len() as u32
    }
    pub fn fact_count(&self) -> usize {
        self.n_live
    }
    /// What a volume of this store takes, from the lengths of what it holds rather than from what it has
    /// allocated: so the same world measures the same however it was reached, cut and kept and opened or not.
    /// The indexes are taken at what they cost a fact (`IDX_PER_FACT`), not walked.
    pub fn kept_bytes(&self) -> u64 {
        let t = &self.facts.tups;
        let tup_args = t.base.args.len() + t.top.args.len();
        let fired = self.fired.base.n + self.fired.own.len();
        let cells = &self.cells;
        (self.facts.len() * (std::mem::size_of::<FactRec>() + 1 + 4 + IDX_PER_FACT)
            + t.len() * (4 + 8 + 16)
            + tup_args * 8
            + self.wit_head.len() * 4
            + self.wits.len() * std::mem::size_of::<WitNode>()
            + self.prem_arena.len() * std::mem::size_of::<PremRef>()
            + fired * 16
            + self.facts.len() * 4
            + self.prem_arena.len() * 4
            + cells.recs.len() * 96
            + cells.members.len() * 48
            + cells.prems.len() * std::mem::size_of::<PremRef>()) as u64
    }
    /// Distinct argument tuples. Beside `fact_count` this is the SHARING the
    /// pool actually found, which is the number that decides whether it paid.
    pub fn tuple_count(&self) -> usize {
        self.facts.tups.len()
    }
    pub fn all_facts(&self) -> Vec<FactId> {
        self.ids_here()
            .filter(|&i| self.alive(i))
            .collect()
    }

    /// Room for `n` facts more of about `n_args` arguments in all, ahead of a load, so that it grows nothing.
    pub fn reserve(&mut self, n: usize, n_args: usize) {
        self.facts.reserve(n, n_args);
        self.wit_head.own.reserve(n);
    }

    /// `put` for a fact the caller knows is new: a kept image holds each key once, so nothing looks the key up, and
    /// the caller bumps the version once, after the load.
    pub fn put_kept(&mut self, h: &Heap, rel: Sym, persp: Sym, args: &[Term], flags: u8, ground: bool) -> FactId {
        let tup = self.facts.tups.intern(h, args, !self.unordered);
        let id = self.facts.len() as FactId;
        self.facts.push(FactRec::new(rel, persp, tup, flags));
        self.wit_head.push(EMPTY);
        self.n_live += 1;
        if let Some(a) = self.arrivals.as_mut() {
            a.push(id);
        }
        if let Some(b) = self.born.as_mut() {
            b.push(id);
        }
        self.tap.touch(id, rel, persp, false);
        let run = self.run_mut(rel, persp);
        run.arrived.to_mut().push(id);
        if !ground {
            run.loose.push(id);
        } else if run.by_pat.is_some() {
            run.staged.push(id);
        }
        id
    }

    fn run_mut(&mut self, rel: Sym, persp: Sym) -> &mut KeyRun {
        let v = self.idx.entry(rel);
        if let Some(i) = v.iter().position(|(p, _)| *p == persp) {
            return &mut v[i].1;
        }
        v.push((persp, KeyRun::default()));
        let n = v.len() - 1;
        &mut v[n].1
    }

    /// The record for this key, ALIVE OR DEAD. There is at most one, because a
    /// removal marks the record and never drops its slot and `add` revives what
    /// it finds — so `(rel, persp, args)` and `FactId` are in bijection, which
    /// is the property the JS kernel's string key has and this port did not.
    fn find_rec(&self, rel: Sym, persp: Sym, args: &[Term]) -> Option<FactId> {
        let t = self.facts.tups.find(args, tup_hash(args))?;
        self.facts.of_tup(t, rel, persp)
    }

    fn find(&self, rel: Sym, persp: Sym, args: &[Term]) -> Option<FactId> {
        self.find_rec(rel, persp, args).filter(|&i| self.alive(i))
    }

    /// The ids of this store's base and of its own layer: every id but those of the stretches it reads.
    pub(crate) fn ids_here(&self) -> std::iter::Chain<Range<FactId>, Range<FactId>> {
        let (mark, len) = (self.facts.recs.mark as FactId, self.facts.len() as FactId);
        (0..mark).chain(mark..len)
    }

    /// Those of them from `from` on.
    fn ids_from(&self, from: FactId) -> std::iter::Chain<Range<FactId>, Range<FactId>> {
        let (mark, len) = (self.facts.recs.mark as FactId, self.facts.len() as FactId);
        (from.min(mark)..mark).chain(mark.max(from)..len)
    }

    /// Whether the id is this store's own or its base's, not a stretch's.
    #[inline]
    pub fn here(&self, _id: FactId) -> bool {
        true
    }

    #[inline]
    fn head(&self, id: FactId) -> u32 {
        if self.here(id) {
            self.wit_head[id as usize]
        } else {
            self.far_heads.get(&id).copied().unwrap_or(EMPTY)
        }
    }

    #[inline]
    fn set_head(&mut self, id: FactId, c: u32) {
        if self.here(id) {
            self.wit_head[id as usize] = c;
        } else {
            self.far_heads.insert(id, c);
        }
    }

    pub fn get(&self, rel: Sym, persp: Sym, args: &[Term]) -> Option<FactId> {
        self.find(rel, persp, args)
    }
    /// The record of a key, live or dead: a subsumptive value dominated this
    /// evaluation stays dominated when it is concluded again.
    pub fn get_any(&self, rel: Sym, persp: Sym, args: &[Term]) -> Option<FactId> {
        self.find_rec(rel, persp, args)
    }
    pub fn has(&self, rel: Sym, persp: Sym, args: &[Term]) -> bool {
        self.find(rel, persp, args).is_some()
    }

    /// `Store.add` (src/store.ts:346). Returns true when the fact was new; a
    /// base assertion still wins over an earlier derived copy.
    ///
    /// A key whose record is present but DEAD is revived rather than appended
    /// again — see the module note. `remove_many` has already cleared the
    /// record's firing chain and purged it from every run vector, so the revival
    /// is exactly the fresh-record path with the record supplied.
    pub fn add(&mut self, h: &Heap, rel: Sym, persp: Sym, args: &[Term], flags: u8) -> bool {
        self.put(h, rel, persp, args, flags).1
    }

    /// `add`, and the fact's id whether it was new or not.
    pub fn put(&mut self, h: &Heap, rel: Sym, persp: Sym, args: &[Term], flags: u8) -> (FactId, bool) {
        let mut revived = false;
        let id = match self.find_rec(rel, persp, args) {
            Some(id) if self.alive(id) => {
                // a base fact put over a derived one is the fact a load would have made, scoped as it is: a
                // derived fact's tick scope is the derivation's
                let old = self.facts.rec(id).flags();
                if flags & F_BASE != 0 && old & F_BASE == 0 {
                    self.base_moved.insert(rel);
                    self.facts.set_flags(id, brk!("promoted_tick_scope_kept" => old | F_BASE; (old & !F_TICK) | flags));
                    // its height is a base fact's now, and what rests on it may lie lower: an addition to note
                    if let Some(a) = self.arrivals.as_mut().filter(|_| brk!("add_promoted_unnoted" => false; true)) {
                        a.push(id);
                    }
                }
                return (id, false);
            }
            Some(id) => {
                // a superseded lattice value keeps its firings as history
                // (`retire_keeping_firings`); they end when its key comes back
                self.drop_firings(id);
                if !self.unswept.is_empty() {
                    self.sweep();
                }
                self.facts.set_flags(id, flags);
                self.revived.entry(rel).or_default().push(id);
                revived = true;
                id
            }
            None => {
                let tup = self.facts.tups.intern(h, args, !self.unordered);
                let id = self.facts.len() as FactId;
                self.facts.push(FactRec::new(rel, persp, tup, flags));
                self.wit_head.push(EMPTY);
                id
            }
        };
        self.arrive(h, id, rel, persp, args, flags, revived);
        (id, true)
    }

    /// What a fact put alive keeps up: the counts, the arrivals, the version and its run.
    #[allow(clippy::too_many_arguments)]
    /// `arrive` for the new facts `came` of one relation, each with the instance `head` gives its perspective and
    /// arguments by, in their order.
    fn arrive_many<'a>(&mut self, h: &Heap, rel: Sym, flags: u8, came: &[(FactId, usize)], head: impl Fn(usize) -> (Sym, &'a [Term])) {
        self.n_live += came.len();
        if flags & F_BASE != 0 {
            self.base_moved.insert(rel);
        }
        if let Some(a) = self.arrivals.as_mut() {
            a.extend(came.iter().map(|x| x.0));
        }
        if let Some(b) = self.born.as_mut() {
            b.extend(came.iter().map(|x| x.0));
        }
        if self.tap.0.is_some() {
            for &(id, k) in came {
                self.tap.touch(id, rel, head(k).0, false);
            }
        }
        if h.name(rel) != "derived_by" || came.iter().any(|&(_, k)| !h.name(head(k).0).starts_with('$')) {
            self.bump();
        }
        let mut at = 0;
        while at < came.len() {
            let p = head(came[at].1).0;
            let end = came[at..].iter().position(|&(_, k)| head(k).0 != p).map_or(came.len(), |e| at + e);
            let run = self.run_mut(rel, p);
            let indexed = run.by_pat.is_some();
            for &(id, k) in &came[at..end] {
                run.arrived.to_mut().push(id);
                if !head(k).1.iter().all(|a| h.is_ground(*a)) {
                    run.loose.push(id);
                } else if indexed {
                    run.staged.push(id);
                }
            }
            at = end;
        }
    }

    fn arrive(&mut self, h: &Heap, id: FactId, rel: Sym, persp: Sym, args: &[Term], flags: u8, revived: bool) {
        self.n_live += 1;
        if flags & F_BASE != 0 {
            self.base_moved.insert(rel);
        }
        if let Some(a) = self.arrivals.as_mut() {
            a.push(id);
        }
        if let Some(b) = self.born.as_mut() {
            b.push(id);
        }
        self.tap.touch(id, rel, persp, false);
        // a provenance row is written when a world settles it, sooner or later; no answer reads it
        if !h.name(persp).starts_with('$') || h.name(rel) != "derived_by" {
            self.bump();
        }
        let ground = args.iter().all(|a| h.is_ground(*a));
        let run = self.run_mut(rel, persp);
        run.arrived.to_mut().push(id);
        if !ground {
            run.loose.push(id);
        } else if revived && run.by_pat.is_some() {
            // a fact put again may still be in an index (`sweep` keeps them): put where it is not
            let facts = &self.facts;
            let run = run_in(&mut self.idx, rel, persp);
            let mut sig = Vec::new();
            for ix in Rc::make_mut(run.by_pat.as_mut().unwrap()).values_mut() {
                let pos = ix.pos.clone();
                if pat_sig(h, &pos, facts.args(id), &mut sig) && !ix.holds(facts, &sig, id) {
                    ix.put(facts, &sig, id);
                }
            }
        } else if run.by_pat.is_some() {
            run.staged.push(id);
        }
    }

    /// `put` of many facts of `rel`, each its book and then `arity` arguments in `heads`, in order: the tuples and
    /// their facts looked up and told apart on threads, the new records made in order, the new tuples placed on
    /// threads. A key found dead is put alone, as `put` revives it.
    pub fn put_many(&mut self, h: &Heap, threads: usize, rel: Sym, heads: &[Term], arity: usize, flags: u8) -> Vec<(FactId, bool)> {
        use crate::engine::par;
        const PIECE: usize = 1 << 10;
        let n = heads.len() / (arity + 1);
        let head = |k: usize| (heads[k * (arity + 1)].as_atom().unwrap(), &heads[k * (arity + 1) + 1..(k + 1) * (arity + 1)]);
        // (each key's hash and the fact it finds; for a key not found, its tuple's hash, sort key and the tuple found)
        let read = par::Read((&*self, h));
        let wide = n >= 2 * PIECE;
        let mut found: Vec<(u64, Option<FactId>, u64, u64, Option<TupId>)> = Vec::with_capacity(n);
        let jobs: Vec<_> = found.spare_capacity_mut()[..n].chunks_mut(PIECE).map(std::sync::Mutex::new).collect();
        par::spread(threads, jobs.len(), wide, |c| {
            // (in groups, each step's lines asked for before the group reads them)
            const G: usize = 16;
            let (st, h) = *read.get();
            let tups = &st.facts.tups;
            let (lo, hi) = (c * PIECE, ((c + 1) * PIECE).min(n));
            let mut v = jobs[c].lock().unwrap();
            let (mut ths, mut ts) = ([0u64; G], [None; G]);
            for g in (lo..hi).step_by(G) {
                let e = (g + G).min(hi);
                for k in g..e {
                    ths[k - g] = tup_hash(head(k).1);
                    tups.ahead(ths[k - g]);
                }
                for k in g..e {
                    ts[k - g] = tups.find(head(k).1, ths[k - g]);
                    if let Some(t) = ts[k - g] {
                        st.facts.ahead_tup(t);
                    }
                }
                for k in g..e {
                    let (p, a) = head(k);
                    let (th, t) = (ths[k - g], ts[k - g]);
                    let hk = (th ^ p as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
                    v[k - lo].write(match t.and_then(|t| st.facts.of_tup(t, rel, p)) {
                        Some(id) => (hk, Some(id), 0, 0, None),
                        None => (hk, None, th, if t.is_none() && !st.unordered { args_sortkey(h, a) } else { 0 }, t),
                    });
                }
            }
        });
        drop(jobs);
        // SAFETY: every one of the n was written above.
        unsafe { found.set_len(n) };
        // (the first instance of each new key, and of each new tuple among them)
        let threads = if wide { threads } else { 1 };
        let first = firsts(threads, n, |k| found[k].1.is_none().then_some(found[k].0), |j, k| head(j) == head(k));
        let tfirst = firsts(threads, n, |k| (found[k].1.is_none() && first[k] as usize == k && found[k].4.is_none()).then_some(found[k].2), |j, k| head(j).1 == head(k).1);
        // (where no dead record is put again, what arrives is noted once for the batch, after it)
        let one = !found.iter().any(|x| x.1.is_some_and(|id| !self.alive(id)));
        if one && threads > 1 {
            return self.put_new_wide(h, threads, rel, flags, arity, &found, &first, &tfirst, head);
        }
        let mut out: Vec<(FactId, bool)> = Vec::with_capacity(n);
        let mut tup_of: Vec<TupId> = vec![0; n];
        let mut new_tups = Vec::new();
        let mut came: Vec<(FactId, usize)> = Vec::new();
        for k in 0..n {
            let (p, a) = head(k);
            let (_, id, th, sk, t) = found[k];
            out.push(match id {
                Some(id) if self.alive(id) => (id, false),
                Some(_) => self.put(h, rel, p, a, flags),
                None if first[k] as usize != k => (out[first[k] as usize].0, false),
                None => {
                    let tup = match t {
                        Some(t) => t,
                        None if tfirst[k] as usize != k => tup_of[tfirst[k] as usize],
                        None => {
                            let t = self.facts.tups.push(a, sk);
                            new_tups.push((t - self.facts.tups.t0, th));
                            t
                        }
                    };
                    tup_of[k] = tup;
                    let id = self.facts.len() as FactId;
                    self.facts.push(FactRec::new(rel, p, tup, flags));
                    self.wit_head.push(EMPTY);
                    if one {
                        came.push((id, k));
                    } else {
                        self.arrive(h, id, rel, p, a, flags, false);
                    }
                    (id, true)
                }
            });
        }
        if !came.is_empty() {
            self.arrive_many(h, rel, flags, &came, head);
        }
        self.facts.tups.top.place(threads, &new_tups);
        out
    }

    /// `put_many`'s new facts written on threads: each new fact's and new tuple's place counted by pieces, then every
    /// piece writes its own stretch of the records and the tuples; the facts take the ids they take one at a time.
    #[allow(clippy::too_many_arguments)]
    fn put_new_wide<'a>(
        &mut self,
        h: &Heap,
        threads: usize,
        rel: Sym,
        flags: u8,
        arity: usize,
        found: &[(u64, Option<FactId>, u64, u64, Option<TupId>)],
        first: &[u32],
        tfirst: &[u32],
        head: impl Fn(usize) -> (Sym, &'a [Term]) + Sync,
    ) -> Vec<(FactId, bool)> {
        use crate::engine::par;
        use std::mem::MaybeUninit;
        use std::sync::Mutex;
        const PIECE: usize = 1 << 12;
        let n = found.len();
        let pieces = n.div_ceil(PIECE);
        let new_fact = |k: usize| found[k].1.is_none() && first[k] as usize == k;
        let new_tup = |k: usize| new_fact(k) && found[k].4.is_none() && tfirst[k] as usize == k;
        // (each instance's place among the new facts and new tuples of its piece; each piece's counts and its last
        // new tuple with an order prefix)
        let mut rank: Vec<(u32, u32)> = vec![(0, 0); n];
        let ranks: Vec<_> = rank.chunks_mut(PIECE).map(Mutex::new).collect();
        let counts: Vec<(u32, u32, Option<u32>)> = par::spread(threads, pieces, true, |c| {
            let mut r = ranks[c].lock().unwrap();
            let (mut f, mut t, mut sk) = (0, 0, None);
            for (i, k) in (c * PIECE..((c + 1) * PIECE).min(n)).enumerate() {
                r[i] = (f, t);
                if new_tup(k) {
                    if found[k].3 != 0 {
                        sk = Some(t);
                    }
                    t += 1;
                }
                f += new_fact(k) as u32;
            }
            (f, t, sk)
        });
        drop(ranks);
        let mut base = Vec::with_capacity(pieces);
        let (mut nf, mut nt, mut sks_to) = (0u32, 0u32, None);
        for &(f, t, sk) in &counts {
            base.push((nf, nt));
            if let Some(s) = sk {
                sks_to = Some(nt + s + 1);
            }
            nf += f;
            nt += t;
        }
        let f0 = self.facts.len() as FactId;
        let seg = &mut self.facts.tups.top;
        let (e0, a0) = (seg.ends.len(), seg.args.len());
        let t0 = self.facts.tups.t0 + e0 as TupId;
        let (recs, next, wit) = (&mut self.facts.recs.own, &mut self.facts.next.own, &mut self.wit_head.own);
        let (ends, args) = (seg.ends.to_mut(), seg.args.to_mut());
        let sks = if sks_to.is_some() { seg.sks.to_mut() } else { &mut Vec::new() };
        crate::arena::appended(|| {
            recs.reserve(nf as usize);
            next.reserve(nf as usize);
            wit.reserve(nf as usize);
            ends.reserve(nt as usize);
            args.reserve(nt as usize * arity);
            if let Some(to) = sks_to {
                sks.resize(sks.len().max(e0 + to as usize), 0);
            }
        });
        // (each piece's stretch of every column)
        type Stretch<'s> = (&'s mut [MaybeUninit<FactRec>], &'s mut [MaybeUninit<u32>], &'s mut [MaybeUninit<Term>], &'s mut [u64], &'s mut [MaybeUninit<(FactId, bool)>]);
        let mut out: Vec<(FactId, bool)> = Vec::with_capacity(n);
        let (mut r_, mut e_, mut a_) = (&mut recs.spare_capacity_mut()[..nf as usize], &mut ends.spare_capacity_mut()[..nt as usize], &mut args.spare_capacity_mut()[..nt as usize * arity]);
        let mut s_ = if sks.len() > e0 { &mut sks[e0..] } else { &mut [][..] };
        let mut o_ = &mut out.spare_capacity_mut()[..n];
        let mut parts: Vec<Mutex<Stretch>> = Vec::with_capacity(pieces);
        for &(f, t, _) in &counts {
            let (r, rr) = std::mem::take(&mut r_).split_at_mut(f as usize);
            let (e, er) = std::mem::take(&mut e_).split_at_mut(t as usize);
            let (a, ar) = std::mem::take(&mut a_).split_at_mut(t as usize * arity);
            let (ks, ko) = ((t as usize).min(s_.len()), PIECE.min(o_.len()));
            let (sk, sr) = std::mem::take(&mut s_).split_at_mut(ks);
            let (o, or) = std::mem::take(&mut o_).split_at_mut(ko);
            (r_, e_, a_, s_, o_) = (rr, er, ar, sr, or);
            parts.push(Mutex::new((r, e, a, sk, o)));
        }
        let rank = &rank;
        let base = &base;
        let made: Vec<(Vec<(FactId, usize)>, Vec<(TupId, u64)>)> = par::spread(threads, pieces, true, |c| {
            let mut g = parts[c].lock().unwrap();
            let (recs, ends, args, sks, out) = &mut *g;
            let (mut came, mut tups) = (Vec::new(), Vec::new());
            let lo = c * PIECE;
            for k in lo..((c + 1) * PIECE).min(n) {
                let (p, a) = head(k);
                let (_, id, th, sk, t) = found[k];
                let fid = |j: usize| f0 + base[j / PIECE].0 + rank[j].0;
                let o = match id {
                    Some(id) => (id, false),
                    None if first[k] as usize != k => (fid(first[k] as usize), false),
                    None => {
                        let (rf, rt) = rank[k];
                        let tup = match t {
                            Some(t) => t,
                            None if tfirst[k] as usize != k => {
                                let j = tfirst[k] as usize;
                                t0 + base[j / PIECE].1 + rank[j].1
                            }
                            None => {
                                let r = rt as usize;
                                for (x, &v) in args[r * arity..(r + 1) * arity].iter_mut().zip(a) {
                                    x.write(v);
                                }
                                ends[r].write((a0 + (base[c].1 as usize + r + 1) * arity) as u32);
                                if sk != 0 {
                                    sks[r] = sk;
                                }
                                tups.push((e0 as TupId + base[c].1 + rt, th));
                                t0 + base[c].1 + rt
                            }
                        };
                        recs[rf as usize].write(FactRec::new(rel, p, tup, flags));
                        let id = f0 + base[c].0 + rf;
                        came.push((id, k));
                        (id, true)
                    }
                };
                out[k - lo].write(o);
            }
            (came, tups)
        });
        drop(parts);
        // SAFETY: every stretch was written whole above: a record per new fact, the arguments and end per new tuple,
        // an answer per instance.
        unsafe {
            recs.set_len(recs.len() + nf as usize);
            ends.set_len(ends.len() + nt as usize);
            args.set_len(args.len() + nt as usize * arity);
            out.set_len(n);
        }
        // (a fact is found by its tuple: the chains are linked in the order of the ids)
        let mark = self.facts.recs.mark;
        crate::arena::appended(|| {
            next.resize(next.len() + nf as usize, EMPTY);
            wit.resize(wit.len() + nf as usize, EMPTY);
            let need = (t0 + nt) as usize;
            if self.facts.by_tup.len() < need {
                let m = self.facts.by_tup.mark;
                self.facts.by_tup.own.resize(need - m, EMPTY);
            }
        });
        let nmark = self.facts.next.mark;
        for id in f0..f0 + nf {
            let t = self.facts.recs.own[id as usize - mark].tup() as usize;
            let prev = std::mem::replace(&mut self.facts.by_tup[t], id);
            self.facts.next.own[id as usize - nmark] = prev;
        }
        let (came, new_tups): (Vec<_>, Vec<_>) = made.into_iter().unzip();
        let came = came.concat();
        if !came.is_empty() {
            self.arrive_many(h, rel, flags, &came, &head);
        }
        self.facts.tups.top.place(threads, &new_tups.concat());
        out
    }

    // ------------------------------------------------------------- ordering

    /// The order the JS kernel's key strings compare in, computed rather than
    /// stored. Facts here are always from the same `(rel, persp)` group when
    /// this is used as a run comparator; the group-level part is `cmp_group`.
    pub fn cmp_args(&self, h: &Heap, a: FactId, b: FactId) -> Ordering {
        if self.unordered {
            return self.facts.recs[a as usize].tup().cmp(&self.facts.recs[b as usize].tup());
        }
        self.facts.cmp_args(h, a, b)
    }

    fn absorb(&mut self, h: &Heap, rel: Sym, persp: Sym) {
        if self.run(rel, persp).is_none_or(|r| r.arrived.is_empty() && (self.unordered || !r.by_tup)) {
            return;
        }
        let v = self.idx.get_mut(&rel).unwrap();
        let i = v.iter().position(|(p, _)| *p == persp).unwrap();
        let t_absorb = std::time::Instant::now();
        let from = v[i].1.canon.origin();
        let mut canon = v[i].1.canon.take();
        let mut fresh = v[i].1.arrived.take();
        self.absorb_calls += 1;
        self.absorb_fresh += fresh.len() as u64;
        self.absorb_canon += canon.len() as u64;
        // The records are borrowed immutably while the run is taken mutably:
        // disjoint fields, no unsafe.
        let unordered = self.unordered;
        let me = &self.facts;
        let cmp_args = |h: &Heap, a: FactId, b: FactId| if unordered { me.recs[a as usize].tup().cmp(&me.recs[b as usize].tup()) } else { me.cmp_args(h, a, b) };
        // A dead id is left in the runs until `sweep` (see `retire`), and a
        // join cell retires its old value on every widening: within one
        // fixpoint the run filled with superseded values of the same key,
        // each a long set sharing a long prefix with its neighbours, and
        // every merge searched through them. Nothing reads a dead id from a
        // run (every reader skips it) and `sweep` would drop it anyway, so
        // it is dropped here, where the run is being rewritten regardless,
        // when the run holds one: walking a run that holds none read every
        // record of a relation an edit touched.
        if self.unswept.contains(&(rel, persp)) {
            canon.retain(|&i| me.alive(i));
        }
        fresh.retain(|&i| me.alive(i));
        if !unordered && v[i].1.by_tup {
            canon.sort_by(|x, y| cmp_args(h, *x, *y));
        }
        fresh.sort_by(|x, y| cmp_args(h, *x, *y));
        if canon.is_empty() {
            canon = fresh;
        } else {
            // Each arrival's place found by binary search in what is left of
            // the run, not by walking it: a round's arrivals are few against
            // a standing run, and a walk compared every standing fact each
            // round. Ties keep the standing fact first, as the walk did.
            let mut out = Vec::with_capacity(canon.len() + fresh.len());
            let mut i0 = 0usize;
            for &f in &fresh {
                let k = i0
                    + canon[i0..].partition_point(|&c| cmp_args(h, c, f) != Ordering::Greater);
                out.extend_from_slice(&canon[i0..k]);
                out.push(f);
                i0 = k;
            }
            out.extend_from_slice(&canon[i0..]);
            canon = out;
        }
        let v = self.idx.get_mut(&rel).unwrap();
        let i = v.iter().position(|(p, _)| *p == persp).unwrap();
        v[i].1.canon = Arena::derived(canon, from);
        v[i].1.by_tup = unordered;
        self.absorb_ns += t_absorb.elapsed().as_nanos();
    }

    /// Facts of one relation in one perspective, in canonical key order.
    pub fn rel_persp(&mut self, h: &Heap, rel: Sym, persp: Sym) -> Vec<FactId> {
        self.absorb(h, rel, persp);
        self.relp_calls += 1;
        match self.idx.get(&rel).and_then(|v| {
            v.iter()
                .find(|(p, _)| *p == persp)
                .map(|(_, r)| r.canon.to_vec())
        }) {
            Some(mut c) => {
                let before = c.len();
                self.relp_cloned += before as u64;
                c.retain(|&i| self.alive(i));
                self.relp_dead += (before - c.len()) as u64;
                c
            }
            None => Vec::new(),
        }
    }

    /// Whether a live fact of `rel` stands in the book `persp`, here or in a stretch read here: `rel_persp` not empty,
    /// without the rows of the stretches gathered and sorted.
    pub fn any_in(&mut self, h: &Heap, rel: Sym, persp: Sym) -> bool {
        self.absorb(h, rel, persp);
        self.run(rel, persp).is_some_and(|r| r.canon.iter().any(|&i| self.alive(i)))
    }




    /// Whether a base fact other than `but` stands in the book `persp`, of any relation.
    /// Whether a live base fact of `rel` (in the book `persp`, or any) stands outside `but`, found without listing the
    /// relation: the first such fact ends the walk.
    pub fn base_outside(&self, rel: Sym, persp: Option<Sym>, but: &HashSet<FactId>) -> bool {
        self.idx.get(&rel).is_some_and(|v| {
            v.iter().filter(|(p, _)| persp.is_none_or(|q| q == *p)).any(|(_, r)| {
                r.canon.iter().chain(r.arrived.iter()).any(|&i| self.alive(i) && self.rec(i).base() && !but.contains(&i))
            })
        })
    }

    fn book_rels(&self, persp: Sym) -> Vec<Sym> {
        self.idx.own.iter().chain(self.idx.base.iter()).filter(|(_, ps)| ps.iter().any(|(p, _)| *p == persp)).map(|(r, _)| *r).collect()
    }

    /// Whether the book `persp` holds a live base fact outside `but`, of any relation.
    pub fn book_base_outside(&self, persp: Sym, but: &HashSet<FactId>) -> bool {
        let rels = self.book_rels(persp);
        rels.into_iter().any(|r| self.base_outside(r, Some(persp), but))
    }

    pub fn book_holds_base(&mut self, h: &Heap, persp: Sym, but: FactId) -> bool {
        let mut rels = self.book_rels(persp);
        rels.sort_unstable();
        rels.dedup();
        rels.into_iter().any(|r| self.rel_persp(h, r, persp).into_iter().any(|f| f != but && self.rec(f).base()))
    }

    pub fn perspectives_of(&self, h: &Heap, rel: Sym) -> Vec<Sym> { self.persps_sorted(h, rel) }

    fn persps_sorted(&self, h: &Heap, rel: Sym) -> Vec<Sym> {
        let mut ps: Vec<Sym> = self
            .idx
            .get(&rel)
            .map(|v| v.iter().map(|(p, _)| *p).collect())
            .unwrap_or_default();
        // `[...byP.keys()].sort()` — plain string order, not the key order.
        ps.sort_by(|a, b| cmp_js(h.name(*a), h.name(*b)));
        ps
    }

    /// Facts of one relation across perspectives (`relAll`, src/store.ts:432).
    pub fn rel_all(&mut self, h: &Heap, rel: Sym) -> Vec<FactId> {
        let mut out = Vec::new();
        for p in self.persps_sorted(h, rel) {
            out.extend(self.rel_persp(h, rel, p));
        }
        out
    }

    /// Rows held for `rel` (in one book, or all), dead ones included: the size
    /// the join planner watches to know its estimates have gone stale.
    pub fn rel_len_est(&self, rel: Sym, persp: Option<Sym>) -> usize {
        self.idx.get(&rel).map_or(0, |v| {
            v.iter().filter(|(p, _)| persp.is_none_or(|q| q == *p)).map(|(_, r)| r.canon.len() + r.arrived.len()).sum()
        })
    }

    /// What a join order needs to know of one premise: how many rows hold the
    /// premise's constants (`cpos`, `cvals`), and how many distinct values the
    /// positions a join would bind (`vpos`) take among them. Counted over the
    /// rows themselves, in one pass, without building an index (a probe
    /// pattern is a scarce slot). A sample's distinct count is not to be
    /// trusted for a column of many values, and an estimate off by a factor
    /// of ten here costs a join order ten times worse.
    pub fn probe_stats(&self, h: &Heap, rel: Sym, persp: Option<Sym>, cpos: &[usize], cvals: &[Term], vpos: &[usize]) -> (usize, usize) {
        if cpos.len() > 2 {
            let mut rows = 0usize;
            let mut seen: FxSet<u64> = FxSet::default();
            self.each_counted(rel, &mut |p, a| {
                if persp.is_some_and(|q| q != p) || !cpos.iter().zip(cvals).all(|(&p, &v)| a.get(p) == Some(&v)) {
                    return;
                }
                rows += 1;
                if !vpos.is_empty() && vpos.iter().all(|&p| a.get(p).is_some_and(|&t| h.is_ground(t))) {
                    let mut x: u64 = 0xcbf2_9ce4_8422_2325;
                    for &p in vpos {
                        x = (x ^ a[p].bits()).wrapping_mul(0x1000_0000_01b3);
                    }
                    seen.insert(x);
                }
            });
            return (rows, seen.len().clamp(1, rows.max(1)));
        }
        let at = (cvals.first().map_or(0, |t| t.bits()), cvals.get(1).map_or(0, |t| t.bits()));
        self.probe_groups(h, rel, persp, cpos, vpos).get(&at).copied().unwrap_or((0, 1))
    }

    /// `probe_stats` for every value of the constant positions `cpos` (none, one or two) at once, by the values'
    /// bits: one pass where a plan asks the same premise under many constants (`node(N, "CallExpression")`). A
    /// unit counts the stretches of the layers below it too, which it reads by key though a whole read of it does
    /// not: a planner blind to them reads them by a key that holds every file's rows (f_a_unit_planned_blind_to_its_children).
    pub fn probe_groups(&self, h: &Heap, rel: Sym, persp: Option<Sym>, cpos: &[usize], vpos: &[usize]) -> FxMap<(u64, u64), (usize, usize)> {
        let mut rows = count_groups(h, |f| self.each_own(rel, f), persp, cpos, vpos);
        for v in rows.values_mut() {
            v.1 = v.1.clamp(1, v.0.max(1));
        }
        rows
    }

    /// Every row of `rel` the planner counts, with its book and arguments: `each_counted_here` and the layers below.
    fn each_counted(&self, rel: Sym, f: &mut dyn FnMut(Sym, &[Term])) {
        self.each_own(rel, f);
    }

    /// The live rows of `rel` this store wrote itself.
    fn each_own(&self, rel: Sym, f: &mut dyn FnMut(Sym, &[Term])) {
        if let Some(groups) = self.idx.get(&rel) {
            for (p, r) in groups {
                for &k in r.canon.iter().chain(r.arrived.iter()).filter(|&&k| self.facts.alive(k)) {
                    f(*p, self.facts.args(k));
                }
            }
        }
    }


    /// What `probe_groups` counted is still so: the rows of `rel` neither grew, nor died, nor came back.
    pub fn rows_stamp(&self, rel: Sym, persp: Option<Sym>) -> (usize, u64, usize) {
        (self.rel_len_est(rel, persp), self.deaths.get(&rel).copied().unwrap_or(0), self.revived.get(&rel).map_or(0, Vec::len))
    }

    /// Every (relation, book) holding a live row, with its live rows and widest arity, in no order: the
    /// census a profile reports (`Eval::profile_text`).
    pub fn live_census(&self) -> Vec<(Sym, Sym, usize, usize, usize)> {
        let mut out = Vec::new();
        for (rel, groups) in self.idx.iter() {
            for (p, r) in groups {
                let (mut n, mut base, mut arity) = (0usize, 0usize, 0usize);
                for &k in r.canon.iter().chain(r.arrived.iter()) {
                    if self.alive(k) {
                        n += 1;
                        base += usize::from(self.rec(k).base());
                        arity = arity.max(self.facts.args(k).len());
                    }
                }
                if n > 0 {
                    out.push((*rel, *p, n, base, arity));
                }
            }
        }
        out
    }

    /// Every live row of `rel`, with its book, in no order: a scan that sorts
    /// nothing and allocates nothing (`structure::check_functions`).
    pub fn each_row(&self, rel: Sym, mut f: impl FnMut(Sym, FactId)) {
        let Some(groups) = self.idx.get(&rel) else { return };
        for (p, r) in groups {
            for &k in r.canon.iter().chain(r.arrived.iter()) {
                if self.facts.alive(k) {
                    f(*p, k);
                }
            }
        }
    }

    /// The alias `rel` is, where its rows are read from its source.
    pub fn alias_view(&self, rel: Sym) -> Option<&AliasView> {
        self.aliases.iter().find(|a| a.rel == rel)
    }

    /// THE ROWS OF AN ALIAS, each once, with its book: the live rows of its source that make one, outside the kernel's books
    /// (a book variable does not range over them), in the order the source holds them.
    pub fn alias_rows(&self, h: &Heap, a: &AliasView) -> Vec<(Sym, Vec<Term>)> {
        let mut seen: FxSet<(Sym, Vec<u64>)> = FxSet::default();
        let mut out = Vec::new();
        self.each_row(a.src, |p, id| {
            if crate::reflect::is_kernel_ledger(h, p) {
                return;
            }
            if let Some(row) = a.project(self.args(id)) {
                if seen.insert((p, row.iter().map(|t| t.bits()).collect())) {
                    out.push((p, row));
                }
            }
        });
        out
    }

    /// Every live row of `rel` as its book and arguments, an alias's read from its source.
    pub fn each_args(&self, h: &Heap, rel: Sym, mut f: impl FnMut(Sym, &[Term])) {
        match self.alias_view(rel) {
            Some(a) => {
                for (p, row) in self.alias_rows(h, a) {
                    f(p, &row);
                }
            }
            None => self.each_row(rel, |p, id| f(p, self.args(id))),
        }
    }

    pub fn rel_count(&self, rel: Sym) -> usize {
        self.idx
            .get(&rel)
            .map(|v| {
                v.iter()
                    .map(|(_, r)| {
                        r.canon.iter().filter(|&&i| self.alive(i)).count()
                            + r.arrived.iter().filter(|&&i| self.alive(i)).count()
                    })
                    .sum()
            })
            .unwrap_or(0)
    }

    // --------------------------------------------------------------- index

    pub fn indexed(&self, rel: Sym, persp: Option<Sym>) -> bool {
        let Some(v) = self.idx.get(&rel) else {
            return false;
        };
        if let Some(p) = persp {
            return match v.iter().find(|(q, _)| *q == p) {
                Some((_, r)) => {
                    r.by_pat.is_some() || r.canon.len() + r.arrived.len() >= MIN_INDEXED
                }
                None => false,
            };
        }
        let mut n = 0;
        for (_, r) in v {
            if r.by_pat.is_some() {
                return true;
            }
            n += r.canon.len() + r.arrived.len();
        }
        n >= MIN_INDEXED
    }

    /// The group must be merged before it is read in order (`absorb`).
    fn unabsorbed(&self, rel: Sym, persp: Sym) -> bool {
        self.run(rel, persp).is_some_and(|r| !r.arrived.is_empty() || !self.unordered && r.by_tup)
    }

    /// Every group of `rel` (`persp` None) or the one, merged, as a read of it would merge it.
    pub fn absorb_for_read(&mut self, h: &Heap, rel: Sym, persp: Option<Sym>) {
        let ps = match persp {
            Some(p) => vec![p],
            None => self.persps_sorted(h, rel),
        };
        for p in ps {
            self.absorb(h, rel, p);
        }
    }

    /// `rel_persp` from a store that is not written: None when the group must be merged first.
    pub fn rel_persp_ro(&self, rel: Sym, persp: Sym) -> Option<Vec<FactId>> {
        if self.unabsorbed(rel, persp) {
            return None;
        }
        Some(self.run(rel, persp).map_or(Vec::new(), |r| r.canon.iter().copied().filter(|&i| self.alive(i)).collect()))
    }

    /// The run of one group as `rel_persp` reads it, dead rows included, without copying it: None when it must be
    /// merged first.
    pub fn run_ro(&self, rel: Sym, persp: Sym) -> Option<&[FactId]> {
        if self.unabsorbed(rel, persp) {
            return None;
        }
        Some(self.run(rel, persp).map_or(&[][..], |r| &r.canon[..]))
    }

    pub fn books_of(&self, h: &Heap, rel: Sym) -> Vec<Sym> {
        self.persps_sorted(h, rel)
    }

    pub fn rel_all_ro(&self, h: &Heap, rel: Sym) -> Option<Vec<FactId>> {
        let mut out = Vec::new();
        for p in self.persps_sorted(h, rel) {
            out.extend(self.rel_persp_ro(rel, p)?);
        }
        Some(out)
    }

    /// `arg_matches` from a store that is not written: the outer None when it would merge a group or build an index.
    #[allow(clippy::too_many_arguments)]
    pub fn arg_matches_ro(&self, h: &Heap, rel: Sym, persp: Option<Sym>, arity: usize, pos: &[usize], vals: &[Term], limit: usize) -> Option<Option<Vec<FactId>>> {
        self.own_matches_ro(h, rel, persp, arity, pos, vals, limit)
    }

    #[allow(clippy::too_many_arguments)]
    fn own_matches_ro(&self, h: &Heap, rel: Sym, persp: Option<Sym>, arity: usize, pos: &[usize], vals: &[Term], limit: usize) -> Option<Option<Vec<FactId>>> {
        if pos.is_empty() {
            return Some(None);
        }
        if !self.idx.contains_key(&rel) {
            return Some(Some(Vec::new()));
        }
        let Some(p) = persp else {
            let mut out = Vec::new();
            for q in self.persps_sorted(h, rel) {
                match self.own_matches_ro(h, rel, Some(q), arity, pos, vals, limit.saturating_sub(out.len()))? {
                    Some(part) => out.extend(part),
                    None if limit == usize::MAX => out.extend(self.rel_persp_ro(rel, q)?),
                    None => return Some(None),
                }
            }
            return Some(Some(out));
        };
        let Some(run) = self.run(rel, p) else { return Some(Some(Vec::new())) };
        if pos.len() == arity {
            let hit = self.find(rel, p, vals);
            let mut out: Vec<FactId> = hit.into_iter().collect();
            out.extend(run.loose.iter().copied().filter(|&k| self.alive(k) && Some(k) != hit));
            return Some(Some(out));
        }
        let mut mask = 0u32;
        for &q in pos {
            if q > 30 {
                return Some(None);
            }
            mask |= 1 << q;
        }
        if self.unabsorbed(rel, p) {
            return None;
        }
        match &run.by_pat {
            None if run.canon.len() < MIN_INDEXED => Some(None),
            Some(bp) if run.staged.is_empty() && bp.contains_key(&mask) => Some(hits(&self.facts, &run.loose, &bp[&mask], vals, limit)),
            Some(bp) if bp.len() >= MAX_PATTERNS && !bp.contains_key(&mask) => match narrower(bp, mask) {
                Some(m) if run.staged.is_empty() => Some(hits(&self.facts, &run.loose, &bp[&m], &sub_vals(&bp[&m], pos, vals), limit)),
                Some(_) => None,
                None => Some(None),
            },
            _ => None,
        }
    }

    /// `argMatches` (src/store.ts:477). A candidate SUPERSET in no promised
    /// order; `None` means the store declines and the caller scans.
    pub fn arg_matches(
        &mut self,
        h: &Heap,
        rel: Sym,
        persp: Option<Sym>,
        arity: usize,
        pos: &[usize],
        vals: &[Term],
    ) -> Option<Vec<FactId>> {
        self.arg_matches_upto(h, rel, persp, arity, pos, vals, usize::MAX)
    }

    /// `arg_matches` where it answers with at most `limit` facts; None where it would answer more, without
    /// listing them.
    #[allow(clippy::too_many_arguments)]
    pub fn arg_matches_upto(&mut self, h: &Heap, rel: Sym, persp: Option<Sym>, arity: usize, pos: &[usize], vals: &[Term], limit: usize) -> Option<Vec<FactId>> {
        self.own_matches_upto(h, rel, persp, arity, pos, vals, limit)
    }

    #[allow(clippy::too_many_arguments)]
    fn own_matches_upto(
        &mut self,
        h: &Heap,
        rel: Sym,
        persp: Option<Sym>,
        arity: usize,
        pos: &[usize],
        vals: &[Term],
        limit: usize,
    ) -> Option<Vec<FactId>> {
        if pos.is_empty() {
            return None;
        }
        if !self.idx.contains_key(&rel) {
            return Some(Vec::new());
        }
        let Some(p) = persp else {
            let mut out = Vec::new();
            for q in self.persps_sorted(h, rel) {
                match self.own_matches_upto(h, rel, Some(q), arity, pos, vals, limit.saturating_sub(out.len())) {
                    Some(part) => out.extend(part),
                    None if limit == usize::MAX => out.extend(self.rel_persp(h, rel, q)),
                    None => return None,
                }
            }
            return Some(out);
        };
        if self
            .idx
            .get(&rel)
            .map(|v| !v.iter().any(|(q, _)| *q == p))
            .unwrap_or(true)
        {
            return Some(Vec::new());
        }
        if pos.len() == arity {
            let hit = self.find(rel, p, vals);
            let mut out: Vec<FactId> = hit.into_iter().collect();
            if let Some(run) = self.run(rel, p) {
                out.extend(run.loose.iter().copied().filter(|&k| self.alive(k) && Some(k) != hit));
            }
            return Some(out);
        }
        let mut mask = 0u32;
        for &q in pos {
            if q > 30 {
                return None;
            }
            mask |= 1 << q;
        }
        self.absorb(h, rel, p);
        // THE LENGTH FIRST, AND THE RUN ONLY IF IT IS GOING TO BE WALKED.
        //
        // Until 2026-09-09 this cloned the whole canonical run here, before the
        // three branches below that can return without ever looking at it — no
        // index yet and the group too small, the pattern budget spent, or the
        // index already built and only probed. Measured on 64 files of
        // eslint/lib: 7 638 626 calls cloning 369 484 155 486 fact ids between
        // them, which is 1.5 TB of memcpy and, at the machine's memory
        // bandwidth, essentially the whole 39.8 s the evaluation took. The
        // counter that exposed it is `argm_cloned`, and the reason nothing else
        // could was that one premise match is ONE step to `steps` and O(group
        // size) to the allocator: over 8 to 64 files, facts grew 15.9x, steps
        // 16.6x, and this 497.6x.
        self.argm_calls += 1;
        // Answered where the run stands when nothing needs writing, so a
        // layer probes its base's index without copying it.
        let run = self.run(rel, p).unwrap();
        match &run.by_pat {
            None if run.canon.len() < MIN_INDEXED => return None,
            Some(bp) if run.staged.is_empty() && bp.contains_key(&mask) => return hits(&self.facts, &run.loose, &bp[&mask], vals, limit),
            Some(bp) if bp.len() >= MAX_PATTERNS && !bp.contains_key(&mask) && narrower(bp, mask).is_none() => return None,
            _ => {}
        }
        let run = self.run_mut(rel, p);
        if run.by_pat.is_none() {
            run.by_pat = Some(Rc::default());
        }
        self.fold_staged(h, rel, p);
        let facts = &self.facts;
        let run = run_in(&mut self.idx, rel, p);
        let canon = &run.canon;
        if Rc::strong_count(run.by_pat.as_ref().unwrap()) > 1 {
            crate::engine::meter::walk("index_copied", canon.len() * run.by_pat.as_ref().unwrap().len());
        }
        let bp = Rc::make_mut(run.by_pat.as_mut().unwrap());
        if let Some(m) = narrower(bp, mask).filter(|_| bp.len() >= MAX_PATTERNS && !bp.contains_key(&mask)) {
            return hits(facts, &run.loose, &bp[&m], &sub_vals(&bp[&m], pos, vals), limit);
        }
        let by_val = bp.entry(mask).or_insert_with(|| {
            self.argm_cloned += canon.len() as u64;
            crate::engine::meter::walk("index_built", canon.len());
            PatIndex::build(h, facts, pos, canon)
        });
        hits(facts, &run.loose, by_val, vals, limit)
    }

    /// A QUESTION'S CANDIDATES, a superset in no order and nothing merged: the
    /// matches are sorted once they are found (`Eval::in_key_order`), so a
    /// question pays for the rows it reads, not for putting a whole relation
    /// in key order. An index of a narrower pattern serves a wider one; a
    /// group no index can serve is read whole.
    pub fn question_matches(&mut self, h: &Heap, rel: Sym, persp: Option<Sym>, arity: usize, pos: &[usize], vals: &[Term]) -> Vec<FactId> {
        let Some(groups) = self.idx.get(&rel) else { return Vec::new() };
        let ps: Vec<Sym> = match persp {
            Some(p) => vec![p],
            None => groups.iter().map(|(p, _)| *p).collect(),
        };
        let mut out = Vec::new();
        for p in ps {
            if self.run(rel, p).is_none() {
                continue;
            }
            match self.question_hits(h, rel, p, arity, pos, vals) {
                Some(part) => out.extend(part),
                None => {
                    let run = self.run(rel, p).unwrap();
                    out.extend(run.canon.iter().chain(run.arrived.iter()).copied().filter(|&k| self.alive(k)));
                }
            }
        }
        out
    }

    fn question_hits(&mut self, h: &Heap, rel: Sym, p: Sym, arity: usize, pos: &[usize], vals: &[Term]) -> Option<Vec<FactId>> {
        if pos.is_empty() || pos.iter().any(|&q| q > 30) {
            return None;
        }
        if pos.len() == arity {
            let hit = self.find(rel, p, vals);
            let run = self.run(rel, p).unwrap();
            return Some(hit.into_iter().chain(run.loose.iter().copied().filter(|&k| self.alive(k) && Some(k) != hit)).collect());
        }
        let mask = pos.iter().fold(0u32, |m, &q| m | 1 << q);
        let run = self.run(rel, p).unwrap();
        let rows = run.canon.len() + run.arrived.len();
        let have = run.by_pat.as_ref().map(|bp| narrower(bp, mask));
        let at = match have.flatten() {
            Some(m) => m,
            None if rows < MIN_INDEXED || run.by_pat.as_ref().is_some_and(|bp| bp.len() >= MAX_PATTERNS) => return None,
            None => mask,
        };
        let run = self.run_mut(rel, p);
        if run.by_pat.is_none() {
            run.by_pat = Some(Rc::default());
        }
        self.fold_staged(h, rel, p);
        let facts = &self.facts;
        let run = run_in(&mut self.idx, rel, p);
        let bp = Rc::make_mut(run.by_pat.as_mut().unwrap());
        if let std::collections::hash_map::Entry::Vacant(e) = bp.entry(at) {
            let rows: Vec<FactId> = run.canon.iter().chain(run.arrived.iter()).copied().collect();
            crate::engine::meter::walk("index_built", rows.len());
            e.insert(PatIndex::build(h, facts, pos, &rows));
        }
        let by_val = &bp[&at];
        let sub: Vec<Term> = by_val.pos.iter().map(|q| vals[pos.iter().position(|x| x == q).unwrap()]).collect();
        hits(facts, &run.loose, by_val, &sub, usize::MAX)
    }

    fn run(&self, rel: Sym, persp: Sym) -> Option<&KeyRun> {
        self.idx.get(&rel)?.iter().find(|(q, _)| *q == persp).map(|(_, r)| r)
    }

    fn fold_staged(&mut self, h: &Heap, rel: Sym, persp: Sym) {
        let facts = &self.facts;
        let run = run_in(&mut self.idx, rel, persp);
        let Some(by_pat) = run.by_pat.as_mut() else {
            return;
        };
        if run.staged.is_empty() {
            return;
        }
        let mut sig = Vec::new();
        if Rc::strong_count(by_pat) > 1 {
            crate::engine::meter::walk("index_copied", run.canon.len() * by_pat.len());
        }
        for by_val in Rc::make_mut(by_pat).values_mut() {
            let pos = by_val.pos.clone();
            for &k in &run.staged {
                if facts.alive(k) && pat_sig(h, &pos, facts.args(k), &mut sig) {
                    by_val.put(facts, &sig, k);
                }
            }
        }
        run.staged.clear();
    }

    // ------------------------------------------------------------ removals


    /// A derived fact made a lemma: given to what reads it, its proof in a world cut away.
    pub fn make_lemma(&mut self, id: FactId) {
        let r = self.facts.rec(id);
        self.base_moved.insert(r.rel);
        self.facts.add_flags(id, F_BASE);
    }

    pub fn remove_many(&mut self, ids: &[FactId]) {
        if ids.is_empty() {
            return;
        }
        for &id in ids {
            self.retire(id);
        }
        self.sweep();
    }

    /// Mark one record dead and drop its firings, leaving its id in the runs
    /// until `sweep`: every reader already skips a dead id, and a lattice cell
    /// that improves retires its old fact many times a round.
    pub fn retire(&mut self, id: FactId) {
        self.chains_cut();
        let r = self.facts.rec(id);
        if r.dead() {
            return;
        }
        if r.base() {
            self.base_moved.insert(r.rel);
        }
        self.facts.add_flags(id, F_DEAD);
        self.n_live -= 1;
        self.tap.touch(id, r.rel, r.persp, true);
        *self.deaths.entry(r.rel).or_default() += 1;
        if let Some(d) = self.died.get_mut(&r.rel) {
            d.push(id);
        }
        self.bump();
        let k = self.chain(id).count();
        self.wits_live -= k;
        self.wit_head[id as usize] = EMPTY;
        if !self.unswept.contains(&(r.rel, r.persp)) {
            self.unswept.push((r.rel, r.persp));
        }
    }

    /// Mark one record dead and KEEP its firings: a lattice value another one
    /// improved on is no answer, and it is how the value that replaced it was
    /// reached (docs/aggregates.md, "The order lattice, as built").
    pub fn retire_keeping_firings(&mut self, id: FactId) {
        let r = self.facts.rec(id);
        if r.dead() {
            return;
        }
        if r.base() {
            self.base_moved.insert(r.rel);
        }
        self.facts.add_flags(id, F_DEAD);
        self.n_live -= 1;
        self.tap.touch(id, r.rel, r.persp, true);
        *self.deaths.entry(r.rel).or_default() += 1;
        if let Some(d) = self.died.get_mut(&r.rel) {
            d.push(id);
        }
        self.bump();
        if !self.unswept.contains(&(r.rel, r.persp)) {
            self.unswept.push((r.rel, r.persp));
        }
    }

    pub fn bump(&mut self) {
        static VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        self.version = VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    }

    /// Drop every firing of a record, live or dead.
    pub fn drop_firings(&mut self, id: FactId) {
        self.chains_cut();
        let k = self.chain(id).count();
        self.wits_live -= k;
        self.wit_head[id as usize] = EMPTY;
    }

    /// Start (or restart, empty) the premise -> citing facts index.
    pub fn track_citers(&mut self, on: bool) {
        self.citers = on.then(Rc::default);
    }

    /// The premise -> citing facts index, built from the firings the store holds.
    pub fn index_citers(&mut self) {
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        let keys = self.firing_keys();
        crate::engine::meter::walk("citer_index", keys.len());
        // (counted, then placed, on threads: each column's citers then sorted, in the order one walk of the ids
        // ascending places them)
        const PIECE: usize = 1 << 14;
        let n = self.facts.len();
        let (pieces, wide) = (keys.len().div_ceil(PIECE), keys.len() > 2 * PIECE);
        let read = crate::engine::par::Read(&*self);
        let each = |c: usize, f: &mut dyn FnMut(FactId, FactId)| {
            let st = *read.get();
            for &id in &keys[c * PIECE..((c + 1) * PIECE).min(keys.len())] {
                for nd in st.chain(id) {
                    for p in st.prems_of(&nd) {
                        if let Prem::Fact(g) = p.kind() {
                            f(g, id);
                        }
                    }
                }
            }
        };
        let counts: Vec<AtomicU32> = (0..=n).map(|_| AtomicU32::new(0)).collect();
        crate::engine::par::spread(cores(), pieces, wide, |c| each(c, &mut |g, _| {
            counts[g as usize + 1].fetch_add(1, Relaxed);
        }));
        let mut offs: Vec<u32> = counts.into_iter().map(AtomicU32::into_inner).collect();
        for i in 0..n {
            offs[i + 1] += offs[i];
        }
        let at: Vec<AtomicU32> = offs[..n].iter().map(|&o| AtomicU32::new(o)).collect();
        let placed: Vec<AtomicU32> = (0..offs[n]).map(|_| AtomicU32::new(0)).collect();
        crate::engine::par::spread(cores(), pieces, wide, |c| each(c, &mut |g, id| {
            placed[at[g as usize].fetch_add(1, Relaxed) as usize].store(id, Relaxed);
        }));
        let mut ids: Vec<FactId> = placed.into_iter().map(AtomicU32::into_inner).collect();
        const CUTS: usize = 64;
        let mut cuts: Vec<std::sync::Mutex<(usize, &mut [FactId])>> = Vec::with_capacity(CUTS);
        let mut rest: &mut [FactId] = &mut ids;
        for k in 0..CUTS {
            let (g0, g1) = (n * k / CUTS, n * (k + 1) / CUTS);
            let (cut, more) = rest.split_at_mut((offs[g1] - offs[g0]) as usize);
            cuts.push(std::sync::Mutex::new((g0, cut)));
            rest = more;
        }
        crate::engine::par::spread(cores(), CUTS, wide, |k| {
            let mut c = cuts[k].lock().unwrap();
            let (g0, cut) = &mut *c;
            let base = offs[*g0];
            for g in *g0..n * (k + 1) / CUTS {
                cut[(offs[g] - base) as usize..(offs[g + 1] - base) as usize].sort_unstable();
            }
        });
        drop(cuts);
        self.citers = Some(Rc::new(Citers { offs: offs.into(), ids: ids.into(), more: HashMap::new(), more_was: None }));
    }

    /// Every firing's premise that names a row of a closure by its number, with the fact it supports, in the order of
    /// the facts; walked on threads.
    pub fn cited_rows(&self) -> Vec<(FactId, u32)> {
        const PIECE: usize = 1 << 14;
        let keys = self.firing_keys();
        let read = crate::engine::par::Read(self);
        crate::engine::par::spread(cores(), keys.len().div_ceil(PIECE), keys.len() > 2 * PIECE, |c| {
            let st = *read.get();
            let mut out = Vec::new();
            for &id in &keys[c * PIECE..((c + 1) * PIECE).min(keys.len())] {
                for nd in st.chain(id) {
                    for p in st.prems_of(&nd) {
                        if let Prem::VRow(k) = p.kind() {
                            if k != 0 {
                                out.push((id, k));
                            }
                        }
                    }
                }
            }
            out
        })
        .concat()
    }

    /// Drop the dead ids `retire` left in the runs. A key is revived only
    /// after this, so a revival never finds its old id still in a run.
    pub fn sweep(&mut self) {
        for (rel, persp) in std::mem::take(&mut self.unswept) {
            let v = self.idx.get_mut(&rel).unwrap();
            let i = v.iter().position(|(p, _)| *p == persp).unwrap();
            let run = &mut v[i].1;
            let from = (run.canon.origin(), run.arrived.origin());
            let dead: Vec<FactId> = run.canon.take();
            let dead2: Vec<FactId> = run.arrived.take();
            let loose: Vec<FactId> = std::mem::take(&mut run.loose);
            let staged: Vec<FactId> = std::mem::take(&mut run.staged);
            let alive: Vec<FactId> = dead
                .into_iter()
                .filter(|&i| self.facts.alive(i))
                .collect();
            let alive2: Vec<FactId> = dead2
                .into_iter()
                .filter(|&i| self.facts.alive(i))
                .collect();
            let loose: Vec<FactId> = loose
                .into_iter()
                .filter(|&i| self.facts.alive(i))
                .collect();
            let staged: Vec<FactId> = staged.into_iter().filter(|&i| self.facts.alive(i)).collect();
            // an index keeps the facts taken out, which no probe answers, while they are not most of it: it is not
            // built again, whole, for each fact a delta takes out
            let live = alive.len() + alive2.len();
            let v = self.idx.get_mut(&rel).unwrap();
            let i = v.iter().position(|(p, _)| *p == persp).unwrap();
            let run = &mut v[i].1;
            if let Some(bp) = run.by_pat.as_mut() {
                if bp.values().any(|ix| ix.entries() > 2 * live + MIN_INDEXED) {
                    Rc::make_mut(bp).retain(|_, ix| ix.entries() <= 2 * live + MIN_INDEXED);
                }
                if bp.is_empty() {
                    run.by_pat = None;
                }
            }
            run.canon = Arena::derived(alive, from.0);
            run.arrived = Arena::derived(alive2, from.1);
            run.loose = loose;
            run.staged = if run.by_pat.is_some() { staged } else { Vec::new() };
        }
    }

    /// `clearDerived` (src/store.ts): drop everything not base and not
    /// frozen, and this tick's firings on a record that stays unless the
    /// provenance row they were recorded with stays too. `row_of` reads a
    /// record as that row; without it no row stands.
    pub fn clear_derived(&mut self, row_of: Option<RowOf<'_>>) {
        if let Some(t) = self.tap.0.as_mut() {
            t.whole = true;
        }
        self.chains_cut();
        self.vlisted = false;
        let settled = self.settled;
        let drop: Vec<FactId> = self.ids_from(settled)
            .filter(|&i| {
                let r = &self.facts.rec(i);
                !r.dead() && !r.base() && !r.frozen() && !self.kept_layer.contains(&r.rel) && !self.kept_rows.contains(&i)
            })
            .collect();
        self.remove_many(&drop);
        let mut standing: HashSet<(FactId, Sym)> = HashSet::new();
        // (a row stands for a firing: where no fact above the settled ones has one, nothing asks)
        if let Some(row_of) = row_of.filter(|_| self.ids_from(settled).any(|i| self.head(i) != EMPTY)) {
            for id in self.ids_here() {
                let r = self.facts.rec(id);
                if r.dead() {
                    continue;
                }
                let Some(row) = row_of(&r, self.facts.args(id)) else { continue };
                if row.tick != self.tick {
                    continue;
                }
                if let Some(f) = self.find(row.rel, row.persp, &row.args) {
                    standing.insert((f, row.rule));
                }
            }
        }
        let tick = self.tick;
        for id in self.ids_from(settled) {
            if !self.kept_layer.is_empty() && (self.kept_layer.contains(&self.facts.rec(id as FactId).rel) || self.kept_rows.contains(&(id as FactId))) {
                continue;
            }
            self.unlink_where(id as FactId, |_, n| n.tick == tick && !standing.contains(&(id as FactId, n.rule)));
        }
        self.compact_wits();
        self.gc_cells();
        self.partial_eval = false;
    }


    pub fn advance_tick(
        &mut self,
        h: &Heap,
        staged: &[StagedHead<'_>],
        keep_frozen: Option<KeepFrozen<'_>>,
    ) {
        self.chains_cut();
        self.eval_holes.clear();
        // the rows a structure answers are derived rows of the tick that ends
        self.vlisted = false;
        // a superseded lattice value's history ends with its tick
        for id in self.ids_here() {
            if self.facts.rec(id).dead() {
                self.drop_firings(id);
            }
        }
        let mut stale: Vec<FactId> = Vec::new();
        for id in self.ids_here() {
            let r = self.facts.rec(id);
            // `rec.base || rec.scope !== 'timeless'` — the frozen layer is the
            // DERIVED TIMELESS records and nothing else.
            if r.dead() || r.base() || r.tick_scope() {
                continue;
            }
            if let Some(keep) = keep_frozen {
                if !keep(&r, self.facts.args(id)) {
                    stale.push(id);
                    continue;
                }
            }
            self.facts.add_flags(id, F_FROZEN);
        }
        let to_drop: Vec<FactId> = self.ids_here()
            .filter(|&i| {
                let r = &self.facts.rec(i);
                !r.dead() && r.tick_scope()
            })
            .collect();
        // A STAGED FACT'S PROVENANCE IS READ OUT BEFORE THE DROP AND PUT BACK
        // AFTER IT (src/store.ts:658). Removal takes the witness with the
        // fact, and a batch removal is still a removal — so the chain head and
        // its length are held here and restored below. The length is held
        // because `remove_many` decrements `wits_live` per node it walks, and
        // a count that is not put back would make `compact_wits` shrink the
        // arena to the wrong size.
        let mut held: Vec<(FactId, u32, usize)> = Vec::new();
        for s in staged {
            let Some(id) = self.find(s.rel, s.persp, s.args) else {
                continue;
            };
            if !self.facts.rec(id).tick_scope() {
                continue;
            }
            let head = self.wit_head[id as usize];
            if head == EMPTY {
                continue;
            }
            held.push((id, head, self.chain(id).count()));
        }
        self.remove_many(&to_drop);
        // A separate batch, and disjoint from the one above: nothing on the
        // frozen layer is tick-scoped, so no staged fact's witness is at risk.
        if !stale.is_empty() {
            self.remove_many(&stale);
        }
        self.tick += 1;
        self.journal.tick(self.tick);
        for s in staged {
            self.add(h, s.rel, s.persp, s.args, F_BASE | F_TICK);
        }
        // The chains go back AFTER the re-add and not before it: `add` asserts
        // that a revived record's chain is empty, which is the invariant that
        // makes revival exactly the fresh-record path. Nothing between the
        // drop and here reads these heads, so the two orders are the same
        // store and only one of them keeps the assertion honest.
        for (id, head, n) in held {
            self.wit_head[id as usize] = head;
            self.wits_live += n;
        }
        self.dirty = true;
    }

    /// Firing nodes a removal orphaned. The alternating fixpoint clears the
    /// derived layer once per round, so without this the arena would carry
    /// every round's provenance for the life of the evaluation.
    fn compact_wits(&mut self) {
        self.chains_cut();
        if self.wits.len() <= 2 * self.wits_live + 1024 {
            return;
        }
        let mut wits = Vec::with_capacity(self.wits_live);
        let mut prems = Vec::new();
        let mut heads = Vec::with_capacity(self.wit_head.len());
        self.fired.clear();
        for id in 0..self.wit_head.len() {
            let mut c = self.wit_head[id];
            let mut new_head = EMPTY;
            let mut tail = EMPTY;
            while c != EMPTY {
                let n = self.wits[c as usize];
                let at = prems.len() as u32;
                let ps = &self.prem_arena[n.prems_at as usize..(n.prems_at + n.prems_len) as usize];
                self.fired.insert(firing_hash(id as FactId, n.rule, ps));
                prems.extend_from_slice(ps);
                wits.push(WitNode {
                    prems_at: at,
                    next: EMPTY,
                    ..n
                });
                let nid = wits.len() as u32 - 1;
                if tail == EMPTY {
                    new_head = nid;
                } else {
                    wits[tail as usize].next = nid;
                }
                tail = nid;
                c = n.next;
            }
            heads.push(new_head);
        }
        self.wit_head = heads.into();
        self.wits = wits.into();
        self.prem_arena = prems.into();
    }


    // ---------------------------------------------------------- provenance

    /// Record one firing. THE SIGNATURE IS NOT STORED: a signature is
    /// `ruleId|prem|prem|...` and it is injective in `(rule, prems)`, so the
    /// dedup the JS map does by string is done here by the tuple. The spelling
    /// comes back only where it is READ — `witness_of`, which renders the
    /// candidates of a fact that has more than one (measured at 1.0 to 1.9 per
    /// fact on the JS side, src/store.ts:693).
    pub fn support(&mut self, id: FactId, w: Witness) -> bool {
        self.support_of(id, w.rule, w.tick, &w.prems)
    }

    /// `support` of a firing whose premises are a slice.
    /// `support_of` for a batch of one rule's firings, `prems` theirs `p` at a time, on threads: the firings of a
    /// fact met once on any thread, those of a fact met more than once on one thread in their order. What this
    /// leaves (`None`) is told one at a time by the caller, in order: a firing named only by the caller (`own` false)
    /// and every later one of its fact, and a fact whose chain is long, or a batch something else watches.
    pub fn support_many(&mut self, threads: usize, rule: Sym, tick: u32, ids: &[FactId], prems: &[PremRef], own: &[bool]) -> Vec<Option<bool>> {
        use crate::engine::par;
        use std::sync::Mutex;
        const PIECE: usize = 1 << 10;
        const CUTS: usize = 64;
        let n = ids.len();
        let p = prems.len().checked_div(n).unwrap_or(0);
        if self.dup_window.is_some() || self.citers.is_some() || self.vciters.is_some() || threads < 2 || n < 2 * PIECE {
            return vec![None; n];
        }
        let first = firsts(threads, n, |k| Some((ids[k] as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)), |j, k| ids[j] == ids[k]);
        let mut alone = vec![true; n];
        for k in 0..n {
            let j = first[k] as usize;
            if j != k {
                alone[k] = false;
                alone[j] = false;
            }
        }
        let ps = |k: usize| &prems[k * p..(k + 1) * p];
        let pieces = n.div_ceil(PIECE);
        // (each firing's verdict, held or to be written; where written, what it links to: the chain's head as the
        // batch began, or the firing of the same fact written before it in the batch (`AFTER` set); and whether it is
        // its fact's last)
        const AFTER: u32 = 1 << 31;
        let mut told: Vec<Option<bool>> = vec![None; n];
        let mut link: Vec<(u32, bool)> = vec![(EMPTY, true); n];
        let read = par::Read(&*self);
        let shared = Shared((told.as_mut_ptr(), link.as_mut_ptr()));
        // (a chain as the batch began: its head, its length up to SHORT_CHAIN and whether it holds this firing)
        let walk = |st: &Store, k: usize| {
            let head = st.head(ids[k]);
            let (mut len, mut held) = (0, false);
            for nd in st.nodes_from(head).take(SHORT_CHAIN) {
                len += 1;
                held |= nd.rule == rule && nd.prems_len as usize == p && st.prems_of(&nd) == ps(k);
            }
            (head, len, held)
        };
        let by: Vec<Vec<Vec<u32>>> = par::spread(threads, pieces, true, |c| {
            let st = *read.get();
            let mut by = vec![Vec::new(); CUTS];
            for k in c * PIECE..((c + 1) * PIECE).min(n) {
                if !alone[k] {
                    by[(ids[k] as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) as usize >> 58].push(k as u32);
                    continue;
                }
                if !own[k] || !st.here(ids[k]) {
                    continue;
                }
                let (head, len, held) = walk(st, k);
                // SAFETY: firing k is told by this piece alone.
                unsafe { shared.put(k, if held { Some(false) } else { (len < SHORT_CHAIN).then_some(true) }, (head, true)) };
            }
            by
        });
        par::spread(threads, CUTS, true, |c| {
            let st = *read.get();
            // (each fact's firings written so far in the batch, and whether one was left to the caller)
            let mut seen: FxMap<FactId, (Vec<u32>, bool)> = FxMap::default();
            for &k in by.iter().flat_map(|b| &b[c]) {
                let k = k as usize;
                let e = seen.entry(ids[k]).or_default();
                if e.1 || !own[k] || !st.here(ids[k]) {
                    e.1 = true;
                    continue;
                }
                let (head, len, held) = walk(st, k);
                let held = held || e.0.iter().any(|&j| ps(j as usize) == ps(k));
                let v = if held {
                    Some(false)
                } else if len + e.0.len() < SHORT_CHAIN {
                    Some(true)
                } else {
                    e.1 = true;
                    None
                };
                let to = e.0.last().map_or(head, |&j| AFTER | j);
                if v == Some(true) {
                    if let Some(&j) = e.0.last() {
                        // SAFETY: firings j and k are of one fact, told by this cut alone.
                        unsafe { shared.last(j as usize, false) };
                    }
                    e.0.push(k as u32);
                }
                // SAFETY: as above.
                unsafe { shared.put(k, v, (to, true)) };
            }
        });
        // (the firings written counted by pieces: each one's place among them)
        let mut rank = vec![0u32; n];
        let jobs: Vec<_> = rank.chunks_mut(PIECE).map(Mutex::new).collect();
        let counts: Vec<u32> = par::spread(threads, pieces, true, |c| {
            let mut r = jobs[c].lock().unwrap();
            let mut m = 0;
            for (i, k) in (c * PIECE..((c + 1) * PIECE).min(n)).enumerate() {
                r[i] = m;
                m += (told[k] == Some(true)) as u32;
            }
            m
        });
        drop(jobs);
        let total: u32 = counts.iter().sum();
        if total == 0 {
            return told;
        }
        let mut base = Vec::with_capacity(pieces);
        let mut b = 0;
        for &m in &counts {
            base.push(b);
            b += m;
        }
        let (w0, a0) = (self.wits.len() as u32, self.prem_arena.len());
        let at = |k: usize| w0 + base[k / PIECE] + rank[k];
        let (wits, arena) = (&mut self.wits.own, &mut self.prem_arena.own);
        crate::arena::appended(|| {
            wits.reserve(total as usize);
            arena.reserve(total as usize * p);
        });
        let (mut w_, mut a_) = (&mut wits.spare_capacity_mut()[..total as usize], &mut arena.spare_capacity_mut()[..total as usize * p]);
        let mut parts = Vec::with_capacity(pieces);
        for &m in &counts {
            let (w, wr) = std::mem::take(&mut w_).split_at_mut(m as usize);
            let (a, ar) = std::mem::take(&mut a_).split_at_mut(m as usize * p);
            (w_, a_) = (wr, ar);
            parts.push(Mutex::new((w, a)));
        }
        let (told_, link_) = (&told, &link);
        let heads: Vec<Vec<(FactId, u32)>> = par::spread(threads, pieces, true, |c| {
            let mut g = parts[c].lock().unwrap();
            let (w, a) = &mut *g;
            let mut heads = Vec::new();
            for k in c * PIECE..((c + 1) * PIECE).min(n) {
                if told_[k] != Some(true) {
                    continue;
                }
                let r = rank[k] as usize;
                for (x, &y) in a[r * p..(r + 1) * p].iter_mut().zip(ps(k)) {
                    x.write(y);
                }
                let (to, last) = link_[k];
                let next = if to != EMPTY && to & AFTER != 0 { at((to & !AFTER) as usize) } else { to };
                w[r].write(WitNode { rule, tick, prems_at: (a0 + (base[c] as usize + r) * p) as u32, prems_len: p as u32, next });
                if last {
                    heads.push((ids[k], at(k)));
                }
            }
            heads
        });
        drop(parts);
        // SAFETY: each piece wrote its count of firings and their premises whole.
        unsafe {
            wits.set_len(wits.len() + total as usize);
            arena.set_len(arena.len() + total as usize * p);
        }
        for (id, c) in heads.into_iter().flatten() {
            self.set_head(id, c);
        }
        self.wits_live += total as usize;
        told
    }

    pub fn support_of(&mut self, id: FactId, rule: Sym, tick: u32, prems: &[PremRef]) -> bool {
        // (the firing's hash only where a chain is met: a fact's first firing needs none)
        let h = || firing_hash(id, rule, prems);
        let head = self.head(id);
        // (a short chain is walked; `fired` holds the firings of the facts fired more than a walk takes, put in as the
        // chain grows past it)
        let same = |s: &Self, n: &WitNode| n.rule == rule && n.prems_len as usize == prems.len() && s.prems_of(n) == prems;
        let short = self.nodes_from(head).take(SHORT_CHAIN + 1).count();
        let c = if short <= SHORT_CHAIN {
            if self.nodes_from(head).any(|n| same(self, &n)) {
                return false;
            }
            if short == SHORT_CHAIN {
                let hs: Vec<u64> = self.nodes_from(head).map(|n| firing_hash(id, n.rule, self.prems_of(&n))).collect();
                for x in hs {
                    self.fired.insert(x);
                }
                self.fired.insert(h());
            }
            EMPTY
        } else if self.fired.insert(h()) {
            EMPTY
        } else if let Some(d) = &self.dup_window {
            if let Some(&(f, at)) = d.nodes.get(&h()) {
                let n = self.wits[at as usize];
                if f == id && n.rule == rule && self.prems_of(&n) == prems {
                    return false;
                }
            }
            if d.begun.contains(&id) { EMPTY } else { head }
        } else {
            head
        };
        if self.nodes_from(c).any(|n| n.rule == rule && n.prems_len as usize == prems.len() && self.prems_of(&n) == prems) {
            return false;
        }
        if let Some(ix) = self.citers.as_mut().map(Rc::make_mut).filter(|_| brk!("citers_unkept" => false; true)) {
            for p in prems {
                if let Prem::Fact(g) = p.kind() {
                    ix.more.entry(g).or_default().push(id);
                }
            }
        }
        if self.vciters.is_some() && brk!("vciters_unkept" => false; true) {
            for p in prems {
                let Prem::VRow(k) = p.kind() else { continue };
                match self.vrow_of.get(&k) {
                    Some((_, _, _, d)) => Rc::make_mut(self.vciters.as_mut().unwrap()).put(d.bits(), id, k),
                    None => {
                        self.vciters = None;
                        break;
                    }
                }
            }
        }
        let at = self.prem_arena.len() as u32;
        crate::arena::appended(|| self.prem_arena.extend_from_slice(prems));
        let node = WitNode {
            rule,
            tick,
            prems_at: at,
            prems_len: prems.len() as u32,
            next: head,
        };
        crate::arena::appended(|| self.wits.push(node));
        self.set_head(id, self.wits.len() as u32 - 1);
        self.wits_live += 1;
        if let Some(d) = self.dup_window.as_mut() {
            if head == EMPTY {
                d.begun.insert(id);
            }
            if let Some((f, _)) = d.nodes.insert(h(), (id, self.wits.len() as u32 - 1)) {
                d.begun.remove(&f);
                d.begun.remove(&id);
            }
        }
        true
    }

    /// Open the window of `support`; false if one is open already.
    pub fn open_dup_window(&mut self) -> bool {
        self.dup_window.is_none() && {
            self.dup_window = Some(DupWindow::default());
            true
        }
    }

    pub fn close_dup_window(&mut self) {
        self.dup_window = None;
    }

    /// Put the chain of `id` in the window, opened if a change of a chain closed it, so that a firing of it found
    /// again is told by its hash, not by a walk of the chain: a fact derived again with many firings would walk it
    /// once for each.
    pub fn window_chain(&mut self, id: FactId) {
        let mut c = self.head(id);
        let d = self.dup_window.get_or_insert_with(DupWindow::default);
        if d.begun.contains(&id) {
            return;
        }
        let mut whole = true;
        while c != EMPTY {
            let n = self.wits[c as usize];
            let h = firing_hash(id, n.rule, &self.prem_arena[n.prems_at as usize..(n.prems_at + n.prems_len) as usize]);
            if let Some((f, _)) = d.nodes.insert(h, (id, c)) {
                d.begun.remove(&f);
                whole = false;
            }
            c = n.next;
        }
        if whole {
            d.begun.insert(id);
        }
    }

    fn chains_cut(&mut self) {
        self.dup_window = None;
    }

    /// Remove every firing that cites one of `gone`, on a live fact or on a
    /// superseded lattice value's history. Returns each fact that lost one,
    /// with the removed firings' rules, whether any firing is left, and the
    /// least of `gone` a removed firing cited. With the citer index
    /// (`track_citers`) only the citing facts are visited.
    pub fn drop_firings_citing(&mut self, gone: &HashSet<FactId>) -> Vec<(FactId, Vec<Sym>, bool, FactId)> {
        self.chains_cut();
        let ids: Vec<FactId> = match &self.citers {
            Some(ix) => {
                let mut v: Vec<FactId> = gone.iter().flat_map(|g| ix.of(*g)).copied().collect();
                v.sort_unstable();
                v.dedup();
                v
            }
            None => self.ids_here().collect(),
        };
        let mut out = Vec::new();
        for id in ids {
            let removed = self.unlink_where(id, |s, n| {
                s.prems_of(n).iter().any(|p| matches!(p.kind(), Prem::Fact(f) if gone.contains(&f)))
            });
            if removed.is_empty() {
                continue;
            }
            let cited = removed.iter().flat_map(|n| self.prems_of(n)).filter_map(|p| match p.kind() {
                Prem::Fact(f) if gone.contains(&f) => Some(f),
                _ => None,
            }).min().unwrap_or(FactId::MAX);
            out.push((id, removed.iter().map(|n| n.rule).collect(), self.wit_head[id as usize] != EMPTY, cited));
        }
        out
    }

    /// Is the citer index kept (`track_citers`, `index_citers`)?
    pub fn has_citers(&self) -> bool {
        self.citers.is_some()
    }

    /// The facts the citer index says cite `of`: a superset (a firing withdrawn since stays listed).
    pub fn citers_one(&self, of: FactId) -> Vec<FactId> {
        self.citers.as_ref().map(|ix| ix.of(of).copied().collect()).unwrap_or_default()
    }

    /// Does a firing of `id` cite `p`? Walked in place: a fact with a long chain is asked once for each premise gone.
    pub fn cites(&self, id: FactId, p: PremRef) -> bool {
        self.chain(id).any(|n| self.prems_of(&n).contains(&p))
    }

    /// The facts with a firing that cites one of `of`, from the citer index.
    pub fn citers_of(&self, of: &HashSet<FactId>) -> Vec<FactId> {
        let Some(ix) = &self.citers else { return Vec::new() };
        let mut v: Vec<FactId> = of.iter().flat_map(|g| ix.of(*g)).copied().collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Does some firing of `id` cite none of `stale`?
    pub fn fired_without(&self, id: FactId, stale: &HashSet<FactId>) -> bool {
        self.chain(id).any(|n| !self.prems_of(&n).iter().any(|p| matches!(p.kind(), Prem::Fact(f) if stale.contains(&f))))
    }

    /// Drop the firings of `id` that cite one of `stale`; their rules.
    pub fn drop_firings_of_citing(&mut self, id: FactId, stale: &HashSet<FactId>) -> Vec<Sym> {
        self.chains_cut();
        self.unlink_where(id, |s, n| s.prems_of(n).iter().any(|p| matches!(p.kind(), Prem::Fact(f) if stale.contains(&f))))
            .into_iter()
            .map(|n| n.rule)
            .collect()
    }

    /// The premises of the oldest firing of a record still held: the one it
    /// was first concluded by, unless that one was removed.
    pub fn first_firing(&self, id: FactId) -> Option<Vec<PremRef>> {
        self.chain(id).last().map(|n| self.prems_of(&n).to_vec())
    }

    /// Every firing of `id`: its tick and its premises.
    pub fn firings(&self, id: FactId) -> Vec<(Sym, u32, Vec<PremRef>)> {
        self.views(id).into_iter().map(|v| (v.rule, v.tick, v.prems.to_vec())).collect()
    }

    /// Every firing of `id`.
    fn views(&self, id: FactId) -> Vec<WitView<'_>> {
        fn view(s: &Store, n: WitNode) -> WitView<'_> {
            WitView { rule: n.rule, tick: n.tick, prems: s.prems_of(&n), src: s }
        }
        self.chain(id).map(|n| view(self, n)).collect()
    }

    /// Remove one firing, named by its rule and premises. True if it was there.
    pub fn remove_firing(&mut self, id: FactId, rule: Sym, prems: &[PremRef]) -> bool {
        self.chains_cut();
        let mut hit = false;
        let removed = self.unlink_where(id, |s, n| {
            let m = !hit && n.rule == rule && s.prems_of(n) == prems;
            hit |= m;
            m
        });
        !removed.is_empty()
    }

    /// The rule of every firing of `id`, one per firing.
    pub fn firing_rules(&self, id: FactId) -> Vec<Sym> {
        self.chain(id).map(|n| n.rule).collect()
    }

    /// Does any firing of `id` come from `rule`?
    pub fn fired_by(&self, id: FactId, rule: Sym) -> bool {
        self.chain(id).any(|n| n.rule == rule)
    }

    pub fn support_count(&self, id: FactId) -> usize {
        self.chain(id).count()
    }

    /// The records the store still holds that are NOT live: removed, or
    /// carried out of a tick by the boundary. They are in no answer and in no
    /// canonical state, and a WITNESS may still name one — which is why a
    /// snapshot has to carry them (`crate::seed`).
    /// Record what the evaluation standing at the current tick ran under. A
    /// later evaluation of the same tick REPLACES it: the last one is the one
    /// that produced the state a replay has to reproduce.
    pub fn note_eval(&mut self, budget: i64, steps: i64, partial: bool) {
        self.eval_log.insert(self.tick, EvalRecord { budget, steps, partial });
    }

    pub fn eval_of(&self, tick: u32) -> Option<EvalRecord> {
        self.eval_log.get(&tick).copied()
    }

    pub fn dead_ids(&self) -> Vec<FactId> {
        self.ids_here()
            .filter(|id| !self.alive(*id) && self.wit_head.get(*id as usize).is_some())
            .collect()
    }

    /// Every live fact, in id order. `canonical_state` walks the same range
    /// inline; this is that walk for the readers who want the facts and not
    /// the rendering.
    pub fn live_ids(&self) -> Vec<FactId> {
        self.ids_here().filter(|id| self.alive(*id)).collect()
    }

    pub fn firing_keys(&self) -> Vec<FactId> {
        self.ids_here()
            .filter(|&i| self.wit_head[i as usize] != EMPTY)
            .collect()
    }

    #[inline]
    fn prems_of(&self, n: &WitNode) -> &[PremRef] {
        &self.prem_arena[n.prems_at as usize..(n.prems_at + n.prems_len) as usize]
    }

    #[inline]
    fn nodes_from(&self, c: u32) -> impl Iterator<Item = WitNode> + '_ {
        let mut c = c;
        std::iter::from_fn(move || {
            (c != EMPTY).then(|| {
                let n = self.wits[c as usize];
                c = n.next;
                n
            })
        })
    }

    /// The firings of `id`, head first.
    #[inline]
    fn chain(&self, id: FactId) -> impl Iterator<Item = WitNode> + '_ {
        self.nodes_from(self.head(id))
    }

    /// Unlink the firings of `id` that `dies` names, in place; returns them in list order.
    #[inline]
    fn unlink_where(&mut self, id: FactId, mut dies: impl FnMut(&Self, &WitNode) -> bool) -> Vec<WitNode> {
        let mut out = Vec::new();
        let mut prev = EMPTY;
        let mut c = self.head(id);
        while c != EMPTY {
            let n = self.wits[c as usize];
            if dies(&*self, &n) {
                if prev == EMPTY {
                    self.set_head(id, n.next);
                } else {
                    self.wits[prev as usize].next = n.next;
                }
                self.wits_live -= 1;
                out.push(n);
            } else {
                prev = c;
            }
            c = n.next;
        }
        out
    }

    #[inline]
    fn view_of(&self, n: &WitNode) -> WitView<'_> {
        WitView { rule: n.rule, tick: n.tick, prems: self.prems_of(n), src: self }
    }

    #[inline]
    fn view(&self, c: u32) -> WitView<'_> {
        self.view_of(&self.wits[c as usize])
    }

    /// `witnessOf` (src/store.ts): the firing of LEAST DERIVATION HEIGHT, ties
    /// broken by the least signature. A firing's height is 1 + its highest
    /// premise's (`heights`), so a firing that rests on its own fact is always
    /// higher than a direct one and the shown proof is acyclic and shortest.
    /// `memo` carries the heights between calls: a caller that asks for many
    /// facts shares one.
    pub fn witness_of(&self, h: &Heap, id: FactId, memo: &mut Heights) -> Option<WitView<'_>> {
        // (a fact of a stretch is shown as its unit proved it)
        if !self.here(id) {
            let mut vs = self.views(id);
            if vs.len() > 1 {
                let roots: Vec<FactId> = vs.iter().flat_map(|v| v.prems).filter_map(|p| if let Prem::Fact(g) = p.kind() { Some(g) } else { None }).collect();
                let _ = self.heights(&roots, memo);
                let mut rank = |v: &WitView<'_>| {
                    let mut sig = String::new();
                    self.write_sig(h, v, &mut sig);
                    (v.prems.iter().fold(0u32, |a, p| a.max(self.prem_height(self, p, memo))), sig)
                };
                let mut ranked: Vec<((u32, String), WitView<'_>)> = vs.into_iter().map(|v| (rank(&v), v)).collect();
                ranked.sort_by(|a, b| a.0 .0.cmp(&b.0 .0).then_with(|| cmp_js(&a.0 .1, &b.0 .1)));
                vs = ranked.into_iter().map(|x| x.1).collect();
            }
            return vs.into_iter().next();
        }
        let head = *self.wit_head.get(id as usize)?;
        if head == EMPTY {
            return None;
        }
        if self.wits[head as usize].next == EMPTY {
            return Some(self.view(head));
        }
        brk!("witness_by_signature" => Some(self.view(self.least_signature(h, head))); Some(self.view(self.ranked_firings(h, id, memo)[0].1)))
    }

    #[cfg_attr(not(feature = "breaks"), allow(dead_code))]
    fn least_signature(&self, h: &Heap, head: u32) -> u32 {
        let mut best = head;
        let mut bs = String::new();
        self.write_sig(h, &self.view(head), &mut bs);
        let mut c = self.wits[head as usize].next;
        while c != EMPTY {
            let mut s = String::new();
            self.write_sig(h, &self.view(c), &mut s);
            if cmp_js(&s, &bs) == Ordering::Less {
                bs = s;
                best = c;
            }
            c = self.wits[c as usize].next;
        }
        best
    }

    /// Every firing of `id` as `(height, node)`, in the order `why` shows
    /// them: least height first, then signature. A premise whose height never
    /// became final (a derivation resting only on itself) is the top.
    fn ranked_firings(&self, h: &Heap, id: FactId, memo: &mut Heights) -> Vec<(u32, u32)> {
        let mut nodes = Vec::new();
        let mut roots = Vec::new();
        let mut c = self.head(id);
        while c != EMPTY {
            nodes.push(c);
            for p in self.view(c).prems {
                if let Prem::Fact(g) = p.kind() {
                    roots.push(g);
                }
            }
            c = self.wits[c as usize].next;
        }
        let _ = self.heights(&roots, memo);
        let mut ranked: Vec<(u32, String, u32)> = nodes
            .into_iter()
            .map(|n| {
                let mut hgt = 0u32;
                for p in self.view(n).prems {
                    hgt = hgt.max(self.prem_height(self, p, memo));
                }
                let mut sig = String::new();
                self.write_sig(h, &self.view(n), &mut sig);
                (hgt + 1, sig, n)
            })
            .collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| cmp_js(&a.1, &b.1)));
        ranked.into_iter().map(|(hgt, _, n)| (hgt, n)).collect()
    }

    /// Every firing of `id` in the order `witness_of` ranks them, the one it
    /// returns first.
    pub fn firings_ranked(&self, h: &Heap, id: FactId, memo: &mut Heights) -> Vec<(Sym, u32, Vec<PremRef>)> {
        if !self.here(id) {
            // (read where they were written: a firing's rows are named by its store's keys)
            let fs = self.views(id).into_iter().map(|v| ((v.rule, v.tick, v.prems.to_vec()), v.src)).collect();
            return self.rank(h, fs, memo);
        }
        if self.wit_head.get(id as usize).is_none_or(|c| *c == EMPTY) {
            return Vec::new();
        }
        self.ranked_firings(h, id, memo)
            .into_iter()
            .map(|(_, n)| {
                let v = self.view(n);
                (v.rule, v.tick, v.prems.to_vec())
            })
            .collect()
    }

    /// Firings found by the caller (not held here) in the order `witness_of`
    /// ranks the held ones: least height, then signature.
    pub fn rank_firings(&self, h: &Heap, fs: Vec<(Sym, u32, Vec<PremRef>)>, memo: &mut Heights) -> Vec<(Sym, u32, Vec<PremRef>)> {
        self.rank(h, fs.into_iter().map(|f| (f, self)).collect(), memo)
    }

    /// `rank_firings` of firings each with the store that wrote it.
    fn rank(&self, h: &Heap, fs: Vec<((Sym, u32, Vec<PremRef>), &Store)>, memo: &mut Heights) -> Vec<(Sym, u32, Vec<PremRef>)> {
        let roots: Vec<FactId> = fs.iter().flat_map(|f| f.0 .2.iter()).filter_map(|p| if let Prem::Fact(g) = p.kind() { Some(g) } else { None }).collect();
        let _ = self.heights(&roots, memo);
        let mut ranked: Vec<(u32, String, (Sym, u32, Vec<PremRef>))> = fs
            .into_iter()
            .map(|(f, src)| {
                let hgt = f.2.iter().fold(0u32, |a, p| a.max(self.prem_height(src, p, memo)));
                let mut sig = String::new();
                self.write_sig(h, &WitView { rule: f.0, tick: f.1, prems: &f.2, src }, &mut sig);
                (hgt + 1, sig, f)
            })
            .collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| cmp_js(&a.1, &b.1)));
        ranked.into_iter().map(|x| x.2).collect()
    }

    /// `sigOf` (src/engine.ts) plus the rule id, spelled the way the JS kernel
    /// spells it. Rendered on demand and dropped.
    /// Every firing recorded for a fact, with its signature — what
    /// `Store.firings` is a map of on the reference side. `witness_of` picks
    /// ONE of these; a snapshot carries them all, because which one a store
    /// would pick back is a property of the store and not of the world.
    /// The witnesses of `id`, in the order its chain holds them.
    pub fn witnesses(&self, id: FactId) -> Vec<WitView<'_>> {
        self.nodes_from(self.wit_head.get(id as usize).copied().unwrap_or(EMPTY)).map(|n| self.view_of(&n)).collect()
    }

    pub fn supports_of(&self, h: &Heap, id: FactId) -> Vec<(String, Sym, u32, Vec<PremRef>)> {
        let mut out = Vec::new();
        let Some(&head) = self.wit_head.get(id as usize) else { return out };
        for n in self.nodes_from(head) {
            let v = self.view_of(&n);
            let mut sig = String::new();
            self.write_sig(h, &v, &mut sig);
            out.push((sig, v.rule, v.tick, v.prems.to_vec()));
        }
        out
    }

    /// The name of the premise at `i` of a firing of `rule`: a lazy one's said from the facts its rule matched, as
    /// the firing would have spelled it (`rel[book](args)`, `l op r`).
    pub fn write_prem_name(&self, h: &Heap, rule: Sym, prems: &[PremRef], i: usize, out: &mut String) {
        let k = match prems[i].kind() {
            Prem::Neg(k) | Prem::Bi(k) | Prem::VRow(k) => k,
            _ => unreachable!("a premise with a name"),
        };
        if let Prem::VRow(k) = prems[i].kind() {
            out.push_str(&self.vrow_of.spelled(h, k));
            return;
        }
        if k != LAZY {
            out.push_str(h.name(k));
            return;
        }
        let lazy = self.lazy.as_ref().expect("a lazy premise read without its rules");
        let r = &lazy.rules[&rule];
        let n = r.said.iter().find(|n| n.0 == i).expect("a lazy premise at a position its rule does not say");
        let mut sb: Subst = Vec::new();
        for &k in n.2.iter() {
            let (at, persp, args) = &r.pos[k];
            // (a premise read from a fact, or from a row of a closure: its book and its two ends)
            let (book, vals) = match prems[*at].kind() {
                Prem::Fact(f) => (self.rec(f).persp, self.args(f).to_vec()),
                Prem::VRow(x) => {
                    let (_, book, a, d) = self.vrow_of.get(&x).expect("a lazy premise read from a row no table names");
                    (book, vec![a, d])
                }
                _ => unreachable!("a lazy premise read from a premise not a fact"),
            };
            let ok = crate::term::unify_into(h, *persp, Term::atom(book), &mut sb)
                && args.iter().zip(&vals).all(|(a, b)| crate::term::unify_into(h, *a, *b, &mut sb));
            assert!(ok, "a lazy premise's premise does not match its literal");
        }
        match &n.1 {
            Said::Neg(rel, persp, args) => {
                out.push_str(h.name(*rel));
                out.push('[');
                canon_under(h, *persp, &sb, out);
                out.push_str("](");
                for (j, a) in args.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    canon_under(h, *a, &sb, out);
                }
                out.push(')');
            }
            Said::Bi(op, l, r) => {
                canon_under(h, *l, &sb, out);
                out.push(' ');
                out.push_str(h.name(*op));
                out.push(' ');
                canon_under(h, *r, &sb, out);
            }
        }
    }

    pub fn prem_name(&self, h: &Heap, rule: Sym, prems: &[PremRef], i: usize) -> String {
        let mut o = String::new();
        self.write_prem_name(h, rule, prems, i, &mut o);
        o
    }

    pub fn write_sig(&self, h: &Heap, w: &WitView<'_>, out: &mut String) {
        out.push_str(h.name(w.rule));
        for (i, p) in w.prems.iter().enumerate() {
            out.push('|');
            match p.kind() {
                Prem::Fact(f) => {
                    out.push_str("fact:");
                    self.write_key(h, f, out);
                }
                Prem::Neg(_) => {
                    out.push_str("neg:");
                    self.write_prem_name(h, w.rule, w.prems, i, out);
                }
                Prem::Bi(_) => {
                    out.push_str("b:");
                    self.write_prem_name(h, w.rule, w.prems, i, out);
                }
                Prem::Cell(c) => {
                    out.push_str("cell:");
                    self.write_cell_key(h, c, out);
                }
                Prem::VRow(s) => {
                    out.push_str("fact:");
                    out.push_str(&self.vrow_of.spelled(h, s));
                }
            }
        }
    }

    /// The premises spelled and sorted: order never depends on the planner's choice.
    fn sorted_prems(&self, h: &Heap, ps: &[PremRef]) -> Vec<String> {
        self.sorted_firing_prems(h, LAZY, ps)
    }

    /// A firing's premises of `rule` spelled and sorted.
    pub fn sorted_firing_prems(&self, h: &Heap, rule: Sym, ps: &[PremRef]) -> Vec<String> {
        let mut t: Vec<String> = (0..ps.len()).map(|i| self.firing_prem_text(h, rule, ps, i)).collect();
        t.sort_by(|a, b| cmp_js(a, b));
        t
    }

    /// A premise of a firing of `rule` as `canonical_state` spells it in a witness line.
    pub fn firing_prem_text(&self, h: &Heap, rule: Sym, ps: &[PremRef], i: usize) -> String {
        match ps[i].kind() {
            Prem::Neg(LAZY) => format!("neg:{}", self.prem_name(h, rule, ps, i)),
            Prem::Bi(LAZY) => format!("bi:{}", self.prem_name(h, rule, ps, i)),
            _ => self.prem_text(h, ps[i]),
        }
    }

    /// A premise as `canonical_state` spells it in a witness line.
    pub fn prem_text(&self, h: &Heap, p: PremRef) -> String {
        match p.kind() {
            Prem::Fact(f) => format!("fact:{}", self.key(h, f)),
            Prem::Neg(s) => format!("neg:{}", h.name(s)),
            Prem::Bi(s) => format!("bi:{}", h.name(s)),
            Prem::VRow(s) => format!("fact:{}", self.vrow_of.spelled(h, s)),
            Prem::Cell(c) => {
                let mut o = String::from("cell:");
                self.write_cell_key(h, c, &mut o);
                o
            }
        }
    }

    /// `factKey` (src/store.ts:47), written into a buffer the caller owns.
    pub fn write_key(&self, h: &Heap, id: FactId, out: &mut String) {
        let r = &self.facts.rec(id);
        write_fact_key(h, r.rel, r.persp, self.args(id), out);
    }

    /// `cmp_js(key(a), key(b))` without spelling either key: two groups are
    /// ordered by their prefixes `rel[persp](` alone (none is a prefix of
    /// another -- module note), and inside a group by `cmp_args`, which stops
    /// at the first differing byte.
    pub fn cmp_key(&self, h: &Heap, a: FactId, b: FactId) -> Ordering {
        let (ra, rb) = (&self.facts.rec(a), &self.facts.rec(b));
        if (ra.rel, ra.persp) == (rb.rel, rb.persp) {
            return self.cmp_args(h, a, b);
        }
        let pre = |r: &FactRec| format!("{}[{}](", h.name(r.rel), h.name(r.persp));
        cmp_js(&pre(ra), &pre(rb))
    }

    /// Rows the relations answered from a structure hold, none of them stored.
    pub fn virtual_rows(&self) -> usize {
        self.listed().flat_map(|v| v.forests.iter()).map(|(_, f)| f.pairs as usize).sum()
    }

    fn listed(&self) -> impl Iterator<Item = &VirtualRel> {
        self.virtuals.iter().filter(|_| self.vlisted)
    }

    /// THE HEIGHT OF A ROW ANSWERED FROM A TREE, as the stored row's would be: its one firing is 1 + the higher of the
    /// edge into the descendant and the row of the parent, so down the chain from the ancestor each row is 1 + the
    /// higher of the row above and its edge. A row that does not hold (cited in a past tick) is 0, as a fact gone is.
    pub fn vrow_height(&self, k: Sym, memo: &mut Heights) -> u32 {
        self.vrow_height_in(self, k, memo)
    }

    /// The facts of the firings down a tree row's chain, from the descendant up to the ancestor; None for a row that
    /// does not hold.
    fn vrow_chain(&self, k: Sym) -> Option<Vec<Vec<FactId>>> {
        let (ci, book, a, d) = self.vrow_of.get(&k).filter(|_| !brk!("vclosure_height_zero" => true; false))?;
        let v = self.virtuals.get(ci)?;
        let (forests, wit) = (v.forests.clone(), self.vwit);
        if !wit {
            return None;
        }
        v.chain_prems(&forests, book, a, d)?.into_iter().map(|ps| {
            ps.into_iter().filter_map(|p| match p {
                VPrem::Fact(r, b, args) => Some(self.get(r, b, &args).ok_or(())),
                _ => None,
            }).collect::<Result<Vec<FactId>, ()>>().ok()
        }).collect()
    }

    /// `vrow_height` of the row `src` names `k`.
    fn vrow_height_in(&self, src: &Store, k: Sym, memo: &mut Heights) -> u32 {
        let Some(chain) = src.vrow_chain(k) else { return 0 };
        let _ = self.heights(&chain.concat(), memo);
        // down the chain from the ancestor, each firing is 1 + the higher of the row above and its facts
        chain.iter().rev().fold(0, |h, fs| fs.iter().fold(h, |m, e| m.max(memo.get(e).copied().unwrap_or(0))) + 1)
    }

    /// The height of a premise: a fact's from `memo` (computed), a cell's own, a row of a tree's, a negation and a builtin 0.
    fn prem_height(&self, src: &Store, p: &PremRef, memo: &mut Heights) -> u32 {
        match p.kind() {
            Prem::Fact(g) => memo.get(&g).copied().unwrap_or(u32::MAX - 1),
            Prem::Cell(x) => src.cells.recs[x as usize].height,
            Prem::VRow(k) => self.vrow_height_in(src, k, memo),
            Prem::Neg(_) | Prem::Bi(_) => 0,
        }
    }

    /// The rows a structure answers, as `(relation, book, ancestor, descendant)`; with `rel`, that relation's alone.
    pub fn virtual_pairs(&self, rel: Option<Sym>) -> Vec<(Sym, Sym, Term, Term)> {
        let mut out = Vec::new();
        for v in self.listed().filter(|v| rel.is_none_or(|r| r == v.rel)) {
            for (book, f) in v.forests.iter() {
                f.each_pair(|a, d| out.push((v.rel, *book, a, d)));
            }
        }
        out
    }

    /// The one firing of such a row: the rule, the tick and the premises' keys in the order of the rule's body (src/structure.ts).
    pub fn virtual_firing(&self, h: &Heap, rel: Sym, book: Sym, a: Term, d: Term) -> Option<(Sym, u32, Vec<(String, String)>)> {
        if !self.vwit {
            return None;
        }
        let v = self.listed().find(|v| v.rel == rel)?;
        let (rule, ps) = v.firing_prems(book, a, d)?;
        let prems = ps.iter().map(|p| {
            let k = v.prem_key(h, book, p);
            let (t, key) = k.split_once(':').expect("a spelled premise");
            (t.to_string(), key.to_string())
        });
        Some((rule, self.tick, prems.collect()))
    }

    /// The keys of those rows, and of the rows of the aliases.
    pub fn virtual_keys(&self, h: &Heap) -> Vec<String> {
        self.virtual_facts(h, None).into_iter().map(|(r, b, args)| {
            let mut k = String::new();
            write_fact_key(h, r, b, &args, &mut k);
            k
        }).collect()
    }

    /// Every row no fact holds, as `(relation, book, arguments)`: a closure's answered from its tree, an alias's read from its
    /// source; with `rel`, that relation's alone.
    pub fn virtual_facts(&self, h: &Heap, rel: Option<Sym>) -> Vec<(Sym, Sym, Vec<Term>)> {
        let mut out: Vec<(Sym, Sym, Vec<Term>)> = self.virtual_pairs(rel).into_iter().map(|(r, b, a, d)| (r, b, vec![a, d])).collect();
        for a in self.aliases.iter().filter(|a| rel.is_none_or(|r| r == a.rel)) {
            out.extend(self.alias_rows(h, a).into_iter().map(|(b, row)| (a.rel, b, row)));
        }
        out
    }

    pub fn key(&self, h: &Heap, id: FactId) -> String {
        let mut s = String::new();
        self.write_key(h, id, &mut s);
        s
    }

    // ------------------------------------------------------- serialisation

    /// `canonicalState` (src/store.ts:718). Everything an observer can
    /// distinguish, and the contract this port is measured against.
    pub fn canonical_state(&self, h: &Heap) -> String {
        let mut keyed: Vec<(String, Option<FactId>)> = Vec::with_capacity(self.n_live + self.virtual_rows());
        for id in self.ids_here() {
            if self.alive(id) {
                keyed.push((self.key(h, id), Some(id)));
            }
        }
        // THE ROWS OF A RELATION ANSWERED FROM A STRUCTURE, generated: each is a derived fact of its tick, as the
        // rules it stands for would have made it, with its one firing where the world keeps witnesses
        // a graph's row has a firing for each way into its end, as the lowered rules fire
        let mut support: HashMap<String, u32> = HashMap::new();
        for v in self.listed() {
            for (book, f) in v.forests.iter() {
                f.each_pair(|a, d| {
                    let mut k = String::new();
                    write_fact_key(h, v.rel, *book, &[a, d], &mut k);
                    if f.is_graph() {
                        support.insert(k.clone(), f.firing_count(a, d));
                    }
                    keyed.push((k, None));
                });
            }
        }
        for a in &self.aliases {
            for (book, row) in self.alias_rows(h, a) {
                let mut k = String::new();
                write_fact_key(h, a.rel, book, &row, &mut k);
                keyed.push((k, None));
            }
        }
        keyed.sort_by(|a, b| cmp_js(&a.0, &b.0));
        let mut out = String::with_capacity((self.n_live + self.virtual_rows()) * 96);
        out.push_str("tick ");
        out.push_str(&self.tick.to_string());
        for (k, id) in &keyed {
            let Some(id) = id else {
                out.push('\n');
                out.push_str(k);
                let n = if self.vwit { support.get(k).copied().unwrap_or(1) } else { 0 };
                out.push_str(&format!(" tick drv support={n}"));
                continue;
            };
            let r = &self.facts.rec(*id);
            out.push('\n');
            out.push_str(k);
            push_scope(r, &mut out);
            out.push_str(" support=");
            out.push_str(&self.support_count(*id).to_string());
        }
        self.write_witnesses(h, &mut out);
        self.write_cells(h, &mut out);
        self.write_lattice(h, &mut out);
        for l in &self.tick_log {
            out.push('\n');
            out.push_str(l);
        }
        out
    }

    /// The witness lines of `canonical_state`: one per fact with a firing and per row answered from a structure.
    fn write_witnesses(&self, h: &Heap, out: &mut String) {
        enum Wk {
            Fact(FactId),
            Row(usize, Sym, Term, Term),
        }
        let mut wkeyed: Vec<(String, Wk)> = self
            .firing_keys()
            .into_iter()
            .map(|id| (self.key(h, id), Wk::Fact(id)))
            .collect();
        if self.vwit && !brk!("vclosure_wit_unwritten" => true; false) {
            for (ci, v) in self.listed().enumerate() {
                for (book, f) in v.forests.iter() {
                    f.each_pair(|a, d| {
                        let mut k = String::new();
                        write_fact_key(h, v.rel, *book, &[a, d], &mut k);
                        wkeyed.push((k, Wk::Row(ci, *book, a, d)));
                    });
                }
            }
        }
        wkeyed.sort_by(|a, b| cmp_js(&a.0, &b.0));
        let mut memo = Heights::default();
        for (k, id) in &wkeyed {
            let id = match id {
                Wk::Fact(id) => id,
                Wk::Row(ci, book, a, d) => {
                    let v = &self.virtuals[*ci];
                    let Some((rule, ps)) = v.firing_prems(*book, *a, *d) else { continue };
                    let mut prems: Vec<String> = ps.iter().map(|p| v.prem_key(h, *book, p)).collect();
                    prems.sort_by(|x, y| cmp_js(x, y));
                    out.push_str(&format!("\nwit {k} <- {}@{} [{}]", h.name(rule), self.tick, prems.join("; ")));
                    continue;
                }
            };
            let w = self.witness_of(h, *id, &mut memo).unwrap();
            out.push_str("\nwit ");
            out.push_str(k);
            out.push_str(" <- ");
            out.push_str(h.name(w.rule));
            out.push('@');
            out.push_str(&w.tick.to_string());
            out.push_str(" [");
            // SORTED, for the same reason the fact list is: order never
            // depends on insertion. A body's premises are solved in whatever
            // order the planner chose and the semantics does not fix that
            // choice, so a rendering that prints the SEQUENCE makes two
            // engines that agree on the premise SET look like two languages.
            // Measured: `drip` differed on exactly this, two witnesses of
            // 9439 lines, every fact line identical.
            let prems = self.sorted_firing_prems(h, w.rule, w.prems);
            out.push_str(&prems.join("; "));
            out.push(']');
        }
    }

    /// The cells of `canonical_state`, after the witnesses and only when there are any, with their members.
    fn write_cells(&self, h: &Heap, out: &mut String) {
        // THE CELLS, after the witnesses and only when there are any, so a
        // state without an aggregate is byte for byte what it was.
        for (c, like) in self.cells_in_order(h) {
            let r = &self.cells.recs[c as usize];
            let mut key = String::new();
            self.write_cell_key(h, c, &mut key);
            out.push_str("\ncell ");
            out.push_str(&key);
            out.push(' ');
            out.push_str(r.op.name());
            out.push_str(" = ");
            out.push_str(&self.cell_value_text(h, c));
            out.push_str(&format!(" h={} tick={} sealed=[", r.height, r.tick));
            let seals: Vec<String> = self.cell_seals(c).iter().map(|x| format!("{}@{}", h.name(x.rel), x.round)).collect();
            out.push_str(&seals.join(", "));
            out.push(']');
            let alg = self.cell_alg(c);
            out.push_str(&format!(" alg={} use={}", alg.text(), alg.strategy().name()));
            if let Some(x) = like {
                out.push_str(&format!("\nmem {key} = "));
                self.write_cell_key(h, x, out);
                continue;
            }
            for (i, m) in self.cell_members(c).iter().enumerate() {
                out.push_str(&format!("\nmem {key} #{} id={} ", i + 1, self.member_id(h, c, m)));
                out.push_str(&tuple_text(h, &m.proj));
                out.push_str(&format!(" h={} [", m.height));
                let prems = self.sorted_prems(h, self.member_prems(m));
                out.push_str(&prems.join("; "));
                out.push(']');
                for o in self.member_derivs(m).skip(1) {
                    let ps = self.sorted_prems(h, o);
                    out.push_str(&format!(" alt [{}]", ps.join("; ")));
                }
            }
        }
    }

    /// `derivations` (scripts/derivations.ts): THE CONTRACT, as consequences
    /// of derivation rather than as bytes.
    ///
    /// It differs from `canonical_state` in both directions, deliberately.
    /// STRONGER on provenance: every firing of every fact, where
    /// `canonical_state` renders one witness (the least signature) and a
    /// count — which derivations exist is a consequence of the program, which
    /// one an engine renders first is not. WEAKER on presentation: no line
    /// depends on the order this store keeps its facts in, and the sort is
    /// done HERE, at export, over strings the reader compares — so a key is
    /// spelled because two engines need a common name for the same fact, and
    /// not because anything stores or orders by it.
    ///
    /// What that buys a store like this one: `Tuples::sortkey`, `absorb`'s
    /// merge into `KeyRun::canon`, and the whole `cmp_args` fast path exist
    /// only to keep a total spelling order without materialising a key, and
    /// nothing in this function reads any of them.
    pub fn derivations(&self, h: &Heap) -> String {
        let mut keyed: Vec<(String, Option<FactId>)> = Vec::with_capacity(self.n_live);
        for id in self.ids_here() {
            if self.alive(id) {
                keyed.push((self.key(h, id), Some(id)));
            }
        }
        // a row answered from a tree: its one firing, the lowered rule's premises in the rule's order
        let mut vsig: HashMap<String, String> = HashMap::new();
        for v in self.listed() {
            for (book, f) in v.forests.iter() {
                f.each_pair(|a, d| {
                    let mut k = String::new();
                    write_fact_key(h, v.rel, *book, &[a, d], &mut k);
                    if let Some((rule, ps)) = v.firing_prems(*book, a, d).filter(|_| self.vwit) {
                        let mut s = String::from(h.name(rule));
                        for p in &ps {
                            s.push('|');
                            s.push_str(&v.prem_key(h, *book, p));
                        }
                        vsig.insert(k.clone(), s);
                    }
                    keyed.push((k, None));
                });
            }
        }
        keyed.sort_by(|a, b| cmp_js(&a.0, &b.0));
        let mut out = String::with_capacity(self.n_live * 128);
        out.push_str("tick ");
        out.push_str(&self.tick.to_string());
        let mut sigs: Vec<String> = Vec::new();
        for (k, id) in &keyed {
            let Some(id) = id else {
                out.push_str(&format!("\nf {k} tick drv"));
                if let Some(s) = vsig.get(k) {
                    out.push_str(&format!("\n  d {s}"));
                }
                continue;
            };
            let r = &self.facts.rec(*id);
            out.push_str("\nf ");
            out.push_str(k);
            push_scope(r, &mut out);
            sigs.clear();
            for n in self.chain(*id) {
                let mut s = String::new();
                self.write_sig(h, &self.view_of(&n), &mut s);
                sigs.push(s);
            }
            sigs.sort_by(|a, b| cmp_js(a, b));
            for s in &sigs {
                out.push_str("\n  d ");
                out.push_str(s);
            }
        }
        for (c, like) in self.cells_in_order(h) {
            let r = &self.cells.recs[c as usize];
            let mut key = String::new();
            self.write_cell_key(h, c, &mut key);
            out.push_str(&format!("\nc {key} {} = {} h={}", r.op.name(), self.cell_value_text(h, c), r.height));
            if let Some(x) = like {
                out.push_str("\n  m = ");
                self.write_cell_key(h, x, &mut out);
            }
            for (i, m) in self.cell_members(c).iter().enumerate().filter(|_| like.is_none()) {
                out.push_str(&format!("\n  m {} {} h={}", i + 1, tuple_text(h, &m.proj), m.height));
                let prems = self.sorted_prems(h, self.member_prems(m));
                for p in prems {
                    out.push_str(" | ");
                    out.push_str(&p);
                }
            }
            for x in self.cell_seals(c) {
                out.push_str(&format!("\n  s {}@{}", h.name(x.rel), x.round));
            }
        }
        let mut tl: Vec<&String> = self.tick_log.iter().collect();
        tl.sort_by(|a, b| cmp_js(a, b));
        for l in tl {
            out.push_str("\nt ");
            out.push_str(l);
        }
        out.push('\n');
        out
    }

    // --------------------------------------------------------------- cells

    /// The cell sealed for this owner and key at this tick, if there is one.
    pub fn find_cell(&self, owner: CellOwner, key: &[Term], tick: u32) -> Option<CellId> {
        self.cells.by_key.get(&(owner, key.into(), tick)).copied()
    }

    pub fn add_cell(&mut self, c: NewCell) -> CellId {
        let cells = Rc::make_mut(&mut self.cells);
        let id = cells.recs.len() as CellId;
        cells.by_key.insert((c.owner, c.key.clone(), c.tick), id);
        let m_at = cells.members.len() as u32;
        for m in c.members {
            let member = cells.member_of(m);
            cells.members.push(member);
        }
        let m_len = cells.members.len() as u32 - m_at;
        let s_at = cells.seals.len() as u32;
        cells.seals.extend_from_slice(&c.seals);
        cells.recs.push(CellRec {
            owner: c.owner,
            op: c.op,
            key: c.key,
            value: c.value,
            height: c.height,
            tick: c.tick,
            desc: c.desc,
            alg: c.op.algebra(),
            dead: false,
            members: (m_at, m_len),
            seals: (s_at, c.seals.len() as u32),
        });
        id
    }

    /// A cell whose members are another's, stored once: a holistic group
    /// read under many percents or subjects (`c.members` is ignored).
    pub fn add_cell_sharing(&mut self, c: NewCell, like: CellId) -> CellId {
        let members = self.cells.recs[like as usize].members;
        let id = self.add_cell(NewCell { members: Vec::new(), ..c });
        Rc::make_mut(&mut self.cells).recs[id as usize].members = members;
        id
    }

    /// The algebra of a cell: its operation's flags, and `tag` where its rule
    /// is a counting tag's.
    pub fn cell_alg(&self, c: CellId) -> Algebra {
        let r = &self.cells.recs[c as usize];
        let CellOwner::Body { rule, .. } = r.owner;
        if brk!("tag_cell_flag_off" => false; self.tag_rules.contains(&rule)) {
            Algebra(r.alg.0 | Algebra::TAG)
        } else {
            r.alg
        }
    }

    pub fn cell(&self, c: CellId) -> &CellRec {
        &self.cells.recs[c as usize]
    }
    pub fn cell_count(&self) -> usize {
        self.cells.recs.len()
    }
    pub fn cell_members(&self, c: CellId) -> &[Member] {
        let (a, n) = self.cells.recs[c as usize].members;
        &self.cells.members[a as usize..(a + n) as usize]
    }
    /// EVERY DERIVATION OF A MEMBER, the canonical one first, then the rest in
    /// signature order.
    pub fn member_derivs<'a>(&'a self, m: &'a Member) -> impl Iterator<Item = &'a [PremRef]> {
        let alts = &self.cells.alts[m.others.0 as usize..(m.others.0 + m.others.1) as usize];
        std::iter::once(self.member_prems(m)).chain(alts.iter().map(|(a, n)| &self.cells.prems[*a as usize..(a + n) as usize]))
    }

    pub fn member_prems(&self, m: &Member) -> &[PremRef] {
        &self.cells.prems[m.prems.0 as usize..(m.prems.0 + m.prems.1) as usize]
    }
    /// Withdraw a cell: it leaves `by_key` and every listing, and the next seal
    /// of its key is a new record. Its members stay in the arena.
    pub fn kill_cell(&mut self, c: CellId) {
        let cells = Rc::make_mut(&mut self.cells);
        let r = &mut cells.recs[c as usize];
        r.dead = true;
        let k = (r.owner, r.key.clone(), r.tick);
        if cells.by_key.get(&k) == Some(&c) {
            cells.by_key.remove(&k);
        }
    }

    pub fn cell_dead(&self, c: CellId) -> bool {
        self.cells.recs[c as usize].dead
    }

    /// Every live cell's id, in the order they were sealed.
    pub fn live_cells(&self) -> Vec<CellId> {
        (0..self.cells.recs.len() as CellId).filter(|c| !self.cells.recs[*c as usize].dead).collect()
    }

    /// A member's identity inside its cell, as text: a Group's distinct
    /// projection tuple, a Best's distinct derivation (its premises sorted).
    /// Never its position, which a re-seal changes.
    fn member_ident(&self, h: &Heap, c: CellId, m: &Member) -> String {
        if self.cells.recs[c as usize].op.dedup_by_projection() {
            return tuple_text(h, &m.proj);
        }
        let prems = self.sorted_prems(h, self.member_prems(m));
        prems.join("; ")
    }

    /// THE STABLE ID OF A MEMBER: a function of (rule, premise, key of the
    /// cell, identity of the member) and of nothing a re-seal changes: not the
    /// record's id, not its tick, not the member's position or height. The
    /// same contribution is the same id in every seal of its cell, in a later
    /// tick and in the other engine (FNV-1a over the UTF-8 of
    /// `rule@at|key|identity`; src/store.ts `memberId`).
    pub fn member_id(&self, h: &Heap, c: CellId, m: &Member) -> String {
        let r = &self.cells.recs[c as usize];
        let CellOwner::Body { rule, at } = r.owner;
        let key: Vec<String> = r.key.iter().map(|k| h.canon(*k)).collect();
        let ident = brk!("member_id_position" => format!("{}#{}", self.member_ident(h, c, m), self.cell_members(c).iter().position(|x| std::ptr::eq(x, m)).unwrap_or(0)); self.member_ident(h, c, m));
        let text = format!("{}@{}|{}|{}", h.name(rule), at, key.join(","), ident);
        fnv64(&text)
    }

    /// THE STABLE ID OF A FIRING: a lattice contribution is a firing of a
    /// fact, so it is named by what made it and nothing the evaluation's
    /// schedule decides: the rule, the tick, and the premises it was bound to,
    /// sorted (FNV-1a over `rule@tick|prem; prem`; src/store.ts `firingId`).
    /// A firing a superseded value keeps has one too.
    pub fn firing_id(&self, h: &Heap, rule: Sym, tick: u32, prems: &[PremRef]) -> String {
        let ps = self.sorted_firing_prems(h, rule, prems);
        let text = brk!("firing_id_tickless" => format!("{}|{}", h.name(rule), ps.join("; ")); format!("{}@{}|{}", h.name(rule), tick, ps.join("; ")));
        fnv64(&text)
    }

    /// The `lat` line of each registered relation and the `fir` line of each
    /// firing of its facts, live or superseded, in canonical order.
    fn write_lattice(&self, h: &Heap, out: &mut String) {
        if self.lat_regs.is_empty() {
            return;
        }
        let mut regs: Vec<&LatReg> = self.lat_regs.iter().collect();
        regs.sort_by(|a, b| cmp_js(h.name(a.rel), h.name(b.rel)));
        for r in &regs {
            out.push_str(&format!("\nlat {} {} alg={} use={}", h.name(r.rel), r.op, r.alg.text(), r.alg.strategy().name()));
        }
        let rels: HashSet<Sym> = regs.iter().map(|r| r.rel).collect();
        let mut rows: Vec<(String, String, String)> = Vec::new();
        for id in self.firing_keys() {
            if !rels.contains(&self.facts.rec(id).rel) {
                continue;
            }
            let key = self.key(h, id);
            let state = if brk!("fir_superseded_live" => true; self.alive(id)) { "live" } else { "superseded" };
            for (rule, tick, prems) in self.firings(id) {
                let fid = self.firing_id(h, rule, tick, &prems);
                let ps = self.sorted_firing_prems(h, rule, &prems);
                rows.push((key.clone(), fid.clone(), format!("\nfir {key} id={fid} {}@{tick} [{}] {state}", h.name(rule), ps.join("; "))));
            }
        }
        rows.sort_by(|a, b| cmp_js(&a.0, &b.0).then_with(|| a.1.cmp(&b.1)));
        for (_, _, l) in rows {
            out.push_str(&l);
        }
    }

    pub fn cell_seals(&self, c: CellId) -> &[Seal] {
        let (a, n) = self.cells.recs[c as usize].seals;
        &self.cells.seals[a as usize..(a + n) as usize]
    }

    /// `$cell(Rule, At, Tick, Key)` as a term, which is how rules read a cell.
    /// THE TICK IS PART OF THE NAME: a cell is sealed once per tick, and two
    /// ticks' cells under one name made a witness, a snapshot and a hole
    /// marker point at whichever came last
    /// (f_a_cell_named_without_its_tick_was_two_cells_under_one_name).
    pub fn cell_key_term(&self, h: &mut Heap, c: CellId) -> Term {
        let r = &self.cells.recs[c as usize];
        let CellOwner::Body { rule, at } = r.owner;
        let key = r.key.clone();
        let l = h.list(&key);
        brk!("cell_untimed" => h.mkf_named("$cell", &[Term::atom(rule), Term::int(at as i64), l]);
            h.mkf_named("$cell", &[Term::atom(rule), Term::int(at as i64), Term::int(r.tick as i64), l]))
    }

    /// The same key spelled as `canon_term` spells that term.
    pub fn write_cell_key(&self, h: &Heap, c: CellId, out: &mut String) {
        let r = &self.cells.recs[c as usize];
        let CellOwner::Body { rule, at } = r.owner;
        out.push_str("$cell(");
        out.push_str(h.name(rule));
        out.push(',');
        out.push_str(&at.to_string());
        out.push(',');
        brk!("cell_untimed" => (); {
            out.push_str(&r.tick.to_string());
            out.push(',');
        });
        for k in r.key.iter() {
            out.push_str("$cons(");
            h.canon_term(*k, out);
            out.push(',');
        }
        out.push_str("$nil");
        for _ in r.key.iter() {
            out.push(')');
        }
        out.push(')');
    }

    pub fn cell_value_text(&self, h: &Heap, c: CellId) -> String {
        match self.cells.recs[c as usize].value {
            CellValue::Value(t) => h.canon(t),
            CellValue::Empty => "none".to_string(),
            CellValue::Hole(r) => format!("hole({})", h.name(r)),
        }
    }

    /// Every cell, in key order; the key names the tick it was sealed at.
    pub fn cell_ids_sorted(&self, h: &Heap) -> Vec<CellId> {
        let mut v: Vec<(String, u32, CellId)> = (0..self.cells.recs.len() as CellId)
            .filter(|c| !self.cells.recs[*c as usize].dead)
            .map(|c| {
                let mut k = String::new();
                self.write_cell_key(h, c, &mut k);
                (k, self.cells.recs[c as usize].tick, c)
            })
            .collect();
        v.sort_by(|a, b| cmp_js(&a.0, &b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        v.into_iter().map(|(_, _, c)| c).collect()
    }

    /// Cells in key order, each with the cell before it in that order whose
    /// members it shares (`add_cell_sharing`), if any: what is stored once
    /// is written once.
    pub fn cells_in_order(&self, h: &Heap) -> Vec<(CellId, Option<CellId>)> {
        let mut first: HashMap<(u32, u32), CellId> = HashMap::new();
        self.cell_ids_sorted(h)
            .into_iter()
            .map(|c| {
                let m = self.cells.recs[c as usize].members;
                if m.1 == 0 {
                    return (c, None);
                }
                (c, Some(*first.entry(m).or_insert(c)).filter(|x| *x != c))
            })
            .collect()
    }

    /// Drop every cell no live firing cites, and renumber the rest in every
    /// firing that does. Run where firings are dropped (`clear_derived`, and
    /// the end of a tick once its staged conclusions are written), never
    /// between a staged conclusion and the boundary that writes it.
    /// The facts whose firings this store holds: all of them, but in a store that reads stretches, whose ids
    /// between the core and its own are the stretches' and their firings theirs.
    fn held_heads(&self) -> impl Iterator<Item = usize> {
        0..self.wit_head.len()
    }

    pub fn gc_cells(&mut self) {
        if self.cells.recs.is_empty() {
            return;
        }
        let mut live = vec![false; self.cells.recs.len()];
        for id in self.held_heads() {
            for n in self.nodes_from(self.wit_head[id]) {
                for p in self.prems_of(&n) {
                    if let Prem::Cell(x) = p.kind() {
                        live[x as usize] = true;
                    }
                }
            }
        }
        for (i, r) in self.cells.recs.iter().enumerate() {
            let CellOwner::Body { rule, .. } = r.owner;
            if self.kept_rules.contains(&rule) {
                live[i] = true;
            }
            if r.dead {
                live[i] = false;
            }
        }
        if live.iter().all(|x| *x) {
            return;
        }
        let old = std::mem::take(&mut self.cells);
        let mut remap = vec![u32::MAX; old.recs.len()];
        let mut held: HashMap<(u32, u32), CellId> = HashMap::new();
        for (i, r) in old.recs.iter().enumerate() {
            if !live[i] {
                continue;
            }
            let members = &old.members[r.members.0 as usize..(r.members.0 + r.members.1) as usize];
            let seals = &old.seals[r.seals.0 as usize..(r.seals.0 + r.seals.1) as usize];
            let bare = NewCell {
                owner: r.owner,
                op: r.op,
                key: r.key.clone(),
                value: r.value,
                height: r.height,
                tick: r.tick,
                desc: r.desc,
                members: Vec::new(),
                seals: seals.to_vec(),
            };
            if let Some(like) = held.get(&r.members).filter(|_| r.members.1 > 0) {
                remap[i] = self.add_cell_sharing(bare, *like);
                continue;
            }
            remap[i] = self.add_cell(NewCell {
                members: members
                    .iter()
                    .map(|m| NewMember {
                        proj: m.proj.clone(),
                        value: m.value,
                        height: m.height,
                        prems: old.prems[m.prems.0 as usize..(m.prems.0 + m.prems.1) as usize].to_vec(),
                        others: old.alts[m.others.0 as usize..(m.others.0 + m.others.1) as usize]
                            .iter()
                            .map(|(a, n)| old.prems[*a as usize..(a + n) as usize].to_vec())
                            .collect(),
                    })
                    .collect(),
                ..bare
            });
            held.insert(r.members, remap[i]);
        }
        // Only the live firings are renumbered: a node a removal orphaned is
        // read by nothing, and `compact_wits` drops its premises.
        for h in self.held_heads() {
            let mut c = self.wit_head[h];
            while c != EMPTY {
                let n = self.wits[c as usize];
                for p in &mut self.prem_arena[n.prems_at as usize..(n.prems_at + n.prems_len) as usize] {
                    if let Prem::Cell(x) = p.kind() {
                        *p = PremRef::Cell(remap[x as usize]);
                    }
                }
                c = n.next;
            }
        }
    }

    /// DERIVATION HEIGHT, Knuth's generalisation of Dijkstra over the firing
    /// graph reachable from `roots`: a base fact, or one with no firing, is 0;
    /// a firing is 1 + the highest of its premises (a cell counts its own
    /// height, a negation and a builtin 0); a fact is its LOWEST firing. A
    /// height is final when it leaves the queue, so a derivation that rests on
    /// itself never lowers one. `memo` carries finished heights between calls.
    /// Returns a root that never became final: in a least model there is
    /// none, so the caller treats it as a defect.
    pub fn heights(&self, roots: &[FactId], memo: &mut Heights) -> Result<(), FactId> {
        self.heights_where(roots, memo, &|_| false)
    }

    /// RECORDED HEIGHTS IN PASSES BY FACT ID, for a live fact `memo` does not answer: a base fact 0, else one more than
    /// the highest premise of its lowest firing whose fact premises `memo` answers (a fact is made after what made it,
    /// so one pass in the order of the ids answers nearly all); passes until one answers none. Not the least heights
    /// of `heights`, but each is one of a firing over premises recorded lower, which is what a retraction reads; a
    /// firing over a cell or a tree's row gives none.
    pub fn heights_by_id(&self, memo: &mut Heights) {
        self.heights_of_ids(0..self.len_ids(), memo);
    }

    /// `heights_by_id` over the facts `ids`, in ascending order.
    pub fn heights_of_ids(&self, ids: impl Iterator<Item = FactId> + Clone, memo: &mut Heights) {
        loop {
            let mut more = false;
            for id in ids.clone() {
                if memo.contains_key(&id) || !self.alive(id) {
                    continue;
                }
                if self.facts.rec(id).base() {
                    memo.insert(id, 0);
                    more = true;
                    continue;
                }
                let mut best = u32::MAX;
                for n in self.chain(id) {
                    let mut h = Some(0u32);
                    for p in self.prems_of(&n) {
                        h = match (h, p.kind()) {
                            (Some(h), Prem::Fact(g)) => memo.get(&g).map(|hg| h.max(*hg)),
                            (h, Prem::Neg(_) | Prem::Bi(_)) => h,
                            _ => None,
                        };
                    }
                    if let Some(h) = h {
                        best = best.min(h + 1);
                    }
                }
                if best != u32::MAX {
                    memo.insert(id, best);
                    more = true;
                }
            }
            if !more {
                return;
            }
        }
    }

    /// `heights` over the firings `skip` does not name.
    pub fn heights_where(&self, roots: &[FactId], memo: &mut Heights, skip: &dyn Fn(&[PremRef]) -> bool) -> Result<(), FactId> {
        self.heights_where_head(roots, memo, &|_, _, ps| skip(ps))
    }

    /// The facts below `stack` that `memo` does not answer, in discovery
    /// order; `visit` is told each firing and may skip it, or fail the walk.
    fn region_below(&self, mut stack: Vec<FactId>, memo: &Heights, visit: impl Fn(FactId, Sym, &[PremRef]) -> Result<bool, FactId>) -> Result<Vec<FactId>, FactId> {
        let mut seen: HashSet<FactId> = HashSet::new();
        let mut order: Vec<FactId> = Vec::new();
        while let Some(f) = stack.pop() {
            if memo.contains_key(&f) || !seen.insert(f) {
                continue;
            }
            if order.len() & 0xfff == 0 && crate::engine::MEMORY_FULL.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(f);
            }
            order.push(f);
            for n in self.views(f) {
                let ps = n.prems;
                if visit(f, n.rule, ps)? {
                    continue;
                }
                for p in ps {
                    if let Prem::Fact(g) = p.kind() {
                        if !memo.contains_key(&g) && !seen.contains(&g) {
                            stack.push(g);
                        }
                    }
                }
            }
        }
        Ok(order)
    }

    /// The heights of the rows read by `first` and by the firings of `order`.
    fn vrow_heights<'a>(&self, first: impl Iterator<Item = &'a [PremRef]>, order: &[FactId], memo: &mut Heights) -> HashMap<VKey, u32> {
        let mut vh: HashMap<VKey, u32> = HashMap::new();
        let read = |src: &Store, ps: &[PremRef], vh: &mut HashMap<VKey, u32>, memo: &mut Heights| {
            for p in ps {
                if let Prem::VRow(k) = p.kind() {
                    vh.entry(vkey(src, k)).or_insert_with(|| self.vrow_height_in(src, k, memo));
                }
            }
        };
        for ps in first {
            read(self, ps, &mut vh, memo);
        }
        for &f in order {
            for n in self.views(f) {
                read(n.src, n.prems, &mut vh, memo);
            }
        }
        vh
    }

    /// `heights_where`, `skip` told whose firing it is and by which rule.
    pub fn heights_where_head(&self, roots: &[FactId], memo: &mut Heights, skip: &dyn Fn(FactId, Sym, &[PremRef]) -> bool) -> Result<(), FactId> {
        let order = self.region_below(roots.to_vec(), memo, |f, rule, ps| Ok(skip(f, rule, ps)))?;
        if order.is_empty() {
            return Ok(());
        }
        // a row answered from a tree rests on edges alone, never on what reads it: a number, as a cell's
        let vh = self.vrow_heights(std::iter::empty(), &order, memo);
        // One entry per firing: its head, how many premises are still open,
        // and the highest finished premise so far.
        struct Firing {
            head: FactId,
            open: usize,
            best: u32,
        }
        let mut firings: Vec<Firing> = Vec::new();
        let mut users: HashMap<FactId, Vec<usize>> = HashMap::new();
        let mut heap: BinaryHeap<Reverse<(u32, FactId)>> = BinaryHeap::new();
        for &f in &order {
            let rec = &self.facts.rec(f);
            let views = if rec.base() { Vec::new() } else { self.views(f) };
            if views.is_empty() {
                heap.push(Reverse((0, f)));
                continue;
            }
            for n in views {
                if skip(f, n.rule, n.prems) {
                    continue;
                }
                let mut open = 0usize;
                let mut best = 0u32;
                let idx = firings.len();
                for p in n.prems {
                    match p.kind() {
                        Prem::Fact(g) => match memo.get(&g) {
                            Some(hg) => best = brk!("height_min" => best.min(*hg); best.max(*hg)),
                            None => {
                                open += 1;
                                users.entry(g).or_default().push(idx);
                            }
                        },
                        Prem::Cell(x) => best = best.max(self.cells.recs[x as usize].height),
                        Prem::VRow(k) => best = best.max(vh.get(&vkey(n.src, k)).copied().unwrap_or(0)),
                        Prem::Neg(_) | Prem::Bi(_) => {}
                    }
                }
                firings.push(Firing { head: f, open, best });
                if open == 0 {
                    heap.push(Reverse((best + 1, f)));
                }
            }
        }
        while let Some(Reverse((hgt, f))) = heap.pop() {
            if memo.contains_key(&f) {
                continue;
            }
            memo.insert(f, hgt);
            if let Some(us) = users.remove(&f) {
                for i in us {
                    let fi = &mut firings[i];
                    fi.open -= 1;
                    fi.best = brk!("height_min" => fi.best.min(hgt); fi.best.max(hgt));
                    if fi.open == 0 && !memo.contains_key(&fi.head) {
                        heap.push(Reverse((fi.best + 1, fi.head)));
                    }
                }
            }
        }
        match roots.iter().find(|r| !memo.contains_key(r)) {
            Some(r) => Err(*r),
            None => Ok(()),
        }
    }

    /// HEIGHTS WITH QUORUMS STILL OPEN: `heights`, where the cells of `open`
    /// are nodes of the graph and not fixed numbers. A threshold inside its
    /// recursion is reached by members whose facts may rest on the very
    /// conclusions it supports, so a quorum's height (the Nth lowest of its
    /// members, `need` being N) and its members' facts' heights are one least
    /// fixpoint, Knuth's generalisation of Dijkstra as `heights` is: a node's
    /// height is final when it leaves the queue. `members[i][j]` are the
    /// derivations of member j of `open[i]`, each its premises; the answer is
    /// each member's height and the derivation it is the height of, `None`
    /// for a member with none. A firing citing a cell of `forbidden` (a quorum
    /// not closing now) is an error, naming the fact: what closes now cannot
    /// rest on it.
    pub fn quorum_heights(
        &self,
        open: &[(CellId, usize)],
        members: &[Vec<Vec<Vec<PremRef>>>],
        forbidden: &HashSet<CellId>,
        memo: &mut Heights,
    ) -> Result<Vec<Vec<Option<(u32, usize)>>>, FactId> {
        let at: HashMap<CellId, usize> = open.iter().enumerate().map(|(i, (c, _))| (*c, i)).collect();
        // every fact below the members, through firings and open cells
        let mut stack: Vec<FactId> = Vec::new();
        for ps in members.iter().flatten().flatten() {
            stack.extend(ps.iter().filter_map(|p| if let Prem::Fact(f) = p.kind() { Some(f) } else { None }));
        }
        let order = self.region_below(stack, memo, |f, _, ps| {
            for p in ps {
                if let Prem::Cell(x) = p.kind() {
                    if forbidden.contains(&x) && !at.contains_key(&x) {
                        return Err(f);
                    }
                }
            }
            Ok(false)
        })?;
        let vh = self.vrow_heights(members.iter().flatten().flatten().map(Vec::as_slice), &order, memo);
        let QGraph { mut firings, mut users, mut heap } = self.quorum_graph(open, members, &order, &at, memo, &vh);
        let mut member_h: Vec<Vec<Option<(u32, usize)>>> = members.iter().map(|ms| vec![None; ms.len()]).collect();
        let mut cell_h: Vec<Option<u32>> = vec![None; open.len()];
        let mut reached: Vec<usize> = vec![0; open.len()];
        while let Some(Reverse((hgt, node))) = heap.pop() {
            match node {
                QNode::Fact(f) => {
                    if memo.contains_key(&f) {
                        continue;
                    }
                    memo.insert(f, hgt);
                }
                QNode::Member(i, j, k) => {
                    if member_h[i][j].is_some() {
                        continue;
                    }
                    member_h[i][j] = Some((hgt, k));
                    reached[i] += 1;
                    if reached[i] == brk!("thr_first_height" => 1; open[i].1) {
                        heap.push(Reverse((hgt, QNode::Cell(i))));
                    }
                    continue;
                }
                QNode::Cell(i) => {
                    if cell_h[i].is_some() {
                        continue;
                    }
                    cell_h[i] = Some(hgt);
                }
            }
            if let Some(us) = users.remove(&node) {
                for k in us {
                    let fi = &mut firings[k];
                    fi.open -= 1;
                    fi.best = hgt.max(fi.best);
                    if fi.open == 0 {
                        heap.push(Reverse((fi.best + 1, fi.head)));
                    }
                }
            }
        }
        Ok(member_h)
    }

    /// The graph `quorum_heights` runs Dijkstra over: a firing for every derivation of a fact below the members and of
    /// every member, the firings waiting on each node, and the nodes already reached.
    fn quorum_graph(&self, open: &[(CellId, usize)], members: &[Vec<Vec<Vec<PremRef>>>], order: &[FactId], at: &HashMap<CellId, usize>, memo: &Heights, vh: &HashMap<VKey, u32>) -> QGraph {
        let (mut firings, mut users, mut heap) = (Vec::new(), HashMap::new(), BinaryHeap::new());
        let add = |head: QNode, ps: &[PremRef], firings: &mut Vec<QFiring>, users: &mut HashMap<QNode, Vec<usize>>, heap: &mut BinaryHeap<Reverse<(u32, QNode)>>| {
            let idx = firings.len();
            let (mut open_n, mut best) = (0usize, 0u32);
            for p in ps {
                let dep = match p.kind() {
                    Prem::Fact(g) => match memo.get(&g) {
                        Some(hg) => {
                            best = best.max(*hg);
                            None
                        }
                        None => Some(QNode::Fact(g)),
                    },
                    Prem::Cell(x) => match at.get(&x) {
                        Some(i) => Some(QNode::Cell(*i)),
                        None => {
                            best = best.max(self.cells.recs[x as usize].height);
                            None
                        }
                    },
                    Prem::VRow(k) => {
                        best = best.max(vh.get(&vkey(self, k)).copied().unwrap_or(0));
                        None
                    }
                    Prem::Neg(_) | Prem::Bi(_) => None,
                };
                if let Some(d) = dep {
                    open_n += 1;
                    users.entry(d).or_default().push(idx);
                }
            }
            firings.push(QFiring { head, open: open_n, best });
            if open_n == 0 {
                heap.push(Reverse((best + 1, head)));
            }
        };
        for &f in order {
            if self.facts.rec(f).base() || !self.here(f) || self.head(f) == EMPTY {
                heap.push(Reverse((0, QNode::Fact(f))));
                continue;
            }
            for n in self.chain(f) {
                add(QNode::Fact(f), self.prems_of(&n), &mut firings, &mut users, &mut heap);
            }
        }
        for (i, ms) in members.iter().enumerate() {
            for (j, ds) in ms.iter().enumerate() {
                for (k, ps) in ds.iter().enumerate() {
                    add(QNode::Member(i, j, k), ps, &mut firings, &mut users, &mut heap);
                }
            }
            if open[i].1 == 0 {
                heap.push(Reverse((0, QNode::Cell(i))));
            }
        }
        QGraph { firings, users, heap }
    }

    /// Replace an open quorum's members and height with the closed ones: the
    /// record keeps its id, which the firings that used it cite.
    pub fn reseal_cell(&mut self, id: CellId, members: Vec<NewMember>, height: u32) {
        let cells = Rc::make_mut(&mut self.cells);
        let m_at = cells.members.len() as u32;
        for m in members {
            let member = cells.member_of(m);
            cells.members.push(member);
        }
        let n = cells.members.len() as u32 - m_at;
        let r = &mut cells.recs[id as usize];
        r.members = (m_at, n);
        r.height = height;
    }

    /// The fact premises of every firing of `id`.
    pub fn fact_premises(&self, id: FactId) -> Vec<FactId> {
        let mut out = Vec::new();
        for n in self.chain(id) {
            for p in self.prems_of(&n) {
                if let Prem::Fact(g) = p.kind() {
                    out.push(g);
                }
            }
        }
        out
    }

    /// The premises of one firing of `g` that has `g`'s height: one step of
    /// a least derivation. None when `g` has no height.
    fn least_firing(&self, g: FactId, height: &Heights) -> Option<&[PremRef]> {
        let hg = *height.get(&g)?;
        for n in self.chain(g) {
            let ps = self.prems_of(&n);
            let mut h = 0u32;
            let mut known = true;
            for p in ps {
                match p.kind() {
                    Prem::Fact(x) => match height.get(&x) {
                        Some(hx) => h = h.max(*hx),
                        None => known = false,
                    },
                    Prem::Cell(x) => h = h.max(self.cells.recs[x as usize].height),
                    Prem::Neg(_) | Prem::Bi(_) | Prem::VRow(_) => {}
                }
            }
            if known && h + 1 == hg {
                return Some(ps);
            }
        }
        None
    }

    /// DOMINATORS OF THE DERIVATION GRAPH over `nodes`, one recursion's
    /// facts, every one with a height: `x` dominates `y` when every
    /// derivation of `y` uses `x`. A premise outside `nodes` is founded apart
    /// from them, so a firing with none in `nodes` hangs from the root, and a
    /// firing citing a fact with no height is no derivation. `None` when a
    /// firing has two premises in `nodes`: a derivation is then a tree and
    /// not a path, and dominance is not a tree either. Cooper, Harvey and
    /// Kennedy's iteration over reverse postorder.
    pub fn dominators(&self, nodes: &[FactId], height: &Heights) -> Option<Dominators> {
        let at: HashMap<FactId, usize> = nodes.iter().enumerate().map(|(i, f)| (*f, i + 1)).collect();
        let n = nodes.len() + 1;
        let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, &x) in nodes.iter().enumerate() {
            for w in self.chain(x) {
                let mut inside: Option<usize> = None;
                let mut usable = true;
                for p in self.prems_of(&w) {
                    let Prem::Fact(g) = p.kind() else { continue };
                    if !height.contains_key(&g) {
                        usable = false;
                        break;
                    }
                    if let Some(&j) = at.get(&g) {
                        match inside {
                            Some(k) if k != j => return None,
                            _ => inside = Some(j),
                        }
                    }
                }
                if usable {
                    preds[i + 1].push(inside.unwrap_or(0));
                }
            }
        }
        let mut succ: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (x, ps) in preds.iter().enumerate() {
            for &p in ps {
                succ[p].push(x);
            }
        }
        const NONE: usize = usize::MAX;
        let mut post = vec![NONE; n];
        let mut order: Vec<usize> = Vec::with_capacity(n);
        let mut visited = vec![false; n];
        let mut stack: Vec<(usize, usize)> = vec![(0, 0)];
        visited[0] = true;
        while let Some(&mut (x, ref mut k)) = stack.last_mut() {
            if *k < succ[x].len() {
                let y = succ[x][*k];
                *k += 1;
                if !visited[y] {
                    visited[y] = true;
                    stack.push((y, 0));
                }
            } else {
                post[x] = order.len();
                order.push(x);
                stack.pop();
            }
        }
        let mut idom = vec![NONE; n];
        idom[0] = 0;
        let mut changed = true;
        while changed {
            changed = false;
            for &x in order.iter().rev().skip(1) {
                let mut new = NONE;
                for &p in &preds[x] {
                    if idom[p] == NONE {
                        continue;
                    }
                    new = if new == NONE {
                        p
                    } else {
                        let (mut a, mut b) = (p, new);
                        while a != b {
                            while post[a] < post[b] {
                                a = idom[a];
                            }
                            while post[b] < post[a] {
                                b = idom[b];
                            }
                        }
                        a
                    };
                }
                if new != NONE && idom[x] != new {
                    idom[x] = new;
                    changed = true;
                }
            }
        }
        let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
        for x in 1..n {
            if idom[x] != NONE {
                kids[idom[x]].push(x);
            }
        }
        let (mut tin, mut tout) = (vec![0u32; n], vec![0u32; n]);
        let mut t = 0u32;
        let mut stack: Vec<(usize, usize)> = vec![(0, 0)];
        tin[0] = 0;
        while let Some(&mut (x, ref mut k)) = stack.last_mut() {
            if *k < kids[x].len() {
                let y = kids[x][*k];
                *k += 1;
                t += 1;
                tin[y] = t;
                stack.push((y, 0));
            } else {
                tout[x] = t;
                stack.pop();
            }
        }
        let reached = idom.iter().map(|d| *d != NONE).collect();
        Some(Dominators { at, tin, tout, reached })
    }

    /// WHICH OF `qs` HAVE A DERIVATION THAT DOES NOT USE `f`, by existence
    /// and not by which derivation is canonical, so the answer is the same
    /// under any renaming of the symbols. A fact no higher than `f` other
    /// than `f` has one: its least derivation stays below `f`. So the search
    /// goes down from `qs` through the facts higher than `f` only: first
    /// along one least derivation, which settles a premise unless it meets
    /// `f`; then, for the premises that met it, by a least fixpoint over
    /// every firing of that part of the graph. `height` is the memo of
    /// `heights`, holding everything below `f`; a fact missing from it has
    /// no derivation at all.
    pub fn founded_without(&self, f: FactId, qs: &[FactId], height: &Heights) -> HashSet<FactId> {
        let hf = height[&f];
        let above = |g: FactId| height.get(&g).is_none_or(|h| *h > hf);
        let mut ok: HashSet<FactId> = HashSet::new();
        let mut slow: Vec<FactId> = Vec::new();
        'q: for &q in qs {
            let mut stack = vec![q];
            let mut seen: HashSet<FactId> = HashSet::new();
            while let Some(g) = stack.pop() {
                if g == f {
                    slow.push(q);
                    continue 'q;
                }
                if !above(g) || !seen.insert(g) {
                    continue;
                }
                let Some(ps) = self.least_firing(g, height) else {
                    slow.push(q);
                    continue 'q;
                };
                stack.extend(ps.iter().filter_map(|p| if let Prem::Fact(x) = p.kind() { Some(x) } else { None }));
            }
            ok.insert(q);
        }
        if slow.is_empty() {
            return ok;
        }
        let mut region: Vec<FactId> = Vec::new();
        let mut at: HashMap<FactId, usize> = HashMap::new();
        let mut stack = slow.clone();
        while let Some(g) = stack.pop() {
            if g == f || !above(g) || !height.contains_key(&g) || at.contains_key(&g) {
                continue;
            }
            at.insert(g, region.len());
            region.push(g);
            stack.extend(self.fact_premises(g));
        }
        let mut open: Vec<(usize, usize)> = Vec::new();
        let mut users: Vec<Vec<usize>> = vec![Vec::new(); region.len()];
        let mut queue: Vec<usize> = Vec::new();
        for (i, &g) in region.iter().enumerate() {
            for n in self.chain(g) {
                let ps = self.prems_of(&n);
                let mut need: Vec<usize> = Vec::new();
                let mut dead = false;
                for p in ps {
                    let Prem::Fact(x) = p.kind() else { continue };
                    if x == f || !height.contains_key(&x) {
                        dead = true;
                        break;
                    }
                    if above(x) {
                        need.push(at[&x]);
                    }
                }
                if dead {
                    continue;
                }
                let k = open.len();
                open.push((i, need.len()));
                if need.is_empty() {
                    queue.push(i);
                }
                for j in need {
                    users[j].push(k);
                }
            }
        }
        let mut done = vec![false; region.len()];
        while let Some(i) = queue.pop() {
            if done[i] {
                continue;
            }
            done[i] = true;
            for &k in &users[i] {
                open[k].1 -= 1;
                if open[k].1 == 0 && !done[open[k].0] {
                    queue.push(open[k].0);
                }
            }
        }
        for q in slow {
            if at.get(&q).is_some_and(|i| done[*i]) {
                ok.insert(q);
            }
        }
        ok
    }

    // ------------------------------------------------------------- measure

    /// Bytes this store holds, by table. Reported per fact beside the JS
    /// number for the same case, which is the whole point of the exercise.
    pub fn bytes(&self) -> Vec<(&'static str, usize)> {
        let idx: usize = self
            .idx
            .values()
            .map(|v| {
                v.capacity() * std::mem::size_of::<(Sym, KeyRun)>()
                    + v.iter()
                        .map(|(_, r)| {
                            (r.canon.capacity()
                                + r.arrived.capacity()
                                + r.loose.capacity()
                                + r.staged.capacity())
                                * 4
                                + r.by_pat.as_ref().map(|m| m.values().map(PatIndex::bytes).sum::<usize>()).unwrap_or(0)
                        })
                        .sum::<usize>()
            })
            .sum::<usize>()
            + self.idx.capacity() * 48;
        let (tends, tsks, tcons, targs) = self.facts.tups.bytes();
        vec![
            (
                "recs",
                self.facts.recs.capacity() * std::mem::size_of::<FactRec>(),
            ),
            ("tup_ends", tends),
            ("tup_sks", tsks),
            ("tup_cons", tcons),
            ("args", targs),
            ("by_tup", (self.facts.by_tup.capacity() + self.facts.next.capacity()) * 4),
            ("idx", idx),
            ("wit_head", self.wit_head.capacity() * 4),
            ("wit_nodes", self.wits.capacity() * std::mem::size_of::<WitNode>()),
            ("wit_prems", self.prem_arena.capacity() * std::mem::size_of::<PremRef>()),
            ("wit_fired", self.fired.capacity() * 9),
        ]
    }
}

/// A node of the quorum height graph: a fact, derivation `k` of member `j` of open cell `i`, or open cell `i`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum QNode {
    Fact(FactId),
    Member(usize, usize, usize),
    Cell(usize),
}

struct QFiring {
    head: QNode,
    open: usize,
    best: u32,
}

struct QGraph {
    firings: Vec<QFiring>,
    users: HashMap<QNode, Vec<usize>>,
    heap: BinaryHeap<Reverse<(u32, QNode)>>,
}

fn push_scope(r: &FactRec, out: &mut String) {
    out.push(' ');
    out.push_str(if r.tick_scope() { "tick" } else { "timeless" });
    out.push(' ');
    out.push_str(if r.base() { "base" } else { "drv" });
    if r.frozen() {
        out.push_str(" frozen");
    }
}

fn pat_sig(h: &Heap, pos: &[usize], args: &[Term], out: &mut Vec<Term>) -> bool {
    out.clear();
    for &p in pos {
        match args.get(p) {
            Some(&a) if h.is_ground(a) => out.push(a),
            _ => return false,
        }
    }
    true
}


/// Two columns written at disjoint places from several threads (`Store::support_many`).
struct Shared((*mut Option<bool>, *mut (u32, bool)));
unsafe impl Sync for Shared {}
impl Shared {
    /// SAFETY: no other thread writes `k`, and `k` is in bounds.
    unsafe fn put(&self, k: usize, v: Option<bool>, l: (u32, bool)) {
        unsafe {
            *self.0 .0.add(k) = v;
            *self.0 .1.add(k) = l;
        }
    }
    /// SAFETY: as `put`.
    unsafe fn last(&self, k: usize, last: bool) {
        unsafe { (*self.0 .1.add(k)).1 = last };
    }
}

/// The firings of a fact walked to tell a new one; past them, told by their hashes (`Store::fired`).
const SHORT_CHAIN: usize = 8;

fn firing_hash(id: FactId, rule: Sym, prems: &[PremRef]) -> u64 {
    let mut f = Fx::default();
    (id, rule, prems).hash(&mut f);
    f.finish()
}

fn run_in(idx: &mut Runs, rel: Sym, persp: Sym) -> &mut KeyRun {
    &mut idx.get_mut(&rel).unwrap().iter_mut().find(|(q, _)| *q == persp).unwrap().1
}

/// The widest index of a pattern narrower than `mask`: it serves `mask` with a superset.
/// The index, of those whose columns a probe binds, with the most distinct keys: the fewest rows read per probe. By
/// the count of columns, a key from a small table of constants (a field name) was taken over the node beside it.
fn narrower(bp: &ArgIndex, mask: u32) -> Option<u32> {
    let sub = bp.iter().filter(|(m, _)| *m & mask == **m);
    if crate::brk!("narrower_by_columns" => true; false) {
        return sub.map(|(m, _)| *m).max_by_key(|m| (m.count_ones(), *m));
    }
    sub.max_by_key(|(m, ix)| (ix.keys(), m.count_ones(), **m)).map(|(m, _)| *m)
}

/// The values of `pos` that the index `by_val` reads, in its order.
fn sub_vals(by_val: &PatIndex, pos: &[usize], vals: &[Term]) -> Vec<Term> {
    by_val.pos.iter().map(|q| vals[pos.iter().position(|x| x == q).unwrap()]).collect()
}

fn hits(facts: &Facts, loose: &[FactId], by_val: &PatIndex, vals: &[Term], limit: usize) -> Option<Vec<FactId>> {
    let mut out = Vec::new();
    if !by_val.get(facts, vals, &mut out, limit) {
        return None;
    }
    out.extend(loose.iter().copied().filter(|&k| facts.alive(k)));
    (out.len() <= limit).then_some(out)
}

/// FxHash's step. Terms, symbols and fact ids are already numbers, so
/// SipHash's resistance buys nothing on the hot tables; the final rotation
/// brings the well-mixed high bits down to where the table takes its index.
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);

impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0xf135_7aea_2e62_a9c5);
    }
    fn write_u32(&mut self, n: u32) {
        self.write_u64(n as u64);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
}

/// THE FACTS A WATCHER IS TOLD OF (`rofl serve`'s `watch`): each fact of a watched relation that came or went since
/// the watcher was last told, by its id, and whether it held before it was first touched. A key and an id are in
/// bijection (`find_rec`), so a fact taken out and derived again is touched twice under one id and holds as it held:
/// no change. What it costs is the facts of the watched relations an operation touched, not the relations.
#[derive(Default)]
pub struct Tap {
    /// the watched relations, each in one book or (`None`) in all
    pub sel: Vec<(Sym, Option<Sym>)>,
    /// each fact touched: whether it held before
    pub seen: FxMap<FactId, bool>,
    /// a whole evaluation ran since the watcher was last told (`clear_derived`)
    pub whole: bool,
    /// what was seen in a store the world left for another (`Session::cool_round`): by key, the relation, the book,
    /// the row as `rows` writes it, whether it held before and whether it held when the world left it
    pub left: HashMap<String, (String, String, serde_json::Value, bool, bool)>,
}

/// The slot of a store's `Tap`: a fork, a scratch world or a thawed file starts with none.
#[derive(Default)]
pub struct TapSlot(pub Option<Box<Tap>>);

impl Clone for TapSlot {
    fn clone(&self) -> Self {
        TapSlot(None)
    }
}

impl TapSlot {
    #[inline]
    fn touch(&mut self, id: FactId, rel: Sym, persp: Sym, held: bool) {
        if let Some(t) = self.0.as_mut() {
            if t.sel.iter().any(|(r, b)| *r == rel && b.is_none_or(|b| b == persp)) {
                t.seen.entry(id).or_insert(held);
            }
        }
    }
}

pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;
pub type FxSet<K> = HashSet<K, BuildHasherDefault<Fx>>;

/// `factKey` (src/store.ts:47) for a head that may not be a record yet.
///
/// THE ONE PLACE A KEY IS SPELLED. `Store.write_key` is this with a `FactId`
/// resolved to its three parts, and staging calls it directly because a
/// `@next` conclusion has no record until the boundary installs it. The module
/// note says the spelling is kept as an ORDER and never as a field; that holds
/// only while there is a single spelling, so staging borrows this one rather
/// than growing a second.
pub fn write_fact_key(h: &Heap, rel: Sym, persp: Sym, args: &[Term], out: &mut String) {
    out.push_str(h.name(rel));
    out.push('[');
    out.push_str(h.name(persp));
    out.push_str("](");
    write_arg_list(h, args, out);
    out.push(')');
}

pub fn fact_key(h: &Heap, rel: Sym, persp: Sym, args: &[Term]) -> String {
    let mut k = String::new();
    write_fact_key(h, rel, persp, args, &mut k);
    k
}

/// `h.canon_term(resolve(t, s))`, written without building the term.
pub fn canon_under(h: &Heap, t: Term, s: &Subst, out: &mut String) {
    let t = crate::term::walk(h, t, s);
    match t.kind() {
        TermK::Func(i) => {
            out.push_str(h.name(h.fname(i)));
            out.push('(');
            for (k, a) in h.fargs(i).iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                canon_under(h, *a, s, out);
            }
            out.push(')');
        }
        _ => h.canon_term(t, out),
    }
}

pub fn write_arg_list(h: &Heap, args: &[Term], out: &mut String) {
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        h.canon_term(*a, out);
    }
}

/// A fact's arguments as its key spells them, closing parenthesis included:
/// the rendering `cmp_args_rendered` compares without producing, kept to hold
/// that comparison to it.
#[cfg(test)]
fn write_args(h: &Heap, args: &[Term], out: &mut String) {
    write_arg_list(h, args, out);
    out.push(')');
}

/// `cmp_js(write_args(a), write_args(b))` WITHOUT WRITING EITHER, stopping at
/// the first byte that differs.
///
/// WHY. The eight-byte sortkey settles most comparisons, but facts that share
/// their first eight bytes -- every history value of one join cell,
/// `comp(n7, set(n7,n8,...))` -- fell to rendering BOTH argument lists whole,
/// and a large set value is long. Measured 2026-09-30 on a 300-node chain as
/// one `union` component: 52% of the evaluation inside `absorb`, stacks in
/// `canon_term` under this function (facts/findings.rofl, join scale).
///
/// HOW. Each side is a stream of the chunks `canon_term` would push, produced
/// lazily from a stack of pending terms. Bytes are compared until the first
/// difference; two sides about to render the SAME hash-consed term skip it
/// whole, since the prefix so far is equal and so is what follows. The byte
/// order is JavaScript's UTF-16 order whenever the differing bytes are ASCII;
/// otherwise the two differing characters are compared by their UTF-16
/// encodings, which is exact because everything before them is equal.
pub fn cmp_args_rendered(h: &Heap, a: &[Term], b: &[Term]) -> Ordering {
    let mut x = Render::new(h, a);
    let mut y = Render::new(h, b);
    loop {
        if x.rest().is_empty() && y.rest().is_empty() {
            if let (Some(RItem::Term(p)), Some(RItem::Term(q))) = (x.stack.last(), y.stack.last()) {
                if p == q {
                    x.stack.pop();
                    y.stack.pop();
                    continue;
                }
            }
        }
        let (ex, ey) = (!x.fill(), !y.fill());
        match (ex, ey) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            _ => {}
        }
        let (bx, by) = (x.rest().as_bytes(), y.rest().as_bytes());
        let n = bx.len().min(by.len());
        match bx[..n].iter().zip(&by[..n]).position(|(p, q)| p != q) {
            None => {
                x.pos += n;
                y.pos += n;
            }
            Some(i) => {
                if bx[i] < 0x80 && by[i] < 0x80 {
                    return bx[i].cmp(&by[i]);
                }
                // Back to the start of the character; the bytes before `i`
                // are equal and whole characters on both sides.
                let mut j = i;
                while j > 0 && (bx[j] & 0xC0) == 0x80 {
                    j -= 1;
                }
                let cx = x.rest()[j..].chars().next().unwrap();
                let cy = y.rest()[j..].chars().next().unwrap();
                let (mut ux, mut uy) = ([0u16; 2], [0u16; 2]);
                return cx.encode_utf16(&mut ux).cmp(&cy.encode_utf16(&mut uy));
            }
        }
    }
}

enum RItem {
    Term(Term),
    Lit(&'static str),
}

/// One side of `cmp_args_rendered`: the chunks `write_args` would push, in
/// order, one at a time.
struct Render<'h> {
    h: &'h Heap,
    stack: Vec<RItem>,
    /// The current chunk: borrowed from the heap, or owned for the
    /// renderings a name is not (an integer, a JSON-quoted string).
    lit: &'h str,
    own: String,
    owned: bool,
    pos: usize,
}

impl<'h> Render<'h> {
    fn new(h: &'h Heap, args: &[Term]) -> Self {
        let mut stack = Vec::with_capacity(args.len() * 2 + 1);
        stack.push(RItem::Lit(")"));
        for (i, t) in args.iter().enumerate().rev() {
            stack.push(RItem::Term(*t));
            if i > 0 {
                stack.push(RItem::Lit(","));
            }
        }
        Render { h, stack, lit: "", own: String::new(), owned: false, pos: 0 }
    }
    #[inline]
    fn rest(&self) -> &str {
        if self.owned {
            &self.own[self.pos..]
        } else {
            &self.lit[self.pos..]
        }
    }
    fn set_lit(&mut self, s: &'h str) {
        self.lit = s;
        self.owned = false;
        self.pos = 0;
    }
    /// Make the current chunk non-empty; false when the rendering is over.
    fn fill(&mut self) -> bool {
        while self.rest().is_empty() {
            match self.stack.pop() {
                None => return false,
                Some(RItem::Lit(s)) => self.set_lit(s),
                Some(RItem::Term(t)) => match t.kind() {
                    TermK::Var(v) => {
                        self.own.clear();
                        self.own.push('?');
                        self.own.push_str(self.h.name(v));
                        self.owned = true;
                        self.pos = 0;
                    }
                    TermK::Int(v) => {
                        self.own.clear();
                        self.own.push_str(&v.to_string());
                        self.owned = true;
                        self.pos = 0;
                    }
                    TermK::Str(s) => {
                        self.own.clear();
                        crate::term::json_string(self.h.name(s), &mut self.own);
                        self.owned = true;
                        self.pos = 0;
                    }
                    TermK::Atom(a) => self.set_lit(self.h.name(a)),
                    TermK::Func(i) => {
                        self.stack.push(RItem::Lit(")"));
                        let args = self.h.fargs(i);
                        for (k, t) in args.iter().enumerate().rev() {
                            self.stack.push(RItem::Term(*t));
                            if k > 0 {
                                self.stack.push(RItem::Lit(","));
                            }
                        }
                        self.stack.push(RItem::Lit("("));
                        self.set_lit(self.h.name(self.h.fname(i)));
                    }
                },
            }
        }
        true
    }
}

/// The eight-byte order prefix, built WITHOUT rendering the whole key.
///
/// A first version called `write_args` and threw the string away, which is one
/// full rendering per fact at insert time — the very cost the numeric identity
/// exists to avoid. `Sink` stops accepting bytes once it has eight, so the walk
/// abandons the term as soon as the prefix is decided. Zero means "not all
/// ASCII in the first eight bytes", and forces the full comparison, which is
/// what keeps the fast path honest about JavaScript's UTF-16 string order.
struct Sink {
    b: [u8; 8],
    n: usize,
    ascii: bool,
}

impl Sink {
    #[inline]
    fn full(&self) -> bool {
        self.n == 8 || !self.ascii
    }
    fn put(&mut self, s: &str) {
        for c in s.bytes() {
            if self.n == 8 {
                return;
            }
            if c >= 0x80 {
                self.ascii = false;
                return;
            }
            self.b[self.n] = c;
            self.n += 1;
        }
    }
}

fn sink_term(h: &Heap, t: Term, out: &mut Sink) {
    if out.full() {
        return;
    }
    match t.kind() {
        TermK::Var(v) => {
            out.put("?");
            out.put(h.name(v));
        }
        TermK::Int(v) => out.put(&v.to_string()),
        TermK::Str(x) => {
            let mut s = String::new();
            crate::term::json_string(h.name(x), &mut s);
            out.put(&s);
        }
        TermK::Atom(a) => out.put(h.name(a)),
        TermK::Func(i) => {
            out.put(h.name(h.fname(i)));
            out.put("(");
            for (k, a) in h.fargs(i).to_vec().iter().enumerate() {
                if out.full() {
                    return;
                }
                if k > 0 {
                    out.put(",");
                }
                sink_term(h, *a, out);
            }
            out.put(")");
        }
    }
}

fn args_sortkey(h: &Heap, args: &[Term]) -> u64 {
    let mut sink = Sink {
        b: [0; 8],
        n: 0,
        ascii: true,
    };
    for (i, a) in args.iter().enumerate() {
        if sink.full() {
            break;
        }
        if i > 0 {
            sink.put(",");
        }
        sink_term(h, *a, &mut sink);
    }
    sink.put(")");
    if !sink.ascii {
        return 0;
    }
    u64::from_be_bytes(sink.b)
}

/// A goal literal's key with its free variables left as they stand
/// (`resolvedLitKey`, src/engine.ts:240).
pub fn resolved_lit_key(
    h: &mut Heap,
    rel: Sym,
    persp: Term,
    args: &[Term],
    s: &Subst,
    out: &mut String,
) {
    out.push_str(h.name(rel));
    out.push('[');
    let p = crate::term::walk(h, persp, s);
    h.canon_term(p, out);
    out.push_str("](");
    let resolved: Vec<Term> = args
        .iter()
        .map(|a| crate::term::resolve(h, *a, s))
        .collect();
    for (i, a) in resolved.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        h.canon_term(*a, out);
    }
    out.push(')');
}

/// A projection tuple as `canonical_state` spells it: `(a,b)`.
pub fn tuple_text(h: &Heap, ts: &[Term]) -> String {
    let mut o = String::from("(");
    for (i, t) in ts.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        h.canon_term(*t, &mut o);
    }
    o.push(')');
    o
}

const _: () = assert!(std::mem::size_of::<PremRef>() == 4 && std::mem::size_of::<FactRec>() == 12 && std::mem::size_of::<WitNode>() == 20);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::term::Heap;

    fn world() -> (Heap, Store, Sym, Sym, Term) {
        let mut h = Heap::default();
        let p = h.intern("p");
        let m = h.intern("main");
        let a = h.atom("a");
        (h, Store::new(), p, m, a)
    }

    /// A COMPACTION KEEPS THE ORDER OF A FACT'S FIRINGS (f_compact_wits_reverses_a_firing_list).
    #[test]
    fn compacting_the_witness_arena_keeps_firing_order() {
        let (mut h, mut s, p, m, a) = world();
        let b = h.atom("b");
        s.add(&h, p, m, &[a], 0);
        s.add(&h, p, m, &[b], 0);
        let kept = s.find(p, m, &[a]).unwrap();
        let junk = s.find(p, m, &[b]).unwrap();
        for i in 0..6 {
            let rule = h.intern(&format!("k{i}"));
            s.support(kept, Witness { rule, tick: 0, prems: vec![PremRef::Fact(junk)] });
        }
        for i in 0..2000 {
            let rule = h.intern(&format!("g{i}"));
            s.support(junk, Witness { rule, tick: 0, prems: vec![PremRef::Fact(kept)] });
        }
        s.retire(junk);
        assert!(s.wits.len() > 2 * s.wits_live + 1024, "the arena must be due for compaction");
        let order = s.supports_of(&h, kept);
        assert_eq!(order.len(), 6);
        let state = s.canonical_state(&h);
        let before = s.wits.len();
        s.compact_wits();
        assert!(s.wits.len() < before, "the compaction must have run");
        assert_eq!(s.supports_of(&h, kept), order);
        assert_eq!(s.canonical_state(&h), state);
    }

    /// WHAT THE CANONICAL MERGE COSTS AS A GROUP GETS BIG, printed rather than
    /// asserted. `cargo test -p rofl --release -- --ignored --nocapture merge`.
    ///
    /// WHY IT EXISTS. `absorb` sorts each round's arrivals and merges them into
    /// the group's canonical run, so `cmp_args` is on the evaluation path and
    /// not only on the export path — and `Tuples.sks` is the eight-byte cache
    /// that keeps that comparison off the string renderer. The port corpus
    /// cannot price it: its groups hold six to twelve facts, so a proposal to
    /// delete the cache measured "no change" there and would have been read as
    /// "the cache is free to remove". The regime the storage work is ABOUT has
    /// groups of millions — one `defines(File, Symbol)` over a real repository
    /// is a single group — and this is the only instrument that reaches it.
    ///
    /// Rounds are simulated the way the evaluator produces them: a batch of
    /// arrivals, then a read that forces the merge.
    #[test]
    #[ignore]
    fn canonical_merge_at_group_size() {
        for (n, rounds) in [(10_000usize, 20usize), (100_000, 20), (1_000_000, 20)] {
            let mut h = Heap::default();
            let p = h.intern("p");
            let m = h.intern("main");
            // Distinct atoms, so no two facts share a tuple and every comparison
            // is a real one — the worst case, and the one a large group is.
            let atoms: Vec<Term> = (0..n).map(|i| h.atom(&format!("v{i:09}"))).collect();
            let mut s = Store::new();
            let per = n / rounds;
            let t0 = std::time::Instant::now();
            for r in 0..rounds {
                for a in atoms.iter().skip(r * per).take(per) {
                    s.add(&h, p, m, &[*a], 0);
                }
                s.rel_persp(&h, p, m);
            }
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            let parts = s.bytes();
            let sks = parts.iter().find(|(k, _)| *k == "tup_sks").unwrap().1;
            let total: usize = parts.iter().map(|(_, v)| v).sum();
            println!(
                "group {n:>9}  {rounds} rounds  merge {ms:>9.1} ms   \
sks {:>10} B ({:>4.1}% of {})",
                sks,
                100.0 * sks as f64 / total as f64,
                total
            );
        }
    }

    /// The streamed comparison is the rendered one, over terms chosen to hit
    /// every way two renderings part: a name that is a prefix of another
    /// (`f(` against `fa`), a delimiter against a letter, negative and
    /// multi-digit integers, quoted strings with escapes, variables, and
    /// characters on both sides of the BMP, where UTF-8 byte order and
    /// JavaScript's UTF-16 order disagree.
    #[test]
    fn streamed_argument_order_is_the_rendered_order() {
        let mut h = Heap::default();
        let names = ["a", "aB", "a!", "f", "fa", "set", "iv", "n1", "n10", "n2", "\u{e000}x", "\u{1f600}", "é", "zz"];
        let mut leaves: Vec<Term> = Vec::new();
        for n in names {
            leaves.push(h.atom(n));
            leaves.push(h.string(n));
            leaves.push(h.var(n));
        }
        for v in [-10i64, -1, 0, 1, 2, 10, 12, 100, (1i64 << 60) - 1, -(1i64 << 60)] {
            leaves.push(Term::int(v));
        }
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize
        };
        let mut pool = leaves.clone();
        for _ in 0..400 {
            let arity = next() % 4;
            let args: Vec<Term> = (0..arity).map(|_| pool[next() % pool.len()]).collect();
            let name = names[next() % names.len()];
            let t = h.mkf_named(name, &args);
            pool.push(t);
        }
        let render = |h: &Heap, a: &[Term]| {
            let mut s = String::new();
            write_args(h, a, &mut s);
            s
        };
        for _ in 0..20_000 {
            let la = next() % 3;
            let a: Vec<Term> = (0..la).map(|_| pool[next() % pool.len()]).collect();
            // Half the time b shares a prefix of a, so long equal runs occur.
            let b: Vec<Term> = if next() % 2 == 0 {
                let mut b = a.clone();
                if !b.is_empty() && next() % 2 == 0 {
                    let k = next() % b.len();
                    b[k] = pool[next() % pool.len()];
                }
                if next() % 3 == 0 {
                    b.push(pool[next() % pool.len()]);
                }
                b
            } else {
                (0..next() % 3).map(|_| pool[next() % pool.len()]).collect()
            };
            let want = cmp_js(&render(&h, &a), &render(&h, &b));
            assert_eq!(cmp_args_rendered(&h, &a, &b), want, "{} vs {}", render(&h, &a), render(&h, &b));
        }
    }

    #[test]
    fn a_removed_and_re_added_fact_keeps_its_id_and_its_key() {
        // The invariant the whole revival rests on, and the reason a held
        // `PremRef::Fact` still spells the string it spelled before.
        let (h, mut s, p, m, a) = world();
        assert!(s.add(&h, p, m, &[a], 0));
        let id = s.get(p, m, &[a]).unwrap();
        let key = s.key(&h, id);
        s.clear_derived(None);
        assert!(!s.alive(id));
        assert_eq!(s.get(p, m, &[a]), None);
        assert!(s.add(&h, p, m, &[a], 0));
        assert_eq!(s.get(p, m, &[a]), Some(id));
        assert_eq!(s.key(&h, id), key);
        assert_eq!(s.len_ids(), 1, "the record arena grew a second copy");
        assert_eq!(s.fact_count(), 1);
    }

    #[test]
    fn a_revived_record_takes_the_new_flags_and_not_the_old() {
        // `canonicalState` prints the scope and the base bit, so a flag left
        // over from the record's previous life is OBSERVABLE.
        let (h, mut s, p, m, a) = world();
        s.add(&h, p, m, &[a], F_TICK);
        let id = s.get(p, m, &[a]).unwrap();
        assert!(s.rec(id).tick_scope());
        s.clear_derived(None);
        s.add(&h, p, m, &[a], 0);
        assert!(!s.rec(id).tick_scope());
        assert!(!s.rec(id).dead());
    }

    #[test]
    fn facts_that_share_an_argument_tuple_share_its_storage() {
        let (mut h, mut s, p, m, a) = world();
        let q = h.intern("q");
        let other = h.intern("other");
        s.add(&h, p, m, &[a], F_BASE);
        s.add(&h, q, m, &[a], F_BASE);
        s.add(&h, p, other, &[a], F_BASE);
        assert_eq!(s.fact_count(), 3);
        assert_eq!(s.tuple_count(), 1);
    }

    /// A LAYER ANSWERS AS A COPY WOULD, and its base answers as it did: the
    /// same writes on a frozen world's clone and on a plain copy of it give
    /// the same state, the base is untouched, and so is a sibling layer.
    #[test]
    fn a_layer_answers_as_a_copy_would_and_leaves_its_base_alone() {
        let (mut h, mut s, p, m, _) = world();
        let (q, rule) = (h.intern("q"), h.intern("r1"));
        let v: Vec<Term> = (0..40).map(|i| h.atom(&format!("v{i:02}"))).collect();
        for i in 0..40 {
            let (e, _) = s.put(&h, p, m, &[v[i], v[(i + 1) % 40]], F_BASE);
            let (d, _) = s.put(&h, q, m, &[v[i]], 0);
            s.support(d, Witness { rule, tick: 0, prems: vec![PremRef::Fact(e)] });
        }
        s.arg_matches(&h, p, Some(m), 2, &[0], &[v[3]]);
        let (copy_h, copy) = (h.clone(), s.clone());
        h.freeze();
        s.freeze(&h);
        let base = s.canonical_state(&h);
        let writes = |h: &mut Heap, s: &mut Store| {
            s.clear_derived(None);
            let w: Vec<Term> = (0..20).map(|i| h.atom(&format!("w{i:02}"))).collect();
            for i in 0..20 {
                let (e, _) = s.put(h, p, m, &[w[i], v[i]], F_BASE);
                let (d, _) = s.put(h, q, m, &[v[2 * i]], 0);
                s.support(d, Witness { rule, tick: 0, prems: vec![PremRef::Fact(e)] });
            }
            let gone = s.get(p, m, &[v[5], v[6]]).unwrap();
            s.remove_many(&[gone]);
            let hit = s.arg_matches(h, p, Some(m), 2, &[0], &[v[7]]);
            let all = s.arg_matches(h, p, Some(m), 2, &[1], &[v[7]]);
            (hit, all, s.rel_persp(h, p, m), s.canonical_state(h))
        };
        let (mut lh, mut layer) = (h.clone(), s.clone());
        let (mut ch, mut copied) = (copy_h, copy);
        let done = writes(&mut lh, &mut layer);
        assert_eq!(done, writes(&mut ch, &mut copied));
        assert_eq!(s.canonical_state(&h), base);
        let (mut sh, mut sibling) = (h.clone(), s.clone());
        let x = sh.atom("x");
        sibling.add(&sh, q, m, &[x], F_BASE);
        writes(&mut sh, &mut sibling);
        assert_eq!(s.canonical_state(&h), base);
        assert_eq!(layer.canonical_state(&lh), done.3);
    }

    #[test]
    fn a_flag_bit_never_reaches_the_tuple_id() {
        // FactRec packs both into one word; this is the boundary that packing
        // put there.
        let r = FactRec::new(7, 9, TUP_MASK, F_BASE | F_FROZEN | F_TICK | F_DEAD);
        assert_eq!(r.tup(), TUP_MASK);
        assert_eq!(r.flags(), F_BASE | F_FROZEN | F_TICK | F_DEAD);
        assert_eq!(std::mem::size_of::<FactRec>(), 12);
    }
}
