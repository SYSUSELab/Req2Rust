// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/rdbadapter/rdb_adapter.h / rdb_adapter.cpp
//
// RdbAdapter - generic RDB adapter for trust relationship tables.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::{RDB_VERSION, RDB_VERSION_5_1, RDB_VERSION_5_1_2};
use crate::common::dp_services_constants::*;
use crate::persistenceadapter::rdbadapter::irdb_adapter::IRdbAdapter;

/// Constants used by RdbAdapter.
const RDB_INIT_MAX_TIMES: i32 = 30;
const RDB_INIT_INTERVAL_TIME: u64 = 200_000;
const RDB_PATH: &str = "/data/service/el1/public/database/deviceprofile/";
const DATABASE_NAME: &str = "trust_info.db";

/// E_SQLITE_CORRUPT error code matching OHOS NativeRdb.
const E_SQLITE_CORRUPT: i32 = 11;
/// E_OK matching OHOS NativeRdb.
const E_OK: i32 = 0;

/// Known table names for validation.
fn known_tables() -> HashSet<&'static str> {
    let mut set = HashSet::new();
    set.insert("trust_device");
    set.insert("accesser");
    set.insert("accessee");
    set.insert("access_control");
    set.insert("subscribe_trust_info");
    set.insert("trust_device_table");
    set.insert("accesser_table");
    set.insert("accessee_table");
    set.insert("access_control_table");
    set.insert("subscribe_trust_info_table");
    set
}

/// Generic RDB adapter for trust relationship tables.
pub struct RdbAdapter {
    is_inited: AtomicBool,
    store: Mutex<Option<Arc<dyn RdbStore>>>,
}

impl RdbAdapter {
    pub fn new() -> Self {
        info!("rdbAdapter constructor");
        RdbAdapter {
            is_inited: AtomicBool::new(false),
            store: Mutex::new(None),
        }
    }

    pub fn init(&self) -> DpResult<()> {
        let mut retry_times = RDB_INIT_MAX_TIMES;
        while retry_times > 0 {
            if self.get_rdb_ptr().is_ok() {
                info!("rdbAdapter init success");
                self.is_inited.store(true, Ordering::SeqCst);
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_micros(RDB_INIT_INTERVAL_TIME));
            retry_times -= 1;
        }
        error!("rdbAdapter init failed");
        Err(DpError::DbInitFail)
    }

    pub fn uninit(&self) -> DpResult<()> {
        info!("rdbAdapter unInit");
        let mut store_guard = self.store.lock().unwrap();
        *store_guard = None;
        self.is_inited.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64> {
        if !known_tables().contains(table) {
            error!("table does not exist: {}", table);
            return Err(DpError::DbPutFail);
        }
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;

        let result = store.insert(table, values);
        match result {
            Ok(row_id) => Ok(row_id),
            Err(e) if e == DpError::DbCorrupted => {
                error!("database corrupt, attempting restore");
                if let Ok(restore_store) = store.restore("") {
                    match restore_store.insert(table, values) {
                        Ok(row_id) => Ok(row_id),
                        Err(e2) => {
                            error!("rdbAdapter put failed after restore: {:?}", e2);
                            Err(DpError::DbPutFail)
                        }
                    }
                } else {
                    error!("Restore failed");
                    Err(DpError::DbCorrupted)
                }
            }
            Err(e) => {
                error!("rdbAdapter put failed: {:?}", e);
                Err(DpError::DbPutFail)
            }
        }
    }

    pub fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32> {
        if !known_tables().contains(table) {
            error!("table does not exist: {}", table);
            return Err(DpError::DbDeleteFail);
        }
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;

        let result = store.delete(table, where_clause, bind_args);
        match result {
            Ok(deleted) => Ok(deleted),
            Err(e) if e == DpError::DbCorrupted => {
                error!("database corrupt, attempting restore");
                if let Ok(restore_store) = store.restore("") {
                    match restore_store.delete(table, where_clause, bind_args) {
                        Ok(deleted) => Ok(deleted),
                        Err(e2) => {
                            error!("rdbAdapter delete failed after restore: {:?}", e2);
                            Err(DpError::DbDeleteFail)
                        }
                    }
                } else {
                    error!("Restore failed");
                    Err(DpError::DbDeleteFail)
                }
            }
            Err(e) => {
                error!("rdbAdapter delete failed: {:?}", e);
                Err(DpError::DbDeleteFail)
            }
        }
    }

    pub fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32> {
        if !known_tables().contains(table) {
            error!("table does not exist: {}", table);
            return Err(DpError::DbUpdateFail);
        }
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;

        let result = store.update(table, values, where_clause, bind_args);
        match result {
            Ok(changed) => Ok(changed),
            Err(e) if e == DpError::DbCorrupted => {
                error!("database corrupt, attempting restore");
                if let Ok(restore_store) = store.restore("") {
                    match restore_store.update(table, values, where_clause, bind_args) {
                        Ok(changed) => Ok(changed),
                        Err(e2) => {
                            error!("rdbAdapter update failed after restore: {:?}", e2);
                            Err(DpError::DbUpdateFail)
                        }
                    }
                } else {
                    error!("Restore failed");
                    Err(DpError::DbUpdateFail)
                }
            }
            Err(e) => {
                error!("rdbAdapter update failed: {:?}", e);
                Err(DpError::DbUpdateFail)
            }
        }
    }

    pub fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>> {
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;

        store.query(sql, bind_args)
    }

    pub fn create_table(&self, sql: &str) -> DpResult<()> {
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;

        store.execute_sql(sql).map_err(|e| {
            error!("rdbAdapter create table failed: {:?}", e);
            DpError::DbCreateFail
        })
    }

    pub fn get_rdb_ptr(&self) -> DpResult<()> {
        // In OHOS: creates RdbStoreConfig and calls RdbHelper::GetRdbStore
        // with OpenCallback and version RDB_VERSION_5_1_2
        let mut store_guard = self.store.lock().unwrap();
        // Placeholder for actual RDB store initialization via OHOS RdbHelper
        // In production, this would create the database, create tables/indexes,
        // and handle version migrations (1->2->3)
        *store_guard = Some(Arc::new(InternalRdbStore::new()));
        Ok(())
    }
}

impl IRdbAdapter for RdbAdapter {
    fn init(&self) -> DpResult<()> { RdbAdapter::init(self) }
    fn uninit(&self) -> DpResult<()> { RdbAdapter::uninit(self) }
    fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64> { RdbAdapter::put(self, table, values) }
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32> { RdbAdapter::delete(self, table, where_clause, bind_args) }
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32> { RdbAdapter::update(self, table, values, where_clause, bind_args) }
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>> { RdbAdapter::get(self, sql, bind_args) }
    fn create_table(&self, sql: &str) -> DpResult<()> { RdbAdapter::create_table(self, sql) }
    fn is_init(&self) -> bool { self.is_inited.load(Ordering::SeqCst) }
}

// ============================================================================
// RdbStore trait abstraction
// ============================================================================

/// Trait for RDB store operations (mirrors OHOS NativeRdb::RdbStore).
pub trait RdbStore: Send + Sync {
    fn insert(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64>;
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32>;
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32>;
    fn query(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>>;
    fn execute_sql(&self, sql: &str) -> DpResult<()>;
    fn restore(&self, path: &str) -> DpResult<Arc<dyn RdbStore>>;
}

/// Internal RDB store implementation using in-memory data for the Rust translation.
struct InternalRdbStore {
    data: Mutex<HashMap<String, Vec<HashMap<String, String>>>>,
}

impl InternalRdbStore {
    fn new() -> Self {
        InternalRdbStore {
            data: Mutex::new(HashMap::new()),
        }
    }
}

impl RdbStore for InternalRdbStore {
    fn insert(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64> {
        let mut data = self.data.lock().unwrap();
        let rows = data.entry(table.to_string()).or_insert_with(Vec::new);
        let row_id = rows.len() as i64;
        let mut row = values.clone();
        row.insert("rowid".to_string(), row_id.to_string());
        rows.push(row);
        Ok(row_id)
    }

    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32> {
        let mut data = self.data.lock().unwrap();
        let rows = data.entry(table.to_string()).or_insert_with(Vec::new);
        let before = rows.len();
        if where_clause.is_empty() {
            rows.clear();
        } else {
            // Simple column = value parsing
            let parts: Vec<&str> = where_clause.splitn(3, ' ').collect();
            if parts.len() == 3 && parts[1] == "=" {
                let col = parts[0].trim();
                let val_placeholder = parts[2].trim();
                if val_placeholder == "?" && !bind_args.is_empty() {
                    let bind_val = &bind_args[0];
                    rows.retain(|row| {
                        row.get(col).map_or(true, |v| v != bind_val)
                    });
                }
            }
        }
        let deleted = (before - rows.len()) as i32;
        Ok(deleted)
    }

    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32> {
        let mut data = self.data.lock().unwrap();
        let rows = data.entry(table.to_string()).or_insert_with(Vec::new);
        let mut changed = 0i32;
        if where_clause.is_empty() {
            for row in rows.iter_mut() {
                for (k, v) in values {
                    row.insert(k.clone(), v.clone());
                }
                changed += 1;
            }
        } else {
            let parts: Vec<&str> = where_clause.splitn(3, ' ').collect();
            if parts.len() == 3 && parts[1] == "=" {
                let col = parts[0].trim();
                let val_placeholder = parts[2].trim();
                if val_placeholder == "?" && !bind_args.is_empty() {
                    let bind_val = &bind_args[0];
                    for row in rows.iter_mut() {
                        if row.get(col).map_or(false, |v| v == bind_val) {
                            for (k, v) in values {
                                row.insert(k.clone(), v.clone());
                            }
                            changed += 1;
                        }
                    }
                }
            }
        }
        Ok(changed)
    }

    fn query(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>> {
        let data = self.data.lock().unwrap();
        let sql_upper = sql.to_uppercase();

        // Simple SELECT * FROM <table> parsing
        if sql_upper.starts_with("SELECT") {
            let from_pos = sql_upper.find("FROM");
            if let Some(fp) = from_pos {
                let after_from = sql[fp + 4..].trim();
                let table_name = after_from.split_whitespace().next().unwrap_or("").trim_matches('"');
                let table = table_name.to_string();

                if let Some(rows) = data.get(&table) {
                    let mut results: Vec<HashMap<String, String>> = Vec::new();
                    let where_clause = sql_upper.find("WHERE");
                    for row in rows {
                        if let Some(_wc) = where_clause {
                            // Simple WHERE column = ? filter
                            let where_part = &sql[_wc + 5..].trim();
                            let parts: Vec<&str> = where_part.splitn(3, ' ').collect();
                            if parts.len() >= 3 && parts[1] == "=" && parts[2].trim() == "?" {
                                let col = parts[0].trim();
                                if !bind_args.is_empty() {
                                    if row.get(col).map_or(true, |v| v != &bind_args[0]) {
                                        continue;
                                    }
                                }
                            }
                        }
                        results.push(row.clone());
                    }
                    return Ok(results);
                }
            }
        }
        Ok(Vec::new())
    }

    fn execute_sql(&self, _sql: &str) -> DpResult<()> {
        // In production, this would execute DDL statements
        // For Rust translation, we accept all DDL
        Ok(())
    }

    fn restore(&self, _path: &str) -> DpResult<Arc<dyn RdbStore>> {
        // In production, this would restore from backup
        Ok(Arc::new(InternalRdbStore::new()))
    }
}

// ============================================================================
// OpenCallback - handles database creation and version upgrades
// ============================================================================

/// OpenCallback for RdbAdapter.
/// OnCreate: creates tables and indexes.
/// OnUpgrade: handles version migrations (1->2->3).
pub struct RdbOpenCallback;

impl RdbOpenCallback {
    pub fn new() -> Self {
        RdbOpenCallback
    }

    pub fn on_create(&self, store: Arc<dyn RdbStore>) -> DpResult<()> {
        info!("rdbStore create");
        self.create_tables(store.clone())?;
        self.create_unique_indexes(store.clone())?;
        Ok(())
    }

    pub fn on_upgrade(&self, store: Arc<dyn RdbStore>, old_version: i32, new_version: i32) -> DpResult<()> {
        info!("rdbStore upgrade, oldVersion: {}, newVersion: {}", old_version, new_version);
        if old_version == RDB_VERSION && new_version == RDB_VERSION_5_1 {
            self.upgrade_version_one_to_two(store.clone())?;
        }
        if old_version == RDB_VERSION_5_1 && new_version == RDB_VERSION_5_1_2 {
            self.upgrade_version_two_to_three(store.clone())?;
        }
        if old_version == RDB_VERSION && new_version == RDB_VERSION_5_1_2 {
            self.upgrade_version_one_to_two(store.clone())?;
            self.upgrade_version_two_to_three(store.clone())?;
        }
        Ok(())
    }

    fn create_tables(&self, store: Arc<dyn RdbStore>) -> DpResult<()> {
        let tables = vec![
            "CREATE TABLE IF NOT EXISTS trust_device_table (id INTEGER PRIMARY KEY AUTOINCREMENT, deviceId TEXT NOT NULL, deviceIdType INTEGER, deviceIdHash TEXT, status INTEGER, bindType INTEGER, peerUserId INTEGER, localUserId INTEGER)",
            "CREATE TABLE IF NOT EXISTS accesser_table (id INTEGER PRIMARY KEY AUTOINCREMENT, accesserId INTEGER, accesserDeviceId TEXT, accesserUserId INTEGER, accesserAccountId TEXT, accesserBundleName TEXT, accesserHapSignature TEXT, accesserBindLevel INTEGER, accesserPeerDeviceId TEXT, accesserExtraData TEXT, accesserTokenId TEXT)",
            "CREATE TABLE IF NOT EXISTS accessee_table (id INTEGER PRIMARY KEY AUTOINCREMENT, accesseeId INTEGER, accesseeDeviceId TEXT, accesseeUserId INTEGER, accesseeAccountId TEXT, accesseeBundleName TEXT, accesseeHapSignature TEXT, accesseeBindLevel INTEGER, accesseePeerDeviceId TEXT, accesseeExtraData TEXT, accesseeTokenId TEXT, accesseeCredId TEXT)",
            "CREATE TABLE IF NOT EXISTS access_control_table (id INTEGER PRIMARY KEY AUTOINCREMENT, accessControlId INTEGER, accesserId INTEGER, accesseeId INTEGER, sessionKey TEXT, bindType INTEGER, authenticationType INTEGER, bindLevel INTEGER, status INTEGER, validPeriod INTEGER, lastAuthTime INTEGER, trustDeviceId TEXT, deviceIdType INTEGER, deviceIdHash TEXT, extraData TEXT)",
            "CREATE TABLE IF NOT EXISTS subscribe_trust_info_table (id INTEGER PRIMARY KEY AUTOINCREMENT, subscribeKey TEXT, subscribeChangeTypes TEXT)",
        ];
        for sql in tables {
            store.execute_sql(sql).map_err(|_| DpError::DbCreateFail)?;
        }
        Ok(())
    }

    fn create_unique_indexes(&self, store: Arc<dyn RdbStore>) -> DpResult<()> {
        let indexes = vec![
            "CREATE UNIQUE INDEX IF NOT EXISTS idx_trust_device_unique ON trust_device_table (deviceId, deviceIdType)",
            "CREATE UNIQUE INDEX IF NOT EXISTS idx_accesser_unique ON accesser_table (accesserId, accesserDeviceId)",
            "CREATE UNIQUE INDEX IF NOT EXISTS idx_accessee_unique ON accessee_table (accesseeId, accesseeDeviceId)",
            "CREATE UNIQUE INDEX IF NOT EXISTS idx_access_control_unique ON access_control_table (accessControlId)",
        ];
        for sql in indexes {
            store.execute_sql(sql).map_err(|_| DpError::DbCreateFail)?;
        }
        Ok(())
    }

    fn upgrade_version_one_to_two(&self, store: Arc<dyn RdbStore>) -> DpResult<()> {
        let alters = vec![
            "ALTER TABLE accesser_table ADD COLUMN accesserDeviceName TEXT",
            "ALTER TABLE accesser_table ADD COLUMN accesserServiceName TEXT",
            "ALTER TABLE accesser_table ADD COLUMN accesserCredentialId TEXT",
            "ALTER TABLE accesser_table ADD COLUMN accesserStatus TEXT",
            "ALTER TABLE accesser_table ADD COLUMN accesserSessionKeyId TEXT",
            "ALTER TABLE accesser_table ADD COLUMN accesserSessionKeyTimeStamp TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeDeviceName TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeServiceName TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeCredentialId TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeStatus TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeSessionKeyId TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeSessionKeyTimeStamp TEXT",
        ];
        for sql in alters {
            let _ = store.execute_sql(sql);
        }
        Ok(())
    }

    fn upgrade_version_two_to_three(&self, store: Arc<dyn RdbStore>) -> DpResult<()> {
        let alters = vec![
            "ALTER TABLE access_control_table ADD COLUMN extraData TEXT",
            "ALTER TABLE accesser_table ADD COLUMN accesserCredentialIdStr TEXT",
            "ALTER TABLE accesser_table ADD COLUMN accesserExtraData TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeCredentialIdStr TEXT",
            "ALTER TABLE accessee_table ADD COLUMN accesseeExtraData TEXT",
        ];
        for sql in alters {
            let _ = store.execute_sql(sql);
        }
        Ok(())
    }
}
