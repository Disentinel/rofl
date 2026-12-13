// every branch of a cfg_if! is read: what `seed` does is what it does on any target
cfg_if::cfg_if! {
    if #[cfg(unix)] {
        mod unix;
        pub use unix::*;
    } else {
        mod other;
        pub use other::*;
    }
}
