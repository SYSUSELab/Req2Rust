// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Public API for visual effects. Wraps GEVisualEffectImpl.

use crate::common::*;
use crate::canvas_info::*;
use crate::params::*;
use crate::shader_mask::GEShaderMask;
use crate::visual_effect_impl::*;

use std::sync::Arc;

/// The public visual effect type. Users create instances by name,
/// set parameters, and add them to a GEVisualEffectContainer.
pub struct GEVisualEffect {
    visual_effect_name: String,
    paint_type: DrawingPaintType,
    visual_effect_impl: GEVisualEffectImpl,
    canvas_info: CanvasInfo,
    support_headroom: f32,
}

impl GEVisualEffect {
    /// Create a new visual effect by name.
    pub fn new(
        name: &str,
        paint_type: DrawingPaintType,
        canvas_info: Option<CanvasInfo>,
    ) -> Self {
        Self {
            visual_effect_name: name.to_string(),
            paint_type,
            visual_effect_impl: GEVisualEffectImpl::new(name),
            canvas_info: canvas_info.unwrap_or_default(),
            support_headroom: 0.0,
        }
    }

    pub fn new_with_defaults(name: &str) -> Self {
        Self::new(name, DrawingPaintType::default(), None)
    }

    // ============================================================
    // SetParam overloads - delegate to impl
    // ============================================================

    pub fn set_param_i32(&mut self, tag: &str, param: i32) {
        self.visual_effect_impl.set_param_i32(tag, param);
    }

    pub fn set_param_i64(&mut self, tag: &str, param: i64) {
        self.visual_effect_impl.set_param_i64(tag, param);
    }

    pub fn set_param_f32(&mut self, tag: &str, param: f32) {
        self.visual_effect_impl.set_param_f32(tag, param);
    }

    pub fn set_param_f64(&mut self, tag: &str, param: f64) {
        self.visual_effect_impl.set_param_f64(tag, param);
    }

    pub fn set_param_str(&mut self, tag: &str, param: &str) {
        self.visual_effect_impl.set_param_str(tag, param);
    }

    pub fn set_param_bool(&mut self, tag: &str, param: bool) {
        self.visual_effect_impl.set_param_bool(tag, param);
    }

    pub fn set_param_u32(&mut self, tag: &str, param: u32) {
        self.visual_effect_impl.set_param_u32(tag, param);
    }

    pub fn set_param_matrix(&mut self, tag: &str, param: Matrix) {
        self.visual_effect_impl.set_param_matrix(tag, param);
    }

    pub fn set_param_pair(&mut self, tag: &str, param: (f32, f32)) {
        self.visual_effect_impl.set_param_pair(tag, param);
    }

    pub fn set_param_vec_pair(&mut self, tag: &str, param: Vec<(f32, f32)>) {
        self.visual_effect_impl.set_param_vec_pair(tag, param);
    }

    pub fn set_param_vec2f(&mut self, tag: &str, param: Vec<Vector2f>) {
        self.visual_effect_impl.set_param_vec2f(tag, param);
    }

    pub fn set_param_point_array(&mut self, tag: &str, param: [Point; POINT_NUM]) {
        self.visual_effect_impl.set_param_point_array(tag, param);
    }

    pub fn set_param_vec_f32(&mut self, tag: &str, param: Vec<f32>) {
        self.visual_effect_impl.set_param_vec_f32(tag, param);
    }

    pub fn set_param_vec3f(&mut self, tag: &str, param: Vector3f) {
        self.visual_effect_impl.set_param_vec3f(tag, param);
    }

    pub fn set_param_vec4f(&mut self, tag: &str, param: Vector4f) {
        self.visual_effect_impl.set_param_vec4f(tag, param);
    }

    pub fn set_param_color4f(&mut self, tag: &str, param: Color4f) {
        self.visual_effect_impl.set_param_color4f(tag, param);
    }

    pub fn set_param_image(&mut self, tag: &str, param: Arc<dyn Image>) {
        self.visual_effect_impl.set_param_image(tag, param);
    }

    pub fn set_param_mask(&mut self, tag: &str, param: Arc<dyn GEShaderMask>) {
        self.visual_effect_impl.set_param_mask(tag, param);
    }

    pub fn set_param_rect(&mut self, tag: &str, param: RectF) {
        self.visual_effect_impl.set_param_rect(tag, param);
    }

    // ============================================================
    // Accessors
    // ============================================================

    pub fn name(&self) -> &str {
        &self.visual_effect_name
    }

    pub fn paint_type(&self) -> DrawingPaintType {
        self.paint_type
    }

    pub fn impl_ref(&self) -> &GEVisualEffectImpl {
        &self.visual_effect_impl
    }

    pub fn impl_mut(&mut self) -> &mut GEVisualEffectImpl {
        &mut self.visual_effect_impl
    }

    pub fn canvas_info(&self) -> &CanvasInfo {
        &self.canvas_info
    }

    pub fn set_canvas_info(&mut self, info: CanvasInfo) {
        self.canvas_info = info;
    }

    pub fn support_headroom(&self) -> f32 {
        self.support_headroom
    }

    pub fn set_support_headroom(&mut self, headroom: f32) {
        self.support_headroom = headroom;
    }

    /// Generate a shader mask if this effect is a mask type.
    pub fn generate_shader_mask(&self) -> Option<Arc<dyn GEShaderMask>> {
        // This would construct the appropriate mask from params.
        // Implemented in the masks module.
        None
    }
}
