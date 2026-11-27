use crate::animation_config::AnimationConfig;
use crate::types::*;
use crate::window_node::WindowNode;
use crate::window_property::WindowProperty;

/// StartingWindow - handles app starting window (splash screen).
/// Translated from OHOS Rosen::StartingWindow.
pub struct StartingWindow {
    pub trans_animate_enable: bool,
    pub window_ui_type: WindowUIType,
    default_mode: WindowMode,
    animation_config: AnimationConfig,
}

impl StartingWindow {
    pub fn new() -> Self {
        StartingWindow {
            trans_animate_enable: true,
            window_ui_type: WindowUIType::PhoneWindow,
            default_mode: WindowMode::Undefined,
            animation_config: AnimationConfig::default(),
        }
    }

    pub fn create_window_node(
        info: &WindowTransitionInfo,
        win_id: u32,
    ) -> Option<WindowNode> {
        let mut property = WindowProperty::new();
        property.set_window_id(win_id);
        property.set_display_id(info.display_id);
        property.set_window_type(WindowType::AppLaunching);
        property.set_window_mode(WindowMode::Fullscreen);
        Some(WindowNode::new(property))
    }

    pub fn handle_client_window_create(
        node: &mut WindowNode,
        _window_id: &mut u32,
        _surface_node_id: u64,
        property: &mut WindowProperty,
        pid: i32,
        uid: i32,
    ) {
        node.set_calling_pid(pid);
        node.set_calling_uid(uid);
        node.set_window_property(property.clone());
    }

    pub fn draw_starting_window(
        &self,
        node: &mut WindowNode,
        _pixel_map: Option<&[u8]>,
        _bkg_color: u32,
        _is_cold_start: bool,
    ) -> WMError {
        // Draw starting window splash
        node.starting_window_shown = true;
        WMError::Ok
    }

    pub fn add_node_on_rs_tree(node: &mut WindowNode, is_multi_display: bool) {
        // Add staring window surface node to RS tree
    }

    pub fn release_start_win_surface_node(node: &mut WindowNode) {
        // Release starting window surface node
        node.starting_win_surface_node_id = 0;
    }

    pub fn set_default_window_mode(default_mode: WindowMode) {
        // Static setter
    }

    pub fn set_animation_config(config: AnimationConfig) {
        // Static setter
    }

    pub fn is_window_follow_parent(window_type: WindowType) -> bool {
        matches!(
            window_type,
            WindowType::AppSubWindow | WindowType::AppComponent
        )
    }
}
