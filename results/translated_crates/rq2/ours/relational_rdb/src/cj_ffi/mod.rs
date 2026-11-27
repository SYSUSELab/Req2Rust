pub mod predicates;
pub mod result_set;
pub mod observer;
pub mod c_types;
pub mod store;

pub use self::predicates::*;
pub use self::result_set::*;
pub use self::observer::*;

use std::ffi::CStr;
use std::sync::{Arc, Mutex, OnceLock, atomic::{AtomicI64, Ordering}};
use std::collections::HashMap;

use crate::predicates::Predicates;
use crate::error::OH_Rdb_ErrCode;

// Predicates handle registry
static NEXT_PREDICATES_HANDLE: AtomicI64 = AtomicI64::new(1);

fn predicates_registry() -> &'static Mutex<HashMap<i64, Arc<Mutex<Predicates>>>> {
    static REG: OnceLock<Mutex<HashMap<i64, Arc<Mutex<Predicates>>>>> = OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn alloc_predicates_handle(pred: Predicates) -> i64 {
    let id = NEXT_PREDICATES_HANDLE.fetch_add(1, Ordering::SeqCst);
    predicates_registry().lock().unwrap().insert(id, Arc::new(Mutex::new(pred)));
    id
}

pub fn get_predicates_handle(id: i64) -> Option<Arc<Mutex<Predicates>>> {
    predicates_registry().lock().unwrap().get(&id).cloned()
}

pub fn release_predicates_handle(id: i64) {
    predicates_registry().lock().unwrap().remove(&id);
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOn(
    id: i64,
    event: *const std::ffi::c_char,
    inter_process: bool,
    callback_id: i64,
    _callback_ref: *const std::ffi::c_void,
) -> i32 {
    if event.is_null() {
        return -1;
    }
    let c_str = unsafe { CStr::from_ptr(event) };
    let event = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    // Transmute callback_ref to a no-arg C callback
    let func: observer::CNoArgCallback = unsafe { std::mem::transmute(_callback_ref as usize) };
    let cb_type = observer::CallbackType::NoArg(func);
    let mode = observer::map_event_to_mode(event, inter_process);
    match observer::call_store_on_with_callback_type(id, event, mode, callback_id, Some(cb_type)) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOff(
    id: i64,
    event: *const std::ffi::c_char,
    _inter_process: bool,
    callback_id: i64,
) -> i32 {
    if event.is_null() {
        return -1;
    }
    let c_str = unsafe { CStr::from_ptr(event) };
    let event = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match observer::call_store_off(id, event, callback_id) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

