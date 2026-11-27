use crate::predicates::Predicates;
use crate::error::{OH_Rdb_ErrCode, Error};
use std::ffi::{CStr, CString};
use super::c_types::{ValueType, TYPE_NULL, TYPE_INT, TYPE_DOU, TYPE_STR, TYPE_BOOL};
use crate::ValueObject;

pub fn value_type_to_value_object(vt: &ValueType) -> ValueObject {
    match vt.tag {
        TYPE_NULL => ValueObject::Null,
        TYPE_INT => ValueObject::Int(vt.integer),
        TYPE_DOU => ValueObject::Double(vt.dou),
        TYPE_STR => {
            if vt.string.is_null() {
                ValueObject::Null
            } else {
                let s = unsafe { CStr::from_ptr(vt.string) }.to_str().unwrap_or("").to_owned();
                ValueObject::String(s)
            }
        }
        TYPE_BOOL => ValueObject::Int(if vt.boolean { 1 } else { 0 }),
        _ => ValueObject::Null,
    }
}

/// Wrapper holding a Predicates for FFI.
pub struct RdbPredicatesProxy {
    pred: Predicates,
}

impl RdbPredicatesProxy {
    pub fn new(table: &str) -> Self {
        RdbPredicatesProxy { pred: Predicates::new(table) }
    }

    pub fn get_predicates(&mut self) -> &mut Predicates {
        &mut self.pred
    }

    pub fn get_predicates_clone(&self) -> Option<Predicates> {
        Some(self.pred.clone())
    }
}

/// Create a new predicates proxy and return its raw pointer as handle.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreCreatePredicates(
    table: *const std::ffi::c_char,
) -> i64 {
    if table.is_null() {
        return -1;
    }
    let table_str = unsafe { CStr::from_ptr(table) }.to_str().unwrap_or("");
    if table_str.is_empty() {
        return -1;
    }
    let proxy = Box::new(RdbPredicatesProxy::new(table_str));
    Box::into_raw(proxy) as i64
}

/// Destroy predicates proxy.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreDestroyPredicates(
    handle: i64,
) -> i32 {
    if handle != 0 {
        unsafe { drop(Box::from_raw(handle as *mut RdbPredicatesProxy)); }
    }
    0
}

/// Build EqualTo condition.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreEqualTo(
    id: i64,
    field: *const std::ffi::c_char,
    value: ValueType,
) -> i32 {
    if id == 0 {
        return -1;
    }
    let proxy = unsafe { &mut *(id as *mut RdbPredicatesProxy) };
    let field_str = if field.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(field) }.to_str().unwrap_or("")
    };
    if field_str.is_empty() {
        return 0;
    }
    let val = value_type_to_value_object(&value);
    match proxy.get_predicates().equal_to(field_str, val) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

/// Build NotEqualTo condition.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreNotEqualTo(
    id: i64,
    field: *const std::ffi::c_char,
    value: ValueType,
) -> i32 {
    if id == 0 {
        return -1;
    }
    let proxy = unsafe { &mut *(id as *mut RdbPredicatesProxy) };
    let field_str = if field.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(field) }.to_str().unwrap_or("")
    };
    if field_str.is_empty() {
        return 0;
    }
    let val = value_type_to_value_object(&value);
    match proxy.get_predicates().not_equal_to(field_str, val) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}
