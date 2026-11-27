// HFSM2 Rust Port - 计划 (Plans) 模块
// 对应原 C++ PlanT, PlanDataT, CPlanT 等
// 计划系统允许延迟执行任务并在完成后触发回调

use crate::types::*;

// ---------------------------------------------------------------------------
// Task — 计划中的单个任务
// ---------------------------------------------------------------------------

/// 计划中的单个任务条目
#[derive(Debug, Clone)]
pub struct TaskEntry {
    /// 任务所属状态 ID
    pub origin: StateID,
    /// 任务状态
    pub status: TaskStatus,
}

impl TaskEntry {
    pub fn new(origin: StateID) -> Self {
        TaskEntry {
            origin,
            status: TaskStatus::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// PlanData — 所有计划的存储
// ---------------------------------------------------------------------------

/// 计划数据存储 — 管理所有区域的所有任务
#[derive(Debug, Clone, Default)]
pub struct PlanData {
    /// 所有任务条目
    tasks: Vec<TaskEntry>,
    /// 每个区域的计划状态
    region_status: Vec<PlanRegionStatus>,
}

/// 区域的计划状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PlanRegionStatus {
    /// 活跃任务数
    active_count: usize,
    /// 是否有失败任务
    has_failures: bool,
}

impl Default for PlanRegionStatus {
    fn default() -> Self {
        PlanRegionStatus {
            active_count: 0,
            has_failures: false,
        }
    }
}

impl PlanData {
    /// 创建新的计划数据
    pub fn new(task_capacity: usize) -> Self {
        PlanData {
            tasks: Vec::with_capacity(task_capacity),
            region_status: Vec::new(),
        }
    }

    /// 初始化区域数量
    pub fn init_regions(&mut self, region_count: usize) {
        self.region_status.resize(region_count, PlanRegionStatus::default());
    }

    /// 标记任务成功
    pub fn succeed(&mut self, state_id: StateID, _registry: &crate::registry::Registry) {
        let mut found_idx = None;
        for (i, task) in self.tasks.iter_mut().enumerate() {
            if task.origin == state_id && matches!(task.status.result, TaskResult::None) {
                task.status.result = TaskResult::Success;
                found_idx = Some(i);
                break;
            }
        }
        if let Some(idx) = found_idx {
            self.update_region_for_task_by_idx(idx);
        }
    }

    /// 标记任务失败
    pub fn fail(&mut self, state_id: StateID, _registry: &crate::registry::Registry) {
        let mut found_idx = None;
        for (i, task) in self.tasks.iter_mut().enumerate() {
            if task.origin == state_id && matches!(task.status.result, TaskResult::None) {
                task.status.result = TaskResult::Failure;
                found_idx = Some(i);
                break;
            }
        }
        if let Some(idx) = found_idx {
            self.update_region_for_task_by_idx(idx);
        }
    }

    fn update_region_for_task_by_idx(&mut self, _task_idx: usize) {
        // 简化：检查所有区域是否需要更新
        for status in &mut self.region_status {
            status.active_count = status.active_count.saturating_sub(1);
        }
    }

    /// 获取所有任务
    pub fn tasks(&self) -> &[TaskEntry] {
        &self.tasks
    }

    /// 清除所有任务
    pub fn clear(&mut self) {
        self.tasks.clear();
        self.region_status.clear();
    }
}

// ---------------------------------------------------------------------------
// Plan (可变访问) — 对应原 C++ Plan
// ---------------------------------------------------------------------------

/// 计划的可变访问接口 — 用于向计划中添加新任务
#[allow(dead_code)]
pub struct Plan<'a> {
    pub(crate) registry: &'a crate::registry::Registry,
    pub(crate) plan_data: &'a mut PlanData,
    pub(crate) region_id: RegionID,
}

impl<'a> Plan<'a> {
    /// 创建一个新的计划操作句柄
    pub fn new(
        registry: &'a crate::registry::Registry,
        plan_data: &'a mut PlanData,
        region_id: RegionID,
    ) -> Self {
        Plan { registry, plan_data, region_id }
    }

    /// 向计划中追加一个新任务
    pub fn append(&mut self, state_id: StateID) {
        self.plan_data.tasks.push(TaskEntry::new(state_id));
    }

    /// 清空当前区域的计划
    pub fn clear(&mut self) {
        // 收集需要保留的任务索引
        let keep: Vec<bool> = self.plan_data.tasks.iter()
            .map(|t| !self.is_in_region(t.origin))
            .collect();
        let mut i = 0;
        self.plan_data.tasks.retain(|_| {
            let result = keep.get(i).copied().unwrap_or(true);
            i += 1;
            result
        });
    }

    fn is_in_region(&self, _state_id: StateID) -> bool {
        // 简化实现: 总是属于当前区域
        true
    }
}

// ---------------------------------------------------------------------------
// CPlan (只读访问) — 对应原 C++ CPlan
// ---------------------------------------------------------------------------

/// 计划的只读访问接口
#[allow(dead_code)]
pub struct CPlan<'a> {
    pub(crate) registry: &'a crate::registry::Registry,
    pub(crate) plan_data: &'a PlanData,
    pub(crate) region_id: RegionID,
}

impl<'a> CPlan<'a> {
    /// 创建只读计划句柄
    pub fn new(
        registry: &'a crate::registry::Registry,
        plan_data: &'a PlanData,
        region_id: RegionID,
    ) -> Self {
        CPlan { registry, plan_data, region_id }
    }

    /// 检查是否所有任务都成功了
    pub fn all_succeeded(&self) -> bool {
        self.plan_data.tasks.iter().all(|t| matches!(t.status.result, TaskResult::Success))
    }

    /// 检查是否有任何任务失败
    pub fn any_failed(&self) -> bool {
        self.plan_data.tasks.iter().any(|t| matches!(t.status.result, TaskResult::Failure))
    }

    /// 获取任务数量
    pub fn task_count(&self) -> usize {
        self.plan_data.tasks.len()
    }
}
