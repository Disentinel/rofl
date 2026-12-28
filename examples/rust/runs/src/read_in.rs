//! What stands between a format of serde and a type: a function an attribute names, a reader that hands every shape to one,
//! a visitor that is its own seed, a variant read by hand.
use crate::format::{written, Bad, Out};
use crate::rec::on;
use serde::de::{self, Deserialize, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, Serializer};
use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;
use std::str::SplitWhitespace;

struct Word<'a>(Cow<'a, str>);
impl<'de> Deserializer<'de> for Word<'de> {
    type Error = Bad;
    fn deserialize_any<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("Word::deserialize_any");
        match self.0 {
            Cow::Borrowed(text) => v.visit_borrowed_str(text),
            Cow::Owned(text) => v.visit_string(text),
        }
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct
        newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}
struct Pairs<'a>(SplitWhitespace<'a>);
impl<'de> MapAccess<'de> for Pairs<'de> {
    type Error = Bad;
    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Bad> {
        let _on = on("Pairs::next_key_seed");
        self.0.next().map(|word| seed.deserialize(Word(Cow::Owned(word.into())))).transpose()
    }
    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Bad> {
        let _on = on("Pairs::next_value_seed");
        seed.deserialize(Word(Cow::Borrowed(self.0.next().unwrap())))
    }
}
struct Row<'a>(SplitWhitespace<'a>);
impl<'de> SeqAccess<'de> for Row<'de> {
    type Error = Bad;
    fn next_element_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, Bad> {
        let _on = on("Row::next_element_seed");
        self.0.next().map(|word| seed.deserialize(Word(Cow::Borrowed(word)))).transpose()
    }
}
struct Doc<'a>(&'a str);
impl<'de> Deserializer<'de> for Doc<'de> {
    type Error = Bad;
    fn deserialize_any<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("Doc::deserialize_any");
        v.visit_map(Pairs(self.0.split_whitespace()))
    }
    fn deserialize_seq<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("Doc::deserialize_seq");
        v.visit_seq(Row(self.0.split_whitespace()))
    }
    fn deserialize_enum<V: Visitor<'de>>(self, _: &'static str, _: &'static [&'static str], v: V) -> Result<V::Value, Bad> {
        let _on = on("Doc::deserialize_enum");
        v.visit_enum(One(self.0))
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit unit_struct
        newtype_struct tuple tuple_struct map struct identifier ignored_any
    }
}
struct One<'a>(&'a str);
impl<'de> EnumAccess<'de> for One<'de> {
    type Error = Bad;
    type Variant = Self;
    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Self), Bad> {
        let _on = on("One::variant_seed");
        let (name, rest) = self.0.split_once(' ').unwrap();
        Ok((seed.deserialize(Word(Cow::Borrowed(name)))?, One(rest)))
    }
}
impl<'de> VariantAccess<'de> for One<'de> {
    type Error = Bad;
    fn unit_variant(self) -> Result<(), Bad> {
        Ok(())
    }
    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Bad> {
        seed.deserialize(Doc(self.0))
    }
    fn tuple_variant<V: Visitor<'de>>(self, _: usize, v: V) -> Result<V::Value, Bad> {
        de::Deserializer::deserialize_seq(Doc(self.0), v)
    }
    fn struct_variant<V: Visitor<'de>>(self, fields: &'static [&'static str], v: V) -> Result<V::Value, Bad> {
        let _on = on("One::struct_variant");
        de::Deserializer::deserialize_struct(Doc(self.0), "", fields, v)
    }
}
fn taken<'de, T: Deserialize<'de>>(text: &'de str) -> Result<T, Bad> {
    let _on = on("taken");
    let it = Deserialize::deserialize(Doc(text))?;
    Ok(it)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Stay {
    #[serde(deserialize_with = "nights")]
    nights: i32,
    #[serde(with = "Loud")]
    town: String,
}
fn nights<'de, D: Deserializer<'de>>(d: D) -> Result<i32, D::Error> {
    let _on = on("nights");
    d.deserialize_any(Nights)
}
struct Nights;
impl<'de> Visitor<'de> for Nights {
    type Value = i32;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("how many nights")
    }
    fn visit_str<E: de::Error>(self, text: &str) -> Result<i32, E> {
        let _on = on("Nights::visit_str");
        text.parse().map_err(E::custom)
    }
}
enum Loud {}
impl Loud {
    fn serialize<S: Serializer>(town: &str, s: S) -> Result<S::Ok, S::Error> {
        let _on = on("Loud::serialize");
        s.serialize_str(&town.to_uppercase())
    }
    fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        let _on = on("Loud::deserialize");
        Ok(String::deserialize(d)?.to_lowercase())
    }
}
pub fn by_the_functions_of_its_fields() -> String {
    let _on = on("by_the_functions_of_its_fields");
    let stay: Stay = taken("nights 3 town OSLO").unwrap();
    written(&stay).unwrap()
}

/// A variant whose fields the same visitor reads.
struct Way(String);
impl<'de> Deserialize<'de> for Way {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Way, D::Error> {
        let _on = on("Way::deserialize");
        d.deserialize_enum("Way", &["Road"], WayVisitor)
    }
}
struct WayVisitor;
impl<'de> Visitor<'de> for WayVisitor {
    type Value = Way;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a way")
    }
    fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<Way, A::Error> {
        let _on = on("WayVisitor::visit_enum");
        let (_, variant): (String, _) = data.variant()?;
        variant.struct_variant(&["to"], self)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut data: A) -> Result<Way, A::Error> {
        let _on = on("WayVisitor::visit_map");
        let entry: Option<(String, String)> = data.next_entry()?;
        Ok(Way(entry.unwrap().1))
    }
}
pub fn a_variant_by_hand() -> usize {
    let _on = on("a_variant_by_hand");
    taken::<Way>("Road to Rome").unwrap().0.len()
}

struct Set(Vec<String>);
impl From<Vec<String>> for Set {
    fn from(all: Vec<String>) -> Set {
        let _on = on("Set::from");
        Set(all)
    }
}
struct Listed<S>(PhantomData<S>);
impl<S> Listed<S> {
    fn new() -> Self {
        let _on = on("Listed::new");
        Listed(PhantomData)
    }
}
impl<'de, S: From<Vec<String>>> Visitor<'de> for Listed<S> {
    type Value = S;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a list")
    }
    fn visit_seq<R: SeqAccess<'de>>(self, mut row: R) -> Result<S, R::Error> {
        let _on = on("Listed::visit_seq");
        let mut all: Vec<String> = Vec::new();
        while let Some(it) = row.next_element::<String>()? {
            all.push(it);
        }
        Ok(From::from(all))
    }
}
impl<'de> Deserialize<'de> for Set {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let _on = on("Set::deserialize");
        d.deserialize_seq(Listed::new())
    }
}
pub fn a_visitor_that_gives_what_is_asked() -> usize {
    let _on = on("a_visitor_that_gives_what_is_asked");
    taken::<Set>("a b c").unwrap().0.len()
}

struct Key;
impl<'de> DeserializeSeed<'de> for Key {
    type Value = usize;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<usize, D::Error> {
        let _on = on("Key::deserialize");
        d.deserialize_str(self)
    }
}
impl<'de> Visitor<'de> for Key {
    type Value = usize;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a key")
    }
    fn visit_str<E: de::Error>(self, text: &str) -> Result<usize, E> {
        let _on = on("Key::visit_str");
        Ok(text.len())
    }
}
pub fn a_visitor_that_is_its_seed() -> usize {
    let _on = on("a_visitor_that_is_its_seed");
    Pairs("miles 3".split_whitespace()).next_key_seed(Key).unwrap().unwrap()
}

struct Entries(Out);
impl SerializeMap for Entries {
    type Ok = ();
    type Error = Bad;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), Bad> {
        let _on = on("Entries::serialize_key");
        key.serialize(&mut self.0)
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), Bad> {
        let _on = on("Entries::serialize_value");
        value.serialize(&mut self.0)
    }
    fn end(self) -> Result<(), Bad> {
        Ok(())
    }
}
struct Mark(i32);
impl Serialize for Mark {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let _on = on("Mark::serialize");
        s.serialize_i32(self.0)
    }
}
pub fn an_entry_by_the_name_of_the_trait() -> usize {
    let _on = on("an_entry_by_the_name_of_the_trait");
    let mut to = Entries(Out(Vec::new()));
    SerializeMap::serialize_entry(&mut to, &Mark(1), &Mark(2)).unwrap();
    to.0 .0.len()
}
