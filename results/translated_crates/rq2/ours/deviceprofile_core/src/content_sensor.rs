pub use crate::*;

// 协调多个采集器将静态属性与动态状态填充至设备画像，并提供 E2E 同步模式判断。

use crate::ProfileError;
use crate::DeviceProfile;
use std::sync::{Arc, OnceLock};


// unit_id: unit.rust.content.sensor.collector_trait
// description: 定义所有动态信息采集器必须实现的 trait，包含将采集数据写入 DeviceProfile 的方法。所有具体采集器实现此 trait 以统一接口供 ContentSensorManager 调用。
// BEGIN GENERATED BODY unit.rust.content.sensor.collector_trait
pub trait Collector: Send + Sync {
    fn convert_to_profile(&self, profile: &mut crate::DeviceProfile) -> Result<(), crate::ProfileError>;
}
// END GENERATED BODY unit.rust.content.sensor.collector_trait

// unit_id: unit.rust.content.sensor.manager_struct
// description: ContentSensorManager 是协调多个采集器的管理器，持有初始化状态和采集器实例列表。该结构体是当前文件的核心 owned symbol。
// requirements_refs: requirements://core/files/src_contentsensormanager_content_sensor_manager_cpp, requirements://core/files/include_contentsensormanager_content_sensor_manager_h
// BEGIN GENERATED BODY unit.rust.content.sensor.manager_struct
pub struct ContentSensorManager {
    is_inited: std::sync::atomic::AtomicBool,
    collectors: std::sync::Mutex<Vec<Box<dyn Collector>>>,
}

impl Default for ContentSensorManager {
    fn default() -> Self {
        Self {
            is_inited: std::sync::atomic::AtomicBool::new(false),
            collectors: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl ContentSensorManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<ContentSensorManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| Self::default())
    }

    pub fn init(&self) -> Result<(), crate::ProfileError> {
        if self.is_inited.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(());
        }
        let mut coll = self.collectors.lock().map_err(|_| crate::ProfileError::InternalError)?;
        // 避免并发重复初始化
        if self.is_inited.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(());
        }
        if let Ok(collector) = SystemInfoCollector::new() {
            coll.push(Box::new(collector));
        }
        if let Ok(collector) = SyscapInfoCollector::new() {
            coll.push(Box::new(collector));
        }
        if let Ok(collector) = SwitchStatusCollector::new() {
            #[cfg(not(feature = "disable_switch"))]
            coll.push(Box::new(collector));
        }
        if let Ok(collector) = CollaborationInfoCollector::new() {
            coll.push(Box::new(collector));
        }
        if let Ok(collector) = DmsInfoCollector::new() {
            coll.push(Box::new(collector));
        }
        if let Ok(collector) = PasteboardInfoCollector::new() {
            coll.push(Box::new(collector));
        }
        self.is_inited.store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    pub fn uninit(&self) {
        let mut coll = self.collectors.lock().unwrap();
        coll.clear();
        self.is_inited.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}
// END GENERATED BODY unit.rust.content.sensor.manager_struct

// unit_id: unit.rust.content.sensor.sys_info_collector
// description: 负责收集系统信息（如 OS 版本、设备名称等）并写入 DeviceProfile。实现 Collector trait。
// BEGIN GENERATED BODY unit.rust.content.sensor.sys_info_collector
pub struct SystemInfoCollector;

impl SystemInfoCollector {
    pub fn new() -> Result<Self, crate::ProfileError> {
        Ok(Self)
    }
}

impl Collector for SystemInfoCollector {
    fn convert_to_profile(&self, profile: &mut crate::DeviceProfile) -> Result<(), crate::ProfileError> {
        profile.device_name = obtain_device_model();
        profile.device_model = obtain_device_model();
        profile.manufacture = obtain_manufacture();
        profile.serial = obtain_serial();
        profile.device_type = obtain_device_type();
        profile.os_name = "OHOS".to_string();
        profile.os_version = "1.0".to_string();
        Ok(())
    }
}
// END GENERATED BODY unit.rust.content.sensor.sys_info_collector

// unit_id: unit.rust.content.sensor.syscap_info_collector
// description: 负责收集系统能力信息并写入 DeviceProfile。实现 Collector trait。
// BEGIN GENERATED BODY unit.rust.content.sensor.syscap_info_collector
pub trait SyscapApi: Send + Sync {
    fn get_os_syscap(&self) -> Result<String, ()>;
    fn get_private_syscap(&self) -> Result<String, ()>;
}

static SYSCAP_API: std::sync::OnceLock<Box<dyn SyscapApi>> = std::sync::OnceLock::new();

pub fn set_syscap_api(api: Box<dyn SyscapApi>) {
    SYSCAP_API.set(api).ok();
}

fn default_get_os_syscap() -> Result<String, ()> {
    fallback_read_prop("syscap_os", "")
}

fn default_get_private_syscap() -> Result<String, ()> {
    fallback_read_prop("syscap_private", "")
}

pub struct SyscapInfoCollector;

impl SyscapInfoCollector {
    pub fn new() -> Result<Self, crate::ProfileError> {
        Ok(Self)
    }
}

impl Collector for SyscapInfoCollector {
    fn convert_to_profile(&self, profile: &mut crate::DeviceProfile) -> Result<(), crate::ProfileError> {
        if let Some(api) = SYSCAP_API.get() {
            if let Ok(val) = api.get_os_syscap() {
                profile.extra_data.insert("os_syscap".to_owned(), val);
            }
            if let Ok(val) = api.get_private_syscap() {
                profile.extra_data.insert("private_syscap".to_owned(), val);
            }
        } else {
            if let Ok(val) = default_get_os_syscap() {
                profile.extra_data.insert("os_syscap".to_owned(), val);
            }
            if let Ok(val) = default_get_private_syscap() {
                profile.extra_data.insert("private_syscap".to_owned(), val);
            }
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.content.sensor.syscap_info_collector

// unit_id: unit.rust.content.sensor.switch_status_collector
// description: 负责收集各服务开关状态并写入 DeviceProfile。实现 Collector trait。
// BEGIN GENERATED BODY unit.rust.content.sensor.switch_status_collector
pub struct SwitchStatusCollector;

impl SwitchStatusCollector {
    pub fn new() -> Result<Self, crate::ProfileError> {
        Ok(Self)
    }
}

const SWITCH_SERVICES: &[&str] = &["bluetooth", "wifi", "nfc", "location", "camera", "microphone"];

impl Collector for SwitchStatusCollector {
    fn convert_to_profile(&self, profile: &mut crate::DeviceProfile) -> Result<(), crate::ProfileError> {
        let switch_mgr = crate::switch::SwitchProfileManager::instance();
        for &service in SWITCH_SERVICES {
            let state = switch_mgr.get_switch(service)
                .map_err(|_| crate::ProfileError::InternalError)?;
            let key = format!("SWITCH#{}", service);
            let value = if state { "1" } else { "0" };
            profile.put(&key, &value)
                .map_err(|_| crate::ProfileError::InternalError)?;
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.content.sensor.switch_status_collector

// unit_id: unit.rust.content.sensor.collaboration_info_collector
// description: 负责收集多设备协同信息并写入 DeviceProfile。实现 Collector trait。
// BEGIN GENERATED BODY unit.rust.content.sensor.collaboration_info_collector
pub trait CollaborationApi: Send + Sync {
    fn get_collaboration_status(&self) -> Result<String, ()>;
}

static COLLABORATION_API: std::sync::OnceLock<Box<dyn CollaborationApi>> = std::sync::OnceLock::new();

pub fn set_collaboration_api(api: Box<dyn CollaborationApi>) {
    COLLABORATION_API.set(api).ok();
}

fn default_get_collaboration_status() -> Result<String, ()> {
    fallback_read_prop("collaboration_status", "")
}

pub struct CollaborationInfoCollector;

impl CollaborationInfoCollector {
    pub fn new() -> Result<Self, crate::ProfileError> {
        Ok(Self)
    }
}

impl Collector for CollaborationInfoCollector {
    fn convert_to_profile(&self, profile: &mut DeviceProfile) -> Result<(), ProfileError> {
        if let Some(api) = COLLABORATION_API.get() {
            if let Ok(status) = api.get_collaboration_status() {
                profile.extra_data.insert("collaboration_status".to_owned(), status);
            }
        } else {
            if let Ok(status) = default_get_collaboration_status() {
                profile.extra_data.insert("collaboration_status".to_owned(), status);
            }
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.content.sensor.collaboration_info_collector

// unit_id: unit.rust.content.sensor.dms_info_collector
// description: 负责收集分布式管理服务信息并写入 DeviceProfile。实现 Collector trait。
// BEGIN GENERATED BODY unit.rust.content.sensor.dms_info_collector
pub struct DmsInfoCollector;

impl DmsInfoCollector {
    pub fn new() -> Result<Self, crate::ProfileError> {
        Ok(Self)
    }
}

impl Collector for DmsInfoCollector {
    fn convert_to_profile(&self, _profile: &mut crate::DeviceProfile) -> Result<(), crate::ProfileError> {
        Err(crate::ProfileError::InternalError)
    }
}
// END GENERATED BODY unit.rust.content.sensor.dms_info_collector

// unit_id: unit.rust.content.sensor.pasteboard_info_collector
// description: 负责收集剪贴板状态信息并写入 DeviceProfile。实现 Collector trait。
// BEGIN GENERATED BODY unit.rust.content.sensor.pasteboard_info_collector
pub struct PasteboardInfoCollector;

impl PasteboardInfoCollector {
    pub fn new() -> Result<Self, crate::ProfileError> {
        Ok(Self)
    }
}

impl Collector for PasteboardInfoCollector {
    fn convert_to_profile(&self, _profile: &mut crate::DeviceProfile) -> Result<(), crate::ProfileError> {
        // TODO: 实际应通过 OHOS 剪贴板服务获取状态并填充 DeviceProfile
        // 由于当前 Rust 侧未集成剪贴板服务，返回 InternalError
        Err(crate::ProfileError::InternalError)
    }
}
// END GENERATED BODY unit.rust.content.sensor.pasteboard_info_collector

// unit_id: unit.rust.content.sensor.obtain_device_model
// description: 通过系统属性获取设备型号字符串。失败时返回空字符串。
// BEGIN GENERATED BODY unit.rust.content.sensor.obtain_device_model
extern "C" {
    fn sys_parameter_get(key: *const std::os::raw::c_char, value: *mut std::os::raw::c_char, len: u32) -> i32;
}

pub(crate) fn obtain_device_model() -> String {
    let key = match std::ffi::CString::new("hw.product.model") {
        Ok(k) => k,
        Err(_) => return String::new(),
    };
    let mut buf = [0u8; 128];
    let ret = unsafe {
        sys_parameter_get(key.as_ptr(), buf.as_mut_ptr() as *mut std::os::raw::c_char, buf.len() as u32)
    };
    if ret == 0 {
        unsafe {
            let cstr = std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char);
            cstr.to_string_lossy().into_owned()
        }
    } else {
        String::new()
    }
}
// END GENERATED BODY unit.rust.content.sensor.obtain_device_model

// unit_id: unit.rust.content.sensor.obtain_device_type
// description: 获取设备类型（如手机、平板、电视等）。失败时返回空字符串。
// BEGIN GENERATED BODY unit.rust.content.sensor.obtain_device_type
extern "C" {
    fn GetParameter(
        key: *const std::os::raw::c_char,
        value: *mut std::os::raw::c_char,
        len: std::os::raw::c_uint,
    ) -> std::os::raw::c_int;
}

pub(crate) fn obtain_device_type() -> String {
    let key = std::ffi::CString::new("hw.product.type").unwrap();
    let mut buf: Vec<u8> = vec![0; 256];
    let ret = unsafe {
        GetParameter(
            key.as_ptr(),
            buf.as_mut_ptr() as *mut std::os::raw::c_char,
            buf.len() as std::os::raw::c_uint,
        )
    };
    if ret > 0 {
        let cstr = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const i8) };
        cstr.to_string_lossy().into_owned()
    } else {
        String::new()
    }
}
// END GENERATED BODY unit.rust.content.sensor.obtain_device_type

// unit_id: unit.rust.content.sensor.obtain_manufacture
// description: 获取制造商名称。失败时返回空字符串。
// BEGIN GENERATED BODY unit.rust.content.sensor.obtain_manufacture
pub(crate) fn obtain_manufacture() -> String {
    let key = std::ffi::CString::new("ro.product.manufacture").expect("CString::new failed");
    let def = std::ffi::CString::new("").expect("CString::new failed");
    let mut value_buf = [0i8; 256];
    extern "C" {
        fn GetParameter(key: *const std::ffi::c_char, def: *const std::ffi::c_char, value: *mut std::ffi::c_char, len: u32) -> i32;
    }
    let ret = unsafe {
        GetParameter(key.as_ptr(), def.as_ptr(), value_buf.as_mut_ptr() as *mut std::ffi::c_char, value_buf.len() as u32)
    };
    if ret > 0 {
        let cstr = unsafe {
            std::ffi::CStr::from_ptr(value_buf.as_ptr() as *const std::ffi::c_char)
        };
        cstr.to_string_lossy().into_owned()
    } else {
        String::new()
    }
}
// END GENERATED BODY unit.rust.content.sensor.obtain_manufacture

// unit_id: unit.rust.content.sensor.obtain_serial
// description: 获取设备序列号。失败时返回空字符串。
// BEGIN GENERATED BODY unit.rust.content.sensor.obtain_serial
pub(crate) fn obtain_serial() -> String {
    let key = std::ffi::CString::new("ro.serialno").expect("CString::new failed");
    let mut buf: [std::ffi::c_char; 128] = [0; 128];
    extern "C" {
        #[allow(non_snake_case)]
        fn __system_property_get(name: *const std::ffi::c_char, value: *mut std::ffi::c_char) -> i32;
    }
    let ret = unsafe { __system_property_get(key.as_ptr(), buf.as_mut_ptr()) };
    if ret > 0 {
        let cstr = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) };
        return cstr.to_string_lossy().into_owned();
    }
    String::new()
}
// END GENERATED BODY unit.rust.content.sensor.obtain_serial

// unit_id: unit.rust.content.sensor.collect
// description: 实现 ContentSensorManager 的 collect 方法，负责遍历所有已初始化的采集器并调用其 convert_to_profile 方法，将动态数据累积写入传入的 DeviceProfile。单个采集器失败不影响整体流程。
// requirements_refs: requirements://core/files/src_contentsensormanager_content_sensor_manager_cpp, requirements://core/files/include_contentsensormanager_content_sensor_manager_h
// BEGIN GENERATED BODY unit.rust.content.sensor.collect
impl ContentSensorManager {
    pub fn collect(&self, profile: &mut crate::DeviceProfile) {
        let coll = self.collectors.lock().unwrap();
        for collector in coll.iter() {
            if let Err(e) = collector.convert_to_profile(profile) {
                eprintln!("collector convert_to_profile failed: {:?}", e);
            }
        }
    }
}
// END GENERATED BODY unit.rust.content.sensor.collect

// unit_id: unit.rust.content.sensor.collect_info_to_profile_data
// description: 实现 ContentSensorManager 的 collect_info_to_profile_data 方法。首先创建一个新的 DeviceProfile，填充静态属性（型号、类型、制造商、序列号），然后调用内部 collect 方法填充动态字段，最终返回该 DeviceProfile。该方法组合了静态和动态信息收集，是对外的推荐完整画像获取接口。
// calls: unit.rust.content.sensor.obtain_device_model, unit.rust.content.sensor.obtain_device_type, unit.rust.content.sensor.obtain_manufacture, unit.rust.content.sensor.obtain_serial
// requirements_refs: requirements://core/files/src_contentsensormanager_content_sensor_manager_cpp, requirements://core/files/include_contentsensormanager_content_sensor_manager_h
// BEGIN GENERATED BODY unit.rust.content.sensor.collect_info_to_profile_data
impl ContentSensorManager {
    pub fn collect_info_to_profile_data(&self) -> crate::DeviceProfile {
        let mut profile = crate::DeviceProfile::default();
        profile.device_id = crate::utils::ProfileCache::instance().get_local_device_id();
        if profile.device_id.is_empty() {
            profile.device_id = "unknown".to_string();
        }
        profile.device_model = obtain_device_model();
        profile.device_type = obtain_device_type();
        profile.manufacture = obtain_manufacture();
        profile.serial = obtain_serial();

        // Set user_id from MultiUserManager (fallback to 100)
        let mut user_id = crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id();
        if user_id == crate::DEFAULT_USER_ID {
            user_id = 100;
        }
        profile.user_id = user_id;

        // Set account_id from ProfileCache
        profile.account_id = crate::utils::ProfileCache::instance().get_local_account_id();

        self.collect(&mut profile);

        // Fetch existing device profile from DB and merge fields
        if let Ok(mut old_profiles) = crate::profile_data::get_device_profiles(profile.user_id, &[profile.device_id.clone()]) {
            if let Some(old_profile) = old_profiles.first() {
                if profile.wise_device_id.is_empty() {
                    profile.wise_device_id = old_profile.wise_device_id.clone();
                }
                if profile.wise_user_id.is_empty() {
                    profile.wise_user_id = old_profile.wise_user_id.clone();
                }
                if profile.setup_type == 0 {
                    profile.setup_type = old_profile.setup_type;
                }
                if profile.register_time.is_empty() {
                    profile.register_time = old_profile.register_time.clone();
                }
                if profile.modify_time.is_empty() {
                    profile.modify_time = old_profile.modify_time.clone();
                }
                if profile.share_time.is_empty() {
                    profile.share_time = old_profile.share_time.clone();
                }
                if profile.account_id.is_empty() {
                    profile.account_id = old_profile.account_id.clone();
                }
            }
        }

        // Persist via ProfileDataManager
        if let Err(e) = crate::profile_data::put_device_profile(&profile) {
            eprintln!("PutDeviceProfile failed: {:?}", e);
        }

        profile
    }
}
// END GENERATED BODY unit.rust.content.sensor.collect_info_to_profile_data

pub mod content_sensor_manager {
    pub fn get_local_udid() -> Result<String, crate::ProfileError> {
        // TODO: obtain real local UDID from system
        Ok(String::new())
    }
}

// unit_id: unit.rust.content.sensor.is_device_e2e_sync
// description: 实现 ContentSensorManager 的 is_device_e2e_sync 方法，根据系统设置和 WifiOnly 标志判断设备是否处于端到端同步模式。逻辑：优先读取系统设置 'device_data_sync_mode'，若为 '0' 则返回 true；否则若读取失败或值不为 '0'，检查 WifiOnly 标志：若 WifiOnly 为真则返回 false，否则返回 true。任何读取失败导致保守返回 false。
// requirements_refs: requirements://core/files/src_contentsensormanager_content_sensor_manager_cpp, requirements://core/files/include_contentsensormanager_content_sensor_manager_h
// BEGIN GENERATED BODY unit.rust.content.sensor.is_device_e2e_sync
impl ContentSensorManager {
    pub fn is_device_e2e_sync(&self) -> bool {
        // Attempt to read the system setting "device_data_sync_mode".
        match Self::e2e_read_prop("device_data_sync_mode") {
            Ok(val) if val == "0" => true,
            Ok(_) => {
                // Fallback: check the "wifi_only" flag.
                match Self::e2e_read_prop("wifi_only") {
                    Ok(wifi) if wifi == "true" || wifi == "1" => false,
                    Ok(_) => true,
                    Err(_) => false,
                }
            }
            Err(_) => false,
        }
    }

    /// Reads a system property by key using a replaceable reader.
    fn e2e_read_prop(key: &str) -> Result<String, ()> {
        if let Some(reader) = SYS_PARAM_READER.get() {
            reader.read(key)
        } else {
            fallback_read_prop(key, "")
        }
    }
}

pub trait SysParamReader: Send + Sync {
    fn read(&self, key: &str) -> Result<String, ()>;
}

static SYS_PARAM_READER: std::sync::OnceLock<Box<dyn SysParamReader>> = std::sync::OnceLock::new();

pub fn set_sys_param_reader(reader: Box<dyn SysParamReader>) {
    SYS_PARAM_READER.set(reader).ok();
}

fn fallback_read_prop(key: &str, def: &str) -> Result<String, ()> {
    let c_key = std::ffi::CString::new(key).map_err(|_| ())?;
    let c_def = std::ffi::CString::new(def).map_err(|_| ())?;
    let mut buf: Vec<u8> = vec![0; 256];
    extern "C" {
        fn GetParameter(
            key: *const std::os::raw::c_char,
            def: *const std::os::raw::c_char,
            value: *mut std::os::raw::c_char,
            len: std::os::raw::c_uint,
        ) -> std::os::raw::c_int;
    }
    let ret = unsafe {
        GetParameter(
            c_key.as_ptr(),
            c_def.as_ptr(),
            buf.as_mut_ptr() as *mut std::os::raw::c_char,
            buf.len() as std::os::raw::c_uint,
        )
    };
    if ret > 0 {
        let cstr = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char) };
        Ok(cstr.to_string_lossy().into_owned())
    } else {
        Err(())
    }
}
// END GENERATED BODY unit.rust.content.sensor.is_device_e2e_sync
