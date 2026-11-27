use crate::constants::SwitchState;
use crate::error::AnsError;
use crate::types::{
    BundleOption, DoNotDisturbDate, DoNotDisturbProfile, NotificationCloneBundleInfo,
    NotificationDisable, NotificationSlot,
};
use std::collections::HashMap;

/// Helper to use HashSet with String keys
pub(crate) type StringSet = std::collections::HashSet<String>;

/// Notification preferences info - in-memory data model
/// Matching OHOS Notification::NotificationPreferencesInfo
#[derive(Debug, Clone)]
pub struct NotificationPreferencesInfo {
    pub bundles: HashMap<String, BundleInfo>,
    pub do_not_disturb_dates: HashMap<i32, DoNotDisturbDate>,
    pub do_not_disturb_profiles: HashMap<i32, Vec<DoNotDisturbProfile>>,
    pub notifications_enabled: HashMap<i32, bool>,
    pub additional_configs: HashMap<String, String>,
    pub agent_relationships: HashMap<String, StringSet>,
    pub distributed_enabled: HashMap<(String, String), bool>,
    pub distributed_enabled_devices: HashMap<String, SwitchState>,
    pub distributed_auth: HashMap<(String, String, i32), bool>,
    pub distributed_enabled_by_slot: HashMap<(i32, String), bool>,
    pub smart_reminder_enabled: HashMap<String, bool>,
    pub silent_reminder_enabled: HashMap<String, bool>,
    pub sound_permission_all: bool,
    pub sound_permission_bundles: StringSet,
    pub disable_notification: NotificationDisable,
    pub clone_bundles: HashMap<i32, Vec<NotificationCloneBundleInfo>>,
    pub hash_code_rules: HashMap<i32, u32>,
    pub is_kiosk_mode: bool,
    pub kiosk_trust_list: Vec<String>,
    pub distributed_device_list: Vec<String>,
}

/// Bundle info within preferences
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BundleInfo {
    pub bundle_name: String,
    pub uid: i32,
    pub slots: Vec<NotificationSlot>,
    pub enabled: SwitchState,
    pub show_badge: bool,
    pub importance: i32,
    pub badge_total_num: i32,
    pub slot_flags: u32,
    pub has_popped_dialog: bool,
    #[serde(skip)]
    pub distributed_enabled: HashMap<String, bool>,
}

impl BundleInfo {
    pub fn new(bundle_name: String, uid: i32) -> Self {
        BundleInfo {
            bundle_name,
            uid,
            slots: Vec::new(),
            enabled: SwitchState::Enabled,
            show_badge: true,
            importance: 3, // LEVEL_DEFAULT
            badge_total_num: 0,
            slot_flags: crate::constants::DEFAULT_SLOT_FLAGS,
            has_popped_dialog: false,
            distributed_enabled: HashMap::new(),
        }
    }

    pub fn add_slot(&mut self, slot: NotificationSlot) {
        self.slots.retain(|s| s.slot_type != slot.slot_type);
        self.slots.push(slot);
    }

    pub fn update_slot(&mut self, slot: NotificationSlot) {
        self.add_slot(slot);
    }

    pub fn remove_slot(&mut self, slot_type: i32) {
        self.slots.retain(|s| s.slot_type != slot_type);
    }

    pub fn get_slot(&self, slot_type: i32) -> Option<&NotificationSlot> {
        self.slots.iter().find(|s| s.slot_type == slot_type)
    }

    pub fn get_all_slots(&self) -> Vec<NotificationSlot> {
        self.slots.clone()
    }

    pub fn get_slot_count(&self) -> usize {
        self.slots.len()
    }
}

impl NotificationPreferencesInfo {
    pub fn new() -> Self {
        NotificationPreferencesInfo {
            bundles: HashMap::new(),
            do_not_disturb_dates: HashMap::new(),
            do_not_disturb_profiles: HashMap::new(),
            notifications_enabled: HashMap::new(),
            additional_configs: HashMap::new(),
            agent_relationships: HashMap::new(),
            distributed_enabled: HashMap::new(),
            distributed_enabled_devices: HashMap::new(),
            distributed_auth: HashMap::new(),
            distributed_enabled_by_slot: HashMap::new(),
            smart_reminder_enabled: HashMap::new(),
            silent_reminder_enabled: HashMap::new(),
            sound_permission_all: false,
            sound_permission_bundles: StringSet::new(),
            disable_notification: NotificationDisable::default(),
            clone_bundles: HashMap::new(),
            hash_code_rules: HashMap::new(),
            is_kiosk_mode: false,
            kiosk_trust_list: Vec::new(),
            distributed_device_list: Vec::new(),
        }
    }

    pub fn get_or_create_bundle(&mut self, bundle_option: &BundleOption) -> &mut BundleInfo {
        let key = Self::bundle_key(bundle_option);
        self.bundles
            .entry(key)
            .or_insert_with(|| BundleInfo::new(bundle_option.bundle_name.clone(), bundle_option.uid))
    }

    pub fn get_bundle(&self, bundle_option: &BundleOption) -> Option<&BundleInfo> {
        let key = Self::bundle_key(bundle_option);
        self.bundles.get(&key)
    }

    pub fn get_bundle_mut(&mut self, bundle_option: &BundleOption) -> Option<&mut BundleInfo> {
        let key = Self::bundle_key(bundle_option);
        self.bundles.get_mut(&key)
    }

    pub fn remove_bundle(&mut self, bundle_option: &BundleOption) {
        let key = Self::bundle_key(bundle_option);
        self.bundles.remove(&key);
    }

    pub fn is_all_notifications_enabled(&self, user_id: i32) -> bool {
        self.notifications_enabled
            .get(&user_id)
            .copied()
            .unwrap_or(true)
    }

    pub fn set_all_notifications_enabled(&mut self, user_id: i32, enabled: bool) {
        self.notifications_enabled.insert(user_id, enabled);
    }

    pub fn get_do_not_disturb_date(&self, user_id: i32) -> Option<&DoNotDisturbDate> {
        self.do_not_disturb_dates.get(&user_id)
    }

    pub fn set_do_not_disturb_date(&mut self, user_id: i32, date: DoNotDisturbDate) {
        self.do_not_disturb_dates.insert(user_id, date);
    }

    pub fn add_do_not_disturb_profile(&mut self, user_id: i32, profile: DoNotDisturbProfile) {
        let profiles = self.do_not_disturb_profiles.entry(user_id).or_default();
        profiles.retain(|p| p.id != profile.id);
        profiles.push(profile);
    }

    pub fn remove_do_not_disturb_profile(&mut self, user_id: i32, profile_id: &i64) {
        if let Some(profiles) = self.do_not_disturb_profiles.get_mut(&user_id) {
            profiles.retain(|p| &p.id != profile_id);
        }
    }

    pub fn get_do_not_disturb_profile(
        &self,
        user_id: i32,
        profile_id: i64,
    ) -> Option<&DoNotDisturbProfile> {
        self.do_not_disturb_profiles
            .get(&user_id)
            .and_then(|profiles| profiles.iter().find(|p| p.id == profile_id))
    }

    pub fn is_agent_relationship(&self, agent: &str, source: &str) -> bool {
        self.agent_relationships
            .get(agent)
            .map(|sources| sources.contains(source))
            .unwrap_or(false)
    }

    pub fn get_additional_config(&self, key: &str) -> Option<&String> {
        self.additional_configs.get(key)
    }

    pub fn set_distributed_enabled_for_bundle(
        &mut self,
        bundle_option: &BundleOption,
        device_type: &str,
        enabled: bool,
    ) {
        let key = (bundle_option.bundle_name.clone(), device_type.to_string());
        self.distributed_enabled.insert(key, enabled);
    }

    pub fn is_distributed_enabled_for_bundle(
        &self,
        bundle_option: &BundleOption,
        device_type: &str,
    ) -> bool {
        let key = (bundle_option.bundle_name.clone(), device_type.to_string());
        self.distributed_enabled.get(&key).copied().unwrap_or(false)
    }

    pub fn set_silent_reminder_enabled(&mut self, bundle_option: &BundleOption, enabled: bool) {
        self.silent_reminder_enabled
            .insert(bundle_option.bundle_name.clone(), enabled);
    }

    pub fn is_silent_reminder_enabled(&self, bundle_option: &BundleOption) -> bool {
        self.silent_reminder_enabled
            .get(&bundle_option.bundle_name)
            .copied()
            .unwrap_or(false)
    }

    pub fn is_smart_reminder_enabled(&self, device_type: &str) -> bool {
        self.smart_reminder_enabled
            .get(device_type)
            .copied()
            .unwrap_or(false)
    }

    pub fn set_smart_reminder_enabled(&mut self, device_type: &str, enabled: bool) {
        self.smart_reminder_enabled
            .insert(device_type.to_string(), enabled);
    }

    pub fn set_distributed_enabled(&mut self, device_type: &str, enabled: SwitchState) {
        self.distributed_enabled_devices
            .insert(device_type.to_string(), enabled);
    }

    pub fn is_distributed_enabled(&self, device_type: &str) -> SwitchState {
        self.distributed_enabled_devices
            .get(device_type)
            .copied()
            .unwrap_or(SwitchState::Disabled)
    }

    pub fn get_distributed_auth_status(
        &self,
        device_type: &str,
        device_id: &str,
        target_user_id: i32,
    ) -> bool {
        let key = (
            device_type.to_string(),
            device_id.to_string(),
            target_user_id,
        );
        self.distributed_auth.get(&key).copied().unwrap_or(false)
    }

    pub fn set_distributed_auth_status(
        &mut self,
        device_type: &str,
        device_id: &str,
        target_user_id: i32,
        is_auth: bool,
    ) {
        let key = (
            device_type.to_string(),
            device_id.to_string(),
            target_user_id,
        );
        self.distributed_auth.insert(key, is_auth);
    }

    pub fn set_distributed_enabled_by_slot(
        &mut self,
        slot_type: i32,
        device_type: &str,
        enabled: bool,
    ) {
        self.distributed_enabled_by_slot
            .insert((slot_type, device_type.to_string()), enabled);
    }

    pub fn is_distributed_enabled_by_slot(&self, slot_type: i32, device_type: &str) -> bool {
        self.distributed_enabled_by_slot
            .get(&(slot_type, device_type.to_string()))
            .copied()
            .unwrap_or(false)
    }

    pub fn get_bundle_sound_permission(&self) -> (bool, StringSet) {
        (
            self.sound_permission_all,
            self.sound_permission_bundles.clone(),
        )
    }

    pub fn set_disable_notification_info(&mut self, disable_info: NotificationDisable) {
        self.disable_notification = disable_info;
    }

    pub fn get_disable_notification_info(&self) -> &NotificationDisable {
        &self.disable_notification
    }

    pub fn get_all_clone_bundles_info(&self, user_id: i32) -> Vec<NotificationCloneBundleInfo> {
        self.clone_bundles
            .get(&user_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn update_clone_bundle_info(
        &mut self,
        user_id: i32,
        clone_info: NotificationCloneBundleInfo,
    ) {
        let bundles = self.clone_bundles.entry(user_id).or_default();
        bundles.retain(|b| b.bundle_name != clone_info.bundle_name);
        bundles.push(clone_info);
    }

    pub fn set_hash_code_rule(&mut self, uid: i32, rule_type: u32) {
        self.hash_code_rules.insert(uid, rule_type);
    }

    pub fn get_hash_code_rule(&self, uid: i32) -> u32 {
        self.hash_code_rules.get(&uid).copied().unwrap_or(0)
    }

    pub fn set_kiosk_mode(&mut self, is_kiosk: bool) {
        self.is_kiosk_mode = is_kiosk;
    }

    pub fn is_kiosk_mode(&self) -> bool {
        self.is_kiosk_mode
    }

    pub fn get_kiosk_app_trust_list(&self) -> Vec<String> {
        self.kiosk_trust_list.clone()
    }

    pub fn set_distributed_device_list(&mut self, devices: &[String], _user_id: i32) {
        self.distributed_device_list = devices.to_vec();
    }

    pub fn get_distributed_device_list(&self) -> Vec<String> {
        self.distributed_device_list.clone()
    }

    fn bundle_key(bundle_option: &BundleOption) -> String {
        format!("{}_{}", bundle_option.bundle_name, bundle_option.uid)
    }
}

impl Default for NotificationPreferencesInfo {
    fn default() -> Self {
        Self::new()
    }
}
