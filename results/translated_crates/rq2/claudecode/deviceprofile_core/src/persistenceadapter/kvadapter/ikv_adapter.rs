// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/kvadapter/ikv_adapter.h
//
// IKvAdapter trait for KV store operations.

use crate::common::errors::{DpError, DpResult};
use crate::common::dp_services_constants::*;
use crate::distributed_device_profile::interfaces::SyncMode;
use std::collections::HashMap;

/// Trait defining the interface for key-value store adapters.
/// All KV store implementations must implement this trait.
pub trait IKvAdapter: Send + Sync {
    /// Initialize the KV store.
    fn init(&self) -> DpResult<()>;

    /// Uninitialize the KV store.
    fn uninit(&self) -> DpResult<()>;

    /// Put a single key-value pair into the store.
    fn put(&self, key: &str, value: &str) -> DpResult<()>;

    /// Get a value by key. Returns None if not found.
    fn get(&self, key: &str) -> DpResult<Option<String>>;

    /// Delete a key from the store.
    fn delete(&self, key: &str) -> DpResult<()>;

    /// Put multiple key-value pairs in batch.
    fn put_batch(&self, entries: &HashMap<String, String>) -> DpResult<()>;

    /// Delete multiple keys in batch.
    fn delete_batch(&self, keys: &[String]) -> DpResult<()>;

    /// Get all entries matching a key prefix.
    fn get_by_prefix(&self, prefix: &str) -> DpResult<Vec<(String, String)>>;

    /// Delete all entries matching a key prefix.
    fn delete_by_prefix(&self, prefix: &str) -> DpResult<()>;

    /// Sync data with specified devices in the given mode.
    fn sync(&self, device_ids: &[String], mode: SyncMode) -> DpResult<()>;

    /// Get all entries for a specific device by udid.
    fn get_device_entries(&self, device_id: &str) -> DpResult<Vec<(String, String)>>;

    /// Remove all data for a specific device by uuid.
    fn remove_device_data(&self, device_id: &str) -> DpResult<()>;

    /// Register a data change listener.
    fn register_data_change_listener(&self, listener: Box<dyn KvDataChangeListener>) -> DpResult<()>;

    /// Unregister a data change listener.
    fn unregister_data_change_listener(&self, listener: &dyn KvDataChangeListener) -> DpResult<()>;

    /// Register a death recipient for KV store service.
    fn register_death_recipient(&self, recipient: Box<dyn KvStoreDeathRecipient>) -> DpResult<()>;

    /// Unregister a death recipient.
    fn unregister_death_recipient(&self, recipient: &dyn KvStoreDeathRecipient) -> DpResult<()>;

    /// Reinitialize the KV store (uninit then init).
    fn reinit(&self) -> DpResult<()>;
}

/// Listener for KV store data change notifications.
pub trait KvDataChangeListener: Send + Sync {
    /// Called when data in the KV store changes.
    fn on_change(&self, entries: &[(String, String)]);
}

/// Death recipient for KV store service death notifications.
pub trait KvStoreDeathRecipient: Send + Sync {
    /// Called when the KV store service dies.
    fn on_remote_died(&self);
}
