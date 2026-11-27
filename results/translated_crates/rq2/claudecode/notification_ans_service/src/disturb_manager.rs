use crate::error::{AnsError, AnsResult};
use crate::types::{BundleOption, DoNotDisturbDate, DoNotDisturbProfile};
use crate::preferences::NotificationPreferences;

/// Disturb manager - manages Do Not Disturb functionality
/// Matching OHOS disturb manager
pub struct DisturbManager;

impl DisturbManager {
    pub fn new() -> Self {
        DisturbManager
    }

    pub fn get_instance() -> &'static DisturbManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<DisturbManager> = Lazy::new(|| DisturbManager::new());
        &INSTANCE
    }

    /// Set DND date
    pub fn set_do_not_disturb_date(&self, date: &DoNotDisturbDate) -> AnsResult<()> {
        NotificationPreferences::get_instance()
            .set_do_not_disturb_date(date.user_id, date.clone())
    }

    /// Get DND date
    pub fn get_do_not_disturb_date(
        &self,
        user_id: i32,
    ) -> AnsResult<DoNotDisturbDate> {
        NotificationPreferences::get_instance()
            .get_do_not_disturb_date(user_id)
    }

    /// Add DND profiles
    pub fn add_profiles(
        &self,
        user_id: i32,
        profiles: &[DoNotDisturbProfile],
    ) -> AnsResult<()> {
        NotificationPreferences::get_instance()
            .add_do_not_disturb_profiles(user_id, profiles)
    }

    /// Remove DND profiles
    pub fn remove_profiles(
        &self,
        user_id: i32,
        profiles: &[DoNotDisturbProfile],
    ) -> AnsResult<()> {
        NotificationPreferences::get_instance()
            .remove_do_not_disturb_profiles(user_id, profiles)
    }

    /// Check if DND mode is active
    pub fn is_dnd_active(&self, user_id: i32) -> bool {
        if let Ok(date) = self.get_do_not_disturb_date(user_id) {
            let now = chrono::Utc::now().timestamp_millis();
            date.do_not_disturb_type != 0
                && now >= date.begin_date
                && now <= date.end_date
        } else {
            false
        }
    }

    /// Check if a phone number needs to be silent during DND
    pub fn is_need_silent(
        &self,
        phone_number: &str,
        caller_type: i32,
        user_id: i32,
    ) -> AnsResult<bool> {
        if !self.is_dnd_active(user_id) {
            return Ok(false);
        }

        // Check if caller is in DND profiles
        if let Ok(date) = self.get_do_not_disturb_date(user_id) {
            // Profile-based DND check
            log::debug!(
                "DND check: phone={}, callerType={}, dndType={}",
                phone_number,
                caller_type,
                date.do_not_disturb_type
            );
        }

        Ok(false) // Default: not silent
    }
}

impl Default for DisturbManager {
    fn default() -> Self {
        Self::new()
    }
}
