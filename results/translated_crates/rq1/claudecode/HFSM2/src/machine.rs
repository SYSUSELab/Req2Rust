// HFSM2 Rust Port - Root FSM 和 Machine 公共 API
// 对应原 C++ R_ 和 InstanceT
// 这是用户使用的主接口

use crate::types::*;
use crate::state::*;
use crate::core::*;
use crate::plan::*;
use std::any::Any;

// ---------------------------------------------------------------------------
// Machine — FSM 主结构体
// ---------------------------------------------------------------------------

/// 层级有限状态机主结构体
/// 对应原 C++ 的 Machine::Instance / InstanceT
pub struct Machine<Ctx = EmptyContext> {
    /// 核心运行时引擎
    core: Core,
    /// 上下文
    context: Ctx,
    /// 状态数量
    state_count: usize,
    /// 区域数量
    region_count: usize,
}

impl Machine<EmptyContext> {
    /// 创建无上下文的 FSM 实例
    pub fn new(builder: HierarchyBuilder) -> Self {
        let (registry, instances) = builder.build();
        let state_count = registry.state_count();
        let region_count = registry.region_count();
        let mut core = Core::new(registry, instances);
        core.initial_enter();

        Machine {
            core,
            context: EmptyContext,
            state_count,
            region_count,
        }
    }
}

impl<Ctx> Machine<Ctx> {
    /// 创建带上下文的 FSM 实例
    pub fn with_context(builder: HierarchyBuilder, context: Ctx) -> Self {
        let (registry, instances) = builder.build();
        let state_count = registry.state_count();
        let region_count = registry.region_count();
        let mut core = Core::new(registry, instances);
        core.initial_enter();

        Machine {
            core,
            context,
            state_count,
            region_count,
        }
    }

    /// 获取上下文引用
    pub fn context(&self) -> &Ctx {
        &self.context
    }

    /// 获取上下文可变引用
    pub fn context_mut(&mut self) -> &mut Ctx {
        &mut self.context
    }

    // ---- 主循环 ----

    /// 执行 update 循环
    /// 递归调用活跃状态的 preUpdate/update/postUpdate
    pub fn update(&mut self) {
        self.core.update();
    }

    /// 对事件作出反应
    /// 递归调用活跃状态的 preReact/react/postReact
    pub fn react<E: 'static>(&mut self, event: &E) {
        self.core.react(event as &dyn Any);
    }

    /// 执行 query 循环（只读）
    /// 递归调用活跃状态的 query
    pub fn query<E: 'static>(&self, event: &E) {
        self.core.query(event as &dyn Any);
    }

    // ---- 状态访问 ----

    /// 获取可变的 State 引用（通过类型向下转型）
    pub fn access_mut<T: State>(&mut self, state_id: StateID) -> Option<&mut T> {
        if state_id == ROOT_ID || state_id >= self.state_count as StateID {
            return None;
        }
        let instance_idx = (state_id - 1) as usize;
        self.core.state_instances
            .get_mut(instance_idx)
            .and_then(|s| s.as_any_mut().downcast_mut::<T>())
    }

    /// 获取只读的 State 引用
    pub fn access<T: State>(&self, state_id: StateID) -> Option<&T> {
        if state_id == ROOT_ID || state_id >= self.state_count as StateID {
            return None;
        }
        let instance_idx = (state_id - 1) as usize;
        self.core.state_instances
            .get(instance_idx)
            .and_then(|s| s.as_any().downcast_ref::<T>())
    }

    // ---- 状态查询 ----

    /// 检查状态是否活跃
    pub fn is_active(&self, state_id: StateID) -> bool {
        self.core.registry.is_active(state_id)
    }

    /// 检查状态是否可恢复
    pub fn is_resumable(&self, state_id: StateID) -> bool {
        self.core.registry.is_resumable(state_id)
    }

    /// 获取区域的活跃子状态
    pub fn active_sub_state(&self, state_id: StateID) -> Prong {
        self.core.registry.active_sub_state(state_id)
    }

    /// 获取状态数量
    pub fn state_count(&self) -> usize {
        self.state_count
    }

    /// 获取区域数量
    pub fn region_count(&self) -> usize {
        self.region_count
    }

    // ---- 转换 ----

    /// 转换到目标状态
    pub fn change_to(&mut self, state_id: StateID) {
        self.core.perform_transition(state_id, TransitionType::Change);
    }

    /// 重新开始目标区域
    pub fn restart(&mut self, state_id: StateID) {
        self.core.perform_transition(state_id, TransitionType::Restart);
    }

    /// 恢复目标区域
    pub fn resume(&mut self, state_id: StateID) {
        self.core.perform_transition(state_id, TransitionType::Resume);
    }

    /// 调度状态
    pub fn schedule(&mut self, state_id: StateID) {
        self.core.perform_transition(state_id, TransitionType::Schedule);
    }

    // ---- 计划 ----

    /// 获取计划句柄
    #[cfg(feature = "plans")]
    pub fn plan(&self, region_id: RegionID) -> CPlan<'_> {
        CPlan::new(&self.core.registry, &self.core.plan_data, region_id)
    }

    /// 获取可变计划句柄
    #[cfg(feature = "plans")]
    pub fn plan_mut(&mut self, region_id: RegionID) -> Plan<'_> {
        Plan::new(&self.core.registry, &mut self.core.plan_data, region_id)
    }

    /// 标记计划任务成功
    #[cfg(feature = "plans")]
    pub fn succeed(&mut self, state_id: StateID) {
        self.core.plan_data.succeed(state_id, &self.core.registry);
    }

    /// 标记计划任务失败
    #[cfg(feature = "plans")]
    pub fn fail(&mut self, state_id: StateID) {
        self.core.plan_data.fail(state_id, &self.core.registry);
    }

    // ---- 生命周期 ----

    /// 销毁 FSM（退出所有状态）
    pub fn destroy(&mut self) {
        self.core.final_exit();
    }
}

impl<Ctx> Drop for Machine<Ctx> {
    fn drop(&mut self) {
        self.core.final_exit();
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::{FullControl, PlanControl};

    #[derive(Debug)]
    struct IdleState {
        entered: bool,
    }

    impl IdleState {
        fn new() -> Self { IdleState { entered: false } }
    }

    impl State for IdleState {
        fn name(&self) -> &'static str { "Idle" }
        fn enter(&mut self, _ctrl: &mut PlanControl) {
            self.entered = true;
        }
        fn as_any(&self) -> &dyn Any { self }
        fn as_any_mut(&mut self) -> &mut dyn Any { self }
    }

    #[derive(Debug)]
    struct RunningState {
        updated: bool,
    }

    impl RunningState {
        fn new() -> Self { RunningState { updated: false } }
    }

    impl State for RunningState {
        fn name(&self) -> &'static str { "Running" }
        fn update(&mut self, _ctrl: &mut FullControl) {
            self.updated = true;
        }
        fn as_any(&self) -> &dyn Any { self }
        fn as_any_mut(&mut self) -> &mut dyn Any { self }
    }

    #[test]
    fn test_machine_create_and_update() {
        let mut builder = HierarchyBuilder::new();

        // 创建复合区域 (Idle)
        let idle_region = builder.add_region(
            Box::new(IdleState::new()),
            Strategy::Composite,
            0,
        );
        builder.enter_region(idle_region);
        let _idle_child = builder.add_state(
            Box::new(RunningState::new()),
            0,
        );
        builder.exit_region(idle_region);

        let mut machine = Machine::new(builder);
        assert_eq!(machine.state_count(), 3); // root + idle_region + running

        // root 和 idle_region 应该是活跃的
        assert!(machine.is_active(ROOT_ID));

        // 更新
        machine.update();

        // 清理
        machine.destroy();
    }

    #[test]
    fn test_machine_with_context() {
        struct MyContext {
            value: i32,
        }

        let mut builder = HierarchyBuilder::new();
        let _idle = builder.add_state(
            Box::new(RunningState::new()),
            0,
        );

        let ctx = MyContext { value: 42 };
        let machine = Machine::with_context(builder, ctx);
        assert_eq!(machine.context().value, 42);
    }
}
