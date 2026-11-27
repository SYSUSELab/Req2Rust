pub use crate::*;

// Access OHOS system properties with caching; provides get_event_property, get_bool_system_property, convert_to_int.

use std::ffi::CStr;


// unit_id: unit.rust.system.properties.gesystemproperties
// description: 空结构体，作为 GESystemProperties 方法的命名空间。不包含字段，所有状态由内部静态变量管理。
// BEGIN GENERATED BODY unit.rust.system.properties.gesystemproperties
pub struct GESystemProperties;
// END GENERATED BODY unit.rust.system.properties.gesystemproperties

// unit_id: unit.rust.system.properties.get_event_property
// description: 获取字符串系统参数。非 OHOS 平台返回空字符串；OHOS 平台通过 FFI 调用 GetParameter 获取值，默认返回 "0"。覆盖平台差异、FFI 调用安全及空指针处理。
// requirements_refs: requirements://graphics_effect/files/src_ge_system_properties_cpp
// BEGIN GENERATED BODY unit.rust.system.properties.get_event_property

#[cfg(feature = "ohos")]
fn get_parameter_opt(name: &CStr, default: &CStr) -> Option<&'static CStr> {
    extern "C" {
        fn GetParameter(name: *const std::os::raw::c_char, default: *const std::os::raw::c_char) -> *const std::os::raw::c_char;
    }
    let result = unsafe { GetParameter(name.as_ptr(), default.as_ptr()) };
    if result.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(result) })
    }
}

pub fn get_event_property(name: &str) -> String {
    #[cfg(feature = "ohos")]
    {
        let c_name = match std::ffi::CString::new(name) {
            Ok(c) => c,
            Err(_) => return "0".to_string(),
        };
        let c_default = std::ffi::CString::new("0").unwrap();
        match get_parameter_opt(&c_name, &c_default) {
            Some(cstr) => cstr.to_string_lossy().into_owned(),
            None => "0".to_string(),
        }
    }
    #[cfg(not(feature = "ohos"))]
    {
        String::new()
    }
}
// END GENERATED BODY unit.rust.system.properties.get_event_property

// unit_id: unit.rust.system.properties.get_bool_system_property
// description: 读取布尔型系统属性，使用静态缓存句柄实现。非 OHOS 平台返回 false；OHOS 平台首次调用时用 name 和默认值创建缓存句柄，后续调用重用该句柄（忽略新 name），读取最新值并调用 convert_to_int 判断非零，默认值仅当读取值为 null 时使用。覆盖缓存生命周期、平台差异和错误处理。
// calls: unit.rust.system.properties.convert_to_int
// requirements_refs: requirements://graphics_effect/files/include_ge_system_properties_h
// BEGIN GENERATED BODY unit.rust.system.properties.get_bool_system_property

#[cfg(feature = "ohos")]
static CACHED_HANDLE: std::sync::OnceLock<*mut std::ffi::c_void> = std::sync::OnceLock::new();

#[cfg(feature = "ohos")]
fn get_cached_parameter_int(name: &str, default: bool) -> i32 {
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;

    extern "C" {
        fn CachedParameterCreate(name: *const c_char, default: *const c_char) -> *mut std::ffi::c_void;
        fn CachedParameterGetChanged(handle: *mut std::ffi::c_void, changed: *mut i32) -> *const c_char;
    }

    let handle_ptr: *mut std::ffi::c_void = *CACHED_HANDLE.get_or_init(|| {
        let default_str = if default { "1" } else { "0" };
        let c_default = CString::new(default_str).unwrap();
        let c_name = match CString::new(name) {
            Ok(c) => c,
            Err(_) => return std::ptr::null_mut(),
        };
        unsafe { CachedParameterCreate(c_name.as_ptr(), c_default.as_ptr()) }
    });

    if handle_ptr.is_null() {
        return if default { 1 } else { 0 };
    }

    let mut changed: i32 = 0;
    let value_ptr = unsafe { CachedParameterGetChanged(handle_ptr, &mut changed) };
    let value = if value_ptr.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(value_ptr) })
    };
    let default_i32 = if default { 1 } else { 0 };
    crate::system_properties::convert_to_int(value, default_i32)
}

#[cfg(not(feature = "ohos"))]
pub fn get_bool_system_property(_name: &str, _default: bool) -> bool {
    false
}

#[cfg(feature = "ohos")]
pub fn get_bool_system_property(_name: &str, default: bool) -> bool {
    get_cached_parameter_int(_name, default) != 0
}
// END GENERATED BODY unit.rust.system.properties.get_bool_system_property

// unit_id: unit.rust.system.properties.convert_to_int
// description: 将 CStr 转换为 i32。若输入为 None 返回 default；若输入为非空但无法解析为数字则返回 0（匹配原 atoi 语义）。覆盖空指针、无效字符串、有效整数的转换行为。
// BEGIN GENERATED BODY unit.rust.system.properties.convert_to_int
pub fn convert_to_int(value: Option<&CStr>, default: i32) -> i32 {
    match value {
        None => default,
        Some(cstr) => {
            let s = match cstr.to_str() {
                Ok(s) => s,
                Err(_) => {
                    // non-UTF8 byte sequence; return 0 as per atoi on invalid
                    return 0;
                }
            };
            // mimic C atoi: skip leading whitespace, optional sign, accumulate digits, stop at first non-digit
            let s = s.trim_start();
            let mut chars = s.char_indices();
            let mut sign = 1;
            let mut started = false;
            let mut acc: i64 = 0;
            while let Some((i, ch)) = chars.next() {
                if i == 0 && ch == '-' {
                    sign = -1;
                } else if i == 0 && ch == '+' {
                    // leading '+' allowed
                } else if ch.is_ascii_digit() {
                    started = true;
                    acc = acc.saturating_mul(10).saturating_add((ch as u32 - '0' as u32) as i64);
                } else {
                    // stop at first non-digit character (after optional sign)
                    break;
                }
            }
            if started {
                // clamp to i32 range
                let result = acc * sign;
                if result > i32::MAX as i64 {
                    i32::MAX
                } else if result < i32::MIN as i64 {
                    i32::MIN
                } else {
                    result as i32
                }
            } else {
                0
            }
        },
    }
}
// END GENERATED BODY unit.rust.system.properties.convert_to_int

// convenience wrapper
pub fn get_int_system_property(name: &str, default: i32) -> i32 {
    let s = crate::system_properties::get_event_property(name);
    s.parse().unwrap_or(default)
}

pub fn get_hps_effect_enabled() -> bool {
    get_bool_system_property("persist.sys.graphic.hpsEffectEnabled", false)
}

pub fn get_hps_effect_blur_noise_factor() -> f32 {
    let s = get_event_property("persist.sys.graphic.HpsEffectBlurNoiseFactor");
    s.trim().parse::<f32>().unwrap_or(1.75)
}