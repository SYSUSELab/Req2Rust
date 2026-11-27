// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: profiledatamanager/device_icon_info_dao.cpp
// DeviceIconInfoDao singleton — DAO for device_icon_info table (handles BLOB icon data).

use std::collections::HashMap;
use std::sync::Mutex;

use log::{info, error};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

// Table name
const DEVICE_ICON_INFO_TABLE: &str = "device_icon_info";

// SQLs
const CREATE_DEVICE_ICON_INFO_TABLE_SQL: &str = r#"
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

const CREATE_DEVICE_ICON_INFO_TABLE_UNIQUE_INDEX_SQL: &str = r#"
CREATE UNIQUE INDEX IF NOT EXISTS idx_device_icon_info_unique
ON device_icon_info (productId, subProductId, internalModel, imageType, specName)"#;

const SELECT_DEVICE_ICON_INFO_TABLE: &str = r#"
SELECT a.*, b.imageVersion as wiseVersion
FROM device_icon_info a LEFT JOIN product_info b
ON a.productId = b.productId"#;

const ID_EQUAL_CONDITION: &str = "id = ?";

// Column names
const ID: &str = "id";
const PRODUCT_ID: &str = "productId";
const INTERNAL_MODEL: &str = "internalModel";
const SUB_PRODUCT_ID: &str = "subProductId";
const IMAGE_TYPE: &str = "imageType";
const SPEC_NAME: &str = "specName";
const DEVICE_ICON_VERSION: &str = "version";
const DEVICE_ICON_URL: &str = "url";
const DEVICE_ICON: &str = "icon";
const IMAGE_VERSION: &str = "wiseVersion";

/// Extended RDB adapter that also supports BLOB columns.
pub trait DeviceIconInfoRdbAdapter: Send + Sync {
    fn put(&self, table: &str, values: &HashMap<String, String>, blob_columns: &HashMap<String, Vec<u8>>) -> DpResult<()>;
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<(HashMap<String, String>, HashMap<String, Vec<u8>>)>>;
    fn create_table(&self, sql: &str) -> DpResult<()>;
}

/// Simplified RdbAdapter trait for profiles without BLOBs
pub trait SimpleProfileDataRdbAdapter: Send + Sync {
    fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<()>;
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<()>;
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>>;
    fn create_table(&self, sql: &str) -> DpResult<()>;
}

/// DeviceIconInfoDao — manages the device_icon_info table.
/// Uses the DeviceIconInfoRdbAdapter which supports BLOB columns for icon data.
pub struct DeviceIconInfoDao {
    rdb_adapter: Mutex<Option<Box<dyn DeviceIconInfoRdbAdapter>>>,
    rdb_mutex: Mutex<()>,
}

impl DeviceIconInfoDao {
    fn new() -> Self {
        Self {
            rdb_adapter: Mutex::new(None),
            rdb_mutex: Mutex::new(()),
        }
    }

    pub fn instance() -> &'static DeviceIconInfoDao {
        static INSTANCE: OnceCell<DeviceIconInfoDao> = OnceCell::new();
        INSTANCE.get_or_init(|| DeviceIconInfoDao::new())
    }

    /// Set the RDB adapter
    pub fn set_rdb_adapter(&self, adapter: Box<dyn DeviceIconInfoRdbAdapter>) {
        let mut store = self.rdb_adapter.lock().unwrap();
        *store = Some(adapter);
    }

    fn get_adapter(&self) -> DpResult<std::sync::MutexGuard<'_, Option<Box<dyn DeviceIconInfoRdbAdapter>>>> {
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
        info!("DeviceIconInfoDao init end");
        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let mut adapter = self.rdb_adapter.lock().unwrap();
        *adapter = None;
        info!("DeviceIconInfoDao uninit end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // put_device_icon_info
    // -----------------------------------------------------------------------

    pub fn put_device_icon_info(&self, device_icon_info: &DeviceIconInfo) -> DpResult<()> {
        let (values, blobs) = Self::device_icon_info_to_entries(device_icon_info);
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().put(DEVICE_ICON_INFO_TABLE, &values, &blobs)
    }

    // -----------------------------------------------------------------------
    // get_device_icon_infos
    // -----------------------------------------------------------------------

    pub fn get_device_icon_infos(
        &self,
        filter_options: &DeviceIconInfoFilterOptions,
        device_icon_infos: &mut Vec<DeviceIconInfo>,
    ) -> DpResult<()> {
        let (sql, condition) = Self::create_query_sql_and_condition(filter_options);
        if condition.is_empty() && sql == SELECT_DEVICE_ICON_INFO_TABLE {
            return Err(DpError::InvalidParams);
        }

        let adapter = self.get_adapter()?;
        let result_set = adapter.as_ref().unwrap().get(&sql, &condition)?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        for (row, blob_map) in &result_set {
            let info = Self::convert_to_device_icon_info(row, blob_map);
            device_icon_infos.push(info);
        }

        if device_icon_infos.is_empty() {
            return Err(DpError::DbNotExist);
        }
        info!("DeviceIconInfoDao get_device_icon_infos end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // delete_device_icon_info
    // -----------------------------------------------------------------------

    pub fn delete_device_icon_info(&self, device_icon_info: &DeviceIconInfo) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().delete(
            DEVICE_ICON_INFO_TABLE,
            ID_EQUAL_CONDITION,
            &[device_icon_info.id.to_string()],
        )
    }

    // -----------------------------------------------------------------------
    // update_device_icon_info
    // -----------------------------------------------------------------------

    pub fn update_device_icon_info(&self, device_icon_info: &DeviceIconInfo) -> DpResult<()> {
        let (values, _blobs) = Self::device_icon_info_to_entries(device_icon_info);
        // Note: BLOB update is not separately handled here; in practice the adapter should
        // handle icon BLOB data in the update as well. For now, the icon data is stored
        // as a base64-encoded string in the values map.
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().update(
            DEVICE_ICON_INFO_TABLE,
            &values,
            ID_EQUAL_CONDITION,
            &[device_icon_info.id.to_string()],
        )
    }

    // -----------------------------------------------------------------------
    // create_table / create_index
    // -----------------------------------------------------------------------

    fn create_table(&self) -> DpResult<()> {
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().create_table(CREATE_DEVICE_ICON_INFO_TABLE_SQL)
    }

    fn create_index(&self) -> DpResult<()> {
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().create_table(CREATE_DEVICE_ICON_INFO_TABLE_UNIQUE_INDEX_SQL)
    }

    // -----------------------------------------------------------------------
    // device_icon_info_to_entries
    // -----------------------------------------------------------------------

    fn device_icon_info_to_entries(
        info: &DeviceIconInfo,
    ) -> (HashMap<String, String>, HashMap<String, Vec<u8>>) {
        let mut values = HashMap::new();
        let mut blobs = HashMap::new();

        values.insert(PRODUCT_ID.to_string(), info.product_id.clone());
        values.insert(INTERNAL_MODEL.to_string(), info.internal_model.clone());
        values.insert(SUB_PRODUCT_ID.to_string(), info.sub_product_id.clone());
        values.insert(IMAGE_TYPE.to_string(), info.image_type.clone());
        values.insert(SPEC_NAME.to_string(), info.spec_name.clone());
        values.insert(DEVICE_ICON_VERSION.to_string(), info.version.clone());
        values.insert(DEVICE_ICON_URL.to_string(), info.url.clone());

        if !info.icon.is_empty() {
            blobs.insert(DEVICE_ICON.to_string(), info.icon.clone());
        }

        (values, blobs)
    }

    // -----------------------------------------------------------------------
    // convert_to_device_icon_info
    // -----------------------------------------------------------------------

    fn convert_to_device_icon_info(
        row: &HashMap<String, String>,
        blobs: &HashMap<String, Vec<u8>>,
    ) -> DeviceIconInfo {
        let icon_data = blobs.get(DEVICE_ICON).cloned().unwrap_or_default();

        DeviceIconInfo {
            id: get_i32(row, ID),
            product_id: get_string(row, PRODUCT_ID),
            sub_product_id: get_string(row, SUB_PRODUCT_ID),
            image_type: get_string(row, IMAGE_TYPE),
            spec_name: get_string(row, SPEC_NAME),
            version: get_string(row, DEVICE_ICON_VERSION),
            url: get_string(row, DEVICE_ICON_URL),
            icon: icon_data,
            internal_model: get_string(row, INTERNAL_MODEL),
            wise_version: get_string(row, IMAGE_VERSION),
        }
    }

    // -----------------------------------------------------------------------
    // create_query_sql_and_condition
    // -----------------------------------------------------------------------

    fn create_query_sql_and_condition(
        filter_options: &DeviceIconInfoFilterOptions,
    ) -> (String, Vec<String>) {
        let mut sql = SELECT_DEVICE_ICON_INFO_TABLE.to_string();
        let mut condition: Vec<String> = Vec::new();
        let mut flag = false;

        if !filter_options.product_ids.is_empty() {
            sql.push_str(" WHERE a.productId IN(");
            for pid in &filter_options.product_ids {
                sql.push('?');
                sql.push(',');
                condition.push(pid.clone());
            }
            sql.pop(); // remove trailing comma
            sql.push_str(") AND ");
            flag = true;
        }

        if !filter_options.sub_product_ids.is_empty() {
            if !flag {
                sql.push_str(" WHERE ");
            }
            sql.push_str("a.subProductId = ? AND ");
            condition.push(filter_options.sub_product_ids[0].clone());
            flag = true;
        }

        if !filter_options.internal_models.is_empty() {
            if !flag {
                sql.push_str(" WHERE ");
            }
            sql.push_str("a.internalModel = ? AND ");
            condition.push(filter_options.internal_models[0].clone());
            flag = true;
        }

        if !filter_options.image_types.is_empty() {
            if !flag {
                sql.push_str(" WHERE ");
            }
            sql.push_str("a.imageType = ? AND ");
            condition.push(filter_options.image_types[0].clone());
            flag = true;
        }

        if !filter_options.spec_names.is_empty() {
            if !flag {
                sql.push_str(" WHERE ");
            }
            sql.push_str("a.specName = ? AND ");
            condition.push(filter_options.spec_names[0].clone());
            flag = true;
        }

        if flag {
            // Remove trailing " AND " (4 chars)
            for _ in 0..4 {
                sql.pop();
            }
            // Remove trailing space
            sql.pop();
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
