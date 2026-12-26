//! A value reached through the guard that holds it: a cell's borrow, a lock a macro opened, one bound in a `let .. else`.
use crate::rec::on;
use std::cell::RefCell;
use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

#[derive(Default)]
pub struct Notes {
    n: i64,
}
impl Notes {
    fn labelled(&mut self, by: &mut i64, s: &str) -> String {
        let _on = on("Notes::labelled");
        self.n += *by;
        format!("{s}{}", self.n)
    }
}
struct Desk<'a> {
    notes: &'a RefCell<Notes>,
}

pub fn borrowed_in_a_closure() -> i64 {
    let _on = on("borrowed_in_a_closure");
    let mut by = 2;
    let notes = std::cell::RefCell::new(Notes::default());
    let mut lab = |s: &str| if by > 0 { notes.borrow_mut().labelled(&mut by, s) } else { s.to_string() };
    lab("a").len() as i64
}

pub fn borrowed_of_a_field() -> i64 {
    let _on = on("borrowed_of_a_field");
    let notes = RefCell::new(Notes::default());
    let desk = Desk { notes: &notes };
    let mut by = 1;
    let mut lab = |s: &str| desk.notes.borrow_mut().labelled(&mut by, s);
    lab("b").len() as i64
}

pub struct Row(Vec<i64>);
impl Row {
    fn changed(&self, e: i64) -> (Vec<i64>, Vec<i64>) {
        let _on = on("Row::changed");
        self.0.iter().copied().partition(|x| *x < e)
    }
    fn read_kept(&mut self, ws: &'static [i64]) -> Option<usize> {
        let _on = on("Row::read_kept");
        self.0.extend(ws);
        (!ws.is_empty()).then_some(self.0.len())
    }
}

macro_rules! read_all {
    ($shards:expr, $g:ident, $sh:ident) => {
        let $g: Vec<_> = $shards.iter().map(|s| s.read().unwrap()).collect();
        let $sh: Vec<&Vec<Row>> = $g.iter().map(|x| &**x).collect();
    };
}

type Shards = Arc<Vec<RwLock<Vec<Row>>>>;
struct Pool {
    shards: Shards,
}
impl Pool {
    fn moved(&self, st: usize) -> i64 {
        let _on = on("Pool::moved");
        read_all!(self.shards, g, sh);
        let mut all = 0;
        for a in &sh {
            let (out, add) = a[st].changed(3);
            all += out.len() as i64 * 10 + add.len() as i64;
        }
        all
    }
}

pub fn locks_a_macro_opened() -> i64 {
    let _on = on("locks_a_macro_opened");
    let one = || RwLock::new(vec![Row(vec![1, 5])]);
    Pool { shards: Arc::new(vec![one(), one()]) }.moved(0)
}

struct Kept {
    fresh: Mutex<Vec<Vec<Option<Row>>>>,
    made: Vec<Vec<OnceLock<Row>>>,
    ws: &'static [i64],
    blocks: Vec<Vec<Range<usize>>>,
}
struct Worker<'a>(&'a Kept, usize);
trait Rows {
    fn row(&self, rel: usize) -> &Row;
}
impl Rows for Worker<'_> {
    fn row(&self, rel: usize) -> &Row {
        let _on = on("Worker::row");
        let (v, w) = (self.0, self.1);
        v.made[w][rel].get_or_init(|| {
            let mut s = v.fresh.lock().unwrap()[w][rel].take().expect("made once");
            let at: &'static [i64] = &v.ws[v.blocks[w][rel].clone()];
            if s.read_kept(at).is_none() {
                return Row(Vec::new());
            }
            s
        })
    }
}

pub fn taken_out_of_a_lock() -> i64 {
    let _on = on("taken_out_of_a_lock");
    let k = Kept {
        fresh: Mutex::new(vec![vec![Some(Row(Vec::new()))]]),
        made: vec![vec![OnceLock::new()]],
        ws: &[4, 5, 6],
        blocks: vec![vec![0..2]],
    };
    Worker(&k, 0).row(0).0.len() as i64
}

pub struct Shown {
    rels: Vec<(String, usize)>,
}
impl Shown {
    fn names(&self) -> impl Iterator<Item = (&str, usize)> {
        let _on = on("Shown::names");
        self.rels.iter().map(|(n, a)| (n.as_str(), *a))
    }
}
fn shown(n: usize) -> Result<Shown, String> {
    let _on = on("shown");
    if n > 9 { Err("too many".to_string()) } else { Ok(Shown { rels: vec![("a".to_string(), n)] }) }
}

pub fn bound_in_a_let_else() -> i64 {
    let _on = on("bound_in_a_let_else");
    let (first, second): (Option<&str>, Option<&str>) = (None, Some("x"));
    let kept = first.or(second).and_then(|_| shown(3).ok()).map(Arc::new);
    let built = Ok::<i64, String>(1).and_then(|p| {
        let Some(img) = &kept else { return Ok(p) };
        Ok(img.names().zip(&[1, 2]).count() as i64)
    });
    built.unwrap_or(0)
}

impl Shown {
    fn owned(self) -> i64 {
        let _on = on("Shown::owned");
        self.rels.len() as i64
    }
}

pub fn let_go_by_its_holder() -> i64 {
    let _on = on("let_go_by_its_holder");
    Arc::into_inner(Arc::new(shown(2).unwrap())).expect("held here alone").owned()
}

pub fn wrapped_by_a_path() -> i64 {
    let _on = on("wrapped_by_a_path");
    let locks: Vec<_> = vec![Notes::default(), Notes::default()].into_iter().map(Mutex::new).collect();
    let mut by = 1;
    locks.iter().map(|l| l.lock().unwrap().labelled(&mut by, "c").len() as i64).sum()
}

/// Where two nodes meet, held by nobody but through `dyn`.
pub trait Meets: Send + Sync {
    fn put(&self, key: &str) -> Result<i64, String>;
    fn close(&self) {
        let _on = on("Meets::close");
    }
}
pub trait Store: Send + Sync {
    fn put_at(&self, key: &str) -> Result<i64, String>;
}
struct Swap(Box<dyn Store>);
impl Meets for Swap {
    fn put(&self, key: &str) -> Result<i64, String> {
        let _on = on("Swap::put");
        self.0.put_at(key).map(|n| n + 1)
    }
}
struct Dir(i64);
impl Store for Dir {
    fn put_at(&self, key: &str) -> Result<i64, String> {
        let _on = on("Dir::put_at");
        Ok(self.0 + key.len() as i64)
    }
}
struct Dist {
    ex: Arc<dyn Meets>,
}
impl Dist {
    fn new(ex: Arc<dyn Meets>) -> Dist {
        let _on = on("Dist::new");
        Dist { ex }
    }
    fn send(&self) -> Result<i64, String> {
        let _on = on("Dist::send");
        self.ex.put("k")
    }
}
fn store() -> Option<Result<Box<dyn Store>, String>> {
    let _on = on("store");
    Some(Ok(Box::new(Dir(4))))
}
fn meet() -> Result<Dist, String> {
    let _on = on("meet");
    let st = store().ok_or("no store")??;
    Ok(Dist::new(Arc::new(Swap(st))))
}

pub fn met_through_dyn() -> Result<i64, String> {
    let _on = on("met_through_dyn");
    let d = meet()?;
    let n = d.send()?;
    d.ex.close();
    Ok(n)
}

pub mod planted {
    pub fn active() -> Option<&'static str> {
        let _on = crate::rec::on("active");
        None
    }
}
macro_rules! brk {
    ($($id:literal => $broken:expr),+ ; $orig:expr) => {
        match $crate::guarded::planted::active() {
            $(Some($id) => $broken,)+
            _ => $orig,
        }
    };
}

pub fn named_inside_a_macro() -> i64 {
    let _on = on("named_inside_a_macro");
    1 + brk!("off_by_one" => 3; 2)
}
