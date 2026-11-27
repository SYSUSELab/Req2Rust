pub use crate::*;

// Singleton that loads libgraphics_effect_ext.z.so and provides factory function for external objects, with system property guard.

use std::sync::OnceLock;
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};

#[cfg(feature = "GE_OHOS")]
fn is_gex_enabled() -> bool {
    extern "C" {
        fn GetBoolParameter(key: *const std::ffi::c_char, default_value: bool) -> bool;
    }
    let key = unsafe { std::ffi::CStr::from_bytes_with_nul(b"rosen.graphic.gex.enable\0").unwrap() };
    unsafe { GetBoolParameter(key.as_ptr(), true) }
}

// unit_id: unit.rust.external.loader.struct
// description: 定义外部动态加载器单例结构体。字段包括动态库句柄和外部对象工厂函数指针，用于进程生命周期内的懒加载。
// BEGIN GENERATED BODY unit.rust.external.loader.struct
pub struct GEExternalDynamicLoader {
    lib_handle: AtomicPtr<std::ffi::c_void>,
    create_func: Option<unsafe extern "C" fn(u32, u32, *mut std::ffi::c_void) -> *mut std::ffi::c_void>,
}
// END GENERATED BODY unit.rust.external.loader.struct

// unit_id: unit.rust.external.loader.get_instance
// description: 实现 Meyer 式单例：首次访问时加载 libgraphics_effect_ext.z.so，解析 CreateGEXObjectByType 符号并存储；后续调用返回同一实例。覆盖库加载失败、符号缺失导致字段为 None 的失败路径。
// requirements_refs: requirements://graphics_effect/files/include_ge_external_dynamic_loader_h, requirements://graphics_effect/files/src_ge_external_dynamic_loader_cpp
// BEGIN GENERATED BODY unit.rust.external.loader.get_instance

pub fn get_instance() -> &'static GEExternalDynamicLoader {
    static INSTANCE: std::sync::OnceLock<GEExternalDynamicLoader> = std::sync::OnceLock::new();
    INSTANCE.get_or_init(|| {
        #[cfg(unix)]
        fn load() -> GEExternalDynamicLoader {
            let (lib_path_str, c_path): (&str, *const std::ffi::c_char) = if cfg!(target_arch = "aarch64") || cfg!(target_arch = "x86_64") {
                ("/system/lib64/libgraphics_effect_ext.z.so",
                 b"/system/lib64/libgraphics_effect_ext.z.so\0".as_ptr() as *const std::ffi::c_char)
            } else {
                ("/system/lib/libgraphics_effect_ext.z.so",
                 b"/system/lib/libgraphics_effect_ext.z.so\0".as_ptr() as *const std::ffi::c_char)
            };

            #[link(name = "dl")]
            extern "C" {
                fn dlopen(path: *const std::ffi::c_char, flags: std::ffi::c_int) -> *mut std::ffi::c_void;
                fn dlsym(handle: *mut std::ffi::c_void, name: *const std::ffi::c_char) -> *mut std::ffi::c_void;
            }

            const RTLD_LAZY: std::ffi::c_int = 1;
            let handle = unsafe { dlopen(c_path, RTLD_LAZY) };
            if handle.is_null() {
                eprintln!("GEExternalDynamicLoader: failed to dlopen {}", lib_path_str);
                return GEExternalDynamicLoader {
                    lib_handle: AtomicPtr::new(std::ptr::null_mut()),
                    create_func: None,
                };
            }

            let sym_name = b"CreateGEXObjectByType\0".as_ptr() as *const std::ffi::c_char;
            let sym = unsafe { dlsym(handle, sym_name) };
            if sym.is_null() {
                eprintln!("GEExternalDynamicLoader: failed to dlsym CreateGEXObjectByType");
                return GEExternalDynamicLoader {
                    lib_handle: AtomicPtr::new(handle),
                    create_func: None,
                };
            }

            let func: unsafe extern "C" fn(u32, u32, *mut std::ffi::c_void) -> *mut std::ffi::c_void =
                unsafe { std::mem::transmute(sym) };

            GEExternalDynamicLoader {
                lib_handle: AtomicPtr::new(handle),
                create_func: Some(func),
            }
        }

        #[cfg(not(unix))]
        fn load() -> GEExternalDynamicLoader {
            GEExternalDynamicLoader {
                lib_handle: AtomicPtr::new(std::ptr::null_mut()),
                create_func: None,
            }
        }

        load()
    })
}
// END GENERATED BODY unit.rust.external.loader.get_instance

// unit_id: unit.rust.external.loader.create_gex_object_by_type
// description: 根据类型 ID 创建外部对象；先检查函数指针，再查询系统属性开关（GE_OHOS 平台），通过才调用工厂函数，否则返回 null 并记录日志。
// requirements_refs: requirements://graphics_effect/files/include_ge_external_dynamic_loader_h, requirements://graphics_effect/files/src_ge_external_dynamic_loader_cpp
// BEGIN GENERATED BODY unit.rust.external.loader.create_gex_object_by_type
impl GEExternalDynamicLoader {
    pub unsafe fn create_gex_object_by_type(&self, type_: u32, len: u32, param: *mut c_void) -> *mut c_void {
        // Check if the factory function pointer is present
        let create_func = if let Some(func) = self.create_func {
            func
        } else {
            eprintln!("[DEBUG] GEExternalDynamicLoader: create_func is null");
            return std::ptr::null_mut();
        };

        // Under GE_OHOS, check system property to enable/disable dynamic loading
        #[cfg(feature = "GE_OHOS")]
        {
            if !is_gex_enabled() {
                eprintln!("[WARN] GEExternalDynamicLoader: dynamic load disabled");
                return std::ptr::null_mut();
            }
        }

        // Call the loaded factory function
        unsafe { create_func(type_, len, param) }
    }

    pub(crate) fn create_gex_object_safe<T>(&self, type_: u32, param: &T) -> *mut c_void {
        unsafe { self.create_gex_object_by_type(type_, std::mem::size_of::<T>() as u32, param as *const T as *mut c_void) }
    }
}
// END GENERATED BODY unit.rust.external.loader.create_gex_object_by_type
