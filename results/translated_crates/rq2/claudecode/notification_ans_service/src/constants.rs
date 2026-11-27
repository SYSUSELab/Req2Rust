use bitflags::bitflags;
use num_derive::FromPrimitive;
use serde::{Deserialize, Serialize};

/// Notification constant values from OHOS ans_const_define.h
pub const DEFAULT_UID: i32 = 0;
pub const SUBSCRIBE_USER_INIT: i32 = -1;
pub const MAX_PARCELABLE_VECTOR_NUM: i32 = 1024;

// Flow control defaults
pub const MAX_CREATE_NUM_PERSECOND: u32 = 10;
pub const MAX_UPDATE_NUM_PERSECOND: u32 = 20;
pub const MAX_CREATE_NUM_PERSECOND_PERAPP: u32 = 5;
pub const MAX_UPDATE_NUM_PERSECOND_PERAPP: u32 = 10;

// Timer defaults
pub const DEFAULT_FINISH_TIMEOUT: i64 = 10 * 1000; // 10 seconds in ms
pub const DEFAULT_ARCHIVE_TIMEOUT: i64 = 30 * 1000; // 30 seconds
pub const DEFAULT_AUTO_DELETE_TIMEOUT: i64 = 5 * 60 * 1000; // 5 minutes

// RDB constants
pub const NOTIFICATION_RDB_PATH: &str = "/data/service/el1/public/database/notification_service";
pub const NOTIFICATION_RDB_NAME: &str = "notification.db";
pub const NOTIFICATION_RDB_TABLE_NAME: &str = "notification_data";
pub const NOTIFICATION_JOURNAL_MODE: &str = "WAL";
pub const NOTIFICATION_SYNC_MODE: &str = "FULL";
pub const NOTIFICATION_RDB_VERSION: i32 = 1;

/// Default slot flags: 59 == 0b111011
pub const DEFAULT_SLOT_FLAGS: u32 = 59;
/// Silent reminder slot flags: 32 == 0b100000
pub const SILENT_REMINDER_SLOT_FLAGS: u32 = 32;

/// Distributed reminder policy
pub const DEFAULT_DISTRIBUTED_REMINDER_POLICY: u32 = 0;

/// Notification slot type matching OHOS NotificationConstant::SlotType
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, FromPrimitive)]
pub enum SlotType {
    Unknown = 0,
    SocialCommunication = 1,
    ServiceInformation = 2,
    ContentInformation = 3,
    LiveView = 4,
    CustomerService = 5,
    Other = 6,
    EmergencyInformation = 7,
    SystemLiveView = 8,
    CUSTOMER1 = 9,
    CUSTOMER2 = 10,
    CUSTOMER3 = 11,
    CUSTOMER4 = 12,
    CUSTOMER5 = 13,
}

impl SlotType {
    pub fn from_i32(v: i32) -> Self {
        num_traits::FromPrimitive::from_i32(v).unwrap_or(SlotType::Unknown)
    }

    pub fn to_i32(self) -> i32 {
        self as i32
    }
}

/// Notification content type matching OHOS NotificationContent::Type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, FromPrimitive)]
pub enum ContentType {
    BasicText = 0,
    LongText = 1,
    Picture = 2,
    Conversation = 3,
    MultiLine = 4,
    Media = 5,
    LocalLiveView = 6,
    LiveView = 7,
    SystemLiveView = 8,
}

impl ContentType {
    pub fn from_i32(v: i32) -> Self {
        num_traits::FromPrimitive::from_i32(v).unwrap_or(ContentType::BasicText)
    }
}

/// Reminder type flag bits matching OHOS NotificationConstant::RemindType
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct RemindType: u32 {
        const NONE = 0;
        const SOUND = 1 << 0;
        const VIBRATION = 1 << 1;
        const LIGHT = 1 << 2;
        const BANNER = 1 << 3;
        const BADGE = 1 << 4;
        const ALL = Self::SOUND.bits() | Self::VIBRATION.bits() | Self::LIGHT.bits()
            | Self::BANNER.bits() | Self::BADGE.bits();
    }
}

/// Switch state for notification preferences
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwitchState {
    Disabled = 0,
    Enabled = 1,
}

impl SwitchState {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => SwitchState::Disabled,
            _ => SwitchState::Enabled,
        }
    }

    pub fn is_enabled(&self) -> bool {
        matches!(self, SwitchState::Enabled)
    }
}

/// Notification control flags bitmask
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct NotificationControlFlags: u32 {
        const CONTROL_BY_DO_NOT_DISTURB = 1 << 0;
        const CONTROL_BY_INTELLIGENT_EXPERIENCE = 1 << 1;
        const CONTROL_BY_FLOW = 1 << 2;
        const CONTROL_BY_DISABLE = 1 << 3;
        const CONTROL_BY_BUNDLE = 1 << 4;
        const CONTROL_BY_SLOT = 1 << 5;
        const CONTROL_BY_DISTRIBUTED = 1 << 6;
    }
}

/// Notification status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotificationStatus {
    Closed = 0,
    Active = 1,
    Delayed = 2,
    Archived = 3,
}

/// Distributed delete type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DistributedDeleteType {
    Local = 0,
    Distributed = 1,
    Both = 2,
}

/// Hash code rule type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HashCodeRule {
    Default = 0,
    AndroidCompatible = 1,
}

/// Upload status for live view
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UploadStatus {
    Create = 0,
    FirstUpdateTimeout = 1,
    ContinuousUpdateTimeout = 2,
    End = 3,
    Finish = 4,
}

/// Notification importance level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ImportanceLevel {
    None = 0,
    Min = 1,
    Low = 2,
    Default = 3,
    High = 4,
    Undefined = 5,
}

impl ImportanceLevel {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ImportanceLevel::None,
            1 => ImportanceLevel::Min,
            2 => ImportanceLevel::Low,
            3 => ImportanceLevel::Default,
            4 => ImportanceLevel::High,
            _ => ImportanceLevel::Undefined,
        }
    }
}

/// Distributed device status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceStatus {
    Unknown = 0,
    Online = 1,
    Offline = 2,
    Busy = 3,
}

/// Screen lock visibility
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VisiblenessType {
    Public = 0,
    Private = 1,
    Secret = 2,
}

/// System ability IDs matching OHOS definitions
pub const ADVANCED_NOTIFICATION_SERVICE_ABILITY_ID: i32 = 3204;
pub const DISTRIBUTED_KV_DATA_SERVICE_ABILITY_ID: i32 = 1301;
pub const COMMON_EVENT_SERVICE_ID: i32 = 3299;
pub const BUNDLE_MGR_SERVICE_SYS_ABILITY_ID: i32 = 401;
pub const DISTRIBUTED_HARDWARE_DEVICEMANAGER_SA_ID: i32 = 4802;

/// Agent relationship key
pub const PROXY_PKG_KEY: &str = "PROXY_PKG";

/// Unified group enable key
pub const KEY_UNIFIED_GROUP_ENABLE: &str = "unified_group_enable";

/// DND related constants
pub const DO_NOT_DISTURB_MODE: &str = "1";
pub const INTELLIGENT_EXPERIENCE: &str = "1";

/// Capability strings
pub const REMINDER_CAPABILITY: &str = "reminder_capability";
pub const SOUND_CAPABILITY: &str = "sound_capability";

/// Default recent notification count
pub const DEFAULT_RECENT_COUNT: usize = 16;
