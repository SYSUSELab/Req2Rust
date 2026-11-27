use crate::types::*;
use crate::display_group_controller::DisplayGroupWindowTree;
use crate::window_layout_policy::WindowLayoutPolicyBase;
use crate::window_node::WindowNode;
use std::collections::{HashMap, VecDeque};

/// Tile layout policy for window management.
/// Translated from OHOS Rosen::WindowLayoutPolicyTile.
#[derive(Debug)]
pub struct WindowLayoutPolicyTile {
    base: WindowLayoutPolicyBase,
    max_tile_win_num_map: HashMap<u64, u32>,
    preset_rects_map: HashMap<u64, Vec<Vec<Rect>>>,
    foreground_nodes_map: HashMap<u64, VecDeque<u32>>,
}

impl WindowLayoutPolicyTile {
    pub fn new(display_group_window_tree: DisplayGroupWindowTree) -> Self {
        WindowLayoutPolicyTile {
            base: WindowLayoutPolicyBase::new(display_group_window_tree),
            max_tile_win_num_map: HashMap::new(),
            preset_rects_map: HashMap::new(),
            foreground_nodes_map: HashMap::new(),
        }
    }

    pub fn launch(&mut self) {
        let display_ids: Vec<u64> = self.base.display_group_window_tree.keys().copied().collect();
        for display_id in display_ids {
            self.init_tile_rects(display_id);
            self.init_tile_queue(display_id);
        }
    }

    pub fn is_tile_rect_satisfied_with_size_limits(&self, node: &WindowNode) -> bool {
        let limits = node.get_window_size_limits();
        let rect = node.get_window_rect();
        rect.width >= limits.min_width && rect.height >= limits.min_height
    }

    pub fn perform_window_layout(
        &mut self,
        node: &WindowNode,
        update_type: WindowUpdateType,
    ) {
        let display_id = node.get_display_id();
        match update_type {
            WindowUpdateType::Added => {
                self.push_back_node_in_tile_queue(node, display_id);
                self.apply_preset_rect_for_tile_windows(display_id);
            }
            WindowUpdateType::Removed => {
                self.remove_node_from_tile_queue(node);
                self.apply_preset_rect_for_tile_windows(display_id);
            }
            _ => {
                self.update_layout_rect(node);
            }
        }
    }

    fn init_tile_rects(&mut self, display_id: u64) {
        let max_num = self.get_max_tile_win_num(display_id);
        self.max_tile_win_num_map.insert(display_id, max_num);

        let mut preset_rects = Vec::new();
        // Generate preset tile layouts based on max_num
        for num in 1..=max_num {
            let mut layouts = Vec::new();
            for i in 0..num {
                let width = self.base.display_group_rect.width / num;
                let x = i * width;
                layouts.push(Rect::new(
                    x as i32,
                    self.base.display_group_rect.y,
                    width,
                    self.base.display_group_rect.height,
                ));
            }
            preset_rects.push(layouts);
        }
        self.preset_rects_map.insert(display_id, preset_rects);
    }

    fn get_max_tile_win_num(&self, _display_id: u64) -> u32 {
        2 // Default max tile windows
    }

    fn init_tile_queue(&mut self, display_id: u64) {
        self.foreground_nodes_map
            .entry(display_id)
            .or_insert_with(VecDeque::new);
    }

    fn push_back_node_in_tile_queue(&mut self, node: &WindowNode, display_id: u64) {
        let node_id = node.get_window_id();
        let queue = self.foreground_nodes_map
            .entry(display_id)
            .or_insert_with(VecDeque::new);
        if !queue.contains(&node_id) {
            queue.push_back(node_id);
        }
    }

    fn remove_node_from_tile_queue(&mut self, node: &WindowNode) {
        let node_id = node.get_window_id();
        for queue in self.foreground_nodes_map.values_mut() {
            queue.retain(|id| *id != node_id);
        }
    }

    fn is_window_already_in_tile_queue(&self, node: &WindowNode) -> bool {
        let node_id = node.get_window_id();
        self.foreground_nodes_map
            .values()
            .any(|q| q.contains(&node_id))
    }

    fn apply_preset_rect_for_tile_windows(&mut self, display_id: u64) {
        // Apply preset rects to tile windows
        if let (Some(queue), Some(presets)) = (
            self.foreground_nodes_map.get(&display_id),
            self.preset_rects_map.get(&display_id),
        ) {
            let count = queue.len();
            let layout_idx = if count > 0 { (count - 1).min(presets.len() - 1) } else { 0 };
            if !presets.is_empty() {
                let _layout = &presets[layout_idx];
                // Apply layout to windows
            }
        }
    }

    fn update_layout_rect(&mut self, _node: &WindowNode) {
        // Placeholder implementation
    }
}
