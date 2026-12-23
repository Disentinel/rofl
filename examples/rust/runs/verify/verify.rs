// Runs every function of ../src and prints what happened, the text of ../expected.rofl after its header: who ran whom
// (each function says so to src/rec.rs), what a failing one gave back, and the line a panicking one panicked at.
// `cargo run > ../expected.rofl` here.
use runs::{calls, fails, rec};
use std::cell::RefCell;
use std::fmt::Debug;
use std::panic::{catch_unwind, set_hook, UnwindSafe};

thread_local! {
    static AT: RefCell<Option<(String, u32)>> = const { RefCell::new(None) };
}

trait Kind {
    fn kind(&self) -> Option<&'static str>;
}
impl<T, E: Debug> Kind for Result<T, E> {
    fn kind(&self) -> Option<&'static str> {
        self.is_err().then_some("err")
    }
}
impl<T> Kind for Option<T> {
    fn kind(&self) -> Option<&'static str> {
        self.is_none().then_some("none")
    }
}
macro_rules! plain { ($($t:ty),+) => { $(impl Kind for $t { fn kind(&self) -> Option<&'static str> { None } })+ } }
plain!(i64, usize, bool, String);

fn run<T: Kind>(name: &str, f: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(f) {
        Ok(v) => match v.kind() {
            Some(k) => println!("saw_gave(\"{name}\", {k})."),
            None => println!("saw_fine(\"{name}\")."),
        },
        Err(_) => {
            let (file, line) = AT.with(|a| a.borrow_mut().take()).unwrap();
            println!("saw_panic(\"{name}\", \"{}\", {line}).", file.rsplit('/').next().unwrap());
        }
    }
}

fn main() {
    set_hook(Box::new(|i| {
        let l = i.location().unwrap();
        AT.with(|a| *a.borrow_mut() = Some((l.file().to_string(), l.line())));
    }));
    println!("{}", include_str!("header.rofl").trim_end());
    macro_rules! all { ($($m:ident :: $f:ident ( $($a:expr),* )),+ $(,)?) => { $(run(stringify!($f), || $m::$f($($a),*));)+ } }
    all!(
        calls::through_a_generic(), calls::through_a_parameter(), calls::through_deref(), calls::through_an_index(),
        calls::through_an_operator(), calls::through_the_library(), calls::through_a_const(), calls::by_name_to_the_library(),
        calls::by_name_to_the_crate(), calls::by_a_macro(), calls::through_a_trait(), calls::a_trait_on_one_type(),
        fails::passed_up(), fails::handled(), fails::nothing_there(), fails::turned(), fails::mapped(), fails::no_such_file(),
        fails::lost(), fails::unwrapped(), fails::file_unwrapped(), fails::asserted(0), fails::below(), fails::past_the_end(&[], 0),
        fails::by_zero(1, 0), fails::caught(), fails::sure(),
    );
    for (up, f) in rec::pairs() {
        println!("saw_call(\"{up}\", \"{f}\").");
    }
}
