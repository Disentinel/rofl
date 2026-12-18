// `rofl explain --scale[=N,N,...,all] [--budget 2m] [--ask L] ... world.rofl`: how the world's cost grows with its
// code. The files the scanner of each `scan_root` reads are taken in path order, the first N of each point (the
// configuration it reads, package.json, tsconfig, Cargo.toml and the like, in every point), and the world is explained
// over them afresh, each point under the clock of `--budget` (2 minutes when none is given). Each point says its
// files, facts, seconds, the most it was resident, the exponent k of its seconds against the point before (seconds ~
// files^k), what came in since the point before (its tests and its directories) and the layer that took longest with
// the relations that led it. A point stopped at the clock ends the curve.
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
    let exe = std::env::current_exe().unwrap_or_else(|_| "rofl".into());
    let mut child = match std::process::Command::new(exe).args(args).env("ROFL_CACHE_GB", "0").stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn() {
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
            let _ = std::fs::create_dir_all(to.parent().unwrap_or(&dir));
            let _ = std::fs::copy(f, &to);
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
        Point { n: files.len(), secs, peak, stopped: code != 0 || !v["stopped"].is_null(), v }
    }
}

fn steps(p: &Point) -> u64 {
    p.v["steps"].as_u64().unwrap_or(0).max(p.v["budget"].as_u64().unwrap_or(0))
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
    let text = std::fs::read_to_string(&world).unwrap_or_default();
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
    let mut sl = Slicer { rest: &rest, wi, world: &world, text: &text, scans: &scans, config: &config, tmp: std::env::temp_dir().join(format!("rofl-scale-{}", std::process::id())), runs: 0 };
    if !json {
        println!("{} files the scans of {} read; each point explained afresh under the clock", code.len(), world.display());
    }
    // the curve
    let mut curve: Vec<Point> = Vec::new();
    let mut said: Vec<serde_json::Value> = Vec::new();
    for p in &points {
        let n = if p == "all" { code.len() } else { p.parse::<usize>().unwrap_or(0).min(code.len()) };
        if n == 0 || curve.last().is_some_and(|b| b.n >= n) {
            continue;
        }
        let pt = sl.point(&code[..n]);
        let from = curve.last().map_or(0, |b| b.n);
        let k = curve.last().map(|b| (pt.secs / b.secs).ln() / (n as f64 / b.n as f64).ln());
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
            said.push(serde_json::json!({ "files": n, "steps": steps(&pt), "seconds": pt.secs, "peak_mb": pt.peak, "k": k, "stopped": pt.stopped, "came_in": { "files": came.len(), "tests": tests, "dirs": dirs }, "longest_layer": layer }));
        } else {
            let k = k.map_or(String::new(), |k| format!(", k {k:.2}"));
            println!("\n{n} files: {} steps, {:.1} s, {} MB at most{k}{}", steps(&pt), pt.secs, pt.peak, if pt.stopped { ", stopped at the clock" } else { "" });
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
            println!("\nthe steepest step is {base_n} -> {} files; its steepest part, by halving:", curve[i].n);
        }
        // the files in path order from `lo` to `hi` are the steepest part found so far: halved, the half whose steps
        // rise more a file is kept (a half that stopped at the clock rose at least to where it stopped), down to one
        let (mut lo, mut hi) = (base_n, curve[i].n);
        let (mut s_lo, mut s_hi, mut stop_hi) = (base_steps, steps(&curve[i]), curve[i].stopped);
        let mut held: Option<Point> = None;
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            let p = sl.point(&code[..mid]);
            let s_mid = steps(&p);
            let left = (s_mid.saturating_sub(s_lo)) as f64 / (mid - lo) as f64;
            let right = (s_hi.saturating_sub(s_mid)) as f64 / (hi - mid) as f64;
            let go_left = p.stopped || left >= right;
            if !json {
                println!("  the first {mid} files: {s_mid} steps, {:.1} s{}; a file {:.0} steps before, {:.0}{} after -> the {} part", p.secs, if p.stopped { ", stopped" } else { "" }, left, right, if stop_hi { " at least" } else { "" }, if go_left { "first" } else { "second" });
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
        let without = match held {
            Some(p) if p.n == lo => p,
            _ => sl.point(&code[..lo]),
        };
        let base_steps = steps(&without);
        let f = code[hi - 1].clone();
        let with = sl.point(&code[..hi]);
        let (b, w) = (by_rule(&without), by_rule(&with));
        let mut grew: Vec<(String, u64, u64, u64)> = w.iter().map(|(r, &(s, n))| {
            let (s0, n0) = b.get(r).copied().unwrap_or((0, 0));
            (r.clone(), s.saturating_sub(s0), n.saturating_sub(n0), s)
        }).filter(|x| x.1 > 0).collect();
        grew.sort_by_key(|x| std::cmp::Reverse(x.1));
        grew.truncate(5);
        culprit = serde_json::json!({ "file": rel(&f), "base_files": base_n, "steps_without": base_steps, "steps_with": steps(&with), "stopped": with.stopped, "rules": grew.iter().map(|g| serde_json::json!({ "rule": g.0, "more_steps": g.1, "more_new": g.2 })).collect::<Vec<_>>() });
        if !json {
            println!("\nthe file that sets it off: {} ({} -> {} steps over the first {base_n} files{})", rel(&f), base_steps, steps(&with), if with.stopped { ", stopped at the clock" } else { "" });
            println!("the rules it made dearest:");
            for g in &grew {
                println!("  +{} steps for +{} new facts{}: {}", g.1, g.2, g.1.checked_div(g.2).map_or(String::new(), |k| format!(", {k} a fact")), g.0);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&sl.tmp);
    if json {
        println!("{}", serde_json::json!({ "files": code.len(), "points": said, "culprit": culprit }));
    }
}
