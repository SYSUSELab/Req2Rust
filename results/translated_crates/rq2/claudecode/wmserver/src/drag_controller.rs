use crate::types::*;
use crate::window_property::WindowProperty;

/// DragController - handles drag across windows.
/// Translated from OHOS Rosen::DragController.
pub struct DragController {
    hit_window_id: u64,
}

impl DragController {
    pub fn new() -> Self {
        DragController {
            hit_window_id: 0,
        }
    }

    pub fn start_drag(&mut self, _window_id: u32) {
        // Start drag operation
    }

    pub fn update_drag_info(&mut self, _window_id: u32) {
        // Update drag position info
    }

    pub fn finish_drag(&mut self, _window_id: u32) {
        // Finish drag operation
        self.hit_window_id = 0;
    }

    pub fn get_hit_window(&self, display_id: u64, _point: &PointInfo) -> Option<u32> {
        // Find which window is hit by the given point
        None
    }

    pub fn get_hit_point(&self, _window_id: u32, _point: &mut PointInfo) -> bool {
        false
    }
}

/// MoveDragController - handles move and drag operations for floating windows.
/// Translated from OHOS Rosen::MoveDragController.
pub struct MoveDragController {
    window_property: WindowProperty,
    move_drag_property: MoveDragProperty,
    active_window_id: u32,
    limit_rect_map: std::collections::HashMap<u64, Rect>,
}

impl MoveDragController {
    pub fn new() -> Self {
        MoveDragController {
            window_property: WindowProperty::new(),
            move_drag_property: MoveDragProperty::default(),
            active_window_id: INVALID_WINDOW_ID,
            limit_rect_map: std::collections::HashMap::new(),
        }
    }

    pub fn init(&mut self) -> bool {
        true
    }

    pub fn stop(&mut self) {
        self.active_window_id = INVALID_WINDOW_ID;
    }

    pub fn handle_ready_to_move_or_drag(
        &mut self,
        window_id: u32,
        window_property: &WindowProperty,
        move_drag_property: &MoveDragProperty,
    ) {
        self.active_window_id = window_id;
        self.window_property.copy_from(window_property);
        self.move_drag_property = move_drag_property.clone();
    }

    pub fn handle_end_up_moving_or_dragging(&mut self, _window_id: u32) {
        self.reset_move_or_drag_state();
    }

    pub fn handle_window_removed_or_destroyed(&mut self, window_id: u32) {
        if self.active_window_id == window_id {
            self.reset_move_or_drag_state();
        }
    }

    pub fn consume_pointer_event(&self, _pointer_event: &[u8]) {
        // Simplified pointer event handling
    }

    pub fn get_active_window_id(&self) -> u32 {
        self.active_window_id
    }

    pub fn handle_display_limit_rect_change(
        &mut self,
        limit_rect_map: &std::collections::HashMap<u64, Rect>,
    ) {
        self.limit_rect_map = limit_rect_map.clone();
    }

    pub fn check_window_rect(&self, display_id: u64, vpr: f32, rect: &Rect) -> bool {
        if let Some(limit_rect) = self.limit_rect_map.get(&display_id) {
            rect.x >= limit_rect.x
                && rect.y >= limit_rect.y
                && rect.right() <= limit_rect.right()
                && rect.bottom() <= limit_rect.bottom()
        } else {
            true
        }
    }

    fn reset_move_or_drag_state(&mut self) {
        self.active_window_id = INVALID_WINDOW_ID;
    }

    pub fn get_move_drag_property(&self) -> &MoveDragProperty {
        &self.move_drag_property
    }

    pub fn get_window_property(&self) -> &WindowProperty {
        &self.window_property
    }
}
