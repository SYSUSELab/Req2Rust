// bitsery - 公共 API trait
// 定义 Serializer 和 Deserializer 共享的接口

use crate::common::*;
use crate::traits::*;

/// 基本类型的值大小标记 trait
pub trait SizedValue {
    const SIZE: usize;
}

impl SizedValue for u8 { const SIZE: usize = 1; }
impl SizedValue for u16 { const SIZE: usize = 2; }
impl SizedValue for u32 { const SIZE: usize = 4; }
impl SizedValue for u64 { const SIZE: usize = 8; }
impl SizedValue for usize { const SIZE: usize = std::mem::size_of::<usize>(); }
impl SizedValue for i8 { const SIZE: usize = 1; }
impl SizedValue for i16 { const SIZE: usize = 2; }
impl SizedValue for i32 { const SIZE: usize = 4; }
impl SizedValue for i64 { const SIZE: usize = 8; }
impl SizedValue for isize { const SIZE: usize = std::mem::size_of::<isize>(); }
impl SizedValue for f32 { const SIZE: usize = 4; }
impl SizedValue for f64 { const SIZE: usize = 8; }

/// 基础类型标记（整数、浮点，不含 bool）
pub trait Fundamental: Copy + 'static + SizedValue {}

impl Fundamental for u8 {}
impl Fundamental for u16 {}
impl Fundamental for u32 {}
impl Fundamental for u64 {}
impl Fundamental for usize {}
impl Fundamental for i8 {}
impl Fundamental for i16 {}
impl Fundamental for i32 {}
impl Fundamental for i64 {}
impl Fundamental for isize {}
impl Fundamental for f32 {}
impl Fundamental for f64 {}

/// SerializerApi - Serializer 和 Deserializer 共享的接口
pub trait SerializerApi {
    type Config: ConfigTrait;

    fn value<const SIZE: usize, T: Fundamental>(&mut self, v: &mut T);

    fn value1b<T: Fundamental>(&mut self, v: &mut T) { self.value::<1, T>(v); }
    fn value2b<T: Fundamental>(&mut self, v: &mut T) { self.value::<2, T>(v); }
    fn value4b<T: Fundamental>(&mut self, v: &mut T) { self.value::<4, T>(v); }
    fn value8b<T: Fundamental>(&mut self, v: &mut T) { self.value::<8, T>(v); }
    fn value16b<T: Fundamental>(&mut self, v: &mut T) { self.value::<16, T>(v); }

    fn object<T: BitserySerializable>(&mut self, obj: &mut T);

    fn bool_value(&mut self, v: &mut bool);

    fn container<T, F>(&mut self, obj: &mut T, max_size: usize, f: F)
    where
        T: ContainerTraits,
        F: FnMut(&mut Self, &mut T::Value);

    fn container_value<const SIZE: usize, T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where T::Value: Fundamental;

    fn container_objects<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where T::Value: BitserySerializable;

    fn container_fixed<T, F>(&mut self, obj: &mut T, f: F)
    where
        T: ContainerTraits,
        F: FnMut(&mut Self, &mut T::Value);

    fn container_fixed_value<const SIZE: usize, T: ContainerTraits>(&mut self, obj: &mut T)
    where T::Value: Fundamental;

    fn container_fixed_objects<T: ContainerTraits>(&mut self, obj: &mut T)
    where T::Value: BitserySerializable;

    fn container1b<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where T::Value: Fundamental { self.container_value::<1, T>(obj, max_size); }
    fn container2b<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where T::Value: Fundamental { self.container_value::<2, T>(obj, max_size); }
    fn container4b<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where T::Value: Fundamental { self.container_value::<4, T>(obj, max_size); }
    fn container8b<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where T::Value: Fundamental { self.container_value::<8, T>(obj, max_size); }
    fn container16b<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where T::Value: Fundamental { self.container_value::<16, T>(obj, max_size); }

    fn text<const SIZE: usize, T: TextTraits>(&mut self, obj: &mut T, max_size: usize);
    fn text_fixed<const SIZE: usize, T: TextTraits>(&mut self, obj: &mut T);

    fn text1b<T: TextTraits>(&mut self, obj: &mut T, max_size: usize) { self.text::<1, T>(obj, max_size); }
    fn text2b<T: TextTraits>(&mut self, obj: &mut T, max_size: usize) { self.text::<2, T>(obj, max_size); }
    fn text4b<T: TextTraits>(&mut self, obj: &mut T, max_size: usize) { self.text::<4, T>(obj, max_size); }

    fn ext<T, E, F>(&mut self, obj: &mut T, extension: &E, f: F)
    where
        E: Extension<T>,
        F: FnOnce(&mut Self, &mut E::Value);

    fn ext_value<const SIZE: usize, T, E>(&mut self, obj: &mut T, extension: &E)
    where
        E: Extension<T>,
        E::Value: Fundamental;

    fn ext_object<T, E>(&mut self, obj: &mut T, extension: &E)
    where
        E: Extension<T>,
        E::Value: BitserySerializable;

    fn enable_bit_packing<F: FnOnce(&mut Self)>(&mut self, f: F);
    fn align(&mut self);
    fn write_bits_impl(&mut self, v: u64, bits: usize);
    fn read_bits_impl(&mut self, out: &mut u64, bits: usize);

    fn current_write_pos(&self) -> usize;
    fn set_current_write_pos(&mut self, pos: usize);
    fn current_read_pos(&self) -> usize;
    fn set_current_read_pos(&mut self, pos: usize);
    fn current_read_end_pos(&self) -> usize;
    fn set_current_read_end_pos(&mut self, pos: usize);
    fn error(&self) -> ReaderError;
    fn set_error(&mut self, err: ReaderError);
    fn is_completed_successfully(&self) -> bool;
    fn flush(&mut self);
    fn written_bytes_count(&self) -> usize;
}

/// 用户为自己的类型实现此 trait
pub trait BitserySerializable {
    fn serialize<S: SerializerApi + ?Sized>(&mut self, s: &mut S);
}

/// 扩展 trait - 扩展类型实现此 trait
pub trait Extension<T> {
    type Value;

    fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value);

    fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value);

    fn serialize_value<const SIZE: usize, S: SerializerApi + ?Sized>(&self, _ser: &mut S, _obj: &mut T)
    where Self::Value: Fundamental
    {
        // 默认空实现
    }

    fn deserialize_value<const SIZE: usize, S: SerializerApi + ?Sized>(&self, _des: &mut S, _obj: &mut T)
    where Self::Value: Fundamental
    {
        // 默认空实现
    }

    fn serialize_object<S: SerializerApi + ?Sized>(&self, _ser: &mut S, _obj: &mut T)
    where Self::Value: BitserySerializable
    {
        // 默认空实现
    }

    fn deserialize_object<S: SerializerApi + ?Sized>(&self, _des: &mut S, _obj: &mut T)
    where Self::Value: BitserySerializable
    {
        // 默认空实现
    }
}
