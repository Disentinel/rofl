//! What is a type and what is a reference to it: which `impl` runs, and where a `Deref` steps in by itself.
use crate::rec::on;
use std::borrow::Borrow;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ops::{Add, Deref, Index, IndexMut};

trait Left {
    fn left(&self) -> usize;
}
impl<T: Left + ?Sized> Left for &mut T {
    fn left(&self) -> usize {
        let _on = on("lent_mut::left");
        (**self).left()
    }
}
impl Left for &[u8] {
    fn left(&self) -> usize {
        let _on = on("list::left");
        self.len()
    }
}
fn asks<B: Left>(b: B) -> usize {
    let _on = on("asks");
    b.left()
}
pub fn a_slice_lent_to_be_written() -> usize {
    let _on = on("a_slice_lent_to_be_written");
    let mut s = &b"hello"[..];
    asks(&mut s)
}

struct Text(String);
impl Deref for Text {
    type Target = str;
    fn deref(&self) -> &str {
        let _on = on("Text::deref");
        &self.0
    }
}
impl Text {
    fn cut(&mut self, at: usize) -> usize {
        let _on = on("Text::cut");
        self.0.split_off(at).len()
    }
}
enum Leaf {
    Full(Text),
    Bare,
}
fn half(text: &str) -> usize {
    let _on = on("half");
    text.len() / 2
}
impl Leaf {
    fn split(&mut self) -> usize {
        let _on = on("Leaf::split");
        match *self {
            Leaf::Full(ref mut text) => {
                let at = half(text);
                text.cut(at)
            }
            Leaf::Bare => 0,
        }
    }
}
pub fn a_text_out_of_a_pattern() -> usize {
    let _on = on("a_text_out_of_a_pattern");
    Leaf::Full(Text("abcd".into())).split() + Leaf::Bare.split()
}

struct Boxed<A>(A);
impl<A> Deref for Boxed<A> {
    type Target = A;
    fn deref(&self) -> &A {
        let _on = on("Boxed::deref");
        &self.0
    }
}
trait Keyed {
    type Key;
    fn by_key<Q: Ord + ?Sized>(&self, q: &Q) -> Ordering
    where
        Self::Key: Borrow<Q>;
}
impl<A: Ord> Keyed for Boxed<A> {
    type Key = A;
    fn by_key<Q: Ord + ?Sized>(&self, q: &Q) -> Ordering
    where
        Self::Key: Borrow<Q>,
    {
        let _on = on("Boxed::by_key");
        Self::Key::borrow(self).cmp(q)
    }
}
pub fn a_key_of_a_box() -> bool {
    let _on = on("a_key_of_a_box");
    Boxed(1).by_key(&2) == Ordering::Less
}

struct Sum(i64);
impl Add<Sum> for Sum {
    type Output = Sum;
    fn add(self, r: Sum) -> Sum {
        let _on = on("Sum::add_own");
        Sum(self.0 + r.0)
    }
}
impl<'a> Add<&'a Sum> for Sum {
    type Output = Sum;
    fn add(self, r: &'a Sum) -> Sum {
        let _on = on("Sum::add_lent");
        Sum(self.0 + r.0)
    }
}
fn over_own(all: impl Iterator<Item = Sum>) -> Sum {
    let _on = on("over_own");
    all.fold(Sum(0), |a, b| a + b)
}
fn over_lent<'a>(all: impl Iterator<Item = &'a Sum>) -> Sum {
    let _on = on("over_lent");
    all.fold(Sum(0), |a, b| a + b)
}
pub fn a_sum_of_what_is_lent() -> i64 {
    let _on = on("a_sum_of_what_is_lent");
    over_lent([Sum(1), Sum(2)].iter()).0 + over_own([Sum(3)].into_iter()).0
}

struct Raw<'a>(&'a str);
impl<'b> PartialEq<&'b str> for Raw<'_> {
    fn eq(&self, other: &&'b str) -> bool {
        let _on = on("Raw::eq_lent");
        self.0 == *other
    }
}
impl PartialEq<str> for Raw<'_> {
    fn eq(&self, other: &str) -> bool {
        let _on = on("Raw::eq_text");
        PartialEq::<&str>::eq(self, &other)
    }
}
pub fn by_the_other_impl() -> bool {
    let _on = on("by_the_other_impl");
    Raw("a") == *"a"
}

struct At(usize);
struct Turn(u32);
impl Turn {
    fn next(&self) -> u32 {
        let _on = on("Turn::next");
        self.0
    }
}
impl Index<At> for Vec<Turn> {
    type Output = Turn;
    fn index(&self, i: At) -> &Turn {
        let _on = on("Vec::index");
        &self[i.0]
    }
}
impl IndexMut<At> for Vec<Turn> {
    fn index_mut(&mut self, i: At) -> &mut Turn {
        let _on = on("Vec::index_mut");
        &mut self[i.0]
    }
}
struct Dial {
    turns: Vec<Turn>,
}
impl Dial {
    fn step(&mut self) -> u32 {
        let _on = on("Dial::step");
        self.turns[At(0)].next()
    }
    fn write(&mut self) {
        let _on = on("Dial::write");
        self.turns[At(0)] = Turn(5);
    }
}
pub fn an_element_only_read() -> i64 {
    let _on = on("an_element_only_read");
    let mut dial = Dial { turns: vec![Turn(4)] };
    dial.write();
    dial.step() as i64
}

trait Tell {
    fn tell(&self) -> usize;
}
struct Name;
impl Tell for Name {
    fn tell(&self) -> usize {
        let _on = on("Name::tell");
        1
    }
}
struct Book<K, V>(BTreeMap<K, V>);
impl<K, V: Tell> Tell for Book<K, V> {
    fn tell(&self) -> usize {
        let _on = on("Book::tell");
        let mut n = 0;
        for (_, v) in &self.0 {
            n += v.tell();
        }
        n
    }
}
pub fn a_pair_of_a_map_it_holds() -> usize {
    let _on = on("a_pair_of_a_map_it_holds");
    let held: BTreeMap<u8, Name> = BTreeMap::from([(1, Name)]);
    Book(held).tell()
}
