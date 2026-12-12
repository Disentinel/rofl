use std::collections::HashMap;

pub fn slugify(s: &str) -> String {
    s.to_lowercase().split_whitespace().collect::<Vec<_>>().join("-")
}

pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut m = HashMap::new();
    for w in text.split_whitespace() {
        *m.entry(w.to_string()).or_insert(0) += 1;
    }
    m
}

pub fn checksum(data: &[u8]) -> u32 {
    data.iter().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(*b as u32))
}

pub fn parse_kv(line: &str) -> Option<(String, String)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim().to_string(), v.trim().to_string()))
}

pub fn sorted_unique(mut v: Vec<i64>) -> Vec<i64> {
    v.sort();
    v.dedup();
    v
}

pub fn format_size(n: u64) -> String {
    format!("{:.1} KiB", n as f64 / 1024.0)
}

pub fn max_len(xs: &[String]) -> usize {
    xs.iter().map(|s| s.len()).max().unwrap_or(0)
}
