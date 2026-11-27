use crate::types::*;

/// WindowProperty - holds all configurable properties of a window.
/// Translated from OHOS Rosen::WindowProperty.
#[derive(Debug, Clone)]
pub struct WindowProperty {
    pub window_name: String,
    pub ability_info: AbilityInfo,
    pub request_rect: Rect,
    pub window_rect: Rect,
    pub deco_status: bool,
    pub window_type: WindowType,
    pub window_mode: WindowMode,
    pub last_window_mode: WindowMode,
    pub window_flags: u32,
    pub is_full_screen: bool,
    pub focusable: bool,
    pub touchable: bool,
    pub is_privacy_mode: bool,
    pub is_system_privacy_mode: bool,
    pub is_snapshot_skip: bool,
    pub is_transparent: bool,
    pub token_state: bool,
    pub alpha: f32,
    pub brightness: f32,
    pub turn_screen_on: bool,
    pub keep_screen_on: bool,
    pub is_follow_screen_change: bool,
    pub calling_window: u32,
    pub display_id: u64,
    pub window_id: u32,
    pub parent_id: u32,
    pub hit_offset: PointInfo,
    pub animation_flag: u32,
    pub window_mode_support_type: u32,
    pub request_window_mode_support_type: u32,
    pub window_size_change_reason: WindowSizeChangeReason,
    pub system_bar_properties: std::collections::HashMap<WindowType, SystemBarProperty>,
    pub is_decor_enable: bool,
    pub origin_rect: Rect,
    pub is_stretchable: bool,
    pub drag_type: DragType,
    pub touch_hot_areas: Vec<Rect>,
    pub access_token_id: u32,
    pub transform: Transform,
    pub zoom_transform: Transform,
    pub is_display_zoom_on: bool,
    pub is_animate_window: bool,
    pub aspect_ratio: f32,
    pub window_gravity: WindowGravity,
    pub window_gravity_size_percent: u32,
    pub requested_orientation: Orientation,
    pub api_compatible_version: u32,
    pub size_limits: WindowLimits,
    pub updated_size_limits: WindowLimits,
    pub maximize_mode: MaximizeMode,
    pub text_field_position_y: f64,
    pub text_field_height: f64,
    pub is_system_calling: bool,
    // Internal state
    recompute_transform_mat: bool,
    recalc_zoom_transform_mat: bool,
    transform_mat: transform_helper::Matrix4,
    world_transform_mat: transform_helper::Matrix4,
}

impl WindowProperty {
    pub fn new() -> Self {
        WindowProperty {
            window_name: String::new(),
            ability_info: AbilityInfo::default(),
            request_rect: Rect::EMPTY_RECT,
            window_rect: Rect::EMPTY_RECT,
            deco_status: false,
            window_type: WindowType::AppMainWindow,
            window_mode: WindowMode::Undefined,
            last_window_mode: WindowMode::Undefined,
            window_flags: 0,
            is_full_screen: true,
            focusable: true,
            touchable: true,
            is_privacy_mode: false,
            is_system_privacy_mode: false,
            is_snapshot_skip: false,
            is_transparent: false,
            token_state: false,
            alpha: 1.0,
            brightness: UNDEFINED_BRIGHTNESS,
            turn_screen_on: false,
            keep_screen_on: false,
            is_follow_screen_change: false,
            calling_window: INVALID_WINDOW_ID,
            display_id: 0,
            window_id: INVALID_WINDOW_ID,
            parent_id: INVALID_WINDOW_ID,
            hit_offset: PointInfo::default(),
            animation_flag: window_animation::DEFAULT,
            window_mode_support_type: window_mode_support::ALL,
            request_window_mode_support_type: window_mode_support::ALL,
            window_size_change_reason: WindowSizeChangeReason::Undefined,
            system_bar_properties: {
                let mut m = std::collections::HashMap::new();
                m.insert(WindowType::StatusBar, SystemBarProperty::default());
                m.insert(WindowType::NavigationBar, SystemBarProperty::default());
                m
            },
            is_decor_enable: true,
            origin_rect: Rect::EMPTY_RECT,
            is_stretchable: false,
            drag_type: DragType::DragUndefined,
            touch_hot_areas: Vec::new(),
            access_token_id: 0,
            transform: Transform::default(),
            zoom_transform: Transform::default(),
            is_display_zoom_on: false,
            is_animate_window: false,
            aspect_ratio: 0.0,
            window_gravity: WindowGravity::WindowGravityBottom,
            window_gravity_size_percent: 0,
            requested_orientation: Orientation::Unspecified,
            api_compatible_version: 0,
            size_limits: WindowLimits::default(),
            updated_size_limits: WindowLimits::default(),
            maximize_mode: MaximizeMode::ModeRecover,
            text_field_position_y: 0.0,
            text_field_height: 0.0,
            is_system_calling: false,
            recompute_transform_mat: false,
            recalc_zoom_transform_mat: true,
            transform_mat: transform_helper::Matrix4::IDENTITY,
            world_transform_mat: transform_helper::Matrix4::IDENTITY,
        }
    }

    pub fn copy_from(&mut self, other: &WindowProperty) {
        self.window_name = other.window_name.clone();
        self.ability_info = other.ability_info.clone();
        self.request_rect = other.request_rect;
        self.window_rect = other.window_rect;
        self.deco_status = other.deco_status;
        self.window_type = other.window_type;
        self.window_mode = other.window_mode;
        self.last_window_mode = other.last_window_mode;
        self.window_flags = other.window_flags;
        self.is_full_screen = other.is_full_screen;
        self.focusable = other.focusable;
        self.touchable = other.touchable;
        self.is_privacy_mode = other.is_privacy_mode;
        self.is_system_privacy_mode = other.is_system_privacy_mode;
        self.is_snapshot_skip = other.is_snapshot_skip;
        self.is_transparent = other.is_transparent;
        self.token_state = other.token_state;
        self.alpha = other.alpha;
        self.brightness = other.brightness;
        self.turn_screen_on = other.turn_screen_on;
        self.keep_screen_on = other.keep_screen_on;
        self.is_follow_screen_change = other.is_follow_screen_change;
        self.calling_window = other.calling_window;
        self.display_id = other.display_id;
        self.window_id = other.window_id;
        self.parent_id = other.parent_id;
        self.hit_offset = other.hit_offset;
        self.animation_flag = other.animation_flag;
        self.window_mode_support_type = other.window_mode_support_type;
        self.request_window_mode_support_type = other.request_window_mode_support_type;
        self.window_size_change_reason = other.window_size_change_reason;
        self.system_bar_properties = other.system_bar_properties.clone();
        self.is_decor_enable = other.is_decor_enable;
        self.origin_rect = other.origin_rect;
        self.is_stretchable = other.is_stretchable;
        self.drag_type = other.drag_type;
        self.touch_hot_areas = other.touch_hot_areas.clone();
        self.access_token_id = other.access_token_id;
        self.transform = other.transform;
        self.zoom_transform = other.zoom_transform;
        self.is_display_zoom_on = other.is_display_zoom_on;
        self.is_animate_window = other.is_animate_window;
        self.aspect_ratio = other.aspect_ratio;
        self.window_gravity = other.window_gravity;
        self.window_gravity_size_percent = other.window_gravity_size_percent;
        self.requested_orientation = other.requested_orientation;
        self.api_compatible_version = other.api_compatible_version;
        self.size_limits = other.size_limits;
        self.updated_size_limits = other.updated_size_limits;
        self.maximize_mode = other.maximize_mode;
        self.text_field_position_y = other.text_field_position_y;
        self.text_field_height = other.text_field_height;
    }

    // Getters
    pub fn get_window_name(&self) -> &str { &self.window_name }
    pub fn get_ability_info(&self) -> &AbilityInfo { &self.ability_info }
    pub fn get_request_rect(&self) -> Rect { self.request_rect }
    pub fn get_window_rect(&self) -> Rect { self.window_rect }
    pub fn get_deco_status(&self) -> bool { self.deco_status }
    pub fn get_window_type(&self) -> WindowType { self.window_type }
    pub fn get_window_mode(&self) -> WindowMode { self.window_mode }
    pub fn get_last_window_mode(&self) -> WindowMode { self.last_window_mode }
    pub fn get_full_screen(&self) -> bool { self.is_full_screen }
    pub fn get_focusable(&self) -> bool { self.focusable }
    pub fn get_touchable(&self) -> bool { self.touchable }
    pub fn get_calling_window(&self) -> u32 { self.calling_window }
    pub fn get_privacy_mode(&self) -> bool { self.is_privacy_mode }
    pub fn get_system_privacy_mode(&self) -> bool { self.is_system_privacy_mode }
    pub fn get_snapshot_skip(&self) -> bool { self.is_snapshot_skip }
    pub fn get_transparent(&self) -> bool { self.is_transparent }
    pub fn get_token_state(&self) -> bool { self.token_state }
    pub fn get_alpha(&self) -> f32 { self.alpha }
    pub fn get_brightness(&self) -> f32 { self.brightness }
    pub fn is_turn_screen_on(&self) -> bool { self.turn_screen_on }
    pub fn is_keep_screen_on(&self) -> bool { self.keep_screen_on }
    pub fn get_display_id(&self) -> u64 { self.display_id }
    pub fn get_window_id(&self) -> u32 { self.window_id }
    pub fn get_parent_id(&self) -> u32 { self.parent_id }
    pub fn get_window_flags(&self) -> u32 { self.window_flags }
    pub fn get_system_bar_properties(&self) -> &std::collections::HashMap<WindowType, SystemBarProperty> { &self.system_bar_properties }
    pub fn get_decor_enable(&self) -> bool { self.is_decor_enable }
    pub fn get_hit_offset(&self) -> PointInfo { self.hit_offset }
    pub fn get_animation_flag(&self) -> u32 { self.animation_flag }
    pub fn get_window_mode_support_type(&self) -> u32 { self.window_mode_support_type }
    pub fn get_request_window_mode_support_type(&self) -> u32 { self.request_window_mode_support_type }
    pub fn get_drag_type(&self) -> DragType { self.drag_type }
    pub fn get_stretchable(&self) -> bool { self.is_stretchable }
    pub fn get_origin_rect(&self) -> Rect { self.origin_rect }
    pub fn get_touch_hot_areas(&self) -> &[Rect] { &self.touch_hot_areas }
    pub fn get_access_token_id(&self) -> u32 { self.access_token_id }
    pub fn get_transform(&self) -> &Transform { &self.transform }
    pub fn get_zoom_transform(&self) -> &Transform { &self.zoom_transform }
    pub fn is_display_zoom_on(&self) -> bool { self.is_display_zoom_on }
    pub fn is_animate_window(&self) -> bool { self.is_animate_window }
    pub fn get_size_limits(&self) -> WindowLimits { self.size_limits }
    pub fn get_updated_size_limits(&self) -> WindowLimits { self.updated_size_limits }
    pub fn get_aspect_ratio(&self) -> f32 { self.aspect_ratio }
    pub fn get_window_gravity(&self) -> (WindowGravity, u32) { (self.window_gravity, self.window_gravity_size_percent) }
    pub fn get_maximize_mode(&self) -> MaximizeMode { self.maximize_mode }
    pub fn get_window_size_change_reason(&self) -> WindowSizeChangeReason { self.window_size_change_reason }
    pub fn get_requested_orientation(&self) -> Orientation { self.requested_orientation }
    pub fn get_text_field_position_y(&self) -> f64 { self.text_field_position_y }
    pub fn get_text_field_height(&self) -> f64 { self.text_field_height }

    // Setters
    pub fn set_window_name(&mut self, name: String) { self.window_name = name; }
    pub fn set_ability_info(&mut self, info: AbilityInfo) { self.ability_info = info; }
    pub fn set_request_rect(&mut self, rect: Rect) { self.request_rect = rect; }
    pub fn set_window_rect(&mut self, rect: Rect) { self.window_rect = rect; }
    pub fn set_deco_status(&mut self, status: bool) { self.deco_status = status; }
    pub fn set_window_type(&mut self, wt: WindowType) { self.window_type = wt; }
    pub fn set_window_mode(&mut self, mode: WindowMode) { self.window_mode = mode; }
    pub fn set_last_window_mode(&mut self, mode: WindowMode) { self.last_window_mode = mode; }
    pub fn resume_last_window_mode(&mut self) { self.window_mode = self.last_window_mode; }
    pub fn set_full_screen(&mut self, full: bool) { self.is_full_screen = full; }
    pub fn set_focusable(&mut self, f: bool) { self.focusable = f; }
    pub fn set_touchable(&mut self, t: bool) { self.touchable = t; }
    pub fn set_privacy_mode(&mut self, p: bool) { self.is_privacy_mode = p; }
    pub fn set_system_privacy_mode(&mut self, p: bool) { self.is_system_privacy_mode = p; }
    pub fn set_snapshot_skip(&mut self, s: bool) { self.is_snapshot_skip = s; }
    pub fn set_transparent(&mut self, t: bool) { self.is_transparent = t; }
    pub fn set_alpha(&mut self, a: f32) { self.alpha = a; }
    pub fn set_brightness(&mut self, b: f32) { self.brightness = b; }
    pub fn set_turn_screen_on(&mut self, t: bool) { self.turn_screen_on = t; }
    pub fn set_keep_screen_on(&mut self, k: bool) { self.keep_screen_on = k; }
    pub fn set_calling_window(&mut self, w: u32) { self.calling_window = w; }
    pub fn set_display_id(&mut self, id: u64) { self.display_id = id; }
    pub fn set_window_id(&mut self, id: u32) { self.window_id = id; }
    pub fn set_parent_id(&mut self, id: u32) { self.parent_id = id; }
    pub fn set_window_flags(&mut self, flags: u32) { self.window_flags = flags; }
    pub fn add_window_flag(&mut self, flag: WindowFlag) { self.window_flags |= flag as u32; }
    pub fn set_system_bar_property(&mut self, wt: WindowType, prop: SystemBarProperty) { self.system_bar_properties.insert(wt, prop); }
    pub fn set_decor_enable(&mut self, e: bool) { self.is_decor_enable = e; }
    pub fn set_hit_offset(&mut self, offset: PointInfo) { self.hit_offset = offset; }
    pub fn set_animation_flag(&mut self, flag: u32) { self.animation_flag = flag; }
    pub fn set_window_size_change_reason(&mut self, reason: WindowSizeChangeReason) { self.window_size_change_reason = reason; }
    pub fn set_token_state(&mut self, state: bool) { self.token_state = state; }
    pub fn set_window_mode_support_type(&mut self, t: u32) { self.window_mode_support_type = t; }
    pub fn set_request_window_mode_support_type(&mut self, t: u32) { self.request_window_mode_support_type = t; }
    pub fn set_drag_type(&mut self, t: DragType) { self.drag_type = t; }
    pub fn set_stretchable(&mut self, s: bool) { self.is_stretchable = s; }
    pub fn set_origin_rect(&mut self, r: Rect) { self.origin_rect = r; }
    pub fn set_touch_hot_areas(&mut self, areas: Vec<Rect>) { self.touch_hot_areas = areas; }
    pub fn set_access_token_id(&mut self, id: u32) { self.access_token_id = id; }
    pub fn set_size_limits(&mut self, limits: WindowLimits) { self.size_limits = limits; }
    pub fn set_updated_size_limits(&mut self, limits: WindowLimits) { self.updated_size_limits = limits; }
    pub fn set_transform(&mut self, trans: Transform) { self.transform = trans; self.recompute_transform_mat = true; }
    pub fn set_zoom_transform(&mut self, trans: Transform) { self.zoom_transform = trans; self.recalc_zoom_transform_mat = true; }
    pub fn set_display_zoom_state(&mut self, on: bool) { self.is_display_zoom_on = on; }
    pub fn set_animate_window_flag(&mut self, f: bool) { self.is_animate_window = f; }
    pub fn set_aspect_ratio(&mut self, ratio: f32) { self.aspect_ratio = ratio; }
    pub fn set_window_gravity(&mut self, gravity: WindowGravity, percent: u32) {
        self.window_gravity = gravity;
        self.window_gravity_size_percent = percent;
    }
    pub fn set_maximize_mode(&mut self, mode: MaximizeMode) { self.maximize_mode = mode; }
    pub fn set_requested_orientation(&mut self, orientation: Orientation) { self.requested_orientation = orientation; }
    pub fn set_text_field_position_y(&mut self, y: f64) { self.text_field_position_y = y; }
    pub fn set_text_field_height(&mut self, h: f64) { self.text_field_height = h; }
    pub fn set_follow_screen_change(&mut self, follow: bool) { self.is_follow_screen_change = follow; }
    pub fn get_follow_screen_change(&self) -> bool { self.is_follow_screen_change }

    pub fn compute_transform(&mut self) {
        self.recompute_transform_mat = true;
        self.recompute_transform_mat = false; // placeholder
    }

    pub fn has_flag(&self, flag: WindowFlag) -> bool {
        (self.window_flags & (flag as u32)) != 0
    }
}

impl Default for WindowProperty {
    fn default() -> Self {
        WindowProperty::new()
    }
}
