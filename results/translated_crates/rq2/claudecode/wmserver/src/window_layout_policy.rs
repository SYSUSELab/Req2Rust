use crate::types::*;
use crate::display_group_controller::DisplayGroupWindowTree;
use crate::display_group_info::DisplayGroupInfo;
use crate::window_node::WindowNode;
use std::collections::HashMap;

/// DockWindowShowState
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockWindowShowState {
    NotShown = 0,
    ShownInBottom = 1,
    ShownInLeft = 2,
    ShownInRight = 3,
    ShownInTop = 4,
}

/// AvoidPosType for avoid area calculations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvoidPosType {
    Unknown = 0,
    Top = 1,
    Bottom = 2,
    Left = 3,
    Right = 4,
}

/// WindowLayoutPolicy - base layout policy class.
/// Translated from OHOS Rosen::WindowLayoutPolicy.
#[derive(Debug)]
pub struct WindowLayoutPolicyBase {
    pub display_group_rect: Rect,
    pub display_group_limit_rect: Rect,
    pub is_multi_display: bool,
    pub limit_rect_map: HashMap<u64, Rect>,
    pub display_group_window_tree: DisplayGroupWindowTree,
    pub restoring_divider_window_rects: HashMap<u64, Rect>,
    pub split_ratio_points_map: HashMap<u64, Vec<i32>>,
    pub floating_bottom_pos_y: u32,
    pub max_floating_window_size: u32,
}

impl WindowLayoutPolicyBase {
    pub fn new(display_group_window_tree: DisplayGroupWindowTree) -> Self {
        WindowLayoutPolicyBase {
            display_group_rect: Rect::EMPTY_RECT,
            display_group_limit_rect: Rect::EMPTY_RECT,
            is_multi_display: false,
            limit_rect_map: HashMap::new(),
            display_group_window_tree,
            restoring_divider_window_rects: HashMap::new(),
            split_ratio_points_map: HashMap::new(),
            floating_bottom_pos_y: 0,
            max_floating_window_size: 0,
        }
    }

    pub fn is_multi_display(&self) -> bool {
        self.is_multi_display
    }

    pub fn get_display_group_rect(&self) -> Rect {
        self.display_group_rect
    }

    pub fn set_cascade_rect_bottom_pos_y_limit(floating_bottom_pos_y: u32) {
        // Static config
    }

    pub fn set_max_floating_window_size(max_size: u32) {
        // Static config
    }

    pub fn get_divider_rect(&self, _display_id: u64) -> Rect {
        Rect::EMPTY_RECT
    }

    pub fn is_tile_rect_satisfied_with_size_limits(&self, _node: &WindowNode) -> bool {
        true
    }

    pub fn set_split_ratio_points(
        &mut self,
        display_id: u64,
        split_ratio_points: Vec<i32>,
    ) {
        self.split_ratio_points_map.insert(display_id, split_ratio_points);
    }

    pub fn get_maximize_rect(&self, node: &WindowNode, max_rect: &mut Rect) {
        *max_rect = self.display_group_rect;
    }

    // Methods for multiDisplay
    pub fn update_multi_display_flag(&mut self) {
        self.is_multi_display = false;
    }

    pub fn update_display_group_rect(&mut self) {
        // Placeholder
    }

    pub fn update_display_group_limit_rect(&mut self) {
        self.display_group_limit_rect = self.display_group_rect;
    }

    pub fn post_process_when_display_change(&mut self) {
        // Placeholder
    }

    pub fn process_display_create(
        &mut self,
        display_id: u64,
        display_rect_map: &HashMap<u64, Rect>,
    ) {
        // Handle display creation
        let _ = (display_id, display_rect_map);
    }

    pub fn process_display_destroy(
        &mut self,
        display_id: u64,
        display_rect_map: &HashMap<u64, Rect>,
    ) {
        // Handle display destruction
        let _ = (display_id, display_rect_map);
    }

    pub fn process_display_size_change_or_rotation(
        &mut self,
        display_id: u64,
        display_rect_map: &HashMap<u64, Rect>,
    ) {
        // Handle display size/rotation change
        self.update_display_rect_and_display_group_info(display_rect_map);
    }

    pub fn process_display_vpr_change(&mut self, display_id: u64) {
        let _ = display_id;
    }

    fn update_display_rect_and_display_group_info(
        &mut self,
        display_rect_map: &HashMap<u64, Rect>,
    ) {
        if let Some(rect) = display_rect_map.values().next() {
            self.display_group_rect = *rect;
        }
    }

    pub fn fix_window_rect_within_display(&self, _node: &WindowNode) {
        // Placeholder
    }

    pub fn is_vertical_display(&self, _display_id: u64) -> bool {
        false
    }

    pub fn get_avoid_pos_type(&self, _rect: &Rect, _display_id: u64) -> AvoidPosType {
        AvoidPosType::Unknown
    }

    pub fn update_display_limit_rect(&self, _node: &WindowNode, limit_rect: &mut Rect) {
        *limit_rect = self.display_group_rect;
    }

    pub fn get_system_size_limits(
        &self,
        _node: &WindowNode,
        display_rect: &Rect,
        vpr: f32,
    ) -> WindowLimits {
        WindowLimits {
            min_width: 0,
            min_height: 0,
            max_width: display_rect.width,
            max_height: display_rect.height,
        }
    }

    pub fn update_window_size_limits(&self, _node: &WindowNode) {
        // Placeholder
    }
}
