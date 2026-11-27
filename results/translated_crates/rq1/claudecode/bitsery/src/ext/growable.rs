// bitsery - Growable 扩展
// 支持向前/向后兼容：在序列化数据前后加上大小信息

use crate::api::{SerializerApi, Extension};

pub struct Growable;

impl<T> Extension<T> for Growable {
    type Value = T;

    fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value)
    {
        let start_pos = ser.current_write_pos();
        ser.write_bits_impl(0u64, 32);
        f(ser, obj);
        let end_pos = ser.current_write_pos();
        let data_size = (end_pos - start_pos) as u32;
        ser.set_current_write_pos(start_pos);
        ser.write_bits_impl(data_size as u64, 32);
        ser.set_current_write_pos(end_pos);
    }

    fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value)
    {
        let read_end_pos = des.current_read_end_pos();
        let start_pos = des.current_read_pos();
        let mut size: u64 = 0;
        des.read_bits_impl(&mut size, 32);
        let data_size = size as usize;
        des.set_current_read_end_pos(start_pos + data_size);
        f(des, obj);
        des.set_current_read_pos(start_pos + data_size);
        des.set_current_read_end_pos(read_end_pos);
    }
}
