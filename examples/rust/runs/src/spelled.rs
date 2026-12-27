//! Types that are said a little aside: in a hole, on several lines, by the place a value goes to, or by what is set later.
use crate::rec::on;
use std::borrow::Cow;
use std::cell::Cell;
use std::mem::ManuallyDrop;

fn is_long(n: i64) -> bool {
    let _on = on("is_long");
    n > 9
}
fn always(_: i64) -> bool {
    let _on = on("always");
    true
}
pub struct Options {
    keep: Option<fn(i64) -> bool>,
}
pub struct Program {
    keep: Option<fn(i64) -> bool>,
}
impl Options {
    fn keeping(&mut self, yes: bool) {
        let _on = on("Options::keeping");
        self.keep = if yes { Some(is_long) } else { None };
    }
    fn build(&self) -> Program {
        let _on = on("Options::build");
        Program { keep: self.keep }
    }
}
pub fn by_an_option() -> bool {
    let _on = on("by_an_option");
    let mut o = Options { keep: None };
    o.keeping(true);
    let p = o.build();
    if let Some(keep) = p.keep {
        return keep(3);
    }
    false
}
fn picked(n: i64) -> Option<(fn(i64) -> bool, bool)> {
    let _on = on("picked");
    match n {
        0 => None,
        _ => Some((always, false)),
    }
}
pub fn by_a_pair() -> bool {
    let _on = on("by_a_pair");
    match picked(1) {
        Some((f, _)) => f(1),
        None => false,
    }
}

pub trait Store {
    fn put(&mut self, n: i64);
}
#[derive(Clone)]
pub struct Bag<A> {
    held: Vec<A>,
}
impl Store for Bag<i64> {
    fn put(&mut self, n: i64) {
        let _on = on("Bag::put");
        self.held.push(n)
    }
}
impl<A> Bag<A> {
    fn size(&self) -> usize {
        let _on = on("Bag::size");
        self.held.len()
    }
    fn whole(self) -> Self {
        let _on = on("Bag::whole");
        self
    }
}
impl<A> FromIterator<A> for Bag<A> {
    fn from_iter<I: IntoIterator<Item = A>>(xs: I) -> Self {
        let _on = on("Bag::from_iter");
        Bag { held: xs.into_iter().collect() }
    }
}
fn fill<
    S: Store,
>(
    s: &mut S,
) {
    let _on = on("fill");
    s.put(1)
}
pub fn on_several_lines() -> usize {
    let _on = on("on_several_lines");
    let mut b = Bag { held: vec![2] };
    fill(&mut b);
    b.size()
}
pub fn by_a_hole() -> usize {
    let _on = on("by_a_hole");
    let b = (0..3).collect::<Bag<_>>();
    b.whole().size()
}

struct Range(usize);
impl Range {
    fn exact(&self) -> Option<usize> {
        let _on = on("Range::exact");
        (self.0 == 7).then_some(7)
    }
    fn most(&self) -> usize {
        let _on = on("Range::most");
        self.0
    }
}
pub fn past_an_if_let() -> usize {
    let _on = on("past_an_if_let");
    let range = Range(3);
    if let Some(range) = range.exact() {
        range
    } else if range.most() > 5 {
        5
    } else {
        range.most()
    }
}

struct Label(String);
impl From<String> for Label {
    fn from(s: String) -> Label {
        let _on = on("Label::from(String)");
        Label(s)
    }
}
impl From<&str> for Label {
    fn from(s: &str) -> Label {
        let _on = on("Label::from(str)");
        Label(s.to_string())
    }
}
fn labelled(c: Cow<'_, str>) -> Label {
    let _on = on("labelled");
    match c {
        Cow::Borrowed(s) => Label::from(s),
        Cow::Owned(s) => Label::from(s),
    }
}
pub fn of_a_cow() -> usize {
    let _on = on("of_a_cow");
    labelled(Cow::Borrowed("ab")).0.len() + labelled(Cow::Owned("c".to_string())).0.len()
}

struct Slot(i64);
impl Slot {
    fn read(&self) -> i64 {
        let _on = on("Slot::read");
        self.0
    }
}
pub fn let_go() -> i64 {
    let _on = on("let_go");
    let kept = ManuallyDrop::new(Slot(4));
    ManuallyDrop::into_inner(kept).read()
}
pub fn set_later() -> i64 {
    let _on = on("set_later");
    let seen = Cell::new(None);
    seen.set(Some(Slot(5)));
    seen.take().map_or(0, |s| s.read())
}
pub fn by_its_raw_parts() -> i64 {
    let _on = on("by_its_raw_parts");
    let xs = [Slot(1), Slot(2)];
    let ys = unsafe { std::slice::from_raw_parts(xs.as_ptr(), 2) };
    ys[1].read()
}

struct Row(i64);
impl Default for Row {
    fn default() -> Row {
        let _on = on("Row::default");
        Row(6)
    }
}
struct Table<V> {
    cells: [V; 2],
}
impl<V: Default> Default for Table<V> {
    fn default() -> Self {
        let _on = on("Table::default");
        Table { cells: [Default::default(), Default::default()] }
    }
}
impl<V> Table<V> {
    fn last(&self) -> &V {
        let _on = on("Table::last");
        &self.cells[1]
    }
}
pub fn by_the_cells() -> i64 {
    let _on = on("by_the_cells");
    let t: Table<Row> = Table::default();
    t.last().0
}
fn or_made(r: Option<i64>) -> Row {
    let _on = on("or_made");
    r.map_or_else(|| Default::default(), Row)
}
pub fn by_what_is_given_back() -> i64 {
    let _on = on("by_what_is_given_back");
    or_made(None).0
}

type Few<T> = Vec<T>;
pub fn by_a_short_name() -> i64 {
    let _on = on("by_a_short_name");
    let (xs, _) = {
        let mut xs = Few::new();
        xs.push(Slot(8));
        (xs, true)
    };
    xs[0].read()
}

trait Feed<'a> {
    type Item: 'a;
    fn next_one(&mut self) -> Option<Self::Item>;
}
struct Once(bool);
impl<'a> Feed<'a> for Once {
    type Item = (u8, Slot);
    fn next_one(&mut self) -> Option<(u8, Slot)> {
        let _on = on("Once::next_one");
        std::mem::replace(&mut self.0, false).then(|| (1, Slot(9)))
    }
}
type AnyFeed<'f> = Box<dyn Feed<'f, Item = (u8, Slot)> + 'f>;
pub fn out_of_a_boxed_feed() -> i64 {
    let _on = on("out_of_a_boxed_feed");
    let mut feed: AnyFeed<'static> = Box::new(Once(true));
    match feed.next_one() {
        Some((_, slot)) => slot.read(),
        None => 0,
    }
}

impl Bag<char> {
    fn ends(&self, with: &[Option<char>]) -> Option<usize> {
        let _on = on("Bag::ends");
        (self.held.last() == with[0].as_ref()).then_some(self.held.len())
    }
    fn closed(&self) -> Option<usize> {
        let _on = on("Bag::closed");
        cfg_if::cfg_if! {
            if #[cfg(feature = "bare")] {
                Some(0)
            } else {
                let n = self.ends(&[Some(']')])?;
                Some(n)
            }
        }
    }
}
pub fn past_a_bracket_in_quotes() -> Option<usize> {
    let _on = on("past_a_bracket_in_quotes");
    Bag { held: vec!['[', ']'] }.closed()
}

struct Span<T, U>(T, std::marker::PhantomData<U>);
impl<T, U> Span<T, U> {
    fn over(x: T) -> Option<Span<T, U>> {
        let _on = on("Span::over");
        Some(Span(x, std::marker::PhantomData))
    }
}
pub fn asked_in_matches() -> bool {
    let _on = on("asked_in_matches");
    matches!(Span::<_, u8>::over(3), Some(_))
}
