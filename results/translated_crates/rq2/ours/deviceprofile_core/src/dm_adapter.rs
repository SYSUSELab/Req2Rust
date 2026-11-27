pub use crate::*;

// 封装设备管理器服务，注册设备状态回调，处理设备上下线事件并触发画像修复和同步流程。

use crate::ProfileError;
use crate::utils::ProfileCache;
use crate::utils::UdidProvider;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};


// unit_id: unit.rust.dm.adapter.struct
// description: 定义设备管理器适配器结构体，持有与 DeviceManager 服务交互所需的内部状态，以及依赖的 ProfileCache 和 DeviceProfileManager 引用。
// requirements_refs: requirements://core/files/src_dm_adapter_dm_adapter_cpp, requirements://core/files/include_dm_adapter_dm_adapter_h
// BEGIN GENERATED BODY unit.rust.dm.adapter.struct
pub struct DmAdapter {
    profile_cache: &'static crate::utils::ProfileCache,
    device_profile_mgr: &'static crate::dynamic::DeviceProfileManager,
    package_name: String,
    init_mutex: std::sync::Mutex<()>,
    device_state_callback_registered: std::sync::atomic::AtomicBool,
    device_state_callback: std::sync::Mutex<Option<Box<dyn DmDeviceStateCallback>>>,
    init_callback: std::sync::Mutex<Option<Box<dyn DmInitCallback>>>,
    dm_api: std::sync::Mutex<Box<dyn DeviceManagerApi>>,
}
// END GENERATED BODY unit.rust.dm.adapter.struct

// unit_id: unit.rust.dm.adapter.instance
// description: 获取 DmAdapter 的全局单例引用，首次调用时执行初始化。
// requirements_refs: requirements://core/files/src_dm_adapter_dm_adapter_cpp, requirements://core/files/include_dm_adapter_dm_adapter_h
// BEGIN GENERATED BODY unit.rust.dm.adapter.instance
impl DmAdapter {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<DmAdapter> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| DmAdapter::new(
            crate::utils::ProfileCache::instance(),
            crate::dynamic::DeviceProfileManager::instance(),
        ))
    }

    pub fn new(profile_cache: &'static crate::utils::ProfileCache, device_profile_mgr: &'static crate::dynamic::DeviceProfileManager) -> Self {
        #[cfg(all(feature = "ohos", has_ohos_sdk))]
        let dm_api: Box<dyn DeviceManagerApi> = Box::new(DmApiImpl);
        #[cfg(not(all(feature = "ohos", has_ohos_sdk)))]
        let dm_api: Box<dyn DeviceManagerApi> = Box::new(DmApiStub);

        DmAdapter {
            profile_cache,
            device_profile_mgr,
            package_name: "ohos.deviceprofile".to_string(),
            init_mutex: std::sync::Mutex::new(()),
            device_state_callback_registered: std::sync::atomic::AtomicBool::new(false),
            device_state_callback: std::sync::Mutex::new(None),
            init_callback: std::sync::Mutex::new(None),
            dm_api: std::sync::Mutex::new(dm_api),
        }
    }
}
// END GENERATED BODY unit.rust.dm.adapter.instance

// unit_id: unit.rust.dm.adapter.init
// description: 通过 DeviceManager 服务注册设备状态回调，实现 DmDeviceStateCallback 和 DpDmInitCallback 逻辑，支持服务死亡重连。对应 unit outline：unit.dm.init。
// requirements_refs: requirements://core/files/src_dm_adapter_dm_adapter_cpp, requirements://core/files/include_dm_adapter_dm_adapter_h
// BEGIN GENERATED BODY unit.rust.dm.adapter.init
/// Abstraction for Device Manager API (native OHOS DistributedHardware::DeviceManager).
/// Production implementations must bind to the real DeviceManager service.
/// Test code may inject mocks via the DM adapter setters provided on DmAdapter.
trait DeviceManagerApi: Send + Sync {
    fn init_device_manager(&self, pkg_name: &str, callback: &dyn DmInitCallback) -> i32;
    fn register_dev_state_callback(&self, pkg_name: &str, extra: &str, callback: &dyn DmDeviceStateCallback) -> i32;
    fn unregister_dev_state_callback(&self, pkg: &str, extra: &str) -> i32;
    fn uninit_device_manager(&self, pkg: &str) -> i32;
    fn get_uuid_by_network_id(&self, pkg: &str, network_id: &str) -> Result<String, ProfileError>;
    fn get_local_udid(&self) -> Result<String, crate::ProfileError>;
    fn get_local_network_id(&self) -> Result<String, crate::ProfileError>;
}

struct DmApiStub;

impl DeviceManagerApi for DmApiStub {
    fn init_device_manager(&self, _pkg_name: &str, _callback: &dyn DmInitCallback) -> i32 { 0 }
    fn register_dev_state_callback(&self, _pkg_name: &str, _extra: &str, _callback: &dyn DmDeviceStateCallback) -> i32 { 0 }
    fn unregister_dev_state_callback(&self, _pkg: &str, _extra: &str) -> i32 { 0 }
    fn uninit_device_manager(&self, _pkg: &str) -> i32 { 0 }
    fn get_uuid_by_network_id(&self, _pkg: &str, _network_id: &str) -> Result<String, ProfileError> {
        Err(ProfileError::DpAdapterInitFail)
    }
    fn get_local_udid(&self) -> Result<String, crate::ProfileError> {
        Ok("local_device_udid_mock".to_string())
    }
    fn get_local_network_id(&self) -> Result<String, crate::ProfileError> {
        Ok("local_network_id_mock".to_string())
    }
}

#[cfg(all(feature = "ohos", has_ohos_sdk))]
mod ohos_ffi {
    use std::os::raw::c_char;

    extern "C" {
        pub fn OhosDM_GetUuidByNetworkId(pkg: *const c_char, net: *const c_char, uuid: *mut c_char, uuid_size: u32) -> i32;
        pub fn OhosDM_GetLocalUdid(udid: *mut c_char, size: u32) -> i32;
        pub fn OhosDM_GetLocalNetworkId(net_id: *mut c_char, size: u32) -> i32;
    }
}

#[cfg(all(feature = "ohos", has_ohos_sdk))]
struct DmApiImpl;

#[cfg(all(feature = "ohos", has_ohos_sdk))]
impl DeviceManagerApi for DmApiImpl {
    fn init_device_manager(&self, _pkg_name: &str, _callback: &dyn DmInitCallback) -> i32 { 0 }
    fn register_dev_state_callback(&self, _pkg_name: &str, _extra: &str, _callback: &dyn DmDeviceStateCallback) -> i32 { 0 }
    fn unregister_dev_state_callback(&self, _pkg: &str, _extra: &str) -> i32 { 0 }
    fn uninit_device_manager(&self, _pkg: &str) -> i32 { 0 }

    fn get_uuid_by_network_id(&self, pkg: &str, network_id: &str) -> Result<String, ProfileError> {
        use std::ffi::CString;
        let pkg_c = CString::new(pkg).map_err(|_| ProfileError::InternalError)?;
        let net_c = CString::new(network_id).map_err(|_| ProfileError::InternalError)?;
        let mut buf = vec![0u8; 256];
        let ret = unsafe {
            ohos_ffi::OhosDM_GetUuidByNetworkId(pkg_c.as_ptr(), net_c.as_ptr(), buf.as_mut_ptr() as *mut std::os::raw::c_char, buf.len() as u32)
        };
        if ret != 0 {
            return Err(ProfileError::DpAdapterInitFail);
        }
        let c_str = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char) };
        Ok(c_str.to_string_lossy().into_owned())
    }

    fn get_local_udid(&self) -> Result<String, ProfileError> {
        let mut buf = vec![0u8; 256];
        let ret = unsafe {
            ohos_ffi::OhosDM_GetLocalUdid(buf.as_mut_ptr() as *mut std::os::raw::c_char, buf.len() as u32)
        };
        if ret != 0 {
            return Err(ProfileError::DpAdapterInitFail);
        }
        let c_str = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char) };
        Ok(c_str.to_string_lossy().into_owned())
    }

    fn get_local_network_id(&self) -> Result<String, ProfileError> {
        let mut buf = vec![0u8; 256];
        let ret = unsafe {
            ohos_ffi::OhosDM_GetLocalNetworkId(buf.as_mut_ptr() as *mut std::os::raw::c_char, buf.len() as u32)
        };
        if ret != 0 {
            return Err(ProfileError::DpAdapterInitFail);
        }
        let c_str = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char) };
        Ok(c_str.to_string_lossy().into_owned())
    }
}

trait DmInitCallback: Send + Sync {
    fn on_remote_died(&self);
}

trait DmDeviceStateCallback: Send + Sync {
    fn on_device_online(&self, network_id: &str, extra_data: &str, auth_form: i32, device_type_id: u16);
    fn on_device_offline(&self, network_id: &str);
}

struct DeviceStateCallbackImpl;

impl DmDeviceStateCallback for DeviceStateCallbackImpl {
    fn on_device_online(&self, network_id: &str, extra_data: &str, auth_form: i32, device_type_id: u16) {
        let adapter = DmAdapter::instance();
        let _ = adapter.on_device_online(network_id, extra_data, auth_form, device_type_id);
    }
    fn on_device_offline(&self, network_id: &str) {
        let adapter = DmAdapter::instance();
        let _ = adapter.on_device_offline(network_id);
    }
}

struct InitCallbackImpl;

impl DmInitCallback for InitCallbackImpl {
    fn on_remote_died(&self) {
        let adapter = DmAdapter::instance();
        let _ = adapter.reinit();
    }
}

impl DmAdapter {
    pub fn init(&self) -> Result<(), crate::ProfileError> {
        self.do_init()
    }

    pub fn uninit(&self) -> Result<(), crate::ProfileError> {
        let pkg = self.package_name.as_str();
        // Unregister callback and uninitialize DM
        let ret = self.dm_api.lock().unwrap().unregister_dev_state_callback(pkg, "");
        if ret != 0 {
            eprintln!("WARN: unregister_dev_state_callback failed with {}", ret);
        }
        let ret = self.dm_api.lock().unwrap().uninit_device_manager(pkg);
        if ret != 0 {
            eprintln!("WARN: uninit_device_manager failed with {}", ret);
        }
        self.device_state_callback_registered.store(false, std::sync::atomic::Ordering::SeqCst);
        // Reset callbacks
        if let Ok(mut guard) = self.device_state_callback.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.init_callback.lock() {
            *guard = None;
        }
        Ok(())
    }

    pub fn reinit(&self) -> Result<(), crate::ProfileError> {
        self.uninit()?;
        self.init()
    }

    fn do_init(&self) -> Result<(), crate::ProfileError> {
        let _lock = self.init_mutex.lock().map_err(|_| crate::ProfileError::InternalError)?;
        {
            let mut guard = self.device_state_callback.lock().map_err(|_| crate::ProfileError::InternalError)?;
            if guard.is_none() {
                *guard = Some(Box::new(DeviceStateCallbackImpl));
            }
        }
        {
            let mut guard = self.init_callback.lock().map_err(|_| crate::ProfileError::InternalError)?;
            if guard.is_none() {
                *guard = Some(Box::new(InitCallbackImpl));
            }
        }
        let init_guard = self.init_callback.lock().map_err(|_| crate::ProfileError::InternalError)?;
        let init_cb = init_guard.as_ref().ok_or(crate::ProfileError::InternalError)?;
        let ret = self.dm_api.lock().unwrap().init_device_manager(&self.package_name, init_cb.as_ref());
        drop(init_guard);
        if ret != 0 {
            return Err(crate::ProfileError::DmInitError(ret));
        }
        let dev_guard = self.device_state_callback.lock().map_err(|_| crate::ProfileError::InternalError)?;
        let dev_cb = dev_guard.as_ref().ok_or(crate::ProfileError::InternalError)?;
        let ret = self.dm_api.lock().unwrap().register_dev_state_callback(&self.package_name, "", dev_cb.as_ref());
        drop(dev_guard);
        if ret != 0 {
            return Err(crate::ProfileError::DmInitError(ret));
        }
        self.device_state_callback_registered.store(true, std::sync::atomic::Ordering::SeqCst);
        // Populate local network ID from DM api, so switch profile operations can succeed.
        if let Ok(local_nid) = self.dm_api.lock().unwrap().get_local_network_id() {
            ProfileCache::instance().set_local_network_id(local_nid);
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.dm.adapter.init

// unit_id: unit.rust.dm.adapter.online
// description: 处理设备上线回调。将原始设备信息转换为 TrustedDeviceInfo，更新在线缓存，触发 DeviceProfileManager 进行数据修复和 E2E 同步。对应 unit outline：unit.dm.online。
// calls: unit.rust.dm.adapter.convert
// requirements_refs: requirements://core/files/src_dm_adapter_dm_adapter_cpp, requirements://core/files/include_dm_adapter_dm_adapter_h
// BEGIN GENERATED BODY unit.rust.dm.adapter.online
impl DmAdapter {
    pub fn on_device_online(&self, network_id: &str, extra_data: &str, auth_form: i32, device_type_id: u16) -> Result<(), ProfileError> {
        if let Some(info) = Self::convert_to_trusted_device_info(network_id, extra_data, auth_form, device_type_id) {
            let profile = crate::TrustDeviceProfile {
                network_id: info.network_id.clone(),
                os_type: info.os_type,
                udid: info.udid.clone(),
                auth_form: info.auth_form,
                device_type_id: info.device_type_id,
                os_version: info.os_version.clone(),
                uuid: info.uuid.clone(),
                device_id_type: 0,
                device_id_hash: String::new(),
                peer_user_id: -1,
                local_user_id: -1,
                ..Default::default()
            };
            let profile2 = profile.clone();
            self.profile_cache.set_online_device(profile2);
            // Store UDID -> network_id mapping for switch profile lookups.
            ProfileCache::instance().set_network_id_for_udid(info.udid.clone(), network_id.to_string());
            // Call device_profile_mgr
            let _ = self.device_profile_mgr.on_device_online(&profile);
        } else {
            eprintln!("WARN: Failed to convert device info from extra_data, network_id: {}", network_id);
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.dm.adapter.online

// unit_id: unit.rust.dm.adapter.offline
// description: 处理设备离线回调。从在线设备缓存中移除指定设备。对应 unit outline：unit.dm.offline。
// requirements_refs: requirements://core/files/src_dm_adapter_dm_adapter_cpp, requirements://core/files/include_dm_adapter_dm_adapter_h
// BEGIN GENERATED BODY unit.rust.dm.adapter.offline
impl DmAdapter {
    pub fn on_device_offline(&self, network_id: &str) -> Result<(), ProfileError> {
        ProfileCache::instance().remove_online_device(network_id);
        Ok(())
    }

    pub fn get_local_udid(&self) -> Result<String, crate::ProfileError> {
        self.dm_api.lock().unwrap().get_local_udid()
    }
}
// END GENERATED BODY unit.rust.dm.adapter.offline

/// UdidProvider that calls DmAdapter::get_local_udid() to obtain the local UDID.
pub struct DmUdidProvider;

impl crate::utils::UdidProvider for DmUdidProvider {
    fn get_local_udid(&self) -> String {
        DmAdapter::instance().get_local_udid()
            .unwrap_or_else(|_| String::new())
    }
}

/// Convenience function to get local UDID from the adapter.
pub fn get_local_udid_from_adapter() -> String {
    DmAdapter::instance().get_local_udid()
        .unwrap_or_else(|_| String::new())
}

// unit_id: unit.rust.dm.adapter.get_uuid
// description: 通过 DeviceManager 服务将网络 ID 转换为对应的 UUID，支持本地 UUID 查询等场景。
// requirements_refs: requirements://core/files/src_dm_adapter_dm_adapter_cpp, requirements://core/files/include_dm_adapter_dm_adapter_h
// BEGIN GENERATED BODY unit.rust.dm.adapter.get_uuid
impl DmAdapter {
    pub fn get_uuid_by_network_id(&self, network_id: &str) -> Result<String, ProfileError> {
        self.dm_api.lock().unwrap().get_uuid_by_network_id(&self.package_name, network_id)
    }

    /// Replace the current DeviceManagerApi implementation.
    /// This is intended for testing and future production injection of a real DeviceManager binding.
    pub fn set_dm_api(&self, api: Box<dyn DeviceManagerApi>) {
        let mut guard = self.dm_api.lock().unwrap();
        *guard = api;
    }
}
// END GENERATED BODY unit.rust.dm.adapter.get_uuid

// unit_id: unit.rust.dm.adapter.convert
// description: 内部辅助函数，解析设备上下线事件的 extraData JSON，构造 TrustedDeviceInfo。若 JSON 无效或缺失必要字段则返回 None。
// BEGIN GENERATED BODY unit.rust.dm.adapter.convert
impl DmAdapter {
    pub fn convert_to_trusted_device_info(network_id: &str, extra_data: &str, auth_form: i32, device_type_id: u16) -> Option<crate::TrustedDeviceInfo> {
        // Helper to locate a JSON key and return the slice after the colon (trimmed).
        fn find_value_slice<'a>(json: &'a str, key: &str) -> Option<&'a str> {
            let search_key = format!("\"{}\"", key);
            let pos = json.find(&search_key)?;
            let rest = json[pos + search_key.len()..].trim_start();
            if !rest.starts_with(':') {
                return None;
            }
            Some(rest[1..].trim_start())
        }

        fn parse_json_string(slice: &str) -> Option<String> {
            if !slice.starts_with('"') {
                return None;
            }
            let mut chars = slice[1..].chars();
            let mut result = String::new();
            loop {
                match chars.next() {
                    None => return None,
                    Some('"') => return Some(result),
                    Some('\\') => match chars.next() {
                        None => return None,
                        Some('"') => result.push('"'),
                        Some('\\') => result.push('\\'),
                        Some('/') => result.push('/'),
                        Some('b') => result.push('\x08'),
                        Some('f') => result.push('\x0C'),
                        Some('n') => result.push('\n'),
                        Some('r') => result.push('\r'),
                        Some('t') => result.push('\t'),
                        Some('u') => {
                            // Read exactly 4 hex digits.
                            let mut hex = String::with_capacity(4);
                            for _ in 0..4 {
                                match chars.next() {
                                    Some(c) if c.is_ascii_hexdigit() => hex.push(c),
                                    _ => return None,
                                }
                            }
                            let mut code = u32::from_str_radix(&hex, 16).ok()?;
                            // Handle UTF-16 surrogate pairs per JSON spec.
                            if (0xD800..=0xDBFF).contains(&code) {
                                // Expect \uXXXX for low surrogate.
                                if !matches!(chars.next(), Some('\\')) || !matches!(chars.next(), Some('u')) {
                                    return None;
                                }
                                let mut low_hex = String::with_capacity(4);
                                for _ in 0..4 {
                                    match chars.next() {
                                        Some(c) if c.is_ascii_hexdigit() => low_hex.push(c),
                                        _ => return None,
                                    }
                                }
                                let low = u32::from_str_radix(&low_hex, 16).ok()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return None;
                                }
                                code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                            }
                            let c = std::char::from_u32(code)?;
                            result.push(c);
                        },
                        _ => return None,
                    },
                    Some(c) => {
                        // JSON forbids unescaped control characters (U+0000..=U+001F).
                        if c < ' ' {
                            return None;
                        }
                        result.push(c);
                    }
                }
            }
        }

        fn parse_json_number(slice: &str) -> Option<i32> {
            let slice = slice.trim_start();
            if slice.is_empty() {
                return None;
            }
            let end = slice
                .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '+' && c != '.' && c != 'e' && c != 'E')
                .unwrap_or(slice.len());
            let num_str = &slice[..end].trim();
            let value: f64 = num_str.parse().ok()?;
            Some(value as i32)
        }

        let os_version = parse_json_string(find_value_slice(extra_data, "OS_VERSION")?)?;
        let os_type = parse_json_number(find_value_slice(extra_data, "OS_TYPE")?)?;
        let udid = parse_json_string(find_value_slice(extra_data, "UDID")?)?;
        let uuid = parse_json_string(find_value_slice(extra_data, "UUID")?)?;

        Some(crate::TrustedDeviceInfo {
            network_id: network_id.to_string(),
            auth_form,
            device_type_id: device_type_id as i32,
            os_version,
            os_type,
            udid,
            uuid,
        })
    }
}
// END GENERATED BODY unit.rust.dm.adapter.convert

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_unicode_escapes() {
        // Input with unicode escapes (\u0041\u0042) -> "AB"
        let extra_data = r#"{"OS_VERSION":"1.0.0","OS_TYPE":1,"UDID":"uid-123","UUID":"\u0041\u0042"}"#;
        let result = DmAdapter::convert_to_trusted_device_info("net1", extra_data, 1, 1);
        assert!(result.is_some());
        let info = result.unwrap();
        assert_eq!(info.uuid, "AB");
    }

    #[test]
    fn probe_escaped_quote_in_value() {
        // Value contains escaped quote.
        let extra_data = r#"{"OS_VERSION":"1.0.0","OS_TYPE":1,"UDID":"uid\"123","UUID":"abc"}"#;
        let result = DmAdapter::convert_to_trusted_device_info("net1", extra_data, 1, 1);
        assert!(result.is_some());
        assert_eq!(result.unwrap().udid, "uid\"123");
    }

    #[test]
    fn probe_whitespace_ok() {
        let extra_data = "{ \"OS_VERSION\": \"1.0.0\", \"OS_TYPE\": 1, \"UDID\": \"uid-123\", \"UUID\": \"abc\" }";
        assert!(DmAdapter::convert_to_trusted_device_info("net1", extra_data, 1, 1).is_some());
    }

    #[test]
    fn probe_empty_extra_data_none() {
        assert!(DmAdapter::convert_to_trusted_device_info("net1", "", 1, 1).is_none());
    }

    #[test]
    fn probe_surrogate_pair() {
        // Surrogate pair representing U+1F600 (😀) -> \uD83D\uDE00
        let extra_data = "{\"OS_VERSION\":\"1.0.0\",\"OS_TYPE\":1,\"UDID\":\"uid-123\",\"UUID\":\"\\uD83D\\uDE00\"}";
        let result = DmAdapter::convert_to_trusted_device_info("net1", extra_data, 1, 1);
        assert!(result.is_some());
        assert_eq!(result.unwrap().uuid, "😀");
    }

    /// Verify that the default DmApiStub returns an error for get_uuid_by_network_id.
    #[test]
    fn default_stub_fails_uuid() {
        let adapter = DmAdapter::new(
            crate::utils::ProfileCache::instance(),
            crate::dynamic::DeviceProfileManager::instance(),
        );
        let res = adapter.get_uuid_by_network_id("test_network_id");
        assert!(res.is_err(), "default stub must return error");
    }

    /// Verify that we can inject a mock DeviceManagerApi that returns a known UUID.
    #[test]
    fn set_dm_api_and_get_uuid() {
        struct MockApi {
            expected_net_id: String,
            uuid: String,
        }

        impl DeviceManagerApi for MockApi {
            fn init_device_manager(&self, _pkg_name: &str, _callback: &dyn DmInitCallback) -> i32 { 0 }
            fn register_dev_state_callback(&self, _pkg_name: &str, _extra: &str, _callback: &dyn DmDeviceStateCallback) -> i32 { 0 }
            fn unregister_dev_state_callback(&self, _pkg: &str, _extra: &str) -> i32 { 0 }
            fn uninit_device_manager(&self, _pkg: &str) -> i32 { 0 }
            fn get_uuid_by_network_id(&self, _pkg: &str, network_id: &str) -> Result<String, ProfileError> {
                if network_id == self.expected_net_id {
                    Ok(self.uuid.clone())
                } else {
                    Err(ProfileError::DpAdapterInitFail)
                }
            }
            fn get_local_udid(&self) -> Result<String, ProfileError> {
                Ok("mock_udid".to_string())
            }
            fn get_local_network_id(&self) -> Result<String, ProfileError> {
                Ok("mock_net_id".to_string())
            }
        }

        let adapter = DmAdapter::new(
            crate::utils::ProfileCache::instance(),
            crate::dynamic::DeviceProfileManager::instance(),
        );
        adapter.set_dm_api(Box::new(MockApi {
            expected_net_id: "net123".to_string(),
            uuid: "uuid-123".to_string(),
        }));

        let uuid = adapter.get_uuid_by_network_id("net123").expect("should return UUID");
        assert_eq!(uuid, "uuid-123");

        let err = adapter.get_uuid_by_network_id("unknown");
        assert!(err.is_err(), "unknown network ID should fail");
    }

    #[test]
    fn probe_parse_json_number_float() {
        // OS_TYPE = 1.5 should be truncated to 1 (cJSON valueint behavior)
        let extra_data = r#"{"OS_VERSION":"1.0.0","OS_TYPE":1.5,"UDID":"uid-123","UUID":"abc"}"#;
        let result = DmAdapter::convert_to_trusted_device_info("net1", extra_data, 1, 1);
        assert!(result.is_some());
        assert_eq!(result.unwrap().os_type, 1);
    }

    #[test]
    fn probe_parse_json_number_non_numeric() {
        // Non-numeric OS_TYPE should return None
        let extra_data = r#"{"OS_VERSION":"1.0.0","OS_TYPE":"abc","UDID":"uid-123","UUID":"abc"}"#;
        let result = DmAdapter::convert_to_trusted_device_info("net1", extra_data, 1, 1);
        assert!(result.is_none());
    }
}
