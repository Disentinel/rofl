//! Which of several bodies runs: the value itself, its `&` or its `&mut`; a method of the type's own or a trait's; an impl
//! for one type or for all; and types that come from what is made, stored, handed or expected.
use crate::rec::on;
use std::fmt;
use std::io::Write;
use std::ops::{Deref, DerefMut, Index, RangeInclusive};
use std::ptr::NonNull;
use std::slice::SliceIndex;

/// Three `into_iter`, told apart by how the value is held.
pub struct Bag(Vec<i64>);
impl IntoIterator for Bag {
    type Item = i64;
    type IntoIter = std::vec::IntoIter<i64>;
    fn into_iter(self) -> Self::IntoIter {
        let _on = on("Bag::into_iter");
        self.0.into_iter()
    }
}
impl<'a> IntoIterator for &'a Bag {
    type Item = &'a i64;
    type IntoIter = std::slice::Iter<'a, i64>;
    fn into_iter(self) -> Self::IntoIter {
        let _on = on("lent::into_iter");
        self.0.iter()
    }
}
impl<'a> IntoIterator for &'a mut Bag {
    type Item = &'a mut i64;
    type IntoIter = std::slice::IterMut<'a, i64>;
    fn into_iter(self) -> Self::IntoIter {
        let _on = on("lent_mut::into_iter");
        self.0.iter_mut()
    }
}
#[allow(clippy::explicit_counter_loop)]
pub fn held_whole() -> i64 {
    let _on = on("held_whole");
    let mut n = 0;
    for x in Bag(vec![1, 2]) {
        n += x;
    }
    n
}
pub fn held_by_a_reference() -> i64 {
    let _on = on("held_by_a_reference");
    let b = Bag(vec![1, 2]);
    let mut n = 0;
    for x in &b {
        n += x;
    }
    n
}
pub fn held_to_be_changed() -> i64 {
    let _on = on("held_to_be_changed");
    let mut b = Bag(vec![1, 2]);
    for x in &mut b {
        *x += 1;
    }
    b.0[0]
}

/// `deref` where it is read, `deref_mut` where it is written.
pub struct Lid(Vec<i64>);
impl Deref for Lid {
    type Target = Vec<i64>;
    fn deref(&self) -> &Vec<i64> {
        let _on = on("Lid::deref");
        &self.0
    }
}
impl DerefMut for Lid {
    fn deref_mut(&mut self) -> &mut Vec<i64> {
        let _on = on("Lid::deref_mut");
        &mut self.0
    }
}
pub fn read_through() -> usize {
    let _on = on("read_through");
    Lid(vec![1]).len()
}
pub fn written_through() -> i64 {
    let _on = on("written_through");
    let mut l = Lid(Vec::new());
    l.push(1);
    1
}

/// A private `text` of the type is not seen from outside its module: there the trait's runs.
pub trait Text {
    fn text(&self) -> usize;
}
mod shut {
    use crate::rec::on;
    pub struct Page(pub usize);
    impl Page {
        fn text(&self) -> usize {
            let _on = on("Page::text");
            self.0
        }
        pub fn inside(&self) -> usize {
            let _on = on("inside");
            self.text()
        }
    }
}
impl Text for shut::Page {
    fn text(&self) -> usize {
        let _on = on("Text::text");
        1
    }
}
pub fn not_seen_from_here() -> usize {
    let _on = on("not_seen_from_here");
    shut::Page(3).text()
}
pub fn seen_inside() -> usize {
    let _on = on("seen_inside");
    shut::Page(3).inside()
}

/// `==` over a parameter runs the `eq` of what stands for it.
pub struct Mile(i64);
impl PartialEq for Mile {
    fn eq(&self, o: &Mile) -> bool {
        let _on = on("Mile::eq");
        self.0 == o.0
    }
}
fn same<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    let _on = on("same");
    a[0] == b[0]
}
pub fn equal_over_a_parameter() -> bool {
    let _on = on("equal_over_a_parameter");
    same(&[Mile(1)], &[Mile(2)])
}

/// An index by any `SliceIndex`: `[2]` is an element, `[1..]` a slice.
pub struct Row(Vec<Mile>);
impl<I: SliceIndex<[Mile]>> Index<I> for Row {
    type Output = I::Output;
    fn index(&self, i: I) -> &I::Output {
        let _on = on("Row::index");
        &self.0[i]
    }
}
impl Mile {
    fn far(&self) -> i64 {
        let _on = on("Mile::far");
        self.0
    }
}
pub fn one_of_a_row() -> i64 {
    let _on = on("one_of_a_row");
    Row(vec![Mile(1), Mile(2)])[1].far()
}
pub fn some_of_a_row() -> i64 {
    let _on = on("some_of_a_row");
    Row(vec![Mile(1), Mile(2)])[1..][0].far()
}

/// `v[..=i]` is a slice.
pub fn up_to_and_with() -> i64 {
    let _on = on("up_to_and_with");
    let (v, i) = ([Mile(1), Mile(2)], 1);
    v[..=i].iter().map(|m| m.far()).sum()
}

/// What a function is to give says what is made in it.
#[derive(Clone, Copy)]
pub struct Foot;
impl Default for Foot {
    fn default() -> Foot {
        let _on = on("Foot::default");
        Foot
    }
}
impl From<i64> for Mile {
    fn from(n: i64) -> Mile {
        let _on = on("Mile::from");
        Mile(n)
    }
}
fn a_mile(n: i64) -> Option<Mile> {
    let _on = on("a_mile");
    Some(n.into())
}
fn a_foot() -> Foot {
    let _on = on("a_foot");
    Default::default()
}
pub fn by_what_it_gives() -> i64 {
    let _on = on("by_what_it_gives");
    let _ = a_foot();
    a_mile(4).unwrap().0
}

/// `None` first and the value later.
pub fn filled_later() -> i64 {
    let _on = on("filled_later");
    let mut last = None;
    for n in 0..2 {
        last = Some(Mile(n));
    }
    last.unwrap().far()
}

/// An impl for one type beside an impl for all that have a trait.
pub trait Named {
    fn named(&self) -> i64;
}
pub trait Known {}
impl Known for Foot {}
impl<T: Known> Named for T {
    fn named(&self) -> i64 {
        let _on = on("all::named");
        1
    }
}
impl Named for Mile {
    fn named(&self) -> i64 {
        let _on = on("Mile::named");
        2
    }
}
pub fn an_impl_for_all() -> i64 {
    let _on = on("an_impl_for_all");
    Named::named(&Foot)
}
pub fn an_impl_for_one() -> i64 {
    let _on = on("an_impl_for_one");
    Named::named(&Mile(1))
}

/// A function kept in a field and one handed by its path, that takes the type deep.
pub struct Keeps {
    f: fn(&Mile) -> i64,
}
pub fn a_function_in_a_field() -> i64 {
    let _on = on("a_function_in_a_field");
    let k = Keeps { f: Mile::far };
    (k.f)(&Mile(1))
}
pub trait Boxed {
    fn sides(&self) -> i64;
}
impl Boxed for Mile {
    fn sides(&self) -> i64 {
        let _on = on("Mile::sides");
        4
    }
}
mod load {
    use super::Boxed;
    use crate::rec::on;
    pub fn whole<T: Boxed, P>(v: Vec<T>) -> i64 {
        let _on = on("whole");
        v[0].sides()
    }
}
fn loads<T: Boxed>(v: Vec<T>, by: impl Fn(Vec<T>) -> i64) -> i64 {
    let _on = on("loads");
    by(v)
}
pub fn handed_by_its_path() -> i64 {
    let _on = on("handed_by_its_path");
    loads(vec![Mile(1)], load::whole::<_, u8>)
}

/// A struct whose parameter is said only deep in a field.
struct Work<T, P> {
    left: Vec<(Vec<T>, usize)>,
    how: std::marker::PhantomData<P>,
}
impl<T: Boxed, P> Iterator for Work<T, P> {
    type Item = i64;
    fn next(&mut self) -> Option<i64> {
        let _on = on("Work::next");
        self.left.pop().map(|(v, _)| part(&v))
    }
}
fn part<T: Boxed>(v: &[T]) -> i64 {
    let _on = on("part");
    v[0].sides()
}
fn starts<T: Boxed, P>(v: Vec<T>) -> i64 {
    let _on = on("starts");
    let mut w = Work::<_, P> { left: vec![(v, 1)], how: std::marker::PhantomData };
    w.next().unwrap()
}
pub fn deep_in_a_field() -> i64 {
    let _on = on("deep_in_a_field");
    starts::<_, u8>(vec![Mile(1)])
}

/// A pointer of the library gives what it points at.
pub fn through_a_pointer() -> i64 {
    let _on = on("through_a_pointer");
    let mut m = Mile(5);
    let p = NonNull::from(&mut m);
    unsafe { p.as_ref() }.far()
}

/// `Self::made()` and a range of the library asked by name.
impl Mile {
    fn made() -> Mile {
        let _on = on("Mile::made");
        Mile(1)
    }
    fn twice() -> i64 {
        let _on = on("Mile::twice");
        Self::made().far()
    }
}
pub fn by_self() -> i64 {
    let _on = on("by_self");
    Mile::twice()
}

/// The library writes into the crate's `Write`, and its error goes up by `?` into the crate's own.
pub struct Sink(usize);
impl Write for Sink {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let _on = on("Sink::write");
        self.0 += b.len();
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        let _on = on("Sink::flush");
        Err(std::io::ErrorKind::Other.into())
    }
}
#[derive(Debug)]
pub struct Broken;
impl From<std::io::Error> for Broken {
    fn from(_: std::io::Error) -> Broken {
        let _on = on("Broken::from");
        Broken
    }
}
pub fn an_error_of_the_library() -> Result<i64, Broken> {
    let _on = on("an_error_of_the_library");
    let mut s = Sink(0);
    s.write_all(b"ab")?;
    s.flush()?;
    Ok(1)
}

/// A byte string is a slice of bytes, and a crate's trait is on it.
pub trait Bytes {
    fn first_of(&self) -> u8;
}
impl Bytes for [u8] {
    fn first_of(&self) -> u8 {
        let _on = on("bytes::first_of");
        self[0]
    }
}
pub fn a_byte_string() -> bool {
    let _on = on("a_byte_string");
    b"ab".first_of() == b'a'
}

/// `collect` into a crate's own: the library asks its `from_iter`.
impl FromIterator<i64> for Bag {
    fn from_iter<I: IntoIterator<Item = i64>>(it: I) -> Bag {
        let _on = on("Bag::from_iter");
        Bag(it.into_iter().collect())
    }
}
pub fn collected() -> i64 {
    let _on = on("collected");
    let r: RangeInclusive<i64> = 1..=3;
    let b = r.collect::<Bag>();
    b.0[0]
}

/// What a pattern takes out of a struct has the field's type.
pub struct Pair {
    a: Mile,
    b: Foot,
}
pub fn taken_apart() -> i64 {
    let _on = on("taken_apart");
    let Pair { a, b: _ } = Pair { a: Mile(1), b: Foot };
    a.far()
}

/// One macro body, two functions: each calls its own.
macro_rules! each {
    ($($f:ident $t:ident $b:block)+) => { $(fn $f() -> i64 { let _on = on(stringify!($f)); $t::pick() } impl $t { fn pick() -> i64 { let _on = on(concat!(stringify!($t), "::pick")); $b } })+ };
}
each! { a_left Mile { 1 } a_right Foot { 2 } }
pub fn from_one_macro() -> i64 {
    let _on = on("from_one_macro");
    a_left() + a_right()
}

impl fmt::Display for Mile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _on = on("Mile::fmt");
        f.write_str("mile")
    }
}
/// `to_string` of a parameter's value runs its `fmt`.
fn shown<T: fmt::Display>(t: T) -> String {
    let _on = on("shown");
    t.to_string()
}
pub fn shown_over_a_parameter() -> String {
    let _on = on("shown_over_a_parameter");
    shown(Mile(1))
}
