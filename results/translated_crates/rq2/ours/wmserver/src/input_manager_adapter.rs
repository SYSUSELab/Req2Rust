use std::os::raw::c_void;
use std::sync::{Arc, Mutex};

use crate::drag_controller::{PointerEvent, MoveDragController};

// FFI bindings to c2rust_adapter/input_manager_adapter.cpp
extern "C" {
    fn StartInputEventListener(
        callback: extern "C" fn(
            window_id: i32,
            display_id: i32,
            pos_x: i32,
            pos_y: i32,
            point_id: i32,
            source_type: i32,
            action: i32,
            user_data: *mut c_void,
        ),
        user_data: *mut c_void,
    );
    fn StopInputEventListener();
}

// Global storage for the active MoveDragController so that the C callback can
// forward pointer events to it.
static MOVE_DRAG_CTRL: Mutex<Option<Arc<Mutex<MoveDragController>>>> = Mutex::new(None);

/// Start listening for pointer events. The provided `ctrl` will receive events.
pub fn register_move_drag_listener(ctrl: Arc<Mutex<MoveDragController>>) {
    let mut guard = MOVE_DRAG_CTRL.lock().unwrap();
    *guard = Some(ctrl);
    unsafe {
        StartInputEventListener(raw_pointer_event_callback, std::ptr::null_mut());
    }
}

/// Stop listening and clear the stored controller.
pub fn unregister_move_drag_listener() {
    let mut guard = MOVE_DRAG_CTRL.lock().unwrap();
    *guard = None;
    unsafe {
        StopInputEventListener();
    }
}

// C-compatible callback that forwards extracted pointer event fields to the
// MoveDragController.
extern "C" fn raw_pointer_event_callback(
    _window_id: i32,
    display_id: i32,
    pos_x: i32,
    pos_y: i32,
    point_id: i32,
    source_type: i32,
    action: i32,
    _user_data: *mut c_void,
) {
    let guard = MOVE_DRAG_CTRL.lock().unwrap();
    if let Some(ref ctrl) = *guard {
        let event = PointerEvent {
            target_display_id: display_id as u64,
            pos_x,
            pos_y,
            pointer_id: point_id,
            source_type,
            action,
        };
        if let Ok(state) = ctrl.lock() {
            state.consume_pointer_event(&event);
        }
    }
}
