use crate::error::AnsResult;
use crate::types::BundleOption;
use parking_lot::Mutex;
use std::collections::HashMap;

/// Bundle manager helper - wraps OHOS bundle manager service calls
/// Matching OHOS Notification::BundleManagerHelper
pub struct BundleManagerHelper {
    // Cache for bundle name lookups
    bundle_name_cache: Mutex<HashMap<i32, String>>,
    // Cache for system app checks
    system_app_cache: Mutex<HashMap<i32, bool>>,
    // Cache for bundle info
    bundle_info_cache: Mutex<HashMap<String, BundleInfo>>,
}

#[derive(Debug, Clone)]
pub struct BundleInfo {
    pub name: String,
    pub uid: i32,
    pub is_system_app: bool,
    pub api_compatible: bool,
}

impl BundleManagerHelper {
    pub fn new() -> Self {
        BundleManagerHelper {
            bundle_name_cache: Mutex::new(HashMap::new()),
            system_app_cache: Mutex::new(HashMap::new()),
            bundle_info_cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static BundleManagerHelper {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<BundleManagerHelper> =
            Lazy::new(|| BundleManagerHelper::new());
        &INSTANCE
    }

    /// Get bundle name by UID
    pub fn get_bundle_name_by_uid(&self, uid: i32) -> String {
        // Check cache first
        {
            let cache = self.bundle_name_cache.lock();
            if let Some(name) = cache.get(&uid) {
                return name.clone();
            }
        }

        // In OHOS, calls IBundleMgr::GetNameForUid
        // Default: generate synthetic name
        let name = format!("app_{}", uid);
        let mut cache = self.bundle_name_cache.lock();
        cache.insert(uid, name.clone());
        name
    }

    /// Check if the caller is a system app
    pub fn is_system_app(&self, uid: i32) -> bool {
        let cache = self.system_app_cache.lock();
        if let Some(&is_sys) = cache.get(&uid) {
            return is_sys;
        }
        // System apps have UID < 10000 in OHOS
        uid < 10000
    }

    /// Check API compatibility
    pub fn check_api_compatibility(&self, bundle_option: &BundleOption) -> bool {
        let cache = self.bundle_info_cache.lock();
        let key = format!("{}_{}", bundle_option.bundle_name, bundle_option.uid);
        cache
            .get(&key)
            .map(|info| info.api_compatible)
            .unwrap_or(true)
    }

    /// Check API compatibility by bundle name and uid
    pub fn check_api_compatibility_by_name_uid(
        &self,
        bundle_name: &str,
        uid: i32,
    ) -> bool {
        let cache = self.bundle_info_cache.lock();
        let key = format!("{}_{}", bundle_name, uid);
        cache
            .get(&key)
            .map(|info| info.api_compatible)
            .unwrap_or(true)
    }

    /// Get default UID by bundle name
    pub fn get_default_uid_by_bundle_name(
        &self,
        bundle: &str,
        user_id: i32,
    ) -> i32 {
        // In OHOS, calls bundle manager for UID lookup
        // For Rust, return synthetic UID
        if bundle.is_empty() {
            return -1;
        }
        // Default: generate deterministic UID from bundle name hash
        bundle.bytes().fold(10000i32, |acc, b| acc.wrapping_add(b as i32))
    }

    /// Get default UID by bundle name with app index
    pub fn get_default_uid_by_bundle_name_with_index(
        &self,
        bundle: &str,
        user_id: i32,
        app_index: i32,
    ) -> i32 {
        let base = self.get_default_uid_by_bundle_name(bundle, user_id);
        base + app_index
    }

    /// Get bundle info by bundle name
    pub fn get_bundle_info_by_bundle_name(
        &self,
        bundle: &str,
        user_id: i32,
    ) -> Option<BundleInfo> {
        let cache = self.bundle_info_cache.lock();
        cache.get(bundle).cloned()
    }

    /// Set bundle info (for testing/initialization)
    pub fn set_bundle_info(&self, bundle_name: &str, info: BundleInfo) {
        let mut cache = self.bundle_info_cache.lock();
        cache.insert(bundle_name.to_string(), info);
    }
}

impl Default for BundleManagerHelper {
    fn default() -> Self {
        Self::new()
    }
}
