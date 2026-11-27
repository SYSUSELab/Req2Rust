#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut, hidden_glob_reexports)]

pub use crate::*;

use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::path::PathBuf;
use std::fs;
use std::io::Read;
use std::collections::HashMap;
use crate::window_controller::WindowController;
use crate::window_node::{WindowRoot, WindowNode};
use crate::snapshot::SnapshotController;

// unit_id: unit.rust.window.manager.animation_curve
// description: 定义动画曲线类型，用于窗口动画配置。支持 cubic 贝塞尔曲线和标准缓动函数。
// BEGIN GENERATED BODY unit.rust.window.manager.animation_curve
#[derive(Clone)]
pub(crate) enum AnimationCurve {
    Cubic { x1: f32, y1: f32, x2: f32, y2: f32 },
    Linear,
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
}
// END GENERATED BODY unit.rust.window.manager.animation_curve

// unit_id: unit.rust.window.manager.config_struct
// description: 窗口管理器配置的存储结构，包含最大化模式、多窗口 UI 类型、窗口效果配置和动画曲线映射。提供从 XML 配置加载的方法，并在加载失败时保持默认值。
// requirements_refs: requirements://wmserver/files/include_window_manager_config_h
// BEGIN GENERATED BODY unit.rust.window.manager.config_struct
/// 窗口管理器配置的存储结构，包含最大化模式、多窗口 UI 类型、窗口效果配置和动画曲线映射。
/// 提供从 XML 配置加载的方法，并在加载失败时保持默认值。
/// 加载逻辑在其他单元实现。
#[derive(Default)]
pub(crate) struct WindowManagerConfig {
    /// 最大化模式，0 表示默认模式
    pub maximize_mode: i32,
    /// 多窗口 UI 类型，默认为空字符串表示无效
    pub multi_window_ui_type: String,
    /// 窗口效果配置（圆角、阴影等）
    pub window_effect: crate::WindowSystemEffectConfig,
    /// 动画曲线映射，键为曲线名称，值为动画曲线枚举
    pub animation_curves: std::collections::HashMap<String, AnimationCurve>,
}
// END GENERATED BODY unit.rust.window.manager.config_struct

// Real EventHandler that posts tasks to the existing main-handler event loop.
pub(crate) struct EventHandler {
    sender: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>,
}

impl EventHandler {
    pub fn new(sender: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>) -> Self {
        EventHandler { sender }
    }
    pub fn sender(&self) -> mpsc::Sender<Box<dyn FnOnce() + Send + 'static>> {
        self.sender.clone()
    }
}

// unit_id: unit.rust.window.manager.service_struct
// description: 窗口管理系统能力的主体服务结构体，持有窗口控制器、窗口树根和运行时配置。
// requirements_refs: requirements://wmserver/files/include_window_manager_service_h
// BEGIN GENERATED BODY unit.rust.window.manager.service_struct
pub struct WindowManagerService {
    controller: Arc<WindowController>,
    root: Arc<Mutex<WindowRoot>>,
    config: WindowManagerConfig,
    initialized: bool,
    freeze_controller: FreezeController,
    /// Channel to post tasks onto the main event loop thread.
    /// All visibility change callbacks are posted here to guarantee main-thread execution.
    event_sender: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>,
    scene_board_handler: Option<EventHandler>,
    scene_board_snapshot: Option<SnapshotController>,
}
// END GENERATED BODY unit.rust.window.manager.service_struct

// unit_id: unit.rust.window.manager.new
// description: 构造 WindowManagerService 的新实例。接收已初始化的控制器和根节点，配置设置为默认值。不执行额外的运行时初始化；调用方随后应调用 init() 或 on_start() 启动服务。
// requirements_refs: requirements://wmserver/files/src_window_manager_service_cpp
// BEGIN GENERATED BODY unit.rust.window.manager.new
impl WindowManagerService {
    pub fn new(controller: std::sync::Arc<crate::window_controller::WindowController>, root: std::sync::Arc<std::sync::Mutex<crate::window_node::WindowRoot>>) -> Self {
        let config = WindowManagerConfig::default();
        let root_clone = Arc::clone(&root);
        
        // Create a dedicated main-handler thread that processes tasks posted via the event_sender.
        // This mirrors C++ main handler used by PostVoidSyncTask in WindowVisibilityChangeCallback.
        let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send + 'static>>();
        thread::spawn(move || {
            while let Ok(task) = rx.recv() {
                task();
            }
        });
        
        // Inject RS registrar into StartingWindow before any window creation
        {
            let adapter = std::sync::Arc::new(crate::starting_window::RsBufferAvailableRegistrar);
            controller.set_starting_window_registrar(adapter);
        }

        let mut svc = Self {
            controller,
            root: root.clone(),
            config,
            initialized: false,
            freeze_controller: FreezeController::new(crate::Rect::new(0, 0, 1920u32, 1080u32), root_clone),
            event_sender: tx.clone(),
            scene_board_handler: None,
            scene_board_snapshot: None,
        };
        {
            let weak = Arc::downgrade(&svc.root);
            svc.root.lock().unwrap().self_weak = Some(weak);
        }
        if !is_scene_board_enabled() {
            let handler = EventHandler::new(tx.clone());
            let snapshot_ctrl = SnapshotController::new(Arc::clone(&root));
            svc.scene_board_handler = Some(handler);
            svc.scene_board_snapshot = Some(snapshot_ctrl);
            // Watchdog stub: C++ calls HiviewDFX::Watchdog::GetInstance().AddThread.
            // For now we just log.
            eprintln!("WindowManagerService: watchdog AddThread (stub)");
            // Post the memory guard task (C++ line 89-90)
            let _ = tx.send(Box::new(move || {}));
            // init RSUIDirector for animation callbacks (C++ line 92)
            crate::window_inner_manager::store_scene_board_event_sender(tx.clone());
            let ptr = unsafe { RSUIDirectorCreate() };
            if ptr.is_null() {
                eprintln!("WindowManagerService: failed to create RSUIDirector");
            } else {
                let director_ptr = ptr;
                // Set the UITaskRunner callback
                let callback = Some(crate::window_inner_manager::rs_ui_task_runner_callback as extern "C" fn(*mut std::os::raw::c_void));
                let null_mut = std::ptr::null_mut();
                let instance_id: i32 = -1; // INSTANCE_ID_UNDEFINED
                let multi_instance: bool = false;
                unsafe {
                    RSUIDirectorSetUITaskRunner(
                        director_ptr,
                        callback,
                        null_mut,
                        instance_id,
                        multi_instance,
                    );
                }
                // Init the director (false = not cold start)
                unsafe { RSUIDirectorInit(director_ptr, false, false); }
                crate::window_inner_manager::WindowInnerManager::set_rs_ui_director(director_ptr);
            }
        }
        crate::window_system_effect::set_global_root(Arc::clone(&svc.root));
        svc.root.lock().unwrap().set_brightness_updater(|display_id: u64, brightness: f32| {
            if (brightness - crate::UNDEFINED_BRIGHTNESS).abs() < f32::EPSILON {
                crate::power_mgr_adapter::restore_display_brightness(display_id as u32);
            } else {
                let value = (brightness * 255.0) as u32;
                crate::power_mgr_adapter::override_display_brightness(display_id as u32, value);
            }
        });
        svc
    }
}
// END GENERATED BODY unit.rust.window.manager.new

// unit_id: unit.rust.window.manager.init
// description: 预初始化服务，确保默认配置设置。通常在构造后调用。当前实现仅设置 config 为默认值并记录初始化完成。
// requirements_refs: requirements://wmserver/files/src_window_manager_service_cpp
// BEGIN GENERATED BODY unit.rust.window.manager.init
impl WindowManagerService {
    pub fn init(&mut self) -> Result<(), WMError> {
        if !self.initialized {
            self.config = WindowManagerConfig::default();
            self.initialized = true;
            println!("WindowManagerService init: service instance ready");
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.window.manager.init

// unit_id: unit.rust.window.manager.configure
// description: 配置窗口管理器服务。从 XML 加载配置，若失败则使用默认值；解析动画曲线，若曲线名无效则默认 EaseOut；配置窗口效果（圆角半径和阴影），若任何字段解析失败则忽略整个效果配置。执行后 self.config 包含最终配置。
// requirements_refs: requirements://wmserver/files/include_window_manager_config_h, requirements://wmserver/files/src_window_manager_service_cpp
// BEGIN GENERATED BODY unit.rust.window.manager.configure
impl WindowManagerService {
    pub(crate) fn configure(&mut self) -> Result<(), WMError> {
        let config_path = match get_system_config_path() {
            Some(p) => p,
            None => {
                eprintln!("[WindowManager] configure: system config path not available, using defaults.");
                self.configure_from_xml_string("")?;
                return Ok(());
            }
        };
        let mut file = match fs::File::open(&config_path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("[WindowManager] configure: failed to open config file {}: {}, using defaults.", config_path.display(), e);
                self.configure_from_xml_string("")?;
                return Ok(());
            }
        };
        let mut xml = String::new();
        if let Err(e) = file.read_to_string(&mut xml) {
            eprintln!("[WindowManager] configure: failed to read config file: {}, using defaults.", e);
            self.configure_from_xml_string("")?;
            return Ok(());
        }
        self.configure_from_xml_string(&xml)?;
        Ok(())
    }

    pub fn configure_from_xml_string(&mut self, xml: &str) -> Result<(), WMError> {
        if !xml.is_empty() {
            match parse_xml_config(xml) {
                Ok(config) => self.config = config,
                Err(e) => {
                    eprintln!("[WindowManager] configure: XML parse error: {}, using defaults.", e);
                    self.config = WindowManagerConfig::default();
                }
            }
        }
        crate::window_system_effect::update_config(&self.config.window_effect);
        Ok(())
    }
}
// END GENERATED BODY unit.rust.window.manager.configure

// unit_id: unit.rust.window.manager.on_start
// description: 服务启动入口。依次调用 configure 加载配置，恢复持久化状态中的最大化模式，确定多窗口 UI 类型，注册系统能力监听，并发布服务。每一步失败时记录日志并继续，不中断启动流程。
// calls: unit.rust.window.manager.configure
// requirements_refs: requirements://wmserver/files/src_window_manager_service_cpp
// BEGIN GENERATED BODY unit.rust.window.manager.on_start
const RENDER_SERVICE: i32 = 0;
const ABILITY_MGR_SERVICE_ID: i32 = 1;
const COMMON_EVENT_SERVICE_ID: i32 = 2;
const MULTIMODAL_INPUT_SERVICE_ID: i32 = 3;

const MODE_AVOID_SYSTEM_BAR: i32 = 1;
const MODE_FULL_FILL: i32 = 2;

const MAXIMIZE_STATE_TYPE: i32 = 0;

const PHONE_WINDOW: i32 = 0;
const PC_WINDOW: i32 = 1;
const PAD_WINDOW: i32 = 2;

extern "C" {
    fn PersistentStorageHasKey(key: *const std::os::raw::c_char, type_: i32) -> bool;
    fn PersistentStorageGetInt(key: *const std::os::raw::c_char, out_val: *mut i32, type_: i32) -> bool;
    fn SystemGetParameter(key: *const std::os::raw::c_char) -> *const std::os::raw::c_char;
    fn AddSystemAbilityListener(sa_id: i32, callback: Option<unsafe extern "C" fn()>) -> bool;
    fn PublishService(svc: *mut std::ffi::c_void) -> bool;
    fn InitWithRenderServiceAdded();
    fn InitWithAbilityManagerServiceAdded();
    fn SubscribeWindowCommonEvent();
    fn NotifyMMIServiceOnline();
    fn SetWindowUIType(ui_type: i32);
}

unsafe extern "C" fn on_render_service_added() {
    unsafe { InitWithRenderServiceAdded(); }
}

unsafe extern "C" fn on_ability_mgr_added() {
    unsafe { InitWithAbilityManagerServiceAdded(); }
}

unsafe extern "C" fn on_common_event_added() {
    unsafe { SubscribeWindowCommonEvent(); }
}

unsafe extern "C" fn on_multimodal_input_added() {
    unsafe { NotifyMMIServiceOnline(); }
}

impl WindowManagerService {
    pub fn on_start(&mut self) -> Result<(), WMError> {
        // 1. configure
        if let Err(_) = self.configure() {
            eprintln!("WindowManagerService on_start: configure failed");
        }

        // 2. restore maximize mode from persistent storage
        let max_key = std::ffi::CString::new("maximize_state").unwrap();
        let max_available = unsafe { PersistentStorageHasKey(max_key.as_ptr(), MAXIMIZE_STATE_TYPE) };
        if max_available {
            let mut max_val: i32 = 0;
            let got = unsafe { PersistentStorageGetInt(max_key.as_ptr(), &mut max_val, MAXIMIZE_STATE_TYPE) };
            if got {
                if max_val == MODE_AVOID_SYSTEM_BAR || max_val == MODE_FULL_FILL {
                    self.config.maximize_mode = max_val;
                }
            }
        }

        // 2.5. apply animation config to starting window
        crate::starting_window::set_animation_config(self.config.animation_curves.clone());

        // 3. Start inner manager
        self.start_window_inner_manager();

        // 3. determine multi window UI type
        let ui_type_key = std::ffi::CString::new("const.window.multiWindowUIType").unwrap();
        let ui_type_str = unsafe { SystemGetParameter(ui_type_key.as_ptr()) };
        if !ui_type_str.is_null() {
            let c_str = unsafe { std::ffi::CStr::from_ptr(ui_type_str) };
            match c_str.to_string_lossy().as_ref() {
                "HandsetSmartWindow" => unsafe { SetWindowUIType(PHONE_WINDOW) },
                "FreeFormMultiWindow" => unsafe { SetWindowUIType(PC_WINDOW) },
                "TabletSmartWindow" => unsafe { SetWindowUIType(PAD_WINDOW) },
                _ => {
                    eprintln!("[WindowManager] unknown multiWindowUIType: {}", c_str.to_string_lossy());
                },
            }
        } else {
            eprintln!("[WindowManager] multiWindowUIType parameter not found");
        }

        // 4. register listeners for service ability
        unsafe { AddSystemAbilityListener(RENDER_SERVICE, Some(on_render_service_added)); }
        unsafe { AddSystemAbilityListener(ABILITY_MGR_SERVICE_ID, Some(on_ability_mgr_added)); }
        unsafe { AddSystemAbilityListener(COMMON_EVENT_SERVICE_ID, Some(on_common_event_added)); }
        unsafe { AddSystemAbilityListener(MULTIMODAL_INPUT_SERVICE_ID, Some(on_multimodal_input_added)); }

        // Register the occlusion change callback early so that the RS can call it.
        self.init_with_render_service_added();

        // 5. publish service
        let self_ptr = self as *mut WindowManagerService as *mut std::ffi::c_void;
        let published = unsafe { PublishService(self_ptr) };
        if !published {
            eprintln!("WindowManagerService on_start: Publish failed");
        }

        Ok(())
    }

    fn start_window_inner_manager(&self) {
        crate::window_inner_manager::WindowInnerManager::start(&self.root, false);
    }
}
// END GENERATED BODY unit.rust.window.manager.on_start

// Repair addition: freeze display/unfreeze display delegations
impl WindowManagerService {
    pub fn freeze_display(&mut self, display_id: u64) -> bool {
        self.freeze_controller.freeze_display(display_id)
    }
    pub fn unfreeze_display(&mut self, display_id: u64) -> bool {
        self.freeze_controller.unfreeze_display(display_id)
    }
}

// Repair: visibility callback — always dispatch via event_sender (main handler channel)
impl WindowManagerService {
    pub fn init_with_render_service_added(&self) {
        let sender = self.event_sender.clone();
        let root = Arc::clone(&self.root);
        let cb = move |data: std::sync::Arc<crate::RSOcclusionData>| {
            let root2 = Arc::clone(&root);
            let task = Box::new(move || {
                let mut root = root2.lock().unwrap();
                let visible = crate::visibility_change::filter_visible_entries(&data);
                root.notify_window_visibility_change(&visible);
            });
            let _ = sender.send(task);
        };
        crate::rs_interface::register_occlusion_change_callback(cb);
    }

    #[allow(dead_code)]
    pub fn set_event_sender(&mut self, sender: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>) {
        // Replaces the current sender; note that the main-handler thread is still using the old one.
        // This is only intended for test injection; production should use the internal channel.
        self.event_sender = sender;
    }
}

// Registration for avoid area listener
impl WindowManagerService {
    pub fn register_avoid_area_listener(&self, window_id: u32, add: bool) -> WMError {
        let mut root = self.root.lock().unwrap();
        root.register_avoid_area_listener(window_id, add)
    }
}

fn is_scene_board_enabled() -> bool {
    false // stub
}

fn get_system_config_path() -> Option<PathBuf> {
    crate::missing_modules::get_config_path("etc/window/resources/window_manager_config.xml")
}

fn parse_config_from_string(input: &str) -> WindowManagerConfig {
    if input.is_empty() {
        return WindowManagerConfig::default();
    }
    // If the string starts with '<', treat as XML.
    if input.trim_start().starts_with('<') {
        return parse_xml_config(input).unwrap_or_else(|e| {
            eprintln!("[WindowManager] parse_config: XML error: {}, using default.", e);
            WindowManagerConfig::default()
        });
    }
    // Fallback: legacy key=value parsing
    let mut config = WindowManagerConfig::default();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(pos) = line.find('=') {
            let key = line[..pos].trim();
            let value = line[pos+1..].trim();
            match key {
                _ if key.starts_with("animation_curve.") => {
                    let name = &key["animation_curve.".len()..];
                    let curve = match_curve_name(value);
                    config.animation_curves.insert(name.to_string(), curve);
                },
                "corner_radius.fullscreen" => {
                    if let Some(v) = parse_corner_radius_value(value) {
                        config.window_effect.fullscreen_corner_radius = v;
                    }
                },
                "corner_radius.split" => {
                    if let Some(v) = parse_corner_radius_value(value) {
                        config.window_effect.split_corner_radius = v;
                    }
                },
                "corner_radius.float" => {
                    if let Some(v) = parse_corner_radius_value(value) {
                        config.window_effect.float_corner_radius = v;
                    }
                },
                "shadow_focused.elevation" => {
                    if let Ok(v) = value.parse::<f32>() { if v >= 0.0 { config.window_effect.focused_shadow.elevation = v; } }
                },
                "shadow_focused.color" => {
                    if let Some(c) = parse_shadow_color(value) { config.window_effect.focused_shadow.color = c; }
                },
                "shadow_focused.offsetX" => {
                    if let Ok(v) = value.parse::<f32>() { config.window_effect.focused_shadow.offset_x = v; }
                },
                "shadow_focused.offsetY" => {
                    if let Ok(v) = value.parse::<f32>() { config.window_effect.focused_shadow.offset_y = v; }
                },
                "shadow_focused.alpha" => {
                    if let Ok(v) = value.parse::<f32>() { if v >= 0.0 && v <= 1.0 { config.window_effect.focused_shadow.alpha = v; } }
                },
                "shadow_focused.radius" => {
                    if let Ok(v) = value.parse::<f32>() { if v >= 0.0 { config.window_effect.focused_shadow.radius = v; } }
                },
                "shadow_unfocused.elevation" => {
                    if let Ok(v) = value.parse::<f32>() { if v >= 0.0 { config.window_effect.unfocused_shadow.elevation = v; } }
                },
                "shadow_unfocused.color" => {
                    if let Some(c) = parse_shadow_color(value) { config.window_effect.unfocused_shadow.color = c; }
                },
                "shadow_unfocused.offsetX" => {
                    if let Ok(v) = value.parse::<f32>() { config.window_effect.unfocused_shadow.offset_x = v; }
                },
                "shadow_unfocused.offsetY" => {
                    if let Ok(v) = value.parse::<f32>() { config.window_effect.unfocused_shadow.offset_y = v; }
                },
                "shadow_unfocused.alpha" => {
                    if let Ok(v) = value.parse::<f32>() { if v >= 0.0 && v <= 1.0 { config.window_effect.unfocused_shadow.alpha = v; } }
                },
                "shadow_unfocused.radius" => {
                    if let Ok(v) = value.parse::<f32>() { if v >= 0.0 { config.window_effect.unfocused_shadow.radius = v; } }
                },
                _ => {}
            }
        }
    }
    config
}

fn match_curve_name(name: &str) -> AnimationCurve {
    match name {
        "easeOut" => AnimationCurve::EaseOut,
        "ease" => AnimationCurve::Ease,
        "easeIn" => AnimationCurve::EaseIn,
        "easeInOut" => AnimationCurve::EaseInOut,
        "linear" => AnimationCurve::Linear,
        "default" => AnimationCurve::Ease,
        _ => AnimationCurve::EaseOut,
    }
}

fn parse_corner_radius_value(s: &str) -> Option<f32> {
    match s.to_lowercase().as_str() {
        "off" => Some(0.0),
        "defaultcornerradiusxs" => Some(4.0),
        "defaultcornerradiuss" => Some(8.0),
        "defaultcornerradiusm" => Some(12.0),
        "defaultcornerradiusl" => Some(16.0),
        "defaultcornerradiusxl" => Some(24.0),
        _ => None,
    }
}

fn parse_shadow_color(hex: &str) -> Option<String> {
    if let Some(rest) = hex.strip_prefix('#') {
        if rest.len() == 6 || rest.len() == 8 {
            if rest.chars().all(|c| c.is_ascii_hexdigit()) {
                return Some(hex.to_string());
            }
        }
    }
    None
}

fn parse_xml_config(xml: &str) -> Result<WindowManagerConfig, &'static str> {
    if xml.trim().is_empty() {
        return Ok(WindowManagerConfig::default());
    }
    if !xml.trim_start().starts_with('<') {
        return Err("Not XML input");
    }
    let mut config = WindowManagerConfig::default();
    let tags = extract_tags(xml);
    let mut recognized = false;
    // Accumulate shadow fields per type: (focused_fields, unfocused_fields)
    let mut focused_fields: Vec<(String, String)> = Vec::new();
    let mut unfocused_fields: Vec<(String, String)> = Vec::new();
    let mut fullscreen_radius: Option<f32> = None;
    let mut split_radius: Option<f32> = None;
    let mut float_radius: Option<f32> = None;
    for (tag_path, content) in &tags {
        let path_lower = tag_path.to_lowercase();
        match path_lower.as_str() {
            "configs/appwindows/cornerradius/fullscreen" => {
                fullscreen_radius = parse_corner_radius_value(content);
                recognized = true;
            }
            "configs/appwindows/cornerradius/split" => {
                split_radius = parse_corner_radius_value(content);
                recognized = true;
            }
            "configs/appwindows/cornerradius/float" => {
                float_radius = parse_corner_radius_value(content);
                recognized = true;
            }
            p if p.starts_with("configs/appwindows/shadow/focused/") => {
                let field = p.strip_prefix("configs/appwindows/shadow/focused/").unwrap().to_string();
                focused_fields.push((field, content.clone()));
                recognized = true;
            }
            p if p.starts_with("configs/appwindows/shadow/unfocused/") => {
                let field = p.strip_prefix("configs/appwindows/shadow/unfocused/").unwrap().to_string();
                unfocused_fields.push((field, content.clone()));
                recognized = true;
            }
            _ => {}
        }
    }
    // Apply corner radius only if all three keys succeed
    if let (Some(fr), Some(sr), Some(flr)) = (fullscreen_radius, split_radius, float_radius) {
        config.window_effect.fullscreen_corner_radius = fr;
        config.window_effect.split_corner_radius = sr;
        config.window_effect.float_corner_radius = flr;
    }
    // Apply shadow configs all-or-nothing
    if let Some(shadow) = parse_shadow_fields(&focused_fields) {
        config.window_effect.focused_shadow = shadow;
    }
    if let Some(shadow) = parse_shadow_fields(&unfocused_fields) {
        config.window_effect.unfocused_shadow = shadow;
    }
    // Extract curves
    let curves = extract_curves(xml);
    for (name, curve_type) in curves {
        config.animation_curves.insert(name, match_curve_name(&curve_type));
        recognized = true;
    }
    if recognized {
        Ok(config)
    } else {
        Err("No recognized configuration items found")
    }
}

fn parse_shadow_fields(fields: &[(String, String)]) -> Option<crate::ShadowParams> {
    let mut shadow = crate::ShadowParams::default();
    let mut valid = true;
    for (field, content) in fields {
        match field.as_str() {
            "elevation" => {
                if let Ok(v) = content.parse::<f32>() {
                    if v >= 0.0 { shadow.elevation = v; } else { valid = false; }
                } else { valid = false; }
            }
            "color" => {
                if parse_shadow_color(content).is_some() {
                    shadow.color = content.clone();
                } else { valid = false; }
            }
            "offsetx" => {
                if let Ok(v) = content.parse::<f32>() { shadow.offset_x = v; } else { valid = false; }
            }
            "offsety" => {
                if let Ok(v) = content.parse::<f32>() { shadow.offset_y = v; } else { valid = false; }
            }
            "alpha" => {
                if let Ok(v) = content.parse::<f32>() {
                    if v >= 0.0 && v <= 1.0 { shadow.alpha = v; } else { valid = false; }
                } else { valid = false; }
            }
            "radius" => {
                if let Ok(v) = content.parse::<f32>() {
                    if v >= 0.0 { shadow.radius = v; } else { valid = false; }
                } else { valid = false; }
            }
            _ => {}
        }
    }
    if valid { Some(shadow) } else {
        eprintln!("[XML] invalid shadow segment rejected");
        None
    }
}

/// Extract tag paths and their text content from XML-like string.
fn extract_tags(xml: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut path: Vec<String> = Vec::new();
    let mut in_tag = false;
    let mut current_text = String::new();
    let mut chars = xml.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c == '<' {
            chars.next();
            if chars.peek() == Some(&'/') {
                chars.next();
                // End tag
                let tag = read_until(&mut chars, '>');
                if path.last().map_or(false, |p| p == &tag) {
                    let full_path = path.join("/");
                    if !current_text.is_empty() {
                        result.push((full_path.clone(), current_text.clone()));
                    }
                    path.pop();
                }
                current_text.clear();
            } else if chars.peek() == Some(&'?') || chars.peek() == Some(&'!') {
                // Skip processing instructions and comments
                skip_special(&mut chars);
            } else {
                // Start tag or empty-element
                let tag = read_until(&mut chars, '>');
                if tag.ends_with('/') {
                    // Empty element
                    let tag = tag[..tag.len()-1].trim().to_string();
                    // Extract attributes for curves
                    // We'll handle curve extraction separately
                    // No text content for empty elements
                } else {
                    path.push(tag);
                    in_tag = true;
                    current_text.clear();
                }
            }
        } else {
            if in_tag {
                let t = read_text(&mut chars);
                current_text.push_str(&t);
            } else {
                chars.next();
            }
        }
    }
    result
}

fn read_until(chars: &mut std::iter::Peekable<std::str::Chars>, stop: char) -> String {
    let mut s = String::new();
    while let Some(&c) = chars.peek() {
        if c == stop {
            chars.next();
            break;
        }
        s.push(c);
        chars.next();
    }
    s
}

fn skip_special(chars: &mut std::iter::Peekable<std::str::Chars>) {
    // Skip until '>'
    while let Some(&c) = chars.peek() {
        if c == '>' {
            chars.next();
            break;
        }
        chars.next();
    }
}

fn read_text(chars: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut s = String::new();
    while let Some(&c) = chars.peek() {
        if c == '<' {
            break;
        }
        s.push(c);
        chars.next();
    }
    s
}

/// Extract animationCurve name and curve attributes from XML.
fn extract_curves(xml: &str) -> Vec<(String, String)> {
    let mut curves = Vec::new();
    let mut chars = xml.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c == '<' {
            chars.next();
            if chars.peek() == Some(&'/') {
                chars.next();
                read_until(&mut chars, '>');
            } else if chars.peek() == Some(&'?') || chars.peek() == Some(&'!') {
                skip_special(&mut chars);
            } else {
                let tag = read_until(&mut chars, '>');
                let tag_lower = tag.to_lowercase();
                if tag_lower.starts_with("animationcurve") || tag_lower.starts_with("curve ") || tag_lower.starts_with("curve>") {
                    // Try to parse attributes
                    let mut name = String::new();
                    let mut curve_type = String::new();
                    // Simple attribute extraction
                    let attrs = if tag.ends_with('/') { tag[..tag.len()-1].to_string() } else { tag };
                    let parts: Vec<&str> = attrs.split_whitespace().collect();
                    for part in &parts {
                        if let Some(eq) = part.find('=') {
                            let key = part[..eq].trim().to_lowercase();
                            let val = part[eq+1..].trim().trim_matches('"').trim_matches('\'');
                            if key == "name" {
                                name = val.to_string();
                            } else if key == "curve" || key == "type" {
                                curve_type = val.to_string();
                            }
                        }
                    }
                    if !name.is_empty() {
                        let ct = if curve_type.is_empty() { name.clone() } else { curve_type };
                        curves.push((name, ct));
                    }
                }
            }
        } else {
            chars.next();
        }
    }
    curves
}

fn set_shadow_field(shadow: &mut crate::ShadowParams, field: &str, text: &str) {
    match field {
        "elevation" => { if let Ok(v) = text.parse::<f32>() { shadow.elevation = v; } }
        "color" => { shadow.color = text.to_string(); }
        "offsetx" => { if let Ok(v) = text.parse::<f32>() { shadow.offset_x = v; } }
        "offsety" => { if let Ok(v) = text.parse::<f32>() { shadow.offset_y = v; } }
        "alpha" => { if let Ok(v) = text.parse::<f32>() { shadow.alpha = v; } }
        "radius" => { if let Ok(v) = text.parse::<f32>() { shadow.radius = v; } }
        _ => {}
    }
}
