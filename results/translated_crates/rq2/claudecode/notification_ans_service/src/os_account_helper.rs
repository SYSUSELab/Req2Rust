use parking_lot::Mutex;

/// OS Account manager helper - wraps OHOS OS account service calls
/// Matching OHOS Notification::OsAccountManagerHelper
pub struct OsAccountManagerHelper {
    current_active_user: Mutex<i32>,
}

impl OsAccountManagerHelper {
    pub fn new() -> Self {
        OsAccountManagerHelper {
            current_active_user: Mutex::new(0), // Default user 0
        }
    }

    pub fn get_instance() -> &'static OsAccountManagerHelper {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<OsAccountManagerHelper> =
            Lazy::new(|| OsAccountManagerHelper::new());
        &INSTANCE
    }

    /// Get the current active user ID
    pub fn get_current_active_user_id(&self) -> i32 {
        *self.current_active_user.lock()
    }

    /// Set the current active user ID
    pub fn set_current_active_user_id(&self, user_id: i32) {
        let mut current = self.current_active_user.lock();
        *current = user_id;
    }

    /// Check if a user ID is a system user
    pub fn is_system_user(user_id: i32) -> bool {
        user_id == 0 || user_id == 100
    }

    /// Get all active user IDs
    pub fn get_active_user_ids(&self) -> Vec<i32> {
        // In OHOS, queries OS account service
        vec![0] // Default: only user 0
    }

    /// Check if user exists
    pub fn is_user_exists(&self, user_id: i32) -> bool {
        user_id >= 0
    }
}

impl Default for OsAccountManagerHelper {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if a user ID is a system user (convenience function)
pub fn is_system_user(user_id: i32) -> bool {
    OsAccountManagerHelper::is_system_user(user_id)
}
