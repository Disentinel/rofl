//! Functions of one name told apart by a longer one: `held::fill` (a module's), `Held::fill` (a type's), `Sink::fill` (a trait's).
//! check.rofl says who calls each, by the line's text.
mod held;
mod flat;

pub trait Sink {
    fn fill(&mut self, n: u32);
}

impl Sink for Vec<u32> {
    fn fill(&mut self, n: u32) { self.push(n); }
}

pub fn by_type(h: &mut held::Held) { h.fill(1); }
pub fn by_module() -> u32 { held::fill(2) }
pub fn by_the_other_module() -> u32 { flat::fill(3) }
pub fn by_trait(v: &mut Vec<u32>) { Sink::fill(v, 4); }
pub fn handed_on(v: Vec<u32>) -> Vec<u32> { v.into_iter().map(flat::fill).collect() }

macro_rules! tell { ($x:expr) => { $x } }
pub fn by_macro() -> u32 { tell!(5) }
pub fn by_closure() -> u32 { let fill = |n: u32| n + 6; fill(0) }
