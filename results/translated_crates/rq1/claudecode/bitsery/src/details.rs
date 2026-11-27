// bitsery - 内部工具函数
// 字节交换、字节序检测、可变长度大小编解码

use crate::common::*;

/// 检测系统字节序
pub const fn get_system_endianness() -> EndiannessType {
    let sample: u32 = 0x01020304u32;
    let first_byte: u8 = unsafe { *(std::mem::transmute::<&u32, *const u8>(&sample)) };
    if first_byte == 0x04 {
        EndiannessType::LittleEndian
    } else {
        EndiannessType::BigEndian
    }
}

/// 检测是否需要字节交换
pub const fn should_swap<C: ConfigTrait>(type_size: usize) -> bool {
    if type_size == 1 {
        return false;
    }
    // 在 const fn 中无法直接调用 get_system_endianness
    // 我们在运行时处理（见下方内联版本）
    // 这里返回保守答案
    true
}

/// 运行时检查是否需要交换
#[inline]
pub fn should_swap_runtime<C: ConfigTrait>(type_size: usize) -> bool {
    type_size != 1 && C::ENDIANNESS != get_system_endianness()
}

/// 交换 u16 字节序
#[inline]
pub fn swap_u16(value: u16) -> u16 {
    (value & 0x00ff) << 8 | (value & 0xff00) >> 8
}

/// 交换 u32 字节序
#[inline]
pub fn swap_u32(value: u32) -> u32 {
    (value & 0x000000ff) << 24
        | (value & 0x0000ff00) << 8
        | (value & 0x00ff0000) >> 8
        | (value & 0xff000000) >> 24
}

/// 交换 u64 字节序
#[inline]
pub fn swap_u64(value: u64) -> u64 {
    (value & 0x00000000FFFFFFFF) << 32
        | (value & 0xFFFFFFFF00000000) >> 32
        | (value & 0x0000FFFF0000FFFF) << 16
        | (value & 0xFFFF0000FFFF0000) >> 16
        | (value & 0x00FF00FF00FF00FF) << 8
        | (value & 0xFF00FF00FF00FF00) >> 8
}

/// 可变长度写大小编码（1-4字节）
pub fn write_size(w: &mut impl WriteBytes, size: usize) {
    assert!(size < 0x40000000, "size too large for variable-length encoding");
    if size < 0x80 {
        w.write_u8(size as u8);
    } else if size < 0x4000 {
        w.write_u8(((size >> 8) | 0x80) as u8);
        w.write_u8(size as u8);
    } else {
        w.write_u8(((size >> 24) | 0xC0) as u8);
        w.write_u8((size >> 16) as u8);
        w.write_u16(size as u16);
    }
}

/// 可变长度读大小编码
pub fn read_size<C: ConfigTrait>(r: &mut impl ReadBytes, max_size: usize) -> usize {
    let hb = r.read_u8();
    let size = if hb < 0x80 {
        hb as usize
    } else {
        let lb = r.read_u8();
        if hb & 0x40 != 0 {
            let lw = r.read_u16();
            ((((hb & 0x3F) as usize) << 8 | lb as usize) << 16) | lw as usize
        } else {
            ((hb & 0x7F) as usize) << 8 | lb as usize
        }
    };
    if C::CHECK_DATA_ERRORS && size > max_size {
        return 0;
    }
    size
}

/// 简易字节写入 trait（内部使用）
pub trait WriteBytes {
    fn write_u8(&mut self, v: u8);
    fn write_u16(&mut self, v: u16);
    fn write_u32(&mut self, v: u32);
    fn write_u64(&mut self, v: u64);
    fn write_bytes(&mut self, data: &[u8]);
}

/// 简易字节读取 trait（内部使用）
pub trait ReadBytes {
    fn read_u8(&mut self) -> u8;
    fn read_u16(&mut self) -> u16;
    fn read_u32(&mut self) -> u32;
    fn read_u64(&mut self) -> u64;
    fn read_bytes(&mut self, buf: &mut [u8]);
}

/// 计算表示 min..=max 范围所需的比特数
pub fn calc_required_bits<T: Into<i64> + Copy>(min: T, max: T) -> usize {
    let range = max.into() - min.into();
    if range <= 0 {
        return 0;
    }
    let mut v = range as u64;
    let mut bits = 0usize;
    while v > 0 {
        v >>= 1;
        bits += 1;
    }
    bits
}

/// ZigZag 编码：将有符号整数映射到无符号整数，使小负数占用更少字节
#[inline]
pub fn zigzag_encode_i64(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

#[inline]
pub fn zigzag_encode_i32(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

#[inline]
pub fn zigzag_encode_i16(v: i16) -> u16 {
    ((v << 1) ^ (v >> 15)) as u16
}

#[inline]
pub fn zigzag_decode_i64(v: u64) -> i64 {
    ((v >> 1) as i64) ^ (-((v & 1) as i64))
}

#[inline]
pub fn zigzag_decode_i32(v: u32) -> i32 {
    ((v >> 1) as i32) ^ (-((v & 1) as i32))
}

#[inline]
pub fn zigzag_decode_i16(v: u16) -> i16 {
    ((v >> 1) as i16) ^ (-((v & 1) as i16))
}
