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
