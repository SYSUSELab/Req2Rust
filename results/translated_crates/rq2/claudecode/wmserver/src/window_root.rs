use crate::types::*;
use crate::window_node::WindowNode;
use crate::window_node_container::WindowNodeContainer;
use std::collections::HashMap;

/// WindowManagerAgentType -> list of agent IDs
pub type AgentMap = HashMap<WindowManagerAgentType, Vec<u64>>;

/// Event enum for window events
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowEvent {
    RemoteDied,
}

/// Callback type for window events
pub type WindowEventCallback = Box<dyn Fn(WindowEvent, u64) + Send + Sync>;

/// WindowRoot - root manager for all windows across displays.
/// Translated from OHOS Rosen::WindowRoot.
pub struct WindowRoot {
    window_node_map: HashMap<u32, WindowNode>,
    window_id_map: HashMap<u64, u32>,       // IRemoteObject -> window id
    surface_id_window_node_map: HashMap<u64, u32>, // surface node id -> window id
    last_visible_data: Vec<(u64, WindowVisibilityState)>,
    window_node_container_map: HashMap<u64, WindowNodeContainer>,
    display_id_map: HashMap<u64, Vec<u64>>, // screen id -> display ids
    last_water_mark_show_states: bool,
    need_check_focus_window: bool,
    last_gesture_native_enabled: bool,
    window_manager_agents: AgentMap,
    max_app_window_number: u32,
    split_ratio_config: SplitRatioConfig,
    callback: Option<WindowEventCallback>,
}

impl WindowRoot {
    pub fn new<F>(callback: F) -> Self
    where
        F: Fn(WindowEvent, u64) + Send + Sync + 'static,
    {
        WindowRoot {
            window_node_map: HashMap::new(),
            window_id_map: HashMap::new(),
            surface_id_window_node_map: HashMap::new(),
            last_visible_data: Vec::new(),
            window_node_container_map: HashMap::new(),
            display_id_map: HashMap::new(),
            last_water_mark_show_states: false,
            need_check_focus_window: false,
            last_gesture_native_enabled: true,
            window_manager_agents: HashMap::new(),
            max_app_window_number: 100,
            split_ratio_config: SplitRatioConfig::default(),
            callback: Some(Box::new(callback)),
        }
    }

    pub fn get_or_create_window_node_container(
        &mut self,
        display_id: u64,
    ) -> &mut WindowNodeContainer {
        let screen_id = self.get_screen_group_id(display_id);
        self.window_node_container_map
            .entry(screen_id)
            .or_insert_with(|| WindowNodeContainer::new(screen_id))
    }

    pub fn get_window_node_container(
        &self,
        display_id: u64,
    ) -> Option<&WindowNodeContainer> {
        let screen_id = self.get_screen_group_id_static(display_id);
        self.window_node_container_map.get(&screen_id)
    }

    pub fn create_window_node_container(
        &mut self,
        default_display_id: u64,
        display_info: &DisplayInfo,
    ) -> &mut WindowNodeContainer {
        let screen_id = display_info.screen_id;
        let container = WindowNodeContainer::new(screen_id);
        self.window_node_container_map.insert(screen_id, container);
        self.window_node_container_map.get_mut(&screen_id).unwrap()
    }

    pub fn get_window_node(&self, window_id: u32) -> Option<&WindowNode> {
        self.window_node_map.get(&window_id)
    }

    pub fn get_window_node_mut(&mut self, window_id: u32) -> Option<&mut WindowNode> {
        self.window_node_map.get_mut(&window_id)
    }

    pub fn get_window_node_by_mission_id(&self, _mission_id: u32) -> Option<&WindowNode> {
        self.window_node_map
            .values()
            .find(|n| n.ability_info.mission_id == _mission_id)
    }

    pub fn save_window(&mut self, node: WindowNode) -> WMError {
        let window_id = node.get_window_id();
        self.window_node_map.insert(window_id, node);
        WMError::Ok
    }

    pub fn find_window_node_with_token(&self, token: u64) -> Option<&WindowNode> {
        let window_id = self.window_id_map.get(&token).copied().unwrap_or(INVALID_WINDOW_ID);
        self.window_node_map.get(&window_id)
    }

    pub fn add_window_node(
        &mut self,
        parent_id: u32,
        node: &mut WindowNode,
        from_starting_win: bool,
    ) -> WMError {
        let display_id = node.get_display_id();
        let container = self.get_or_create_window_node_container(display_id);
        // Simplified: add to root node
        let window_id = node.get_window_id();
        self.window_node_map.entry(window_id).or_insert_with(|| {
            WindowNode::new_empty()
        });
        WMError::Ok
    }

    pub fn remove_window_node(
        &mut self,
        window_id: u32,
        from_animation: bool,
    ) -> WMError {
        let display_id = self.window_node_map
            .get(&window_id)
            .map(|n| n.get_display_id())
            .unwrap_or(0);
        self.window_node_map.remove(&window_id);

        // Clean up from containers
        let screen_id = self.get_screen_group_id(display_id);
        if let Some(container) = self.window_node_container_map.get_mut(&screen_id) {
            let _ = container.handle_remove_window(&mut WindowNode::new_empty());
        }
        WMError::Ok
    }

    pub fn destroy_window(&mut self, window_id: u32, only_self: bool) -> WMError {
        self.window_node_map.remove(&window_id);
        WMError::Ok
    }

    pub fn request_focus(&mut self, window_id: u32) -> WMError {
        if let Some(container) = self.get_or_any_container_mut() {
            container.set_focus_window(window_id)
        } else {
            WMError::InvalidWindow
        }
    }

    pub fn minimize_all_app_windows(&mut self, display_id: u64) {
        let screen_id = self.get_screen_group_id(display_id);
        if let Some(container) = self.window_node_container_map.get_mut(&screen_id) {
            container.minimize_all_app_windows(display_id);
        }
    }

    pub fn set_window_layout_mode(
        &mut self,
        display_id: u64,
        mode: WindowLayoutMode,
    ) -> WMError {
        let screen_id = self.get_screen_group_id(display_id);
        if let Some(container) = self.window_node_container_map.get_mut(&screen_id) {
            container.switch_layout_policy(mode, display_id, false)
        } else {
            WMError::InvalidDisplay
        }
    }

    pub fn get_avoid_area_by_type(
        &self,
        window_id: u32,
        avoid_area_type: AvoidAreaType,
    ) -> AvoidArea {
        if let Some(node) = self.window_node_map.get(&window_id) {
            let display_id = node.get_display_id();
            if let Some(container) = self.get_window_node_container(display_id) {
                return container.get_avoid_area_by_type(node, avoid_area_type, None);
            }
        }
        AvoidArea::default()
    }

    pub fn get_top_window_id(&self, main_win_id: u32, top_win_id: &mut u32) -> WMError {
        *top_win_id = INVALID_WINDOW_ID;
        WMError::Ok
    }

    pub fn get_all_display_ids(&self) -> Vec<u64> {
        let mut ids = Vec::new();
        for container in self.window_node_container_map.values() {
            let controller = container.get_display_group_controller();
        }
        ids
    }

    pub fn get_total_window_num(&self) -> u32 {
        self.window_node_map.len() as u32
    }

    pub fn process_display_change(
        &mut self,
        default_display_id: u64,
        display_info: &DisplayInfo,
        display_info_map: &HashMap<u64, DisplayInfo>,
        change_type: DisplayStateChangeType,
    ) {
        match change_type {
            DisplayStateChangeType::Create => {
                self.process_display_create(default_display_id, display_info, display_info_map);
            }
            DisplayStateChangeType::Destroy => {
                self.process_display_destroy(default_display_id, display_info, display_info_map);
            }
            _ => {
                // Handle size change, rotation, etc.
                let screen_id = display_info.screen_id;
                if let Some(container) = self.window_node_container_map.get_mut(&screen_id) {
                    let controller = container.get_display_group_controller_mut();
                    let rect_map = Self::get_all_display_rects_by_display_info(display_info_map);
                    controller.process_display_change(
                        default_display_id,
                        display_info,
                        &rect_map,
                        change_type,
                    );
                }
            }
        }
    }

    pub fn get_display_group_rect(&self, display_id: u64) -> Rect {
        let screen_id = self.get_screen_group_id_static(display_id);
        self.window_node_container_map
            .get(&screen_id)
            .map(|c| c.get_display_group_rect())
            .unwrap_or(Rect::EMPTY_RECT)
    }

    pub fn update_size_change_reason(
        &mut self,
        window_id: u32,
        reason: WindowSizeChangeReason,
    ) -> WMError {
        if let Some(node) = self.window_node_map.get_mut(&window_id) {
            node.set_window_size_change_reason(reason);
            WMError::Ok
        } else {
            WMError::InvalidWindow
        }
    }

    pub fn set_brightness(&mut self, window_id: u32, brightness: f32) {
        if let Some(node) = self.window_node_map.get_mut(&window_id) {
            node.set_brightness(brightness);
        }
    }

    pub fn handle_keep_screen_on(&mut self, window_id: u32, require_lock: bool) {
        let display_id = self.window_node_map
            .get(&window_id)
            .map(|node| node.get_display_id())
            .unwrap_or(0);
        if let Some(container) = self.window_node_container_map.get_mut(&display_id) {
            container.handle_keep_screen_on(
                &WindowNode::new_empty(), // simplified
                require_lock,
            );
        }
    }

    pub fn set_max_app_window_number(&mut self, window_num: u32) {
        self.max_app_window_number = window_num;
    }

    pub fn get_window_visibility_info(
        &self,
        infos: &mut Vec<WindowVisibilityInfo>,
    ) {
        for node in self.window_node_map.values() {
            infos.push(WindowVisibilityInfo {
                window_id: node.get_window_id(),
                pid: node.get_calling_pid(),
                uid: node.get_calling_uid(),
                visibility: node.get_visibility_state(),
                window_type: node.get_window_type(),
            });
        }
    }

    pub fn get_unreliable_window_info(
        &self,
        window_id: i32,
        infos: &mut Vec<UnreliableWindowInfo>,
    ) {
        for node in self.window_node_map.values() {
            infos.push(UnreliableWindowInfo {
                window_id: node.get_window_id(),
                display_id: node.get_display_id(),
                pid: node.get_calling_pid(),
                window_rect: node.get_window_rect(),
            });
        }
    }

    pub fn has_private_window(&self, display_id: u64) -> bool {
        let screen_id = self.get_screen_group_id_static(display_id);
        self.window_node_container_map
            .get(&screen_id)
            .map(|c| c.has_private_window())
            .unwrap_or(false)
    }

    pub fn set_gesture_navigation_enabled(&mut self, enable: bool) -> WMError {
        self.last_gesture_native_enabled = enable;
        WMError::Ok
    }

    pub fn set_split_ratios(&mut self, split_ratio_numbers: Vec<f32>) {
        self.split_ratio_config.ratio_points = split_ratio_numbers
            .into_iter()
            .map(|r| (r * 100.0) as i32)
            .collect();
    }

    pub fn get_split_screen_window_nodes(&self, display_id: u64) -> Vec<u32> {
        Vec::new()
    }

    // Private helpers
    fn get_screen_group_id(&self, display_id: u64) -> u64 {
        display_id // Simplified: assume display_id == screen_id
    }

    fn get_screen_group_id_static(&self, display_id: u64) -> u64 {
        display_id
    }

    fn get_or_any_container_mut(&mut self) -> Option<&mut WindowNodeContainer> {
        self.window_node_container_map.values_mut().next()
    }

    fn get_mut_container(&mut self, display_id: u64) -> Option<&mut WindowNodeContainer> {
        let screen_id = self.get_screen_group_id(display_id);
        self.window_node_container_map.get_mut(&screen_id)
    }

    fn process_display_create(
        &mut self,
        default_display_id: u64,
        display_info: &DisplayInfo,
        display_info_map: &HashMap<u64, DisplayInfo>,
    ) {
        self.create_window_node_container(default_display_id, display_info);
    }

    fn process_display_destroy(
        &mut self,
        default_display_id: u64,
        display_info: &DisplayInfo,
        display_info_map: &HashMap<u64, DisplayInfo>,
    ) {
        let screen_id = display_info.screen_id;
        self.window_node_container_map.remove(&screen_id);
    }

    fn get_all_display_rects_by_display_info(
        display_info_map: &HashMap<u64, DisplayInfo>,
    ) -> HashMap<u64, Rect> {
        display_info_map
            .iter()
            .map(|(id, info)| (*id, Rect::new(0, 0, info.width, info.height)))
            .collect()
    }

    // Agent management
    pub fn register_window_manager_agent(
        &mut self,
        agent_type: WindowManagerAgentType,
        agent_id: u64,
    ) {
        self.window_manager_agents
            .entry(agent_type)
            .or_insert_with(Vec::new)
            .push(agent_id);
    }

    pub fn unregister_window_manager_agent(
        &mut self,
        agent_type: WindowManagerAgentType,
        agent_id: u64,
    ) {
        if let Some(agents) = self.window_manager_agents.get_mut(&agent_type) {
            agents.retain(|id| *id != agent_id);
        }
    }
}
