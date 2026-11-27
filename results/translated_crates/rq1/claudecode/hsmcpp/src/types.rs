// types.rs - 全局类型定义（对应 HsmTypes.hpp）
// 包含 HSM 使用的基本类型别名、枚举和回调类型

use crate::variant::Variant;

/// Handler ID，由分发器返回用于事件、定时器和队列事件处理器
pub type HandlerID = i32;

/// 定时器 ID，用于标识 HierarchicalStateMachine 的定时器
pub type TimerID = i32;

/// 事件 ID，与 HierarchicalStateMachine 配合使用
pub type EventID = i32;

/// 状态 ID，与 HierarchicalStateMachine 配合使用
pub type StateID = i32;

/// 用于指示同步 API 无限等待
pub const HSM_WAIT_INDEFINITELY: i32 = 0;

/// 通用无效 ID 值
const INVALID_ID: i32 = -1000;

/// 无效的 HSM 事件 ID
pub const INVALID_HSM_EVENT_ID: EventID = INVALID_ID;

/// 无效的 HSM 状态 ID
pub const INVALID_HSM_STATE_ID: StateID = INVALID_ID;

/// 无效的 HSM 定时器 ID
pub const INVALID_HSM_TIMER_ID: TimerID = INVALID_ID;

/// 无效的分发器处理器 ID
pub const INVALID_HSM_DISPATCHER_HANDLER_ID: HandlerID = 0;

// ============================================================================
// 回调类型定义
// ============================================================================

/// 转移回调函数类型。参数为 transition() API 中提供的 Variant 列表。
pub type TransitionCallback = std::sync::Arc<dyn Fn(&[Variant]) + Send + Sync>;

/// 转移条件回调函数类型。参数为 transition() API 中提供的 Variant 列表。
/// 返回 true 允许转移，false 阻止转移。
pub type TransitionConditionCallback = std::sync::Arc<dyn Fn(&[Variant]) -> bool + Send + Sync>;

/// 状态变更回调函数类型。参数为 transition() API 中提供的 Variant 列表。
pub type StateChangedCallback = std::sync::Arc<dyn Fn(&[Variant]) + Send + Sync>;

/// 状态进入回调函数类型。参数为 transition() API 中提供的 Variant 列表。
/// 返回 true 允许当前转移继续，false 取消转移。
pub type StateEnterCallback = std::sync::Arc<dyn Fn(&[Variant]) -> bool + Send + Sync>;

/// 状态退出回调函数类型。
/// 返回 true 允许当前转移继续，false 取消转移。
pub type StateExitCallback = std::sync::Arc<dyn Fn() -> bool + Send + Sync>;

/// 转移失败回调函数类型。当 HSM 无法处理新事件时调用。
/// 参数: 活动状态列表, 事件 ID, Variant 参数列表
pub type TransitionFailedCallback =
    std::sync::Arc<dyn Fn(&[StateID], EventID, &[Variant]) + Send + Sync>;

// ============================================================================
// 枚举定义
// ============================================================================

/// 定义历史状态类型。历史状态可以是浅层或深层。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryType {
    /// 只记住父状态的直接子状态
    Shallow,
    /// 记住子状态层次结构中的最后活动状态
    Deep,
}

/// 定义自转移类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionType {
    /// 自转移期间不引起状态变更
    InternalTransition,
    /// 自转移期间退出当前状态
    ExternalTransition,
}

/// 定义状态动作的触发器。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StateActionTrigger {
    /// 状态进入时触发动作
    OnStateEntry,
    /// 状态退出时触发动作
    OnStateExit,
}

/// 定义状态动作的类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateAction {
    /// 启动定时器。参数: TimerID, intervalMs(i32), singleshot(bool)
    StartTimer,
    /// 停止定时器。参数: TimerID
    StopTimer,
    /// 重启定时器。参数: TimerID
    RestartTimer,
    /// 触发转移。参数: EventID
    Transition,
}
