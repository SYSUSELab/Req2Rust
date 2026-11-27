pub use crate::*;

use std::sync::Mutex;
use std::sync::OnceLock;
use crate::json_parser::{Value as JsonValue};

#[derive(Clone, Debug)]
pub struct NotificationCloneBundleInfo {
    pub bundle_name: String,
    pub app_index: i32,
    pub uid: i32,
    pub slot_flags: u32,
    pub is_show_badge: bool,
    pub enabled_notification: i32,
    pub silent_reminder_enabled: i32,
    pub slots: Vec<SlotCloneInfo>,
}

#[derive(Clone, Debug)]
pub struct SlotCloneInfo {
    pub slot_type: i32,
    pub enable: bool,
    pub is_force_control: bool,
}

impl NotificationCloneBundleInfo {
    pub fn get_bundle_name(&self) -> &str { &self.bundle_name }
    pub fn get_app_index(&self) -> i32 { self.app_index }
    pub fn set_uid(&mut self, uid: i32) { self.uid = uid; }

    pub fn to_json(&self) -> JsonValue {
        let mut map = std::collections::HashMap::new();
        map.insert("bundleName".to_string(), JsonValue::String(self.bundle_name.clone()));
        map.insert("appIndex".to_string(), JsonValue::Number(self.app_index as f64));
        map.insert("uid".to_string(), JsonValue::Number(self.uid as f64));
        map.insert("slotFlags".to_string(), JsonValue::Number(self.slot_flags as f64));
        map.insert("isShowBadge".to_string(), JsonValue::Bool(self.is_show_badge));
        map.insert("enabledNotification".to_string(), JsonValue::Number(self.enabled_notification as f64));
        map.insert("silentReminderEnabled".to_string(), JsonValue::Number(self.silent_reminder_enabled as f64));
        let slot_array: Vec<JsonValue> = self.slots.iter().map(|s| {
            let mut s_map = std::collections::HashMap::new();
            s_map.insert("slotType".to_string(), JsonValue::Number(s.slot_type as f64));
            s_map.insert("enable".to_string(), JsonValue::Bool(s.enable));
            s_map.insert("isForceControl".to_string(), JsonValue::Bool(s.is_force_control));
            JsonValue::Object(s_map)
        }).collect();
        map.insert("slots".to_string(), JsonValue::Array(slot_array));
        JsonValue::Object(map)
    }

    pub fn from_json(root: &JsonValue) -> Option<Self> {
        if let JsonValue::Object(map) = root {
            let bundle_name = if let Some(JsonValue::String(s)) = map.get("bundleName") { s.clone() } else { return None; };
            let app_index = if let Some(JsonValue::Number(n)) = map.get("appIndex") { *n as i32 } else { return None; };
            let uid = if let Some(JsonValue::Number(n)) = map.get("uid") { *n as i32 } else { -1 };
            let slot_flags = if let Some(JsonValue::Number(n)) = map.get("slotFlags") { *n as u32 } else { 0 };
            let is_show_badge = if let Some(JsonValue::Bool(b)) = map.get("isShowBadge") { *b } else { false };
            let enabled_notification = if let Some(JsonValue::Number(n)) = map.get("enabledNotification") { *n as i32 } else { 0 };
            let silent_reminder_enabled = if let Some(JsonValue::Number(n)) = map.get("silentReminderEnabled") { *n as i32 } else { 0 };
            let slots = if let Some(JsonValue::Array(arr)) = map.get("slots") {
                arr.iter().filter_map(|v| {
                    if let JsonValue::Object(s_map) = v {
                        let slot_type = if let Some(JsonValue::Number(n)) = s_map.get("slotType") { *n as i32 } else { return None; };
                        let enable = if let Some(JsonValue::Bool(b)) = s_map.get("enable") { *b } else { false };
                        let is_force_control = if let Some(JsonValue::Bool(b)) = s_map.get("isForceControl") { *b } else { false };
                        Some(SlotCloneInfo { slot_type, enable, is_force_control })
                    } else { None }
                }).collect()
            } else { vec![] };
            Some(NotificationCloneBundleInfo {
                bundle_name, app_index, uid, slot_flags, is_show_badge,
                enabled_notification, silent_reminder_enabled, slots,
            })
        } else { None }
    }
}

// ---- NotificationCloneBundle ----
pub struct NotificationCloneBundle {
    bundles_info: Mutex<Vec<NotificationCloneBundleInfo>>,
}

impl NotificationCloneBundle {
    pub fn instance() -> &'static Self {
        static INSTANCE: OnceLock<NotificationCloneBundle> = OnceLock::new();
        INSTANCE.get_or_init(|| NotificationCloneBundle {
            bundles_info: Mutex::new(Vec::new()),
        })
    }

    pub fn on_backup(&self, json: &mut JsonValue) -> Result<(), crate::ErrCode> {
        let bundles = self.bundles_info.lock().unwrap();
        let arr: Vec<JsonValue> = bundles.iter().map(|b| b.to_json()).collect();
        *json = JsonValue::Array(arr);
        Ok(())
    }

    pub fn on_restore(&self, json: &JsonValue) {
        if let JsonValue::Array(arr) = json {
            let parsed: Vec<NotificationCloneBundleInfo> = arr.iter().filter_map(|v| NotificationCloneBundleInfo::from_json(v)).collect();
            let mut bundles = self.bundles_info.lock().unwrap();
            *bundles = parsed;
        }
    }

    pub fn on_restore_start(&self, bundle_name: &str, app_index: i32, _user_id: i32, uid: i32) {
        let mut bundles = self.bundles_info.lock().unwrap();
        if let Some(pos) = bundles.iter().position(|b| b.bundle_name == bundle_name && b.app_index == app_index) {
            bundles[pos].uid = uid;
            bundles.remove(pos);
        }
    }

    pub fn on_user_switch(&self, _user_id: i32) {}
    pub fn is_dh_source(&self) -> bool { false }
}

// ---- DhNotificationCloneBundle ----
pub struct DhNotificationCloneBundle;

impl DhNotificationCloneBundle {
    pub fn instance() -> &'static Self {
        static INSTANCE: OnceLock<DhNotificationCloneBundle> = OnceLock::new();
        INSTANCE.get_or_init(|| DhNotificationCloneBundle)
    }

    pub fn on_backup(&self, json: &mut JsonValue) -> Result<(), crate::ErrCode> {
        *json = JsonValue::Array(vec![]);
        Ok(())
    }

    pub fn on_restore(&self, _json: &JsonValue) {}
    pub fn on_restore_start(&self, _bundle_name: &str, _app_index: i32, _user_id: i32, _uid: i32) {}
    pub fn on_user_switch(&self, _user_id: i32) {}
    pub fn is_dh_source(&self) -> bool { true }
}