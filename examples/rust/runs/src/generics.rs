//! WHICH FUNCTION A GENERIC CALLS: two types answer each trait here, and only the one a call brings runs. The type comes from
//! the call: by an argument, through a second generic, in a field of a struct, in a `dyn`, by an associated type.
use crate::rec::on;

pub trait Shape {
    fn area(&self) -> i64;
    fn again(&self) -> i64 {
        let _on = on("again");
        self.area() * 2
    }
}
pub struct Square(pub i64);
impl Shape for Square {
    fn area(&self) -> i64 {
        let _on = on("Square::area");
        self.0 * self.0
    }
}
pub struct Circle(pub i64);
impl Shape for Circle {
    fn area(&self) -> i64 {
        let _on = on("Circle::area");
        self.0 * 3
    }
}
/// A function of its own beside the trait's: a generic calls the trait's.
impl Circle {
    pub fn again(&self) -> i64 {
        let _on = on("Circle::again");
        0
    }
}

fn measure<S: Shape>(s: &S) -> i64 {
    let _on = on("measure");
    s.area()
}
pub fn by_an_argument() -> i64 {
    let _on = on("by_an_argument");
    measure(&Square(2))
}
fn hand_on<S: Shape>(s: S) -> i64 {
    let _on = on("hand_on");
    weigh(&s)
}
fn weigh<T: Shape>(t: &T) -> i64 {
    let _on = on("weigh");
    t.area()
}
pub fn through_a_second_generic() -> i64 {
    let _on = on("through_a_second_generic");
    hand_on(Circle(1))
}
fn doubled<S: Shape>(s: &S) -> i64 {
    let _on = on("doubled");
    s.again()
}
pub fn the_traits_and_not_its_own() -> i64 {
    let _on = on("the_traits_and_not_its_own");
    doubled(&Circle(1))
}

/// The parameter is the struct's: what was put in the field is what its method calls.
pub struct Frame<S> {
    inner: S,
}
impl<S: Shape> Frame<S> {
    fn size(&self) -> i64 {
        let _on = on("Frame::size");
        self.inner.area()
    }
}
pub fn in_a_field() -> i64 {
    let _on = on("in_a_field");
    let f = Frame { inner: Square(1) };
    f.size()
}
/// A struct with a parameter made into a `dyn`: the `dyn` hides the parameter, the place where it was made does not.
pub trait Drawn {
    fn draw(&self) -> i64;
}
pub struct Border<S>(S);
impl<S: Shape> Drawn for Border<S> {
    fn draw(&self) -> i64 {
        let _on = on("Border::draw");
        self.0.area()
    }
}
pub fn in_a_dyn() -> i64 {
    let _on = on("in_a_dyn");
    let d: Box<dyn Drawn> = Box::new(Border(Circle(2)));
    d.draw()
}

/// `type Item: Shape`: what the type that came calls Item.
pub trait Bag {
    type Item: Shape;
    fn first(&self) -> Self::Item;
}
pub struct Squares;
impl Bag for Squares {
    type Item = Square;
    fn first(&self) -> Square {
        let _on = on("Squares::first");
        Square(3)
    }
}
pub struct Circles;
impl Bag for Circles {
    type Item = Circle;
    fn first(&self) -> Circle {
        let _on = on("Circles::first");
        Circle(3)
    }
}
fn first_area<B: Bag>(b: &B) -> i64 {
    let _on = on("first_area");
    b.first().area()
}
pub fn by_an_associated_type() -> i64 {
    let _on = on("by_an_associated_type");
    first_area(&Squares)
}
fn last_area<B: Bag>(b: &B) -> i64 {
    let _on = on("last_area");
    b.first().area()
}
pub fn by_the_other_associated_type() -> i64 {
    let _on = on("by_the_other_associated_type");
    last_area(&Circles)
}

/// One type answers the trait again: the argument says which.
pub trait Put<T> {
    fn put(&self, t: T) -> i64;
}
pub struct Shelf;
impl Put<Square> for Shelf {
    fn put(&self, t: Square) -> i64 {
        let _on = on("Shelf::put");
        t.area()
    }
}
impl Put<Circle> for Shelf {
    fn put(&self, t: Circle) -> i64 {
        let _on = on("Shelf::put");
        t.0
    }
}
pub fn by_what_is_put() -> i64 {
    let _on = on("by_what_is_put");
    Shelf.put(Square(1))
}

/// `&A` answers what A answers: a call on the reference goes through it to A's own.
impl<S: Shape> Shape for &S {
    fn area(&self) -> i64 {
        let _on = on("lent::area");
        (**self).area()
    }
}

/// Nobody calls it: which `area` it runs is not known, and the model says so.
pub fn nobody_calls<S: Shape>(s: S) -> i64 {
    s.area()
}

/// `Weigh<T>` beside `Weigh<Held<T>>`: a Held goes to the impl for a Held, and no T is one.
pub trait Weigh<T> {
    fn weigh(&self, t: T) -> i64;
}
pub struct Held<T>(T);
impl<T: Shape> Shape for Held<T> {
    fn area(&self) -> i64 {
        let _on = on("Held::area");
        7
    }
}
impl<T: Shape> Weigh<T> for Held<T> {
    fn weigh(&self, t: T) -> i64 {
        let _on = on("Held::weigh");
        t.area()
    }
}
impl<T: Shape> Weigh<Held<T>> for Held<T> {
    fn weigh(&self, t: Held<T>) -> i64 {
        let _on = on("Held::weigh");
        self.0.area() + t.0.area()
    }
}
pub fn by_an_impl_for_any() -> i64 {
    let _on = on("by_an_impl_for_any");
    Held(Square(2)).weigh(Held(Square(3)))
}
