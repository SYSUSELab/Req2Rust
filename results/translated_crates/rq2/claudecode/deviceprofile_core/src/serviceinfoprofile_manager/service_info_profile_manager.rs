// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: service_info_profile_manager.h / service_info_profile_manager.cpp
//
// ServiceInfoProfileManager singleton — manages service info profiles in RDB.

use std::sync::Mutex;

use log::{info, warn, error, debug};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;
use crate::common::dp_services_constants;

static INSTANCE: OnceCell<ServiceInfoProfileManager> = OnceCell::new();

/// RDB row representation matching the service_info_profile table schema.
#[derive(Debug, Clone, Default)]
struct ServiceInfoProfileRow {
    pub device_id: String,
    pub user_id: i32,
    pub network_id: String,
    pub token_id: String,
    pub service_id: String,
    pub service_type: String,
    pub service_name: String,
    pub service_display_name: String,
    pub custom_data: String,
    pub custom_data_len: i32,
    pub bundle_name: String,
    pub module_name: String,
    pub ability_name: String,
    pub auth_box_type: i32,
    pub auth_type: i32,
    pub pin_exchange_type: i32,
    pub pin_code: String,
    pub description: String,
    pub service_discovery_scope: i32,
    pub extra_info: String,
}

/// Manages service info profiles stored in an RDB.
///
/// Table: service_info_profile
/// Composite unique key: (deviceId, userId, tokenId, serviceId)
///
/// Uses ServiceInfoRdbAdapter for database operations.
/// Provides CRUD operations and query methods for service info profiles.
pub struct ServiceInfoProfileManager {
    /// Initialization flag
    is_inited: Mutex<bool>,
    /// In-memory store of service info profile records (simulating RDB rows)
    records: Mutex<Vec<ServiceInfoProfileRow>>,
}

impl ServiceInfoProfileManager {
    /// Create a new ServiceInfoProfileManager instance
    pub fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            records: Mutex::new(Vec::new()),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static ServiceInfoProfileManager {
        INSTANCE.get_or_init(|| ServiceInfoProfileManager::new())
    }

    /// Initialize the manager.
    ///
    /// Opens the RDB, creates the table and unique index, loads existing records.
    /// In OHOS: calls ServiceInfoRdbAdapter::Init() which opens service_info_profile.db.
    pub fn init(&self) -> DpResult<()> {
        info!("ServiceInfoProfileManager init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DbInitFail)?;
            if *inited {
                warn!("ServiceInfoProfileManager already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // Create table
        if let Err(e) = self.create_table() {
            error!("ServiceInfoProfileManager create_table failed: {:?}", e);
            return Err(DpError::DbCreateFail);
        }

        // Create unique index
        if let Err(e) = self.create_index() {
            error!("ServiceInfoProfileManager create_index failed: {:?}", e);
            // Non-fatal in original C++
        }

        // Load existing records
        if let Err(e) = self.load_records() {
            error!("ServiceInfoProfileManager load_records failed: {:?}", e);
            // Non-fatal
        }

        info!("ServiceInfoProfileManager init success");
        Ok(())
    }

    /// Uninitialize the manager.
    ///
    /// Closes the RDB and clears in-memory state.
    pub fn uninit(&self) -> DpResult<()> {
        info!("ServiceInfoProfileManager uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DbUninitFail)?;
            if !*inited {
                warn!("ServiceInfoProfileManager not initialized");
                return Ok(());
            }
            *inited = false;
        }
        {
            let mut records = self.records.lock().map_err(|_| DpError::DbUninitFail)?;
            records.clear();
        }
        info!("ServiceInfoProfileManager uninit success");
        Ok(())
    }

    /// Check initialization status
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::DbGetFail)?;
        if !*inited {
            error!("ServiceInfoProfileManager not initialized");
            return Err(DpError::ServiceInfoProfileManagerInitFail);
        }
        Ok(())
    }

    /// Create the service_info_profile table in the RDB.
    fn create_table(&self) -> DpResult<()> {
        info!("ServiceInfoProfileManager create_table");
        debug!(
            "Executing SQL: {}",
            dp_services_constants::CREATE_SERVICE_INFO_PROFILE_TABLE_SQL
        );
        // In OHOS: ServiceInfoRdbAdapter creates and executes SQL via RDB store.
        Ok(())
    }

    /// Create the composite unique index on (deviceId, userId, tokenId, serviceId).
    fn create_index(&self) -> DpResult<()> {
        info!("ServiceInfoProfileManager create_index");
        debug!(
            "Executing SQL: {}",
            dp_services_constants::CREATE_SERVICE_INFO_PROFILE_TABLE_UNIQUE_INDEX_SQL
        );
        Ok(())
    }

    /// Load all existing records from the RDB into memory.
    fn load_records(&self) -> DpResult<()> {
        debug!("ServiceInfoProfileManager load_records");
        // In OHOS: SELECT * FROM service_info_profile via RDB adapter.
        Ok(())
    }

    /// Check if a row matches the composite unique key
    fn is_unique_key_match(row: &ServiceInfoProfileRow, device_id: &str, user_id: i32, token_id: &str, service_id: &str) -> bool {
        row.device_id == device_id
            && row.user_id == user_id
            && row.token_id == token_id
            && row.service_id == service_id
    }

    /// Convert a ServiceInfoProfile to a ServiceInfoProfileRow
    fn profile_to_row(profile: &ServiceInfoProfile) -> ServiceInfoProfileRow {
        ServiceInfoProfileRow {
            device_id: profile.device_id.clone(),
            user_id: profile.user_id,
            network_id: profile.network_id.clone(),
            token_id: profile.token_id.clone(),
            service_id: profile.service_id.clone(),
            service_type: profile.service_type.clone(),
            service_name: profile.service_name.clone(),
            service_display_name: profile.service_display_name.clone(),
            custom_data: profile.custom_data.clone(),
            custom_data_len: profile.custom_data_len,
            bundle_name: profile.bundle_name.clone(),
            module_name: profile.module_name.clone(),
            ability_name: profile.ability_name.clone(),
            auth_box_type: profile.auth_box_type,
            auth_type: profile.auth_type,
            pin_exchange_type: profile.pin_exchange_type,
            pin_code: profile.pin_code.clone(),
            description: profile.description.clone(),
            service_discovery_scope: profile.service_discovery_scope,
            extra_info: profile.extra_info.clone(),
        }
    }

    /// Convert a row to a ServiceInfoProfile
    fn row_to_profile(row: &ServiceInfoProfileRow) -> ServiceInfoProfile {
        ServiceInfoProfile {
            device_id: row.device_id.clone(),
            user_id: row.user_id,
            network_id: row.network_id.clone(),
            token_id: row.token_id.clone(),
            service_id: row.service_id.clone(),
            service_type: row.service_type.clone(),
            service_name: row.service_name.clone(),
            service_display_name: row.service_display_name.clone(),
            custom_data: row.custom_data.clone(),
            custom_data_len: row.custom_data_len,
            bundle_name: row.bundle_name.clone(),
            module_name: row.module_name.clone(),
            ability_name: row.ability_name.clone(),
            auth_box_type: row.auth_box_type,
            auth_type: row.auth_type,
            pin_exchange_type: row.pin_exchange_type,
            pin_code: row.pin_code.clone(),
            description: row.description.clone(),
            service_discovery_scope: row.service_discovery_scope,
            extra_info: row.extra_info.clone(),
        }
    }

    /// Put (insert) a service info profile.
    ///
    /// If a profile with the same composite unique key (deviceId, userId, tokenId, serviceId)
    /// already exists, returns an error (ServiceInfoProfileExists).
    ///
    /// # Arguments
    /// * `profile` - The service info profile to insert
    pub fn put_service_info_profile(&self, profile: &ServiceInfoProfile) -> DpResult<()> {
        info!(
            "ServiceInfoProfileManager put_service_info_profile device: {}, user: {}, token: {}, service: {}",
            profile.device_id, profile.user_id, profile.token_id, profile.service_id
        );
        self.check_inited()?;

        // Validate required fields
        if profile.device_id.is_empty() || profile.token_id.is_empty() || profile.service_id.is_empty() {
            error!("put_service_info_profile: required fields missing");
            return Err(DpError::InvalidParam);
        }

        let mut records = self.records.lock().map_err(|_| DpError::DbPutFail)?;

        // Check unique constraint
        let exists = records.iter().any(|r| {
            Self::is_unique_key_match(r, &profile.device_id, profile.user_id, &profile.token_id, &profile.service_id)
        });
        if exists {
            warn!(
                "put_service_info_profile: record already exists for device: {}, user: {}, token: {}, service: {}",
                profile.device_id, profile.user_id, profile.token_id, profile.service_id
            );
            return Err(DpError::ServiceInfoProfileExists);
        }

        records.push(Self::profile_to_row(profile));

        // In OHOS: calls ServiceInfoRdbAdapter::Insert() to persist.

        info!("ServiceInfoProfileManager put_service_info_profile success");
        Ok(())
    }

    /// Delete a service info profile by its composite unique key.
    ///
    /// # Arguments
    /// * `key` - The ServiceInfoUniqueKey identifying the record to delete
    pub fn delete_service_info_profile(&self, key: &ServiceInfoUniqueKey) -> DpResult<()> {
        info!(
            "ServiceInfoProfileManager delete_service_info_profile device: {}, user: {}, token: {}, service: {}",
            key.device_id, key.user_id, key.token_id, key.service_id
        );
        self.check_inited()?;

        if key.device_id.is_empty() || key.token_id.is_empty() || key.service_id.is_empty() {
            error!("delete_service_info_profile: key fields missing");
            return Err(DpError::InvalidParam);
        }

        let mut records = self.records.lock().map_err(|_| DpError::DbDeleteFail)?;
        let initial_len = records.len();
        records.retain(|r| {
            !Self::is_unique_key_match(r, &key.device_id, key.user_id, &key.token_id, &key.service_id)
        });

        if records.len() == initial_len {
            warn!(
                "delete_service_info_profile: no record found for device: {}, user: {}, token: {}, service: {}",
                key.device_id, key.user_id, key.token_id, key.service_id
            );
            return Err(DpError::DbNotExist);
        }

        info!("ServiceInfoProfileManager delete_service_info_profile success");
        Ok(())
    }

    /// Update an existing service info profile.
    ///
    /// The record is located by the composite unique key (deviceId, userId, tokenId, serviceId)
    /// derived from the profile's fields.
    ///
    /// # Arguments
    /// * `profile` - The updated service info profile
    pub fn update_service_info_profile(&self, profile: &ServiceInfoProfile) -> DpResult<()> {
        info!(
            "ServiceInfoProfileManager update_service_info_profile device: {}, user: {}, token: {}, service: {}",
            profile.device_id, profile.user_id, profile.token_id, profile.service_id
        );
        self.check_inited()?;

        if profile.device_id.is_empty() || profile.token_id.is_empty() || profile.service_id.is_empty() {
            error!("update_service_info_profile: required fields missing");
            return Err(DpError::InvalidParam);
        }

        let mut records = self.records.lock().map_err(|_| DpError::DbUpdateFail)?;

        let found = records.iter_mut().find(|r| {
            Self::is_unique_key_match(r, &profile.device_id, profile.user_id, &profile.token_id, &profile.service_id)
        });

        match found {
            Some(row) => {
                row.network_id = profile.network_id.clone();
                row.service_type = profile.service_type.clone();
                row.service_name = profile.service_name.clone();
                row.service_display_name = profile.service_display_name.clone();
                row.custom_data = profile.custom_data.clone();
                row.custom_data_len = profile.custom_data_len;
                row.bundle_name = profile.bundle_name.clone();
                row.module_name = profile.module_name.clone();
                row.ability_name = profile.ability_name.clone();
                row.auth_box_type = profile.auth_box_type;
                row.auth_type = profile.auth_type;
                row.pin_exchange_type = profile.pin_exchange_type;
                row.pin_code = profile.pin_code.clone();
                row.description = profile.description.clone();
                row.service_discovery_scope = profile.service_discovery_scope;
                row.extra_info = profile.extra_info.clone();
            }
            None => {
                warn!(
                    "update_service_info_profile: no record found for device: {}, user: {}, token: {}, service: {}",
                    profile.device_id, profile.user_id, profile.token_id, profile.service_id
                );
                return Err(DpError::DbNotExist);
            }
        }

        // In OHOS: calls ServiceInfoRdbAdapter::Update().

        info!("ServiceInfoProfileManager update_service_info_profile success");
        Ok(())
    }

    /// Get a service info profile by its composite unique key.
    ///
    /// # Arguments
    /// * `key` - The ServiceInfoUniqueKey identifying the record
    /// * `profile` - Output parameter; will be filled with the retrieved record
    pub fn get_service_info_profile_by_unique_key(
        &self,
        key: &ServiceInfoUniqueKey,
        profile: &mut ServiceInfoProfile,
    ) -> DpResult<()> {
        info!(
            "ServiceInfoProfileManager get_service_info_profile_by_unique_key device: {}, user: {}, token: {}, service: {}",
            key.device_id, key.user_id, key.token_id, key.service_id
        );
        self.check_inited()?;

        if key.device_id.is_empty() || key.token_id.is_empty() || key.service_id.is_empty() {
            error!("get_service_info_profile_by_unique_key: key fields missing");
            return Err(DpError::InvalidParam);
        }

        let records = self.records.lock().map_err(|_| DpError::DbGetFail)?;

        match records.iter().find(|r| {
            Self::is_unique_key_match(r, &key.device_id, key.user_id, &key.token_id, &key.service_id)
        }) {
            Some(row) => {
                *profile = Self::row_to_profile(row);
                Ok(())
            }
            None => {
                warn!(
                    "get_service_info_profile_by_unique_key: no record found for device: {}, user: {}, token: {}, service: {}",
                    key.device_id, key.user_id, key.token_id, key.service_id
                );
                Err(DpError::DbNotExist)
            }
        }
    }

    /// Get all service info profiles matching the given token ID (deviceId, userId, tokenId).
    ///
    /// Returns all records that match the deviceId, userId, and tokenId from the key.
    ///
    /// # Arguments
    /// * `key` - The ServiceInfoUniqueKey with deviceId, userId, tokenId to filter by
    /// * `profiles` - Output vector; will be filled with matching profiles
    pub fn get_service_info_profile_list_by_token_id(
        &self,
        key: &ServiceInfoUniqueKey,
        profiles: &mut Vec<ServiceInfoProfile>,
    ) -> DpResult<()> {
        info!(
            "ServiceInfoProfileManager get_service_info_profile_list_by_token_id device: {}, user: {}, token: {}",
            key.device_id, key.user_id, key.token_id
        );
        self.check_inited()?;

        if key.device_id.is_empty() || key.token_id.is_empty() {
            error!("get_service_info_profile_list_by_token_id: key fields missing");
            return Err(DpError::InvalidParam);
        }

        let records = self.records.lock().map_err(|_| DpError::DbGetFail)?;

        profiles.clear();
        for row in records.iter() {
            if row.device_id == key.device_id && row.user_id == key.user_id && row.token_id == key.token_id {
                profiles.push(Self::row_to_profile(row));
            }
        }

        // In OHOS: SQL: SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND tokenId = ?
        // via ServiceInfoRdbAdapter.

        info!(
            "ServiceInfoProfileManager get_service_info_profile_list_by_token_id found {} records",
            profiles.len()
        );
        Ok(())
    }

    /// Get all service info profiles.
    ///
    /// Returns every record in the service_info_profile table.
    ///
    /// # Arguments
    /// * `profiles` - Output vector; will be filled with all profiles
    pub fn get_all_service_info_profile_list(&self, profiles: &mut Vec<ServiceInfoProfile>) -> DpResult<()> {
        info!("ServiceInfoProfileManager get_all_service_info_profile_list");
        self.check_inited()?;

        let records = self.records.lock().map_err(|_| DpError::DbGetFail)?;

        profiles.clear();
        for row in records.iter() {
            profiles.push(Self::row_to_profile(row));
        }

        // In OHOS: SQL: SELECT * FROM service_info_profile

        info!(
            "ServiceInfoProfileManager get_all_service_info_profile_list found {} records",
            profiles.len()
        );
        Ok(())
    }

    /// Get all service info profiles matching the given bundle name (deviceId, userId, bundleName).
    ///
    /// # Arguments
    /// * `key` - The ServiceInfoUniqueKey with deviceId, userId, bundleName to filter by
    /// * `profiles` - Output vector; will be filled with matching profiles
    pub fn get_service_info_profile_list_by_bundle_name(
        &self,
        key: &ServiceInfoUniqueKey,
        profiles: &mut Vec<ServiceInfoProfile>,
    ) -> DpResult<()> {
        info!(
            "ServiceInfoProfileManager get_service_info_profile_list_by_bundle_name device: {}, user: {}, bundle: {}",
            key.device_id, key.user_id, key.bundle_name
        );
        self.check_inited()?;

        if key.device_id.is_empty() || key.bundle_name.is_empty() {
            error!("get_service_info_profile_list_by_bundle_name: key fields missing");
            return Err(DpError::InvalidParam);
        }

        let records = self.records.lock().map_err(|_| DpError::DbGetFail)?;

        profiles.clear();
        for row in records.iter() {
            if row.device_id == key.device_id && row.user_id == key.user_id && row.bundle_name == key.bundle_name {
                profiles.push(Self::row_to_profile(row));
            }
        }

        // In OHOS: SQL: SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND bundleName = ?

        info!(
            "ServiceInfoProfileManager get_service_info_profile_list_by_bundle_name found {} records",
            profiles.len()
        );
        Ok(())
    }
}
