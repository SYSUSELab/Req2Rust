// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Internal implementation of visual effects. Handles parameter routing
// and filter type registration.

use crate::common::*;
use crate::params::*;
use crate::shader_mask::GEShaderMask;
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Enumeration of all supported filter types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilterType {
    None = 0,
    KawaseBlur,
    MESABlur,
    Grey,
    AIBar,
    LinearGradientBlur,
    Magnifier,
    WaterRipple,
    DisplacementDistortFilter,
    ColorGradient,
    MaskTransition,
    // Mask types
    RippleMask,
    DoubleRippleMask,
    PixelMapMask,
    RadialGradientMask,
    WaveGradientMask,
    // Shader types
    DotMatrix,
    FlowLightSweep,
    ComplexShader,
    SoundWave,
    EdgeLight,
    BezierWarp,
    Dispersion,
    ContentLight,
    BorderLight,
    ContourDiagonalFlowLight,
    WavyRippleLight,
    AuroraNoise,
    ParticleCircularHalo,
    DirectionLight,
    VariableRadiusBlur,
    ColorGradientEffect,
    LightCave,
    Max,
}

impl Default for FilterType {
    fn default() -> Self {
        Self::None
    }
}

impl From<FilterType> for u32 {
    fn from(ft: FilterType) -> Self {
        ft as u32
    }
}

/// Route a parameter tag to a specific field update.
struct ParamRouter {
    float_routes: HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, f32) + Send + Sync>>,
    int_routes: HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, i32) + Send + Sync>>,
    uint32_routes: HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, u32) + Send + Sync>>,
    bool_routes: HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, bool) + Send + Sync>>,
    pair_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, (f32, f32)) + Send + Sync>>,
    vec2f_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, Vec<Vector2f>) + Send + Sync>>,
    vec_pair_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, Vec<(f32, f32)>) + Send + Sync>>,
    vec_f32_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, Vec<f32>) + Send + Sync>>,
    vec3f_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, Vector3f) + Send + Sync>>,
    vec4f_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, Vector4f) + Send + Sync>>,
    color4f_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, Color4f) + Send + Sync>>,
    rect_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, RectF) + Send + Sync>>,
    matrix_routes:
        HashMap<&'static str, Box<dyn Fn(&mut GEShaderFilterParamsStore, Matrix) + Send + Sync>>,
    image_routes: HashMap<
        &'static str,
        Box<dyn Fn(&mut GEShaderFilterParamsStore, Arc<dyn Image>) + Send + Sync>,
    >,
    mask_routes: HashMap<
        &'static str,
        Box<dyn Fn(&mut GEShaderFilterParamsStore, Arc<dyn GEShaderMask>) + Send + Sync>,
    >,
    point_array_routes: HashMap<
        &'static str,
        Box<dyn Fn(&mut GEShaderFilterParamsStore, [Point; POINT_NUM]) + Send + Sync>,
    >,
}

impl Default for ParamRouter {
    fn default() -> Self {
        Self {
            float_routes: HashMap::new(),
            int_routes: HashMap::new(),
            uint32_routes: HashMap::new(),
            bool_routes: HashMap::new(),
            pair_routes: HashMap::new(),
            vec2f_routes: HashMap::new(),
            vec_pair_routes: HashMap::new(),
            vec_f32_routes: HashMap::new(),
            vec3f_routes: HashMap::new(),
            vec4f_routes: HashMap::new(),
            color4f_routes: HashMap::new(),
            rect_routes: HashMap::new(),
            matrix_routes: HashMap::new(),
            image_routes: HashMap::new(),
            mask_routes: HashMap::new(),
            point_array_routes: HashMap::new(),
        }
    }
}

/// Stores all possible shader/filter/mask parameters.
#[derive(Clone)]
pub struct GEShaderFilterParamsStore {
    pub filter_type: FilterType,

    // Filter params
    pub kawase_params: Option<GEKawaseBlurShaderFilterParams>,
    pub mesa_params: Option<GEMESABlurShaderFilterParams>,
    pub ai_bar_params: Option<GEAIBarShaderFilterParams>,
    pub color_gradient_params: Option<GEColorGradientShaderFilterParams>,
    pub grey_params: Option<GEGreyShaderFilterParams>,
    pub linear_gradient_blur_params: Option<GELinearGradientBlurShaderFilterParams>,
    pub magnifier_params: Option<GEMagnifierShaderFilterParams>,
    pub water_ripple_params: Option<GEWaterRippleFilterParams>,

    // Mask params
    pub radial_gradient_mask_params: Option<GERadialGradientShaderMaskParams>,
    pub pixel_map_mask_params: Option<GEPixelMapMaskParams>,
    pub ripple_mask_params: Option<GERippleShaderMaskParams>,
    pub double_ripple_mask_params: Option<GEDoubleRippleShaderMaskParams>,
    pub wave_gradient_mask_params: Option<GEWaveGradientShaderMaskParams>,

    // Additional filter params
    pub displacement_distort_params: Option<GEDisplacementDistortFilterParams>,
    pub sound_wave_params: Option<GESoundWaveFilterParams>,
    pub edge_light_params: Option<GEEdgeLightShaderFilterParams>,
    pub bezier_warp_params: Option<GEBezierWarpShaderFilterParams>,
    pub dispersion_params: Option<GEDispersionShaderFilterParams>,
    pub content_light_params: Option<GEContentLightFilterParams>,
    pub direction_light_params: Option<GEDirectionLightShaderFilterParams>,
    pub mask_transition_params: Option<GEMaskTransitionShaderFilterParams>,

    // Shader params
    pub content_diagonal_params: Option<GEContentDiagonalFlowLightShaderParams>,
    pub wavy_ripple_light_params: Option<GEWavyRippleLightShaderParams>,
    pub aurora_noise_params: Option<GEAuroraNoiseShaderParams>,
    pub particle_circular_halo_params: Option<GEParticleCircularHaloShaderParams>,
    pub variable_radius_blur_params: Option<GEVariableRadiusBlurShaderFilterParams>,
    pub color_gradient_effect_params: Option<GEXColorGradientEffectParams>,
    pub light_cave_params: Option<GEXLightCaveShaderParams>,
    pub border_light_params: Option<GEBorderLightShaderParams>,
}

impl Default for GEShaderFilterParamsStore {
    fn default() -> Self {
        Self {
            filter_type: FilterType::None,
            kawase_params: None,
            mesa_params: None,
            ai_bar_params: None,
            color_gradient_params: None,
            grey_params: None,
            linear_gradient_blur_params: None,
            magnifier_params: None,
            water_ripple_params: None,
            radial_gradient_mask_params: None,
            pixel_map_mask_params: None,
            ripple_mask_params: None,
            double_ripple_mask_params: None,
            wave_gradient_mask_params: None,
            displacement_distort_params: None,
            sound_wave_params: None,
            edge_light_params: None,
            bezier_warp_params: None,
            dispersion_params: None,
            content_light_params: None,
            direction_light_params: None,
            mask_transition_params: None,
            content_diagonal_params: None,
            wavy_ripple_light_params: None,
            aurora_noise_params: None,
            particle_circular_halo_params: None,
            variable_radius_blur_params: None,
            color_gradient_effect_params: None,
            light_cave_params: None,
            border_light_params: None,
        }
    }
}

/// The internal implementation of visual effects.
/// Parses name -> filter type + param initialization, and routes SetParam calls.
pub struct GEVisualEffectImpl {
    filter_type: FilterType,
    params: GEShaderFilterParamsStore,
    cache_any_ptr: Option<Arc<Mutex<dyn Any + Send>>>,
}

impl GEVisualEffectImpl {
    /// Create a new impl from a name string. The name determines the filter type
    /// and pre-allocates the appropriate params.
    pub fn new(name: &str) -> Self {
        let filter_type = name_to_filter_type(name);
        let mut params = GEShaderFilterParamsStore::default();
        params.filter_type = filter_type;

        // Pre-allocate params based on filter type
        match filter_type {
            FilterType::KawaseBlur => {
                params.kawase_params = Some(GEKawaseBlurShaderFilterParams::default());
            }
            FilterType::MESABlur => {
                params.mesa_params = Some(GEMESABlurShaderFilterParams::default());
            }
            FilterType::Grey => {
                params.grey_params = Some(GEGreyShaderFilterParams::default());
            }
            FilterType::AIBar => {
                params.ai_bar_params = Some(GEAIBarShaderFilterParams::default());
            }
            FilterType::LinearGradientBlur => {
                params.linear_gradient_blur_params =
                    Some(GELinearGradientBlurShaderFilterParams::default());
            }
            FilterType::Magnifier => {
                params.magnifier_params = Some(GEMagnifierShaderFilterParams::default());
            }
            FilterType::WaterRipple => {
                params.water_ripple_params = Some(GEWaterRippleFilterParams::default());
            }
            FilterType::ColorGradient => {
                params.color_gradient_params = Some(GEColorGradientShaderFilterParams::default());
            }
            FilterType::DisplacementDistortFilter => {
                params.displacement_distort_params =
                    Some(GEDisplacementDistortFilterParams::default());
            }
            FilterType::SoundWave => {
                params.sound_wave_params = Some(GESoundWaveFilterParams::default());
            }
            FilterType::EdgeLight => {
                params.edge_light_params = Some(GEEdgeLightShaderFilterParams::default());
            }
            FilterType::BezierWarp => {
                params.bezier_warp_params = Some(GEBezierWarpShaderFilterParams::default());
            }
            FilterType::Dispersion => {
                params.dispersion_params = Some(GEDispersionShaderFilterParams::default());
            }
            FilterType::ContentLight => {
                params.content_light_params = Some(GEContentLightFilterParams::default());
            }
            FilterType::DirectionLight => {
                params.direction_light_params =
                    Some(GEDirectionLightShaderFilterParams::default());
            }
            FilterType::ContourDiagonalFlowLight => {
                params.content_diagonal_params =
                    Some(GEContentDiagonalFlowLightShaderParams::default());
            }
            FilterType::WavyRippleLight => {
                params.wavy_ripple_light_params =
                    Some(GEWavyRippleLightShaderParams::default());
            }
            FilterType::AuroraNoise => {
                params.aurora_noise_params = Some(GEAuroraNoiseShaderParams::default());
            }
            FilterType::ParticleCircularHalo => {
                params.particle_circular_halo_params =
                    Some(GEParticleCircularHaloShaderParams::default());
            }
            FilterType::RippleMask => {
                params.ripple_mask_params = Some(GERippleShaderMaskParams::default());
            }
            FilterType::DoubleRippleMask => {
                params.double_ripple_mask_params =
                    Some(GEDoubleRippleShaderMaskParams::default());
            }
            FilterType::RadialGradientMask => {
                params.radial_gradient_mask_params =
                    Some(GERadialGradientShaderMaskParams::default());
            }
            FilterType::PixelMapMask => {
                params.pixel_map_mask_params = Some(GEPixelMapMaskParams::default());
            }
            FilterType::WaveGradientMask => {
                params.wave_gradient_mask_params =
                    Some(GEWaveGradientShaderMaskParams::default());
            }
            FilterType::MaskTransition => {
                params.mask_transition_params =
                    Some(GEMaskTransitionShaderFilterParams::default());
            }
            FilterType::VariableRadiusBlur => {
                params.variable_radius_blur_params =
                    Some(GEVariableRadiusBlurShaderFilterParams::default());
            }
            FilterType::ColorGradientEffect => {
                params.color_gradient_effect_params =
                    Some(GEXColorGradientEffectParams::default());
            }
            FilterType::LightCave => {
                params.light_cave_params = Some(GEXLightCaveShaderParams::default());
            }
            FilterType::BorderLight => {
                params.border_light_params = Some(GEBorderLightShaderParams::default());
            }
            _ => {}
        }

        Self {
            filter_type,
            params,
            cache_any_ptr: None,
        }
    }

    // ============================================================
    // Getters for parameter access
    // ============================================================

    pub fn filter_type(&self) -> FilterType {
        self.filter_type
    }

    pub fn set_filter_type(&mut self, ft: FilterType) {
        self.filter_type = ft;
    }

    pub fn params(&self) -> &GEShaderFilterParamsStore {
        &self.params
    }

    pub fn params_mut(&mut self) -> &mut GEShaderFilterParamsStore {
        &mut self.params
    }

    pub fn set_cache(&mut self, cache: Arc<Mutex<dyn Any + Send>>) {
        self.cache_any_ptr = Some(cache);
    }

    pub fn get_cache(&self) -> Option<&Arc<Mutex<dyn Any + Send>>> {
        self.cache_any_ptr.as_ref()
    }

    pub fn get_cache_cloned(&self) -> Option<Arc<Mutex<dyn Any + Send>>> {
        self.cache_any_ptr.clone()
    }

    // ============================================================
    // SetParam overloads - route by tag and filter type
    // ============================================================

    pub fn set_param_i32(&mut self, tag: &str, param: i32) {
        match self.filter_type {
            FilterType::KawaseBlur => {
                if let Some(ref mut p) = self.params.kawase_params {
                    if tag == GE_FILTER_KAWASE_BLUR_RADIUS {
                        p.radius = param;
                    }
                }
            }
            FilterType::MESABlur => {
                if let Some(ref mut p) = self.params.mesa_params {
                    if tag == GE_FILTER_MESA_BLUR_RADIUS {
                        p.radius = param;
                    } else if tag == GE_FILTER_MESA_BLUR_STRETCH_TILE_MODE {
                        p.tile_mode = param;
                    }
                }
            }
            FilterType::LinearGradientBlur => {
                if let Some(ref mut p) = self.params.linear_gradient_blur_params {
                    if tag == GE_FILTER_LINEAR_GRADIENT_BLUR_DIRECTION {
                        p.direction = param;
                    }
                }
            }
            FilterType::Magnifier => {
                if let Some(ref mut p) = self.params.magnifier_params {
                    if tag == GE_FILTER_MAGNIFIER_ROTATE_DEGREE {
                        p.rotate_degree = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_i64(&mut self, _tag: &str, _param: i64) {}

    pub fn set_param_f32(&mut self, tag: &str, param: f32) {
        match self.filter_type {
            FilterType::MESABlur => self.set_mesa_blur_params(tag, param),
            FilterType::AIBar => self.set_ai_bar_params(tag, param),
            FilterType::Grey => self.set_grey_params(tag, param),
            FilterType::LinearGradientBlur => self.set_linear_gradient_blur_params(tag, param),
            FilterType::Magnifier => self.set_magnifier_params_f32(tag, param),
            FilterType::WaterRipple => self.set_water_ripple_params(tag, param),
            FilterType::RippleMask => self.set_ripple_mask_params_f32(tag, param),
            FilterType::DoubleRippleMask => self.set_double_ripple_mask_params_f32(tag, param),
            FilterType::RadialGradientMask => self.set_radial_gradient_mask_params_f32(tag, param),
            FilterType::WaveGradientMask => self.set_wave_gradient_mask_params_f32(tag, param),
            FilterType::SoundWave => self.set_sound_wave_params_f32(tag, param),
            FilterType::EdgeLight => self.set_edge_light_params_f32(tag, param),
            FilterType::Dispersion => self.set_dispersion_params_f32(tag, param),
            FilterType::ContentLight => self.set_content_light_params_f32(tag, param),
            FilterType::DirectionLight => self.set_direction_light_params_f32(tag, param),
            FilterType::ContourDiagonalFlowLight => {
                self.set_content_diagonal_flow_params_f32(tag, param);
            }
            FilterType::WavyRippleLight => self.set_wavy_ripple_light_params_f32(tag, param),
            FilterType::AuroraNoise => self.set_aurora_noise_params_f32(tag, param),
            FilterType::ParticleCircularHalo => {
                self.set_particle_circular_halo_params_f32(tag, param);
            }
            FilterType::MaskTransition => self.set_mask_transition_params_f32(tag, param),
            FilterType::VariableRadiusBlur => self.set_variable_radius_blur_params_f32(tag, param),
            FilterType::ColorGradientEffect => {
                self.set_color_gradient_effect_params_f32(tag, param);
            }
            FilterType::LightCave => self.set_light_cave_params_f32(tag, param),
            FilterType::BorderLight => self.set_border_light_params_f32(tag, param),
            _ => {}
        }
    }

    pub fn set_param_f64(&mut self, _tag: &str, _param: f64) {}

    pub fn set_param_str(&mut self, _tag: &str, _param: &str) {}

    pub fn set_param_bool(&mut self, tag: &str, param: bool) {
        match self.filter_type {
            FilterType::LinearGradientBlur => {
                if let Some(ref mut p) = self.params.linear_gradient_blur_params {
                    if tag == GE_FILTER_LINEAR_GRADIENT_BLUR_IS_OFF_SCREEN {
                        p.is_offscreen_canvas = param;
                    } else if tag == GE_FILTER_LINEAR_GRADIENT_BLUR_IS_RADIUS_GRADIENT {
                        p.is_radius_gradient = param;
                    }
                }
            }
            FilterType::EdgeLight => {
                if let Some(ref mut p) = self.params.edge_light_params {
                    if tag == GE_FILTER_EDGE_LIGHT_USE_RAW_COLOR {
                        p.use_raw_color = param;
                    } else if tag == GE_FILTER_EDGE_LIGHT_BLOOM {
                        p.bloom = param;
                    }
                }
            }
            FilterType::MaskTransition => {
                if let Some(ref mut p) = self.params.mask_transition_params {
                    if tag == GE_FILTER_MASK_TRANSITION_INVERSE {
                        p.inverse = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_u32(&mut self, tag: &str, param: u32) {
        match self.filter_type {
            FilterType::Magnifier => self.set_magnifier_params_u32(tag, param),
            FilterType::WaterRipple => {
                if let Some(ref mut p) = self.params.water_ripple_params {
                    if tag == GE_FILTER_WATER_RIPPLE_RIPPLE_MODE {
                        p.ripple_mode = param;
                    } else if tag == GE_FILTER_WATER_RIPPLE_WAVE_NUM {
                        p.wave_count = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_matrix(&mut self, tag: &str, param: Matrix) {
        match self.filter_type {
            FilterType::LinearGradientBlur => {
                if let Some(ref mut p) = self.params.linear_gradient_blur_params {
                    if tag == GE_FILTER_LINEAR_GRADIENT_BLUR_CANVAS_MAT {
                        p.mat = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_pair(&mut self, tag: &str, param: (f32, f32)) {
        match self.filter_type {
            FilterType::RippleMask => {
                if let Some(ref mut p) = self.params.ripple_mask_params {
                    if tag == GE_MASK_RIPPLE_CENTER {
                        p.center = param;
                    }
                }
            }
            FilterType::DoubleRippleMask => {
                if let Some(ref mut p) = self.params.double_ripple_mask_params {
                    if tag == GE_MASK_DOUBLE_RIPPLE_CENTER1 {
                        p.center1 = param;
                    } else if tag == GE_MASK_DOUBLE_RIPPLE_CENTER2 {
                        p.center2 = param;
                    }
                }
            }
            FilterType::DisplacementDistortFilter => {
                if let Some(ref mut p) = self.params.displacement_distort_params {
                    if tag == GE_FILTER_DISPLACEMENT_DISTORT_FACTOR {
                        p.factor = param;
                    }
                }
            }
            FilterType::RadialGradientMask => {
                if let Some(ref mut p) = self.params.radial_gradient_mask_params {
                    if tag == GE_MASK_RADIAL_GRADIENT_CENTER {
                        p.center = param;
                    }
                }
            }
            FilterType::WavyRippleLight => {
                if let Some(ref mut p) = self.params.wavy_ripple_light_params {
                    if tag == GE_SHADER_WAVY_RIPPLE_LIGHT_CENTER {
                        p.center = param;
                    }
                }
            }
            FilterType::WaveGradientMask => {
                if let Some(ref mut p) = self.params.wave_gradient_mask_params {
                    if tag == GE_MASK_WAVE_GRADIENT_CENTER {
                        p.center = param;
                    }
                }
            }
            FilterType::ParticleCircularHalo => {
                if let Some(ref mut p) = self.params.particle_circular_halo_params {
                    if tag == GE_SHADER_PARTICLE_CIRCULAR_HALO_CENTER {
                        p.center.0 = param.0.clamp(0.0, 1.0);
                        p.center.1 = param.1.clamp(0.0, 1.0);
                    }
                }
            }
            FilterType::Dispersion => {
                if let Some(ref mut p) = self.params.dispersion_params {
                    if tag == GE_FILTER_DISPERSION_RED_OFFSET {
                        p.red_offset = param;
                    } else if tag == GE_FILTER_DISPERSION_GREEN_OFFSET {
                        p.green_offset = param;
                    } else if tag == GE_FILTER_DISPERSION_BLUE_OFFSET {
                        p.blue_offset = param;
                    }
                }
            }
            FilterType::BezierWarp => self.set_bezier_warp_params(tag, param),
            FilterType::ColorGradientEffect => {
                self.set_color_gradient_effect_params_pair(tag, param);
            }
            FilterType::LightCave => self.set_light_cave_params_pair(tag, param),
            _ => {}
        }
    }

    pub fn set_param_vec_pair(&mut self, tag: &str, param: Vec<(f32, f32)>) {
        match self.filter_type {
            FilterType::LinearGradientBlur => {
                if let Some(ref mut p) = self.params.linear_gradient_blur_params {
                    if tag == GE_FILTER_LINEAR_GRADIENT_BLUR_FRACTION_STOPS {
                        p.fraction_stops = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_vec2f(&mut self, tag: &str, param: Vec<Vector2f>) {
        match self.filter_type {
            FilterType::ContourDiagonalFlowLight => {
                if let Some(ref mut p) = self.params.content_diagonal_params {
                    if tag == GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_CONTOUR {
                        p.contour = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_point_array(&mut self, tag: &str, param: [Point; POINT_NUM]) {
        match self.filter_type {
            FilterType::BezierWarp => {
                if let Some(ref mut p) = self.params.bezier_warp_params {
                    if tag == GE_FILTER_BEZIER_WARP_DESTINATION_PATCH {
                        p.destination_patch = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_vec_f32(&mut self, tag: &str, param: Vec<f32>) {
        match self.filter_type {
            FilterType::ColorGradient => {
                if let Some(ref mut p) = self.params.color_gradient_params {
                    if tag == GE_FILTER_COLOR_GRADIENT_COLOR {
                        p.colors = param;
                    } else if tag == GE_FILTER_COLOR_GRADIENT_POSITION {
                        p.positions = param;
                    } else if tag == GE_FILTER_COLOR_GRADIENT_STRENGTH {
                        p.strengths = param;
                    }
                }
            }
            FilterType::RadialGradientMask => {
                if let Some(ref mut p) = self.params.radial_gradient_mask_params {
                    if tag == GE_MASK_RADIAL_GRADIENT_COLORS {
                        p.colors = param;
                    } else if tag == GE_MASK_RADIAL_GRADIENT_POSITIONS {
                        p.positions = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_vec3f(&mut self, tag: &str, param: Vector3f) {
        match self.filter_type {
            FilterType::ContentLight => {
                if let Some(ref mut p) = self.params.content_light_params {
                    if tag == GE_FILTER_CONTENT_LIGHT_POSITION {
                        p.position = param;
                    } else if tag == GE_FILTER_CONTENT_LIGHT_ROTATION_ANGLE {
                        p.rotation_angle = param;
                    }
                }
            }
            FilterType::DirectionLight => {
                if let Some(ref mut p) = self.params.direction_light_params {
                    if tag == GE_FILTER_DIRECTION_LIGHT_DIRECTION {
                        p.light_direction = param;
                    }
                }
            }
            FilterType::BorderLight => {
                if let Some(ref mut p) = self.params.border_light_params {
                    if tag == GE_SHADER_BORDER_LIGHT_POSITION {
                        p.position = param;
                    } else if tag == GE_SHADER_BORDER_LIGHT_ROTATION_ANGLE {
                        p.rotation_angle = param;
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_vec4f(&mut self, tag: &str, param: Vector4f) {
        match self.filter_type {
            FilterType::ContentLight => {
                if let Some(ref mut p) = self.params.content_light_params {
                    if tag == GE_FILTER_CONTENT_LIGHT_COLOR {
                        p.color = param;
                    }
                }
            }
            FilterType::ContourDiagonalFlowLight => {
                if let Some(ref mut p) = self.params.content_diagonal_params {
                    if tag == GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE1_COLOR {
                        p.line1_color = param;
                    } else if tag == GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE2_COLOR {
                        p.line2_color = param;
                    }
                }
            }
            FilterType::PixelMapMask => {
                if let Some(ref mut p) = self.params.pixel_map_mask_params {
                    if tag == GE_MASK_PIXEL_MAP_FILL_COLOR {
                        p.fill_color = param;
                    } else if tag == GE_MASK_PIXEL_MAP_SRC {
                        p.src = RectF::new(param.x, param.y, param.z, param.w);
                    } else if tag == GE_MASK_PIXEL_MAP_DST {
                        p.dst = RectF::new(param.x, param.y, param.z, param.w);
                    }
                }
            }
            FilterType::DirectionLight => {
                if let Some(ref mut p) = self.params.direction_light_params {
                    if tag == GE_FILTER_DIRECTION_LIGHT_COLOR {
                        p.light_color = param;
                    }
                }
            }
            FilterType::EdgeLight => {
                if let Some(ref mut p) = self.params.edge_light_params {
                    if tag == GE_FILTER_EDGE_LIGHT_COLOR {
                        p.color = param;
                    }
                }
            }
            FilterType::ColorGradientEffect => {
                self.set_color_gradient_effect_params_vec4f(tag, param);
            }
            FilterType::SoundWave => {
                let color = Color4f::new(param.x, param.y, param.z, param.w);
                self.set_sound_wave_params_color4f(tag, color);
            }
            FilterType::BorderLight => {
                if let Some(ref mut p) = self.params.border_light_params {
                    if tag == GE_SHADER_BORDER_LIGHT_COLOR {
                        p.color = param;
                    }
                }
            }
            FilterType::LightCave => self.set_light_cave_params_vec4f(tag, param),
            _ => {}
        }
    }

    pub fn set_param_color4f(&mut self, tag: &str, param: Color4f) {
        match self.filter_type {
            FilterType::SoundWave => self.set_sound_wave_params_color4f(tag, param),
            _ => {}
        }
    }

    pub fn set_param_image(&mut self, tag: &str, param: Arc<dyn Image>) {
        match self.filter_type {
            FilterType::PixelMapMask => {
                if let Some(ref mut p) = self.params.pixel_map_mask_params {
                    if tag == GE_MASK_PIXEL_MAP_PIXEL_MAP {
                        p.image = Some(param);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_mask(&mut self, tag: &str, param: Arc<dyn GEShaderMask>) {
        match self.filter_type {
            FilterType::DisplacementDistortFilter => {
                if let Some(ref mut p) = self.params.displacement_distort_params {
                    if tag == GE_FILTER_DISPLACEMENT_DISTORT_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            FilterType::ColorGradient => {
                if let Some(ref mut p) = self.params.color_gradient_params {
                    if tag == GE_FILTER_COLOR_GRADIENT_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            FilterType::EdgeLight => {
                if let Some(ref mut p) = self.params.edge_light_params {
                    if tag == GE_FILTER_EDGE_LIGHT_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            FilterType::Dispersion => {
                if let Some(ref mut p) = self.params.dispersion_params {
                    if tag == GE_FILTER_DISPERSION_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            FilterType::DirectionLight => {
                if let Some(ref mut p) = self.params.direction_light_params {
                    if tag == GE_FILTER_DIRECTION_LIGHT_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            FilterType::MaskTransition => {
                if let Some(ref mut p) = self.params.mask_transition_params {
                    if tag == GE_FILTER_MASK_TRANSITION_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            FilterType::VariableRadiusBlur => {
                if let Some(ref mut p) = self.params.variable_radius_blur_params {
                    if tag == GE_FILTER_VARIABLE_RADIUS_BLUR_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            FilterType::ColorGradientEffect => {
                if let Some(ref mut p) = self.params.color_gradient_effect_params {
                    if tag == GEX_SHADER_COLOR_GRADIENT_EFFECT_MASK {
                        p.mask = Some(param);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn set_param_rect(&mut self, tag: &str, param: RectF) {
        match self.filter_type {
            FilterType::PixelMapMask => {
                if let Some(ref mut p) = self.params.pixel_map_mask_params {
                    if tag == GE_MASK_PIXEL_MAP_SRC {
                        p.src = param;
                    } else if tag == GE_MASK_PIXEL_MAP_DST {
                        p.dst = param;
                    }
                }
            }
            _ => {}
        }
    }

    // ============================================================
    // Private parameter setters for each filter type
    // ============================================================

    fn set_mesa_blur_params(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.mesa_params {
            match tag {
                GE_FILTER_MESA_BLUR_GREY_COEF_1 => p.grey_coef1 = val,
                GE_FILTER_MESA_BLUR_GREY_COEF_2 => p.grey_coef2 = val,
                GE_FILTER_MESA_BLUR_STRETCH_OFFSET_X => p.offset_x = val,
                GE_FILTER_MESA_BLUR_STRETCH_OFFSET_Y => p.offset_y = val,
                GE_FILTER_MESA_BLUR_STRETCH_OFFSET_Z => p.offset_z = val,
                GE_FILTER_MESA_BLUR_STRETCH_OFFSET_W => p.offset_w = val,
                GE_FILTER_MESA_BLUR_STRETCH_WIDTH => p.width = val,
                GE_FILTER_MESA_BLUR_STRETCH_HEIGHT => p.height = val,
                _ => {}
            }
        }
    }

    fn set_ai_bar_params(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.ai_bar_params {
            match tag {
                GE_FILTER_AI_BAR_LOW => p.ai_bar_low = val,
                GE_FILTER_AI_BAR_HIGH => p.ai_bar_high = val,
                GE_FILTER_AI_BAR_THRESHOLD => p.ai_bar_threshold = val,
                GE_FILTER_AI_BAR_OPACITY => p.ai_bar_opacity = val,
                GE_FILTER_AI_BAR_SATURATION => p.ai_bar_saturation = val,
                _ => {}
            }
        }
    }

    fn set_grey_params(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.grey_params {
            match tag {
                GE_FILTER_GREY_COEF_1 => p.grey_coef1 = val,
                GE_FILTER_GREY_COEF_2 => p.grey_coef2 = val,
                _ => {}
            }
        }
    }

    fn set_linear_gradient_blur_params(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.linear_gradient_blur_params {
            match tag {
                GE_FILTER_LINEAR_GRADIENT_BLUR_RADIUS => p.blur_radius = val,
                GE_FILTER_LINEAR_GRADIENT_BLUR_GEO_WIDTH => p.geo_width = val,
                GE_FILTER_LINEAR_GRADIENT_BLUR_GEO_HEIGHT => p.geo_height = val,
                GE_FILTER_LINEAR_GRADIENT_BLUR_TRAN_X => p.tran_x = val,
                GE_FILTER_LINEAR_GRADIENT_BLUR_TRAN_Y => p.tran_y = val,
                _ => {}
            }
        }
    }

    fn set_magnifier_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.magnifier_params {
            match tag {
                GE_FILTER_MAGNIFIER_FACTOR => p.factor = val,
                GE_FILTER_MAGNIFIER_WIDTH => p.width = val,
                GE_FILTER_MAGNIFIER_HEIGHT => p.height = val,
                GE_FILTER_MAGNIFIER_CORNER_RADIUS => p.corner_radius = val,
                GE_FILTER_MAGNIFIER_BORDER_WIDTH => p.border_width = val,
                GE_FILTER_MAGNIFIER_SHADOW_OFFSET_X => p.shadow_offset_x = val,
                GE_FILTER_MAGNIFIER_SHADOW_OFFSET_Y => p.shadow_offset_y = val,
                GE_FILTER_MAGNIFIER_SHADOW_SIZE => p.shadow_size = val,
                GE_FILTER_MAGNIFIER_SHADOW_STRENGTH => p.shadow_strength = val,
                _ => {}
            }
        }
    }

    fn set_magnifier_params_u32(&mut self, tag: &str, val: u32) {
        if let Some(ref mut p) = self.params.magnifier_params {
            match tag {
                GE_FILTER_MAGNIFIER_GRADIENT_MASK_COLOR_1 => p.gradient_mask_color1 = val,
                GE_FILTER_MAGNIFIER_GRADIENT_MASK_COLOR_2 => p.gradient_mask_color2 = val,
                GE_FILTER_MAGNIFIER_OUTER_CONTOUR_COLOR_1 => p.outer_contour_color1 = val,
                GE_FILTER_MAGNIFIER_OUTER_CONTOUR_COLOR_2 => p.outer_contour_color2 = val,
                _ => {}
            }
        }
    }

    fn set_water_ripple_params(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.water_ripple_params {
            match tag {
                GE_FILTER_WATER_RIPPLE_PROGRESS => p.progress = val,
                GE_FILTER_WATER_RIPPLE_RIPPLE_CENTER_X => p.ripple_center_x = val,
                GE_FILTER_WATER_RIPPLE_RIPPLE_CENTER_Y => p.ripple_center_y = val,
                _ => {}
            }
        }
    }

    fn set_ripple_mask_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.ripple_mask_params {
            match tag {
                GE_MASK_RIPPLE_RADIUS => p.radius = val,
                GE_MASK_RIPPLE_WIDTH => p.width = val,
                GE_MASK_RIPPLE_WIDTH_CENTER_OFFSET => p.width_center_offset = val,
                _ => {}
            }
        }
    }

    fn set_double_ripple_mask_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.double_ripple_mask_params {
            match tag {
                GE_MASK_DOUBLE_RIPPLE_RADIUS => p.radius = val,
                GE_MASK_DOUBLE_RIPPLE_WIDTH => p.width = val,
                GE_MASK_DOUBLE_RIPPLE_TURBULENCE => p.turbulence = val,
                GE_MASK_DOUBLE_RIPPLE_HALOTHICKNESS => p.halo_thickness = val,
                _ => {}
            }
        }
    }

    fn set_radial_gradient_mask_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.radial_gradient_mask_params {
            match tag {
                GE_MASK_RADIAL_GRADIENT_RADIUSX => p.radius_x = val,
                GE_MASK_RADIAL_GRADIENT_RADIUSY => p.radius_y = val,
                _ => {}
            }
        }
    }

    fn set_wave_gradient_mask_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.wave_gradient_mask_params {
            match tag {
                GE_MASK_WAVE_GRADIENT_WIDTH => p.width = val,
                GE_MASK_WAVE_GRADIENT_PROPAGATION_RADIUS => p.propagation_radius = val,
                GE_MASK_WAVE_GRADIENT_BLUR_RADIUS => p.blur_radius = val,
                GE_MASK_WAVE_GRADIENT_TURBULENCE_STRENGTH => p.turbulence_strength = val,
                _ => {}
            }
        }
    }

    fn set_sound_wave_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.sound_wave_params {
            match tag {
                GE_FILTER_SOUND_WAVE_COLORPROGRESS => p.color_progress = val,
                GE_FILTER_SOUND_WAVE_SOUNDINTENSITY => p.sound_intensity = val,
                GE_FILTER_SOUND_WAVE_SHOCKWAVEALPHA_A => p.shock_wave_alpha_a = val,
                GE_FILTER_SOUND_WAVE_SHOCKWAVEALPHA_B => p.shock_wave_alpha_b = val,
                GE_FILTER_SOUND_WAVE_SHOCKWAVEPROGRESS_A => p.shock_wave_progress_a = val,
                GE_FILTER_SOUND_WAVE_SHOCKWAVEPROGRESS_B => p.shock_wave_progress_b = val,
                GE_FILTER_SOUND_WAVE_TOTAL_ALPHA => p.shock_wave_total_alpha = val,
                _ => {}
            }
        }
    }

    fn set_sound_wave_params_color4f(&mut self, tag: &str, val: Color4f) {
        if let Some(ref mut p) = self.params.sound_wave_params {
            match tag {
                GE_FILTER_SOUND_WAVE_COLOR_A => p.color_a = val,
                GE_FILTER_SOUND_WAVE_COLOR_B => p.color_b = val,
                GE_FILTER_SOUND_WAVE_COLOR_C => p.color_c = val,
                _ => {}
            }
        }
    }

    fn set_edge_light_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.edge_light_params {
            if tag == GE_FILTER_EDGE_LIGHT_ALPHA {
                p.alpha = val;
            }
        }
    }

    fn set_dispersion_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.dispersion_params {
            if tag == GE_FILTER_DISPERSION_OPACITY {
                p.opacity = val;
            }
        }
    }

    fn set_content_light_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.content_light_params {
            if tag == GE_FILTER_CONTENT_LIGHT_INTENSITY {
                p.intensity = val;
            }
        }
    }

    fn set_direction_light_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.direction_light_params {
            match tag {
                GE_FILTER_DIRECTION_LIGHT_INTENSITY => p.light_intensity = val,
                GE_FILTER_DIRECTION_LIGHT_FACTOR => p.mask_factor = val,
                _ => {}
            }
        }
    }

    fn set_content_diagonal_flow_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.content_diagonal_params {
            match tag {
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE1_START => p.line1_start = val,
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE1_LENGTH => p.line1_length = val,
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE2_START => p.line2_start = val,
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE2_LENGTH => p.line2_length = val,
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_THICKNESS => p.thickness = val,
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_RADIUS => p.radius = val,
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_WEIGHT1 => p.weight1 = val,
                GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_WEIGHT2 => p.weight2 = val,
                _ => {}
            }
        }
    }

    fn set_wavy_ripple_light_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.wavy_ripple_light_params {
            match tag {
                GE_SHADER_WAVY_RIPPLE_LIGHT_RIADIUS => p.radius = val,
                GE_SHADER_WAVY_RIPPLE_LIGHT_THICKNESS => p.thickness = val,
                _ => {}
            }
        }
    }

    fn set_aurora_noise_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.aurora_noise_params {
            if tag == GE_SHADER_AURORA_NOISE_VALUE {
                p.noise = val;
            }
        }
    }

    fn set_particle_circular_halo_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.particle_circular_halo_params {
            match tag {
                GE_SHADER_PARTICLE_CIRCULAR_HALO_RADIUS => {
                    p.radius = val.clamp(0.001, 10.0);
                }
                GE_SHADER_PARTICLE_CIRCULAR_HALO_NOISE => {
                    p.noise = val.max(0.0);
                }
                _ => {}
            }
        }
    }

    fn set_mask_transition_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.mask_transition_params {
            if tag == GE_FILTER_MASK_TRANSITION_FACTOR {
                p.factor = val;
            }
        }
    }

    fn set_variable_radius_blur_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.variable_radius_blur_params {
            if tag == GE_FILTER_VARIABLE_RADIUS_BLUR_RADIUS {
                p.blur_radius = val;
            }
        }
    }

    fn set_bezier_warp_params(&mut self, tag: &str, val: (f32, f32)) {
        if let Some(ref mut p) = self.params.bezier_warp_params {
            let ctrl_points = [
                GE_FILTER_BEZIER_WARP_CONTROL_POINT0,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT1,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT2,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT3,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT4,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT5,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT6,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT7,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT8,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT9,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT10,
                GE_FILTER_BEZIER_WARP_CONTROL_POINT11,
            ];
            for (i, &cp_name) in ctrl_points.iter().enumerate() {
                if tag == cp_name {
                    p.destination_patch[i].set(val.0, val.1);
                    return;
                }
            }
        }
    }

    fn set_color_gradient_effect_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.color_gradient_effect_params {
            match tag {
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR_NUMBER => p.color_num = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH0 => p.strengths[0] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH1 => p.strengths[1] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH2 => p.strengths[2] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH3 => p.strengths[3] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH4 => p.strengths[4] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH5 => p.strengths[5] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH6 => p.strengths[6] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH7 => p.strengths[7] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH8 => p.strengths[8] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH9 => p.strengths[9] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH10 => p.strengths[10] = val,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH11 => p.strengths[11] = val,
                _ => {}
            }
        }
    }

    fn set_color_gradient_effect_params_vec4f(&mut self, tag: &str, val: Vector4f) {
        if let Some(ref mut p) = self.params.color_gradient_effect_params {
            let color = Color4f::new(val.x, val.y, val.z, val.w);
            match tag {
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR0 => p.colors[0] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR1 => p.colors[1] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR2 => p.colors[2] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR3 => p.colors[3] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR4 => p.colors[4] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR5 => p.colors[5] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR6 => p.colors[6] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR7 => p.colors[7] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR8 => p.colors[8] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR9 => p.colors[9] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR10 => p.colors[10] = color,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR11 => p.colors[11] = color,
                _ => {}
            }
        }
    }

    fn set_color_gradient_effect_params_pair(&mut self, tag: &str, val: (f32, f32)) {
        if let Some(ref mut p) = self.params.color_gradient_effect_params {
            let pt = Point::new(val.0, val.1);
            match tag {
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS0 => p.positions[0] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS1 => p.positions[1] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS2 => p.positions[2] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS3 => p.positions[3] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS4 => p.positions[4] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS5 => p.positions[5] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS6 => p.positions[6] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS7 => p.positions[7] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS8 => p.positions[8] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS9 => p.positions[9] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS10 => p.positions[10] = pt,
                GEX_SHADER_COLOR_GRADIENT_EFFECT_POS11 => p.positions[11] = pt,
                _ => {}
            }
        }
    }

    fn set_light_cave_params_vec4f(&mut self, tag: &str, val: Vector4f) {
        if let Some(ref mut p) = self.params.light_cave_params {
            match tag {
                GEX_SHADER_LIGHT_CAVE_COLORA => p.color_a = val,
                GEX_SHADER_LIGHT_CAVE_COLORB => p.color_b = val,
                GEX_SHADER_LIGHT_CAVE_COLORC => p.color_c = val,
                _ => {}
            }
        }
    }

    fn set_light_cave_params_pair(&mut self, tag: &str, val: (f32, f32)) {
        if let Some(ref mut p) = self.params.light_cave_params {
            match tag {
                GEX_SHADER_LIGHT_CAVE_POSITION => p.position = Vector2f::new(val.0, val.1),
                GEX_SHADER_LIGHT_CAVE_RADIUSXY => p.radius_xy = Vector2f::new(val.0, val.1),
                _ => {}
            }
        }
    }

    fn set_light_cave_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.light_cave_params {
            if tag == GEX_SHADER_LIGHT_CAVE_PROGRESS {
                p.progress = val;
            }
        }
    }

    fn set_border_light_params_f32(&mut self, tag: &str, val: f32) {
        if let Some(ref mut p) = self.params.border_light_params {
            match tag {
                GE_SHADER_BORDER_LIGHT_INTENSITY => p.intensity = val,
                GE_SHADER_BORDER_LIGHT_WIDTH => p.width = val,
                GE_SHADER_BORDER_LIGHT_CORNER_RADIUS => p.corner_radius = val,
                _ => {}
            }
        }
    }
}

/// Maps a visual effect name string to its FilterType.
/// Mirrors the C++ g_initialMap in GEVisualEffectImpl.
pub fn name_to_filter_type(name: &str) -> FilterType {
    match name {
        GE_FILTER_KAWASE_BLUR => FilterType::KawaseBlur,
        GE_FILTER_MESA_BLUR => FilterType::MESABlur,
        GE_FILTER_GREY => FilterType::Grey,
        GE_FILTER_AI_BAR => FilterType::AIBar,
        GE_FILTER_LINEAR_GRADIENT_BLUR => FilterType::LinearGradientBlur,
        GE_FILTER_MAGNIFIER => FilterType::Magnifier,
        GE_FILTER_WATER_RIPPLE => FilterType::WaterRipple,
        GE_FILTER_COLOR_GRADIENT => FilterType::ColorGradient,
        GE_FILTER_DISPLACEMENT_DISTORT => FilterType::DisplacementDistortFilter,
        GE_FILTER_SOUND_WAVE => FilterType::SoundWave,
        GE_FILTER_EDGE_LIGHT => FilterType::EdgeLight,
        GE_FILTER_BEZIER_WARP => FilterType::BezierWarp,
        GE_FILTER_DISPERSION => FilterType::Dispersion,
        GE_FILTER_CONTENT_LIGHT => FilterType::ContentLight,
        GE_FILTER_DIRECTION_LIGHT => FilterType::DirectionLight,
        GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT => FilterType::ContourDiagonalFlowLight,
        GE_SHADER_WAVY_RIPPLE_LIGHT => FilterType::WavyRippleLight,
        GE_SHADER_AURORA_NOISE => FilterType::AuroraNoise,
        GE_MASK_RIPPLE => FilterType::RippleMask,
        GE_MASK_DOUBLE_RIPPLE => FilterType::DoubleRippleMask,
        GE_MASK_RADIAL_GRADIENT => FilterType::RadialGradientMask,
        GE_MASK_PIXEL_MAP => FilterType::PixelMapMask,
        GE_MASK_WAVE_GRADIENT => FilterType::WaveGradientMask,
        GE_SHADER_PARTICLE_CIRCULAR_HALO => FilterType::ParticleCircularHalo,
        GE_FILTER_MASK_TRANSITION => FilterType::MaskTransition,
        GE_FILTER_VARIABLE_RADIUS_BLUR => FilterType::VariableRadiusBlur,
        GEX_SHADER_COLOR_GRADIENT_EFFECT => FilterType::ColorGradientEffect,
        GEX_SHADER_LIGHT_CAVE => FilterType::LightCave,
        GE_SHADER_BORDER_LIGHT => FilterType::BorderLight,
        _ => FilterType::None,
    }
}
