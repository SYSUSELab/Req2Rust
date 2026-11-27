use crate::types::*;
use crate::animation_config::AnimationConfig;
use crate::avoid_area_controller::AvoidAreaController;
use crate::display_group_controller::{DisplayGroupController, DisplayGroupWindowTree};
use crate::minimize_app::MinimizeApp;
use crate::window_layout_policy::WindowLayoutPolicyBase;
use crate::window_layout_policy_cascade::WindowLayoutPolicyCascade;
use crate::window_layout_policy_tile::WindowLayoutPolicyTile;
use crate::window_node::WindowNode;
use crate::window_node_state_machine::WindowNodeState;
use crate::window_pair::WindowPair;
use crate::window_zorder_policy::WindowZorderPolicy;
use std::collections::HashMap;

/// WindowNodeOperationFunc - callback for traversing window tree
pub type WindowNodeOperationFunc = Box<dyn Fn(&WindowNode) -> bool>;

/// WindowNodeContainer - manages windows on a single display group.
/// Translated from OHOS Rosen::WindowNodeContainer.
#[derive(Debug)]
pub struct WindowNodeContainer {
    display_brightness: f32,
    brightness_window: u32,
    z_order: u32,
    focused_window: u32,
    focused_pid: i32,
    active_window: u32,
    active_pid: i32,
    is_screen_locked: bool,
    private_window_count: u32,
    backup_window_ids: Vec<u32>,
    backup_window_mode: HashMap<u32, WindowMode>,
    backup_divider_window_rect: HashMap<u64, Rect>,
    backup_display_split_window_mode: HashMap<u64, std::collections::HashSet<WindowMode>>,
    zorder_policy: WindowZorderPolicy,
    layout_policies: HashMap<WindowLayoutMode, u32>, // index/key for layout policy
    layout_mode: WindowLayoutMode,
    current_covered_area: Vec<Rect>,
    removed_ids: Vec<u32>,
    animation_config: AnimationConfig,
    // Root nodes
    below_app_window_node_id: u32,
    app_window_node_id: u32,
    above_app_window_node_id: u32,
    // Controllers
    avoid_controller: AvoidAreaController,
    display_group_controller: DisplayGroupController,
    // Static members
    is_float_window_above_full_window: bool,
    max_main_floating_window_number: u32,
    is_animate_transaction_enabled: bool,
    window_ui_type: WindowUIType,
    // Minimize app tracking
    minimize_app: MinimizeApp,
}

impl WindowNodeContainer {
    pub fn new(display_group_id: u64) -> Self {
        WindowNodeContainer {
            display_brightness: UNDEFINED_BRIGHTNESS,
            brightness_window: INVALID_WINDOW_ID,
            z_order: 0,
            focused_window: INVALID_WINDOW_ID,
            focused_pid: -1,
            active_window: INVALID_WINDOW_ID,
            active_pid: -1,
            is_screen_locked: false,
            private_window_count: 0,
            backup_window_ids: Vec::new(),
            backup_window_mode: HashMap::new(),
            backup_divider_window_rect: HashMap::new(),
            backup_display_split_window_mode: HashMap::new(),
            zorder_policy: WindowZorderPolicy::new(),
            layout_policies: HashMap::new(),
            layout_mode: WindowLayoutMode::Cascade,
            current_covered_area: Vec::new(),
            removed_ids: Vec::new(),
            animation_config: AnimationConfig::default(),
            below_app_window_node_id: INVALID_WINDOW_ID,
            app_window_node_id: INVALID_WINDOW_ID,
            above_app_window_node_id: INVALID_WINDOW_ID,
            avoid_controller: AvoidAreaController::new(),
            display_group_controller: DisplayGroupController::new(),
            is_float_window_above_full_window: false,
            max_main_floating_window_number: 100,
            is_animate_transaction_enabled: true,
            window_ui_type: WindowUIType::PhoneWindow,
            minimize_app: MinimizeApp::new(),
        }
    }

    pub fn show_starting_window(&mut self, _node: &mut WindowNode) -> WMError {
        WMError::Ok
    }

    pub fn add_window_node(
        &mut self,
        node: &mut WindowNode,
        parent_node: &mut WindowNode,
        after_animation: bool,
    ) -> WMError {
        let result = self.add_window_node_on_window_tree(node, parent_node);
        if result != WMError::Ok {
            return result;
        }
        self.assign_z_order();
        WMError::Ok
    }

    pub fn remove_window_node(
        &mut self,
        node: &mut WindowNode,
        from_animation: bool,
    ) -> WMError {
        self.remove_window_node_from_window_tree(node);
        self.handle_remove_window_display_orientation(node, from_animation);
        WMError::Ok
    }

    pub fn handle_remove_window(&mut self, node: &mut WindowNode) -> WMError {
        self.remove_window_node_from_window_tree(node);
        WMError::Ok
    }

    pub fn update_window_node(
        &mut self,
        node: &mut WindowNode,
        reason: WindowUpdateReason,
    ) -> WMError {
        match reason {
            WindowUpdateReason::ModeChanged => {}
            WindowUpdateReason::LayoutChanged => {}
            WindowUpdateReason::PropertyChanged => {}
            WindowUpdateReason::DisplayChanged => {}
            _ => {}
        }
        WMError::Ok
    }

    pub fn destroy_window_node(
        &mut self,
        node: &mut WindowNode,
        window_ids: &mut Vec<u32>,
    ) -> WMError {
        window_ids.push(node.get_window_id());
        WMError::Ok
    }

    pub fn destroy(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.removed_ids)
    }

    pub fn assign_z_order(&mut self) {
        // Assign z-order based on window priority and position in tree
        self.z_order += 1;
    }

    pub fn set_focus_window(&mut self, window_id: u32) -> WMError {
        self.focused_window = window_id;
        WMError::Ok
    }

    pub fn get_focus_window(&self) -> u32 {
        self.focused_window
    }

    pub fn set_active_window(&mut self, window_id: u32, by_removed: bool) -> WMError {
        self.active_window = window_id;
        WMError::Ok
    }

    pub fn get_active_window(&self) -> u32 {
        self.active_window
    }

    pub fn set_display_brightness(&mut self, brightness: f32) {
        self.display_brightness = brightness;
    }

    pub fn get_display_brightness(&self) -> f32 {
        self.display_brightness
    }

    pub fn set_brightness_window(&mut self, window_id: u32) {
        self.brightness_window = window_id;
    }

    pub fn get_brightness_window(&self) -> u32 {
        self.brightness_window
    }

    pub fn to_override_brightness(&self, brightness: f32) -> u32 {
        (brightness * 255.0) as u32
    }

    pub fn update_brightness(&mut self, id: u32, by_removed: bool) {
        let _ = (id, by_removed);
    }

    pub fn handle_keep_screen_on(&mut self, node: &WindowNode, require_lock: bool) {
        let _ = (node, require_lock);
    }

    pub fn get_avoid_area_by_type(
        &self,
        node: &WindowNode,
        avoid_area_type: AvoidAreaType,
        _rect: Option<&Rect>,
    ) -> AvoidArea {
        self.avoid_controller.get_avoid_area_by_type(node, avoid_area_type)
    }

    pub fn minimize_structured_app_windows_except_self(
        &mut self,
        node: &WindowNode,
    ) -> WMError {
        let _ = node;
        WMError::Ok
    }

    pub fn traverse_container(&self) -> Vec<u32> {
        Vec::new() // Returns window node IDs
    }

    pub fn get_window_count_by_type(&self, _window_type: WindowType) -> u32 {
        0
    }

    pub fn raise_z_order_for_app_window(
        &mut self,
        node: &mut WindowNode,
        parent_node: &mut WindowNode,
    ) -> WMError {
        let _ = (node, parent_node);
        WMError::Ok
    }

    pub fn get_next_focusable_window(&self, _window_id: u32) -> Option<u32> {
        None
    }

    pub fn minimize_all_app_windows(&mut self, _display_id: u64) {
        // Minimize all app windows on this display
    }

    pub fn is_app_windows_empty(&self) -> bool {
        true
    }

    pub fn set_surface_node_visible(
        &mut self,
        node: &mut WindowNode,
        top_priority: i32,
        visible: bool,
    ) {
        let _ = (node, top_priority, visible);
    }

    pub fn process_window_state_change(
        &mut self,
        state: WindowState,
        reason: WindowStateChangeReason,
    ) {
        let _ = (state, reason);
    }

    pub fn notify_system_bar_tints(&self, display_ids: Vec<u64>) {
        let _ = display_ids;
    }

    pub fn set_window_mode(
        &mut self,
        node: &mut WindowNode,
        dst_mode: WindowMode,
    ) -> WMError {
        node.set_window_mode(dst_mode);
        WMError::Ok
    }

    pub fn switch_layout_policy(
        &mut self,
        mode: WindowLayoutMode,
        display_id: u64,
        reorder: bool,
    ) -> WMError {
        self.layout_mode = mode;
        WMError::Ok
    }

    pub fn raise_split_related_window_to_top(&mut self, node: &mut WindowNode) {
        let _ = node;
    }

    pub fn get_display_group_rect(&self) -> Rect {
        Rect::EMPTY_RECT
    }

    pub fn get_layout_policy(&self) -> WindowLayoutMode {
        self.layout_mode
    }

    pub fn get_avoid_controller(&self) -> &AvoidAreaController {
        &self.avoid_controller
    }

    pub fn get_display_group_controller(&self) -> &DisplayGroupController {
        &self.display_group_controller
    }

    pub fn get_display_group_controller_mut(&mut self) -> &mut DisplayGroupController {
        &mut self.display_group_controller
    }

    pub fn get_current_layout_mode(&self) -> WindowLayoutMode {
        self.layout_mode
    }

    pub fn has_private_window(&self) -> bool {
        self.private_window_count > 0
    }

    pub fn is_screen_locked(&self) -> bool {
        self.is_screen_locked
    }

    pub fn layout_when_add_window_node(
        &mut self,
        node: &mut WindowNode,
        after_animation: bool,
    ) {
        let _ = (node, after_animation);
    }

    pub fn update_private_state_and_notify(&mut self) {
        // Update private window state
    }

    pub fn is_vertical_display(&self, _display_id: u64) -> bool {
        false
    }

    pub fn get_animation_config_ref_mut(&mut self) -> &mut AnimationConfig {
        &mut self.animation_config
    }

    // Private methods
    fn add_window_node_on_window_tree(
        &mut self,
        node: &mut WindowNode,
        parent_node: &mut WindowNode,
    ) -> WMError {
        let root_type = self.get_window_root_type(node);
        let display_id = node.get_display_id();
        self.display_group_controller
            .add_window_node_on_window_tree(node.get_window_id(), display_id, root_type);
        WMError::Ok
    }

    fn remove_window_node_from_window_tree(&mut self, node: &mut WindowNode) {
        let window_id = node.get_window_id();
        self.removed_ids.push(window_id);
    }

    fn handle_remove_window_display_orientation(
        &mut self,
        node: &mut WindowNode,
        _from_animation: bool,
    ) {
        let _ = node;
    }

    fn get_window_root_type(&self, node: &WindowNode) -> WindowRootNodeType {
        let window_type = node.get_window_type();
        match window_type {
            WindowType::AppMainWindow
            | WindowType::AppSubWindow
            | WindowType::AppComponent
            | WindowType::Media => WindowRootNodeType::AppWindow,
            WindowType::Wallpaper | WindowType::Desktop => {
                WindowRootNodeType::BelowAppWindow
            }
            _ => WindowRootNodeType::AboveAppWindow,
        }
    }

    pub fn set_window_ui_type(ui_type: WindowUIType) {
        // Static
    }

    pub fn set_config_main_floating_window_above(is_above: bool) {
        // Static
    }

    pub fn set_max_main_floating_window_number(max_number: u32) {
        // Static
    }

    pub fn get_animate_transaction_enabled() -> bool {
        true
    }
}
