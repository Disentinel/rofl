//! A type's parameter bound where the value is made: deep in an argument, by a `&` of a `&`, by the `&mut` itself.
use crate::rec::on;
use std::collections::HashMap;

trait Tone {
    fn hue(&self) -> i64;
    fn deepen(&mut self) -> i64;
}
struct Red(i64);
impl Tone for Red {
    fn hue(&self) -> i64 {
        let _on = on("Red::hue");
        self.0
    }
    fn deepen(&mut self) -> i64 {
        let _on = on("Red::deepen");
        self.0 += 1;
        self.hue()
    }
}
struct Blue;
impl Tone for Blue {
    fn hue(&self) -> i64 {
        let _on = on("Blue::hue");
        2
    }
    fn deepen(&mut self) -> i64 {
        let _on = on("Blue::deepen");
        3
    }
}

/// The parameter stands three deep in what is handed.
fn first_deep<T>(all: HashMap<i64, Vec<Option<T>>>) -> Option<T> {
    let _on = on("first_deep");
    all.into_values().flatten().flatten().next()
}
pub fn three_deep() -> i64 {
    let _on = on("three_deep");
    let mut all = HashMap::new();
    all.insert(1, vec![Some(Red(4))]);
    first_deep(all).map_or(0, |c| c.hue())
}

/// `impl Tone for &mut T`: in a `fn(&mut self)` a `&self` function is asked of the `&mut` first.
impl<T: Tone> Tone for &mut T {
    fn hue(&self) -> i64 {
        let _on = on("lent_mut::hue");
        (**self).hue()
    }
    fn deepen(&mut self) -> i64 {
        let _on = on("lent_mut::deepen");
        (**self).deepen()
    }
}

/// A name a pattern takes out of a lent value is a `&`, and `&name` a `&` of a `&`.
trait Shade {
    fn dark(&self) -> bool;
}
impl Shade for Blue {
    fn dark(&self) -> bool {
        let _on = on("Blue::dark");
        true
    }
}
impl<S: Shade> Shade for &S {
    fn dark(&self) -> bool {
        let _on = on("lent::dark");
        (**self).dark()
    }
}
fn is_dark<S: Shade>(s: &S) -> bool {
    let _on = on("is_dark");
    s.dark()
}
struct Pot {
    paint: Blue,
}
pub fn a_lent_name_lent_again(n: i64) -> bool {
    let _on = on("a_lent_name_lent_again");
    let pot = &Pot { paint: Blue };
    let Pot { paint } = pot;
    n > 0 && is_dark(&paint)
}

/// A boxed trait of any lifetime, by the name the crate gives it.
trait Drip<'a> {
    fn drop_of(&'a self) -> i64;
}
impl<'a> Drip<'a> for Pot {
    fn drop_of(&'a self) -> i64 {
        let _on = on("Pot::drop_of");
        self.paint.hue()
    }
}
type Dripping<'p> = Box<dyn for<'a> Drip<'a> + 'p>;
struct Shelf<'p> {
    pots: Vec<Dripping<'p>>,
}
pub fn of_any_lifetime() -> i64 {
    let _on = on("of_any_lifetime");
    let shelf = Shelf { pots: vec![Box::new(Pot { paint: Blue })] };
    shelf.pots[0].drop_of() + Red(1).deepen() + Blue.deepen()
}
