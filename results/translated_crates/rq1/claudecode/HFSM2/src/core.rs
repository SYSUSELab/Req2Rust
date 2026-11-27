// HFSM2 Rust Port - 核心运行时引擎
// 对应原 C++ CoreT
// 处理 update/react/query 循环和转换执行

use crate::types::*;
use crate::control::*;
use crate::registry::*;
use crate::state::*;
use crate::plan::*;
use std::any::Any;

// ---------------------------------------------------------------------------
// Core — 运行时引擎
// ---------------------------------------------------------------------------

/// 核心运行时引擎
/// 管理注册表、状态实例、转换请求和执行逻辑
pub struct Core {
    /// 状态注册表
    pub(crate) registry: Registry,
    /// 所有状态实例
    pub(crate) state_instances: Vec<Box<dyn State>>,
    /// 转换请求集合
    pub(crate) requests: TransitionSets,
    /// 计划数据
    pub(crate) plan_data: PlanData,
}

impl Core {
    /// 创建新的 Core
    pub fn new(registry: Registry, state_instances: Vec<Box<dyn State>>) -> Self {
        let region_count = registry.region_count();
        let task_capacity = 16; // 默认任务容量
        let mut plan_data = PlanData::new(task_capacity);
        plan_data.init_regions(region_count);

        Core {
            requests: TransitionSets::new(region_count),
            registry,
            state_instances,
            plan_data,
        }
    }

    // ---- 初始化和清理 ----

    /// 初始化状态机（进入初始状态）
    pub fn initial_enter(&mut self) {
        // 激活根状态
        self.registry.activate(ROOT_ID);

        // 进入到第一个子区域（根的 composites / orthogonals）
        let children = self.registry.children(ROOT_ID);
        for child_id in children {
            let info = self.registry.state_info(child_id).cloned();
            if let Some(info) = info {
                if info.is_region_head {
                    self.enter_region(child_id, &info.strategy, TransitionType::Change);
                } else {
                    self.enter_state(child_id);
                }
            }
        }
    }

    /// 最终退出（退出所有活跃状态）
    pub fn final_exit(&mut self) {
        // 递归退出根的所有子状态
        let children = self.registry.children(ROOT_ID);
        for child_id in children {
            if self.registry.is_active(child_id) {
                self.exit_state(child_id);
            }
        }
        // 停用根
        self.registry.deactivate(ROOT_ID);
    }

    // ---- 主循环 ----

    /// 执行 update 循环
    pub fn update(&mut self) {
        // 1. PreUpdate — 自顶向下
        self.visit_active_states_top_down(|core, state_id| {
            core.call_full_control(state_id, |state, ctrl| {
                state.pre_update(ctrl);
            });
        });

        // 2. Update — 自底向上（默认）或自顶向下
        self.visit_active_states_bottom_up(|core, state_id| {
            core.call_full_control(state_id, |state, ctrl| {
                state.update(ctrl);
            });
        });

        // 3. PostUpdate — 自顶向下
        self.visit_active_states_top_down(|core, state_id| {
            core.call_full_control(state_id, |state, ctrl| {
                state.post_update(ctrl);
            });
        });

        // 4. 处理转换请求
        self.process_transitions();
    }

    /// 执行 react 循环
    pub fn react(&mut self, event: &dyn Any) {
        // 1. PreReact — 自顶向下
        self.visit_active_states_top_down(|core, state_id| {
            core.call_event_method(state_id, event, |state, evt, ctrl| {
                state.pre_react(evt, ctrl);
            });
        });

        // 2. React — 自底向上（默认）
        self.visit_active_states_bottom_up(|core, state_id| {
            core.call_event_method(state_id, event, |state, evt, ctrl| {
                state.react(evt, ctrl);
            });
        });

        // 3. PostReact — 自顶向下
        self.visit_active_states_top_down(|core, state_id| {
            core.call_event_method(state_id, event, |state, evt, ctrl| {
                state.post_react(evt, ctrl);
            });
        });

        // 4. 处理转换请求
        self.process_transitions();
    }

    /// 执行 query 循环（只读）
    pub fn query(&self, event: &dyn Any) {
        // Query — 自顶向下
        self.visit_active_states_top_down_readonly(|core, state_id| {
            let _ = core.call_readonly_method(state_id, |state, ctrl| {
                state.query(event, ctrl);
            });
        });
    }

    // ---- 转换处理 ----

    /// 处理所有待处理的转换请求
    fn process_transitions(&mut self) {
        if self.requests.is_empty() {
            return;
        }

        // 处理第一组请求（简化：只处理第一个有内容的请求集）
        for set_idx in 0..self.requests.sets.len() {
            let entries: Vec<TransitionEntry> = {
                if let Some(set) = self.requests.get(set_idx) {
                    set.entries().to_vec()
                } else {
                    continue;
                }
            };

            if entries.is_empty() {
                continue;
            }

            for entry in &entries {
                self.perform_transition(entry.destination, entry.trans_type);
            }
        }

        self.requests.clear();
    }

    /// 执行单个转换
    pub(crate) fn perform_transition(&mut self, destination: StateID, trans_type: TransitionType) {
        // 找到当前活跃状态作为源
        let source = self.find_active_leaf();

        match trans_type {
            TransitionType::Schedule => {
                // 标记目标为 scheduled / resumable
                self.registry.activate(destination);
                // 不执行真正的转换，只是标记
            }
            _ => {
                // 计算 LCA
                let lca = if let Some(src) = source {
                    self.registry.lca(src, destination)
                } else {
                    ROOT_ID
                };

                // 退出从 source 到 LCA 的路径
                if let Some(src) = source {
                    self.exit_path_to_lca(src, lca);
                }

                // 根据转换类型和区域类型进入
                match trans_type {
                    TransitionType::Change
                    | TransitionType::Restart
                    | TransitionType::Select
                    | TransitionType::Utilize
                    | TransitionType::Randomize => {
                        self.enter_path_from_lca(lca, destination, trans_type);
                    }
                    TransitionType::Resume => {
                        self.resume_path_from_lca(lca, destination);
                    }
                    _ => {
                        self.enter_path_from_lca(lca, destination, TransitionType::Change);
                    }
                }
            }
        }
    }

    /// 找到最深层的活跃状态
    fn find_active_leaf(&self) -> Option<StateID> {
        // 从根开始，跟随活跃子状态找到最深的叶子
        let mut current = ROOT_ID;
        loop {
            if !self.registry.is_active(current) {
                return if current == ROOT_ID { None } else { Some(current) };
            }
            let prong = self.registry.active_sub_state(current);
            if prong == INVALID_PRONG {
                return Some(current);
            }
            // 找到该 prong 对应的子状态
            if let Some(child) = self.find_child_by_prong(current, prong) {
                current = child;
            } else {
                return Some(current);
            }
        }
    }

    /// 根据 prong 查找子状态
    fn find_child_by_prong(&self, parent: StateID, prong: Prong) -> Option<StateID> {
        let children = self.registry.children(parent);
        children.into_iter().find(|&child| {
            if let Some(info) = self.registry.state_info(child) {
                info.child_index == prong
            } else {
                false
            }
        })
    }

    /// 退出从 source 到 LCA 的路径（不含 LCA）
    fn exit_path_to_lca(&mut self, source: StateID, lca: StateID) {
        let mut current = source;
        while current != lca && current != INVALID_STATE_ID {
            self.exit_state(current);
            current = self.registry.parent(current);
        }
    }

    /// 从 LCA 进入目标（含目标），使用指定的转换类型处理区域
    fn enter_path_from_lca(&mut self, lca: StateID, destination: StateID, trans_type: TransitionType) {
        // 构建从 LCA 到 destination 的路径
        let path = self.build_path(lca, destination);
        // 从 LCA 的子状态开始进入
        for &state_id in &path {
            if state_id != lca {
                let info = self.registry.state_info(state_id).cloned();
                if let Some(info) = info {
                    if info.is_region_head {
                        // 进入区域时，根据策略选择子状态
                        self.enter_region(state_id, &info.strategy, trans_type);
                    } else {
                        self.enter_state(state_id);
                    }
                }
            }
        }
    }

    /// 从 LCA 恢复目标路径
    fn resume_path_from_lca(&mut self, lca: StateID, destination: StateID) {
        let path = self.build_path(lca, destination);
        for &state_id in &path {
            if state_id != lca {
                let info = self.registry.state_info(state_id).cloned();
                if let Some(info) = info {
                    if info.is_region_head {
                        // 恢复时使用之前活跃的子状态
                        let prev_prong = self.registry.previous_sub_state(state_id);
                        self.enter_region_resume(state_id, prev_prong);
                    } else {
                        self.enter_state(state_id);
                    }
                }
            }
        }
    }

    /// 构建从 ancestor 到 descendant 的路径
    fn build_path(&self, ancestor: StateID, descendant: StateID) -> Vec<StateID> {
        let mut path = Vec::new();
        let mut current = descendant;
        while current != ancestor && current != INVALID_STATE_ID {
            path.push(current);
            current = self.registry.parent(current);
        }
        path.push(ancestor);
        path.reverse();
        path
    }

    // ---- 状态进入 / 退出 ----

    /// 进入一个状态（含守卫检查）
    fn enter_state(&mut self, state_id: StateID) {
        // entryGuard
        if !self.call_guard_method(state_id, |state, ctrl| state.entry_guard(ctrl)) {
            return;
        }

        // 标记活跃
        self.registry.activate(state_id);

        // enter
        self.call_plan_method(state_id, |state, ctrl| {
            state.enter(ctrl);
        });
    }

    /// 重新进入一个状态（resume / reenter 路径）
    fn reenter_state(&mut self, state_id: StateID) {
        self.registry.activate(state_id);
        self.call_plan_method(state_id, |state, ctrl| {
            state.reenter(ctrl);
        });
    }

    /// 退出一个状态（含守卫检查）
    fn exit_state(&mut self, state_id: StateID) {
        // exitGuard
        if !self.call_guard_method(state_id, |state, ctrl| state.exit_guard(ctrl)) {
            return;
        }

        // 递归退出子状态
        let children = self.registry.children(state_id);
        for child_id in children {
            if self.registry.is_active(child_id) {
                self.exit_state(child_id);
            }
        }

        // exit
        self.call_plan_method(state_id, |state, ctrl| {
            state.exit(ctrl);
        });

        // 标记非活跃
        self.registry.deactivate(state_id);
    }

    /// 进入一个区域
    fn enter_region(&mut self, region_id: StateID, strategy: &Strategy, trans_type: TransitionType) {
        // 进入区域本身
        self.enter_state(region_id);

        // 根据策略选择子状态
        let prong = match trans_type {
            TransitionType::Restart => 0,
            TransitionType::Resume => {
                self.registry.previous_sub_state(region_id)
            }
            TransitionType::Select => {
                self.call_readonly_method(region_id, |state, _ctrl| state.select())
                    .unwrap_or(0)
            }
            _ => {
                // Change: 根据区域策略决定
                match strategy {
                    Strategy::Composite => 0,
                    Strategy::Resumable => {
                        self.registry.previous_sub_state(region_id)
                    }
                    Strategy::Selectable => {
                        self.call_readonly_method(region_id, |state, _ctrl| state.select())
                            .unwrap_or(0)
                    }
                    _ => 0,
                }
            }
        };

        // 激活选中的子状态
        if let Some(child_id) = self.find_child_by_prong(region_id, prong) {
            self.registry.set_active_sub_state(region_id, prong);
            self.enter_state(child_id);
        } else {
            // 默认进入第一个子状态
            let children = self.registry.children(region_id);
            if let Some(&first_child) = children.first() {
                self.registry.set_active_sub_state(region_id, 0);
                self.enter_state(first_child);
            }
        }
    }

    /// 恢复进入一个区域（使用之前活跃的子状态）
    fn enter_region_resume(&mut self, region_id: StateID, prong: Prong) {
        self.enter_state(region_id);

        if prong != INVALID_PRONG {
            if let Some(child_id) = self.find_child_by_prong(region_id, prong) {
                self.registry.set_active_sub_state(region_id, prong);
                self.reenter_state(child_id);
                return;
            }
        }

        // fallback: 进入初始状态
        let children = self.registry.children(region_id);
        if let Some(&first_child) = children.first() {
            self.registry.set_active_sub_state(region_id, 0);
            self.enter_state(first_child);
        }
    }

    // ---- 状态方法调用辅助 ----

    /// 获取状态的可变引用
    #[allow(dead_code)]
    fn get_state_mut(&mut self, state_id: StateID) -> Option<&mut Box<dyn State>> {
        if state_id == ROOT_ID || state_id == INVALID_STATE_ID {
            return None;
        }
        let instance_idx = (state_id - 1) as usize;
        self.state_instances.get_mut(instance_idx)
    }

    /// 获取状态的只读引用
    #[allow(dead_code)]
    fn get_state(&self, state_id: StateID) -> Option<&Box<dyn State>> {
        if state_id == ROOT_ID || state_id == INVALID_STATE_ID {
            return None;
        }
        let instance_idx = (state_id - 1) as usize;
        self.state_instances.get(instance_idx)
    }

    /// 调用状态方法（FullControl: 用于 preUpdate/update/postUpdate）
    fn call_full_control<F>(&mut self, state_id: StateID, f: F)
    where
        F: FnOnce(&mut dyn State, &mut FullControl),
    {
        if state_id == ROOT_ID || state_id == INVALID_STATE_ID {
            return;
        }
        let instance_idx = (state_id - 1) as usize;
        if let Some(state) = self.state_instances.get_mut(instance_idx) {
            let mut control = FullControl::new(
                &self.registry,
                state_id,
                &mut self.requests,
                #[cfg(feature = "plans")]
                &mut self.plan_data,
                0,
            );
            f(state.as_mut(), &mut control);
        }
    }

    /// 调用状态方法（PlanControl: 用于 enter/exit/reeenter/active/planSucceeded/planFailed）
    fn call_plan_method<F>(&mut self, state_id: StateID, f: F)
    where
        F: FnOnce(&mut dyn State, &mut PlanControl),
    {
        if state_id == ROOT_ID || state_id == INVALID_STATE_ID {
            return;
        }
        let instance_idx = (state_id - 1) as usize;
        if let Some(state) = self.state_instances.get_mut(instance_idx) {
            let mut control = PlanControl::new(
                &self.registry,
                state_id,
                &mut self.requests,
                #[cfg(feature = "plans")]
                &mut self.plan_data,
                0,
            );
            f(state.as_mut(), &mut control);
        }
    }

    /// 调用事件方法（EventControl: 用于 preReact/react/postReact）
    fn call_event_method<F>(&mut self, state_id: StateID, event: &dyn Any, f: F)
    where
        F: FnOnce(&mut dyn State, &dyn Any, &mut EventControl),
    {
        if state_id == ROOT_ID || state_id == INVALID_STATE_ID {
            return;
        }
        let instance_idx = (state_id - 1) as usize;
        if let Some(state) = self.state_instances.get_mut(instance_idx) {
            let mut control = EventControl::new(
                &self.registry,
                state_id,
                &mut self.requests,
                #[cfg(feature = "plans")]
                &mut self.plan_data,
                0,
            );
            f(state.as_mut(), event, &mut control);
        }
    }

    /// 调用守卫方法（GuardControl: 用于 entryGuard/exitGuard），返回 bool
    fn call_guard_method<F>(&mut self, state_id: StateID, f: F) -> bool
    where
        F: FnOnce(&mut dyn State, &mut GuardControl) -> bool,
    {
        if state_id == ROOT_ID || state_id == INVALID_STATE_ID {
            return true;
        }
        let instance_idx = (state_id - 1) as usize;
        if let Some(state) = self.state_instances.get_mut(instance_idx) {
            let mut control = GuardControl::new(
                &self.registry,
                state_id,
                &mut self.requests,
                #[cfg(feature = "plans")]
                &mut self.plan_data,
                0,
            );
            f(state.as_mut(), &mut control)
        } else {
            true
        }
    }

    /// 调用只读方法并返回值（ConstControl: 用于 query/select/rank/utility）
    fn call_readonly_method<R, F>(&self, state_id: StateID, f: F) -> Option<R>
    where
        F: FnOnce(&dyn State, &ConstControl) -> R,
    {
        if state_id == ROOT_ID || state_id == INVALID_STATE_ID {
            return None;
        }
        let instance_idx = (state_id - 1) as usize;
        self.state_instances.get(instance_idx).map(|state| {
            let control = ConstControl::new(&self.registry, state_id);
            f(state.as_ref(), &control)
        })
    }

    // ---- 遍历活跃状态 ----

    /// 自顶向下遍历活跃状态
    fn visit_active_states_top_down<F>(&mut self, f: F)
    where
        F: Fn(&mut Self, StateID),
    {
        self.visit_active_states_top_down_impl(ROOT_ID, &f);
    }

    fn visit_active_states_top_down_impl<F>(&mut self, state_id: StateID, f: &F)
    where
        F: Fn(&mut Self, StateID),
    {
        if !self.registry.is_active(state_id) {
            return;
        }

        f(self, state_id);

        let children = self.registry.children(state_id);
        for child_id in children {
            self.visit_active_states_top_down_impl(child_id, f);
        }
    }

    /// 自底向上遍历活跃状态
    fn visit_active_states_bottom_up<F>(&mut self, f: F)
    where
        F: Fn(&mut Self, StateID),
    {
        self.visit_active_states_bottom_up_impl(ROOT_ID, &f);
    }

    fn visit_active_states_bottom_up_impl<F>(&mut self, state_id: StateID, f: &F)
    where
        F: Fn(&mut Self, StateID),
    {
        if !self.registry.is_active(state_id) {
            return;
        }

        let children = self.registry.children(state_id);
        for child_id in children {
            self.visit_active_states_bottom_up_impl(child_id, f);
        }

        f(self, state_id);
    }

    /// 自顶向下遍历活跃状态（只读）
    fn visit_active_states_top_down_readonly<F>(&self, f: F)
    where
        F: Fn(&Self, StateID),
    {
        self.visit_active_states_top_down_readonly_impl(ROOT_ID, &f);
    }

    fn visit_active_states_top_down_readonly_impl<F>(&self, state_id: StateID, f: &F)
    where
        F: Fn(&Self, StateID),
    {
        if !self.registry.is_active(state_id) {
            return;
        }

        f(self, state_id);

        let children = self.registry.children(state_id);
        for child_id in children {
            self.visit_active_states_top_down_readonly_impl(child_id, f);
        }
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::{FullControl, PlanControl};
    use crate::HierarchyBuilder;

    struct SimpleState {
        name: &'static str,
        entered: bool,
        updated: bool,
        exited: bool,
    }

    impl SimpleState {
        fn new(name: &'static str) -> Self {
            SimpleState { name, entered: false, updated: false, exited: false }
        }
    }

    impl State for SimpleState {
        fn name(&self) -> &'static str { self.name }
        fn enter(&mut self, _ctrl: &mut PlanControl) { self.entered = true; }
        fn update(&mut self, _ctrl: &mut FullControl) { self.updated = true; }
        fn exit(&mut self, _ctrl: &mut PlanControl) { self.exited = true; }
        fn as_any(&self) -> &dyn Any { self }
        fn as_any_mut(&mut self) -> &mut dyn Any { self }
    }

    #[test]
    fn test_core_initial_enter_and_update() {
        let mut builder = HierarchyBuilder::new();
        let state = builder.add_state(
            Box::new(SimpleState::new("test")),
            0,
        );

        let (registry, instances) = builder.build();
        let mut core = Core::new(registry, instances);

        // 初始进入
        core.initial_enter();
        assert!(core.registry.is_active(state));

        // Update 循环
        core.update();

        // 验证状态被更新
        let instance_idx = (state - 1) as usize;
        assert!(core.state_instances[instance_idx].as_any()
            .downcast_ref::<SimpleState>()
            .unwrap()
            .updated);

        // 退出
        core.final_exit();
        assert!(core.state_instances[instance_idx].as_any()
            .downcast_ref::<SimpleState>()
            .unwrap()
            .exited);
    }
}
