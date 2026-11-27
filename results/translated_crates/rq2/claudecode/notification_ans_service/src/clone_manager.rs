use crate::types::{BundleOption, NotificationCloneBundleInfo, NotificationSlot};
use parking_lot::RwLock;
use std::collections::HashMap;

/// Notification clone manager - manages bundle clone operations
/// Matching OHOS Notification::NotificationCloneManager
pub struct NotificationCloneManager {
    clone_bundles: RwLock<HashMap<String, NotificationCloneBundleInfo>>,
}

impl NotificationCloneManager {
    pub fn new() -> Self {
        NotificationCloneManager {
            clone_bundles: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static NotificationCloneManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<NotificationCloneManager> =
            Lazy::new(|| NotificationCloneManager::new());
        &INSTANCE
    }

    /// Update clone bundle info
    pub fn update_clone_bundle_info(
        &self,
        clone_bundle_info: &NotificationCloneBundleInfo,
    ) {
        let mut bundles = self.clone_bundles.write();
        bundles.insert(
            clone_bundle_info.bundle_name.clone(),
            clone_bundle_info.clone(),
        );
        log::info!(
            "Clone bundle info updated: {}",
            clone_bundle_info.bundle_name
        );
    }

    /// Update clone bundle info for enable/disable
    pub fn update_clone_bundle_info_for_enable(
        &self,
        clone_info: &NotificationCloneBundleInfo,
        bundle: &BundleOption,
    ) {
        let mut bundles = self.clone_bundles.write();
        if let Some(existing) = bundles.get_mut(&clone_info.bundle_name) {
            existing.enabled = clone_info.enabled;
        } else {
            bundles.insert(
                clone_info.bundle_name.clone(),
                clone_info.clone(),
            );
        }
        log::info!(
            "Clone bundle enable updated: {}, enabled={}",
            bundle.bundle_name,
            clone_info.enabled
        );
    }

    /// Update clone bundle info for slots
    pub fn update_clone_bundle_info_for_slot(
        &self,
        clone_info: &NotificationCloneBundleInfo,
        bundle: &BundleOption,
    ) {
        let mut bundles = self.clone_bundles.write();
        if let Some(existing) = bundles.get_mut(&clone_info.bundle_name) {
            existing.slot_info = clone_info.slot_info.clone();
        }
        log::info!(
            "Clone bundle slot updated: {}",
            bundle.bundle_name
        );
    }

    /// Update clone bundle info for silent reminder
    pub fn update_clone_bundle_info_for_silent_reminder(
        &self,
        clone_info: &NotificationCloneBundleInfo,
        bundle: &BundleOption,
    ) {
        let mut bundles = self.clone_bundles.write();
        if let Some(existing) = bundles.get_mut(&clone_info.bundle_name) {
            existing.silent_reminder_enabled = clone_info.silent_reminder_enabled;
        }
        log::info!(
            "Clone bundle silent reminder updated: {}",
            bundle.bundle_name
        );
    }

    /// Get clone bundle info
    pub fn get_clone_bundle_info(
        &self,
        bundle_name: &str,
    ) -> Option<NotificationCloneBundleInfo> {
        let bundles = self.clone_bundles.read();
        bundles.get(bundle_name).cloned()
    }

    /// Get all clone bundles
    pub fn get_all_clone_bundles(&self) -> Vec<NotificationCloneBundleInfo> {
        let bundles = self.clone_bundles.read();
        bundles.values().cloned().collect()
    }

    /// Remove clone bundle info
    pub fn remove_clone_bundle_info(&self, bundle_name: &str) {
        let mut bundles = self.clone_bundles.write();
        bundles.remove(bundle_name);
    }
}

impl Default for NotificationCloneManager {
    fn default() -> Self {
        Self::new()
    }
}
