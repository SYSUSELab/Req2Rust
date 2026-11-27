pub use crate::*;

// 管理通知订阅者和本地实时视图订阅者，包括添加/移除、通知分发和生命周期管理。

use crate::preferences::NotificationPreferences;
use std::ffi::CString;

pub(crate) const HEADSET_DEVICE_TYPE: &str = "headset";

/// Placeholder for publishing sticky common event for subscriber exist status.
/// TODO: integrate with OHOS CommonEventListener when bindings are available.
pub(crate) fn publish_subscriber_exist_flag_event(_headset_exist: bool, _wearable_exist: bool) {
    // no-op
}

// unit_id: unit.rust.subscriber.subscriber_record
// description: 内部结构体，表示一个订阅者记录，存储订阅者代理、过滤条件和状态标志。
// BEGIN GENERATED BODY unit.rust.subscriber.subscriber_record
pub(crate) struct SubscriberRecord {
    subscriber: Box<dyn crate::IAnsSubscriber>,
    bundle_names: std::collections::HashSet<String>,
    slot_types: std::collections::HashSet<crate::SlotType>,
    user_id: i32,
    pub device_type: String,
    uid: i32,
    filter_type: i32,
    need_notify_application_changed: bool,
    need_notify_response: bool,
    is_subscribe_self: bool,
    subscribed_all: bool,
    subscriber_uid: i32,
}
// END GENERATED BODY unit.rust.subscriber.subscriber_record

fn is_system_user(user_id: i32) -> bool { user_id >= crate::SUBSCRIBE_USER_SYSTEM_BEGIN && user_id <= crate::SUBSCRIBE_USER_SYSTEM_END }

// unit_id: unit.rust.subscriber.subscriber_manager_struct
// description: 通知订阅者管理器，维护所有订阅者记录的列表，并提供线程安全的访问。
// requirements_refs: requirements://ans/files/include_notification_subscriber_manager_h
// BEGIN GENERATED BODY unit.rust.subscriber.subscriber_manager_struct
pub struct SubscriberManager {
    subscriber_list: std::sync::Mutex<Vec<SubscriberRecord>>,
    on_subscriber_add_callback: std::sync::Mutex<Option<Box<dyn Fn(&SubscriberRecord) + Send + Sync>>>,
    manager_weak: std::sync::Mutex<Option<std::sync::Weak<SubscriberManager>>>,
}

impl Default for SubscriberManager {
    fn default() -> Self {
        SubscriberManager {
            subscriber_list: std::sync::Mutex::new(Vec::new()),
            on_subscriber_add_callback: std::sync::Mutex::new(None),
            manager_weak: std::sync::Mutex::new(None),
        }
    }
}
// END GENERATED BODY unit.rust.subscriber.subscriber_manager_struct

extern "C" {
    fn RemoveSystemLiveViewNotificationsOfSa(uid: i32);
    fn RemoveSystemLiveViewNotifications(bundle_name: *const u8, bundle_name_len: usize, uid: i32) -> i32;
}

// unit_id: unit.rust.subscriber.is_subscribed_by_subscriber
// description: 实现订阅者过滤的核心逻辑。根据订阅者记录和通知内容，决定该订阅者是否应接收该通知。遵循三条规则：包名/UID 匹配、槽位类型匹配、用户 ID 匹配。
// BEGIN GENERATED BODY unit.rust.subscriber.is_subscribed_by_subscriber
fn is_subscribed_by_subscriber(record: &SubscriberRecord, notification: &NotificationRecord) -> bool {
    // Step 1: Check bundle name and UID
    if !record.subscribed_all {
        let bundle_match = record.bundle_names.iter().any(|name| name == &notification.bundle_option.bundle_name);
        let uid_match = record.subscriber_uid == notification.request.creator_uid;
        if !bundle_match && !uid_match {
            return false;
        }
    }

    // Step 2: Check slot type
    if !record.slot_types.is_empty() {
        if !record.slot_types.contains(&notification.request.slot_type) {
            return false;
        }
    }

    // Step 3: Check user ID
    if record.user_id == crate::SUBSCRIBE_USER_ALL || is_system_user(record.user_id) {
        return true;
    }
    let recv_user_id = notification.get_receiver_user_id();
    if record.user_id == recv_user_id {
        return true;
    }
    let send_user_id = notification.get_user_id();
    if is_system_user(send_user_id) {
        return true;
    }
    false
}

fn consume_record_filter(record: &SubscriberRecord, notification: &NotificationRecord) -> bool {
    if notification.request.slot_type == crate::SlotType::SOCIAL_COMMUNICATION {
        let is_quick_reply = notification.request.has_user_input_button();
        if is_quick_reply && (record.filter_type & 2) > 0 {
            return false;
        }
        if !is_quick_reply && (record.filter_type & 1) > 0 {
            return false;
        }
        if is_quick_reply && record.device_type == "wearable" &&
            !crate::config::get_config().is_distributed_reply_enabled(&notification.bundle_option.bundle_name)
        {
            return false;
        }
    }
    true
}
// END GENERATED BODY unit.rust.subscriber.is_subscribed_by_subscriber

// unit_id: unit.rust.subscriber.subscriber_manager_impl
// description: 为 `SubscriberManager` 实现所有公开方法，负责订阅者生命周期的完整管理和通知分发。
// calls: unit.rust.subscriber.is_subscribed_by_subscriber
// requirements_refs: requirements://ans/files/include_notification_subscriber_manager_h, requirements://ans/files/src_notification_subscriber_manager_cpp
// BEGIN GENERATED BODY unit.rust.subscriber.subscriber_manager_impl
impl SubscriberManager {
    pub fn set_manager_weak(&self, weak: std::sync::Weak<SubscriberManager>) {
        *self.manager_weak.lock().unwrap() = Some(weak);
    }

    pub fn set_on_subscriber_add_callback<F>(&self, callback: Option<F>)
    where F: Fn(&SubscriberRecord) + Send + Sync + 'static
    {
        let mut cb = self.on_subscriber_add_callback.lock().unwrap();
        *cb = callback.map(|f| Box::new(f) as Box<dyn Fn(&SubscriberRecord) + Send + Sync>);
    }

    pub fn add_subscriber(&self, subscriber: Box<dyn crate::IAnsSubscriber>, info: &mut crate::NotificationSubscribeInfo) -> Result<(), crate::ErrCode> {
        let info_user_id = info.app_user_id;
        let final_user_id = if info_user_id == crate::SUBSCRIBE_USER_INIT {
            match crate::os_account_helper::get_current_calling_user_id() {
                Ok(uid) => uid,
                Err(e) => return Err(e),
            }
        } else {
            info_user_id
        };
        info.app_user_id = final_user_id;

        let mut list = self.subscriber_list.lock().unwrap();

        let subscriber_id = subscriber.id();
        let mut existing_record = None;
        for (i, record) in list.iter_mut().enumerate() {
            if record.subscriber.id() == subscriber_id {
                existing_record = Some(i);
                break;
            }
        }

        if let Some(index) = existing_record {
            // Update existing record without disconnecting/reconnecting
            let record = &mut list[index];
            if !info.app_names.is_empty() {
                record.bundle_names = info.app_names.iter().cloned().collect();
                record.subscribed_all = false;
            } else {
                record.bundle_names.clear();
                record.subscribed_all = true;
            }
            record.slot_types = info.slot_types.iter().cloned().collect();
            record.user_id = final_user_id;
            if !info.device_type.is_empty() {
                record.device_type = info.device_type.clone();
            }
            record.subscriber_uid = info.caller_uid;
            record.filter_type = info.filter_type;
            record.need_notify_application_changed = info.need_notify_application_changed;
            record.need_notify_response = info.need_notify_response;
            record.is_subscribe_self = info.is_subscribe_self;
            let callback_guard = self.on_subscriber_add_callback.lock().unwrap();
            if let Some(cb) = callback_guard.as_ref() {
                cb(record);
            }
            drop(callback_guard);
        } else {
            let subscriber_id = subscriber.id();
            let subscriber_uid = info.caller_uid;
            let weak = self.manager_weak.lock().unwrap().clone();
            if let Some(w) = weak {
                let recipient = std::sync::Arc::new(SubscriberDeathRecipient {
                    manager: w,
                    subscriber_id,
                    uid: subscriber_uid,
                });
                if let Err(e) = subscriber.as_object().add_death_recipient(recipient) {
                    return Err(e);
                }
            }
            let mut record = SubscriberRecord {
                subscriber,
                bundle_names: info.app_names.iter().cloned().collect(),
                slot_types: info.slot_types.iter().cloned().collect(),
                user_id: final_user_id,
                device_type: if info.device_type.is_empty() { "current_device".to_string() } else { info.device_type.clone() },
                uid: info.caller_uid,
                subscriber_uid: info.caller_uid,
                filter_type: info.filter_type,
                need_notify_application_changed: info.need_notify_application_changed,
                need_notify_response: info.need_notify_response,
                is_subscribe_self: info.is_subscribe_self,
                subscribed_all: info.app_names.is_empty(),
            };
            record.subscriber.on_connected();
            list.push(record);
            let callback_guard = self.on_subscriber_add_callback.lock().unwrap();
            if let Some(cb) = callback_guard.as_ref() {
                let record_ref = list.last().unwrap();
                cb(record_ref);
            }
            drop(callback_guard);
        }
        Ok(())
    }

    pub fn remove_subscriber(&self, subscriber: &dyn crate::IAnsSubscriber) -> Result<(), crate::ErrCode> {
        let mut list = self.subscriber_list.lock().unwrap();
        let mut idx_to_remove = None;
        let given_ptr = subscriber as *const dyn crate::IAnsSubscriber;
        for (i, record) in list.iter().enumerate() {
            let record_ptr = &*record.subscriber as *const dyn crate::IAnsSubscriber;
            if std::ptr::eq(given_ptr, record_ptr) {
                idx_to_remove = Some(i);
                break;
            }
        }
        if let Some(idx) = idx_to_remove {
            let removed = list.remove(idx);
            removed.subscriber.on_disconnected();
            Ok(())
        } else {
            Err(crate::ERR_ANS_INVALID_PARAM)
        }
    }

    pub fn notify_consumed(&self, notification: &crate::NotificationRecord) {
        let list = self.subscriber_list.lock().unwrap();
        for record in list.iter() {
            if is_subscribed_by_subscriber(record, notification) && consume_record_filter(record, notification) {
                record.subscriber.on_consumed(notification);
            }
        }
    }

    pub fn batch_notify_consumed(&self, notifications: &[crate::NotificationRecord], sorting_map: Option<&crate::NotificationSortingMap>, record: &SubscriberRecord) {
        if notifications.is_empty() {
            return;
        }
        if sorting_map.is_none() {
            return;
        }
        let filtered: Vec<crate::NotificationRecord> = notifications.iter()
            .filter(|n| is_subscribed_by_subscriber(record, n) && consume_record_filter(record, n))
            .cloned()
            .collect();
        if filtered.is_empty() {
            return;
        }
        record.subscriber.on_consumed_list(&filtered, sorting_map);
    }

    pub fn notify_canceled(&self, notification: &crate::NotificationRecord, delete_reason: i32, sorting_map: Option<&crate::NotificationSortingMap>) {
        let list = self.subscriber_list.lock().unwrap();
        for record in list.iter() {
            if is_subscribed_by_subscriber(record, notification) {
                record.subscriber.on_canceled(notification, delete_reason, sorting_map);
            }
        }
    }

    pub fn notify_updated(&self, sorting_map: &crate::NotificationSortingMap) {
        let list = self.subscriber_list.lock().unwrap();
        for record in list.iter() {
            record.subscriber.on_updated(sorting_map);
        }
    }

    pub fn set_badge_number(&self, badge_data: &crate::BadgeNumberCallbackData) -> Result<(), crate::ErrCode> {
        let badge_user_id = match crate::os_account_helper::get_os_account_local_id_from_uid(badge_data.uid) {
            Ok(id) => id,
            Err(e) => return Err(e),
        };
        let list = self.subscriber_list.lock().unwrap();
        for record in list.iter() {
            if Self::is_need_notify_subscribers(record, badge_user_id, &badge_data.bundle_name) {
                record.subscriber.on_badge_changed(badge_data);
            }
        }
        Ok(())
    }

    fn is_need_notify_subscribers(record: &SubscriberRecord, badge_user_id: i32, badge_bundle_name: &str) -> bool {
        if record.user_id == crate::SUBSCRIBE_USER_ALL || is_system_user(record.user_id) || is_system_user(badge_user_id) {
            return true;
        }
        if record.user_id == badge_user_id {
            if record.is_subscribe_self {
                record.bundle_names.iter().any(|name| name == badge_bundle_name)
            } else {
                true
            }
        } else {
            false
        }
    }

    pub fn distribute_operation(&self, operation: &crate::NotificationOperationInfo, request: Option<&crate::NotificationRequest>) -> Result<(), crate::ErrCode> {
        if let Some(req) = request {
            // Extract collaboration device ID from extend info
            let device_id = req.extend_info_data.get("notification_collaboration_deviceId").cloned().unwrap_or_default();
            if !device_id.is_empty() {
                operation.set_device_id(&device_id);
            }
        }
        let list = self.subscriber_list.lock().unwrap();
        for record in list.iter() {
            if record.need_notify_response {
                let mut func_result: i32 = 0;
                let result = record.subscriber.on_operation_response(operation, &mut func_result);
                if result.is_ok() {
                    return Ok(());
                }
            }
        }
        Err(crate::ERR_ANS_DISTRIBUTED_OPERATION_FAILED)
    }

    fn safe_remove_system_live_view_of_sa(uid: i32) {
        unsafe { RemoveSystemLiveViewNotificationsOfSa(uid) }
    }

    pub fn on_remote_died(&self, subscriber: &dyn crate::IAnsSubscriber) {
        let mut list = self.subscriber_list.lock().unwrap();
        let mut uid_to_remove = None;
        let mut idx = None;
        let given_ptr = subscriber as *const dyn crate::IAnsSubscriber;
        for (i, record) in list.iter().enumerate() {
            let record_ptr = &*record.subscriber as *const dyn crate::IAnsSubscriber;
            if std::ptr::eq(given_ptr, record_ptr) {
                uid_to_remove = Some(record.subscriber_uid);
                idx = Some(i);
                break;
            }
        }
        if let (Some(uid), Some(i)) = (uid_to_remove, idx) {
            list.remove(i);
            Self::safe_remove_system_live_view_of_sa(uid);
        }
    }

    pub(crate) fn on_remote_died_by_id(&self, subscriber_id: u64) {
        let mut list = self.subscriber_list.lock().unwrap();
        if let Some(pos) = list.iter().position(|r| r.subscriber.id() == subscriber_id) {
            let uid = list[pos].subscriber_uid;
            list.remove(pos);
            Self::safe_remove_system_live_view_of_sa(uid);
        }
    }

    pub fn notify_do_not_disturb_date_changed(&self, user_id: i32, date: &crate::NotificationDoNotDisturbDate, bundle_name: Option<&str>) {
        let list = self.subscriber_list.lock().unwrap();
        for record in list.iter() {
            if record.user_id == user_id || record.user_id == crate::SUBSCRIBE_USER_ALL {
                record.subscriber.on_do_not_disturb_date_changed(user_id, date, bundle_name);
            }
        }
    }

    pub fn batch_notify_canceled(&self, notifications: &[crate::NotificationRecord], reason: i32) -> Result<(), crate::ErrCode> {
        for notification in notifications {
            self.notify_canceled(notification, reason, None);
        }
        Ok(())
    }

    pub fn get_live_view_subscribe_state(&self, uid: i32) -> bool {
        let global = get_global();
        let list = global.live_view_subscribed_list.lock().unwrap();
        list.contains(&uid)
    }

    pub fn is_device_type_afford_consume(&self, device_type: &str, request: &crate::NotificationRequest) -> bool {
        let list = self.subscriber_list.lock().unwrap();
        for record in list.iter() {
            if record.device_type != device_type {
                continue;
            }
            let notification = crate::NotificationRecord {
                request: request.clone(),
                bundle_option: crate::NotificationBundleOption::default(),
                slot: None,
                is_thirdparty: false,
                is_atomic_service: false,
                finish_timer_id: 0,
                update_timer_id: 0,
                archive_timer_id: 0,
                auto_delete_timer_id: 0,
                device_id: String::new(),
                flags: 0,
                target_device_type: String::new(),
                finish_status: std::sync::Arc::new(std::sync::atomic::AtomicI32::new(-1)),
            };
            if is_subscribed_by_subscriber(record, &notification) && consume_record_filter(record, &notification) {
                return true;
            }
        }
        false
    }

}
// END GENERATED BODY unit.rust.subscriber.subscriber_manager_impl

// unit_id: unit.rust.subscriber.local_live_view_subscriber_manager_struct
// description: 管理本地实时视图订阅者，包含 per-UID 活跃集合和记录列表，用于发布门控和 IPC 生命周期管理。
// requirements_refs: requirements://ans/files/include_notification_local_live_view_subscriber_manager_h
// BEGIN GENERATED BODY unit.rust.subscriber.local_live_view_subscriber_manager_struct


pub struct LocalLiveViewSubscriberManager {
    live_view_subscribed_list: std::sync::Mutex<std::collections::HashSet<i32>>,
    button_record_list: std::sync::Mutex<std::vec::Vec<LocalLiveViewSubscriberRecord>>,
}
// END GENERATED BODY unit.rust.subscriber.local_live_view_subscriber_manager_struct

// unit_id: unit.rust.subscriber.local_live_view_subscriber_manager_impl
// description: 实现本地实时视图订阅者管理器的所有方法，包括添加/删除订阅者，检查发布权限，处理 IPC 生命周期。
// requirements_refs: requirements://ans/files/include_notification_local_live_view_subscriber_manager_h, requirements://ans/files/src_notification_local_live_view_subscriber_manager_cpp
// BEGIN GENERATED BODY unit.rust.subscriber.local_live_view_subscriber_manager_impl
extern "C" {
    fn GetCallingUid() -> i32;
}

struct LiveViewSubscriberDeathRecipient {
    global: std::sync::Arc<GlobalState>,
    subscriber_id: u64,
    uid: i32,
    bundle_name: String,
}

impl crate::DeathRecipient for LiveViewSubscriberDeathRecipient {
    fn on_remote_died(&self) {
        let mut list = self.global.button_record_list.lock().unwrap();
        list.retain(|rec| rec.subscriber.id() != self.subscriber_id);
        let c_bundle = CString::new(self.bundle_name.as_str()).unwrap_or_default();
        unsafe { RemoveSystemLiveViewNotifications(c_bundle.as_ptr() as *const u8, c_bundle.as_bytes().len(), self.uid) };
    }
}

struct SubscriberDeathRecipient {
    manager: std::sync::Weak<SubscriberManager>,
    subscriber_id: u64,
    uid: i32,
}

impl crate::DeathRecipient for SubscriberDeathRecipient {
    fn on_remote_died(&self) {
        if let Some(mgr) = self.manager.upgrade() {
            mgr.on_remote_died_by_id(self.subscriber_id);
        }
    }
}

pub(crate) struct LocalLiveViewSubscriberRecord {
    pub subscriber: Box<dyn crate::IAnsSubscriberLocalLiveView>,
    pub bundle_name: String,
    pub uid: i32,
    pub death_recipient: Option<std::sync::Arc<dyn DeathRecipient>>,
}

struct GlobalState {
    live_view_subscribed_list: std::sync::Mutex<std::collections::HashSet<i32>>,
    button_record_list: std::sync::Mutex<std::vec::Vec<LocalLiveViewSubscriberRecord>>,
    task_tx: std::sync::Mutex<std::sync::mpsc::Sender<(
        Box<dyn FnOnce(std::sync::Arc<GlobalState>) -> Result<(), crate::ErrCode> + Send>,
        std::sync::mpsc::Sender<Result<(), crate::ErrCode>>,
    )>>,
}

fn get_global() -> &'static std::sync::Arc<GlobalState> {
    use std::sync::{Arc, OnceLock, Mutex, mpsc};
    use std::thread;
    use std::collections::HashSet;
    static GLOBAL: OnceLock<Arc<GlobalState>> = OnceLock::new();
    GLOBAL.get_or_init(|| {
        let (task_tx, task_rx) = mpsc::channel::<(
            Box<dyn FnOnce(Arc<GlobalState>) -> Result<(), crate::ErrCode> + Send>,
            mpsc::Sender<Result<(), crate::ErrCode>>,
        )>();
        let state = Arc::new(GlobalState {
            live_view_subscribed_list: Mutex::new(HashSet::new()),
            button_record_list: Mutex::new(Vec::new()),
            task_tx: Mutex::new(task_tx),
        });
        let state_clone = state.clone();
        thread::spawn(move || {
            while let Ok((task, result_tx)) = task_rx.recv() {
                let state_for_task = state_clone.clone();
                let result = task(state_for_task);
                let _ = result_tx.send(result);
            }
        });
        state
    })
}

impl LocalLiveViewSubscriberManager {
    pub fn add_live_view_subscriber(&self, uid: i32) {
        let global = get_global();
        let mut list = global.live_view_subscribed_list.lock().unwrap();
        list.insert(uid);
    }

    pub fn erase_live_view_subscriber(&self, uid: i32) {
        let global = get_global();
        let mut list = global.live_view_subscribed_list.lock().unwrap();
        list.remove(&uid);
    }

    pub fn get_live_view_subscribe_state(&self, uid: i32) -> bool {
        let global = get_global();
        let list = global.live_view_subscribed_list.lock().unwrap();
        list.contains(&uid)
    }

    pub fn check_local_live_view_subscribed(&self, request: &crate::NotificationRequest, is_update_by_owner_allowed: bool, uid: i32) -> bool {
        if request.is_local_live_view() {
            return self.get_live_view_subscribe_state(uid) || is_update_by_owner_allowed;
        }
        if request.is_common_live_view() && request.is_only_local_update() {
            return self.get_live_view_subscribe_state(uid);
        }
        true
    }

    fn safe_get_calling_uid() -> i32 {
        unsafe { GetCallingUid() }
    }

    pub fn add_local_live_view_subscriber(&self, subscriber: Box<dyn crate::IAnsSubscriberLocalLiveView>, info: &crate::NotificationSubscribeInfo) -> Result<(), crate::ErrCode> {
        let uid = Self::safe_get_calling_uid();
        let bundle_name = crate::bundle::get_bundle_name_by_uid(uid).unwrap_or_default();

        let global = get_global();
        let global_arc = std::sync::Arc::clone(global);
        let sender = {
            let guard = global_arc.task_tx.lock().unwrap();
            guard.clone()
        };

        let subscriber_id = subscriber.id();

        let (result_tx, result_rx) = std::sync::mpsc::channel();

        let task = Box::new(move |state: std::sync::Arc<GlobalState>| -> Result<(), crate::ErrCode> {
            let mut list = state.button_record_list.lock().unwrap();
            if list.iter().any(|rec| rec.subscriber.id() == subscriber_id) {
                return Ok(());
            }

             let recipient: std::sync::Arc<dyn crate::DeathRecipient> = std::sync::Arc::new(LiveViewSubscriberDeathRecipient {
                 global: state.clone(),
                 subscriber_id,
                 uid,
                 bundle_name: bundle_name.clone(),
             });

            let mut record = LocalLiveViewSubscriberRecord {
                subscriber,
                bundle_name,
                uid,
                death_recipient: Some(recipient.clone()),
            };

            record.subscriber.add_death_recipient(recipient);
            record.subscriber.on_connected();
            list.push(record);
            std::mem::drop(list);
            // Intentionally do NOT insert uid into live_view_subscribed_list;
            // that is managed separately by add_live_view_subscriber / erase_live_view_subscriber.

            Ok(())
        });

        sender.send((task, result_tx)).map_err(|_| crate::ERR_ANS_TASK_ERR)?;
        result_rx.recv().map_err(|_| crate::ERR_ANS_TASK_ERR)?
    }

    pub fn remove_local_live_view_subscriber(&self, subscriber: &dyn crate::IAnsSubscriberLocalLiveView, info: &crate::NotificationSubscribeInfo) -> Result<(), crate::ErrCode> {
        let global = get_global();
        let global_arc = std::sync::Arc::clone(global);
        let sender = {
            let guard = global_arc.task_tx.lock().unwrap();
            guard.clone()
        };

        let subscriber_id = subscriber.id();

        let (result_tx, result_rx) = std::sync::mpsc::channel();

        let task = Box::new(move |state: std::sync::Arc<GlobalState>| -> Result<(), crate::ErrCode> {
            let mut list = state.button_record_list.lock().unwrap();
            if let Some(index) = list.iter().position(|rec| rec.subscriber.id() == subscriber_id) {
                let mut record = list.remove(index);
                let record_uid = record.uid;
                if let Some(recipient) = record.death_recipient.take() {
                    record.subscriber.remove_death_recipient(recipient);
                }
                record.subscriber.on_disconnected();
                std::mem::drop(list);
                // Intentionally do NOT remove from live_view_subscribed_list;
                // that is managed separately.
                Ok(())
            } else {
                Err(crate::ERR_ANS_INVALID_PARAM)
            }
        });

        sender.send((task, result_tx)).map_err(|_| crate::ERR_ANS_TASK_ERR)?;
        result_rx.recv().map_err(|_| crate::ERR_ANS_TASK_ERR)?
    }
}
// END GENERATED BODY unit.rust.subscriber.local_live_view_subscriber_manager_impl
