pub use crate::*;

// 定义过渡模型：TransitionType 枚举、Method 枚举、Request 结构体、TransitionBase/Transition 结构体以及 TransitionSets/Targets。

use crate::StateId;
use crate::Short;
use crate::Long;


// unit_id: unit.rust.transition.transition_type
// description: 定义过渡类型枚举，区分即时和延迟过渡。包含 Change, Restart, Resume, Utilize, Randomize, Schedule 六个变体。其中 Schedule 表示延迟调度，其他变体表示即时执行。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_transition_hpp
// BEGIN GENERATED BODY unit.rust.transition.transition_type
/// Transition types used by `Request` and `Transition`.
///
/// All variants except [`Schedule`] represent immediate transitions that are
/// executed during the current processing cycle. [`Schedule`] is a scheduled
/// transition that is deferred to a later cycle.
// TransitionType now derives PartialEq and Eq for comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionType {
    /// Immediate transition: change to the specified destination.
    Change,
    /// Immediate transition: restart the specified state.
    Restart,
    /// Immediate transition: resume the specified state.
    Resume,
    /// Immediate transition: utilize utility-based selection among children.
    Utilize,
    /// Immediate transition: randomize selection among children.
    Randomize,
    /// Immediate transition: select a specific child (used in composite regions).
    Select,
    /// Scheduled transition: deferred and applied in a subsequent cycle.
    Schedule,
}
// END GENERATED BODY unit.rust.transition.transition_type

// unit_id: unit.rust.transition.method
// description: 定义状态生命周期方法枚举。列出所有可能的状态生命周期方法名称，用于在 Transition 中记录触发过渡的方法上下文。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_transition_hpp
// BEGIN GENERATED BODY unit.rust.transition.method
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    None,
    EntryGuard,
    Enter,
    Update,
    PreUpdate,
    PostUpdate,
    Exit,
    ExitGuard,
    React,
    PreReact,
    PostReact,
    PlanSucceeded,
    PlanFailed,
    Select,
    Rank,
    Utility,
}
// END GENERATED BODY unit.rust.transition.method

// unit_id: unit.rust.transition.request
// description: 定义过渡请求结构体。包含 transition_type: TransitionType 和 index: StateId 两个字段。transition_type 决定该请求是即时处理还是调度延迟；index 指定目标状态。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_transition_hpp
// BEGIN GENERATED BODY unit.rust.transition.request
/// Represents a transition request in the HFSM2 state machine.
///
/// A request encapsulates the type of transition and the target state index.
/// Immediate transitions (all types except [`TransitionType::Schedule`]) are processed
/// in the current update cycle, while scheduled transitions are deferred to a later cycle.
pub struct Request {
    /// The type of transition to perform.
    pub transition_type: TransitionType,
    /// The index of the target state.
    pub index: crate::StateId,
}

impl Request {
    /// Creates a new transition request.
    pub fn new(transition_type: TransitionType, index: crate::StateId) -> Self {
        Self {
            transition_type,
            index,
        }
    }
}

impl Clone for Request {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for Request {}
// END GENERATED BODY unit.rust.transition.request

// unit_id: unit.rust.transition.transition_base
// description: 定义基础过渡结构体，包含 origin, destination, transition_type, method 字段。代表无 payload 的过渡信息，对应原 C++ TransitionT<void> 特化，确保零开销。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_transition_hpp
// BEGIN GENERATED BODY unit.rust.transition.transition_base
pub struct TransitionBase {
    pub origin: crate::StateId,
    pub destination: crate::StateId,
    pub transition_type: TransitionType,
    pub method: Method,
}

impl TransitionBase {
    pub fn new(origin: crate::StateId, destination: crate::StateId, transition_type: TransitionType, method: Method) -> Self {
        Self { origin, destination, transition_type, method }
    }
}
// END GENERATED BODY unit.rust.transition.transition_base

// unit_id: unit.rust.transition.transition
// description: 定义完整过渡结构体，包含 origin, destination, transition_type, method 和可选的 payload 字段。payload 使用 Box<dyn Any> 实现类型擦除，允许携带任意用户数据。当 payload 为 None 时，行为与 TransitionBase 类似。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_transition_hpp
// BEGIN GENERATED BODY unit.rust.transition.transition
pub struct Transition {
    pub origin: crate::StateId,
    pub destination: crate::StateId,
    pub transition_type: TransitionType,
    pub method: Method,
    pub payload: Option<Box<dyn std::any::Any>>,
}

impl Transition {
    pub fn new(origin: crate::StateId, destination: crate::StateId, transition_type: TransitionType, method: Method) -> Self {
        Transition {
            origin,
            destination,
            transition_type,
            method,
            payload: None,
        }
    }

    pub fn with_payload(origin: crate::StateId, destination: crate::StateId, transition_type: TransitionType, method: Method, payload: Box<dyn std::any::Any>) -> Self {
        Transition {
            origin,
            destination,
            transition_type,
            method,
            payload: Some(payload),
        }
    }
}
// END GENERATED BODY unit.rust.transition.transition

// unit_id: unit.rust.transition.transition_sets
// description: 定义 TransitionSets 类型别名，基于 DynamicArray 存储 Transition 的动态数组，容量由 CAP 常量参数化。用于批量收集过渡记录。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_transition_hpp
// BEGIN GENERATED BODY unit.rust.transition.transition_sets
pub type TransitionSets<const CAP: usize> = crate::containers::DynamicArray<Transition, CAP>;
// END GENERATED BODY unit.rust.transition.transition_sets

// unit_id: unit.rust.transition.transition_targets
// description: 定义 TransitionTargets 类型别名，基于 StaticArray 存储每个状态对应的目标状态索引，容量由状态总数 STATE_COUNT 确定。用于建立状态到目标状态的映射。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_transition_hpp
// BEGIN GENERATED BODY unit.rust.transition.transition_targets
pub type TransitionTargets<const STATE_COUNT: usize> = crate::containers::StaticArray<crate::StateId, STATE_COUNT>;
// END GENERATED BODY unit.rust.transition.transition_targets
