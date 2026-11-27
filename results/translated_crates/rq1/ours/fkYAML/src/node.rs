use std::cmp::Ordering;
use std::collections::HashMap;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::ops::{Index, IndexMut};
use std::cell::{Ref, RefMut, RefCell};
use std::rc::Rc;

use crate::error::Error;

const EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeKind {
    Null,
    Boolean,
    Integer,
    Float,
    String,
    Sequence,
    Mapping,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AliasInfo {
    pub name: String,
    pub offset: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YamlVersion {
    V1_1,
    V1_2,
}

impl YamlVersion {
    pub fn as_str(&self) -> &'static str {
        match self {
            YamlVersion::V1_1 => "1.1",
            YamlVersion::V1_2 => "1.2",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub value: NodeValue,
    pub tag: Option<String>,
    pub anchor: Option<String>,
    pub alias_target: Option<AliasInfo>,
    pub resolved: Option<Rc<RefCell<Node>>>,  // shared mutable anchor target
    pub yaml_version: Option<YamlVersion>,
    pub primary_handle_prefix: Option<String>,
    pub secondary_handle_prefix: Option<String>,
    pub named_tag_handles: BTreeMap<String, String>,
}

impl Default for Node {
    fn default() -> Self {
        Node {
            value: NodeValue::Null,
            tag: None,
            anchor: None,
            alias_target: None,
            resolved: None,
            yaml_version: None,
            primary_handle_prefix: None,
            secondary_handle_prefix: None,
            named_tag_handles: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Float(pub f64);

impl Float {
    pub fn new(f: f64) -> Self {
        Float(f)
    }
}

impl PartialEq for Float {
    fn eq(&self, other: &Self) -> bool {
        self.0.total_cmp(&other.0) == Ordering::Equal
    }
}
impl Eq for Float {}

impl PartialOrd for Float {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.0.total_cmp(&other.0))
    }
}

impl Ord for Float {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl Hash for Float {
    fn hash<H: Hasher>(&self, state: &mut H) {
        if self.0.is_nan() {
            0u64.hash(state);
        } else if self.0 == 0.0 {
            0u64.hash(state);
        } else {
            self.0.to_bits().hash(state);
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct OrderedMap<K: Ord, V>(pub(crate) Vec<(K, V)>);

impl<K: Ord, V: Default> OrderedMap<K, V> {
    pub fn new() -> Self { OrderedMap(Vec::new()) }
    pub fn insert(&mut self, key: K, value: V) {
        if let Some(pos) = self.0.iter().position(|(k,_)| k == &key) {
            self.0[pos].1 = value;
        } else {
            self.0.push((key, value));
        }
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        self.0.iter().find(|(k,_)| k == key).map(|(_,v)| v)
    }
    pub fn contains_key(&self, key: &K) -> bool {
        self.0.iter().any(|(k,_)| k == key)
    }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.0.iter().map(|(k,v)| (k, v))
    }
    pub fn get_mut_or_insert(&mut self, key: K) -> &mut V {
        match self.0.iter().position(|(k,_)| k == &key) {
            Some(pos) => &mut self.0[pos].1,
            None => {
                self.0.push((key, V::default()));
                &mut self.0.last_mut().unwrap().1
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeValue {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(Float),
    String(String),
    Sequence(Vec<Node>),
    Mapping(OrderedMap<Node, Node>),
}

impl Node {
    // -- internal alias resolution helpers --
    fn resolved_node(&self) -> &Node {
        if let Some(ref rc) = self.resolved {
            // SAFETY: single-threaded, no concurrent mutable borrows
            unsafe { &*rc.as_ptr() }
        } else {
            self
        }
    }

    fn resolved_node_mut(&mut self) -> &mut Node {
        if let Some(ref rc) = self.resolved {
            // SAFETY: single-threaded, no other RefCell borrows active concurrently.
            unsafe { &mut *rc.as_ptr() }
        } else {
            self
        }
    }

    // -- type-query methods (no external table) --
    pub fn is_null(&self) -> bool {
        matches!(self.resolved_node().value, NodeValue::Null)
    }

    pub fn is_boolean(&self) -> bool {
        matches!(self.resolved_node().value, NodeValue::Boolean(_))
    }

    pub fn is_integer(&self) -> bool {
        matches!(self.resolved_node().value, NodeValue::Integer(_))
    }

    pub fn is_float_number(&self) -> bool {
        matches!(self.resolved_node().value, NodeValue::Float(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self.resolved_node().value, NodeValue::String(_))
    }

    pub fn is_scalar(&self) -> bool {
        matches!(
            self.resolved_node().value,
            NodeValue::Null
                | NodeValue::Boolean(_)
                | NodeValue::Integer(_)
                | NodeValue::Float(_)
                | NodeValue::String(_)
        )
    }

    pub fn is_sequence(&self) -> bool {
        matches!(self.resolved_node().value, NodeValue::Sequence(_))
    }

    pub fn is_mapping(&self) -> bool {
        matches!(self.resolved_node().value, NodeValue::Mapping(_))
    }

    pub fn kind(&self) -> NodeKind {
        match self.resolved_node().value {
            NodeValue::Null => NodeKind::Null,
            NodeValue::Boolean(_) => NodeKind::Boolean,
            NodeValue::Integer(_) => NodeKind::Integer,
            NodeValue::Float(_) => NodeKind::Float,
            NodeValue::String(_) => NodeKind::String,
            NodeValue::Sequence(_) => NodeKind::Sequence,
            NodeValue::Mapping(_) => NodeKind::Mapping,
        }
    }

    pub fn value_type_name(&self) -> &'static str {
        match self.resolved_node().value {
            NodeValue::Null => "null",
            NodeValue::Boolean(_) => "boolean",
            NodeValue::Integer(_) => "integer",
            NodeValue::Float(_) => "float",
            NodeValue::String(_) => "string",
            NodeValue::Sequence(_) => "sequence",
            NodeValue::Mapping(_) => "mapping",
        }
    }

    pub fn is_alias(&self) -> bool {
        self.alias_target.is_some()
    }

    pub fn anchor_name(&self) -> Option<&str> {
        self.anchor.as_deref()
    }

    /// Bounds-checked mutable mapping access (inserts default if missing)
    pub fn get_mut_or_insert(&mut self, key: &Node) -> Result<&mut Node, Error> {
        let resolved = self.resolved_node_mut();
        if !resolved.is_mapping() {
            let type_name = resolved.value_type_name().to_owned();
            return Err(Error::type_error(
                "operator[] called on a non-mapping value.",
                &type_name,
            ));
        }
        match &mut resolved.value {
            NodeValue::Mapping(ref mut map) => {
                Ok(map.get_mut_or_insert(key.clone()))
            }
            _ => unreachable!(),
        }
    }

    /// Set node value (type-safe, no check)
    pub fn set_value(&mut self, value: NodeValue) -> Result<(), Error> {
        let resolved = self.resolved_node_mut();
        resolved.value = value;
        Ok(())
    }

    /// Insert a node at a specific index in a sequence (replace if within bounds, push if exactly at end, error otherwise)
    pub fn insert_sequence(&mut self, index: usize, node: Node) -> Result<(), Error> {
        let resolved = self.resolved_node_mut();
        if !resolved.is_sequence() {
            let type_name = resolved.value_type_name().to_owned();
            return Err(Error::type_error(
                "Called insert_sequence on non-sequence value.",
                &type_name,
            ));
        }
        match &mut resolved.value {
            NodeValue::Sequence(ref mut children) => {
                if index < children.len() {
                    children[index] = node;
                } else if index == children.len() {
                    children.push(node);
                } else {
                    return Err(Error::out_of_range_index(index as i64));
                }
                Ok(())
            }
            _ => unreachable!(),
        }
    }

    /// Insert a key-value pair into a mapping (overwrites if key exists)
    pub fn insert_mapping(&mut self, key: Node, value: Node) -> Result<(), Error> {
        let resolved = self.resolved_node_mut();
        if !resolved.is_mapping() {
            let type_name = resolved.value_type_name().to_owned();
            return Err(Error::type_error(
                "Called insert_mapping on non-mapping value.",
                &type_name,
            ));
        }
        match &mut resolved.value {
            NodeValue::Mapping(ref mut map) => {
                map.insert(key, value);
                Ok(())
            }
            _ => unreachable!(),
        }
    }

    // -- sequence access --

    /// Bounds-checked sequence index access
    pub fn at(&self, idx: usize) -> Result<&Node, Error> {
        let resolved = self.resolved_node();
        match &resolved.value {
            NodeValue::Sequence(ref children) => children
                .get(idx)
                .ok_or_else(|| Error::out_of_range_index(idx as i64)),
            _ => Err(Error::type_error(
                "operator[] called on a non-sequence value.",
                resolved.value_type_name(),
            )),
        }
    }

    /// Fallible sequence access (returns TypeError / OutOfRange)
    pub fn index(&self, idx: usize) -> Result<&Node, Error> {
        self.at(idx)
    }

    pub fn get_unchecked(&self, idx: usize) -> &Node {
        self.at(idx).expect("get_unchecked: index out of bounds or not a sequence")
    }

    // -- mapping access --

    /// Bounds-checked mapping access by key (immutable)
    pub fn at_key(&self, key: &Node) -> Result<&Node, Error> {
        let resolved = self.resolved_node();
        match &resolved.value {
            NodeValue::Mapping(ref map) => map
                .get(key)
                .ok_or_else(|| {
                    let key_str = crate::node::key_to_string(key);
                    Error::out_of_range_key(&key_str)
                }),
            _ => Err(Error::type_error(
                "operator[] called on a non-mapping value.",
                resolved.value_type_name(),
            )),
        }
    }

    /// Fallible key lookup (same as at_key, but consistent naming)
    pub fn get(&self, key: &Node) -> Result<&Node, Error> {
        self.at_key(key)
    }

    /// Iterator over sequence items
    pub fn iter_seq(&self) -> Result<impl Iterator<Item = &Node>, Error> {
        let resolved = self.resolved_node();
        match &resolved.value {
            NodeValue::Sequence(ref children) => Ok(children.iter()),
            _ => Err(Error::type_error(
                "Called iter_seq on non-sequence value.",
                resolved.value_type_name(),
            )),
        }
    }

    /// Iterator over mapping items
    pub fn iter_map(&self) -> Result<impl Iterator<Item = (&Node, &Node)>, Error> {
        let resolved = self.resolved_node();
        match &resolved.value {
            NodeValue::Mapping(ref map) => Ok(map.iter()),
            _ => Err(Error::type_error(
                "Called iter_map on non-mapping value.",
                resolved.value_type_name(),
            )),
        }
    }

    // -- deep equality (with internal resolution) --

    pub fn eq_deep(&self, other: &Node) -> bool {
        let a = self.resolved_node();
        let b = other.resolved_node();
        inner_eq(a, b)
    }

    fn inner_eq(&self, other: &Node) -> bool {
        inner_eq(self, other)
    }
}

pub(crate) fn key_to_string(key: &Node) -> String {
    match &key.value {
        NodeValue::String(s) => s.clone(),
        NodeValue::Null => "null".to_owned(),
        NodeValue::Boolean(b) => b.to_string(),
        NodeValue::Integer(i) => i.to_string(),
        NodeValue::Float(f) => {
            format!("{}", f.0)
        }
        _ => format!("{:?}", key),
    }
}

fn inner_eq(a: &Node, b: &Node) -> bool {
    match (&a.value, &b.value) {
        (NodeValue::Null, NodeValue::Null) => true,
        (NodeValue::Boolean(l), NodeValue::Boolean(r)) => l == r,
        (NodeValue::Integer(l), NodeValue::Integer(r)) => l == r,
        (NodeValue::Float(l), NodeValue::Float(r)) => (l.0 - r.0).abs() < EPSILON,
        (NodeValue::String(l), NodeValue::String(r)) => l == r,
        (NodeValue::Sequence(l), NodeValue::Sequence(r)) => {
            l.len() == r.len() && l.iter().zip(r.iter()).all(|(a, b)| inner_eq(a, b))
        }
        (NodeValue::Mapping(l), NodeValue::Mapping(r)) => {
            if l.len() != r.len() {
                return false;
            }
            for ((lk, lv), (rk, rv)) in l.iter().zip(r.iter()) {
                if !inner_eq(lk, rk) || !inner_eq(lv, rv) {
                    return false;
                }
            }
            true
        }
        _ => false,
    }
}

// panicking Index impls removed; use fallible methods instead
// (see at(), at_key(), get(), get_mut_or_insert(), etc.)

// --- Comparison traits (ignore tag/anchor; epsilon for floats; resolve aliases) ---
impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        let a = self.resolved_node();
        let b = other.resolved_node();
        inner_eq(a, b)
    }
}

impl Eq for Node {}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        let a = self.resolved_node();
        let b = other.resolved_node();
        cmp_helper(a, b)
    }
}

fn cmp_helper(a: &Node, b: &Node) -> Ordering {
    match (&a.value, &b.value) {
        (NodeValue::Null, NodeValue::Null) => Ordering::Equal,
        (NodeValue::Boolean(l), NodeValue::Boolean(r)) => l.cmp(r),
        (NodeValue::Integer(l), NodeValue::Integer(r)) => l.cmp(r),
        (NodeValue::Float(l), NodeValue::Float(r)) => l.cmp(r),
        (NodeValue::String(l), NodeValue::String(r)) => l.cmp(r),
        (NodeValue::Sequence(l), NodeValue::Sequence(r)) => {
            for (a, b) in l.iter().zip(r.iter()) {
                let ord = cmp_helper(a, b);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            l.len().cmp(&r.len())
        }
        (NodeValue::Mapping(l), NodeValue::Mapping(r)) => {
            for ((lk, lv), (rk, rv)) in l.iter().zip(r.iter()) {
                let ord = cmp_helper(lk, rk);
                if ord != Ordering::Equal {
                    return ord;
                }
                let ord = cmp_helper(lv, rv);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            l.len().cmp(&r.len())
        }
        // Type order: Null < Boolean < Integer < Float < String < Sequence < Mapping
        (NodeValue::Null, _) => Ordering::Less,
        (_, NodeValue::Null) => Ordering::Greater,
        (NodeValue::Boolean(_), _) => Ordering::Less,
        (_, NodeValue::Boolean(_)) => Ordering::Greater,
        (NodeValue::Integer(_), _) => Ordering::Less,
        (_, NodeValue::Integer(_)) => Ordering::Greater,
        (NodeValue::Float(_), _) => Ordering::Less,
        (_, NodeValue::Float(_)) => Ordering::Greater,
        (NodeValue::String(_), _) => Ordering::Less,
        (_, NodeValue::String(_)) => Ordering::Greater,
        (NodeValue::Sequence(_), _) => Ordering::Less,
        (_, NodeValue::Sequence(_)) => Ordering::Greater,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequence_index() {
        let seq = Node {
            value: NodeValue::Sequence(vec![
                Node {
                    value: NodeValue::Integer(1),
                    ..Default::default()
                },
                Node {
                    value: NodeValue::Integer(2),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        };
        assert_eq!(seq.at(0).unwrap().value, NodeValue::Integer(1));
        assert_eq!(seq.at(1).unwrap().value, NodeValue::Integer(2));
    }

    #[test]
    fn test_sequence_index_out_of_bounds() {
        let seq = Node {
            value: NodeValue::Sequence(vec![Node::default()]),
            ..Default::default()
        };
        assert!(seq.at(1).is_err());
    }

    #[test]
    fn test_sequence_at() {
        let seq = Node {
            value: NodeValue::Sequence(vec![
                Node {
                    value: NodeValue::String("a".to_owned()),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        };
        assert!(seq.at(0).is_ok());
        assert!(seq.at(1).is_err());
    }

    #[test]
    fn test_sequence_index_result() {
        let seq = Node {
            value: NodeValue::Sequence(vec![
                Node {
                    value: NodeValue::Integer(42),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        };
        assert!(seq.index(0).is_ok());
        assert!(seq.index(1).is_err());
        let scalar = Node {
            value: NodeValue::Integer(1),
            ..Default::default()
        };
        assert!(scalar.index(0).is_err());
    }

    #[test]
    fn test_get_unchecked() {
        let seq = Node {
            value: NodeValue::Sequence(vec![
                Node {
                    value: NodeValue::Integer(10),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        };
        assert_eq!(seq.get_unchecked(0).value, NodeValue::Integer(10));
    }

    #[test]
    fn test_mapping_at() {
        let mut map = BTreeMap::new();
        map.insert(
            Node {
                value: NodeValue::String("key".to_owned()),
                ..Default::default()
            },
            Node {
                value: NodeValue::Integer(42),
                ..Default::default()
            },
        );
        let mapping = Node {
            value: NodeValue::Mapping(map),
            ..Default::default()
        };
        let key = Node {
            value: NodeValue::String("key".to_owned()),
            ..Default::default()
        };
        assert!(mapping.at_key(&key).is_ok());
        let missing = Node {
            value: NodeValue::String("missing".to_owned()),
            ..Default::default()
        };
        assert!(mapping.at_key(&missing).is_err());
    }

    #[test]
    fn test_get() {
        let mut map = BTreeMap::new();
        map.insert(
            Node {
                value: NodeValue::String("a".into()),
                ..Default::default()
            },
            Node {
                value: NodeValue::Integer(1),
                ..Default::default()
            },
        );
        let mapping = Node {
            value: NodeValue::Mapping(map),
            ..Default::default()
        };
        let k = Node {
            value: NodeValue::String("a".into()),
            ..Default::default()
        };
        assert!(mapping.get(&k).is_ok());
        let bad = Node {
            value: NodeValue::String("b".into()),
            ..Default::default()
        };
        assert!(mapping.get(&bad).is_err());
    }

    #[test]
    fn test_index_mapping() {
        let mut map = BTreeMap::new();
        map.insert(
            Node {
                value: NodeValue::String("key".into()),
                ..Default::default()
            },
            Node {
                value: NodeValue::Integer(100),
                ..Default::default()
            },
        );
        let mapping = Node {
            value: NodeValue::Mapping(map),
            ..Default::default()
        };
        let k = Node {
            value: NodeValue::String("key".into()),
            ..Default::default()
        };
        assert_eq!(mapping.at_key(&k).unwrap().value, NodeValue::Integer(100));
    }

    #[test]
    fn test_index_mapping_missing_key() {
        let mut map = BTreeMap::new();
        map.insert(
            Node {
                value: NodeValue::String("a".into()),
                ..Default::default()
            },
            Node {
                value: NodeValue::Integer(1),
                ..Default::default()
            },
        );
        let mapping = Node {
            value: NodeValue::Mapping(map),
            ..Default::default()
        };
        let k = Node {
            value: NodeValue::String("b".into()),
            ..Default::default()
        };
        assert!(mapping.at_key(&k).is_err());
    }

    #[test]
    fn test_index_mut_inserts() {
        let mut mapping = Node {
            value: NodeValue::Mapping(BTreeMap::new()),
            ..Default::default()
        };
        let k = Node {
            value: NodeValue::String("inserted".into()),
            ..Default::default()
        };
        // fallback insertion
        assert!(mapping.at_key(&k).is_err());
        if let NodeValue::Mapping(ref mut map) = mapping.value {
            map.insert(k.clone(), Node {
                value: NodeValue::Integer(42),
                ..Default::default()
            });
        }
        assert_eq!(mapping.at_key(&k).unwrap().value, NodeValue::Integer(42));
    }

    #[test]
    fn test_equality_ignores_tag() {
        let n1 = Node {
            value: NodeValue::Integer(1),
            tag: Some("!tag".to_owned()),
            ..Default::default()
        };
        let n2 = Node {
            value: NodeValue::Integer(1),
            ..Default::default()
        };
        assert_eq!(n1, n2);
    }

    #[test]
    fn test_float_epsilon_equality() {
        let a = Node {
            value: NodeValue::Float(Float(1.0)),
            ..Default::default()
        };
        let b = Node {
            value: NodeValue::Float(Float(1.0 + 1e-10)),
            ..Default::default()
        };
        assert_eq!(a, b);
    }

    #[test]
    fn test_iter_seq() {
        let seq = Node {
            value: NodeValue::Sequence(vec![
                Node {
                    value: NodeValue::Integer(10),
                    ..Default::default()
                },
                Node {
                    value: NodeValue::Integer(20),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        };
        let mut iter = seq.iter_seq().unwrap();
        assert_eq!(iter.next().unwrap().value, NodeValue::Integer(10));
        assert_eq!(iter.next().unwrap().value, NodeValue::Integer(20));
        assert!(iter.next().is_none());
    }

    #[test]
    fn test_iter_map() {
        let mut map = BTreeMap::new();
        map.insert(
            Node {
                value: NodeValue::String("x".to_owned()),
                ..Default::default()
            },
            Node {
                value: NodeValue::Integer(1),
                ..Default::default()
            },
        );
        let mapping = Node {
            value: NodeValue::Mapping(map),
            ..Default::default()
        };
        let mut iter = mapping.iter_map().unwrap();
        if let Some((k, v)) = iter.next() {
            assert_eq!(k.value, NodeValue::String("x".to_owned()));
            assert_eq!(v.value, NodeValue::Integer(1));
        } else {
            panic!("expected one entry");
        }
    }

    #[test]
    fn test_type_checks() {
        let bool_node = Node {
            value: NodeValue::Boolean(true),
            ..Default::default()
        };
        let int_node = Node {
            value: NodeValue::Integer(42),
            ..Default::default()
        };
        let float_node = Node {
            value: NodeValue::Float(Float(3.14)),
            ..Default::default()
        };
        let str_node = Node {
            value: NodeValue::String("hello".to_owned()),
            ..Default::default()
        };

        assert!(bool_node.is_boolean());
        assert!(!bool_node.is_integer());

        assert!(!int_node.is_boolean());
        assert!(int_node.is_integer());

        assert!(float_node.is_float_number());
        assert!(!float_node.is_integer());

        assert!(str_node.is_string());
        assert!(!str_node.is_integer());
    }

    #[test]
    fn test_non_sequence_index_error() {
        let scalar = Node {
            value: NodeValue::Integer(1),
            ..Default::default()
        };
        assert!(scalar.at(0).is_err());
    }

    #[test]
    fn test_non_sequence_at_error() {
        let scalar = Node {
            value: NodeValue::Integer(1),
            ..Default::default()
        };
        assert!(scalar.at(0).is_err());
    }

    #[test]
    fn test_alias_equality_via_rc() {
        // A node with resolved alias should compare equal to its target.
        let anchor = Rc::new(RefCell::new(Node {
            value: NodeValue::Integer(42),
            anchor: Some("a".into()),
            ..Default::default()
        }));
        let alias = Node {
            value: NodeValue::Null,
            alias_target: Some(AliasInfo {
                name: "a".into(),
                offset: 0,
            }),
            resolved: Some(Rc::clone(&anchor)),
            ..Default::default()
        };
        assert_eq!(alias, *anchor.borrow());
    }
}
