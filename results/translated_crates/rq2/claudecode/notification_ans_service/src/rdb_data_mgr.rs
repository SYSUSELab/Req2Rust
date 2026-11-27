use crate::constants::{
    NOTIFICATION_RDB_PATH, NOTIFICATION_RDB_NAME, NOTIFICATION_RDB_TABLE_NAME,
    NOTIFICATION_JOURNAL_MODE, NOTIFICATION_SYNC_MODE, NOTIFICATION_RDB_VERSION,
};
use parking_lot::Mutex;
use std::collections::HashMap;

/// RDB config for notification storage
#[derive(Debug, Clone)]
pub struct NotificationRdbConfig {
    pub db_path: String,
    pub db_name: String,
    pub table_name: String,
    pub journal_mode: String,
    pub sync_mode: String,
    pub version: i32,
}

impl Default for NotificationRdbConfig {
    fn default() -> Self {
        NotificationRdbConfig {
            db_path: NOTIFICATION_RDB_PATH.to_string(),
            db_name: NOTIFICATION_RDB_NAME.to_string(),
            table_name: NOTIFICATION_RDB_TABLE_NAME.to_string(),
            journal_mode: NOTIFICATION_JOURNAL_MODE.to_string(),
            sync_mode: NOTIFICATION_SYNC_MODE.to_string(),
            version: NOTIFICATION_RDB_VERSION,
        }
    }
}

/// Notification data manager - manages RDB storage
/// Matching OHOS Notification::NotificationDataMgr
pub struct NotificationDataMgr {
    config: NotificationRdbConfig,
    store: Mutex<HashMap<String, String>>,
    created_tables: Mutex<std::collections::HashSet<String>>,
}

impl NotificationDataMgr {
    pub fn new(config: NotificationRdbConfig) -> Self {
        NotificationDataMgr {
            config,
            store: Mutex::new(HashMap::new()),
            created_tables: Mutex::new(std::collections::HashSet::new()),
        }
    }

    /// Initialize the data manager
    pub fn init(&self) -> i32 {
        log::info!(
            "NotificationDataMgr initialized: db={}/{}",
            self.config.db_path,
            self.config.db_name
        );
        0 // ERR_OK
    }

    /// Destroy the data manager
    pub fn destroy(&self) -> i32 {
        let mut store = self.store.lock();
        store.clear();
        0
    }

    /// Insert string data
    pub fn insert_string_data(
        &self,
        key: &str,
        value: &str,
        user_id: i32,
    ) -> i32 {
        let mut store = self.store.lock();
        let full_key = self.make_key(key, user_id);
        store.insert(full_key, value.to_string());
        0
    }

    /// Insert binary data
    pub fn insert_bytes_data(
        &self,
        key: &str,
        value: &[u8],
        user_id: i32,
    ) -> i32 {
        let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, value);
        self.insert_string_data(key, &encoded, user_id)
    }

    /// Delete data by key
    pub fn delete_data(&self, key: &str, user_id: i32) -> i32 {
        let mut store = self.store.lock();
        let full_key = self.make_key(key, user_id);
        store.remove(&full_key);
        0
    }

    /// Delete batch data
    pub fn delete_batch_data(&self, keys: &[String], user_id: i32) -> i32 {
        let mut store = self.store.lock();
        for key in keys {
            let full_key = self.make_key(key, user_id);
            store.remove(&full_key);
        }
        0
    }

    /// Query string data
    pub fn query_string_data(
        &self,
        key: &str,
        user_id: i32,
    ) -> (i32, String) {
        let store = self.store.lock();
        let full_key = self.make_key(key, user_id);
        let value = store.get(&full_key).cloned().unwrap_or_default();
        (0, value)
    }

    /// Query binary data
    pub fn query_bytes_data(
        &self,
        key: &str,
        user_id: i32,
    ) -> (i32, Vec<u8>) {
        let (code, value) = self.query_string_data(key, user_id);
        if code != 0 || value.is_empty() {
            return (code, Vec::new());
        }
        let bytes = base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            &value,
        )
        .unwrap_or_default();
        (0, bytes)
    }

    /// Query data beginning with key
    pub fn query_data_begin_with_key(
        &self,
        key: &str,
        user_id: i32,
    ) -> (i32, HashMap<String, String>) {
        let store = self.store.lock();
        let prefix = self.make_key(key, user_id);
        let results: HashMap<String, String> = store
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        (0, results)
    }

    /// Query all data for a user
    pub fn query_all_data(
        &self,
        user_id: i32,
    ) -> (i32, HashMap<String, String>) {
        let store = self.store.lock();
        let prefix = format!("user_{}_", user_id);
        let results: HashMap<String, String> = store
            .iter()
            .filter(|(k, _)| k.starts_with(&prefix))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        (0, results)
    }

    /// Drop a user table
    pub fn drop_user_table(&self, user_id: i32) -> i32 {
        let mut store = self.store.lock();
        let prefix = format!("user_{}_", user_id);
        store.retain(|k, _| !k.starts_with(&prefix));
        0
    }

    fn make_key(&self, key: &str, user_id: i32) -> String {
        format!("user_{}_{}", user_id, key)
    }

    fn get_user_table_name(&self, user_id: i32) -> String {
        format!("{}_user_{}", self.config.table_name, user_id)
    }
}

impl Default for NotificationDataMgr {
    fn default() -> Self {
        Self::new(NotificationRdbConfig::default())
    }
}
