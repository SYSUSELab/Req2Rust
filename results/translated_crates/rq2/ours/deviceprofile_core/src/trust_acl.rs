pub use crate::*;

// 管理基于 RDB 的信任设备和访问控制画像，包括 ID 重用、存在检查、ACL 状态更新和订阅通知触发。

use crate::ProfileError;
use crate::TrustDeviceProfile;
use crate::AccessControlProfile;
use crate::IRdbAdapter;
use crate::utils::ProfileUtils;
use crate::rdb_mock::InMemoryRdb;
use crate::PermissionManager;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::collections::HashMap;

static PIN_CODE_CALLBACKS: OnceLock<Mutex<HashMap<(String, i32), Vec<Arc<dyn crate::IPinCodeCallback>>>>> = OnceLock::new();
fn get_pin_code_callbacks() -> &'static Mutex<HashMap<(String, i32), Vec<Arc<dyn crate::IPinCodeCallback>>>> {
    PIN_CODE_CALLBACKS.get_or_init(|| Mutex::new(HashMap::new()))
}

const DEFAULT_USER_ID: i32 = -1;
const DEFAULT_USER_ID_EXTRA: i32 = 0;
const SAME_ACCOUNT: i32 = 1; // BindType::SAME_ACCOUNT
const USER: i32 = 1; // BindLevel::USER
const STATUS_ACTIVE: i32 = 1;
const STATUS_INACTIVE: i32 = 0;


// unit_id: unit.rust.trust.acl.manager
// description: 定义 TrustProfileManager 结构体，持有 RDB 适配器 Arc 和互斥锁，提供全局单例 instance 方法。
// requirements_refs: requirements://core/files/src_trustprofilemanager_trust_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.trust.acl.manager
pub struct TrustProfileManager {
    rdb: std::sync::Mutex<Option<std::sync::Arc<dyn crate::IRdbAdapter>>>,
    acl_mutex: std::sync::Mutex<()>,
    rdb_mutex: std::sync::Mutex<()>,
}

impl TrustProfileManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<TrustProfileManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| TrustProfileManager {
            rdb: std::sync::Mutex::new(None),
            acl_mutex: std::sync::Mutex::new(()),
            rdb_mutex: std::sync::Mutex::new(()),
        })
    }

    pub fn init(&self) -> Result<(), crate::ProfileError> {
        const CURRENT_VERSION: i32 = 1;
        let rdb_opt = {
            let guard = self.rdb.lock().map_err(|_| ProfileError::InternalError)?;
            guard.clone()
        };
        if let Some(rdb) = rdb_opt {
            let version_rows = rdb.query("PRAGMA user_version", &[])?;
            let current_version: i32 = version_rows.first()
                .and_then(|r| r.get("user_version"))
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            if current_version < CURRENT_VERSION {
                // future migrations: if current_version < 2 { ... }
                rdb.exec_sql(&format!("PRAGMA user_version = {}", CURRENT_VERSION))?;
            }
            return Ok(());
        }

        let db = crate::rdb_mock::InMemoryRdb::new();
        db.create_table("CREATE TABLE IF NOT EXISTS trust_device (deviceId TEXT PRIMARY KEY, userId INTEGER, networkId TEXT, deviceName TEXT, bindType INTEGER, status INTEGER, osType INTEGER, isP2p INTEGER, udid TEXT, deviceIdType INTEGER, deviceIdHash TEXT, peerUserId INTEGER, localUserId INTEGER)")?;
        db.create_table("CREATE TABLE IF NOT EXISTS accesser (accesserId INTEGER PRIMARY KEY AUTOINCREMENT, userId INTEGER, bundleName TEXT, accountId TEXT, peerDeviceId TEXT, peerUserId INTEGER, peerAccountId TEXT, peerTokenId TEXT, hapName TEXT, pinExchangeType INTEGER, deviceName TEXT DEFAULT '', serviceName TEXT DEFAULT '', credentialId INTEGER DEFAULT 0, status INTEGER DEFAULT 0, sessionKeyId INTEGER DEFAULT 0, bindLevel INTEGER DEFAULT 0, hapSignature TEXT DEFAULT '')")?;
        db.create_table("CREATE TABLE IF NOT EXISTS accessee (accesseeId INTEGER PRIMARY KEY AUTOINCREMENT, userId INTEGER, bundleName TEXT, accountId TEXT, tokenId INTEGER, deviceId TEXT, deviceName TEXT DEFAULT '', serviceName TEXT DEFAULT '', credentialId INTEGER DEFAULT 0, status INTEGER DEFAULT 0, sessionKeyId INTEGER DEFAULT 0, bindLevel INTEGER DEFAULT 0, hapSignature TEXT DEFAULT '')")?;
        db.create_table("CREATE TABLE IF NOT EXISTS access_control (accessControlId INTEGER PRIMARY KEY AUTOINCREMENT, accesserId INTEGER, accesseeId INTEGER, trustDeviceId TEXT, sessionKey TEXT, bindType INTEGER, authenticationType INTEGER, deviceIdType INTEGER, deviceIdHash TEXT, status INTEGER, validPeriod INTEGER, lastAuthTime INTEGER, bindLevel INTEGER, extraData TEXT)")?;
        db.create_index("CREATE UNIQUE INDEX IF NOT EXISTS idx_trust_device_deviceId_userId ON trust_device (deviceId, userId)")?;
        db.create_index("CREATE UNIQUE INDEX IF NOT EXISTS idx_accesser_unique ON accesser (bundleName, pinExchangeType, peerDeviceId, peerUserId, peerAccountId, peerTokenId, hapName, deviceName, serviceName, credentialId, status, sessionKeyId, bindLevel, hapSignature)")?;
        db.create_index("CREATE UNIQUE INDEX IF NOT EXISTS idx_accessee_unique ON accessee (userId, bundleName, accountId, tokenId, deviceId, deviceName, serviceName, credentialId, status, sessionKeyId, bindLevel, hapSignature)")?;

        // Ensure missing columns are added for existing tables (alter table for each)
        {
            let accesser_info = db.query("PRAGMA table_info(accesser)", &[]).map_err(|_| crate::ProfileError::RdbCreateTableFail)?;
            let accesser_cols: Vec<&str> = vec!["deviceName", "serviceName", "credentialId", "status", "sessionKeyId", "bindLevel", "hapSignature"];
            for col in &accesser_cols {
                if !accesser_info.iter().any(|r| r.get("name").map(|s| s.as_str()) == Some(col)) {
                    let col_def = if *col == "hapSignature" { "hapSignature TEXT DEFAULT ''".to_string() }
                                  else if *col == "deviceName" || *col == "serviceName" { format!("{} TEXT DEFAULT ''", col) }
                                  else { format!("{} INTEGER DEFAULT 0", col) };
                    db.exec_sql(&format!("ALTER TABLE accesser ADD COLUMN {}", col_def))
                        .map_err(|_| crate::ProfileError::RdbCreateTableFail)?;
                }
            }
        }
        {
            let accessee_info = db.query("PRAGMA table_info(accessee)", &[]).map_err(|_| crate::ProfileError::RdbCreateTableFail)?;
            let accessee_cols: Vec<&str> = vec!["accesseeCredentialId", "deviceName", "serviceName", "credentialId", "status", "sessionKeyId", "bindLevel", "hapSignature"];
            for col in &accessee_cols {
                if !accessee_info.iter().any(|r| r.get("name").map(|s| s.as_str()) == Some(col)) {
                    let col_def = if *col == "accesseeCredentialId" || *col == "hapSignature" || *col == "deviceName" || *col == "serviceName" { format!("{} TEXT DEFAULT ''", col) }
                                  else { format!("{} INTEGER DEFAULT 0", col) };
                    db.exec_sql(&format!("ALTER TABLE accessee ADD COLUMN {}", col_def))
                        .map_err(|_| crate::ProfileError::RdbCreateTableFail)?;
                }
            }
        }
        {
            let acl_info = db.query("PRAGMA table_info(access_control)", &[]).map_err(|_| crate::ProfileError::RdbCreateTableFail)?;
            if !acl_info.iter().any(|r| r.get("name").map(|s| s.as_str()) == Some("bindLevel")) {
                db.exec_sql("ALTER TABLE access_control ADD COLUMN bindLevel INTEGER")
                    .map_err(|_| crate::ProfileError::RdbCreateTableFail)?;
            }
        }

        db.exec_sql(&format!("PRAGMA user_version = {}", CURRENT_VERSION))
            .map_err(|_| crate::ProfileError::RdbCreateTableFail)?;

        let mut guard = self.rdb.lock().map_err(|_| crate::ProfileError::InternalError)?;
        *guard = Some(std::sync::Arc::new(db));
        Ok(())
    }

    fn get_rdb(&self) -> Result<std::sync::Arc<dyn crate::IRdbAdapter>, ProfileError> {
        let guard = self.rdb.lock().map_err(|_| ProfileError::InternalError)?;
        guard.clone().ok_or(ProfileError::InternalError)
    }

    fn update_accesser_profile(&self, _existing: &AccessControlProfile, new: &AccessControlProfile) -> Result<(), ProfileError> {
        // In C++ UpdateAccesserProfile directly takes the profile and updates all columns
        // via ProfileUtils::AccesserToEntries, so we update every accesser column unconditionally.
        let mut values = HashMap::new();
        values.insert("userId".to_string(), new.accesser_user_id.to_string());
        values.insert("bundleName".to_string(), new.accesser_bundle_name.clone());
        values.insert("accountId".to_string(), new.accesser_account_id.clone());
        values.insert("peerDeviceId".to_string(), new.accesser_peer_device_id.clone());
        values.insert("peerUserId".to_string(), new.accesser_peer_user_id.to_string());
        values.insert("peerAccountId".to_string(), new.accesser_peer_account_id.clone());
        values.insert("peerTokenId".to_string(), new.accesser_peer_token_id.to_string());
        values.insert("hapName".to_string(), new.accesser_hap_name.clone());
        values.insert("pinExchangeType".to_string(), new.accesser_pin_exchange_type.to_string());
        values.insert("deviceName".to_string(), new.accesser_device_name.clone());
        values.insert("serviceName".to_string(), new.accesser_service_name.clone());
        values.insert("credentialId".to_string(), new.accesser_credential_id.to_string());
        values.insert("status".to_string(), new.accesser_status.to_string());
        values.insert("sessionKeyId".to_string(), new.accesser_session_key_id.to_string());
        values.insert("bindLevel".to_string(), new.accesser_bind_level.to_string());
        values.insert("hapSignature".to_string(), new.accesser_hap_signature.clone());

        let id_str = new.accesser_id.to_string();
        self.get_rdb()?.update("accesser", &values, "accesserId = ?", &[id_str])
            .map_err(|_| ProfileError::RdbUpdateFail)
    }
}
// END GENERATED BODY unit.rust.trust.acl.manager

// unit_id: unit.rust.trust.acl.put_trust_device
// description: 将 TrustDeviceProfile 转换为键值对并插入 trust_device 表。若插入失败返回错误。
// requirements_refs: requirements://core/files/src_trustprofilemanager_trust_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.trust.acl.put_trust_device
impl TrustProfileManager {
    pub fn put_trust_device_profile(&self, profile: &TrustDeviceProfile) -> Result<(), ProfileError> {

        let entries = crate::utils::ProfileUtils::convert_to_trust_device_entries(profile);
        let _guard = self.rdb_mutex.lock().map_err(|_| ProfileError::InternalError)?;
        self.get_rdb()?.insert("trust_device", &entries)
            .map_err(|_| ProfileError::RdbPutFail)?;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.put_trust_device

// unit_id: unit.rust.trust.acl.get_trust_device
// description: 根据 deviceId 查询 trust_device 表，返回画像；若无数据返回 NotFound。
// BEGIN GENERATED BODY unit.rust.trust.acl.get_trust_device
impl TrustProfileManager {
    pub fn get_trust_device_profile(&self, device_id: &str) -> Result<crate::TrustDeviceProfile, crate::ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetTrustDeviceProfile") {
            return Err(crate::ProfileError::PermissionDenied);
        }
        let sql = "SELECT * FROM trust_device WHERE deviceId = ?";
        let args = vec![device_id.to_string()];
        let rows = self.get_rdb()?.query(sql, &args)?;
        if rows.is_empty() {
            return Err(crate::ProfileError::NotFound);
        }
        let profile = crate::utils::ProfileUtils::convert_to_trust_device_profile(&rows[0]);
        Ok(profile)
    }

    pub fn get_all_trust_device_profile(&self) -> Result<Vec<crate::TrustDeviceProfile>, crate::ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetAllTrustDeviceProfile") {
            return Err(crate::ProfileError::PermissionDenied);
        }
        let sql = "SELECT * FROM trust_device";
        let rows = self.get_rdb()?.query(sql, &[])?;
        let mut profiles = Vec::new();
        for row in &rows {
            let profile = crate::utils::ProfileUtils::convert_to_trust_device_profile(row);
            profiles.push(profile);
        }
        Ok(profiles)
    }
}
// END GENERATED BODY unit.rust.trust.acl.get_trust_device

// unit_id: unit.rust.trust.acl.check_device_user_exists
// description: 检查 trust_device 表是否存在给定 deviceId 和 userId 记录。用于决定后续通知。
// BEGIN GENERATED BODY unit.rust.trust.acl.check_device_user_exists
impl TrustProfileManager {
    fn check_device_id_and_user_id_exists(&self, profile: &AccessControlProfile) -> Result<bool, ProfileError> {
        let peer_device_id = profile.trust_device_id.clone();
        let local_device_id = profile.accessee_device_id.clone();
        let mut peer_user_id = profile.accesser_user_id;
        let mut local_user_id = profile.accessee_user_id;

        if profile.accessee_device_id == profile.trust_device_id {
            peer_user_id = profile.accessee_user_id;
            local_user_id = profile.accesser_user_id;
        }
        let local_device_id_for_check = if profile.accessee_device_id == profile.trust_device_id {
            profile.accesser_peer_device_id.clone()
        } else {
            profile.accessee_device_id.clone()
        };

        let all_acl = self.get_all_acl_include_lnn_acl_inner()?;
        let mut is_exists = false;
        for acl in all_acl {
            let extra = &acl.extra_data;
            if extra.contains("\"isLnnAcl\":true") {
                continue;
            }
            if acl.trust_device_id != peer_device_id {
                continue;
            }
            let acl_accesser_device_id = acl.accesser_peer_device_id.clone();
            let acl_accessee_device_id = acl.accessee_device_id.clone();
            let acl_accesser_user_id = acl.accesser_user_id;
            let acl_accessee_user_id = acl.accessee_user_id;

            let forward = local_device_id_for_check == acl_accesser_device_id
                && local_user_id == acl_accesser_user_id
                && peer_device_id == acl_accessee_device_id
                && peer_user_id == acl_accessee_user_id;
            let reverse = peer_device_id == acl_accesser_device_id
                && peer_user_id == acl_accesser_user_id
                && local_device_id_for_check == acl_accessee_device_id
                && local_user_id == acl_accessee_user_id;
            if forward || reverse {
                is_exists = true;
                break;
            }
        }
        Ok(is_exists)
    }
}
// END GENERATED BODY unit.rust.trust.acl.check_device_user_exists

// unit_id: unit.rust.trust.acl.next_access_control_id
// description: 查询 access_control 表获取最大 accessControlId，返回 max+1（若表空则返回 1）。
// BEGIN GENERATED BODY unit.rust.trust.acl.next_access_control_id
impl TrustProfileManager {
    fn next_access_control_id(&self) -> Result<i64, crate::ProfileError> {
        let sql = "SELECT MAX(accessControlId) FROM access_control";
        let args: Vec<String> = Vec::new();
        let rows = self.get_rdb()?.query(sql, &args)?;
        let max_id: Option<i64> = rows
            .get(0)
            .and_then(|row| row.get("MAX(accessControlId)"))
            .and_then(|val| {
                let s = val.as_str().trim();
                if s.is_empty() || s.eq_ignore_ascii_case("null") {
                    None
                } else {
                    s.parse().ok()
                }
            });
        Ok(max_id.map_or(1, |v| v + 1))
    }
}
// END GENERATED BODY unit.rust.trust.acl.next_access_control_id

// unit_id: unit.rust.trust.acl.put_accesser
// description: 若 accesser 已存在则复用其 ID；否则生成新 ID 并插入行。更新 profile.accesserId。
// BEGIN GENERATED BODY unit.rust.trust.acl.put_accesser
impl TrustProfileManager {
    fn put_accesser_profile(&self, profile: &mut AccessControlProfile) -> Result<(), ProfileError> {
        let select_sql = "SELECT accesserId FROM accesser WHERE bundleName = ? AND pinExchangeType = ? AND peerDeviceId = ? AND peerUserId = ? AND peerAccountId = ? AND peerTokenId = ? AND hapName = ? AND deviceName = ? AND serviceName = ? AND credentialId = ? AND status = ? AND sessionKeyId = ? AND bindLevel = ? AND hapSignature = ? AND userId = ? AND accountId = ?";
        let args = vec![
            profile.accesser_bundle_name.clone(),
            profile.accesser_pin_exchange_type.to_string(),
            profile.accesser_peer_device_id.clone(),
            profile.accesser_peer_user_id.to_string(),
            profile.accesser_peer_account_id.clone(),
            profile.accesser_peer_token_id.to_string(),
            profile.accesser_hap_name.clone(),
            profile.accesser_device_name.clone(),
            profile.accesser_service_name.clone(),
            profile.accesser_credential_id.to_string(),
            profile.accesser_status.to_string(),
            profile.accesser_session_key_id.to_string(),
            profile.accesser_bind_level.to_string(),
            profile.accesser_hap_signature.clone(),
            profile.accesser_user_id.to_string(),
            profile.accesser_account_id.clone(),
        ];

        let results = self.get_rdb()?.query(select_sql, &args)?;

        if !results.is_empty() {
            let row = &results[0];
            let accesser_id_str = row.get("accesserId").ok_or(ProfileError::RdbQueryFail)?;
            let accesser_id: i64 = accesser_id_str.parse().map_err(|_| ProfileError::RdbQueryFail)?;
            profile.accesser_id = accesser_id;
            return Ok(());
        }

        let max_sql = "SELECT MAX(accesserId) AS max_id FROM accesser";
        let max_results = self.get_rdb()?.query(max_sql, &[])?;
        let new_id = if max_results.is_empty() {
            1
        } else {
            let row = &max_results[0];
            match row.get("max_id") {
                Some(val) if !val.is_empty() => val.parse::<i64>().unwrap_or(0) + 1,
                _ => 1,
            }
        };

        let mut values = HashMap::new();
        values.insert("accesserId".to_string(), new_id.to_string());
        values.insert("userId".to_string(), profile.accesser_user_id.to_string());
        values.insert("bundleName".to_string(), profile.accesser_bundle_name.clone());
        values.insert("accountId".to_string(), profile.accesser_account_id.clone());
        values.insert("pinExchangeType".to_string(), profile.accesser_pin_exchange_type.to_string());
        values.insert("peerDeviceId".to_string(), profile.accesser_peer_device_id.clone());
        values.insert("peerUserId".to_string(), profile.accesser_peer_user_id.to_string());
        values.insert("peerAccountId".to_string(), profile.accesser_peer_account_id.clone());
        values.insert("peerTokenId".to_string(), profile.accesser_peer_token_id.to_string());
        values.insert("hapName".to_string(), profile.accesser_hap_name.clone());
        values.insert("deviceName".to_string(), profile.accesser_device_name.clone());
        values.insert("serviceName".to_string(), profile.accesser_service_name.clone());
        values.insert("credentialId".to_string(), profile.accesser_credential_id.to_string());
        values.insert("status".to_string(), profile.accesser_status.to_string());
        values.insert("sessionKeyId".to_string(), profile.accesser_session_key_id.to_string());
        values.insert("bindLevel".to_string(), profile.accesser_bind_level.to_string());
        values.insert("hapSignature".to_string(), profile.accesser_hap_signature.clone());

        self.get_rdb()?.insert("accesser", &values).map_err(|_| ProfileError::RdbPutFail)?;
        profile.accesser_id = new_id;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.put_accesser

// unit_id: unit.rust.trust.acl.put_accessee
// description: 若 accessee 已存在则复用其 ID；否则生成新 ID 并插入行。更新 profile.accesseeId。
// BEGIN GENERATED BODY unit.rust.trust.acl.put_accessee
impl TrustProfileManager {
    fn put_accessee_profile(&self, profile: &mut crate::AccessControlProfile) -> Result<(), crate::ProfileError> {
        // Build a correct entries map for accessee table columns:
        // accesseeId, userId, bundleName, accountId, tokenId, deviceId, deviceName, serviceName, credentialId, status, sessionKeyId, bindLevel, hapSignature
        let mut entries = HashMap::new();
        entries.insert("userId".to_string(), profile.accessee_user_id.to_string());
        entries.insert("bundleName".to_string(), profile.accessee_bundle_name.clone());
        entries.insert("accountId".to_string(), profile.accessee_account_id.clone());
        entries.insert("tokenId".to_string(), profile.accessee_token_id.to_string());
        entries.insert("deviceId".to_string(), profile.accessee_device_id.clone());
        entries.insert("deviceName".to_string(), profile.accessee_device_name.clone());
        entries.insert("serviceName".to_string(), profile.accessee_service_name.clone());
        entries.insert("credentialId".to_string(), profile.accessee_credential_id.to_string());
        entries.insert("status".to_string(), profile.accessee_status.to_string());
        entries.insert("sessionKeyId".to_string(), profile.accessee_session_key_id.to_string());
        entries.insert("bindLevel".to_string(), profile.accessee_bind_level.to_string());
        entries.insert("hapSignature".to_string(), profile.accessee_hap_signature.clone());
        // The existence check uses all non-id columns (the unique index columns)
        let where_parts = vec![
            "userId = ?",
            "bundleName = ?",
            "accountId = ?",
            "tokenId = ?",
            "deviceId = ?",
            "deviceName = ?",
            "serviceName = ?",
            "credentialId = ?",
            "status = ?",
            "sessionKeyId = ?",
            "bindLevel = ?",
            "hapSignature = ?",
        ];
        let args: Vec<String> = vec![
            profile.accessee_user_id.to_string(),
            profile.accessee_bundle_name.clone(),
            profile.accessee_account_id.clone(),
            profile.accessee_token_id.to_string(),
            profile.accessee_device_id.clone(),
            profile.accessee_device_name.clone(),
            profile.accessee_service_name.clone(),
            profile.accessee_credential_id.to_string(),
            profile.accessee_status.to_string(),
            profile.accessee_session_key_id.to_string(),
            profile.accessee_bind_level.to_string(),
            profile.accessee_hap_signature.clone(),
        ];
        let sql = format!("SELECT accesseeId FROM accessee WHERE {}", where_parts.join(" AND "));
        let rows = self.get_rdb()?.query(&sql, &args)?;
        if let Some(row) = rows.first() {
            let id_str = row.get("accesseeId").ok_or(crate::ProfileError::RdbQueryFail)?;
            let id: i64 = id_str.parse().map_err(|_| crate::ProfileError::RdbQueryFail)?;
            profile.accessee_id = id;
            return Ok(());
        }

        // Not found: insert new row
        let max_sql = "SELECT MAX(accesseeId) AS max_id FROM accessee";
        let max_rows = self.get_rdb()?.query(max_sql, &[])?;
        let max_id: i64 = max_rows.first()
            .and_then(|row| row.get("max_id"))
            .and_then(|v| if v.is_empty() { None } else { v.parse().ok() })
            .unwrap_or(0);
        let new_id = max_id + 1;
        entries.insert("accesseeId".to_string(), new_id.to_string());
        self.get_rdb()?.insert("accessee", &entries)?;
        profile.accessee_id = new_id;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.put_accessee

// unit_id: unit.rust.trust.acl.is_acl_exists
// description: 检查是否已存在相同的 ACL 条目（忽略状态字段），通过匹配 accesserId, accesseeId, trustDeviceId, userId, bundleName, bindType, bindTime 等。
// BEGIN GENERATED BODY unit.rust.trust.acl.is_acl_exists
impl TrustProfileManager {
    fn is_acl_exists(&self, profile: &AccessControlProfile) -> Result<bool, ProfileError> {
        let sql = "SELECT COUNT(*) AS cnt FROM access_control WHERE accesserId = ? AND accesseeId = ? AND trustDeviceId = ? AND sessionKey = ? AND bindType = ? AND authenticationType = ? AND deviceIdType = ? AND deviceIdHash = ? AND validPeriod = ? AND lastAuthTime = ? AND bindLevel = ?";
        let args = vec![
            profile.accesser_id.to_string(),
            profile.accessee_id.to_string(),
            profile.trust_device_id.clone(),
            profile.session_key.clone(),
            profile.bind_type.to_string(),
            profile.authentication_type.to_string(),
            profile.device_id_type.to_string(),
            profile.device_id_hash.clone(),
            profile.valid_period.to_string(),
            profile.last_auth_time.to_string(),
            profile.bind_level.to_string(),
        ];
        let results = self.get_rdb()?.query(sql, &args)?;
        if results.is_empty() {
            return Ok(false);
        }
        let count_str = results[0].get("cnt").map(|s| s.as_str()).unwrap_or("0");
        let count: i64 = count_str.parse().map_err(|_| ProfileError::InternalError)?;
        Ok(count > 0)
    }
}
// END GENERATED BODY unit.rust.trust.acl.is_acl_exists

// unit_id: unit.rust.trust.acl.get_result_status
// description: 查询指定 trustDeviceId 的所有 ACL，若任意状态为 1 则返回 1，否则返回 0。
// BEGIN GENERATED BODY unit.rust.trust.acl.get_result_status
impl TrustProfileManager {
    fn get_result_status(&self, trust_device_id: &str) -> Result<i32, ProfileError> {
        let sql = "SELECT status FROM access_control WHERE trustDeviceId = ?";
        let rows = self.get_rdb()?.query(sql, &[trust_device_id.to_string()])?;
        for row in &rows {
            if let Some(v) = row.get("status") {
                let st: i32 = v.parse().unwrap_or(0);
                if st == 1 {
                    return Ok(1);
                }
            }
        }
        Ok(0)
    }
}
// END GENERATED BODY unit.rust.trust.acl.get_result_status

// unit_id: unit.rust.trust.acl.put_acl_check
// description: 在插入 ACL 后同步信任设备表并通知。若之前信任设备信息不存在且非 LNN ACL，则通知添加；若设备不存在则插入，若存在则更新状态。
// calls: unit.rust.trust.acl.get_trust_device, unit.rust.trust.acl.put_trust_device, unit.rust.trust.acl.update_trust_device
// BEGIN GENERATED BODY unit.rust.trust.acl.put_acl_check
impl TrustProfileManager {
    fn put_acl_check(&self, profile: &AccessControlProfile, peer_dev_info_exists: bool) -> Result<(), ProfileError> {
        // Use ProfileUtils to convert from ACL to TrustDeviceProfile, mirroring C++ PutAclCheck
        let trust_profile = crate::utils::ProfileUtils::convert_acl_to_trust_device(profile);

        let is_lnn_acl = profile.extra_data.contains("\"isLnnAcl\":true");
        if !peer_dev_info_exists && !is_lnn_acl {
            crate::subscription::SubscribeProfileManager::instance()
                .notify_trust_device_add(&trust_profile)
                .map_err(|_| ProfileError::DpNotifyFail)?;
        }

        let device_id = &profile.trust_device_id;
        let count_sql = "SELECT COUNT(*) AS cnt FROM trust_device WHERE deviceId = ?";
        let count_rows = self.get_rdb()?.query(count_sql, &[device_id.clone()])?;
        let count: i32 = count_rows.first()
            .and_then(|r| r.get("cnt"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);

        if count == 0 {
            self.put_trust_device_profile(&trust_profile)?;
        } else {
            // Fetch existing trust device profile and update status
            let mut existing = self.get_trust_device_profile(device_id)?;
            let status = self.get_result_status(device_id)?;
            existing.status = status;
            self.update_trust_device_profile(&existing)?;
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.put_acl_check

// unit_id: unit.rust.trust.acl.put_access_control_profile
// description: 插入访问控制画像，包含 ID 分配、accesser/accessee 复用或插入、重复检查，以及后续信任设备处理。若重复 ACL 存在则返回成功但不插入 ACL 行。
// calls: unit.rust.trust.acl.check_device_user_exists, unit.rust.trust.acl.next_access_control_id, unit.rust.trust.acl.put_accesser, unit.rust.trust.acl.put_accessee, unit.rust.trust.acl.is_acl_exists, unit.rust.trust.acl.put_acl_check
// requirements_refs: requirements://core/files/src_trustprofilemanager_trust_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.trust.acl.put_access_control_profile
impl TrustProfileManager {
    pub fn put_access_control_profile(&self, profile: &mut AccessControlProfile) -> Result<(), ProfileError> {
        let _lock = self.acl_mutex.lock().map_err(|_| ProfileError::InternalError)?;
        let peer_dev_info_exists = self.check_device_id_and_user_id_exists(profile)?;
        let new_id = self.next_access_control_id()?;
        profile.access_control_id = new_id;
        self.put_accesser_profile(profile)?;
        self.put_accessee_profile(profile)?;
        let acl_exists = self.is_acl_exists(profile)?;
        if !acl_exists {
            let mut values = HashMap::new();
            values.insert("accessControlId".to_string(), profile.access_control_id.to_string());
            values.insert("accesserId".to_string(), profile.accesser_id.to_string());
            values.insert("accesseeId".to_string(), profile.accessee_id.to_string());
            values.insert("trustDeviceId".to_string(), profile.trust_device_id.clone());
            values.insert("sessionKey".to_string(), profile.session_key.clone());
            values.insert("bindType".to_string(), profile.bind_type.to_string());
            values.insert("authenticationType".to_string(), profile.authentication_type.to_string());
            values.insert("deviceIdType".to_string(), profile.device_id_type.to_string());
            values.insert("deviceIdHash".to_string(), profile.device_id_hash.clone());
            values.insert("status".to_string(), profile.status.to_string());
            values.insert("validPeriod".to_string(), profile.valid_period.to_string());
            values.insert("lastAuthTime".to_string(), profile.last_auth_time.to_string());
            values.insert("bindLevel".to_string(), profile.bind_level.to_string());
            values.insert("extraData".to_string(), profile.extra_data.clone());
            self.get_rdb()?.insert("access_control", &values).map_err(|_| ProfileError::RdbPutFail)?;
        }
        self.put_acl_check(profile, peer_dev_info_exists)?;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.put_access_control_profile

// unit_id: unit.rust.trust.acl.update_acl_check
// description: 获取现有 ACL 画像，验证 accesserId 和 accesseeId 不可变字段，不匹配则返回 DP_UPDATE_ACL_NOT_ALLOW。
// BEGIN GENERATED BODY unit.rust.trust.acl.update_acl_check
impl TrustProfileManager {
    fn update_acl_check(&self, profile: &crate::AccessControlProfile) -> Result<crate::AccessControlProfile, crate::ProfileError> {
        let id = profile.access_control_id.to_string();
        let sql = "SELECT * FROM access_control WHERE accessControlId = ?";
        let args = [id];
        let rows = self.get_rdb()?.query(sql, &args)?;

        if rows.is_empty() {
            return Err(crate::ProfileError::NotFound);
        }
        if rows.len() > 1 {
            return Err(crate::ProfileError::InternalError);
        }
        let row = &rows[0];

        let existing_accesser_id: i64 = row.get("accesserId")
            .ok_or(crate::ProfileError::RdbQueryFail)?
            .parse()
            .map_err(|_| crate::ProfileError::RdbQueryFail)?;
        let existing_accessee_id: i64 = row.get("accesseeId")
            .ok_or(crate::ProfileError::RdbQueryFail)?
            .parse()
            .map_err(|_| crate::ProfileError::RdbQueryFail)?;

        let new_accesser_id = profile.accesser_id;
        let new_accessee_id = profile.accessee_id;

        if new_accesser_id != existing_accesser_id {
            return Err(crate::ProfileError::DpUpdateNotAllowed);
        }
        if new_accessee_id != existing_accessee_id {
            return Err(crate::ProfileError::DpUpdateNotAllowed);
        }


        let existing = crate::AccessControlProfile {
            access_control_id: row.get("accessControlId")
                .and_then(|v| v.parse().ok())
                .unwrap_or_default(),
            accesser_id: existing_accesser_id,
            accessee_id: existing_accessee_id,
            trust_device_id: row.get("trustDeviceId").cloned().unwrap_or_default(),
            status: row.get("status")
                .and_then(|v| v.parse().ok())
                .unwrap_or_default(),
            extra_data: row.get("extraData").cloned().unwrap_or_default(),
            ..Default::default()
        };

        Ok(existing)
    }
}
// END GENERATED BODY unit.rust.trust.acl.update_acl_check


// unit_id: unit.rust.trust.acl.update_accessee
// description: 如果 accessee 属性发生变化，则更新 accessee 表。
// BEGIN GENERATED BODY unit.rust.trust.acl.update_accessee
impl TrustProfileManager {
    fn update_accessee_profile(&self, _existing: &AccessControlProfile, new: &AccessControlProfile) -> Result<(), ProfileError> {
        // Build correct entry map (same as put_accessee_profile, but without accesseeId)
        let mut values = HashMap::new();
        values.insert("userId".to_string(), new.accessee_user_id.to_string());
        values.insert("bundleName".to_string(), new.accessee_bundle_name.clone());
        values.insert("accountId".to_string(), new.accessee_account_id.clone());
        values.insert("tokenId".to_string(), new.accessee_token_id.to_string());
        values.insert("deviceId".to_string(), new.accessee_device_id.clone());
        values.insert("deviceName".to_string(), new.accessee_device_name.clone());
        values.insert("serviceName".to_string(), new.accessee_service_name.clone());
        values.insert("credentialId".to_string(), new.accessee_credential_id.to_string());
        values.insert("status".to_string(), new.accessee_status.to_string());
        values.insert("sessionKeyId".to_string(), new.accessee_session_key_id.to_string());
        values.insert("bindLevel".to_string(), new.accessee_bind_level.to_string());
        values.insert("hapSignature".to_string(), new.accessee_hap_signature.clone());

        let id_str = new.accessee_id.to_string();
        self.get_rdb()?.update("accessee", &values, "accesseeId = ?", &[id_str])
            .map_err(|_| ProfileError::RdbUpdateFail)
    }
}
// END GENERATED BODY unit.rust.trust.acl.update_accessee

// unit_id: unit.rust.trust.acl.update_acl_row
// description: 更新 access_control 表中的 ACL 行。
// BEGIN GENERATED BODY unit.rust.trust.acl.update_acl_row
impl TrustProfileManager {
    fn to_entries(profile: &crate::AccessControlProfile) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("accessControlId".to_string(), profile.access_control_id.to_string());
        map.insert("accesserId".to_string(), profile.accesser_id.to_string());
        map.insert("accesseeId".to_string(), profile.accessee_id.to_string());
        map.insert("trustDeviceId".to_string(), profile.trust_device_id.clone());
        map.insert("userId".to_string(), profile.user_id.to_string());
        map.insert("bundleName".to_string(), profile.bundle_name.clone());
        map.insert("bindType".to_string(), profile.bind_type.to_string());
        map.insert("bindTime".to_string(), profile.bind_time.clone());
        map.insert("status".to_string(), profile.status.to_string());
        map.insert("extraData".to_string(), profile.extra_data.clone());
        map.insert("sessionKey".to_string(), profile.session_key.clone());
        map.insert("authenticationType".to_string(), profile.authentication_type.to_string());
        map.insert("deviceIdType".to_string(), profile.device_id_type.to_string());
        map.insert("deviceIdHash".to_string(), profile.device_id_hash.clone());
        map.insert("validPeriod".to_string(), profile.valid_period.to_string());
        map.insert("lastAuthTime".to_string(), profile.last_auth_time.to_string());
        map.insert("bindLevel".to_string(), profile.bind_level.to_string());
        map
    }

    fn update_acl_row(&self, profile: &crate::AccessControlProfile) -> Result<(), crate::ProfileError> {
        let mut values = Self::to_entries(profile);
        values.remove("accessControlId");
        let id = profile.access_control_id.to_string();
        self.get_rdb()?.update(
            "access_control",
            &values,
            "accessControlId = ?",
            &[id],
        ).map_err(|_| crate::ProfileError::RdbUpdateFail)?;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.update_acl_row

// unit_id: unit.rust.trust.acl.update_trust_device
// description: 更新 trust_device 表中的设备画像。
// BEGIN GENERATED BODY unit.rust.trust.acl.update_trust_device
impl TrustProfileManager {
    pub fn update_trust_device_profile(&self, profile: &crate::TrustDeviceProfile) -> Result<(), crate::ProfileError> {

        let values = crate::utils::ProfileUtils::convert_to_trust_device_entries(profile);
        self.get_rdb()?.update(
            "trust_device",
            &values,
            "deviceId = ?",
            &[profile.trust_device_id.clone()],
        ).map_err(|_| crate::ProfileError::RdbUpdateFail)?;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.update_trust_device

// unit_id: unit.rust.trust.acl.notify_check
// description: 根据旧新状态和活跃条目数变化，通知订阅系统信任设备活跃/非活跃状态变化。
// calls: unit.rust.trust.acl.check_device_id_and_user_id_active
// BEGIN GENERATED BODY unit.rust.trust.acl.notify_check
impl TrustProfileManager {
    fn notify_check(&self, old_profile: &AccessControlProfile, new_profile: &AccessControlProfile) -> Result<(), ProfileError> {
        let active_count = self.check_device_id_and_user_id_active(new_profile)?;
        let is_lnn = new_profile.extra_data.contains("\"isLnnAcl\":true");

        if old_profile.status == STATUS_INACTIVE
            && new_profile.status == STATUS_ACTIVE
            && active_count == 1
            && !is_lnn
        {
            let trust_device = self.get_trust_device_profile(&new_profile.trust_device_id)?;
            crate::subscription::SubscribeProfileManager::instance()
                .notify_trust_device_profile_active(&trust_device)?;
        } else if old_profile.status == STATUS_ACTIVE
            && new_profile.status == STATUS_INACTIVE
            && active_count == 0
            && !is_lnn
        {
            let trust_device = self.get_trust_device_profile(&new_profile.trust_device_id)?;
            crate::subscription::SubscribeProfileManager::instance()
                .notify_trust_device_profile_inactive(&trust_device)?;
        }

        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.notify_check

// unit_id: unit.rust.trust.acl.check_device_id_and_user_id_active
// description: 查询 access_control 表中与指定 trustDeviceId 和 userId 相关的活跃条目数。
// BEGIN GENERATED BODY unit.rust.trust.acl.check_device_id_and_user_id_active
impl TrustProfileManager {
    fn check_device_id_and_user_id_active(&self, profile: &AccessControlProfile) -> Result<i32, ProfileError> {
        let peer_device_id = profile.trust_device_id.clone();
        let local_device_id = profile.accessee_device_id.clone();
        let mut peer_user_id = profile.accesser_user_id;
        let mut local_user_id = profile.accessee_user_id;

        if profile.accessee_device_id == profile.trust_device_id {
            peer_user_id = profile.accessee_user_id;
            local_user_id = profile.accesser_user_id;
        }
        let local_device_id_for_check = if profile.accessee_device_id == profile.trust_device_id {
            profile.accesser_peer_device_id.clone()
        } else {
            profile.accessee_device_id.clone()
        };

        let all_acl = self.get_all_acl_include_lnn_acl_inner()?;
        let mut result_count: i32 = 0;
        for acl in all_acl {
            let extra = &acl.extra_data;
            if extra.contains("\"isLnnAcl\":true") {
                continue;
            }
            if acl.trust_device_id != peer_device_id {
                continue;
            }
            if acl.status != STATUS_ACTIVE {
                continue;
            }
            let acl_accesser_device_id = acl.accesser_peer_device_id.clone();
            let acl_accessee_device_id = acl.accessee_device_id.clone();
            let acl_accesser_user_id = acl.accesser_user_id;
            let acl_accessee_user_id = acl.accessee_user_id;

            let forward = local_device_id_for_check == acl_accesser_device_id
                && local_user_id == acl_accesser_user_id
                && peer_device_id == acl_accessee_device_id
                && peer_user_id == acl_accessee_user_id;
            let reverse = peer_device_id == acl_accesser_device_id
                && peer_user_id == acl_accesser_user_id
                && local_device_id_for_check == acl_accessee_device_id
                && local_user_id == acl_accessee_user_id;
            if forward || reverse {
                result_count += 1;
            }
        }
        Ok(result_count)
    }
}
// END GENERATED BODY unit.rust.trust.acl.check_device_id_and_user_id_active

// unit_id: unit.rust.trust.acl.update_access_control_profile
// description: 更新访问控制画像，验证不可变字段，更新 accesser/accessee/ACL 表，若 trust device ID 变化则更新信任设备表，并触发通知。
// calls: unit.rust.trust.acl.update_acl_check, unit.rust.trust.acl.update_accesser, unit.rust.trust.acl.update_accessee, unit.rust.trust.acl.update_acl_row, unit.rust.trust.acl.update_trust_device, unit.rust.trust.acl.notify_check
// requirements_refs: requirements://core/files/src_trustprofilemanager_trust_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.trust.acl.update_access_control_profile
impl TrustProfileManager {
    pub fn update_access_control_profile(&self, profile: &crate::AccessControlProfile) -> Result<(), crate::ProfileError> {
        let _guard = self.acl_mutex.lock().map_err(|_| crate::ProfileError::InternalError)?;
        let existing = self.update_acl_check(profile)?;
        self.update_accesser_profile(&existing, profile)?;
        self.update_accessee_profile(&existing, profile)?;
        self.update_acl_row(profile)?;
        if existing.trust_device_id != profile.trust_device_id {
            let mut trust_profile = self.get_trust_device_profile(&existing.trust_device_id)?;
            trust_profile.trust_device_id = profile.trust_device_id.clone();
            trust_profile.user_id = profile.user_id;
            self.update_trust_device_profile(&trust_profile)?;
        }
        self.notify_check(&existing, profile)?;
        // Update trust device status using GetResultStatus
        let status = self.get_result_status(&profile.trust_device_id)?;
        let mut trust = self.get_trust_device_profile(&profile.trust_device_id)?;
        trust.status = status;
        self.update_trust_device_profile(&trust)?;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.trust.acl.update_access_control_profile

// unit_id: unit.rust.trust.acl.filter_lnn_acl
// description: 从 profiles 中移除标记为 LNN ACL 的条目。
// BEGIN GENERATED BODY unit.rust.trust.acl.filter_lnn_acl
fn filter_lnn_acl(profiles: &mut Vec<AccessControlProfile>) {
    profiles.retain(|p| {
        let extra = p.extra_data.as_str();
        let target = "\"isLnnAcl\"";
        if let Some(mut pos) = extra.find(target) {
            pos += target.len();
            let rest = &extra[pos..];
            let mut colon_found = false;
            let mut value_start = None;
            for (i, c) in rest.char_indices() {
                if c.is_whitespace() {
                    continue;
                } else if c == ':' && !colon_found {
                    colon_found = true;
                    continue;
                } else if colon_found {
                    value_start = Some(i);
                    break;
                }
            }
            if let Some(start) = value_start {
                let value_str = &rest[start..];
                let value_str = value_str.trim_start();
                return !value_str.starts_with("true");
            }
        }
        true
    });
}
// END GENERATED BODY unit.rust.trust.acl.filter_lnn_acl

// unit_id: unit.rust.trust.acl.get_access_control_profile
// description: 根据参数组合查询访问控制画像，返回过滤 LNN 后的结果。若无匹配，返回 NotFound。
// calls: unit.rust.trust.acl.filter_lnn_acl
// requirements_refs: requirements://core/files/src_trustprofilemanager_trust_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.trust.acl.get_access_control_profile
impl TrustProfileManager {
    pub fn get_access_control_profile(&self, params: &HashMap<String, String>) -> Result<Vec<AccessControlProfile>, ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetAccessControlProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        // lock the ACL mutex to serialize access
        let _lock = self.acl_mutex.lock().map_err(|_| ProfileError::InternalError)?;

        // Helper to parse a string parameter as i32
        fn get_i32_param(params: &HashMap<String, String>, key: &str) -> Option<i32> {
            params.get(key).and_then(|v| v.parse::<i32>().ok())
        }
        // Helper to parse a string parameter as i64
        fn get_i64_param(params: &HashMap<String, String>, key: &str) -> Option<i64> {
            params.get(key).and_then(|v| v.parse::<i64>().ok())
        }
        // Helper to get a string param, returns None if missing or empty
        fn get_str_param<'a>(params: &'a HashMap<String, String>, key: &str) -> Option<&'a str> {
            params.get(key).filter(|s| !s.is_empty()).map(|s| s.as_str())
        }

        // Internal function to convert a set of ACL rows (with joined accesser/accessee data) into AccessControlProfile instances.
        // This queries the accesser and accessee tables for each ACL row and merges the data.
        fn rows_to_profiles(
            rdb: &dyn crate::IRdbAdapter,
            acl_rows: Vec<HashMap<String, String>>,
        ) -> Result<Vec<AccessControlProfile>, ProfileError> {
            let mut profiles = Vec::new();
            for row in &acl_rows {
                let accesser_id_str = row.get("accesserId").ok_or(ProfileError::RdbQueryFail)?;
                let accesser_id: i64 = accesser_id_str.parse().map_err(|_| ProfileError::RdbQueryFail)?;
                let accessee_id_str = row.get("accesseeId").ok_or(ProfileError::RdbQueryFail)?;
                let accessee_id: i64 = accessee_id_str.parse().map_err(|_| ProfileError::RdbQueryFail)?;

                // Query accesser
                let accesser_rows = rdb.query(
                    "SELECT accesserId, userId AS accesserUserId, bundleName AS accesserBundleName, accountId AS accesserAccountId, peerDeviceId, peerUserId, peerAccountId, peerTokenId, hapName, pinExchangeType, deviceName AS accesserDeviceName, serviceName AS accesserServiceName, credentialId AS accesserCredentialId, status AS accesserStatus, sessionKeyId AS accesserSessionKeyId, bindLevel AS accesserBindLevel, hapSignature AS accesserHapSignature FROM accesser WHERE accesserId = ?",
                    &[accesser_id.to_string()],
                )?;
                let accesser_row = accesser_rows.get(0).ok_or(ProfileError::InternalError)?;

                // Query accessee with aliased columns
                let accessee_rows = rdb.query(
                    "SELECT accesseeId, userId AS accesseeUserId, bundleName AS accesseeBundleName, accountId AS accesseeAccountId, tokenId AS accesseeTokenId, deviceId AS accesseeDeviceId, deviceName AS accesseeDeviceName, serviceName AS accesseeServiceName, credentialId AS accesseeCredentialId, status AS accesseeStatus, sessionKeyId AS accesseeSessionKeyId, bindLevel AS accesseeBindLevel, hapSignature AS accesseeHapSignature FROM accessee WHERE accesseeId = ?",
                    &[accessee_id.to_string()],
                )?;
                let accessee_row = accessee_rows.get(0).ok_or(ProfileError::InternalError)?;

                // Merge all fields into one HashMap. Later maps may override earlier ones,
                // but fields should be distinct or identical.
                let mut combined = HashMap::new();
                for (k, v) in row {
                    combined.insert(k.clone(), v.clone());
                }
                for (k, v) in accesser_row {
                    combined.insert(k.clone(), v.clone());
                }
                for (k, v) in accessee_row {
                    combined.insert(k.clone(), v.clone());
                }

                // Convert to AccessControlProfile using ProfileUtils helper
                let profile = crate::ProfileUtils::convert_to_access_control_profile(&combined)
                    .map_err(|_| ProfileError::RdbQueryFail)?;
                profiles.push(profile);
            }
            Ok(profiles)
        }

        // Extract common parameters
        let trust_device_id = get_str_param(params, "TRUST_DEVICE_ID");
        let status = get_i32_param(params, "STATUS");
        let bind_type = get_i32_param(params, "BIND_TYPE");
        let user_id = get_i32_param(params, "USERID");
        let bundle_name = get_str_param(params, "BUNDLENAME");
        let token_id = get_i64_param(params, "TOKENID");
        let account_id = get_str_param(params, "ACCOUNTID");

        // Dispatch based on parameter priority
        let mut profiles: Option<Vec<AccessControlProfile>> = None;

        // 1) TRUST_DEVICE_ID + STATUS (with context)
        if let (Some(tid), Some(st)) = (trust_device_id, status) {
            if let (Some(uid), Some(bn)) = (user_id, bundle_name) {
                // C++ GetAclProfileByUserIdAndBundleName does per-row bindType/bindLevel filtering.
                // First get rows matching trustDeviceId and status, then filter each row.
                let sql = "SELECT * FROM access_control WHERE trustDeviceId = ? AND status = ?";
                let args = vec![tid.to_string(), st.to_string()];
                let rows = self.get_rdb()?.query(sql, &args)?;
                let mut result = Vec::new();
                for acl_row in rows {
                    let bind_type_val: i32 = acl_row.get("bindType").and_then(|v| v.parse().ok()).unwrap_or(0);
                    let bind_level_val: i32 = acl_row.get("bindLevel").and_then(|v| v.parse().ok()).unwrap_or(0);
                    let use_user_id_only = bind_type_val == SAME_ACCOUNT || bind_level_val == USER;
                    let accesser_id_str = acl_row.get("accesserId").ok_or(ProfileError::RdbQueryFail)?;
                    let accessee_id_str = acl_row.get("accesseeId").ok_or(ProfileError::RdbQueryFail)?;
                    let mut found = false;
                    if use_user_id_only {
                        // match by userId only on accesser or accessee
                        if !self.get_rdb()?.query(
                            "SELECT accesserId FROM accesser WHERE accesserId = ? AND userId = ?",
                            &[accesser_id_str.clone(), uid.to_string()],
                        )?.is_empty() {
                            found = true;
                        } else if !self.get_rdb()?.query(
                            "SELECT accesseeId FROM accessee WHERE accesseeId = ? AND userId = ?",
                            &[accessee_id_str.clone(), uid.to_string()],
                        )?.is_empty() {
                            found = true;
                        }
                    } else {
                        // match by userId+bundleName
                        if !self.get_rdb()?.query(
                            "SELECT accesserId FROM accesser WHERE accesserId = ? AND userId = ? AND bundleName = ?",
                            &[accesser_id_str.clone(), uid.to_string(), bn.to_string()],
                        )?.is_empty() {
                            found = true;
                        } else if !self.get_rdb()?.query(
                            "SELECT accesseeId FROM accessee WHERE accesseeId = ? AND userId = ? AND bundleName = ?",
                            &[accessee_id_str.clone(), uid.to_string(), bn.to_string()],
                        )?.is_empty() {
                            found = true;
                        }
                    }
                    if found {
                        let single = vec![acl_row.clone()];
                        let profiles = rows_to_profiles(self.get_rdb()?.as_ref(), single)?;
                        for p in profiles {
                            if p.status == st {
                                result.push(p);
                            }
                        }
                    }
                }
                profiles = Some(result);
            } else if let Some(bn) = bundle_name {
                let sql = "SELECT * FROM access_control WHERE trustDeviceId = ? AND status = ? AND accesserId IN (SELECT accesserId FROM accesser WHERE bundleName = ?)";
                let args = vec![tid.to_string(), st.to_string(), bn.to_string()];
                let rows = self.get_rdb()?.query(sql, &args)?;
                profiles = Some(rows_to_profiles(self.get_rdb()?.as_ref(), rows)?);
            } else if let Some(tk) = token_id {
                let sql = "SELECT * FROM access_control WHERE trustDeviceId = ? AND status = ? AND (accesserId IN (SELECT accesserId FROM accesser WHERE tokenId = ?) OR accesseeId IN (SELECT accesseeId FROM accessee WHERE tokenId = ?))";
                let args = vec![tid.to_string(), st.to_string(), tk.to_string(), tk.to_string()];
                let rows = self.get_rdb()?.query(sql, &args)?;
                profiles = Some(rows_to_profiles(self.get_rdb()?.as_ref(), rows)?);
            }
            // if no sub-context matched, profiles stays None -> continue
        }

        // 2) BIND_TYPE + STATUS
        if profiles.is_none() {
            if let (Some(bt), Some(st)) = (bind_type, status) {
                if let (Some(uid), Some(bn)) = (user_id, bundle_name) {
                    let sql = "SELECT * FROM access_control WHERE bindType = ? AND status = ?";
                    let args = vec![bt.to_string(), st.to_string()];
                    let rows = self.get_rdb()?.query(sql, &args)?;
                    let mut result = Vec::new();
                    for acl_row in rows {
                        let bind_type_val: i32 = acl_row.get("bindType").and_then(|v| v.parse().ok()).unwrap_or(0);
                        let bind_level_val: i32 = acl_row.get("bindLevel").and_then(|v| v.parse().ok()).unwrap_or(0);
                        const SAME_ACCOUNT: i32 = 1; // BindType::SAME_ACCOUNT
                        const USER: i32 = 1; // BindLevel::USER
                        let use_user_id_only = bind_type_val == SAME_ACCOUNT || bind_level_val == USER;
                        let mut found = false;
                        let accesser_id_str = acl_row.get("accesserId").ok_or(ProfileError::RdbQueryFail)?;
                        let accessee_id_str = acl_row.get("accesseeId").ok_or(ProfileError::RdbQueryFail)?;
                        if use_user_id_only {
                            // Use userId only matching on accesser or accessee
                            {
                                let sql2 = "SELECT accesserId FROM accesser WHERE accesserId = ? AND userId = ?";
                                let rows2 = self.get_rdb()?.query(sql2, &[accesser_id_str.clone(), uid.to_string()])?;
                                if !rows2.is_empty() { found = true; }
                            }
                            if !found {
                                let sql2 = "SELECT accesseeId FROM accessee WHERE accesseeId = ? AND userId = ?";
                                let rows2 = self.get_rdb()?.query(sql2, &[accessee_id_str.clone(), uid.to_string()])?;
                                if !rows2.is_empty() { found = true; }
                            }
                        } else {
                            // Use userId+bundleName matching
                            {
                                let sql2 = "SELECT accesserId FROM accesser WHERE accesserId = ? AND userId = ? AND bundleName = ?";
                                let rows2 = self.get_rdb()?.query(sql2, &[accesser_id_str.clone(), uid.to_string(), bn.to_string()])?;
                                if !rows2.is_empty() { found = true; }
                            }
                            if !found {
                                let sql2 = "SELECT accesseeId FROM accessee WHERE accesseeId = ? AND userId = ? AND bundleName = ?";
                                let rows2 = self.get_rdb()?.query(sql2, &[accessee_id_str.clone(), uid.to_string(), bn.to_string()])?;
                                if !rows2.is_empty() { found = true; }
                            }
                        }
                        if found {
                            let single = vec![acl_row.clone()];
                            let profiles = rows_to_profiles(self.get_rdb()?.as_ref(), single)?;
                            for p in profiles {
                                if p.status == st {
                                    result.push(p);
                                }
                            }
                        }
                    }
                    profiles = Some(result);
                } else if let Some(bn) = bundle_name {
                    let sql = "SELECT * FROM access_control WHERE bindType = ? AND status = ? AND accesserId IN (SELECT accesserId FROM accesser WHERE bundleName = ?)";
                    let args = vec![bt.to_string(), st.to_string(), bn.to_string()];
                    let rows = self.get_rdb()?.query(sql, &args)?;
                    profiles = Some(rows_to_profiles(self.get_rdb()?.as_ref(), rows)?);
                }
                // if no sub-context matched, profiles stays None -> continue
            }
        }

        // 3) USERID + ACCOUNTID
        if profiles.is_none() {
            if let (Some(uid), Some(aid)) = (user_id, account_id) {
                let sql = "SELECT * FROM access_control WHERE accesseeId IN (SELECT accesseeId FROM accessee WHERE userId = ? AND accountId = ?) OR accesserId IN (SELECT accesserId FROM accesser WHERE userId = ? AND accountId = ?)";
                let args = vec![uid.to_string(), aid.to_string(), uid.to_string(), aid.to_string()];
                let rows = self.get_rdb()?.query(sql, &args)?;
                profiles = Some(rows_to_profiles(self.get_rdb()?.as_ref(), rows)?);
            }
        }

        // 4) Only USERID
        if profiles.is_none() {
            if let Some(uid) = user_id {
                let sql = "SELECT * FROM access_control WHERE accesserId IN (SELECT accesserId FROM accesser WHERE userId = ?) OR accesseeId IN (SELECT accesseeId FROM accessee WHERE userId = ?)";
                let args = vec![uid.to_string(), uid.to_string()];
                let rows = self.get_rdb()?.query(sql, &args)?;
                profiles = Some(rows_to_profiles(self.get_rdb()?.as_ref(), rows)?);
            }
        }

        // 5) Fallback: build QueryProfile from params
        if profiles.is_none() {
            let acer_did = get_str_param(params, "accesserDeviceId");
            let acee_did = get_str_param(params, "accesseeDeviceId");
            if let (Some(acer_did), Some(acee_did)) = (acer_did, acee_did) {
                let acer_uid = get_i32_param(params, "accesserUserId");
                let acer_aid = get_str_param(params, "accesserAccountId");
                if let (Some(acer_uid), Some(acer_aid)) = (acer_uid, acer_aid) {
                    let acer_tok = get_i64_param(params, "accesserTokenId").unwrap_or(0);
                    let mut q = crate::QueryProfile::default();
                    q.accesser_device_id = acer_did.to_string();
                    q.accesser_user_id = acer_uid;
                    q.accesser_account_id = acer_aid.to_string();
                    q.accesser_token_id = acer_tok;
                    q.accessee_device_id = acee_did.to_string();
                    let acee_uid = get_i32_param(params, "accesseeUserId");
                    let acee_aid = get_str_param(params, "accesseeAccountId");
                    let qt = if let (Some(acee_uid), Some(acee_aid)) = (acee_uid, acee_aid) {
                        q.accessee_user_id = acee_uid;
                        q.accessee_account_id = acee_aid.to_string();
                        q.accessee_token_id = get_i64_param(params, "accesseeTokenId").unwrap_or(0);
                        crate::QueryType::AcerAndAceeTokenId
                    } else {
                        crate::QueryType::AcerTokenId
                    };
                    profiles = Some(self.get_access_control_profile_by_query(qt, &q)?);
                }
                // if accesser details incomplete, profiles stays None -> InvalidParams
            }
            // if no accesser/accessee device IDs, profiles stays None -> InvalidParams
        }

        // If no dispatch handled the request, return InvalidParams
        let mut profiles = profiles.ok_or(ProfileError::InvalidParams)?;

        // Exclude profiles marked as LNN ACL
        filter_lnn_acl(&mut profiles);

        if profiles.is_empty() {
            Err(ProfileError::NotFound)
        } else {
            Ok(profiles)
        }
    }

    fn get_access_control_profile_by_query(&self, query_type: crate::QueryType, query_profile: &crate::QueryProfile) -> Result<Vec<AccessControlProfile>, ProfileError> {
        // Caller holds acl_mutex; we do not lock.
        let mut all = self.get_all_acl_include_lnn_acl_inner()?;
        let mut result = Vec::new();
        for acl in &all {
            if query_type == crate::QueryType::AcerTokenId {
                if self.check_forward_by_acer(query_profile, acl) || self.check_reverse_by_acer(query_profile, acl) {
                    result.push(acl.clone());
                }
            } else if query_type == crate::QueryType::AcerAndAceeTokenId {
                if self.check_forward_by_acer_and_acee(query_profile, acl) || self.check_reverse_by_acer_and_acee(query_profile, acl) {
                    result.push(acl.clone());
                }
            }
        }
        filter_lnn_acl(&mut result);
        if result.is_empty() {
            Err(ProfileError::NotFound)
        } else {
            Ok(result)
        }
    }

    fn check_forward_by_acer(&self, q: &crate::QueryProfile, a: &AccessControlProfile) -> bool {
        if a.accesser_device_id != q.accesser_device_id || a.accessee_device_id != q.accessee_device_id || a.status != STATUS_ACTIVE {
            return false;
        }
        if a.accesser_user_id != q.accesser_user_id && a.accesser_user_id != DEFAULT_USER_ID && a.accesser_user_id != DEFAULT_USER_ID_EXTRA {
            return false;
        }
        if (a.bind_type == 1 && a.accesser_account_id == q.accesser_account_id) || a.bind_level == 1 {
            return true;
        }
        if a.accesser_token_id == q.accesser_token_id {
            return true;
        }
        false
    }

    fn check_reverse_by_acer(&self, q: &crate::QueryProfile, a: &AccessControlProfile) -> bool {
        if a.accesser_device_id != q.accessee_device_id || a.accessee_device_id != q.accesser_device_id || a.status != STATUS_ACTIVE {
            return false;
        }
        if (a.accesser_user_id != q.accessee_user_id && a.accesser_user_id != DEFAULT_USER_ID && a.accesser_user_id != DEFAULT_USER_ID_EXTRA) ||
           (a.accessee_user_id != q.accesser_user_id && a.accessee_user_id != DEFAULT_USER_ID && a.accessee_user_id != DEFAULT_USER_ID_EXTRA) {
            return false;
        }
        if (a.bind_type == 1 && a.accesser_account_id == q.accessee_account_id && a.accessee_account_id == q.accesser_account_id) || a.bind_level == 1 {
            return true;
        }
        if a.accesser_token_id == q.accessee_token_id && a.accessee_token_id == q.accesser_token_id {
            return true;
        }
        false
    }

    fn check_forward_by_acer_and_acee(&self, q: &crate::QueryProfile, a: &AccessControlProfile) -> bool {
        if a.accesser_device_id != q.accesser_device_id || a.accessee_device_id != q.accessee_device_id || a.status != STATUS_ACTIVE {
            return false;
        }
        if (a.accesser_user_id != q.accesser_user_id && a.accesser_user_id != DEFAULT_USER_ID && a.accesser_user_id != DEFAULT_USER_ID_EXTRA) ||
           (a.accessee_user_id != q.accessee_user_id && a.accessee_user_id != DEFAULT_USER_ID && a.accessee_user_id != DEFAULT_USER_ID_EXTRA) {
            return false;
        }
        if (a.bind_type == 1 && a.accesser_account_id == q.accesser_account_id && a.accessee_account_id == q.accessee_account_id) || a.bind_level == 1 {
            return true;
        }
        if a.accesser_token_id == q.accesser_token_id && a.accessee_token_id == q.accessee_token_id {
            return true;
        }
        false
    }

    fn check_reverse_by_acer_and_acee(&self, q: &crate::QueryProfile, a: &AccessControlProfile) -> bool {
        if a.accesser_device_id != q.accessee_device_id || a.accessee_device_id != q.accesser_device_id || a.status != STATUS_ACTIVE {
            return false;
        }
        if (a.accesser_user_id != q.accessee_user_id && a.accesser_user_id != DEFAULT_USER_ID && a.accesser_user_id != DEFAULT_USER_ID_EXTRA) ||
           (a.accessee_user_id != q.accesser_user_id && a.accessee_user_id != DEFAULT_USER_ID && a.accessee_user_id != DEFAULT_USER_ID_EXTRA) {
            return false;
        }
        if (a.bind_type == 1 && a.accesser_account_id == q.accessee_account_id && a.accessee_account_id == q.accesser_account_id) || a.bind_level == 1 {
            return true;
        }
        if a.accesser_token_id == q.accessee_token_id && a.accessee_token_id == q.accesser_token_id {
            return true;
        }
        false
    }
}
// END GENERATED BODY unit.rust.trust.acl.get_access_control_profile

// unit_id: unit.rust.trust.acl.get_all_access_control_profiles
// description: 查询所有访问控制画像（通过联表），过滤 LNN，若无结果返回 NotFound。
// calls: unit.rust.trust.acl.filter_lnn_acl
// requirements_refs: requirements://core/files/src_trustprofilemanager_trust_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.trust.acl.get_all_access_control_profiles
impl TrustProfileManager {
    pub fn get_all_access_control_profile(&self) -> Result<Vec<AccessControlProfile>, ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetAllAccessControlProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        let _lock = self.acl_mutex.lock().map_err(|_| ProfileError::InternalError)?;
        let sql = "SELECT
            ac.accessControlId AS accessControlId,
            ac.trustDeviceId AS trustDeviceId,
            ac.status AS status,
            ac.extraData AS extraData,
            ac.bindType AS bindType,
            ac.bindLevel AS bindLevel,
            ac.bindTime AS bindTime,
            ac.userId AS userId,
            ac.bundleName AS bundleName,
            aer.accesserId AS accesserId,
            aer.userId AS accesserUserId,
            aer.bundleName AS accesserBundleName,
            aer.accountId AS accesserAccountId,
            aer.peerDeviceId AS peerDeviceId,
            aer.peerUserId AS peerUserId,
            aer.peerAccountId AS peerAccountId,
            aer.peerTokenId AS peerTokenId,
            aer.hapName AS hapName,
            aer.pinExchangeType AS pinExchangeType,
            aee.accesseeId AS accesseeId,
            aee.deviceId AS accesseeDeviceId,
            aee.userId AS accesseeUserId,
            aee.accountId AS accesseeAccountId,
            aee.tokenId AS accesseeTokenId
        FROM access_control ac
        JOIN accesser aer ON ac.accesserId = aer.accesserId
        JOIN accessee aee ON ac.accesseeId = aee.accesseeId";
        let rows = self.get_rdb()?.query(sql, &[])?;
        let mut profiles = Vec::new();
        for row in rows {
            let profile = crate::utils::ProfileUtils::entries_to_access_control_profile(&row)?;
            profiles.push(profile);
        }
        filter_lnn_acl(&mut profiles);
        Ok(profiles)
    }
}
// END GENERATED BODY unit.rust.trust.acl.get_all_access_control_profiles

// unit_id: unit.rust.trust.acl.get_all_acl_include_lnn_acl
// description: 查询所有访问控制画像，不过滤 LNN。即使空列表也返回 Ok。
// requirements_refs: requirements://core/files/src_trustprofilemanager_trust_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.trust.acl.get_all_acl_include_lnn_acl
impl TrustProfileManager {
    pub fn get_all_acl_include_lnn_acl(&self) -> Result<Vec<AccessControlProfile>, ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetAllAclIncludeLnnAcl") {
            return Err(ProfileError::PermissionDenied);
        }
        let _lock = self.acl_mutex.lock().map_err(|_| ProfileError::InternalError)?;
        self.get_all_acl_include_lnn_acl_inner()
    }

    fn get_all_acl_include_lnn_acl_inner(&self) -> Result<Vec<AccessControlProfile>, ProfileError> {
        let sql = "SELECT
            ac.accessControlId AS accessControlId,
            ac.trustDeviceId AS trustDeviceId,
            ac.status AS status,
            ac.extraData AS extraData,
            ac.bindType AS bindType,
            ac.bindLevel AS bindLevel,
            ac.bindTime AS bindTime,
            ac.userId AS userId,
            ac.bundleName AS bundleName,
            aer.accesserId AS accesserId,
            aer.userId AS accesserUserId,
            aer.bundleName AS accesserBundleName,
            aer.accountId AS accesserAccountId,
            aer.peerDeviceId AS peerDeviceId,
            aer.peerUserId AS peerUserId,
            aer.peerAccountId AS peerAccountId,
            aer.peerTokenId AS peerTokenId,
            aer.hapName AS hapName,
            aer.pinExchangeType AS pinExchangeType,
            aee.accesseeId AS accesseeId,
            aee.deviceId AS accesseeDeviceId,
            aee.userId AS accesseeUserId,
            aee.accountId AS accesseeAccountId,
            aee.tokenId AS accesseeTokenId
        FROM access_control ac
        JOIN accesser aer ON ac.accesserId = aer.accesserId
        JOIN accessee aee ON ac.accesseeId = aee.accesseeId";
        let rows = self.get_rdb()?.query(sql, &[])?;
        let mut profiles = Vec::new();
        for row in rows {
            let profile = crate::utils::ProfileUtils::entries_to_access_control_profile(&row)?;
            profiles.push(profile);
        }
        Ok(profiles)
    }
}
// END GENERATED BODY unit.rust.trust.acl.get_all_acl_include_lnn_acl

impl TrustProfileManager {
    pub fn delete_access_control_profile(&self, access_control_id: i64) -> Result<(), ProfileError> {

        let _lock = self.acl_mutex.lock().map_err(|_| ProfileError::InternalError)?;
        let rdb = self.get_rdb()?;

        // 1. 查询 ACL 行
        let sql = "SELECT * FROM access_control WHERE accessControlId = ?";
        let args = vec![access_control_id.to_string()];
        let rows = rdb.query(sql, &args)?;
        if rows.is_empty() {
            return Err(ProfileError::NotFound);
        }
        let acl_row = &rows[0];
        let accesser_id: i64 = acl_row.get("accesserId").and_then(|v| v.parse().ok()).ok_or(ProfileError::RdbQueryFail)?;
        let accessee_id: i64 = acl_row.get("accesseeId").and_then(|v| v.parse().ok()).ok_or(ProfileError::RdbQueryFail)?;
        let trust_device_id = acl_row.get("trustDeviceId").cloned().unwrap_or_default();
        let extra_data = acl_row.get("extraData").cloned().unwrap_or_default();

        // Build a minimal profile for CheckDeviceIdAndUserIdExists (values unchanged after delete)
        let accesser_rows = rdb.query("SELECT peerDeviceId, userId AS accesserUserId FROM accesser WHERE accesserId = ?", &[accesser_id.to_string()])?;
        let accesser_peer_device_id = accesser_rows.first().and_then(|r| r.get("peerDeviceId").cloned()).unwrap_or_default();
        let accesser_user_id: i32 = accesser_rows.first().and_then(|r| r.get("accesserUserId").and_then(|v| v.parse().ok())).unwrap_or(0);
        let accessee_rows = rdb.query("SELECT deviceId, userId AS accesseeUserId FROM accessee WHERE accesseeId = ?", &[accessee_id.to_string()])?;
        let accessee_device_id = accessee_rows.first().and_then(|r| r.get("deviceId").cloned()).unwrap_or_default();
        let accessee_user_id: i32 = accessee_rows.first().and_then(|r| r.get("accesseeUserId").and_then(|v| v.parse().ok())).unwrap_or(0);

        let profile_for_check = AccessControlProfile {
            accesser_id,
            accessee_id,
            trust_device_id: trust_device_id.clone(),
            accesser_peer_device_id,
            accessee_device_id,
            accesser_user_id,
            accessee_user_id,
            extra_data: extra_data.clone(),
            ..Default::default()
        };

        // 2. 删除 ACL 行 (must happen before notification)
        rdb.delete("access_control", "accessControlId = ?", &[access_control_id.to_string()])?;

        // 3. 清理孤儿 accesser
        let accesser_count_sql = "SELECT COUNT(*) AS cnt FROM access_control WHERE accesserId = ?";
        let accesser_count_rows = rdb.query(accesser_count_sql, &[accesser_id.to_string()])?;
        let accesser_count: i32 = accesser_count_rows.get(0)
            .and_then(|r| r.get("cnt"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if accesser_count == 0 {
            rdb.delete("accesser", "accesserId = ?", &[accesser_id.to_string()])?;
        }

        // 4. 清理孤儿 accessee
        let accessee_count_sql = "SELECT COUNT(*) AS cnt FROM access_control WHERE accesseeId = ?";
        let accessee_count_rows = rdb.query(accessee_count_sql, &[accessee_id.to_string()])?;
        let accessee_count: i32 = accessee_count_rows.get(0)
            .and_then(|r| r.get("cnt"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if accessee_count == 0 {
            rdb.delete("accessee", "accesseeId = ?", &[accessee_id.to_string()])?;
        }

        // 5. DeleteTrustDeviceCheck equivalent (after ACL removal)
        let peer_dev_info_exists = self.check_device_id_and_user_id_exists(&profile_for_check)?;
        let is_lnn = extra_data.contains("\"isLnnAcl\":true");
        if !peer_dev_info_exists && !is_lnn {
            let trust_device = TrustDeviceProfile {
                trust_device_id: trust_device_id.clone(),
                device_id_type: 0,
                device_id_hash: String::new(),
                peer_user_id: -1,
                local_user_id: -1,
                ..Default::default()
            };
            crate::subscription::SubscribeProfileManager::instance()
                .notify_trust_device_profile_delete(&trust_device)
                .map_err(|_| ProfileError::DpNotifyFail)?;
        }

        // 6. 处理信任设备
        let remaining_sql = "SELECT COUNT(*) AS cnt FROM access_control WHERE trustDeviceId = ?";
        let remaining_rows = rdb.query(remaining_sql, &[trust_device_id.clone()])?;
        let remaining_count: i32 = remaining_rows.get(0)
            .and_then(|r| r.get("cnt"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);

        if remaining_count == 0 {
            rdb.delete("trust_device", "deviceId = ?", &[trust_device_id.clone()])?;
        } else {
            let status = self.get_result_status(&trust_device_id)?;
            let mut values = HashMap::new();
            values.insert("status".to_string(), status.to_string());
            rdb.update("trust_device", &values, "deviceId = ?", &[trust_device_id])?;
        }

        Ok(())
    }

    pub fn delete_trust_device_profile(&self, device_id: &str) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DELETE_TRUST_DEVICE_PROFILE") {
            return Err(ProfileError::PermissionDenied);
        }

        let rdb = self.get_rdb()?;
        let count_sql = "SELECT COUNT(*) AS cnt FROM trust_device WHERE deviceId = ?";
        let rows = rdb.query(count_sql, &[device_id.to_string()])?;
        let count: i32 = rows.get(0).and_then(|r| r.get("cnt")).and_then(|v| v.parse().ok()).unwrap_or(0);
        if count == 0 {
            return Err(ProfileError::NotFound);
        }
        rdb.delete("trust_device", "deviceId = ?", &[device_id.to_string()])?;
        Ok(())
    }
}
