//! THE PAGES CORE: a pass as meetings by key. A fact is filed under each key a premise asks it by (the relation, and
//! the values of the arguments bound when that premise is reached); a rule's partial instance meets only the facts
//! under its own key. Relations settle by strongly connected components, lowest first, each to its fixpoint by news:
//! the facts a round made new meet every rule of the component that reads them, at that premise, the rest of the body
//! read over all that stands. Conclusions go through `conclude`, so the store, its firings and the state are what any
//! pass writes. A pass this core cannot evaluate yet (`pages_unfit` says why) is evaluated by the rounds.
use super::*;


impl Sealed {
}




impl Eval {


















}

impl Eval {

}



/// The keys of the news a firing begun here reads at the nodes that met them, by their tags.
pub(super) type Sieves = Vec<(dist::Tag, dist::Sieve)>;

#[cfg(test)]
mod tests {
    use super::*;


}
