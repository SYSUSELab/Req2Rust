// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: permission_manager.h / permission_manager.cpp
//
// PermissionManager singleton — checks caller permissions.

use std::sync::Mutex;

use log::{info, warn, error, debug};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

static INSTANCE: OnceCell<PermissionManager> = OnceCell::new();

/// Known trust permission strings (ACL-related permissions).
/// These require higher privilege — typically only system services can call them.
const TRUST_PERMISSIONS: &[&str] = &[
    PUT_ACCESS_CONTROL_PROFILE,
    UPDATE_ACCESS_CONTROL_PROFILE,
    GET_TRUST_DEVICE_PROFILE,
    GET_ALL_TRUST_DEVICE_PROFILE,
    GET_ACCESS_CONTROL_PROFILE,
    GET_ALL_ACCESS_CONTROL_PROFILE,
    GET_ALL_ACL_INCLUDE_LNN_ACL,
    DELETE_ACCESS_CONTROL_PROFILE,
    PUT_SESSION_KEY,
    GET_SESSION_KEY,
    UPDATE_SESSION_KEY,
    DELETE_SESSION_KEY,
    PUT_ALL_TRUSTED_DEVICES,
];

/// Known regular caller permissions.
/// These are required for general device profile operations.
const CALLER_PERMISSIONS: &[&str] = &[
    "ohos.permission.DISTRIBUTED_DATASYNC",
    "ohos.permission.ACCESS_SERVICE_DM",
];

/// Checks caller permissions for device profile operations.
///
/// In OHOS, this delegates to AccessTokenKit to verify the caller process
/// holds the required permissions. For this stub implementation, we check
/// against known permission strings and always allow by default.
pub struct PermissionManager {
    /// Initialization flag
    is_inited: Mutex<bool>,
    /// Flag to simulate permission checks (when true, all checks pass)
    allow_all: Mutex<bool>,
}

impl PermissionManager {
    /// Create a new PermissionManager instance
    pub fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            allow_all: Mutex::new(true),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static PermissionManager {
        INSTANCE.get_or_init(|| PermissionManager::new())
    }

    /// Initialize the permission manager.
    ///
    /// In OHOS, this would initialize the AccessTokenKit subsystem.
    pub fn init(&self) -> DpResult<()> {
        info!("PermissionManager init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DeviceManagerInitFail)?;
            if *inited {
                warn!("PermissionManager already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // In OHOS: initializes AccessTokenKit for permission verification.
        // AccessTokenKit is a system service that checks the caller's token.
        // For the stub, we default to allowing all checks.

        info!("PermissionManager init success");
        Ok(())
    }

    /// Uninitialize the permission manager.
    pub fn uninit(&self) -> DpResult<()> {
        info!("PermissionManager uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DeviceManagerUninitFail)?;
            if !*inited {
                warn!("PermissionManager not initialized");
                return Ok(());
            }
            *inited = false;
        }
        info!("PermissionManager uninit success");
        Ok(())
    }

    /// Check initialization status
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::DeviceManagerInitFail)?;
        if !*inited {
            error!("PermissionManager not initialized");
            return Err(DpError::DeviceManagerInitFail);
        }
        Ok(())
    }

    /// Check if the caller holds the specified trust permission.
    ///
    /// Trust permissions are higher-privilege permissions (ACL operations).
    /// In OHOS, this calls AccessTokenKit::VerifyAccessToken() to check
    /// if the caller's token has the given permission.
    ///
    /// # Arguments
    /// * `permission` - The permission string to check (e.g., PUT_ACCESS_CONTROL_PROFILE)
    ///
    /// # Returns
    /// true if the caller has the permission, false otherwise.
    pub fn is_caller_trust(&self, permission: &str) -> bool {
        debug!("PermissionManager is_caller_trust permission: {}", permission);

        // Check init, but don't fail — default to denying if uninitialized
        if self.check_inited().is_err() {
            warn!("PermissionManager not initialized, denying trust check");
            return false;
        }

        // In OHOS: calls AccessTokenKit::VerifyAccessToken(callerToken, permission).
        //
        // AccessTokenKit checks the calling process's access token against the
        // system's permission policy. Trust permissions are typically granted
        // only to system services and privileged applications.
        //
        // For the stub, we check if the permission is a known trust permission
        // and if allow_all mode is enabled.

        if !TRUST_PERMISSIONS.contains(&permission) {
            warn!("is_caller_trust: unknown trust permission: {}", permission);
            return false;
        }

        let allow = self.allow_all.lock().unwrap_or_else(|e| {
            error!("is_caller_trust: lock failed: {:?}", e);
            e.into_inner()
        });

        if *allow {
            debug!("is_caller_trust: permission granted (allow_all mode)");
            true
        } else {
            // In strict mode, simulate an access token check.
            // For a complete implementation, this would call into the system
            // access token manager.
            warn!("is_caller_trust: permission denied (strict mode): {}", permission);
            false
        }
    }

    /// Check if the caller has regular caller permission.
    ///
    /// Regular caller permissions are required for general device profile
    /// operations (put, get, delete device/service/characteristic profiles).
    ///
    /// In OHOS, this calls AccessTokenKit::VerifyAccessToken() for
    /// the DISTRIBUTED_DATASYNC permission.
    ///
    /// # Returns
    /// true if the caller has the required permissions.
    pub fn check_caller_permission(&self) -> bool {
        debug!("PermissionManager check_caller_permission");

        if self.check_inited().is_err() {
            warn!("PermissionManager not initialized, denying caller check");
            return false;
        }

        // In OHOS: checks if caller has DISTRIBUTED_DATASYNC or ACCESS_SERVICE_DM permission.
        // These permissions are granted to apps that need distributed data sync.

        let allow = self.allow_all.lock().unwrap_or_else(|e| {
            error!("check_caller_permission: lock failed: {:?}", e);
            e.into_inner()
        });

        if *allow {
            debug!("check_caller_permission: permission granted (allow_all mode)");
            true
        } else {
            // In strict mode, verify that the caller has at least one of the
            // required permissions.
            // For a complete implementation, this would call AccessTokenKit.
            warn!("check_caller_permission: permission denied (strict mode)");
            false
        }
    }

    /// Check if the caller has sync permission.
    ///
    /// Sync operations require additional permission beyond the regular caller check.
    /// In OHOS, sync permission is verified via a specific system permission check.
    ///
    /// # Returns
    /// true if the caller has sync permission.
    pub fn check_caller_sync_permission(&self) -> bool {
        debug!("PermissionManager check_caller_sync_permission");

        if self.check_inited().is_err() {
            warn!("PermissionManager not initialized, denying sync check");
            return false;
        }

        // In OHOS: sync permission is typically checked via:
        //   AccessTokenKit::VerifyAccessToken(callerToken, "ohos.permission.DISTRIBUTED_DATASYNC")
        // which requires system-level distributed data sync permission.

        let allow = self.allow_all.lock().unwrap_or_else(|e| {
            error!("check_caller_sync_permission: lock failed: {:?}", e);
            e.into_inner()
        });

        if *allow {
            debug!("check_caller_sync_permission: permission granted (allow_all mode)");
            true
        } else {
            warn!("check_caller_sync_permission: permission denied (strict mode)");
            false
        }
    }
}
