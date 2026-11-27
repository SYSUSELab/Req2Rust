// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: profiledatamanager/device_profile_dao.cpp
// DeviceProfileDao singleton — DAO for device_profile table.

use std::collections::HashMap;
use std::sync::Mutex;

use log::{info, error};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

/// RdbAdapter trait for profile data DAOs
pub trait ProfileDataRdbAdapter: Send + Sync {
    fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<()>;
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>>;
    fn create_table(&self, sql: &str) -> DpResult<()>;
}

// Constants
const DEVICE_PROFILE_TABLE: &str = "device_profile";
const DEFAULT_USER_ID: i32 = -1;
const AND_LENGTH: i32 = 5;

// SQLs from dp_services_constants
const CREATE_DEVICE_PROFILE_TABLE_SQL: &str = r#"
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

const CREATE_DEVICE_PROFILE_TABLE_UNIQUE_INDEX_SQL: &str = r#"
CREATE UNIQUE INDEX IF NOT EXISTS idx_device_profile_deviceId_userId
ON device_profile (deviceId, userId)"#;

const CREATE_DEVICE_PROFILE_WISE_DEVICEID_INDEX_SQL: &str = r#"
CREATE INDEX IF NOT EXISTS idx_device_profile_wiseDeviceId
ON device_profile (wiseDeviceId)"#;

const SELECT_DEVICE_PROFILE_TABLE: &str = "SELECT * FROM device_profile";
const SELECT_DEVICE_PROFILE_TABLE_WHERE_DEVID_USERID: &str =
    "SELECT * FROM device_profile WHERE deviceId = ? AND userId = ?";
const ID_EQUAL_CONDITION: &str = "id = ?";

// Column names
const ID: &str = "id";
const DEVICE_ID: &str = "deviceId";
const DEVICE_MODEL: &str = "model";
const DEV_TYPE: &str = "devType";
const MANU: &str = "manu";
const SN: &str = "sn";
const PRODUCT_ID: &str = "productId";
const PRODUCT_NAME: &str = "productName";
const SUB_PRODUCT_ID: &str = "subProductId";
const HIV: &str = "hiv";
const MAC: &str = "mac";
const FWV: &str = "fwv";
const HWV: &str = "hwv";
const SWV: &str = "swv";
const PROT_TYPE: &str = "protType";
const DEVICE_NAME: &str = "deviceName";
const WISE_USER_ID: &str = "wiseUserId";
const WISE_DEVICE_ID: &str = "wiseDeviceId";
const REGISTER_TIME: &str = "registerTime";
const INTERNAL_MODEL: &str = "internalModel";
const MODIFY_TIME: &str = "modifyTime";
const SHARE_TIME: &str = "shareTime";
const USERID: &str = "userId";
const ACCOUNTID: &str = "accountId";
const BLE_MAC: &str = "bleMac";
const BR_MAC: &str = "brMac";
const SLE_MAC: &str = "sleMac";
const SETUP_TYPE: &str = "setupType";
const MANUFACTURE_NAME: &str = "manufactureName";

/// DeviceProfileDao — manages the device_profile table via ProfileDataRdbAdapter.
pub struct DeviceProfileDao {
    rdb_adapter: Mutex<Option<Box<dyn ProfileDataRdbAdapter>>>,
    rdb_mutex: Mutex<()>,
}

impl DeviceProfileDao {
    fn new() -> Self {
        Self {
            rdb_adapter: Mutex::new(None),
            rdb_mutex: Mutex::new(()),
        }
    }

    pub fn instance() -> &'static DeviceProfileDao {
        static INSTANCE: OnceCell<DeviceProfileDao> = OnceCell::new();
        INSTANCE.get_or_init(|| DeviceProfileDao::new())
    }

    /// Set the RDB adapter
    pub fn set_rdb_adapter(&self, adapter: Box<dyn ProfileDataRdbAdapter>) {
        let mut store = self.rdb_adapter.lock().unwrap();
        *store = Some(adapter);
    }

    fn get_adapter(&self) -> DpResult<std::sync::MutexGuard<'_, Option<Box<dyn ProfileDataRdbAdapter>>>> {
        let guard = self.rdb_adapter.lock().unwrap();
        if guard.is_none() {
            return Err(DpError::DbNotFound);
        }
        Ok(guard)
    }

    // -----------------------------------------------------------------------
    // init / uninit
    // -----------------------------------------------------------------------

    pub fn init(&self) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        if self.rdb_adapter.lock().unwrap().is_none() {
            error!("RdbAdapter not set");
            return Err(DpError::DbInitFail);
        }
        self.create_table()?;
        self.create_index()?;
        info!("DeviceProfileDao init end");
        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let mut adapter = self.rdb_adapter.lock().unwrap();
        *adapter = None;
        info!("DeviceProfileDao uninit end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // put_device_profile
    // -----------------------------------------------------------------------

    pub fn put_device_profile(&self, device_profile: &DeviceProfile) -> DpResult<()> {
        let values = Self::device_profile_to_entries(device_profile);
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().put(DEVICE_PROFILE_TABLE, &values)
    }

    // -----------------------------------------------------------------------
    // get_device_profiles
    // -----------------------------------------------------------------------

    pub fn get_device_profiles(
        &self,
        filter_options: &DeviceProfileFilterOptions,
        device_profiles: &mut Vec<DeviceProfile>,
    ) -> DpResult<()> {
        let (sql, condition) = Self::create_query_sql_and_condition(filter_options);
        let adapter = self.get_adapter()?;
        let result_set = adapter.as_ref().unwrap().get(&sql, &condition)?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        for row in &result_set {
            let profile = Self::convert_to_device_profile(row);
            device_profiles.push(profile);
        }

        if device_profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        info!("DeviceProfileDao get_device_profiles end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // delete_device_profile
    // -----------------------------------------------------------------------

    pub fn delete_device_profile(&self, device_profile: &DeviceProfile) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().delete(
            DEVICE_PROFILE_TABLE,
            ID_EQUAL_CONDITION,
            &[device_profile.id.to_string()],
        )
    }

    // -----------------------------------------------------------------------
    // update_device_profile
    // -----------------------------------------------------------------------

    pub fn update_device_profile(&self, new_profile: &DeviceProfile) -> DpResult<()> {
        let values = Self::device_profile_to_entries(new_profile);
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().update(
            DEVICE_PROFILE_TABLE,
            &values,
            ID_EQUAL_CONDITION,
            &[new_profile.id.to_string()],
        )
    }

    // -----------------------------------------------------------------------
    // create_table / create_index
    // -----------------------------------------------------------------------

    fn create_table(&self) -> DpResult<()> {
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().create_table(CREATE_DEVICE_PROFILE_TABLE_SQL)
    }

    fn create_index(&self) -> DpResult<()> {
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().create_table(CREATE_DEVICE_PROFILE_TABLE_UNIQUE_INDEX_SQL)?;
        adapter.as_ref().unwrap().create_table(CREATE_DEVICE_PROFILE_WISE_DEVICEID_INDEX_SQL)
    }

    // -----------------------------------------------------------------------
    // device_profile_to_entries
    // -----------------------------------------------------------------------

    fn device_profile_to_entries(profile: &DeviceProfile) -> HashMap<String, String> {
        let mut values = HashMap::new();
        values.insert(DEVICE_ID.to_string(), profile.device_id.clone());
        values.insert(DEVICE_MODEL.to_string(), profile.device_model.clone());
        values.insert(DEV_TYPE.to_string(), profile.dev_type.clone());
        values.insert(MANU.to_string(), profile.manu.clone());
        values.insert(SN.to_string(), profile.sn.clone());
        values.insert(PRODUCT_ID.to_string(), profile.product_id.clone());
        values.insert(PRODUCT_NAME.to_string(), profile.product_name.clone());
        values.insert(SUB_PRODUCT_ID.to_string(), profile.sub_product_id.clone());
        values.insert(HIV.to_string(), profile.hiv.clone());
        values.insert(MAC.to_string(), profile.mac.clone());
        values.insert(FWV.to_string(), profile.fwv.clone());
        values.insert(HWV.to_string(), profile.hwv.clone());
        values.insert(SWV.to_string(), profile.swv.clone());
        values.insert(PROT_TYPE.to_string(), profile.prot_type.to_string());
        values.insert(DEVICE_NAME.to_string(), profile.device_name.clone());
        values.insert(WISE_USER_ID.to_string(), profile.wise_user_id.clone());
        values.insert(WISE_DEVICE_ID.to_string(), profile.wise_device_id.clone());
        values.insert(REGISTER_TIME.to_string(), profile.register_time.clone());
        values.insert(INTERNAL_MODEL.to_string(), profile.internal_model.clone());
        values.insert(MODIFY_TIME.to_string(), profile.modify_time.clone());
        values.insert(SHARE_TIME.to_string(), profile.share_time.clone());
        values.insert(USERID.to_string(), profile.user_id.to_string());
        values.insert(ACCOUNTID.to_string(), profile.account_id.clone());
        values.insert(BLE_MAC.to_string(), profile.ble_mac.clone());
        values.insert(BR_MAC.to_string(), profile.br_mac.clone());
        values.insert(SLE_MAC.to_string(), profile.sle_mac.clone());
        values.insert(SETUP_TYPE.to_string(), profile.setup_type.to_string());
        values
    }

    // -----------------------------------------------------------------------
    // convert_to_device_profile
    // -----------------------------------------------------------------------

    fn convert_to_device_profile(row: &HashMap<String, String>) -> DeviceProfile {
        DeviceProfile {
            id: get_i32(row, ID),
            device_id: get_string(row, DEVICE_ID),
            device_name: get_string(row, DEVICE_NAME),
            manufacture_name: get_string(row, MANUFACTURE_NAME),
            device_model: get_string(row, DEVICE_MODEL),
            storage_capability: 0,
            os_sys_cap: String::new(),
            os_version: String::new(),
            os_api_level: 0,
            os_type: 0,
            is_multi_user: false,
            user_id: get_i32(row, USERID),
            dev_type: get_string(row, DEV_TYPE),
            manu: get_string(row, MANU),
            sn: get_string(row, SN),
            product_id: get_string(row, PRODUCT_ID),
            product_name: get_string(row, PRODUCT_NAME),
            sub_product_id: get_string(row, SUB_PRODUCT_ID),
            hiv: get_string(row, HIV),
            mac: get_string(row, MAC),
            fwv: get_string(row, FWV),
            hwv: get_string(row, HWV),
            swv: get_string(row, SWV),
            prot_type: get_i32(row, PROT_TYPE),
            setup_type: get_i32(row, SETUP_TYPE),
            wise_user_id: get_string(row, WISE_USER_ID),
            wise_device_id: get_string(row, WISE_DEVICE_ID),
            register_time: get_string(row, REGISTER_TIME),
            modify_time: get_string(row, MODIFY_TIME),
            share_time: get_string(row, SHARE_TIME),
            account_id: get_string(row, ACCOUNTID),
            ble_mac: get_string(row, BLE_MAC),
            br_mac: get_string(row, BR_MAC),
            sle_mac: get_string(row, SLE_MAC),
            internal_model: get_string(row, INTERNAL_MODEL),
        }
    }

    // -----------------------------------------------------------------------
    // create_query_sql_and_condition
    // -----------------------------------------------------------------------

    fn create_query_sql_and_condition(
        filter_options: &DeviceProfileFilterOptions,
    ) -> (String, Vec<String>) {
        let mut sql = SELECT_DEVICE_PROFILE_TABLE.to_string();
        let mut condition: Vec<String> = Vec::new();
        let mut has_condition = false;

        if !filter_options.device_profile_ids.is_empty() {
            sql.push_str(" WHERE id IN(");
            for id in &filter_options.device_profile_ids {
                sql.push('?');
                sql.push(',');
                condition.push(id.to_string());
            }
            sql.pop(); // remove trailing comma
            sql.push_str(") AND ");
            has_condition = true;
        }

        if !filter_options.device_ids.is_empty() {
            if !has_condition {
                sql.push_str(" WHERE ");
            }
            sql.push_str("deviceId IN(");
            for did in &filter_options.device_ids {
                sql.push('?');
                sql.push(',');
                condition.push(did.clone());
            }
            sql.pop(); // remove trailing comma
            sql.push_str(") AND ");
            has_condition = true;
        }

        if filter_options.user_id != DEFAULT_USER_ID {
            if !has_condition {
                sql.push_str(" WHERE ");
            }
            sql.push_str("userId = ? AND ");
            condition.push(filter_options.user_id.to_string());
            has_condition = true;
        }

        if !filter_options.account_id.is_empty() {
            if !has_condition {
                sql.push_str(" WHERE ");
            }
            sql.push_str("accountId = ? AND ");
            condition.push(filter_options.account_id.clone());
            has_condition = true;
        }

        if !filter_options.wise_device_ids.is_empty() {
            if !has_condition {
                sql.push_str(" WHERE ");
            }
            sql.push_str("wiseDeviceId IN(");
            for wid in &filter_options.wise_device_ids {
                sql.push('?');
                sql.push(',');
                condition.push(wid.clone());
            }
            sql.pop(); // remove trailing comma
            sql.push_str(") AND ");
            has_condition = true;
        }

        if has_condition {
            // Remove trailing " AND "
            for _ in 0..AND_LENGTH as usize {
                sql.pop();
            }
        }

        (sql, condition)
    }
}

// ===========================================================================
// Helper functions
// ===========================================================================

fn get_string(row: &HashMap<String, String>, col: &str) -> String {
    row.get(col).cloned().unwrap_or_default()
}

fn get_i32(row: &HashMap<String, String>, col: &str) -> i32 {
    row.get(col).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0)
}
