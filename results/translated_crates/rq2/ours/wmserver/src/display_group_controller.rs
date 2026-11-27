use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{
    WMError, WindowType, Rect, WindowSizeChangeReason, DisplayInfo, SystemBarProperty, Orientation,
    window_node::{WindowNode, WindowNodeContainer},
};

/// Mirror of C++ `DisplayStateChangeType` used in ProcessDisplayChange.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DisplayStateChangeType {
    Create,
    Destroy,
    UpdateRotation,
    UpdateRotationFromWindow,
    DisplayCompress,
    SizeChange,
    VirtualPixelRatioChange,
}

/// Mirror of C++ `WindowRootNodeType` for grouping windows in display tree.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WindowRootNodeType {
    AppWindowNode = 0,
    AboveWindowNode = 1,
    BelowWindowNode = 2,
}

/// Per‑display tint state
#[derive(Clone, PartialEq, Debug)]
pub struct SysBarTint {
    pub window_type: WindowType,
    pub prop: SystemBarProperty,
    pub rect: Rect,
}

impl SysBarTint {
    pub fn new(window_type: WindowType) -> Self {
        SysBarTint {
            window_type,
            prop: SystemBarProperty {
                enable: true,
                background_color: 0xFF000000,
                content_color: 0xFFFFFFFF,
                enable_animation: false,
                setting_flag: 0,
            },
            rect: Rect::new(0, 0, 0, 0),
        }
    }
}

pub trait LayoutPolicyApi: Send + Sync {
    fn process_display_create(&mut self, display_id: u64, display_rect_map: &HashMap<u64, Rect>);
    fn process_display_destroy(&mut self, display_id: u64, display_rect_map: &HashMap<u64, Rect>);
    fn process_display_size_change_or_rotation(&mut self, display_id: u64, display_rect_map: &HashMap<u64, Rect>);
    fn get_divider_rect(&self, display_id: u64, display_rect: Rect) -> Rect {
        display_rect
    }
    fn set_split_divider_window_rects(&mut self, _display_id: u64, _rects: &[crate::Rect]) {
        // default no-op, implementors may override
    }
    fn process_display_vpr_change(&mut self, _display_id: u64) {}
}

#[derive(Debug)]
pub struct WindowPair {
    pub display_id: u64,
    all_split_app_windows_restoring: Arc<AtomicBool>,
    divider_rect: Arc<Mutex<Option<crate::Rect>>>,
}

impl WindowPair {
    pub fn new(display_id: u64) -> Self {
        WindowPair {
            display_id,
            all_split_app_windows_restoring: Arc::new(AtomicBool::new(false)),
            divider_rect: Arc::new(Mutex::new(None)),
        }
    }

    pub fn get_restoring_flag(&self) -> Arc<AtomicBool> {
        self.all_split_app_windows_restoring.clone()
    }

    pub fn set_all_split_app_windows_restoring(&self, val: bool) {
        self.all_split_app_windows_restoring.store(val, Ordering::SeqCst);
    }

    pub fn get_divider_window_rect(&self) -> Option<crate::Rect> {
        *self.divider_rect.lock().unwrap()
    }

    pub fn set_divider_window_rect(&self, rect: Option<crate::Rect>) {
        *self.divider_rect.lock().unwrap() = rect;
    }

    pub fn set_divider_rect(&self, rect: Rect) {
        *self.divider_rect.lock().unwrap() = Some(rect);
        eprintln!("WindowPair set_divider_rect display {} {:?}", self.display_id, rect);
    }

    pub fn rotate_divider_window(&self, rect: Rect) {
        eprintln!("WindowPair rotate_divider_window display {} {:?}", self.display_id, rect);
    }

    pub fn update_split_ratio_points(&self) {
        eprintln!("WindowPair update_split_ratio_points display {}", self.display_id);
    }

    pub fn set_split_ratio_config(&self, ratio: f32) {
        eprintln!("WindowPair set_split_ratio_config display {} ratio {}", self.display_id, ratio);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AvoidPosType {
    Top,
    Bottom,
    Left,
    Right,
}

impl AvoidPosType {
    fn from_rect(system_bar_rect: Rect, display_rect: Rect) -> Option<Self> {
        if system_bar_rect.y == display_rect.y && system_bar_rect.width == display_rect.width {
            Some(AvoidPosType::Top)
        } else if system_bar_rect.y + system_bar_rect.height as i32 == display_rect.y + display_rect.height as i32
            && system_bar_rect.width == display_rect.width {
            Some(AvoidPosType::Bottom)
        } else if system_bar_rect.x == display_rect.x && system_bar_rect.height == display_rect.height {
            Some(AvoidPosType::Left)
        } else if system_bar_rect.x + system_bar_rect.width as i32 == display_rect.x + display_rect.width as i32
            && system_bar_rect.height == display_rect.height {
            Some(AvoidPosType::Right)
        } else {
            None
        }
    }
}

fn compute_limit_rect(sys_bar_node_map: &HashMap<WindowType, Option<Arc<Mutex<WindowNode>>>>, display_rect: Rect) -> Rect {
    let mut rect = display_rect;
    for node_opt in sys_bar_node_map.values() {
        if let Some(node_arc) = node_opt {
            if let Ok(node) = node_arc.lock() {
                let bar_rect = node.property.rect;
                if let Some(avoid_type) = AvoidPosType::from_rect(bar_rect, display_rect) {
                    match avoid_type {
                        AvoidPosType::Top => {
                            let offset = bar_rect.y + bar_rect.height as i32 - rect.y;
                            if offset > 0 {
                                rect.y += offset;
                                rect.height = (rect.height as i32 - offset).max(0) as u32;
                            }
                        }
                        AvoidPosType::Bottom => {
                            let offset = rect.y + rect.height as i32 - bar_rect.y;
                            if offset > 0 {
                                rect.height = (rect.height as i32 - offset).max(0) as u32;
                            }
                        }
                        AvoidPosType::Left => {
                            let offset = bar_rect.x + bar_rect.width as i32 - rect.x;
                            if offset > 0 {
                                rect.x += offset;
                                rect.width = (rect.width as i32 - offset).max(0) as u32;
                            }
                        }
                        AvoidPosType::Right => {
                            let offset = rect.x + rect.width as i32 - bar_rect.x;
                            if offset > 0 {
                                rect.width = (rect.width as i32 - offset).max(0) as u32;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    rect
}

#[derive(Debug, Clone, PartialEq)]
pub struct PerDisplayInfo {
    pub rect: Rect,
    pub rotation: u32,
    pub orientation: Orientation,
    pub virtual_pixel_ratio: f32,
}

impl PerDisplayInfo {
    fn new() -> Self {
        PerDisplayInfo {
            rect: Rect::new(0, 0, 0, 0),
            rotation: 0,
            orientation: Orientation::Portrait,
            virtual_pixel_ratio: 1.0,
        }
    }
}

pub struct DisplayGroupController {
    pub sys_bar_node_maps: HashMap<u64, HashMap<WindowType, Option<Arc<Mutex<WindowNode>>>>>,
    pub sys_bar_tint_maps: HashMap<u64, HashMap<WindowType, SysBarTint>>,
    pub display_group_window_tree: HashMap<u64, HashMap<WindowRootNodeType, Vec<Arc<Mutex<WindowNode>>>>>,
    pub window_pair_map: HashMap<u64, WindowPair>,
    default_display_id: u64,
    pub display_infos: HashMap<u64, PerDisplayInfo>,
    layout_policy: Option<Box<dyn LayoutPolicyApi>>,
}

impl DisplayGroupController {
    pub fn new() -> Self {
        DisplayGroupController {
            sys_bar_node_maps: HashMap::new(),
            sys_bar_tint_maps: HashMap::new(),
            display_group_window_tree: HashMap::new(),
            window_pair_map: HashMap::new(),
            default_display_id: 0,
            display_infos: HashMap::new(),
            layout_policy: None,
        }
    }

    pub fn set_layout_policy(&mut self, lp: Box<dyn LayoutPolicyApi>) {
        self.layout_policy = Some(lp);
    }

    pub fn compute_and_update_limit_rect(&self, display_id: u64) {
        let display_rect = self.display_infos.get(&display_id).map(|d| d.rect).unwrap_or(Rect::new(0, 0, 0, 0));
        let sys_bar_node_map = self.sys_bar_node_maps.get(&display_id).cloned().unwrap_or_else(HashMap::new);
        let limit_rect = compute_limit_rect(&sys_bar_node_map, display_rect);
        crate::layout::CascadeLayout::set_limit_rect(display_id, limit_rect);
    }

    pub fn init_new_display(&mut self, display_id: u64) {
        if self.sys_bar_node_maps.contains_key(&display_id) {
            return;
        }
        let mut sys_bar_node_map: HashMap<WindowType, Option<Arc<Mutex<WindowNode>>>> = HashMap::new();
        sys_bar_node_map.insert(WindowType::SystemBar, None);
        sys_bar_node_map.insert(WindowType::NavigationBar, None);
        self.sys_bar_node_maps.insert(display_id, sys_bar_node_map);

        let mut sys_bar_tint_map: HashMap<WindowType, SysBarTint> = HashMap::new();
        sys_bar_tint_map.insert(WindowType::SystemBar, SysBarTint::new(WindowType::SystemBar));
        sys_bar_tint_map.insert(WindowType::NavigationBar, SysBarTint::new(WindowType::NavigationBar));
        self.sys_bar_tint_maps.insert(display_id, sys_bar_tint_map);

        let mut tree: HashMap<WindowRootNodeType, Vec<Arc<Mutex<WindowNode>>>> = HashMap::new();
        tree.insert(WindowRootNodeType::AppWindowNode, Vec::new());
        tree.insert(WindowRootNodeType::AboveWindowNode, Vec::new());
        tree.insert(WindowRootNodeType::BelowWindowNode, Vec::new());
        self.display_group_window_tree.insert(display_id, tree);

        let window_pair = WindowPair::new(display_id);
        self.window_pair_map.insert(display_id, window_pair);

        self.display_infos.entry(display_id).or_insert_with(PerDisplayInfo::new);
    }

    pub fn process_display_create(
        &mut self,
        default_display_id: u64,
        display_id: u64,
        display_rect: Rect,
        display_rect_map: &HashMap<u64, Rect>,
        container: Option<&mut WindowNodeContainer>,
    ) -> WMError {
        self.default_display_id = default_display_id;
        self.init_new_display(display_id);

        if let Some(info) = self.display_infos.get_mut(&display_id) {
            info.rect = display_rect;
            set_global_display_info(display_id, info.clone());
        }
        self.compute_and_update_limit_rect(display_id);

        self.process_cross_nodes(default_display_id, DisplayStateChangeType::Create);
        if let Some(container) = container {
            self.update_display_group_window_tree(display_id, container);
        }
        if let Some(ref mut lp) = self.layout_policy {
            lp.process_display_create(display_id, display_rect_map);
        }
        self.process_window_pair_when_display_change(false);
        WMError::OK
    }

    pub fn process_display_destroy(
        &mut self,
        default_display_id: u64,
        display_id: u64,
        display_rect_map: &HashMap<u64, Rect>,
        container: &mut WindowNodeContainer,
        window_map: &HashMap<u32, Arc<Mutex<WindowNode>>>,
    ) -> (WMError, Vec<u32>) {
        self.default_display_id = default_display_id;
        if display_id == default_display_id {
            eprintln!("[DGC] attempt to destroy default display {}, ignoring", display_id);
            return (WMError::OK, Vec::new());
        }

        let mut destroyed_window_ids: Vec<u32> = Vec::new();
        self.process_not_cross_nodes_on_destroyed_display(display_id, &mut destroyed_window_ids, container);

        self.process_cross_nodes(default_display_id, DisplayStateChangeType::Destroy);
        self.update_display_group_window_tree(display_id, container);
        self.clear_map_of_destroyed_display(display_id);
        if let Some(ref mut lp) = self.layout_policy {
            lp.process_display_destroy(display_id, display_rect_map);
        }
        self.process_window_pair_when_display_change(false);

        self.move_not_showing_window_to_default_display(display_id, window_map);

        (WMError::OK, destroyed_window_ids)
    }

    pub fn process_display_change(
        &mut self,
        default_display_id: u64,
        display_id: u64,
        rotation: u32,
        orientation: Orientation,
        virtual_pixel_ratio: f32,
        display_rect_map: &HashMap<u64, Rect>,
        change_type: DisplayStateChangeType,
        agent_controller: &crate::agent::WindowManagerAgentController,
        container: Option<&mut WindowNodeContainer>,
    ) -> WMError {
        self.default_display_id = default_display_id;
        if let Some(info) = self.display_infos.get_mut(&display_id) {
            info.rotation = rotation;
            info.orientation = orientation;
            info.virtual_pixel_ratio = virtual_pixel_ratio;
            set_global_display_info(display_id, info.clone());
        }

        self.process_cross_nodes(default_display_id, change_type);

        if let Some(container) = container {
            self.update_display_group_window_tree(display_id, container);
        }

        self.compute_and_update_limit_rect(display_id);

        match change_type {
            DisplayStateChangeType::UpdateRotation
            | DisplayStateChangeType::UpdateRotationFromWindow => {
                self.update_node_size_change_reason_with_rotation(display_id, display_rect_map);
                if let Some(ref mut lp) = self.layout_policy {
                    lp.process_display_size_change_or_rotation(display_id, display_rect_map);
                }
                let tint_map = self.sys_bar_tint_maps.entry(display_id).or_insert_with(HashMap::new);
                let node_map = self.sys_bar_node_maps.entry(display_id).or_insert_with(HashMap::new);
                crate::system_bar_tint::notify_if_system_bar_region_changed(
                    display_id, tint_map, node_map, agent_controller);
                self.process_window_pair_when_display_change(true);
            }
            DisplayStateChangeType::DisplayCompress | DisplayStateChangeType::SizeChange => {
                self.update_node_size_change_reason_with_rotation(display_id, display_rect_map);
                if let Some(ref mut lp) = self.layout_policy {
                    lp.process_display_size_change_or_rotation(display_id, display_rect_map);
                }
                let tint_map = self.sys_bar_tint_maps.entry(display_id).or_insert_with(HashMap::new);
                let node_map = self.sys_bar_node_maps.entry(display_id).or_insert_with(HashMap::new);
                crate::system_bar_tint::notify_if_system_bar_region_changed(
                    display_id, tint_map, node_map, agent_controller);
                self.process_window_pair_when_display_change(true);
            }
            DisplayStateChangeType::VirtualPixelRatioChange => {
                if let Some(ref mut lp) = self.layout_policy {
                    lp.process_display_vpr_change(display_id);
                }
            }
            _ => {}
        }
        WMError::OK
    }

    pub fn update_node_size_change_reason_with_rotation(&self, display_id: u64, display_rect_map: &HashMap<u64, Rect>) {
        let root_types = [
            WindowRootNodeType::AboveWindowNode,
            WindowRootNodeType::AppWindowNode,
            WindowRootNodeType::BelowWindowNode,
        ];
        for root_type in &root_types {
            let nodes = match self.get_window_nodes_by_display_id_and_root_type(display_id, *root_type) {
                Some(v) => v.clone(),
                None => continue,
            };
            for node_arc in nodes {
                let mut node = match node_arc.lock() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                if node.property.type_ == WindowType::DockSlide {
                    continue;
                }
                if node.property.type_ == WindowType::SystemBar
                    || node.property.type_ == WindowType::NavigationBar
                {
                    drop(node);
                    self.process_system_bar_rotation(&node_arc, display_rect_map);
                    continue;
                }
                node.size_change_reason = WindowSizeChangeReason::Rotation;
            }
        }
    }

    fn process_system_bar_rotation(&self, node_arc: &Arc<Mutex<WindowNode>>, display_rect_map: &HashMap<u64, Rect>) {
        let mut node = match node_arc.lock() {
            Ok(n) => n,
            Err(_) => return,
        };
        let display_id = node.display_id;
        let display_rect = match display_rect_map.get(&display_id) {
            Some(r) => *r,
            None => return,
        };

        match node.property.type_ {
            WindowType::SystemBar => {
                node.property.rect.width = display_rect.width;
            }
            WindowType::NavigationBar => {
                let bar_height = node.property.rect.height;
                node.property.rect.y = (display_rect.height as i32 - bar_height as i32).max(0);
                node.property.rect.width = display_rect.width;
            }
            _ => {}
        }
        node.size_change_reason = WindowSizeChangeReason::Rotation;
    }

    fn get_window_nodes_by_display_id_and_root_type(&self, display_id: u64, root_type: WindowRootNodeType) -> Option<&Vec<Arc<Mutex<WindowNode>>>> {
        self.display_group_window_tree.get(&display_id).and_then(|tree| tree.get(&root_type))
    }

    fn process_not_cross_nodes_on_destroyed_display(&mut self, display_id: u64, destroyed_ids: &mut Vec<u32>, container: &mut WindowNodeContainer) {
        let root_types = [
            WindowRootNodeType::AboveWindowNode,
            WindowRootNodeType::AppWindowNode,
            WindowRootNodeType::BelowWindowNode,
        ];

        for root_type in &root_types {
            let nodes = match self.get_window_nodes_by_display_id_and_root_type(display_id, *root_type) {
                Some(v) => v.clone(),
                None => continue,
            };
            for node_arc in nodes {
                let is_sys_bar = {
                    let node = match node_arc.lock() {
                        Ok(n) => n,
                        Err(_) => continue,
                    };
                    if node.display_id != display_id {
                        continue;
                    }
                    if node.is_showing_on_multi_displays {
                        continue;
                    }
                    node.property.type_ == WindowType::SystemBar
                        || node.property.type_ == WindowType::NavigationBar
                };

                if is_sys_bar {
                    container.destroy_window_node_subtree(&node_arc, destroyed_ids);
                } else {
                    self.move_not_cross_node_to_default_display(&node_arc, display_id, container);
                }
            }
        }
    }

    fn move_not_cross_node_to_default_display(&mut self, node_arc: &Arc<Mutex<WindowNode>>, src_display_id: u64, _container: &mut WindowNodeContainer) {
        let src_rect = self.display_infos.get(&src_display_id).map(|d| d.rect).unwrap_or(Rect::new(0, 0, 0, 0));
        let dst_rect = self.display_infos.get(&self.default_display_id).map(|d| d.rect).unwrap_or(Rect::new(0, 0, 0, 0));

        {
            let mut node = match node_arc.lock() { Ok(n) => n, Err(_) => return };
            if let Some(ref req_rect) = node.request_rect {
                let mut new_rect = *req_rect;
                new_rect.x = req_rect.x - src_rect.x + dst_rect.x;
                new_rect.y = req_rect.y - src_rect.y + dst_rect.y;
                node.request_rect = Some(new_rect);
            }
            node.display_id = self.default_display_id;
            node.showing_displays = vec![self.default_display_id];
            node.is_showing_on_multi_displays = false;
            if node.window_token_raw.is_some() {
                crate::token_adapter::update_display_id(node.id, src_display_id, self.default_display_id);
            }
            if let Some(ref surface) = node.surface_node {
                surface.remove_from_rs_tree();
                surface.add_to_rs_tree(self.default_display_id);
            }
            if let Some(ref leash) = node.leash_surface {
                leash.remove_from_rs_tree();
                leash.add_to_rs_tree(self.default_display_id);
            }

            let children = node.children.clone();
            drop(node);
            for child_arc in &children {
                self.move_not_cross_node_to_default_display(child_arc, src_display_id, _container);
            }
        }
    }

    pub fn get_default_display_id(&self) -> u64 {
        self.default_display_id
    }

    fn process_cross_nodes(&mut self, default_display_id: u64, change_type: DisplayStateChangeType) {
        self.default_display_id = default_display_id;
        let tree_copy: HashMap<u64, Vec<Arc<Mutex<WindowNode>>>> = self
            .display_group_window_tree
            .iter()
            .filter_map(|(display_id, type_map)| {
                type_map.get(&WindowRootNodeType::AppWindowNode).map(|v| (*display_id, v.clone()))
            })
            .collect();

        for (_, nodes) in &tree_copy {
            for node_arc in nodes {
                let is_cross = node_arc.lock().map(|n| n.is_showing_on_multi_displays).unwrap_or(false);
                if !is_cross {
                    continue;
                }
                let new_display_id = match change_type {
                    DisplayStateChangeType::SizeChange
                    | DisplayStateChangeType::UpdateRotation
                    | DisplayStateChangeType::DisplayCompress
                    | DisplayStateChangeType::UpdateRotationFromWindow => {
                        node_arc.lock().map(|n| n.display_id).unwrap_or(default_display_id)
                    }
                    _ => default_display_id,
                };

                let showing_displays: Vec<u64> = node_arc.lock().map(|n| n.showing_displays.clone()).unwrap_or_default();
                for sd in &showing_displays {
                    if *sd != new_display_id {
                        // Stub RS tree removal
                    }
                }
                self.move_cross_node_to_target_display(node_arc, new_display_id);
            }
        }
    }

    fn move_cross_node_to_target_display(&mut self, node_arc: &Arc<Mutex<WindowNode>>, target_display_id: u64) {
        if let Ok(mut node) = node_arc.lock() {
            node.is_showing_on_multi_displays = false;
            node.showing_displays = vec![target_display_id];
            if node.display_id != target_display_id {
                node.display_id = target_display_id;
            }
            let children = node.children.clone();
            drop(node);
            for child_arc in &children {
                self.move_cross_node_to_target_display(child_arc, target_display_id);
            }
        }
    }

    fn update_display_group_window_tree(&mut self, display_id: u64, container: &WindowNodeContainer) {
        if let Some(tree) = self.display_group_window_tree.get_mut(&display_id) {
            for vec in tree.values_mut() {
                vec.clear();
            }
        } else {
            self.init_new_display(display_id);
        }
        let root_types = [
            (WindowRootNodeType::AppWindowNode, 1usize),
            (WindowRootNodeType::AboveWindowNode, 2usize),
            (WindowRootNodeType::BelowWindowNode, 0usize),
        ];
        for &(root_type, layer) in &root_types {
            if let Some(root) = container.root_nodes.get(layer).cloned() {
                let children = root.lock().map(|r| r.children.clone()).unwrap_or_default();
                if let Some(tree) = self.display_group_window_tree.get_mut(&display_id) {
                    if let Some(vec) = tree.get_mut(&root_type) {
                        *vec = children;
                    }
                }
            }
        }
    }

    fn process_window_pair_when_display_change(&mut self, rotate: bool) {
        for (&display_id, info) in &self.display_infos {
            let pair = match self.window_pair_map.get(&display_id) {
                Some(p) => p,
                None => continue,
            };
            let display_rect = info.rect;
            let divider_rect = if let Some(ref lp) = self.layout_policy {
                lp.get_divider_rect(display_id, display_rect)
            } else {
                display_rect
            };
            if rotate {
                pair.rotate_divider_window(divider_rect);
            } else {
                pair.set_divider_rect(divider_rect);
            }
            pair.update_split_ratio_points();
        }
    }

    fn clear_map_of_destroyed_display(&mut self, display_id: u64) {
        self.sys_bar_node_maps.remove(&display_id);
        self.sys_bar_tint_maps.remove(&display_id);
        self.display_group_window_tree.remove(&display_id);
        self.window_pair_map.remove(&display_id);
        self.display_infos.remove(&display_id);
        crate::display_group_controller::remove_global_display_info(display_id);
    }

    fn move_not_showing_window_to_default_display(&mut self, destroyed_display_id: u64, window_map: &HashMap<u32, Arc<Mutex<WindowNode>>>) {
        for (_, node_arc) in window_map {
            let (display_id, visible, has_token) = {
                let node = node_arc.lock().unwrap();
                (node.display_id, node.current_visibility, node.window_token_raw.is_some())
            };
            if display_id == destroyed_display_id && !visible {
                if let Ok(mut node) = node_arc.lock() {
                    node.display_id = self.default_display_id;
                    node.showing_displays = vec![self.default_display_id];
                    node.is_showing_on_multi_displays = false;
                    if has_token {
                        crate::token_adapter::update_display_id(node.id, destroyed_display_id, self.default_display_id);
                    }
                    eprintln!("[DGC] move_not_showing: window {} to default display", node.id);
                }
            }
        }
    }

    pub fn set_split_ratio_config(&mut self, ratio: f32) {
        for pair in self.window_pair_map.values() {
            pair.set_split_ratio_config(ratio);
        }
    }

    pub fn get_display_info(&self, display_id: u64) -> Option<&PerDisplayInfo> {
        self.display_infos.get(&display_id)
    }

}

// Global display info singleton.
static GLOBAL_DISPLAY_INFO_MAP: OnceLock<Mutex<HashMap<u64, PerDisplayInfo>>> = OnceLock::new();

fn global_map() -> &'static Mutex<HashMap<u64, PerDisplayInfo>> {
    GLOBAL_DISPLAY_INFO_MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn set_global_display_info(id: u64, info: PerDisplayInfo) {
    let mut map = global_map().lock().unwrap();
    map.insert(id, info);
}

pub fn get_global_display_info(id: u64) -> Option<PerDisplayInfo> {
    let map = global_map().lock().unwrap();
    map.get(&id).cloned()
}

pub fn remove_global_display_info(display_id: u64) {
    let mut map = global_map().lock().unwrap();
    map.remove(&display_id);
}

pub mod sys_bar_utils {
    use super::*;
    pub fn is_system_bar_window(node: &WindowNode) -> bool {
        node.property.type_ == WindowType::SystemBar
            || node.property.type_ == WindowType::NavigationBar
    }
}

pub use sys_bar_utils::is_system_bar_window;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WindowProperty;

    #[test]
    fn test_init_new_display_populates_maps() {
        let mut controller = DisplayGroupController::new();
        let display_id = 42;
        controller.init_new_display(display_id);

        assert!(controller.sys_bar_node_maps.contains_key(&display_id));
        assert!(controller.sys_bar_tint_maps.contains_key(&display_id));
        assert!(controller.display_group_window_tree.contains_key(&display_id));
        assert!(controller.window_pair_map.contains_key(&display_id));
        assert!(controller.display_infos.contains_key(&display_id));

        let tree = controller.display_group_window_tree.get(&display_id).unwrap();
        assert_eq!(tree.len(), 3);
        assert!(tree.get(&WindowRootNodeType::AppWindowNode).unwrap().is_empty());
    }

    #[test]
    fn test_move_not_showing_windows_sets_state() {
        let mut controller = DisplayGroupController::new();
        let default_id = 1;
        let destroyed_id = 2;
        controller.default_display_id = default_id;

        let mut node = WindowNode::new(100, WindowProperty::default());
        node.display_id = destroyed_id;
        node.current_visibility = false;
        node.window_token_raw = None; // no token to avoid FFI link
        let node_arc = Arc::new(Mutex::new(node));

        let mut window_map: HashMap<u32, Arc<Mutex<WindowNode>>> = HashMap::new();
        window_map.insert(node_arc.lock().unwrap().id, node_arc.clone());

        controller.move_not_showing_window_to_default_display(destroyed_id, &window_map);

        let node = node_arc.lock().unwrap();
        assert_eq!(node.display_id, default_id);
        assert_eq!(node.showing_displays, vec![default_id]);
        assert!(!node.is_showing_on_multi_displays);
    }

    #[test]
    fn test_process_display_destroy_clears_maps() {
        let mut controller = DisplayGroupController::new();
        let main_id = 0;
        let destroy_id = 99;
        controller.init_new_display(destroy_id);
        assert!(controller.display_infos.contains_key(&destroy_id));

        let mut dummy_container =
            WindowNodeContainer::new(0, Arc::new(Mutex::new(crate::agent::WindowManagerAgentController::new())), None);
        let window_map = std::collections::HashMap::new();
        let (res, _) = controller.process_display_destroy(
            main_id,
            destroy_id,
            &HashMap::new(),
            &mut dummy_container,
            &window_map,
        );
        assert_eq!(res, WMError::OK);
        assert!(!controller.sys_bar_node_maps.contains_key(&destroy_id));
        assert!(!controller.window_pair_map.contains_key(&destroy_id));
        assert!(!controller.display_infos.contains_key(&destroy_id));
    }

    #[test]
    fn test_update_node_size_change_reason_rotation() {
        let mut controller = DisplayGroupController::new();
        let display_id = 1;
        controller.init_new_display(display_id);

        let prop = WindowProperty::default();
        let mut node = WindowNode::new(100, prop);
        node.display_id = display_id;
        node.size_change_reason = WindowSizeChangeReason::Undefined;
        let node_arc = Arc::new(Mutex::new(node));
        controller
            .display_group_window_tree
            .get_mut(&display_id)
            .unwrap()
            .get_mut(&WindowRootNodeType::AppWindowNode)
            .unwrap()
            .push(node_arc.clone());

        let rect_map = HashMap::new();
        controller.update_node_size_change_reason_with_rotation(display_id, &rect_map);

        let updated_node = node_arc.lock().unwrap();
        assert_eq!(updated_node.size_change_reason, WindowSizeChangeReason::Rotation);
    }
}
