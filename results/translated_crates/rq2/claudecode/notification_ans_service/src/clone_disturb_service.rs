use crate::types::DoNotDisturbProfile;
use parking_lot::RwLock;
use std::collections::HashMap;

/// Clone disturb service - handles cloned DND settings
/// Matching OHOS Notification::NotificationCloneDisturbService
pub struct NotificationCloneDisturbService {
    profiles: RwLock<HashMap<i64, DoNotDisturbProfile>>,
}

impl NotificationCloneDisturbService {
    pub fn new() -> Self {
        NotificationCloneDisturbService {
            profiles: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static NotificationCloneDisturbService {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<NotificationCloneDisturbService> =
            Lazy::new(|| NotificationCloneDisturbService::new());
        &INSTANCE
    }

    /// Add a cloned DND profile
    pub fn add_profile(&self, profile: DoNotDisturbProfile) {
        let mut profiles = self.profiles.write();
        profiles.insert(profile.id, profile);
    }

    /// Get a cloned DND profile
    pub fn get_profile(&self, profile_id: i64) -> Option<DoNotDisturbProfile> {
        let profiles = self.profiles.read();
        profiles.get(&profile_id).cloned()
    }

    /// Remove a cloned DND profile
    pub fn remove_profile(&self, profile_id: i64) {
        let mut profiles = self.profiles.write();
        profiles.remove(&profile_id);
    }

    /// Get all cloned DND profiles
    pub fn get_all_profiles(&self) -> Vec<DoNotDisturbProfile> {
        let profiles = self.profiles.read();
        profiles.values().cloned().collect()
    }
}

impl Default for NotificationCloneDisturbService {
    fn default() -> Self {
        Self::new()
    }
}
