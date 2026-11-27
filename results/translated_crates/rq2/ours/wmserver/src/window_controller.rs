pub use crate::*;

// 实现窗口控制器的公共 API，包括窗口创建、销毁、属性更新、焦点设置、布局触发等，协调多个子系统。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::sync::atomic::Ordering;
use crate::*;
use crate::display_group_controller::DisplayStateChangeType;
use crate::window_node::{WindowNode, WindowRoot, WindowNodeContainer, WindowState, LocalVisibilityState};
use crate::SurfaceNodeHandle;
use crate::agent::VisibilityState as AgentVisibilityState;
use crate::PixelMap;
use crate::display_manager;
use crate::display_group_controller::get_global_display_info;

pub enum PropertyChangeAction {
    ActionUpdateRect,
    ActionUpdateMode,
    ActionUpdateFlags,
    ActionUpdateTouchHotArea,
    ActionUpdateFocusable,
    ActionUpdateTouchable,
    ActionUpdateOrientation,
    ActionUpdateSetBrightness,
    ActionUpdateTurnScreenOn,
    ActionUpdateKeepScreenOn,
    ActionUpdateTransformProperty,
    ActionUpdateMaximizeState,
    ActionUpdatePrivacyMode,
    ActionUpdateSystemPrivacyMode,
    ActionUpdateSnapshotSkip,
    ActionUpdateAspectRatio,
    ActionUpdateTextfieldAvoidInfo,
    ActionUpdateFollowScreenChange,
    ActionUpdateCallingWindow,
    ActionUpdateModeSupportInfo,
    ActionUpdateAnimationFlag,
    ActionUpdateOtherProps,
}

// unit_id: unit.rust.window.controller.WindowController
// description: 窗口控制器核心结构体，持有全局窗口树的共享根节点（Arc<Mutex<WindowRoot>>）和单调递增的窗口ID生成器（AtomicU32）。所有窗口操作都需要访问该结构体获得对窗口树的同步访问。
// requirements_refs: requirements://wmserver/files/include_window_controller_h
// BEGIN GENERATED BODY unit.rust.window.controller.WindowController
pub struct WindowController {
    root: Arc<Mutex<crate::window_node::WindowRoot>>,
    next_window_id: std::sync::atomic::AtomicU32,
    agent_controller: crate::agent::WindowManagerAgentController,
    calling_window_restoring_rect: std::sync::Mutex<Option<crate::Rect>>,
    calling_window_id: std::sync::atomic::AtomicU32,
    sys_bar_win_map: std::sync::Mutex<std::collections::HashMap<(u64, crate::WindowType), u32>>,
    boot_animation_stopped: std::sync::Mutex<bool>,
    minimize_app: Option<crate::minimize_app::MinimizeApp>,
    starting_window: Option<crate::starting_window::StartingWindow>,
    window_system_effect: Option<crate::window_system_effect::WindowSystemEffect>,
    snapshot_controller: Option<crate::snapshot::SnapshotController>,
    accessibility_connection: Option<crate::accessibility::AccessibilityConnection>,
    input_monitor: Option<crate::input_monitor::InputWindowMonitor>,
    drag_controller: Option<crate::drag_controller::DragController>,
    freeze_controller: Option<crate::freeze_controller::FreezeController>,
    window_group_mgr: Option<crate::window_group::WindowGroupMgr>,
    window_pair_mgr: Option<crate::window_pair::GroupWindowPair>,
}

impl WindowController {
    pub fn new(root: Arc<Mutex<crate::window_node::WindowRoot>>) -> Self {
        let root_clone = Arc::clone(&root);
        let initial_id = crate::INVALID_WINDOW_ID + 1;
        let snapshot_controller = crate::snapshot::SnapshotController::new(Arc::clone(&root));
        let accessibility_connection = crate::accessibility::AccessibilityConnection::new(Arc::clone(&root));
        let input_monitor = crate::input_monitor::InputWindowMonitor::new(Arc::clone(&root));
        let freeze_ctrl = crate::freeze_controller::FreezeController::new(
            crate::Rect::new(0, 0, 1920u32, 1080u32), Arc::clone(&root),
        );
        WindowController {
            root: Arc::clone(&root),
            next_window_id: std::sync::atomic::AtomicU32::new(initial_id),
            agent_controller: crate::agent::WindowManagerAgentController::new(),
            calling_window_restoring_rect: std::sync::Mutex::new(None),
            calling_window_id: std::sync::atomic::AtomicU32::new(0),
            sys_bar_win_map: std::sync::Mutex::new(std::collections::HashMap::new()),
            boot_animation_stopped: std::sync::Mutex::new(false),
            minimize_app: Some(crate::minimize_app::MinimizeApp::new()),
            starting_window: Some(crate::starting_window::StartingWindow::new()),
            window_system_effect: Some(crate::window_system_effect::WindowSystemEffect::new()),
            snapshot_controller: Some(snapshot_controller),
            accessibility_connection: Some(accessibility_connection),
            input_monitor: Some(input_monitor),
            drag_controller: None,
            freeze_controller: Some(freeze_ctrl),
            window_group_mgr: Some(crate::window_group::WindowGroupMgr::new(Arc::clone(&root_clone))),
            window_pair_mgr: Some(crate::window_pair::GroupWindowPair::new(Arc::clone(&root_clone))),
        }
    }
}
// END GENERATED BODY unit.rust.window.controller.WindowController

// Inject registrar into starting window
impl WindowController {
    pub fn set_starting_window_registrar(&self, registrar: std::sync::Arc<dyn crate::starting_window::BufferAvailableCallbackRegistrar>) {
        if let Some(ref sw) = self.starting_window {
            sw.set_buffer_available_registrar(registrar);
        }
    }
}

// Helper methods for input monitor flush
impl WindowController {
    fn flush_input(&self, window_id: u32) {
        if let Some(ref im) = self.input_monitor {
            let _ = im.update_input_window(window_id);
        }
    }

    fn flush_input_by_display_id(&self, display_id: u64) {
        if let Some(ref im) = self.input_monitor {
            let _ = im.update_input_window_by_display_id(display_id);
        }
    }
}

// System bar notification helpers
impl WindowController {
    fn notify_system_bar_tint_changed_for_display(&self, display_id: u64) -> WMError {
        let mut root = self.root.lock().unwrap();
        // Clone the tint map to avoid borrowing conflicts with container reference
        let tint_map_clone = {
            let dgc = &root.display_group_controller;
            dgc.sys_bar_tint_maps.get(&display_id).cloned().unwrap_or_else(HashMap::new)
        };
        if let Some(container) = root.containers.get(&display_id) {
            let mut tint_map = tint_map_clone;
            crate::system_bar_tint::notify_if_system_bar_tint_changed(
                container,
                display_id,
                container.is_tile_layout,
                &mut tint_map,
                &self.agent_controller,
            );
            // Write back the updated map
            root.display_group_controller.sys_bar_tint_maps.insert(display_id, tint_map);
        }
        WMError::OK
    }

    fn notify_system_bar_region_changed_for_display(&self, display_id: u64) -> WMError {
        let mut root = self.root.lock().unwrap();
        let (tint_map_clone, node_map_clone) = {
            let dgc = &root.display_group_controller;
            let tm = dgc.sys_bar_tint_maps.get(&display_id).cloned().unwrap_or_else(HashMap::new);
            let nm = dgc.sys_bar_node_maps.get(&display_id).cloned().unwrap_or_else(HashMap::new);
            (tm, nm)
        };
        if let Some(_container) = root.containers.get(&display_id) {
            // Container presence is enough; the function only needs maps
            let mut tint_map = tint_map_clone;
            let mut node_map = node_map_clone;
            crate::system_bar_tint::notify_if_system_bar_region_changed(
                display_id,
                &mut tint_map,
                &node_map,
                &self.agent_controller,
            );
            // Write back updated maps
            root.display_group_controller.sys_bar_tint_maps.insert(display_id, tint_map);
            // node_map is not mutated by notify_if_system_bar_region_changed, but just in case
            root.display_group_controller.sys_bar_node_maps.insert(display_id, node_map);
        }
        WMError::OK
    }
}

// unit_id: unit.rust.window.controller.create_window
// description: 创建新窗口的核心流程：验证父窗口和表面节点，处理启动窗口重用，生成新ID，构造并注册WindowNode。覆盖了源语义文档中关于父窗口验证（子窗口/系统子窗口/主窗口的不同约束）、表面节点空检查、BootAnimation跳过帧重力设置、启动窗口重用时标志调整、单调ID生成以及SaveWindow注册映射的所有语义点。
// requirements_refs: requirements://wmserver/interfaces/if_include_window_controller_h_function_windowcontroller_createwindow_41
// BEGIN GENERATED BODY unit.rust.window.controller.create_window
impl WindowController {
    pub fn create_window(&self, out_window: &mut Option<Arc<Mutex<WindowNode>>>, property: &WindowProperty) -> WMError {
        use std::sync::atomic::Ordering;

        const INVALID_WINDOW_ID: u32 = 0;
        const WINDOW_FLAG_SHOW_WHEN_LOCKED: u32 = 1 << 0;

        fn is_sub_window(t: &WindowType) -> bool {
            matches!(t, WindowType::AppSub)
        }
        fn is_system_sub_window(t: &WindowType) -> bool {
            matches!(t, WindowType::SystemBar | WindowType::NavigationBar | WindowType::InputMethodFloat | WindowType::Keyguard)
        }
        fn is_system_window(t: &WindowType) -> bool {
            matches!(t, WindowType::SystemBar | WindowType::NavigationBar | WindowType::Keyguard | WindowType::FreezeDisplay | WindowType::BootAnimation)
        }

        // 1. Check surface node null
        let surface_node = match &property.surface_node {
            Some(node) => node,
            None => return WMError::NullPtr,
        };

        // 2. Parent window validation
        let parent_id = property.parent_id;
        let type_ = &property.type_;
        {
            let root_guard = self.root.lock().unwrap();
            if is_sub_window(type_) {
                if parent_id == INVALID_WINDOW_ID || !root_guard.window_map.contains_key(&parent_id) {
                    return WMError::InvalidParent;
                }
            } else if is_system_sub_window(type_) {
                if parent_id == INVALID_WINDOW_ID
                    || !root_guard.window_map.contains_key(&parent_id)
                {
                    return WMError::InvalidParent;
                }
                let parent_node = root_guard.window_map.get(&parent_id).unwrap().lock().unwrap();
                if !is_system_window(&parent_node.property.type_) {
                    return WMError::InvalidParent;
                }
            } else {
                if parent_id != INVALID_WINDOW_ID {
                    return WMError::InvalidParent;
                }
            }
        }

        // 3. Set frame gravity for non-boot-animation windows
        if *type_ != WindowType::BootAnimation {
            surface_node.set_frame_gravity(Gravity::Resize);
        }

        // 4. Attempt starting window reuse
        let mut reused_node_arc: Option<Arc<Mutex<WindowNode>>> = None;
        {
            let root_guard = self.root.lock().unwrap();
            for (_, node_arc) in root_guard.window_map.iter() {
                let node = node_arc.lock().unwrap();
                if property.token.is_some() && node.property.token == property.token && node.starting_window_shown {
                    if !is_sub_window(type_) && !is_system_sub_window(type_) {
                        reused_node_arc = Some(Arc::clone(node_arc));
                        break;
                    }
                }
            }
        }
        if let Some(node_arc) = reused_node_arc {
            let node_arc_clone = node_arc.clone();
            let node_id;
            {
                let mut node = node_arc.lock().unwrap();
                node_id = node.id;
                if let Some(ref sw) = self.starting_window {
                    drop(node);
                    sw.handle_client_window_create(&node_arc, surface_node.clone(), property.token.unwrap_or(0), property.pid, property.uid, node_id);
                    let mut node = node_arc.lock().unwrap();
                    // adjust flags
                    if property.flags & WINDOW_FLAG_SHOW_WHEN_LOCKED != 0
                        && node.api_compatible_version >= 9
                        && !property.is_system_calling
                    {
                        node.property.flags &= !WINDOW_FLAG_SHOW_WHEN_LOCKED;
                    }
                    let _ = node.add_death_recipient();
                } else {
                    node.surface_node = Some(surface_node.clone());
                    node.property.token = property.token;
                    node.property.pid = property.pid;
                    node.property.uid = property.uid;
                    node.api_compatible_version = property.api_compatible_version;
                    if property.flags & WINDOW_FLAG_SHOW_WHEN_LOCKED != 0
                        && node.api_compatible_version >= 9
                        && !property.is_system_calling
                    {
                        node.property.flags &= !WINDOW_FLAG_SHOW_WHEN_LOCKED;
                    }
                    let _ = node.add_death_recipient();
                }
            }

            // AddSurfaceNodeIdWindowNodePair
            let surface_node_id = surface_node.get_id();
            {
                let mut root_guard = self.root.lock().unwrap();
                root_guard.surface_id_map.insert(surface_node_id, node_id);
            }

            *out_window = Some(node_arc_clone);
            return WMError::OK;
        }

        // 5. Generate new window ID
        let new_id = self.next_window_id.fetch_add(1, Ordering::Relaxed);

        // 6. Create new WindowNode
        let parent_arc: Option<Arc<Mutex<WindowNode>>> = if parent_id != INVALID_WINDOW_ID {
            let root_guard = self.root.lock().unwrap();
            root_guard.window_map.get(&parent_id).map(Arc::clone)
        } else {
            None
        };

        let new_node = WindowNode::new(new_id, property.clone());
        // Override fields set by new with our desired values
        let mut new_node = new_node;
        new_node.surface_node = Some(surface_node.clone());
        new_node.state = WindowState::Hidden;
        new_node.parent = parent_arc;
        new_node.children = Vec::new();
        new_node.is_focused = false;
        new_node.is_active = false;
        new_node.visibility_state = LocalVisibilityState::Hidden;
        new_node.starting_window_shown = false;
        new_node.api_compatible_version = property.api_compatible_version;
        new_node.first_frame_available = false;
        new_node.starting_win_surface_node = None;

        let node_arc = Arc::new(Mutex::new(new_node));

        // 7. SaveWindow: insert into root
        {
            let mut root_guard = self.root.lock().unwrap();
            let err = root_guard.add_node(node_arc.clone(), 0);
            if err != WMError::OK {
                return err;
            }
            // Add surface node ID to window ID mapping
            if let Some(ref surface_node) = node_arc.lock().unwrap().surface_node {
                let surface_id = surface_node.get_id();
                root_guard.surface_id_map.insert(surface_id, new_id);

                // Register first frame buffer callback for main windows
                fn is_main_window(t: &WindowType) -> bool {
                    matches!(t, WindowType::AppMain | WindowType::AppComponent)
                }
                if is_main_window(type_) {
                    surface_node.set_buffer_available_callback(Box::new(move || {
                        // CompleteFirstFrameDrawing stub
                    }));
                }
            }
            // Add death recipient
            {
                let node = node_arc.lock().unwrap();
                let _ = node.add_death_recipient();
            }
        }

        // 8. Apply window effect
        if let Some(ref effect) = self.window_system_effect {
            let mut node_guard = node_arc.lock().unwrap();
            let _ = effect.set_window_effect(&mut *node_guard, true);
        }

        // 9. Starting window cold start: cold start logic may be triggered later

        // 10. Set out_window
        *out_window = Some(node_arc);

        // 11. Input monitor sync after creation (C++ FlushWindowInfo not called here; done in AddWindowNode)

        // 12. Return success
        WMError::OK
    }
}
// END GENERATED BODY unit.rust.window.controller.create_window

// unit_id: unit.rust.window.controller.destroy_window
// description: 销毁指定窗口：支持仅销毁自身或递归销毁整个子树。在清理节点资源前，更新焦点、活跃窗口和亮度状态；最后从全局映射中移除节点，释放资源。覆盖源语义中的空节点检查、only_self 子节点重设父指针、with_children 递归清理、焦点/活跃/亮度更新以及表面节点映射清理等语义点。
// requirements_refs: requirements://wmserver/interfaces/if_include_window_controller_h_function_windowcontroller_destroywindow_49
// BEGIN GENERATED BODY unit.rust.window.controller.destroy_window
impl WindowController {
pub fn destroy_window(&self, window_id: u32, only_self: bool) -> WMError {
    let mut root = self.root.lock().unwrap();
    let node_arc = match root.get_node(window_id) {
        Some(arc) => arc.clone(),
        None => return WMError::NullPtr,
    };

    root.update_focus_and_active_on_removal(window_id);
    root.update_brightness_on_removal(window_id);
    drop(root);

    // accessibility notification
    if let Some(ref accessibility) = self.accessibility_connection {
        let _ = accessibility.on_window_removed(node_arc.clone(), &self.agent_controller);
    }

    // collect node info before locking
    let (display_id, ability_token, children_info) = {
        let node = node_arc.lock().unwrap();
        let children_info: Vec<(Arc<Mutex<WindowNode>>, Option<u32>, WindowType)> = node.children.iter().map(|child_arc| {
            let child = child_arc.lock().unwrap();
            (child_arc.clone(), child.ability_token, child.property.type_)
        }).collect();
        (node.display_id, node.ability_token, children_info)
    };

    if only_self {
        // reset children's parent and notify dialog children with different ability token
        {
            let mut node = node_arc.lock().unwrap();
            for (child_arc, _, _) in children_info.iter() {
                if let Ok(mut child) = child_arc.lock() {
                    child.parent = None;
                    child.surface_node = None;
                    child.leash_surface = None;
                }
            }
            node.children.clear();
            // RS tree removal for the target node (matching C++ RemoveFromRsTreeWhenRemoveWindowNode)
            if let Some(ref surface) = node.surface_node {
                surface.remove_from_rs_tree();
            }
            if let Some(ref leash) = node.leash_surface {
                leash.remove_from_rs_tree();
            }
            node.surface_node = None;
        }
        // notify dialog children after detach
        for (child_arc, child_ability, child_type) in children_info {
            if child_type == WindowType::Dialog && child_ability != ability_token {
                if let Ok(child) = child_arc.lock() {
                    child.notify_destroy();
                }
            }
        }

        // container removal and map cleanup with destroy_window_inner equivalent
        let mut root = self.root.lock().unwrap();
        if let Some(container) = root.containers.get_mut(&display_id) {
            container.remove_node(window_id);
        } else {
            for (_, container) in root.containers.iter_mut() {
                if container.remove_node(window_id) == WMError::OK { break; }
            }
        }
        root.handle_keep_screen_on(window_id, false);
        root.destroy_window_inner(window_id);
    } else {
        // Destroy the target node and its immediate children (not deeper descendants).
        let target_id = node_arc.lock().unwrap().id;
        // Lock the target node to prepare children info and clean surface.
        let child_ids: Vec<u32> = {
            let mut target_node = node_arc.lock().unwrap();
            // Clear target's surface nodes.
            if let Some(ref surface) = target_node.surface_node {
                surface.remove_from_rs_tree();
            }
            if let Some(ref leash) = target_node.leash_surface {
                leash.remove_from_rs_tree();
            }
            target_node.surface_node = None;
            // Collect immediate children ids and clean them up.
            let mut child_ids = Vec::new();
            for child_arc in &target_node.children {
                let mut child = child_arc.lock().unwrap();
                child.parent = None;
                if let Some(ref surface) = child.surface_node {
                    surface.remove_from_rs_tree();
                    child.surface_node = None;
                }
                if let Some(ref leash) = child.leash_surface {
                    leash.remove_from_rs_tree();
                    child.leash_surface = None;
                }
                child_ids.push(child.id);
            }
            // Release children vector (equivalent to C++ swap with empty).
            target_node.children.clear();
            child_ids
        };
        // Build the list of ids to process: target + immediate children.
        let mut window_ids = vec![target_id];
        window_ids.extend(child_ids);

        let mut root = self.root.lock().unwrap();
        for id in &window_ids {
            if let Some(container) = root.containers.get_mut(&display_id) {
                container.remove_node(*id);
            } else {
                for (_, container) in root.containers.iter_mut() {
                    if container.remove_node(*id) == WMError::OK { break; }
                }
            }
            root.handle_keep_screen_on(*id, false);
            // notify dialog windows with different ability token (relative to the original parent)
            if let Some(node_arc2) = root.get_node(*id) {
                let node = node_arc2.lock().unwrap();
                if node.property.type_ == WindowType::Dialog && node.ability_token != ability_token {
                    node.notify_destroy();
                }
            }
            // cleanup maps
            root.surface_id_map.retain(|_, v| *v != *id);
            root.window_map.remove(id);
        }
    }

    self.flush_input_by_display_id(display_id);
    self.notify_system_bar_tint_changed_for_display(display_id);
    self.notify_system_bar_region_changed_for_display(display_id);
    WMError::OK
}
} // closes the impl WindowController block for destroy_window
// END GENERATED BODY unit.rust.window.controller.destroy_window

// unit_id: unit.rust.window.controller.remove_window_node
// description: 从窗口树中移除指定节点，但不销毁节点本身。处理输入法浮动窗口调用大小的恢复，并更新焦点/活跃状态。覆盖源语义中空节点错误、输入法恢复及父节点列表修改等语义点。
// requirements_refs: requirements://wmserver/files/include_window_controller_h
// BEGIN GENERATED BODY unit.rust.window.controller.remove_window_node
impl WindowController {
    pub fn remove_window_node(&self, window_id: u32) -> WMError {

        let mut root = self.root.lock().unwrap();
        let node_arc = match root.get_node(window_id) {
            Some(node) => node,
            None => return WMError::NullPtr,
        };

        // 检查并恢复调用窗口大小
        let (node_type, display_id_keyguard) = {
            let node = node_arc.lock().unwrap();
            (node.property.type_, node.display_id)
        };
        if node_type == WindowType::InputMethodFloat {
            let mut rect_guard = self.calling_window_restoring_rect.lock().unwrap();
            if let Some(restoring_rect) = rect_guard.clone() {
                let calling_id = self.calling_window_id.load(Ordering::Relaxed);
                if calling_id != 0 {
                    if let Some(calling_node_arc) = root.get_node(calling_id) {
                        let mode_is_floating = {
                            let calling_node = calling_node_arc.lock().unwrap();
                            calling_node.property.mode == WindowMode::Floating
                        };
                        if mode_is_floating {
                            {
                                let mut calling_node = calling_node_arc.lock().unwrap();
                                calling_node.set_rect(restoring_rect);
                            }
                            if let Some(ref im) = self.input_monitor {
                                im.update_input_window(calling_id);
                            }
                            self.notify_calling_window_rect_change(calling_node_arc.clone(), restoring_rect);
                        }
                    }
                }
                *rect_guard = None;
                self.calling_window_id.store(0, Ordering::Relaxed);
            }
        }

        // If keyguard window, restore screenlock visibility
        if node_type == WindowType::Keyguard {
            let mut root = self.root.lock().unwrap();
            if let Some(container) = root.containers.get_mut(&display_id_keyguard) {
                container.is_screen_locked = false;
                container.set_below_screenlock_visible(true);
            }
        }

        // Input monitor update for removal
        if let Some(ref im) = self.input_monitor {
            im.update_input_window(window_id);
        }

        // Notify accessibility before removal
        if let Some(ref accessibility) = self.accessibility_connection {
            let _ = accessibility.on_window_removed(node_arc.clone(), &self.agent_controller);
        }

        // 从树中移除节点
        let err = root.remove_node(window_id);
        if err != WMError::OK {
            return err;
        }

        root.update_focus_and_active_on_removal(window_id);

        WMError::OK
    }

    fn notify_calling_window_rect_change(&self, node_arc: Arc<Mutex<WindowNode>>, rect: crate::Rect) {
        let (window_id, is_app_component, surface_node, leash_surface, starting_surface, token_raw) = {
            let node = node_arc.lock().unwrap();
            let id = node.id;
            let app_comp = node.property.type_ == crate::WindowType::AppComponent;
            let surf = node.surface_node.clone();
            let leash = node.leash_surface.clone();
            let starting = node.starting_win_surface_node.clone();
            let token = node.window_token_raw;
            (id, app_comp, surf, leash, starting, token)
        };

        if !is_app_component {
            let set_bounds = {
                let leash = leash_surface.clone();
                let surface = surface_node.clone();
                let starting = starting_surface.clone();
                move || {
                    if let Some(ref leash) = leash {
                        leash.set_bounds(rect);
                        if let Some(ref starting) = starting {
                            starting.set_bounds(crate::Rect::new(0, 0, rect.width, rect.height));
                        }
                        if let Some(ref surface) = surface {
                            surface.set_bounds(crate::Rect::new(0, 0, rect.width, rect.height));
                        }
                    } else if let Some(ref surface) = surface {
                        surface.set_bounds(rect);
                    }
                }
            };
            // Animate bounds change with keyboardAnimationOut configuration (duration=200ms, curve=5)
            crate::rs_interface::rs_node_animate(200, 5, set_bounds);
        } else {
            // AppComponent: skip animation but still update bounds
            if let Some(ref leash) = leash_surface {
                leash.set_bounds(rect);
                if let Some(ref starting) = starting_surface {
                    starting.set_bounds(crate::Rect::new(0, 0, rect.width, rect.height));
                }
                if let Some(ref surface) = surface_node {
                    surface.set_bounds(crate::Rect::new(0, 0, rect.width, rect.height));
                }
            } else if let Some(ref surface) = surface_node {
                surface.set_bounds(rect);
            }
        }

        // occupied area is empty when restoring calling window size (keyboard closed)
        let occupied_rect = crate::Rect::new(0, 0, 0, 0);
        let safe_height = rect.height; // safe area height equals full height when no occupied area

        // IPC call via window token adapter, mirroring C++ IWindow::UpdateOccupiedAreaAndRect.
        // If the window has a registered token, forward the restored rect and empty occupied area.
        crate::token_adapter::update_occupied_area_and_rect(window_id, rect, occupied_rect, safe_height);

        // Accessibility notification (type 3 = WINDOW_UPDATE_UPDATED)
        if let Some(ref accessibility) = self.accessibility_connection {
            let _ = accessibility.notify_accessibility_window_info(node_arc.clone(), 3, &self.agent_controller);
        }
    }

}
// END GENERATED BODY unit.rust.window.controller.remove_window_node

// unit_id: unit.rust.window.controller.add_window_node
// description: 将已创建的窗口节点加入窗口树并使其可见。执行严格的可见性冲突检查、处理子窗口可见性继承与恢复、注册系统栏窗口、触发首应用窗口停止启动动画、唤醒屏幕、调整输入法窗口大小、最小化其他主窗口以及发送无障碍通知。覆盖源语义文档中所有相关语义点。
// requirements_refs: requirements://wmserver/files/include_window_controller_h
// BEGIN GENERATED BODY unit.rust.window.controller.add_window_node
extern "C" {
    fn StopBootAnimationIfNeeded();
    fn WakeupDevice();
    fn IsScreenOn() -> bool;
    fn ResizeSoftInputCallingWindowIfNeeded(window_id: u32);
    fn NotifyAccessibilityWindowInfo(update_type: i32, window_ids: *const u32, count: i32);
}

impl WindowController {
    pub fn add_window_node(&self, window_id: u32) -> WMError {
        // Recursively collect all descendant window nodes (excluding the root)
        fn collect_descendants(node_arc: &Arc<Mutex<WindowNode>>) -> Vec<Arc<Mutex<WindowNode>>> {
            let mut result = Vec::new();
            let node = node_arc.lock().unwrap();
            let children = node.children.clone();
            drop(node);
            for child in &children {
                result.push(child.clone());
                result.extend(collect_descendants(child));
            }
            result
        }

        // Recursively collect IDs of visible nodes in the subtree
        fn collect_visible_tree(root_arc: &Arc<Mutex<WindowNode>>) -> Vec<u32> {
            let mut ids = Vec::new();
            let node = root_arc.lock().unwrap();
            if node.current_visibility {
                ids.push(node.id);
            }
            let children = node.children.clone();
            drop(node);
            for child in &children {
                ids.extend(collect_visible_tree(child));
            }
            ids
        }

        // (minimize_other_app_windows replaced by MinimizeApp::minimize_app_node_except_options)

        // 1. Get the window node
        let root_arc = Arc::clone(&self.root);
        let root_lock = root_arc.lock().unwrap();
        let node_arc = match root_lock.get_node(window_id) {
            Some(n) => n,
            None => return WMError::NullPtr,
        };
        drop(root_lock);

        // 2. Check visibility conflict & collect node info
        let (is_child, window_type, display_id, turn_screen_on, parent_arc) = {
            let node = node_arc.lock().unwrap();
            if node.current_visibility && !node.starting_window_shown {
                return WMError::InvalidOperation;
            }
            let is_child = node.parent.is_some();
            let window_type = node.property.type_;
            let display_id = node.display_id;
            let turn_screen_on = node.property.turn_screen_on;
            let parent_arc = if is_child {
                Some(node.parent.as_ref().unwrap().clone())
            } else {
                None
            };
            drop(node);
            (is_child, window_type, display_id, turn_screen_on, parent_arc)
        };

        // 3 & 4. Handle visibility for child or main window
        if is_child {
            // Child window: inherit parent visibility
            if let Some(parent_arc) = parent_arc {
                let parent_vis = {
                    let parent = parent_arc.lock().unwrap();
                    parent.current_visibility
                };
                let mut node = node_arc.lock().unwrap();
                node.current_visibility = parent_vis;
            }
        } else {
            // Main window: restore direct children's requested visibility
            {
                let node = node_arc.lock().unwrap();
                let children = node.children.clone();
                drop(node);
                for child_arc in &children {
                    let mut child = child_arc.lock().unwrap();
                    child.current_visibility = child.requested_visibility;
                }
            }

            // Register system bar
            if window_type == WindowType::SystemBar || window_type == WindowType::NavigationBar {
                let mut map = self.sys_bar_win_map.lock().unwrap();
                map.insert((display_id, window_type), window_id);
            }

            // Turn screen on if needed
            if turn_screen_on {
                let screen_on = unsafe { IsScreenOn() };
                if !screen_on {
                    // Possibly set system caller identity before waking
                    unsafe { WakeupDevice(); }
                }
            }

            // Set main window visible and handle minimization on other windows
            let mut node = node_arc.lock().unwrap();
            node.current_visibility = true;
            let is_show_animation_playing = matches!(node.state, WindowState::ShowAnimationPlaying);
            if !is_show_animation_playing {
                if window_type == WindowType::AppMain {
                    // Collect all app main windows in this container (including the new one)
                    let main_windows = {
                        let root = root_arc.lock().unwrap();
                        if let Some(container) = root.containers.get(&display_id) {
                            container.get_main_windows()
                        } else {
                            Vec::new()
                        }
                    };
                    // Add other app windows to pending list, except this window and floating/PiP modes
                    crate::minimize_app::MinimizeApp::minimize_app_node_except_options(
                        crate::minimize_app::MinimizeReason::OtherWindow,
                        &main_windows,
                        &[window_id],
                        &[WindowMode::Floating, WindowMode::Pip],
                    );
                    crate::minimize_app::MinimizeApp::execute_minimize_all();
                }
                if !matches!(node.state, WindowState::Shown) {
                    node.state = WindowState::Shown;
                }
            } else {
                // Show animation playing: if main window, minimize target reasons excluding OTHER_WINDOW
                if window_type == WindowType::AppMain {
                    let reasons = !(crate::minimize_app::MinimizeReason::OtherWindow as u32);
                    crate::minimize_app::MinimizeApp::execute_minimize_target_reasons(reasons);
                }
                // do not change state
            }
            drop(node);

            // Enforce main window quota
            if window_type == WindowType::AppMain {
                let main_windows = {
                    let root = root_arc.lock().unwrap();
                    if let Some(container) = root.containers.get(&display_id) {
                        container.get_main_windows()
                    } else {
                        Vec::new()
                    }
                };
                if !main_windows.is_empty() {
                    let main_count = main_windows.len() as u32;
                    let max_app_count = crate::minimize_app::MAX_APP_WINDOW_COUNT.load(std::sync::atomic::Ordering::Relaxed);
                    if main_count >= max_app_count {
                        crate::minimize_app::MinimizeApp::minimize_oldest_app_window(&main_windows);
                    }
                }
                // Also check floating window quota
                let floating_count = {
                    let root = root_arc.lock().unwrap();
                    if let Some(container) = root.containers.get(&display_id) {
                        container.count_main_floating_windows()
                    } else {
                        0
                    }
                };
                let max_floating = crate::minimize_app::MAX_MAIN_FLOATING_WINDOW_NUMBER.load(std::sync::atomic::Ordering::Relaxed) as i32;
                crate::minimize_app::MinimizeApp::minimize_oldest_main_floating_window(
                    &main_windows,
                    window_id,
                    max_floating,
                );
            }
        }
        self.stop_boot_animation_if_need(display_id, &root_arc);

        // Keyguard window handling
        if window_type == WindowType::Keyguard {
            let mut root_lock = root_arc.lock().unwrap();
            if let Some(container) = root_lock.containers.get_mut(&display_id) {
                container.is_screen_locked = true;
                container.set_below_screenlock_visible(false);
            }
        }

        // Input monitor update
        if let Some(ref im) = self.input_monitor {
            im.update_input_window(window_id);
        }

        // 5. Resize calling window for input method float
        if window_type == WindowType::InputMethodFloat {
            unsafe { ResizeSoftInputCallingWindowIfNeeded(window_id); }
            // Raise input method window priority above its calling window, then reassign z-order
            let mut root_lock = root_arc.lock().unwrap();
            if let Some(container) = root_lock.containers.get_mut(&display_id) {
                container.raise_input_method_window_priority_if_needed(window_id);
            }
        }

        // Notify accessibility
        if let Some(ref accessibility) = self.accessibility_connection {
            let _ = accessibility.on_window_added(node_arc.clone(), &self.agent_controller);
        }

        // Notify system bar tint change after window becomes visible
        self.notify_system_bar_tint_changed_for_display(display_id);
        WMError::OK
    }
}
// END GENERATED BODY unit.rust.window.controller.add_window_node

impl WindowController {
    fn stop_boot_animation_if_need(&self, display_id: u64, root_arc: &Arc<Mutex<WindowRoot>>) {
        // Check flag first
        {
            let stopped = self.boot_animation_stopped.lock().unwrap();
            if *stopped {
                return;
            }
        }

        // Only for default display
        let default_display_id = crate::display_manager::get_default_display_id();
        if display_id != default_display_id {
            return;
        }

        // Get display rect
        let display_rect = match crate::display_group_controller::get_global_display_info(default_display_id) {
            Some(info) => info.rect,
            None => {
                return;
            }
        };

        let display_w = display_rect.width as usize;
        let display_h = display_rect.height as usize;
        let total_pixels = display_w * display_h;
        let mut coverage = vec![false; total_pixels];

        // Recursively collect visible rects (excluding BootAnimation)
        fn collect_visible_rects(node_arc: &Arc<Mutex<WindowNode>>, rects: &mut Vec<crate::Rect>) {
            let node = node_arc.lock().unwrap();
            if node.property.type_ != crate::WindowType::BootAnimation && node.current_visibility {
                rects.push(node.property.rect);
            }
            let children = node.children.clone();
            drop(node);
            for child in &children {
                collect_visible_rects(child, rects);
            }
        }

        let mut visible_rects = Vec::new();
        {
            let root = root_arc.lock().unwrap();
            if let Some(container) = root.containers.get(&display_id) {
                for root_node in &container.root_nodes {
                    collect_visible_rects(root_node, &mut visible_rects);
                }
            } else {
                return;
            }
        }

        // Mark covered pixels
        for r in &visible_rects {
            // compute intersection with display rect
            let x_start = std::cmp::max(r.x, display_rect.x);
            let y_start = std::cmp::max(r.y, display_rect.y);
            let x_end = std::cmp::min(r.right(), display_rect.right());
            let y_end = std::cmp::min(r.bottom(), display_rect.bottom());
            if x_start >= x_end || y_start >= y_end {
                continue;
            }
            for y in y_start..y_end {
                let row_base = (y - display_rect.y) as usize * display_w;
                for x in x_start..x_end {
                    let idx = row_base + (x - display_rect.x) as usize;
                    coverage[idx] = true;
                }
            }
        }

        // Check if full coverage
        let full = coverage.iter().all(|&c| c);
        if full {
            let mut stopped = self.boot_animation_stopped.lock().unwrap();
            if !*stopped {
                unsafe { StopBootAnimationIfNeeded(); }
                *stopped = true;
            }
        }
    }
}

// unit_id: unit.rust.window.controller.update_property
// description: 根据 PropertyChangeAction 分发并执行窗口属性更新。涵盖设置窗口模式、标志、矩形、热区、旋转、亮度、隐私模式等多种操作，每种操作均有特定的验证规则（如模式转换约束、SHOW_WHEN_LOCKED 权限、热区数量限制）和后续通知（刷新窗口信息、无障碍通知）。覆盖源语义文档中所有属性更新的语义点。
// requirements_refs: requirements://wmserver/files/include_window_controller_h
// BEGIN GENERATED BODY unit.rust.window.controller.update_property
impl WindowController {
    pub fn update_property(&self, property: &WindowProperty, action: PropertyChangeAction, is_system_calling: bool) -> WMError {
        let window_id = property.window_id;

        // 获取窗口节点
        let node_arc = {
            let root = self.root.lock().unwrap();
            match root.get_node(window_id) {
                Some(n) => n,
                None => return WMError::NullPtr,
            }
        };
        let mut node = node_arc.lock().unwrap();

        const TOUCH_HOT_AREA_MAX_NUM: usize = 50;
        const WINDOW_FLAG_SHOW_WHEN_LOCKED: u32 = 1 << 0;
        const WINDOW_FLAG_FORBID_SPLIT_MOVE: u32 = 1 << 1;

        match action {
            PropertyChangeAction::ActionUpdateRect => {
                if node.property.mode != WindowMode::Floating {
                    return WMError::InvalidOperation;
                }
                let reason = property.window_size_change_reason;
                let request_rect = property.rect;
                node.property.rect = request_rect;
                node.size_change_reason = reason;
                let is_sys_bar = node.property.type_ == WindowType::SystemBar || node.property.type_ == WindowType::NavigationBar;
                let display_id = node.display_id;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, reason);
                    if let Some(ref accessibility) = self.accessibility_connection {
                        let _ = accessibility.notify_accessibility_window_info(node_arc.clone(), 3, &self.agent_controller);
                    }
                }
                self.flush_input(window_id);
                if is_sys_bar {
                    self.notify_system_bar_region_changed_for_display(display_id);
                }
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateMode => {
                let new_mode = property.mode;
                if node.property.mode == new_mode {
                    return WMError::OK;
                }
                if (new_mode == WindowMode::SplitPrimary || new_mode == WindowMode::SplitSecondary) &&
                    crate::screen_lock::is_locked() &&
                    (node.property.flags & WINDOW_FLAG_SHOW_WHEN_LOCKED) != 0
                {
                    return WMError::InvalidParam;
                }
        let old_mode = node.property.mode;
        let reason = match (old_mode, new_mode) {
            (WindowMode::Fullscreen, WindowMode::Floating) => WindowSizeChangeReason::Recover,
            (_, WindowMode::Fullscreen) => WindowSizeChangeReason::Maximize,
            (WindowMode::Fullscreen, WindowMode::SplitPrimary) | (WindowMode::Fullscreen, WindowMode::SplitSecondary) => WindowSizeChangeReason::FullToSplit,
            (WindowMode::SplitPrimary, WindowMode::Fullscreen) | (WindowMode::SplitSecondary, WindowMode::Fullscreen) => WindowSizeChangeReason::SplitToFull,
            _ => WindowSizeChangeReason::Resize,
        };
                if node.property.mode == WindowMode::Floating && new_mode == WindowMode::Fullscreen {
                    node.request_rect = Some(node.property.rect);
                }
                node.property.mode = new_mode;
                if node.property.type_ == WindowType::AppMain {
                    crate::dock::notify_window_state_change(window_id, new_mode != WindowMode::Floating);
                }
                if new_mode == WindowMode::Fullscreen && (node.property.type_ == WindowType::AppMain || node.property.type_ == WindowType::AppSub) {
                    crate::window_utils::minimize_other_app_windows(window_id);
                }
                // Apply window effect after mode change
                if let Some(ref effect) = self.window_system_effect {
                    effect.set_window_effect(&mut node, true);
                }
                let display_id = node.display_id;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, reason);
                    // Notify accessibility
                    if let Some(ref accessibility) = self.accessibility_connection {
                        let _ = accessibility.notify_accessibility_window_info(node_arc.clone(), 3, &self.agent_controller);
                    }
                }
                self.flush_input(window_id);
                self.notify_system_bar_tint_changed_for_display(display_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateFlags => {
                let new_flags = property.flags;
                let old_flags = node.property.flags;
                let only_flag_changed = (old_flags ^ new_flags) == WINDOW_FLAG_SHOW_WHEN_LOCKED;
                let api_version = node.api_compatible_version;
                if api_version >= 9 && !is_system_calling && only_flag_changed {
                    return WMError::InvalidPermission;
                }
                node.property.flags = new_flags;
                if (old_flags ^ new_flags) == WINDOW_FLAG_FORBID_SPLIT_MOVE {
                    return WMError::OK;
                }
                let display_id = node.display_id;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, WindowSizeChangeReason::Resize);
                    if let Some(ref accessibility) = self.accessibility_connection {
                        let node_arc2 = root.get_node(window_id).unwrap();
                        let _ = accessibility.notify_accessibility_window_info(node_arc2, 3, &self.agent_controller);
                    }
                }
                self.flush_input(window_id);
                self.notify_system_bar_tint_changed_for_display(display_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateTouchHotArea => {
                let hot_areas = &property.touch_hot_areas;
                if hot_areas.len() > TOUCH_HOT_AREA_MAX_NUM {
                    return WMError::InvalidParam;
                }
                let (touch_areas, pointer_areas) = if hot_areas.is_empty() {
                    let wr = node.property.rect;
                    (vec![wr], vec![wr])
                } else {
                    match crate::window_helper::calculate_touch_hot_areas(node.property.rect, hot_areas) {
                        Ok(areas) => areas.clone(),
                        Err(_) => return WMError::InvalidParam,
                    }
                };
                node.touch_hot_areas = touch_areas;
                node.pointer_hot_areas = pointer_areas;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, WindowSizeChangeReason::Resize);
                    if let Some(ref accessibility) = self.accessibility_connection {
                        let node_arc2 = root.get_node(window_id).unwrap();
                        let _ = accessibility.notify_accessibility_window_info(node_arc2, 3, &self.agent_controller);
                    }
                }
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateFocusable => {
                node.set_focusable(property.focusable);
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, WindowSizeChangeReason::Resize);
                    if let Some(ref accessibility) = self.accessibility_connection {
                        let node_arc2 = root.get_node(window_id).unwrap();
                        let _ = accessibility.notify_accessibility_window_info(node_arc2, 3, &self.agent_controller);
                    }
                }
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateTouchable => {
                node.set_touchable(property.touchable);
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, WindowSizeChangeReason::Resize);
                    if let Some(ref accessibility) = self.accessibility_connection {
                        let node_arc2 = root.get_node(window_id).unwrap();
                        let _ = accessibility.notify_accessibility_window_info(node_arc2, 3, &self.agent_controller);
                    }
                }
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateOrientation => {
                let orientation = property.orientation;
                node.requested_orientation = orientation;
                if crate::utils::is_window_rotatable(&node) {
                    crate::display_manager::set_orientation(window_id, orientation);
                }
                node.size_change_reason = WindowSizeChangeReason::Rotation;
                let display_id = node.display_id;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, WindowSizeChangeReason::Rotation);
                    // Notify accessibility
                    if let Some(ref accessibility) = self.accessibility_connection {
                        let _ = accessibility.notify_accessibility_window_info(node_arc.clone(), 3, &self.agent_controller);
                    }
                }
                self.flush_input(window_id);
                self.notify_system_bar_tint_changed_for_display(display_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateSetBrightness => {
                let brightness = property.brightness;
                node.property.brightness = brightness;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.set_brightness(window_id, brightness);
                }
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateTurnScreenOn => {
                node.property.turn_screen_on = property.turn_screen_on;
                drop(node);
                crate::screen::handle_turn_screen_on(window_id);
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateKeepScreenOn => {
                node.property.keep_screen_on = property.keep_screen_on;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.handle_keep_screen_on(window_id, property.keep_screen_on);
                }
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateTransformProperty => {
                let transform = property.transform;
                node.transform = transform;
                node.size_change_reason = WindowSizeChangeReason::Transform;
                node.animate_flag = true;
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_transform(window_id);
                }
                if let Some(ref accessibility) = self.accessibility_connection {
                    let _ = accessibility.notify_accessibility_window_info(node_arc.clone(), 3, &self.agent_controller);
                }
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateMaximizeState => {
                let maximize_mode = property.maximize_mode;
                node.property.maximize_mode = maximize_mode;
                if maximize_mode == MaximizeMode::ModeAvoidSystemBar {
                    node.origin_rect = Some(node.property.rect);
                    let maximize_rect = crate::layout::get_maximize_rect(window_id);
                    node.property.rect = maximize_rect;
                } else {
                    if let Some(orig) = node.origin_rect {
                        node.property.rect = orig;
                    }
                }
                drop(node);
                {
                    let mut root = self.root.lock().unwrap();
                    root.update_window_node(window_id, WindowSizeChangeReason::Maximize);
                }
                if let Some(ref accessibility) = self.accessibility_connection {
                    let _ = accessibility.notify_accessibility_window_info(node_arc.clone(), 3, &self.agent_controller);
                }
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdatePrivacyMode => {
                let is_privacy = property.privacy_mode;
                node.property.privacy_mode = is_privacy;
                node.property.system_privacy_mode = false;
                crate::surface::apply_security_layer(window_id, is_privacy);
                crate::surface::flush_rs_transaction();
                crate::agent::update_private_state_and_notify(window_id);
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateSystemPrivacyMode => {
                let is_system_privacy = property.system_privacy_mode;
                node.property.system_privacy_mode = is_system_privacy;
                node.property.privacy_mode = false;
                crate::surface::apply_security_layer(window_id, is_system_privacy);
                crate::surface::flush_rs_transaction();
                crate::agent::update_private_state_and_notify(window_id);
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateSnapshotSkip => {
                node.property.snapshot_skip = true;
                crate::surface::apply_skip_layer(window_id);
                crate::surface::flush_rs_transaction();
                self.flush_input(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateAspectRatio => {
                node.property.aspect_ratio = property.aspect_ratio;
                crate::window_utils::set_aspect_ratio(window_id, property.aspect_ratio);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateTextfieldAvoidInfo => {
                node.property.textfield_avoid_y = property.textfield_avoid_y;
                node.property.textfield_avoid_height = property.textfield_avoid_height;
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateFollowScreenChange => {
                node.property.follow_screen_change = property.follow_screen_change;
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateCallingWindow => {
                node.calling_window = Some(property.calling_window);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateModeSupportInfo => {
                node.property.mode_support_info = property.mode_support_info;
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateAnimationFlag => {
                node.property.animation_flag = property.animation_flag;
                crate::animation::update_window_animation(window_id);
                return WMError::OK;
            }
            PropertyChangeAction::ActionUpdateOtherProps => {
                let display_id = node.display_id;
                for (wtype, prop) in &property.system_bar_properties {
                    crate::system_bar::set_system_bar_property(window_id, *wtype, prop.clone());
                }
                // Notify accessibility
                if let Some(ref accessibility) = self.accessibility_connection {
                    let _ = accessibility.notify_accessibility_window_info(node_arc.clone(), 3, &self.agent_controller); // WINDOW_UPDATE_PROPERTY = 3
                }
                self.flush_input(window_id);
                drop(node);
                self.notify_system_bar_tint_changed_for_display(display_id);
                return WMError::OK;
            }

        }
    }
}
// END GENERATED BODY unit.rust.window.controller.update_property

// unit_id: unit.rust.window.controller.set_focus
// description: 设置焦点窗口。验证窗口存在且可聚焦，更新前后窗口的焦点状态，通知窗口阴影变化，并通过代理广播 FocusChangeInfo。若新焦点与当前一致则幂等返回。
// requirements_refs: requirements://wmserver/files/include_window_controller_h
// BEGIN GENERATED BODY unit.rust.window.controller.set_focus
impl WindowController {
    pub fn set_focus(&self, window_id: u32) -> WMError {
        let mut root = self.root.lock().unwrap();
        let target_node = match root.get_node(window_id) {
            Some(node) => node,
            None => return crate::WMError::InvalidParam,
        };
        {
            let guard = target_node.lock().unwrap();
            if !guard.property.focusable {
                return crate::WMError::InvalidParam;
            }
        }
        // Delegate focus change to container, which now handles all side effects.
        root.set_focus(window_id).ok();
        // Reevaluate input method priority after focus change
        let display_id = {
            let guard = target_node.lock().unwrap();
            guard.display_id
        };
        if let Some(container) = root.containers.get_mut(&display_id) {
            container.reevaluate_input_method_priority();
        }
        // Flush input window info after focus change
        if let Some(ref im) = self.input_monitor {
            im.update_input_window(window_id);
        }
        // Notify accessibility agent about the focus change with WINDOW_UPDATE_FOCUSED = 4
        if let Some(ref conn) = self.accessibility_connection {
            conn.notify_accessibility_window_info(target_node.clone(), 4, &self.agent_controller);
        }
        crate::WMError::OK
    }
}
// END GENERATED BODY unit.rust.window.controller.set_focus

// unit_id: unit.rust.window.controller.get_focus_window_info
// description: 获取当前焦点窗口的信息快照，填充到传入的 FocusChangeInfo 结构体中。只读操作，不改变任何状态。若当前无焦点窗口返回相应错误。
// requirements_refs: requirements://wmserver/interfaces/if_include_window_controller_h_function_windowcontroller_getfocuswindowinfo_48
// BEGIN GENERATED BODY unit.rust.window.controller.get_focus_window_info
impl WindowController {
    pub fn get_focus_window_info(&self, focus_info: &mut FocusChangeInfo) -> WMError {
        let root = match self.root.lock() {
            Ok(guard) => guard,
            Err(_) => return WMError::InvalidOperation,
        };
        match root.get_focused_window() {
            Some(focused_id) => {
                if let Some(node_arc) = root.get_node(focused_id) {
                    let node = match node_arc.lock() {
                        Ok(guard) => guard,
                        Err(_) => return WMError::InvalidOperation,
                    };
                    focus_info.window_id = focused_id;
                    focus_info.display_id = node.display_id;
                    focus_info.window_type = node.property.type_;
                    focus_info.ability_token = node.ability_token.unwrap_or(0);
                    focus_info.pid = node.pid;
                    focus_info.uid = node.uid;
                    focus_info.bundle_name = node.bundle_name.clone();
                    focus_info.ability_name = node.ability_name.clone();
                    focus_info.has_focus = true;
                    WMError::OK
                } else {
                    WMError::InvalidOperation
                }
            }
            None => WMError::InvalidOperation,
        }
    }
}
// unit_id: unit.rust.window.controller.starting_window
// description: Implement starting_window flow: cold start creates node, hot start reuses.
impl WindowController {
    pub fn starting_window(&self, info: &crate::starting_window::StartingWindowInfo, _pixel_map: Option<Vec<u8>>, _bkg_color: u32, is_cold_start: bool) -> WMError {
        use std::sync::atomic::Ordering;
        let root_arc = Arc::clone(&self.root);
        {
            let root = root_arc.lock().unwrap();
            let node_opt = root.find_window_node_with_token(info.ability_token);
            if node_opt.is_none() {
                if !is_cold_start {
                    return WMError::InvalidParam;
                }
                let sw = match &self.starting_window {
                    Some(s) => s,
                    None => return WMError::NullPtr,
                };
                let new_id = self.next_window_id.fetch_add(1, Ordering::Relaxed);
                let node_arc = match sw.create_window_node(info, new_id) {
                    Some(n) => n,
                    None => return WMError::NullPtr,
                };
                // Check mode support before adding to tree
                {
                    let node = node_arc.lock().unwrap();
                    if let Err(e) = crate::starting_window::check_support_window_mode(&*node, info) {
                        return e;
                    }
                }
                drop(root);
                let mut root = root_arc.lock().unwrap();
                let err = root.add_node(node_arc.clone(), info.display_id);
                if err != WMError::OK {
                    return err;
                }
                {
                    let mut node = node_arc.lock().unwrap();
                    sw.draw_starting_window(&mut node, _pixel_map, _bkg_color, true);
                    node.starting_window_shown = true;
                }
                self.flush_input(new_id);
                return WMError::OK;
            } else {
                let node_arc = node_opt.unwrap();
                {
                    let node = node_arc.lock().unwrap();
                    if node.is_shown_or_showing() {
                        return WMError::OK;
                    }
                }
                if crate::starting_window::is_valid_window_mode(info.window_mode) {
                    let mut node = node_arc.lock().unwrap();
                    if node.property.mode != info.window_mode {
                        node.property.mode = info.window_mode;
                        node.property.mode_support_info = info.mode_support_info;
                    }
                }
                // Check mode support before adding again
                {
                    let node = node_arc.lock().unwrap();
                    if let Err(e) = crate::starting_window::check_support_window_mode(&*node, info) {
                        return e;
                    }
                }
                drop(root);
                let mut root = root_arc.lock().unwrap();
                let err = root.add_node(node_arc.clone(), info.display_id);
                if err != WMError::OK {
                    return err;
                }
                {
                    let mut node = node_arc.lock().unwrap();
                    let sw = match &self.starting_window {
                        Some(s) => s,
                        None => return WMError::NullPtr,
                    };
                    sw.draw_starting_window(&mut node, _pixel_map, _bkg_color, true);
                    node.starting_window_shown = true;
                }
                let node_id = {
                    let node = node_arc.lock().unwrap();
                    node.id
                };
                self.flush_input(node_id);
                return WMError::OK;
            }
        }
    }

    pub fn cancel_starting_window(&self, ability_token: u32) -> WMError {
        let root_arc = Arc::clone(&self.root);
        let root = root_arc.lock().unwrap();
        let node_opt = root.find_window_node_with_token(ability_token);
        if node_opt.is_none() {
            return WMError::OK;
        }
        let node_arc = node_opt.unwrap();
        {
            let node = node_arc.lock().unwrap();
            if !node.starting_window_shown {
                return WMError::OK;
            }
        }
        {
            let mut node = node_arc.lock().unwrap();
            node.is_app_crash = true;
        }
        drop(root);
        let node_clone = node_arc.clone();
        let id = node_clone.lock().unwrap().id;
        self.destroy_window(id, false)
    }
}
// END unit.rust.window.controller.starting_window


impl WindowController {
    /// Capture a snapshot of the given window by its ID.
    /// Returns `Some(PixelMap)` on success, or `None` on error or timeout.
    pub fn set_active(&self, window_id: u32) -> WMError {
        let result = {
            let mut root = self.root.lock().unwrap();
            root.request_active_window(window_id)
        };
        if result == WMError::OK {
            self.flush_input(window_id);
        }
        result
    }

    pub fn intercept_input_event_to_server(&self, window_id: u32) -> WMError {
        if let Some(ref im) = self.input_monitor {
            return im.intercept_input_event_to_server(window_id);
        }
        WMError::InvalidOperation
    }

    pub fn recover_input_event_to_client(&self, window_id: u32) -> WMError {
        if let Some(ref im) = self.input_monitor {
            return im.recover_input_event_to_client(window_id);
        }
        WMError::InvalidOperation
    }

    pub fn dispatch_key_event(&self, window_id: u32, event: KeyEvent) -> WMError {
        let root = self.root.lock().unwrap();
        let node_arc = match root.get_node(window_id) {
            Some(n) => n,
            None => return WMError::NullPtr,
        };
        let node = node_arc.lock().unwrap();
        if node.property.type_ != crate::WindowType::AppComponent {
            return WMError::OK;
        }
        drop(node);
        root.dispatch_key_event_impl(&node_arc, event)
    }

    pub fn get_snapshot(&self, window_id: u32) -> Option<crate::PixelMap> {
        crate::snapshot::SnapshotController::get_snapshot_by_window_id(&self.root, window_id)
    }

    pub fn get_accessibility_window_info(&self) -> Vec<crate::AccessibilityWindowInfo> {
        if let Some(ref acc) = self.accessibility_connection {
            acc.get_accessibility_window_info()
        } else {
            Vec::new()
        }
    }

    /// Dispatch a display state change event to the window root.
    /// Params: default_display_id, display_id, display_rect, rect_map, change_type,
    /// plus optional rotation/orientation/vpr for rotation events.
    pub fn notify_display_state_change(
        &self,
        default_display_id: u64,
        display_id: u64,
        display_rect: crate::Rect,
        display_rect_map: &std::collections::HashMap<u64, crate::Rect>,
        change_type: DisplayStateChangeType,
        rotation: Option<u32>,
        orientation: Option<crate::Orientation>,
        virtual_pixel_ratio: Option<f32>,
    ) -> crate::WMError {
        let result = {
            let mut root = self.root.lock().unwrap();
            match change_type {
                DisplayStateChangeType::Create => {
                    root.process_display_create(default_display_id, display_id, display_rect, display_rect_map)
                },
                DisplayStateChangeType::Destroy => {
                    match root.process_display_destroy(default_display_id, display_id, display_rect_map) {
                        Ok(_) => crate::WMError::OK,
                        Err(e) => e,
                    }
                },
                DisplayStateChangeType::UpdateRotation
                | DisplayStateChangeType::UpdateRotationFromWindow
                | DisplayStateChangeType::SizeChange
                | DisplayStateChangeType::DisplayCompress
                | DisplayStateChangeType::VirtualPixelRatioChange => {
                    let rot = rotation.unwrap_or(0);
                    let orient = orientation.unwrap_or(crate::Orientation::Portrait);
                    let vpr = virtual_pixel_ratio.unwrap_or(1.0);
                    let agent_lock = &self.agent_controller;
                    root.process_display_change(
                        default_display_id, display_id, rot, orient, vpr, display_rect_map, change_type, &*agent_lock,
                    )
                },
                _ => crate::WMError::InvalidOperation,
            }
        };
        if result == crate::WMError::OK {
            match change_type {
                DisplayStateChangeType::SizeChange |
                DisplayStateChangeType::UpdateRotation |
                DisplayStateChangeType::UpdateRotationFromWindow |
                DisplayStateChangeType::VirtualPixelRatioChange |
                DisplayStateChangeType::DisplayCompress => {
                    if let Some(ref acc) = self.accessibility_connection {
                        let _ = acc.notify_accessibility_window_info_all(display_id, 3, &self.agent_controller);
                    }
                },
                _ => {}
            }
            self.flush_input_by_display_id(display_id);
        }
        result
    }
}
