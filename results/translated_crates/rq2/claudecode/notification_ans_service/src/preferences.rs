use crate::constants::SwitchState;
use crate::error::{AnsError, AnsResult};
use crate::types::{
    BundleOption, DoNotDisturbDate, DoNotDisturbProfile, NotificationCloneBundleInfo,
    NotificationDisable, NotificationSlot, DistributedBundleOption,
};
use crate::preferences_database::NotificationPreferencesDatabase;
use crate::preferences_info::{NotificationPreferencesInfo, BundleInfo};
use parking_lot::Mutex;
use std::collections::HashSet;

/// Notification preferences - manages notification settings
/// Matching OHOS Notification::NotificationPreferences
pub struct NotificationPreferences {
    preferences_info: Mutex<NotificationPreferencesInfo>,
    preferences_db: Option<NotificationPreferencesDatabase>,
    is_cached_mirror_notification_enabled: Mutex<bool>,
    mirror_notification_enabled_status: Mutex<Vec<String>>,
}

impl NotificationPreferences {
    pub fn new() -> Self {
        NotificationPreferences {
            preferences_info: Mutex::new(NotificationPreferencesInfo::new()),
            preferences_db: None,
            is_cached_mirror_notification_enabled: Mutex::new(false),
            mirror_notification_enabled_status: Mutex::new(Vec::new()),
        }
    }

    pub fn get_instance() -> std::sync::Arc<NotificationPreferences> {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<std::sync::Arc<NotificationPreferences>> =
            Lazy::new(|| std::sync::Arc::new(NotificationPreferences::new()));
        INSTANCE.clone()
    }

    pub fn init_database(&mut self) {
        self.preferences_db = Some(NotificationPreferencesDatabase::new());
    }

    // ---- Slot Management ----

    pub fn add_notification_slots(
        &self,
        bundle_option: &BundleOption,
        slots: &[NotificationSlot],
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        let bundle_info = info.get_or_create_bundle(bundle_option);

        for slot in slots {
            bundle_info.add_slot(slot.clone());
        }

        // Persist to DB if available
        if let Some(ref db) = self.preferences_db {
            let bundle_key = Self::generate_bundle_key(bundle_option);
            db.put_slots_to_disturbe_db(&bundle_key, bundle_option.uid, slots)?;
        }

        Ok(())
    }

    pub fn add_notification_bundle_property(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.get_or_create_bundle(bundle_option);

        if let Some(ref db) = self.preferences_db {
            let bundle_key = Self::generate_bundle_key(bundle_option);
            db.put_bundle_to_disturbe_db(&bundle_key, bundle_option)?;
        }

        Ok(())
    }

    pub fn remove_notification_slot(
        &self,
        bundle_option: &BundleOption,
        slot_type: i32,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle_mut(bundle_option) {
            bundle_info.remove_slot(slot_type);
        }

        Ok(())
    }

    pub fn remove_notification_all_slots(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.remove_bundle(bundle_option);
        Ok(())
    }

    pub fn remove_notification_for_bundle(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.remove_bundle(bundle_option);

        if let Some(ref db) = self.preferences_db {
            let bundle_key = Self::generate_bundle_key(bundle_option);
            db.remove_bundle_from_disturbe_db(&bundle_key, bundle_option.uid)?;
        }

        Ok(())
    }

    pub fn update_notification_slots(
        &self,
        bundle_option: &BundleOption,
        slots: &[NotificationSlot],
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        let bundle_info = info.get_or_create_bundle(bundle_option);

        for slot in slots {
            bundle_info.update_slot(slot.clone());
        }

        Ok(())
    }

    pub fn get_notification_slot(
        &self,
        bundle_option: &BundleOption,
        slot_type: i32,
    ) -> AnsResult<NotificationSlot> {
        let info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle(bundle_option) {
            bundle_info
                .get_slot(slot_type)
                .cloned()
                .ok_or(AnsError::SlotNotFound)
        } else {
            Err(AnsError::BundleNotFound)
        }
    }

    pub fn get_notification_all_slots(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<Vec<NotificationSlot>> {
        let info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle(bundle_option) {
            Ok(bundle_info.get_all_slots())
        } else {
            Ok(Vec::new())
        }
    }

    pub fn get_notification_slots_num_for_bundle(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<u64> {
        let info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle(bundle_option) {
            Ok(bundle_info.get_slot_count() as u64)
        } else {
            Ok(0)
        }
    }

    // ---- Badge Management ----

    pub fn is_show_badge(&self, bundle_option: &BundleOption) -> AnsResult<bool> {
        let info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle(bundle_option) {
            Ok(bundle_info.show_badge)
        } else {
            Ok(true) // Default: show badge
        }
    }

    pub fn set_show_badge(&self, bundle_option: &BundleOption, enable: bool) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        let bundle_info = info.get_or_create_bundle(bundle_option);
        bundle_info.show_badge = enable;
        Ok(())
    }

    pub fn get_total_badge_nums(&self, bundle_option: &BundleOption) -> AnsResult<i32> {
        let info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle(bundle_option) {
            Ok(bundle_info.badge_total_num)
        } else {
            Ok(0)
        }
    }

    pub fn set_total_badge_nums(&self, bundle_option: &BundleOption, num: i32) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        let bundle_info = info.get_or_create_bundle(bundle_option);
        bundle_info.badge_total_num = num;
        Ok(())
    }

    // ---- Importance ----

    pub fn get_importance(&self, bundle_option: &BundleOption) -> AnsResult<i32> {
        let info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle(bundle_option) {
            Ok(bundle_info.importance)
        } else {
            Ok(3) // Default: LEVEL_DEFAULT
        }
    }

    pub fn set_importance(&self, bundle_option: &BundleOption, importance: i32) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        let bundle_info = info.get_or_create_bundle(bundle_option);
        bundle_info.importance = importance;
        Ok(())
    }

    // ---- Slot Flags ----

    pub fn get_notification_slot_flags_for_bundle(
        &self,
        bundle_name: &str,
        uid: i32,
    ) -> AnsResult<u32> {
        let info = self.preferences_info.lock();
        let bundle_opt = BundleOption::new(bundle_name.to_string(), uid);
        if let Some(bundle_info) = info.get_bundle(&bundle_opt) {
            Ok(bundle_info.slot_flags)
        } else {
            Ok(crate::constants::DEFAULT_SLOT_FLAGS)
        }
    }

    pub fn set_notification_slot_flags_for_bundle(
        &self,
        bundle_option: &BundleOption,
        slot_flags: u32,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        let bundle_info = info.get_or_create_bundle(bundle_option);
        bundle_info.slot_flags = slot_flags;
        Ok(())
    }

    // ---- Notification Enabled ----

    pub fn get_notifications_enabled_for_bundle(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<SwitchState> {
        let info = self.preferences_info.lock();
        if let Some(bundle_info) = info.get_bundle(bundle_option) {
            Ok(bundle_info.enabled)
        } else {
            Ok(SwitchState::Enabled) // Default: enabled
        }
    }

    pub fn set_notifications_enabled_for_bundle(
        &self,
        bundle_option: &BundleOption,
        state: SwitchState,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        let bundle_info = info.get_or_create_bundle(bundle_option);
        bundle_info.enabled = state;
        Ok(())
    }

    pub fn get_notifications_enabled(&self, user_id: i32) -> AnsResult<bool> {
        let info = self.preferences_info.lock();
        Ok(info.is_all_notifications_enabled(user_id))
    }

    pub fn set_notifications_enabled(&self, user_id: i32, enabled: bool) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_all_notifications_enabled(user_id, enabled);
        Ok(())
    }

    // ---- Do Not Disturb ----

    pub fn get_do_not_disturb_date(
        &self,
        user_id: i32,
    ) -> AnsResult<DoNotDisturbDate> {
        let info = self.preferences_info.lock();
        info.get_do_not_disturb_date(user_id)
            .cloned()
            .ok_or(AnsError::ConfigNotFound)
    }

    pub fn set_do_not_disturb_date(
        &self,
        user_id: i32,
        date: DoNotDisturbDate,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_do_not_disturb_date(user_id, date);
        Ok(())
    }

    pub fn add_do_not_disturb_profiles(
        &self,
        user_id: i32,
        profiles: &[DoNotDisturbProfile],
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        for profile in profiles {
            info.add_do_not_disturb_profile(user_id, profile.clone());
        }
        Ok(())
    }

    pub fn remove_do_not_disturb_profiles(
        &self,
        user_id: i32,
        profiles: &[DoNotDisturbProfile],
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        for profile in profiles {
            info.remove_do_not_disturb_profile(user_id, &profile.id);
        }
        Ok(())
    }

    pub fn get_do_not_disturb_profile(
        &self,
        profile_id: i64,
        user_id: i32,
    ) -> AnsResult<DoNotDisturbProfile> {
        let info = self.preferences_info.lock();
        info.get_do_not_disturb_profile(user_id, profile_id)
            .cloned()
            .ok_or(AnsError::ConfigNotFound)
    }

    // ---- Agent Relationship ----

    pub fn is_agent_relationship(
        &self,
        agent_bundle_name: &str,
        source_bundle_name: &str,
    ) -> bool {
        let info = self.preferences_info.lock();
        info.is_agent_relationship(agent_bundle_name, source_bundle_name)
    }

    pub fn get_additional_config(&self, key: &str) -> String {
        let info = self.preferences_info.lock();
        info.get_additional_config(key)
            .map(|s| s.to_string())
            .unwrap_or_default()
    }

    // ---- Distributed ----

    pub fn set_distributed_enabled_by_bundle(
        &self,
        bundle_option: &BundleOption,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_distributed_enabled_for_bundle(bundle_option, device_type, enabled);
        Ok(())
    }

    pub fn set_distributed_bundle_option(
        &self,
        bundles: &[DistributedBundleOption],
        device_type: &str,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        for bundle in bundles {
            let bo = BundleOption::new(bundle.bundle_name.clone(), bundle.uid);
            info.set_distributed_enabled_for_bundle(&bo, device_type, bundle.enabled);
        }
        Ok(())
    }

    pub fn set_silent_reminder_enabled(
        &self,
        bundle_option: &BundleOption,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_silent_reminder_enabled(bundle_option, enabled);
        Ok(())
    }

    pub fn is_silent_reminder_enabled(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<bool> {
        let info = self.preferences_info.lock();
        Ok(info.is_silent_reminder_enabled(bundle_option))
    }

    pub fn is_smart_reminder_enabled(&self, device_type: &str) -> AnsResult<bool> {
        let info = self.preferences_info.lock();
        Ok(info.is_smart_reminder_enabled(device_type))
    }

    pub fn set_smart_reminder_enabled(
        &self,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_smart_reminder_enabled(device_type, enabled);
        Ok(())
    }

    pub fn is_distributed_enabled_by_bundle(
        &self,
        bundle_option: &BundleOption,
        device_type: &str,
    ) -> AnsResult<bool> {
        let info = self.preferences_info.lock();
        Ok(info.is_distributed_enabled_for_bundle(bundle_option, device_type))
    }

    pub fn set_distributed_enabled(
        &self,
        device_type: &str,
        enabled: SwitchState,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_distributed_enabled(device_type, enabled);
        Ok(())
    }

    pub fn is_distributed_enabled(
        &self,
        device_type: &str,
    ) -> AnsResult<SwitchState> {
        let info = self.preferences_info.lock();
        Ok(info.is_distributed_enabled(device_type))
    }

    // ---- Distributed Auth ----

    pub fn get_distributed_auth_status(
        &self,
        device_type: &str,
        device_id: &str,
        target_user_id: i32,
    ) -> AnsResult<bool> {
        let info = self.preferences_info.lock();
        Ok(info.get_distributed_auth_status(device_type, device_id, target_user_id))
    }

    pub fn set_distributed_auth_status(
        &self,
        device_type: &str,
        device_id: &str,
        target_user_id: i32,
        is_auth: bool,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_distributed_auth_status(device_type, device_id, target_user_id, is_auth);
        Ok(())
    }

    // ---- Distributed by Slot ----

    pub fn set_distributed_enabled_by_slot(
        &self,
        slot_type: i32,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_distributed_enabled_by_slot(slot_type, device_type, enabled);
        Ok(())
    }

    pub fn is_distributed_enabled_by_slot(
        &self,
        slot_type: i32,
        device_type: &str,
    ) -> AnsResult<bool> {
        let info = self.preferences_info.lock();
        Ok(info.is_distributed_enabled_by_slot(slot_type, device_type))
    }

    // ---- Bundle Sound Permission ----

    pub fn get_bundle_sound_permission(
        &self,
    ) -> (bool, HashSet<String>) {
        let info = self.preferences_info.lock();
        info.get_bundle_sound_permission()
    }

    // ---- Disable Notification ----

    pub fn set_disable_notification_info(
        &self,
        disable_info: &NotificationDisable,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_disable_notification_info(disable_info.clone());
        Ok(())
    }

    pub fn get_disable_notification_info(&self) -> NotificationDisable {
        let info = self.preferences_info.lock();
        info.get_disable_notification_info().clone()
    }

    // ---- Clone Bundle Info ----

    pub fn get_all_clone_bundles_info(
        &self,
        user_id: i32,
    ) -> Vec<NotificationCloneBundleInfo> {
        let info = self.preferences_info.lock();
        info.get_all_clone_bundles_info(user_id)
    }

    pub fn update_clone_bundle_info(
        &self,
        user_id: i32,
        clone_info: &NotificationCloneBundleInfo,
    ) {
        let mut info = self.preferences_info.lock();
        info.update_clone_bundle_info(user_id, clone_info.clone());
    }

    // ---- Hash Code Rule ----

    pub fn set_hash_code_rule(&self, uid: i32, rule_type: u32) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_hash_code_rule(uid, rule_type);
        Ok(())
    }

    pub fn get_hash_code_rule(&self, uid: i32) -> u32 {
        let info = self.preferences_info.lock();
        info.get_hash_code_rule(uid)
    }

    // ---- Kiosk Mode ----

    pub fn set_kiosk_mode_status(&self, is_kiosk_mode: bool) {
        let mut info = self.preferences_info.lock();
        info.set_kiosk_mode(is_kiosk_mode);
    }

    pub fn is_kiosk_mode(&self) -> bool {
        let info = self.preferences_info.lock();
        info.is_kiosk_mode()
    }

    pub fn get_kiosk_app_trust_list(&self) -> Vec<String> {
        let info = self.preferences_info.lock();
        info.get_kiosk_app_trust_list()
    }

    // ---- Distributed Device List ----

    pub fn set_distributed_device_list(
        &self,
        device_types: &[String],
        user_id: i32,
    ) -> AnsResult<()> {
        let mut info = self.preferences_info.lock();
        info.set_distributed_device_list(device_types, user_id);
        Ok(())
    }

    pub fn get_distributed_device_list(&self) -> AnsResult<Vec<String>> {
        let info = self.preferences_info.lock();
        Ok(info.get_distributed_device_list())
    }

    // ---- Helpers ----

    fn generate_bundle_key(bundle_option: &BundleOption) -> String {
        format!("{}_{}", bundle_option.bundle_name, bundle_option.uid)
    }
}
