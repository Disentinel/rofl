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

// a branch only one call opens holds what that call brought: read off a variant, a field of a variant, a flag, a word
#[derive(Clone, Copy)]
enum Kind {
    Plain,
    Fancy,
}
enum Want {
    Short,
    Long,
    Exact(Kind),
}
fn exact(kind: Kind) -> Want {
    Want::Exact(kind)
}
fn picked(n: usize) -> Want {
    [Want::Short, Want::Long].into_iter().nth(n).unwrap()
}
fn check_all(text: &str, items: &[Want]) {
    read_all(text, items);
}
fn read_all(text: &str, items: &[Want]) {
    for item in items {
        match item {
            Want::Short => at("gate_short", text),
            Want::Long => long(text),
            Want::Exact(kind) => match kind {
                Kind::Plain => at("gate_plain", text),
                Kind::Fancy => at("gate_fancy", text),
            },
        }
    }
}
fn long(text: &str) {
    at("gate_long", text);
}
fn by_flag(text: &str, on: bool) {
    if on {
        at("gate_on", text);
    } else {
        at("gate_off", text);
    }
}
fn by_word(text: &str, word: &str) {
    match word {
        "a" => at("gate_word", text),
        "b" | "c" => at("gate_words", text),
        _ => at("gate_rest", text),
    }
}
// what looks like that, and is not: the flag is turned, the item written over, the test is a count
fn turned(text: &str, mut on: bool) {
    on = !on;
    if on {
        at("gate_turned", text);
    }
}
fn rewritten(text: &str, want: &mut Want) {
    *want = Want::Long;
    match want {
        Want::Long => at("gate_rewritten", text),
        _ => at("gate_never", text),
    }
}
fn change(want: &mut Want) {
    *want = Want::Long;
}
fn sent_on(text: &str, want: &mut Want) {
    change(want);
    match want {
        Want::Long => at("gate_sent_on", text),
        _ => at("gate_not_sent", text),
    }
}
impl Want {
    fn turn(&mut self, text: &str) {
        *self = Want::Long;
        match self {
            Want::Long => at("gate_self", text),
            _ => at("gate_no_self", text),
        }
    }
    fn turn_by(&mut self, text: &str) {
        self.turn("inner");
        match self {
            Want::Long => at("gate_self_by", text),
            _ => at("gate_no_self_by", text),
        }
    }
}
fn swapped(text: &str, mut want: Want) {
    let _ = std::mem::replace(&mut want, Want::Long);
    if let Want::Long = want {
        at("gate_swapped", text);
    }
}
fn swapped_on(text: &str, want: &mut Want) {
    let _ = std::mem::replace(want, Want::Long);
    if let Want::Long = want {
        at("gate_swapped_on", text);
    }
}
fn by_length(text: &str) {
    if text.len() > 4 {
        at("gate_length", text);
    }
}
// what the text itself answers: a letter in it, none at all, one of the texts named above
fn asked(text: &str) {
    if !text.contains('\t') {
        at("ask_no_tab", text);
    } else {
        at("ask_tab", text);
    }
    if text.is_empty() || text == "none" {
        at("ask_none", text);
    }
    if text.starts_with("a") && text.len() >= 3 {
        at("ask_long_a", text);
    }
    match text {
        "none" => at("ask_arm", text),
        _ => at("ask_other", text),
    }
}
// and what it does not: a guard, a piece that may be another one, a text changed on the way
fn half_asked(text: &str, n: usize) {
    match text {
        "a" if n > 1 => at("ask_guard", text),
        _ => at("ask_unguarded", text),
    }
    if &text[1..] == "a" {
        at("ask_piece", text);
    }
    let mut other = text;
    other = if n > 0 { "swapped" } else { other };
    if other.contains('w') {
        at("ask_swapped", text);
    }
    for part in text.split(',') {
        at("ask_part", part);
    }
}
// none of the arms above, the `else` of an `if let`, a `let .. else`; an arm that takes some of a kind leaves the rest
fn not_these(text: &str, want: Want) {
    match &want {
        Want::Short => at("rest_short", text),
        Want::Exact(Kind::Plain) => at("rest_plain", text),
        _ => at("rest_else", text),
    }
    if let Want::Short = &want {
        at("rest_if", text);
    } else {
        at("rest_if_else", text);
    }
    let Want::Exact(_) = &want else {
        at("rest_let_else", text);
        return;
    };
}
// a method is reached by the texts its caller let through
struct Scan<'a> {
    text: &'a str,
}
impl Scan<'_> {
    fn scan(&self) {
        match self.text.as_bytes()[0] {
            b'(' => self.group(),
            _ => at("scan_plain", self.text),
        }
    }
    fn group(&self) {
        at("scan_group", self.text);
    }
}
struct Fed<'a> {
    fed: &'a str,
}
impl Fed<'_> {
    fn feed(&mut self) {
        self.fed = "(fed)";
        if self.fed.contains('(') {
            self.eat();
        }
    }
    fn eat(&self) {
        at("scan_fed", self.fed);
    }
}
fn from_bytes(bytes: &[u8]) {
    match std::str::from_utf8(bytes) {
        Ok(text) => at("ask_utf8", text),
        Err(_) => {}
    }
}
fn conditions() {
    for text in ["", "none", "ab", "abc", "a\tb"] {
        asked(text);
    }
    asked("whole");
    half_asked("a", 1);
    half_asked("ba", 2);
    half_asked("ca,cb", 0);
    not_these("a short one", Want::Short);
    not_these("a long one", Want::Long);
    not_these("a plain one", exact(Kind::Plain));
    not_these("a fancy one", exact(Kind::Fancy));
    Scan { text: "(in)" }.scan();
    Scan { text: "out" }.scan();
    Scan { text: "f(x)" }.scan();
    Fed { fed: "raw" }.feed();
    from_bytes("bytes".as_bytes());
}
// one call runs whatever function it is asked on
trait Run {
    fn run(&self, text: &str);
}
impl<F: Fn(&str)> Run for F {
    fn run(&self, text: &str) {
        self(text)
    }
}
fn first(text: &str) {
    at("own_first", text);
}
fn second(text: &str) {
    at("own_second", text);
}
fn branches() {
    check_all("brief", &[Want::Short]);
    check_all("lengthy", &[Want::Long]);
    check_all("both", &[Want::Short, Want::Long]);
    check_all("plain", &[exact(Kind::Plain)]);
    check_all("fancy", &[exact(Kind::Fancy)]);
    check_all("any", &[picked(1)]);
    let mut lent = Want::Short;
    change(&mut lent);
    check_all("changed", &[lent]);
    by_flag("yes", true);
    by_flag("no", false);
    by_word("one", "a");
    by_word("two", "b");
    by_word("three", "z");
    turned("kept", false);
    rewritten("over", &mut Want::Short);
    sent_on("sent", &mut Want::Short);
    Want::Short.turn("turned");
    Want::Short.turn_by("by turn");
    swapped("swap", Want::Short);
    swapped_on("swap on", &mut Want::Short);
    by_length("longer");
    by_length("tiny");
    first.run("to first");
    second.run("to second");
}

// a list read by a closure, an element written in place, a part of a tuple written into its field
const WORDS: [&str; 2] = ["one", "two"];
const RANKS: &[(&str, u32)] = &[("low", 1), ("high", 2)];

struct Book {
    marks: Vec<bool>,
    seals: Vec<Seal>,
    left: std::cell::Cell<u32>,
    state: &'static str,
    pages: u32,
}

struct Seal {
    kind: &'static str,
}

impl Book {
    fn mark(&mut self, i: usize) {
        self.marks[i] = true;
        self.left.set(7);
        self.seals.push(Seal { kind: "wax" });
        (self.pages, self.state) = (3, "marked");
    }
}

fn stamp(out: &mut Vec<Seal>) {
    out.push(Seal { kind: "ink" });
}

fn stamp_by(out: &mut Vec<Seal>) {
    stamp(out);
}

fn tick(seen: &mut [bool]) {
    seen[0] = true;
}

fn elements() {
    WORDS.iter().for_each(|w| at("each_word", w));
    RANKS.iter().for_each(|(name, _)| at("each_name", name));
    RANKS.iter().for_each(|r| at("each_rank", r.1));
    at("mapped", RANKS.iter().map(|(name, _)| *name).next().unwrap());
    RANKS.iter().filter(|(_, n)| *n > 1).for_each(|(name, _)| at("sifted", name));
    let mut book = Book { marks: vec![false; 2], seals: vec![], left: std::cell::Cell::new(0), state: "new", pages: 0 };
    book.mark(1);
    at("elem_field", book.marks[1]);
    at("cell_field", book.left.get());
    at("part_field", book.state);
    book.seals.iter().for_each(|s| at("pushed_field", s.kind));
    let mut seals = Vec::new();
    stamp_by(&mut seals);
    seals.sort_by(|a, b| a.kind.cmp(b.kind));
    seals.retain(|s| {
        at("lent_on", s.kind);
        true
    });
    let mut seen = [false; 2];
    tick(&mut seen);
    at("elem_lent", seen[0]);
    let mut once = [false; 2];
    at("elem_before", std::mem::replace(&mut once[1], true));
    at("elem_swapped", once[1]);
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
    branches();
    conditions();
    elements();
    at("escaped", "tab\there \u{41}");
}
