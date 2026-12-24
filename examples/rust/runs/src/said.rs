//! A type or a name said another way than by a plain path.
use crate::rec::on;
use std::iter::Peekable;

pub use std::rc::Rc as Shared;

pub struct Item(pub i64);
impl Item {
    pub fn new() -> Item {
        let _on = on("Item::new");
        Item(1)
    }
    fn hit(&self) -> bool {
        let _on = on("Item::hit");
        self.0 > 0
    }
}

mod deep {
    pub mod deeper {
        pub fn from_the_top() -> super::super::Item {
            let _on = crate::rec::on("from_the_top");
            super::super::Item::new()
        }
    }
}
pub fn a_path_of_two_supers() -> bool {
    let _on = on("a_path_of_two_supers");
    deep::deeper::from_the_top().hit()
}

mod taken {
    use crate::rec::on;
    include!("said_in.rs");
    pub fn here() -> i64 {
        let _on = on("here");
        written_there()
    }
}
pub fn a_file_included() -> i64 {
    let _on = on("a_file_included");
    taken::here()
}

pub fn a_type_in_angles() -> bool {
    let _on = on("a_type_in_angles");
    <Item>::new().hit()
}

pub fn a_type_renamed() -> bool {
    let _on = on("a_type_renamed");
    let all: Vec<Shared<Item>> = vec![Shared::new(Item(2))];
    all.iter().any(|i| i.hit())
}

struct Count(i64);
impl Iterator for Count {
    type Item = (Item, i64);
    fn next(&mut self) -> Option<(Item, i64)> {
        let _on = on("Count::next");
        self.0 += 1;
        (self.0 < 3).then(|| (Item(self.0), self.0))
    }
}
fn peeks(it: &mut Peekable<Count>) -> bool {
    let _on = on("peeks");
    match it.peek() {
        Some((item, _)) => item.hit(),
        None => false,
    }
}
pub fn an_iterator_peeked() -> bool {
    let _on = on("an_iterator_peeked");
    peeks(&mut Count(0).peekable())
}

type Judge = (fn(i64, &[Item]) -> bool, i64);
pub fn a_closure_typed_by_what_is_declared() -> bool {
    let _on = on("a_closure_typed_by_what_is_declared");
    let judge: Option<Judge> = Some((|_, all| all.iter().any(|i| i.hit()), 1));
    judge.is_some_and(|(f, n)| f(n, &[Item(3)]))
}

pub struct Value(pub i64);
macro_rules! from {
    ($t:ty, $n:literal) => {
        impl From<$t> for Value {
            fn from(_: $t) -> Value {
                let _on = on($n);
                Value(0)
            }
        }
    };
}
from!(i32, "from i32");
from!(u8, "from u8");
from!(usize, "from usize");
from!(f64, "from f64");
from!(&str, "from str");
from!(Shared<str>, "from Shared");
from!((), "from unit");
from!(Vec<i64>, "from Vec");
from!([i64; 2], "from array");
from!(&[i64], "from slice");
pub fn one_impl_of_many_by_the_argument() -> i64 {
    let _on = on("one_impl_of_many_by_the_argument");
    let mut made = Vec::new();
    made.push(1);
    let all = [Value::from(1), Value::from(1u8), Value::from(usize::MAX), Value::from(-1.5), Value::from("s"), Value::from(()), Value::from([1, 2]), Value::from(made)];
    all.iter().map(|v| v.0).sum()
}
fn of_a_list(s: &[i64]) -> Value {
    let _on = on("of_a_list");
    Value::from(s)
}
pub fn one_impl_by_a_parameter() -> i64 {
    let _on = on("one_impl_by_a_parameter");
    of_a_list(&[1]).0
}

pub struct Wide;
impl From<i128> for Wide {
    fn from(_: i128) -> Wide {
        let _on = on("from i128");
        Wide
    }
}
impl From<bool> for Wide {
    fn from(_: bool) -> Wide {
        let _on = on("from bool");
        Wide
    }
}
pub fn a_sum_that_may_overflow(a: i128) -> Option<Wide> {
    let _on = on("a_sum_that_may_overflow");
    a.checked_add(1).map(|n| Wide::from(n))
}

pub struct Shown<T>(T);
impl<T: std::fmt::Debug> std::fmt::Debug for Shown<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _on = on("Shown::fmt");
        self.0.fmt(f)
    }
}
struct Holds(Shown<u8>);
impl std::fmt::Debug for Holds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _on = on("Holds::fmt");
        std::fmt::Debug::fmt(&self.0, f)
    }
}
pub fn a_trait_of_the_library_by_its_path() -> String {
    let _on = on("a_trait_of_the_library_by_its_path");
    format!("{:?}", Holds(Shown(1)))
}

impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _on = on("Item::fmt");
        f.pad("item")
    }
}
pub fn a_name_in_the_text() -> String {
    let _on = on("a_name_in_the_text");
    let (it, held) = (Item(1), vec![Holds(Shown(2))]);
    format!("{{}} {1:>3} {it} {} {held:?}", 1, 2)
}
pub fn to_a_string() -> String {
    let _on = on("to_a_string");
    Item(1).to_string()
}

#[path = "twice.rs"]
mod one;
#[path = "twice.rs"]
mod other;
pub fn a_file_two_modules_name() -> i64 {
    let _on = on("a_file_two_modules_name");
    one::in_a_file_two_name() + other::in_a_file_two_name()
}
