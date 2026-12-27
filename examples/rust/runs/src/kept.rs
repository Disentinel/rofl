//! A function kept in a static or a list and called out of it, and a trait of the crate for `[T]` beside the library's `copied`.
use crate::rec::on;
use std::sync::OnceLock;

fn odd(n: i64) -> bool {
    let _on = on("odd");
    n % 2 == 1
}
fn thrice(n: i64) -> i64 {
    let _on = on("thrice");
    n * 3
}
fn fourfold(n: i64) -> i64 {
    let _on = on("fourfold");
    n * 4
}

static HOOK: OnceLock<fn(i64) -> bool> = OnceLock::new();
fn hook_set() {
    let _on = on("hook_set");
    let _ = HOOK.set(odd);
}
pub fn by_a_hook() -> bool {
    let _on = on("by_a_hook");
    hook_set();
    HOOK.get().is_some_and(|f| f(3))
}

type Boxed = Box<dyn Fn(i64) -> i64 + Send + Sync>;
static BOXED: OnceLock<Boxed> = OnceLock::new();
fn boxed_set() {
    let _on = on("boxed_set");
    BOXED.set(Box::new(fourfold)).ok();
}
pub fn by_a_boxed_hook() -> i64 {
    let _on = on("by_a_boxed_hook");
    boxed_set();
    BOXED.get().unwrap()(1)
}

static ALL: [fn(i64) -> i64; 1] = [thrice];
pub fn by_a_table() -> i64 {
    let _on = on("by_a_table");
    ALL[0](2)
}

trait Src<T> {
    fn vals(&self) -> &[T];
    fn copied(&self) -> usize {
        let _on = on("Src::copied");
        7
    }
}
impl<T: Copy> Src<T> for [T] {
    fn vals(&self) -> &[T] {
        let _on = on("[T]::vals");
        self
    }
}
pub fn of_an_iterator(xs: &[i64]) -> Option<i64> {
    let _on = on("of_an_iterator");
    xs.iter().copied().max()
}
pub fn of_a_slice(xs: &[i64]) -> usize {
    let _on = on("of_a_slice");
    xs.copied() + xs.vals().len()
}
