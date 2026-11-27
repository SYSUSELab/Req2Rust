use serde::{Deserialize, Serialize};

/// Core types for the ANS notification system.
/// These types represent the domain model matching the OHOS C++ types
/// found in notification_bundle_option.h, notification_request.h, etc.

/// Bundle option identifying an application
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BundleOption {
    pub bundle_name: String,
    pub uid: i32,
}

impl BundleOption {
    pub fn new(bundle_name: String, uid: i32) -> Self {
        BundleOption { bundle_name, uid }
    }

    pub fn default_uid(bundle_name: String) -> Self {
        BundleOption {
            bundle_name,
            uid: 0,
        }
    }
}

/// Distributed bundle option for cross-device collaboration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributedBundleOption {
    pub bundle_name: String,
    pub uid: i32,
    pub device_type: String,
    pub enabled: bool,
}

/// Notification key used for identifying a specific notification
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NotificationKey {
    pub id: i32,
    pub label: String,
    pub bundle_name: String,
    pub uid: i32,
}

impl NotificationKey {
    pub fn new(id: i32, label: &str, bundle_name: &str, uid: i32) -> Self {
        NotificationKey {
            id,
            label: label.to_string(),
            bundle_name: bundle_name.to_string(),
            uid,
        }
    }

    /// Generate a unique key string for this notification
    pub fn to_key_string(&self) -> String {
        format!(
            "{}_{}_{}_{}",
            self.bundle_name, self.uid, self.label, self.id
        )
    }
}

/// Notification request - the main data structure for publishing notifications
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRequest {
    pub notification_id: i32,
    pub slot_type: i32,
    pub label: String,
    pub creator_uid: i32,
    pub creator_pid: i32,
    pub owner_uid: i32,
    pub owner_bundle_name: String,
    pub creator_bundle_name: String,
    pub group_name: String,
    pub delivery_time: i64,
    pub is_agent_notification: bool,
    pub is_ongoing: bool,
    pub is_unremovable: bool,
    pub tap_dismissed: bool,
    pub auto_deleted_time: i64,
    pub color: i32,
    pub badge_number: Option<i32>,
    pub slot_type_of_notification: i32,
    pub notification_control_flags: u32,
    pub reminder_flags: u32,
    pub distributed_option: Option<String>,
    pub app_message_id: String,
    pub device_id: String,
    pub hash_code: String,
    pub content_type: i32,
    pub title: String,
    pub text: String,
    pub additional_data: Option<serde_json::Value>,
    pub agent_bundle: Option<BundleOption>,
    pub classification: String,
    pub receiver_name: String,
    pub template_name: String,
    pub is_remove_allowed: bool,
    pub finish_status: i32,
    pub short_cut_icon: Option<Vec<u8>>,
    pub notification_flags: Option<Vec<String>>,
}

impl Default for NotificationRequest {
    fn default() -> Self {
        NotificationRequest {
            notification_id: 0,
            slot_type: 0,
            label: String::new(),
            creator_uid: 0,
            creator_pid: 0,
            owner_uid: 0,
            owner_bundle_name: String::new(),
            creator_bundle_name: String::new(),
            group_name: String::new(),
            delivery_time: 0,
            is_agent_notification: false,
            is_ongoing: false,
            is_unremovable: false,
            tap_dismissed: true,
            auto_deleted_time: 0,
            color: 0,
            badge_number: None,
            slot_type_of_notification: 0,
            notification_control_flags: 0,
            reminder_flags: 0,
            distributed_option: None,
            app_message_id: String::new(),
            device_id: String::new(),
            hash_code: String::new(),
            content_type: 0,
            title: String::new(),
            text: String::new(),
            additional_data: None,
            agent_bundle: None,
            classification: String::new(),
            receiver_name: String::new(),
            template_name: String::new(),
            is_remove_allowed: true,
            finish_status: -1,
            short_cut_icon: None,
            notification_flags: None,
        }
    }
}

impl NotificationRequest {
    pub fn new(notification_id: i32, slot_type: i32) -> Self {
        NotificationRequest {
            notification_id,
            slot_type,
            ..Default::default()
        }
    }

    pub fn is_agent_notification(&self) -> bool {
        self.is_agent_notification
    }

    pub fn get_owner_bundle_name(&self) -> &str {
        &self.owner_bundle_name
    }

    pub fn get_owner_uid(&self) -> i32 {
        self.owner_uid
    }

    pub fn get_creator_uid(&self) -> i32 {
        self.creator_uid
    }

    pub fn set_owner_uid(&mut self, uid: i32) {
        self.owner_uid = uid;
    }

    pub fn get_bundle_option(&self) -> BundleOption {
        BundleOption::new(self.creator_bundle_name.clone(), self.creator_uid)
    }

    pub fn set_agent_bundle(&mut self, bundle: BundleOption) {
        self.agent_bundle = Some(bundle);
    }

    pub fn generate_hash_code(&self) -> String {
        use sha2::{Sha256, Digest};
        let input = format!(
            "{}_{}_{}_{}_{}",
            self.creator_uid,
            self.creator_bundle_name,
            self.notification_id,
            self.label,
            self.slot_type
        );
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        format!("{:x}", hasher.finalize())
    }
}

/// Notification slot representing a notification channel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSlot {
    pub slot_type: i32,
    pub id: String,
    pub name: String,
    pub description: String,
    pub level: i32,
    pub is_show_badge: bool,
    pub is_enable_light: bool,
    pub is_enable_vibration: bool,
    pub led_light_color: i32,
    pub lock_screen_visibleness: i32,
    pub sound: String,
    pub vibration_style: Vec<i64>,
    pub is_bypass_dnd: bool,
    pub enabled: bool,
    pub slot_flags: Option<u32>,
    pub authorized_status: i32,
    pub auth_hint_cnt: i32,
    pub reminder_mode: i32,
}

impl NotificationSlot {
    pub fn new(slot_type: i32) -> Self {
        NotificationSlot {
            slot_type,
            id: String::new(),
            name: String::new(),
            description: String::new(),
            level: 3, // LEVEL_DEFAULT
            is_show_badge: true,
            is_enable_light: true,
            is_enable_vibration: true,
            led_light_color: 0,
            lock_screen_visibleness: 0,
            sound: String::new(),
            vibration_style: Vec::new(),
            is_bypass_dnd: false,
            enabled: true,
            slot_flags: None,
            authorized_status: 0,
            auth_hint_cnt: 0,
            reminder_mode: 0,
        }
    }

    pub fn get_type(&self) -> i32 {
        self.slot_type
    }
}

/// Sort key-value pair
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSortingKeyValue {
    pub key: String,
    pub value: String,
}

/// Sorting map for notification ordering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSortingMap {
    pub sortings: Vec<NotificationSortingKeyValue>,
    pub ordered_keys: Vec<String>,
}

impl NotificationSortingMap {
    pub fn new() -> Self {
        NotificationSortingMap {
            sortings: Vec::new(),
            ordered_keys: Vec::new(),
        }
    }

    pub fn get_key(&self) -> &[String] {
        &self.ordered_keys
    }
}

impl Default for NotificationSortingMap {
    fn default() -> Self {
        Self::new()
    }
}

/// Notification object - represents a published notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: i32,
    pub key: String,
    pub label: String,
    pub bundle_name: String,
    pub uid: i32,
    pub pid: i32,
    pub slot_type: i32,
    pub is_ongoing: bool,
    pub is_unremovable: bool,
    pub group_name: String,
    pub post_time: i64,
    pub request: Option<NotificationRequest>,
    pub device_id: String,
    pub source_type: i32,
    pub reminder_flags: u32,
    pub notification_control_flags: u32,
    pub is_fp_data: bool,
    pub user_id: i32,
}

impl Notification {
    pub fn new(id: i32, request: NotificationRequest) -> Self {
        let key = request.generate_hash_code();
        Notification {
            id,
            key,
            label: request.label.clone(),
            bundle_name: request.creator_bundle_name.clone(),
            uid: request.creator_uid,
            pid: request.creator_pid,
            slot_type: request.slot_type,
            is_ongoing: request.is_ongoing,
            is_unremovable: request.is_unremovable,
            group_name: request.group_name.clone(),
            post_time: chrono::Utc::now().timestamp_millis(),
            request: Some(request),
            device_id: String::new(),
            source_type: 0,
            reminder_flags: 0,
            notification_control_flags: 0,
            is_fp_data: false,
            user_id: -1,
        }
    }

    pub fn get_key(&self) -> &str {
        &self.key
    }

    pub fn get_id(&self) -> i32 {
        self.id
    }
}

/// Subscribe info used when subscribing to notifications
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSubscribeInfo {
    pub bundle_names: Vec<String>,
    pub user_id: i32,
    pub device_type: String,
    pub slot_types: Vec<i32>,
}

impl Default for NotificationSubscribeInfo {
    fn default() -> Self {
        NotificationSubscribeInfo {
            bundle_names: Vec::new(),
            user_id: -1,
            device_type: String::new(),
            slot_types: Vec::new(),
        }
    }
}

/// Do Not Disturb date configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoNotDisturbDate {
    pub do_not_disturb_type: i32,
    pub begin_date: i64,
    pub end_date: i64,
    pub user_id: i32,
}

impl DoNotDisturbDate {
    pub fn new() -> Self {
        DoNotDisturbDate {
            do_not_disturb_type: 0,
            begin_date: 0,
            end_date: 0,
            user_id: -1,
        }
    }
}

impl Default for DoNotDisturbDate {
    fn default() -> Self {
        Self::new()
    }
}

/// Do Not Disturb profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoNotDisturbProfile {
    pub id: i64,
    pub name: String,
    pub trust_list: Vec<BundleOption>,
}

/// Notification button option for interactive notifications
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationButtonOption {
    pub button_name: String,
    pub want_agent_info: Option<String>,
    pub user_input: Option<String>,
}

/// Notification check request for push callbacks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationCheckRequest {
    pub content_type: i32,
    pub slot_type: i32,
    pub extra_info_keys: Vec<String>,
}

/// Enabled notification callback data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnabledNotificationCallbackData {
    pub bundle: String,
    pub uid: i32,
    pub enabled: bool,
}

/// Badge number callback data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BadgeNumberCallbackData {
    pub bundle_name: String,
    pub uid: i32,
    pub badge_number: i32,
}

/// Notification operation info for distributed operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationOperationInfo {
    pub hash_code: String,
    pub operation_type: i32,
    pub user_input: Option<String>,
}

/// Notification disable info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationDisable {
    pub disabled: bool,
    pub bundle_list: Vec<String>,
}

impl Default for NotificationDisable {
    fn default() -> Self {
        NotificationDisable {
            disabled: false,
            bundle_list: Vec::new(),
        }
    }
}

/// Notification unified group info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationUnifiedGroupInfo {
    pub key: String,
    pub title: String,
    pub content: String,
    pub group_name: String,
}

/// Notification flags wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationFlags {
    pub flags: Vec<String>,
}

/// Clone bundle info for migration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationCloneBundleInfo {
    pub bundle_name: String,
    pub uid: i32,
    pub enabled: bool,
    pub slot_info: Vec<NotificationSlot>,
    pub silent_reminder_enabled: bool,
}
