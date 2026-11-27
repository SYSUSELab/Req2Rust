use crate::types::*;
use crate::window_node::WindowNode;

/// WindowPairStatus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowPairStatus {
    Empty = 0,
    SinglePrimary = 1,
    SingleSecondary = 2,
    SingleSplit = 3,
    PrimaryAndSecondary = 4,
    PrimaryAndDivider = 5,
    SecondaryAndDivider = 6,
    PairedDone = 7,
}

/// WindowPair - manages paired split-screen windows.
/// Translated from OHOS Rosen::WindowPair.
#[derive(Debug)]
pub struct WindowPair {
    ratio: f32,
    display_id: u64,
    primary: Option<u32>,    // window node id
    secondary: Option<u32>,  // window node id
    divider: Option<u32>,    // window node id
    status: WindowPairStatus,
    divider_rect: Rect,
    exit_split_points: Vec<i32>,
    split_ratio_points: Vec<i32>,
    split_ratio_config: SplitRatioConfig,
    is_all_split_app_windows_restoring: bool,
}

impl WindowPair {
    pub fn new(display_id: u64) -> Self {
        WindowPair {
            ratio: DEFAULT_SPLIT_RATIO,
            display_id,
            primary: None,
            secondary: None,
            divider: None,
            status: WindowPairStatus::Empty,
            divider_rect: Rect::EMPTY_RECT,
            exit_split_points: Vec::new(),
            split_ratio_points: Vec::new(),
            split_ratio_config: SplitRatioConfig::default(),
            is_all_split_app_windows_restoring: false,
        }
    }

    pub fn clear(&mut self) {
        self.primary = None;
        self.secondary = None;
        self.divider = None;
        self.status = WindowPairStatus::Empty;
    }

    pub fn set_split_ratio(&mut self, ratio: f32) {
        self.ratio = ratio;
    }

    pub fn get_split_ratio(&self) -> f32 {
        self.ratio
    }

    pub fn is_paired(&self) -> bool {
        self.status == WindowPairStatus::PairedDone
    }

    pub fn is_abnormal_status(&self) -> bool {
        matches!(
            self.status,
            WindowPairStatus::SingleSplit | WindowPairStatus::Empty
        )
    }

    pub fn get_pair_status(&self) -> WindowPairStatus {
        self.status
    }

    pub fn get_divider_window(&self) -> Option<u32> {
        self.divider
    }

    pub fn set_divider_rect(&mut self, rect: Rect) {
        self.divider_rect = rect;
    }

    pub fn get_divider_rect(&self) -> Rect {
        self.divider_rect
    }

    pub fn is_forbid_dock_slice_move(&self) -> bool {
        false // placeholder
    }

    pub fn exit_split_mode(&mut self) {
        self.clear();
    }

    pub fn is_dock_slice_in_exit_split_mode_area(&self, exit_split_points: &[i32]) -> bool {
        if exit_split_points.len() < 2 {
            return false;
        }
        // Check if divider position is within exit area
        let divider_pos = self.divider_rect.x;
        divider_pos >= exit_split_points[0] && divider_pos <= exit_split_points[1]
    }

    pub fn set_split_ratio_config(&mut self, config: SplitRatioConfig) {
        self.split_ratio_config = config;
    }

    pub fn calculate_split_ratio_points(&mut self, display_rect: &Rect) {
        self.split_ratio_points.clear();
        let range = self.split_ratio_config.max_ratio - self.split_ratio_config.min_ratio;
        for &point in &self.split_ratio_config.ratio_points {
            let pos = (display_rect.width as f32
                * (self.split_ratio_config.min_ratio + range * point as f32))
                as i32;
            self.split_ratio_points.push(pos);
        }
    }

    pub fn get_exit_split_points(&self) -> &[i32] {
        &self.exit_split_points
    }

    pub fn get_split_ratio_points(&self) -> &[i32] {
        &self.split_ratio_points
    }

    pub fn is_during_split(&self) -> bool {
        self.status == WindowPairStatus::Empty || self.status == WindowPairStatus::PairedDone
    }

    pub fn handle_remove_window(&mut self, node_id: u32) {
        if self.primary == Some(node_id) {
            self.primary = None;
        }
        if self.secondary == Some(node_id) {
            self.secondary = None;
        }
        if self.divider == Some(node_id) {
            self.divider = None;
        }
        self.update_window_pair_status();
    }

    pub fn update_if_split_related(&mut self, node: &WindowNode) {
        let node_id = node.get_window_id();
        let window_type = node.get_window_type();
        let window_mode = node.get_window_mode();

        if self.primary == Some(node_id) || self.secondary == Some(node_id) {
            return;
        }

        // Update pair based on mode
        match window_mode {
            WindowMode::SplitPrimary => {
                self.primary = Some(node_id);
            }
            WindowMode::SplitSecondary => {
                self.secondary = Some(node_id);
            }
            _ => {}
        }
        self.update_window_pair_status();
    }

    pub fn get_paired_windows(&self) -> Vec<u32> {
        let mut result = Vec::new();
        if let Some(id) = self.primary {
            result.push(id);
        }
        if let Some(id) = self.secondary {
            result.push(id);
        }
        if let Some(id) = self.divider {
            result.push(id);
        }
        result
    }

    pub fn take_pair_snapshot(&self) -> bool {
        // Placeholder
        false
    }

    pub fn clear_pair_snapshot(&mut self) {
        // Placeholder
    }

    fn update_window_pair_status(&mut self) {
        match (self.primary, self.secondary, self.divider) {
            (None, None, None) => self.status = WindowPairStatus::Empty,
            (Some(_), None, None) => self.status = WindowPairStatus::SinglePrimary,
            (None, Some(_), None) => self.status = WindowPairStatus::SingleSecondary,
            (Some(_), Some(_), None) => self.status = WindowPairStatus::PrimaryAndSecondary,
            (Some(_), None, Some(_)) => self.status = WindowPairStatus::PrimaryAndDivider,
            (None, Some(_), Some(_)) => self.status = WindowPairStatus::SecondaryAndDivider,
            (Some(_), Some(_), Some(_)) => self.status = WindowPairStatus::PairedDone,
            _ => self.status = WindowPairStatus::Empty,
        }
    }
}
