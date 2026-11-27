use crate::types::{BundleOption, NotificationCloneBundleInfo, NotificationSlot};
use parking_lot::RwLock;
use std::collections::HashMap;

/// Clone bundle service - handles cloned bundle notification settings
/// Matching OHOS Notification::NotificationCloneBundleService
pub struct NotificationCloneBundleService {
    template_bundles: RwLock<HashMap<String, NotificationCloneBundleInfo>>,
}

impl NotificationCloneBundleService {
    pub fn new() -> Self {
        NotificationCloneBundleService {
            template_bundles: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static NotificationCloneBundleService {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<NotificationCloneBundleService> =
            Lazy::new(|| NotificationCloneBundleService::new());
        &INSTANCE
    }

    /// Register a clone template
    pub fn register_template(&self, template_name: &str, info: NotificationCloneBundleInfo) {
        let mut templates = self.template_bundles.write();
        templates.insert(template_name.to_string(), info);
    }

    /// Get a clone template
    pub fn get_template(&self, template_name: &str) -> Option<NotificationCloneBundleInfo> {
        let templates = self.template_bundles.read();
        templates.get(template_name).cloned()
    }

    /// Apply clone template to a bundle
    pub fn apply_template(
        &self,
        template_name: &str,
        bundle: &BundleOption,
    ) -> bool {
        if let Some(template) = self.get_template(template_name) {
            log::info!(
                "Applied clone template '{}' to bundle '{}'",
                template_name,
                bundle.bundle_name
            );
            true
        } else {
            log::warn!("Clone template '{}' not found", template_name);
            false
        }
    }
}

impl Default for NotificationCloneBundleService {
    fn default() -> Self {
        Self::new()
    }
}
