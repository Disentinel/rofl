//! WHAT MAY FAIL, one way of Rust a function. Each is run; what it gave back, or the line it panicked at, is the truth.
use crate::rec::on;
use std::fs;
use std::panic::catch_unwind;

#[derive(Debug)]
pub struct Bad(pub String);
impl From<std::num::ParseIntError> for Bad {
    fn from(e: std::num::ParseIntError) -> Bad {
        let _on = on("Bad::from");
        Bad(e.to_string())
    }
}

fn number(s: &str) -> Result<i64, Bad> {
    let _on = on("number");
    let n: i64 = s.parse()?;
    if n < 0 {
        return Err(Bad("negative".into()));
    }
    Ok(n)
}
/// `?` carries the error of a call up.
pub fn passed_up() -> Result<i64, Bad> {
    let _on = on("passed_up");
    let n = number("no")?;
    Ok(n + 1)
}
/// It is looked at here and goes no further.
pub fn handled() -> i64 {
    let _on = on("handled");
    match number("no") {
        Ok(n) => n,
        Err(_) => 0,
    }
}
/// `None` leaves through `?` as an error does.
pub fn first_of(xs: &[i64]) -> Option<i64> {
    let _on = on("first_of");
    let x = xs.first()?;
    Some(x + 1)
}
pub fn nothing_there() -> Option<i64> {
    let _on = on("nothing_there");
    first_of(&[])
}
/// None turned into an error.
pub fn turned() -> Result<i64, Bad> {
    let _on = on("turned");
    first_of(&[]).ok_or(Bad("empty".into()))
}
/// Through the methods of the library.
pub fn mapped() -> Result<String, String> {
    let _on = on("mapped");
    number("-1").map(|n| n.to_string()).map_err(|e| e.0)
}
/// From the disk, and passed up.
pub fn no_such_file() -> Result<String, std::io::Error> {
    let _on = on("no_such_file");
    fs::read_to_string("/no/such/file")
}
/// The disk's error is lost: the answer is the empty text.
pub fn lost() -> usize {
    let _on = on("lost");
    fs::read_to_string("/no/such/file").unwrap_or_default().len()
}

// ---------------------------------------------------------------- panics
pub fn unwrapped() -> i64 {
    let _on = on("unwrapped");
    first_of(&[]).unwrap()
}
pub fn file_unwrapped() -> String {
    let _on = on("file_unwrapped");
    fs::read_to_string("/no/such/file").unwrap()
}
pub fn asserted(n: i64) -> i64 {
    let _on = on("asserted");
    assert!(n > 0, "not positive");
    n
}
/// The panic of a call climbs.
pub fn below() -> i64 {
    let _on = on("below");
    asserted(0) + 1
}
pub fn past_the_end(xs: &[i64], i: usize) -> i64 {
    let _on = on("past_the_end");
    xs[i]
}
pub fn by_zero(a: i64, b: i64) -> i64 {
    let _on = on("by_zero");
    a / b
}
/// And ends at `catch_unwind`.
pub fn caught() -> bool {
    let _on = on("caught");
    catch_unwind(|| asserted(0)).is_err()
}
/// No failure of this can reach the unwrap: the text is a number.
pub fn sure() -> i64 {
    let _on = on("sure");
    Some(7).unwrap()
}

// ---------------------------------------------------------------- a function handed on, and its error
fn each(xs: &[i64], f: impl Fn(i64) -> Result<i64, Bad>) -> Result<i64, Bad> {
    let _on = on("each");
    let mut n = 0;
    for x in xs {
        n += f(*x)?;
    }
    Ok(n)
}
fn wrong(x: i64) -> Result<i64, Bad> {
    let _on = on("wrong");
    Err(Bad(x.to_string()))
}
fn right(x: i64) -> Result<i64, Bad> {
    let _on = on("right");
    Ok(x)
}
/// The error of the closure this call hands.
pub fn handed_a_failing_one() -> Result<i64, Bad> {
    let _on = on("handed_a_failing_one");
    each(&[1], |_| Err(Bad("no".into())))
}
/// And no other call's.
pub fn handed_a_good_one() -> Result<i64, Bad> {
    let _on = on("handed_a_good_one");
    each(&[1], |x| Ok(x + 1))
}
pub fn handed_by_name() -> Result<i64, Bad> {
    let _on = on("handed_by_name");
    each(&[1], wrong)
}
pub fn handed_a_good_one_by_name() -> Result<i64, Bad> {
    let _on = on("handed_a_good_one_by_name");
    each(&[1], right)
}
fn through(f: impl Fn(i64) -> Result<i64, Bad>) -> Result<i64, Bad> {
    let _on = on("through");
    each(&[1, 2], f)
}
/// Through a function that hands it further.
pub fn handed_twice() -> Result<i64, Bad> {
    let _on = on("handed_twice");
    through(|_| Err(Bad("deep".into())))
}
pub fn handed_twice_and_good() -> Result<i64, Bad> {
    let _on = on("handed_twice_and_good");
    through(Ok)
}
