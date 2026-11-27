// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Graphics Effect Engine - Rust implementation
//
// This crate provides visual effects (blurs, shaders, masks) for the OHOS
// graphics pipeline. It replaces the C++ `foundation/graphic/graphics_effect`
// module with equivalent pure-Rust logic.
//
// Architecture:
//   GEVisualEffect (public API) -> GEVisualEffectImpl (param routing)
//   -> GEShaderFilter / GEShader / GEShaderMask (base types)
//   -> Concrete filter/shader/mask implementations
//   -> GERender (orchestrator)
//   -> HpsEffectFilter (hardware-accelerated path)
//
// Usage:
//   let mut effect = GEVisualEffect::new("KAWASE_BLUR", DrawingPaintType::Brush, None);
//   effect.set_param_i32("KAWASE_BLUR_RADIUS", 4);
//
//   let mut container = GEVisualEffectContainer::new();
//   container.add_to_chained_filter(Arc::new(effect));
//
//   let render = GERender::new();
//   render.draw_image_effect(&mut canvas, &container, &image, &src, &dst, &sampling);

pub mod common;
pub mod canvas_info;
pub mod params;
pub mod shader_mask;
pub mod shader;
pub mod shader_filter;
pub mod visual_effect_impl;
pub mod visual_effect;
pub mod visual_effect_container;
pub mod filter_composer;
pub mod hps_effect_filter;
pub mod render;
pub mod external_dynamic_loader;
pub mod system_properties;
pub mod tone_mapping_helper;

// Sub-modules for concrete implementations
pub mod filters;
pub mod masks;
pub mod shaders;
pub mod ext;
pub mod platform;

// Re-export all public types
pub use common::*;
pub use canvas_info::CanvasInfo;
pub use params::*;
pub use shader::GEShader;
pub use shader_filter::GEShaderFilter;
pub use shader_mask::GEShaderMask;
pub use visual_effect::GEVisualEffect;
pub use visual_effect_container::GEVisualEffectContainer;
pub use visual_effect_impl::{FilterType, GEVisualEffectImpl, GEShaderFilterParamsStore};
pub use filter_composer::GEFilterComposer;
pub use hps_effect_filter::{HpsEffectContext, HpsEffectFilter, IndexRange};
pub use render::{EffectMode, GERender, HpsGEImageEffectContext, IndexRangeInfo};
pub use external_dynamic_loader::GEExternalDynamicLoader;
pub use system_properties::GESystemProperties;
pub use tone_mapping_helper::GEToneMappingHelper;

// Re-export filter types
pub use filters::kawase_blur::GEKawaseBlurShaderFilter;
pub use filters::mesa_blur::GEMESABlurShaderFilter;
pub use filters::grey::GEGreyShaderFilter;
pub use filters::ai_bar::GEAIBarShaderFilter;
pub use filters::linear_gradient_blur::GELinearGradientBlurShaderFilter;
pub use filters::magnifier::GEMagnifierShaderFilter;
pub use filters::water_ripple::GEWaterRippleFilter;
pub use filters::color_gradient::GEColorGradientShaderFilter;
pub use filters::displacement_distort::GEDisplacementDistortFilter;
pub use filters::edge_light::GEEdgeLightShaderFilter;
pub use filters::direction_light::GEDirectionLightShaderFilter;
pub use filters::content_light::GEContentLightFilter;
pub use filters::bezier_warp::GEBezierWarpShaderFilter;
pub use filters::mask_transition::GEMaskTransitionShaderFilter;
pub use filters::variable_radius_blur::GEVariableRadiusBlurShaderFilter;
pub use filters::sound_wave_filter::GESoundWaveFilter;
