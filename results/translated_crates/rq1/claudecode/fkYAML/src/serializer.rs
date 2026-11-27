// YAML 序列化器，对应 fkYAML 的 basic_serializer
// 所属模块: serializer, 依赖: node, node_type, version

use crate::node::YamlNode;
use crate::node_type::NodeType;

/// 将 YamlNode 序列化为 YAML 字符串。
pub fn to_yaml(node: &YamlNode) -> String {
    let mut output = String::new();
    serialize_node(node, &mut output, 0, true);
    // 确保以换行结尾
    if !output.is_empty() && !output.ends_with('\n') {
        output.push('\n');
    }
    output
}

/// 将多个文档序列化为 YAML 字符串。
pub fn to_yaml_multi(docs: &[YamlNode]) -> String {
    let mut output = String::new();
    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            output.push_str("---\n");
        }
        serialize_document(doc, &mut output);
    }
    output
}

/// 序列化单个文档。
fn serialize_document(node: &YamlNode, output: &mut String) {
    // 序列化指令
    serialize_directives(node, output);

    // 序列化根节点的属性
    if node.is_anchor() || node.has_tag_name() {
        if let Ok(name) = node.anchor_name() {
            if !name.is_empty() {
                if output.ends_with('\n') {
                    output.pop(); // 替换最后的换行为空格
                    output.push(' ');
                }
                output.push('&');
                output.push_str(name);
            }
        }
        if let Ok(tag) = node.tag_name() {
            if !tag.is_empty() {
                output.push(' ');
                output.push_str(tag);
            }
        }
        output.push('\n');
    }

    serialize_node(node, output, 0, true);
}

/// 序列化 YAML 指令。
fn serialize_directives(node: &YamlNode, output: &mut String) {
    let version = node.yaml_version();
    let has_version = {
        // 检查是否有非默认版本
        let _version = node.yaml_version();
        // 总是输出，因为版本已设置
        false
    };

    // 简化：只在版本的 Display 中有用的情况下输出
    if has_version {
        output.push_str("%YAML ");
        output.push_str(version.as_str());
        output.push('\n');
        output.push_str("---\n");
    }
}

/// 递归序列化节点。
fn serialize_node(node: &YamlNode, output: &mut String, indent: u32, _is_root: bool) {
    match node.node_type() {
        NodeType::Sequence => serialize_sequence(node, output, indent),
        NodeType::Mapping => serialize_mapping(node, output, indent),
        NodeType::Null => {
            output.push_str("null");
        }
        NodeType::Boolean => {
            if let Ok(b) = node.as_bool() {
                output.push_str(if b { "true" } else { "false" });
            }
        }
        NodeType::Integer => {
            if let Ok(i) = node.as_int() {
                output.push_str(&i.to_string());
            }
        }
        NodeType::Float => {
            if let Ok(f) = node.as_float() {
                if f.is_infinite() {
                    if f.is_sign_positive() {
                        output.push_str(".inf");
                    } else {
                        output.push_str("-.inf");
                    }
                } else if f.is_nan() {
                    output.push_str(".nan");
                } else {
                    output.push_str(&format_float(f));
                }
            }
        }
        NodeType::String => {
            serialize_string(node, output);
        }
    }
}

/// 序列化序列。
fn serialize_sequence(node: &YamlNode, output: &mut String, indent: u32) {
    let seq = match node.as_seq() {
        Ok(s) => s,
        Err(_) => return,
    };

    if seq.is_empty() {
        output.push_str("[]");
        return;
    }

    for item in seq {
        // 缩进
        write_indent(indent, output);
        output.push('-');

        if item.is_anchor() || item.has_tag_name() {
            // 有属性的节点
            if let Ok(name) = item.anchor_name() {
                if !name.is_empty() {
                    output.push_str(" &");
                    output.push_str(name);
                }
            }
            if let Ok(tag) = item.tag_name() {
                if !tag.is_empty() {
                    output.push(' ');
                    output.push_str(tag);
                }
            }
        }

        if item.is_scalar() {
            output.push(' ');
            serialize_node(item, output, indent, false);
            output.push('\n');
        } else if item.is_sequence() || item.is_mapping() {
            match item.is_empty() {
                Ok(true) => {
                    output.push(' ');
                    output.push_str(if item.is_sequence() { "[]" } else { "{}" });
                    output.push('\n');
                }
                Ok(false) => {
                    output.push('\n');
                    serialize_node(item, output, indent + 2, false);
                }
                _ => {}
            }
        } else {
            output.push('\n');
        }
    }
}

/// 序列化映射。
fn serialize_mapping(node: &YamlNode, output: &mut String, indent: u32) {
    let map = match node.as_map() {
        Ok(m) => m,
        Err(_) => return,
    };

    if map.is_empty() {
        output.push_str("{}");
        return;
    }

    for (key, value) in map {
        write_indent(indent, output);

        // 序列化键
        if key.is_anchor() || key.has_tag_name() {
            if let Ok(name) = key.anchor_name() {
                if !name.is_empty() {
                    output.push_str("&");
                    output.push_str(name);
                    output.push(' ');
                }
            }
            if let Ok(tag) = key.tag_name() {
                if !tag.is_empty() {
                    output.push_str(tag);
                    output.push(' ');
                }
            }
        }

        // 如果键是容器，使用 ? 标记
        if !key.is_scalar() {
            output.push_str("? ");
            let cur_indent = get_current_indent(output) as u32;
            serialize_node(key, output, cur_indent, false);
            // 重新添加缩进
            write_indent(indent, output);
        } else {
            serialize_node(key, output, indent, false);
        }

        output.push(':');

        // 序列化值
        if value.is_anchor() || value.has_tag_name() {
            output.push(' ');
            if let Ok(name) = value.anchor_name() {
                if !name.is_empty() {
                    output.push_str("&");
                    output.push_str(name);
                }
            }
            if let Ok(tag) = value.tag_name() {
                if !tag.is_empty() {
                    output.push(' ');
                    output.push_str(tag);
                }
            }
        }

        if value.is_scalar() {
            output.push(' ');
            serialize_node(value, output, indent, false);
            output.push('\n');
        } else if value.is_sequence() || value.is_mapping() {
            match value.is_empty() {
                Ok(true) => {
                    output.push(' ');
                    output.push_str(if value.is_sequence() { "[]" } else { "{}" });
                    output.push('\n');
                }
                Ok(false) => {
                    output.push('\n');
                    serialize_node(value, output, indent + 2, false);
                }
                _ => {}
            }
        } else {
            output.push('\n');
        }
    }
}

/// 序列化字符串节点。
fn serialize_string(node: &YamlNode, output: &mut String) {
    let s = match node.as_str() {
        Ok(s) => s,
        Err(_) => return,
    };

    // 判断是否需要引号
    let needs_quotes = s.is_empty()
        || s.contains('\n')
        || s.contains(':')
        || s.contains('#')
        || s.contains('{') || s.contains('}')
        || s.contains('[') || s.contains(']')
        || s.contains(',')
        || s.contains('&')
        || s.contains('*')
        || s.contains('?')
        || s.contains('|')
        || s.contains('>')
        || s.contains('!')
        || s.contains('%')
        || s.contains('@')
        || s.contains('`')
        || s.contains('"')
        || s.contains('\'')
        || s.starts_with(' ')
        || s.ends_with(' ')
        || s == "null" || s == "NULL" || s == "Null" || s == "~"
        || s == "true" || s == "True" || s == "TRUE"
        || s == "false" || s == "False" || s == "FALSE"
        || s == "yes" || s == "Yes" || s == "YES"
        || s == "no" || s == "No" || s == "NO"
        || s == "on" || s == "On" || s == "ON"
        || s == "off" || s == "Off" || s == "OFF"
        || s.parse::<i64>().is_ok()
        || s.parse::<f64>().is_ok();

    if needs_quotes {
        output.push('"');
        for ch in s.chars() {
            match ch {
                '\\' => output.push_str("\\\\"),
                '"' => output.push_str("\\\""),
                '\n' => output.push_str("\\n"),
                '\r' => output.push_str("\\r"),
                '\t' => output.push_str("\\t"),
                '\0' => output.push_str("\\0"),
                _ => output.push(ch),
            }
        }
        output.push('"');
    } else {
        output.push_str(s);
    }
}

/// 写入缩进。
fn write_indent(indent: u32, output: &mut String) {
    for _ in 0..indent {
        output.push(' ');
    }
}

/// 获取当前缩进。
fn get_current_indent(output: &str) -> usize {
    if output.is_empty() {
        return 0;
    }
    match output.rfind('\n') {
        Some(pos) => output.len() - pos - 1,
        None => output.len(),
    }
}

/// 格式化浮点数。
fn format_float(f: f64) -> String {
    // 确保输出包含小数点以区别于整数
    let s = format!("{}", f);
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s
    } else {
        format!("{:.1}", f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_null() {
        let node = YamlNode::new();
        assert_eq!(to_yaml(&node), "null\n");
    }

    #[test]
    fn test_serialize_bool() {
        assert_eq!(to_yaml(&YamlNode::from(true)), "true\n");
        assert_eq!(to_yaml(&YamlNode::from(false)), "false\n");
    }

    #[test]
    fn test_serialize_integer() {
        assert_eq!(to_yaml(&YamlNode::from(42i64)), "42\n");
    }

    #[test]
    fn test_serialize_float() {
        let result = to_yaml(&YamlNode::from(3.14));
        assert!(result.contains("3.14"));
    }

    #[test]
    fn test_serialize_string() {
        assert_eq!(to_yaml(&YamlNode::from("hello")), "hello\n");
    }

    #[test]
    fn test_serialize_sequence() {
        let mut seq = YamlNode::sequence();
        seq.as_seq_mut().unwrap().push(YamlNode::from(1i64));
        seq.as_seq_mut().unwrap().push(YamlNode::from(2i64));
        let output = to_yaml(&seq);
        assert!(output.contains("- 1"));
        assert!(output.contains("- 2"));
    }

    #[test]
    fn test_serialize_mapping() {
        let mut map = YamlNode::mapping();
        map.get_or_create(&YamlNode::from("key")).unwrap();
        *map.get_or_create(&YamlNode::from("key")).unwrap() = YamlNode::from("value");
        let output = to_yaml(&map);
        assert!(output.contains("key:"));
        assert!(output.contains("value"));
    }
}
