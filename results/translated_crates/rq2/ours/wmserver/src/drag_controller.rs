use crate::{Rect, WindowProperty, WindowSizeChangeReason};
use crate::window_node::{WindowNode, WindowRoot};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::input_manager_adapter;
use crate::rs_adapter;
use crate::display_group_controller::get_global_display_info;

// ---------------------------------------------------------------------------
// Pointer event representation
// ---------------------------------------------------------------------------
#[derive(Debug, Clone)]
pub struct PointerEvent {
    pub target_display_id: u64,
    pub pos_x: i32,
    pub pos_y: i32,
    pub pointer_id: i32,
    pub source_type: i32,
    pub action: i32,
}

// Constants mirroring C++ MIN_FLOATING_WIDTH / MIN_FLOATING_HEIGHT
const MIN_FLOATING_WIDTH: u32 = 320;
const MIN_FLOATING_HEIGHT: u32 = 240;

// C++ WINDOW_TITLE_BAR_HEIGHT from wm_common_inner.h
const WINDOW_TITLE_BAR_HEIGHT: u32 = 48;

// ---------------------------------------------------------------------------
// Drag types
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragType {
    Undefined = 0,
    Move = 1,
    Left = 2,
    Right = 3,
    Bottom = 4,
    Corner = 5,
}

pub const ACTION_UPDATE_RECT: u32 = 1;

// ---------------------------------------------------------------------------
// MoveDragProperty  —  tracks the initial state at drag/move start
// ---------------------------------------------------------------------------
#[derive(Debug, Clone)]
pub struct MoveDragProperty {
    pub start_point_rect: Rect,
    pub start_point_pos_x: i32,
    pub start_point_pos_y: i32,
    pub drag_type: DragType,
    pub target_display_id: u64,
    pub start_pointer_id: i32,
    pub source_type: i32,
    pub start_drag_flag: bool,
    pub start_move_flag: bool,
    /// C++ startRectExceptCorner_ – the rect excluding corner hot zones
    pub start_rect_except_corner: Rect,
    /// C++ startRectExceptFrame_ – the rect excluding frame hot zones
    pub start_rect_except_frame: Rect,
}

impl Default for MoveDragProperty {
    fn default() -> Self {
        MoveDragProperty {
            start_point_rect: Rect::new(0, 0, 0, 0),
            start_point_pos_x: 0,
            start_point_pos_y: 0,
            drag_type: DragType::Undefined,
            target_display_id: 0,
            start_pointer_id: -1,
            source_type: 0,
            start_drag_flag: false,
            start_move_flag: false,
            start_rect_except_corner: Rect::new(0, 0, 0, 0),
            start_rect_except_frame: Rect::new(0, 0, 0, 0),
        }
    }
}

// ---------------------------------------------------------------------------
// Vsync station – stores a callback to be invoked on each vsync.
// Real implementation uses RS vsync subscription via FFI.
// ---------------------------------------------------------------------------
pub struct VsyncStation {
    vsync_fn: Option<Arc<dyn Fn(i64) + Send + Sync>>,
    immediate: bool,
    surface_node_id: u64,
}

impl VsyncStation {
    pub fn new() -> Self {
        VsyncStation { vsync_fn: None, immediate: false, surface_node_id: 0 }
    }

    pub fn set_immediate(&mut self, immediate: bool) {
        self.immediate = immediate;
    }

    /// Register the callback that will be invoked on vsync.
    pub fn register_vsync_callback(&mut self, callback: Arc<dyn Fn(i64) + Send + Sync>) {
        self.vsync_fn = Some(callback);
    }

    /// Request a vsync; if immediate mode, fire immediately.
    /// If a surface_node_id is set, request a real vsync via RS adapter.
    pub fn request_vsync(&mut self) {
        if self.immediate {
            self.trigger_vsync(0);
            return;
        }
        if let Some(ref callback) = self.vsync_fn {
            let cb = callback.clone();
            if self.surface_node_id != 0 {
                // Use RS vsync for real rendering.
                let id = self.surface_node_id;
                let callback_box: rs_adapter::VsyncOnceCallback = Box::new(move |timestamp| {
                    cb(timestamp);
                });
                rs_adapter::request_vsync(id, callback_box);
            } else {
                // No surface node; fire synchronously on this thread.
                cb(0);
            }
        }
    }

    /// Called by the platform (or test) when a vsync occurs.
    pub fn trigger_vsync(&mut self, timestamp: i64) {
        if let Some(ref f) = self.vsync_fn {
            f(timestamp);
        }
    }
}

// ---------------------------------------------------------------------------
// DragController
// ---------------------------------------------------------------------------
pub struct DragController {
    window_root: Arc<Mutex<WindowRoot>>,
    hit_window_id: u32,
    move_drag_controller: Option<Arc<Mutex<MoveDragController>>>,
    property_update_notifier: Option<Arc<dyn Fn(u32) + Send + Sync>>,
}

impl DragController {
    pub fn new(root: Arc<Mutex<WindowRoot>>) -> Self {
        DragController {
            window_root: root,
            hit_window_id: 0,
            move_drag_controller: None,
            property_update_notifier: None,
        }
    }

    pub fn set_move_drag_controller(&mut self, ctrl: Arc<Mutex<MoveDragController>>) {
        if let Some(ref cb) = self.property_update_notifier {
            ctrl.lock().unwrap().state.lock().unwrap().rect_applied_callback = Some(cb.clone());
        }
        self.move_drag_controller = Some(ctrl);
    }

    pub fn set_property_update_notifier(&mut self, notifier: Arc<dyn Fn(u32) + Send + Sync>) {
        self.property_update_notifier = Some(notifier.clone());
    }

    pub fn start_drag(&mut self, window_id: u32) {
        let root_lock = self.window_root.lock().unwrap();
        let drag_node = match root_lock.window_map.get(&window_id) {
            Some(node) => node.clone(),
            None => {
                eprintln!("drag_controller: drag window not found {}", window_id);
                return;
            }
        };
        let drag_node_lock = drag_node.lock().unwrap();
        let display_id = drag_node_lock.display_id;
        let drag_rect = drag_node_lock.get_rect();
        let point_x = drag_rect.x + (drag_rect.width as i32) / 2;
        let point_y = drag_rect.y + (drag_rect.height as i32) / 2;
        drop(drag_node_lock);
        drop(root_lock);

        let hit_window = self.get_hit_window(display_id, point_x, point_y);
        if hit_window.is_none() {
            eprintln!("drag_controller: no hit window at ({},{})", point_x, point_y);
            return;
        }
        let hit_window = hit_window.unwrap();
        let hit_id;
        {
            let hit_lock = hit_window.lock().unwrap();
            hit_id = hit_lock.id;
            eprintln!("drag_controller: DRAG_EVENT_IN window={}", hit_id);
        }
        self.hit_window_id = hit_id;

        // 4. register input listener for move/drag
        if let Some(ref ctrl) = self.move_drag_controller {
            input_manager_adapter::register_move_drag_listener(ctrl.clone());
        }
    }

    pub fn finish_drag(&mut self, window_id: u32) {
        let root_lock = self.window_root.lock().unwrap();
        if self.hit_window_id == 0 {
            return;
        }
        let _hit_node = match root_lock.window_map.get(&self.hit_window_id) {
            Some(n) => n.clone(),
            None => return,
        };
        eprintln!("drag_controller: DRAG_EVENT_END window={}", self.hit_window_id);
        self.hit_window_id = 0;
        drop(root_lock);
        input_manager_adapter::unregister_move_drag_listener();
    }

    fn get_hit_window(&self, display_id: u64, px: i32, py: i32) -> Option<Arc<Mutex<WindowNode>>> {
        let root = self.window_root.lock().unwrap();
        for (_id, node) in root.window_map.iter() {
            let node_lock = node.lock().unwrap();
            if node_lock.display_id == display_id && node_lock.get_rect().contains_point(px, py) {
                return Some(node.clone());
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// MoveDragController
// ---------------------------------------------------------------------------

struct MoveDragState {
    window_root: Option<Arc<Mutex<WindowRoot>>>,
    window_property: Option<WindowProperty>,
    move_drag_property: Option<MoveDragProperty>,
    active_window_id: u32,
    move_event: Option<()>,
    input_listener_registered: bool,
    vsync_station: VsyncStation,
    limit_rect_map: HashMap<u64, Rect>,
    pending_rect: Option<(Rect, WindowSizeChangeReason)>,
    rect_applied_callback: Option<Arc<dyn Fn(u32) + Send + Sync>>,
    surface_node_id: u64,
}

impl MoveDragState {
    fn new() -> Self {
        MoveDragState {
            window_root: None,
            window_property: None,
            move_drag_property: None,
            active_window_id: 0,
            move_event: None,
            input_listener_registered: false,
            vsync_station: VsyncStation::new(),
            limit_rect_map: HashMap::new(),
            pending_rect: None,
            rect_applied_callback: None,
            surface_node_id: 0,
        }
    }

    fn reset_move_or_drag_state(&mut self) {
        self.move_drag_property = None;
        self.window_property = None;
        self.active_window_id = 0;
        self.move_event = None;
        self.input_listener_registered = false;
        self.pending_rect = None;
    }

    fn on_receive_vsync(&mut self, _time_stamp: i64) {
        if let Some((rect, reason)) = self.pending_rect.take() {
            self.apply_rect_to_window(rect, reason);
        }
    }

    fn apply_rect_to_window(&self, rect: Rect, reason: WindowSizeChangeReason) {
        if let (Some(ref root), Some(ref prop)) = (&self.window_root, &self.window_property) {
            let root_lock = root.lock().unwrap();
            if let Some(node) = root_lock.window_map.get(&prop.id) {
                let mut node_lock = node.lock().unwrap();
                node_lock.set_rect(rect);
                node_lock.size_change_reason = reason;
                if let Some(ref surf) = node_lock.surface_node {
                    surf.set_bounds(rect);
                    surf.commit();
                }
                drop(node_lock);
                drop(root_lock);
                crate::surface::flush_rs_transaction();
                let mut root2 = root.lock().unwrap();
                root2.update_window_node(prop.id, reason);
                if let Some(ref cb) = self.rect_applied_callback {
                    cb(prop.id);
                }
                crate::drag_controller::update_window_property_and_flush(prop, ACTION_UPDATE_RECT, true);
            }
        }
    }

    fn handle_move_event(&mut self, display_id: u64, pos_x: i32, pos_y: i32, point_id: i32, source_type: i32) {
        let prop = match &self.move_drag_property {
            Some(p) => p,
            None => return,
        };
        if !prop.start_move_flag || point_id != prop.start_pointer_id || source_type != prop.source_type {
            return;
        }
        let mut start_point_pos_x = prop.start_point_pos_x;
        let mut start_point_pos_y = prop.start_point_pos_y;
        convert_pointer_pos_to_display_group_pos(prop.target_display_id, &mut start_point_pos_x, &mut start_point_pos_y);
        let mut cur_x = pos_x;
        let mut cur_y = pos_y;
        convert_pointer_pos_to_display_group_pos(display_id, &mut cur_x, &mut cur_y);
        let delta_x = cur_x - start_point_pos_x;
        let delta_y = cur_y - start_point_pos_y;
        let target_x = prop.start_point_rect.x + delta_x;
        let mut target_y = prop.start_point_rect.y + delta_y;
        if let Some(limit) = self.limit_rect_map.get(&display_id) {
            if target_y < limit.y {
                target_y = limit.y;
            }
        }
        let new_rect = Rect::new(target_x, target_y, prop.start_point_rect.width, prop.start_point_rect.height);
        eprintln!(
            "move_drag: move window {} to ({},{},{},{})",
            self.active_window_id, new_rect.x, new_rect.y, new_rect.width, new_rect.height
        );
        self.pending_rect = Some((new_rect, WindowSizeChangeReason::DragMove));
        self.vsync_station.request_vsync();
    }

    fn handle_drag_event(&mut self, display_id: u64, pos_x: i32, pos_y: i32, point_id: i32, source_type: i32) {
        let prop = match &self.move_drag_property {
            Some(p) => p,
            None => return,
        };
        if !prop.start_drag_flag || point_id != prop.start_pointer_id || source_type != prop.source_type {
            return;
        }
        let mut cur_x = pos_x;
        let mut cur_y = pos_y;
        convert_pointer_pos_to_display_group_pos(display_id, &mut cur_x, &mut cur_y);
        let mut new_rect = prop.start_point_rect;
        self.calculate_new_window_rect(&mut new_rect, display_id, cur_x, cur_y);
        // Validate against title bar height and display bounds (C++ CheckWindowRect)
        let vpr = crate::window_system_effect::get_display_virtual_pixel_ratio(display_id);
        if !self.check_window_rect(display_id, vpr, &new_rect) {
            return;
        }

        eprintln!(
            "move_drag: drag window {} to ({},{},{},{})",
            self.active_window_id, new_rect.x, new_rect.y, new_rect.width, new_rect.height
        );
        self.pending_rect = Some((new_rect, WindowSizeChangeReason::DragResize));
        self.vsync_station.request_vsync();
    }

    /// Calculates new window rect based on drag type and pointer delta, with min size constraints
    /// using display virtual pixel ratio (vpr). This mirrors C++ CalculateNewWindowRect.
    fn calculate_new_window_rect(&self, rect: &mut Rect, display_id: u64, pos_x: i32, pos_y: i32) {
        let prop = match &self.move_drag_property {
            Some(p) => p,
            None => return,
        };
        let mut start_pos_x = prop.start_point_pos_x;
        let mut start_pos_y = prop.start_point_pos_y;
        convert_pointer_pos_to_display_group_pos(prop.target_display_id, &mut start_pos_x, &mut start_pos_y);
        let start_rect = prop.start_point_rect;
        let start_rect_except_corner = prop.start_rect_except_corner;
        let start_rect_except_frame = prop.start_rect_except_frame;

        // Get hot zone rect as C++ GetHotZoneRect
        let hot_zone = if (start_pos_x > start_rect_except_corner.x &&
                           start_pos_x < start_rect_except_corner.x + start_rect_except_corner.width as i32) &&
                          (start_pos_y > start_rect_except_corner.y &&
                           start_pos_y < start_rect_except_corner.y + start_rect_except_corner.height as i32)
        {
            start_rect_except_frame // inside central region -> edges
        } else {
            start_rect_except_corner // corners
        };

        let vpr = crate::window_system_effect::get_display_virtual_pixel_ratio(display_id);
        if vpr <= 0.0 {
            return;
        }
        let min_width = (MIN_FLOATING_WIDTH as f32 * vpr) as u32;
        let min_height = (MIN_FLOATING_HEIGHT as f32 * vpr) as u32;

        let mut diff_x = pos_x - start_pos_x;
        let mut diff_y = pos_y - start_pos_y;

        // Horizontal edge detection
        if start_pos_x <= hot_zone.x {
            // left edge
            if diff_x > (start_rect.width as i32 - min_width as i32) {
                diff_x = start_rect.width as i32 - min_width as i32;
            }
            rect.x += diff_x;
            rect.width = (rect.width as i32 - diff_x) as u32;
        } else if start_pos_x >= hot_zone.x + hot_zone.width as i32 {
            // right edge
            if diff_x < 0 && (-diff_x > start_rect.width as i32 - min_width as i32) {
                diff_x = -(start_rect.width as i32 - min_width as i32);
            }
            rect.width = (rect.width as i32 + diff_x) as u32;
        }

        // Vertical edge detection
        if start_pos_y <= hot_zone.y {
            // top edge
            if diff_y > (start_rect.height as i32 - min_height as i32) {
                diff_y = start_rect.height as i32 - min_height as i32;
            }
            rect.y += diff_y;
            rect.height = (rect.height as i32 - diff_y) as u32;
        } else if start_pos_y >= hot_zone.y + hot_zone.height as i32 {
            // bottom edge
            if diff_y < 0 && (-diff_y > start_rect.height as i32 - min_height as i32) {
                diff_y = -(start_rect.height as i32 - min_height as i32);
            }
            rect.height = (rect.height as i32 + diff_y) as u32;
        }
    }

    fn check_window_rect(&self, display_id: u64, vpr: f32, rect: &Rect) -> bool {
        let title_bar_height = (WINDOW_TITLE_BAR_HEIGHT as f32 * vpr) as i32;
        let limit_rect = match self.limit_rect_map.get(&display_id) {
            Some(r) => r,
            None => return true, // no limit rect, allow (C++ returns true if limitRect empty or vpr near zero)
        };
        if limit_rect.width == 0 || limit_rect.height == 0 {
            return true;
        }
        // C++ CheckWindowRect: ensure at least titleBarHeight visible on each side.
        if rect.x > (limit_rect.x + limit_rect.width as i32 - title_bar_height)
            || (rect.x + (rect.width as i32)) < (limit_rect.x + title_bar_height)
            || rect.y < limit_rect.y
            || rect.y > (limit_rect.y + limit_rect.height as i32 - title_bar_height)
        {
            eprintln!(
                "move_drag: Invalid window rect, id: {}, rect: [{}, {}, {}, {}]",
                self.active_window_id, rect.x, rect.y, rect.width, rect.height
            );
            return false;
        }
        true
    }
}

pub struct MoveDragController {
    state: Arc<Mutex<MoveDragState>>,
}

impl MoveDragController {
    pub fn new() -> Self {
        MoveDragController {
            state: Arc::new(Mutex::new(MoveDragState::new())),
        }
    }

    pub fn set_window_root(&mut self, root: Arc<Mutex<WindowRoot>>) {
        let mut s = self.state.lock().unwrap();
        s.window_root = Some(root);
    }

    pub fn init_vsync(&self) {
        let state_clone = Arc::downgrade(&self.state);
        let callback: Arc<dyn Fn(i64) + Send + Sync> = Arc::new(move |timestamp: i64| {
            if let Some(state_arc) = state_clone.upgrade() {
                let mut s = state_arc.lock().unwrap();
                s.on_receive_vsync(timestamp);
            }
        });
        let mut s = self.state.lock().unwrap();
        s.vsync_station.register_vsync_callback(callback);
    }

    pub fn stop(&mut self) {
        let mut s = self.state.lock().unwrap();
        s.input_listener_registered = false;
        s.reset_move_or_drag_state();
    }

    pub fn handle_ready_to_move_or_drag(
        &mut self,
        window_id: u32,
        window_property: WindowProperty,
        move_drag_property: MoveDragProperty,
    ) {
        let surface_node_id = {
            let s = self.state.lock().unwrap();
            if let Some(ref root) = s.window_root {
                let root_lock = root.lock().unwrap();
                if !root_lock.window_map.contains_key(&window_id) {
                    eprintln!("move_drag: window {} not found in root", window_id);
                    return;
                }
                let mut id = 0;
                if let Some(node_arc) = root_lock.window_map.get(&window_id) {
                    if let Ok(node) = node_arc.lock() {
                        id = node.surface_node.as_ref().map(|sn| sn.get_id()).unwrap_or(0);
                    }
                }
                id
            } else {
                eprintln!("move_drag: window_root not set");
                return;
            }
        };
        if move_drag_property.drag_type == DragType::Undefined {
            eprintln!("move_drag: invalid drag type");
            return;
        }
        let mut s = self.state.lock().unwrap();
        s.active_window_id = window_id;
        s.window_property = Some(window_property);
        s.move_drag_property = Some(move_drag_property);
        s.vsync_station.surface_node_id = surface_node_id;
    }

    pub fn handle_end_up_moving_or_dragging(&mut self, window_id: u32) {
        let mut s = self.state.lock().unwrap();
        if s.active_window_id != window_id {
            return;
        }
        s.reset_move_or_drag_state();
    }

    pub fn handle_window_removed_or_destroyed(&mut self, window_id: u32) {
        let mut s = self.state.lock().unwrap();
        if s.active_window_id == window_id {
            s.reset_move_or_drag_state();
        }
    }

    pub fn consume_pointer_event(&self, event: &PointerEvent) {
        let mut s = self.state.lock().unwrap();
        if let Some(ref prop) = s.move_drag_property {
            // Only process MOVE action for move/drag updates.
            if prop.start_move_flag {
                s.handle_move_event(event.target_display_id, event.pos_x, event.pos_y, event.pointer_id, event.source_type);
            } else if prop.start_drag_flag {
                s.handle_drag_event(event.target_display_id, event.pos_x, event.pos_y, event.pointer_id, event.source_type);
            }
        }
    }

    pub fn handle_display_limit_rect_change(&mut self, limit_rect_map: HashMap<u64, Rect>) {
        let mut s = self.state.lock().unwrap();
        s.limit_rect_map = limit_rect_map;
    }

    pub fn get_active_window_id(&self) -> u32 {
        self.state.lock().unwrap().active_window_id
    }

    pub fn get_hot_zone_rect(&self) -> Option<Rect> {
        let s = self.state.lock().unwrap();
        let prop = s.move_drag_property.as_ref()?;
        let start_pos_x = prop.start_point_pos_x;
        let start_pos_y = prop.start_point_pos_y;
        let start_rect_except_corner = prop.start_rect_except_corner;
        let start_rect_except_frame = prop.start_rect_except_frame;
        if (start_pos_x > start_rect_except_corner.x &&
            start_pos_x < start_rect_except_corner.x + start_rect_except_corner.width as i32) &&
           (start_pos_y > start_rect_except_corner.y &&
            start_pos_y < start_rect_except_corner.y + start_rect_except_corner.height as i32)
        {
            Some(start_rect_except_frame)
        } else {
            Some(start_rect_except_corner)
        }
    }
}

// ---------------------------------------------------------------------------
// Global update helper (stub)
// ---------------------------------------------------------------------------
pub fn update_window_property_and_flush(_property: &WindowProperty, _action: u32, _is_from_move_drag: bool) {
    eprintln!("drag_controller: update_property called (stub)");
}



/// C++ ConvertPointerPosToDisplayGroupPos: adjust pointer coordinates by display group offset.
fn convert_pointer_pos_to_display_group_pos(display_id: u64, x: &mut i32, y: &mut i32) {
    if let Some(info) = get_global_display_info(display_id) {
        let rect = info.rect;
        *x += rect.x;
        *y += rect.y;
    }
}
