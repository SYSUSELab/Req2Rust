// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: settings_data_manager.h / settings_data_manager.cpp
//
// SettingsDataManager singleton — manages settings data via data share.

use std::sync::Mutex;

use log::{info, warn, error, debug};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};

static INSTANCE: OnceCell<SettingsDataManager> = OnceCell::new();

/// In-memory settings entry for the data share store.
#[derive(Debug, Clone)]
struct SettingsEntry {
    pub key: String,
    pub value_str: Option<String>,
    pub value_int: Option<i32>,
}

/// Manages settings data via data share consumer operations.
///
/// Wraps OHOS data share (DataShare) operations to read/write settings.
/// Settings are key-value pairs where values can be strings or integers.
/// In OHOS, this reads from the system settings database via DataShareHelper.
///
/// Common settings keys used by device profile:
/// - "edm_switch_device_profile" — whether device profile is enabled
/// - Various switch status settings for distributed features
pub struct SettingsDataManager {
    /// Initialization flag
    is_inited: Mutex<bool>,
    /// In-memory settings store (simulating DataShare results)
    settings: Mutex<Vec<SettingsEntry>>,
}

impl SettingsDataManager {
    /// Create a new SettingsDataManager instance
    pub fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            settings: Mutex::new(Vec::new()),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static SettingsDataManager {
        INSTANCE.get_or_init(|| SettingsDataManager::new())
    }

    /// Initialize the settings data manager.
    ///
    /// Opens the data share helper for the system settings URI.
    /// In OHOS: creates a DataShareHelper via DataShareHelper::Creator().
    pub fn init(&self) -> DpResult<()> {
        info!("SettingsDataManager init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;
            if *inited {
                warn!("SettingsDataManager already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // In OHOS:
        //   auto helper = DataShare::DataShareHelper::Creator(uri, ...);
        //   This connects to the system settings data share provider.
        //
        // The URI for system settings is typically:
        //   "datashare:///com.ohos.settingsdata/entry/settingsdata/SETTINGSDATA?Proxy=true"
        //
        // For the stub, we start with an empty in-memory store.
        // A few default settings can be pre-populated:

        {
            let mut settings = self.settings.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;
            settings.clear();

            // Default settings
            settings.push(SettingsEntry {
                key: "edm_switch_device_profile".to_string(),
                value_str: Some("true".to_string()),
                value_int: Some(1),
            });
            settings.push(SettingsEntry {
                key: "SwitchStatus".to_string(),
                value_str: None,
                value_int: Some(1),
            });
        }

        info!("SettingsDataManager init success");
        Ok(())
    }

    /// Uninitialize the settings data manager.
    ///
    /// Closes the data share helper and clears in-memory state.
    pub fn uninit(&self) -> DpResult<()> {
        info!("SettingsDataManager uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;
            if !*inited {
                warn!("SettingsDataManager not initialized");
                return Ok(());
            }
            *inited = false;
        }
        {
            let mut settings = self.settings.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;
            settings.clear();
        }
        info!("SettingsDataManager uninit success");
        Ok(())
    }

    /// Check initialization status
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;
        if !*inited {
            error!("SettingsDataManager not initialized");
            return Err(DpError::SettingsDataManagerInitFail);
        }
        Ok(())
    }

    /// Get a string value from settings by key.
    ///
    /// # Arguments
    /// * `key` - The settings key to look up
    ///
    /// # Returns
    /// Some(String) if found, None if not found or not a string value.
    pub fn get_string_value(&self, key: &str) -> Option<String> {
        debug!("SettingsDataManager get_string_value key: {}", key);

        if self.check_inited().is_err() {
            warn!("SettingsDataManager not initialized");
            return None;
        }
        if key.is_empty() {
            error!("get_string_value: key is empty");
            return None;
        }

        // In OHOS: uses DataShareHelper to query the settings database.
        //   let predicates = DataSharePredicates();
        //   predicates.EqualTo("KEYWORD", key);
        //   let result = helper->Query(uri, predicates, &["VALUE"]);
        //   if result->GoToFirstRow() == 0 { ... }

        let settings = match self.settings.lock() {
            Ok(s) => s,
            Err(_) => return None,
        };

        settings.iter()
            .find(|e| e.key == key)
            .and_then(|e| e.value_str.clone())
    }

    /// Set a string value in settings.
    ///
    /// # Arguments
    /// * `key` - The settings key
    /// * `value` - The string value to store
    pub fn set_string_value(&self, key: &str, value: &str) -> DpResult<()> {
        info!("SettingsDataManager set_string_value key: {}, value: {}", key, value);

        if self.check_inited().is_err() {
            return Err(DpError::SettingsDataManagerInitFail);
        }
        if key.is_empty() {
            error!("set_string_value: key is empty");
            return Err(DpError::InvalidParam);
        }

        // In OHOS: uses DataShareHelper to insert/update the settings database.
        //   let values = DataShareValuesBucket();
        //   values.Put("KEYWORD", key);
        //   values.Put("VALUE", value);
        //   helper->Insert(uri, values);

        let mut settings = self.settings.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;

        match settings.iter_mut().find(|e| e.key == key) {
            Some(entry) => {
                entry.value_str = Some(value.to_string());
            }
            None => {
                settings.push(SettingsEntry {
                    key: key.to_string(),
                    value_str: Some(value.to_string()),
                    value_int: None,
                });
            }
        }

        info!("SettingsDataManager set_string_value success");
        Ok(())
    }

    /// Get an integer value from settings by key.
    ///
    /// # Arguments
    /// * `key` - The settings key to look up
    ///
    /// # Returns
    /// Some(i32) if found, None if not found or not an integer value.
    pub fn get_int_value(&self, key: &str) -> Option<i32> {
        debug!("SettingsDataManager get_int_value key: {}", key);

        if self.check_inited().is_err() {
            warn!("SettingsDataManager not initialized");
            return None;
        }
        if key.is_empty() {
            error!("get_int_value: key is empty");
            return None;
        }

        let settings = match self.settings.lock() {
            Ok(s) => s,
            Err(_) => return None,
        };

        // First try the direct int value, then try parsing the string value
        settings.iter()
            .find(|e| e.key == key)
            .and_then(|e| {
                e.value_int.or_else(|| {
                    e.value_str.as_ref().and_then(|s| s.parse::<i32>().ok())
                })
            })
    }

    /// Set an integer value in settings.
    ///
    /// # Arguments
    /// * `key` - The settings key
    /// * `value` - The integer value to store
    pub fn set_int_value(&self, key: &str, value: i32) -> DpResult<()> {
        info!("SettingsDataManager set_int_value key: {}, value: {}", key, value);

        if self.check_inited().is_err() {
            return Err(DpError::SettingsDataManagerInitFail);
        }
        if key.is_empty() {
            error!("set_int_value: key is empty");
            return Err(DpError::InvalidParam);
        }

        let mut settings = self.settings.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;

        match settings.iter_mut().find(|e| e.key == key) {
            Some(entry) => {
                entry.value_int = Some(value);
                entry.value_str = Some(value.to_string());
            }
            None => {
                settings.push(SettingsEntry {
                    key: key.to_string(),
                    value_str: Some(value.to_string()),
                    value_int: Some(value),
                });
            }
        }

        info!("SettingsDataManager set_int_value success");
        Ok(())
    }

    /// Delete a settings value by key.
    ///
    /// # Arguments
    /// * `key` - The settings key to delete
    pub fn delete_value(&self, key: &str) -> DpResult<()> {
        info!("SettingsDataManager delete_value key: {}", key);

        if self.check_inited().is_err() {
            return Err(DpError::SettingsDataManagerInitFail);
        }
        if key.is_empty() {
            error!("delete_value: key is empty");
            return Err(DpError::InvalidParam);
        }

        let mut settings = self.settings.lock().map_err(|_| DpError::SettingsDataManagerInitFail)?;
        let initial_len = settings.len();
        settings.retain(|e| e.key != key);

        if settings.len() == initial_len {
            warn!("SettingsDataManager delete_value: key not found: {}", key);
        }

        info!("SettingsDataManager delete_value success");
        Ok(())
    }

    /// Get a boolean value from settings by key.
    ///
    /// Reads the integer value and interprets non-zero as true.
    pub fn get_bool_value(&self, key: &str) -> Option<bool> {
        self.get_int_value(key).map(|v| v != 0)
    }
}
