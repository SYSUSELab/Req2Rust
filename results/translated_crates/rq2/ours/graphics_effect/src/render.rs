pub use crate::*;

// Render orchestration: GERender with HPS integration, draw/apply image effects, generate shader filters/effects.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicPtr;
use crate::visual_effect_container::GEVisualEffectContainer;
use crate::shader_filter::GEShaderFilter;
use crate::shader::GEShader;
use crate::external_loader::GEExternalDynamicLoader;
use crate::drawing::{Canvas, Image, Rect, SamplingOptions, Brush};
use crate::visual_effect::{GEVisualEffect, FilterType};
use crate::filter_composer::GEFilterComposer;

// External filter wrapper: holds a raw C++ pointer to a GEShaderFilter subclass
struct GEFilterExternal {
    raw: AtomicPtr<std::ffi::c_void>,
    filter_type: crate::visual_effect::FilterType,
    filter_params: crate::shader_filter::FilterParams,
}

impl GEShaderFilter for GEFilterExternal {
    fn type_name(&self) -> &str {
        "ExternalFilter"
    }

    fn on_process_image(&self, _canvas: &crate::Canvas, _image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        eprintln!("GEFilterExternal::on_process_image not implemented");
        None
    }

    fn params(&self) -> &crate::shader_filter::FilterParams {
        &self.filter_params
    }

    fn preprocess(&self, _canvas: &crate::Canvas, _src: crate::Rect, _dst: crate::Rect) {
        // external filter handles its own preprocessing
    }

    fn set_shader_filter_canvasinfo(&self, _info: &crate::params::CanvasInfo) {}
    fn set_support_headroom(&self, _headroom: f32) {}
    fn get_cache(&self) -> Option<std::sync::Arc<dyn std::any::Any>> { None }
    fn set_cache(&self, _cache: Option<std::sync::Arc<dyn std::any::Any>>) {}
}

// ---------------------------------------------------------------------------
// HpsGEImageEffectContext
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct HpsGEImageEffectContext {
    pub image: Option<Arc<Image>>,
    pub src: Rect,
    pub dst: Rect,
    pub sampling: SamplingOptions,
    pub compatible_with_hps_skip_blur: bool,
    pub alpha: f32,
    pub color_filter: Option<Arc<dyn std::any::Any>>,
    pub mask_color: u32,
    pub saturation_for_hps: f32,
    pub brightness_for_hps: f32,
}

impl Default for HpsGEImageEffectContext {
    fn default() -> Self {
        HpsGEImageEffectContext {
            image: None,
            src: Rect::default(),
            dst: Rect::default(),
            sampling: SamplingOptions::default(),
            compatible_with_hps_skip_blur: false,
            alpha: 1.0,
            color_filter: None,
            mask_color: 0,
            saturation_for_hps: 1.0,
            brightness_for_hps: 1.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Segment categorization helpers
// ---------------------------------------------------------------------------

#[derive(PartialEq)]
enum SegmentMode { GE, HPS }

struct Segment {
    mode: SegmentMode,
    start: usize,  // inclusive
    end: usize,    // inclusive
}


// EffectMode and IndexRangeInfo re-exported for public API compatibility
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EffectMode {
    GE,
    HPS,
}

#[derive(Clone, Debug)]
pub struct IndexRangeInfo {
    pub mode: EffectMode,
    pub start: usize,
    pub end: usize,
}


pub struct GERender;

impl GERender {
    pub fn new() -> Self {
        GERender
    }

    // ---------------------------------------------------------------------------
    // draw_image_effect - draw processed image to canvas
    // ---------------------------------------------------------------------------

    pub fn draw_image_effect(&self, canvas: &Canvas, container: &GEVisualEffectContainer,
        image: Option<Arc<Image>>, src: Rect, dst: Rect, sampling: SamplingOptions) {
        if image.is_none() {
            eprintln!("[GE] DrawImageEffect: input image is null");
            return;
        }
        let brush = Brush::new();
        let processed = self.apply_image_effect(canvas, container, image, src, dst, sampling)
            .expect("GERender::DrawImageEffect: apply_image_effect returned None for non-null input");
        canvas.attach_brush(&brush);
        canvas.draw_image_rect(processed.as_ref(), src, dst, SamplingOptions::default());
        canvas.detach_brush();
    }

    // ---------------------------------------------------------------------------
    // apply_image_effect - main entry: HPS path or GE-only chain
    // ---------------------------------------------------------------------------

    pub fn apply_image_effect(&self, canvas: &Canvas, container: &GEVisualEffectContainer,
        image: Option<Arc<Image>>, src: Rect, dst: Rect, sampling: SamplingOptions) -> Option<Arc<Image>> {
        if image.is_none() {
            eprintln!("[GE] ApplyImageEffect: input image is null");
            return None;
        }
        let mut current_image = image;
        let filters = container.get_filters();
        for effect in filters.iter() {
            let effect_impl = match effect.get_impl() {
                Some(imp) => imp,
                None => continue,
            };
            let filter = match self.generate_shader_filter(effect) {
                Some(f) => f,
                None => continue,
            };
            filter.set_support_headroom(effect.get_support_headroom());
            filter.set_cache(effect_impl.get_cache());
            filter.preprocess(canvas, src, dst);
            let next = crate::shader_filter::process_image(filter.as_ref(), canvas, current_image.clone(), src, dst);
            effect_impl.set_cache(filter.get_cache());
            current_image = next;
        }
        current_image
    }

    // ---------------------------------------------------------------------------
    // hps_support_effect - delegate to HpsEffectFilter
    // ---------------------------------------------------------------------------

    pub fn hps_support_effect(&self, container: &GEVisualEffectContainer, hps_filter: &crate::hps::HpsEffectFilter) -> bool {
        hps_filter.hps_support_effect_ge(container)
    }

    // ---------------------------------------------------------------------------
    // apply_hps_ge_image_effect - HPS+GE combined pipeline
    // ---------------------------------------------------------------------------

    pub fn apply_hps_image_effect(&self, canvas: &Canvas, container: &GEVisualEffectContainer, context: &HpsGEImageEffectContext, out_image: &mut Option<Arc<Image>>) -> bool {
        let brush = Brush::new();
        self.apply_hps_ge_image_effect(canvas, container, context.clone(), out_image, &brush)
    }

    pub fn apply_hps_ge_image_effect(&self, canvas: &Canvas, container: &GEVisualEffectContainer,
        mut context: HpsGEImageEffectContext, out_image: &mut Option<Arc<Image>>, brush: &Brush) -> bool {
        let image = match context.image.take() {
            Some(img) => img,
            None => {
                eprintln!("[GERender::apply_hps_ge_image_effect] image is null");
                *out_image = None;
                return false;
            }
        };
        let mut hps_filter = crate::hps::HpsEffectFilter::new(canvas);
        let filters = container.get_filters().to_vec();
        let hps_ranges = hps_filter.hps_supported_effects_index_ranges(&filters);
        if hps_ranges.is_empty() {
            return self.excute_range_empty(canvas, container, &context, out_image, brush);
        }

        let segments = Self::categorize_ranges(&hps_ranges, filters.len());
        let mut current_image = image;
        let original_image = Arc::clone(&current_image);
        let mut last_was_ge = true;
        let mut applied_blur = false;

        for seg in &segments {
            let sub_filters: Vec<_> = filters[seg.start..=seg.end].to_vec();
            match seg.mode {
                SegmentMode::GE => {
                    let partial_ctx = HpsGEImageEffectContext {
                        image: Some(current_image.clone()),
                        src: context.src,
                        dst: context.src, // use src for intermediate; final draw to dst handled later
                        sampling: context.sampling,
                        compatible_with_hps_skip_blur: false,
                        alpha: context.alpha,
                        color_filter: context.color_filter.clone(),
                        mask_color: context.mask_color,
                        saturation_for_hps: context.saturation_for_hps,
                        brightness_for_hps: context.brightness_for_hps,
                    };
                    let mut segment_out: Option<Arc<Image>> = None;
                    self.apply_ge_effects(canvas, &sub_filters, &partial_ctx, &mut segment_out);
                    if let Some(img) = segment_out.take() {
                        current_image = img;
                    }
                    last_was_ge = true;
                }
                SegmentMode::HPS => {
                    for ve in &sub_filters {
                        if let Some(impl_) = ve.get_impl() {
                            hps_filter.generate_visual_effect_from_ge(
                                &*impl_,
                                &context.src,
                                &context.dst,
                                context.saturation_for_hps,
                                context.brightness_for_hps,
                                &original_image,
                            );
                        }
                    }
                    let hps_context = crate::hps::HpsEffectContext {
                        alpha: context.alpha,
                        color_filter: context.color_filter.clone(),
                        mask_color: context.mask_color,
                    };
                    let mut hps_out: Option<Arc<Image>> = None;
                    applied_blur = hps_filter.apply_hps_effect(canvas, current_image.as_ref(), &mut hps_out, &hps_context, brush);
                    if let Some(img) = hps_out {
                        current_image = img;
                    }
                    last_was_ge = false;
                }
            }
        }

        if last_was_ge {
            canvas.attach_brush(brush);
            canvas.draw_image_rect(current_image.as_ref(), context.src, context.dst, context.sampling);
            canvas.detach_brush();
        }
        *out_image = Some(current_image);
        applied_blur
    }

    fn categorize_ranges(hps_ranges: &[(usize, usize)], ve_container_size: usize) -> Vec<Segment> {
        let mut segs = Vec::new();
        if hps_ranges.is_empty() {
            if ve_container_size > 0 {
                segs.push(Segment { mode: SegmentMode::GE, start: 0, end: ve_container_size - 1 });
            }
            return segs;
        }
        // first GE before first HPS
        let first_start = hps_ranges[0].0;
        if first_start > 0 {
            segs.push(Segment { mode: SegmentMode::GE, start: 0, end: first_start - 1 });
        }
        for i in 0..hps_ranges.len() {
            let (h_start, h_end) = hps_ranges[i];
            segs.push(Segment { mode: SegmentMode::HPS, start: h_start, end: h_end });
            // middle GE after this HPS, before next
            if i < hps_ranges.len() - 1 {
                let next_start = hps_ranges[i + 1].0;
                if h_end + 1 < next_start {
                    segs.push(Segment { mode: SegmentMode::GE, start: h_end + 1, end: next_start - 1 });
                }
            }
        }
        // last GE after last HPS
        let last_end = hps_ranges.last().unwrap().1;
        if last_end + 1 < ve_container_size {
            segs.push(Segment { mode: SegmentMode::GE, start: last_end + 1, end: ve_container_size - 1 });
        }
        segs
    }

    fn apply_ge_effects(&self, canvas: &Canvas, effects: &[Arc<GEVisualEffect>],
        context: &HpsGEImageEffectContext, out_image: &mut Option<Arc<Image>>) -> bool {
        let mut image = context.image.clone();
        // Build filter list, composing adjacent Grey+Blur when possible.
        let mut filters: Vec<(Arc<dyn GEShaderFilter>, Option<Arc<GEVisualEffect>>)> = Vec::new();
        let mut composed_any = false;
        let mut i = 0;
        while i < effects.len() {
            let effect = &effects[i];
            let effect_impl = effect.get_impl();
            if effect_impl.is_none() {
                i += 1;
                continue;
            }
            let filter_type = effect_impl.unwrap().filter_type;
            if filter_type == FilterType::Grey && i + 1 < effects.len() {
                let next_effect = &effects[i + 1];
                if let Some(next_impl) = next_effect.get_impl() {
                    let next_type = next_impl.filter_type;
                    if next_type == FilterType::KawaseBlur || next_type == FilterType::MesaBlur {
                        // try to compose
                        if let (Some(grey_filter), Some(blur_filter)) =
                            (self.generate_shader_filter(effect), self.generate_shader_filter(next_effect))
                        {
                            let mut composer = GEFilterComposer::new(grey_filter);
                            if composer.compose(blur_filter) {
                                if let Some(composed) = composer.get_composed_filter() {
                                    filters.push((composed, None));
                                    composed_any = true;
                                    i += 2;
                                    continue;
                                }
                            }
                        }
                    }
                }
            }
            // default: generate filter from single effect
            if let Some(filter) = self.generate_shader_filter(effect) {
                filters.push((filter, Some(effect.clone())));
            }
            i += 1;
        }
        // C++ ApplyGEEffects always processes all filters regardless of composition;
        // removing the erroneous early return that was present in round 17.
        // Per C++: if no composition occurred and compatibleWithHpsSkipBlur is set, return false.
        if !composed_any && context.compatible_with_hps_skip_blur {
            eprintln!("[GERender::apply_ge_effects] no composition; compatible_with_hps_skip_blur=true => abort");
            return false;
        }
        for (filter, _effect_opt) in &filters {
            image = crate::shader_filter::process_image(filter.as_ref(), canvas, image, context.src, context.dst);
        }
        *out_image = image;
        true
    }

    // ---------------------------------------------------------------------------
    // excute_range_empty - apply only GE effects (no HPS segment)
    // ---------------------------------------------------------------------------

    pub fn excute_range_empty(&self, canvas: &Canvas, container: &GEVisualEffectContainer,
        context: &HpsGEImageEffectContext, out_image: &mut Option<Arc<Image>>, brush: &Brush) -> bool {
        let filters = container.get_filters().to_vec();
        if filters.is_empty() {
            return false;
        }
        let full_ge_context = HpsGEImageEffectContext {
            image: context.image.clone(),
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
        if self.apply_ge_effects(canvas, &filters, &full_ge_context, out_image) {
            if let Some(ref img) = out_image {
                canvas.attach_brush(brush);
                canvas.draw_image_rect(img.as_ref(), context.src, context.dst, context.sampling);
                canvas.detach_brush();
                return true;
            }
        }
        false
    }

    // ---------------------------------------------------------------------------
    // generate_shader_filter - choose and build shader filter per effect type
    // ---------------------------------------------------------------------------

    pub fn generate_shader_filter(&self, effect: &GEVisualEffect) -> Option<Arc<dyn GEShaderFilter>> {
        let impl_ = effect.impl_.as_ref()?;
        let filter_type = impl_.filter_type;

        use crate::visual_effect::FilterType;
        let filter: Option<Arc<dyn GEShaderFilter>> = match filter_type {
            FilterType::KawaseBlur => {
                let params = impl_.params_map.borrow().get("KawaseBlurParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEKawaseBlurShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEKawaseBlurShaderFilter::new(&params)))
            }
            FilterType::AIBar => {
                let params = impl_.params_map.borrow().get("AIBarParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEAIBarShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEAIBarShaderFilter::new(&params)))
            }
            FilterType::ColorGradient => {
                let params = impl_.params_map.borrow().get("ColorGradientParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEColorGradientShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEColorGradientShaderFilter::new(&params)))
            }
            FilterType::Grey => {
                let params = impl_.params_map.borrow().get("GreyParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEGreyShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEGreyShaderFilter::new(&params)))
            }
            FilterType::Magnifier => {
                let params = impl_.params_map.borrow().get("MagnifierParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEMagnifierShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEMagnifierShaderFilter::new(&params)))
            }
            FilterType::WaterRipple => {
                let params = impl_.params_map.borrow().get("WaterRippleParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEWaterRippleFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEWaterRippleFilter::new(&params)))
            }
            FilterType::DisplacementDistort => {
                let params = impl_.params_map.borrow().get("DisplacementDistortParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEDisplacementDistortFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEDisplacementDistortFilter::new(&params)))
            }
            FilterType::SoundWave => {
                let params = impl_.params_map.borrow().get("SoundWaveParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GESoundWaveFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GESoundWaveFilter::new(&params)))
            }
            FilterType::BezierWarp => {
                let params = impl_.params_map.borrow().get("BezierWarpParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEBezierWarpShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEBezierWarpShaderFilter::new(&params)))
            }
            FilterType::ContentLight => {
                let params = impl_.params_map.borrow().get("ContentLightParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEContentLightFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEContentLightFilter::new(&params)))
            }
            FilterType::DirectionLight => {
                let params = impl_.params_map.borrow().get("DirectionLightParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEDirectionLightShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEDirectionLightShaderFilter::new(&params)))
            }
            FilterType::MaskTransition => {
                let params = impl_.params_map.borrow().get("MaskTransitionParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEMaskTransitionShaderFilterParams>())
                    .cloned()?;
                Some(Arc::new(crate::filters::GEMaskTransitionShaderFilter::new(&params)))
            }
            FilterType::MesaBlur | FilterType::EdgeLight | FilterType::Dispersion | FilterType::VariableRadiusBlur => {
                self.generate_ext_shader_filter(impl_, filter_type)
            }
            FilterType::LinearGradientBlur => {
                self.generate_ext_shader_filter(impl_, filter_type)
            }
            _ => None,
        };

        if let Some(filter) = filter {
            filter.set_shader_filter_canvasinfo(&effect.canvas_info.get());
            filter.set_support_headroom(effect.support_headroom.get());
            Some(filter)
        } else {
            None
        }
    }

    // ---------------------------------------------------------------------------
    // generate_ext_shader_filter - attempt to create an external filter via dynamic loader;
    // on failure fall back to constructing the local Rust filter.
    // ---------------------------------------------------------------------------

    fn generate_ext_shader_filter(
        &self,
        impl_: &crate::visual_effect::GEVisualEffectImpl,
        filter_type: crate::visual_effect::FilterType,
    ) -> Option<Arc<dyn GEShaderFilter>> {
        use crate::visual_effect::FilterType;
        let loader = crate::external_loader::get_instance();

        match filter_type {
            FilterType::MesaBlur => {
                let params = impl_.params_map.borrow().get("MesaBlurParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEMESABlurShaderFilterParams>())
                    .cloned()?;
                let ptr = loader.create_gex_object_safe(
                    FilterType::MesaBlur as u32,
                    &params,
                );
                if !ptr.is_null() {
                    Some(Arc::new(GEFilterExternal {
                        raw: AtomicPtr::new(ptr),
                        filter_type,
                        filter_params: crate::shader_filter::FilterParams::MesaBlur(params),
                    }))
                } else {
                    Some(Arc::new(crate::filters::GEMESABlurShaderFilter::new(&params)))
                }
            }
            FilterType::EdgeLight => {
                let params = impl_.params_map.borrow().get("EdgeLightParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEEdgeLightShaderFilterParams>())
                    .cloned()?;
                let ptr = loader.create_gex_object_safe(
                    FilterType::EdgeLight as u32,
                    &params,
                );
                if !ptr.is_null() {
                    Some(Arc::new(GEFilterExternal {
                        raw: AtomicPtr::new(ptr),
                        filter_type,
                        filter_params: crate::shader_filter::FilterParams::EdgeLight(params),
                    }))
                } else {
                    Some(Arc::new(crate::filters::GEEdgeLightShaderFilter::new(&params)))
                }
            }
            FilterType::Dispersion => {
                let params = impl_.params_map.borrow().get("DispersionParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEDispersionShaderFilterParams>())
                    .cloned()?;
                let ptr = loader.create_gex_object_safe(
                    FilterType::Dispersion as u32,
                    &params,
                );
                if !ptr.is_null() {
                    Some(Arc::new(GEFilterExternal {
                        raw: AtomicPtr::new(ptr),
                        filter_type,
                        filter_params: crate::shader_filter::FilterParams::Dispersion(params),
                    }))
                } else {
                    None
                }
            }
            FilterType::VariableRadiusBlur => {
                let params = impl_.params_map.borrow().get("VariableRadiusBlurParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GEVariableRadiusBlurShaderFilterParams>())
                    .cloned()?;
                let ptr = loader.create_gex_object_safe(
                    FilterType::VariableRadiusBlur as u32,
                    &params,
                );
                if !ptr.is_null() {
                    Some(Arc::new(GEFilterExternal {
                        raw: AtomicPtr::new(ptr),
                        filter_type,
                        filter_params: crate::shader_filter::FilterParams::VariableRadiusBlur(params),
                    }))
                } else {
                    Some(Arc::new(crate::filters::GEVariableRadiusBlurShaderFilter::new(&params)))
                }
            }
            FilterType::LinearGradientBlur => {
                let params = impl_.params_map.borrow().get("LinearGradientBlurParams")
                    .and_then(|b| b.downcast_ref::<crate::params::GELinearGradientBlurShaderFilterParams>())
                    .cloned()?;
                if params.isRadiusGradient {
                    let ptr = loader.create_gex_object_safe(
                        FilterType::LinearGradientBlur as u32,
                        &params,
                    );
                    if !ptr.is_null() {
                        return Some(Arc::new(GEFilterExternal {
                            raw: AtomicPtr::new(ptr),
                            filter_type,
                            filter_params: crate::shader_filter::FilterParams::LinearGradientBlur(params),
                        }));
                    }
                }
                Some(Arc::new(crate::filters::GELinearGradientBlurShaderFilter::new(&params)))
            }
            _ => {
                eprintln!("[GERender::generate_ext_shader_filter] unsupported filter type for external: {:?}", filter_type);
                None
            }
        }
    }

    // ---------------------------------------------------------------------------
    // generate_shader_effect - create shader from visual effect impl
    // ---------------------------------------------------------------------------

    pub fn generate_shader_effect(&self, impl_: &crate::visual_effect::GEVisualEffectImpl) -> Option<std::sync::Arc<dyn crate::shader::GEShader>> {
        const KEY_CONTOUR_DIAGONAL_FLOW_LIGHT_PARAMS: &str = "ContourDiagonalFlowLightParams";
        const KEY_WAVY_RIPPLE_LIGHT_PARAMS: &str = "WavyRippleLightParams";
        const KEY_AURORA_NOISE_PARAMS: &str = "AuroraNoiseParams";
        const KEY_PARTICLE_CIRCULAR_HALO_PARAMS: &str = "ParticleCircularHaloParams";
        const KEY_COLOR_GRADIENT_EFFECT_PARAMS: &str = "ColorGradientEffectParams";
        const KEY_LIGHT_CAVE_PARAMS: &str = "LightCaveParams";
        const KEY_BORDER_LIGHT_PARAMS: &str = "BorderLightParams";

        match impl_.filter_type {
            crate::visual_effect::FilterType::ContourDiagonalFlowLight => {
                let map = impl_.params_map.borrow();
                let params = map.get(KEY_CONTOUR_DIAGONAL_FLOW_LIGHT_PARAMS)?.as_ref().downcast_ref::<crate::params::GEContentDiagonalFlowLightShaderParams>()?;
                let shader = crate::shaders::GEContourDiagonalFlowLightShader::new(params.clone());
                Some(std::sync::Arc::new(shader))
            }
            crate::visual_effect::FilterType::WavyRippleLight => {
                let map = impl_.params_map.borrow();
                let params = map.get(KEY_WAVY_RIPPLE_LIGHT_PARAMS)?.as_ref().downcast_ref::<crate::params::GEWavyRippleLightShaderParams>()?;
                let shader = crate::shaders::GEWavyRippleLightShader::new(params.clone());
                Some(std::sync::Arc::new(shader))
            }
            crate::visual_effect::FilterType::AuroraNoise => {
                let map = impl_.params_map.borrow();
                let params = map.get(KEY_AURORA_NOISE_PARAMS)?.as_ref().downcast_ref::<crate::params::GEAuroraNoiseShaderParams>()?;
                let shader = crate::shaders::GEAuroraNoiseShader::new(params.clone());
                let shader: std::sync::Arc<dyn crate::shader::GEShader> = std::sync::Arc::new(shader);
                Some(shader)
            }
            crate::visual_effect::FilterType::ParticleCircularHalo => {
                let map = impl_.params_map.borrow();
                let params = map.get(KEY_PARTICLE_CIRCULAR_HALO_PARAMS)?.as_ref().downcast_ref::<crate::params::GEParticleCircularHaloShaderParams>()?;
                let shader = crate::shaders::GEParticleCircularHaloShader::new(params.clone());
                Some(std::sync::Arc::new(shader))
            }
            crate::visual_effect::FilterType::ColorGradientEffect => {
                let map = impl_.params_map.borrow();
                let params = map.get(KEY_COLOR_GRADIENT_EFFECT_PARAMS)?.as_ref().downcast_ref::<crate::params::GEXColorGradientEffectParams>()?;
                let type_val = crate::visual_effect::FilterType::ColorGradientEffect as u32;
                let loader = crate::external_loader::get_instance();
                let ptr = loader.create_gex_object_safe(
                    type_val,
                    &params,
                );
                if ptr.is_null() {
                    eprintln!("GERender: failed to create external shader for ColorGradientEffect, loader returned null");
                    None
                } else {
                    let wrapper = crate::shader::GEShaderExternal::new(ptr);
                    Some(wrapper)
                }
            }
            crate::visual_effect::FilterType::LightCave => {
                let map = impl_.params_map.borrow();
                let params = map.get(KEY_LIGHT_CAVE_PARAMS)?.as_ref().downcast_ref::<crate::params::GEXLightCaveShaderParams>()?;
                let type_val = crate::visual_effect::FilterType::LightCave as u32;
                let loader = crate::external_loader::get_instance();
                let ptr = loader.create_gex_object_safe(
                    type_val,
                    &params,
                );
                if ptr.is_null() {
                    eprintln!("GERender: failed to create external shader for LightCave, loader returned null");
                    None
                } else {
                    let wrapper = crate::shader::GEShaderExternal::new(ptr);
                    Some(wrapper)
                }
            }
            crate::visual_effect::FilterType::BorderLight => {
                let map = impl_.params_map.borrow();
                let params = map.get(KEY_BORDER_LIGHT_PARAMS)?.as_ref().downcast_ref::<crate::params::GEBorderLightShaderParams>()?;
                let shader = crate::shaders::GEBorderLightShader::new(params.clone());
                Some(std::sync::Arc::new(shader))
            }
            _ => None,
        }
    }

    pub fn draw_shader_effect(&self, canvas: &Canvas, container: &GEVisualEffectContainer, bounds: Rect) {
        let filters = container.get_filters();
        for effect in filters.iter() {
            let effect_impl = match effect.get_impl() {
                Some(imp) => imp,
                None => {
                    eprintln!("[GE] DrawShaderEffect: effect impl is null");
                    continue;
                }
            };
            let shader = match self.generate_shader_effect(&effect_impl) {
                Some(s) => s,
                None => {
                    eprintln!("[GE] DrawShaderEffect: shader is null");
                    continue;
                }
            };
            shader.set_cache(effect_impl.get_cache());
            shader.draw_shader(canvas, bounds);
            effect_impl.set_cache(shader.get_cache());
        }
    }
}
