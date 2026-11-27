use crate::types::*;
use crate::window_node::WindowNode;

/// WindowShadowParameters for shadow configuration
#[derive(Debug, Clone)]
pub struct WindowShadowParameters {
    pub elevation: f32,
    pub color: String,
    pub offset_x: f32,
    pub offset_y: f32,
    pub alpha: f32,
    pub radius: f32,
}

impl Default for WindowShadowParameters {
    fn default() -> Self {
        WindowShadowParameters {
            elevation: 0.0,
            color: "#000000".to_string(),
            offset_x: 0.0,
            offset_y: 0.0,
            alpha: 0.0,
            radius: 0.0,
        }
    }
}

/// AppWindowEffectConfig
#[derive(Debug, Clone)]
pub struct AppWindowEffectConfig {
    pub full_screen_corner_radius: f32,
    pub split_corner_radius: f32,
    pub float_corner_radius: f32,
    pub focused_shadow: WindowShadowParameters,
    pub unfocused_shadow: WindowShadowParameters,
}

impl Default for AppWindowEffectConfig {
    fn default() -> Self {
        AppWindowEffectConfig {
            full_screen_corner_radius: 0.0,
            split_corner_radius: 0.0,
            float_corner_radius: 0.0,
            focused_shadow: WindowShadowParameters::default(),
            unfocused_shadow: WindowShadowParameters::default(),
        }
    }
}

/// WindowSystemEffect - manages window visual effects (corner radius, shadow).
/// Translated from OHOS Rosen::WindowSystemEffect.
pub struct WindowSystemEffect {
    config: AppWindowEffectConfig,
}

impl WindowSystemEffect {
    pub fn new() -> Self {
        WindowSystemEffect {
            config: AppWindowEffectConfig::default(),
        }
    }

    pub fn set_window_system_effect_config(config: AppWindowEffectConfig) {
        // Static config setter placeholder
    }

    pub fn set_window_effect(
        &self,
        node: &WindowNode,
        need_check_animation: bool,
    ) -> WMError {
        let _ = (node, need_check_animation);
        WMError::Ok
    }

    pub fn set_window_shadow(&self, node: &WindowNode) -> WMError {
        let _ = node;
        WMError::Ok
    }

    pub fn set_corner_radius(
        &self,
        node: &WindowNode,
        need_check_animation: bool,
    ) -> WMError {
        let _ = (node, need_check_animation);
        WMError::Ok
    }

    pub fn is_app_main_or_sub_or_floating_window(node: &WindowNode) -> bool {
        let wt = node.get_window_type();
        matches!(
            wt,
            WindowType::AppMainWindow
                | WindowType::AppSubWindow
                | WindowType::Float
                | WindowType::SystemFloat
        )
    }

    fn convert_radius_to_sigma(radius: f32) -> f32 {
        const BLUR_SIGMA_SCALE: f32 = 0.57735;
        if radius > 0.0 { BLUR_SIGMA_SCALE * radius + 0.5 } else { 0.0 }
    }
}
