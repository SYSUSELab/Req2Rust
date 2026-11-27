#![allow(dead_code, unused_imports)]

// --- Wrapper types ---
#[derive(Debug, Clone, Copy)]
pub struct TextWrapper<T>(pub T);

pub struct ContainerWrapper<T>(pub T);

pub struct MaxSize<T> {
    pub val: T,
    pub max: usize,
}

// Convenience functions
pub fn as_text<T>(val: T) -> TextWrapper<T> { TextWrapper(val) }
pub fn as_container<T>(val: T) -> ContainerWrapper<T> { ContainerWrapper(val) }
pub fn max_size<T>(val: T, max: usize) -> MaxSize<T> { MaxSize { val, max } }

// Compile-time size assertions
pub fn assert_fundamental_type_sizes<const SHORT: usize, const INT: usize, const LONG: usize, const LONGLONG: usize>() {
    let _ = [()][(std::mem::size_of::<std::os::raw::c_short>() != SHORT) as usize];
    let _ = [()][(std::mem::size_of::<std::os::raw::c_int>() != INT) as usize];
    let _ = [()][(std::mem::size_of::<std::os::raw::c_long>() != LONG) as usize];
    let _ = [()][(std::mem::size_of::<std::os::raw::c_longlong>() != LONGLONG) as usize];
}

// --- Fundamental type serialization (using size-specific writing) ---
#[macro_export]
macro_rules! impl_serialize_for_fundamental {
    ($($t:ty => $size:expr),*) => {
        $(
            impl crate::traits::Serialize for $t
            where $t: crate::traits::Fundamental + crate::traits::HasSize<$size>
            {
                fn serialize<A: crate::adapter::OutputAdapter, C>(&self, serializer: &mut crate::serializer::Serializer<A, C>) {
                    serializer.value::<$size, $t>(*self);
                }
            }
            impl crate::traits::Deserialize for $t
            where $t: crate::traits::Fundamental + crate::traits::HasSize<$size>
            {
                fn deserialize<A: crate::adapter::InputAdapter, C>(&mut self, deserializer: &mut crate::deserializer::Deserializer<A, C>) {
                    let mut value = *self;
                    deserializer.value::<$size, $t>(&mut value).unwrap_or_else(|_| panic!("deserialize failed"));
                    *self = value;
                }
            }
        )*
    };
}

impl_serialize_for_fundamental! {
    i8 => 1, i16 => 2, i32 => 4, i64 => 8,
    u8 => 1, u16 => 2, u32 => 4, u64 => 8,
    f32 => 4, f64 => 8
}

impl crate::traits::Serialize for bool
where
    bool: crate::traits::HasSize<1>,
{
    fn serialize<A: crate::adapter::OutputAdapter, C>(&self, serializer: &mut crate::serializer::Serializer<A, C>) {
        serializer.value::<1, u8>(if *self { 1u8 } else { 0u8 });
    }
}

impl crate::traits::Deserialize for bool
where
    bool: crate::traits::HasSize<1>,
{
    fn deserialize<A: crate::adapter::InputAdapter, C>(&mut self, deserializer: &mut crate::deserializer::Deserializer<A, C>) {
        let mut byte: u8 = 0;
        deserializer.value::<1, u8>(&mut byte).expect("bool deserialize failed");
        *self = byte != 0;
    }
}

// --- Serialize/Deserialize for wrapper types ---
impl<T: crate::traits::TextTraits + crate::traits::ContainerTraits> crate::traits::Serialize for TextWrapper<T>
where
    <T as crate::traits::ContainerTraits>::Element: crate::traits::Serialize,
{
    fn serialize<A: crate::adapter::OutputAdapter, C>(&self, serializer: &mut crate::serializer::Serializer<A, C>) {
        serializer.text(&self.0, None);
    }
}

impl<T: crate::traits::TextTraits + crate::traits::ContainerTraits> crate::traits::Deserialize for TextWrapper<T>
where
    <T as crate::traits::ContainerTraits>::Element: crate::traits::Deserialize + Default,
{
    fn deserialize<A: crate::adapter::InputAdapter, C>(&mut self, deserializer: &mut crate::deserializer::Deserializer<A, C>) {
        // text deserialization may error; we propagate via panic for now, matching C++ assert
        let _ = deserializer.text(&mut self.0, None).map_err(|_| panic!("text deserialize failed"));
    }
}

impl<T: crate::traits::ContainerTraits> crate::traits::Serialize for ContainerWrapper<T>
where
    <T as crate::traits::ContainerTraits>::Element: crate::traits::Serialize,
{
    fn serialize<A: crate::adapter::OutputAdapter, C>(&self, serializer: &mut crate::serializer::Serializer<A, C>) {
        serializer.container(&self.0, None);
    }
}

impl<T: crate::traits::ContainerTraits> crate::traits::Deserialize for ContainerWrapper<T>
where
    <T as crate::traits::ContainerTraits>::Element: crate::traits::Deserialize + Default,
{
    fn deserialize<A: crate::adapter::InputAdapter, C>(&mut self, deserializer: &mut crate::deserializer::Deserializer<A, C>) {
        let _ = deserializer.container(&mut self.0, None).map_err(|_| panic!("container deserialize failed"));
    }
}

impl<T: crate::traits::ContainerTraits> crate::traits::Serialize for MaxSize<T>
where
    <T as crate::traits::ContainerTraits>::Element: crate::traits::Serialize,
{
    fn serialize<A: crate::adapter::OutputAdapter, C>(&self, serializer: &mut crate::serializer::Serializer<A, C>) {
        serializer.container(&self.val, Some(self.max));
    }
}

impl<T: crate::traits::ContainerTraits> crate::traits::Deserialize for MaxSize<T>
where
    <T as crate::traits::ContainerTraits>::Element: crate::traits::Deserialize + Default,
{
    fn deserialize<A: crate::adapter::InputAdapter, C>(&mut self, deserializer: &mut crate::deserializer::Deserializer<A, C>) {
        let _ = deserializer.container(&mut self.val, Some(self.max)).map_err(|_| panic!("max_size deserialize failed"));
    }
}
