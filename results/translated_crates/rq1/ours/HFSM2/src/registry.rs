pub use crate::*;

// 管理状态注册表：状态父子关系、活动/请求/恢复数组，提供 is_active、request_immediate、request_scheduled 等操作。

use crate::StateId;
use crate::Short;
use crate::Prong;
use crate::containers::StaticArray;
use crate::containers::BitFlatSet;
use crate::transition::TransitionType;
use crate::transition::Request;


// unit_id: unit.rust.registry.parent
// description: 定义状态父子关系记录，包含 fork_id: Long 和 prong: Prong 字段。
// BEGIN GENERATED BODY unit.rust.registry.parent
#[derive(Clone, Copy)]
pub struct Parent {
    pub fork_id: i32,
    pub prong: crate::Prong,
    pub parent_id: crate::StateId,
}

impl Default for Parent {
    fn default() -> Self {
        Self { fork_id: 0, prong: 0, parent_id: 0 }
    }
}
// END GENERATED BODY unit.rust.registry.parent

// unit_id: unit.rust.registry.state_parents
// description: 定义状态父子关系数组的类型别名，容量为 STATE_COUNT，元素类型为 Parent。
// BEGIN GENERATED BODY unit.rust.registry.state_parents
pub type StateParents<const STATE_COUNT: usize> = crate::containers::StaticArray<Parent, STATE_COUNT>;
// END GENERATED BODY unit.rust.registry.state_parents

// unit_id: unit.rust.registry.compo_forks
// description: 定义复合分叉数组的类型别名，容量为 COMPO_COUNT，元素类型为 Prong，用于记录每个复合分叉的当前活动子状态、请求目标或可恢复子状态。
// BEGIN GENERATED BODY unit.rust.registry.compo_forks
pub type CompoForks<const COMPO_COUNT: usize> = crate::containers::StaticArray<crate::Prong, COMPO_COUNT>;
// END GENERATED BODY unit.rust.registry.compo_forks

// unit_id: unit.rust.registry.registry_struct
// description: 定义状态注册表结构体，管理状态父子关系、当前活动/请求/恢复状态信息。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_root_registry_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_root_registry_2_hpp
// BEGIN GENERATED BODY unit.rust.registry.registry_struct
pub struct Registry<const STATE_COUNT: usize, const COMPO_COUNT: usize> {
    pub state_parents: crate::registry::StateParents<STATE_COUNT>,
    pub compo_active: crate::registry::CompoForks<COMPO_COUNT>,
    pub compo_requested: crate::registry::CompoForks<COMPO_COUNT>,
    pub ortho_active: crate::containers::BitFlatSet<STATE_COUNT>,
    pub ortho_requested: crate::containers::BitFlatSet<STATE_COUNT>,
    pub compo_resumable: crate::registry::CompoForks<COMPO_COUNT>,
    pub compo_remains: crate::containers::BitFlatSet<COMPO_COUNT>,
    pub ortho_fork_widths: Vec<u8>,
    pub ortho_fork_offsets: Vec<usize>,
}

impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Clone for Registry<STATE_COUNT, COMPO_COUNT> {
    fn clone(&self) -> Self {
        Self {
            state_parents: self.state_parents.clone(),
            compo_active: self.compo_active.clone(),
            compo_requested: self.compo_requested.clone(),
            ortho_active: self.ortho_active.clone(),
            ortho_requested: self.ortho_requested.clone(),
            compo_resumable: self.compo_resumable.clone(),
            compo_remains: self.compo_remains.clone(),
            ortho_fork_widths: self.ortho_fork_widths.clone(),
            ortho_fork_offsets: self.ortho_fork_offsets.clone(),
        }
    }
}
// END GENERATED BODY unit.rust.registry.registry_struct

// unit_id: unit.rust.registry.is_active
// description: 检查给定状态 ID 是否在当前层次结构中处于活动状态。对于根状态直接检查 compo_active[0]；否则沿父链向上查找第一个复合父节点，若其 prong 匹配则返回 true，否则返回 false；若未找到复合父节点，则回退到根活动性检查。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_root_registry_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_root_registry_2_hpp
// BEGIN GENERATED BODY unit.rust.registry.is_active
impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Registry<STATE_COUNT, COMPO_COUNT> {
    pub fn is_active(&self, state_id: StateId) -> bool {
        if state_id >= STATE_COUNT {
            debug_assert!(false, "state_id out of bounds");
            return false;
        }
        // 根状态活动性仅取决于 compo_active[0]
        if state_id == 0 {
            return self.compo_active[0] != crate::INVALID_PRONG;
        }
        let mut current_id = state_id;
        let mut safety = 0;
        loop {
            if safety >= STATE_COUNT {
                debug_assert!(false, "parent chain exceeded STATE_COUNT");
                return false;
            }
            safety += 1;
            let parent = &self.state_parents[current_id];
            let fork_id = parent.fork_id;
            if fork_id == 0 {
                // 到达根节点，检查根活动性
                return self.compo_active[0] != crate::INVALID_PRONG;
            } else if fork_id > 0 {
                let index = (fork_id - 1) as usize;
                if index >= COMPO_COUNT {
                    debug_assert!(false, "fork_id out of bounds for compo_active");
                    return false;
                }
                // 第一个复合父节点决定状态活动性
                return self.compo_active[index] == parent.prong;
            } else if fork_id < 0 {
                // 正交父节点，跳过，继续向上查找第一个复合父节点
                current_id = if parent.parent_id == 0 {
                    0
                } else {
                    self.state_parents[parent.parent_id].parent_id
                };
                continue;
            }
        }
    }
}
// END GENERATED BODY unit.rust.registry.is_active

// unit_id: unit.rust.registry.parent_of
// description: 返回指定 state_id 的父状态 ID；如果 fork_id == 0 表示根状态，则返回 None。
// BEGIN GENERATED BODY unit.rust.registry.parent_of
impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Registry<STATE_COUNT, COMPO_COUNT> {
    pub fn parent_of(&self, state_id: StateId) -> Option<StateId> {
        if state_id >= STATE_COUNT {
            return None;
        }
        let parent = &self.state_parents[state_id];
        if parent.fork_id == 0 {
            None
        } else {
            Some(parent.parent_id)
        }
    }
}
// END GENERATED BODY unit.rust.registry.parent_of

// unit_id: unit.rust.registry.request_immediate
// description: 记录一个即时过渡请求，完全复现C++的三循环逻辑：第一循环找到第一个复合节点并设置compo_requested/compo_remains，同时为之前的正交分支记录ortho_requested位；第二循环对更高层复合有条件更新compo_requested并对正交分支记录ortho位；第三循环无条件设置compo_remains并处理正交。ortho_requested采用fork‑relative索引。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_root_registry_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_root_registry_2_hpp
// BEGIN GENERATED BODY unit.rust.registry.request_immediate
impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Registry<STATE_COUNT, COMPO_COUNT> {
    // 每个正交分支最多允许的prong数，用于划分flat bitset中的位块
    // 将正交分支(fork_id<0)与局部prong转换为ortho_requested/ortho_active中的扁平位索引
    fn ortho_bit_index(&self, fork_id: i32, prong: crate::Prong) -> usize {
        debug_assert!(fork_id < 0, "ortho fork_id must be negative");
        let fork_idx = (-fork_id - 1) as usize;
        if fork_idx < self.ortho_fork_offsets.len() && (prong as usize) < self.ortho_fork_widths[fork_idx] as usize {
            self.ortho_fork_offsets[fork_idx] + prong as usize
        } else {
            debug_assert!(false, "invalid ortho fork index or prong out of width");
            // fallback (should not be reached after proper layout initialization)
            fork_idx * 16 + prong as usize
        }
    }

    pub fn request_immediate(&mut self, request: &Request) {
        let destination = request.index;
        hfsm2_assert!(destination > 0 && destination < STATE_COUNT);

        let mut current = destination;
        let mut first_composite = false;
        let mut safety = 0usize;
        let max_safety = STATE_COUNT * 3;

        // 第一循环：找到第一个复合并处理之前的正交
        loop {
            if safety >= max_safety {
                break;
            }
            safety += 1;
            if current == 0 {
                break;
            }
            let p = &self.state_parents[current];
            let fork_id = p.fork_id;
            if fork_id > 0 {
                // 找到第一个复合
                let compo_idx = (fork_id - 1) as usize;
                self.compo_requested[compo_idx] = p.prong;
                // 跳过复合头部，移动到分叉父节点
                let head_id = p.parent_id;
                current = if head_id == 0 {
                    0
                } else {
                    self.state_parents[head_id].parent_id
                };
                first_composite = true;
                break;
            } else if fork_id < 0 {
                // 正交分支，设置对应bit
                let bit_idx = self.ortho_bit_index(fork_id, p.prong);
                self.ortho_requested.set(bit_idx as crate::Short);
                // 移动到头部状态（复合），下一循环将对其进行处理
                current = p.parent_id;
            } else {
                // fork_id == 0 (root) 或其他非法情况
                break;
            }
        }

        // 第二循环：有条件更新上层复合，处理正交
        while first_composite && current != 0 {
            if safety >= max_safety {
                break;
            }
            safety += 1;
            let p = &self.state_parents[current];
            let fork_id = p.fork_id;
            if fork_id > 0 {
                let compo_idx = (fork_id - 1) as usize;
                self.compo_remains.set(compo_idx as crate::Short);
                let active_matches = self.compo_active[compo_idx] == p.prong;
                let requested = self.compo_requested[compo_idx];
                if !active_matches || (requested != p.prong && requested != crate::INVALID_PRONG) {
                    self.compo_requested[compo_idx] = p.prong;
                    // 跳过复合头部
                    let head_id = p.parent_id;
                    current = if head_id == 0 {
                        0
                    } else {
                        self.state_parents[head_id].parent_id
                    };
                } else {
                    // 条件失败，跳过复合头部后退出
                    let head_id = p.parent_id;
                    current = if head_id == 0 {
                        0
                    } else {
                        self.state_parents[head_id].parent_id
                    };
                    break;
                }
            } else if fork_id < 0 {
                let bit_idx = self.ortho_bit_index(fork_id, p.prong);
                self.ortho_requested.set(bit_idx as crate::Short);
                let head_id = p.parent_id;
                current = if head_id == 0 {
                    0
                } else {
                    self.state_parents[head_id].parent_id
                };
            } else {
                break;
            }
        }

        // 第三循环：无条件设置 compo_remains 并处理剩余正交
        while current != 0 {
            if safety >= max_safety {
                break;
            }
            safety += 1;
            let p = &self.state_parents[current];
            let fork_id = p.fork_id;
            if fork_id > 0 {
                let compo_idx = (fork_id - 1) as usize;
                self.compo_remains.set(compo_idx as crate::Short);
                let head_id = p.parent_id;
                current = if head_id == 0 {
                    0
                } else {
                    self.state_parents[head_id].parent_id
                };
            } else if fork_id < 0 {
                let bit_idx = self.ortho_bit_index(fork_id, p.prong);
                self.ortho_requested.set(bit_idx as crate::Short);
                let head_id = p.parent_id;
                current = if head_id == 0 {
                    0
                } else {
                    self.state_parents[head_id].parent_id
                };
            } else {
                break;
            }
        }
    }
}
// END GENERATED BODY unit.rust.registry.request_immediate

impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Default for Registry<STATE_COUNT, COMPO_COUNT> {
    fn default() -> Self {
        Self {
            state_parents: Default::default(),
            compo_active: Default::default(),
            compo_requested: Default::default(),
            ortho_active: Default::default(),
            ortho_requested: Default::default(),
            compo_resumable: Default::default(),
            compo_remains: Default::default(),
            ortho_fork_widths: Vec::new(),
            ortho_fork_offsets: Vec::new(),
        }
    }
}

impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Registry<STATE_COUNT, COMPO_COUNT> {
    pub fn compute_ortho_layout(&mut self) {
        let state_parents = &self.state_parents;
        let mut widths: Vec<u8> = Vec::new();
        let mut offsets: Vec<usize> = Vec::new();
        let max_fork = state_parents.iter()
            .filter_map(|p| if p.fork_id < 0 { Some((-p.fork_id - 1) as usize) } else { None })
            .max();
        let n_forks = max_fork.map(|m| m + 1).unwrap_or(0);
        widths.resize(n_forks, 0u8);
        for p in state_parents.iter() {
            if p.fork_id < 0 {
                let idx = (-p.fork_id - 1) as usize;
                let w = p.prong as u8 + 1;
                if w > widths[idx] { widths[idx] = w; }
            }
        }
        offsets.resize(n_forks, 0);
        let mut offset = 0usize;
        for i in 0..n_forks {
            offsets[i] = offset;
            offset += widths[i] as usize;
        }
        self.ortho_fork_widths = widths;
        self.ortho_fork_offsets = offsets;
    }
}

// unit_id: unit.rust.registry.request_scheduled
// description: 记录一个延迟（调度）恢复请求。仅检查给定 state_id 的直接父节点；若为复合父节点，则设置 compo_resumable[index] = parent.prong；否则无操作。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_root_registry_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_root_registry_2_hpp
// BEGIN GENERATED BODY unit.rust.registry.request_scheduled
impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Registry<STATE_COUNT, COMPO_COUNT> {
    pub fn request_scheduled(&mut self, state_id: StateId) {
        if state_id >= STATE_COUNT {
            debug_assert!(false, "request_scheduled: state_id {} out of bounds", state_id);
            return;
        }
        let parent = &self.state_parents[state_id];
        let fork_id = parent.fork_id;
        if fork_id > 0 {
            let index = (fork_id - 1) as usize;
            if index < COMPO_COUNT {
                self.compo_resumable[index] = parent.prong;
            }
        }
    }
}
// END GENERATED BODY unit.rust.registry.request_scheduled

// unit_id: unit.rust.registry.apply
// description: 应用之前记录的待决请求到活动数组，并清除 compo_remains 与 ortho_requested。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_root_registry_1_hpp, requirements://HFSM2/files/development_hfsm2_detail_root_registry_2_hpp
// BEGIN GENERATED BODY unit.rust.registry.apply
impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Registry<STATE_COUNT, COMPO_COUNT> {
    pub fn apply_pending(&mut self, state_id: StateId) {
        let mut current = state_id;

        while current < STATE_COUNT {
            let parent = &self.state_parents[current];
            let fork_id = parent.fork_id;
            if fork_id == 0 {
                break;
            }
            if fork_id > 0 {
                let idx = (fork_id - 1) as usize;
                if idx < COMPO_COUNT {
                    let requested = self.compo_requested[idx];
                    if requested != crate::INVALID_PRONG {
                        self.compo_active[idx] = requested;
                        self.compo_requested[idx] = crate::INVALID_PRONG;
                    }
                }
            }
            current = parent.parent_id;
        }

        // 应用所有正交请求（使用fork‑relative索引）
        for i in 0..STATE_COUNT {
            let idx = i as crate::Short;
            if self.ortho_requested.get(idx) {
                self.ortho_active.set(idx);
                self.ortho_requested.clear(idx);
            }
        }

        // 清理
        self.compo_remains.clear_all();
    }
}
// END GENERATED BODY unit.rust.registry.apply

// unit_id: unit.rust.registry.clear
// description: 重置所有注册表状态（活动、请求、恢复数组合位集）为初始值，用于机器复位。
// BEGIN GENERATED BODY unit.rust.registry.clear
impl<const STATE_COUNT: usize, const COMPO_COUNT: usize> Registry<STATE_COUNT, COMPO_COUNT> {
    pub fn activate_ortho_child(&mut self, fork_id: i32, prong: crate::Prong) {
        debug_assert!(fork_id < 0);
        let bit_idx = self.ortho_bit_index(fork_id, prong);
        self.ortho_active.set(bit_idx as crate::Short);
    }

    pub fn clear(&mut self) {
        for i in 0..COMPO_COUNT {
            self.compo_active[i] = crate::INVALID_PRONG;
            self.compo_requested[i] = crate::INVALID_PRONG;
            self.compo_resumable[i] = crate::INVALID_PRONG;
        }
        self.ortho_active.clear_all();
        self.ortho_requested.clear_all();
        self.compo_remains.clear_all();
    }
}
// END GENERATED BODY unit.rust.registry.clear
