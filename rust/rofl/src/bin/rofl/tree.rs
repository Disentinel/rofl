//! An answer whose rows are steps of one climb, drawn as a tree. A model says which relation is one,
//!
//!   tree_of[fixpointplan](callers_all, code, 1, 4, runs, one_of_many, "led_from[code]($1, F)").
//!
//! its book, the column a branch grows from and the column it leads to, the value that goes without saying where a column
//! has no place, the one the climb stops at, and the question whose rows are the roots. Each function is opened once, at the fewest steps from a root;
//! met again it is said and not opened. A level is cut at WIDE branches and the whole at LINES, the nearest steps kept, and
//! what was cut is counted where it was cut. `--json` has every row.
use crate::place::Place;
use rofl::session::Answer;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Branches said of one node, and lines of the whole tree.
const WIDE: usize = 12;
const LINES: usize = 120;
/// Letters of a line of code said of a call, and of the function it stands in.
const CODE: usize = 100;

/// How a relation is drawn: the columns of the question, counted from 0.
pub struct Draws { from: usize, to: usize, plain: String, stop: String, args: Vec<String> }

impl Draws {
    /// From what `tree_of` says after the relation and its book, and the arguments asked.
    pub fn of(says: &[String], args: &[String]) -> Option<Draws> {
        let [from, to, plain, stop] = says else { return None };
        Some(Draws { from: from.parse().ok()?, to: to.parse().ok()?, plain: plain.clone(), stop: stop.clone(), args: args.to_vec() })
    }
}

struct Step { site: String, also: Vec<String>, how: String, to: String }

fn cut(t: &str) -> String {
    if t.chars().count() > CODE { format!("{}…", t.chars().take(CODE).collect::<String>()) } else { t.to_string() }
}

fn at(v: &str, places: &HashMap<String, Place>) -> (String, usize, String) {
    match places.get(v) {
        Some(p) => (p.at[0].clone(), p.at.get(1).and_then(|l| l.parse().ok()).unwrap_or(0), p.text.clone().unwrap_or_default()),
        None => (v.to_string(), 0, String::new()),
    }
}

/// Whether a function at this line is the program of its file: nothing of a function is written there.
fn top_of_file(line: usize, text: &str) -> bool {
    line <= 1 && ["//", "/*", "import ", "#!", "'use ", "\"use ", "export * ", "export {"].iter().any(|h| text.starts_with(h))
}

/// The rows of `a` as a tree from `roots`; None where the question leaves out a column the tree needs.
pub fn said(d: &Draws, a: &Answer, roots: &[String], places: &HashMap<String, Place>) -> Option<String> {
    let col = |i: usize| d.args.get(i).and_then(|v| a.vars.iter().position(|x| x == v));
    let (from, to) = (col(d.from)?, col(d.to)?);
    let rest: Vec<usize> = (0..a.vars.len()).filter(|i| ![from, to].contains(i)).collect();
    // each node's steps, one for all the calls that one function makes of it
    let mut steps: HashMap<&str, BTreeMap<(String, String), Vec<String>>> = HashMap::new();
    for r in &a.rows {
        let site = rest.iter().map(|&i| &r[i]).find(|v| places.contains_key(*v)).unwrap_or(&r[to]).clone();
        let how: Vec<&str> = rest.iter().map(|&i| r[i].as_str()).filter(|v| !places.contains_key(*v) && *v != d.plain).collect();
        steps.entry(&r[from]).or_default().entry((r[to].clone(), how.join(", "))).or_default().push(site);
    }
    let steps: HashMap<&str, Vec<Step>> = steps.into_iter().map(|(n, to)| {
        let mut all: Vec<Step> = to.into_iter().map(|((to, how), mut sites)| {
            sites.sort_by_key(|s| { let (f, l, _) = at(s, places); (f, l) });
            sites.dedup();
            let site = sites.remove(0);
            Step { site, also: sites, how, to }
        }).collect();
        // (the program's own code first, its tests after it)
        all.sort_by_key(|s| { let (f, l, _) = at(&s.site, places); (crate::mentions::is_test(&f), f, l) });
        (n, all)
    }).collect();
    // level by level, so that a function is opened at its nearest and the lines run out farthest from the root
    let mut roots: Vec<&str> = roots.iter().map(String::as_str).collect();
    roots.sort_by_key(|r| { let (f, l, _) = at(r, places); (crate::mentions::is_test(&f), f, l) });
    roots.dedup();
    let mut opened: HashSet<&str> = roots.iter().copied().collect();
    let mut left = LINES;
    let mut shown: HashMap<&str, usize> = HashMap::new();
    let mut next: VecDeque<&str> = roots.iter().copied().collect();
    let mut opens: HashSet<(&str, usize)> = HashSet::new();
    while let Some(n) = next.pop_front() {
        let Some(all) = steps.get(n) else { continue };
        let k = all.len().min(WIDE).min(left);
        left -= k;
        shown.insert(n, k);
        for (i, s) in all[..k].iter().enumerate() {
            if opened.insert(&s.to) { opens.insert((n, i)); next.push_back(&s.to); }
        }
    }
    let mut out = String::new();
    let mut stack: Vec<(&str, usize, usize)> = Vec::new();
    for r in &roots {
        let (f, l, t) = at(r, places);
        out.push_str(&if l == 0 { format!("{f}\n") } else { format!("{f}:{l}  {}\n", cut(&t)) });
        if !steps.contains_key(r) { out.push_str("  nothing the model knows calls it\n"); }
        stack.push((r, 0, 1));
        while let Some((n, i, deep)) = stack.pop() {
            let (Some(all), Some(&k)) = (steps.get(n), shown.get(n)) else { continue };
            let pad = "  ".repeat(deep);
            if i == k {
                if k < all.len() { out.push_str(&format!("{pad}… {} more above it\n", all.len() - k)); }
                continue;
            }
            stack.push((n, i + 1, deep));
            let s = &all[i];
            let ((f, l, t), (g, o, h)) = (at(&s.site, places), at(&s.to, places));
            out.push_str(&format!("{pad}{f}:{l}  {}", cut(&t)));
            if !s.also.is_empty() { out.push_str(&format!("  (and {})", s.also.iter().map(|s| at(s, places).1.to_string()).collect::<Vec<_>>().join(", "))); }
            if !s.how.is_empty() { out.push_str(&format!("  [{}]", s.how)); }
            if top_of_file(o, &h) { out.push_str("  <- the top of the file"); }
            else if (&f, l) != (&g, o) { out.push_str(&format!("  <- {}{o}  {}", if f == g { String::new() } else { format!("{g}:") }, cut(&h))); }
            if opens.contains(&(n, i)) { stack.push((&s.to, 0, deep + 1)); }
            else if steps.contains_key(s.to.as_str()) { out.push_str("  (^ said elsewhere in the tree)"); }
            out.push('\n');
        }
    }
    let functions: HashSet<&str> = a.rows.iter().map(|r| r[to].as_str()).collect();
    let (total, said) = (steps.values().map(Vec::len).sum::<usize>(), shown.values().sum::<usize>());
    if total > 0 {
        let on: HashSet<&str> = steps.values().flatten().filter(|s| s.how != d.stop).map(|s| s.to.as_str()).collect();
        let mut ends: Vec<_> = on.iter().filter(|f| !steps.contains_key(**f)).map(|f| at(f, places)).collect();
        ends.sort_by_key(|(f, l, _)| (crate::mentions::is_test(f), f.clone(), *l));
        out.push_str(&format!("\nabove: {} function{}, {} of them called by nothing the model knows", functions.len(), if functions.len() == 1 { "" } else { "s" }, ends.len()));
        let stops = total - steps.values().flatten().filter(|s| s.how != d.stop).count();
        if stops > 0 { out.push_str(&format!("\n[{}] {stops}: the call runs whatever its function was handed or keeps, this among it: the climb goes on from who handed it over, not from there", d.stop)); }
        if said < total {
            for (f, l, t) in ends.iter().take(WIDE) { out.push_str(&if top_of_file(*l, t) { format!("\n  {f}  the top of the file") } else { format!("\n  {f}:{l}  {}", cut(t)) }); }
            if ends.len() > WIDE { out.push_str(&format!("\n  and {} more", ends.len() - WIDE)); }
            out.push_str(&format!("\nCUT: {said} of {total} branches are said, the nearest first, {WIDE} of one function at most; go on from a function by its place, at(\"FILE\", LINE) in the stead of the name, or take every row with --json"));
        }
    }
    Some(out.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(calls: &[(&str, &str)]) -> (Answer, HashMap<String, Place>) {
        let (mut places, mut rows) = (HashMap::new(), Vec::new());
        for (i, (from, to)) in calls.iter().enumerate() {
            for n in [from, to] { places.insert(n.to_string(), Place { at: vec![format!("{n}.ts"), "3".into()], text: Some(format!("function {n}() {{")), end: None }); }
            places.insert(format!("s{i}"), Place { at: vec![format!("{to}.ts"), "4".into()], text: Some(format!("{from}();")), end: None });
            rows.push(vec![from.to_string(), "runs".into(), format!("s{i}"), to.to_string()]);
        }
        (Answer { vars: ["F", "H", "S", "C"].map(String::from).to_vec(), rows, keys: Vec::new(), scanned: 0, probed: false, micros: 0, shrugs: Vec::new(), partial: false, short: None }, places)
    }

    fn draws() -> Draws {
        Draws::of(&["1", "4", "runs", "one"].map(String::from), &["\"f\"", "F", "H", "S", "C"].map(String::from)).unwrap()
    }

    #[test]
    fn a_ring_is_opened_once_and_the_top_is_counted() {
        let (a, p) = world(&[("f", "g"), ("g", "f"), ("g", "main")]);
        assert_eq!(said(&draws(), &a, &["f".into()], &p).unwrap(), "f.ts:3  function f() {\n  g.ts:4  f();  <- 3  function g() {\n    f.ts:4  g();  <- 3  function f() {  (^ said elsewhere in the tree)\n    main.ts:4  g();  <- 3  function main() {\n\nabove: 3 functions, 1 of them called by nothing the model knows");
    }

    #[test]
    fn a_climb_stopped_is_no_top() {
        let (mut a, p) = world(&[("f", "g"), ("f", "h")]);
        a.rows[1][1] = "one".into();
        let t = said(&draws(), &a, &["f".into()], &p).unwrap();
        assert!(t.contains("above: 2 functions, 1 of them called by nothing the model knows\n[one] 1: "), "{t}");
    }

    #[test]
    fn what_is_cut_is_counted() {
        let names: Vec<String> = (0..20).map(|i| format!("c{i:02}")).collect();
        let (a, p) = world(&names.iter().map(|n| ("f", n.as_str())).collect::<Vec<_>>());
        let t = said(&draws(), &a, &["f".into()], &p).unwrap();
        assert!(t.contains("\n  … 8 more above it\n") && t.contains("\nCUT: 12 of 20 branches"), "{t}");
    }
}
