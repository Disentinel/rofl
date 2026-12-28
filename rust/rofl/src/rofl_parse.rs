//! A hand-written recursive-descent parser for ROFL, over `rofl_lex`'s tokens.
//!
//! WRITTEN FROM THE RULES. Every production of `examples/ring1/ring1.rofl` is
//! quoted above the function that implements it, and the shape of the tree is
//! the shape those rules build. ring1 stays the SPECIFICATION; `src/parser.ts`
//! is the ORACLE, since ring1 agrees with it on 41 of 41 files with 0 refused,
//! and it is far cheaper to ask.
//!
//! THE OUTPUT FORMAT IS THE TEST'S, NOT THE HOST'S. Reproducing `canonClause`
//! here would tie this file to a TypeScript printer for no reason. It emits an
//! unambiguous s-expression instead, and the gate produces the same form from
//! `parseProgram`'s own output — so the comparison is between two TREES and
//! neither side owns the format.
use crate::rofl_lex::{tokens, Span, Tok};
use crate::term::{Heap, Sym, TermK};
use crate::walk::{listed, say, Piece};

/// THE PARSER BUILDS ENGINE TERMS, NOT ITS OWN.
///
/// It used to carry a `String` per atom, per variable and per functor name,
/// and `program::to_clause` then interned every one of them into the heap —
/// so every name in a program was allocated once by the parser and hashed
/// again by the bridge.
///
/// WHAT COLLAPSING THEM WAS ACTUALLY WORTH, measured by running the old build
/// and the new one CONCURRENTLY on one machine, four times: 5 to 7 per cent
/// off a whole load and about 10 per cent off the parse-and-convert front end.
/// Real, reproducible, and an order of magnitude less than the share table
/// suggested — interning fell from 59 per cent of a load to 1, which looks
/// like a saving of three fifths and is a saving of a twentieth, because THE
/// WORK DID NOT VANISH, IT MOVED into the phase that now does it. A share says
/// where the time goes. Only a paired absolute says what was saved.
///
/// So the case for this is mostly structural and only a little arithmetic:
/// there is one representation of a name instead of two, `to_term` and
/// `Session::lit_terms` are gone, and `to_clause` is left doing the job it
/// always meant to do. It costs the parser a `&mut Heap`, which is the honest
/// price for there being no second representation to keep in step.
pub use crate::term::Term;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Book { Bare, Named(Sym), Var(Sym) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tense { Now, Init, Next }

#[derive(Clone, Debug, PartialEq)]
pub struct Lit { pub rel: Sym, pub book: Book, pub args: Vec<Term>, pub tense: Tense }

#[derive(Clone, Debug, PartialEq)]
pub enum Elem { Pos(Lit), Neg(Lit), Builtin(Sym, Term, Term), Agg(AggSrc) }

/// A body aggregate as the SOURCE writes it: `res is op(vals ; keys : body)`.
#[derive(Clone, Debug, PartialEq)]
pub struct AggSrc { pub op: Sym, pub res: Term, pub vals: Vec<Term>, pub keys: Vec<Term>, pub body: Vec<Elem> }

impl Elem {
    /// Every term the element writes at its top level, and inside an
    /// aggregate every term it writes anywhere: a literal's arguments (not
    /// its book), a builtin's two sides, an aggregate's result, values, keys
    /// and inner body.
    pub fn terms(&self) -> Vec<Term> {
        match self {
            Elem::Pos(l) | Elem::Neg(l) => l.args.clone(),
            Elem::Builtin(_, a, b) => vec![*a, *b],
            Elem::Agg(a) => {
                let mut out = vec![a.res];
                out.extend(a.vals.iter().chain(a.keys.iter()).copied());
                for e in &a.body {
                    out.extend(e.terms());
                }
                out
            }
        }
    }
    /// Every literal the element reads, an aggregate's inner ones included.
    pub fn lits(&self) -> Vec<&Lit> {
        match self {
            Elem::Pos(l) | Elem::Neg(l) => vec![l],
            Elem::Builtin(..) => Vec::new(),
            Elem::Agg(a) => a.body.iter().flat_map(|e| e.lits()).collect(),
        }
    }
    /// The same element with every term mapped.
    pub fn map_terms(&self, f: &dyn Fn(Term) -> Term) -> Elem {
        let lit = |l: &Lit| Lit { rel: l.rel, book: l.book, tense: l.tense, args: l.args.iter().map(|a| f(*a)).collect() };
        match self {
            Elem::Pos(l) => Elem::Pos(lit(l)),
            Elem::Neg(l) => Elem::Neg(lit(l)),
            Elem::Builtin(op, a, b) => Elem::Builtin(*op, f(*a), f(*b)),
            Elem::Agg(a) => Elem::Agg(AggSrc {
                op: a.op,
                res: f(a.res),
                vals: a.vals.iter().map(|t| f(*t)).collect(),
                keys: a.keys.iter().map(|t| f(*t)).collect(),
                body: a.body.iter().map(|e| e.map_terms(f)).collect(),
            }),
        }
    }
}

/// A term as source text: a variable by its name, everything else as
/// `canon_term` writes it.
const ARITH: [&str; 5] = ["+", "-", "*", "/", "mod"];

pub fn src_term(h: &Heap, t: Term, out: &mut String) {
    let of = |t: Term| match t.kind() {
        TermK::Func(i) => Some((h.name(h.fname(i)), h.fargs(i))),
        _ => None,
    };
    let arith = |t: Term| of(t).is_some_and(|(n, a)| a.len() == 2 && ARITH.contains(&n));
    out.push_str(&say(t, |t| match of(t) {
        // (arithmetic as written, `LT - 4`, so that the text read back is the same rule)
        Some((n, a)) if arith(t) => {
            let operand = |t: Term| if arith(t) { vec![Piece::Text("(".into()), Piece::Node(t), Piece::Text(")".into())] } else { vec![Piece::Node(t)] };
            [operand(a[0]), vec![Piece::Text(format!(" {n} "))], operand(a[1])].concat()
        }
        Some((n, a)) => listed(format!("{n}("), a.iter().copied(), ")"),
        None => vec![Piece::Text(match t.kind() {
            TermK::Var(v) if h.name(v).starts_with("_$") => "_".into(),
            TermK::Var(v) => h.name(v).into(),
            _ => h.canon(t),
        })],
    }));
}

/// A literal as source text with its book: `parent[tree](F, X)`.
pub fn lit_book_src(h: &Heap, l: &Lit) -> String {
    let o = lit_src(h, l);
    match l.book {
        Book::Named(b) => o.replacen('(', &format!("[{}](", h.name(b)), 1),
        Book::Var(v) => o.replacen('(', &format!("[{}](", h.name(v)), 1),
        Book::Bare => o,
    }
}

/// A bare literal as source text: `ast_child(P, _, _, C)`.
pub fn lit_src(h: &Heap, l: &Lit) -> String {
    let mut o = format!("{}(", h.name(l.rel));
    for (k, t) in l.args.iter().enumerate() {
        if k > 0 {
            o.push_str(", ");
        }
        src_term(h, *t, &mut o);
    }
    o.push(')');
    o
}

/// A lattice declaration as source text: `lattice dist(A, C, min D)`, or a
/// tag's, `tag cost(A, C, tropical T)`.
pub fn decl_text(h: &Heap, c: &Clause) -> String {
    if let Some(st) = &c.structure {
        if let (Some(e), Some(w)) = (&st.source, &st.cond) {
            return format!("{} {} of {} where {}", h.name(st.kind), lit_book_src(h, &c.head), lit_book_src(h, e), lit_book_src(h, w));
        }
        let mut o = format!("{} {}(", h.name(st.kind), h.name(c.head.rel));
        for (k, t) in c.head.args.iter().enumerate() {
            if k > 0 {
                o.push_str(", ");
            }
            if let Some(r) = st.roles[k] {
                o.push_str(h.name(r));
                o.push(' ');
            }
            src_term(h, *t, &mut o);
        }
        o.push(')');
        if let Some(cl) = st.closure {
            o.push_str(" closure ");
            o.push_str(h.name(cl));
        }
        if let Some(src) = &st.source {
            o.push_str(" is ");
            o.push_str(&lit_src(h, src));
        }
        return o;
    }
    if let (Some(kind), Some(dirs)) = (c.lattice, &c.ord) {
        let n = c.head.args.len();
        let mut o = format!("{} {}(", h.name(kind), h.name(c.head.rel));
        for (k, t) in c.head.args.iter().enumerate() {
            if k > 0 {
                o.push_str(", ");
            }
            if k + dirs.len() >= n {
                o.push_str(h.name(dirs[k + dirs.len() - n]));
                o.push(' ');
            }
            src_term(h, *t, &mut o);
        }
        o.push(')');
        return o;
    }
    let mut o = format!("{} {}(", if c.tag { "tag" } else { "lattice" }, h.name(c.head.rel));
    let n = c.head.args.len();
    for (k, t) in c.head.args.iter().enumerate() {
        if k > 0 {
            o.push_str(", ");
        }
        if k + 1 == n {
            if let Some(op) = c.lattice {
                o.push_str(h.name(op));
                o.push(' ');
            }
        }
        src_term(h, *t, &mut o);
    }
    o.push(')');
    if let Some(n) = c.widen {
        o.push_str(&format!(" widen {n}"));
    }
    o
}

/// A clause as a kept world records it, one a line: a plain rule as source text, which `edit` takes back out, and
/// anything else as `show` writes it.
pub fn rule_line(h: &Heap, c: &Clause) -> String {
    let plain = !c.want && c.structure.is_none() && c.ord.is_none() && c.dom.is_none() && c.lattice.is_none() && !c.tag && !c.body.is_empty() && matches!(c.head.tense, Tense::Now | Tense::Next);
    if !plain {
        return show(h, c);
    }
    let next = if c.head.tense == Tense::Next { "@next" } else { "" };
    format!("{}{next} :- {}.", lit_book_src(h, &c.head), c.body.iter().map(|e| src_elem(h, e)).collect::<Vec<_>>().join(", "))
}

/// A body element as source text, which is how a reader who has no phrase for
/// it is shown it.
pub fn src_elem(h: &Heap, e: &Elem) -> String {
    let mut o = String::new();
    let terms = |ts: &[Term], o: &mut String| {
        for (k, t) in ts.iter().enumerate() {
            if k > 0 {
                o.push_str(", ");
            }
            src_term(h, *t, o);
        }
    };
    let lit = |l: &Lit, o: &mut String| {
        o.push_str(h.name(l.rel));
        match l.book {
            Book::Bare => {}
            Book::Named(b) | Book::Var(b) => {
                o.push('[');
                o.push_str(h.name(b));
                o.push(']');
            }
        }
        o.push('(');
        terms(&l.args, o);
        o.push(')');
    };
    match e {
        Elem::Pos(l) => lit(l, &mut o),
        Elem::Neg(l) => {
            o.push_str("not ");
            lit(l, &mut o);
        }
        Elem::Builtin(op, a, b) => {
            src_term(h, *a, &mut o);
            o.push(' ');
            o.push_str(h.name(*op));
            o.push(' ');
            src_term(h, *b, &mut o);
        }
        // a threshold is `at_least(N, X : body)`: N is its threshold, not a result
        Elem::Agg(a) if h.name(a.op) == "at_least" => {
            o.push_str("at_least(");
            src_term(h, a.res, &mut o);
            o.push_str(", ");
            terms(&a.vals, &mut o);
            o.push_str(" : ");
            o.push_str(&a.body.iter().map(|x| src_elem(h, x)).collect::<Vec<_>>().join(", "));
            o.push(')');
        }
        Elem::Agg(a) => {
            src_term(h, a.res, &mut o);
            o.push_str(" is ");
            o.push_str(h.name(a.op));
            o.push('(');
            terms(&a.vals, &mut o);
            if !a.keys.is_empty() {
                o.push_str(" ; ");
                terms(&a.keys, &mut o);
            }
            o.push_str(" : ");
            o.push_str(&a.body.iter().map(|x| src_elem(h, x)).collect::<Vec<_>>().join(", "));
            o.push(')');
        }
    }
    o
}

/// The nine operations. Words, not keywords: `count` is an aggregate only in
/// the position `aggelem` gives it.
pub const AGG_OPS: &[&str] = &["count", "sum", "min", "max", "or", "and", "median", "quantile", "rank"];
/// The operations a lattice declaration may name: the aggregate words, which
/// the door judges, and the joins, which only a declaration can name.
pub const LATTICE_OPS: &[&str] = &["count", "sum", "min", "max", "or", "and", "median", "quantile", "rank", "union", "hull", "bitor"];
/// The builtins that are words: `X is E`, and the join reads `E in S`,
/// `A subset S` (docs/aggregates.md, "The join lattice, as built").
/// The semirings a tag declaration may name (docs/aggregates.md, "Tags, as
/// built"): words, names everywhere else.
pub const TAG_ALGS: &[&str] = &["tropical", "viterbi", "trust", "counting"];
pub const WORD_OPS: &[&str] = &["is", "in", "subset"];

fn word_ops() -> &'static [&'static str] {
    brk!("word_ops_is_only" => &WORD_OPS[..1]; WORD_OPS)
}

/// The kinds of declared data structure (docs/data-structures.md) with the
/// role words each marks its arguments by: words, names elsewhere.
pub const STRUCTURE_KINDS: &[(&str, &[&str])] = &[("function", &["to"]), ("tree", &[]), ("alias", &[]), ("view", &[]), ("graph", &[])];

/// A declared data structure: its kind, per head argument the role word that
/// marks it (`None` for a key position), for a tree the relation it is the
/// closure of, and for an alias the literal it is (`alias ast_in(P, C) is ast_child(P, _, _, C)`).
#[derive(Clone, Debug, PartialEq)]
pub struct Structure { pub kind: Sym, pub roles: Vec<Option<Sym>>, pub closure: Option<Sym>, pub source: Option<Lit>, pub cond: Option<Lit> }

/// A clause, or a lattice declaration: `lattice dist(A, C, min D).` is the
/// head `dist(A, C, D)` with no body and `lattice` the operation `min`;
/// `lattice p(K, hull I) widen 3.` declares a widening forced after three
/// improvements of a cell (`widen`). `pareto r(K, min C, max T).` is the same
/// shape with `lattice` the kind (`pareto` or `lex`) and `ord` the direction
/// of each of the last arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct Clause { pub head: Lit, pub body: Vec<Elem>, pub lattice: Option<Sym>, pub widen: Option<i64>, pub tag: bool, pub dom: Option<Lit>, pub ord: Option<Vec<Sym>>, pub structure: Option<Structure>, pub want: bool }

pub struct Parser<'a> {
    src: &'a [char],
    /// Where names go. Held mutably for the length of the parse, which is what
    /// lets a token become a `Sym` without becoming a `String` first.
    h: &'a mut Heap,
    /// ONE buffer, reused for every token. `text` built a fresh `String` per
    /// token — including for the several comparisons that only ever ask
    /// whether a token IS a particular word and threw the answer away.
    buf: String,
    toks: Vec<Span>,
    at: usize,
    /// `_` becomes a fresh variable and the counter is CLAUSE-LOCAL, which
    /// `src/parser.ts` notes is what makes a clause content-addressed: the same
    /// clause written twice must canonicalise the same way.
    fresh: usize,
}

/// `tok_text(I, J, S) :- tok(I, J), src(Src), L is J - I + 1,
///                       S is str_sub(Src, I, L).`
/// One of the three host primitives the generator found by refusing: the rules
/// decide WHERE a name is and the host reads WHAT it says.
impl<'a> Parser<'a> {
    fn text(&self, s: &Span) -> String { self.src[s.start..=s.end].iter().collect() }
    /// A token's text, interned, with no `String` in between beyond one buffer
    /// that is reused for the whole parse.
    fn sym(&mut self, s: &Span) -> Sym {
        self.buf.clear();
        self.buf.extend(&self.src[s.start..=s.end]);
        self.h.syms.intern(&self.buf)
    }
    /// Does a token read as this word? Compared in place, because asking the
    /// question used to allocate the answer.
    fn text_is(&self, s: &Span, w: &str) -> bool {
        let n = s.end - s.start + 1;
        if n != w.chars().count() { return false; }
        self.src[s.start..=s.end].iter().copied().eq(w.chars())
    }
    /// A refusal with where it was met: line, column and the token, and the operator the text most likely meant.
    fn said_at(&self, why: String) -> String {
        let Some(t) = self.toks.get(self.at).or(self.toks.last()) else { return why };
        let line = 1 + self.src[..t.start].iter().filter(|c| **c == '\n').count();
        let col = t.start - self.src[..t.start].iter().rposition(|c| *c == '\n').map_or(0, |n| n + 1) + 1;
        let token: String = self.src[t.start..=t.end].iter().collect();
        let after_eq = self.at > 0 && self.toks[self.at - 1].tok == Tok::Op("eq") && self.toks[self.at - 1].end + 1 == t.start;
        let hint = match (after_eq, t.tok) {
            (true, Tok::Op("lt")) => ": `=<` is no operator, write `<=`",
            (true, Tok::Op("gt")) => ": `=>` is no operator, write `>=`",
            _ => "",
        };
        format!("line {line}, column {col}, at `{token}`: {why}{hint}")
    }
    fn peek(&self) -> Option<&Span> { self.toks.get(self.at) }
    fn peek_at(&self, k: usize) -> Option<&Span> { self.toks.get(self.at + k) }
    fn bump(&mut self) -> Option<Span> { let t = self.toks.get(self.at).copied(); if t.is_some() { self.at += 1; } t }
    fn is_punct(&self, k: usize, name: &str) -> bool {
        match self.peek_at(k) { Some(s) => matches!(s.tok, Tok::Punct(n) if n == name), None => false }
    }
    fn eat_punct(&mut self, name: &str) -> bool {
        if self.is_punct(0, name) { self.at += 1; true } else { false }
    }
    /// A word whose text is exactly this.
    fn is_word(&self, k: usize, w: &str) -> bool {
        match self.peek_at(k) { Some(s) if s.tok == Tok::Word => self.text_is(s, w), _ => false }
    }
    /// `keyword(I) :- kw_not(I).` — and nothing else is one, which is why
    /// `is` and `mod` can still be read as ordinary names.
    fn is_keyword(&self, k: usize) -> bool { self.is_word(k, "not") }

    fn word_kind(&self, s: &Span) -> WordKind {
        let c = self.src[s.start];
        if c == '_' && s.start == s.end { WordKind::Wild }
        else if c == '$' || c.is_ascii_lowercase() { WordKind::Ident }
        else if c == '_' || c.is_ascii_uppercase() { WordKind::Var }
        else if c.is_ascii_digit() { WordKind::Int }
        else { WordKind::Ident }
    }
}

/// What a term begins with, read: all of it, or a compound's name and its `(`.
enum Read { Whole(Term), Open(Sym) }

#[derive(PartialEq)]
enum WordKind { Ident, Var, Int, Wild }

/// The control character a `\uXXXX` escape names, `at` the index of its `u`; else the four characters read.
pub(crate) fn control_escape(b: &[char], at: usize) -> Result<char, String> {
    let hex: String = b.get(at + 1..at + 5).map(|h| h.iter().collect()).unwrap_or_default();
    u32::from_str_radix(&hex, 16).ok()
        .filter(|n| hex.len() == 4 && hex.chars().all(|c| c.is_ascii_hexdigit()) && *n < 0x20)
        .and_then(char::from_u32)
        .ok_or(hex)
}

/// The magnitude of an integer literal, refused outside the term range
/// [-2^60, 2^60). It was `parse::<i64>().unwrap_or(0)`, so a literal past i64
/// read as ZERO (f_an_integer_literal_past_i64_reads_as_zero), and one past
/// 2^60 was truncated by `Term::int` in a release build.
pub fn int_literal(digits: &str, negated: bool) -> P<i64> {
    let limit: i64 = 1 << 60;
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("'{digits}' is neither a number nor a name"));
    }
    match digits.parse::<i64>() {
        Ok(v) if brk!("int_literal_wide" => v <= limit; v < limit || (negated && v == limit)) => Ok(v),
        _ => Err(format!("integer literal out of range (\u{b1}2^60): {}{digits}", if negated { "-" } else { "" })),
    }
}

type P<T> = Result<T, String>;

impl<'a> Parser<'a> {
    /// `term(I, J, A) :- identtok(I, J), not keyword(I), tok_name(I, J, A).`
    /// `term(I, J, $var(S)) :- vartok(I, J), tok_text(I, J, S), not wildtok(I).`
    /// `term(I, I, wild(I)) :- wildtok(I).`
    /// `term(I, J, int(S)) :- inttok(I, J), tok_text(I, J, S).`
    /// `term(I, K, negint(S)) :- arithtok(I, I, minus), nexttok(I, J), inttok(J, K), ...`
    /// `term(I, J, str(S)) :- strtok(I, J), tok_text(I, J, S).`
    /// `term(I, C, comp(N, A)) :- identtok(I, J), not keyword(I), tok_name(I, J, N),
    ///                           nexttok(J, K), p(K, lpar), args, p(C, rpar).`
    ///
    /// READ WITH A STACK OF ITS OWN: a fact's term may be as deep as the rules that made it went, and a run by ticks
    /// reads back what the one before wrote.
    fn term(&mut self) -> P<Term> {
        let mut up: Vec<(Sym, Vec<Term>)> = Vec::new();
        loop {
            let read = brk!("args_are_expressions" => if up.is_empty() { self.term_start()? } else { Read::Whole(self.expr()?) }; self.term_start()?);
            let mut t = match read {
                Read::Whole(t) => t,
                Read::Open(name) => {
                    up.push((name, Vec::new()));
                    continue;
                }
            };
            loop {
                let Some((name, mut args)) = up.pop() else { return Ok(t) };
                args.push(t);
                if self.eat_punct("comma") {
                    up.push((name, args));
                    break;
                }
                if !self.eat_punct("rpar") {
                    // the TypeScript parser's words, so a fixture can
                    // name the refusal once for both engines
                    let got = match self.peek() { Some(t) => { let t = *t; self.text(&t) } None => "end of input".to_string() };
                    return Err(format!("term: `{}(` is not closed: expected ')', got '{got}'", self.h.name(name)));
                }
                t = self.h.mkf(name, &args);
            }
        }
    }

    /// A term that is no compound, or a compound's name and its `(`.
    fn term_start(&mut self) -> P<Read> {
        let s = *self.peek().ok_or("term: end of input")?;
        let whole: P<Term> = match s.tok {
            Tok::Str => {
                self.at += 1;
                // `strtok`'s span runs quote to quote, so the text carries them
                // and the escapes are still written. `src/tokens.ts` decodes
                // five and REFUSES the rest by name, so this refuses too rather
                // than passing an unknown escape through as itself.
                let inner = &self.src[s.start..=s.end];
                let mut out = String::with_capacity(inner.len());
                let mut k = 1;
                while k + 1 < inner.len() {
                    if inner[k] == '\\' {
                        let e = *inner.get(k + 1).ok_or("string: a trailing backslash")?;
                        // what `canon_term` writes is read back: a control character leaves as `\b`, `\f` or `\u00XX`
                        if e == 'u' {
                            out.push(control_escape(inner, k + 1).map_err(|hex| format!("string: \\u is a control character as the renderer writes it, \\u0000 to \\u001f, not \\u{hex}"))?);
                            k += 6;
                            continue;
                        }
                        out.push(match e {
                            'n' => '\n', 't' => '\t', 'r' => '\r', '\\' => '\\', '"' => '"', 'b' => '\u{8}', 'f' => '\u{c}',
                            _ => return Err(format!("string: unknown escape \\{e}; the escapes are \\n \\t \\r \\b \\f \\uXXXX \\\\ \\\"")),
                        });
                        k += 2;
                    } else { out.push(inner[k]); k += 1; }
                }
                Ok(self.h.string(&out))
            }
            Tok::Arith("minus") => {
                // a minus DIRECTLY before an integer is a negative literal and
                // not an operator; anything else is not a term at all
                match self.peek_at(1) {
                    Some(n) if n.tok == Tok::Word && self.word_kind(n) == WordKind::Int => {
                        let n = *n;
                        self.at += 2;
                        let d = self.text(&n);
                        Ok(Term::int(-int_literal(&d, true)?))
                    }
                    _ => Err("term: a lone minus is not a term".into()),
                }
            }
            Tok::Word => {
                match self.word_kind(&s) {
                    WordKind::Wild => {
                        self.at += 1;
                        // The counter is CLAUSE-LOCAL, which is what makes a
                        // clause content-addressed: the same clause written
                        // twice must canonicalise the same way.
                        use std::fmt::Write;
                        self.buf.clear();
                        let _ = write!(self.buf, "_${}", self.fresh);
                        self.fresh += 1;
                        Ok(Term::var(self.h.syms.intern(&self.buf)))
                    }
                    WordKind::Var => { self.at += 1; let v = self.sym(&s); Ok(Term::var(v)) }
                    WordKind::Int => {
                        self.at += 1;
                        let d = self.text(&s);
                        Ok(Term::int(int_literal(&d, false)?))
                    }
                    WordKind::Ident => {
                        // A KEYWORD IS NOT A RELATION NAME; IN ARGUMENT POSITION
                        // IT IS JUST A WORD. `relbook` below keeps the
                        // rejection, which is where the ambiguity actually
                        // lives: `not` starting a body element is negation and
                        // can never be a relation. Inside `args` there is no
                        // body element to confuse it with, so rejecting here
                        // only made the two hosts disagree about a grammar —
                        // `p(not, bare).` loaded on the TypeScript side and was
                        // refused here, and the first world to write a word it
                        // found in a comment down as an atom (33 406 rows of
                        // rofl-lint census) was refused WHOLE by one engine.
                        let name = self.sym(&s);
                        self.at += 1;
                        if self.eat_punct("lpar") {
                            // A COMPOUND HAS AN ARGUMENT, as `src/parser.ts`
                            // `term` reads it: `p()` is a nullary literal, never
                            // a term. Taken as a compound of none, `unknown(q())`
                            // and `shrug(q(), _, _)` named a term no atom `q`
                            // ever is, and matched nothing where the TypeScript
                            // engine refused the text.
                            if brk!("nullary_compound_term" => false; self.is_punct(0, "rpar")) {
                                return Err("expected a term, got ')'".into());
                            }
                            if self.eat_punct("rpar") { return Ok(Read::Whole(self.h.mkf(name, &[]))); }
                            return Ok(Read::Open(name));
                        }
                        Ok(Term::atom(name))
                    }
                }
            }
            _ => Err("term: not the start of one".into()),
        };
        whole.map(Read::Whole)
    }

    /// `args(I, J, cons(T, nil)) :- term(I, J, T).`
    /// `args(I, J2, cons(T, R)) :- term(I, J, T), p(K, comma), args(I2, J2, R).`
    /// A NULLARY LITERAL IS `p()`, and this engine must accept exactly what the
    /// TypeScript one does. The corpus is diffed byte for byte on
    /// `canonicalState`, and since `scripts/kernel_grep.ts` was deleted on
    /// 2026-09-10 that comparison is what holds the `semantics as data` duty —
    /// so a grammar the two hosts disagree about is the one change that can
    /// quietly unmake it. Changed here in the same commit as `src/parser.ts`
    /// for that reason and no other.
    ///
    /// AN ARGUMENT IS A TERM, NOT AN EXPRESSION, as the two rules above say and
    /// as `src/parser.ts` `termList` reads it. This read `expr` for a while, so
    /// `Y is min(X + 1, 5)` evaluated here and `p(f(X + 1))` stored the
    /// structure `f(+(X, 1))`, while the TypeScript engine refused both
    /// (f_the_rust_parser_read_an_expression_as_an_argument).
    fn args(&mut self) -> P<Vec<Term>> {
        if self.is_punct(0, "rpar") { return Ok(vec![]); }
        let mut out = vec![brk!("args_are_expressions" => self.expr()?; self.term()?)];
        while self.eat_punct("comma") { out.push(brk!("args_are_expressions" => self.expr()?; self.term()?)); }
        Ok(out)
    }

    /// `prim(I, J, T) :- term(I, J, T).`
    /// `prim(I, C, T) :- p(I, lpar), expr(S, E, T), p(C, rpar).`
    fn prim(&mut self) -> P<Term> {
        if self.is_punct(0, "lpar") {
            self.at += 1;
            let t = self.expr()?;
            if !self.eat_punct("rpar") { return Err("prim: unclosed parenthesis".into()); }
            return Ok(t);
        }
        self.term()
    }

    /// `mul` and `expr` are the same shape and LEFT-associative: the rules
    /// write `mul(I, C, op(..)) :- mul(I, J, L), mulop, prim(S, C, R)`, so the
    /// recursion is on the LEFT and a loop is its imperative twin.
    fn mul(&mut self) -> P<Term> {
        let mut l = self.prim()?;
        while let Some(op) = self.arith_op(&["star", "slash"], &["mod"]) {
            let r = self.prim()?;
            // `op(OpS, L, R)` is ring1's INTERNAL shape and its own host turns
            // it into a functor named by the operator; `src/parser.ts` builds
            // that functor directly. The oracle is the host, so this does too —
            // a difference between two intermediate forms is not a difference
            // between two answers.
            l = self.h.mkf(op, &[l, r]);
        }
        Ok(l)
    }
    fn expr(&mut self) -> P<Term> {
        let mut l = self.mul()?;
        while let Some(op) = self.arith_op(&["plus", "minus"], &[]) {
            let r = self.mul()?;
            l = self.h.mkf(op, &[l, r]);
        }
        Ok(l)
    }
    /// `plusminus(plus). plusminus(minus). timesdiv(star). timesdiv(slash). timesdiv(mod).`
    fn arith_op(&mut self, syms: &[&str], words: &[&str]) -> Option<Sym> {
        let s = *self.peek()?;
        if let Tok::Arith(name) = s.tok {
            if syms.contains(&name) { self.at += 1; return Some(self.sym(&s)); }
            if name == "mod" && words.contains(&"mod") { self.at += 1; return Some(self.sym(&s)); }
        }
        if s.tok == Tok::Word && words.iter().any(|w| self.text_is(&s, w)) {
            self.at += 1;
            return Some(self.sym(&s));
        }
        None
    }
}

impl<'a> Parser<'a> {
    /// `relbook(I, J, A, bare) :- identtok(I, J), not keyword(I), tok_name(I, J, A).`
    /// `relbook(I, R, A, BA)   :- ident `[` ident `]`.`
    /// `relbook(I, R, A, var(BS)) :- ident `[` Var `]`.`
    fn relbook(&mut self) -> P<(Sym, Book)> {
        let s = *self.peek().ok_or("relbook: end of input")?;
        if s.tok != Tok::Word || self.word_kind(&s) != WordKind::Ident || self.is_keyword(0) {
            return Err("relbook: not a relation name".into());
        }
        let rel = self.sym(&s);
        self.at += 1;
        if !self.eat_punct("lbrack") { return Ok((rel, Book::Bare)); }
        let b = *self.peek().ok_or("relbook: unclosed book")?;
        if b.tok != Tok::Word { return Err("relbook: the book is not a name".into()); }
        let book = match self.word_kind(&b) {
            WordKind::Var => Book::Var(self.sym(&b)),
            _ => Book::Named(self.sym(&b)),
        };
        self.at += 1;
        if !self.eat_punct("rbrack") { return Err("relbook: unclosed book".into()); }
        Ok((rel, book))
    }

    /// `lit0(I, C, R, Bk, A) :- relbook(I, J, R, Bk), p(K, lpar), args, p(C, rpar).`
    /// `tmark(I, E, init|now|next) :- p(I, at), kw_*(J), word(J, E).`
    /// `lit(I, C, lit(R, Bk, A, now)) :- lit0(...), not tensed(C).`
    /// `lit(I, C2, lit(R, Bk, A, T))  :- lit0(...), tmark(K, C2, T).`
    fn lit(&mut self) -> P<Lit> {
        let (rel, book) = self.relbook()?;
        if !self.eat_punct("lpar") { return Err(format!("lit: `{}` has no argument list", self.h.name(rel))); }
        let args = self.args()?;
        if !self.eat_punct("rpar") { return Err(format!("lit: `{}(` is not closed", self.h.name(rel))); }
        let mut tense = Tense::Now;
        if self.is_punct(0, "at") {
            let t = match () {
                _ if self.is_word(1, "init") => Some(Tense::Init),
                _ if self.is_word(1, "now") => Some(Tense::Now),
                _ if self.is_word(1, "next") => Some(Tense::Next),
                _ => None,
            };
            if let Some(t) = t { self.at += 2; tense = t; }
        }
        Ok(Lit { rel, book, args, tense })
    }

    /// `belem(I, C, L) :- lit(I, C, L).`
    /// `belem(I, C, not(L)) :- kw_not(I), word(I, J), lit(K, C, L).`
    /// `belem(I, C, builtin(OpS, cons(L, cons(R, nil)))) :-
    ///      expr(I, J, L), optok(K1, K2, Op), expr(S, C, R).`
    fn belem(&mut self) -> P<Elem> {
        if self.is_word(0, "not") {
            self.at += 1;
            return Ok(Elem::Neg(self.lit()?));
        }
        // A builtin and a literal both begin with a term, so the decision is
        // made by what FOLLOWS. Try the literal first and fall back, which is
        // what `not tensed(C)` does for the tense and what a Datalog reader
        // does everywhere: the rules are a SET and order is the host's problem.
        // A REWIND MUST RESTORE THE WILDCARD COUNTER TOO. `src/parser.ts` warns
        // that each pass CONSUMES wildcards, so a rewind that only restores the
        // token position renames every `_` after it and two identical clauses
        // stop canonicalising alike.
        // `ident ( )` IS A NULLARY LITERAL AND MUST BE TAKEN BEFORE THE
        // EXPRESSION ATTEMPT, for the reason `src/parser.ts` records: a
        // positive body literal is tried as an expression first, and an
        // expression reaches `term`, which demands an argument. Measured on
        // the TypeScript side, `flag()` in a body died with `expected a term`
        // while `not flag()` parsed, because the negation arm takes `lit`
        // directly. Two tokens of lookahead decide it; nothing else is
        // `ident ( )`.
        if self.is_word(0, "at_least") && self.is_colon_call() {
            return self.threshold();
        }
        if self.is_punct(1, "lpar") && self.is_punct(2, "rpar") {
            return Ok(Elem::Pos(self.lit()?));
        }
        let save = self.at;
        let save_fresh = self.fresh;
        if let Ok(l) = self.lit() {
            if !self.at_operator() { return Ok(Elem::Pos(l)); }
        }
        self.at = save;
        self.fresh = save_fresh;
        let l = self.expr()?;
        let is_at = self.at;
        let op = self.take_operator().ok_or("belem: neither a literal nor a comparison")?;
        if self.h.name(op) == "is" && self.is_agg_call() {
            // THE RESULT IS ONE TERM ENDING AT `is`, read again from where the
            // left side began, so `N+1 is count(...)` is refused rather than
            // read as a builtin's expression.
            let after = self.at;
            self.at = save;
            self.fresh = save_fresh;
            let res = self.term()?;
            if self.at != is_at {
                return Err("an aggregate's result is a variable or a constant, not an expression".into());
            }
            self.at = after;
            return self.agg(res);
        }
        let r = self.expr()?;
        Ok(Elem::Builtin(op, l, r))
    }

    /// `op(` with a colon at depth one before the matching `)`.
    fn is_agg_call(&self) -> bool {
        AGG_OPS.iter().any(|w| self.is_word(0, w)) && self.is_colon_call()
    }

    /// `word(` with a colon at depth one before the matching `)`.
    fn is_colon_call(&self) -> bool {
        if !self.is_punct(1, "lpar") {
            return false;
        }
        let mut depth = 0i32;
        for s in &self.toks[self.at + 1..] {
            match s.tok {
                Tok::Punct("lpar") | Tok::Punct("lbrack") => depth += 1,
                Tok::Punct("rpar") | Tok::Punct("rbrack") => {
                    depth -= 1;
                    if depth == 0 { return false; }
                }
                Tok::Punct("colon") if depth == 1 => return true,
                Tok::Punct("dot") => return false,
                _ => {}
            }
        }
        false
    }

    /// `aggelem := term 'is' aggop '(' termlist [ ';' termlist ] ':' body ')'`
    ///
    /// `belem(I, C, $agg(Op, Res, Vals, Keys, Body)) :- term(I, J, Res),
    ///     ... kw_is(K) ... aggop(K2, K3, Op), ... p(L, lpar), args(S, E, Vals),
    ///     aggkeys(E, E2, Keys), ... p(D, colon), ... body(B0, BE, Body), ... p(C, rpar).`
    /// `aggkeys(E, E, $nil) :- args(_, E, _).`
    /// `aggkeys(E, E2, Keys) :- nexttok(E, M), p(M, semi), nexttok(M, S), args(S, E2, Keys).`
    fn agg(&mut self, res: Term) -> P<Elem> {
        let s = self.bump().ok_or("aggregate: end of input")?;
        let op = self.sym(&s);
        if !self.eat_punct("lpar") { return Err("aggregate: expected '('".into()); }
        let vals = self.agg_terms()?;
        let mut keys = Vec::new();
        if self.eat_punct("semi") { keys = self.agg_terms()?; }
        if !self.eat_punct("colon") {
            return Err("aggregate: expected ':' before the aggregate's body".into());
        }
        let body = self.body()?;
        brk!("unclosed" => { let _ = self.eat_punct("rpar"); };
            if !self.eat_punct("rpar") { return Err(format!("aggregate: `{}(` is not closed", self.h.name(op))); });
        Ok(Elem::Agg(brk!("swap" => AggSrc { op, res, vals: keys, keys: vals, body }; AggSrc { op, res, vals, keys, body })))
    }

    /// `thrselem := 'at_least' '(' term ',' termlist ':' body ')'`
    ///
    /// `belem(I, C, $agg(at_least, N, Vals, $nil, Body)) :- identtok(I, I2),
    ///     tok_name(I, I2, at_least), ... p(L, lpar), ... term(S, E0, N), ... p(K, comma),
    ///     ... args(S2, E, Vals), ... p(D, colon), ... body(B0, BE, Body), ... p(C, rpar).`
    /// The threshold is a term, read, never bound: an integer or a variable
    /// bound before it (the load door's rule). The counted terms are the key.
    fn threshold(&mut self) -> P<Elem> {
        let s = self.bump().ok_or("at_least: end of input")?;
        let op = self.sym(&s);
        if !self.eat_punct("lpar") { return Err("at_least: expected '('".into()); }
        if self.is_punct(0, "colon") || self.is_punct(0, "comma") {
            return Err("at_least(N, X : body) needs its threshold N".into());
        }
        let res = self.term()?;
        if matches!(self.peek(), Some(s) if matches!(s.tok, Tok::Arith(_))) || self.is_word(0, "mod") {
            return Err("at_least: the threshold is a term, not an expression: bind N is ... before it".into());
        }
        if !self.eat_punct("comma") {
            return Err("at_least(N, X : body): expected ',' after the threshold".into());
        }
        let vals = self.agg_terms()?;
        if brk!("thr_key_parse" => false; self.is_punct(0, "semi")) {
            return Err("at_least takes no key: the counted terms are the key, at_least(N, K1, K2 : body)".into());
        }
        if !self.eat_punct("colon") {
            return Err("at_least: expected ':' before its body".into());
        }
        let body = self.body()?;
        if !self.eat_punct("rpar") { return Err("at_least: `at_least(` is not closed".into()); }
        Ok(Elem::Agg(AggSrc { op, res, vals, keys: Vec::new(), body }))
    }

    /// Terms, as a literal's arguments are in the rules: an operator after one
    /// means an expression was written where a term stands.
    fn agg_terms(&mut self) -> P<Vec<Term>> {
        if self.is_punct(0, "colon") || self.is_punct(0, "semi") {
            return Err("an aggregate needs at least one term before its separator".into());
        }
        let mut out = vec![self.term()?];
        while self.eat_punct("comma") { out.push(self.term()?); }
        let op_next = matches!(self.peek(), Some(s) if matches!(s.tok, Tok::Arith(_))) || self.is_word(0, "mod");
        if op_next {
            return Err("an aggregate's terms are not expressions: bind W is ... inside its body".into());
        }
        Ok(out)
    }
    fn at_operator(&self) -> bool {
        matches!(self.peek(), Some(s) if matches!(s.tok, Tok::Op(_)) || (s.tok == Tok::Word && word_ops().iter().any(|w| self.text_is(s, w))))
    }
    fn take_operator(&mut self) -> Option<Sym> {
        let s = *self.peek()?;
        if matches!(s.tok, Tok::Op(_)) || (s.tok == Tok::Word && word_ops().iter().any(|w| self.text_is(&s, w))) {
            self.at += 1;
            return Some(self.sym(&s));
        }
        None
    }

    /// `body(I, C, cons(B, nil)) :- belem(I, C, B).`
    /// `body(I, C2, cons(B, R)) :- belem(I, C, B), p(K, comma), body(I2, C2, R).`
    fn body(&mut self) -> P<Vec<Elem>> {
        let mut out = vec![self.belem()?];
        while self.eat_punct("comma") { out.push(self.belem()?); }
        Ok(out)
    }

    /// `kw rel(`: the relation a declaration names, and the words its errors begin with.
    fn decl_open(&mut self, kw: &str) -> P<(Sym, String)> {
        let (rel, book) = self.relbook()?;
        let what = format!("{kw} {}", self.h.name(rel));
        if book != Book::Bare {
            return Err(format!("{what}: a declaration names the relation, not a book"));
        }
        if !self.eat_punct("lpar") {
            return Err(format!("{what}: expected '('"));
        }
        Ok((rel, what))
    }
    /// A declaration's word, when no argument follows it: no comma, `(` or `)` after it.
    fn at_decl_word(&self, words: &[&str]) -> bool {
        words.iter().any(|w| self.is_word(0, w)) && !self.is_punct(1, "comma") && !self.is_punct(1, "rpar") && !self.is_punct(1, "lpar")
    }
    /// `[ term ',' ]* word`: the values before a declaration's operation word, and the word.
    fn decl_op(&mut self, what: &str, words: &[&str], hint: &str) -> P<(Vec<Term>, Sym)> {
        let mut args = Vec::new();
        loop {
            if self.at_decl_word(words) {
                let s = self.bump().ok_or("declaration: end of input")?;
                return Ok((args, self.sym(&s)));
            }
            args.push(self.term()?);
            if !self.eat_punct("comma") {
                return Err(format!("{what}: {hint}"));
            }
        }
    }
    fn decl_rpar(&mut self, what: &str) -> P<()> {
        if !self.eat_punct("rpar") {
            return Err(format!("{what}: `(` is not closed"));
        }
        Ok(())
    }
    fn decl_dot(&mut self, what: &str) -> P<()> {
        if !self.eat_punct("dot") {
            return Err(format!("{what}: the declaration has no closing dot"));
        }
        Ok(())
    }
    /// The head of a declaration, with no body and no shape yet: the caller sets the shape it declares.
    fn decl_clause(rel: Sym, args: Vec<Term>) -> Clause {
        Clause { head: Lit { rel, book: Book::Bare, args, tense: Tense::Now }, body: Vec::new(), lattice: None, widen: None, tag: false, dom: None, ord: None, structure: None, want: false }
    }

    /// `latdecl := 'lattice' ident '(' [ term ',' ]* aggop term ')' [ 'widen' int ] '.'`
    ///
    /// `clause_at(I, D, $lattice(Op, $lit(R, $bare, A, $now)), $nil) :-
    ///     kw_lattice(I), ..., identtok(K, K2), tok_name(K, K2, R), ... p(L, lpar),
    ///     latargs(S, E, Op, A), ... p(C, rpar), ... p(D, dot).`
    /// A word, not a keyword: it declares only when a second name follows it.
    fn lattice_decl(&mut self) -> P<Clause> {
        self.at += 1;
        let (rel, what) = self.decl_open("lattice")?;
        let (mut args, op) = self.decl_op(&what, brk!("lattice_join_unread" => AGG_OPS; LATTICE_OPS), "the last argument is the value, written with its operation: min D, max D, or B, and B, union S, hull I, bitor B")?;
        brk!("lattice_value_dropped" => { self.term()?; }; args.push(self.term()?));
        self.decl_rpar(&what)?;
        // `widen N`: a word, then an integer literal of at least zero
        let mut widen = None;
        if brk!("widen_unread" => false; self.is_word(0, "widen")) {
            self.at += 1;
            let n = match self.peek() {
                Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Int => {
                    let s = *s;
                    self.at += 1;
                    int_literal(&self.text(&s), false)?
                }
                _ => return Err(format!("{what}: `widen` is followed by the number of improvements a cell makes before it is widened, an integer of at least 0")),
            };
            widen = Some(n);
        }
        self.decl_dot(&what)?;
        Ok(Clause { lattice: Some(op), widen, ..Self::decl_clause(rel, args) })
    }

    /// `tagdecl := 'tag' ident '(' [ term ',' ]* tagalg term ')' '.'`
    /// `tagalg  := tropical | viterbi | trust | counting`
    ///
    /// `clause_at(I, D, $tag(Alg, $lit(R, $bare, A, $now)), $nil) :-
    ///     identtok(I, I2), tok_name(I, I2, tag), ... tagargs(S, E, Alg, A), ... p(D, dot).`
    /// A word, not a keyword, as `lattice` is: it declares only when a second
    /// name follows it, so `tag(x, hot).` is still a fact.
    fn tag_decl(&mut self) -> P<Clause> {
        self.at += 1;
        let (rel, what) = self.decl_open("tag")?;
        let (mut args, alg) = self.decl_op(&what, TAG_ALGS, "the last argument is the tag, written with its semiring: tropical T, viterbi P, trust T, counting N")?;
        args.push(self.term()?);
        self.decl_rpar(&what)?;
        self.decl_dot(&what)?;
        Ok(Clause { lattice: Some(alg), tag: true, ..Self::decl_clause(rel, args) })
    }

    /// `orderdecl := ('pareto' | 'lex') ident '(' [ term ',' ]* dir term [ ',' dir term ]* ')' '.'`
    /// `dir       := min | max`
    ///
    /// `clause_at(I, D, $order(Kind, Dirs, $lit(R, $bare, A, $now)), $nil) :-
    ///     identtok(I, I2), tok_name(I, I2, Kind), order_kind(Kind), ... ordargs(S, E, Dirs, A), ... p(D, dot).`
    /// Words, not keywords, as `lattice` is: one declares only when a second
    /// name follows it, so `lex(x).` is still a fact.
    fn order_decl(&mut self) -> P<Clause> {
        let s = self.bump().ok_or("order: end of input")?;
        let kw = self.text(&s);
        let kind = self.sym(&s);
        let (rel, what) = self.decl_open(&kw)?;
        let mut args = Vec::new();
        while !self.at_decl_word(&["min", "max"]) {
            args.push(self.term()?);
            if !self.eat_punct("comma") {
                return Err(format!("{what}: the last arguments are the values the order compares, each written with its direction: min C, max T"));
            }
        }
        let mut dirs = Vec::new();
        loop {
            if !self.at_decl_word(&["min", "max"]) {
                return Err(format!("{what}: every value after the key is written with its direction, min or max, then its variable"));
            }
            let s = self.bump().ok_or("order: end of input")?;
            dirs.push(self.sym(&s));
            args.push(self.term()?);
            if !self.eat_punct("comma") {
                break;
            }
        }
        self.decl_rpar(&what)?;
        self.decl_dot(&what)?;
        Ok(Clause { lattice: Some(kind), ord: Some(dirs), ..Self::decl_clause(rel, args) })
    }

    /// `structdecl := 'function' ident '(' [ role ] term [ ',' [ role ] term ]* ')' '.'`
    /// `role       := 'to'`
    ///
    /// `clause_at(I, D, $structure(Kind, Roles, $lit(R, $bare, A, $now)), $nil) :-
    ///     identtok(I, I2), tok_name(I, I2, Kind), struct_kind(Kind), ... strargs(S, E, Roles, A), ... p(D, dot).`
    /// Words, not keywords, as `lattice` is: one declares only when a second
    /// name follows it, so `function(x).` is still a fact. An argument without
    /// a role is part of the key.
    fn structure_decl(&mut self, words: &'static [&'static str]) -> P<Clause> {
        let s = self.bump().ok_or("structure: end of input")?;
        let kw = self.text(&s);
        let kind = self.sym(&s);
        let (rel, what) = self.decl_open(&kw)?;
        let (mut args, mut roles) = (Vec::new(), Vec::new());
        loop {
            roles.push(if self.at_decl_word(words) { let s = self.bump().ok_or("structure: end of input")?; Some(self.sym(&s)) } else { None });
            args.push(self.term()?);
            if !self.eat_punct("comma") {
                break;
            }
        }
        self.decl_rpar(&what)?;
        let mut closure = None;
        if self.is_word(0, "closure") {
            self.bump();
            if !matches!(self.peek(), Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Ident) {
                return Err(format!("{what}: `closure` names the relation that holds each node and every ancestor of it"));
            }
            let s = self.bump().ok_or("structure: end of input")?;
            closure = brk!("tree_closure_dropped" => None; Some(self.sym(&s)));
        }
        let mut source = None;
        if self.h.name(kind) == "alias" {
            if !self.is_word(0, "is") {
                return Err(format!("{what}: an alias names the relation it reads: alias {}(P, C) is ast_child(P, _, _, C)", self.h.name(rel)));
            }
            self.bump();
            let l = self.lit().map_err(|e| format!("{what}: `is` is followed by the literal the alias reads ({e})"))?;
            if l.book != Book::Bare || l.tense != Tense::Now {
                return Err(format!("{what}: an alias reads a relation, not a book or a tick"));
            }
            source = Some(l);
        }
        self.decl_dot(&what)?;
        Ok(Clause { structure: Some(Structure { kind, roles, closure, source, cond: None }), ..Self::decl_clause(rel, args) })
    }

    /// `nearestdecl := 'nearest' lit 'of' lit 'where' lit '.'`: `nearest R[b](A, D) of E[e](A, D) where S[s](A).`, the
    /// nearest proper ancestor `A` of `D` along the edges `E` that `S` holds of (docs/data-structures.md).
    fn nearest_decl(&mut self) -> P<Clause> {
        let s = self.bump().ok_or("nearest: end of input")?;
        let kind = self.sym(&s);
        let head = self.lit()?;
        let what = format!("nearest {}", self.h.name(head.rel));
        let shape = "nearest R(A, D) of E(A, D) where S(A)";
        if !self.is_word(0, "of") {
            return Err(format!("{what}: `of` names the edges walked up: {shape}"));
        }
        self.bump();
        let edge = self.lit().map_err(|e| format!("{what}: `of` is followed by the edges, a literal ({e})"))?;
        if !self.is_word(0, "where") {
            return Err(format!("{what}: `where` names what the ancestor is: {shape}"));
        }
        self.bump();
        let cond = self.lit().map_err(|e| format!("{what}: `where` is followed by a literal ({e})"))?;
        self.decl_dot(&what)?;
        let roles = vec![None; head.args.len()];
        Ok(Clause { head, structure: Some(Structure { kind, roles, closure: None, source: Some(edge), cond: Some(cond) }), ..Self::decl_clause(kind, Vec::new()) })
    }

    /// `domrule := lit '<=' lit ':-' body '.'` (docs/aggregates.md,
    /// "Subsumption, as built"): the head on the left is dominated by the one
    /// on the right wherever the body holds.
    ///
    /// `clause_at(I, D, $dominance(H, G), B) :- lit(I, C, H), nexttok(C, K),
    ///     optok(K, K2, le), nexttok(K2, S0), lit(S0, C2, G), nexttok(C2, N),
    ///     neck(N, N2), nexttok(N2, S), body(S, E, B), nexttok(E, D), p(D, dot).`
    fn dominance(&mut self, head: Lit) -> P<Clause> {
        self.at += 1;
        let what = self.h.name(head.rel).to_string();
        let dom = self.lit().map_err(|e| format!("dominance {what}: the right of `<=` is the fact that dominates, a literal ({e})"))?;
        if !matches!(self.peek(), Some(s) if s.tok == Tok::Neck) {
            return Err(format!("dominance {what}: `<=` is followed by the dominating fact and `:-` the condition under which it dominates"));
        }
        self.at += 1;
        let body = self.body()?;
        if !self.eat_punct("dot") {
            return Err(format!("dominance {what}: the rule has no closing dot"));
        }
        Ok(Clause { head, body, lattice: None, widen: None, tag: false, dom: Some(dom), ord: None, structure: None, want: false })
    }

    /// `clause_at(I, D, L, nil) :- lit(I, C, L), p(D, dot).`
    /// `clause_at(I, D, H, B)   :- lit(I, C, H), neck(K, K2), body, p(D, dot).`
    fn clause(&mut self) -> P<Clause> {
        self.fresh = 0;
        if self.is_word(0, "lattice") && matches!(self.peek_at(1), Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Ident) {
            return self.lattice_decl();
        }
        if brk!("tag_unread" => false; self.is_word(0, "tag")) && matches!(self.peek_at(1), Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Ident) {
            return self.tag_decl();
        }
        if brk!("order_unread" => false; (self.is_word(0, "pareto") || self.is_word(0, "lex")) && matches!(self.peek_at(1), Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Ident)) {
            return self.order_decl();
        }
        if self.is_word(0, "nearest") && matches!(self.peek_at(1), Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Ident) {
            return self.nearest_decl();
        }
        for (kind, words) in STRUCTURE_KINDS {
            if brk!("function_unread" => false; self.is_word(0, kind)) && !(*kind == "tree" && brk!("tree_unread" => true; false)) && matches!(self.peek_at(1), Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Ident) {
                return self.structure_decl(words);
            }
        }
        // `want Cap(Args) :- Body.` (docs/intents.md 4.1): a rule whose head is a request
        let want = self.is_word(0, "want") && matches!(self.peek_at(1), Some(s) if s.tok == Tok::Word && self.word_kind(s) == WordKind::Ident);
        if want {
            self.at += 1;
        }
        let head = self.lit()?;
        if want {
            if !matches!(self.peek(), Some(s) if s.tok == Tok::Neck) {
                return Err(format!("want {}: a want has a body", self.h.name(head.rel)));
            }
            self.at += 1;
            let body = self.body()?;
            if !self.eat_punct("dot") {
                return Err(format!("want {}: the rule has no closing dot", self.h.name(head.rel)));
            }
            return Ok(Clause { head, body, lattice: None, widen: None, tag: false, dom: None, ord: None, structure: None, want: true });
        }
        if brk!("dominance_unread" => false; matches!(self.peek(), Some(s) if s.tok == Tok::Op("le"))) {
            return self.dominance(head);
        }
        let mut body = Vec::new();
        if matches!(self.peek(), Some(s) if s.tok == Tok::Neck) {
            self.at += 1;
            body = self.body()?;
        }
        if !self.eat_punct("dot") {
            return Err(format!("clause: `{}` has no closing dot", self.h.name(head.rel)));
        }
        Ok(Clause { head, body, lattice: None, widen: None, tag: false, dom: None, ord: None, structure: None, want: false })
    }
}

/// `top(I) :- first_tok(I).`  `top(I2) :- top(I), clause_at(I, D, H, B), nexttok(D, I2).`
/// The text cut into pieces of at least `size` bytes, each ending at a line break after a clause's dot, outside a
/// string and a comment (the automaton of `ring1_lexer::step`). A dot ends a clause and nothing else, so the pieces
/// parse to the clauses the whole text does, or one of them is refused where the whole text is.
pub fn pieces(src: &str, size: usize) -> Vec<&str> {
    #[derive(PartialEq)]
    enum S { Code, Cmt, Str, Esc }
    let b = src.as_bytes();
    let (mut out, mut from, mut s, mut last) = (Vec::new(), 0, S::Code, 0u8);
    for i in 0..b.len() {
        s = match s {
            S::Code if b[i] == b'-' && b.get(i + 1) == Some(&b'-') => S::Cmt,
            S::Code if b[i] == b'"' => S::Str,
            S::Code => {
                if b[i] == b'\n' && last == b'.' && i + 1 - from >= size {
                    out.push(&src[from..=i]);
                    from = i + 1;
                } else if !b[i].is_ascii_whitespace() {
                    last = b[i];
                }
                S::Code
            }
            S::Cmt if b[i] == b'\n' => {
                if last == b'.' && i + 1 - from >= size {
                    out.push(&src[from..=i]);
                    from = i + 1;
                }
                S::Code
            }
            S::Cmt => S::Cmt,
            S::Str if b[i] == b'\\' => S::Esc,
            S::Str if b[i] == b'"' => { last = b'"'; S::Code }
            S::Str | S::Esc => { last = 0; S::Str }
        };
    }
    if from < b.len() || out.is_empty() {
        out.push(&src[from..]);
    }
    out
}

pub fn parse(h: &mut Heap, src: &str) -> Result<Vec<Clause>, String> {
    if is_columns(src) { return columns(h, src); }
    parse_lexed(h, lex(src))
}

/// `parse` a piece or a block at a time, so a large text is never held parsed whole.
pub enum Parts<'a> {
    Columns(Columns<'a>),
    Text { src: &'a str, pieces: std::vec::IntoIter<&'a str> },
}

impl<'a> Parts<'a> {
    pub fn new(src: &'a str) -> Self {
        if is_columns(src) { Parts::Columns(Columns::new(src)) } else { Parts::Text { src, pieces: pieces(src, 1 << 20).into_iter() } }
    }

    pub fn next_part(&mut self, h: &mut Heap) -> Option<Result<Vec<Clause>, String>> {
        match self {
            Parts::Columns(c) => c.next_block(h),
            // a refused piece is said with the whole text's line
            Parts::Text { src, pieces } => pieces.next().map(|p| parse_lexed(h, lex(p)).map_err(|d| parse(h, src).err().unwrap_or(d))),
        }
    }
}

/// THE COLUMN FORM OF BASE FACTS (docs/cli.md, *Model libraries*, the scanner's contract): what a scanner may write in
/// place of fact text, read without the lexer. The header is one of the comments the text opens with; `-- ` lines are comments as in text (a scanner's
/// `-- reads:`); `T N` opens a table of N terms, one a line (`a NAME` an atom, `s TEXT` a string with `\\` and `\n`
/// escaped, `i N` an integer), which the blocks after it read until the next table; `R REL BOOK ARITY ROWS` is a block of
/// ROWS facts of REL in BOOK (`-` the bare one), then ARITY lines, the column of each argument as table numbers in base 36.
/// Any other line is text, read as text is: a scanner's facts in columns and a few more of its own beside them.
pub const COLUMNS: &str = "-- rofl columns 1";

/// Whether the file at `p` is a world's by itself: named `.rofl`, or a volume by its header whatever its name (`--out X.vol`).
pub fn is_world_text(p: &std::path::Path) -> bool {
    use std::io::Read;
    p.extension().is_some_and(|x| x == "rofl") || {
        let mut head = Vec::new();
        std::fs::File::open(p).and_then(|f| f.take(1 << 16).read_to_end(&mut head)).is_ok() && is_columns(&String::from_utf8_lossy(&head))
    }
}

/// The header among the comments a text opens with (a kept scan's `-- kept:` lines come first).
pub fn is_columns(src: &str) -> bool {
    src.lines().take_while(|l| l.starts_with("--")).any(|l| l.trim_end() == COLUMNS)
}

/// The facts a scanner's output holds, a line of text each, in either form: the column form's tables and columns
/// are not lines of text.
pub fn scanned_facts(src: &str) -> usize {
    let fact = |l: &str| !l.starts_with("--") && l.trim_end().ends_with('.');
    if !is_columns(src) { return src.lines().filter(|l| fact(l)).count(); }
    let (mut n, mut skip) = (0, 0usize);
    for l in src.lines() {
        if skip > 0 { skip -= 1; continue; }
        let num = |l: &str, k: usize| l.split(' ').nth(k).and_then(|x| x.parse::<usize>().ok()).unwrap_or(0);
        if l.starts_with("T ") { skip = num(l, 1); } else if l.starts_with("R ") { n = num(l, 4).saturating_add(n); skip = num(l, 3); } else if fact(l) { n += 1; }
    }
    n
}

pub fn columns(h: &mut Heap, src: &str) -> Result<Vec<Clause>, String> {
    let mut c = Columns::new(src);
    let mut out = Vec::new();
    while let Some(block) = c.next_block(h) {
        out.extend(block?);
    }
    Ok(out)
}

/// A text of columns read a block at a time, so a load of millions of facts never holds a clause of each.
pub struct Columns<'a> {
    lines: std::iter::Enumerate<std::str::Lines<'a>>,
    size: usize,
    table: Vec<Term>,
    text: String,
}

impl<'a> Columns<'a> {
    pub fn new(src: &'a str) -> Self {
        Columns { lines: src.lines().enumerate(), size: src.len(), table: Vec::new(), text: String::new() }
    }

    /// The clauses up to the end of the next block of rows, or of the text.
    pub fn next_block(&mut self, h: &mut Heap) -> Option<Result<Vec<Clause>, String>> {
        self.next_rows(h).map(|r| r.map(|(rows, cs)| rows.iter().flat_map(|r| (0..r.n).map(|k| r.clause(k))).chain(cs).collect()))
    }

    /// The next block of rows, and the clauses of text up to its end (or the text's), read after the rows.
    pub fn next_rows(&mut self, h: &mut Heap) -> Option<Result<(Option<Rows>, Vec<Clause>), String>> {
        let mut out = Vec::new();
        let bad = |n: usize, why: &str| format!("line {}: {why}", n + 1);
        while let Some((n, l)) = self.lines.next() {
            if l.is_empty() || l.starts_with("--") { continue; }
            let mut w = l.split(' ');
            match w.next() {
                Some("T") => {
                    let Some(size) = w.next().and_then(|x| x.parse::<usize>().ok()) else { return Some(Err(bad(n, "T takes the number of terms"))) };
                    self.table.clear();
                    self.table.reserve(size.min(self.size));
                    for _ in 0..size {
                        let Some((n, t)) = self.lines.next() else { return Some(Err(bad(n, "the table ends early"))) };
                        let (k, v) = t.split_at_checked(2).unwrap_or_default();
                        self.table.push(match k {
                            "a " => Term::atom(h.intern(v)),
                            "s " => Term::str(h.intern(&unescape_col(v))),
                            "i " => match v.parse::<i64>().ok().and_then(Term::try_int) { Some(t) => t, None => return Some(Err(bad(n, "not an integer term"))) },
                            _ => return Some(Err(bad(n, "a term is `a NAME`, `s TEXT` or `i N`"))),
                        });
                    }
                }
                Some("R") => {
                    let (Some(rel), Some(book), Some(arity), Some(rows)) = (w.next(), w.next(), w.next(), w.next()) else { return Some(Err(bad(n, "R takes REL BOOK ARITY ROWS"))) };
                    let Ok(arity) = arity.parse::<usize>() else { return Some(Err(bad(n, "arity"))) };
                    let Ok(rows) = rows.parse::<usize>() else { return Some(Err(bad(n, "rows"))) };
                    let Some(cells) = cells(arity, rows, self.size) else { return Some(Err(bad(n, "a block of more rows than the text holds"))) };
                    let rel = h.intern(rel);
                    let book = if book == "-" { Book::Bare } else { Book::Named(h.intern(book)) };
                    let mut args = vec![Term::atom(rel); if arity == 0 { 0 } else { cells }];
                    for j in 0..arity {
                        let Some((n, col)) = self.lines.next() else { return Some(Err(bad(n, "the block ends early"))) };
                        let Some(xs) = base36(col, rows) else { return Some(Err(bad(n, "a column holds numbers in base 36"))) };
                        for (k, &x) in xs.iter().enumerate() {
                            let Some(t) = self.table.get(x) else { return Some(Err(bad(n, "a number past the table"))) };
                            args[k * arity + j] = *t;
                        }
                        if xs.len() != rows { return Some(Err(bad(n, "a column of another length than its block"))); }
                    }
                    if !self.text.is_empty() {
                        match parse_lexed(h, lex(&std::mem::take(&mut self.text))) { Ok(cs) => out.extend(cs), Err(d) => return Some(Err(d)) }
                    }
                    return Some(Ok((Some(Rows { rel, book, arity, n: rows, args }), out)));
                }
                _ => {
                    self.text.push_str(l);
                    self.text.push('\n');
                    continue;
                }
            }
            if !self.text.is_empty() {
                match parse_lexed(h, lex(&std::mem::take(&mut self.text))) { Ok(cs) => out.extend(cs), Err(d) => return Some(Err(d)) }
            }
        }
        if !self.text.is_empty() {
            match parse_lexed(h, lex(&std::mem::take(&mut self.text))) { Ok(cs) => out.extend(cs), Err(d) => return Some(Err(d)) }
        }
        (!out.is_empty()).then_some(Ok((None, out)))
    }
}

/// The cells of a block of the column form; None where a text of `size` bytes cannot hold them.
pub fn cells(arity: usize, rows: usize, size: usize) -> Option<usize> {
    rows.checked_mul(arity.max(1)).filter(|&n| n <= size)
}

/// The first `most` words of a column line, each a number in base 36, a space between; None at a word that is none.
pub fn base36(line: &str, most: usize) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    let mut words = line.as_bytes().split(|&c| c == b' ');
    while out.len() < most {
        let Some(w) = words.next() else { break };
        let mut n: usize = 0;
        for &c in w {
            let d = (c as char).to_digit(36)?;
            n = n.checked_mul(36)?.checked_add(d as usize)?;
        }
        if w.is_empty() {
            return None;
        }
        out.push(n);
    }
    Some(out)
}

/// A block of rows of the column form: `n` facts of `rel` in `book`, their arguments one row after another.
pub struct Rows {
    pub rel: Sym,
    pub book: Book,
    pub arity: usize,
    pub n: usize,
    pub args: Vec<Term>,
}

impl Rows {
    pub fn clause(&self, k: usize) -> Clause {
        let args = self.args[k * self.arity..(k + 1) * self.arity].to_vec();
        Clause { head: Lit { rel: self.rel, book: self.book, args, tense: Tense::Now }, body: Vec::new(), lattice: None, widen: None, tag: false, dom: None, ord: None, structure: None, want: false }
    }
}

pub fn unescape_col(v: &str) -> String {
    if !v.contains('\\') { return v.to_string(); }
    let mut o = String::with_capacity(v.len());
    let mut it = v.chars();
    while let Some(c) = it.next() {
        if c == '\\' { match it.next() { Some('n') => o.push('\n'), Some('r') => o.push('\r'), Some(x) => o.push(x), None => {} } } else { o.push(c) }
    }
    o
}

/// A text's characters and tokens: what `parse` reads, made without the heap, so on any thread.
pub struct Lexed {
    ch: Vec<char>,
    toks: Vec<Span>,
}

pub fn lex(src: &str) -> Lexed {
    Lexed { ch: src.chars().collect(), toks: tokens(src) }
}

pub fn parse_lexed(h: &mut Heap, lexed: Lexed) -> Result<Vec<Clause>, String> {
    Ok(parse_lines(h, lexed)?.into_iter().map(|(_, c)| c).collect())
}

/// The clauses of a text of rules, each with the line it begins on; a text in columns holds none.
pub fn clause_lines(h: &mut Heap, src: &str) -> Result<Vec<(usize, Clause)>, String> {
    if is_columns(src) { return Ok(Vec::new()); }
    parse_lines(h, lex(src))
}

/// How deep a term may be nested where a rule writes it, or a question or fact with a variable: what the engine reads of
/// a rule it reads by functions that call themselves, on a worker's stack. A ground fact has no such bound: its terms
/// are read and walked by `crate::walk`.
pub const RULE_DEEP: usize = 1_000;

/// Why the clause of the tokens `toks` is nested too deep to be read, if it is, and at which token. Its parentheses
/// are counted, and its operators, `1 + 1 + 1` being nested as deep as it is long.
fn too_deep(ch: &[char], toks: &[Span]) -> Option<(usize, String)> {
    let rule = toks.iter().any(|t| t.tok == Tok::Neck || t.tok == Tok::Word && (ch[t.start] == '_' || ch[t.start].is_ascii_uppercase()));
    if !rule {
        return None;
    }
    let (mut open, mut ops) = (0, 0);
    toks.iter().enumerate().find_map(|(k, t)| {
        match t.tok {
            Tok::Punct("lpar") => open += 1,
            Tok::Punct("rpar") => open = usize::saturating_sub(open, 1),
            Tok::Punct("comma") => ops = 0,
            Tok::Arith(_) if matches!(toks[k.saturating_sub(1)].tok, Tok::Word | Tok::Punct("rpar")) => ops += 1,
            _ => {}
        }
        // (the literal's own parentheses are no term's)
        (open + ops > RULE_DEEP + 1).then(|| (k, format!("a term is nested over {RULE_DEEP} deep, the most a rule, or a literal with a variable, may write")))
    })
}

fn parse_lines(h: &mut Heap, lexed: Lexed) -> Result<Vec<(usize, Clause)>, String> {
    let Lexed { ch, toks } = lexed;
    // A STRAY CHARACTER REFUSES THE FILE, before any clause is read, which is
    // where src/tokens.ts refuses it: the lexis fails first.
    for (k, s) in toks.iter().enumerate() {
        let next = |d: usize| toks.get(k + d).filter(|t| t.start == toks[k + d - 1].end + 1);
        let digits = |t: &Span| ch[t.start..=t.end].iter().all(|c| c.is_ascii_digit());
        let why = match s.tok {
            Tok::Stray if ch[s.start] == '#' => "'#' starts no comment: a comment starts with --".to_string(),
            Tok::Stray => format!("unexpected character '{}'", ch[s.start]),
            Tok::Arith("slash") if next(1).is_some_and(|t| t.tok == Tok::Arith("slash")) => "'//' starts no comment: a comment starts with --".to_string(),
            Tok::Op("eq") if next(1).is_some_and(|t| t.tok == Tok::Op("eq")) => "'==' is no operator: equality is =".to_string(),
            Tok::Word if digits(s) && next(1).is_some_and(|t| t.tok == Tok::Punct("dot")) && next(2).is_some_and(|t| t.tok == Tok::Word && ch[t.start].is_ascii_digit()) => {
                let end = toks[k + 2].start + ch[toks[k + 2].start..=toks[k + 2].end].iter().take_while(|c| c.is_ascii_digit()).count();
                format!("{} is not a number here: numbers are integers", ch[s.start..end].iter().collect::<String>())
            }
            _ => continue,
        };
        let line = 1 + ch[..s.start].iter().filter(|c| **c == '\n').count();
        return Err(format!("line {line}: {why}"));
    }
    let mut from = 0;
    for clause in toks.split_inclusive(|t| t.tok == Tok::Punct("dot")) {
        // (nothing of `RULE_DEEP` tokens or fewer is so deep)
        if let Some((k, why)) = Some(clause).filter(|c| c.len() > RULE_DEEP).and_then(|c| too_deep(&ch, c)) {
            let line = 1 + ch[..toks[from + k].start].iter().filter(|c| **c == '\n').count();
            return Err(format!("line {line}: {why}"));
        }
        from += clause.len();
    }
    let mut p = Parser { src: &ch, h, buf: String::with_capacity(64), toks, at: 0, fresh: 0 };
    let (mut out, mut line, mut seen) = (Vec::new(), 1, 0);
    while p.at < p.toks.len() {
        let before = p.at;
        let at = p.toks[before].start;
        line += p.src[seen..at].iter().filter(|c| **c == '\n').count();
        seen = at;
        out.push((line, p.clause().map_err(|e| p.said_at(e))?));
        if p.at == before { return Err("parse: no progress".into()); }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// The comparison format. Neither side owns it: the gate builds the same strings
// from `parseProgram`'s output, so what is compared is two trees.

fn esc(s: &str) -> String { format!("{s:?}") }

pub fn show_term(h: &Heap, t: Term) -> String {
    say(t, |t| {
        vec![Piece::Text(match t.kind() {
            TermK::Atom(a) => format!("a:{}", h.name(a)),
            TermK::Var(v) => format!("v:{}", h.name(v)),
            TermK::Int(i) => format!("i:{i}"),
            TermK::Str(s) => format!("s:{}", esc(h.name(s))),
            TermK::Func(i) => {
                let mut out = vec![Piece::Text(format!("({}", h.name(h.fname(i))))];
                for a in h.fargs(i) {
                    out.extend([Piece::Text(" ".into()), Piece::Node(*a)]);
                }
                out.push(Piece::Text(")".into()));
                return out;
            }
        })]
    })
}
pub fn show_lit(h: &Heap, l: &Lit) -> String {
    let book = match l.book {
        Book::Bare => "main".to_string(),
        Book::Named(b) => h.name(b).to_string(),
        Book::Var(v) => format!("v:{}", h.name(v)),
    };
    let tense = match l.tense { Tense::Now => "now", Tense::Init => "init", Tense::Next => "next" };
    format!("(lit {} {} [{}] {})", h.name(l.rel), book,
        l.args.iter().map(|a| show_term(h, *a)).collect::<Vec<_>>().join(" "), tense)
}
pub fn show_elem(h: &Heap, e: &Elem) -> String {
    let terms = |ts: &[Term]| ts.iter().map(|a| show_term(h, *a)).collect::<Vec<_>>().join(" ");
    match e {
        Elem::Pos(l) => show_lit(h, l),
        Elem::Neg(l) => format!("(not {})", show_lit(h, l)),
        Elem::Builtin(op, a, b) => format!("(bi {} {} {})", h.name(*op), show_term(h, *a), show_term(h, *b)),
        Elem::Agg(a) => format!("(agg {} {} [{}] [{}] {})", h.name(a.op), show_term(h, a.res), terms(&a.vals),
            terms(&a.keys), a.body.iter().map(|x| show_elem(h, x)).collect::<Vec<_>>().join(" ")),
    }
}
pub fn show(h: &Heap, c: &Clause) -> String {
    if let Some(st) = &c.structure {
        let roles = st.roles.iter().map(|r| r.map_or("key", |r| h.name(r))).collect::<Vec<_>>().join(" ");
        let closure = st.closure.map_or(String::new(), |cl| format!(" closure {}", h.name(cl)));
        let near = match (&st.source, &st.cond) {
            (Some(e), Some(w)) => format!(" of {} where {}", show_lit(h, e), show_lit(h, w)),
            _ => String::new(),
        };
        return format!("(structure {} [{}] {}{closure}{near})", h.name(st.kind), roles, show_lit(h, &c.head));
    }
    if let (Some(kind), Some(dirs)) = (c.lattice, &c.ord) {
        let dirs = dirs.iter().map(|d| h.name(*d)).collect::<Vec<_>>().join(" ");
        return format!("(order {} [{}] {})", h.name(kind), dirs, show_lit(h, &c.head));
    }
    if let Some(op) = c.lattice {
        return format!("({} {} {})", if c.tag { "tag" } else { "lattice" }, h.name(op), show_lit(h, &c.head));
    }
    let body = c.body.iter().map(|e| show_elem(h, e)).collect::<Vec<_>>().join(" ");
    if let Some(d) = &c.dom {
        return format!("(dominance {} {} {})", show_lit(h, &c.head), show_lit(h, d), body);
    }
    format!("({} {}{}{})", if c.want { "want" } else { "clause" }, show_lit(h, &c.head), if body.is_empty() { "" } else { " " }, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(src: &str) -> Result<String, String> {
        let mut h = Heap::default();
        let cs = parse(&mut h, src)?;
        Ok(cs.iter().map(|c| show(&h, c)).collect::<Vec<_>>().join("\n"))
    }

    #[test]
    fn pieces_cut_between_clauses_only() {
        let src = "p(a). -- x.\nq(\"b.\nc.\") :- p(a).\nr(X) :-\n  q(X).\n-- c.\ns(\"1\").\nt(\"\\\".\n\").\nu(1).";
        let ps = pieces(src, 1);
        assert_eq!(ps.concat(), src);
        assert_eq!(ps.len(), 7, "{ps:?}");
        let whole = one(src).unwrap();
        assert_eq!(ps.iter().map(|p| one(p).unwrap()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n"), whole);
    }

    #[test]
    fn a_unicode_escape_is_exactly_four_hex_digits_of_a_control_character() {
        assert_eq!(one(r#"p("a\u001fb")."#).unwrap(), "(clause (lit p main [s:\"a\\u{1f}b\"] now))");
        for bad in [r#"p("\u+01f")."#, r#"p("\u-01f")."#, r#"p("\u01f")."#, r#"p("\u0041")."#, r#"p("\u001g")."#] {
            assert!(one(bad).is_err(), "{bad} was read");
        }
    }

    #[test]
    fn every_form_of_an_aggregate_reads() {
        let cases = [
            ("v(C, N) :- c(C), N is count(B : b(B, C)).",
             "(clause (lit v main [v:C v:N] now) (lit c main [v:C] now) (agg count v:N [v:B] [] (lit b main [v:B v:C] now)))"),
            ("w(N) :- N is count(B, D : b(B, D), not x(D)).",
             "(clause (lit w main [v:N] now) (agg count v:N [v:B v:D] [] (lit b main [v:B v:D] now) (not (lit x main [v:D] now))))"),
            ("s(S) :- S is sum(V ; K1, K2 : l[book](K1, K2, V, _), V > 0).",
             "(clause (lit s main [v:S] now) (agg sum v:S [v:V] [v:K1 v:K2] (lit l book [v:K1 v:K2 v:V v:_$0] now) (bi > v:V i:0)))"),
            ("m(M) :- M is min(D : dist(A, B, D)).",
             "(clause (lit m main [v:M] now) (agg min v:M [v:D] [] (lit dist main [v:A v:B v:D] now)))"),
            ("o(0) :- 0 is or(F : f(F)).",
             "(clause (lit o main [i:0] now) (agg or i:0 [v:F] [] (lit f main [v:F] now)))"),
            // the six words stay names wherever the production does not reach
            ("count(sum). p(X) :- min(X), X is max(3, 4).",
             "(clause (lit count main [a:sum] now))\n(clause (lit p main [v:X] now) (lit min main [v:X] now) (bi is v:X (max i:3 i:4)))"),
            // a colon in a string is no separator
            ("p(N) :- N is count(\"a:b\").", "(clause (lit p main [v:N] now) (bi is v:N (count s:\"a:b\")))"),
            // a lattice declaration, and `lattice` as a name where no second name follows
            ("lattice dist(A, C, min D).", "(lattice min (lit dist main [v:A v:C v:D] now))"),
            // a tag declaration, and `tag` and the semirings as names elsewhere
            ("tag cost(A, C, tropical T).", "(tag tropical (lit cost main [v:A v:C v:T] now))"),
            ("tag n(counting N).", "(tag counting (lit n main [v:N] now))"),
            ("tag(x, hot). tag p(trust, viterbi P).", "(clause (lit tag main [a:x a:hot] now))\n(tag viterbi (lit p main [a:trust v:P] now))"),
            ("lattice best(max W).", "(lattice max (lit best main [v:W] now))"),
            ("lattice r(X, or B). lattice(x).", "(lattice or (lit r main [v:X v:B] now))\n(clause (lit lattice main [a:x] now))"),
            ("lattice p(min, max X).", "(lattice max (lit p main [a:min v:X] now))"),
            // a declared function, and `function` and `to` as names elsewhere
            ("function ast_name(N, to Name).", "(structure function [key to] (lit ast_name main [v:N v:Name] now))"),
            ("function best(to W). function e(A, B, to C, to D).", "(structure function [to] (lit best main [v:W] now))\n(structure function [key key to to] (lit e main [v:A v:B v:C v:D] now))"),
            ("function(x). p(to, X) :- function(X, to).", "(clause (lit function main [a:x] now))\n(clause (lit p main [a:to v:X] now) (lit function main [v:X a:to] now))"),
            ("function f(to, to X).", "(structure function [key to] (lit f main [a:to v:X] now))"),
            // a declared tree, with and without its closure, and `tree` and `closure` as names elsewhere
            ("tree ast_in(P, C).", "(structure tree [key key] (lit ast_in main [v:P v:C] now))"),
            ("tree ast_in(P, C) closure ast_within.", "(structure tree [key key] (lit ast_in main [v:P v:C] now) closure ast_within)"),
            ("tree(x). closure(a, b). p(X) :- tree(X).", "(clause (lit tree main [a:x] now))\n(clause (lit closure main [a:a a:b] now))\n(clause (lit p main [v:X] now) (lit tree main [v:X] now))"),
            // a dominance rule, and `<=` still a comparison in a body
            ("p(A, X) <= p(A, Y) :- Y < X, not q(Y).",
             "(dominance (lit p main [v:A v:X] now) (lit p main [v:A v:Y] now) (bi < v:Y v:X) (not (lit q main [v:Y] now)))"),
            ("r(C, T) :- e(C, T), T <= C.",
             "(clause (lit r main [v:C v:T] now) (lit e main [v:C v:T] now) (bi <= v:T v:C))"),
            // the threshold: N first, then the counted terms, no key
            ("t(C) :- c(C), at_least(2, W : v(W, C), not x(W)).",
             "(clause (lit t main [v:C] now) (lit c main [v:C] now) (agg at_least i:2 [v:W] [] (lit v main [v:W v:C] now) (not (lit x main [v:W] now))))"),
            ("t(S) :- need(S, N), at_least(N, K, Q : needs(S, K, Q), thm(Q)).",
             "(clause (lit t main [v:S] now) (lit need main [v:S v:N] now) (agg at_least v:N [v:K v:Q] [] (lit needs main [v:S v:K v:Q] now) (lit thm main [v:Q] now)))"),
            // `at_least` stays a name where no colon follows
            ("at_least(2, x). p(X) :- at_least(X, y).",
             "(clause (lit at_least main [i:2 a:x] now))\n(clause (lit p main [v:X] now) (lit at_least main [v:X a:y] now))"),
        ];
        for (src, want) in cases {
            assert_eq!(one(src).unwrap_or_else(|e| panic!("{src}: {e}")), want, "{src}");
        }
    }

    #[test]
    fn every_malformed_aggregate_is_refused_and_says_why() {
        let cases = [
            ("p(N) :- N is count(: q(X)).", "at least one term"),
            ("p(N) :- N is sum(V ; : q(V)).", "at least one term"),
            ("p(N) :- N is count(X : q(X).", "is not closed"),
            ("p(N) :- N is count(X ; q(X)).", "is not closed"),
            ("p(N) :- N is count(X+1 : q(X)).", "not expressions"),
            ("p(N) :- N is sum(V ; K * 2 : q(K, V)).", "not expressions"),
            ("p(N) :- N+1 is count(X : q(X)).", "not an expression"),
            ("p(a) ; p(b).", "no closing dot"),
            ("p(a). # q(b).", "line 1: '#' starts no comment: a comment starts with --"),
            ("p(a).\n// q(b).", "line 2: '//' starts no comment: a comment starts with --"),
            ("q(74.006).", "line 1: 74.006 is not a number here: numbers are integers"),
            ("r(X) :- p(X), X == 1.", "line 1: '==' is no operator: equality is ="),
            ("p(99999999999999999999).", "out of range"),
            ("p(1152921504606846976).", "out of range"),
            ("lattice d(A, C, D).", "the last argument is the value"),
            ("tag d(A, C, T).", "the last argument is the tag"),
            ("tag d(A, min T).", "the last argument is the tag"),
            ("tag d[b](A, tropical T).", "not a book"),
            ("tag d(A, tropical T)", "no closing dot"),
            ("lattice d(A, min D", "is not closed"),
            ("lattice d(A, min D)", "no closing dot"),
            ("lattice d[b](A, min D).", "not a book"),
            ("function d[b](A, to D).", "not a book"),
            ("function d A.", "expected '('"),
            ("function d(A, to D", "is not closed"),
            ("function d(A, to D)", "no closing dot"),
            ("tree d[b](A, B).", "not a book"),
            ("tree d(A, B) closure.", "names the relation"),
            ("tree d(A, B) closure c", "no closing dot"),
            ("lattice d A.", "expected '('"),
            ("t() :- at_least(W : v(W)).", "expected ',' after the threshold"),
            ("t() :- at_least(: v(W)).", "needs its threshold"),
            ("t() :- at_least(2, : v(W)).", "at least one term"),
            ("t() :- at_least(N+1, W : v(W)).", "not an expression"),
            ("t() :- at_least(2, W ; K : v(W, K)).", "takes no key"),
            ("t() :- at_least(2, W : v(W).", "is not closed"),
        ];
        for (src, want) in cases {
            match one(src) {
                Ok(t) => panic!("{src}: read as {t}"),
                Err(e) => assert!(e.contains(want), "{src}: {e}"),
            }
        }
        assert!(one("p(-1152921504606846976).").is_ok(), "-2^60 is in range");
    }

    #[test]
    fn a_refusal_says_where_and_what_was_meant() {
        let mut h = Heap::default();
        let e = parse(&mut h, "p(1).\nq(X) :- p(X), X =< 3.\n").unwrap_err();
        assert!(e.starts_with("line 2, column 18, at `<`:"), "{e}");
        assert!(e.ends_with("write `<=`"), "{e}");
    }
}
