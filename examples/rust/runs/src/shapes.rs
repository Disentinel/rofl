//! What a function is by its shape: a closure whose answer says a type, a trait every function of a shape answers; and a
//! trait of the library asked by its whole name.
use crate::rec::on;
use std::collections::HashMap;
use std::ops::Index;

/// A walk its visitor stops, by `()` or by an answer of its own.
pub trait Going {
    fn on_with() -> Self;
    fn stops(&self) -> bool;
}
pub enum Way {
    Ahead,
    Stop,
}
impl Going for () {
    fn on_with() {
        let _on = on("unit::on_with");
    }
    fn stops(&self) -> bool {
        let _on = on("unit::stops");
        false
    }
}
impl Going for Way {
    fn on_with() -> Self {
        let _on = on("Way::on_with");
        Way::Ahead
    }
    fn stops(&self) -> bool {
        let _on = on("Way::stops");
        matches!(self, Way::Stop)
    }
}
fn walk_far<F: FnMut(i64) -> C, C: Going>(visit: &mut F) -> C {
    let _on = on("walk_far");
    if visit(2).stops() {
        return visit(3);
    }
    C::on_with()
}
fn walk<F: FnMut(i64) -> C, C: Going>(mut visit: F) -> C {
    let _on = on("walk");
    walk_far(&mut visit)
}
pub fn a_visitor_that_says_nothing() -> i64 {
    let _on = on("a_visitor_that_says_nothing");
    let mut n = 0;
    walk(|x| {
        n += x;
    });
    n
}
pub fn a_visitor_that_stops() -> bool {
    let _on = on("a_visitor_that_stops");
    matches!(
        walk(|x| {
            if x == 2 {
                return Way::Stop;
            }
            Way::Ahead
        }),
        Way::Stop
    )
}

/// A filter is any function that takes what can be read and gives what can be written.
pub trait Read<'a>: Sized {
    type Out;
    fn read(from: &'a i64) -> Self::Out;
}
impl<'a> Read<'a> for i64 {
    type Out = i64;
    fn read(from: &'a i64) -> i64 {
        let _on = on("i64::read");
        *from
    }
}
impl<'a> Read<'a> for bool {
    type Out = bool;
    fn read(from: &'a i64) -> bool {
        let _on = on("bool::read");
        *from > 0
    }
}
pub trait Written {
    fn written(self) -> String;
}
impl Written for u8 {
    fn written(self) -> String {
        let _on = on("u8::written");
        self.to_string()
    }
}
impl Written for String {
    fn written(self) -> String {
        let _on = on("String::written");
        self
    }
}
pub trait Filter<A, R: Written> {
    fn run(&self, a: A) -> R;
}
impl<F, A, R> Filter<A, R> for F
where
    F: Fn(A) -> R,
    R: Written,
{
    fn run(&self, a: A) -> R {
        let _on = on("Filter::run");
        self(a)
    }
}
fn stored<F, A, R>(f: F) -> impl Fn(&i64) -> String
where
    F: Filter<A, R> + for<'a> Filter<<A as Read<'a>>::Out, R>,
    A: for<'a> Read<'a>,
    R: Written,
{
    let _on = on("stored");
    move |x: &i64| {
        let _on = on("stored");
        f.run(A::read(x)).written()
    }
}
fn louder(n: i64) -> String {
    let _on = on("louder");
    format!("{n}!")
}
pub fn a_function_for_a_filter() -> String {
    let _on = on("a_function_for_a_filter");
    let f = stored(louder);
    f(&1)
}
pub fn a_closure_for_a_filter() -> String {
    let _on = on("a_closure_for_a_filter");
    let f = stored(|b: bool| b as u8);
    f(&1)
}

/// A map made of pairs.
pub struct Part(&'static str);
impl Part {
    fn name(&self) -> &str {
        let _on = on("Part::name");
        self.0
    }
    fn fits(&self) -> bool {
        let _on = on("Part::fits");
        !self.0.is_empty()
    }
}
pub fn a_map_of_pairs() -> bool {
    let _on = on("a_map_of_pairs");
    let parts = [Part("a"), Part("b")];
    let by_name: HashMap<_, _> = parts.iter().map(|p| (p.name(), p)).collect();
    by_name["a"].fits()
}

/// Two `index`, one asked from the other by the trait's whole name.
pub struct Row(Vec<i64>);
pub struct At(usize);
pub struct Back(usize);
impl Index<At> for Row {
    type Output = i64;
    fn index(&self, i: At) -> &i64 {
        let _on = on("At::index");
        &self.0[i.0]
    }
}
impl Index<Back> for Row {
    type Output = i64;
    fn index(&self, i: Back) -> &i64 {
        let _on = on("Back::index");
        <Self as Index<At>>::index(self, At(self.0.len() - 1 - i.0))
    }
}
pub fn a_trait_by_its_whole_name() -> i64 {
    let _on = on("a_trait_by_its_whole_name");
    Row(vec![1, 2])[Back(0)]
}
