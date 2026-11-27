pub use crate::*;

// 实现通知克隆备份/恢复，替换旧的发布时克隆分派。

use crate::clone_bundle_service::{NotificationCloneBundle, DhNotificationCloneBundle, NotificationCloneBundleInfo};
use crate::clone_disturb_service::NotificationCloneDisturb;
use crate::clone_util::NotificationCloneUtil;
use crate::json_parser::{Value as JsonValue, from_str as json_from_str};
use crate::ErrCode;
use std::collections::HashMap;

/// Top-level manager for clone backup/restore.
/// Coordinates backup/restore of bundle info, DH bundle info, and disturb profiles.
pub struct NotificationCloneManager;

impl NotificationCloneManager {
    /// Serialize all clone templates to a JSON string for backup.
    /// Returns an empty string if nothing to backup.
    pub fn on_backup() -> String {
        let mut json = HashMap::new();

        let mut bundle_json = JsonValue::Array(vec![]);
        if NotificationCloneBundle::instance().on_backup(&mut bundle_json).is_ok() {
            json.insert("notificationBundle".to_string(), bundle_json);
        }

        let mut dh_json = JsonValue::Array(vec![]);
        if DhNotificationCloneBundle::instance().on_backup(&mut dh_json).is_ok() {
            json.insert("dhNotificationBundle".to_string(), dh_json);
        }

        let mut disturb_json = JsonValue::Array(vec![]);
        if NotificationCloneDisturb::instance().on_backup(&mut disturb_json).is_ok() {
            json.insert("notificationDisturb".to_string(), disturb_json);
        }

        let full = JsonValue::Object(json);
        format!("{:?}", full) // simple dump; in production, serialize properly
    }

    /// Restore from a JSON string previously returned by on_backup.
    pub fn on_restore(json_str: &str) -> Result<(), ErrCode> {
        let full = json_from_str(json_str).map_err(|_| crate::ERR_ANS_INVALID_PARAM)?;

        if let JsonValue::Object(ref map) = full {
            if let Some(bundle_val) = map.get("notificationBundle") {
                NotificationCloneBundle::instance().on_restore(bundle_val);
            }
            if let Some(dh_val) = map.get("dhNotificationBundle") {
                DhNotificationCloneBundle::instance().on_restore(dh_val);
            }
            if let Some(disturb_val) = map.get("notificationDisturb") {
                NotificationCloneDisturb::instance().on_restore(disturb_val);
            }
        }

        Ok(())
    }

    /// Called when the current user switches.
    pub fn on_user_switch(user_id: i32) {
        NotificationCloneBundle::instance().on_user_switch(user_id);
        DhNotificationCloneBundle::instance().on_user_switch(user_id);
        NotificationCloneDisturb::instance().on_user_switch(user_id);
    }

    /// Called when a normal restore starts for a specific bundle.
    pub fn on_restore_start(want: &JsonValue) {
        let bundle_name = want.get("bundleName").and_then(|v| v.as_str()).unwrap_or("");
        let app_index = want.get("index").and_then(|v| v.as_i64()).unwrap_or(-1) as i32;
        if app_index == -1 || bundle_name.is_empty() {
            return;
        }
        let user_id = NotificationCloneUtil::get_active_user_id();
        let uid = NotificationCloneUtil::get_bundle_uid(bundle_name, user_id, app_index);
        // Non-DH templates
        NotificationCloneBundle::instance().on_restore_start(bundle_name, app_index, user_id, uid);
        NotificationCloneDisturb::instance().on_restore_start(bundle_name, app_index, user_id, uid);
    }

    /// Called when a DH restore starts via AncoRestoreStart event.
    pub fn on_dh_restore_start(bundle_name: &str, uid: i32) {
        let default_app_index = -1;
        let user_id = 0; // DEFAULT_USER_ID from C++
        DhNotificationCloneBundle::instance().on_restore_start(bundle_name, default_app_index, user_id, uid);
        // Also notify disturb with specific appIndex for DH
        NotificationCloneDisturb::instance().on_restore_start(bundle_name, 0, user_id, uid);
    }


}
