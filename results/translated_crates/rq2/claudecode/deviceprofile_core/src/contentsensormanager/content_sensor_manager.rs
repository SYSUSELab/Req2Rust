// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: content_sensor_manager.h / content_sensor_manager.cpp (~142 lines C++)
//
// ContentSensorManager singleton. Manages a list of content sensor collectors
// and orchestrates content sensing — collecting device profile data from
// multiple sources (system info, switch status, DMS, pasteboard, syscap,
// collaboration info).

use std::sync::{Arc, Mutex};

use log::{info, warn, error};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::DeviceProfile;

use super::collector::{Collector, CollectorManager};

/// Singleton instance
static INSTANCE: OnceCell<ContentSensorManager> = OnceCell::new();

/// ContentSensorManager manages a list of content sensor collectors and
/// orchestrates content sensing. It creates and initializes all known
/// collector types on `init()`, and iterates them on `collect()`.
pub struct ContentSensorManager {
    /// Manager holding all registered collectors
    collector_manager: CollectorManager,
    /// Flag indicating whether the manager has been initialized
    is_inited: Mutex<bool>,
}

impl ContentSensorManager {
    /// Get the global singleton instance.
    pub fn instance() -> &'static ContentSensorManager {
        INSTANCE.get_or_init(|| ContentSensorManager::new())
    }

    /// Create a new ContentSensorManager. Registers all collector types.
    fn new() -> Self {
        let mgr = Self {
            collector_manager: CollectorManager::new(),
            is_inited: Mutex::new(false),
        };
        // Register all collector types at construction time.
        // The actual init/collection happens in init()/collect().
        mgr.register_collectors();
        mgr
    }

    /// Create and register all collector instances.
    fn register_collectors(&self) {
        use super::collaboration_info_collector::CollaborationInfoCollector;
        use super::dms_info_collector::DmsInfoCollector;
        use super::pasteboard_info_collector::PasteboardInfoCollector;
        use super::switch_status_collector::SwitchStatusCollector;
        use super::syscap_info_collector::SyscapInfoCollector;
        use super::system_info_collector::SystemInfoCollector;

        info!("ContentSensorManager: registering all collectors");

        // Register CollaborationInfoCollector
        let collaboration_collector: Arc<dyn Collector> =
            Arc::new(CollaborationInfoCollector::new());
        self.collector_manager.register(collaboration_collector);

        // Register DmsInfoCollector
        let dms_collector: Arc<dyn Collector> =
            Arc::new(DmsInfoCollector::new());
        self.collector_manager.register(dms_collector);

        // Register PasteboardInfoCollector
        let pasteboard_collector: Arc<dyn Collector> =
            Arc::new(PasteboardInfoCollector::new());
        self.collector_manager.register(pasteboard_collector);

        // Register SwitchStatusCollector
        let switch_collector: Arc<dyn Collector> =
            Arc::new(SwitchStatusCollector::new());
        self.collector_manager.register(switch_collector);

        // Register SyscapInfoCollector
        let syscap_collector: Arc<dyn Collector> =
            Arc::new(SyscapInfoCollector::new());
        self.collector_manager.register(syscap_collector);

        // Register SystemInfoCollector
        let system_collector: Arc<dyn Collector> =
            Arc::new(SystemInfoCollector::new());
        self.collector_manager.register(system_collector);

        info!(
            "ContentSensorManager: registered {} collectors",
            self.collector_manager.count()
        );
    }

    /// Initialize the ContentSensorManager and all its collectors.
    ///
    /// Initializes all registered collectors. If any collector fails to
    /// initialize, returns the error immediately. Safe to call multiple
    /// times — subsequent calls after a successful init are no-ops.
    pub fn init(&self) -> DpResult<()> {
        let mut is_inited = self.is_inited.lock().unwrap();
        if *is_inited {
            warn!("ContentSensorManager: already initialized, skipping");
            return Ok(());
        }

        info!("ContentSensorManager: init begin");
        match self.collector_manager.init_all() {
            Ok(()) => {
                *is_inited = true;
                info!("ContentSensorManager: init succeeded");
                Ok(())
            }
            Err(e) => {
                error!("ContentSensorManager: init failed: {:?}", e);
                Err(e)
            }
        }
    }

    /// Uninitialize the ContentSensorManager and all its collectors.
    ///
    /// Uninitializes all collectors in reverse registration order.
    /// Safe to call multiple times — subsequent calls after uninit are no-ops.
    pub fn uninit(&self) -> DpResult<()> {
        let mut is_inited = self.is_inited.lock().unwrap();
        if !*is_inited {
            warn!("ContentSensorManager: not initialized, skipping uninit");
            return Ok(());
        }

        info!("ContentSensorManager: uninit begin");
        match self.collector_manager.uninit_all() {
            Ok(()) => {
                *is_inited = false;
                info!("ContentSensorManager: uninit succeeded");
                Ok(())
            }
            Err(e) => {
                // Mark as uninited even on partial failure
                *is_inited = false;
                error!("ContentSensorManager: uninit failed: {:?}", e);
                Err(e)
            }
        }
    }

    /// Collect device profiles from all registered collectors.
    ///
    /// Iterates over all collectors, calling `collect()` on each.
    /// Results are accumulated into the provided `device_profiles` vector.
    /// Collection from individual collectors that fail is skipped with
    /// a warning, but the overall collection continues.
    pub fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        let is_inited = self.is_inited.lock().unwrap();
        if !*is_inited {
            error!("ContentSensorManager: collect called before init");
            return Err(DpError::ContentSensorManagerInitFail);
        }
        drop(is_inited);

        info!("ContentSensorManager: collect begin");
        self.collector_manager.collect_all(device_profiles)
    }

    /// Called when a device comes online. Re-collects content sensor data
    /// and returns the updated device profiles.
    ///
    /// In the original C++, this is triggered by the softbus device online
    /// event and causes all collectors to re-gather their data.
    pub fn on_device_online(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        info!("ContentSensorManager: on_device_online triggered");
        self.collect(device_profiles)
    }

    /// Check whether the manager has been initialized.
    pub fn is_initialized(&self) -> bool {
        *self.is_inited.lock().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_sensor_manager_singleton() {
        let mgr1 = ContentSensorManager::instance();
        let mgr2 = ContentSensorManager::instance();
        assert!(std::ptr::eq(mgr1, mgr2));
    }

    #[test]
    fn test_init_and_uninit() {
        let mgr = ContentSensorManager::instance();
        // Init
        let result = mgr.init();
        assert!(result.is_ok());
        assert!(mgr.is_initialized());

        // Double init should be no-op
        let result = mgr.init();
        assert!(result.is_ok());

        // Uninit
        let result = mgr.uninit();
        assert!(result.is_ok());
        assert!(!mgr.is_initialized());

        // Double uninit should be no-op
        let result = mgr.uninit();
        assert!(result.is_ok());
    }

    #[test]
    fn test_collect_without_init_returns_error() {
        // Ensure uninit state first
        let mgr = ContentSensorManager::instance();
        let _ = mgr.uninit();

        let mut profiles = Vec::new();
        let result = mgr.collect(&mut profiles);
        assert!(result.is_err());
    }

    #[test]
    fn test_collect_gathers_profiles() {
        let mgr = ContentSensorManager::instance();
        let _ = mgr.uninit();
        let _ = mgr.init();

        let mut profiles = Vec::new();
        let result = mgr.collect(&mut profiles);
        assert!(result.is_ok());
        // Each collector should produce at least one profile
        assert!(profiles.len() >= 4,
            "Expected at least 4 profiles from collectors, got {}",
            profiles.len());

        let _ = mgr.uninit();
    }
}
