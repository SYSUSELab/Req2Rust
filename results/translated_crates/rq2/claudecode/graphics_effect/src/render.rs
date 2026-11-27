// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Main render engine that orchestrates visual effect application.

use crate::common::*;
use crate::canvas_info::CanvasInfo;
use crate::filter_composer::GEFilterComposer;
use crate::hps_effect_filter::{HpsEffectContext, HpsEffectFilter, IndexRange};
use crate::shader::GEShader;
use crate::shader_filter::GEShaderFilter;
use crate::visual_effect::GEVisualEffect;
use crate::visual_effect_container::GEVisualEffectContainer;
use crate::visual_effect_impl::{FilterType, GEVisualEffectImpl};
use std::sync::Arc;

/// Modes for effect application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectMode {
    GE,
    HPS,
}

/// Information about a range of effects and their mode.
pub struct IndexRangeInfo {
    pub mode: EffectMode,
    pub range: IndexRange,
}

/// Context for HPS+GE image effect application.
pub struct HpsGEImageEffectContext {
    pub image: Arc<dyn Image>,
    pub src: Rect,
    pub dst: Rect,
    pub sampling: SamplingOptions,
    pub compatible_with_hps_skip_blur: bool,
    pub alpha: f32,
    pub color_filter: Option<Arc<dyn ColorFilter>>,
    pub mask_color: u32,
    pub saturation_for_hps: f32,
    pub brightness_for_hps: f32,
}

/// The main render engine. Handles both shader effects (GPU) and image effects (filter chain).
pub struct GERender;

impl GERender {
    pub fn new() -> Self {
        Self
    }

    /// Draw shader effects from a container onto a canvas.
    pub fn draw_shader_effect(
        &self,
        canvas: &mut dyn Canvas,
        ve_container: &GEVisualEffectContainer,
        bounds: &Rect,
    ) {
        for ve in ve_container.filters() {
            let ve_impl = ve.impl_ref();
            if let Some(mut shader) = self.generate_shader_effect(ve_impl) {
                shader.set_cache(ve_impl.get_cache_cloned().unwrap_or_else(|| {
                    Arc::new(std::sync::Mutex::new(()))
                }));
                shader.draw_shader(canvas, bounds);
            }
        }
    }

    /// Draw image effects from a container. The result is painted to the canvas.
    pub fn draw_image_effect(
        &self,
        canvas: &mut dyn Canvas,
        ve_container: &GEVisualEffectContainer,
        image: &Arc<dyn Image>,
        src: &Rect,
        dst: &Rect,
        sampling: &SamplingOptions,
    ) {
        if let Some(res_image) =
            self.apply_image_effect(canvas, ve_container, image, src, dst, sampling)
        {
            let mut brush = Brush::new();
            canvas.attach_brush(&mut brush);
            canvas.draw_image_rect(res_image.as_ref(), src, dst, sampling);
            canvas.detach_brush();
        }
    }

    /// Apply all image filters from a container and return the result image.
    pub fn apply_image_effect(
        &self,
        canvas: &mut dyn Canvas,
        ve_container: &GEVisualEffectContainer,
        image: &Arc<dyn Image>,
        src: &Rect,
        dst: &Rect,
        _sampling: &SamplingOptions,
    ) -> Option<Arc<dyn Image>> {
        let mut res_image = Arc::clone(image);

        for ve in ve_container.filters() {
            let ve_impl = ve.impl_ref();
            let mut shader_filter = self.generate_shader_filter(ve)?;

            shader_filter.set_support_headroom(ve.support_headroom());
            if let Some(cache) = ve_impl.get_cache_cloned() {
                shader_filter.set_cache(cache);
            }
            shader_filter.preprocess(canvas, src, dst);
            res_image = shader_filter.process_image(canvas, &res_image, src, dst)?;
        }

        Some(res_image)
    }

    /// Check if HPS supports all effects in the container.
    pub fn hps_support_effect(
        &self,
        ve_container: &GEVisualEffectContainer,
        hps_effect_filter: &HpsEffectFilter,
    ) -> bool {
        hps_effect_filter.hps_support_effect_ge(ve_container)
    }

    /// Apply effects using HPS+GE hybrid path, returning whether blur was applied.
    pub fn apply_hps_image_effect(
        &self,
        canvas: &mut dyn Canvas,
        ve_container: &GEVisualEffectContainer,
        context: &HpsGEImageEffectContext,
        out_image: &mut Option<Arc<dyn Image>>,
    ) -> bool {
        if ve_container.is_empty() {
            return false;
        }

        let mut hps_filter = HpsEffectFilter::new_with_canvas(canvas);

        if hps_filter.hps_support_effect_ge(ve_container) {
            for ve in ve_container.filters() {
                hps_filter.generate_visual_effect_from_ge(
                    ve.impl_ref(),
                    &context.src,
                    &context.dst,
                    context.saturation_for_hps,
                    context.brightness_for_hps,
                    &context.image,
                );
            }

            let hps_context = HpsEffectContext {
                alpha: context.alpha,
                color_filter: context.color_filter.clone(),
                mask_color: context.mask_color,
            };
            return hps_filter
                .apply_hps_effect(canvas, &context.image, out_image, &hps_context);
        }

        false
    }

    /// Apply HPS+GE hybrid effect with brush output.
    pub fn apply_hps_ge_image_effect(
        &self,
        canvas: &mut dyn Canvas,
        ve_container: &GEVisualEffectContainer,
        context: &HpsGEImageEffectContext,
        out_image: &mut Option<Arc<dyn Image>>,
        brush: &mut Brush,
    ) -> bool {
        if ve_container.is_empty() {
            return false;
        }

        let visual_effects = ve_container.filters();
        let mut hps_filter = HpsEffectFilter::new_with_canvas(canvas);
        let hps_ranges =
            hps_filter.hps_supported_effects_index_ranges(visual_effects);

        if hps_ranges.is_empty() {
            return self.execute_range_empty(
                canvas,
                visual_effects,
                context,
                out_image,
                brush,
            );
        }

        let index_range_infos =
            self.categorize_ranges(&hps_ranges, visual_effects.len() as i32);
        let mut res_image = Arc::clone(&context.image);
        let mut last_applied_ge = true;

        for info in &index_range_infos {
            let start = info.range[0] as usize;
            let end = info.range[1] as usize;
            let sub_effects: Vec<Arc<GEVisualEffect>> =
                visual_effects[start..=end].to_vec();

            if info.mode == EffectMode::GE {
                // Apply GE effects for this sub-range
                let partial_context = HpsGEImageEffectContext {
                    image: Arc::clone(&res_image),
                    src: context.src,
                    dst: context.src,
                    sampling: context.sampling,
                    compatible_with_hps_skip_blur: false,
                    alpha: context.alpha,
                    color_filter: context.color_filter.clone(),
                    mask_color: context.mask_color,
                    saturation_for_hps: context.saturation_for_hps,
                    brightness_for_hps: context.brightness_for_hps,
                };
                // Apply GE effects
                let mut ge_filters = Vec::new();
                self.compose_ge_effects(&sub_effects, &mut ge_filters);
                for mut filter in ge_filters {
                    res_image = filter
                        .process_image(
                            canvas,
                            &res_image,
                            &partial_context.src,
                            &partial_context.dst,
                        )
                        .unwrap_or(res_image);
                }
                last_applied_ge = true;
            } else {
                // Apply HPS effects for this sub-range
                for ve in &sub_effects {
                    hps_filter.generate_visual_effect_from_ge(
                        ve.impl_ref(),
                        &context.src,
                        &context.dst,
                        context.saturation_for_hps,
                        context.brightness_for_hps,
                        &res_image,
                    );
                }
                let hps_context = HpsEffectContext {
                    alpha: context.alpha,
                    color_filter: context.color_filter.clone(),
                    mask_color: context.mask_color,
                };
                let mut hps_out = Some(Arc::clone(&res_image));
                hps_filter.apply_hps_effect(
                    canvas,
                    &res_image,
                    &mut hps_out,
                    &hps_context,
                );
                if let Some(img) = hps_out {
                    res_image = img;
                }
                last_applied_ge = false;
            }
        }

        *out_image = Some(res_image);

        if last_applied_ge {
            self.draw_to_canvas(canvas, context, out_image, brush);
        }

        true
    }

    // ============================================================
    // Private helpers
    // ============================================================

    fn categorize_ranges(
        &self,
        hps_index_ranges: &[IndexRange],
        ve_container_size: i32,
    ) -> Vec<IndexRangeInfo> {
        let mut categorized = Vec::new();

        if hps_index_ranges.is_empty() {
            categorized.push(IndexRangeInfo {
                mode: EffectMode::GE,
                range: [0, ve_container_size - 1],
            });
            return categorized;
        }

        // GE range before first HPS range
        let start = 0;
        let end = hps_index_ranges[0][0] - 1;
        if start <= end {
            categorized.push(IndexRangeInfo {
                mode: EffectMode::GE,
                range: [start, end],
            });
        }

        for i in 0..hps_index_ranges.len() {
            categorized.push(IndexRangeInfo {
                mode: EffectMode::HPS,
                range: hps_index_ranges[i],
            });

            // Middle GE ranges between HPS ranges
            if i < hps_index_ranges.len() - 1 {
                let start = hps_index_ranges[i][1] + 1;
                let end = hps_index_ranges[i + 1][0] - 1;
                if start <= end {
                    categorized.push(IndexRangeInfo {
                        mode: EffectMode::GE,
                        range: [start, end],
                    });
                }
            }
        }

        // GE range after last HPS range
        let start = hps_index_ranges.last().unwrap()[1] + 1;
        let end = ve_container_size - 1;
        if start <= end {
            categorized.push(IndexRangeInfo {
                mode: EffectMode::GE,
                range: [start, end],
            });
        }

        categorized
    }

    fn compose_ge_effects(
        &self,
        visual_effects: &[Arc<GEVisualEffect>],
        ge_shader_filters_out: &mut Vec<GEShaderFilter>,
    ) -> bool {
        let mut any_composed = false;
        let mut filter_composer: Option<GEFilterComposer> = None;

        for ve in visual_effects {
            let mut current_filter = match self.generate_shader_filter(ve) {
                Some(f) => f,
                None => continue,
            };

            let filter_type_empty = current_filter.filter_type().is_empty();
            let params_empty = current_filter.params().is_none();

            if filter_type_empty || params_empty {
                // Current filter not composable; save any pending composed filter
                if let Some(ref mut composer) = filter_composer {
                    if let Some(composed) = composer.get_composed_filter() {
                        // Push composed filter - would need clone or transfer
                    }
                    filter_composer = None;
                }
                ge_shader_filters_out.push(current_filter);
            } else if filter_composer.is_none() {
                filter_composer = Some(GEFilterComposer::new(&current_filter));
            } else if let Some(ref mut composer) = filter_composer {
                if composer.compose(&current_filter) {
                    any_composed = true;
                    continue;
                } else {
                    // Composition failed; save composed and start new
                    if let Some(composed) = composer.get_composed_filter() {
                        // Push composed - would need clone or transfer
                    }
                    filter_composer = Some(GEFilterComposer::new(&current_filter));
                }
            }
        }

        any_composed
    }

    fn execute_range_empty(
        &self,
        canvas: &mut dyn Canvas,
        visual_effects: &[Arc<GEVisualEffect>],
        context: &HpsGEImageEffectContext,
        out_image: &mut Option<Arc<dyn Image>>,
        brush: &mut Brush,
    ) -> bool {
        if visual_effects.is_empty() {
            return false;
        }

        let full_ge_context = HpsGEImageEffectContext {
            image: Arc::clone(&context.image),
            src: context.src,
            dst: context.src,
            sampling: context.sampling,
            compatible_with_hps_skip_blur: true,
            alpha: context.alpha,
            color_filter: context.color_filter.clone(),
            mask_color: context.mask_color,
            saturation_for_hps: context.saturation_for_hps,
            brightness_for_hps: context.brightness_for_hps,
        };

        let mut ge_filters = Vec::new();
        self.compose_ge_effects(visual_effects, &mut ge_filters);

        let mut res_image = Arc::clone(&full_ge_context.image);
        for mut filter in ge_filters {
            res_image = filter
                .process_image(
                    canvas,
                    &res_image,
                    &full_ge_context.src,
                    &full_ge_context.dst,
                )
                .unwrap_or(res_image);
        }
        *out_image = Some(res_image);
        self.draw_to_canvas(canvas, context, out_image, brush);
        true
    }

    fn draw_to_canvas(
        &self,
        canvas: &mut dyn Canvas,
        context: &HpsGEImageEffectContext,
        out_image: &Option<Arc<dyn Image>>,
        brush: &mut Brush,
    ) {
        if let Some(ref img) = out_image {
            canvas.attach_brush(brush);
            canvas.draw_image_rect(
                img.as_ref(),
                &context.src,
                &context.dst,
                &context.sampling,
            );
            canvas.detach_brush();
        }
    }

    // ============================================================
    // Shader/Filter factory methods
    // ============================================================

    /// Generate a shader effect from visual effect implementation.
    pub fn generate_shader_effect(
        &self,
        ve_impl: &GEVisualEffectImpl,
    ) -> Option<GEShader> {
        let params = ve_impl.params();
        match ve_impl.filter_type() {
            FilterType::ContourDiagonalFlowLight => {
                params.content_diagonal_params.as_ref().map(|p| {
                    GEShader::new() // Would create GEContourDiagonalFlowLightShader
                })
            }
            FilterType::WavyRippleLight => {
                params.wavy_ripple_light_params.as_ref().map(|p| {
                    GEShader::new() // Would create GEWavyRippleLightShader
                })
            }
            FilterType::AuroraNoise => {
                params.aurora_noise_params.as_ref().map(|p| {
                    GEShader::new() // Would create GEAuroraNoiseShader
                })
            }
            FilterType::ParticleCircularHalo => {
                params.particle_circular_halo_params.as_ref().map(|p| {
                    GEShader::new() // Would create GEParticleCircularHaloShader
                })
            }
            FilterType::ColorGradientEffect => {
                params.color_gradient_effect_params.as_ref().map(|p| {
                    GEShader::new() // Would create GEXColorGradientEffect
                })
            }
            FilterType::LightCave => {
                params.light_cave_params.as_ref().map(|p| {
                    GEShader::new() // Would create GEXLightCaveShader
                })
            }
            FilterType::BorderLight => {
                params.border_light_params.as_ref().map(|p| {
                    GEShader::new() // Would create GEBorderLightShader
                })
            }
            _ => None,
        }
    }

    /// Generate a shader filter from a visual effect.
    pub fn generate_shader_filter(
        &self,
        ve: &GEVisualEffect,
    ) -> Option<GEShaderFilter> {
        let ve_impl = ve.impl_ref();
        let params = ve_impl.params();
        let mut filter: Option<GEShaderFilter> = None;

        match ve_impl.filter_type() {
            FilterType::KawaseBlur => {
                if let Some(ref p) = params.kawase_params {
                    filter =
                        Some(GEShaderFilter::new("KAWASE_BLUR".to_string()));
                }
            }
            FilterType::MESABlur => {
                if let Some(ref p) = params.mesa_params {
                    filter = Some(GEShaderFilter::new("MESA_BLUR".to_string()));
                }
            }
            FilterType::AIBar => {
                if let Some(ref p) = params.ai_bar_params {
                    filter = Some(GEShaderFilter::new("AIBAR".to_string()));
                }
            }
            FilterType::ColorGradient => {
                if params.color_gradient_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("COLOR_GRADIENT".to_string()));
                }
            }
            FilterType::Grey => {
                if params.grey_params.is_some() {
                    filter = Some(GEShaderFilter::new("GREY".to_string()));
                }
            }
            FilterType::LinearGradientBlur => {
                if params.linear_gradient_blur_params.is_some() {
                    filter = Some(
                        GEShaderFilter::new("LINEAR_GRADIENT_BLUR".to_string()),
                    );
                }
            }
            FilterType::Magnifier => {
                if params.magnifier_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("MAGNIFIER".to_string()));
                }
            }
            FilterType::WaterRipple => {
                if params.water_ripple_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("WATER_RIPPLE".to_string()));
                }
            }
            FilterType::DisplacementDistortFilter => {
                if params.displacement_distort_params.is_some() {
                    filter = Some(
                        GEShaderFilter::new("DISPLACEMENT_DISTORT".to_string()),
                    );
                }
            }
            FilterType::SoundWave => {
                if params.sound_wave_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("SOUND_WAVE".to_string()));
                }
            }
            FilterType::EdgeLight => {
                if params.edge_light_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("EDGE_LIGHT".to_string()));
                }
            }
            FilterType::BezierWarp => {
                if params.bezier_warp_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("BEZIER_WARP".to_string()));
                }
            }
            FilterType::Dispersion => {
                if params.dispersion_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("DISPERSION".to_string()));
                }
            }
            FilterType::ContentLight => {
                if params.content_light_params.is_some() {
                    filter =
                        Some(GEShaderFilter::new("CONTENT_LIGHT".to_string()));
                }
            }
            FilterType::DirectionLight => {
                if params.direction_light_params.is_some() {
                    filter = Some(
                        GEShaderFilter::new("DIRECTION_LIGHT".to_string()),
                    );
                }
            }
            FilterType::MaskTransition => {
                if params.mask_transition_params.is_some() {
                    filter = Some(
                        GEShaderFilter::new("MASK_TRANSITION".to_string()),
                    );
                }
            }
            FilterType::VariableRadiusBlur => {
                if params.variable_radius_blur_params.is_some() {
                    filter = Some(
                        GEShaderFilter::new("VARIABLE_RADIUS_BLUR".to_string()),
                    );
                }
            }
            _ => {}
        }

        if let Some(ref mut f) = filter {
            f.set_shader_filter_canvas_info(ve.canvas_info().clone());
            f.set_support_headroom(ve.support_headroom());
        }

        filter
    }

    /// Generate shader filters for all effects in a container.
    pub fn generate_shader_filters(
        &self,
        ve_container: &GEVisualEffectContainer,
    ) -> Vec<GEShaderFilter> {
        ve_container
            .filters()
            .iter()
            .filter_map(|ve| self.generate_shader_filter(ve))
            .collect()
    }
}

impl Default for GERender {
    fn default() -> Self {
        Self::new()
    }
}
