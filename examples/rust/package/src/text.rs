use crate::alloc::string::String;
use crate::alloc::borrow::ToOwned;

pub fn shout(s: &str) -> String {
    s.to_owned() + "!"
}

pub fn warn(s: &str) {
    eprintln!("{}", shout(s));
}

/// `cfg!(not(..))` is no call of a function `not`
pub fn native() -> bool {
    cfg!(not(target_os = "none"))
}

/// std's own re-export of core (`std::mem::replace`) and a variant of a std enum do nothing outside
pub fn swap_in(slot: &mut u8, v: u8) -> std::cmp::Ordering {
    let old = std::mem::replace(slot, v);
    if old < v { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }
}
