//! Platform abstraction utilities.
//!
//! Equivalent to `OHOS::NativeRdb::RdbPlatform`.

use std::path::Path;

/// Returns the current user ID.
pub fn get_uid() -> u32 {
    unsafe { libc::getuid() }
}

/// Creates a directory (and all parent directories).
pub fn mkdir(path: &str) -> i32 {
    let p = Path::new(path);
    match std::fs::create_dir_all(p) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

/// Returns the current thread ID.
pub fn get_thread_id() -> u64 {
    // On Linux, use gettid via libc
    #[cfg(target_os = "linux")]
    {
        unsafe { libc::gettid() as u64 }
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::thread::current().id().as_u64().unwrap_or(0)
    }
}
