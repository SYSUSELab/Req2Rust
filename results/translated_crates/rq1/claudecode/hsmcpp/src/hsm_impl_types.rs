// hsm_impl_types.rs - HSM 内部类型定义（对应 HsmImplTypes.hpp/cpp）
// 包含 HSM 实现中使用的状态、转移、事件等相关结构体
#![allow(dead_code)]

use crate::types::*;
use crate::variant::*;

// ============================================================================
// 调试日志动作类型
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HsmLogAction {
    Idle,
    Transition,
    TransitionEntrypoint,
    CallbackExit,
    CallbackEnter,
    CallbackState,
    OnEnterActions,
    OnExitActions,
}

// ============================================================================
// 事件处理状态
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HsmEventStatus {
    Pending,
    DoneOk,
    DoneFailed,
    Canceled,
}

// ============================================================================
// 转移行为类型
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionBehavior {
    Regular,
    Entrypoint,
    Forced,
}

// ============================================================================
// 状态回调结构
// ============================================================================

#[derive(Default)]
pub struct StateCallbacks {
    pub on_state_changed: Option<StateChangedCallback>,
    pub on_entering: Option<StateEnterCallback>,
    pub on_exiting: Option<StateExitCallback>,
}

impl StateCallbacks {
    pub fn new(
        on_state_changed: Option<StateChangedCallback>,
        on_entering: Option<StateEnterCallback>,
        on_exiting: Option<StateExitCallback>,
    ) -> Self {
        StateCallbacks {
            on_state_changed,
            on_entering,
            on_exiting,
        }
    }
}

// ============================================================================
// 状态入口点结构
// ============================================================================

#[derive(Clone)]
pub struct StateEntryPoint {
    pub state: StateID,
    pub on_event: EventID,
    pub check_condition: Option<TransitionConditionCallback>,
    pub expected_condition_value: bool,
}

impl Default for StateEntryPoint {
    fn default() -> Self {
        StateEntryPoint {
            state: INVALID_HSM_STATE_ID,
            on_event: INVALID_HSM_EVENT_ID,
            check_condition: None,
            expected_condition_value: true,
        }
    }
}

// ============================================================================
// 转移信息结构
// ============================================================================

#[derive(Clone)]
pub struct TransitionInfo {
    pub from_state: StateID,
    pub destination_state: StateID,
    pub transition_type: TransitionType,
    pub on_transition: Option<TransitionCallback>,
    pub check_condition: Option<TransitionConditionCallback>,
    pub expected_condition_value: bool,
}

impl Default for TransitionInfo {
    fn default() -> Self {
        TransitionInfo {
            from_state: INVALID_HSM_STATE_ID,
            destination_state: INVALID_HSM_STATE_ID,
            transition_type: TransitionType::ExternalTransition,
            on_transition: None,
            check_condition: None,
            expected_condition_value: true,
        }
    }
}

impl TransitionInfo {
    pub fn new(
        from: StateID,
        to: StateID,
        trans_type: TransitionType,
        on_transition: Option<TransitionCallback>,
        check_condition: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) -> Self {
        TransitionInfo {
            from_state: from,
            destination_state: to,
            transition_type: trans_type,
            on_transition,
            check_condition,
            expected_condition_value,
        }
    }
}

// ============================================================================
// 待处理事件信息结构
// ============================================================================

/// 待处理事件信息（对应 C++ PendingEventInfo）
#[derive(Clone)]
pub struct PendingEventInfo {
    pub transition_type: TransitionBehavior,
    pub id: EventID,
    pub args: Option<Vec<Variant>>,
    pub forced_transitions_info: Option<Vec<TransitionInfo>>,
    pub ignore_entry_points: bool,
}

impl Default for PendingEventInfo {
    fn default() -> Self {
        PendingEventInfo {
            transition_type: TransitionBehavior::Regular,
            id: INVALID_HSM_EVENT_ID,
            args: None,
            forced_transitions_info: None,
            ignore_entry_points: false,
        }
    }
}

impl PendingEventInfo {
    pub fn new(event_id: EventID, args: Vec<Variant>) -> Self {
        PendingEventInfo {
            transition_type: TransitionBehavior::Regular,
            id: event_id,
            args: Some(args),
            forced_transitions_info: None,
            ignore_entry_points: false,
        }
    }

    /// 获取参数引用
    pub fn get_args(&self) -> &[Variant] {
        static EMPTY: Vec<Variant> = Vec::new();
        self.args.as_ref().map(|v| v.as_slice()).unwrap_or(&EMPTY)
    }
}

// ============================================================================
// 历史信息结构
// ============================================================================

#[derive(Clone)]
pub struct HistoryInfo {
    pub history_type: HistoryType,
    pub default_target: StateID,
    pub default_target_transition_callback: Option<TransitionCallback>,
    pub previous_active_states: Vec<StateID>,
}

impl Default for HistoryInfo {
    fn default() -> Self {
        HistoryInfo {
            history_type: HistoryType::Shallow,
            default_target: INVALID_HSM_STATE_ID,
            default_target_transition_callback: None,
            previous_active_states: Vec::new(),
        }
    }
}

impl HistoryInfo {
    pub fn new(
        history_type: HistoryType,
        default_target: StateID,
        transition_callback: Option<TransitionCallback>,
    ) -> Self {
        HistoryInfo {
            history_type,
            default_target,
            default_target_transition_callback: transition_callback,
            previous_active_states: Vec::new(),
        }
    }
}

// ============================================================================
// 状态动作信息结构
// ============================================================================

#[derive(Clone)]
pub struct StateActionInfo {
    pub action: StateAction,
    pub action_args: Vec<Variant>,
}
