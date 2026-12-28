//! WHAT THE END OF A SCOPE RUNS: `drop` of a value, by the function that owned it when it went.
use crate::rec::on;

pub struct Guard(pub i64);
impl Drop for Guard {
    fn drop(&mut self) {
        let _on = on("Guard::drop");
    }
}
pub struct Room {
    pub guard: Option<Box<Guard>>,
}

fn made() -> Guard {
    let _on = on("made");
    Guard(1)
}
pub fn a_local() -> i64 {
    let _on = on("a_local");
    let g = made();
    g.0
}
/// It is given back, so the caller's.
pub fn given_back() -> i64 {
    let _on = on("given_back");
    let n = moved().guard.is_some();
    n as i64
}
fn moved() -> Room {
    let _on = on("moved");
    let g = Guard(2);
    Room { guard: Some(Box::new(g)) }
}
fn takes(g: Guard) {
    let _on = on("takes");
    let _mine = g;
}
/// Handed on by value: the one that takes it drops it.
pub fn handed_over() -> i64 {
    let _on = on("handed_over");
    let g = Guard(3);
    takes(g);
    0
}
fn looks(g: &Guard) -> i64 {
    let _on = on("looks");
    g.0
}
pub fn lent() -> i64 {
    let _on = on("lent");
    let g = Guard(4);
    looks(&g)
}
/// Inside what goes.
pub fn a_part_of_it() -> i64 {
    let _on = on("a_part_of_it");
    let r = Room { guard: Some(Box::new(Guard(5))) };
    r.guard.as_ref().map_or(0, |g| g.0)
}
pub fn said_out_loud() -> i64 {
    let _on = on("said_out_loud");
    let g = Guard(6);
    drop(g);
    0
}
pub fn written_over(r: &mut Room) {
    let _on = on("written_over");
    r.guard = Some(Box::new(Guard(7)));
}
pub fn overwrites() -> i64 {
    let _on = on("overwrites");
    let mut r = Room { guard: Some(Box::new(Guard(8))) };
    written_over(&mut r);
    0
}
/// The type of what is made says who goes with it: behind `impl Trait`, in a collection, in a type of the crate's own.
pub trait Heavy {
    fn weight(&self) -> i64;
}
impl Heavy for Guard {
    fn weight(&self) -> i64 {
        let _on = on("Guard::weight");
        self.0
    }
}
fn hidden() -> impl Heavy {
    let _on = on("hidden");
    Guard(9)
}
pub fn behind_a_trait() -> i64 {
    let _on = on("behind_a_trait");
    let h = hidden();
    h.weight()
}
pub fn collected() -> i64 {
    let _on = on("collected");
    let all: Vec<Guard> = (0..2).map(Guard).collect();
    all.len() as i64
}
struct Own<T> {
    it: T,
}
pub fn in_a_holder() -> i64 {
    let _on = on("in_a_holder");
    let o = Own { it: Guard(10) };
    let lent = &o;
    lent.it.0
}
/// Made for one look.
pub fn for_a_moment() -> i64 {
    let _on = on("for_a_moment");
    let n = looks(&made());
    n
}
pub fn thrown_away() -> i64 {
    let _on = on("thrown_away");
    let _ = made();
    0
}
/// The walk goes when the loop is over, and it is not what the loop was given.
pub struct Walk(i64);
impl Iterator for Walk {
    type Item = i64;
    fn next(&mut self) -> Option<i64> {
        let _on = on("Walk::next");
        self.0 -= 1;
        (self.0 > 0).then_some(self.0)
    }
}
impl Drop for Walk {
    fn drop(&mut self) {
        let _on = on("Walk::drop");
    }
}
struct Path(i64);
impl IntoIterator for &Path {
    type Item = i64;
    type IntoIter = Walk;
    fn into_iter(self) -> Walk {
        let _on = on("Path::into_iter");
        Walk(self.0)
    }
}
pub fn walked() -> i64 {
    let _on = on("walked");
    let p = Path(3);
    let mut n = 0;
    for x in &p {
        n += x;
    }
    n
}
/// Held and never dropped.
pub fn held_back() -> i64 {
    let _on = on("held_back");
    let g = std::mem::ManuallyDrop::new(Guard(11));
    g.0
}
/// A holder of a pointer to it does not own it.
struct Points<T> {
    at: *const T,
}
pub fn pointed_at() -> i64 {
    let _on = on("pointed_at");
    let p: Points<Guard> = Points { at: std::ptr::null() };
    p.at.is_null() as i64
}
/// Out of a macro of the crate, and out of the function's own way back.
macro_rules! ok {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => return Err(e),
        }
    };
}
fn tried(n: i64) -> Result<Guard, i64> {
    let _on = on("tried");
    if n > 0 { Ok(Guard(n)) } else { Err(n) }
}
fn through_a_macro() -> Result<Guard, i64> {
    let _on = on("through_a_macro");
    let g = ok!(tried(12));
    Ok(g)
}
pub fn from_a_macro() -> i64 {
    let _on = on("from_a_macro");
    let g = through_a_macro();
    g.is_ok() as i64
}
impl Room {
    fn into_guard(self) -> Option<Box<Guard>> {
        let _on = on("Room::into_guard");
        self.guard
    }
    /// It goes with the one that takes `self`.
    fn turned(self) -> Option<Box<Guard>> {
        let _on = on("Room::turned");
        self.into_guard()
    }
}
pub fn turned_into() -> i64 {
    let _on = on("turned_into");
    let r = Room { guard: Some(Box::new(Guard(13))) };
    let g = r.turned();
    g.map_or(0, |g| g.0)
}
struct Two {
    left: Guard,
    right: Walk,
}
/// One part goes on, the other stays.
fn half(t: Two) -> Guard {
    let _on = on("half");
    let t = t;
    t.left
}
pub fn a_half() -> i64 {
    let _on = on("a_half");
    let g = half(Two { left: Guard(14), right: Walk(1) });
    g.0
}
/// Given on at the end, and dropped where it leaves before that.
fn unless(g: Guard, leave: bool) -> Option<Guard> {
    let _on = on("unless");
    let g = g;
    if leave {
        return None;
    }
    Some(g)
}
pub fn left_early() -> i64 {
    let _on = on("left_early");
    let g = unless(Guard(15), true);
    g.is_none() as i64
}
fn one_way(g: Guard, c: bool) -> i64 {
    let _on = on("one_way");
    let g = g;
    if c {
        takes(g);
    }
    0
}
pub fn in_one_arm() -> i64 {
    let _on = on("in_one_arm");
    one_way(Guard(16), false) + one_way(Guard(17), true)
}
pub fn put_in() -> i64 {
    let _on = on("put_in");
    let mut all = Vec::new();
    all.push(Guard(18));
    all.len() as i64
}
