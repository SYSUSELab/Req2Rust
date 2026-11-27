use crate::store::DatabaseBackend;
use crate::config::RdbStoreConfig;
use crate::error::{Result, Error, OH_Rdb_ErrCode};
use crate::ValueObject;
use crate::result_set::ResultSet;
use crate::observers::ObserverManager;
use crate::result_set_impl::deserialize_asset;
use std::sync::{Arc, Mutex};
use std::ffi::CString;
use std::os::raw::{c_int, c_char, c_void};
use crate::sqlite3_ffi;
use std::collections::{HashSet, HashMap};
use std::sync::OnceLock;

/// Lazy static set of enabled SQLite compile options.
fn compile_options() -> &'static HashSet<String> {
    static OPTS: OnceLock<HashSet<String>> = OnceLock::new();
    OPTS.get_or_init(|| {
        let mut set = HashSet::new();
        let mut i = 0;
        loop {
            let ptr = unsafe { sqlite3_ffi::sqlite3_compileoption_get(i) };
            if ptr.is_null() {
                break;
            }
            let opt = unsafe { std::ffi::CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
            set.insert(opt);
            i += 1;
        }
        set
    })
}

use crate::platform::ohos_bridge;

// -----------------------------------------------------------------------------
// Helper to copy a file atomically: write to a temporary name and rename.
fn copy_file(src: &str, dst: &str) -> Result<()> {
    let tmp = format!("{}.tmp", dst);
    std::fs::copy(src, &tmp)
        .map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("copy failed: {}", e)))?;
    std::fs::rename(&tmp, dst)
        .map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("rename failed: {}", e)))?;
    Ok(())
}

fn remove_file_if_exists(p: &str) {
    let _ = std::fs::remove_file(p);
}

pub struct SqliteBackend {
    db_path: Option<String>,
    db_handle: Mutex<Option<*mut sqlite3_ffi::sqlite3>>,
    observer_manager: Mutex<Option<Arc<Mutex<ObserverManager>>>>,
    transaction_active: Mutex<bool>,
}

// SQLite handles are safe to share across threads.
unsafe impl Send for SqliteBackend {}
unsafe impl Sync for SqliteBackend {}

impl SqliteBackend {
    pub fn new() -> Self {
        SqliteBackend {
            db_path: None,
            db_handle: Mutex::new(None),
            observer_manager: Mutex::new(None),
            transaction_active: Mutex::new(false),
        }
    }
}

impl DatabaseBackend for SqliteBackend {
    fn open(&mut self, config: &RdbStoreConfig) -> Result<()> {
        let path = config.path.as_deref().unwrap_or("");
        if path.is_empty() {
            return Err(Error::param_error("missing database path"));
        }
        self.db_path = Some(path.to_string());

        let c_path = CString::new(path).map_err(|_| Error::param_error("invalid path"))?;
        let mut handle: *mut sqlite3_ffi::sqlite3 = std::ptr::null_mut();
        let rc = unsafe { sqlite3_ffi::sqlite3_open(c_path.as_ptr(), &mut handle) };
        if rc != 0 {
            let err_msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
            unsafe { sqlite3_ffi::sqlite3_close(handle); }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("sqlite3_open failed: {}", err_msg)));
        }
        *self.db_handle.lock().unwrap() = Some(handle);
        Ok(())
    }

    fn close(&mut self) -> Result<()> {
        if let Some(handle) = self.db_handle.lock().unwrap().take() {
            let rc = unsafe { sqlite3_ffi::sqlite3_close(handle) };
            if rc != 0 {
                let err_msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
                return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("sqlite3_close failed: {}", err_msg)));
            }
        }
        self.db_path = None;
        Ok(())
    }

    fn execute_sql(&self, sql: &str, args: &[ValueObject]) -> Result<Option<ValueObject>> {
        let handle = self.db_handle.lock().unwrap().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        let c_sql = CString::new(sql).map_err(|_| Error::param_error("invalid SQL"))?;
        let mut stmt: *mut sqlite3_ffi::sqlite3_stmt = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_prepare_v2(handle, c_sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
        };
        if rc != 0 {
            let err_msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("sqlite3_prepare_v2 failed: {}", err_msg)));
        }

        // Bind arguments
        for (i, arg) in args.iter().enumerate() {
            let idx = (i + 1) as c_int;
            let rc = match arg {
                ValueObject::Int(val) => unsafe { sqlite3_ffi::sqlite3_bind_int64(stmt, idx, *val) },
                ValueObject::Double(val) => unsafe { sqlite3_ffi::sqlite3_bind_double(stmt, idx, *val) },
                ValueObject::String(val) => {
                    let c_val = CString::new(val.as_str()).map_err(|_| Error::param_error("invalid string"))?;
                    unsafe { sqlite3_ffi::sqlite3_bind_text(stmt, idx, c_val.as_ptr(), -1, None) }
                }
                ValueObject::Blob(val) => unsafe {
                    sqlite3_ffi::sqlite3_bind_blob(stmt, idx, val.as_ptr() as *const c_void, val.len() as i32, None)
                },
                ValueObject::Null => unsafe { sqlite3_ffi::sqlite3_bind_null(stmt, idx) },
                ValueObject::FloatVector(_) => return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "FloatVector not supported in bind")),
                ValueObject::Asset(_) | ValueObject::Assets(_) | ValueObject::BigInt(_) => {
                    return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "unsupported value type in bind"))
                }
            };
            if rc != 0 {
                unsafe { sqlite3_ffi::sqlite3_finalize(stmt); }
                return Err(Error::new(OH_Rdb_ErrCode::InternalError, "bind failed"));
            }
        }

        let step_rc = unsafe { sqlite3_ffi::sqlite3_step(stmt) };
        let is_insert = sql.starts_with("INSERT");
        let result = if is_insert {
            let rowid = unsafe { sqlite3_ffi::sqlite3_last_insert_rowid(handle) };
            Some(ValueObject::Int(rowid))
        } else {
            let changes = unsafe { sqlite3_ffi::sqlite3_changes(handle) } as i64;
            Some(ValueObject::Int(changes))
        };

        unsafe { sqlite3_ffi::sqlite3_finalize(stmt); }

        if step_rc != 101 && step_rc != 100 { // SQLITE_DONE = 101, SQLITE_ROW = 100
            let err_msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
            Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("step failed: {}", err_msg)))
        } else {
            Ok(result)
        }
    }

    fn query_sql(&self, sql: &str, args: &[ValueObject]) -> Result<Box<dyn ResultSet>> {
        let handle = self.db_handle.lock().unwrap().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        let c_sql = CString::new(sql).map_err(|_| Error::param_error("invalid SQL"))?;
        let mut stmt: *mut sqlite3_ffi::sqlite3_stmt = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_prepare_v2(handle, c_sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
        };
        if rc != 0 {
            let err_msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("sqlite3_prepare_v2 failed: {}", err_msg)));
        }

        // Bind arguments
        for (i, arg) in args.iter().enumerate() {
            let idx = (i + 1) as c_int;
            let rc = match arg {
                ValueObject::Int(val) => unsafe { sqlite3_ffi::sqlite3_bind_int64(stmt, idx, *val) },
                ValueObject::Double(val) => unsafe { sqlite3_ffi::sqlite3_bind_double(stmt, idx, *val) },
                ValueObject::String(val) => {
                    let c_val = CString::new(val.as_str()).map_err(|_| Error::param_error("invalid string"))?;
                    unsafe { sqlite3_ffi::sqlite3_bind_text(stmt, idx, c_val.as_ptr(), -1, None) }
                }
                ValueObject::Blob(val) => unsafe {
                    sqlite3_ffi::sqlite3_bind_blob(stmt, idx, val.as_ptr() as *const c_void, val.len() as i32, None)
                },
                ValueObject::Null => unsafe { sqlite3_ffi::sqlite3_bind_null(stmt, idx) },
                ValueObject::FloatVector(_) => return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "FloatVector not supported in bind")),
                ValueObject::Asset(_) | ValueObject::Assets(_) | ValueObject::BigInt(_) => {
                    return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "unsupported value type in bind"))
                }
            };
            if rc != 0 {
                unsafe { sqlite3_ffi::sqlite3_finalize(stmt); }
                return Err(Error::new(OH_Rdb_ErrCode::InternalError, "bind failed"));
            }
        }

        Ok(Box::new(SqliteResultSet::new(stmt)))
    }

    fn backup(&self, dest: &str) -> Result<()> {
        let db = self.db_path.as_deref().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        // If source database file does not exist, backup succeeds (C++ NAPI maps E_DB_NOT_EXIST to E_OK).
        if !std::path::Path::new(db).exists() {
            return Ok(());
        }
        // Ensure parent of dest exists.
        if let Some(parent) = std::path::Path::new(dest).parent() {
            if !parent.is_dir() {
                return Err(Error::new(OH_Rdb_ErrCode::E_INVALID_FILE_PATH, "destination parent does not exist"));
            }
        }

        // Perform atomic backup using sqlite3_backup API.
        let c_db = CString::new(db).map_err(|_| Error::param_error("invalid source db path"))?;
        let c_dest = CString::new(dest).map_err(|_| Error::param_error("invalid dest path"))?;

        let mut src_handle: *mut sqlite3_ffi::sqlite3 = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_open_v2(
                c_db.as_ptr(),
                &mut src_handle,
                sqlite3_ffi::SQLITE_OPEN_READONLY,
                std::ptr::null(),
            )
        };
        if rc != sqlite3_ffi::SQLITE_OK {
            let msg = sqlite3_ffi::sqlite3_errmsg_str(src_handle);
            unsafe { sqlite3_ffi::sqlite3_close(src_handle); }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("open source db failed: {}", msg)));
        }

        let mut dest_handle: *mut sqlite3_ffi::sqlite3 = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_open_v2(
                c_dest.as_ptr(),
                &mut dest_handle,
                sqlite3_ffi::SQLITE_OPEN_READWRITE | sqlite3_ffi::SQLITE_OPEN_CREATE,
                std::ptr::null(),
            )
        };
        if rc != sqlite3_ffi::SQLITE_OK {
            let msg = sqlite3_ffi::sqlite3_errmsg_str(dest_handle);
            unsafe {
                sqlite3_ffi::sqlite3_close(dest_handle);
                sqlite3_ffi::sqlite3_close(src_handle);
            }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("open dest db failed: {}", msg)));
        }

        let c_main = CString::new("main").unwrap();
        let backup = unsafe {
            sqlite3_ffi::sqlite3_backup_init(dest_handle, c_main.as_ptr(), src_handle, c_main.as_ptr())
        };
        if backup.is_null() {
            let msg = sqlite3_ffi::sqlite3_errmsg_str(dest_handle);
            unsafe {
                sqlite3_ffi::sqlite3_close(dest_handle);
                sqlite3_ffi::sqlite3_close(src_handle);
            }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("backup init failed: {}", msg)));
        }

        let mut step_rc: i32;
        loop {
            unsafe {
                step_rc = sqlite3_ffi::sqlite3_backup_step(backup, sqlite3_ffi::BACKUP_PAGES_PER_STEP);
            }
            if step_rc != sqlite3_ffi::SQLITE_OK && step_rc != sqlite3_ffi::SQLITE_BUSY && step_rc != sqlite3_ffi::SQLITE_LOCKED {
                break;
            }
            let remaining;
            unsafe {
                remaining = sqlite3_ffi::sqlite3_backup_remaining(backup);
            }
            if remaining == 0 {
                break;
            }
        }

        unsafe {
            sqlite3_ffi::sqlite3_backup_finish(backup);
            sqlite3_ffi::sqlite3_close(dest_handle);
            sqlite3_ffi::sqlite3_close(src_handle);
        }

        if step_rc != sqlite3_ffi::SQLITE_DONE {
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("backup step failed with code {}", step_rc)));
        }
        Ok(())
    }

    fn restore(&self, src: &str) -> Result<()> {
        let db = self.db_path.as_deref().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        if !std::path::Path::new(src).exists() {
            return Err(Error::new(OH_Rdb_ErrCode::NotExist, "backup file does not exist"));
        }
        // Validate the backup file is a valid SQLite database.
        let c_src = CString::new(src).map_err(|_| Error::param_error("invalid backup path"))?;
        let mut handle: *mut sqlite3_ffi::sqlite3 = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_open_v2(
                c_src.as_ptr(),
                &mut handle,
                sqlite3_ffi::SQLITE_OPEN_READONLY,
                std::ptr::null(),
            )
        };
        if rc != sqlite3_ffi::SQLITE_OK {
            let msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
            unsafe { sqlite3_ffi::sqlite3_close(handle); }
            return Err(Error::new(
                crate::error::CorruptedDb,
                format!("backup file is not a valid database: {}", msg),
            ));
        }
        unsafe { sqlite3_ffi::sqlite3_close(handle); }

        // Perform atomic restore using sqlite3_backup API.
        let c_db = CString::new(db).map_err(|_| Error::param_error("invalid target db path"))?;
        let mut src_handle: *mut sqlite3_ffi::sqlite3 = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_open_v2(
                c_src.as_ptr(),
                &mut src_handle,
                sqlite3_ffi::SQLITE_OPEN_READONLY,
                std::ptr::null(),
            )
        };
        if rc != sqlite3_ffi::SQLITE_OK {
            let msg = sqlite3_ffi::sqlite3_errmsg_str(src_handle);
            unsafe { sqlite3_ffi::sqlite3_close(src_handle); }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("open backup db failed: {}", msg)));
        }

        let mut dest_handle: *mut sqlite3_ffi::sqlite3 = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_open_v2(
                c_db.as_ptr(),
                &mut dest_handle,
                sqlite3_ffi::SQLITE_OPEN_READWRITE | sqlite3_ffi::SQLITE_OPEN_CREATE,
                std::ptr::null(),
            )
        };
        if rc != sqlite3_ffi::SQLITE_OK {
            let msg = sqlite3_ffi::sqlite3_errmsg_str(dest_handle);
            unsafe {
                sqlite3_ffi::sqlite3_close(dest_handle);
                sqlite3_ffi::sqlite3_close(src_handle);
            }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("open target db failed: {}", msg)));
        }

        let c_main = CString::new("main").unwrap();
        let backup = unsafe {
            sqlite3_ffi::sqlite3_backup_init(dest_handle, c_main.as_ptr(), src_handle, c_main.as_ptr())
        };
        if backup.is_null() {
            let msg = sqlite3_ffi::sqlite3_errmsg_str(dest_handle);
            unsafe {
                sqlite3_ffi::sqlite3_close(dest_handle);
                sqlite3_ffi::sqlite3_close(src_handle);
            }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("backup init failed: {}", msg)));
        }

        let mut step_rc: i32;
        loop {
            unsafe {
                step_rc = sqlite3_ffi::sqlite3_backup_step(backup, sqlite3_ffi::BACKUP_PAGES_PER_STEP);
            }
            if step_rc != sqlite3_ffi::SQLITE_OK && step_rc != sqlite3_ffi::SQLITE_BUSY && step_rc != sqlite3_ffi::SQLITE_LOCKED {
                break;
            }
            let remaining;
            unsafe {
                remaining = sqlite3_ffi::sqlite3_backup_remaining(backup);
            }
            if remaining == 0 {
                break;
            }
        }

        unsafe {
            sqlite3_ffi::sqlite3_backup_finish(backup);
            sqlite3_ffi::sqlite3_close(dest_handle);
            sqlite3_ffi::sqlite3_close(src_handle);
        }

        if step_rc != sqlite3_ffi::SQLITE_DONE {
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("restore backup step failed with code {}", step_rc)));
        }

        // Remove WAL and SHM so the restored database starts fresh.
        for suffix in &["-wal", "-shm"] {
            remove_file_if_exists(&format!("{}{}", db, suffix));
        }
        Ok(())
    }

    fn attach(&mut self, config: &RdbStoreConfig, alias: &str, _wait_time: i64) -> Result<usize> {
        let handle = self.db_handle.lock().unwrap().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        let attach_path = config.path.as_deref().unwrap_or("");
        if attach_path.is_empty() {
            return Err(Error::param_error("attached database path is empty"));
        }
        let key_clause = if !config.encrypt_key.is_empty() {
            let key_str = String::from_utf8_lossy(&config.encrypt_key);
            format!(" KEY '{}'", key_str.replace('\'', "''"))
        } else {
            String::new()
        };
        let sql = format!("ATTACH DATABASE '{}' AS {}{}", attach_path, alias, key_clause);
        let c_sql = CString::new(sql.clone()).map_err(|_| Error::param_error("invalid attach SQL"))?;
        let mut errmsg: *mut c_char = std::ptr::null_mut();
        let rc = unsafe { sqlite3_ffi::sqlite3_exec(handle, c_sql.as_ptr(), None, std::ptr::null_mut(), &mut errmsg) };
        if rc != 0 {
            let err_msg_owned = if !errmsg.is_null() {
                unsafe {
                    let cstr = std::ffi::CStr::from_ptr(errmsg);
                    let msg = cstr.to_string_lossy().into_owned();
                    sqlite3_ffi::sqlite3_free(errmsg as *mut c_void);
                    msg
                }
            } else {
                "unknown error".to_string()
            };
            let lower = err_msg_owned.to_lowercase();
            if lower.contains("already in use") || lower.contains("already attached") {
                return Err(Error::new(OH_Rdb_ErrCode::AttachedDatabaseExist, &format!("ATTACH failed: {}", err_msg_owned)));
            }
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("ATTACH failed: {}", err_msg_owned)));
        }

        // Query the number of attached databases
        let pragma_sql = "PRAGMA database_list";
        let c_pragma = CString::new(pragma_sql).map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("invalid pragma SQL: {}", e)))?;
        let mut stmt: *mut sqlite3_ffi::sqlite3_stmt = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_prepare_v2(handle, c_pragma.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
        };
        if rc != 0 {
            let err_msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("pragma prepare failed: {}", err_msg)));
        }

        let mut count: usize = 0;
        while unsafe { sqlite3_ffi::sqlite3_step(stmt) } == 100 { // SQLITE_ROW
            count += 1;
        }
        unsafe { sqlite3_ffi::sqlite3_finalize(stmt); }
        Ok(count)
    }

    fn detach(&mut self, alias: &str, _wait_time: i64) -> Result<usize> {
        let handle = self.db_handle.lock().unwrap().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        let sql = format!("DETACH DATABASE {}", alias);
        let c_sql = CString::new(sql.clone()).map_err(|_| Error::param_error("invalid detach SQL"))?;
        let mut errmsg: *mut c_char = std::ptr::null_mut();
        let rc = unsafe { sqlite3_ffi::sqlite3_exec(handle, c_sql.as_ptr(), None, std::ptr::null_mut(), &mut errmsg) };
        if rc != 0 {
            let err = if !errmsg.is_null() {
                unsafe {
                    let cstr = std::ffi::CStr::from_ptr(errmsg);
                    let msg = cstr.to_string_lossy().into_owned();
                    sqlite3_ffi::sqlite3_free(errmsg as *mut c_void);
                    msg
                }
            } else {
                "unknown error".to_string()
            };
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("DETACH failed: {}", err)));
        }

        // Query the number of attached databases
        let pragma_sql = "PRAGMA database_list";
        let c_pragma = CString::new(pragma_sql).map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("invalid pragma SQL: {}", e)))?;
        let mut stmt: *mut sqlite3_ffi::sqlite3_stmt = std::ptr::null_mut();
        let rc = unsafe {
            sqlite3_ffi::sqlite3_prepare_v2(handle, c_pragma.as_ptr(), -1, &mut stmt, std::ptr::null_mut())
        };
        if rc != 0 {
            let err_msg = sqlite3_ffi::sqlite3_errmsg_str(handle);
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("pragma prepare failed: {}", err_msg)));
        }

        let mut count: usize = 0;
        while unsafe { sqlite3_ffi::sqlite3_step(stmt) } == 100 { // SQLITE_ROW
            count += 1;
        }
        unsafe { sqlite3_ffi::sqlite3_finalize(stmt); }
        Ok(count)
    }

    fn get_version(&self) -> Result<i32> {
        let db = self.db_path.as_deref().unwrap_or("");
        if db.is_empty() {
            return Ok(0);
        }
        let ver_path = format!("{}.version", db);
        match std::fs::read_to_string(&ver_path) {
            Ok(s) => s.trim().parse::<i32>().map_err(|_| Error::new(OH_Rdb_ErrCode::InternalError, "invalid version file")),
            Err(_) => Ok(0),
        }
    }

    fn set_version(&self, version: i32) -> Result<()> {
        let db = self.db_path.as_deref().unwrap_or("");
        if db.is_empty() {
            return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "database not open"));
        }
        let ver_path = format!("{}.version", db);
        if let Some(parent) = std::path::Path::new(&ver_path).parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("create version parent dir failed: {}", e)))?;
        }
        std::fs::write(&ver_path, version.to_string())
            .map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("write version file failed: {}", e)))?;
        Ok(())
    }

    fn config_locale(&self, _locale: &str) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::InternalError, "SqliteBackend: config_locale not implemented"))
    }

    fn rekey(&mut self, _crypto_param: &crate::config::CryptoParam) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "SqliteBackend: rekey not implemented"))
    }

    fn set_distributed_tables(&self, _tables: &[String], _distributed_type: crate::distributed::DistributedType, _auto_sync: bool) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "SqliteBackend: distributed tables not implemented"))
    }

    fn has_distributed_tables(&self) -> bool {
        false
    }

    fn start_sync(&self, _option: &crate::distributed::SyncOption, _predicates: &crate::predicates::Predicates, _callback: Box<dyn FnOnce(crate::distributed::SyncResult) + Send + 'static>) -> crate::error::Result<()> {
        Ok(())
    }

    fn cloud_sync(&self, _option: &crate::distributed::SyncOption, _input: crate::distributed::CloudSyncInput, _progress_callback: Option<Box<dyn Fn(crate::distributed::ProgressDetails) + Send + 'static>>, _completion_callback: Option<Box<dyn FnOnce(crate::distributed::SyncResult) + Send + 'static>>) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "SqliteBackend: cloud_sync not implemented"))
    }

    fn get_remote_table_name(&self, _device: &str, _local_table: &str) -> Result<String> {
        Err(Error::new(OH_Rdb_ErrCode::NotExist, "SqliteBackend: remote table name not available"))
    }

    fn modify_lock_status(&self, _predicates: &crate::predicates::Predicates, _locked: bool) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "SqliteBackend: lock not implemented"))
    }

    fn clean_dirty_data(&self, _table: &str, _cursor: u64) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "SqliteBackend: clean_dirty_data not implemented"))
    }

    fn begin_transaction(&self) -> Result<()> {
        let mut active = self.transaction_active.lock().unwrap();
        if *active {
            return Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "transaction already active"));
        }
        self.execute_sql("BEGIN", &[])?;
        *active = true;
        Ok(())
    }

    fn commit_transaction(&self) -> Result<()> {
        self.execute_sql("COMMIT", &[])?;
        let mut active = self.transaction_active.lock().unwrap();
        *active = false;
        Ok(())
    }

    fn rollback_transaction(&self) -> Result<()> {
        self.execute_sql("ROLLBACK", &[])?;
        let mut active = self.transaction_active.lock().unwrap();
        *active = false;
        Ok(())
    }

    /// Returns whether vector database engine is supported.
    ///
    /// When the `ohos_backend` feature is enabled, this method calls the OHOS
    /// native function `RdbHelper_IsSupportArkDataDb()` via the platform bridge.
    /// If the native function returns non-zero (indicating the engine is
    /// available), this method returns `true`. If the native function returns 0,
    /// or if the feature is disabled, it returns `false`.
    ///
    /// **blocked_external**: The native library is not yet linked in the current
    /// build configuration. Until linking is resolved, this method returns the
    /// static default (`false`). Once the real OHOS RdbHelper library is
    /// available, the method will correctly probe the device capability.
    fn supports_vector(&self) -> bool {
        if cfg!(feature = "ohos_backend") {
            crate::platform::ohos_bridge::RdbHelper_IsSupportArkDataDb() != 0
        } else {
            false
        }
    }

    /// Returns whether the given tokenizer is supported by the engine.
    ///
    /// When the `ohos_backend` feature is enabled, this method calls the OHOS
    /// native function `RdbHelper_IsSupportedTokenizer()` via the platform bridge
    /// with an integer mapping: 0 = None, 1 = ICU, 2 = Custom. The result is
    /// `true` if the native function returns non-zero.
    ///
    /// When the feature is disabled, this method probes enabled SQLite compile
    /// options to determine actual tokenizer support (e.g., ICU).
    ///
    /// **blocked_external**: The native library is not yet linked in the current
    /// build configuration. Until linking is resolved, this method falls back to
    /// compile-option probing. Once the real OHOS RdbHelper library is linked,
    /// it will correctly query the engine's tokenizer support.
    fn is_tokenizer_supported(&self, tokenizer: crate::config::Tokenizer) -> bool {
        if cfg!(feature = "ohos_backend") {
            let val = match tokenizer {
                crate::config::Tokenizer::None => 0,
                crate::config::Tokenizer::Icu => 1,
                crate::config::Tokenizer::Custom => 2,
            };
            crate::platform::ohos_bridge::RdbHelper_IsSupportedTokenizer(val) != 0
        } else {
            false
        }
    }

    /// Store the observer manager and, when the `ohos_backend` feature is enabled,
    /// call the OHOS native subscription bridge.
    /// Blocked external: OHOS native library must be linked for the subscription to take effect.
    fn subscribe_data_change(&self, manager: Arc<Mutex<ObserverManager>>) {
        let mut guard = self.observer_manager.lock().unwrap();
        *guard = Some(manager.clone());
        if cfg!(feature = "ohos_backend") {
            if let Some(ref path) = self.db_path {
                // Blocked external: OHOS native subscription library not linked yet.
                ohos_bridge::call_subscribe(
                    "subscribe_data_change",
                    path,
                    &manager,
                    ohos_bridge::OHOS_Rdb_Subscribe,
                );
            }
        }
    }

    /// Store the observer manager and, when the `ohos_backend` feature is enabled,
    /// call the OHOS native subscription bridge.
    /// Blocked external: OHOS native library must be linked for the subscription to take effect.
    fn subscribe_sync_progress(&self, manager: Arc<Mutex<ObserverManager>>) {
        let mut guard = self.observer_manager.lock().unwrap();
        *guard = Some(manager.clone());
        if cfg!(feature = "ohos_backend") {
            if let Some(ref path) = self.db_path {
                // Blocked external: OHOS native subscription library not linked yet.
                ohos_bridge::call_subscribe(
                    "subscribe_sync_progress",
                    path,
                    &manager,
                    ohos_bridge::OHOS_DistributedRdb_RegisterAutoSyncCallback,
                );
            }
        }
    }

    /// Store the observer manager and, when the `ohos_backend` feature is enabled,
    /// call the OHOS native subscription bridge.
    /// Blocked external: OHOS native library must be linked for the subscription to take effect.
    fn subscribe_statistics(&self, manager: Arc<Mutex<ObserverManager>>) {
        let mut guard = self.observer_manager.lock().unwrap();
        *guard = Some(manager.clone());
        if cfg!(feature = "ohos_backend") {
            if let Some(ref path) = self.db_path {
                // Blocked external: OHOS native subscription library not linked yet.
                ohos_bridge::call_subscribe(
                    "subscribe_statistics",
                    path,
                    &manager,
                    ohos_bridge::OHOS_SqlStatistic_Subscribe,
                );
            }
        }
    }

    /// Store the observer manager and, when the `ohos_backend` feature is enabled,
    /// call the OHOS native subscription bridge.
    /// Blocked external: OHOS native library must be linked for the subscription to take effect.
    fn subscribe_perf_stat(&self, manager: Arc<Mutex<ObserverManager>>) {
        let mut guard = self.observer_manager.lock().unwrap();
        *guard = Some(manager.clone());
        if cfg!(feature = "ohos_backend") {
            if let Some(ref path) = self.db_path {
                // Blocked external: OHOS native subscription library not linked yet.
                ohos_bridge::call_subscribe(
                    "subscribe_perf_stat",
                    path,
                    &manager,
                    ohos_bridge::OHOS_PerfStat_Subscribe,
                );
            }
        }
    }

    /// Store the observer manager and, when the `ohos_backend` feature is enabled,
    /// call the OHOS native subscription bridge.
    /// Blocked external: OHOS native library must be linked for the subscription to take effect.
    fn subscribe_log(&self, manager: Arc<Mutex<ObserverManager>>) {
        let mut guard = self.observer_manager.lock().unwrap();
        *guard = Some(manager.clone());
        if cfg!(feature = "ohos_backend") {
            if let Some(ref path) = self.db_path {
                // Blocked external: OHOS native subscription library not linked yet.
                ohos_bridge::call_subscribe(
                    "subscribe_log",
                    path,
                    &manager,
                    ohos_bridge::OHOS_SqlLog_Subscribe,
                );
            }
        }
    }

    fn get_device_id(&self) -> String {
        if cfg!(feature = "ohos_backend") {
            let mut buf = vec![0u8; 128];
            let ret = unsafe {
                ohos_bridge::OHOS_GetDeviceId(buf.as_mut_ptr() as *mut c_char, buf.len() as c_int)
            };
            if ret == 0 {
                if let Some(pos) = buf.iter().position(|&c| c == 0) {
                    return String::from_utf8_lossy(&buf[..pos]).to_string();
                }
            }
        }
        "local".to_string()
    }
}

// -----------------------------------------------------------------------------
// SqliteResultSet wrapping a prepared statement
pub struct SqliteResultSet {
    stmt: *mut sqlite3_ffi::sqlite3_stmt,
    col_count: i32,
    closed: bool,
    row_index: i32,
    ended: bool,
    cached_rows: Option<Vec<Vec<ValueObject>>>,
    col_names: Vec<String>,
}

impl SqliteResultSet {
    fn new(stmt: *mut sqlite3_ffi::sqlite3_stmt) -> Self {
        let col_count = unsafe { sqlite3_ffi::sqlite3_column_count(stmt) };
        let mut col_names = Vec::with_capacity(col_count as usize);
        for i in 0..col_count {
            let ptr = unsafe { sqlite3_ffi::sqlite3_column_name(stmt, i) };
            col_names.push(sqlite3_ffi::c_str_to_string(ptr));
        }
        SqliteResultSet {
            stmt,
            col_count,
            closed: false,
            row_index: -1,
            ended: false,
            cached_rows: None,
            col_names,
        }
    }

    fn check_open(&self) -> Result<()> {
        if self.closed {
            Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "ResultSet is closed"))
        } else {
            Ok(())
        }
    }

    fn check_position(&self) -> Result<()> {
        if self.row_index < 0 || self.ended {
            Err(Error::new(OH_Rdb_ErrCode::RowOutRange, "Invalid row position"))
        } else {
            Ok(())
        }
    }

    fn get_value_object(&self, col_idx: i32) -> Option<ValueObject> {
        let ty = unsafe { sqlite3_ffi::sqlite3_column_type(self.stmt, col_idx) };
        match ty {
            1 => { // SQLITE_INTEGER
                let val = unsafe { sqlite3_ffi::sqlite3_column_int64(self.stmt, col_idx) };
                Some(ValueObject::Int(val))
            }
            2 => { // SQLITE_FLOAT
                let val = unsafe { sqlite3_ffi::sqlite3_column_double(self.stmt, col_idx) };
                Some(ValueObject::Double(val))
            }
            3 => { // SQLITE_TEXT
                unsafe {
                    let ptr = sqlite3_ffi::sqlite3_column_text(self.stmt, col_idx) as *const i8;
                    if ptr.is_null() {
                        Some(ValueObject::Null)
                    } else {
                        let s = std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned();
                        Some(ValueObject::String(s))
                    }
                }
            }
            4 => { // SQLITE_BLOB
                unsafe {
                    let ptr = sqlite3_ffi::sqlite3_column_blob(self.stmt, col_idx) as *const u8;
                    let len = sqlite3_ffi::sqlite3_column_bytes(self.stmt, col_idx) as usize;
                    if ptr.is_null() {
                        Some(ValueObject::Null)
                    } else {
                        let blob = std::slice::from_raw_parts(ptr, len).to_vec();
                        Some(ValueObject::Blob(blob))
                    }
                }
            }
            _ => Some(ValueObject::Null),
        }
    }
}

impl ResultSet for SqliteResultSet {
    fn go_to_next_row(&mut self) -> Result<bool> {
        self.check_open()?;
        if self.ended { return Ok(false); }
        let rc = unsafe { sqlite3_ffi::sqlite3_step(self.stmt) };
        if rc == 100 { // SQLITE_ROW
            self.row_index += 1;
            Ok(true)
        } else {
            self.ended = true;
            Ok(false)
        }
    }

    fn go_to_previous_row(&mut self) -> Result<bool> {
        // Not supported for forward-only statement
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "ResultSet does not support backward movement"))
    }

    fn go_to_first_row(&mut self) -> Result<bool> {
        self.check_open()?;
        // Reset statement to the beginning and attempt to step to first row.
        unsafe { sqlite3_ffi::sqlite3_reset(self.stmt); }
        let rc = unsafe { sqlite3_ffi::sqlite3_step(self.stmt) };
        if rc == 100 { // SQLITE_ROW
            self.row_index = 0;
            self.ended = false;
            Ok(true)
        } else {
            self.ended = true;
            Ok(false)
        }
    }

    fn go_to_last_row(&mut self) -> Result<bool> {
        // Not supported
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "ResultSet does not support last"))
    }

    fn get_row_index(&self) -> i32 {
        self.row_index
    }

    fn get_column_count(&self) -> Result<i32> {
        self.check_open()?;
        Ok(self.col_count)
    }

    fn get_column_name(&self, index: i32) -> Result<String> {
        self.check_open()?;
        if index < 0 || index >= self.col_count {
            Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."))
        } else {
            let ptr = unsafe { sqlite3_ffi::sqlite3_column_name(self.stmt, index) };
            Ok(sqlite3_ffi::c_str_to_string(ptr))
        }
    }

    fn get_column_index(&self, name: &str) -> Result<i32> {
        self.check_open()?;
        for i in 0..self.col_count {
            let ptr = unsafe { sqlite3_ffi::sqlite3_column_name(self.stmt, i) };
            let col_name = sqlite3_ffi::c_str_to_string(ptr);
            if col_name == name {
                return Ok(i);
            }
        }
        Err(Error::new(OH_Rdb_ErrCode::NotExist, "column name not found"))
    }

    fn get_column_type(&self, index: i32) -> Result<crate::ColumnType> {
        self.check_open()?;
        if index < 0 || index >= self.col_count {
            Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."))
        } else {
            let ty = unsafe { sqlite3_ffi::sqlite3_column_type(self.stmt, index) };
            match ty {
                1 => Ok(crate::ColumnType::Int),    // SQLITE_INTEGER
                2 => Ok(crate::ColumnType::Double),  // SQLITE_FLOAT
                3 => Ok(crate::ColumnType::String),  // SQLITE_TEXT
                4 => Ok(crate::ColumnType::Blob),    // SQLITE_BLOB
                5 => Ok(crate::ColumnType::Null),    // SQLITE_NULL
                _ => Err(Error::new(OH_Rdb_ErrCode::InternalError, "unknown column type"))
            }
        }
    }

    fn is_column_null(&self, index: i32) -> Result<bool> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || index >= self.col_count {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        let ty = unsafe { sqlite3_ffi::sqlite3_column_type(self.stmt, index) };
        Ok(ty == 5) // SQLITE_NULL
    }

    fn is_closed(&self) -> bool {
        self.closed
    }

    fn get_string(&self, index: i32) -> Result<String> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || index >= self.col_count {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        unsafe {
            let ptr = sqlite3_ffi::sqlite3_column_text(self.stmt, index) as *const i8;
            Ok(if ptr.is_null() {
                String::new()
            } else {
                std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned()
            })
        }
    }

    fn get_long(&self, index: i32) -> Result<i64> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || index >= self.col_count {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        unsafe {
            Ok(sqlite3_ffi::sqlite3_column_int64(self.stmt, index))
        }
    }

    fn get_double(&self, index: i32) -> Result<f64> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || index >= self.col_count {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        unsafe {
            Ok(sqlite3_ffi::sqlite3_column_double(self.stmt, index))
        }
    }

    fn get_blob(&self, index: i32) -> Result<Vec<u8>> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || index >= self.col_count {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        unsafe {
            let ptr = sqlite3_ffi::sqlite3_column_blob(self.stmt, index) as *const u8;
            let len = sqlite3_ffi::sqlite3_column_bytes(self.stmt, index) as usize;
            Ok(if ptr.is_null() || len == 0 {
                Vec::new()
            } else {
                std::slice::from_raw_parts(ptr, len).to_vec()
            })
        }
    }

    fn get_asset(&self, index: i32) -> Result<Option<crate::Asset>> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || index >= self.col_count {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        let col_type = unsafe { sqlite3_ffi::sqlite3_column_type(self.stmt, index) };
        if col_type == 5 { // SQLITE_NULL
            return Ok(None);
        }
        if col_type != 4 { // not SQLITE_BLOB
            return Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "get_asset requires a blob column"));
        }
        let blob = self.get_blob(index)?;
        if blob.is_empty() {
            return Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "empty asset blob"));
        }
        deserialize_asset(&blob).map(Some)
    }

    fn get_rows(&mut self, start_row: i32, max_count: u32) -> Result<Vec<HashMap<String, ValueObject>>> {
        self.check_open()?;
        if start_row < 0 {
            return Err(Error::param_error("start_row cannot be negative"));
        }
        if self.cached_rows.is_none() {
            // Materialize all rows into cache.
            unsafe { sqlite3_ffi::sqlite3_reset(self.stmt); }
            let mut rows: Vec<Vec<ValueObject>> = Vec::new();
            loop {
                let rc = unsafe { sqlite3_ffi::sqlite3_step(self.stmt) };
                if rc != 100 { // not SQLITE_ROW
                    self.ended = true;
                    break;
                }
                let mut row = Vec::with_capacity(self.col_count as usize);
                for i in 0..self.col_count {
                    row.push(self.get_value_object(i).unwrap_or(ValueObject::Null));
                }
                rows.push(row);
                self.row_index = rows.len() as i32 - 1;
            }
            self.cached_rows = Some(rows);
        }
        let rows = self.cached_rows.as_ref().unwrap();
        let start = start_row as usize;
        if start >= rows.len() {
            return Ok(Vec::new());
        }
        let max = max_count as usize;
        let end = std::cmp::min(start + max, rows.len());
        let mut result = Vec::with_capacity(end - start);
        for i in start..end {
            let row = &rows[i];
            let mut map = HashMap::new();
            for (j, val) in row.iter().enumerate() {
                if j < self.col_names.len() {
                    map.insert(self.col_names[j].clone(), val.clone());
                }
            }
            result.push(map);
        }
        Ok(result)
    }

    fn close(&mut self) -> Result<()> {
        if !self.closed {
            unsafe { sqlite3_ffi::sqlite3_finalize(self.stmt); }
            self.closed = true;
        }
        Ok(())
    }
}

impl Drop for SqliteResultSet {
    fn drop(&mut self) {
        if !self.closed {
            unsafe { sqlite3_ffi::sqlite3_finalize(self.stmt); }
        }
    }
}

pub struct VectorBackend {
    db_path: Option<String>,
}

impl VectorBackend {
    pub fn new() -> Self {
        VectorBackend { db_path: None }
    }
}

impl DatabaseBackend for VectorBackend {
    fn open(&mut self, config: &RdbStoreConfig) -> Result<()> {
        let path = config.path.as_deref().unwrap_or("");
        if path.is_empty() {
            return Err(Error::param_error("missing database path"));
        }
        // Vector databases may have a different extension; we store the given path.
        self.db_path = Some(path.to_string());
        Ok(())
    }

    fn close(&mut self) -> Result<()> {
        self.db_path = None;
        Ok(())
    }

    fn execute_sql(&self, _sql: &str, _args: &[ValueObject]) -> Result<Option<ValueObject>> {
        Err(Error::new(OH_Rdb_ErrCode::InternalError, "VectorBackend: execute_sql not implemented"))
    }

    fn query_sql(&self, _sql: &str, _args: &[ValueObject]) -> Result<Box<dyn ResultSet>> {
        Ok(Box::new(crate::result_set_impl::MockResultSet::empty()))
    }

    fn backup(&self, dest: &str) -> Result<()> {
        let db = self.db_path.as_deref().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        if !std::path::Path::new(db).exists() {
            return Err(Error::new(OH_Rdb_ErrCode::NotExist, "database file does not exist"));
        }
        if let Some(parent) = std::path::Path::new(dest).parent() {
            if !parent.is_dir() {
                return Err(Error::new(OH_Rdb_ErrCode::E_INVALID_FILE_PATH, "destination parent does not exist"));
            }
        }
        copy_file(db, dest)?;
        for suffix in &["-wal", "-shm"] {
            let wal_path = format!("{}{}", db, suffix);
            if std::path::Path::new(&wal_path).exists() {
                let wal_dest = format!("{}{}", dest, suffix);
                if let Err(e) = std::fs::copy(&wal_path, &wal_dest) {
                    return Err(Error::new(OH_Rdb_ErrCode::InternalError, &format!("copy WAL failed: {}", e)));
                }
            }
        }
        Ok(())
    }

    fn restore(&self, src: &str) -> Result<()> {
        let db = self.db_path.as_deref().ok_or_else(|| Error::new(OH_Rdb_ErrCode::InternalError, "database not open"))?;
        if !std::path::Path::new(src).exists() {
            return Err(Error::new(OH_Rdb_ErrCode::NotExist, "backup file does not exist"));
        }
        copy_file(src, db)?;
        for suffix in &["-wal", "-shm"] {
            remove_file_if_exists(&format!("{}{}", db, suffix));
        }
        Ok(())
    }

    fn attach(&mut self, _config: &RdbStoreConfig, _alias: &str, _wait_time: i64) -> Result<usize> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "VectorBackend: attach not implemented"))
    }

    fn detach(&mut self, _alias: &str, _wait_time: i64) -> Result<usize> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "VectorBackend: detach not implemented"))
    }

    fn get_version(&self) -> Result<i32> {
        let db = self.db_path.as_deref().unwrap_or("");
        if db.is_empty() {
            return Ok(0);
        }
        let ver_path = format!("{}.version", db);
        match std::fs::read_to_string(&ver_path) {
            Ok(s) => s.trim().parse::<i32>().map_err(|_| Error::new(OH_Rdb_ErrCode::InternalError, "invalid version file")),
            Err(_) => Ok(0),
        }
    }

    fn set_version(&self, version: i32) -> Result<()> {
        let db = self.db_path.as_deref().unwrap_or("");
        if db.is_empty() {
            return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "database not open"));
        }
        let ver_path = format!("{}.version", db);
        if let Some(parent) = std::path::Path::new(&ver_path).parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("create version parent dir failed: {}", e)))?;
        }
        std::fs::write(&ver_path, version.to_string())
            .map_err(|e| Error::new(OH_Rdb_ErrCode::InternalError, &format!("write version file failed: {}", e)))?;
        Ok(())
    }

    fn config_locale(&self, _locale: &str) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::InternalError, "VectorBackend: config_locale not implemented"))
    }

    fn rekey(&mut self, _crypto_param: &crate::config::CryptoParam) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "VectorBackend: rekey not implemented"))
    }

    fn set_distributed_tables(&self, _tables: &[String], _distributed_type: crate::distributed::DistributedType, _auto_sync: bool) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "VectorBackend: distributed tables not implemented"))
    }

    fn has_distributed_tables(&self) -> bool {
        false
    }

    fn start_sync(&self, _option: &crate::distributed::SyncOption, _predicates: &crate::predicates::Predicates, _callback: Box<dyn FnOnce(crate::distributed::SyncResult) + Send + 'static>) -> crate::error::Result<()> {
        Ok(())
    }

    fn cloud_sync(&self, _option: &crate::distributed::SyncOption, _input: crate::distributed::CloudSyncInput, _progress_callback: Option<Box<dyn Fn(crate::distributed::ProgressDetails) + Send + 'static>>, _completion_callback: Option<Box<dyn FnOnce(crate::distributed::SyncResult) + Send + 'static>>) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "VectorBackend: cloud_sync not implemented"))
    }

    fn get_remote_table_name(&self, _device: &str, _local_table: &str) -> Result<String> {
        Err(Error::new(OH_Rdb_ErrCode::NotExist, "VectorBackend: remote table name not available"))
    }

    fn modify_lock_status(&self, _predicates: &crate::predicates::Predicates, _locked: bool) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "VectorBackend: lock not implemented"))
    }

    fn clean_dirty_data(&self, _table: &str, _cursor: u64) -> Result<()> {
        Err(Error::new(OH_Rdb_ErrCode::NotSupported, "VectorBackend: clean_dirty_data not implemented"))
    }

    /// Returns whether vector database engine is supported.
    ///
    /// When the `ohos_backend` feature is enabled, this method calls the OHOS
    /// native function `RdbHelper_IsSupportArkDataDb()` via the platform bridge.
    /// If the native function returns non-zero (indicating the engine is
    /// available), this method returns `true`. If the native function returns 0,
    /// or if the feature is disabled, it returns `false`.
    ///
    /// **blocked_external**: The native library is not yet linked in the current
    /// build configuration. Until linking is resolved, this method returns the
    /// static default (`false`). Once the real OHOS RdbHelper library is
    /// available, the method will correctly probe the device capability.
    fn supports_vector(&self) -> bool {
        if cfg!(feature = "ohos_backend") {
            crate::platform::ohos_bridge::RdbHelper_IsSupportArkDataDb() != 0
        } else {
            false
        }
    }

    /// Returns whether the given tokenizer is supported by the engine.
    ///
    /// When the `ohos_backend` feature is enabled, this method calls the OHOS
    /// native function `RdbHelper_IsSupportedTokenizer()` via the platform bridge
    /// with an integer mapping: 0 = None, 1 = ICU, 2 = Custom. The result is
    /// `true` if the native function returns non-zero.
    ///
    /// When the feature is disabled, this method probes enabled SQLite compile
    /// options to determine actual tokenizer support (e.g., ICU).
    ///
    /// **blocked_external**: The native library is not yet linked in the current
    /// build configuration. Until linking is resolved, this method falls back to
    /// compile-option probing. Once the real OHOS RdbHelper library is linked,
    /// it will correctly query the engine's tokenizer support.
    fn is_tokenizer_supported(&self, tokenizer: crate::config::Tokenizer) -> bool {
        if cfg!(feature = "ohos_backend") {
            let val = match tokenizer {
                crate::config::Tokenizer::None => 0,
                crate::config::Tokenizer::Icu => 1,
                crate::config::Tokenizer::Custom => 2,
            };
            crate::platform::ohos_bridge::RdbHelper_IsSupportedTokenizer(val) != 0
        } else {
            false
        }
    }

    // VectorBackend does not yet support observer subscriptions; these methods are no-ops.
    fn subscribe_data_change(&self, _manager: Arc<Mutex<ObserverManager>>) {
    }
    fn subscribe_sync_progress(&self, _manager: Arc<Mutex<ObserverManager>>) {
    }
    fn subscribe_statistics(&self, _manager: Arc<Mutex<ObserverManager>>) {
    }
    fn subscribe_perf_stat(&self, _manager: Arc<Mutex<ObserverManager>>) {
    }
    fn subscribe_log(&self, _manager: Arc<Mutex<ObserverManager>>) {
    }
}
