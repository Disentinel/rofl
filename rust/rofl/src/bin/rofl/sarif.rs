//! An ask's rows as a SARIF 2.1.0 log (`rofl ask L ... --sarif`): each row a result, its rule the relation asked,
//! its message the row's bindings, its location the first value the world places at a file and a line and the other
//! placed values its related locations. What reads SARIF (GitHub code scanning, an editor, Archify's Code Analysis)
//! then shows the answer on the code.

use serde_json::{json, Value};

/// The relation a question asks: its text up to the first `(`.
fn rule(query: &str) -> String {
    query.split('(').next().unwrap_or(query).trim().to_string()
}

/// A value as a person reads it: the text of its line where the world places it, else the value itself.
fn shown(v: &str, places: &Value) -> String {
    match places.get(v) {
        Some(p) => {
            let at = match (p.get("file").and_then(Value::as_str), p.get("line")) {
                (Some(f), Some(l)) => format!("{f}:{l}"),
                _ => p.get("at").and_then(Value::as_str).unwrap_or(v).to_string(),
            };
            match p.get("text").and_then(Value::as_str) {
                Some(t) if !t.is_empty() => format!("`{t}` ({at})"),
                _ => at,
            }
        }
        None => v.trim_matches('"').to_string(),
    }
}

/// A placed value as a SARIF location, when the world places it at a file and a line.
fn location(v: &str, places: &Value) -> Option<Value> {
    let p = places.get(v)?;
    let file = p.get("file")?.as_str()?;
    let line = p.get("line")?.as_i64()?;
    Some(json!({ "physicalLocation": { "artifactLocation": { "uri": file }, "region": { "startLine": line } } }))
}

/// The results of one answered ask (`js` as `--json` writes it).
pub fn results(query: &str, js: &Value) -> Vec<Value> {
    let (vars, rows, places) = (&js["vars"], &js["rows"], &js["places"]);
    let vars: Vec<&str> = vars.as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let rule = rule(query);
    rows.as_array().into_iter().flatten().filter_map(Value::as_array).map(|row| {
        let vals: Vec<&str> = row.iter().filter_map(Value::as_str).collect();
        let text = vars.iter().zip(&vals).map(|(n, v)| format!("{n} = {}", shown(v, places))).collect::<Vec<_>>().join(", ");
        let mut at = vars.iter().zip(&vals).filter_map(|(n, v)| location(v, places).map(|l| (n, l)));
        let mut r = json!({ "ruleId": rule, "level": "note", "message": { "text": format!("{rule}: {text}") } });
        if let Some((_, first)) = at.next() {
            r["locations"] = json!([first]);
            let related: Vec<Value> = at.enumerate().map(|(i, (n, mut l))| { l["id"] = json!(i + 1); l["message"] = json!({ "text": n }); l }).collect();
            if !related.is_empty() { r["relatedLocations"] = json!(related); }
        }
        r
    }).collect()
}

/// The log of a run: one run of the tool ROFL, a rule for each relation asked, and whether the answers are partial.
pub fn log(queries: &[String], results: Vec<Value>, partial: bool) -> Value {
    let mut rules: Vec<(String, &String)> = queries.iter().map(|q| (rule(q), q)).collect();
    rules.dedup_by(|a, b| a.0 == b.0);
    json!({
        "version": "2.1.0",
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "runs": [{
            "tool": { "driver": {
                "name": "ROFL",
                "version": rofl::md::engine_version(),
                "informationUri": "https://disentinel.github.io/rofl",
                "rules": rules.iter().map(|(r, q)| json!({ "id": r, "shortDescription": { "text": q } })).collect::<Vec<_>>(),
            } },
            "invocations": [{ "executionSuccessful": true, "properties": { "partial": partial } }],
            "results": results,
        }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_a_result_at_its_first_place() {
        let js = json!({
            "vars": ["F", "A"],
            "rows": [["n1_a", "\"net\""], ["unplaced", "\"disk\""]],
            "places": { "n1_a": { "file": "adapters/http.js", "line": 727, "text": "request(options, cb) {" } },
        });
        let r = results("reach(F, A)", &js);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0]["ruleId"], "reach");
        assert_eq!(r[0]["locations"][0]["physicalLocation"]["region"]["startLine"], 727);
        assert_eq!(r[0]["message"]["text"], "reach: F = `request(options, cb) {` (adapters/http.js:727), A = net");
        assert!(r[1].get("locations").is_none());
        let l = log(&["reach(F, A)".into()], r, false);
        assert_eq!(l["runs"][0]["tool"]["driver"]["rules"][0]["id"], "reach");
    }
}
