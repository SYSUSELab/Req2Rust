// Copyright (c) 2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/kvadapter/business_event_adapter.h / business_event_adapter.cpp
//
// BusinessEventAdapter managing a single-version KV store for business events
// on DP_BUSINESS_EVENT store.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::MAX_STRING_LEN;
use crate::common::dp_services_constants::*;
use crate::distributed_device_profile::interfaces::SyncMode;
use crate::persistenceadapter::kvadapter::ikv_adapter::{IKvAdapter, KvDataChangeListener, KvStoreDeathRecipient};

/// Constants used by BusinessEventAdapter.
const MAX_INIT_RETRY_TIMES: i32 = 30;
const INIT_RETRY_SLEEP_INTERVAL_MICROS: u64 = 200_000;
const MAX_BATCH_SIZE: usize = 128;
const DATABASE_DIR: &str = "/data/service/el1/public/database/distributed_device_profile_service";
const APP_ID: &str = "distributed_device_profile_service";
const STORE_ID: &str = "dp_kv_store_business";

/// Data type enum matching the OHOS DistributedKv::DataType.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KvDataType {
    TypeStatics = 0,
    TypeDynamics = 1,
}

/// BusinessEventAdapter managing a single-version KV store for business events.
pub struct BusinessEventAdapter {
    data_type: KvDataType,
    is_inited: AtomicBool,
    kv_store: Mutex<Option<Arc<dyn KvStoreWrapper>>>,
    death_recipient: Mutex<Option<Box<dyn KvStoreDeathRecipient>>>,
}

fn make_kv_store_wrapper() -> Arc<dyn KvStoreWrapper> {
    Arc::new(BusinessKvStoreWrapper::new())
}

impl BusinessEventAdapter {
    pub fn new(death_listener: Option<Box<dyn KvStoreDeathRecipient>>, data_type: KvDataType) -> Self {
        debug!("BusinessEventAdapter Constructor Success");
        BusinessEventAdapter {
            data_type,
            is_inited: AtomicBool::new(false),
            kv_store: Mutex::new(None),
            death_recipient: Mutex::new(death_listener),
        }
    }

    /// Initialize the business event adapter. Retries up to 30 times with 200ms sleep between retries.
    pub fn init(&self) -> DpResult<()> {
        info!("Init local DB, dataType: {:?}", self.data_type);
        if self.is_inited.load(Ordering::SeqCst) {
            info!("Local DB already inited.");
            return Ok(());
        }
        let mut try_times = MAX_INIT_RETRY_TIMES;
        while try_times > 0 {
            let status = self.get_kv_store_ptr();
            if status.is_ok() {
                let store_guard = self.kv_store.lock().unwrap();
                if store_guard.is_some() {
                    info!("Init KvStorePtr Success");
                    self.register_kv_store_death_listener();
                    self.is_inited.store(true, Ordering::SeqCst);
                    return Ok(());
                }
            }
            info!("CheckKvStore, left times: {}, status: {:?}", try_times, status);
            std::thread::sleep(std::time::Duration::from_micros(INIT_RETRY_SLEEP_INTERVAL_MICROS));
            try_times -= 1;
        }
        let store_guard = self.kv_store.lock().unwrap();
        if store_guard.is_none() {
            error!("kvStorePtr is nullptr!");
            return Err(DpError::NullPtr);
        }
        self.is_inited.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// Uninitialize the business event adapter.
    pub fn uninit(&self) -> DpResult<()> {
        info!("BusinessEventAdapter UnInit");
        if self.is_inited.load(Ordering::SeqCst) {
            let store_guard = self.kv_store.lock().unwrap();
            if store_guard.is_none() {
                error!("kvStorePtr is nullptr!");
                return Err(DpError::NullPtr);
            }
            drop(store_guard);
            self.unregister_kv_store_death_listener();
            let mut kv = self.kv_store.lock().unwrap();
            *kv = None;
            self.is_inited.store(false, Ordering::SeqCst);
        }
        Ok(())
    }

    /// Reinitialize the business event adapter.
    pub fn reinit(&self) -> DpResult<()> {
        info!("BusinessEventAdapter ReInit");
        self.uninit()?;
        self.init()
    }

    /// Put a key-value pair into the business event store.
    /// Validates non-empty and MAX_STRING_LEN limits.
    pub fn put(&self, key: &str, value: &str) -> DpResult<()> {
        if key.is_empty() || key.len() > MAX_STRING_LEN || value.is_empty() || value.len() > MAX_STRING_LEN {
            error!("Param is invalid: key or value is empty or too long");
            return Err(DpError::InvalidParams);
        }
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        store.put(key, value).map_err(|e| {
            error!("Put kv to db failed, ret: {:?}", e);
            DpError::KvStorePutFail
        })
    }

    /// Get a value by key from the business event store.
    pub fn get(&self, key: &str) -> DpResult<Option<String>> {
        debug!("Get data by key: ***");
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        store.get(key).map_err(|e| {
            error!("Get data from kv failed, key: ***");
            DpError::KvStoreGetFail
        })
    }

    /// Delete a key from the store (stub - returns Ok).
    pub fn delete(&self, _key: &str) -> DpResult<()> {
        Ok(())
    }

    /// Delete batch (stub - returns Ok).
    pub fn delete_batch(&self, _keys: &[String]) -> DpResult<()> {
        Ok(())
    }

    /// Put batch (stub - returns Ok).
    pub fn put_batch(&self, _values: &HashMap<String, String>) -> DpResult<()> {
        Ok(())
    }

    /// Get by prefix (stub - returns Ok with empty vec).
    pub fn get_by_prefix(&self, _key_prefix: &str) -> DpResult<Vec<(String, String)>> {
        Ok(Vec::new())
    }

    /// Delete by prefix (stub - returns Ok).
    pub fn delete_by_prefix(&self, _key_prefix: &str) -> DpResult<()> {
        Ok(())
    }

    /// Sync (stub - returns Ok).
    pub fn sync(&self, _device_ids: &[String], _mode: SyncMode) -> DpResult<()> {
        Ok(())
    }

    /// Get device entries (stub - returns Ok with empty vec).
    pub fn get_device_entries(&self, _device_id: &str) -> DpResult<Vec<(String, String)>> {
        Ok(Vec::new())
    }

    /// Remove device data (stub - returns Ok).
    pub fn remove_device_data(&self, _device_id: &str) -> DpResult<()> {
        Ok(())
    }

    /// Called when the remote KV store service dies. Reinitializes asynchronously.
    pub fn on_remote_died(&self) {
        info!("OnRemoteDied, recover db begin");
        // In C++, uses ffrt::submit for async reinit
        let _ = self.reinit();
    }

    // Private helpers

    fn get_kv_store_ptr(&self) -> DpResult<()> {
        // In OHOS: creates Options with SINGLE_VERSION type, S1 security, AREA_SERVICE area
        // and calls kvDataMgr_.GetSingleKvStore(options, appId_, storeId_, kvStorePtr_)
        let mut kv_guard = self.kv_store.lock().unwrap();
        *kv_guard = Some(make_kv_store_wrapper());
        Ok(())
    }

    fn register_kv_store_death_listener(&self) {
        info!("Register death listener");
    }

    fn unregister_kv_store_death_listener(&self) {
        info!("UnRegister death listener");
    }
}

impl IKvAdapter for BusinessEventAdapter {
    fn init(&self) -> DpResult<()> { BusinessEventAdapter::init(self) }
    fn uninit(&self) -> DpResult<()> { BusinessEventAdapter::uninit(self) }
    fn put(&self, key: &str, value: &str) -> DpResult<()> { BusinessEventAdapter::put(self, key, value) }
    fn get(&self, key: &str) -> DpResult<Option<String>> { BusinessEventAdapter::get(self, key) }
    fn delete(&self, key: &str) -> DpResult<()> { BusinessEventAdapter::delete(self, key) }
    fn put_batch(&self, entries: &HashMap<String, String>) -> DpResult<()> { BusinessEventAdapter::put_batch(self, entries) }
    fn delete_batch(&self, keys: &[String]) -> DpResult<()> { BusinessEventAdapter::delete_batch(self, keys) }
    fn get_by_prefix(&self, prefix: &str) -> DpResult<Vec<(String, String)>> { BusinessEventAdapter::get_by_prefix(self, prefix) }
    fn delete_by_prefix(&self, prefix: &str) -> DpResult<()> { BusinessEventAdapter::delete_by_prefix(self, prefix) }
    fn sync(&self, device_ids: &[String], mode: SyncMode) -> DpResult<()> { BusinessEventAdapter::sync(self, device_ids, mode) }
    fn get_device_entries(&self, device_id: &str) -> DpResult<Vec<(String, String)>> { BusinessEventAdapter::get_device_entries(self, device_id) }
    fn remove_device_data(&self, device_id: &str) -> DpResult<()> { BusinessEventAdapter::remove_device_data(self, device_id) }
    fn register_data_change_listener(&self, _listener: Box<dyn KvDataChangeListener>) -> DpResult<()> { Ok(()) }
    fn unregister_data_change_listener(&self, _listener: &dyn KvDataChangeListener) -> DpResult<()> { Ok(()) }
    fn register_death_recipient(&self, _recipient: Box<dyn KvStoreDeathRecipient>) -> DpResult<()> { Ok(()) }
    fn unregister_death_recipient(&self, _recipient: &dyn KvStoreDeathRecipient) -> DpResult<()> { Ok(()) }
    fn reinit(&self) -> DpResult<()> { BusinessEventAdapter::reinit(self) }
}

// ============================================================================
// Internal wrapper for business event KV store
// ============================================================================

use super::kv_adapter::KvStoreWrapper;

/// Internal KV store wrapper for business event data.
struct BusinessKvStoreWrapper {
    data: Mutex<Vec<(String, String)>>,
}

impl BusinessKvStoreWrapper {
    fn new() -> Self {
        BusinessKvStoreWrapper {
            data: Mutex::new(Vec::new()),
        }
    }
}

impl KvStoreWrapper for BusinessKvStoreWrapper {
    fn get(&self, key: &str) -> DpResult<Option<String>> {
        let data = self.data.lock().unwrap();
        for (k, v) in data.iter() {
            if k == key {
                return Ok(Some(v.clone()));
            }
        }
        Ok(None)
    }

    fn put(&self, key: &str, value: &str) -> DpResult<()> {
        let mut data = self.data.lock().unwrap();
        data.retain(|(k, _)| k != key);
        data.push((key.to_string(), value.to_string()));
        Ok(())
    }

    fn delete(&self, key: &str) -> DpResult<()> {
        let mut data = self.data.lock().unwrap();
        data.retain(|(k, _)| k != key);
        Ok(())
    }

    fn put_batch(&self, entries: &[(String, String)]) -> DpResult<()> {
        let mut data = self.data.lock().unwrap();
        for (key, value) in entries {
            data.retain(|(k, _)| k != key);
            data.push((key.clone(), value.clone()));
        }
        Ok(())
    }

    fn delete_batch(&self, keys: &[String]) -> DpResult<()> {
        let mut data = self.data.lock().unwrap();
        for key in keys {
            data.retain(|(k, _)| k != key);
        }
        Ok(())
    }

    fn get_entries(&self, prefix: &str) -> DpResult<Vec<(String, String)>> {
        let data = self.data.lock().unwrap();
        let results: Vec<(String, String)> = data
            .iter()
            .filter(|(k, _)| k.starts_with(prefix))
            .cloned()
            .collect();
        Ok(results)
    }

    fn sync(&self, _device_ids: &[String], _mode: SyncMode) -> DpResult<()> {
        Ok(())
    }

    fn get_device_entries(&self, _udid: &str) -> DpResult<Vec<(String, String)>> {
        Ok(Vec::new())
    }

    fn remove_device_data(&self, _uuid: &str) -> DpResult<()> {
        Ok(())
    }
}
