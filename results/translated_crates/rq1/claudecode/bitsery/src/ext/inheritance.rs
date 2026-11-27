// bitsery - Inheritance 扩展
// BaseClass: 标准继承的基类序列化
// VirtualBaseClass: 虚拟继承的基类序列化

use crate::api::{SerializerApi, BitserySerializable, Extension};
use std::marker::PhantomData;

pub struct BaseClass<TBase> { _phantom: PhantomData<TBase> }
pub struct VirtualBaseClass<TBase> { _phantom: PhantomData<TBase> }
pub struct InheritanceContext { _private: () }

impl<TBase> BaseClass<TBase> { pub fn new() -> Self { Self { _phantom: PhantomData } } }
impl<TBase> VirtualBaseClass<TBase> { pub fn new() -> Self { Self { _phantom: PhantomData } } }
impl InheritanceContext { pub fn new() -> Self { Self { _private: () } } }

impl<TBase: BitserySerializable + 'static, T: BitserySerializable + 'static> Extension<T> for BaseClass<TBase> {
    type Value = TBase;

    fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value) {
        let base_mut = unsafe { &mut *((obj as *mut T) as *mut TBase) };
        f(ser, base_mut);
    }

    fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value) {
        let base_mut = unsafe { &mut *((obj as *mut T) as *mut TBase) };
        f(des, base_mut);
    }
}

impl<TBase: BitserySerializable + 'static, T: BitserySerializable + 'static> Extension<T> for VirtualBaseClass<TBase> {
    type Value = TBase;

    fn serialize<S: SerializerApi + ?Sized, F>(&self, ser: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value) {
        let base_mut = unsafe { &mut *((obj as *mut T) as *mut TBase) };
        f(ser, base_mut);
    }

    fn deserialize<S: SerializerApi + ?Sized, F>(&self, des: &mut S, obj: &mut T, f: F)
    where F: FnOnce(&mut S, &mut Self::Value) {
        let base_mut = unsafe { &mut *((obj as *mut T) as *mut TBase) };
        f(des, base_mut);
    }
}
