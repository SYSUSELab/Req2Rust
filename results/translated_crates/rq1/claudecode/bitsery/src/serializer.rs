// bitsery - 序列化器模块
// Serializer 实现 SerializerApi trait，负责将数据写入字节输出

use crate::adapter::WriteAdapter;
use crate::api::{SerializerApi, BitserySerializable, Extension, Fundamental};
use crate::common::*;
use crate::details;
use crate::traits::{ContainerTraits, TextTraits};

/// 序列化器 - 将数据序列化为字节
pub struct Serializer<A: WriteAdapter, C = ()> {
    adapter: A,
    context: C,
    // 位打包状态
    bp_scratch: u64,
    bp_bits: usize,
}

impl<A: WriteAdapter> Serializer<A, ()> {
    pub fn new(adapter: A) -> Self {
        Self { adapter, context: (), bp_scratch: 0, bp_bits: 0 }
    }
}

impl<A: WriteAdapter, C> Serializer<A, C> {
    pub fn with_context(adapter: A, context: C) -> Self {
        Self { adapter, context, bp_scratch: 0, bp_bits: 0 }
    }

    pub fn adapter(&self) -> &A { &self.adapter }
    pub fn adapter_mut(&mut self) -> &mut A { &mut self.adapter }
    pub fn into_adapter(self) -> A { self.adapter }
    pub fn context_mut(&mut self) -> &mut C { &mut self.context }

    /// 写入原始值到适配器，处理字节序交换
    fn write_value_bytes<const SIZE: usize>(&mut self, v: &[u8]) {
        let swap = details::should_swap_runtime::<A::Config>(SIZE);
        if swap && SIZE > 1 {
            let s = swap_sized(v, SIZE);
            self.write_raw_bytes::<SIZE>(&s);
        } else {
            self.write_raw_bytes::<SIZE>(v);
        }
    }

    /// 写入原始字节到适配器（可能经过位打包）
    fn write_raw_bytes<const SIZE: usize>(&mut self, data: &[u8]) {
        if self.bp_bits > 0 {
            let len = SIZE.min(data.len()).min(8);
            let mut tmp = [0u8; 8];
            tmp[..len].copy_from_slice(&data[..len]);
            let val = u64::from_le_bytes(tmp);
            self.write_bits_impl(val, SIZE * 8);
        } else {
            self.adapter.write_bytes_impl::<SIZE>(data);
        }
    }

    /// 写入连续缓冲
    fn write_buffer_raw<const SIZE: usize>(&mut self, data: &[u8]) {
        if self.bp_bits > 0 {
            for chunk in data.chunks(8) {
                let mut tmp = [0u8; 8];
                tmp[..chunk.len()].copy_from_slice(chunk);
                let val = u64::from_le_bytes(tmp);
                self.write_bits_impl(val, chunk.len() * 8);
            }
        } else {
            self.adapter.write_buffer_impl::<SIZE>(data);
        }
    }

    /// 逐个元素遍历容器（值类型）
    #[allow(dead_code)]
    fn for_each_value<T: ContainerTraits>(&self, _f: &mut dyn FnMut(&T::Value)) {
        // 保留给未来使用
    }

    /// 输出 size 编码
    pub fn write_size_tag(&mut self, size: usize) {
        details::write_size(self, size);
    }
}

impl<A: WriteAdapter, C> SerializerApi for Serializer<A, C> {
    type Config = A::Config;

    fn value<const SIZE: usize, T: Fundamental>(&mut self, v: &mut T) {
        assert!(T::SIZE == SIZE);
        let ptr = v as *const T as *const u8;
        let data = unsafe { std::slice::from_raw_parts(ptr, SIZE) };
        self.write_value_bytes::<SIZE>(data);
    }

    fn object<T: BitserySerializable>(&mut self, obj: &mut T) {
        obj.serialize(self);
    }

    fn bool_value(&mut self, v: &mut bool) {
        let byte = if *v { 1u8 } else { 0u8 };
        if self.bp_bits > 0 {
            self.write_bits_impl(byte as u64, 1);
        } else {
            self.adapter.write_bytes_impl::<1>(&[byte]);
        }
    }

    fn container<T, F>(&mut self, obj: &mut T, max_size: usize, mut f: F)
    where
        T: ContainerTraits,
        F: FnMut(&mut Self, &mut T::Value),
    {
        assert!(T::IS_RESIZABLE, "use container_fixed for fixed-size containers");
        let size = obj.size();
        assert!(size <= max_size);
        details::write_size(self, size);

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
        let size = obj.size();
        assert!(size <= max_size);
        details::write_size(self, size);

        if T::IS_CONTIGUOUS {
            let swap = details::should_swap_runtime::<A::Config>(SIZE);
            let ptr = obj as *mut T as *const u8;
            let total = size * SIZE;
            let data = unsafe { std::slice::from_raw_parts(ptr, total) };
            if swap && SIZE > 1 {
                for i in 0..size {
                    let start = i * SIZE;
                    let s = swap_sized(&data[start..start + SIZE], SIZE);
                    self.write_raw_bytes::<SIZE>(&s);
                }
            } else {
                self.write_buffer_raw::<SIZE>(data);
            }
        } else {
            for i in 0..size {
                unsafe {
                    let ptr = (obj as *mut T) as *const T::Value;
                    let elem = &*ptr.add(i);
                    let bytes = std::slice::from_raw_parts(elem as *const T::Value as *const u8, SIZE);
                    self.write_value_bytes::<SIZE>(bytes);
                }
            }
        }
    }

    fn container_objects<T: ContainerTraits>(&mut self, obj: &mut T, max_size: usize)
    where
        T::Value: BitserySerializable,
    {
        assert!(T::IS_RESIZABLE);
        let size = obj.size();
        assert!(size <= max_size);
        details::write_size(self, size);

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
            let ptr = obj as *mut T as *const u8;
            let total = size * SIZE;
            let data = unsafe { std::slice::from_raw_parts(ptr, total) };
            if swap && SIZE > 1 {
                for i in 0..size {
                    let start = i * SIZE;
                    let s = swap_sized(&data[start..start + SIZE], SIZE);
                    self.write_raw_bytes::<SIZE>(&s);
                }
            } else {
                self.write_buffer_raw::<SIZE>(data);
            }
        } else {
            for i in 0..size {
                unsafe {
                    let ptr = (obj as *mut T) as *const T::Value;
                    let elem = &*ptr.add(i);
                    let bytes = std::slice::from_raw_parts(elem as *const T::Value as *const u8, SIZE);
                    self.write_value_bytes::<SIZE>(bytes);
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
        let length = obj.length();
        assert!(length + if T::ADD_NUL { 1 } else { 0 } <= max_size);
        details::write_size(self, length);

        let swap = details::should_swap_runtime::<A::Config>(SIZE);
        let ptr = obj as *mut T as *const u8;

        if T::IS_CONTIGUOUS && !swap {
            let data = unsafe { std::slice::from_raw_parts(ptr, length * SIZE) };
            self.write_buffer_raw::<SIZE>(data);
        } else {
            for i in 0..length {
                let start = i * SIZE;
                let bytes = unsafe { std::slice::from_raw_parts(ptr.add(start), SIZE) };
                self.write_value_bytes::<SIZE>(bytes);
            }
        }

        if T::ADD_NUL {
            let zero = [0u8; 16];
            self.write_raw_bytes::<SIZE>(&zero[..SIZE]);
        }
    }

    fn text_fixed<const SIZE: usize, T: TextTraits>(&mut self, obj: &mut T) {
        assert!(!T::IS_RESIZABLE);
        let length = obj.length();
        details::write_size(self, length);

        let swap = details::should_swap_runtime::<A::Config>(SIZE);
        let ptr = obj as *mut T as *const u8;

        if T::IS_CONTIGUOUS && !swap {
            let data = unsafe { std::slice::from_raw_parts(ptr, length * SIZE) };
            self.write_buffer_raw::<SIZE>(data);
        } else {
            for i in 0..length {
                let start = i * SIZE;
                let bytes = unsafe { std::slice::from_raw_parts(ptr.add(start), SIZE) };
                self.write_value_bytes::<SIZE>(bytes);
            }
        }

        if T::ADD_NUL {
            let zero = [0u8; 16];
            self.write_raw_bytes::<SIZE>(&zero[..SIZE]);
        }
    }

    fn ext<T, E, F>(&mut self, obj: &mut T, extension: &E, f: F)
    where
        E: Extension<T>,
        F: FnOnce(&mut Self, &mut E::Value),
    {
        extension.serialize(self, obj, f);
    }

    fn ext_value<const SIZE: usize, T, E>(&mut self, obj: &mut T, extension: &E)
    where
        E: Extension<T>,
        E::Value: Fundamental,
    {
        extension.serialize_value::<SIZE, Self>(self, obj);
    }

    fn ext_object<T, E>(&mut self, obj: &mut T, extension: &E)
    where
        E: Extension<T>,
        E::Value: BitserySerializable,
    {
        extension.serialize_object(self, obj);
    }

    fn enable_bit_packing<F: FnOnce(&mut Self)>(&mut self, f: F) {
        f(self);
        self.align();
    }

    fn align(&mut self) {
        if self.bp_bits > 0 {
            let pad = (8 - (self.bp_bits % 8)) % 8;
            self.write_bits_impl(0, pad);
            while self.bp_bits >= 8 {
                let byte = (self.bp_scratch & 0xFF) as u8;
                self.adapter.write_bytes_impl::<1>(&[byte]);
                self.bp_scratch >>= 8;
                self.bp_bits -= 8;
            }
        }
    }

    fn write_bits_impl(&mut self, mut value: u64, mut bits: usize) {
        while bits > 0 {
            let take = bits.min(64 - self.bp_bits);
            self.bp_scratch |= (value & ((1u64 << take) - 1)) << self.bp_bits;
            self.bp_bits += take;
            value >>= take;
            bits -= take;
            if self.bp_bits >= 64 {
                let out = self.bp_scratch as u64;
                self.adapter.write_bytes_impl::<8>(&out.to_le_bytes());
                self.bp_scratch = 0;
                self.bp_bits -= 64;
            }
        }
    }

    fn read_bits_impl(&mut self, _out: &mut u64, _bits: usize) {
        panic!("Serializer does not support reading bits");
    }

    fn current_write_pos(&self) -> usize { self.adapter.current_write_pos() }
    fn set_current_write_pos(&mut self, pos: usize) { self.adapter.set_current_write_pos(pos); }
    fn current_read_pos(&self) -> usize { 0 }
    fn set_current_read_pos(&mut self, _pos: usize) {}
    fn current_read_end_pos(&self) -> usize { 0 }
    fn set_current_read_end_pos(&mut self, _pos: usize) {}
    fn error(&self) -> ReaderError { ReaderError::NoError }
    fn set_error(&mut self, _err: ReaderError) {}
    fn is_completed_successfully(&self) -> bool { true }
    fn flush(&mut self) { self.align(); self.adapter.flush(); }
    fn written_bytes_count(&self) -> usize { self.adapter.written_bytes_count() }
}

// =============================================================================
// 快速序列化辅助函数
// =============================================================================

/// 快速序列化：传入适配器和值，返回写入的字节数
pub fn quick_serialization<A: WriteAdapter, T: BitserySerializable>(
    adapter: A,
    value: &mut T,
) -> usize {
    let mut ser = Serializer::new(adapter);
    ser.object(value);
    ser.flush();
    ser.written_bytes_count()
}

/// 快速序列化（带上下文）
pub fn quick_serialization_with_context<A: WriteAdapter, C, T: BitserySerializable>(
    context: C,
    adapter: A,
    value: &mut T,
) -> usize {
    let mut ser = Serializer::with_context(adapter, context);
    ser.object(value);
    ser.flush();
    ser.written_bytes_count()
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

// 实现 WriteBytes trait 用于 size 编码
impl<A: WriteAdapter, C> details::WriteBytes for Serializer<A, C> {
    fn write_u8(&mut self, v: u8) { self.adapter.write_bytes_impl::<1>(&[v]); }
    fn write_u16(&mut self, v: u16) {
        let swap = details::should_swap_runtime::<A::Config>(2);
        let val = if swap { details::swap_u16(v) } else { v };
        self.adapter.write_bytes_impl::<2>(&val.to_le_bytes());
    }
    fn write_u32(&mut self, v: u32) {
        let swap = details::should_swap_runtime::<A::Config>(4);
        let val = if swap { details::swap_u32(v) } else { v };
        self.adapter.write_bytes_impl::<4>(&val.to_le_bytes());
    }
    fn write_u64(&mut self, v: u64) {
        let swap = details::should_swap_runtime::<A::Config>(8);
        let val = if swap { details::swap_u64(v) } else { v };
        self.adapter.write_bytes_impl::<8>(&val.to_le_bytes());
    }
    fn write_bytes(&mut self, data: &[u8]) { self.adapter.write_buffer_impl::<1>(data); }
}
