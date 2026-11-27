use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::{WMError, WindowType, Rect, Transform, KeyEvent};
use crate::window_node::{WindowNode, WindowNodeContainer};

// ---- Local MMI types (stubs) ----

#[derive(Debug, Clone, Default)]
pub struct MmiRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, Default)]
pub struct MmiScreenArea {
    pub id: i32,
    pub area: MmiRect,
}

#[derive(Debug, Clone, Default)]
pub struct MmiDisplayInfo {
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub dpi: f32,
    pub name: String,
    pub direction: i32,
    pub display_direction: i32,
    pub screen_area: MmiScreenArea,
}

#[derive(Debug, Clone, Default)]
pub struct MmiWindowInfo {
    pub id: i32,
    pub pid: u32,
    pub uid: u32,
    pub area: MmiRect,
    pub agent_window_id: i32,
    pub default_hot_areas: Vec<MmiRect>,
    pub pointer_hot_areas: Vec<MmiRect>,
    pub flags: u32,
    pub transform: Option<[f32; 9]>,
}

#[derive(Debug, Clone, Default)]
pub struct MmiScreenInfo {
    pub id: i32,
    pub unique_id: String,
    pub screen_type: i32,
    pub width: i32,
    pub height: i32,
    pub tp_direction: i32,
    pub dpi: f32,
    pub rotation: i32,
}

#[derive(Debug, Clone, Default)]
pub struct MmiDisplayGroupInfo {
    pub id: i32,
    pub name: String,
    pub group_type: i32,
    pub main_display_id: u64,
    pub focus_window_id: i32,
    pub displays_info: Vec<MmiDisplayInfo>,
    pub windows_info: Vec<MmiWindowInfo>,
}

#[derive(Debug, Clone)]
pub struct MmiUserScreenInfo {
    pub user_id: i32,
    pub screens: Vec<MmiScreenInfo>,
    pub display_groups: Vec<MmiDisplayGroupInfo>,
}

#[derive(Debug, Clone, Copy)]
pub struct PointerStyle {
    pub id: i32,
}

// ---- DisplayInfo stub (local) ----

#[derive(Debug, Clone)]
pub struct DisplayInfoStub {
    pub id: u64,
    pub width: i32,
    pub height: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub dpi: f32,
    pub rotation: i32,
    pub waterfall_compression: bool,
}

// ---- Delegate for MMI operations ----

pub trait InputManagerDelegate: Send + Sync {
    fn update_display_info(&self, info: MmiUserScreenInfo);
    fn set_pointer_style(&self, window_id: u32, style: PointerStyle) -> i32;
    fn get_server_pid(&self) -> u32;
}

static DELEGATE: std::sync::Mutex<Option<Box<dyn InputManagerDelegate>>> = std::sync::Mutex::new(None);

/// Install a production delegate. If never called, a stub is used.
pub fn set_input_manager_delegate(delegate: Box<dyn InputManagerDelegate>) {
    *DELEGATE.lock().unwrap() = Some(delegate);
}

fn with_delegate<R, F: FnOnce(&dyn InputManagerDelegate) -> R>(f: F) -> R {
    let lock = DELEGATE.lock().unwrap();
    if let Some(ref del) = *lock {
        f(del.as_ref())
    } else {
        let default = DefaultInputManagerDelegate;
        f(&default)
    }
}

struct DefaultInputManagerDelegate;

impl InputManagerDelegate for DefaultInputManagerDelegate {
    fn update_display_info(&self, info: MmiUserScreenInfo) {
        eprintln!("[InputMonitor] UpdateDisplayInfo: {} screens, {} display groups",
            info.screens.len(), info.display_groups.len());
    }
    fn set_pointer_style(&self, window_id: u32, style: PointerStyle) -> i32 {
        eprintln!("[InputMonitor] SetPointerStyle window={} style.id={}", window_id, style.id);
        0
    }
    fn get_server_pid(&self) -> u32 {
        // stub: C++ return WindowInnerManager::GetPid()
        1
    }
}

// ---- Helpers ----

fn get_display_direction_for_mmi(rotation: i32) -> i32 {
    match rotation {
        0 => 0,
        90 => 1,
        180 => 2,
        270 => 3,
        _ => 0,
    }
}

fn get_all_display_info() -> Vec<DisplayInfoStub> {
    // stub: return default 1080x1920 display with id 1
    vec![DisplayInfoStub {
        id: 1,
        width: 1080,
        height: 1920,
        offset_x: 0,
        offset_y: 0,
        dpi: 320.0,
        rotation: 0,
        waterfall_compression: false,
    }]
}

// ---- Matrix and transform helpers ----

/// Compute a 3x3 affine matrix from the Transform fields.
/// Rows: [a,b,tx; c,d,ty; 0,0,1] (column-major storage: [0..8] = a,b,tx,c,d,ty,0,0,1).
fn compute_matrix(transform: &Transform) -> [f32; 9] {
    let sx = transform.scale_x;
    let sy = transform.scale_y;
    let angle_rad = transform.rotation * std::f32::consts::PI / 180.0;
    let cos = angle_rad.cos();
    let sin = angle_rad.sin();
    let tx = transform.translate_x;
    let ty = transform.translate_y;
    let a = sx * cos;
    let b = -sy * sin;
    let c = sx * sin;
    let d = sy * cos;
    [a, b, tx, c, d, ty, 0.0, 0.0, 1.0]
}

fn transform_point(mat: &[f32; 9], x: f32, y: f32) -> (f32, f32) {
    let nx = mat[0] * x + mat[1] * y + mat[2];
    let ny = mat[3] * x + mat[4] * y + mat[5];
    (nx, ny)
}

fn transform_rect(mat: &[f32; 9], r: Rect) -> Rect {
    let points = [
        (r.x as f32, r.y as f32),
        ((r.x + r.width as i32) as f32, r.y as f32),
        (r.x as f32, (r.y + r.height as i32) as f32),
        ((r.x + r.width as i32) as f32, (r.y + r.height as i32) as f32),
    ];
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    for &(px, py) in &points {
        let (nx, ny) = transform_point(mat, px, py);
        if nx < min_x { min_x = nx; }
        if nx > max_x { max_x = nx; }
        if ny < min_y { min_y = ny; }
        if ny > max_y { max_y = ny; }
    }
    Rect::new(min_x as i32, min_y as i32, (max_x - min_x) as u32, (max_y - min_y) as u32)
}

// ---- InputWindowMonitor ----

pub struct InputWindowMonitor {
    window_root: Arc<Mutex<crate::window_node::WindowRoot>>,
}

impl InputWindowMonitor {
    pub fn new(window_root: Arc<Mutex<crate::window_node::WindowRoot>>) -> Self {
        InputWindowMonitor { window_root }
    }

    pub fn update_input_window(&self, window_id: u32) -> WMError {
        let root_lock = self.window_root.lock().unwrap();
        let node_arc = match root_lock.get_node(window_id) {
            Some(n) => n,
            None => return WMError::NullPtr,
        };
        let display_id = {
            let node = node_arc.lock().unwrap();
            node.display_id
        };
        drop(root_lock);
        self.update_input_window_by_display_id(display_id)
    }

    pub fn update_input_window_by_display_id(&self, display_id: u64) -> WMError {
        if display_id == 0 { // DISPLAY_ID_INVALID
            return WMError::OK;
        }
        let mut root_lock = self.window_root.lock().unwrap();
        let container = root_lock.get_or_create_container(display_id);

        let display_infos = get_all_display_info();
        if display_infos.is_empty() {
            return WMError::OK;
        }

        let mut display_group_info = MmiDisplayGroupInfo::default();
        self.update_display_group_info(container, &mut display_group_info, display_id);

        let mut screen_infos = Vec::new();
        self.update_display_info(&display_infos, &mut display_group_info.displays_info);
        self.construct_screen_infos(&display_group_info.displays_info, &mut screen_infos);

        let window_nodes = container.traverse_container();
        self.traverse_window_nodes(&window_nodes, &mut display_group_info.windows_info);

        let user_screen_info = MmiUserScreenInfo {
            user_id: 0,
            screens: screen_infos,
            display_groups: vec![display_group_info],
        };
        drop(root_lock);
        with_delegate(|d| d.update_display_info(user_screen_info));
        WMError::OK
    }

    fn update_display_group_info(
        &self,
        container: &WindowNodeContainer,
        info: &mut MmiDisplayGroupInfo,
        display_id: u64,
    ) {
        info.id = 0;
        info.name = "displayGroup0".to_string();
        info.group_type = 0; // GROUP_DEFAULT
        info.main_display_id = display_id;
        info.focus_window_id = container.focused_window.unwrap_or(0) as i32;
        info.displays_info.clear();
        info.windows_info.clear();
    }

    fn update_display_info(
        &self,
        display_infos: &[DisplayInfoStub],
        display_info_vector: &mut Vec<MmiDisplayInfo>,
    ) {
        for di in display_infos {
            let mut w = di.width as u32;
            let mut h = di.height as u32;
            let mut ox = di.offset_x;
            let mut oy = di.offset_y;
            if di.waterfall_compression {
                w = (w as i32 + ox * 2) as u32;
                h = (h as i32 + oy * 2) as u32;
                ox = 0;
                oy = 0;
            }
            if di.rotation == 90 || di.rotation == 270 {
                std::mem::swap(&mut w, &mut h);
            }
            let display = MmiDisplayInfo {
                id: di.id as i32,
                x: ox,
                y: oy,
                width: w as i32,
                height: h as i32,
                dpi: di.dpi,
                name: format!("display {}", di.id),
                direction: get_display_direction_for_mmi(di.rotation),
                display_direction: get_display_direction_for_mmi(di.rotation),
                screen_area: MmiScreenArea {
                    id: di.id as i32,
                    area: MmiRect { x: ox, y: oy, w: w as i32, h: h as i32 },
                },
            };
            if let Some(pos) = display_info_vector.iter().position(|d| d.id == display.id) {
                display_info_vector[pos] = display;
            } else {
                display_info_vector.push(display);
            }
        }
    }

    fn construct_screen_infos(
        &self,
        display_info_vector: &[MmiDisplayInfo],
        screen_infos: &mut Vec<MmiScreenInfo>,
    ) {
        for di in display_info_vector {
            let screen_info = MmiScreenInfo {
                id: di.id,
                unique_id: format!("default{}", di.id),
                screen_type: 0, // REAL
                width: di.width,
                height: di.height,
                tp_direction: di.direction,
                dpi: di.dpi,
                rotation: di.direction,
            };
            screen_infos.push(screen_info);
        }
    }

    fn traverse_window_nodes(
        &self,
        window_nodes: &[Arc<Mutex<WindowNode>>],
        windows_info: &mut Vec<MmiWindowInfo>,
    ) {
        // Build dialogWindowMap: caller window ID -> dialog window ID
        let mut dialog_map: HashMap<u32, u32> = HashMap::new();
        for node_arc in window_nodes {
            let node = node_arc.lock().unwrap();
            if let Some(caller_id) = node.dialog_calling_window_id {
                dialog_map.insert(caller_id, node.id);
            }
        }

        for node_arc in window_nodes {
            let node_lock = node_arc.lock().unwrap();

            // No window types are skipped in the current Rust enum,
            // because C++ only skips WINDOW_TYPE_POINTER and WINDOW_TYPE_DRAGGING_EFFECT,
            // which are not present in our WindowType enum.
            // If they are added later, add filtering here.

            let mut touch_hot_areas = node_lock.touch_hot_areas.clone();
            let mut pointer_hot_areas = node_lock.pointer_hot_areas.clone();
            let mut area_rect = node_lock.get_rect();

            // Apply transform if not identity
            if !node_lock.transform.is_identity() {
                let mat = compute_matrix(&node_lock.transform);
                area_rect = transform_rect(&mat, area_rect);
                for r in &mut touch_hot_areas {
                    *r = transform_rect(&mat, *r);
                }
                for r in &mut pointer_hot_areas {
                    *r = transform_rect(&mat, *r);
                }
            }

            let mmi_rect = MmiRect {
                x: area_rect.x,
                y: area_rect.y,
                w: area_rect.width as i32,
                h: area_rect.height as i32,
            };

            // Determine agent_window_id using dialog map
            let agent_id = {
                let parent_id = node_lock.parent.as_ref().map(|p| p.lock().unwrap().id);
                let lookup_id = if let Some(parent_id) = parent_id {
                    dialog_map.get(&parent_id)
                } else {
                    dialog_map.get(&node_lock.id)
                };
                lookup_id.copied().unwrap_or(node_lock.id) as i32
            };

            let mut win_info = MmiWindowInfo {
                id: node_lock.id as i32,
                pid: node_lock.input_event_calling_pid,
                uid: node_lock.uid,
                area: mmi_rect,
                agent_window_id: agent_id,
                default_hot_areas: touch_hot_areas
                    .iter()
                    .map(|r| MmiRect { x: r.x, y: r.y, w: r.width as i32, h: r.height as i32 })
                    .collect(),
                pointer_hot_areas: pointer_hot_areas
                    .iter()
                    .map(|r| MmiRect { x: r.x, y: r.y, w: r.width as i32, h: r.height as i32 })
                    .collect(),
                flags: if !node_lock.property.touchable { 1 } else { 0 },
                transform: Some(compute_matrix(&node_lock.transform)),
            };

            windows_info.push(win_info);
        }
    }

    // ---- Input interception and recovery ----

    pub fn intercept_input_event_to_server(&self, window_id: u32) -> WMError {
        let root_lock = self.window_root.lock().unwrap();
        let node_arc = match root_lock.get_node(window_id) {
            Some(n) => n,
            None => return WMError::NullPtr,
        };
        let display_id = {
            let mut node = node_arc.lock().unwrap();
            node.set_input_event_calling_pid(with_delegate(|d| d.get_server_pid()));
            node.display_id
        };
        drop(root_lock);
        self.update_input_window_by_display_id(display_id)
    }

    pub fn recover_input_event_to_client(&self, window_id: u32) -> WMError {
        let root_lock = self.window_root.lock().unwrap();
        let node_arc = match root_lock.get_node(window_id) {
            Some(n) => n,
            None => return WMError::NullPtr,
        };
        let display_id = {
            let mut node = node_arc.lock().unwrap();
            if node.input_event_calling_pid == node.calling_pid {
                return WMError::OK;
            }
            let pid = node.calling_pid;
            node.set_input_event_calling_pid(pid);
            // Reset pointer style asynchronously (in C++ it's posted as a task; we call directly)
            with_delegate(|d| { d.set_pointer_style(window_id, PointerStyle { id: 0 }); });
            node.display_id
        };
        drop(root_lock);
        self.update_input_window_by_display_id(display_id)
    }

    pub fn dispatch_key_event(&self, window_id: u32, event: KeyEvent) -> WMError {
        let root_lock = self.window_root.lock().unwrap();
        let node_arc = match root_lock.get_node(window_id) {
            Some(n) => n,
            None => return WMError::NullPtr,
        };
        let node_type = {
            let node = node_arc.lock().unwrap();
            node.property.type_
        };
        if node_type != WindowType::AppComponent {
            return WMError::OK;
        }
        // In C++: windowRoot_->DispatchKeyEvent(node, event)
        root_lock.dispatch_key_event_impl(&node_arc, event)
    }
}
