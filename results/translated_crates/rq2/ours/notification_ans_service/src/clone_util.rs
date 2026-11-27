pub use crate::*;

extern "C" {
    fn GetCurrentActiveUserId(user_id: *mut i32) -> i32;
}


use crate::bundle_manager;
use crate::ErrCode;

pub struct NotificationCloneUtil;

impl NotificationCloneUtil {
    /// Returns the currently active user id.
    /// Calls OsAccountManagerHelper::GetInstance().GetCurrentActiveUserId via FFI.
    /// Falls back to MAIN_USER_ID (100) if FFI fails.
    pub fn get_active_user_id() -> i32 {
        const MAIN_USER_ID: i32 = 100;
        let mut user_id: i32 = MAIN_USER_ID;
        let ret = unsafe { GetCurrentActiveUserId(&mut user_id) };
        if ret != 0 {
            user_id = MAIN_USER_ID;
        }
        user_id
    }

    /// Returns the uid for the given bundle name, user id, and app index.
    /// In production, calls BundleManagerHelper::GetDefaultUidByBundleName.
    /// For now, app_index is ignored; we fall back to the two-parameter version.
    pub fn get_bundle_uid(bundle_name: &str, user_id: i32, _app_index: i32) -> i32 {
        match bundle_manager::get_default_uid_by_bundle_and_user(bundle_name, user_id) {
            Ok(uid) if uid >= 0 => uid,
            _ => -1,
        }
    }
}

#[cfg(not(feature = "ohos"))]
mod stubs {
    #[no_mangle]
    pub unsafe extern "C" fn GetCurrentActiveUserId(user_id: *mut i32) -> i32 {
        unsafe { *user_id = 100; }
        0
    }
}
