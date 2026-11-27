use crate::types::*;
use crate::window_node::WindowNode;
use std::collections::{HashMap, HashSet};

/// AvoidControlType
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvoidControlType {
    AvoidNodeAdd = 0,
    AvoidNodeUpdate = 1,
    AvoidNodeRemove = 2,
    AvoidNodeUnknown = 3,
}

/// AvoidAreaController - manages window avoid areas (system bars, keyboard, etc.)
/// Translated from OHOS Rosen::AvoidAreaController.
#[derive(Debug)]
pub struct AvoidAreaController {
    overlay_window_map: HashMap<u32, u32>, // window id -> overlay window id (simplified)
    avoid_area_listener_nodes: HashSet<u32>,
    last_updated_avoid_area: HashMap<u32, HashMap<AvoidAreaType, AvoidArea>>,
    last_soft_input_keyboard_area_updated_window_id: u32,
    is_forbid_processing_window_change: bool,
}

impl AvoidAreaController {
    pub fn new() -> Self {
        AvoidAreaController {
            overlay_window_map: HashMap::new(),
            avoid_area_listener_nodes: HashSet::new(),
            last_updated_avoid_area: HashMap::new(),
            last_soft_input_keyboard_area_updated_window_id: 0,
            is_forbid_processing_window_change: false,
        }
    }

    pub fn update_avoid_area_listener(&mut self, node_id: u32, is_register_listener: bool) {
        if is_register_listener {
            self.avoid_area_listener_nodes.insert(node_id);
        } else {
            self.avoid_area_listener_nodes.remove(&node_id);
        }
    }

    pub fn process_window_change(
        &mut self,
        node: &WindowNode,
        avoid_type: AvoidControlType,
    ) {
        let node_id = node.get_window_id();
        match avoid_type {
            AvoidControlType::AvoidNodeAdd => {
                self.add_or_remove_overlay_window_if_need(node, true);
            }
            AvoidControlType::AvoidNodeUpdate => {
                self.update_overlay_window_if_need(node);
            }
            AvoidControlType::AvoidNodeRemove => {
                self.add_or_remove_overlay_window_if_need(node, false);
            }
            _ => {}
        }
    }

    /// Calculate avoid area for a node
    pub fn get_avoid_area_by_type(
        &self,
        node: &WindowNode,
        avoid_area_type: AvoidAreaType,
    ) -> AvoidArea {
        match avoid_area_type {
            AvoidAreaType::TypeSystem => self.get_avoid_area_system_type(node),
            AvoidAreaType::TypeKeyboard => self.get_avoid_area_keyboard_type(node),
            _ => AvoidArea::default(),
        }
    }

    fn add_or_remove_overlay_window_if_need(&mut self, node: &WindowNode, is_adding: bool) {
        let node_id = node.get_window_id();
        if is_adding {
            self.overlay_window_map.insert(node_id, node_id);
        } else {
            self.overlay_window_map.remove(&node_id);
        }
    }

    fn update_overlay_window_if_need(&mut self, node: &WindowNode) {
        let node_id = node.get_window_id();
        if self.overlay_window_map.contains_key(&node_id) {
            self.overlay_window_map.insert(node_id, node_id);
        }
    }

    fn get_avoid_area_system_type(&self, _node: &WindowNode) -> AvoidArea {
        // Calculate system bar avoid area - placeholder implementation
        let mut avoid_area = AvoidArea::default();
        // Status bar typically at top
        avoid_area.top_rect = Rect::new(0, 0, 0, 0); // placeholder
        // Navigation bar typically at bottom
        avoid_area.bottom_rect = Rect::new(0, 0, 0, 0); // placeholder
        avoid_area
    }

    fn get_avoid_area_keyboard_type(&self, _node: &WindowNode) -> AvoidArea {
        // Calculate keyboard avoid area - placeholder
        AvoidArea::default()
    }

    pub fn set_forbid_processing_window_change(&mut self, forbid: bool) {
        self.is_forbid_processing_window_change = forbid;
    }
}
