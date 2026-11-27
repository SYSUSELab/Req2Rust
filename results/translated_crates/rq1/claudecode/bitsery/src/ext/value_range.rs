// bitsery - ValueRange 扩展
// 将值压缩到指定范围 [min, max] 内，仅使用必要的比特数

use crate::api::{SerializerApi, Extension};
use crate::details;

/// 将值压缩到 [min, max] 范围内的扩展
pub struct ValueRange<T> {
    pub min: T,
    pub max: T,
    pub bits_required: usize,
}

impl<T: Copy + Into<i64> + PartialOrd + 'static> ValueRange<T> {
    pub fn new(min: T, max: T) -> Self {
        let bits = details::calc_required_bits::<i64>(min.into(), max.into());
        Self { min, max, bits_required: bits }
    }
}

impl ValueRange<f32> {
    pub fn with_precision(min: f32, max: f32, precision: f32) -> Self {
        let range = ((max - min) / precision) as u32;
        let bits = if range == 0 { 0 } else {
            let mut v: u32 = range;
            let mut b = 0usize;
            while v > 0 { v >>= 1; b += 1; }
            b
        };
        Self { min, max, bits_required: bits }
    }
}

impl ValueRange<f64> {
    pub fn with_precision(min: f64, max: f64, precision: f64) -> Self {
        let range = ((max - min) / precision) as u64;
        let bits = if range == 0 { 0 } else {
            let mut v: u64 = range;
            let mut b = 0usize;
            while v > 0 { v >>= 1; b += 1; }
            b
        };
        Self { min, max, bits_required: bits }
    }
}

impl<T: Copy + Into<i64> + PartialOrd + 'static> Extension<T> for ValueRange<T> {
    type Value = T;

    fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut T, _f: F)
    where F: FnOnce(&mut S, &mut Self::Value)
    {
        assert!(*obj >= self.min && *obj <= self.max);
        let range_val: u64 = (*obj).into() as u64 - self.min.into() as u64;
        ser.write_bits_impl(range_val, self.bits_required);
    }

    fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, _obj: &mut T, _f: F)
    where F: FnOnce(&mut S, &mut Self::Value)
    {
        let mut _val: u64 = 0;
        des.read_bits_impl(&mut _val, self.bits_required);
    }
}
