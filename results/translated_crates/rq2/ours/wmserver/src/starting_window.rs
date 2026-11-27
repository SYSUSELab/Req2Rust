use std::sync::{Arc, Mutex};

use crate::{WMError, WindowProperty, Rect, SurfaceNodeHandle, WindowMode, WindowType, Orientation, PixelMap};
use crate::window_node::{WindowNode, WindowState};

#[derive(Debug, Clone)]
pub struct StartingWindowInfo {
    pub ability_token: u32,
    pub window_mode: WindowMode,
    pub window_rect: Rect,
    pub window_type: WindowType,
    pub display_id: u64,
    pub orientation: Orientation,
    pub show_when_locked: bool,
    pub api_compatible_version: u32,
    pub mission_id: u32,
    pub bundle_name: String,
    pub ability_name: String,
    pub mode_support_info: u32,
}

pub(crate) fn is_valid_window_mode(mode: WindowMode) -> bool {
    matches!(mode, WindowMode::Fullscreen | WindowMode::Floating | WindowMode::SplitPrimary | WindowMode::SplitSecondary)
}

// WindowModeSupport flags
pub const WINDOW_MODE_SUPPORT_FULLSCREEN: u32 = 1 << 0;
pub const WINDOW_MODE_SUPPORT_FLOATING: u32 = 1 << 1;
pub const WINDOW_MODE_SUPPORT_SPLIT_PRIMARY: u32 = 1 << 2;
pub const WINDOW_MODE_SUPPORT_SPLIT_SECONDARY: u32 = 1 << 3;

/// Validates that the window's current mode (from node's property) is among the supported mode types.
/// Returns Ok(()) if supported, or Err(WMError::InvalidOperation) otherwise.
pub fn check_support_window_mode(node: &WindowNode, info: &StartingWindowInfo) -> Result<(), WMError> {
    if !is_main_window(info.window_type) {
        return Ok(());
    }
    let mode = node.property.mode;
    let mode_support_info = node.property.mode_support_info;
    let mode_supported = match mode {
        WindowMode::Fullscreen => mode_support_info & WINDOW_MODE_SUPPORT_FULLSCREEN != 0,
        WindowMode::Floating => mode_support_info & WINDOW_MODE_SUPPORT_FLOATING != 0,
        WindowMode::SplitPrimary => mode_support_info & WINDOW_MODE_SUPPORT_SPLIT_PRIMARY != 0,
        WindowMode::SplitSecondary => mode_support_info & WINDOW_MODE_SUPPORT_SPLIT_SECONDARY != 0,
        _ => false,
    };
    if !mode_supported {
        return Err(WMError::InvalidOperation);
    }
    // IsOnlySupportSplitAndShowWhenLocked
    if info.show_when_locked {
        let split_flags = WINDOW_MODE_SUPPORT_SPLIT_PRIMARY | WINDOW_MODE_SUPPORT_SPLIT_SECONDARY;
        if mode_support_info == split_flags {
            return Err(WMError::InvalidOperation);
        }
    }
    Ok(())
}

fn is_main_window(type_: WindowType) -> bool {
    matches!(type_,
        WindowType::AppMain |
        WindowType::AppComponent
    )
}

pub trait BufferAvailableCallbackRegistrar: Send + Sync {
    fn register_buffer_available_callback(&self, node: &SurfaceNodeHandle, callback: Box<dyn FnOnce() + Send>);
}

pub struct RsBufferAvailableRegistrar;

impl BufferAvailableCallbackRegistrar for RsBufferAvailableRegistrar {
    fn register_buffer_available_callback(&self, node: &SurfaceNodeHandle, callback: Box<dyn FnOnce() + Send>) {
        node.set_buffer_available_callback(callback);
    }
}

pub struct NoopBufferAvailableRegistrar;

impl BufferAvailableCallbackRegistrar for NoopBufferAvailableRegistrar {
    fn register_buffer_available_callback(&self, _node: &SurfaceNodeHandle, _callback: Box<dyn FnOnce() + Send>) {
        // no-op
    }
}

pub struct StartingWindow {
    pub default_mode: WindowMode,
    pub trans_animate_enable: bool,
    buffer_available_registrar: Mutex<Option<Arc<dyn BufferAvailableCallbackRegistrar>>>,
}

impl StartingWindow {
    pub fn new() -> Self {
        StartingWindow {
            default_mode: WindowMode::Fullscreen,
            trans_animate_enable: false,
            buffer_available_registrar: Mutex::new(None),
        }
    }

    pub fn set_buffer_available_registrar(&self, registrar: Arc<dyn BufferAvailableCallbackRegistrar>) {
        *self.buffer_available_registrar.lock().unwrap() = Some(registrar);
    }


    pub fn create_window_node(&self, info: &StartingWindowInfo, win_id: u32) -> Option<std::sync::Arc<std::sync::Mutex<WindowNode>>> {
        let property = self.initialize_window_property(info, win_id);
        let mut node = WindowNode::new(win_id, property);
        node.is_starting_window = true;
        node.ability_token = Some(info.ability_token);
        node.bundle_name = info.bundle_name.clone();
        node.ability_name = info.ability_name.clone();
        node.display_id = info.display_id;
        node.leash_surface = Some(SurfaceNodeHandle { id: 0 });
        node.starting_surface = Some(SurfaceNodeHandle { id: 0 });
        if let (Some(ref leash), Some(ref start)) = (node.leash_surface.as_ref(), node.starting_surface.as_ref()) {
            leash.add_child(start, -1);
        }
        node.state = WindowState::StartedCreated;
        Some(std::sync::Arc::new(std::sync::Mutex::new(node)))
    }

    pub fn handle_client_window_create(&self, node_arc: &Arc<Mutex<WindowNode>>, surface_node: SurfaceNodeHandle, token: u32, pid: u32, uid: u32, window_id: u32) {
        let mut node = node_arc.lock().unwrap();
        // Register first-frame callback on the client surface node before moving it into the node
        {
            let registrar_guard = self.buffer_available_registrar.lock().unwrap();
            if let Some(ref registrar) = *registrar_guard {
                let node_clone = Arc::clone(node_arc);
                let callback = Box::new(move || {
                    let mut node = node_clone.lock().unwrap();
                    if let (Some(ref leash), Some(ref start)) = (node.leash_surface.as_ref(), node.starting_surface.as_ref()) {
                        leash.remove_child(start);
                    }
                    node.starting_surface = None;
                    node.starting_window_shown = false;
                    node.first_frame_available = true;
                });
                registrar.register_buffer_available_callback(&surface_node, callback);
            }
        }
        node.surface_node = Some(surface_node);
        node.property.token = Some(token);
        node.property.pid = pid;
        node.property.uid = uid;
        node.id = window_id; // update window id to match
    }

    pub fn draw_starting_window(&self, node: &mut WindowNode, pixel_map_data: Option<Vec<u8>>, bkg_color: u32, is_cold_start: bool) -> WMError {
        // Hot start skips drawing; window was already drawn prior to hide.
        if !is_cold_start {
            return WMError::OK;
        }
        let surface = match node.starting_win_surface_node.as_ref().or(node.starting_surface.as_ref()) {
            Some(s) => s,
            None => return WMError::NullPtr,
        };
        surface.set_background_color(bkg_color);
        if let Some(data) = pixel_map_data {
            let rect = node.property.rect;
            let expected_size = (rect.width as usize) * (rect.height as usize) * 4; // RGBA bytes
            if data.len() >= expected_size {
                let mut pixels = Vec::with_capacity((expected_size / 4) as usize);
                for chunk in data[..expected_size].chunks_exact(4) {
                    let pixel = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                    pixels.push(pixel);
                }
                let pixel_map = PixelMap {
                    width: rect.width,
                    height: rect.height,
                    pixels,
                };
                surface.set_pixel_map(&pixel_map);
            }
        }
        surface.commit();
        node.starting_window_shown = true;
        WMError::OK
    }

    fn initialize_window_property(&self, info: &StartingWindowInfo, win_id: u32) -> WindowProperty {
        let mut property = WindowProperty::new(WindowType::AppMain, WindowMode::Fullscreen);
        property.id = win_id;
        property.rect = info.window_rect;
        property.mode = if is_valid_window_mode(info.window_mode) { info.window_mode } else { self.default_mode };
        property.mode_support_info = info.mode_support_info;
        property.type_ = info.window_type;
        property.orientation = info.orientation;
        property.token = Some(info.ability_token);
        property.api_compatible_version = info.api_compatible_version;
        if info.show_when_locked {
            property.flags = 1 << 0; // WINDOW_FLAG_SHOW_WHEN_LOCKED
        }
        property
    }
}

use std::collections::HashMap;
use std::sync::OnceLock;

static ANIMATION_CURVES: OnceLock<Mutex<HashMap<String, crate::AnimationCurve>>> = OnceLock::new();

pub(crate) fn set_animation_config(curves: HashMap<String, crate::AnimationCurve>) {
    let mutex = ANIMATION_CURVES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = mutex.lock().unwrap();
    *map = curves;
}
