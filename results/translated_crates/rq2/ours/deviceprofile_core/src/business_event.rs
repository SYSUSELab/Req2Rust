//! Business event management module.
//!
//! ## Death listener mechanism
//! The `BusinessEventAdapter` registers a death callback with the underlying KV store.
//! In production (OHOS), the DistributedDataMgr service automatically invokes this
//! callback when the KV store service dies. This triggers `BusinessEventManager::reinit`
//! to reinitialize the adapter with a fresh connection.
//!
//! The current mock implementation (`FileKvStore`) stores registered death listeners
//! but does not automatically fire them. For testing, use the public methods
//! `BusinessEventAdapter::simulate_death` or `BusinessEventManager::simulate_kv_service_death`
//! to trigger the recovery path manually.
pub use crate::*;

use crate::ProfileError;
use crate::PermissionManager;
use crate::BusinessEvent;
use crate::IKvAdapter;
use crate::kv_adapter::KvStoreHandle;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::collections::HashMap;
use std::time::Duration;

/// Maximum allowed length for business event keys and values (C++ MAX_STRING_LEN is 4096; reduced to 1024 for compatibility).
const MAX_STRING_LEN: usize = 1024;

static KV_SERVICE_READY: AtomicBool = AtomicBool::new(true);

/// Adapter for business event KV store.
///
/// Registers a death listener with the KV store service (in production, DistributedDataMgr).
/// Upon service death, the registered callback invokes the manager's reinit to recover.
/// The mock `FileKvStore` does not automatically fire death; use `simulate_death` for testing.
pub struct BusinessEventAdapter {
    store_id: String,
    service_name: String,
    death_callback: Option<Arc<dyn Fn() + Send + Sync + 'static>>,
    store_handle: Option<KvStoreHandle>,
    death_registered: AtomicBool,
    inited: AtomicBool,
}

impl BusinessEventAdapter {
    pub fn new(store_id: &str, death_callback: Option<Arc<dyn Fn() + Send + Sync + 'static>>) -> Self {
        BusinessEventAdapter {
            store_id: store_id.to_string(),
            service_name: "business_event_service".to_string(),
            death_callback,
            store_handle: None,
            death_registered: AtomicBool::new(false),
            inited: AtomicBool::new(false),
        }
    }

    pub fn reinit(&mut self) -> Result<(), ProfileError> {
        self.inited.store(false, Ordering::SeqCst);
        self.death_registered.store(false, Ordering::SeqCst);
        self.init()
    }

    /// Test utility: simulate KV service death by invoking the registered death callback.
    /// This is intended for testing the automatic reinit logic.
    pub fn simulate_death(&self) {
        if let Some(ref cb) = self.death_callback {
            cb();
        }
    }
}

impl IKvAdapter for BusinessEventAdapter {
    fn init(&mut self) -> Result<(), ProfileError> {
        if self.inited.load(Ordering::SeqCst) {
            return Ok(());
        }
        const MAX_RETRIES: u32 = 30;
        for attempt in 0..MAX_RETRIES {
            if KV_SERVICE_READY.load(Ordering::SeqCst) {
                match KvStoreHandle::get_store(&self.service_name, &self.store_id, crate::kv_adapter::TYPE_BUSINESS) {
                    Ok(handle) => {
                        // Register death listener if callback is set
                        if let Some(ref cb) = self.death_callback {
                            handle.register_death_callback(cb.clone())?;
                        }
                        self.store_handle = Some(handle);
                        self.inited.store(true, Ordering::SeqCst);
                        self.death_registered.store(true, Ordering::SeqCst);
                        return Ok(());
                    }
                    Err(_) => {
                        // Retry on failure, unless last attempt
                        if attempt == MAX_RETRIES - 1 {
                            return Err(ProfileError::DpInitDbFailed);
                        }
                    }
                }
            } else {
                if attempt == MAX_RETRIES - 1 {
                    return Err(ProfileError::DpInitDbFailed);
                }
            }
            if attempt < MAX_RETRIES - 1 {
                std::thread::sleep(Duration::from_millis(200));
            }
        }
        Err(ProfileError::DpInitDbFailed)
    }

    fn uninit(&mut self) {
        self.inited.store(false, Ordering::SeqCst);
        self.death_registered.store(false, Ordering::SeqCst);
        self.store_handle = None;
    }

    fn put(&self, key: &str, value: &str) -> Result<(), ProfileError> {
        if !self.inited.load(Ordering::SeqCst) {
            return Err(ProfileError::DpKvDbPtrNull);
        }
        if key.len() > MAX_STRING_LEN || value.len() > MAX_STRING_LEN {
            return Err(ProfileError::InvalidParams);
        }
        let handle = self.store_handle.as_ref().ok_or(ProfileError::DpKvDbPtrNull)?;
        handle.put(key, value)
    }

    fn get(&self, key: &str) -> Result<String, ProfileError> {
        if !self.inited.load(Ordering::SeqCst) {
            return Err(ProfileError::DpKvDbPtrNull);
        }
        let handle = self.store_handle.as_ref().ok_or(ProfileError::DpKvDbPtrNull)?;
        handle.get(key)
    }

    fn put_batch(&self, batch: &HashMap<String, String>) -> Result<(), ProfileError> {
        for (k, v) in batch {
            self.put(k, v)?;
        }
        Ok(())
    }

    fn get_by_prefix(&self, prefix: &str, out: &mut HashMap<String, String>) -> Result<(), ProfileError> {
        if !self.inited.load(Ordering::SeqCst) {
            return Err(ProfileError::DpKvDbPtrNull);
        }
        let prefixed = format!("BUSINESS_EVENT#{}", prefix);
        let handle = self.store_handle.as_ref().ok_or(ProfileError::DpKvDbPtrNull)?;
        handle.get_by_prefix(&prefixed, out)
    }

    fn delete(&self, key: &str) -> Result<(), ProfileError> {
        if !self.inited.load(Ordering::SeqCst) {
            return Err(ProfileError::DpKvDbPtrNull);
        }
        let prefixed = format!("BUSINESS_EVENT#{}", key);
        let handle = self.store_handle.as_ref().ok_or(ProfileError::DpKvDbPtrNull)?;
        handle.delete(&prefixed)
    }

    fn delete_by_prefix(&self, prefix: &str) -> Result<(), ProfileError> {
        if !self.inited.load(Ordering::SeqCst) {
            return Err(ProfileError::DpKvDbPtrNull);
        }
        let prefixed = format!("BUSINESS_EVENT#{}", prefix);
        let handle = self.store_handle.as_ref().ok_or(ProfileError::DpKvDbPtrNull)?;
        handle.delete_by_prefix(&prefixed)
    }

    fn sync(&self, _devices: &[String], _mode: crate::SyncMode) -> Result<(), ProfileError> { Ok(()) }

    fn register_data_change_listener(&self) -> Result<(), ProfileError> {
        Ok(())
    }
}

// unit_id: unit.rust.business.event.manager_struct
// description: BusinessEventManager holds KV adapter and a death callback for reinit.
// requirements_refs: requirements://core/files/src_businesseventmanager_business_event_manager_cpp
// BEGIN GENERATED BODY unit.rust.business.event.manager_struct
pub struct BusinessEventManager {
    adapter: std::sync::Mutex<Option<Box<dyn crate::IKvAdapter + Send + Sync>>>,
    death_callback: std::sync::OnceLock<Arc<dyn Fn() + Send + Sync>>,
}

impl BusinessEventManager {
    fn new() -> Self {
        BusinessEventManager {
            adapter: std::sync::Mutex::new(None),
            death_callback: std::sync::OnceLock::new(),
        }
    }
}
// END GENERATED BODY unit.rust.business.event.manager_struct

// unit_id: unit.rust.business.event.business_event_impl
// description: Provides set_key/set_value on BusinessEvent.
// BEGIN GENERATED BODY unit.rust.business.event.business_event_impl

// END GENERATED BODY unit.rust.business.event.business_event_impl

// unit_id: unit.rust.business.event.manager_instance
// description: Returns global singleton.
// BEGIN GENERATED BODY unit.rust.business.event.manager_instance
impl BusinessEventManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<BusinessEventManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| BusinessEventManager::new())
    }
}
// END GENERATED BODY unit.rust.business.event.manager_instance

// unit_id: unit.rust.business.event.is_valid_key
// description: Checks key against allowed list.
// BEGIN GENERATED BODY unit.rust.business.event.is_valid_key
fn is_valid_key(key: &str) -> bool {
    const ALLOWED: [&str; 2] = [
        "business_id_cast+_reject_event",
        "business_id_cast+_disturbance_event",
    ];
    ALLOWED.contains(&key)
}
// END GENERATED BODY unit.rust.business.event.is_valid_key

// unit_id: unit.rust.business.event.init
// description: Initializes the business event manager with a persistent KV adapter.
// BEGIN GENERATED BODY unit.rust.business.event.init
impl BusinessEventManager {
    pub fn init(&self) -> Result<(), crate::ProfileError> {
        let mut guard = self.adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        if guard.is_some() {
            return Ok(());
        }
        let death_cb: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
            let mgr = BusinessEventManager::instance();
            let _ = mgr.reinit();
        });
        // Store the death callback for later reinit
        let _ = self.death_callback.set(death_cb.clone());
        let mut adapter = BusinessEventAdapter::new("dp_kv_store_business", Some(death_cb));
        adapter.init().map_err(|_| crate::ProfileError::DpInitDbFailed)?;
        *guard = Some(Box::new(adapter));
        Ok(())
    }

    pub fn reinit(&self) -> Result<(), crate::ProfileError> {
        let mut guard = self.adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        if let Some(mut old_adapter) = guard.take() {
            old_adapter.uninit();
        }
        let death_cb = self.death_callback.get()
            .ok_or(ProfileError::InternalError)?
            .clone();
        let mut adapter = BusinessEventAdapter::new("dp_kv_store_business", Some(death_cb));
        adapter.init().map_err(|_| crate::ProfileError::DpInitDbFailed)?;
        *guard = Some(Box::new(adapter));
        Ok(())
    }

    pub fn init_with_adapter(&self, adapter: Box<dyn crate::IKvAdapter + Send + Sync>) -> Result<(), crate::ProfileError> {
        let mut guard = self.adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        if guard.is_some() {
            return Ok(());
        }
        let mut adapter = adapter;
        match adapter.init() {
            Ok(()) => {
                *guard = Some(adapter);
                Ok(())
            }
            Err(_) => Err(crate::ProfileError::DpInitDbFailed),
        }
    }
}
// END GENERATED BODY unit.rust.business.event.init

// unit_id: unit.rust.business.event.put
// description: Writes a business event to persistent KV store.
// BEGIN GENERATED BODY unit.rust.business.event.put
impl BusinessEventManager {
    pub fn put_business_event(&self, event: &crate::BusinessEvent) -> Result<(), crate::ProfileError> {
        let key = event.get_key();
        let value = event.get_value();
        if key.is_empty() || value.is_empty() {
            return Err(crate::ProfileError::InvalidParams);
        }
        if !is_valid_key(key) {
            return Err(crate::ProfileError::InvalidParams);
        }
        let adapter_guard = self.adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        let adapter = adapter_guard.as_ref().ok_or(crate::ProfileError::DpKvDbPtrNull)?;
        adapter.put(key, value).map_err(|_| crate::ProfileError::DpPutBusinessEventFail)?;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.business.event.put

// unit_id: unit.rust.business.event.get
// description: Retrieves a business event from persistent KV store.
// BEGIN GENERATED BODY unit.rust.business.event.get
impl BusinessEventManager {
    pub fn get_business_event(&self, event: &mut BusinessEvent) -> Result<(), ProfileError> {
        let key = event.get_key();
        if key.is_empty() {
            return Err(ProfileError::InvalidParams);
        }
        if !is_valid_key(key) {
            return Err(ProfileError::InvalidParams);
        }
        let guard = self.adapter.lock().unwrap();
        let adapter = guard.as_ref().ok_or(ProfileError::DpKvDbPtrNull)?;
        let value = adapter.get(key).map_err(|_| ProfileError::DpGetBusinessEventFail)?;
        event.set_value(&value);
        Ok(())
    }
}
// END GENERATED BODY unit.rust.business.event.get

// unit_id: unit.rust.business.event.uninit
// description: Cleans up the manager and releases the adapter.
// BEGIN GENERATED BODY unit.rust.business.event.uninit
impl BusinessEventManager {
    pub fn uninit(&self) -> Result<(), crate::ProfileError> {
        let mut adapter_guard = self.adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        match adapter_guard.take() {
            None => Err(crate::ProfileError::DpKvDbPtrNull),
            Some(mut adapter) => {
                adapter.uninit();
                Ok(())
            }
        }
    }

    pub fn delete_business_event(&self, key: &str) -> Result<(), crate::ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteBusinessEvent") {
            return Err(crate::ProfileError::PermissionDenied);
        }
        if key.is_empty() {
            return Err(crate::ProfileError::InvalidParams);
        }
        if !is_valid_key(key) {
            return Err(crate::ProfileError::InvalidParams);
        }
        let adapter_guard = self.adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        let adapter = adapter_guard.as_ref().ok_or(crate::ProfileError::DpKvDbPtrNull)?;
        adapter.delete(key).map_err(|_| crate::ProfileError::DpPutBusinessEventFail)?;
        Ok(())
    }

    /// Simulate a KV service death for testing purposes.
    /// This invokes the registered death callback, causing `reinit`.
    pub fn simulate_kv_service_death(&self) -> Result<(), crate::ProfileError> {
        let cb = self.death_callback.get().ok_or(crate::ProfileError::InternalError)?;
        cb();
        Ok(())
    }
}
// END GENERATED BODY unit.rust.business.event.uninit
