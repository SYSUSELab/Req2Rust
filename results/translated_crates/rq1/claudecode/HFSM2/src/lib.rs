// HFSM2 Rust Port - 主库文件
// 层级有限状态机 (Hierarchical Finite State Machine)
//
// 原始 C++ 版本: HFSM2 v2.12.1 by Andrew Gresyk
// Rust 移植版本
//
// 模块职责:
// - types: 基础类型定义 (StateID, RegionID, Prong, TransitionType 等)
// - config: 配置系统 (Config trait, 具体配置类型)
// - transition: 带负载转换
// - control: 控制类型 (FullControl, GuardControl, EventControl 等)
// - plan: 计划系统 (Plan, CPlan, PlanData)
// - registry: 状态注册表 (状态层级关系、活跃状态追踪)
// - state: 状态 trait 和区域类型
// - core: 核心运行时引擎 (update/react/query 循环, 转换处理)
// - machine: Root FSM 和 Machine 公共 API
//
// 使用示例:
// ```
// use hfsm2::*;
// use hfsm2::state::*;
//
// struct MyState { ... }
// impl_state!(MyState, "MyState");
// impl State for MyState { ... }
//
// let mut builder = HierarchyBuilder::new();
// let state_id = builder.add_state(Box::new(MyState::new()), 0);
// let mut fsm = Machine::new(builder);
// fsm.update();
// ```

pub mod types;
pub mod config;
pub mod transition;
pub mod control;
pub mod plan;
pub mod registry;
pub mod state;
pub mod core;
pub mod machine;

// 重新导出常用类型
pub use types::*;
pub use machine::Machine;
pub use state::HierarchyBuilder;
pub use state::State;
pub use control::{
    FullControl,
    GuardControl,
    EventControl,
    ConstControl,
    PlanControl,
    ControlBase,
};
pub use plan::{Plan, CPlan, PlanData, TaskEntry};
pub use registry::Registry;
pub use transition::{Transition, TransitionRequest};
