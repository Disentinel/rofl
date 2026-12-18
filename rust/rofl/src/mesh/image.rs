//! A WORLD MESH EVALUATED, KEPT ON DISK: the note of what it was kept from (kept.rs), every value its rows name, and
//! each relation's rows; a question over the same files is answered from it without evaluating again.

use super::ask::Rows;
use super::val;
use std::io::{Read, Write};

const MAGIC: u64 = u64::from_le_bytes(*b"meshimg2");

/// A world read back: the note, whether it was asked under a cone, and each relation's name, arity, plainness, count
/// and rows.
pub struct Image {
    pub note: String,
    pub coned: bool,
    rels: Vec<(String, usize, bool, usize, Vec<u64>)>,
    /// The workers' state, where the world was kept to be taken on by delta (mesh/resume.rs); empty else.
    pub state: Vec<u64>,
}

impl Image {
    /// The rows mesh derived, taken.
    pub fn of(prog: &super::plan::Program, mut results: Vec<(usize, u64, Vec<u64>)>) -> Image {
        let plain: Vec<bool> = super::ask::rows(prog, &results).iter().map(|r| r.plain).collect();
        // (a lattice's closed values are its fin's: copied before the fin's own rows are taken)
        let mut copied: Vec<Option<Vec<u64>>> = prog.rels.iter().enumerate().map(|(i, r)| r.fin.filter(|&f| f != i).map(|f| results[f].2.clone())).collect();
        let rels = prog.rels.iter().enumerate().map(|(i, r)| {
            let n = results[r.fin.unwrap_or(i)].0;
            let rows = copied[i].take().unwrap_or_else(|| std::mem::take(&mut results[i].2));
            (r.name.clone(), r.arity, plain[i], n, rows)
        }).collect();
        Image { note: String::new(), coned: prog.coned.is_some(), rels, state: Vec::new() }
    }

    /// How many rows the world holds of `rel`, in `persp` or every book; None where it holds no such relation.
    pub fn count(&self, rel: &str, persp: Option<&str>) -> Option<usize> {
        let of: Vec<_> = self.rels.iter().filter(|r| r.0.split_once('[').is_some_and(|(n, b)| n == rel && persp.is_none_or(|p| b.strip_suffix(']') == Some(p)))).collect();
        (!of.is_empty()).then(|| of.iter().map(|r| r.3).sum())
    }

    /// The relations of the world's own: plain rows, none of the kernel's (a `$` book, or a name `reserved` lists).
    pub fn own(&self) -> Vec<Rows<'_>> {
        let d = val::dict();
        let reserved: std::collections::HashSet<String> = self.rels.iter().filter(|r| r.0 == "reserved[main]" && r.1 == 1).flat_map(|r| r.4.iter().map(|&v| {
            let mut s = String::new();
            d.canon(v, &mut s);
            s
        })).collect();
        self.rows().into_iter().filter(|r| r.plain && !r.name.contains('$') && !reserved.contains(r.name.split('[').next().unwrap_or(r.name))).collect()
    }

    pub fn rows(&self) -> Vec<Rows<'_>> {
        self.rels.iter().map(|(name, arity, plain, n, rows)| Rows { name, arity: *arity, plain: *plain, n: *n, rows }).collect()
    }
}

fn text(out: &mut Vec<u64>, s: &str) {
    out.push(s.len() as u64);
    out.extend(s.as_bytes().chunks(8).map(|c| {
        let mut w = [0u8; 8];
        w[..c.len()].copy_from_slice(c);
        u64::from_le_bytes(w)
    }));
}

/// The words of the file of a world: its note, its values, its rows, and the workers' state where it was kept.
pub fn encode(note: &str, coned: bool, rels: &[Rows], state: &[u64]) -> Vec<u64> {
    let mut head = vec![MAGIC];
    text(&mut head, note);
    head.push(coned as u64);
    // every value the rows name, and every value those name, once
    let d = val::dict();
    let mut seen: crate::mesh::HashSet<u64> = Default::default();
    let mut vals = Vec::new();
    let mut todo: Vec<u64> = rels.iter().flat_map(|r| r.rows.iter().copied()).filter(|v| val::as_int(*v).is_none()).collect();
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
    head.push(vals.len() as u64);
    head.extend(vals);
    head.push(rels.len() as u64);
    for r in rels {
        text(&mut head, r.name);
        head.extend([r.arity as u64, r.plain as u64, r.n as u64, r.rows.len() as u64]);
        head.extend_from_slice(r.rows);
    }
    if !state.is_empty() {
        head.push(state.len() as u64);
        head.extend_from_slice(state);
    }
    head.push(sum(&head));
    head
}

/// The sum of a file's words, its last word: a file cut short or with a byte changed is told from the one written.
fn sum(words: &[u64]) -> u64 {
    words.iter().fold(0x243F_6A88_85A3_08D3, |s, &w| (s ^ w).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29))
}

/// The words written at `path`, synced. The bytes written.
pub fn write_words(path: &str, head: &[u64]) -> std::io::Result<u64> {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    for w in head {
        f.write_all(&w.to_le_bytes())?;
    }
    f.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    Ok(head.len() as u64 * 8)
}

/// The note of the world at `path` alone, or why it cannot be read.
pub fn note(path: &str) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut w = [0u8; 16];
    f.read_exact(&mut w).map_err(|e| e.to_string())?;
    let (magic, n) = (u64::from_le_bytes(w[..8].try_into().unwrap()), u64::from_le_bytes(w[8..].try_into().unwrap()) as usize);
    if magic != MAGIC {
        return Err("not a world mesh kept".into());
    }
    let mut b = vec![0u8; n.div_ceil(8) * 8];
    f.read_exact(&mut b).map_err(|e| e.to_string())?;
    b.truncate(n);
    String::from_utf8(b).map_err(|e| e.to_string())
}

/// The world at `path`, its values defined again in this process.
pub fn read(path: &str) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let words: Vec<u64> = bytes.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    match words.split_last() {
        Some((&s, body)) if bytes.len() % 8 == 0 && sum(body) == s => {}
        _ => return Err("the file is damaged: its bytes are not the ones written".into()),
    }
    let mut i = 0;
    let mut next = || -> Result<u64, String> {
        let w = *words.get(i).ok_or("the world kept ends early")?;
        i += 1;
        Ok(w)
    };
    if next()? != MAGIC {
        return Err("not a world mesh kept".into());
    }
    let take_text = |next: &mut dyn FnMut() -> Result<u64, String>| -> Result<String, String> {
        let n = next()? as usize;
        let b: Vec<u8> = (0..n.div_ceil(8)).map(|_| next()).collect::<Result<Vec<_>, _>>()?.into_iter().flat_map(u64::to_le_bytes).take(n).collect();
        String::from_utf8(b).map_err(|e| e.to_string())
    };
    let note = take_text(&mut next)?;
    let coned = next()? != 0;
    let nv = next()? as usize;
    let vals: Vec<u64> = (0..nv).map(|_| next()).collect::<Result<_, _>>()?;
    val::dict().define(&vals);
    let nr = next()? as usize;
    let mut rels = Vec::with_capacity(nr);
    for _ in 0..nr {
        let name = take_text(&mut next)?;
        let (arity, plain, n, len) = (next()? as usize, next()? != 0, next()? as usize, next()? as usize);
        let rows: Vec<u64> = (0..len).map(|_| next()).collect::<Result<_, _>>()?;
        rels.push((name, arity, plain, n, rows));
    }
    // (the last word is the sum: a word before it is the state's length)
    let state = if i + 1 < words.len() {
        let n = words[i] as usize;
        words.get(i + 1..i + 1 + n).ok_or("the state kept ends early")?.to_vec()
    } else {
        Vec::new()
    };
    Ok(Image { note, coned, rels, state })
}
