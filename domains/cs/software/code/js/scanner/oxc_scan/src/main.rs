// oxc_scan — JS/TS source through oxc, its tree as facts in the [ast_oxc] perspective, without judgement.
//
//   oxc_scan DIR [FILE...] [--out OUT] [--no-start] [--skip GLOB]... [--twins]  every JS/TS file under DIR but those a glob skips
//                                      (or the FILEs alone, paths from DIR; `-` reads them from
//                                      stdin, a zero byte between two, and looks into no folder), facts on stdout, the same bytes
//                                      for the same tree; a file oxc refuses, or that cannot be read, is
//                                      named on stderr and in a line `-- refused: PATH: why`, and the exit code is 2
//
// The tree is oxc_ast's own (the Rust structs, not oxc's ESTree output), read through the Debug that oxc derives on
// every node, so nothing is chosen by hand: a struct with a span is a node, its struct name the kind, its field names
// the fields; an enum wrapper names the variant when it is not the struct's own name.
//
//   node[ast_oxc](Id, Kind, File)                one per oxc node
//   line[ast_oxc](Id, Line)                      the line it starts on
//   end[ast_oxc](Id, Line)                       the line it ends on, for a node that declares (a function, a class, ...)
//   start[ast_oxc](Id, Offset)                   where it starts, in UTF-16 code units as a JS parser counts (left out by --no-start:
//                                                every edit above a node moves it, and only the parity check reads it)
//   child[ast_oxc](Parent, Field, Index, Child)  the tree; Index over the raw Vec, a None keeps its place
//   attr[ast_oxc](Id, Key, Value)                every scalar (--no-start: only the READ ones); a struct without span flattened as key_member
//   file[ast_oxc](RootId, File)                  one per parsed file
//   parse_error[ast_oxc](File, Message)          instead of all of the above when oxc reports an error
//
// Ids as scanners/js_ast.ts makes them: the file's prefix and a hash of the parent's id and the child's step (its
// name when it has one, its shallow shape in a list, its field when single), so a node keeps its id when code is
// added above it; the program itself is `<prefix>root`. Semantic slots (node_id, scope_id, symbol_id, reference_id) and the source text are left out.
#[path = "../../../../twins/twins.rs"]
mod twins;
#[path = "../../../../graph/scanner/skip.rs"]
mod skip;

use oxc_scan::{q, scan, set_no_start, to_columns, P};
use skip::skipped;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

const TWINS: twins::Words = twins::Words {
    blocks: &["block_statement", "function_body", "program"],
    lists: &["body", "statements"],
    branch: ["if_statement", "test", "consequent", "alternate"],
    binary: &["logical_expression"],
    both: &["And", "Or"],
    wraps: &["parenthesized_expression", "expression_statement"],
    skip: &["comment"],
};

/// `refused`: the folders that cannot be read, each with why.
/// `left` counts the sources by their name that are no code of the project's: declarations and minified files.
fn walk(root: &Path, dir: &str, skip: &[String], files: &mut Vec<String>, dirs: &mut Vec<String>, left: &mut usize, refused: &mut Vec<(String, String)>) {
    dirs.push(dir.to_string());
    let mut es: Vec<_> = match std::fs::read_dir(root.join(dir)) {
        Ok(es) => es.filter_map(|e| e.ok()).collect(),
        Err(e) => return refused.push((dir.to_string(), e.to_string())),
    };
    es.sort_by_key(|e| e.file_name());
    for e in es {
        let name = e.file_name().to_string_lossy().to_string();
        let rel = if dir.is_empty() { name.clone() } else { format!("{dir}/{name}") };
        if skipped(&rel, skip) {
            continue;
        }
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if name != "node_modules" && !name.starts_with('.') {
                walk(root, &rel, skip, files, dirs, left, refused);
            }
        } else if [".js", ".ts", ".tsx", ".mjs", ".cjs", ".jsx", ".mts", ".cts"].iter().any(|x| name.ends_with(x)) {
            if [".d.ts", ".d.mts", ".d.cts", ".min.js"].iter().any(|x| name.ends_with(x)) {
                *left += 1;
            } else {
                files.push(rel);
            }
        }
    }
}

/// The cores this process may use, and no more than `ROFL_JOBS`, as the engine takes them.
fn cores() -> usize {
    let given = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::env::var("ROFL_JOBS").ok().and_then(|v| v.parse::<usize>().ok()).filter(|&n| n > 0).map_or(given, |n| n.min(given))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--no-start") {
        args.remove(i);
        set_no_start();
    }
    let same = args.iter().position(|a| a == "--twins").map(|i| args.remove(i)).is_some();
    let columns = args.iter().position(|a| a == "--columns").map(|i| args.remove(i)).is_some();
    let out = args.iter().position(|a| a == "--out").map(|i| {
        args.remove(i);
        args.remove(i)
    });
    let mut skip = Vec::new();
    while let Some(i) = args.iter().position(|a| a == "--skip") {
        args.remove(i);
        skip.push(args.remove(i));
    }
    if args.is_empty() {
        eprintln!("usage: oxc_scan DIR [FILE...] [--out OUT] [--skip GLOB]... [--twins]");
        std::process::exit(1);
    }
    let root = Path::new(&args[0]);
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    let mut left = 0;
    let mut refused = Vec::new();
    let told = args.len() == 2 && args[1] == "-";
    if told {
        let names = std::io::read_to_string(std::io::stdin()).expect("the names of the files are text");
        files = names.split('\0').filter(|n| !n.is_empty()).map(String::from).collect();
    } else {
        walk(root, "", &skip, &mut files, &mut dirs, &mut left, &mut refused);
    }
    if let Some((_, why)) = refused.iter().find(|r| r.0.is_empty()) {
        eprintln!("oxc_scan: {}: {why}", root.display());
        std::process::exit(1);
    }
    for r in &mut refused {
        r.1 = format!("refused, it cannot be read: {}", r.1);
    }
    let parsed: Vec<String> = if args.len() > 1 && !told { args[1..].to_vec() } else { files };
    let mut w: Box<dyn std::io::Write> = match &out {
        Some(o) => Box::new(std::io::BufWriter::new(std::fs::File::create(o).unwrap())),
        None => Box::new(std::io::BufWriter::new(std::io::stdout().lock())),
    };
    let abs = std::fs::canonicalize(root).unwrap();
    if columns {
        writeln!(w, "-- rofl columns 1").unwrap();
    }
    for f in parsed.iter().chain(dirs.iter()) {
        writeln!(w, "-- reads: {}", abs.join(f).display()).unwrap();
    }

    let next = AtomicUsize::new(0);
    let workers = cores();
    let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, Result<String, (String, String)>)>(workers * 4);
    for (d, why) in &refused {
        writeln!(w, "-- refused: {d}: {why}").unwrap();
    }
    let mut facts = 0usize;
    std::thread::scope(|sc| {
        for _ in 0..workers {
            let tx = tx.clone();
            let (next, parsed) = (&next, &parsed);
            sc.spawn(move || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(f) = parsed.get(i) else { break };
                let r = match std::fs::read_to_string(root.join(f)) {
                    Ok(src) => scan(&src, f).map_err(|t| (t, "refused by oxc".to_string())),
                    // (a link to nothing, bytes that are no text)
                    Err(e) => Err((format!("parse_error[{P}]({}, {}).\n", q(f), q(&e.to_string())), format!("refused, it cannot be read: {e}"))),
                };
                let r = if same { r.map(|t| twins::of(&t, &TWINS)) } else { r };
                let r = if columns { r.map(|t| to_columns(&t).expect("the scanner reads its own facts")).map_err(|(t, why)| (to_columns(&t).expect("the scanner reads its own facts"), why)) } else { r };
                if tx.send((i, r)).is_err() {
                    break;
                }
            });
        }
        drop(tx);
        // in the order of the files, whatever order the workers finish in
        let mut pending = BTreeMap::new();
        let mut at = 0;
        for (i, r) in rx {
            pending.insert(i, r);
            while let Some(r) = pending.remove(&at) {
                let text = match r {
                    Ok(t) => t,
                    Err((t, why)) => {
                        refused.push((parsed[at].clone(), why));
                        t
                    }
                };
                facts += if columns { text.lines().filter(|l| l.starts_with("R ")).map(|l| l.rsplit(' ').next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(0)).sum() } else { text.bytes().filter(|&b| b == b'\n').count() };
                w.write_all(text.as_bytes()).unwrap();
                // (after its own facts: what reads the column form takes a file's lines from its table to the next)
                if let Some((f, why)) = refused.last().filter(|(f, _)| *f == parsed[at]) {
                    writeln!(w, "-- refused: {f}: {why}").unwrap();
                }
                at += 1;
            }
        }
    });
    w.flush().unwrap();
    for (f, why) in &refused {
        eprintln!("{f}: {why}");
    }
    if !told {
        eprintln!("{} files, {facts} facts{}", parsed.len(), out.map(|o| format!(" -> {o}")).unwrap_or_default());
    }
    if left > 0 && args.len() == 1 {
        eprintln!("not scanned: {left} files of declarations (.d.ts) or minified (.min.js)");
    }
    if !refused.is_empty() {
        std::process::exit(2);
    }
}

