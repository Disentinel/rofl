//! WHAT A TRAIT AND A GENERIC SAY OF A TYPE: an associated type and what is asked of it, an impl for every type, an alias, an
//! operator chosen by the right side, a value made where its type is written.
use crate::rec::on;
use std::ops::AddAssign;

/// `type Place: Named`: a value of `W::Place` answers Named.
pub trait Named {
    fn name(&self) -> i64;
}
pub trait World {
    type Place: Named;
    fn place(&self) -> Self::Place;
    fn start() -> Self
    where
        Self: Sized;
}
pub struct City(i64);
impl Named for City {
    fn name(&self) -> i64 {
        let _on = on("City::name");
        self.0
    }
}
pub struct Earth;
impl World for Earth {
    type Place = City;
    fn place(&self) -> City {
        let _on = on("Earth::place");
        City(1)
    }
    fn start() -> Earth {
        let _on = on("Earth::start");
        Earth
    }
}
fn first_place<W: World>(w: &W) -> i64 {
    let _on = on("first_place");
    w.place().name()
}
pub fn an_associated_type() -> i64 {
    let _on = on("an_associated_type");
    first_place(&Earth)
}
/// `W::start()`: a function of the type a parameter stands for.
fn begin<W: World>() -> W {
    let _on = on("begin");
    W::start()
}
pub fn a_function_of_a_parameter() -> i64 {
    let _on = on("a_function_of_a_parameter");
    let e: Earth = begin();
    e.place().0
}
/// `where` in place of a bound.
fn told<N>(n: N) -> i64
where
    N: Named,
{
    let _on = on("told");
    n.name()
}
pub fn a_where_bound() -> i64 {
    let _on = on("a_where_bound");
    told(City(3))
}

/// An impl for every type that answers a trait.
pub trait Twice {
    fn twice_name(&self) -> i64;
}
impl<T: Named> Twice for T {
    fn twice_name(&self) -> i64 {
        let _on = on("T::twice_name");
        self.name() * 2
    }
}
pub fn an_impl_for_every_type() -> i64 {
    let _on = on("an_impl_for_every_type");
    City(4).twice_name()
}

/// An alias, with its arguments and a reference in it.
pub struct Pair<A, B>(A, B);
impl<A, B> Pair<A, B> {
    pub fn left(&self) -> &A {
        let _on = on("Pair::left");
        &self.0
    }
}
type Cities<B> = Pair<City, B>;
type Lent<'a> = &'a Cities<i64>;
fn of_an_alias(p: Lent<'_>) -> i64 {
    let _on = on("of_an_alias");
    p.left().name()
}
pub fn through_an_alias() -> i64 {
    let _on = on("through_an_alias");
    of_an_alias(&Pair(City(5), 6))
}

/// The operator of the type on the right, and of several the one for it.
pub struct Word(&'static str);
impl PartialEq<Word> for str {
    fn eq(&self, o: &Word) -> bool {
        let _on = on("eq");
        self == o.0
    }
}
impl PartialEq<City> for Word {
    fn eq(&self, o: &City) -> bool {
        let _on = on("Word::eq");
        as_long(self.0, o.0)
    }
}
impl PartialEq<str> for Word {
    fn eq(&self, o: &str) -> bool {
        let _on = on("Word::eq");
        as_said(self.0, o)
    }
}
fn as_long(w: &str, n: i64) -> bool {
    let _on = on("as_long");
    w.len() as i64 == n
}
fn as_said(w: &str, o: &str) -> bool {
    let _on = on("as_said");
    w == o
}
pub fn from_the_left() -> bool {
    let _on = on("from_the_left");
    *"a" == Word("a")
}
pub fn by_the_right_side() -> bool {
    let _on = on("by_the_right_side");
    Word("ab") == City(2)
}
pub fn by_the_right_side_again() -> bool {
    let _on = on("by_the_right_side_again");
    Word("ab") == *"ab"
}
impl AddAssign<i64> for City {
    fn add_assign(&mut self, o: i64) {
        let _on = on("City::add_assign");
        self.0 += o;
    }
}
pub fn added_in_place() -> i64 {
    let _on = on("added_in_place");
    let mut c = City(1);
    c += 2;
    c.0
}

/// `Default::default()` where the type is written.
pub struct Options {
    size: i64,
    deep: i64,
}
impl Default for Options {
    fn default() -> Self {
        let _on = on("Options::default");
        Options { size: 1, deep: 2 }
    }
}
pub fn the_rest_by_default() -> i64 {
    let _on = on("the_rest_by_default");
    let o = Options { size: 3, ..Default::default() };
    o.size + o.deep
}
