//! WindowGroupMgr – grouping operations with main-window guard.

use std::sync::{Arc, Mutex};
use crate::WMError;
use crate::window_node::WindowRoot;
use crate::minimize_app::MinimizeApp;

pub struct WindowGroupMgr {
    root: Arc<Mutex<WindowRoot>>,
}

impl WindowGroupMgr {
    pub fn new(root: Arc<Mutex<WindowRoot>>) -> Self {
        Self { root }
    }

    /// Move a mission (identified by window id) to the foreground.
    /// Returns InvalidParam if the window is not a main window.
    pub fn move_mission_to_foreground(&self, window_id: u32) -> WMError {
        let node_arc = {
            let root = self.root.lock().unwrap();
            match root.window_map.get(&window_id) {
                Some(arc) => Arc::clone(arc),
                None => {
                    eprintln!("move_mission_to_foreground: window {window_id} not found");
                    return WMError::InvalidParam;
                }
            }
        };
        let node_lock = node_arc.lock().unwrap();
        // Enforce main-window requirement before any action.
        MinimizeApp::require_main_window_id(window_id, Some(&*node_lock))
    }

    /// Placeholder for batch move.
    pub fn move_missions_to_foreground(&self, _ids: &[u32], _top_id: u32) -> WMError {
        WMError::OK
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window_node::WindowRoot;
    use crate::agent::WindowManagerAgentController;
    use std::sync::{Arc, Mutex};

    fn create_node(id: u32, ty: crate::WindowType) -> Arc<Mutex<crate::window_node::WindowNode>> {
        let mut prop = crate::WindowProperty::default();
        prop.type_ = ty;
        let node = crate::window_node::WindowNode::new(id, prop);
        Arc::new(Mutex::new(node))
    }

    fn dummy_root() -> Arc<Mutex<WindowRoot>> {
        let agent = Arc::new(Mutex::new(WindowManagerAgentController::new()));
        let mut root = WindowRoot::new(agent);
        let main = create_node(1, crate::WindowType::AppMain);
        let sub = create_node(2, crate::WindowType::AppSub);
        root.window_map.insert(1, main);
        root.window_map.insert(2, sub);
        Arc::new(Mutex::new(root))
    }

    #[test]
    fn test_move_main_window_ok() {
        let root = dummy_root();
        let mgr = WindowGroupMgr::new(Arc::clone(&root));
        assert_eq!(mgr.move_mission_to_foreground(1), WMError::OK);
    }

    #[test]
    fn test_move_sub_window_error() {
        let root = dummy_root();
        let mgr = WindowGroupMgr::new(Arc::clone(&root));
        assert_eq!(mgr.move_mission_to_foreground(2), WMError::InvalidParam);
    }

    #[test]
    fn test_move_missing_window_error() {
        let root = dummy_root();
        let mgr = WindowGroupMgr::new(Arc::clone(&root));
        assert_eq!(mgr.move_mission_to_foreground(999), WMError::InvalidParam);
    }
}
