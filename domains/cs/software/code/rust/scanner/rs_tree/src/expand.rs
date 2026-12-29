//! What a `macro_rules!` of the scanned tree writes where it is called: the call's tokens matched against its rules,
//! the first that takes them, and the right side written out. Every token keeps the place it was written at, in the
//! macro's body or in the call.
use std::collections::BTreeMap;
use std::sync::Arc;

/// Where a token stands: the file (an index into the scan's) and the byte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At(pub usize, pub usize);

#[derive(Clone, Debug)]
pub enum T {
    Tok(Arc<str>, At),
    /// a bracketed group, `(`, `[`, `{`, or ` ` for what an `$x:expr` stood for and must stay one, and `:` for a `$t:ty` or a
    /// `$p:path`, one to the macro it is handed to and written as it was
    Group(char, Arc<[T]>, At, At),
}

enum P {
    Lit(Arc<str>),
    Group(char, Vec<P>),
    Var(Arc<str>, Arc<str>),
    Rep(Vec<P>, Option<Arc<str>>, char),
}

enum B {
    One(Vec<T>),
    Many(Vec<Binds>),
}
type Binds = BTreeMap<Arc<str>, B>;

pub struct Macro {
    pub file: usize,
    /// the bytes of its declaration
    pub span: (usize, usize),
    /// `#[cfg(feature = ..)]` stands over it: another stands for it in a build without
    pub gated: bool,
    /// the block it is declared in, which is all that sees it
    pub block: Option<(usize, usize)>,
    /// a call of another macro declares it, and `span` is the call's
    pub made: bool,
    rules: Vec<(Vec<P>, Arc<[T]>)>,
}

/// `$crate` of a macro, as one token till the crate it is of is known
const CRATE: &str = "$crate";
/// the end of an `$x:stmt`: a `;` where something follows it
const END: &str = ";?";
const OPS: &[&str] = &["<<=", ">>=", "...", "..=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<", ">>", ".."];

fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// the tokens of `s`, which starts at byte `base` of file `f`; None where a bracket has no fellow
pub fn lex(s: &str, f: usize, base: usize) -> Option<Vec<T>> {
    let b = s.as_bytes();
    let mut stack: Vec<(char, At, Vec<T>)> = Vec::new();
    let mut cur: Vec<T> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = s[i..].chars().next().unwrap();
        let at = At(f, base + i);
        let rest = &s[i..];
        let mut n = c.len_utf8();
        if c.is_whitespace() {
            i += n;
            continue;
        }
        if rest.starts_with("//") {
            i += rest.find('\n').unwrap_or(rest.len());
            continue;
        }
        if rest.starts_with("/*") {
            let (mut d, mut j) = (0, 0);
            while j < rest.len() {
                if rest.as_bytes()[j..].starts_with(b"/*") {
                    d += 1;
                    j += 2;
                } else if rest.as_bytes()[j..].starts_with(b"*/") {
                    d -= 1;
                    j += 2;
                    if d == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            i += j;
            continue;
        }
        match c {
            '(' | '[' | '{' => stack.push((c, at, std::mem::take(&mut cur))),
            ')' | ']' | '}' => {
                let (o, from, before) = stack.pop()?;
                if "([{".find(o) != ")]}".find(c) {
                    return None;
                }
                let g = std::mem::replace(&mut cur, before);
                cur.push(T::Group(o, g.into(), from, at));
            }
            _ => {
                n = string(rest).unwrap_or_else(|| {
                    if c == '\'' {
                        tick(rest)
                    } else if rest.starts_with("b'") {
                        1 + tick(&rest[1..])
                    } else if c.is_ascii_digit() {
                        number(rest)
                    } else if word(c) {
                        let raw = if rest.starts_with("r#") { 2 } else { 0 };
                        raw + rest[raw..].find(|c| !word(c)).unwrap_or(rest.len() - raw)
                    } else {
                        OPS.iter().find(|o| rest.starts_with(**o)).map_or(n, |o| o.len())
                    }
                });
                cur.push(T::Tok(rest[..n].into(), at));
            }
        }
        i += n;
    }
    stack.is_empty().then_some(cur)
}

/// the length of the string `s` starts with, raw, byte and C strings too
fn string(s: &str) -> Option<usize> {
    let p = s.find(|c| !"brc".contains(c))?;
    if p > 2 {
        return None;
    }
    let raw = s[..p].contains('r');
    let hashes = if raw { s[p..].bytes().take_while(|b| *b == b'#').count() } else { 0 };
    let from = p + hashes + 1;
    if s.as_bytes().get(from - 1) != Some(&b'"') {
        return None;
    }
    if raw {
        let end = format!("\"{}", "#".repeat(hashes));
        return Some(from + s[from..].find(&end)? + end.len());
    }
    let b = s.as_bytes();
    let mut i = from;
    while i < b.len() && b[i] != b'"' {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    Some((i + 1).min(s.len()))
}

/// a character or a lifetime
fn tick(s: &str) -> usize {
    let mut cs = s.char_indices().skip(1);
    let Some((_, c)) = cs.next() else { return 1 };
    if c == '\\' {
        let from = 2 + s[2..].chars().next().map_or(0, char::len_utf8);
        return from + s[from..].find('\'').map_or(0, |i| i + 1);
    }
    let after = 1 + c.len_utf8();
    if s[after..].starts_with('\'') {
        return after + 1;
    }
    1 + s[1..].find(|c| !word(c)).unwrap_or(s.len() - 1)
}

fn number(s: &str) -> usize {
    let b = s.as_bytes();
    let mut i = s.find(|c| !word(c)).unwrap_or(s.len());
    if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1 + s[i + 1..].find(|c| !word(c)).unwrap_or(s.len() - i - 1);
    } else if b.get(i) == Some(&b'.') && !b.get(i + 1).is_some_and(|c| *c == b'.' || *c == b'_' || c.is_ascii_alphabetic()) {
        i += 1;
    }
    // `1e-6`
    if !s.starts_with("0x") && matches!(b[i - 1], b'e' | b'E') && matches!(b.get(i), Some(b'-' | b'+')) && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1 + s[i + 1..].find(|c| !word(c)).unwrap_or(s.len() - i - 1);
    }
    i
}

/// The macro a `macro_rules! NAME { (..) => {..}; .. }` declares, from the tokens of its rules.
pub fn macro_of(ts: &[T], file: usize, span: (usize, usize), gated: bool) -> Option<Macro> {
    let mut rules = Vec::new();
    for r in ts.split(|t| is(t, ";")).filter(|r| !r.is_empty()) {
        let [T::Group(_, l, ..), arrow, T::Group(_, body, ..)] = r else { return None };
        if !is(arrow, "=>") {
            return None;
        }
        rules.push((pattern(l)?, body.clone()));
    }
    Some(Macro { file, span, gated, block: None, made: false, rules })
}

fn is(t: &T, s: &str) -> bool {
    matches!(t, T::Tok(x, _) if &**x == s)
}

fn name(t: Option<&T>) -> Option<Arc<str>> {
    match t {
        Some(T::Tok(x, _)) if &**x == CRATE => Some(x.clone()),
        Some(T::Tok(x, _)) if x.starts_with(word) && !x.starts_with(|c: char| c.is_ascii_digit()) => Some(x.clone()),
        _ => None,
    }
}

/// what follows a `$( .. )`: its separator, its `*`, `+` or `?`, and how many tokens they take
fn repeat(ts: &[T]) -> Option<(Option<Arc<str>>, char, usize)> {
    let op = |t: Option<&T>| match t {
        Some(T::Tok(x, _)) if matches!(&**x, "*" | "+" | "?") => x.chars().next(),
        _ => None,
    };
    if let Some(o) = op(ts.first()) {
        return Some((None, o, 1));
    }
    match ts.first() {
        Some(T::Tok(s, _)) => op(ts.get(1)).map(|o| (Some(s.clone()), o, 2)),
        _ => None,
    }
}

fn pattern(ts: &[T]) -> Option<Vec<P>> {
    let (mut out, mut i) = (Vec::new(), 0);
    while i < ts.len() {
        match (&ts[i], ts.get(i + 1)) {
            (T::Tok(d, _), Some(T::Group('(', g, ..))) if &**d == "$" => {
                let (sep, op, n) = repeat(&ts[i + 2..])?;
                out.push(P::Rep(pattern(g)?, sep, op));
                i += 2 + n;
            }
            (T::Tok(d, _), v) if &**d == "$" && name(v).is_some_and(|v| &*v != "crate") => {
                if !ts.get(i + 2).is_some_and(|t| is(t, ":")) {
                    return None;
                }
                out.push(P::Var(name(v)?, name(ts.get(i + 3))?));
                i += 4;
            }
            (T::Tok(x, _), _) => {
                out.push(P::Lit(x.clone()));
                i += 1;
            }
            (T::Group(o, g, ..), _) => {
                out.push(P::Group(*o, pattern(g)?));
                i += 1;
            }
        }
    }
    Some(out)
}

/// `ps` takes a front of `ts`: where it ends
fn take(ps: &[P], ts: &[T], mut i: usize, b: &mut Binds) -> Option<usize> {
    for p in ps {
        match p {
            P::Lit(x) => {
                if !is(ts.get(i)?, x) {
                    return None;
                }
                i += 1;
            }
            P::Group(o, inner) => {
                // what an `$x:expr` stood for is a group no pattern but its own looks into
                let T::Group(c, g, ..) = ts.get(i)? else { return None };
                if c != o || take(inner, g, 0, b)? != g.len() {
                    return None;
                }
                i += 1;
            }
            P::Var(v, kind) => {
                let n = fragment(kind, &ts[i..])?;
                let x = &ts[i..i + n];
                let one = if kind.starts_with("expr") && x.iter().any(joins) { Some(' ') } else { (matches!(&**kind, "ty" | "path") && n > 1).then_some(':') };
                if &**kind == "stmt" {
                    let mut x = x.to_vec();
                    x.push(T::Tok(END.into(), place(&x[n - 1])));
                    b.insert(v.clone(), B::One(x));
                    i += n;
                    continue;
                }
                b.insert(v.clone(), B::One(one.map_or_else(|| x.to_vec(), |o| vec![T::Group(o, x.into(), place(&x[0]), place(&x[n - 1]))])));
                i += n;
            }
            P::Rep(inner, sep, op) => {
                let mut all: Vec<Binds> = Vec::new();
                loop {
                    let mut j = i;
                    if let (Some(s), false) = (sep, all.is_empty()) {
                        match ts.get(j) {
                            Some(t) if is(t, s) => j += 1,
                            _ => break,
                        }
                    }
                    let mut one = Binds::new();
                    match take(inner, ts, j, &mut one) {
                        Some(k) if k > i => {
                            all.push(one);
                            i = k;
                        }
                        _ => {
                            // `$(, $x:ty $(,)?)*`: the comma the one before took ends nothing where another follows it
                            let again = (i > 0 && !all.is_empty() && may_end(inner, &ts[i - 1])).then(|| {
                                one = Binds::new();
                                take(inner, ts, i - 1, &mut one)
                            });
                            let Some(Some(k)) = again.filter(|k| k.is_some_and(|k| k > i)) else { break };
                            all.push(one);
                            i = k;
                        }
                    }
                    if *op == '?' {
                        break;
                    }
                }
                if *op == '+' && all.is_empty() {
                    return None;
                }
                let mut vars = Vec::new();
                names(inner, &mut vars);
                let mut by: BTreeMap<Arc<str>, Vec<Binds>> = vars.into_iter().map(|v| (v, Vec::new())).collect();
                for mut one in all {
                    for (v, to) in &mut by {
                        to.push(one.remove_entry(v).into_iter().collect());
                    }
                }
                b.extend(by.into_iter().map(|(v, m)| (v, B::Many(m))));
            }
        }
    }
    Some(i)
}

/// the pattern ends in `$(,)?`, and `t` is what that takes
fn may_end(ps: &[P], t: &T) -> bool {
    matches!(ps.last(), Some(P::Rep(l, None, '?')) if matches!(&l[..], [P::Lit(x)] if is(t, x)))
}

fn names(ps: &[P], out: &mut Vec<Arc<str>>) {
    for p in ps {
        match p {
            P::Var(v, _) => out.push(v.clone()),
            P::Group(_, x) | P::Rep(x, ..) => names(x, out),
            P::Lit(_) => {}
        }
    }
}

/// How many tokens of `ts` the fragment takes. An expression, a type and a pattern run to what the language lets follow
/// them, so none of them is parsed here.
fn fragment(kind: &str, ts: &[T]) -> Option<usize> {
    let first = ts.first()?;
    if matches!(first, T::Group(' ', ..)) {
        return matches!(kind, "expr" | "expr_2021" | "tt" | "literal" | "ty" | "pat" | "pat_param" | "stmt").then_some(1);
    }
    let upto = |stop: &dyn Fn(&T) -> bool| Some(ts.iter().position(stop).unwrap_or(ts.len())).filter(|n| *n > 0);
    match kind {
        "tt" => Some(1),
        "ident" => name(Some(first)).filter(|x| &**x != "_").map(|_| 1),
        "lifetime" => matches!(first, T::Tok(x, _) if x.starts_with('\'') && !x[1..].contains('\'')).then_some(1),
        "block" => matches!(first, T::Group('{', ..)).then_some(1),
        "literal" => {
            let n = is(first, "-") as usize;
            matches!(ts.get(n)?, T::Tok(x, _) if x.starts_with(|c: char| c.is_ascii_digit() || c == '"') || &**x == "true" || &**x == "false" || x.ends_with(['"', '#']) || x.len() > 1 && x.starts_with(['\'', 'b']) && x.ends_with('\'')).then_some(n + 1)
        }
        "vis" => Some(match (is(first, "pub"), ts.get(1)) {
            (true, Some(T::Group('(', g, ..))) if g.first().is_some_and(|t| ["crate", "super", "self", "in"].iter().any(|w| is(t, w))) => 2,
            (true, _) => 1,
            _ => 0,
        }),
        // no value begins so: `> $x:expr` is another arm's
        "expr" | "expr_2021" if [">", ">=", "=", "==", "=>", "->", "@", "?", "+", "/", "%", "^", ":", ".", "~", ","].iter().any(|s| is(first, s)) => None,
        "expr" | "expr_2021" | "stmt" => {
            let (mut i, mut depth) = (0, 0i32);
            while let Some(t) = ts.get(i) {
                // `|a, b: T| a + b`: the commas of what a closure takes
                if depth == 0 && is(t, "|") && (i == 0 || !ends(&ts[i - 1])) {
                    i += 2 + ts[i + 1..].iter().position(|t| is(t, "|"))?;
                    continue;
                }
                let of = |w: &[&str]| w.iter().any(|w| is(t, w));
                if depth > 0 || of(&["<"]) && i > 0 && is(&ts[i - 1], "::") {
                    // `collect::<Result<_, _>>()`
                    depth += of(&["<"]) as i32 - of(&[">"]) as i32 - 2 * of(&[">>"]) as i32;
                } else if of(&[",", ";", "=>"]) || i > 0 && of(&["if"]) && ends(&ts[i - 1]) || i > 0 && follows(&ts[i - 1], t) {
                    break;
                }
                i += 1;
            }
            Some(i).filter(|n| *n > 0)
        }
        "pat" | "pat_param" => upto(&|t| ["=>", ",", "=", "if", "in"].iter().any(|s| is(t, s)) || kind == "pat_param" && is(t, "|")),
        "meta" => match ts.iter().position(|t| !(name(Some(t)).is_some() || is(t, "::"))) {
            Some(n) if n > 0 && matches!(ts[n], T::Group(..)) => Some(n + 1),
            Some(n) if n > 0 && is(&ts[n], "=") => Some(n + 1 + fragment("expr", &ts[n + 1..])?),
            Some(n) => (n > 0).then_some(n),
            None => Some(ts.len()),
        },
        "item" => {
            let n = ts.iter().position(|t| is(t, ";") || matches!(t, T::Group('{', ..)))?;
            Some(n + 1)
        }
        "ty" | "path" => {
            // `!` is a type, `!!!` is not
            if is(first, "!") {
                return ts.get(1).is_none_or(|t| [",", ";", "=", "=>", "|", ">"].iter().any(|s| is(t, s))).then_some(1);
            }
            let mut depth = 0i32;
            for (i, t) in ts.iter().enumerate() {
                match t {
                    T::Tok(x, _) => match &**x {
                        "<" => depth += 1,
                        "<<" => depth += 2,
                        ">" | ">>" if depth == 0 => return Some(i).filter(|n| *n > 0),
                        // a name after a whole type is the macro's own: `from Decimal`
                        _ if depth == 0 && i > 0 && name(Some(t)).is_some() && ends(&ts[i - 1]) && !matches!(&ts[i - 1], T::Tok(p, _) if p.starts_with('\'') || matches!(&**p, "dyn" | "impl" | "for" | "mut" | "const" | "fn" | "unsafe" | "extern")) && !matches!(&ts[i - 1], T::Group(..)) => return Some(i),
                        ">" => depth -= 1,
                        ">>" => depth -= 2,
                        "," | "=>" | ":" | "=" | ";" | "|" | "as" | "where" | ">=" | ">>=" if depth <= 0 => return Some(i).filter(|n| *n > 0),
                        _ => {}
                    },
                    T::Group('{' | ' ', ..) if depth <= 0 => return Some(i).filter(|n| *n > 0),
                    // `[u8]` begins a type or follows its `&`; after a whole type it is the macro's own
                    T::Group('[', ..) if depth <= 0 && i > 0 && !matches!(&ts[i - 1], T::Tok(x, _) if matches!(&**x, "&" | "mut" | "const" | "&&" | "->") || x.starts_with('\'')) => return Some(i),
                    _ => {}
                }
            }
            Some(ts.len())
        }
        _ => None,
    }
}

/// what the call `m!(ts)` is written out as, the first of its rules that takes all of `ts`
pub fn expand(m: &Macro, ts: &[T]) -> Option<Vec<T>> {
    m.rules.iter().find_map(|(l, r)| {
        let mut b = Binds::new();
        (take(l, ts, 0, &mut b)? == ts.len()).then_some(())?;
        let mut out = Vec::new();
        let mut own = Vec::new();
        variables(r, &b, &mut own);
        if own.is_empty() {
            write(r, &[&b], &mut out)?;
        } else {
            let nr = WROTE.with(|w| w.replace(w.get() + 1));
            write(&renamed(r, &own, nr), &[&b], &mut out)?;
        }
        Some(out)
    })
}

thread_local! {
    /// how many expansions gave names of their own
    static WROTE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The names a rule gives the variables of a macro it writes, `$d x` where `$d` stands for a `$`: each time the rule
/// is written out they are other names, so two rounds of it can stand side by side.
fn variables(ts: &[T], b: &Binds, out: &mut Vec<Arc<str>>) {
    for (i, t) in ts.iter().enumerate() {
        match t {
            T::Group(_, g, ..) => variables(g, b, out),
            t if is(t, "$") && name(ts.get(i + 1)).is_some_and(|v| matches!(b.get(&v), Some(B::One(x)) if matches!(&x[..], [d] if is(d, "$")))) => out.extend(name(ts.get(i + 2))),
            _ => {}
        }
    }
}

fn renamed(ts: &[T], own: &[Arc<str>], nr: usize) -> Vec<T> {
    ts.iter()
        .map(|t| match t {
            T::Tok(x, a) if own.contains(x) => T::Tok(format!("{x}__{nr}").into(), *a),
            T::Group(o, g, a, z) => T::Group(*o, renamed(g, own, nr).into(), *a, *z),
            t => t.clone(),
        })
        .collect()
}

fn bound<'b>(env: &[&'b Binds], v: &str) -> Option<&'b B> {
    env.iter().rev().find_map(|b| b.get(v))
}

fn write(ts: &[T], env: &[&Binds], out: &mut Vec<T>) -> Option<()> {
    let mut i = 0;
    while i < ts.len() {
        match (&ts[i], ts.get(i + 1)) {
            (T::Tok(d, _), Some(T::Group('(', g, ..))) if &**d == "$" => {
                let (sep, _, n) = repeat(&ts[i + 2..])?;
                let mut vars = Vec::new();
                used(g, &mut vars);
                let many: Vec<&Vec<Binds>> = vars.iter().filter_map(|v| match bound(env, v) { Some(B::Many(m)) => Some(m), _ => None }).collect();
                let times = many.iter().map(|m| m.len()).max()?;
                for k in 0..times {
                    if let (Some(s), true) = (&sep, k > 0) {
                        out.push(T::Tok(s.clone(), place(&ts[i + 2])));
                    }
                    let mut e = env.to_vec();
                    e.extend(many.iter().filter_map(|m| m.get(k)));
                    write(g, &e, out)?;
                }
                i += 2 + n;
            }
            (T::Tok(d, at), v) if &**d == "$" && name(v).is_some() => {
                let v = name(v)?;
                match bound(env, &v) {
                    Some(B::One(x)) => out.extend(x.iter().cloned()),
                    Some(B::Many(_)) => return None,
                    None if &*v == "crate" => out.push(T::Tok(CRATE.into(), *at)),
                    // a `$x` of a macro this one writes
                    None => out.extend([ts[i].clone(), ts[i + 1].clone()]),
                }
                i += 2;
            }
            (T::Group(o, g, a, z), _) => {
                let mut inner = Vec::new();
                write(g, env, &mut inner)?;
                out.push(T::Group(*o, inner.into(), *a, *z));
                i += 1;
            }
            (t, _) => {
                out.push(t.clone());
                i += 1;
            }
        }
    }
    Some(())
}

fn used(ts: &[T], out: &mut Vec<Arc<str>>) {
    for (i, t) in ts.iter().enumerate() {
        match t {
            T::Group(_, g, ..) => used(g, out),
            t if is(t, "$") => out.extend(name(ts.get(i + 1))),
            _ => {}
        }
    }
}

/// a value may end at the token: an `if` after it begins something else
fn ends(t: &T) -> bool {
    match t {
        T::Group(..) => true,
        T::Tok(x, _) => (x.starts_with(word) || x.ends_with(['"', '\''])) && !matches!(&**x, "else" | "return" | "break" | "in" | "match" | "move" | "as" | "yield"),
    }
}

/// `0 1 i8::MIN`: a value begins at `t` where another has ended
fn follows(before: &T, t: &T) -> bool {
    const KEY: &[&str] = &["as", "async", "await", "break", "const", "continue", "dyn", "else", "for", "if", "impl", "in", "let", "loop", "match", "move", "mut", "raw", "ref", "return", "static", "unsafe", "while", "yield"];
    let value = |t: &T| matches!(t, T::Tok(x, _) if (x.starts_with(word) || x.ends_with('"')) && !KEY.contains(&&**x));
    value(before) && value(t)
}

pub fn place(t: &T) -> At {
    match t {
        T::Tok(_, a) | T::Group(_, _, a, _) => *a,
    }
}

/// The tokens as text, and where each byte of it that starts a token was written. An expression that stood for one
/// token goes in parentheses where `a + b` in the place of `$x` would read otherwise.
pub fn text(ts: &[T], out: &mut String, from: &mut Vec<(usize, At)>) {
    // between the two `|` of a closure
    let mut params = false;
    for (i, t) in ts.iter().enumerate() {
        params = if is(t, "|") { !params && (i == 0 || !ends(&ts[i - 1]) || is(&ts[i - 1], "move")) } else { params };
        let alone = ts.len() == 1 || [i.checked_sub(1), Some(i + 1)].into_iter().flatten().all(|j| ts.get(j).is_none_or(|n| matches!(n, T::Tok(x, _) if matches!(&**x, "," | ";" | "=" | "=>" | ":" | "->" | "<" | ">"))));
        match t {
            T::Tok(x, _) if &**x == END => out.push_str(if i + 1 < ts.len() { ";" } else { "" }),
            // `impl<> X` and `|a, b,|`, which the grammar does not know
            T::Tok(x, _) if &**x == "," && params && ts.get(i + 1).is_some_and(|t| is(t, "|")) => {}
            T::Tok(x, _) if &**x == "<" && ts.get(i + 1).is_some_and(|t| is(t, ">")) || &**x == ">" && i > 0 && is(&ts[i - 1], "<") => {}
            T::Tok(x, a) => {
                from.push((out.len(), *a));
                out.push_str(x);
            }
            T::Group(' ', g, ..) if alone => text(g, out, from),
            T::Group(':', g, ..) => text(g, out, from),
            T::Group(o, g, a, z) => {
                let (o, c) = match o {
                    '[' => ('[', ']'),
                    '{' => ('{', '}'),
                    _ => ('(', ')'),
                };
                from.push((out.len(), *a));
                out.push(o);
                text(g, out, from);
                from.push((out.len(), *z));
                out.push(c);
            }
        }
        let glued = matches!((t, ts.get(i + 1)), (T::Tok(a, _), Some(T::Tok(b, _))) if !a.ends_with(word) || !b.starts_with(word)) && matches!((t, ts.get(i + 1)), (_, Some(T::Tok(b, _))) if matches!(&**b, "." | "::" | "?" | "," | ";" | "!")) || matches!(t, T::Tok(a, _) if matches!(&**a, "." | "::" | "&" | "!" | "#" | "$"));
        if !glued {
            out.push(' ');
        }
    }
}

/// the token joins two values, or makes one of the next: what stands beside `$x` could be read into it
fn joins(t: &T) -> bool {
    matches!(t, T::Tok(x, _) if !x.starts_with(word) && !matches!(&**x, "." | "::" | "?" | "!") && !x.starts_with(['"', '\'']) || &**x == "as")
}

/// What `thread_local! { static A: T = x; }` writes: `static A: LocalKey<T> = x;`.
pub fn statics(ts: &[T]) -> Option<Vec<T>> {
    let mut out = Vec::new();
    for item in ts.split(|t| is(t, ";")).filter(|i| !i.is_empty()) {
        let colon = item.iter().position(|t| is(t, ":"))?;
        let at = colon + item[colon..].iter().position(|t| is(t, "="))?;
        let here = place(&item[colon]);
        let tok = |s: &str| T::Tok(s.into(), here);
        out.extend_from_slice(&item[..=colon]);
        out.extend([tok("LocalKey"), tok("<")]);
        out.extend_from_slice(&item[colon + 1..at]);
        out.extend([tok(">"), item[at].clone()]);
        out.extend(item[at + 1..].iter().filter(|t| !is(t, "const")).cloned());
        out.push(tok(";"));
    }
    Some(out).filter(|o| !o.is_empty())
}

/// What `paste! { fn [<get_ $x:snake>]() }` writes: each `[< .. >]` as the one name its pieces make.
pub fn paste(ts: &[T]) -> Option<Vec<T>> {
    ts.iter()
        .map(|t| match t {
            T::Group('[', g, a, _) if g.len() > 2 && is(&g[0], "<") && is(&g[g.len() - 1], ">") => Some(T::Tok(pasted(&g[1..g.len() - 1])?.into(), g.get(1).map_or(*a, place))),
            T::Group(o, g, a, z) => Some(T::Group(*o, paste(g)?.into(), *a, *z)),
            t => Some(t.clone()),
        })
        .collect()
}

fn pasted(ts: &[T]) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < ts.len() {
        match &ts[i] {
            T::Tok(x, _) if &**x == ":" => {
                let (last, how) = (parts.last_mut()?, name(ts.get(i + 1))?);
                *last = match &*how {
                    "lower" => last.to_lowercase(),
                    "upper" => last.to_uppercase(),
                    "snake" => snake(last),
                    "camel" => last.split('_').map(|w| w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect::<String>()).collect(),
                    _ => return None,
                };
                i += 1;
            }
            T::Tok(x, _) => parts.push(x.trim_matches('"').trim_start_matches("r#").replace('-', "_")),
            T::Group(' ' | ':', g, ..) => parts.push(pasted(g)?),
            T::Group(..) => return None,
        }
        i += 1;
    }
    let all = parts.concat();
    (!all.is_empty() && all.trim_start_matches('\'').chars().all(word)).then_some(all)
}

fn snake(s: &str) -> String {
    let mut out = String::new();
    let mut before = '_';
    for c in s.chars() {
        if c.is_uppercase() && before != '_' && !before.is_uppercase() {
            out.push('_');
        }
        out.extend(c.to_lowercase());
        before = c;
    }
    out
}

/// The branches of a `select!` as code the grammar knows, an expression a branch: `P = F, if C => H` is
/// `if C { if let P = (F).await { H } }`, and `else => H` a block. None where it is another crate's form (`recv(r) -> m => ..`).
pub fn select(ts: &[T]) -> Option<Vec<T>> {
    let mut out = Vec::new();
    let mut i = if ts.len() > 1 && is(&ts[0], "biased") && is(&ts[1], ";") { 2 } else { 0 };
    while i < ts.len() {
        let k = i + ts[i..].iter().position(|t| is(t, "=>"))?;
        let (head, a) = (&ts[i..k], place(&ts[k]));
        let tok = |x: &str| T::Tok(x.into(), a);
        let block = |x: Vec<T>| T::Group('{', x.into(), a, a);
        i = k + 2;
        let mut does = ts.get(k + 1..i)?.to_vec();
        if !matches!(does[0], T::Group('{', ..)) || ts.get(i).is_some_and(|t| is(t, ".") || is(t, "?")) {
            i = k + 1 + ts[k + 1..].iter().position(|t| is(t, ",")).unwrap_or(ts.len() - k - 1);
            does = vec![block(ts[k + 1..i].to_vec())];
        }
        i += ts.get(i).is_some_and(|t| is(t, ",")) as usize;
        if let Some(e) = head.iter().position(|t| is(t, "=")) {
            let guard = (e..head.len()).find(|j| is(&head[*j], ",") && head.get(j + 1).is_some_and(|t| is(t, "if")));
            let mut one = vec![tok("if"), tok("let")];
            one.extend_from_slice(&head[..e]);
            one.extend([tok("="), T::Group('(', head[e + 1..guard.unwrap_or(head.len())].into(), place(&head[e]), a), tok("."), tok("await")]);
            one.append(&mut does);
            if let Some(g) = guard {
                one = head[g + 1..].iter().cloned().chain([block(one)]).collect();
            }
            out.append(&mut one);
        } else if head.len() == 1 && ["else", "complete", "default"].iter().any(|w| is(&head[0], w)) {
            out.append(&mut does);
        } else {
            return None;
        }
        out.push(tok(","));
    }
    (!out.is_empty()).then_some(out)
}

/// the same tokens, each at the place `to` gives for it
pub fn moved(ts: Vec<T>, to: &dyn Fn(At) -> At) -> Vec<T> {
    ts.into_iter()
        .map(|t| match t {
            T::Tok(x, a) => T::Tok(x, to(a)),
            T::Group(o, g, a, z) => T::Group(o, moved(g.to_vec(), to).into(), to(a), to(z)),
        })
        .collect()
}

/// `$crate` written as the crate it is where it stands
pub fn homed<'h>(ts: Vec<T>, home: &dyn Fn(At) -> &'h str) -> Vec<T> {
    ts.into_iter()
        .map(|t| match t {
            T::Tok(x, a) if &*x == CRATE => T::Tok(home(a).into(), a),
            T::Group(o, g, a, z) => T::Group(o, homed(g.to_vec(), home).into(), a, z),
            t => t,
        })
        .collect()
}

/// the tokens without their attributes
pub fn bare(ts: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    for t in ts {
        match t {
            T::Group('[', ..) if out.last().is_some_and(|t| is(t, "#")) => {
                out.pop();
            }
            T::Group(o, g, a, z) => out.push(T::Group(*o, bare(g).into(), *a, *z)),
            t => out.push(t.clone()),
        }
    }
    out
}

/// a type written `Set::<u8>`, which the grammar knows in an expression alone, as `Set<u8>`: the whole of `ts` where it is one,
/// and what a `:` or a `->` says is of it
pub fn typed(ts: &[T], whole: bool) -> Vec<T> {
    let path = |t: &T| is(t, "::") || matches!(t, T::Tok(x, _) if x.starts_with(|c: char| c == '_' || c.is_alphabetic()));
    let said = |i: usize| ts[..i].iter().rposition(|t| !path(t)).is_some_and(|j| is(&ts[j], ":") || is(&ts[j], "->"));
    let called = |i: usize| ts.get(closed(ts, i)).is_some_and(|t| is(t, "::") || matches!(t, T::Group('(' | '{', ..)));
    let written = |(i, t): (usize, &T)| match t {
        t if is(t, "::") && ts.get(i + 1).is_some_and(|n| is(n, "<")) && (whole || said(i) && !called(i + 1)) => None,
        T::Group(o, g, a, z) => Some(T::Group(*o, typed(g, matches!(o, ' ' | ':') && (whole || said(i))).into(), *a, *z)),
        t => Some(t.clone()),
    };
    ts.iter().enumerate().filter_map(written).collect()
}

/// the place after the `>` of the `<` at `i`
fn closed(ts: &[T], i: usize) -> usize {
    let mut open = 0;
    let step = |t: &T| match t {
        T::Tok(x, _) if matches!(&**x, "<" | "<<") => x.len() as isize,
        T::Tok(x, _) if matches!(&**x, ">" | ">>") => -(x.len() as isize),
        _ => 0,
    };
    let ends = |t: &T| {
        open += step(t);
        open <= 0
    };
    ts[i..].iter().position(ends).map_or(ts.len(), |n| i + n + 1)
}

impl Macro {
    /// its body has a `macro_rules!` of its own
    pub fn declares(&self) -> bool {
        self.rules.iter().any(|(_, b)| b.iter().any(|t| is(t, "macro_rules")))
    }
}

/// the macros `ts` declares, by name, each with the tokens of its rules
pub fn declared(ts: &[T]) -> Vec<(Arc<str>, Arc<[T]>)> {
    let at = |i: usize| match &ts[i..] {
        [m, _, n, T::Group(_, g, ..), ..] if is(m, "macro_rules") => Some((name(Some(n))?, g.clone())),
        _ => None,
    };
    (0..ts.len()).filter_map(at).collect()
}

/// The tokens with each call of a macro `named` finds written out in its place, and what those write in turn. A call
/// stands for one value where it is a part of an expression, and for its statements or items where it stands alone.
pub fn deep<'m>(ts: Vec<T>, named: &dyn Fn(&str, At) -> Option<&'m Macro>, fuel: &mut usize, depth: usize) -> Option<Vec<T>> {
    if depth > 200 {
        return None;
    }
    let mut out: Vec<T> = Vec::new();
    let mut i = 0;
    while i < ts.len() {
        if is(&ts[i], "macro_rules") {
            let n = 4.min(ts.len() - i);
            out.extend_from_slice(&ts[i..i + n]);
            i += n;
            continue;
        }
        let T::Group(o, g, a, z) = &ts[i] else {
            out.push(ts[i].clone());
            i += 1;
            continue;
        };
        i += 1;
        if *o == ':' && ts.get(i).is_some_and(|t| is(t, "!")) {
            out.extend_from_slice(g);
            continue;
        }
        // `a::b!( .. )`: how many tokens before the group are its name
        let mut n = 0;
        if out.len() > 1 && is(&out[out.len() - 1], "!") && name(out.get(out.len() - 2)).is_some() {
            n = 2;
            while out.len() > n + 1 && is(&out[out.len() - n - 1], "::") && name(out.get(out.len() - n - 2)).is_some() {
                n += 2;
            }
        }
        let path: String = out[out.len() - n..].iter().map(|t| if let T::Tok(x, _) = t { &**x } else { "" }).filter(|x| *x != "!").collect();
        let got = if n > 0 { named(&path, place(&out[out.len() - 2])).and_then(|m| expand(m, g)) } else { None };
        let Some(got) = got else {
            out.push(T::Group(*o, deep(g.to_vec(), named, fuel, depth)?.into(), *a, *z));
            continue;
        };
        *fuel = fuel.checked_sub(1)?;
        out.truncate(out.len() - n);
        let got = deep(got, named, fuel, depth + 1)?;
        let first = out.last().is_none_or(|t| is(t, ";") || is(t, END) || matches!(t, T::Group('{', ..)));
        let last = ts.get(i).is_none_or(|t| is(t, ";")) || *o == '{';
        // `#[cfg(unix)] m! { .. }`: the attribute is on all it writes
        let under = matches!(out.last(), Some(T::Group('[', ..))) && out.iter().nth_back(1).is_some_and(|t| is(t, "#"));
        if first && last || got.len() < 2 {
            out.extend(got);
        } else if under || got.iter().any(|t| is(t, ";")) {
            out.push(T::Group('{', got.into(), *a, *z));
        } else if got.iter().any(joins) {
            out.push(T::Group(' ', got.into(), *a, *z));
        } else {
            out.extend(got);
        }
    }
    Some(out)
}
