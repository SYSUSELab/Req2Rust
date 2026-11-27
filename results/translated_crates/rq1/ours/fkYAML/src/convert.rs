use std::collections::HashMap;
use crate::node::{Node, NodeValue};
use crate::error::Error;

pub trait FromNode {
    fn from_node(node: &Node) -> Result<Self, Error> where Self: Sized;
}

pub trait ToNode {
    fn to_node(&self) -> Node;
}

impl FromNode for bool {
    fn from_node(node: &Node) -> Result<Self, Error> {
        match &node.value {
            NodeValue::Boolean(b) => Ok(*b),
            NodeValue::Null => Ok(false),
            NodeValue::Integer(i) => Ok(*i != 0),
            NodeValue::Float(f) => Ok(f.0 != 0.0),
            _ => {
                let actual = node.value_type_name();
                Err(Error::type_error("type mismatch: expected boolean", actual))
            }
        }
    }
}

impl ToNode for bool {
    fn to_node(&self) -> Node {
        Node {
            value: NodeValue::Boolean(*self),
            ..Default::default()
        }
    }
}

impl FromNode for i64 {
    fn from_node(node: &Node) -> Result<Self, Error> {
        match &node.value {
            NodeValue::Integer(i) => Ok(*i),
            NodeValue::Null => Ok(0),
            NodeValue::Boolean(b) => Ok(if *b { 1 } else { 0 }),
            NodeValue::Float(f) => {
                let val = f.0;
                if val < i64::MIN as f64 || val > i64::MAX as f64 {
                    Err(Error::out_of_range_index(val as i64))
                } else {
                    Ok(val as i64)
                }
            }
            _ => {
                let actual = node.value_type_name();
                Err(Error::type_error("type mismatch: expected integer", actual))
            }
        }
    }
}

impl ToNode for i64 {
    fn to_node(&self) -> Node {
        Node {
            value: NodeValue::Integer(*self),
            ..Default::default()
        }
    }
}

impl FromNode for f64 {
    fn from_node(node: &Node) -> Result<Self, Error> {
        match &node.value {
            NodeValue::Float(f) => Ok(f.0),
            NodeValue::Integer(i) => Ok(*i as f64),
            NodeValue::Null => Ok(0.0),
            NodeValue::Boolean(b) => Ok(if *b { 1.0 } else { 0.0 }),
            _ => {
                let actual = node.value_type_name();
                Err(Error::type_error("type mismatch: expected float", actual))
            }
        }
    }
}

impl ToNode for f64 {
    fn to_node(&self) -> Node {
        Node {
            value: NodeValue::Float(crate::node::Float::new(*self)),
            ..Default::default()
        }
    }
}

impl FromNode for String {
    fn from_node(node: &Node) -> Result<Self, Error> {
        match &node.value {
            NodeValue::String(s) => Ok(s.clone()),
            _ => {
                let actual = node.value_type_name();
                Err(Error::type_error("type mismatch: expected string", actual))
            }
        }
    }
}

impl ToNode for String {
    fn to_node(&self) -> Node {
        Node {
            value: NodeValue::String(self.clone()),
            ..Default::default()
        }
    }
}

impl<T: FromNode> FromNode for Vec<T> {
    fn from_node(node: &Node) -> Result<Self, Error> {
        match &node.value {
            NodeValue::Sequence(seq) => {
                seq.iter().map(|item| T::from_node(item)).collect()
            }
            _ => {
                let actual = node.value_type_name();
                Err(Error::type_error("type mismatch: expected sequence", actual))
            }
        }
    }
}

impl<T: ToNode> ToNode for Vec<T> {
    fn to_node(&self) -> Node {
        let seq: Vec<_> = self.iter().map(|v| v.to_node()).collect();
        Node {
            value: NodeValue::Sequence(seq),
            ..Default::default()
        }
    }
}

impl<K: FromNode + Eq + std::hash::Hash, V: FromNode> FromNode for HashMap<K, V> {
    fn from_node(node: &Node) -> Result<Self, Error> {
        match &node.value {
            NodeValue::Mapping(map) => {
                let mut h = HashMap::new();
                for (k, v) in map.iter() {
                    h.insert(K::from_node(k)?, V::from_node(v)?);
                }
                Ok(h)
            }
            _ => {
                let actual = node.value_type_name();
                Err(Error::type_error("type mismatch: expected mapping", actual))
            }
        }
    }
}

impl<K: ToNode + std::hash::Hash + Eq, V: ToNode> ToNode for HashMap<K, V> {
    fn to_node(&self) -> Node {
        let mut map = crate::node::OrderedMap::new();
        for (k, v) in self.iter() {
            map.insert(k.to_node(), v.to_node());
        }
        Node {
            value: NodeValue::Mapping(map),
            ..Default::default()
        }
    }
}

impl<T: FromNode, U: FromNode> FromNode for (T, U) {
    fn from_node(node: &Node) -> Result<Self, Error> {
        match &node.value {
            NodeValue::Sequence(seq) => {
                let first = seq.get(0).ok_or_else(|| Error::out_of_range_index(0))?;
                let first = T::from_node(first)?;
                let second = seq.get(1).ok_or_else(|| Error::out_of_range_index(1))?;
                let second = U::from_node(second)?;
                Ok((first, second))
            }
            _ => {
                let actual = node.value_type_name();
                Err(Error::type_error("type mismatch: expected sequence", actual))
            }
        }
    }
}

impl<T: ToNode, U: ToNode> ToNode for (T, U) {
    fn to_node(&self) -> Node {
        let seq = vec![self.0.to_node(), self.1.to_node()];
        Node {
            value: NodeValue::Sequence(seq),
            ..Default::default()
        }
    }
}
