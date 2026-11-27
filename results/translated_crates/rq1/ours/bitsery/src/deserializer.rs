#![allow(dead_code, unused_imports)]

use crate::adapter::InputAdapter;
use crate::config::EndiannessType;
use crate::adapter::ReaderError;
use crate::container;
use crate::string;
use crate::traits::{ContainerTraits, TextTraits, Serialize, Deserialize, ContextAccess, OptionalContext, Fundamental};
pub struct Deserializer<A: InputAdapter, C> {
    pub adapter: A,
    pub context: C,
    pub endianness: EndiannessType,
}

impl<A: InputAdapter, C> Deserializer<A, C> {
    pub fn new(adapter: A, context: C) -> Self {
        Self { adapter, context, endianness: EndiannessType::LittleEndian }
    }

    pub fn with_endianness(adapter: A, context: C, endianness: EndiannessType) -> Self {
        Self { adapter, context, endianness }
    }

    pub fn adapter(&self) -> &A {
        &self.adapter
    }

    pub fn adapter_mut(&mut self) -> &mut A {
        &mut self.adapter
    }

    pub fn context<T: 'static>(&self) -> &T
    where
        C: crate::traits::ContextAccess<T>,
    {
        crate::traits::ContextAccess::access(&self.context)
    }

    pub fn context_or_null<T: 'static>(&self) -> Option<&T>
    where
        C: crate::traits::ContextAccess<T>,
    {
        Some(crate::traits::ContextAccess::access(&self.context))
    }

    pub fn value<const VSIZE: usize, T: Fundamental + crate::traits::HasSize<VSIZE>>(&mut self, v: &mut T) -> Result<(), ReaderError> {
        let read = crate::fundamental::read_value::<VSIZE, T, A>(&mut self.adapter, self.endianness)?;
        *v = read;
        Ok(())
    }

    pub fn text<T: crate::traits::TextTraits + crate::traits::ContainerTraits>(&mut self, obj: &mut T, max_size: Option<usize>) -> Result<(), ReaderError>
    where
        <T as crate::traits::ContainerTraits>::Element: crate::traits::Deserialize + Default,
{
        crate::string::deserialize_text(self, obj, max_size)
    }

    pub fn container<T: crate::traits::ContainerTraits>(&mut self, obj: &mut T, max_size: Option<usize>) -> Result<(), ReaderError>
    where
        <T as crate::traits::ContainerTraits>::Element: crate::traits::Deserialize + Default,
{
        crate::container::deserialize_container(self, obj, max_size)
    }

    pub fn object<T: Deserialize>(&mut self, obj: &mut T) {
        obj.deserialize(self);
    }
}
