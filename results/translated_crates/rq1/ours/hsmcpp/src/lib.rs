#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

pub mod hsm;
pub mod dispatcher;
pub mod dispatcher_std;
pub mod dispatcher_freertos;
pub mod variant;
pub mod logging;
pub mod debug;
pub use hsm::Hsm;
pub use dispatcher::Dispatcher;
pub use variant::Variant;

use std::fmt;

pub type StateID = u32;
pub type EventID = u32;
pub type TimerID = i32;
pub type HandlerID = u64;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TransitionType { External, Internal }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryType { Shallow, Deep }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HsmEventStatus { Pending, DoneOk, DoneFailed, Canceled }

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StateActionType { StartTimer, StopTimer, RestartTimer, TriggerTransition }

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StateActionTrigger { OnStateEntry, OnStateExit }

pub type StateChangedCallback = Box<dyn Fn(StateID, StateID, &[Variant]) + Send + Sync>;
pub type TransitionConditionCallback = Box<dyn Fn(&[Variant]) -> bool + Send + Sync>;
pub type TransitionCallback = Box<dyn Fn(&[Variant]) + Send + Sync>;
pub type EventHandlerFunc = Box<dyn Fn(EventID, &[Variant]) + Send + Sync>;
pub type TimerHandlerFunc = Box<dyn Fn(TimerID) + Send + Sync>;
pub type FailedTransitionCallback = Box<dyn Fn(&[StateID], EventID, &[Variant]) + Send + Sync>;

#[derive(Debug, Clone)]
pub struct StateAction {
    pub action_type: StateActionType,
    pub args: Vec<Variant>,
}

pub struct HistoryInfo {
    pub mode: HistoryType,
    pub default_target: Option<StateID>,
    pub on_transition: Option<TransitionCallback>,
}

impl fmt::Debug for HistoryInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HistoryInfo")
            .field("mode", &self.mode)
            .field("default_target", &self.default_target)
            .field("on_transition", &self.on_transition.as_ref().map(|_| &"<callback>"))
            .finish()
    }
}

impl Clone for HistoryInfo {
    fn clone(&self) -> Self {
        HistoryInfo {
            mode: self.mode,
            default_target: self.default_target,
            on_transition: None,
        }
    }
}

pub const INVALID_EVENT_ID: EventID = u32::MAX;
pub const INVALID_STATE_ID: StateID = u32::MAX;
pub const INVALID_HANDLER_ID: HandlerID = u64::MAX;
pub const INVALID_TIMER_ID: TimerID = -1;
