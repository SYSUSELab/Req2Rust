// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: multi_user_manager.h / multi_user_manager.cpp
//
// MultiUserManager singleton — manages multi-user operations.

use std::sync::Mutex;

use log::{info, warn, error, debug};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

static INSTANCE: OnceCell<MultiUserManager> = OnceCell::new();

/// Manages multi-user operations.
///
/// Tracks the current foreground user ID for multi-user support.
/// In OHOS, this delegates to AccountManager / OsAccount to get the OS account
/// local ID from a Linux UID.
pub struct MultiUserManager {
    /// Initialization flag
    is_inited: Mutex<bool>,
    /// The current foreground user ID. Defaults to 0 (primary user) or -1 (not set).
    current_foreground_user_id: Mutex<i32>,
}

impl MultiUserManager {
    /// Create a new MultiUserManager instance
    pub fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            current_foreground_user_id: Mutex::new(DEFAULT_USER_ID),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static MultiUserManager {
        INSTANCE.get_or_init(|| MultiUserManager::new())
    }

    /// Initialize the manager.
    ///
    /// In OHOS, subscribes to OsAccount events to track user switches.
    /// Sets up the current foreground user ID from the active OS account.
    pub fn init(&self) -> DpResult<()> {
        info!("MultiUserManager init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::MultiUserManagerInitFail)?;
            if *inited {
                warn!("MultiUserManager already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // In OHOS: subscribes to COMMON_EVENT_USER_SWITCHED via CommonEventManager
        // to track the current foreground user. For the stub, we default to 0.
        {
            let mut user_id = self.current_foreground_user_id.lock()
                .map_err(|_| DpError::MultiUserManagerInitFail)?;
            *user_id = 0;
        }

        info!("MultiUserManager init success, current_foreground_user_id: 0");
        Ok(())
    }

    /// Uninitialize the manager.
    ///
    /// Unsubscribes from OsAccount events and resets state.
    pub fn uninit(&self) -> DpResult<()> {
        info!("MultiUserManager uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::MultiUserManagerUninitFail)?;
            if !*inited {
                warn!("MultiUserManager not initialized");
                return Ok(());
            }
            *inited = false;
        }
        {
            let mut user_id = self.current_foreground_user_id.lock()
                .map_err(|_| DpError::MultiUserManagerUninitFail)?;
            *user_id = DEFAULT_USER_ID;
        }
        info!("MultiUserManager uninit success");
        Ok(())
    }

    /// Check initialization status
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::MultiUserManagerInitFail)?;
        if !*inited {
            error!("MultiUserManager not initialized");
            return Err(DpError::MultiUserManagerInitFail);
        }
        Ok(())
    }

    /// Set the current foreground user ID.
    ///
    /// Called when the foreground user changes (user switch event).
    /// Updates the tracked user ID so other components can query it.
    ///
    /// # Arguments
    /// * `user_id` - The new foreground user ID (non-negative)
    pub fn set_current_foreground_user_id(&self, user_id: i32) -> DpResult<()> {
        info!("MultiUserManager set_current_foreground_user_id: {}", user_id);
        self.check_inited()?;

        if user_id < 0 {
            error!("set_current_foreground_user_id: invalid user_id: {}", user_id);
            return Err(DpError::InvalidUserId);
        }

        let mut cur = self.current_foreground_user_id.lock()
            .map_err(|_| DpError::MultiUserManagerInitFail)?;
        *cur = user_id;

        info!("MultiUserManager set_current_foreground_user_id success: {}", user_id);
        Ok(())
    }

    /// Get the current foreground user ID.
    ///
    /// Returns the user ID of the currently active foreground user.
    /// Returns -1 if not set or uninitialized.
    pub fn get_current_foreground_user_id(&self) -> i32 {
        debug!("MultiUserManager get_current_foreground_user_id");
        match self.check_inited() {
            Ok(()) => {
                match self.current_foreground_user_id.lock() {
                    Ok(id) => *id,
                    Err(_) => {
                        error!("get_current_foreground_user_id: lock failed");
                        DEFAULT_USER_ID
                    }
                }
            }
            Err(_) => {
                warn!("get_current_foreground_user_id: not initialized");
                DEFAULT_USER_ID
            }
        }
    }

    /// Get the OS account local ID from a Linux UID.
    ///
    /// In OHOS, this calls OsAccountManager::GetOsAccountLocalIdFromUid().
    /// The OS account local ID is used to identify which user a process belongs to
    /// in a multi-user environment.
    ///
    /// # Arguments
    /// * `uid` - The Linux UID to resolve
    ///
    /// # Returns
    /// The OS account local ID, or -1 (DEFAULT_USER_ID) on failure.
    pub fn get_os_account_local_id_from_uid(&self, uid: i32) -> i32 {
        debug!("MultiUserManager get_os_account_local_id_from_uid uid: {}", uid);

        if uid < 0 {
            error!("get_os_account_local_id_from_uid: invalid uid: {}", uid);
            return DEFAULT_USER_ID;
        }

        // In OHOS: calls OsAccountManager::GetOsAccountLocalIdFromUid(uid).
        //
        // The OsAccount subsystem maintains a mapping from Linux UID ranges
        // to OS account local IDs. For example, UID 1000 may map to the
        // primary user (local ID 0), while UID 1001000 maps to user 1.
        //
        // For the stub implementation, we use a simple heuristic:
        // UIDs in the range [0, 100000) map to local ID 0 (primary/system user).
        // UIDs >= 100000 map to local ID = (uid / 100000) (user-specific range).

        let local_id = if uid < 100000 {
            0 // System/primary user
        } else {
            uid / 100000 // User-specific range
        };

        debug!(
            "get_os_account_local_id_from_uid uid: {} -> local_id: {}",
            uid, local_id
        );
        local_id
    }
}
