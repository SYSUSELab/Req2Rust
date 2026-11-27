pub use crate::*;

// 实现令牌验证和系统应用检查。

// unit_id: unit.rust.access.token.helper.access_token_id_type
pub type AccessTokenID = u32;

pub struct AccessTokenHelper;

impl AccessTokenHelper {
    pub fn get_calling_uid(&self) -> i32 {
        unsafe { ipc_get_calling_uid() }
    }
    pub fn get_calling_pid(&self) -> i32 {
        unsafe { ipc_get_calling_pid() }
    }
    pub fn get_client_bundle_name(&self) -> String {
        crate::get_client_bundle_name()
    }
    pub fn verify_native_token(&self) -> bool {
        crate::verify_native_token()
    }
    pub fn is_system_app(&self) -> bool {
        crate::is_system_app()
    }
    pub fn check_permission(&self, perm: &str) -> bool {
        crate::check_permission(perm)
    }
    pub fn verify_permission(&self, uid: i32, perm: &str) -> Result<bool, crate::ErrCode> {
        crate::verify_permission_with_uid(uid, perm)
    }
    pub fn is_system_app_with_uid(&self, uid: i32) -> bool {
        crate::is_system_app_with_uid(uid)
    }
    pub fn verify_native_token_with_uid(&self, uid: i32) -> bool {
        crate::verify_native_token_with_uid(uid)
    }
    pub fn is_hap(&self) -> bool {
        crate::is_hap()
    }
    pub fn check_notification_controller_permission(&self) -> Result<(), crate::ErrCode> {
        crate::check_notification_controller_permission()
    }
}

pub fn is_system_app_with_uid(_uid: i32) -> bool {
    // Delegate to token-based is_system_app, ignoring the uid parameter, matching C++ AccessTokenHelper::IsSystemApp.
    is_system_app()
}

pub fn verify_native_token_with_uid(_uid: i32) -> bool {
    verify_native_token()
}

pub fn is_hap() -> bool {
    !verify_native_token() && !is_system_app()
}

pub fn get_client_bundle_name() -> String {
    let uid = get_calling_uid();
    if uid < 0 {
        return String::new();
    }
    crate::bundle_manager::get_bundle_name_by_uid(uid).unwrap_or_default()
}

pub fn get_calling_token_id() -> u32 {
    let mut token_id: u32 = 0;
    let _ret = unsafe { GetCallingTokenID(&mut token_id) };
    token_id
}

pub fn get_calling_uid() -> i32 {
    unsafe { ipc_get_calling_uid() }
}

pub fn verify_native_token() -> bool {
    let token = get_calling_token_id();
    if token == 0 { return false; }
    safe_verify_native_token(token)
}

pub fn is_system_app() -> bool {
    let full_token = get_calling_full_token_id();
    if full_token == 0 { return false; }
    is_system_app_by_full_token_id(full_token)
}

pub fn check_permission(perm: &str) -> bool {
    let token = get_calling_token_id();
    if token == 0 { return false; }
    let c_perm = std::ffi::CString::new(perm).expect("CString::new failed");
    let ret = unsafe { ohos_access_token_verify_permission(token, c_perm.as_ptr()) };
    ret == 0
}

pub fn verify_permission(perm: &str) -> bool {
    check_permission(perm)
}

pub fn verify_permission_with_uid(_uid: i32, perm: &str) -> Result<bool, crate::ErrCode> {
    // For now ignore uid and check current token
    Ok(check_permission(perm))
}

pub fn check_notification_controller_permission() -> Result<(), crate::ErrCode> {
    if check_permission("ohos.permission.NOTIFICATION_CONTROLLER") {
        Ok(())
    } else {
        Err(crate::ERR_ANS_PERMISSION_DENIED)
    }
}

// Internal glue: get self token ID via FFI.
pub fn get_self_token_id() -> u32 {
    let mut token_id: u32 = 0;
    let ret = unsafe { GetSelfTokenID(&mut token_id) };
    if ret != 0 { 0 } else { token_id }
}

// Access token type constants (from ATokenTypeEnum)
const TOKEN_HAP: i32 = 2;

// FFI functions for access token services
fn get_token_type_flag(token: AccessTokenID) -> i32 {
    unsafe { ATGetTokenTypeFlag(token) }
}

fn get_calling_full_token_id() -> u64 {
    unsafe { GetCallingFullTokenID() }
}

fn is_system_app_by_full_token_id(full_token_id: u64) -> bool {
    unsafe { ATIsSystemAppByFullTokenID(full_token_id) }
}

pub(crate) fn safe_verify_native_token(caller_token: AccessTokenID) -> bool {
    if caller_token == 0 {
        return false;
    }
    unsafe { ohos_access_token_verify_native(caller_token) }
}

pub unsafe extern "C" fn AccessTokenHelper_VerifyNativeToken(caller_token: AccessTokenID) -> bool {
    safe_verify_native_token(caller_token)
}

pub unsafe extern "C" fn AccessTokenHelper_VerifyShellToken(caller_token: AccessTokenID) -> bool {
    if caller_token == 0 { return false; }
    false
}

pub unsafe extern "C" fn AccessTokenHelper_IsDlpHap(caller_token: AccessTokenID) -> bool {
    if caller_token == 0 { return false; }
    // stubbed: actual implementation requires access token API
    false
}

pub(crate) fn safe_is_system_app() -> bool {
    let token_id = get_self_token_id();
    if token_id == 0 {
        return false;
    }
    let token_type = get_token_type_flag(token_id);
    if token_type == TOKEN_HAP {
        let full_token = get_calling_full_token_id();
        return is_system_app_by_full_token_id(full_token);
    }
    false
}

pub unsafe extern "C" fn AccessTokenHelper_IsSystemApp() -> bool {
    safe_is_system_app()
}

// Placeholder IPC skeleton FFI; real implementation is provided by OHOS linking.
extern "C" {
    fn ipc_get_calling_uid() -> i32;
    fn ipc_get_calling_pid() -> i32;
    fn ohos_access_token_verify_permission(token: AccessTokenID, permission: *const i8) -> i32;
    fn ohos_cancel_want_agent(token: u64);
    fn GetCallingTokenID(token_id: *mut u32) -> i32;
    fn GetSelfTokenID(token_id: *mut u32) -> i32;
    fn ATGetTokenTypeFlag(token: AccessTokenID) -> i32;
    fn GetCallingFullTokenID() -> u64;
    fn ATIsSystemAppByFullTokenID(fullTokenId: u64) -> bool;
    fn ohos_access_token_verify_native(token: AccessTokenID) -> bool;
}

pub fn cancel_want_agent(token: u64) {
    unsafe { ohos_cancel_want_agent(token); }
}

// Default implementations for standalone build / testing.
#[cfg(not(feature = "ohos"))]
mod default_stubs {
    #[no_mangle]
    pub unsafe extern "C" fn ipc_get_calling_uid() -> i32 { 100 } // default user id for testing
    #[no_mangle]
    pub unsafe extern "C" fn ipc_get_calling_pid() -> i32 { 0 }
    #[no_mangle]
    pub unsafe extern "C" fn ohos_access_token_verify_permission(_token: u32, _perm: *const u8) -> i32 { -1 }
    #[no_mangle]
    pub unsafe extern "C" fn ATGetTokenTypeFlag(_token: u32) -> i32 { 0 }
    #[no_mangle]
    pub unsafe extern "C" fn GetCallingFullTokenID() -> u64 { 1 }
    #[no_mangle]
    pub unsafe extern "C" fn ohos_cancel_want_agent(_token: u64) {}
}
#[cfg(feature = "ohos")]
mod default_stubs {
    // OHOS linking will provide these symbols.
}
