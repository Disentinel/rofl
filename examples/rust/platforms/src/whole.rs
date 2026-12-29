#![cfg(not(any(unix, target_os = "wasi")))]

pub fn only_there(p: &str) {
    std::fs::read(p).ok();
}
