// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: collaboration_info_collector.h / .cpp
//
// CollaborationInfoCollector — collects collaboration information such as
// keyboard/mouse edge crossing status and stores them as characteristic profiles
// within device profiles.

use std::sync::atomic::{AtomicBool, Ordering};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::{
    DeviceProfile, CharacteristicProfile, SwitchFlag,
};

use super::collector::Collector;

/// Service name used for collaboration info profiles
const COLLABORATION_SERVICE_NAME: &str = "CollaborationService";
/// Characteristic key for keyboard/mouse edge crossing status
const KEY_MOUSE_EDGE_CROSSING_KEY: &str = "KeyMouseEdgeCrossing";

/// CollaborationInfoCollector collects collaboration-related device profiles.
///
/// In HarmonyOS, this gathers status about whether keyboard and mouse
/// edge crossing (seamless multi-device input) is enabled.
pub struct CollaborationInfoCollector {
    initialized: AtomicBool,
}

impl CollaborationInfoCollector {
    /// Create a new CollaborationInfoCollector.
    pub fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
        }
    }

    /// Check whether the collector has been initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    /// Build a device profile containing collaboration characteristic data.
    fn build_collaboration_profile(&self) -> DeviceProfile {
        let mut profile = DeviceProfile::default();

        // Collect keyboard/mouse edge crossing status.
        // In the original C++, this queries the SwitchProfileManager
        // for the switch flag status of KeyMouseEdgeCrossing.
        let edge_crossing_status = self.query_key_mouse_edge_crossing_status();

        let char_profile = CharacteristicProfile {
            device_id: "local_device".to_string(),
            service_name: COLLABORATION_SERVICE_NAME.to_string(),
            characteristic_key: KEY_MOUSE_EDGE_CROSSING_KEY.to_string(),
            characteristic_value: edge_crossing_status.to_string(),
            is_multi_user: false,
            user_id: 0,
        };

        // Store collaboration info in the device profile fields.
        // The characteristic_value is placed in os_sys_cap as a container
        // for the edge crossing status value.
        profile.device_id = "local_device".to_string();
        profile.device_name = "collaboration_info".to_string();
        profile.os_sys_cap = serde_json::to_string(&char_profile).unwrap_or_default();

        debug!(
            "CollaborationInfoCollector: key_mouse_edge_crossing = {}",
            edge_crossing_status
        );

        profile
    }

    /// Query the current keyboard/mouse edge crossing switch status.
    ///
    /// In the full implementation this queries the SwitchProfileManager or
    /// the datashare/SettingsDataManager for the corresponding setting value.
    /// Returns 1 if enabled, 0 if disabled.
    fn query_key_mouse_edge_crossing_status(&self) -> i32 {
        // In the C++ original, this queries the switch status for
        // SwitchFlag::KeyMouseEdgeCrossing via the SettingsDataManager
        // or SwitchProfileManager.
        //
        // Since we don't have direct access to the platform settings,
        // we attempt to read it from the datashare module.
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            let switch_key = format!("switch_status_{}", SwitchFlag::KeyMouseEdgeCrossing as i32);
            match SettingsDataManager::instance().get_value(&switch_key) {
                Ok(val) => {
                    if val == "1" || val.to_lowercase() == "true" {
                        return 1;
                    }
                    return 0;
                }
                Err(e) => {
                    warn!(
                        "CollaborationInfoCollector: failed to query key mouse edge crossing: {:?}",
                        e
                    );
                    return 0;
                }
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            // Default: treat as disabled when datashare is not available
            debug!("CollaborationInfoCollector: datashare not available, returning default status 0");
            0
        }
    }
}

impl Default for CollaborationInfoCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for CollaborationInfoCollector {
    fn init(&self) -> DpResult<()> {
        if self.initialized.load(Ordering::SeqCst) {
            warn!("CollaborationInfoCollector: already initialized");
            return Ok(());
        }
        info!("CollaborationInfoCollector: init begin");

        // In the original C++, this registers with the SystemAbility
        // or subscribes to data change events from SettingsDataManager.
        // For now we just set the initialized flag.

        self.initialized.store(true, Ordering::SeqCst);
        info!("CollaborationInfoCollector: init succeeded");
        Ok(())
    }

    fn uninit(&self) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            warn!("CollaborationInfoCollector: not initialized");
            return Ok(());
        }
        info!("CollaborationInfoCollector: uninit begin");

        // Unsubscribe from data change events if any were registered.

        self.initialized.store(false, Ordering::SeqCst);
        info!("CollaborationInfoCollector: uninit succeeded");
        Ok(())
    }

    fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            error!("CollaborationInfoCollector: collect called before init");
            return Err(DpError::ContentSensorManagerInitFail);
        }

        info!("CollaborationInfoCollector: collecting collaboration info");

        let profile = self.build_collaboration_profile();
        device_profiles.push(profile);

        info!(
            "CollaborationInfoCollector: collected successfully, total profiles: {}",
            device_profiles.len()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collaboration_info_collector_init_uninit() {
        let collector = CollaborationInfoCollector::new();
        assert!(!collector.is_initialized());

        assert!(collector.init().is_ok());
        assert!(collector.is_initialized());

        assert!(collector.uninit().is_ok());
        assert!(!collector.is_initialized());
    }

    #[test]
    fn test_collaboration_info_collector_collect() {
        let collector = CollaborationInfoCollector::new();
        let _ = collector.init();

        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_ok());
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].device_name, "collaboration_info");

        let _ = collector.uninit();
    }

    #[test]
    fn test_collaboration_info_collector_collect_before_init() {
        let collector = CollaborationInfoCollector::new();
        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_err());
    }
}
