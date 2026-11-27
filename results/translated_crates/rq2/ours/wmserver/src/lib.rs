// 定义模块公共接口、共享类型（WMError, WindowMode, WindowProperty, Rect 等），并作为 crate 的公开根模块。

extern "C" {
    fn init_surface_node(node_id: u64) -> i32;
    fn draw_surface_pixel_map(node_id: u64, width: i32, height: i32, pixels: *const u8, pixel_byte_count: i32) -> i32;
    fn set_surface_background_color(node_id: u64, color: u32) -> i32;
    fn set_surface_visible(node_id: u64, visible: bool);
    fn RSUIDirectorCreate() -> *mut std::os::raw::c_void;
    fn RSUIDirectorSetUITaskRunner(
        director: *mut std::os::raw::c_void,
        task_runner: Option<extern "C" fn(*mut std::os::raw::c_void)>,
        context: *mut std::os::raw::c_void,
        instance_id: i32,
        use_multi_instance: bool,
    );
    fn RSUIDirectorInit(
        director: *mut std::os::raw::c_void,
        is_cold_start: bool,
        use_multi_instance: bool,
    );
}

pub(crate) fn draw_surface_pixel_map_safe(node_id: u64, width: i32, height: i32, pixels: &[u8]) -> i32 {
    unsafe { draw_surface_pixel_map(node_id, width, height, pixels.as_ptr(), pixels.len() as i32) }
}
#[derive(Clone)]
pub struct RSOcclusionData {
    pub visible_data: std::collections::HashMap<u64, i32>,
}

impl RSOcclusionData {
    pub fn new() -> Self { RSOcclusionData { visible_data: std::collections::HashMap::new() } }
    pub fn from(visible_data: std::collections::HashMap<u64, i32>) -> Self { RSOcclusionData { visible_data } }
    pub fn visible_data(&self) -> &std::collections::HashMap<u64, i32> { &self.visible_data }
}



/// Pixel map representing a captured image.
#[derive(Clone)]
pub struct PixelMap {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>, // RGBA pixels
}

impl Default for PixelMap {
    fn default() -> Self {
        PixelMap { width: 0, height: 0, pixels: Vec::new() }
    }
}

/// Focus change info for agent notifications.
#[derive(Clone, Debug)]
pub struct FocusChangeInfo {
    pub window_id: u32,
    pub display_id: u64,
    pub pid: u32,
    pub uid: u32,
    pub window_type: WindowType,
    pub ability_token: u32,
    pub bundle_name: String,
    pub ability_name: String,
    pub has_focus: bool,
}

/// Focus application info for RS registration.
#[derive(Clone, Debug)]
pub struct FocusAppInfo {
    pub pid: u32,
    pub uid: u32,
    pub bundle_name: String,
    pub ability_name: String,
    pub focus_node_id: u64,
}

pub const INVALID_WINDOW_ID: u32 = 0;


// unit_id: unit.rust.lib.wm_error
// description: 定义模块的错误类型枚举，包含所有可能的错误码，用于窗口操作返回。
// requirements_refs: requirements://wmserver/files/include_window_controller_h, requirements://wmserver/files/include_window_node_h, requirements://wmserver/files/include_window_manager_service_h, requirements://wmserver/files/include_window_zorder_policy_h
// BEGIN GENERATED BODY unit.rust.lib.wm_error
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WMError {
    OK,
    NullPtr,
    InvalidParam,
    InvalidParent,
    InvalidOperation,
    NoMemory,
    InvalidPermission,
    DoNothing,
    NoRemoteAnimation,
    InvalidType,
}
// END GENERATED BODY unit.rust.lib.wm_error

// unit_id: unit.rust.lib.wm_error_display
// description: 为 WMError 实现 Display trait，将每个变体映射为描述性字符串。
// BEGIN GENERATED BODY unit.rust.lib.wm_error_display
impl std::fmt::Display for WMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WMError::OK => write!(f, "OK"),
            WMError::NullPtr => write!(f, "NullPtr"),
            WMError::InvalidParam => write!(f, "InvalidParam"),
            WMError::InvalidParent => write!(f, "InvalidParent"),
            WMError::InvalidOperation => write!(f, "InvalidOperation"),
            WMError::NoMemory => write!(f, "NoMemory"),
            WMError::InvalidPermission => write!(f, "InvalidPermission"),
            WMError::DoNothing => write!(f, "DoNothing"),
            WMError::NoRemoteAnimation => write!(f, "NoRemoteAnimation"),
            WMError::InvalidType => write!(f, "InvalidType"),
        }
    }
}
// END GENERATED BODY unit.rust.lib.wm_error_display

// unit_id: unit.rust.lib.window_mode
// description: 定义窗口显示模式枚举，影响布局和效果应用。
// requirements_refs: requirements://wmserver/files/include_window_controller_h, requirements://wmserver/files/include_window_node_h, requirements://wmserver/files/include_window_manager_service_h, requirements://wmserver/files/include_window_zorder_policy_h
// BEGIN GENERATED BODY unit.rust.lib.window_mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowMode {
    Unspecified,
    Fullscreen,
    Primary,
    Secondary,
    Floating,
    SplitPrimary,
    SplitSecondary,
    Pip,
}
// END GENERATED BODY unit.rust.lib.window_mode

// unit_id: unit.rust.lib.window_type
// description: 定义窗口类型枚举，标识窗口在系统中的角色。
// requirements_refs: requirements://wmserver/files/include_window_controller_h, requirements://wmserver/files/include_window_node_h, requirements://wmserver/files/include_window_manager_service_h, requirements://wmserver/files/include_window_zorder_policy_h
// BEGIN GENERATED BODY unit.rust.lib.window_type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum WindowType {
    // App windows
    AppMain = 1,
    AppSub = 1001,
    AppComponent = 1002,

    // Below-app system windows (2000-2001)
    Wallpaper = 2000,
    Desktop = 2001,

    // Above-app system windows (2100-2145)
    AboveApp = 2100,
    DockSlide = 2101,
    StartMenu = 2102,
    SearchBar = 2103,
    InputMethodFloat = 2105,
    InputMethod = 2106,       // FLOAT (unused, placeholder)
    Toast = 2107,
    SystemBar = 2108,         // STATUS_BAR
    Panel = 2109,
    Keyguard = 2110,
    VolumeOverlay = 2111,
    NavigationBar = 2112,     // NAVIGATION_BAR
    Launcher = 2115,          // LAUNCHER_RECENT
    LauncherRecent = 2116,    // LAUNCHER_DOCK
    BootAnimation = 2117,
    FreezeDisplay = 2118,
    Recents = 2119,           // VOICE_INTERACTION (placeholder)
    FloatCamera = 2120,
    AppFloating = 2121,        // APP_FLOATING
    ScreenLock = 2140,        // PLACEHOLDER (was 2121)
    Dialog = 2122,
    ContextMenu = 2123,       // SCREENSHOT
    InputMethodStatus = 2124, // INPUT_METHOD_STATUS_BAR
    GlobalSearch = 2125,
    NegativeScreen = 2126,
    Notification = 2127,      // SYSTEM_TOAST
    VolumePanel = 2129,       // PIP
    Magazine = 2130,          // THEME_EDITOR
    VKB = 2134,               // KEYBOARD_PANEL
    AceSheet = 2136,          // TRANSPARENT_VIEW
    ScreenControl = 2138,
    PipelineTest = 2141,      // MUTISCREEN_COLLABORATION (was 2140)
    Magnifier = 2142,         // MAGNIFICATION
    Sidebar = 2145,           // FB

    // System sub-window (2500)
    // (No explicit variant currently; range check covers 2500)

    // Invalid
    Invalid = 0,
}
// END GENERATED BODY unit.rust.lib.window_type

// unit_id: unit.rust.lib.window_type_display
// description: 实现 WindowType 的 Display trait，将类型转换为字符串表示。
// BEGIN GENERATED BODY unit.rust.lib.window_type_display
impl std::fmt::Display for WindowType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
// END GENERATED BODY unit.rust.lib.window_type_display

// WindowGravity enum, mirroring OHOS WindowGravity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum WindowGravity {
    Float = 0,
    Bottom,
    Default,
}

// unit_id: unit.rust.lib.rect
// description: 窗口矩形，定义左上角坐标和宽高。
// requirements_refs: requirements://wmserver/files/include_window_controller_h, requirements://wmserver/files/include_window_node_h, requirements://wmserver/files/include_window_manager_service_h, requirements://wmserver/files/include_window_zorder_policy_h
// BEGIN GENERATED BODY unit.rust.lib.rect
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Rect { x, y, width: w, height: h }
    }
    pub fn right(&self) -> i32 { self.x + self.width as i32 }
    pub fn bottom(&self) -> i32 { self.y + self.height as i32 }
    pub fn contains_point(&self, px: i32, py: i32) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }
}
// END GENERATED BODY unit.rust.lib.rect

// unit_id: unit.rust.lib.window_size_change_reason
// description: 窗口尺寸变化原因枚举。
// BEGIN GENERATED BODY unit.rust.lib.window_size_change_reason
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowSizeChangeReason {
    Undefined,
    Resize,
    Rotate,
    DragStart,
    DragEnd,
    DragMove,
    DragResize,
    Recover,
    Maximize,
    FullToSplit,
    SplitToFull,
    Rotation,
    Transform,
}
// END GENERATED BODY unit.rust.lib.window_size_change_reason

// unit_id: unit.rust.lib.transform
// description: 窗口变换矩阵，包含旋转、缩放、平移等属性。
// BEGIN GENERATED BODY unit.rust.lib.transform
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub translate_x: f32,
    pub translate_y: f32,
    pub translate_z: f32,
    pub rotation: f32,
    pub rotation_x: f32,
    pub rotation_y: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Transform {
            pivot_x: 0.0, pivot_y: 0.0,
            scale_x: 1.0, scale_y: 1.0,
            translate_x: 0.0, translate_y: 0.0, translate_z: 0.0,
            rotation: 0.0, rotation_x: 0.0, rotation_y: 0.0,
        }
    }
}

impl Transform {
    pub fn identity() -> Self {
        Self::default()
    }

    pub fn is_identity(&self) -> bool {
        self.pivot_x == 0.0 && self.pivot_y == 0.0 &&
        self.scale_x == 1.0 && self.scale_y == 1.0 &&
        self.translate_x == 0.0 && self.translate_y == 0.0 && self.translate_z == 0.0 &&
        self.rotation == 0.0 && self.rotation_x == 0.0 && self.rotation_y == 0.0
    }
}
// END GENERATED BODY unit.rust.lib.transform

// unit_id: unit.rust.lib.surface_node_handle
// description: Opaque handle for a surface node.
// BEGIN GENERATED BODY unit.rust.lib.surface_node_handle
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceNodeHandle {
    id: u64,
}

impl SurfaceNodeHandle {
    pub fn new(id: u64) -> Self { SurfaceNodeHandle { id } }
    pub fn from_str(_: &str) -> Option<Self> { Some(SurfaceNodeHandle { id: 0 }) }
    /// Expose the underlying RS node id for FFI calls.
    pub fn node_id(&self) -> u64 {
        self.id
    }
    pub fn commit(&self) {
        crate::rs_adapter::flush_rs_transaction();
    }

    pub fn set_pixel_map(&self, pixel_map: &crate::PixelMap) {
        let width = pixel_map.width as i32;
        let height = pixel_map.height as i32;
        let pixel_count = pixel_map.pixels.len();
        let mut bytes = Vec::with_capacity(pixel_count * 4);
        for &pixel in &pixel_map.pixels {
            let r = ((pixel >> 16) & 0xFF) as u8;
            let g = ((pixel >> 8) & 0xFF) as u8;
            let b = (pixel & 0xFF) as u8;
            let a = ((pixel >> 24) & 0xFF) as u8;
            bytes.push(r);
            bytes.push(g);
            bytes.push(b);
            bytes.push(a);
        }
                let byte_count = (width * height * 4) as i32;
                crate::draw_surface_pixel_map_safe(self.id, width, height, &bytes);
    }
}
// END GENERATED BODY unit.rust.lib.surface_node_handle

// unit_id: unit.rust.lib.system_bar_property
// description: 系统栏属性，包括启用状态、颜色、动画等。
// requirements_refs: requirements://wmserver/files/include_window_controller_h, requirements://wmserver/files/include_window_node_h, requirements://wmserver/files/include_window_manager_service_h, requirements://wmserver/files/include_window_zorder_policy_h
// BEGIN GENERATED BODY unit.rust.lib.system_bar_property
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SystemBarProperty {
    pub enable: bool,
    pub background_color: u32,
    pub content_color: u32,
    pub enable_animation: bool,
    pub setting_flag: u32,
}

impl Default for SystemBarProperty {
    fn default() -> Self {
        SystemBarProperty {
            enable: false,
            background_color: 0,
            content_color: 0,
            enable_animation: false,
            setting_flag: 0,
        }
    }
}
// END GENERATED BODY unit.rust.lib.system_bar_property

// unit_id: unit.rust.lib.orientation
// description: 屏幕方向枚举。
// BEGIN GENERATED BODY unit.rust.lib.orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Orientation {
    Unspecified,
    Portrait,
    Landscape,
    PortraitInverted,
    LandscapeInverted,
}
// END GENERATED BODY unit.rust.lib.orientation



#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessibilityWindowInfo {
    pub wid: i32,
    pub window_rect: Rect,
    pub focused: bool,
    pub display_id: u64,
    pub layer: i32,
    pub mode: WindowMode,
    pub type_: WindowType,
    pub is_decor_enable: bool,
}

// unit_id: unit.rust.lib.window_property
// description: 封装窗口的所有可配置属性；作为创建和更新的输入。
// requirements_refs: requirements://wmserver/files/include_window_controller_h, requirements://wmserver/files/include_window_node_h, requirements://wmserver/files/include_window_manager_service_h, requirements://wmserver/files/include_window_zorder_policy_h
// BEGIN GENERATED BODY unit.rust.lib.window_property
#[derive(Debug, Clone, PartialEq)]
pub struct WindowProperty {
    pub id: u32,
    pub type_: WindowType,
    pub mode: WindowMode,
    pub rect: Rect,
    pub token: Option<u32>,
    pub flags: u32,
    pub focusable: bool,
    pub touchable: bool,
    pub turn_screen_on: bool,
    pub keep_screen_on: bool,
    pub system_bar_properties: std::collections::HashMap<WindowType, SystemBarProperty>,
    pub privacy_mode: bool,
    pub surface_node: Option<SurfaceNodeHandle>,
    pub system_privacy_mode: bool,
    pub snapshot_skip: bool,
    pub timeout_for_dismiss: u32,
    pub orientation: Orientation,
    pub landscape_mode: bool,
    pub window_size_change_reason: WindowSizeChangeReason,
    pub follow_screen_change: bool,
    pub mode_support_info: u32,
    pub request_rect: Option<Rect>,
    pub window_effect: Option<crate::WindowSystemEffectConfig>,
    pub decor_enable: bool,
    pub pid: u32,
    pub uid: u32,
    pub bundle_name: String,
    pub ability_name: String,
    pub is_system_calling: bool,
    pub api_compatible_version: u32,
    pub transform: Transform,
    pub parent_id: u32,
    pub window_id: u32,
    pub touch_hot_areas: Vec<Rect>,
    pub brightness: f32,
    pub maximize_mode: MaximizeMode,
    pub min_width: Option<u32>,
    pub max_width: Option<u32>,
    pub min_height: Option<u32>,
    pub max_height: Option<u32>,
    pub min_ratio: Option<f32>,
    pub max_ratio: Option<f32>,
    pub aspect_ratio: f32,
    pub textfield_avoid_y: i32,
    pub textfield_avoid_height: i32,
    pub calling_window: u32,
    pub animation_flag: u32,
    pub gravity: WindowGravity,
}

impl WindowProperty {
    pub fn new(type_: WindowType, mode: WindowMode) -> Self {
        WindowProperty {
            id: 0,
            type_,
            mode,
            rect: Rect::new(0, 0, 0, 0),
            token: None,
            flags: 0,
            focusable: false,
            touchable: false,
            turn_screen_on: false,
            keep_screen_on: false,
            system_bar_properties: Default::default(),
            privacy_mode: false,
            surface_node: None,
            system_privacy_mode: false,
            snapshot_skip: false,
            timeout_for_dismiss: 0,
            orientation: Orientation::Unspecified,
            landscape_mode: false,
            window_size_change_reason: WindowSizeChangeReason::Undefined,
            follow_screen_change: false,
            mode_support_info: 0,
            request_rect: None,
            window_effect: None,
            decor_enable: false,
            pid: 0,
            uid: 0,
            bundle_name: String::new(),
            ability_name: String::new(),
            is_system_calling: false,
            api_compatible_version: 0,
            transform: Transform::default(),
            parent_id: 0,
            window_id: 0,
            touch_hot_areas: Vec::new(),
            brightness: 1.0,
            maximize_mode: MaximizeMode::ModeNormal,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            min_ratio: None,
            max_ratio: None,
            aspect_ratio: 0.0,
            textfield_avoid_y: 0,
            textfield_avoid_height: 0,
            calling_window: 0,
            animation_flag: 0,
            gravity: WindowGravity::Float,
        }
    }

    pub fn default() -> Self {
        Self::new(WindowType::AppMain, WindowMode::Fullscreen)
    }

    pub fn is_animate_window(&self) -> bool {
        // stub: check if window is animating; production will query RemoteAnimation
        false
    }
}
// END GENERATED BODY unit.rust.lib.window_property

// unit_id: unit.rust.lib.shadow_params
// description: 阴影参数，包含阴影颜色、偏移、透明度等。
// BEGIN GENERATED BODY unit.rust.lib.shadow_params
#[derive(Debug, Clone, PartialEq)]
pub struct ShadowParams {
    pub elevation: f32,
    pub color: String,
    pub offset_x: f32,
    pub offset_y: f32,
    pub alpha: f32,
    pub radius: f32,
}

impl Default for ShadowParams {
    fn default() -> Self {
        ShadowParams {
            elevation: 0.0,
            color: "#000000".to_string(),
            offset_x: 0.0,
            offset_y: 0.0,
            alpha: 0.0,
            radius: 0.0,
        }
    }
}
// END GENERATED BODY unit.rust.lib.shadow_params

// unit_id: unit.rust.lib.window_system_effect_config
// description: 窗口效果配置，包含不同窗口模式下圆角半径和阴影参数。
// BEGIN GENERATED BODY unit.rust.lib.window_system_effect_config
#[derive(Default, Debug, Clone, PartialEq)]
pub struct WindowSystemEffectConfig {
    pub fullscreen_corner_radius: f32,
    pub split_corner_radius: f32,
    pub float_corner_radius: f32,
    pub focused_shadow: ShadowParams,
    pub unfocused_shadow: ShadowParams,
}
// END GENERATED BODY unit.rust.lib.window_system_effect_config

// unit_id: unit.rust.lib.window_visibility_info
// description: 窗口可见性信息，用于通知可见性变化。
// BEGIN GENERATED BODY unit.rust.lib.window_visibility_info
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowVisibilityInfo {
    pub window_id: u32,
    pub pid: u32,
    pub uid: u32,
    pub window_type: WindowType,
    pub state: crate::agent::VisibilityState,
}
// END GENERATED BODY unit.rust.lib.window_visibility_info

// unit_id: unit.rust.lib.gravity
// description: 窗口重力枚举，用于布局对齐。
// BEGIN GENERATED BODY unit.rust.lib.gravity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gravity {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
    Resize,
}
// END GENERATED BODY unit.rust.lib.gravity

// unit_id: unit.rust.lib.agent_type
// description: Agent 类型枚举，用于区分不同类型的 Agent。
// BEGIN GENERATED BODY unit.rust.lib.agent_type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentType {
    SystemBar,
    WindowVisibility,
    CameraFloat,
    Accessibility,
    Focus,
}
// END GENERATED BODY unit.rust.lib.agent_type

// unit_id: unit.rust.lib.agent_trait
// description: Agent trait，定义 Agent 需要实现的方法。
// BEGIN GENERATED BODY unit.rust.lib.agent_trait
pub trait Agent: Send + Sync {
    fn update_system_bar_region_tints(&self, display_id: u64, tints: &[crate::SystemBarRegionTint]);
    fn update_window_visibility_info(&self, infos: &[crate::WindowVisibilityInfo]);
    fn update_camera_float_window_status(&self, access_token_id: u32, is_showing: bool);
    fn notify_accessibility_window_info(&self, infos: &[crate::AccessibilityWindowInfo], update_type: i32);
    fn update_focus_change_info(&self, info: &crate::FocusChangeInfo);
}
// END GENERATED BODY unit.rust.lib.agent_trait

// unit_id: unit.rust.lib.system_bar_region_tint
// description: 系统栏区域着色信息，用于通知系统栏外观变化。
// BEGIN GENERATED BODY unit.rust.lib.system_bar_region_tint
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemBarRegionTint {
    pub window_type: WindowType,
    pub rect: Rect,
    pub property: SystemBarProperty,
}
// END GENERATED BODY unit.rust.lib.system_bar_region_tint

// Placeholder for WindowShadowParameters alias (used by some code)
pub type WindowShadowParameters = ShadowParams;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaximizeMode {
    ModeNormal,
    ModeAvoidSystemBar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VisibilityState {
    FullyVisible,
    PartiallyVisible,
    TotallyOccluded,
    Unknown,
}

#[path = "missing_modules.rs"]
pub mod missing_modules;
pub use missing_modules::*;

#[path = "screen.rs"]
pub mod screen;
pub use screen::*;

#[path = "surface.rs"]
pub mod surface;
pub use surface::*;

#[path = "system_bar.rs"]
pub mod system_bar;
pub use system_bar::*;

#[path = "rs_interface.rs"]
pub mod rs_interface;
pub use rs_interface::*;

#[path = "agent.rs"]
pub mod agent;
pub use agent::*;

#[path = "animation.rs"]
pub mod animation;
pub use animation::*;

#[path = "layout.rs"]
pub mod layout;
pub use layout::*;

#[path = "window_controller.rs"]
pub mod window_controller;
pub use window_controller::*;

#[path = "window_manager.rs"]
pub mod window_manager;
pub use window_manager::*;

#[path = "window_node.rs"]
pub mod window_node;
pub use window_node::*;

#[path = "render_service_adapter.rs"]
pub mod render_service_adapter;
pub use render_service_adapter::*;

#[path = "avoid_area.rs"]
pub mod avoid_area;
pub use avoid_area::*;

#[path = "starting_window.rs"]
pub mod starting_window;
pub use starting_window::*;

#[path = "input_manager_adapter.rs"]
pub mod input_manager_adapter;
pub use input_manager_adapter::*;

#[path = "power_mgr_adapter.rs"]
pub mod power_mgr_adapter;
pub use power_mgr_adapter::*;

#[path = "rs_adapter.rs"]
pub mod rs_adapter;
pub use rs_adapter::*;

#[path = "drag_controller.rs"]
pub mod drag_controller;
pub use drag_controller::*;

#[path = "display_group_controller.rs"]
pub mod display_group_controller;
pub use display_group_controller::*;

#[path = "snapshot.rs"]
pub mod snapshot;
pub use snapshot::*;

#[path = "freeze_controller.rs"]
pub mod freeze_controller;
pub use freeze_controller::*;

#[path = "input_monitor.rs"]
pub mod input_monitor;
pub use input_monitor::*;

#[path = "accessibility.rs"]
pub mod accessibility;
pub use accessibility::*;

#[path = "display_zoom_controller.rs"]
pub mod display_zoom_controller;
pub use display_zoom_controller::*;

#[path = "window_system_effect.rs"]
pub mod window_system_effect;
pub use window_system_effect::*;

#[path = "minimize_app.rs"]
pub mod minimize_app;
pub use minimize_app::*;

#[path = "ability_manager.rs"]
pub mod ability_manager;
pub use ability_manager::*;

#[path = "window_group.rs"]
pub mod window_group;
#[path = "window_pair.rs"]
pub mod window_pair;

#[path = "system_bar_tint.rs"]
pub mod system_bar_tint;
pub use system_bar_tint::*;

#[path = "token_adapter.rs"]
pub mod token_adapter;

#[path = "visibility_change.rs"]
pub mod visibility_change;
pub use visibility_change::*;

#[path = "window_inner_manager.rs"]
pub mod window_inner_manager;

// ---------- KeyEvent structure (from MMI::KeyEvent) ----------

#[derive(Debug, Clone)]
pub struct KeyEvent {
    pub key_code: i32,
    pub action: i32,        // e.g., 0 = down, 1 = up
    pub modifiers: i32,     // bit flags
    pub device_id: i32,
    pub timestamp: i64,
}

impl Default for KeyEvent {
    fn default() -> Self {
        KeyEvent {
            key_code: 0,
            action: 0,
            modifiers: 0,
            device_id: 0,
            timestamp: 0,
        }
    }
}
