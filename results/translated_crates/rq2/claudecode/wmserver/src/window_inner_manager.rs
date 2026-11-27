use crate::drag_controller::MoveDragController;
use crate::types::*;
use crate::window_node::WindowNode;
use crate::window_property::WindowProperty;

/// InnerWMRunningState
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InnerWMRunningState {
    StateNotStart = 0,
    StateRunning = 1,
}

/// WindowInnerManager - manages inner windows (placeholder, boot, freeze cover).
/// Translated from OHOS Rosen::WindowInnerManager.
pub struct WindowInnerManager {
    pid: i32,
    is_recent_holder_enable: bool,
    move_drag_controller: MoveDragController,
    state: InnerWMRunningState,
    is_report_task_start: bool,
    rs_ui_director_id: u64,
}

impl WindowInnerManager {
    pub fn new() -> Self {
        WindowInnerManager {
            pid: INVALID_PID,
            is_recent_holder_enable: false,
            move_drag_controller: MoveDragController::new(),
            state: InnerWMRunningState::StateNotStart,
            is_report_task_start: false,
            rs_ui_director_id: 0,
        }
    }

    pub fn start(&mut self, enable_recent_holder: bool) {
        self.is_recent_holder_enable = enable_recent_holder;
        self.state = InnerWMRunningState::StateRunning;
    }

    pub fn stop(&mut self) {
        self.state = InnerWMRunningState::StateNotStart;
        self.move_drag_controller.stop();
    }

    pub fn create_inner_window(
        &mut self,
        _name: String,
        _display_id: u64,
        _rect: Rect,
        _window_type: WindowType,
        _mode: WindowMode,
    ) {
        // Create an inner window
    }

    pub fn destroy_inner_window(
        &mut self,
        _display_id: u64,
        _window_type: WindowType,
    ) {
        // Destroy an inner window
    }

    pub fn update_inner_window(
        &mut self,
        _display_id: u64,
        _window_type: WindowType,
        _width: u32,
        _height: u32,
    ) {
        // Update inner window size
    }

    pub fn minimize_ability(&self, _node_id: usize, _is_from_user: bool) {
        // Notify ability manager to minimize
    }

    pub fn terminate_ability(&self, _node_id: usize) {
        // Notify ability manager to terminate
    }

    pub fn close_ability(&self, _node_id: usize) {
        // Notify ability manager to close
    }

    pub fn complete_first_frame_drawing(&self, _node_id: usize) {
        // Notify that first frame is drawn
    }

    pub fn update_mission_snap_shot(
        &self,
        _node_id: usize,
        _pixel_map: Option<&[u8]>,
    ) {
        // Update mission snapshot
    }

    pub fn notify_server_ready_to_move_or_drag(
        &mut self,
        window_id: u32,
        window_property: &WindowProperty,
        move_drag_property: &MoveDragProperty,
    ) -> bool {
        self.move_drag_controller.handle_ready_to_move_or_drag(
            window_id,
            window_property,
            move_drag_property,
        );
        true
    }

    pub fn notify_window_end_up_moving_or_dragging(&mut self, window_id: u32) {
        self.move_drag_controller.handle_end_up_moving_or_dragging(window_id);
    }

    pub fn notify_window_removed_or_destroyed(&mut self, window_id: u32) {
        self.move_drag_controller.handle_window_removed_or_destroyed(window_id);
    }

    pub fn get_pid(&self) -> i32 {
        self.pid
    }

    pub fn get_move_drag_controller(&self) -> &MoveDragController {
        &self.move_drag_controller
    }

    pub fn init(&mut self) -> bool {
        self.move_drag_controller.init()
    }
}
