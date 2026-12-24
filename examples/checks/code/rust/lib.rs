//! What domains/cs/software/code/rust/checks says and what it keeps silent about; `// !NAME` marks a line it must name.
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

pub fn journal(p: &Path, line: &str) -> io::Result<()> {
    let mut all = fs::read_to_string(p).unwrap_or_default(); // !read_as_empty
    all.push_str(line);
    fs::write(p, all)
}

pub fn key(p: &Path) -> io::Result<Vec<u8>> {
    if let Ok(k) = fs::read(p) { // !read_as_empty
        return Ok(k);
    }
    let k = vec![7; 32];
    save(p, &k)?;
    Ok(k)
}

fn save(p: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::write(p, bytes)
}

// told apart: only a file that is not there is empty
pub fn journal_told(p: &Path, line: &str) -> io::Result<()> {
    let mut all = match fs::read_to_string(p) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    all.push_str(line);
    fs::write(p, all)
}

// read as empty and never written: a default
pub fn theme(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

// asked whether it changed, and written if so
pub fn refresh(p: &Path, text: &str) -> io::Result<()> {
    if fs::read_to_string(p).unwrap_or_default() != text {
        fs::write(p, text)?;
    }
    Ok(())
}

#[cfg(unix)]
pub fn token(p: &Path, t: &str) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::write(p, t)?;
    let _ = fs::set_permissions(p, fs::Permissions::from_mode(0o600)); // !rights_not_set
    Ok(())
}

fn pause() {
    std::thread::sleep(Duration::from_millis(50)); // !waits_in_async
}

pub async fn serve() {
    pause();
}

pub async fn serve_well() {
    tokio::time::sleep(Duration::from_millis(50)).await;
    tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(50))).await.ok();
}

fn find(id: u32) -> Result<u32, String> {
    if id == 0 { Err(format!("no job {id} here")) } else { Ok(id) }
}

pub fn ask(id: u32) -> Option<u32> {
    match find(id) {
        Ok(n) => Some(n),
        Err(e) if e.contains("no job") => None, // !told_by_text
        Err(e) => panic!("{e}"),
    }
}

// the text of another program, which this one cannot type
pub fn locked(out: Result<u32, String>) -> bool {
    matches!(out, Err(e) if e.contains("database is locked"))
}

// whichever the hash gives first
pub fn answers_in(rels: &HashSet<String>) -> Option<&String> {
    rels.iter().find(|r| *r != "text") // !one_by_hash
}

// the busiest, of two as busy whichever the hash gives first
pub fn busiest(steps: &HashMap<String, u64>) -> Vec<(&String, &u64)> {
    let mut by: Vec<_> = steps.iter().collect();
    by.sort_by_key(|x| std::cmp::Reverse(x.1)); // !one_by_hash
    by
}

// of two as busy the first by name
pub fn busiest_well(steps: &HashMap<String, u64>) -> Vec<(&String, &u64)> {
    let mut by: Vec<_> = steps.iter().collect();
    by.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
    by
}

// the only one, one looked for by what it equals, and whether there is one
pub fn sole(rels: &HashSet<String>) -> Option<&String> {
    if rels.len() == 1 { rels.iter().next() } else { None }
}

pub fn numbered(ids: &HashMap<String, u32>, n: u32) -> Option<&String> {
    ids.iter().find(|(_, i)| **i == n).map(|(k, _)| k)
}

pub fn any_long(rels: &HashSet<String>) -> bool {
    rels.iter().find(|r| r.len() > 9).is_some()
}
