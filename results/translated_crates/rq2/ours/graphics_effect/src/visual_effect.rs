pub use crate::*;

// Implements GEVisualEffect and GEVisualEffectImpl: construction via name lookup, tag-based parameter setting dispatch, and shader mask generation.

use std::cell::Cell;
use std::sync::Arc;
use crate::params::{CanvasInfo, ParamValue, Matrix, PixelMap};
use crate::log;


// unit_id: unit.rust.visual.effect.filter_type
// description: 定义所有支持的视觉特效/着色器/遮罩种类。该枚举是全局共享的类型判别器，用于构造、参数分发和遮罩生成。
// BEGIN GENERATED BODY unit.rust.visual.effect.filter_type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilterType {
    None,
    KawaseBlur,
    MesaBlur,
    Grey,
    AIBar,
    WaterRipple,
    LinearGradientBlur,
    Magnifier,
    ColorGradient,
    DisplacementDistort,
    DotMatrix,
    FlowLightSweep,
    ComplexShader,
    SoundWave,
    EdgeLight,
    BezierWarp,
    Dispersion,
    DirectionLight,
    ContentLight,
    ContourDiagonalFlowLight,
    WavyRippleLight,
    AuroraNoise,
    ParticleCircularHalo,
    ColorGradientEffect,
    LightCave,
    BorderLight,
    RadialGradientMask,
    RippleMask,
    DoubleRippleMask,
    PixelMapMask,
    LinearGradientMask,
    WaveGradientMask,
    MaskTransition,
    VariableRadiusBlur,
}
// END GENERATED BODY unit.rust.visual.effect.filter_type

// unit_id: unit.rust.visual.effect.drawing_paint_type
// description: 枚举绘制类型，区分笔刷与钢笔。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawingPaintType {
    Brush,
    Pen,
    None,
}

// unit_id: unit.rust.visual.effect.name_lookup
// description: 根据大小写敏感的名称字符串（如 "KAWASE_BLUR"）返回对应的 FilterType 枚举值。该查找基于编译期静态映射表；未识别的名称返回 FilterType::None。
// BEGIN GENERATED BODY unit.rust.visual.effect.name_lookup
pub fn lookup_filter_type(name: &str) -> FilterType {
    static MAP: std::sync::OnceLock<std::collections::HashMap<&'static str, FilterType>> = std::sync::OnceLock::new();
    let map = MAP.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        m.insert("KAWASE_BLUR", FilterType::KawaseBlur);
        m.insert("MESA_BLUR", FilterType::MesaBlur);
        m.insert("GREY", FilterType::Grey);
        m.insert("AIBAR", FilterType::AIBar);
        m.insert("WATER_RIPPLE", FilterType::WaterRipple);
        m.insert("LINEAR_GRADIENT_BLUR", FilterType::LinearGradientBlur);
        m.insert("MAGNIFIER", FilterType::Magnifier);
        m.insert("ColorGradient", FilterType::ColorGradient);
        m.insert("DispDistort", FilterType::DisplacementDistort);
        m.insert("DotMatrix", FilterType::DotMatrix);
        m.insert("FlowLightSweep", FilterType::FlowLightSweep);
        m.insert("ComplexShader", FilterType::ComplexShader);
        m.insert("SoundWave", FilterType::SoundWave);
        m.insert("EdgeLight", FilterType::EdgeLight);
        m.insert("BezierWarp", FilterType::BezierWarp);
        m.insert("Dispersion", FilterType::Dispersion);
        m.insert("ContentLight", FilterType::ContentLight);
        m.insert("DirectionLight", FilterType::DirectionLight);
        m.insert("ContourDiagonalFlowLight", FilterType::ContourDiagonalFlowLight);
        m.insert("WavyRippleLight", FilterType::WavyRippleLight);
        m.insert("AuroraNoise", FilterType::AuroraNoise);
        m.insert("ParticleCircularHalo", FilterType::ParticleCircularHalo);
        m.insert("MaskTransition", FilterType::MaskTransition);
        m.insert("VariableRadiusBlur", FilterType::VariableRadiusBlur);
        m.insert("ColorGradientEffect", FilterType::ColorGradientEffect);
        m.insert("LightCave", FilterType::LightCave);
        m.insert("BorderLight", FilterType::BorderLight);
        m.insert("RippleMask", FilterType::RippleMask);
        m.insert("DoubleRippleMask", FilterType::DoubleRippleMask);
        m.insert("RadialGradientMask", FilterType::RadialGradientMask);
        m.insert("PixelMapMask", FilterType::PixelMapMask);
        m.insert("WaveGradientMask", FilterType::WaveGradientMask);
        m
    });
    map.get(name).cloned().unwrap_or(FilterType::None)
}
// END GENERATED BODY unit.rust.visual.effect.name_lookup

// unit_id: unit.rust.visual.effect.visual_effect_impl_struct
// description: 内部实现结构体，持有效果种类和参数映射。使用 RefCell 提供内部可变性以支持后续参数设置。
// BEGIN GENERATED BODY unit.rust.visual.effect.visual_effect_impl_struct
pub struct GEVisualEffectImpl {
    pub filter_type: FilterType,
    pub params_map: std::cell::RefCell<std::collections::HashMap<String, Box<dyn std::any::Any>>>,
    cache: std::cell::RefCell<Option<std::sync::Arc<dyn std::any::Any>>>,
}
// END GENERATED BODY unit.rust.visual.effect.visual_effect_impl_struct

impl GEVisualEffectImpl {
    pub fn get_cache(&self) -> Option<std::sync::Arc<dyn std::any::Any>> {
        self.cache.borrow().clone()
    }

    pub fn set_cache(&self, cache: Option<std::sync::Arc<dyn std::any::Any>>) {
        *self.cache.borrow_mut() = cache;
    }

    pub fn get_filter_type(&self) -> FilterType {
        self.filter_type
    }

    pub fn set_filter_type(&mut self, ft: FilterType) {
        self.filter_type = ft;
    }

    /// Insert or overwrite KawaseBlurParams with default values.
    pub fn make_kawase_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "KawaseBlurParams".to_string(),
            Box::new(crate::params::GEKawaseBlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current KawaseBlurParams, if present.
    pub fn get_kawase_params(&self) -> Option<crate::params::GEKawaseBlurShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("KawaseBlurParams")?;
        val.downcast_ref::<crate::params::GEKawaseBlurShaderFilterParams>().cloned()
    }

    /// Insert or overwrite MesaBlurParams with default values.
    pub fn make_mesa_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "MesaBlurParams".to_string(),
            Box::new(crate::params::GEMESABlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current MesaBlurParams, if present.
    pub fn get_mesa_params(&self) -> Option<crate::params::GEMESABlurShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("MesaBlurParams")?;
        val.downcast_ref::<crate::params::GEMESABlurShaderFilterParams>().cloned()
    }

    /// Insert or overwrite GreyParams with default values.
    pub fn make_grey_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "GreyParams".to_string(),
            Box::new(crate::params::GEGreyShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current GreyParams, if present.
    pub fn get_grey_params(&self) -> Option<crate::params::GEGreyShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("GreyParams")?;
        val.downcast_ref::<crate::params::GEGreyShaderFilterParams>().cloned()
    }

    /// Insert or overwrite AibarParams with default values.
    pub fn make_aibar_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "AIBarParams".to_string(),
            Box::new(crate::params::GEAIBarShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current AibarParams, if present.
    pub fn get_aibar_params(&self) -> Option<crate::params::GEAIBarShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("AIBarParams")?;
        val.downcast_ref::<crate::params::GEAIBarShaderFilterParams>().cloned()
    }

    /// Insert or overwrite WaterRippleParams with default values.
    pub fn make_water_ripple_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "WaterRippleParams".to_string(),
            Box::new(crate::params::GEWaterRippleFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current WaterRippleParams, if present.
    pub fn get_water_ripple_params(&self) -> Option<crate::params::GEWaterRippleFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("WaterRippleParams")?;
        val.downcast_ref::<crate::params::GEWaterRippleFilterParams>().cloned()
    }

    /// Insert or overwrite LinearGradientBlurParams with default values.
    pub fn make_linear_gradient_blur_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "LinearGradientBlurParams".to_string(),
            Box::new(crate::params::GELinearGradientBlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current LinearGradientBlurParams, if present.
    pub fn get_linear_gradient_blur_params(&self) -> Option<crate::params::GELinearGradientBlurShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("LinearGradientBlurParams")?;
        val.downcast_ref::<crate::params::GELinearGradientBlurShaderFilterParams>().cloned()
    }

    /// Insert or overwrite MagnifierParams with default values.
    pub fn make_magnifier_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "MagnifierParams".to_string(),
            Box::new(crate::params::GEMagnifierShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current MagnifierParams, if present.
    pub fn get_magnifier_params(&self) -> Option<crate::params::GEMagnifierShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("MagnifierParams")?;
        val.downcast_ref::<crate::params::GEMagnifierShaderFilterParams>().cloned()
    }

    /// Insert or overwrite ColorGradientParams with default values.
    pub fn make_color_gradient_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "ColorGradientParams".to_string(),
            Box::new(crate::params::GEColorGradientShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current ColorGradientParams, if present.
    pub fn get_color_gradient_params(&self) -> Option<crate::params::GEColorGradientShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("ColorGradientParams")?;
        val.downcast_ref::<crate::params::GEColorGradientShaderFilterParams>().cloned()
    }

    /// Insert or overwrite DisplacementDistortParams with default values.
    pub fn make_displacement_distort_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "DisplacementDistortParams".to_string(),
            Box::new(crate::params::GEDisplacementDistortFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current DisplacementDistortParams, if present.
    pub fn get_displacement_distort_params(&self) -> Option<crate::params::GEDisplacementDistortFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("DisplacementDistortParams")?;
        val.downcast_ref::<crate::params::GEDisplacementDistortFilterParams>().cloned()
    }

    /// Insert or overwrite SoundWaveParams with default values.
    pub fn make_sound_wave_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "SoundWaveParams".to_string(),
            Box::new(crate::params::GESoundWaveFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current SoundWaveParams, if present.
    pub fn get_sound_wave_params(&self) -> Option<crate::params::GESoundWaveFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("SoundWaveParams")?;
        val.downcast_ref::<crate::params::GESoundWaveFilterParams>().cloned()
    }

    /// Insert or overwrite EdgeLightParams with default values.
    pub fn make_edge_light_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "EdgeLightParams".to_string(),
            Box::new(crate::params::GEEdgeLightShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current EdgeLightParams, if present.
    pub fn get_edge_light_params(&self) -> Option<crate::params::GEEdgeLightShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("EdgeLightParams")?;
        val.downcast_ref::<crate::params::GEEdgeLightShaderFilterParams>().cloned()
    }

    /// Insert or overwrite BezierWarpParams with default values.
    pub fn make_bezier_warp_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "BezierWarpParams".to_string(),
            Box::new(crate::params::GEBezierWarpShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current BezierWarpParams, if present.
    pub fn get_bezier_warp_params(&self) -> Option<crate::params::GEBezierWarpShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("BezierWarpParams")?;
        val.downcast_ref::<crate::params::GEBezierWarpShaderFilterParams>().cloned()
    }

    /// Insert or overwrite DispersionParams with default values.
    pub fn make_dispersion_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "DispersionParams".to_string(),
            Box::new(crate::params::GEDispersionShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current DispersionParams, if present.
    pub fn get_dispersion_params(&self) -> Option<crate::params::GEDispersionShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("DispersionParams")?;
        val.downcast_ref::<crate::params::GEDispersionShaderFilterParams>().cloned()
    }

    /// Insert or overwrite DirectionLightParams with default values.
    pub fn make_direction_light_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "DirectionLightParams".to_string(),
            Box::new(crate::params::GEDirectionLightShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current DirectionLightParams, if present.
    pub fn get_direction_light_params(&self) -> Option<crate::params::GEDirectionLightShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("DirectionLightParams")?;
        val.downcast_ref::<crate::params::GEDirectionLightShaderFilterParams>().cloned()
    }

    /// Insert or overwrite ContentLightParams with default values.
    pub fn make_content_light_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "ContentLightParams".to_string(),
            Box::new(crate::params::GEContentLightFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current ContentLightParams, if present.
    pub fn get_content_light_params(&self) -> Option<crate::params::GEContentLightFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("ContentLightParams")?;
        val.downcast_ref::<crate::params::GEContentLightFilterParams>().cloned()
    }

    /// Insert or overwrite ContourDiagonalFlowLightParams with default values.
    pub fn make_contour_diagonal_flow_light_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "ContourDiagonalFlowLightParams".to_string(),
            Box::new(crate::params::GEContentDiagonalFlowLightShaderParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current ContourDiagonalFlowLightParams, if present.
    pub fn get_contour_diagonal_flow_light_params(&self) -> Option<crate::params::GEContentDiagonalFlowLightShaderParams> {
        let map = self.params_map.borrow();
        let val = map.get("ContourDiagonalFlowLightParams")?;
        val.downcast_ref::<crate::params::GEContentDiagonalFlowLightShaderParams>().cloned()
    }

    /// Insert or overwrite WavyRippleLightParams with default values.
    pub fn make_wavy_ripple_light_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "WavyRippleLightParams".to_string(),
            Box::new(crate::params::GEWavyRippleLightShaderParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current WavyRippleLightParams, if present.
    pub fn get_wavy_ripple_light_params(&self) -> Option<crate::params::GEWavyRippleLightShaderParams> {
        let map = self.params_map.borrow();
        let val = map.get("WavyRippleLightParams")?;
        val.downcast_ref::<crate::params::GEWavyRippleLightShaderParams>().cloned()
    }

    /// Insert or overwrite AuroraNoiseParams with default values.
    pub fn make_aurora_noise_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "AuroraNoiseParams".to_string(),
            Box::new(crate::params::GEAuroraNoiseShaderParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current AuroraNoiseParams, if present.
    pub fn get_aurora_noise_params(&self) -> Option<crate::params::GEAuroraNoiseShaderParams> {
        let map = self.params_map.borrow();
        let val = map.get("AuroraNoiseParams")?;
        val.downcast_ref::<crate::params::GEAuroraNoiseShaderParams>().cloned()
    }

    /// Insert or overwrite ParticleCircularHaloParams with default values.
    pub fn make_particle_circular_halo_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "ParticleCircularHaloParams".to_string(),
            Box::new(crate::params::GEParticleCircularHaloShaderParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current ParticleCircularHaloParams, if present.
    pub fn get_particle_circular_halo_params(&self) -> Option<crate::params::GEParticleCircularHaloShaderParams> {
        let map = self.params_map.borrow();
        let val = map.get("ParticleCircularHaloParams")?;
        val.downcast_ref::<crate::params::GEParticleCircularHaloShaderParams>().cloned()
    }

    /// Insert or overwrite ColorGradientEffectParams with default values.
    pub fn make_color_gradient_effect_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "ColorGradientEffectParams".to_string(),
            Box::new(crate::params::GEXColorGradientEffectParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current ColorGradientEffectParams, if present.
    pub fn get_color_gradient_effect_params(&self) -> Option<crate::params::GEXColorGradientEffectParams> {
        let map = self.params_map.borrow();
        let val = map.get("ColorGradientEffectParams")?;
        val.downcast_ref::<crate::params::GEXColorGradientEffectParams>().cloned()
    }

    /// Insert or overwrite LightCaveParams with default values.
    pub fn make_light_cave_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "LightCaveParams".to_string(),
            Box::new(crate::params::GEXLightCaveShaderParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current LightCaveParams, if present.
    pub fn get_light_cave_params(&self) -> Option<crate::params::GEXLightCaveShaderParams> {
        let map = self.params_map.borrow();
        let val = map.get("LightCaveParams")?;
        val.downcast_ref::<crate::params::GEXLightCaveShaderParams>().cloned()
    }

    /// Insert or overwrite BorderLightParams with default values.
    pub fn make_border_light_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "BorderLightParams".to_string(),
            Box::new(crate::params::GEBorderLightShaderParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current BorderLightParams, if present.
    pub fn get_border_light_params(&self) -> Option<crate::params::GEBorderLightShaderParams> {
        let map = self.params_map.borrow();
        let val = map.get("BorderLightParams")?;
        val.downcast_ref::<crate::params::GEBorderLightShaderParams>().cloned()
    }

    /// Insert or overwrite RadialGradientMaskParams with default values.
    pub fn make_radial_gradient_mask_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "RadialGradientMaskParams".to_string(),
            Box::new(crate::params::GERadialGradientShaderMaskParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current RadialGradientMaskParams, if present.
    pub fn get_radial_gradient_mask_params(&self) -> Option<crate::params::GERadialGradientShaderMaskParams> {
        let map = self.params_map.borrow();
        let val = map.get("RadialGradientMaskParams")?;
        val.downcast_ref::<crate::params::GERadialGradientShaderMaskParams>().cloned()
    }

    /// Insert or overwrite RippleMaskParams with default values.
    pub fn make_ripple_mask_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "RippleMaskParams".to_string(),
            Box::new(crate::params::GERippleShaderMaskParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current RippleMaskParams, if present.
    pub fn get_ripple_mask_params(&self) -> Option<crate::params::GERippleShaderMaskParams> {
        let map = self.params_map.borrow();
        let val = map.get("RippleMaskParams")?;
        val.downcast_ref::<crate::params::GERippleShaderMaskParams>().cloned()
    }

    /// Insert or overwrite DoubleRippleMaskParams with default values.
    pub fn make_double_ripple_mask_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "DoubleRippleMaskParams".to_string(),
            Box::new(crate::params::GEDoubleRippleShaderMaskParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current DoubleRippleMaskParams, if present.
    pub fn get_double_ripple_mask_params(&self) -> Option<crate::params::GEDoubleRippleShaderMaskParams> {
        let map = self.params_map.borrow();
        let val = map.get("DoubleRippleMaskParams")?;
        val.downcast_ref::<crate::params::GEDoubleRippleShaderMaskParams>().cloned()
    }

    /// Insert or overwrite PixelMapMaskParams with default values.
    pub fn make_pixel_map_mask_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "PixelMapMaskParams".to_string(),
            Box::new(crate::params::GEPixelMapMaskParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current PixelMapMaskParams, if present.
    pub fn get_pixel_map_mask_params(&self) -> Option<crate::params::GEPixelMapMaskParams> {
        let map = self.params_map.borrow();
        let val = map.get("PixelMapMaskParams")?;
        val.downcast_ref::<crate::params::GEPixelMapMaskParams>().cloned()
    }

    /// Insert or overwrite WaveGradientMaskParams with default values.
    pub fn make_wave_gradient_mask_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "WaveGradientMaskParams".to_string(),
            Box::new(crate::params::GEWaveGradientShaderMaskParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current WaveGradientMaskParams, if present.
    pub fn get_wave_gradient_mask_params(&self) -> Option<crate::params::GEWaveGradientShaderMaskParams> {
        let map = self.params_map.borrow();
        let val = map.get("WaveGradientMaskParams")?;
        val.downcast_ref::<crate::params::GEWaveGradientShaderMaskParams>().cloned()
    }

    /// Insert or overwrite MaskTransitionParams with default values.
    pub fn make_mask_transition_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "MaskTransitionParams".to_string(),
            Box::new(crate::params::GEMaskTransitionShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current MaskTransitionParams, if present.
    pub fn get_mask_transition_params(&self) -> Option<crate::params::GEMaskTransitionShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("MaskTransitionParams")?;
        val.downcast_ref::<crate::params::GEMaskTransitionShaderFilterParams>().cloned()
    }

    /// Insert or overwrite VariableRadiusBlurParams with default values.
    pub fn make_variable_radius_blur_params(&self) {
        let mut map = self.params_map.borrow_mut();
        map.insert(
            "VariableRadiusBlurParams".to_string(),
            Box::new(crate::params::GEVariableRadiusBlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
        );
    }

    /// Retrieve a clone of the current VariableRadiusBlurParams, if present.
    pub fn get_variable_radius_blur_params(&self) -> Option<crate::params::GEVariableRadiusBlurShaderFilterParams> {
        let map = self.params_map.borrow();
        let val = map.get("VariableRadiusBlurParams")?;
        val.downcast_ref::<crate::params::GEVariableRadiusBlurShaderFilterParams>().cloned()
    }
}

// unit_id: unit.rust.visual.effect.visual_effect_struct
// description: 高层视觉特效对象，封装名称、绘制类型、内部实现引用以及画布变换和色调映射亮度空间。
// BEGIN GENERATED BODY unit.rust.visual.effect.visual_effect_struct
pub struct GEVisualEffect {
    pub name: String,
    pub type_: DrawingPaintType,
    pub impl_: Option<std::sync::Arc<GEVisualEffectImpl>>,
    pub canvas_info: std::cell::Cell<crate::params::CanvasInfo>,
    pub support_headroom: std::cell::Cell<f32>,
}
// END GENERATED BODY unit.rust.visual.effect.visual_effect_struct

// unit_id: unit.rust.visual.effect.visual_effect_impl_new
// description: 根据名称字符串构造 GEVisualEffectImpl。通过名称查找确定 FilterType，若找到相应类型则分配参数对象并存入参数映射；否则设置 FilterType::None 且不分配参数。该过程是原子的。
// calls: unit.rust.visual.effect.name_lookup
// BEGIN GENERATED BODY unit.rust.visual.effect.visual_effect_impl_new
impl GEVisualEffectImpl {
    pub fn new(name: &str) -> Self {
        let filter_type = crate::lookup_filter_type(name);
        let params_map = std::cell::RefCell::new(std::collections::HashMap::new());
        let cache = std::cell::RefCell::new(None);
        {
            let mut map = params_map.borrow_mut();
            match filter_type {
                crate::FilterType::KawaseBlur => {
                    map.insert(
                        "KawaseBlurParams".to_string(),
                        Box::new(crate::params::GEKawaseBlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::MesaBlur => {
                    map.insert(
                        "MesaBlurParams".to_string(),
                        Box::new(crate::params::GEMESABlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::Grey => {
                    map.insert(
                        "GreyParams".to_string(),
                        Box::new(crate::params::GEGreyShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::AIBar => {
                    map.insert(
                        "AIBarParams".to_string(),
                        Box::new(crate::params::GEAIBarShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::WaterRipple => {
                    map.insert(
                        "WaterRippleParams".to_string(),
                        Box::new(crate::params::GEWaterRippleFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::LinearGradientBlur => {
                    map.insert(
                        "LinearGradientBlurParams".to_string(),
                        Box::new(crate::params::GELinearGradientBlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::Magnifier => {
                    map.insert(
                        "MagnifierParams".to_string(),
                        Box::new(crate::params::GEMagnifierShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::ColorGradient => {
                    map.insert(
                        "ColorGradientParams".to_string(),
                        Box::new(crate::params::GEColorGradientShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::DisplacementDistort => {
                    map.insert(
                        "DisplacementDistortParams".to_string(),
                        Box::new(crate::params::GEDisplacementDistortFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::SoundWave => {
                    map.insert(
                        "SoundWaveParams".to_string(),
                        Box::new(crate::params::GESoundWaveFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::EdgeLight => {
                    map.insert(
                        "EdgeLightParams".to_string(),
                        Box::new(crate::params::GEEdgeLightShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::BezierWarp => {
                    map.insert(
                        "BezierWarpParams".to_string(),
                        Box::new(crate::params::GEBezierWarpShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::Dispersion => {
                    map.insert(
                        "DispersionParams".to_string(),
                        Box::new(crate::params::GEDispersionShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::DirectionLight => {
                    map.insert(
                        "DirectionLightParams".to_string(),
                        Box::new(crate::params::GEDirectionLightShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::ContentLight => {
                    map.insert(
                        "ContentLightParams".to_string(),
                        Box::new(crate::params::GEContentLightFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::ContourDiagonalFlowLight => {
                    map.insert(
                        "ContourDiagonalFlowLightParams".to_string(),
                        Box::new(crate::params::GEContentDiagonalFlowLightShaderParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::WavyRippleLight => {
                    map.insert(
                        "WavyRippleLightParams".to_string(),
                        Box::new(crate::params::GEWavyRippleLightShaderParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::AuroraNoise => {
                    map.insert(
                        "AuroraNoiseParams".to_string(),
                        Box::new(crate::params::GEAuroraNoiseShaderParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::ParticleCircularHalo => {
                    map.insert(
                        "ParticleCircularHaloParams".to_string(),
                        Box::new(crate::params::GEParticleCircularHaloShaderParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::ColorGradientEffect => {
                    map.insert(
                        "ColorGradientEffectParams".to_string(),
                        Box::new(crate::params::GEXColorGradientEffectParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::LightCave => {
                    map.insert(
                        "LightCaveParams".to_string(),
                        Box::new(crate::params::GEXLightCaveShaderParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::BorderLight => {
                    map.insert(
                        "BorderLightParams".to_string(),
                        Box::new(crate::params::GEBorderLightShaderParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::RadialGradientMask => {
                    map.insert(
                        "RadialGradientMaskParams".to_string(),
                        Box::new(crate::params::GERadialGradientShaderMaskParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::RippleMask => {
                    map.insert(
                        "RippleMaskParams".to_string(),
                        Box::new(crate::params::GERippleShaderMaskParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::DoubleRippleMask => {
                    map.insert(
                        "DoubleRippleMaskParams".to_string(),
                        Box::new(crate::params::GEDoubleRippleShaderMaskParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::PixelMapMask => {
                    map.insert(
                        "PixelMapMaskParams".to_string(),
                        Box::new(crate::params::GEPixelMapMaskParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::WaveGradientMask => {
                    map.insert(
                        "WaveGradientMaskParams".to_string(),
                        Box::new(crate::params::GEWaveGradientShaderMaskParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::MaskTransition => {
                    map.insert(
                        "MaskTransitionParams".to_string(),
                        Box::new(crate::params::GEMaskTransitionShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::VariableRadiusBlur => {
                    map.insert(
                        "VariableRadiusBlurParams".to_string(),
                        Box::new(crate::params::GEVariableRadiusBlurShaderFilterParams::default()) as Box<dyn std::any::Any>,
                    );
                }
                crate::FilterType::DotMatrix => {},
                crate::FilterType::FlowLightSweep => {},
                crate::FilterType::ComplexShader => {},
                _ => {}
            }
        }
        Self {
            filter_type,
            params_map,
            cache,
        }
    }
}
// END GENERATED BODY unit.rust.visual.effect.visual_effect_impl_new

// unit_id: unit.rust.visual.effect.visual_effect_impl_set_param
// description: 根据当前 filter_type 和 tag 将参数值设置到对应的参数结构体。对于每个 filter_type，存在内部专用分派函数处理其所有支持的 tag；未识别的 tag 或缺失的参数对象导致静默返回，无任何效果。
// BEGIN GENERATED BODY unit.rust.visual.effect.visual_effect_impl_set_param
impl GEVisualEffectImpl {
    pub fn set_param(&self, tag: &str, value: ParamValue) {
        if let ParamValue::String(_) = value {
            return;
        }
        let mut map = self.params_map.borrow_mut();
        match self.filter_type {
            FilterType::None => {}
            FilterType::KawaseBlur => {
                if let Some(params_box) = map.get_mut("KawaseBlurParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::KawaseBlurParams>() {
                        Self::set_kawase_params(params, tag, value);
                    }
                }
            }
            FilterType::MesaBlur => {
                if let Some(params_box) = map.get_mut("MesaBlurParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::MesaBlurParams>() {
                        Self::set_mesa_params(params, tag, value);
                    }
                }
            }
            FilterType::Grey => {
                if let Some(params_box) = map.get_mut("GreyParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::GreyParams>() {
                        Self::set_grey_params(params, tag, value);
                    }
                }
            }
            FilterType::AIBar => {
                if let Some(params_box) = map.get_mut("AiBarParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::AiBarParams>() {
                        Self::set_aibar_params(params, tag, value);
                    }
                }
            }
            FilterType::WaterRipple => {
                if let Some(params_box) = map.get_mut("WaterRippleParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::WaterRippleParams>() {
                        Self::set_water_ripple_params(params, tag, value);
                    }
                }
            }
            FilterType::LinearGradientBlur => {
                if let Some(params_box) = map.get_mut("LinearGradientBlurParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::LinearGradientBlurParams>() {
                        Self::set_linear_gradient_blur_params(params, tag, value);
                    }
                }
            }
            FilterType::DisplacementDistort => {
                if let Some(params_box) = map.get_mut("DisplacementDistortParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::GEDisplacementDistortFilterParams>() {
                        Self::set_displacement_distort_params(params, tag, value);
                    }
                }
            }
            FilterType::Magnifier => {
                if let Some(params_box) = map.get_mut("MagnifierParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::MagnifierParams>() {
                        Self::set_magnifier_params(params, tag, value);
                    }
                }
            }
            FilterType::DirectionLight => {
                if let Some(params_box) = map.get_mut("DirectionLightParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::DirectionLightParams>() {
                        Self::set_direction_light_params(params, tag, value);
                    }
                }
            }
            FilterType::EdgeLight => {
                if let Some(params_box) = map.get_mut("EdgeLightParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::EdgeLightParams>() {
                        Self::set_edge_light_params(params, tag, value);
                    }
                }
            }
            FilterType::RippleMask => {
                if let Some(params_box) = map.get_mut("RippleMaskParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::RippleMaskParams>() {
                        Self::set_ripple_mask_params(params, tag, value);
                    }
                }
            }
            FilterType::DoubleRippleMask => {
                if let Some(params_box) = map.get_mut("DoubleRippleMaskParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::DoubleRippleMaskParams>() {
                        Self::set_double_ripple_mask_params(params, tag, value);
                    }
                }
            }
            FilterType::RadialGradientMask => {
                if let Some(params_box) = map.get_mut("RadialGradientMaskParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::RadialGradientMaskParams>() {
                        Self::set_radial_gradient_mask_params(params, tag, value);
                    }
                }
            }
            FilterType::ColorGradient => {
                if let Some(params_box) = map.get_mut("ColorGradientParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::ColorGradientParams>() {
                        Self::set_color_gradient_params(params, tag, value);
                    }
                }
            }
            FilterType::PixelMapMask => {
                if let Some(params_box) = map.get_mut("PixelMapMaskParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::GEPixelMapMaskParams>() {
                        Self::set_pixel_map_mask_params(params, tag, value);
                    }
                }
            }
            FilterType::WaveGradientMask => {
                if let Some(params_box) = map.get_mut("WaveGradientMaskParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::WaveGradientMaskParams>() {
                        Self::set_wave_gradient_mask_params(params, tag, value);
                    }
                }
            }
            FilterType::SoundWave => {
                if let Some(params_box) = map.get_mut("SoundWaveParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::SoundWaveParams>() {
                        Self::set_sound_wave_params(params, tag, value);
                    }
                }
            }
            FilterType::Dispersion => {
                if let Some(params_box) = map.get_mut("DispersionParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::DispersionParams>() {
                        Self::set_dispersion_params(params, tag, value);
                    }
                }
            }
            FilterType::ContentLight => {
                if let Some(params_box) = map.get_mut("ContentLightParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::ContentLightParams>() {
                        Self::set_content_light_params(params, tag, value);
                    }
                }
            }
            FilterType::ContourDiagonalFlowLight => {
                if let Some(params_box) = map.get_mut("ContourDiagonalFlowLightParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::ContourDiagonalFlowLightParams>() {
                        Self::set_content_diagonal_flow_light_params(params, tag, value);
                    }
                }
            }
            FilterType::WavyRippleLight => {
                if let Some(params_box) = map.get_mut("WavyRippleLightParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::WavyRippleLightParams>() {
                        Self::set_wavy_ripple_light_params(params, tag, value);
                    }
                }
            }
            FilterType::AuroraNoise => {
                if let Some(params_box) = map.get_mut("AuroraNoiseParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::AuroraNoiseParams>() {
                        Self::set_aurora_noise_params(params, tag, value);
                    }
                }
            }
            FilterType::ParticleCircularHalo => {
                if let Some(params_box) = map.get_mut("ParticleCircularHaloParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::ParticleCircularHaloParams>() {
                        Self::set_particle_circular_halo_params(params, tag, value);
                    }
                }
            }
            FilterType::VariableRadiusBlur => {
                if let Some(params_box) = map.get_mut("VariableRadiusBlurParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::VariableRadiusBlurParams>() {
                        Self::set_variable_radius_blur_params(params, tag, value);
                    }
                }
            }
            FilterType::ColorGradientEffect => {
                if let Some(params_box) = map.get_mut("ColorGradientEffectParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::ColorGradientEffectParams>() {
                        Self::set_color_gradient_effect_params(params, tag, value);
                    }
                }
            }
            FilterType::BezierWarp => {
                if let Some(params_box) = map.get_mut("BezierWarpParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::BezierWarpParams>() {
                        Self::set_bezier_warp_params(params, tag, value);
                    }
                }
            }
            FilterType::LightCave => {
                if let Some(params_box) = map.get_mut("LightCaveParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::LightCaveParams>() {
                        Self::set_light_cave_params(params, tag, value);
                    }
                }
            }
            FilterType::BorderLight => {
                if let Some(params_box) = map.get_mut("BorderLightParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::BorderLightParams>() {
                        Self::set_border_light_params(params, tag, value);
                    }
                }
            }
            FilterType::MaskTransition => {
                if let Some(params_box) = map.get_mut("MaskTransitionParams") {
                    if let Some(params) = params_box.downcast_mut::<crate::params::MaskTransitionParams>() {
                        Self::set_mask_transition_params(params, tag, value);
                    } else {
                        crate::log::LOGE("GEVisualEffectImpl set mask transition param failed: wrong type");
                    }
                } else {
                    crate::log::LOGE("GEVisualEffectImpl set mask transition param failed: params missing");
                }
            }
            _ => {}
        }
    }

    fn set_kawase_params(params: &mut crate::params::KawaseBlurParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Int(v) if tag == "KAWASE_BLUR_RADIUS" => params.radius = v,
            _ => {}
        }
    }

    fn set_mesa_params(params: &mut crate::params::MesaBlurParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Int(v) => {
                if tag == "MESA_BLUR_RADIUS" {
                    params.radius = v;
                } else if tag == "TILE_MODE" {
                    params.tileMode = v;
                }
            }
            ParamValue::Float(v) => {
                match tag {
                    "MESA_BLUR_GREY_COEF_1" => params.greyCoef1 = v,
                    "MESA_BLUR_GREY_COEF_2" => params.greyCoef2 = v,
                    "OFFSET_X" => params.offsetX = v,
                    "OFFSET_Y" => params.offsetY = v,
                    "OFFSET_Z" => params.offsetZ = v,
                    "OFFSET_W" => params.offsetW = v,
                    "WIDTH" => params.width = v,
                    "HEIGHT" => params.height = v,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn set_grey_params(params: &mut crate::params::GreyParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "GREY_COEF_1" {
                    params.greyCoef1 = v;
                } else if tag == "GREY_COEF_2" {
                    params.greyCoef2 = v;
                }
            }
            _ => {}
        }
    }

    fn set_aibar_params(params: &mut crate::params::AiBarParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                match tag {
                    "AIBAR_LOW" => params.aiBarLow = v,
                    "AIBAR_HIGH" => params.aiBarHigh = v,
                    "AIBAR_THRESHOLD" => params.aiBarThreshold = v,
                    "AIBAR_OPACITY" => params.aiBarOpacity = v,
                    "AIBAR_SATURATION" => params.aiBarSaturation = v,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn set_water_ripple_params(params: &mut crate::params::WaterRippleParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                match tag {
                    "PROGRESS" => params.progress = v,
                    "RIPPLE_CENTER_X" => params.rippleCenterX = v,
                    "RIPPLE_CENTER_Y" => params.rippleCenterY = v,
                    _ => {}
                }
            }
            ParamValue::Uint(v) => {
                if tag == "WAVE_NUM" {
                    params.waveCount = v;
                } else if tag == "RIPPLE_MODE" {
                    params.rippleMode = v;
                }
            }
            _ => {}
        }
    }

    fn set_linear_gradient_blur_params(params: &mut crate::params::LinearGradientBlurParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Int(v) => {
                if tag == "DIRECTION" {
                    params.direction = v;
                }
            }
            ParamValue::Bool(b) => {
                if tag == "ISOFFSCREEN" {
                    params.isOffscreenCanvas = b;
                } else if tag == "ISRADIUSGRADIENT" {
                    params.isRadiusGradient = b;
                }
            }
            ParamValue::Float(v) => {
                match tag {
                    "BLURRADIUS" => params.blurRadius = v,
                    "GEOWIDTH" => params.geoWidth = v,
                    "GEOHEIGHT" => params.geoHeight = v,
                    "TRANX" => params.tranX = v,
                    "TRANY" => params.tranY = v,
                    _ => {}
                }
            }
            ParamValue::VectorPair(v) => {
                if tag == "FRACTIONSTOPS" {
                    params.fractionStops = v;
                }
            }
            ParamValue::Matrix(mat) => {
                if tag == "CANVASMAT" {
                    params.mat = mat;
                }
            }
            _ => {}
        }
    }

    fn set_magnifier_params(params: &mut crate::params::MagnifierParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Int(v) => {
                if tag == "ROTATEDEGREE" {
                    params.rotateDegree = v;
                }
            }
            ParamValue::Float(v) => {
                match tag {
                    "FACTOR" => params.factor = v,
                    "WIDTH" => params.width = v,
                    "HEIGHT" => params.height = v,
                    "CORNERRADIUS" => params.cornerRadius = v,
                    "BORDERWIDTH" => params.borderWidth = v,
                    "SHADOWOFFSETX" => params.shadowOffsetX = v,
                    "SHADOWOFFSETY" => params.shadowOffsetY = v,
                    "SHADOWSIZE" => params.shadowSize = v,
                    "SHADOWSTRENGTH" => params.shadowStrength = v,
                    _ => {}
                }
            }
            ParamValue::Uint(v) => {
                match tag {
                    "GRADIENTMASKCOLOR1" => params.gradientMaskColor1 = v,
                    "GRADIENTMASKCOLOR2" => params.gradientMaskColor2 = v,
                    "OUTERCONTOURCOLOR1" => params.outerContourColor1 = v,
                    "OUTERCONTOURCOLOR2" => params.outerContourColor2 = v,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn set_direction_light_params(params: &mut crate::params::DirectionLightParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "DirectionLight_Factor" {
                    params.maskFactor = v;
                } else if tag == "DirectionLight_Intensity" {
                    params.lightIntensity = v;
                }
            }
            ParamValue::Vector3f(v) => {
                if tag == "DirectionLight_Direction" {
                    params.lightDirection = v;
                }
            }
            ParamValue::Vector4f(v) => {
                if tag == "DirectionLight_Color" {
                    params.lightColor = v;
                }
            }
            ParamValue::ShaderMask(mask) => {
                if tag == "DirectionLight_Mask" {
                    params.mask = Some(mask);
                }
            }
            _ => {}
        }
    }

    fn set_edge_light_params(params: &mut crate::params::EdgeLightParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Bool(b) => {
                if tag == "EdgeLight_UseRawColor" {
                    params.useRawColor = b;
                } else if tag == "EdgeLight_Bloom" {
                    params.bloom = b;
                }
            }
            ParamValue::Float(v) => {
                if tag == "EdgeLight_Alpha" {
                    params.alpha = v;
                }
            }
            ParamValue::Vector4f(v) => {
                if tag == "EdgeLight_Color" {
                    params.color = v;
                }
            }
            ParamValue::Color4f(c) => {
                if tag == "EdgeLight_Color" {
                    params.color = Vector4f { x: c.r, y: c.g, z: c.b, w: c.a };
                }
            }
            ParamValue::ShaderMask(mask) => {
                if tag == "EdgeLight_Mask" {
                    params.mask = Some(mask);
                }
            }
            _ => {}
        }
    }

    fn set_ripple_mask_params(params: &mut crate::params::RippleMaskParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Pair(x, y) => {
                if tag == "RippleMask_Center" {
                    params.center_ = (x, y);
                }
            }
            ParamValue::Float(v) => {
                match tag {
                    "RippleMask_Radius" => params.radius_ = v,
                    "RippleMask_Width" => params.width_ = v,
                    "RippleMask_Offset" => params.widthCenterOffset_ = v,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn set_double_ripple_mask_params(params: &mut crate::params::DoubleRippleMaskParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Pair(x, y) => {
                if tag == "DoubleRippleMask_Center1" {
                    params.center1_ = (x, y);
                } else if tag == "DoubleRippleMask_Center2" {
                    params.center2_ = (x, y);
                }
            }
            ParamValue::Float(v) => {
                match tag {
                    "DoubleRippleMask_Radius" => params.radius_ = v,
                    "DoubleRippleMask_Width" => params.width_ = v,
                    "DoubleRippleMask_Turbulence" => params.turbulence_ = v,
                    "DoubleRippleMask_HaloThickness" => params.haloThickness_ = v,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn set_radial_gradient_mask_params(params: &mut crate::params::RadialGradientMaskParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Pair(x, y) => {
                if tag == "RadialGradientMask_Center" {
                    params.center_ = (x, y);
                }
            }
            ParamValue::Float(v) => {
                if tag == "RadialGradientMask_RadiusX" {
                    params.radiusX_ = v;
                } else if tag == "RadialGradientMask_RadiusY" {
                    params.radiusY_ = v;
                }
            }
            _ => {}
        }
    }

    fn set_wave_gradient_mask_params(params: &mut crate::params::WaveGradientMaskParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Pair(x, y) => {
                if tag == "WaveGradientMask_WaveCenter" {
                    params.center_ = (x, y);
                }
            }
            ParamValue::Float(v) => {
                match tag {
                    "WaveGradientMask_WaveWidth" => params.width_ = v,
                    "WaveGradientMask_PropagationRadius" => params.propagationRadius_ = v,
                    "WaveGradientMask_BlurRadius" => params.blurRadius_ = v,
                    "WaveGradientMask_TurbulenceStrength" => params.turbulenceStrength_ = v,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn set_sound_wave_params(params: &mut crate::params::SoundWaveParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                match tag {
                    "SoundWave_ColorProgress" => params.colorProgress = v,
                    "SoundWave_Intersity" => params.soundIntensity = v,
                    "SoundWave_AlphaA" => params.shockWaveAlphaA = v,
                    "SoundWave_AlphaB" => params.shockWaveAlphaB = v,
                    "SoundWave_ProgressA" => params.shockWaveProgressA = v,
                    "SoundWave_ProgressB" => params.shockWaveProgressB = v,
                    "SoundWave_TotalAlpha" => params.shockWaveTotalAlpha = v,
                    _ => {}
                }
            }
            ParamValue::Color4f(c) => {
                if tag == "SoundWave_ColorA" {
                    params.colorA = c;
                } else if tag == "SoundWave_ColorB" {
                    params.colorB = c;
                } else if tag == "SoundWave_ColorC" {
                    params.colorC = c;
                }
            }
            _ => {}
        }
    }

    fn set_dispersion_params(params: &mut crate::params::DispersionParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "Dispersion_Opacity" {
                    params.opacity = v;
                }
            }
            ParamValue::Pair(x, y) => {
                match tag {
                    "Dispersion_RedOffset" => params.redOffset = (x, y),
                    "Dispersion_GreenOffset" => params.greenOffset = (x, y),
                    "Dispersion_BlueOffset" => params.blueOffset = (x, y),
                    _ => {}
                }
            }
            ParamValue::ShaderMask(mask) => {
                if tag == "Dispersion_Mask" {
                    params.mask = Some(mask);
                }
            }
            _ => {}
        }
    }

    fn set_content_light_params(params: &mut crate::params::ContentLightParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "ContentLightIntensity" {
                    params.intensity = v;
                }
            }
            ParamValue::Vector3f(v) => {
                if tag == "ContentLightPosition" {
                    params.position = v;
                } else if tag == "ContentLightRotationAngle" {
                    params.rotationAngle = v;
                }
            }
            ParamValue::Vector4f(v) => {
                if tag == "ContentLightColor" {
                    params.color = v;
                }
            }
            _ => {}
        }
    }

    fn set_content_diagonal_flow_light_params(params: &mut crate::params::ContourDiagonalFlowLightParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                match tag {
                    "ContourDiagonalFlowLight_Line1Start" => params.line1Start_ = v,
                    "ContourDiagonalFlowLight_Line1Length" => params.line1Length_ = v,
                    "ContourDiagonalFlowLight_Line2Start" => params.line2Start_ = v,
                    "ContourDiagonalFlowLight_Line2Length" => params.line2Length_ = v,
                    "ContourDiagonalFlowLight_Thickness" => params.thickness_ = v,
                    "ContourDiagonalFlowLight_Radius" => params.radius_ = v,
                    "ContourDiagonalFlowLight_Weight1" => params.weight1 = v,
                    "ContourDiagonalFlowLight_Weight2" => params.weight2 = v,
                    _ => {}
                }
            }
            ParamValue::Vector4f(v) => {
                if tag == "ContourDiagonalFlowLight_Line1Color" {
                    params.line1Color_ = v;
                } else if tag == "ContourDiagonalFlowLight_Line2Color" {
                    params.line2Color_ = v;
                }
            }
            ParamValue::VectorPair(v) => {
                if tag == "ContourDiagonalFlowLight_Contour" {
                    params.contour_ = v;
                }
            }
            _ => {}
        }
    }

    fn set_wavy_ripple_light_params(params: &mut crate::params::WavyRippleLightParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "WavyRippleLight_Radius" {
                    params.radius_ = v;
                } else if tag == "WavyRippleLight_Thickness" {
                    params.thickness_ = v;
                }
            }
            ParamValue::Pair(x, y) => {
                if tag == "WavyRippleLight_Center" {
                    params.center_ = (x, y);
                }
            }
            _ => {}
        }
    }

    fn set_aurora_noise_params(params: &mut crate::params::AuroraNoiseParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "AuroraNoise_Noise" {
                    params.noise_ = v;
                }
            }
            _ => {}
        }
    }

    fn set_particle_circular_halo_params(params: &mut crate::params::ParticleCircularHaloParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "ParticleCircularHalo_Radius" {
                    params.radius_ = v;
                } else if tag == "ParticleCircularHalo_Noise" {
                    params.noise_ = v;
                }
            }
            ParamValue::Pair(x, y) => {
                if tag == "ParticleCircularHalo_Center" {
                    params.center_ = (x, y);
                }
            }
            _ => {}
        }
    }

    fn set_color_gradient_effect_params(params: &mut crate::params::ColorGradientEffectParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if let Some(idx) = tag.strip_prefix("ColorGradientEffect_Strength") {
                    if let Ok(i) = idx.parse::<usize>() {
                        if i < 12 {
                            params.strengths_[i] = v;
                        }
                    }
                }
            }
            ParamValue::Vector4f(v) => {
                if let Some(idx) = tag.strip_prefix("ColorGradientEffect_Color") {
                    if let Ok(i) = idx.parse::<usize>() {
                        if i < 12 {
                            params.colors_[i] = v;
                        }
                    }
                }
            }
            ParamValue::Pair(x, y) => {
                if let Some(idx) = tag.strip_prefix("ColorGradientEffect_Position") {
                    if let Ok(i) = idx.parse::<usize>() {
                        if i < 12 {
                            params.positions_[i] = crate::params::Point { x, y };
                        }
                    }
                }
            }
            ParamValue::ShaderMask(mask) => {
                if tag == "ColorGradientEffect_Mask" {
                    params.mask = Some(mask);
                }
            }
            _ => {}
        }
    }

    fn set_bezier_warp_params(params: &mut crate::params::BezierWarpParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Pair(x, y) => {
                if let Some(idx) = tag.strip_prefix("BezierWarp_ControlPoint") {
                    if let Ok(i) = idx.parse::<usize>() {
                        if i < 12 {
                            params.destinationPatch[i] = crate::params::Point { x, y };
                        }
                    }
                }
            }
            ParamValue::ArrayPoint(arr) => {
                if tag == "BEZIER_WARP_DESTINATION_PATCH" {
                    params.destinationPatch = arr;
                }
            }
            _ => {}
        }
    }

    fn set_light_cave_params(params: &mut crate::params::LightCaveParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Vector4f(v) => {
                if tag == "LightCave_ColorA" {
                    params.colorA = v;
                } else if tag == "LightCave_ColorB" {
                    params.colorB = v;
                } else if tag == "LightCave_ColorC" {
                    params.colorC = v;
                }
            }
            ParamValue::Pair(x, y) => {
                if tag == "LightCave_Position" {
                    params.position = (x, y);
                } else if tag == "LightCave_RadiusXY" {
                    params.radiusXY = (x, y);
                }
            }
            ParamValue::Float(v) => {
                if tag == "LightCave_Progress" {
                    params.progress = v;
                }
            }
            _ => {}
        }
    }

    fn set_border_light_params(params: &mut crate::params::BorderLightParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                match tag {
                    "BorderLightIntensity" => params.intensity = v,
                    "BorderLightWidth" => params.width = v,
                    "BorderLightCornerRadius" => params.cornerRadius = v,
                    _ => {}
                }
            }
            ParamValue::Vector3f(v) => {
                if tag == "BorderLightPosition" {
                    params.position = v;
                } else if tag == "BorderLightRotationAngle" {
                    params.rotationAngle = v;
                }
            }
            ParamValue::Vector4f(v) => {
                if tag == "BorderLightColor" {
                    params.color = v;
                }
            }
            _ => {}
        }
    }

    fn set_mask_transition_params(params: &mut crate::params::MaskTransitionParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Bool(b) => {
                if tag == "MaskTransition_Inverse" {
                    params.inverse = b;
                }
            }
            ParamValue::Float(v) => {
                if tag == "MaskTransition_Factor" {
                    params.factor = v;
                }
            }
            ParamValue::ShaderMask(mask) => {
                if tag == "MaskTransition_Mask" {
                    params.mask = Some(mask);
                }
            }
            _ => {}
        }
    }

    fn set_displacement_distort_params(params: &mut crate::params::DisplacementDistortParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Pair(x, y) => {
                if tag == "DispDistort_Factor" {
                    params.factor_ = (x, y);
                }
            }
            ParamValue::ShaderMask(mask) => {
                if tag == "DispDistort_Mask" {
                    params.mask_ = Some(mask);
                }
            }
            _ => {}
        }
    }

    fn set_pixel_map_mask_params(params: &mut crate::params::PixelMapMaskParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Image(img) => {
                if tag == "PixelMapMask_Image" {
                    params.image = Some(img);
                }
            }
            ParamValue::Vector4f(v) => {
                if tag == "PixelMapMask_FillColor" {
                    params.fillColor = v;
                }
            }
            ParamValue::RectF(r) => {
                if tag == "PixelMapMask_Src" {
                    params.src = r;
                } else if tag == "PixelMapMask_Dst" {
                    params.dst = r;
                }
            }
            _ => {}
        }
    }

    fn set_variable_radius_blur_params(params: &mut crate::params::VariableRadiusBlurParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::Float(v) => {
                if tag == "VariableRadiusBlur_Radius" {
                    params.blurRadius = v;
                }
            }
            ParamValue::ShaderMask(mask) => {
                if tag == "VariableRadiusBlur_Mask" {
                    params.mask = Some(mask);
                }
            }
            _ => {}
        }
    }

    fn set_color_gradient_params(params: &mut crate::params::ColorGradientParams, tag: &str, value: ParamValue) {
        match value {
            ParamValue::ShaderMask(mask) => {
                if tag == "ColorGradient_Mask" {
                    params.mask = Some(mask);
                }
            }
            _ => {}
        }
    }
}
// END GENERATED BODY unit.rust.visual.effect.visual_effect_impl_set_param

// unit_id: unit.rust.visual.effect.visual_effect_new
// description: 构造 GEVisualEffect 实例。委派给 GEVisualEffectImpl::new 创建内部实现，并用默认画布信息和 headroom 初始化。
// calls: unit.rust.visual.effect.visual_effect_impl_new
// requirements_refs: requirements://graphics_effect/interfaces/if_include_ge_visual_effect_h_function_ge_export_gevisualeffect_44
// BEGIN GENERATED BODY unit.rust.visual.effect.visual_effect_new
impl GEVisualEffect {
    pub fn new(name: &str, type_: DrawingPaintType, canvas_info: Option<crate::params::CanvasInfo>) -> Self {
        let impl_obj = GEVisualEffectImpl::new(name);
        let info = canvas_info.unwrap_or_default();
        GEVisualEffect {
            name: name.to_string(),
            type_,
            impl_: Some(std::sync::Arc::new(impl_obj)),
            canvas_info: Cell::new(info),
            support_headroom: Cell::new(0.0),
        }
    }
}
// END GENERATED BODY unit.rust.visual.effect.visual_effect_new

// unit_id: unit.rust.visual.effect.visual_effect_set_param
// description: 外部可见的参数设置方法。若内部实现存在，将 tag 和 value 转发给 GEVisualEffectImpl::set_param；否则无操作。
// calls: unit.rust.visual.effect.visual_effect_impl_set_param
// requirements_refs: requirements://graphics_effect/interfaces/if_include_ge_visual_effect_h_function_ge_export_setparam_50
// BEGIN GENERATED BODY unit.rust.visual.effect.visual_effect_set_param
impl GEVisualEffect {
    pub fn set_param(&mut self, tag: &str, value: ParamValue) {
        if let Some(impl_) = &self.impl_ {
            impl_.set_param(tag, value);
        }
    }

    pub fn set_canvas_info(&self, canvas_info: crate::params::CanvasInfo) {
        self.canvas_info.set(canvas_info);
    }

    pub fn set_support_headroom(&self, headroom: f32) {
        self.support_headroom.set(headroom);
    }

    pub fn get_impl(&self) -> Option<std::sync::Arc<GEVisualEffectImpl>> {
        self.impl_.clone()
    }

    pub fn get_support_headroom(&self) -> f32 {
        self.support_headroom.get()
    }

    pub fn get_canvas_info(&self) -> crate::params::CanvasInfo {
        self.canvas_info.get()
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }
}
// END GENERATED BODY unit.rust.visual.effect.visual_effect_set_param

// unit_id: unit.rust.visual.effect.visual_effect_gen_mask
// description: 只读工厂方法：检查内部 FilterType，若为支持的遮罩类型，则从存储的参数中取出对应参数块并构造具体的 GEShaderMask 子类型对象，返回共享指针。若 impl 缺失、FilterType 不是遮罩类型或参数块未就绪，返回 None。
// requirements_refs: requirements://graphics_effect/interfaces/if_include_ge_visual_effect_h_function_ge_export_generateshadermask_99
// BEGIN GENERATED BODY unit.rust.visual.effect.visual_effect_gen_mask
impl GEVisualEffect {
    pub fn generate_shader_mask(&self) -> Option<Arc<dyn GEShaderMask>> {
        let imp = self.impl_.as_ref()?;
        let map = imp.params_map.borrow();
        match imp.filter_type {
            FilterType::RadialGradientMask => {
                let params = map.get("RadialGradientMaskParams")?
                    .downcast_ref::<crate::params::GERadialGradientShaderMaskParams>()?;
                Some(Arc::new(crate::shader_mask::GERadialGradientShaderMask::new(params.clone())))
            }
            FilterType::RippleMask => {
                let params = map.get("RippleMaskParams")?
                    .downcast_ref::<crate::params::GERippleShaderMaskParams>()?;
                Some(Arc::new(crate::shader_mask::GERippleShaderMask::new(params.clone())))
            }
            FilterType::DoubleRippleMask => {
                let params = map.get("DoubleRippleMaskParams")?
                    .downcast_ref::<crate::params::GEDoubleRippleShaderMaskParams>()?;
                Some(Arc::new(crate::shader_mask::GEDoubleRippleShaderMask::new(params.clone())))
            }
            FilterType::PixelMapMask => {
                let params = map.get("PixelMapMaskParams")?
                    .downcast_ref::<crate::params::GEPixelMapMaskParams>()?;
                Some(Arc::new(crate::shader_mask::GEPixelMapShaderMask::new(params.clone())))
            }
            FilterType::WaveGradientMask => {
                let params = map.get("WaveGradientMaskParams")?
                    .downcast_ref::<crate::params::GEWaveGradientShaderMaskParams>()?;
                Some(Arc::new(crate::shader_mask::GEWaveGradientShaderMask::new(params.clone())))
            }
            _ => None,
        }
    }
}
// END GENERATED BODY unit.rust.visual.effect.visual_effect_gen_mask
