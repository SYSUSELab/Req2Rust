use crate::types::*;
use crate::window_node::WindowNode;

/// TransitionEvent for remote animation processing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionEvent {
    AppTransition = 0,
    Home = 1,
    Minimize = 2,
    Close = 3,
    BackTransition = 4,
    CloseButton = 5,
    BackgroundTransition = 6,
    Unknown = 7,
}

/// RemoteAnimation - handles window animation via remote animation controller.
/// Translated from OHOS Rosen::RemoteAnimation.
pub struct RemoteAnimation {
    is_remote_animation_enable: bool,
    animation_first: bool,
    allocation_id: std::sync::atomic::AtomicU32,
    window_animation_controller_id: u64, // simplified
    window_root_id: u64, // simplified
    window_controller_id: u64, // simplified
}

impl RemoteAnimation {
    pub fn new() -> Self {
        RemoteAnimation {
            is_remote_animation_enable: false,
            animation_first: false,
            allocation_id: std::sync::atomic::AtomicU32::new(0),
            window_animation_controller_id: 0,
            window_root_id: 0,
            window_controller_id: 0,
        }
    }

    pub fn check_transition(
        src_info: &WindowTransitionInfo,
        src_node: &WindowNode,
        dst_info: &WindowTransitionInfo,
        dst_node: &WindowNode,
    ) -> bool {
        true
    }

    pub fn get_transition_event(
        src_info: &WindowTransitionInfo,
        dst_info: &WindowTransitionInfo,
        src_node: &WindowNode,
        dst_node: &WindowNode,
    ) -> TransitionEvent {
        TransitionEvent::AppTransition
    }

    pub fn set_window_animation_controller(controller_id: u64) -> WMError {
        // Set remote animation controller
        WMError::Ok
    }

    pub fn check_animation_controller() -> bool {
        true
    }

    pub fn check_remote_animation_enabled(_display_id: u64) -> bool {
        false
    }

    pub fn notify_animation_transition(
        src_info: &WindowTransitionInfo,
        dst_info: &WindowTransitionInfo,
        src_node: &WindowNode,
        dst_node: &WindowNode,
    ) -> WMError {
        WMError::Ok
    }

    pub fn notify_animation_minimize(
        src_info: &WindowTransitionInfo,
        src_node: &WindowNode,
    ) -> WMError {
        WMError::Ok
    }

    pub fn notify_animation_close(
        src_info: &WindowTransitionInfo,
        src_node: &WindowNode,
        event: TransitionEvent,
    ) -> WMError {
        WMError::Ok
    }

    pub fn notify_animation_by_home() -> WMError {
        WMError::Ok
    }

    pub fn notify_animation_screen_unlock<F>(
        callback: F,
        node: &WindowNode,
    ) -> WMError
    where
        F: FnOnce() + Send + 'static,
    {
        WMError::Ok
    }

    pub fn on_remote_die(remote_object_id: u64) {
        // Handle remote animation controller death
    }

    pub fn notify_animation_ability_died(info: &WindowTransitionInfo) {
        // Handle animation ability death
    }

    pub fn set_animation_first(animation_first: bool) {
        // Static setter
    }

    pub fn is_animation_first() -> bool {
        false
    }

    pub fn is_remote_animation_enabled_and_first(_display_id: u64) -> bool {
        false
    }
}
