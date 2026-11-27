pub use crate::*;

// 实现复合（Composite）和正交（Orthogonal）区域的进入、退出策略，包括恢复（Resumable）、选择（Selectable）等子策略。

use crate::state::State;
use crate::registry::Registry;
use crate::core::FullControl;
use crate::StateId;


// unit_id: unit.rust.regions.composite_strategy
// description: 定义复合区域的子状态选择策略枚举。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_structure_composite_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_composite_sub_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_composite_sub_2_hpp
// BEGIN GENERATED BODY unit.rust.regions.composite_strategy
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompositeStrategy {
    Composite,
    Resumable,
    Selectable,
    Utilitarian,
    Random,
    Orthogonal,
}
// END GENERATED BODY unit.rust.regions.composite_strategy

// unit_id: unit.rust.regions.region_trait
// description: 定义区域 trait，所有复合和正交区域必须实现此 trait，提供统一的进入和退出接口。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_structure_composite_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_composite_sub_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_composite_sub_2_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_orthogonal_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_orthogonal_sub_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_orthogonal_sub_2_hpp
// BEGIN GENERATED BODY unit.rust.regions.region_trait
pub trait Region {
    fn deep_enter(&mut self, control: &mut crate::core::FullControl);
    fn deep_exit(&mut self, control: &mut crate::core::FullControl);
}
// END GENERATED BODY unit.rust.regions.region_trait

// unit_id: unit.rust.regions.composite
// description: 实现复合区域的进入和退出策略，根据 CompositeStrategy 选择激活的子状态并更新 Resumable 记忆。覆盖 Composite/Resumable/Selectable/Utilitarian/Random 子策略。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_structure_composite_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_composite_sub_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_composite_sub_2_hpp
// BEGIN GENERATED BODY unit.rust.regions.composite
pub fn composite_deep_enter(control: &mut crate::core::FullControl, strategy: CompositeStrategy) {
    let width = control.composite_width();
    if width == 0 {
        return;
    }

    let active_short = control.composite_active_prong();
    let active_valid = (active_short as usize) < width;

    let target = match strategy {
        CompositeStrategy::Composite => 0usize,
        CompositeStrategy::Resumable => {
            control.get_resumable_prong().map(|p| p as usize).unwrap_or(0)
        }
        CompositeStrategy::Selectable => {
            control.select_child().map(|p| p as usize).unwrap_or(0)
        }
        CompositeStrategy::Utilitarian => {
            let mut best_prong = 0usize;
            let mut best_utility = None;
            for prong in 0..width {
                let utility = control.evaluate_utility(prong as crate::Short);
                if best_utility.map_or(true, |u| utility > u) {
                    best_utility = Some(utility);
                    best_prong = prong;
                }
            }
            best_prong
        }
        CompositeStrategy::Random => {
            let random_value = control.random_f64();
            let mut target = (random_value * width as f64) as usize;
            if target >= width {
                target = 0;
            }
            target
        }
        CompositeStrategy::Orthogonal => {
            // Orthogonal enter is handled elsewhere; return 0 to satisfy pattern
            0
        }
    };

    debug_assert!(target < width);
    let target = if target >= width { 0 } else { target };

    if active_valid && (active_short as usize) != target {
        control.exit_child(active_short);
    }

    control.enter_child(target as crate::Short);
}

pub fn composite_deep_exit(control: &mut crate::core::FullControl, strategy: CompositeStrategy) {
    let width = control.composite_width();
    let active_short = control.composite_active_prong();
    if width == 0 || (active_short as usize) >= width {
        return;
    }

    if let CompositeStrategy::Resumable = strategy {
        control.set_resumable_prong(active_short);
    }

    control.exit_child(active_short);
}
// END GENERATED BODY unit.rust.regions.composite

// unit_id: unit.rust.regions.orthogonal
// description: 实现正交区域的进入和退出策略，进入时清除请求位并激活所有子状态和头部，退出时停用所有子状态和头部。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_structure_orthogonal_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_orthogonal_sub_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_structure_orthogonal_sub_2_hpp
// BEGIN GENERATED BODY unit.rust.regions.orthogonal
pub fn orthogonal_deep_enter(control: &mut FullControl) {
    // Clear any pending orthogonal requests to ensure full activation of all sub-states
    control.clear_ortho_requested();

    let head_id = control.orthogonal_head_id();
    let sub_state_ids: Vec<StateId> = control.orthogonal_sub_state_ids().to_vec();

    // Enter the head state if it is not void
    if head_id != crate::INVALID_STATE_ID {
        control.enter_state(head_id);
    }

    // Enter all sub-states in declaration order
    for child_id in sub_state_ids {
        control.enter_state(child_id);
    }
}

pub fn orthogonal_deep_exit(control: &mut FullControl) {
    let head_id = control.orthogonal_head_id();
    let sub_state_ids: Vec<StateId> = control.orthogonal_sub_state_ids().to_vec();

    // Exit all sub-states in reverse order (post-order)
    for &child_id in sub_state_ids.iter().rev() {
        control.exit_state(child_id);
    }

    // Exit the head state if it is not void
    if head_id != crate::INVALID_STATE_ID {
        control.exit_state(head_id);
    }
}
// END GENERATED BODY unit.rust.regions.orthogonal
