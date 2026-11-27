// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Base class for shader filters that process images.

use crate::common::*;
use crate::canvas_info::*;
use crate::params::*;
use std::any::Any;
use std::sync::{Arc, Mutex};

/// Variant type for filter-specific parameters, mirroring the C++ FilterParams type.
#[derive(Debug, Clone)]
pub enum FilterParams {
    AIBar(GEAIBarShaderFilterParams),
    WaterRipple(GEWaterRippleFilterParams),
    Grey(GEGreyShaderFilterParams),
    KawaseBlur(GEKawaseBlurShaderFilterParams),
    MESABlur(GEMESABlurShaderFilterParams),
    LinearGradientBlur(GELinearGradientBlurShaderFilterParams),
    Magnifier(GEMagnifierShaderFilterParams),
}

/// Base struct for shader filters that process images.
/// Subclasses override on_process_image() to implement specific effects.
pub struct GEShaderFilter {
    pub(crate) canvas_info: CanvasInfo,
    pub(crate) support_headroom: f32,
    pub(crate) hash: u32,
    pub(crate) cache_any_ptr: Option<Arc<Mutex<dyn Any + Send>>>,
    pub(crate) params: Option<FilterParams>,
    pub(crate) filter_type: String,
}

impl GEShaderFilter {
    pub fn new(filter_type: String) -> Self {
        Self {
            canvas_info: CanvasInfo::default(),
            support_headroom: 0.0,
            hash: 0,
            cache_any_ptr: None,
            params: None,
            filter_type,
        }
    }

    /// Process an image through this filter. This is the main entry point.
    /// Subclasses should override on_process_image() instead.
    pub fn process_image(
        &mut self,
        canvas: &mut dyn Canvas,
        image: &Arc<dyn Image>,
        src: &Rect,
        dst: &Rect,
    ) -> Option<Arc<dyn Image>> {
        self.on_process_image(canvas, image, src, dst)
    }

    /// Override point for subclasses. Returns the filtered image.
    pub fn on_process_image(
        &mut self,
        _canvas: &mut dyn Canvas,
        image: &Arc<dyn Image>,
        _src: &Rect,
        _dst: &Rect,
    ) -> Option<Arc<dyn Image>> {
        // Default: return image unchanged
        Some(Arc::clone(image))
    }

    /// Preprocessing hook called before image processing.
    pub fn preprocess(&mut self, _canvas: &mut dyn Canvas, _src: &Rect, _dst: &Rect) {}

    /// Get the hash identifier.
    pub fn hash(&self) -> u32 {
        self.hash
    }

    /// Get the filter type string.
    pub fn filter_type(&self) -> &str {
        &self.filter_type
    }

    /// Get mutable reference to filter params.
    pub fn params_mut(&mut self) -> Option<&mut FilterParams> {
        self.params.as_mut()
    }

    /// Get reference to filter params.
    pub fn params(&self) -> Option<&FilterParams> {
        self.params.as_ref()
    }

    /// Set filter params.
    pub fn set_params(&mut self, params: FilterParams) {
        self.params = Some(params);
    }

    /// Set canvas info for this filter.
    pub fn set_shader_filter_canvas_info(&mut self, canvas_info: CanvasInfo) {
        self.canvas_info = canvas_info;
    }

    /// Set support headroom.
    pub fn set_support_headroom(&mut self, headroom: f32) {
        self.support_headroom = headroom;
    }

    /// Set cache data.
    pub fn set_cache(&mut self, cache_data: Arc<Mutex<dyn Any + Send>>) {
        self.cache_any_ptr = Some(cache_data);
    }

    /// Get cache data.
    pub fn get_cache(&self) -> Option<&Arc<Mutex<dyn Any + Send>>> {
        self.cache_any_ptr.as_ref()
    }

    /// Get canvas info.
    pub fn canvas_info(&self) -> &CanvasInfo {
        &self.canvas_info
    }
}

impl std::fmt::Debug for GEShaderFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GEShaderFilter")
            .field("filter_type", &self.filter_type)
            .field("hash", &self.hash)
            .field("support_headroom", &self.support_headroom)
            .finish()
    }
}
