//! A WORLD KEPT TO BE TAKEN ON BY DELTA: beside its rows, a kept world holds the workers' sets as the fixpoint left
//! them (rows, derivations, rows a change took out), the facts it was given and the rules it ran. A later run over
//! the same rules gives the sets back to its workers, makes the arrangements again from their rows, and evaluates
//! only the change of the given facts (eval::epoch_pass), as a world kept live does; the file is then written
//! again as the change left it.

use super::plan::Program;
use super::store::{Set, Words};
use super::val;

const MAGIC: u64 = u64::from_le_bytes(*b"meshsttA");
/// The state of a world that keeps no derivations: its rows are the image's, and here is only what they do not say.
const ROWS: u64 = u64::from_le_bytes(*b"meshrow4");

/// The forms the derivations of `sets` are told by: this program's, and after them those of rules gone (form::Moves).
fn forms<'a>(prog: &'a Program, sets: impl Iterator<Item = &'a Set>) -> &'a super::form::Forms {
    sets.map(|s| &*s.forms).fold(&*prog.forms, |a, b| if b.len() > a.len() { b } else { a })
}

pub type Facts = Vec<(String, usize, Vec<u64>)>;

/// The facts a change may bring whatever the world holds: a world of 300 000 took so many by delta in 1.5 s, as it is
/// evaluated anew (facts/gates.rofl).
const MANY_NEWS: usize = 100_000;

/// Whether `news` facts come dearer by delta than the world of `held` facts with them is evaluated anew: they do past a
/// quarter of it.
pub fn too_many(news: usize, held: usize) -> bool {
    news > MANY_NEWS && news * 4 > held
}

/// Whether the `over` facts a change put in doubt, `rec` of them of recursions, come dearer by delta than the world of
/// `held` facts is evaluated anew: one is asked by all that reads it, looked for and concluded again, some thirty times
/// what it took to conclude it, and twice that in a recursion, where how many more are to come is not known before the last.
pub fn too_wide(over: usize, rec: usize, held: usize) -> bool {
    brk!("a_wave_never_ends" => false; over > WIDE && (over + rec) * 30 > held)
}

/// The facts of a worker put in doubt whatever its world holds: a world taken up again costs seconds, and so do they.
const WIDE: usize = 500_000;

/// What the run of a change says where it is dearer than the world evaluated anew.
pub const DEARER: &str = "dearer by delta than anew";

/// What a worker holds beside its sets that a change reads: of a fact of a recursion, the derivation it stands
/// on (eval::Cx::founded); of each group it folded, the value it gave (eval::Cx::folded).
#[derive(Default, Clone)]
pub struct Held {
    pub founded: crate::mesh::HashMap<u64, u64>,
    pub folded: crate::mesh::HashMap<(usize, Vec<u64>), Vec<u64>>,
    /// Of each group of a threshold, the members it counts (eval::Cx::counts).
    pub counts: crate::mesh::HashMap<(usize, Vec<u64>), i64>,
    /// Where the rules are not the ones the world was kept by: the rows a derivation of which a rule gone made,
    /// and a plan of each rule come (eval::Cx::removed, eval::Cx::fresh). Never kept.
    pub removed: Vec<(u32, u32)>,
    pub fresh: Vec<usize>,
    /// Of each relation no layer reads any more, its rows counted and hashed (eval::Cx::gone): a run taken up from a
    /// layer (mesh/checkpoint.rs). Never kept.
    pub gone: Vec<Option<(usize, u64)>>,
}

pub struct State {
    pub base: Facts,
    /// Those of the facts given that lie in the image, no rule concluding their relations.
    pub lies: Vec<(String, usize, &'static [u64])>,
    pub sets: Vec<Vec<Set>>,
    pub held: Vec<Held>,
    /// The rules come and gone since the world was kept.
    pub rules: (usize, usize),
    /// Of each relation, the rows a hole left unknown.
    pub unknown: Facts,
}

/// What a world holds unknown, kept beside the facts given under names no relation has: each relation's rows with `?` before
/// its name, the rules that met a fault, which a change runs again, and the lattice cells held unknown, which it derives again.
pub fn unknown_facts(prog: &Program, unk: &[(usize, Vec<u64>)]) -> Facts {
    use std::sync::atomic::Ordering::Relaxed;
    let last = *prog.said_anew.lock().unwrap();
    let mut out: Facts = unk.iter().map(|(r, rows)| (format!("?{}", prog.rels[*r].name), prog.rels[*r].arity, rows.clone())).collect();
    let faulted: Vec<u64> = prog.rules.iter().zip(&prog.faulted_at).filter(|(_, at)| at.load(Relaxed) > last).map(|(r, _)| val::dict().atom(&instance(prog, r))).collect();
    if !faulted.is_empty() {
        out.push((FAULTED.into(), 1, faulted));
    }
    let hold = prog.hold.lock().unwrap();
    let mut held: std::collections::BTreeMap<usize, Vec<&Vec<u64>>> = Default::default();
    if hold.at > 0 { hold.back.iter().for_each(|(r, k)| held.entry(*r).or_default().push(k)) } else { prog.held_holes.iter().for_each(|(r, k)| held.entry(*r).or_default().push(k)) }
    out.extend(held.into_iter().map(|(r, mut keys)| {
        keys.sort_unstable();
        (format!("{CELLS}{}", prog.rels[r].name), prog.rels[r].arity - 1, keys.into_iter().flatten().copied().collect())
    }));
    if super::delta::holds_deep(prog) {
        out.push((UNSAID.into(), 1, Vec::new()));
    }
    out
}
const FAULTED: &str = "?$faulted";
const UNSAID: &str = "?$unsaid";
const CELLS: &str = "?$cells ";

impl State {
    /// The facts the world was given.
    pub fn given(&self) -> Vec<(&str, usize, &[u64])> {
        self.base.iter().map(|(n, a, rows)| (n.as_str(), *a, rows.as_slice())).chain(self.lies.iter().map(|(n, a, rows)| (n.as_str(), *a, *rows))).collect()
    }

    /// The unknowns kept among the facts given, taken from them: why a change can not say them again, where it can not.
    pub fn tell_unknown(&mut self, prog: &Program) -> Result<(), String> {
        let (unknown, base): (Facts, Facts) = std::mem::take(&mut self.base).into_iter().partition(|f| f.0.starts_with('?'));
        self.base = base;
        let d = val::dict();
        for (name, a, rows) in unknown {
            let deep = name == UNSAID || prog.rel_ix.get(&(name[1..].to_string(), a)).is_some_and(|&r| prog.deep[r]);
            if deep {
                return Err(super::delta::why_deep(prog).into());
            }
            if name == FAULTED {
                let texts: std::collections::HashSet<String> = rows.iter().filter_map(|v| d.text(*v)).collect();
                for (_, at) in prog.rules.iter().zip(&prog.faulted_at).filter(|(r, _)| texts.contains(&instance(prog, r))) {
                    at.store(1, std::sync::atomic::Ordering::Relaxed);
                }
                continue;
            }
            if let Some(r) = name.strip_prefix(CELLS) {
                let Some(&rel) = prog.rel_ix.get(&(r.to_string(), a + 1)).filter(|&&r| a > 0 && !prog.deep[r]) else { return Err(super::delta::why_deep(prog).into()) };
                let back = rows.chunks(a).map(|k| (rel, k.to_vec()));
                let mut hold = prog.hold.lock().unwrap();
                let back = hold.back.iter().cloned().chain(back).collect();
                *hold = std::sync::Arc::new(super::plan::Hold { at: 1, back, ..Default::default() });
                continue;
            }
            super::label::read_back(&rows);
            self.unknown.push((name[1..].to_string(), a, rows));
        }
        Ok(())
    }
}

/// How a relation is held beside its rows: the order of a lattice, the tree a closure is walked over.
pub fn kind(prog: &Program, r: &super::plan::Rel) -> String {
    // (a derivation through a walked closure names the tree by its place)
    r.tree.map_or_else(|| r.lat.clone().unwrap_or_default(), |t| format!("tree {t} {}", prog.rels[prog.trees[t].of].name))
}

/// The program a state was kept by: its relations and its rules, as words.
pub fn shape(prog: &Program, out: &mut Vec<u64>) {
    out.push(prog.rels.len() as u64);
    for r in &prog.rels {
        text(out, &r.name);
        out.push(r.arity as u64);
        text(out, &kind(prog, r));
    }
    out.push(prog.rules.len() as u64);
    for r in &prog.rules {
        text(out, &instance(prog, r));
    }
}

/// A rule as it is kept: its text and the relation it concludes in this instance of it, since a rule over any book
/// (`p[?B]`) runs once a book under one text. One of a counting tag concludes the tag's derivations (`p@count`) and
/// multiplies the tags it reads, by the words that say neither where a tag is gone.
pub fn instance(prog: &Program, r: &super::plan::Rule) -> String {
    let of = &prog.rels[r.head.rel];
    let tagged = |k: usize| prog.rel_ix.contains_key(&(prog.rels[k].name.replacen('[', "@count[", 1), prog.rels[k].arity + 1));
    let read: Vec<String> = if of.name.contains("@count[") { r.body.iter().enumerate().filter(|(_, b)| matches!(b, super::plan::B::Pos(a) if tagged(a.rel))).map(|(i, _)| i.to_string()).collect() } else { Vec::new() };
    let counts = if read.is_empty() { String::new() } else { format!(" @count {}", read.join(",")) };
    format!("{}{counts} @{}/{}", r.text, of.name, of.arity)
}

/// Why a world cannot be kept to be taken on by delta, where it cannot.
pub fn refused(prog: &Program) -> Option<&'static str> {
    if !prog.widen.is_empty() {
        return Some("it widens a lattice");
    }
    if !prog.ds.is_empty() {
        return Some("it says what it does not know");
    }
    if !prog.doms.is_empty() {
        return Some("it holds a dominance");
    }
    if prog.derived_by.is_some() {
        return Some("it reads its derivations as facts");
    }
    None
}

pub fn text(out: &mut Vec<u64>, s: &str) {
    out.push(s.len() as u64);
    out.extend(s.as_bytes().chunks(8).map(|c| {
        let mut w = [0u8; 8];
        w[..c.len()].copy_from_slice(c);
        u64::from_le_bytes(w)
    }));
}

/// The state's words: every value its rows name, the facts given, each worker's sets. None where neither the memory nor
/// the disk has room for them.
pub fn encode(prog: &Program, base: &Facts, sets: &[Vec<Set>], held: &[Held]) -> Option<Vec<u64>> {
    let sets: Vec<&[Set]> = sets.iter().map(|s| s.as_slice()).collect();
    // (a column grown by doubling asks for a block of twice what it holds beside the one it leaves: 28 GB for a state
    // of 14; the values, whose words are not counted before they are written, are the last sixteenth)
    let words = sets.iter().flat_map(|s| s.iter()).map(|s| s.words() + 2 * s.n).sum::<usize>() + base.iter().map(|b| b.2.len()).sum::<usize>();
    let mut out: Vec<u64> = Vec::new();
    if !super::spill::room_for(words * 8) || crate::arena::refusable(|| out.try_reserve_exact(words + words / 16)).is_err() {
        return None;
    }
    let mut places = Vec::new();
    put(prog, base, &sets, &held.iter().collect::<Vec<_>>(), true, &mut |w| out.extend_from_slice(w), &mut places);
    // (then where each set lies and where the index begins, read by a walk in place without reading the sets)
    let at = out.len() as u64;
    let mut index = Index::new(sets.iter().flat_map(|s| s.iter()).map(|s| s.n).sum());
    sets.iter().enumerate().for_each(|(w, sh)| sh.iter().enumerate().for_each(|(rel, s)| index.add(w, rel, s)));
    index.put(&mut |w| out.extend_from_slice(w));
    let table = out.len() as u64;
    out.push(at);
    out.extend(places.iter().flat_map(|r| [r.start as u64, r.len() as u64]));
    out.push(table);
    Some(out)
}

/// Whether the facts given of `r` are kept beside its rows, which do not say them: a rule concludes it too.
fn beside(ruled: &crate::mesh::HashSet<usize>, prog: &Program, f: &(String, usize, Vec<u64>)) -> bool {
    f.0.ends_with("[$kernel]") || prog.rel_ix.get(&(f.0.clone(), f.1)).is_none_or(|r| ruled.contains(r))
}

/// The words of the state of a world that keeps no derivations: the program, and the facts given that its rows do not
/// tell from those concluded. The rest is read from the rows kept (`of_rows`).
///
/// Each relation's rows are said by the worker that held them, `order` one after another, with what each fact of a
/// recursion stands on: a run of as many workers reads them where they lie. Nothing is said of one whose `rows` in the
/// image are not its sets' rows.
pub fn rows_state(prog: &Program, base: &Facts, sets: &[Vec<Set>], order: &[usize], rows: &dyn Fn(usize) -> usize) -> Vec<u64> {
    let ruled = prog.rules.iter().map(|r| r.head.rel).collect();
    let mut out = vec![ROWS, 0, sets.len() as u64];
    shape(prog, &mut out);
    for (r, x) in prog.rels.iter().enumerate() {
        let of: Vec<(usize, &Set)> = order.iter().filter_map(|&w| Some((w, sets.get(w)?.get(r)?))).collect();
        if x.lat.is_some() || x.arity == 0 || of.iter().map(|(_, s)| s.n - s.dead_n).sum::<usize>() != rows(r) {
            out.push(0);
            continue;
        }
        out.push(of.len() as u64);
        out.extend(of.iter().flat_map(|(w, s)| [*w as u64, (s.n - s.dead_n) as u64]));
        let told = of.iter().all(|(_, s)| s.first.is_some());
        out.push(told as u64);
        if told {
            let first: Vec<u16> = of.iter().flat_map(|(_, s)| (0..s.n).filter(|&i| !s.dead(i)).map(|i| s.first.as_ref().unwrap().get(i))).collect();
            out.extend(first.chunks(4).map(|c| c.iter().rev().fold(0u64, |a, &x| a << 16 | x as u64)));
        }
    }
    let (own, rest): (Vec<_>, Vec<_>) = base.iter().partition(|f| beside(&ruled, prog, f));
    out.push(rest.len() as u64);
    for (n, a, _) in rest {
        text(&mut out, n);
        out.push(*a as u64);
    }
    out.push(own.len() as u64);
    for (n, a, rows) in own {
        text(&mut out, n);
        out.extend([*a as u64, rows.len() as u64]);
        out.extend(rows);
    }
    // (the image tells the values its rows name: these are named by none)
    let mut vals = Vec::new();
    name_values(base.iter().filter(|f| f.0.starts_with('?')).flat_map(|f| f.2.iter()), &mut vals);
    out.push(vals.len() as u64);
    out.extend(vals);
    out[1] = super::image::sum(&out[2..]);
    out
}

/// The sets of a world kept without its derivations, each relation's rows where the image holds them, for a walk that
/// seeks what it asks (mesh/sought.rs); an error where the world was kept by another program or holds an unknown. What
/// was given of a relation rules conclude too is told by `Program::given`.
pub fn rows_in_place(prog: &Program, img: &super::image::Image) -> Result<(Vec<Set>, Vec<(usize, Vec<u64>)>), String> {
    let mut c = Cursor(img.state_in_place(), 3);
    let mut mine = Vec::new();
    shape(prog, &mut mine);
    if !c.0.get(c.1..).is_some_and(|ws| ws.starts_with(&mine)) {
        return Err("it was kept by other rules".into());
    }
    c.1 += mine.len();
    img.whole_of(|_| true)?;
    let mut sets = Vec::with_capacity(prog.rels.len());
    for (r, x) in prog.rels.iter().enumerate() {
        let k = c.word()? as usize;
        c.take(2 * k)?;
        let n = img.rows_at(r);
        let told = if k > 0 && c.word()? == 1 { Some(c.take(n.div_ceil(4))?) } else { None };
        let first = told.map(|at| super::store::Firsts::kept(&c.0[at.start..], 0, n));
        sets.push(if x.arity > 0 { Set::in_place(x.arity, img.at_in_place(r), first) } else {
            let mut s = Set::new(0);
            if n > 0 { s.insert(&[]); }
            s
        });
    }
    let mut unknown = Vec::new();
    for _ in 0..c.word()? {
        c.text()?;
        c.word()?;
    }
    for _ in 0..c.word()? {
        let (n, a, len) = (c.text()?, c.word()? as usize, c.word()? as usize);
        let rows = c.take(len)?;
        let rel = |n: &str| prog.rel_ix.get(&(n.to_string(), a)).copied();
        if n == UNSAID {
            return Err(super::delta::why_deep(prog).into());
        } else if let Some(u) = n.strip_prefix('?') {
            unknown.extend(rel(u).map(|r| (r, c.0[rows].to_vec())));
        } else if let Some(r) = rel(&n) {
            super::eval::give(prog, r, &c.0[rows]);
        }
    }
    let vals = c.word()? as usize;
    let vals = c.take(vals)?;
    val::dict().define(&c.0[vals]);
    unknown.iter().for_each(|(_, rows)| super::label::read_back(rows));
    Ok((sets, unknown))
}

/// The state of a world kept without its derivations: each worker's sets made of the rows the image holds, and what
/// was folded and counted read off them.
pub fn of_rows(prog: &Program, workers: usize, img: &super::image::Image) -> Result<State, String> {
    use super::eval::group_owner;
    let mut c = Cursor(img.state_in_place(), 2);
    let by = c.word()? as usize;
    let mut rels = Vec::new();
    for _ in 0..c.word()? {
        let r = (c.text()?, c.word()? as usize);
        let held = c.text()?;
        if prog.rel_ix.get(&r).is_some_and(|&k| kind(prog, &prog.rels[k]) != held) {
            return Err(format!("{} is held otherwise now: a lattice or a walked closure, of another order or tree, or none", r.0));
        }
        rels.push(r);
    }
    let rules: Vec<String> = (0..c.word()?).map(|_| c.text()).collect::<Result<_, _>>()?;
    // where the rows of each relation lie, worker by worker, and what they stand on
    let mut parts: Vec<Option<(Vec<(usize, usize)>, std::ops::Range<usize>)>> = Vec::with_capacity(rels.len());
    for r in 0..rels.len() {
        let k = c.word()? as usize;
        if k == 0 {
            parts.push(None);
            continue;
        }
        let of: Vec<(usize, usize)> = (0..k).map(|_| Ok::<_, String>((c.word()? as usize, c.word()? as usize))).collect::<Result<_, _>>()?;
        let n = of.iter().map(|x| x.1).sum::<usize>();
        let first = if c.word()? == 1 { c.take(n.div_ceil(4))? } else { 0..0 };
        parts.push((by == workers && n == img.rows_at(r) && of.iter().all(|x| x.0 < workers)).then_some((of, first)));
    }
    // (a relation gone has its place held for it, mod.rs)
    if rels.iter().enumerate().any(|(i, r)| prog.rels.get(i).is_none_or(|x| x.name != format!("$was{i}") && (x.name != r.0 || x.arity != r.1))) {
        return Err("its relations are placed otherwise".into());
    }
    // (rows read where they lie are looked through as they are first read)
    let dealt: std::collections::HashSet<&str> = (0..prog.rels.len()).filter(|&r| parts.get(r).is_some_and(Option::is_none)).map(|r| img.name_at(r)).collect();
    img.whole_of(|n| dealt.contains(n))?;
    let moved = moved(prog, &rels, &rules)?;
    // (what stands of a lattice's cell is told by the derivations it held on the way)
    if let Some(&r) = moved.lost.iter().find(|&&r| prog.rels[r].lat.is_some() || prog.rels[r].thr.is_some()) {
        return Err(format!("a rule gone concluded {}, a lattice or a threshold", prog.rels[r].name));
    }
    let at = |n: &str, a: usize| rels.iter().position(|r| r.0 == n && r.1 == a);
    let (mut base, mut lies) = (Vec::new(), Vec::new());
    for _ in 0..c.word()? {
        let (n, a) = (c.text()?, c.word()? as usize);
        if let Some(r) = at(&n, a) {
            lies.push((n, a, img.at_in_place(r)));
        }
    }
    for _ in 0..c.word()? {
        let (n, a, len) = (c.text()?, c.word()? as usize, c.word()? as usize);
        let rows = c.take(len)?;
        base.push((n, a, c.0[rows].to_vec()));
    }
    let vals = c.word()? as usize;
    let vals = c.take(vals)?;
    val::dict().define(&c.0[vals]);
    // (what a rule of a lattice's own recursion read of the values it held on the way is not told by its rows; that it
    // held one is)
    let of_way = |x: &super::plan::Rule, a: &super::plan::Atom| a.rel != x.head.rel && prog.rels[a.rel].lat.is_some() && prog.rels[a.rel].stratum == x.stratum && !super::plan::only_there(x, a);
    if let Some(x) = prog.rules.iter().find(|x| x.body.iter().any(|b| matches!(b, super::plan::B::Pos(a) if of_way(x, a)))) {
        return Err(format!("a rule reads the value of a lattice of its own recursion: {}", x.text));
    }
    let kept: Vec<bool> = (0..prog.rels.len()).map(|r| r < rels.len()).collect();
    let deal: Vec<bool> = (0..prog.rels.len()).map(|r| r < rels.len() && parts[r].is_none()).collect();
    let (mut sets, mut held) = super::layers::from_rows(prog, img, workers, &deal, 0, true);
    for (r, (of, first)) in parts.iter().enumerate().filter_map(|(r, p)| Some((r, p.as_ref()?))) {
        let (w, rows) = (prog.rels[r].arity, img.at_in_place(r));
        let mut from = 0;
        for &(o, n) in of {
            let told = (!first.is_empty() && prog.stands.get(r) == Some(&true)).then(|| super::store::Firsts::kept(&c.0[first.start..], from, n));
            sets[o][r] = Set::in_place(w, &rows[from * w..(from + n) * w], told.or_else(|| sets[o][r].first.take()));
            from += n;
        }
    }
    for ag in &prog.aggs {
        for row in sets.iter().filter(|_| kept[ag.into]).flat_map(|sh| sh[ag.into].held()) {
            let key = row[..row.len() - 1].to_vec();
            let o = group_owner(prog, ag.into, &key, workers).ok_or("an aggregate it folded is asked no more")?;
            held[o].folded.insert((ag.into, key), row.to_vec());
        }
    }
    for t in prog.thrs.iter().filter(|t| kept[t.of]) {
        for (sh, h) in sets.iter().zip(held.iter_mut()) {
            for row in sh[t.of].held() {
                *h.counts.entry((t.of, row[..prog.rels[t.of].own.unwrap_or(0)].to_vec())).or_default() += 1;
            }
        }
    }
    // a rule gone: every fact of what it concluded may go, and is looked for by the rules left
    for (sh, h) in sets.iter().zip(held.iter_mut()) {
        h.fresh = moved.fresh.clone();
        for &r in &moved.lost {
            h.removed.extend((0..sh[r].n).map(|i| (r as u32, i as u32)));
        }
    }
    // (one no rule is left of is held by the facts given of it, which `eval::given` tells of a relation rules conclude)
    for (n, a, rows) in &base {
        if let Some(&r) = prog.rel_ix.get(&(n.clone(), *a)).filter(|r| moved.lost.contains(r)) {
            super::eval::give(prog, r, rows);
        }
    }
    Ok(State { base, lies, sets, held, rules: (moved.come.len(), moved.to.iter().filter(|r| r.is_none()).count()), unknown: Vec::new() })
}

/// Whether what `ws` says before its sets is as it was written: all of a state of rows alone; of one with its
/// derivations all but the values it names, which carry a sum of their own, and the rows given, which only a reader of
/// the whole state reads.
pub fn sound(ws: &[u64]) -> bool {
    let told = || -> Result<u64, String> {
        let mut c = Cursor(ws, 2);
        let mut s = super::image::Sum::default();
        c.word()?;
        for _ in 0..c.word()? {
            c.text()?;
            c.word()?;
            c.text()?;
        }
        for _ in 0..c.word()? {
            c.text()?;
        }
        let forms = c.word()? as usize;
        c.take(forms)?;
        let vals = c.word()? as usize;
        s.add(&ws[2..c.1]);
        c.take(vals)?;
        let mut from = c.1;
        c.word()?;
        for _ in 0..c.word()? {
            c.text()?;
            c.word()?;
            let rows = c.word()? as usize;
            s.add(&ws[from..c.1]);
            c.take(rows)?;
            from = c.1;
        }
        s.add(&ws[from..c.1]);
        Ok(s.end())
    };
    match ws {
        [] => true,
        [ROWS, s, rest @ ..] => super::image::sum(rest) == *s,
        [MAGIC, s, ..] => told().is_ok_and(|t| t == *s),
        _ => false,
    }
}

/// Whether `ws` is the state of a world kept without its derivations.
pub fn is_rows(ws: &[u64]) -> bool {
    ws.first() == Some(&ROWS)
}

/// Every fact of the sets by its id, as a why looks a premise up (why::At): pairs `[id << 1 | superseded, place]`, in
/// the 256 parts the id's top byte cuts them into, each in blocks of `block` pairs and sorted alone.
struct Index {
    parts: Vec<Vec<Vec<[u64; 2]>>>,
    block: usize,
}

impl Index {
    /// One for about `n` facts.
    fn new(n: usize) -> Index {
        Index { parts: vec![Vec::new(); 256], block: (n >> 14).max(1 << 12) }
    }

    fn add(&mut self, worker: usize, rel: usize, set: &Set) {
        // (the place of a row among those that stand, which alone are kept)
        for (at, i) in (0..set.n).filter(|&i| !set.dead(i)).enumerate() {
            let row = if set.w == 0 { &[][..] } else { set.row(i) };
            let id = super::eval::fid(rel, row) << 1 | set.superseded(i) as u64;
            let part = &mut self.parts[(id >> 56) as usize];
            if part.last().is_none_or(|b| b.len() == self.block) {
                part.push(Vec::new());
            }
            let last = part.last_mut().unwrap();
            if last.len() == last.capacity() {
                super::spill::column(|| last.reserve_exact(last.len().max(4).min(self.block - last.len())));
            }
            last.push([id, (worker as u64) << 56 | (rel as u64) << 32 | at as u64]);
        }
    }

    /// How many pairs, the pairs sorted, then the sum of each part.
    fn put(self, out: &mut dyn FnMut(&[u64])) {
        let parts: Vec<_> = self.parts.into_iter().map(std::sync::Mutex::new).collect();
        let made = super::image::threads(256, |b| {
            let blocks = std::mem::take(&mut *parts[b].lock().unwrap());
            let mut v: Vec<[u64; 2]> = super::spill::column(|| Vec::with_capacity(blocks.iter().map(Vec::len).sum()));
            blocks.into_iter().for_each(|b| v.extend(b));
            // a value held live somewhere stands for its superseded copies: sorted before them, the first kept
            v.sort_unstable();
            v.dedup_by_key(|x| x[0] >> 1);
            let sum = super::image::sum(v.as_flattened());
            (v, sum)
        });
        out(&[made.iter().map(|m| m.0.len() as u64).sum()]);
        let sums: Vec<u64> = made.iter().map(|m| m.1).collect();
        made.into_iter().for_each(|m| out(m.0.as_flattened()));
        out(&sums);
    }
}

use super::why::At;

/// The sum of a set's words as `Set::put_words` put them, piece by piece.
fn set_sum(acc: u64, piece: &[u64]) -> u64 {
    folded(acc, super::image::sum(piece))
}

fn folded(acc: u64, sum: u64) -> u64 {
    (acc ^ sum).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
}

/// The words of `encode`, each piece handed to `out` as it comes: a state larger than the heap is written as it is
/// read. Without `values` the values its rows name are left out, for a reader that has them from elsewhere.
/// `places` gets where each set's words lie among the words put, worker by worker.
pub fn put(prog: &Program, base: &Facts, sets: &[&[Set]], held: &[&Held], values: bool, out: &mut dyn FnMut(&[u64]), places: &mut Vec<std::ops::Range<usize>>) {
    let n = std::cell::Cell::new(0);
    let out = &mut |w: &[u64]| {
        n.set(n.get() + w.len());
        out(w)
    };
    out(&head(prog, base, sets, held, values));
    put_rest(base, sets, held, out, &n, places);
}

/// The words of a state before the facts given, and the sum `sound` checks.
fn head(prog: &Program, base: &Facts, sets: &[&[Set]], held: &[&Held], values: bool) -> Vec<u64> {
    let mut head = vec![MAGIC, 0, sets.len() as u64];
    shape(prog, &mut head);
    super::form::put(forms(prog, sets.iter().flat_map(|s| s.iter())), &mut head);
    let vals = if values { values_of(base, sets, held) } else { Vec::new() };
    head.push(vals.len() as u64);
    let mut s = super::image::Sum::default();
    s.add(&head[2..]);
    head.extend_from_slice(&vals);
    head.push(super::image::sum(&vals));
    s.add(&[head[head.len() - 1], base.len() as u64]);
    base.iter().for_each(|f| s.add(&base_head(f)));
    head[1] = s.end();
    head
}

fn values_of(base: &Facts, sets: &[&[Set]], held: &[&Held]) -> Vec<u64> {
    let mut vals = Vec::new();
    let named = base.iter().flat_map(|f| f.2.iter()).chain(sets.iter().flat_map(|s| s.iter()).flat_map(|s| s.held().flatten()));
    let groups = held.iter().flat_map(|h| h.folded.iter().flat_map(|((_, k), v)| k.iter().chain(v)).chain(h.counts.keys().flat_map(|(_, k)| k)));
    name_values(named.chain(groups), &mut vals);
    vals
}

/// What says every value of `named`, and those it is made of, each once.
pub fn name_values<'a>(named: impl Iterator<Item = &'a u64>, vals: &mut Vec<u64>) {
    let d = val::dict();
    let mut seen: crate::mesh::HashSet<u64> = Default::default();
    let mut todo = Vec::new();
    for &v in named {
        if val::as_int(v).is_some() || !seen.insert(v) {
            continue;
        }
        todo.push(v);
        while let Some(v) = todo.pop() {
            if let Some(val::Entry::Func(n, args)) = d.get(v) {
                todo.extend([n].into_iter().chain(args).filter(|&a| val::as_int(a).is_none() && seen.insert(a)));
            }
            d.encode(v, vals);
        }
    }
}

fn put_rest(base: &Facts, sets: &[&[Set]], held: &[&Held], out: &mut dyn FnMut(&[u64]), n: &std::cell::Cell<usize>, places: &mut Vec<std::ops::Range<usize>>) {
    put_base(base, out);
    for (sh, h) in sets.iter().zip(held) {
        for s in sh.iter() {
            let stands = s.standing();
            let s = stands.as_ref().unwrap_or(s);
            let mut acc = 0;
            let from = n.get();
            s.put_words(&mut |p| {
                acc = set_sum(acc, p);
                out(p);
            });
            out(&[acc]);
            places.push(from..n.get());
        }
        out(&held_words(h));
    }
}

fn put_base(base: &Facts, out: &mut dyn FnMut(&[u64])) {
    out(&[base.len() as u64]);
    for f in base {
        out(&base_head(f));
        out(&f.2);
    }
}

fn base_head((n, a, rows): &(String, usize, Vec<u64>)) -> Vec<u64> {
    let mut w = Vec::new();
    text(&mut w, n);
    w.extend([*a as u64, rows.len() as u64]);
    w
}

fn held_words(h: &Held) -> Vec<u64> {
    let mut w = vec![h.founded.len() as u64];
    w.extend(h.founded.iter().flat_map(|(k, v)| [*k, *v]));
    w.push(h.folded.len() as u64);
    for ((rel, key), v) in &h.folded {
        w.extend([*rel as u64, key.len() as u64]);
        w.extend_from_slice(key);
        w.push(v.len() as u64);
        w.extend_from_slice(v);
    }
    w.push(h.counts.len() as u64);
    for ((rel, key), n) in &h.counts {
        w.extend([*rel as u64, key.len() as u64]);
        w.extend_from_slice(key);
        w.push(*n as u64);
    }
    w
}

/// The state a world is kept with, handed over to be written: its words, or what comes before its sets, the sets and
/// what each worker held. A state is most of what the evaluation holds: `put` lets each set go once it is written.
pub enum Given {
    Words(Vec<u64>),
    Sets(Vec<Words>, Vec<Vec<Set>>, Vec<Vec<u64>>),
}

/// The words of `encode`, the sets given and not copied.
pub fn give(prog: &Program, base: Facts, sets: Vec<Vec<Set>>, held: &[Held]) -> Given {
    let head = head(prog, &base, &sets.iter().map(|s| s.as_slice()).collect::<Vec<_>>(), &held.iter().collect::<Vec<_>>(), true);
    let mut out = vec![Words::Own(head), Words::Own(vec![base.len() as u64])];
    for f in base {
        out.extend([base_head(&f), f.2].map(Words::Own));
    }
    Given::Sets(out, sets, held.iter().map(held_words).collect())
}

impl Default for Given {
    fn default() -> Self {
        Given::Words(Vec::new())
    }
}

impl Given {
    /// How many words `put` puts, a fact held by two sets counted twice in the index.
    pub fn words(&self) -> usize {
        match self {
            Given::Words(w) => w.len(),
            Given::Sets(head, sets, held) => head.iter().map(|p| p.len()).sum::<usize>() + sets.iter().flatten().map(|s| s.words() + 3 + 2 * s.n).sum::<usize>() + held.iter().map(Vec::len).sum::<usize>() + 259,
        }
    }

    pub fn whole(self) -> Vec<u64> {
        let Given::Words(w) = self else {
            let mut all = Vec::new();
            self.put(&mut |w| all.extend_from_slice(w));
            return all;
        };
        w
    }

    pub fn put(self, out: &mut dyn FnMut(&[u64])) {
        let (head, sets, held) = match self {
            Given::Words(w) => return out(&w),
            Given::Sets(head, sets, held) => (head, sets, held),
        };
        let mut n = 0;
        let mut out = |w: &[u64]| {
            n += w.len() as u64;
            out(w);
            n
        };
        let mut at = Index::new(sets.iter().flatten().map(|s| s.n).sum());
        let mut from = 0;
        head.into_iter().for_each(|p| from = out(&p));
        let mut places = Vec::new();
        for (worker, (sh, h)) in sets.into_iter().zip(held).enumerate() {
            for (rel, s) in sh.into_iter().enumerate() {
                at.add(worker, rel, &s);
                let s = s.standing().unwrap_or(s);
                let mut acc = 0;
                for p in s.into_words() {
                    acc = set_sum(acc, &p);
                    out(&p);
                }
                let to = out(&[acc]);
                places.extend([from, to - from]);
                from = to;
            }
            from = out(&h);
        }
        at.put(&mut |w| _ = out(w));
        let table = out(&[from]) - 1;
        out(&places);
        out(&[table]);
    }
}

/// A state as the file holds it: the relations and the rules it was kept by, and what they number.
pub struct Kept {
    pub rels: Vec<(String, usize)>,
    pub rules: Vec<String>,
    /// What each derivation keeps beside its fact, by the rules' numbers then.
    pub forms: std::sync::Arc<super::form::Forms>,
    pub base: Facts,
    pub sets: Vec<Vec<Set>>,
    pub held: Vec<Held>,
}

/// Of each rule kept, the rule of this run it is, by its text (the n-th of one text the n-th), and the rules come.
pub fn rules_to(prog: &Program, rules: &[String]) -> (Vec<Option<usize>>, Vec<usize>) {
    let mut by_text: crate::mesh::HashMap<String, Vec<usize>> = Default::default();
    for (k, r) in prog.rules.iter().enumerate().rev() {
        by_text.entry(instance(prog, r)).or_default().push(k);
    }
    let to = rules.iter().map(|t| by_text.get_mut(t.as_str()).and_then(|v| v.pop())).collect();
    let mut come: Vec<usize> = by_text.into_values().flatten().collect();
    come.sort_unstable();
    (to, come)
}

/// The world `kinds` and `kept` say, held in this process and not written (mesh/warm.rs), as this program takes it on.
pub fn go_on(prog: &Program, workers: usize, kinds: &[String], kept: Kept) -> Result<State, String> {
    if let Some((r, _)) = kept.rels.iter().zip(kinds).find(|(r, held)| prog.rel_ix.get(*r).is_some_and(|&k| kind(prog, &prog.rels[k]) != **held)) {
        return Err(otherwise(&r.0));
    }
    fit(prog, workers, kept)
}

fn otherwise(name: &str) -> String {
    format!("{name} is held otherwise now: a lattice or a walked closure, of another order or tree, or none")
}

/// The state read, its sets and what its workers held placed as this run's relations and rules place them where these
/// are not the ones it was kept by.
pub fn fit(prog: &Program, workers: usize, kept: Kept) -> Result<State, String> {
    let Kept { rels, rules, forms, base, mut sets, held } = kept;
    if worn(&sets) {
        sets.iter_mut().flatten().for_each(|s| *s = s.standing().unwrap_or_else(|| std::mem::take(s)));
    }
    let same = sets.len() == workers && rels.len() == prog.rels.len() && rels.iter().zip(&prog.rels).all(|(a, b)| a.0 == b.name && a.1 == b.arity) && rules.len() == prog.rules.len() && rules.iter().zip(&prog.rules).all(|(t, r)| *t == instance(prog, r));
    if same && forms.starts_with(&prog.forms) {
        return Ok(State { base, lies: Vec::new(), sets, held, rules: (0, 0), unknown: Vec::new() });
    }
    let (sets, held, moved) = place(prog, workers, &rels, (&rules, &forms), sets, held)?;
    Ok(State { base, lies: Vec::new(), sets, held, rules: moved, unknown: Vec::new() })
}

/// The state in `ws`, its values defined again. `mapped`: the same words where they stay for the rest of the
/// process; the sets then read them there, and a world larger than the heap is taken on.
pub fn read(prog: &Program, ws: &[u64], mapped: Option<&'static [u64]>) -> Result<Kept, String> {
    let mut i = 0;
    let damaged = "the state kept is damaged";
    let mut next = || -> Result<u64, String> {
        let w = *ws.get(i).ok_or("the state kept ends early")?;
        i += 1;
        Ok(w)
    };
    if next().ok() != Some(MAGIC) {
        return Err("the world was kept without its state".into());
    }
    if !sound(ws) {
        return Err(damaged.into());
    }
    next()?;
    let kept_workers = next()? as usize;
    let name = |next: &mut dyn FnMut() -> Result<u64, String>| -> Result<String, String> {
        let n = next()? as usize;
        let b: Vec<u8> = (0..n.div_ceil(8)).map(|_| next()).collect::<Result<Vec<_>, _>>()?.into_iter().flat_map(u64::to_le_bytes).take(n).collect();
        String::from_utf8(b).map_err(|e| e.to_string())
    };
    let nr = next()? as usize;
    let mut rels: Vec<(String, usize)> = Vec::with_capacity(nr);
    for _ in 0..nr {
        let r = (name(&mut next)?, next()? as usize);
        let held = name(&mut next)?;
        if prog.rel_ix.get(&r).is_some_and(|&k| kind(prog, &prog.rels[k]) != held) {
            return Err(otherwise(&r.0));
        }
        rels.push(r);
    }
    let nu = next()? as usize;
    let rules: Vec<String> = (0..nu).map(|_| name(&mut next)).collect::<Result<_, _>>()?;
    let nf = next()? as usize;
    let forms: Vec<u64> = (0..nf).map(|_| next()).collect::<Result<_, _>>()?;
    let forms = std::sync::Arc::new(super::form::read(&forms).ok_or(damaged)?);
    let nv = next()? as usize;
    let vals: Vec<u64> = (0..nv).map(|_| next()).collect::<Result<_, _>>()?;
    if next()? != super::image::sum(&vals) {
        return Err(damaged.into());
    }
    val::dict().define(&vals);
    let nb = next()? as usize;
    let mut base = Vec::with_capacity(nb);
    for _ in 0..nb {
        let n = name(&mut next)?;
        let (a, len) = (next()? as usize, next()? as usize);
        let rows: Vec<u64> = (0..len).map(|_| next()).collect::<Result<_, _>>()?;
        base.push((n, a, rows));
    }
    // where each worker's sets lie, walked by their heads alone; then the sets read and summed, a worker a thread
    let (mut blocks, mut held) = (Vec::with_capacity(kept_workers), Vec::with_capacity(kept_workers));
    for _ in 0..kept_workers {
        let mut sh = Vec::with_capacity(rels.len());
        for _ in &rels {
            let n = Set::pieces(ws.get(i..).ok_or(damaged)?).and_then(|p| p.last().map(|r| r.end)).ok_or(damaged)?;
            sh.push(i..i + n + 1);
            i += n + 1;
        }
        blocks.push(sh);
        let mut h = Held::default();
        let n = *ws.get(i).ok_or(damaged)? as usize;
        let pairs = ws.get(i + 1..i + 1 + 2 * n).ok_or(damaged)?;
        h.founded = pairs.chunks(2).map(|p| (p[0], p[1])).collect();
        i += 1 + 2 * n;
        let mut take = |n: usize| -> Result<&[u64], &str> {
            let x = ws.get(i..i + n).ok_or(damaged)?;
            i += n;
            Ok(x)
        };
        for _ in 0..take(1)?[0] {
            let [rel, kn] = take(2)?.try_into().map_err(|_| damaged)?;
            let key = take(kn as usize)?.to_vec();
            let vn = take(1)?[0] as usize;
            h.folded.insert((rel as usize, key), take(vn)?.to_vec());
        }
        for _ in 0..take(1)?[0] {
            let [rel, kn] = take(2)?.try_into().map_err(|_| damaged)?;
            let key = take(kn as usize)?.to_vec();
            h.counts.insert((rel as usize, key), take(1)?[0] as i64);
        }
        held.push(h);
    }
    let read = |sh: &Vec<std::ops::Range<usize>>| -> Option<Vec<Set>> {
        // (a relation of this run's program is made as it makes it: a lattice's cells are read with its rows)
        let mut fresh: Vec<Option<Set>> = super::eval::fresh_sets(prog).into_iter().map(Some).collect();
        rels.iter().zip(sh).map(|(r, at)| {
            let mut s = prog.rel_ix.get(r).and_then(|&k| fresh[k].take()).unwrap_or_else(|| Set::new(r.1));
            s.forms = std::sync::Arc::clone(&forms);
            let n = match mapped {
                Some(m) => s.read_mapped(&m[at.clone()])?,
                None => s.read_words(&ws[at.clone()])?,
            };
            let at = &ws[at.clone()];
            (summed(at) == Some(n)).then_some(s)
        }).collect()
    };
    let read = &read;
    let sets = std::thread::scope(|sc| {
        let ts: Vec<_> = blocks.iter().map(|sh| sc.spawn(move || read(sh))).collect();
        ts.into_iter().map(|t| t.join().ok().flatten()).collect::<Option<Vec<_>>>()
    }).ok_or(damaged)?;
    Ok(Kept { rels, rules, forms, base, sets, held })
}

/// Whether the rows taken out are more than half as many as those that stand.
pub fn worn(sets: &[Vec<Set>]) -> bool {
    let (n, dead) = sets.iter().flatten().fold((0, 0), |(n, d), s| (n + s.n, d + s.dead_n));
    dead * 2 > n - dead
}

/// The words the sets and their arrangements hold of what was taken out, and all they hold.
pub fn gone(sets: &[Vec<Set>], shards: &super::eval::Shards) -> (usize, usize) {
    let add = |(g, n): (usize, usize), x: (usize, usize)| (g + x.0, n + x.1);
    let of_sets = sets.iter().flatten().map(Set::worn).fold((0, 0), add);
    shards.iter().fold(of_sets, |a, l| l.read().unwrap().iter().map(|a| a.worn()).fold(a, add))
}

/// What a world that goes on in this process holds of rows and derivations taken out goes, once it is a sixteenth of what
/// it holds: its sets and their arrangements are made anew of what stands, each the worse for it. Between two changes:
/// every place of a row may be another after it. Whether any was.
pub fn renew(sets: &mut [Vec<Set>], shards: &super::eval::Shards) -> bool {
    if brk!("live_keeps_what_went" => true; false) {
        return false;
    }
    let (went, all) = gone(sets, shards);
    if went * 16 <= all {
        return false;
    }
    let mut g: Vec<_> = shards.iter().map(|l| l.write().unwrap()).collect();
    let bad = |(gone, all): (usize, usize)| gone * 32 > all;
    sets.iter_mut().flatten().filter(|s| bad(s.worn())).for_each(Set::renew);
    g.iter_mut().flat_map(|a| a.iter_mut()).filter(|a| bad(a.worn())).for_each(|a| a.renew());
    true
}

/// What the rules of this run are to those a world was kept by.
struct Moved {
    /// Of each rule kept, the one it is now.
    to: Vec<Option<usize>>,
    come: Vec<usize>,
    /// A plan of each rule come.
    fresh: Vec<usize>,
    /// The relations a rule gone concluded.
    lost: Vec<usize>,
}

fn moved(prog: &Program, rels: &[(String, usize)], rules: &[String]) -> Result<Moved, String> {
    // (an answer on demand holds the instances its readers took of it as given: one no longer answered so keeps them)
    let called = |n: &str| n.strip_prefix("$call").and_then(|c| c.split_once('|')).map(|c| c.1.to_string());
    let now: std::collections::HashSet<String> = prog.rels.iter().filter_map(|r| called(&r.name)).collect();
    if rels.iter().filter_map(|(n, _)| called(n)).any(|n| !now.contains(&n)) {
        return Err("a relation it answered on demand is not answered so now".into());
    }
    let (to, come) = rules_to(prog, rules);
    // a rule come reads each row of one positive premise once; the rest of it is read as the plan reads it (a walked
    // closure holds no rows to read)
    let mut fresh = Vec::new();
    for &r in &come {
        let rule = &prog.rules[r];
        if rule.body.iter().any(|b| matches!(b, super::plan::B::Agg(..))) {
            return Err(format!("a rule come since reads an aggregate: {}", rule.text));
        }
        let p = (0..prog.plans.len()).find(|&p| prog.plans[p].rule == r && prog.plans[p].src.as_ref().is_some_and(|x| prog.rels[x.0].tree.is_none() && prog.rels[x.0].deltas.contains(&p))).ok_or_else(|| format!("a rule come since reads no rows of a relation: {}", rule.text))?;
        fresh.push(p);
    }
    let mut lost: Vec<usize> = rules.iter().zip(&to).filter(|x| x.1.is_none()).flat_map(|(t, _)| {
        // a rule gone (`ID Head :- Body`): the relation it made, in each book this run still has it
        let name = t.split_once(' ').and_then(|(_, h)| h.split(['(', '[', ' ']).next()).unwrap_or("");
        prog.rels.iter().enumerate().filter(move |(_, x)| x.name.split('[').next().is_some_and(|n| n.strip_suffix("@count").unwrap_or(n) == name.strip_suffix("@count").unwrap_or(name))).map(|(i, _)| i)
    }).collect();
    lost.sort_unstable();
    lost.dedup();
    let heads: Vec<usize> = come.iter().map(|&r| prog.rules[r].head.rel).chain(lost.iter().copied()).collect();
    if !super::delta::can_add(prog, &heads, &heads, false) {
        return Err("a rule come or gone reaches what a delta cannot change".into());
    }
    Ok(Moved { to, come, fresh, lost })
}

/// The sets and what the workers held, kept by relations `rels` and rules `rules` on as many workers as there are
/// sets, placed as this program and `workers` place them: each row in the worker and the relation that holds it
/// now, each derivation naming the rule and the facts by their ids now.
fn place(prog: &Program, workers: usize, rels: &[(String, usize)], (rules, forms): (&[String], &super::form::Forms), sets: Vec<Vec<Set>>, held: Vec<Held>) -> Result<(Vec<Vec<Set>>, Vec<Held>, (usize, usize)), String> {
    use super::eval::{fact_owner, fid, group_owner, AXIOM, FOLDED, REMOVED};
    // (a relation this run does not name has its place held for it)
    let held_for = |r: usize| prog.rels.get(r).is_some_and(|x| x.name == format!("$was{r}")).then_some(r);
    let rel_to: Vec<Option<usize>> = rels.iter().enumerate().map(|(r, (n, a))| prog.rel_ix.get(&(n.clone(), *a)).copied().or_else(|| held_for(r))).collect();
    let Moved { to: rule_to, come, fresh, .. } = moved(prog, rels, rules)?;
    let in_place = sets.len() == workers && rel_to.iter().enumerate().all(|(r, to)| *to == Some(r)) && prog.rels.len() >= rels.len();
    // (a lattice's cells and a threshold's counts are kept by the rows and groups they were: a program placed
    // anew would have to make them again)
    if !(in_place && come.is_empty() && rule_to.iter().all(Option::is_some)) && prog.rels.iter().any(|r| r.lat.is_some() || r.thr.is_some()) {
        return Err("rules come or gone in a world that holds a lattice or a threshold".into());
    }
    let rule_now = |w0: u64| {
        let rule = w0 & 0xffff_ffff;
        if rule == AXIOM || rule == FOLDED { rule } else { rule_to[rule as usize].map_or(REMOVED, |r| r as u64) }
    };
    // the relations as they were, on as many workers: every row stays where it is under the id it had, and only the
    // rule each derivation names is said anew
    if in_place {
        let mut sets = sets;
        let mut held = held;
        let moves = super::form::Moves::new(prog, forms, &rule_to);
        for (sh, h) in sets.iter_mut().zip(held.iter_mut()) {
            let mut founded = Default::default();
            for (r, s) in sh.iter_mut().enumerate() {
                h.removed.extend(rename(s, r, &moves, &h.founded, &mut founded));
            }
            h.founded.extend(founded);
            sh.extend(super::eval::fresh_sets(prog).into_iter().skip(sh.len()));
            h.fresh = fresh.clone();
        }
        // a group's owner is said by the store its aggregate reads, whose place the rules come or gone may move
        let folded: Vec<_> = held.iter_mut().flat_map(|h| std::mem::take(&mut h.folded)).collect();
        for ((rel, key), v) in folded {
            let o = group_owner(prog, rel, &key, workers).ok_or("an aggregate it folded is asked no more")?;
            held[o].folded.insert((rel, key), v);
        }
        return Ok((sets, held, (come.len(), rule_to.iter().filter(|r| r.is_none()).count())));
    }
    let mut ids: crate::mesh::HashMap<u64, u64> = Default::default();
    for sh in &sets {
        for (r, s) in sh.iter().enumerate() {
            let Some(to) = rel_to[r] else { continue };
            for row in s.held() {
                ids.insert(fid(r, row), fid(to, row));
            }
        }
    }
    let mut out: Vec<Vec<Set>> = (0..workers).map(|_| super::eval::fresh_sets(prog)).collect();
    let mut kept: Vec<Held> = vec![Held::default(); workers];
    let again = |w: &[u64]| -> Vec<u64> {
        let rule = rule_now(w[0]);
        let mut out = vec![w[0] & !0xffff_ffff | rule];
        let mut j = 1;
        while j < w.len() {
            // (a pair of a closure: the tree and its two values, as they were)
            if w[j] != super::eval::NONE && w[j] & super::eval::PAIR != 0 {
                out.extend_from_slice(&w[j..(j + 3).min(w.len())]);
                j += 3;
                continue;
            }
            out.push(ids.get(&w[j]).copied().unwrap_or(w[j]));
            j += 1;
        }
        out
    };
    for (sh, h) in sets.iter().zip(&held) {
        for (r, s) in sh.iter().enumerate() {
            // (a relation no rule of this run reads nor makes: its rows go with it)
            let Some(to) = rel_to[r] else { continue };
            for i in (0..s.n).filter(|&i| !s.superseded(i)) {
                let row = s.row(i);
                let o = fact_owner(prog, to, row, workers);
                let (f, nf) = (fid(r, row), fid(to, row));
                let wits = s.witnesses(i);
                let first = h.founded.get(&f).copied();
                let set = &mut out[o][to];
                let j = match set.insert(row) {
                    super::store::Ins::New(j) | super::store::Ins::Held(j) => j,
                    super::store::Ins::Worse => return Err("a row kept is worse than one held".into()),
                };
                for w in &wits {
                    let nw = again(w);
                    if nw[0] & 0xffff_ffff == REMOVED && kept[o].removed.last() != Some(&(to as u32, j as u32)) {
                        kept[o].removed.push((to as u32, j as u32));
                    }
                    if first == Some(super::eval::broken_key(f, w)) {
                        kept[o].founded.insert(nf, super::eval::broken_key(nf, &nw));
                    }
                    set.witness(j, &nw);
                }
            }
        }
        for ((rel, key), v) in &h.folded {
            let Some(to) = rel_to[*rel] else { continue };
            let o = group_owner(prog, to, key, workers).ok_or("an aggregate it folded is asked no more")?;
            kept[o].folded.insert((to, key.clone()), v.clone());
        }
    }
    for k in &mut kept {
        k.fresh = fresh.clone();
    }
    Ok((out, kept, (come.len(), rule_to.iter().filter(|r| r.is_none()).count())))
}

/// The rule of each derivation of `s`, relation `r`, said as `moves` says it, and what `was` says a fact is founded on
/// by the rule's number now, in `founded`. The rows that a derivation by a rule gone stands for.
pub fn rename(s: &mut Set, r: usize, moves: &super::form::Moves, was: &crate::mesh::HashMap<u64, u64>, founded: &mut crate::mesh::HashMap<u64, u64>) -> Vec<(u32, u32)> {
    use super::eval::{broken_key, fid, REMOVED};
    let on: Vec<(usize, u64, usize)> = (0..s.n).filter(|&i| !was.is_empty() && !s.superseded(i)).filter_map(|i| {
        let f = fid(r, if s.w == 0 { &[] } else { s.row(i) });
        let first = was.get(&f)?;
        Some((i, f, s.witnesses(i).iter().position(|w| broken_key(f, w) == *first)?))
    }).collect();
    s.move_rules(moves);
    founded.extend(on.into_iter().map(|(i, f, k)| (f, broken_key(f, &s.witnesses(i)[k]))));
    (0..s.n).filter(|&i| !moves.none() && !s.superseded(i) && s.by(i).any(|x| x == REMOVED)).map(|i| (r as u32, i as u32)).collect()
}

/// The words of the set at the head of `ws`, where the sum written after them is theirs.
fn summed(ws: &[u64]) -> Option<usize> {
    let ps = Set::pieces(ws)?;
    let n = ps.last()?.end;
    let sums = super::image::threads(if n < 1 << 16 { 1 } else { ps.len() }, |i| if n < 1 << 16 { ps.iter().map(|p| super::image::sum(&ws[p.clone()])).collect() } else { vec![super::image::sum(&ws[ps[i].clone()])] });
    let acc = sums.into_iter().flatten().fold(0, folded);
    (ws.get(n) == Some(&acc)).then_some(n)
}

/// A KEPT WORLD WALKED IN PLACE: a why or a whynot over a world kept with its state, nothing changed since, reads the
/// sets it walks from the file as it walks them (each made from its words when first read, its sum checked then)
/// and looks its facts up in the index kept beside them (`Index`). Nothing else of the state is read.
pub struct View {
    ws: &'static [u64],
    /// Per worker, each relation's words.
    blocks: Vec<Vec<std::ops::Range<usize>>>,
    made: Vec<Vec<std::sync::OnceLock<Set>>>,
    fresh: std::sync::Mutex<Vec<Vec<Option<Set>>>>,
    pub at: std::sync::Arc<At>,
}

/// A part of a kept world's file a walk came to and found not as it was written: the walk unwinds to its caller
/// (`walked`), which takes the world on otherwise.
struct Damaged;

/// The walk ends here: what it was to read is not what was written.
pub fn stop_damaged() -> ! {
    std::panic::resume_unwind(Box::new(Damaged))
}

/// `f`, a walk over a kept world in place; an error where it came to a damaged part.
pub fn walked<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|p| match p.downcast::<Damaged>() {
        Ok(_) => Err(Cursor::damaged()),
        Err(p) => std::panic::resume_unwind(p),
    })
}

pub struct Worker<'a>(&'a View, usize);

impl Sets for Worker<'_> {
    fn set(&self, rel: usize) -> &Set {
        let (v, w) = (self.0, self.1);
        v.made[w][rel].get_or_init(|| {
            let mut s = v.fresh.lock().unwrap()[w][rel].take().expect("a set made once");
            let at: &'static [u64] = &v.ws[v.blocks[w][rel].clone()];
            if summed(at).is_none() || s.read_kept(at).is_none() {
                stop_damaged();
            }
            s
        })
    }

    fn len(&self) -> usize {
        self.0.blocks[self.1].len()
    }
}

use super::store::Sets;

impl View {
    pub fn workers(&self) -> Vec<Worker<'_>> {
        (0..self.blocks.len()).map(|w| Worker(self, w)).collect()
    }
}

/// Whether a rule the state `ws` was kept by is gone from this program.
pub fn rule_gone(prog: &Program, ws: &'static [u64]) -> bool {
    let read = || -> Result<Vec<String>, String> {
        let mut c = Cursor(ws, 3);
        for _ in 0..c.word()? {
            c.text()?;
            c.word()?;
            c.text()?;
        }
        (0..c.word()?).map(|_| c.text()).collect()
    };
    rules_to(prog, &read().unwrap_or_default()).0.iter().any(Option::is_none)
}

/// The relations the rules of the state `ws` conclude, each with its book and how many arguments it takes: a world kept under the
/// cone of one question is the cone of these.
pub fn heads(ws: &'static [u64]) -> Result<Vec<String>, String> {
    let mut c = Cursor(ws, 0);
    if !matches!(c.word()?, MAGIC | ROWS) {
        return Err("the world was kept without its state".into());
    }
    c.take(2)?;
    for _ in 0..c.word()? {
        c.text()?;
        c.word()?;
        c.text()?;
    }
    let mut out: Vec<String> = (0..c.word()?).map(|_| c.text()).collect::<Result<Vec<_>, _>>()?.iter()
        .filter_map(|t| t.rsplit_once(" @").map(|(_, h)| h.to_string())).collect();
    out.sort();
    out.dedup();
    Ok(out)
}

/// The relations the state `ws` was given facts of, the answers of its scans among them.
pub fn given(ws: &'static [u64]) -> Result<Vec<(String, usize)>, String> {
    let mut c = Cursor(ws, 0);
    let rows = is_rows(ws);
    if !matches!(c.word()?, MAGIC | ROWS) {
        return Err("the world was kept without its state".into());
    }
    c.take(2)?;
    let rels = c.word()?;
    for _ in 0..rels {
        c.text()?;
        c.word()?;
        c.text()?;
    }
    for _ in 0..c.word()? {
        c.text()?;
    }
    if rows {
        // (by relation, its rows' workers and what they stand on)
        for _ in 0..rels {
            let k = c.word()? as usize;
            let n: u64 = (0..k).map(|_| { c.word()?; c.word() }).sum::<Result<u64, String>>()?;
            if k > 0 && c.word()? == 1 { c.take((n as usize).div_ceil(4))?; }
        }
        let own = |f: &(String, usize)| !f.0.starts_with('?');
        let mut out: Vec<(String, usize)> = (0..c.word()?).map(|_| Ok::<_, String>((c.text()?, c.word()? as usize))).collect::<Result<_, _>>()?;
        for _ in 0..c.word()? {
            let (name, a, len) = (c.text()?, c.word()? as usize, c.word()? as usize);
            c.take(len)?;
            out.push((name, a));
        }
        out.retain(own);
        return Ok(out);
    }
    // (what the derivations keep, then the values and their sum)
    for _ in 0..2 {
        let n = c.word()? as usize;
        c.take(n)?;
    }
    c.word()?;
    (0..c.word()?).map(|_| {
        let (name, a, len) = (c.text()?, c.word()? as usize, c.word()? as usize);
        c.take(len)?;
        Ok((name, a))
    }).filter(|f| f.as_ref().is_ok_and(|f| !f.0.starts_with('?')) || f.is_err()).collect()
}

/// The state `ws` kept by this program, to be walked in place; an error where it was kept by another program or
/// holds no index of its facts.
pub fn view(prog: &Program, ws: &'static [u64]) -> Result<View, String> {
    let mut c = Cursor(ws, 0);
    if c.word()? != MAGIC {
        return Err("the world was kept without its state".into());
    }
    c.word()?;
    let workers = c.word()? as usize;
    let nr = c.word()? as usize;
    // the first thing kept that the program has otherwise
    let mut other = (nr != prog.rels.len()).then(|| format!("{nr} relations, now {}", prog.rels.len()));
    for r in 0..nr {
        let (n, a, lat) = (c.text()?, c.word()? as usize, c.text()?);
        // (a relation of facts alone that no rule kept reads is not in the program: its place is held)
        if other.is_none() && !prog.rels.get(r).is_some_and(|x| (x.name == n || x.name == format!("$was{r}")) && x.arity == a && kind(prog, x) == lat) {
            other = Some(format!("{n} of {a} arguments"));
        }
    }
    let nu = c.word()? as usize;
    if other.is_none() && nu != prog.rules.len() {
        other = Some(format!("{nu} rules, now {}", prog.rules.len()));
    }
    for k in 0..nu {
        let t = c.text()?;
        if other.is_none() && prog.rules.get(k).is_none_or(|r| instance(prog, r) != t) {
            other = Some(t);
        }
    }
    if let Some(o) = other {
        return Err(format!("it was kept by other rules: {o}"));
    }
    let n = c.word()? as usize;
    let forms = super::form::read(&ws[c.take(n)?]).filter(|f| f.starts_with(&prog.forms)).map(std::sync::Arc::new).ok_or("its derivations were told otherwise")?;
    // (the values the sets name, found when the dictionary is asked for one it does not hold)
    let n = c.word()? as usize;
    let vals = c.take(n)?;
    if super::image::sum(&ws[vals.clone()]) != c.word()? {
        return Err(Cursor::damaged());
    }
    let mut by: crate::mesh::HashMap<u64, u32> = Default::default();
    let mut j = vals.start;
    while j + 1 < vals.end {
        let (v, h) = (ws[j], ws[j + 1]);
        by.insert(v, (j - vals.start) as u32);
        j += entry_len(h);
    }
    let start = vals.start;
    val::dict().lazily(Box::new(move |v| {
        let s = start + *by.get(&v)? as usize;
        Some(ws[s..s + entry_len(ws[s + 1])].to_vec())
    }));
    // (where each set lies and where the index of the facts begins, from the table at the end)
    let table = ws.last().map(|&t| t as usize).filter(|&t| t + 2 + 2 * workers * nr == ws.len()).ok_or("the world was kept without the places of its sets")?;
    let blocks: Vec<Vec<std::ops::Range<usize>>> = (0..workers).map(|w| (0..nr).map(|r| {
        let k = table + 1 + 2 * (w * nr + r);
        let (from, len) = (ws[k] as usize, ws[k + 1] as usize);
        (from.checked_add(len).is_some_and(|e| e <= table)).then_some(from..from + len).ok_or_else(Cursor::damaged)
    }).collect::<Result<_, _>>()).collect::<Result<_, String>>()?;
    let mut c = Cursor(ws, ws[table] as usize);
    let np = c.word()? as usize;
    let pairs = c.take(2 * np)?;
    let sums = c.take(256)?;
    let at = At::of_map(&ws[pairs], &ws[sums]);
    let fresh = (0..workers).map(|_| super::eval::fresh_sets(prog).into_iter().map(|mut s| {
        s.forms = std::sync::Arc::clone(&forms);
        Some(s)
    }).collect()).collect();
    let made = (0..workers).map(|_| (0..nr).map(|_| std::sync::OnceLock::new()).collect()).collect();
    Ok(View { ws, blocks, made, fresh: std::sync::Mutex::new(fresh), at })
}

fn entry_len(h: u64) -> usize {
    let n = (h >> 3) as usize;
    if h & 7 == val::FUNC { 3 + n } else { 2 + n.div_ceil(8) }
}

pub struct Cursor<'a>(pub &'a [u64], pub usize);

impl Cursor<'_> {
    fn damaged() -> String {
        "the state kept is damaged".into()
    }

    pub fn take(&mut self, n: usize) -> Result<std::ops::Range<usize>, String> {
        let r = self.1..self.1.checked_add(n).filter(|&e| e <= self.0.len()).ok_or_else(Cursor::damaged)?;
        self.1 = r.end;
        Ok(r)
    }

    pub fn word(&mut self) -> Result<u64, String> {
        let r = self.take(1)?;
        Ok(self.0[r.start])
    }

    pub fn text(&mut self) -> Result<String, String> {
        let n = self.word()? as usize;
        let r = self.take(n.div_ceil(8))?;
        let b: Vec<u8> = self.0[r].iter().flat_map(|w| w.to_le_bytes()).take(n).collect();
        String::from_utf8(b).map_err(|e| e.to_string())
    }
}
