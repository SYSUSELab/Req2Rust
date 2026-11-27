use std::collections::VecDeque;
use std::sync::Mutex;

use crate::types::*;

// ============================================================================
// WindowNodeState
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowNodeState {
    Initial = 0,
    StartingCreated = 1,
    ShowAnimationPlaying = 2,
    ShowAnimationDone = 3,
    HideAnimationPlaying = 4,
    HideAnimationDone = 5,
    Shown = 6,
    Hidden = 7,
    Destroyed = 8,
}

// ============================================================================
// WindowNodeStateMachine
// ============================================================================

pub type StateTask = Box<dyn FnOnce() + Send>;

struct StateTaskEntry {
    name: String,
    task: Option<StateTask>,
}

pub struct WindowNodeStateMachine {
    state_task_q: VecDeque<StateTaskEntry>,
    curr_state: WindowNodeState,
    task_count: i32,
    destroy_only_self: bool,
    destroy_task: Option<StateTask>,
    // For debug/logging
    window_id: u32,
    window_type: WindowType,
    count1: u32,
    count2: u32,
}

impl std::fmt::Debug for WindowNodeStateMachine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowNodeStateMachine")
            .field("curr_state", &self.curr_state)
            .field("task_count", &self.task_count)
            .field("destroy_only_self", &self.destroy_only_self)
            .field("window_id", &self.window_id)
            .field("window_type", &self.window_type)
            .field("has_destroy_task", &self.destroy_task.is_some())
            .finish()
    }
}

impl WindowNodeStateMachine {
    pub fn new() -> Self {
        WindowNodeStateMachine {
            state_task_q: VecDeque::new(),
            curr_state: WindowNodeState::Initial,
            task_count: 0,
            destroy_only_self: true,
            destroy_task: None,
            window_id: 0,
            window_type: WindowType::AppMainWindow,
            count1: 0,
            count2: 0,
        }
    }

    pub fn transition_to(&mut self, state: WindowNodeState) {
        self.curr_state = state;
    }

    pub fn update_animation_task_count(&mut self, is_add: bool) {
        if is_add {
            self.task_count += 1;
        } else {
            self.task_count = (self.task_count - 1).max(0);
        }
    }

    pub fn get_animation_count(&self) -> i32 {
        self.task_count
    }

    pub fn is_window_node_shown_or_showing(&self) -> bool {
        self.curr_state == WindowNodeState::Shown
            || self.curr_state == WindowNodeState::ShowAnimationPlaying
    }

    pub fn is_remote_animation_playing(&self) -> bool {
        self.curr_state == WindowNodeState::ShowAnimationPlaying
            || self.curr_state == WindowNodeState::HideAnimationPlaying
    }

    pub fn is_window_node_hidden_or_hiding(&self) -> bool {
        self.curr_state == WindowNodeState::Hidden
            || self.curr_state == WindowNodeState::HideAnimationPlaying
    }

    pub fn get_current_state(&self) -> WindowNodeState {
        self.curr_state
    }

    pub fn is_show_animation_playing(&self) -> bool {
        self.curr_state == WindowNodeState::ShowAnimationPlaying
    }

    pub fn is_hide_animation_playing(&self) -> bool {
        self.curr_state == WindowNodeState::HideAnimationPlaying
    }

    pub fn set_destroy_task_param(&mut self, only_self: bool) {
        self.destroy_only_self = only_self;
    }

    pub fn get_destroy_task_param(&self) -> bool {
        self.destroy_only_self
    }

    pub fn set_destroy_task<F>(&mut self, task: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.destroy_task = Some(Box::new(task));
    }

    pub fn get_destroy_task(&mut self) -> Option<StateTask> {
        self.destroy_task.take()
    }

    pub fn reset_animation_task_count(&mut self, task_count: i32) {
        self.task_count = task_count;
    }

    pub fn gen_state_machine_info(&self) -> String {
        format!(
            "WindowNodeStateMachine[state={:?}, taskCount={}, destroyOnlySelf={}, winId={}, type={:?}]",
            self.curr_state, self.task_count, self.destroy_only_self, self.window_id, self.window_type
        )
    }

    // Test helpers
    pub fn set_window_id(&mut self, id: u32) {
        self.window_id = id;
    }

    pub fn set_window_type(&mut self, wt: WindowType) {
        self.window_type = wt;
    }
}
