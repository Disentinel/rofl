//! One trait written for several types, lent and whole: which impl runs is said by both types on the line.
use crate::rec::on;
use std::ops::{Bound, Div, Index, Neg, Range, RangeFull};

pub struct Row(u8);
macro_rules! same { ($($l:ty, $r:ty, $name:literal);+) => { $(
    impl PartialEq<$r> for $l { fn eq(&self, _o: &$r) -> bool { let _on = on($name); true } }
)+ } }
same!(Row, Row, "Row::eq"; &Row, Row, "Row::eq_lent_whole"; &mut Row, Row, "Row::eq_mut_whole"; Row, &Row, "Row::eq_whole_lent"; Row, &mut Row, "Row::eq_whole_mut");
fn lent(r: &Row) -> &Row {
    let _on = on("lent");
    r
}
fn whole() -> Row {
    let _on = on("whole");
    Row(1)
}
pub fn compared_whole_and_lent() -> i64 {
    let _on = on("compared_whole_and_lent");
    let r = Row(2);
    (whole() == lent(&r)) as i64
}
pub fn compared_lent_and_whole() -> i64 {
    let _on = on("compared_lent_and_whole");
    let r = Row(2);
    (lent(&r) == whole()) as i64
}
pub fn compared_both_lent() -> i64 {
    let _on = on("compared_both_lent");
    let r = Row(2);
    (lent(&r) == lent(&r)) as i64
}
fn read(n: u8) -> Result<Row, String> {
    let _on = on("read");
    Ok(Row(n))
}
pub fn compared_once_unwrapped() -> i64 {
    let _on = on("compared_once_unwrapped");
    let r = read(1).unwrap();
    (r == whole()) as i64
}

pub struct Cells([u8; 2]);
impl Index<RangeFull> for Cells {
    type Output = [u8];
    fn index(&self, _r: RangeFull) -> &[u8] {
        let _on = on("Cells::index_full");
        &self.0
    }
}
impl Index<Range<usize>> for Cells {
    type Output = [u8];
    fn index(&self, r: Range<usize>) -> &[u8] {
        let _on = on("Cells::index_range");
        &self.0[r]
    }
}
impl Index<(Bound<usize>, Bound<usize>)> for Cells {
    type Output = [u8];
    fn index(&self, r: (Bound<usize>, Bound<usize>)) -> &[u8] {
        let _on = on("Cells::index_pair");
        &self.0[r]
    }
}
pub fn cut_by_all() -> i64 {
    let _on = on("cut_by_all");
    Cells([1, 2])[..].len() as i64
}
pub fn cut_by_a_pair() -> i64 {
    let _on = on("cut_by_a_pair");
    let b = (Bound::Excluded(0), Bound::Unbounded);
    Cells([1, 2])[b].len() as i64
}

#[derive(Clone)]
pub struct Sum(i64);
macro_rules! parted { ($($t:ty, $whole:literal, $lent:literal);+) => { $(
    impl Div<$t> for Sum { type Output = Sum; fn div(self, _d: $t) -> Sum { let _on = on($whole); self } }
    impl Div<&$t> for Sum { type Output = Sum; fn div(self, _d: &$t) -> Sum { let _on = on($lent); self } }
)+ } }
parted!(u8, "Sum::div_u8", "Sum::div_lent_u8"; f32, "Sum::div_f32", "Sum::div_lent_f32"; f64, "Sum::div_f64", "Sum::div_lent_f64");
impl Neg for Sum {
    type Output = Sum;
    fn neg(self) -> Sum {
        let _on = on("Sum::neg");
        Sum(-self.0)
    }
}
impl Neg for &Sum {
    type Output = Sum;
    fn neg(self) -> Sum {
        let _on = on("Sum::neg_lent");
        Sum(-self.0)
    }
}
fn told(s: Sum) -> i64 {
    let _on = on("told");
    s.0
}
pub fn parted_by_a_number() -> i64 {
    let _on = on("parted_by_a_number");
    let by = 1.5;
    told(Sum(3) / by)
}
pub fn parted_by_a_whole_number() -> i64 {
    let _on = on("parted_by_a_whole_number");
    told(Sum(3) / 2)
}
pub fn parted_by_a_name() -> i64 {
    let _on = on("parted_by_a_name");
    (Sum(3) / f32::INFINITY).0
}
pub fn turned_whole_and_lent() -> i64 {
    let _on = on("turned_whole_and_lent");
    let s = Sum(3);
    (-&s).0
}

pub enum Any {
    Whole(i64),
    Many(Vec<Any>),
    Pairs(Vec<(Any, Any)>),
}
impl From<i32> for Any {
    fn from(v: i32) -> Self {
        let _on = on("Any::from");
        Any::Whole(v as i64)
    }
}
impl<T: Into<Any>> FromIterator<T> for Any {
    fn from_iter<I: IntoIterator<Item = T>>(i: I) -> Self {
        let _on = on("Any::from_ones");
        let mut many = Vec::new();
        for v in i {
            many.push(v.into());
        }
        Any::Many(many)
    }
}
impl<K: Into<Any>, V: Into<Any>> FromIterator<(K, V)> for Any {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(i: I) -> Self {
        let _on = on("Any::from_pairs");
        let mut pairs = Vec::new();
        for (k, v) in i {
            pairs.push((k.into(), v.into()));
        }
        Any::Pairs(pairs)
    }
}
impl Any {
    fn size(&self) -> i64 {
        let _on = on("Any::size");
        match self {
            Any::Whole(n) => *n,
            Any::Many(v) => v.len() as i64,
            Any::Pairs(v) => v.len() as i64,
        }
    }
}
pub fn gathered_from_pairs() -> i64 {
    let _on = on("gathered_from_pairs");
    Any::from_iter([(1i32, 2i32)]).size()
}
pub fn gathered_from_ones() -> i64 {
    let _on = on("gathered_from_ones");
    Any::from_iter([1i32, 2]).size()
}

pub struct Here;
pub struct There;
pub struct Day<Z>(i64, Z);
impl From<i64> for Day<Here> {
    fn from(n: i64) -> Self {
        let _on = on("Day::from_here");
        Day(n, Here)
    }
}
impl From<i64> for Day<There> {
    fn from(n: i64) -> Self {
        let _on = on("Day::from_there");
        Day(n, There)
    }
}
pub fn made_for_the_type_named() -> i64 {
    let _on = on("made_for_the_type_named");
    Day::<There>::from(4).0
}

pub trait Halved {
    fn from_bits(n: u32) -> f32;
}
impl Halved for f32 {
    fn from_bits(n: u32) -> f32 {
        let _on = on("Halved::from_bits");
        n as f32 / 2.0
    }
}
pub fn the_type_s_own_first() -> i64 {
    let _on = on("the_type_s_own_first");
    f32::from_bits(0) as i64
}
pub fn the_trait_s_when_named() -> i64 {
    let _on = on("the_trait_s_when_named");
    <f32 as Halved>::from_bits(4) as i64
}
