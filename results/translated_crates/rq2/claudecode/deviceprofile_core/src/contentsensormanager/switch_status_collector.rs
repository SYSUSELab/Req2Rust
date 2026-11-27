// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: switch_status_collector.h / .cpp
//
// SwitchStatusCollector — collects switch status from SwitchProfileManager.
// Gathers switch data for each known switch type and converts them to
// device profiles.

use std::sync::atomic::{AtomicBool, Ordering};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::{
    DeviceProfile, CharacteristicProfile, SwitchFlag,
};

use super::collector::Collector;

/// Service name for switch status profiles
const SWITCH_SERVICE_NAME: &str = "SwitchService";
/// The characteristic key is SWITCH_STATUS (imported from interfaces)
use crate::distributed_device_profile::interfaces::SWITCH_STATUS;

/// All known switch flags that can be queried.
const KNOWN_SWITCH_FLAGS: &[SwitchFlag] = &[
    SwitchFlag::KeyMouseEdgeCrossing,
    SwitchFlag::DistributedPasteboard,
    SwitchFlag::DcShareSwitch,
    SwitchFlag::WifiDisplayService,
    SwitchFlag::DistributedSuperManager,
];

impl SwitchFlag {
    /// Get a human-readable name for each switch flag.
    fn as_str(&self) -> &'static str {
        match self {
            SwitchFlag::KeyMouseEdgeCrossing => "KeyMouseEdgeCrossing",
            SwitchFlag::DistributedPasteboard => "DistributedPasteboard",
            SwitchFlag::DcShareSwitch => "DcShareSwitch",
            SwitchFlag::WifiDisplayService => "WifiDisplayService",
            SwitchFlag::DistributedSuperManager => "DistributedSuperManager",
        }
    }
}

/// SwitchStatusCollector gathers switch statuses for all known distributed
/// capability switches.
///
/// In HarmonyOS, switch statuses control which distributed capabilities
/// (e.g., key mouse edge crossing, pasteboard sharing, etc.) are enabled.
/// This collector queries the SwitchProfileManager for each known switch
/// and produces device profiles containing the status.
pub struct SwitchStatusCollector {
    initialized: AtomicBool,
}

impl SwitchStatusCollector {
    /// Create a new SwitchStatusCollector.
    pub fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
        }
    }

    /// Check whether the collector has been initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    /// Build a device profile containing switch status for all known switches.
    fn build_switch_profile(&self) -> DeviceProfile {
        let mut profile = DeviceProfile::default();
        profile.device_id = "local_device".to_string();
        profile.device_name = "switch_status".to_string();

        // Collect all switch statuses into a single JSON-serialized characteristic profile
        let mut switch_statuses: Vec<serde_json::Value> = Vec::new();

        for switch_flag in KNOWN_SWITCH_FLAGS {
            let status = self.query_switch_status(*switch_flag);
            switch_statuses.push(serde_json::json!({
                "switch_name": switch_flag.as_str(),
                "switch_id": *switch_flag as i32,
                "enabled": status,
            }));
            debug!(
                "SwitchStatusCollector: {} = {}",
                switch_flag.as_str(),
                status
            );
        }

        let char_profile = CharacteristicProfile {
            device_id: "local_device".to_string(),
            service_name: SWITCH_SERVICE_NAME.to_string(),
            characteristic_key: SWITCH_STATUS.to_string(),
            characteristic_value: serde_json::to_string(&switch_statuses).unwrap_or_default(),
            is_multi_user: false,
            user_id: 0,
        };

        // Store the full switch status JSON in os_sys_cap
        let switch_data = serde_json::json!({
            "service_name": SWITCH_SERVICE_NAME,
            "characteristic_key": SWITCH_STATUS,
            "switches": switch_statuses,
        });
        profile.os_sys_cap = switch_data.to_string();

        profile
    }

    /// Query the status of a specific switch.
    ///
    /// In the full implementation this queries the SwitchProfileManager
    /// to get the characteristic profile for the switch status.
    fn query_switch_status(&self, flag: SwitchFlag) -> bool {
        #[cfg(not(feature = "disable_switch"))]
        {
            // In the real implementation, this would call:
            // SwitchProfileManager::instance().get_characteristic_profile(...)
            // and parse the characteristic_value to determine if the switch is on.
            //
            // For now we attempt to query via the profile cache or settings.
            self.query_switch_from_settings(flag)
        }
        #[cfg(feature = "disable_switch")]
        {
            // When switches are disabled, all switches are treated as off.
            debug!(
                "SwitchStatusCollector: switch feature disabled, {} defaults to false",
                flag.as_str()
            );
            false
        }
    }

    /// Query switch status from settings/datashare.
    fn query_switch_from_settings(&self, flag: SwitchFlag) -> bool {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            let key = format!("switch_status_{}", flag as i32);
            match SettingsDataManager::instance().get_value(&key) {
                Ok(val) => val == "1" || val.to_lowercase() == "true",
                Err(_) => {
                    // Default: KeyMouseEdgeCrossing and DistributedPasteboard are
                    // typically enabled by default; others default to off.
                    match flag {
                        SwitchFlag::KeyMouseEdgeCrossing | SwitchFlag::DistributedPasteboard => {
                            true
                        }
                        _ => false,
                    }
                }
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            // Sensible defaults when datashare is not available
            match flag {
                SwitchFlag::KeyMouseEdgeCrossing | SwitchFlag::DistributedPasteboard => true,
                SwitchFlag::DcShareSwitch => false,
                SwitchFlag::WifiDisplayService => false,
                SwitchFlag::DistributedSuperManager => false,
            }
        }
    }
}

impl Default for SwitchStatusCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for SwitchStatusCollector {
    fn init(&self) -> DpResult<()> {
        if self.initialized.load(Ordering::SeqCst) {
            warn!("SwitchStatusCollector: already initialized");
            return Ok(());
        }
        info!("SwitchStatusCollector: init begin");

        #[cfg(not(feature = "disable_switch"))]
        {
            // In the original C++, this ensures SwitchProfileManager is initialized
            // and subscribes to switch change notifications.
            info!("SwitchStatusCollector: switch feature enabled");
        }
        #[cfg(feature = "disable_switch")]
        {
            info!("SwitchStatusCollector: switch feature disabled, init skipped");
        }

        self.initialized.store(true, Ordering::SeqCst);
        info!("SwitchStatusCollector: init succeeded");
        Ok(())
    }

    fn uninit(&self) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            warn!("SwitchStatusCollector: not initialized");
            return Ok(());
        }
        info!("SwitchStatusCollector: uninit begin");

        // Unsubscribe from switch change notifications.

        self.initialized.store(false, Ordering::SeqCst);
        info!("SwitchStatusCollector: uninit succeeded");
        Ok(())
    }

    fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            error!("SwitchStatusCollector: collect called before init");
            return Err(DpError::ContentSensorManagerInitFail);
        }

        info!("SwitchStatusCollector: collecting switch statuses");

        let profile = self.build_switch_profile();
        device_profiles.push(profile);

        info!(
            "SwitchStatusCollector: collected successfully, total profiles: {}",
            device_profiles.len()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_switch_status_collector_init_uninit() {
        let collector = SwitchStatusCollector::new();
        assert!(!collector.is_initialized());

        assert!(collector.init().is_ok());
        assert!(collector.is_initialized());

        assert!(collector.uninit().is_ok());
        assert!(!collector.is_initialized());
    }

    #[test]
    fn test_switch_status_collector_collect() {
        let collector = SwitchStatusCollector::new();
        let _ = collector.init();

        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_ok());
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].device_name, "switch_status");

        let _ = collector.uninit();
    }

    #[test]
    fn test_switch_profile_contains_all_switches() {
        let collector = SwitchStatusCollector::new();
        let profile = collector.build_switch_profile();
        let data: serde_json::Value =
            serde_json::from_str(&profile.os_sys_cap).unwrap();
        assert_eq!(data["service_name"], SWITCH_SERVICE_NAME);
        assert_eq!(data["characteristic_key"], SWITCH_STATUS);
        let switches = data["switches"].as_array().unwrap();
        assert_eq!(switches.len(), KNOWN_SWITCH_FLAGS.len());
    }

    #[test]
    fn test_switch_flag_as_str() {
        assert_eq!(SwitchFlag::KeyMouseEdgeCrossing.as_str(), "KeyMouseEdgeCrossing");
        assert_eq!(SwitchFlag::DistributedPasteboard.as_str(), "DistributedPasteboard");
        assert_eq!(SwitchFlag::DcShareSwitch.as_str(), "DcShareSwitch");
        assert_eq!(SwitchFlag::WifiDisplayService.as_str(), "WifiDisplayService");
        assert_eq!(SwitchFlag::DistributedSuperManager.as_str(), "DistributedSuperManager");
    }
}
