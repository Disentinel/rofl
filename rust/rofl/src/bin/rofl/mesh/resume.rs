//! A WORLD KEPT TO BE TAKEN ON BY DELTA: beside its rows, a kept world holds the workers' sets as the fixpoint left
//! them (rows, derivations, rows a change took out), the facts it was given and the rules it ran. A later run over
//! the same rules gives the sets back to its workers, makes the arrangements again from their rows, and evaluates
//! only the change of the given facts (eval::epoch_pass), as a world kept live does; the file is then written
//! again as the change left it.

use super::plan::Program;
use super::store::Set;
use super::val;

const MAGIC: u64 = u64::from_le_bytes(*b"meshstt1");

pub type Facts = Vec<(String, usize, Vec<u64>)>;
/// What a worker holds beside its sets that a change reads: of a fact of a recursion, the derivation it stands
/// on (eval::Cx::founded); of each group it folded, the value it gave (eval::Cx::folded).
#[derive(Default, Clone)]
pub struct Held {
    pub founded: crate::mesh::HashMap<u64, u64>,
    pub folded: crate::mesh::HashMap<(usize, Vec<u64>), Vec<u64>>,
}

pub struct State {
    pub base: Facts,
    pub sets: Vec<Vec<Set>>,
    pub held: Vec<Held>,
}

/// What a state must match to be taken on: its rules and relations, and how many workers hold the sets.
fn shape(prog: &Program, workers: usize) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    workers.hash(&mut h);
    for r in &prog.rules {
        r.text.hash(&mut h);
    }
    for r in &prog.rels {
        (&r.name, r.arity).hash(&mut h);
    }
    h.finish()
}

/// Why a world cannot be kept to be taken on by delta, where it cannot.
pub fn refused(prog: &Program) -> Option<&'static str> {
    if !prog.wit {
        return Some("it keeps no derivations");
    }
    if prog.rels.iter().any(|r| r.lat.is_some() || r.tree.is_some() || r.thr.is_some()) || !prog.widen.is_empty() || !prog.ds.is_empty() || !prog.doms.is_empty() {
        return Some("it holds a lattice, a tree, a threshold or what it does not know");
    }
    if prog.derived_by.is_some() || prog.dominated_by.is_some() {
        return Some("it reads its derivations as facts");
    }
    None
}

fn text(out: &mut Vec<u64>, s: &str) {
    out.push(s.len() as u64);
    out.extend(s.as_bytes().chunks(8).map(|c| {
        let mut w = [0u8; 8];
        w[..c.len()].copy_from_slice(c);
        u64::from_le_bytes(w)
    }));
}

/// The state's words: every value its rows name, the facts given, each worker's sets.
pub fn encode(prog: &Program, base: &Facts, sets: &[Vec<Set>], held: &[Held]) -> Vec<u64> {
    let mut out = vec![MAGIC, shape(prog, sets.len())];
    let d = val::dict();
    let mut seen: crate::mesh::HashSet<u64> = Default::default();
    let mut vals = Vec::new();
    let mut todo: Vec<u64> = base.iter().flat_map(|f| f.2.iter().copied()).chain(sets.iter().flatten().flat_map(|s| s.rows.iter().copied())).filter(|v| val::as_int(*v).is_none()).collect();
    while let Some(v) = todo.pop() {
        if !seen.insert(v) {
            continue;
        }
        if let Some(val::Entry::Func(n, args)) = d.get(v) {
            todo.push(n);
            todo.extend(args);
        }
        d.encode(v, &mut vals);
    }
    out.push(vals.len() as u64);
    out.extend(vals);
    out.push(base.len() as u64);
    for (n, a, rows) in base {
        text(&mut out, n);
        out.extend([*a as u64, rows.len() as u64]);
        out.extend_from_slice(rows);
    }
    for (sh, h) in sets.iter().zip(held) {
        for s in sh {
            s.words(&mut out);
        }
        out.push(h.founded.len() as u64);
        out.extend(h.founded.iter().flat_map(|(k, v)| [*k, *v]));
        out.push(h.folded.len() as u64);
        for ((rel, key), v) in &h.folded {
            out.extend([*rel as u64, key.len() as u64]);
            out.extend_from_slice(key);
            out.push(v.len() as u64);
            out.extend_from_slice(v);
        }
    }
    out
}

/// The state in `ws`, its values defined again, where it was kept by these rules on `workers` workers.
pub fn decode(prog: &Program, workers: usize, ws: &[u64]) -> Result<State, String> {
    let mut i = 0;
    let mut next = || -> Result<u64, String> {
        let w = *ws.get(i).ok_or("the state kept ends early")?;
        i += 1;
        Ok(w)
    };
    if next()? != MAGIC {
        return Err("the world was kept without its state".into());
    }
    if next()? != shape(prog, workers) {
        return Err("its rules or its workers are not this run's".into());
    }
    let nv = next()? as usize;
    let vals: Vec<u64> = (0..nv).map(|_| next()).collect::<Result<_, _>>()?;
    val::dict().define(&vals);
    let nb = next()? as usize;
    let mut base = Vec::with_capacity(nb);
    for _ in 0..nb {
        let n = next()? as usize;
        let b: Vec<u8> = (0..n.div_ceil(8)).map(|_| next()).collect::<Result<Vec<_>, _>>()?.into_iter().flat_map(u64::to_le_bytes).take(n).collect();
        let name = String::from_utf8(b).map_err(|e| e.to_string())?;
        let (a, len) = (next()? as usize, next()? as usize);
        let rows: Vec<u64> = (0..len).map(|_| next()).collect::<Result<_, _>>()?;
        base.push((name, a, rows));
    }
    let (mut sets, mut held) = (Vec::with_capacity(workers), Vec::with_capacity(workers));
    let damaged = "the state kept is damaged";
    for _ in 0..workers {
        let mut sh = super::eval::fresh_sets(prog);
        for s in &mut sh {
            i += s.read_words(&ws[i.min(ws.len())..]).ok_or(damaged)?;
        }
        sets.push(sh);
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
        held.push(h);
    }
    Ok(State { base, sets, held })
}
