pub use crate::*;

// Composes two shader filters (currently only Grey + Blur into MESA blur) and applies the combined effect.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use crate::shader_filter::{GEShaderFilter, FilterParams};


// unit_id: unit.rust.filter.composer.struct
// description: 定义组合滤镜结构体，存储组合类型名称、已组合的滤镜对象以及参数映射表，键为原始滤镜类型名，支持后续参数查找。
// requirements_refs: requirements://graphics_effect/files/include_ge_filter_composer_h, requirements://graphics_effect/files/src_ge_filter_composer_cpp
// BEGIN GENERATED BODY unit.rust.filter.composer.struct
/// Composes two shader filters into a combined filter.
///
/// Currently only supports composing a Grey filter and a Blur filter
/// into a MESA blur filter with grey coefficients.
pub struct GEFilterComposer {
    /// The type string of the currently composed filter,
    /// for example "GREY" or "GREYKAWASE_BLUR".
    composed_type: String,
    /// The currently composed filter. Set to the initial filter on construction,
    /// and updated after a successful composition.
    composed_filter: Option<std::sync::Arc<dyn crate::shader_filter::GEShaderFilter>>,
    /// Map from filter type name (e.g. "GREY", "KAWASE_BLUR") to the corresponding
    /// `FilterParams`. Used to extract parameters when generating the combined filter.
    filter_params: std::collections::HashMap<String, crate::shader_filter::FilterParams>,
    /// Set of supported composed effect names; currently only "GreyBlur" is allowed.
    composed_effects: std::collections::HashSet<String>,
}
// END GENERATED BODY unit.rust.filter.composer.struct

// unit_id: unit.rust.filter.composer.new
// description: 创建 GEFilterComposer 实例，接收初始滤镜，记录其类型名和参数。
// requirements_refs: requirements://graphics_effect/files/include_ge_filter_composer_h, requirements://graphics_effect/files/src_ge_filter_composer_cpp
// BEGIN GENERATED BODY unit.rust.filter.composer.new
impl GEFilterComposer {
    pub fn new(filter: Arc<dyn GEShaderFilter>) -> Self {
        let composed_type = filter.type_name().to_string();
        let cloned_params = filter.params().clone();
        let mut filter_params = HashMap::new();
        filter_params.insert(composed_type.clone(), cloned_params);
        let mut composed_effects = HashSet::new();
        composed_effects.insert("GreyBlur".to_string());
        GEFilterComposer {
            composed_type,
            composed_filter: Some(filter),
            filter_params,
            composed_effects,
        }
    }
}
// END GENERATED BODY unit.rust.filter.composer.new

// unit_id: unit.rust.filter.composer.compose
// description: 组合另一个 GEShaderFilter 实例。仅支持 "GreyBlur" 组合，若成功则更新内部状态并返回 true，否则返回 false 且保持状态不变。
// calls: unit.rust.filter.composer.generate_composed_filter
// requirements_refs: requirements://graphics_effect/files/include_ge_filter_composer_h, requirements://graphics_effect/files/src_ge_filter_composer_cpp
// BEGIN GENERATED BODY unit.rust.filter.composer.compose
impl GEFilterComposer {
    pub fn compose(&mut self, other: Arc<dyn GEShaderFilter>) -> bool {
        if self.composed_filter.is_none() {
            eprintln!("[GEFilterComposer] compose error: composed_filter is None");
            return false;
        }
        if Arc::ptr_eq(self.composed_filter.as_ref().unwrap(), &other) {
            eprintln!("[GEFilterComposer] compose error: attempt to compose with self");
            return false;
        }
        let current_type = self.composed_type.clone();
        let other_type = other.type_name();
        let composed_type = format!("{}{}", current_type, other_type);
        if self.composed_effects.contains(&composed_type) {
            let other_params = other.params().clone();
            self.filter_params.insert(other_type.to_string(), other_params);
            let composed_filter = match self.generate_composed_filter() {
                Some(f) => f,
                None => {
                    eprintln!("[GEFilterComposer] compose error: generate_composed_filter returned None");
                    return false;
                }
            };
            self.composed_filter = Some(composed_filter);
            self.composed_type = composed_type;
            true
        } else {
            eprintln!("[GEFilterComposer] compose error: unsupported composition of '{}' and '{}'", current_type, other_type);
            false
        }
    }
}
// END GENERATED BODY unit.rust.filter.composer.compose

// unit_id: unit.rust.filter.composer.generate_composed_filter
// description: 根据当前已存储的滤镜参数生成组合滤镜。当前仅实现 "GreyBlur" 组合：通过创建 GEVisualEffect 并设置 MESA 模糊参数和灰度系数，借助 GERender 生成 GEMESABlurShaderFilter。
// requirements_refs: requirements://graphics_effect/files/include_ge_filter_composer_h, requirements://graphics_effect/files/src_ge_filter_composer_cpp
// BEGIN GENERATED BODY unit.rust.filter.composer.generate_composed_filter
impl GEFilterComposer {
    fn generate_composed_filter(&self) -> Option<std::sync::Arc<dyn crate::shader_filter::GEShaderFilter>> {
        use crate::shader_filter::FilterParams;
        use crate::visual_effect::{GEVisualEffect, DrawingPaintType};
        use crate::params::ParamValue;
        use crate::render::GERender;

        // Only support GreyBlur composition; check before extracting params
        if self.composed_type != "GreyBlur" {
            eprintln!("[GE_LOGE] generate_composed_filter: only GreyBlur composition is supported");
            return None;
        }

        // 从 filter_params 中获取 Grey 参数
        let grey_params = match self.filter_params.get("Grey") {
            Some(FilterParams::Grey(p)) => p,
            _ => {
                eprintln!("[GE_LOGE] generate_composed_filter: missing or invalid Grey params");
                return None;
            }
        };

        // 获取 Blur 参数: only accept KawaseBlur (not MesaBlur)
        let radius = match self.filter_params.get("Blur") {
            Some(FilterParams::KawaseBlur(p)) => p.radius,
            _ => {
                eprintln!("[GE_LOGE] generate_composed_filter: missing or invalid KawaseBlur params");
                return None;
            }
        };

        let grey_coef1 = grey_params.greyCoef1;
        let grey_coef2 = grey_params.greyCoef2;

        // 创建 GEVisualEffect 并设置参数
        let mut effect = GEVisualEffect::new(
            "MESA_BLUR",
            DrawingPaintType::Brush,
            None,
        );

        effect.set_param("MESA_BLUR_RADIUS", ParamValue::Int(radius));
        effect.set_param("MESA_BLUR_GREY_COEF_1", ParamValue::Float(grey_coef1));
        effect.set_param("MESA_BLUR_GREY_COEF_2", ParamValue::Float(grey_coef2));
        effect.set_param("OFFSET_X", ParamValue::Float(0.0));
        effect.set_param("OFFSET_Y", ParamValue::Float(0.0));
        effect.set_param("OFFSET_Z", ParamValue::Float(0.0));
        effect.set_param("OFFSET_W", ParamValue::Float(0.0));
        effect.set_param("TILE_MODE", ParamValue::Int(0));
        effect.set_param("WIDTH", ParamValue::Float(0.0));
        effect.set_param("HEIGHT", ParamValue::Float(0.0));

        // 使用 GERender 生成滤镜
        let render = GERender::new();
        match render.generate_shader_filter(&effect) {
            Some(filter) => Some(filter),
            None => {
                eprintln!("[GE_LOGE] generate_composed_filter: GERender::generate_shader_filter returned None");
                None
            }
        }
    }
}
// END GENERATED BODY unit.rust.filter.composer.generate_composed_filter

// unit_id: unit.rust.filter.composer.apply_composed_effect
// description: 将组合滤镜应用于给定画布和图像。若 composed_filter 存在，则委托其 on_process_image 方法；否则返回传入的 image（或 None）。
// requirements_refs: requirements://graphics_effect/files/include_ge_filter_composer_h, requirements://graphics_effect/files/src_ge_filter_composer_cpp
// BEGIN GENERATED BODY unit.rust.filter.composer.apply_composed_effect
impl GEFilterComposer {
    pub fn apply_composed_effect(&self, canvas: &Canvas, image: Option<Arc<Image>>, src: Rect, dst: Rect) -> Option<Arc<Image>> {
        match &self.composed_filter {
            Some(composed) => composed.on_process_image(canvas, image, src, dst),
            None => {
                eprintln!("[WARN] apply_composed_effect called without a composed filter");
                image
            }
        }
    }

    /// Returns the currently composed filter, if any.
    pub fn get_composed_filter(&self) -> Option<Arc<dyn GEShaderFilter>> {
        self.composed_filter.clone()
    }
}
// END GENERATED BODY unit.rust.filter.composer.apply_composed_effect
