//! How a value gets to where its method is called: through a channel, a `thread_local!`, a closure in a closure, a name
//! given later, a macro's `let`, a type's other name.
use crate::rec::on;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::mpsc;

pub struct Work(u32);
impl Work {
    fn help(&self) -> u32 {
        let _on = on("Work::help");
        self.0
    }
}
pub fn a_channel_that_says_its_type() -> u32 {
    let _on = on("a_channel_that_says_its_type");
    let (tx, rx) = mpsc::channel::<Work>();
    tx.send(Work(1)).unwrap();
    drop(tx);
    rx.into_iter().map(|w| w.help()).sum()
}
pub struct Note(u32);
impl Note {
    fn read(&self) -> u32 {
        let _on = on("Note::read");
        self.0
    }
}
pub fn a_channel_known_by_what_is_sent() -> u32 {
    let _on = on("a_channel_known_by_what_is_sent");
    let (tx, rx) = mpsc::channel();
    tx.send(Note(1)).unwrap();
    rx.recv().unwrap().read()
}

pub struct Served(u32);
impl Served {
    fn start() -> Served {
        let _on = on("Served::start");
        Served(1)
    }
    fn ask(&mut self) -> u32 {
        let _on = on("Served::ask");
        self.0 += 1;
        self.0
    }
}
pub fn a_thread_local() -> u32 {
    let _on = on("a_thread_local");
    thread_local! {
        static SERVED: RefCell<HashMap<u32, Served>> = Default::default();
    }
    SERVED.with(|w| {
        let mut w = w.borrow_mut();
        w.insert(1, Served::start());
        w.get_mut(&1).expect("just kept").ask()
    })
}

pub struct Shelf(Vec<u64>);
impl Deref for Shelf {
    type Target = [u64];
    fn deref(&self) -> &[u64] {
        let _on = on("Shelf::deref");
        &self.0
    }
}
pub fn a_closure_that_takes_a_slice() -> usize {
    let _on = on("a_closure_that_takes_a_slice");
    let size = |v: &[u64], n: usize| v.len() + n;
    size(&Shelf(vec![1]), 1)
}

pub struct Term(u64);
impl Term {
    fn bits(&self) -> u64 {
        let _on = on("Term::bits");
        self.0
    }
}
fn each_of(terms: &[Term], each: impl FnOnce(&mut dyn FnMut(&[Term]))) -> u64 {
    let _on = on("each_of");
    let mut sum = terms.len() as u64;
    each(&mut |a| sum += a.first().map_or(0, |t| t.bits()));
    sum
}
pub fn a_closure_that_takes_a_closure() -> u64 {
    let _on = on("a_closure_that_takes_a_closure");
    each_of(&[], |f| f(&[Term(2)]))
}

pub struct Raw(u32);
impl Raw {
    fn later(&self) -> Raw {
        let _on = on("Raw::later");
        Raw(self.0 + 1)
    }
    fn term(&self) -> u32 {
        let _on = on("Raw::term");
        self.0
    }
}
pub fn given_a_value_later() -> Option<u32> {
    let _on = on("given_a_value_later");
    let (mut n, mut text) = (None, None);
    if n.is_none() {
        n = Some(1);
        text = Some(Raw(1).later());
    }
    Some(text?.term() + n?)
}

pub fn what_a_scope_gives() -> u32 {
    let _on = on("what_a_scope_gives");
    let r = std::thread::scope(|s| {
        s.spawn(|| 1).join().ok();
        Raw(3)
    });
    r.term()
}

macro_rules! first_of {
    ($all:expr, $firsts:ident) => {
        let taken: Vec<&Vec<Raw>> = $all.iter().collect();
        let $firsts: Vec<&Raw> = taken.iter().map(|x| &x[0]).collect();
    };
}
pub fn a_name_a_macro_gives() -> u32 {
    let _on = on("a_name_a_macro_gives");
    let all = [vec![Raw(4)]];
    first_of!(all, firsts);
    let one = 0;
    firsts[one].term()
}

pub fn a_cell_by_its_whole_name() -> u32 {
    let _on = on("a_cell_by_its_whole_name");
    let served = std::cell::RefCell::new(Served(1));
    let n = served.borrow_mut().ask();
    n
}

pub trait Form {
    fn size() -> u32;
}
pub struct Small;
impl Form for Small {
    fn size() -> u32 {
        let _on = on("Small::size");
        1
    }
}
pub struct Large;
impl Form for Large {
    fn size() -> u32 {
        let _on = on("Large::size");
        9
    }
}
pub struct Two<A, B>(std::marker::PhantomData<(A, B)>);
impl<A: Form, B: Form> Form for Two<A, B> {
    fn size() -> u32 {
        let _on = on("Two::size");
        A::size() + B::size()
    }
}
type Smalls = Two<Small, Small>;
pub fn a_type_by_its_other_name() -> u32 {
    let _on = on("a_type_by_its_other_name");
    Smalls::size() + Large::size()
}
