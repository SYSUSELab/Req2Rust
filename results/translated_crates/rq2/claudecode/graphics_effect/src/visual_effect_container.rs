// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0

use crate::common::*;
use crate::canvas_info::CanvasInfo;
use crate::visual_effect::GEVisualEffect;
use std::sync::Arc;

/// Container holding a chain of visual effects to be applied in sequence.
pub struct GEVisualEffectContainer {
    filter_vec: Vec<Arc<GEVisualEffect>>,
}

impl GEVisualEffectContainer {
    pub fn new() -> Self {
        Self {
            filter_vec: Vec::new(),
        }
    }

    /// Add a visual effect to the end of the filter chain.
    pub fn add_to_chained_filter(&mut self, visual_effect: Arc<GEVisualEffect>) {
        self.filter_vec.push(visual_effect);
    }

    /// Get all filters in the container.
    pub fn filters(&self) -> &[Arc<GEVisualEffect>] {
        &self.filter_vec
    }

    /// Number of filters.
    pub fn len(&self) -> usize {
        self.filter_vec.len()
    }

    /// True if no filters.
    pub fn is_empty(&self) -> bool {
        self.filter_vec.is_empty()
    }

    /// Look up a filter by name.
    pub fn get_visual_effect(&self, name: &str) -> Option<&Arc<GEVisualEffect>> {
        self.filter_vec.iter().find(|ve| ve.name() == name)
    }

    /// Update cache data from another container's effects.
    pub fn update_cache_data_from(&mut self, other: &GEVisualEffectContainer) {
        // Cache transfer logic
    }

    /// Set geometry information from a canvas.
    pub fn set_geometry(&mut self, _canvas: &dyn Canvas, geo_width: f32, geo_height: f32) {
        for ve in &self.filter_vec {
            // Update canvas info for each effect
        }
    }

    /// Set display headroom for all effects.
    pub fn set_display_headroom(&mut self, headroom: f32) {
        // In the C++ code this is set on individual effects, handled externally
    }
}

impl Default for GEVisualEffectContainer {
    fn default() -> Self {
        Self::new()
    }
}
