// Do not re-export crate items to avoid ambiguity.
use crate::{
    WMError, WindowMode, WindowType, Rect, WindowProperty, Transform, WindowSizeChangeReason,
    SystemBarProperty, SurfaceNodeHandle, Orientation, set_surface_visible, FocusChangeInfo, FocusAppInfo,
};
use crate::agent::VisibilityState;
use crate::avoid_area::{AvoidArea, AvoidAreaType, AvoidControlType};
use crate::minimize_app::MinimizeApp;
use crate::agent::WindowManagerAgentController;
use crate::display_group_controller::{DisplayGroupController, DisplayStateChangeType, SysBarTint, get_global_display_info};
use crate::display_manager;
use crate::system_bar_tint;
use crate::visibility_change;
use crate::rs_adapter::set_focus_app_info;
use crate::token_adapter::update_focus_status as token_update_focus_status;
use crate::window_system_effect::set_window_shadow;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use crate::KeyEvent;

// Global guard for animation task count, mirroring RemoteAnimation::IsAnimationFirst
pub static ANIMATION_FIRST: AtomicBool = AtomicBool::new(false);

// Brightness constants and priorities
pub const UNDEFINED_BRIGHTNESS: f32 = -1.0;
pub const KEYGUARD_PRIORITY: i32 = 114;
pub const STATUS_BAR_PRIORITY: i32 = 100;
pub const NAVIGATION_BAR_PRIORITY: i32 = 113;
pub const INPUT_METHOD_PRIORITY: i32 = 108;
pub const PANEL_PRIORITY: i32 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowState {
    Hidden,
    HideAnimationPlaying,
    HideAnimationDone,
    ShowAnimationPlaying,
    ShowAnimationDone,
    Shown,
    StartedCreated,
}

// ---------- LocalVisibilityState (internal) ----------

pub enum LocalVisibilityState {
    Unknown,
    Shown,
    Hidden,
}

extern "C" {
    fn set_surface_background_color(node_id: u64, color: u32) -> i32;
}

// ---------- SurfaceNodeHandle stubs ----------

impl SurfaceNodeHandle {
    pub fn set_frame_gravity(&self, _gravity: crate::Gravity) {}
    pub fn set_corner_radius(&self, _radius: f32) {}
    pub fn set_shadow_elevation(&self, _elevation: f32) {}
    pub fn set_shadow_radius(&self, _radius: f32) {}
    pub fn set_shadow_alpha(&self, _alpha: f32) {}
    pub fn set_shadow_color(&self, _color: u32) {}
    pub fn set_shadow_offset_x(&self, _x: f32) {}
    pub fn set_shadow_offset_y(&self, _y: f32) {}
    pub fn set_position_z(&mut self, _z: i32) {}
    pub fn set_buffer_available_callback(&self, _cb: Box<dyn FnOnce() + Send>) {}
    pub fn set_pivot_x(&self, _x: f32) {}
    pub fn set_pivot_y(&self, _y: f32) {}
    pub fn set_scale_x(&self, _sx: f32) {}
    pub fn set_scale_y(&self, _sy: f32) {}
    pub fn set_translate_x(&self, _tx: f32) {}
    pub fn set_translate_y(&self, _ty: f32) {}
    pub fn set_translate_z(&self, _tz: f32) {}
    pub fn dispatch_key_event(&self, _key_code: i32) {}
    pub fn set_rotation_x(&self, _rx: f32) {}
    pub fn set_rotation_y(&self, _ry: f32) {}
    pub fn set_rotation(&self, _r: f32) {}
    pub fn get_id(&self) -> u64 { self.id }
    pub fn set_visible(&self, visible: bool) {
        unsafe { set_surface_visible(self.id, visible); }
    }
    pub fn set_background_color(&self, color: u32) {
        unsafe { set_surface_background_color(self.id, color); }
    }
    pub fn update_avoid_area(&self, _area: &AvoidArea, _area_type: AvoidAreaType) {
        // TODO: implement actual avoid area update notification to window client
    }
    pub fn set_bounds(&self, rect: crate::Rect) {
        crate::rs_adapter::surface_node_set_bounds(self.id, rect.x, rect.y, rect.width, rect.height);
    }
    pub fn update_occupied_area_and_rect(&self, occupied: crate::Rect, rect: crate::Rect) {
        eprintln!("[SurfaceNodeHandle] update_occupied_area_and_rect {:?} {:?}", occupied, rect);
        // TODO: IPC to client
    }
    pub fn add_child(&self, _child: &SurfaceNodeHandle, _index: i32) {}
    pub fn remove_child(&self, _child: &SurfaceNodeHandle) {}
    pub fn remove_from_rs_tree(&self) {
        eprintln!("[SurfaceNodeHandle] remove_from_rs_tree stub");
        // TODO: call RS RemoveFromTree
    }
    pub fn add_to_rs_tree(&self, _display_id: u64) {
        eprintln!("[SurfaceNodeHandle] add_to_rs_tree display {} stub", _display_id);
    }
}


// ---------- WindowNode ----------

pub struct WindowNode {
    pub id: u32,
    pub surface_node: Option<SurfaceNodeHandle>,
    pub property: crate::WindowProperty,
    pub state: WindowState,
    pub parent: Option<Arc<Mutex<WindowNode>>>,
    pub children: Vec<Arc<Mutex<WindowNode>>>,
    pub is_focused: bool,
    pub is_active: bool,
    pub visibility_state: LocalVisibilityState,
    pub starting_window_shown: bool,
    pub api_compatible_version: u32,
    pub current_visibility: bool,
    pub is_starting_window: bool,
    pub is_app_crash: bool,
    pub leash_surface: Option<SurfaceNodeHandle>,
    pub starting_surface: Option<SurfaceNodeHandle>,
    pub ability_token: Option<u32>,
    pub window_token_raw: Option<usize>,
    pub first_frame_available: bool,
    pub starting_win_surface_node: Option<SurfaceNodeHandle>,
    pub display_id: u64,
    pub animate_flag: bool,
    pub origin_rect: Option<Rect>,
    pub size_change_reason: WindowSizeChangeReason,
    pub requested_visibility: bool,
    pub touch_hot_areas: Vec<Rect>,
    pub pointer_hot_areas: Vec<Rect>,
    pub request_rect: Option<Rect>,
    pub transform: Transform,
    pub zoom_transform: Transform,
    pub zoom_on: bool,
    pub requested_orientation: crate::Orientation,
    pub dialog_calling_window_id: Option<u32>,
    pub calling_window: Option<u32>,
    pub input_event_calling_pid: u32,
    pub calling_pid: u32,
    pub pid: u32,
    pub uid: u32,
    pub bundle_name: String,
    pub ability_name: String,
    pub animation_task_count: i32,
    pub deferred_destroy_task: Option<Box<dyn FnOnce() + Send>>,
    pub destroy_only_self: bool,
    pub destroy_task: Option<Arc<dyn Fn() + Send + Sync>>,
    pub occlusion_state: VisibilityState,
    pub priority: i32,
    pub layer: i32,
    pub is_showing_on_multi_displays: bool,
    pub showing_displays: Vec<u64>,
}

impl WindowNode {
    pub fn add_death_recipient(&self) -> WMError { WMError::OK }

    pub fn get_input_event_calling_pid(&self) -> u32 { self.input_event_calling_pid }
    pub fn set_input_event_calling_pid(&mut self, pid: u32) { self.input_event_calling_pid = pid; }

    pub fn get_zoom_transform(&self) -> Transform { self.zoom_transform }
    pub fn set_zoom_transform(&mut self, t: Transform) { self.zoom_transform = t; }
    pub fn surface_node_or_leash(&self) -> Option<&SurfaceNodeHandle> {
        self.surface_node.as_ref().or(self.leash_surface.as_ref())
    }
    pub fn update_zoom_transform(&mut self, trans: &Transform, is_display_zoom_on: bool) {
        self.zoom_transform = *trans;
        self.zoom_on = is_display_zoom_on;
        crate::token_adapter::update_zoom_transform(self.id, trans, is_display_zoom_on);
    }

    pub fn draw_image(&self, pixel_map: &crate::PixelMap) {
        if let Some(ref surface_node) = self.surface_node {
            surface_node.set_pixel_map(pixel_map);
        }
    }

    pub fn new(id: u32, property: WindowProperty) -> Self {
        WindowNode {
            id,
            surface_node: None,
            property,
            state: WindowState::Hidden,
            parent: None,
            children: Vec::new(),
            is_focused: false,
            is_active: false,
            visibility_state: LocalVisibilityState::Hidden,
            starting_window_shown: false,
            api_compatible_version: 0,
            current_visibility: false,
            is_starting_window: false,
            is_app_crash: false,
            leash_surface: None,
            starting_surface: None,
            ability_token: None,
            window_token_raw: None,
            first_frame_available: false,
            starting_win_surface_node: None,
            display_id: 0,
            animate_flag: false,
            origin_rect: None,
            size_change_reason: WindowSizeChangeReason::Resize,
            requested_visibility: false,
            touch_hot_areas: Vec::new(),
            pointer_hot_areas: Vec::new(),
            request_rect: None,
            dialog_calling_window_id: None,
            transform: Transform {
                pivot_x: 0.0, pivot_y: 0.0, scale_x: 1.0, scale_y: 1.0,
                translate_x: 0.0, translate_y: 0.0, translate_z: 0.0,
                rotation: 0.0, rotation_x: 0.0, rotation_y: 0.0,
            },
            zoom_transform: Transform {
                pivot_x: 0.0, pivot_y: 0.0, scale_x: 1.0, scale_y: 1.0,
                translate_x: 0.0, translate_y: 0.0, translate_z: 0.0,
                rotation: 0.0, rotation_x: 0.0, rotation_y: 0.0,
            },
            zoom_on: false,
            requested_orientation: crate::Orientation::Unspecified,
            calling_window: None,
            input_event_calling_pid: 0,
            calling_pid: 0,
            pid: 0,
            uid: 0,
            bundle_name: String::new(),
            ability_name: String::new(),
            animation_task_count: 0,
            deferred_destroy_task: None,
            destroy_only_self: true,
            destroy_task: None,
            occlusion_state: VisibilityState::FullyVisible,
            priority: 0,
            layer: 0,
            is_showing_on_multi_displays: false,
            showing_displays: Vec::new(),
        }
    }

    pub fn set_focusable(&mut self, focusable: bool) { self.property.focusable = focusable; }
    pub fn set_touchable(&mut self, touchable: bool) { self.property.touchable = touchable; }
    pub fn get_rect(&self) -> Rect { self.property.rect }
    pub fn set_rect(&mut self, rect: Rect) { self.property.rect = rect; }

    /// Placeholder for C++ windowToken->NotifyDestroy().
    pub fn notify_destroy(&self) {
        eprintln!("[WindowNode] notify_destroy for window id={}", self.id);
    }

    pub fn is_system_window(type_: WindowType) -> bool {
        // C++ IsSystemWindow returns true for any type in
        // BELOW_APP_SYSTEM_WINDOW   [2000,2099]
        // ABOVE_APP_SYSTEM_WINDOW  [2100,2499]
        // SYSTEM_SUB_WINDOW        [2500,2599]
        let v = type_ as u32;
        (v >= 2000 && v <= 2099) || (v >= 2100 && v <= 2499) || (v >= 2500 && v <= 2599)
    }

    pub fn transition_to(&mut self, target: WindowState) -> Result<(), WMError> {
        if Self::is_system_window(self.property.type_) {
            eprintln!("debug: Skip state transition for system window");
            return Ok(());
        }
        self.state = target;
        Ok(())
    }

    pub fn is_shown_or_showing(&self) -> bool {
        matches!(self.state,
            WindowState::ShowAnimationPlaying |
            WindowState::ShowAnimationDone |
            WindowState::Shown
        )
    }

    pub fn is_hidden_or_hiding(&self) -> bool {
        matches!(self.state,
            WindowState::Hidden |
            WindowState::HideAnimationPlaying |
            WindowState::HideAnimationDone
        )
    }

    pub fn update_animation_task_count(&mut self, is_add: bool) {
        if !ANIMATION_FIRST.load(Ordering::Relaxed) {
            return;
        }
        if is_add {
            self.animation_task_count += 1;
        } else {
            self.animation_task_count -= 1;
        }
    }

    pub fn set_destroy_task_param(&mut self, only_self: bool) {
        self.destroy_only_self = self.destroy_only_self && only_self;
    }

    pub fn get_destroy_task_param(&self) -> bool {
        self.destroy_only_self
    }

    pub fn set_destroy_task(&mut self, task: Option<Arc<dyn Fn() + Send + Sync>>) {
        self.destroy_task = task;
    }

    pub fn get_destroy_task(&self) -> Option<Arc<dyn Fn() + Send + Sync>> {
        if !ANIMATION_FIRST.load(Ordering::Relaxed) {
            return None;
        }
        self.destroy_task.clone()
    }

    pub fn is_fullscreen(&self) -> bool {
        self.property.mode == WindowMode::Fullscreen
    }

    pub fn is_app_window(type_: WindowType) -> bool {
        matches!(type_, WindowType::AppMain | WindowType::AppSub)
    }

    pub fn is_main_window(type_: WindowType) -> bool {
        matches!(type_, WindowType::AppMain)
    }

    pub fn is_system_bar_window(type_: WindowType) -> bool {
        matches!(type_, WindowType::SystemBar | WindowType::NavigationBar)
    }

    pub fn has_system_window_property_overlay(type_: WindowType) -> bool {
        type_ == WindowType::SystemBar || type_ == WindowType::NavigationBar
    }

    pub fn has_flag(&self, flag: u32) -> bool {
        self.property.flags & flag != 0
    }
}

// Helper to map WindowType to a fixed priority, mirroring C++ zorder policy.
fn get_window_priority(type_: WindowType) -> i32 {
    match type_ {
        WindowType::BootAnimation => 0,
        WindowType::FreezeDisplay => 1,
        WindowType::Wallpaper => 2,
        WindowType::Desktop => 3,
        WindowType::AppMain => 10,
        WindowType::AppSub => 11,
        WindowType::SystemBar => KEYGUARD_PRIORITY + 10,
        WindowType::NavigationBar => KEYGUARD_PRIORITY + 10,
        WindowType::Keyguard => KEYGUARD_PRIORITY,
        WindowType::InputMethodFloat => INPUT_METHOD_PRIORITY,
        WindowType::Panel => PANEL_PRIORITY,
        _ => 0,
    }
}

// ---------- WindowNodeContainer ----------

pub struct WindowNodeContainer {
    pub display_id: u64,
    pub root_nodes: Vec<Arc<Mutex<WindowNode>>>,
    pub focused_window: Option<u32>,
    pub active_window: Option<u32>,
    pub avoid_controller: crate::avoid_area::AvoidAreaController,
    pub is_screen_locked: bool,
    pub sys_bar_node_map: HashMap<WindowType, Option<Arc<Mutex<WindowNode>>>>,
    pub sys_bar_tint_map: HashMap<WindowType, crate::display_group_controller::SysBarTint>,
    pub backup_window_ids: Vec<u32>,
    pub backup_window_mode: HashMap<u32, WindowMode>,
    pub layout_mode: Option<WindowMode>,
    pub is_tile_layout: bool,
    z_order: i32,
    pub display_brightness: f32,
    pub brightness_window: Option<u32>,
    pub focused_pid: u32,
    pub brightness_updater: Option<Arc<dyn Fn(u64, f32) + Send + Sync + 'static>>,
    pub agent_controller: Arc<Mutex<crate::agent::WindowManagerAgentController>>,
    pub remove_window_fn: Option<Arc<dyn Fn(u32) + Send + Sync + 'static>>,
    pub restore_window_fn: Option<Arc<dyn Fn(u32, WindowMode) -> bool + Send + Sync + 'static>>,
    parent_weak: Option<Weak<Mutex<WindowRoot>>>,
    pub layout_policy: Option<Box<dyn crate::display_group_controller::LayoutPolicyApi>>,
}

impl WindowNodeContainer {
    pub fn new(display_id: u64, agent_controller: Arc<Mutex<WindowManagerAgentController>>, parent_weak: Option<Weak<Mutex<WindowRoot>>>) -> Self {
        use std::sync::{Arc, Mutex, Weak};
        let mut root_nodes = Vec::with_capacity(3);
        for i in 0..3u32 {
            let id = u32::MAX - 2 + i;
            let property = {
                let mut p = crate::WindowProperty::default();
                p.id = id;
                p
            };
            let mut node = WindowNode::new(id, property);
            node.state = WindowState::Shown;
            node.visibility_state = LocalVisibilityState::Shown;
            root_nodes.push(Arc::new(Mutex::new(node)));
        }
        let avoid_update_fn: Option<Box<dyn Fn(u32, crate::avoid_area::AvoidAreaType, crate::avoid_area::AvoidArea) + Send + 'static>> = parent_weak.clone().map(|weak_root| {
            Box::new(move |window_id: u32, area_type: crate::avoid_area::AvoidAreaType, area: crate::avoid_area::AvoidArea| {
                if let Some(root_arc) = weak_root.upgrade() {
                    let root = root_arc.lock().unwrap();
                    if let Some(node_arc) = root.window_map.get(&window_id).cloned() {
                        let node = node_arc.lock().unwrap();
                        if let Some(ref surface) = node.surface_node {
                            surface.update_avoid_area(&area, area_type);
                        }
                    }
                }
            }) as Box<dyn Fn(u32, crate::avoid_area::AvoidAreaType, crate::avoid_area::AvoidArea) + Send + 'static>
        });
        let remove_fn: Option<Arc<dyn Fn(u32) + Send + Sync + 'static>> = parent_weak.clone().map(|weak_root| {
            let f: Arc<dyn Fn(u32) + Send + Sync> = Arc::new(move |id| {
                if let Some(root_arc) = weak_root.upgrade() {
                    let mut root = root_arc.lock().unwrap();
                    let _ = root.remove_node(id);
                }
            });
            f
        });
        let restore_fn: Option<Arc<dyn Fn(u32, WindowMode) -> bool + Send + Sync + 'static>> = parent_weak.clone().map(move |weak_root| {
            let f: Arc<dyn Fn(u32, WindowMode) -> bool + Send + Sync> = Arc::new(move |id, mode| {
                if let Some(root_arc) = weak_root.upgrade() {
                    let mut root = root_arc.lock().unwrap();
                    let mut property = crate::WindowProperty::default();
                    property.id = id;
                    property.mode = mode;
                    property.type_ = crate::WindowType::AppMain;
                    let node = WindowNode::new(id, property);
                    let node_arc = Arc::new(Mutex::new(node));
                    root.add_node(node_arc, display_id) == WMError::OK
                } else {
                    false
                }
            });
            f
        });
        Self {
            display_id,
            root_nodes,
            focused_window: None,
            active_window: None,
            avoid_controller: crate::avoid_area::AvoidAreaController {
                overlay_window_map: HashMap::new(),
                avoid_area_listener_nodes: HashSet::new(),
                last_updated_avoid_area: HashMap::new(),
                last_keyboard_updated_window_id: 0,
                focused_window: 0,
                forbidding: false,
                avoid_area_update_fn: avoid_update_fn,
            },
            is_screen_locked: false,
            sys_bar_node_map: HashMap::new(),
            sys_bar_tint_map: HashMap::new(),
            backup_window_ids: Vec::new(),
            backup_window_mode: HashMap::new(),
            layout_mode: None,
            is_tile_layout: false,
            z_order: 0,
            display_brightness: UNDEFINED_BRIGHTNESS,
            brightness_window: None,
            focused_pid: 0,
            brightness_updater: None,
            agent_controller,
            remove_window_fn: remove_fn,
            restore_window_fn: restore_fn,
            parent_weak,
            layout_policy: None,
        }
    }

    fn window_pair_restoring_flag(&self) -> Option<Arc<AtomicBool>> {
        let root_arc = self.parent_weak.as_ref()?.upgrade()?;
        let root = root_arc.lock().ok()?;
        let pair = root.display_group_controller.window_pair_map.get(&self.display_id)?;
        Some(pair.get_restoring_flag())
    }

    pub fn get_main_windows(&self) -> Vec<Arc<Mutex<WindowNode>>> {
        let mut result = Vec::new();
        for layer in [1, 2] {
            let root = self.root_nodes[layer].clone();
            let locked = root.lock().unwrap();
            result.extend(locked.children.clone());
        }
        result
    }

    pub fn count_main_floating_windows(&self) -> usize {
        let mut count = 0;
        for root_arc in &self.root_nodes {
            let locked = root_arc.lock().unwrap();
            for child_arc in &locked.children {
                if let Ok(n) = child_arc.lock() {
                    if crate::minimize_app::MinimizeApp::is_main_floating_window(n.property.type_, n.property.mode) {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    pub fn determine_layer(property: &WindowProperty) -> usize {
        match property.type_ {
            crate::WindowType::SystemBar |
            crate::WindowType::NavigationBar |
            crate::WindowType::InputMethodFloat => 2,
            crate::WindowType::AppMain | crate::WindowType::AppSub => 1,
            crate::WindowType::BootAnimation | crate::WindowType::FreezeDisplay => 0,
            _ => 1,
        }
    }

    // Add node to container
    pub fn add_node(&mut self, node: Arc<Mutex<WindowNode>>) -> WMError {
        let layer = {
            let n = node.lock().map_err(|_| WMError::DoNothing);
            if let Err(e) = n { return e; }
            let n = n.unwrap();
            Self::determine_layer(&n.property)
        };
        let root = self.root_nodes[layer].clone();
        {
            let root_guard = root.lock().map_err(|_| WMError::DoNothing);
            if let Err(e) = root_guard { return e; }
            let mut root_guard = root_guard.unwrap();
            root_guard.children.push(node.clone());
        }
        {
            let node_guard = node.lock().map_err(|_| WMError::DoNothing);
            if let Err(e) = node_guard { return e; }
            let mut node_guard = node_guard.unwrap();
            node_guard.parent = Some(root);
        }
        // After insertion, notify avoid area controller
        let window_id = {
            node.lock().map(|n| n.id).unwrap_or(0)
        };
        self.avoid_controller.process_window_change(
            &self.root_nodes,
            window_id,
            crate::avoid_area::AvoidControlType::Add,
        );
        WMError::OK
    }

    pub fn remove_node(&mut self, id: u32) -> WMError {
        // Notify avoid area controller before removal
        self.avoid_controller.process_window_change(
            &self.root_nodes,
            id,
            crate::avoid_area::AvoidControlType::Remove,
        );
        for root in &self.root_nodes {
            let removed = Self::remove_from_children(root, id).unwrap_or(false);
            if removed {
                if self.focused_window == Some(id) { self.focused_window = None; self.avoid_controller.focused_window = 0; }
                if self.active_window == Some(id) { self.active_window = None; }
                return WMError::OK;
            }
        }
        WMError::InvalidParam
    }

    fn remove_from_children(parent_arc: &Arc<Mutex<WindowNode>>, id: u32) -> Result<bool, WMError> {
        let mut parent = parent_arc.lock().map_err(|_| WMError::DoNothing)?;
        if let Some(pos) = parent.children.iter().position(|arc| {
            arc.lock().map(|n| n.id == id).unwrap_or(false)
        }) {
            let removed = parent.children.remove(pos);
            if let Ok(mut rm) = removed.lock() { rm.parent = None; }
            return Ok(true);
        }
        let children = parent.children.clone();
        drop(parent);
        for child_arc in children {
            if Self::remove_from_children(&child_arc, id).unwrap_or(false) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// After add_node has inserted the node and processed avoid area, handle system bar tint/region notifications.
    pub fn post_add_node_system_bar_notifications(
        &mut self,
        node: &Arc<Mutex<WindowNode>>,
        display_id: u64,
        sys_bar_tint_map: &mut HashMap<WindowType, SysBarTint>,
        sys_bar_node_map: &mut HashMap<WindowType, Option<Arc<Mutex<WindowNode>>>>,
        agent_controller: &WindowManagerAgentController,
    ) {
        let window_type = {
            node.lock().unwrap().property.type_
        };
        if window_type == WindowType::SystemBar || window_type == WindowType::NavigationBar {
            sys_bar_node_map.insert(window_type, Some(node.clone()));
            system_bar_tint::notify_if_system_bar_region_changed(
                display_id, sys_bar_tint_map, sys_bar_node_map, agent_controller);
        } else {
            system_bar_tint::notify_if_system_bar_tint_changed(
                self, display_id, self.is_tile_layout, sys_bar_tint_map, agent_controller);
        }
    }

    /// After remove_node has removed the node and processed avoid area, handle system bar map cleanup and notifications.
    pub fn post_remove_node_system_bar_notifications(
        &mut self,
        id: u32,
        display_id: u64,
        window_type: WindowType,
        sys_bar_tint_map: &mut HashMap<WindowType, SysBarTint>,
        sys_bar_node_map: &mut HashMap<WindowType, Option<Arc<Mutex<WindowNode>>>>,
        agent_controller: &WindowManagerAgentController,
    ) {
        if window_type == WindowType::SystemBar || window_type == WindowType::NavigationBar {
            // Clear the node from sys_bar_node_map if it matches the removed id.
            sys_bar_node_map.entry(window_type).and_modify(|opt| {
                if let Some(ref mut arc) = opt {
                    if arc.lock().map(|n| n.id == id).unwrap_or(false) {
                        *opt = None;
                    }
                }
            });
            system_bar_tint::notify_if_system_bar_region_changed(
                display_id, sys_bar_tint_map, sys_bar_node_map, agent_controller);
        } else {
            system_bar_tint::notify_if_system_bar_tint_changed(
                self, display_id, self.is_tile_layout, sys_bar_tint_map, agent_controller);
        }
    }

    pub fn assign_z_order(&self) {
        let mut z = 1;
        for root in &self.root_nodes {
            let children = {
                let root_guard = root.lock().unwrap();
                root_guard.children.clone()
            };
            for child in &children {
                Self::traverse_from_bottom_to_top(child, &mut z);
            }
        }
    }

    fn traverse_from_bottom_to_top(node_arc: &Arc<Mutex<WindowNode>>, z: &mut i32) {
        // Split children into negative and non-negative groups, preserving order.
        let (negative, non_negative) = {
            let node = node_arc.lock().unwrap();
            let mut neg = Vec::new();
            let mut nonneg = Vec::new();
            let mut seen_nonneg = false;
            for child_arc in &node.children {
                let prio = child_arc.lock().map(|c| c.priority).unwrap_or(0);
                if prio < 0 && !seen_nonneg {
                    neg.push(child_arc.clone());
                } else {
                    seen_nonneg = true;
                    nonneg.push(child_arc.clone());
                }
            }
            (neg, nonneg)
        };

        // Process negative-priority children first
        for child_arc in &negative {
            Self::traverse_from_bottom_to_top(child_arc, z);
        }

        // Process this node's own surfaces
        {
            let mut node = node_arc.lock().unwrap();
            if let Some(ref mut leash) = node.leash_surface {
                leash.set_position_z(*z);
                *z += 1;
            }
            if let Some(ref mut surface) = node.surface_node {
                surface.set_position_z(*z);
                node.layer = *z;
                *z += 1;
            }
            if let Some(ref mut starting) = node.starting_win_surface_node {
                starting.set_position_z(*z);
                *z += 1;
            }
            // Consume a z slot even if no surfaces, matching C++ behaviour.
            if node.leash_surface.is_none() && node.surface_node.is_none() && node.starting_win_surface_node.is_none() {
                *z += 1;
            }
        }

        // Process non-negative children
        for child_arc in &non_negative {
            Self::traverse_from_bottom_to_top(child_arc, z);
        }
    }

    /// Mirror C++ UpdateFocusStatus: sets is_focused flag, applies shadow, notifies token/RS/agents.
    pub fn update_focus_status(&mut self, window_id: u32, focused: bool) {
        let node_arc = match self.find_node(window_id) {
            Some(n) => n,
            None => {
                eprintln!("[WindowNodeContainer] cannot find focused window id: {}", window_id);
                return;
            }
        };
        {
            let mut node = node_arc.lock().unwrap();
            node.is_focused = focused;
            // Apply shadow via WindowSystemEffect free function
            let _ = crate::window_system_effect::set_window_shadow(&mut node);
            if node.pid == 0 {
                eprintln!("focused window is starting window, no need notify");
                if focused {
                    self.focused_pid = 0;
                }
                return;
            }

            if focused {
                let focus_node_id = node.surface_node.as_ref().map_or(0, |s| s.get_id());
                let app_info = FocusAppInfo {
                    pid: node.pid,
                    uid: node.uid,
                    bundle_name: node.bundle_name.clone(),
                    ability_name: node.ability_name.clone(),
                    focus_node_id,
                };
                set_focus_app_info(&app_info);
            }

            let token_raw = node.window_token_raw.unwrap_or(0);
            if token_raw != 0 {
                token_update_focus_status(window_id, focused, token_raw);
            }

            if node.ability_token.is_none() {
                eprintln!("AbilityToken is null, window : {}", window_id);
            }

            let focus_change_info = FocusChangeInfo {
                window_id,
                display_id: node.display_id,
                pid: node.pid,
                uid: node.uid,
                window_type: node.property.type_,
                ability_token: node.ability_token.unwrap_or(0),
                bundle_name: node.bundle_name.clone(),
                ability_name: node.ability_name.clone(),
                has_focus: focused,
            };
            // Notify agent controller
            let agent_ctrl = self.agent_controller.lock().unwrap();
            let _ = agent_ctrl.notify_focus_change(&focus_change_info);
        }
    }

    pub fn set_focus_window(&mut self, id: u32) -> WMError {
        if self.focused_window == Some(id) {
            if self.focused_pid == 0 {
                self.update_focus_status(id, true);
            }
            return WMError::DoNothing;
        }
        if let Some(old_id) = self.focused_window {
            self.update_focus_status(old_id, false);
        }
        self.focused_window = Some(id);
        self.avoid_controller.focused_window = id;
        self.update_focus_status(id, true);
        WMError::OK
    }

    pub fn set_active_window(&mut self, id: u32) -> WMError {
        if self.active_window == Some(id) {
            return WMError::OK;
        }
        let target_node = match self.find_node(id) {
            Some(n) => n,
            None => return WMError::InvalidParam,
        };
        if let Some(old_id) = self.active_window {
            if let Some(old_node) = self.find_node(old_id) {
                if let Ok(mut old) = old_node.lock() { old.is_active = false; }
            }
        }
        let is_main = {
            let lock_result = target_node.lock();
            let mut lock = match lock_result {
                Ok(lock) => lock,
                Err(_) => return WMError::DoNothing,
            };
            let is_main = WindowNode::is_main_window(lock.property.type_);
            lock.is_active = true;
            is_main
        };
        self.active_window = Some(id);
        if is_main {
            self.update_brightness(id, false);
        }
        WMError::OK
    }

    pub fn get_brightness_window(&self) -> Option<u32> { self.brightness_window }

    pub fn set_brightness_window(&mut self, id: u32) { self.brightness_window = Some(id); }

    pub fn get_display_brightness(&self) -> f32 { self.display_brightness }

    pub fn set_display_brightness(&mut self, brightness: f32) { self.display_brightness = brightness; }

    pub fn update_brightness(&mut self, window_id: u32, by_removed: bool) {
        let node_opt = self.find_node(window_id);
        if node_opt.is_none() {
            return;
        }
        let node_arc = node_opt.unwrap();
        let node = node_arc.lock().unwrap();
        if !by_removed {
            if !WindowNode::is_app_window(node.property.type_) {
                return;
            }
        }
        let window_brightness = node.property.brightness;
        drop(node);

        if (window_brightness - UNDEFINED_BRIGHTNESS).abs() < f32::EPSILON {
            // restore default brightness
            if let Some(ref updater) = self.brightness_updater {
                updater(self.display_id, UNDEFINED_BRIGHTNESS);
            }
            self.display_brightness = UNDEFINED_BRIGHTNESS;
            self.brightness_window = None;
        } else {
            self.display_brightness = window_brightness;
            if let Some(ref updater) = self.brightness_updater {
                updater(self.display_id, window_brightness);
            }
            self.brightness_window = Some(window_id);
        }
    }

    pub fn get_next_focusable_window(&self, exclude_id: u32) -> Option<Arc<Mutex<WindowNode>>> {
        let mut found_previous = false;
        let mut result = None;
        let mut f = |node_arc: &Arc<Mutex<WindowNode>>| -> bool {
            let node = node_arc.lock().unwrap();
            if found_previous && node.property.focusable && node.current_visibility {
                result = Some(node_arc.clone());
                return true;
            }
            if node.id == exclude_id {
                found_previous = true;
            }
            false
        };
        self.traverse_tree_top_down(&mut f);
        result
    }

    pub fn get_next_active_window(&self, exclude_id: u32) -> Option<Arc<Mutex<WindowNode>>> {
        let current_node = self.find_node(exclude_id)?;
        let cur_type = current_node.lock().unwrap().property.type_;
        if WindowNode::is_system_window(cur_type) {
            if let Some(root) = self.root_nodes.get(1) {
                let root_guard = root.lock().unwrap();
                for child in &root_guard.children {
                    let child_node = child.lock().unwrap();
                    if child_node.property.type_ == WindowType::DockSlide {
                        continue;
                    }
                    return Some(child.clone());
                }
            }
            if let Some(root_below) = self.root_nodes.get(0) {
                let root_below_guard = root_below.lock().unwrap();
                for child in &root_below_guard.children {
                    let child_node = child.lock().unwrap();
                    if child_node.property.type_ == WindowType::Desktop {
                        return Some(child.clone());
                    }
                }
            }
        } else if WindowNode::is_app_window(cur_type) {
            let nodes = self.traverse_container();
            let pos = nodes.iter().position(|arc| Arc::ptr_eq(arc, &current_node))?;
            for i in (pos + 1)..nodes.len() {
                let node = nodes[i].lock().unwrap();
                if node.property.type_ == WindowType::DockSlide || !node.current_visibility {
                    continue;
                }
                return Some(nodes[i].clone());
            }
        }
        None
    }

    pub fn get_focused_window(&self) -> Option<u32> { self.focused_window }
    pub fn get_active_window(&self) -> Option<u32> { self.active_window }

    pub fn find_node(&self, id: u32) -> Option<Arc<Mutex<WindowNode>>> {
        for root_arc in &self.root_nodes {
            if let Some(node) = Self::find_in_children(root_arc, id) {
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
        let children = parent.children.clone();
        drop(parent);
        for child_arc in children {
            if let Some(found) = Self::find_in_children(&child_arc, id) {
                return Some(found);
            }
        }
        None
    }

    pub fn traverse_container(&self) -> Vec<Arc<Mutex<WindowNode>>> {
        let mut result = Vec::new();
        Self::collect_nodes(self, &mut result);
        result
    }

    pub fn traverse_real_nodes(&self) -> Vec<Arc<Mutex<WindowNode>>> {
        self.traverse_container()
    }

    fn collect_nodes(container: &Self, out: &mut Vec<Arc<Mutex<WindowNode>>>) {
        for root in &container.root_nodes {
            Self::collect_node(root, out);
        }
    }

    fn collect_node(node: &Arc<Mutex<WindowNode>>, out: &mut Vec<Arc<Mutex<WindowNode>>>) {
        out.push(node.clone());
        let children = {
            let guard = node.lock().unwrap();
            guard.children.clone()
        };
        for child in &children {
            Self::collect_node(child, out);
        }
    }

    pub fn traverse_tree_top_down(&self, f: &mut dyn FnMut(&Arc<Mutex<WindowNode>>) -> bool) {
        for idx in &[2usize, 1, 0] {
            if let Some(root_arc) = self.root_nodes.get(*idx) {
                let children = {
                    let root = root_arc.lock().unwrap();
                    root.children.clone()
                };
                for child_arc in children.iter().rev() {
                    if Self::traverse_subtree_top_down(child_arc, f) {
                        return;
                    }
                }
            }
        }
    }

    fn traverse_subtree_top_down(node_arc: &Arc<Mutex<WindowNode>>, f: &mut dyn FnMut(&Arc<Mutex<WindowNode>>) -> bool) -> bool {
        let children = {
            let node = node_arc.lock().unwrap();
            node.children.clone()
        };
        let (higher, lower): (Vec<_>, Vec<_>) = children.iter().partition(|c| {
            c.lock().map(|n| n.priority > 0).unwrap_or(false)
        });
        // visit higher-priority children first (reverse order)
        for child_arc in higher.iter().rev() {
            if Self::traverse_subtree_top_down(child_arc, f) {
                return true;
            }
        }
        // visit this node
        if f(node_arc) {
            return true;
        }
        // visit lower-priority children (reverse order)
        for child_arc in lower.iter().rev() {
            if Self::traverse_subtree_top_down(child_arc, f) {
                return true;
            }
        }
        false
    }

    pub fn find_input_method_window_id(&self) -> Option<u32> {
        for root_arc in &self.root_nodes {
            let root = root_arc.lock().unwrap();
            for child_arc in &root.children {
                let child = child_arc.lock().unwrap();
                if child.property.type_ == WindowType::InputMethodFloat {
                    return Some(child.id);
                }
            }
        }
        None
    }

    pub fn raise_input_method_window_priority_if_needed(&mut self, window_id: u32) {
        let node_arc = match self.find_node(window_id) {
            Some(n) => n,
            None => return,
        };
        let node_type = node_arc.lock().unwrap().property.type_;
        if node_type != WindowType::InputMethodFloat {
            return;
        }
        let calling_window_id = node_arc.lock().unwrap().calling_window.unwrap_or(0);
        if self.is_screen_locked {
            // Set priority above keyguard
            node_arc.lock().unwrap().priority = get_window_priority(WindowType::Keyguard) + 2;
        } else {
            let calling_node = if calling_window_id != 0 { self.find_node(calling_window_id) } else { None };
            let mut priority_handled = false;
            if let Some(calling_arc) = calling_node {
                let calling_type = calling_arc.lock().unwrap().property.type_;
                if self.focused_window == Some(calling_window_id) {
                    let calling_priority = get_window_priority(calling_type);
                    let ime_priority = get_window_priority(WindowType::InputMethodFloat);
                    let new_priority = if ime_priority < calling_priority { calling_priority + 1 } else { ime_priority };
                    node_arc.lock().unwrap().priority = new_priority;
                    priority_handled = true;
                }
            }
            // Else check if focused window is panel
            if !priority_handled {
                if let Some(focus_id) = self.focused_window {
                    if let Some(focus_arc) = self.find_node(focus_id) {
                        if focus_arc.lock().unwrap().property.type_ == WindowType::Panel {
                            node_arc.lock().unwrap().priority = get_window_priority(WindowType::Panel) + 1;
                            priority_handled = true;
                        }
                    }
                }
            }
            if !priority_handled {
                // Neither calling window is focused nor a panel is focused; reset to default input method priority
                node_arc.lock().unwrap().priority = get_window_priority(WindowType::InputMethodFloat);
            }
        }
        // After priority change, reassign z order
        self.assign_z_order();
    }

    pub fn get_expect_immersive_property(&self, _display_id: u64) -> HashMap<WindowType, SystemBarProperty> {
        let mut result = HashMap::new();
        result.insert(WindowType::SystemBar, SystemBarProperty {
            background_color: 0xFF000000,
            content_color: 0xFFFFFFFF,
            enable: true,
            enable_animation: false,
            setting_flag: 0,
        });
        result.insert(WindowType::NavigationBar, SystemBarProperty {
            enable: true,
            background_color: 0xFF000000,
            content_color: 0xFFFFFFFF,
            enable_animation: false,
            setting_flag: 0,
        });

        let root_order = if self.layout_mode == Some(WindowMode::Floating) {
            vec![2, 0]
        } else {
            vec![2, 1, 0]
        };

        for &layer in &root_order {
            let root_arc = &self.root_nodes[layer];
            let root = root_arc.lock().unwrap();
            let mut children: Vec<_> = root.children.clone();
            children.reverse();
            for child_arc in &children {
                let child = child_arc.lock().unwrap();
                if child.property.type_ == WindowType::SystemBar || child.property.type_ == WindowType::NavigationBar {
                    continue;
                }
                if child.is_fullscreen() && child.property.type_ != WindowType::AppSub {
                    let keys: Vec<WindowType> = result.keys().cloned().collect();
                    for window_type in keys {
                        if let Some(prop) = child.property.system_bar_properties.get(&window_type) {
                            result.insert(window_type, prop.clone());
                        }
                    }
                    return result;
                }
            }
        }
        result
    }

    pub fn notify_if_system_bar_tint_changed(&self, display_id: u64) {
        let (expected, _trigger_window) = system_bar_tint::get_expect_immersive_property(self, display_id, self.is_tile_layout);
        let sys_bar_tint_map = &self.sys_bar_tint_map;
        let mut tints = Vec::new();
        for (window_type, tint) in sys_bar_tint_map.iter() {
            if let Some(expected_prop) = expected.get(window_type) {
                if tint.prop != *expected_prop {
                    tints.push(SysBarTint {
                        window_type: *window_type,
                        rect: tint.rect,
                        prop: *expected_prop,
                    });
                }
            }
        }
        if !tints.is_empty() {
            eprintln!("debug: notify system bar tint changed, {} tints", tints.len());
        }
    }

    pub fn notify_if_system_bar_region_changed(&self, _display_id: u64) {
        let sys_bar_tint_map = &self.sys_bar_tint_map;
        let sys_bar_node_map = &self.sys_bar_node_map;
        let mut tints = Vec::new();
        for (window_type, tint) in sys_bar_tint_map.iter() {
                if let Some(Some(node_arc)) = sys_bar_node_map.get(window_type) {
                    if let Ok(node) = node_arc.lock() {
                    let rect = node.get_rect();
                    if tint.rect != rect {
                        tints.push(SysBarTint {
                            window_type: *window_type,
                            rect,
                            prop: tint.prop,
                        });
                    }
                }
            }
        }
        if !tints.is_empty() {
            eprintln!("debug: notify system bar region changed, {} tints", tints.len());
        }
    }

    pub fn minimize_app_node_except_options(&mut self, _exceptional_ids: &[u32], _exceptional_modes: &[WindowMode]) {
        eprintln!("minimize_app_node_except_options called");
    }

    pub fn backup_all_app_windows(&mut self) {
        let main_windows = self.get_main_windows();
        let display_id = self.display_id;
        let divider_rect = self.parent_weak.as_ref()
            .and_then(|w| w.upgrade())
            .and_then(|root_arc| {
                let root = root_arc.lock().ok()?;
                let pair = root.display_group_controller.window_pair_map.get(&display_id)?;
                pair.get_divider_window_rect()
            });
        if let Some(remove_fn) = self.remove_window_fn.clone() {
            crate::minimize_app::MinimizeApp::backup_all_app_windows(
                display_id,
                &main_windows,
                move |id| remove_fn(id),
                crate::ability_manager::background_for_toggling,
                divider_rect,
            );
        }
    }

    pub fn restore_all_app_windows(&mut self) {
        let display_id = self.display_id;
        let restoring_flag = self.window_pair_restoring_flag();
        let saved_rect = if let Some(restore_fn) = self.restore_window_fn.clone() {
            crate::minimize_app::MinimizeApp::restore_all_app_windows(
                display_id,
                move |id, mode| restore_fn(id, mode),
                restoring_flag,
            )
        } else {
            None
        };
        // Restore divider rect via layout policy
        if let Some(ref mut lp) = self.layout_policy {
            if let Some(rect) = saved_rect {
                lp.set_split_divider_window_rects(display_id, &[rect]);
            }
        }
    }

    pub fn toggle_shown_state_for_all_app_windows(&mut self, restore: bool) -> crate::WMError {
        let main_windows = self.get_main_windows();
        let above_windows = {
            let root = &self.root_nodes[2];
            root.lock().unwrap().children.clone()
        };
        let remove_fn = self.remove_window_fn.clone();
        let restore_fn = self.restore_window_fn.clone();
        let restoring_flag = self.window_pair_restoring_flag();
        let divider_rect = if !restore {
            // when backing up, obtain divider rect from WindowPair
            self.parent_weak.as_ref()
                .and_then(|w| w.upgrade())
                .and_then(|root_arc| {
                    let root = root_arc.lock().ok()?;
                    let pair = root.display_group_controller.window_pair_map.get(&self.display_id)?;
                    pair.get_divider_window_rect()
                })
        } else {
            None
        };
        if let (Some(remove_fn), Some(restore_fn)) = (remove_fn, restore_fn) {
            let (err, saved_rect) = crate::minimize_app::MinimizeApp::toggle_shown_state_for_all_app_windows(
                self.display_id,
                restore,
                &main_windows,
                &above_windows,
                move |id, mode| restore_fn(id, mode),
                move |id| remove_fn(id),
                crate::ability_manager::background_for_toggling,
                restoring_flag,
                divider_rect,
            );
            // Restore divider rect via layout policy
            if restore {
                if let Some(ref mut lp) = self.layout_policy {
                    if let Some(rect) = saved_rect {
                        lp.set_split_divider_window_rects(self.display_id, &[rect]);
                    }
                }
            }
            err
        } else {
            crate::WMError::DoNothing
        }
    }

    pub fn set_below_screenlock_visible(&mut self, visible: bool) {
        let top_priority = KEYGUARD_PRIORITY; // mirroring C++ zorderPolicy_->GetWindowPriority(WINDOW_TYPE_KEYGUARD)
        crate::visibility_change::set_below_screenlock_visible(self, top_priority, visible);
        self.is_screen_locked = !visible;
        self.reevaluate_input_method_priority();
    }

    pub fn reevaluate_input_method_priority(&mut self) {
        let ime_id = {
            let nodes = self.traverse_container();
            nodes.iter().find_map(|arc| {
                let node = arc.lock().unwrap();
                if node.property.type_ == WindowType::InputMethodFloat {
                    Some(node.id)
                } else {
                    None
                }
            })
        };
        if let Some(ime_id) = ime_id {
            self.raise_input_method_window_priority_if_needed(ime_id);
        }
    }

    pub fn update_avoid_area_listener(&mut self, window_id: u32, add: bool) {
        self.avoid_controller.update_avoid_area_listener(window_id, add);
    }

    pub fn destroy_window_node_subtree(
        &self,
        node_arc: &Arc<Mutex<WindowNode>>,
        destroyed_ids: &mut Vec<u32>,
    ) {
        if let Some(ref remove_fn) = self.remove_window_fn {
            let subtree_ids = {
                let mut stack = vec![node_arc.clone()];
                let mut id_list = Vec::new();
                while let Some(current) = stack.pop() {
                    let mut node = current.lock().unwrap();
                    id_list.push(node.id);
                    let children = std::mem::take(&mut node.children);
                    stack.extend(children.into_iter().rev());
                }
                id_list
            };
            for id in &subtree_ids {
                remove_fn(*id);
                destroyed_ids.push(*id);
            }
        }
    }
}

// ---------- WindowRoot ----------

pub struct WindowRoot {
    pub window_map: HashMap<u32, Arc<Mutex<WindowNode>>>,
    pub surface_id_map: HashMap<u64, u32>,
    screen_group_to_container: HashMap<u64, WindowNodeContainer>,
    display_id_to_screen_group: HashMap<u64, u64>,
    screen_group_to_display_ids: HashMap<u64, Vec<u64>>,
    pub containers: HashMap<u64, WindowNodeContainer>,
    pub last_visible_data: Vec<(u64, VisibilityState)>,
    death_recipient_cleaner: Option<Box<dyn Fn(u32) + Send>>,
    keep_screen_on_counter: HashMap<u64, i32>,
    brightness_updater: Option<Box<dyn Fn(u32) + Send>>,
    pub display_group_controller: DisplayGroupController,
    pub self_weak: Option<Weak<Mutex<WindowRoot>>>,
    pub agent_controller: Arc<Mutex<crate::agent::WindowManagerAgentController>>,
    pub split_ratio_config: Option<crate::window_pair::SplitRatioConfig>,
}

impl WindowRoot {
    pub fn new(agent_controller: Arc<Mutex<crate::agent::WindowManagerAgentController>>) -> Self {
        WindowRoot {
            window_map: HashMap::new(),
            surface_id_map: HashMap::new(),
            screen_group_to_container: HashMap::new(),
            display_id_to_screen_group: HashMap::new(),
            screen_group_to_display_ids: HashMap::new(),
            containers: HashMap::new(),
            last_visible_data: Vec::new(),
            death_recipient_cleaner: None,
            keep_screen_on_counter: HashMap::new(),
            brightness_updater: None,
            display_group_controller: DisplayGroupController::new(),
            self_weak: None,
            agent_controller,
            split_ratio_config: None,
        }
    }

    pub fn update_window_node(&mut self, _id: u32, _reason: WindowSizeChangeReason) -> WMError { WMError::OK }
    pub fn update_transform(&mut self, _id: u32) -> WMError { WMError::OK }
    pub fn handle_keep_screen_on(&mut self, id: u32, on: bool) -> WMError {
        // placeholder: track keep‑screen‑on per display
        let display_id = if let Some(node_arc) = self.window_map.get(&id) {
            let node = node_arc.lock().unwrap();
            node.display_id
        } else {
            return WMError::InvalidParam;
        };
        let counter = self.keep_screen_on_counter.entry(display_id).or_insert(0);
        if on {
            *counter += 1;
        } else {
            *counter = (*counter - 1).max(0);
        }
        if *counter > 0 {
            eprintln!("[handle_keep_screen_on] display {} keep screen on", display_id);
        } else {
            eprintln!("[handle_keep_screen_on] display {} turn off keep screen on", display_id);
            // In real OHOS, call PowerMgr::SetScreenOn(false)
        }
        WMError::OK
    }
    pub fn set_brightness(&mut self, _id: u32, _brightness: f32) -> WMError { WMError::OK }

    /// Traverse container from the given node forward, skip AppComponent nodes,
    /// and dispatch the key event via the token of the first app window found.
    /// Mirrors C++ WindowRoot::DispatchKeyEvent.
    pub fn dispatch_key_event_impl(&self, node_arc: &Arc<Mutex<WindowNode>>, event: KeyEvent) -> WMError {
        let display_id = {
            let node = node_arc.lock().unwrap();
            node.display_id
        };
        let container = match self.containers.get(&display_id) {
            Some(c) => c,
            None => {
                eprintln!("[WindowRoot] dispatch_key_event: no container for display {}", display_id);
                return WMError::OK;
            }
        };
        let node_list = container.traverse_container();
        let pos = match node_list.iter().position(|arc| Arc::ptr_eq(arc, node_arc)) {
            Some(p) => p,
            None => {
                eprintln!("[WindowRoot] dispatch_key_event: node not found in container");
                return WMError::OK;
            }
        };
        for i in (pos + 1)..node_list.len() {
            let cur_arc = &node_list[i];
            let node = cur_arc.lock().unwrap();
            if node.property.type_ == WindowType::AppComponent {
                continue;
            }
            if WindowNode::is_app_window(node.property.type_) {
                if node.window_token_raw.is_some() {
                    crate::token_adapter::consume_key_event(node.id, &event);
                }
                break;
            }
            // Non-app window: break like C++ does.
            break;
        }
        WMError::OK
    }

    /// Remove a window node from its container tree and perform RS tree removal.
    pub fn remove_node_from_container(&mut self, id: u32) -> WMError {
        // RS tree removal
        if let Some(node_arc) = self.window_map.get(&id) {
            let node = node_arc.lock().unwrap();
            if let Some(ref surface) = node.surface_node {
                surface.remove_from_rs_tree();
            }
            if let Some(ref leash) = node.leash_surface {
                leash.remove_from_rs_tree();
            }
        }
        // container removal
        let display_id = {
            let node_arc = match self.window_map.get(&id) {
                Some(arc) => arc,
                None => return WMError::InvalidParam,
            };
            let node = node_arc.lock().unwrap();
            node.display_id
        };
        if let Some(container) = self.containers.get_mut(&display_id) {
            container.remove_node(id)
        } else {
            for (_, container) in self.containers.iter_mut() {
                if container.remove_node(id) == WMError::OK {
                    return WMError::OK;
                }
            }
            WMError::InvalidParam
        }
    }

    /// Called when a new display is created.
    pub fn process_display_create(&mut self, default_display_id: u64, display_id: u64, display_rect: Rect, display_rect_map: &HashMap<u64, Rect>) -> WMError {
        // Initialize per-display state if not already done.
        self.display_group_controller.init_new_display(display_id);
        // Pass no container; tree rebuild deferred.
        self.display_group_controller.process_display_create(default_display_id, display_id, display_rect, display_rect_map, None)
    }

    /// Called when a display is destroyed. Returns list of destroyed window ids.
    pub fn process_display_destroy(&mut self, default_display_id: u64, display_id: u64, display_rect_map: &HashMap<u64, Rect>) -> Result<Vec<u32>, WMError> {
        // Get container for the display being destroyed; if none, error
        let container = self.containers.get_mut(&display_id).ok_or(WMError::InvalidParam)?;
        let (ret, destroyed_ids) = self.display_group_controller.process_display_destroy(default_display_id, display_id, display_rect_map, container, &self.window_map);
        if ret != WMError::OK { return Err(ret); }
        Ok(destroyed_ids)
    }

    /// Called on display rotation / size change / vpr change.
    pub fn process_display_change(&mut self, default_display_id: u64, display_id: u64, rotation: u32, orientation: Orientation, virtual_pixel_ratio: f32, display_rect_map: &HashMap<u64, Rect>, change_type: DisplayStateChangeType, agent_controller: &crate::agent::WindowManagerAgentController) -> WMError {
        let container = self.containers.get_mut(&display_id);
        self.display_group_controller.process_display_change(default_display_id, display_id, rotation, orientation, virtual_pixel_ratio, display_rect_map, change_type, agent_controller, container)
    }

    pub fn get_or_create_window_node_container(&mut self, display_id: u64, display_info: Option<(u32, u32, u64)>) -> Result<&mut WindowNodeContainer, WMError> {
        let (width, height, screen_group) = display_info.ok_or(WMError::InvalidParam)?;
        if width < 50 || width > 7680 || height < 50 || height > 7680 {
            return Err(WMError::InvalidParam);
        }
        if self.screen_group_to_container.contains_key(&screen_group) {
            let is_new_display = !self.display_id_to_screen_group.contains_key(&display_id);
            if is_new_display {
                let default_display_id = display_manager::get_default_display_id();
                self.display_id_to_screen_group.insert(display_id, screen_group);
                let entry = self.screen_group_to_display_ids.entry(screen_group).or_insert_with(Vec::new);
                if !entry.contains(&display_id) {
                    entry.push(display_id);
                }
                // Build rect map for all displays in the screen group using global display info.
                let all_ids = self.screen_group_to_display_ids.get(&screen_group).cloned().unwrap_or_default();
                let mut rect_map = HashMap::new();
                for did in all_ids {
                    if let Some(info) = get_global_display_info(did) {
                        rect_map.insert(did, info.rect);
                    } else if did == display_id {
                        rect_map.insert(display_id, Rect::new(0, 0, width, height));
                    }
                }
                self.display_group_controller.init_new_display(display_id);
                {
                    let container = self.screen_group_to_container.get_mut(&screen_group).unwrap();
                    self.display_group_controller.process_display_create(
                        default_display_id,
                        display_id,
                        Rect::new(0, 0, width, height),
                        &rect_map,
                        Some(container),
                    );
                    // Apply split ratio config
                    if let Some(ref src) = self.split_ratio_config {
                        self.display_group_controller.set_split_ratio_config(src.split_ratio);
                    }
                }
            }
            return self.screen_group_to_container.get_mut(&screen_group).ok_or(WMError::NoMemory);
        }
        // No container for this screen group – create a new one
        {
            let container = WindowNodeContainer::new(display_id, self.agent_controller.clone(), self.self_weak.clone());
            self.screen_group_to_container.insert(screen_group, container);
            self.display_id_to_screen_group.insert(display_id, screen_group);
            let entry = self.screen_group_to_display_ids.entry(screen_group).or_insert_with(Vec::new);
            if !entry.contains(&display_id) {
                entry.push(display_id);
            }
            {
                let container = self.screen_group_to_container.get_mut(&screen_group).unwrap();
                let default_display_id = display_manager::get_default_display_id();
                let display_rect = Rect::new(0, 0, width, height);
                let mut rect_map = HashMap::new();
                rect_map.insert(display_id, display_rect);
                self.display_group_controller.init_new_display(display_id);
                self.display_group_controller.process_display_create(
                    default_display_id,
                    display_id,
                    display_rect,
                    &rect_map,
                    Some(container),
                );
                // Apply split ratio config
                if let Some(ref src) = self.split_ratio_config {
                    self.display_group_controller.set_split_ratio_config(src.split_ratio);
                }
            }
        }
        self.screen_group_to_container.get_mut(&screen_group).ok_or(WMError::NoMemory)
    }

    pub fn add_node(&mut self, node: Arc<Mutex<WindowNode>>, display_id: u64) -> WMError {
        let node_id;
        let surface_id;
        {
            let node_lock = node.lock().unwrap();
            node_id = node_lock.id;
            surface_id = node_lock.surface_node.as_ref().map(|s| s.get_id());
            node_lock.add_death_recipient();
        }
        if self.window_map.contains_key(&node_id) {
            return WMError::InvalidParam;
        }
        if let Some(sid) = surface_id {
            self.surface_id_map.insert(sid, node_id);
        }
        self.window_map.insert(node_id, node.clone());

        // Phase 1: basic insertion + avoid area processing (no system bar notifications yet)
        {
            let container = self.get_or_create_container(display_id);
            let result = container.add_node(node.clone());
            if result != WMError::OK {
                self.window_map.remove(&node_id);
                if let Some(sid) = surface_id {
                    self.surface_id_map.remove(&sid);
                }
                return result;
            }
        }

        // Phase 2: system bar tint / region notifications (requires display-group maps)
        let agent_guard = self.agent_controller.lock().unwrap();
        let (tint_map, node_map) = {
            let dgc = &mut self.display_group_controller;
            let tint_map = dgc.sys_bar_tint_maps.entry(display_id).or_insert_with(HashMap::new);
            let node_map = dgc.sys_bar_node_maps.entry(display_id).or_insert_with(HashMap::new);
            (tint_map, node_map)
        };
        {
            let container = self.containers.get_mut(&display_id).unwrap();
            container.post_add_node_system_bar_notifications(
                &node, display_id, tint_map, node_map, &*agent_guard);
        }
        // Update limit rect origin if we added a system bar
        let node_type = {
            let n = node.lock().unwrap();
            n.property.type_
        };
        if node_type == WindowType::SystemBar || node_type == WindowType::NavigationBar {
            self.display_group_controller.compute_and_update_limit_rect(display_id);
        }
        WMError::OK
    }

    pub fn get_node(&self, id: u32) -> Option<Arc<Mutex<WindowNode>>> {
        self.window_map.get(&id).cloned()
    }

    pub fn get_container(&self, display_id: u64) -> Option<&WindowNodeContainer> {
        self.containers.get(&display_id)
    }

    pub(crate) fn get_or_create_container(&mut self, display_id: u64) -> &mut WindowNodeContainer {
        if !self.containers.contains_key(&display_id) {
            let container = WindowNodeContainer::new(display_id, self.agent_controller.clone(), self.self_weak.clone());
            self.display_group_controller.init_new_display(display_id);
            self.containers.insert(display_id, container);
        }
        self.containers.get_mut(&display_id).unwrap()
    }

    pub fn set_brightness_updater<F: Fn(u64, f32) + Send + Sync + 'static>(&mut self, updater: F) {
        let arc: Arc<dyn Fn(u64, f32) + Send + Sync + 'static> = Arc::new(updater);
        for (_, container) in self.containers.iter_mut() {
            container.brightness_updater = Some(arc.clone());
        }
    }

    pub fn remove_node(&mut self, id: u32) -> WMError {
        // Retrieve display_id and window_type before removing from maps.
        let node_arc = match self.window_map.get(&id) {
            Some(arc) => arc.clone(),
            None => return WMError::InvalidParam,
        };
        let (display_id, window_type) = {
            let node = node_arc.lock().unwrap();
            (node.display_id, node.property.type_)
        };
        let _node_arc = node_arc.clone();
        self.window_map.remove(&id);

        // Phase 1: basic removal + avoid area processing.
        {
            if let Some(container) = self.containers.get_mut(&display_id) {
                container.remove_node(id);
            } else {
                for (_, container) in self.containers.iter_mut() {
                    if container.remove_node(id) == WMError::OK {
                        break;
                    }
                }
            }
        }

        // RS tree removal
        {
            if let Some(surface_node) = _node_arc.lock().unwrap().surface_node.as_ref() {
                surface_node.remove_from_rs_tree();
            }
            if let Some(leash) = _node_arc.lock().unwrap().leash_surface.as_ref() {
                leash.remove_from_rs_tree();
            }
        }

        // Phase 2: system bar / tint notifications.
        let (sys_bar_tint_map, sys_bar_node_map) = {
            let dgc = &mut self.display_group_controller;
            let tint_map = dgc.sys_bar_tint_maps.entry(display_id).or_insert_with(HashMap::new);
            let node_map = dgc.sys_bar_node_maps.entry(display_id).or_insert_with(HashMap::new);
            (tint_map, node_map)
        };
        let agent_guard = self.agent_controller.lock().unwrap();
        {
            if let Some(container) = self.containers.get_mut(&display_id) {
                container.post_remove_node_system_bar_notifications(
                    id, display_id, window_type, sys_bar_tint_map, sys_bar_node_map, &*agent_guard);
            } else {
                for (_, container) in self.containers.iter_mut() {
                    container.post_remove_node_system_bar_notifications(
                        id, display_id, window_type, sys_bar_tint_map, sys_bar_node_map, &*agent_guard);
                    break;
                }
            }
        }
        if window_type == WindowType::SystemBar || window_type == WindowType::NavigationBar {
            self.display_group_controller.compute_and_update_limit_rect(display_id);
        }
        // surface_id_map cleanup
        let surface_ids: Vec<u64> = self.surface_id_map.iter()
            .filter(|(_, &v)| v == id)
            .map(|(&k, _)| k)
            .collect();
        for sid in surface_ids {
            self.surface_id_map.remove(&sid);
        }
        WMError::OK
    }

    pub fn destroy_window(&mut self, id: u32, only_self: bool) -> WMError {
        if !self.window_map.contains_key(&id) {
            return WMError::InvalidParam;
        }
        self.update_focus_and_active_on_removal(id);
        self.update_brightness_on_removal(id);
        let node = self.window_map.get(&id).unwrap().clone();
        if only_self {
            {
                let mut node_lock = node.lock().unwrap();
                let children = std::mem::replace(&mut node_lock.children, Vec::new());
                let ability_token = node_lock.ability_token;
                for child in children {
                    if let Ok(mut child_lock) = child.lock() {
                        child_lock.parent = None;
                        // Do not remove child surface nodes from RS tree; C++ DestroyWindowSelf only detaches children.
                        if child_lock.property.type_ == WindowType::Dialog
                            && child_lock.ability_token != ability_token
                        {
                            child_lock.notify_destroy();
                        }
                    }
                }
                if let Some(ref leash) = node_lock.leash_surface.take() {
                    leash.remove_from_rs_tree();
                }
                if let Some(ref surface) = node_lock.surface_node.take() {
                    surface.remove_from_rs_tree();
                }
                if let Some(ref starting) = node_lock.starting_surface.take() {
                    starting.remove_from_rs_tree();
                }
            }
            self.handle_keep_screen_on(id, false);
            for (_, container) in self.containers.iter_mut() {
                if container.remove_node(id) == WMError::OK { break; }
            }
            self.destroy_window_inner(id);
        } else {
            let subtree_ids = self.get_subtree_ids(&node);
            // clear surface nodes and notify dialog for direct children before removal
            {
                let children_clone = {
                    let node_lock = node.lock().unwrap();
                    node_lock.children.clone()
                };
                let ability_token = node.lock().unwrap().ability_token;
                for child_arc in children_clone {
                    if let Ok(mut child_lock) = child_arc.lock() {
                        child_lock.parent = None;
                        if let Some(ref leash) = child_lock.leash_surface.take() {
                            leash.remove_from_rs_tree();
                        }
                        if let Some(ref surface) = child_lock.surface_node.take() {
                            surface.remove_from_rs_tree();
                        }
                        if let Some(ref starting) = child_lock.starting_surface.take() {
                            starting.remove_from_rs_tree();
                        }
                        if child_lock.property.type_ == WindowType::Dialog
                            && child_lock.ability_token != ability_token
                        {
                            child_lock.notify_destroy();
                        }
                    }
                }
                let mut node_lock = node.lock().unwrap();
                if let Some(ref leash) = node_lock.leash_surface.take() {
                    leash.remove_from_rs_tree();
                }
                if let Some(ref surface) = node_lock.surface_node.take() {
                    surface.remove_from_rs_tree();
                }
                if let Some(ref starting) = node_lock.starting_surface.take() {
                    starting.remove_from_rs_tree();
                }
            }
            // keep screen on off for all subtree (including root)
            for subtree_id in subtree_ids.iter() {
                self.handle_keep_screen_on(*subtree_id, false);
            }
            // remove the root node from container; children are already detached
            for (_, container) in self.containers.iter_mut() {
                if container.remove_node(id) == WMError::OK { break; }
            }
            for subtree_id in subtree_ids.iter() {
                self.destroy_window_inner(*subtree_id);
            }
        }
        WMError::OK
    }

    pub fn find_main_window_with_token(&self, token: u32) -> Option<Arc<Mutex<WindowNode>>> {
        for (_, node_arc) in self.window_map.iter() {
            let node = node_arc.lock().unwrap();
            if node.property.type_ == WindowType::AppMain && node.ability_token == Some(token) {
                return Some(Arc::clone(node_arc));
            }
        }
        None
    }

    pub fn find_window_node_with_token(&self, token: u32) -> Option<Arc<Mutex<WindowNode>>> {
        for (_, node_arc) in self.window_map.iter() {
            let node = node_arc.lock().unwrap();
            if node.ability_token == Some(token) {
                return Some(Arc::clone(node_arc));
            }
        }
        None
    }

    pub fn request_active_window(&mut self, window_id: u32) -> WMError {
        let node = match self.window_map.get(&window_id) {
            Some(n) => n.clone(),
            None => return WMError::InvalidParam,
        };
        let node_type = {
            let guard = node.lock().unwrap();
            guard.property.type_
        };
        if WindowNode::is_system_bar_window(node_type) {
            return WMError::InvalidType;
        }
        for (_, container) in self.containers.iter() {
            if let Some(existing) = container.get_active_window() {
                if existing == window_id { return WMError::OK; }
            }
        }
        for (_, container) in self.containers.iter_mut() {
            if container.find_node(window_id).is_some() {
                let res = container.set_active_window(window_id);
                if res == WMError::OK {
                    if let Some(ime_id) = container.find_input_method_window_id() {
                        container.raise_input_method_window_priority_if_needed(ime_id);
                    }
                }
                return res;
            }
        }
        WMError::InvalidParam
    }

    pub fn set_focus(&mut self, id: u32) -> Result<(), WMError> {
        let node = self.window_map.get(&id).ok_or(WMError::InvalidParam)?;
        {
            let node_lock = node.lock().unwrap();
            if !node_lock.property.focusable {
                return Err(WMError::InvalidOperation);
            }
        }
        for (_, container) in self.containers.iter_mut() {
            if container.find_node(id).is_some() {
                container.set_focus_window(id);
                return Ok(());
            }
        }
        Err(WMError::InvalidOperation)
    }

    pub fn get_focused_window(&self) -> Option<u32> {
        for (_, container) in self.containers.iter() {
            if let Some(focused) = container.focused_window {
                return Some(focused);
            }
        }
        None
    }

    pub(crate) fn update_focus_and_active_on_removal(&mut self, id: u32) {
        let node_type = self.window_map.get(&id)
            .map(|arc| arc.lock().unwrap().property.type_);
        if node_type == Some(WindowType::DockSlide) {
            return;
        }
        for (_, container) in self.containers.iter_mut() {
            let focused_id = container.focused_window;
            if let Some(focused_id) = focused_id {
                let need_update = focused_id == id || self.window_map.get(&id)
                    .map(|arc| Self::node_tree_contains(arc, focused_id))
                    .unwrap_or(false);
                if need_update {
                    let exclude_id = self.window_map.get(&id)
                        .and_then(|removed| {
                            let removed = removed.lock().unwrap();
                            removed.children.first()
                                .filter(|c| c.lock().unwrap().priority < 0)
                                .map(|c| c.lock().unwrap().id)
                        })
                        .unwrap_or(id);
                    let next = container.get_next_focusable_window(exclude_id);
                    if let Some(next_arc) = next {
                        let next_id = next_arc.lock().unwrap().id;
                        let _ = container.set_focus_window(next_id);
                    } else {
                        container.focused_window = None; container.avoid_controller.focused_window = 0;
                    }
                }
            }

            let active_id = container.active_window;
            if let Some(active_id) = active_id {
                let need_update = active_id == id || self.window_map.get(&id)
                    .map(|arc| Self::node_tree_contains(arc, active_id))
                    .unwrap_or(false);
                if need_update {
                    let exclude_id = self.window_map.get(&id)
                        .and_then(|removed| {
                            let removed = removed.lock().unwrap();
                            removed.children.first()
                                .filter(|c| c.lock().unwrap().priority < 0)
                                .map(|c| c.lock().unwrap().id)
                        })
                        .unwrap_or(id);
                    let next = container.get_next_active_window(exclude_id);
                    if let Some(next_arc) = next {
                        let next_id = next_arc.lock().unwrap().id;
                        let _ = container.set_active_window(next_id);
                    } else {
                        container.active_window = None;
                    }
                }
            }
        }
    }

    pub(crate) fn update_brightness_on_removal(&mut self, id: u32) {
        for (_, container) in self.containers.iter_mut() {
            if let Some(bw) = container.get_brightness_window() {
                if bw == id {
                    // if removed window was the brightness window, update brightness using active window
                    if let Some(active_id) = container.get_active_window() {
                        container.update_brightness(active_id, true);
                    } else {
                        container.update_brightness(0, true); // will restore default
                    }
                }
            }
        }
    }

    fn get_next_focusable_window(&self, exclude_id: u32) -> Option<u32> {
        for (_, container) in self.containers.iter() {
            let next = container.get_next_focusable_window(exclude_id);
            if let Some(node_arc) = next {
                return Some(node_arc.lock().unwrap().id);
            }
        }
        None
    }

    fn get_subtree_ids(&self, node: &Arc<Mutex<WindowNode>>) -> Vec<u32> {
        let mut ids = Vec::new();
        Self::collect_subtree_ids(node, &mut ids);
        ids
    }

    fn collect_subtree_ids(node: &Arc<Mutex<WindowNode>>, ids: &mut Vec<u32>) {
        let node_lock = node.lock().unwrap();
        ids.push(node_lock.id);
        for child in &node_lock.children {
            Self::collect_subtree_ids(child, ids);
        }
    }

    pub(crate) fn destroy_window_inner(&mut self, id: u32) {
        // Remove from surface_id_map
        let surface_ids: Vec<u64> = self.surface_id_map.iter()
            .filter(|(_, &v)| v == id)
            .map(|(&k, _)| k)
            .collect();
        for sid in surface_ids {
            self.surface_id_map.remove(&sid);
        }

        // Update visibility state and notify agents if needed, matching C++ DestroyWindowInner
        if let Some(node_arc) = self.window_map.get(&id).cloned() {
            let (visibility_changed, pid, uid, window_type, state) = {
                let mut node = node_arc.lock().unwrap();
                let current = node.occlusion_state;
                let changed = current != VisibilityState::TotallyOccluded;
                if changed {
                    node.occlusion_state = VisibilityState::TotallyOccluded;
                }
                (changed, node.pid, node.uid, node.property.type_, node.occlusion_state)
            };
            if visibility_changed {
                let info = crate::WindowVisibilityInfo {
                    window_id: id,
                    pid,
                    uid,
                    window_type,
                    state,
                };
                // Take agent lock after releasing node lock to avoid deadlock.
                if let Ok(agent) = self.agent_controller.lock() {
                    agent.update_window_visibility_info(&[info]);
                }
            }
        }

        // Remove death recipient before removing from window_map (C++ order)
        if let Some(ref cleaner) = self.death_recipient_cleaner {
            cleaner(id);
        }

        // Final removal from window_map
        self.window_map.remove(&id);
    }

    fn node_tree_contains(node: &Arc<Mutex<WindowNode>>, id: u32) -> bool {
        let node_lock = node.lock().unwrap();
        if node_lock.id == id { return true; }
        for child in &node_lock.children {
            if Self::node_tree_contains(child, id) { return true; }
        }
        false
    }

    pub fn get_window_visibility_change_info(
        curr_data: &[(u64, VisibilityState)],
        last_data: &mut Vec<(u64, VisibilityState)>,
    ) -> Vec<(u64, VisibilityState)> {
        crate::visibility_change::get_window_visibility_change_info(curr_data, last_data)
    }

pub fn notify_window_visibility_change(&mut self, curr_data: &[(u64, VisibilityState)]) {
        use crate::agent::WindowVisibilityInfo;
        let changes = WindowRoot::get_window_visibility_change_info(curr_data, &mut self.last_visible_data);
        let mut infos = Vec::new();
        for (surface_id, state) in &changes {
            if let Some(&window_id) = self.surface_id_map.get(surface_id) {
                if let Some(node_arc) = self.window_map.get(&window_id) {
                    let mut node = node_arc.lock().unwrap();
                    node.occlusion_state = *state;
                    infos.push(WindowVisibilityInfo {
                        window_id: node.id,
                        pid: node.pid,
                        uid: node.uid,
                        window_type: node.property.type_,
                        state: *state,
                    });
                }
            }
        }
        if !infos.is_empty() {
            let agent_lock = self.agent_controller.lock().unwrap();
            agent_lock.update_window_visibility_info(&infos);
        }
    }



    pub fn register_avoid_area_listener(&mut self, window_id: u32, add: bool) -> WMError {
        for container in self.containers.values_mut() {
            container.update_avoid_area_listener(window_id, add);
        }
        WMError::OK
    }
}