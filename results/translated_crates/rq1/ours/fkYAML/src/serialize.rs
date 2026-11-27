use crate::node::Node;
use std::io::{self, Write};
use crate::encoding;

pub struct Serializer {
    output: Box<dyn Write>,
    indent_level: usize,
}

impl Serializer {
    pub fn new(output: Box<dyn Write>) -> Self {
        Serializer {
            output,
            indent_level: 0,
        }
    }

    pub fn serialize_document(&mut self, node: &Node) -> io::Result<()> {
        self.serialize_directives(node)?;
        self.serialize_node(node)
    }

    pub fn serialize_node(&mut self, node: &Node) -> io::Result<()> {
        use crate::node::NodeValue;
        if self.write_anchor_or_alias(node, false)? {
            return Ok(());
        }
        self.write_tag(node, false)?;
        match &node.value {
            NodeValue::Null
            | NodeValue::Boolean(_)
            | NodeValue::Integer(_)
            | NodeValue::Float(_)
            | NodeValue::String(_) => {
                self.write_scalar(node)?;
            }
            NodeValue::Sequence(seq) => {
                if seq.is_empty() {
                    self.output.write_all(b"[]")?;
                } else {
                    for item in seq.iter() {
                        self.output.write_all(b"\n")?;
                        self.write_indent()?;
                        self.output.write_all(b"- ")?;
                        self.indent_level += 2;
                        self.serialize_node(item)?;
                        self.indent_level -= 2;
                    }
                }
            }
            NodeValue::Mapping(map) => {
                if map.is_empty() {
                    self.output.write_all(b"{}")?;
                } else {
                    for (key, value) in map.iter() {
                        self.output.write_all(b"\n")?;
                        self.write_indent()?;
                        self.serialize_node(key)?;
                        self.output.write_all(b": ")?;
                        if value.is_alias() || matches!(value.value, NodeValue::Sequence(_) | NodeValue::Mapping(_)) {
                            self.indent_level += 2;
                            self.serialize_node(value)?;
                            self.indent_level -= 2;
                        } else {
                            self.serialize_node(value)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn write_indent(&mut self) -> io::Result<()> {
        if self.indent_level > 0 {
            let spaces = " ".repeat(self.indent_level);
            self.output.write_all(spaces.as_bytes())?;
        }
        Ok(())
    }

    pub fn write_scalar(&mut self, node: &Node) -> io::Result<()> {
        match &node.value {
            crate::node::NodeValue::Null => {
                self.output.write_all(b"null")?;
            }
            crate::node::NodeValue::Boolean(b) => {
                if *b {
                    self.output.write_all(b"true")?;
                } else {
                    self.output.write_all(b"false")?;
                }
            }
            crate::node::NodeValue::Integer(i) => {
                let s = format!("{}", i);
                self.output.write_all(s.as_bytes())?;
            }
            crate::node::NodeValue::Float(f) => {
                let value = f.0;
                if value.is_infinite() {
                    if value.is_sign_negative() {
                        self.output.write_all(b"-.inf")?;
                    } else {
                        self.output.write_all(b".inf")?;
                    }
                } else if value.is_nan() {
                    self.output.write_all(b".nan")?;
                } else {
                    let s = format!("{}", value);
                    self.output.write_all(s.as_bytes())?;
                }
            }
            crate::node::NodeValue::String(s) => {
                if encoding::needs_escaping(s) {
                    let escaped = encoding::escape(s);
                    self.output.write_all(b"\"")?;
                    self.output.write_all(escaped.as_bytes())?;
                    self.output.write_all(b"\"")?;
                } else {
                    let tag = crate::tag::resolve_implicit_tag(s);
                    if tag != crate::tag::Tag::String {
                        self.output.write_all(b"\"")?;
                        self.output.write_all(s.as_bytes())?;
                        self.output.write_all(b"\"")?;
                    } else {
                        self.output.write_all(s.as_bytes())?;
                    }
                }
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Expected a scalar node, got {}", node.value_type_name()),
                ));
            }
        }
        Ok(())
    }

    pub fn write_anchor_or_alias(&mut self, node: &Node, leading_space: bool) -> io::Result<bool> {
        if node.is_alias() {
            if leading_space {
                self.output.write_all(b" ")?;
            }
            if let Some(ref tag) = node.tag {
                self.output.write_all(tag.as_bytes())?;
                self.output.write_all(b" ")?;
            }
            self.output.write_all(b"*")?;
            let alias_info = node.alias_target.as_ref().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "alias node missing alias target",
                )
            })?;
            self.output.write_all(alias_info.name.as_bytes())?;
            return Ok(true);
        }
        if let Some(ref anchor) = node.anchor {
            if leading_space {
                self.output.write_all(b" ")?;
            }
            self.output.write_all(b"&")?;
            self.output.write_all(anchor.as_bytes())?;
        }
        Ok(false)
    }

    pub fn write_tag(&mut self, node: &Node, leading_space: bool) -> io::Result<()> {
        if let Some(ref tag) = node.tag {
            if leading_space {
                self.output.write_all(b" ")?;
            }
            self.output.write_all(tag.as_bytes())?;
            self.output.write_all(b" ")?;
        }
        Ok(())
    }

    pub fn serialize_directives(&mut self, node: &Node) -> io::Result<()> {
        if let Some(ref version) = node.yaml_version {
            self.output.write_all(b"%YAML ")?;
            self.output.write_all(version.as_str().as_bytes())?;
            self.output.write_all(b"\n")?;
        }
        if let Some(ref prefix) = node.primary_handle_prefix {
            self.output.write_all(b"%TAG ! ")?;
            self.output.write_all(prefix.as_bytes())?;
            self.output.write_all(b"\n")?;
        }
        if let Some(ref prefix) = node.secondary_handle_prefix {
            self.output.write_all(b"%TAG !! ")?;
            self.output.write_all(prefix.as_bytes())?;
            self.output.write_all(b"\n")?;
        }
        for (handle, prefix) in &node.named_tag_handles {
            self.output.write_all(b"%TAG ")?;
            self.output.write_all(handle.as_bytes())?;
            self.output.write_all(b" ")?;
            self.output.write_all(prefix.as_bytes())?;
            self.output.write_all(b"\n")?;
        }
        if node.yaml_version.is_some()
            || node.primary_handle_prefix.is_some()
            || node.secondary_handle_prefix.is_some()
            || !node.named_tag_handles.is_empty()
        {
            self.output.write_all(b"---\n")?;
        }
        Ok(())
    }
}

pub fn serialize_docs(docs: &[Node], output: impl Write + 'static) -> io::Result<()> {
    let mut serializer = Serializer::new(Box::new(output));
    for (i, doc) in docs.iter().enumerate() {
        if i > 0 {
            serializer.output.write_all(b"...\n")?;
        }
        serializer.serialize_document(doc)?;
    }
    Ok(())
}

pub fn serialize(node: &Node, output: impl Write + 'static) -> io::Result<()> {
    let mut serializer = Serializer::new(Box::new(output));
    serializer.serialize_document(node)
}
