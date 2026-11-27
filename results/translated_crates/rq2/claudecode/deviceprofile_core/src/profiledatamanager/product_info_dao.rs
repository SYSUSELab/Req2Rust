// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: profiledatamanager/product_info_dao.cpp
// ProductInfoDao singleton — DAO for product_info table.

use std::collections::HashMap;
use std::sync::Mutex;

use log::{info, error};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;
use crate::profiledatamanager::device_profile_dao::ProfileDataRdbAdapter;

// Table name
const PRODUCT_INFO_TABLE: &str = "product_info";

// SQLs
const CREATE_PRODUCT_INFO_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS product_info (
    productId TEXT PRIMARY KEY,
    model TEXT,
    productName TEXT,
    productShortName TEXT,
    imageVersion TEXT
)"#;

const SELECT_PRODUCT_INFO_TABLE: &str = "SELECT * FROM product_info";

// Column names
const PRODUCT_ID: &str = "productId";
const DEVICE_MODEL: &str = "model";
const PRODUCT_NAME: &str = "productName";
const PRODUCT_SHORT_NAME: &str = "productShortName";
const IMAGE_VERSION: &str = "imageVersion";

/// ProductInfoDao — manages the product_info table.
pub struct ProductInfoDao {
    rdb_adapter: Mutex<Option<Box<dyn ProfileDataRdbAdapter>>>,
    rdb_mutex: Mutex<()>,
}

impl ProductInfoDao {
    fn new() -> Self {
        Self {
            rdb_adapter: Mutex::new(None),
            rdb_mutex: Mutex::new(()),
        }
    }

    pub fn instance() -> &'static ProductInfoDao {
        static INSTANCE: OnceCell<ProductInfoDao> = OnceCell::new();
        INSTANCE.get_or_init(|| ProductInfoDao::new())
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
        info!("ProductInfoDao init end");
        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let mut adapter = self.rdb_adapter.lock().unwrap();
        *adapter = None;
        info!("ProductInfoDao uninit end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // put_product_info
    // -----------------------------------------------------------------------

    pub fn put_product_info(&self, product_info: &ProductInfo) -> DpResult<()> {
        let values = Self::product_info_to_entries(product_info);
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().put(PRODUCT_INFO_TABLE, &values)
    }

    // -----------------------------------------------------------------------
    // get_product_infos
    // -----------------------------------------------------------------------

    pub fn get_product_infos(
        &self,
        product_ids: &[String],
        product_infos: &mut Vec<ProductInfo>,
    ) -> DpResult<()> {
        let (sql, condition) = Self::create_query_sql_and_condition(product_ids);
        if condition.is_empty() {
            return Err(DpError::InvalidParams);
        }

        let adapter = self.get_adapter()?;
        let result_set = adapter.as_ref().unwrap().get(&sql, &condition)?;

        if result_set.is_empty() {
            return Err(DpError::DbNotExist);
        }

        for row in &result_set {
            product_infos.push(Self::convert_to_product_info(row));
        }

        if product_infos.is_empty() {
            return Err(DpError::DbNotExist);
        }
        info!("ProductInfoDao get_product_infos end");
        Ok(())
    }

    // -----------------------------------------------------------------------
    // delete_product_info
    // -----------------------------------------------------------------------

    pub fn delete_product_info(&self, product_info: &ProductInfo) -> DpResult<()> {
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().delete(
            PRODUCT_INFO_TABLE,
            &format!("{} = ?", PRODUCT_ID),
            &[product_info.product_id.clone()],
        )
    }

    // -----------------------------------------------------------------------
    // update_product_info
    // -----------------------------------------------------------------------

    pub fn update_product_info(&self, product_info: &ProductInfo) -> DpResult<()> {
        let values = Self::product_info_to_entries(product_info);
        let _lock = self.rdb_mutex.lock().unwrap();
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().update(
            PRODUCT_INFO_TABLE,
            &values,
            &format!("{} = ?", PRODUCT_ID),
            &[product_info.product_id.clone()],
        )
    }

    // -----------------------------------------------------------------------
    // create_table / create_index
    // -----------------------------------------------------------------------

    fn create_table(&self) -> DpResult<()> {
        let adapter = self.get_adapter()?;
        adapter.as_ref().unwrap().create_table(CREATE_PRODUCT_INFO_TABLE_SQL)
    }

    fn create_index(&self) -> DpResult<()> {
        Ok(()) // No extra index needed — productId is PRIMARY KEY
    }

    // -----------------------------------------------------------------------
    // product_info_to_entries
    // -----------------------------------------------------------------------

    fn product_info_to_entries(product_info: &ProductInfo) -> HashMap<String, String> {
        let mut values = HashMap::new();
        values.insert(PRODUCT_ID.to_string(), product_info.product_id.clone());
        values.insert(DEVICE_MODEL.to_string(), product_info.model.clone());
        values.insert(PRODUCT_NAME.to_string(), product_info.product_name.clone());
        values.insert(PRODUCT_SHORT_NAME.to_string(), product_info.product_short_name.clone());
        values.insert(IMAGE_VERSION.to_string(), product_info.image_version.clone());
        values
    }

    // -----------------------------------------------------------------------
    // convert_to_product_info
    // -----------------------------------------------------------------------

    fn convert_to_product_info(row: &HashMap<String, String>) -> ProductInfo {
        ProductInfo {
            product_id: get_string(row, PRODUCT_ID),
            model: get_string(row, DEVICE_MODEL),
            product_name: get_string(row, PRODUCT_NAME),
            product_short_name: get_string(row, PRODUCT_SHORT_NAME),
            image_version: get_string(row, IMAGE_VERSION),
        }
    }

    // -----------------------------------------------------------------------
    // create_query_sql_and_condition
    // -----------------------------------------------------------------------

    fn create_query_sql_and_condition(product_ids: &[String]) -> (String, Vec<String>) {
        let mut sql = SELECT_PRODUCT_INFO_TABLE.to_string();
        let mut condition: Vec<String> = Vec::new();

        if !product_ids.is_empty() {
            sql.push_str(&format!(" WHERE {} IN(", PRODUCT_ID));
            for pid in product_ids {
                sql.push('?');
                sql.push(',');
                condition.push(pid.clone());
            }
            sql.pop(); // remove trailing comma
            sql.push(')');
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
