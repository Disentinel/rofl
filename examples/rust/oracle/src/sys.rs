use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::thread;
use std::time::{Duration, Instant};

pub fn read_config(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn write_report(path: &Path, body: &str) -> io::Result<()> {
    let mut f = File::create(path)?;
    f.write_all(body.as_bytes())
}

pub fn home_dir() -> Option<String> {
    env::var("HOME").ok()
}

pub fn remove_stale(path: &Path) -> io::Result<()> {
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn git_head() -> io::Result<String> {
    let out = Command::new("git").args(["rev-parse", "HEAD"]).output()?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn elapsed_ms<F: FnOnce()>(f: F) -> u128 {
    let t = Instant::now();
    f();
    t.elapsed().as_millis()
}

pub fn warn(msg: &str) {
    eprintln!("{msg}");
}

pub fn banner(title: &str) {
    println!("== {title} ==");
}

pub fn connect(addr: &str) -> io::Result<TcpStream> {
    TcpStream::connect(addr)
}

pub fn spawn_worker() -> thread::JoinHandle<()> {
    thread::spawn(|| {})
}

pub fn quit(code: i32) -> ! {
    process::exit(code)
}

pub fn load_all(paths: &[PathBuf]) -> Vec<String> {
    paths.iter().filter_map(|p| read_config(p).ok()).collect()
}

pub fn read_line() -> String {
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s
}

pub fn sleep_a_bit() {
    thread::sleep(Duration::from_millis(10))
}

pub fn append_log(path: &Path, line: &str) -> io::Result<()> {
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    f.write_all(line.as_bytes())
}

pub fn touch(path: &Path) -> bool {
    let mut how = std::fs::OpenOptions::new();
    how.write(true).create(true);
    how.open(path).is_ok()
}

pub fn readable(path: &Path) -> bool {
    fs::File::options().read(true).write(false).open(path).is_ok()
}

pub fn is_there(path: &PathBuf) -> bool {
    path.is_file()
}

pub fn ask_local(at: &Path) -> io::Result<()> {
    let mut c = std::os::unix::net::UnixStream::connect(at)?;
    c.write_all(b"down")
}

pub fn save_lines(path: &Path, lines: &[&str]) -> io::Result<()> {
    let mut w = io::BufWriter::new(fs::File::create(path)?);
    for l in lines {
        writeln!(w, "{l}")?;
    }
    Ok(())
}

pub fn in_scope(xs: &[u64]) -> u64 {
    thread::scope(|s| s.spawn(|| xs.iter().sum()).join().unwrap())
}

pub fn cores() -> usize {
    thread::available_parallelism().map_or(1, |n| n.get())
}
