use crate::types::*;
use crate::window_node_state_machine::WindowNodeStateMachine;
use crate::window_property::WindowProperty;

/// WindowNode - core window node in the window tree.
/// Translated from OHOS Rosen::WindowNode.
#[derive(Debug)]
pub struct WindowNode {
    // Public members
    pub parent: Option<Box<WindowNode>>, // Simplified: just Option
    pub children: Vec<WindowNode>,
    pub surface_node_id: u64,
    pub leash_win_surface_node_id: u64,
    pub starting_win_surface_node_id: u64,
    pub close_win_surface_node_id: u64,
    pub dialog_target_token: Option<u64>, // Simplified IRemoteObject to u64
    pub ability_token: Option<u64>,        // Simplified IRemoteObject to u64

    pub priority: i32,
    pub z_order: u32,
    pub requested_visibility: bool,
    pub current_visibility: bool,
    pub visibility_state: WindowVisibilityState,
    pub is_app_crash: bool,
    pub is_play_animation_show: bool,
    pub is_play_animation_hide: bool,
    pub starting_window_shown: bool,
    pub first_frame_available: bool,
    pub is_showing_on_multi_displays: bool,
    pub showing_displays: Vec<u64>,
    pub ability_info: AbilityInfo,
    pub state_machine: WindowNodeStateMachine,
    pub is_focused: bool,

    // Private fields
    property: WindowProperty,
    window_token: Option<u64>, // Simplified IWindow to u64
    entire_window_touch_hot_area: Rect,
    entire_window_pointer_hot_area: Rect,
    touch_hot_areas: Vec<Rect>,
    pointer_hot_areas: Vec<Rect>,
    snapshot: Option<Vec<u8>>, // Simplified PixelMap
    calling_pid: i32,
    input_calling_pid: i32,
    calling_uid: i32,
    window_size_change_reason: WindowSizeChangeReason,
}

impl WindowNode {
    /// Constructor with property and surface node
    pub fn new_with_surface(
        property: WindowProperty,
        surface_node_id: u64,
    ) -> Self {
        let ability_info = property.get_ability_info().clone();
        WindowNode {
            parent: None,
            children: Vec::new(),
            surface_node_id,
            leash_win_surface_node_id: 0,
            starting_win_surface_node_id: 0,
            close_win_surface_node_id: 0,
            dialog_target_token: None,
            ability_token: None,
            priority: 0,
            z_order: 0,
            requested_visibility: false,
            current_visibility: false,
            visibility_state: WindowVisibilityState::WindowLayerStateMax,
            is_app_crash: false,
            is_play_animation_show: false,
            is_play_animation_hide: false,
            starting_window_shown: false,
            first_frame_available: false,
            is_showing_on_multi_displays: false,
            showing_displays: Vec::new(),
            ability_info,
            state_machine: WindowNodeStateMachine::new(),
            is_focused: false,
            property,
            window_token: None,
            entire_window_touch_hot_area: Rect::EMPTY_RECT,
            entire_window_pointer_hot_area: Rect::EMPTY_RECT,
            touch_hot_areas: Vec::new(),
            pointer_hot_areas: Vec::new(),
            snapshot: None,
            calling_pid: 0,
            input_calling_pid: 0,
            calling_uid: 0,
            window_size_change_reason: WindowSizeChangeReason::Undefined,
        }
    }

    /// Constructor with full PID/UID info
    pub fn new_with_pid(
        property: WindowProperty,
        surface_node_id: u64,
        pid: i32,
        uid: i32,
    ) -> Self {
        let mut node = WindowNode::new_with_surface(property, surface_node_id);
        node.calling_pid = pid;
        node.calling_uid = uid;
        node.input_calling_pid = pid;
        node
    }

    /// Empty constructor
    pub fn new_empty() -> Self {
        WindowNode::new_with_surface(WindowProperty::new(), 0)
    }

    /// Constructor with property only
    pub fn new(property: WindowProperty) -> Self {
        WindowNode::new_with_surface(property, 0)
    }

    // ============ Setters ============

    pub fn set_display_id(&mut self, display_id: u64) {
        self.property.set_display_id(display_id);
    }

    pub fn set_entire_window_touch_hot_area(&mut self, rect: Rect) {
        self.entire_window_touch_hot_area = rect;
    }

    pub fn set_entire_window_pointer_hot_area(&mut self, rect: Rect) {
        self.entire_window_pointer_hot_area = rect;
    }

    pub fn set_window_rect(&mut self, rect: Rect) {
        self.property.set_window_rect(rect);
    }

    pub fn set_decor_enable(&mut self, decor_enable: bool) {
        self.property.set_decor_enable(decor_enable);
    }

    pub fn set_deco_status(&mut self, deco_status: bool) {
        self.property.set_deco_status(deco_status);
    }

    pub fn set_request_rect(&mut self, rect: Rect) {
        self.property.set_request_rect(rect);
    }

    pub fn set_window_property(&mut self, property: WindowProperty) {
        self.property.copy_from(&property);
    }

    pub fn set_system_bar_property(&mut self, wt: WindowType, prop: SystemBarProperty) {
        self.property.set_system_bar_property(wt, prop);
    }

    pub fn set_window_mode(&mut self, mode: WindowMode) {
        self.property.set_window_mode(mode);
    }

    pub fn set_brightness(&mut self, brightness: f32) {
        self.property.set_brightness(brightness);
    }

    pub fn set_focusable(&mut self, focusable: bool) {
        self.property.set_focusable(focusable);
    }

    pub fn set_touchable(&mut self, touchable: bool) {
        self.property.set_touchable(touchable);
    }

    pub fn set_turn_screen_on(&mut self, turn_screen_on: bool) {
        self.property.set_turn_screen_on(turn_screen_on);
    }

    pub fn set_keep_screen_on(&mut self, keep_screen_on: bool) {
        self.property.set_keep_screen_on(keep_screen_on);
    }

    pub fn set_calling_window(&mut self, window_id: u32) {
        self.property.set_calling_window(window_id);
    }

    pub fn set_input_event_calling_pid(&mut self, pid: i32) {
        self.input_calling_pid = pid;
    }

    pub fn set_calling_pid(&mut self, pid: i32) {
        self.calling_pid = pid;
    }

    pub fn set_calling_uid(&mut self, uid: i32) {
        self.calling_uid = uid;
    }

    pub fn set_window_token(&mut self, token: u64) {
        self.window_token = Some(token);
    }

    pub fn set_window_size_change_reason(&mut self, reason: WindowSizeChangeReason) {
        self.window_size_change_reason = reason;
        self.property.set_window_size_change_reason(reason);
    }

    pub fn set_requested_orientation(&mut self, orientation: Orientation) {
        self.property.set_requested_orientation(orientation);
    }

    pub fn set_showing_displays(&mut self, display_ids: Vec<u64>) {
        self.showing_displays = display_ids;
    }

    pub fn set_window_mode_support_type(&mut self, support_type: u32) {
        self.property.set_window_mode_support_type(support_type);
    }

    pub fn set_drag_type(&mut self, drag_type: DragType) {
        self.property.set_drag_type(drag_type);
    }

    pub fn set_origin_rect(&mut self, rect: Rect) {
        self.property.set_origin_rect(rect);
    }

    pub fn set_touch_hot_areas(&mut self, rects: Vec<Rect>) {
        self.touch_hot_areas = rects;
    }

    pub fn set_pointer_hot_areas(&mut self, rects: Vec<Rect>) {
        self.pointer_hot_areas = rects;
    }

    pub fn set_window_size_limits(&mut self, limits: WindowLimits) {
        self.property.set_size_limits(limits);
    }

    pub fn set_window_updated_size_limits(&mut self, limits: WindowLimits) {
        self.property.set_updated_size_limits(limits);
    }

    pub fn compute_transform(&mut self) {
        self.property.compute_transform();
    }

    pub fn set_transform(&mut self, trans: Transform) {
        self.property.set_transform(trans);
    }

    pub fn set_snapshot(&mut self, data: Vec<u8>) {
        self.snapshot = Some(data);
    }

    pub fn update_zoom_transform(&mut self, trans: Transform, is_display_zoom_on: bool) {
        self.property.set_zoom_transform(trans);
        self.property.set_display_zoom_state(is_display_zoom_on);
    }

    pub fn set_aspect_ratio(&mut self, ratio: f32) {
        self.property.set_aspect_ratio(ratio);
    }

    pub fn set_window_gravity(&mut self, gravity: WindowGravity, percent: u32) {
        self.property.set_window_gravity(gravity, percent);
    }

    pub fn set_visibility_state(&mut self, state: WindowVisibilityState) {
        self.visibility_state = state;
    }

    // ============ Getters ============

    pub fn get_window_id(&self) -> u32 {
        self.property.get_window_id()
    }

    pub fn get_parent_id(&self) -> u32 {
        self.property.get_parent_id()
    }

    pub fn get_window_name(&self) -> &str {
        self.property.get_window_name()
    }

    pub fn get_display_id(&self) -> u64 {
        self.property.get_display_id()
    }

    pub fn get_entire_window_touch_hot_area(&self) -> Rect {
        self.entire_window_touch_hot_area
    }

    pub fn get_entire_window_pointer_hot_area(&self) -> Rect {
        self.entire_window_pointer_hot_area
    }

    pub fn get_window_rect(&self) -> Rect {
        self.property.get_window_rect()
    }

    pub fn get_deco_status(&self) -> bool {
        self.property.get_deco_status()
    }

    pub fn get_request_rect(&self) -> Rect {
        self.property.get_request_rect()
    }

    pub fn get_window_type(&self) -> WindowType {
        self.property.get_window_type()
    }

    pub fn get_window_mode(&self) -> WindowMode {
        self.property.get_window_mode()
    }

    pub fn get_brightness(&self) -> f32 {
        self.property.get_brightness()
    }

    pub fn is_turn_screen_on(&self) -> bool {
        self.property.is_turn_screen_on()
    }

    pub fn is_keep_screen_on(&self) -> bool {
        self.property.is_keep_screen_on()
    }

    pub fn get_window_flags(&self) -> u32 {
        self.property.get_window_flags()
    }

    pub fn get_window_property(&self) -> &WindowProperty {
        &self.property
    }

    pub fn get_window_property_mut(&mut self) -> &mut WindowProperty {
        &mut self.property
    }

    pub fn get_input_event_calling_pid(&self) -> i32 {
        self.input_calling_pid
    }

    pub fn get_calling_pid(&self) -> i32 {
        self.calling_pid
    }

    pub fn get_calling_uid(&self) -> i32 {
        self.calling_uid
    }

    pub fn get_system_bar_properties(&self) -> &std::collections::HashMap<WindowType, SystemBarProperty> {
        self.property.get_system_bar_properties()
    }

    pub fn is_split_mode(&self) -> bool {
        let mode = self.property.get_window_mode();
        mode == WindowMode::SplitPrimary || mode == WindowMode::SplitSecondary
    }

    pub fn get_window_size_change_reason(&self) -> WindowSizeChangeReason {
        self.window_size_change_reason
    }

    pub fn get_requested_orientation(&self) -> Orientation {
        self.property.get_requested_orientation()
    }

    pub fn get_showing_displays(&self) -> &[u64] {
        &self.showing_displays
    }

    pub fn get_window_mode_support_type(&self) -> u32 {
        self.property.get_window_mode_support_type()
    }

    pub fn get_drag_type(&self) -> DragType {
        self.property.get_drag_type()
    }

    pub fn get_stretchable(&self) -> bool {
        self.property.get_stretchable()
    }

    pub fn get_origin_rect(&self) -> Rect {
        self.property.get_origin_rect()
    }

    pub fn reset_window_size_change_reason(&mut self) {
        self.window_size_change_reason = WindowSizeChangeReason::Undefined;
        self.property.set_window_size_change_reason(WindowSizeChangeReason::Undefined);
    }

    pub fn get_touch_hot_areas(&self) -> &[Rect] {
        &self.touch_hot_areas
    }

    pub fn get_pointer_hot_areas(&self) -> &[Rect] {
        &self.pointer_hot_areas
    }

    pub fn get_access_token_id(&self) -> u32 {
        self.property.get_access_token_id()
    }

    pub fn get_window_size_limits(&self) -> WindowLimits {
        self.property.get_size_limits()
    }

    pub fn get_window_updated_size_limits(&self) -> WindowLimits {
        self.property.get_updated_size_limits()
    }

    pub fn get_aspect_ratio(&self) -> f32 {
        self.property.get_aspect_ratio()
    }

    pub fn get_window_gravity(&self) -> (WindowGravity, u32) {
        self.property.get_window_gravity()
    }

    pub fn get_visibility_state(&self) -> WindowVisibilityState {
        self.visibility_state
    }

    pub fn get_touchable(&self) -> bool {
        self.property.get_touchable()
    }

    pub fn get_snapshot(&self) -> Option<&[u8]> {
        self.snapshot.as_deref()
    }

    pub fn get_zoom_transform(&self) -> Transform {
        self.property.get_zoom_transform().clone()
    }

    pub fn get_calling_window(&self) -> u32 {
        self.property.get_calling_window()
    }

    pub fn enable_default_animation(&mut self, animation_played: bool) -> bool {
        true // placeholder
    }

    // Check if window flag is set
    pub fn has_flag(&self, flag: WindowFlag) -> bool {
        self.property.has_flag(flag)
    }

    // Find a child node by window id
    pub fn find_child_by_id(&self, window_id: u32) -> Option<&WindowNode> {
        self.children.iter().find(|c| c.get_window_id() == window_id)
    }

    pub fn find_child_by_id_mut(&mut self, window_id: u32) -> Option<&mut WindowNode> {
        self.children.iter_mut().find(|c| c.get_window_id() == window_id)
    }
}
