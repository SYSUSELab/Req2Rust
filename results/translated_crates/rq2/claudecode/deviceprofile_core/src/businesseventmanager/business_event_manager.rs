// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: business_event_manager.h / business_event_manager.cpp
//
// BusinessEventManager singleton — manages business events via KV store.

use std::sync::Mutex;

use log::{info, warn, error};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

static INSTANCE: OnceCell<BusinessEventManager> = OnceCell::new();

/// In-memory KV store entry for business events.
/// Simulates the DP_BUSINESS_EVENT KV store.
#[derive(Debug, Clone)]
struct KvEntry {
    pub key: String,
    pub value: String,
}

/// Manages business events via a KV (Key-Value) store.
///
/// Uses BusinessEventAdapter for KV store operations on the DP_BUSINESS_EVENT store.
/// Business events are identified by a business_key string, mapping to a business_value string.
pub struct BusinessEventManager {
    /// Initialization flag
    is_inited: Mutex<bool>,
    /// In-memory KV store for business events (simulating DP_BUSINESS_EVENT store)
    /// Key: business_key, Value: KV entry
    kv_store: Mutex<Vec<KvEntry>>,
}

impl BusinessEventManager {
    /// Create a new BusinessEventManager instance
    pub fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            kv_store: Mutex::new(Vec::new()),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static BusinessEventManager {
        INSTANCE.get_or_init(|| BusinessEventManager::new())
    }

    /// Initialize the manager.
    ///
    /// Opens the DP_BUSINESS_EVENT KV store via BusinessEventAdapter.
    /// In the full OHOS implementation, this connects to a distributed KV store.
    pub fn init(&self) -> DpResult<()> {
        info!("BusinessEventManager init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::KvStoreInitFail)?;
            if *inited {
                warn!("BusinessEventManager already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // In OHOS: calls BusinessEventAdapter::Init() which opens DP_BUSINESS_EVENT KV store.
        // The KV store may be a distributed KV store (DistributedKvDataManager).
        // For the stub, we start with an empty in-memory store.

        {
            let mut store = self.kv_store.lock().map_err(|_| DpError::KvStoreInitFail)?;
            store.clear();
        }

        info!("BusinessEventManager init success");
        Ok(())
    }

    /// Uninitialize the manager.
    ///
    /// Closes the KV store and clears in-memory state.
    pub fn uninit(&self) -> DpResult<()> {
        info!("BusinessEventManager uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::KvStoreInitFail)?;
            if !*inited {
                warn!("BusinessEventManager not initialized");
                return Ok(());
            }
            *inited = false;
        }

        // In OHOS: calls BusinessEventAdapter::UnInit() which closes the KV store.

        {
            let mut store = self.kv_store.lock().map_err(|_| DpError::KvStoreInitFail)?;
            store.clear();
        }

        info!("BusinessEventManager uninit success");
        Ok(())
    }

    /// Check initialization status
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::KvStoreGetFail)?;
        if !*inited {
            error!("BusinessEventManager not initialized");
            return Err(DpError::BusinessEventManagerInitFail);
        }
        Ok(())
    }

    /// Put (insert or update) a business event into the KV store.
    ///
    /// Uses the business_key as the KV store key and business_value as the value.
    /// If an event with the same business_key already exists, it is updated.
    ///
    /// # Arguments
    /// * `event` - The business event to store
    pub fn put_business_event(&self, event: &BusinessEvent) -> DpResult<()> {
        info!(
            "BusinessEventManager put_business_event key: {}, value: {}",
            event.business_key, event.business_value
        );
        self.check_inited()?;

        if event.business_key.is_empty() {
            error!("put_business_event: business_key is empty");
            return Err(DpError::InvalidParam);
        }

        let mut store = self.kv_store.lock().map_err(|_| DpError::KvStorePutFail)?;

        // Upsert: find existing entry by key, replace or insert
        let entry = KvEntry {
            key: event.business_key.clone(),
            value: event.business_value.clone(),
        };

        match store.iter_mut().find(|e| e.key == event.business_key) {
            Some(existing) => {
                existing.value = event.business_value.clone();
            }
            None => {
                store.push(entry);
            }
        }

        // In OHOS: calls BusinessEventAdapter::Put() which writes to DP_BUSINESS_EVENT KV store.
        // The KV store write is synchronous and returns success/failure.

        info!("BusinessEventManager put_business_event success");
        Ok(())
    }

    /// Get a business event from the KV store by its business_key.
    ///
    /// The event's business_value is populated from the KV store.
    /// The business_key in the input `event` identifies which record to retrieve.
    ///
    /// # Arguments
    /// * `event` - Input/output: business_key is the lookup key, business_value is filled on return
    pub fn get_business_event(&self, event: &mut BusinessEvent) -> DpResult<()> {
        info!(
            "BusinessEventManager get_business_event key: {}",
            event.business_key
        );
        self.check_inited()?;

        if event.business_key.is_empty() {
            error!("get_business_event: business_key is empty");
            return Err(DpError::InvalidParam);
        }

        let store = self.kv_store.lock().map_err(|_| DpError::KvStoreGetFail)?;

        match store.iter().find(|e| e.key == event.business_key) {
            Some(entry) => {
                event.business_value = entry.value.clone();
                info!("BusinessEventManager get_business_event found value: {}", event.business_value);
                Ok(())
            }
            None => {
                warn!(
                    "get_business_event: no event found for key: {}",
                    event.business_key
                );
                Err(DpError::KvStoreGetFail)
            }
        }
    }
}
