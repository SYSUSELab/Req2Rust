//! WindowPair – split-pair operations with main-window check.

use std::sync::{Arc, Mutex};
use crate::WMError;
use crate::window_node::WindowRoot;
use crate::minimize_app::MinimizeApp;

pub struct SplitRatioConfig {
    // placeholder for split ratio configuration
    pub split_ratio: f32,
}

pub struct GroupWindowPair {
    root: Arc<Mutex<WindowRoot>>,
}

impl GroupWindowPair {
    pub fn new(root: Arc<Mutex<WindowRoot>>) -> Self {
        Self { root }
    }

    /// Validate that `window_id` refers to a main window.
    /// Used by split insertion / mode change handlers.
    pub fn require_main_window_id(&self, window_id: u32) -> WMError {
        let node_arc = {
            let root = self.root.lock().unwrap();
            match root.window_map.get(&window_id) {
                Some(arc) => Arc::clone(arc),
                None => {
                    eprintln!("GroupWindowPair: window {window_id} not found");
                    return WMError::InvalidParam;
                }
            }
        };
        let node_lock = node_arc.lock().unwrap();
        MinimizeApp::require_main_window_id(window_id, Some(&*node_lock))
    }

    /// Stub for split-pair insert (future implementation).
    pub fn try_insert_split(&self, window_id: u32) -> WMError {
        self.require_main_window_id(window_id)
    }
}
