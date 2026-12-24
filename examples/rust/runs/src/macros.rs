//! WHAT A MACRO WRITES: its functions, its methods and its calls are code as any other, and stand at the line of the call.
use crate::rec::on;
use std::ops::{Index, IndexMut};

pub fn seen(n: i64) -> i64 {
    let _on = on("seen");
    n
}

// a function for each call of the macro
macro_rules! makes_fn {
    ($name:ident, $said:literal, $by:expr) => {
        fn $name(n: i64) -> i64 {
            let _on = on($said);
            $crate::macros::seen(n * $by)
        }
    };
}
makes_fn!(twice, "twice", 2);
makes_fn!(thrice, "thrice", 3);
pub fn functions_it_writes() -> i64 {
    let _on = on("functions_it_writes");
    twice(1) + thrice(1)
}

// methods inside an impl, and an impl for each of several types
macro_rules! steps {
    ($said:literal) => {
        fn step(&self) -> i64 {
            let _on = on($said);
            self.0
        }
    };
}
pub trait Step {
    fn step(&self) -> i64;
}
pub struct Near(i64);
pub struct Far(i64);
impl Step for Near {
    steps!("Near::step");
}
impl Step for Far {
    steps!("Far::step");
}
fn walk<S: Step>(s: &S) -> i64 {
    let _on = on("walk");
    s.step()
}
pub fn methods_it_writes() -> i64 {
    let _on = on("methods_it_writes");
    walk(&Far(1))
}
macro_rules! sized {
    ($($t:ident => $said:literal),+ $(,)?) => {
        $(impl $t {
            pub fn size(&self) -> i64 {
                let _on = on($said);
                0
            }
        })+
    };
}
sized!(Near => "Near::size", Far => "Far::size");
pub fn an_impl_for_each() -> i64 {
    let _on = on("an_impl_for_each");
    Near(1).size()
}

// a macro that calls itself, a token at a time
macro_rules! sum {
    (@to $acc:expr;) => { $acc };
    (@to $acc:expr; $head:expr $(, $tail:expr)*) => { sum!(@to $acc + seen($head); $($tail),*) };
    ($($all:expr),+) => { sum!(@to 0; $($all),+) };
}
pub fn a_macro_in_a_macro() -> i64 {
    let _on = on("a_macro_in_a_macro");
    sum!(1, 2, 3)
}

// only the arm that is taken is code
macro_rules! pick {
    (one $e:expr) => { twice($e) };
    (other $e:expr) => { thrice($e) };
}
pub fn the_arm_taken() -> i64 {
    let _on = on("the_arm_taken");
    pick!(other 1)
}

// a list of the library read by an index of the crate, a Vec by one impl and a slice by another
#[derive(Clone, Copy)]
pub struct Id(usize);
macro_rules! by_id {
    ($t:ty, $get:literal, $put:literal) => {
        impl Index<Id> for $t {
            type Output = i64;
            fn index(&self, i: Id) -> &i64 {
                let _on = on($get);
                &self[i.0]
            }
        }
        impl IndexMut<Id> for $t {
            fn index_mut(&mut self, i: Id) -> &mut i64 {
                let _on = on($put);
                &mut self[i.0]
            }
        }
    };
}
// a foreign list takes an index of the crate
by_id!(Vec<i64>, "Vec::index", "Vec::index_mut");
by_id!([i64], "slice::index", "slice::index_mut");
fn of_a_slice(s: &[i64]) -> i64 {
    let _on = on("of_a_slice");
    s[Id(0)]
}
pub fn an_index_of_the_crate() -> i64 {
    let _on = on("an_index_of_the_crate");
    let mut all = vec![0; 2];
    all[Id(0)] = 1;
    of_a_slice(&all) + all[Id(1)]
}

// what `impl Tr<T>` stands for is what the call brings
pub trait Source<T> {
    fn first(&self) -> T;
}
impl Source<i64> for Near {
    fn first(&self) -> i64 {
        let _on = on("Near::first");
        self.0
    }
}
impl Source<i64> for Far {
    fn first(&self) -> i64 {
        let _on = on("Far::first");
        self.0
    }
}
fn read(s: &(impl Source<i64> + ?Sized)) -> i64 {
    let _on = on("read");
    s.first()
}
pub fn an_impl_of_a_generic_trait() -> i64 {
    let _on = on("an_impl_of_a_generic_trait");
    read(&Far(2))
}

// two macros of one name, each seen in its own block
pub fn a_macro_of_a_block() -> i64 {
    let _on = on("a_macro_of_a_block");
    let two = {
        macro_rules! near { ($e:expr) => { twice($e) }; }
        near!(1)
    };
    macro_rules! near { ($e:expr $(,)?) => { thrice($e) }; }
    two + near!(1,)
}

// `b'x'` is one token, and `$s:stmt` a statement with no `;` of its own
macro_rules! of_a_byte {
    (b'x', $s:stmt, $($n:ident),+ $(,)?) => {{ $s 0 $(+ $n(1))* }};
    ($b:literal, $($rest:tt)*) => { thrice(1) };
}
pub fn a_byte_and_a_statement() -> i64 {
    let _on = on("a_byte_and_a_statement");
    of_a_byte!(b'x', let _n = seen(1), twice,)
}

// `r#type` and `type` are one name
fn r#plain() -> i64 {
    let _on = on("plain");
    1
}
pub fn a_raw_name() -> i64 {
    let _on = on("a_raw_name");
    plain()
}

// an impl for a reference takes a reference, the one for the value a value
pub struct Made(i64);
macro_rules! made_from {
    ($t:ty, $said:literal, |$n:ident| $e:expr) => {
        impl From<$t> for Made {
            fn from($n: $t) -> Made {
                let _on = on($said);
                Made($e)
            }
        }
    };
}
made_from!(i64, "from a value", |n| n);
made_from!(&i64, "from a reference", |n| *n);
pub fn an_impl_for_a_value() -> i64 {
    let _on = on("an_impl_for_a_value");
    Made::from(1).0
}
pub fn an_impl_for_a_reference() -> i64 {
    let _on = on("an_impl_for_a_reference");
    let n = 2;
    Made::from(&n).0
}

// a macro of another package writes a macro of this one
defmac::defmac!(thrice_of near, n => thrice(near.step() * n));
pub fn a_macro_of_another_package() -> i64 {
    let _on = on("a_macro_of_another_package");
    thrice_of!(Near(1), 2)
}
