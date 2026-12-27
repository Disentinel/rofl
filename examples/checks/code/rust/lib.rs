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
    std::thread::sleep(Duration::from_millis(50)); // !aside(waits_in_async, a_pause)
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
        Err(e) if e.contains("no job") => None, // !aside(told_by_text, tidying)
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

// a list made whole from elsewhere: what the old one held is not in it, and nothing is lost
pub fn index(p: &Path, names: &[String]) -> io::Result<()> {
    let old = fs::read_to_string(p).unwrap_or_default();
    let new = names.join("\n");
    if old.len() != new.len() {
        fs::write(p, new)?;
    }
    Ok(())
}

pub struct Queue {
    order: std::sync::RwLock<Vec<usize>>,
    words: std::cell::RefCell<String>,
}

impl Queue {
    fn play(&self, _at: usize, shuffle: bool) {
        if shuffle {
            self.order.write().unwrap().reverse();
        }
    }

    pub fn next(&self) {
        let order = self.order.read().unwrap();
        self.play(order[0], true); // !locked_twice
    }

    // the lock is taken only where the caller says so
    pub fn again(&self) {
        let order = self.order.read().unwrap();
        self.play(order[0], false);
    }

    pub fn end_of_words(&self) -> usize {
        let words = self.words.borrow();
        let n = words.len();
        self.words.borrow_mut().clear(); // !locked_twice
        n
    }

    pub fn end_of_words_well(&self) -> usize {
        let words = self.words.borrow();
        let n = words.len();
        drop(words);
        self.words.borrow_mut().clear();
        n
    }
}

pub struct Ledger {
    rows: std::sync::Mutex<Vec<i64>>,
    sum: std::sync::Mutex<i64>,
    max: std::sync::Mutex<i64>,
}

impl Ledger {
    fn recount(&self, rows: &[i64]) {
        *self.sum.lock().unwrap() = rows.iter().sum();
    }

    pub fn add(&self, x: i64) {
        let mut rows = self.rows.lock().unwrap();
        rows.push(x);
        self.recount(&rows); // !two_orders
        *self.max.lock().unwrap() = x;
    }

    pub fn check(&self) -> bool {
        let sum = self.sum.lock().unwrap();
        self.rows.lock().unwrap().iter().sum::<i64>() == *sum // !two_orders
    }

    // in the order `add` has
    pub fn check_well(&self) -> bool {
        let rows = self.rows.lock().unwrap();
        rows.iter().max() == Some(&*self.max.lock().unwrap())
    }
}

static TURN: std::sync::Mutex<usize> = std::sync::Mutex::new(0);

// a function that comes back to itself: `seen` of the inner run is not the outer's, so `TURN` under the one and the other under
// `TURN` are no two orders of two locks
pub fn walk(names: &[String], again: bool) -> usize {
    let seen = std::sync::Mutex::new(names.len());
    let all = seen.lock().unwrap();
    if again {
        let turn = TURN.lock().unwrap();
        return walk(&names[*turn..], false) + *all;
    }
    *all
}

pub mod kept {
    pub static NOTES: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

    pub fn note(n: usize) {
        let mut notes = NOTES.lock().unwrap();
        notes.push(n + *super::TURN.lock().unwrap()); // !two_orders
    }
}

pub fn next_turn() {
    let mut turn = TURN.lock().unwrap();
    *turn += kept::NOTES.lock().unwrap().len(); // !two_orders
}

// two locks made here, taken both ways by one run alone; and by two threads
pub fn halves(xs: &[i64]) -> i64 {
    let left = std::sync::Mutex::new(xs.len());
    let right = std::sync::Mutex::new(xs.len());
    {
        let a = left.lock().unwrap();
        *right.lock().unwrap() -= *a / 2;
    }
    {
        let b = right.lock().unwrap();
        *left.lock().unwrap() -= *b;
    }
    let done = std::sync::Mutex::new(0);
    let todo = std::sync::Mutex::new(xs.to_vec());
    std::thread::scope(|s| {
        s.spawn(|| {
            let mut t = todo.lock().unwrap();
            *done.lock().unwrap() += t.pop().unwrap_or(0); // !two_orders
        });
        s.spawn(|| {
            let d = done.lock().unwrap();
            todo.lock().unwrap().push(*d); // !two_orders
        });
    });
    done.into_inner().unwrap()
}

pub async fn download(p: &Path, parts: Vec<Vec<u8>>) -> io::Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::File::create(p).await?;
    for part in &parts {
        file.write_all(part).await?; // !not_flushed
    }
    Ok(())
}

pub async fn download_well(p: &Path, part: &[u8]) -> io::Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true).create(true);
    let mut file = options.open(p).await?;
    file.write_all(part).await?;
    file.flush().await
}

fn settle() {
    std::thread::sleep(Duration::from_millis(50)); // !aside(waits_in_async, a_pause)
}

// what a branch of `select!` waits for is code of the function
pub async fn first_of() {
    tokio::select! {
        _ = async { settle() } => {}
        _ = tokio::time::sleep(Duration::from_millis(50)) => {}
    }
}

// nothing goes on where it does not read
pub fn rewrite(p: &Path, line: &str) -> io::Result<()> {
    let mut all = fs::read_to_string(p).unwrap_or_else(|_| panic!("cannot read {}", p.display()));
    all.push_str(line);
    fs::write(p, all)
}

// one opening for both: nothing was read before it
pub fn both(p: &Path) -> Option<fs::File> {
    fs::OpenOptions::new().read(true).write(true).open(p).ok()
}

fn fetched() -> bool {
    std::process::Command::new("git").arg("fetch").output().is_ok() // !waits_in_async
}

fn version() -> bool {
    std::process::Command::new("/usr/bin/uname").arg("-r").output().is_ok() // !aside(waits_in_async, answers_at_once)
}

pub async fn brought() -> bool {
    fetched() && version()
}

pub async fn heard(socket: hbb_common::tokio::net::UdpSocket, buf: &mut [u8]) -> usize {
    tokio::select! {
        n = socket.recv(buf) => n.unwrap_or(0),
        _ = tokio::time::sleep(Duration::from_millis(50)) => 0,
    }
}

pub struct Slot {
    held: std::sync::Mutex<bool>,
}

impl Slot {
    // `try_take` says it will not wait, and what it calls leaves before the pause
    fn take_inner(&self, blocking: bool) -> bool {
        loop {
            match fs::create_dir("slot") {
                Ok(()) => return true,
                Err(_) => {
                    if !blocking {
                        return false;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
    }

    pub async fn try_take(&self) -> bool {
        self.take_inner(false)
    }

    fn take_or_leave(&self, wait: bool, quiet: bool) -> bool {
        if wait && !quiet {
            std::thread::sleep(Duration::from_millis(6)); // !aside(waits_in_async, a_pause)
        } else {
            std::thread::sleep(Duration::from_millis(7));
        }
        wait
    }

    pub async fn take_loud(&self) -> bool {
        self.take_or_leave(true, false)
    }

    fn pause_unless(&self, now: bool) {
        if now || self.take_inner(false) {
            return;
        }
        std::thread::sleep(Duration::from_millis(8));
    }

    pub async fn at_once(&self) {
        self.pause_unless(true)
    }

    // the flag is not the caller's any more
    fn pause_anyway(&self, mut wait: bool) {
        wait = wait || fs::exists("slot").unwrap_or(false);
        if wait {
            std::thread::sleep(Duration::from_millis(9)); // !aside(waits_in_async, a_pause)
        }
    }

    pub async fn anyway(&self) {
        self.pause_anyway(false)
    }

    fn mark(&self, own: bool) {
        if own {
            return;
        }
        *self.held.lock().unwrap() = true;
    }

    pub fn marked(&self) -> bool {
        let held = self.held.lock().unwrap();
        self.mark(true);
        *held
    }

    pub fn marked_twice(&self) -> bool {
        let held = self.held.lock().unwrap();
        self.mark(false); // !locked_twice
        *held
    }
}
