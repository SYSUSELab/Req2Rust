use crate::types::*;
use crate::avoid_area_controller::AvoidAreaController;
use crate::display_group_controller::DisplayGroupController;
use crate::display_group_info::DisplayGroupInfo;
use crate::minimize_app::MinimizeApp;
use crate::window_node::WindowNode;
use crate::window_node_container::WindowNodeContainer;
use crate::window_pair::WindowPair;
use crate::window_property::WindowProperty;
use crate::window_root::WindowRoot;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

/// WindowController - controls window operations at the service level.
/// Translated from OHOS Rosen::WindowController.
pub struct WindowController {
    window_root_id: u64, // Simplified reference to WindowRoot
    input_window_monitor_id: u64, // Simplified reference
    accessibility_connection_id: u64,
    display_zoom_controller_id: u64,
    window_id_counter: AtomicU32,
    sys_bar_win_id: HashMap<WindowType, u32>,
    is_screen_locked: bool,
    calling_window_restoring_rect: Rect,
    calling_window_id: u32,
    default_display_rect: Rect,
    is_boot_animation_stopped: bool,
    masking_surface_node_id: u64,
    style_id_map: HashMap<DragType, u32>,
    drag_frame_gravity: i32,
}

impl WindowController {
    pub fn new() -> Self {
        let mut sys_bar_win_id = HashMap::new();
        sys_bar_win_id.insert(WindowType::StatusBar, INVALID_WINDOW_ID);
        sys_bar_win_id.insert(WindowType::NavigationBar, INVALID_WINDOW_ID);

        let mut style_id_map = HashMap::new();
        style_id_map.insert(DragType::DragUndefined, 0); // MOUSE_ICON::DEFAULT
        style_id_map.insert(DragType::DragBottomOrTop, 1); // MOUSE_ICON::NORTH_SOUTH
        style_id_map.insert(DragType::DragLeftOrRight, 2); // MOUSE_ICON::WEST_EAST
        style_id_map.insert(DragType::DragLeftTopCorner, 3); // MOUSE_ICON::NORTH_WEST_SOUTH_EAST
        style_id_map.insert(DragType::DragRightTopCorner, 4); // MOUSE_ICON::NORTH_EAST_SOUTH_WEST

        WindowController {
            window_root_id: 0,
            input_window_monitor_id: 0,
            accessibility_connection_id: 0,
            display_zoom_controller_id: 0,
            window_id_counter: AtomicU32::new(INVALID_WINDOW_ID),
            sys_bar_win_id,
            is_screen_locked: false,
            calling_window_restoring_rect: Rect::EMPTY_RECT,
            calling_window_id: 0,
            default_display_rect: Rect::EMPTY_RECT,
            is_boot_animation_stopped: false,
            masking_surface_node_id: 0,
            style_id_map,
            drag_frame_gravity: INVALID_GRAVITY,
        }
    }

    pub fn gen_window_id(&self) -> u32 {
        self.window_id_counter.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn create_window(
        &mut self,
        property: &WindowProperty,
        surface_node_id: u64,
        pid: i32,
        uid: i32,
    ) -> (WindowNode, u32) {
        let window_id = self.gen_window_id();
        let mut node_prop = property.clone();
        node_prop.set_window_id(window_id);
        let node = WindowNode::new_with_pid(node_prop, surface_node_id, pid, uid);
        (node, window_id)
    }

    pub fn add_window_node(&mut self, root: &mut WindowRoot, property: &WindowProperty) -> WMError {
        // Simplified placeholder
        WMError::Ok
    }

    pub fn remove_window_node(
        &mut self,
        root: &mut WindowRoot,
        window_id: u32,
        from_animation: bool,
    ) -> WMError {
        root.remove_window_node(window_id, from_animation)
    }

    pub fn destroy_window(
        &mut self,
        root: &mut WindowRoot,
        window_id: u32,
        only_self: bool,
    ) -> WMError {
        root.destroy_window(window_id, only_self)
    }

    pub fn request_focus(
        &mut self,
        root: &mut WindowRoot,
        window_id: u32,
    ) -> WMError {
        root.request_focus(window_id)
    }

    pub fn get_avoid_area_by_type(
        &self,
        root: &WindowRoot,
        window_id: u32,
        avoid_area_type: AvoidAreaType,
    ) -> AvoidArea {
        root.get_avoid_area_by_type(window_id, avoid_area_type)
    }

    pub fn minimize_all_app_windows(
        &mut self,
        root: &mut WindowRoot,
        display_id: u64,
    ) {
        root.minimize_all_app_windows(display_id);
    }

    pub fn set_window_layout_mode(
        &mut self,
        root: &mut WindowRoot,
        mode: WindowLayoutMode,
    ) -> WMError {
        root.set_window_layout_mode(0, mode)
    }

    pub fn get_snapshot(
        &self,
        root: &WindowRoot,
        window_id: i32,
    ) -> Option<Vec<u8>> {
        root.get_window_node(window_id as u32)
            .and_then(|node| node.get_snapshot().map(|s| s.to_vec()))
    }

    pub fn update_property(
        &mut self,
        root: &mut WindowRoot,
        property: &WindowProperty,
        action: PropertyChangeAction,
    ) -> WMError {
        if let Some(node) = root.get_window_node_mut(property.get_window_id()) {
            match action {
                PropertyChangeAction::ActionUpdateRect => {
                    node.set_window_rect(property.get_window_rect());
                }
                PropertyChangeAction::ActionUpdateMode => {
                    node.set_window_mode(property.get_window_mode());
                }
                PropertyChangeAction::ActionUpdateFlags => {
                    node.get_window_property_mut().set_window_flags(property.get_window_flags());
                }
                _ => {
                    node.set_window_property(property.clone());
                }
            }
            WMError::Ok
        } else {
            WMError::InvalidWindow
        }
    }

    pub fn set_window_gravity(
        &mut self,
        root: &mut WindowRoot,
        window_id: u32,
        gravity: WindowGravity,
        percent: u32,
    ) -> WMError {
        if let Some(node) = root.get_window_node_mut(window_id) {
            node.set_window_gravity(gravity, percent);
            WMError::Ok
        } else {
            WMError::InvalidWindow
        }
    }

    pub fn bind_dialog_target(
        &mut self,
        root: &mut WindowRoot,
        window_id: u32,
        target_token: u64,
    ) -> WMError {
        if let Some(node) = root.get_window_node_mut(window_id) {
            node.dialog_target_token = Some(target_token);
            WMError::Ok
        } else {
            WMError::InvalidWindow
        }
    }

    pub fn raise_to_app_top(
        &mut self,
        root: &mut WindowRoot,
        window_id: u32,
    ) -> WMError {
        let display_id = root.get_window_node(window_id)
            .map(|n| n.get_display_id())
            .unwrap_or(0);
        // Raise in z-order
        root.request_focus(window_id)
    }

    pub fn set_anchor_and_scale(
        x: i32,
        y: i32,
        scale: f32,
    ) {
        let _ = (x, y, scale);
    }

    pub fn set_anchor_offset(
        delta_x: i32,
        delta_y: i32,
    ) {
        let _ = (delta_x, delta_y);
    }

    pub fn off_window_zoom() {
        // Turn off window zoom
    }

    pub fn notify_display_state_change(
        &mut self,
        root: &mut WindowRoot,
        default_display_id: u64,
        display_info: &DisplayInfo,
        display_info_map: &HashMap<u64, DisplayInfo>,
        change_type: DisplayStateChangeType,
    ) {
        root.process_display_change(default_display_id, display_info, display_info_map, change_type);
    }

    pub fn get_accessibility_window_info(
        &self,
        _root: &WindowRoot,
        infos: &mut Vec<AccessibilityWindowInfo>,
    ) -> WMError {
        // Placeholder
        WMError::Ok
    }

    pub fn get_visibility_window_info(
        &self,
        root: &WindowRoot,
        infos: &mut Vec<WindowVisibilityInfo>,
    ) -> WMError {
        root.get_window_visibility_info(infos);
        WMError::Ok
    }

    pub fn get_unreliable_window_info(
        &self,
        root: &WindowRoot,
        window_id: i32,
        infos: &mut Vec<UnreliableWindowInfo>,
    ) -> WMError {
        root.get_unreliable_window_info(window_id, infos);
        WMError::Ok
    }

    pub fn change_mouse_style(
        &self,
        _window_id: u32,
        _move_drag_property: &MoveDragProperty,
    ) -> WMError {
        WMError::Ok
    }

    pub fn recover_default_mouse_style(&self, _window_id: u32) {
        // Recover default mouse icon
    }

    pub fn set_drag_frame_gravity(&mut self, drag_gravity: i32) {
        self.drag_frame_gravity = drag_gravity;
    }
}
