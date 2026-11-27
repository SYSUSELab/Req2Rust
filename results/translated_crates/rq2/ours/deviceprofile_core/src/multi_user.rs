pub use crate::*;

// 缓存前台用户 ID，提供查询/设置接口，响应账户切换和移除事件，并实现外部 C ABI 函数 MultiUserManager_UnInit。

use crate::ProfileError;
use std::sync::Mutex;


// unit_id: unit.rust.multi.user.struct
// description: 定义 MultiUserManager 结构体，包含前台用户 ID 缓存和用户变更监听器。
// requirements_refs: requirements://core/files/src_multiusermanager_multi_user_manager_cpp, requirements://core/files/include_multiusermanager_multi_user_manager_h
// BEGIN GENERATED BODY unit.rust.multi.user.struct
pub struct MultiUserManager {
    foreground_user_id: Mutex<i32>,
    user_change_listener: Mutex<Option<Box<dyn Fn(i32, i32) + Send + Sync>>>,
}
// END GENERATED BODY unit.rust.multi.user.struct

// unit_id: unit.rust.multi.user.instance
// description: 返回 MultiUserManager 的全局单例引用，使用 OnceLock 保证线程安全且仅初始化一次。
// requirements_refs: requirements://core/files/src_multiusermanager_multi_user_manager_cpp
// BEGIN GENERATED BODY unit.rust.multi.user.instance
impl MultiUserManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<MultiUserManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| {
            MultiUserManager {
                foreground_user_id: Mutex::new(-1),
                user_change_listener: Mutex::new(None),
            }
        })
    }
}
// END GENERATED BODY unit.rust.multi.user.instance

// unit_id: unit.rust.multi.user.helper_fetch_os_fg
// description: 内部辅助函数：尝试从 OS 账户子系统获取当前前台用户 ID。若调用失败或返回默认值，则返回 DEFAULT_USER_ID。
// BEGIN GENERATED BODY unit.rust.multi.user.helper_fetch_os_fg
fn fetch_foreground_user_id_from_os() -> i32 {
    let default_user_id = crate::DEFAULT_USER_ID;
    let mut id: i32 = default_user_id;
    extern "C" {
        fn GetForegroundOsAccountLocalId(id: *mut i32) -> i32;
    }
    let ret = unsafe { GetForegroundOsAccountLocalId(&mut id) };
    if ret != 0 || id == default_user_id {
        eprintln!("[MultiUser] Failed to fetch foreground user ID from OS, ret={}, id={}", ret, id);
        return default_user_id;
    }
    id
}
// END GENERATED BODY unit.rust.multi.user.helper_fetch_os_fg

// unit_id: unit.rust.multi.user.init
// description: 初始化 MultiUserManager 实例：从 OS 查询当前前台用户 ID，并设置缓存。即使查询失败，也继续执行并返回 Ok。
// calls: unit.rust.multi.user.helper_fetch_os_fg, unit.rust.multi.user.set_fg
// requirements_refs: requirements://core/files/src_multiusermanager_multi_user_manager_cpp
// BEGIN GENERATED BODY unit.rust.multi.user.init
impl MultiUserManager {
    pub fn init(&self) -> Result<(), ProfileError> {
        let default_user_id = crate::DEFAULT_USER_ID;
        let id = fetch_foreground_user_id_from_os();
        if id == default_user_id {
            eprintln!("[WARN] Failed to retrieve valid foreground user ID, defaulting to -1");
        }
        self.set_current_foreground_user_id(id);
        Ok(())
    }
}
// END GENERATED BODY unit.rust.multi.user.init

// unit_id: unit.rust.multi.user.set_fg
// description: 更新前台用户 ID 缓存，如果监听器已设置，则通知监听器用户 ID 变更（新旧值）。
// requirements_refs: requirements://core/files/src_multiusermanager_multi_user_manager_cpp
// BEGIN GENERATED BODY unit.rust.multi.user.set_fg
impl MultiUserManager {
    pub fn set_current_foreground_user_id(&self, user_id: i32) {
        let old = {
            let mut fg = self.foreground_user_id.lock().unwrap();
            let previous = *fg;
            *fg = user_id;
            previous
        };
        let listener = self.user_change_listener.lock().unwrap();
        if let Some(ref cb) = *listener {
            cb(old, user_id);
        }
    }

    pub fn set_user_change_listener(&self, listener: Box<dyn Fn(i32, i32) + Send + Sync + 'static>) {
        let mut guard = self.user_change_listener.lock().unwrap();
        *guard = Some(listener);
    }
}
// END GENERATED BODY unit.rust.multi.user.set_fg

// unit_id: unit.rust.multi.user.get_fg
// description: 返回缓存的前台用户 ID。如果缓存为默认值，尝试从 OS 惰性获取，成功则更新缓存（不触发监听器通知）。
// calls: unit.rust.multi.user.helper_fetch_os_fg
// requirements_refs: requirements://core/files/src_multiusermanager_multi_user_manager_cpp
// BEGIN GENERATED BODY unit.rust.multi.user.get_fg
impl MultiUserManager {
    pub fn get_current_foreground_user_id(&self) -> i32 {
        let default_user_id = crate::DEFAULT_USER_ID;
        let mut guard = self.foreground_user_id.lock().unwrap();
        let mut cached = *guard;
        if cached == default_user_id {
            let new_id = fetch_foreground_user_id_from_os();
            if new_id != default_user_id {
                *guard = new_id;
                cached = new_id;
            }
        }
        cached
    }
}
// END GENERATED BODY unit.rust.multi.user.get_fg

// unit_id: unit.rust.multi.user.get_ohos_account
// description: 根据用户 ID 获取 Ohos 账户 ID。在 lite 平台上直接返回空字符串；在非 lite 平台上，如果启用了 OS 账户模块，则调用外部 FFI 获取分布式账户信息，失败返回空字符串。
// requirements_refs: requirements://core/files/src_multiusermanager_multi_user_manager_cpp, requirements://core/files/include_multiusermanager_multi_user_manager_h
// BEGIN GENERATED BODY unit.rust.multi.user.get_ohos_account
impl crate::MultiUserManager {
    #[cfg(feature = "lite_device")]
    pub fn get_ohos_account_id_by_user_id(&self, _user_id: i32) -> String {
        String::new()
    }

    #[cfg(all(not(feature = "lite_device"), feature = "os_account_part"))]
    pub fn get_ohos_account_id_by_user_id(&self, user_id: i32) -> String {
        extern "C" {
            fn get_os_account_distributed_info(user_id: i32) -> *const std::ffi::c_char;
        }

        let ptr = unsafe { get_os_account_distributed_info(user_id) };
        if ptr.is_null() {
            eprintln!(
                "Error: get_os_account_distributed_info returned null for user_id: {}",
                user_id
            );
            return String::new();
        }
        let c_str = unsafe { std::ffi::CStr::from_ptr(ptr) };
        let uid = match c_str.to_str() {
            Ok(s) => s.to_owned(),
            Err(_) => {
                eprintln!(
                    "Error: invalid UTF-8 in OS account info for user_id: {}",
                    user_id
                );
                return String::new();
            }
        };
        if uid.is_empty() || uid == "ohosAnonymousUid" {
            eprintln!(
                "Warning: OS account uid is empty or anonymous for user_id: {}",
                user_id
            );
            return String::new();
        }
        uid
    }

    #[cfg(all(not(feature = "lite_device"), not(feature = "os_account_part")))]
    pub fn get_ohos_account_id_by_user_id(&self, _user_id: i32) -> String {
        String::new()
    }
}
// END GENERATED BODY unit.rust.multi.user.get_ohos_account

// unit_id: unit.rust.multi.user.uninit
// description: C ABI 反初始化函数：获取全局单例，重置前台用户 ID 为默认值，清除用户变更监听器，返回 0 表示成功。
// calls: unit.rust.multi.user.instance
// requirements_refs: requirements://core/files/src_multiusermanager_multi_user_manager_cpp, requirements://core/files/include_multiusermanager_multi_user_manager_h, requirements://core/interfaces/if_include_multiusermanager_multi_user_manager_h_function_multiusermanager_uninit_34
// BEGIN GENERATED BODY unit.rust.multi.user.uninit
pub extern "C" fn MultiUserManager_UnInit() -> i32 {
    let default_user_id = crate::DEFAULT_USER_ID;
    let manager = crate::multi_user::MultiUserManager::instance();
    {
        let mut fg = manager.foreground_user_id.lock().unwrap();
        *fg = default_user_id;
    }
    {
        let mut listener = manager.user_change_listener.lock().unwrap();
        *listener = None;
    }
    0
}
// END GENERATED BODY unit.rust.multi.user.uninit
