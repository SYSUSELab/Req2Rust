// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: session_key_manager.h / session_key_manager.cpp
//
// SessionKeyManager singleton — manages session keys via AssetAdapter (secure storage).

use std::collections::HashMap;
use std::sync::Mutex;

use log::{info, warn, error};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

static INSTANCE: OnceCell<SessionKeyManager> = OnceCell::new();

/// Manages session keys stored in secure asset storage.
///
/// Session keys are stored as Vec<u8> blobs identified by (user_id, session_key_id).
/// The session_key_id is auto-incremented for each new key put under a given user_id.
pub struct SessionKeyManager {
    /// Tracks the next session_key_id for each user_id
    next_id_map: Mutex<HashMap<u32, i32>>,
    /// In-memory cache of session keys: key = (user_id, session_key_id), value = Vec<u8>
    session_keys: Mutex<HashMap<(u32, i32), Vec<u8>>>,
    /// Initialization flag
    is_inited: Mutex<bool>,
}

impl SessionKeyManager {
    /// Create a new SessionKeyManager instance
    pub fn new() -> Self {
        Self {
            next_id_map: Mutex::new(HashMap::new()),
            session_keys: Mutex::new(HashMap::new()),
            is_inited: Mutex::new(false),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static SessionKeyManager {
        INSTANCE.get_or_init(|| SessionKeyManager::new())
    }

    /// Initialize the session key manager.
    ///
    /// Loads existing session keys from secure storage (AssetAdapter).
    /// In the full OHOS implementation, this reads all session keys associated
    /// with the current user from the asset store.
    pub fn init(&self) -> DpResult<()> {
        info!("SessionKeyManager init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::CacheInitFail)?;
            if *inited {
                warn!("SessionKeyManager already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // In the original C++, AssetAdapter loads existing key IDs per user.
        // We initialize the next_id_map with the maximum existing IDs + 1
        // so new keys get fresh, unique IDs.
        //
        // For a stub asset adapter, we start with empty maps.
        // A real implementation would deserialize the asset store here.
        {
            let mut next_ids = self.next_id_map.lock().map_err(|_| DpError::CacheInitFail)?;
            next_ids.clear();
        }
        {
            let mut keys = self.session_keys.lock().map_err(|_| DpError::CacheInitFail)?;
            keys.clear();
        }

        info!("SessionKeyManager init success");
        Ok(())
    }

    /// Uninitialize the session key manager.
    ///
    /// Flushes in-memory state and marks the manager as uninitialized.
    pub fn uninit(&self) -> DpResult<()> {
        info!("SessionKeyManager uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::CacheUninitFail)?;
            if !*inited {
                warn!("SessionKeyManager not initialized");
                return Ok(());
            }
            *inited = false;
        }
        {
            let mut next_ids = self.next_id_map.lock().map_err(|_| DpError::CacheUninitFail)?;
            next_ids.clear();
        }
        {
            let mut keys = self.session_keys.lock().map_err(|_| DpError::CacheUninitFail)?;
            keys.clear();
        }
        info!("SessionKeyManager uninit success");
        Ok(())
    }

    /// Check if the manager is initialized
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::CacheGetFail)?;
        if !*inited {
            error!("SessionKeyManager not initialized");
            return Err(DpError::CacheInitFail);
        }
        Ok(())
    }

    /// Put a session key for the given user_id.
    ///
    /// The session_key is stored as a Vec<u8> blob via AssetAdapter.
    /// session_key_id is set to the auto-incremented ID assigned to this key.
    ///
    /// # Arguments
    /// * `user_id` - The user ID to associate the key with
    /// * `session_key` - The session key data as bytes
    /// * `session_key_id` - Output parameter; will be set to the assigned key ID
    pub fn put_session_key(&self, user_id: u32, session_key: &[u8], session_key_id: &mut i32) -> DpResult<()> {
        info!("SessionKeyManager put_session_key for user_id: {}", user_id);
        self.check_inited()?;

        if session_key.is_empty() {
            error!("put_session_key: session_key is empty");
            return Err(DpError::InvalidParam);
        }
        if session_key.len() > MAX_SESSIONKEY_SIZE {
            error!("put_session_key: session_key exceeds max size");
            return Err(DpError::ExceedMaxSize);
        }

        // Auto-increment the key ID for this user
        let next_id = {
            let mut next_ids = self.next_id_map.lock().map_err(|_| DpError::CachePutFail)?;
            let id = next_ids.entry(user_id).or_insert(1);
            let current = *id;
            *id += 1;
            current
        };

        // Store the session key in the in-memory cache (and in AssetAdapter)
        let key_blob = session_key.to_vec();
        {
            let mut keys = self.session_keys.lock().map_err(|_| DpError::CachePutFail)?;
            keys.insert((user_id, next_id), key_blob);
        }

        // In OHOS, this also calls AssetAdapter::AssetPut with the key blob.
        // The asset operation writes to secure storage.
        // For this implementation, we store directly.
        // A real implementation would call:
        //   AssetAdapter::instance().put_asset(asset_tag, key_blob)?;

        *session_key_id = next_id;
        info!("SessionKeyManager put_session_key success, id: {}", next_id);
        Ok(())
    }

    /// Get a session key for the given user_id and session_key_id.
    ///
    /// The retrieved session key is written into `session_key` as a Vec<u8>.
    ///
    /// # Arguments
    /// * `user_id` - The user ID
    /// * `session_key_id` - The key ID to retrieve
    /// * `session_key` - Output parameter; will be filled with the session key data
    pub fn get_session_key(&self, user_id: u32, session_key_id: i32, session_key: &mut Vec<u8>) -> DpResult<()> {
        info!("SessionKeyManager get_session_key for user_id: {}, id: {}", user_id, session_key_id);
        self.check_inited()?;

        if session_key_id < 1 {
            error!("get_session_key: invalid session_key_id: {}", session_key_id);
            return Err(DpError::InvalidParam);
        }

        // In OHOS, this reads from AssetAdapter.
        // Look up in our in-memory cache:
        let keys = self.session_keys.lock().map_err(|_| DpError::CacheGetFail)?;
        match keys.get(&(user_id, session_key_id)) {
            Some(blob) => {
                session_key.clear();
                session_key.extend_from_slice(blob);
                Ok(())
            }
            None => {
                // Try to read from AssetAdapter (secure storage) as a fallback.
                // In the stub implementation, asset storage is not available,
                // so we return AssetNotFound.
                warn!(
                    "get_session_key: key not found in cache for user_id: {}, id: {}",
                    user_id, session_key_id
                );
                Err(DpError::AssetNotFound)
            }
        }
    }

    /// Update an existing session key.
    ///
    /// Replaces the session key data for the given (user_id, session_key_id) pair.
    ///
    /// # Arguments
    /// * `user_id` - The user ID
    /// * `session_key_id` - The key ID to update
    /// * `session_key` - The new session key data
    pub fn update_session_key(&self, user_id: u32, session_key_id: i32, session_key: &[u8]) -> DpResult<()> {
        info!("SessionKeyManager update_session_key for user_id: {}, id: {}", user_id, session_key_id);
        self.check_inited()?;

        if session_key_id < 1 {
            error!("update_session_key: invalid session_key_id: {}", session_key_id);
            return Err(DpError::InvalidParam);
        }
        if session_key.is_empty() {
            error!("update_session_key: session_key is empty");
            return Err(DpError::InvalidParam);
        }
        if session_key.len() > MAX_SESSIONKEY_SIZE {
            error!("update_session_key: session_key exceeds max size");
            return Err(DpError::ExceedMaxSize);
        }

        let mut keys = self.session_keys.lock().map_err(|_| DpError::CachePutFail)?;
        let key = (user_id, session_key_id);
        if !keys.contains_key(&key) {
            warn!(
                "update_session_key: key not found for user_id: {}, id: {}",
                user_id, session_key_id
            );
            return Err(DpError::AssetNotFound);
        }

        keys.insert(key, session_key.to_vec());

        // In OHOS, also call AssetAdapter::AssetUpdate.

        info!("SessionKeyManager update_session_key success");
        Ok(())
    }

    /// Delete a session key for the given user_id and session_key_id.
    ///
    /// # Arguments
    /// * `user_id` - The user ID
    /// * `session_key_id` - The key ID to delete
    pub fn delete_session_key(&self, user_id: u32, session_key_id: i32) -> DpResult<()> {
        info!("SessionKeyManager delete_session_key for user_id: {}, id: {}", user_id, session_key_id);
        self.check_inited()?;

        if session_key_id < 1 {
            error!("delete_session_key: invalid session_key_id: {}", session_key_id);
            return Err(DpError::InvalidParam);
        }

        let mut keys = self.session_keys.lock().map_err(|_| DpError::CacheDeleteFail)?;
        let key = (user_id, session_key_id);
        if keys.remove(&key).is_none() {
            warn!(
                "delete_session_key: key not found for user_id: {}, id: {}",
                user_id, session_key_id
            );
            return Err(DpError::AssetNotFound);
        }

        // In OHOS, also call AssetAdapter::AssetDelete.

        info!("SessionKeyManager delete_session_key success");
        Ok(())
    }
}
