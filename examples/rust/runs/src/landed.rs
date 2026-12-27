//! What runs where the type is said by the place a result lands in, by what a holder holds, or by the field a `&` is kept in.
use crate::rec::on;
use std::cell::Cell;
use std::marker::PhantomData;
use std::ops::{Index, IndexMut, Not};

/// One trait for `Cell<u8>` and for `Cell<u16>`: what the holder holds tells them apart.
pub trait Store {
    type Free: Store;
    const ZERO: Self;
    fn free(&self) -> Self::Free;
    fn put(&self, n: i64) -> i64;
}
impl Store for Cell<u8> {
    type Free = Cell<u8>;
    const ZERO: Self = Cell::new(0);
    fn free(&self) -> Cell<u8> {
        let _on = on("Cell<u8>::free");
        Cell::new(self.get())
    }
    fn put(&self, n: i64) -> i64 {
        let _on = on("Cell<u8>::put");
        self.set(n as u8);
        n
    }
}
impl Store for Cell<u16> {
    type Free = Cell<u16>;
    const ZERO: Self = Cell::new(0);
    fn free(&self) -> Cell<u16> {
        let _on = on("Cell<u16>::free");
        Cell::new(self.get())
    }
    fn put(&self, n: i64) -> i64 {
        let _on = on("Cell<u16>::put");
        self.set(n as u16);
        n
    }
}
fn put_free<T: Store>(at: &T) -> i64 {
    let _on = on("put_free");
    at.free().put(4)
}
pub fn by_what_the_holder_holds() -> i64 {
    let _on = on("by_what_the_holder_holds");
    put_free(&Cell::new(1u8))
}

/// `Self::ZERO` in an impl is of the type the impl is for.
pub struct Row<T, O> {
    cells: [T; 2],
    order: PhantomData<O>,
}
impl<T: Store, O> Row<T, O> {
    const EMPTY: Self = Row { cells: [T::ZERO, T::ZERO], order: PhantomData };
    fn filled(&self) -> i64 {
        let _on = on("Row::filled");
        let out = Self::EMPTY;
        out.cells[0].put(self.cells.len() as i64)
    }
}
pub fn by_self_of_the_impl() -> i64 {
    let _on = on("by_self_of_the_impl");
    Row::<Cell<u16>, Low>::EMPTY.filled()
}

/// The order is said only by the `Shape<O>` that the part is put in.
pub struct Low;
pub struct High;
pub trait Order {
    fn mask(n: i64) -> i64;
}
impl Order for Low {
    fn mask(n: i64) -> i64 {
        let _on = on("Low::mask");
        n & 1
    }
}
impl Order for High {
    fn mask(n: i64) -> i64 {
        let _on = on("High::mask");
        n & 128
    }
}
pub struct Part<O>(i64, PhantomData<O>);
impl<O: Order> Part<O> {
    fn cut(n: i64) -> Self {
        let _on = on("Part::cut");
        Part(O::mask(n), PhantomData)
    }
}
pub enum Shape<O> {
    Whole(Part<O>),
    Ends { head: Option<Part<O>> },
}
impl<O: Order> Shape<O> {
    fn of(n: i64) -> Self {
        let _on = on("Shape::of");
        if n > 9 {
            return Self::Ends { head: Some(Part::cut(n)) };
        }
        Self::Whole(Part::cut(n))
    }
    fn size(&self) -> i64 {
        let _on = on("Shape::size");
        match self {
            Shape::Whole(p) => p.0,
            Shape::Ends { head } => head.as_ref().map_or(0, |p| p.0),
        }
    }
}
pub fn by_the_variant_it_is_put_in() -> i64 {
    let _on = on("by_the_variant_it_is_put_in");
    Shape::<High>::of(3).size()
}

/// A trait for `Row<T, Low>` and for `Row<T, High>`, asked of a `Row<T, O>`.
pub trait Field {
    fn load(&self) -> i64;
}
impl<T: Store> Field for Row<T, Low> {
    fn load(&self) -> i64 {
        let _on = on("Row<Low>::load");
        1
    }
}
impl<T: Store> Field for Row<T, High> {
    fn load(&self) -> i64 {
        let _on = on("Row<High>::load");
        2
    }
}
fn load_of<T: Store, O>(row: &Row<T, O>) -> i64
where
    Row<T, O>: Field,
{
    let _on = on("load_of");
    row.load()
}
pub fn by_the_argument_of_the_receiver() -> i64 {
    let _on = on("by_the_argument_of_the_receiver");
    load_of(&Row::<Cell<u16>, High>::EMPTY)
}

/// `Self::Output` of an IndexMut is what the Index gives, not what the `Not` gives.
pub struct Table([Entry; 2]);
pub struct Entry(i64);
impl Entry {
    fn raise(&mut self) -> i64 {
        let _on = on("Entry::raise");
        self.0 += 1;
        self.0
    }
}
impl Table {
    fn raise(&mut self) -> i64 {
        let _on = on("Table::raise");
        self.0[0].raise()
    }
}
impl Not for Table {
    type Output = Table;
    fn not(self) -> Self::Output {
        let _on = on("Table::not");
        self
    }
}
impl Index<usize> for Table {
    type Output = Entry;
    fn index(&self, i: usize) -> &Entry {
        let _on = on("Table::index");
        &self.0[i]
    }
}
impl IndexMut<usize> for Table {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        let _on = on("Table::index_mut");
        &mut self.0[i]
    }
}
pub fn by_the_output_of_the_index() -> i64 {
    let _on = on("by_the_output_of_the_index");
    let mut t = !Table([Entry(1), Entry(2)]);
    let n = t[1].raise();
    n + t.raise()
}

/// The error's type stands in the result alone: the function the call ends says it.
pub trait Fail<I>: Sized {
    fn at(input: &I) -> Self;
}
pub struct Short(i64);
pub struct Long(i64);
impl Fail<Vec<i64>> for Short {
    fn at(input: &Vec<i64>) -> Self {
        let _on = on("Short::at");
        Short(input.len() as i64)
    }
}
impl Fail<Vec<i64>> for Long {
    fn at(input: &Vec<i64>) -> Self {
        let _on = on("Long::at");
        Long(input.len() as i64)
    }
}
fn any<I, E: Fail<I>>(input: &I) -> Result<i64, E> {
    let _on = on("any");
    Err(E::at(input))
}
fn read(input: &Vec<i64>) -> Result<i64, Long> {
    let _on = on("read");
    any(input)
}
pub fn by_the_result_it_ends() -> i64 {
    let _on = on("by_the_result_it_ends");
    let short = Short(1);
    match read(&vec![short.0]) {
        Ok(n) => n,
        Err(e) => e.0,
    }
}

/// A graph kept as `&G` in a field and handed on out of it.
pub trait Net {
    fn nodes(&self) -> i64;
}
pub struct Web(i64);
impl Net for Web {
    fn nodes(&self) -> i64 {
        let _on = on("Web::nodes");
        self.0
    }
}
impl<G: Net> Net for &G {
    fn nodes(&self) -> i64 {
        let _on = on("&G::nodes");
        (**self).nodes()
    }
}
struct State<'a, G> {
    net: &'a G,
}
fn nodes_of<G: Net>(g: G) -> i64 {
    let _on = on("nodes_of");
    g.nodes()
}
fn state_of<G: Net>(g: &G) -> i64 {
    let _on = on("state_of");
    let st = State { net: g };
    nodes_of(st.net)
}
pub fn by_a_reference_in_a_field() -> i64 {
    let _on = on("by_a_reference_in_a_field");
    state_of(&Web(5))
}
