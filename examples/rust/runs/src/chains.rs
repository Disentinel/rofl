//! What a value is after a chain of calls: read by a range, walked out of a map, given back by another package.
use crate::rec::on;
use std::collections::{btree_map, BTreeMap};
use std::ops::{Deref, Index, Range, RangeFrom, RangeTo};
use tap::{Conv, Pipe, Tap};

pub struct Leaf(i64);
impl Leaf {
    fn green(&self) -> i64 {
        let _on = on("Leaf::green");
        self.0
    }
    fn into_bud(self) -> Bud {
        let _on = on("Leaf::into_bud");
        Bud(self.0)
    }
}
pub struct Bud(i64);
impl Bud {
    fn small(&self) -> i64 {
        let _on = on("Bud::small");
        self.0
    }
    fn of(l: Leaf) -> Bud {
        let _on = on("Bud::of");
        Bud(l.0)
    }
}
impl From<Leaf> for Bud {
    fn from(l: Leaf) -> Bud {
        let _on = on("Bud::from");
        Bud(l.0)
    }
}

/// `Reg<u8>` and `Reg<u16>` have an impl each, with a function of one name.
pub struct Reg<T>(T);
impl Reg<u8> {
    fn wide(&self) -> i64 {
        let _on = on("Reg_u8::wide");
        8
    }
}
impl Reg<u16> {
    fn wide(&self) -> i64 {
        let _on = on("Reg_u16::wide");
        16
    }
}
pub fn impls_by_an_argument(a: Reg<u16>) -> i64 {
    let _on = on("impls_by_an_argument");
    a.wide()
}
pub fn reg() -> Reg<u16> {
    Reg(1)
}

/// A slice and an array of one element type, an impl each.
trait Bits {
    fn bits(&self) -> i64;
}
impl Bits for [u8] {
    fn bits(&self) -> i64 {
        let _on = on("slice::bits");
        0
    }
}
impl<const N: usize> Bits for [u8; N] {
    fn bits(&self) -> i64 {
        let _on = on("array::bits");
        1
    }
}
pub fn an_array_and_a_slice() -> i64 {
    let _on = on("an_array_and_a_slice");
    let a = [1u8, 2];
    an_array(a) + a_slice(&a[..])
}
fn an_array(a: [u8; 2]) -> i64 {
    let _on = on("an_array");
    a.bits()
}
fn a_slice(a: &[u8]) -> i64 {
    let _on = on("a_slice");
    a.bits()
}

/// The part a range takes out of a row is a row, and a row in a shell is read as the row is.
pub struct Row<T>(Vec<T>);
impl<T> Row<T> {
    fn long(&self) -> i64 {
        let _on = on("Row::long");
        self.0.len() as i64
    }
    fn cut<'a, I: Cut<'a, T>>(&'a self, i: I) -> I::Out {
        let _on = on("Row::cut");
        i.cut_of(self)
    }
}
impl<T> Index<RangeTo<usize>> for Row<T> {
    type Output = Row<T>;
    fn index(&self, _: RangeTo<usize>) -> &Row<T> {
        let _on = on("Row::index");
        self
    }
}
pub struct Shell<T>(Row<T>);
impl<T, I> Index<I> for Shell<T>
where
    Row<T>: Index<I>,
{
    type Output = <Row<T> as Index<I>>::Output;
    fn index(&self, i: I) -> &Self::Output {
        let _on = on("Shell::index");
        &self.0[i]
    }
}
pub fn a_shell_read_by_a_range() -> i64 {
    let _on = on("a_shell_read_by_a_range");
    let s = Shell(Row(vec![1, 2]));
    let part = &s[..1];
    part.long()
}
trait Cut<'a, T> {
    type Out;
    fn cut_of(self, r: &'a Row<T>) -> Self::Out;
}
impl<'a, T: 'a> Cut<'a, T> for usize {
    type Out = &'a T;
    fn cut_of(self, r: &'a Row<T>) -> &'a T {
        let _on = on("usize::cut_of");
        &r.0[self]
    }
}
/// Its argument is a closure of two parameters: the comma between them ends nothing.
macro_rules! cuts {
    ($($r:ty { check $check:expr; })*) => { $(impl<'a, T: 'a> Cut<'a, T> for $r {
        type Out = &'a Row<T>;
        fn cut_of(self, r: &'a Row<T>) -> &'a Row<T> {
            let _on = on("RangeFrom::cut_of");
            assert!(($check)(self, r.0.len()));
            r
        }
    })* };
}
cuts! { RangeFrom<usize> { check |RangeFrom { start }, long: usize| { start <= long }; } }
pub fn what_a_range_cuts() -> i64 {
    let _on = on("what_a_range_cuts");
    Row(vec![1, 2]).cut(1..).long()
}
pub fn what_a_number_cuts() -> i64 {
    let _on = on("what_a_number_cuts");
    *Row(vec![1, 2]).cut(1usize)
}

/// Two wrappers deep, and a constant of the type itself.
pub struct Inner(Leaf);
impl Deref for Inner {
    type Target = Leaf;
    fn deref(&self) -> &Leaf {
        let _on = on("Inner::deref");
        &self.0
    }
}
pub struct Outer(Inner);
impl Deref for Outer {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        let _on = on("Outer::deref");
        &self.0
    }
}
impl Outer {
    const ONE: Self = Outer(Inner(Leaf(1)));
}
fn wants_a_leaf(l: &Leaf) -> i64 {
    let _on = on("wants_a_leaf");
    l.green()
}
pub fn lent_two_deep() -> i64 {
    let _on = on("lent_two_deep");
    let o = Outer::ONE;
    wants_a_leaf(&o)
}

/// The walk of a map kept in a field gives a key and a value.
pub struct Walk<'a> {
    inner: btree_map::Iter<'a, i64, Leaf>,
}
impl Walk<'_> {
    fn step(&mut self) -> Option<i64> {
        let _on = on("Walk::step");
        self.inner.next().map(|(_, l)| l.green())
    }
}
pub fn a_walk_of_a_map() -> Option<i64> {
    let _on = on("a_walk_of_a_map");
    let m = BTreeMap::from([(1, Leaf(1))]);
    let mut w = Walk { inner: m.iter() };
    w.step()
}

/// The ends of a range are what it runs between.
pub fn the_end_of_a_range() -> i64 {
    let _on = on("the_end_of_a_range");
    first_of(Leaf(1)..Leaf(2))
}
fn first_of(r: Range<Leaf>) -> i64 {
    let _on = on("first_of");
    r.start.green()
}

/// `map` over a Result keeps its error, and `map_err` gives another.
fn picked(ok: bool) -> Result<Bud, Leaf> {
    let _on = on("picked");
    if ok { Ok(Bud(1)) } else { Err(Leaf(2)) }
}
pub fn the_error_that_stays() -> i64 {
    let _on = on("the_error_that_stays");
    let r = picked(false).map(|b| b.0).map_err(|l| l.into_bud());
    match r {
        Ok(n) => n,
        Err(b) => b.small(),
    }
}

/// A trait of the crate for every type has the `skip` of a pair.
trait Hops: Sized {
    fn skip(self, n: usize) -> Skip<Self> {
        let _on = on("Hops::skip");
        Skip(self, n)
    }
}
impl<T: Places> Hops for T {}
trait Places {
    fn places(&self) -> i64;
}
impl Places for (i64, i64) {
    fn places(&self) -> i64 {
        let _on = on("pair::places");
        self.0
    }
}
pub struct Skip<T>(T, usize);
impl<T: Places> Places for Skip<T> {
    fn places(&self) -> i64 {
        let _on = on("Skip::places");
        self.0.places()
    }
}
pub fn a_pair_that_skips() -> i64 {
    let _on = on("a_pair_that_skips");
    (1, 5).skip(2).places()
}

/// A function kept in a field of a struct with a parameter.
struct Case<T> {
    run: fn(i64) -> T,
}
impl<T> Case<T> {
    fn new(run: fn(i64) -> T) -> Self {
        let _on = on("Case::new");
        Case { run }
    }
    fn go(self) -> T {
        let _on = on("Case::go");
        (self.run)(1)
    }
}
fn twig(n: i64) -> i64 {
    let _on = on("twig");
    n
}
pub fn kept_in_a_field() -> i64 {
    let _on = on("kept_in_a_field");
    Case::new(twig).go()
}

/// `> $x` is an arm of its own: no value begins with `>`.
macro_rules! grown {
    ($l:expr) => { $l.green() };
    (> $l:expr) => { $l.into_bud().small() };
}
pub fn by_the_other_arm() -> i64 {
    let _on = on("by_the_other_arm");
    grown!(> Leaf(1))
}

/// What the functions of another package give, read from their signatures.
pub fn piped() -> i64 {
    let _on = on("piped");
    Leaf(1).pipe(Bud::of).small()
}
pub fn piped_through_a_closure() -> i64 {
    let _on = on("piped_through_a_closure");
    Leaf(1).pipe(|l| l.into_bud()).small()
}
pub fn tapped() -> i64 {
    let _on = on("tapped");
    Leaf(1).tap(|l| drop(l.green())).into_bud().small()
}
pub fn turned_into() -> i64 {
    let _on = on("turned_into");
    Leaf(1).conv::<Bud>().small()
}
