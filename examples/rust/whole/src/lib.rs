//! A package as it stands on disk: a library, a program beside it and its tests, each a crate of its own, scanned at once.
pub mod shelf {
    pub struct Jar(pub i64);
    impl Jar {
        pub fn weigh(&self) -> i64 {
            self.0
        }
    }
}
pub fn fill() -> shelf::Jar {
    shelf::Jar(1)
}
/// Exported, with a doc between the attribute and the macro.
#[macro_export]
/// `jar!()` is a full one.
macro_rules! jar {
    () => {
        $crate::fill()
    };
}
