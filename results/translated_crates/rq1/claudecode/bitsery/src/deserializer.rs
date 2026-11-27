// bitsery - 反序列化器模块
// Deserializer 实现 SerializerApi trait，负责从字节输入恢复数据

use crate::adapter::ReadAdapter;
use crate::api::{SerializerApi, BitserySerializable, Extension, Fundamental};
use crate::common::*;
use crate::details;
use crate::traits::{ContainerTraits, TextTraits};

/// 反序列化器 - 从字节反序列化为数据
pub struct Deserializer<A: ReadAdapter, C = ()> {
    adapter: A,
    context: C,
    // 位打包状态
    bp_scratch: u64,
    bp_bits: usize,
}

impl<A: ReadAdapter> Deserializer<A, ()> {
    pub fn new(adapter: A) -> Self {
        Self { adapter, context: (), bp_scratch: 0, bp_bits: 0 }
    }
}

impl<A: ReadAdapter, C> Deserializer<A, C> {
    pub fn with_context(adapter: A, context: C) -> Self {
        Self { adapter, context, bp_scratch: 0, bp_bits: 0 }
    }

    pub fn adapter(&self) -> &A { &self.adapter }
    pub fn adapter_mut(&mut self) -> &mut A { &mut self.adapter }
    pub fn context_mut(&mut self) -> &mut C { &mut self.context }

    /// 读取带字节序处理的值
    fn read_value_bytes<const SIZE: usize>(&mut self, out: &mut [u8]) {
        let swap = details::should_swap_runtime::<A::Config>(SIZE);
        self.read_raw_bytes::<SIZE>(out);
        if swap && SIZE > 1 {
            let s = swap_sized(out, SIZE);
            out[..SIZE].copy_from_slice(&s);
        }
    }

    /// 从适配器读取原始字节
    fn read_raw_bytes<const SIZE: usize>(&mut self, data: &mut [u8]) {
        if self.bp_bits > 0 {
            let mut val: u64 = 0;
            self.read_bits_impl(&mut val, SIZE * 8);
            let bytes = val.to_le_bytes();
            let len = SIZE.min(data.len());
            data[..len].copy_from_slice(&bytes[..len]);
        } else {
            self.adapter.read_bytes_impl::<SIZE>(data);
        }
    }

    /// 读取连续缓冲
    fn read_buffer_raw<const SIZE: usize>(&mut self, data: &mut [u8]) {
        if self.bp_bits > 0 {
            for chunk in data.chunks_mut(8) {
                let mut val: u64 = 0;
                self.read_bits_impl(&mut val, chunk.len() * 8);
                let bytes = val.to_le_bytes();
                chunk.copy_from_slice(&bytes[..chunk.len()]);
            }
        } else {
            self.adapter.read_buffer_impl::<SIZE>(data);
        }
    }

    /// 读取 size 编码
    pub fn read_size_tag(&mut self, max_size: usize) -> usize {
        details::read_size::<A::Config>(self, max_size)
    }
}

impl<A: ReadAdapter, C> SerializerApi for Deserializer<A, C> {
    type Config = A::Config;

    fn value<const SIZE: usize, T: Fundamental>(&mut self, v: &mut T) {
        assert!(T::SIZE == SIZE);
        let ptr = v as *mut T as *mut u8;
        let data = unsafe { std::slice::from_raw_parts_mut(ptr, SIZE) };
        self.read_value_bytes::<SIZE>(data);
    }

    fn object<T: BitserySerializable>(&mut self, obj: &mut T) {
        obj.serialize(self);
    }

    fn bool_value(&mut self, v: &mut bool) {
        if self.bp_bits > 0 {
            let mut tmp: u64 = 0;
            self.read_bits_impl(&mut tmp, 1);
            *v = tmp == 1;
        } else {
            let mut byte = 0u8;
            self.adapter.read_bytes_impl::<1>(std::slice::from_mut(&mut byte));
            if A::Config::CHECK_DATA_ERRORS {
                if byte > 1 {
                    self.adapter.set_error(ReaderError::InvalidData);
                }
                *v = byte == 1;
            } else {
                *v = byte != 0;
            }
        }
    }

    fn container<T, F>(&mut self, obj: &mut T, max_size: usize, mut f: F)
    where
        T: ContainerTraits,
        F: FnMut(&mut Self, &mut T::Value),
    {
        assert!(T::IS_RESIZABLE, "use container_fixed for fixed-size containers");
        let size = details::read_size::<A::Config>(self, max_size);
        obj.resize(size);

        for i in 0..size {
            unsafe {
                let ptr = (obj as *mut T) as *mut T::Value;
                let elem = &mut *ptr.add(i);
                f(self, elem);
            }
        }
    }

    fn container_value<const SIZE: usize, T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where
        T::Value: Fundamental,
    {
        assert!(T::IS_RESIZABLE);
        assert!(SIZE > 0);
        let size = details::read_size::<A::Config>(self, max_size);
        obj.resize(size);

        if T::IS_CONTIGUOUS {
            let swap = details::should_swap_runtime::<A::Config>(SIZE);
            let ptr = obj as *mut T as *mut u8;
            let total = size * SIZE;
            let data = unsafe { std::slice::from_raw_parts_mut(ptr, total) };
            self.read_buffer_raw::<SIZE>(data);
            if swap && SIZE > 1 {
                for i in 0..size {
                    let start = i * SIZE;
                    let s = swap_sized(&data[start..start + SIZE], SIZE);
                    data[start..start + SIZE].copy_from_slice(&s);
                }
            }
        } else {
            for i in 0..size {
                unsafe {
                    let ptr = (obj as *mut T) as *mut T::Value;
                    let elem = &mut *ptr.add(i);
                    let bytes = std::slice::from_raw_parts_mut(elem as *mut T::Value as *mut u8, SIZE);
                    self.read_value_bytes::<SIZE>(bytes);
                }
            }
        }
    }

    fn container_objects<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where
        T::Value: BitserySerializable,
    {
        assert!(T::IS_RESIZABLE);
        let size = details::read_size::<A::Config>(self, max_size);
        obj.resize(size);

        for i in 0..size {
            unsafe {
                let ptr = (obj as *mut T) as *mut T::Value;
                let elem = &mut *ptr.add(i);
                elem.serialize(self);
            }
        }
    }

    fn container_fixed<T, F>(&mut self, obj: &mut T, mut f: F)
    where
        T: ContainerTraits,
        F: FnMut(&mut Self, &mut T::Value),
    {
        assert!(!T::IS_RESIZABLE);
        let size = obj.size();
        for i in 0..size {
            unsafe {
                let ptr = (obj as *mut T) as *mut T::Value;
                let elem = &mut *ptr.add(i);
                f(self, elem);
            }
        }
    }

    fn container_fixed_value<const SIZE: usize, T: ContainerTraits>(&mut self, obj: &mut T)
    where
        T::Value: Fundamental,
    {
        assert!(!T::IS_RESIZABLE);
        assert!(SIZE > 0);
        let size = obj.size();
        if size == 0 { return; }

        if T::IS_CONTIGUOUS {
            let swap = details::should_swap_runtime::<A::Config>(SIZE);
            let ptr = obj as *mut T as *mut u8;
            let total = size * SIZE;
            let data = unsafe { std::slice::from_raw_parts_mut(ptr, total) };
            self.read_buffer_raw::<SIZE>(data);
            if swap && SIZE > 1 {
                for i in 0..size {
                    let start = i * SIZE;
                    let s = swap_sized(&data[start..start + SIZE], SIZE);
                    data[start..start + SIZE].copy_from_slice(&s);
                }
            }
        } else {
            for i in 0..size {
                unsafe {
                    let ptr = (obj as *mut T) as *mut T::Value;
                    let elem = &mut *ptr.add(i);
                    let bytes = std::slice::from_raw_parts_mut(elem as *mut T::Value as *mut u8, SIZE);
                    self.read_value_bytes::<SIZE>(bytes);
                }
            }
        }
    }

    fn container_fixed_objects<T: ContainerTraits>(&mut self, obj: &mut T)
    where
        T::Value: BitserySerializable,
    {
        assert!(!T::IS_RESIZABLE);
        let size = obj.size();
        for i in 0..size {
            unsafe {
                let ptr = (obj as *mut T) as *mut T::Value;
                let elem = &mut *ptr.add(i);
                elem.serialize(self);
            }
        }
    }

    fn text<const SIZE: usize, T: TextTraits>(&mut self, obj: &mut T, max_size: usize) {
        assert!(T::IS_RESIZABLE);
        let length = details::read_size::<A::Config>(self, max_size);
        let total = length + if T::ADD_NUL { 1 } else { 0 };
        obj.resize(total);

        let swap = details::should_swap_runtime::<A::Config>(SIZE);
        let ptr = obj as *mut T as *mut u8;

        if T::IS_CONTIGUOUS && !swap {
            let data = unsafe { std::slice::from_raw_parts_mut(ptr, length * SIZE) };
            self.read_buffer_raw::<SIZE>(data);
        } else {
            for i in 0..length {
                let start = i * SIZE;
                let bytes = unsafe { std::slice::from_raw_parts_mut(ptr.add(start), SIZE) };
                self.read_value_bytes::<SIZE>(bytes);
            }
        }

        if T::ADD_NUL {
            unsafe {
                let zero_ptr = ptr.add(length * SIZE);
                std::ptr::write_bytes(zero_ptr, 0, SIZE);
            }
        }
    }

    fn text_fixed<const SIZE: usize, T: TextTraits>(&mut self, obj: &mut T) {
        assert!(!T::IS_RESIZABLE);
        let max_len = obj.size();
        let length = details::read_size::<A::Config>(self, max_len);

        let swap = details::should_swap_runtime::<A::Config>(SIZE);
        let ptr = obj as *mut T as *mut u8;

        if T::IS_CONTIGUOUS && !swap {
            let data = unsafe { std::slice::from_raw_parts_mut(ptr, length * SIZE) };
            self.read_buffer_raw::<SIZE>(data);
        } else {
            for i in 0..length {
                let start = i * SIZE;
                let bytes = unsafe { std::slice::from_raw_parts_mut(ptr.add(start), SIZE) };
                self.read_value_bytes::<SIZE>(bytes);
            }
        }

        if T::ADD_NUL {
            unsafe {
                let zero_ptr = ptr.add(length * SIZE);
                std::ptr::write_bytes(zero_ptr, 0, SIZE);
            }
        }
    }

    fn ext<T, E, F>(&mut self, obj: &mut T, extension: &E, f: F)
    where
        E: Extension<T>,
        F: FnOnce(&mut Self, &mut E::Value),
    {
        extension.deserialize(self, obj, f);
    }

    fn ext_value<const SIZE: usize, T, E>(&mut self, obj: &mut T, extension: &E)
    where
        E: Extension<T>,
        E::Value: Fundamental,
    {
        extension.deserialize_value::<SIZE, Self>(self, obj);
    }

    fn ext_object<T, E>(&mut self, obj: &mut T, extension: &E)
    where
        E: Extension<T>,
        E::Value: BitserySerializable,
    {
        extension.deserialize_object(self, obj);
    }

    fn enable_bit_packing<F: FnOnce(&mut Self)>(&mut self, f: F) {
        f(self);
        self.align();
    }

    fn align(&mut self) {
        if self.bp_bits > 0 {
            let pad = (8 - (self.bp_bits % 8)) % 8;
            let mut tmp: u64 = 0;
            self.read_bits_impl(&mut tmp, pad);
            if A::Config::CHECK_DATA_ERRORS && tmp != 0 {
                self.adapter.set_error(ReaderError::InvalidData);
            }
        }
    }

    fn write_bits_impl(&mut self, _v: u64, _bits: usize) {
        panic!("Deserializer does not support writing bits");
    }

    fn read_bits_impl(&mut self, out: &mut u64, bits: usize) {
        let mut bits_left = bits;
        let mut result: u64 = 0;
        let mut shift = 0usize;
        while bits_left > 0 {
            if self.bp_bits == 0 {
                let mut tmp = [0u8; 8];
                self.adapter.read_bytes_impl::<8>(&mut tmp);
                self.bp_scratch = u64::from_le_bytes(tmp);
                self.bp_bits = 64;
            }
            let take = bits_left.min(self.bp_bits);
            let mask = (1u64 << take) - 1;
            result |= (self.bp_scratch & mask) << shift;
            self.bp_scratch >>= take;
            self.bp_bits -= take;
            shift += take;
            bits_left -= take;
        }
        *out = result;
    }

    fn current_write_pos(&self) -> usize { 0 }
    fn set_current_write_pos(&mut self, _pos: usize) {}
    fn current_read_pos(&self) -> usize {
        if A::Config::CHECK_ADAPTER_ERRORS {
            if self.adapter.error() == ReaderError::NoError {
                self.adapter.current_read_pos()
            } else { 0 }
        } else {
            self.adapter.current_read_pos()
        }
    }
    fn set_current_read_pos(&mut self, pos: usize) { self.adapter.set_current_read_pos(pos); }
    fn current_read_end_pos(&self) -> usize { self.adapter.current_read_end_pos() }
    fn set_current_read_end_pos(&mut self, pos: usize) { self.adapter.set_current_read_end_pos(pos); }
    fn error(&self) -> ReaderError { self.adapter.error() }
    fn set_error(&mut self, err: ReaderError) { self.adapter.set_error(err); }
    fn is_completed_successfully(&self) -> bool { self.adapter.is_completed_successfully() }
    fn flush(&mut self) {}
    fn written_bytes_count(&self) -> usize { 0 }
}

// =============================================================================
// 快速反序列化辅助函数
// =============================================================================

/// 快速反序列化：传入适配器和值引用，返回 (错误, 是否成功)
pub fn quick_deserialization<A: ReadAdapter, T: BitserySerializable>(
    adapter: A,
    value: &mut T,
) -> (ReaderError, bool) {
    let mut des = Deserializer::new(adapter);
    des.object(value);
    (des.adapter().error(), des.adapter().is_completed_successfully())
}

/// 快速反序列化（带上下文）
pub fn quick_deserialization_with_context<A: ReadAdapter, C, T: BitserySerializable>(
    context: C,
    adapter: A,
    value: &mut T,
) -> (ReaderError, bool) {
    let mut des = Deserializer::with_context(adapter, context);
    des.object(value);
    (des.adapter().error(), des.adapter().is_completed_successfully())
}

// =============================================================================
// 辅助
// =============================================================================

fn swap_sized(data: &[u8], size: usize) -> Vec<u8> {
    let mut out = vec![0u8; size];
    out[..size].copy_from_slice(data);
    match size {
        2 => {
            let v = u16::from_le_bytes([out[0], out[1]]);
            let s = details::swap_u16(v);
            out[..2].copy_from_slice(&s.to_le_bytes());
        }
        4 => {
            let v = u32::from_le_bytes([out[0], out[1], out[2], out[3]]);
            let s = details::swap_u32(v);
            out[..4].copy_from_slice(&s.to_le_bytes());
        }
        8 => {
            let mut arr = [0u8; 8];
            arr.copy_from_slice(&out[..8]);
            let v = u64::from_le_bytes(arr);
            let s = details::swap_u64(v);
            out[..8].copy_from_slice(&s.to_le_bytes());
        }
        _ => {}
    }
    out
}

// 实现 ReadBytes trait 用于 size 解码
impl<A: ReadAdapter, C> details::ReadBytes for Deserializer<A, C> {
    fn read_u8(&mut self) -> u8 {
        let mut v = 0u8;
        self.adapter.read_bytes_impl::<1>(std::slice::from_mut(&mut v));
        v
    }
    fn read_u16(&mut self) -> u16 {
        let mut v = 0u16;
        let data = unsafe { std::slice::from_raw_parts_mut((&mut v) as *mut u16 as *mut u8, 2) };
        self.adapter.read_bytes_impl::<2>(data);
        let swap = details::should_swap_runtime::<A::Config>(2);
        if swap { details::swap_u16(v) } else { v }
    }
    fn read_u32(&mut self) -> u32 {
        let mut v = 0u32;
        let data = unsafe { std::slice::from_raw_parts_mut((&mut v) as *mut u32 as *mut u8, 4) };
        self.adapter.read_bytes_impl::<4>(data);
        let swap = details::should_swap_runtime::<A::Config>(4);
        if swap { details::swap_u32(v) } else { v }
    }
    fn read_u64(&mut self) -> u64 {
        let mut v = 0u64;
        let data = unsafe { std::slice::from_raw_parts_mut((&mut v) as *mut u64 as *mut u8, 8) };
        self.adapter.read_bytes_impl::<8>(data);
        let swap = details::should_swap_runtime::<A::Config>(8);
        if swap { details::swap_u64(v) } else { v }
    }
    fn read_bytes(&mut self, buf: &mut [u8]) { self.adapter.read_buffer_impl::<1>(buf); }
}
