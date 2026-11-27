#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

// 声明 crate 公共接口和共享类型，重新导出子模块。

use crate::json_parser::Value as JsonValue;

// C++ WantParams supports bool, int, string values. Represent that as Variant.
#[derive(Clone, Debug, PartialEq)]
pub enum Variant {
    Bool(bool),
    Int(i32),
    String(String),
}

#[derive(Clone, Debug)]
pub struct NotificationTemplate {
    pub template_data: String, // placeholder for real template content
}

// unit_id: unit.rust.lib.notification_record
// description: 核心通知记录，包含请求、bundle 选项、slot 信息、第三方/原子服务标志以及多个定时器 ID。
// requirements_refs: requirements://ans/files/include_notification_record_h
// BEGIN GENERATED BODY unit.rust.lib.notification_record
#[derive(Clone)] pub struct NotificationRecord {
    pub request: NotificationRequest,
    pub bundle_option: NotificationBundleOption,
    pub slot: Option<NotificationSlot>,
    pub is_thirdparty: bool,
    pub is_atomic_service: bool,
    pub finish_timer_id: i32,
    pub update_timer_id: i32,
    pub archive_timer_id: i32,
    pub auto_delete_timer_id: i32,
    pub device_id: String,
    pub flags: u32,
    pub target_device_type: String,
    pub finish_status: std::sync::Arc<std::sync::atomic::AtomicI32>,
}
// END GENERATED BODY unit.rust.lib.notification_record

impl Default for NotificationRecord {
    fn default() -> Self {
        NotificationRecord {
            request: NotificationRequest::default(),
            bundle_option: NotificationBundleOption::default(),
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
        }
    }
}

// unit_id: unit.rust.lib.notification_request
// description: 通知请求的完整数据表示，包含标识、槽位类型、creator/owner 信息、代理通知标志等。
// BEGIN GENERATED BODY unit.rust.lib.notification_request
#[derive(Clone)] pub struct NotificationRequest {
    pub notification_id: i32,
    pub label: String,
    pub slot_type: crate::SlotType,
    pub creator_uid: i32,
    pub creator_pid: i32,
    pub creator_bundle_name: String,
    pub creator_user_id: i32,
    pub owner_uid: i32,
    pub owner_bundle_name: String,
    pub owner_user_id: i32,
    pub additional_data: std::collections::HashMap<String, Variant>,
    pub is_atomic_service_notification: bool,
    pub receiver_user_id: i32,
    pub is_agent_notification: bool,
    pub extend_info_data: std::collections::HashMap<String, String>,
    pub live_view_content: Option<LiveViewContent>,
    pub is_in_progress: bool,
    pub is_remove_allowed: bool,
    pub auto_deleted_time: i64,
    pub group_name: String,
    pub unremovable: bool,
    pub finish_deadline: i64,
    pub update_deadline: i64,
    pub archive_deadline: i64,
    pub agent_bundle: Option<crate::NotificationBundleOption>,
    pub is_not_distributed: bool,
    pub control_flags: u64,
    pub content_type: NotificationContentType,
    pub classification: String,
    pub live_view_type_code: i32,
    pub is_system_app: bool,
    pub is_force_distributed: bool,
    pub device_flags: std::collections::HashMap<String, u32>,
    pub enable_light: bool,
    pub led_light_color: i32,
    pub enable_vibration: bool,
    pub vibration_style: i32,
    pub enable_sound: bool,
    pub sound: String,
    pub app_message_id: String,
    pub distributed_collaborate: bool,
    pub is_update_by_owner_allowed: bool,
    pub visibleness: i32,
    pub device_status: std::collections::HashMap<String, String>,
    pub template: Option<NotificationTemplate>,
    pub flags: u32,
    pub want_agent_token: u64,
    pub removal_want_agent: u64,
    pub max_screen_want_agent: u64,
    pub action_want_agents: Vec<u64>,
    pub multiline_line_want_agents: Vec<u64>,
    pub extension_want_agent: u64,
}

impl Default for NotificationRequest {
    fn default() -> Self {
        NotificationRequest {
            notification_id: 0,
            label: String::new(),
            slot_type: SlotType::OTHER,
            creator_uid: 0,
            creator_pid: 0,
            creator_bundle_name: String::new(),
            creator_user_id: 0,
            owner_uid: 0,
            owner_bundle_name: String::new(),
            owner_user_id: SUBSCRIBE_USER_INIT,
            receiver_user_id: SUBSCRIBE_USER_INIT,
            additional_data: std::collections::HashMap::new(),
            is_atomic_service_notification: false,
            is_agent_notification: false,
            extend_info_data: std::collections::HashMap::new(),
            live_view_content: None,
            is_in_progress: false,
            is_remove_allowed: true,
            auto_deleted_time: 0,
            group_name: String::new(),
            unremovable: false,
            finish_deadline: 0,
            update_deadline: 0,
            archive_deadline: 0,
            agent_bundle: None,
            is_not_distributed: false,
            control_flags: 0,
            content_type: NotificationContentType::default(),
            classification: String::new(),
            live_view_type_code: 0,
            is_system_app: false,
            is_force_distributed: false,
            device_flags: std::collections::HashMap::new(),
            enable_light: false,
            led_light_color: 0,
            enable_vibration: false,
            vibration_style: 0,
            enable_sound: false,
            sound: String::new(),
            visibleness: 0,
            device_status: std::collections::HashMap::new(),
            app_message_id: String::new(),
            distributed_collaborate: false,
            is_update_by_owner_allowed: false,
            template: None,
            flags: 0,
            want_agent_token: 0,
            removal_want_agent: 0,
            max_screen_want_agent: 0,
            action_want_agents: Vec::new(),
            multiline_line_want_agents: Vec::new(),
            extension_want_agent: 0,
        }
    }
}
// END GENERATED BODY unit.rust.lib.notification_request

// unit_id: unit.rust.lib.notification_bundle_option
// description: 用于标识一个应用 bundle 及其用户 ID，所有模块必须使用此结构体。
// requirements_refs: requirements://ans/files/include_notification_preferences_h
// BEGIN GENERATED BODY unit.rust.lib.notification_bundle_option
#[derive(Clone, Debug, PartialEq)] pub struct NotificationBundleOption {
    pub bundle_name: String,
    pub uid: i32,
    pub instance_key: String,
}

impl Default for NotificationBundleOption {
    fn default() -> Self {
        Self {
            bundle_name: String::new(),
            uid: 0,
            instance_key: String::new(),
        }
    }
}
// END GENERATED BODY unit.rust.lib.notification_bundle_option

#[derive(Clone, Debug)]
pub struct DistributedBundleOption {
    pub bundle: NotificationBundleOption,
    pub enabled: bool,
}

impl DistributedBundleOption {
    pub fn new(bundle_name: &str, uid: i32, enabled: bool) -> Self {
        DistributedBundleOption {
            bundle: NotificationBundleOption { bundle_name: bundle_name.to_string(), uid, instance_key: String::new() },
            enabled,
        }
    }
}

// unit_id: unit.rust.lib.notification_slot
// description: 通知槽位配置，包括槽位类型、强制控制标志和提醒标志。
// requirements_refs: requirements://ans/files/include_notification_preferences_h
// BEGIN GENERATED BODY unit.rust.lib.notification_slot
#[derive(Clone)] pub struct NotificationSlot {
    pub slot_type: crate::SlotType,
    pub force_control: bool,
    pub reminder_flags: u32,
    pub enabled: bool,
    pub can_enable_light: bool,
    pub led_light_color: i32,
    pub can_vibrate: bool,
    pub vibration_style: i32,
    pub sound: String,
    pub lock_screen_visibleness: i32,
    pub authorized: bool,
}

impl Default for NotificationSlot {
    fn default() -> Self {
        NotificationSlot {
            slot_type: crate::SlotType::OTHER,
            force_control: false,
            reminder_flags: 0,
            enabled: true,
            can_enable_light: false,
            led_light_color: 0,
            can_vibrate: false,
            vibration_style: 0,
            sound: String::new(),
            lock_screen_visibleness: 0,
            authorized: false,
        }
    }
}

impl NotificationSlot {
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn apply_to_request(&self, request: &mut crate::NotificationRequest) {
        if self.can_enable_light {
            request.enable_light = true;
            request.led_light_color = self.led_light_color;
        } else {
            request.enable_light = false;
        }
        if self.can_vibrate {
            request.enable_vibration = true;
            request.vibration_style = self.vibration_style;
        } else {
            request.enable_vibration = false;
        }
        if !self.sound.is_empty() {
            request.enable_sound = true;
            request.sound = self.sound.clone();
        } else {
            request.enable_sound = false;
        }
        // VisiblenessType::NO_OVERRIDE = 0
        if request.visibleness == 0 {
            request.visibleness = self.lock_screen_visibleness;
        }
    }
}
// END GENERATED BODY unit.rust.lib.notification_slot

// unit_id: unit.rust.lib.err_code
// description: 错误码类型，是 i32 的别名，所有操作返回此类型以表示成功或错误原因。
// BEGIN GENERATED BODY unit.rust.lib.err_code
pub type ErrCode = i32;
// END GENERATED BODY unit.rust.lib.err_code

// Error codes from C++ ans_inner_errors.h, mapped to i32.
pub const ERR_ANS_SERVICE_NOT_READY: ErrCode = 1;
pub const ERR_ANS_SERVICE_NOT_CONNECTED: ErrCode = 2;
pub const ERR_ANS_INVALID_PARAM: ErrCode = 3;
pub const ERR_ANS_INVALID_UID: ErrCode = 4;
pub const ERR_ANS_NOT_SYSTEM_SERVICE: ErrCode = 5;
pub const ERR_ANS_INVALID_PID: ErrCode = 6;
pub const ERR_ANS_INVALID_BUNDLE: ErrCode = 7;
pub const ERR_ANS_NOT_ALLOWED: ErrCode = 8;
pub const ERR_ANS_PARCELABLE_FAILED: ErrCode = 9;
pub const ERR_ANS_TRANSACT_FAILED: ErrCode = 10;
pub const ERR_ANS_REMOTE_DEAD: ErrCode = 11;
pub const ERR_ANS_NO_MEMORY: ErrCode = 12;
pub const ERR_ANS_TASK_ERR: ErrCode = 13;
pub const ERR_ANS_NON_SYSTEM_APP: ErrCode = 14;
pub const ERR_ANS_PERMISSION_DENIED: ErrCode = 15;
pub const ERR_ANS_NOTIFICATION_NOT_EXISTS: ErrCode = 16;
pub const ERR_ANS_NOTIFICATION_IS_UNREMOVABLE: ErrCode = 17;
pub const ERR_ANS_OVER_MAX_ACTIVE_PERSECOND: ErrCode = 18;
pub const ERR_ANS_ICON_OVER_SIZE: ErrCode = 19;
pub const ERR_ANS_PICTURE_OVER_SIZE: ErrCode = 20;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED: ErrCode = 21;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_NOT_EXIST: ErrCode = 22;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST: ErrCode = 23;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_TYPE_NOT_EXIST: ErrCode = 24;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_SLOTGROUP_NOT_EXIST: ErrCode = 25;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_SLOTGROUP_ID_INVALID: ErrCode = 26;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_SLOTGROUP_EXCEED_MAX_NUM: ErrCode = 27;
pub const ERR_ANS_PREFERENCES_NOTIFICATION_READ_TEMPLATE_CONFIG_FAILED: ErrCode = 28;
pub const ERR_ANS_DISTRIBUTED_OPERATION_FAILED: ErrCode = 29;
pub const ERR_INVALID_OPERATION: ErrCode = -999; // approximate; matches OHOS ERR_INVALID_OPERATION
pub const ERR_ANS_DISTRIBUTED_GET_INFO_FAILED: ErrCode = 30;
pub const ERR_ANS_NOTIFICATION_IS_UNALLOWED_REMOVEALLOWED: ErrCode = 31;
pub const ERR_ANS_GET_ACTIVE_USER_FAILED: ErrCode = 32;
pub const ERR_ANS_SUBSCRIBER_IS_DELETING: ErrCode = 33;
pub const DISABLE_SLOT_REASON_DELETE: i32 = 12;
pub const DISABLE_NOTIFICATION_REASON_DELETE: i32 = 13;
pub const ERR_ANS_DLP_HAP: ErrCode = 35;
pub const ERR_ANS_PUSH_CHECK_FAILED: ErrCode = 36;
pub const ERR_ANS_DIALOG_POP_SUCCEEDED: ErrCode = 37;
pub const ERR_ANS_DIALOG_IS_POPPING: ErrCode = 38;
pub const ERR_ANS_PUSH_CHECK_UNREGISTERED: ErrCode = 39;
pub const ERR_ANS_REPEAT_CREATE: ErrCode = 40;
pub const ERR_ANS_END_NOTIFICATION: ErrCode = 41;
pub const ERR_ANS_EXPIRED_NOTIFICATION: ErrCode = 42;
pub const ERR_ANS_PUSH_CHECK_NETWORK_UNREACHABLE: ErrCode = 43;
pub const ERR_ANS_PUSH_CHECK_EXTRAINFO_INVALID: ErrCode = 44;
pub const ERR_ANS_OVER_MAX_UPDATE_PERSECOND: ErrCode = 45;
pub const ERR_ANS_DUPLICATE_MSG: ErrCode = 46;
pub const ERR_ANS_NO_AGENT_SETTING: ErrCode = 47;
pub const ERR_ANS_NO_PROFILE_TEMPLATE: ErrCode = 48;
pub const ERR_ANS_ENCRYPT_FAIL: ErrCode = 49;
pub const ERR_ANS_DECRYPT_FAIL: ErrCode = 50;
pub const ERR_ANS_REJECTED_WITH_DISABLE_NOTIFICATION: ErrCode = 51;
pub const ERR_ANS_OPERATION_TIMEOUT: ErrCode = 52;
pub const ERR_ANS_LOCAL_SUBSCRIBE_CHECK_FAILED: ErrCode = 53;
pub const SUBSCRIBE_USER_SYSTEM_BEGIN: i32 = 0;
pub const SUBSCRIBE_USER_SYSTEM_END: i32 = 99;

// Cancel reason constants
pub const APP_CANCEL_REASON_DELETE: i32 = 8;
pub const APP_CANCEL_ALL_REASON_DELETE: i32 = 9;
pub const APP_CANCEL_AS_BUNELE_REASON_DELETE: i32 = 14;
pub const APP_CANCEL_AS_BUNELE_WITH_AGENT_REASON_DELETE: i32 = 15;
pub const APP_CANCEL_GROPU_REASON_DELETE: i32 = 9;
pub const APP_REMOVE_GROUP_REASON_DELETE: i32 = 12;
pub const SUBSCRIBE_USER_INIT: i32 = -1;
pub const SUBSCRIBE_USER_ALL: i32 = -2;
pub const DEFAULT_UID: i32 = 0;
pub const MAX_CANCELED_PARCELABLE_VECTOR_NUM: i32 = 200;

pub const APP_CANCEL_REASON_CLICK: i32 = 1;
pub const APP_CANCEL_REASON_DISTRIBUTED_COLLABORATIVE_CLICK: i32 = 13;

pub fn is_click_reason(reason: i32) -> bool {
    reason == APP_CANCEL_REASON_CLICK || reason == APP_CANCEL_REASON_DISTRIBUTED_COLLABORATIVE_CLICK
}
pub const USER_REMOVED_REASON_DELETE: i32 = 10;
pub const ERR_ANS_DATASHARE_QUERY_FAILED: ErrCode = 54;
pub const CONTROL_BY_SMART_REMINDER: u64 = 1 << 15;
pub const SILENT_REMINDER__SLOT_FLAGS: u32 = 32;
pub const DEFAULT_SLOT_FLAGS: u32 = 59;
pub const ERROR_USER_NOT_EXIST: ErrCode = 1600008;
pub const OHOS_PERMISSION_SET_UNREMOVABLE_NOTIFICATION: &str = "ohos.permission.SET_UNREMOVABLE_NOTIFICATION";
pub const APP_REMOVE_ALL_USER_REASON_DELETE: i32 = 12;
pub const DEVICE_TYPE_UNKNOWN: i32 = 0;
pub const DEVICE_TYPE_LITE_WEARABLE: i32 = 1;
pub const DEVICE_TYPE_WEARABLE: i32 = 2;
pub const DEVICE_TYPE_PC: i32 = 3;
pub const DEVICE_TYPE_PAD: i32 = 4;

pub fn device_type_from_str(s: &str) -> i32 {
    match s {
        "wearable" => DEVICE_TYPE_WEARABLE,
        "litewearable" => DEVICE_TYPE_LITE_WEARABLE,
        "pc" => DEVICE_TYPE_PC,
        "pad" => DEVICE_TYPE_PAD,
        _ => DEVICE_TYPE_UNKNOWN,
    }
}
pub const DATA_DEVICE_STATUS_SIZE: usize = 4;
pub const CURRENT_DEVICE_TYPE: &str = "current_device";
pub const WEARABLE_DEVICE_TYPE: &str = "wearable";
pub const LITEWEARABLE_DEVICE_TYPE: &str = "litewearable";
pub const PC_DEVICE_TYPE: &str = "pc";
pub const PAD_DEVICE_TYPE: &str = "pad";
pub const SYSTEM_USER_ID: i32 = 100;
pub const ERROR_INTERNAL_ERROR: ErrCode = 1600001;

pub fn get_notification_user_id(notification: &NotificationRecord) -> i32 {
    notification.request.creator_user_id
}

pub fn is_system_user(uid: i32) -> bool {
    uid == SYSTEM_USER_ID
}

/// Orchestrates slot enabled change. Call this from the service layer after SetEnabledForBundleSlot.
pub fn apply_slot_enabled_change(
    prefs: &NotificationPreferences,
    cancel: &CancelProcess,
    bundle: &NotificationBundleOption,
    slot_type: SlotType,
    enabled: bool,
    force_control: bool,
) -> Result<(), ErrCode> {
    // 1. Update slot enabled/forceControl and persist.
    prefs.set_enabled_for_bundle_slot(bundle, slot_type, enabled, force_control)?;

    // 2. Conditionally remove notifications, mirroring C++ AddSlotThenPublishEvent.
    if !enabled {
        cancel.remove_notifications_by_slot(bundle, slot_type, crate::DISABLE_SLOT_REASON_DELETE)
    } else if !force_control {
        let state = prefs.get_notifications_enabled_for_bundle(bundle)?;
        let allowed = matches!(state, SwitchState::SystemDefaultOn | SwitchState::UserModifiedOn);
        if !allowed {
            cancel.remove_notifications_by_slot(bundle, slot_type, crate::DISABLE_NOTIFICATION_REASON_DELETE)
        } else {
            Ok(())
        }
    } else {
        Ok(())
    }
}

// Additional types needed by the module
pub struct NotificationKey {
    pub notification_id: i32,
    pub label: String,
}

pub struct RecentNotification {
    pub record: NotificationRecord,
    pub reason: i32,
}

impl RecentNotification {
    pub fn new(record: &NotificationRecord, reason: i32) -> Self {
        RecentNotification { record: record.clone(), reason }
    }
}

pub struct NotificationSubscribeInfo {
    pub app_user_id: i32,
    pub app_names: Vec<String>,
    pub slot_types: Vec<crate::SlotType>,
    pub device_type: String,
    pub caller_uid: i32,
    pub filter_type: i32,
    pub need_notify_application_changed: bool,
    pub need_notify_response: bool,
    pub is_subscribe_self: bool,
}

pub struct NotificationOperationInfo {
    device_id: std::cell::RefCell<String>,
}

impl Default for NotificationOperationInfo {
    fn default() -> Self {
        Self { device_id: std::cell::RefCell::new(String::new()) }
    }
}

impl NotificationOperationInfo {
    pub fn set_device_id(&self, device_id: &str) {
        *self.device_id.borrow_mut() = device_id.to_string();
    }

    pub fn get_device_id(&self) -> String {
        self.device_id.borrow().clone()
    }
}

pub struct NotificationSortingMap;
#[derive(Clone, Copy, PartialEq)]
pub enum NotificationContentType {
    BasicText,
    LongText,
    Picture,
    LocalLiveView,
    CommonLiveView,
    SystemLiveView,
}

impl Default for NotificationContentType {
    fn default() -> Self { NotificationContentType::BasicText }
}

#[derive(Clone, Default)]
pub struct LiveViewContent {
    pub is_only_local_update: bool,
}

impl LiveViewContent {
    pub fn get_is_only_local_update(&self) -> bool { self.is_only_local_update }
}

pub struct BadgeNumberCallbackData {
    pub uid: i32,
    pub bundle_name: String,
}

pub trait IAnsSubscriber: Send + Sync {
    fn on_connected(&self);
    fn on_disconnected(&self);
    fn on_consumed(&self, notification: &NotificationRecord);
    fn on_consumed_list(&self, notifications: &[crate::NotificationRecord], sorting_map: Option<&crate::NotificationSortingMap>);
    fn on_canceled(&self, notification: &crate::NotificationRecord, delete_reason: i32, sorting_map: Option<&crate::NotificationSortingMap>);
    fn on_updated(&self, sorting_map: &crate::NotificationSortingMap);
    fn on_badge_changed(&self, badge_data: &crate::BadgeNumberCallbackData);
    fn id(&self) -> u64;
    fn on_operation_response(&self, operation: &crate::NotificationOperationInfo, func_result: &mut i32) -> Result<(), crate::ErrCode> { Ok(()) }
    fn as_object(&self) -> Box<dyn crate::RemoteObject> { Box::new(NoOpRemoteObject) }
    fn on_do_not_disturb_date_changed(&self, _user_id: i32, _date: &crate::NotificationDoNotDisturbDate, _bundle_name: Option<&str>) {}
}

pub trait IAnsSubscriberLocalLiveView: Send + Sync {
    fn id(&self) -> u64;
    fn on_connected(&self);
    fn on_disconnected(&self);
    fn add_death_recipient(&self, recipient: std::sync::Arc<dyn crate::DeathRecipient>);
    fn remove_death_recipient(&self, recipient: std::sync::Arc<dyn crate::DeathRecipient>);
}

// unit_id: unit.rust.lib.slot_type
// description: 通知槽位类型枚举，精确匹配 C++ 定义的 SlotType 枚举值，禁止新增变体。
/// BEGIN GENERATED BODY unit.rust.lib.slot_type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlotType {
    SOCIAL_COMMUNICATION,
    SERVICE_REMINDER,
    CONTENT_INFORMATION,
    OTHER,
    LIVE_VIEW,
    CUSTOMER_SERVICE,
    EMERGENCY_INFORMATION,
}

impl Default for SlotType {
    fn default() -> Self { SlotType::OTHER }
}

impl std::fmt::Display for SlotType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SlotType::SOCIAL_COMMUNICATION => write!(f, "SOCIAL_COMMUNICATION"),
            SlotType::SERVICE_REMINDER => write!(f, "SERVICE_REMINDER"),
            SlotType::CONTENT_INFORMATION => write!(f, "CONTENT_INFORMATION"),
            SlotType::OTHER => write!(f, "OTHER"),
            SlotType::LIVE_VIEW => write!(f, "LIVE_VIEW"),
            SlotType::CUSTOMER_SERVICE => write!(f, "CUSTOMER_SERVICE"),
            SlotType::EMERGENCY_INFORMATION => write!(f, "EMERGENCY_INFORMATION"),
        }
    }
}
// END GENERATED BODY unit.rust.lib.slot_type

pub trait DeathRecipient: Send + Sync {
    fn on_remote_died(&self);
}

pub trait RemoteObject: Send + Sync {
    fn add_death_recipient(&self, recipient: std::sync::Arc<dyn DeathRecipient>) -> Result<(), crate::ErrCode>;
    fn remove_death_recipient(&self, recipient: std::sync::Arc<dyn DeathRecipient>) -> Result<(), crate::ErrCode>;
}

struct NoOpRemoteObject;
impl RemoteObject for NoOpRemoteObject {
    fn add_death_recipient(&self, _: std::sync::Arc<dyn DeathRecipient>) -> Result<(), crate::ErrCode> { Ok(()) }
    fn remove_death_recipient(&self, _: std::sync::Arc<dyn DeathRecipient>) -> Result<(), crate::ErrCode> { Ok(()) }
}

// unit_id: unit.rust.lib.notification_service
// description: 核心服务 trait，所有通知服务实现必须遵循；外部通过此 trait 调用发布和取消功能。
// requirements_refs: requirements://ans/files/include_advanced_notification_service_h, requirements://ans/files/src_advanced_notification_service_cpp
// BEGIN GENERATED BODY unit.rust.lib.notification_service
pub trait NotificationService {
    fn publish(&self, request: &crate::NotificationRequest) -> Result<(), crate::ErrCode>;
    fn cancel(&self, id: i32, label: &str) -> Result<(), crate::ErrCode>;
}
// END GENERATED BODY unit.rust.lib.notification_service

// unit_id: unit.rust.lib.impl_notification_record
// description: 为 NotificationRecord 提供状态查询和修改方法。
// BEGIN GENERATED BODY unit.rust.lib.impl_notification_record
impl NotificationRecord {
    /// Checks if the notification has started (is atomic service or has a finish timer).
    pub fn is_started(&self) -> bool {
        self.finish_timer_id > 0
    }

    /// Sets the notification slot.
    pub fn set_slot(&mut self, slot: crate::NotificationSlot) {
        self.slot = Some(slot);
    }

    pub fn get_user_id(&self) -> i32 {
        self.request.owner_user_id
    }

    pub fn get_receiver_user_id(&self) -> i32 {
        self.request.receiver_user_id
    }
}
// END GENERATED BODY unit.rust.lib.impl_notification_record

// unit_id: unit.rust.lib.impl_notification_request
// description: 为 NotificationRequest 提供有效性检查。
// BEGIN GENERATED BODY unit.rust.lib.impl_notification_request
impl NotificationRequest {
    pub fn is_valid(&self) -> bool {
        self.notification_id > 0
            && !self.label.is_empty()
            && self.slot_type != crate::SlotType::OTHER
    }

    pub fn is_atomic_service_notification(&self) -> bool { self.is_atomic_service_notification }
    pub fn is_anco_notification(&self) -> bool {
        matches!(self.additional_data.get("is_ancoNotification"), Some(&Variant::Bool(true)))
    }

    pub fn is_local_live_view(&self) -> bool { self.content_type == NotificationContentType::LocalLiveView }
    pub fn is_common_live_view(&self) -> bool { self.content_type == NotificationContentType::CommonLiveView }
    pub fn is_system_live_view(&self) -> bool { self.content_type == NotificationContentType::SystemLiveView }
    pub fn is_in_progress(&self) -> bool { self.is_in_progress }
    pub fn set_in_progress(&mut self, val: bool) { self.is_in_progress = val; }
    pub fn is_remove_allowed(&self) -> bool { self.is_remove_allowed }
    pub fn set_remove_allowed(&mut self, val: bool) { self.is_remove_allowed = val; }
    pub fn is_update_by_owner(&self) -> bool { self.is_update_by_owner_allowed }
    pub fn set_update_by_owner(&mut self, val: bool) { self.is_update_by_owner_allowed = val; }
    pub fn is_only_local_update(&self) -> bool { self.live_view_content.as_ref().map_or(false, |c| c.get_is_only_local_update()) }
    pub fn get_template(&self) -> Option<&NotificationTemplate> { self.template.as_ref() }
    pub fn set_template(&mut self, t: NotificationTemplate) { self.template = Some(t); }
    pub fn get_live_view_content(&self) -> Option<LiveViewContent> { None }
    pub fn set_device_flags(&mut self, device: String, flags: u32) {
        self.device_flags.insert(device, flags);
    }
    pub fn add_device_status(&mut self, device: String, status: String) {
        self.device_status.insert(device, status);
    }
    pub fn get_device_flags(&self, device: &str) -> u32 {
        *self.device_flags.get(device).unwrap_or(&0)
    }
    pub fn get_device_unique_id(&self) -> Option<String> { self.extend_info_data.get("notification_collaboration_deviceId").cloned() }
    pub fn has_user_input_button(&self) -> bool { false }
}

impl NotificationRequest {
    /// Returns whether the notification's distributed collaboration mode is enabled.
    pub fn is_distributed_collaborate(&self) -> bool {
        self.distributed_collaborate
    }

    /// Generates a unique key for duplicate detection; mirrors C++ GenerateUniqueKey.
    pub fn generate_unique_key(&self) -> String {
        let type_flag = if self.slot_type == crate::SlotType::LIVE_VIEW { 1 } else { 0 };
        if self.is_agent_notification {
            format!(
                "{}_{}_{}_{}_{}",
                self.owner_uid, self.owner_bundle_name, self.owner_user_id, type_flag, self.app_message_id
            )
        } else {
            format!(
                "{}_{}_{}_{}_{}",
                self.creator_uid, self.creator_bundle_name, self.creator_user_id, type_flag, self.app_message_id
            )
        }
    }

    /// Generates a distributed unique key; mirrors C++ GenerateDistributedUniqueKey.
    pub fn generate_distributed_unique_key(&self) -> String {
        let type_flag = if self.slot_type == crate::SlotType::LIVE_VIEW { 1 } else { 0 };
        if self.is_agent_notification {
            format!(
                "{}_{}_{}_{}",
                self.owner_bundle_name, self.owner_user_id, type_flag, self.app_message_id
            )
        } else {
            format!(
                "{}_{}_{}_{}",
                self.creator_bundle_name, self.creator_user_id, type_flag, self.app_message_id
            )
        }
    }
}


// unit_id: unit.rust.lib.impl_notification_bundle_option
// description: 为 NotificationBundleOption 提供有效性检查。
// BEGIN GENERATED BODY unit.rust.lib.impl_notification_bundle_option
impl NotificationBundleOption {
    pub fn is_valid(&self) -> bool {
        !self.bundle_name.is_empty() && self.uid >= 0
    }
}
// END GENERATED BODY unit.rust.lib.impl_notification_bundle_option

pub mod json_parser;

#[path = "access_token_helper.rs"]
pub mod access_token_helper;
pub use access_token_helper::*;

#[path = "cancel_process.rs"]
pub mod cancel_process;
pub use cancel_process::*;

#[path = "clone_service.rs"]
pub mod clone_service;
pub use clone_service::*;

#[path = "config.rs"]
pub mod config;
pub use config::*;

#[path = "distributed.rs"]
pub mod distributed;
pub use distributed::*;

#[path = "dnd.rs"]
pub mod dnd;
pub use dnd::*;

#[path = "flow_control.rs"]
pub mod flow_control;
pub use flow_control::*;

#[path = "preferences.rs"]
pub mod preferences;
pub use preferences::*;

#[path = "publish_process.rs"]
pub mod publish_process;
pub use publish_process::*;

#[path = "smart_reminder.rs"]
pub mod smart_reminder;
pub use smart_reminder::*;

#[path = "subscriber.rs"]
pub mod subscriber;
pub use subscriber::*;

#[path = "system_event.rs"]
pub mod system_event;
pub use system_event::*;

#[path = "timers.rs"]
pub mod timers;
pub use timers::*;

#[path = "bundle_manager.rs"]
pub mod bundle_manager;
pub use bundle_manager::*;

#[path = "bundle.rs"]
pub mod bundle;
pub use bundle::*;


#[path = "os_account_helper.rs"]
pub mod os_account_helper;
pub use os_account_helper::*;

#[path = "clone_bundle_service.rs"]
pub mod clone_bundle_service;
pub use clone_bundle_service::*;

#[path = "clone_disturb_service.rs"]
pub mod clone_disturb_service;
pub use clone_disturb_service::*;

#[path = "clone_util.rs"]
pub mod clone_util;
pub use clone_util::*;
