// HFSM2 Rust Port - 控制类型
// 对应原 C++ ControlT, FullControlT, GuardControlT, EventControlT 等
// 这些类型在状态方法调用时传递给状态，提供转换 API

use crate::types::*;
use crate::registry::*;
use crate::plan::*;

// ---------------------------------------------------------------------------
// TransitionSet — 转换请求集合
// ---------------------------------------------------------------------------

/// 单个转换请求条目
#[derive(Debug, Clone)]
pub struct TransitionEntry {
    /// 目标状态 ID
    pub destination: StateID,
    /// 转换类型
    pub trans_type: TransitionType,
}

/// 转换请求集合
#[derive(Debug, Clone, Default)]
pub struct TransitionSet {
    entries: Vec<TransitionEntry>,
}

impl TransitionSet {
    pub fn new() -> Self {
        TransitionSet { entries: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn add(&mut self, destination: StateID, trans_type: TransitionType) {
        self.entries.push(TransitionEntry { destination, trans_type });
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn entries(&self) -> &[TransitionEntry] {
        &self.entries
    }
}

/// 多个转换请求集合（每个区域一个）
#[derive(Debug, Clone, Default)]
pub struct TransitionSets {
    pub(crate) sets: Vec<TransitionSet>,
}

impl TransitionSets {
    pub fn new(count: usize) -> Self {
        TransitionSets {
            sets: (0..count).map(|_| TransitionSet::new()).collect(),
        }
    }

    pub fn get(&self, index: usize) -> Option<&TransitionSet> {
        self.sets.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut TransitionSet> {
        self.sets.get_mut(index)
    }

    pub fn clear(&mut self) {
        for set in &mut self.sets {
            set.clear();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.sets.iter().all(|s| s.is_empty())
    }

    pub fn len(&self) -> usize {
        self.sets.len()
    }
}

// ---------------------------------------------------------------------------
// Control — 基础控制类型（无转换能力）
// ---------------------------------------------------------------------------

/// 基础控制类型 — 为所有控制类型提供只读信息
pub struct ControlBase<'a> {
    /// 状态注册表引用
    pub(crate) registry: &'a Registry,
    /// 原始状态 ID
    pub(crate) origin_id: StateID,
    /// 转换请求集合引用
    pub(crate) requests: &'a mut TransitionSets,
    /// 计划数据引用
    #[cfg(feature = "plans")]
    pub(crate) plan_data: &'a mut PlanData,
    /// 计划数据引用（只读）
    #[cfg(not(feature = "plans"))]
    pub(crate) _no_plan: (),
    /// 替换深度计数器
    #[allow(dead_code)]
    pub(crate) substitution_depth: u8,
}

impl<'a> ControlBase<'a> {
    /// 获取当前状态的 ID
    pub fn origin_id(&self) -> StateID {
        self.origin_id
    }

    /// 检查某个状态是否活跃
    pub fn is_active(&self, state_id: StateID) -> bool {
        self.registry.is_active(state_id)
    }

    /// 检查某个状态是否可恢复
    pub fn is_resumable(&self, state_id: StateID) -> bool {
        self.registry.is_resumable(state_id)
    }

    /// 获取区域的当前活跃子状态
    pub fn active_sub_state(&self, state_id: StateID) -> Prong {
        self.registry.active_sub_state(state_id)
    }

    /// 状态替换限制
    pub fn substitution_limit(&self) -> Short {
        self.registry.substitution_limit()
    }
}

// ---------------------------------------------------------------------------
// ConstControl — 只读控制 (用于 query)
// ---------------------------------------------------------------------------

/// 只读控制 — 只能查询，不能发起转换
pub struct ConstControl<'a> {
    registry: &'a Registry,
    origin_id: StateID,
}

impl<'a> ConstControl<'a> {
    pub(crate) fn new(
        registry: &'a Registry,
        origin_id: StateID,
    ) -> Self {
        ConstControl { registry, origin_id }
    }

    pub fn origin_id(&self) -> StateID { self.origin_id }
    pub fn is_active(&self, state_id: StateID) -> bool { self.registry.is_active(state_id) }
    pub fn is_resumable(&self, state_id: StateID) -> bool { self.registry.is_resumable(state_id) }
    pub fn active_sub_state(&self, state_id: StateID) -> Prong { self.registry.active_sub_state(state_id) }
}

// ---------------------------------------------------------------------------
// GuardControl — 守卫控制 (用于 entryGuard/exitGuard)
// ---------------------------------------------------------------------------

/// 守卫控制 — 只能发起 schedule 转换
pub struct GuardControl<'a> {
    base: ControlBase<'a>,
}

impl<'a> GuardControl<'a> {
    pub(crate) fn new(
        registry: &'a Registry,
        origin_id: StateID,
        requests: &'a mut TransitionSets,
        #[cfg(feature = "plans")] plan_data: &'a mut PlanData,
        substitution_depth: u8,
    ) -> Self {
        GuardControl {
            base: ControlBase {
                registry,
                origin_id,
                requests,
                #[cfg(feature = "plans")]
                plan_data,
                #[cfg(not(feature = "plans"))]
                _no_plan: (),
                substitution_depth,
            },
        }
    }

    pub fn origin_id(&self) -> StateID { self.base.origin_id() }
    pub fn is_active(&self, state_id: StateID) -> bool { self.base.is_active(state_id) }
    pub fn is_resumable(&self, state_id: StateID) -> bool { self.base.is_resumable(state_id) }
    pub fn active_sub_state(&self, state_id: StateID) -> Prong { self.base.active_sub_state(state_id) }

    /// 调度某状态（父区域激活时激活该状态）
    pub fn schedule(&mut self, state_id: StateID) {
        // schedule 通过设置 resumable 标记来实现
        // 实际存储为请求
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Schedule));
    }
}

// ---------------------------------------------------------------------------
// EventControl — 事件反应控制 (用于 react)
// ---------------------------------------------------------------------------

/// 事件反应控制 — 可以发起所有转换
pub struct EventControl<'a> {
    base: ControlBase<'a>,
}

impl<'a> EventControl<'a> {
    pub(crate) fn new(
        registry: &'a Registry,
        origin_id: StateID,
        requests: &'a mut TransitionSets,
        #[cfg(feature = "plans")] plan_data: &'a mut PlanData,
        substitution_depth: u8,
    ) -> Self {
        EventControl {
            base: ControlBase {
                registry,
                origin_id,
                requests,
                #[cfg(feature = "plans")]
                plan_data,
                #[cfg(not(feature = "plans"))]
                _no_plan: (),
                substitution_depth,
            },
        }
    }

    pub fn origin_id(&self) -> StateID { self.base.origin_id() }
    pub fn is_active(&self, state_id: StateID) -> bool { self.base.is_active(state_id) }
    pub fn is_resumable(&self, state_id: StateID) -> bool { self.base.is_resumable(state_id) }
    pub fn active_sub_state(&self, state_id: StateID) -> Prong { self.base.active_sub_state(state_id) }
}

// ---------------------------------------------------------------------------
// PlanControl — 计划控制 (用于 planSucceeded/planFailed)
// ---------------------------------------------------------------------------

/// 计划控制 — 用于计划任务的状态回调
pub struct PlanControl<'a> {
    base: ControlBase<'a>,
}

impl<'a> PlanControl<'a> {
    pub(crate) fn new(
        registry: &'a Registry,
        origin_id: StateID,
        requests: &'a mut TransitionSets,
        #[cfg(feature = "plans")] plan_data: &'a mut PlanData,
        substitution_depth: u8,
    ) -> Self {
        PlanControl {
            base: ControlBase {
                registry,
                origin_id,
                requests,
                #[cfg(feature = "plans")]
                plan_data,
                #[cfg(not(feature = "plans"))]
                _no_plan: (),
                substitution_depth,
            },
        }
    }

    pub fn origin_id(&self) -> StateID { self.base.origin_id() }
    pub fn is_active(&self, state_id: StateID) -> bool { self.base.is_active(state_id) }
    pub fn is_resumable(&self, state_id: StateID) -> bool { self.base.is_resumable(state_id) }
    pub fn active_sub_state(&self, state_id: StateID) -> Prong { self.base.active_sub_state(state_id) }

    /// 标记计划任务成功
    #[cfg(feature = "plans")]
    pub fn succeed(&mut self, state_id: StateID) {
        self.base.plan_data.succeed(state_id, self.base.registry);
    }

    /// 标记计划任务失败
    #[cfg(feature = "plans")]
    pub fn fail(&mut self, state_id: StateID) {
        self.base.plan_data.fail(state_id, self.base.registry);
    }
}

// ---------------------------------------------------------------------------
// FullControl — 完全控制 (用于 update)
// ---------------------------------------------------------------------------

/// 完全控制 — 所有转换操作 + 计划操作
pub struct FullControl<'a> {
    pub(crate) base: ControlBase<'a>,
}

impl<'a> FullControl<'a> {
    pub(crate) fn new(
        registry: &'a Registry,
        origin_id: StateID,
        requests: &'a mut TransitionSets,
        #[cfg(feature = "plans")] plan_data: &'a mut PlanData,
        substitution_depth: u8,
    ) -> Self {
        FullControl {
            base: ControlBase {
                registry,
                origin_id,
                requests,
                #[cfg(feature = "plans")]
                plan_data,
                #[cfg(not(feature = "plans"))]
                _no_plan: (),
                substitution_depth,
            },
        }
    }

    pub fn origin_id(&self) -> StateID { self.base.origin_id() }
    pub fn is_active(&self, state_id: StateID) -> bool { self.base.is_active(state_id) }
    pub fn is_resumable(&self, state_id: StateID) -> bool { self.base.is_resumable(state_id) }
    pub fn active_sub_state(&self, state_id: StateID) -> Prong { self.base.active_sub_state(state_id) }

    /// 获取注册表引用（供内部使用）
    pub(crate) fn registry(&self) -> &Registry {
        self.base.registry
    }

    // ---- 转换操作 ----

    /// 转换到目标状态（根据区域类型自动选择方式）
    pub fn change_to(&mut self, state_id: StateID) {
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Change));
    }

    /// 重新开始目标区域（激活初始状态）
    pub fn restart(&mut self, state_id: StateID) {
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Restart));
    }

    /// 恢复到目标区域之前活跃的状态
    pub fn resume(&mut self, state_id: StateID) {
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Resume));
    }

    /// 由目标区域的 select() 方法选择子状态
    pub fn select(&mut self, state_id: StateID) {
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Select));
    }

    /// 由 utility/rank 选择子状态
    pub fn utilize(&mut self, state_id: StateID) {
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Utilize));
    }

    /// 加权随机选择子状态
    pub fn randomize(&mut self, state_id: StateID) {
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Randomize));
    }

    /// 调度某状态（父区域激活时激活）
    pub fn schedule(&mut self, state_id: StateID) {
        self.base.requests.get_mut(0).map(|s| s.add(state_id, TransitionType::Schedule));
    }

    // ---- 计划操作 ----

    /// 标记计划任务成功
    #[cfg(feature = "plans")]
    pub fn succeed(&mut self, state_id: StateID) {
        self.base.plan_data.succeed(state_id, self.base.registry);
    }

    /// 标记计划任务失败
    #[cfg(feature = "plans")]
    pub fn fail(&mut self, state_id: StateID) {
        self.base.plan_data.fail(state_id, self.base.registry);
    }

    /// 获取计划数据（计划功能）
    #[cfg(feature = "plans")]
    pub fn plan_data(&self) -> &PlanData {
        self.base.plan_data
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transition_set() {
        let mut set = TransitionSet::new();
        assert!(set.is_empty());
        set.add(1, TransitionType::Change);
        assert!(!set.is_empty());
        assert_eq!(set.len(), 1);
        set.clear();
        assert!(set.is_empty());
    }
}
