//! WHAT THE CODE OF THE ENGINE ITSELF WAS THE FIRST TO ASK: a value taken back from those who share it, what goes when it
//! is written over, and an error made by a function handed by its name.
use crate::rec::on;
use std::sync::{Arc, Weak};

#[derive(Default)]
pub struct Bolt(i64);
impl Drop for Bolt {
    fn drop(&mut self) {
        let _on = on("Bolt::drop");
    }
}
#[derive(Default)]
pub struct Door {
    bolt: Bolt,
    wide: i64,
}
impl Door {
    fn open(&self) -> bool {
        let _on = on("Door::open");
        self.wide > 0
    }
    fn widen(&mut self) -> i64 {
        let _on = on("Door::widen");
        self.wide += 1;
        self.wide
    }
    fn width(&self) -> i64 {
        let _on = on("Door::width");
        self.wide
    }
}
fn door(wide: i64) -> Door {
    let _on = on("door");
    Door { bolt: Bolt(1), wide }
}
#[derive(Default)]
struct House {
    door: Option<Arc<Door>>,
    lent: Weak<Door>,
    spare: Option<Door>,
}

/// Taken back whole, where nobody else holds it.
pub fn by_the_last_holder() -> i64 {
    let _on = on("by_the_last_holder");
    let mut h = House { door: Some(Arc::new(door(1))), ..House::default() };
    let Some(mut d) = h.door.take_if(|d| d.open()).and_then(Arc::into_inner) else { return 0 };
    d.widen()
}
pub fn by_one_who_only_looks() -> i64 {
    let _on = on("by_one_who_only_looks");
    let d = Arc::new(door(2));
    let h = House { lent: Arc::downgrade(&d), ..House::default() };
    h.lent.upgrade().map_or(0, |d| d.width())
}
/// `Door::default()` is written by the derive, and what it makes goes here.
pub fn a_default_let_go() -> i64 {
    let _on = on("a_default_let_go");
    let d = Door::default();
    d.wide + d.bolt.0
}
fn the_last_of_two(d: &mut Option<Arc<Door>>) -> i64 {
    let _on = on("the_last_of_two");
    let mine = Arc::clone(d.as_ref().unwrap());
    d.take();
    mine.wide
}
pub fn shared_and_let_go() -> i64 {
    let _on = on("shared_and_let_go");
    let mut d = Some(Arc::new(door(3)));
    the_last_of_two(&mut d)
}
fn emptied(h: &mut House) {
    let _on = on("emptied");
    h.spare = None;
}
fn emptied_beside_another(h: &mut House, n: &mut i64) {
    let _on = on("emptied_beside_another");
    (h.spare, *n) = (None, 1);
}
pub fn written_over() -> i64 {
    let _on = on("written_over");
    let (mut a, mut b, mut n) = (House::default(), House::default(), 0);
    a.spare = Some(door(4));
    b.spare = Some(door(5));
    emptied(&mut a);
    emptied_beside_another(&mut b, &mut n);
    n
}
struct Pair {
    one: Door,
    other: Door,
}
fn refused() -> Result<Door, String> {
    let _on = on("refused");
    Err("no door".into())
}
fn found() -> Result<Door, String> {
    let _on = on("found");
    Ok(door(6))
}
/// The first is made, the second is not: the first goes.
fn half_made() -> Result<Pair, String> {
    let _on = on("half_made");
    Ok(Pair { one: found()?, other: refused()? })
}
pub fn a_part_made_in_vain() -> i64 {
    let _on = on("a_part_made_in_vain");
    half_made().map_or(0, |p| p.one.wide + p.other.wide)
}

fn no_number() -> String {
    let _on = on("no_number");
    "no number".into()
}
pub fn an_error_by_its_name() -> Result<i64, String> {
    let _on = on("an_error_by_its_name");
    let n: Option<i64> = "x".parse().ok();
    let n = n.ok_or_else(no_number)?;
    Ok(n)
}
struct Rows {
    of: Vec<i64>,
    wide: usize,
}
pub fn rows_of_no_width() -> usize {
    let _on = on("rows_of_no_width");
    let r = Rows { of: vec![1, 2], wide: 0 };
    r.of.chunks(r.wide).count()
}

impl Door {
    fn spread(&mut self, by: i64) -> bool {
        let _on = on("Door::spread");
        self.wide += by;
        self.wide > 3
    }
}
/// The assignment is what the closure does.
pub fn each_widened() -> i64 {
    let _on = on("each_widened");
    let mut all = vec![door(1), door(2)];
    all.iter_mut().for_each(|d| _ = d.spread(1));
    let mut last = false;
    all.iter_mut().for_each(|d| last = d.spread(1));
    all.iter().map(|d| d.wide).sum::<i64>() + last as i64
}
/// Each door in a `Some`, by the name of `Some` alone.
pub fn taken_one_by_one() -> bool {
    let _on = on("taken_one_by_one");
    let mut all: Vec<_> = vec![door(1), door(2)].into_iter().map(Some).collect();
    all[0].take().is_some_and(|mut d| d.spread(5))
}
pub fn what_went_well() -> i64 {
    let _on = on("what_went_well");
    let one: Option<Result<Door, String>> = Some(found());
    let n = one.and_then(Result::ok).map(|mut d| d.spread(1) as i64).unwrap_or(0);
    n + vec![Some(door(4))].into_iter().map(Option::unwrap).map(|mut d| d.spread(1) as i64).sum::<i64>()
}
struct Panes(Vec<i64>);
impl std::ops::Deref for Panes {
    type Target = [i64];
    fn deref(&self) -> &[i64] {
        let _on = on("Panes::deref");
        &self.0
    }
}
struct Wall {
    lent: Panes,
    own: Vec<i64>,
}
impl Wall {
    fn parts(&self) -> [&[i64]; 2] {
        let _on = on("Wall::parts");
        [&self.lent, &self.own]
    }
}
pub fn both_parts() -> usize {
    let _on = on("both_parts");
    let w = Wall { lent: Panes(vec![1, 2]), own: vec![3] };
    w.parts().iter().map(|p| p.len()).sum()
}
pub fn never_by_nought() -> usize {
    let _on = on("never_by_nought");
    let r = Rows { of: vec![1, 2], wide: 0 };
    r.of.len() / r.wide.max(1)
}
/// The error is lost, and the panic says so.
pub fn told_aloud() -> i64 {
    let _on = on("told_aloud");
    refused().unwrap_or_else(|_| panic!("no door")).wide
}
