use std::collections::HashMap;
use std::sync::{Arc, Mutex, atomic::{AtomicI64, Ordering}, OnceLock};
use crate::store::RdbStore;
use crate::config::{RdbStoreConfig, SecurityLevel};
use crate::error::{Result as RdbResult, Error, OH_Rdb_ErrCode};
use crate::{ValueObject, ValuesBucket, ConflictResolution};
use crate::cj_ffi::c_types::{CStoreConfig, CValuesBucket, ValueType};
use crate::cj_ffi::predicates::value_type_to_value_object;
use crate::cj_ffi::get_predicates_handle;
use std::ffi::{CStr, CString, c_char};
use std::slice;

// -----------------------------------------------------------------------------
// Handle Registry
// -----------------------------------------------------------------------------
static NEXT_HANDLE: AtomicI64 = AtomicI64::new(1);


fn registry() -> &'static Mutex<HashMap<i64, Arc<Mutex<RdbStore>>>> {
    static REG: OnceLock<Mutex<HashMap<i64, Arc<Mutex<RdbStore>>>>> = OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn alloc_handle(store: RdbStore) -> i64 {
    let id = NEXT_HANDLE.fetch_add(1, Ordering::SeqCst);
    let arc = Arc::new(Mutex::new(store));
    registry().lock().unwrap().insert(id, arc);
    id
}

pub(crate) fn get_store(handle: i64) -> RdbResult<Arc<Mutex<RdbStore>>> {
    if handle == 0 {
        return Err(Error::param_error("null store handle"));
    }
    let reg = registry().lock().unwrap();
    reg.get(&handle)
        .cloned()
        .ok_or_else(|| Error::param_error("invalid store handle"))
}

pub(crate) fn release_handle(handle: i64) {
    if handle != 0 {
        registry().lock().unwrap().remove(&handle);
    }
}

// -----------------------------------------------------------------------------
// Helper: set error code out-pointer and return -1
// -----------------------------------------------------------------------------
fn set_error_and_ret(rtn_code: *mut i32, code: OH_Rdb_ErrCode) -> i32 {
    if !rtn_code.is_null() {
        unsafe { *rtn_code = code as i32; }
    }
    -1
}

fn set_error_and_ret_i64(rtn_code: *mut i32, code: OH_Rdb_ErrCode) -> i64 {
    if !rtn_code.is_null() {
        unsafe { *rtn_code = code as i32; }
    }
    -1
}

fn set_error_and_return_null(rtn_code: *mut i32, code: OH_Rdb_ErrCode) -> *mut c_char {
    set_error_and_ret(rtn_code, code);
    std::ptr::null_mut()
}

// -----------------------------------------------------------------------------
// Helper: convert CValuesBucket to Rust ValuesBucket
// -----------------------------------------------------------------------------
fn convert_c_values_bucket(bucket: &CValuesBucket) -> RdbResult<ValuesBucket> {
    if bucket.size <= 0 {
        return Err(Error::param_error("ValuesBucket is empty"));
    }
    let keys = unsafe { slice::from_raw_parts(bucket.key, bucket.size as usize) };
    let values = unsafe { slice::from_raw_parts(bucket.value, bucket.size as usize) };
    let mut vb = ValuesBucket::new();
    for i in 0..bucket.size as usize {
        let key_ptr = keys[i];
        let value = &values[i];
        if key_ptr.is_null() {
            continue;
        }
        let key = unsafe { CStr::from_ptr(key_ptr) }.to_str().unwrap_or("").to_string();
        let obj = value_type_to_value_object(value);
        vb.insert(key, obj);
    }
    Ok(vb)
}


// -----------------------------------------------------------------------------
// Helper: parse CStoreConfig into RdbStoreConfig
// -----------------------------------------------------------------------------
unsafe fn config_from_c(cfg: &CStoreConfig) -> RdbResult<RdbStoreConfig> {
    if cfg.name.is_null() {
        return Err(Error::param_error("name is null"));
    }
    let name = CStr::from_ptr(cfg.name).to_str().unwrap_or("");
    if name.is_empty() {
        return Err(Error::param_error("name is empty"));
    }
    let sec_level = match SecurityLevel::from_u32(cfg.security_level as u32) {
        Ok(lvl) => lvl,
        Err(e) => return Err(e),
    };
    let data_group_id = if cfg.data_group_id.is_null() {
        String::new()
    } else {
        CStr::from_ptr(cfg.data_group_id).to_str().unwrap_or("").to_string()
    };
    let custom_dir = if cfg.custom_dir.is_null() {
        String::new()
    } else {
        CStr::from_ptr(cfg.custom_dir).to_str().unwrap_or("").to_string()
    };
    let mut config = RdbStoreConfig::new(name, sec_level);
    config.encrypt_key = if cfg.encrypt { vec![1u8, 2, 3] } else { vec![] }; // dummy key if encrypt
    config.data_group_id = data_group_id;
    config.custom_dir = custom_dir;
    config.is_searchable = cfg.is_searchable;
    config.auto_clean_dirty_data = cfg.auto_clean_dirty_data;
    config.base_dir = "/data/storage/el2/database".to_string(); // default OHOS base
    // path resolution (simplified, caller may set path externally)
    Ok(config)
}

// -----------------------------------------------------------------------------
// extern "C" store functions
// -----------------------------------------------------------------------------

/// FfiOHOSRelationalStoreGetRdbStore
/// C++ signature: int64_t FfiOHOSRelationalStoreGetRdbStore(Context* context, StoreConfig config, int32_t* errCode);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreGetRdbStore(
    context: *const std::ffi::c_void,
    config: CStoreConfig,
    err_code: *mut i32,
) -> i64 {
    if context.is_null() {
        // context is required, but we allow null for compatibility? The C++ implementation may handle null.
        // For now, if context null, treat as error.
        return set_error_and_ret_i64(err_code, OH_Rdb_ErrCode::InvalidArgs);
    }
    if err_code.is_null() {
        return -1;
    }
    let config = unsafe { config_from_c(&config) };
    let config = match config {
        Ok(c) => c,
        Err(e) => return set_error_and_ret_i64(err_code, e.code),
    };
    match RdbStore::open(config) {
        Ok(store) => {
            let id = alloc_handle(store);
            unsafe { *err_code = 0; }
            id
        }
        Err(e) => set_error_and_ret_i64(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreDeleteRdbStore
/// C++ signature: void FfiOHOSRelationalStoreDeleteRdbStore(Context* context, const char* name, int32_t* errCode);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreDeleteRdbStore(
    context: *const std::ffi::c_void,
    name: *const c_char,
    err_code: *mut i32,
) {
    if context.is_null() {
        set_error_and_ret(err_code, OH_Rdb_ErrCode::InvalidArgs);
        return;
    }
    if err_code.is_null() {
        return;
    }
    if name.is_null() {
        unsafe { *err_code = OH_Rdb_ErrCode::InvalidArgs as i32; }
        return;
    }
    let name_str = unsafe { CStr::from_ptr(name) }.to_str().unwrap_or("");
    if name_str.is_empty() {
        unsafe { *err_code = OH_Rdb_ErrCode::InvalidArgs as i32; }
        return;
    }
    let base_dir = "/data/storage/el2/database";
    match RdbStore::delete_by_name(name_str, base_dir, SecurityLevel::S2) {
        Ok(_) => unsafe { *err_code = 0; },
        Err(e) => unsafe { *err_code = e.code as i32; },
    }
}

/// FfiOHOSRelationalStoreClose
/// Closes a store handle and releases resources.
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreClose(
    handle: i64,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    if handle == 0 {
        return set_error_and_ret(err_code, OH_Rdb_ErrCode::InvalidArgs);
    }
    match get_store(handle) {
        Ok(store) => {
            let mut store_lock = store.lock().unwrap();
            if let Err(e) = store_lock.close() {
                // close failed but still release handle (best-effort)
                release_handle(handle);
                return set_error_and_ret(err_code, e.code);
            }
            release_handle(handle);
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => {
            // invalid handle
            set_error_and_ret(err_code, e.code)
        }
    }
}

/// FfiOHOSRelationalStoreDeleteRdbStoreConfig
/// C++ signature: void FfiOHOSRelationalStoreDeleteRdbStoreConfig(Context* context, StoreConfig config, int32_t* errCode);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreDeleteRdbStoreConfig(
    context: *const std::ffi::c_void,
    config: CStoreConfig,
    err_code: *mut i32,
) {
    if context.is_null() {
        set_error_and_ret(err_code, OH_Rdb_ErrCode::InvalidArgs);
        return;
    }
    if err_code.is_null() {
        return;
    }
    let config = unsafe { config_from_c(&config) };
    let config = match config {
        Ok(c) => c,
        Err(e) => {
            unsafe { *err_code = e.code as i32; }
            return;
        }
    };
    match RdbStore::delete_store(&config) {
        Ok(_) => unsafe { *err_code = 0; },
        Err(e) => unsafe { *err_code = e.code as i32; },
    }
}

/// FfiOHOSRelationalStoreInsert
/// C++ signature: int64_t FfiOHOSRelationalStoreInsert(int64_t id, const char *table, ValuesBucket valuesBucket, int32_t conflict, int32_t *errCode);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreInsert(
    handle: i64,
    table: *const c_char,
    values_bucket: CValuesBucket,
    conflict: i32,
    err_code: *mut i32,
) -> i64 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret_i64(err_code, e.code),
    };
    let table_str = if table.is_null() { "" } else {
        unsafe { CStr::from_ptr(table) }.to_str().unwrap_or("")
    };
    let resolution = match conflict {
        0 => ConflictResolution::OnConflictNone,
        1 => ConflictResolution::OnConflictRollback,
        2 => ConflictResolution::OnConflictAbort,
        3 => ConflictResolution::OnConflictFail,
        4 => ConflictResolution::OnConflictIgnore,
        5 => ConflictResolution::OnConflictReplace,
        _ => return set_error_and_ret_i64(err_code, OH_Rdb_ErrCode::InvalidArgs),
    };
    let bucket = match convert_c_values_bucket(&values_bucket) {
        Ok(b) => b,
        Err(e) => return set_error_and_ret_i64(err_code, e.code),
    };
    let locked = store.lock().unwrap();
    match locked.insert(table_str, &bucket, resolution) {
        Ok(rowid) => {
            unsafe { *err_code = 0; }
            rowid
        }
        Err(e) => set_error_and_ret_i64(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreUpdate
/// C++ signature: int64_t FfiOHOSRelationalStoreUpdate(int64_t id, ValuesBucket valuesBucket, int64_t predicatesId, NativeRdb::ConflictResolution conflictResolution, int32_t *errCode);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreUpdate(
    handle: i64,
    values_bucket: CValuesBucket,
    predicates_id: i64,
    conflict: i32,
    err_code: *mut i32,
) -> i64 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret_i64(err_code, e.code),
    };
    let resolution = match conflict {
        0 => ConflictResolution::OnConflictNone,
        1 => ConflictResolution::OnConflictRollback,
        2 => ConflictResolution::OnConflictAbort,
        3 => ConflictResolution::OnConflictFail,
        4 => ConflictResolution::OnConflictIgnore,
        5 => ConflictResolution::OnConflictReplace,
        _ => return set_error_and_ret_i64(err_code, OH_Rdb_ErrCode::InvalidArgs),
    };
    let bucket = match convert_c_values_bucket(&values_bucket) {
        Ok(b) => b,
        Err(e) => return set_error_and_ret_i64(err_code, e.code),
    };
    let predicates_arc = match get_predicates_handle(predicates_id) {
        Some(arc) => arc,
        None => return set_error_and_ret_i64(err_code, OH_Rdb_ErrCode::InvalidArgs),
    };
    let predicates = predicates_arc.lock().unwrap().clone();
    let locked = store.lock().unwrap();
    match locked.update(Some(&predicates), &bucket, resolution) {
        Ok(affected) => {
            unsafe { *err_code = 0; }
            affected as i64
        }
        Err(e) => set_error_and_ret_i64(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreDelete (predicates-based)
/// C++ signature: int64_t FfiOHOSRelationalStoreDelete(int64_t id, int64_t predicatesId, int32_t *errCode);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreDelete(
    handle: i64,
    predicates_id: i64,
    err_code: *mut i32,
) -> i64 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret_i64(err_code, e.code),
    };
    let predicates_arc = match get_predicates_handle(predicates_id) {
        Some(arc) => arc,
        None => return set_error_and_ret_i64(err_code, OH_Rdb_ErrCode::InvalidArgs),
    };
    let predicates = predicates_arc.lock().unwrap().clone();
    let locked = store.lock().unwrap();
    match locked.delete(Some(&predicates), ConflictResolution::OnConflictNone) {
        Ok(affected) => {
            unsafe { *err_code = 0; }
            affected as i64
        }
        Err(e) => set_error_and_ret_i64(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreQuery
/// C++ signature: int64_t FfiOHOSRelationalStoreQuery(int64_t id, int64_t predicatesId, char **columns, int64_t columnsSize, int32_t *errCode);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreQuery(
    handle: i64,
    predicates_id: i64,
    columns: *const *const c_char,
    columns_size: i64,
    err_code: *mut i32,
) -> i64 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret_i64(err_code, e.code),
    };
    let predicates_arc = match get_predicates_handle(predicates_id) {
        Some(arc) => arc,
        None => return set_error_and_ret_i64(err_code, OH_Rdb_ErrCode::InvalidArgs),
    };
    let predicates = predicates_arc.lock().unwrap().clone();
    let mut cols = Vec::new();
    if !columns.is_null() && columns_size > 0 {
        for i in 0..columns_size as isize {
            let col_ptr = unsafe { *columns.offset(i) };
            if col_ptr.is_null() {
                continue;
            }
            let col = unsafe { CStr::from_ptr(col_ptr) }.to_str().unwrap_or("");
            cols.push(col.to_string());
        }
    }
    let col_refs: Vec<&str> = cols.iter().map(|s| s.as_str()).collect();
    let locked = store.lock().unwrap();
    match locked.query(&predicates, &col_refs) {
        Ok(rs) => {
            unsafe { *err_code = 0; }
            crate::cj_ffi::result_set::create_result_set_handle(rs)
        }
        Err(e) => set_error_and_ret_i64(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreBackUp
/// C++ signature: int32_t FfiOHOSRelationalStoreBackUp(int64_t id, const char *destName);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreBackUp(
    handle: i64,
    dest: *const c_char,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let dest_str = if dest.is_null() { "" } else {
        unsafe { CStr::from_ptr(dest) }.to_str().unwrap_or("")
    };
    let locked = store.lock().unwrap();
    match locked.backup(dest_str) {
        Ok(_) => {
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => set_error_and_ret(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreReStore
/// C++ signature: int32_t FfiOHOSRelationalStoreReStore(int64_t id, const char *srcName);
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreReStore(
    handle: i64,
    src: *const c_char,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let src_str = if src.is_null() { "" } else {
        unsafe { CStr::from_ptr(src) }.to_str().unwrap_or("")
    };
    let locked = store.lock().unwrap();
    match locked.restore(src_str) {
        Ok(_) => {
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => set_error_and_ret(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreBeginTransaction
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreBeginTransaction(
    handle: i64,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let mut locked = store.lock().unwrap();
    if locked.active_transaction {
        return set_error_and_ret(err_code, OH_Rdb_ErrCode::DatabaseBusy);
    }
    match locked.inner.begin_transaction() {
        Ok(_) => {
            locked.active_transaction = true;
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => set_error_and_ret(err_code, e.code),
    }
}

/// FfiOHOSRelationalStoreCommit
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreCommit(
    handle: i64,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let mut locked = store.lock().unwrap();
    if !locked.active_transaction {
        return set_error_and_ret(err_code, OH_Rdb_ErrCode::InvalidArgs);
    }
    match locked.inner.commit_transaction() {
        Ok(_) => {
            locked.finish_transaction();
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => {
            let _ = locked.inner.rollback_transaction();
            locked.finish_transaction();
            set_error_and_ret(err_code, e.code)
        }
    }
}

/// FfiOHOSRelationalStoreRollBack
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreRollBack(
    handle: i64,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let mut locked = store.lock().unwrap();
    if !locked.active_transaction {
        return set_error_and_ret(err_code, OH_Rdb_ErrCode::InvalidArgs);
    }
    match locked.inner.rollback_transaction() {
        Ok(_) => {
            locked.finish_transaction();
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => {
            locked.finish_transaction();
            set_error_and_ret(err_code, e.code)
        }
    }
}

/// Stubs for other functions
#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreExecuteSql(
    _handle: i64,
    _sql: *const c_char,
    err_code: *mut i32,
) {
    if !err_code.is_null() {
        unsafe { *err_code = OH_Rdb_ErrCode::NotSupported as i32; }
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreSetDistributedTables(
    _handle: i64,
    _tables: *const *const c_char,
    _tables_size: i64,
    err_code: *mut i32,
) -> i32 {
    set_error_and_ret(err_code, OH_Rdb_ErrCode::NotSupported)
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreAttach(
    _handle: i64,
    _config_path: *const c_char,
    _alias: *const c_char,
    _wait_time: i64,
    err_code: *mut i32,
) -> i32 {
    set_error_and_ret(err_code, OH_Rdb_ErrCode::NotSupported)
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreDetach(
    _handle: i64,
    _alias: *const c_char,
    _wait_time: i64,
    err_code: *mut i32,
) -> i32 {
    set_error_and_ret(err_code, OH_Rdb_ErrCode::NotSupported)
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreSync(
    _handle: i64,
    _mode: i32,
    _predicates_id: i64,
    err_code: *mut i32,
) -> *mut c_char {
    set_error_and_return_null(err_code, OH_Rdb_ErrCode::NotSupported)
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreGetVersion(
    handle: i64,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let locked = store.lock().unwrap();
    match locked.get_version() {
        Ok(ver) => {
            unsafe { *err_code = 0; }
            ver
        }
        Err(e) => set_error_and_ret(err_code, e.code),
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreSetVersion(
    handle: i64,
    version: i32,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let mut locked = store.lock().unwrap();
    match locked.set_version(version) {
        Ok(_) => {
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => set_error_and_ret(err_code, e.code),
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreConfigLocale(
    handle: i64,
    locale: *const c_char,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let locale_str = if locale.is_null() { "" } else {
        unsafe { CStr::from_ptr(locale) }.to_str().unwrap_or("")
    };
    let locked = store.lock().unwrap();
    match locked.config_locale(locale_str) {
        Ok(_) => {
            unsafe { *err_code = 0; }
            0
        }
        Err(e) => set_error_and_ret(err_code, e.code),
    }
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreRekey(
    handle: i64,
    _crypto_param: *const std::ffi::c_void,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    // Rekey not implemented
    set_error_and_ret(err_code, OH_Rdb_ErrCode::NotSupported)
}

#[no_mangle]
pub extern "C" fn FfiOHOSRelationalStoreIsSystemAppCalled(
    handle: i64,
    err_code: *mut i32,
) -> i32 {
    if err_code.is_null() {
        return -1;
    }
    let store = match get_store(handle) {
        Ok(s) => s,
        Err(e) => return set_error_and_ret(err_code, e.code),
    };
    let locked = store.lock().unwrap();
    let result = locked.is_system_app_called() as i32;
    unsafe { *err_code = 0; }
    result
}
