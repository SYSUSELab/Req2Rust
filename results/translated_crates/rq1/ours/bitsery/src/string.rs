#![allow(dead_code, unused_imports)]

use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};
use crate::traits::{ContainerTraits, TextTraits, SizeWrite, SizeRead, Serialize, Deserialize};
use crate::serializer::Serializer;
use crate::deserializer::Deserializer;

// Private safe helper to push a byte into a String, encapsulating unsafe.
fn push_byte(s: &mut String, b: u8) {
    unsafe { s.as_mut_vec().push(b); }
}

// Implement ContainerTraits for String (as a container of u8)
impl ContainerTraits for String {
    type Element = u8;
    type SizeType = crate::traits::VarSize;

    fn len(&self) -> usize { str::len(self) }
    fn size(&self) -> usize { self.len() }
    fn is_resizable(&self) -> bool { true }
    fn is_contiguous(&self) -> bool { true }
    fn clear(&mut self) { String::clear(self); }
    fn insert_element(&mut self, elem: u8) {
        push_byte(self, elem);
    }
    fn for_each_element<F: FnMut(&u8)>(&self, mut f: F) {
        for b in self.bytes() { f(&b); }
    }
    fn for_each_element_mut<F: FnMut(&mut u8)>(&mut self, _f: F) {
        // mutable byte iteration is unsafe; the deserialization path uses clear+insert,
        // so this method is never invoked for resizable containers.
    }
}

// Implement TextTraits for String
impl TextTraits for String {
    fn add_nul() -> bool { false }
    fn length(&self) -> usize { str::len(self) }
}

// Generic wide string type: a vector of T code units, mimicking C++ std::wstring
#[derive(Debug, Clone, Default)]
pub struct WString<T>(pub Vec<T>);

// Type aliases for backward compatibility and cross-platform support
pub type WideString = WString<u16>;
pub type WideString32 = WString<u32>;

// Implement ContainerTraits for WString<T>
impl<T> ContainerTraits for WString<T> {
    type Element = T;
    type SizeType = crate::traits::VarSize;

    fn len(&self) -> usize { self.0.len() }
    fn size(&self) -> usize { self.len() }
    fn is_resizable(&self) -> bool { true }
    fn is_contiguous(&self) -> bool { true }
    fn clear(&mut self) { self.0.clear(); }
    fn insert_element(&mut self, elem: T) {
        self.0.push(elem);
    }
    fn for_each_element<F: FnMut(&T)>(&self, mut f: F) {
        for e in &self.0 { f(e); }
    }
    fn for_each_element_mut<F: FnMut(&mut T)>(&mut self, _f: F) {
        // mutable element iteration is unsafe; deserialization uses clear+insert,
        // so this method is never invoked for resizable containers.
    }
}

// Implement TextTraits for WString<T>
impl<T> TextTraits for WString<T> {
    fn add_nul() -> bool { false }
    fn length(&self) -> usize { self.0.len() }
}

// Serialize a text type (writes size then elements)
pub fn serialize_text<A: OutputAdapter, C, T: TextTraits + ContainerTraits>(
    ser: &mut Serializer<A, C>,
    obj: &T,
    max_size: Option<usize>,
) where
    T::Element: Serialize,
{
    let length = obj.length();
    if let Some(max) = max_size {
        assert!(length <= max, "text length {} exceeds max_size {}", length, max);
    }
    <T::SizeType as SizeWrite>::write_size(&mut ser.adapter, length);
    obj.for_each_element(|elem: &T::Element| {
        Serialize::serialize(elem, ser);
    });
}

// Deserialize a text type
pub fn deserialize_text<A: InputAdapter, C, T: TextTraits + ContainerTraits>(
    des: &mut Deserializer<A, C>,
    obj: &mut T,
    max_size: Option<usize>,
) -> Result<(), ReaderError>
where
    T::Element: Deserialize + Default,
{
    let length = <T::SizeType as SizeRead>::read_size(&mut des.adapter)?;
    if let Some(max) = max_size {
        if length > max {
            obj.clear();
            return Err(ReaderError::InvalidData);
        }
    }
    obj.clear();
    for _ in 0..length {
        let mut elem = T::Element::default();
        Deserialize::deserialize(&mut elem, des);
        obj.insert_element(elem);
    }
    Ok(())
}

// Implement Serialize/Deserialize for String using text path
impl Serialize for String {
    fn serialize<A: OutputAdapter, C>(&self, ser: &mut Serializer<A, C>) {
        ser.text(self, None);
    }
}

impl Deserialize for String {
    fn deserialize<A: InputAdapter, C>(&mut self, des: &mut Deserializer<A, C>) {
        des.text(self, None).unwrap_or_else(|e| panic!("deserialize string failed: {:?}", e));
    }
}

// Implement Serialize/Deserialize for WString<T> using text path
impl<T: Serialize> Serialize for WString<T> {
    fn serialize<A: OutputAdapter, C>(&self, ser: &mut Serializer<A, C>) {
        ser.text(self, None);
    }
}

impl<T: Deserialize + Default> Deserialize for WString<T> {
    fn deserialize<A: InputAdapter, C>(&mut self, des: &mut Deserializer<A, C>) {
        des.text(self, None).unwrap_or_else(|e| panic!("deserialize WString failed: {:?}", e));
    }
}
