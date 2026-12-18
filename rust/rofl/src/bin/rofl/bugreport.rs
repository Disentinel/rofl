// `rofl bugreport VERB ARGS...`: the command run as `rofl VERB ARGS...` with MESH_TRACE on, fresh (no kept world), and
// a report of it on stdout: the version, the machine, the exit, time and memory, and what the engine said on stderr
// (the trace, the `cost:` and `hot:` lines, the errors), every word and path the person wrote hidden behind a pseudonym.
// What is kept is what the tree this rofl came with already says; the policy is redact.rofl, evaluated here.

use crate::load;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const POLICY: &str = include_str!("redact.rofl");
/// Round lines past this many are thinned: a run of hours says one a round.
const ROUNDS_KEPT: usize = 4000;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Name,
    Rule,
    Path,
    Number,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Name => "name",
            Kind::Rule => "rule",
            Kind::Path => "path",
            Kind::Number => "number",
        }
    }
}

enum Seg {
    Text(String),
    Tok(Kind, String),
}

pub fn main(args: Vec<String>) {
    if args.is_empty() {
        eprintln!("usage: rofl bugreport VERB ARGS... > report.md   (the command as you ran it, after `rofl`)");
        std::process::exit(load::USAGE);
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("rofl"));
    let start = std::time::Instant::now();
    // a world kept by an earlier run would be answered without evaluating, and say nothing: the run is fresh and keeps nothing
    let cache = std::env::temp_dir().join(format!("rofl-bugreport-{}", std::process::id()));
    let mut child = match Command::new(&exe).args(&args).env("MESH_TRACE", "1").env("XDG_CACHE_HOME", &cache).env("ROFL_CACHE_GB", "0").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("rofl bugreport: {}: {e}", exe.display());
            std::process::exit(load::DEFECT);
        }
    };
    // Ctrl-C stops the command, not the report: what it said until then is reported
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGINT, libc::SIG_IGN);
    }
    let profile = args[0] == "explain";
    // (the answers are counted, not held: a corpus answers in millions of lines)
    let pipe = |mut r: Box<dyn Read + Send>, keep: bool| std::thread::spawn(move || {
        let (mut b, mut buf, mut lines) = (Vec::new(), [0u8; 1 << 16], 0);
        while let Ok(n) = r.read(&mut buf) {
            if n == 0 { break; }
            lines += buf[..n].iter().filter(|&&c| c == b'\n').count();
            if keep { b.extend_from_slice(&buf[..n]); }
        }
        (String::from_utf8_lossy(&b).into_owned(), lines)
    });
    let out = pipe(Box::new(child.stdout.take().unwrap()), profile);
    let err = pipe(Box::new(child.stderr.take().unwrap()), true);
    let status = child.wait();
    let ((out, answers), (err, _)) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    let _ = std::fs::remove_dir_all(&cache);
    let secs = start.elapsed().as_secs_f64();
    let exit = match &status {
        Ok(s) => match s.code() {
            Some(c) => format!("exit {c}"),
            None => signal_of(s),
        },
        Err(e) => format!("not waited for: {e}"),
    };
    let (err, thinned) = thin(&err);
    let env: Vec<String> = std::env::vars().filter(|(k, _)| k.starts_with("ROFL_") || k.starts_with("MESH_")).map(|(k, v)| format!("{k}={v}")).collect();
    let pieces = [format!("rofl {}", args.join(" ")), env.join("\n"), err, out];
    let segs: Vec<Vec<Seg>> = pieces.iter().map(|p| tokens(p)).collect();
    let (shown, counts) = redact(&segs, rofl::md::installed_tree().as_deref());
    let mut report = String::new();
    report.push_str("# rofl bug report\n\n");
    report.push_str(&format!("- rofl {} ({}), {} {}, {} cores, {}\n", rofl::md::engine_version(), build(), std::env::consts::OS, std::env::consts::ARCH, std::thread::available_parallelism().map_or(0, |n| n.get()), memory()));
    report.push_str(&format!("- command: `{}`\n", shown[0]));
    for e in shown[1].lines() {
        report.push_str(&format!("- environment: `{e}`\n"));
    }
    report.push_str(&format!("- {exit} after {secs:.1} s, {} at most resident\n", peak()));
    if !profile {
        report.push_str(&format!("- stdout: {answers} lines, not included (the answers are the world's)\n"));
    }
    report.push_str(&format!(
        "- hidden: {} words, {} rule ids, {} paths, {} numbers of more than 12 digits; kept: the other numbers, and the words and files of the tree rofl came with\n",
        counts.get(&Kind::Name).unwrap_or(&0),
        counts.get(&Kind::Rule).unwrap_or(&0),
        counts.get(&Kind::Path).unwrap_or(&0),
        counts.get(&Kind::Number).unwrap_or(&0)
    ));
    if thinned > 0 {
        report.push_str(&format!("- {thinned} round lines of the trace left out (one in every few kept, and the last of each layer)\n"));
    }
    report.push_str(&format!("\n## stderr\n\n```\n{}\n```\n", shown[2].trim_end()));
    if profile {
        report.push_str(&format!("\n## the profile (`rofl explain`)\n\n```\n{}\n```\n", shown[3].trim_end()));
    }
    print!("{report}");
}

fn build() -> &'static str {
    if cfg!(debug_assertions) { "debug build" } else { "release build" }
}

#[cfg(unix)]
fn signal_of(s: &std::process::ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    match s.signal() {
        Some(libc::SIGINT) => "stopped by Ctrl-C".into(),
        Some(libc::SIGKILL) => "killed (SIGKILL: the system out of memory, or by hand)".into(),
        Some(n) => format!("killed by signal {n}"),
        None => "no exit code".into(),
    }
}

#[cfg(not(unix))]
fn signal_of(_: &std::process::ExitStatus) -> String {
    "no exit code".into()
}

fn peak() -> String {
    #[cfg(unix)]
    {
        let mut u: libc::rusage = unsafe { std::mem::zeroed() };
        // SAFETY: getrusage writes the struct it is given and reads nothing else.
        if unsafe { libc::getrusage(libc::RUSAGE_CHILDREN, &mut u) } == 0 {
            let unit = if cfg!(target_os = "macos") { 1 } else { 1024 };
            return format!("{} MB", (u.ru_maxrss as i64 * unit) >> 20);
        }
    }
    "memory not measured".into()
}

fn memory() -> String {
    let bytes = std::fs::read_to_string("/proc/meminfo").ok()
        .and_then(|t| t.lines().find(|l| l.starts_with("MemTotal:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok()).map(|k| k << 10))
        .or_else(|| Command::new("sysctl").args(["-n", "hw.memsize"]).output().ok().and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok()));
    bytes.map_or("memory unknown".into(), |b| format!("{} GB of memory", (b + (1 << 29)) >> 30))
}

/// The trace with its round lines thinned past ROUNDS_KEPT: every k-th, and the last of each layer.
fn thin(err: &str) -> (String, usize) {
    let round = |l: &str| l.contains(" layer ") && l.contains(" round ") && l.contains(" news ");
    let n = err.lines().filter(|l| round(l)).count();
    if n <= ROUNDS_KEPT {
        return (err.to_string(), 0);
    }
    let k = n.div_ceil(ROUNDS_KEPT);
    let layer = |l: &str| l.split(" layer ").nth(1).and_then(|r| r.split_whitespace().next()).map(str::to_string);
    let lines: Vec<&str> = err.lines().collect();
    let (mut out, mut i, mut left) = (String::new(), 0, 0);
    for (j, l) in lines.iter().enumerate() {
        if round(l) {
            let last = lines[j + 1..].iter().find(|x| round(x)).is_none_or(|x| layer(x) != layer(l));
            i += 1;
            if !(i % k == 0 || last) {
                left += 1;
                continue;
            }
        }
        out.push_str(l);
        out.push('\n');
    }
    (out, left)
}

fn is_path(core: &str) -> bool {
    let seps = core.matches(['/', '\\']).count();
    seps > 0 && core.chars().any(char::is_alphanumeric)
        && (seps > 1 || core.starts_with(['/', '~', '.']) || core.contains('.') || core.as_bytes().get(1) == Some(&b':'))
}

/// The text cut into what is passed through and what may be someone's: names, strings, paths, numbers.
fn tokens(text: &str) -> Vec<Seg> {
    let mut segs = Vec::new();
    let mut lit = String::new();
    let flush = |lit: &mut String, segs: &mut Vec<Seg>| if !lit.is_empty() { segs.push(Seg::Text(std::mem::take(lit))) };
    let cs: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' {
            // a string: a path whole, else its words one by one, the quotes kept
            let mut j = i + 1;
            while j < cs.len() && cs[j] != '"' && cs[j] != '\n' {
                if cs[j] == '\\' { j += 1; }
                j += 1;
            }
            let body: String = cs[i + 1..j.min(cs.len())].iter().collect();
            lit.push('"');
            if is_path(&body) {
                flush(&mut lit, &mut segs);
                segs.push(Seg::Tok(Kind::Path, body));
            } else {
                for s in tokens(&body) {
                    match s {
                        Seg::Text(t) => lit.push_str(&t),
                        t => { flush(&mut lit, &mut segs); segs.push(t); }
                    }
                }
            }
            if j < cs.len() && cs[j] == '"' { lit.push('"'); }
            i = j + 1;
            continue;
        }
        if c.is_whitespace() {
            lit.push(c);
            i += 1;
            continue;
        }
        // a chunk up to the next space or quote: a path whole, or words, numbers and punctuation
        let mut j = i;
        while j < cs.len() && !cs[j].is_whitespace() && cs[j] != '"' { j += 1; }
        let chunk: String = cs[i..j].iter().collect();
        let lead = chunk.len() - chunk.trim_start_matches(['(', '[', '{', '\'', '`', '<']).len();
        let core = chunk[lead..].trim_end_matches([')', ']', '}', ',', ';', '\'', '`', '>', '.']);
        let core = strip_line(core);
        if is_path(core) {
            lit.push_str(&chunk[..lead]);
            flush(&mut lit, &mut segs);
            segs.push(Seg::Tok(Kind::Path, core.to_string()));
            lit.push_str(&chunk[lead + core.len()..]);
            i = j;
            continue;
        }
        while i < j {
            let c = cs[i];
            if c.is_alphanumeric() || c == '_' || c == '$' {
                let mut k = i;
                while k < j && (cs[k].is_alphanumeric() || cs[k] == '_' || cs[k] == '$' || (cs[k] == '.' && cs[i].is_ascii_digit() && k + 1 < j && cs[k + 1].is_ascii_digit())) { k += 1; }
                let w: String = cs[i..k].iter().collect();
                flush(&mut lit, &mut segs);
                segs.push(Seg::Tok(if number(&w) { Kind::Number } else if rule_id(&w) { Kind::Rule } else { Kind::Name }, w));
                i = k;
            } else {
                lit.push(c);
                i += 1;
            }
        }
    }
    flush(&mut lit, &mut segs);
    segs
}

/// `a/b.rofl:12:3` without its line and column.
fn strip_line(core: &str) -> &str {
    let mut c = core;
    for _ in 0..2 {
        if let Some((a, b)) = c.rsplit_once(':') {
            if !b.is_empty() && b.chars().all(|x| x.is_ascii_digit()) { c = a; }
        }
    }
    c
}

/// The engine's id of a rule, a hash of its text: `r` and eight hex digits, `_vN` for a copy.
fn rule_id(w: &str) -> bool {
    let h = w.strip_prefix('r').map(|r| r.split("_v").next().unwrap_or(r)).unwrap_or("");
    h.len() == 8 && h.chars().all(|c| c.is_ascii_hexdigit())
}

/// Digits, a point, and a unit of three letters at most (`12.5ms`, `3GB`, `1e9`).
fn number(w: &str) -> bool {
    let d = w.trim_end_matches(|c: char| c.is_alphabetic());
    !d.is_empty() && d.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '_') && w[d.len()..].chars().count() <= 3
}

/// Each token's text as the report shows it, and how many of each kind were hidden.
fn redact(pieces: &[Vec<Seg>], tree: Option<&Path>) -> (Vec<String>, HashMap<Kind, usize>) {
    let mut ids: HashMap<(Kind, &str), usize> = HashMap::new();
    let mut order: Vec<(Kind, &str)> = Vec::new();
    for s in pieces.iter().flatten() {
        if let Seg::Tok(k, t) = s {
            ids.entry((*k, t.as_str())).or_insert_with(|| { order.push((*k, t)); order.len() - 1 });
        }
    }
    let wanted: HashSet<&str> = order.iter().filter(|(k, _)| *k == Kind::Name).map(|(_, t)| *t).collect();
    let public = tree.map(|t| public_words(t, &wanted)).unwrap_or_default();
    let canon_tree = tree.and_then(|t| std::fs::canonicalize(t).ok());
    let mut facts = String::from(POLICY);
    let mut in_tree: HashMap<usize, String> = HashMap::new();
    for (i, (k, t)) in order.iter().enumerate() {
        facts.push_str(&format!("token({i}, {}).\n", k.word()));
        if *k == Kind::Number && t.chars().filter(char::is_ascii_digit).count() > 12 {
            facts.push_str(&format!("long({i}).\n"));
        }
        if *k == Kind::Name && public.contains(*t) {
            facts.push_str(&format!("public({i}).\n"));
        }
        if *k == Kind::Path {
            if let Some(rel) = canon_tree.as_deref().and_then(|ct| under(ct, t)) {
                facts.push_str(&format!("in_tree({i}).\n"));
                in_tree.insert(i, rel);
            }
        }
    }
    let hidden = hidden_tokens(&facts);
    let mut counter: HashMap<Kind, usize> = HashMap::new();
    let mut shown_as: Vec<Option<String>> = vec![None; order.len()];
    for (i, (k, _)) in order.iter().enumerate() {
        if hidden.contains(&i) {
            let n = counter.entry(*k).or_default();
            *n += 1;
            shown_as[i] = Some(match k {
                Kind::Name => format!("name{n}"),
                Kind::Rule => format!("rule{n}"),
                Kind::Path => format!("path{n}"),
                Kind::Number => format!("number{n}"),
            });
        } else if let Some(rel) = in_tree.get(&i) {
            shown_as[i] = Some(format!("<rofl>/{rel}"));
        }
    }
    let shown = pieces.iter().map(|segs| {
        let mut out = String::new();
        for s in segs {
            match s {
                Seg::Text(t) => out.push_str(t),
                Seg::Tok(k, t) => out.push_str(shown_as[ids[&(*k, t.as_str())]].as_deref().unwrap_or(t)),
            }
        }
        out
    }).collect();
    (shown, counter)
}

/// The ids the policy hides; on any failure of the policy's own world, every token.
fn hidden_tokens(facts: &str) -> HashSet<usize> {
    let mut s = rofl::session::Session::fresh(i64::MAX / 4);
    let run = s.load(facts, None).map_err(|e| e.join("; ")).and_then(|_| s.evaluate().map(|_| ()).map_err(|e| format!("{e:?}"))).and_then(|_| s.ask("hidden(T, K)"));
    match run {
        Ok(a) => a.rows.iter().filter_map(|r| r.first()?.parse().ok()).collect(),
        Err(e) => {
            eprintln!("rofl bugreport: the policy was not evaluated ({e}); every word, path and number is hidden");
            facts.lines().filter(|l| l.starts_with("token(")).filter_map(|l| l[6..].split(',').next()?.parse().ok()).collect()
        }
    }
}

/// The path relative to the tree, if it is a file of the tree.
fn under(tree: &Path, p: &str) -> Option<String> {
    let path = Path::new(p);
    let abs = std::fs::canonicalize(path).ok().or_else(|| std::fs::canonicalize(tree.join(path)).ok())?;
    abs.strip_prefix(tree).ok().map(|r| r.to_string_lossy().replace('\\', "/"))
}

/// Of the words `wanted`, those the tree's own `.rofl` and `.md` files say.
fn public_words(tree: &Path, wanted: &HashSet<&str>) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut stack = vec![tree.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if p.is_dir() {
                if !name.starts_with('.') && !matches!(name.as_str(), "node_modules" | "target" | "dist") { stack.push(p); }
                continue;
            }
            if !(name.ends_with(".rofl") || name.ends_with(".md")) { continue; }
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            for w in text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')) {
                if !w.is_empty() && wanted.contains(w) { found.insert(w.to_string()); }
            }
        }
    }
    found
}
