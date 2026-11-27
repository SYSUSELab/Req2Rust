pub use crate::*;

// Manages an ordered list of GEVisualEffect instances; supports chaining, cache propagation, geometry and headroom broadcasting.

use std::sync::Arc;
use crate::visual_effect::GEVisualEffect;
use crate::params::CanvasInfo;


// unit_id: unit.rust.visual.effect.container.struct
// description: 定义 GEVisualEffectContainer 结构体，维护一个有序的视觉特效列表。所有容器行为由 impl 块的函数单元承载。
// requirements_refs: requirements://graphics_effect/files/include_ge_visual_effect_container_h
// BEGIN GENERATED BODY unit.rust.visual.effect.container.struct
pub struct GEVisualEffectContainer {
    pub filter_vec: Vec<std::sync::Arc<crate::visual_effect::GEVisualEffect>>,
}
// END GENERATED BODY unit.rust.visual.effect.container.struct

// unit_id: unit.rust.visual.effect.container.new
// description: 创建空的 GEVisualEffectContainer 实例。
// requirements_refs: requirements://graphics_effect/files/include_ge_visual_effect_container_h
// BEGIN GENERATED BODY unit.rust.visual.effect.container.new
impl GEVisualEffectContainer {
    pub fn new() -> Self {
        GEVisualEffectContainer {
            filter_vec: Vec::new(),
        }
    }

    pub fn get_filters(&self) -> &[std::sync::Arc<crate::visual_effect::GEVisualEffect>] {
        &self.filter_vec
    }
}
// END GENERATED BODY unit.rust.visual.effect.container.new

// unit_id: unit.rust.visual.effect.container.get_effect_by_name
// description: 内部辅助方法：按名称线性搜索 filter_vec，返回第一个匹配的非空效果；若无匹配返回 None。供 update_cache_data_from 调用。
// BEGIN GENERATED BODY unit.rust.visual.effect.container.get_effect_by_name
impl GEVisualEffectContainer {
    fn get_effect_by_name(&self, name: &str) -> Option<std::sync::Arc<crate::visual_effect::GEVisualEffect>> {
        self.filter_vec.iter().find(|e| e.get_name() == name).cloned()
    }
}
// END GENERATED BODY unit.rust.visual.effect.container.get_effect_by_name

impl GEVisualEffectContainer {
    pub fn get_ge_visual_effect(&self, name: &str) -> Option<std::sync::Arc<crate::visual_effect::GEVisualEffect>> {
        self.get_effect_by_name(name)
    }
}

// unit_id: unit.rust.visual.effect.container.add_to_chained_filter
// description: 将一个视觉特效添加到容器末尾，保持插入顺序。通过 Arc 保证非空，记录效果名称。
// requirements_refs: requirements://graphics_effect/interfaces/if_include_ge_visual_effect_container_h_function_ge_export_addtochainedfilter_29
// BEGIN GENERATED BODY unit.rust.visual.effect.container.add_to_chained_filter
impl GEVisualEffectContainer {
    pub fn add_to_chained_filter(&mut self, effect: Arc<GEVisualEffect>) {
        eprintln!("AddToChainedFilter name:{}", effect.get_name());
        self.filter_vec.push(effect);
    }
}
// END GENERATED BODY unit.rust.visual.effect.container.add_to_chained_filter

// unit_id: unit.rust.visual.effect.container.update_cache_data_from
// description: 从另一个 source 容器同步缓存数据：通过匹配效果名称，将 source 中效果的缓存指针复制到自身对应的效果中；若 source 为空或效果无实现则静默跳过。
// calls: unit.rust.visual.effect.container.get_effect_by_name
// requirements_refs: requirements://graphics_effect/interfaces/if_include_ge_visual_effect_container_h_function_ge_export_updatecachedatafrom_36
// BEGIN GENERATED BODY unit.rust.visual.effect.container.update_cache_data_from
impl GEVisualEffectContainer {
    pub fn update_cache_data_from(&mut self, source: &GEVisualEffectContainer) {
        for source_effect in &source.filter_vec {
            let name = source_effect.get_name();
            if let Some(target) = self.get_effect_by_name(name) {
                if let Some(source_impl) = source_effect.get_impl() {
                    if let Some(target_impl) = target.get_impl() {
                        target_impl.set_cache(source_impl.get_cache());
                    }
                }
            }
        }
    }
}
// END GENERATED BODY unit.rust.visual.effect.container.update_cache_data_from

// unit_id: unit.rust.visual.effect.container.set_geometry
// description: 从 canvas 和尺寸计算 CanvasInfo，并广播给容器中所有非空效果。
// requirements_refs: requirements://graphics_effect/files/src_ge_visual_effect_container_cpp
// BEGIN GENERATED BODY unit.rust.visual.effect.container.set_geometry
impl GEVisualEffectContainer {
    pub fn set_geometry(&self, canvas: &Canvas, geo_width: f32, geo_height: f32) {
        let clip = canvas.get_device_clip_bounds();
        let left = clip.left;
        let top = clip.top;
        let width = geo_width.ceil();
        let height = geo_height.ceil();
        let mat = canvas.get_total_matrix();
        let canvas_info = crate::params::CanvasInfo {
            geoWidth: width,
            geoHeight: height,
            tranX: left,
            tranY: top,
            mat,
        };
        for effect in &self.filter_vec {
            effect.set_canvas_info(canvas_info.clone());
        }
    }
}
// END GENERATED BODY unit.rust.visual.effect.container.set_geometry

// unit_id: unit.rust.visual.effect.container.set_display_headroom
// description: 将给定的 headroom 值广播到容器中所有非空效果，用于后续渲染决策。
// requirements_refs: requirements://graphics_effect/files/src_ge_visual_effect_container_cpp
// BEGIN GENERATED BODY unit.rust.visual.effect.container.set_display_headroom
impl GEVisualEffectContainer {
    pub fn set_display_headroom(&self, headroom: f32) {
        for effect in &self.filter_vec {
            effect.set_support_headroom(headroom);
        }
    }
}
// END GENERATED BODY unit.rust.visual.effect.container.set_display_headroom
