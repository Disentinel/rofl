//! Where the model of an answer stopped, said under the answer. A model names what it does not know in relations of its own,
//! and an answer without them reads as "there is none"; so the model says which of them make an answer short,
//!
//!   short_by[fixpointplan](callees, code, "callees_unknown[code]($1, At, Why)", "calls whose callee ... ").
//!
//! and `rofl ask` asks that question beside its own, `$1`, `$2` the arguments as asked, and says its rows below.
use crate::place::Place;
use rofl::session::Answer;
use std::collections::HashMap;

/// Rows said by their line; the rest is counted.
const LINES: usize = 12;
/// A file longer than this holds facts of a scan, not a model's rules.
const RULES: u64 = 1 << 20;
const SAYS: &str = "short_by[fixpointplan](";
const DRAWS: &str = "tree_of[fixpointplan](";

/// A question asked beside an answer, and what its rows are; `draws` where they are the roots of the tree the answer is.
pub struct Unsaid { pub q: String, what: String, pub draws: Option<crate::tree::Draws> }

/// The arguments of a literal's text, from after its `(`: cut at the commas outside quotes and brackets.
fn args(rest: &str) -> Vec<String> {
    let (mut out, mut one, mut depth, mut quoted, mut prev) = (Vec::new(), String::new(), 0, false, ' ');
    for c in rest.chars() {
        match c {
            '"' if prev != '\\' => quoted = !quoted,
            '(' | '[' if !quoted => depth += 1,
            ')' if !quoted && depth == 0 => { out.push(one.trim().to_string()); return out; }
            ')' | ']' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => { out.push(std::mem::take(&mut one).trim().to_string()); prev = c; continue; }
            _ => {}
        }
        one.push(c);
        prev = c;
    }
    Vec::new()
}

/// What the model's files say makes an answer to `q` short, asked with the arguments of `q`.
pub fn beside(q: &str, files: &[String]) -> Vec<Unsaid> {
    let Some((name, rest)) = q.trim().split_once('(') else { return Vec::new() };
    let Some((rel, book)) = name.split_once('[').and_then(|(r, b)| Some((r, b.strip_suffix(']')?))) else { return Vec::new() };
    let asked = args(rest);
    let mut out: Vec<Unsaid> = Vec::new();
    for f in files.iter().filter(|f| std::fs::metadata(f).is_ok_and(|m| m.len() < RULES)) {
        let Ok(t) = std::fs::read_to_string(f) else { continue };
        for (l, drawn) in t.lines().filter_map(|l| l.strip_prefix(SAYS).map(|r| (r, false)).or_else(|| l.strip_prefix(DRAWS).map(|r| (r, true)))) {
            let said = args(l);
            let [r, b, .., p, what] = &said[..] else { continue };
            if r != rel || b != book { continue; }
            let draws = if drawn { crate::tree::Draws::of(&said[2..said.len() - 1], &asked) } else { None };
            let (p, what) = if drawn { (what, "") } else { (p, what.trim_matches('"')) };
            let q = (1..=asked.len()).rev().fold(p.trim_matches('"').to_string(), |p, i| p.replace(&format!("${i}"), &asked[i - 1]));
            if !q.contains('$') && out.iter().all(|u| u.q != q) { out.push(Unsaid { q, what: what.to_string(), draws }); }
        }
    }
    out
}

/// What the lines of the model's files that begin with `begin`, a fact written out, say: the file, and its arguments.
fn facts<'a>(begin: &'a str, files: &'a [String]) -> impl Iterator<Item = (&'a String, Vec<String>)> {
    files.iter().filter(|f| std::fs::metadata(f).is_ok_and(|m| m.len() < RULES)).filter_map(|f| Some((f, std::fs::read_to_string(f).ok()?)))
        .flat_map(move |(f, t)| t.lines().filter_map(|l| l.strip_prefix(begin)).flat_map(|l| l.split(begin)).map(|l| (f, args(l))).collect::<Vec<_>>())
}

/// What `q` is answered over where a model says it, `asked_over[fixpointplan](does, search, "sr_key[search](S, J, M, C)").`:
/// the file that says so, whose rules answer it, and the questions whose rows they read. Its world holds those rows and
/// the fact the question is asked by, and nothing of the code is evaluated for it.
pub fn over(q: &str, files: &[String]) -> Option<(String, Vec<String>)> {
    let (rel, book) = q.trim().split_once('(')?.0.split_once('[').and_then(|(r, b)| Some((r, b.strip_suffix(']')?)))?;
    let said: Vec<(&String, String)> = facts("asked_over[fixpointplan](", files).filter_map(|(f, a)| if let [r, b, q] = &a[..] { (r == rel && b == book).then(|| (f, q.trim_matches('"').to_string())) } else { None }).collect();
    Some((said.first()?.0.clone(), said.into_iter().map(|(_, q)| q).collect()))
}

/// The questions a model says agents ask often, `asked_often[fixpointplan](callers, code).`, where `asked` names one of
/// them, each with what `rofl ask` asks beside it, or with what it is answered over: a world evaluated for one of them
/// holds them all, so that the first question of each other kind finds its rows (facts/findings.rofl,
/// f_the_common_questions_are_one_cone).
pub fn often(asked: &[String], files: &[String]) -> Vec<String> {
    let beside = |(r, b): (String, String)| {
        let q = format!("{r}[{b}](\"x\", A, B)");
        if let Some((_, qs)) = over(&q, files) { return qs; }
        beside(&q, files).into_iter().map(|u| u.q).chain(crate::mentions::beside(&q, files)).chain([q]).collect::<Vec<_>>()
    };
    let said = facts("asked_often[fixpointplan](", files).filter_map(|(_, a)| if let [r, b] = &a[..] { Some((r.clone(), b.clone())) } else { None });
    let rels: Vec<String> = said.flat_map(beside).filter_map(|q| q.split('(').next().map(String::from)).collect();
    if rels.iter().any(|r| asked.iter().any(|a| a == r || r.split('[').next() == Some(a))) { rels } else { Vec::new() }
}

/// The rows of `a`, the answer to `u`, under the answer they make short: nothing where there are none.
pub fn said(u: &Unsaid, a: &Answer, places: &HashMap<String, Place>) -> Option<String> {
    if a.rows.is_empty() { return None; }
    let mut rows: Vec<String> = a.rows.iter().map(|r| {
        let (at, of): (Vec<_>, Vec<_>) = r.iter().partition(|v| places.contains_key(*v));
        let mut at: Vec<String> = at.iter().map(|v| crate::place::said(&places[*v])).collect();
        at.dedup();
        let at = at.join("  <-  ");
        if of.is_empty() { at } else { format!("{at}  ({})", of.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")) }
    }).collect();
    rows.sort_by(|x, y| rofl::term::cmp_js(x, y));
    rows.dedup();
    let more = if rows.len() > LINES { format!("\n  and {} more", rows.len() - LINES) } else { String::new() };
    Some(format!("NOT KNOWN, {}: {} (`rofl ask '{}'`)\n  {}{more}", rows.len(), u.what, u.q, rows[..rows.len().min(LINES)].join("\n  ")))
}

/// The same for `--json`.
pub fn json(u: &Unsaid, a: &Answer, places: &HashMap<String, Place>) -> serde_json::Value {
    serde_json::json!({ "question": u.q, "says": u.what, "vars": a.vars, "rows": a.rows, "places": crate::place::json(places) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_beside_takes_the_arguments_as_asked() {
        assert_eq!(args("\"f(a, b)\", S, g(X, Y)) rest"), ["\"f(a, b)\"", "S", "g(X, Y)"]);
        let f = std::env::temp_dir().join(format!("unsaid-{}.rofl", std::process::id()));
        std::fs::write(&f, "short_by[fixpointplan](callees, code, \"lost[code]($1, At, Why)\", \"calls, all of them\").\n").unwrap();
        let files = [f.to_string_lossy().into_owned()];
        let got = beside("callees[code](\"A.f\", S, C)", &files);
        assert_eq!(got.iter().map(|u| (u.q.as_str(), u.what.as_str())).collect::<Vec<_>>(), [("lost[code](\"A.f\", At, Why)", "calls, all of them")]);
        assert!(beside("callees[rust](\"f\", S, C)", &files).is_empty());
        let _ = std::fs::remove_file(f);
    }
}
