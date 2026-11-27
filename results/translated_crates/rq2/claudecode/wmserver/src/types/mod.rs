// Foundation types for the wmserver crate.
// Translated from OHOS foundation/window/window_manager C++ code.

use std::collections::{HashMap, HashSet};
use std::fmt;

// ============================================================================
// Basic type aliases
// ============================================================================

/// Display identifier
pub type DisplayId = u64;
/// Screen identifier
pub type ScreenId = u64;
/// Window identifier
pub type WindowId = u32;
/// Process identifier
pub type Pid = i32;
/// User identifier
pub type Uid = i32;
/// Surface node identifier
pub type SurfaceNodeId = u64;

// ============================================================================
// Constants
// ============================================================================

pub const INVALID_WINDOW_ID: u32 = 0;
pub const INVALID_PID: i32 = -1;
pub const UNDEFINED_BRIGHTNESS: f32 = -1.0;
pub const DEFAULT_DISPLAY_ID: u64 = 0;
pub const DEFAULT_SPLIT_RATIO: f32 = 0.5;
pub const INVALID_GRAVITY: i32 = -1;

// ============================================================================
// Rect
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub const EMPTY_RECT: Rect = Rect { x: 0, y: 0, width: 0, height: 0 };

    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Rect { x, y, width, height }
    }

    pub fn is_empty(&self) -> bool {
        self.width == 0 && self.height == 0
    }

    pub fn right(&self) -> i32 {
        self.x + self.width as i32
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height as i32
    }
}

impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {}, {}x{}]", self.x, self.y, self.width, self.height)
    }
}

// ============================================================================
// Point
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointInfo {
    pub x: i32,
    pub y: i32,
}

impl PointInfo {
    pub fn new(x: i32, y: i32) -> Self {
        PointInfo { x, y }
    }
}

// ============================================================================
// Orientation
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Orientation {
    Unspecified = 0,
    Vertical = 1,
    Horizontal = 2,
    ReverseVertical = 3,
    ReverseHorizontal = 4,
}

impl Default for Orientation {
    fn default() -> Self {
        Orientation::Unspecified
    }
}

// ============================================================================
// DisplayOrientation
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayOrientation {
    Portrait = 0,
    Landscape = 1,
    PortraitInverted = 2,
    LandscapeInverted = 3,
}

// ============================================================================
// Rotation
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotation {
    Rotation0 = 0,
    Rotation90 = 1,
    Rotation180 = 2,
    Rotation270 = 3,
}

// ============================================================================
// WindowType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WindowType {
    #[default]
    AppMainWindow = 1,
    Media = 1000,
    AppSubWindow = 1001,
    AppComponent = 1002,
    Wallpaper = 2000,
    Desktop = 2001,
    AppLaunching = 2100,
    DockSlice = 2101,
    IncomingCall = 2102,
    SearchingBar = 2103,
    SystemAlarmWindow = 2104,
    InputMethodFloat = 2105,
    Float = 2106,
    Toast = 2107,
    StatusBar = 2108,
    Panel = 2109,
    Keyguard = 2110,
    VolumeOverlay = 2111,
    NavigationBar = 2112,
    DraggingEffect = 2113,
    Pointer = 2114,
    LauncherRecent = 2115,
    LauncherDock = 2116,
    BootAnimation = 2117,
    FreezeDisplay = 2118,
    VoiceInteraction = 2119,
    FloatCamera = 2120,
    Placeholder = 2121,
    Dialog = 2122,
    Screenshot = 2123,
    InputMethodStatusBar = 2124,
    GlobalSearch = 2125,
    NegativeScreen = 2126,
    SystemToast = 2127,
    SystemFloat = 2128,
    Pip = 2129,
    ThemeEditor = 2130,
    NavigationIndicator = 2131,
    Handwrite = 2132,
    SceneBoard = 2133,
    KeyboardPanel = 2134,
    ScbDefault = 2135,
    TransparentView = 2136,
    WalletSwipeCard = 2137,
    ScreenControl = 2138,
    FloatNavigation = 2139,
    MultiscreenCollaboration = 2140,
    Dynamic = 2141,
    Magnification = 2142,
    MagnificationMenu = 2143,
    Selection = 2144,
    Fb = 2145,
    SystemSubWindow = 2500,
    UiExtension = 3000,
}

// ============================================================================
// WindowMode
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WindowMode {
    #[default]
    Undefined = 0,
    Fullscreen = 1,
    SplitPrimary = 100,
    SplitSecondary = 101,
    Floating = 102,
    Pip = 103,
    Fb = 104,
}

// ============================================================================
// WindowFlag
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowFlag {
    NeedAvoid = 1,
    ParentLimit = 1 << 1,
    ShowWhenLocked = 1 << 2,
    ForbidSplitMove = 1 << 3,
    WaterMark = 1 << 4,
    IsModal = 1 << 5,
    Handwriting = 1 << 6,
    IsToast = 1 << 7,
    IsApplicationModal = 1 << 8,
    IsTextMenu = 1 << 9,
}

// ============================================================================
// WindowLayoutMode
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowLayoutMode {
    Cascade = 0,
    Tile = 1,
}

// ============================================================================
// WindowState
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Initial = 0,
    Created = 1,
    Shown = 2,
    Hidden = 3,
    Frozen = 4,
    Unfrozen = 5,
    Destroyed = 6,
}

// ============================================================================
// WMError
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WMError {
    Ok = 0,
    DoNothing = 1,
    NoMem = 2,
    DestroyedObject = 3,
    InvalidWindow = 4,
    InvalidWindowModeOrSize = 5,
    InvalidOperation = 6,
    InvalidPermission = 7,
    NotSystemApp = 8,
    NoRemoteAnimation = 9,
    InvalidDisplay = 10,
    InvalidParent = 11,
    InvalidOpInCurStatus = 12,
    RepeatOperation = 13,
    InvalidSession = 14,
    InvalidCalling = 15,
    SystemAbnormally = 16,
    DeviceNotSupport = 801,
    Nullptr = 1001,
    InvalidType = 1002,
    InvalidParam = 1003,
    Samgr = 1004,
    IpcFailed = 1005,
    StartAbilityFailed = 1007,
    PipDestroyFailed = 1008,
    PipStateAbnormally = 1009,
    PipCreateFailed = 1010,
    PipInternalError = 1011,
    PipRepeatOperation = 1012,
    IllegalParam = 1013,
    UiEffectError = 1014,
    Timeout = 1015,
    FbParamInvalid = 1016,
    FbCreateFailed = 1017,
    FbRepeatController = 1018,
    FbRepeatOperation = 1019,
    FbInternalError = 1020,
    FbStateAbnormally = 1021,
    FbInvalidState = 1022,
    FbRestoreMainWindowFailed = 1023,
    FbUpdateTemplateTypeDenied = 1024,
    FbUpdateStaticTemplateDenied = 1025,
}

// ============================================================================
// WindowModeSupport (bitmask values)
// ============================================================================

pub mod window_mode_support {
    pub const FULLSCREEN: u32 = 1 << 0;
    pub const FLOATING: u32 = 1 << 1;
    pub const SPLIT_PRIMARY: u32 = 1 << 2;
    pub const SPLIT_SECONDARY: u32 = 1 << 3;
    pub const PIP: u32 = 1 << 4;
    pub const FB: u32 = 1 << 5;
    pub const ALL: u32 = FULLSCREEN | FLOATING | SPLIT_PRIMARY | SPLIT_SECONDARY | PIP | FB;
}

// ============================================================================
// WindowSizeChangeReason
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowSizeChangeReason {
    Undefined = 0,
    Maximize = 1,
    Recover = 2,
    Rotation = 3,
    Drag = 4,
    DragStart = 5,
    DragEnd = 6,
    Resize = 7,
    ResizeWithAnimation = 8,
    Move = 9,
    MoveWithAnimation = 10,
    Hide = 11,
    Transform = 12,
    CustomAnimationShow = 13,
    FullToSplit = 14,
    SplitToFull = 15,
    FullToFloating = 16,
    FloatingToFull = 17,
    PipStart = 18,
    PipShow = 19,
    PipAutoStart = 20,
    PipRatioChange = 21,
    PipRestore = 22,
    UpdateDpiSync = 23,
    DragMove = 24,
    AvoidAreaChange = 25,
    MaximizeToSplit = 26,
    SplitToMaximize = 27,
    PageRotation = 28,
    SplitDragStart = 29,
    SplitDrag = 30,
    SplitDragEnd = 31,
    ResizeByLimit = 32,
    MaximizeInImplicit = 33,
    RecoverInImplicit = 34,
    OccupiedAreaChange = 35,
    ScreenRelativePositionChange = 36,
    RootSceneChange = 37,
    SnapshotRotation = 38,
}

impl WindowSizeChangeReason {
    pub fn is_move_to_or_drag_move(&self) -> bool {
        matches!(self, WindowSizeChangeReason::Move | WindowSizeChangeReason::DragMove)
    }
}

// ============================================================================
// WindowUpdateReason
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowUpdateReason {
    Undefined = 0,
    ModeChanged = 1,
    LayoutChanged = 2,
    PropertyChanged = 3,
    DisplayChanged = 4,
}

// ============================================================================
// WindowUpdateType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowUpdateType {
    Added = 0,
    Removed = 1,
    Active = 2,
    Focused = 3,
    PropertyChanged = 4,
    RectChanged = 5,
}

// ============================================================================
// WindowVisibilityState
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowVisibilityState {
    WindowLayerStateMax = 0,
    WindowIsVisible = 1,
    WindowLayerStatMin = 2,
    WindowIsInvisible = 3,
}

// ============================================================================
// PropertyChangeAction
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyChangeAction {
    ActionUnknown = 0,
    ActionUpdateRect = 1,
    ActionUpdateMode = 2,
    ActionUpdateFlags = 3,
    ActionUpdateOther = 4,
    ActionUpdateAll = 5,
}

// ============================================================================
// WindowLayoutMode (re-export from above)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowRootNodeType {
    BelowAppWindow = 0,
    AppWindow = 1,
    AboveAppWindow = 2,
}

// ============================================================================
// DragType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DragType {
    DragUndefined = 0,
    DragBottomOrTop = 1,
    DragLeftOrRight = 2,
    DragLeftTopCorner = 3,
    DragRightTopCorner = 4,
}

// ============================================================================
// DisplayStateChangeType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayStateChangeType {
    Unknown = 0,
    Create = 1,
    Destroy = 2,
    SizeChange = 3,
    Rotation = 4,
    VprChange = 5,
}

// ============================================================================
// WindowManagerAgentType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowManagerAgentType {
    FocusChanged = 0,
    SystemBarChanged = 1,
    WindowUpdate = 2,
    AccessibilityWindowInfo = 3,
    WindowVisibility = 4,
    WaterMarkFlag = 5,
    CameraFloat = 6,
    GestureNavigation = 7,
    PiPStateChanged = 8,
    WindowPropertyChange = 9,
}

// ============================================================================
// WindowStateChangeReason
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowStateChangeReason {
    Undefined = 0,
    Create = 1,
    Show = 2,
    Hide = 3,
    Destroy = 4,
    Freeze = 5,
    Unfreeze = 6,
}

// ============================================================================
// AvoidAreaType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AvoidAreaType {
    TypeSystem = 0,
    TypeCutout = 1,
    TypeSystemGesture = 2,
    TypeKeyboard = 3,
    TypeNavigationIndicator = 4,
}

// ============================================================================
// AvoidArea
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct AvoidArea {
    pub top_rect: Rect,
    pub left_rect: Rect,
    pub right_rect: Rect,
    pub bottom_rect: Rect,
}

// ============================================================================
// SystemBarProperty
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct SystemBarProperty {
    pub enable: bool,
    pub enable_animation: bool,
    pub background_color: u32,
    pub content_color: u32,
    pub setting_flag: u32,
}

impl Default for SystemBarProperty {
    fn default() -> Self {
        SystemBarProperty {
            enable: true,
            enable_animation: false,
            background_color: 0,
            content_color: 0,
            setting_flag: 0,
        }
    }
}

// ============================================================================
// WindowGravity
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowGravity {
    WindowGravityBottom = 0,
    WindowGravityTop = 1,
    WindowGravityLeft = 2,
    WindowGravityRight = 3,
    WindowGravityCenter = 4,
}

// ============================================================================
// ScreenshotEventType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenshotEventType {
    BeforeScreenshot = 0,
    AfterScreenshot = 1,
}

// ============================================================================
// MaximizeMode
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaximizeMode {
    ModeRecover = 0,
    ModeAvoidSystemBar = 1,
    ModeFullFill = 2,
}

// ============================================================================
// SystemConfig
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct SystemConfig {
    pub color_mode: i32,
    pub font_size_scale: f32,
    pub language: String,
    pub is_rtl: bool,
}

// ============================================================================
// ModeChangeHotZones
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct ModeChangeHotZones {
    pub is_need_mode_change_hot_zone: bool,
    pub fullscreen_hot_zone: u32,
    pub split_hot_zone: u32,
    pub floating_hot_zone: u32,
}

// ============================================================================
// ModeChangeHotZonesConfig
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct ModeChangeHotZonesConfig {
    pub is_need_mode_change_hot_zone: bool,
    pub fullscreen_hot_zone: u32,
    pub split_hot_zone: u32,
    pub floating_hot_zone: u32,
}

// ============================================================================
// FocusChangeInfo
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct FocusChangeInfo {
    pub window_id: u32,
    pub display_id: u64,
    pub pid: i32,
    pub uid: i32,
    pub window_type: WindowType,
}

// ============================================================================
// SplitRatioConfig
// ============================================================================

#[derive(Debug, Clone)]
pub struct SplitRatioConfig {
    pub min_ratio: f32,
    pub max_ratio: f32,
    pub ratio_points: Vec<i32>,
}

impl Default for SplitRatioConfig {
    fn default() -> Self {
        SplitRatioConfig {
            min_ratio: 0.1,
            max_ratio: 0.9,
            ratio_points: Vec::new(),
        }
    }
}

// ============================================================================
// WindowUIType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowUIType {
    PhoneWindow = 0,
    PcWindow = 1,
    PadWindow = 2,
    InvalidWindow = 3,
}

// ============================================================================
// WindowModeType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowModeType {
    SplitFloating = 0,
    Split = 1,
    Floating = 2,
    Fullscreen = 3,
    FullscreenFloating = 4,
    Other = 5,
}

// ============================================================================
// GlobalWindowMode
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalWindowMode {
    Unknown = 0,
    Fullscreen = 1,
    Split = 2,
    Float = 4,
    Pip = 8,
}

// ============================================================================
// WindowStyleType
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowStyleType {
    Normal = 0,
    Pc = 1,
    Pad = 2,
}

// ============================================================================
// WindowAnimation
// ============================================================================

pub mod window_animation {
    pub const DEFAULT: u32 = 0;
    pub const NONE: u32 = 1;
}

// ============================================================================
// WindowLimits
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowLimits {
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: u32,
    pub max_height: u32,
}

impl Default for WindowLimits {
    fn default() -> Self {
        WindowLimits {
            min_width: 0,
            min_height: 0,
            max_width: u32::MAX,
            max_height: u32::MAX,
        }
    }
}

// ============================================================================
// Transform helper structures
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Transform {
    pub scale_x: f32,
    pub scale_y: f32,
    pub scale_z: f32,
    pub translate_x: f32,
    pub translate_y: f32,
    pub translate_z: f32,
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub rotation_x: f32,
    pub rotation_y: f32,
    pub rotation_z: f32,
}

pub mod transform_helper {
    use super::Transform;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Vector2 {
        pub x: f32,
        pub y: f32,
    }

    #[derive(Debug, Clone, Copy)]
    pub struct Matrix4(pub [[f32; 4]; 4]);

    impl Matrix4 {
        pub const IDENTITY: Matrix4 = Matrix4([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
    }

    impl Default for Matrix4 {
        fn default() -> Self {
            Matrix4::IDENTITY
        }
    }
}

// ============================================================================
// AccessibilityWindowInfo
// ============================================================================

#[derive(Debug, Clone)]
pub struct AccessibilityWindowInfo {
    pub window_id: u32,
    pub display_id: u64,
    pub window_type: WindowType,
    pub window_mode: WindowMode,
    pub is_focused: bool,
    pub rect: Rect,
}

// ============================================================================
// WindowVisibilityInfo
// ============================================================================

#[derive(Debug, Clone)]
pub struct WindowVisibilityInfo {
    pub window_id: u32,
    pub pid: i32,
    pub uid: i32,
    pub visibility: WindowVisibilityState,
    pub window_type: WindowType,
}

// ============================================================================
// UnreliableWindowInfo
// ============================================================================

#[derive(Debug, Clone)]
pub struct UnreliableWindowInfo {
    pub window_id: u32,
    pub display_id: u64,
    pub pid: i32,
    pub window_rect: Rect,
}

// ============================================================================
// SystemBarRegionTint
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct SystemBarRegionTint {
    pub regin: Rect,
    pub prop: SystemBarProperty,
}

impl Default for SystemBarRegionTint {
    fn default() -> Self {
        SystemBarRegionTint {
            regin: Rect::EMPTY_RECT,
            prop: SystemBarProperty::default(),
        }
    }
}

pub type SystemBarRegionTints = HashMap<WindowType, SystemBarRegionTint>;

// ============================================================================
// AbilityInfo (minimal)
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct AbilityInfo {
    pub bundle_name: String,
    pub ability_name: String,
    pub is_ability_info_valid: bool,
    pub mission_id: u32,
    pub api_compatible_version: u32,
    pub window_mode_support_type: u32,
    pub request_window_mode_support_type: u32,
}

// ============================================================================
// MoveDragProperty
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct MoveDragProperty {
    pub start_pointer_pos: PointInfo,
    pub start_window_pos: PointInfo,
    pub pointer_id: i32,
    pub source_type: i32,
}

// ============================================================================
// DisplayInfo (minimal placeholder)
// ============================================================================

#[derive(Debug, Clone)]
pub struct DisplayInfo {
    pub id: u64,
    pub screen_id: u64,
    pub width: u32,
    pub height: u32,
    pub virtual_pixel_ratio: f32,
    pub rotation: Rotation,
    pub orientation: DisplayOrientation,
    pub display_state_change_type: DisplayStateChangeType,
}

impl Default for DisplayInfo {
    fn default() -> Self {
        DisplayInfo {
            id: 0,
            screen_id: 0,
            width: 0,
            height: 0,
            virtual_pixel_ratio: 1.0,
            rotation: Rotation::Rotation0,
            orientation: DisplayOrientation::Portrait,
            display_state_change_type: DisplayStateChangeType::Unknown,
        }
    }
}

// ============================================================================
// WindowTransitionInfo (placeholder)
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct WindowTransitionInfo {
    pub ability_token: Option<()>, // IRemoteObject placeholder
    pub window_id: u32,
    pub display_id: u64,
    pub mission_id: u32,
    pub bundle_name: String,
    pub ability_name: String,
    pub window_mode: WindowMode,
    pub window_rect: Rect,
    pub is_cold_start: bool,
}

// ============================================================================
// WindowInfoOption
// ============================================================================

#[derive(Debug, Clone)]
pub struct WindowInfoOption {
    pub display_id: u64,
}

// ============================================================================
// WindowInfo
// ============================================================================

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub window_id: u32,
    pub window_name: String,
}

// ============================================================================
// WindowLayoutInfo
// ============================================================================

#[derive(Debug, Clone)]
pub struct WindowLayoutInfo {
    pub window_id: u32,
    pub rect: Rect,
}

// ============================================================================
// MainWindowInfo
// ============================================================================

#[derive(Debug, Clone)]
pub struct MainWindowInfo {
    pub window_id: u32,
    pub bundle_name: String,
}

// ============================================================================
// CallingWindowInfo
// ============================================================================

#[derive(Debug, Clone)]
pub struct CallingWindowInfo {
    pub window_id: u32,
}

// ============================================================================
// WSError
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WSError {
    WsOk = 0,
    WsErrorDeviceNotSupport = 801,
}

// ============================================================================
// FocusChangeReason
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusChangeReason {
    Default = 0,
    SaRequest = 1,
}
