pub use crate::*;

// 提供调试结构报告和活动历史功能，收集状态名称、构建树状前缀表示，并跟踪每状态连续活跃/非活跃周期。

use crate::StateId;


// unit_id: unit.rust.structure.report.structure_entry
// description: 定义用于结构报告的状态条目，包含静态名称和当前活跃标志。名称由外部通过名称提取函数获得，通常为简单类名；is_active 标记状态是否处于活动状态。
// BEGIN GENERATED BODY unit.rust.structure.report.structure_entry
#[derive(Debug, Clone)]
pub struct StructureEntry {
    pub name: &'static str,
    pub is_active: bool,
}

impl StructureEntry {
    pub fn new(name: &'static str, is_active: bool) -> Self {
        Self { name, is_active }
    }
}
// END GENERATED BODY unit.rust.structure.report.structure_entry

/// 固定尺寸结构数组，每个插槽为 Option<StructureEntry>。
/// 若位置未分配则为 None。通过 STATE_COUNT 限制容量。
pub struct Structure<const STATE_COUNT: usize> {
    entries: [Option<StructureEntry>; STATE_COUNT],
}

impl<const STATE_COUNT: usize> Structure<STATE_COUNT> {
    pub fn new() -> Self {
        Self {
            entries: std::array::from_fn(|_| None),
        }
    }

    /// 在指定索引设置条目（若索引有效且未超出容量）
    pub fn set_entry(&mut self, index: usize, entry: StructureEntry) {
        if index < STATE_COUNT {
            self.entries[index] = Some(entry);
        }
    }

    pub fn get_entry(&self, index: usize) -> Option<&StructureEntry> {
        if index < STATE_COUNT {
            self.entries[index].as_ref()
        } else {
            None
        }
    }
}

// unit_id: unit.rust.structure.report.activity_history
// description: 定义活动历史记录数组，为每个状态分配一个 i8 值。正值表示连续活跃周期数，负值表示连续非活跃周期数，0 表示尚未开始计数。
// BEGIN GENERATED BODY unit.rust.structure.report.activity_history
pub struct ActivityHistory {
    pub history: [i8; crate::STATE_COUNT],
}

impl ActivityHistory {
    pub fn new() -> Self {
        Self {
            history: [0; crate::STATE_COUNT],
        }
    }
}

impl Default for ActivityHistory {
    fn default() -> Self {
        Self::new()
    }
}
// END GENERATED BODY unit.rust.structure.report.activity_history

// unit_id: unit.rust.structure.report.activity_history_impl
// description: 实现活动历史的更新方法，根据传入的活跃状态数组，使用饱和算术更新每个状态的历史值。确保值在 -128 到 127 之间不溢出，正确反映连续活跃/非活跃的周期计数。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_structure_report_hpp
// BEGIN GENERATED BODY unit.rust.structure.report.activity_history_impl
impl ActivityHistory {
    pub fn update_activity(&mut self, is_active: &[bool]) {
        assert_eq!(is_active.len(), crate::STATE_COUNT);
        for (i, &active) in is_active.iter().enumerate() {
            if active {
                if self.history[i] < 0 {
                    self.history[i] = 1;
                } else {
                    self.history[i] = self.history[i].saturating_add(1);
                }
            } else {
                if self.history[i] > 0 {
                    self.history[i] = -1;
                } else {
                    self.history[i] = self.history[i].saturating_sub(1);
                }
            }
        }
    }
}
// END GENERATED BODY unit.rust.structure.report.activity_history_impl

// unit_id: unit.rust.structure.report.state_name
// description: 从泛型类型 T 提取其简单类型名称（去除 crate 和模块路径前缀）。若提取结果为空，返回 "unknown" 作为安全降级，不 panic。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_features_structure_report_hpp
// BEGIN GENERATED BODY unit.rust.structure.report.state_name
pub fn state_name<T>() -> &'static str {
    let full = std::any::type_name::<T>();
    match full.rfind("::") {
        Some(pos) => {
            let simple = &full[pos + 2..];
            if simple.is_empty() { "unknown" } else { simple }
        }
        None => {
            if full.is_empty() { "unknown" } else { full }
        }
    }
}
// END GENERATED BODY unit.rust.structure.report.state_name

/// 构建状态树的文本报告（辅助函数，保持原有功能）
pub fn build_tree_report(
    state_names: &[&'static str],
    parent_indices: &[StateId],
) -> String {
    let mut report = String::new();
    for (i, name) in state_names.iter().enumerate() {
        let indent = if i == 0 { "" } else { "  " };
        report.push_str(&format!("{}{}: {}\n", indent, i, name));
    }
    report
}
