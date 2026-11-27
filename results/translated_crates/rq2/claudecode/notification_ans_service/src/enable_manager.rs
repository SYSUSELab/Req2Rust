use crate::error::AnsResult;
use crate::types::BundleOption;
use std::collections::HashSet;
use parking_lot::RwLock;

/// Enable manager - manages notification enable/disable state
/// Matching OHOS enable manager
pub struct EnableManager {
    disabled_bundles: RwLock<HashSet<String>>,
    system_disabled: RwLock<bool>,
}

impl EnableManager {
    pub fn new() -> Self {
        EnableManager {
            disabled_bundles: RwLock::new(HashSet::new()),
            system_disabled: RwLock::new(false),
        }
    }

    pub fn get_instance() -> &'static EnableManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<EnableManager> = Lazy::new(|| EnableManager::new());
        &INSTANCE
    }

    /// Enable notifications for a bundle
    pub fn enable_bundle(&self, bundle_option: &BundleOption) -> AnsResult<()> {
        let mut disabled = self.disabled_bundles.write();
        disabled.remove(&bundle_option.bundle_name);
        log::info!(
            "Notifications enabled for bundle: {}",
            bundle_option.bundle_name
        );
        Ok(())
    }

    /// Disable notifications for a bundle
    pub fn disable_bundle(&self, bundle_option: &BundleOption) -> AnsResult<()> {
        let mut disabled = self.disabled_bundles.write();
        disabled.insert(bundle_option.bundle_name.clone());
        log::info!(
            "Notifications disabled for bundle: {}",
            bundle_option.bundle_name
        );
        Ok(())
    }

    /// Check if bundle notifications are enabled
    pub fn is_bundle_enabled(&self, bundle_name: &str) -> bool {
        let disabled = self.disabled_bundles.read();
        !disabled.contains(bundle_name)
    }

    /// Enable all notifications system-wide
    pub fn enable_all(&self) {
        let mut disabled = self.disabled_bundles.write();
        disabled.clear();
        *self.system_disabled.write() = false;
    }

    /// Disable all notifications system-wide
    pub fn disable_all(&self) {
        *self.system_disabled.write() = true;
    }

    /// Check if system notifications are enabled
    pub fn is_system_enabled(&self) -> bool {
        !*self.system_disabled.read()
    }

    /// Get all disabled bundles
    pub fn get_disabled_bundles(&self) -> Vec<String> {
        self.disabled_bundles.read().iter().cloned().collect()
    }
}

impl Default for EnableManager {
    fn default() -> Self {
        Self::new()
    }
}
