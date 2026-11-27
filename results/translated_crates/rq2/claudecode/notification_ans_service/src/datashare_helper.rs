use parking_lot::Mutex;
use std::collections::HashMap;

/// Data share helper - wraps OHOS data share subsystem
/// Matching OHOS Notification::AdvancedDatashareHelper
pub struct AdvancedDatashareHelper {
    is_data_share_ready: Mutex<bool>,
    cached_values: Mutex<HashMap<String, String>>,
}

impl AdvancedDatashareHelper {
    pub fn new() -> Self {
        AdvancedDatashareHelper {
            is_data_share_ready: Mutex::new(false),
            cached_values: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static AdvancedDatashareHelper {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<AdvancedDatashareHelper> =
            Lazy::new(|| AdvancedDatashareHelper::new());
        &INSTANCE
    }

    /// Set whether data share is ready
    pub fn set_is_data_share_ready(&self, ready: bool) {
        let mut state = self.is_data_share_ready.lock();
        *state = ready;
        log::info!("Data share ready state set to: {}", ready);
    }

    /// Check if data share is ready
    pub fn is_data_share_ready(&self) -> bool {
        *self.is_data_share_ready.lock()
    }

    /// Get a shared value by key
    pub fn get_value(&self, key: &str) -> Option<String> {
        let cache = self.cached_values.lock();
        cache.get(key).cloned()
    }

    /// Set a shared value by key
    pub fn set_value(&self, key: &str, value: &str) {
        let mut cache = self.cached_values.lock();
        cache.insert(key.to_string(), value.to_string());
    }

    /// Remove a shared value by key
    pub fn remove_value(&self, key: &str) {
        let mut cache = self.cached_values.lock();
        cache.remove(key);
    }

    /// Query settings data - check if specific settings data is available
    pub fn query_settings_data(&self, key: &str) -> Option<String> {
        self.get_value(key)
    }
}

impl Default for AdvancedDatashareHelper {
    fn default() -> Self {
        Self::new()
    }
}

/// Set data share ready (convenience function)
pub fn set_is_data_share_ready(ready: bool) {
    AdvancedDatashareHelper::get_instance().set_is_data_share_ready(ready);
}
