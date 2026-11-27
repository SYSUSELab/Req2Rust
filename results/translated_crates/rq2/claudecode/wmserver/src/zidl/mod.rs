/// ZIDL (IPC) module for window manager interfaces.
/// Translated from OHOS foundation/window/window_manager/wmserver/include/zidl/

/// IWindowManager trait - the main window manager IPC interface.
/// Translated from OHOS Rosen::IWindowManager.
pub trait IWindowManager {
    fn create_window(
        &mut self,
        surface_node_id: u64,
        window_id: &mut u32,
        token_id: u64,
    ) -> u32; // Returns WMError

    fn add_window(&mut self, property_data: &[u8]) -> u32;
    fn remove_window(&mut self, window_id: u32, is_from_inner_kits: bool) -> u32;
    fn destroy_window(&mut self, window_id: u32, only_self: bool) -> u32;
    fn request_focus(&mut self, window_id: u32) -> u32;
    fn get_avoid_area_by_type(
        &self,
        window_id: u32,
        avoid_area_type: u32,
    ) -> (u32, Vec<u8>); // Returns (WMError, serialized AvoidArea)
    fn get_top_window_id(&self, main_win_id: u32, top_win_id: &mut u32) -> u32;
    fn minimize_all_app_windows(&mut self, display_id: u64) -> u32;
    fn toggle_shown_state_for_all_app_windows(&mut self) -> u32;
    fn set_window_layout_mode(&mut self, mode: u32) -> u32;
    fn update_property(&mut self, property_data: &[u8], action: u32) -> u32;
    fn set_window_gravity(&mut self, window_id: u32, gravity: u32, percent: u32) -> u32;
    fn register_window_manager_agent(
        &mut self,
        agent_type: u32,
        agent_data: &[u8],
    ) -> u32;
    fn unregister_window_manager_agent(
        &mut self,
        agent_type: u32,
        agent_data: &[u8],
    ) -> u32;
    fn get_accessibility_window_info(&self, infos: &mut Vec<u8>) -> u32;
    fn get_visibility_window_info(&self, infos: &mut Vec<u8>) -> u32;
    fn set_window_animation_controller(&mut self, controller_id: u64) -> u32;
}

/// WindowManagerMessage enum for IPC transaction IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowManagerMessage {
    CreateWindow = 0,
    AddWindow = 1,
    RemoveWindow = 2,
    DestroyWindow = 3,
    RequestFocus = 4,
    RegisterFocusChangedListener = 5,
    UnregisterFocusChangedListener = 6,
    RegisterWindowManagerAgent = 7,
    UnregisterWindowManagerAgent = 8,
    GetAvoidArea = 9,
    GetTopWindowId = 10,
    ProcessPointDown = 11,
    ProcessPointUp = 12,
    MinimizeAllAppWindows = 13,
    ToggleShownStateForAllAppWindows = 14,
    SetBackgroundBlur = 15,
    SetAlpha = 16,
    UpdateLayoutMode = 17,
    NotifyScreenshotEvent = 18,
    UpdateProperty = 19,
    GetAccessibilityWindowInfo = 20,
    ListWindowInfo = 21,
    GetWindowLayoutInfo = 22,
    GetGlobalWindowMode = 23,
    GetVisibilityWindowInfo = 24,
    AnimationSetController = 25,
    GetSystemConfig = 26,
    NotifyWindowTransition = 27,
    GetFullscreenAndSplitHotZone = 28,
    GetAnimationCallback = 29,
    UpdateAvoidAreaListener = 30,
    UpdateRsTree = 31,
    BindDialogTarget = 32,
    NotifyReadyMoveOrDrag = 33,
    SetAnchorAndScale = 34,
    SetAnchorOffset = 35,
    OffWindowZoom = 36,
    RaiseWindowZOrder = 37,
    GetSnapshot = 38,
    GestureNavigationEnabled = 39,
    SetWindowGravity = 40,
    DispatchKeyEvent = 41,
    NotifyDumpInfoResult = 42,
    GetWindowAnimationTargets = 43,
    SetMaximizeMode = 44,
    GetMaximizeMode = 45,
    GetFocusWindowInfo = 46,
    GetUnreliableWindowInfo = 47,
}

impl WindowManagerMessage {
    pub fn from_u32(value: u32) -> Option<Self> {
        match value {
            0 => Some(WindowManagerMessage::CreateWindow),
            1 => Some(WindowManagerMessage::AddWindow),
            2 => Some(WindowManagerMessage::RemoveWindow),
            3 => Some(WindowManagerMessage::DestroyWindow),
            4 => Some(WindowManagerMessage::RequestFocus),
            9 => Some(WindowManagerMessage::GetAvoidArea),
            10 => Some(WindowManagerMessage::GetTopWindowId),
            13 => Some(WindowManagerMessage::MinimizeAllAppWindows),
            14 => Some(WindowManagerMessage::ToggleShownStateForAllAppWindows),
            17 => Some(WindowManagerMessage::UpdateLayoutMode),
            19 => Some(WindowManagerMessage::UpdateProperty),
            20 => Some(WindowManagerMessage::GetAccessibilityWindowInfo),
            24 => Some(WindowManagerMessage::GetVisibilityWindowInfo),
            25 => Some(WindowManagerMessage::AnimationSetController),
            26 => Some(WindowManagerMessage::GetSystemConfig),
            27 => Some(WindowManagerMessage::NotifyWindowTransition),
            32 => Some(WindowManagerMessage::BindDialogTarget),
            34 => Some(WindowManagerMessage::SetAnchorAndScale),
            35 => Some(WindowManagerMessage::SetAnchorOffset),
            36 => Some(WindowManagerMessage::OffWindowZoom),
            37 => Some(WindowManagerMessage::RaiseWindowZOrder),
            38 => Some(WindowManagerMessage::GetSnapshot),
            39 => Some(WindowManagerMessage::GestureNavigationEnabled),
            40 => Some(WindowManagerMessage::SetWindowGravity),
            44 => Some(WindowManagerMessage::SetMaximizeMode),
            45 => Some(WindowManagerMessage::GetMaximizeMode),
            46 => Some(WindowManagerMessage::GetFocusWindowInfo),
            47 => Some(WindowManagerMessage::GetUnreliableWindowInfo),
            _ => None,
        }
    }
}
