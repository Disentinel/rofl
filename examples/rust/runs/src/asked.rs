//! What a method is asked of: the reference that is written, and a trait the file can see.
use crate::asked_far;
use crate::rec::on;

/// A method that takes `self`: on a `w: &W` it is what the `&` answers, and that asks W.
pub trait Walk {
    fn steps(self) -> i64;
}
pub struct Road;
impl Walk for &Road {
    fn steps(self) -> i64 {
        let _on = on("Road::steps");
        2
    }
}
impl<W: Walk + Copy> Walk for &W {
    fn steps(self) -> i64 {
        let _on = on("lent::steps");
        (*self).steps()
    }
}
fn walk<W: Walk + Copy>(w: &W) -> i64 {
    let _on = on("walk");
    w.steps()
}
pub fn by_the_reference() -> i64 {
    let _on = on("by_the_reference");
    walk(&&Road)
}

/// `self: &Self` is `&self`, and what comes after it is the first argument.
#[allow(clippy::needless_arbitrary_self_type)]
pub trait Weigh {
    fn weigh(self: &Self, by: Kilo) -> i64;
}
pub struct Kilo(i64);
impl Kilo {
    fn grams(&self) -> i64 {
        let _on = on("Kilo::grams");
        self.0 * 1000
    }
}
impl Weigh for Road {
    fn weigh(self: &Self, by: Kilo) -> i64 {
        let _on = on("Road::weigh");
        by.grams() + self.length()
    }
}
impl Road {
    fn length(&self) -> i64 {
        let _on = on("Road::length");
        1
    }
}
pub fn a_self_with_its_type() -> i64 {
    let _on = on("a_self_with_its_type");
    Road.weigh(Kilo(1))
}

/// Two traits have a `rank`; the other is of a file that is not brought in here.
pub trait Near {
    fn rank(&self, n: i64) -> i64;
}
impl Near for asked_far::Dot {
    fn rank(&self, n: i64) -> i64 {
        let _on = on("near_rank");
        n
    }
}
pub fn a_trait_in_sight() -> i64 {
    let _on = on("a_trait_in_sight");
    asked_far::Dot.rank(1)
}
