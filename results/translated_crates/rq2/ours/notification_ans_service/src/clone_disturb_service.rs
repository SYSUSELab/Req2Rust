pub use crate::*;

use crate::ERR_ANS_INVALID_PARAM;
use crate::NotificationBundleOption;
use crate::NotificationDoNotDisturbProfile;
use crate::json_parser::{Value as JsonValue, from_str as json_from_str};
use std::sync::Mutex;
use std::sync::Arc;
use std::sync::OnceLock;

/// Clone service for DND profiles.
pub struct NotificationCloneDisturb {
    profiles: Mutex<Vec<NotificationDoNotDisturbProfile>>,
    prefs: Mutex<Option<Arc<Mutex<crate::preferences::NotificationPreferences>>>>,
}

impl NotificationCloneDisturb {
    pub fn instance() -> &'static Self {
        static INSTANCE: OnceLock<NotificationCloneDisturb> = OnceLock::new();
        INSTANCE.get_or_init(|| NotificationCloneDisturb {
            profiles: Mutex::new(Vec::new()),
            prefs: Mutex::new(None),
        })
    }

    /// Set preferences handle.
    pub fn set_preferences(&self, prefs: Arc<Mutex<crate::preferences::NotificationPreferences>>) {
        *self.prefs.lock().unwrap() = Some(prefs);
    }

    pub fn on_backup(&self, json: &mut JsonValue) -> Result<(), crate::ErrCode> {
        let user_id = crate::clone_util::NotificationCloneUtil::get_active_user_id();
        // In C++, calls NotificationPreferences::GetInstance()->GetDoNotDisturbProfileListByUserId.
        // For now, return empty array.
        *json = JsonValue::Array(vec![]);
        Ok(())
    }

    pub fn on_restore(&self, json: &JsonValue) {
        if let JsonValue::Array(arr) = json {
            let user_id = crate::clone_util::NotificationCloneUtil::get_active_user_id();
            let mut profiles = self.profiles.lock().unwrap();
            *profiles = arr.iter().filter_map(|v| {
                if let JsonValue::Object(map) = v {
                    let id = map.get("id").and_then(|v| v.as_i64()).unwrap_or(-1) as i32;
                    let name = map.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let trust_list = if let Some(JsonValue::Array(arr2)) = map.get("trustList") {
                        arr2.iter().filter_map(|b| {
                            if let JsonValue::Object(bmap) = b {
                                let bundle_name = bmap.get("bundleName").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                let uid = bmap.get("uid").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                let instance_key = bmap.get("instanceKey").and_then(|v| v.as_str()).unwrap_or("").to_string();
                                Some(NotificationBundleOption { bundle_name, uid, instance_key })
                            } else { None }
                        }).collect()
                    } else { vec![] };
                    Some(NotificationDoNotDisturbProfile { id, name, trust_list })
                } else { None }
            }).collect();
        }
    }

    pub fn on_restore_start(&self, _bundle_name: &str, _app_index: i32, _user_id: i32, _uid: i32) {
        // Placeholder: resolve bundle info in profiles
    }

    pub fn on_user_switch(&self, _user_id: i32) {
        // Clear and reload
    }

    pub fn is_dh_source(&self) -> bool { false }


}


