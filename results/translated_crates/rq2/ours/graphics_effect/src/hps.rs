pub use crate::*;

// Implements HpsEffectFilter for Hardware Pipeline Shader integration.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;

use crate::drawing::{Brush, Canvas, Image, Matrix, Rect};
use crate::system_properties;
use crate::visual_effect::{GEVisualEffect, GEVisualEffectImpl, FilterType};
use crate::params;
use crate::GEVisualEffectContainer;

// ---------------------------------------------------------------------------
// HPS effect parameter types
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub enum HpsEffectParameter {
    Mesa(HpsMesaParameter),
    Grey(HpsGreyParameter),
    GradientBlur(HpsGradientBlurParameter),
    KawaseBlur(HpsKawaseBlurParameter),
    AiBar(HpsAiBarParameter),
}

#[derive(Clone)]
pub struct HpsMesaParameter {
    pub src: Rect,
    pub dst: Rect,
    pub radius: f32,
    pub grey_coef1: f32,
    pub grey_coef2: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub offset_z: f32,
    pub offset_w: f32,
    pub tile_mode: i32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone)]
pub struct HpsGreyParameter {
    pub src: Rect,
    pub dst: Rect,
    pub grey_coef1: f32,
    pub grey_coef2: f32,
}

#[derive(Clone)]
pub struct HpsGradientBlurParameter {
    pub src: Rect,
    pub dst: Rect,
    pub blur_radius: f32,
    pub fractions: Vec<f32>,
    pub fraction_stops_count: u32,
    pub direction: i32,
    pub geo_width: f32,
    pub geo_height: f32,
    pub mat: [f32; 9],
}

#[derive(Clone)]
pub struct HpsKawaseBlurParameter {
    pub src: Rect,
    pub dst: Rect,
    pub sigma: f32,
    pub saturation: f32,
    pub brightness: f32,
}

#[derive(Clone)]
pub struct HpsAiBarParameter {
    pub src: Rect,
    pub dst: Rect,
    pub low: f32,
    pub high: f32,
    pub threshold: f32,
    pub opacity: f32,
    pub saturation: f32,
}

// ---------------------------------------------------------------------------
// HPS extension mapping and GPU extension cache
// ---------------------------------------------------------------------------

fn hps_support_extensions_map() -> &'static HashMap<FilterType, &'static str> {
    static MAP: OnceLock<HashMap<FilterType, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        m.insert(FilterType::KawaseBlur, "hps_gaussian_blur_effect");
        m.insert(FilterType::MesaBlur, "hps_mesa_blur_effect");
        m.insert(FilterType::Grey, "hps_gray_effect");
        m.insert(FilterType::AIBar, "hps_aibar_effect");
        m.insert(FilterType::LinearGradientBlur, "hps_gradient_blur_effect");
        m
    })
}

fn gpu_extension_properties() -> &'static Mutex<Vec<String>> {
    static EXTENSIONS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    EXTENSIONS.get_or_init(|| Mutex::new(Vec::new()))
}

fn is_hps_effect_enabled() -> bool {
    crate::system_properties::get_bool_system_property("persist.sys.graphic.hpsEffectEnabled", false)
}

fn hps_effect_blur_noise_factor() -> f32 {
    let s = crate::system_properties::get_event_property("persist.sys.graphic.HpsEffectBlurNoiseFactor");
    s.trim().parse::<f32>().unwrap_or(1.75)
}

fn is_effect_supported(vef: &GEVisualEffect) -> bool {
    let ve = match vef.get_impl() {
        Some(imp) => imp,
        None => return false,
    };
    let ve_type = ve.filter_type;
    let map = hps_support_extensions_map();
    let expected_ext = match map.get(&ve_type) {
        Some(e) => *e,
        None => return false,
    };
    let ext_lock = gpu_extension_properties();
    let extensions = ext_lock.lock().unwrap();
    for ext in extensions.iter() {
        if ext.as_str() != expected_ext {
            continue;
        }
        if ve_type == FilterType::LinearGradientBlur {
            let params_map = ve.params_map.borrow();
            let params = params_map.get("LinearGradientBlurParams")
                .and_then(|b| b.downcast_ref::<crate::params::GELinearGradientBlurShaderFilterParams>());
            return params.map(|p| p.isRadiusGradient).unwrap_or(false);
        }
        return true;
    }
    false
}

// ---------------------------------------------------------------------------
// HpsEffectFilter
// ---------------------------------------------------------------------------

pub struct HpsEffectFilter {
    pub effects: Vec<HpsEffectParameter>,
    pub is_blur: bool,
    pub upscale_matrix: Matrix,
}

impl HpsEffectFilter {
    pub fn new(_canvas: &Canvas) -> Self {
        // Populate GPU extension cache once per process; matches C++ thread-local cache init.
        let ext_lock = gpu_extension_properties();
        let mut ext = ext_lock.lock().unwrap();
        if ext.is_empty() {
            if let Some(gpu) = _canvas.get_gpu_context() {
                let props = gpu.get_hps_effect_support();
                // C++ size limit check: if size > 1000, clear and push "InitFailed"
                if props.len() > 1000 {
                    ext.clear();
                    ext.push("InitFailed".to_string());
                } else {
                    *ext = props;
                }
                // if after populating, ext is still empty, insert "InitFinish" sentinel
                if ext.is_empty() {
                    ext.push("InitFinish".to_string());
                }
            }
        }
        drop(ext);
        HpsEffectFilter {
            effects: Vec::new(),
            is_blur: false,
            upscale_matrix: Matrix::identity(),
        }
    }

    pub fn hps_support_effect_ge(&self, container: &GEVisualEffectContainer) -> bool {
        if !is_hps_effect_enabled() {
            return false;
        }
        if container.filter_vec.is_empty() {
            return true;
        }
        for effect in &container.filter_vec {
            if !is_effect_supported(effect) {
                return false;
            }
        }
        true
    }

    pub fn hps_supported_effects_index_ranges(&self, filters: &[std::sync::Arc<GEVisualEffect>]) -> Vec<(usize, usize)> {
        let mut ranges = Vec::new();
        if !is_hps_effect_enabled() {
            return ranges;
        }
        let mut supported_indices = Vec::new();
        for (i, vef) in filters.iter().enumerate() {
            if is_effect_supported(vef) {
                supported_indices.push(i);
            }
        }
        if supported_indices.is_empty() {
            return ranges;
        }
        let mut start = supported_indices[0];
        let mut end = start;
        for &idx in &supported_indices[1..] {
            if idx == end + 1 {
                end = idx;
            } else {
                ranges.push((start, end));
                start = idx;
                end = idx;
            }
        }
        ranges.push((start, end));
        ranges
    }

    pub fn generate_visual_effect_from_ge(
        &mut self,
        ve: &GEVisualEffectImpl,
        src: &Rect,
        dst: &Rect,
        saturation_for_hps: f32,
        brightness_for_hps: f32,
        image: &Image,
    ) {
        match ve.filter_type {
            FilterType::MesaBlur => {
                if let Some(params) = ve.params_map.borrow()
                    .get("MesaBlurParams")
                    .and_then(|b| b.downcast_ref::<params::GEMESABlurShaderFilterParams>().map(|p| p.clone()))
                {
                    self.is_blur = true;
                    self.generate_mesa_blur_effect(&params, src, dst);
                }
            }
            FilterType::KawaseBlur => {
                if let Some(params) = ve.params_map.borrow()
                    .get("KawaseBlurParams")
                    .and_then(|b| b.downcast_ref::<params::GEKawaseBlurShaderFilterParams>().map(|p| p.clone()))
                {
                    self.is_blur = true;
                    self.generate_kawase_blur_effect(&params, src, dst, saturation_for_hps, brightness_for_hps);
                }
            }
            FilterType::Grey => {
                if let Some(params) = ve.params_map.borrow()
                    .get("GreyParams")
                    .and_then(|b| b.downcast_ref::<params::GEGreyShaderFilterParams>().map(|p| p.clone()))
                {
                    self.generate_grey_effect(&params, src, dst);
                }
            }
            FilterType::AIBar => {
                if let Some(params) = ve.params_map.borrow()
                    .get("AIBarParams")
                    .and_then(|b| b.downcast_ref::<params::GEAIBarShaderFilterParams>().map(|p| p.clone()))
                {
                    self.generate_ai_bar_effect(&params, src, dst);
                }
            }
            FilterType::LinearGradientBlur => {
                if let Some(params) = ve.params_map.borrow()
                    .get("LinearGradientBlurParams")
                    .and_then(|b| b.downcast_ref::<params::GELinearGradientBlurShaderFilterParams>().map(|p| p.clone()))
                {
                    self.generate_gradient_blur_effect(&params, src, dst, image);
                }
            }
            _ => {}
        }
    }

    fn generate_mesa_blur_effect(&mut self, params: &params::GEMESABlurShaderFilterParams, src: &Rect, dst: &Rect) {
        if (params.radius as f32) < 1e-6 {
            eprintln!("HpsEffectFilter::GenerateMesaBlurEffect radius is zero");
            return;
        }
        let mesa = HpsMesaParameter {
            src: *src,
            dst: *dst,
            radius: params.radius as f32,
            grey_coef1: params.greyCoef1,
            grey_coef2: params.greyCoef2,
            offset_x: params.offsetX,
            offset_y: params.offsetY,
            offset_z: params.offsetZ,
            offset_w: params.offsetW,
            tile_mode: params.tileMode,
            width: params.width,
            height: params.height,
        };
        self.effects.push(HpsEffectParameter::Mesa(mesa));
    }

    fn generate_kawase_blur_effect(&mut self, params: &params::GEKawaseBlurShaderFilterParams, src: &Rect, dst: &Rect,
                                   saturation: f32, brightness: f32) {
        if (params.radius as f32).abs() < 1e-6 {
            eprintln!("HpsEffectFilter::GenerateKawaseBlurEffect radius is zero");
            return;
        }
        let kawase = HpsKawaseBlurParameter {
            src: *src,
            dst: *dst,
            sigma: params.radius as f32,
            saturation,
            brightness,
        };
        self.effects.push(HpsEffectParameter::KawaseBlur(kawase));
    }

    fn generate_grey_effect(&mut self, params: &params::GEGreyShaderFilterParams, src: &Rect, dst: &Rect) {
        let grey = HpsGreyParameter {
            src: *src,
            dst: *dst,
            grey_coef1: params.greyCoef1,
            grey_coef2: params.greyCoef2,
        };
        self.effects.push(HpsEffectParameter::Grey(grey));
    }

    fn generate_ai_bar_effect(&mut self, params: &params::GEAIBarShaderFilterParams, src: &Rect, dst: &Rect) {
        let ai = HpsAiBarParameter {
            src: *src,
            dst: *dst,
            low: params.aiBarLow,
            high: params.aiBarHigh,
            threshold: params.aiBarThreshold,
            opacity: params.aiBarOpacity,
            saturation: params.aiBarSaturation,
        };
        self.effects.push(HpsEffectParameter::AiBar(ai));
    }

    fn generate_gradient_blur_effect(&mut self, params: &params::GELinearGradientBlurShaderFilterParams,
                                     src: &Rect, dst: &Rect, image: &Image) {
        if params.blurRadius < 1e-6 {
            eprintln!("HpsEffectFilter::GenerateGradientBlurEffect blurRadius is zero");
            return;
        }
        let mut gra_fractions = Vec::new();
        let fraction_stops_count = params.fractionStops.len() as u32;
        for &(stop, _color) in &params.fractionStops {
            gra_fractions.push(stop);
            gra_fractions.push(_color);
        }
        let mut mat = params.mat;
        if params.isOffscreenCanvas {
            mat.post_translate(-params.tranX, -params.tranY);
        }
        let geo_width = params.geoWidth;
        let geo_height = params.geoHeight;
        let image_w = image.width as f32;
        let image_h = image.height as f32;
        if geo_width != image_w && geo_height != image_h {
            let sx = if image_w > 0.0 { image_h / image_w } else { 1.0 };
            let sy = if image_h > 0.0 { image_w / image_h } else { 1.0 };
            mat.pre_scale(sx, sy);
        }
        let mut gra_mat = [0.0f32; 9];
        for i in 0..9 {
            gra_mat[i] = mat.vals[i];
        }
        let grad = HpsGradientBlurParameter {
            src: *src,
            dst: *dst,
            blur_radius: params.blurRadius,
            fractions: gra_fractions,
            fraction_stops_count,
            direction: params.direction,
            geo_width,
            geo_height,
            mat: gra_mat,
        };
        self.effects.push(HpsEffectParameter::GradientBlur(grad));
    }

    pub fn apply_hps_effect(
        &mut self,
        canvas: &Canvas,
        image: &Image,
        out_image: &mut Option<std::sync::Arc<Image>>,
        context: &HpsEffectContext,
        brush: &Brush,
    ) -> bool {
        if self.effects.is_empty() {
            eprintln!("HpsEffectFilter::ApplyHpsEffect effects is empty");
            return false;
        }
        if image.width() <= 0 || image.height() <= 0 {
            eprintln!("HpsEffectFilter::ApplyHpsEffect image size is zero");
            return false;
        }
        if self.is_blur {
            self.is_blur = false;
            return self.apply_hps_small_canvas(canvas, image, out_image, context, brush);
        }
        self.apply_hps_full_canvas(canvas, image, out_image, context, brush)
    }

    fn apply_hps_small_canvas(
        &mut self,
        _canvas: &Canvas,
        _image: &Image,
        _out_image: &mut Option<std::sync::Arc<Image>>,
        _context: &HpsEffectContext,
        _brush: &Brush,
    ) -> bool {
        // TODO: Replace with real OHOS HPS runtime rendering when drawing backend is integrated.
        // - get surface from canvas
        // - calc blurred image dimension from blur params
        // - create offscreen surface, render HPS effects with DrawImageEffectHPS
        // - apply mask color filter
        // - get image snapshot, upscale with noise shader, draw to canvas
        eprintln!("HpsEffectFilter::ApplyHpsSmallCanvas not implemented (stub)");
        false
    }

    fn apply_hps_full_canvas(
        &mut self,
        _canvas: &Canvas,
        _image: &Image,
        _out_image: &mut Option<std::sync::Arc<Image>>,
        _context: &HpsEffectContext,
        _brush: &Brush,
    ) -> bool {
        // TODO: Replace with real OHOS HPS runtime full canvas rendering when drawing backend is integrated.
        eprintln!("HpsEffectFilter::ApplyHpsFullCanvas not implemented (stub)");
        false
    }
}

// ---------------------------------------------------------------------------
// HpsEffectContext
// ---------------------------------------------------------------------------

pub struct HpsEffectContext {
    pub alpha: f32,
    pub color_filter: Option<std::sync::Arc<dyn std::any::Any>>, // placeholder for ColorFilter
    pub mask_color: u32,
}

impl HpsEffectContext {
    pub fn new() -> Self {
        HpsEffectContext {
            alpha: 1.0,
            color_filter: None,
            mask_color: 0,
        }
    }
}
