//! What stands around a row's line, said under the row: the statement whole where it goes over several lines, the
//! conditions and the callbacks it stands under inside its function, and what the `catch` of a `try` around it does. An
//! agent read those lines with `sed` after a right answer (facts/worklist.rofl, w_rows_lack_the_code_around_them).
use crate::place::{Place, Sources};
use rofl::session::Answer;
use std::collections::HashMap;

/// An answer of more rows says its rows alone.
const ROWS: usize = 40;
/// A statement and a condition longer than so many letters are cut.
const LONG: usize = 280;
const HEAD: usize = 120;

/// A pair of brackets: where it opens, where it closes, and which it is.
struct Pair { open: usize, close: usize, brace: bool }

/// The pairs of brackets of `src`, from `from` on until one closes that opened before it; strings, comments, regular
/// expressions and the letters of Rust are passed over.
fn pairs(src: &[u8], from: usize, rust: bool) -> Vec<Pair> {
    parted(src, from, rust, &mut Vec::new())
}

/// `pairs`, and the commas that stand between the parts of the outermost of them.
fn parted(src: &[u8], from: usize, rust: bool, commas: &mut Vec<usize>) -> Vec<Pair> {
    let mut out: Vec<Pair> = Vec::new();
    // (the pairs open now; a template's `${` is one that goes back into the template when it closes)
    let mut open: Vec<(usize, bool)> = Vec::new();
    let mut last = b';';
    let mut i = from;
    let template = |mut i: usize| {
        while i < src.len() {
            match src[i] {
                b'\\' => i += 1,
                b'`' => return (i, false),
                b'$' if src.get(i + 1) == Some(&b'{') => return (i + 1, true),
                _ => {}
            }
            i += 1;
        }
        (i, false)
    };
    while i < src.len() {
        let c = src[i];
        match c {
            b'/' if src.get(i + 1) == Some(&b'/') => { while i < src.len() && src[i] != b'\n' { i += 1; } continue; }
            b'/' if src.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i < src.len() && !src[i..].starts_with(b"*/") { i += 1; }
                i += 2;
                continue;
            }
            b'/' if !rust && b"(,=:[!&|?{};>\n".contains(&last) => {
                let mut class = false;
                i += 1;
                while i < src.len() && src[i] != b'\n' && (class || src[i] != b'/') {
                    match src[i] { b'\\' => i += 1, b'[' => class = true, b']' => class = false, _ => {} }
                    i += 1;
                }
            }
            b'r' if rust && !last.is_ascii_alphanumeric() && last != b'_' && raw(&src[i..]).is_some() => i += raw(&src[i..]).unwrap_or(0),
            b'\'' if rust => if src.get(i + 1) == Some(&b'\\') { i += 3; while i < src.len() && src[i] != b'\'' { i += 1; } } else if let Some(n) = src[i + 1..].iter().take(5).position(|b| *b == b'\'') { if n > 0 && std::str::from_utf8(&src[i + 1..i + 1 + n]).is_ok_and(|t| t.chars().count() == 1) { i += n + 1; } },
            b'"' | b'\'' => {
                i += 1;
                while i < src.len() && src[i] != c && (rust || src[i] != b'\n') { if src[i] == b'\\' { i += 1; } i += 1; }
            }
            b'`' if !rust => {
                let (j, inside) = template(i + 1);
                i = j;
                if inside { open.push((out.len(), true)); out.push(Pair { open: i, close: usize::MAX, brace: false }); }
            }
            b'(' | b'[' | b'{' => { open.push((out.len(), false)); out.push(Pair { open: i, close: usize::MAX, brace: c == b'{' }); }
            b')' | b']' | b'}' => {
                let Some((p, back)) = open.pop() else { return out };
                out[p].close = i;
                if back {
                    let (j, inside) = template(i + 1);
                    i = j;
                    if inside { open.push((out.len(), true)); out.push(Pair { open: i, close: usize::MAX, brace: false }); }
                }
            }
            b',' if open.len() == 1 => commas.push(i),
            _ => {}
        }
        if let Some(c) = src.get(i).filter(|c| !c.is_ascii_whitespace()) { last = *c; }
        i += 1;
    }
    out
}

/// The last byte of the raw string `r"..."`, `r#"..."#` that `s` opens with.
fn raw(s: &[u8]) -> Option<usize> {
    let n = s[1..].iter().take_while(|b| **b == b'#').count();
    if s.get(n + 1) != Some(&b'"') { return None; }
    let end = [&b"\""[..], &b"#".repeat(n)].concat();
    s[n + 2..].windows(end.len()).position(|w| w == end).map(|p| n + 1 + p + end.len())
}

/// The line and the text of argument `n` (from 0) of the call of `name` that starts on line `line`; None where two calls
/// of the name could be meant.
pub fn handed(text: &str, line: usize, name: &str, n: usize) -> Option<(usize, String)> {
    let from = if line < 2 { 0 } else { text.match_indices('\n').nth(line - 2)?.0 + 1 };
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$');
    let calls = |t: &str| t.match_indices(name).filter(|(i, _)| !part(t[..*i].chars().next_back()) && t[i + name.len()..].starts_with(['(', '<'])).map(|x| x.0).collect::<Vec<_>>();
    let at = from + *calls(&text[from..]).first()?;
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    if calls(text[start..].lines().next()?).len() > 1 { return None; }
    let after = at + name.len();
    // (the types a generic call names stand before its brackets)
    let open = if text.as_bytes()[after] == b'(' { after } else { after + text[after..].find(">(")? + 1 };
    let mut commas = Vec::new();
    let close = parted(text.as_bytes(), open, false, &mut commas).first()?.close;
    let ends: Vec<usize> = std::iter::once(open).chain(commas.into_iter().filter(|c| *c < close)).chain([close]).collect();
    let (a, b) = (ends.get(n)? + 1, *ends.get(n + 1)?);
    let part = text.get(a..b)?;
    let first = a + part.len() - part.trim_start().len();
    Some((text[..first].matches('\n').count() + 1, flat(part, LONG))).filter(|p| !p.1.is_empty())
}

/// On one line, its spaces single, cut past `most` letters.
fn flat(s: &str, most: usize) -> String {
    let t = s.lines().map(str::trim).filter(|l| !l.starts_with("//")).flat_map(str::split_whitespace).collect::<Vec<_>>().join(" ");
    if t.chars().count() > most { format!("{}…", t.chars().take(most).collect::<String>()) } else { t }
}

const CONTROL: [&str; 13] = ["if", "else", "for", "while", "loop", "match", "switch", "try", "catch", "finally", "do", "unsafe", "case"];

fn first_word(l: &str) -> &str {
    let l = l.trim_start().trim_start_matches('}').trim_start();
    &l[..l.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(l.len())]
}

/// What a block stands under, by the text before its brace: the last line of it that opens a statement of control, to the
/// brace; the last line of a callback; None for an object, a struct or a type.
fn header(before: &str) -> Option<(usize, String)> {
    let t = before.trim_end();
    if t.is_empty() || t.ends_with(['(', ',', ':', '=', '[', '?', '&']) || t.ends_with("return") { return None; }
    let starts: Vec<usize> = std::iter::once(0).chain(t.match_indices('\n').map(|(i, _)| i + 1)).collect();
    let line = *starts.last()?;
    let own = &t[line..];
    let words = |l: &str| l.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| CONTROL.contains(&w));
    let callback = own.ends_with("=>") || own.ends_with('|') || own.contains("function");
    if callback || words(own) { return Some((line, flat(own.trim_start().trim_start_matches('}'), HEAD))); }
    // (a condition over several lines: back to the word that opens it)
    if !own.trim_start().starts_with(')') && !own.starts_with(char::is_whitespace) { return None; }
    let from = starts.iter().rev().skip(1).take(12).copied().find(|s| words(t[*s..].lines().next().unwrap_or("")))?;
    let whole = &t[from..];
    (!whole.contains([';', '{'])).then(|| (from, flat(whole.trim_start().trim_start_matches('}'), HEAD)))
}

/// The lines around line `site` of `text`, inside the function that opens at line `of`.
fn around(text: &str, of: usize, site: usize, rust: bool) -> Vec<String> {
    let starts: Vec<usize> = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
    let (Some(&from), Some(&at)) = (starts.get(of.wrapping_sub(1)), starts.get(site.wrapping_sub(1))) else { return Vec::new() };
    if from > at { return Vec::new(); }
    let line_of = |p: usize| starts.partition_point(|s| *s <= p);
    let end_of = |l: usize| starts.get(l).map_or(text.len(), |s| s - 1);
    let ps = pairs(text.as_bytes(), from, rust);
    let mut out = Vec::new();
    // the statement, to the line where the last round bracket it opens closes, and the `.then(..)` that go on from it
    let mut last = site;
    loop {
        let (a, b) = (at, end_of(last));
        // (a block opened outside of them is the body of an `if`, and no part of it)
        let body = ps.iter().filter(|p| p.brace && p.open >= a && p.open <= b && p.close > b && !ps.iter().any(|q| !q.brace && q.open >= a && q.open < p.open && q.close > p.open)).map(|p| p.open).min().unwrap_or(usize::MAX);
        let next = ps.iter().filter(|p| !p.brace && p.open >= a && p.open <= b && p.open < body && p.close > b && p.close < text.len()).map(|p| line_of(p.close)).max();
        if let Some(n) = next.filter(|n| *n > last) { last = n; continue; }
        if body == usize::MAX && text[starts.get(last).copied().unwrap_or(text.len())..].lines().next().is_some_and(|l| l.trim_start().starts_with(['.', '?'])) && last < starts.len() { last += 1; continue; }
        break;
    }
    if last > site { out.push(format!("whole, to line {last}: {}", flat(&text[at..end_of(last)], LONG))); }
    // what it stands under, the outermost first; the function's own body is none of them
    let (mut under, mut inner) = (Vec::new(), from);
    let own = ps.iter().find(|p| p.brace && !ps.iter().any(|q| !q.brace && q.open < p.open && q.close > p.open) && !text[from..p.open].trim_end().ends_with([':', '=', '<', '&', '|'])).map(|p| p.open);
    for p in ps.iter().filter(|p| p.brace && p.open < at && p.close > at && Some(p.open) != own) {
        let Some((h, said)) = header(&text[from..p.open]) else { continue };
        let line = line_of(from + h);
        // (a callback that is itself the function around the site, said in the row)
        if line == of { continue; }
        inner = p.open;
        if first_word(&said) == "try" {
            under.push(format!("{line} try, {}", caught(text, &ps, p.close, &line_of)));
        } else {
            under.push(format!("{line} {said}{}", which(text, &ps, p, first_word(&said), at, &line_of)));
        }
    }
    // (the condition or the arguments it is written in, opened on a line above)
    if let Some(p) = ps.iter().rfind(|p| !p.brace && p.open > inner && p.open < at && p.close > at) {
        let l = line_of(p.open);
        if l > of { under.push(format!("{l} in {}", flat(&text[starts[l - 1]..=p.open], HEAD))); }
    }
    // (an `if` without braces on the line above)
    if site > of + 1 {
        let above = text[starts[site - 2]..end_of(site - 1)].trim();
        if ["if", "else", "for", "while"].contains(&first_word(above)) && !above.ends_with(['{', ';', '}', ',']) { under.push(format!("{} {}", site - 1, flat(above.trim_start_matches('}'), HEAD))); }
    }
    if !under.is_empty() { out.push(format!("under: {}", under.join("\n         "))); }
    out
}

/// What the word alone does not say: the `if` an `else` is of, the `case` of a `switch` the site stands in.
fn which(text: &str, ps: &[Pair], p: &Pair, word: &str, at: usize, line_of: &impl Fn(usize) -> usize) -> String {
    let said = match word {
        "else" => ps.iter().rfind(|q| q.brace && q.close < p.open && text[q.close + 1..p.open].trim() == "else")
            .and_then(|q| Some((q, header(&text[ps.first()?.open..q.open])?.1))).map(|(q, h)| format!(" of {} {h}", line_of(q.open))),
        "switch" => {
            let mut from = p.open + 1;
            let mut last = None;
            for l in text[from..at].split_inclusive('\n') {
                let of = from + l.len() - l.trim_start().len();
                if matches!(first_word(l), "case" | "default") && !ps.iter().any(|q| q.open > p.open && q.open < of && q.close > of) { last = Some(l); }
                from += l.len();
            }
            last.map(|l| format!(", {}", flat(l.trim_end().trim_end_matches('{'), HEAD)))
        }
        _ => None,
    };
    said.unwrap_or_default()
}

/// The function line `site` stands in, where the model has no row to say it, and what is around the site there: the
/// innermost block whose brace follows the brackets of parameters or an arrow, and is none of control.
pub fn held(text: &str, site: usize, rust: bool) -> Vec<String> {
    let starts: Vec<usize> = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
    let Some(&at) = starts.get(site.wrapping_sub(1)) else { return Vec::new() };
    let line_of = |p: usize| starts.partition_point(|s| *s <= p);
    let line = |l: usize| &text[starts[l - 1]..starts.get(l).map_or(text.len(), |s| s - 1)];
    let ps = pairs(text.as_bytes(), 0, rust);
    let of = ps.iter().filter(|p| p.brace && p.open < at && p.close > at).filter_map(|p| {
        // (the parameters: the last round pair before the brace that a type, an arrow or nothing stands between; a round
        // pair of the type itself is followed by the rest of the type)
        let args = ps.iter().filter(|q| !q.brace && text.as_bytes()[q.open] == b'(' && q.close < p.open && {
            let between = text[q.close + 1..p.open].trim();
            (!between.contains(';') || between.starts_with(':') && between.ends_with("> =>")) && if rust { between.is_empty() || between.starts_with("->") || between.starts_with("where") } else { matches!(between, "" | "=>") || between.starts_with(':') }
        }).max_by_key(|q| q.close)?;
        let l = line_of(args.open);
        (if rust { line(l).contains("fn ") } else { !CONTROL.contains(&first_word(line(l))) }).then_some(l)
    }).next_back();
    let Some(of) = of else { return Vec::new() };
    std::iter::once(format!("in {of} {}", flat(line(of), HEAD))).chain(around(text, of, site, rust)).collect()
}

/// What follows the block of a `try` that closes at `close`.
fn caught(text: &str, ps: &[Pair], close: usize, line_of: &impl Fn(usize) -> usize) -> String {
    if close >= text.len() { return "whose end is not found".into(); }
    let rest = &text[close + 1..];
    let word = close + 1 + rest.len() - rest.trim_start().len();
    if first_word(&text[word..]) != "catch" { return "with no catch".into(); }
    let body = ps.iter().filter(|p| p.brace && p.open > word).find(|p| !text[word..p.open].ends_with('(')).filter(|p| p.close < text.len());
    let Some(body) = body else { return format!("caught at {}", line_of(word)) };
    let said = flat(&text[body.open + 1..body.close], LONG);
    format!("caught at {}: {} {{ {} }}", line_of(word), flat(&text[word..body.open], HEAD), if said.is_empty() { "nothing" } else { &said })
}

/// What the `catch` of the `try` that opens on line `site` does.
fn try_at(text: &str, site: usize) -> Option<String> {
    let at = text.match_indices('\n').map(|(i, _)| i + 1).nth(site.checked_sub(2)?)?;
    let open = at + text[at..].lines().next()?.find("try {")?;
    let ps = pairs(text.as_bytes(), open, false);
    let line_of = |p: usize| text[..p].matches('\n').count() + 1;
    Some(caught(text, &ps, ps.first().filter(|p| p.brace)?.close, &line_of))
}

/// What stands around the sites of an answer by a name (`callers`, `uses`, `callers_unsure`), by the value of each: its first
/// column that has a place is the site, its second the function around it. Of `throw_caught`, what each `try` does with it.
pub fn of(q: &str, a: &Answer, places: &HashMap<String, Place>, sources: &mut Sources) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let rel = q.trim().split('[').next().unwrap_or("");
    let mut texts: HashMap<String, Option<String>> = HashMap::new();
    if rel == "throw_caught" {
        for r in &a.rows {
            let Some((v, p)) = r.iter().filter_map(|v| places.get(v).map(|p| (v, p))).next_back() else { continue };
            let ([f, l], false) = (&p.at[..], out.len() >= ROWS || out.contains_key(v)) else { continue };
            let text = texts.entry(f.clone()).or_insert_with(|| sources.path(f).and_then(|p| std::fs::read_to_string(p).ok()));
            if let Some(t) = text.as_deref().zip(l.parse().ok()).and_then(|(t, l)| try_at(t, l)) { out.insert(v.clone(), t); }
        }
        return out;
    }
    if !["callers", "uses", "callers_unsure"].contains(&rel) || a.rows.len() > ROWS { return out; }
    for r in &a.rows {
        let mut placed = r.iter().filter_map(|v| places.get(v).map(|p| (v, p)));
        let (Some((v, site)), Some((_, of))) = (placed.next(), placed.next()) else { continue };
        let ([f, l], [g, o]) = (&site.at[..], &of.at[..]) else { continue };
        let ext = f.rsplit('.').next().unwrap_or("");
        let (Ok(l), Ok(o)) = (l.parse(), o.parse()) else { continue };
        if f != g || !["rs", "js", "ts", "tsx", "jsx", "mjs", "cjs", "mts", "cts"].contains(&ext) { continue; }
        let text = texts.entry(f.clone()).or_insert_with(|| sources.path(f).and_then(|p| std::fs::read_to_string(p).ok()));
        let said = text.as_deref().map(|t| around(t, o, l, ext == "rs")).unwrap_or_default();
        if !said.is_empty() { out.insert(v.clone(), said.join("\n  ")); }
    }
    out
}

/// Rows of two places each, every throw with every `try` it comes to: the firsts that have the same seconds stand one
/// under another, and those seconds once under them.
pub fn stack(rows: Vec<String>) -> Vec<String> {
    let mut of: Vec<(String, Vec<String>)> = Vec::new();
    for r in rows {
        let (first, rest) = r.split_once('\n').map_or((r.clone(), String::new()), |(f, r)| (f.to_string(), r.to_string()));
        match of.last_mut() {
            Some((f, rs)) if *f == first => rs.push(rest),
            _ => of.push((first, vec![rest])),
        }
    }
    let mut out: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    for (f, rs) in of {
        match out.iter_mut().find(|(_, s)| *s == rs) {
            Some((fs, _)) => fs.push(f),
            None => out.push((vec![f], rs)),
        }
    }
    out.into_iter().map(|(fs, rs)| fs.into_iter().chain(rs).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::{around, handed, stack};

    #[test]
    fn an_argument_is_said_by_its_own_text() {
        let t = "const r = await utils.get(url, { headers, f: (a, b) => [a, b] })\nget<T>(\n  \"a,b\",\n  x\n)\nget(get(1))\n";
        assert_eq!(handed(t, 1, "get", 1), Some((1, "{ headers, f: (a, b) => [a, b] }".into())));
        assert_eq!(handed(t, 2, "get", 1), Some((4, "x".into())));
        assert_eq!(handed(t, 2, "get", 0), Some((3, "\"a,b\"".into())));
        assert_eq!(handed(t, 7, "get", 0), None);
    }

    #[test]
    fn throws_that_come_to_the_same_places_stand_one_under_another() {
        let rows = ["T: 1\n  Try: a", "T: 1\n  Try: b", "T: 2\n  Try: a", "T: 2\n  Try: b", "T: 3\n  Try: b"].map(String::from).to_vec();
        assert_eq!(stack(rows), ["T: 1\nT: 2\n  Try: a\n  Try: b", "T: 3\n  Try: b"]);
    }

    #[test]
    fn a_statement_is_said_whole_with_what_it_stands_under() {
        let t = "function f({ a }, b = {}) {\n  try {\n    if (\n      a && '}'\n    ) {\n      for (const x of a) {\n        g(`${x}}`, /[)}]/,\n          { b },\n        ).then((r) => r);\n      }\n    }\n  } catch (e) {\n    report(e); // and on\n    return null;\n  }\n}\n";
        assert_eq!(around(t, 1, 7, false), ["whole, to line 9: g(`${x}}`, /[)}]/, { b }, ).then((r) => r);", "under: 2 try, caught at 12: catch (e) { report(e); // and on return null; }\n         3 if ( a && '}' )\n         6 for (const x of a)"]);
    }

    #[test]
    fn the_body_of_an_if_is_no_part_of_its_call() {
        assert_eq!(around("function f() {\n  if (g(1)) {\n    h();\n  }\n}\n", 1, 2, false), Vec::<String>::new());
        assert_eq!(around("const f = () => {\n  if (a)\n    g(1);\n}\n", 1, 3, false), ["under: 2 if (a)"]);
    }

    #[test]
    fn a_condition_over_lines_is_named_and_a_callback_said_in_the_row_is_not() {
        assert_eq!(around("xs.map((x) => {\n  if (\n    x &&\n    g(x)\n  ) {}\n});\n", 1, 4, false), ["under: 2 in if ("]);
    }

    #[test]
    fn an_else_says_its_if_and_a_switch_its_case() {
        let t = "function f(x) {\n  switch (x.op) {\n    case 'is':\n      return 1;\n    case 'gt': {\n      if (x.a) {\n        h();\n      } else {\n        g(x);\n      }\n    }\n  }\n}\n";
        assert_eq!(around(t, 1, 9, false), ["under: 2 switch (x.op), case 'gt':\n         8 else of 6 if (x.a)"]);
    }

    #[test]
    fn a_line_with_no_row_says_the_function_it_is_in() {
        let t = "import x from 'x';\nexport const f = (\n  a: A,\n): B => {\n  if (a) {\n    g(a);\n  }\n};\nclass C {\n  m(b) {\n    g(b);\n  }\n}\ng(1);\n";
        assert_eq!(super::held(t, 6, false), ["in 2 export const f = (", "under: 5 if (a)"]);
        assert_eq!(super::held(t, 11, false), ["in 10 m(b) {"]);
        let typed = "const init = async (\n  o: O,\n): Promise<{ s: S | null } & ({ a: 1 } | { b: 2 })> => {\n  g(1);\n};\n";
        assert_eq!(super::held(typed, 4, false), ["in 1 const init = async ("]);
        assert_eq!(super::held(t, 14, false), Vec::<String>::new());
        assert_eq!(super::held("impl A {\n    fn m(&self) -> Option<B> {\n        g(1)\n    }\n}\n", 3, true), ["in 2 fn m(&self) -> Option<B> {"]);
    }

    #[test]
    fn rust_has_lifetimes_letters_and_raw_strings() {
        let t = "fn f<'a>(x: &'a str) {\n    match x.chars().next() {\n        Some('{') => {\n            let y = r#\"}\"}\"#;\n            g(\n                Held { y },\n            )?;\n        }\n        _ => {}\n    }\n}\n";
        assert_eq!(around(t, 1, 5, true), ["whole, to line 7: g( Held { y }, )?;", "under: 2 match x.chars().next()\n         3 Some('{') =>"]);
    }
}
