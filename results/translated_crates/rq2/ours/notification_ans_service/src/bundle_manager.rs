pub use crate::*;

pub fn get_bundle_option_for_token(token_id: u32) -> Option<crate::NotificationBundleOption> {
    // TODO: real implementation
    None
}

/// Get the default uid for a given bundle and user id.
/// In production, calls into BundleManagerHelper::GetDefaultUidByBundleAndUser.
pub fn get_default_uid_by_bundle_and_user(bundle_name: &str, user_id: i32) -> Result<i32, crate::ErrCode> {
    let mut uid: i32 = 0;
    let ptr = bundle_name.as_ptr() as *const u8;
    let len = bundle_name.len();
    let ret = unsafe { bundle_manager_get_default_uid(ptr, len, user_id, &mut uid) };
    if ret == 0 && uid >= 0 {
        Ok(uid)
    } else if ret == 0 {
        Err(crate::ERR_ANS_INVALID_UID)
    } else {
        Err(ret)
    }
}

pub fn generate_valid_bundle_option(bundle: &crate::NotificationBundleOption) -> Option<crate::NotificationBundleOption> {
    if bundle.bundle_name.is_empty() {
        return None;
    }
    let mut resolved = bundle.clone();
    if resolved.uid == crate::DEFAULT_UID {
        let user_id = crate::os_account_helper::get_current_active_user_id().unwrap_or(100);
        if let Ok(uid) = get_default_uid_by_bundle_and_user(&resolved.bundle_name, user_id) {
            resolved.uid = uid;
        } else {
            return None;
        }
    }
    Some(resolved)
}

pub fn is_system_app_by_uid(uid: i32) -> bool {
    unsafe { bundle_manager_check_is_system_app_by_uid(uid) }
}

pub fn get_bundle_name_by_uid(uid: i32) -> Option<String> {
    let mut buf = vec![0u8; 256];
    let ret = unsafe { bundle_manager_get_bundle_name_by_uid(uid, buf.as_mut_ptr(), buf.len() as i32) };
    if ret == 0 {
        let c_str = std::ffi::CStr::from_bytes_until_nul(&buf).ok()?;
        Some(c_str.to_string_lossy().into_owned())
    } else {
        None
    }
}

pub fn get_app_index_by_uid(uid: i32) -> i32 {
    unsafe { bundle_manager_get_app_index_by_uid(uid) }
}

pub fn get_distributed_enable_in_application_info(_bundle: &crate::NotificationBundleOption) -> bool {
    // TODO: query BundleManager to read the app's distributed enable flag.
    // For now, assume all apps are allowed; a real implementation should call GetApplicationInfo.
    true
}

const API_COMPATIBILITY_THRESHOLD: i32 = 9;

pub fn check_api_compatibility(bundle: &crate::NotificationBundleOption) -> bool {
    let user_id = crate::os_account_helper::get_current_active_user_id().unwrap_or(100);
    let uid = match get_default_uid_by_bundle_and_user(&bundle.bundle_name, user_id) {
        Ok(u) => u,
        Err(_) => return false,
    };
    let mut version: i32 = 0;
    let ptr = bundle.bundle_name.as_ptr() as *const u8;
    let len = bundle.bundle_name.len();
    let ret = unsafe { bundle_manager_get_api_target_version(ptr, len, uid, &mut version) };
    if ret != 0 {
        return false;
    }
    version >= API_COMPATIBILITY_THRESHOLD
}

extern "C" {
    fn bundle_manager_get_default_uid(
        bundle_name: *const u8,
        name_len: usize,
        user_id: i32,
        uid: *mut i32,
    ) -> i32;
    fn bundle_manager_check_is_system_app_by_uid(uid: i32) -> bool;
    fn bundle_manager_get_bundle_name_by_uid(uid: i32, name: *mut u8, max_len: i32) -> i32;
    fn bundle_manager_get_app_index_by_uid(uid: i32) -> i32;
    fn bundle_manager_get_api_target_version(
        bundle_name: *const u8,
        name_len: usize,
        uid: i32,
        version: *mut i32,
    ) -> i32;
}

#[cfg(not(feature = "ohos"))]
mod default_stubs {
    #[no_mangle]
    pub unsafe extern "C" fn bundle_manager_get_default_uid(
        _bundle_name: *const u8,
        _name_len: usize,
        _user_id: i32,
        uid: *mut i32,
    ) -> i32 {
        if _name_len > 0 {
            unsafe { *uid = 100; }
            0
        } else {
            unsafe { *uid = -1; }
            -1
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn bundle_manager_check_is_system_app_by_uid(uid: i32) -> bool {
        uid == 100
    }
    #[no_mangle]
    pub unsafe extern "C" fn bundle_manager_get_bundle_name_by_uid(uid: i32, name: *mut u8, max_len: i32) -> i32 {
        let bundle_name: &[u8] = if uid == 100 { b"com.example.test\0" } else { b"\0" };
        let len = (bundle_name.len() as i32).min(max_len);
        if len > 0 {
            unsafe { std::ptr::copy_nonoverlapping(bundle_name.as_ptr(), name, len as usize); }
        }
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn bundle_manager_get_app_index_by_uid(_uid: i32) -> i32 {
        0
    }
    #[no_mangle]
    pub unsafe extern "C" fn bundle_manager_get_api_target_version(
        _bundle_name: *const u8,
        _name_len: usize,
        _uid: i32,
        version: *mut i32,
    ) -> i32 {
        unsafe { *version = 9; }
        0
    }
}
#[cfg(feature = "ohos")]
mod default_stubs {
    // OHOS linking provides the real symbol.
}
