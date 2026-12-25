//! What stands for a parameter, by its place: a pair, a graph in a wrapper in a wrapper, a list that holds nothing yet.
use crate::rec::on;
use std::ops::Deref;

/// A trait's function asked of the parameter, answered by a pair.
trait Key: Sized {
    fn first(of: &[Self]) -> i64;
}
impl<V> Key for (i64, V) {
    fn first(of: &[Self]) -> i64 {
        let _on = on("Key::first");
        of[0].0
    }
}
struct Node<A> {
    keys: Vec<A>,
}
impl<A: Key> Node<A> {
    fn least(&self) -> i64 {
        let _on = on("Node::least");
        A::first(&self.keys)
    }
}
pub fn a_pair_for_a_parameter() -> i64 {
    let _on = on("a_pair_for_a_parameter");
    Node { keys: vec![(1, "a")] }.least()
}

/// A graph, and wrappers of a graph that are graphs.
trait Graph {
    type Edge: Edge;
    fn edge(&self) -> Self::Edge;
}
trait Edge {
    fn source(&self) -> i64;
}
struct Net<W> {
    held: Vec<W>,
}
struct Road<W> {
    of: Option<W>,
}
impl<W> Edge for Road<W> {
    fn source(&self) -> i64 {
        let _on = on("Road::source");
        self.of.is_some() as i64
    }
}
impl<W> Graph for Net<W> {
    type Edge = Road<W>;
    fn edge(&self) -> Road<W> {
        let _on = on("Net::edge");
        Road { of: None }
    }
}
struct Back<G>(G);
struct Turned<E>(E);
impl<E: Edge> Edge for Turned<E> {
    fn source(&self) -> i64 {
        let _on = on("Turned::source");
        -self.0.source()
    }
}
impl<G: Graph> Graph for Back<G> {
    type Edge = Turned<G::Edge>;
    fn edge(&self) -> Self::Edge {
        let _on = on("Back::edge");
        Turned(self.0.edge())
    }
}
fn start<G: Graph>(g: &G) -> i64 {
    let _on = on("start");
    g.edge().source()
}
pub fn a_wrapper_in_a_wrapper() -> i64 {
    let _on = on("a_wrapper_in_a_wrapper");
    start(&Back(Back(Net::<u8> { held: Vec::new() })))
}
pub fn what_it_holds_is_not_said() -> usize {
    let _on = on("what_it_holds_is_not_said");
    let mut g = Net { held: Vec::new() };
    start(&g);
    g.held.push(1u8);
    g.held.len()
}

/// Two `new`, told apart by how many they take.
struct Grid<const R: usize>([i64; R]);
impl Grid<1> {
    fn new(a: i64) -> Self {
        let _on = on("Grid1::new");
        Grid([a])
    }
}
impl Grid<2> {
    fn new(a: i64, b: i64) -> Self {
        let _on = on("Grid2::new");
        Grid([a, b])
    }
}
pub fn by_how_many() -> i64 {
    let _on = on("by_how_many");
    Grid::<2>::new(1, 2).0[1]
}

/// `clone` of a type that derives it is its own, and not of what it lends itself as.
struct Inner(i64);
impl Clone for Inner {
    fn clone(&self) -> Self {
        let _on = on("Inner::clone");
        Inner(self.0)
    }
}
#[derive(Clone)]
struct Outer {
    n: i64,
    lent: &'static Inner,
}
static ONE: Inner = Inner(1);
impl Deref for Outer {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        self.lent
    }
}
pub fn a_clone_of_its_own() -> i64 {
    let _on = on("a_clone_of_its_own");
    let o = Outer { n: 2, lent: &ONE };
    o.clone().n
}
