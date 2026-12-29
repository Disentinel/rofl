//! WHAT THE LIBRARY AND A TYPE PARAMETER CARRY TO THE END OF A SCOPE: a value nobody here names by its type any more.
use crate::drops::Guard;
use crate::rec::on;
use std::collections::BTreeMap;

struct Reset;
impl Drop for Reset {
    fn drop(&mut self) {
        let _on = on("Reset::drop");
    }
}
pub fn by_its_name_alone() -> i64 {
    let _on = on("by_its_name_alone");
    let _reset = Reset;
    1
}

trait Sized2 {
    fn size(&self) -> i64;
}
impl Sized2 for Guard {
    fn size(&self) -> i64 {
        let _on = on("Guard::size");
        self.0
    }
}
/// The parameter has what the call gives it.
fn shown(x: impl Sized2) -> i64 {
    let _on = on("shown");
    let x = x;
    let n = x.size();
    n
}
fn lent<T>(_x: &T) -> i64 {
    let _on = on("lent");
    1
}
pub fn given_for_a_parameter() -> i64 {
    let _on = on("given_for_a_parameter");
    shown(Guard(20))
}
pub fn lent_for_a_parameter() -> i64 {
    let _on = on("lent_for_a_parameter");
    let g = std::mem::ManuallyDrop::new(Guard(21));
    lent(&g)
}

pub fn from_a_pointer() -> i64 {
    let _on = on("from_a_pointer");
    let p = Box::into_raw(Box::new(Guard(22)));
    unsafe { drop(Box::from_raw(p)) };
    0
}
fn out_of_a_box(p: *mut Guard) -> Guard {
    let _on = on("out_of_a_box");
    let g = *unsafe { Box::from_raw(p) };
    g
}
pub fn moved_out_of_a_box() -> i64 {
    let _on = on("moved_out_of_a_box");
    let g = out_of_a_box(Box::into_raw(Box::new(Guard(23))));
    g.0
}

/// What stood under the key comes back, and nobody keeps it.
pub fn put_over_the_old() -> i64 {
    let _on = on("put_over_the_old");
    let mut all = BTreeMap::new();
    all.insert(1, Guard(24));
    all.insert(1, Guard(25));
    let n = all.len() as i64;
    std::mem::forget(all);
    n
}

/// An adapter has the walk it goes over, and the walk what it has not given yet.
pub fn part_of_a_walk() -> i64 {
    let _on = on("part_of_a_walk");
    let mut it = vec![Guard(26), Guard(27)].into_iter().skip(1);
    std::mem::forget(it.next());
    0
}

struct Made(i64);
impl Iterator for Made {
    type Item = Guard;
    fn next(&mut self) -> Option<Guard> {
        let _on = on("Made::next");
        self.0 -= 1;
        (self.0 > 0).then(|| Guard(self.0))
    }
}
pub fn beside_another() -> i64 {
    let _on = on("beside_another");
    let mut n = 0;
    for (k, g) in [1, 2, 3].iter().zip(Made(3)) {
        n += k * g.0;
    }
    n
}
fn each<T: IntoIterator<Item = Guard>>(all: T) -> i64 {
    let _on = on("each");
    let mut n = 0;
    for g in all {
        n += g.0;
    }
    n
}
pub fn said_by_the_bound() -> i64 {
    let _on = on("said_by_the_bound");
    each(vec![Guard(28), Guard(29)])
}

trait Makes {
    fn make(&self) -> Guard;
}
struct Press;
impl Makes for Press {
    fn make(&self) -> Guard {
        let _on = on("Press::make");
        Guard(30)
    }
}
pub fn made_behind_a_trait() -> i64 {
    let _on = on("made_behind_a_trait");
    let p: &dyn Makes = &Press;
    let n = p.make().size();
    n
}

/// What a list of the crate holds is said by who calls it.
struct Pile<V> {
    all: Vec<(i64, V)>,
}
impl<V> Pile<V> {
    fn pop(&mut self) -> Option<(i64, V)> {
        let _on = on("Pile::pop");
        self.all.pop()
    }
    fn clear(&mut self) {
        let _on = on("Pile::clear");
        while self.pop().is_some() {}
    }
    fn key(&mut self) -> i64 {
        let _on = on("Pile::key");
        let k = match self.pop() {
            Some((k, _)) => k,
            None => 0,
        };
        k
    }
}
pub fn emptied() -> i64 {
    let _on = on("emptied");
    let mut p = Pile { all: vec![(1, Guard(31)), (2, Guard(32))] };
    let k = p.key();
    p.clear();
    std::mem::forget(p);
    k
}
pub fn emptied_of_numbers() -> i64 {
    let _on = on("emptied_of_numbers");
    let mut p = Pile { all: vec![(1, 5)] };
    p.clear();
    0
}

/// A pair goes on whole.
fn paired(g: Guard) -> Option<(i64, Guard)> {
    let _on = on("paired");
    let k = g.0;
    Some((k, g))
}
pub fn one_of_a_pair() -> i64 {
    let _on = on("one_of_a_pair");
    let g = paired(Guard(33)).unwrap().1;
    g.0
}
