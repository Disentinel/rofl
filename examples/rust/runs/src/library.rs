//! What the library runs of the crate: a `clone` a derive writes, a key's `hash`, the `From` behind `into`, an iterator's `next`.
use crate::rec::on;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::iter::{FromIterator, Peekable};
use std::str::FromStr;

/// A name that is not said of itself what it does: each of its traits is written by hand.
pub struct Name(u8);
impl Clone for Name {
    fn clone(&self) -> Self {
        let _on = on("Name::clone");
        Name(self.0)
    }
}
impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        let _on = on("Name::eq");
        self.0 == other.0
    }
}
impl Eq for Name {}
impl Hash for Name {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let _on = on("Name::hash");
        self.0.hash(state)
    }
}
impl fmt::Debug for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _on = on("Name::fmt");
        f.write_str("name")
    }
}
impl Default for Name {
    fn default() -> Self {
        let _on = on("Name::default");
        Name(0)
    }
}
impl From<u8> for Name {
    fn from(n: u8) -> Self {
        let _on = on("Name::from_byte");
        Name(n)
    }
}
impl From<&str> for Name {
    fn from(s: &str) -> Self {
        let _on = on("Name::from_text");
        Name(s.len() as u8)
    }
}
impl FromStr for Name {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        let _on = on("Name::from_str");
        Ok(Name(s.len() as u8))
    }
}
impl std::ops::Not for Name {
    type Output = u8;
    fn not(self) -> u8 {
        let _on = on("Name::not");
        !self.0
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Card {
    name: Name,
    aliases: Vec<Name>,
}
fn a_card() -> Card {
    let _on = on("a_card");
    Card { name: Name(1), aliases: vec![Name(2)] }
}
pub fn a_clone_derived() -> i64 {
    let _on = on("a_clone_derived");
    a_card().clone().aliases.len() as i64
}
pub fn two_compared() -> bool {
    let _on = on("two_compared");
    a_card() == a_card()
}
pub fn a_default_derived() -> i64 {
    let _on = on("a_default_derived");
    Card::default().aliases.len() as i64
}
pub fn a_debug_derived() -> String {
    let _on = on("a_debug_derived");
    format!("{:?}", a_card())
}
pub fn a_list_of_one() -> usize {
    let _on = on("a_list_of_one");
    vec![Name(1); 3].len()
}
pub fn found_in_a_list() -> bool {
    let _on = on("found_in_a_list");
    [Name(1)].contains(&Name(1))
}

pub fn a_key() -> usize {
    let _on = on("a_key");
    let mut at: HashMap<Name, i64> = HashMap::new();
    at.insert(Name(1), 1);
    at.len()
}

/// What `into` makes is said by the place: a parameter, a field, what is given back, a later use.
fn takes_a_name(n: Name) -> i64 {
    let _on = on("takes_a_name");
    n.0 as i64
}
pub fn into_a_parameter() -> i64 {
    let _on = on("into_a_parameter");
    takes_a_name(3u8.into())
}
pub fn into_a_field() -> i64 {
    let _on = on("into_a_field");
    Card { name: "four".into(), aliases: vec![] }.name.0 as i64
}
fn made_of(s: &str) -> Name {
    let _on = on("made_of");
    s.into()
}
pub fn into_what_is_given_back() -> i64 {
    let _on = on("into_what_is_given_back");
    made_of("abc").0 as i64
}
pub fn into_what_is_used_later() -> i64 {
    let _on = on("into_what_is_used_later");
    let n = "ab".into();
    takes_a_name(n)
}
fn whoever(n: impl Into<Name>) -> i64 {
    let _on = on("whoever");
    n.into().0 as i64
}
pub fn into_by_the_caller() -> i64 {
    let _on = on("into_by_the_caller");
    whoever(7u8)
}
pub enum Token {
    Word(Name),
}
pub fn into_a_variant() -> bool {
    let _on = on("into_a_variant");
    let Token::Word(w) = Token::Word("word".into());
    w.0 == 4
}
pub fn parsed() -> i64 {
    let _on = on("parsed");
    "five5".parse::<Name>().unwrap().0 as i64
}
pub fn turned_over() -> i64 {
    let _on = on("turned_over");
    !Name(255) as i64
}

pub struct Down(u8);
impl Iterator for Down {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        let _on = on("Down::next");
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}
pub struct Bag(Vec<u8>);
impl FromIterator<u8> for Bag {
    fn from_iter<I: IntoIterator<Item = u8>>(it: I) -> Self {
        let _on = on("Bag::from_iter");
        Bag(it.into_iter().collect())
    }
}
pub fn gone_over() -> i64 {
    let _on = on("gone_over");
    Down(3).map(|n| n as i64).sum()
}
pub fn gathered() -> usize {
    let _on = on("gathered");
    [1u8, 2].into_iter().collect::<Bag>().0.len()
}
struct Reader {
    it: Peekable<Down>,
}
pub fn looked_ahead() -> bool {
    let _on = on("looked_ahead");
    let mut r = Reader { it: Down(2).peekable() };
    r.it.peek().is_some()
}

/// A closure kept in a name takes what it is called with.
pub fn a_closure_in_a_name() -> bool {
    let _on = on("a_closure_in_a_name");
    let same = |a: &_, b| Name::eq(a, b);
    let copy = |n: &_| twice(n);
    same(&Name(1), &Name(2)) || copy(&Name(1))
}
fn twice<T: Clone>(t: &T) -> bool {
    let _on = on("twice");
    let _two = (t.clone(), t.clone());
    true
}
