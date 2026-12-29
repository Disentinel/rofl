//! Code of another platform beside this one's. Scanned on Linux, x86_64: what is under `windows` does nothing here.
use std::fs;

pub fn asked_inside(p: &str) {
    if cfg!(windows) {
        fs::read(p).ok();
    } else {
        fs::write(p, p).ok();
    }
}

pub fn asked_of_two(p: &str) {
    if cfg!(any(windows, target_os = "macos")) {
        fs::read(p).ok();
    }
}

pub fn by_statement(p: &str) {
    #[cfg(windows)]
    fs::read(p).ok();
    #[cfg(not(windows))]
    {
        fs::write(p, p).ok();
    }
    #[cfg(all(unix, target_pointer_width = "64"))]
    std::env::var(p).ok();
}

cfg_if::cfg_if! {
    if #[cfg(windows)] {
        fn by_arm(p: &str) { fs::read(p).ok(); }
    } else if #[cfg(target_os = "linux")] {
        fn by_arm(p: &str) { fs::write(p, p).ok(); }
    } else {
        fn by_arm(p: &str) { std::env::var(p).ok(); }
    }
}

pub fn calls_the_arm(p: &str) {
    by_arm(p)
}

std::cfg_select! {
    windows => {
        fn by_choice(p: &str) { fs::read(p).ok(); }
    }
    _ => {
        fn by_choice(p: &str) { fs::write(p, p).ok(); }
    }
}

/// the same choice by a macro of the crate's own, which calls itself for the arms left
macro_rules! pick {
    (_ => { $($body:tt)* }) => { $($body)* };
    ($pred:meta => { $($body:tt)* } $($rest:tt)*) => {
        #[cfg($pred)]
        pick! { _ => { $($body)* } }
        #[cfg(not($pred))]
        pick! { $($rest)* }
    };
}

pick! {
    windows => { use system as unseen; fn by_macro(p: &str) { fs::read(p).ok(); } }
    unix => { use system as chosen; fn by_macro(p: &str) { chosen::touch(p) } }
    _ => { fn by_macro(p: &str) { std::env::var(p).ok(); } }
}

pub fn calls_the_macros(p: &str) {
    by_macro(p)
}

/// what the file becomes when a crate nobody read opened it
pub fn handed(p: &str) {
    let file = elsewhere::open(p);
    file.metadata().ok();
    keep(file)
}

fn keep(_file: fs::File) {}

#[cfg(target_arch = "aarch64")]
fn by_processor(p: &str) {
    fs::read(p).ok();
}

#[cfg(target_arch = "x86_64")]
fn by_processor(p: &str) {
    fs::write(p, p).ok();
}

pub fn calls_the_processor(p: &str) {
    by_processor(p)
}

/// a feature may bring it here, so it is named
#[cfg(any(windows, feature = "extra"))]
pub fn may_come(p: &str) {
    fs::read(p).ok();
}

#[cfg(unix)]
#[path = "here.rs"]
mod system;
#[cfg(windows)]
#[path = "there.rs"]
mod system;
mod whole;

pub fn calls_the_module(p: &str) {
    system::touch(p)
}
