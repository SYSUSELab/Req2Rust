// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: content_sensor_manager_utils.h / collector.h / collector.cpp
//
// Abstract base trait for content sensor collectors.
// CollectorManager manages a collection of collectors.

use std::sync::{Arc, Mutex};

use log::{info, warn, error};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::DeviceProfile;

/// Abstract base trait for all content sensor collectors.
///
/// Each collector is responsible for gathering a specific category
/// of device profile data (e.g., system info, switch status, DMS info).
pub trait Collector: Send + Sync {
    /// Initialize the collector. Called once during ContentSensorManager::init().
    fn init(&self) -> DpResult<()>;

    /// Uninitialize the collector. Called once during ContentSensorManager::uninit().
    /// Returns Ok(()) even if already uninitialized.
    fn uninit(&self) -> DpResult<()>;

    /// Collect device profile data and append results into `device_profiles`.
    /// May be called multiple times (e.g., on device online events).
    fn collect(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()>;
}

/// Manager that holds and orchestrates a list of collectors.
///
/// Provides batch init/uninit/collect operations over all registered collectors.
pub struct CollectorManager {
    collectors: Mutex<Vec<Arc<dyn Collector>>>,
}

impl CollectorManager {
    /// Create a new empty CollectorManager.
    pub fn new() -> Self {
        Self {
            collectors: Mutex::new(Vec::new()),
        }
    }

    /// Register a collector. The collector is appended to the internal list.
    /// Registration should happen before `init_all()` is called.
    pub fn register(&self, collector: Arc<dyn Collector>) {
        let mut collectors = self.collectors.lock().unwrap();
        collectors.push(collector);
        info!(
            "CollectorManager: registered collector, total count: {}",
            collectors.len()
        );
    }

    /// Initialize all registered collectors.
    /// Stops on the first error, returning it immediately.
    pub fn init_all(&self) -> DpResult<()> {
        let collectors = self.collectors.lock().unwrap();
        info!(
            "CollectorManager: initializing {} collectors",
            collectors.len()
        );
        for (i, collector) in collectors.iter().enumerate() {
            if let Err(e) = collector.init() {
                error!(
                    "CollectorManager: collector {} init failed: {:?}",
                    i, e
                );
                return Err(e);
            }
        }
        info!("CollectorManager: all collectors initialized successfully");
        Ok(())
    }

    /// Uninitialize all registered collectors in reverse order.
    /// Errors are logged but do not stop the uninitialization of remaining collectors.
    pub fn uninit_all(&self) -> DpResult<()> {
        let collectors = self.collectors.lock().unwrap();
        info!(
            "CollectorManager: uninitializing {} collectors",
            collectors.len()
        );
        let mut last_error: Option<DpError> = None;
        for (i, collector) in collectors.iter().rev().enumerate() {
            if let Err(e) = collector.uninit() {
                error!(
                    "CollectorManager: collector {} uninit failed: {:?}",
                    i, e
                );
                last_error = Some(e);
            }
        }
        match last_error {
            Some(e) => Err(e),
            None => {
                info!("CollectorManager: all collectors uninitialized successfully");
                Ok(())
            }
        }
    }

    /// Collect device profiles from all registered collectors.
    /// Results are accumulated across all collectors. Errors from individual
    /// collectors are logged but collection continues with remaining collectors.
    pub fn collect_all(&self, device_profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
        let collectors = self.collectors.lock().unwrap();
        info!(
            "CollectorManager: collecting from {} collectors",
            collectors.len()
        );
        let mut last_error: Option<DpError> = None;
        for (i, collector) in collectors.iter().enumerate() {
            match collector.collect(device_profiles) {
                Ok(()) => {
                    info!(
                        "CollectorManager: collector {} collected successfully, total profiles: {}",
                        i,
                        device_profiles.len()
                    );
                }
                Err(e) => {
                    warn!(
                        "CollectorManager: collector {} collect failed: {:?}",
                        i, e
                    );
                    last_error = Some(e);
                }
            }
        }
        match last_error {
            Some(e) => Err(e),
            None => {
                info!(
                    "CollectorManager: collection complete, total profiles: {}",
                    device_profiles.len()
                );
                Ok(())
            }
        }
    }

    /// Get the number of registered collectors.
    pub fn count(&self) -> usize {
        self.collectors.lock().unwrap().len()
    }
}

impl Default for CollectorManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct MockCollector {
        name: &'static str,
        init_called: AtomicBool,
        uninit_called: AtomicBool,
    }

    impl MockCollector {
        fn new(name: &'static str) -> Self {
            Self {
                name,
                init_called: AtomicBool::new(false),
                uninit_called: AtomicBool::new(false),
            }
        }
    }

    impl Collector for MockCollector {
        fn init(&self) -> DpResult<()> {
            self.init_called.store(true, Ordering::SeqCst);
            Ok(())
        }

        fn uninit(&self) -> DpResult<()> {
            self.uninit_called.store(true, Ordering::SeqCst);
            Ok(())
        }

        fn collect(&self, profiles: &mut Vec<DeviceProfile>) -> DpResult<()> {
            profiles.push(DeviceProfile {
                device_name: self.name.to_string(),
                ..Default::default()
            });
            Ok(())
        }
    }

    #[test]
    fn test_collector_manager_register_and_init() {
        let mgr = CollectorManager::new();
        let c = Arc::new(MockCollector::new("test"));
        mgr.register(c.clone());
        assert_eq!(mgr.count(), 1);
        assert!(mgr.init_all().is_ok());
        assert!(c.init_called.load(Ordering::SeqCst));
    }

    #[test]
    fn test_collector_manager_collect() {
        let mgr = CollectorManager::new();
        let c = Arc::new(MockCollector::new("test-device"));
        mgr.register(c);
        let _ = mgr.init_all();
        let mut profiles = Vec::new();
        assert!(mgr.collect_all(&mut profiles).is_ok());
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].device_name, "test-device");
    }

    #[test]
    fn test_collector_manager_uninit() {
        let mgr = CollectorManager::new();
        let c = Arc::new(MockCollector::new("test"));
        mgr.register(c.clone());
        let _ = mgr.init_all();
        assert!(mgr.uninit_all().is_ok());
        assert!(c.uninit_called.load(Ordering::SeqCst));
    }
}
