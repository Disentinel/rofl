//! What a package writes or hands on: a type its macro makes by a macro of ours to name, the pointer of its own that is cast,
//! the value its strategies pass from one closure to the next.
use crate::rec::on;
use option_set::option_set;
use proptest::strategy::{Just, Strategy};
use proptest::test_runner::TestRunner;
use wyz::comu::{Address, Mut};

option_set! {
    struct Rights: UpperCamel + u8 {
        const READ = 1;
        const WRITE = 2;
    }
}
impl Rights {
    fn said(self) -> i64 {
        let _on = on("Rights::said");
        self.bits() as i64
    }
}
/// `option_set!` writes `bitflags::bitflags! { .. }`, a path of the crate that calls it
pub fn a_macro_by_the_caller_s_path() -> i64 {
    let _on = on("a_macro_by_the_caller_s_path");
    let both = Rights::READ | Rights::WRITE;
    both.said()
}

pub trait Mark {
    fn mark(&self) -> i64;
}
pub struct Seal(i64);
impl Mark for Seal {
    fn mark(&self) -> i64 {
        let _on = on("Seal::mark");
        self.0
    }
}
pub trait Kept {
    type Seen: Mark;
}
impl Kept for i64 {
    type Seen = Seal;
}
struct Held<T: Kept> {
    at: Address<Mut, T>,
}
impl<T: Kept> Held<T> {
    fn seen(self) -> i64 {
        let _on = on("Held::seen");
        unsafe { (*self.at.cast::<T::Seen>().to_const()).mark() }
    }
}
pub fn a_pointer_of_a_package() -> i64 {
    let _on = on("a_pointer_of_a_package");
    let mut n = 7i64;
    Held::<i64> { at: Address::from(&mut n) }.seen()
}

#[derive(Clone, Debug)]
pub struct Sack<T>(Vec<T>);
impl<T> Sack<T> {
    fn size(&self) -> usize {
        let _on = on("Sack::size");
        self.0.len()
    }
}
impl<T> From<Vec<T>> for Sack<T> {
    fn from(v: Vec<T>) -> Self {
        let _on = on("Sack::from");
        Sack(v)
    }
}
impl<T: Clone> From<&[T]> for Sack<T> {
    fn from(v: &[T]) -> Self {
        let _on = on("Sack::from_a_slice");
        Sack(v.to_vec())
    }
}
pub fn a_value_of_a_strategy() -> i64 {
    let _on = on("a_value_of_a_strategy");
    let two = Just(vec![1i64, 2]).prop_map(Sack::from).prop_filter("two of them", |sack| sack.size() == 2);
    two.new_tree(&mut TestRunner::deterministic()).is_ok() as i64
}
