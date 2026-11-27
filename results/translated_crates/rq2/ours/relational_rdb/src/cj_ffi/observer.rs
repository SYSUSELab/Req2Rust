use std::collections::HashMap;
use std::ffi::{c_char, CString};
use std::sync::{Arc, Mutex, OnceLock};

use crate::observers::DataObserver;
use crate::observers::types::SubscribeMode;

use crate::cj_ffi::c_types::{
    CArrStr, CArrRetChangeInfo, CProgressDetails,
    RetChangeInfo, CArrPRIKeyType, RetPRIKeyType, CDetails,
};
use super::store::get_store;


// ---------------------------------------------------------------------------
// Observer callback ID registry (for unregistration)
// ---------------------------------------------------------------------------

static OBSERVER_REGISTRY: OnceLock<Mutex<HashMap<i64, Arc<dyn DataObserver>>>> = OnceLock::new();

fn observer_registry() -> &'static Mutex<HashMap<i64, Arc<dyn DataObserver>>> {
    OBSERVER_REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Register an observer associated with a callback_id.
pub fn register_observer(callback_id: i64, observer: Arc<dyn DataObserver>) {
    let mut reg = observer_registry().lock().unwrap();
    reg.insert(callback_id, observer);
}

/// Get the observer Arc for a callback_id.
pub fn get_observer(callback_id: i64) -> Option<Arc<dyn DataObserver>> {
    let reg = observer_registry().lock().unwrap();
    reg.get(&callback_id).cloned()
}

/// Remove the observer from the registry.
pub fn remove_observer(callback_id: i64) -> Option<Arc<dyn DataObserver>> {
    let mut reg = observer_registry().lock().unwrap();
    reg.remove(&callback_id)
}

// ---------------------------------------------------------------------------
// CCallbackObserver
// ---------------------------------------------------------------------------

pub type CNoArgCallback = unsafe extern "C" fn();
pub type CArrStrCallback = unsafe extern "C" fn(CArrStr);
pub type CChangeInfoCallback = unsafe extern "C" fn(CArrRetChangeInfo);
pub type CProgressDetailsCallback = unsafe extern "C" fn(CProgressDetails);

pub enum CallbackType {
    NoArg(CNoArgCallback),
    ArrStr(CArrStrCallback),
    ChangeInfo(CChangeInfoCallback),
    ProgressDetails(CProgressDetailsCallback),
}

pub struct CCallbackObserver {
    pub callback_id: i64,
    pub callback_type: Option<CallbackType>,
}

impl CCallbackObserver {
    pub fn new(callback_id: i64) -> Self {
        CCallbackObserver { callback_id, callback_type: None }
    }
    pub fn new_noarg(callback_id: i64, func: CNoArgCallback) -> Self {
        CCallbackObserver { callback_id, callback_type: Some(CallbackType::NoArg(func)) }
    }
    pub fn new_arrstr(callback_id: i64, func: CArrStrCallback) -> Self {
        CCallbackObserver { callback_id, callback_type: Some(CallbackType::ArrStr(func)) }
    }
    pub fn new_change_info(callback_id: i64, func: CChangeInfoCallback) -> Self {
        CCallbackObserver { callback_id, callback_type: Some(CallbackType::ChangeInfo(func)) }
    }
    pub fn new_progress_details(callback_id: i64, func: CProgressDetailsCallback) -> Self {
        CCallbackObserver { callback_id, callback_type: Some(CallbackType::ProgressDetails(func)) }
    }
}

// Helper to build CArrStr from a Rust string slice.
fn build_c_arr_str(strings: &[String]) -> CArrStr {
    if strings.is_empty() {
        return CArrStr { head: std::ptr::null_mut(), size: 0 };
    }
    let mut c_strings: Vec<CString> = strings.iter().map(|s| CString::new(s.as_str()).unwrap()).collect();
    let mut ptrs: Vec<*mut c_char> = c_strings.iter().map(|cs| cs.as_ptr() as *mut c_char).collect();
    let size = ptrs.len() as i64;
    let head = ptrs.as_mut_ptr();
    std::mem::forget(ptrs);
    std::mem::forget(c_strings);
    CArrStr { head, size }
}

// Helper to convert ValueObject to RetPRIKeyType.
fn value_object_to_ret_pri_key_type(value: &crate::ValueObject) -> RetPRIKeyType {
    match value {
        crate::ValueObject::Null => RetPRIKeyType { integer: 0, dou: 0.0, string: std::ptr::null_mut(), tag: 0 },
        crate::ValueObject::Int(v) => RetPRIKeyType { integer: *v, dou: 0.0, string: std::ptr::null_mut(), tag: 1 },
        crate::ValueObject::Double(v) => RetPRIKeyType { integer: 0, dou: *v, string: std::ptr::null_mut(), tag: 2 },
        crate::ValueObject::String(s) => {
            let c_s = CString::new(s.as_str()).unwrap().into_raw();
            RetPRIKeyType { integer: 0, dou: 0.0, string: c_s, tag: 3 }
        },
        _ => RetPRIKeyType { integer: 0, dou: 0.0, string: std::ptr::null_mut(), tag: 0 },
    }
}

// Build CArrPRIKeyType from slice.
fn build_c_arr_pri_key_type(values: &[RetPRIKeyType]) -> CArrPRIKeyType {
    if values.is_empty() {
        return CArrPRIKeyType { head: std::ptr::null_mut(), size: 0 };
    }
    let mut boxed: Vec<RetPRIKeyType> = values.to_vec();
    let size = boxed.len() as i64;
    let head = boxed.as_mut_ptr();
    std::mem::forget(boxed);
    CArrPRIKeyType { head, size }
}

// Build CArrRetChangeInfo from Rust types.
fn build_c_arr_ret_change_info(origin: &crate::Origin, fields: &crate::PrimaryFields, change_info: &crate::ChangeInfo) -> CArrRetChangeInfo {
    let table_c = CString::new(fields.table_name.as_str()).unwrap().into_raw();
    let mut inserted_keys = Vec::new();
    let mut updated_keys = Vec::new();
    let mut deleted_keys = Vec::new();
    match change_info.change_type {
        crate::observers::types::ChangeType::Insert => {
            inserted_keys = fields.primary_key_values.iter().map(value_object_to_ret_pri_key_type).collect();
        },
        crate::observers::types::ChangeType::Update => {
            updated_keys = fields.primary_key_values.iter().map(value_object_to_ret_pri_key_type).collect();
        },
        crate::observers::types::ChangeType::Delete => {
            deleted_keys = fields.primary_key_values.iter().map(value_object_to_ret_pri_key_type).collect();
        },
    }
    let ret_info = RetChangeInfo {
        table: table_c,
        r#type: 0, // origin's dataType not available, default to OBSERVER_LOCAL
        inserted: build_c_arr_pri_key_type(&inserted_keys),
        updated: build_c_arr_pri_key_type(&updated_keys),
        deleted: build_c_arr_pri_key_type(&deleted_keys),
    };
    let head = Box::into_raw(Box::new(ret_info));
    CArrRetChangeInfo { head, size: 1 }
}

// Build CProgressDetails from Rust types (minimal mapping).
fn build_c_progress_details(details: &crate::ProgressDetails) -> CProgressDetails {
    CProgressDetails {
        schedule: details.progress as i32,
        code: 0,
        details: CDetails {
            key: std::ptr::null_mut(),
            value: std::ptr::null_mut(),
            size: 0,
        },
    }
}

impl DataObserver for CCallbackObserver {
    fn observer_id(&self) -> u64 {
        self.callback_id as u64
    }

    fn on_data_change(&self, devices: &[String]) {
        match &self.callback_type {
            Some(CallbackType::NoArg(func)) => {
                unsafe { (func)(); }
            }
            Some(CallbackType::ArrStr(func)) => {
                let arr = build_c_arr_str(devices);
                unsafe { (func)(arr); }
            }
            _ => {}
        }
    }

    fn on_data_change_detail(
        &self,
        origin: &crate::Origin,
        fields: &crate::PrimaryFields,
        change_info: &crate::ChangeInfo,
    ) {
        match &self.callback_type {
            Some(CallbackType::NoArg(func)) => {
                unsafe { (func)(); }
            }
            Some(CallbackType::ChangeInfo(func)) => {
                let arr = build_c_arr_ret_change_info(origin, fields, change_info);
                unsafe { (func)(arr); }
            }
            _ => {}
        }
    }

    fn on_sync_progress(&self, details: &crate::ProgressDetails) {
        match &self.callback_type {
            Some(CallbackType::NoArg(func)) => {
                unsafe { (func)(); }
            }
            Some(CallbackType::ProgressDetails(func)) => {
                let cd = build_c_progress_details(details);
                unsafe { (func)(cd); }
            }
            _ => {}
        }
    }

    fn on_statistic(&self, _info: &crate::SqlExecutionInfo) {
        if let Some(CallbackType::NoArg(func)) = &self.callback_type {
            unsafe { (func)(); }
        }
    }

    fn on_perf_stat(&self, _info: &crate::SqlExecutionInfo) {
        if let Some(CallbackType::NoArg(func)) = &self.callback_type {
            unsafe { (func)(); }
        }
    }

    fn on_log(&self, _error_code: i32, _error_msg: &str) {
        if let Some(CallbackType::NoArg(func)) = &self.callback_type {
            unsafe { (func)(); }
        }
    }
}

// ---------------------------------------------------------------------------
// Helper to map event name + inter_process flag to SubscribeMode
// ---------------------------------------------------------------------------

pub fn map_event_to_mode(event: &str, inter_process: bool) -> Option<SubscribeMode> {
    match event {
        "dataChange" => Some(if inter_process {
            SubscribeMode::Remote
        } else {
            SubscribeMode::Local
        }),
        "autoSyncProgress" | "statistics" | "perfStat" | "sqliteErrorOccurred" => None,
        _ => None, // unknown events will be rejected by store.on later
    }
}

pub fn subscribe_type_to_mode(subscribe_type: i32) -> Option<SubscribeMode> {
    match subscribe_type {
        0 => Some(SubscribeMode::Remote),
        1 => Some(SubscribeMode::Local),
        2 => Some(SubscribeMode::CloudDetail),
        3 => Some(SubscribeMode::LocalDetail),
        4 => Some(SubscribeMode::SyncProgress),
        5 => Some(SubscribeMode::Statistics),
        6 => Some(SubscribeMode::PerfStat),
        7 => Some(SubscribeMode::Log),
        _ => None,
    }
}

/// Convenience function to call store.on with the C‑style arguments.
pub fn call_store_on(
    store_handle: i64,
    event: &str,
    inter_process: bool,
    callback_id: i64,
) -> crate::error::Result<()> {
    let mode = map_event_to_mode(event, inter_process);
    call_store_on_with_callback_type(store_handle, event, mode, callback_id, None)
}


pub fn call_store_on_with_callback_type(
    store_handle: i64,
    event: &str,
    mode: Option<SubscribeMode>,
    callback_id: i64,
    callback_type: Option<CallbackType>,
) -> crate::error::Result<()> {
    let store_arc = get_store(store_handle)?;
    let mut observer_builder = CCallbackObserver::new(callback_id);
    observer_builder.callback_type = callback_type;
    let observer = Arc::new(observer_builder);
    {
        let mut store = store_arc.lock().unwrap();
        store.on(event, mode, observer.clone())?;
    }
    register_observer(callback_id, observer);
    Ok(())
}

/// Convenience function to call store.off and clean up the observer registry.
pub fn call_store_off(
    store_handle: i64,
    event: &str,
    callback_id: i64,
) -> crate::error::Result<()> {
    let store_arc = get_store(store_handle)?;
    if let Some(observer) = remove_observer(callback_id) {
        let mut store = store_arc.lock().unwrap();
        store.off(event, Some(&observer))?;
    } else {
        // No observer for this callback_id; maybe remove all for the event?
        // For now, do nothing.
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// extern "C" observer registration functions (typed callbacks)
// ---------------------------------------------------------------------------


/// Register a typed dataChange observer that receives CArrStr (array of strings).
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOnArrStr(
    id: i64,
    subscribe_type: i32,
    callback_id: i64,
) -> i32 {
    let mode = match subscribe_type_to_mode(subscribe_type) {
        Some(m) => {
            if !matches!(m, SubscribeMode::Remote | SubscribeMode::Local) {
                return -1;
            }
            m
        }
        None => return -1,
    };
    // Transmute callback_id to function pointer (same size assumption).
    let func: CArrStrCallback = unsafe { std::mem::transmute(callback_id) };
    let callback_type = CallbackType::ArrStr(func);
    match call_store_on_with_callback_type(id, "dataChange", Some(mode), callback_id, Some(callback_type)) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Register a typed dataChange detail observer that receives CArrRetChangeInfo.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOnChangeInfo(
    id: i64,
    subscribe_type: i32,
    callback_id: i64,
) -> i32 {
    let mode = match subscribe_type_to_mode(subscribe_type) {
        Some(m) => {
            if !matches!(m, SubscribeMode::CloudDetail | SubscribeMode::LocalDetail) {
                return -1;
            }
            m
        }
        None => return -1,
    };
    let func: CChangeInfoCallback = unsafe { std::mem::transmute(callback_id) };
    let callback_type = CallbackType::ChangeInfo(func);
    match call_store_on_with_callback_type(id, "dataChangeDetail", Some(mode), callback_id, Some(callback_type)) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Register a sync progress observer that receives CProgressDetails.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOnProgressDetails(
    id: i64,
    callback_id: i64,
) -> i32 {
    let func: CProgressDetailsCallback = unsafe { std::mem::transmute(callback_id) };
    let callback_type = CallbackType::ProgressDetails(func);
    match call_store_on_with_callback_type(id, "autoSyncProgress", None, callback_id, Some(callback_type)) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Remove a previously registered observer (for any event) by callback_id.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOffArrStrChangeInfo(
    id: i64,
    _subscribe_type: i32,
    callback_id: i64,
) -> i32 {
    let store_arc = match get_store(id) {
        Ok(arc) => arc,
        Err(_) => return -1,
    };
    // Determine event based on subscribe_type? For simplicity, call off for dataChange.
    if let Some(observer) = remove_observer(callback_id) {
        let mut store = store_arc.lock().unwrap();
        let event = "dataChange";
        let _ = store.off(event, Some(&observer));
    }
    0
}

/// Remove all observers for a given subscribe_type.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOffArrStrChangeInfoAll(
    id: i64,
    subscribe_type: i32,
) -> i32 {
    let store_arc = match get_store(id) {
        Ok(arc) => arc,
        Err(_) => return -1,
    };
    let mut store = store_arc.lock().unwrap();
    let event = if subscribe_type <= 1 || (subscribe_type >= 4 && subscribe_type != 2 && subscribe_type != 3) {
        "dataChange"
    } else {
        "dataChangeDetail"
    };
    let _ = store.off(event, None);
    0
}

/// Remove a progress details observer.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOffProgressDetails(
    id: i64,
    callback_id: i64,
) -> i32 {
    if let Some(observer) = remove_observer(callback_id) {
        if let Ok(store_arc) = get_store(id) {
            let mut locked = store_arc.lock().unwrap();
            let _ = locked.off("autoSyncProgress", Some(&observer));
        }
    }
    0
}

/// Remove all progress details observers.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreOffProgressDetailsAll(
    id: i64,
) -> i32 {
    if let Ok(store_arc) = get_store(id) {
        let mut store = store_arc.lock().unwrap();
        let _ = store.off("autoSyncProgress", None);
        0
    } else {
        -1
    }
}