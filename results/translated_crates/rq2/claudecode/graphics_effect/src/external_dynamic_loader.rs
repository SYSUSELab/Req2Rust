// Copyright (c) 2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Dynamic loader for external (GEX) plugin objects.

use crate::visual_effect_impl::FilterType;
use std::ffi::c_void;

/// Type for GEX object creation functions loaded from shared libraries.
type CreateGEXObjectByTypeFunc = unsafe extern "C" fn(u32, u32, *mut c_void) -> *mut c_void;

/// Singleton that manages dynamic loading of GEX plugin libraries.
/// Provides fallback/default implementations when plugins are unavailable.
pub struct GEExternalDynamicLoader {
    lib_handle: Option<*mut c_void>,
    create_object_func: Option<CreateGEXObjectByTypeFunc>,
}

impl GEExternalDynamicLoader {
    /// Get the singleton instance.
    pub fn get_instance() -> &'static GEExternalDynamicLoader {
        use std::sync::OnceLock;
        static INSTANCE: OnceLock<GEExternalDynamicLoader> = OnceLock::new();
        INSTANCE.get_or_init(|| GEExternalDynamicLoader::new())
    }

    fn new() -> Self {
        Self {
            lib_handle: None,
            create_object_func: None,
        }
    }

    /// Create a GEX object by type. Tries the plugin first, falls back to defaults.
    /// Returns a raw pointer that the caller must wrap in the appropriate Rust type.
    pub fn create_gex_object_by_type(
        &self,
        object_type: u32,
        len: u32,
        param: *mut c_void,
    ) -> *mut c_void {
        // Try the loaded function first
        if let Some(func) = self.create_object_func {
            unsafe {
                let result = func(object_type, len, param);
                if !result.is_null() {
                    return result;
                }
            }
        }

        // Fallback: return null to indicate the plugin is unavailable.
        // Callers should fall back to built-in implementations.
        std::ptr::null_mut()
    }
}

impl Drop for GEExternalDynamicLoader {
    fn drop(&mut self) {
        // Would dlclose the lib_handle if loaded
        self.lib_handle = None;
        self.create_object_func = None;
    }
}

// SAFETY: This is a singleton that manages its own lifecycle.
unsafe impl Send for GEExternalDynamicLoader {}
unsafe impl Sync for GEExternalDynamicLoader {}
