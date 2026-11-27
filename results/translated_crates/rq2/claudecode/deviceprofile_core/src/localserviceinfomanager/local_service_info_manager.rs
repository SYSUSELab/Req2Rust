// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: local_service_info_manager.h / local_service_info_manager.cpp
//
// LocalServiceInfoManager singleton — manages local service info records in RDB.

use std::sync::Mutex;

use log::{info, warn, error, debug};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;
use crate::common::dp_services_constants;

static INSTANCE: OnceCell<LocalServiceInfoManager> = OnceCell::new();

/// RDB row representation matching the local_service_info table schema.
#[derive(Debug, Clone, Default)]
struct LocalServiceInfoRow {
    pub bundle_name: String,
    pub auth_box_type: i32,
    pub auth_type: i32,
    pub pin_exchange_type: i32,
    pub pin_code: String,
    pub description: String,
    pub extra_info: String,
}

/// Manages local service info records stored in an RDB (Relational Database).
///
/// Table: local_service_info
/// Unique index: (bundleName, pinExchangeType)
///
/// Uses LocalServiceInfoRdbAdapter for database operations.
/// Provides CRUD operations on locally registered service metadata.
pub struct LocalServiceInfoManager {
    /// Initialization flag
    is_inited: Mutex<bool>,
    /// In-memory store of local service info records (simulating RDB rows)
    /// Key: (bundle_name, pin_exchange_type) — matches the unique index
    records: Mutex<Vec<LocalServiceInfoRow>>,
}

impl LocalServiceInfoManager {
    /// Create a new LocalServiceInfoManager instance
    pub fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            records: Mutex::new(Vec::new()),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static LocalServiceInfoManager {
        INSTANCE.get_or_init(|| LocalServiceInfoManager::new())
    }

    /// Initialize the manager.
    ///
    /// Opens the RDB, creates the table and unique index if they do not exist.
    /// In OHOS: calls LocalServiceInfoRdbAdapter::Init() which opens local_service_info.db.
    pub fn init(&self) -> DpResult<()> {
        info!("LocalServiceInfoManager init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DbInitFail)?;
            if *inited {
                warn!("LocalServiceInfoManager already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // Create the table and index in the RDB
        if let Err(e) = self.create_table() {
            error!("LocalServiceInfoManager create_table failed: {:?}", e);
            return Err(DpError::DbCreateFail);
        }
        if let Err(e) = self.create_index() {
            error!("LocalServiceInfoManager create_index failed: {:?}", e);
            // Non-fatal in original C++ — continue
        }

        // Load existing records from RDB
        if let Err(e) = self.load_records() {
            error!("LocalServiceInfoManager load_records failed: {:?}", e);
            // Non-fatal
        }

        info!("LocalServiceInfoManager init success");
        Ok(())
    }

    /// Uninitialize the manager.
    ///
    /// Closes the RDB and clears in-memory state.
    pub fn uninit(&self) -> DpResult<()> {
        info!("LocalServiceInfoManager uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DbUninitFail)?;
            if !*inited {
                warn!("LocalServiceInfoManager not initialized");
                return Ok(());
            }
            *inited = false;
        }
        {
            let mut records = self.records.lock().map_err(|_| DpError::DbUninitFail)?;
            records.clear();
        }
        // In OHOS: calls LocalServiceInfoRdbAdapter::UnInit() to close database.
        info!("LocalServiceInfoManager uninit success");
        Ok(())
    }

    /// Check initialization status
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::DbGetFail)?;
        if !*inited {
            error!("LocalServiceInfoManager not initialized");
            return Err(DpError::LocalServiceInfoManagerInitFail);
        }
        Ok(())
    }

    /// Create the local_service_info table in the RDB.
    ///
    /// SQL: CREATE TABLE IF NOT EXISTS local_service_info (
    ///     bundleName TEXT NOT NULL,
    ///     authBoxType INTEGER,
    ///     authType INTEGER,
    ///     pinExchangeType INTEGER NOT NULL,
    ///     pinCode TEXT,
    ///     description TEXT,
    ///     extraInfo TEXT
    /// );
    fn create_table(&self) -> DpResult<()> {
        info!("LocalServiceInfoManager create_table");
        // In OHOS: executes CREATE_LOCAL_SERVICE_INFO_TABLE_SQL via RDB adapter.
        // RDB uses IF NOT EXISTS, so repeated calls are safe.
        debug!(
            "Executing SQL: {}",
            dp_services_constants::CREATE_LOCAL_SERVICE_INFO_TABLE_SQL
        );
        // The actual execution happens in the RDB adapter layer.
        // For the in-memory store, this is a no-op.
        Ok(())
    }

    /// Create the unique index on (bundleName, pinExchangeType).
    ///
    /// SQL: CREATE UNIQUE INDEX IF NOT EXISTS idx_local_service_info_unique
    /// ON local_service_info (bundleName, pinExchangeType);
    fn create_index(&self) -> DpResult<()> {
        info!("LocalServiceInfoManager create_index");
        debug!(
            "Executing SQL: {}",
            dp_services_constants::CREATE_LOCAL_SERVICE_INFO_TABLE_UNIQUE_INDEX_SQL
        );
        Ok(())
    }

    /// Load all existing records from the RDB into memory
    fn load_records(&self) -> DpResult<()> {
        debug!("LocalServiceInfoManager load_records");
        // In OHOS: SELECT * FROM local_service_info via RDB adapter.
        // For the in-memory store, loaded records persist across calls.
        Ok(())
    }

    /// Put (insert) a local service info record.
    ///
    /// If a record with the same (bundleName, pinExchangeType) already exists,
    /// returns an error (unique constraint violation).
    ///
    /// # Arguments
    /// * `info` - The local service info to insert
    pub fn put_local_service_info(&self, info: &LocalServiceInfo) -> DpResult<()> {
        info!(
            "LocalServiceInfoManager put_local_service_info bundle: {}, pinType: {}",
            info.bundle_name, info.pin_exchange_type
        );
        self.check_inited()?;

        // Validate required fields
        if info.bundle_name.is_empty() {
            error!("put_local_service_info: bundle_name is empty");
            return Err(DpError::InvalidParam);
        }

        let mut records = self.records.lock().map_err(|_| DpError::DbPutFail)?;

        // Check unique constraint: (bundleName, pinExchangeType)
        let exists = records.iter().any(|r| {
            r.bundle_name == info.bundle_name && r.pin_exchange_type == info.pin_exchange_type
        });
        if exists {
            warn!(
                "put_local_service_info: record already exists for bundle: {}, pinType: {}",
                info.bundle_name, info.pin_exchange_type
            );
            return Err(DpError::DbExist);
        }

        // Insert the record
        let row = LocalServiceInfoRow {
            bundle_name: info.bundle_name.clone(),
            auth_box_type: info.auth_box_type,
            auth_type: info.auth_type,
            pin_exchange_type: info.pin_exchange_type,
            pin_code: info.pin_code.clone(),
            description: info.description.clone(),
            extra_info: info.extra_info.clone(),
        };
        records.push(row);

        // In OHOS: calls LocalServiceInfoRdbAdapter::Insert() to persist to RDB.

        info!("LocalServiceInfoManager put_local_service_info success");
        Ok(())
    }

    /// Delete a local service info record by its unique key.
    ///
    /// # Arguments
    /// * `bundle_name` - The bundle name
    /// * `pin_exchange_type` - The pin exchange type
    pub fn delete_local_service_info(&self, bundle_name: &str, pin_exchange_type: i32) -> DpResult<()> {
        info!(
            "LocalServiceInfoManager delete_local_service_info bundle: {}, pinType: {}",
            bundle_name, pin_exchange_type
        );
        self.check_inited()?;

        if bundle_name.is_empty() {
            error!("delete_local_service_info: bundle_name is empty");
            return Err(DpError::InvalidParam);
        }

        let mut records = self.records.lock().map_err(|_| DpError::DbDeleteFail)?;
        let initial_len = records.len();
        records.retain(|r| {
            !(r.bundle_name == bundle_name && r.pin_exchange_type == pin_exchange_type)
        });

        if records.len() == initial_len {
            warn!(
                "delete_local_service_info: no record found for bundle: {}, pinType: {}",
                bundle_name, pin_exchange_type
            );
            return Err(DpError::DbNotExist);
        }

        // In OHOS: calls LocalServiceInfoRdbAdapter::Delete().

        info!("LocalServiceInfoManager delete_local_service_info success");
        Ok(())
    }

    /// Update an existing local service info record.
    ///
    /// The record is located by (bundleName, pinExchangeType). If not found, returns an error.
    ///
    /// # Arguments
    /// * `info` - The updated local service info
    pub fn update_local_service_info(&self, info: &LocalServiceInfo) -> DpResult<()> {
        info!(
            "LocalServiceInfoManager update_local_service_info bundle: {}, pinType: {}",
            info.bundle_name, info.pin_exchange_type
        );
        self.check_inited()?;

        if info.bundle_name.is_empty() {
            error!("update_local_service_info: bundle_name is empty");
            return Err(DpError::InvalidParam);
        }

        let mut records = self.records.lock().map_err(|_| DpError::DbUpdateFail)?;

        let found = records.iter_mut().find(|r| {
            r.bundle_name == info.bundle_name && r.pin_exchange_type == info.pin_exchange_type
        });

        match found {
            Some(row) => {
                row.auth_box_type = info.auth_box_type;
                row.auth_type = info.auth_type;
                row.pin_code = info.pin_code.clone();
                row.description = info.description.clone();
                row.extra_info = info.extra_info.clone();
            }
            None => {
                warn!(
                    "update_local_service_info: no record found for bundle: {}, pinType: {}",
                    info.bundle_name, info.pin_exchange_type
                );
                return Err(DpError::DbNotExist);
            }
        }

        // In OHOS: calls LocalServiceInfoRdbAdapter::Update().

        info!("LocalServiceInfoManager update_local_service_info success");
        Ok(())
    }

    /// Get a local service info record by bundle name and pin exchange type.
    ///
    /// # Arguments
    /// * `bundle_name` - The bundle name
    /// * `pin_exchange_type` - The pin exchange type
    /// * `info` - Output parameter; will be filled with the retrieved record
    pub fn get_local_service_info_by_bundle_and_pin_type(
        &self,
        bundle_name: &str,
        pin_exchange_type: i32,
        info: &mut LocalServiceInfo,
    ) -> DpResult<()> {
        info!(
            "LocalServiceInfoManager get_local_service_info_by_bundle_and_pin_type bundle: {}, pinType: {}",
            bundle_name, pin_exchange_type
        );
        self.check_inited()?;

        if bundle_name.is_empty() {
            error!("get_local_service_info_by_bundle_and_pin_type: bundle_name is empty");
            return Err(DpError::InvalidParam);
        }

        let records = self.records.lock().map_err(|_| DpError::DbGetFail)?;

        match records.iter().find(|r| {
            r.bundle_name == bundle_name && r.pin_exchange_type == pin_exchange_type
        }) {
            Some(row) => {
                self.convert_to_local_service_info(row, info);
                Ok(())
            }
            None => {
                warn!(
                    "get_local_service_info_by_bundle_and_pin_type: no record found for bundle: {}, pinType: {}",
                    bundle_name, pin_exchange_type
                );
                Err(DpError::DbNotExist)
            }
        }
    }

    /// Convert a database row to a LocalServiceInfo struct.
    ///
    /// Maps the RDB row fields to the LocalServiceInfo interface type.
    fn convert_to_local_service_info(&self, row: &LocalServiceInfoRow, info: &mut LocalServiceInfo) {
        info.bundle_name = row.bundle_name.clone();
        info.auth_box_type = row.auth_box_type;
        info.auth_type = row.auth_type;
        info.pin_exchange_type = row.pin_exchange_type;
        info.pin_code = row.pin_code.clone();
        info.description = row.description.clone();
        info.extra_info = row.extra_info.clone();
    }

    /// Convert a LocalServiceInfo struct to RDB entries (key-value pairs).
    ///
    /// Used when persisting to RDB via the adapter.
    /// Returns a vector of (column_name, value_string) pairs.
    pub fn local_service_info_to_entries(&self, info: &LocalServiceInfo) -> Vec<(String, String)> {
        let mut entries: Vec<(String, String)> = Vec::new();
        entries.push(("bundleName".to_string(), info.bundle_name.clone()));
        entries.push(("authBoxType".to_string(), info.auth_box_type.to_string()));
        entries.push(("authType".to_string(), info.auth_type.to_string()));
        entries.push(("pinExchangeType".to_string(), info.pin_exchange_type.to_string()));
        entries.push(("pinCode".to_string(), info.pin_code.clone()));
        entries.push(("description".to_string(), info.description.clone()));
        entries.push(("extraInfo".to_string(), info.extra_info.clone()));
        entries
    }
}
