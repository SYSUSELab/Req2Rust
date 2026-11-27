#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

// Crate root; declares public modules and re-exports key shared types (FilterType, CanvasInfo, etc.) and entry points for the graphics effect engine.


// unit_id: unit.rust.lib.re_exports
// description: 声明所有图形效果引擎的子模块，并将核心类型（FilterType、CanvasInfo、GEVisualEffect、GEVisualEffectContainer、GERender、GEShaderFilter、GEShaderMask）重新导出，作为 crate 的公共接口。
// requirements_refs: requirements://graphics_effect/files/include_ge_render_h, requirements://graphics_effect/files/include_ge_visual_effect_h, requirements://graphics_effect/files/include_ge_visual_effect_container_h
// BEGIN GENERATED BODY unit.rust.lib.re_exports
pub mod drawing;
pub mod visual_effect;
pub mod visual_effect_container;
pub mod shader_filter;
pub mod shader;
pub mod shader_mask;
pub mod params;
pub mod render;
pub mod external_loader;
pub mod system_properties;
pub mod tone_mapping;
pub mod filter_composer;
pub mod hps;
pub mod filters;
pub mod shaders;
pub mod log;

pub use self::drawing::{Canvas, Image, Rect, ShaderEffect, Brush, Paint, SamplingOptions, Point, Vector2f, Vector3f, Vector4f, Color4f, TileMode, FilterMode, ImageShader, RuntimeEffect, RuntimeShaderBuilder, PixelMap, GradientStop, GpuContext, ImageInfo, Surface};
pub use self::visual_effect::{FilterType, DrawingPaintType, GEVisualEffectImpl, lookup_filter_type};
pub use self::visual_effect::GEVisualEffect;
pub use self::visual_effect_container::GEVisualEffectContainer;
pub use self::render::{GERender, EffectMode, IndexRangeInfo, HpsGEImageEffectContext};
pub use self::shader::GEShader;
pub use self::drawing::ColorFilter;
pub use self::shader_filter::{GEShaderFilter, FilterParams};
pub use self::shader_mask::GEShaderMask;
pub use self::params::{CanvasInfo, Matrix};
// END GENERATED BODY unit.rust.lib.re_exports

