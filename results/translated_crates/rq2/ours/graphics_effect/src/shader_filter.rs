pub use crate::*;

// Defines the GEShaderFilter trait and FilterParams enum; provides default ProcessImage dispatching to OnProcessImage, and Preprocess default no-op.

use std::sync::Arc;
use crate::params::CanvasInfo;


// unit_id: unit.rust.shader.filter.geshaderfilter
// description: 定义着色器滤镜抽象 trait，提供 type_name、on_process_image、preprocess 和 params 方法签名，并包含 process_image 的默认实现：记录 trace 后委托给 on_process_image。
// requirements_refs: requirements://graphics_effect/files/include_ge_shader_filter_h, requirements://graphics_effect/files/src_ge_shader_filter_cpp, requirements://graphics_effect/interfaces/if_include_ge_shader_filter_h_function_geshaderfilter_processimage_43
// BEGIN GENERATED BODY unit.rust.shader.filter.geshaderfilter
pub trait GEShaderFilter {
    fn type_name(&self) -> &str;
    fn on_process_image(&self, canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, src: crate::Rect, dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>>;
    fn params(&self) -> &crate::FilterParams;

    fn hash(&self) -> u32 { 0 }

    fn params_mut(&mut self) -> &mut crate::FilterParams {
        unimplemented!("params_mut not implemented for this filter")
    }

    fn preprocess(&self, _canvas: &crate::Canvas, _src: crate::Rect, _dst: crate::Rect) {
        // default no-op
    }

    fn set_shader_filter_canvasinfo(&self, _info: &crate::params::CanvasInfo) {}
    fn set_support_headroom(&self, _headroom: f32) {}
    fn get_cache(&self) -> Option<std::sync::Arc<dyn std::any::Any>> { None }
    fn set_cache(&self, _cache: Option<std::sync::Arc<dyn std::any::Any>>) {}
    fn description(&self) -> &str {
        ""
    }
}
// END GENERATED BODY unit.rust.shader.filter.geshaderfilter

pub fn process_image(filter: &dyn GEShaderFilter, canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, src: crate::Rect, dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
    let name = filter.type_name();
    println!("ProcessImage type={} dst.size={}x{}", name, dst.width(), dst.height());
    filter.on_process_image(canvas, image, src, dst)
}

// unit_id: unit.rust.shader.filter.filterparams
// description: 定义滤镜参数的枚举类型，包含七种具体参数变体，用于存储不同类型的滤镜参数。
// requirements_refs: requirements://graphics_effect/files/src_ge_shader_filter_cpp
// BEGIN GENERATED BODY unit.rust.shader.filter.filterparams
#[derive(Debug, Clone)]
pub enum FilterParams {
    Aibar(crate::params::GEAIBarShaderFilterParams),
    WaterRipple(crate::params::GEWaterRippleFilterParams),
    Grey(crate::params::GEGreyShaderFilterParams),
    KawaseBlur(crate::params::GEKawaseBlurShaderFilterParams),
    MesaBlur(crate::params::GEMESABlurShaderFilterParams),
    LinearGradientBlur(crate::params::GELinearGradientBlurShaderFilterParams),
    Magnifier(crate::params::GEMagnifierShaderFilterParams),
    ColorGradient(crate::params::GEColorGradientShaderFilterParams),
    DisplacementDistort(crate::params::GEDisplacementDistortFilterParams),
    SoundWave(crate::params::GESoundWaveFilterParams),
    BezierWarp(crate::params::GEBezierWarpShaderFilterParams),
    ContentLight(crate::params::GEContentLightFilterParams),
    DirectionLight(crate::params::GEDirectionLightShaderFilterParams),
    MaskTransition(crate::params::GEMaskTransitionShaderFilterParams),
    EdgeLight(crate::params::GEEdgeLightShaderFilterParams),
    Dispersion(crate::params::GEDispersionShaderFilterParams),
    VariableRadiusBlur(crate::params::GEVariableRadiusBlurShaderFilterParams),
}
// END GENERATED BODY unit.rust.shader.filter.filterparams
