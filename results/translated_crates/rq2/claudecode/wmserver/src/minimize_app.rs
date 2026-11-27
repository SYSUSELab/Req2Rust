use crate::types::*;
use crate::window_node::WindowNode;
use std::collections::HashMap;

/// MinimizeReason for window minimization
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MinimizeReason {
    MinimizeButton = 1,
    MinimizeAll = 1 << 1,
    LayoutTile = 1 << 2,
    LayoutCascade = 1 << 3,
    MaxAppCount = 1 << 4,
    SplitReplace = 1 << 5,
    SplitQuit = 1 << 6,
    GestureAnimation = 1 << 7,
    OtherWindow = 1 << 8,
    InvalidModeOrSizeInTile = 1 << 9,
}

/// MinimizeApp - tracks windows that need to be minimized.
/// Translated from OHOS Rosen::MinimizeApp.
#[derive(Debug)]
pub struct MinimizeApp {
    need_minimize_app_nodes: HashMap<MinimizeReason, Vec<usize>>, // Use node index/id
    is_minimized_by_other_window: bool,
}

impl MinimizeApp {
    pub fn new() -> Self {
        MinimizeApp {
            need_minimize_app_nodes: HashMap::new(),
            is_minimized_by_other_window: false,
        }
    }

    pub fn add_need_minimize_app(&mut self, node_id: usize, reason: MinimizeReason) {
        self.need_minimize_app_nodes
            .entry(reason)
            .or_insert_with(Vec::new)
            .push(node_id);
    }

    pub fn execute_minimize_all(&mut self) -> Vec<(MinimizeReason, Vec<usize>)> {
        let result: Vec<(MinimizeReason, Vec<usize>)> = self.need_minimize_app_nodes
            .drain()
            .collect();
        result
    }

    pub fn execute_minimize_target_reasons(&mut self, reasons: u32) -> Vec<(MinimizeReason, Vec<usize>)> {
        let mut result = Vec::new();
        // Check each known reason against the bitmask
        let all_reasons = [
            MinimizeReason::MinimizeButton,
            MinimizeReason::MinimizeAll,
            MinimizeReason::LayoutTile,
            MinimizeReason::LayoutCascade,
            MinimizeReason::MaxAppCount,
            MinimizeReason::SplitReplace,
            MinimizeReason::SplitQuit,
            MinimizeReason::GestureAnimation,
            MinimizeReason::OtherWindow,
            MinimizeReason::InvalidModeOrSizeInTile,
        ];
        for reason in &all_reasons {
            if (reasons & (*reason as u32)) != 0 {
                if let Some(nodes) = self.need_minimize_app_nodes.remove(reason) {
                    result.push((*reason, nodes));
                }
            }
        }
        result
    }

    pub fn set_minimized_by_other_config(&mut self, is_minimized_by_other: bool) {
        self.is_minimized_by_other_window = is_minimized_by_other;
    }

    pub fn clear_nodes_with_reason(&mut self, reason: MinimizeReason) {
        self.need_minimize_app_nodes.remove(&reason);
    }

    pub fn is_node_need_minimize(&self, node_id: usize) -> bool {
        self.need_minimize_app_nodes
            .values()
            .any(|nodes| nodes.contains(&node_id))
    }

    pub fn get_need_minimize_app_nodes_with_reason(
        &self,
        reason: MinimizeReason,
    ) -> Option<&Vec<usize>> {
        self.need_minimize_app_nodes.get(&reason)
    }

    pub fn is_node_need_minimize_with_reason(
        &self,
        node_id: usize,
        reason: MinimizeReason,
    ) -> bool {
        self.need_minimize_app_nodes
            .get(&reason)
            .map(|nodes| nodes.contains(&node_id))
            .unwrap_or(false)
    }

    pub fn is_from_user(reason: MinimizeReason) -> bool {
        matches!(
            reason,
            MinimizeReason::MinimizeAll
                | MinimizeReason::MinimizeButton
                | MinimizeReason::MaxAppCount
                | MinimizeReason::LayoutTile
                | MinimizeReason::InvalidModeOrSizeInTile
                | MinimizeReason::SplitReplace
                | MinimizeReason::SplitQuit
        )
    }

    pub fn enable_minimize(_reason: MinimizeReason) -> bool {
        true
    }
}

impl Default for MinimizeApp {
    fn default() -> Self {
        MinimizeApp::new()
    }
}
