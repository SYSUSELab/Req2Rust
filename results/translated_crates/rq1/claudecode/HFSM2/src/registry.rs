// HFSM2 Rust Port - 状态注册表
// 对应原 C++ RegistryT
// 维护所有状态的层级关系、活跃状态追踪、可恢复状态追踪

use crate::types::*;

// ---------------------------------------------------------------------------
// StateInfo — 单个状态的信息
// ---------------------------------------------------------------------------

/// 单个状态的编译期/运行期信息
#[derive(Debug, Clone)]
pub struct StateInfo {
    /// 状态名（用于调试）
    pub name: &'static str,
    /// 父状态 ID
    pub parent: StateID,
    /// 是否是区域头（复合/正交区域的入口状态）
    pub is_region_head: bool,
    /// 区域策略（仅对区域头有意义）
    pub strategy: Strategy,
    /// 深度
    pub depth: Short,
    /// 所属区域 ID（对区域头，指向自己）
    pub region_id: RegionID,
    /// 在父区域中的子状态索引
    pub child_index: Short,
}

impl StateInfo {
    pub fn new(
        name: &'static str,
        parent: StateID,
        is_region_head: bool,
        strategy: Strategy,
        depth: Short,
        region_id: RegionID,
        child_index: Short,
    ) -> Self {
        StateInfo {
            name,
            parent,
            is_region_head,
            strategy,
            depth,
            region_id,
            child_index,
        }
    }
}

// ---------------------------------------------------------------------------
// Registry — 状态注册表
// ---------------------------------------------------------------------------

/// 状态注册表 — 维护所有状态的层级关系和活跃状态
#[derive(Debug, Clone)]
pub struct Registry {
    /// 所有状态的信息
    state_infos: Vec<StateInfo>,
    /// 每个状态是否活跃
    active_states: Vec<bool>,
    /// 每个状态是否可恢复（曾经活跃过，可用于 resume）
    resumable_states: Vec<bool>,
    /// 每个区域当前活跃的子状态索引
    active_sub_states: Vec<Prong>,
    /// 每个区域之前活跃的子状态索引（用于 resume）
    previous_sub_states: Vec<Prong>,
    /// 状态数量
    state_count: usize,
    /// 区域数量
    region_count: usize,
    /// 替换限制
    substitution_limit: Short,
}

impl Registry {
    /// 创建新的注册表
    pub fn new() -> Self {
        Registry {
            state_infos: Vec::new(),
            active_states: Vec::new(),
            resumable_states: Vec::new(),
            active_sub_states: Vec::new(),
            previous_sub_states: Vec::new(),
            state_count: 0,
            region_count: 0,
            substitution_limit: 4,
        }
    }

    /// 注册一个状态
    pub fn register_state(
        &mut self,
        name: &'static str,
        parent: StateID,
        is_region_head: bool,
        strategy: Strategy,
        depth: Short,
        region_id: RegionID,
        child_index: Short,
    ) -> StateID {
        let id = self.state_infos.len() as StateID;
        self.state_infos.push(StateInfo::new(
            name,
            parent,
            is_region_head,
            strategy,
            depth,
            region_id,
            child_index,
        ));
        self.active_states.push(false);
        self.resumable_states.push(false);
        self.state_count += 1;

        if is_region_head {
            self.active_sub_states.push(INVALID_PRONG);
            self.previous_sub_states.push(INVALID_PRONG);
            self.region_count += 1;
        }

        id
    }

    /// 获取状态数量
    pub fn state_count(&self) -> usize {
        self.state_count
    }

    /// 获取区域数量
    pub fn region_count(&self) -> usize {
        self.region_count
    }

    /// 获取状态信息
    pub fn state_info(&self, state_id: StateID) -> Option<&StateInfo> {
        self.state_infos.get(state_id as usize)
    }

    /// 获取父状态 ID
    pub fn parent(&self, state_id: StateID) -> StateID {
        self.state_infos
            .get(state_id as usize)
            .map(|s| s.parent)
            .unwrap_or(INVALID_STATE_ID)
    }

    /// 获取状态的区域 ID
    pub fn region_id(&self, state_id: StateID) -> RegionID {
        self.state_infos
            .get(state_id as usize)
            .map(|s| s.region_id)
            .unwrap_or(INVALID_REGION_ID)
    }

    /// 获取状态的深度
    pub fn depth(&self, state_id: StateID) -> Short {
        self.state_infos
            .get(state_id as usize)
            .map(|s| s.depth)
            .unwrap_or(0)
    }

    /// 检查状态是否是区域头
    pub fn is_region_head(&self, state_id: StateID) -> bool {
        self.state_infos
            .get(state_id as usize)
            .map(|s| s.is_region_head)
            .unwrap_or(false)
    }

    /// 获取区域策略
    pub fn strategy(&self, state_id: StateID) -> Option<Strategy> {
        self.state_infos
            .get(state_id as usize)
            .filter(|s| s.is_region_head)
            .map(|s| s.strategy)
    }

    // ---- 活跃状态操作 ----

    /// 激活一个状态
    pub fn activate(&mut self, state_id: StateID) {
        if let Some(active) = self.active_states.get_mut(state_id as usize) {
            *active = true;
        }
        // 激活状态在父区域中的位置
        let parent = self.parent(state_id);
        if parent != INVALID_STATE_ID {
            let child_index = self.child_index(state_id);
            if let Some(region_id) = self.region_id_of_state(parent) {
                if let Some(prong) = self.active_sub_states.get_mut(region_id as usize) {
                    *prong = child_index;
                }
                if let Some(prev) = self.previous_sub_states.get_mut(region_id as usize) {
                    *prev = child_index;
                }
            }
        }
    }

    /// 停用一个状态
    pub fn deactivate(&mut self, state_id: StateID) {
        if let Some(active) = self.active_states.get_mut(state_id as usize) {
            *active = false;
        }
        // 标记为可恢复
        if let Some(resumable) = self.resumable_states.get_mut(state_id as usize) {
            *resumable = true;
        }
    }

    /// 清除可恢复标记
    pub fn clear_resumable(&mut self, state_id: StateID) {
        if let Some(resumable) = self.resumable_states.get_mut(state_id as usize) {
            *resumable = false;
        }
    }

    /// 清除所有可恢复标记（在 restart 转换时调用）
    pub fn clear_all_resumable(&mut self, from_state: StateID) {
        for id in 0..self.state_count {
            let state_id = id as StateID;
            if self.is_descendant_or_self(state_id, from_state) {
                self.clear_resumable(state_id);
            }
        }
    }

    /// 检查状态是否活跃
    pub fn is_active(&self, state_id: StateID) -> bool {
        self.active_states
            .get(state_id as usize)
            .copied()
            .unwrap_or(false)
    }

    /// 检查状态是否可恢复
    pub fn is_resumable(&self, state_id: StateID) -> bool {
        self.resumable_states
            .get(state_id as usize)
            .copied()
            .unwrap_or(false)
    }

    /// 获取区域的活跃子状态
    pub fn active_sub_state(&self, state_id: StateID) -> Prong {
        self.region_id_of_state(state_id)
            .and_then(|rid| self.active_sub_states.get(rid as usize).copied())
            .unwrap_or(INVALID_PRONG)
    }

    /// 获取区域之前活跃的子状态
    pub fn previous_sub_state(&self, state_id: StateID) -> Prong {
        self.region_id_of_state(state_id)
            .and_then(|rid| self.previous_sub_states.get(rid as usize).copied())
            .unwrap_or(INVALID_PRONG)
    }

    /// 设置区域的活跃子状态
    pub fn set_active_sub_state(&mut self, state_id: StateID, prong: Prong) {
        if let Some(rid) = self.region_id_of_state(state_id) {
            if let Some(p) = self.active_sub_states.get_mut(rid as usize) {
                *p = prong;
            }
        }
    }

    /// 获取替换限制
    pub fn substitution_limit(&self) -> Short {
        self.substitution_limit
    }

    /// 设置替换限制
    pub fn set_substitution_limit(&mut self, limit: Short) {
        self.substitution_limit = limit;
    }

    // ---- 辅助函数 ----

    /// 获取状态的子状态索引
    fn child_index(&self, state_id: StateID) -> Short {
        self.state_infos
            .get(state_id as usize)
            .map(|s| s.child_index)
            .unwrap_or(INVALID_SHORT)
    }

    /// 获取状态所属的区域 ID（通过查找最近的区域头祖先）
    fn region_id_of_state(&self, state_id: StateID) -> Option<RegionID> {
        let info = self.state_infos.get(state_id as usize)?;
        if info.is_region_head {
            // 需要找到该状态在 active_sub_states 中的索引
            // 简化：通过累加区域头来找到索引
            let mut rid: RegionID = 0;
            for (i, info) in self.state_infos.iter().enumerate() {
                if info.is_region_head {
                    if i == state_id as usize {
                        return Some(rid);
                    }
                    rid += 1;
                }
            }
            None
        } else {
            // 递归查找父状态
            self.region_id_of_state(info.parent)
        }
    }

    /// 检查 state_id 是否是 ancestor_id 的后代（含自身）
    fn is_descendant_or_self(&self, state_id: StateID, ancestor_id: StateID) -> bool {
        if state_id == ancestor_id {
            return true;
        }
        let mut current = state_id;
        loop {
            let parent = self.parent(current);
            if parent == INVALID_STATE_ID {
                return false;
            }
            if parent == ancestor_id {
                return true;
            }
            current = parent;
        }
    }

    /// 计算两个状态的 LCA (Least Common Ancestor)
    pub fn lca(&self, a: StateID, b: StateID) -> StateID {
        // 将 a 的所有祖先收集到集合中
        let mut ancestors = Vec::new();
        let mut current = a;
        loop {
            ancestors.push(current);
            let parent = self.parent(current);
            if parent == INVALID_STATE_ID || parent == current {
                break;
            }
            current = parent;
        }

        // 从 b 向上查找，第一个在 ancestors 中的就是 LCA
        current = b;
        loop {
            if ancestors.contains(&current) {
                return current;
            }
            let parent = self.parent(current);
            if parent == INVALID_STATE_ID || parent == current {
                break;
            }
            current = parent;
        }

        ROOT_ID
    }

    /// 获取状态的子状态（直接子状态）
    pub fn children(&self, parent_id: StateID) -> Vec<StateID> {
        self.state_infos
            .iter()
            .enumerate()
            .filter(|(_, info)| info.parent == parent_id)
            .map(|(i, _)| i as StateID)
            .collect()
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_and_activate() {
        let mut registry = Registry::new();

        // 根状态 (ROOT)
        let root = registry.register_state("root", INVALID_STATE_ID, true, Strategy::Composite, 0, 0, 0);
        assert_eq!(root, ROOT_ID);

        // 子状态
        let child = registry.register_state("child", root, false, Strategy::Composite, 1, 0, 0);

        assert_eq!(registry.state_count(), 2);
        assert_eq!(registry.parent(child), root);

        registry.activate(root);
        assert!(registry.is_active(root));

        registry.activate(child);
        assert!(registry.is_active(child));
    }

    #[test]
    fn test_lca() {
        let mut registry = Registry::new();
        let root = registry.register_state("root", INVALID_STATE_ID, true, Strategy::Composite, 0, 0, 0);
        let a = registry.register_state("a", root, false, Strategy::Composite, 1, 0, 0);
        let b = registry.register_state("b", root, false, Strategy::Composite, 1, 0, 1);

        assert_eq!(registry.lca(a, b), root);
        assert_eq!(registry.lca(a, a), a);
    }
}
