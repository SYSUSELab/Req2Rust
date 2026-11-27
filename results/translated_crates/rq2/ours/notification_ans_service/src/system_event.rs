pub use crate::*;

// 处理系统事件（包移除、用户移除），执行通知和偏好清理。

use crate::preferences::NotificationPreferences;
use crate::subscriber::SubscriberManager;
use crate::timers::TimerManager;
use crate::cancel_process::CancelProcess;
use std::time::Instant;
use std::collections::HashMap;
use std::sync::RwLock;

// Three global lists for duplicate message keys with timestamps.
static UNIQUE_KEY_LIST: std::sync::LazyLock<std::sync::Mutex<Vec<(std::time::Instant, String)>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(Vec::new()));
static DISTRIBUTED_UNIQUE_KEY_LIST: std::sync::LazyLock<std::sync::Mutex<Vec<(std::time::Instant, String)>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(Vec::new()));
static LOCAL_UNIQUE_KEY_LIST: std::sync::LazyLock<std::sync::Mutex<Vec<(std::time::Instant, String)>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(Vec::new()));


// unit_id: unit.rust.system.event.event_handler
// description: 系统事件处理器，持有通知清理所需的服务引用。无独立运行时状态。
// BEGIN GENERATED BODY unit.rust.system.event.event_handler
pub struct SystemEventHandler {
    preferences: std::sync::Arc<crate::preferences::NotificationPreferences>,
    subscriber_manager: std::sync::Arc<crate::subscriber::SubscriberManager>,
    timer_manager: std::sync::Arc<crate::timers::TimerManager>,
    cancel_process: std::sync::Arc<crate::cancel_process::CancelProcess>,
    app_device_relation_cache: RwLock<Option<HashMap<String, String>>>,
}

impl SystemEventHandler {
    pub fn new(
        preferences: std::sync::Arc<crate::preferences::NotificationPreferences>,
        subscriber_manager: std::sync::Arc<crate::subscriber::SubscriberManager>,
        timer_manager: std::sync::Arc<crate::timers::TimerManager>,
        cancel_process: std::sync::Arc<crate::cancel_process::CancelProcess>,
    ) -> Self {
        SystemEventHandler {
            preferences,
            subscriber_manager,
            timer_manager,
            cancel_process,
            app_device_relation_cache: RwLock::new(None),
        }
    }
}
// END GENERATED BODY unit.rust.system.event.event_handler

// unit_id: unit.rust.system.event.bundle_removed
// description: 处理单个 bundle 的包移除事件。执行通知清理、定时器取消、订阅者通知，并删除该 bundle 的所有偏好设置。尽力而为，单个子步骤失败不中断后续步骤。
// requirements_refs: requirements://ans/files/include_system_event_observer_h, requirements://ans/files/src_system_event_observer_cpp, requirements://ans/files/include_advanced_notification_service_h
// BEGIN GENERATED BODY unit.rust.system.event.bundle_removed
impl SystemEventHandler {
    pub fn on_bundle_removed(&self, bundle: &crate::NotificationBundleOption) -> Result<(), crate::ErrCode> {
        const PACKAGE_REMOVE_REASON_DELETE: i32 = 0;

        if !bundle.is_valid() {
            return Err(crate::ERR_ANS_INVALID_BUNDLE);
        }

        if let Err(e) = crate::preferences::NotificationPreferences::remove_enabled_db(self.preferences.as_ref(), bundle) {
            eprintln!("Failed to remove enabled DB for bundle '{}' (uid {}), error: {}", bundle.bundle_name, bundle.uid, e);
        }

        if let Err(e) = crate::preferences::NotificationPreferences::remove_silent_enabled_db(self.preferences.as_ref(), bundle) {
            eprintln!("Failed to remove silent enabled DB for bundle '{}' (uid {}), error: {}", bundle.bundle_name, bundle.uid, e);
        }

        if let Err(e) = self.cancel_process.cancel_all_for_bundle(bundle.clone(), PACKAGE_REMOVE_REASON_DELETE, cfg!(feature = "distributed_notification_supported")) {
            eprintln!("Failed to cancel all notifications for bundle '{}' (uid {}), error: {}", bundle.bundle_name, bundle.uid, e);
        }

        if let Err(e) = crate::preferences::NotificationPreferences::remove_notification_for_bundle(self.preferences.as_ref(), bundle) {
            eprintln!("Failed to remove notifications from DB for bundle '{}' (uid {}), error: {}", bundle.bundle_name, bundle.uid, e);
        }

        if let Err(e) = crate::preferences::NotificationPreferences::remove_ans_bundle_db_info(self.preferences.as_ref(), bundle) {
            eprintln!("Failed to remove ans bundle db info for bundle '{}' (uid {}), error: {}", bundle.bundle_name, bundle.uid, e);
        }

        if let Err(e) = crate::preferences::NotificationPreferences::remove_distributed_bundle_info(self.preferences.as_ref(), bundle) {
            eprintln!("Failed to remove distributed bundle info for bundle '{}' (uid {}), error: {}", bundle.bundle_name, bundle.uid, e);
        }

        // Remove do not disturb profile trust list for this bundle
        if let Ok(user_id) = crate::os_account_helper::get_current_active_user_id() {
            if let Err(e) = crate::preferences::NotificationPreferences::remove_do_not_disturb_profile_trust_list(self.preferences.as_ref(), user_id, bundle) {
                eprintln!("Failed to remove DND profile trust list for bundle '{}' (uid {}), error: {}", bundle.bundle_name, bundle.uid, e);
            }
        }

        // Delete duplicate messages
        self.delete_duplicate_msgs(bundle);

        // Lookup app-and-device relation map to determine device type.
        self.ensure_app_device_relation_loaded();
        let cache = self.app_device_relation_cache.read().unwrap();
        if let Some(ref map) = *cache {
            if let Some(device_type) = map.get(&bundle.bundle_name) {
                self.set_and_publish_subscriber_exist_flag(&bundle.bundle_name, bundle.uid, device_type, false);
            }
        }
        
        Ok(())
    }

    fn delete_duplicate_msgs(&self, bundle: &crate::NotificationBundleOption) {
        // Delete duplicate message keys for this bundle from three global lists.
        // Build prefixes: for uniqueKeyList use "uid_bundleName_", for distributed and local use "bundleName_".
        let unique_prefix = format!("{}_{}_", bundle.uid, bundle.bundle_name);
        let dist_prefix = format!("{}_", bundle.bundle_name);
        
        let mut list = UNIQUE_KEY_LIST.lock().unwrap();
        list.retain(|(_, key)| !key.starts_with(&unique_prefix));
        
        let mut dist_list = DISTRIBUTED_UNIQUE_KEY_LIST.lock().unwrap();
        dist_list.retain(|(_, key)| !key.starts_with(&dist_prefix));
        
        let mut local_list = LOCAL_UNIQUE_KEY_LIST.lock().unwrap();
        local_list.retain(|(_, key)| !key.starts_with(&dist_prefix));
    }

    fn ensure_app_device_relation_loaded(&self) {
        if self.app_device_relation_cache.read().unwrap().is_some() {
            return;
        }
        if let Some(map) = crate::config::get_config().get_app_and_device_relation_map() {
            *self.app_device_relation_cache.write().unwrap() = Some(map);
        }
    }

    fn set_and_publish_subscriber_exist_flag(&self, bundle_name: &str, uid: i32, device_type: &str, exists: bool) {
        if device_type.is_empty() {
            eprintln!("set_and_publish_subscriber_exist_flag: empty device_type for bundle '{}' (uid {})", bundle_name, uid);
            return;
        }
        if let Err(e) = self.preferences.set_subscriber_exist_flag(device_type, exists) {
            eprintln!("Failed to persist subscriber exist flag for device '{}': {}", device_type, e);
            return;
        }
        let counterpart_device = if device_type == crate::subscriber::HEADSET_DEVICE_TYPE {
            crate::WEARABLE_DEVICE_TYPE
        } else {
            crate::subscriber::HEADSET_DEVICE_TYPE
        };
        let counterpart_flag = self.preferences.get_subscriber_exist_flag(counterpart_device).unwrap_or(false);
        let (headset_flag, wearable_flag) = if device_type == crate::subscriber::HEADSET_DEVICE_TYPE {
            (exists, counterpart_flag)
        } else {
            (counterpart_flag, exists)
        };
        crate::subscriber::publish_subscriber_exist_flag_event(headset_flag, wearable_flag);
    }

    /// Record a duplicate key after successful publish, mirroring C++ DuplicateMsgControl.
    /// Caller provides the request and whether distributed collaboration is enabled.
    pub fn record_duplicate_key(request: &crate::NotificationRequest, is_distributed: bool) {
        let unique_key = request.generate_unique_key();
        let dist_key = request.generate_distributed_unique_key();
        let now = std::time::Instant::now();
        
        if is_distributed {
            let mut list = DISTRIBUTED_UNIQUE_KEY_LIST.lock().unwrap();
            list.push((now, dist_key.clone()));
            let mut local_list = LOCAL_UNIQUE_KEY_LIST.lock().unwrap();
            local_list.push((now, dist_key));
        } else {
            let mut list = UNIQUE_KEY_LIST.lock().unwrap();
            list.push((now, unique_key.clone()));
            let mut dist_list = DISTRIBUTED_UNIQUE_KEY_LIST.lock().unwrap();
            dist_list.push((now, dist_key.clone()));
            let mut local_list = LOCAL_UNIQUE_KEY_LIST.lock().unwrap();
            local_list.push((now, dist_key));
        }
    }
}
// END GENERATED BODY unit.rust.system.event.bundle_removed

// unit_id: unit.rust.system.event.user_removed
// description: 处理用户移除事件：删除该用户的所有通知、通知设置和偏好数据。尽力而为，记录错误但不中断。
// requirements_refs: requirements://ans/files/include_system_event_observer_h, requirements://ans/files/src_system_event_observer_cpp, requirements://ans/files/include_advanced_notification_service_h
// BEGIN GENERATED BODY unit.rust.system.event.user_removed
impl SystemEventHandler {
    pub fn on_user_removed(&self, user_id: i32) -> Result<(), ErrCode> {
        if user_id <= crate::SUBSCRIBE_USER_INIT {
            eprintln!("on_user_removed: invalid user_id {}", user_id);
            return Ok(());
        }
        if let Err(e) = self.cancel_process.delete_all_by_user_internal(user_id) {
            eprintln!("on_user_removed: delete_all_by_user failed for user {}: {}", user_id, e);
        }
        if let Err(e) = crate::preferences::NotificationPreferences::remove_settings(self.preferences.as_ref(), user_id) {
            eprintln!("on_user_removed: remove_settings failed for user {}: {}", user_id, e);
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.system.event.user_removed

