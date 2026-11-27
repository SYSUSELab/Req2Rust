use crate::result_set::ResultSet;
use crate::error::{OH_Rdb_ErrCode, Error};
use std::ffi::CString;

fn set_error_and_ret(rtn_code: *mut i32, code: OH_Rdb_ErrCode) -> i32 {
    if !rtn_code.is_null() {
        unsafe { *rtn_code = code as i32; }
    }
    -1
}

/// Proxy object holding a boxed ResultSet.
pub struct RdbResultSetProxy {
    rs: Option<Box<dyn ResultSet>>,
    closed: bool,
}

impl RdbResultSetProxy {
    pub fn new(rs: Box<dyn ResultSet>) -> Self {
        RdbResultSetProxy {
            rs: Some(rs),
            closed: false,
        }
    }

    fn go_to_next_row(&mut self) -> Result<bool, Error> {
        if self.closed {
            return Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "ResultSet is closed"));
        }
        if let Some(ref mut rs) = self.rs {
            rs.go_to_next_row()
        } else {
            Err(Error::new(OH_Rdb_ErrCode::E_INVALID_ARGS, "null result set handle"))
        }
    }

    fn get_string(&self, column_index: i32) -> Result<String, Error> {
        if self.closed {
            return Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "ResultSet is closed"));
        }
        if let Some(ref rs) = self.rs {
            rs.get_string(column_index)
        } else {
            Err(Error::new(OH_Rdb_ErrCode::E_INVALID_ARGS, "null result set handle"))
        }
    }

    fn get_long(&self, column_index: i32) -> Result<i64, Error> {
        if self.closed {
            return Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "ResultSet is closed"));
        }
        if let Some(ref rs) = self.rs {
            rs.get_long(column_index)
        } else {
            Err(Error::new(OH_Rdb_ErrCode::E_INVALID_ARGS, "null result set handle"))
        }
    }

    fn get_double(&self, column_index: i32) -> Result<f64, Error> {
        if self.closed {
            return Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "ResultSet is closed"));
        }
        if let Some(ref rs) = self.rs {
            rs.get_double(column_index)
        } else {
            Err(Error::new(OH_Rdb_ErrCode::E_INVALID_ARGS, "null result set handle"))
        }
    }

    fn close(&mut self) -> Result<(), Error> {
        if self.closed {
            // Already closed, return error? C++ returns -1 or native error.
            // We'll return AlreadyClosed error.
            return Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "ResultSet is already closed"));
        }
        if let Some(ref mut rs) = self.rs {
            rs.close()?;
            self.closed = true;
            Ok(())
        } else {
            Err(Error::new(OH_Rdb_ErrCode::E_INVALID_ARGS, "null result set handle"))
        }
    }
}


/// Create a result set handle from a boxed ResultSet. This is for internal testing only.
/// In production, the handle is obtained from store query functions.
#[allow(unused)]
pub fn create_result_set_handle(rs: Box<dyn ResultSet>) -> i64 {
    let proxy = RdbResultSetProxy::new(rs);
    let raw = Box::into_raw(Box::new(proxy));
    raw as i64
}


#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreResultSetDestroy(handle: i64) {
    if handle == 0 { return; }
    unsafe { drop(Box::from_raw(handle as *mut RdbResultSetProxy)); }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreGoToNextRow(
    handle: i64,
    rtn_code: *mut i32,
) -> bool {
    if handle == 0 {
        if !rtn_code.is_null() { unsafe { *rtn_code = OH_Rdb_ErrCode::E_INVALID_ARGS as i32; } }
        return false;
    }
    let proxy = unsafe { &mut *(handle as *mut RdbResultSetProxy) };
    match proxy.go_to_next_row() {
        Ok(true) => {
            if !rtn_code.is_null() { unsafe { *rtn_code = 0; } }
            true
        }
        Ok(false) => {
            if !rtn_code.is_null() { unsafe { *rtn_code = 0; } }
            false
        }
        Err(e) => {
            if !rtn_code.is_null() { unsafe { *rtn_code = e.code as i32; } }
            false
        },
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreGetString(
    handle: i64,
    column_index: i32,
    rtn_code: *mut i32,
) -> *mut std::ffi::c_char {
    if handle == 0 {
        set_error_and_ret(rtn_code, OH_Rdb_ErrCode::E_INVALID_ARGS);
        return std::ptr::null_mut();
    }
    let proxy = unsafe { &*(handle as *const RdbResultSetProxy) };
    match proxy.get_string(column_index) {
        Ok(s) => {
            if !rtn_code.is_null() { unsafe { *rtn_code = 0; } }
            let c_string = CString::new(s).unwrap_or_default();
            c_string.into_raw()
        }
        Err(e) => {
            set_error_and_ret(rtn_code, e.code);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreGetLong(
    handle: i64,
    column_index: i32,
    rtn_code: *mut i32,
) -> i64 {
    if handle == 0 {
        set_error_and_ret(rtn_code, OH_Rdb_ErrCode::E_INVALID_ARGS);
        return 0;
    }
    let proxy = unsafe { &*(handle as *const RdbResultSetProxy) };
    match proxy.get_long(column_index) {
        Ok(val) => {
            if !rtn_code.is_null() { unsafe { *rtn_code = 0; } }
            val
        }
        Err(e) => {
            set_error_and_ret(rtn_code, e.code);
            0
        }
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreGetDouble(
    handle: i64,
    column_index: i32,
    rtn_code: *mut i32,
) -> f64 {
    if handle == 0 {
        set_error_and_ret(rtn_code, OH_Rdb_ErrCode::E_INVALID_ARGS);
        return 0.0;
    }
    let proxy = unsafe { &*(handle as *const RdbResultSetProxy) };
    match proxy.get_double(column_index) {
        Ok(val) => {
            if !rtn_code.is_null() { unsafe { *rtn_code = 0; } }
            val
        }
        Err(e) => {
            set_error_and_ret(rtn_code, e.code);
            0.0
        }
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreClose(
    handle: i64,
) -> i32 {
    if handle == 0 {
        return -1;
    }
    let proxy = unsafe { &mut *(handle as *mut RdbResultSetProxy) };
    match proxy.close() {
        Ok(_) => 0,
        Err(_) => -1,
    }
}
