//! What a value is held in: a Box with an answer of its own, a slice, a text or a `&` on the right of `==`, a value hidden
//! behind `impl Trait`; and which name is meant where two things bear it.
use crate::rec::on;
use std::cell::Cell;

/// A trait a Box answers by itself, by asking what it holds.
pub trait Size {
    fn size(&self) -> i64;
    fn twice(&self) -> i64 {
        let _on = on("Size::twice");
        self.size() * 2
    }
}
pub struct Brick(i64);
impl Size for Brick {
    fn size(&self) -> i64 {
        let _on = on("Brick::size");
        self.0
    }
}
impl<T: Size + ?Sized> Size for Box<T> {
    fn size(&self) -> i64 {
        let _on = on("Box::size");
        (**self).size()
    }
    fn twice(&self) -> i64 {
        let _on = on("Box::twice");
        (**self).twice()
    }
}
pub fn a_box_with_its_own() -> i64 {
    let _on = on("a_box_with_its_own");
    let b = Box::new(Brick(2));
    b.size()
}
pub fn a_box_of_any() -> i64 {
    let _on = on("a_box_of_any");
    (Box::new(Brick(3)) as Box<dyn Size>).twice()
}
fn boxed_brick(n: i64) -> impl Size {
    let _on = on("boxed_brick");
    Box::new(Brick(n))
}
pub fn a_box_behind_a_trait() -> i64 {
    let _on = on("a_box_behind_a_trait");
    boxed_brick(4).size()
}
fn plain_brick(n: i64) -> impl Size {
    let _on = on("plain_brick");
    Brick(n)
}
pub fn a_value_behind_a_trait() -> i64 {
    let _on = on("a_value_behind_a_trait");
    let b = plain_brick(5);
    b.size()
}
struct Crate {
    kept: Box<Brick>,
}
fn weighed(x: &(impl Size + ?Sized)) -> i64 {
    let _on = on("weighed");
    x.size() + weighed_on(x)
}
fn weighed_on(x: &(impl Size + ?Sized)) -> i64 {
    let _on = on("weighed_on");
    x.twice()
}
fn weighed_within(x: &(impl Size + ?Sized)) -> i64 {
    let _on = on("weighed_within");
    x.size()
}
pub fn a_box_lent_to_a_bound() -> i64 {
    let _on = on("a_box_lent_to_a_bound");
    let c = Crate { kept: Box::new(Brick(6)) };
    weighed(&c.kept) + weighed(&Brick(7)) + weighed_within(&*c.kept)
}

/// Four `eq`, told apart by what stands on the right.
pub struct Line(Vec<u8>);
impl PartialEq<[u8]> for Line {
    fn eq(&self, o: &[u8]) -> bool {
        let _on = on("Line::eq_slice");
        self.0 == o
    }
}
impl PartialEq<str> for Line {
    fn eq(&self, o: &str) -> bool {
        let _on = on("Line::eq_str");
        self.0 == o.as_bytes()
    }
}
impl<'a, T: ?Sized> PartialEq<&'a T> for Line
where
    Line: PartialEq<T>,
{
    fn eq(&self, o: &&'a T) -> bool {
        let _on = on("Line::eq_lent");
        *self == **o
    }
}
fn line() -> Line {
    let _on = on("line");
    Line(vec![1, 2])
}
pub fn equal_to_a_slice() -> bool {
    let _on = on("equal_to_a_slice");
    let b = vec![0, 1, 2];
    line() == b[1..]
}
pub fn equal_to_a_lent_text() -> bool {
    let _on = on("equal_to_a_lent_text");
    line() == "no"
}

/// A list's `join` and an iterator's.
pub trait Glue: Iterator {
    fn join(&mut self, by: &str) -> String
    where
        Self: Sized,
        Self::Item: ToString,
    {
        let _on = on("Glue::join");
        let v: Vec<String> = self.map(|x| x.to_string()).collect();
        v.join(by)
    }
}
impl<I: Iterator> Glue for I {}
pub fn an_iterator_joined() -> String {
    let _on = on("an_iterator_joined");
    [1, 2].iter().join("-")
}
pub fn a_list_joined() -> String {
    let _on = on("a_list_joined");
    ["a", "b"].join("-")
}

/// The library's traits called by their path.
pub struct Pages(i64);
impl IntoIterator for Pages {
    type Item = i64;
    type IntoIter = Sheets;
    fn into_iter(self) -> Sheets {
        let _on = on("Pages::into_iter");
        Sheets(self.0)
    }
}
pub struct Sheets(i64);
impl Iterator for Sheets {
    type Item = i64;
    fn next(&mut self) -> Option<i64> {
        let _on = on("Sheets::next");
        self.0 -= 1;
        (self.0 >= 0).then_some(self.0)
    }
}
pub fn a_trait_by_its_path() -> Option<i64> {
    let _on = on("a_trait_by_its_path");
    let mut it = IntoIterator::into_iter(Pages(2));
    it.next()
}

/// A bound said of the `&mut` of a parameter.
pub trait Pull {
    fn pull(self) -> i64;
}
pub struct Well(Cell<i64>);
impl Pull for &mut Well {
    fn pull(self) -> i64 {
        let _on = on("lent_mut::pull");
        self.0.get()
    }
}
fn pull_two<T>(t: &mut T) -> i64
where
    for<'a> &'a mut T: Pull,
{
    let _on = on("pull_two");
    t.pull()
}
pub fn a_bound_of_a_reference() -> i64 {
    let _on = on("a_bound_of_a_reference");
    pull_two(&mut Well(Cell::new(7)))
}

/// A clone of a parameter is of the parameter's type.
#[derive(Clone)]
pub struct Coin(i64);
impl Coin {
    fn worth(&self) -> i64 {
        let _on = on("Coin::worth");
        self.0
    }
}
pub trait Worth: Clone {
    fn all(&self) -> i64;
}
impl Worth for Coin {
    fn all(&self) -> i64 {
        let _on = on("Coin::all");
        self.worth()
    }
}
fn cloned_first<W: Worth>(w: &W) -> i64 {
    let _on = on("cloned_first");
    let mine = w.clone();
    mine.all()
}
pub fn a_clone_of_a_parameter() -> i64 {
    let _on = on("a_clone_of_a_parameter");
    cloned_first(&Coin(1))
}

/// A module and a function of one name.
pub mod shelf {
    use crate::rec::on;
    pub mod weigh {
        pub const UNIT: i64 = 1;
    }
    pub fn weigh() -> i64 {
        let _on = on("shelf::weigh");
        weigh::UNIT
    }
}
mod user {
    use super::shelf::*;
    pub fn weighed() -> i64 {
        let _on = crate::rec::on("weighed");
        weigh()
    }
}
pub fn a_name_of_two_things() -> i64 {
    let _on = on("a_name_of_two_things");
    user::weighed()
}

/// An import the build switches off hides nothing a glob brings.
mod by_glob {
    use super::shelf::*;
    #[cfg(feature = "bare")]
    use super::away::weigh;
    pub fn weighed_here() -> i64 {
        let _on = crate::rec::on("weighed_here");
        weigh()
    }
}
#[cfg(feature = "bare")]
mod away {
    pub fn weigh() -> i64 {
        let _on = crate::rec::on("away::weigh");
        0
    }
}
pub fn an_import_switched_off() -> i64 {
    let _on = on("an_import_switched_off");
    by_glob::weighed_here()
}

/// A list made empty takes its type from where it goes.
pub trait Count {
    fn count_up(&self) -> i64;
}
impl Count for &[Brick] {
    fn count_up(&self) -> i64 {
        let _on = on("list::count_up");
        self.len() as i64
    }
}
fn counted<C: Count>(c: C) -> i64 {
    let _on = on("counted");
    c.count_up()
}
pub fn a_list_lent() -> i64 {
    let _on = on("a_list_lent");
    let v = vec![Brick(1)];
    counted(&v[..])
}
