use std::sync::{Arc, Mutex};
use std::ptr;

static CALLBACK: Mutex<Option<Box<dyn Fn(Arc<crate::RSOcclusionData>) + Send>>> = Mutex::new(None);

pub fn register_occlusion_change_callback<F: Fn(Arc<crate::RSOcclusionData>) + 'static + Send>(cb: F) {
    let mut guard = CALLBACK.lock().unwrap();
    *guard = Some(Box::new(cb));
}

/// For testing/mock RS: triggers the registered occlusion change callback from any thread.
pub fn trigger_occlusion_change(data: crate::RSOcclusionData) {
    if let Some(ref cb) = *CALLBACK.lock().unwrap() {
        cb(Arc::new(data));
    }
}

/// C‑compatible entry point called by the Render Service when occlusion data changes.
/// The RS passes a pointer to a valid RSOcclusionData; we clone the data, then invoke the
/// registered Rust callback.  In production this is linked via FFI; currently a placeholder.
#[no_mangle]
pub extern "C" fn on_occlusion_changed(data: *const crate::RSOcclusionData) {
    if data.is_null() {
        return;
    }
    let data_ref = unsafe { &*data };
    let cloned = data_ref.clone();
    trigger_occlusion_change(cloned);
}

/// Stub for RSNode::Animate. Executes the provided closure immediately.
/// In production, this function would use the Render Service to schedule an animation
/// with the given duration and curve. For now, the bounds update is applied instantly.
pub fn rs_node_animate<F: FnOnce()>(_duration: u32, _curve: i32, f: F) {
    f();
}
