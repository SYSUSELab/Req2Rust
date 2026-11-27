// Placeholder platform bridge for OHOS APIs.
// These extern declarations allow compile-time verification of bindings
// while avoiding unresolved symbol errors at check/build time.
// When linked against real OHOS libraries, these symbols will be resolved.

use std::os::raw::{c_char, c_int, c_void};

#[cfg(feature = "ohos_backend")]
extern "C" {
    /// Returns 1 if the device supports ArkData DB (vector database), 0 otherwise.
    pub fn RdbHelper_IsSupportArkDataDb() -> c_int;
    /// Returns 1 if the given tokenizer is supported by the engine, 0 otherwise.
    /// `tokenizer`: 0 = None, 1 = ICU, 2 = Custom.
    pub fn RdbHelper_IsSupportedTokenizer(tokenizer: c_int) -> c_int;
}

#[cfg(not(feature = "ohos_backend"))]
pub fn RdbHelper_IsSupportArkDataDb() -> c_int {
    0
}

#[cfg(not(feature = "ohos_backend"))]
pub fn RdbHelper_IsSupportedTokenizer(_tokenizer: c_int) -> c_int {
    0
}

#[cfg(feature = "ohos_backend")]
extern "C" {
    pub(crate) fn OHOS_Rdb_Subscribe(store_path: *const c_char, manager: *const c_void) -> c_int;
    pub(crate) fn OHOS_DistributedRdb_RegisterAutoSyncCallback(store_path: *const c_char, manager: *const c_void) -> c_int;
    pub(crate) fn OHOS_SqlStatistic_Subscribe(store_path: *const c_char, manager: *const c_void) -> c_int;
    pub(crate) fn OHOS_PerfStat_Subscribe(store_path: *const c_char, manager: *const c_void) -> c_int;
    pub(crate) fn OHOS_SqlLog_Subscribe(store_path: *const c_char, manager: *const c_void) -> c_int;
    pub(crate) fn OHOS_GetDeviceId(buf: *mut c_char, buf_size: c_int) -> c_int;
}

/// Helper to call external subscribe function and handle errors.
pub(crate) fn call_subscribe(
    func_name: &str,
    store_path: &str,
    manager: &std::sync::Arc<std::sync::Mutex<crate::observers::ObserverManager>>,
    external_fn: unsafe extern "C" fn(*const c_char, *const c_void) -> c_int,
) {
    let c_path = match std::ffi::CString::new(store_path) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("warn: {}: invalid store path", func_name);
            return;
        }
    };
    // Obtain a raw pointer from the Arc (without consuming it).
    let ptr = std::sync::Arc::as_ptr(manager) as *const c_void;
    let rc = unsafe { external_fn(c_path.as_ptr(), ptr) };
    if rc != 0 {
        eprintln!("warn: {} failed with code {}", func_name, rc);
    }
}

// Stubs for when OHOS backend feature is disabled
#[cfg(not(feature = "ohos_backend"))]
pub(crate) unsafe extern "C" fn OHOS_Rdb_Subscribe(_store_path: *const c_char, _manager: *const c_void) -> c_int { 0 }
#[cfg(not(feature = "ohos_backend"))]
pub(crate) unsafe extern "C" fn OHOS_DistributedRdb_RegisterAutoSyncCallback(_store_path: *const c_char, _manager: *const c_void) -> c_int { 0 }
#[cfg(not(feature = "ohos_backend"))]
pub(crate) unsafe extern "C" fn OHOS_SqlStatistic_Subscribe(_store_path: *const c_char, _manager: *const c_void) -> c_int { 0 }
#[cfg(not(feature = "ohos_backend"))]
pub(crate) unsafe extern "C" fn OHOS_PerfStat_Subscribe(_store_path: *const c_char, _manager: *const c_void) -> c_int { 0 }
#[cfg(not(feature = "ohos_backend"))]
pub(crate) unsafe extern "C" fn OHOS_SqlLog_Subscribe(_store_path: *const c_char, _manager: *const c_void) -> c_int { 0 }
#[cfg(not(feature = "ohos_backend"))]
pub(crate) unsafe extern "C" fn OHOS_GetDeviceId(_buf: *mut c_char, _buf_size: c_int) -> c_int { -1 }
