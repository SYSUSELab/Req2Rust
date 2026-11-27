// Copyright (c) 2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Composes compatible shader filters together for optimized rendering.

use crate::common::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Composes multiple compatible filters into a single optimized filter.
pub struct GEFilterComposer {
    composed_filter: Option<Box<GEShaderFilter>>,
    composed_type: String,
    filter_params: HashMap<String, Option<FilterParams>>,
    /// Set of known composable effect combinations (e.g., "GreyBlur").
    composed_effects: HashSet<String>,
}

impl GEFilterComposer {
    pub fn new(shader_filter: &GEShaderFilter) -> Self {
        let mut composer = Self {
            composed_filter: None,
            composed_type: String::new(),
            filter_params: HashMap::new(),
            composed_effects: HashSet::new(),
        };
        composer.composed_effects.insert("GreyBlur".to_string());
        composer
    }

    /// Try to compose `other` into the current composed filter.
    /// Returns true if composition succeeded (other was absorbed).
    pub fn compose(&mut self, other: &GEShaderFilter) -> bool {
        let other_type = other.filter_type().to_string();
        if other_type.is_empty() || other.params().is_none() {
            return false;
        }

        let candidate = format!("{}{}", self.composed_type, other_type);
        if self.composed_effects.contains(&candidate) {
            self.composed_type = candidate;
            self.filter_params
                .insert(other_type, other.params().cloned());
            return true;
        }

        // Try reverse order
        let candidate_rev = format!("{}{}", other_type, self.composed_type);
        if self.composed_effects.contains(&candidate_rev) {
            self.composed_type = candidate_rev;
            self.filter_params
                .insert(other_type, other.params().cloned());
            return true;
        }

        false
    }

    /// Apply the composed effect to an image.
    pub fn apply_composed_effect(
        &mut self,
        canvas: &mut dyn Canvas,
        image: &Arc<dyn Image>,
        src: &Rect,
        dst: &Rect,
    ) -> Option<Arc<dyn Image>> {
        if let Some(ref mut filter) = self.composed_filter {
            filter.process_image(canvas, image, src, dst)
        } else {
            Some(Arc::clone(image))
        }
    }

    /// Get the composed filter, creating it if necessary.
    pub fn get_composed_filter(&mut self) -> Option<&GEShaderFilter> {
        if self.composed_filter.is_none() && !self.composed_type.is_empty() {
            self.composed_filter = self.generate_composed_filter();
        }
        self.composed_filter.as_deref()
    }

    /// Generate the composed filter from the accumulated params.
    fn generate_composed_filter(&self) -> Option<Box<GEShaderFilter>> {
        match self.composed_type.as_str() {
            "GreyBlur" => {
                // Create a combined Grey+Blur filter
                None
            }
            _ => None,
        }
    }
}
