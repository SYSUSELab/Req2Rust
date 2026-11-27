// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/rdbadapter/profile_data_rdb_adapter.h / profile_data_rdb_adapter.cpp
//
// ProfileDataRdbAdapter singleton - RDB adapter for profile data tables.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};

use log::{info, warn, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::common::dp_services_constants::*;
use crate::persistenceadapter::rdbadapter::irdb_adapter::IRdbAdapter;
use crate::persistenceadapter::rdbadapter::rdb_adapter::RdbStore;

/// Known table names for profile data.
static PROFILE_TABLES: &[&str] = &[
    "device_profile",
    "service_profile",
    "characteristic_profile",
    "device_icon_info",
    "product_info",
];

/// ProfileDataRdbAdapter singleton managing the profile_data.db RDB store.
pub struct ProfileDataRdbAdapter {
    is_inited: AtomicBool,
    store: Mutex<Option<Arc<dyn RdbStore>>>,
}

static INSTANCE: OnceCell<ProfileDataRdbAdapter> = OnceCell::new();

impl ProfileDataRdbAdapter {
    pub fn instance() -> &'static ProfileDataRdbAdapter {
        INSTANCE.get_or_init(|| ProfileDataRdbAdapter::new())
    }

    pub fn new() -> Self {
        ProfileDataRdbAdapter {
            is_inited: AtomicBool::new(false),
            store: Mutex::new(None),
        }
    }

    pub fn init(&self) -> DpResult<()> {
        info!("ProfileDataRdbAdapter init");
        if self.is_inited.load(Ordering::SeqCst) {
            info!("ProfileDataRdbAdapter already inited");
            return Ok(());
        }
        let mut retry_times = 30;
        while retry_times > 0 {
            if self.get_rdb_ptr().is_ok() {
                info!("ProfileDataRdbAdapter init success");
                self.is_inited.store(true, Ordering::SeqCst);
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_micros(200_000));
            retry_times -= 1;
        }
        error!("ProfileDataRdbAdapter init failed");
        Err(DpError::DbInitFail)
    }

    pub fn uninit(&self) -> DpResult<()> {
        info!("ProfileDataRdbAdapter unInit");
        let mut store_guard = self.store.lock().unwrap();
        *store_guard = None;
        self.is_inited.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64> {
        self.validate_table(table)?;
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;
        store.insert(table, values)
    }

    pub fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32> {
        self.validate_table(table)?;
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;
        store.delete(table, where_clause, bind_args)
    }

    pub fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32> {
        self.validate_table(table)?;
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;
        store.update(table, values, where_clause, bind_args)
    }

    pub fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>> {
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;
        store.query(sql, bind_args)
    }

    pub fn create_table(&self, sql: &str) -> DpResult<()> {
        let store_guard = self.store.lock().unwrap();
        let store = store_guard.as_ref().ok_or(DpError::DbNotExist)?;
        store.execute_sql(sql).map_err(|_| DpError::DbCreateFail)
    }

    pub fn get_rdb_ptr(&self) -> DpResult<()> {
        // In OHOS: creates RdbStoreConfig with PROFILE_DATA_RDB_PATH and
        // ProfileDataOpenCallback, calls RdbHelper::GetRdbStore
        let mut store_guard = self.store.lock().unwrap();
        let store = Arc::new(InternalProfileDataRdbStore::new());
        // Initialize with ProfileDataOpenCallback::OnCreate
        ProfileDataOpenCallback::on_create_static(store.clone())?;
        *store_guard = Some(store);
        Ok(())
    }

    fn validate_table(&self, table: &str) -> DpResult<()> {
        if !PROFILE_TABLES.contains(&table) {
            error!("table does not exist: {}", table);
            return Err(DpError::DbPutFail);
        }
        Ok(())
    }
}

impl IRdbAdapter for ProfileDataRdbAdapter {
    fn init(&self) -> DpResult<()> { ProfileDataRdbAdapter::init(self) }
    fn uninit(&self) -> DpResult<()> { ProfileDataRdbAdapter::uninit(self) }
    fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64> { ProfileDataRdbAdapter::put(self, table, values) }
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32> { ProfileDataRdbAdapter::delete(self, table, where_clause, bind_args) }
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32> { ProfileDataRdbAdapter::update(self, table, values, where_clause, bind_args) }
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>> { ProfileDataRdbAdapter::get(self, sql, bind_args) }
    fn create_table(&self, sql: &str) -> DpResult<()> { ProfileDataRdbAdapter::create_table(self, sql) }
    fn is_init(&self) -> bool { self.is_inited.load(Ordering::SeqCst) }
}

// ============================================================================
// Internal RDB store for profile data
// ============================================================================

struct InternalProfileDataRdbStore {
    data: Mutex<HashMap<String, Vec<HashMap<String, String>>>>,
}

impl InternalProfileDataRdbStore {
    fn new() -> Self {
        InternalProfileDataRdbStore {
            data: Mutex::new(HashMap::new()),
        }
    }
}

impl RdbStore for InternalProfileDataRdbStore {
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
        Ok((before - rows.len()) as i32)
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
        if sql_upper.starts_with("SELECT") {
            if let Some(fp) = sql_upper.find("FROM") {
                let after_from = sql[fp + 4..].trim();
                // Extract table name (handle JOINs simply)
                let table_name = after_from.split_whitespace().next().unwrap_or("").trim_matches('"');
                let table = table_name.to_string();
                if let Some(rows) = data.get(&table) {
                    let mut results = rows.clone();
                    // Simple WHERE filter
                    if let Some(wc) = sql_upper.find("WHERE") {
                        let where_part = sql[wc + 5..].trim();
                        let parts: Vec<&str> = where_part.splitn(3, ' ').collect();
                        if parts.len() >= 3 && parts[1] == "=" && parts[2].trim() == "?" {
                            let col = parts[0].trim();
                            if !bind_args.is_empty() {
                                results.retain(|row| {
                                    row.get(col).map_or(false, |v| v == &bind_args[0])
                                });
                            }
                        }
                    }
                    return Ok(results);
                }
            }
        }
        Ok(Vec::new())
    }

    fn execute_sql(&self, _sql: &str) -> DpResult<()> {
        Ok(())
    }

    fn restore(&self, _path: &str) -> DpResult<Arc<dyn RdbStore>> {
        Ok(Arc::new(InternalProfileDataRdbStore::new()))
    }
}

// ============================================================================
// ProfileDataOpenCallback - handles profile DB creation and migrations
// ============================================================================

/// OpenCallback for ProfileDataRdbAdapter.
/// OnCreate: creates profile tables and indexes.
/// OnUpgrade: handles version migration 1->2.
pub struct ProfileDataOpenCallback;

impl ProfileDataOpenCallback {
    pub fn on_create(&self, store: Arc<dyn RdbStore>) -> DpResult<()> {
        info!("ProfileDataRdbStore create");
        Self::on_create_static(store)
    }

    fn on_create_static(store: Arc<dyn RdbStore>) -> DpResult<()> {
        let tables = vec![
            CREATE_DEVICE_PROFILE_TABLE_SQL,
            CREATE_DEVICE_ICON_INFO_TABLE_SQL,
            CREATE_PRODUCT_INFO_TABLE_SQL,
            CREATE_SERVICE_PROFILE_TABLE_SQL,
            CREATE_CHARACTERISTIC_PROFILE_TABLE_SQL,
        ];
        for sql in tables {
            store.execute_sql(sql).map_err(|_| DpError::DbCreateFail)?;
        }
        let indexes = vec![
            CREATE_DEVICE_PROFILE_TABLE_UNIQUE_INDEX_SQL,
            CREATE_DEVICE_PROFILE_WISE_DEVICEID_INDEX_SQL,
            CREATE_DEVICE_ICON_INFO_TABLE_UNIQUE_INDEX_SQL,
            CREATE_SERVICE_PROFILE_TABLE_INDEX_SERVICEID_SQL,
            CREATE_SERVICE_PROFILE_TABLE_INDEX_DEVICEPROFILEID_SQL,
            CREATE_CHARACTERISTIC_PROFILE_TABLE_INDEX_SQL_CHARACTERISTIC_KEY,
            CREATE_CHARACTERISTIC_PROFILE_TABLE_INDEX_SQL_SERVICE_PROFILE_ID,
        ];
        for sql in indexes {
            store.execute_sql(sql).map_err(|_| DpError::DbCreateFail)?;
        }
        Ok(())
    }

    pub fn on_upgrade(&self, store: Arc<dyn RdbStore>, old_version: i32, new_version: i32) -> DpResult<()> {
        info!("ProfileDataRdbStore upgrade, oldVersion: {}, newVersion: {}", old_version, new_version);
        if old_version == 1 && new_version >= 2 {
            self.update_from_ver1_to_2(store)?;
        }
        Ok(())
    }

    fn update_from_ver1_to_2(&self, store: Arc<dyn RdbStore>) -> DpResult<()> {
        let alters = vec![
            ALTER_TABLE_DP_ADD_COLUMN_PRODUCT_NAME_SQL,
            ALTER_TABLE_DP_RENAME_COLUMN_INTERNAL_MODEL_SQL,
            ALTER_TABLE_DEVICE_ICON_INFO_ADD_COLUMN_INTENAL_MODEL_SQL,
        ];
        for sql in alters {
            let _ = store.execute_sql(sql);
        }
        Ok(())
    }
}
