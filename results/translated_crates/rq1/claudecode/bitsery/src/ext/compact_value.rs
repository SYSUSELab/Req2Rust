// bitsery - CompactValue 扩展
// 可变长度整数编码（varint 风格），有符号值使用 ZigZag 编码

use crate::api::{SerializerApi, Extension};
use crate::details;

pub struct CompactValue;

macro_rules! impl_compact_value_signed {
    ($t:ty, $encode:path, $decode:path, $uty:ty) => {
        impl Extension<$t> for CompactValue {
            type Value = $t;
            fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut $t, _f: F)
            where F: FnOnce(&mut S, &mut Self::Value) {
                if std::mem::size_of::<$t>() == 1 { ser.write_bits_impl(*obj as u64, 8); }
                else { write_compact(ser, $encode(*obj as $t) as u64); }
            }
            fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, obj: &mut $t, _f: F)
            where F: FnOnce(&mut S, &mut Self::Value) {
                if std::mem::size_of::<$t>() == 1 { let mut b: u64 = 0; des.read_bits_impl(&mut b, 8); *obj = b as $t; }
                else { *obj = $decode(read_compact::<S>(des) as $uty) as $t; }
            }
        }
    };
}

macro_rules! impl_compact_value_unsigned {
    ($t:ty) => {
        impl Extension<$t> for CompactValue {
            type Value = $t;
            fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut $t, _f: F)
            where F: FnOnce(&mut S, &mut Self::Value) {
                if std::mem::size_of::<$t>() == 1 { ser.write_bits_impl(*obj as u64, 8); }
                else { write_compact(ser, *obj as u64); }
            }
            fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, obj: &mut $t, _f: F)
            where F: FnOnce(&mut S, &mut Self::Value) {
                if std::mem::size_of::<$t>() == 1 { let mut b: u64 = 0; des.read_bits_impl(&mut b, 8); *obj = b as $t; }
                else { *obj = read_compact::<S>(des) as $t; }
            }
        }
    };
}

impl_compact_value_signed!(i8,  identity_encode, identity_decode, u8);
impl_compact_value_signed!(i16, details::zigzag_encode_i16, details::zigzag_decode_i16, u16);
impl_compact_value_signed!(i32, details::zigzag_encode_i32, details::zigzag_decode_i32, u32);
impl_compact_value_signed!(i64, details::zigzag_encode_i64, details::zigzag_decode_i64, u64);
impl_compact_value_unsigned!(u8);
impl_compact_value_unsigned!(u16);
impl_compact_value_unsigned!(u32);
impl_compact_value_unsigned!(u64);

fn identity_encode(v: i8) -> u8 { v as u8 }
fn identity_decode(v: u8) -> i8 { v as i8 }

fn write_compact<S: SerializerApi + ?Sized>(ser: &mut S, mut val: u64) {
    while val > 0x7F {
        let byte = ((val & 0x7F) | 0x80) as u8;
        ser.write_bits_impl(byte as u64, 8);
        val >>= 7;
    }
    ser.write_bits_impl(val as u8 as u64, 8);
}

fn read_compact<S: SerializerApi + ?Sized>(des: &mut S) -> u64 {
    let mut result: u64 = 0;
    let mut shift = 0u32;
    loop {
        let mut byte: u64 = 0;
        des.read_bits_impl(&mut byte, 8);
        result |= (byte & 0x7F) << shift;
        if byte & 0x80 == 0 { break; }
        shift += 7;
    }
    result
}
