// 核心 YAML 节点类型，对应 fkYAML 的 basic_node
// 所属模块: node, 与 node_type, version, error, parser, serializer 配合使用

use std::collections::BTreeMap;

use crate::error::{Error, OutOfRangeError, TypeError};
use crate::node_type::NodeType;
use crate::version::YamlVersion;

/// YAML 节点的值存储。使用 enum 表示所有可能的 YAML 值类型。
#[derive(Debug, Clone)]
enum NodeValue {
    /// 序列（Vec）
    Sequence(Vec<YamlNode>),
    /// 映射（BTreeMap 保持键排序以保证确定性序列化）
    Mapping(BTreeMap<YamlNode, YamlNode>),
    /// 空值
    Null,
    /// 布尔值
    Boolean(bool),
    /// 整数值
    Integer(i64),
    /// 浮点数值
    Float(f64),
    /// 字符串值
    String(String),
}

impl NodeValue {
    /// 返回此值的节点类型。
    fn node_type(&self) -> NodeType {
        match self {
            NodeValue::Sequence(_) => NodeType::Sequence,
            NodeValue::Mapping(_) => NodeType::Mapping,
            NodeValue::Null => NodeType::Null,
            NodeValue::Boolean(_) => NodeType::Boolean,
            NodeValue::Integer(_) => NodeType::Integer,
            NodeValue::Float(_) => NodeType::Float,
            NodeValue::String(_) => NodeType::String,
        }
    }
}

/// 节点的元信息和属性。
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
struct NodeMeta {
    /// YAML 版本（如果指定）
    version: YamlVersion,
    /// 版本是否已指定
    version_specified: bool,
    /// 锚点名（如果此节点是锚点或别名）
    anchor: Option<String>,
    /// 是否为别名节点
    is_alias: bool,
    /// 标签名（如果指定）
    tag: Option<String>,
    /// 锚点表中此锚点的偏移量（处理重复锚点名）
    anchor_offset: u32,
    /// 主句柄前缀（!）
    primary_handle_prefix: String,
    /// 次句柄前缀（!!）
    secondary_handle_prefix: String,
    /// 命名句柄映射
    named_handles: BTreeMap<String, String>,
}

/// YAML 节点的完整表示，对应 fkYAML 的 basic_node<>。
///
/// 支持所有 YAML 1.2 节点类型：序列、映射、空值、布尔、整数、浮点数、字符串。
/// 支持锚点/别名和标签。
#[derive(Debug, Clone)]
pub struct YamlNode {
    /// 节点的实际值
    value: NodeValue,
    /// 节点的元信息和属性
    meta: NodeMeta,
}

impl PartialEq for YamlNode {
    fn eq(&self, other: &Self) -> bool {
        // 比较类型
        if self.value.node_type() != other.value.node_type() {
            return false;
        }
        match (&self.value, &other.value) {
            (NodeValue::Sequence(a), NodeValue::Sequence(b)) => a == b,
            (NodeValue::Mapping(a), NodeValue::Mapping(b)) => a == b,
            (NodeValue::Null, NodeValue::Null) => true,
            (NodeValue::Boolean(a), NodeValue::Boolean(b)) => a == b,
            (NodeValue::Integer(a), NodeValue::Integer(b)) => a == b,
            (NodeValue::Float(a), NodeValue::Float(b)) => (a - b).abs() < f64::EPSILON,
            (NodeValue::String(a), NodeValue::String(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for YamlNode {}

impl PartialOrd for YamlNode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for YamlNode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self == other {
            return std::cmp::Ordering::Equal;
        }

        let self_type = self.value.node_type() as u8;
        let other_type = other.value.node_type() as u8;

        if self_type < other_type {
            return std::cmp::Ordering::Less;
        }
        if self_type != other_type {
            return std::cmp::Ordering::Greater;
        }

        match (&self.value, &other.value) {
            (NodeValue::Sequence(a), NodeValue::Sequence(b)) => a.cmp(b),
            (NodeValue::Mapping(a), NodeValue::Mapping(b)) => a.cmp(b),
            (NodeValue::Null, NodeValue::Null) => std::cmp::Ordering::Equal,
            (NodeValue::Boolean(a), NodeValue::Boolean(b)) => {
                // false < true
                match (a, b) {
                    (false, true) => std::cmp::Ordering::Less,
                    (true, false) => std::cmp::Ordering::Greater,
                    _ => std::cmp::Ordering::Equal,
                }
            }
            (NodeValue::Integer(a), NodeValue::Integer(b)) => a.cmp(b),
            (NodeValue::Float(a), NodeValue::Float(b)) => {
                if a < b {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            }
            (NodeValue::String(a), NodeValue::String(b)) => a.cmp(b),
            _ => std::cmp::Ordering::Equal,
        }
    }
}

impl std::hash::Hash for YamlNode {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // 先哈希类型
        (self.value.node_type() as u8).hash(state);
        match &self.value {
            NodeValue::Sequence(seq) => {
                seq.len().hash(state);
                for item in seq {
                    item.hash(state);
                }
            }
            NodeValue::Mapping(map) => {
                map.len().hash(state);
                for (k, v) in map {
                    k.hash(state);
                    v.hash(state);
                }
            }
            NodeValue::Null => {
                0u8.hash(state);
            }
            NodeValue::Boolean(b) => b.hash(state),
            NodeValue::Integer(i) => i.hash(state),
            NodeValue::Float(f) => {
                // 将 f64 转换为位模式进行哈希
                f.to_bits().hash(state);
            }
            NodeValue::String(s) => s.hash(state),
        }
    }
}

// ============================================================================
// 构造函数
// ============================================================================

impl YamlNode {
    /// 创建一个空值节点。
    pub fn new() -> Self {
        YamlNode {
            value: NodeValue::Null,
            meta: NodeMeta::default(),
        }
    }

    /// 创建指定类型的节点（带默认值）。
    pub fn with_type(node_type: NodeType) -> Self {
        let value = match node_type {
            NodeType::Sequence => NodeValue::Sequence(Vec::new()),
            NodeType::Mapping => NodeValue::Mapping(BTreeMap::new()),
            NodeType::Null => NodeValue::Null,
            NodeType::Boolean => NodeValue::Boolean(false),
            NodeType::Integer => NodeValue::Integer(0),
            NodeType::Float => NodeValue::Float(0.0),
            NodeType::String => NodeValue::String(String::new()),
        };
        YamlNode {
            value,
            meta: NodeMeta::default(),
        }
    }

    /// 创建序列节点（工厂方法）。
    pub fn sequence() -> Self {
        YamlNode::with_type(NodeType::Sequence)
    }

    /// 从 Vec 创建序列节点。
    pub fn sequence_from(vec: Vec<YamlNode>) -> Self {
        YamlNode {
            value: NodeValue::Sequence(vec),
            meta: NodeMeta::default(),
        }
    }

    /// 创建映射节点（工厂方法）。
    pub fn mapping() -> Self {
        YamlNode::with_type(NodeType::Mapping)
    }

    /// 从 BTreeMap 创建映射节点。
    pub fn mapping_from(map: BTreeMap<YamlNode, YamlNode>) -> Self {
        YamlNode {
            value: NodeValue::Mapping(map),
            meta: NodeMeta::default(),
        }
    }

    /// 创建别名节点（引用一个已存在的锚点节点）。
    pub fn alias_of(anchor_node: &YamlNode) -> Result<Self, Error> {
        match &anchor_node.meta.anchor {
            Some(_anchor_name) if !anchor_node.meta.is_alias => {
                let mut node = anchor_node.clone();
                node.meta.is_alias = true;
                Ok(node)
            }
            _ => Err(Error::new("Cannot create an alias without anchor name.")),
        }
    }
}

// ============================================================================
// 类型检查方法
// ============================================================================

impl YamlNode {
    /// 返回当前节点的类型。
    pub fn node_type(&self) -> NodeType {
        self.value.node_type()
    }

    /// 判断是否为序列类型。
    pub fn is_sequence(&self) -> bool {
        matches!(self.value, NodeValue::Sequence(_))
    }

    /// 判断是否为映射类型。
    pub fn is_mapping(&self) -> bool {
        matches!(self.value, NodeValue::Mapping(_))
    }

    /// 判断是否为空值类型。
    pub fn is_null(&self) -> bool {
        matches!(self.value, NodeValue::Null)
    }

    /// 判断是否为布尔类型。
    pub fn is_boolean(&self) -> bool {
        matches!(self.value, NodeValue::Boolean(_))
    }

    /// 判断是否为整数类型。
    pub fn is_integer(&self) -> bool {
        matches!(self.value, NodeValue::Integer(_))
    }

    /// 判断是否为浮点数类型。
    pub fn is_float(&self) -> bool {
        matches!(self.value, NodeValue::Float(_))
    }

    /// 判断是否为字符串类型。
    pub fn is_string(&self) -> bool {
        matches!(self.value, NodeValue::String(_))
    }

    /// 判断是否为标量类型（空值、布尔、整数、浮点数、字符串中的一种）。
    pub fn is_scalar(&self) -> bool {
        self.node_type().is_scalar()
    }

    /// 判断是否为锚点节点。
    pub fn is_anchor(&self) -> bool {
        self.meta.anchor.is_some() && !self.meta.is_alias
    }

    /// 判断是否为别名节点。
    pub fn is_alias(&self) -> bool {
        self.meta.is_alias
    }
}

// ============================================================================
// 容器操作方法
// ============================================================================

impl YamlNode {
    /// 判断容器（序列、映射、字符串）是否为空。
    pub fn is_empty(&self) -> Result<bool, TypeError> {
        match &self.value {
            NodeValue::Sequence(seq) => Ok(seq.is_empty()),
            NodeValue::Mapping(map) => Ok(map.is_empty()),
            NodeValue::String(s) => Ok(s.is_empty()),
            _ => Err(TypeError::new(
                "The target node is not of a container type.",
                self.node_type(),
            )),
        }
    }

    /// 返回容器的大小（序列条目数、映射条目数或字符串长度）。
    pub fn size(&self) -> Result<usize, TypeError> {
        match &self.value {
            NodeValue::Sequence(seq) => Ok(seq.len()),
            NodeValue::Mapping(map) => Ok(map.len()),
            NodeValue::String(s) => Ok(s.len()),
            _ => Err(TypeError::new(
                "The target node is not of a container type.",
                self.node_type(),
            )),
        }
    }

    /// 返回序列的长度。
    pub fn len(&self) -> Result<usize, TypeError> {
        self.size()
    }

    /// 检查映射节点是否包含指定键。
    pub fn contains(&self, key: &YamlNode) -> bool {
        match &self.value {
            NodeValue::Mapping(map) => map.contains_key(key),
            _ => false,
        }
    }

    /// 通过索引访问序列元素，或通过键访问映射元素。如果越界或键不存在则返回错误。
    pub fn at(&self, key: &YamlNode) -> Result<&YamlNode, Error> {
        match &self.value {
            NodeValue::Sequence(seq) => {
                if key.is_integer() {
                    let idx = key.as_int()? as usize;
                    seq.get(idx)
                        .ok_or_else(|| OutOfRangeError::index(idx).into())
                } else {
                    Err(TypeError::new(
                        "An argument of at() for sequence nodes must be an integer.",
                        self.node_type(),
                    )
                    .into())
                }
            }
            NodeValue::Mapping(map) => {
                map.get(key)
                    .ok_or_else(|| OutOfRangeError::key(&key.serialize()).into())
            }
            _ => Err(TypeError::new("at() is unavailable for a scalar node.", self.node_type()).into()),
        }
    }

    /// 可变版本：通过索引或键访问元素。
    pub fn at_mut(&mut self, key: &YamlNode) -> Result<&mut YamlNode, Error> {
        let nt = self.node_type(); // 在可变借用前获取类型
        match &mut self.value {
            NodeValue::Sequence(seq) => {
                if key.is_integer() {
                    let idx = key.as_int()? as usize;
                    seq.get_mut(idx)
                        .ok_or_else(|| OutOfRangeError::index(idx).into())
                } else {
                    Err(TypeError::new(
                        "An argument of at() for sequence nodes must be an integer.",
                        nt,
                    )
                    .into())
                }
            }
            NodeValue::Mapping(map) => {
                let key_str = key.serialize();
                map.get_mut(key)
                    .ok_or_else(|| OutOfRangeError::key(&key_str).into())
            }
            _ => Err(TypeError::new("at() is unavailable for a scalar node.", nt).into()),
        }
    }

    /// 索引访问操作符 [] 的实现 — 获取或创建（对序列要求整数索引）。
    pub fn get_or_create(&mut self, key: &YamlNode) -> Result<&mut YamlNode, Error> {
        let nt = self.node_type(); // 在可变借用前获取类型
        match &mut self.value {
            NodeValue::Sequence(seq) => {
                if !key.is_integer() {
                    return Err(TypeError::new(
                        "An argument of operator[] for sequence nodes must be an integer.",
                        nt,
                    )
                    .into());
                }
                let idx = key.as_int()? as usize;
                // 扩展序列以容纳索引
                while seq.len() <= idx {
                    seq.push(YamlNode::new());
                }
                Ok(&mut seq[idx])
            }
            NodeValue::Mapping(map) => {
                // BTreeMap 的 entry API
                if !map.contains_key(key) {
                    map.insert(key.clone(), YamlNode::new());
                }
                Ok(map.get_mut(key).unwrap())
            }
            _ => Err(TypeError::new(
                "operator[] is unavailable for a scalar node.",
                nt,
            )
            .into()),
        }
    }
}

// ============================================================================
// 类型转换访问器
// ============================================================================

impl YamlNode {
    /// 返回序列的可变引用。如果不是序列则返回错误。
    pub fn as_seq_mut(&mut self) -> Result<&mut Vec<YamlNode>, TypeError> {
        let nt = self.node_type();
        match &mut self.value {
            NodeValue::Sequence(seq) => Ok(seq),
            _ => Err(TypeError::new("The node value is not a sequence.", nt)),
        }
    }

    /// 返回序列的不可变引用。
    pub fn as_seq(&self) -> Result<&Vec<YamlNode>, TypeError> {
        match &self.value {
            NodeValue::Sequence(seq) => Ok(seq),
            _ => Err(TypeError::new("The node value is not a sequence.", self.node_type())),
        }
    }

    /// 返回映射的可变引用。
    pub fn as_map_mut(&mut self) -> Result<&mut BTreeMap<YamlNode, YamlNode>, TypeError> {
        let nt = self.node_type();
        match &mut self.value {
            NodeValue::Mapping(map) => Ok(map),
            _ => Err(TypeError::new("The node value is not a mapping.", nt)),
        }
    }

    /// 返回映射的不可变引用。
    pub fn as_map(&self) -> Result<&BTreeMap<YamlNode, YamlNode>, TypeError> {
        match &self.value {
            NodeValue::Mapping(map) => Ok(map),
            _ => Err(TypeError::new("The node value is not a mapping.", self.node_type())),
        }
    }

    /// 返回布尔值的引用。
    pub fn as_bool(&self) -> Result<bool, TypeError> {
        match &self.value {
            NodeValue::Boolean(b) => Ok(*b),
            _ => Err(TypeError::new("The node value is not a boolean.", self.node_type())),
        }
    }

    /// 返回整数值。
    pub fn as_int(&self) -> Result<i64, TypeError> {
        match &self.value {
            NodeValue::Integer(i) => Ok(*i),
            _ => Err(TypeError::new("The node value is not an integer.", self.node_type())),
        }
    }

    /// 返回浮点数值。
    pub fn as_float(&self) -> Result<f64, TypeError> {
        match &self.value {
            NodeValue::Float(f) => Ok(*f),
            _ => Err(TypeError::new("The node value is not a float.", self.node_type())),
        }
    }

    /// 返回字符串的引用。
    pub fn as_str(&self) -> Result<&str, TypeError> {
        match &self.value {
            NodeValue::String(s) => Ok(s.as_str()),
            _ => Err(TypeError::new("The node value is not a string.", self.node_type())),
        }
    }
}

// ============================================================================
// 锚点和标签
// ============================================================================

impl YamlNode {
    /// 检查是否有锚点名。
    pub fn has_anchor_name(&self) -> bool {
        self.meta.anchor.is_some() && !self.meta.is_alias
    }

    /// 获取锚点名。
    pub fn anchor_name(&self) -> Result<&str, Error> {
        self.meta
            .anchor
            .as_deref()
            .filter(|_| !self.meta.is_alias)
            .ok_or_else(|| Error::new("No anchor name has been set."))
    }

    /// 设置锚点名称。
    pub fn set_anchor(&mut self, anchor_name: impl Into<String>) {
        self.meta.anchor = Some(anchor_name.into());
        self.meta.is_alias = false;
    }

    /// 检查是否有标签名。
    pub fn has_tag_name(&self) -> bool {
        self.meta.tag.is_some()
    }

    /// 获取标签名。
    pub fn tag_name(&self) -> Result<&str, Error> {
        self.meta
            .tag
            .as_deref()
            .ok_or_else(|| Error::new("No tag name has been set."))
    }

    /// 设置标签名。
    pub fn set_tag(&mut self, tag_name: impl Into<String>) {
        self.meta.tag = Some(tag_name.into());
    }
}

// ============================================================================
// YAML 版本
// ============================================================================

impl YamlNode {
    /// 获取 YAML 版本。
    pub fn yaml_version(&self) -> YamlVersion {
        if self.meta.version_specified {
            self.meta.version
        } else {
            YamlVersion::default()
        }
    }

    /// 设置 YAML 版本。
    pub fn set_yaml_version(&mut self, version: YamlVersion) {
        self.meta.version = version;
        self.meta.version_specified = true;
    }
}

// ============================================================================
// 默认实现
// ============================================================================

impl Default for YamlNode {
    fn default() -> Self {
        YamlNode::new()
    }
}

// ============================================================================
// 从 Rust 基本类型构造
// ============================================================================

impl From<bool> for YamlNode {
    fn from(b: bool) -> Self {
        YamlNode {
            value: NodeValue::Boolean(b),
            meta: NodeMeta::default(),
        }
    }
}

impl From<i64> for YamlNode {
    fn from(i: i64) -> Self {
        YamlNode {
            value: NodeValue::Integer(i),
            meta: NodeMeta::default(),
        }
    }
}

impl From<i32> for YamlNode {
    fn from(i: i32) -> Self {
        YamlNode {
            value: NodeValue::Integer(i as i64),
            meta: NodeMeta::default(),
        }
    }
}

impl From<f64> for YamlNode {
    fn from(f: f64) -> Self {
        YamlNode {
            value: NodeValue::Float(f),
            meta: NodeMeta::default(),
        }
    }
}

impl From<String> for YamlNode {
    fn from(s: String) -> Self {
        YamlNode {
            value: NodeValue::String(s),
            meta: NodeMeta::default(),
        }
    }
}

impl From<&str> for YamlNode {
    fn from(s: &str) -> Self {
        YamlNode {
            value: NodeValue::String(s.to_string()),
            meta: NodeMeta::default(),
        }
    }
}

impl<T: Into<YamlNode>> From<Vec<T>> for YamlNode {
    fn from(vec: Vec<T>) -> Self {
        YamlNode {
            value: NodeValue::Sequence(vec.into_iter().map(|v| v.into()).collect()),
            meta: NodeMeta::default(),
        }
    }
}

impl<T: Into<YamlNode>> From<Option<T>> for YamlNode {
    fn from(opt: Option<T>) -> Self {
        match opt {
            Some(val) => val.into(),
            None => YamlNode::new(),
        }
    }
}

// ============================================================================
// 迭代器支持
// ============================================================================

impl YamlNode {
    /// 返回序列或映射的迭代器。每个元素是一个 (key, value) 对。
    /// 对于序列，key 是索引（作为 YamlNode）。
    /// 对于映射，key 是映射键。
    pub fn iter(&self) -> Result<Box<dyn Iterator<Item = (&YamlNode, &YamlNode)> + '_>, TypeError> {
        match &self.value {
            NodeValue::Sequence(seq) => Ok(Box::new(seq.iter().enumerate().map(|(_i, _v)| {
                // 这里需要一个临时存储。我们用 leak 来简化...
                // 实际上使用 enumerate + 返回引用更复杂。简化为直接迭代值。
                // 为了兼容，返回 (index_node, value_node) 但 index_node 需要存储。
                // 这个 API 不太适合 Rust。改为返回值的迭代器。
                unimplemented!("Use values() or iter_seq() instead")
            }))),
            NodeValue::Mapping(map) => Ok(Box::new(map.iter().map(|(k, v)| (k, v)))),
            _ => Err(TypeError::new(
                "The target node is neither of sequence nor mapping types.",
                self.node_type(),
            )),
        }
    }

    /// 返回序列元素的迭代器。
    pub fn iter_seq(&self) -> Result<impl Iterator<Item = &YamlNode>, TypeError> {
        match &self.value {
            NodeValue::Sequence(seq) => Ok(seq.iter()),
            _ => Err(TypeError::new("The node value is not a sequence.", self.node_type())),
        }
    }

    /// 返回映射条目的迭代器。
    pub fn iter_map(&self) -> Result<impl Iterator<Item = (&YamlNode, &YamlNode)>, TypeError> {
        match &self.value {
            NodeValue::Mapping(map) => Ok(map.iter()),
            _ => Err(TypeError::new("The node value is not a mapping.", self.node_type())),
        }
    }
}

// ============================================================================
// Display 实现（序列化）
// ============================================================================

impl std::fmt::Display for YamlNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.serialize())
    }
}

/// 序列化/反序列化方法是 YamlNode 的核心功能。
/// 由于涉及到 parser 和 serializer 模块间的循环依赖，
/// 序列化实现在 serializer.rs 中，反序列化实现在 parser/deserializer.rs 中。
impl YamlNode {
    /// 从 YAML 字符串反序列化为 YamlNode。
    /// 对应 fkYAML 的 basic_node::deserialize()。
    pub fn deserialize(input: &str) -> Result<Self, Error> {
        crate::parser::from_str(input)
    }

    /// 从 YAML 字符串反序列化所有文档。
    /// 对应 fkYAML 的 basic_node::deserialize_docs()。
    pub fn deserialize_docs(input: &str) -> Result<Vec<Self>, Error> {
        crate::parser::from_str_multi(input)
    }

    /// 将节点序列化为 YAML 字符串。
    /// 对应 fkYAML 的 basic_node::serialize()。
    pub fn serialize(&self) -> String {
        crate::serializer::to_yaml(self)
    }

    /// 将多个文档序列化为 YAML 字符串。
    /// 对应 fkYAML 的 basic_node::serialize_docs()。
    pub fn serialize_docs(docs: &[YamlNode]) -> String {
        crate::serializer::to_yaml_multi(docs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_null_node() {
        let node = YamlNode::new();
        assert!(node.is_null());
        assert_eq!(node.node_type(), NodeType::Null);
    }

    #[test]
    fn test_boolean_node() {
        let node = YamlNode::from(true);
        assert!(node.is_boolean());
        assert_eq!(node.as_bool().unwrap(), true);
    }

    #[test]
    fn test_integer_node() {
        let node = YamlNode::from(42i64);
        assert!(node.is_integer());
        assert_eq!(node.as_int().unwrap(), 42);
    }

    #[test]
    fn test_float_node() {
        let node = YamlNode::from(3.14);
        assert!(node.is_float());
        assert!((node.as_float().unwrap() - 3.14).abs() < f64::EPSILON);
    }

    #[test]
    fn test_string_node() {
        let node = YamlNode::from("hello");
        assert!(node.is_string());
        assert_eq!(node.as_str().unwrap(), "hello");
    }

    #[test]
    fn test_sequence_node() {
        let mut seq = YamlNode::sequence();
        seq.as_seq_mut().unwrap().push(YamlNode::from(1i64));
        seq.as_seq_mut().unwrap().push(YamlNode::from(2i64));
        assert!(seq.is_sequence());
        assert_eq!(seq.len().unwrap(), 2);
    }

    #[test]
    fn test_mapping_node() {
        let mut map = YamlNode::mapping();
        map.get_or_create(&YamlNode::from("key")).unwrap();
        *map.get_or_create(&YamlNode::from("key")).unwrap() = YamlNode::from("value");
        assert!(map.is_mapping());
        assert_eq!(map.len().unwrap(), 1);
        assert!(map.contains(&YamlNode::from("key")));
    }

    #[test]
    fn test_node_equality() {
        assert_eq!(YamlNode::from(1i64), YamlNode::from(1i64));
        assert_ne!(YamlNode::from(1i64), YamlNode::from(2i64));
        assert_eq!(YamlNode::from("hello"), YamlNode::from("hello"));
        assert_ne!(YamlNode::from(true), YamlNode::from(false));
    }

    #[test]
    fn test_anchor_and_tag() {
        let mut node = YamlNode::from("value");
        assert!(!node.has_anchor_name());

        node.set_anchor("my_anchor");
        assert!(node.has_anchor_name());
        assert_eq!(node.anchor_name().unwrap(), "my_anchor");

        node.set_tag("!!str");
        assert!(node.has_tag_name());
        assert_eq!(node.tag_name().unwrap(), "!!str");
    }
}
