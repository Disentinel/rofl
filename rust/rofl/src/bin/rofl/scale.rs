// `rofl explain --scale[=N,N,...,all] [--budget 2m] [--ask L] ... world.rofl`: how the world's cost grows with its
// code. The files the scanner of each `scan_root` reads are taken in path order, the first N of each point (the
// configuration it reads, package.json, tsconfig, Cargo.toml and the like, in every point), and the world is explained
// over them afresh, each point under the clock of `--budget` (2 minutes when none is given). Each point says its
// files, facts, seconds, the most it was resident, the exponent k of its seconds against the point before (seconds ~
// files^k), what came in since the point before (its tests and its directories) and the layer that took longest with
// the relations that led it. A point stopped at the clock ends the curve.
//
// The points after the first are taken by delta in one world kept live (`rofl mesh --live`): each file scanned
// alone, with the configuration beside it, and the world moved from point to point by the files that come and go,
// its steps those the files added cost. Where the live world cannot take a change, each point is explained afresh.
//
// Then the rule that makes the curve bend: the steepest step of the curve is halved down to its steepest file, the
// half whose steps rise more a file kept, every file before it in the world, since a rule explodes on what files
// meet, not on one file alone; the world without that file and with it are explained,
// and the rules whose steps it raised most are said, each with its steps for a new fact. The file is only the way to
// set the rule off: the answer is the rule.

use crate::load;
use std::path::{Path, PathBuf};

const CONFIG: &[&str] = &["json", "toml", "yaml", "yml", "lock", "mod", "sum"];

fn is_test(rel: &str) -> bool {
    let p = rel.replace('\\', "/");
    p.split('/').any(|d| matches!(d, "test" | "tests" | "__tests__")) || p.contains(".test.") || p.contains(".spec.") || p.ends_with("_test.go") || p.rsplit('/').next().is_some_and(|n| n.starts_with("test_"))
}

/// The child explain over a slice: its exit, stdout and the most it was resident in MB.
fn run(args: &[String]) -> (i32, String, u64) {
    let mut child = match rofl::md::this_command().and_then(|mut c| c.args(args).env("ROFL_CACHE_GB", "0").stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("rofl explain --scale: {e}");
            std::process::exit(load::USAGE);
        }
    };
    let out = std::thread::spawn({
        let mut so = child.stdout.take().expect("piped");
        move || {
            let mut s = String::new();
            let _ = std::io::Read::read_to_string(&mut so, &mut s);
            s
        }
    });
    let (code, peak) = wait(&mut child);
    (code, out.join().unwrap_or_default(), peak)
}

#[cfg(unix)]
fn wait(child: &mut std::process::Child) -> (i32, u64) {
    let mut status = 0;
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    let pid = child.id() as libc::pid_t;
    unsafe { libc::wait4(pid, &mut status, 0, &mut ru) };
    let code = if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else { 70 };
    // (Linux says the most resident in KB, macOS in bytes)
    let mb = if cfg!(target_os = "macos") { ru.ru_maxrss as u64 >> 20 } else { ru.ru_maxrss as u64 >> 10 };
    (code, mb)
}

#[cfg(not(unix))]
fn wait(child: &mut std::process::Child) -> (i32, u64) {
    (child.wait().ok().and_then(|s| s.code()).unwrap_or(70), 0)
}

/// The world file's text with each `scan_root(NAME, DIR)` scanning `to[NAME]` instead.
fn rooted(text: &str, to: &[(String, PathBuf)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("scan_root(") {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let Some(j) = tail.find(')') else { break };
        let name = tail["scan_root(".len()..j].split(',').next().unwrap_or("").trim().to_string();
        match to.iter().find(|(n, _)| *n == name) {
            Some((_, d)) => out.push_str(&format!("scan_root({name}, {:?})", d.display().to_string())),
            None => out.push_str(&tail[..=j]),
        }
        rest = &tail[j + 1..];
    }
    out.push_str(rest);
    out
}


/// The world file's text with no `scan_root` and no `skip`: the rest of the world, which the files scanned alone join.
fn unrooted(text: &str) -> String {
    text.lines().filter(|l| !l.trim_start().starts_with("scan_root(") && !l.trim_start().starts_with("skip(")).map(|l| format!("{l}\n")).collect()
}

/// A world kept live (`rofl mesh --live`) over the rest of the world and one file of facts for each source file.
struct Live {
    child: std::process::Child,
    input: std::process::ChildStdin,
    output: std::io::BufReader<std::process::ChildStdout>,
    base: Vec<String>,
    /// the source files in the world now, as the first so many of the scale's
    at: usize,
    /// the rows its joins read while it moved
    reads: u64,
}

impl Live {
    fn ask(&mut self, r: serde_json::Value) -> Option<serde_json::Value> {
        use std::io::{BufRead, Write};
        writeln!(self.input, "{r}").ok()?;
        self.input.flush().ok()?;
        let mut line = String::new();
        self.output.read_line(&mut line).ok()?;
        let a = serde_json::from_str(&line).ok();
        if a.is_none() {
            eprintln!("rofl explain --scale: the live world answered no request ({:?}): each point is explained afresh", line.chars().take(200).collect::<String>());
        }
        a
    }

    fn start(base: Vec<String>, facts: &[PathBuf], n: usize) -> Option<(Live, u64)> {
        let workers = rofl::engine::cores().to_string();
        let mut args: Vec<String> = vec!["mesh".into(), "--live".into(), "-w".into(), workers, "--world".into()];
        args.extend(base.iter().cloned());
        args.extend(facts[..n].iter().map(|f| f.display().to_string()));
        let mut child = rofl::md::this_command().ok()?.args(&args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().ok()?;
        let (input, output) = (child.stdin.take()?, std::io::BufReader::new(child.stdout.take()?));
        let mut l = Live { child, input, output, base, at: n, reads: 0 };
        let a = l.ask(serde_json::json!({ "op": "steps" }))?;
        match a["steps"].as_u64() {
            Some(steps) => Some((l, steps)),
            None => {
                eprintln!("rofl explain --scale: the live world over {n} files did not start ({a}): each point is explained afresh");
                None
            }
        }
    }

    /// The world moved to the first `n` files, a few at a time as a live world takes them: the steps it took.
    fn to(&mut self, facts: &[PathBuf], n: usize) -> Option<u64> {
        let mut steps = 0;
        while self.at != n {
            let by = 8.max(self.at.min(n) / 8);
            let next = if n > self.at { (self.at + by).min(n) } else { self.at.saturating_sub(by).max(n) };
            let mut files = self.base.clone();
            files.extend(facts[..next].iter().map(|f| f.display().to_string()));
            let mut a = self.ask(serde_json::json!({ "op": "files", "files": files.clone() }))?;
            if a["ok"] != true {
                // (a live world counts its changes on a clock of its own: one that refuses is started again where it
                // stands, and asked once more)
                let reads = self.reads;
                *self = Live::start(self.base.clone(), facts, self.at)?.0;
                self.reads = reads;
                self.ask(serde_json::json!({ "op": "rules", "top": 0 }))?;
                a = self.ask(serde_json::json!({ "op": "files", "files": files }))?;
            }
            if a["ok"] != true {
                eprintln!("rofl explain --scale: the live world refused a change ({}): each point is explained afresh", a["error"].as_str().unwrap_or(""));
                return None;
            }
            steps += a["steps"].as_u64().unwrap_or(0);
            self.reads += a["reads"].as_u64().unwrap_or(0);
            self.at = next;
        }
        Some(steps)
    }

    /// The most the live world was resident, in MB (Linux; 0 elsewhere).
    fn peak(&self) -> u64 {
        std::fs::read_to_string(format!("/proc/{}/status", self.child.id())).ok().and_then(|s| s.lines().find_map(|l| l.strip_prefix("VmHWM:").and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().ok()))).map_or(0, |kb| kb >> 10)
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `f` copied to `to`, its folder made.
fn copy(f: &Path, to: &Path) -> std::io::Result<()> {
    to.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    std::fs::copy(f, to).map(|_| ())
}

/// Each source file scanned alone, the configuration beside it, into a file of facts of its own: in a folder kept
/// by the scanned folder's path, so that the scanner's storeroom answers a file not changed since.
fn scan_alone(scans: &[(String, String, PathBuf)], config: &[(usize, PathBuf)], code: &[(usize, PathBuf)]) -> Option<Vec<PathBuf>> {
    let dir = std::env::temp_dir().join("rofl-scale");
    let jobs = rofl::engine::cores();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<PathBuf>>> = code.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..jobs {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((k, f)) = code.get(i) else { break };
                let (_, cmd, root) = &scans[*k];
                let rel = f.strip_prefix(root).unwrap_or(f);
                let mut h = std::collections::hash_map::DefaultHasher::new();
                std::hash::Hash::hash(&(root, rel), &mut h);
                let at = dir.join(format!("{:016x}", std::hash::Hasher::finish(&h)));
                // (a file not copied is no scan of it: the point is then explained afresh, which says why)
                let copied = config.iter().filter(|c| c.0 == *k).map(|c| &c.1).chain([f]).all(|c| {
                    let to = at.join(c.strip_prefix(root).unwrap_or(c));
                    // (a copy the same as the file keeps its time, and the storeroom's stamp holds)
                    std::fs::read(c).is_ok_and(|t| std::fs::read(&to).is_ok_and(|was| was == t)) || copy(c, &to).is_ok()
                });
                if !copied {
                    continue;
                }
                let facts = at.with_extension("rofl");
                if let Ok(text) = rofl::session::scan_text(cmd, &at) {
                    if std::fs::read_to_string(&facts).ok().as_deref() != Some(text.as_str()) && std::fs::write(&facts, &text).is_err() {
                        continue;
                    }
                    *out[i].lock().unwrap() = Some(facts);
                }
            });
        }
    });
    out.into_iter().map(|m| m.into_inner().ok().flatten()).collect()
}

struct Point {
    n: usize,
    secs: f64,
    peak: u64,
    stopped: bool,
    v: serde_json::Value,
}

/// The world explained over `files` (and every configuration file) afresh.
struct Slicer<'a> {
    rest: &'a [String],
    wi: usize,
    world: &'a Path,
    text: &'a str,
    scans: &'a [(String, String, PathBuf)],
    config: &'a [(usize, PathBuf)],
    tmp: PathBuf,
    runs: usize,
}

impl Slicer<'_> {
    fn point(&mut self, files: &[(usize, PathBuf)]) -> Point {
        self.runs += 1;
        let dir = self.tmp.join(self.runs.to_string());
        let roots: Vec<(String, PathBuf)> = self.scans.iter().enumerate().map(|(k, s)| (s.0.clone(), dir.join(k.to_string()))).collect();
        for (k, f) in files.iter().chain(self.config) {
            let to = roots[*k].1.join(f.strip_prefix(&self.scans[*k].2).unwrap_or(f));
            if let Err(e) = copy(f, &to) {
                let _ = std::fs::remove_dir_all(&self.tmp);
                eprintln!("rofl explain --scale: {} is not copied, and a point without it would measure fewer files than it says: {e}", f.display());
                std::process::exit(load::FILE_REFUSED);
            }
        }
        for (_, r) in &roots {
            let _ = std::fs::create_dir_all(r);
        }
        let sw = self.world.with_file_name(format!(".scale-{}-{}.world.rofl", std::process::id(), self.runs));
        if std::fs::write(&sw, rooted(self.text, &roots)).is_err() {
            eprintln!("rofl explain --scale: {}: cannot write", sw.display());
            std::process::exit(load::FILE_REFUSED);
        }
        let mut a: Vec<String> = vec!["explain".into(), "--json".into()];
        a.extend(self.rest.iter().enumerate().map(|(i, x)| if i == self.wi { sw.display().to_string() } else { x.clone() }));
        let t0 = std::time::Instant::now();
        let (code, out, peak) = run(&a);
        let secs = t0.elapsed().as_secs_f64();
        let _ = std::fs::remove_file(&sw);
        let _ = std::fs::remove_dir_all(&dir);
        let v: serde_json::Value = serde_json::from_str(out.lines().last().unwrap_or("")).unwrap_or(serde_json::Value::Null);
        if code == load::FILE_REFUSED {
            eprintln!("rofl explain --scale: {}", v["error"].as_str().unwrap_or("a file of the world was refused"));
            std::process::exit(code);
        }
        Point { n: files.len(), secs, peak, stopped: code != 0 || !v["stopped"].is_null(), v }
    }
}

/// A point measured: by delta in the live world where it holds one, from the nearest point below already measured;
/// afresh otherwise.
struct Meter<'a> {
    sl: Slicer<'a>,
    live: Option<Live>,
    /// the files the live world would start with, and each source file's facts; none where it is not to be tried
    base: Option<(Vec<String>, Vec<PathBuf>)>,
    memo: std::collections::BTreeMap<usize, u64>,
    /// what the n-th file cost added to the first n - 1, where the live world took the files one at a time
    each: std::collections::BTreeMap<usize, u64>,
    took: std::collections::BTreeMap<usize, (f64, u64)>,
    /// the rules whose joins read most while the n-th file came in, as the live world says them
    rules: std::collections::BTreeMap<usize, Vec<(String, u64)>>,
    /// the relations that gained most facts while the n-th file came in
    grew: std::collections::BTreeMap<usize, Vec<(String, u64, u64)>>,
    /// the relations whose rows the joins read most while the n-th file came in
    read: std::collections::BTreeMap<usize, Vec<(String, u64)>>,
}

/// A step of the curve of no more files than this is walked one file at a time in the live world.
const WALK: usize = 128;

impl Meter<'_> {
    fn point(&mut self, code: &[(usize, PathBuf)], n: usize, one: bool) -> Point {
        if let Some((base, facts)) = &self.base {
            let t0 = std::time::Instant::now();
            let live = match self.live.take() {
                Some(l) => Some(l),
                None => match Live::start(base.clone(), facts, n) {
                    Some((l, steps)) => {
                        self.memo.insert(n, steps);
                        let p = Point { n, secs: t0.elapsed().as_secs_f64(), peak: l.peak(), stopped: false, v: serde_json::json!({ "steps": steps, "unit": "firings" }) };
                        self.live = Some(l);
                        return p;
                    }
                    None => None,
                },
            };
            if let (Some(mut l), Some((&m, &sm))) = (live, if one { self.memo.range(..n) } else { self.memo.range(..=n) }.next_back()) {
                let (each, took, rules, grew, read) = (&mut self.each, &mut self.took, &mut self.rules, &mut self.grew, &mut self.read);
                let moved = l.to(facts, m).and_then(|_| {
                    let t0 = std::time::Instant::now();
                    if !one || n <= m {
                        return l.to(facts, n).map(|d| (d, t0.elapsed().as_secs_f64()));
                    }
                    let mut sum = 0;
                    l.ask(serde_json::json!({ "op": "rules", "top": 0 }));
                    for i in m + 1..=n {
                        let (t1, r1) = (std::time::Instant::now(), l.reads);
                        let d = l.to(facts, i)?;
                        took.insert(i, (t1.elapsed().as_secs_f64(), l.reads - r1));
                        each.insert(i, d);
                        if let Some(a) = l.ask(serde_json::json!({ "op": "rules", "top": 5, "relations": 1000 })) {
                            let pairs = |k: &str| a[k].as_array().into_iter().flatten().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_u64()?, r[2].as_u64().unwrap_or(0)))).collect::<Vec<_>>();
                            rules.insert(i, pairs("rules").into_iter().map(|r| (r.0, r.1)).collect());
                            grew.insert(i, pairs("relations"));
                            read.insert(i, pairs("read").into_iter().map(|r| (r.0, r.1)).collect());
                        }
                        sum += d;
                    }
                    Some((sum, t0.elapsed().as_secs_f64()))
                });
                if let Some((d, secs)) = moved {
                    self.memo.insert(n, sm + d);
                    let p = Point { n, secs, peak: l.peak(), stopped: false, v: serde_json::json!({ "steps": sm + d, "unit": "firings" }) };
                    self.live = Some(l);
                    return p;
                }
            }
            self.base = None;
        }
        let p = self.sl.point(&code[..n]);
        self.memo.insert(n, steps(&p));
        p
    }
}

fn steps(p: &Point) -> u64 {
    p.v["steps"].as_u64().unwrap_or(0).max(p.v["budget"].as_u64().unwrap_or(0))
}

/// What a point's steps count: an explanation's steps, or the firings of the live world.
fn unit(p: &Point) -> &str {
    p.v["unit"].as_str().unwrap_or("steps")
}

fn by_rule(p: &Point) -> std::collections::HashMap<String, (u64, u64)> {
    p.v["by_rule"].as_array().into_iter().flatten().filter_map(|r| Some((r[0].as_str()?.to_string(), (r[1].as_u64()?, r[2].as_u64()?)))).collect()
}

pub fn main(args: Vec<String>) {
    let json = args.iter().any(|a| a == "--json");
    let mut points: Vec<String> = vec!["100".into(), "200".into(), "400".into(), "all".into()];
    let mut rest: Vec<String> = Vec::new();
    let mut clock = false;
    for a in args {
        match a.strip_prefix("--scale") {
            Some("") => {}
            Some(p) if p.starts_with('=') => points = p[1..].split(',').map(str::to_string).collect(),
            _ if a == "--json" => {}
            _ => {
                clock |= a == "--budget";
                rest.push(a);
            }
        }
    }
    if !clock {
        rest.extend(["--budget".into(), "2m".into()]);
    }
    let Some((wi, scans)) = rest.iter().enumerate().find_map(|(i, a)| a.ends_with("world.rofl").then(|| rofl::md::world_scans(Path::new(a)).ok().filter(|s| !s.is_empty()).map(|s| (i, s))).flatten()) else {
        eprintln!("rofl explain --scale needs a world file that scans a folder: scan_root(NAME, DIR) (docs/cli.md, *A world file*)");
        std::process::exit(load::USAGE);
    };
    let world = PathBuf::from(&rest[wi]);
    let text = std::fs::read_to_string(&world).unwrap_or_else(|e| {
        eprintln!("{}: {e}", world.display());
        std::process::exit(load::USAGE);
    });
    let mut code: Vec<(usize, PathBuf)> = Vec::new();
    let mut config: Vec<(usize, PathBuf)> = Vec::new();
    for (k, (_, cmd, root)) in scans.iter().enumerate() {
        let files = rofl::session::scanned_files(cmd, root).unwrap_or_else(|e| {
            eprintln!("rofl explain --scale: {e}");
            std::process::exit(load::FILE_REFUSED);
        });
        for f in files {
            let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
            if CONFIG.contains(&ext) { config.push((k, f)) } else { code.push((k, f)) }
        }
    }
    code.sort_by(|a, b| a.1.cmp(&b.1));
    let rel = |(k, f): &(usize, PathBuf)| f.strip_prefix(&scans[*k].2).unwrap_or(f).display().to_string();
    let sl = Slicer { rest: &rest, wi, world: &world, text: &text, scans: &scans, config: &config, tmp: std::env::temp_dir().join(format!("rofl-scale-{}", std::process::id())), runs: 0 };
    // the rest of the world, which the files scanned alone join in the live world
    let lw = world.with_file_name(format!(".scale-{}-live.world.rofl", std::process::id()));
    let base = std::fs::write(&lw, unrooted(&text)).ok().and_then(|_| rofl::md::world_file(&lw).ok().flatten()).map(|fs| {
        let mut b: Vec<String> = fs.iter().map(|f| f.display().to_string()).collect();
        b.extend(rest.iter().enumerate().filter(|(i, a)| *i != wi && !a.starts_with('-') && Path::new(a.as_str()).is_file()).map(|(_, a)| a.clone()));
        b
    });
    let facts = base.as_ref().and_then(|_| scan_alone(&scans, &config, &code));
    let mut sl = Meter { sl, live: None, base: base.zip(facts), memo: Default::default(), each: Default::default(), took: Default::default(), rules: Default::default(), grew: Default::default(), read: Default::default() };
    if !json {
        println!("{} files the scans of {} read; {}", code.len(), world.display(), if sl.base.is_some() { "the first point evaluated, the rest taken by delta in it kept live" } else { "each point explained afresh under the clock" });
    }
    // the curve
    let mut curve: Vec<Point> = Vec::new();
    let mut said: Vec<serde_json::Value> = Vec::new();
    for p in &points {
        let n = if p == "all" { code.len() } else { p.parse::<usize>().unwrap_or(0).min(code.len()) };
        if n == 0 || curve.last().is_some_and(|b| b.n >= n) {
            continue;
        }
        let one = curve.last().is_some_and(|b| n - b.n <= WALK);
        let pt = sl.point(&code, n, one);
        // (a curve is said in one unit: where the live world gave out, the points before are explained afresh too)
        if curve.last().is_some_and(|b| unit(b) != unit(&pt)) {
            for b in curve.iter_mut() {
                *b = sl.sl.point(&code[..b.n]);
            }
        }
        let from = curve.last().map_or(0, |b| b.n);
        let k = curve.last().map(|b| (steps(&pt) as f64 / steps(b) as f64).ln() / (n as f64 / b.n as f64).ln());
        let came: Vec<String> = code[from..n].iter().map(rel).collect();
        let tests = came.iter().filter(|f| is_test(f)).count();
        let mut by: std::collections::BTreeMap<String, usize> = Default::default();
        for f in &came {
            let d: Vec<&str> = f.split('/').collect();
            *by.entry(d[..d.len().saturating_sub(1).min(3)].join("/")).or_default() += 1;
        }
        let mut dirs: Vec<(String, usize)> = by.into_iter().collect();
        dirs.sort_by_key(|x| std::cmp::Reverse(x.1));
        dirs.truncate(5);
        let layer = pt.v["layers"].as_array().and_then(|ls| ls.iter().max_by(|a, b| a["seconds"].as_f64().unwrap_or(0.0).total_cmp(&b["seconds"].as_f64().unwrap_or(0.0)))).cloned().unwrap_or(serde_json::Value::Null);
        if json {
            said.push(serde_json::json!({ "files": n, "steps": steps(&pt), "unit": unit(&pt), "seconds": pt.secs, "peak_mb": pt.peak, "k": k, "stopped": pt.stopped, "came_in": { "files": came.len(), "tests": tests, "dirs": dirs }, "longest_layer": layer }));
        } else {
            let k = k.map_or(String::new(), |k| format!(", k {k:.2}"));
            println!("\n{n} files: {} {}, {:.1} s, {} MB at most{k}{}", steps(&pt), unit(&pt), pt.secs, pt.peak, if pt.stopped { ", stopped at the clock" } else { "" });
            println!("  came in: {} files, {tests} of them tests; {}", came.len(), dirs.iter().map(|(d, c)| format!("{d} {c}")).collect::<Vec<_>>().join(", "));
            if !layer.is_null() {
                let most: Vec<String> = layer["most"].as_array().into_iter().flatten().take(4).map(|m| format!("{} {}", m[0].as_str().unwrap_or(""), m[1])).collect();
                println!("  longest layer {}: {:.1} s, {} rounds{}; most: {}", layer["layer"], layer["seconds"].as_f64().unwrap_or(0.0), layer["rounds"], if layer["growing"] == true { ", its news still not falling" } else { "" }, most.join(", "));
            }
        }
        let stop = pt.stopped;
        curve.push(pt);
        if stop {
            break;
        }
    }
    // the steepest step: the most steps a file that came in brought, the clock's stop the steepest of all
    let step = (1..curve.len()).max_by(|&a, &b| {
        let per = |i: usize| if curve[i].stopped { f64::INFINITY } else { (steps(&curve[i]) as f64 - steps(&curve[i - 1]) as f64) / (curve[i].n - curve[i - 1].n) as f64 };
        per(a).total_cmp(&per(b))
    });
    let mut culprit = serde_json::Value::Null;
    if let Some(i) = step {
        let base_n = curve[i - 1].n;
        let base_steps = steps(&curve[i - 1]);
        if !json {
            println!("\nthe steepest step is {base_n} -> {} files; its steepest part:", curve[i].n);
        }
        // in the live world each file of the step is taken alone, every file before it in the world: the dearest is it
        let (a, b) = (base_n, curve[i].n);
        if sl.base.is_some() && !(a + 1..=b).all(|j| sl.each.contains_key(&j)) {
            sl.live = None;
            sl.point(&code, a, false);
            sl.point(&code, b, true);
        }
        let walked = sl.base.is_some() && (a + 1..=b).all(|j| sl.each.contains_key(&j));
        // (a file's cost is the rows its rules read where the live world counted them, its firings else)
        let read = |j: usize| sl.took.get(&j).map(|t| t.1).filter(|&r| r > 0);
        let mut dear: Vec<(usize, u64)> = (a + 1..=b).filter_map(|j| sl.each.get(&j).map(|&d| (j, read(j).unwrap_or(d)))).collect();
        dear.sort_by_key(|x| std::cmp::Reverse(x.1));
        let cost = if dear.first().is_some_and(|x| read(x.0).is_some()) { "rows read" } else { "firings" };
        if walked && !json {
            println!("  each file taken alone into the live world, every file before it there; the dearest:");
            for (j, d) in dear.iter().take(5) {
                println!("    {d} {cost}: {}", rel(&code[j - 1]));
            }
        }
        // where the live world said which rules each file cost, the dearest file's are the answer: no world explained
        // afresh, whose clock an exploding world stops before it says anything
        if let Some((j, rs)) = dear.first().filter(|_| walked).and_then(|&(j, _)| Some((j, sl.rules.get(&j)?.clone()))) {
            let f = rel(&code[j - 1]);
            let all = sl.grew.get(&j).cloned().unwrap_or_default();
            // the relation that swelled: of what the dearest rule reads (not under `not`), the one that gained most
            let swollen = rs.first().and_then(|r| {
                let reads = premises(&r.0);
                all.iter().find(|g| reads.contains(&g.0)).cloned()
            });
            let gs: Vec<_> = all.into_iter().take(5).collect();
            let rd = sl.read.get(&j).cloned().unwrap_or_default();
            let pct = |g: &(String, u64, u64)| 100.0 * g.1 as f64 / g.2.saturating_sub(g.1).max(1) as f64;
            culprit = serde_json::json!({ "swollen": swollen.as_ref().map(|g| serde_json::json!({ "relation": g.0, "new_facts": g.1, "held": g.2 })), "file": f, "base_files": j - 1, "cost": cost, "dearest": dear.iter().take(5).map(|(j, d)| serde_json::json!({ "file": rel(&code[j - 1]), cost: d })).collect::<Vec<_>>(), "rules": rs.iter().map(|r| serde_json::json!({ "rule": r.0, "rows_read": r.1 })).collect::<Vec<_>>(), "relations": gs.iter().map(|g| serde_json::json!({ "relation": g.0, "new_facts": g.1, "held": g.2 })).collect::<Vec<_>>(), "read": rd.iter().map(|g| serde_json::json!({ "relation": g.0, "rows_read": g.1 })).collect::<Vec<_>>() });
            if !json {
                println!("\nthe file that sets it off: {f}, with the {} files before it in the live world", j - 1);
                println!("the rules whose joins it made read most:");
                for r in &rs {
                    println!("  {} rows: {}", r.1, r.0);
                }
                println!("the relations whose rows its rules read most:");
                for g in &rd {
                    println!("  {} rows: {}", g.1, g.0);
                }
                println!("the relations it made gain most facts, and by how much of what each held before:");
                for g in &gs {
                    println!("  {} facts, +{:.0} %: {}", g.1, pct(g), g.0);
                }
                if let Some(g) = &swollen {
                    println!("the relation that swelled under the dearest rule: {}, {} facts more, +{:.0} % of what it held", g.0, g.1, pct(g));
                }
            }
        } else {
            // the files in path order from `lo` to `hi` are the steepest part found so far: halved, the half whose steps
            // rise more a file is kept (a half that stopped at the clock rose at least to where it stopped), down to one
            let (mut lo, mut hi) = match dear.first() {
                Some(&(j, _)) if walked => (j - 1, j),
                _ => (base_n, curve[i].n),
            };
            let (mut s_lo, mut s_hi, mut stop_hi) = (base_steps, steps(&curve[i]), curve[i].stopped);
            let mut held: Option<Point> = None;
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                let p = sl.point(&code, mid, false);
                let s_mid = steps(&p);
                let left = (s_mid.saturating_sub(s_lo)) as f64 / (mid - lo) as f64;
                let right = (s_hi.saturating_sub(s_mid)) as f64 / (hi - mid) as f64;
                let go_left = p.stopped || left >= right;
                let u = unit(&p).to_string();
                if !json {
                    println!("  the first {mid} files: {s_mid} {u}, {:.1} s{}; a file {:.0} {u} before, {:.0}{} after -> the {} part", p.secs, if p.stopped { ", stopped" } else { "" }, left, right, if stop_hi { " at least" } else { "" }, if go_left { "first" } else { "second" });
                }
                if go_left {
                    hi = mid;
                    s_hi = s_mid;
                    stop_hi = p.stopped;
                } else {
                    lo = mid;
                    s_lo = s_mid;
                    held = Some(p);
                }
            }
            let base_n = lo;
            // (the rules' steps are an explanation's: the two worlds explained afresh)
            let delta = sl.each.get(&hi).copied().or_else(|| sl.memo.get(&hi).zip(sl.memo.get(&lo)).map(|(h, l)| h.saturating_sub(*l)));
            sl.live = None;
            let without = match held {
                Some(p) if p.n == lo && !p.v["by_rule"].is_null() => p,
                _ => sl.sl.point(&code[..lo]),
            };
            let base_steps = steps(&without);
            let f = code[hi - 1].clone();
            let with = sl.sl.point(&code[..hi]);
            let (b, w) = (by_rule(&without), by_rule(&with));
            let mut grew: Vec<(String, u64, u64, u64)> = w.iter().map(|(r, &(s, n))| {
                let (s0, n0) = b.get(r).copied().unwrap_or((0, 0));
                (r.clone(), s.saturating_sub(s0), n.saturating_sub(n0), s)
            }).filter(|x| x.1 > 0).collect();
            grew.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            grew.truncate(5);
            culprit = serde_json::json!({ "file": rel(&f), "base_files": base_n, "firings_by_delta": delta, "dearest": dear.iter().take(5).map(|(j, d)| serde_json::json!({ "file": rel(&code[j - 1]), "firings": d })).collect::<Vec<_>>(), "steps_without": base_steps, "steps_with": steps(&with), "stopped": with.stopped, "rules": grew.iter().map(|g| serde_json::json!({ "rule": g.0, "more_steps": g.1, "more_new": g.2 })).collect::<Vec<_>>() });
            if !json {
                println!("\nthe file that sets it off: {} ({} -> {} steps over the first {base_n} files{})", rel(&f), base_steps, steps(&with), if with.stopped { ", stopped at the clock" } else { "" });
                println!("the rules it made dearest:");
                for g in &grew {
                    println!("  +{} steps for +{} new facts{}: {}", g.1, g.2, g.1.checked_div(g.2).map_or(String::new(), |k| format!(", {k} a fact")), g.0);
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&sl.sl.tmp);
    let _ = std::fs::remove_file(&lw);
    if json {
        let each: Vec<_> = sl.each.iter().map(|(&j, &d)| serde_json::json!([rel(&code[j - 1]), d, sl.took.get(&j).map(|t| t.0), sl.took.get(&j).map(|t| t.1), sl.rules.get(&j).and_then(|r| r.first()).map(|r| &r.0), sl.grew.get(&j).and_then(|r| r.first()).map(|r| &r.0)])).collect();
        println!("{}", serde_json::json!({ "files": code.len(), "points": said, "culprit": culprit, "each": each }));
    }
}

/// The relations a rule's text reads, `name[book]` before each `(` of its body, those under `not` left out.
fn premises(rule: &str) -> Vec<String> {
    let body = rule.split_once(":-").map_or("", |b| b.1);
    let mut out = Vec::new();
    for (k, _) in body.match_indices("](") {
        let Some(open) = body[..k].rfind('[') else { continue };
        let name = body[..open].rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or("");
        let before = body[..open - name.len()].trim_end();
        if !name.is_empty() && !before.ends_with("not") {
            out.push(format!("{name}{}", &body[open..=k]));
        }
    }
    out
}
