use crate::types::*;
use std::collections::HashMap;

/// WindowManagerAgentController - manages window manager agents.
/// Translated from OHOS Rosen::WindowManagerAgentController.
pub struct WindowManagerAgentController {
    agents: HashMap<WindowManagerAgentType, Vec<u64>>, // agent type -> agent IDs
}

impl WindowManagerAgentController {
    pub fn new() -> Self {
        WindowManagerAgentController {
            agents: HashMap::new(),
        }
    }

    pub fn register_window_manager_agent(
        &mut self,
        agent_id: u64,
        agent_type: WindowManagerAgentType,
    ) -> WMError {
        self.agents
            .entry(agent_type)
            .or_insert_with(Vec::new)
            .push(agent_id);
        WMError::Ok
    }

    pub fn unregister_window_manager_agent(
        &mut self,
        agent_id: u64,
        agent_type: WindowManagerAgentType,
    ) -> WMError {
        if let Some(agents) = self.agents.get_mut(&agent_type) {
            agents.retain(|id| *id != agent_id);
        }
        WMError::Ok
    }

    pub fn update_focus_change_info(
        &self,
        _focus_change_info: &FocusChangeInfo,
        _focused: bool,
    ) {
        // Notify focus change agents
    }

    pub fn update_window_mode_type_info(&self, _mode_type: WindowModeType) {
        // Notify window mode type agents
    }

    pub fn update_system_bar_region_tints(
        &self,
        display_id: u64,
        tints: &SystemBarRegionTints,
    ) {
        // Notify system bar tint agents
    }

    pub fn notify_accessibility_window_info(
        &self,
        infos: &[AccessibilityWindowInfo],
        update_type: WindowUpdateType,
    ) {
        // Notify accessibility agents
    }

    pub fn update_window_visibility_info(
        &self,
        infos: &[WindowVisibilityInfo],
    ) {
        // Notify visibility agents
    }

    pub fn update_camera_float_window_status(
        &self,
        access_token_id: u32,
        is_showing: bool,
    ) {
        // Notify camera float agents
    }

    pub fn notify_water_mark_flag_changed_result(&self, show_water_mark: bool) {
        // Notify watermark agents
    }

    pub fn notify_gesture_navigation_enabled_result(&self, enable: bool) {
        // Notify gesture navigation agents
    }
}
