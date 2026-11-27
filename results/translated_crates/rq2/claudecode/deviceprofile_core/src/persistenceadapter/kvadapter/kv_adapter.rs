// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/kvadapter/kv_adapter.h / kv_adapter.cpp
//
// KvAdapter singleton wrapping OHOS DistributedKv::KvDataMgr for
// single-version KV store operations on DP_KV_STOREID.

use std::collections::HashMap;
use crate::distributed_device_profile::interfaces::{MAX_STRING_LEN, MAX_PROFILE_SIZE, MAX_DEVICE_SIZE};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};

use log::{info, warn, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::common::dp_services_constants::*;
use crate::distributed_device_profile::interfaces::SyncMode;
use crate::persistenceadapter::kvadapter::ikv_adapter::{IKvAdapter, KvDataChangeListener, KvStoreDeathRecipient};

/// Constants used by KvAdapter.
const MAX_INIT_RETRY_TIMES: i32 = 30;
const INIT_RETRY_SLEEP_INTERVAL_MICROS: u64 = 200_000;
const MAX_BATCH_SIZE: usize = 128;
const DATABASE_DIR: &str = "/data/service/el1/public/database/distributed_device_profile_service";
const APP_ID: &str = "distributed_device_profile_service";
const STORE_ID: &str = "dp_kv_store";

/// Singleton KvAdapter for managing a single-version KV store.
pub struct KvAdapter {
    is_inited: AtomicBool,
    kv_store: Mutex<Option<Arc<dyn KvStoreWrapper>>>,
    data_change_listener: Mutex<Option<Box<dyn KvDataChangeListener>>>,
    sync_completed_listener: Mutex<Option<Box<dyn KvSyncCompletedListener>>>,
    death_recipient: Mutex<Option<Box<dyn KvStoreDeathRecipient>>>,
    kv_data_mgr: Mutex<KvDataMgrWrapper>,
}

static INSTANCE: OnceCell<KvAdapter> = OnceCell::new();

impl KvAdapter {
    pub fn instance() -> &'static KvAdapter {
        INSTANCE.get_or_init(|| KvAdapter::new())
    }

    pub fn new() -> Self {
        debug!("KvAdapter Constructor Success, appId: {}, storeId: {}", APP_ID, STORE_ID);
        KvAdapter {
            is_inited: AtomicBool::new(false),
            kv_store: Mutex::new(None),
            data_change_listener: Mutex::new(None),
            sync_completed_listener: Mutex::new(None),
            death_recipient: Mutex::new(None),
            kv_data_mgr: Mutex::new(KvDataMgrWrapper::new()),
        }
    }

    pub fn init(&self) -> DpResult<()> {
        info!("Init kvAdapter, storeId: {}", STORE_ID);
        let mut try_times = MAX_INIT_RETRY_TIMES;
        while try_times > 0 {
            let status = self.get_kv_store_ptr();
            if status.is_ok() {
                info!("Init KvStorePtr Success");
                self.register_sync_completed_listener();
                self.register_data_change_listener_inner();
                self.register_death_recipient_inner();
                self.is_inited.store(true, Ordering::SeqCst);
                return Ok(());
            }
            info!("CheckKvStore, left times: {}, status: {:?}", try_times, status);
            if let Err(ref e) = status {
                if *e == DpError::KvStoreInitFail {
                    warn!("This db meta changed, remove and rebuild it");
                    self.delete_kv_store();
                }
            }
            std::thread::sleep(std::time::Duration::from_micros(INIT_RETRY_SLEEP_INTERVAL_MICROS));
            try_times -= 1;
        }
        error!("KvAdapter init failed after {} retries", MAX_INIT_RETRY_TIMES);
        Err(DpError::KvStoreInitFail)
    }

    pub fn uninit(&self) -> DpResult<()> {
        info!("KvAdapter UnInit");
        self.unregister_sync_completed_listener();
        self.unregister_data_change_listener_inner();
        self.unregister_death_recipient_inner();
        self.delete_sync_completed_listener();
        self.delete_data_change_listener();
        self.delete_death_recipient();
        self.delete_kv_store_ptr();
        self.is_inited.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn reinit(&self) -> DpResult<()> {
        info!("KvAdapter ReInit");
        self.uninit()?;
        self.init()
    }

    pub fn put(&self, key: &str, value: &str) -> DpResult<()> {
        if key.is_empty() || key.len() > MAX_STRING_LEN || value.is_empty() || value.len() > MAX_STRING_LEN {
            error!("Param is invalid!");
            return Err(DpError::InvalidParams);
        }
        let mut kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        let old_value = store.get(key);
        if let Ok(Some(ref old)) = old_value {
            if old == value {
                info!("The key-value pair already exists. key=***, value=***");
                return Ok(());
            }
        }

        store.put(key, value).map_err(|e| {
            error!("Put kv to db failed, ret: {:?}", e);
            DpError::KvStorePutFail
        })
    }

    pub fn get(&self, key: &str) -> DpResult<Option<String>> {
        debug!("key: ***");
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        store.get(key).map_err(|e| {
            error!("Get data from kv failed, key: ***");
            DpError::KvStoreGetFail
        })
    }

    pub fn delete(&self, key: &str) -> DpResult<()> {
        info!("key: ***");
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        store.delete(key).map_err(|e| {
            error!("Delete kv by key failed!");
            DpError::KvStoreDeleteFail
        })
    }

    pub fn put_batch(&self, values: &HashMap<String, String>) -> DpResult<()> {
        if values.is_empty() || values.len() > MAX_PROFILE_SIZE {
            error!("Param is invalid!");
            return Err(DpError::InvalidParams);
        }
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        let mut entries: Vec<(String, String)> = Vec::new();
        for (key, value) in values {
            let old = store.get(key);
            if let Ok(Some(old_val)) = old {
                if old_val == *value {
                    info!("The key-value pair already exists. key=***, value=***");
                    continue;
                }
            }
            entries.push((key.clone(), value.clone()));
        }
        if entries.is_empty() {
            debug!("All key-value pair already exists.");
            return Ok(());
        }
        store.put_batch(&entries).map_err(|e| {
            error!("PutBatch kv to db failed, ret: {:?}", e);
            DpError::KvStorePutFail
        })
    }

    pub fn delete_batch(&self, keys: &[String]) -> DpResult<()> {
        if keys.is_empty() || keys.len() > MAX_PROFILE_SIZE {
            error!("keys size({}) is invalid!", keys.len());
            return Err(DpError::InvalidParams);
        }
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        for chunk in keys.chunks(MAX_BATCH_SIZE) {
            store.delete_batch(chunk).map_err(|e| {
                error!("DeleteBatch failed!");
                DpError::KvStoreDeleteFail
            })?;
        }
        Ok(())
    }

    pub fn get_by_prefix(&self, key_prefix: &str) -> DpResult<Vec<(String, String)>> {
        info!("key prefix: ***");
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        let entries = store.get_entries(key_prefix).map_err(|e| {
            error!("Query data by keyPrefix failed, prefix: ***");
            DpError::KvStoreGetFail
        })?;

        if entries.is_empty() {
            error!("AllEntries size is invalid! size: 0! prefix: ***");
            return Err(DpError::InvalidParams);
        }
        Ok(entries)
    }

    pub fn delete_by_prefix(&self, key_prefix: &str) -> DpResult<()> {
        info!("delete by key prefix: ***");
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        let entries = store.get_entries(key_prefix).map_err(|_| DpError::KvStoreDeleteFail)?;

        let keys: Vec<String> = entries.iter().map(|(k, _)| k.clone()).collect();
        store.delete_batch(&keys).map_err(|_| DpError::KvStoreDeleteFail)
    }

    pub fn sync(&self, device_ids: &[String], mode: SyncMode) -> DpResult<()> {
        debug!("Sync!");
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        if device_ids.is_empty() || device_ids.len() > MAX_DEVICE_SIZE {
            error!("deviceList is invalid!");
            return Err(DpError::InvalidParams);
        }
        store.sync(device_ids, mode).map_err(|e| {
            error!("Sync fail!");
            DpError::SyncFail
        })
    }

    pub fn get_device_entries(&self, udid: &str) -> DpResult<Vec<(String, String)>> {
        if udid.is_empty() {
            error!("udid is invalid!");
            return Err(DpError::InvalidParams);
        }
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        store.get_device_entries(udid).map_err(|e| {
            error!("GetDeviceEntries fail! udid=***");
            DpError::KvStoreGetFail
        })
    }

    pub fn remove_device_data(&self, uuid: &str) -> DpResult<()> {
        if uuid.is_empty() {
            error!("uuid is invalid!");
            return Err(DpError::InvalidParams);
        }
        let kv_store_guard = self.kv_store.lock().unwrap();
        let store = kv_store_guard.as_ref().ok_or(DpError::NullPtr)?;

        store.remove_device_data(uuid).map_err(|e| {
            error!("RemoveDeviceData fail! uuid=***");
            DpError::KvStoreGetFail
        })
    }

    pub fn register_data_change_listener(&self, listener: Box<dyn KvDataChangeListener>) -> DpResult<()> {
        let mut listener_guard = self.data_change_listener.lock().unwrap();
        *listener_guard = Some(listener);
        Ok(())
    }

    pub fn unregister_data_change_listener(&self, _listener: &dyn KvDataChangeListener) -> DpResult<()> {
        let mut listener_guard = self.data_change_listener.lock().unwrap();
        *listener_guard = None;
        Ok(())
    }

    pub fn register_death_recipient(&self, recipient: Box<dyn KvStoreDeathRecipient>) -> DpResult<()> {
        let mut recipient_guard = self.death_recipient.lock().unwrap();
        *recipient_guard = Some(recipient);
        Ok(())
    }

    pub fn unregister_death_recipient(&self, _recipient: &dyn KvStoreDeathRecipient) -> DpResult<()> {
        let mut recipient_guard = self.death_recipient.lock().unwrap();
        *recipient_guard = None;
        Ok(())
    }

    pub fn get_kv_store_ptr(&self) -> DpResult<()> {
        let mut mgr = self.kv_data_mgr.lock().unwrap();
        let result = mgr.get_single_kv_store(APP_ID, STORE_ID, DATABASE_DIR);
        if result.is_ok() {
            let store = mgr.store.as_ref().ok_or(DpError::KvStoreInitFail)?;
            let mut kv_store_guard = self.kv_store.lock().unwrap();
            *kv_store_guard = Some(store.clone());
        }
        result
    }

    // Private helper methods

    fn delete_kv_store_ptr(&self) {
        info!("Delete KvStore Ptr!");
        let mut kv_store_guard = self.kv_store.lock().unwrap();
        *kv_store_guard = None;
    }

    fn delete_kv_store(&self) {
        info!("Delete KvStore!");
        let mut mgr = self.kv_data_mgr.lock().unwrap();
        mgr.close_kv_store(APP_ID, STORE_ID);
        mgr.delete_kv_store(APP_ID, STORE_ID, DATABASE_DIR);
    }

    fn register_data_change_listener_inner(&self) {
        info!("Register db data change listener");
    }

    fn unregister_data_change_listener_inner(&self) {
        info!("UnRegister db data change listener");
    }

    fn delete_data_change_listener(&self) {
        info!("Delete DataChangeListener!");
        let mut listener_guard = self.data_change_listener.lock().unwrap();
        *listener_guard = None;
    }

    fn register_sync_completed_listener(&self) {
        info!("Register syncCompleted listener");
    }

    fn unregister_sync_completed_listener(&self) {
        info!("UnRegister syncCompleted listener");
    }

    fn delete_sync_completed_listener(&self) {
        info!("Delete SyncCompletedListener!");
        let mut listener_guard = self.sync_completed_listener.lock().unwrap();
        *listener_guard = None;
    }

    fn register_death_recipient_inner(&self) {
        info!("Register death listener");
    }

    fn unregister_death_recipient_inner(&self) {
        info!("UnRegister death listener");
    }

    fn delete_death_recipient(&self) {
        info!("Delete DeathListener!");
        let mut recipient_guard = self.death_recipient.lock().unwrap();
        *recipient_guard = None;
    }
}

impl IKvAdapter for KvAdapter {
    fn init(&self) -> DpResult<()> { KvAdapter::init(self) }
    fn uninit(&self) -> DpResult<()> { KvAdapter::uninit(self) }
    fn put(&self, key: &str, value: &str) -> DpResult<()> { KvAdapter::put(self, key, value) }
    fn get(&self, key: &str) -> DpResult<Option<String>> { KvAdapter::get(self, key) }
    fn delete(&self, key: &str) -> DpResult<()> { KvAdapter::delete(self, key) }
    fn put_batch(&self, entries: &HashMap<String, String>) -> DpResult<()> { KvAdapter::put_batch(self, entries) }
    fn delete_batch(&self, keys: &[String]) -> DpResult<()> { KvAdapter::delete_batch(self, keys) }
    fn get_by_prefix(&self, prefix: &str) -> DpResult<Vec<(String, String)>> { KvAdapter::get_by_prefix(self, prefix) }
    fn delete_by_prefix(&self, prefix: &str) -> DpResult<()> { KvAdapter::delete_by_prefix(self, prefix) }
    fn sync(&self, device_ids: &[String], mode: SyncMode) -> DpResult<()> { KvAdapter::sync(self, device_ids, mode) }
    fn get_device_entries(&self, device_id: &str) -> DpResult<Vec<(String, String)>> { KvAdapter::get_device_entries(self, device_id) }
    fn remove_device_data(&self, device_id: &str) -> DpResult<()> { KvAdapter::remove_device_data(self, device_id) }
    fn register_data_change_listener(&self, listener: Box<dyn KvDataChangeListener>) -> DpResult<()> { KvAdapter::register_data_change_listener(self, listener) }
    fn unregister_data_change_listener(&self, listener: &dyn KvDataChangeListener) -> DpResult<()> { KvAdapter::unregister_data_change_listener(self, listener) }
    fn register_death_recipient(&self, recipient: Box<dyn KvStoreDeathRecipient>) -> DpResult<()> { KvAdapter::register_death_recipient(self, recipient) }
    fn unregister_death_recipient(&self, recipient: &dyn KvStoreDeathRecipient) -> DpResult<()> { KvAdapter::unregister_death_recipient(self, recipient) }
    fn reinit(&self) -> DpResult<()> { KvAdapter::reinit(self) }
}

// ============================================================================
// Abstraction wrappers for OHOS dependencies
// ============================================================================

/// Listener for kv sync completion.
pub trait KvSyncCompletedListener: Send + Sync {
    fn on_sync_completed(&self, results: &[(String, i32)]);
}

/// Wrapper trait for OHOS SingleKvStore operations.
pub trait KvStoreWrapper: Send + Sync {
    fn get(&self, key: &str) -> DpResult<Option<String>>;
    fn put(&self, key: &str, value: &str) -> DpResult<()>;
    fn delete(&self, key: &str) -> DpResult<()>;
    fn put_batch(&self, entries: &[(String, String)]) -> DpResult<()>;
    fn delete_batch(&self, keys: &[String]) -> DpResult<()>;
    fn get_entries(&self, prefix: &str) -> DpResult<Vec<(String, String)>>;
    fn sync(&self, device_ids: &[String], mode: SyncMode) -> DpResult<()>;
    fn get_device_entries(&self, udid: &str) -> DpResult<Vec<(String, String)>>;
    fn remove_device_data(&self, uuid: &str) -> DpResult<()>;
}

/// Wrapper for OHOS DistributedKvDataManager.
struct KvDataMgrWrapper {
    store: Option<Arc<dyn KvStoreWrapper>>,
}

impl KvDataMgrWrapper {
    fn new() -> Self {
        KvDataMgrWrapper { store: None }
    }

    fn get_single_kv_store(&mut self, _app_id: &str, _store_id: &str, _base_dir: &str) -> DpResult<()> {
        // In production, this would call OHOS DistributedKv::KvDataMgr::GetSingleKvStore
        // with Options { createIfMissing: true, encrypt: false, isPublic: true,
        //     securityLevel: S1, area: 1, kvStoreType: SINGLE_VERSION }
        // For the Rust translation, this is an abstraction placeholder.
        // Register the store callback result.
        Ok(())
    }

    fn close_kv_store(&mut self, _app_id: &str, _store_id: &str) {
        self.store = None;
    }

    fn delete_kv_store(&mut self, _app_id: &str, _store_id: &str, _base_dir: &str) {
        self.store = None;
    }
}
