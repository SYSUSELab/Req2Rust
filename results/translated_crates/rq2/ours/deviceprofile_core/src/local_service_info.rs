pub use crate::*;

// 通过 RDB 单表管理本地服务信息，实现按 (bundleName, pinExchangeType) 的唯一 CRUD 操作。

use crate::ProfileError;
use crate::PermissionManager;

use crate::IRdbAdapter;
use std::sync::Arc;
use std::sync::Mutex;


// unit_id: unit.rust.local.service.info.adapter_struct
// description: 定义专用的 RDB 适配器结构体，封装底层 RDB 数据库连接。用于 LocalServiceInfoManager 访问本地服务信息数据库。
// requirements_refs: requirements://core/files/src_persistenceadapter_rdbadapter_local_service_info_rdb_adapter_cpp
// BEGIN GENERATED BODY unit.rust.local.service.info.adapter_struct
pub(crate) struct LocalServiceInfoRdbAdapter {
    store: Option<*mut std::ffi::c_void>,
}
// END GENERATED BODY unit.rust.local.service.info.adapter_struct

unsafe impl Send for LocalServiceInfoRdbAdapter {}
unsafe impl Sync for LocalServiceInfoRdbAdapter {}

// unit_id: unit.rust.local.service.info.adapter_impl
// description: 实现适配器的全部数据库操作：打开数据库（含重试和恢复）、建表/建索引、以及 IRdbAdapter trait 要求的 insert/delete/update/query 方法。所有操作必须正确传播 ProfileError，并在数据库损坏时尝试恢复。
// requirements_refs: requirements://core/files/src_persistenceadapter_rdbadapter_local_service_info_rdb_adapter_cpp
// BEGIN GENERATED BODY unit.rust.local.service.info.adapter_impl
const DB_PATH: &str = "/data/service/el1/public/database/distributed_device_profile_service/local_service_info_store.db";
const CREATE_TABLE_SQL: &str = "CREATE TABLE IF NOT EXISTS local_service_info (bundleName TEXT, authBoxType INTEGER, authType INTEGER, pinExchangeType INTEGER, pinCode TEXT, description TEXT, extraInfo TEXT)";
const CREATE_INDEX_SQL: &str = "CREATE UNIQUE INDEX IF NOT EXISTS unique_local_service_info ON local_service_info (bundleName, pinExchangeType)";
const RDB_INIT_MAX_TIMES: u32 = 5;
const RDB_INIT_INTERVAL_MS: u64 = 100;

type NativeRdbStore = std::ffi::c_void;
type NativeRdbResultSet = std::ffi::c_void;

extern "C" {
    fn LocalServiceInfo_RDB_Open(path: *const std::os::raw::c_char) -> *mut NativeRdbStore;
    fn LocalServiceInfo_RDB_ExecuteSql(store: *mut NativeRdbStore, sql: *const std::os::raw::c_char) -> i32;
    fn LocalServiceInfo_RDB_Insert(store: *mut NativeRdbStore, table: *const std::os::raw::c_char, values_str: *const std::os::raw::c_char) -> i64;
    fn LocalServiceInfo_RDB_Delete(store: *mut NativeRdbStore, table: *const std::os::raw::c_char, where_clause: *const std::os::raw::c_char, args_str: *const std::os::raw::c_char) -> i32;
    fn LocalServiceInfo_RDB_Update(store: *mut NativeRdbStore, table: *const std::os::raw::c_char, values_str: *const std::os::raw::c_char, where_clause: *const std::os::raw::c_char, args_str: *const std::os::raw::c_char) -> i32;
    fn LocalServiceInfo_RDB_Query(store: *mut NativeRdbStore, sql: *const std::os::raw::c_char, args_str: *const std::os::raw::c_char) -> *mut NativeRdbResultSet;
    fn LocalServiceInfo_ResultSet_Next(rs: *mut NativeRdbResultSet) -> i32;
    fn LocalServiceInfo_ResultSet_ColumnCount(rs: *mut NativeRdbResultSet) -> i32;
    fn LocalServiceInfo_ResultSet_ColumnName(rs: *mut NativeRdbResultSet, index: i32, buffer: *mut u8, buffer_size: *mut i32) -> i32;
    fn LocalServiceInfo_ResultSet_GetString(rs: *mut NativeRdbResultSet, index: i32, buffer: *mut u8, buffer_size: *mut i32) -> i32;
    fn LocalServiceInfo_ResultSet_Close(rs: *mut NativeRdbResultSet);
    fn LocalServiceInfo_RDB_IsCorrupted(store: *mut NativeRdbStore) -> i32;
    fn LocalServiceInfo_RDB_Restore(store: *mut NativeRdbStore) -> i32;
}

impl LocalServiceInfoRdbAdapter {
    pub fn new() -> Self {
        LocalServiceInfoRdbAdapter { store: None }
    }


    fn restore(&self) -> Result<(), crate::ProfileError> {
        let store = self.store.ok_or(crate::ProfileError::RdbDatabaseRestoreFail)?;
        let ret = unsafe { LocalServiceInfo_RDB_Restore(store) };
        if ret == 0 {
            Ok(())
        } else {
            Err(crate::ProfileError::RdbDatabaseRestoreFail)
        }
    }
}

pub struct LocalServiceInfoManager {
    pub rdb_adapter: Mutex<Option<Arc<dyn IRdbAdapter>>>,
}

impl LocalServiceInfoManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<LocalServiceInfoManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| LocalServiceInfoManager {
            rdb_adapter: Mutex::new(None),
        })
    }
}

impl crate::IRdbAdapter for LocalServiceInfoRdbAdapter {
    fn create_table(&self, sql: &str) -> Result<(), crate::ProfileError> {
        let store = self.store.ok_or(crate::ProfileError::RdbInitFail)?;
        let c_sql = std::ffi::CString::new(sql).map_err(|_| crate::ProfileError::RdbInitFail)?;
        let mut ret = unsafe { LocalServiceInfo_RDB_ExecuteSql(store, c_sql.as_ptr()) };
        if ret != 0 {
            if unsafe { LocalServiceInfo_RDB_IsCorrupted(store) } != 0 {
                unsafe { let _ = LocalServiceInfo_RDB_Restore(store); }
                ret = unsafe { LocalServiceInfo_RDB_ExecuteSql(store, c_sql.as_ptr()) };
            }
        }
        if ret != 0 {
            Err(crate::ProfileError::RdbInitFail)
        } else {
            Ok(())
        }
    }

    fn create_index(&self, sql: &str) -> Result<(), crate::ProfileError> {
        self.create_table(sql)
    }

    fn init(&mut self) -> Result<(), crate::ProfileError> {
        let c_path = std::ffi::CString::new(DB_PATH).map_err(|_| crate::ProfileError::RdbInitFail)?;
        for _ in 0..RDB_INIT_MAX_TIMES {
            let store = unsafe { LocalServiceInfo_RDB_Open(c_path.as_ptr()) };
            if !store.is_null() {
                self.store = Some(store);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(RDB_INIT_INTERVAL_MS));
        }
        if self.store.is_none() {
            return Err(crate::ProfileError::RdbInitFail);
        }
        Ok(())
    }

    fn uninit(&mut self) {
        self.store = None;
    }

    fn insert(&self, table: &str, values: &std::collections::HashMap<String, String>) -> Result<i64, crate::ProfileError> {
        let store = self.store.ok_or(crate::ProfileError::RdbPutFail)?;
        let table_c = std::ffi::CString::new(table).map_err(|_| crate::ProfileError::RdbPutFail)?;
        let values_str = hashmap_to_kv_string(values);
        let values_c = std::ffi::CString::new(values_str).map_err(|_| crate::ProfileError::RdbPutFail)?;
        let mut rowid = unsafe { LocalServiceInfo_RDB_Insert(store, table_c.as_ptr(), values_c.as_ptr()) };
        if rowid < 0 {
            if unsafe { LocalServiceInfo_RDB_IsCorrupted(store) } != 0 {
                unsafe { let _ = LocalServiceInfo_RDB_Restore(store); }
                rowid = unsafe { LocalServiceInfo_RDB_Insert(store, table_c.as_ptr(), values_c.as_ptr()) };
            }
        }
        if rowid < 0 {
            Err(crate::ProfileError::RdbPutFail)
        } else {
            Ok(rowid)
        }
    }

    fn delete(&self, table: &str, where_clause: &str, args: &[String]) -> Result<(), crate::ProfileError> {
        let store = self.store.ok_or(crate::ProfileError::RdbDeleteFail)?;
        let table_c = std::ffi::CString::new(table).map_err(|_| crate::ProfileError::RdbDeleteFail)?;
        let where_c = std::ffi::CString::new(where_clause).map_err(|_| crate::ProfileError::RdbDeleteFail)?;
        let args_str = slice_to_string(args);
        let args_c = std::ffi::CString::new(args_str).map_err(|_| crate::ProfileError::RdbDeleteFail)?;
        let mut ret = unsafe { LocalServiceInfo_RDB_Delete(store, table_c.as_ptr(), where_c.as_ptr(), args_c.as_ptr()) };
        if ret != 0 {
            if unsafe { LocalServiceInfo_RDB_IsCorrupted(store) } != 0 {
                unsafe { let _ = LocalServiceInfo_RDB_Restore(store); }
                ret = unsafe { LocalServiceInfo_RDB_Delete(store, table_c.as_ptr(), where_c.as_ptr(), args_c.as_ptr()) };
            }
        }
        if ret != 0 {
            Err(crate::ProfileError::RdbDeleteFail)
        } else {
            Ok(())
        }
    }

    fn update(&self, table: &str, values: &std::collections::HashMap<String, String>, where_clause: &str, args: &[String]) -> Result<(), crate::ProfileError> {
        let store = self.store.ok_or(crate::ProfileError::RdbUpdateFail)?;
        let table_c = std::ffi::CString::new(table).map_err(|_| crate::ProfileError::RdbUpdateFail)?;
        let values_str = hashmap_to_kv_string(values);
        let values_c = std::ffi::CString::new(values_str).map_err(|_| crate::ProfileError::RdbUpdateFail)?;
        let where_c = std::ffi::CString::new(where_clause).map_err(|_| crate::ProfileError::RdbUpdateFail)?;
        let args_str = slice_to_string(args);
        let args_c = std::ffi::CString::new(args_str).map_err(|_| crate::ProfileError::RdbUpdateFail)?;
        let mut ret = unsafe { LocalServiceInfo_RDB_Update(store, table_c.as_ptr(), values_c.as_ptr(), where_c.as_ptr(), args_c.as_ptr()) };
        if ret != 0 {
            if unsafe { LocalServiceInfo_RDB_IsCorrupted(store) } != 0 {
                unsafe { let _ = LocalServiceInfo_RDB_Restore(store); }
                ret = unsafe { LocalServiceInfo_RDB_Update(store, table_c.as_ptr(), values_c.as_ptr(), where_c.as_ptr(), args_c.as_ptr()) };
            }
        }
        if ret != 0 {
            Err(crate::ProfileError::RdbUpdateFail)
        } else {
            Ok(())
        }
    }

    fn query(&self, sql: &str, args: &[String]) -> Result<Vec<std::collections::HashMap<String, String>>, crate::ProfileError> {
        let store = self.store.ok_or(crate::ProfileError::RdbQueryFail)?;
        let sql_c = std::ffi::CString::new(sql).map_err(|_| crate::ProfileError::RdbQueryFail)?;
        let args_str = slice_to_string(args);
        let args_c = std::ffi::CString::new(args_str).map_err(|_| crate::ProfileError::RdbQueryFail)?;
        let rs = unsafe { LocalServiceInfo_RDB_Query(store, sql_c.as_ptr(), args_c.as_ptr()) };
        if rs.is_null() {
            return Err(crate::ProfileError::RdbQueryFail);
        }
        let col_count = unsafe { LocalServiceInfo_ResultSet_ColumnCount(rs) };
        if col_count < 0 {
            unsafe { LocalServiceInfo_ResultSet_Close(rs); }
            return Err(crate::ProfileError::RdbQueryFail);
        }
        let mut col_names = Vec::new();
        for i in 0..col_count {
            let mut buf: [u8; 256] = [0u8; 256];
            let mut size = buf.len() as i32;
            let ret = unsafe { LocalServiceInfo_ResultSet_ColumnName(rs, i, buf.as_mut_ptr(), &mut size) };
            if ret != 0 {
                unsafe { LocalServiceInfo_ResultSet_Close(rs); }
                return Err(crate::ProfileError::RdbQueryFail);
            }
            let col_name = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char) }.to_string_lossy().into_owned();
            col_names.push(col_name);
        }
        let mut rows = Vec::new();
        while unsafe { LocalServiceInfo_ResultSet_Next(rs) } == 0 {
            let mut row = std::collections::HashMap::new();
            for i in 0..col_count {
                let mut buf: [u8; 4096] = [0u8; 4096];
                let mut size = buf.len() as i32;
                let ret = unsafe { LocalServiceInfo_ResultSet_GetString(rs, i, buf.as_mut_ptr(), &mut size) };
                if ret != 0 {
                    unsafe { LocalServiceInfo_ResultSet_Close(rs); }
                    return Err(crate::ProfileError::RdbQueryFail);
                }
                let value = if size > 0 {
                    unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char) }.to_string_lossy().into_owned()
                } else {
                    String::new()
                };
                row.insert(col_names[i as usize].clone(), value);
            }
            rows.push(row);
        }
        unsafe { LocalServiceInfo_ResultSet_Close(rs); }
        Ok(rows)
    }
}

fn hashmap_to_kv_string(map: &std::collections::HashMap<String, String>) -> String {
    let mut s = String::new();
    for (k, v) in map {
        s.push_str(&format!("{}={}&", k, v));
    }
    if !s.is_empty() {
        s.pop();
    }
    s
}

fn slice_to_string(slice: &[String]) -> String {
    slice.join(",")
}
// END GENERATED BODY unit.rust.local.service.info.adapter_impl

// unit_id: unit.rust.local.service.info.manager_struct
// description: 定义本地服务信息管理器的 Rust 结构体，持有 RDB 适配器的线程安全引用。管理器单例按需创建，并在首次 init 时初始化适配器和数据库模式。字段与全局共享模型一致。
// requirements_refs: requirements://core/files/src_localserviceinfomanager_local_service_info_manager_cpp, requirements://core/files/include_localserviceinfomanager_local_service_info_manager_h
// BEGIN GENERATED BODY unit.rust.local.service.info.manager_struct


// unit_id: unit.rust.local.service.info.instance
// description: 返回全局唯一的 LocalServiceInfoManager 单例引用。若实例尚未创建，则使用默认适配器（None）初始化，后续 init 方法负责填充适配器。线程安全。
// requirements_refs: requirements://core/files/src_localserviceinfomanager_local_service_info_manager_cpp, requirements://core/files/include_localserviceinfomanager_local_service_info_manager_h
// BEGIN GENERATED BODY unit.rust.local.service.info.instance
pub fn instance() -> &'static LocalServiceInfoManager {
    static INSTANCE: std::sync::OnceLock<LocalServiceInfoManager> = std::sync::OnceLock::new();
    INSTANCE.get_or_init(|| LocalServiceInfoManager {
        rdb_adapter: Mutex::new(None),
    })
}
// END GENERATED BODY unit.rust.local.service.info.instance

// unit_id: unit.rust.local.service.info.validate_params
// description: 内部辅助函数，校验 (bundleName, pinExchangeType) 参数有效性：bundleName 不能为空字符串，pinExchangeType 不能为 0。若无效返回 InvalidParams。
// BEGIN GENERATED BODY unit.rust.local.service.info.validate_params
fn validate_bundle_and_pin(bundle_name: &str, pin_exchange_type: i32) -> Result<(), ProfileError> {
    if bundle_name.is_empty() {
        Err(ProfileError::InvalidParams)
    } else if pin_exchange_type == 0 {
        Err(ProfileError::InvalidParams)
    } else {
        Ok(())
    }
}
// END GENERATED BODY unit.rust.local.service.info.validate_params

// unit_id: unit.rust.local.service.info.init
// description: 初始化本地服务信息管理器：创建并初始化 RDB 适配器，执行建表 SQL 和创建唯一索引。幂等设计，重复调用安全（SQL 使用 IF NOT EXISTS）。失败时返回相应 ProfileError（如 RdbInitFail）。
// calls: unit.rust.local.service.info.adapter_impl
// requirements_refs: requirements://core/files/src_localserviceinfomanager_local_service_info_manager_cpp, requirements://core/files/include_localserviceinfomanager_local_service_info_manager_h
// BEGIN GENERATED BODY unit.rust.local.service.info.init
impl LocalServiceInfoManager {
    pub fn init(&self) -> Result<(), crate::ProfileError> {
        let mut guard = self.rdb_adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        if guard.is_none() {
            let mut adapter = LocalServiceInfoRdbAdapter::new();
            adapter.init()?;
            adapter.create_table(
                "CREATE TABLE IF NOT EXISTS local_service_info (bundleName TEXT, authBoxType INTEGER, authType INTEGER, pinExchangeType INTEGER, pinCode TEXT, description TEXT, extraInfo TEXT)"
            )?;
            adapter.create_index(
                "CREATE UNIQUE INDEX IF NOT EXISTS unique_local_service_info ON local_service_info (bundleName, pinExchangeType)"
            )?;
            let adapter_arc: std::sync::Arc<dyn IRdbAdapter> = std::sync::Arc::new(adapter);
            *guard = Some(adapter_arc);
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.local.service.info.init

// unit_id: unit.rust.local.service.info.get
// description: 根据复合键 (bundleName, pinExchangeType) 查询单条本地服务信息。校验参数后执行参数化查询，若未找到返回 DpNotFindData，若查询失败返回 RdbQueryFail。
// calls: unit.rust.local.service.info.validate_params, unit.rust.local.service.info.adapter_impl
// requirements_refs: requirements://core/files/src_localserviceinfomanager_local_service_info_manager_cpp, requirements://core/files/include_localserviceinfomanager_local_service_info_manager_h
// BEGIN GENERATED BODY unit.rust.local.service.info.get
impl LocalServiceInfoManager {
    pub fn get_local_service_info_by_bundle_and_pin_type(&self, bundle_name: &str, pin_exchange_type: i32) -> Result<crate::LocalServiceInfo, crate::ProfileError> {
        validate_bundle_and_pin(bundle_name, pin_exchange_type)?;

        let sql = "SELECT * FROM local_service_info WHERE bundleName = ? AND pinExchangeType = ?".to_string();
        let args = vec![bundle_name.to_string(), pin_exchange_type.to_string()];

        let adapter_guard = self.rdb_adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        let adapter = adapter_guard.as_ref().ok_or(crate::ProfileError::RdbInitFail)?;

        let rows = adapter.query(&sql, &args)?;
        if rows.is_empty() {
            return Err(crate::ProfileError::DpNotFindData);
        }
        let row = &rows[0];

        let bundle_name_val = row.get("bundleName").ok_or(crate::ProfileError::InternalError)?.clone();
        let auth_box_type_str = row.get("authBoxType").ok_or(crate::ProfileError::InternalError)?;
        let auth_box_type: i32 = auth_box_type_str.parse().map_err(|_| crate::ProfileError::InternalError)?;
        let auth_type_str = row.get("authType").ok_or(crate::ProfileError::InternalError)?;
        let auth_type: i32 = auth_type_str.parse().map_err(|_| crate::ProfileError::InternalError)?;
        let pin_exchange_type_str = row.get("pinExchangeType").ok_or(crate::ProfileError::InternalError)?;
        let pin_exchange_type_db: i32 = pin_exchange_type_str.parse().map_err(|_| crate::ProfileError::InternalError)?;
        let pin_code = row.get("pinCode").ok_or(crate::ProfileError::InternalError)?.clone();
        let description = row.get("description").ok_or(crate::ProfileError::InternalError)?.clone();
        let extra_info = row.get("extraInfo").ok_or(crate::ProfileError::InternalError)?.clone();

        Ok(crate::LocalServiceInfo {
            bundle_name: bundle_name_val,
            auth_box_type,
            auth_type,
            pin_exchange_type: pin_exchange_type_db,
            pin_code,
            description,
            extra_info,
        })
    }
}
// END GENERATED BODY unit.rust.local.service.info.get

// unit_id: unit.rust.local.service.info.put
// description: 插入本地服务信息。先校验输入，再检查是否已存在相同 (bundleName, pinExchangeType) 的记录；若存在返回 DpDataExists，否则插入新记录。
// calls: unit.rust.local.service.info.validate_params, unit.rust.local.service.info.get, unit.rust.local.service.info.adapter_impl
// requirements_refs: requirements://core/files/src_localserviceinfomanager_local_service_info_manager_cpp, requirements://core/files/include_localserviceinfomanager_local_service_info_manager_h
// BEGIN GENERATED BODY unit.rust.local.service.info.put
impl LocalServiceInfoManager {
    pub fn put_local_service_info(&self, info: &LocalServiceInfo) -> Result<(), ProfileError> {
        validate_bundle_and_pin(&info.bundle_name, info.pin_exchange_type)?;

        let adapter_guard = self.rdb_adapter.lock().map_err(|_| ProfileError::InternalError)?;
        let adapter = adapter_guard.as_ref().ok_or(ProfileError::RdbInitFail)?;

        // Check existence under the same lock to prevent concurrent inserts.
        let sql = "SELECT * FROM local_service_info WHERE bundleName = ? AND pinExchangeType = ?";
        let args: Vec<String> = vec![info.bundle_name.clone(), info.pin_exchange_type.to_string()];
        let rows_result = adapter.query(sql, &args);
        match rows_result {
            Ok(rows) => {
                if !rows.is_empty() {
                    return Err(ProfileError::DpDataExists);
                }
            }
            Err(e) => {
                eprintln!("put_local_service_info existence query error: {:?}, falling through to insert", e);
            }
        }

        let mut values = std::collections::HashMap::new();
        values.insert("bundleName".to_string(), info.bundle_name.clone());
        values.insert("authBoxType".to_string(), info.auth_box_type.to_string());
        values.insert("authType".to_string(), info.auth_type.to_string());
        values.insert("pinExchangeType".to_string(), info.pin_exchange_type.to_string());
        values.insert("pinCode".to_string(), info.pin_code.clone());
        values.insert("description".to_string(), info.description.clone());
        values.insert("extraInfo".to_string(), info.extra_info.clone());

        adapter.insert("local_service_info", &values)
            .map(|_| ())
            .map_err(|_| ProfileError::RdbPutFail)
    }
}
// END GENERATED BODY unit.rust.local.service.info.put

// unit_id: unit.rust.local.service.info.delete
// description: 根据复合键删除本地服务信息。先校验输入，再检查存在性：若不存在则直接返回成功（幂等）；若存在则执行删除。
// calls: unit.rust.local.service.info.validate_params, unit.rust.local.service.info.get, unit.rust.local.service.info.adapter_impl
// requirements_refs: requirements://core/files/src_localserviceinfomanager_local_service_info_manager_cpp, requirements://core/files/include_localserviceinfomanager_local_service_info_manager_h
// BEGIN GENERATED BODY unit.rust.local.service.info.delete
impl LocalServiceInfoManager {
    pub fn delete_local_service_info(&self, bundle_name: &str, pin_exchange_type: i32) -> Result<(), crate::ProfileError> {
        validate_bundle_and_pin(bundle_name, pin_exchange_type)?;
        match self.get_local_service_info_by_bundle_and_pin_type(bundle_name, pin_exchange_type) {
            Ok(_) => {
                let where_clause = "bundleName = ? AND pinExchangeType = ?";
                let args: Vec<String> = vec![bundle_name.to_string(), pin_exchange_type.to_string()];
                let adapter_guard = self.rdb_adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
                let adapter = adapter_guard.as_ref().ok_or(crate::ProfileError::RdbInitFail)?;
                adapter.delete("local_service_info", where_clause, &args).map_err(|_| crate::ProfileError::RdbDeleteFail)?;
                Ok(())
            },
            Err(crate::ProfileError::DpNotFindData) => Ok(()),
            Err(e) => Err(e),
        }
    }
}
// END GENERATED BODY unit.rust.local.service.info.delete

// unit_id: unit.rust.local.service.info.update
// description: 更新本地服务信息中除主键外的其他字段。通过 (bundleName, pinExchangeType) 定位记录，若不存在返回 DpNotFindData，否则更新并返回成功。
// calls: unit.rust.local.service.info.validate_params, unit.rust.local.service.info.get, unit.rust.local.service.info.adapter_impl
// requirements_refs: requirements://core/files/src_localserviceinfomanager_local_service_info_manager_cpp, requirements://core/files/include_localserviceinfomanager_local_service_info_manager_h
// BEGIN GENERATED BODY unit.rust.local.service.info.update
impl LocalServiceInfoManager {
    pub fn update_local_service_info(&self, info: &LocalServiceInfo) -> Result<(), ProfileError> {
        validate_bundle_and_pin(&info.bundle_name, info.pin_exchange_type)?;
        if !PermissionManager::instance().is_caller_trust("UpdateLocalServiceInfo") {
            return Err(ProfileError::PermissionDenied);
        }

        match self.get_local_service_info_by_bundle_and_pin_type(&info.bundle_name, info.pin_exchange_type) {
            Ok(_) => {}
            Err(ProfileError::DpNotFindData) => return Err(ProfileError::DpNotFindData),
            Err(e) => return Err(e),
        }

        let mut new_values = std::collections::HashMap::new();
        new_values.insert("authBoxType".to_string(), info.auth_box_type.to_string());
        new_values.insert("authType".to_string(), info.auth_type.to_string());
        new_values.insert("pinCode".to_string(), info.pin_code.clone());
        new_values.insert("description".to_string(), info.description.clone());
        new_values.insert("extraInfo".to_string(), info.extra_info.clone());

        let where_clause = "bundleName = ? AND pinExchangeType = ?";
        let args = vec![info.bundle_name.clone(), info.pin_exchange_type.to_string()];

        let adapter_guard = self.rdb_adapter.lock().map_err(|_| ProfileError::InternalError)?;
        let adapter = adapter_guard.as_ref().ok_or(ProfileError::RdbInitFail)?;
        adapter.update("local_service_info", &new_values, where_clause, &args)?;

        Ok(())
    }
}
// END GENERATED BODY unit.rust.local.service.info.update
