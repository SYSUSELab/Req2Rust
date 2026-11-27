// Copyright (c) 2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// HPS (Hardware Platform Service) effect filter integration.
// Converts GE effects to HPS native effects for GPU-accelerated rendering.

use crate::common::*;
use crate::params::*;
use crate::visual_effect::GEVisualEffect;
use crate::visual_effect_container::GEVisualEffectContainer;
use crate::visual_effect_impl::{FilterType, GEVisualEffectImpl};
use std::sync::Arc;

pub type IndexRange = [i32; 2];

/// Context for HPS effect rendering.
pub struct HpsEffectContext {
    pub alpha: f32,
    pub color_filter: Option<Arc<dyn ColorFilter>>,
    pub mask_color: u32,
}

/// Manages HPS-accelerated effects that replace GE software effects.
pub struct HpsEffectFilter {
    hps_effects: Vec<Arc<dyn HpsEffectParameter>>,
    is_blur: bool,
    upscale_matrix: Matrix,
}

impl HpsEffectFilter {
    pub fn new() -> Self {
        Self {
            hps_effects: Vec::new(),
            is_blur: false,
            upscale_matrix: Matrix::identity(),
        }
    }

    pub fn new_with_canvas(_canvas: &dyn Canvas) -> Self {
        Self::new()
    }

    /// Check if all effects in the container are HPS-supported.
    pub fn hps_support_effect_ge(&self, ve_container: &GEVisualEffectContainer) -> bool {
        if ve_container.is_empty() {
            return false;
        }
        for ve in ve_container.filters() {
            if !self.is_effect_supported(ve) {
                return false;
            }
        }
        true
    }

    /// Get index ranges of HPS-supported effects within the filter list.
    pub fn hps_supported_effects_index_ranges(
        &self,
        visual_effects: &[Arc<GEVisualEffect>],
    ) -> Vec<IndexRange> {
        let mut ranges = Vec::new();
        let mut i = 0;
        while i < visual_effects.len() {
            if self.is_effect_supported(&visual_effects[i]) {
                let start = i as i32;
                while i < visual_effects.len()
                    && self.is_effect_supported(&visual_effects[i])
                {
                    i += 1;
                }
                ranges.push([start, i as i32 - 1]);
            } else {
                i += 1;
            }
        }
        ranges
    }

    /// Generate HPS visual effect parameters from a GE effect.
    pub fn generate_visual_effect_from_ge(
        &mut self,
        ve_impl: &GEVisualEffectImpl,
        src: &Rect,
        dst: &Rect,
        saturation_for_hps: f32,
        brightness_for_hps: f32,
        image: &Arc<dyn Image>,
    ) {
        let params = ve_impl.params();
        match ve_impl.filter_type() {
            FilterType::MESABlur => {
                if let Some(ref mesa_params) = params.mesa_params {
                    self.generate_mesa_blur_effect(mesa_params, src, dst);
                }
            }
            FilterType::KawaseBlur => {
                if let Some(ref kawase_params) = params.kawase_params {
                    self.generate_kawase_blur_effect(
                        kawase_params,
                        src,
                        dst,
                        saturation_for_hps,
                        brightness_for_hps,
                    );
                }
            }
            FilterType::Grey => {
                if let Some(ref grey_params) = params.grey_params {
                    self.generate_grey_effect(grey_params, src, dst);
                }
            }
            FilterType::AIBar => {
                if let Some(ref ai_bar_params) = params.ai_bar_params {
                    self.generate_ai_bar_effect(ai_bar_params, src, dst);
                }
            }
            FilterType::LinearGradientBlur => {
                if let Some(ref lg_params) = params.linear_gradient_blur_params {
                    self.generate_gradient_blur_effect(lg_params, src, dst, image);
                }
            }
            _ => {}
        }
    }

    /// Apply accumulated HPS effects to produce the output image.
    pub fn apply_hps_effect(
        &mut self,
        canvas: &mut dyn Canvas,
        image: &Arc<dyn Image>,
        out_image: &mut Option<Arc<dyn Image>>,
        hps_context: &HpsEffectContext,
    ) -> bool {
        // In a real implementation, this would dispatch to the HPS GPU pipeline.
        // For now, return false indicating HPS was not applied (fallback to GE).
        *out_image = Some(Arc::clone(image));
        false
    }

    // ============================================================
    // Private: effect generators
    // ============================================================

    fn is_effect_supported(&self, ve: &GEVisualEffect) -> bool {
        let ft = ve.impl_ref().filter_type();
        matches!(
            ft,
            FilterType::KawaseBlur
                | FilterType::MESABlur
                | FilterType::Grey
                | FilterType::AIBar
                | FilterType::LinearGradientBlur
        )
    }

    fn generate_mesa_blur_effect(
        &mut self,
        params: &GEMESABlurShaderFilterParams,
        _src: &Rect,
        _dst: &Rect,
    ) {
        self.is_blur = true;
        // Would create HpsMESABlurParameter from params
    }

    fn generate_kawase_blur_effect(
        &mut self,
        params: &GEKawaseBlurShaderFilterParams,
        _src: &Rect,
        _dst: &Rect,
        _saturation: f32,
        _brightness: f32,
    ) {
        self.is_blur = true;
        // Would create HpsKawaseBlurParameter from params
    }

    fn generate_grey_effect(
        &mut self,
        params: &GEGreyShaderFilterParams,
        _src: &Rect,
        _dst: &Rect,
    ) {
        // Would create HpsGreyParameter from params
    }

    fn generate_ai_bar_effect(
        &mut self,
        params: &GEAIBarShaderFilterParams,
        _src: &Rect,
        _dst: &Rect,
    ) {
        // Would create HpsAIBarParameter from params
    }

    fn generate_gradient_blur_effect(
        &mut self,
        params: &GELinearGradientBlurShaderFilterParams,
        _src: &Rect,
        _dst: &Rect,
        _image: &Arc<dyn Image>,
    ) {
        self.is_blur = true;
        // Would create HpsGradientBlurParameter from params
    }

    fn apply_hps_small_canvas(
        &self,
        _canvas: &mut dyn Canvas,
        _image: &Arc<dyn Image>,
        _out_image: &mut Option<Arc<dyn Image>>,
        _hps_context: &HpsEffectContext,
    ) -> bool {
        false
    }

    fn init_up_effect(&self) -> bool {
        true
    }

    fn draw_image_with_hps(
        &self,
        _canvas: &mut dyn Canvas,
        _image_cache: &Arc<dyn Image>,
        _out_image: &mut Option<Arc<dyn Image>>,
        _dst: &Rect,
        _hps_context: &HpsEffectContext,
    ) -> bool {
        false
    }
}
