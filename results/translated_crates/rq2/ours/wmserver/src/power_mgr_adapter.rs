// FFI bindings to c2rust_adapter/power_mgr_adapter.cpp

extern "C" {
    fn OverrideDisplayBrightness(display_id: u32, value: u32) -> i32;
    fn RestoreDisplayBrightness(display_id: u32) -> i32;
}

/// Call the OHOS PowerMgr to override brightness.
pub fn override_display_brightness(display_id: u32, value: u32) {
    unsafe {
        OverrideDisplayBrightness(display_id, value);
    }
}

/// Call the OHOS PowerMgr to restore default brightness.
pub fn restore_display_brightness(display_id: u32) {
    unsafe {
        RestoreDisplayBrightness(display_id);
    }
}
