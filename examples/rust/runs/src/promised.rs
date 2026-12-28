//! What stands behind a promise: `impl Step<I>` of a function with types of its own, a function named with its type and called
//! by another, a walk known by the name of its type, a method of `str` asked of a String.
use crate::rec::on;
use std::str::Chars;

pub trait Step<I> {
    fn step(&mut self, i: I) -> i64;
    fn doubled(self) -> Doubled<Self>
    where
        Self: Sized,
    {
        Doubled(self)
    }
}
pub struct Doubled<S>(S);
impl<I, S: Step<I>> Step<I> for Doubled<S> {
    fn step(&mut self, i: I) -> i64 {
        let _on = on("Doubled::step");
        self.0.step(i) * 2
    }
}
pub struct Fixed(i64);
impl<I> Step<I> for Fixed {
    fn step(&mut self, _: I) -> i64 {
        let _on = on("Fixed::step");
        self.0
    }
}
fn named<I>(_: &str, step: impl Step<I>) -> impl Step<I> {
    let _on = on("named");
    step
}
fn twice<I>(n: i64) -> impl Step<I> {
    let _on = on("twice");
    named("twice", Step::<I>::doubled(Fixed(n)))
}
pub fn behind_a_promise() -> i64 {
    let _on = on("behind_a_promise");
    twice(4).step('x')
}
pub fn handed_and_promised() -> i64 {
    let _on = on("handed_and_promised");
    named("one", Fixed(1)).step(0u8)
}

pub trait Digits: Sized {
    fn digits(text: &str) -> Self;
}
impl Digits for i16 {
    fn digits(text: &str) -> Self {
        let _on = on("i16::digits");
        text.len() as i16
    }
}
impl Digits for i32 {
    fn digits(text: &str) -> Self {
        let _on = on("i32::digits");
        text.len() as i32
    }
}
fn read<D: Digits>(text: &str) -> D {
    let _on = on("read");
    D::digits(text)
}
pub fn a_function_named_with_its_type() -> i64 {
    let _on = on("a_function_named_with_its_type");
    ["12", "3"].into_iter().map(read::<i16>).map(i64::from).sum()
}

pub trait Letter {
    fn is_vowel(&self) -> bool;
}
impl Letter for char {
    fn is_vowel(&self) -> bool {
        let _on = on("char::is_vowel");
        "aeiou".contains(*self)
    }
}
struct Line<'a>(&'a str);
impl<'a> Line<'a> {
    fn letters(&self) -> Chars<'a> {
        let _on = on("Line::letters");
        self.0.chars()
    }
}
pub fn a_walk_by_its_name() -> i64 {
    let _on = on("a_walk_by_its_name");
    let mut n = 0;
    for c in Line("tree").letters() {
        n += c.is_vowel() as i64;
    }
    n
}

pub trait Wordy {
    fn words_in(&self) -> i64;
}
impl Wordy for str {
    fn words_in(&self) -> i64 {
        let _on = on("str::words_in");
        self.split(' ').count() as i64
    }
}
pub fn asked_of_a_string() -> i64 {
    let _on = on("asked_of_a_string");
    let text: String = "a b ".repeat(2);
    text.words_in()
}
