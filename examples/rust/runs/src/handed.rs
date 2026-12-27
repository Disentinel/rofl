//! A function handed on as a pointer, and one a static holds for the loader: no call names it, and it runs.
use crate::rec::on;
use std::mem::transmute;

extern "C" fn woken() {
    let _on = on("woken");
}
extern "C" fn woken_late() {
    let _on = on("woken_late");
}
fn twofold(n: i64) -> i64 {
    let _on = on("twofold");
    n * 2
}
fn put_to(f: fn(i64) -> i64, n: i64) -> i64 {
    let _on = on("put_to");
    f(n)
}

fn by_a_bare_pointer() {
    let _on = on("by_a_bare_pointer");
    // SAFETY: the pointer is of a function of that type
    unsafe { transmute::<*const (), extern "C" fn()>(woken as *const ())() };
}
fn by_an_address() {
    let _on = on("by_an_address");
    let at = woken_late as extern "C" fn() as usize;
    // SAFETY: the address is of a function of that type
    unsafe { transmute::<usize, extern "C" fn()>(at)() };
}
fn by_a_function_pointer() -> i64 {
    let _on = on("by_a_function_pointer");
    put_to(twofold as fn(i64) -> i64, 2)
}

#[used]
#[unsafe(link_section = ".init_array")]
static AT_LOAD: extern "C" fn() = {
    extern "C" fn at_load() {
        let _on = on("at_load");
        by_a_bare_pointer();
        by_an_address();
        by_a_function_pointer();
    }
    at_load
};
