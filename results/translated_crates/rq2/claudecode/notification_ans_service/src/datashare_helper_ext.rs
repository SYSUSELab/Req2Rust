use std::collections::HashMap;
use parking_lot::Mutex;

/// Extended data share helper
/// Matching OHOS Notification::AdvancedDatashareHelperExt
pub struct AdvancedDatashareHelperExt {
    extended_data: Mutex<HashMap<String, String>>,
}

impl AdvancedDatashareHelperExt {
    pub fn new() -> Self {
        AdvancedDatashareHelperExt {
            extended_data: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static AdvancedDatashareHelperExt {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<AdvancedDatashareHelperExt> =
            Lazy::new(|| AdvancedDatashareHelperExt::new());
        &INSTANCE
    }

    /// Get a value from extended data share
    pub fn get_value(&self, key: &str) -> Option<String> {
        self.extended_data.lock().get(key).cloned()
    }

    /// Set a value in extended data share
    pub fn set_value(&self, key: &str, value: &str) {
        self.extended_data.lock().insert(key.to_string(), value.to_string());
    }

    /// Query multiple values by key prefix
    pub fn query_by_prefix(&self, prefix: &str) -> HashMap<String, String> {
        self.extended_data.lock()
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

impl Default for AdvancedDatashareHelperExt {
    fn default() -> Self {
        Self::new()
    }
}
