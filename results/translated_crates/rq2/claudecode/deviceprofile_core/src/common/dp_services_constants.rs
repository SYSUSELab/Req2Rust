// Copyright (c) 2024 Huawei Device Co., Ltd.
// Translated from: dp_services_constants.h / dp_services_constants.cpp
// SQL constants, database paths, and table definitions for the device profile service RDB layer.

/// RDB paths and database names
pub const PROFILE_DATA_RDB_PATH: &str = "/data/service/el1/public/database/deviceprofile/";
pub const PROFILE_DATA_DATABASE_NAME: &str = "profile_data.db";
pub const SERVICE_INFO_PROFILE_RDB_PATH: &str = "/data/service/el1/public/database/deviceprofile/";
pub const SERVICE_INFO_PROFILE_DATABASE_NAME: &str = "service_info_profile.db";
pub const LOCAL_SERVICE_INFO_RDB_PATH: &str = "/data/service/el1/public/database/deviceprofile/";
pub const LOCAL_SERVICE_INFO_DATABASE_NAME: &str = "local_service_info.db";

/// General SQL fragments
pub const ID_EQUAL_CONDITION: &str = "id = ?";
pub const AND_LENGTH: i32 = 5;
pub const WHERE_LENGTH: i32 = 7;

// ============================================================================
// DeviceProfile table
// ============================================================================
pub const DEVICE_PROFILE_TABLE: &str = "device_profile";

pub const CREATE_DEVICE_PROFILE_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS device_profile (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    deviceId TEXT NOT NULL,
    userId INTEGER NOT NULL DEFAULT -1,
    accountId TEXT,
    productId TEXT,
    subProductId TEXT,
    model TEXT,
    devType TEXT,
    deviceName TEXT,
    manu TEXT,
    sn TEXT,
    hiv TEXT,
    mac TEXT,
    bleMac TEXT,
    brMac TEXT,
    sleMac TEXT,
    fwv TEXT,
    hwv TEXT,
    swv TEXT,
    protType INTEGER,
    setupType INTEGER,
    wiseUserId TEXT,
    wiseDeviceId TEXT,
    registerTime TEXT,
    modifyTime TEXT,
    shareTime TEXT,
    internalModel TEXT,
    productName TEXT
)"#;

pub const CREATE_DEVICE_PROFILE_TABLE_UNIQUE_INDEX_SQL: &str = r#"
CREATE UNIQUE INDEX IF NOT EXISTS idx_device_profile_deviceId_userId
ON device_profile (deviceId, userId)"#;

pub const CREATE_DEVICE_PROFILE_WISE_DEVICEID_INDEX_SQL: &str = r#"
CREATE INDEX IF NOT EXISTS idx_device_profile_wiseDeviceId
ON device_profile (wiseDeviceId)"#;

pub const SELECT_DEVICE_PROFILE_TABLE: &str = "SELECT * FROM device_profile";
pub const SELECT_DEVICE_PROFILE_TABLE_WHERE_DEVID_USERID: &str =
    "SELECT * FROM device_profile WHERE deviceId = ? AND userId = ?";

pub const ALTER_TABLE_DP_ADD_COLUMN_PRODUCT_NAME_SQL: &str =
    "ALTER TABLE device_profile ADD COLUMN productName TEXT";
pub const ALTER_TABLE_DP_RENAME_COLUMN_INTERNAL_MODEL_SQL: &str =
    "ALTER TABLE device_profile ADD COLUMN internalModel TEXT";

// ============================================================================
// DeviceIconInfo table
// ============================================================================
pub const CREATE_DEVICE_ICON_INFO_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS device_icon_info (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    productId TEXT NOT NULL,
    subProductId TEXT,
    imageType TEXT,
    specName TEXT,
    version TEXT,
    url TEXT,
    icon BLOB,
    internalModel TEXT
)"#;

pub const CREATE_DEVICE_ICON_INFO_TABLE_UNIQUE_INDEX_SQL: &str = r#"
CREATE UNIQUE INDEX IF NOT EXISTS idx_device_icon_info_unique
ON device_icon_info (productId, subProductId, internalModel, imageType, specName)"#;

pub const SELECT_DEVICE_ICON_INFO_TABLE: &str = r#"
SELECT a.*, b.imageVersion as wiseVersion
FROM device_icon_info a LEFT JOIN product_info b
ON a.productId = b.productId"#;

pub const ALTER_TABLE_DEVICE_ICON_INFO_ADD_COLUMN_INTENAL_MODEL_SQL: &str =
    "ALTER TABLE device_icon_info ADD COLUMN internalModel TEXT";

// ============================================================================
// ProductInfo table
// ============================================================================
pub const CREATE_PRODUCT_INFO_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS product_info (
    productId TEXT PRIMARY KEY,
    model TEXT,
    productName TEXT,
    productShortName TEXT,
    imageVersion TEXT
)"#;

pub const SELECT_PRODUCT_INFO_TABLE: &str = "SELECT * FROM product_info";

// ============================================================================
// ServiceProfile table
// ============================================================================
pub const SERVICE_PROFILE_TABLE: &str = "service_profile";

pub const CREATE_SERVICE_PROFILE_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS service_profile (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    deviceProfileId INTEGER NOT NULL,
    serviceId TEXT NOT NULL,
    serviceType TEXT,
    FOREIGN KEY (deviceProfileId) REFERENCES device_profile(id)
)"#;

pub const CREATE_SERVICE_PROFILE_TABLE_INDEX_SERVICEID_SQL: &str = r#"
CREATE INDEX IF NOT EXISTS idx_service_profile_serviceId
ON service_profile (serviceId)"#;

pub const CREATE_SERVICE_PROFILE_TABLE_INDEX_DEVICEPROFILEID_SQL: &str = r#"
CREATE INDEX IF NOT EXISTS idx_service_profile_deviceProfileId
ON service_profile (deviceProfileId)"#;

pub const SELECT_SERVICE_PROGILES: &str = r#"
SELECT sp.* FROM service_profile sp
INNER JOIN device_profile dp ON sp.deviceProfileId = dp.id"#;

pub const SELECT_SERVICE_PROFILE_TABLE_WHERE_DEVID_SERID_SERTYPE: &str =
    "SELECT sp.* FROM service_profile sp INNER JOIN device_profile dp ON sp.deviceProfileId = dp.id WHERE dp.deviceId = ? AND sp.serviceId = ? AND sp.serviceType = ?";

// ============================================================================
// CharacteristicProfile table
// ============================================================================
pub const CHARACTERISTIC_PROFILE_TABLE: &str = "characteristic_profile";

pub const CREATE_CHARACTERISTIC_PROFILE_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS characteristic_profile (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    serviceProfileId INTEGER NOT NULL,
    characteristicKey TEXT NOT NULL,
    characteristicValue TEXT,
    FOREIGN KEY (serviceProfileId) REFERENCES service_profile(id)
)"#;

pub const CREATE_CHARACTERISTIC_PROFILE_TABLE_INDEX_SQL_CHARACTERISTIC_KEY: &str = r#"
CREATE INDEX IF NOT EXISTS idx_characteristic_profile_characteristicKey
ON characteristic_profile (characteristicKey)"#;

pub const CREATE_CHARACTERISTIC_PROFILE_TABLE_INDEX_SQL_SERVICE_PROFILE_ID: &str = r#"
CREATE INDEX IF NOT EXISTS idx_characteristic_profile_serviceProfileId
ON characteristic_profile (serviceProfileId)"#;

pub const SELECT_CHARACTERISTIC_PROFILE_TABLE: &str = r#"
SELECT cp.* FROM characteristic_profile cp
INNER JOIN service_profile sp ON cp.serviceProfileId = sp.id
INNER JOIN device_profile dp ON sp.deviceProfileId = dp.id"#;

pub const SELECT_CHARACTERISTIC_PROFILE_TABLE_MAX_ID: &str =
    "SELECT MAX(id) FROM characteristic_profile";

// ============================================================================
// ServiceInfoProfile table
// ============================================================================
pub const SERVICE_INFO_PROFILE_TABLE_VAL: &str = "service_info_profile";

pub const CREATE_SERVICE_INFO_PROFILE_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS service_info_profile (
    deviceId TEXT NOT NULL,
    userId INTEGER NOT NULL DEFAULT -1,
    networkId TEXT,
    tokenId TEXT NOT NULL,
    serviceId TEXT NOT NULL,
    serviceType TEXT,
    serviceName TEXT,
    serviceDisplayName TEXT,
    customData TEXT,
    customDataLen INTEGER,
    bundleName TEXT NOT NULL,
    moduleName TEXT,
    abilityName TEXT,
    authBoxType INTEGER,
    authType INTEGER,
    pinExchangeType INTEGER DEFAULT 0,
    pinCode TEXT,
    description TEXT,
    serviceDiscoveryScope INTEGER,
    extraInfo TEXT
)"#;

pub const CREATE_SERVICE_INFO_PROFILE_TABLE_UNIQUE_INDEX_SQL: &str = r#"
CREATE UNIQUE INDEX IF NOT EXISTS idx_service_info_profile_unique
ON service_info_profile (deviceId, userId, tokenId, serviceId)"#;

pub const SELECT_SERVICE_INFO_PROFILE_ALL: &str = "SELECT * FROM service_info_profile";
pub const SERVICE_INFO_PROFILE_UNIQUE_INDEX_EQUAL_CONDITION: &str =
    "deviceId = ? AND userId = ? AND tokenId = ? AND serviceId = ?";
pub const SELECT_SERVICE_INFO_PROFILE_TABLE_WHERE_DEVID_USERID_TOKENID_SERVICEID: &str =
    "SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND tokenId = ? AND serviceId = ?";
pub const SELECT_SERVICE_INFO_PROFILE_TABLE_WHERE_DEVID_USERID_TOKENID: &str =
    "SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND tokenId = ?";
pub const SELECT_SERVICE_INFO_PROFILE_TABLE_WHERE_DEVID_USERID_BUNDLENAME: &str =
    "SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND bundleName = ?";

// ============================================================================
// LocalServiceInfo table
// ============================================================================
pub const LOCAL_SERVICE_INFO_TABLE_VAL: &str = "local_service_info";

pub const CREATE_LOCAL_SERVICE_INFO_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS local_service_info (
    bundleName TEXT NOT NULL,
    authBoxType INTEGER,
    authType INTEGER,
    pinExchangeType INTEGER NOT NULL,
    pinCode TEXT,
    description TEXT,
    extraInfo TEXT
)"#;

pub const CREATE_LOCAL_SERVICE_INFO_TABLE_UNIQUE_INDEX_SQL: &str = r#"
CREATE UNIQUE INDEX IF NOT EXISTS idx_local_service_info_unique
ON local_service_info (bundleName, pinExchangeType)"#;

pub const LOCAL_SERVICE_INFO_UNIQUE_INDEX_EQUAL_CONDITION: &str =
    "bundleName = ? AND pinExchangeType = ?";
pub const SELECT_LOCAL_SERVICE_INFO_WHERE_BUNDLENAME_PINEXCHANGETYPE: &str =
    "SELECT * FROM local_service_info WHERE bundleName = ? AND pinExchangeType = ?";
