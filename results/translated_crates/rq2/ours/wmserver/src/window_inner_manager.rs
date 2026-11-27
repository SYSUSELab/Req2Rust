use crate::{WindowType, WindowProperty, WindowMode, Rect, SurfaceNodeHandle};
use crate::window_node::{WindowNode, WindowRoot};
use std::os::raw::c_void;
use std::sync::{Arc, Mutex, OnceLock, mpsc};

/// Opaque RSUIDirector pointer.  Rust never dereferences it; it only stores
/// and retrieves the value.  We mark it Send+Sync because the C++ side
/// assumes multi-threaded access is safe.
struct RSUIDirectorPtr(*mut c_void);
unsafe impl Send for RSUIDirectorPtr {}
unsafe impl Sync for RSUIDirectorPtr {}

/// Global storage for the RSUIDirector pointer set during service init
/// when SceneBoard is disabled.
static RS_UI_DIRECTOR: OnceLock<RSUIDirectorPtr> = OnceLock::new();

/// Manages the inner window service, responsible for creating system bar windows.
pub struct WindowInnerManager;

impl WindowInnerManager {
    /// Start the inner manager: creates status bar and navigation bar window nodes
    /// and registers them in the window root.
    pub fn start(root: &Arc<Mutex<WindowRoot>>, _enable_recent_holder: bool) {
        let mut root_guard = root.lock().unwrap();

        // Status bar
        let status_id = 100; // temporary ID; real implementation should use proper ID allocator
        let mut status_prop = WindowProperty::new(WindowType::SystemBar, WindowMode::Fullscreen);
        status_prop.surface_node = Some(SurfaceNodeHandle::new(1));
        status_prop.rect = Rect::new(0, 0, 1080, 72);
        let status_node = Arc::new(Mutex::new(WindowNode::new(status_id, status_prop)));
        {
            let mut node = status_node.lock().unwrap();
            node.display_id = 0;
            node.priority = crate::window_node::STATUS_BAR_PRIORITY;
        }
        let _ = root_guard.add_node(status_node, 0);

        // Navigation bar
        let nav_id = 101;
        let mut nav_prop = WindowProperty::new(WindowType::NavigationBar, WindowMode::Fullscreen);
        nav_prop.surface_node = Some(SurfaceNodeHandle::new(2));
        nav_prop.rect = Rect::new(0, 2000, 1080, 126);
        let nav_node = Arc::new(Mutex::new(WindowNode::new(nav_id, nav_prop)));
        {
            let mut node = nav_node.lock().unwrap();
            node.display_id = 0;
            node.priority = crate::window_node::NAVIGATION_BAR_PRIORITY;
        }
        let _ = root_guard.add_node(nav_node, 0);
    }

    /// Store the RSUIDirector pointer.  Only called when SceneBoard is
    /// disabled.  The pointer MUST NOT be dereferenced from Rust; it is
    /// an opaque handle used later by C++ callbacks.
    pub fn set_rs_ui_director(ptr: *mut c_void) {
        let _ = RS_UI_DIRECTOR.set(RSUIDirectorPtr(ptr));
        // If a previous value existed, log a warning (should not happen).
    }

    /// Returns the stored RSUIDirector pointer, if set.
    pub fn get_rs_ui_director() -> Option<*mut c_void> {
        RS_UI_DIRECTOR.get().map(|p| p.0)
    }

    /// Check whether an RSUIDirector has been set (non-null).
    pub fn has_rs_ui_director() -> bool {
        RS_UI_DIRECTOR.get().map_or(false, |p| !p.0.is_null())
    }
}

/// Global storage for the event sender used by the RSUIDirector task runner callback.
/// Set only when SceneBoard is disabled.
static SCENE_BOARD_EVENT_SENDER: OnceLock<mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>> = OnceLock::new();

/// Store the sender so that the RSUIDirector callback can access it.
pub(crate) fn store_scene_board_event_sender(sender: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>) {
    let _ = SCENE_BOARD_EVENT_SENDER.set(sender);
}

/// C callback registered as the UITaskRunner for RSUIDirector when SceneBoard is disabled.
/// The context parameter is a pointer to a heap-allocated std::function<void()> provided by the
/// C++ adapter. In the current stub environment it simply posts a no-op to exercise the
/// event loop.
pub(crate) extern "C" fn rs_ui_task_runner_callback(_context: *mut std::os::raw::c_void) {
    if let Some(sender) = SCENE_BOARD_EVENT_SENDER.get() {
        let _ = sender.send(Box::new(move || {}));
    }
}
