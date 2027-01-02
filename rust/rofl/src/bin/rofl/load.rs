// `rofl load`: build a world from .rofl TEXT and print canonicalState; with
// `--seed` (seed.rs) the world comes from a snapshot instead.
//   rofl load [--ticks N] [--budget N] [--space N] [--strata] [--explain] [--save F] [--below F]... [--retain N] [--retract L]...
//             [--why L]... [--why-all L]... [--whynot L]... [--whynot-all L]... [--excise F]... [--depth N] [--nodes N] [--state]
//             [--propose-structures [--structures-min-rows N]] [--kept F [--anew]]
//             boot.rofl file.rofl...
// `--kept F` keeps the world at F once it is evaluated, and a later run answers from F without evaluating while
// nothing it was kept from has moved; a stale F is refused, and `--anew` evaluates it again (kept.rs).
// `--strata` runs the stock evaluator, which reads `stratum/2`; `--explain`
// answers the world's `explain_request` rows after the first evaluation and
// evaluates again (`Session::explain_requests`); `--save` writes the world's
// snapshot (`Session::save`) to F, which is how a TypeScript check gets a
// store only this engine can build. `--below F`, repeated, builds a world of
// boot.rofl and those files, evaluates it, and feeds what it concludes to
// this one before it evaluates (`Session::feed_below`), under the same
// `--budget`, `--space` and `--strata`; `--retain N` keeps the
// provenance of the last N completed ticks (`retain_ticks`). `--retract L`, repeated,
// retracts the base fact L after the first evaluation, in order, by `Session::retract_delta`
// (the cells it supported are updated, the world is not evaluated again) and prints the
// state the world is left in; with `--ticks N` the ticks run after the last retraction, so what
// the retractions left staged `@next` is seen at the boundary.
//
// A QUESTION REPLACES THE DUMP. With any `--why`, `--why-all`, `--whynot` or
// `--excise` the answers are printed, in the order the flags were given, each
// followed by one empty line; `--state` puts the dump back, before them. The
// answers are the reference's text (src/api.ts, and the REPL's `- `/`+ ` lines
// for excise). `--depth` and `--nodes` bound every `--whynot` as the
// protocol's fields do (`WhynotBounds::clamped`). A why of a fact that does
// not hold, or a refused question, prints its message as the answer and the
// exit code is 4.
use rofl::engine::WhynotBounds;
use rofl::session::Session;

enum Q { Ask(String), Why(String), WhyAll(String), Whynot(String), WhynotAll(String), Excise(String) }

/// What a run ends in, one code each (docs/cli.md): the call was wrong, a file or the world or the question was
/// refused, the answer is short of the whole, or the engine failed.
pub const USAGE: i32 = 1;
pub const FILE_REFUSED: i32 = 2;
pub const WORLD_REFUSED: i32 = 3;
pub const QUESTION_REFUSED: i32 = 4;
pub const PARTIAL: i32 = 5;
pub const DEFECT: i32 = 70;

/// The end of a run that did not answer: its message, on stdout as `{"ok":false,...}` under `--json` and on stderr
/// besides, and its code.
fn fail(json: bool, code: i32, msg: &str) -> ! {
    if json { println!("{}", serde_json::json!({ "ok": false, "error": msg, "exit": code })); }
    eprintln!("{msg}");
    std::process::exit(code)
}

/// A numeric flag's value. Every one of them fails the same way: a message
/// naming the flag and what it takes, and exit 1 — a value that does not
/// parse as the flag's type (a word, `1e6`, a negative count, a count past
/// its range) is never a panic and never silently a default.
fn number<T: std::str::FromStr>(flag: &str, v: String, takes: &str) -> T {
    v.parse::<T>().unwrap_or_else(|_| { eprintln!("{flag} takes {takes}, not {v:?}"); std::process::exit(1) })
}

/// A refusal ends the run, and a world refused for a broken promise is asked again first: it must refuse again,
/// never answer (`function` is judged until the world is fixed).
fn refuse(s: &mut Session, json: bool, msg: String) -> ! {
    if msg.contains("has two values in the book") && s.eval.ensure().is_ok() {
        fail(json, DEFECT, "a broken world was answered after its refusal");
    }
    fail(json, if msg.starts_with("defect:") { DEFECT } else { WORLD_REFUSED }, &msg)
}

/// An ask in the REPL's words with the sentences off (src/repl.ts `?`): each row's bindings, sorted, `(empty)` for
/// none, each shrug with its line. A node the world places is said by its place, `S: File:Line  text`, in the stead of
/// its id (which `--json` carries): on the row's line when every binding is placed, else under it. A partial answer
/// opens with a line of its own and closes with why it may be short, so that neither its first rows nor its last read
/// as the whole answer.
/// What the text of the code adds to a row (`under`, by a value of the row) is said under it.
fn ask_text(a: &rofl::session::Answer, why: &[&str], places: &std::collections::HashMap<String, crate::place::Place>, under: &std::collections::HashMap<String, String>, code: bool, stacked: bool) -> String {
    let said = |row: &[String]| {
        if a.vars.is_empty() { return "true".to_string(); }
        let bound = a.vars.iter().zip(row).filter(|(_, x)| !places.contains_key(*x)).map(|(v, x)| format!("{v} = {x}")).collect::<Vec<_>>().join(", ");
        let placed = a.vars.iter().zip(row).filter_map(|(v, x)| places.get(x).map(|p| format!("{v}: {}", crate::place::said(p)))).collect::<Vec<_>>().join("\n  ");
        let mut t = match (bound.is_empty(), placed.is_empty()) {
            (_, true) => bound,
            (true, false) => placed,
            (false, false) => format!("{bound}\n  {placed}"),
        };
        for u in row.iter().filter_map(|x| under.get(x)) { t.push_str("\n  "); t.push_str(u); }
        t
    };
    let mut rows: Vec<String> = a.rows.iter().map(|r| said(r)).collect();
    let file_of = |r: &[String]| r.iter().find_map(|x| places.get(x)).filter(|p| p.text.is_some()).map(|p| p.at[0].as_str());
    // (a row of code by its file, where the answer is of code)
    let files: std::collections::HashMap<&str, &str> = rows.iter().zip(&a.rows).filter_map(|(t, r)| Some((t.as_str(), file_of(r)?))).collect();
    let mut order: Vec<&String> = rows.iter().collect();
    // (an answer of code is read by a person: line 97 before line 126, rank 2 before rank 10)
    order.sort_by(|x, y| if code { by_numbers(x, y) } else { rofl::term::cmp_js(x, y) });
    order.dedup();
    let wide = code && order.iter().map(|r| r.len()).sum::<usize>() > WIDE;
    rows = if wide { vec![table(&order, &files)] } else { order.into_iter().cloned().collect() };
    if stacked && !wide { rows = crate::around::stack(rows); }
    if rows.is_empty() && a.shrugs.is_empty() { rows.push("(empty)".into()); }
    rows.extend(a.shrugs.iter().map(|(r, line)| format!("? {}  {line}", said(r))));
    if !why.is_empty() {
        rows.insert(0, PARTIAL_HEAD.into());
        rows.extend(why.iter().map(|w| format!("[partial: {w}]")));
    }
    rows.join("\n")
}

/// Two rows in the order of their text, a number in it by what it counts.
fn by_numbers(a: &str, b: &str) -> std::cmp::Ordering {
    let same = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    let from = same - a.as_bytes()[..same].iter().rev().take_while(|c| c.is_ascii_digit()).count();
    let number = |s: &str| s.as_bytes()[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    // (of two numbers written without noughts before them the longer is the greater)
    match (number(a), number(b)) {
        (x, y) if x > 0 && y > 0 && x != y => x.cmp(&y),
        _ => rofl::term::cmp_js(a, b),
    }
}

/// An answer about code of more letters than this is said by its folders and its first rows: nobody reads 4 884 rows.
const WIDE: usize = 40_000;
/// So many letters of its rows are said then, and so many folders.
const FIRST: usize = 8_000;
const FOLDERS: usize = 12;

/// How many rows of an answer too long to read stand in which folders, and the first of them, code before tests.
fn table(rows: &[&String], files: &std::collections::HashMap<&str, &str>) -> String {
    let file = |r: &String| files.get(r.as_str()).copied().unwrap_or("");
    let mut of: std::collections::BTreeMap<String, usize> = Default::default();
    for r in rows {
        let dirs: Vec<&str> = file(r).split('/').collect();
        *of.entry(dirs[..dirs.len().saturating_sub(1).min(3)].join("/")).or_default() += 1;
    }
    let mut of: Vec<(String, usize)> = of.into_iter().collect();
    of.sort_by_key(|(d, n)| (std::cmp::Reverse(*n), d.clone()));
    let (tests, code): (Vec<&String>, Vec<&String>) = rows.iter().partition(|r| crate::mentions::is_test(file(r)));
    let mut out = vec![format!("{} rows, {} of them in tests; by folder:", rows.len(), tests.len())];
    out.extend(of.iter().take(FOLDERS).map(|(d, n)| format!("  {n:>6}  {}", if d.is_empty() { "." } else { d })));
    if of.len() > FOLDERS { out.push(format!("  {:>6}  in {} folders more", of[FOLDERS..].iter().map(|x| x.1).sum::<usize>(), of.len() - FOLDERS)); }
    let mut said = 0;
    let first: Vec<&str> = code.iter().chain(&tests).take_while(|r| { said += r.len(); said <= FIRST }).map(|r| r.as_str()).collect();
    out.push(format!("the first {}, code before tests:", first.len()));
    out.extend(first.iter().map(ToString::to_string));
    out.push(format!("CUT: {} rows are not said here. A question with a name in the place of a variable is shorter; `--json` has every row.", rows.len() - first.len()));
    out.join("\n")
}

/// Every answer of the run is on stdout (1 whole, 2 partial): memory running out after it, keeping the world, does
/// not take it back.
pub static ANSWERED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The name an empty answer asked for, where the question takes a function's name.
static MISSED: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// A question by a name that found nothing says the names near it, each with where it is (nothing where the name is
/// one), where the model says how a near name is found over the world kept (`over`).
fn say_near(o: &Opts) {
    let Some(name) = MISSED.lock().unwrap().take() else { return };
    if o.json { return }
    crate::kept::end_turn();
    let q = format!("near_name[code]({}, Name, D)", serde_json::Value::from(name.as_str()));
    let Some(a) = crate::unsaid::over(&q, &o.files).and_then(|_| kept_answer(o, &q)) else { return };
    let mut near: Vec<(&str, Vec<&serde_json::Value>)> = Vec::new();
    for r in a["rows"].as_array().into_iter().flatten() {
        let (Some(n), Some(d)) = (r[0].as_str(), r[1].as_str()) else { continue };
        if near.last().is_none_or(|(m, _)| *m != n) { near.push((n, Vec::new())); }
        if let Some((_, at)) = near.last_mut() { at.push(&a["places"][d]); }
    }
    if near.is_empty() { return }
    println!("nothing is named \"{name}\"; the nearest names:");
    for (n, at) in &near[..near.len().min(NEAR)] {
        println!("Name = {n}");
        for p in at { println!("  D: {}:{}  {}", p["file"].as_str().unwrap_or(""), p["line"], p["text"].as_str().and_then(|t| t.lines().next()).unwrap_or("")); }
    }
    if near.len() > NEAR { println!("and {} more", near.len() - NEAR); }
    println!();
}

/// So many near names are said with where they are.
const NEAR: usize = 8;

/// The answer of another question over the same files, as `--json` says it.
fn kept_answer(o: &Opts, q: &str) -> Option<serde_json::Value> {
    let out = rofl::md::this_command().ok()?.arg("ask").arg(q).args(&o.files).arg("--json").stderr(std::process::Stdio::null()).output().ok()?;
    serde_json::from_slice(&out.stdout).ok().filter(|a: &serde_json::Value| a["ok"] == true)
}

/// `q`, asked by the fact `fact`, answered over what its model says it is answered over (`unsaid::over`): the rows of the
/// world of `files` written as a volume, and a small world of the model's file `rules`, those rows and the fact.
pub fn over(q: &str, fact: &str, (rules, inputs): (String, Vec<String>), args: &[String]) -> ! {
    let dir = std::env::temp_dir().join(format!("rofl-over-{}", std::process::id()));
    let (rows, asked) = (dir.join("rows.rofl"), dir.join("asked.rofl"));
    let said_as = |a: &&String| matches!(a.as_str(), "--json" | "--sarif");
    let (said, world): (Vec<&String>, Vec<&String>) = args.iter().partition(said_as);
    let ran = || -> std::io::Result<i32> {
        std::fs::create_dir_all(&dir)?;
        std::fs::write(&asked, format!("{}{fact}\n", crate::place::Sources::heads(args)))?;
        let first = rofl::md::this_command()?.arg("ask").arg(&inputs[0]).args(inputs[1..].iter().flat_map(|q| ["--ask", q])).arg("--out").arg(&rows).args(&world).status()?;
        let short = first.code() == Some(PARTIAL);
        if !first.success() && !short {
            if !said.is_empty() { fail(true, first.code().unwrap_or(FILE_REFUSED), "the world of the files gave no rows to answer over; stderr says why"); }
            return Ok(first.code().unwrap_or(FILE_REFUSED));
        }
        let then = rofl::md::this_command()?.args(["load", "--ask", q]).args(&said).arg(&rules).arg(&rows).arg(&asked).status()?;
        Ok(match then.code() { Some(0) if short => PARTIAL, c => c.unwrap_or(FILE_REFUSED) })
    }();
    let _ = std::fs::remove_dir_all(&dir);
    std::process::exit(ran.unwrap_or_else(|e| fail(!said.is_empty(), FILE_REFUSED, &format!("{q}: {e}"))))
}

/// The first line of a partial answer (src/repl.ts says the same).
pub const PARTIAL_HEAD: &str = "[partial answer: the rows below may be short of the whole answer]";

/// Why the world's answers may be short: the wall it stopped at, and the flag that sets it where one does.
fn cut_why(s: &Session) -> String {
    if s.eval.memory_hit() {
        format!("the world stopped at the memory wall: {}", rofl::engine::memory_said())
    } else if s.eval.disk_cut() {
        "the disk cap of the cache was reached, and the world stopped there".into()
    } else if rofl::mesh::TOLD.load(std::sync::atomic::Ordering::Relaxed) {
        "it was told to stop (SIGUSR1); the same question goes on from the layers it ended".into()
    } else if rofl::mesh::CLOCK_STOPPED.load(std::sync::atomic::Ordering::Relaxed) {
        let ms = rofl::mesh::DEADLINE.load(std::sync::atomic::Ordering::Relaxed);
        format!("the clock wall of {} s that --budget set was met; a longer --budget goes further", ms.div_ceil(1000))
    } else if rofl::mesh::NEST_STOPPED.load(std::sync::atomic::Ordering::Relaxed) {
        format!("the world stopped at the nesting wall: {}", rofl::mesh::nest_said())
    } else if s.eval.space_cut() {
        format!("the row wall of {} rows that --space set was met; a larger --space goes further while memory holds", s.eval.space)
    } else if rofl::mesh::CARRIED.load(std::sync::atomic::Ordering::Relaxed) as i64 > s.eval.budget / 2 && !rofl::mesh::RULE_HOLES.lock().unwrap().is_empty() {
        let why = rofl::mesh::RULE_HOLES.lock().unwrap().join(", ");
        format!("the step budget of {} steps was spent, most of it carrying what a rule's hole ({why}) left unknown to what reads it; `rofl explain` names the rules holed and those the steps went to", s.eval.budget)
    } else if s.eval.carried_steps() > s.eval.budget / 2 {
        // (a larger budget is no help where a hole's unknown is carried through the world: the hole is the place to look)
        let mut why: Vec<&str> = s.eval.rule_holes().iter().map(|h| s.eval.h.name(h.1)).collect();
        why.sort_unstable();
        why.dedup();
        format!("the step budget of {} steps was spent, most of it carrying what a rule's hole ({}) left unknown to what reads it; `rofl explain` names the rules holed and those the steps went to", s.eval.budget, why.join(", "))
    } else if s.eval.budget == i64::MAX {
        // (no budget was given: none was spent)
        "the world stopped before it was whole".into()
    } else {
        format!("the step budget of {} steps was spent; --budget sets it, a larger one goes further", s.eval.budget)
    }
}

/// Why one answer may be short: what the question itself met, else what cut the world.
fn short_why(files: &[String], s: &mut Session, short: Option<&rofl::session::Short>) -> String {
    let Some(short) = short.filter(|_| !s.eval.store.partial_eval) else { return cut_why(s) };
    let said = short.said();
    if !matches!(short, rofl::session::Short::Unknown(_)) { return said; }
    let texts: Vec<(String, String)> = files.iter().filter(|f| !rofl::mesh::facts_alone(f)).filter_map(|f| Some((f.clone(), std::fs::read_to_string(f).ok()?))).collect();
    let (holed, more) = holed_rules(&texts, s);
    if holed.is_empty() { return said; }
    let rest = if more > 0 { format!("; and {more} rules more (`rofl explain` names them)") } else { String::new() };
    format!("{said}; the rules that left something so: {}{rest}", holed.join("; "))
}

/// The first rules a builtin or an arithmetic failed in, each by its file, line and cause, and how many more there are.
fn holed_rules(texts: &[(String, String)], s: &mut Session) -> (Vec<String>, usize) {
    let holed = rofl::mesh::RULE_HOLED.lock().unwrap().clone();
    let ids: Vec<_> = holed.iter().take(3).map(|(r, _)| s.eval.h.intern(r)).collect();
    let at = rofl::program::written(&mut s.eval, texts, &ids, &Default::default());
    let said = holed.iter().zip(&ids).map(|((r, why), id)| {
        let place = at.get(id).map_or_else(|| format!("rule {r}"), |w| format!("{}:{}", w.file, w.line));
        format!("{place}: {}", rofl::shrug::cause_text(why).unwrap_or(why))
    }).collect();
    (said, holed.len() - ids.len())
}

pub fn gb(b: i64) -> String {
    format!("{:.1} GB", b as f64 / (1u64 << 30) as f64)
}

/// The files of a world cut into volumes, each by its path and its facts, kept for a wall to say where to narrow.
pub static SIZES: std::sync::Mutex<Vec<(String, usize)>> = std::sync::Mutex::new(Vec::new());

fn note_sizes(files: &[(String, rofl::engine::volumes::FileText)]) {
    let sizes = files.iter().map(|(f, t)| { let t = t.text(); (path_of(&t).unwrap_or(f).to_string(), t.bytes().filter(|&b| b == b'\n').count()) }).collect();
    if let Ok(mut s) = SIZES.lock() { *s = sizes; }
}

/// The path a file's facts name: the first string in them that reads as one (`node[ast_oxc](N, program, "a/b.ts")`).
fn path_of(t: &str) -> Option<&str> {
    t.split('"').skip(1).step_by(2).find(|s| {
        let ext = s.rsplit_once('.').map(|(_, e)| e);
        !s.contains(char::is_whitespace) && !s.contains('\\') && ext.is_some_and(|e| !e.is_empty() && e.bytes().all(|b| b.is_ascii_alphanumeric()))
    })
}

/// Where to narrow a world that met a wall: its largest directories by facts, or its largest files where they share
/// one. A directory most of whose facts are one child's is said by that child, and one holding every fact says nothing.
pub fn narrowing() -> Option<String> {
    let sizes = SIZES.lock().ok()?.clone();
    if sizes.len() < 2 { return None; }
    let total: usize = sizes.iter().map(|(_, n)| n).sum();
    let mut dirs: std::collections::BTreeMap<&str, usize> = Default::default();
    for (p, n) in &sizes {
        for (i, _) in p.match_indices('/') { *dirs.entry(&p[..i]).or_default() += n; }
    }
    let child_of = |c: &str, d: &str| c.len() > d.len() && c.starts_with(d) && c.as_bytes()[d.len()] == b'/' && !c[d.len() + 1..].contains('/');
    let mut said: Vec<(&str, usize)> = dirs.iter().filter(|(d, n)| **n < total && !dirs.iter().any(|(c, m)| child_of(c, d) && *m > **n - *m)).map(|(d, n)| (*d, *n)).collect();
    let what = if said.is_empty() {
        said = sizes.iter().map(|(p, n)| (p.as_str(), *n)).collect();
        "files"
    } else {
        "directories"
    };
    said.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let top: Vec<String> = said.iter().take(5).map(|(d, n)| format!("{d} {}% ({} facts)", n * 100 / total.max(1), n)).collect();
    Some(format!("narrow: the largest {what} of the world by facts, of {total}: {}", top.join(", ")))
}

/// The narrowing said on stderr, the sizes read from the files first when no volumes noted them and the files are
/// few enough to be read again beside the world (under NARROW_FROM).
const NARROW_FROM: u64 = 32 << 20;

fn say_narrowing(o: &Opts) {
    let bytes: u64 = o.files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum();
    if SIZES.lock().map(|s| s.is_empty()).unwrap_or(true) && bytes < NARROW_FROM {
        let texts: Vec<String> = load_sources(o, true).into_iter().filter_map(|(f, t)| t.or_else(|| std::fs::read_to_string(f).ok())).collect();
        note_sizes(&rofl::engine::volumes::cut(&texts.iter().map(String::as_str).collect::<Vec<_>>()).files);
    }
    if let Some(n) = narrowing() { eprintln!("{n}"); }
}

pub fn main(args: Vec<String>) {
    let (json, args) = flags(args);
    run(json, args, None, rofl::brk!("kept_load_reads_cache" => true; false))
}

/// `--sarif`: the rows of the asks written as one SARIF log instead of their text (src/bin/rofl/sarif.rs).
static SARIF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn sarif() -> bool { SARIF.load(std::sync::atomic::Ordering::Relaxed) }

/// `--json` and `--sarif` taken out of the words of a run: they say how it answers, not which world it asks.
fn flags(args: Vec<String>) -> (bool, Vec<String>) {
    let sarif = args.iter().any(|a| a == "--sarif");
    SARIF.store(sarif, std::sync::atomic::Ordering::Relaxed);
    let json = sarif || args.iter().any(|a| a == "--json");
    (json, args.into_iter().filter(|a| a != "--json" && a != "--sarif").collect())
}

/// A question verb (`rofl ask|why|whynot|excise`): `rofl load` with its question, keeping its world by itself.
pub fn verb(args: Vec<String>) {
    let (json, args) = flags(args);
    run(json, args, None, rofl::brk!("kept_verbs_compute" => false; true))
}

/// Each `scan_failed(Kind, Path, Message)` the world holds, written out: from this run's scans, and from the world
/// itself for one answered from a kept world.
const SCAN_FAILED: &str = "scan_failed(K, P, M)";

fn failed_scans(s: &mut Session) -> Vec<String> {
    let mut out: Vec<String> = s.eval.scans.iter().filter(|r| r.unit.starts_with("scan_failed(")).map(|r| r.unit.trim().trim_end_matches('.').to_string()).collect();
    if let Ok(a) = told_ask(SCAN_FAILED).map_or_else(|| s.ask(SCAN_FAILED), |(a, _)| Ok(a)) {
        out.extend(a.rows.iter().map(|r| format!("scan_failed({})", r.join(", "))));
    }
    out.sort();
    out.dedup();
    out
}

/// The scans the world loaded, each with the base facts it brought.
fn scan_units(s: &mut Session) -> Vec<crate::kept::ScanUnit> {
    let recs = s.eval.scans.clone();
    recs.iter().map(|r| crate::kept::ScanUnit::of(s, r)).collect()
}

/// The same of a world mesh keeps, which takes its rows on whole: which of them a scan brought it does not say, and
/// the scan's text is not read again to tell.
fn scans_read(s: &Session) -> Vec<crate::kept::ScanUnit> {
    s.eval.scans.iter().map(crate::kept::ScanUnit::read).collect()
}

/// The disk wall for a world its cache gives `most` bytes: room left for what a cut keeps beyond the wall.
fn wall(most: u64) -> i64 {
    let m = most.min(i64::MAX as u64) as i64;
    m - m / (rofl::engine::CUT_ROOM + 1)
}


/// The words of a kept world's record as a reader of a message knows them.
fn said(args: &[String]) -> String {
    args.iter().map(|a| crate::kept::shown(a)).collect::<Vec<_>>().join(" ")
}

/// The flags of a run, parsed.
struct Opts {
    json: bool,
    implicit: bool,
    ticks: u32,
    budget: i64,
    files: Vec<String>,
    strata: bool,
    explain: bool,
    save: Option<String>,
    space: Option<i64>,
    below: Vec<String>,
    retain: Option<u32>,
    retracts: Vec<String>,
    qs: Vec<Q>,
    /// how many of the last questions are asked beside the one before them, for the reading of its answer
    beside: usize,
    /// the last of those: what makes the answer short, as the model says it
    unsaid: Vec<crate::unsaid::Unsaid>,
    state: bool,
    propose: bool,
    min_rows: usize,
    depth: Option<i64>,
    nodes: Option<i64>,
    /// `--in NODE`: a whynot is asked in the file of this node, by its prefix
    within: Option<String>,
    /// `rofl why --summary`: a proof said as the source lines it touches
    summary: bool,
    out: Option<String>,
    kept: Option<String>,
    anew: bool,
    world_given: bool,
}

/// What the slot of a question verb's world held: a world opened, one that stopped at the disk wall, or a stale one.
struct Slot {
    opened: Option<Session>,
    cut: Option<(u64, String, crate::kept::Record)>,
    stale: Option<(String, crate::kept::Record, String)>,
}

/// A stale kept world taken by delta: what the run says of it, and what keeping it again records.
struct Taken {
    said: String,
    units: Vec<crate::kept::Unit>,
    scans: Vec<crate::kept::ScanUnit>,
    from: String,
}

/// The flags of a run, as the words it was given.
fn parse(json: bool, args: &[String], implicit: bool) -> Opts {
    let mut ticks = 0u32;
    // `Session::fresh` has always taken the budget; this binary hard-coded one
    // and so could not answer about a world that runs out. A world with a
    // budget was checked by ONE engine for exactly that reason.
    let mut budget: i64 = 200_000_000;
    let mut files: Vec<String> = Vec::new();
    let (mut strata, mut explain) = (false, false);
    let mut save: Option<String> = None;
    let mut space: Option<i64> = None;
    let mut below: Vec<String> = Vec::new();
    let mut retain: Option<u32> = None;
    let mut retracts: Vec<String> = Vec::new();
    let mut qs: Vec<Q> = Vec::new();
    let mut state = false;
    let mut propose = false;
    let mut min_rows = 2usize;
    let (mut depth, mut nodes): (Option<i64>, Option<i64>) = (None, None);
    let mut within: Option<String> = None;
    let mut summary = false;
    let mut out = None::<String>;
    let (mut kept, mut anew, mut world_given) = (None::<String>, false, false);
    let mut i = 0;
    while i < args.len() {
        let value = |i: &mut usize| {
            *i += 1;
            args.get(*i).cloned().unwrap_or_else(|| { eprintln!("{} needs a value", args[*i - 1]); std::process::exit(1) })
        };
        world_given |= matches!(args[i].as_str(), "--ticks" | "--budget" | "--space" | "--strata" | "--explain" | "--below" | "--retain" | "--retract") || !args[i].starts_with("--");
        match args[i].as_str() {
            "--kept" => kept = Some(value(&mut i)),
            "--anew" => anew = true,
            "--ticks" => ticks = number("--ticks", value(&mut i), "a count of ticks"),
            "--budget" => {
                // (`1h`, `30m`, `90s`: the clock wall of the world evaluated, on mesh)
                match rofl::mesh::clock_ms(&value(&mut i)) {
                    // (the clock runs from here: the scan of the world's files is part of what the caller waits for)
                    Ok(ms) => {
                        rofl::mesh::trace_start();
                        rofl::mesh::CLOCK.store(ms, std::sync::atomic::Ordering::Relaxed)
                    }
                    Err(n) => budget = n as i64,
                }
            }
            "--space" => {
                let v = value(&mut i);
                let n: i64 = number("--space", v.clone(), "a positive number of rows");
                if n <= 0 { eprintln!("--space takes a positive number of rows, not {v:?}"); std::process::exit(1) }
                space = Some(n)
            }
            "--strata" => strata = true,
            "--explain" => explain = true,
            "--summary" => summary = true,
            "--out" => out = Some(value(&mut i)),
            "--save" => save = Some(value(&mut i)),
            "--below" => below.push(value(&mut i)),
            "--retain" => retain = Some(number("--retain", value(&mut i), "a count of ticks")),
            "--retract" => retracts.push(value(&mut i)),
            "--ask" => qs.push(Q::Ask(value(&mut i))),
            "--why" => qs.push(Q::Why(value(&mut i))),
            "--why-all" => qs.push(Q::WhyAll(value(&mut i))),
            "--whynot" => qs.push(Q::Whynot(value(&mut i))),
            "--whynot-all" => qs.push(Q::WhynotAll(value(&mut i))),
            "--excise" => qs.push(Q::Excise(value(&mut i))),
            "--depth" => depth = Some(number("--depth", value(&mut i), "an integer")),
            "--nodes" => nodes = Some(number("--nodes", value(&mut i), "an integer")),
            "--in" => {
                let v = value(&mut i);
                match rofl::engine::volumes::first_file(&format!("{v}_")) {
                    Some(f) => within = Some(format!("n{f}")),
                    None => { eprintln!("--in takes a node of the file, as an answer names it (n and 16 hex digits, then _), not {v:?}"); std::process::exit(1) }
                }
            }
            "--state" => state = true,
            "--propose-structures" => propose = true,
            "--structures-min-rows" => min_rows = number("--structures-min-rows", value(&mut i), "a count of rows"),
            _ => files.push(args[i].clone()),
        }
        i += 1;
    }
    Opts { json, implicit, ticks, budget, files, strata, explain, save, space, below, retain, retracts, qs, beside: 0, unsaid: Vec::new(), state, propose, min_rows, depth, nodes, within, summary, out, kept, anew, world_given }
}

/// The walls and files of a world, canonical: what a kept world is kept from.
fn world_words(o: &Opts) -> Vec<String> {
    let mut world: Vec<String> = Vec::new();
    if o.ticks > 0 { world.extend(["--ticks".into(), o.ticks.to_string()]); }
    world.extend(["--budget".into(), o.budget.to_string()]);
    if let Some(n) = o.space { world.extend(["--space".into(), n.to_string()]); }
    if o.strata { world.push("--strata".into()); }
    if o.explain { world.push("--explain".into()); }
    for b in &o.below { world.extend(["--below".into(), crate::kept::absolute(b)]); }
    if let Some(n) = o.retain { world.extend(["--retain".into(), n.to_string()]); }
    for r in &o.retracts { world.extend(["--retract".into(), r.clone()]); }
    world.extend(o.files.iter().map(|f| crate::kept::absolute(f)));
    world
}

/// The last words of a world: its files.
fn files_of<'a>(o: &Opts, world: &'a [String]) -> &'a [String] {
    &world[world.len() - o.files.len()..]
}

/// The record of the kept world at `k`, and whether it was kept by this build.
fn check_kept(k: &str) -> Result<(bool, crate::kept::Record), String> {
    rofl::volume::check_seen(k, crate::kept::seen().as_deref()).and_then(|c| crate::kept::parse(&c.note).map(|r| (c.this_build, r)).ok_or_else(|| format!("{k}: not a world kept by `rofl --kept`")))
}

/// The slot of a question verb's world, when it keeps its world by itself (docs/cli.md).
fn question_slot(o: &Opts, world: &[String]) -> Option<String> {
    // A QUESTION VERB KEEPS ITS WORLD BY ITSELF (docs/cli.md): under a name made of its walls and files, the
    // environment and the engine, opened while nothing else it read has moved, else computed anew and kept over
    // it, said in one line. Never `rofl load`, `rofl serve` or a harness: a gate computes.
    if o.implicit && o.kept.is_none() && o.save.is_none() && !o.files.is_empty() {
        // (a world an earlier run left to be written behind its answer is waited for)
        *rofl::engine::judged::KEPT_IN.lock().unwrap() = crate::kept::seen().map(|d| d.join("judged"));
        crate::kept::slot(world, files_of(o, world)).inspect(|p| crate::kept::wait(p))
    } else {
        None
    }
}

/// A run; `pre` is the kept world's record when the run took its files from it; `implicit`, a question verb's.
fn run(json: bool, args: Vec<String>, mut pre: Option<(bool, crate::kept::Record)>, implicit: bool) {
    let mut o = parse(json, &args, implicit);
    rofl::mesh::SAID_AS_JSON.store(o.json, std::sync::atomic::Ordering::Relaxed);
    // (refused before the world is evaluated: over 3000 files that took a minute to say it)
    if let (true, [Q::Why(l) | Q::WhyAll(l)]) = (implicit, &o.qs[..]) {
        if !rofl::mesh::named_whole(l) {
            fail(json, QUESTION_REFUSED, &format!("{}: it explains one row, and `{}` leaves a variable open. `rofl ask --json '{}'` gives the rows, their values as a why takes them; put one row's in", rofl::mesh::UNGROUND, l.trim(), l.trim()));
        }
    }
    if let (true, None, false, [Q::Ask(l)]) = (implicit, &o.out, sarif(), &o.qs[..]) {
        let beside = crate::mentions::beside(l, &o.files);
        o.unsaid = crate::unsaid::beside(l, &o.files);
        o.beside = beside.len() + o.unsaid.len();
        o.qs.extend(beside.into_iter().chain(o.unsaid.iter().map(|u| u.q.clone())).map(Q::Ask));
    }
    if sarif() && (o.qs.is_empty() || o.qs.iter().any(|q| !matches!(q, Q::Ask(_)))) {
        fail(json, USAGE, "--sarif writes the rows of asks as findings: give it only `ask` questions");
    }
    if o.out.is_some() && (o.qs.is_empty() || o.qs.iter().any(|q| !matches!(q, Q::Ask(_))) || o.json) {
        fail(json, USAGE, "--out F writes the rows of asks as a volume of facts: give it only `ask` questions, and no --json or --sarif");
    }
    let world = world_words(&o);
    if o.anew && o.kept.is_none() { fail(json, USAGE, "--anew computes a kept world anew: name it with --kept F"); }
    let mut opened = None;
    if let Some(k) = &o.kept {
        if o.save.is_some() { fail(json, USAGE, "--kept and --save are two ways to keep a world: give one"); }
        let exists = std::path::Path::new(k).exists();
        if on_mesh(&o) {
            if !o.world_given {
                if !exists { fail(json, USAGE, &format!("{k}: no world is kept there; name the files of the world to keep it")); }
                let r = image_record(k).unwrap_or_else(|e| fail(json, FILE_REFUSED, &(if o.anew { format!("{e}; name the files of the world to compute it anew") } else { e })));
                let mut again = args;
                again.extend(r.args.iter().cloned());
                return run(json, again, None, implicit);
            }
            // (the world evaluated writes its layers beside F: a run stopped is taken up where its last whole layer left it)
            *rofl::mesh::CHECKPOINT.lock().unwrap() = Some(format!("{k}.layers"));
            if exists && !o.anew {
                let img = open_image(&o, &world, k);
                if raise(&o) {
                    eprintln!("{k} is fresh: {}", rows_said(&img));
                    return;
                }
                if ask_image(&o, &img, image_record(k).ok().as_ref()) {
                    let (refused, partial) = answers(&mut Session::fresh(o.budget), &o, false, None);
                    if refused { leave(QUESTION_REFUSED); }
                    if partial { leave(PARTIAL); }
                    return;
                }
                // (a question the rows do not answer evaluates the world again, a why raises it from the state kept; it
                // stays kept as it is)
                KEPT_AS_IS.store(true, std::sync::atomic::Ordering::Relaxed);
                if !o.qs.iter().all(|q| matches!(q, Q::Ask(_))) {
                    *RESUME_FROM.lock().unwrap() = Some((k.clone(), Vec::new()));
                }
            }
        } else if !o.world_given {
            // no files and no walls: the world is the one the kept file was kept from
            if !exists { fail(json, USAGE, &format!("{k}: no world is kept there; name the files of the world to keep it")); }
            let (this_build, r) = check_kept(k).unwrap_or_else(|e| fail(json, FILE_REFUSED, &(if o.anew { format!("{e}; name the files of the world to compute it anew") } else { e })));
            let mut again = args;
            again.extend(r.args.iter().cloned());
            return run(json, again, Some((this_build, r)), implicit);
        }
        if exists && !o.anew && !on_mesh(&o) {
            opened = Some(open_kept(&o, &world, k, pre.take()));
        }
    }
    if o.qs.is_empty() && !json && o.kept.is_none() && o.save.is_none() && !o.propose {
        state_on_mesh(&o);
    }
    // (one world on several processes, `ROFL_NODE`, is mesh's to evaluate, and is not kept)
    let slot = if std::env::var_os("ROFL_NODE").is_some_and(|v| !v.is_empty()) { None } else { question_slot(&o, &world) };
    // (on mesh a verb's world is kept as mesh's rows, or not at all)
    let slot = if on_mesh(&o) && !mesh_keeps(&o, &slot) { None } else { slot };
    let shared = slot.as_ref().and_then(|_| crate::remote::store()).map(|r| r.unwrap_or_else(|e| fail(json, USAGE, &e)));
    if let (Some(st), Some(p)) = (&shared, &slot) {
        if let Err(e) = crate::remote::fetch(st.as_ref(), p) {
            eprintln!("{e}; the world is taken as it is here");
        }
    }
    if let (true, Some(p)) = (mesh_keeps(&o, &slot), &slot) {
        #[cfg(unix)]
        { *crate::kept::MINE.lock().unwrap() = Some(format!("{}.live", image_path(p))); }
        // (a live world says no state: a run that prints it reads the kept rows)
        if !std::path::Path::new(&image_path(p)).exists() {
            *RESUME_FROM.lock().unwrap() = image_beside(p, &world[..world.len() - o.files.len()], files_of(&o, &world));
            // (files come or gone since a world kept beside was left live: that world takes them, and is found here)
            let beside = RESUME_FROM.lock().unwrap().as_ref().map(|(f, _)| f.clone());
            if beside.is_some_and(|f| !o.state && move_live(&o, &f, p)) {
                RESUME_FROM.lock().unwrap().take();
            }
        }
        // (a world whose files were edited since it was kept stays live from now on: the next edit costs the edit, where
        // one taken on from the kept state reads and writes the whole world again; files come or gone, or a world live
        // can not start, are taken on from the kept state)
        let own = || !image_cut(&image_path(p)) && RESUME_FROM.lock().unwrap().as_ref().is_none_or(|(f, took)| *f == image_path(p) && !took.is_empty() && !took.iter().any(|t| t.ends_with(" (gone)")));
        let asks = o.qs.iter().all(|q| matches!(q, Q::Ask(_))) && std::env::var_os("ROFL_MESH_ROWS").is_none();
        // (a relation the kept world holds, asked with its number of arguments, is one the files name: an empty answer says
        // after it why it is)
        let held = || {
            let known = |i: &rofl::mesh::image::Image, q: &str| {
                let name = q.split(['(', '[']).next().unwrap_or(q).trim();
                i.holds(name) && q.find('(').and_then(|at| crate::cannot::count(&q[at..])).is_some_and(|n| i.takes(name, n))
            };
            let from = RESUME_FROM.lock().unwrap().as_ref().map(|r| r.0.clone());
            from.and_then(|f| rofl::mesh::image::read(&f).ok()).is_some_and(|i| to_read(&o)[1..].iter().all(|q| known(&i, q)))
        };
        // (nor one kept without its state for an unknown no change says again, which it would evaluate whole and then decline)
        let unknowns = || rofl::mesh::image::read(&image_path(p)).is_ok_and(|i| i.state().is_none_or(<[u64]>::is_empty) && i.whole_for(&[]).is_ok() && rofl::mesh::ask::unknowns(&i.rows_for(&[])));
        // (nor one whose rules read the cells of its aggregates, where it can not say them again)
        let cells = || rofl::mesh::image::read(&image_path(p)).is_ok_and(|i| i.reads_cells() && !i.apart);
        let seen = crate::kept::written(&image_path(p));
        let live = || asks && !o.state && from_live(&o, p, false);
        let ready = || live() || from_image(&o, p) || !held() && refuse_unknown(&o) || (seen.is_some() && asks && !o.state && own() && !unknowns() && !cells() && from_live(&o, p, true));
        // (what another run of this world is evaluating is waited for and answered from, not evaluated beside it)
        if ready() || { rows_first(&o, &args, p); crate::kept::turn(&image_path(p), seen) } && { RESUME_FROM.lock().unwrap().take(); live() || from_image(&o, p) } {
            let mut s = Session::fresh(o.budget);
            s.eval.scans = kept_scans(&image_path(p));
            if o.state { print_state(&o, &mut s, false); }
            let (refused, partial) = answers(&mut s, &o, false, None);
            if refused { leave(QUESTION_REFUSED); }
            if partial { leave(PARTIAL); }
            drop(s);
            said_peak();
            say_near(&o);
            return;
        }
    } else {
        refuse_unknown(&o);
    }
    let found = if mesh_keeps(&o, &slot) { Slot { opened: None, cut: None, stale: None } } else { open_slot(&o, &world, &slot) };
    let mut opened = opened.or(found.opened);
    let mut by_delta = None;
    if let Some(stale) = found.stale {
        if let Some((t, d)) = take_by_delta(&o, &world, stale) {
            opened = Some(t);
            by_delta = Some(d);
        }
    }
    // a kept world that asked a cone answers no question that needs every rule: it is evaluated anew
    let opened = opened.and_then(|mut k| (!(o.implicit && question_rels(&o).is_none() && !asked(&mut k).is_empty())).then_some(k));
    let from_disk = opened.is_some();
    let mut s = opened.unwrap_or_else(|| Session::fresh(o.budget));
    set_walls(&o, &mut s);
    let grew = from_disk && grow_cone(&o, &mut s);
    match (&by_delta, &slot) {
        (Some(d), Some(p)) => keep_taken(&o, &world, &mut s, p, d),
        (None, Some(p)) if grew && o.kept.is_none() => keep_grown(&mut s, p),
        _ => {}
    }
    if !from_disk { build_world(&o, &world, &mut s, &slot); }
    if let (Some(st), Some(p)) = (&shared, &slot) {
        if let Err(e) = crate::remote::push(st.as_ref(), p) {
            eprintln!("{e}; the world is kept here only");
        }
    }
    if let Some(f) = &o.save {
        std::fs::write(f, s.save()).unwrap_or_else(|e| fail(json, USAGE, &format!("{f}: {e}")));
    }
    if o.propose { propose_report(&mut s, o.min_rows); return; }
    let said_state = (o.qs.is_empty() && !raise(&o)) || o.state;
    if !from_disk && said_state { eprintln!("cost: {} steps, {} rows at peak", rofl::session::STEPS.load(std::sync::atomic::Ordering::Relaxed), s.eval.peak_rows); }
    let cut = s.eval.store.partial_eval;
    if said_state {
        if cut { eprintln!("[partial: {}]", cut_why(&s)); }
        print_state(&o, &mut s, cut);
    }
    let (refused, partial) = answers(&mut s, &o, cut, o.kept.clone().or(slot).filter(|_| from_disk));
    // (a refused question asked no rule: a world kept without them would be raised whole for the next one)
    if refused { leave(QUESTION_REFUSED); }
    keep_image();
    if partial && !o.qs.is_empty() { leave(PARTIAL); }
    if cut && raise(&o) {
        eprintln!("[partial: {}]", cut_why(&s));
        leave(PARTIAL);
    }
    drop(s);
    said_peak();
    say_near(&o);
}

/// What each phase of the run took and held (`rofl::phase`), where it is worth a line.
fn said_peak() {
    if let Some(t) = rofl::phase::said() { eprintln!("{t}"); }
}

/// The run ends with `code`, its phases said.
fn leave(code: i32) -> ! {
    said_peak();
    std::process::exit(code)
}

/// The kept world `k`, opened when its files and walls are this run's and nothing it was kept from has moved; else refused.
fn open_kept(o: &Opts, world: &[String], k: &str, pre: Option<(bool, crate::kept::Record)>) -> Session {
    let json = o.json;
    let (this_build, r) = pre.map_or_else(|| check_kept(k), Ok).unwrap_or_else(|e| fail(json, FILE_REFUSED, &e));
    if rofl::brk!("kept_stale_args" => false; r.args != world) {
        fail(json, FILE_REFUSED, &format!("{k} is stale: it was kept from `{}`, and this run names `{}`; run again with --anew to compute it anew", said(&r.args), said(world)));
    }
    if let Some(m) = crate::kept::moved(&r, this_build) {
        fail(json, FILE_REFUSED, &format!("{k} is stale: {m}; run again with --anew to compute it anew"));
    }
    Session::open_volume(k, o.budget).unwrap_or_else(|e| fail(json, FILE_REFUSED, &format!("{k} is damaged: {e}")))
}

/// The slot of a question verb's world, opened while it is still this one; else the stale one, or the one that stopped
/// at the disk wall.
fn open_slot(o: &Opts, world: &[String], slot: &Option<String>) -> Slot {
    let mut found = Slot { opened: None, cut: None, stale: None };
    if let Some(p) = slot.as_ref().filter(|p| std::path::Path::new(p).exists()) {
        let checked = rofl::volume::check_seen(p, crate::kept::seen().as_deref()).and_then(|c| crate::kept::parse(&c.note).map(|r| (c.this_build, r, c.note)).ok_or_else(|| format!("{p}: not a kept world")));
        match checked.map(|(b, r, n)| (crate::kept::moved(&r, b), r, n)) {
            Ok((None, r, note)) => match Session::open_volume(p, o.budget) {
                Ok(s) => {
                    crate::kept::touch(p);
                    found.opened = Some(s);
                    found.cut = r.cut.map(|c| (c, note, r));
                }
                Err(e) => eprintln!("{p} is damaged: {e}; computed anew"),
            },
            Ok((Some(m), _, _)) if crate::kept::missing(&m) => eprintln!("the kept world {p} is stale: {m}"),
            Ok((Some(m), r, _)) if r.cut.is_some() => eprintln!("the kept world {p} is stale: {m}; computed anew, not by delta: it stopped at the disk cap"),
            Ok((Some(m), r, _)) => found.stale = Some((p.clone(), r, m)),
            Err(e) => eprintln!("{e}; computed anew"),
        }
    } else if let Some(p) = slot {
        found.stale = crate::delta::base_beside(p, &world[..world.len() - o.files.len()], files_of(o, world)).filter(|(_, r)| r.cut.is_none()).map(|(q, r)| (q, r, OTHERS.into()));
    }
    found
}

const OTHERS: &str = "the files named are others";

/// A stale kept world taken by delta (delta.rs): the files that changed, came or went, and nothing else. When that cannot
/// be done it is said on stderr, and the world is computed anew.
fn take_by_delta(o: &Opts, world: &[String], stale: (String, crate::kept::Record, String)) -> Option<(Session, Taken)> {
    let (q, r, m) = stale;
    let t0 = std::time::Instant::now();
    let opened_q = rofl::volume::check_seen(&q, crate::kept::seen().as_deref()).map_err(|e| e.to_string()).and_then(|_| Session::open_volume(&q, o.budget));
    let done = opened_q.and_then(|mut t| {
        set_walls(o, &mut t);
        crate::delta::apply(&mut t, &r, files_of(o, world)).map(|d| (t, d))
    });
    match done {
        Ok((t, d)) => {
            let said = format!("the kept world took {} by delta: {}{} ({} facts out, {} overdeleted or derived again; opened and taken in {} ms", if d.took.len() == 1 { "1 file".to_string() } else { format!("{} files", d.took.len()) }, d.took.join(", "), if d.rules_out == 0 { String::new() } else { format!(", {} rule{} out", d.rules_out, if d.rules_out == 1 { "" } else { "s" }) }, d.out, d.touched, t0.elapsed().as_millis());
            Some((t, Taken { said, units: d.units, scans: d.scans, from: q }))
        }
        Err(why) => {
            if m == OTHERS { eprintln!("no kept world for these files (the nearest, {q}, was kept from others: {why}); computed anew"); }
            else { eprintln!("the kept world {q} is stale: {m}; computed anew, not by delta: {why}"); }
            None
        }
    }
}

/// A world taken by delta is kept again over the one it went on from, which goes unless something else keeps it.
fn keep_taken(o: &Opts, world: &[String], s: &mut Session, p: &str, t: &Taken) {
    let files_now = files_of(o, world);
    let note = match crate::kept::record(world, files_now, &t.units, files_now, &t.scans, None) {
        Ok(note) => note,
        Err(e) => return eprintln!("the world is not kept: {e}"),
    };
    let behind = crate::kept::behind(p, crate::kept::tables(s), || {
        // the world it went on from: gone once this one is kept, unless this one is kept over it
        let mut gone = t.from != p;
        let t1 = std::time::Instant::now();
        match crate::kept::keep_capped_over(s, p, &note, true) {
            Ok((n, over)) => {
                gone &= !over || s.kept.files.iter().all(|b| b.path != t.from);
                eprintln!("{}, kept again in {} ms, {n} bytes written{})", t.said, t1.elapsed().as_millis(), if over { " over the world it was kept from" } else { "" });
            }
            Err(e) => eprintln!("{}); the world is not kept: {e}", t.said),
        }
        if gone { crate::kept::remove_unless_under(&t.from); }
    });
    if behind { eprintln!("{}; kept again behind the answer)", t.said); }
}


/// The walls every world of a run is evaluated under.
fn set_walls(o: &Opts, s: &mut Session) {
    s.eval.cost.on_hot = Some(|t| eprintln!("hot: {t}"));
    if o.strata { s.eval.mode = rofl::engine::Mode::Strata; }
    if let Some(n) = o.space { s.eval.space = n; }
    s.eval.retain_ticks = o.retain;
}

/// The world of a run that did not open one from disk: its files, its world below, and what it evaluates, then kept.
fn build_world(o: &Opts, world: &[String], s: &mut Session, slot: &Option<String>) {
    let sources = load_sources(o, true);
    // what each file brought is read now, and the texts dropped before the evaluation, not held through it
    // a world mesh evaluates is loaded once, by mesh, but where the old store keeps it as a volume: its files' facts
    let loads = !on_mesh(o) || (o.kept.is_none() && slot.is_some() && !mesh_keeps(o, slot));
    let units = if loads {
        let loaded = load_files(o, s, &sources);
        (o.kept.is_some() || slot.is_some()).then(|| units_of(loaded))
    } else {
        // (a file it cannot read is refused here, as reading it would; mesh reads it, mapped)
        for (f, _) in sources.iter().filter(|x| x.1.is_none()) {
            let opened = std::fs::File::open(f).and_then(|h| h.metadata());
            if let Err(e) = opened.and_then(|m| if m.is_dir() { Err(std::io::Error::from_raw_os_error(21)) } else { Ok(()) }) {
                fail(o.json, USAGE, &format!("{f}: {e}"));
            }
        }
        None
    };
    let disk = if loads {
        load_below(o, s, &sources);
        let disk = disk_wall(o, s, slot);
        if let Some(rels) = question_rels(o) {
            if let Err(e) = s.assert(&asks_text(&rels)) { fail(o.json, USAGE, &e); }
        }
        disk
    } else { None };
    match mesh_world(o, slot) {
        Some(m) => *s = m,
        None => evaluate_world(o, s),
    }
    said_columns_moved();
    said_unknown(o, s);
    for d in &s.eval.diags { eprintln!("diag: {d}"); }
    let read: Vec<String> = sources.iter().map(|(f, _)| f.clone()).chain(o.below.iter().cloned()).collect();
    // (a world a wall cut is not kept: its record, what each scan brought, is not read for nothing)
    let (cut, partly) = rofl::mesh::HANDED_ROWS.lock().unwrap().as_ref().map_or((on_mesh(o) && rofl::mesh::keep_due().is_none(), false), |i| (i.cut, i.cut));
    if let (Some(k), true) = (&o.kept, on_mesh(o)) {
        if KEPT_AS_IS.load(std::sync::atomic::Ordering::Relaxed) { return; }
        if cut {
            *IMAGE_DUE.lock().unwrap() = Some((k.clone(), String::new(), true));
            return;
        }
        let note = crate::kept::record(world, files_of(o, world), &[], &read, &scans_read(s), None).unwrap_or_else(|e| fail(o.json, FILE_REFUSED, &format!("{k} is not kept: {e}")));
        *IMAGE_DUE.lock().unwrap() = Some((k.clone(), note, true));
        return;
    }
    if let (true, Some(p)) = (mesh_keeps(o, slot), slot) {
        if RAISED.load(std::sync::atomic::Ordering::Relaxed) {
            crate::kept::touch(&image_path(p));
            s.eval.scans = kept_scans(&image_path(p));
            // (its cone widened by the question's rules, it is kept again: the next such question walks it in place)
            let note = WIDENED.load(std::sync::atomic::Ordering::Relaxed).then(|| rofl::mesh::image::note(&image_path(p)).ok()).flatten();
            *IMAGE_DUE.lock().unwrap() = note.map(|n| (image_path(p), n, false));
            return;
        }
        if cut && !partly { return; }
        match crate::kept::record(world, files_of(o, world), &[], &read, &scans_read(s), partly.then_some(0)) {
            Ok(note) => *IMAGE_DUE.lock().unwrap() = Some((image_path(p), note, false)),
            Err(e) => eprintln!("the world is not kept: {e}"),
        }
        return;
    }
    keep_loaded(o, world, s, units, &read, slot, disk);
}

/// The world kept as mesh's rows, where this run evaluated one to keep so: behind the answer, where no one named it.
fn keep_image() {
    let Some((p, note, named)) = IMAGE_DUE.lock().unwrap().take() else { return };
    match rofl::mesh::keep_due() {
        Some(bytes) if !named => { crate::kept::behind(&p, bytes, || write_image(p.clone(), note, named)); }
        _ => write_image(p, note, named),
    }
}

fn write_image(p: String, note: String, named: bool) {
    rofl::phase::enter(rofl::phase::Phase::Keep);
    rofl::mesh::made_ready();
    let Some(mut img) = rofl::mesh::HANDED_ROWS.lock().unwrap().take().filter(|i| !(named && i.cut)) else {
        if named { eprintln!("{p} is not kept: the evaluation stopped at a wall, its answers partial"); }
        return;
    };
    img.note = note;
    let state = rofl::mesh::HANDED_RESUME.lock().unwrap().take().and_then(Result::ok).unwrap_or_default();
    // (the cache's cap holds the file as written, its values beside its rows; a world kept where it is named is not
    // the cache's)
    let words = img.rows().iter().map(|r| r.rows.len()).sum::<usize>() + state.words() + img.files().len();
    match crate::kept::keep_words(&p, words, !named, |f| rofl::mesh::image::write(f, &img, state)) {
        Ok(n) if named => eprintln!("kept {p}: {}, {n} bytes", rows_said(&img)),
        Ok(_) if img.cut => eprintln!("what it had whole is kept: a question of this world asked with more time goes on from there"),
        Ok(_) => {}
        Err(e) => eprintln!("the world is not kept: {e}"),
    }
}

/// A run that raises a world kept at F and asks nothing of it: it says what F holds, never the state (`--state`).
fn raise(o: &Opts) -> bool {
    o.qs.is_empty() && o.kept.is_some() && !o.state && !o.propose
}

/// What a kept world holds, said in a line: its relations and their rows, the kernel's own left out.
fn rows_said(img: &rofl::mesh::image::Image) -> String {
    let own: Vec<_> = img.own().into_iter().filter(|r| r.n > 0).collect();
    format!("{} relations, {} rows", own.len(), own.iter().map(|r| r.n).sum::<usize>())
}

/// The record of the world kept as mesh's rows at `k`, or why it is refused.
fn image_record(k: &str) -> Result<crate::kept::Record, String> {
    let note = rofl::mesh::image::note(k).map_err(|e| format!("{k}: {e}"))?;
    crate::kept::parse(&note).ok_or_else(|| format!("{k}: not a world kept by `rofl --kept`"))
}

/// The world kept as mesh's rows at `k`, read when its files and walls are this run's and nothing it was kept from
/// has moved; else refused.
fn open_image(o: &Opts, world: &[String], k: &str) -> rofl::mesh::image::Image {
    let json = o.json;
    let r = image_record(k).unwrap_or_else(|e| fail(json, FILE_REFUSED, &e));
    if rofl::brk!("kept_stale_args" => false; r.args != world) {
        fail(json, FILE_REFUSED, &format!("{k} is stale: it was kept from `{}`, and this run names `{}`; run again with --anew to compute it anew", said(&r.args), said(world)));
    }
    if let Some(m) = crate::kept::moved(&r, true) {
        fail(json, FILE_REFUSED, &format!("{k} is stale: {m}; run again with --anew to compute it anew"));
    }
    let asked = to_read(o);
    rofl::mesh::image::read(k).and_then(|i| if o.qs.is_empty() { i.whole_of(|_| true) } else { i.whole_for(&asked) }.map(|_| i)).unwrap_or_else(|e| fail(json, FILE_REFUSED, &format!("{k} is damaged: {e}")))
}

/// What the questions ask, and whether a scan failed.
fn to_read(o: &Opts) -> Vec<&str> {
    std::iter::once(SCAN_FAILED).chain(o.qs.iter().map(|q| match q { Q::Ask(l) => l.as_str(), _ => "" })).collect()
}

/// The questions answered from the rows of a kept world, where each is one they answer.
/// `scan_failed` is answered from the record where the image does not hold it (a sealed world lets go of what no rule
/// reads): no row where no scan of the record failed.
fn ask_image(o: &Opts, img: &rofl::mesh::image::Image, record: Option<&crate::kept::Record>) -> bool {
    // (a world kept under a question's cone holds that cone alone: its state is not the world's)
    if o.qs.is_empty() || !o.qs.iter().all(|q| matches!(q, Q::Ask(_))) || o.state && img.coned {
        return false;
    }
    let asked = to_read(o);
    let rels = if o.state { img.rows() } else { img.rows_for(&asked) };
    if let Some(f) = &o.out {
        // (a relation another question's cone left out, or cut to what its rules read, is evaluated for this one)
        let names: Vec<String> = asked.iter().skip(1).flat_map(|l| heads_of(l)).collect();
        let of = |m: &str| rels.iter().filter(|r| r.name.split('[').next() == Some(m)).collect::<Vec<_>>();
        if img.coned && names.iter().any(|m| of(m).is_empty() || of(m).iter().any(|r| r.outside)) {
            return false;
        }
        *VOLUME_WRITTEN.lock().unwrap() = Some(volume_to(o, f, &rels));
        return true;
    }
    if o.state {
        let all: Vec<(&str, usize, usize, &[u64])> = rels.iter().map(|r| (r.name, r.arity, r.n, r.rows)).collect();
        *rofl::mesh::HANDED_STATE.lock().unwrap() = Some(rofl::mesh::state_text(&all));
    }
    let mut told = Vec::new();
    for l in std::iter::once(SCAN_FAILED).chain(o.qs.iter().map(|q| match q { Q::Ask(l) => l.as_str(), _ => "" })) {
        // (under a cone the rows hold `scan_failed` only where a scan failed: every run asks it, `--asked`)
        let none_failed = record.is_some_and(|r| r.scans.iter().all(|sc| !sc.failed));
        let a = rofl::mesh::ask::answer(&rels, img.coned, false, l).or_else(|| (l == SCAN_FAILED && (img.coned || none_failed)).then(|| rofl::mesh::ask::empty(l)).flatten());
        // (a name the world has nowhere, in its cone or out, holds no row: `cannot` says so)
        let name = l.split(['(', '[']).next().unwrap_or(l).trim();
        let a = a.or_else(|| (l != SCAN_FAILED && !img.knows(name) && !rofl::reflect::kernel_name(name) && !name.starts_with('$')).then(|| rofl::mesh::ask::empty(l)).flatten());
        let Some(a) = a else { return false };
        let at = rofl::mesh::ask::places(&rels, &a, l);
        told.push((l.to_string(), a, at));
    }
    *rofl::mesh::HANDED_ASK.lock().unwrap() = told;
    true
}

/// A kept world raised from its state as it was kept, nothing taken on: it is not written again.
static RAISED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The world raised took in rules the kept one was kept without: it is kept again.
static WIDENED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A kept world opened that the questions of this run evaluate again: it stays as it was kept.
static KEPT_AS_IS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A world whose columns mesh put on disk at the memory wall, said on stderr.
/// The rules a builtin or an arithmetic failed in: what they would conclude there is unknown.
fn said_unknown(o: &Opts, s: &mut Session) {
    if o.qs.is_empty() || rofl::mesh::RULE_HOLED.lock().unwrap().is_empty() { return; }
    let texts: Vec<(String, String)> = load_sources(o, false).into_iter().filter_map(|(f, t)| t.or_else(|| (!rofl::mesh::facts_alone(&f)).then(|| std::fs::read_to_string(&f).ok()).flatten()).map(|t| (f, t))).collect();
    let (holed, more) = holed_rules(&texts, s);
    for h in holed { eprintln!("unknown: {h}; what the rule concludes there is not known"); }
    if more > 0 { eprintln!("unknown: and {more} rules more (`rofl explain` names them)"); }
}

fn said_columns_moved() {
    let moved = rofl::engine::LARGE_MOVED.swap(0, std::sync::atomic::Ordering::Relaxed);
    if moved > 0 {
        eprintln!("the world met the memory wall, put its columns on disk ({}) and went on; from there on every column lies on disk, its pages read where they are needed", gb(moved as i64));
    }
}

/// A file of a world kept by volumes (`<slot>.q<sum>.vol`): no world of its own to take by delta.
pub fn is_volume_of_set(p: &std::path::Path) -> bool {
    p.file_name().and_then(|n| n.to_str()).and_then(|n| n.split_once(".q")).is_some_and(|(_, r)| r.len() > 17 && r.as_bytes()[16] == b'.' && r[..16].bytes().all(|c| c.is_ascii_hexdigit()))
}

/// The relations a question verb's questions name, which its world asks (docs/demand-cones.md) as a notebook asks
/// its lines': none for a run that needs every rule (an excise, the state, ticks, retractions, explanations, a stratum table).
fn question_rels(o: &Opts) -> Option<Vec<String>> {
    if !(o.implicit || (o.kept.is_none() && o.out.is_none())) || o.qs.is_empty() || o.state || o.ticks != 0 || !o.retracts.is_empty() || o.explain || o.strata { return None; }
    // and what the session reads after each evaluation: the scans and the adapters' wants it is asked for
    let mut rels: Vec<String> = ["scan_request", "want_of", "permit"].map(String::from).to_vec();
    for q in &o.qs {
        match q {
            Q::Ask(l) | Q::Why(l) | Q::WhyAll(l) | Q::Whynot(l) | Q::WhynotAll(l) => rels.extend(heads(l).into_iter().map(|(n, b)| b.map_or(n.clone(), |b| format!("{n}[{b}]")))),
            Q::Excise(_) => return None,
        }
    }
    if rels.len() == 3 { return None; }
    if o.implicit && o.kept.is_none() { rels.extend(crate::unsaid::often(&rels, &o.files)); }
    rels.sort();
    rels.dedup();
    Some(rels)
}

/// The relation names of a question's literals: each name outside parentheses that a `(` or `[` follows.
fn heads_of(l: &str) -> Vec<String> {
    heads(l).into_iter().map(|x| x.0).collect()
}

/// The same, each with the book it is asked in, where that is named.
fn heads(l: &str) -> Vec<(String, Option<String>)> {
    let (b, mut out, mut depth, mut i) = (l.as_bytes(), Vec::new(), 0i32, 0);
    while i < b.len() {
        match b[i] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'"' => { i += 1; while i < b.len() && b[i] != b'"' { if b[i] == b'\\' { i += 1; } i += 1; } }
            c if depth == 0 && c.is_ascii_lowercase() && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'$')) => {
                let at = i;
                while i + 1 < b.len() && (b[i + 1].is_ascii_alphanumeric() || b[i + 1] == b'_') { i += 1; }
                let book = l[i + 1..].strip_prefix('[').and_then(|r| r.split_once(']')).map(|(k, _)| k.trim())
                    .filter(|k| k.starts_with(|c: char| c.is_ascii_lowercase()) && k.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'));
                if matches!(b.get(i + 1), Some(b'(' | b'[')) { out.push((l[at..=i].to_string(), book.map(str::to_string))); }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

fn asks_text(rels: &[String]) -> String {
    let mut names: Vec<&str> = rels.iter().map(|r| r.split('[').next().unwrap_or(r)).collect();
    names.dedup();
    names.iter().map(|r| format!("asks({r}).\n")).collect()
}

/// The relations a world asks.
fn asked(s: &mut Session) -> Vec<String> {
    let e = &mut s.eval;
    e.store.rel_all(&e.h, e.v.asks).into_iter().filter_map(|f| e.store.args(f).first().and_then(|t| t.as_atom()).map(|a| e.h.name(a).to_string())).collect()
}

/// A kept world asked for less than the question needs grows its cone over what it holds, by delta; one that asks
/// nothing holds every rule already.
/// The cone of a kept world grown to the question's relations by delta; whether it grew.
fn grow_cone(o: &Opts, s: &mut Session) -> bool {
    let Some(rels) = question_rels(o) else { return false };
    let had = asked(s);
    let more: Vec<String> = rels.into_iter().filter(|r| !had.iter().any(|h| Some(h.as_str()) == r.split('[').next())).collect();
    if had.is_empty() || more.is_empty() { return false; }
    let asks = asks_text(&more);
    if let Err(e) = s.assert_delta(&asks) { fail(o.json, USAGE, &e); }
    if s.eval.store.dirty {
        if let Err(e) = s.evaluate() { refuse(s, o.json, rofl::describe(&e)); }
    }
    true
}

/// A kept world whose cone grew is kept again over itself, behind the answer: the next question asks the cone grown.
fn keep_grown(s: &mut Session, p: &str) {
    let Ok(note) = rofl::volume::note(p) else { return };
    crate::kept::behind(p, crate::kept::tables(s), || {
        if let Err(e) = crate::kept::keep_capped_over(s, p, &note, true) {
            eprintln!("the world whose cone grew is not kept: {e}");
        }
    });
}

/// The sources of the files named: a `.rofl.md` world is read into its rules, after the worlds it reads, and what was
/// not read of it is said on stderr where `say`.
fn load_sources(o: &Opts, say: bool) -> Vec<(String, Option<String>)> {
    // a world written as Markdown is read into rules here, after the worlds it reads; a plain `.md` is a document
    let mut sources: Vec<(String, Option<String>)> = Vec::new();
    for f in &o.files {
        if f.ends_with(".rofl.md") {
            for w in rofl::md::world_files(std::path::Path::new(f)).unwrap_or_else(|e| fail(o.json, USAGE, &e)) {
                match w {
                    rofl::md::Source::File(p) => sources.push((p.display().to_string(), None)),
                    rofl::md::Source::Md(p) => {
                        let r = rofl::md::read_world(&p).unwrap_or_else(|e| fail(o.json, USAGE, &e));
                        if let Some(u) = rofl::md::unread(&r.report).filter(|_| say) { eprintln!("{}: {u}", p.display()); }
                        sources.push((p.display().to_string(), Some(r.rofl)));
                    }
                }
            }
        } else if f.ends_with(".md") {
            fail(o.json, FILE_REFUSED, &format!("{f} is a document, not a world: executable Markdown ends in .rofl.md"));
        } else { sources.push((f.clone(), None)); }
    }
    sources
}

/// Each source loaded into the world, refused with its diagnostics; returned with its text, for what it asserts.
fn load_files(o: &Opts, s: &mut Session, sources: &[(String, Option<String>)]) -> Vec<(String, String, rofl::program::Loaded)> {
    let loaded: Vec<(String, String)> = sources.iter().map(|(f, text)| (f.clone(), text.clone().unwrap_or_else(|| read(o.json, f)))).collect();
    let texts: Vec<&str> = loaded.iter().map(|(_, t)| t.as_str()).collect();
    let read = s.load_each(&texts, None).unwrap_or_else(|(i, d)| fail(o.json, FILE_REFUSED, &format!("{} refused:\n  {}", loaded[i].0, rofl::session::few(&d, "\n  "))));
    loaded.into_iter().zip(read).map(|((f, t), r)| (f, t, r)).collect()
}

/// The world below (`--below`), built and evaluated under the run's walls, and fed to this one before it evaluates.
fn load_below(o: &Opts, s: &mut Session, sources: &[(String, Option<String>)]) {
    if o.below.is_empty() { return; }
    // the walls are the run's: the world below is built under them too
    let mut b = Session::fresh(o.budget);
    if o.strata { b.eval.mode = rofl::engine::Mode::Strata; }
    if let Some(n) = o.space { b.eval.space = n; }
    let files: Vec<&String> = sources.iter().take(1).map(|x| &x.0).chain(o.below.iter()).collect();
    let texts: Vec<String> = files.iter().map(|f| read(o.json, f)).collect();
    if let Err((i, d)) = b.load_all(&texts.iter().map(String::as_str).collect::<Vec<_>>(), None) {
        fail(o.json, FILE_REFUSED, &format!("below: {} refused:\n  {}", files[i], rofl::session::few(&d, "\n  ")));
    }
    if let Err(e) = b.evaluate() { refuse(&mut b, o.json, format!("below: {}", rofl::describe(&e))); }
    if let Err(e) = s.feed_below(&mut b) { fail(o.json, WORLD_REFUSED, &format!("below: {e}")); }
}

/// The disk wall: a question verb's world stops where its volume would pass what the cache gives it, when what it is
/// given already fits; a world that ticks, retracts or explains is evaluated whole as before.
fn disk_wall(o: &Opts, s: &mut Session, slot: &Option<String>) -> Option<u64> {
    let disk = slot.as_ref().filter(|_| o.ticks == 0 && o.retracts.is_empty() && !o.explain && o.below.is_empty())
        .and_then(|p| crate::kept::most(p).ok()).filter(|m| wall(*m) > s.eval.disk_bytes());
    if let Some(m) = disk { s.eval.disk = wall(m); }
    disk
}

/// The run of mesh over the world the flags describe, `as_what` it is to do with it; and the clock it was given, in
/// milliseconds. Every verb takes the world's flags from here, so that none is dropped by one of them.
fn world_args(o: &Opts, as_what: &[&str]) -> (Vec<String>, u64) {
    let mut args = vec!["-w".to_string(), workers(o), "--world".to_string()];
    args.extend(as_what.iter().map(|x| x.to_string()));
    if o.strata { args.push("--strata".into()); }
    if let Some(n) = o.space { args.extend(["--space".into(), n.to_string()]); }
    if o.budget != 200_000_000 { args.extend(["--budget".into(), o.budget.to_string()]); }
    let clock = rofl::mesh::CLOCK.swap(0, std::sync::atomic::Ordering::Relaxed);
    if clock > 0 { args.extend(["--budget".into(), format!("{}s", clock.div_ceil(1000))]); }
    if o.ticks != 0 { args.extend(["--ticks".into(), o.ticks.to_string()]); }
    if let Some(n) = o.retain { args.extend(["--retain".into(), n.to_string()]); }
    for r in &o.retracts { args.extend(["--retract".into(), r.clone()]); }
    for b in &o.below { args.extend(["--below".into(), b.clone()]); }
    (args, clock)
}

/// The world evaluated, retracted and explained as the flags ask; with `--ticks`, its ticks run instead.
/// The world evaluated on mesh, its facts and derivations held by the session the questions are answered from and
/// the world kept in; `None` for what the old engine still evaluates (ticks, retractions, explanations, a world
/// below, a snapshot saved, a world mesh evaluates again in a child).
/// The state of the world, as mesh prints it: its facts, a line each (owner, 2026-12-06: no supports, no
/// derivations), with the ticks, retractions and worlds below mesh evaluates. Never returns.
fn state_on_mesh(o: &Opts) -> ! {
    let (mut args, _) = world_args(o, &["--state"]);
    if o.explain { args.push("--explain".into()); }
    args.extend(o.files.iter().cloned());
    rofl::mesh::main(args);
    leave(0)
}

/// Whether mesh evaluates the world of this run.
/// The workers mesh evaluates a world on: one where the run names a budget below the default, which is there to cut
/// it, so that the rows it stops with are the same each run (on several, the place a budget stops depends on how the
/// workers raced to it); a budget above the default is a ceiling, and the world takes every worker.
fn workers(o: &Opts) -> String {
    if o.budget < 200_000_000 { return "1".into(); }
    rofl::engine::cores().to_string()
}

fn on_mesh(o: &Opts) -> bool {
    !(o.explain || o.save.is_some())
}

/// Whether the world of a question verb is kept as mesh's rows (mesh/image.rs): its questions are ones mesh answers.
fn mesh_keeps(o: &Opts, slot: &Option<String>) -> bool {
    on_mesh(o) && slot.is_some() && o.kept.is_none() && !o.qs.is_empty() && o.qs.iter().all(|q| matches!(q, Q::Ask(_) | Q::Why(_) | Q::WhyAll(_)) || matches!(q, Q::Whynot(_) | Q::WhynotAll(_)) && walked(o))
}

/// Whether the world kept at `p` is one a wall stopped: it answers nothing, and gives its whole layers to the next run.
fn image_cut(p: &str) -> bool {
    rofl::mesh::image::note(p).ok().and_then(|n| crate::kept::parse(&n)).is_some_and(|r| r.cut.is_some())
}

/// Where the world of a slot is kept as mesh's rows.
fn image_path(slot: &str) -> String {
    format!("{}.mesh", slot.strip_suffix(".vol").unwrap_or(slot))
}

/// The questions answered from the world kept as mesh's rows, where it is this run's world and mesh answers each of
/// them from its rows; false where the world is to be evaluated.
fn from_image(o: &Opts, slot: &str) -> bool {
    let p = image_path(slot);
    let note = match rofl::mesh::image::note(&p) {
        Ok(n) => n,
        Err(e) => {
            if std::path::Path::new(&p).exists() {
                eprintln!("{p} is not read, {e}: computed anew");
            }
            return false;
        }
    };
    if image_cut(&p) {
        return false;
    }
    match crate::kept::parse(&note).map(|r| crate::kept::moved(&r, true)) {
        Some(None) => {}
        Some(Some(m)) => {
            // only files edited: the world is taken on from its state by delta, and kept again
            match crate::kept::parse(&note).and_then(|r| crate::kept::changed(&r, |_| true)) {
                Some(files) if !files.is_empty() => *RESUME_FROM.lock().unwrap() = Some((p, files)),
                _ => eprintln!("the kept world {p} is stale: {m}"),
            }
            return false;
        }
        None => return false,
    }
    if !o.qs.iter().all(|q| matches!(q, Q::Ask(_))) {
        // (a why walks the derivations: the world is raised from the state kept, and nothing evaluated again)
        *RESUME_FROM.lock().unwrap() = Some((p, Vec::new()));
        return false;
    }
    let asked = to_read(o);
    let img = match rofl::mesh::image::read(&p).and_then(|i| i.whole_for(&asked).map(|_| i)) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{p} is damaged: {e}; computed anew");
            return false;
        }
    };
    if !ask_image(o, &img, crate::kept::parse(&note).as_ref()) {
        // (a relation it holds and its rows do not answer is solved over the world raised from its state; one its cone
        // left out is a live world's)
        if asked[1..].iter().all(|q| img.holds(q.split(['(', '[']).next().unwrap_or(q).trim())) {
            *RESUME_FROM.lock().unwrap() = Some((p, Vec::new()));
        }
        return false;
    }
    crate::kept::touch(&p);
    for s in crate::kept::parse(&note).into_iter().flat_map(|r| r.scans) {
        rofl::session::say_refused(&s.path, &s.refused);
    }
    let size = std::fs::metadata(&p).map_or(String::new(), |m| format!(", {:.1} MB", m.len() as f64 / 1e6));
    eprintln!("answered from the kept world {p}{size}: nothing evaluated");
    true
}

/// A why over a kept world of rows alone whose files changed since, or that left out what it asks: a run of its own
/// takes the world on as an ask does, keeping its rows, and the proof is then sought over them in place (evaluated for the why, the world would keep every
/// derivation, and could take nothing of the one kept without them).
fn rows_first(o: &Opts, args: &[String], slot: &str) {
    let Some((from, took)) = RESUME_FROM.lock().unwrap().clone() else { return };
    let explained = |q: &Q| if let Q::Why(l) | Q::WhyAll(l) | Q::Whynot(l) | Q::WhynotAll(l) = q { l.split(['(', '[']).next().map(|n| n.trim().to_string()) } else { None };
    let rows = || rofl::mesh::image::read(&from).is_ok_and(|i| i.rows_alone() && (!took.is_empty() || o.qs.iter().filter_map(explained).any(|n| !i.holds(&n))));
    if o.state || o.out.is_some() || o.qs.iter().all(|q| matches!(q, Q::Ask(_))) || image_cut(&from) || !rows() {
        return;
    }
    let mut asks: Vec<&str> = args.iter().map(String::as_str).filter(|a| *a != "--summary").map(|a| if a.starts_with("--why") { "--ask" } else { a }).collect();
    let Some(first) = asks.iter().position(|a| *a == "--ask") else { return };
    asks[..=first + 1].rotate_right(2);
    asks[0] = "ask";
    let mut c = rofl::mesh::this_binary();
    c.args(asks).env("ROFL_MESH_ROWS", "1").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null());
    if c.status().is_ok() {
        crate::kept::wait(slot);
        RESUME_FROM.lock().unwrap().take();
        from_image(o, slot);
    }
}

/// The world kept as mesh's rows beside a slot that holds none: one kept with the same walls from files a few of
/// which came, went or changed since, the newest; and those files, a file gone said so.
fn image_beside(slot: &str, walls: &[String], files: &[String]) -> Option<(String, Vec<String>)> {
    const FAR: usize = 8;
    let dir = std::path::Path::new(slot).parent()?;
    let now: std::collections::HashSet<&str> = files.iter().map(String::as_str).collect();
    fn bytes<'a>(fs: impl Iterator<Item = &'a &'a str>) -> u64 {
        fs.filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum()
    }
    let mut best: Option<(std::time::SystemTime, String, Vec<String>)> = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "mesh") {
            continue;
        }
        let path = p.to_string_lossy().into_owned();
        let Some(r) = rofl::mesh::image::note(&path).ok().and_then(|n| crate::kept::parse(&n)) else { continue };
        if r.walls() != walls {
            continue;
        }
        let was: std::collections::HashSet<&str> = r.files.iter().map(String::as_str).collect();
        let away = now.symmetric_difference(&was).count();
        if away > FAR && away * FAR > now.len().max(was.len()) {
            continue;
        }
        // (two projects over one library share its files and not their facts: where more would come and go than stays,
        // each keeps a world of its own; a file gone from the disk is of no world that can be asked again)
        if away > 0 && bytes(now.symmetric_difference(&was)) > bytes(now.intersection(&was)) {
            continue;
        }
        let gone: Vec<&String> = r.files.iter().filter(|f| !now.contains(f.as_str())).collect();
        let Some(mut took) = crate::kept::changed(&r, |p| !gone.iter().any(|g| crate::kept::shown(p) == **g || p == g.as_str())) else { continue };
        took.extend(files.iter().filter(|f| !was.contains(f.as_str())).map(|f| crate::kept::shown(f)));
        took.extend(gone.iter().map(|f| format!("{} (gone)", crate::kept::shown(f))));
        let at = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().is_none_or(|b| at > b.0) {
            best = Some((at, path, took));
        }
    }
    best.map(|(_, p, t)| (p, t))
}

/// A kept world to take on by delta (`rofl mesh --resume`), and the files edited since it was kept.
static RESUME_FROM: std::sync::Mutex<Option<(String, Vec<String>)>> = std::sync::Mutex::new(None);

/// The world to keep as mesh's rows once the questions are answered: where, its note, and whether the run named it (`--kept F`).
static IMAGE_DUE: std::sync::Mutex<Option<(String, String, bool)>> = std::sync::Mutex::new(None);

fn mesh_world(o: &Opts, slot: &Option<String>) -> Option<Session> {
    if !on_mesh(o) {
        return None;
    }
    let (mut args, clock) = world_args(o, &[if o.json { "--door-json" } else { "--door" }]);
    let excises = o.qs.iter().any(|q| matches!(q, Q::Excise(_)));
    if excises {
        args.push("--keys".into());
    }
    // the cone of the question, where the session did not load the world to say it
    for r in question_rels(o).into_iter().flatten() {
        args.extend(["--asks".to_string(), r]);
    }
    args.extend(o.files.iter().cloned());
    *MESH_ARGS.lock().unwrap() = Some(args.clone());
    let mut asked = args.clone();
    if o.kept.is_some() || mesh_keeps(o, slot) {
        asked.push("--keep-state".into());
        if o.kept.is_none() { asked.push("--seek".into()); }
    }
    // (a world whose change is dearer than it gives next to nothing, and where the spill is short of disk, its own)
    let dearer = DEARER.load(std::sync::atomic::Ordering::Relaxed);
    let from = RESUME_FROM.lock().unwrap().take().filter(|_| !dearer);
    // (a world not taken on by delta takes what no change reached from the kept one all the same)
    let own = slot.as_deref().map(image_path).filter(|p| !dearer && mesh_keeps(o, slot) && std::path::Path::new(p).exists());
    if let Some(p) = from.as_ref().map(|r| r.0.clone()).or(own) {
        asked.extend(["--layers".into(), p]);
    }
    // (nor with no time left: a delta stopped gives nothing, and the layers no change reached are whole)
    let late = clock > 0 && rofl::mesh::elapsed_ms() >= clock;
    let resume = from.filter(|(p, _)| std::env::var_os("ROFL_MESH_ANEW").is_none() && !image_cut(p) && !late);
    if let Some((p, took)) = &resume {
        let beside = took.iter().any(|f| f.ends_with(" (gone)")) || !std::path::Path::new(&image_path(slot.as_deref().unwrap_or(""))).exists();
        // (nothing changed since it was kept: a why or a whynot walks it in place)
        let flag = if took.is_empty() { "--raise" } else if beside { "--resume-beside" } else { "--resume" };
        asked.extend([flag.into(), p.clone()]);
    }
    // the session is filled where a question or the world kept reads it: what mesh answers itself it does not
    if (o.qs.is_empty() && !raise(o)) || o.state || (slot.is_some() && !mesh_keeps(o, slot)) || o.qs.iter().any(|q| match q { Q::Ask(_) | Q::Why(_) | Q::WhyAll(_) => false, Q::Whynot(_) | Q::WhynotAll(_) => !walked(o), _ => true }) {
        asked.push("--fill".into());
    }
    if o.propose { asked.extend(["--propose".into(), o.min_rows.to_string()]); } else if o.state || (o.qs.is_empty() && !raise(o)) { asked.push("--hand-state".into()); }
    // (every run asks it: under a cone it is asked too, or the rows answer no question and the world is evaluated again)
    asked.extend(["--asked".to_string(), "scan_failed".to_string(), "--question".to_string(), SCAN_FAILED.to_string()]);
    let b = WhynotBounds::clamped(o.depth, o.nodes);
    asked.extend(["--whynot-bounds".to_string(), b.max_depth.to_string(), b.max_nodes.to_string()]);
    for q in &o.qs {
        match q {
            // (a volume written takes the rows whole: the answer's text is not made)
            Q::Ask(l) if o.out.is_none() => asked.extend(["--question".to_string(), l.clone()]),
            Q::Excise(l) => asked.extend(["--excise".to_string(), l.clone()]),
            Q::Why(l) => asked.extend(["--why".to_string(), l.clone()]),
            Q::WhyAll(l) => asked.extend(["--why-all".to_string(), l.clone()]),
            Q::Whynot(l) if walked(o) => asked.extend(["--whynot".to_string(), l.clone()]),
            Q::WhynotAll(l) if walked(o) => asked.extend(["--whynot-all".to_string(), l.clone()]),
            _ => {}
        }
    }
    rofl::mesh::VERB.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut s = rofl::mesh::evaluate(asked);
    // what is written only for a reader was written for these questions, at the tick the world went to
    if let Some(s) = &mut s {
        s.eval.asked_views.extend(ledgers_asked(o));
    }
    let taken = rofl::mesh::TAKEN.lock().unwrap().take();
    let anew = match &taken {
        Some(Ok((n, from))) => {
            let some = from.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
            let more = if from.len() > 3 { format!(" and {} more", from.len() - 3) } else { String::new() };
            let began = if from.is_empty() { String::new() } else { format!(" (the change is in {some}{more})") };
            format!("{n} relation{} evaluated again{began}, every other taken from it as it was", if *n == 1 { "" } else { "s" })
        }
        Some(Err(e)) => format!("computed anew, no part of it taken as it was ({e})"),
        None => "computed anew".to_string(),
    };
    let resumed = rofl::mesh::RESUMED.lock().unwrap().take();
    if let (Some(Ok(_)), None) = (&taken, &resumed) {
        eprintln!("the world kept before: {anew}");
    }
    match (resumed, resume) {
        (Some(Ok(how)), Some((p, files))) if files.is_empty() => {
            if how == rofl::mesh::IN_PLACE {
                eprintln!("raised from the kept world {p} in place: nothing evaluated, only what the answer goes through read");
            } else {
                eprintln!("raised from the kept world {p}: {}", if how.is_empty() { "nothing evaluated".to_string() } else { format!("evaluated only what the question's own rules conclude{how}") });
                WIDENED.store(!how.is_empty(), std::sync::atomic::Ordering::Relaxed);
            }
            RAISED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        (Some(Ok(rules)), Some((_, files))) => eprintln!("took {} by delta: {}{rules}", if files.len() == 1 { "1 file".to_string() } else { format!("{} files", files.len()) }, files.join(", ")),
        (Some(Err(e)), Some((p, files))) if files.is_empty() => eprintln!("the kept world {p} is not raised ({e}): {anew}"),
        // (a world kept of other files, the nearest, stays kept as it was: this world is kept beside it)
        (Some(Err(e)), Some((p, files))) if slot.as_deref().is_none_or(|s| image_path(s) != *p) => eprintln!("the nearest world kept, of other files, is not taken on by delta ({e}): {anew}; it stays kept beside this one ({p}); what differs: {}", files.join(", ")),
        (Some(Err(e)), Some((p, files))) => eprintln!("the kept world {p} does not take the edit of {} by delta ({e}): {anew}", files.join(", ")),
        _ => {}
    }
    if excises {
        *KEYS.lock().unwrap() = rofl::mesh::HANDED_KEYS.lock().unwrap().take();
    }
    s
}

/// A whynot mesh walks over its own rows: one not asked in one file.
fn walked(o: &Opts) -> bool {
    o.within.is_none()
}

/// The arguments mesh evaluated this run's world with, its questions left out: an excise evaluates it again without
/// the fact.
static MESH_ARGS: std::sync::Mutex<Option<Vec<String>>> = std::sync::Mutex::new(None);
/// Every fact of the world mesh evaluated, where an excise was asked.
static KEYS: std::sync::Mutex<Option<rofl::mesh::Keys>> = std::sync::Mutex::new(None);

/// The answers of the scans the world kept at `img` asked, each the files it is held in and one beside the world that says
/// it was run, with the place of its scan: a live world runs no scan, and takes a source edited as an edit of the file
/// its part of the answer is in. Each scan runs again where what it read moved. None where one can not be told again so.
#[cfg(unix)]
fn scan_answers(img: &str) -> Option<(Vec<(String, usize)>, crate::kept::Record)> {
    let r = image_record(img).ok()?;
    let here = || std::env::current_dir().is_ok_and(|d| r.scanned_in().is_none_or(|c| d.to_string_lossy() == c));
    if r.scans.iter().any(|x| x.cmd.is_none() || x.failed) || !here() { return None }
    let (mut files, mut recs) = (Vec::new(), Vec::new());
    for (k, x) in r.scans.iter().enumerate() {
        let (parts, rec) = Session::rescan_files(&x.kind, &x.path, &x.text, x.cmd.clone())?;
        let f = format!("{img}.live.scan{k}.rofl");
        if std::fs::read(&f).map_or(true, |was| was != rec.unit.as_bytes()) {
            let tmp = format!("{f}.{}", std::process::id());
            std::fs::write(&tmp, &rec.unit).and_then(|_| std::fs::rename(&tmp, &f)).ok()?;
        }
        files.extend(parts.into_iter().map(|p| p.to_string_lossy().into_owned()).chain([f]).map(|p| (p, k)));
        recs.push(rofl::engine::ScanRec { unit: String::new(), ..rec });
    }
    *LIVE_SCANS.lock().unwrap() = Some(recs);
    Some((files, r))
}

/// The scans a live world was given the answers of, as they read now.
static LIVE_SCANS: std::sync::Mutex<Option<Vec<rofl::engine::ScanRec>>> = std::sync::Mutex::new(None);

/// The scans of the world kept at `img` and what each read, as the live world has them, else as its record says: where
/// an answer's lines are found.
fn kept_scans(img: &str) -> Vec<rofl::engine::ScanRec> {
    LIVE_SCANS.lock().unwrap().take().unwrap_or_else(|| {
        let of = |x: crate::kept::ScanUnit| rofl::engine::ScanRec { kind: x.kind, path: x.path, text: x.text, cmd: x.cmd, read: x.read, unit: String::new() };
        image_record(img).map_or_else(|_| Vec::new(), |r| r.scans.into_iter().map(of).collect())
    })
}

/// The live world this run asked ended under the question (`rofl down`, a fault): the run raises no other in its place.
#[cfg(unix)]
static LIVE_ENDED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The change is dearer by delta than the world evaluated anew, or does not fit the memory, as the live world said: the
/// kept one is not asked it again.
static DEARER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the live world of `sock` ended saying so, which is noted.
#[cfg(unix)]
fn dearer(sock: &str) -> bool {
    let said = std::fs::read_to_string(format!("{sock}.err")).unwrap_or_default();
    let why = [(rofl::mesh::DEARER, "moves much of the world"), (crate::memory::ENDS, "does not fit the memory beside the world it moves")];
    let Some((_, why)) = why.iter().find(|w| said.contains(w.0)) else { return false };
    DEARER.store(true, std::sync::atomic::Ordering::Relaxed);
    eprintln!("the change {why}, {}: the world is evaluated anew, and kept", rofl::mesh::DEARER);
    true
}

/// The questions answered by the world of the slot kept live (`rofl mesh --live --socket`): one already running, or
/// with `start`, where the kept image is stale, one started now that stays until it is idle; it takes the files edited
/// since by delta. False where it can not answer them: the world is then evaluated as it would be.
#[cfg(unix)]
fn from_live(o: &Opts, slot: &str, start: bool) -> bool {
    use std::io::{BufRead, Write};
    use std::os::unix::process::CommandExt;
    // the time the run has left: a change of the live world takes no more of it
    let clock = rofl::mesh::CLOCK.load(std::sync::atomic::Ordering::Relaxed);
    let left = || clock.saturating_sub(rofl::mesh::elapsed_ms());
    if clock > 0 && left() == 0 { return false }
    let timed = |mut q: serde_json::Value| {
        if clock > 0 { q["ms"] = left().max(1).into(); }
        q
    };
    let img = image_path(slot);
    let sock = format!("{img}.live");
    let wider = format!("{sock}.asks");
    if if start { LIVE_ENDED.load(std::sync::atomic::Ordering::Relaxed) } else { !std::path::Path::new(&sock).exists() } { return false }
    let Some((answers, kept)) = scan_answers(&img) else { return false };
    let files: Vec<String> = o.files.iter().chain(answers.iter().map(|(f, _)| f)).cloned().collect();
    let mut raised = false;
    let conn = match std::os::unix::net::UnixStream::connect(&sock) {
        Ok(c) => c,
        Err(_) if start && rofl::mesh::image::note(&img).is_ok() => 'up: {
            // one run starts it: those asking meanwhile wait here and meet the one started
            let Ok(lock) = std::fs::File::create(format!("{sock}.lock")) else { return false };
            if lock.lock().is_err() { return false }
            if let Ok(c) = std::os::unix::net::UnixStream::connect(&sock) { break 'up c }
            let mut args = vec!["mesh".to_string(), "--live".into(), "--socket".into(), sock.clone(), "-w".into(), rofl::engine::cores().to_string(), "--world".into(), "--door".into(), "--asked".into(), "scan_failed".into()];
            if o.strata { args.push("--strata".into()); }
            if let Some(n) = o.space { args.extend(["--space".into(), n.to_string()]); }
            if o.budget != 200_000_000 { args.extend(["--budget".into(), o.budget.to_string()]); }
            if clock > 0 { args.extend(["--budget".into(), format!("{}s", left().div_ceil(1000).max(1))]); }
            // (raised with the cone it was kept with: its rules are then the ones kept, and nothing is evaluated; and
            // with what a live world before it was asked and did not hold)
            if let Some(mut asks) = question_rels(o) {
                asks.extend(std::fs::read_to_string(&wider).unwrap_or_default().lines().map(String::from));
                asks.sort();
                asks.dedup();
                args.extend(asks.into_iter().flat_map(|r| ["--asks".into(), r]));
            }
            args.extend(["--resume".into(), img.clone()]);
            args.extend(files.iter().cloned());
            let Ok(err) = std::fs::File::create(format!("{sock}.err")) else { return false };
            let mut child = match rofl::md::this_command().and_then(|mut c| c.args(&args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(err).env_remove("ROFL_MESH_SINCE").process_group(0).spawn()) {
                Ok(c) => c,
                Err(_) => return false,
            };
            let took = RESUME_FROM.lock().unwrap().as_ref().map(|r| r.1.clone()).unwrap_or_default();
            let changed = match &took[..] {
                [] => String::new(),
                few if few.len() <= 5 => format!("{} changed since it was kept: ", few.join(", ")),
                many => format!("{} and {} more changed since it was kept: ", many[..5].join(", "), many.len() - 5),
            };
            eprintln!("{changed}the kept world is raised to stay live ({sock}): the next questions take an edited file by delta; it holds its memory until 10 minutes pass with no question, or `rofl down`");
            crate::progress::doing("opening the kept world to take the change in; the questions after this one do not wait for it");
            loop {
                if let Ok(c) = std::os::unix::net::UnixStream::connect(&sock) {
                    raised = true;
                    break c;
                }
                let ended = child.try_wait();
                if !matches!(ended, Ok(None)) {
                    // (refused, as the evaluation this question goes to says with its file and line)
                    if ended.ok().flatten().is_some_and(|c| c.code() == Some(FILE_REFUSED)) { return false }
                    if !dearer(&sock) {
                        eprintln!("it ended before it was up, {sock}.err says why: the question goes to the world as it was kept");
                    }
                    return false;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
        Err(_) => return false,
    };
    // (asked now: of the worlds left live the one asked longest ago makes room, `kept::lower_oldest`)
    if let Ok(f) = std::fs::File::options().append(true).create(true).open(format!("{sock}.lock")) { let _ = f.set_modified(std::time::SystemTime::now()); }
    let Ok(r) = conn.try_clone() else { return false };
    let (mut r, mut w) = (std::io::BufReader::new(r), conn);
    // (what it refuses is said with its reason, and the world is evaluated as it would be)
    let mut talk = |q: serde_json::Value, what: &str| -> Option<serde_json::Value> {
        let mut line = String::new();
        let said = w.write_all(format!("{q}\n").as_bytes()).and_then(|_| r.read_line(&mut line)).ok().and_then(|_| serde_json::from_str::<serde_json::Value>(&line).ok());
        let why = match said {
            Some(a) if a["ok"] == true => return Some(a),
            Some(a) => a["error"].as_str().unwrap_or("no reason given").to_string(),
            None => {
                LIVE_ENDED.store(true, std::sync::atomic::Ordering::Relaxed);
                if dearer(&sock) { return None }
                format!("it ended, {sock}.err says why")
            }
        };
        eprintln!("the live world {sock} {what} ({why}): it ends, and the question goes to the world as it was kept");
        None
    };
    // (a world live at a slot may hold the files of another, near it: it takes this run's first)
    if talk(timed(serde_json::json!({ "op": "files", "files": files })), "could not take this run's files").is_none() {
        return false;
    }
    let Some(synced) = talk(timed(serde_json::json!({ "op": "sync" })), "could not take the files as they are") else {
        // (one of the files as they are is raised in its place, once its memory is given back)
        for _ in 0..1500 {
            if std::os::unix::net::UnixStream::connect(&sock).is_err() { break }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        return false;
    };
    // (a world whose edits ask for other scans than the ones answered here is evaluated as it would be)
    if !kept.scans.is_empty() {
        let asked = talk(serde_json::json!({ "op": "ask", "q": "scan_request(K, P)" }), "could not say its scans");
        let mut now: Vec<(String, String)> = asked.as_ref().and_then(|a| a["rows"].as_array()).into_iter().flatten().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect();
        let mut was: Vec<(String, String)> = kept.scans.iter().map(|x| (x.kind.clone(), x.path.clone())).collect();
        now.sort();
        was.sort();
        if now != was {
            talk(serde_json::json!({ "op": "close" }), "could not end");
            return false;
        }
    }
    // (an answer of a scan is said by what was scanned)
    let mut took: Vec<&str> = synced["edited"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).map(|f| answers.iter().find(|a| a.0 == f).map_or(f, |a| kept.scans[a.1].path.trim_matches('"'))).collect();
    took.dedup();
    if raised || !took.is_empty() {
        let phases = format!("{}, in process {}", synced["phases"].as_str().unwrap_or(""), synced["pid"]);
        if raised { eprintln!("the live world is raised: {phases}") } else { eprintln!("the live world took {took:?} by delta in {} ms: {phases}", synced["ms"]) }
    }
    let strs = |v: &serde_json::Value| -> Vec<String> { v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };
    let mut told = Vec::new();
    for l in std::iter::once(SCAN_FAILED).chain(o.qs.iter().map(|q| match q { Q::Ask(l) => l.as_str(), _ => "" })) {
        let Some(a) = talk(serde_json::json!({ "op": "ask", "q": l }), "could not answer") else {
            // (its cone is that of the questions before: the next one raised has this question's too)
            if synced["coned"] == true && !LIVE_ENDED.load(std::sync::atomic::Ordering::Relaxed) {
                let was = std::fs::read_to_string(&wider).unwrap_or_default();
                let _ = std::fs::write(&wider, was + &question_rels(o).unwrap_or_default().join("\n") + "\n");
                talk(serde_json::json!({ "op": "close" }), "could not end");
            }
            return false;
        };
        if let Some(m) = a["outside"].as_str() {
            OUTSIDE.lock().unwrap().push((l.to_string(), m.to_string()));
            continue;
        }
        let answer = rofl::session::Answer {
            vars: strs(&a["vars"]),
            rows: a["rows"].as_array().map(|rs| rs.iter().map(&strs).collect()).unwrap_or_default(),
            keys: strs(&a["keys"]),
            scanned: 0,
            probed: false,
            micros: 0,
            shrugs: a["shrugs"].as_array().map(|xs| xs.iter().filter_map(|x| Some((strs(&x[0]), x[1].as_str()?.to_string()))).collect()).unwrap_or_default(),
            partial: false,
            short: None,
        };
        let at = a["at"].as_array().map(|xs| xs.iter().filter_map(|x| Some((x[0].as_str()?.to_string(), strs(&x[1])))).collect()).unwrap_or_default();
        told.push((l.to_string(), answer, at));
    }
    if let Some(f) = &o.out {
        let answers = || told.iter().skip(1).map(|(_, a, _)| a);
        let facts: Vec<&str> = answers().flat_map(|a| a.keys.iter().map(String::as_str)).collect();
        let wrote = std::fs::write(f, facts.iter().flat_map(|k| [k, ".\n"]).collect::<String>());
        match &wrote {
            Ok(()) => said_written(f, facts.len()),
            Err(e) => eprintln!("error: {f}: {e}"),
        }
        *VOLUME_WRITTEN.lock().unwrap() = Some((wrote.is_err(), answers().any(|a| !a.shrugs.is_empty())));
    }
    *rofl::mesh::HANDED_ASK.lock().unwrap() = told;
    true
}

#[cfg(not(unix))]
fn from_live(_: &Opts, _: &str, _: bool) -> bool {
    false
}

/// The world left live beside the kept image `from` given this run's files, those come and gone taken by delta, and
/// moved to the socket of the slot: false where none is live there or it can not take them.
#[cfg(unix)]
fn move_live(o: &Opts, from: &str, slot: &str) -> bool {
    use std::io::{BufRead, Write};
    // (the answers of its scans are kept beside `from`)
    if image_record(from).is_ok_and(|r| !r.scans.is_empty()) { return false }
    let Ok(conn) = std::os::unix::net::UnixStream::connect(format!("{from}.live")) else { return false };
    let Ok(r) = conn.try_clone() else { return false };
    let (mut r, mut w) = (std::io::BufReader::new(r), conn);
    let to = format!("{}.live", image_path(slot));
    if writeln!(w, "{}", serde_json::json!({ "op": "files", "files": o.files, "socket": to })).is_err() {
        return false;
    }
    let mut line = String::new();
    let Ok(a) = r.read_line(&mut line).map_err(|_| ()).and_then(|_| serde_json::from_str::<serde_json::Value>(&line).map_err(|_| ())) else { return false };
    if a["ok"] != true {
        eprintln!("the live world {from}.live could not take the files come and gone ({}): taken on from the kept state", a["error"].as_str().unwrap_or(""));
        return false;
    }
    eprintln!("the live world took the files come and gone by delta in {} ms ({} facts out, {} in)", a["ms"], a["out"], a["added"]);
    true
}

#[cfg(not(unix))]
fn move_live(_: &Opts, _: &str, _: &str) -> bool {
    false
}

/// What an excise took away and gave, and, where a wall cut one of the two worlds compared, what it spent.
type Went = (Vec<String>, Vec<String>, Option<String>);

/// A why as the evaluation told it, and where a call is to be proved that no row keeps, as the world it left does.
fn why_of(s: &mut Session, l: &str, all: bool) -> Result<String, String> {
    let ask = |s: &mut Session| if all { s.why_all(l) } else { s.why(l) };
    // (a question the parser refuses is refused by every verb)
    s.one_lit(l)?;
    let as_asked = s.eval.plain || s.on_demand(l);
    match told(l, all, s.eval.plain, as_asked) {
        Some(Ok(t)) if rofl::session::reads_open(&t) => ask(s).or(Ok(t)),
        Some(t) => t,
        None => ask(s),
    }
}

/// An excise of the world mesh evaluated: the world evaluated again without the base fact, and what that took away
/// and gave.
fn mesh_excise(s: &mut Session, l: &str) -> Option<Result<Went, String>> {
    let mut args = MESH_ARGS.lock().unwrap().clone()?;
    let before = KEYS.lock().unwrap();
    let before = before.as_ref()?;
    if let Err(e) = s.excisable(l) {
        return Some(Err(e));
    }
    // what the kernel gives, it gives again
    let k: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    if matches!(k.as_str(), "edb(shrug)" | "edb[main](shrug)" | "edb(unknown)" | "edb[main](unknown)") {
        return Some(Ok((Vec::new(), Vec::new(), None)));
    }
    let hide = s.ledgers();
    let shown = |k: &&String| !hide.contains(k.split(['[', '(']).next().unwrap_or(""));
    let told = rofl::mesh::HANDED_EXCISE.lock().unwrap().iter().find(|(q, _)| q == l).and_then(|(_, d)| d.clone());
    if let Some((removed, added)) = told {
        let sorted = |ks: &[String]| ks.iter().filter(shown).cloned().collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        return Some(Ok((sorted(&removed), sorted(&added), None)));
    }
    let at = args.iter().position(|a| a == "--keys")?;
    args.splice(at..at, ["--retract".to_string(), l.to_string()]);
    // (a world refused without the fact is what this question is told, not the end of the others)
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        rofl::mesh::scoped(|| {
            rofl::mesh::evaluate(args);
            rofl::mesh::HANDED_KEYS.lock().unwrap().take()
        })
    }));
    let after = match run {
        Ok(keys) => keys?,
        Err(p) => match p.downcast::<rofl::mesh::Quit>() {
            Ok(q) if q.1.starts_with("refused: ") => return Some(Err(q.1.trim_start_matches("refused: ").trim_start_matches(&format!("retract {l}: ")).to_string())),
            Ok(q) => {
                eprintln!("{}", q.1);
                std::process::exit(q.0)
            }
            Err(p) => std::panic::resume_unwind(p),
        },
    };
    let shown = |rel: &str| !hide.contains(rel);
    Some(Ok((before.less(&after, shown), after.less(before, shown), after.cut_at().or_else(|| before.cut_at()))))
}

/// What the kernel writes only for a reader that the questions name.
fn ledgers_asked(o: &Opts) -> impl Iterator<Item = String> + '_ {
    let names = o.qs.iter().filter_map(|q| if let Q::Ask(l) = q { l.split(['(', '[']).next().map(|n| n.trim().to_string()) } else { None });
    names.filter(|n| rofl::mesh::LEDGERS.iter().any(|l| l.0 == n))
}

fn evaluate_world(o: &Opts, s: &mut Session) {
    let json = o.json;
    s.eval.asked_views.extend(ledgers_asked(o));
    if o.ticks == 0 || !o.retracts.is_empty() {
        if let Err(e) = s.evaluate() { refuse(s, json, rofl::describe(&e)); }
        for f in &o.retracts {
            match s.retract_delta(f) {
                Ok(rofl::session::Retraction::Delta(d)) => eprintln!("retract {f}: {d:?}"),
                Ok(rofl::session::Retraction::Full(why)) => eprintln!("retract {f}: evaluated again, {why}"),
                Err(e) => { refuse(s, json, format!("retract {f}: {e}")); }
            }
            if s.eval.store.dirty {
                if let Err(e) = s.evaluate() { refuse(s, json, rofl::describe(&e)); }
            }
        }
        if o.explain && o.ticks == 0 {
            if let Err(e) = s.explain_requests() { fail(json, WORLD_REFUSED, &format!("explain: {e}")); }
            if let Err(e) = s.evaluate() { refuse(s, json, rofl::describe(&e)); }
        }
    }
    if o.ticks > 0 {
        for _ in 0..o.ticks {
            if let Err(e) = s.tick() { refuse(s, json, rofl::describe(&e)); }
        }
        // after the last boundary the tick entered is evaluated, answered and
        // evaluated again, so a world asks about what a tick carried in
        if o.explain {
            if let Err(e) = s.evaluate() { refuse(s, json, rofl::describe(&e)); }
            if let Err(e) = s.explain_requests() { fail(json, WORLD_REFUSED, &format!("explain: {e}")); }
            if let Err(e) = s.evaluate() { refuse(s, json, rofl::describe(&e)); }
        }
    }
}

/// Each file loaded, with what it asserted and the files of the nodes it names: a delta takes a file's facts out by
/// this (delta.rs).
fn units_of(loaded: Vec<(String, String, rofl::program::Loaded)>) -> Vec<crate::kept::Unit> {
    loaded
        .into_iter()
        .map(|(f, t, r)| crate::kept::Unit { path: crate::kept::absolute(&f), rules: r.rules, facts: r.facts, parts: rofl::session::Part::of_text(&t) })
        .collect()
}

/// The world kept: at the kept file, else under the question's slot, where a world that cannot be kept is answered all the same.
fn keep_loaded(o: &Opts, world: &[String], s: &mut Session, units: Option<Vec<crate::kept::Unit>>, read: &[String], slot: &Option<String>, disk: Option<u64>) {
    // each file's facts and lemmas, made only where the world is kept (behind the answer, where it is kept so)
    let units = |s: &mut Session| {
        let mut units = units.unwrap_or_default();
        // read before the evaluation: what a retraction took out since is no longer the file's
        for u in &mut units {
            u.facts.retain(|&f| s.eval.store.alive(f) && s.eval.store.rec(f).base());
        }
        units
    };
    let files_now = files_of(o, world);
    if let Some(k) = &o.kept {
        let units = units(s);
        let note = crate::kept::record(world, files_now, &units, read, &scan_units(s), None).unwrap_or_else(|e| fail(o.json, FILE_REFUSED, &format!("{k} is not kept: {e}")));
        let n = s.keep_volume_noted(k, &note).unwrap_or_else(|e| fail(o.json, USAGE, &format!("{k}: {e}")));
        eprintln!("kept {k}: {n} bytes");
    } else if s.eval.memory_hit() {
        eprintln!("the world stopped at the memory wall, its answers partial and not kept: {}", rofl::engine::memory_said());
    } else if let Some(p) = slot {
        // keeping is a convenience of the question: a world that cannot be kept is answered all the same
        let cut = disk.filter(|_| s.eval.disk_cut());
        let scans = scan_units(s);
        let keep = |s: &mut Session, note: String| {
            // kept with what a delta reads, so no later run indexes the world again
            s.eval.index_for_retraction();
            crate::kept::keep_capped(s, p, &note)
        };
        // (a world stopped at the disk cap goes on here when it cannot be kept)
        if let (None, Ok(())) = (cut, crate::kept::scans_known(&scans)) {
            // (a world its cache cannot hold is not indexed for a keeping that would refuse it)
            if std::env::var_os("ROFL_STORE").is_none() {
                if let Err(e) = crate::kept::fits(p, crate::kept::tables(s)) {
                    return eprintln!("the world is not kept: {e}");
                }
            }
            // (the files stamped as they were read, not as they are once the world is written)
            let stamps = crate::kept::stamps(read, &scans);
            crate::kept::behind(p, crate::kept::tables(s), || {
                let units = units(s);
                if let Err(e) = keep(s, crate::kept::stamped(world, files_now, &units, stamps, &scans, None)) {
                    eprintln!("the world is not kept: {e}");
                }
            });
            return;
        }
        let units = units(s);
        let note = crate::kept::record(world, files_now, &units, read, &scans, cut);
        match (note.and_then(|note| keep(s, note)), cut) {
            (Ok(_), Some(m)) => eprintln!("the world reached the disk cap of its cache, {} (ROFL_CACHE_GB), and stopped there: its answers are partial; a larger cap goes on from where it stopped", crate::kept::said_size(m)),
            (Ok(_), None) => {}
            (Err(e), None) => eprintln!("the world is not kept: {e}"),
            (Err(e), Some(m)) => eprintln!("the world reached the disk cap of its cache, {}, and is not kept: {e}", crate::kept::said_size(m)),
        }
    }
}

/// The read-only structure report, which replaces the dump as a question does.
fn propose_report(s: &mut Session, min_rows: usize) {
    if let Some(t) = rofl::mesh::HANDED_PROPOSE.lock().unwrap().take() {
        print!("{t}");
        return;
    }
    s.eval.settle_provenance();
    // read-only: the report replaces the dump, as a question does
    print!("{}", rofl::structures::propose(&rofl::structures::Census::of_store(&s.eval.store, &s.eval.h), &s.eval.h, &rofl::structures::Options { min_rows }).render(min_rows));
}

/// The state of the world, as the dump: printed when there are no questions or `--state` asks for it.
fn print_state(o: &Opts, s: &mut Session, cut: bool) {
    if let Some(t) = rofl::mesh::HANDED_STATE.lock().unwrap().take() {
        if o.json { println!("{}", serde_json::json!({ "ok": true, "state": t, "partial": cut })) } else { print!("{t}") }
        return;
    }
    if o.json { println!("{}", serde_json::json!({ "ok": true, "state": s.eval.canonical_state(), "partial": cut })) } else { print!("{}", s.eval.canonical_state()) }
}


/// Every question answered in order. Returns whether one was refused and whether the answers are partial.
fn answers(s: &mut Session, o: &Opts, cut: bool, kept: Option<String>) -> (bool, bool) {
    rofl::phase::enter(rofl::phase::Phase::Answer);
    let bounds = WhynotBounds::clamped(o.depth, o.nodes);
    let mut partial = cut;
    // a scan that failed left out the facts it would have brought: every answer may be short of them (docs/cli.md)
    let failed = if o.qs.is_empty() { Vec::new() } else { failed_scans(s) };
    for f in &failed { eprintln!("a scan failed, so the answers may be short of what it would have brought: {f}"); }
    partial |= !failed.is_empty();
    let mut refused = false;
    let (mut sources, mut texts) = (None, None);
    // (the files the world's scans read: this run's, and a kept world's as its record says)
    let mut found = Vec::new();
    if let Some(f) = &o.out {
        let (refused, short) = write_volume(o, f, kept.as_deref());
        return (refused, partial | short);
    }
    let mut scanned: Vec<String> = s.eval.scans.iter().flat_map(|r| r.read.iter().cloned()).collect();
    let read_kept = || kept.as_deref().and_then(|p| rofl::volume::note(p).ok()).and_then(|n| crate::kept::parse(&n)).map_or_else(Vec::new, |r| r.scans.into_iter().flat_map(|u| u.read).collect());
    let (qs, beside) = o.qs.split_at(o.qs.len() - o.beside);
    for q in qs {
        let (text, js, bad, part) = answer(s, q, (beside, &o.unsaid), &o.files, &bounds, &o.within, &failed, || sources.get_or_insert_with(|| {
            scanned.extend(read_kept());
            crate::place::Sources::of(&o.files, &scanned)
        }));
        let (text, js, bad) = match q {
            Q::Ask(l) if text.lines().next() == Some("(empty)") && !partial => match cannot(o, &mut texts, l) {
                Some(e) => (format!("error: {e}"), serde_json::json!({ "ok": false, "error": e }), true),
                None => (text, js, bad),
            },
            _ => (text, js, bad),
        };
        refused |= bad;
        partial |= part;
        let text = if o.summary && !bad && matches!(q, Q::Why(_) | Q::WhyAll(_)) { summary(&text, sources.get_or_insert_with(|| crate::place::Sources::of(&o.files, &scanned))) } else { text };
        if sarif() {
            if let Q::Ask(l) = q { if !bad { found.extend(crate::sarif::results(l, &js)); } else { println!("{js}") } }
        } else if o.json { println!("{js}") } else { println!("{text}\n") }
        if qs.len() == 1 && text.lines().next() == Some("(empty)") {
            *MISSED.lock().unwrap() = if let Q::Ask(l) = q { crate::name_asked(l).map(String::from) } else { None };
        }
    }
    if sarif() && !refused {
        let asked: Vec<String> = o.qs.iter().filter_map(|q| if let Q::Ask(l) = q { Some(l.clone()) } else { None }).collect();
        println!("{}", crate::sarif::log(&asked, found, partial));
    }
    use std::io::Write;
    let _ = std::io::stdout().flush();
    if !o.qs.is_empty() { ANSWERED.store(if partial { 2 } else { 1 }, std::sync::atomic::Ordering::SeqCst); }
    if partial && failed.is_empty() { say_narrowing(o); }
    (refused, partial)
}

/// Why an empty answer could not have been another, read from the files (src/bin/rofl/cannot.rs): the question is
/// refused then, as a name SQL does not know is, and not answered `(empty)`.
fn cannot(o: &Opts, texts: &mut Option<Vec<(String, String)>>, q: &str) -> Option<String> {
    if texts.is_none() {
        let mut all = Vec::new();
        for (f, t) in load_sources(o, false).into_iter().chain(o.below.iter().map(|f| (f.clone(), None))) {
            match t.map_or_else(|| std::fs::read_to_string(&f), Ok) {
                Ok(t) => all.push((f, t)),
                // (what this file says of the name is not known, so no name is refused as one the world lacks)
                Err(e) => {
                    eprintln!("{f}: {e}; whether the world has what the question names is not checked");
                    all.clear();
                    break;
                }
            }
        }
        *texts = Some(all);
    }
    let texts = texts.as_ref().filter(|t| !t.is_empty())?;
    crate::cannot::why(texts, q)
}

/// Questions that no evaluation can answer, by the files alone, are refused before the world is evaluated: a name
/// mistyped over a large world is said at once. Never true: where one could be answered the run goes on.
fn refuse_unknown(o: &Opts) -> bool {
    if o.qs.is_empty() || o.state { return false; }
    // (a pipe is read once, by the evaluation)
    if o.files.iter().any(|f| std::fs::metadata(f).is_ok_and(|m| !m.is_file())) { return false; }
    let mut texts = None;
    let mut said = Vec::new();
    // (what is asked beside a question for the reading of its answer does not keep it from being refused)
    for q in &o.qs[..o.qs.len() - o.beside] {
        let Q::Ask(l) = q else { return false };
        let Some(e) = cannot(o, &mut texts, l) else { return false };
        said.push(e);
    }
    for e in said {
        if o.json || sarif() { println!("{}", serde_json::json!({ "ok": false, "error": e })) } else { println!("error: {e}\n") }
    }
    std::process::exit(QUESTION_REFUSED);
}

/// The rows the asks name, whole, written at `f` as a volume of base facts in the column form, which a world names
/// beside its other files and reads without the lexer (docs/cli.md, *A volume of conclusions*). Whether it was refused, and whether something asked is
/// unknown, which no row says.
fn write_volume(o: &Opts, f: &str, kept: Option<&str>) -> (bool, bool) {
    if let Some(how) = VOLUME_WRITTEN.lock().unwrap().take() {
        return how;
    }
    rofl::mesh::made_ready();
    let held = rofl::mesh::HANDED_ROWS.lock().unwrap();
    let read;
    let rels = match held.as_ref() {
        Some(img) => img.rows(),
        None => {
            let world = world_words(o);
            let Some(p) = o.kept.clone().or_else(|| kept.map(String::from)).or_else(|| question_slot(o, &world).map(|p| image_path(&p))) else {
                eprintln!("error: --out found no rows of the world to write");
                return (true, false);
            };
            read = match rofl::mesh::image::read(&p).and_then(|i| i.whole_of(|_| true).map(|_| i)) {
                Ok(img) => img,
                Err(e) => { eprintln!("error: --out found no rows of the world to write: {p}: {e}"); return (true, false); }
            };
            read.rows()
        }
    };
    volume_to(o, f, &rels)
}

/// The volume `--out` wrote from the rows of a kept world, where they answered the run: whether it was refused, and short.
static VOLUME_WRITTEN: std::sync::Mutex<Option<(bool, bool)>> = std::sync::Mutex::new(None);

/// The rows written for a question of our own (`over`) are none of its asker's.
fn said_written(f: &str, n: usize) {
    if !std::path::Path::new(f).parent().and_then(|d| d.file_name()).is_some_and(|d| d.to_string_lossy().starts_with("rofl-over-")) { eprintln!("wrote {f}: {n} rows"); }
}

fn volume_to(o: &Opts, f: &str, rels: &[rofl::mesh::ask::Rows]) -> (bool, bool) {
    let qs: Vec<&str> = o.qs.iter().filter_map(|q| if let Q::Ask(l) = q { Some(l.as_str()) } else { None }).collect();
    match rofl::mesh::ask::volume(rels, &qs) {
        Ok((text, n, unknown)) => match std::fs::write(f, text) {
            Ok(()) => {
                said_written(f, n);
                if !unknown.is_empty() {
                    eprintln!("not in it, being unknown ({}):", unknown.len());
                    unknown.iter().take(5).for_each(|l| eprintln!("  {l}"));
                }
                (false, !unknown.is_empty())
            }
            Err(e) => { eprintln!("error: {f}: {e}"); (true, false) }
        },
        Err(e) => { eprintln!("error: {e}"); (true, false) }
    }
}

/// A proof said for a reviewer: its fact, then the source lines it touches in the order the proof meets them, each
/// `File:Line  text`, and the negations that hold counted, not written.
fn summary(proof: &str, src: &mut crate::place::Sources) -> String {
    let mut out = String::new();
    let mut seen = std::collections::HashSet::new();
    let (mut lines, mut negations) = (Vec::new(), 0usize);
    for (k, l) in proof.lines().enumerate() {
        if k == 0 { out.push_str(l.split("  <=").next().unwrap_or(l)); out.push('\n'); }
        if l.contains("[finite failure]") { negations += 1; }
        let Some(at) = l.split("[lemma ").nth(1).and_then(|r| r.split(']').next()) else { continue };
        let Some((f, n)) = at.rsplit_once(':') else { continue };
        if !seen.insert(at.to_string()) { continue; }
        let place = crate::place::Place { at: vec![f.to_string(), n.to_string()], text: None, end: None };
        let text = src.placed(vec![(String::new(), place.at.clone())]).into_values().next().and_then(|p| p.text);
        lines.push(crate::place::said(&crate::place::Place { at: place.at, text, end: None }));
    }
    out.push_str(&format!("touches {} source line{}, {} negation{} that hold counted:\n", lines.len(), if lines.len() == 1 { "" } else { "s" }, negations, if negations == 1 { "" } else { "s" }));
    for l in lines { out.push_str("  "); out.push_str(&l); out.push('\n'); }
    out.trim_end().to_string()
}

/// One question answered: its text, its `rofl serve` answer, whether it was refused, and whether it is partial.
/// `beside`, the questions asked beside it for the reading of its answer (mentions.rs).
fn answer<'a>(s: &mut Session, q: &Q, (beside, unsaid): (&[Q], &[crate::unsaid::Unsaid]), files: &[String], bounds: &WhynotBounds, within: &Option<String>, failed: &[String], sources: impl FnOnce() -> &'a mut crate::place::Sources) -> (String, serde_json::Value, bool, bool) {
    let (mut refused, mut partial) = (false, false);
    // each answer as plain text, or as `rofl serve` answers it
    let (text, js) = match q {
        Q::Ask(l) => match asked_of(s, l) {
            Ok((mut a, at)) => {
                partial = a.partial;
                let shrugs: Vec<_> = a.shrugs.iter().map(|(row, line)| serde_json::json!({ "row": row, "line": line })).collect();
                let why: Vec<String> = [a.partial.then(|| s.sealed_by(l).map_or_else(|| short_why(files, s, a.short.as_ref()), |d| format!("the world says {d}, so it keeps no rows of this relation: ask the world without it"))), (!failed.is_empty()).then(|| "a scan failed, its facts are not in the world".to_string())].into_iter().flatten().collect();
                let sources = sources();
                let mut places = match at {
                    Some(at) => sources.placed(at),
                    None => sources.places(s, &a),
                };
                // (a rule has a place too, and is no code asked about)
                let code = !places.is_empty();
                crate::place::rules(files, &a, &mut places);
                let mut asked = Vec::new();
                let mut short = Vec::new();
                for (i, b) in beside.iter().enumerate() {
                    let Q::Ask(b) = b else { continue };
                    let got = match asked_of(s, b) {
                        Ok((b, Some(at))) => (b, sources.placed(at)),
                        Ok((b, None)) => { let at = sources.places(s, &b); (b, at) }
                        // (what the answer lacks is not known then, and that is said)
                        Err(e) => { if e.contains("outside the asked cone") { eprintln!("not asked beside the answer: {e}"); } continue }
                    };
                    match (i + unsaid.len()).checked_sub(beside.len()) {
                        Some(u) => short.push((&unsaid[u], got)),
                        None => asked.push(got),
                    }
                }
                let checked = if beside.len() == unsaid.len() { None } else { crate::mentions::check(l, &places, &asked, sources) };
                let ex = if checked.is_some() { Default::default() } else { crate::mentions::exports(l, &a, &places, sources) };
                let thrown = l.trim().starts_with("throw_caught[error](") || l.trim().starts_with("throw_out[error](");
                let mut under = if checked.is_some() || thrown { crate::around::of(l, &a, &places, sources) } else { Default::default() };
                for (v, t) in checked.as_ref().map_or(&ex.said, |c| &c.runs) { under.entry(v.clone()).and_modify(|u| *u = format!("{t}\n  {u}")).or_insert_with(|| t.clone()); }
                // (the rows of exports that code outside the scan may use are said apart, by name)
                let mut js = serde_json::json!({ "ok": true, "vars": a.vars, "rows": a.rows, "keys": a.keys, "shrugs": shrugs, "places": crate::place::json(&places), "partial": a.partial || !failed.is_empty() });
                a.rows.retain(|r| !r.iter().any(|v| ex.outside.contains(v)));
                let why: Vec<&str> = why.iter().map(String::as_str).collect();
                let drawn = short.iter().position(|(u, _)| u.draws.is_some()).map(|i| short.remove(i)).and_then(|(u, (roots, at))| {
                    let roots: Vec<String> = roots.rows.into_iter().flatten().collect();
                    places.extend(at);
                    if roots.is_empty() || !a.shrugs.is_empty() { None } else { crate::tree::said(u.draws.as_ref()?, &a, &roots, &places) }
                });
                let mut text = match drawn {
                    Some(t) if why.is_empty() => t,
                    Some(t) => format!("{PARTIAL_HEAD}\n{t}\n{}", why.iter().map(|w| format!("[partial: {w}]")).collect::<Vec<_>>().join("\n")),
                    None => ask_text(&a, &why, &places, &under, code, thrown),
                };
                text.push_str(&ex.outside_said);
                if let Some(c) = checked {
                    text.push_str("\n\n");
                    text.push_str(&c.said);
                    js["text"] = c.json;
                }
                let short: Vec<_> = short.iter().filter(|(_, (a, _))| !a.rows.is_empty()).collect();
                for t in short.iter().filter_map(|(u, (a, at))| crate::unsaid::said(u, a, at)) { text.push_str("\n\n"); text.push_str(&t); }
                if !short.is_empty() { js["unknown"] = short.iter().map(|(u, (a, at))| crate::unsaid::json(u, a, at)).collect(); }
                (text, js)
            }
            Err(e) => { refused = true; (format!("error: {e}"), serde_json::json!({ "ok": false, "error": e })) }
        },
        Q::Why(l) | Q::WhyAll(l) | Q::Whynot(l) | Q::WhynotAll(l) if s.outside(l).is_some() => {
            let e = s.outside(l).unwrap_or_default();
            refused = true;
            (e.clone(), serde_json::json!({ "ok": false, "error": e }))
        }
        Q::Why(l) | Q::WhyAll(l) => match why_of(s, l, matches!(q, Q::WhyAll(_))) {
            // (a proof that stopped short says where and what goes on from there)
            Ok(t) => { partial = rofl::mesh::why_partial(&t); (t.clone(), serde_json::json!({ "ok": true, "text": t, "partial": partial })) }
            // (a fact a wall cut short of does not hold as far as the world went: the answer is partial)
            Err(e) if s.eval.store.partial_eval && e.contains(" does not hold") => { partial = true; (e.clone(), serde_json::json!({ "ok": false, "error": e, "partial": true })) }
            Err(e) => { refused = true; (e.clone(), serde_json::json!({ "ok": false, "error": e })) }
        },
        Q::Whynot(l) | Q::WhynotAll(l) if within.is_some() => {
            let f = within.clone().unwrap_or_default();
            match s.whynot_in(l, &WhynotBounds { all: matches!(q, Q::WhynotAll(_)), ..*bounds }, &f) {
                Ok(r) => (format!("{}\n  {} answers in this file", r.text, r.found), serde_json::json!({ "ok": true, "file": r.file, "found": r.found, "stops": r.stops, "text": r.text })),
                Err(e) => { refused = true; (e.clone(), serde_json::json!({ "ok": false, "error": e })) }
            }
        }
        Q::Whynot(l) | Q::WhynotAll(l) => match told_whynot(l, matches!(q, Q::WhynotAll(_))).map(Ok).unwrap_or_else(|| s.whynot(l, &WhynotBounds { all: matches!(q, Q::WhynotAll(_)), ..*bounds })) {
            Ok((h, t)) => (t.clone(), serde_json::json!({ "ok": true, "holds": h, "text": t })),
            Err(e) => { refused = true; (e.clone(), serde_json::json!({ "ok": false, "error": e })) }
        },
        Q::Excise(l) => match mesh_excise(s, l).unwrap_or_else(|| s.excise(l).map(|(r, a)| (r, a, None))).map_err(|e| e.strip_prefix("no such fact: ").map(|k| format!("{k} is not a base fact")).unwrap_or(e)) {
            Ok((removed, added, short)) => {
                partial = short.is_some();
                let mut t: Vec<String> = removed.iter().map(|k| format!("- {k}")).chain(added.iter().map(|k| format!("+ {k}"))).collect();
                if t.is_empty() {
                    t.push("(no change)".into());
                }
                t.extend(short.map(|w| format!("[partial: a world stopped at its budget, {w}: what is said to go may still hold]")));
                (t.join("\n"), serde_json::json!({ "ok": true, "removed": removed, "added": added, "partial": partial }))
            }
            Err(e) => { refused = true; (format!("error: {e}"), serde_json::json!({ "ok": false, "error": e })) }
        },
    };
    (text, js, refused, partial)
}

/// The questions a live world refused, as the asks of its files leave them out, each with why.
static OUTSIDE: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

/// A question answered: by what the evaluation or the live world handed on, else by the session.
fn asked_of(s: &mut Session, l: &str) -> Result<(rofl::session::Answer, Option<Vec<(String, Vec<String>)>>), String> {
    if let Some((a, at)) = told_ask(l) { return Ok((a, Some(at))); }
    if let Some((_, m)) = OUTSIDE.lock().unwrap().iter().find(|x| x.0 == l) { return Err(m.clone()); }
    s.ask(l).map(|a| (a, None))
}

/// An answer mesh gave of the world it evaluated in this run, and where its values are placed.
fn told_ask(l: &str) -> Option<(rofl::session::Answer, Vec<(String, Vec<String>)>)> {
    let mut w = rofl::mesh::HANDED_ASK.lock().unwrap();
    let i = w.iter().position(|(q, _, _)| q == l)?;
    let (_, a, at) = w.remove(i);
    Some((a, at))
}

/// A whynot mesh walked over the world it evaluated in this run: whether the fact holds, and the text.
fn told_whynot(l: &str, all: bool) -> Option<(bool, String)> {
    let w = rofl::mesh::HANDED_WHYNOT.lock().unwrap();
    let (text, holds) = w.iter().find(|(k, _)| k.0 == l && k.1 == all)?.1.clone()?;
    Some((holds, text.strip_suffix("\n\n").unwrap_or(&text).to_string()))
}

/// A why mesh told of the world it evaluated in this run, of a fact that holds.
fn told(l: &str, all: bool, plain: bool, as_asked: bool) -> Option<Result<String, String>> {
    let w = rofl::mesh::HANDED_WHY.lock().unwrap();
    let (text, holds) = &w.iter().find(|(k, _)| k.0 == l && k.1 == all)?.1;
    let text = text.strip_suffix("\n\n").or_else(|| text.strip_suffix('\n')).unwrap_or(text);
    if *holds {
        return Some(Ok(text.to_string()));
    }
    if text.trim_end() == rofl::mesh::UNGROUND {
        return Some(Err(text.trim_end().to_string()));
    }
    // a fact that does not hold is refused; a world without aggregates, and a relation answered on demand, name the question as it was typed
    let Some((k, _)) = text.split_once(" does not hold; try: whynot ") else { return Some(if plain && !rofl::mesh::why_partial(text) { Err(text.to_string()) } else { Ok(text.to_string()) }) };
    Some(Err(if as_asked { format!("{k} does not hold; try: whynot {l}") } else { text.to_string() }))
}

/// The text of a file that was read, or the run ends.
fn read(json: bool, f: &str) -> String {
    std::fs::read_to_string(f).unwrap_or_else(|e| fail(json, USAGE, &format!("{f}: {e}")))
}

/// `rofl explain`: the world of the files and walls given, evaluated fresh with its meters, and its files' texts; with
/// what stopped it, where a wall did.
pub fn evaluate_for_explain(json: bool, args: &[String]) -> (Session, Vec<(String, String)>, Option<String>, Option<String>) {
    explain_on_mesh(&parse(json, args, true))
}

/// The world `rofl explain` reads evaluated on mesh, profiled: the session holds its rules, the profile what each
/// rule and premise cost.
fn explain_on_mesh(o: &Opts) -> (Session, Vec<(String, String)>, Option<String>, Option<String>) {
    let sources = load_sources(o, true);
    let texts: Vec<(String, String)> = sources.iter().map(|(f, t)| (f.clone(), t.clone().unwrap_or_else(|| read(o.json, f)))).collect();
    // (a file refused ends the run, as `rofl ask` ends: a world short of its rules is another world, and its costs another's)
    let (mut args, clock) = world_args(o, &[if o.json { "--door-json" } else { "--door" }, "--profile-hand"]);
    // (after the world's files: boot.rofl is refused where any comes before it)
    args.extend(o.files.iter().cloned());
    args.extend(question_rels(o).into_iter().flatten().flat_map(|r| ["--asks".to_string(), r]));
    if o.qs.is_empty() { rofl::mesh::spill::keep_half(); }
    rofl::mesh::COSTS_ALONE.store(true, std::sync::atomic::Ordering::Relaxed);
    let s = rofl::mesh::evaluate(args).unwrap_or_else(|| fail(o.json, WORLD_REFUSED, "the world was not evaluated"));
    let profile = rofl::mesh::PROFILED.lock().unwrap().take();
    let stopped = if s.eval.memory_hit() { Some("the memory wall".to_string()) } else if rofl::mesh::CLOCK_STOPPED.swap(false, std::sync::atomic::Ordering::Relaxed) { Some(format!("the clock, after {} s", clock.div_ceil(1000))) } else if rofl::mesh::NEST_STOPPED.load(std::sync::atomic::Ordering::Relaxed) { Some(format!("the nesting wall ({})", rofl::mesh::nest_said())) } else if s.eval.store.partial_eval { Some(format!("the budget of {} steps or the space of the run", o.budget)) } else { None };
    let stopped = stopped.map(|w| if o.qs.is_empty() { format!("{w}, every layer of the world asked for; `--ask L` runs only what the question L needs") } else { w });
    (s, texts, stopped, profile)
}
