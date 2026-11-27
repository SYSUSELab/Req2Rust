use crate::{Rect, WMError, WindowMode, WindowType, WindowGravity};
use crate::window_node::WindowNode;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AvoidAreaType { System, Keyboard, Cutout }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvoidPosType { Unknown, Top, Left, Right, Bottom }

#[derive(Debug, Clone, Default)]
pub struct AvoidArea {
    pub top: Option<Rect>,
    pub left: Option<Rect>,
    pub right: Option<Rect>,
    pub bottom: Option<Rect>,
}

impl AvoidArea {
    pub fn is_empty(&self) -> bool {
        self.top.is_none() && self.left.is_none() && self.right.is_none() && self.bottom.is_none()
    }
}

impl PartialEq for AvoidArea {
    fn eq(&self, other: &Self) -> bool {
        self.top == other.top && self.left == other.left && self.right == other.right && self.bottom == other.bottom
    }
}

impl Eq for AvoidArea {}

#[derive(Debug, Clone, Copy)]
pub enum AvoidControlType { Add, Remove, Update }

pub type AvoidAreaUpdateFn = Box<dyn Fn(u32, AvoidAreaType, AvoidArea) + Send + 'static>;

pub struct AvoidAreaController {
    pub overlay_window_map: HashMap<u32, Arc<Mutex<WindowNode>>>,
    pub avoid_area_listener_nodes: HashSet<u32>,
    pub last_updated_avoid_area: HashMap<u32, HashMap<AvoidAreaType, AvoidArea>>,
    pub last_keyboard_updated_window_id: u32,
    pub focused_window: u32,
    pub forbidding: bool,
    pub avoid_area_update_fn: Option<AvoidAreaUpdateFn>,
}

fn is_overlay_window(window_type: WindowType) -> bool {
    matches!(window_type, WindowType::SystemBar | WindowType::NavigationBar | WindowType::InputMethodFloat)
}

fn is_system_bar_window(window_type: WindowType) -> bool {
    matches!(window_type, WindowType::SystemBar | WindowType::NavigationBar)
}

fn get_overlap(overlay_rect: &Rect, node_rect: &Rect, _anchor_x: i32, _anchor_y: i32) -> Rect {
    let left = std::cmp::max(overlay_rect.x, node_rect.x);
    let top = std::cmp::max(overlay_rect.y, node_rect.y);
    let right = std::cmp::min(overlay_rect.x + overlay_rect.width as i32, node_rect.x + node_rect.width as i32);
    let bottom = std::cmp::min(overlay_rect.y + overlay_rect.height as i32, node_rect.y + node_rect.height as i32);
    if left < right && top < bottom {
        Rect::new(left, top, (right - left) as u32, (bottom - top) as u32)
    } else {
        Rect::new(0, 0, 0, 0)
    }
}

fn get_avoid_pos_type(window_rect: &Rect, overlay_rect: &Rect) -> AvoidPosType {
    if window_rect.width == 0 || window_rect.height == 0 {
        return AvoidPosType::Unknown;
    }
    let center_x = overlay_rect.x + (overlay_rect.width as i32 >> 1);
    let center_y = overlay_rect.y + (overlay_rect.height as i32 >> 1);
    let res1 = center_y as f64 - (window_rect.height as f64 / window_rect.width as f64) * center_x as f64;
    let res2 = center_y as f64 + (window_rect.height as f64 / window_rect.width as f64) * center_x as f64 - window_rect.height as f64;
    if res1 < 0.0 {
        if res2 < 0.0 {
            AvoidPosType::Top
        } else {
            AvoidPosType::Right
        }
    } else {
        if res2 < 0.0 {
            AvoidPosType::Left
        } else {
            AvoidPosType::Bottom
        }
    }
}

fn set_avoid_area_rect(avoid_area: &mut AvoidArea, rect: &Rect, pos_type: AvoidPosType) {
    match pos_type {
        AvoidPosType::Top => avoid_area.top = Some(*rect),
        AvoidPosType::Left => avoid_area.left = Some(*rect),
        AvoidPosType::Right => avoid_area.right = Some(*rect),
        AvoidPosType::Bottom => avoid_area.bottom = Some(*rect),
        _ => {}
    }
}

fn find_node_in_roots(roots: &[Arc<Mutex<WindowNode>>], id: u32) -> Option<Arc<Mutex<WindowNode>>> {
    for root_arc in roots {
        if let Some(node) = find_in_children(root_arc, id) {
            return Some(node);
        }
    }
    None
}

fn find_in_children(parent_arc: &Arc<Mutex<WindowNode>>, id: u32) -> Option<Arc<Mutex<WindowNode>>> {
    let parent = parent_arc.lock().ok()?;
    if parent.id == id {
        return Some(parent_arc.clone());
    }
    for child_arc in &parent.children {
        if let Some(found) = find_in_children(child_arc, id) {
            return Some(found);
        }
    }
    None
}

impl AvoidAreaController {
    pub fn new() -> Self {
        Self {
            overlay_window_map: HashMap::new(),
            avoid_area_listener_nodes: HashSet::new(),
            last_updated_avoid_area: HashMap::new(),
            last_keyboard_updated_window_id: 0,
            focused_window: 0,
            forbidding: false,
            avoid_area_update_fn: None,
        }
    }

    pub fn process_window_change(
        &mut self,
        roots: &[Arc<Mutex<WindowNode>>],
        window_id: u32,
        control: AvoidControlType,
    ) -> WMError {
        if self.forbidding {
            return WMError::OK;
        }
        // Validate that the window exists
        if find_node_in_roots(roots, window_id).is_none() {
            return WMError::InvalidParam;
        }
        match control {
            AvoidControlType::Add => self.add_or_remove_overlay_window_if_need(roots, window_id, true),
            AvoidControlType::Remove => self.add_or_remove_overlay_window_if_need(roots, window_id, false),
            AvoidControlType::Update => self.update_overlay_window_if_need(roots, window_id),
        }
        WMError::OK
    }

    pub fn update_avoid_area_listener(&mut self, window_id: u32, add: bool) {
        if add {
            self.avoid_area_listener_nodes.insert(window_id);
        } else {
            self.last_updated_avoid_area.remove(&window_id);
            self.avoid_area_listener_nodes.remove(&window_id);
        }
    }

    pub fn set_avoid_area_update_fn(&mut self, update_fn: Option<AvoidAreaUpdateFn>) {
        self.avoid_area_update_fn = update_fn;
    }

    pub fn get_avoid_area_by_type(&self, roots: &[Arc<Mutex<WindowNode>>], window_id: u32, area_type: AvoidAreaType) -> AvoidArea {
        let node_arc = match find_node_in_roots(roots, window_id) {
            Some(n) => n,
            None => return AvoidArea::default(),
        };
        let node = node_arc.lock().unwrap();
        match area_type {
            AvoidAreaType::System => {
                if ![WindowMode::Fullscreen, WindowMode::SplitPrimary, WindowMode::SplitSecondary].contains(&node.property.mode) {
                    return AvoidArea::default();
                }
                self.get_avoid_area_system_type(roots, window_id)
            }
            AvoidAreaType::Keyboard => self.get_avoid_area_keyboard_type(roots, window_id),
            AvoidAreaType::Cutout => AvoidArea::default(),
        }
    }

    fn add_or_remove_overlay_window_if_need(&mut self, roots: &[Arc<Mutex<WindowNode>>], window_id: u32, is_adding: bool) {
        let (window_type, calling_window_id) = {
            let node_arc = match find_node_in_roots(roots, window_id) {
                Some(n) => n,
                None => return,
            };
            let node = node_arc.lock().unwrap();
            if !is_overlay_window(node.property.type_) || node.property.gravity == WindowGravity::Float {
                return;
            }
            // Check for duplicate/absent record
            let is_recorded = self.overlay_window_map.contains_key(&window_id);
            if is_adding == is_recorded {
                eprintln!("error occured in overlay. overlayId {window_id} isAdding {is_adding} record flag {is_recorded}");
                return;
            }
            (node.property.type_, node.calling_window.unwrap_or(0))
        };

        if is_adding {
            self.overlay_window_map.insert(window_id, find_node_in_roots(roots, window_id).unwrap());
        } else {
            self.overlay_window_map.remove(&window_id);
        }

        if window_type == WindowType::InputMethodFloat {
            self.process_keyboard_change(roots, window_id, calling_window_id);
            return;
        }

        let area_type = if is_system_bar_window(window_type) { AvoidAreaType::System } else { AvoidAreaType::Keyboard };
        for &listener_id in &self.avoid_area_listener_nodes.clone() {
            let avoid_area = self.get_avoid_area_by_type(roots, listener_id, area_type);
            self.update_avoid_area_if_need(&avoid_area, roots, listener_id, area_type);
        }
    }

    pub fn process_keyboard_change(&mut self, roots: &[Arc<Mutex<WindowNode>>], _window_id: u32, calling_window_id: u32) {
        let mut calling_window_id_found = calling_window_id;
        // Find the last keyboard-updated window among listeners
        let last_keyboard_updated_window = self.avoid_area_listener_nodes
            .get(&self.last_keyboard_updated_window_id)
            .map(|_| self.last_keyboard_updated_window_id);

        // If calling window is invalid or not a registered listener, fall back to focused window
        if calling_window_id_found == 0 || !self.avoid_area_listener_nodes.contains(&calling_window_id_found) {
            calling_window_id_found = self.focused_window;
            if !self.avoid_area_listener_nodes.contains(&calling_window_id_found) {
                calling_window_id_found = 0;
            }
        }

        if let Some(prev_id) = last_keyboard_updated_window {
            if prev_id != calling_window_id_found {
                if let Some(prev_node_arc) = find_node_in_roots(roots, prev_id) {
                    let prev_node = prev_node_arc.lock().unwrap();
                    let prev_mode = prev_node.property.mode;
                    if [WindowMode::Fullscreen, WindowMode::SplitPrimary, WindowMode::SplitSecondary].contains(&prev_mode) {
                        let avoid_area = self.get_avoid_area_by_type(roots, prev_id, AvoidAreaType::Keyboard);
                        self.update_avoid_area_if_need(&avoid_area, roots, prev_id, AvoidAreaType::Keyboard);
                    }
                }
            }
        }

        if calling_window_id_found == 0 {
            return;
        }

        if let Some(target_node_arc) = find_node_in_roots(roots, calling_window_id_found) {
            let target_mode = target_node_arc.lock().unwrap().property.mode;
            if [WindowMode::Fullscreen, WindowMode::SplitPrimary, WindowMode::SplitSecondary].contains(&target_mode) {
                let avoid_area = self.get_avoid_area_by_type(roots, calling_window_id_found, AvoidAreaType::Keyboard);
                let res = self.update_avoid_area_if_need(&avoid_area, roots, calling_window_id_found, AvoidAreaType::Keyboard);
                if res {
                    self.last_keyboard_updated_window_id = calling_window_id_found;
                }
            }
        }
    }

    fn update_overlay_window_if_need(&mut self, roots: &[Arc<Mutex<WindowNode>>], window_id: u32) {
        let node_arc = match find_node_in_roots(roots, window_id) {
            Some(n) => n,
            None => return,
        };
        let node = node_arc.lock().unwrap();
        if is_overlay_window(node.property.type_) && node.property.gravity == WindowGravity::Bottom {
            let area_type = if is_system_bar_window(node.property.type_) { AvoidAreaType::System } else { AvoidAreaType::Keyboard };
            for &listener_id in &self.avoid_area_listener_nodes.clone() {
                let avoid_area = self.get_avoid_area_by_type(roots, listener_id, area_type);
                let res = self.update_avoid_area_if_need(&avoid_area, roots, listener_id, area_type);
                if area_type == AvoidAreaType::Keyboard && res {
                    self.last_keyboard_updated_window_id = listener_id;
                }
            }
        } else {
            if self.avoid_area_listener_nodes.contains(&window_id) {
                let all_types = [AvoidAreaType::System, AvoidAreaType::Keyboard, AvoidAreaType::Cutout];
                for &area_type in &all_types {
                    let avoid_area = self.get_avoid_area_by_type(roots, window_id, area_type);
                    let res = self.update_avoid_area_if_need(&avoid_area, roots, window_id, area_type);
                    if area_type == AvoidAreaType::Keyboard && res {
                        self.last_keyboard_updated_window_id = window_id;
                    }
                }
            }
        }
    }

    fn update_avoid_area_if_need(&mut self, new_area: &AvoidArea, roots: &[Arc<Mutex<WindowNode>>], window_id: u32, area_type: AvoidAreaType) -> bool {
        if let Some(node_arc) = find_node_in_roots(roots, window_id) {
            let node = node_arc.lock().unwrap();
            if !node.current_visibility {
                return false;
            }
        } else {
            return false;
        }

        let need_update = match self.last_updated_avoid_area.get(&window_id) {
            Some(inner) => match inner.get(&area_type) {
                Some(old_area) => old_area != new_area,
                None => !new_area.is_empty(),
            },
            None => !new_area.is_empty(),
        };

        if need_update {
            self.last_updated_avoid_area.entry(window_id).or_default().insert(area_type, new_area.clone());
            if let Some(ref update_fn) = self.avoid_area_update_fn {
                update_fn(window_id, area_type, new_area.clone());
            }
        }
        need_update
    }

    fn get_avoid_area_system_type(&self, roots: &[Arc<Mutex<WindowNode>>], window_id: u32) -> AvoidArea {
        let mut avoid_area = AvoidArea::default();
        for (&overlay_id, overlay_node_arc) in &self.overlay_window_map {
            if let Ok(overlay_node) = overlay_node_arc.lock() {
                if overlay_node.property.type_ == WindowType::SystemBar || overlay_node.property.type_ == WindowType::NavigationBar {
                    if let Some((overlay_rect, pos_type)) = self.calculate_overlay_rect(roots, window_id, overlay_id) {
                        set_avoid_area_rect(&mut avoid_area, &overlay_rect, pos_type);
                    }
                }
            }
        }
        avoid_area
    }

    fn get_avoid_area_keyboard_type(&self, roots: &[Arc<Mutex<WindowNode>>], window_id: u32) -> AvoidArea {
        let mut avoid_area = AvoidArea::default();
        for (&overlay_id, overlay_node_arc) in &self.overlay_window_map {
            if let Ok(overlay_node) = overlay_node_arc.lock() {
                if overlay_node.property.type_ == WindowType::InputMethodFloat {
                    let calling_window_id = overlay_node.calling_window.unwrap_or(0);
                    if calling_window_id != window_id && self.focused_window != window_id {
                        continue;
                    }
                    if let Some((overlay_rect, pos_type)) = self.calculate_overlay_rect(roots, window_id, overlay_id) {
                        set_avoid_area_rect(&mut avoid_area, &overlay_rect, pos_type);
                        return avoid_area;
                    }
                }
            }
        }
        avoid_area
    }

    fn calculate_overlay_rect(&self, roots: &[Arc<Mutex<WindowNode>>], window_id: u32, overlay_id: u32) -> Option<(Rect, AvoidPosType)> {
        if window_id == overlay_id {
            return None;
        }
        let node_arc = find_node_in_roots(roots, window_id)?;
        let overlay_node_arc = find_node_in_roots(roots, overlay_id)?;
        let node = node_arc.lock().unwrap();
        let overlay_node = overlay_node_arc.lock().unwrap();
        let node_rect = node.get_rect();
        let overlay_rect = overlay_node.get_rect();
        let overlap = get_overlap(&overlay_rect, &node_rect, node_rect.x, node_rect.y);
        let pos_type = get_avoid_pos_type(&node_rect, &overlap);
        Some((overlap, pos_type))
    }
}
