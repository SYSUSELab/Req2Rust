// HFSM2 Rust Port - 状态 Trait 和区域类型
// 对应原 C++ 中的状态基类和区域类型系统

use crate::types::*;
use crate::control::*;
use crate::registry::Registry;
use std::any::Any;

// ---------------------------------------------------------------------------
// State trait — 所有状态必须实现
// ---------------------------------------------------------------------------

/// 状态 trait — 定义所有可重写的状态生命周期方法
/// 每个方法都有默认空实现，状态只需重写需要的方法
pub trait State: Any + 'static {
    /// 状态名（用于调试）
    fn name(&self) -> &'static str { "" }

    // ---- 进入 / 退出流程 ----

    /// 进入守卫 — 返回 false 阻止进入
    fn entry_guard(&mut self, _control: &mut GuardControl) -> bool { true }

    /// 进入状态时调用
    fn enter(&mut self, _control: &mut PlanControl) {}

    /// 重新进入（从同一区域的其他状态切换回来）时调用
    fn reenter(&mut self, _control: &mut PlanControl) {}

    /// 退出守卫 — 返回 false 阻止退出
    fn exit_guard(&mut self, _control: &mut GuardControl) -> bool { true }

    /// 退出状态时调用
    fn exit(&mut self, _control: &mut PlanControl) {}

    // ---- 更新流程 ----

    /// 预更新（在子状态更新之前）
    fn pre_update(&mut self, _control: &mut FullControl) {}

    /// 更新（主更新方法）
    fn update(&mut self, _control: &mut FullControl) {}

    /// 后更新（在子状态更新之后）
    fn post_update(&mut self, _control: &mut FullControl) {}

    // ---- 事件反应 ----

    /// 预反应（在子状态反应之前）
    fn pre_react(&mut self, _event: &dyn Any, _control: &mut EventControl) {}

    /// 反应到事件（主事件处理方法）
    fn react(&mut self, _event: &dyn Any, _control: &mut EventControl) {}

    /// 后反应（在子状态反应之后）
    fn post_react(&mut self, _event: &dyn Any, _control: &mut EventControl) {}

    // ---- 查询 ----

    /// 查询（只读事件处理）
    fn query(&self, _event: &dyn Any, _control: &ConstControl) {}

    // ---- 选择 ----

    /// 选择子状态（用于 Selectable 区域）— 返回子状态索引
    fn select(&self) -> Prong { 0 }

    // ---- 效用理论 ----

    /// 排名（用于 Utilitarian 区域）
    fn rank(&self, _control: &ConstControl) -> i8 { 0 }

    /// 效用值（用于 Utilitarian 区域）
    fn utility(&self, _control: &ConstControl) -> f32 { 1.0 }

    // ---- 计划 ----

    /// 计划成功回调
    fn plan_succeeded(&mut self, _control: &mut PlanControl) {}

    /// 计划失败回调
    fn plan_failed(&mut self, _control: &mut PlanControl) {}

    // ---- 活跃状态变化 ----

    /// 状态变为活跃时调用
    fn active(&mut self, _control: &mut PlanControl) {}

    // ---- 类型擦除 ----

    /// 获取 Any 引用
    fn as_any(&self) -> &dyn Any;
    /// 获取 Any 可变引用
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

// ---------------------------------------------------------------------------
// 宏：帮助实现 State trait
// ---------------------------------------------------------------------------

/// 为状态结构体实现 State trait 的宏
/// 使用方式: impl_state!(MyState);
#[macro_export]
macro_rules! impl_state {
    ($state:ty) => {
        impl $crate::state::State for $state {
            fn as_any(&self) -> &dyn ::std::any::Any { self }
            fn as_any_mut(&mut self) -> &mut dyn ::std::any::Any { self }
        }
    };
    ($state:ty, $name:expr) => {
        impl $crate::state::State for $state {
            fn name(&self) -> &'static str { $name }
            fn as_any(&self) -> &dyn ::std::any::Any { self }
            fn as_any_mut(&mut self) -> &mut dyn ::std::any::Any { self }
        }
    };
}

// ---------------------------------------------------------------------------
// 区域层级类型 — 编译期状态层级表示
// ---------------------------------------------------------------------------

/// Composite 区域 (带 head)
pub struct Composite<Head, SubStates>(std::marker::PhantomData<(Head, SubStates)>);

/// Composite 区域 (无 head)
pub struct CompositePeers<SubStates>(std::marker::PhantomData<SubStates>);

/// Resumable 区域 (带 head)
pub struct Resumable<Head, SubStates>(std::marker::PhantomData<(Head, SubStates)>);

/// Resumable 区域 (无 head)
pub struct ResumablePeers<SubStates>(std::marker::PhantomData<SubStates>);

/// Selectable 区域 (带 head)
pub struct Selectable<Head, SubStates>(std::marker::PhantomData<(Head, SubStates)>);

/// Selectable 区域 (无 head)
pub struct SelectablePeers<SubStates>(std::marker::PhantomData<SubStates>);

/// Orthogonal 区域 (带 head)
pub struct Orthogonal<Head, SubStates>(std::marker::PhantomData<(Head, SubStates)>);

/// Orthogonal 区域 (无 head)
pub struct OrthogonalPeers<SubStates>(std::marker::PhantomData<SubStates>);

// ---------------------------------------------------------------------------
// 根区域包装类型
// ---------------------------------------------------------------------------

/// Root 区域 (带 head)
pub struct Root<Head, SubStates>(std::marker::PhantomData<(Head, SubStates)>);

/// PeerRoot 区域 (无 head)
pub struct PeerRoot<SubStates>(std::marker::PhantomData<SubStates>);

// ---------------------------------------------------------------------------
// 状态层级构建器 — 用于在构建时注册状态层级
// ---------------------------------------------------------------------------

/// 状态层级构建器 — 分析区域/状态类型并填充注册表
pub struct HierarchyBuilder {
    registry: Registry,
    state_instances: Vec<Box<dyn State>>,
    current_parent: StateID,
    current_depth: Short,
    current_region: RegionID,
}

impl HierarchyBuilder {
    pub fn new() -> Self {
        let mut registry = Registry::new();
        // 注册根状态
        let root = registry.register_state(
            "root",
            INVALID_STATE_ID,
            true,
            Strategy::Composite,
            0,
            0,
            0,
        );
        debug_assert_eq!(root, ROOT_ID);

        HierarchyBuilder {
            registry,
            state_instances: Vec::new(),
            current_parent: ROOT_ID,
            current_depth: 0,
            current_region: 0,
        }
    }

    /// 添加一个非区域状态
    pub fn add_state(
        &mut self,
        state: Box<dyn State>,
        child_index: Short,
    ) -> StateID {
        let name = state.name();
        let parent = self.current_parent;
        let depth = self.current_depth + 1;
        let region_id = self.current_region;

        let id = self.registry.register_state(
            name,
            parent,
            false,
            Strategy::Composite,
            depth,
            region_id,
            child_index,
        );
        self.state_instances.push(state);
        id
    }

    /// 添加一个区域（复合区域等）
    pub fn add_region(
        &mut self,
        region_state: Box<dyn State>,
        strategy: Strategy,
        child_index: Short,
    ) -> StateID {
        let name = region_state.name();
        let parent = self.current_parent;
        let depth = self.current_depth + 1;

        let region_id = self.registry.register_state(
            name,
            parent,
            true,
            strategy,
            depth,
            self.registry.region_count() as RegionID,
            child_index,
        );

        self.state_instances.push(region_state);
        region_id
    }

    /// 进入一个区域（设置当前父状态为该区域）
    pub fn enter_region(&mut self, region_id: StateID) {
        self.current_parent = region_id;
        self.current_depth = self.registry.depth(region_id) + 1;
        // 不改变 current_region 因为子状态属于同一个区域
    }

    /// 离开一个区域（恢复父状态为区域的父状态）
    pub fn exit_region(&mut self, region_id: StateID) {
        self.current_parent = self.registry.parent(region_id);
        self.current_depth = self.registry.depth(self.current_parent);
    }

    /// 构建完成，返回 Registry 和状态实例
    pub fn build(self) -> (Registry, Vec<Box<dyn State>>) {
        (self.registry, self.state_instances)
    }

    /// 获取注册表引用
    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    /// 获取注册表可变引用
    pub fn registry_mut(&mut self) -> &mut Registry {
        &mut self.registry
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::FullControl;

    struct TestState {
        updated: bool,
    }

    impl State for TestState {
        fn name(&self) -> &'static str { "TestState" }
        fn update(&mut self, _control: &mut FullControl) {
            self.updated = true;
        }
        fn as_any(&self) -> &dyn Any { self }
        fn as_any_mut(&mut self) -> &mut dyn Any { self }
    }

    #[test]
    fn test_state_trait() {
        let state = TestState { updated: false };
        assert!(!state.updated);
        // 不能直接测试 update，需要 control 对象
        let _ = state.name();
    }

    #[test]
    fn test_hierarchy_builder() {
        let mut builder = HierarchyBuilder::new();
        let id = builder.add_state(
            Box::new(TestState { updated: false }),
            0,
        );
        assert_eq!(id, 1); // 0 is root

        let (registry, instances) = builder.build();
        assert_eq!(registry.state_count(), 2); // root + TestState
        assert_eq!(instances.len(), 1);
    }
}
