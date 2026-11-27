use crate::types::*;
use crate::window_controller::WindowController;
use crate::window_node::WindowNode;
use crate::window_node_container::WindowNodeContainer;
use crate::window_property::WindowProperty;
use crate::window_root::WindowRoot;
use std::collections::HashMap;

/// WindowManagerService - the main service implementation.
/// Translated from OHOS Rosen::WindowManagerService (a SystemAbility + WindowManagerStub).
pub struct WindowManagerService {
    window_root: WindowRoot,
    window_controller: WindowController,
    name: String,
    system_config: SystemConfig,
    hot_zones_config: ModeChangeHotZonesConfig,
    starting_open: bool,
    maximize_mode: MaximizeMode,
}

impl WindowManagerService {
    pub fn new() -> Self {
        WindowManagerService {
            window_root: WindowRoot::new(|event, _remote_object| {
                // Default event handling
                match event {
                    crate::window_root::WindowEvent::RemoteDied => {
                        // Handle remote death
                    }
                }
            }),
            window_controller: WindowController::new(),
            name: "WindowManagerService".to_string(),
            system_config: SystemConfig::default(),
            hot_zones_config: ModeChangeHotZonesConfig::default(),
            starting_open: true,
            maximize_mode: MaximizeMode::ModeRecover,
        }
    }

    pub fn init(&mut self) -> bool {
        // Initialize service
        true
    }

    // ===== WindowManager interface methods =====

    pub fn create_window(
        &mut self,
        property: &WindowProperty,
        surface_node_id: u64,
        pid: i32,
        uid: i32,
    ) -> (WMError, WindowNode, u32) {
        let (_node, window_id) = self.window_controller
            .create_window(property, surface_node_id, pid, uid);
        let _ = self.window_root.save_window(WindowNode::new_empty());
        (WMError::Ok, _node, window_id)
    }

    pub fn add_window(
        &mut self,
        property: &WindowProperty,
    ) -> WMError {
        self.window_controller.add_window_node(&mut self.window_root, property)
    }

    pub fn remove_window(
        &mut self,
        window_id: u32,
        is_from_inner_kits: bool,
    ) -> WMError {
        self.window_controller.remove_window_node(&mut self.window_root, window_id, false)
    }

    pub fn destroy_window(
        &mut self,
        window_id: u32,
        only_self: bool,
    ) -> WMError {
        self.window_controller.destroy_window(&mut self.window_root, window_id, only_self)
    }

    pub fn request_focus(&mut self, window_id: u32) -> WMError {
        self.window_controller.request_focus(&mut self.window_root, window_id)
    }

    pub fn get_avoid_area_by_type(
        &self,
        window_id: u32,
        avoid_area_type: AvoidAreaType,
    ) -> AvoidArea {
        self.window_controller.get_avoid_area_by_type(
            &self.window_root,
            window_id,
            avoid_area_type,
        )
    }

    pub fn get_top_window_id(&self, main_win_id: u32, top_win_id: &mut u32) -> WMError {
        self.window_root.get_top_window_id(main_win_id, top_win_id)
    }

    pub fn minimize_all_app_windows(&mut self, display_id: u64) -> WMError {
        self.window_controller.minimize_all_app_windows(&mut self.window_root, display_id);
        WMError::Ok
    }

    pub fn toggle_shown_state_for_all_app_windows(&mut self) -> WMError {
        WMError::Ok
    }

    pub fn set_window_layout_mode(&mut self, mode: WindowLayoutMode) -> WMError {
        self.window_controller.set_window_layout_mode(&mut self.window_root, mode)
    }

    pub fn update_property(
        &mut self,
        property: &WindowProperty,
        action: PropertyChangeAction,
    ) -> WMError {
        self.window_controller.update_property(&mut self.window_root, property, action)
    }

    pub fn set_window_gravity(
        &mut self,
        window_id: u32,
        gravity: WindowGravity,
        percent: u32,
    ) -> WMError {
        self.window_controller.set_window_gravity(
            &mut self.window_root,
            window_id,
            gravity,
            percent,
        )
    }

    pub fn get_accessibility_window_info(
        &self,
        infos: &mut Vec<AccessibilityWindowInfo>,
    ) -> WMError {
        self.window_controller.get_accessibility_window_info(&self.window_root, infos)
    }

    pub fn get_visibility_window_info(
        &self,
        infos: &mut Vec<WindowVisibilityInfo>,
    ) -> WMError {
        self.window_controller.get_visibility_window_info(&self.window_root, infos)
    }

    pub fn get_unreliable_window_info(
        &self,
        window_id: i32,
        infos: &mut Vec<UnreliableWindowInfo>,
    ) -> WMError {
        self.window_controller.get_unreliable_window_info(&self.window_root, window_id, infos)
    }

    pub fn raise_to_app_top(&mut self, window_id: u32) -> WMError {
        self.window_controller.raise_to_app_top(&mut self.window_root, window_id)
    }

    pub fn get_snapshot(&self, window_id: i32) -> Option<Vec<u8>> {
        self.window_controller.get_snapshot(&self.window_root, window_id)
    }

    pub fn set_gesture_navigation_enabled(&mut self, enable: bool) -> WMError {
        self.window_root.set_gesture_navigation_enabled(enable)
    }

    pub fn get_system_config(&self) -> &SystemConfig {
        &self.system_config
    }

    pub fn bind_dialog_target(
        &mut self,
        window_id: u32,
        target_token: u64,
    ) -> WMError {
        self.window_controller.bind_dialog_target(
            &mut self.window_root,
            window_id,
            target_token,
        )
    }

    pub fn set_maximize_mode(&mut self, maximize_mode: MaximizeMode) {
        self.maximize_mode = maximize_mode;
    }

    pub fn get_maximize_mode(&self) -> MaximizeMode {
        self.maximize_mode
    }

    pub fn get_focus_window_info(&self, focus_info: &mut FocusChangeInfo) {
        // Placeholder - iterate over window nodes to find focused
    }

    pub fn set_anchor_and_scale(x: i32, y: i32, scale: f32) {
        WindowController::set_anchor_and_scale(x, y, scale);
    }

    pub fn set_anchor_offset(delta_x: i32, delta_y: i32) {
        WindowController::set_anchor_offset(delta_x, delta_y);
    }

    pub fn off_window_zoom() {
        WindowController::off_window_zoom();
    }

    pub fn notify_display_state_change(
        &mut self,
        default_display_id: u64,
        display_info: &DisplayInfo,
        display_info_map: &HashMap<u64, DisplayInfo>,
        change_type: DisplayStateChangeType,
    ) {
        self.window_controller.notify_display_state_change(
            &mut self.window_root,
            default_display_id,
            display_info,
            display_info_map,
            change_type,
        );
    }

    pub fn has_private_window(&self, display_id: u64) -> bool {
        self.window_root.has_private_window(display_id)
    }

    pub fn set_split_ratios(&mut self, split_ratio_numbers: Vec<f32>) {
        self.window_root.set_split_ratios(split_ratio_numbers);
    }

    pub fn get_total_window_num(&self) -> u32 {
        self.window_root.get_total_window_num()
    }
}
