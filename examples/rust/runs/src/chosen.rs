//! Which impl runs is said by what the argument is: a Cow, a String, a slice, lent or whole; and a walk within a walk.
use crate::rec::on;
use std::borrow::Cow;
use std::cmp::Ordering;
use std::ops::{AddAssign, BitAnd, BitAndAssign, Mul};

pub struct Rope(String);
impl PartialEq<str> for Rope {
    fn eq(&self, o: &str) -> bool {
        let _on = on("Rope::eq_str");
        self.0 == o
    }
}
impl<'a> PartialEq<&'a str> for Rope {
    fn eq(&self, o: &&'a str) -> bool {
        let _on = on("Rope::eq_lent");
        self.0 == *o
    }
}
impl<'a> PartialEq<Cow<'a, str>> for Rope {
    fn eq(&self, o: &Cow<'a, str>) -> bool {
        let _on = on("Rope::eq_cow");
        self.0.as_str() == &o[..]
    }
}
impl<'a> From<&'a Rope> for Cow<'a, str> {
    fn from(r: &'a Rope) -> Self {
        let _on = on("Cow::from_rope");
        Cow::Borrowed(&r.0)
    }
}
pub fn a_cow_beside_a_text() -> i64 {
    let _on = on("a_cow_beside_a_text");
    let r = Rope("a".into());
    let cow: Cow<str> = (&r).into();
    (r == cow) as i64
}

pub enum Fault {
    Io(String),
    Said(String),
    Lent(usize),
}
impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Self {
        let _on = on("Fault::from_io");
        Fault::Io(e.to_string())
    }
}
impl From<std::fmt::Error> for Fault {
    fn from(e: std::fmt::Error) -> Self {
        let _on = on("Fault::from_fmt");
        Fault::Io(e.to_string())
    }
}
impl From<String> for Fault {
    fn from(e: String) -> Self {
        let _on = on("Fault::from_string");
        Fault::Said(e)
    }
}
impl<'a> From<&'a str> for Fault {
    fn from(e: &'a str) -> Self {
        let _on = on("Fault::from_str");
        Fault::Lent(e.len())
    }
}
impl From<std::ffi::OsString> for Fault {
    fn from(e: std::ffi::OsString) -> Self {
        let _on = on("Fault::from_os");
        Fault::Lent(e.len())
    }
}
impl Fault {
    fn len(&self) -> i64 {
        let _on = on("Fault::len");
        match self {
            Fault::Io(s) | Fault::Said(s) => s.len() as i64,
            Fault::Lent(n) => *n as i64,
        }
    }
}
pub fn an_error_by_its_whole_path() -> i64 {
    let _on = on("an_error_by_its_whole_path");
    Fault::from(std::io::Error::new(std::io::ErrorKind::InvalidData, "xy")).len()
}
pub fn a_text_made_owned() -> i64 {
    let _on = on("a_text_made_owned");
    Fault::from("abc".to_owned()).len()
}
fn unreadable() -> std::ffi::OsString {
    let _on = on("unreadable");
    std::os::unix::ffi::OsStringExt::from_vec(vec![0xff])
}
pub fn a_name_that_is_no_text() -> i64 {
    let _on = on("a_name_that_is_no_text");
    Fault::from(unreadable().into_string().unwrap_err()).len()
}

pub enum Value {
    Seq(i64),
}
impl<'a, T: Clone> From<&'a [T]> for Value {
    fn from(v: &'a [T]) -> Self {
        let _on = on("Value::from_slice");
        Value::Seq(v.len() as i64)
    }
}
impl<T> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Self {
        let _on = on("Value::from_vec");
        Value::Seq(10 * v.len() as i64)
    }
}
pub fn a_slice_beside_a_list() -> i64 {
    let _on = on("a_slice_beside_a_list");
    let Value::Seq(a) = Value::from([1i64, 2].as_slice());
    let Value::Seq(b) = Value::from(vec![1i64]);
    a + b
}
pub struct Bytes(usize);
impl From<&'static [u8]> for Bytes {
    fn from(v: &'static [u8]) -> Self {
        let _on = on("Bytes::from_slice");
        Bytes(v.len())
    }
}
impl From<Vec<u8>> for Bytes {
    fn from(v: Vec<u8>) -> Self {
        let _on = on("Bytes::from_vec");
        Bytes::from(v.into_boxed_slice())
    }
}
impl From<Box<[u8]>> for Bytes {
    fn from(v: Box<[u8]>) -> Self {
        let _on = on("Bytes::from_box");
        Bytes(v.len())
    }
}
pub fn a_box_beside_a_list() -> i64 {
    let _on = on("a_box_beside_a_list");
    Bytes::from(vec![1u8, 2]).0 as i64
}

#[derive(Clone)]
pub struct Dec(i64);
#[derive(Clone)]
pub struct Big(i64);
pub struct DecRef(i64);
impl<'a> From<&'a Dec> for DecRef {
    fn from(d: &'a Dec) -> Self {
        let _on = on("DecRef::from_dec");
        DecRef(d.0)
    }
}
impl<'a> From<&'a Big> for DecRef {
    fn from(d: &'a Big) -> Self {
        let _on = on("DecRef::from_big");
        DecRef(d.0)
    }
}
impl<N: Into<DecRef>> Mul<N> for Dec {
    type Output = Dec;
    fn mul(self, r: N) -> Dec {
        let _on = on("Dec::mul_any");
        Dec(self.0 * r.into().0)
    }
}
impl Mul<Big> for Dec {
    type Output = Dec;
    fn mul(self, r: Big) -> Dec {
        let _on = on("Dec::mul_big");
        Dec(self.0 * r.0)
    }
}
impl Mul<Big> for &Dec {
    type Output = Dec;
    fn mul(self, r: Big) -> Dec {
        let _on = on("Dec::lent_mul_big");
        Dec(self.0 * r.0)
    }
}
macro_rules! turned {
    ($name:literal: impl $trait:ident<$t1:ty>::$method:ident for $t2:ty) => {
        impl $trait<$t1> for $t2 {
            type Output = Dec;
            fn $method(self, rhs: $t1) -> Self::Output {
                let _on = on($name);
                $trait::$method(rhs, self)
            }
        }
    };
}
turned!("Big::mul_dec": impl Mul<Dec>::mul for Big);
turned!("Big::mul_lent_dec": impl Mul<&Dec>::mul for Big);
turned!("Big::lent_mul_dec": impl Mul<Dec>::mul for &Big);
pub fn an_operator_called_by_a_macro() -> i64 {
    let _on = on("an_operator_called_by_a_macro");
    let (a, b) = (Dec(2), Big(3));
    let x: Dec = b.clone() * &a;
    let y: Dec = &b * a.clone();
    let z: Dec = b * a;
    x.0 + y.0 + z.0
}
impl AddAssign<Dec> for Dec {
    fn add_assign(&mut self, r: Dec) {
        let _on = on("Dec::add_dec");
        self.0 += r.0
    }
}
impl<N: Into<DecRef>> AddAssign<N> for Dec {
    fn add_assign(&mut self, r: N) {
        let _on = on("Dec::add_any");
        self.0 += r.into().0
    }
}
pub fn added_whole_and_lent() -> i64 {
    let _on = on("added_whole_and_lent");
    let (mut a, b) = (Dec(1), Dec(2));
    a += &b;
    a += b;
    a.0
}

pub struct Bits(u8);
pub struct Holder(Bits);
impl Holder {
    fn bits_mut(&mut self) -> &mut Bits {
        let _on = on("Holder::bits_mut");
        &mut self.0
    }
}
impl BitAndAssign<Holder> for Bits {
    fn bitand_assign(&mut self, r: Holder) {
        let _on = on("Bits::and_holder");
        self.0 &= r.0 .0
    }
}
impl BitAndAssign<&Holder> for Bits {
    fn bitand_assign(&mut self, r: &Holder) {
        let _on = on("Bits::and_lent_holder");
        self.0 &= r.0 .0
    }
}
impl<Rhs> BitAnd<Rhs> for Holder
where
    Bits: BitAndAssign<Rhs>,
{
    type Output = Self;
    fn bitand(mut self, r: Rhs) -> Self {
        let _on = on("Holder::and");
        self &= r;
        self
    }
}
impl<Rhs> BitAndAssign<Rhs> for Holder
where
    Bits: BitAndAssign<Rhs>,
{
    fn bitand_assign(&mut self, r: Rhs) {
        let _on = on("Holder::and_assign");
        *self.bits_mut() &= r;
    }
}
pub fn by_the_bound_of_the_holder() -> i64 {
    let _on = on("by_the_bound_of_the_holder");
    let x = Holder(Bits(7)) & Holder(Bits(5));
    x.0 .0 as i64
}

#[derive(PartialEq)]
pub struct Row(i64);
impl PartialOrd<Row> for Row {
    fn partial_cmp(&self, o: &Row) -> Option<Ordering> {
        let _on = on("Row::partial_cmp");
        self.0.partial_cmp(&o.0)
    }
}
impl PartialEq<Row> for &Row {
    fn eq(&self, o: &Row) -> bool {
        self.0 == o.0
    }
}
impl PartialOrd<Row> for &Row {
    fn partial_cmp(&self, o: &Row) -> Option<Ordering> {
        let _on = on("Row::lent_partial_cmp");
        self.0.partial_cmp(&o.0)
    }
}
impl Row {
    fn before(&self, o: &Row) -> bool {
        let _on = on("Row::before");
        self.partial_cmp(o) == Some(Ordering::Less)
    }
}
pub fn met_behind_its_lending() -> i64 {
    let _on = on("met_behind_its_lending");
    Row(1).before(&Row(2)) as i64
}

pub struct Pairs<I, J>
where
    I: Iterator,
{
    a: I,
    cur: Option<I::Item>,
    b: J,
    again: J,
}
impl<I, J> Iterator for Pairs<I, J>
where
    I: Iterator,
    J: Clone + Iterator,
    I::Item: Clone,
{
    type Item = (I::Item, J::Item);
    fn next(&mut self) -> Option<Self::Item> {
        let _on = on("Pairs::next");
        if self.cur.is_none() {
            self.cur = self.a.next();
        }
        match self.b.next() {
            Some(y) => self.cur.clone().map(|x| (x, y)),
            None => {
                self.b = self.again.clone();
                self.cur = self.a.next();
                let y = self.b.next()?;
                self.cur.clone().map(|x| (x, y))
            }
        }
    }
}
pub trait Tools: Iterator {
    fn pairs<J>(self, other: J) -> Pairs<Self, J::IntoIter>
    where
        Self: Sized,
        Self::Item: Clone,
        J: IntoIterator,
        J::IntoIter: Clone,
    {
        let _on = on("Tools::pairs");
        let b = other.into_iter();
        Pairs {
            a: self,
            cur: None,
            b: b.clone(),
            again: b,
        }
    }
}
impl<T: Iterator> Tools for T {}
pub struct Flat<I> {
    walk: I,
}
impl<I, A, B, C> Iterator for Flat<I>
where
    I: Iterator<Item = ((A, B), C)>,
{
    type Item = (A, B, C);
    fn next(&mut self) -> Option<Self::Item> {
        let _on = on("Flat::next");
        self.walk.next().map(|((a, b), c)| (a, b, c))
    }
}
pub fn flat<I: IntoIterator>(it: I) -> Flat<I::IntoIter> {
    let _on = on("flat");
    Flat { walk: it.into_iter() }
}
pub fn a_walk_within_a_walk() -> i64 {
    let _on = on("a_walk_within_a_walk");
    let mut n = 0;
    let within = Tools::pairs(IntoIterator::into_iter(Tools::pairs(0..2i64, 0..2i64)), 0..2i64);
    for (x, y, z) in flat(within) {
        n += x * 4 + y * 2 + z;
    }
    n
}

pub struct Upto<'a, F>(&'a mut F, i64);
impl<'a, F: FnMut(i64) -> bool> Iterator for Upto<'a, F> {
    type Item = i64;
    fn next(&mut self) -> Option<i64> {
        let _on = on("Upto::next");
        self.1 += 1;
        if (self.0)(self.1) {
            Some(self.1)
        } else {
            None
        }
    }
}
fn upto<'a, F: FnMut(i64) -> bool>(f: &'a mut F) -> Option<impl Iterator<Item = i64> + 'a> {
    let _on = on("upto");
    Some(Upto(f, 0))
}
pub fn a_walk_promised_in_an_option() -> i64 {
    let _on = on("a_walk_promised_in_an_option");
    let mut f = |x| x < 3;
    let mut w = upto(&mut f).unwrap();
    w.next().unwrap_or(0)
}

pub struct Slot(i64);
impl Slot {
    fn read(&self) -> i64 {
        let _on = on("Slot::read");
        self.0
    }
}
pub fn taken_out_unchecked() -> i64 {
    let _on = on("taken_out_unchecked");
    let r: Result<Slot, ()> = Ok(Slot(4));
    let s = unsafe { r.unwrap_unchecked() };
    s.read()
}
