//! A crate as crates_kb.py reads one: what its public paths give, and what each does outside.
#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

mod store;
pub mod text;
pub mod rng;
pub mod net;
mod sys;

pub use store::{load, Store};
pub use sys::*;

/// does nothing outside, though it calls a crate it depends on: the dependency's row says so
pub fn checksum(s: &str) -> u32 {
    let n = fastsum::sum(s.as_bytes());
    n ^ 0x5a5a
}

/// calls what no row says: a method of a value the caller hands in, of no known type
pub fn drive<T: Iterator<Item = u8>>(mut it: T) -> Option<u8> {
    it.next()
}

fn private_helper() {
    std::process::exit(1);
}

/// calls a crate it depends on that the KB holds no row of: open under the dependency's own path
pub fn digest(s: &str) -> u64 {
    blake::digest(s.as_bytes())
}
