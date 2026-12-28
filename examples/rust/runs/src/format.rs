//! A format of serde: a number and a text are a word each, a list and a struct stand between `(` and `)`. What
//! `#[derive(Serialize, Deserialize)]` writes, and serde's own impls for a `Vec` and an `Option`, run between the functions here.
use crate::rec::on;
use serde::de::{self, Deserialize, DeserializeSeed, Deserializer, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde::ser::{self, Serialize, SerializeSeq, SerializeStruct, SerializeTupleVariant, Serializer};
use std::fmt::{self, Display};

#[derive(Debug)]
pub struct Bad(String);
impl Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Bad {}
impl ser::Error for Bad {
    fn custom<T: Display>(said: T) -> Bad {
        Bad(said.to_string())
    }
}
impl de::Error for Bad {
    fn custom<T: Display>(said: T) -> Bad {
        let _on = on("Bad::custom");
        Bad(said.to_string())
    }
}

pub struct Out(pub(crate) Vec<String>);
impl Out {
    fn put(&mut self, word: &str) {
        let _on = on("Out::put");
        self.0.push(word.to_string());
    }
}
macro_rules! not_written {
    ($($name:ident($($t:ty),*) -> $gives:ty;)*) => { $(fn $name(self, $(_: $t),*) -> Result<$gives, Bad> { Err(Bad("not written".into())) })* };
}
impl<'a> Serializer for &'a mut Out {
    type Ok = ();
    type Error = Bad;
    type SerializeSeq = Parts<'a>;
    type SerializeStruct = Parts<'a>;
    type SerializeTupleVariant = Parts<'a>;
    type SerializeTuple = ser::Impossible<(), Bad>;
    type SerializeTupleStruct = ser::Impossible<(), Bad>;
    type SerializeMap = ser::Impossible<(), Bad>;
    type SerializeStructVariant = ser::Impossible<(), Bad>;
    fn serialize_i32(self, v: i32) -> Result<(), Bad> {
        let _on = on("Out::serialize_i32");
        self.put(&v.to_string());
        Ok(())
    }
    fn serialize_u8(self, v: u8) -> Result<(), Bad> {
        let _on = on("Out::serialize_u8");
        self.put(&v.to_string());
        Ok(())
    }
    fn serialize_str(self, v: &str) -> Result<(), Bad> {
        let _on = on("Out::serialize_str");
        self.put(v);
        Ok(())
    }
    fn serialize_none(self) -> Result<(), Bad> {
        let _on = on("Out::serialize_none");
        self.put("-");
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<(), Bad> {
        let _on = on("Out::serialize_some");
        self.put("+");
        v.serialize(self)
    }
    fn serialize_unit_variant(self, _: &'static str, _: u32, name: &'static str) -> Result<(), Bad> {
        let _on = on("Out::serialize_unit_variant");
        self.put(name);
        Ok(())
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(self, _: &'static str, _: u32, name: &'static str, v: &T) -> Result<(), Bad> {
        let _on = on("Out::serialize_newtype_variant");
        self.put(name);
        v.serialize(self)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Parts<'a>, Bad> {
        let _on = on("Out::serialize_seq");
        self.put("(");
        Ok(Parts(self))
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Parts<'a>, Bad> {
        let _on = on("Out::serialize_struct");
        self.put("(");
        Ok(Parts(self))
    }
    fn serialize_tuple_variant(self, _: &'static str, _: u32, name: &'static str, _: usize) -> Result<Parts<'a>, Bad> {
        let _on = on("Out::serialize_tuple_variant");
        self.put(name);
        Ok(Parts(self))
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, _: &'static str, _: &T) -> Result<(), Bad> {
        Err(Bad("not written".into()))
    }
    not_written! {
        serialize_bool(bool) -> (); serialize_i8(i8) -> (); serialize_i16(i16) -> (); serialize_i64(i64) -> (); serialize_u16(u16) -> ();
        serialize_u32(u32) -> (); serialize_u64(u64) -> (); serialize_f32(f32) -> (); serialize_f64(f64) -> (); serialize_char(char) -> ();
        serialize_bytes(&[u8]) -> (); serialize_unit() -> (); serialize_unit_struct(&'static str) -> ();
        serialize_tuple(usize) -> Self::SerializeTuple; serialize_tuple_struct(&'static str, usize) -> Self::SerializeTupleStruct;
        serialize_map(Option<usize>) -> Self::SerializeMap;
        serialize_struct_variant(&'static str, u32, &'static str, usize) -> Self::SerializeStructVariant;
    }
}
pub struct Parts<'a>(&'a mut Out);
impl SerializeSeq for Parts<'_> {
    type Ok = ();
    type Error = Bad;
    fn serialize_element<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Bad> {
        let _on = on("Parts::serialize_element");
        v.serialize(&mut *self.0)
    }
    fn end(self) -> Result<(), Bad> {
        let _on = on("Parts::end");
        self.0.put(")");
        Ok(())
    }
}
impl SerializeStruct for Parts<'_> {
    type Ok = ();
    type Error = Bad;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, name: &'static str, v: &T) -> Result<(), Bad> {
        let _on = on("Parts::serialize_field");
        self.0.put(name);
        v.serialize(&mut *self.0)
    }
    fn end(self) -> Result<(), Bad> {
        let _on = on("Parts::end");
        self.0.put(")");
        Ok(())
    }
}
impl SerializeTupleVariant for Parts<'_> {
    type Ok = ();
    type Error = Bad;
    fn serialize_field<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), Bad> {
        let _on = on("Parts::serialize_field");
        v.serialize(&mut *self.0)
    }
    fn end(self) -> Result<(), Bad> {
        let _on = on("Parts::end");
        Ok(())
    }
}
pub fn written<T: Serialize>(v: &T) -> Result<String, Bad> {
    let _on = on("written");
    let mut out = Out(Vec::new());
    v.serialize(&mut out)?;
    Ok(out.0.join(" "))
}

pub struct In<'de>(std::iter::Peekable<std::str::SplitWhitespace<'de>>);
impl<'de> In<'de> {
    fn word(&mut self) -> Result<&'de str, Bad> {
        let _on = on("In::word");
        self.0.next().ok_or(Bad("no more".into()))
    }
}
macro_rules! not_read {
    ($($name:ident($($t:ty),*);)*) => { $(fn $name<V: Visitor<'de>>(self, $(_: $t,)* _: V) -> Result<V::Value, Bad> { Err(Bad("not read".into())) })* };
}
impl<'de> Deserializer<'de> for &mut In<'de> {
    type Error = Bad;
    fn deserialize_i32<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_i32");
        v.visit_i32(self.word()?.parse().map_err(|_| Bad("no number".into()))?)
    }
    fn deserialize_u8<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_u8");
        v.visit_u8(self.word()?.parse().map_err(|_| Bad("no number".into()))?)
    }
    fn deserialize_string<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_string");
        v.visit_str(self.word()?)
    }
    fn deserialize_str<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_str");
        v.visit_str(self.word()?)
    }
    fn deserialize_identifier<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_identifier");
        v.visit_str(self.word()?)
    }
    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_option");
        if self.word()? == "-" { v.visit_none() } else { v.visit_some(self) }
    }
    fn deserialize_seq<V: Visitor<'de>>(self, v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_seq");
        self.word()?;
        v.visit_seq(Items(self))
    }
    fn deserialize_struct<V: Visitor<'de>>(self, _: &'static str, _: &'static [&'static str], v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_struct");
        self.word()?;
        v.visit_map(Items(self))
    }
    fn deserialize_enum<V: Visitor<'de>>(self, _: &'static str, _: &'static [&'static str], v: V) -> Result<V::Value, Bad> {
        let _on = on("In::deserialize_enum");
        v.visit_enum(Items(self))
    }
    not_read! {
        deserialize_any(); deserialize_bool(); deserialize_i8(); deserialize_i16(); deserialize_i64(); deserialize_u16(); deserialize_u32();
        deserialize_u64(); deserialize_f32(); deserialize_f64(); deserialize_char(); deserialize_bytes(); deserialize_byte_buf();
        deserialize_unit(); deserialize_map(); deserialize_ignored_any(); deserialize_unit_struct(&'static str);
        deserialize_newtype_struct(&'static str); deserialize_tuple(usize); deserialize_tuple_struct(&'static str, usize);
    }
}
pub struct Items<'a, 'de>(&'a mut In<'de>);
impl Items<'_, '_> {
    fn is_last(&mut self) -> bool {
        let _on = on("Items::is_last");
        self.0 .0.next_if_eq(&")").is_some()
    }
}
impl<'de> SeqAccess<'de> for Items<'_, 'de> {
    type Error = Bad;
    fn next_element_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, Bad> {
        let _on = on("Items::next_element_seed");
        if self.is_last() { Ok(None) } else { seed.deserialize(&mut *self.0).map(Some) }
    }
}
impl<'de> MapAccess<'de> for Items<'_, 'de> {
    type Error = Bad;
    fn next_key_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, Bad> {
        let _on = on("Items::next_key_seed");
        if self.is_last() { Ok(None) } else { seed.deserialize(&mut *self.0).map(Some) }
    }
    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, Bad> {
        let _on = on("Items::next_value_seed");
        seed.deserialize(&mut *self.0)
    }
}
impl<'de> EnumAccess<'de> for Items<'_, 'de> {
    type Error = Bad;
    type Variant = Self;
    fn variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Self), Bad> {
        let _on = on("Items::variant_seed");
        Ok((seed.deserialize(&mut *self.0)?, self))
    }
}
impl<'de> VariantAccess<'de> for Items<'_, 'de> {
    type Error = Bad;
    fn unit_variant(self) -> Result<(), Bad> {
        let _on = on("Items::unit_variant");
        Ok(())
    }
    fn newtype_variant_seed<S: DeserializeSeed<'de>>(self, seed: S) -> Result<S::Value, Bad> {
        let _on = on("Items::newtype_variant_seed");
        seed.deserialize(self.0)
    }
    fn tuple_variant<V: Visitor<'de>>(self, _: usize, v: V) -> Result<V::Value, Bad> {
        let _on = on("Items::tuple_variant");
        v.visit_seq(self)
    }
    fn struct_variant<V: Visitor<'de>>(self, _: &'static [&'static str], _: V) -> Result<V::Value, Bad> {
        Err(Bad("not read".into()))
    }
}
pub fn read<'de, T: Deserialize<'de>>(text: &'de str) -> Result<T, Bad> {
    let _on = on("read");
    T::deserialize(&mut In(text.split_whitespace().peekable()))
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Trip {
    miles: i32,
    stops: Vec<Stop>,
    guide: Option<Guide>,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Stop {
    Rest,
    Town(String),
    Camp(u8, i32),
}
/// Written and read by hand: a text of two parts.
pub struct Guide(String, u8);
impl Serialize for Guide {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let _on = on("Guide::serialize");
        s.collect_str(&format!("{}:{}", self.0, self.1))
    }
}
impl<'de> Deserialize<'de> for Guide {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Guide, D::Error> {
        let _on = on("Guide::deserialize");
        d.deserialize_str(GuideVisitor)
    }
}
struct GuideVisitor;
impl<'de> Visitor<'de> for GuideVisitor {
    type Value = Guide;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a guide")
    }
    fn visit_str<E: de::Error>(self, text: &str) -> Result<Guide, E> {
        let _on = on("GuideVisitor::visit_str");
        let (name, age) = text.split_once(':').ok_or_else(|| E::custom("no age"))?;
        Ok(Guide(name.into(), age.parse().map_err(E::custom)?))
    }
}

pub fn a_struct_written() -> String {
    let _on = on("a_struct_written");
    let trip = Trip { miles: 7, stops: vec![Stop::Rest, Stop::Town("Oslo".into()), Stop::Camp(2, 5)], guide: Some(Guide("Ada".into(), 40)) };
    written(&trip).unwrap()
}
pub fn a_struct_read() -> bool {
    let _on = on("a_struct_read");
    let trip: Trip = read("( miles 7 stops ( Rest Town Oslo Camp 2 5 ) guide + Ada:40 )").unwrap();
    trip.stops.len() == 3 && trip.guide.is_some()
}
pub fn a_list_of_none() -> String {
    let _on = on("a_list_of_none");
    written(&vec![None::<u8>]).unwrap()
}
pub fn a_text_that_is_no_guide() -> bool {
    let _on = on("a_text_that_is_no_guide");
    read::<Guide>("Ada").is_err()
}

impl Bad {
    fn len(&self) -> i64 {
        let _on = on("Bad::len");
        self.0.len() as i64
    }
}
fn read_or_len<T: de::DeserializeOwned>(text: &str) -> Result<T, i64> {
    let _on = on("read_or_len");
    let mut from = In(text.split_whitespace().peekable());
    T::deserialize(&mut from).map_err(|bad| bad.len())
}
pub fn a_fault_of_the_reader() -> i64 {
    let _on = on("a_fault_of_the_reader");
    read_or_len::<i32>("x").unwrap_err()
}
