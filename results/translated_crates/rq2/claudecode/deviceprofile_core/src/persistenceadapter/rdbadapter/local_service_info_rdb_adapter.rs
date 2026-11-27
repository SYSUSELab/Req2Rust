// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/rdbadapter/local_service_info_rdb_adapter.h / local_service_info_rdb_adapter.cpp
//
// LocalServiceInfoRdbAdapter singleton - RDB adapter for local_service_info table.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};

use log::{info, warn, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::common::dp_services_constants::*;
use crate::persistenceadapter::rdbadapter::irdb_adapter::IRdbAdapter;
use crate::persistenceadapter::rdbadapter::rdb_adapter::RdbStore;

/// Known table name for local service info.
static LOCAL_SERVICE_INFO_TABLE: &str = "local_service_info";

/// LocalServiceInfoRdbAdapter singleton managing the local_service_info.db RDB store.
pub struct LocalServiceInfoRdbAdapter {
    is_inited: AtomicBool,
    store: Mutex<Option<Arc<dyn RdbStore>>>,
}

static INSTANCE: OnceCell<LocalServiceInfoRdbAdapter> = OnceCell::new();

impl LocalServiceInfoRdbAdapter {
    pub fn instance() -> &'static LocalServiceInfoRdbAdapter {
        INSTANCE.get_or_init(|| LocalServiceInfoRdbAdapter::new())
    }

    pub fn new() -> Self {
        LocalServiceInfoRdbAdapter {
            is_inited: AtomicBool::new(false),
            store: Mutex::new(None),
        }
    }

    pub fn init(&self) -> DpResult<()> {
        info!("LocalServiceInfoRdbAdapter init");
        if self.is_inited.load(Ordering::SeqCst) {
            info!("LocalServiceInfoRdbAdapter already inited");
            return Ok(());
        }
        let mut retry_times = 30;
        while retry_times > 0 {
            if self.get_rdb_ptr().is_ok() {
                info!("LocalServiceInfoRdbAdapter init success");
                self.is_inited.store(true, Ordering::SeqCst);
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_micros(200_000));
            retry_times -= 1;
        }
        error!("LocalServiceInfoRdbAdapter init failed");
        Err(DpError::DbInitFail)
    }

    pub fn uninit(&self) -> DpResult<()> {
        info!("LocalServiceInfoRdbAdapter unInit");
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
        // In OHOS: creates RdbStoreConfig with LOCAL_SERVICE_INFO_RDB_PATH and
        // LocalServiceInfoOpenCallback, calls RdbHelper::GetRdbStore
        let mut store_guard = self.store.lock().unwrap();
        let store = Arc::new(InternalLocalServiceInfoRdbStore::new());
        LocalServiceInfoOpenCallback::on_create_static(store.clone())?;
        *store_guard = Some(store);
        Ok(())
    }

    fn validate_table(&self, table: &str) -> DpResult<()> {
        if table != LOCAL_SERVICE_INFO_TABLE {
            error!("table does not exist: {}", table);
            return Err(DpError::InvalidParam);
        }
        Ok(())
    }
}

impl IRdbAdapter for LocalServiceInfoRdbAdapter {
    fn init(&self) -> DpResult<()> { LocalServiceInfoRdbAdapter::init(self) }
    fn uninit(&self) -> DpResult<()> { LocalServiceInfoRdbAdapter::uninit(self) }
    fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64> { LocalServiceInfoRdbAdapter::put(self, table, values) }
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32> { LocalServiceInfoRdbAdapter::delete(self, table, where_clause, bind_args) }
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32> { LocalServiceInfoRdbAdapter::update(self, table, values, where_clause, bind_args) }
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>> { LocalServiceInfoRdbAdapter::get(self, sql, bind_args) }
    fn create_table(&self, sql: &str) -> DpResult<()> { LocalServiceInfoRdbAdapter::create_table(self, sql) }
    fn is_init(&self) -> bool { self.is_inited.load(Ordering::SeqCst) }
}

// ============================================================================
// Internal RDB store for local service info
// ============================================================================

struct InternalLocalServiceInfoRdbStore {
    data: Mutex<HashMap<String, Vec<HashMap<String, String>>>>,
}

impl InternalLocalServiceInfoRdbStore {
    fn new() -> Self {
        InternalLocalServiceInfoRdbStore {
            data: Mutex::new(HashMap::new()),
        }
    }
}

impl RdbStore for InternalLocalServiceInfoRdbStore {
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
                let table_name = after_from.split_whitespace().next().unwrap_or("").trim_matches('"');
                let table = table_name.to_string();
                if let Some(rows) = data.get(&table) {
                    let mut results = rows.clone();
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
        Ok(Arc::new(InternalLocalServiceInfoRdbStore::new()))
    }
}

// ============================================================================
// LocalServiceInfoOpenCallback - handles local service info DB creation
// ============================================================================

/// OpenCallback for LocalServiceInfoRdbAdapter.
pub struct LocalServiceInfoOpenCallback;

impl LocalServiceInfoOpenCallback {
    fn on_create_static(store: Arc<dyn RdbStore>) -> DpResult<()> {
        info!("LocalServiceInfoRdbStore create");
        store.execute_sql(CREATE_LOCAL_SERVICE_INFO_TABLE_SQL).map_err(|_| DpError::DbCreateFail)?;
        store.execute_sql(CREATE_LOCAL_SERVICE_INFO_TABLE_UNIQUE_INDEX_SQL).map_err(|_| DpError::DbCreateFail)?;
        Ok(())
    }
}
