// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: system_info_collector.h / .cpp
//
// SystemInfoCollector — collects basic system information.
// Gathers device name, manufacture name, device model, storage,
// OS version, MAC addresses (BLE/BR/SLE/WiFi), firmware/hardware/
// software versions, protocol type, and setup type.

use std::sync::atomic::{AtomicBool, Ordering};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::DeviceProfile;

use super::collector::Collector;

/// Default device name when not available
const DEFAULT_DEVICE_NAME: &str = "HarmonyOS Device";
/// Default manufacture name
const DEFAULT_MANUFACTURE_NAME: &str = "Huawei";
/// Default device model
const DEFAULT_DEVICE_MODEL: &str = "ALN-AL00";
/// Default storage capacity in bytes (128 GB)
const DEFAULT_STORAGE_CAPACITY: i64 = 128 * 1024 * 1024 * 1024;
/// Default OS version
const DEFAULT_OS_VERSION: &str = "4.0.0";
/// Default protocol type
const DEFAULT_PROT_TYPE: i32 = 1;
/// Default setup type
const DEFAULT_SETUP_TYPE: i32 = 0;

/// SystemInfoCollector collects basic system-level information about the
/// local device.
///
/// In HarmonyOS, this collector gathers:
/// - Device identification (name, model, manufacture, serial number)
/// - Hardware identifiers (MAC addresses for BLE/BR/SLE/WiFi)
/// - Version information (OS version, firmware/hardware/software version)
/// - Storage and configuration data (protocol type, setup type)
pub struct SystemInfoCollector {
    initialized: AtomicBool,
}

impl SystemInfoCollector {
    /// Create a new SystemInfoCollector.
    pub fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
        }
    }

    /// Check whether the collector has been initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    /// Build a system info device profile containing all collected fields.
    fn build_system_info_profile(&self) -> DeviceProfile {
        let mut profile = DeviceProfile::default();

        // Device identification
        profile.device_id = self.query_device_id();
        profile.device_name = self.query_device_name();
        profile.manufacture_name = self.query_manufacture_name();
        profile.device_model = self.query_device_model();
        profile.dev_type = self.query_device_type();
        profile.product_id = self.query_product_id();
        profile.product_name = self.query_product_name();
        profile.sub_product_id = self.query_sub_product_id();
        profile.internal_model = self.query_internal_model();
        profile.sn = self.query_sn();
        profile.manu = self.query_manu();
        profile.hiv = self.query_hiv();

        // Storage
        profile.storage_capability = self.query_storage_capability();

        // OS version
        profile.os_version = self.query_os_version();

        // MAC addresses
        profile.mac = self.query_wifi_mac();
        profile.ble_mac = self.query_ble_mac();
        profile.br_mac = self.query_br_mac();
        profile.sle_mac = self.query_sle_mac();

        // Version information (firmware/hardware/software version)
        profile.fwv = self.query_firmware_version();
        profile.hwv = self.query_hardware_version();
        profile.swv = self.query_software_version();

        // Protocol and setup type
        profile.prot_type = self.query_protocol_type();
        profile.setup_type = self.query_setup_type();

        // Account / wise device fields
        profile.account_id = self.query_account_id();
        profile.wise_user_id = self.query_wise_user_id();
        profile.wise_device_id = self.query_wise_device_id();

        // User defaults
        profile.user_id = 0;
        profile.is_multi_user = false;

        debug!(
            "SystemInfoCollector: device_name={}, model={}, os_version={}",
            profile.device_name, profile.device_model, profile.os_version
        );

        profile
    }

    // ------------------------------------------------------------------
    // Query methods — each maps to a system property or datashare key
    // ------------------------------------------------------------------

    fn query_device_id(&self) -> String {
        self.get_system_property("device_id", "local_device")
    }

    fn query_device_name(&self) -> String {
        self.get_system_property("device_name", DEFAULT_DEVICE_NAME)
    }

    fn query_manufacture_name(&self) -> String {
        self.get_system_property("manufacture_name", DEFAULT_MANUFACTURE_NAME)
    }

    fn query_device_model(&self) -> String {
        self.get_system_property("device_model", DEFAULT_DEVICE_MODEL)
    }

    fn query_device_type(&self) -> String {
        self.get_system_property("dev_type", "PHONE")
    }

    fn query_product_id(&self) -> String {
        self.get_system_property("product_id", "")
    }

    fn query_product_name(&self) -> String {
        self.get_system_property("product_name", "")
    }

    fn query_sub_product_id(&self) -> String {
        self.get_system_property("sub_product_id", "")
    }

    fn query_internal_model(&self) -> String {
        self.get_system_property("internal_model", "")
    }

    fn query_sn(&self) -> String {
        self.get_system_property("sn", "")
    }

    fn query_manu(&self) -> String {
        self.get_system_property("manu", DEFAULT_MANUFACTURE_NAME)
    }

    fn query_hiv(&self) -> String {
        // HIV = Hardware Identification Value
        self.get_system_property("hiv", "")
    }

    fn query_storage_capability(&self) -> i64 {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("storage_capability") {
                Ok(val) => val.parse::<i64>().unwrap_or(DEFAULT_STORAGE_CAPACITY),
                Err(_) => DEFAULT_STORAGE_CAPACITY,
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            DEFAULT_STORAGE_CAPACITY
        }
    }

    fn query_os_version(&self) -> String {
        self.get_system_property("os_version", DEFAULT_OS_VERSION)
    }

    fn query_wifi_mac(&self) -> String {
        self.get_system_property("wifi_mac", "02:00:00:00:00:00")
    }

    fn query_ble_mac(&self) -> String {
        self.get_system_property("ble_mac", "02:00:00:00:00:01")
    }

    fn query_br_mac(&self) -> String {
        self.get_system_property("br_mac", "02:00:00:00:00:02")
    }

    fn query_sle_mac(&self) -> String {
        self.get_system_property("sle_mac", "02:00:00:00:00:03")
    }

    fn query_firmware_version(&self) -> String {
        self.get_system_property("firmware_version", "1.0.0")
    }

    fn query_hardware_version(&self) -> String {
        self.get_system_property("hardware_version", "1.0")
    }

    fn query_software_version(&self) -> String {
        self.get_system_property("software_version", "1.0.0")
    }

    fn query_protocol_type(&self) -> i32 {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("prot_type") {
                Ok(val) => val.parse::<i32>().unwrap_or(DEFAULT_PROT_TYPE),
                Err(_) => DEFAULT_PROT_TYPE,
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            DEFAULT_PROT_TYPE
        }
    }

    fn query_setup_type(&self) -> i32 {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("setup_type") {
                Ok(val) => val.parse::<i32>().unwrap_or(DEFAULT_SETUP_TYPE),
                Err(_) => DEFAULT_SETUP_TYPE,
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            DEFAULT_SETUP_TYPE
        }
    }

    fn query_account_id(&self) -> String {
        self.get_system_property("account_id", "")
    }

    fn query_wise_user_id(&self) -> String {
        self.get_system_property("wise_user_id", "")
    }

    fn query_wise_device_id(&self) -> String {
        self.get_system_property("wise_device_id", "")
    }

    /// Helper to read a system property value with a default fallback.
    ///
    /// In the full OHOS implementation this would call
    /// `SystemPropertiesHelper::GetString(key, default_value)`
    /// or query the datashare SettingsDataManager.
    fn get_system_property(&self, key: &str, default: &str) -> String {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value(key) {
                Ok(val) if !val.is_empty() => val,
                _ => {
                    debug!(
                        "SystemInfoCollector: property '{}' not found, using default: '{}'",
                        key, default
                    );
                    default.to_string()
                }
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            let _ = key;
            default.to_string()
        }
    }
}

impl Default for SystemInfoCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for SystemInfoCollector {
    fn init(&self) -> DpResult<()> {
        if self.initialized.load(Ordering::SeqCst) {
            warn!("SystemInfoCollector: already initialized");
            return Ok(());
        }
        info!("SystemInfoCollector: init begin");

        // In the original C++, this initializes the SystemInfo subsystem:
        // - Opens the system properties helper
        // - Initializes the device info query subsystem
        // - Queries static information once

        self.initialized.store(true, Ordering::SeqCst);
        info!("SystemInfoCollector: init succeeded");
        Ok(())
    }

    fn uninit(&self) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            warn!("SystemInfoCollector: not initialized");
            return Ok(());
        }
        info!("SystemInfoCollector: uninit begin");

        self.initialized.store(false, Ordering::SeqCst);
        info!("SystemInfoCollector: uninit succeeded");
        Ok(())
    }

    fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            error!("SystemInfoCollector: collect called before init");
            return Err(DpError::ContentSensorManagerInitFail);
        }

        info!("SystemInfoCollector: collecting system info");

        let profile = self.build_system_info_profile();
        device_profiles.push(profile);

        info!(
            "SystemInfoCollector: collected successfully, total profiles: {}",
            device_profiles.len()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_info_collector_init_uninit() {
        let collector = SystemInfoCollector::new();
        assert!(!collector.is_initialized());

        assert!(collector.init().is_ok());
        assert!(collector.is_initialized());

        assert!(collector.uninit().is_ok());
        assert!(!collector.is_initialized());
    }

    #[test]
    fn test_system_info_collector_collect() {
        let collector = SystemInfoCollector::new();
        let _ = collector.init();

        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_ok());
        assert_eq!(profiles.len(), 1);

        let profile = &profiles[0];
        assert!(!profile.device_name.is_empty());
        assert!(!profile.manufacture_name.is_empty());
        assert!(!profile.device_model.is_empty());
        assert!(profile.storage_capability > 0);
        assert!(!profile.os_version.is_empty());

        let _ = collector.uninit();
    }

    #[test]
    fn test_system_info_profile_all_fields() {
        let collector = SystemInfoCollector::new();
        let profile = collector.build_system_info_profile();

        // Verify all major fields are populated
        assert!(!profile.device_id.is_empty());
        assert!(!profile.device_name.is_empty());
        assert!(!profile.manufacture_name.is_empty());
        assert!(!profile.device_model.is_empty());
        assert!(!profile.os_version.is_empty());
        assert!(!profile.fwv.is_empty());
        assert!(!profile.hwv.is_empty());
        assert!(!profile.swv.is_empty());
        assert!(!profile.mac.is_empty());
        assert!(!profile.ble_mac.is_empty());
        assert!(!profile.br_mac.is_empty());
        assert!(!profile.sle_mac.is_empty());
        assert!(profile.prot_type >= 0);
        assert!(profile.setup_type >= 0);
    }

    #[test]
    fn test_system_info_collect_before_init() {
        let collector = SystemInfoCollector::new();
        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_err());
    }
}
