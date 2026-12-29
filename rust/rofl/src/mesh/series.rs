//! What a run did over time, kept without a flag: each round of a run that lasts past `SHORT` is a line of
//! `runs/<start>-<pid>.jsonl` in the cache (its layer, round, seconds, resident MB, news and the relations that made
//! most of them, worker 0's share), and the run's end is a line of `runs/runs.jsonl` (its arguments, the engine, the
//! seconds, steps, rows and the most it was resident): one series per run to see where a long run went, one line per
//! run to set runs of several sizes or commits side by side. A layer whose news stop falling while it runs on is said
//! on stderr as it happens (`growing:`), with the relations that grow, so a run that will not end is seen early.

use std::io::Write;
use std::sync::Mutex;

use super::eval::trace_start;

/// A run shorter than this leaves nothing: `npm test` evaluates some 1 500 worlds of a second or less.
const SHORT: f64 = 5.0;
/// A layer is said growing once it has run this long, and again each time its time doubles.
const LAYER_SAID: f64 = 30.0;
/// The rounds whose news are set against the as many before them.
const WINDOW: usize = 4;

struct Run {
    t0: f64,
    lines: Vec<String>,
    file: Option<std::io::BufWriter<std::fs::File>>,
    path: Option<std::path::PathBuf>,
    flushed: f64,
    held_at: f64,
    rss_at: f64,
    rss: u64,
    layer: u64,
    layer_t0: f64,
    news: Vec<usize>,
    said_at: f64,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);

/// A layer of the run, as its rounds went: when it began and ended, its rounds and news, the news by relation (worker
/// 0's share), and whether its news were still not falling as it ended.
#[derive(Clone, Default)]
pub struct Layer {
    pub layer: u64,
    pub from: f64,
    pub to: f64,
    pub rounds: usize,
    pub news: usize,
    pub by: std::collections::HashMap<String, usize>,
    pub growing: bool,
}

/// The layers of the run under way, or of the last one ended in this process (what `rofl explain` says).
static LAYERS: Mutex<Vec<Layer>> = Mutex::new(Vec::new());

pub fn layers() -> Vec<Layer> {
    LAYERS.lock().unwrap().clone()
}

/// The run is this process's own world, not one evaluated inside another (`scoped`).
fn own() -> bool {
    super::INNER.load(std::sync::atomic::Ordering::Relaxed) == 0
}

fn dir() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("XDG_CACHE_HOME").map(std::path::PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache")))?;
    Some(home.join("rofl").join("runs"))
}

fn status_mb(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status").ok().and_then(|t| t.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())).unwrap_or(0) >> 10
}

/// What the run holds: what is resident, and past the memory wall its memory and its disk apart, for the pages of the
/// files it spilled to are resident too, and are the system's to take back.
fn holds(rss: u64) -> String {
    use std::sync::atomic::Ordering::Relaxed;
    match crate::engine::SPILL_HELD.load(Relaxed) >> 20 {
        d if d > 0 => format!("{} MB in memory and {d} MB on disk", crate::engine::MEMORY_OWN.load(Relaxed) >> 20),
        _ => format!("{rss} MB resident"),
    }
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Round `round` of layer `layer` ran `news` new facts; `top` are the relations that made most of them.
pub fn round(layer: u64, round: u64, news: usize, top: &[(&str, usize)], firings: u64, reads: u64) {
    if !own() {
        return;
    }
    let now = trace_start().elapsed().as_secs_f64();
    let mut g = RUN.lock().unwrap();
    if g.is_none() {
        LAYERS.lock().unwrap().clear();
    }
    let run = g.get_or_insert_with(|| Run { t0: now, lines: Vec::new(), file: None, path: None, flushed: 0.0, held_at: 0.0, rss_at: -1.0, rss: 0, layer: u64::MAX, layer_t0: 0.0, news: Vec::new(), said_at: 0.0 });
    let t = now - run.t0;
    if t - run.rss_at >= 0.5 {
        run.rss = status_mb("VmRSS:");
        run.rss_at = t;
    }
    let tops: Vec<String> = top.iter().map(|(n, c)| format!("[{},{c}]", esc(n))).collect();
    let line = format!("{{\"t\":{t:.3},\"layer\":{layer},\"round\":{round},\"news\":{news},\"rss_mb\":{},\"firings\":{firings},\"reads\":{reads},\"top\":[{}]}}", run.rss, tops.join(","));
    if run.file.is_none() && t >= SHORT {
        if let Some(d) = dir() {
            let _ = std::fs::create_dir_all(&d);
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_secs()).unwrap_or(0);
            let p = d.join(format!("{secs}-{}.jsonl", std::process::id()));
            if let Ok(f) = std::fs::File::create(&p) {
                let mut w = std::io::BufWriter::new(f);
                for l in run.lines.drain(..) {
                    let _ = writeln!(w, "{l}");
                }
                run.file = Some(w);
                run.path = Some(p);
            }
        }
    }
    match run.file.as_mut() {
        Some(w) => {
            let _ = writeln!(w, "{line}");
            if t - run.flushed >= 0.5 {
                let _ = w.flush();
                run.flushed = t;
            }
        }
        None => run.lines.push(line),
    }
    if layer != run.layer {
        run.layer = layer;
        run.layer_t0 = t;
        run.news.clear();
        run.said_at = 0.0;
    }
    run.news.push(news);
    let in_layer = t - run.layer_t0;
    let n = run.news.len();
    let not_falling = n >= 2 * WINDOW && run.news[n - WINDOW..].iter().sum::<usize>() >= run.news[n - 2 * WINDOW..n - WINDOW].iter().sum::<usize>();
    {
        let mut ls = LAYERS.lock().unwrap();
        if ls.last().is_none_or(|l| l.layer != layer || n == 1) {
            ls.push(Layer { layer, from: t, ..Layer::default() });
        }
        let l = ls.last_mut().unwrap();
        l.to = t;
        l.rounds += 1;
        l.news += news;
        l.growing = not_falling && in_layer >= LAYER_SAID;
        for (name, c) in top {
            *l.by.entry(name.to_string()).or_default() += c;
        }
    }
    if in_layer >= LAYER_SAID.max(2.0 * run.said_at) && not_falling {
        let last: usize = run.news[n - WINDOW..].iter().sum();
        let before: usize = run.news[n - 2 * WINDOW..n - WINDOW].iter().sum();
        {
            run.said_at = in_layer;
            let most: Vec<String> = top.iter().map(|(n, c)| format!("{n} {c}")).collect();
            eprintln!(
                "growing: layer {layer} has run {in_layer:.0} s and {n} rounds, its news not falling ({before} -> {last} over the last {WINDOW} rounds), {}; most new: {}{}",
                holds(run.rss),
                most.join(", "),
                run.path.as_ref().map(|p| format!(" (series: {})", p.display())).unwrap_or_default()
            );
        }
    }
}

/// `top`: the relations that hold most rows in layer `layer`, by all the workers. A round of minutes says so too.
pub fn held(layer: u64, top: &[(&str, usize)]) {
    let mut g = RUN.lock().unwrap();
    let Some(run) = g.as_mut() else { return };
    let t = trace_start().elapsed().as_secs_f64() - run.t0;
    let Some(w) = run.file.as_mut().filter(|_| t - run.held_at >= 5.0) else { return };
    run.held_at = t;
    let tops: Vec<String> = top.iter().map(|(n, c)| format!("[{},{c}]", esc(n))).collect();
    let _ = writeln!(w, "{{\"t\":{t:.3},\"layer\":{layer},\"rss_mb\":{},\"held\":[{}]}}", status_mb("VmRSS:"), tops.join(","));
    let _ = w.flush();
}

/// The run ended: its series is flushed, and a run that left one is a line of `runs.jsonl`.
pub fn done(workers: usize, rounds: u64, steps: u64, rows: u64) {
    if !own() {
        return;
    }
    let mut g = RUN.lock().unwrap();
    let Some(mut run) = g.take() else { return };
    let t = trace_start().elapsed().as_secs_f64() - run.t0;
    let Some(w) = run.file.as_mut() else { return };
    let _ = w.flush();
    let args: Vec<String> = std::env::args().map(|a| esc(&a)).collect();
    let exe = std::env::current_exe().ok();
    let built = exe.as_ref().and_then(|e| std::fs::metadata(e).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()).map(|x| x.as_secs()).unwrap_or(0);
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_secs()).unwrap_or(0);
    let line = format!(
        "{{\"end\":{secs},\"args\":[{}],\"cwd\":{},\"engine\":{},\"built\":{built},\"workers\":{workers},\"seconds\":{t:.2},\"rounds\":{rounds},\"steps\":{steps},\"rows\":{rows},\"peak_rss_mb\":{},\"series\":{}}}",
        args.join(","),
        esc(&std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default()),
        esc(&exe.map(|p| p.display().to_string()).unwrap_or_default()),
        status_mb("VmHWM:"),
        esc(&run.path.as_ref().map(|p| p.display().to_string()).unwrap_or_default())
    );
    self::line(&line);
}

/// A line of `runs.jsonl`.
pub fn line(l: &str) {
    let Some(d) = dir() else { return };
    let _ = std::fs::create_dir_all(&d);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d.join("runs.jsonl")) {
        let _ = writeln!(f, "{l}");
    }
}
