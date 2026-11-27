#![allow(dead_code, unused_imports)]

use crate::adapter::OutputAdapter;
use crate::config::EndiannessType;
use crate::container;
use crate::string;
use crate::traits::{ContainerTraits, TextTraits, Serialize, Deserialize, ContextAccess, OptionalContext, Fundamental};
pub struct Serializer<A: OutputAdapter, C> {
    pub adapter: A,
    pub context: C,
    pub endianness: EndiannessType,
}

impl<A: OutputAdapter, C> Serializer<A, C> {
    pub fn new(adapter: A, context: C) -> Self {
        Self { adapter, context, endianness: EndiannessType::LittleEndian }
    }

    pub fn with_endianness(adapter: A, context: C, endianness: EndiannessType) -> Self {
        Self { adapter, context, endianness }
    }

    pub fn context<T>(&self) -> &T
    where
        C: crate::traits::ContextAccess<T>,
    {
        crate::traits::ContextAccess::access(&self.context)
    }

    pub fn context_or_null<T>(&self) -> Option<&T>
    where
        C: crate::traits::OptionalContext<T>,
    {
        crate::traits::OptionalContext::access(&self.context)
    }

    pub fn adapter_mut(&mut self) -> &mut A {
        &mut self.adapter
    }

    pub fn value<const VSIZE: usize, T: Fundamental + crate::traits::HasSize<VSIZE>>(&mut self, v: T) {
        crate::fundamental::write_value::<VSIZE, T, A>(&mut self.adapter, v, self.endianness);
    }

    pub fn text<T: crate::traits::TextTraits + crate::traits::ContainerTraits>(&mut self, obj: &T, max_size: Option<usize>)
    where
        <T as crate::traits::ContainerTraits>::Element: crate::traits::Serialize,
{
        crate::string::serialize_text(self, obj, max_size);
    }

    pub fn container<T: crate::traits::ContainerTraits>(&mut self, obj: &T, max_size: Option<usize>)
    where
        <T as crate::traits::ContainerTraits>::Element: crate::traits::Serialize,
{
        crate::container::serialize_container(self, obj, max_size);
    }

    pub fn object<T: Serialize>(&mut self, obj: &T) {
        obj.serialize(self);
    }
}
