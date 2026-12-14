//! A WORLD KEPT IN A SHARED STORE (`ROFL_STORE`, docs/cli.md, *A world kept in a shared store*). The files of a
//! kept world are cut into pages by their content, each page stored under the hash of its bytes and never written
//! again, and the world's root, the list of its files and their pages, stored under the world's name and replaced
//! only over the root it was read as (compare and swap). A question verb takes the root and the pages it lacks before
//! it opens its kept world, all of them in one wave, and after it kept a world puts the pages the store lacks, then
//! the root. Engines that share a store and the paths of their files evaluate a world once; an edit puts only the
//! pages it moved. The store is a directory, or an S3 bucket (`s3://host[:port]/bucket[/prefix]`, path-style, over
//! http, the keys in `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_REGION`): MinIO, or S3 itself.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// How many requests a wave keeps in flight.
const WAVE: usize = 32;

pub enum Cond {
    Absent,
    Tag(String),
}

pub trait Store: Send + Sync {
    /// The object at `key` and its tag, if there is one.
    fn get(&self, key: &str) -> Result<Option<(Vec<u8>, String)>, String>;
    fn has(&self, key: &str) -> Result<bool, String>;
    /// `bytes` put at `key` if `cond` holds there: false if it did not.
    fn put(&self, key: &str, bytes: &[u8], cond: Option<Cond>) -> Result<bool, String>;
}

/// This run as node `i` of `n` evaluating one world with the others, `ROFL_NODE=i/n/run`, through the store.
pub fn node() -> Option<Result<rofl::engine::dist::Dist, String>> {
    let at = std::env::var("ROFL_NODE").ok().filter(|v| !v.is_empty())?;
    let parse = || -> Result<rofl::engine::dist::Dist, String> {
        let bad = || format!("ROFL_NODE={at}: say it as node/nodes/run, as 0/3/r1");
        let mut p = at.splitn(3, '/');
        let i: u32 = p.next().and_then(|x| x.parse().ok()).ok_or_else(bad)?;
        let n: u32 = p.next().and_then(|x| x.parse().ok()).ok_or_else(bad)?;
        let run = p.next().filter(|r| !r.is_empty() && !r.contains('/')).ok_or_else(bad)?;
        if i >= n || n > 31 {
            return Err(bad());
        }
        let at = std::env::var("ROFL_STORE").unwrap_or_default();
        if let Some(addresses) = at.strip_prefix("tcp://") {
            let addresses: Vec<String> = addresses.split(',').map(str::to_string).collect();
            if addresses.len() != n as usize {
                return Err(format!("ROFL_STORE={at}: {} addresses for {n} nodes; give each node's, node 0's first", addresses.len()));
            }
            return Ok(rofl::engine::dist::Dist::new(i, n, run.to_string(), std::sync::Arc::new(crate::wire::Wire::connect(i, addresses)?)));
        }
        let st = store().ok_or("ROFL_NODE needs ROFL_STORE: the nodes meet through it")??;
        Ok(rofl::engine::dist::Dist::new(i, n, run.to_string(), std::sync::Arc::new(Swap(st))))
    };
    Some(parse())
}

struct Swap(Box<dyn Store>);

impl rofl::engine::dist::Exchange for Swap {
    fn put(&self, key: &str, bytes: &[u8]) -> Result<(), String> {
        self.0.put(key, bytes, None).map(|_| ())
    }
    fn get(&self, key: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(self.0.get(key)?.map(|(b, _)| b))
    }
}

/// The store `ROFL_STORE` names, if any.
pub fn store() -> Option<Result<Box<dyn Store>, String>> {
    let at = std::env::var("ROFL_STORE").ok().filter(|v| !v.is_empty())?;
    if at.starts_with("tcp://") {
        return Some(Err(format!("ROFL_STORE={at}: tcp:// is where the nodes of one world meet (ROFL_NODE), not a store of worlds")));
    }
    Some(match at.strip_prefix("s3://") {
        Some(rest) => s3(rest),
        None => Ok(Box::new(Dir(PathBuf::from(at)))),
    })
}

fn sha(b: &[u8]) -> String {
    #[cfg(feature = "net")]
    {
        ring::digest::digest(&ring::digest::SHA256, b).as_ref().iter().map(|x| format!("{x:02x}")).collect()
    }
    #[cfg(not(feature = "net"))]
    {
        format!("{}{:016x}", rofl::arena::Sum::of(b), b.len())
    }
}

/// The pages of `b`, cut where a rolling hash of the last bytes says (so an edit moves only the pages it falls in):
/// from 256 KB to 4 MB, about 1 MB.
pub fn cut(b: &[u8]) -> Vec<&[u8]> {
    const MIN: usize = 1 << 18;
    const MAX: usize = 1 << 22;
    static GEAR: std::sync::OnceLock<[u64; 256]> = std::sync::OnceLock::new();
    let gear = GEAR.get_or_init(|| {
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        std::array::from_fn(|_| {
            x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        })
    });
    let mut out = Vec::new();
    let mut at = 0;
    while at < b.len() {
        let end = (at + MAX).min(b.len());
        let mut cut = end;
        let mut h = 0u64;
        for (i, &c) in b[at..end].iter().enumerate().skip(MIN.min(end - at)) {
            h = (h << 1).wrapping_add(gear[c as usize]);
            if h >> 44 == 0 {
                cut = at + i + 1;
                break;
            }
        }
        out.push(&b[at..cut]);
        at = cut;
    }
    out
}

/// `f` over `items`, `WAVE` at a time on threads of their own: the first error, else every result in order.
fn wave<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> Result<R, String> + Sync) -> Result<Vec<R>, String> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<Result<R, String>>>> = items.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|sc| {
        for _ in 0..WAVE.min(items.len()) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(it) = items.get(k) else { break };
                *out[k].lock().unwrap() = Some(f(it));
            });
        }
    });
    out.into_iter().map(|m| m.into_inner().unwrap().expect("every item done")).collect()
}

/// The files of the world kept at `slot`: its volume and the volumes beside it under its name.
fn files_of(slot: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(stem)) = (slot.parent(), slot.file_stem().map(|s| s.to_string_lossy().into_owned())) else { return Vec::new() };
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "vol") && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&format!("{stem}."))))
        .collect();
    v.sort();
    v
}

fn name(p: &Path) -> String {
    p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())
}

/// A file by its length and its inode, to know it unchanged since the root was noted: a kept world is written
/// anew and renamed, and only touched in place (`volume::touch`), which moves its times.
fn stamp(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    #[cfg(unix)]
    let ino = std::os::unix::fs::MetadataExt::ino(&m);
    #[cfg(not(unix))]
    let ino = m.modified().ok().map_or(0, |t| t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64));
    Some(format!("{} {ino}", m.len()))
}

/// What this engine last took from or gave the store for `slot`: the root's tag, the root, and its files' stamps.
struct Noted {
    tag: String,
    root: Value,
    stamps: Vec<(String, String)>,
}

fn note_path(slot: &Path) -> PathBuf {
    slot.with_extension("root")
}

fn noted(slot: &Path) -> Option<Noted> {
    let v: Value = serde_json::from_slice(&std::fs::read(note_path(slot)).ok()?).ok()?;
    let stamps = v["stamps"].as_object()?.iter().filter_map(|(k, s)| Some((k.clone(), s.as_str()?.to_string()))).collect();
    Some(Noted { tag: v["tag"].as_str()?.to_string(), root: v["root"].clone(), stamps })
}

fn note(slot: &Path, tag: &str, root: &Value) {
    let dir = slot.parent().unwrap_or(Path::new("."));
    let stamps: serde_json::Map<String, Value> = files_of(slot).iter().filter_map(|p| Some((name(p), Value::String(stamp(p)?)))).collect();
    let tmp = dir.join(format!(".root.{}", std::process::id()));
    if std::fs::write(&tmp, json!({"tag": tag, "root": root, "stamps": stamps}).to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, note_path(slot));
    }
}

/// The pages of the file `p` (`m` its bytes) and their lengths: as `n` noted them while the file is as it was then,
/// under whatever name, else cut and hashed.
fn pages_of(p: &Path, m: &[u8], n: Option<&Noted>) -> Vec<(String, usize)> {
    // (by its inode, as a file set aside keeps it under another name)
    let now = stamp(p);
    let noted = n.and_then(|n| {
        let nm = &n.stamps.iter().find(|(_, s)| now.as_ref() == Some(s))?.0;
        let f = n.root["files"].as_array()?.iter().find(|f| f["name"].as_str() == Some(nm))?;
        let hs = f["pages"].as_array()?.iter().map(|h| h.as_str().map(str::to_string));
        let lens = f["lens"].as_array()?.iter().map(|l| l.as_u64().map(|l| l as usize));
        hs.zip(lens).map(|(h, l)| Some((h?, l?))).collect::<Option<Vec<_>>>()
    });
    noted.filter(|v| v.iter().map(|x| x.1).sum::<usize>() == m.len()).unwrap_or_else(|| cut(m).into_iter().map(|pg| (sha(pg), pg.len())).collect())
}

/// Whether the files of `slot` are as `n` noted them.
fn unchanged(slot: &Path, n: &Noted) -> bool {
    let now: Vec<(String, String)> = files_of(slot).iter().filter_map(|p| Some((name(p), stamp(p)?))).collect();
    let mut was = n.stamps.clone();
    was.sort();
    now == was
}

fn root_key(slot: &Path) -> String {
    format!("roots/{}", slot.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned()))
}

/// The world the store holds for `slot`, made the local one where it differs: its pages this engine lacks fetched
/// in one wave, its files written whole, a local file the root does not name taken out. Said on stderr.
pub fn fetch(st: &dyn Store, slot: &str) -> Result<(), String> {
    let slot = Path::new(slot);
    let t = std::time::Instant::now();
    let Some((body, tag)) = st.get(&root_key(slot))? else { return Ok(()) };
    let n = noted(slot);
    if n.as_ref().is_some_and(|n| n.tag == tag && unchanged(slot, n)) {
        return Ok(());
    }
    let root: Value = serde_json::from_slice(&body).map_err(|e| format!("the store's root for {}: {e}", name(slot)))?;
    let files = root["files"].as_array().ok_or("a root without files")?;
    let dir = slot.parent().ok_or("a slot without a directory")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // the pages already here, by the files of this slot as they are
    let mut have: std::collections::HashMap<String, (usize, usize, usize)> = std::collections::HashMap::new();
    let local: Vec<(PathBuf, memmap2::Mmap)> = files_of(slot).into_iter().filter_map(|p| {
        let f = std::fs::File::open(&p).ok()?;
        // SAFETY: a kept world's file is replaced by rename, never written in place.
        let m = unsafe { memmap2::Mmap::map(&f) }.ok()?;
        Some((p, m))
    }).collect();
    let mut whole: std::collections::HashMap<Vec<String>, usize> = std::collections::HashMap::new();
    for (k, (p, m)) in local.iter().enumerate() {
        let mut at = 0;
        let pages = pages_of(p, m, n.as_ref());
        for (h, len) in &pages {
            have.entry(h.clone()).or_insert((k, at, *len));
            at += len;
        }
        whole.insert(pages.into_iter().map(|x| x.0).collect(), k);
    }
    let mut want: Vec<String> = files.iter().flat_map(|f| f["pages"].as_array().into_iter().flatten()).filter_map(|h| h.as_str()).filter(|h| !have.contains_key(*h)).map(str::to_string).collect();
    want.sort();
    want.dedup();
    let got = wave(&want, |h| {
        let b = st.get(&format!("pages/{h}"))?.ok_or_else(|| format!("the store has no page {h}, which its root names"))?.0;
        if sha(&b) != *h {
            return Err(format!("the store's page {h} holds other bytes"));
        }
        Ok(b)
    })?;
    let got: std::collections::HashMap<&str, Vec<u8>> = want.iter().map(String::as_str).zip(got).collect();
    let mut wrote = Vec::new();
    for f in files {
        let nm = f["name"].as_str().ok_or("a root's file without a name")?;
        let tmp = dir.join(format!(".{nm}.{}", std::process::id()));
        // (a file here whole under another name is linked, not written again)
        let hs: Vec<String> = f["pages"].as_array().into_iter().flatten().filter_map(|h| h.as_str().map(str::to_string)).collect();
        if let Some(&k) = whole.get(&hs) {
            if std::fs::hard_link(&local[k].0, &tmp).is_ok() {
                wrote.push((tmp, dir.join(nm)));
                continue;
            }
        }
        let mut out = std::io::BufWriter::new(std::fs::File::create(&tmp).map_err(|e| e.to_string())?);
        for h in f["pages"].as_array().into_iter().flatten().filter_map(|h| h.as_str()) {
            use std::io::Write;
            let bytes: &[u8] = match (got.get(h), have.get(h)) {
                (Some(b), _) => b,
                (None, Some(&(k, at, len))) => &local[k].1[at..at + len],
                _ => return Err(format!("page {h} neither here nor fetched")),
            };
            out.write_all(bytes).map_err(|e| e.to_string())?;
        }
        out.into_inner().map_err(|e| e.to_string())?.sync_all().map_err(|e| e.to_string())?;
        wrote.push((tmp, dir.join(nm)));
    }
    drop(local);
    let named: Vec<PathBuf> = wrote.iter().map(|(_, p)| p.clone()).collect();
    for p in files_of(slot) {
        if !named.contains(&p) {
            let _ = std::fs::remove_file(p);
        }
    }
    for (tmp, p) in wrote {
        std::fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
    }
    note(slot, &tag, &root);
    let bytes: usize = got.values().map(Vec::len).sum();
    eprintln!("the world was taken from the store: {} of its {} pages fetched ({}) in {} ms", want.len(), files.iter().map(|f| f["pages"].as_array().map_or(0, Vec::len)).sum::<usize>(), crate::kept::said_size(bytes as u64), t.elapsed().as_millis());
    Ok(())
}

/// The world kept at `slot` given to the store where it changed since it was taken or given: the pages the store
/// lacks, then the root over the one noted. Said on stderr; a root another engine replaced first is left as it is.
pub fn push(st: &dyn Store, slot: &str) -> Result<(), String> {
    let slot = Path::new(slot);
    let n = noted(slot);
    if n.as_ref().is_some_and(|n| unchanged(slot, n)) {
        return Ok(());
    }
    let paths = files_of(slot);
    if paths.is_empty() {
        return Ok(());
    }
    let t = std::time::Instant::now();
    let maps: Vec<memmap2::Mmap> = paths.iter().map(|p| {
        let f = std::fs::File::open(p).map_err(|e| e.to_string())?;
        // SAFETY: a kept world's file is replaced by rename, never written in place.
        unsafe { memmap2::Mmap::map(&f) }.map_err(|e| e.to_string())
    }).collect::<Result<_, _>>()?;
    let known: std::collections::HashSet<String> = n.as_ref().map(|n| n.root["files"].as_array().into_iter().flatten().flat_map(|f| f["pages"].as_array().into_iter().flatten()).filter_map(|h| h.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let mut files = Vec::new();
    let mut pages: Vec<(String, &[u8])> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (p, m) in paths.iter().zip(&maps) {
        let (mut hs, mut lens, mut at) = (Vec::new(), Vec::new(), 0);
        for (h, len) in pages_of(p, m, n.as_ref()) {
            if !known.contains(&h) && seen.insert(h.clone()) {
                pages.push((h.clone(), &m[at..at + len]));
            }
            hs.push(h);
            lens.push(len);
            at += len;
        }
        files.push(json!({"name": name(p), "len": m.len(), "pages": hs, "lens": lens}));
    }
    let lacks: Vec<bool> = wave(&pages, |(h, _)| st.has(&format!("pages/{h}")).map(|b| !b))?;
    let send: Vec<&(String, &[u8])> = pages.iter().zip(&lacks).filter(|(_, l)| **l).map(|(p, _)| p).collect();
    wave(&send, |(h, b)| st.put(&format!("pages/{h}"), b, None).map(|_| ()))?;
    let root = json!({"files": files});
    let body = root.to_string();
    let cond = match &n {
        Some(n) => Cond::Tag(n.tag.clone()),
        None => Cond::Absent,
    };
    if !st.put(&root_key(slot), body.as_bytes(), Some(cond))? {
        eprintln!("the store holds this world as another engine kept it since: left as it is, taken at the next question");
        return Ok(());
    }
    let tag = st.get(&root_key(slot))?.map(|(_, t)| t).unwrap_or_default();
    note(slot, &tag, &root);
    let bytes: usize = send.iter().map(|(_, b)| b.len()).sum();
    eprintln!("the world was given to the store: {} new pages of {} ({}) in {} ms", send.len(), files.iter().map(|f| f["pages"].as_array().map_or(0, Vec::len)).sum::<usize>(), crate::kept::said_size(bytes as u64), t.elapsed().as_millis());
    Ok(())
}

/// A directory as a store: an object a file, put by a link (a page, once) or a rename under a lock (a root).
struct Dir(PathBuf);

impl Store for Dir {
    fn get(&self, key: &str) -> Result<Option<(Vec<u8>, String)>, String> {
        match std::fs::read(self.0.join(key)) {
            Ok(b) => {
                let t = sha(&b);
                Ok(Some((b, t)))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", self.0.join(key).display())),
        }
    }
    fn has(&self, key: &str) -> Result<bool, String> {
        Ok(self.0.join(key).exists())
    }
    fn put(&self, key: &str, bytes: &[u8], cond: Option<Cond>) -> Result<bool, String> {
        let p = self.0.join(key);
        let dir = p.parent().ok_or("a key without a directory")?;
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let tmp = dir.join(format!(".{}.{}.{:?}", name(&p), std::process::id(), std::thread::current().id()));
        std::fs::write(&tmp, bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
        let _lock = Lock::of(&dir.join(".lock"))?;
        let holds = match &cond {
            None => true,
            Some(Cond::Absent) => !p.exists(),
            Some(Cond::Tag(t)) => self.get(key)?.is_some_and(|(_, now)| now == *t),
        };
        if holds {
            std::fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
        Ok(holds)
    }
}

/// An exclusive lock on a file, held while it lives.
struct Lock(std::fs::File);

impl Lock {
    fn of(p: &Path) -> Result<Lock, String> {
        let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(p).map_err(|e| format!("{}: {e}", p.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::io::AsRawFd;
            // SAFETY: the descriptor is the open file's.
            if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX) } != 0 {
                return Err(format!("{}: no lock", p.display()));
            }
        }
        Ok(Lock(f))
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::io::AsRawFd;
            // SAFETY: the descriptor is the open file's.
            unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_UN) };
        }
    }
}

#[cfg(not(feature = "net"))]
fn s3(_: &str) -> Result<Box<dyn Store>, String> {
    Err("ROFL_STORE names an S3 bucket, and this rofl was built without `net`".into())
}

#[cfg(feature = "net")]
fn s3(rest: &str) -> Result<Box<dyn Store>, String> {
    let (host, path) = rest.split_once('/').ok_or("ROFL_STORE=s3://host[:port]/bucket[/prefix]")?;
    let (bucket, prefix) = path.split_once('/').map_or((path, ""), |(b, p)| (b, p.trim_end_matches('/')));
    let var = |k: &str| std::env::var(k).map_err(|_| format!("ROFL_STORE names an S3 bucket: {k} is not set"));
    Ok(Box::new(S3 {
        host: host.to_string(),
        bucket: bucket.to_string(),
        prefix: prefix.to_string(),
        id: var("AWS_ACCESS_KEY_ID")?,
        secret: var("AWS_SECRET_ACCESS_KEY")?,
        region: std::env::var("AWS_REGION").unwrap_or_else(|_| "us-east-1".into()),
        http: reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(300)).pool_max_idle_per_host(WAVE).build().map_err(|e| e.to_string())?,
    }))
}

#[cfg(feature = "net")]
struct S3 {
    host: String,
    bucket: String,
    prefix: String,
    id: String,
    secret: String,
    region: String,
    http: reqwest::blocking::Client,
}

#[cfg(feature = "net")]
impl S3 {
    /// A request signed by AWS Signature Version 4, path-style.
    fn send(&self, method: reqwest::Method, key: &str, body: &[u8], extra: &[(&str, String)]) -> Result<reqwest::blocking::Response, String> {
        let key = if self.prefix.is_empty() { key.to_string() } else { format!("{}/{key}", self.prefix) };
        let uri = format!("/{}/{}", self.bucket, key.split('/').map(enc).collect::<Vec<_>>().join("/"));
        let (hs, auth) = sign(method.as_str(), &self.host, &uri, &sha(body), &now(), extra, (&self.id, &self.secret, &self.region));
        let mut rq = self.http.request(method, format!("http://{}{uri}", self.host)).body(body.to_vec());
        for (k, v) in hs.iter().filter(|(k, _)| k != "host") {
            rq = rq.header(k, v);
        }
        rq.header("authorization", auth).send().map_err(|e| format!("the store at {}: {e}", self.host))
    }
}

/// The headers to send and the authorization of a request by AWS Signature Version 4, at `stamp`
/// (`YYYYMMDDTHHMMSSZ`), the key's id, secret and region.
#[cfg(feature = "net")]
fn sign(method: &str, host: &str, uri: &str, payload: &str, stamp: &str, extra: &[(&str, String)], (id, secret, region): (&str, &str, &str)) -> (Vec<(String, String)>, String) {
    use ring::hmac;
    let date = &stamp[..8];
    let mut hs: Vec<(String, String)> = vec![("host".into(), host.into()), ("x-amz-content-sha256".into(), payload.into()), ("x-amz-date".into(), stamp.into())];
    hs.extend(extra.iter().map(|(k, v)| (k.to_ascii_lowercase(), v.clone())));
    hs.sort();
    let canon_h: String = hs.iter().map(|(k, v)| format!("{k}:{}\n", v.trim())).collect();
    let signed = hs.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>().join(";");
    let canon = format!("{method}\n{uri}\n\n{canon_h}\n{signed}\n{payload}");
    let scope = format!("{date}/{region}/s3/aws4_request");
    let to_sign = format!("AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{}", sha(canon.as_bytes()));
    let mac = |k: &[u8], m: &str| hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, k), m.as_bytes()).as_ref().to_vec();
    let k = mac(&mac(&mac(&mac(format!("AWS4{secret}").as_bytes(), date), region), "s3"), "aws4_request");
    let sig: String = mac(&k, &to_sign).iter().map(|x| format!("{x:02x}")).collect();
    let auth = format!("AWS4-HMAC-SHA256 Credential={id}/{scope}, SignedHeaders={signed}, Signature={sig}");
    (hs, auth)
}

#[cfg(feature = "net")]
fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The date and the time now, as Signature Version 4 writes them.
#[cfg(feature = "net")]
fn now() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    // days to a civil date (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

#[cfg(feature = "net")]
impl Store for S3 {
    fn get(&self, key: &str) -> Result<Option<(Vec<u8>, String)>, String> {
        let r = self.send(reqwest::Method::GET, key, b"", &[])?;
        match r.status().as_u16() {
            404 => Ok(None),
            200 => {
                let tag = r.headers().get("etag").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
                Ok(Some((r.bytes().map_err(|e| e.to_string())?.to_vec(), tag)))
            }
            c => Err(format!("the store at {} answered {c} to GET {key}: {}", self.host, r.text().unwrap_or_default())),
        }
    }
    fn has(&self, key: &str) -> Result<bool, String> {
        let r = self.send(reqwest::Method::HEAD, key, b"", &[])?;
        match r.status().as_u16() {
            404 => Ok(false),
            200 => Ok(true),
            c => Err(format!("the store at {} answered {c} to HEAD {key}", self.host)),
        }
    }
    fn put(&self, key: &str, bytes: &[u8], cond: Option<Cond>) -> Result<bool, String> {
        let extra: Vec<(&str, String)> = match cond {
            None => vec![],
            Some(Cond::Absent) => vec![("if-none-match", "*".into())],
            Some(Cond::Tag(t)) => vec![("if-match", t)],
        };
        let r = self.send(reqwest::Method::PUT, key, bytes, &extra)?;
        match r.status().as_u16() {
            200 => Ok(true),
            412 | 409 => Ok(false),
            c => Err(format!("the store at {} answered {c} to PUT {key}: {}", self.host, r.text().unwrap_or_default())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_moves_only_the_pages_it_falls_in() {
        let mut x = 1u64;
        let a: Vec<u8> = (0..12 << 20).map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        }).collect();
        let mut b = a.clone();
        b.splice(5 << 20..5 << 20, b"an edit".iter().copied());
        let (pa, pb) = (cut(&a), cut(&b));
        assert_eq!(pa.concat(), a);
        assert!(pa.iter().all(|p| p.len() <= 1 << 22) && pa.len() > 4);
        let ha: std::collections::HashSet<String> = pa.iter().map(|p| sha(p)).collect();
        let moved = pb.iter().filter(|p| !ha.contains(&sha(p))).count();
        assert!(moved <= 2, "{moved} of {} pages moved: {:?} {:?}", pb.len(), pa.iter().map(|p| p.len()).collect::<Vec<_>>(), pb.iter().map(|p| p.len()).collect::<Vec<_>>());
    }

    /// The signature botocore's SigV4Auth gives the same request.
    #[cfg(feature = "net")]
    #[test]
    fn a_request_is_signed_as_s3_signs_it() {
        let (_, auth) = sign("PUT", "127.0.0.1:9101", "/rofl/t1/pages/ab", &sha(b"hello"), "20261129T112529Z", &[("if-none-match", "*".into())], ("k", "s", "us-east-1"));
        assert_eq!(auth, "AWS4-HMAC-SHA256 Credential=k/20261129/us-east-1/s3/aws4_request, SignedHeaders=host;if-none-match;x-amz-content-sha256;x-amz-date, Signature=ac1c22d0f38dac17dc58ddda722c6cd1a52fa40600380b6bf5ad4647de0e6a20");
    }

    #[test]
    fn a_root_is_replaced_only_over_the_one_it_was_read_as() {
        let d = std::env::temp_dir().join(format!("rofl-store-test-{}", std::process::id()));
        let st = Dir(d.clone());
        assert!(st.put("roots/w", b"one", Some(Cond::Absent)).unwrap());
        assert!(!st.put("roots/w", b"two", Some(Cond::Absent)).unwrap());
        let (_, t) = st.get("roots/w").unwrap().unwrap();
        assert!(st.put("roots/w", b"two", Some(Cond::Tag(t.clone()))).unwrap());
        assert!(!st.put("roots/w", b"three", Some(Cond::Tag(t))).unwrap());
        assert_eq!(st.get("roots/w").unwrap().unwrap().0, b"two");
        let _ = std::fs::remove_dir_all(d);
    }
}
