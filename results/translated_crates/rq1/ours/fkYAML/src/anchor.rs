use std::collections::HashMap;
use std::cell::RefCell;
use std::rc::Rc;
use std::cell::{Ref, RefMut};
use crate::node::Node;
use crate::error::Error;

pub struct AnchorTable {
    anchors: HashMap<String, Vec<Rc<RefCell<Node>>>>,
}

impl AnchorTable {
    pub fn new() -> Self {
        AnchorTable {
            anchors: HashMap::new(),
        }
    }

    pub fn insert(&mut self, name: String, node: Node) -> Rc<RefCell<Node>> {
        let rc = Rc::new(RefCell::new(node));
        self.anchors
            .entry(name)
            .or_insert_with(Vec::new)
            .push(Rc::clone(&rc));
        rc
    }

    pub fn count(&self, name: &str) -> usize {
        self.anchors.get(name).map(|v| v.len()).unwrap_or(0)
    }

    pub fn clone_entry(&self, name: &str, offset: usize) -> Option<Rc<RefCell<Node>>> {
        self.anchors
            .get(name)
            .and_then(|v| v.get(offset))
            .map(|rc| Rc::clone(rc))
    }

    pub fn resolve(&self, name: &str, offset: usize) -> Option<Ref<'_, Node>> {
        self.anchors.get(name).and_then(|vec| {
            if offset < vec.len() {
                Some(vec[offset].borrow())
            } else {
                None
            }
        })
    }

    pub fn borrow_anchor(&self, name: &str, offset: usize) -> Option<Ref<'_, Node>> {
        self.anchors.get(name).and_then(|vec| {
            if offset < vec.len() {
                Some(vec[offset].borrow())
            } else {
                None
            }
        })
    }

    pub fn borrow_anchor_mut(&self, name: &str, offset: usize) -> Option<RefMut<'_, Node>> {
        self.anchors.get(name).and_then(|vec| {
            if offset < vec.len() {
                Some(vec[offset].borrow_mut())
            } else {
                None
            }
        })
    }

    pub fn resolve_or_error(&self, name: &str, offset: usize, line: u32, col: u32) -> Result<Ref<'_, Node>, Error> {
        match self.resolve(name, offset) {
            Some(node) => Ok(node),
            None => Err(Error::ParseError {
                msg: "The given anchor name must appear prior to the alias node.".to_string(),
                line,
                col,
            }),
        }
    }

    pub fn ensure_no_duplicate_anchor(node: &Node, line: u32, col: u32) -> Result<(), Error> {
        if node.anchor.is_some() {
            return Err(Error::ParseError {
                msg: "anchor name cannot be specified more than once to the same node.".to_string(),
                line,
                col,
            });
        }
        Ok(())
    }
}

