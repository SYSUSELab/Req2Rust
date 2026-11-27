pub use crate::*;

// 管理远程动画控制器连接，窗口过渡事件的验证和分发，以及动画优先标志和任务延迟。

use std::sync::{Arc, Mutex};
use crate::*;
use crate::window_node::{WindowNode, WindowState};
use crate::minimize_app::{MinimizeApp, MinimizeReason};
use crate::WindowMode;


// unit_id: unit.rust.animation.animation_target
// description: 动画目标结构体，封装窗口节点信息供远程动画控制器使用。
// BEGIN GENERATED BODY unit.rust.animation.animation_target
#[derive(Clone, Debug)]
pub struct AnimationTarget {
    pub window_id: u32,
    pub rect: crate::Rect,
    pub surface_node: Option<crate::SurfaceNodeHandle>,
}

impl AnimationTarget {
    pub fn new(window_id: u32, rect: crate::Rect, surface_node: Option<crate::SurfaceNodeHandle>) -> Self {
        AnimationTarget { window_id, rect, surface_node }
    }

    pub fn from_window_node(node: &crate::window_node::WindowNode) -> Self {
        AnimationTarget {
            window_id: node.id,
            rect: node.get_rect(),
            surface_node: node.surface_node.clone(),
        }
    }
}
// END GENERATED BODY unit.rust.animation.animation_target

// unit_id: unit.rust.animation.start_app_type
// description: 启动应用类型枚举，用于 OnStartApp 回调中区分启动来源。
// BEGIN GENERATED BODY unit.rust.animation.start_app_type
pub enum StartAppType {
    FromLauncher,
    FromRecent,
    FromOther,
}
// END GENERATED BODY unit.rust.animation.start_app_type

// unit_id: unit.rust.animation.remote_animation_controller_trait
// description: 定义远程动画控制器接口，供外部系统实现以接收窗口过渡动画请求和控制回调。包含 on_app_transition, on_start_app, on_minimize_window, on_close_window, on_app_back_transition 等方法。
// BEGIN GENERATED BODY unit.rust.animation.remote_animation_controller_trait
pub trait RemoteAnimationController {
    fn on_app_transition(
        &self,
        src: &AnimationTarget,
        dst: &AnimationTarget,
        show_callback: Box<dyn FnOnce() + Send>,
        hide_callback: Box<dyn FnOnce() + Send>,
    ) -> Result<(), WMError>;

    fn on_start_app(
        &self,
        target: &AnimationTarget,
        start_type: StartAppType,
        callback: Box<dyn FnOnce() + Send>,
    ) -> Result<(), WMError>;

    fn on_minimize_window(
        &self,
        target: &AnimationTarget,
        callback: Box<dyn FnOnce() + Send>,
    ) -> Result<(), WMError>;

    fn on_close_window(
        &self,
        target: &AnimationTarget,
        callback: Box<dyn FnOnce() + Send>,
    ) -> Result<(), WMError>;

    fn on_app_back_transition(
        &self,
        src: &AnimationTarget,
        dst: &AnimationTarget,
        show_callback: Box<dyn FnOnce() + Send>,
        hide_callback: Box<dyn FnOnce() + Send>,
    ) -> Result<(), WMError>;
}
// END GENERATED BODY unit.rust.animation.remote_animation_controller_trait

// Removed AnimationState; pending_destroy_task replaced by per-node storage.
// unit_id: unit.rust.animation.remote_animation_manager
pub struct RemoteAnimationManager {
    pub controller: Option<std::boxed::Box<dyn RemoteAnimationController>>,
    pub is_animation_first: bool,
    pub window_root: Arc<Mutex<crate::window_node::WindowRoot>>,
    pub remote_animation_enabled: std::collections::HashMap<u64, bool>,
}

impl RemoteAnimationManager {
    pub fn new(window_root: Arc<Mutex<crate::window_node::WindowRoot>>) -> Self {
        Self {
            controller: None,
            is_animation_first: false,
            window_root,
            remote_animation_enabled: std::collections::HashMap::new(),
        }
    }
}
// END GENERATED BODY unit.rust.animation.remote_animation_manager

// unit_id: unit.rust.animation.controller
// description: 对应原设计 unit.anim.controller：实现远程动画控制器的基本管理方法，包括检查控制器是否可用、设置/获取动画优先标志。
// BEGIN GENERATED BODY unit.rust.animation.controller
impl RemoteAnimationManager {
    /// Returns true if a remote animation controller is currently set.
    pub fn check_controller(&self) -> bool {
        self.controller.is_some()
    }

    /// Sets the animation-first flag. When true, window destruction and layout tasks
    /// are deferred until the remote animation finishes.
    pub fn set_animation_first(&mut self, first: bool) {
        self.is_animation_first = first;
    }

    /// Returns the current value of the animation-first flag.
    pub fn get_animation_first(&self) -> bool {
        self.is_animation_first
    }
}
// END GENERATED BODY unit.rust.animation.controller

// unit_id: unit.rust.animation.transition
// description: 对应原设计 unit.anim.transition：实现 NotifyWindowTransition 的核心逻辑，包括节点验证、事件类型确定、分派到对应的动画通知方法，并管理动画状态机和任务延迟。
// calls: unit.rust.animation.controller
// requirements_refs: requirements://wmserver/files/include_remote_animation_h, requirements://wmserver/files/src_remote_animation_cpp
// BEGIN GENERATED BODY unit.rust.animation.transition
pub enum TransitionEventType {
    AppTransition,
    Minimize,
    Close,
    BackTransition,
    BackgroundTransition,
    Invalid,
}

impl RemoteAnimationManager {
    pub fn notify_transition(
        &mut self,
        src_node: Option<&Arc<Mutex<WindowNode>>>,
        dst_node: Option<&Arc<Mutex<WindowNode>>>,
        event_hint: Option<TransitionEventType>,
    ) -> Result<(), WMError> {
        if !self.check_controller() {
            return Err(WMError::NoRemoteAnimation);
        }
        if !self.check_transition(src_node, dst_node) {
            return Err(WMError::NoRemoteAnimation);
        }
        let event = self.get_transition_event(src_node, dst_node, event_hint);
        match event {
            TransitionEventType::AppTransition => {
                if let Some(dst_node) = dst_node {
                    self.notify_animation_transition(src_node, dst_node)
                } else {
                    Err(WMError::InvalidParam)
                }
            }
            TransitionEventType::Minimize => {
                if let Some(src_node) = src_node {
                    self.notify_animation_minimize(src_node)
                } else {
                    Err(WMError::InvalidParam)
                }
            }
            TransitionEventType::Close => {
                if let Some(src_node) = src_node {
                    self.notify_animation_close(src_node)
                } else {
                    Err(WMError::InvalidParam)
                }
            }
            TransitionEventType::BackTransition | TransitionEventType::BackgroundTransition => {
                if let (Some(src_node), Some(dst_node)) = (src_node, dst_node) {
                    self.notify_animation_back_transition(src_node, dst_node)
                } else {
                    Err(WMError::InvalidParam)
                }
            }
            TransitionEventType::Invalid => Err(WMError::InvalidParam),
        }
    }

    fn check_support_window_mode(mode: WindowMode) -> bool {
        match mode {
            WindowMode::Fullscreen | WindowMode::SplitPrimary | WindowMode::SplitSecondary | WindowMode::Floating => true,
            _ => false,
        }
    }

    fn is_remote_animation_enabled(&self, display_id: u64) -> bool {
        self.remote_animation_enabled.get(&display_id).copied().unwrap_or(false)
    }

    fn check_transition(
        &self,
        src: Option<&Arc<Mutex<WindowNode>>>,
        dst: Option<&Arc<Mutex<WindowNode>>>,
    ) -> bool {
        if src.is_none() && dst.is_none() {
            return false;
        }
        if let Some(src_node) = src {
            if let Ok(src_node) = src_node.lock() {
                if src_node.surface_node.as_ref().or(src_node.leash_surface.as_ref()).is_none() {
                    return false;
                }
            } else {
                return false;
            }
        }
        if let Some(dst_node) = dst {
            if let Ok(dst_node) = dst_node.lock() {
                if dst_node.surface_node.as_ref().or(dst_node.leash_surface.as_ref()).is_none() {
                    return false;
                }
                if !Self::check_support_window_mode(dst_node.property.mode) {
                    return false;
                }
                let display_id = dst_node.display_id;
                if !self.is_remote_animation_enabled(display_id) {
                    return false;
                }
            } else {
                return false;
            }
        }
        true
    }

    fn get_transition_event(
        &self,
        src: Option<&Arc<Mutex<WindowNode>>>,
        dst: Option<&Arc<Mutex<WindowNode>>>,
        hint: Option<TransitionEventType>,
    ) -> TransitionEventType {
        if let Some(hint) = hint {
            if !matches!(hint, TransitionEventType::Invalid) {
                return hint;
            }
        }
        match (src, dst) {
            (Some(_), Some(_)) => TransitionEventType::AppTransition,
            (None, Some(_)) => TransitionEventType::AppTransition,
            (Some(_), None) => TransitionEventType::Minimize,
            (None, None) => TransitionEventType::Invalid,
        }
    }

    fn notify_animation_transition(
        &mut self,
        src_node: Option<&Arc<Mutex<WindowNode>>>,
        dst_node: &Arc<Mutex<WindowNode>>,
    ) -> Result<(), WMError> {
        let window_root = self.window_root.clone();
        let is_animation_first = self.is_animation_first;

        let dst_id = {
            let dst = dst_node.lock().map_err(|_| WMError::NullPtr)?;
            dst.id
        };

        let show_callback: Box<dyn FnOnce() + Send> = {
            let dst_clone = dst_node.clone();
            Box::new(move || {
                if let Ok(mut node) = dst_clone.lock() {
                    let _ = node.transition_to(WindowState::ShowAnimationDone);
                }
            })
        };

        if let Some(src_node) = src_node {
            // Check if src_node needs minimization; if not, treat as OnStartApp (no src target)
            {
                let src = src_node.lock().map_err(|_| WMError::NullPtr)?;
                if !MinimizeApp::is_node_need_minimize_with_reason(&*src, MinimizeReason::OtherWindow) {
                    // fall through to OnStartApp path
                    drop(src);
                    let dst_target = AnimationTarget {
                        window_id: dst_id,
                        rect: crate::Rect::new(0, 0, 0, 0),
                        surface_node: None,
                    };
                    let start_type = self.determine_start_app_type(dst_node);
                    let start_callback = show_callback;
                    return if let Some(ref controller) = self.controller {
                        controller.on_start_app(&dst_target, start_type, start_callback)
                    } else {
                        Err(WMError::NoRemoteAnimation)
                    }
                }
            }

            let src_id = {
                let src = src_node.lock().map_err(|_| WMError::NullPtr)?;
                src.id
            };

            // set animation playing states
            {
                let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
                src.transition_to(WindowState::HideAnimationPlaying)?;
            }
            {
                let mut dst = dst_node.lock().map_err(|_| WMError::NullPtr)?;
                dst.transition_to(WindowState::ShowAnimationPlaying)?;
            }

            let hide_callback: Box<dyn FnOnce() + Send> = if is_animation_first {
                let src_clone = src_node.clone();
                let task: Box<dyn FnOnce() + Send> = Box::new(move || {
                    if let Ok(mut node) = src_clone.lock() {
                        let _ = node.transition_to(WindowState::HideAnimationDone);
                    }
                });
                // Store deferred task in per-node storage and increment count
                {
                    let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
                    src.deferred_destroy_task = Some(task);
                    src.animation_task_count += 1;
                }
                // The hide_callback will execute the deferred task when called by remote controller
                let src_clone2 = src_node.clone();
                Box::new(move || {
                    if let Ok(mut node) = src_clone2.lock() {
                        if let Some(task) = node.deferred_destroy_task.take() {
                            task();
                            node.animation_task_count -= 1;
                        }
                    }
                })
            } else {
                let src_clone = src_node.clone();
                Box::new(move || {
                    if let Ok(mut node) = src_clone.lock() {
                        let _ = node.transition_to(WindowState::HideAnimationDone);
                    }
                })
            };

            let src_target = AnimationTarget {
                window_id: src_id,
                rect: crate::Rect::new(0, 0, 0, 0),
                surface_node: None,
            };
            let dst_target = AnimationTarget {
                window_id: dst_id,
                rect: crate::Rect::new(0, 0, 0, 0),
                surface_node: None,
            };

            if let Some(ref controller) = self.controller {
                controller.on_app_transition(&src_target, &dst_target, show_callback, hide_callback)
            } else {
                Err(WMError::NoRemoteAnimation)
            }
        } else {
            let dst_target = AnimationTarget {
                window_id: dst_id,
                rect: crate::Rect::new(0, 0, 0, 0),
                surface_node: None,
            };
            let start_type = self.determine_start_app_type(dst_node);
            let start_callback = show_callback;
            if let Some(ref controller) = self.controller {
                controller.on_start_app(&dst_target, start_type, start_callback)
            } else {
                Err(WMError::NoRemoteAnimation)
            }
        }
    }

    fn determine_start_app_type(&self, node: &Arc<Mutex<WindowNode>>) -> StartAppType {
        if let Ok(node) = node.lock() {
            match node.property.type_ {
                crate::WindowType::BootAnimation => StartAppType::FromLauncher,
                crate::WindowType::AppMain => StartAppType::FromOther,
                _ => StartAppType::FromOther,
            }
        } else {
            StartAppType::FromOther
        }
    }

    fn notify_animation_minimize(
        &mut self,
        src_node: &Arc<Mutex<WindowNode>>,
    ) -> Result<(), WMError> {
        let window_root = self.window_root.clone();
        let is_animation_first = self.is_animation_first;

        let src_id = {
            let src = src_node.lock().map_err(|_| WMError::NullPtr)?;
            src.id
        };

        // Unconditional immediate removal before constructing callbacks
        {
            if let Ok(mut root) = window_root.lock() {
                let _ = root.remove_node(src_id);
            }
        }

        let src_target = AnimationTarget {
            window_id: src_id,
            rect: crate::Rect::new(0, 0, 0, 0),
            surface_node: None,
        };

        {
            let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
            src.transition_to(WindowState::HideAnimationPlaying)?;
        }

        let hide_callback: Box<dyn FnOnce() + Send> = if is_animation_first {
            let src_clone = src_node.clone();
            let task: Box<dyn FnOnce() + Send> = Box::new(move || {
                if let Ok(mut node) = src_clone.lock() {
                    let _ = node.transition_to(WindowState::HideAnimationDone);
                }
            });
            // Store deferred task in per-node storage and increment count
            {
                let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
                src.deferred_destroy_task = Some(task);
                src.animation_task_count += 1;
            }
            let src_clone2 = src_node.clone();
            Box::new(move || {
                if let Ok(mut node) = src_clone2.lock() {
                    if let Some(task) = node.deferred_destroy_task.take() {
                        task();
                        node.animation_task_count -= 1;
                    }
                }
            })
        } else {
            let src_clone = src_node.clone();
            Box::new(move || {
                if let Ok(mut node) = src_clone.lock() {
                    let _ = node.transition_to(WindowState::HideAnimationDone);
                }
            })
        };

        if let Some(ref controller) = self.controller {
            controller.on_minimize_window(&src_target, hide_callback)
        } else {
            Err(WMError::NoRemoteAnimation)
        }
    }

    fn notify_animation_close(
        &mut self,
        src_node: &Arc<Mutex<WindowNode>>,
    ) -> Result<(), WMError> {
        let window_root = self.window_root.clone();
        let is_animation_first = self.is_animation_first;

        let src_id = {
            let src = src_node.lock().map_err(|_| WMError::NullPtr)?;
            src.id
        };

        // Unconditional immediate removal before constructing callbacks
        {
            if let Ok(mut root) = window_root.lock() {
                let _ = root.remove_node(src_id);
            }
        }

        let src_target = AnimationTarget {
            window_id: src_id,
            rect: crate::Rect::new(0, 0, 0, 0),
            surface_node: None,
        };

        {
            let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
            src.transition_to(WindowState::HideAnimationPlaying)?;
        }

        let hide_callback: Box<dyn FnOnce() + Send> = if is_animation_first {
            let src_clone = src_node.clone();
            let task: Box<dyn FnOnce() + Send> = Box::new(move || {
                if let Ok(mut node) = src_clone.lock() {
                    let _ = node.transition_to(WindowState::HideAnimationDone);
                }
            });
            {
                let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
                src.deferred_destroy_task = Some(task);
                src.animation_task_count += 1;
            }
            let src_clone2 = src_node.clone();
            Box::new(move || {
                if let Ok(mut node) = src_clone2.lock() {
                    if let Some(task) = node.deferred_destroy_task.take() {
                        task();
                        node.animation_task_count -= 1;
                    }
                }
            })
        } else {
            let src_clone = src_node.clone();
            Box::new(move || {
                if let Ok(mut node) = src_clone.lock() {
                    let _ = node.transition_to(WindowState::HideAnimationDone);
                }
            })
        };

        if let Some(ref controller) = self.controller {
            controller.on_close_window(&src_target, hide_callback)
        } else {
            Err(WMError::NoRemoteAnimation)
        }
    }

    fn notify_animation_back_transition(
        &mut self,
        src_node: &Arc<Mutex<WindowNode>>,
        dst_node: &Arc<Mutex<WindowNode>>,
    ) -> Result<(), WMError> {
        if !self.is_animation_first {
            return Err(WMError::NoRemoteAnimation);
        }

        let window_root = self.window_root.clone();

        let src_id = {
            let src = src_node.lock().map_err(|_| WMError::NullPtr)?;
            src.id
        };
        let dst_id = {
            let dst = dst_node.lock().map_err(|_| WMError::NullPtr)?;
            dst.id
        };

        // Capture snapshot of src_node surface and draw onto leash surface
        {
            let src = src_node.lock().map_err(|_| WMError::NullPtr)?;
            if let Some(ref leash_surface) = src.leash_surface {
                if let Some(ref surface_node) = src.surface_node {
                    if let Some(pixel_map) = crate::snapshot::get_surface_snapshot(surface_node, 300, src.property.rect) {
                        leash_surface.set_pixel_map(&pixel_map);
                    }
                }
            }
        }

        // Unconditional immediate removal before constructing callbacks
        {
            if let Ok(mut root) = window_root.lock() {
                let _ = root.remove_node(src_id);
            }
        }

        // set animation playing states
        {
            let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
            src.transition_to(WindowState::HideAnimationPlaying)?;
        }
        {
            let mut dst = dst_node.lock().map_err(|_| WMError::NullPtr)?;
            dst.transition_to(WindowState::ShowAnimationPlaying)?;
        }

        let show_callback: Box<dyn FnOnce() + Send> = {
            let dst_clone = dst_node.clone();
            Box::new(move || {
                if let Ok(mut node) = dst_clone.lock() {
                    let _ = node.transition_to(WindowState::ShowAnimationDone);
                }
            })
        };

        let hide_callback: Box<dyn FnOnce() + Send> = {
            let src_clone = src_node.clone();
            let task: Box<dyn FnOnce() + Send> = Box::new(move || {
                if let Ok(mut node) = src_clone.lock() {
                    let _ = node.transition_to(WindowState::HideAnimationDone);
                }
            });
            {
                let mut src = src_node.lock().map_err(|_| WMError::NullPtr)?;
                src.deferred_destroy_task = Some(task);
                src.animation_task_count += 1;
            }
            let src_clone2 = src_node.clone();
            Box::new(move || {
                if let Ok(mut node) = src_clone2.lock() {
                    if let Some(task) = node.deferred_destroy_task.take() {
                        task();
                        node.animation_task_count -= 1;
                    }
                }
            })
        };

        let src_target = AnimationTarget {
            window_id: src_id,
            rect: crate::Rect::new(0, 0, 0, 0),
            surface_node: None,
        };
        let dst_target = AnimationTarget {
            window_id: dst_id,
            rect: crate::Rect::new(0, 0, 0, 0),
            surface_node: None,
        };

        if let Some(ref controller) = self.controller {
            controller.on_app_back_transition(&src_target, &dst_target, show_callback, hide_callback)
        } else {
            Err(WMError::NoRemoteAnimation)
        }
    }
}

pub fn is_remote_animation_enabled_and_first(_display_id: u64) -> bool {
    false
}

pub fn update_window_animation(window_id: u32) {
    // TODO: implement real window animation update
}

// END GENERATED BODY unit.rust.animation.transition

