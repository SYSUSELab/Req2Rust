#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

// 作为 crate 根模块，导出所有公共类型、错误枚举 ProfileError、所有画像数据结构体、全局服务状态 ServiceState 以及 IKvAdapter/IRdbAdapter 等关键 trait，定义 ProfileCache 和 ProfileUtils 的公开接口。

use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicI32;
use std::sync::Mutex;
use std::collections::HashMap;


// unit_id: unit.rust.lib.error
// description: 定义 ProfileError 错误枚举，包含所有可能的错误变体。实现 as_i32 方法将枚举转换为原始 C++ 错误码，以及 from_i32 方法从 i32 错误码构造枚举，处理未知错误码返回 InternalError 或类似变体。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.error
// #[repr(i32)] removed to allow payload variant
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProfileError {
    Success,
    ErrTransactionFailed,
    InvalidParams,
    KvInitFail,
    KvPutFail,
    KvGetFail,
    KvDeleteFail,
    KvSyncFail,
    RdbInitFail,
    RdbPutFail,
    RdbDeleteFail,
    RdbUpdateFail,
    RdbQueryFail,
    RdbTableNotExist,
    RdbDatabaseRestoreFail,
    NotFound,
    ExceedMaxSize,
    ServiceStopped,
    CacheExist,
    StaticCapCollectFail,
    JsonParseFail,
    InternalError,
    DpAdapterInitFail,
    DpManagerInitFail,
    DpPermissionDenied,
    DpInvalidInterface,
    DpNotFindData,
    DpDataExists,
    DpUpdateNotAllowed,
    DpNotifyFail,
    DpReadParcelFail,
    DpWriteParcelFail,
    ErrFlattenObject,
    RdbCreateTableFail,
    DpPutKvDbFail,
    DpGetKvDbFail,
    DpInitDbFailed,
    DpKvDbPtrNull,
    DpPutBusinessEventFail,
    DpGetBusinessEventFail,
    DpInterfaceCheckFailed,
    DpLoadServiceErr,
    PermissionDenied,
    DpGetProxyFail,
    DpInitSwitchProfileManagerFail,
    DpGetAssetError,
    DmInitError(i32),
}

impl ProfileError {
    pub fn as_i32(&self) -> i32 {
        match self {
            ProfileError::Success => 0,
            ProfileError::ErrTransactionFailed => 1,
            ProfileError::InvalidParams => 2,
            ProfileError::KvInitFail => 3,
            ProfileError::KvPutFail => 4,
            ProfileError::KvGetFail => 5,
            ProfileError::KvDeleteFail => 6,
            ProfileError::KvSyncFail => 7,
            ProfileError::RdbInitFail => 8,
            ProfileError::RdbPutFail => 9,
            ProfileError::RdbDeleteFail => 10,
            ProfileError::RdbUpdateFail => 11,
            ProfileError::RdbQueryFail => 12,
            ProfileError::RdbTableNotExist => 13,
            ProfileError::RdbDatabaseRestoreFail => 14,
            ProfileError::NotFound => 15,
            ProfileError::ExceedMaxSize => 16,
            ProfileError::ServiceStopped => 17,
            ProfileError::CacheExist => 18,
            ProfileError::StaticCapCollectFail => 19,
            ProfileError::JsonParseFail => 20,
            ProfileError::InternalError => 21,
            ProfileError::DpAdapterInitFail => 22,
            ProfileError::DpManagerInitFail => 23,
            ProfileError::DpPermissionDenied => 24,
            ProfileError::DpInvalidInterface => 25,
            ProfileError::DpNotFindData => 26,
            ProfileError::DpDataExists => 27,
            ProfileError::DpUpdateNotAllowed => 28,
            ProfileError::DpNotifyFail => 29,
            ProfileError::DpReadParcelFail => 30,
            ProfileError::DpWriteParcelFail => 31,
            ProfileError::ErrFlattenObject => 32,
            ProfileError::RdbCreateTableFail => 98566226,
            ProfileError::DpPutKvDbFail => 98566197,
            ProfileError::DpGetKvDbFail => 98566199,
            ProfileError::DpInitDbFailed => 98566148,
            ProfileError::DpKvDbPtrNull => 98566189,
            ProfileError::DpPutBusinessEventFail => 98566334,
            ProfileError::DpGetBusinessEventFail => 98566335,
            ProfileError::DpInterfaceCheckFailed => 98566145,
            ProfileError::DpLoadServiceErr => 98566160,
            ProfileError::PermissionDenied => 98566155,
            ProfileError::DpGetProxyFail => 98566262,
            ProfileError::DpInitSwitchProfileManagerFail => 98566272,
            ProfileError::DpGetAssetError => 98566146,
            ProfileError::DmInitError(code) => *code,
        }
    }

    pub fn from_i32(code: i32) -> Self {
        match code {
            0 => ProfileError::Success,
            1 => ProfileError::ErrTransactionFailed,
            2 => ProfileError::InvalidParams,
            3 => ProfileError::KvInitFail,
            4 => ProfileError::KvPutFail,
            5 => ProfileError::KvGetFail,
            6 => ProfileError::KvDeleteFail,
            7 => ProfileError::KvSyncFail,
            8 => ProfileError::RdbInitFail,
            9 => ProfileError::RdbPutFail,
            10 => ProfileError::RdbDeleteFail,
            11 => ProfileError::RdbUpdateFail,
            12 => ProfileError::RdbQueryFail,
            13 => ProfileError::RdbTableNotExist,
            14 => ProfileError::RdbDatabaseRestoreFail,
            15 => ProfileError::NotFound,
            16 => ProfileError::ExceedMaxSize,
            17 => ProfileError::ServiceStopped,
            18 => ProfileError::CacheExist,
            19 => ProfileError::StaticCapCollectFail,
            20 => ProfileError::JsonParseFail,
            21 => ProfileError::InternalError,
            22 => ProfileError::DpAdapterInitFail,
            23 => ProfileError::DpManagerInitFail,
            24 => ProfileError::DpPermissionDenied,
            25 => ProfileError::DpInvalidInterface,
            26 => ProfileError::DpNotFindData,
            27 => ProfileError::DpDataExists,
            28 => ProfileError::DpUpdateNotAllowed,
            29 => ProfileError::DpNotifyFail,
            30 => ProfileError::DpReadParcelFail,
            31 => ProfileError::DpWriteParcelFail,
            32 => ProfileError::ErrFlattenObject,
            98566226 => ProfileError::RdbCreateTableFail,
            98566145 => ProfileError::DpInterfaceCheckFailed,
            98566160 => ProfileError::DpLoadServiceErr,
            98566199 => ProfileError::DpGetKvDbFail,
            98566197 => ProfileError::DpPutKvDbFail,
            98566148 => ProfileError::DpInitDbFailed,
            98566189 => ProfileError::DpKvDbPtrNull,
            98566334 => ProfileError::DpPutBusinessEventFail,
            98566335 => ProfileError::DpGetBusinessEventFail,
            98566262 => ProfileError::DpGetProxyFail,
            98566272 => ProfileError::DpInitSwitchProfileManagerFail,
            98566146 => ProfileError::DpGetAssetError,
            98566155 => ProfileError::PermissionDenied,
            _ => ProfileError::InternalError,
        }
    }
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProfileError::DmInitError(code) => write!(f, "DmInitError({})", code),
            _ => write!(f, "{:?}", self),
        }
    }
}
// END GENERATED BODY unit.rust.lib.error

// unit_id: unit.rust.lib.device_profile
// description: 定义设备画像数据结构 DeviceProfile。包含设备标识、用户信息、多用户标志及其他必要字段。实现 is_valid 方法验证字段合法性，to_entries 方法将结构体转换为键值对映射用于 KV 存储。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.device_profile
pub const DEFAULT_USER_ID: i32 = -1;
pub const DEFAULT_ID: i32 = -1;
pub const MAX_STRING_LEN: usize = 256;
pub const SEPARATOR: &str = "#";
pub const SLASHES: &str = "/";
pub const DEFAULT_SERVICE_ID: i32 = -1;
pub const ERR_TRANSACTION_FAILED: i32 = 1;

#[derive(Debug, Clone, Default)]
pub struct DeviceProfile {
    pub device_id: String,
    pub trust_device_id: String,
    pub user_id: i32,
    pub is_multi_user: bool,
    pub device_name: String,
    pub device_type: String,
    pub os_name: String,
    pub device_model: String,
    pub manufacture: String,
    pub serial: String,
    pub os_type: String,
    pub os_version: String,
    pub os_sys_cap: String,
    pub account_id: String,
    pub wise_device_id: String,
    pub wise_user_id: String,
    pub setup_type: i32,
    pub register_time: String,
    pub modify_time: String,
    pub share_time: String,
    pub extra_data: std::collections::HashMap<String, String>,
}

impl DeviceProfile {
    pub fn is_valid(&self) -> bool {        if self.device_id.is_empty() {
            return false;
        }
        if self.user_id < 0 {
            return false;
        }
        true
    }

    pub fn to_entries(&self) -> std::collections::HashMap<String, String> {
        let mut entries = std::collections::HashMap::new();
        entries.insert("DEVICE_ID".to_string(), self.device_id.clone());
        entries.insert("USER_ID".to_string(), self.user_id.to_string());
        entries.insert("IS_MULTI_USER".to_string(), self.is_multi_user.to_string());
        entries.insert("DEVICE_NAME".to_string(), self.device_name.clone());
        entries.insert("DEVICE_TYPE".to_string(), self.device_type.clone());
        entries.insert("OS_TYPE".to_string(), self.os_type.clone());
        entries.insert("OS_VERSION".to_string(), self.os_version.clone());
        entries
    }

    pub fn put(&mut self, key: &str, value: &str) -> Result<(), ProfileError> {
        self.extra_data.insert(key.to_owned(), value.to_owned());
        Ok(())
    }
}
// END GENERATED BODY unit.rust.lib.device_profile

// unit_id: unit.rust.lib.service_profile
// description: 定义服务画像数据结构 ServiceProfile。包含服务标识、服务名、服务类型等字段。实现 is_valid 方法校验关键字段。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.service_profile
#[derive(Debug, Clone, Default)]
pub struct ServiceProfile {
    pub device_id: String,
    pub service_id: String,
    pub service_name: String,
    pub service_type: String,
    pub is_multi_user: bool,
    pub user_id: i32,
}

impl ServiceProfile {
    pub fn is_valid(&self) -> bool {
        !self.service_id.is_empty() && !self.service_name.is_empty() && !self.service_type.is_empty()
    }
}
// END GENERATED BODY unit.rust.lib.service_profile

// unit_id: unit.rust.lib.characteristic_profile
// description: 定义特征画像数据结构 CharacteristicProfile。包含特征键、特征值、服务名等字段。实现 is_valid 方法校验。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.characteristic_profile
#[derive(Debug, Clone, Default)]
pub struct CharacteristicProfile {
    pub device_id: String,
    pub service_name: String,
    pub characteristic_key: String,
    pub value: String,
    pub is_multi_user: bool,
    pub user_id: i32,
}

impl CharacteristicProfile {
    pub fn is_valid(&self) -> bool {
        !self.characteristic_key.is_empty() && !self.value.is_empty()
    }
}
// END GENERATED BODY unit.rust.lib.characteristic_profile

// unit_id: unit.rust.lib.trust_device_profile
// description: 定义信任设备画像数据结构 TrustDeviceProfile。包含信任设备 ID、网络 ID、设备名、绑定类型等字段。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.trust_device_profile
#[derive(Debug, Clone, Default)]
pub struct TrustDeviceProfile {
    pub trust_device_id: String,
    pub network_id: String,
    pub device_name: String,
    pub bind_type: i32,
    pub user_id: i32,
    pub status: i32,
    pub os_type: i32,
    pub is_p2p: bool,
    pub udid: String,
    pub auth_form: i32,
    pub device_type_id: i32,
    pub os_version: String,
    pub uuid: String,
    pub device_id_type: i32,
    pub device_id_hash: String,
    pub peer_user_id: i32,
    pub local_user_id: i32,
}
// END GENERATED BODY unit.rust.lib.trust_device_profile

// unit_id: unit.rust.lib.access_control_profile
// description: 定义访问控制画像数据结构 AccessControlProfile。包含访问控制 ID、访问者、被访问者等字段。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.access_control_profile
#[derive(Debug, Clone, Default)]
pub struct AccessControlProfile {
    pub access_control_id: i64,
    pub accesser_id: i64,
    pub accessee_id: i64,
    pub trust_device_id: String,
    pub user_id: i32,
    pub bundle_name: String,
    pub bind_type: i32,
    pub bind_level: i32,
    pub bind_time: String,
    pub status: i32,
    pub extra_data: String,
    pub accesser_device_id: String,
    pub accesser_user_id: i32,
    pub accesser_bundle_name: String,
    pub accesser_account_id: String,
    pub accesser_peer_device_id: String,
    pub accesser_peer_user_id: i32,
    pub accesser_peer_account_id: String,
    pub accesser_peer_token_id: i32,
    pub accesser_hap_name: String,
    pub accesser_pin_exchange_type: i32,
    pub accesser_token_id: i64,
    pub accesser_device_name: String,
    pub accesser_service_name: String,
    pub accesser_credential_id: i32,
    pub accesser_status: i32,
    pub accesser_session_key_id: i32,
    pub accesser_hap_signature: String,
    pub accesser_bind_level: i32,
    pub accessee_device_id: String,
    pub accessee_user_id: i32,
    pub accessee_account_id: String,
    pub accessee_token_id: i64,
    pub accessee_device_name: String,
    pub accessee_service_name: String,
    pub accessee_credential_id: i32,
    pub accessee_status: i32,
    pub accessee_session_key_id: i32,
    pub accessee_hap_signature: String,
    pub accessee_bind_level: i32,
    pub accessee_bundle_name: String,
    pub session_key: String,
    pub authentication_type: i32,
    pub device_id_type: i32,
    pub device_id_hash: String,
    pub valid_period: i64,
    pub last_auth_time: i64,
}

// unit_id: unit.rust.lib.local_service_info
// description: 定义本地服务信息数据结构 LocalServiceInfo。包含 bundle_name, pin_exchange_type 等字段。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.local_service_info
#[derive(Debug, Clone, Default)]
pub struct LocalServiceInfo {
    pub bundle_name: String,
    pub pin_exchange_type: i32,
    pub auth_box_type: i32,
    pub auth_type: i32,
    pub pin_code: String,
    pub description: String,
    pub extra_info: String,
}
// END GENERATED BODY unit.rust.lib.local_service_info


// unit_id: unit.rust.lib.product_info
// description: 定义产品信息数据结构 ProductInfo。包含 product_id, model 等字段。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.product_info
#[derive(Debug, Clone, Default)]
pub struct ProductInfo {
    pub product_id: String,
    pub model: String,
    pub product_name: String,
    pub product_short_name: String,
    pub image_version: String,
}
// END GENERATED BODY unit.rust.lib.product_info

// unit_id: unit.rust.lib.device_icon_info
// description: 定义设备图标信息数据结构 DeviceIconInfo。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.device_icon_info
#[derive(Debug, Clone, Default)]
pub struct DeviceIconInfo {
    pub id: String,
    pub product_id: String,
    pub internal_model: String,
    pub sub_product_id: String,
    pub image_type: String,
    pub spec_name: String,
    pub version: String,
    pub wise_version: String,
    pub url: String,
    pub icon: String,
}
// END GENERATED BODY unit.rust.lib.device_icon_info

// unit_id: unit.rust.lib.business_event
// description: 定义业务事件键值对结构 BusinessEvent。包含 key 和 value 字段，并提供 get_key, get_value, set_key, set_value 方法。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.business_event
#[derive(Debug, Clone)]
pub struct BusinessEvent {
    pub key: String,
    pub value: String,
}

impl BusinessEvent {
    pub fn get_key(&self) -> &str {
        &self.key
    }

    pub fn get_value(&self) -> &str {
        &self.value
    }

    pub fn set_key(&mut self, key: &str) {
        self.key = key.to_owned();
    }

    pub fn set_value(&mut self, value: &str) {
        self.value = value.to_owned();
    }
}
// END GENERATED BODY unit.rust.lib.business_event

// Unload handler api trait for delayed task scheduling
pub trait UnloadHandlerApi: Send + Sync {
    fn post_task_delayed(&self, task_id: &str, delay_ms: u64, task: Box<dyn FnOnce() + Send>) -> Result<(), ProfileError>;
    fn remove_task(&self, task_id: &str) -> Result<(), ProfileError>;
}

// unit_id: unit.rust.lib.service_state
// description: 定义全局服务状态结构 ServiceState，包含原子状态字段和线程安全缓存。实现 new 构造、is_initialized 检查、IPC 计数增减、空闲就绪检查等方法。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.service_state
pub type PinCodeCallback = Box<dyn Fn() + Send + Sync + 'static>;

pub struct ServiceState {
    is_inited: std::sync::atomic::AtomicBool,
    running_ipc_count: std::sync::atomic::AtomicI32,
    is_stopped: std::sync::atomic::AtomicBool,
    dynamic_profile_cache: std::sync::Mutex<std::collections::HashMap<String, String>>,
    switch_profile_cache: std::sync::Mutex<std::collections::HashMap<String, CharacteristicProfile>>,
    inited_callbacks: std::sync::Mutex<Vec<PinCodeCallback>>,
    pin_code_callbacks: std::sync::Mutex<Vec<PinCodeCallback>>,
    unload_task_id: std::sync::Mutex<Option<String>>,
    pub unload_handler: std::sync::Mutex<Option<Box<dyn UnloadHandlerApi>>>,
}

impl ServiceState {
    pub fn new() -> Self {
        ServiceState {
            is_inited: std::sync::atomic::AtomicBool::new(false),
            running_ipc_count: std::sync::atomic::AtomicI32::new(0),
            is_stopped: std::sync::atomic::AtomicBool::new(false),
            dynamic_profile_cache: std::sync::Mutex::new(std::collections::HashMap::new()),
            switch_profile_cache: std::sync::Mutex::new(std::collections::HashMap::new()),
            inited_callbacks: std::sync::Mutex::new(Vec::new()),
            pin_code_callbacks: std::sync::Mutex::new(Vec::new()),
            unload_task_id: std::sync::Mutex::new(None),
            unload_handler: std::sync::Mutex::new(None),
        }
    }

    pub fn is_initialized(&self) -> bool {
        self.is_inited.load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn increment_ipc(&self) {
        self.running_ipc_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn decrement_ipc(&self) {
        self.running_ipc_count.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn is_stopped(&self) -> bool {
        self.is_stopped.load(std::sync::atomic::Ordering::Acquire)
}
}
// END GENERATED BODY unit.rust.lib.service_state

// unit_id: unit.rust.lib.ikv_adapter
// description: 定义 KV 存储适配器接口 IKvAdapter，声明所有 KV 操作抽象方法。具体实现由外部模块提供。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.ikv_adapter
pub enum SyncMode {
    Push,
    Pull,
    PushPull,
}

impl Clone for SyncMode {
    fn clone(&self) -> Self { *self }
}

impl Copy for SyncMode {}

pub trait IKvAdapter: Send + Sync {
    fn init(&mut self) -> Result<(), crate::ProfileError>;
    fn uninit(&mut self);
    fn put(&self, key: &str, value: &str) -> Result<(), crate::ProfileError>;
    fn put_batch(&self, batch: &std::collections::HashMap<String, String>) -> Result<(), crate::ProfileError>;
    fn get(&self, key: &str) -> Result<String, crate::ProfileError>;
    fn get_by_prefix(&self, prefix: &str, out: &mut std::collections::HashMap<String, String>) -> Result<(), crate::ProfileError>;
    fn delete(&self, key: &str) -> Result<(), crate::ProfileError>;
    fn delete_by_prefix(&self, prefix: &str) -> Result<(), crate::ProfileError>;
    fn sync(&self, devices: &[String], mode: SyncMode) -> Result<(), crate::ProfileError>;
    fn register_data_change_listener(&self) -> Result<(), crate::ProfileError>;
    fn register_switch_data_callback(&self, _callback: Box<dyn Fn(&str, &str) + Send + Sync>) -> Result<(), crate::ProfileError> {
        Err(crate::ProfileError::InternalError)
    }
}
// END GENERATED BODY unit.rust.lib.ikv_adapter

// unit_id: unit.rust.lib.irdb_adapter
// description: 定义 RDB 数据库适配器接口 IRdbAdapter，声明数据库 CRUD 操作方法。具体实现由外部模块提供。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.irdb_adapter
pub trait IRdbAdapter: Send + Sync {
    fn init(&mut self) -> Result<(), ProfileError>;
    fn uninit(&mut self);
    fn insert(&self, table: &str, values: &HashMap<String, String>) -> Result<i64, ProfileError>;
    fn delete(&self, table: &str, where_clause: &str, args: &[String]) -> Result<(), ProfileError>;
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, args: &[String]) -> Result<(), ProfileError>;
    fn query(&self, sql: &str, args: &[String]) -> Result<Vec<HashMap<String, String>>, ProfileError>;
    fn create_table(&self, sql: &str) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }
    fn create_index(&self, sql: &str) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }
    fn exec_sql(&self, sql: &str) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }
}
// END GENERATED BODY unit.rust.lib.irdb_adapter

// unit_id: unit.rust.lib.crate_public_api
// description: 作为 crate 根模块，声明所有子模块并公开导出核心类型、函数和 trait，使外部消费者可通过 crate 直接访问。
// requirements_refs: requirements://core/files/include_common_dp_services_constants_h, requirements://core/files/include_deviceprofilemanager_device_profile_manager_h, requirements://core/files/include_utils_profile_cache_h
// BEGIN GENERATED BODY unit.rust.lib.crate_public_api
pub mod init;
pub mod stub;
pub mod dynamic;
#[path = "static.rs"]
pub mod static_mod;
pub mod trust_acl;
pub mod subscription;
pub mod radar;
pub mod session_keys;
pub mod static_capability;
pub mod content_sensor;
pub use content_sensor::content_sensor_manager;
pub mod business_event;
pub mod local_service_info;
pub mod service_info_profile;
pub mod profile_data;
pub mod multi_user;
pub mod permission;
pub mod dm_adapter;
pub mod switch;
pub mod dump;
pub mod utils;
pub mod rdb_mock;
pub mod kv_adapter;
pub mod settings_data;
pub use settings_data::SettingsDataManager;

pub use utils::ProfileCache;
pub use utils::ProfileUtils;
pub use utils::EventHandlerFactory;
pub use init::{service_init, service_post_init, create_unload_handler, destroy_unload_handler, delay_unload_task, set_common_event_adapter};
pub use dynamic::DeviceProfileManager;

// QueryType and QueryProfile for generic ACL query
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryType {
    AcerTokenId,
    AcerAndAceeTokenId,
}

#[derive(Debug, Clone, Default)]
pub struct QueryProfile {
    pub accesser_device_id: String,
    pub accesser_user_id: i32,
    pub accesser_account_id: String,
    pub accesser_token_id: i64,
    pub accessee_device_id: String,
    pub accessee_user_id: i32,
    pub accessee_account_id: String,
    pub accessee_token_id: i64,
}

// Additional shared types added during repair
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProfileType {
    DeviceProfile = 0x30,
    ServiceProfile = 0x40,
    CharacteristicProfile = 0x50,
    TrustDeviceProfile = 0x10,
    AccessControlProfile = 0x20,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeType {
    Add = 1,
    Update = 2,
    Delete = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProfileChangeType {
    DeviceProfileAdd,
    DeviceProfileUpdate,
    DeviceProfileDelete,
    ServiceProfileAdd,
    ServiceProfileUpdate,
    ServiceProfileDelete,
    CharacteristicProfileAdd,
    CharacteristicProfileUpdate,
    CharacteristicProfileDelete,
    TrustDeviceProfileActive,
    TrustDeviceProfileInactive,
    TrustDeviceProfileAdd,
    TrustDeviceProfileUpdate,
    TrustDeviceProfileDelete,
}

pub trait IProfileChangeListener: Send + Sync {
    fn on_device_profile_add(&self, _profile: &DeviceProfile) {}
    fn on_device_profile_update(&self, _old: &DeviceProfile, _new: &DeviceProfile) {}
    fn on_device_profile_delete(&self, _profile: &DeviceProfile) {}
    fn on_service_profile_add(&self, _profile: &ServiceProfile) {}
    fn on_service_profile_update(&self, _old: &ServiceProfile, _new: &ServiceProfile) {}
    fn on_service_profile_delete(&self, _profile: &ServiceProfile) {}
    fn on_char_profile_add(&self, _profile: &CharacteristicProfile) {}
    fn on_char_profile_update(&self, _old: &CharacteristicProfile, _new: &CharacteristicProfile) {}
    fn on_char_profile_delete(&self, _profile: &CharacteristicProfile) {}
    fn on_trust_device_profile_active(&self, _profile: &TrustDeviceProfile) -> Result<(), ProfileError> { Ok(()) }
    fn on_trust_device_profile_inactive(&self, _profile: &TrustDeviceProfile) -> Result<(), ProfileError> { Ok(()) }
    fn on_trust_device_profile_add(&self, _profile: &TrustDeviceProfile) -> Result<(), ProfileError> { Ok(()) }
    fn on_trust_device_profile_update(&self, _old: &TrustDeviceProfile, _new: &TrustDeviceProfile) -> Result<(), ProfileError> { Ok(()) }
    fn on_trust_device_profile_delete(&self, _profile: &TrustDeviceProfile) -> Result<(), ProfileError> { Ok(()) }
}

pub struct DpSyncAdapter;

impl DpSyncAdapter {
    pub fn instance() -> &'static DpSyncAdapter {
        static I: DpSyncAdapter = DpSyncAdapter;
        &I
    }

    pub fn sync_profile(&self, _device_id: &str) -> Result<(), ProfileError> {
        Ok(())
    }
}

pub use static_mod::StaticProfileManager;
pub use stub::serialization::DpSyncOptions;
pub use stub::serialization::RemoteHandler;

#[derive(Debug, Clone)]
pub struct TrustedDeviceInfo {
    pub network_id: String,
    pub auth_form: i32,
    pub device_type_id: i32,
    pub os_version: String,
    pub os_type: i32,
    pub udid: String,
    pub uuid: String,
}

pub use permission::PermissionManager;
pub use trust_acl::TrustProfileManager;
pub use profile_data::ProfileDataManager;
pub use subscription::SubscribeProfileManager;
pub use content_sensor::ContentSensorManager;
pub use business_event::BusinessEventManager;
#[derive(Debug, Clone)]
pub struct AssetAttr {
    pub attr_type: i32,
    pub value: Vec<u8>,
}
impl AssetAttr {
    pub fn new(attr_type: i32, value: &[u8]) -> Self {
        AssetAttr {
            attr_type,
            value: value.to_vec(),
        }
    }
}
pub const TAG_ALIAS: i32 = 0x30000002;
pub const TAG_USER_ID: i32 = 0x20000100;
pub const TAG_SECRET: i32 = 0x30000001;
pub const TAG_ACCESSIBILITY: i32 = 0x20000003;
pub const TAG_RETURN_TYPE: i32 = 0x20000040;
pub trait IAssetAdapter: Send + Sync {
    fn put_asset(&self, attrs: &[AssetAttr]) -> Result<(), ProfileError> { Err(ProfileError::InternalError) }
    fn get_asset(&self, query: &[AssetAttr]) -> Result<Vec<AssetAttr>, ProfileError> { Err(ProfileError::InternalError) }
    fn update_asset(&self, query: &[AssetAttr], update: &[AssetAttr]) -> Result<(), ProfileError>;
    fn delete_asset(&self, query: &[AssetAttr]) -> Result<(), ProfileError>;
}
pub use subscription::SubscribeInfo;
pub use init::SERVICE_STATE;

pub trait ISyncCompletedCallback: Send + Sync {
    fn on_sync_completed(&self, result: i32);
}

pub struct SyncCompletedCallbackProxy {
    pub handle: i32,
}

impl SyncCompletedCallbackProxy {
    pub fn from_remote(handler: &RemoteHandler) -> Self {
        SyncCompletedCallbackProxy { handle: handler.handle }
    }
}

impl ISyncCompletedCallback for SyncCompletedCallbackProxy {
    fn on_sync_completed(&self, _result: i32) {
        // In a real implementation, this would send an IPC call to the remote object.
        // For now, we just log or do nothing.
    }
}

pub trait IPinCodeCallback: Send + Sync {
    fn on_pin_code_invalid(&self, bundle_name: &str, pin_exchange_type: i32);
}

pub struct PinCodeCallbackProxy {
    pub handle: i32,
}

impl PinCodeCallbackProxy {
    pub fn from_remote(handler: &RemoteHandler) -> Self {
        PinCodeCallbackProxy { handle: handler.handle }
    }
}

impl IPinCodeCallback for PinCodeCallbackProxy {
    fn on_pin_code_invalid(&self, _bundle_name: &str, _pin_exchange_type: i32) {
        // do nothing for now
    }
}

pub struct RemoteProfileChangeListenerProxy {
    pub handle: i32,
}

impl RemoteProfileChangeListenerProxy {
    pub fn from_remote(handler: &RemoteHandler) -> Self {
        RemoteProfileChangeListenerProxy { handle: handler.handle }
    }
}

impl IProfileChangeListener for RemoteProfileChangeListenerProxy {}

pub const OHOS_TYPE: i32 = 1;
pub const STATIC_CAPABILITY_SVR_ID: &str = "static_cap_svr_id";
pub const STATIC_CAPABILITY_CHAR_ID: &str = "static_capability_char_id";
pub const CHARACTERISTIC_KEY: &str = "CHARACTERISTIC_KEY";
pub const CHARACTERISTIC_VALUE: &str = "CHARACTERISTIC_VALUE";
pub struct ServiceInfoUniqueKey {
    pub device_id: String,
    pub user_id: i32,
    pub token_id: String,
    pub service_id: i32,
    pub bundle_name: String,
}

#[derive(Debug, Clone)]
pub struct ServiceInfoProfile {
    pub device_id: String,
    pub user_id: i32,
    pub network_id: String,
    pub token_id: String,
    pub service_id: i32,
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
    pub service_dicovery_scope: String,
    pub extra_info: String,
}

impl ServiceInfoProfile {
    pub fn from_entries(entries: &std::collections::HashMap<String, String>) -> Result<Self, ProfileError> {
        Ok(ServiceInfoProfile {
            device_id: entries.get("deviceId").cloned().unwrap_or_default(),
            user_id: entries.get("userId").and_then(|v| v.parse().ok()).unwrap_or(0),
            network_id: entries.get("networkId").cloned().unwrap_or_default(),
            token_id: entries.get("tokenId").cloned().unwrap_or_default(),
            service_id: entries.get("serviceId").and_then(|v| v.parse().ok()).unwrap_or(0),
            service_type: entries.get("serviceType").cloned().unwrap_or_default(),
            service_name: entries.get("serviceName").cloned().unwrap_or_default(),
            service_display_name: entries.get("serviceDisplayName").cloned().unwrap_or_default(),
            custom_data: entries.get("customData").cloned().unwrap_or_default(),
            custom_data_len: entries.get("customDataLen").and_then(|v| v.parse().ok()).unwrap_or(0),
            bundle_name: entries.get("bundleName").cloned().unwrap_or_default(),
            module_name: entries.get("moduleName").cloned().unwrap_or_default(),
            ability_name: entries.get("abilityName").cloned().unwrap_or_default(),
            auth_box_type: entries.get("authBoxType").and_then(|v| v.parse().ok()).unwrap_or(0),
            auth_type: entries.get("authType").and_then(|v| v.parse().ok()).unwrap_or(0),
            pin_exchange_type: entries.get("pinExchangeType").and_then(|v| v.parse().ok()).unwrap_or(0),
            pin_code: entries.get("pinCode").cloned().unwrap_or_default(),
            description: entries.get("description").cloned().unwrap_or_default(),
            service_dicovery_scope: entries.get("serviceDicoveryScope").cloned().unwrap_or_default(),
            extra_info: entries.get("extraInfo").cloned().unwrap_or_default(),
        })
    }
}

pub use service_info_profile::ServiceInfoProfileManager;
pub use multi_user::MultiUserManager;

// Re-exports from submodules
pub use dump::DeviceProfileDumper;

