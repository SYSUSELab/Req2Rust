// bitsery - 适配器模块
// OutputAdapter: 写入字节到输出
// InputAdapter: 从输入读取字节
// OutputBufferAdapter: 输出到可增长缓冲（Vec<u8>）
// InputBufferAdapter: 从字节切片读取
// MeasureSize: 仅测量大小不实际写入
// Bit-packing wrappers: 位打包包装器

use crate::common::*;

// =============================================================================
// 写入适配器 trait
// =============================================================================

/// 写入适配器 trait - 所有输出适配器必须实现
pub trait WriteAdapter: Sized {
    type Config: crate::common::ConfigTrait;

    /// 写单个值（指定字节数）
    fn write_bytes_impl<const SIZE: usize>(&mut self, data: &[u8]);

    /// 写缓冲（指定每元素字节数）
    fn write_buffer_impl<const SIZE: usize>(&mut self, data: &[u8]);

    /// 写比特（位打包模式下可用）
    fn write_bits_impl(&mut self, v: u64, bits: usize);

    /// 获取当前写入位置
    fn current_write_pos(&self) -> usize;

    /// 设置当前写入位置
    fn set_current_write_pos(&mut self, pos: usize);

    /// 刷新缓冲
    fn flush(&mut self);

    /// 获取已写入字节数
    fn written_bytes_count(&self) -> usize;

    /// 字节对齐（位打包有关）
    fn align(&mut self);
}

/// 读取适配器 trait - 所有输入适配器必须实现
pub trait ReadAdapter: Sized {
    type Config: crate::common::ConfigTrait;

    /// 读单个值（指定字节数）
    fn read_bytes_impl<const SIZE: usize>(&mut self, out: &mut [u8]);

    /// 读缓冲（指定每元素字节数）
    fn read_buffer_impl<const SIZE: usize>(&mut self, out: &mut [u8]);

    /// 读比特（位打包模式下可用）
    fn read_bits_impl(&mut self, out: &mut u64, bits: usize);

    /// 获取当前读取位置
    fn current_read_pos(&self) -> usize;

    /// 设置当前读取位置
    fn set_current_read_pos(&mut self, pos: usize);

    /// 获取当前读取结束位置
    fn current_read_end_pos(&self) -> usize;

    /// 设置当前读取结束位置
    fn set_current_read_end_pos(&mut self, pos: usize);

    /// 获取错误状态
    fn error(&self) -> ReaderError;

    /// 设置错误状态
    fn set_error(&mut self, err: ReaderError);

    /// 是否成功完成读取
    fn is_completed_successfully(&self) -> bool;

    /// 字节对齐（位打包有关）
    fn align(&mut self);
}

// =============================================================================
// 输出缓冲适配器
// =============================================================================

/// 输出缓冲适配器 - 写入到可增长的 Vec<u8>
pub struct OutputBufferAdapter<C: ConfigTrait = DefaultConfig> {
    buffer: Vec<u8>,
    curr_offset: usize,
    biggest_pos: usize,
    _phantom: std::marker::PhantomData<C>,
}

impl<C: ConfigTrait> OutputBufferAdapter<C> {
    /// 创建新的输出适配器
    pub fn new() -> Self {
        Self {
            buffer: Vec::new(),
            curr_offset: 0,
            biggest_pos: 0,
            _phantom: std::marker::PhantomData,
        }
    }

    /// 获取内部缓冲的引用
    pub fn buffer(&self) -> &[u8] {
        &self.buffer[..self.written_bytes_count()]
    }

    /// 获取内部缓冲的所有权
    pub fn into_buffer(self) -> Vec<u8> {
        let mut b = self.buffer;
        let len = self.curr_offset.max(self.biggest_pos);
        b.truncate(len);
        b
    }
}

impl<C: ConfigTrait> WriteAdapter for OutputBufferAdapter<C> {
    type Config = C;

    fn write_bytes_impl<const SIZE: usize>(&mut self, data: &[u8]) {
        let new_offset = self.curr_offset + SIZE;
        self.maybe_resize(new_offset);
        let len = SIZE.min(data.len());
        let end = self.curr_offset + len;
        if end > self.buffer.len() {
            self.buffer.resize(end, 0);
        }
        self.buffer[self.curr_offset..self.curr_offset + len].copy_from_slice(&data[..len]);
        self.curr_offset = new_offset;
        if self.curr_offset > self.biggest_pos {
            self.biggest_pos = self.curr_offset;
        }
    }

    fn write_buffer_impl<const SIZE: usize>(&mut self, data: &[u8]) {
        let total_size = data.len(); // data already contains SIZE*count bytes
        let new_offset = self.curr_offset + total_size;
        self.maybe_resize(new_offset);
        if new_offset > self.buffer.len() {
            self.buffer.resize(new_offset, 0);
        }
        self.buffer[self.curr_offset..self.curr_offset + total_size].copy_from_slice(data);
        self.curr_offset = new_offset;
        if self.curr_offset > self.biggest_pos {
            self.biggest_pos = self.curr_offset;
        }
    }

    fn write_bits_impl(&mut self, _v: u64, _bits: usize) {
        // 位打包在包装器层处理，基础适配器不支持
    }

    fn current_write_pos(&self) -> usize {
        self.curr_offset
    }

    fn set_current_write_pos(&mut self, pos: usize) {
        let max_pos = self.curr_offset.max(pos);
        if max_pos > self.biggest_pos {
            self.biggest_pos = max_pos;
        }
        self.maybe_resize(pos);
        self.curr_offset = pos;
    }

    fn flush(&mut self) {
        // 缓冲适配器的 flush 是空操作
    }

    fn written_bytes_count(&self) -> usize {
        self.curr_offset.max(self.biggest_pos)
    }

    fn align(&mut self) {}
}

impl<C: ConfigTrait> OutputBufferAdapter<C> {
    fn maybe_resize(&mut self, new_offset: usize) {
        if new_offset > self.buffer.len() {
            let new_size = ((self.buffer.len() as f64 * 1.5) as usize + 128) & !63;
            let target = new_size.max(new_offset).max(self.buffer.capacity());
            self.buffer.resize(target, 0);
        }
    }
}

// =============================================================================
// 输入缓冲适配器
// =============================================================================

/// 输入缓冲适配器 - 从字节切片读取
pub struct InputBufferAdapter<'a, C: ConfigTrait = DefaultConfig> {
    buffer: &'a [u8],
    curr_offset: usize,
    end_read_offset: usize,
    buffer_size: usize,
    error_state: ReaderError,
    overflow_on_read_end_pos: bool,
    _phantom: std::marker::PhantomData<C>,
}

impl<'a, C: ConfigTrait> InputBufferAdapter<'a, C> {
    /// 从字节切片创建
    pub fn new(buffer: &'a [u8]) -> Self {
        let size = buffer.len();
        Self {
            buffer,
            curr_offset: 0,
            end_read_offset: size,
            buffer_size: size,
            error_state: ReaderError::NoError,
            overflow_on_read_end_pos: true,
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<'a, C: ConfigTrait> ReadAdapter for InputBufferAdapter<'a, C> {
    type Config = C;

    fn read_bytes_impl<const SIZE: usize>(&mut self, out: &mut [u8]) {
        let new_offset = self.curr_offset + SIZE;
        if C::CHECK_ADAPTER_ERRORS {
            if new_offset <= self.end_read_offset {
                let len = SIZE.min(out.len());
                out[..len].copy_from_slice(&self.buffer[self.curr_offset..self.curr_offset + len]);
                self.curr_offset = new_offset;
            } else {
                out.fill(0);
                if self.overflow_on_read_end_pos {
                    self.error_state = ReaderError::DataOverflow;
                }
            }
        } else {
            let len = SIZE.min(out.len());
            out[..len].copy_from_slice(&self.buffer[self.curr_offset..self.curr_offset + len]);
            self.curr_offset = new_offset;
        }
    }

    fn read_buffer_impl<const SIZE: usize>(&mut self, out: &mut [u8]) {
        let total = out.len();
        let new_offset = self.curr_offset + total;
        if C::CHECK_ADAPTER_ERRORS {
            if new_offset <= self.end_read_offset {
                out.copy_from_slice(&self.buffer[self.curr_offset..self.curr_offset + total]);
                self.curr_offset = new_offset;
            } else {
                out.fill(0);
                if self.overflow_on_read_end_pos {
                    self.error_state = ReaderError::DataOverflow;
                }
            }
        } else {
            out.copy_from_slice(&self.buffer[self.curr_offset..self.curr_offset + total]);
            self.curr_offset = new_offset;
        }
    }

    fn read_bits_impl(&mut self, _out: &mut u64, _bits: usize) {
        // 位打包在包装器层处理
    }

    fn current_read_pos(&self) -> usize {
        if C::CHECK_ADAPTER_ERRORS {
            if self.error_state == ReaderError::NoError {
                self.curr_offset
            } else {
                0
            }
        } else {
            self.curr_offset
        }
    }

    fn set_current_read_pos(&mut self, pos: usize) {
        if C::CHECK_ADAPTER_ERRORS {
            if self.buffer_size >= pos && self.error_state == ReaderError::NoError {
                self.curr_offset = pos;
            } else {
                self.error_state = ReaderError::DataOverflow;
            }
        } else {
            self.curr_offset = pos;
        }
    }

    fn current_read_end_pos(&self) -> usize {
        if self.overflow_on_read_end_pos {
            0
        } else {
            self.end_read_offset
        }
    }

    fn set_current_read_end_pos(&mut self, pos: usize) {
        if self.buffer_size >= pos && self.error_state == ReaderError::NoError {
            self.overflow_on_read_end_pos = pos == 0;
            let actual_pos = if pos == 0 { self.buffer_size } else { pos };
            self.end_read_offset = actual_pos;
        } else {
            self.error_state = ReaderError::DataOverflow;
        }
    }

    fn error(&self) -> ReaderError {
        if self.curr_offset <= self.end_read_offset {
            ReaderError::NoError
        } else {
            match self.curr_offset - self.end_read_offset {
                1 => ReaderError::DataOverflow,
                2 => ReaderError::InvalidData,
                3 => ReaderError::InvalidPointer,
                _ => ReaderError::ReadingError,
            }
        }
    }

    fn set_error(&mut self, err: ReaderError) {
        if self.curr_offset <= self.end_read_offset {
            self.end_read_offset = 0;
            self.buffer_size = 0;
            self.curr_offset = err as usize;
        }
    }

    fn is_completed_successfully(&self) -> bool {
        self.curr_offset == self.buffer_size
    }

    fn align(&mut self) {}
}

// =============================================================================
// 测量大小适配器 - 不实际写入，只统计字节数
// =============================================================================

/// 测量大小适配器 - 仅计算序列化所需的字节数
pub struct MeasureSize<C: ConfigTrait = DefaultConfig> {
    curr_pos: usize,
    biggest_pos: usize,
    _phantom: std::marker::PhantomData<C>,
}

impl<C: ConfigTrait> MeasureSize<C> {
    /// 创建新的测量适配器
    pub fn new() -> Self {
        Self {
            curr_pos: 0,
            biggest_pos: 0,
            _phantom: std::marker::PhantomData,
        }
    }

    /// 获取测量到的字节数
    pub fn bytes_count(&self) -> usize {
        self.curr_pos.max(self.biggest_pos)
    }
}

impl<C: ConfigTrait> WriteAdapter for MeasureSize<C> {
    type Config = C;

    fn write_bytes_impl<const SIZE: usize>(&mut self, _data: &[u8]) {
        self.curr_pos += SIZE;
        if self.curr_pos > self.biggest_pos {
            self.biggest_pos = self.curr_pos;
        }
    }

    fn write_buffer_impl<const SIZE: usize>(&mut self, data: &[u8]) {
        self.curr_pos += data.len(); // already SIZE*count
        if self.curr_pos > self.biggest_pos {
            self.biggest_pos = self.curr_pos;
        }
    }

    fn write_bits_impl(&mut self, _v: u64, _bits: usize) {
        // bit packing handled by wrapper
    }

    fn current_write_pos(&self) -> usize {
        self.curr_pos
    }

    fn set_current_write_pos(&mut self, pos: usize) {
        let max_pos = self.curr_pos.max(pos);
        if max_pos > self.biggest_pos {
            self.biggest_pos = max_pos;
        }
        self.curr_pos = pos;
    }

    fn flush(&mut self) {}

    fn written_bytes_count(&self) -> usize {
        self.curr_pos.max(self.biggest_pos)
    }

    fn align(&mut self) {}
}

// =============================================================================
// 输出位打包包装器
// =============================================================================

/// 输出位打包包装器 - 在位打包模式下包装输出适配器
pub struct OutputAdapterBitPackingWrapper<'a, A: WriteAdapter> {
    adapter: &'a mut A,
    scratch: u64,
    scratch_bits: usize,
}

impl<'a, A: WriteAdapter> OutputAdapterBitPackingWrapper<'a, A> {
    pub fn new(adapter: &'a mut A) -> Self {
        Self {
            adapter,
            scratch: 0,
            scratch_bits: 0,
        }
    }

    /// 获取内部适配器的引用
    pub fn inner(&self) -> &A {
        self.adapter
    }

    /// 获取内部适配器的可变引用
    pub fn inner_mut(&mut self) -> &mut A {
        self.adapter
    }
}

impl<'a, A: WriteAdapter> Drop for OutputAdapterBitPackingWrapper<'a, A> {
    fn drop(&mut self) {
        self.align();
    }
}

impl<'a, A: WriteAdapter> WriteAdapter for OutputAdapterBitPackingWrapper<'a, A> {
    type Config = A::Config;

    fn write_bytes_impl<const SIZE: usize>(&mut self, data: &[u8]) {
        if self.scratch_bits == 0 {
            self.adapter.write_bytes_impl::<SIZE>(data);
        } else {
            // 有未完成的位，需要逐字节通过位缓冲区写入
            let len = SIZE.min(data.len()).min(8);
            let mut tmp = [0u8; 8];
            tmp[..len].copy_from_slice(&data[..len]);
            let val = u64::from_le_bytes(tmp);
            self.write_bits_impl(val, SIZE * 8);
        }
    }

    fn write_buffer_impl<const SIZE: usize>(&mut self, data: &[u8]) {
        if self.scratch_bits == 0 {
            self.adapter.write_buffer_impl::<SIZE>(data);
        } else {
            // 逐元素写入
            let elem_size = SIZE;
            let count = data.len() / elem_size;
            for i in 0..count {
                let start = i * elem_size;
                let mut tmp = [0u8; 8];
                tmp[..elem_size].copy_from_slice(&data[start..start + elem_size]);
                let val = u64::from_le_bytes(tmp);
                self.write_bits_impl(val, elem_size * 8);
            }
        }
    }

    fn write_bits_impl(&mut self, v: u64, bits: usize) {
        let mut value = v;
        let mut bits_left = bits;
        while bits_left > 0 {
            let take = bits_left.min(64 - self.scratch_bits);
            self.scratch |= (value & ((1u64 << take) - 1)) << self.scratch_bits;
            self.scratch_bits += take;
            value >>= take;
            bits_left -= take;
            if self.scratch_bits >= 64 {
                let out = self.scratch as u64;
                self.adapter.write_bytes_impl::<8>(&out.to_le_bytes());
                self.scratch = 0;
                self.scratch_bits -= 64;
            }
        }
    }

    fn current_write_pos(&self) -> usize {
        self.adapter.current_write_pos()
    }

    fn set_current_write_pos(&mut self, pos: usize) {
        self.align();
        self.adapter.set_current_write_pos(pos);
    }

    fn flush(&mut self) {
        self.align();
        self.adapter.flush();
    }

    fn written_bytes_count(&self) -> usize {
        self.adapter.written_bytes_count()
    }

    fn align(&mut self) {
        if self.scratch_bits > 0 {
            let pad_bits = (8 - (self.scratch_bits % 8)) % 8;
            self.write_bits_impl(0, pad_bits);
            // flush remaining full bytes
            while self.scratch_bits >= 8 {
                let byte = (self.scratch & 0xFF) as u8;
                self.adapter.write_bytes_impl::<1>(&[byte]);
                self.scratch >>= 8;
                self.scratch_bits -= 8;
            }
        }
    }
}

// =============================================================================
// 输入位打包包装器
// =============================================================================

/// 输入位打包包装器 - 在位打包模式下包装输入适配器
pub struct InputAdapterBitPackingWrapper<'a, A: ReadAdapter> {
    adapter: &'a mut A,
    scratch: u64,
    scratch_bits: usize,
}

impl<'a, A: ReadAdapter> InputAdapterBitPackingWrapper<'a, A> {
    pub fn new(adapter: &'a mut A) -> Self {
        Self {
            adapter,
            scratch: 0,
            scratch_bits: 0,
        }
    }

    /// 获取内部适配器的引用
    pub fn inner(&self) -> &A {
        self.adapter
    }

    /// 获取内部适配器的可变引用
    pub fn inner_mut(&mut self) -> &mut A {
        self.adapter
    }
}

impl<'a, A: ReadAdapter> Drop for InputAdapterBitPackingWrapper<'a, A> {
    fn drop(&mut self) {
        self.align();
    }
}

impl<'a, A: ReadAdapter> ReadAdapter for InputAdapterBitPackingWrapper<'a, A> {
    type Config = A::Config;

    fn read_bytes_impl<const SIZE: usize>(&mut self, out: &mut [u8]) {
        if self.scratch_bits == 0 {
            self.adapter.read_bytes_impl::<SIZE>(out);
        } else {
            let mut val = 0u64;
            self.read_bits_impl(&mut val, SIZE * 8);
            let bytes = val.to_le_bytes();
            let len = SIZE.min(out.len());
            out[..len].copy_from_slice(&bytes[..len]);
        }
    }

    fn read_buffer_impl<const SIZE: usize>(&mut self, out: &mut [u8]) {
        if self.scratch_bits == 0 {
            self.adapter.read_buffer_impl::<SIZE>(out);
        } else {
            let elem_size = SIZE;
            let count = out.len() / elem_size;
            for i in 0..count {
                let start = i * elem_size;
                let mut val = 0u64;
                self.read_bits_impl(&mut val, elem_size * 8);
                let bytes = val.to_le_bytes();
                out[start..start + elem_size].copy_from_slice(&bytes[..elem_size]);
            }
        }
    }

    fn read_bits_impl(&mut self, out: &mut u64, bits: usize) {
        let mut bits_left = bits;
        let mut result: u64 = 0;
        let mut result_shift = 0usize;
        while bits_left > 0 {
            if self.scratch_bits == 0 {
                let mut tmp = [0u8; 8];
                self.adapter.read_bytes_impl::<8>(&mut tmp);
                let val = u64::from_le_bytes(tmp);
                self.scratch = val;
                self.scratch_bits = 64;
            }
            let take = bits_left.min(self.scratch_bits);
            let mask = (1u64 << take) - 1;
            result |= (self.scratch & mask) << result_shift;
            self.scratch >>= take;
            self.scratch_bits -= take;
            result_shift += take;
            bits_left -= take;
        }
        *out = result;
    }

    fn current_read_pos(&self) -> usize {
        self.adapter.current_read_pos()
    }

    fn set_current_read_pos(&mut self, pos: usize) {
        self.align();
        self.adapter.set_current_read_pos(pos);
    }

    fn current_read_end_pos(&self) -> usize {
        self.adapter.current_read_end_pos()
    }

    fn set_current_read_end_pos(&mut self, pos: usize) {
        self.adapter.set_current_read_end_pos(pos);
    }

    fn error(&self) -> ReaderError {
        self.adapter.error()
    }

    fn set_error(&mut self, err: ReaderError) {
        self.adapter.set_error(err);
    }

    fn is_completed_successfully(&self) -> bool {
        self.adapter.is_completed_successfully()
    }

    fn align(&mut self) {
        if self.scratch_bits > 0 {
            let pad_bits = (8 - (self.scratch_bits % 8)) % 8;
            let mut tmp: u64 = 0;
            self.read_bits_impl(&mut tmp, pad_bits);
            if A::Config::CHECK_DATA_ERRORS && tmp != 0 {
                self.set_error(ReaderError::InvalidData);
            }
        }
    }
}

// =============================================================================
// 测量大小位打包包装器
// =============================================================================

/// 测量大小位打包包装器
pub struct MeasureSizeBitPackingWrapper<'a, C: ConfigTrait> {
    adapter: &'a mut MeasureSize<C>,
    scratch_bits: usize,
}

impl<'a, C: ConfigTrait> MeasureSizeBitPackingWrapper<'a, C> {
    pub fn new(adapter: &'a mut MeasureSize<C>) -> Self {
        Self {
            adapter,
            scratch_bits: 0,
        }
    }

    pub fn inner(&self) -> &MeasureSize<C> {
        self.adapter
    }

    pub fn inner_mut(&mut self) -> &mut MeasureSize<C> {
        self.adapter
    }
}

impl<'a, C: ConfigTrait> Drop for MeasureSizeBitPackingWrapper<'a, C> {
    fn drop(&mut self) {
        self.align();
    }
}

impl<'a, C: ConfigTrait> WriteAdapter for MeasureSizeBitPackingWrapper<'a, C> {
    type Config = C;

    fn write_bytes_impl<const SIZE: usize>(&mut self, data: &[u8]) {
        self.adapter.write_bytes_impl::<SIZE>(data);
    }

    fn write_buffer_impl<const SIZE: usize>(&mut self, data: &[u8]) {
        self.adapter.write_buffer_impl::<SIZE>(data);
    }

    fn write_bits_impl(&mut self, _v: u64, bits: usize) {
        self.scratch_bits += bits;
        while self.scratch_bits >= 8 {
            self.adapter.write_bytes_impl::<1>(&[0u8]);
            self.scratch_bits -= 8;
        }
    }

    fn current_write_pos(&self) -> usize {
        self.adapter.current_write_pos()
    }

    fn set_current_write_pos(&mut self, pos: usize) {
        self.align();
        self.adapter.set_current_write_pos(pos);
    }

    fn flush(&mut self) {
        self.align();
        self.adapter.flush();
    }

    fn written_bytes_count(&self) -> usize {
        self.adapter.written_bytes_count()
    }

    fn align(&mut self) {
        if self.scratch_bits > 0 {
            self.adapter.write_bytes_impl::<1>(&[0u8]);
            self.scratch_bits = 0;
        }
    }
}

// =============================================================================
// 便捷类型别名
// =============================================================================

/// 默认输出缓冲适配器
pub type DefaultOutputAdapter = OutputBufferAdapter<DefaultConfig>;
/// 默认输入缓冲适配器
pub type DefaultInputAdapter<'a> = InputBufferAdapter<'a, DefaultConfig>;
/// 默认测量大小适配器
pub type DefaultMeasureSize = MeasureSize<DefaultConfig>;
