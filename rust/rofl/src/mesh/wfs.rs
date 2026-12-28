//! `semantics(well_founded)`: the alternating fixpoint, as the current engine runs it. Each round is an evaluation of
//! its own (this binary again, `--wfs-round`), whose negations of a concluded relation read the rows the round is given
//! as its assumption: the mean estimate gives the generous one, and the generous the mean, until the mean settles.
//! What the two disagree about is undefined, written as `unknown(Atom)`; the rules that read `unknown` are a level
//! above, run again once the rest has settled with those rows fixed.

use crate::mesh::val::{self, Val};
use crate::mesh::world::{wfs_name, Wfs};
use crate::walk::Node;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

type Rows = BTreeMap<String, (usize, BTreeSet<Vec<Val>>)>;

/// A value's dictionary entry, its parts first, so that the process reading it can name and match it.
fn entry(v: Val, seen: &mut crate::mesh::HashSet<Val>, out: &mut String) {
    let hex = |t: &str| t.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    crate::walk::fold(&mut (seen, out), v, |(seen, out), v| {
        if val::as_int(v).is_some() || !seen.insert(v) {
            return Node::Is(());
        }
        match val::dict().get(v) {
            Some(val::Entry::Atom(t)) => {
                let _ = writeln!(out, "=a\t{}", hex(&t));
            }
            Some(val::Entry::Str(t)) => {
                let _ = writeln!(out, "=s\t{}", hex(&t));
            }
            Some(val::Entry::Func(n, args)) => {
                let of = std::iter::once(&n).chain(&args).map(|x| format!("\t{x:x}")).collect::<String>();
                return Node::In(of, std::iter::once(n).chain(args).collect());
            }
            None => {}
        }
        Node::Is(())
    }, |(_, out), of, _| {
        let _ = writeln!(out, "=f{of}");
    })
}

fn unhex(t: &str) -> String {
    String::from_utf8((0..t.len() / 2).map(|i| u8::from_str_radix(&t[2 * i..2 * i + 2], 16).unwrap()).collect()).unwrap()
}

const MAX_ALTERNATIONS: usize = 10_000;
const MAX_DS_ROUNDS: usize = 1_000;

/// What a round concluded, every relation `rels` names, for the driver to read.
pub fn write<'a, R: AsRef<[Val]> + ?Sized + 'a>(out: &str, rels: impl Iterator<Item = (&'a str, usize, usize, &'a R)>) {
    let mut s = String::new();
    let mut seen = crate::mesh::HashSet::default();
    for (n, a, count, rows) in rels {
        let rows = rows.as_ref();
        if a == 0 {
            if count > 0 {
                s.push_str(n);
                s.push_str("\t0\n");
            }
            continue;
        }
        for row in rows.chunks(a) {
            for v in row {
                entry(*v, &mut seen, &mut s);
            }
            let _ = write!(s, "{n}\t{a}");
            for v in row {
                let _ = write!(s, "\t{v:x}");
            }
            s.push('\n');
        }
    }
    super::put(out, s);
}

fn rows_of(text: &str) -> Rows {
    let mut out = Rows::new();
    let d = val::dict();
    for l in text.lines() {
        let mut it = l.split('\t');
        match l.get(..2) {
            Some("=a") => {
                d.atom(&unhex(it.nth(1).unwrap_or_default()));
                continue;
            }
            Some("=s") => {
                d.str(&unhex(it.nth(1).unwrap_or_default()));
                continue;
            }
            Some("=f") => {
                let vs: Vec<Val> = it.skip(1).map(|v| u64::from_str_radix(v, 16).unwrap()).collect();
                d.func(vs[0], &vs[1..]);
                continue;
            }
            _ => {}
        }
        let (Some(n), Some(a)) = (it.next(), it.next().and_then(|a| a.parse().ok())) else { continue };
        let row: Vec<Val> = it.map(|v| u64::from_str_radix(v, 16).unwrap()).collect();
        out.entry(n.to_string()).or_insert((a, BTreeSet::new())).1.insert(row);
    }
    out
}

fn text_of(rows: &Rows) -> String {
    let mut s = String::new();
    let mut seen = crate::mesh::HashSet::default();
    for (n, (a, rs)) in rows {
        for row in rs {
            for v in row {
                entry(*v, &mut seen, &mut s);
            }
            let _ = write!(s, "{n}\t{a}");
            for v in row {
                let _ = write!(s, "\t{v:x}");
            }
            s.push('\n');
        }
    }
    s
}

fn facts_of(rows: &Rows) -> Vec<(String, usize, Vec<Val>)> {
    // a nullary relation is its presence: one that holds nothing is no fact
    rows.iter().filter(|(_, (a, rs))| *a > 0 || !rs.is_empty()).map(|(n, (a, rs))| (n.clone(), *a, rs.iter().flatten().copied().collect())).collect()
}

/// The facts a round is given: its assumption and what the level below fixed.
pub fn read(f: &str) -> Vec<(String, usize, Vec<Val>)> {
    facts_of(&rows_of(&super::text_of_file(f)))
}

fn round(lower: bool, given: &Rows, n: usize) -> Result<Rows, String> {
    round_by("--wfs-round", lower, given, n)
}

fn round_by(flag: &str, lower: bool, given: &Rows, n: usize) -> Result<Rows, String> {
    let (a, o) = (crate::tmp::at(&format!("mesh{flag}-{n}-in")), crate::tmp::at(&format!("mesh{flag}-{n}-out")));
    super::put(&a, text_of(given));
    let mut argv: Vec<String> = Vec::new();
    let mut args = super::argv();
    let on = flag == "--cells-round" && super::argv().any(|x| x == "--resume");
    while let Some(x) = args.next() {
        match x.as_str() {
            // a world below is fed with the rest of what these rounds are given; any other evaluates it
            "--below" if flag == "--wfs-round" || flag == "--widen-round" || brk!("round_without_below" => true; false) => {
                args.next();
            }
            "--below-of" | "--cells-round" => {
                args.next();
                args.next();
            }
            // (a world taken on runs the rules it was kept with beside what is asked now: the cells are of them all)
            "--asks" if on => {
                args.next();
            }
            // (a round answers this run, which is the one that stays)
            "--live" => {}
            "--socket" => {
                args.next();
            }
            // (the cells are read off the folds of an evaluation: a world taken on folds only the groups a change moved)
            "--resume" | "--resume-beside" | "--hold" | "--churn" if flag == "--cells-round" => {
                args.next();
            }
            "--drop" if flag == "--cells-round" => argv.push("--drop-fresh".into()),
            "--then" if flag == "--cells-round" => argv.extend(args.next()),
            // (a world raised in place evaluates nothing, and a round is asked for what an evaluation says)
            "--raise" => {
                args.next();
            }
            _ => argv.push(x),
        }
    }
    argv.extend([flag.to_string(), a.to_string_lossy().into_owned(), o.to_string_lossy().into_owned()]);
    if lower {
        argv.push("--wfs-lower".into());
    }
    let ok = super::round_run(argv);
    let out = ok.map(|()| rows_of(&super::text_of_file(&o))).map_err(|st| format!("a round {flag} failed ({st})"));
    let _ = std::fs::remove_file(&a);
    let _ = std::fs::remove_file(&o);
    out
}

/// The assumption a round's conclusions make: the rows of each negated relation, under the names negations read.
fn assumption(w: &Wfs, rows: &Rows) -> Rows {
    let mut out: Rows = w.negated.iter().map(|(n, a)| (wfs_name(n), (*a, rows.get(n).map(|x| x.1.clone()).unwrap_or_default()))).collect();
    // what a hole left out of a negated relation is unknown in its assumption too
    for (n, a) in &w.negated {
        if let Some(x) = rows.get(&format!("?{n}")) {
            out.insert(format!("?{}", wfs_name(n)), (*a, x.1.clone()));
        }
    }
    out
}

fn union(a: &Rows, b: &Rows) -> Rows {
    let mut out = a.clone();
    for (n, (ar, rs)) in b {
        out.entry(n.clone()).or_insert((*ar, BTreeSet::new())).1.extend(rs.iter().cloned());
    }
    out
}

/// The alternation from `mean` to its close: the last generous assumption, the generous model and the mean one.
fn alternate(w: &Wfs, lower: bool, mut mean: Rows, fixed: &Rows, n: &mut usize) -> Result<(Rows, Rows, Rows), String> {
    for i in 1..=MAX_ALTERNATIONS {
        *n += 1;
        let g = round(lower, &union(&mean, fixed), *n)?;
        let ga = assumption(w, &g);
        *n += 1;
        let m = round(lower, &union(&ga, fixed), *n)?;
        let next = assumption(w, &m);
        if next == mean {
            eprintln!("well-founded fixpoint settled after {i} alternation(s)");
            return Ok((ga, g, m));
        }
        mean = next;
    }
    Err(format!("wall: budget_exhausted (alternations {MAX_ALTERNATIONS})"))
}

/// What the generous model holds and the mean one does not: undefined.
fn gap(g: &Rows, m: &Rows) -> Vec<(String, Vec<Val>)> {
    let mut out = Vec::new();
    for (rel, (_, rows)) in g {
        if rel.starts_with('$') || rel.starts_with('?') || rel.contains("[$") || rel.contains("$wfs[") || rel.starts_with("unknown[") {
            continue;
        }
        let held = m.get(rel).map(|x| &x.1);
        // one the mean model leaves unknown for a hole is a shrug of that hole, not undefined
        let unk = m.get(&format!("?{rel}")).map(|x| &x.1);
        out.extend(rows.iter().filter(|r| !held.is_some_and(|h| h.contains(*r)) && !unk.is_some_and(|h| h.contains(*r))).map(|r| (rel.clone(), r.clone())));
    }
    out
}

fn unknown_rows(gap: &[(String, Vec<Val>)]) -> Rows {
    let d = val::dict();
    let mut out = Rows::new();
    for (rel, row) in gap {
        let (name, book) = rel.split_once('[').unwrap();
        let atom = if row.is_empty() { d.atom(name) } else { d.func(d.atom(name), row) };
        out.entry(format!("unknown[{}", book)).or_insert((1, BTreeSet::new())).1.insert(vec![atom]);
    }
    out
}

/// The well-founded model's facts to add to the world: the assumption that gives it, its undefined atoms as
/// `unknown` rows, and `edb(unknown)`.
pub fn drive(w: &Wfs, facts: &[(String, usize, Vec<Val>)], fed: &[(String, usize, Vec<Val>)]) -> Result<Vec<(String, usize, Vec<Val>)>, String> {
    let mut base = Rows::new();
    for (n, a, rows) in facts {
        if w.negated.contains_key(n) {
            let e = base.entry(n.clone()).or_insert((*a, BTreeSet::new()));
            if *a == 0 {
                e.1.insert(Vec::new());
            } else {
                e.1.extend(rows.chunks(*a).map(|r| r.to_vec()));
            }
        }
    }
    let lower = !w.cone.is_empty();
    let mut n = 0;
    let mut given = Rows::new();
    for (name, a, rows) in fed {
        let e = given.entry(name.clone()).or_insert((*a, BTreeSet::new()));
        if *a == 0 {
            e.1.insert(Vec::new());
        } else {
            e.1.extend(rows.chunks(*a).map(|r| r.to_vec()));
        }
    }
    let (mut assumed, g, m) = alternate(w, lower, assumption(w, &base), &given, &mut n)?;
    let undefined = gap(&g, &m);
    let mut unknown = unknown_rows(&undefined);
    if lower {
        let (ga, g2, m2) = alternate(w, false, assumption(w, &m), &union(&unknown, &given), &mut n)?;
        let known: BTreeSet<&(String, Vec<Val>)> = undefined.iter().collect();
        let more: Vec<(String, Vec<Val>)> = gap(&g2, &m2).into_iter().filter(|x| !known.contains(x)).collect();
        if let Some((rel, row)) = more.first() {
            let mut key = rel.split_once('[').map(|x| x.0).unwrap_or(rel).to_string();
            if !row.is_empty() {
                key.push('(');
                for (i, v) in row.iter().enumerate() {
                    if i > 0 {
                        key.push(',');
                    }
                    val::dict().show(*v, &mut key);
                }
                key.push(')');
            }
            return Err(format!("program rejected: unknown is read of {key}, which the level that reads unknown leaves undefined"));
        }
        assumed = ga;
        unknown = union(&unknown, &unknown_rows(&more));
    }
    // an undefined atom a negation reads is unknown to it, as a hole's is: what rests on it is left unknown too
    for (rel, (_, rows)) in &unknown {
        let book = rel.trim_start_matches("unknown[");
        for row in rows {
            let (name, args) = match val::dict().get(row[0]) {
                Some(val::Entry::Func(n, a)) => (val::dict().text(n).unwrap_or_default(), a),
                _ => (val::dict().text(row[0]).unwrap_or_default(), Vec::new()),
            };
            let n = format!("{name}[{book}");
            let Some(a) = w.negated.get(&n) else { continue };
            let wn = wfs_name(&n);
            if let Some(x) = assumed.get_mut(&wn) {
                x.1.remove(&args);
            }
            assumed.entry(format!("?{wn}")).or_insert((*a, BTreeSet::new())).1.insert(args);
        }
    }
    let mut out = facts_of(&union(&assumed, &unknown));
    out.push(("edb[main]".to_string(), 1, vec![val::dict().atom("unknown")]));
    Ok(out)
}

/// A world below: boot and `f` evaluated by this binary, and what its own rules conclude (not the rules this world
/// holds too) and what it leaves undefined, as base facts of this one.
/// What a world below the walls cut writes in place of its rows: the relations it feeds.
pub const BELOW_CUT: &str = "$below_cut";

pub fn below(files: &[String], f: &str, ours: &[crate::mesh::plan::RRule]) -> Result<Vec<(String, usize, Vec<Val>)>, String> {
    let (r, o) = (crate::tmp::at("mesh-below-rules"), crate::tmp::at("mesh-below-out"));
    let texts: Vec<&str> = ours.iter().map(|x| x.text.as_str()).collect();
    super::put(&r, texts.join("\n"));
    let mut cmd: Vec<String> = Vec::new();
    let mut args = super::argv();
    // (under the run's walls)
    while let Some(a) = args.next() {
        if matches!(a.as_str(), "-w" | "--space" | "--budget") {
            cmd.extend([a, args.next().unwrap_or_default()]);
        }
    }
    cmd.push("--world".to_string());
    cmd.extend(files.iter().find(|x| x.ends_with("boot.rofl")).cloned());
    cmd.extend([f.to_string(), "--below-of".into(), r.to_string_lossy().into_owned(), o.to_string_lossy().into_owned()]);
    let st = super::round_run(cmd);
    let out = st.map(|()| super::text_of_file(&o)).map_err(|st| format!("the world below did not evaluate ({st})"));
    let _ = std::fs::remove_file(&r);
    let _ = std::fs::remove_file(&o);
    let out = out?;
    // each relation fed is input here, declared so
    let rows = rows_of(&out);
    if let Some((_, cut)) = rows.iter().find(|(n, _)| n.as_str() == BELOW_CUT) {
        // a world below cut by the walls: what it feeds is a hole here, each relation left out below
        let d = val::dict();
        let any = d.atom("$any");
        let holes: Vec<Val> = cut.1.iter().flat_map(|row| {
            let n = row[0];
            let rel = d.text(n).unwrap_or_default();
            let rel = rel.split('[').next().unwrap_or_default();
            [d.func(d.atom("$below"), &[d.atom(rel), any, any]), d.atom("left_out_below")]
        }).collect();
        return Ok(vec![("hole[$kernel]".to_string(), 2, holes)]);
    }
    let names: BTreeSet<&str> = rows.keys().filter_map(|n| n.split_once('[')).map(|x| x.0).collect();
    let mut facts = facts_of(&rows);
    // (what the world below left unknown, as it says it, is not carried)
    facts.retain(|x| !x.0.starts_with('?') || brk!("below_drops_unknown" => false; true));
    // a fact the world below left unknown crosses as an unknown tuple of its relation
    let d = val::dict();
    let mut unknown: std::collections::BTreeMap<String, (usize, Vec<Val>)> = Default::default();
    for (_, a, rs) in facts.iter().filter(|x| x.0 == "unknown[main]" && brk!("below_drops_unknown" => false; true)) {
        for row in rs.chunks(*a.max(&1)) {
            if let Some(val::Entry::Func(f, args)) = d.get(row[0]) {
                let Some(name) = d.text(f) else { continue };
                let e = unknown.entry(format!("?{name}[main]")).or_insert((args.len(), Vec::new()));
                if e.0 == args.len() {
                    e.1.extend(args);
                }
            }
        }
    }
    // each a hole here: what the world below left out, named by where it lives
    facts.extend(unknown.into_iter().map(|(n, (a, rows))| (n, a, rows)));
    let mut holes: Vec<Val> = Vec::new();
    for (n, a, rows) in facts.iter().filter(|x| x.0.starts_with('?') && !x.0.starts_with("??") && x.0.ends_with("[main]")) {
        let rel = n.trim_start_matches('?').trim_end_matches("[main]");
        for row in rows.chunks((*a).max(1)) {
            let row = if *a == 0 { &[][..] } else { row };
            let list = d.list(row);
            holes.extend([d.func(d.atom("$below"), &[d.atom(rel), d.atom("main"), list]), d.atom("left_out_below")]);
        }
    }
    if !holes.is_empty() {
        facts.push(("hole[$kernel]".to_string(), 2, holes));
    }
    facts.push(("edb[main]".to_string(), 1, names.into_iter().filter(|n| !n.starts_with('?')).map(|n| val::dict().atom(n)).collect()));
    Ok(facts)
}

/// An aggregate stratified by its data: each round is given the cells (`$aggv`, read as `$dsv`) the last one sealed
/// and seals them again over what that gave, until they settle. Cells the data layers settle a layer a round; a cell
/// that reads itself in the data never does, and is refused in the program's own words.
pub fn ds_drive(pairs: &[(String, String, usize)], refusal: &str) -> Result<Vec<(String, usize, Vec<Val>)>, String> {
    let mut fed: Rows = pairs.iter().flat_map(|(_, d, a)| [(d.clone(), (*a, BTreeSet::new())), (format!("?{d}"), (*a, BTreeSet::new()))]).collect();
    // cells the data layers settle within one round more than there are cells; past that one reads itself
    let mut most = 0;
    for k in 1..=MAX_ALTERNATIONS {
        if k > most + 2 || k > MAX_DS_ROUNDS {
            break;
        }
        let out = round_by("--ds-round", false, &fed, k)?;
        if let Some(c) = out.get("$ds_cycle").and_then(|x| x.1.iter().next()).and_then(|v| val::dict().text(v[0])) {
            return Err(refusal.replace("in the data a cell reads itself", &format!("in the data the cell reads itself: {c}")));
        }
        let next: Rows = pairs
            .iter()
            .flat_map(|(i, d, a)| [(d.clone(), (*a, out.get(i).map(|x| x.1.clone()).unwrap_or_default())), (format!("?{d}"), (*a, out.get(&format!("?{i}")).map(|x| x.1.clone()).unwrap_or_default()))])
            .collect();
        if next == fed {
            eprintln!("cells stratified by their data settled after {k} round(s)");
            return Ok(facts_of(&fed));
        }
        most = most.max(next.values().map(|x| x.1.len()).sum());
        fed = next;
    }
    Err(refusal.to_string())
}

/// The shrug rows of the world, written by an evaluation of it for the one whose rules read them.
pub fn shrug_round() -> Result<Vec<(String, usize, Vec<Val>)>, String> {
    // an evaluation that is refused or walled writes none: the world itself says why (a file that failed ends the run
    // before this, named)
    Ok(round_by("--shrug-round", false, &Rows::new(), 0).map(|r| facts_of(&r)).unwrap_or_default())
}

/// The cells as facts (why::Why::cells), from an evaluation of the world before them: this tick's, and apart, the
/// `@next` rules' cells the next tick reads. `shrugs` are the rows the rules of the world read.
pub fn cells_round(shrugs: &[(String, usize, Vec<Val>)]) -> Result<Vec<(String, usize, Vec<Val>)>, String> {
    round_by("--cells-round", false, &rows_from(shrugs), 0).map(|r| facts_of(&r))
}

/// The names the cells are written under: this tick's, the lattices' members, what each front
/// dominated, then the next tick's cells.
pub const NOW: usize = 7;
pub const CELLS: [(&str, usize); 11] = [
    ("agg_cell[$kernel]", 3),
    ("agg_sealed[$kernel]", 3),
    ("agg_member[$kernel]", 4),
    ("agg_member_prem[$kernel]", 3),
    ("lattice_member[$kernel]", 4),
    ("lattice_member_prem[$kernel]", 3),
    ("dominated_by[$kernel]", 3),
    ("$next_cell", 3),
    ("$next_sealed", 3),
    ("$next_member", 4),
    ("$next_member_prem", 3),
];

const NARROW_PASSES: usize = 4;

fn key_val(k: &[Val]) -> Val {
    let d = val::dict();
    if k.is_empty() { d.atom("k") } else { d.func(d.atom("k"), k) }
}

fn key_of(v: Val) -> Vec<Val> {
    match val::dict().get(v) {
        Some(val::Entry::Func(_, a)) => a,
        _ => Vec::new(),
    }
}

/// What a widening round writes: the cells it widened, with their values and the ends raised, and in a descent the
/// join of what the rules gave each held cell.
pub fn widen_write(out: &str, prog: &crate::mesh::plan::Program, widened: &[(usize, Vec<Val>, Val, u64)], fresh: &[(usize, Vec<Val>, Val, u64)], faults: &[Val], steps: &[(usize, Vec<Val>, Vec<[Val; 4]>)]) {
    let d = val::dict();
    let w: Vec<Val> = widened.iter().flat_map(|(r, k, v, f)| [d.atom(&prog.rels[*r].name), key_val(k), *v, val::int(*f as i64)]).collect();
    let f: Vec<Val> = fresh.iter().flat_map(|(r, k, v, _)| [d.atom(&prog.rels[*r].name), key_val(k), *v]).collect();
    let faults = faults.to_vec();
    let s: Vec<Val> = steps.iter().flat_map(|(r, k, ss)| ss.iter().enumerate().flat_map(move |(i, x)| [d.atom(&prog.rels[*r].name), key_val(k), val::int(i as i64), x[0], x[1], x[2], x[3]])).collect();
    write(out, [("$widened", 4, w.len() / 4, &w), ("$fresh", 3, f.len() / 3, &f), ("$faults", 2, faults.len() / 2, &faults), ("$wsteps", 7, s.len() / 7, &s)].into_iter());
}

/// The cells a widening round is given to hold, and whether it is a descent.
pub fn widen_given(f: &str) -> (Vec<(String, Vec<Val>, Val)>, bool) {
    let rows = rows_of(&super::text_of_file(f));
    let d = val::dict();
    let cells = rows.get("$frozen").into_iter().flat_map(|x| x.1.iter()).filter_map(|r| Some((d.text(r[0])?, key_of(r[1]), r[2]))).collect();
    (cells, rows.get("$narrowing").is_some_and(|x| !x.1.is_empty()))
}

/// THE DECLARED WIDENING (docs/aggregates.md, "Widening, as built"): a round widens each hull `widen N` after N
/// improvements along its recursion; then descents, each a round holding the widened cells at their values, bring
/// an end the widening raised down to what the rules give from them, until nothing moves. The cells and the
/// values they closed on, which the world then holds unknown.
pub type Marks = Vec<(String, Vec<Val>, (Vec<[Val; 4]>, Vec<[Val; 3]>))>;
pub type Widened = (Vec<(String, Vec<Val>, Val)>, Vec<Val>, Marks);

pub fn widen_drive(fed: &[(String, usize, Vec<Val>)]) -> Result<Widened, String> {
    use crate::mesh::join::{interval, iv, narrow_iv};
    let d = val::dict();
    let below = rows_from(fed);
    let out = round_by("--widen-round", false, &below, 0)?;
    let faults: Vec<Val> = out.get("$faults").into_iter().flat_map(|x| x.1.iter().flatten().copied()).collect();
    let mut steps: BTreeMap<(String, Vec<Val>), BTreeMap<i64, [Val; 4]>> = BTreeMap::new();
    for r in out.get("$wsteps").into_iter().flat_map(|x| x.1.iter()) {
        if let (Some(n), Some(i)) = (d.text(r[0]), val::as_int(r[2])) {
            steps.entry((n, key_of(r[1]))).or_default().insert(i, [r[3], r[4], r[5], r[6]]);
        }
    }
    let mut narrowed: BTreeMap<(String, Vec<Val>), Vec<[Val; 3]>> = BTreeMap::new();
    let mut cells: Vec<(String, Vec<Val>, (i128, i128), (bool, bool))> = Vec::new();
    for r in out.get("$widened").into_iter().flat_map(|x| x.1.iter()) {
        let (Some(n), Some(x), Some(f)) = (d.text(r[0]), interval(r[2]), val::as_int(r[3])) else { continue };
        cells.push((n, key_of(r[1]), x, (f & 1 != 0, f & 2 != 0)));
    }
    for pass in 1..=brk!("narrow_off" => 0; NARROW_PASSES) {
        if cells.is_empty() {
            break;
        }
        let mut given = below.clone();
        given.insert("$frozen".into(), (3, cells.iter().map(|(n, k, x, _)| vec![d.atom(n), key_val(k), iv(x.0, x.1)]).collect()));
        given.insert("$narrowing".into(), (1, BTreeSet::from([vec![val::int(1)]])));
        let out = round_by("--widen-round", false, &given, pass)?;
        let fresh: crate::mesh::HashMap<(String, Vec<Val>), (i128, i128)> =
            out.get("$fresh").into_iter().flat_map(|x| x.1.iter()).filter_map(|r| Some(((d.text(r[0])?, key_of(r[1])), interval(r[2])?))).collect();
        let mut moved = false;
        for (n, k, x, raised) in cells.iter_mut() {
            let Some(f) = fresh.get(&(n.clone(), k.clone())) else { continue };
            let next = narrow_iv(*x, *f, *raised);
            if next != *x {
                narrowed.entry((n.clone(), k.clone())).or_default().push([iv(x.0, x.1), iv(f.0, f.1), iv(next.0, next.1)]);
            }
            moved |= next != *x;
            *x = next;
        }
        if !moved {
            break;
        }
    }
    let marks = cells.iter().map(|(n, k, _, _)| {
        let c = (n.clone(), k.clone());
        (n.clone(), k.clone(), (steps.get(&c).map(|m| m.values().copied().collect()).unwrap_or_default(), narrowed.get(&c).cloned().unwrap_or_default()))
    }).collect();
    Ok((cells.into_iter().map(|(n, k, x, _)| (n, k, iv(x.0, x.1))).collect(), faults, marks))
}

fn rows_from(facts: &[(String, usize, Vec<Val>)]) -> Rows {
    let mut out = Rows::new();
    for (name, a, rows) in facts {
        let e = out.entry(name.clone()).or_insert((*a, BTreeSet::new()));
        if *a == 0 {
            e.1.insert(Vec::new());
        } else {
            e.1.extend(rows.chunks(*a).map(|r| r.to_vec()));
        }
    }
    out
}
