//! A line on stderr while a question verb runs long, so that an agent whose call is cut at two minutes (CLAUDE.md,
//! *Testing has a hard limit*) tells a slow run, whose steps or memory still move, from a stuck one.
use rofl::engine::{MEMORY_LIMIT, MEMORY_USED, STEPS_DONE};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// Eight lines in an agent's call of two minutes; who waits for this run reads how far it is three times as often.
const EVERY: Duration = Duration::from_secs(15);
const WRITTEN: Duration = Duration::from_secs(5);

/// What the run is at while it evaluates nothing itself, in the words of who asked.
static DOING: std::sync::Mutex<&str> = std::sync::Mutex::new("reading the kept world");

pub fn doing(what: &'static str) {
    *DOING.lock().unwrap() = what;
}

/// Waiting for another run to evaluate the world asked.
pub const WAITING: &str = "waiting for the run that evaluates this world";

pub fn tell() {
    let start = Instant::now();
    std::thread::spawn(move || {
        let mut last = 0;
        for tick in 1.. {
            std::thread::sleep(WRITTEN);
            let steps = STEPS_DONE.load(Relaxed);
            crate::kept::say_turn(&format!("{} s, {} steps", start.elapsed().as_secs(), said(steps)));
            if !(tick * WRITTEN.as_secs()).is_multiple_of(EVERY.as_secs()) { continue; }
            if steps == 0 {
                let what = *DOING.lock().unwrap();
                let far = if what == WAITING { crate::kept::turn_said().map_or(String::new(), |t| format!(", which has run {t}")) } else { String::new() };
                eprintln!("progress: {} s, {what}{far}", start.elapsed().as_secs());
                continue;
            }
            let (used, may) = (MEMORY_USED.load(Relaxed), MEMORY_LIMIT.load(Relaxed));
            let memory = if may > 0 { format!(", memory {} of the {} it may use", crate::load::gb(used), crate::load::gb(may)) } else { String::new() };
            eprintln!("progress: {} s, {} steps, {} in the last {} s{memory}", start.elapsed().as_secs(), said(steps), said(steps - last), EVERY.as_secs());
            last = steps;
        }
    });
}

fn said(n: i64) -> String {
    match n {
        n if n >= 1_000_000_000 => format!("{:.1} G", n as f64 / 1e9),
        n if n >= 1_000_000 => format!("{:.1} M", n as f64 / 1e6),
        n if n >= 1_000 => format!("{} k", n / 1_000),
        n => n.to_string(),
    }
}
