// 节点类型枚举，对应 fkYAML 的 node_type
// 所属模块: node

/// YAML 节点值类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum NodeType {
    /// 序列（数组）类型
    Sequence = 0,
    /// 映射（字典）类型
    Mapping = 1,
    /// 空值类型
    Null = 2,
    /// 布尔类型
    Boolean = 3,
    /// 整数类型
    Integer = 4,
    /// 浮点数类型
    Float = 5,
    /// 字符串类型
    String = 6,
}

impl NodeType {
    /// 返回节点类型的字符串表示。
    pub fn as_str(&self) -> &'static str {
        match self {
            NodeType::Sequence => "SEQUENCE",
            NodeType::Mapping => "MAPPING",
            NodeType::Null => "NULL_OBJECT",
            NodeType::Boolean => "BOOLEAN",
            NodeType::Integer => "INTEGER",
            NodeType::Float => "FLOAT",
            NodeType::String => "STRING",
        }
    }

    /// 判断是否为标量类型（非容器类型）。
    pub fn is_scalar(&self) -> bool {
        matches!(
            self,
            NodeType::Null | NodeType::Boolean | NodeType::Integer | NodeType::Float | NodeType::String
        )
    }

    /// 判断是否为容器类型（序列或映射）。
    pub fn is_container(&self) -> bool {
        matches!(self, NodeType::Sequence | NodeType::Mapping)
    }
}

impl std::fmt::Display for NodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
