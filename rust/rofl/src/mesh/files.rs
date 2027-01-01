//! WHAT EACH FILE OF A WORLD STATES: beside the facts a world was given, a kept world holds which of its files stated
//! each. A later run reads again only the files whose text moved, and takes what the others state from the kept world;
//! a file's old facts are the kept ones, so that the change is told from the files changed, not from the whole world.

use super::val::{self, Val};
use super::resume::Facts;
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

/// Of a relation by its name and arity, rows of it: flat words, none where it has no argument.
pub type Part<'a> = (&'a str, usize, &'a [Val]);

/// A file's length and the time of its last change, in nanoseconds.
pub type Stamp = (u64, u64);

/// The stamp of the file at `p`, where the time is a second past: a file changed within the clock's tick of its last
/// change keeps its time, so a stamp taken then could vouch for bytes written after it.
pub fn stamp(p: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(p).ok()?;
    let t = m.modified().ok()?;
    let past = t.elapsed().ok()? >= std::time::Duration::from_secs(1);
    let at = t.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos() as u64;
    past.then_some((m.len(), at))
}

pub fn text_hash(t: &[u8]) -> u64 {
    let mut s = crate::arena::Sum::default();
    s.add(t);
    s.value()
}

/// What one file states: of each relation, the ranges of its rows among the world's (`Files::keys`, a range counts words).
#[derive(Default, Clone)]
pub struct Stated {
    pub path: String,
    pub stamp: Option<Stamp>,
    pub hash: u64,
    /// It says facts alone, none of which shapes the program: a run may take them without reading it.
    pub plain: bool,
    /// A fact it states is of the tick it is told in.
    pub ticked: bool,
    pub rows: Vec<(usize, Vec<Range<usize>>)>,
    /// The relations it is a source of, as `edb` says them.
    pub edb: Vec<Val>,
    /// Its text, where it says more than facts.
    pub text: Option<Arc<str>>,
    /// The file of the kept world it was taken from, unread.
    pub kept: Option<usize>,
}

/// What every file of a world states of the facts it was given.
#[derive(Default, Clone)]
pub struct Files {
    pub keys: Vec<(String, usize)>,
    pub of: Vec<Stated>,
}

pub const EDB: &str = "edb[main]";

impl Files {
    /// The rows of file `i`, `facts` the ones the world was given.
    pub fn parts<'a>(&'a self, i: usize, facts: &'a Facts) -> Vec<Part<'a>> {
        let at = by_key(facts);
        self.parts_at(i, &at)
    }

    fn parts_at<'a>(&'a self, i: usize, at: &BTreeMap<(&str, usize), &'a [Val]>) -> Vec<Part<'a>> {
        self.of[i].rows.iter().flat_map(|(k, runs)| {
            let (n, a) = &self.keys[*k];
            let rows = at.get(&(n.as_str(), *a)).copied().unwrap_or(&[]);
            runs.iter().map(move |r| (n.as_str(), *a, &rows[r.clone()]))
        }).collect()
    }

    /// Of each relation every row of which a file states, how many words the files state of it.
    fn whole(&self, facts: &Facts) -> BTreeMap<(String, usize), usize> {
        let mut runs: BTreeMap<(&str, usize), Vec<&Range<usize>>> = BTreeMap::new();
        for (k, rs) in self.of.iter().flat_map(|f| &f.rows) {
            let (n, a) = &self.keys[*k];
            runs.entry((n.as_str(), *a)).or_default().extend(rs);
        }
        facts.iter().filter(|(n, a, rows)| {
            let Some(rs) = runs.get_mut(&(n.as_str(), *a)).filter(|_| *a > 0) else { return false };
            rs.sort_unstable_by_key(|r| r.start);
            rs.iter().fold(0, |to, r| if r.start <= to { to.max(r.end) } else { to }) == rows.len()
        }).map(|(n, a, rows)| ((n.clone(), *a), rows.len())).collect()
    }

    /// What `Kept::read` reads: each file, what it states, the relations files account for, and the values of the
    /// relations the world did not hold (`held`) as they were read, which nothing else kept names.
    pub fn words(&self, facts: &Facts, held: impl Fn(&str, usize) -> bool) -> Vec<u64> {
        let at = by_key(facts);
        let mut out = vec![self.of.len() as u64];
        for (i, f) in self.of.iter().enumerate() {
            super::resume::text(&mut out, &f.path);
            let (len, t) = f.stamp.unwrap_or_default();
            out.extend([len, t, f.hash, f.plain as u64 | (f.ticked as u64) << 1, f.edb.len() as u64]);
            out.extend(&f.edb);
            let parts = self.parts_at(i, &at);
            out.push(parts.len() as u64);
            for (n, a, rows) in parts {
                super::resume::text(&mut out, n);
                out.extend([a as u64, rows.len() as u64]);
                out.extend(rows);
            }
        }
        let whole = self.whole(facts);
        out.push(whole.len() as u64);
        for ((n, a), len) in whole {
            super::resume::text(&mut out, &n);
            out.extend([a as u64, len as u64]);
        }
        let mut vals = Vec::new();
        super::resume::name_values(facts.iter().filter(|f| !held(&f.0, f.1)).flat_map(|f| &f.2), &mut vals);
        out.push(vals.len() as u64);
        out.extend(vals);
        out
    }
}

pub fn by_key(facts: &Facts) -> BTreeMap<(&str, usize), &[Val]> {
    let mut at = BTreeMap::new();
    for (n, a, rows) in facts {
        at.entry((n.as_str(), *a)).or_insert(rows.as_slice());
    }
    at
}

/// A file as the kept world has it.
pub struct KeptFile {
    pub path: String,
    pub stamp: Option<Stamp>,
    pub hash: u64,
    pub plain: bool,
    pub ticked: bool,
    pub edb: &'static [Val],
    pub rows: Vec<(String, usize, &'static [Val])>,
}

impl KeptFile {
    /// Whether the file reads as it did when the world was kept.
    pub fn still(&self) -> bool {
        let p = Path::new(&self.path);
        let now = stamp(p);
        now.is_some() && now == self.stamp || std::fs::metadata(p).is_ok_and(|m| self.stamp.is_none_or(|s| s.0 == m.len())) && std::fs::read(p).is_ok_and(|t| text_hash(&t) == self.hash)
    }
}

/// What the files of a kept world state, read where the file holds it.
pub struct Kept {
    pub of: Vec<KeptFile>,
    whole: BTreeMap<(String, usize), usize>,
}

impl Kept {
    pub fn read(ws: &'static [u64]) -> Option<Kept> {
        let mut c = super::resume::Cursor(ws, 0);
        let mut all = || -> Result<Kept, String> {
            let mut of = Vec::new();
            for _ in 0..c.word()? {
                let path = c.text()?;
                let stamp = Some((c.word()?, c.word()?)).filter(|s| s.1 != 0);
                let (hash, how, ne) = (c.word()?, c.word()?, c.word()? as usize);
                let edb = &ws[c.take(ne)?];
                let rows = (0..c.word()?).map(|_| {
                    let (n, a, len) = (c.text()?, c.word()? as usize, c.word()? as usize);
                    Ok((n, a, &ws[c.take(len)?]))
                }).collect::<Result<_, String>>()?;
                of.push(KeptFile { path, stamp, hash, plain: how & 1 != 0, ticked: how & 2 != 0, edb, rows });
            }
            let whole = (0..c.word()?).map(|_| Ok(((c.text()?, c.word()? as usize), c.word()? as usize))).collect::<Result<_, String>>()?;
            let n = c.word()? as usize;
            val::dict().define(&ws[c.take(n)?]);
            Ok(Kept { of, whole })
        };
        all().ok().filter(|k| !k.of.is_empty())
    }
}

/// The facts come and gone since the world was kept: `was` and `now` the facts it evaluated then and now, `read` those
/// its files gave now, `kept` and `files` what each file stated. A relation every row of which a file states is told
/// from the files read again alone, but where a cone's cut left some of its rows out.
pub fn moved(kept: &Kept, was: &[(&str, usize, &[Val])], files: &Files, read: &Facts, now: &Facts) -> (Facts, Facts) {
    let at = by_key(read);
    let whole = files.whole(read);
    let now: Vec<(&str, usize, &[Val])> = now.iter().map(|(n, a, rows)| (n.as_str(), *a, rows.as_slice())).collect();
    let lens = |fs: &[(&str, usize, &[Val])]| fs.iter().fold(BTreeMap::new(), |mut m: BTreeMap<(String, usize), usize>, (n, a, rows)| {
        *m.entry((n.to_string(), *a)).or_default() += rows.len();
        m
    });
    let (was_len, now_len) = (lens(was), lens(&now));
    let told = |n: &str, a: usize| {
        let k = (n.to_string(), a);
        let same = |of: &BTreeMap<(String, usize), usize>, had: &BTreeMap<(String, usize), usize>| had.get(&k).copied().unwrap_or(0) == of.get(&k).copied().unwrap_or(0);
        a > 0 && !super::shapes(n) && same(&kept.whole, &was_len) && same(&whole, &now_len)
    };
    let rest = |fs: &[(&str, usize, &[Val])]| -> Facts { fs.iter().filter(|f| !told(f.0, f.1)).map(|&(n, a, rows)| {
        super::image::sound(rows);
        (n.to_string(), a, rows.to_vec())
    }).collect() };
    let (mut come, mut went) = super::diff(&rest(was), &rest(&now));
    let same: std::collections::HashSet<usize> = files.of.iter().filter_map(|f| f.kept).collect();
    let mut sides: BTreeMap<(&str, usize), [Vec<&[Val]>; 2]> = BTreeMap::new();
    for (n, a, rows) in kept.of.iter().enumerate().filter(|(i, _)| !same.contains(i)).flat_map(|(_, f)| &f.rows) {
        sides.entry((n, *a)).or_default()[0].push(rows);
    }
    let read: Vec<Vec<Part>> = (0..files.of.len()).filter(|&i| files.of[i].kept.is_none()).map(|i| files.parts_at(i, &at)).collect();
    for &(n, a, rows) in read.iter().flatten() {
        sides.entry((n, a)).or_default()[1].push(rows);
    }
    let sides: Vec<_> = sides.into_iter().filter(|((n, a), _)| told(n, *a)).collect();
    let sides = super::image::threads(sides.len(), |i| {
        let ((n, a), [old, new]) = (sides[i].0, &sides[i].1);
        let stays = |r: &mut dyn FnMut(&[Val])| same.iter().flat_map(|&i| &kept.of[i].rows).filter(|x| x.0 == n && x.1 == a).for_each(|x| r(x.2));
        let set = |of: &[&[Val]]| -> crate::mesh::HashSet<Vec<Val>> { of.iter().flat_map(|r| r.chunks(a)).map(<[Val]>::to_vec).collect() };
        let (old, new) = (set(old), set(new));
        let (mut c, mut g): (crate::mesh::HashSet<&[Val]>, crate::mesh::HashSet<&[Val]>) = (new.difference(&old).map(Vec::as_slice).collect(), old.difference(&new).map(Vec::as_slice).collect());
        // (a fact a file unread states too neither came nor went)
        if !c.is_empty() || !g.is_empty() {
            stays(&mut |rows| rows.chunks(a).for_each(|r| {
                c.remove(r);
                g.remove(r);
            }));
        }
        [c, g].map(|rows| {
            let mut rows: Vec<&[Val]> = rows.into_iter().collect();
            rows.sort_unstable();
            (n.to_string(), a, rows.concat())
        })
    });
    for (c, g) in sides.into_iter().map(Into::into) {
        come.extend(Some(c).filter(|f: &(String, usize, Vec<Val>)| !f.2.is_empty()));
        went.extend(Some(g).filter(|f: &(String, usize, Vec<Val>)| !f.2.is_empty()));
    }
    (come, went)
}

/// The kept files a world read next takes unread where they read as they did (`world::load`).
pub static KEPT: std::sync::Mutex<Option<Arc<Kept>>> = std::sync::Mutex::new(None);

/// Whether a fact of the relation `name` says something of the program, which a session has to read.
pub fn says(name: &str) -> bool {
    super::shapes(name) || name.contains("[fixpointplan]")
}
