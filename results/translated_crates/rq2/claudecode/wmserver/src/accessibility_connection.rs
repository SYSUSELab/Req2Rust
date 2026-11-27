use crate::types::*;
use crate::window_node::WindowNode;

/// AccessibilityConnection - handles accessibility window info.
/// Translated from OHOS Rosen::AccessibilityConnection.
pub struct AccessibilityConnection {
    focused_window_map: std::collections::HashMap<u64, u32>, // container_id -> focused_window
}

impl AccessibilityConnection {
    pub fn new() -> Self {
        AccessibilityConnection {
            focused_window_map: std::collections::HashMap::new(),
        }
    }

    pub fn notify_accessibility_window_info(
        &self,
        node: &WindowNode,
        update_type: WindowUpdateType,
    ) {
        let _ = (node, update_type);
    }

    pub fn get_accessibility_window_info(
        &self,
        _infos: &mut Vec<AccessibilityWindowInfo>,
    ) {
        // Fill accessibility window info
    }

    pub fn update_focus_change_event(&mut self, container_id: u64, focused_window: u32) {
        self.focused_window_map.insert(container_id, focused_window);
    }
}
