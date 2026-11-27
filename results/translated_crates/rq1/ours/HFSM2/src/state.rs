pub use crate::*;

// 定义 State trait 及其生命周期方法（entryGuard, enter, update, exit, exitGuard 等），并提供叶子状态的默认实现和守卫取消机制。

use crate::core::GuardControl;
use crate::core::FullControl;
use crate::core::EventControl;
use crate::StateId;
use std::any::Any;


// unit_id: unit.rust.state.trait_block
// description: 定义状态生命周期 trait，提供所有回调方法及默认空实现，并包含 wide 守卫方法用于深层组合。用户实现此 trait 以获得完整状态行为。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_structure_state_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_state_2_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_base_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_forward_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_ancestors_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_ancestors_2_hpp
// BEGIN GENERATED BODY unit.rust.state.trait_block
pub trait State: Any {
    fn entry_guard(&mut self, control: &mut crate::core::GuardControl) -> bool {
        true
    }

    fn enter(&mut self, control: &mut crate::core::FullControl) {
    }

    fn update(&mut self, control: &mut crate::core::FullControl) {
    }

    fn pre_update(&mut self, control: &mut crate::core::FullControl) {
    }

    fn post_update(&mut self, control: &mut crate::core::FullControl) {
    }

    fn exit(&mut self, control: &mut crate::core::FullControl) {
    }

    fn exit_guard(&mut self, control: &mut crate::core::GuardControl) -> bool {
        true
    }

    fn react(&mut self, control: &mut crate::core::EventControl) {
    }

    fn pre_react(&mut self, control: &mut crate::core::EventControl) {
    }

    fn post_react(&mut self, control: &mut crate::core::EventControl) {
    }

    fn wide_entry_guard(&mut self, control: &mut crate::core::GuardControl) -> bool {
        true
    }

    fn wide_exit_guard(&mut self, control: &mut crate::core::GuardControl) -> bool {
        true
    }

    // 效用理论支持：默认效用为 1.0，排名为 0.0。
    fn utility(&self) -> f64 { 1.0 }
    fn rank(&self) -> f64 { 0.0 }
}
// END GENERATED BODY unit.rust.state.trait_block

// unit_id: unit.rust.state.guards
// description: 实现深层入口/出口守卫组合逻辑，依次调用 wide 和 narrow guard，并根据 GuardControl 的取消标志决定是否允许进入/退出。覆盖 sem.doc.state_lifecycle 中 entry/exit guard 取消传播语义。
// BEGIN GENERATED BODY unit.rust.state.guards
pub mod guards {
    use crate::state::State;
    use crate::core::GuardControl;

    pub fn deep_entry_guard(state: &mut dyn State, control: &mut GuardControl) -> bool {
        let canceled_before = control.is_cancelled();
        state.wide_entry_guard(control);
        state.entry_guard(control);
        canceled_before || !control.is_cancelled()
    }

    pub fn deep_exit_guard(state: &mut dyn State, control: &mut crate::core::GuardControl) -> bool {
        let canceled_before = control.is_cancelled();
        state.wide_exit_guard(control);
        state.exit_guard(control);
        canceled_before || !control.is_cancelled()
    }
}
// END GENERATED BODY unit.rust.state.guards
