//! The trait asked.rs does not see.
use crate::rec::on;

pub struct Dot;
pub trait Far {
    fn rank(&self, n: usize) -> i64;
}
impl Far for Dot {
    fn rank(&self, n: usize) -> i64 {
        let _on = on("Dot::rank");
        n as i64
    }
}
pub fn a_trait_out_of_sight() -> i64 {
    let _on = on("a_trait_out_of_sight");
    Dot.rank(1)
}
