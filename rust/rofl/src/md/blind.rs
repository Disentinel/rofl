//! Why an answer of a notebook may say less than it seems to, as playground/host.ts says it: a rule that met an expression
//! it could not evaluate (`holed`), a never that holds over nothing because a constant is a slip (`vacuous`), and what each
//! rule of an English question that finds nothing stops at (`emptied`).
use super::rx::{self, g};
use super::vocab::Vocabulary;
use crate::engine::WhynotBounds;
use crate::rofl_parse::{self, Book, Elem};
use crate::session::Session;
use crate::term::{cmp_js, Heap, Term, TermK};
use std::collections::{HashMap, HashSet};

/// The relations whose rule met an expression it could not evaluate, each with the reason, and the note its cell carries.
pub fn holed(f: &mut Session, texts: &[String], spaced: &dyn Fn(&str) -> String) -> (HashMap<String, String>, Vec<(usize, String)>) {
    let (mut by, mut notes) = (HashMap::new(), Vec::new());
    let Ok(holes) = f.ask("hole[$kernel](H, R)") else { return (by, notes) };
    if holes.rows.is_empty() { return (by, notes); }
    let mut rules: HashMap<String, (String, usize)> = HashMap::new();
    for (i, x) in texts.iter().enumerate() {
        let e = &mut f.eval;
        for c in rofl_parse::parse(&mut e.h, x).unwrap_or_default().iter().filter(|c| !c.body.is_empty()) {
            let Ok(rule) = crate::program::to_clause(&mut e.h, &e.v, c) else { continue };
            rules.insert(crate::reflect::encode_rule(&mut e.h, &e.v, &rule).0, (e.h.name(c.head.rel).to_string(), i));
        }
    }
    let mut rows = holes.rows;
    rows.sort_by(|a, b| cmp_js(&a[0], &b[0]).then_with(|| cmp_js(&a[1], &b[1])));
    for r in rows {
        let Some((rel, i)) = rx::exec(r"\$rule\((\w+)\)", &r[0]).and_then(|m| rules.get(g(&m, 1))) else { continue };
        if by.contains_key(rel) { continue; }
        let more = if r[1] == "arith_type_error" { format!(": arithmetic is on integers, with + - * / mod min max, and the only string functions are {}", crate::reflect::STR_ARITY.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")) } else { String::new() };
        notes.push((*i, format!("the rule for {} met an expression it could not evaluate ({}) and concluded nothing there{more}", spaced(rel), r[1])));
        by.insert(rel.clone(), r[1].clone());
    }
    (by, notes)
}

/// An argument of a condition: a variable by its name, or a value as the world writes it.
#[derive(Clone)]
enum Arg { Var(String), Val(String), Term }
struct Cond { rel: String, book: Option<String>, args: Vec<Arg> }
/// A rule's positive conditions, the constants its equalities give its variables put in, and whether it has an exception.
struct Conds { pos: Vec<Cond>, excepts: bool }

fn conditions(texts: &[String], rel: &str) -> Vec<Conds> {
    let mut out = Vec::new();
    for x in texts {
        let mut h = Heap::default();
        for c in rofl_parse::parse(&mut h, x).unwrap_or_default().iter().filter(|c| !c.body.is_empty() && h.name(c.head.rel) == rel) {
            let var = |t: Term| if let TermK::Var(v) = t.kind() { Some(v) } else { None };
            let value = |t: Term| var(t).is_none() && !matches!(t.kind(), TermK::Func(_));
            let mut eq = HashMap::new();
            for b in &c.body {
                let Elem::Builtin(op, l, r) = b else { continue };
                if !["=", "is"].contains(&h.name(*op)) { continue; }
                if let (Some(v), true) = (var(*l), value(*r)) { eq.insert(v, *r); } else if let (Some(v), true) = (var(*r), value(*l)) { eq.insert(v, *l); }
            }
            let arg = |t: &Term| {
                let t = var(*t).and_then(|v| eq.get(&v).copied()).unwrap_or(*t);
                match t.kind() { TermK::Var(v) => Arg::Var(h.name(v).to_string()), TermK::Func(_) => Arg::Term, _ => Arg::Val(h.canon(t)) }
            };
            let pos = c.body.iter().filter_map(|b| if let Elem::Pos(l) = b { Some(Cond {
                rel: h.name(l.rel).to_string(),
                book: match l.book { Book::Bare => Some("main".into()), Book::Named(b) => Some(h.name(b).to_string()), Book::Var(_) => None },
                args: l.args.iter().map(arg).collect(),
            }) } else { None }).collect();
            out.push(Conds { pos, excepts: c.body.iter().any(|b| match b { Elem::Neg(_) | Elem::Agg(_) => true, Elem::Builtin(op, ..) => h.name(*op) == "!=", Elem::Pos(_) => false }) });
        }
    }
    out
}

/// The rows looked at at most, for a column and for a join.
const STEPS: usize = 200_000;

/// Whether the conditions find a row together: None where it cannot be told.
fn together(f: &mut Session, pos: &[&Cond], had: &HashMap<String, String>, steps: &mut usize) -> Option<bool> {
    let Some((c, rest)) = pos.split_first() else { return Some(true) };
    let book = c.book.as_ref()?;
    let mut names: Vec<&String> = Vec::new();
    let mut args = Vec::new();
    for a in &c.args {
        args.push(match a {
            Arg::Term => return None,
            Arg::Val(v) => v.clone(),
            Arg::Var(v) => had.get(v).cloned().unwrap_or_else(|| {
                let k = names.iter().position(|n| *n == v).unwrap_or_else(|| { names.push(v); names.len() - 1 });
                format!("V{k}")
            }),
        });
    }
    let got = f.ask(&format!("{}[{book}]({})", c.rel, args.join(", "))).ok()?;
    let mut unsure = false;
    for r in &got.rows {
        *steps = steps.checked_sub(1)?;
        let mut next = had.clone();
        next.extend(got.vars.iter().zip(r).filter_map(|(v, x)| Some((names.get(v[1..].parse::<usize>().ok()?)?.to_string(), x.clone()))));
        match together(f, rest, &next, steps) { Some(true) => return Some(true), None => unsure = true, _ => {} }
    }
    (!unsure).then_some(false)
}

fn bare(c: &str) -> &str {
    let q = ['"', '\'', '`'];
    let c = c.strip_prefix(q).unwrap_or(c);
    c.strip_suffix(q).unwrap_or(c)
}

fn far(a: &[char], b: &[char]) -> usize {
    let mut d: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut p = std::mem::replace(&mut d[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let t = d[j + 1];
            d[j + 1] = (t + 1).min(d[j] + 1).min(p + usize::from(x != y));
            p = t;
        }
    }
    d[b.len()]
}

/// A value the column holds that `c` looks like a slip of: its text as another kind, a letter or two apart, or one inside the other.
fn near<'a>(c: &str, held: &'a [String]) -> Option<&'a String> {
    let a = bare(c);
    let x: Vec<char> = a.chars().collect();
    held.iter().find(|v| {
        let b = bare(v);
        let y: Vec<char> = b.chars().collect();
        a == b || far(&x, &y) <= (x.len() / 4).max(1) || x.len().min(y.len()) >= 4 && (a.contains(b) || b.contains(a))
    })
}

/// Why the conditions find no row because of a constant: the condition, the constant, and the value it looks like a slip of.
fn slip(f: &mut Session, vocab: &Vocabulary, pos: &[Cond]) -> Option<String> {
    for c in pos {
        let Some(book) = &c.book else { continue };
        for (k, a) in c.args.iter().enumerate() {
            let Arg::Val(v) = a else { continue };
            let all = format!("{}[{book}]({})", c.rel, (0..c.args.len()).map(|j| if j == k { "V".into() } else { format!("W{j}") }).collect::<Vec<String>>().join(", "));
            let Ok(got) = f.ask(&all) else { continue };
            let Some(at) = got.vars.iter().position(|x| x == "V") else { continue };
            let mut seen = HashSet::new();
            let held: Vec<String> = got.rows.into_iter().take(STEPS).map(|mut r| r.swap_remove(at)).filter(|x| seen.insert(x.clone())).collect();
            if seen.contains(v) { continue; }
            let Some(by) = near(v, &held) else { continue };
            let mut n = 0;
            let args: Vec<String> = c.args.iter().map(|x| if let Arg::Val(v) = x { v.clone() } else { n += 1; format!("V_{}", n - 1) }).collect();
            let said = format!("{}[{book}]({})", c.rel, args.join(", "));
            let said = vocab.say(&said).map_or(said, |s| rx::sub(r"\bV_\d+\b", &s, true, "some"));
            let shown = |x: &str| if rx::test(r"^[a-z]\w*$", x) { format!("`{x}`") } else { x.to_string() };
            let why = format!("its condition \"{said}\" finds no row: {} is not a value there, {} is", shown(v), shown(by));
            let mut ordered: Vec<&Cond> = pos.iter().collect();
            ordered.sort_by_key(|c| std::cmp::Reverse(c.args.iter().filter(|a| !matches!(a, Arg::Var(_))).count()));
            return (together(f, &ordered, &HashMap::new(), &mut STEPS.clone()) == Some(false)).then_some(why);
        }
    }
    None
}

/// Why a never over `rel` holds over nothing: a rule of it has an exception, and each of them a condition a slip keeps empty.
pub fn vacuous(f: &mut Session, vocab: &Vocabulary, texts: &[String], rel: &str) -> Option<String> {
    let rules = conditions(texts, rel);
    if !rules.iter().any(|r| r.excepts) { return None; }
    let why: Vec<String> = rules.iter().map(|r| slip(f, vocab, &r.pos)).collect::<Option<_>>()?;
    Some(format!("holds over nothing: {}, so its exceptions are never tested", why[0]))
}

/// Why a question in English over a sentence rules conclude finds nothing: each rule's conditions, and the furthest of them
/// whynot finds a row stops at, with the rows it stops for.
pub fn emptied(f: &mut Session, vocab: &Vocabulary, plain: &dyn Fn(&str) -> String, lit: &str) -> Option<String> {
    let (holds, text) = f.whynot(lit, &WhynotBounds { max_depth: 1, ..WhynotBounds::default() }).ok()?;
    if holds { return None; }
    let say = |x: &str| {
        let s = rx::sub(r" ?@(?:tick \d+|now)\b", &plain(&vocab.say_all(x)), true, "");
        let s = rx::sub(r", in the [\w ]+$", &s, false, "");
        let s = rx::sub(r"\?_\$\d+(?:#\d+)?", &s, true, "something");
        rx::replace(r"\?([A-Z]\w*)(?:#\d+)?", &s, true, |c| c[1].to_string())
    };
    struct Rule { head: String, body: Vec<String>, stops: Vec<(Option<usize>, String)> }
    let mut rules: Vec<Rule> = Vec::new();
    for l in text.lines() {
        if let Some(m) = rx::exec(r"^\s*rule \w+: (.*?) :- (.*)$", l) {
            rules.push(Rule { head: g(&m, 1).into(), body: super::reader::split_top(g(&m, 2)).iter().map(|b| b.trim().to_string()).collect(), stops: Vec::new() });
        } else if let (Some(r), Some(m)) = (rules.last_mut(), rx::exec(r"failed premise: (.*)$", l)) {
            let p = g(&m, 1);
            let rel = rx::exec(r"^(?:not )?(\w+)", p).map(|m| g(&m, 1).to_string());
            let at = rel.and_then(|rel| r.body.iter().position(|b| b.trim_start_matches("not ").strip_prefix(rel.as_str()).is_some_and(|t| t.starts_with(['[', '(']))));
            let why = match rx::exec(r"^not .* -- blocked: (.*) holds$", p) { Some(b) => say(g(&b, 1)), None if p.starts_with('[') => p.to_string(), None => format!("nothing says {}", say(p)) };
            r.stops.push((at, why));
        }
    }
    let each: Vec<String> = rules.iter().map(|r| {
        let last = r.stops.iter().map(|s| s.0).max().flatten();
        let mut stops: Vec<&str> = Vec::new();
        for (_, s) in r.stops.iter().filter(|s| s.0 == last) { if !stops.contains(&s.as_str()) { stops.push(s); } }
        let shown = if stops.is_empty() { String::new() } else {
            format!("; it stops {}: {}{}", if stops.len() > 1 { format!("for {}", stops.len()) } else { "at".into() }, stops.iter().take(5).copied().collect::<Vec<_>>().join(" · "), if stops.len() > 5 { " · …" } else { "" })
        };
        format!("\"{}\" needs {}{shown}", say(&r.head), r.body.iter().map(|b| say(b)).collect::<Vec<_>>().join(" and "))
    }).collect();
    (!each.is_empty()).then(|| each.join("; or "))
}
