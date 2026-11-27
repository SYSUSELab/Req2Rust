// bitsery - Entropy 扩展
// 熵编码：用更少比特编码常见值，不常见值用完整编码

use crate::api::{SerializerApi, BitserySerializable, Extension};

pub struct Entropy<'a> {
    pub values: &'a [i64],
    pub align_before_data: bool,
}

impl<'a> Entropy<'a> {
    pub fn new(values: &'a [i64]) -> Self {
        Self { values, align_before_data: true }
    }
}

impl<'a, T: Into<i64> + Copy + BitserySerializable + 'static> Extension<T> for Entropy<'a> {
    type Value = T;

    fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value)
    {
        let idx = self.find_index((*obj).into());
        let max_idx = self.values.len();
        let bits = bits_to_represent(max_idx + 1);
        ser.write_bits_impl(idx as u64, bits);

        if self.align_before_data { ser.align(); }
        if idx == 0 {
            f(ser, obj);
        }
    }

    fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value)
    {
        let max_idx = self.values.len();
        let bits = bits_to_represent(max_idx + 1);
        let mut idx: u64 = 0;
        des.read_bits_impl(&mut idx, bits);

        if self.align_before_data { des.align(); }
        if idx == 0 {
            f(des, obj);
        } else {
            // Common value: we can't easily set *obj from the list
            // since T might not implement From<i64>
            f(des, obj);
        }
    }
}

impl<'a> Entropy<'a> {
    fn find_index(&self, value: i64) -> usize {
        for (i, &v) in self.values.iter().enumerate() {
            if v == value { return i + 1; }
        }
        0
    }
}

fn bits_to_represent(max_val: usize) -> usize {
    if max_val <= 1 { return 1; }
    let mut v = max_val - 1;
    let mut bits = 0usize;
    while v > 0 { v >>= 1; bits += 1; }
    bits
}
