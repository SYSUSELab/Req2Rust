// fkYAML — A YAML 1.2 parser and serializer library for Rust
//
// 从 fkYAML C++ 库 (https://github.com/fktn-k/fkYAML) 翻译而来。
// 提供完整的 YAML 节点模型、解析器和序列化器。
//
// # 示例
//
// ```
// use fkyaml::YamlNode;
//
// // 解析 YAML 字符串
// let node = YamlNode::deserialize("key: value\nlist:\n  - 1\n  - 2").unwrap();
//
// // 访问数据
// assert!(node.is_mapping());
//
// // 序列化回 YAML
// let yaml_str = node.serialize();
// println!("{}", yaml_str);
// ```

pub mod error;
pub mod node;
pub mod node_type;
pub mod version;

pub(crate) mod parser;
pub(crate) mod serializer;

// 为了方便，重新导出主要的类型
pub use node::YamlNode;
pub use node_type::NodeType;
pub use version::YamlVersion;
pub use error::{Error, ParseError, TypeError, OutOfRangeError, InvalidTagError, InvalidEncodingError};

/// 快捷方式：从 YAML 字符串解析单个文档。
///
/// # 示例
/// ```
/// use fkyaml;
/// let node = fkyaml::from_str("hello: world").unwrap();
/// assert!(node.is_mapping());
/// ```
pub fn from_str(input: &str) -> Result<YamlNode, Error> {
    YamlNode::deserialize(input)
}

/// 快捷方式：将 YamlNode 序列化为 YAML 字符串。
///
/// # 示例
/// ```
/// use fkyaml;
/// let node = fkyaml::YamlNode::from(42i64);
/// let yaml = fkyaml::to_string(&node);
/// assert_eq!(yaml, "42\n");
/// ```
pub fn to_string(node: &YamlNode) -> String {
    node.serialize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip_simple() {
        let input = "hello: world\n";
        let node = from_str(input).unwrap();
        let output = to_string(&node);
        // 验证往返序列化保留关键信息
        assert!(output.contains("hello"));
        assert!(output.contains("world"));
    }

    #[test]
    fn test_roundtrip_integer() {
        let input = "42\n";
        let node = from_str(input).unwrap();
        assert!(node.is_integer());
        assert_eq!(node.as_int().unwrap(), 42);
        let output = to_string(&node);
        assert!(output.contains("42"));
    }

    #[test]
    fn test_roundtrip_boolean() {
        for &(input, expected) in &[("true", true), ("false", false)] {
            let node = from_str(input).unwrap();
            assert!(node.is_boolean());
            assert_eq!(node.as_bool().unwrap(), expected);
        }
    }

    #[test]
    fn test_roundtrip_null() {
        let node = from_str("null").unwrap();
        assert!(node.is_null());
    }

    #[test]
    fn test_roundtrip_sequence() {
        let input = "- 1\n- 2\n- 3\n";
        let node = from_str(input).unwrap();
        assert!(node.is_sequence());
        let seq = node.as_seq().unwrap();
        assert_eq!(seq.len(), 3);
        let output = to_string(&node);
        assert!(output.contains("- 1"));
        assert!(output.contains("- 2"));
        assert!(output.contains("- 3"));
    }

    #[test]
    fn test_roundtrip_flow_sequence() {
        let input = "[1, 2, 3]";
        let node = from_str(input).unwrap();
        assert!(node.is_sequence());
        let seq = node.as_seq().unwrap();
        assert_eq!(seq.len(), 3);
    }

    #[test]
    fn test_roundtrip_flow_mapping() {
        let input = "{a: 1, b: 2}";
        let node = from_str(input).unwrap();
        assert!(node.is_mapping());
        let map = node.as_map().unwrap();
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn test_nested_structure() {
        let input = "person:\n  name: John\n  age: 30\n  hobbies:\n    - reading\n    - coding\n";
        let node = from_str(input).unwrap();
        assert!(node.is_mapping());
        let output = to_string(&node);
        assert!(output.contains("person"));
        assert!(output.contains("John"));
    }

    #[test]
    fn test_double_quoted_string() {
        let input = "\"hello world\"";
        let node = from_str(input).unwrap();
        assert!(node.is_string());
        assert_eq!(node.as_str().unwrap(), "hello world");
    }

    #[test]
    fn test_single_quoted_string() {
        let input = "'hello world'";
        let node = from_str(input).unwrap();
        assert!(node.is_string());
        assert_eq!(node.as_str().unwrap(), "hello world");
    }

    #[test]
    fn test_node_type_methods() {
        assert!(NodeType::Sequence.is_container());
        assert!(NodeType::Mapping.is_container());
        assert!(!NodeType::Null.is_container());
        assert!(NodeType::Null.is_scalar());
        assert!(NodeType::Boolean.is_scalar());
        assert!(NodeType::Integer.is_scalar());
        assert!(NodeType::Float.is_scalar());
        assert!(NodeType::String.is_scalar());
    }

    #[test]
    fn test_error_types() {
        let err = Error::new("test error");
        assert_eq!(err.message(), "test error");

        let parse_err = ParseError::new("bad syntax", 1, 5);
        assert!(parse_err.to_string().contains("line 2"));
        assert!(parse_err.to_string().contains("column 6"));

        let type_err = TypeError::new("wrong type", NodeType::String);
        assert!(type_err.to_string().contains("type_error"));
    }

    #[test]
    fn test_node_equality_and_ordering() {
        let a = YamlNode::from(1i64);
        let b = YamlNode::from(2i64);
        assert!(a < b);
        assert!(a <= b);
        assert_ne!(a, b);
        assert_eq!(a, YamlNode::from(1i64));
    }

    #[test]
    fn test_anchor_name() {
        let mut node = YamlNode::from("value");
        node.set_anchor("anchor1");
        assert!(node.has_anchor_name());
        assert!(node.is_anchor());
        assert_eq!(node.anchor_name().unwrap(), "anchor1");
    }

    #[test]
    fn test_tag_name() {
        let mut node = YamlNode::from("value");
        node.set_tag("!!str");
        assert!(node.has_tag_name());
        assert_eq!(node.tag_name().unwrap(), "!!str");
    }
}
