//! What a trait, its argument and the impl beside it say of a type.
use crate::rec::on;
use std::borrow::{Borrow, Cow};
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut, Not, Range};

#[derive(Clone, Copy)]
pub struct Low;
#[derive(Clone, Copy)]
pub struct Wide;
pub trait Cell: Copy {
    type Mem: Cell;
    fn made(_yes: bool) -> Self;
    fn load(&self) -> Self::Mem;
    fn rank(&self) -> i64;
}
impl Cell for Low {
    type Mem = Low;
    fn made(_yes: bool) -> Self {
        let _on = on("Low::made");
        Low
    }
    fn load(&self) -> Low {
        let _on = on("Low::load");
        Low
    }
    fn rank(&self) -> i64 {
        let _on = on("Low::rank");
        1
    }
}
impl Cell for Wide {
    type Mem = Low;
    fn made(_yes: bool) -> Self {
        let _on = on("Wide::made");
        Wide
    }
    fn load(&self) -> Low {
        let _on = on("Wide::load");
        Low
    }
    fn rank(&self) -> i64 {
        let _on = on("Wide::rank");
        2
    }
}

/// A supertrait with an argument: what `body()` gives is said where the trait asks for it.
pub trait Holds<R> {
    fn body(&self) -> &R;
}
pub trait Section<R: Cell>: Holds<R> {
    fn first(&self) -> i64 {
        let _on = on("Section::first");
        let it = self.body().clone();
        it.rank()
    }
}
struct Info<R>(R);
impl<R> Holds<R> for Info<R> {
    fn body(&self) -> &R {
        let _on = on("Info::body");
        &self.0
    }
}
impl<R: Cell> Section<R> for Info<R> {}
pub fn by_the_supertrait() -> i64 {
    let _on = on("by_the_supertrait");
    Info(Low).first()
}

/// A trait's function with a parameter of its own.
struct Pos<R>(R);
impl<R> Pos<R> {
    fn go(self) -> i64 {
        let _on = on("Pos::go");
        1
    }
}
trait Order {
    fn at<R>(r: R) -> Pos<R>;
    fn told<R>(r: R) -> i64 {
        let _on = on("Order::told");
        Self::at::<R>(r).go()
    }
}
struct Up;
impl Order for Up {
    fn at<R>(r: R) -> Pos<R> {
        let _on = on("Up::at");
        Pos(r)
    }
}
pub fn a_parameter_of_a_signature() -> i64 {
    let _on = on("a_parameter_of_a_signature");
    Up::told(1u8)
}

/// `<Boxed<T> as IntoIterator>::IntoIter` and `<Self as Made>::Bits`, a type said by another impl.
struct Line<T>(Vec<T>);
impl<T> Line<T> {
    fn left(&self) -> i64 {
        let _on = on("Line::left");
        self.0.len() as i64
    }
}
impl<T> Iterator for Line<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        self.0.pop()
    }
}
struct Boxed<T>(Vec<T>);
impl<T> IntoIterator for Boxed<T> {
    type IntoIter = Line<T>;
    type Item = T;
    fn into_iter(self) -> Line<T> {
        let _on = on("Boxed::into_iter");
        Line(self.0)
    }
}
struct Grown<T>(Vec<T>);
impl<T> IntoIterator for Grown<T> {
    type IntoIter = <Boxed<T> as IntoIterator>::IntoIter;
    type Item = <Boxed<T> as IntoIterator>::Item;
    fn into_iter(self) -> Self::IntoIter {
        let _on = on("Grown::into_iter");
        Boxed(self.0).into_iter()
    }
}
pub fn by_the_other_s_iterator() -> i64 {
    let _on = on("by_the_other_s_iterator");
    Grown(vec![Low]).into_iter().left()
}
trait Made {
    type Bits;
}
struct Bits(i64);
impl Bits {
    fn none() -> Bits {
        let _on = on("Bits::none");
        Bits(0)
    }
    fn raw(&self) -> i64 {
        let _on = on("Bits::raw");
        self.0
    }
}
struct Flags(<Self as Made>::Bits);
impl Made for Flags {
    type Bits = Bits;
}
pub fn a_field_of_what_self_is() -> i64 {
    let _on = on("a_field_of_what_self_is");
    Flags(<Flags as Made>::Bits::none()).0.raw()
}

/// `!row`: the operator's function has the types of what stands beside it.
struct Row<T>(Vec<T>);
impl<T: Cell> Not for Row<T> {
    type Output = i64;
    fn not(self) -> i64 {
        let _on = on("Row::not");
        self.0[0].rank()
    }
}
pub fn an_operator_of_one_side() -> i64 {
    let _on = on("an_operator_of_one_side");
    !Row(vec![Wide])
}

/// An impl for a slice beside the one for every cell.
trait Seen {
    fn seen(&self) -> i64;
}
impl<T: Cell> Seen for T {
    fn seen(&self) -> i64 {
        let _on = on("cell::seen");
        1
    }
}
impl<T: Cell> Seen for [T] {
    fn seen(&self) -> i64 {
        let _on = on("slice::seen");
        2
    }
}
fn all_of<T>(row: &Row<T>) -> &[T] {
    let _on = on("all_of");
    &row.0
}
pub fn a_slice_and_a_cell() -> i64 {
    let _on = on("a_slice_and_a_cell");
    all_of(&Row(vec![Low])).seen() + Low.seen()
}

/// A trait's function handed to `map`, and what a closure is to give to `fill_with`.
pub fn a_trait_s_function_on_each() -> i64 {
    let _on = on("a_trait_s_function_on_each");
    each(&[Wide])
}
fn each<T: Cell>(cells: &[T]) -> i64 {
    let _on = on("each");
    cells.iter().map(Cell::load).map(|m| m.rank()).sum()
}
pub fn filled() -> i64 {
    let _on = on("filled");
    let mut cells = vec![Low, Low];
    fill(&mut cells);
    2
}
fn fill<T: Cell>(cells: &mut Vec<T>) {
    let _on = on("fill");
    cells.fill_with(|| Cell::made(true));
}

/// The first of a slice and the rest, and a closure called where it stands.
pub fn the_first_and_the_rest() -> i64 {
    let _on = on("the_first_and_the_rest");
    match [Wide, Wide].split_first() {
        Some((one, rest)) => one.rank() + rest[0].rank(),
        None => 0,
    }
}
struct Span<T>(T);
impl<T> Span<T> {
    fn step(&self, _by: usize) -> Span<i64> {
        let _on = on("Span::step");
        Span(1)
    }
}
pub fn a_closure_called_at_once() -> i64 {
    let _on = on("a_closure_called_at_once");
    (|Range { start, .. }: Range<usize>, span: Span<_>| span.step(start))(0..1, Span(Low)).step(1).0
}

/// `&mut held` handed where what it derefs to is asked.
struct Held(Inner);
struct Inner(i64);
impl Deref for Held {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        let _on = on("Held::deref");
        &self.0
    }
}
impl DerefMut for Held {
    fn deref_mut(&mut self) -> &mut Inner {
        let _on = on("Held::deref_mut");
        &mut self.0
    }
}
fn grow(it: &mut Inner) -> i64 {
    let _on = on("grow");
    it.0 += 1;
    it.0
}
pub fn lent_to_be_written() -> i64 {
    let _on = on("lent_to_be_written");
    grow(&mut Held(Inner(1)))
}

/// What a borrowed type is owned as.
struct Name(i64);
struct Named(i64);
impl Borrow<Name> for Named {
    fn borrow(&self) -> &Name {
        unreachable!()
    }
}
impl ToOwned for Name {
    type Owned = Named;
    fn to_owned(&self) -> Named {
        let _on = on("Name::to_owned");
        Named(self.0)
    }
}
impl Named {
    fn len(&self) -> i64 {
        let _on = on("Named::len");
        self.0
    }
}
pub fn owned_as() -> i64 {
    let _on = on("owned_as");
    Cow::Borrowed(&Name(3)).into_owned().len()
}

/// `load(f, empty) -> Result<Self, E>`: the impl's parameter beside the function's own.
struct Pack<R>(R);
impl<R: Cell> Pack<R> {
    fn load<F, E>(f: F, empty: R) -> Result<Self, E>
    where
        F: Fn() -> Result<R, E>,
    {
        let _on = on("Pack::load");
        f()?;
        Ok(Pack(empty))
    }
    fn top(&self) -> i64 {
        let _on = on("Pack::top");
        self.0.rank()
    }
}
pub fn loaded() -> i64 {
    let _on = on("loaded");
    let pack = Pack::load(|| Ok::<_, ()>(Wide), Wide).unwrap();
    pack.top()
}

/// `for row in row.cells()`: what is walked is the outer name.
struct Many(Vec<Wide>, PhantomData<Low>);
impl Many {
    fn cells(&self) -> std::slice::Iter<'_, Wide> {
        let _on = on("Many::cells");
        self.0.iter()
    }
}
pub fn a_name_walked_by_itself() -> i64 {
    let _on = on("a_name_walked_by_itself");
    let row = Many(vec![Wide], PhantomData);
    let mut n = 0;
    for row in row.cells() {
        n += row.rank();
    }
    n
}

/// A type a macro writes.
macro_rules! span_of {
    ($t:ty) => { $crate::kin::Span::<$t> };
}
struct Both {
    a: span_of!(Low),
}
pub fn a_type_from_a_macro() -> i64 {
    let _on = on("a_type_from_a_macro");
    Both { a: Span(Low) }.a.step(2).0
}
