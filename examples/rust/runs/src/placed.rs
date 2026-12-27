//! What a call runs where a `&`, a place or the impl's own words say it: a `&` of a `&`, `()`, `<_>`, `<Self::It as Iterator>::Item`.
use crate::rec::on;
use std::mem::ManuallyDrop;

/// A graph asked through `&G`, and through `&&G`.
pub trait Counted {
    fn count(&self) -> i64;
}
pub struct Graph(i64);
impl Counted for Graph {
    fn count(&self) -> i64 {
        let _on = on("Graph::count");
        self.0
    }
}
impl<G: Counted> Counted for &G {
    fn count(&self) -> i64 {
        let _on = on("&G::count");
        (**self).count()
    }
}
fn walked<G: Counted>(g: G) -> i64 {
    let _on = on("walked");
    lent_on(&g)
}
fn lent_on<G: Counted>(g: G) -> i64 {
    let _on = on("lent_on");
    g.count()
}
pub fn a_reference_of_a_reference() -> i64 {
    let _on = on("a_reference_of_a_reference");
    walked(&Graph(3))
}

/// A closure that ends in an assignment gives `()`, and `()` answers the trait.
pub trait Flow: Sized {
    fn goes_on() -> Self;
    fn stops(&self) -> bool;
}
impl Flow for () {
    fn goes_on() -> Self {
        let _on = on("()::goes_on");
    }
    fn stops(&self) -> bool {
        let _on = on("()::stops");
        false
    }
}
impl Flow for bool {
    fn goes_on() -> Self {
        let _on = on("bool::goes_on");
        false
    }
    fn stops(&self) -> bool {
        let _on = on("bool::stops");
        *self
    }
}
fn visit<C: Flow>(n: i64, mut f: impl FnMut(i64) -> C) -> C {
    let _on = on("visit");
    for i in 0..n {
        let c = f(i);
        if c.stops() {
            return c;
        }
    }
    C::goes_on()
}
pub fn a_closure_that_gives_nothing() -> i64 {
    let _on = on("a_closure_that_gives_nothing");
    let (mut even, mut odd) = (0, 0);
    visit(3, |i| match i % 2 {
        0 => even = i,
        _ => {
            odd += i;
        }
    });
    even + odd
}

/// What is walked says its item by its iterator, and that one by an impl for `usize`.
pub struct Bit(bool);
impl Bit {
    fn shown(&self) -> i64 {
        let _on = on("Bit::shown");
        self.0 as i64
    }
}
pub trait Pick<T> {
    type Out;
    fn pick(self, from: &[T]) -> Self::Out;
}
impl Pick<bool> for usize {
    type Out = Bit;
    fn pick(self, from: &[bool]) -> Bit {
        let _on = on("usize::pick");
        Bit(from[self])
    }
}
pub struct Bits(Vec<bool>);
pub struct Each<'a>(&'a [bool], usize);
macro_rules! each {
    ($t:ident => $item:ty) => {
        impl Iterator for $t<'_> {
            type Item = $item;
            fn next(&mut self) -> Option<Self::Item> {
                let _on = on("Each::next");
                (self.1 < self.0.len()).then(|| {
                    self.1 += 1;
                    (self.1 - 1).pick(self.0)
                })
            }
        }
    };
}
each!(Each => <usize as Pick<bool>>::Out);
impl<'a> IntoIterator for &'a Bits {
    type IntoIter = Each<'a>;
    type Item = <Self::IntoIter as Iterator>::Item;
    fn into_iter(self) -> Self::IntoIter {
        let _on = on("Bits::into_iter");
        Each(&self.0, 0)
    }
}
pub fn an_item_said_by_the_iterator() -> i64 {
    let _on = on("an_item_said_by_the_iterator");
    let mut n = 0;
    for bit in &Bits(vec![true, false]) {
        n += bit.shown();
    }
    n
}

/// `From` for a `&`, for a Box of anything and for a value.
pub struct Word(i64);
impl From<&Bits> for Word {
    fn from(b: &Bits) -> Self {
        let _on = on("Word::from_bits");
        Word(b.0.len() as i64)
    }
}
impl<T: Copy + Into<i64>> From<Box<T>> for Word {
    fn from(b: Box<T>) -> Self {
        let _on = on("Word::from_box");
        Word((*b).into())
    }
}
impl From<Bit> for Word {
    fn from(b: Bit) -> Self {
        let _on = on("Word::from_bit");
        Word(b.0 as i64)
    }
}
macro_rules! bits {
    ($($b:expr),*) => {{ const N: usize = 1; let _ = N; &Bits(vec![$($b),*]) }};
}
impl From<Vec<i64>> for Word {
    fn from(v: Vec<i64>) -> Self {
        let _on = on("Word::from_numbers");
        Word(v.len() as i64)
    }
}
impl From<Vec<bool>> for Word {
    fn from(v: Vec<bool>) -> Self {
        let _on = on("Word::from_bools");
        Word(-(v.len() as i64))
    }
}
pub fn made_from_what_a_list_holds() -> i64 {
    let _on = on("made_from_what_a_list_holds");
    Word::from(Vec::<bool>::new()).0
}
pub fn made_from_a_reference() -> i64 {
    let _on = on("made_from_a_reference");
    let b = bits!(true, false);
    Word::from(b).0
}
pub fn made_from_a_box() -> i64 {
    let _on = on("made_from_a_box");
    let b = Box::new(5i32);
    Word::from(b.clone()).0
}

/// An impl for `*const T` and one for `*mut T`.
pub trait Place {
    fn written(self) -> bool;
}
impl<T> Place for *const T {
    fn written(self) -> bool {
        let _on = on("*const T::written");
        false
    }
}
impl<T> Place for *mut T {
    fn written(self) -> bool {
        let _on = on("*mut T::written");
        true
    }
}
/// The same through `dyn`, handed a pointer moved on.
pub trait Looks {
    fn looks(&self, at: *const u8, far: bool) -> bool;
}
pub struct Near(bool);
pub struct Far(bool);
impl Looks for Near {
    fn looks(&self, at: *const u8, far: bool) -> bool {
        let _on = on("Near::looks");
        self.0 && !far && at.is_null()
    }
}
impl Looks for Far {
    fn looks(&self, at: *const u8, far: bool) -> bool {
        let _on = on("Far::looks");
        self.0 && far && at.written()
    }
}
pub fn a_pointer_moved_on() -> bool {
    let _on = on("a_pointer_moved_on");
    let v = [1u8, 2];
    let looks: Vec<Box<dyn Looks>> = vec![Box::new(Near(true)), Box::new(Far(true))];
    let p = v.as_ptr();
    looks.iter().any(|l| l.looks(unsafe { p.add(1) }, true))
}
pub fn a_pointer_to_read() -> bool {
    let _on = on("a_pointer_to_read");
    let v = Vec::<u8>::with_capacity(2);
    v.as_ptr().written()
}
pub fn a_pointer_to_write() -> bool {
    let _on = on("a_pointer_to_write");
    let mut v = ManuallyDrop::new(vec![1u8]);
    let p = v.as_mut_ptr();
    let was = p.written();
    drop(unsafe { ManuallyDrop::take(&mut v) });
    was
}

/// `<_>::zero()`: of the type the place says.
pub trait Weight: Copy + PartialEq {
    fn zero() -> Self;
    fn far() -> Self;
}
impl Weight for i64 {
    fn zero() -> Self {
        let _on = on("i64::zero");
        0
    }
    fn far() -> Self {
        let _on = on("i64::far");
        9
    }
}
fn ways<W: Weight>(n: usize) -> (Vec<W>, usize) {
    let _on = on("ways");
    let mut far = vec![<_>::far(); n];
    far[0] = <_>::zero();
    (far, n)
}
pub fn of_the_type_the_place_says() -> i64 {
    let _on = on("of_the_type_the_place_says");
    ways::<i64>(2).0[0]
}
