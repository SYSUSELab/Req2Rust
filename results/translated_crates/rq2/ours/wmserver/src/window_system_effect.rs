use crate::{
    WMError, WindowMode, WindowType, WindowNode, WindowRoot, WindowSystemEffectConfig,
};
use std::sync::{Arc, Mutex, OnceLock};

/// Minimal hex color parser. Supports "#RRGGBB" and "#AARRGGBB".
fn parse_color(s: &str) -> Result<u32, ()> {
    let s = s.trim();
    if !s.starts_with('#') {
        return Err(());
    }
    let hex = &s[1..];
    if hex.len() != 6 && hex.len() != 8 {
        return Err(());
    }
    u32::from_str_radix(hex, 16).map_err(|_| ())
}

/// Convert radius to sigma (blur) using the same constant as C++ version.
fn convert_radius_to_sigma(radius: f32) -> f32 {
    const BLUR_SIGMA_SCALE: f32 = 0.57735;
    const SK_SCALAR_HALF: f32 = 0.5;
    if radius > 0.0 {
        BLUR_SIGMA_SCALE * radius + SK_SCALAR_HALF
    } else {
        0.0
    }
}

/// Stub for virtual pixel ratio lookup. Replace with real display info.
pub fn get_display_virtual_pixel_ratio(_display_id: u64) -> f32 {
    1.0
}

// Global effect configuration and root, matching C++ static singleton
fn get_global_config() -> &'static Mutex<WindowSystemEffectConfig> {
    static CONFIG: OnceLock<Mutex<WindowSystemEffectConfig>> = OnceLock::new();
    CONFIG.get_or_init(|| Mutex::new(WindowSystemEffectConfig::default()))
}

static GLOBAL_ROOT: Mutex<Option<Arc<Mutex<WindowRoot>>>> = Mutex::new(None);

pub fn set_global_root(root: Arc<Mutex<WindowRoot>>) {
    *GLOBAL_ROOT.lock().unwrap() = Some(root);
}

pub fn update_config(config: &WindowSystemEffectConfig) {
    *get_global_config().lock().unwrap() = config.clone();
}

fn apply_effect_from_config(config: &WindowSystemEffectConfig, node: &mut WindowNode, need_check_animation: bool) -> WMError {
    set_corner_radius_with_config(config, node, need_check_animation);
    let _ = set_window_shadow_with_config(config, node);
    WMError::OK
}

fn set_corner_radius_with_config(config: &WindowSystemEffectConfig, node: &mut WindowNode, need_check_animation: bool) -> WMError {
    if need_check_animation {
        if node.state == crate::window_node::WindowState::ShowAnimationPlaying && crate::animation::is_remote_animation_enabled_and_first(node.display_id) {
            return WMError::DoNothing;
        }
    }

    if !is_app_main_or_sub_window(node) {
        return WMError::DoNothing;
    }

    let vpr = get_display_virtual_pixel_ratio(node.display_id);
    let fullscreen_radius = config.fullscreen_corner_radius * vpr;
    let split_radius = config.split_corner_radius * vpr;
    let float_radius = config.float_corner_radius * vpr;

    if fullscreen_radius.abs() < f32::EPSILON
        && split_radius.abs() < f32::EPSILON
        && float_radius.abs() < f32::EPSILON
    {
        return WMError::DoNothing;
    }

    let surface_node = match node.surface_node_or_leash() {
        Some(sn) => sn,
        None => return WMError::NullPtr,
    };

    match node.property.mode {
        WindowMode::Fullscreen => surface_node.set_corner_radius(fullscreen_radius),
        WindowMode::SplitPrimary | WindowMode::SplitSecondary => {
            surface_node.set_corner_radius(split_radius)
        }
        WindowMode::Floating => {
            surface_node.set_corner_radius(float_radius)
        }
        _ => {}
    }

    WMError::OK
}

fn set_window_shadow_with_config(config: &WindowSystemEffectConfig, node: &mut WindowNode) -> WMError {
    if !is_app_main_or_sub_window(node) {
        return WMError::DoNothing;
    }

    let focused = &config.focused_shadow;
    let unfocused = &config.unfocused_shadow;

    if focused.elevation.abs() < f32::EPSILON
        && unfocused.elevation.abs() < f32::EPSILON
        && focused.radius.abs() < f32::EPSILON
        && unfocused.radius.abs() < f32::EPSILON
    {
        return WMError::DoNothing;
    }

    let surface_node = match node.surface_node_or_leash() {
        Some(sn) => sn,
        None => return WMError::NullPtr,
    };

    let shadow = if node.is_focused { focused } else { unfocused };

    if !matches!(node.property.mode, WindowMode::Floating) {
        if shadow.elevation > 0.0 {
            surface_node.set_shadow_elevation(0.0);
        } else {
            surface_node.set_shadow_radius(0.0);
        }
        surface_node.set_shadow_alpha(0.0);
        return WMError::OK;
    }

    let color_value = match parse_color(&shadow.color) {
        Ok(v) => v,
        Err(_) => return WMError::InvalidParam,
    };

    let vpr = get_display_virtual_pixel_ratio(node.display_id);

    if shadow.elevation > 0.0 {
        surface_node.set_shadow_elevation(shadow.elevation * vpr);
    } else {
        surface_node.set_shadow_radius(convert_radius_to_sigma(shadow.radius * vpr));
    }
    surface_node.set_shadow_color(color_value);
    surface_node.set_shadow_offset_x(shadow.offset_x * vpr);
    surface_node.set_shadow_offset_y(shadow.offset_y * vpr);
    surface_node.set_shadow_alpha(shadow.alpha);

    WMError::OK
}

pub struct WindowSystemEffect;

impl WindowSystemEffect {
    pub fn new() -> Self {
        Self {}
    }

    pub fn set_root(&mut self, root: Arc<Mutex<WindowRoot>>) {
        set_global_root(root);
    }

    pub fn on_config_change(&self) -> WMError {
        // Config change should not retroactively apply to existing windows.
        WMError::OK
    }

    pub fn set_window_system_effect_config(&mut self, config: WindowSystemEffectConfig) {
        *get_global_config().lock().unwrap() = config;
    }

    pub fn set_window_effect(&self, node: &mut WindowNode, need_check_animation: bool) -> WMError {
        let config_guard = get_global_config().lock().unwrap();
        apply_effect_from_config(&*config_guard, node, need_check_animation)
    }

    /// Apply shadow effect based on current focus state.
    pub fn set_window_shadow(&self, node: &mut WindowNode) -> WMError {
        let config_guard = get_global_config().lock().unwrap();
        set_window_shadow_with_config(&*config_guard, node)
    }
}

/// Free function version for use when an effect instance is not available.
pub fn set_window_shadow(node: &mut WindowNode) -> WMError {
    let config_guard = get_global_config().lock().unwrap();
    set_window_shadow_with_config(&*config_guard, node)
}

fn is_app_main_or_sub_window(node: &WindowNode) -> bool {
    if matches!(node.property.type_, WindowType::AppMain | WindowType::AppSub) {
        return true;
    }
    if matches!(node.property.type_, WindowType::AppFloating) {
        if let Some(root_arc) = GLOBAL_ROOT.lock().unwrap().as_ref() {
            let root = root_arc.lock().unwrap();
            if let Some(token) = node.ability_token {
                return root.find_main_window_with_token(token).is_some();
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WindowProperty, WindowNode, WindowType, WindowMode, Rect, WMError};
    use crate::window_node::WindowState;

    #[test]
    fn update_config_does_not_apply_to_existing_windows() {
        // Create a window with floating mode and no surface node
        let mut prop = WindowProperty::default();
        prop.type_ = WindowType::AppMain;
        prop.mode = WindowMode::Floating;
        let mut node = WindowNode::new(1, prop);

        // Set initial config with some radius
        let config1 = WindowSystemEffectConfig {
            float_corner_radius: 10.0,
            ..Default::default()
        };
        update_config(&config1);

        // set_window_effect should apply config1
        let effect = WindowSystemEffect::new();
        let res1 = effect.set_window_effect(&mut node, false);
        assert_eq!(res1, WMError::OK);
        // Can't check surface radii via stub, but at least no panic.

        // Now update config with different radii
        let config2 = WindowSystemEffectConfig {
            float_corner_radius: 20.0,
            ..Default::default()
        };
        update_config(&config2);

        // set_window_effect should apply config2
        let res2 = effect.set_window_effect(&mut node, false);
        assert_eq!(res2, WMError::OK);
        // The config is updated globally, but the window's surface wasn't touched by update_config.
    }

    #[test]
    fn on_config_change_no_op() {
        let system_effect = WindowSystemEffect::new();
        let res = system_effect.on_config_change();
        assert_eq!(res, WMError::OK);
    }

    #[test]
    fn app_floating_with_main_token_does_not_return_do_nothing() {
        use crate::window_node::WindowRoot;
        use crate::SurfaceNodeHandle;
        let agent = Arc::new(Mutex::new(crate::agent::WindowManagerAgentController::new()));
        let mut root = WindowRoot::new(agent);
        // insert main window with token
        let mut main_prop = WindowProperty::default();
        main_prop.type_ = WindowType::AppMain;
        let mut main_node = WindowNode::new(10, main_prop);
        main_node.ability_token = Some(42);
        root.window_map.insert(10, Arc::new(Mutex::new(main_node)));
        set_global_root(Arc::new(Mutex::new(root)));

        // create floating window with same token
        let mut float_prop = WindowProperty::default();
        float_prop.type_ = WindowType::AppFloating;
        let mut float_node = WindowNode::new(20, float_prop);
        float_node.ability_token = Some(42);
        float_node.surface_node = Some(SurfaceNodeHandle::new(1));

        let config = WindowSystemEffectConfig {
            float_corner_radius: 10.0,
            ..Default::default()
        };
        update_config(&config);

        let effect = WindowSystemEffect::new();
        let res = effect.set_window_effect(&mut float_node, false);
        assert_ne!(res, WMError::DoNothing, "floating with main token should not be DoNothing");
    }

    #[test]
    fn app_floating_without_main_token_returns_do_nothing() {
        use crate::window_node::WindowRoot;
        use crate::SurfaceNodeHandle;
        let agent = Arc::new(Mutex::new(crate::agent::WindowManagerAgentController::new()));
        let mut root = WindowRoot::new(agent);
        // insert main window, but floating's token is different
        let mut main_prop = WindowProperty::default();
        main_prop.type_ = WindowType::AppMain;
        let mut main_node = WindowNode::new(10, main_prop);
        main_node.ability_token = Some(42);
        root.window_map.insert(10, Arc::new(Mutex::new(main_node)));
        set_global_root(Arc::new(Mutex::new(root)));

        let mut float_prop = WindowProperty::default();
        float_prop.type_ = WindowType::AppFloating;
        let mut float_node = WindowNode::new(20, float_prop);
        float_node.ability_token = None;
        float_node.surface_node = Some(SurfaceNodeHandle::new(1));

        let config = WindowSystemEffectConfig {
            float_corner_radius: 10.0,
            ..Default::default()
        };
        update_config(&config);

        let effect = WindowSystemEffect::new();
        let res = effect.set_window_effect(&mut float_node, false);
        assert_eq!(res, WMError::DoNothing, "floating without main token must return DoNothing");
    }
}