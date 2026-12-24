//! WHICH FUNCTION A CALL RUNS, one way of Rust a function: the type of the receiver through a generic, a trait, a deref, an
//! index, a closure's parameter; a function handed on by its name; a macro's body; two types with a method of one name.
use crate::rec::on;
use std::collections::HashMap;
use std::ops::{Add, Deref, Index};

#[derive(Clone, Copy, PartialEq)]
pub struct Cat(pub i64);
pub struct Dog(pub i64);

impl Cat {
    pub fn age(&self) -> i64 {
        let _on = on("Cat::age");
        self.0
    }
    pub fn old(x: &Cat) -> bool {
        let _on = on("Cat::old");
        x.0 > 9
    }
    pub const ALL: [Cat; 2] = [Cat(1), Cat(12)];
}
impl Dog {
    pub fn age(&self) -> i64 {
        let _on = on("Dog::age");
        self.0 * 7
    }
}

/// A generic of the crate: what it holds comes back at its own type.
pub struct Held<T>(pub T);
impl<T> Held<T> {
    pub fn get(&self) -> &T {
        let _on = on("Held::get");
        &self.0
    }
}
pub fn through_a_generic() -> i64 {
    let _on = on("through_a_generic");
    let h = Held(Dog(2));
    h.get().age()
}

/// The parameter of a function, by its argument.
fn same<T>(x: T) -> T {
    let _on = on("same");
    x
}
pub fn through_a_parameter() -> i64 {
    let _on = on("through_a_parameter");
    same(Cat(3)).age()
}

/// `Deref`: a member the wrapper has not is asked of what is inside.
pub struct Boxed {
    inside: Dog,
}
impl Deref for Boxed {
    type Target = Dog;
    fn deref(&self) -> &Dog {
        let _on = on("Boxed::deref");
        &self.inside
    }
}
pub fn through_deref() -> i64 {
    let _on = on("through_deref");
    let b = Boxed { inside: Dog(1) };
    b.age()
}

pub struct Row {
    cats: Vec<Cat>,
}
impl Index<usize> for Row {
    type Output = Cat;
    fn index(&self, i: usize) -> &Cat {
        let _on = on("Row::index");
        &self.cats[i]
    }
}
pub fn through_an_index() -> i64 {
    let _on = on("through_an_index");
    let r = Row { cats: vec![Cat(4)] };
    r[0].age()
}

impl Add for Cat {
    type Output = Cat;
    fn add(self, o: Cat) -> Cat {
        let _on = on("Cat::add");
        Cat(self.0 + o.0)
    }
}
pub fn through_an_operator() -> i64 {
    let _on = on("through_an_operator");
    (Cat(1) + Cat(2)).age()
}

/// The library between: what goes into a map, a list, an Option comes out of it.
pub fn through_the_library() -> i64 {
    let _on = on("through_the_library");
    let mut m: HashMap<String, Vec<Dog>> = HashMap::new();
    m.entry("rex".to_string()).or_default().push(Dog(5));
    let first = m.get("rex").and_then(|v| v.first()).map(|d| d.age());
    first.unwrap_or(0)
}

/// A const of a type, taken one by one.
pub fn through_a_const() -> i64 {
    let _on = on("through_a_const");
    Cat::ALL.iter().map(|c| c.age()).sum()
}

/// A function handed on by its name: to the library, and to a function of the crate.
fn twice(x: i64) -> i64 {
    let _on = on("twice");
    x * 2
}
fn apply(f: fn(i64) -> i64, x: i64) -> i64 {
    let _on = on("apply");
    f(x)
}
pub fn by_name_to_the_library() -> usize {
    let _on = on("by_name_to_the_library");
    Cat::ALL.iter().filter(|c| Cat::old(c)).count() + vec![1, 2].into_iter().map(twice).count()
}
pub fn by_name_to_the_crate() -> i64 {
    let _on = on("by_name_to_the_crate");
    apply(twice, 4)
}

/// The body of a macro.
pub fn step(x: i64) -> i64 {
    let _on = on("step");
    x + 1
}
#[macro_export]
macro_rules! stepped {
    ($x:expr) => {
        $crate::calls::step($x)
    };
}
pub fn by_a_macro() -> i64 {
    let _on = on("by_a_macro");
    stepped!(1)
}

/// A trait answered by two types: the object says which.
pub trait Speaks {
    fn say(&self) -> i64;
}
impl Speaks for Cat {
    fn say(&self) -> i64 {
        let _on = on("Cat::say");
        1
    }
}
impl Speaks for Dog {
    fn say(&self) -> i64 {
        let _on = on("Dog::say");
        2
    }
}
pub fn through_a_trait() -> i64 {
    let _on = on("through_a_trait");
    let all: Vec<Box<dyn Speaks>> = vec![Box::new(Cat(1)), Box::new(Dog(1))];
    all.iter().map(|s| s.say()).sum()
}
pub fn a_trait_on_one_type() -> i64 {
    let _on = on("a_trait_on_one_type");
    let d = Dog(1);
    d.say()
}
