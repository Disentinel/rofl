//! Two of one name under `#[cfg]`: the call runs the one of the crate's default build (its Cargo.toml: `quick` is on).
use crate::rec::on;

#[cfg(feature = "quick")]
fn way() -> i64 {
    let _on = on("quick_way");
    1
}
#[cfg(not(feature = "quick"))]
fn way() -> i64 {
    let _on = on("slow_way");
    2
}
pub fn by_a_feature() -> i64 {
    let _on = on("by_a_feature");
    way()
}

pub struct Tree;
impl Tree {
    #[cfg(not(debug_assertions))]
    fn check(&self) -> i64 {
        let _on = on("Tree::no_check");
        0
    }
    #[cfg(debug_assertions)]
    fn check(&self) -> i64 {
        let _on = on("Tree::check");
        1
    }
}
pub fn by_the_build() -> i64 {
    let _on = on("by_the_build");
    Tree.check()
}

mod wide {
    use crate::rec::on;
    pub fn room() -> i64 {
        let _on = on("wide::room");
        64
    }
}
mod tight {
    #![allow(dead_code)]
    use crate::rec::on;
    pub fn room() -> i64 {
        let _on = on("tight::room");
        16
    }
}
#[cfg(not(any(feature = "tight", feature = "bare")))]
use self::wide::*;
#[cfg(all(feature = "tight", not(feature = "bare")))]
use self::tight::*;
pub fn by_a_glob() -> i64 {
    let _on = on("by_a_glob");
    room()
}

/// `Shape::Dot` through another name of the type, and `Self` of a type of the library
pub enum Shape<T> {
    Dot(T),
}
pub struct Px(i64);
impl Px {
    fn wide(&self) -> i64 {
        let _on = on("Px::wide");
        self.0
    }
}
type Pixel = Shape<Px>;
impl Pixel {
    fn size(&self) -> i64 {
        let _on = on("Pixel::size");
        match self {
            Self::Dot(p) => p.wide(),
        }
    }
}
pub fn by_another_name() -> i64 {
    let _on = on("by_another_name");
    Pixel::Dot(Px(2)).size()
}
trait Read1: Sized {
    fn read(s: &str) -> Option<Self>;
    fn read_twice(s: &str) -> Option<Self>;
}
impl Read1 for String {
    fn read(s: &str) -> Option<Self> {
        let _on = on("String::read");
        Some(s.to_string())
    }
    fn read_twice(s: &str) -> Option<Self> {
        let _on = on("String::read_twice");
        Self::read(s)
    }
}
pub fn by_self_of_the_library() -> bool {
    let _on = on("by_self_of_the_library");
    <String as Read1>::read_twice("a").is_some()
}
