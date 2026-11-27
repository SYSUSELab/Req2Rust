use crate::types::*;
use crate::display_group_controller::DisplayGroupWindowTree;
use crate::window_layout_policy::WindowLayoutPolicyBase;
use crate::window_node::WindowNode;
use std::collections::HashMap;

/// Cascade layout policy for window management.
/// Translated from OHOS Rosen::WindowLayoutPolicyCascade.
#[derive(Debug)]
pub struct WindowLayoutPolicyCascade {
    base: WindowLayoutPolicyBase,
    cascade_rects_map: HashMap<u64, CascadeRects>,
}

#[derive(Debug, Clone)]
struct CascadeRects {
    pub primary_rect: Rect,
    pub secondary_rect: Rect,
    pub divider_rect: Rect,
    pub default_cascade_rect: Rect,
}

impl CascadeRects {
    fn new() -> Self {
        CascadeRects {
            primary_rect: Rect::EMPTY_RECT,
            secondary_rect: Rect::EMPTY_RECT,
            divider_rect: Rect::EMPTY_RECT,
            default_cascade_rect: Rect::EMPTY_RECT,
        }
    }
}

impl WindowLayoutPolicyCascade {
    pub fn new(display_group_window_tree: DisplayGroupWindowTree) -> Self {
        WindowLayoutPolicyCascade {
            base: WindowLayoutPolicyBase::new(display_group_window_tree),
            cascade_rects_map: HashMap::new(),
        }
    }

    pub fn launch(&mut self) {
        self.init_all_rects();
    }

    pub fn reorder(&mut self) {
        // Reorder windows (placeholder)
    }

    pub fn get_divider_rect(&self, display_id: u64) -> Rect {
        self.cascade_rects_map
            .get(&display_id)
            .map(|r| r.divider_rect)
            .unwrap_or(Rect::EMPTY_RECT)
    }

    pub fn set_split_divider_window_rects(&mut self, divider_window_rects: HashMap<u64, Rect>) {
        for (display_id, rect) in divider_window_rects {
            if let Some(cascade_rects) = self.cascade_rects_map.get_mut(&display_id) {
                cascade_rects.divider_rect = rect;
            }
        }
    }

    pub fn perform_window_layout(
        &mut self,
        node: &WindowNode,
        update_type: WindowUpdateType,
    ) {
        self.layout_pre_process(node, update_type);
        self.update_layout_rect(node);
    }

    pub fn get_maximize_rect(&self, node: &WindowNode, max_rect: &mut Rect) {
        *max_rect = self.base.display_group_rect;
    }

    pub fn is_multi_display(&self) -> bool {
        self.base.is_multi_display
    }

    pub fn get_display_group_rect(&self) -> Rect {
        self.base.get_display_group_rect()
    }

    fn init_all_rects(&mut self) {
        let display_ids: Vec<u64> = self.base.display_group_window_tree.keys().copied().collect();
        for display_id in display_ids {
            self.init_split_rects(display_id);
            self.init_cascade_rect(display_id);
        }
    }

    fn init_split_rects(&mut self, display_id: u64) {
        let cascade = self.cascade_rects_map
            .entry(display_id)
            .or_insert_with(CascadeRects::new);
        cascade.primary_rect = Rect::EMPTY_RECT;
        cascade.secondary_rect = Rect::EMPTY_RECT;
        cascade.divider_rect = Rect::EMPTY_RECT;
    }

    fn init_cascade_rect(&mut self, display_id: u64) {
        let cascade = self.cascade_rects_map
            .entry(display_id)
            .or_insert_with(CascadeRects::new);
        cascade.default_cascade_rect = self.base.display_group_rect;
    }

    fn update_layout_rect(&mut self, node: &WindowNode) {
        // Placeholder implementation
        let display_id = node.get_display_id();
        let window_mode = node.get_window_mode();

        match window_mode {
            WindowMode::SplitPrimary | WindowMode::SplitSecondary => {
                self.layout_split_nodes(display_id, WindowUpdateType::RectChanged, false);
            }
            _ => {
                // Cascade layout for non-split windows
            }
        }
    }

    fn layout_split_nodes(
        &mut self,
        display_id: u64,
        _update_type: WindowUpdateType,
        _layout_by_divider: bool,
    ) {
        // Placeholder split node layout
    }

    fn layout_pre_process(&mut self, node: &WindowNode, update_type: WindowUpdateType) {
        // Pre-process layout
        let _ = (node, update_type);
    }

    pub fn get_cur_cascade_rect(&self, _node: &WindowNode) -> Rect {
        Rect::EMPTY_RECT
    }

    pub fn step_cascade_rect(&self, rect: Rect, display_id: u64) -> Rect {
        let cascade_x_offset: i32 = 37;
        let cascade_y_offset: i32 = 37;
        Rect::new(
            rect.x + cascade_x_offset,
            rect.y + cascade_y_offset,
            rect.width,
            rect.height,
        )
    }
}
