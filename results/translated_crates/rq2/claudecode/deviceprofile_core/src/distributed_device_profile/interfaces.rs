// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: common/include/interfaces/*.h
// Core data type definitions matching the C++ DpParcel-derived classes.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// Enums (from distributed_device_profile_enums.h)
// ============================================================================

/// IPC interface codes for the distributed device profile service
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum DpInterfaceCode {
    PutAccessControlProfile = 7,
    UpdateAccessControlProfile = 8,
    GetTrustDeviceProfile = 9,
    GetAllTrustDeviceProfile = 10,
    GetAccessControlProfile = 11,
    GetAllAccessControlProfile = 12,
    GetAllAclIncludeLnnAcl = 13,
    DeleteAccessControlProfile = 14,
    PutSessionKey = 15,
    GetSessionKey = 16,
    UpdateSessionKey = 17,
    DeleteSessionKey = 18,
    PutDeviceProfileBatch = 19,
    PutServiceProfile = 20,
    PutServiceProfileBatch = 21,
    PutCharacteristicProfile = 22,
    PutCharacteristicProfileBatch = 23,
    GetDeviceProfile = 24,
    GetServiceProfile = 25,
    GetCharacteristicProfile = 26,
    DeleteServiceProfile = 27,
    DeleteCharacteristicProfile = 28,
    SubscribeDeviceProfile = 29,
    UnSubscribeDeviceProfile = 30,
    SyncDeviceProfile = 31,
    SendSubscribeInfos = 32,
    SubscribeDeviceProfileInited = 33,
    UnSubscribeDeviceProfileInited = 34,
    PutAllTrustedDevices = 35,
    PutLocalServiceInfo = 36,
    UpdateLocalServiceInfo = 37,
    GetLocalServiceInfoByBundleAndPinType = 38,
    DeleteLocalServiceInfo = 39,
    GetDeviceProfiles = 40,
    DeleteDeviceProfileBatch = 41,
    PutProductInfoBatch = 42,
    PutDeviceIconInfoBatch = 43,
    GetDeviceIconInfos = 44,
    PutServiceInfoProfile = 45,
    DeleteServiceInfoProfile = 46,
    UpdateServiceInfoProfile = 47,
    GetServiceInfoProfileByUniqueKey = 48,
    GetServiceInfoProfileListByTokenId = 49,
    GetAllServiceInfoProfileList = 50,
    GetServiceInfoProfileListByBundleName = 51,
    SubscribePinCodeInvalid = 52,
    UnSubscribePinCodeInvalid = 53,
    RegisterBusinessCallback = 54,
    UnRegisterBusinessCallback = 55,
    PutBusinessEvent = 56,
    GetBusinessEvent = 57,
    Max = 76,
}

/// Device ID type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DeviceIdType {
    Unknown = 0,
    Udid = 1,
    Uuid = 2,
    Sn = 3,
}

/// Authentication type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum AuthenticationType {
    Temporary = 1,
    Permanent = 2,
}

/// Bind type for trust relationships
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum BindType {
    SameAccount = 1,
    Share = 2,
    SameGroup = 3,
    PointToPoint = 256,
    Compatible = 512,
    DiffAccount = 1282,
}

/// Bind level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum BindLevel {
    User = 1,
    Service = 2,
    App = 3,
}

/// Status: active or inactive
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Status {
    Inactive = 0,
    Active = 1,
}

/// Sync mode for device profile sync operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[repr(i32)]
pub enum SyncMode {
    #[default]
    Pull = 0,
    Push = 1,
    PushPull = 2,
}

/// Profile type flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ProfileType {
    TrustDeviceProfile = 0x10,
    AccessControlProfile = 0x20,
    DeviceProfile = 0x30,
    ServiceProfile = 0x40,
    CharProfile = 0x50,
}

/// Change type for profile notifications
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ChangeType {
    Add = 1,
    Update = 2,
    Delete = 3,
}

/// Profile change type — used in subscriptions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum ProfileChangeType {
    TrustDeviceProfileAdd = 1,
    TrustDeviceProfileUpdate = 2,
    TrustDeviceProfileDelete = 3,
    AccessControlProfileAdd = 4,
    AccessControlProfileUpdate = 5,
    AccessControlProfileDelete = 6,
    DeviceProfileAdd = 7,
    DeviceProfileUpdate = 8,
    DeviceProfileDelete = 9,
    ServiceProfileAdd = 10,
    ServiceProfileUpdate = 11,
    ServiceProfileDelete = 12,
    CharProfileAdd = 13,
    CharProfileUpdate = 14,
    CharProfileDelete = 15,
    Active = 16,
    Inactive = 17,
}

/// Switch flag identifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SwitchFlag {
    KeyMouseEdgeCrossing = 0,
    DistributedPasteboard = 1,
    DcShareSwitch = 2,
    WifiDisplayService = 3,
    DistributedSuperManager = 4,
}

// ============================================================================
// Data type structures
// ============================================================================

/// Accesser sub-structure within AccessControlProfile
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Accesser {
    pub accesser_id: i64,
    pub accesser_device_id: String,
    pub accesser_user_id: i32,
    pub accesser_account_id: String,
    pub accesser_bundle_name: String,
    pub accesser_hap_signature: String,
    pub accesser_bind_level: u32,
    pub accesser_peer_device_id: String,
    pub accesser_extra_data: String,
    pub accesser_token_id: String,
}

/// Accessee sub-structure within AccessControlProfile
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Accessee {
    pub accessee_id: i64,
    pub accessee_device_id: String,
    pub accessee_user_id: i32,
    pub accessee_account_id: String,
    pub accessee_bundle_name: String,
    pub accessee_hap_signature: String,
    pub accessee_bind_level: u32,
    pub accessee_peer_device_id: String,
    pub accessee_extra_data: String,
    pub accessee_token_id: String,
    pub accessee_cre_id: String,
}

/// Access control profile for managing trust relationships
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccessControlProfile {
    pub access_control_id: i64,
    pub accesser_id: i64,
    pub accessee_id: i64,
    pub session_key: String,
    pub bind_type: u32,
    pub authentication_type: u32,
    pub bind_level: u32,
    pub status: i32,
    pub valid_period: i64,
    pub last_auth_time: i64,
    pub trust_device_id: String,
    pub device_id_type: u32,
    pub device_id_hash: String,
    pub extra_data: String,
    pub accesser: Accesser,
    pub accessee: Accessee,
}

/// Trust device profile
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustDeviceProfile {
    pub device_id: String,
    pub device_id_type: u32,
    pub device_id_hash: String,
    pub status: i32,
    pub bind_type: u32,
    pub peer_user_id: i32,
    pub local_user_id: i32,
}

/// Device profile — primary device-level profile data
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceProfile {
    pub id: i32,
    pub device_id: String,
    pub device_name: String,
    pub manufacture_name: String,
    pub device_model: String,
    pub storage_capability: i64,
    pub os_sys_cap: String,
    pub os_version: String,
    pub os_api_level: i32,
    pub os_type: i32,
    pub is_multi_user: bool,
    pub user_id: i32,
    pub dev_type: String,
    pub manu: String,
    pub sn: String,
    pub product_id: String,
    pub product_name: String,
    pub sub_product_id: String,
    pub hiv: String,
    pub mac: String,
    pub fwv: String,
    pub hwv: String,
    pub swv: String,
    pub prot_type: i32,
    pub setup_type: i32,
    pub wise_user_id: String,
    pub wise_device_id: String,
    pub register_time: String,
    pub modify_time: String,
    pub share_time: String,
    pub account_id: String,
    pub ble_mac: String,
    pub br_mac: String,
    pub sle_mac: String,
    pub internal_model: String,
}

/// Service profile — service-level profile data
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServiceProfile {
    pub device_id: String,
    pub service_name: String,
    pub service_type: String,
    pub is_multi_user: bool,
    pub user_id: i32,
}

/// Characteristic profile — characteristic key-value pairs for a service
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CharacteristicProfile {
    pub device_id: String,
    pub service_name: String,
    pub characteristic_key: String,
    pub characteristic_value: String,
    pub is_multi_user: bool,
    pub user_id: i32,
}

/// Sync options for device profile synchronization
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DpSyncOptions {
    pub sync_mode: SyncMode,
    pub sync_device_ids: Vec<String>,
}

/// Profile change listener subscription info
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubscribeInfo {
    pub sa_id: i32,
    pub subscribe_key: String,
    pub subscribe_change_types: Vec<ProfileChangeType>,
}

/// Device profile filter options for querying
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceProfileFilterOptions {
    pub device_profile_ids: Vec<i32>,
    pub device_ids: Vec<String>,
    pub user_id: i32,
    pub account_id: String,
    pub wise_device_ids: Vec<String>,
}

/// Device icon info filter options
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceIconInfoFilterOptions {
    pub product_ids: Vec<String>,
    pub sub_product_ids: Vec<String>,
    pub internal_models: Vec<String>,
    pub image_types: Vec<String>,
    pub spec_names: Vec<String>,
}

/// Product info
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProductInfo {
    pub product_id: String,
    pub model: String,
    pub product_name: String,
    pub product_short_name: String,
    pub image_version: String,
}

/// Device icon info (including BLOB icon data)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceIconInfo {
    pub id: i32,
    pub product_id: String,
    pub sub_product_id: String,
    pub image_type: String,
    pub spec_name: String,
    pub version: String,
    pub url: String,
    pub icon: Vec<u8>,
    pub internal_model: String,
    pub wise_version: String,
}

/// Service info profile — persisted service metadata
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServiceInfoProfile {
    pub device_id: String,
    pub user_id: i32,
    pub network_id: String,
    pub token_id: String,
    pub service_id: String,
    pub service_type: String,
    pub service_name: String,
    pub service_display_name: String,
    pub custom_data: String,
    pub custom_data_len: i32,
    pub bundle_name: String,
    pub module_name: String,
    pub ability_name: String,
    pub auth_box_type: i32,
    pub auth_type: i32,
    pub pin_exchange_type: i32,
    pub pin_code: String,
    pub description: String,
    pub service_discovery_scope: i32,
    pub extra_info: String,
}

/// Service info unique key (composite primary key)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ServiceInfoUniqueKey {
    pub device_id: String,
    pub user_id: i32,
    pub token_id: String,
    pub service_id: String,
    pub bundle_name: String,
}

/// Local service info — locally registered service metadata
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocalServiceInfo {
    pub bundle_name: String,
    pub auth_box_type: i32,
    pub auth_type: i32,
    pub pin_exchange_type: i32,
    pub pin_code: String,
    pub description: String,
    pub extra_info: String,
}

/// Trusted device info — used for device online tracking
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustedDeviceInfo {
    pub network_id: String,
    pub device_id: String,
    pub device_name: String,
    pub device_type: String,
    pub uuid: String,
    pub udid: String,
    pub is_online: bool,
}

/// Business event
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessEvent {
    pub business_key: String,
    pub business_value: String,
}

/// Business event extended (for callback notification)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessEventExt {
    pub business_key: String,
    pub business_value: String,
}

// ============================================================================
// Common constants (from distributed_device_profile_constants.h)
// ============================================================================

pub const MAX_STRING_LEN: usize = 4096;
pub const MAX_PARAM_SIZE: usize = 20;
pub const MAX_PROFILE_SIZE: usize = 10000;
pub const MAX_DEVICE_SIZE: usize = 1000;
pub const MAX_LISTENER_SIZE: usize = 100;
pub const MAX_SUBSCRIBE_INFO_SIZE: usize = 500;
pub const MAX_SYNC_RESULTS_SIZE: usize = 50;
pub const MAX_STATIC_CAPABILITY_SIZE: usize = 100;
pub const MAX_ICON_SIZE: usize = 4 * 1024 * 1024;
pub const MAX_SESSIONKEY_SIZE: usize = 8 * 1024;
pub const MAX_DUMP_ARGS_SIZE: usize = 100;
pub const MAX_CHAR_SIZE: usize = 500;
pub const MAX_SAID: i32 = 10000;
pub const DEFAULT_USER_ID: i32 = -1;
pub const DEFAULT_ID: i32 = -1;
pub const DEFAULT_PIN_EXCHANGE_TYPE: i32 = 0;
pub const INVALID_PINCODE: &str = "0";
pub const RDB_VERSION: i32 = 1;
pub const RDB_VERSION_5_1: i32 = 2;
pub const RDB_VERSION_5_1_2: i32 = 3;

pub const SWITCH_STATUS: &str = "SwitchStatus";
pub const STATIC_CHARACTERISTIC_KEY: &str = "StaticCapability";
pub const DEV_PREFIX: &str = "DEV_";
pub const SVR_PREFIX: &str = "SVR_";
pub const CHAR_PREFIX: &str = "CHAR_";

// SA (System Ability) IDs
pub const DISTRIBUTED_DEVICE_PROFILE_SA_ID: i32 = 6001;
pub const SOFTBUS_SERVER_SA_ID: i32 = 4700;
pub const DISTRIBUTED_KV_DATA_SERVICE_ABILITY_ID: i32 = 1301;
pub const DISTRIBUTED_HARDWARE_DEVICEMANAGER_SA_ID: i32 = 4802;
pub const SUBSYS_ACCOUNT_SYS_ABILITY_ID_BEGIN: i32 = 100;

// Device type strings
pub const TYPE_PHONE: &str = "PHONE";
pub const TYPE_PAD: &str = "PAD";
pub const TYPE_TV: &str = "TV";
pub const TYPE_CAR: &str = "CAR";
pub const TYPE_WATCH: &str = "WATCH";
pub const TYPE_PC: &str = "PC";
pub const TYPE_2IN1: &str = "2IN1";

/// Access control profile permission strings
pub const PUT_ACCESS_CONTROL_PROFILE: &str = "ohos.permission.PUT_ACCESS_CONTROL_PROFILE";
pub const UPDATE_ACCESS_CONTROL_PROFILE: &str = "ohos.permission.UPDATE_ACCESS_CONTROL_PROFILE";
pub const GET_TRUST_DEVICE_PROFILE: &str = "ohos.permission.GET_TRUST_DEVICE_PROFILE";
pub const GET_ALL_TRUST_DEVICE_PROFILE: &str = "ohos.permission.GET_ALL_TRUST_DEVICE_PROFILE";
pub const GET_ACCESS_CONTROL_PROFILE: &str = "ohos.permission.GET_ACCESS_CONTROL_PROFILE";
pub const GET_ALL_ACCESS_CONTROL_PROFILE: &str = "ohos.permission.GET_ALL_ACCESS_CONTROL_PROFILE";
pub const GET_ALL_ACL_INCLUDE_LNN_ACL: &str = "ohos.permission.GET_ALL_ACL_INCLUDE_LNN_ACL";
pub const DELETE_ACCESS_CONTROL_PROFILE: &str = "ohos.permission.DELETE_ACCESS_CONTROL_PROFILE";
pub const PUT_SESSION_KEY: &str = "ohos.permission.PUT_SESSION_KEY";
pub const GET_SESSION_KEY: &str = "ohos.permission.GET_SESSION_KEY";
pub const UPDATE_SESSION_KEY: &str = "ohos.permission.UPDATE_SESSION_KEY";
pub const DELETE_SESSION_KEY: &str = "ohos.permission.DELETE_SESSION_KEY";
pub const PUT_ALL_TRUSTED_DEVICES: &str = "ohos.permission.PUT_ALL_TRUSTED_DEVICES";

impl DpSyncOptions {
    pub fn new() -> Self {
        Self {
            sync_mode: SyncMode::PushPull,
            sync_device_ids: Vec::new(),
        }
    }
}

impl SubscribeInfo {
    pub fn new() -> Self {
        Self {
            sa_id: -1,
            subscribe_key: String::new(),
            subscribe_change_types: Vec::new(),
        }
    }
}

impl Default for DpInterfaceCode {
    fn default() -> Self {
        DpInterfaceCode::Max
    }
}
