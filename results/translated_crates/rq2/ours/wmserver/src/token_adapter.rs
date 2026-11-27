//! Thin FFI adapter to forward call to the OHOS IWindow token.
//! This module mirrors c2rust_adapter/token_adapter.h.

extern "C" {
    fn RsSetWindowToken(window_id: u32, token_ptr: *mut std::ffi::c_void);
    fn RsRemoveWindowToken(window_id: u32);
    fn RsWindowTokenUpdateOccupiedAreaAndRect(
        window_id: u32,
        rect_x: i32, rect_y: i32, rect_w: u32, rect_h: u32,
        occupied_x: i32, occupied_y: i32, occupied_w: u32, occupied_h: u32,
        safe_height: u32,
        rs_transaction: *mut std::ffi::c_void,
    );
    fn RsTokenUpdateZoomTransform(
        window_id: u32,
        pivot_x: f32, pivot_y: f32,
        scale_x: f32, scale_y: f32,
        scale_z: f32,
        rotation_x: f32, rotation_y: f32,
        rotation_z: f32,
        translate_x: f32, translate_y: f32, translate_z: f32,
        is_on: bool,
    );
    fn RsTokenConsumeKeyEvent(
        window_id: u32,
        key_code: i32,
        action: i32,
        modifiers: i32,
        device_id: i32,
        timestamp: i64,
    );
}

use crate::KeyEvent;

/// Update the zoom transform for a window token.
/// This mirrors C++ windowToken_->UpdateZoomTransform(transform, is_on).
pub fn update_zoom_transform(window_id: u32, transform: &crate::Transform, is_on: bool) {
    let px = transform.pivot_x;
    let py = transform.pivot_y;
    let sx = transform.scale_x;
    let sy = transform.scale_y;
    let rx = transform.rotation_x;
    let ry = transform.rotation_y;
    let rz = transform.rotation;
    let tx = transform.translate_x;
    let ty = transform.translate_y;
    let tz = transform.translate_z;
    unsafe {
        RsTokenUpdateZoomTransform(window_id, px, py, sx, sy, 1.0, rx, ry, rz, tx, ty, tz, is_on);
    }
}

/// Call ConsumeKeyEvent on the window token.
/// This mirrors C++ windowToken_->ConsumeKeyEvent(event).
pub fn consume_key_event(window_id: u32, event: &KeyEvent) {
    let key_code = event.key_code;
    let action = event.action;
    let modifiers = event.modifiers;
    let device_id = event.device_id;
    let timestamp = event.timestamp;
    unsafe {
        RsTokenConsumeKeyEvent(window_id, key_code, action, modifiers, device_id, timestamp);
    }
}

/// Register an IWindow token for a window id.
/// Call this when the actual client token is available.
pub fn register_window_token(window_id: u32, token: usize) {
    unsafe { RsSetWindowToken(window_id, token as *mut std::ffi::c_void); }
}

/// Notify the client token about focus status change.
pub fn update_focus_status(window_id: u32, focused: bool, token_raw: usize) {
    // Placeholder: call C++ token via c2rust_adapter
    eprintln!("[token_adapter] update_focus_status window_id={} focused={} token_raw={:#x}", window_id, focused, token_raw);
    extern "C" {
        fn RsTokenUpdateFocusStatus(window_id: u32, focused: bool, token_ptr: *mut std::ffi::c_void);
    }
    unsafe { RsTokenUpdateFocusStatus(window_id, focused, token_raw as *mut std::ffi::c_void); }
}

/// Notify the client to update display id.
pub fn update_display_id(window_id: u32, old_display_id: u64, new_display_id: u64) {
    extern "C" {
        fn RsTokenUpdateDisplayId(window_id: u32, old_display_id: u64, new_display_id: u64);
    }
    unsafe {
        RsTokenUpdateDisplayId(window_id, old_display_id, new_display_id);
    }
}

/// Notify the client about the new occupied area and rect.
/// This mirrors the C++ IWindow::UpdateOccupiedAreaAndRect call.
pub fn update_occupied_area_and_rect(
    window_id: u32,
    rect: crate::Rect,
    occupied: crate::Rect,
    safe_height: u32,
) {
    let rx = rect.x;
    let ry = rect.y;
    let rw = rect.width;
    let rh = rect.height;
    let ox = occupied.x;
    let oy = occupied.y;
    let ow = occupied.width;
    let oh = occupied.height;
    unsafe {
        RsWindowTokenUpdateOccupiedAreaAndRect(
            window_id,
            rx as i32, ry as i32, rw, rh,
            ox as i32, oy as i32, ow, oh,
            safe_height,
            std::ptr::null_mut(),
        );
    }
}
