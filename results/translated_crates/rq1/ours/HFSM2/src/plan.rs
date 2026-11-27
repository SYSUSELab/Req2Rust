pub use crate::*;

// 实现计划系统：TaskStatus/TaskResult、TaskBase/Task 结构体、TaskList 链表、PlanData 管理任务状态位和任务追加/清除。

use crate::StateId;
use crate::Short;
use crate::Long;
use crate::containers::DynamicArray;
use crate::containers::BitFlatSet;
use crate::transition::TransitionType;
use crate::transition::Request;


// unit_id: unit.rust.plan.error
// description: 定义计划操作错误类型，包括容量超限和无效状态。
// BEGIN GENERATED BODY unit.rust.plan.error
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanError {
    CapacityExceeded,
    InvalidState,
}
// END GENERATED BODY unit.rust.plan.error

// unit_id: unit.rust.plan.status
// description: 定义任务结果枚举 TaskResult 和任务状态结构体 TaskStatus。实现合并操作（取较大的结果和 OR 外部过渡标志）。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_task_status_hpp
// BEGIN GENERATED BODY unit.rust.plan.status
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskResult {
    None = 0,
    Success = 1,
    Failure = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskStatus {
    pub result: TaskResult,
    pub outer_transition: bool,
}

impl TaskStatus {
    pub fn new() -> Self {
        TaskStatus {
            result: TaskResult::None,
            outer_transition: false,
        }
    }

    pub fn merge(&self, other: &TaskStatus) -> TaskStatus {
        let result = if (other.result as i32) > (self.result as i32) {
            other.result
        } else {
            self.result
        };
        let outer_transition = self.outer_transition || other.outer_transition;
        TaskStatus { result, outer_transition }
    }
}

impl std::ops::BitOr for TaskStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.merge(&rhs)
    }
}

impl std::ops::BitOrAssign for TaskStatus {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.merge(&rhs);
    }
}
// END GENERATED BODY unit.rust.plan.status

// unit_id: unit.rust.plan.task
// description: 定义基础任务 TaskBase 和带 payload 的泛型 Task。实现 cyclic 方法检测自循环。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_plans_task_hpp
// BEGIN GENERATED BODY unit.rust.plan.task
pub struct TaskBase {
    pub origin: crate::StateId,
    pub destination: crate::StateId,
    pub transition_type: crate::transition::TransitionType,
}

impl Default for TaskBase {
    fn default() -> Self {
        TaskBase {
            origin: crate::INVALID_STATE_ID,
            destination: crate::INVALID_STATE_ID,
            transition_type: crate::transition::TransitionType::Change,
        }
    }
}

impl TaskBase {
    pub fn cyclic(&self) -> bool {
        self.origin == self.destination
    }
}

pub struct Task<P = ()> {
    pub base: TaskBase,
    pub payload: P,
}

impl<P> Task<P> {
    pub fn new(base: TaskBase, payload: P) -> Self {
        Task { base, payload }
    }

    pub fn cyclic(&self) -> bool {
        self.base.cyclic()
    }
}
// END GENERATED BODY unit.rust.plan.task

// unit_id: unit.rust.plan.task_list
// description: 基于 DynamicArray 实现的固定容量双向链表，管理计划任务节点，支持按区域追加、移除及正向迭代。每个区域维护独立的头尾指针，全局容量限制。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_plans_task_list_hpp
// BEGIN GENERATED BODY unit.rust.plan.task_list
struct TaskNode {
    prev: Short,
    next: Short,
    task: TaskBase,
    region: Short,
}

impl Default for TaskNode {
    fn default() -> Self {
        TaskNode {
            prev: crate::INVALID_SHORT,
            next: crate::INVALID_SHORT,
            task: TaskBase::default(),
            region: 0,
        }
    }
}

pub struct TaskList<const TASK_CAP: usize, const REGION_COUNT: usize> {
    slots: DynamicArray<TaskNode, TASK_CAP>,
    free: BitFlatSet<TASK_CAP>,
    region_heads: [Short; REGION_COUNT],
    region_tails: [Short; REGION_COUNT],
}

/// 提供区域任务索引收集和任务读取。
impl<const TASK_CAP: usize, const REGION_COUNT: usize> TaskList<TASK_CAP, REGION_COUNT> {
    /// 收集指定区域所有任务的槽位索引，按插入顺序。
    pub fn region_task_indices(&self, region_id: usize) -> Vec<usize> {
        let mut indices = Vec::new();
        let mut current = self.region_heads[region_id];
        while current != crate::INVALID_SHORT {
            indices.push(current as usize);
            current = self.slots.get(current as usize).expect("valid node").next;
        }
        indices
    }

    /// 获取指定槽位的任务引用。
    pub fn get_task(&self, idx: usize) -> &TaskBase {
        &self.slots.get(idx).expect("valid index").task
    }
}

pub struct RegionIter<'a, const TASK_CAP: usize, const REGION_COUNT: usize> {
    slots: &'a DynamicArray<TaskNode, TASK_CAP>,
    current: Short,
}

impl<const TASK_CAP: usize, const REGION_COUNT: usize> TaskList<TASK_CAP, REGION_COUNT> {
    pub fn new() -> Self {
        let mut list = TaskList {
            slots: DynamicArray::new(),
            free: BitFlatSet::new(),
            region_heads: [crate::INVALID_SHORT; REGION_COUNT],
            region_tails: [crate::INVALID_SHORT; REGION_COUNT],
        };
        for i in 0..TASK_CAP {
            list.slots.emplace(TaskNode::default());
            list.free.set(i as Short);
        }
        list
    }

    fn find_free_slot(&mut self) -> Option<usize> {
        for i in 0..TASK_CAP {
            if self.free.get(i as Short) {
                self.free.clear(i as Short);
                return Some(i);
            }
        }
        None
    }

    /// 将任务追加到指定区域的链表中。返回新节点的索引。
    pub fn emplace(
        &mut self,
        region_id: usize,
        origin: StateId,
        dest: StateId,
        tt: TransitionType,
    ) -> Result<usize, PlanError> {
        debug_assert!(region_id < REGION_COUNT, "region_id {} out of bounds", region_id);
        let idx = self.find_free_slot().ok_or(PlanError::CapacityExceeded)?;
        let node = TaskNode {
            prev: self.region_tails[region_id],
            next: crate::INVALID_SHORT,
            task: TaskBase {
                origin,
                destination: dest,
                transition_type: tt,
            },
            region: region_id as Short,
        };
        *self.slots.get_mut(idx).expect("valid index") = node;

        if self.region_tails[region_id] != crate::INVALID_SHORT {
            self.slots
                .get_mut(self.region_tails[region_id] as usize)
                .expect("valid index")
                .next = idx as Short;
        } else {
            self.region_heads[region_id] = idx as Short;
        }
        self.region_tails[region_id] = idx as Short;
        Ok(idx)
    }

    /// 按槽位索引移除任务。根据节点内的 region 字段更新对应区域的头尾。
    pub fn remove(&mut self, idx: usize) {
        debug_assert!(idx < TASK_CAP);
        let node = self.slots.get(idx).expect("valid index");
        let region = node.region as usize;
        let prev = node.prev;
        let next = node.next;
        if prev != crate::INVALID_SHORT {
            self.slots.get_mut(prev as usize).expect("valid index").next = next;
        } else {
            self.region_heads[region] = next;
        }
        if next != crate::INVALID_SHORT {
            self.slots.get_mut(next as usize).expect("valid index").prev = prev;
        } else {
            self.region_tails[region] = prev;
        }
        *self.slots.get_mut(idx).expect("valid index") = TaskNode::default();
        self.free.set(idx as Short);
    }

    /// 获取指定区域的任务正序迭代器。
    pub fn iter_region(&self, region_id: usize) -> RegionIter<'_, TASK_CAP, REGION_COUNT> {
        debug_assert!(region_id < REGION_COUNT, "region_id {} out of bounds", region_id);
        RegionIter {
            slots: &self.slots,
            current: self.region_heads[region_id],
        }
    }
}

impl<'a, const TASK_CAP: usize, const REGION_COUNT: usize> Iterator for RegionIter<'a, TASK_CAP, REGION_COUNT> {
    type Item = &'a TaskBase;
    fn next(&mut self) -> Option<Self::Item> {
        let idx = self.current;
        if idx == crate::INVALID_SHORT {
            None
        } else {
            let node = self.slots.get(idx as usize).expect("valid index");
            let task = &node.task;
            self.current = node.next;
            Some(task)
        }
    }
}
// END GENERATED BODY unit.rust.plan.task_list

// unit_id: unit.rust.plan.plan_data
// description: 计划数据容器，管理每个状态的成功/失败位以及区域专属任务链表和 plan_exists 位掩码。提供 clear_task_status 清除特定位，append_task 按区域追加任务，clear_statuses 重置所有状态。
// calls: unit.rust.plan.task_list
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_plans_plan_data_hpp, requirements://HFSM2/files/development_hfsm2_detail_plans_plan_0_hpp
// BEGIN GENERATED BODY unit.rust.plan.plan_data
pub struct PlanData<const TASK_CAP: usize, const STATE_COUNT: usize, const REGION_COUNT: usize> {
    tasks_successes: crate::containers::BitFlatSet<STATE_COUNT>,
    tasks_failures: crate::containers::BitFlatSet<STATE_COUNT>,
    pub(crate) task_list: TaskList<TASK_CAP, REGION_COUNT>,
    plan_exists: crate::containers::BitFlatSet<REGION_COUNT>,
}

impl<const TASK_CAP: usize, const STATE_COUNT: usize, const REGION_COUNT: usize>
    PlanData<TASK_CAP, STATE_COUNT, REGION_COUNT>
{
    pub fn new() -> Self {
        PlanData {
            tasks_successes: crate::containers::BitFlatSet::new(),
            tasks_failures: crate::containers::BitFlatSet::new(),
            task_list: TaskList::new(),
            plan_exists: crate::containers::BitFlatSet::new(),
        }
    }

    pub fn clear_task_status(&mut self, state: crate::StateId) {
        if state == crate::INVALID_STATE_ID {
            return;
        }
        self.tasks_successes.clear(state as Short);
        self.tasks_failures.clear(state as Short);
    }

    pub fn set_success(&mut self, state: crate::StateId) {
        self.tasks_successes.set(state as Short);
    }

    pub fn set_failure(&mut self, state: crate::StateId) {
        self.tasks_failures.set(state as Short);
    }

    pub fn is_task_success(&self, state: crate::StateId) -> bool {
        self.tasks_successes.get(state as Short)
    }

    pub fn is_task_failure(&self, state: crate::StateId) -> bool {
        self.tasks_failures.get(state as Short)
    }

    /// 向指定区域追加一个计划任务。成功时设置该区域的计划存在标志。
    /// 若全局任务链表已满则返回 CapacityExceeded 错误。
    pub fn append_task(
        &mut self,
        region_id: usize,
        origin: crate::StateId,
        destination: crate::StateId,
        transition_type: crate::transition::TransitionType,
    ) -> Result<(), PlanError> {
        self.task_list
            .emplace(region_id, origin, destination, transition_type)
            .map(|_| {
                if region_id < REGION_COUNT {
                    self.plan_exists.set(region_id as Short);
                }
            })
    }

    /// 清除所有任务状态位和计划存在标记（通常在 update/react 之后调用）。
    pub fn clear_statuses(&mut self) {
        self.tasks_successes.clear_all();
        self.tasks_failures.clear_all();
        self.plan_exists.clear_all();
    }
}
// END GENERATED BODY unit.rust.plan.plan_data