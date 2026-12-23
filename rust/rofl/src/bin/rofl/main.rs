//! `rofl`: the engine's one binary (docs/cli.md).
//!
//!   rofl load [flags] boot.rofl file.rofl...   build a world from text, print the state or answer questions
//!   rofl load --seed SEED.json [flags]          evaluate a snapshot; `--bytes` measures it
//!   rofl ask L [flags] FILE...                  the rows of L, one per line
//!   rofl why [--all] L [flags] FILE...          what proves L
//!   rofl whynot [--all] L [flags] FILE...       what stops L: the nearest failure, or every one
//!   rofl excise F [flags] FILE...               what taking the base fact F out changes
//!   rofl serve [FILE...]                        one JSON request per line in, one answer out; the files are session 1
//!   rofl bugreport VERB ARGS...                 the command run with its trace, reported with the person's words hidden
//!   rofl render [--out DIR] FILE...             the sentence form of the files
//!   rofl nb FILE.rofl.md [--cell N] [--all]     a notebook run, printed as `npm run nb` prints it
//!   rofl adapter mcp COMMAND... | URL [KEY...]  the adapter book of the MCP server COMMAND runs, or the one at a URL (docs/intents.md)
//!   rofl adapter openapi SPEC [KEY...]          the adapter book of an OpenAPI document, a JSON or YAML file or URL;
//!                                               a KEY is HOW[:NAME]=ENV, read from the environment, or login:ISSUER
//!   rofl adapter login ISSUER [CLIENT_ID]       a person signs in at a browser; a book's `login` key then sends that token
//!
//! A question verb is `rofl load` with that one question; `--json` prints each answer as `rofl serve` does.
//! `--kept F [--anew]` keeps the world evaluated at F, and later runs answer from F until it is stale (kept.rs).
//! `@NAME` is the model library NAME (`@js`, domains/cs/software/code/js/library.rofl: its files, refused by an engine older than it needs);
//! `@LIST` stands for the files LIST names, one a line, each from LIST's directory (`@domains/cs/software/code/js/js.files`);
//! a LIST that is no file from the current directory is read from the tree the command came with (md::installed_tree).
//! `enox://HOST/IDENTITY/BOOK` stands for the book BOOK as IDENTITY signed it on that node, checked (src/enox.rs).
mod bugreport;
mod cannot;
mod delta;
mod explain;
mod kept;
mod load;
mod memory;
mod progress;
mod nb;
mod place;
mod remote;
mod render;
mod sarif;
mod seed;
mod scale;
mod serve;
mod wire;

/// `rofl --help` and `rofl VERB --help`: the section of help.txt under `== VERB`, the whole engine's under `== rofl`.
fn help(verb: &str) -> String {
    let text = include_str!("help.txt");
    let section = |v: &str| text.split("== ").find_map(|s| s.strip_prefix(v).and_then(|r| r.strip_prefix('\n')).map(str::trim_end));
    section(verb).map_or_else(|| format!("rofl: no verb {verb}\n\n{}", section("rofl").unwrap_or_default()), String::from)
}

const USAGE: &str = "usage: rofl load|ask|why|whynot|excise ... FILE... | rofl explain FILE... [--ask L] [--budget 2m] [--json] | rofl explain --scale[=N,...,all] world.rofl | rofl bugreport VERB ARGS... > report.md | rofl serve [FILE...] | rofl render ... | rofl nb FILE.rofl.md | rofl adapter mcp COMMAND...|URL [KEY...] | rofl adapter openapi SPEC [KEY...] | rofl adapter login ISSUER [CLIENT_ID]";

/// `@LIST` replaced by the files it names; every `@LIBRARY` of the command resolved together, their files where the first stood.
fn listed(args: Vec<String>) -> Vec<String> {
    // `@js`, `@cs/net`, `@js@^1.0` ask for a library; a path (absolute, relative from `.`, or a file name with a dot) is a list
    let is_lib = |a: &str| a.strip_prefix('@').is_some_and(|n| !n.starts_with(['/', '.', '~']) && !n.split('@').next().unwrap_or("").contains('.'));
    let asks: Vec<String> = args.iter().filter(|a| is_lib(a)).map(|a| a[1..].to_string()).collect();
    let mut libs = if asks.is_empty() { Vec::new() } else {
        match rofl::md::libraries(&asks) {
            Ok(files) => files.into_iter().map(|f| f.to_string_lossy().into_owned()).collect(),
            Err(e) => { eprintln!("{e}"); std::process::exit(load::USAGE) }
        }
    };
    // a file two lists or libraries name is read once, where it first stood
    let mut seen = std::collections::HashSet::<std::path::PathBuf>::new();
    let mut once = std::collections::HashSet::<std::path::PathBuf>::new();
    args.into_iter().flat_map(|a| match a.strip_prefix('@') {
        None if a.starts_with("enox://") => match rofl::enox::fetch(&a) {
            Ok((file, note)) => {
                note.into_iter().for_each(|n| eprintln!("{n}"));
                vec![file.to_string_lossy().into_owned()]
            }
            Err(e) => { eprintln!("{e}"); std::process::exit(load::FILE_REFUSED) }
        },
        // (a world file is named so: reading every file named to see whether it is one would read a corpus twice)
        None if a == "world.rofl" || a.ends_with("/world.rofl") || a.ends_with(".world.rofl") => match rofl::md::world_file(std::path::Path::new(&a)) {
            Ok(Some(files)) => files.into_iter().map(|f| f.to_string_lossy().into_owned()).collect(),
            Ok(None) => vec![a],
            Err(e) => { eprintln!("{e}"); std::process::exit(load::USAGE) }
        },
        None => vec![a],
        Some(_) if is_lib(&a) => std::mem::take(&mut libs).into_iter().filter(|f| seen.insert(std::fs::canonicalize(f).unwrap_or_else(|_| f.into()))).collect(),
        Some(list) => {
            // a list that is no file from here is the installed tree's: `@domains/cs/software/code/js/js.files` from any directory
            let here = std::path::PathBuf::from(list);
            let list = match rofl::md::installed_tree().map(|t| t.join(list)) {
                Some(t) if !here.is_file() && t.is_file() => t,
                _ => here,
            };
            let text = std::fs::read_to_string(&list).unwrap_or_else(|e| { eprintln!("{}: {e}", list.display()); std::process::exit(load::USAGE) });
            let dir = list.parent().unwrap_or(std::path::Path::new("")).to_path_buf();
            text.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| dir.join(l).to_string_lossy().into_owned())
                .filter(|f| seen.insert(std::fs::canonicalize(f).unwrap_or_else(|_| f.into()))).collect()
        }
    }).collect::<Vec<String>>()
    // a file read once, where it first stood: a world file's own list named again (a live world started with it) is
    // not its libraries twice
    .into_iter().filter(|f| f.starts_with('-') || !std::path::Path::new(f).is_file() || once.insert(std::fs::canonicalize(f).unwrap_or_else(|_| f.into()))).collect()
}

/// The project's world, for a question that names no file: `.rofl/world.rofl` in this directory or the nearest above
/// it, as git finds `.git`.
fn project_world() -> Option<String> {
    let here = std::env::current_dir().ok()?;
    here.ancestors().map(|d| d.join(".rofl/world.rofl")).find(|w| w.is_file()).map(|w| w.to_string_lossy().into_owned())
}

/// Whether the world asked is the project's: an agent asks it again and again, so its first question leaves it live.
pub static PROJECT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The files of the project's world, where `named` lists every one of them but the world file itself, which says
/// nothing more than what it loads, and what is named beside them. So one world answers however it is named.
fn as_project(named: &[String]) -> Option<(Vec<String>, Vec<String>)> {
    let w = project_world()?;
    let real = |f: &String| std::fs::canonicalize(f).unwrap_or_else(|_| f.into());
    let names: std::collections::HashSet<_> = named.iter().map(real).collect();
    let me = real(&w);
    if !names.contains(&me) && !rofl::md::only_loads(std::path::Path::new(&w)) { return None; }
    let own = listed(vec![w]);
    let held: std::collections::HashSet<_> = own.iter().map(real).collect();
    if held.len() < 2 || !held.iter().all(|f| *f == me || names.contains(f)) { return None; }
    let rest = named.iter().filter(|f| !held.contains(&real(f))).cloned().collect();
    Some((own, rest))
}

/// The function name a question asks by, where it asks by one.
fn name_asked(q: &str) -> Option<&str> {
    const BY_NAME: [&str; 9] = ["callers[code](\"", "callees[code](\"", "uses[code](\"", "defined[code](\"", "effect_why[effect](\"",
        "throw_caught[error](\"", "throw_out[error](\"", "passes[field](\"", "fn_label[flow]("];
    let rest = BY_NAME.iter().find_map(|r| q.trim().strip_prefix(r))?;
    let rest = if q.starts_with("fn_label") { rest.split_once('"')?.1 } else { rest };
    let name = rest.split('"').next()?;
    (!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$')).then_some(name)
}

/// `near_name[code]("x", ..)` is asked with `x` said as a fact, in a file beside the project's world.
fn near_file(q: &str, files: &[String]) -> Option<String> {
    let name = q.trim().strip_prefix("near_name[code](\"")?.split('"').next()?;
    let dir = match project_world() {
        Some(w) => std::path::Path::new(&w).parent()?.to_path_buf(),
        None => {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            files.hash(&mut h);
            std::env::temp_dir().join(format!("rofl-near-{:016x}", h.finish()))
        }
    };
    let file = dir.join("near.rofl");
    let written = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&file, format!("near[search]({name:?}).\n")));
    written.map_err(|e| eprintln!("{}: {e}", file.display())).ok()?;
    Some(file.to_string_lossy().into_owned())
}

/// What `rofl load` hands the mesh engine: a world whose every flag it evaluates; the rest the old engine still does.
fn run(args: Vec<String>) {
    // (the curve cuts the world file's own scans, so it reads the world file before it is named by its files)
    if args.first().is_some_and(|a| a == "explain") && args.iter().any(|a| a.starts_with("--scale")) {
        return scale::main(args[1..].to_vec());
    }
    let named_world = args.iter().any(|a| a.starts_with('@') || a.starts_with("enox://") || a == "world.rofl" || a.ends_with("/world.rofl") || a.ends_with(".world.rofl"));
    let mut args = listed(args);
    let cmd = if args.is_empty() { String::new() } else { args.remove(0) };
    match cmd.as_str() {
        "load" => match args.iter().position(|a| a == "--seed") {
            Some(i) => {
                args.remove(i);
                if i >= args.len() {
                    eprintln!("--seed needs a value");
                    std::process::exit(load::USAGE);
                }
                let path = args.remove(i);
                args.push(path);
                seed::main(args)
            }
            None => load::main(args),
        },
        "ask" | "why" | "whynot" | "excise" => {
            let all = matches!(cmd.as_str(), "why" | "whynot") && args.first().is_some_and(|a| a == "--all");
            if all { args.remove(0); }
            // `rofl why --summary L F...`: the proof as the source lines it touches
            let summary = cmd == "why" && args.first().is_some_and(|a| a == "--summary");
            if summary { args.remove(0); args.push("--summary".into()); }
            if args.is_empty() {
                eprintln!("rofl {cmd} needs the question first, then the files");
                std::process::exit(load::USAGE);
            }
            // a question that names no library and no world is asked of the project's, the files it names after the world's
            let alone = |beside: &[String]| PROJECT.store(beside.iter().all(|a| !std::path::Path::new(a).is_file()), std::sync::atomic::Ordering::Relaxed);
            if !named_world {
                match project_world() {
                    Some(w) => {
                        let world = listed(vec![w]);
                        // (a file of the world named again is the world's)
                        let real = |f: &String| std::fs::canonicalize(f).ok();
                        let held: std::collections::HashSet<_> = world.iter().filter_map(real).collect();
                        let beside: Vec<String> = args.drain(1..).filter(|f| real(f).is_none_or(|r| !held.contains(&r))).collect();
                        alone(&beside);
                        args.extend(world.into_iter().chain(beside));
                    }
                    None if !args.iter().any(|a| std::path::Path::new(a).is_file()) => {
                        eprintln!("rofl {cmd}: no file named, and no .rofl/world.rofl here or above: `rofl scan DIR --out .rofl/code.rofl` writes one");
                        std::process::exit(load::USAGE);
                    }
                    None => {}
                }
            } else if let Some((own, beside)) = as_project(&args[1..]) {
                alone(&beside);
                args.splice(1.., own.into_iter().chain(beside));
            }
            if cmd == "ask" {
                if let Some(f) = near_file(&args[0], &args[1..]) {
                    if !args.contains(&f) { args.push(f); }
                }
            }
            let flag = if all { format!("--{cmd}-all") } else { format!("--{cmd}") };
            args.insert(0, flag);
            load::verb(args)
        }
        "explain" => explain::main(args),
        #[cfg(unix)]
        "down" => kept::down(),
        "mesh" => {
            let _ = rofl::mesh::LEAVES.set(load::keep_left);
            rofl::mesh::main(args)
        }
        "checkpoint" if args.len() > 1 && args[0] == "drop" => {
            let mut refused = false;
            for f in &args[1..] {
                match rofl::mesh::checkpoint::take_out(f) {
                    Ok(n) => eprintln!("{f}: taken out, {:.1} MB freed", n as f64 / 1e6),
                    Err(e) => {
                        eprintln!("rofl checkpoint drop: {e}");
                        refused = true;
                    }
                }
            }
            if refused {
                std::process::exit(load::FILE_REFUSED);
            }
        }
        "serve" => serve::main(args),
        "render" => render::main(args),
        "nb" => nb::main(args),
        #[cfg(feature = "net")]
        "adapter" if (2..=3).contains(&args.len()) && args[0] == "login" => match rofl::login::login(&args[1], args.get(2).map(String::as_str)) {
            Ok(said) => eprintln!("{said}"),
            Err(e) => {
                eprintln!("rofl adapter login: {e}");
                std::process::exit(load::FILE_REFUSED);
            }
        },
        "adapter" if args.len() > 1 && matches!(args[0].as_str(), "mcp" | "openapi") => {
            let url = args[1].starts_with("http://") || args[1].starts_with("https://");
            let (target, keys) = if args[0] == "openapi" || url { (args[1].clone(), &args[2..]) } else { (args[1..].join(" "), &args[args.len()..]) };
            let made = keys.iter().map(|k| rofl::net::declared(k)).collect::<Result<Vec<_>, _>>()
                .and_then(|keys| if args[0] == "mcp" { rofl::mcp::book(&target, &keys) } else { rofl::openapi::book(&target, &keys) });
            match made {
                Ok(book) => print!("{book}"),
                Err(e) => {
                    eprintln!("rofl adapter {}: {e}", args[0]);
                    std::process::exit(load::FILE_REFUSED);
                }
            }
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(load::USAGE);
        }
    }
}

/// mimalloc's `mi_option_purge_delay` (v3, include/mimalloc.h), which its Rust bindings do not name.
const PURGE_DELAY: libmimalloc_sys::mi_option_t = 15;

/// Whether what is freed stays with the process to be used again (under the memory it may use: a page given back is
/// a page faulted in again, about 9 us each on a cloud VM) or goes back to the system at once (near it).
pub fn hold_freed(hold: bool) {
    unsafe { libmimalloc_sys::mi_option_set(PURGE_DELAY, if hold { -1 } else { 0 }) };
    if !hold {
        unsafe { libmimalloc_sys::mi_collect(true) };
    }
}

fn main() {
    hold_freed(true);
    #[cfg(unix)]
    let _ = rofl::engine::LARGE_TO_DISK.set(seed::large_to_disk);
    #[cfg(unix)]
    let _ = rofl::engine::ON_DISK.set(seed::on_disk);
    #[cfg(unix)]
    seed::init_spill();
    rofl::tmp::sweep();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") || args.first().is_some_and(|a| a == "help") {
        println!("{}", help(args.iter().find(|a| !a.starts_with('-') && *a != "help").map_or("rofl", String::as_str)));
        std::process::exit(0);
    }
    if args.first().is_some_and(|a| a == "bugreport") {
        bugreport::main(args[1..].to_vec());
        return;
    }
    let verb = matches!(args.first().map(String::as_str), Some("ask" | "why" | "whynot" | "excise" | "load"));
    memory::watch(verb.then(|| args.iter().any(|a| a == "--json")));
    if matches!(args.first().map(String::as_str), Some("ask" | "why" | "whynot" | "excise")) { progress::tell(); }
    // a panic is the engine's own fault, never a refusal; a run of mesh inside another that ended says how
    if let Err(p) = std::panic::catch_unwind(|| run(args)) {
        match p.downcast::<rofl::mesh::Quit>() {
            Ok(q) => {
                if !q.1.is_empty() {
                    eprintln!("{}", q.1);
                }
                std::process::exit(q.0);
            }
            Err(_) => std::process::exit(load::DEFECT),
        }
    }
    rofl::tmp::leave();
}
