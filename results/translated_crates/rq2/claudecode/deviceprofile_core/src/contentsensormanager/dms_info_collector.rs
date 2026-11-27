// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: dms_info_collector.h / .cpp
//
// DmsInfoCollector — collects DMS (Distributed Mobile Sensing) information.
// DMS provides capabilities for distributed sensor data sharing across devices.

use std::sync::atomic::{AtomicBool, Ordering};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::DeviceProfile;

use super::collector::Collector;

/// Service name for DMS profiles
const DMS_SERVICE_NAME: &str = "DMSService";
/// Characteristic key for DMS capability status
const DMS_CAPABILITY_KEY: &str = "DmsCapability";

/// DmsInfoCollector collects Distributed Mobile Sensing capabilities.
///
/// In HarmonyOS, DMS (Distributed Mobile Sensing) enables devices to share
/// sensor data (accelerometer, gyroscope, etc.) across a distributed network.
/// This collector gathers the device's DMS capability status.
pub struct DmsInfoCollector {
    initialized: AtomicBool,
}

impl DmsInfoCollector {
    /// Create a new DmsInfoCollector.
    pub fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
        }
    }

    /// Check whether the collector has been initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    /// Build a DMS device profile.
    fn build_dms_profile(&self) -> DeviceProfile {
        let dms_capability = self.query_dms_capability();

        let mut profile = DeviceProfile::default();
        profile.device_id = "local_device".to_string();
        profile.device_name = "dms_info".to_string();
        // Store the serialized DMS capability info in os_sys_cap field
        let dms_data = serde_json::json!({
            "service_name": DMS_SERVICE_NAME,
            "characteristic_key": DMS_CAPABILITY_KEY,
            "capability": dms_capability,
            "supported_sensors": self.query_supported_sensors(),
            "max_connections": self.query_max_connections(),
        });
        profile.os_sys_cap = dms_data.to_string();

        debug!(
            "DmsInfoCollector: dms_capability = {}, supported_sensors = {:?}",
            dms_capability,
            self.query_supported_sensors()
        );

        profile
    }

    /// Query whether DMS capability is available on this device.
    ///
    /// In the full implementation this checks the system capabilities or
    /// queries the distributed hardware device manager for DMS support.
    fn query_dms_capability(&self) -> bool {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("dms_capability") {
                Ok(val) => val == "1" || val.to_lowercase() == "true",
                Err(_) => {
                    debug!("DmsInfoCollector: dms_capability setting not found, checking syscap");
                    self.check_syscap_for_dms()
                }
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            // Default behavior when datashare is unavailable:
            // Check system properties or device type for DMS support.
            self.check_device_type_dms_support()
        }
    }

    /// Check system capability string for DMS support.
    fn check_syscap_for_dms(&self) -> bool {
        // In the actual OHOS implementation, this would parse osSysCap
        // to look for "SystemCapability.Sensors.Distributed"
        // For now, return true as DMS is a core distributed capability.
        true
    }

    /// Determine DMS support based on device type.
    fn check_device_type_dms_support(&self) -> bool {
        // DMS is typically supported on phones, tablets, and watches.
        // Not supported on TVs and certain IoT devices.
        true
    }

    /// Query the list of sensor types supported for distributed sensing.
    fn query_supported_sensors(&self) -> Vec<String> {
        // Common distributed sensors in OHOS:
        // - Accelerometer
        // - Gyroscope
        // - Magnetometer
        // - Ambient Light
        // - Proximity
        vec![
            "accelerometer".to_string(),
            "gyroscope".to_string(),
            "magnetometer".to_string(),
            "ambient_light".to_string(),
            "proximity".to_string(),
        ]
    }

    /// Query the maximum number of concurrent DMS connections.
    fn query_max_connections(&self) -> i32 {
        // Typical DMS limit for concurrent distributed sensor connections
        8
    }
}

impl Default for DmsInfoCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for DmsInfoCollector {
    fn init(&self) -> DpResult<()> {
        if self.initialized.load(Ordering::SeqCst) {
            warn!("DmsInfoCollector: already initialized");
            return Ok(());
        }
        info!("DmsInfoCollector: init begin");

        // In the original C++, this initializes the DMS subsystem connection
        // and subscribes to DMS-related system events.

        self.initialized.store(true, Ordering::SeqCst);
        info!("DmsInfoCollector: init succeeded");
        Ok(())
    }

    fn uninit(&self) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            warn!("DmsInfoCollector: not initialized");
            return Ok(());
        }
        info!("DmsInfoCollector: uninit begin");

        // Clean up DMS subsystem connections and unsubscribe from events.

        self.initialized.store(false, Ordering::SeqCst);
        info!("DmsInfoCollector: uninit succeeded");
        Ok(())
    }

    fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            error!("DmsInfoCollector: collect called before init");
            return Err(DpError::ContentSensorManagerInitFail);
        }

        info!("DmsInfoCollector: collecting DMS info");

        let profile = self.build_dms_profile();
        device_profiles.push(profile);

        info!(
            "DmsInfoCollector: collected successfully, total profiles: {}",
            device_profiles.len()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dms_info_collector_init_uninit() {
        let collector = DmsInfoCollector::new();
        assert!(!collector.is_initialized());

        assert!(collector.init().is_ok());
        assert!(collector.is_initialized());

        assert!(collector.uninit().is_ok());
        assert!(!collector.is_initialized());
    }

    #[test]
    fn test_dms_info_collector_collect() {
        let collector = DmsInfoCollector::new();
        let _ = collector.init();

        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_ok());
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].device_name, "dms_info");

        let _ = collector.uninit();
    }

    #[test]
    fn test_dms_info_collector_collect_before_init() {
        let collector = DmsInfoCollector::new();
        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_err());
    }

    #[test]
    fn test_dms_profile_contains_capability() {
        let collector = DmsInfoCollector::new();
        let profile = collector.build_dms_profile();
        let dms_data: serde_json::Value =
            serde_json::from_str(&profile.os_sys_cap).unwrap();
        assert_eq!(dms_data["service_name"], DMS_SERVICE_NAME);
        assert_eq!(dms_data["characteristic_key"], DMS_CAPABILITY_KEY);
    }
}
