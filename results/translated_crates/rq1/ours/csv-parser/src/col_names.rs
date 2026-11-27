pub use crate::*;

// Manage column name vector and case-insensitive lookup map; implement indexing with boundary check.

use std::collections::HashMap;
use crate::ColumnNamePolicy;
use crate::error::CsvError;


// unit_id: unit.rust.col.names.col_names_struct
// description: 定义 ColNames 结构体，包含列名列表 names、内部查找映射 lookup 以及查找策略 policy。names 公开以便外部读取，lookup 和 policy 保持私有。提供 Default 实现，默认策略为 Exact，名称和映射均为空。
// requirements_refs: requirements://csv-parser/files/include_internal_col_names_hpp
// BEGIN GENERATED BODY unit.rust.col.names.col_names_struct
#[derive(Clone)]
pub struct ColNames {
    pub names: Vec<String>,
    lookup_map: std::collections::HashMap<String, usize>,
    policy: crate::ColumnNamePolicy,
}

impl std::fmt::Debug for ColNames {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColNames")
            .field("names", &self.names)
            .field("policy", &self.policy)
            .finish()
    }
}

impl Default for ColNames {
    fn default() -> Self {
        ColNames {
            names: Vec::new(),
            lookup_map: std::collections::HashMap::new(),
            policy: crate::ColumnNamePolicy::Exact,
        }
    }
}
// END GENERATED BODY unit.rust.col.names.col_names_struct

// unit_id: unit.rust.col.names.col_names_build
// description: 实现构造、策略管理以及基于当前策略构建内部查找映射。包括 new、set_policy、get_policy、set_col_names 方法。强调 set_policy 必须在 set_col_names 之前调用才能影响映射；如果顺序错误，映射不会反映新策略，直到再次调用 set_col_names。
// requirements_refs: requirements://csv-parser/files/include_internal_col_names_hpp
// BEGIN GENERATED BODY unit.rust.col.names.col_names_build
impl ColNames {
    pub fn new() -> Self {
        Self {
            names: Vec::new(),
            lookup_map: HashMap::new(),
            policy: ColumnNamePolicy::Exact,
        }
    }

    pub fn set_policy(&mut self, policy: ColumnNamePolicy) {
        self.policy = policy;
    }

    pub fn get_policy(&self) -> ColumnNamePolicy {
        self.policy
    }

    pub fn set_col_names(&mut self, names: Vec<String>) {
        self.names = names;
        self.lookup_map.clear();
        for (idx, name) in self.names.iter().enumerate() {
            let key = if self.policy == ColumnNamePolicy::CaseInsensitive {
                name.to_lowercase()
            } else {
                name.clone()
            };
            self.lookup_map.insert(key, idx);
        }
    }
}
// END GENERATED BODY unit.rust.col.names.col_names_build

// unit_id: unit.rust.col.names.col_names_lookup
// description: 实现列名查找和基于索引的访问。index_of 方法利用内部映射提供 O(1) 的列名到索引转换；operator_index 通过索引返回列名字符串引用，越界时 panic 以匹配原 C++ 异常行为。
// requirements_refs: requirements://csv-parser/files/include_internal_col_names_hpp
// BEGIN GENERATED BODY unit.rust.col.names.col_names_lookup
impl ColNames {
    pub fn index_of(&self, name: &str) -> Option<usize> {
        let key = match self.policy {
            crate::ColumnNamePolicy::CaseInsensitive => name.to_lowercase(),
            crate::ColumnNamePolicy::Exact => name.to_string(),
        };
        self.lookup_map.get(&key).copied()
    }

    pub fn index(&self, i: usize) -> Result<&str, CsvError> {
        if i >= self.names.len() {
            Err(CsvError::OutOfRange(format!("column index out of bounds: the index is {} but the column size is {}", i, self.names.len())))
        } else {
            Ok(&self.names[i])
        }
    }
}
// END GENERATED BODY unit.rust.col.names.col_names_lookup
