pub use crate::*;

/// Get the OS account local id (user id) for a given uid.
/// Calls into OsAccountManager::GetOsAccountLocalIdFromUid via FFI.
pub fn get_os_account_local_id_from_uid(uid: i32) -> Result<i32, crate::ErrCode> {
    let mut user_id: i32 = 0;
    let ret = unsafe { os_account_get_local_id_from_uid(uid, &mut user_id) };
    if ret == 0 {
        Ok(user_id)
    } else {
        Err(crate::ERR_ANS_GET_ACTIVE_USER_FAILED)
    }
}

/// Check if a user exists via OsAccountManagerHelper.
pub fn check_user_exists(user_id: i32) -> Result<bool, crate::ErrCode> {
    // TODO: implement real OS account check via OsAccountManagerHelper
    Ok(true)
}

/// Check user id parameters: allow SUBSCRIBE_USER_INIT (-1), otherwise verify user exists.
pub fn check_user_id_params(user_id: i32) -> Result<(), crate::ErrCode> {
    if user_id == crate::SUBSCRIBE_USER_INIT {
        return Ok(());
    }
    if !check_user_exists(user_id)? {
        return Err(crate::ERROR_USER_NOT_EXIST);
    }
    Ok(())
}


/// Get the current active user ID via OsAccountManagerHelper.
pub fn get_current_active_user_id() -> Result<i32, crate::ErrCode> {
    let mut user_id: i32 = 0;
    let ret = unsafe { os_account_get_current_active_user_id(&mut user_id) };
    if ret == 0 {
        Ok(user_id)
    } else {
        Err(crate::ERR_ANS_GET_ACTIVE_USER_FAILED)
    }
}

extern "C" {
    fn os_account_get_local_id_from_uid(uid: i32, user_id: *mut i32) -> i32;
    fn os_account_get_current_active_user_id(user_id: *mut i32) -> i32;
    fn os_account_get_current_calling_user_id(user_id: *mut i32) -> i32;
    fn os_account_is_verified(user_id: i32, verified: *mut i32) -> i32;
}

/// Get the current calling user ID via OsAccountManagerHelper.
pub fn get_current_calling_user_id() -> Result<i32, crate::ErrCode> {
    let mut user_id: i32 = 0;
    let ret = unsafe { os_account_get_current_calling_user_id(&mut user_id) };
    if ret == 0 {
        Ok(user_id)
    } else {
        Err(crate::ERR_ANS_GET_ACTIVE_USER_FAILED)
    }
}

/// Check if the OS account for the given user is verified.
pub fn is_account_verified(user_id: i32) -> Result<bool, crate::ErrCode> {
    let mut verified: i32 = 0;
    let ret = unsafe { os_account_is_verified(user_id, &mut verified) };
    if ret == 0 {
        Ok(verified != 0)
    } else {
        Err(crate::ERR_ANS_GET_ACTIVE_USER_FAILED)
    }
}

// Default stubs for standalone build.
#[cfg(not(feature = "ohos"))]
mod default_stubs {
    #[no_mangle]
    pub unsafe extern "C" fn os_account_get_local_id_from_uid(_uid: i32, user_id: *mut i32) -> i32 {
        unsafe { *user_id = 0; }
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn os_account_get_current_active_user_id(user_id: *mut i32) -> i32 {
        unsafe { *user_id = 100; }
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn os_account_get_current_calling_user_id(user_id: *mut i32) -> i32 {
        unsafe { *user_id = 100; }
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn os_account_is_verified(_user_id: i32, verified: *mut i32) -> i32 {
        unsafe { *verified = 1; } // default verified
        0
    }
}
#[cfg(feature = "ohos")]
mod default_stubs {}
