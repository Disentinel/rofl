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

/// One number behind another: `<T::Place as Place>::Unit` is what this T reaches, not every Unit of the crate.
pub trait Unit {
    fn say(self) -> i64;
}
pub struct Metre(i64);
pub struct Mile(i64);
impl Unit for Metre {
    fn say(self) -> i64 {
        let _on = on("Metre::say");
        self.0
    }
}
impl Unit for Mile {
    fn say(self) -> i64 {
        let _on = on("Mile::say");
        self.0 * 1609
    }
}
pub trait Place {
    type Unit: Unit;
    fn far(&self) -> Self::Unit;
    fn turned(&self, f: impl Fn(Self::Unit) -> i64) -> i64 {
        let _on = on("Place::turned");
        f(self.far())
    }
    fn told(&self) -> i64 {
        let _on = on("Place::told");
        self.turned(told_by_name)
    }
}
fn told_by_name<U: Unit>(u: U) -> i64 {
    let _on = on("told_by_name");
    u.say()
}
pub struct Town;
impl Place for Town {
    type Unit = Metre;
    fn far(&self) -> Metre {
        let _on = on("Town::far");
        Metre(3)
    }
}
pub struct Port;
impl Place for Port {
    type Unit = Mile;
    fn far(&self) -> Mile {
        let _on = on("Port::far");
        Mile(1)
    }
}
pub trait Has {
    type Place: Place;
    fn place(&self) -> Self::Place;
}
pub struct Shop;
impl Has for Shop {
    type Place = Town;
    fn place(&self) -> Town {
        let _on = on("Shop::place");
        Town
    }
}
pub struct Dock;
impl Has for Dock {
    type Place = Port;
    fn place(&self) -> Port {
        let _on = on("Dock::place");
        Port
    }
}
fn further<T: Has>(t: &T, u: <T::Place as Place>::Unit) -> i64 {
    let _on = on("further");
    let _ = t.place();
    u.say()
}
fn nearer<T: Has>(t: &T, u: <T::Place as Place>::Unit) -> i64 {
    let _on = on("nearer");
    let _ = t.place();
    u.say()
}
pub fn one_behind_another() -> i64 {
    let _on = on("one_behind_another");
    further(&Shop, Metre(1))
}
pub fn the_other_behind_another() -> i64 {
    let _on = on("the_other_behind_another");
    nearer(&Dock, Mile(1))
}
pub fn a_generic_handed_by_its_name() -> i64 {
    let _on = on("a_generic_handed_by_its_name");
    Town.told()
}
