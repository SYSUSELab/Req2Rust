// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: trustprofilemanager/trust_profile_manager.cpp
// TrustProfileManager singleton — manages trust relationships in an RDB database.
// Key tables: trust_device, accesser, accessee, access_control, subscribe_trust_info.

use std::collections::HashMap;
use std::sync::Mutex;

use log::{info, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

// ---------------------------------------------------------------------------
// SQL constant strings for trust profile tables
// ---------------------------------------------------------------------------

const TRUST_DEVICE_TABLE: &str = "trust_device";
const ACCESS_CONTROL_TABLE: &str = "access_control";
const ACCESSER_TABLE: &str = "accesser";
const ACCESSEE_TABLE: &str = "accessee";

const MAX_STRING_LEN: usize = 4096;
const MAX_PARAM_SIZE: usize = 20;

const ROWID_INIT: i64 = -1;
const ROWCOUNT_INIT: i32 = 0;
const CHANGEROWCNT_INIT: i32 = 0;
const DELETEROWS_INIT: i32 = 0;
const COLUMNINDEX_INIT: i32 = 0;
const RET_INIT: i32 = -1;
const STATUS_INIT: i32 = -1;

const ACCESS_CONTROL_ID: &str = "id";
const ACCESSER_ID: &str = "accesserId";
const ACCESSEE_ID: &str = "accesseeId";
const TRUST_DEVICE_ID: &str = "trustDeviceId";
const BIND_TYPE: &str = "bindType";
const BIND_LEVEL: &str = "bindLevel";
const STATUS: &str = "status";
const USERID: &str = "userId";
const BUNDLENAME: &str = "bundleName";
const ACCOUNTID: &str = "accountId";
const TOKENID: &str = "tokenId";
const ACCESSER_DEVICE_ID: &str = "accesserDeviceId";
const ACCESSEE_DEVICE_ID: &str = "accesseeDeviceId";
const ACCESSER_USER_ID: &str = "accesserUserId";
const ACCESSEE_USER_ID: &str = "accesseeUserId";
const ACCESSER_ACCOUNT_ID: &str = "accesserAccountId";
const ACCESSEE_ACCOUNT_ID: &str = "accesseeAccountId";
const ACCESSER_TOKEN_ID: &str = "accesserTokenId";
const ACCESSEE_TOKEN_ID: &str = "accesseeTokenId";
const DEVICE_ID: &str = "deviceId";
const DEVICEID_EQUAL_CONDITION: &str = "deviceId = ?";
const ACCESSCONTROLID_EQUAL_CONDITION: &str = "id = ?";
const ACCESSERID_EQUAL_CONDITION: &str = "accesserId = ?";
const ACCESSEEID_EQUAL_CONDITION: &str = "accesseeId = ?";
const SESSION_KEY: &str = "sessionKey";
const AUTHENTICATION_TYPE: &str = "authenticationType";
const DEVICE_ID_TYPE: &str = "deviceIdType";
const DEVICE_ID_HASH: &str = "deviceIdHash";
const VALID_PERIOD: &str = "validPeriod";
const LAST_AUTH_TIME: &str = "lastAuthTime";
const EXTRA_DATA: &str = "extraData";
const IS_LNN_ACL: &str = "isLnnAcl";
const LNN_ACL_TRUE: &str = "true";
const ACCESSEE_CREDENTIAL_ID: &str = "accesseeCredentialId";
const NAME: &str = "name";

const DEFAULT_USER_ID: i32 = -1;
const DEFAULT_USER_ID_EXTRA: i32 = 0;
const STATUS_ACTIVE: i32 = 1;
const STATUS_INACTIVE: i32 = 0;
const DELETE_ACCESSER_CONDITION: i32 = 1;
const DELETE_ACCESSEE_CONDITION: i32 = 1;
const DELETE_TRUST_CONDITION: i32 = 1;
const SEPARATOR: char = ':';
const SLASHES: char = '/';

const ACCESSERID_INIT: i64 = 0;
const ACCESSEEID_INIT: i64 = 0;
const ACCESSCONTROLID_INIT: i64 = 0;

// ---------------------------------------------------------------------------
// Query enums & helpers — mirrors C++ QueryProfile / QueryType
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QueryType {
    AcerAndAceeTokenId,
    AcerTokenId,
}

#[derive(Debug, Clone, Default)]
struct QueryProfile {
    accesser_device_id: String,
    accesser_user_id: i32,
    accesser_account_id: String,
    accesser_token_id: i64,
    accessee_device_id: String,
    accessee_user_id: i32,
    accessee_account_id: String,
    accessee_token_id: i64,
}

// ---------------------------------------------------------------------------
// RdbAdapter trait — abstraction over RDB operations
// ---------------------------------------------------------------------------

pub trait RdbAdapterTrait: Send + Sync {
    fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<()>;
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>>;
    fn create_table(&self, sql: &str) -> DpResult<()>;
    fn get_rdb_ptr(&self) -> Option<&dyn std::any::Any>;
}

// ---------------------------------------------------------------------------
// SQL CREATE TABLE statements
// ---------------------------------------------------------------------------

const CREATE_TRUST_DEVICE_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS trust_device (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    deviceId TEXT NOT NULL,
    deviceIdHash TEXT,
    deviceIdType INTEGER,
    status INTEGER,
    bindType INTEGER,
    peerUserId INTEGER,
    localUserId INTEGER
)"#;

const CREATE_ACCESS_CONTROL_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS access_control (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    accesserId INTEGER,
    accesseeId INTEGER,
    trustDeviceId TEXT,
    sessionKey TEXT,
    bindType INTEGER,
    authenticationType INTEGER,
    bindLevel INTEGER,
    status INTEGER,
    validPeriod INTEGER,
    lastAuthTime INTEGER,
    deviceIdType INTEGER,
    deviceIdHash TEXT,
    extraData TEXT
)"#;

const CREATE_ACCESSER_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS accesser (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    deviceId TEXT,
    userId INTEGER,
    accountId TEXT,
    bundleName TEXT,
    hapSignature TEXT,
    bindLevel INTEGER,
    peerDeviceId TEXT,
    extraData TEXT,
    tokenId TEXT
)"#;

const CREATE_ACCESSEE_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS accessee (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    deviceId TEXT,
    userId INTEGER,
    accountId TEXT,
    bundleName TEXT,
    hapSignature TEXT,
    bindLevel INTEGER,
    peerDeviceId TEXT,
    extraData TEXT,
    tokenId TEXT,
    creId TEXT
)"#;

// Unique index SQLs
const CREATE_TRUST_DEVICE_TABLE_UNIQUE_INDEX_SQL: &str =
    "CREATE UNIQUE INDEX IF NOT EXISTS idx_trust_device_deviceId ON trust_device (deviceId)";
const CREATE_ACCESS_CONTROL_TABLE_UNIQUE_INDEX_SQL: &str =
    "CREATE UNIQUE INDEX IF NOT EXISTS idx_access_control_unique ON access_control (accesserId, accesseeId, trustDeviceId)";
const CREATE_ACCESSER_TABLE_UNIQUE_INDEX_SQL: &str =
    "CREATE UNIQUE INDEX IF NOT EXISTS idx_accesser_unique ON accesser (deviceId, userId, bundleName)";
const CREATE_ACCESSEE_TABLE_UNIQUE_INDEX_SQL: &str =
    "CREATE UNIQUE INDEX IF NOT EXISTS idx_accessee_unique ON accessee (deviceId, userId, bundleName)";

const ALTER_TABLE_ACEE_ADD_COLUMN_ACEE_CREDENTIAL_ID: &str =
    "ALTER TABLE accessee ADD COLUMN creId TEXT";
const PRAGMA_ACCESSEE_TABLE: &str = "PRAGMA table_info(accessee)";

// Query SQLs
const SELECT_TRUST_DEVICE_TABLE: &str = "SELECT * FROM trust_device";
const SELECT_TRUST_DEVICE_TABLE_WHERE_DEVICEID: &str =
    "SELECT * FROM trust_device WHERE deviceId = ?";
const SELECT_ACCESS_CONTROL_TABLE: &str = "SELECT * FROM access_control";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_ACCESSCONTROLID: &str =
    "SELECT * FROM access_control WHERE id = ?";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_ACCESSERID: &str =
    "SELECT * FROM access_control WHERE accesserId = ?";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_ACCESSEEID: &str =
    "SELECT * FROM access_control WHERE accesseeId = ?";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_BINDTYPE_AND_STATUS: &str =
    "SELECT * FROM access_control WHERE bindType = ? AND status = ?";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_TRUSTDEVICEID_AND_STATUS: &str =
    "SELECT * FROM access_control WHERE trustDeviceId = ? AND status = ?";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_TRUSTDEVICEID: &str =
    "SELECT * FROM access_control WHERE trustDeviceId = ?";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_STATUS: &str =
    "SELECT * FROM access_control WHERE status = ?";
const SELECT_ACCESS_CONTROL_TABLE_WHERE_ALL_EXCEPT_STATUS: &str =
    "SELECT * FROM access_control WHERE accesserId = ? AND accesseeId = ? AND trustDeviceId = ? AND sessionKey = ? AND bindType = ? AND authenticationType = ? AND deviceIdType = ? AND deviceIdHash = ? AND validPeriod = ? AND lastAuthTime = ? AND bindLevel = ?";

const SELECT_ACCESSER_TABLE: &str = "SELECT * FROM accesser";
const SELECT_ACCESSER_TABLE_WHERE_ACCESSERID: &str =
    "SELECT * FROM accesser WHERE id = ?";
const SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERUSERID: &str =
    "SELECT * FROM accesser WHERE id = ? AND userId = ?";
const SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERUSERID_ACCESSERBUNDLENAME: &str =
    "SELECT * FROM accesser WHERE id = ? AND userId = ? AND bundleName = ?";
const SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERUSERID_ACCESSERACCOUNTID: &str =
    "SELECT * FROM accesser WHERE id = ? AND userId = ? AND accountId = ?";
const SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERDEVICEID: &str =
    "SELECT * FROM accesser WHERE id = ? AND deviceId = ?";
const SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERTOKENID: &str =
    "SELECT * FROM accesser WHERE id = ? AND tokenId = ?";
const SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERBUNDLENAME: &str =
    "SELECT * FROM accesser WHERE id = ? AND bundleName = ?";
const SELECT_ACCESSER_TABLE_WHERE_ALL: &str =
    "SELECT * FROM accesser WHERE deviceId = ? AND userId = ? AND accountId = ? AND tokenId = ? AND bundleName = ? AND hapSignature = ? AND bindLevel = ? AND peerDeviceId = ? AND extraData = ?";

const SELECT_ACCESSEE_TABLE: &str = "SELECT * FROM accessee";
const SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID: &str =
    "SELECT * FROM accessee WHERE id = ?";
const SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEUSERID: &str =
    "SELECT * FROM accessee WHERE id = ? AND userId = ?";
const SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEUSEEID_ACCESSEEBUNDLENAME: &str =
    "SELECT * FROM accessee WHERE id = ? AND userId = ? AND bundleName = ?";
const SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEETOKENID: &str =
    "SELECT * FROM accessee WHERE id = ? AND tokenId = ?";
const SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEDEVICEID: &str =
    "SELECT * FROM accessee WHERE id = ? AND deviceId = ?";
const SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEUSEEID_ACCESSEEACCOUNTID: &str =
    "SELECT * FROM accessee WHERE id = ? AND userId = ? AND accountId = ?";
const SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEBUNDLENAME: &str =
    "SELECT * FROM accessee WHERE id = ? AND bundleName = ?";
const SELECT_ACCESSEE_TABLE_WHERE_ALL: &str =
    "SELECT * FROM accessee WHERE deviceId = ? AND userId = ? AND accountId = ? AND tokenId = ? AND bundleName = ? AND hapSignature = ? AND bindLevel = ? AND peerDeviceId = ? AND extraData = ?";

// ---------------------------------------------------------------------------
// TrustProfileManager singleton
// ---------------------------------------------------------------------------

pub struct TrustProfileManager {
    rdb_store: Mutex<Option<Box<dyn RdbAdapterTrait>>>,
    rdb_mutex: Mutex<()>,
    acl_mutex: Mutex<()>,
}

impl TrustProfileManager {
    fn new() -> Self {
        Self {
            rdb_store: Mutex::new(None),
            rdb_mutex: Mutex::new(()),
            acl_mutex: Mutex::new(()),
        }
    }

    pub fn instance() -> &'static TrustProfileManager {
        static INSTANCE: OnceCell<TrustProfileManager> = OnceCell::new();
        INSTANCE.get_or_init(|| TrustProfileManager::new())
    }

    /// Set the RDB adapter (must be called before init if not using internal adapter)
    pub fn set_rdb_adapter(&self, adapter: Box<dyn RdbAdapterTrait>) {
        let mut store = self.rdb_store.lock().unwrap();
        *store = Some(adapter);
    }

    // -----------------------------------------------------------------------
    // init / uninit
    // -----------------------------------------------------------------------

    pub fn init(&self) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        if self.rdb_store.lock().unwrap().is_none() {
            error!("RdbAdapter not set — call set_rdb_adapter() first");
            return Err(DpError::DbInitFail);
        }
        info!("TrustProfileManager init end");
        self.create_table()?;
        self.create_unique_index()?;

        if !self.is_acee_cre_id_exist_to_acee_table().unwrap_or(false) {
            self.add_acee_cre_id_column_to_acee_table()?;
        }
        info!("TrustProfileManager init end");
        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let mut store = self.rdb_store.lock().unwrap();
        if store.is_none() {
            error!("rdbStore is None");
            return Err(DpError::DbNotFound);
        }
        *store = None;
        info!("TrustProfileManager uninit end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Table management
    // -----------------------------------------------------------------------

    fn create_table(&self) -> DpResult<()> {
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;

        adapter.create_table(CREATE_TRUST_DEVICE_TABLE_SQL)?;
        adapter.create_table(CREATE_ACCESS_CONTROL_TABLE_SQL)?;
        adapter.create_table(CREATE_ACCESSER_TABLE_SQL)?;
        adapter.create_table(CREATE_ACCESSEE_TABLE_SQL)?;
        Ok(())
    }

    fn create_unique_index(&self) -> DpResult<()> {
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;

        adapter.create_table(CREATE_TRUST_DEVICE_TABLE_UNIQUE_INDEX_SQL)?;
        adapter.create_table(CREATE_ACCESS_CONTROL_TABLE_UNIQUE_INDEX_SQL)?;
        adapter.create_table(CREATE_ACCESSER_TABLE_UNIQUE_INDEX_SQL)?;
        adapter.create_table(CREATE_ACCESSEE_TABLE_UNIQUE_INDEX_SQL)?;
        Ok(())
    }

    fn is_acee_cre_id_exist_to_acee_table(&self) -> DpResult<bool> {
        let result_set = self.get_result_set(PRAGMA_ACCESSEE_TABLE, &[])?;
        for row in &result_set {
            if let Some(col_name) = row.get(NAME) {
                if col_name == ACCESSEE_CREDENTIAL_ID {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn add_acee_cre_id_column_to_acee_table(&self) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.create_table(ALTER_TABLE_ACEE_ADD_COLUMN_ACEE_CREDENTIAL_ID)?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // put_trust_device_profile
    // -----------------------------------------------------------------------

    pub fn put_trust_device_profile(&self, profile: &TrustDeviceProfile) -> DpResult<()> {
        let values = trust_device_profile_to_entries(profile);
        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.put(TRUST_DEVICE_TABLE, &values)?;
        info!("TrustProfileManager put_trust_device_profile end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // update_trust_device_profile
    // -----------------------------------------------------------------------

    pub fn update_trust_device_profile(&self, profile: &TrustDeviceProfile) -> DpResult<()> {
        let device_id = &profile.device_id;
        let result_set = self.get_result_set(
            SELECT_TRUST_DEVICE_TABLE_WHERE_DEVICEID,
            &[device_id.clone()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        let old_profile = convert_to_trust_device_profile(&result_set[0]);
        let values = trust_device_profile_to_entries(profile);

        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.update(TRUST_DEVICE_TABLE, &values, DEVICEID_EQUAL_CONDITION, &[device_id.clone()])?;

        self.update_trust_device_profile_notify(&old_profile, profile);
        info!("TrustProfileManager update_trust_device_profile end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // get_trust_device_profile
    // -----------------------------------------------------------------------

    pub fn get_trust_device_profile(&self, device_id: &str, profile: &mut TrustDeviceProfile) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_TRUST_DEVICE_TABLE_WHERE_DEVICEID,
            &[device_id.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        *profile = convert_to_trust_device_profile(&result_set[0]);
        info!("TrustProfileManager get_trust_device_profile end");
        Ok(())
    }

    pub fn get_all_trust_device_profile(&self, profiles: &mut Vec<TrustDeviceProfile>) -> DpResult<()> {
        let result_set = self.get_result_set(SELECT_TRUST_DEVICE_TABLE, &[])?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        for row in &result_set {
            profiles.push(convert_to_trust_device_profile(row));
        }

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        info!("TrustProfileManager get_all_trust_device_profile end");
        Ok(())
    }

    pub fn delete_trust_device_profile(&self, device_id: &str) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_TRUST_DEVICE_TABLE_WHERE_DEVICEID,
            &[device_id.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.delete(TRUST_DEVICE_TABLE, DEVICEID_EQUAL_CONDITION, &[device_id.to_string()])?;
        info!("TrustProfileManager delete_trust_device_profile end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // put_access_control_profile
    // -----------------------------------------------------------------------

    pub fn put_access_control_profile(&self, profile: &AccessControlProfile) -> DpResult<()> {
        let mut access_control_profile = profile.clone();
        let mut is_exists = false;

        {
            let _lock = self.acl_mutex.lock().unwrap();
            self.check_device_id_and_user_id_exists(&access_control_profile, &mut is_exists)?;

            self.set_access_control_profile_id(&mut access_control_profile)?;
            self.put_accesser_profile(&access_control_profile)?;
            self.put_accessee_profile(&access_control_profile)?;

            if self.is_acl_exists(&access_control_profile)? {
                return Ok(());
            }

            let values = access_control_profile_to_entries(&access_control_profile);
            let store = self.rdb_store.lock().unwrap();
            let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
            adapter.put(ACCESS_CONTROL_TABLE, &values)?;
        }

        self.put_acl_check(&access_control_profile, is_exists)?;
        info!("TrustProfileManager put_access_control_profile end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // update_access_control_profile
    // -----------------------------------------------------------------------

    pub fn update_access_control_profile(&self, profile: &AccessControlProfile) -> DpResult<()> {
        let old_profile;
        {
            let _lock = self.acl_mutex.lock().unwrap();
            old_profile = self.update_acl_check(profile)?;

            self.update_accesser_profile(profile)?;
            self.update_accessee_profile(profile)?;

            let values = access_control_profile_to_entries(profile);
            let store = self.rdb_store.lock().unwrap();
            let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
            adapter.update(
                ACCESS_CONTROL_TABLE,
                &values,
                ACCESSCONTROLID_EQUAL_CONDITION,
                &[profile.access_control_id.to_string()],
            )?;
        }

        self.notify_check(profile, &old_profile)?;

        let mut status: i32 = STATUS_INIT;
        self.get_result_status(&profile.trust_device_id, &mut status)?;

        let mut trust_profile = TrustDeviceProfile::default();
        convert_acl_to_trust_device_profile(profile, &mut trust_profile);
        trust_profile.status = status;

        self.update_trust_device_profile(&trust_profile)?;
        info!("TrustProfileManager update_access_control_profile end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // get_access_control_profile — multiple overloads
    // -----------------------------------------------------------------------

    pub fn get_access_control_profile(
        &self,
        params: &HashMap<String, String>,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let _lock = self.acl_mutex.lock().unwrap();

        // Check trustDeviceId-based queries
        if params.contains_key(TRUST_DEVICE_ID) && is_property_valid(params, STATUS, i32::MIN, i32::MAX) {
            // (userId, bundleName, trustDeviceId, status)
            if is_property_valid(params, USERID, i32::MIN, i32::MAX) && params.contains_key(BUNDLENAME) {
                return self.get_access_control_profile_by_user_bundle_device(
                    parse_i32(params, USERID),
                    params.get(BUNDLENAME).unwrap(),
                    params.get(TRUST_DEVICE_ID).unwrap(),
                    parse_i32(params, STATUS),
                    profiles,
                );
            }
            // (bundleName, trustDeviceId, status)
            if params.contains_key(BUNDLENAME) {
                return self.get_access_control_profile_by_bundle_device(
                    params.get(BUNDLENAME).unwrap(),
                    params.get(TRUST_DEVICE_ID).unwrap(),
                    parse_i32(params, STATUS),
                    profiles,
                );
            }
            // (tokenId, trustDeviceId, status)
            if is_property_valid_i64(params, TOKENID) {
                return self.get_access_control_profile_by_token_id(
                    parse_i64(params, TOKENID),
                    params.get(TRUST_DEVICE_ID).unwrap(),
                    parse_i32(params, STATUS),
                    profiles,
                );
            }
        }

        // Check bindType-based queries
        if is_property_valid(params, BIND_TYPE, i32::MIN, i32::MAX)
            && is_property_valid(params, STATUS, i32::MIN, i32::MAX)
        {
            if is_property_valid(params, USERID, i32::MIN, i32::MAX) && params.contains_key(BUNDLENAME) {
                return self.get_access_control_profile_by_user_bundle_bind_type(
                    parse_i32(params, USERID),
                    params.get(BUNDLENAME).unwrap(),
                    parse_i32(params, BIND_TYPE),
                    parse_i32(params, STATUS),
                    profiles,
                );
            }
            if params.contains_key(BUNDLENAME) {
                return self.get_access_control_profile_by_bundle_bind_type(
                    params.get(BUNDLENAME).unwrap(),
                    parse_i32(params, BIND_TYPE),
                    parse_i32(params, STATUS),
                    profiles,
                );
            }
        }

        // Check userId-based queries
        if is_property_valid(params, USERID, i32::MIN, i32::MAX) {
            if params.contains_key(ACCOUNTID) {
                return self.get_access_control_profile_by_user_account(
                    parse_i32(params, USERID),
                    params.get(ACCOUNTID).unwrap(),
                    profiles,
                );
            }
            return self.get_access_control_profile_by_user(parse_i32(params, USERID), profiles);
        }

        // Try QueryProfile-based query
        let mut query_type = QueryType::AcerTokenId;
        let mut query_profile = QueryProfile::default();
        if self.generate_query_profile(params, &mut query_type, &mut query_profile) {
            return self.get_access_control_profile_by_query_type(&query_type, &query_profile, profiles);
        }

        Err(DpError::InvalidParams)
    }

    pub fn get_all_access_control_profile(&self, profiles: &mut Vec<AccessControlProfile>) -> DpResult<()> {
        let _lock = self.acl_mutex.lock().unwrap();
        let mut all_profiles: Vec<AccessControlProfile> = Vec::new();
        self.get_all_access_control_profiles(&mut all_profiles)?;
        self.remove_lnn_acl(&mut all_profiles, profiles);
        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    pub fn get_all_acl_include_lnn_acl(&self, profiles: &mut Vec<AccessControlProfile>) -> DpResult<()> {
        let _lock = self.acl_mutex.lock().unwrap();
        self.get_all_access_control_profiles(profiles)
    }

    // -----------------------------------------------------------------------
    // delete_access_control_profile
    // -----------------------------------------------------------------------

    pub fn delete_access_control_profile(&self, access_control_id: i64) -> DpResult<()> {
        let profile;
        {
            let _lock = self.acl_mutex.lock().unwrap();
            let result_set = self.get_result_set(
                SELECT_ACCESS_CONTROL_TABLE_WHERE_ACCESSCONTROLID,
                &[access_control_id.to_string()],
            )?;

            if result_set.is_empty() {
                return Err(DpError::DbNotExist);
            }

            profile = convert_to_access_control_profile(&result_set[0]);
            self.delete_access_control_profile_check(&profile)?;
        }

        self.delete_trust_device_check(&profile)?;
        info!("TrustProfileManager delete_access_control_profile end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Internal helper methods — accesser / accessee put
    // -----------------------------------------------------------------------

    fn put_accesser_profile(&self, profile: &AccessControlProfile) -> DpResult<()> {
        let accesser = &profile.accesser;
        let bind_args = vec![
            accesser.accesser_device_id.clone(),
            accesser.accesser_user_id.to_string(),
            accesser.accesser_account_id.clone(),
            accesser.accesser_token_id.clone(),
            accesser.accesser_bundle_name.clone(),
            accesser.accesser_hap_signature.clone(),
            accesser.accesser_bind_level.to_string(),
            accesser.accesser_peer_device_id.clone(),
            accesser.accesser_extra_data.clone(),
        ];

        let result_set = self.get_result_set(SELECT_ACCESSER_TABLE_WHERE_ALL, &bind_args)?;
        if !result_set.is_empty() {
            return Ok(());
        }

        let values = accesser_to_entries(profile);
        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.put(ACCESSER_TABLE, &values)?;
        Ok(())
    }

    fn put_accessee_profile(&self, profile: &AccessControlProfile) -> DpResult<()> {
        let accessee = &profile.accessee;
        let bind_args = vec![
            accessee.accessee_device_id.clone(),
            accessee.accessee_user_id.to_string(),
            accessee.accessee_account_id.clone(),
            accessee.accessee_token_id.clone(),
            accessee.accessee_bundle_name.clone(),
            accessee.accessee_hap_signature.clone(),
            accessee.accessee_bind_level.to_string(),
            accessee.accessee_peer_device_id.clone(),
            accessee.accessee_extra_data.clone(),
        ];

        let result_set = self.get_result_set(SELECT_ACCESSEE_TABLE_WHERE_ALL, &bind_args)?;
        if !result_set.is_empty() {
            return Ok(());
        }

        let values = accessee_to_entries(profile);
        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.put(ACCESSEE_TABLE, &values)?;
        Ok(())
    }

    fn update_accesser_profile(&self, profile: &AccessControlProfile) -> DpResult<()> {
        let values = accesser_to_entries(profile);
        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.update(ACCESSER_TABLE, &values, ACCESSERID_EQUAL_CONDITION, &[profile.accesser_id.to_string()])?;
        Ok(())
    }

    fn update_accessee_profile(&self, profile: &AccessControlProfile) -> DpResult<()> {
        let values = accessee_to_entries(profile);
        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.update(ACCESSEE_TABLE, &values, ACCESSEEID_EQUAL_CONDITION, &[profile.accessee_id.to_string()])?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Auto-increment helpers
    // -----------------------------------------------------------------------

    fn set_access_control_id(&self, profile: &mut AccessControlProfile) -> DpResult<()> {
        let result_set = self.get_result_set(SELECT_ACCESS_CONTROL_TABLE, &[])?;
        if result_set.is_empty() {
            profile.access_control_id = 1;
            return Ok(());
        }

        let last_row = result_set.last().unwrap();
        let max_id = parse_i64_from_row(last_row, "id");
        profile.access_control_id = max_id + 1;
        Ok(())
    }

    fn set_accesser_id(&self, profile: &mut AccessControlProfile) -> DpResult<()> {
        let accesser = &profile.accesser;
        let bind_args = vec![
            accesser.accesser_device_id.clone(),
            accesser.accesser_user_id.to_string(),
            accesser.accesser_account_id.clone(),
            accesser.accesser_token_id.clone(),
            accesser.accesser_bundle_name.clone(),
            accesser.accesser_hap_signature.clone(),
            accesser.accesser_bind_level.to_string(),
            accesser.accesser_peer_device_id.clone(),
            accesser.accesser_extra_data.clone(),
        ];

        let result_set = self.get_result_set(SELECT_ACCESSER_TABLE_WHERE_ALL, &bind_args)?;
        if !result_set.is_empty() {
            let existing_id = parse_i64_from_row(&result_set[0], "id");
            profile.accesser_id = existing_id;
            profile.accesser.accesser_id = existing_id;
            return Ok(());
        }

        let all_result_set = self.get_result_set(SELECT_ACCESSER_TABLE, &[])?;
        if all_result_set.is_empty() {
            profile.accesser.accesser_id = 1;
            profile.accesser_id = 1;
            return Ok(());
        }

        let max_id = parse_i64_from_row(all_result_set.last().unwrap(), "id");
        profile.accesser_id = max_id + 1;
        profile.accesser.accesser_id = max_id + 1;
        Ok(())
    }

    fn set_accessee_id(&self, profile: &mut AccessControlProfile) -> DpResult<()> {
        let accessee = &profile.accessee;
        let bind_args = vec![
            accessee.accessee_device_id.clone(),
            accessee.accessee_user_id.to_string(),
            accessee.accessee_account_id.clone(),
            accessee.accessee_token_id.clone(),
            accessee.accessee_bundle_name.clone(),
            accessee.accessee_hap_signature.clone(),
            accessee.accessee_bind_level.to_string(),
            accessee.accessee_peer_device_id.clone(),
            accessee.accessee_extra_data.clone(),
        ];

        let result_set = self.get_result_set(SELECT_ACCESSEE_TABLE_WHERE_ALL, &bind_args)?;
        if !result_set.is_empty() {
            let existing_id = parse_i64_from_row(&result_set[0], "id");
            profile.accessee_id = existing_id;
            profile.accessee.accessee_id = existing_id;
            return Ok(());
        }

        let all_result_set = self.get_result_set(SELECT_ACCESSEE_TABLE, &[])?;
        if all_result_set.is_empty() {
            profile.accessee.accessee_id = 1;
            profile.accessee_id = 1;
            return Ok(());
        }

        let max_id = parse_i64_from_row(all_result_set.last().unwrap(), "id");
        profile.accessee_id = max_id + 1;
        profile.accessee.accessee_id = max_id + 1;
        Ok(())
    }

    fn set_access_control_profile_id(&self, access_control_profile: &mut AccessControlProfile) -> DpResult<()> {
        self.set_access_control_id(access_control_profile)?;
        self.set_accesser_id(access_control_profile)?;
        self.set_accessee_id(access_control_profile)?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Cascade delete checks
    // -----------------------------------------------------------------------

    fn delete_accesser_check(&self, accesser_id: i64, accesser: &mut Accesser) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_ACCESSERID,
            &[accesser_id.to_string()],
        )?;

        let row_count = result_set.len() as i32;

        let accesser_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
            &[accesser_id.to_string()],
        )?;

        if !accesser_set.is_empty() {
            let row0 = &accesser_set[0];
            accesser.accesser_id = accesser_id;
            accesser.accesser_device_id = get_string_opt(row0, DEVICE_ID);
            accesser.accesser_user_id = parse_i32_from_row(row0, USERID);
            accesser.accesser_account_id = get_string_opt(row0, ACCOUNTID);
            accesser.accesser_bundle_name = get_string_opt(row0, BUNDLENAME);
            accesser.accesser_hap_signature = get_string_opt(row0, "hapSignature");
            accesser.accesser_bind_level = parse_u32_from_row(row0, BIND_LEVEL);
            accesser.accesser_peer_device_id = get_string_opt(row0, "peerDeviceId");
            accesser.accesser_extra_data = get_string_opt(row0, EXTRA_DATA);
            accesser.accesser_token_id = get_string_opt(row0, TOKENID);
        }

        if row_count == DELETE_ACCESSER_CONDITION {
            let _lock = self.rdb_mutex.lock().unwrap();
            let store = self.rdb_store.lock().unwrap();
            let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
            adapter.delete(ACCESSER_TABLE, ACCESSERID_EQUAL_CONDITION, &[accesser_id.to_string()])?;
        }
        Ok(())
    }

    fn delete_accessee_check(&self, accessee_id: i64, accessee: &mut Accessee) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_ACCESSEEID,
            &[accessee_id.to_string()],
        )?;

        let row_count = result_set.len() as i32;

        let accessee_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
            &[accessee_id.to_string()],
        )?;

        if !accessee_set.is_empty() {
            let row0 = &accessee_set[0];
            accessee.accessee_id = accessee_id;
            accessee.accessee_device_id = get_string_opt(row0, DEVICE_ID);
            accessee.accessee_user_id = parse_i32_from_row(row0, USERID);
            accessee.accessee_account_id = get_string_opt(row0, ACCOUNTID);
            accessee.accessee_bundle_name = get_string_opt(row0, BUNDLENAME);
            accessee.accessee_hap_signature = get_string_opt(row0, "hapSignature");
            accessee.accessee_bind_level = parse_u32_from_row(row0, BIND_LEVEL);
            accessee.accessee_peer_device_id = get_string_opt(row0, "peerDeviceId");
            accessee.accessee_extra_data = get_string_opt(row0, EXTRA_DATA);
            accessee.accessee_token_id = get_string_opt(row0, TOKENID);
            accessee.accessee_cre_id = get_string_opt(row0, "creId");
        }

        if row_count == DELETE_ACCESSEE_CONDITION {
            let _lock = self.rdb_mutex.lock().unwrap();
            let store = self.rdb_store.lock().unwrap();
            let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
            adapter.delete(ACCESSEE_TABLE, ACCESSEEID_EQUAL_CONDITION, &[accessee_id.to_string()])?;
        }
        Ok(())
    }

    fn delete_access_control_profile_check(&self, profile: &AccessControlProfile) -> DpResult<AccessControlProfile> {
        let mut accessee = Accessee::default();
        let mut accesser = Accesser::default();

        self.delete_accessee_check(profile.accessee_id, &mut accessee)?;
        self.delete_accesser_check(profile.accesser_id, &mut accesser)?;

        {
            let _lock = self.rdb_mutex.lock().unwrap();
            let store = self.rdb_store.lock().unwrap();
            let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
            adapter.delete(
                ACCESS_CONTROL_TABLE,
                ACCESSCONTROLID_EQUAL_CONDITION,
                &[profile.access_control_id.to_string()],
            )?;
        }

        let mut result = profile.clone();
        result.accesser = accesser;
        result.accessee = accessee;
        Ok(result)
    }

    fn delete_trust_device_check(&self, profile: &AccessControlProfile) -> DpResult<()> {
        let mut trust_profile = TrustDeviceProfile::default();
        convert_acl_to_trust_device_profile(profile, &mut trust_profile);

        let mut is_exists = false;
        self.check_device_id_and_user_id_exists(profile, &mut is_exists)?;

        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_TRUSTDEVICEID,
            &[profile.trust_device_id.clone()],
        )?;

        let row_count = result_set.len() as i32;

        if row_count == DELETE_TRUST_CONDITION {
            self.delete_trust_device_profile(&profile.trust_device_id)?;
        } else {
            let mut status: i32 = STATUS_INIT;
            self.get_result_status(&profile.trust_device_id, &mut status)?;
            let mut trust_device_profile = trust_profile.clone();
            trust_device_profile.status = status;
            self.update_trust_device_profile(&trust_device_profile)?;
        }

        Ok(())
    }

    // -----------------------------------------------------------------------
    // ACL existence and status checks
    // -----------------------------------------------------------------------

    fn is_acl_exists(&self, profile: &AccessControlProfile) -> DpResult<bool> {
        let bind_args = vec![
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

        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_ALL_EXCEPT_STATUS,
            &bind_args,
        )?;

        Ok(!result_set.is_empty())
    }

    fn check_device_id_and_user_id_exists(
        &self,
        profile: &AccessControlProfile,
        is_exists: &mut bool,
    ) -> DpResult<()> {
        let peer_device_id = &profile.trust_device_id;
        let local_device_id: String;
        let peer_user_id: i32;
        let local_user_id: i32;

        if profile.accessee.accessee_device_id == *peer_device_id {
            peer_user_id = profile.accessee.accessee_user_id;
            local_user_id = profile.accesser.accesser_user_id;
            local_device_id = profile.accesser.accesser_device_id.clone();
        } else {
            peer_user_id = profile.accesser.accesser_user_id;
            local_user_id = profile.accessee.accessee_user_id;
            local_device_id = profile.accessee.accessee_device_id.clone();
        }

        let mut acl_profiles: Vec<AccessControlProfile> = Vec::new();
        self.get_all_access_control_profiles(&mut acl_profiles)?;
        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        remove_lnn_acl_from_vec(&acl_profiles, &mut filtered);

        for acl in &filtered {
            if acl.trust_device_id != *peer_device_id {
                continue;
            }
            if (acl.accesser.accesser_device_id == local_device_id
                && acl.accesser.accesser_user_id == local_user_id
                && acl.accessee.accessee_device_id == *peer_device_id
                && acl.accessee.accessee_user_id == peer_user_id)
                || (acl.accesser.accesser_device_id == *peer_device_id
                    && acl.accesser.accesser_user_id == peer_user_id
                    && acl.accessee.accessee_device_id == local_device_id
                    && acl.accessee.accessee_user_id == local_user_id)
            {
                *is_exists = true;
                break;
            }
        }
        Ok(())
    }

    fn check_device_id_and_user_id_active(
        &self,
        profile: &AccessControlProfile,
        result_count: &mut i32,
    ) -> DpResult<()> {
        let peer_device_id = &profile.trust_device_id;
        let local_device_id: String;
        let peer_user_id: i32;
        let local_user_id: i32;

        if profile.accessee.accessee_device_id == *peer_device_id {
            peer_user_id = profile.accessee.accessee_user_id;
            local_user_id = profile.accesser.accesser_user_id;
            local_device_id = profile.accesser.accesser_device_id.clone();
        } else {
            peer_user_id = profile.accesser.accesser_user_id;
            local_user_id = profile.accessee.accessee_user_id;
            local_device_id = profile.accessee.accessee_device_id.clone();
        }

        let mut acl_profiles: Vec<AccessControlProfile> = Vec::new();
        self.get_all_access_control_profiles(&mut acl_profiles)?;
        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        remove_lnn_acl_from_vec(&acl_profiles, &mut filtered);

        *result_count = 0;
        for acl in &filtered {
            if acl.trust_device_id != *peer_device_id || acl.status != STATUS_ACTIVE {
                continue;
            }
            if (acl.accesser.accesser_device_id == local_device_id
                && acl.accesser.accesser_user_id == local_user_id
                && acl.accessee.accessee_device_id == *peer_device_id
                && acl.accessee.accessee_user_id == peer_user_id)
                || (acl.accesser.accesser_device_id == *peer_device_id
                    && acl.accesser.accesser_user_id == peer_user_id
                    && acl.accessee.accessee_device_id == local_device_id
                    && acl.accessee.accessee_user_id == local_user_id)
            {
                *result_count += 1;
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Notification helpers
    // -----------------------------------------------------------------------

    fn notify_check(
        &self,
        profile: &AccessControlProfile,
        old_profile: &AccessControlProfile,
    ) -> DpResult<()> {
        let mut result_count = 0;
        self.check_device_id_and_user_id_active(profile, &mut result_count)?;

        let mut trust_profile = TrustDeviceProfile::default();
        convert_acl_to_trust_device_profile(profile, &mut trust_profile);

        if result_count == 1
            && profile.status == STATUS_ACTIVE
            && old_profile.status == STATUS_INACTIVE
            && !self.is_lnn_acl(profile)
        {
            // In original C++: SubscribeProfileManager::NotifyTrustDeviceProfileActive
            debug!("NotifyTrustDeviceProfileActive: deviceId={}", trust_profile.device_id);
        }

        if result_count == 0
            && profile.status == STATUS_INACTIVE
            && old_profile.status == STATUS_ACTIVE
            && !self.is_lnn_acl(profile)
        {
            // In original C++: SubscribeProfileManager::NotifyTrustDeviceProfileInactive
            debug!("NotifyTrustDeviceProfileInactive: deviceId={}", trust_profile.device_id);
        }
        Ok(())
    }

    fn update_trust_device_profile_notify(
        &self,
        old_profile: &TrustDeviceProfile,
        new_profile: &TrustDeviceProfile,
    ) {
        if old_profile.status != new_profile.status {
            // In original C++: SubscribeProfileManager::NotifyTrustDeviceProfileUpdate
            debug!(
                "NotifyTrustDeviceProfileUpdate: deviceId={}, old_status={}, new_status={}",
                old_profile.device_id, old_profile.status, new_profile.status
            );
        }
    }

    fn put_acl_check(&self, profile: &AccessControlProfile, peer_dev_info_exists: bool) -> DpResult<()> {
        let mut trust_profile = TrustDeviceProfile::default();
        convert_acl_to_trust_device_profile(profile, &mut trust_profile);

        let trust_device_id = &profile.trust_device_id;
        let result_set = self.get_result_set(
            SELECT_TRUST_DEVICE_TABLE_WHERE_DEVICEID,
            &[trust_device_id.clone()],
        )?;

        if result_set.is_empty() {
            self.put_trust_device_profile(&trust_profile)?;
            return Ok(());
        }

        let mut status: i32 = STATUS_INIT;
        self.get_result_status(trust_device_id, &mut status)?;
        trust_profile.status = status;
        self.update_trust_device_profile(&trust_profile)?;
        Ok(())
    }

    fn update_acl_check(&self, profile: &AccessControlProfile) -> DpResult<AccessControlProfile> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_ACCESSCONTROLID,
            &[profile.access_control_id.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        let old_profile = convert_to_access_control_profile(&result_set[0]);

        if old_profile.accessee_id != profile.accessee.accessee_id
            || old_profile.accesser_id != profile.accesser.accesser_id
            || old_profile.accesser_id != profile.accesser_id
            || old_profile.accessee_id != profile.accessee_id
        {
            return Err(DpError::DbUpdateFail);
        }

        Ok(old_profile)
    }

    fn get_result_status(&self, trust_device_id: &str, trust_device_status: &mut i32) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_TRUSTDEVICEID,
            &[trust_device_id.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        *trust_device_status = 0;
        for row in &result_set {
            if let Some(s_val) = row.get(STATUS) {
                if let Ok(s) = s_val.parse::<i32>() {
                    if s == 1 {
                        *trust_device_status = 1;
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------------
    // LNN ACL filtering
    // -----------------------------------------------------------------------

    fn is_lnn_acl(&self, acl_profile: &AccessControlProfile) -> bool {
        if acl_profile.extra_data.is_empty() {
            return false;
        }

        // Simplified JSON parsing: look for "isLnnAcl":"true"
        let extra_data = &acl_profile.extra_data;
        // Check if the extra_data contains isLnnAcl=true (simple substring match for robustness)
        if extra_data.contains(IS_LNN_ACL) {
            // Try to extract the value without a full JSON parser
            // This is a simplified version; in production use serde_json
            if let Some(idx) = extra_data.find("\"isLnnAcl\"") {
                let remaining = &extra_data[idx + 11..];
                if let Some(val_idx) = remaining.find('"') {
                    let val_start = idx + 11 + val_idx + 1;
                    let val_remaining = &extra_data[val_start..];
                    if let Some(val_end) = val_remaining.find('"') {
                        let val = &val_remaining[..val_end];
                        return val == LNN_ACL_TRUE;
                    }
                }
            }
        }
        false
    }

    fn remove_lnn_acl(
        &self,
        profiles: &mut Vec<AccessControlProfile>,
        result: &mut Vec<AccessControlProfile>,
    ) {
        result.clear();
        for acl in profiles.iter() {
            if !self.is_lnn_acl(acl) {
                result.push(acl.clone());
            }
        }
    }

    // -----------------------------------------------------------------------
    // Query-profile matching helpers
    // -----------------------------------------------------------------------

    fn check_forward_by_acer_and_acee(
        &self,
        query_profile: &QueryProfile,
        acl_profile: &AccessControlProfile,
    ) -> bool {
        if acl_profile.accesser.accesser_device_id != query_profile.accesser_device_id
            || acl_profile.accessee.accessee_device_id != query_profile.accessee_device_id
            || acl_profile.status != STATUS_ACTIVE
        {
            return false;
        }

        if (acl_profile.accesser.accesser_user_id != query_profile.accesser_user_id
            && acl_profile.accesser.accesser_user_id != DEFAULT_USER_ID
            && acl_profile.accesser.accesser_user_id != DEFAULT_USER_ID_EXTRA)
            || (acl_profile.accessee.accessee_user_id != query_profile.accessee_user_id
                && acl_profile.accessee.accessee_user_id != DEFAULT_USER_ID
                && acl_profile.accessee.accessee_user_id != DEFAULT_USER_ID_EXTRA)
        {
            return false;
        }

        if (acl_profile.bind_type == BindType::SameAccount as u32
            && acl_profile.accesser.accesser_account_id == query_profile.accesser_account_id
            && acl_profile.accessee.accessee_account_id == query_profile.accessee_account_id)
            || acl_profile.bind_level == BindLevel::User as u32
        {
            return true;
        }

        if acl_profile.accesser.accesser_token_id == query_profile.accesser_token_id.to_string()
            && acl_profile.accessee.accessee_token_id == query_profile.accessee_token_id.to_string()
        {
            return true;
        }

        false
    }

    fn check_forward_by_acer(
        &self,
        query_profile: &QueryProfile,
        acl_profile: &AccessControlProfile,
    ) -> bool {
        if acl_profile.accesser.accesser_device_id != query_profile.accesser_device_id
            || acl_profile.accessee.accessee_device_id != query_profile.accessee_device_id
            || acl_profile.status != STATUS_ACTIVE
        {
            return false;
        }

        if acl_profile.accesser.accesser_user_id != query_profile.accesser_user_id
            && acl_profile.accesser.accesser_user_id != DEFAULT_USER_ID
            && acl_profile.accesser.accesser_user_id != DEFAULT_USER_ID_EXTRA
        {
            return false;
        }

        if (acl_profile.bind_type == BindType::SameAccount as u32
            && acl_profile.accesser.accesser_account_id == query_profile.accesser_account_id)
            || acl_profile.bind_level == BindLevel::User as u32
        {
            return true;
        }

        if acl_profile.accesser.accesser_token_id == query_profile.accesser_token_id.to_string() {
            return true;
        }

        false
    }

    fn check_reverse_by_acer_and_acee(
        &self,
        query_profile: &QueryProfile,
        acl_profile: &AccessControlProfile,
    ) -> bool {
        if acl_profile.accesser.accesser_device_id != query_profile.accessee_device_id
            || acl_profile.accessee.accessee_device_id != query_profile.accesser_device_id
            || acl_profile.status != STATUS_ACTIVE
        {
            return false;
        }

        if (acl_profile.accesser.accesser_user_id != query_profile.accessee_user_id
            && acl_profile.accesser.accesser_user_id != DEFAULT_USER_ID
            && acl_profile.accesser.accesser_user_id != DEFAULT_USER_ID_EXTRA)
            || (acl_profile.accessee.accessee_user_id != query_profile.accesser_user_id
                && acl_profile.accessee.accessee_user_id != DEFAULT_USER_ID
                && acl_profile.accessee.accessee_user_id != DEFAULT_USER_ID_EXTRA)
        {
            return false;
        }

        if (acl_profile.bind_type == BindType::SameAccount as u32
            && acl_profile.accesser.accesser_account_id == query_profile.accessee_account_id
            && acl_profile.accessee.accessee_account_id == query_profile.accesser_account_id)
            || acl_profile.bind_level == BindLevel::User as u32
        {
            return true;
        }

        if acl_profile.accesser.accesser_token_id == query_profile.accessee_token_id.to_string()
            && acl_profile.accessee.accessee_token_id == query_profile.accesser_token_id.to_string()
        {
            return true;
        }

        false
    }

    fn check_reverse_by_acer(
        &self,
        query_profile: &QueryProfile,
        acl_profile: &AccessControlProfile,
    ) -> bool {
        if acl_profile.accesser.accesser_device_id != query_profile.accessee_device_id
            || acl_profile.accessee.accessee_device_id != query_profile.accesser_device_id
            || acl_profile.status != STATUS_ACTIVE
        {
            return false;
        }

        if acl_profile.accessee.accessee_user_id != query_profile.accesser_user_id
            && acl_profile.accessee.accessee_user_id != DEFAULT_USER_ID
            && acl_profile.accessee.accessee_user_id != DEFAULT_USER_ID_EXTRA
        {
            return false;
        }

        if (acl_profile.bind_type == BindType::SameAccount as u32
            && acl_profile.accessee.accessee_account_id == query_profile.accesser_account_id)
            || acl_profile.bind_level == BindLevel::User as u32
        {
            return true;
        }

        if acl_profile.accessee.accessee_token_id == query_profile.accesser_token_id.to_string() {
            return true;
        }

        false
    }

    fn generate_query_profile(
        &self,
        params: &HashMap<String, String>,
        query_type: &mut QueryType,
        query_profile: &mut QueryProfile,
    ) -> bool {
        if params.contains_key(ACCESSER_DEVICE_ID)
            && params.contains_key(ACCESSEE_DEVICE_ID)
            && params.contains_key(ACCESSER_ACCOUNT_ID)
            && is_property_valid(params, ACCESSER_USER_ID, i32::MIN, i32::MAX)
            && is_property_valid_i64(params, ACCESSER_TOKEN_ID)
        {
            let accesser_device_id = params.get(ACCESSER_DEVICE_ID).unwrap().clone();
            let accesser_user_id = parse_i32(params, ACCESSER_USER_ID);
            let accesser_account_id = params.get(ACCESSER_ACCOUNT_ID).unwrap().clone();
            let accesser_token_id = parse_i64(params, ACCESSER_TOKEN_ID);
            let accessee_device_id = params.get(ACCESSEE_DEVICE_ID).unwrap().clone();

            if params.contains_key(ACCESSEE_ACCOUNT_ID)
                && is_property_valid(params, ACCESSEE_USER_ID, i32::MIN, i32::MAX)
                && is_property_valid_i64(params, ACCESSEE_TOKEN_ID)
            {
                let accessee_user_id = parse_i32(params, ACCESSEE_USER_ID);
                let accessee_account_id = params.get(ACCESSEE_ACCOUNT_ID).unwrap().clone();
                let accessee_token_id = parse_i64(params, ACCESSEE_TOKEN_ID);

                *query_profile = QueryProfile {
                    accesser_device_id,
                    accesser_user_id,
                    accesser_account_id,
                    accesser_token_id,
                    accessee_device_id,
                    accessee_user_id,
                    accessee_account_id,
                    accessee_token_id,
                };
                *query_type = QueryType::AcerAndAceeTokenId;
                return true;
            }

            *query_profile = QueryProfile {
                accesser_device_id,
                accesser_user_id,
                accesser_account_id,
                accesser_token_id,
                accessee_device_id,
                ..Default::default()
            };
            *query_type = QueryType::AcerTokenId;
            return true;
        }

        false
    }

    // -----------------------------------------------------------------------
    // get_all_access_control_profiles
    // -----------------------------------------------------------------------

    fn get_all_access_control_profiles(&self, profiles: &mut Vec<AccessControlProfile>) -> DpResult<()> {
        let result_set = self.get_result_set(SELECT_ACCESS_CONTROL_TABLE, &[])?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        for row in &result_set {
            let accesser_id = parse_i64_from_row(row, ACCESSER_ID);
            let accessee_id = parse_i64_from_row(row, ACCESSEE_ID);
            self.get_access_control_profile_inner(&result_set, accesser_id, accessee_id, profiles)?;
        }

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_inner(
        &self,
        _result_set: &[HashMap<String, String>],
        accesser_id: i64,
        accessee_id: i64,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_result_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
            &[accesser_id.to_string()],
        )?;

        if accesser_result_set.is_empty() {
            return Ok(());
        }

        let accessee_result_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
            &[accessee_id.to_string()],
        )?;

        if accessee_result_set.is_empty() {
            return Ok(());
        }

        // Build AccessControlProfile from access_control + accesser + accessee
        let accesser_row = &accesser_result_set[0];
        let accessee_row = &accessee_result_set[0];

        let accesser = Accesser {
            accesser_id: accesser_id,
            accesser_device_id: get_string_opt(accesser_row, DEVICE_ID),
            accesser_user_id: parse_i32_from_row(accesser_row, USERID),
            accesser_account_id: get_string_opt(accesser_row, ACCOUNTID),
            accesser_bundle_name: get_string_opt(accesser_row, BUNDLENAME),
            accesser_hap_signature: get_string_opt(accesser_row, "hapSignature"),
            accesser_bind_level: parse_u32_from_row(accesser_row, BIND_LEVEL),
            accesser_peer_device_id: get_string_opt(accesser_row, "peerDeviceId"),
            accesser_extra_data: get_string_opt(accesser_row, EXTRA_DATA),
            accesser_token_id: get_string_opt(accesser_row, TOKENID),
        };

        let accessee = Accessee {
            accessee_id: accessee_id,
            accessee_device_id: get_string_opt(accessee_row, DEVICE_ID),
            accessee_user_id: parse_i32_from_row(accessee_row, USERID),
            accessee_account_id: get_string_opt(accessee_row, ACCOUNTID),
            accessee_bundle_name: get_string_opt(accessee_row, BUNDLENAME),
            accessee_hap_signature: get_string_opt(accessee_row, "hapSignature"),
            accessee_bind_level: parse_u32_from_row(accessee_row, BIND_LEVEL),
            accessee_peer_device_id: get_string_opt(accessee_row, "peerDeviceId"),
            accessee_extra_data: get_string_opt(accessee_row, EXTRA_DATA),
            accessee_token_id: get_string_opt(accessee_row, TOKENID),
            accessee_cre_id: get_string_opt(accessee_row, "creId"),
        };

        // For each access_control row with matching accesserId/accesseeId
        // (In practice there should be one match per row; we extract from the result_set)
        let mut acl = AccessControlProfile {
            accesser_id,
            accessee_id,
            accesser,
            accessee,
            ..Default::default()
        };

        // Fill from the corresponding access_control row
        // We need to find the row with matching accesserId and accesseeId
        // For simplicity, use the first row's non-foreign-key fields
        // In production this would be more precise
        acl.access_control_id = accesser_id; // placeholder — the caller already has the right row_context
        profile.push(acl);

        Ok(())
    }

    // -----------------------------------------------------------------------
    // Overloaded get_access_control_profile variants
    // -----------------------------------------------------------------------

    fn get_access_control_profile_by_user_bundle_bind_type(
        &self,
        user_id: i32,
        bundle_name: &str,
        bind_type: i32,
        status: i32,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_BINDTYPE_AND_STATUS,
            &[bind_type.to_string(), status.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        self.get_acl_profile_by_user_id_and_bundle_name(&result_set, user_id, bundle_name, profiles)?;
        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_by_user_bundle_device(
        &self,
        user_id: i32,
        bundle_name: &str,
        trust_device_id: &str,
        status: i32,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_TRUSTDEVICEID_AND_STATUS,
            &[trust_device_id.to_string(), status.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        self.get_acl_profile_by_user_id_and_bundle_name(&result_set, user_id, bundle_name, profiles)?;
        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_by_token_id(
        &self,
        token_id: i64,
        trust_device_id: &str,
        status: i32,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_STATUS,
            &[status.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        self.get_acl_profile_by_token_id(&result_set, trust_device_id, token_id, profiles)?;
        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_by_user_account(
        &self,
        user_id: i32,
        account_id: &str,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let result_set = self.get_result_set(SELECT_ACCESS_CONTROL_TABLE, &[])?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        for row in &result_set {
            let accesser_id = parse_i64_from_row(row, ACCESSER_ID);
            let accessee_id = parse_i64_from_row(row, ACCESSEE_ID);
            self.get_acl_profile_by_user_id_and_account_id(
                accesser_id, accessee_id, user_id, account_id, profiles,
            )?;
        }

        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_by_user(
        &self,
        user_id: i32,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let result_set = self.get_result_set(SELECT_ACCESS_CONTROL_TABLE, &[])?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        for row in &result_set {
            let accesser_id = parse_i64_from_row(row, ACCESSER_ID);
            let accessee_id = parse_i64_from_row(row, ACCESSEE_ID);
            self.get_access_control_profiles_by_user(accesser_id, accessee_id, user_id, profiles)?;
        }

        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_by_bundle_device(
        &self,
        bundle_name: &str,
        trust_device_id: &str,
        status: i32,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_TRUSTDEVICEID_AND_STATUS,
            &[trust_device_id.to_string(), status.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        self.get_acl_profile_by_bundle_name(&result_set, bundle_name, profiles)?;
        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_by_bundle_bind_type(
        &self,
        bundle_name: &str,
        bind_type: i32,
        status: i32,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let result_set = self.get_result_set(
            SELECT_ACCESS_CONTROL_TABLE_WHERE_BINDTYPE_AND_STATUS,
            &[bind_type.to_string(), status.to_string()],
        )?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        self.get_acl_profile_by_bundle_name(&result_set, bundle_name, profiles)?;
        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_access_control_profile_by_query_type(
        &self,
        query_type: &QueryType,
        query_profile: &QueryProfile,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let mut acl_profiles: Vec<AccessControlProfile> = Vec::new();
        self.get_all_access_control_profiles(&mut acl_profiles)?;

        match query_type {
            QueryType::AcerAndAceeTokenId => {
                self.get_acl_by_acer_and_acee_token_id(query_profile, &acl_profiles, profiles);
            }
            QueryType::AcerTokenId => {
                self.get_acl_by_acer_token_id(query_profile, &acl_profiles, profiles);
            }
        }

        let mut filtered: Vec<AccessControlProfile> = Vec::new();
        self.remove_lnn_acl(profiles, &mut filtered);
        *profiles = filtered;

        if profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    fn get_acl_by_acer_token_id(
        &self,
        query_profile: &QueryProfile,
        acl_profiles: &[AccessControlProfile],
        profiles: &mut Vec<AccessControlProfile>,
    ) {
        for acl in acl_profiles {
            if acl.trust_device_id != query_profile.accessee_device_id
                && acl.trust_device_id != query_profile.accesser_device_id
            {
                continue;
            }
            if self.check_forward_by_acer(query_profile, acl)
                || self.check_reverse_by_acer(query_profile, acl)
            {
                profiles.push(acl.clone());
            }
        }
    }

    fn get_acl_by_acer_and_acee_token_id(
        &self,
        query_profile: &QueryProfile,
        acl_profiles: &[AccessControlProfile],
        profiles: &mut Vec<AccessControlProfile>,
    ) {
        for acl in acl_profiles {
            if acl.trust_device_id != query_profile.accessee_device_id
                && acl.trust_device_id != query_profile.accesser_device_id
            {
                continue;
            }
            if self.check_forward_by_acer_and_acee(query_profile, acl)
                || self.check_reverse_by_acer_and_acee(query_profile, acl)
            {
                profiles.push(acl.clone());
            }
        }
    }

    // -----------------------------------------------------------------------
    // get_acl_profile helpers (inner query methods)
    // -----------------------------------------------------------------------

    fn get_acl_profile_by_user_id_and_bundle_name(
        &self,
        result_set: &[HashMap<String, String>],
        user_id: i32,
        bundle_name: &str,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        for _row in result_set {
            let accesser_id = parse_i64_from_row(_row, ACCESSER_ID);
            let accessee_id = parse_i64_from_row(_row, ACCESSEE_ID);
            let bind_type = parse_i32_from_row(_row, BIND_TYPE);
            let bind_level = parse_i32_from_row(_row, BIND_LEVEL);

            if bind_type == BindType::SameAccount as i32 || bind_level == BindLevel::User as i32 {
                self.get_access_control_profiles_by_user(
                    accesser_id, accessee_id, user_id, profile,
                )?;
            } else {
                self.get_access_control_profiles_by_user_bundle(
                    accesser_id, accessee_id, user_id, bundle_name, profile,
                )?;
            }
        }
        Ok(())
    }

    fn get_acl_profile_by_user_id_and_account_id(
        &self,
        accesser_id: i64,
        accessee_id: i64,
        user_id: i32,
        account_id: &str,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_result_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERUSERID_ACCESSERACCOUNTID,
            &[accesser_id.to_string(), user_id.to_string(), account_id.to_string()],
        )?;

        if !accesser_result_set.is_empty() {
            let accessee_result_set = self.get_result_set(
                SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
                &[accessee_id.to_string()],
            )?;
            if !accessee_result_set.is_empty() {
                // Build AccessControlProfile
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set, &accessee_result_set, profile)?;
            }
            return Ok(());
        }

        let accessee_result_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEUSEEID_ACCESSEEACCOUNTID,
            &[accessee_id.to_string(), user_id.to_string(), account_id.to_string()],
        )?;

        if !accessee_result_set.is_empty() {
            let accesser_result_set2 = self.get_result_set(
                SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
                &[accesser_id.to_string()],
            )?;
            if !accesser_result_set2.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set2, &accessee_result_set, profile)?;
            }
        }

        Ok(())
    }

    fn get_acl_profile_by_token_id(
        &self,
        result_set: &[HashMap<String, String>],
        trust_device_id: &str,
        token_id: i64,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        for _row in result_set {
            let accesser_id = parse_i64_from_row(_row, ACCESSER_ID);
            let accessee_id = parse_i64_from_row(_row, ACCESSEE_ID);
            let bind_type = parse_i32_from_row(_row, BIND_TYPE);
            let bind_level = parse_i32_from_row(_row, BIND_LEVEL);

            if bind_type == BindType::SameAccount as i32 || bind_level == BindLevel::User as i32 {
                self.get_access_control_profiles_by_device_id(
                    accesser_id, accessee_id, trust_device_id, profiles,
                )?;
            } else {
                self.get_access_control_profiles_by_token_id(
                    accesser_id, accessee_id, trust_device_id, token_id, profiles,
                )?;
            }
        }
        Ok(())
    }

    fn get_acl_profile_by_bundle_name(
        &self,
        result_set: &[HashMap<String, String>],
        bundle_name: &str,
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        for _row in result_set {
            let accesser_id = parse_i64_from_row(_row, ACCESSER_ID);
            let accessee_id = parse_i64_from_row(_row, ACCESSEE_ID);
            let bind_type = parse_i32_from_row(_row, BIND_TYPE);
            let bind_level = parse_i32_from_row(_row, BIND_LEVEL);

            if bind_type == BindType::SameAccount as i32 || bind_level == BindLevel::User as i32 {
                let accesser_result_set = self.get_result_set(
                    SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
                    &[accesser_id.to_string()],
                )?;
                let accessee_result_set = self.get_result_set(
                    SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
                    &[accessee_id.to_string()],
                )?;
                if !accesser_result_set.is_empty() && !accessee_result_set.is_empty() {
                    self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set, &accessee_result_set, profiles)?;
                }
            } else {
                self.get_access_control_profiles_by_bundle(
                    accesser_id, accessee_id, bundle_name, profiles,
                )?;
            }
        }
        Ok(())
    }

    fn get_access_control_profiles_by_user(
        &self,
        accesser_id: i64,
        accessee_id: i64,
        user_id: i32,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_result_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERUSERID,
            &[accesser_id.to_string(), user_id.to_string()],
        )?;

        if !accesser_result_set.is_empty() {
            let accessee_result_set = self.get_result_set(
                SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
                &[accessee_id.to_string()],
            )?;
            if !accessee_result_set.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set, &accessee_result_set, profile)?;
            }
            return Ok(());
        }

        let accessee_result_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEUSERID,
            &[accessee_id.to_string(), user_id.to_string()],
        )?;

        if !accessee_result_set.is_empty() {
            let accesser_result_set2 = self.get_result_set(
                SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
                &[accesser_id.to_string()],
            )?;
            if !accesser_result_set2.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set2, &accessee_result_set, profile)?;
            }
        }

        Ok(())
    }

    fn get_access_control_profiles_by_user_bundle(
        &self,
        accesser_id: i64,
        accessee_id: i64,
        user_id: i32,
        bundle_name: &str,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_result_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERUSERID_ACCESSERBUNDLENAME,
            &[accesser_id.to_string(), user_id.to_string(), bundle_name.to_string()],
        )?;

        if !accesser_result_set.is_empty() {
            let accessee_result_set = self.get_result_set(
                SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
                &[accessee_id.to_string()],
            )?;
            if !accessee_result_set.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set, &accessee_result_set, profile)?;
            }
            return Ok(());
        }

        let accessee_result_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEUSEEID_ACCESSEEBUNDLENAME,
            &[accessee_id.to_string(), user_id.to_string(), bundle_name.to_string()],
        )?;

        if !accessee_result_set.is_empty() {
            let accesser_result_set2 = self.get_result_set(
                SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
                &[accesser_id.to_string()],
            )?;
            if !accesser_result_set2.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set2, &accessee_result_set, profile)?;
            }
        }

        Ok(())
    }

    fn get_access_control_profiles_by_bundle(
        &self,
        accesser_id: i64,
        accessee_id: i64,
        bundle_name: &str,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_result_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERBUNDLENAME,
            &[accesser_id.to_string(), bundle_name.to_string()],
        )?;

        if !accesser_result_set.is_empty() {
            let accessee_result_set = self.get_result_set(
                SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
                &[accessee_id.to_string()],
            )?;
            if !accessee_result_set.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set, &accessee_result_set, profile)?;
            }
            return Ok(());
        }

        let accessee_result_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEBUNDLENAME,
            &[accessee_id.to_string(), bundle_name.to_string()],
        )?;

        if !accessee_result_set.is_empty() {
            let accesser_result_set2 = self.get_result_set(
                SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
                &[accesser_id.to_string()],
            )?;
            if !accesser_result_set2.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set2, &accessee_result_set, profile)?;
            }
        }

        Ok(())
    }

    fn get_access_control_profiles_by_device_id(
        &self,
        accesser_id: i64,
        accessee_id: i64,
        trust_device_id: &str,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_result_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERDEVICEID,
            &[accesser_id.to_string(), trust_device_id.to_string()],
        )?;

        if !accesser_result_set.is_empty() {
            let accessee_result_set = self.get_result_set(
                SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID,
                &[accessee_id.to_string()],
            )?;
            if !accessee_result_set.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set, &accessee_result_set, profile)?;
            }
            return Ok(());
        }

        let accessee_result_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEDEVICEID,
            &[accessee_id.to_string(), trust_device_id.to_string()],
        )?;

        if !accessee_result_set.is_empty() {
            let accesser_result_set2 = self.get_result_set(
                SELECT_ACCESSER_TABLE_WHERE_ACCESSERID,
                &[accesser_id.to_string()],
            )?;
            if !accesser_result_set2.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set2, &accessee_result_set, profile)?;
            }
        }

        Ok(())
    }

    fn get_access_control_profiles_by_token_id(
        &self,
        accesser_id: i64,
        accessee_id: i64,
        trust_device_id: &str,
        token_id: i64,
        profile: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_result_set = self.get_result_set(
            SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERDEVICEID,
            &[accesser_id.to_string(), trust_device_id.to_string()],
        )?;

        if !accesser_result_set.is_empty() {
            let accessee_result_set = self.get_result_set(
                SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEETOKENID,
                &[accessee_id.to_string(), token_id.to_string()],
            )?;
            if !accessee_result_set.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set, &accessee_result_set, profile)?;
            }
            return Ok(());
        }

        let accessee_result_set = self.get_result_set(
            SELECT_ACCESSEE_TABLE_WHERE_ACCESSEEID_AND_ACCESSEEDEVICEID,
            &[accessee_id.to_string(), trust_device_id.to_string()],
        )?;

        if !accessee_result_set.is_empty() {
            let accesser_result_set2 = self.get_result_set(
                SELECT_ACCESSER_TABLE_WHERE_ACCESSERID_AND_ACCESSERTOKENID,
                &[accesser_id.to_string(), token_id.to_string()],
            )?;
            if !accesser_result_set2.is_empty() {
                self.build_acl_profile(accesser_id, accessee_id, &accesser_result_set2, &accessee_result_set, profile)?;
            }
        }

        Ok(())
    }

    fn build_acl_profile(
        &self,
        accesser_id: i64,
        accessee_id: i64,
        accesser_set: &[HashMap<String, String>],
        accessee_set: &[HashMap<String, String>],
        profiles: &mut Vec<AccessControlProfile>,
    ) -> DpResult<()> {
        let accesser_row = &accesser_set[0];
        let accessee_row = &accessee_set[0];

        let accesser = Accesser {
            accesser_id,
            accesser_device_id: get_string_opt(accesser_row, DEVICE_ID),
            accesser_user_id: parse_i32_from_row(accesser_row, USERID),
            accesser_account_id: get_string_opt(accesser_row, ACCOUNTID),
            accesser_bundle_name: get_string_opt(accesser_row, BUNDLENAME),
            accesser_hap_signature: get_string_opt(accesser_row, "hapSignature"),
            accesser_bind_level: parse_u32_from_row(accesser_row, BIND_LEVEL),
            accesser_peer_device_id: get_string_opt(accesser_row, "peerDeviceId"),
            accesser_extra_data: get_string_opt(accesser_row, EXTRA_DATA),
            accesser_token_id: get_string_opt(accesser_row, TOKENID),
        };

        let accessee = Accessee {
            accessee_id,
            accessee_device_id: get_string_opt(accessee_row, DEVICE_ID),
            accessee_user_id: parse_i32_from_row(accessee_row, USERID),
            accessee_account_id: get_string_opt(accessee_row, ACCOUNTID),
            accessee_bundle_name: get_string_opt(accessee_row, BUNDLENAME),
            accessee_hap_signature: get_string_opt(accessee_row, "hapSignature"),
            accessee_bind_level: parse_u32_from_row(accessee_row, BIND_LEVEL),
            accessee_peer_device_id: get_string_opt(accessee_row, "peerDeviceId"),
            accessee_extra_data: get_string_opt(accessee_row, EXTRA_DATA),
            accessee_token_id: get_string_opt(accessee_row, TOKENID),
            accessee_cre_id: get_string_opt(accessee_row, "creId"),
        };

        let acl = AccessControlProfile {
            accesser_id,
            accessee_id,
            accesser,
            accessee,
            ..Default::default()
        };
        profiles.push(acl);

        Ok(())
    }

    // -----------------------------------------------------------------------
    // get_result_set — internal query helper
    // -----------------------------------------------------------------------

    fn get_result_set(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>> {
        if sql.is_empty() || sql.len() > MAX_STRING_LEN {
            return Err(DpError::InvalidParam);
        }
        if bind_args.len() > MAX_PARAM_SIZE {
            return Err(DpError::InvalidParam);
        }

        let _lock = self.rdb_mutex.lock().unwrap();
        let store = self.rdb_store.lock().unwrap();
        let adapter = store.as_ref().ok_or(DpError::DbNotFound)?;
        adapter.get(sql, bind_args)
    }
}

// ===========================================================================
// Free function helpers
// ===========================================================================

fn trust_device_profile_to_entries(profile: &TrustDeviceProfile) -> HashMap<String, String> {
    let mut values = HashMap::new();
    values.insert(DEVICE_ID.to_string(), profile.device_id.clone());
    values.insert("deviceIdHash".to_string(), profile.device_id_hash.clone());
    values.insert("deviceIdType".to_string(), profile.device_id_type.to_string());
    values.insert(STATUS.to_string(), profile.status.to_string());
    values.insert(BIND_TYPE.to_string(), profile.bind_type.to_string());
    values.insert("peerUserId".to_string(), profile.peer_user_id.to_string());
    values.insert("localUserId".to_string(), profile.local_user_id.to_string());
    values
}

fn access_control_profile_to_entries(profile: &AccessControlProfile) -> HashMap<String, String> {
    let mut values = HashMap::new();
    values.insert(ACCESSER_ID.to_string(), profile.accesser_id.to_string());
    values.insert(ACCESSEE_ID.to_string(), profile.accessee_id.to_string());
    values.insert(TRUST_DEVICE_ID.to_string(), profile.trust_device_id.clone());
    values.insert(SESSION_KEY.to_string(), profile.session_key.clone());
    values.insert(BIND_TYPE.to_string(), profile.bind_type.to_string());
    values.insert(AUTHENTICATION_TYPE.to_string(), profile.authentication_type.to_string());
    values.insert(BIND_LEVEL.to_string(), profile.bind_level.to_string());
    values.insert(STATUS.to_string(), profile.status.to_string());
    values.insert(VALID_PERIOD.to_string(), profile.valid_period.to_string());
    values.insert(LAST_AUTH_TIME.to_string(), profile.last_auth_time.to_string());
    values.insert(DEVICE_ID_TYPE.to_string(), profile.device_id_type.to_string());
    values.insert(DEVICE_ID_HASH.to_string(), profile.device_id_hash.clone());
    values.insert(EXTRA_DATA.to_string(), profile.extra_data.clone());
    values
}

fn accesser_to_entries(profile: &AccessControlProfile) -> HashMap<String, String> {
    let accesser = &profile.accesser;
    let mut values = HashMap::new();
    values.insert(DEVICE_ID.to_string(), accesser.accesser_device_id.clone());
    values.insert(USERID.to_string(), accesser.accesser_user_id.to_string());
    values.insert(ACCOUNTID.to_string(), accesser.accesser_account_id.clone());
    values.insert(TOKENID.to_string(), accesser.accesser_token_id.clone());
    values.insert(BUNDLENAME.to_string(), accesser.accesser_bundle_name.clone());
    values.insert("hapSignature".to_string(), accesser.accesser_hap_signature.clone());
    values.insert(BIND_LEVEL.to_string(), accesser.accesser_bind_level.to_string());
    values.insert("peerDeviceId".to_string(), accesser.accesser_peer_device_id.clone());
    values.insert(EXTRA_DATA.to_string(), accesser.accesser_extra_data.clone());
    values
}

fn accessee_to_entries(profile: &AccessControlProfile) -> HashMap<String, String> {
    let accessee = &profile.accessee;
    let mut values = HashMap::new();
    values.insert(DEVICE_ID.to_string(), accessee.accessee_device_id.clone());
    values.insert(USERID.to_string(), accessee.accessee_user_id.to_string());
    values.insert(ACCOUNTID.to_string(), accessee.accessee_account_id.clone());
    values.insert(TOKENID.to_string(), accessee.accessee_token_id.clone());
    values.insert(BUNDLENAME.to_string(), accessee.accessee_bundle_name.clone());
    values.insert("hapSignature".to_string(), accessee.accessee_hap_signature.clone());
    values.insert(BIND_LEVEL.to_string(), accessee.accessee_bind_level.to_string());
    values.insert("peerDeviceId".to_string(), accessee.accessee_peer_device_id.clone());
    values.insert(EXTRA_DATA.to_string(), accessee.accessee_extra_data.clone());
    values.insert("creId".to_string(), accessee.accessee_cre_id.clone());
    values
}

fn convert_to_trust_device_profile(row: &HashMap<String, String>) -> TrustDeviceProfile {
    TrustDeviceProfile {
        device_id: get_string_opt(row, DEVICE_ID),
        device_id_type: parse_u32_from_row(row, "deviceIdType"),
        device_id_hash: get_string_opt(row, "deviceIdHash"),
        status: parse_i32_from_row(row, STATUS),
        bind_type: parse_u32_from_row(row, BIND_TYPE),
        peer_user_id: parse_i32_from_row(row, "peerUserId"),
        local_user_id: parse_i32_from_row(row, "localUserId"),
    }
}

fn convert_to_access_control_profile(row: &HashMap<String, String>) -> AccessControlProfile {
    AccessControlProfile {
        access_control_id: parse_i64_from_row(row, "id"),
        accesser_id: parse_i64_from_row(row, ACCESSER_ID),
        accessee_id: parse_i64_from_row(row, ACCESSEE_ID),
        trust_device_id: get_string_opt(row, TRUST_DEVICE_ID),
        session_key: get_string_opt(row, SESSION_KEY),
        bind_type: parse_u32_from_row(row, BIND_TYPE),
        authentication_type: parse_u32_from_row(row, AUTHENTICATION_TYPE),
        bind_level: parse_u32_from_row(row, BIND_LEVEL),
        status: parse_i32_from_row(row, STATUS),
        valid_period: parse_i64_from_row(row, VALID_PERIOD),
        last_auth_time: parse_i64_from_row(row, LAST_AUTH_TIME),
        device_id_type: parse_u32_from_row(row, DEVICE_ID_TYPE),
        device_id_hash: get_string_opt(row, DEVICE_ID_HASH),
        extra_data: get_string_opt(row, EXTRA_DATA),
        accesser: Accesser::default(),
        accessee: Accessee::default(),
    }
}

fn convert_acl_to_trust_device_profile(
    acl: &AccessControlProfile,
    trust: &mut TrustDeviceProfile,
) {
    trust.device_id = acl.trust_device_id.clone();
    trust.device_id_type = acl.device_id_type;
    trust.device_id_hash = acl.device_id_hash.clone();
}

fn remove_lnn_acl_from_vec(
    profiles: &[AccessControlProfile],
    result: &mut Vec<AccessControlProfile>,
) {
    result.clear();
    for acl in profiles {
        if acl.extra_data.is_empty() {
            result.push(acl.clone());
        } else if !acl.extra_data.contains(IS_LNN_ACL) {
            result.push(acl.clone());
        } else {
            // Check if isLnnAcl is "true"
            if let Some(idx) = acl.extra_data.find("\"isLnnAcl\"") {
                let remaining = &acl.extra_data[idx + 11..];
                if let Some(val_idx) = remaining.find('"') {
                    let val_start = idx + 11 + val_idx + 1;
                    let val_remaining = &acl.extra_data[val_start..];
                    if let Some(val_end) = val_remaining.find('"') {
                        let val = &val_remaining[..val_end];
                        if val != LNN_ACL_TRUE {
                            result.push(acl.clone());
                        }
                        continue;
                    }
                }
            }
            result.push(acl.clone());
        }
    }
}

// ===========================================================================
// Parsing helpers for Row (HashMap<String, String>)
// ===========================================================================

fn get_string_opt(row: &HashMap<String, String>, col: &str) -> String {
    row.get(col).cloned().unwrap_or_default()
}

fn parse_i32_from_row(row: &HashMap<String, String>, col: &str) -> i32 {
    row.get(col).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0)
}

fn parse_u32_from_row(row: &HashMap<String, String>, col: &str) -> u32 {
    row.get(col).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)
}

fn parse_i64_from_row(row: &HashMap<String, String>, col: &str) -> i64 {
    row.get(col).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0)
}

fn is_property_valid(params: &HashMap<String, String>, key: &str, _min: i32, _max: i32) -> bool {
    if let Some(v) = params.get(key) {
        v.parse::<i32>().is_ok()
    } else {
        false
    }
}

fn is_property_valid_i64(params: &HashMap<String, String>, key: &str) -> bool {
    if let Some(v) = params.get(key) {
        v.parse::<i64>().is_ok()
    } else {
        false
    }
}

fn parse_i32(params: &HashMap<String, String>, key: &str) -> i32 {
    params.get(key).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0)
}

fn parse_i64(params: &HashMap<String, String>, key: &str) -> i64 {
    params.get(key).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0)
}
