//! A trait the crate only imports: two of one word told apart by the module, a value the package makes by our impl,
//! a type it reads back by its name.
use crate::rec::{apart, on};
use quickcheck::{Arbitrary, Gen};
use serde::de::value::MapDeserializer;
use serde::{de, ser, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub struct Fault(i64);
impl Display for Fault {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        f.write_str("fault")
    }
}
impl std::error::Error for Fault {}
impl ser::Error for Fault {
    fn custom<T: Display>(_: T) -> Self {
        let _on = on("Fault::custom");
        Fault(1)
    }
}
impl de::Error for Fault {
    fn custom<T: Display>(_: T) -> Self {
        let _on = on("Fault::custom");
        Fault(2)
    }
}
mod asked {
    use super::Fault;
    use crate::rec::on;
    use serde::{de::Error as DeError, ser::Error as SerError};
    pub fn written() -> i64 {
        let _on = on("written");
        <Fault as SerError>::custom("w").0
    }
    pub fn read_back() -> i64 {
        let _on = on("read_back");
        <Fault as DeError>::custom("r").0
    }
}
pub fn two_traits_of_one_word() -> i64 {
    let _on = on("two_traits_of_one_word");
    asked::written() * 10 + asked::read_back()
}

#[derive(Clone, Debug)]
enum Step<K, V> {
    Put(K, V),
}
#[derive(Clone, Debug)]
struct Key(i64);
#[derive(Clone, Debug)]
struct Unasked(i64);
#[derive(Clone, Debug)]
struct Many<T>(T);
impl<K: Arbitrary, V: Arbitrary> Arbitrary for Step<K, V> {
    fn arbitrary(g: &mut Gen) -> Self {
        let _on = on("Step::arbitrary");
        Step::Put(K::arbitrary(g), V::arbitrary(g))
    }
}
impl Arbitrary for Key {
    fn arbitrary(_: &mut Gen) -> Self {
        let _on = on("Key::arbitrary");
        Key(3)
    }
}
impl Arbitrary for Unasked {
    fn arbitrary(_: &mut Gen) -> Self {
        let _on = on("Unasked::arbitrary");
        Unasked(4)
    }
}
impl<T: Arbitrary> Arbitrary for Many<Vec<T>> {
    fn arbitrary(g: &mut Gen) -> Self {
        let _on = on("Many::arbitrary");
        Many((0..2).map(|_| T::arbitrary(g)).collect())
    }
}
fn holds(steps: Many<Vec<Step<Key, i8>>>) -> bool {
    let _on = on("holds");
    steps.0.iter().all(|Step::Put(k, _)| k.0 == 3)
}
/// the library makes the steps, by the types `holds` says
pub fn made_by_the_package() -> i64 {
    let _on = on("made_by_the_package");
    apart(|| quickcheck::QuickCheck::new().tests(1).quickcheck(holds as fn(Many<Vec<Step<Key, i8>>>) -> bool));
    1
}

#[typetag::serde]
pub trait Part {
    fn weight(&self) -> i64;
}
#[derive(Serialize, Deserialize)]
struct Bolt {
    grams: i64,
}
#[typetag::serde]
impl Part for Bolt {
    fn weight(&self) -> i64 {
        let _on = on("Bolt::weight");
        self.grams
    }
}
/// no line makes a Bolt
pub fn read_back_by_its_name() -> i64 {
    let _on = on("read_back_by_its_name");
    let said = BTreeMap::from([("grams", 5i64)]);
    let part: Result<Box<dyn Part>, de::value::Error> = Deserialize::deserialize(MapDeserializer::new([("Bolt", said)].into_iter()));
    part.unwrap().weight()
}
