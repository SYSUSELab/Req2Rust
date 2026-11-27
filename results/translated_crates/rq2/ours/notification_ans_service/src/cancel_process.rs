pub use crate::*;

// 实现通知取消操作（Cancel, CancelAll, CancelAsBundle 等）。

use crate::preferences::NotificationPreferences;
use crate::subscriber::SubscriberManager;
use crate::timers::TimerManager;
use crate::distributed::DistributedController;
use std::sync::atomic::{AtomicBool, Ordering};

extern "C" {
    fn send_cancel_hisysevent(
        notification_id: i32,
        label: *const std::os::raw::c_char,
        bundle_name: *const std::os::raw::c_char,
        uid: i32,
        result: i32,
    );
    fn RemoveSystemLiveViewNotificationsOfSa(uid: i32);
    fn generate_bundle_option_from_token() -> *mut crate::NotificationBundleOption;
    fn get_current_group_name() -> *const std::os::raw::c_char;
    fn get_current_instance_key() -> *const std::os::raw::c_char;
}

fn send_cancel_hisysevent_for_record(record: &crate::NotificationRecord, result: i32) {
    let label_c = std::ffi::CString::new(record.request.label.as_str()).unwrap_or_default();
    let bundle_name_c = std::ffi::CString::new(record.bundle_option.bundle_name.as_str()).unwrap_or_default();
    let notification_id = record.request.notification_id;
    let uid = record.bundle_option.uid;
    let label_ptr = label_c.as_ptr();
    let bundle_ptr = bundle_name_c.as_ptr();
    unsafe { send_cancel_hisysevent(notification_id, label_ptr, bundle_ptr, uid, result) };
}

// unit_id: unit.rust.cancel.process.cancel_process_struct
// description: 定义通知取消操作的核心上下文，持有共享通知列表、依赖服务和内部状态锁。
// requirements_refs: requirements://ans/files/include_advanced_notification_service_h
// BEGIN GENERATED BODY unit.rust.cancel.process.cancel_process_struct
pub struct CancelProcess {
    notification_list: std::sync::Arc<std::sync::Mutex<Vec<crate::NotificationRecord>>>,
    recent_notifications: std::sync::Arc<std::sync::Mutex<Vec<crate::RecentNotification>>>,
    preferences: std::sync::Arc<NotificationPreferences>,
    subscriber: std::sync::Arc<SubscriberManager>,
    timer: TimerManager,
    distributed: DistributedController,
    queue_initialized: AtomicBool,
    ready: std::sync::Arc<AtomicBool>,
}

impl CancelProcess {
    pub fn new(
        preferences: std::sync::Arc<NotificationPreferences>,
        subscriber: std::sync::Arc<SubscriberManager>,
        timer: TimerManager,
    ) -> Self {
        let ready = std::sync::Arc::new(AtomicBool::new(false));
        let distributed = DistributedController::new(preferences.clone(), ready.clone());
        subscriber.set_manager_weak(std::sync::Arc::downgrade(&subscriber));
        CancelProcess {
            notification_list: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            recent_notifications: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            preferences,
            subscriber,
            timer,
            distributed,
            queue_initialized: AtomicBool::new(false),
            ready,
        }
    }
}
// END GENERATED BODY unit.rust.cancel.process.cancel_process_struct

impl CancelProcess {
    pub fn mark_queue_ready(&self) {
        self.queue_initialized.store(true, Ordering::Release);
        self.distributed.mark_ready();
    }
}

// unit_id: unit.rust.cancel.process.shared_helpers
// description: 提供取消操作中通用的内部辅助方法，包括生成呼叫方 bundle 选项、从列表移除记录、更新近期记录、权限检查等。
// BEGIN GENERATED BODY unit.rust.cancel.process.shared_helpers
impl CancelProcess {
    pub(crate) fn generate_bundle_option(&self) -> Option<crate::NotificationBundleOption> {
        let token_id = crate::access_token_helper::get_calling_token_id();
        if token_id == 0 {
            return None;
        }
        crate::bundle_manager::get_bundle_option_for_token(token_id)
    }

    pub(crate) fn remove_from_notification_list(&self, key: &crate::NotificationKey, bundle: &crate::NotificationBundleOption, check_instance_key: bool) -> Option<crate::NotificationRecord> {
        let mut list = self.notification_list.lock().unwrap();
        if let Some(pos) = list.iter().position(|record| {
            record.request.notification_id == key.notification_id &&
            record.request.label == key.label &&
            record.bundle_option.bundle_name == bundle.bundle_name &&
            record.bundle_option.uid == bundle.uid &&
            (!check_instance_key || record.bundle_option.instance_key == bundle.instance_key) &&
            record.device_id.is_empty()
        }) {
            Some(list.remove(pos))
        } else {
            None
        }
    }

    pub(crate) fn update_recent_notification(&self, record: &crate::NotificationRecord, reason: i32) {
        let recent = crate::RecentNotification::new(record, reason);
        let mut recents = self.recent_notifications.lock().unwrap();
        recents.push(recent);
    }

    pub(crate) fn process_removed_records(&self, mut records: Vec<crate::NotificationRecord>, reason: i32) {
        let mut timer_ids: Vec<i32> = Vec::new();
        for record in &records {
            self.update_recent_notification(record, reason);
            if record.auto_delete_timer_id > 0 {
                timer_ids.push(record.auto_delete_timer_id);
            }
            if self.distributed.is_enabled() {
                let _ = self.distributed.delete(&record);
            }
            send_cancel_hisysevent_for_record(record, reason);
            if !crate::is_click_reason(reason) {
                self.cancel_want_agent(record);
                self.proc_for_delete_live_view(record);
            }
        }
        let max_batch = crate::MAX_CANCELED_PARCELABLE_VECTOR_NUM as usize;
        while !records.is_empty() {
            let batch_size = max_batch.min(records.len());
            let batch: Vec<crate::NotificationRecord> = records.drain(0..batch_size).collect();
            let _ = self.subscriber.batch_notify_canceled(&batch, reason);
        }
        if !timer_ids.is_empty() {
            let _ = self.timer.batch_cancel_timer(&timer_ids);
        }
    }

    pub(crate) fn valid_rights_for_cancel_as_bundle(&self) -> Result<(), crate::ErrCode> {
        if !crate::access_token_helper::verify_native_token() && !crate::access_token_helper::is_system_app() {
            return Err(crate::ERR_ANS_NON_SYSTEM_APP);
        }
        let has_ctrl = crate::access_token_helper::verify_permission("ohos.permission.NOTIFICATION_CONTROLLER");
        let has_agent = crate::access_token_helper::verify_permission("ohos.permission.NOTIFICATION_AGENT_CONTROLLER");
        if !has_ctrl || !has_agent {
            return Err(crate::ERR_ANS_PERMISSION_DENIED);
        }
        Ok(())
    }

    pub(crate) fn check_is_system_app_or_subsystem(&self) -> Result<(), crate::ErrCode> {
        if !crate::access_token_helper::verify_native_token() && !crate::access_token_helper::is_system_app() {
            return Err(crate::ERR_ANS_NON_SYSTEM_APP);
        }
        Ok(())
    }

    pub(crate) fn cancel_prepared_notification(&self, bundle: &crate::NotificationBundleOption, notification_id: i32, label: &str, reason: i32, is_cancel: bool) -> Result<(), crate::ErrCode> {
        if !self.queue_initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let key = crate::NotificationKey { notification_id, label: label.to_string() };
        let mut record = {
            let mut list = self.notification_list.lock().unwrap();
            if let Some(pos) = list.iter().position(|r| {
                r.request.notification_id == key.notification_id &&
                r.request.label == key.label &&
                r.bundle_option.bundle_name == bundle.bundle_name &&
                r.bundle_option.uid == bundle.uid &&
                r.bundle_option.instance_key == bundle.instance_key
            }) {
                if !is_cancel && !list[pos].request.is_remove_allowed {
                    return Err(crate::ERR_ANS_NOTIFICATION_IS_UNALLOWED_REMOVEALLOWED);
                }
                list.remove(pos)
            } else {
                return Err(crate::ERR_ANS_NOTIFICATION_NOT_EXISTS);
            }
        };
        self.update_recent_notification(&record, reason);
        if record.auto_delete_timer_id > 0 {
            let _ = self.timer.batch_cancel_timer(&[record.auto_delete_timer_id]);
        }
        if self.distributed.is_enabled() {
            let _ = self.distributed.delete(&record);
        }
        if !crate::is_click_reason(reason) {
            self.proc_for_delete_live_view(&record);
            self.cancel_want_agent(&record);
        }
        let _ = self.subscriber.notify_canceled(&record, reason, None);
        send_cancel_hisysevent_for_record(&record, reason);
        Ok(())
    }
}
// END GENERATED BODY unit.rust.cancel.process.shared_helpers

impl CancelProcess {
    pub fn remove_notifications_by_slot(&self, bundle: &crate::NotificationBundleOption, slot_type: crate::SlotType, reason: i32) -> Result<(), crate::ErrCode> {
        let mut list = self.notification_list.lock().unwrap();
        let mut removed = Vec::new();
        let mut i = 0;
        while i < list.len() {
            let record = &list[i];
            if record.bundle_option.bundle_name == bundle.bundle_name &&
               record.bundle_option.uid == bundle.uid &&
               record.request.slot_type == slot_type {
                removed.push(list.remove(i));
            } else {
                i += 1;
            }
        }
        drop(list);
        if !removed.is_empty() {
            self.process_removed_records(removed, reason);
        }
        Ok(())
    }

    pub(crate) fn get_notification_keys_by_bundle(&self, bundle: &crate::NotificationBundleOption, only_local: bool) -> Vec<crate::NotificationKey> {
        let list = self.notification_list.lock().unwrap();
        list.iter()
            .filter(|r| r.bundle_option.bundle_name == bundle.bundle_name && r.bundle_option.uid == bundle.uid)
            .filter(|r| !only_local || r.device_id.is_empty())
            .map(|r| crate::NotificationKey {
                notification_id: r.request.notification_id,
                label: r.request.label.clone(),
            })
            .collect()
    }

    pub(crate) fn check_user_id_params(&self, user_id: i32) -> Result<(), crate::ErrCode> {
        if user_id != crate::SUBSCRIBE_USER_INIT {
            if !crate::os_account_helper::check_user_exists(user_id)? {
                return Err(crate::ERROR_USER_NOT_EXIST);
            }
        }
        Ok(())
    }

    pub(crate) fn resolve_uid_by_bundle_name_and_user_id(&self, bundle_name: &str, user_id: i32) -> Result<i32, crate::ErrCode> {
        match crate::bundle_manager::get_default_uid_by_bundle_and_user(bundle_name, user_id) {
            Ok(uid) if uid >= 0 => Ok(uid),
            Ok(_) => Err(crate::ERR_ANS_INVALID_UID),
            Err(e) => Err(e),
        }
    }

    pub(crate) fn resolve_user_id_for_cancel_as_bundle(&self, bundle_option: &crate::NotificationBundleOption) -> Result<i32, crate::ErrCode> {
        let uid = if bundle_option.uid != 0 {
            bundle_option.uid
        } else {
            crate::access_token_helper::AccessTokenHelper {}.get_calling_uid()
        };
        crate::os_account_helper::get_os_account_local_id_from_uid(uid)
    }

    pub fn get_all_notification_keys(&self) -> Vec<crate::NotificationKey> {
        let list = self.notification_list.lock().unwrap();
        list.iter()
            .map(|r| crate::NotificationKey {
                notification_id: r.request.notification_id,
                label: r.request.label.clone(),
            })
            .collect()
    }

    pub(crate) fn remove_records_matching<F>(&self, mut predicate: F) -> Vec<crate::NotificationRecord>
    where F: FnMut(&crate::NotificationRecord) -> bool
    {
        let mut list = self.notification_list.lock().unwrap();
        let mut removed = Vec::new();
        let mut i = 0;
        while i < list.len() {
            if predicate(&list[i]) {
                removed.push(list.swap_remove(i));
            } else {
                i += 1;
            }
        }
        removed
    }

    fn remove_from_list_for_delete_all(&self, key: &crate::NotificationKey, user_id: i32, remove_all: bool) -> Result<Option<crate::NotificationRecord>, crate::ErrCode> {
        let mut list = self.notification_list.lock().unwrap();
        if let Some(pos) = list.iter().position(|record| {
            record.request.notification_id == key.notification_id &&
            record.request.label == key.label &&
            record.get_user_id() == user_id
        }) {
            if !remove_all {
                if list[pos].request.unremovable {
                    return Err(crate::ERR_ANS_NOTIFICATION_IS_UNREMOVABLE);
                }
                if !list[pos].request.is_remove_allowed {
                    return Err(crate::ERR_ANS_NOTIFICATION_IS_UNALLOWED_REMOVEALLOWED);
                }
            }
            Ok(Some(list.remove(pos)))
        } else {
            Ok(None)
        }
    }

    pub fn generate_valid_bundle_option(&self, bo: &crate::NotificationBundleOption) -> Option<crate::NotificationBundleOption> {
        if bo.bundle_name.is_empty() {
            return None;
        }
        if bo.uid == crate::DEFAULT_UID {
            match crate::bundle_manager::get_default_uid_by_bundle_and_user(&bo.bundle_name, crate::SYSTEM_USER_ID) {
                Ok(uid) if uid >= 0 => Some(crate::NotificationBundleOption {
                    bundle_name: bo.bundle_name.clone(),
                    uid,
                    instance_key: bo.instance_key.clone(),
                }),
                _ => None,
            }
        } else {
            Some(bo.clone())
        }
    }

    pub fn cancel_want_agent(&self, record: &crate::NotificationRecord) {
        // Cancel all WantAgent tokens present in the notification request.
        // Matches C++ CancelWantAgent (advanced_notification_service.cpp:1287-1332).
        // Cancel main want agent
        if record.request.want_agent_token != 0 {
            crate::access_token_helper::cancel_want_agent(record.request.want_agent_token);
        }
        // Cancel removal want agent
        if record.request.removal_want_agent != 0 {
            crate::access_token_helper::cancel_want_agent(record.request.removal_want_agent);
        }
        // Cancel max screen want agent
        if record.request.max_screen_want_agent != 0 {
            crate::access_token_helper::cancel_want_agent(record.request.max_screen_want_agent);
        }
        // Cancel action button want agents
        for &token in &record.request.action_want_agents {
            if token != 0 {
                crate::access_token_helper::cancel_want_agent(token);
            }
        }
        // Cancel multiline content line want agents
        for &token in &record.request.multiline_line_want_agents {
            if token != 0 {
                crate::access_token_helper::cancel_want_agent(token);
            }
        }
        // Cancel live view extension want agent
        if record.request.extension_want_agent != 0 {
            crate::access_token_helper::cancel_want_agent(record.request.extension_want_agent);
        }
    }

    pub fn proc_for_delete_live_view(&self, record: &crate::NotificationRecord) {
        Self::safe_remove_system_live_view_of_sa(record.bundle_option.uid);
    }

    fn safe_remove_system_live_view_of_sa(uid: i32) {
        unsafe { RemoveSystemLiveViewNotificationsOfSa(uid) }
    }

    pub fn batch_notify_canceled(&self, records: &[crate::NotificationRecord], reason: i32) {
        let _ = self.subscriber.batch_notify_canceled(records, reason);
    }

    pub fn batch_cancel_timer(&self, timer_ids: &[i32]) {
        self.timer.batch_cancel_timer(timer_ids);
    }

    pub fn check_notification_controller_permission(&self) -> bool {
        crate::access_token_helper::check_notification_controller_permission().is_ok()
    }
}

// unit_id: unit.rust.cancel.process.basic_cancel
// description: 为 CancelProcess 实现基本取消操作：cancel（单个通知取消）和 cancel_all（按调用实例取消所有通知），以及供外部 FFI 使用的 cancel_all_for_bundle。
// calls: unit.rust.cancel.process.shared_helpers
// requirements_refs: requirements://ans/interfaces/if_include_advanced_notification_service_h_function_advancednotificationservice_excutecancelall_1729, requirements://ans/files/include_advanced_notification_service_h
// BEGIN GENERATED BODY unit.rust.cancel.process.basic_cancel
impl CancelProcess {
    pub fn cancel(&self, notification_id: i32, label: &str, instance_key: &str) -> Result<(), crate::ErrCode> {
        let mut bundle_option = match self.generate_bundle_option() {
            Some(bo) => bo,
            None => {
                eprintln!("GenerateBundle option failed.");
                let label_c = std::ffi::CString::new(label).unwrap_or_default();
                let label_ptr = label_c.as_ptr();
                unsafe { send_cancel_hisysevent(notification_id, label_ptr, std::ptr::null(), 0, crate::ERR_ANS_INVALID_BUNDLE) };
                return Err(crate::ERR_ANS_INVALID_BUNDLE);
            }
        };
        bundle_option.instance_key = instance_key.to_string();
        self.cancel_prepared_notification(&bundle_option, notification_id, label, crate::APP_CANCEL_REASON_DELETE, true)
    }

    pub fn cancel_all(&self, instance_key: &str) -> Result<(), crate::ErrCode> {
        if !self.queue_initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let mut bundle_opt = match self.generate_bundle_option() {
            Some(bo) => bo,
            None => return Err(crate::ERR_ANS_INVALID_BUNDLE),
        };
        bundle_opt.instance_key = instance_key.to_string();

        let removed_records = self.remove_records_matching(|record| {
            (record.bundle_option.instance_key.is_empty() || bundle_opt.instance_key.is_empty() || record.bundle_option.instance_key == bundle_opt.instance_key)
                && record.bundle_option.bundle_name == bundle_opt.bundle_name
                && record.bundle_option.uid == bundle_opt.uid
                && record.device_id.is_empty()
        });
        self.process_removed_records(removed_records, crate::APP_CANCEL_ALL_REASON_DELETE);
        Ok(())
    }

    pub fn cancel_all_for_bundle(&self, bundle_option: crate::NotificationBundleOption, reason: i32, distributed_supported: bool) -> Result<(), crate::ErrCode> {
        if !self.queue_initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        // If distributed is supported (compiled in and optionally enabled), only cancel local notifications.
        let only_local = distributed_supported;
        let removed_records = if only_local {
            self.remove_records_matching(|record| {
                record.bundle_option.bundle_name == bundle_option.bundle_name
                    && record.bundle_option.uid == bundle_option.uid
                    && record.device_id.is_empty()
            })
        } else {
            self.remove_records_matching(|record| {
                record.bundle_option.bundle_name == bundle_option.bundle_name
                    && record.bundle_option.uid == bundle_option.uid
            })
        };
        self.process_removed_records(removed_records, reason);
        Ok(())
    }
}
// END GENERATED BODY unit.rust.cancel.process.basic_cancel

// unit_id: unit.rust.cancel.process.as_bundle_cancel
// description: 实现代理取消，允许特权调用者以其他 bundle 的身份取消通知。需要 OHOS_PERMISSION_NOTIFICATION_CONTROLLER 和 OHOS_PERMISSION_NOTIFICATION_AGENT_CONTROLLER 权限。
// calls: unit.rust.cancel.process.shared_helpers
// requirements_refs: requirements://ans/files/src_advanced_notification_manager_advanced_notification_cancel_cpp
// BEGIN GENERATED BODY unit.rust.cancel.process.as_bundle_cancel
impl CancelProcess {
    pub fn cancel_as_bundle(&self, bundle_option: &crate::NotificationBundleOption, notification_id: i32, user_id: i32) -> Result<(), crate::ErrCode> {
        self.check_is_system_app_or_subsystem()?;
        let has_controller = crate::access_token_helper::check_permission("ohos.permission.NOTIFICATION_CONTROLLER");
        let has_agent = crate::access_token_helper::check_permission("ohos.permission.NOTIFICATION_AGENT_CONTROLLER");
        if !has_controller || !has_agent {
            return Err(crate::ERR_ANS_PERMISSION_DENIED);
        }
        self.check_user_id_params(user_id)?;
        let resolved_uid = if bundle_option.uid == crate::DEFAULT_UID {
            match crate::bundle_manager::get_default_uid_by_bundle_and_user(&bundle_option.bundle_name, user_id) {
                Ok(uid) if uid >= 0 => uid,
                Ok(_) => return Err(crate::ERR_ANS_INVALID_UID),
                Err(e) => return Err(e),
            }
        } else {
            bundle_option.uid
        };
        if resolved_uid < 0 {
            return Err(crate::ERR_ANS_INVALID_UID);
        }
        let new_bundle_opt = crate::NotificationBundleOption {
            bundle_name: bundle_option.bundle_name.clone(),
            uid: resolved_uid,
            instance_key: String::new(),
        };
        self.cancel_prepared_notification(&new_bundle_opt, notification_id, "", crate::APP_CANCEL_AS_BUNELE_REASON_DELETE, true)
    }

    pub fn cancel_as_bundle_2(&self, notification_id: i32, representative_bundle: &str, user_id: i32) -> Result<(), crate::ErrCode> {
        let bundle_option = crate::NotificationBundleOption {
            bundle_name: representative_bundle.to_string(),
            uid: crate::DEFAULT_UID,
            instance_key: String::new(),
        };
        self.cancel_as_bundle(&bundle_option, notification_id, user_id)
    }

    pub fn cancel_as_bundle_3(&self, bundle_option: &crate::NotificationBundleOption, notification_id: i32) -> Result<(), crate::ErrCode> {
        let user_id = self.resolve_user_id_for_cancel_as_bundle(bundle_option)?;
        self.cancel_as_bundle(bundle_option, notification_id, user_id)
    }
}
// END GENERATED BODY unit.rust.cancel.process.as_bundle_cancel

// unit_id: unit.rust.cancel.process.group_user_cancel
// description: 实现按组取消和按用户清理通知的操作，包括 cancel_group、remove_group_by_bundle 和 delete_all_by_user。这些操作支持批量清理并具有严格的权限模型。
// calls: unit.rust.cancel.process.shared_helpers
// requirements_refs: requirements://ans/interfaces/if_include_advanced_notification_service_h_function_advancednotificationservice_excutecancelgroupcancel_1727, requirements://ans/files/include_advanced_notification_service_h
// BEGIN GENERATED BODY unit.rust.cancel.process.group_user_cancel
impl CancelProcess {
    pub fn cancel_group(&self, group_name: &str, instance_key: &str) -> Result<(), crate::ErrCode> {
        if !self.queue_initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        if group_name.is_empty() {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let mut bundle_opt = self.generate_bundle_option()
            .ok_or(crate::ERR_ANS_INVALID_BUNDLE)?;
        bundle_opt.instance_key = instance_key.to_string();

        let removed_records = self.remove_records_matching(|record| {
            record.bundle_option.bundle_name == bundle_opt.bundle_name
                && record.bundle_option.uid == bundle_opt.uid
                && record.bundle_option.instance_key == bundle_opt.instance_key
                && record.device_id.is_empty()
                && record.request.group_name == group_name
        });
        self.process_removed_records(removed_records, crate::APP_CANCEL_GROPU_REASON_DELETE);
        Ok(())
    }

    pub fn remove_group_by_bundle(&self, bundle_option: &crate::NotificationBundleOption, group_name: &str) -> Result<(), crate::ErrCode> {
        if !self.queue_initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        self.check_is_system_app_or_subsystem()?;
        if !self.check_notification_controller_permission() {
            return Err(crate::ERR_ANS_PERMISSION_DENIED);
        }
        if group_name.is_empty() {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let valid_bundle = self.generate_valid_bundle_option(bundle_option)
            .ok_or(crate::ERR_ANS_INVALID_BUNDLE)?;

        let group = group_name.to_string();
        let removed_records = self.remove_records_matching(|record| {
            record.bundle_option.bundle_name == valid_bundle.bundle_name
                && record.bundle_option.uid == valid_bundle.uid
                && record.request.group_name == group
                && record.request.is_remove_allowed
                && !record.request.unremovable
                && record.device_id.is_empty()
        });
        self.process_removed_records(removed_records, crate::APP_REMOVE_GROUP_REASON_DELETE);
        Ok(())
    }

    pub fn delete_all_by_user(&self, user_id: i32) -> Result<(), crate::ErrCode> {
        if !self.queue_initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        self.check_is_system_app_or_subsystem()?;
        if !self.check_notification_controller_permission() {
            return Err(crate::ERR_ANS_PERMISSION_DENIED);
        }
        self.delete_all_by_user_impl(user_id, crate::APP_REMOVE_ALL_USER_REASON_DELETE, false)
    }


    fn delete_all_by_user_impl(&self, user_id: i32, reason: i32, remove_all: bool) -> Result<(), crate::ErrCode> {
        if user_id <= crate::SUBSCRIBE_USER_INIT {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let removed_records = self.remove_records_matching(|record| {
            record.get_user_id() == user_id
                && (remove_all || (record.request.is_remove_allowed && !record.request.unremovable))
        });
        self.process_removed_records(removed_records, reason);
        let _ = self.preferences.remove_notifications_for_user(user_id);
        Ok(())
    }

    pub fn delete_all_by_user_internal(&self, user_id: i32) -> Result<(), crate::ErrCode> {
        if !self.queue_initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        self.delete_all_by_user_impl(user_id, crate::USER_REMOVED_REASON_DELETE, true)
    }
}

// END GENERATED BODY unit.rust.cancel.process.group_user_cancel

// unit_id: unit.rust.cancel.process.global_cancel_process
// description: 提供 CancelProcess 的全局单例，供 FFI 入口和其他模块访问。
// BEGIN GENERATED BODY unit.rust.cancel.process.global_cancel_process
pub static GLOBAL_CANCEL_PROCESS: std::sync::OnceLock<CancelProcess> = std::sync::OnceLock::new();

pub fn init_cancel_process(cp: CancelProcess) -> Result<(), CancelProcess> {
    GLOBAL_CANCEL_PROCESS.set(cp)
}

pub fn get_cancel_process() -> Option<&'static CancelProcess> {
    GLOBAL_CANCEL_PROCESS.get()
}
// END GENERATED BODY unit.rust.cancel.process.global_cancel_process

// unit_id: unit.rust.cancel.process.excute_cancel_all_ffi
// description: 外部 FFI 接口：取消指定 bundle 的所有通知，直接接收 bundle 选项而非从 token 派生。
// calls: unit.rust.cancel.process.global_cancel_process, unit.rust.cancel.process.basic_cancel
// requirements_refs: requirements://ans/interfaces/if_include_advanced_notification_service_h_function_advancednotificationservice_excutecancelall_1729
// BEGIN GENERATED BODY unit.rust.cancel.process.excute_cancel_all_ffi
pub unsafe extern "C" fn ExcuteCancelAll(bundleOption: NotificationBundleOption, reason: i32) -> ErrCode {
    match crate::cancel_process::GLOBAL_CANCEL_PROCESS.get() {
        Some(cancel_process) => match cancel_process.cancel_all_for_bundle(bundleOption, reason, false) {
            Ok(()) => 0,
            Err(e) => e,
        },
        None => crate::ERR_ANS_SERVICE_NOT_READY,
    }
}
// END GENERATED BODY unit.rust.cancel.process.excute_cancel_all_ffi

// unit_id: unit.rust.cancel.process.excute_cancel_group_cancel_ffi
// description: 外部 FFI 接口：执行组取消操作，通过调用上下文获取必要的参数（bundle 选项和 group 名称）。
// calls: unit.rust.cancel.process.global_cancel_process, unit.rust.cancel.process.group_user_cancel
// requirements_refs: requirements://ans/interfaces/if_include_advanced_notification_service_h_function_advancednotificationservice_excutecancelgroupcancel_1727
// BEGIN GENERATED BODY unit.rust.cancel.process.excute_cancel_group_cancel_ffi
fn safe_excute_cancel_group_cancel() -> crate::ErrCode {
    let cancel_process = match crate::GLOBAL_CANCEL_PROCESS.get() {
        Some(p) => p,
        None => return crate::ERR_ANS_SERVICE_NOT_READY,
    };

    let _bundle_ptr = unsafe { generate_bundle_option_from_token() };
    if _bundle_ptr.is_null() {
        return crate::ERR_ANS_INVALID_BUNDLE;
    }

    let group_name_ptr = unsafe { get_current_group_name() };
    if group_name_ptr.is_null() {
        return crate::ERR_ANS_INVALID_PARAM;
    }
    let group_name = unsafe { std::ffi::CStr::from_ptr(group_name_ptr) };
    let group_name = match group_name.to_str() {
        Ok(s) => s,
        Err(_) => return crate::ERR_ANS_INVALID_PARAM,
    };
    if group_name.is_empty() {
        return crate::ERR_ANS_INVALID_PARAM;
    }

    let instance_key_ptr = unsafe { get_current_instance_key() };
    let instance_key = if instance_key_ptr.is_null() {
        ""
    } else {
        let cstr = unsafe { std::ffi::CStr::from_ptr(instance_key_ptr) };
        match cstr.to_str() {
            Ok(s) => s,
            Err(_) => return crate::ERR_ANS_INVALID_PARAM,
        }
    };

    match cancel_process.cancel_group(group_name, instance_key) {
        Ok(()) => 0,
        Err(e) => e,
    }
}

pub unsafe extern "C" fn ExcuteCancelGroupCancel() -> crate::ErrCode {
    safe_excute_cancel_group_cancel()
}
// END GENERATED BODY unit.rust.cancel.process.excute_cancel_group_cancel_ffi
