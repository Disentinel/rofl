//! What a parser of winnow gives when it is run, and what its closures take.
use crate::rec::on;
use winnow::combinator::{opt, preceded};
use winnow::prelude::*;
use winnow::token::take_while;

type Input<'a> = &'a str;

pub struct Word(String);
impl Word {
    fn of(s: String) -> Word {
        let _on = on("Word::of");
        Word(s)
    }
    fn long(&self) -> bool {
        let _on = on("Word::long");
        self.0.len() > 2
    }
    fn len(&self) -> i64 {
        let _on = on("Word::len");
        self.0.len() as i64
    }
}
fn word(input: &mut Input<'_>) -> ModalResult<Word> {
    let _on = on("word");
    let s = take_while(1.., 'a'..='z').parse_next(input)?;
    Ok(Word::of(s.to_string()))
}
pub fn run_by_the_library() -> i64 {
    let _on = on("run_by_the_library");
    let input = &mut "one two";
    let (first, second) = (word, preceded(' ', opt(word))).parse_next(input).unwrap();
    first.len() + second.map(|w| w.len()).unwrap_or(0)
}
pub fn asked_in_a_closure() -> bool {
    let _on = on("asked_in_a_closure");
    word.map(|w| w.long()).parse_next(&mut "three").unwrap()
}
