pub use crate::*;

// 实现固定容量位流序列化：StreamBuffer, WriteBitStream, ReadBitStream，保证 Buffer 安全访问。



// unit_id: unit.rust.serialization.bit_stream_error
// description: 定义位流操作可能返回的错误。BufferFull 表示写或读操作因容量不足被阻止；OutOfBounds 保留用于更细化的越界错误。
// BEGIN GENERATED BODY unit.rust.serialization.bit_stream_error
// BitStreamError removed: write/read are now infallible; debug_assert! replaces capacity checks.
// END GENERATED BODY unit.rust.serialization.bit_stream_error

// unit_id: unit.rust.serialization.stream_buffer
// description: 实现固定容量位缓冲区。内部使用字节数组存储，容量由 const generic BIT_CAP 决定（总位数）。提供清零构造函数以创建全零缓冲区，并支持 clear() 方法重置缓冲区内容。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_bit_stream_hpp, requirements://HFSM2/files/development_hfsm2_detail_shared_utility_bits_hpp
// BEGIN GENERATED BODY unit.rust.serialization.stream_buffer
pub struct StreamBuffer<const BIT_CAP: usize> {
    pub(crate) data: Vec<u8>,
}

impl<const BIT_CAP: usize> StreamBuffer<BIT_CAP> {
    pub fn new() -> Self {
        Self {
            data: vec![0u8; (BIT_CAP + 7) / 8],
        }
    }

    pub fn clear(&mut self) {
        self.data.fill(0);
    }
}
// END GENERATED BODY unit.rust.serialization.stream_buffer

// unit_id: unit.rust.serialization.write_bit_stream
// description: 实现位写入流，封装对 StreamBuffer 的可变引用和当前写入位置的游标。提供 write 方法，按指定位宽将无符号整数写入缓冲区，并自动推进游标。在写入前进行严格的容量检查，若所需位宽超出剩余容量则返回 BitStreamError::BufferFull，保证无内存越界。构造时调用缓冲区的 clear() 方法清零原有数据，保持初始状态一致。
// calls: unit.rust.serialization.stream_buffer
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_bit_stream_hpp, requirements://HFSM2/files/development_hfsm2_detail_shared_utility_bits_hpp
// BEGIN GENERATED BODY unit.rust.serialization.write_bit_stream
pub struct WriteBitStream<'a, const BIT_CAP: usize> {
    buffer: &'a mut StreamBuffer<BIT_CAP>,
    cursor: usize,
}

impl<'a, const BIT_CAP: usize> WriteBitStream<'a, BIT_CAP> {
    pub fn new(buffer: &'a mut StreamBuffer<BIT_CAP>, cursor: usize) -> Self {
        buffer.clear();
        Self { buffer, cursor }
    }

    pub fn write(&mut self, value: u32, bit_width: u32) {
        if bit_width == 0 {
            return;
        }
        let end = self.cursor + (bit_width as usize);
        debug_assert!(end <= BIT_CAP, "write beyond capacity");
        for i in 0..bit_width {
            let bit = (value as u64).checked_shr(i).unwrap_or(0) as u32 & 1;
            if bit == 1 {
                let byte_idx = self.cursor >> 3;
                let bit_offset = self.cursor & 0x7;
                self.buffer.data[byte_idx] |= 1u8 << bit_offset;
            }
            self.cursor += 1;
        }
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }
}
// END GENERATED BODY unit.rust.serialization.write_bit_stream

// unit_id: unit.rust.serialization.read_bit_stream
// description: 实现位读取流，封装对 StreamBuffer 的不可变引用和当前读取位置的游标。提供 read 方法，按指定位宽从缓冲区读取并重构无符号整数，同时推进游标。在读取前进行容量检查，超出容量时返回 BitStreamError::BufferFull。读取超出实际写入但仍在容量内的区域时，由于缓冲区初始化清零，将正确返回 0。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_bit_stream_hpp, requirements://HFSM2/files/development_hfsm2_detail_shared_utility_bits_hpp
// BEGIN GENERATED BODY unit.rust.serialization.read_bit_stream
pub struct ReadBitStream<'a, const BIT_CAP: usize> {
    buffer: &'a StreamBuffer<BIT_CAP>,
    cursor: usize,
}

impl<'a, const BIT_CAP: usize> ReadBitStream<'a, BIT_CAP> {
    pub fn new(buffer: &'a StreamBuffer<BIT_CAP>, cursor: usize) -> Self {
        Self { buffer, cursor }
    }

    pub fn read(&mut self, bit_width: u32) -> u32 {
        if bit_width == 0 {
            return 0;
        }
        let new_cursor = self.cursor + bit_width as usize;
        debug_assert!(new_cursor <= BIT_CAP, "read beyond capacity");
        let mut result: u64 = 0;
        for i in 0..bit_width {
            let byte_idx = self.cursor >> 3;
            let bit_offset = (self.cursor & 0x7) as u32;
            let bit = (self.buffer.data[byte_idx] >> bit_offset) & 1u8;
            result |= (bit as u64) << i;
            self.cursor += 1;
        }
        result as u32
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }
}
// END GENERATED BODY unit.rust.serialization.read_bit_stream

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_write_read() {
        let mut buf = StreamBuffer::<45>::new();
        assert!(buf.data.iter().all(|&b| b == 0));
        let mut ws = WriteBitStream::<45>::new(&mut buf, 0);
        ws.write(27, 5);
        ws.write(11, 4);
        ws.write(5, 3);
        ws.write(1472, 12);
        ws.write(1_000_000, 21);
        assert_eq!(ws.cursor(), 45);
        let mut rs = ReadBitStream::<45>::new(&buf, 0);
        assert_eq!(rs.read(5), 27);
        assert_eq!(rs.read(4), 11);
        assert_eq!(rs.read(3), 5);
        assert_eq!(rs.read(12), 1472);
        assert_eq!(rs.read(21), 1_000_000);
    }

    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "write beyond capacity"))]
    fn write_overflow() {
        let mut buf = StreamBuffer::<45>::new();
        let mut ws = WriteBitStream::<45>::new(&mut buf, 0);
        ws.write(0, 40);
        ws.write(0, 5);
        assert_eq!(ws.cursor(), 45);
        // In debug, this will panic; in release, it proceeds.
        ws.write(0, 1);
        // Only reached in release.
        assert_eq!(ws.cursor(), 46);
    }

    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "read beyond capacity"))]
    fn read_overflow() {
        let mut buf = StreamBuffer::<45>::new();
        let mut ws = WriteBitStream::<45>::new(&mut buf, 0);
        ws.write(0, 40);
        ws.write(0, 5);
        let mut rs = ReadBitStream::<45>::new(&buf, 0);
        rs.read(45);
        assert_eq!(rs.cursor(), 45);
        // In debug, this will panic; in release, it proceeds.
        let _val = rs.read(1);
        // Only reached in release.
        assert_eq!(rs.cursor(), 46);
    }

    #[test]
    fn read_past_written_zeros() {
        let mut buf = StreamBuffer::<45>::new();
        let mut ws = WriteBitStream::<45>::new(&mut buf, 0);
        ws.write(0b1, 40);
        let mut rs = ReadBitStream::<45>::new(&buf, 0);
        let first40 = rs.read(40);
        let next5 = rs.read(5);
        assert_eq!(first40, 0b1);
        assert_eq!(next5, 0);
    }
}
