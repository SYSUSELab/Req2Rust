use crate::error::AnsResult;
use crate::types::BundleOption;
use std::collections::HashMap;
use parking_lot::RwLock;

/// Silent reminder manager
/// Matching OHOS silent reminder manager
pub struct SilentReminderManager {
    silent_bundles: RwLock<HashMap<String, bool>>,
}

impl SilentReminderManager {
    pub fn new() -> Self {
        SilentReminderManager {
            silent_bundles: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static SilentReminderManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<SilentReminderManager> =
            Lazy::new(|| SilentReminderManager::new());
        &INSTANCE
    }

    /// Set silent reminder enabled for a bundle
    pub fn set_enabled(&self, bundle_option: &BundleOption, enabled: bool) -> AnsResult<()> {
        let mut bundles = self.silent_bundles.write();
        bundles.insert(bundle_option.bundle_name.clone(), enabled);
        log::info!(
            "Silent reminder {} for bundle: {}",
            if enabled { "enabled" } else { "disabled" },
            bundle_option.bundle_name
        );
        Ok(())
    }

    /// Check if silent reminder is enabled for a bundle
    pub fn is_enabled(&self, bundle_name: &str) -> bool {
        let bundles = self.silent_bundles.read();
        bundles.get(bundle_name).copied().unwrap_or(false)
    }

    /// Get all silent bundles
    pub fn get_silent_bundles(&self) -> Vec<String> {
        self.silent_bundles.read()
            .iter()
            .filter(|(_, &enabled)| enabled)
            .map(|(name, _)| name.clone())
            .collect()
    }
}

impl Default for SilentReminderManager {
    fn default() -> Self {
        Self::new()
    }
}
