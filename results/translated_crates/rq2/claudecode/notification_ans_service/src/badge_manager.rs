use crate::error::{AnsError, AnsResult};

/// Badge manager - manages notification badge state
/// Matching OHOS badge manager
pub struct BadgeManager {
    enabled: parking_lot::Mutex<bool>,
}

impl BadgeManager {
    pub fn new() -> Self {
        BadgeManager {
            enabled: parking_lot::Mutex::new(true),
        }
    }

    pub fn get_instance() -> &'static BadgeManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<BadgeManager> = Lazy::new(|| BadgeManager::new());
        &INSTANCE
    }

    /// Set badge number
    pub fn set_badge_number(&self, bundle_name: &str, uid: i32, num: i32) -> AnsResult<()> {
        log::info!(
            "Badge number set: bundle={}, uid={}, num={}",
            bundle_name,
            uid,
            num
        );
        Ok(())
    }

    /// Get badge number
    pub fn get_badge_number(&self, bundle_name: &str, uid: i32) -> i32 {
        0
    }

    /// Set badge enabled state
    pub fn set_enabled(&self, enabled: bool) {
        let mut state = self.enabled.lock();
        *state = enabled;
    }

    /// Check if badge is enabled
    pub fn is_enabled(&self) -> bool {
        *self.enabled.lock()
    }

    /// Clear all badges
    pub fn clear_all(&self) {
        log::info!("All badges cleared");
    }
}

impl Default for BadgeManager {
    fn default() -> Self {
        Self::new()
    }
}
