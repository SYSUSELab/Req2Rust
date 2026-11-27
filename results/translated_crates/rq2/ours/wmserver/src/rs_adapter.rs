
use std::os::raw::c_void;

// FFI bindings to c2rust_adapter/rs_adapter.cpp

extern "C" {
    fn RsFlushImplicitTransaction();
    fn RsSurfaceNodeSetBounds(node_id: u64, x: i32, y: i32, w: u32, h: u32);
    fn RsSurfaceNodeCommit(node_id: u64);
    // vsync: returns a handle; callback is invoked on the RS render thread.
    fn RsRequestVsync(surface_node_id: u64, callback: extern "C" fn(i64, *mut c_void), user_data: *mut c_void) -> u64;
    fn RsCancelVsync(vsync_id: u64);
}

/// Flush pending RS transactions.
pub fn flush_rs_transaction() {
    unsafe { RsFlushImplicitTransaction(); }
}

/// Set the bounds of a surface node identified by `node_id`.
pub fn surface_node_set_bounds(node_id: u64, x: i32, y: i32, w: u32, h: u32) {
    unsafe { RsSurfaceNodeSetBounds(node_id, x, y, w, h); }
}

/// Commit pending surface node changes.
pub fn surface_node_commit(node_id: u64) {
    unsafe { RsSurfaceNodeCommit(node_id); }
}

// ---------------------------------------------------------------------------
// Vsync callback bridge
// ---------------------------------------------------------------------------

/// Type alias for the Rust side vsync callback (called **once** per request).
pub type VsyncOnceCallback = Box<dyn FnOnce(i64) + Send>;

// C-compatible trampoline: interprets `user_data` as a pointer to a
// `VsyncOnceCallback` and calls it.
extern "C" fn vsync_callback(timestamp: i64, user_data: *mut c_void) {
    if user_data.is_null() {
        return;
    }
    unsafe {
        let callback: Box<VsyncOnceCallback> = Box::from_raw(user_data as *mut VsyncOnceCallback);
        (*callback)(timestamp);
    }
}

/// Request a single vsync callback for the given surface node.
/// The `callback` will be invoked exactly once on the next vsync.
pub fn request_vsync(surface_node_id: u64, callback: VsyncOnceCallback) -> u64 {
    let user_data = Box::into_raw(Box::new(callback)) as *mut c_void;
    unsafe { RsRequestVsync(surface_node_id, vsync_callback, user_data) }
}


// Focus app info registration (RS side)
extern "C" {
    fn RsSetFocusAppInfo(pid: u32, uid: u32, bundle_name: *const u8, bundle_len: u32, ability_name: *const u8, ability_len: u32, focus_node_id: u64);
}

pub fn set_focus_app_info(info: &crate::FocusAppInfo) {
    let pid = info.pid;
    let uid = info.uid;
    let focus_node_id = info.focus_node_id;
    let bundle_bytes = info.bundle_name.as_bytes();
    let ability_bytes = info.ability_name.as_bytes();
    let bundle_ptr = bundle_bytes.as_ptr();
    let bundle_len = bundle_bytes.len() as u32;
    let ability_ptr = ability_bytes.as_ptr();
    let ability_len = ability_bytes.len() as u32;
    unsafe {
        RsSetFocusAppInfo(pid, uid, bundle_ptr, bundle_len, ability_ptr, ability_len, focus_node_id);
    }
}
