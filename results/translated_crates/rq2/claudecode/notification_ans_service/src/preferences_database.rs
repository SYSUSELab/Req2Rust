use crate::constants::SwitchState;
use crate::error::{AnsError, AnsResult};
use crate::types::{BundleOption, NotificationSlot, DistributedBundleOption};
use crate::preferences_info::BundleInfo;
use std::collections::HashMap;

/// Notification preferences database - persistence layer
/// Matching OHOS Notification::NotificationPreferencesDatabase
pub struct NotificationPreferencesDatabase {
    // In-memory store for now; in production this would use OHOS RDB
    store: parking_lot::Mutex<HashMap<String, String>>,
}

impl NotificationPreferencesDatabase {
    pub fn new() -> Self {
        NotificationPreferencesDatabase {
            store: parking_lot::Mutex::new(HashMap::new()),
        }
    }

    // ---- Slot Operations ----

    pub fn put_slots_to_disturbe_db(
        &self,
        bundle_key: &str,
        bundle_uid: i32,
        slots: &[NotificationSlot],
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        for slot in slots {
            let key = format!("{}_slot_{}", bundle_key, slot.slot_type);
            let value = serde_json::to_string(slot).map_err(|_| AnsError::JsonError)?;
            store.insert(key, value);
        }
        log::debug!(
            "Put {} slots to DB for bundle: {}",
            slots.len(),
            bundle_key
        );
        Ok(())
    }

    pub fn put_bundle_to_disturbe_db(
        &self,
        bundle_key: &str,
        bundle_option: &BundleOption,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("{}_bundle", bundle_key);
        let value = serde_json::to_string(bundle_option).map_err(|_| AnsError::JsonError)?;
        store.insert(key, value);
        Ok(())
    }

    pub fn put_bundle_property_to_disturbe_db(
        &self,
        bundle_info: &BundleInfo,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_props", bundle_key);
        let value = serde_json::to_string(bundle_info).map_err(|_| AnsError::JsonError)?;
        store.insert(key, value);
        Ok(())
    }

    pub fn put_show_badge(
        &self,
        bundle_info: &BundleInfo,
        enable: bool,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_show_badge", bundle_key);
        store.insert(key, enable.to_string());
        Ok(())
    }

    pub fn put_importance(
        &self,
        bundle_info: &BundleInfo,
        importance: i32,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_importance", bundle_key);
        store.insert(key, importance.to_string());
        Ok(())
    }

    pub fn put_total_badge_nums(
        &self,
        bundle_info: &BundleInfo,
        num: i32,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_badge_num", bundle_key);
        store.insert(key, num.to_string());
        Ok(())
    }

    pub fn put_notifications_enabled_for_bundle(
        &self,
        bundle_info: &BundleInfo,
        state: SwitchState,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_enabled", bundle_key);
        store.insert(key, (state as u8).to_string());
        Ok(())
    }

    pub fn put_notifications_enabled(
        &self,
        user_id: i32,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("user_{}_notif_enabled", user_id);
        store.insert(key, enabled.to_string());
        Ok(())
    }

    pub fn put_slot_flags(
        &self,
        bundle_info: &BundleInfo,
        slot_flags: i32,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_slot_flags", bundle_key);
        store.insert(key, slot_flags.to_string());
        Ok(())
    }

    pub fn put_has_popped_dialog(
        &self,
        bundle_info: &BundleInfo,
        has_popped: bool,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_popped", bundle_key);
        store.insert(key, has_popped.to_string());
        Ok(())
    }

    pub fn put_do_not_disturb_date(
        &self,
        user_id: i32,
        date: &crate::types::DoNotDisturbDate,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("user_{}_dnd_date", user_id);
        let value = serde_json::to_string(date).map_err(|_| AnsError::JsonError)?;
        store.insert(key, value);
        Ok(())
    }

    pub fn parse_from_disturbe_db(
        &self,
        _info: &mut crate::preferences_info::NotificationPreferencesInfo,
        _user_id: i32,
    ) -> AnsResult<()> {
        // In production, read all entries from the RDB store
        // For Rust implementation, preferences are loaded at startup
        Ok(())
    }

    // ---- Remove Operations ----

    pub fn remove_all_data_from_disturbe_db(&self) -> AnsResult<()> {
        let mut store = self.store.lock();
        store.clear();
        Ok(())
    }

    pub fn remove_bundle_from_disturbe_db(
        &self,
        bundle_key: &str,
        bundle_uid: i32,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let prefix = format!("{}_", bundle_key);
        store.retain(|k, _| !k.starts_with(&prefix));
        Ok(())
    }

    pub fn remove_slot_from_disturbe_db(
        &self,
        bundle_key: &str,
        slot_type: i32,
        bundle_uid: i32,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("{}_slot_{}", bundle_key, slot_type);
        store.remove(&key);
        Ok(())
    }

    pub fn remove_all_slots_from_disturbe_db(
        &self,
        bundle_key: &str,
        bundle_uid: i32,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let prefix = format!("{}_slot_", bundle_key);
        store.retain(|k, _| !k.starts_with(&prefix));
        Ok(())
    }

    pub fn remove_notification_enable(&self, user_id: i32) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("user_{}_notif_enabled", user_id);
        store.remove(&key);
        Ok(())
    }

    pub fn remove_do_not_disturb_date(&self, user_id: i32) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("user_{}_dnd_date", user_id);
        store.remove(&key);
        Ok(())
    }

    pub fn remove_ans_bundle_db_info(
        &self,
        bundle_name: &str,
        uid: i32,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let prefix = format!("{}_{}_", bundle_name, uid);
        store.retain(|k, _| !k.starts_with(&prefix));
        Ok(())
    }

    // ---- Distributed Operations ----

    pub fn put_distributed_enabled_for_bundle(
        &self,
        device_type: &str,
        bundle_info: &BundleInfo,
        enabled: bool,
    ) -> AnsResult<()> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let mut store = self.store.lock();
        let key = format!("{}_dist_{}", bundle_key, device_type);
        store.insert(key, enabled.to_string());
        Ok(())
    }

    pub fn get_distributed_enabled_for_bundle(
        &self,
        device_type: &str,
        bundle_info: &BundleInfo,
    ) -> AnsResult<bool> {
        let bundle_key = format!("{}_{}", bundle_info.bundle_name, bundle_info.uid);
        let store = self.store.lock();
        let key = format!("{}_dist_{}", bundle_key, device_type);
        Ok(store.get(&key).map(|v| v == "true").unwrap_or(false))
    }

    pub fn set_silent_reminder_enabled(
        &self,
        bundle_name: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("silent_{}", bundle_name);
        store.insert(key, enabled.to_string());
        Ok(())
    }

    pub fn is_silent_reminder_enabled(&self, bundle_name: &str) -> AnsResult<bool> {
        let store = self.store.lock();
        let key = format!("silent_{}", bundle_name);
        Ok(store.get(&key).map(|v| v == "true").unwrap_or(false))
    }

    pub fn put_distributed_enabled(
        &self,
        device_type: &str,
        enabled: SwitchState,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("dist_enabled_{}", device_type);
        store.insert(key, (enabled as u8).to_string());
        Ok(())
    }

    pub fn get_distributed_enabled(
        &self,
        device_type: &str,
    ) -> AnsResult<SwitchState> {
        let store = self.store.lock();
        let key = format!("dist_enabled_{}", device_type);
        let val = store.get(&key).map(|v| v.parse::<u8>().unwrap_or(0)).unwrap_or(0);
        Ok(SwitchState::from_u8(val))
    }

    pub fn get_distributed_auth_status(
        &self,
        device_type: &str,
        device_id: &str,
        target_user_id: i32,
    ) -> AnsResult<bool> {
        let store = self.store.lock();
        let key = format!("auth_{}_{}_{}", device_type, device_id, target_user_id);
        Ok(store.get(&key).map(|v| v == "true").unwrap_or(false))
    }

    pub fn set_distributed_auth_status(
        &self,
        device_type: &str,
        device_id: &str,
        target_user_id: i32,
        is_auth: bool,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("auth_{}_{}_{}", device_type, device_id, target_user_id);
        store.insert(key, is_auth.to_string());
        Ok(())
    }

    pub fn set_smart_reminder_enabled(
        &self,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("smart_reminder_{}", device_type);
        store.insert(key, enabled.to_string());
        Ok(())
    }

    pub fn is_smart_reminder_enabled(&self, device_type: &str) -> AnsResult<bool> {
        let store = self.store.lock();
        let key = format!("smart_reminder_{}", device_type);
        Ok(store.get(&key).map(|v| v == "true").unwrap_or(false))
    }

    pub fn set_distributed_enabled_by_slot(
        &self,
        slot_type: i32,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("dist_slot_{}_{}", slot_type, device_type);
        store.insert(key, enabled.to_string());
        Ok(())
    }

    pub fn is_distributed_enabled_by_slot(
        &self,
        slot_type: i32,
        device_type: &str,
    ) -> AnsResult<bool> {
        let store = self.store.lock();
        let key = format!("dist_slot_{}_{}", slot_type, device_type);
        Ok(store.get(&key).map(|v| v == "true").unwrap_or(false))
    }

    // ---- KV Operations ----

    pub fn set_kv_to_db(
        &self,
        key: &str,
        value: &str,
        user_id: i32,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let full_key = format!("kv_{}_{}", user_id, key);
        store.insert(full_key, value.to_string());
        Ok(())
    }

    pub fn get_kv_from_db(
        &self,
        key: &str,
        user_id: i32,
    ) -> AnsResult<String> {
        let store = self.store.lock();
        let full_key = format!("kv_{}_{}", user_id, key);
        store
            .get(&full_key)
            .cloned()
            .ok_or(AnsError::ConfigNotFound)
    }

    pub fn delete_kv_from_db(&self, key: &str, user_id: i32) -> AnsResult<()> {
        let mut store = self.store.lock();
        let full_key = format!("kv_{}_{}", user_id, key);
        store.remove(&full_key);
        Ok(())
    }

    // ---- Additional Config ----

    pub fn get_additional_config(&self, key: &str) -> String {
        let store = self.store.lock();
        let full_key = format!("config_{}", key);
        store.get(&full_key).cloned().unwrap_or_default()
    }

    // ---- Hash Code Rule ----

    pub fn set_hash_code_rule(&self, uid: i32, rule_type: u32) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("hash_rule_{}", uid);
        store.insert(key, rule_type.to_string());
        Ok(())
    }

    pub fn get_hash_code_rule(&self, uid: i32) -> u32 {
        let store = self.store.lock();
        let key = format!("hash_rule_{}", uid);
        store
            .get(&key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    }

    // ---- Distributed Device List ----

    pub fn put_distributed_device_list(
        &self,
        device_types: &str,
        user_id: i32,
    ) -> AnsResult<()> {
        let mut store = self.store.lock();
        let key = format!("dist_devices_{}", user_id);
        store.insert(key, device_types.to_string());
        Ok(())
    }

    pub fn get_distributed_device_list(&self) -> String {
        // For now return from user 0 (current user)
        let store = self.store.lock();
        let key = format!("dist_devices_{}", 0);
        store.get(&key).cloned().unwrap_or_default()
    }
}

impl Default for NotificationPreferencesDatabase {
    fn default() -> Self {
        Self::new()
    }
}
