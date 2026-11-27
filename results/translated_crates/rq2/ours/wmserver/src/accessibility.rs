pub use crate::*;

// 实现无障碍连接功能: 在窗口添加/移除/属性更新时通知无障碍代理, 并提供按显示/屏幕组查询所有窗口信息。

use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use crate::{WMError, AccessibilityWindowInfo, WindowRoot, WindowNode, WindowNodeContainer};
use crate::agent::WindowManagerAgentController;

pub struct AccessibilityConnection {
    root: Arc<Mutex<WindowRoot>>,
    focused_window_map: Mutex<HashMap<u64, u32>>, // display_id -> last focus
}

impl AccessibilityConnection {
    pub fn new(root: Arc<Mutex<WindowRoot>>) -> Self {
        AccessibilityConnection {
            root,
            focused_window_map: Mutex::new(HashMap::new()),
        }
    }

    /// Single node notification
    pub fn notify_accessibility_window_info(&self, node: Arc<Mutex<WindowNode>>, update_type: i32, agent_controller: &WindowManagerAgentController) -> WMError {
        if let Ok(node_lock) = node.lock() {
            let display_id = node_lock.display_id;
            let nodes = vec![node.clone()];
            self.notify_with_nodes(display_id, &nodes, update_type, agent_controller)
        } else {
            WMError::DoNothing
        }
    }

    /// Multiple nodes for a given display
    pub fn notify_accessibility_window_info_display(&self, display_id: u64, nodes: &[Arc<Mutex<WindowNode>>], update_type: i32, agent_controller: &WindowManagerAgentController) -> WMError {
        if nodes.is_empty() {
            return WMError::NullPtr;
        }
        self.notify_with_nodes(display_id, nodes, update_type, agent_controller)
    }

    /// All nodes on a given display
    pub fn notify_accessibility_window_info_all(&self, display_id: u64, update_type: i32, agent_controller: &WindowManagerAgentController) -> WMError {
        let root_guard = self.root.lock().unwrap();
        let container = match root_guard.get_container(display_id) {
            Some(c) => c,
            None => return WMError::NullPtr,
        };
        let nodes = container.traverse_real_nodes();
        drop(root_guard);
        if nodes.is_empty() {
            return WMError::NullPtr;
        }
        self.notify_with_nodes(display_id, &nodes, update_type, agent_controller)
    }

    /// Internal combined notification
    fn notify_with_nodes(&self, display_id: u64, nodes: &[Arc<Mutex<WindowNode>>], update_type: i32, agent_controller: &WindowManagerAgentController) -> WMError {
        let focused;
        {
            let root_guard = self.root.lock().unwrap();
            let container = match root_guard.get_container(display_id) {
                Some(c) => c,
                None => return WMError::NullPtr,
            };
            focused = container.focused_window.unwrap_or(0);
            self.update_focus_change_event(display_id, focused, agent_controller);
        }
        let infos = self.fill_accessibility_window_info(nodes, focused);
        if infos.is_empty() {
            return WMError::OK;
        }
        agent_controller.notify_accessibility_window_info(&infos, update_type);
        WMError::OK
    }

    fn fill_accessibility_window_info(&self, nodes: &[Arc<Mutex<WindowNode>>], focused_window: u32) -> Vec<AccessibilityWindowInfo> {
        let mut infos = Vec::new();
        for node_arc in nodes {
            if let Ok(node) = node_arc.lock() {
                let info = AccessibilityWindowInfo {
                    wid: node.id as i32,
                    window_rect: node.property.rect,
                    focused: node.id == focused_window,
                    display_id: node.display_id,
                    layer: node.layer, // populated by assign_z_order
                    mode: node.property.mode,
                    type_: node.property.type_,
                    is_decor_enable: node.property.decor_enable,
                };
                infos.push(info);
            }
        }
        infos
    }

    pub fn get_accessibility_window_info(&self) -> Vec<AccessibilityWindowInfo> {
        let mut infos = Vec::new();
        let display_ids = crate::display_manager::get_all_display_ids();
        let mut seen_screen_groups = std::collections::HashSet::new();
        let root = self.root.lock().unwrap();
        // If display manager returns no display, fallback to containers' keys
        let effective_ids: Vec<u64> = if display_ids.is_empty() {
            root.containers.keys().cloned().collect()
        } else {
            display_ids
        };
        for display_id in effective_ids {
            let screen_group_id = crate::display_manager::get_screen_group_id_by_display_id(display_id);
            if seen_screen_groups.contains(&screen_group_id) {
                continue;
            }
            if let Some(container) = root.get_container(display_id) {
                seen_screen_groups.insert(screen_group_id);
                let nodes = container.traverse_real_nodes();
                let focused = container.focused_window.unwrap_or(0);
                let mut new_infos = self.fill_accessibility_window_info(&nodes, focused);
                infos.append(&mut new_infos);
            }
        }
        infos
    }

    fn update_focus_change_event(&self, display_id: u64, focus_window_id: u32, agent_controller: &WindowManagerAgentController) {
        let mut map = self.focused_window_map.lock().unwrap();
        let mut focus_change = false;
        if let Some(&last_focus) = map.get(&display_id) {
            if focus_window_id != last_focus {
                focus_change = true;
                map.insert(display_id, focus_window_id);
            }
        } else {
            map.insert(display_id, focus_window_id);
            if focus_window_id != 0 {
                focus_change = true;
            }
        }
        drop(map);
        if focus_change && focus_window_id != 0 {
            let focus_node = {
                let root_guard = self.root.lock().unwrap();
                root_guard.get_node(focus_window_id)
            };
            if let Some(node_arc) = focus_node {
                let nodes = vec![node_arc];
                let infos = self.fill_accessibility_window_info(&nodes, focus_window_id);
                agent_controller.notify_accessibility_window_info(&infos, 4); // WINDOW_UPDATE_FOCUSED = 4
            }
        }
    }

    pub fn on_window_added(&self, node: Arc<Mutex<WindowNode>>, agent_controller: &WindowManagerAgentController) -> WMError {
        let display_id;
        let mut nodes = Vec::new();
        {
            let node_lock = node.lock().unwrap();
            display_id = node_lock.display_id;
            nodes.push(node.clone());
            for child_arc in &node_lock.children {
                if let Ok(child) = child_arc.lock() {
                    if child.current_visibility {
                        nodes.push(child_arc.clone());
                    }
                }
            }
        }
        self.notify_accessibility_window_info_display(display_id, &nodes, 1, agent_controller)
    }

    pub fn on_window_removed(&self, node: Arc<Mutex<WindowNode>>, agent_controller: &WindowManagerAgentController) -> WMError {
        let display_id;
        let mut nodes = Vec::new();
        {
            let node_lock = node.lock().unwrap();
            display_id = node_lock.display_id;
            nodes.push(node.clone());
            for child_arc in &node_lock.children {
                nodes.push(child_arc.clone());
            }
        }
        self.notify_accessibility_window_info_display(display_id, &nodes, 2, agent_controller)
    }

    pub fn on_window_updated(&self, node: Arc<Mutex<WindowNode>>, agent_controller: &WindowManagerAgentController) -> WMError {
        self.notify_accessibility_window_info(node, 3, agent_controller) // WINDOW_UPDATE_UPDATED = 3
    }
}
