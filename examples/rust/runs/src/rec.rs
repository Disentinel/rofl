//! The record: each function says that it runs, and the pair (who called, who ran) is kept.
use std::cell::RefCell;
use std::collections::BTreeSet;

thread_local! {
    static STACK: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static PAIRS: RefCell<BTreeSet<(&'static str, &'static str)>> = const { RefCell::new(BTreeSet::new()) };
}

pub struct On;

pub fn on(name: &'static str) -> On {
    STACK.with(|s| {
        if let Some(&up) = s.borrow().last() {
            PAIRS.with(|p| p.borrow_mut().insert((up, name)));
        }
        s.borrow_mut().push(name);
    });
    On
}

impl Drop for On {
    fn drop(&mut self) {
        STACK.with(|s| s.borrow_mut().pop());
    }
}

/// what `f` runs is run by a package, and by nobody of these sources
pub fn apart<T>(f: impl FnOnce() -> T) -> T {
    let below = STACK.take();
    let given = f();
    STACK.set(below);
    given
}

pub fn pairs() -> BTreeSet<(&'static str, &'static str)> {
    PAIRS.with(|p| p.borrow().clone())
}
