use std::collections::HashMap;
use parking_lot::RwLock;

/// Notification configuration parser
/// Matching OHOS Notification::NotificationConfigParse
pub struct NotificationConfigParse {
    configs: RwLock<HashMap<String, String>>,
}

impl NotificationConfigParse {
    pub fn new() -> Self {
        NotificationConfigParse {
            configs: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static NotificationConfigParse {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<NotificationConfigParse> =
            Lazy::new(|| NotificationConfigParse::new());
        &INSTANCE
    }

    /// Parse configuration from JSON
    pub fn parse_config(&self, json: &str) -> Result<(), String> {
        let configs: HashMap<String, String> =
            serde_json::from_str(json).map_err(|e| format!("Parse error: {}", e))?;

        let mut store = self.configs.write();
        for (key, value) in configs {
            store.insert(key, value);
        }

        log::info!("Config parsed: {} entries", store.len());
        Ok(())
    }

    /// Get a configuration value
    pub fn get_config(&self, key: &str, default: &str) -> String {
        let store = self.configs.read();
        store.get(key).cloned().unwrap_or_else(|| default.to_string())
    }

    /// Get a boolean configuration value
    pub fn get_bool_config(&self, key: &str, default: bool) -> bool {
        let store = self.configs.read();
        store
            .get(key)
            .map(|v| v == "true" || v == "1")
            .unwrap_or(default)
    }

    /// Get an integer configuration value
    pub fn get_int_config(&self, key: &str, default: i32) -> i32 {
        let store = self.configs.read();
        store
            .get(key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// Set a configuration value
    pub fn set_config(&self, key: &str, value: &str) {
        let mut store = self.configs.write();
        store.insert(key.to_string(), value.to_string());
    }

    /// Clear all configurations
    pub fn clear(&self) {
        let mut store = self.configs.write();
        store.clear();
    }
}

impl Default for NotificationConfigParse {
    fn default() -> Self {
        Self::new()
    }
}
