#![allow(dead_code, unused_imports)]

use std::collections::{VecDeque, BTreeMap};
use std::marker::PhantomData;
use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};
use crate::traits::{ContainerTraits, SizeWrite, SizeRead, Serialize, Deserialize, TextTraits};
use crate::serializer::Serializer;
use crate::deserializer::Deserializer;

// Implement ContainerTraits for Vec<T>
impl<T> ContainerTraits for Vec<T> {
    type Element = T;
    type SizeType = crate::traits::VarSize;

    fn len(&self) -> usize { <[T]>::len(self) }
    fn size(&self) -> usize { self.len() }
    fn is_resizable(&self) -> bool { true }
    fn is_contiguous(&self) -> bool { true }
    fn clear(&mut self) { Vec::clear(self); }
    fn insert_element(&mut self, elem: T) { self.push(elem); }
    fn for_each_element<F: FnMut(&T)>(&self, mut f: F) {
        for item in self.iter() { f(item); }
    }
    fn for_each_element_mut<F: FnMut(&mut T)>(&mut self, mut f: F) {
        for item in self.iter_mut() { f(item); }
    }
}

// Implement ContainerTraits for VecDeque<T>
impl<T> ContainerTraits for VecDeque<T> {
    type Element = T;
    type SizeType = crate::traits::VarSize;

    fn len(&self) -> usize { self.len() }
    fn size(&self) -> usize { self.len() }
    fn is_resizable(&self) -> bool { true }
    fn is_contiguous(&self) -> bool { false }
    fn clear(&mut self) { VecDeque::clear(self); }
    fn insert_element(&mut self, elem: T) { self.push_back(elem); }
    fn for_each_element<F: FnMut(&T)>(&self, mut f: F) {
        for item in self.iter() { f(item); }
    }
    fn for_each_element_mut<F: FnMut(&mut T)>(&mut self, mut f: F) {
        for item in self.iter_mut() { f(item); }
    }
}

// Implement ContainerTraits for BTreeMap<K, V>
impl<K: Clone + Ord, V: Clone + Default> ContainerTraits for BTreeMap<K, V> {
    type Element = (K, V);
    type SizeType = crate::traits::VarSize;

    fn len(&self) -> usize { self.len() }
    fn size(&self) -> usize { self.len() }
    fn is_resizable(&self) -> bool { true }
    fn is_contiguous(&self) -> bool { false }
    fn clear(&mut self) { BTreeMap::clear(self); }
    fn insert_element(&mut self, elem: (K, V)) { self.insert(elem.0, elem.1); }
    fn for_each_element<F: FnMut(&(K, V))>(&self, mut f: F) {
        for (k, v) in self.iter() {
            // clone to produce a tuple; avoids lifetime issues
            let pair = (k.clone(), v.clone());
            f(&pair);
        }
    }
    fn for_each_element_mut<F: FnMut(&mut (K, V))>(&mut self, _f: F) {
        // This method is only called for non-resizable containers; for map it is resizable,
        // but we must provide a body. After clear(), there are no elements; this will not execute.
    }
}

// Implement ContainerTraits for fixed-size array [T; N]
impl<T, const N: usize> ContainerTraits for [T; N] {
    type Element = T;
    type SizeType = ();

    fn len(&self) -> usize { N }
    fn size(&self) -> usize { N }
    fn is_resizable(&self) -> bool { false }
    fn is_contiguous(&self) -> bool { true }
    fn clear(&mut self) { panic!("Cannot clear fixed-size array"); }
    fn insert_element(&mut self, _elem: T) { panic!("Cannot insert into fixed-size array"); }
    fn for_each_element<F: FnMut(&T)>(&self, mut f: F) {
        for item in self.iter() { f(item); }
    }
    fn for_each_element_mut<F: FnMut(&mut T)>(&mut self, mut f: F) {
        for item in self.iter_mut() { f(item); }
    }
}

// Generic container serialization
pub fn serialize_container<A: OutputAdapter, C, T: ContainerTraits>(
    ser: &mut Serializer<A, C>,
    obj: &T,
    max_size: Option<usize>,
) where
    T::Element: Serialize,
{
    if obj.is_resizable() {
        let size = obj.len(); // element count
        if let Some(max) = max_size {
            assert!(size <= max, "container size {} exceeds max_size {}", size, max);
        }
        <T::SizeType as SizeWrite>::write_size(&mut ser.adapter, size);
    }
    obj.for_each_element(|elem: &T::Element| {
        Serialize::serialize(elem, ser);
    });
}

// Generic container deserialization
pub fn deserialize_container<A: InputAdapter, C, T: ContainerTraits>(
    des: &mut Deserializer<A, C>,
    obj: &mut T,
    max_size: Option<usize>,
) -> Result<(), ReaderError>
where
    T::Element: Deserialize + Default,
{
    if obj.is_resizable() {
        let size = <T::SizeType as SizeRead>::read_size(&mut des.adapter)?;
        if let Some(max) = max_size {
            if size > max {
                obj.clear();
                return Err(ReaderError::InvalidData);
            }
        }
        obj.clear();
        for _ in 0..size {
            let mut elem = T::Element::default();
            Deserialize::deserialize(&mut elem, des);
            obj.insert_element(elem);
        }
    } else {
        obj.for_each_element_mut(|elem: &mut T::Element| {
            Deserialize::deserialize(elem, des);
        });
    }
    Ok(())
}
