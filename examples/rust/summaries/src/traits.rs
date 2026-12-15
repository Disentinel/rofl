// a trait's method: through `dyn`, through a generic bound, and on one known type

pub trait Shape {
    fn tag(&self, t: String) -> String;
}

pub struct Keep;
pub struct Lose;

impl Shape for Keep {
    fn tag(&self, t: String) -> String {
        t
    }
}

impl Shape for Lose {
    fn tag(&self, t: String) -> String {
        t.to_lowercase()
    }
}

pub fn by_dyn(s: &dyn Shape, d: String) -> String {
    s.tag(d)
}

pub fn by_gen<S: Shape>(s: &S, e: String) -> String {
    s.tag(e)
}

pub fn only_lose(l: &Lose, u: String) -> String {
    l.tag(u)
}
