// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: pasteboard_info_collector.h / .cpp
//
// PasteboardInfoCollector — collects distributed pasteboard status.
// The distributed pasteboard allows clipboard content to be shared
// across multiple trusted devices.

use std::sync::atomic::{AtomicBool, Ordering};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::{
    DeviceProfile, CharacteristicProfile, SwitchFlag,
};

use super::collector::Collector;

/// Service name for pasteboard profiles
const PASTEBOARD_SERVICE_NAME: &str = "PasteboardService";
/// Characteristic key for distributed pasteboard status
const PASTEBOARD_STATUS_KEY: &str = "DistributedPasteboardStatus";
/// Characteristic key for pasteboard sync capability
const PASTEBOARD_SYNC_KEY: &str = "PasteboardSyncEnabled";

/// PasteboardInfoCollector collects distributed pasteboard status information.
///
/// In HarmonyOS, the distributed pasteboard feature allows users to copy
/// content on one device and paste it on another trusted device.
/// This collector gathers the current status of this capability.
pub struct PasteboardInfoCollector {
    initialized: AtomicBool,
}

impl PasteboardInfoCollector {
    /// Create a new PasteboardInfoCollector.
    pub fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
        }
    }

    /// Check whether the collector has been initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    /// Build a pasteboard status device profile.
    fn build_pasteboard_profile(&self) -> DeviceProfile {
        let pasteboard_status = self.query_pasteboard_status();
        let sync_enabled = self.query_pasteboard_sync();

        let mut profile = DeviceProfile::default();
        profile.device_id = "local_device".to_string();
        profile.device_name = "pasteboard_info".to_string();

        // Build characteristic profiles and serialize them into os_sys_cap
        let char_status = CharacteristicProfile {
            device_id: "local_device".to_string(),
            service_name: PASTEBOARD_SERVICE_NAME.to_string(),
            characteristic_key: PASTEBOARD_STATUS_KEY.to_string(),
            characteristic_value: if pasteboard_status { "1" } else { "0" }.to_string(),
            is_multi_user: false,
            user_id: 0,
        };

        let char_sync = CharacteristicProfile {
            device_id: "local_device".to_string(),
            service_name: PASTEBOARD_SERVICE_NAME.to_string(),
            characteristic_key: PASTEBOARD_SYNC_KEY.to_string(),
            characteristic_value: if sync_enabled { "1" } else { "0" }.to_string(),
            is_multi_user: false,
            user_id: 0,
        };

        let pasteboard_data = serde_json::json!({
            "service_name": PASTEBOARD_SERVICE_NAME,
            "characteristics": [
                {
                    "key": PASTEBOARD_STATUS_KEY,
                    "value": if pasteboard_status { "1" } else { "0" },
                },
                {
                    "key": PASTEBOARD_SYNC_KEY,
                    "value": if sync_enabled { "1" } else { "0" },
                }
            ]
        });
        profile.os_sys_cap = pasteboard_data.to_string();

        debug!(
            "PasteboardInfoCollector: status = {}, sync = {}",
            pasteboard_status, sync_enabled
        );

        profile
    }

    /// Query whether the distributed pasteboard feature is enabled.
    ///
    /// In the full implementation this queries SwitchFlag::DistributedPasteboard
    /// from the SwitchProfileManager or SettingsDataManager.
    fn query_pasteboard_status(&self) -> bool {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            let switch_key = format!("switch_status_{}", SwitchFlag::DistributedPasteboard as i32);
            match SettingsDataManager::instance().get_value(&switch_key) {
                Ok(val) => val == "1" || val.to_lowercase() == "true",
                Err(_) => {
                    debug!("PasteboardInfoCollector: pasteboard switch not set, defaulting to enabled");
                    true
                }
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            debug!("PasteboardInfoCollector: datashare not available, defaulting to enabled");
            true
        }
    }

    /// Query whether pasteboard sync (cross-device paste) is enabled.
    fn query_pasteboard_sync(&self) -> bool {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("pasteboard_sync_enabled") {
                Ok(val) => val == "1" || val.to_lowercase() == "true",
                Err(_) => {
                    debug!("PasteboardInfoCollector: pasteboard sync not set, defaulting to enabled");
                    true
                }
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            true
        }
    }
}

impl Default for PasteboardInfoCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for PasteboardInfoCollector {
    fn init(&self) -> DpResult<()> {
        if self.initialized.load(Ordering::SeqCst) {
            warn!("PasteboardInfoCollector: already initialized");
            return Ok(());
        }
        info!("PasteboardInfoCollector: init begin");

        // In the original C++, this initializes the pasteboard service
        // proxy and subscribes to pasteboard events.

        self.initialized.store(true, Ordering::SeqCst);
        info!("PasteboardInfoCollector: init succeeded");
        Ok(())
    }

    fn uninit(&self) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            warn!("PasteboardInfoCollector: not initialized");
            return Ok(());
        }
        info!("PasteboardInfoCollector: uninit begin");

        // Clean up pasteboard service connections and event subscriptions.

        self.initialized.store(false, Ordering::SeqCst);
        info!("PasteboardInfoCollector: uninit succeeded");
        Ok(())
    }

    fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            error!("PasteboardInfoCollector: collect called before init");
            return Err(DpError::ContentSensorManagerInitFail);
        }

        info!("PasteboardInfoCollector: collecting pasteboard info");

        let profile = self.build_pasteboard_profile();
        device_profiles.push(profile);

        info!(
            "PasteboardInfoCollector: collected successfully, total profiles: {}",
            device_profiles.len()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pasteboard_info_collector_init_uninit() {
        let collector = PasteboardInfoCollector::new();
        assert!(!collector.is_initialized());

        assert!(collector.init().is_ok());
        assert!(collector.is_initialized());

        assert!(collector.uninit().is_ok());
        assert!(!collector.is_initialized());
    }

    #[test]
    fn test_pasteboard_info_collector_collect() {
        let collector = PasteboardInfoCollector::new();
        let _ = collector.init();

        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_ok());
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].device_name, "pasteboard_info");

        let _ = collector.uninit();
    }

    #[test]
    fn test_pasteboard_profile_contains_keys() {
        let collector = PasteboardInfoCollector::new();
        let profile = collector.build_pasteboard_profile();
        let data: serde_json::Value =
            serde_json::from_str(&profile.os_sys_cap).unwrap();
        assert_eq!(data["service_name"], PASTEBOARD_SERVICE_NAME);
        assert_eq!(data["characteristics"].as_array().unwrap().len(), 2);
    }
}
