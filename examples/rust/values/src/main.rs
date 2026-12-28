// Every way a value written in the code comes to a place, and some it comes changed. `at(TAG, x)` prints what x holds, as
// the fact seen(TAG, x) of seen.rofl; expected of the model in ../expected.rofl.
use std::fmt::Debug;
use std::str::from_utf8;

fn at<T: Debug>(tag: &str, x: T) {
    println!("seen(\"{tag}\", {x:?}).");
}

// a variant and a tuple struct keep each its own
enum Token {
    Text(String),
    Num(i64),
    Pair { name: &'static str, size: i64 },
}
struct Named(String, i64);

fn lex(n: i64) -> Token {
    match n {
        0 => Token::Text("zero".to_string()),
        1 => Token::Num(17),
        _ => Token::Pair { name: "pair", size: 5 },
    }
}
fn show(token: &Token) {
    match token {
        Token::Text(text) => at("variant_text", text),
        Token::Num(num) => at("variant_num", num),
        Token::Pair { name, size } => {
            at("variant_name", name);
            at("variant_size", size);
        }
    }
}

// a table of pairs; what `enumerate` counts is no value of the table
fn table() {
    for (name, n) in [("one", 1), ("two", 2)] {
        at("table_name", name);
        at("table_n", n);
    }
    for (i, word) in vec!["first", "second"].iter().enumerate() {
        at("counted", i);
        at("counted_word", *word);
    }
    let kept = vec![("made", true)];
    for (name, on) in kept {
        at("vec_name", name);
        at("vec_on", on);
    }
}

// a builder: the fields a step does not name are those of the one before
#[derive(Clone)]
struct Opts<'a> {
    indent: &'a str,
    next: &'a str,
    wide: bool,
}
impl<'a> Opts<'a> {
    fn new() -> Self {
        Opts { indent: "none", next: "same", wide: true }
    }
    fn indent(self, indent: &'a str) -> Self {
        Opts { indent, ..self }
    }
    fn wide(self, wide: bool) -> Self {
        Opts { wide, ..self }
    }
}
struct Plan<'a> {
    first: &'a str,
    rest: &'a str,
}
impl<'a> From<Opts<'a>> for Plan<'a> {
    fn from(opts: Opts<'a>) -> Self {
        Plan { first: opts.indent, rest: opts.next }
    }
}
fn planned(opts: Opts) {
    let plan: Plan = opts.into();
    at("into_first", plan.first);
    at("into_rest", plan.rest);
}
fn builder() {
    let opts = Opts::new().indent("  ").wide(false);
    at("built_indent", opts.indent);
    at("built_next", opts.next);
    at("built_wide", opts.wide);
    planned(opts);
}

// written through a place that is lent
struct Date {
    day: Option<i64>,
    year: i64,
}
fn set(place: &mut Option<i64>, value: i64) {
    *place = Some(value);
}
fn lent() {
    let mut date = Date { day: None, year: 2000 };
    set(&mut date.day, 31);
    at("lent_day", date.day.unwrap());
    let year = &mut date.year;
    *year += 1;
    at("lent_year", date.year);
}

// a field of a field of what a function is given, and a function of the crate given to the library by its name
struct Bad<'a>(&'a [u8]);
impl<'a> Bad<'a> {
    fn told(self) -> usize {
        at("told", from_utf8(self.0).unwrap());
        self.0.len()
    }
}
struct Reader<'a> {
    src: &'a str,
    cursor: usize,
}
impl<'a> Reader<'a> {
    fn new(src: &'a str) -> Self {
        let reader = Reader { src, cursor: 0 };
        reader.look("made");
        reader
    }
    fn look(&self, why: &str) {
        at("looked", why);
        at("left", &self.src[self.cursor..]);
    }
}
fn check(text: &str) -> Result<usize, Bad<'_>> {
    if text.starts_with('b') {
        Err(Bad(text.as_bytes()))
    } else {
        Ok(text.len())
    }
}

// what is computed is said to be not known
fn computed(text: &str) {
    at("cut", text.trim());
    at("whole", text);
    at("sum", text.len() + 1);
}

// a local written again: a read has what the last write before it left
fn rest(text: &str) -> &str {
    &text[1..]
}
macro_rules! step {
    ($s:ident, $to:expr) => {{
        let next = $to;
        $s = next;
    }};
}
fn in_turn(mut text: &str, again: bool) {
    at("turn_given", text);
    text = rest(text);
    at("turn_rest", text);
    step!(text, "stepped");
    at("turn_macro", text);
    if again {
        at("turn_before", text);
        text = "inside";
        at("turn_inside", text);
    }
    at("turn_after", text);
    text = "first";
    for _ in 0..2 {
        at("turn_round", text);
        text = "later";
        at("turn_set", text);
    }
    at("turn_done", text);
    let word;
    if again {
        word = "yes";
    } else {
        word = "no";
    }
    at("turn_word", word);
    let mut kept = "one";
    let mut change = || kept = "two";
    change();
    at("turn_closure", kept);
    let mut pair = ("a", "b");
    let mut left = "z";
    at("turn_pair_old", left);
    (left, _) = pair;
    at("turn_pair", left);
    pair = ("c", "d");
    at("turn_field", pair.0);
}

fn main() {
    for n in 0..3 {
        show(&lex(n));
    }
    let Named(who, times) = Named("ann".to_string(), 9);
    at("struct_who", who);
    at("struct_times", times);
    table();
    builder();
    lent();
    let _ = check("bad").map_err(Bad::told);
    let _ = check("good").map_err(Bad::told);
    Reader::new("text").look("again");
    computed(" padded ");
    in_turn("whole", true);
    in_turn("whole", false);
    at("escaped", "tab\there \u{41}");
}
