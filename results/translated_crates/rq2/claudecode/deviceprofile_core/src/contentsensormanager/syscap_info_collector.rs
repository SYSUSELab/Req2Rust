// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: syscap_info_collector.h / .cpp
//
// SyscapInfoCollector — collects system capability information.
// Gathers osSysCap, osApiLevel, osType, devType, and other
// system capability-related fields.

use std::sync::atomic::{AtomicBool, Ordering};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::DeviceProfile;

use super::collector::Collector;

/// Default OS type value for HarmonyOS
const DEFAULT_OS_TYPE: i32 = 10;

/// Default OS API level for current target
const DEFAULT_OS_API_LEVEL: i32 = 12;

/// System capability definition for basic distributed capability
const SYSCAP_DISTRIBUTED_BASE: &str = "SystemCapability.DistributedHardware.DeviceProfile";

/// SyscapInfoCollector collects OS-level system capability information.
///
/// In HarmonyOS, system capabilities (SysCaps) define what features and APIs
/// a device supports. This collector gathers osSysCap (the system capability
/// string), osApiLevel, osType, and devType from the device.
pub struct SyscapInfoCollector {
    initialized: AtomicBool,
}

impl SyscapInfoCollector {
    /// Create a new SyscapInfoCollector.
    pub fn new() -> Self {
        Self {
            initialized: AtomicBool::new(false),
        }
    }

    /// Check whether the collector has been initialized.
    pub fn is_initialized(&self) -> bool {
        self.initialized.load(Ordering::SeqCst)
    }

    /// Build a system capability device profile.
    fn build_syscap_profile(&self) -> DeviceProfile {
        let os_sys_cap = self.query_os_sys_cap();
        let os_api_level = self.query_os_api_level();
        let os_type = self.query_os_type();
        let dev_type = self.query_dev_type();

        let mut profile = DeviceProfile::default();
        profile.device_id = "local_device".to_string();
        profile.device_name = "syscap_info".to_string();
        profile.os_sys_cap = os_sys_cap;
        profile.os_api_level = os_api_level;
        profile.os_type = os_type;
        profile.dev_type = dev_type;

        debug!(
            "SyscapInfoCollector: os_type = {}, api_level = {}, dev_type = {}",
            os_type, os_api_level, profile.dev_type
        );

        profile
    }

    /// Query the OS system capability string.
    ///
    /// In the full implementation this reads the actual device syscap
    /// from system properties or the osSysCap system parameter.
    fn query_os_sys_cap(&self) -> String {
        // Build a comprehensive syscap string for a typical OHOS device.
        // In production, this would be read from the system properties.
        let syscaps = vec![
            SYSCAP_DISTRIBUTED_BASE,
            "SystemCapability.Communication.SoftBus.Core",
            "SystemCapability.DistributedHardware.DeviceManager",
            "SystemCapability.DistributedHardware.Input",
            "SystemCapability.Multimedia.Camera.Core",
            "SystemCapability.Multimedia.Audio.Core",
            "SystemCapability.Multimedia.MediaCore",
            "SystemCapability.Multimedia.Image.Core",
            "SystemCapability.Graphic.Graphic2D",
            "SystemCapability.Window.SessionManager",
            "SystemCapability.BundleManager.BundleFramework",
            "SystemCapability.Ability.AbilityRuntime.Core",
            "SystemCapability.Ability.AbilityRuntime.Fa",
            "SystemCapability.Security.AccessToken",
            "SystemCapability.Security.CryptoFramework",
            "SystemCapability.Security.DeviceAuth",
            "SystemCapability.Account.OsAccount",
            "SystemCapability.Notification.CommonEvent",
            "SystemCapability.MiscServices.Pasteboard",
            "SystemCapability.MiscServices.Time",
            "SystemCapability.MiscServices.InputMethodFramework",
            "SystemCapability.Telephony.CoreService",
            "SystemCapability.Telephony.CallManager",
            "SystemCapability.Location.Location.Core",
            "SystemCapability.Sensors.Sensor",
            "SystemCapability.PowerManager.BatteryManager",
            "SystemCapability.Startup.SystemInfo",
        ];

        syscaps.join(",")
    }

    /// Query the OS API level.
    ///
    /// In the full implementation this reads from the build
    /// configuration or system property `hw_sc.build.os.apiversion`.
    fn query_os_api_level(&self) -> i32 {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("os_api_level") {
                Ok(val) => val.parse::<i32>().unwrap_or(DEFAULT_OS_API_LEVEL),
                Err(_) => DEFAULT_OS_API_LEVEL,
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            DEFAULT_OS_API_LEVEL
        }
    }

    /// Query the OS type.
    ///
    /// OS type 10 = HarmonyOS (OpenHarmony).
    /// In the full implementation this is read from system properties.
    fn query_os_type(&self) -> i32 {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("os_type") {
                Ok(val) => val.parse::<i32>().unwrap_or(DEFAULT_OS_TYPE),
                Err(_) => DEFAULT_OS_TYPE,
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            DEFAULT_OS_TYPE
        }
    }

    /// Query the device type string.
    ///
    /// Returns one of: "PHONE", "PAD", "TV", "CAR", "WATCH", "PC", "2IN1".
    fn query_dev_type(&self) -> String {
        #[cfg(feature = "datashare")]
        {
            use crate::datashare::SettingsDataManager;
            match SettingsDataManager::instance().get_value("dev_type") {
                Ok(val) if !val.is_empty() => val,
                _ => self.detect_dev_type_from_hardware(),
            }
        }
        #[cfg(not(feature = "datashare"))]
        {
            self.detect_dev_type_from_hardware()
        }
    }

    /// Attempt to detect device type from available hardware/system information.
    fn detect_dev_type_from_hardware(&self) -> String {
        // In production this would check hardware characteristics:
        // - screen size/density to differentiate phone vs tablet
        // - presence of telephony for phone vs tablet
        // - specific hardware flags for TV/Car/Watch/PC
        //
        // Default to "PHONE" as the most common device type.
        "PHONE".to_string()
    }
}

impl Default for SyscapInfoCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for SyscapInfoCollector {
    fn init(&self) -> DpResult<()> {
        if self.initialized.load(Ordering::SeqCst) {
            warn!("SyscapInfoCollector: already initialized");
            return Ok(());
        }
        info!("SyscapInfoCollector: init begin");

        // In the original C++, this initializes the syscap query subsystem.
        // System capabilities are typically static and read-only, so
        // initialization is minimal.

        self.initialized.store(true, Ordering::SeqCst);
        info!("SyscapInfoCollector: init succeeded");
        Ok(())
    }

    fn uninit(&self) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            warn!("SyscapInfoCollector: not initialized");
            return Ok(());
        }
        info!("SyscapInfoCollector: uninit begin");

        self.initialized.store(false, Ordering::SeqCst);
        info!("SyscapInfoCollector: uninit succeeded");
        Ok(())
    }

    fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        if !self.initialized.load(Ordering::SeqCst) {
            error!("SyscapInfoCollector: collect called before init");
            return Err(DpError::ContentSensorManagerInitFail);
        }

        info!("SyscapInfoCollector: collecting syscap info");

        let profile = self.build_syscap_profile();
        device_profiles.push(profile);

        info!(
            "SyscapInfoCollector: collected successfully, total profiles: {}",
            device_profiles.len()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syscap_info_collector_init_uninit() {
        let collector = SyscapInfoCollector::new();
        assert!(!collector.is_initialized());

        assert!(collector.init().is_ok());
        assert!(collector.is_initialized());

        assert!(collector.uninit().is_ok());
        assert!(!collector.is_initialized());
    }

    #[test]
    fn test_syscap_info_collector_collect() {
        let collector = SyscapInfoCollector::new();
        let _ = collector.init();

        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_ok());
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].device_name, "syscap_info");

        let _ = collector.uninit();
    }

    #[test]
    fn test_syscap_profile_fields() {
        let collector = SyscapInfoCollector::new();
        let profile = collector.build_syscap_profile();
        assert!(!profile.os_sys_cap.is_empty(), "os_sys_cap should not be empty");
        assert!(profile.os_sys_cap.contains(SYSCAP_DISTRIBUTED_BASE),
            "os_sys_cap should contain the distributed device profile syscap");
        assert!(profile.os_api_level > 0);
        assert!(profile.os_type > 0);
        assert!(!profile.dev_type.is_empty());
    }

    #[test]
    fn test_syscap_collect_before_init() {
        let collector = SyscapInfoCollector::new();
        let mut profiles = Vec::new();
        let result = collector.collect(&mut profiles);
        assert!(result.is_err());
    }
}
