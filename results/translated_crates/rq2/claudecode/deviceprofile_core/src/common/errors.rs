// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: distributed_device_profile_errors.h

use thiserror::Error;

/// Base error offset for device profile service errors
pub const DP_ERROR_OFFSET: i32 = 98566143;

/// All error codes for the distributed device profile service
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum DpError {
    #[error("Operation succeeded")]
    Success = 0,

    // Parameter validation errors
    #[error("Invalid parameter")]
    InvalidParam = 1,
    #[error("Invalid parameters")]
    InvalidParams = 2,
    #[error("Parameter size exceeded max")]
    ExceedMaxSize = 3,
    #[error("Invalid device id")]
    InvalidDeviceId = 4,
    #[error("Invalid service id")]
    InvalidServiceId = 5,
    #[error("Null pointer")]
    NullPtr = 6,
    #[error("Invalid user id")]
    InvalidUserId = 7,
    #[error("Invalid subscribe info")]
    InvalidSubscribeInfo = 8,
    #[error("Invalid extra data")]
    InvalidExtraData = 9,

    // Database errors
    #[error("Database create failed")]
    DbCreateFail = 10,
    #[error("Database get failed")]
    DbGetFail = 11,
    #[error("Database put failed")]
    DbPutFail = 12,
    #[error("Database delete failed")]
    DbDeleteFail = 13,
    #[error("Database update failed")]
    DbUpdateFail = 14,
    #[error("Database query failed")]
    DbQueryFail = 15,
    #[error("Database exist")]
    DbExist = 16,
    #[error("Database not exist")]
    DbNotExist = 17,
    #[error("Database init failed")]
    DbInitFail = 18,
    #[error("Database uninit failed")]
    DbUninitFail = 19,
    #[error("Database open failed")]
    DbOpenFail = 20,
    #[error("Database corrupted")]
    DbCorrupted = 21,
    #[error("Database not found")]
    DbNotFound = 22,
    #[error("Database exceeded max")]
    DbExceededMax = 23,

    // Cache errors
    #[error("Cache init failed")]
    CacheInitFail = 30,
    #[error("Cache uninit failed")]
    CacheUninitFail = 31,
    #[error("Cache exist")]
    CacheExist = 32,
    #[error("Cache get failed")]
    CacheGetFail = 33,
    #[error("Cache put failed")]
    CachePutFail = 34,
    #[error("Cache delete failed")]
    CacheDeleteFail = 35,

    // IPC errors
    #[error("IPC write failed")]
    IpcWriteFail = 40,
    #[error("IPC read failed")]
    IpcReadFail = 41,
    #[error("Permission denied")]
    PermissionDenied = 42,
    #[error("Not system app")]
    NotSystemApp = 43,
    #[error("Token invalid")]
    TokenInvalid = 44,
    #[error("Post task failed")]
    PostTaskFailed = 45,
    #[error("Send request failed")]
    SendRequestFail = 46,
    #[error("Remote died")]
    RemoteDied = 47,
    #[error("Unload handler null")]
    UnloadHandlerNull = 48,

    // Trust profile manager errors
    #[error("Trust profile manager init failed")]
    TrustProfileManagerInitFail = 50,
    #[error("Trust profile manager uninit failed")]
    TrustProfileManagerUninitFail = 51,
    #[error("Trust profile manager put failed")]
    TrustProfileManagerPutFail = 52,
    #[error("Trust profile manager get failed")]
    TrustProfileManagerGetFail = 53,
    #[error("Trust profile manager delete failed")]
    TrustProfileManagerDeleteFail = 54,

    // Device profile manager errors
    #[error("Device profile manager init failed")]
    DeviceProfileManagerInitFail = 60,
    #[error("Device profile manager uninit failed")]
    DeviceProfileManagerUninitFail = 61,
    #[error("Device profile manager put failed")]
    DeviceProfileManagerPutFail = 62,
    #[error("Device profile manager get failed")]
    DeviceProfileManagerGetFail = 63,

    // Sync errors
    #[error("Sync failed")]
    SyncFail = 70,
    #[error("Sync not support")]
    SyncNotSupport = 71,

    // KV store errors
    #[error("KV store init failed")]
    KvStoreInitFail = 80,
    #[error("KV store put failed")]
    KvStorePutFail = 81,
    #[error("KV store get failed")]
    KvStoreGetFail = 82,
    #[error("KV store delete failed")]
    KvStoreDeleteFail = 83,

    // Multi-user errors
    #[error("Multi-user manager init failed")]
    MultiUserManagerInitFail = 90,
    #[error("Multi-user manager uninit failed")]
    MultiUserManagerUninitFail = 91,

    // Product/Icon info errors
    #[error("Product info manager init failed")]
    ProductInfoManagerInitFail = 100,
    #[error("Device icon info manager init failed")]
    DeviceIconInfoManagerInitFail = 101,

    // Asset errors
    #[error("Asset put failed")]
    AssetPutFail = 110,
    #[error("Asset get failed")]
    AssetGetFail = 111,
    #[error("Asset delete failed")]
    AssetDeleteFail = 112,
    #[error("Asset update failed")]
    AssetUpdateFail = 113,
    #[error("Asset parse failed")]
    AssetParseFail = 114,
    #[error("Asset duplicate")]
    AssetDuplicate = 115,
    #[error("Asset not found")]
    AssetNotFound = 116,

    // Content sensor manager errors
    #[error("Content sensor manager init failed")]
    ContentSensorManagerInitFail = 120,
    #[error("Content sensor manager uninit failed")]
    ContentSensorManagerUninitFail = 121,

    // Subscribe profile manager errors
    #[error("Subscribe profile manager init failed")]
    SubscribeProfileManagerInitFail = 130,
    #[error("Subscribe device profile manager uninit failed")]
    SubscribeDeviceProfileManagerUninitFail = 131,

    // DM adapter errors
    #[error("DM adapter init failed")]
    DmAdapterInitFail = 140,
    #[error("DM adapter uninit failed")]
    DmAdapterUninitFail = 141,

    // Settings data manager errors
    #[error("Settings data manager init failed")]
    SettingsDataManagerInitFail = 150,

    // Service info profile manager errors
    #[error("Service info profile manager init failed")]
    ServiceInfoProfileManagerInitFail = 160,
    #[error("Service info profile exists")]
    ServiceInfoProfileExists = 161,

    // Local service info manager errors
    #[error("Local service info manager init failed")]
    LocalServiceInfoManagerInitFail = 170,

    // Device manager errors
    #[error("Device manager init failed")]
    DeviceManagerInitFail = 180,
    #[error("Device manager uninit failed")]
    DeviceManagerUninitFail = 181,

    // Business event manager errors
    #[error("Business event manager init failed")]
    BusinessEventManagerInitFail = 190,
    #[error("Business event manager uninit failed")]
    BusinessEventManagerUninitFail = 191,
    #[error("Notify business event failed")]
    NotifyBusinessEventFail = 192,

    // PinCode errors
    #[error("Pincode callback null")]
    PinCodeCallbackNull = 200,

    // Device unsupported switch
    #[error("Device unsupported switch")]
    DeviceUnsupportedSwitch = 205,

    // Put char batch fail
    #[error("Put characteristic batch failed")]
    PutCharBatchFail = 210,

    // Static capability
    #[error("Static capability collector init failed")]
    StaticCapabilityCollectorInitFail = 220,

    // Profile data manager errors
    #[error("Profile data manager init failed")]
    ProfileDataManagerInitFail = 230,
    #[error("Profile data manager uninit failed")]
    ProfileDataManagerUninitFail = 231,
}

impl DpError {
    /// Convert the error to its numeric error code with offset
    pub fn code(&self) -> i32 {
        let base = match self {
            // These encode directly into the right range
            DpError::Success => return 0,
            _ => 0,
        };
        // Actually map each variant to the C++ error constant value
        self.to_code_with_offset()
    }

    fn to_code_with_offset(&self) -> i32 {
        let raw: i32 = match self {
            DpError::Success => return 0, // DP_SUCCESS
            DpError::InvalidParam => 1,
            DpError::InvalidParams => 2,
            DpError::ExceedMaxSize => 3,
            DpError::InvalidDeviceId => 4,
            DpError::InvalidServiceId => 5,
            DpError::NullPtr => 6,
            DpError::InvalidUserId => 7,
            DpError::InvalidSubscribeInfo => 8,
            DpError::InvalidExtraData => 9,
            DpError::DbCreateFail => static_cast_i32(DP_ERROR_OFFSET) + 1,
            DpError::DbGetFail => static_cast_i32(DP_ERROR_OFFSET) + 2,
            DpError::DbPutFail => static_cast_i32(DP_ERROR_OFFSET) + 3,
            DpError::DbDeleteFail => static_cast_i32(DP_ERROR_OFFSET) + 4,
            DpError::DbUpdateFail => static_cast_i32(DP_ERROR_OFFSET) + 5,
            DpError::DbQueryFail => static_cast_i32(DP_ERROR_OFFSET) + 6,
            DpError::DbExist => static_cast_i32(DP_ERROR_OFFSET) + 7,
            DpError::DbNotExist => static_cast_i32(DP_ERROR_OFFSET) + 8,
            DpError::DbInitFail => static_cast_i32(DP_ERROR_OFFSET) + 9,
            DpError::DbUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 10,
            DpError::DbOpenFail => static_cast_i32(DP_ERROR_OFFSET) + 11,
            DpError::DbCorrupted => static_cast_i32(DP_ERROR_OFFSET) + 12,
            DpError::DbNotFound => static_cast_i32(DP_ERROR_OFFSET) + 13,
            DpError::DbExceededMax => static_cast_i32(DP_ERROR_OFFSET) + 14,
            DpError::CacheInitFail => static_cast_i32(DP_ERROR_OFFSET) + 15,
            DpError::CacheUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 16,
            DpError::CacheExist => static_cast_i32(DP_ERROR_OFFSET) + 17,
            DpError::CacheGetFail => static_cast_i32(DP_ERROR_OFFSET) + 18,
            DpError::CachePutFail => static_cast_i32(DP_ERROR_OFFSET) + 19,
            DpError::CacheDeleteFail => static_cast_i32(DP_ERROR_OFFSET) + 20,
            DpError::IpcWriteFail => static_cast_i32(DP_ERROR_OFFSET) + 21,
            DpError::IpcReadFail => static_cast_i32(DP_ERROR_OFFSET) + 22,
            DpError::PermissionDenied => static_cast_i32(DP_ERROR_OFFSET) + 23,
            DpError::NotSystemApp => static_cast_i32(DP_ERROR_OFFSET) + 24,
            DpError::TokenInvalid => static_cast_i32(DP_ERROR_OFFSET) + 25,
            DpError::PostTaskFailed => static_cast_i32(DP_ERROR_OFFSET) + 26,
            DpError::SendRequestFail => static_cast_i32(DP_ERROR_OFFSET) + 27,
            DpError::RemoteDied => static_cast_i32(DP_ERROR_OFFSET) + 28,
            DpError::UnloadHandlerNull => static_cast_i32(DP_ERROR_OFFSET) + 29,
            DpError::TrustProfileManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 30,
            DpError::TrustProfileManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 31,
            DpError::TrustProfileManagerPutFail => static_cast_i32(DP_ERROR_OFFSET) + 32,
            DpError::TrustProfileManagerGetFail => static_cast_i32(DP_ERROR_OFFSET) + 33,
            DpError::TrustProfileManagerDeleteFail => static_cast_i32(DP_ERROR_OFFSET) + 34,
            DpError::DeviceProfileManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 35,
            DpError::DeviceProfileManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 36,
            DpError::DeviceProfileManagerPutFail => static_cast_i32(DP_ERROR_OFFSET) + 37,
            DpError::DeviceProfileManagerGetFail => static_cast_i32(DP_ERROR_OFFSET) + 38,
            DpError::SyncFail => static_cast_i32(DP_ERROR_OFFSET) + 39,
            DpError::SyncNotSupport => static_cast_i32(DP_ERROR_OFFSET) + 40,
            DpError::KvStoreInitFail => static_cast_i32(DP_ERROR_OFFSET) + 41,
            DpError::KvStorePutFail => static_cast_i32(DP_ERROR_OFFSET) + 42,
            DpError::KvStoreGetFail => static_cast_i32(DP_ERROR_OFFSET) + 43,
            DpError::KvStoreDeleteFail => static_cast_i32(DP_ERROR_OFFSET) + 44,
            DpError::MultiUserManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 45,
            DpError::MultiUserManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 46,
            DpError::ProductInfoManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 47,
            DpError::DeviceIconInfoManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 48,
            DpError::AssetPutFail => static_cast_i32(DP_ERROR_OFFSET) + 49,
            DpError::AssetGetFail => static_cast_i32(DP_ERROR_OFFSET) + 50,
            DpError::AssetDeleteFail => static_cast_i32(DP_ERROR_OFFSET) + 51,
            DpError::AssetUpdateFail => static_cast_i32(DP_ERROR_OFFSET) + 52,
            DpError::AssetParseFail => static_cast_i32(DP_ERROR_OFFSET) + 53,
            DpError::AssetDuplicate => static_cast_i32(DP_ERROR_OFFSET) + 54,
            DpError::AssetNotFound => static_cast_i32(DP_ERROR_OFFSET) + 55,
            DpError::ContentSensorManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 56,
            DpError::ContentSensorManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 57,
            DpError::SubscribeProfileManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 58,
            DpError::SubscribeDeviceProfileManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 59,
            DpError::DmAdapterInitFail => static_cast_i32(DP_ERROR_OFFSET) + 60,
            DpError::DmAdapterUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 61,
            DpError::SettingsDataManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 62,
            DpError::ServiceInfoProfileManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 63,
            DpError::ServiceInfoProfileExists => static_cast_i32(DP_ERROR_OFFSET) + 64,
            DpError::LocalServiceInfoManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 65,
            DpError::DeviceManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 66,
            DpError::DeviceManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 67,
            DpError::BusinessEventManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 68,
            DpError::BusinessEventManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 69,
            DpError::NotifyBusinessEventFail => static_cast_i32(DP_ERROR_OFFSET) + 70,
            DpError::PinCodeCallbackNull => static_cast_i32(DP_ERROR_OFFSET) + 71,
            DpError::DeviceUnsupportedSwitch => static_cast_i32(DP_ERROR_OFFSET) + 72,
            DpError::PutCharBatchFail => static_cast_i32(DP_ERROR_OFFSET) + 73,
            DpError::StaticCapabilityCollectorInitFail => static_cast_i32(DP_ERROR_OFFSET) + 74,
            DpError::ProfileDataManagerInitFail => static_cast_i32(DP_ERROR_OFFSET) + 75,
            DpError::ProfileDataManagerUninitFail => static_cast_i32(DP_ERROR_OFFSET) + 76,
        };
        if raw == 0 {
            return 0;
        }
        raw
    }
}

fn static_cast_i32(v: i32) -> i32 {
    v
}

/// Type alias for Result with DpError
pub type DpResult<T> = Result<T, DpError>;
