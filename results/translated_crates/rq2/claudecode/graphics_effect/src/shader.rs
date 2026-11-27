// Copyright (c) 2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Base class for shader effects that draw directly to a canvas.

use crate::common::*;
use crate::canvas_info::*;
use std::any::Any;
use std::sync::{Arc, Mutex};

/// Base struct for shader effects. Shaders produce Drawing::ShaderEffect objects
/// and can draw themselves to a canvas.
pub struct GEShader {
    pub(crate) hash: u32,
    pub(crate) support_headroom: f32,
    pub(crate) dr_shader: Option<Box<dyn ShaderEffect>>,
    pub(crate) cache_any_ptr: Option<Arc<Mutex<dyn Any + Send>>>,
}

impl GEShader {
    pub fn new() -> Self {
        Self {
            hash: 0,
            support_headroom: 0.0,
            dr_shader: None,
            cache_any_ptr: None,
        }
    }

    /// Create the drawing shader effect. Must be overridden by subclasses.
    pub fn make_drawing_shader(&mut self, _rect: &Rect, _progress: f32) {}

    /// Get the current drawing shader effect.
    pub fn get_drawing_shader(&self) -> Option<&Box<dyn ShaderEffect>> {
        self.dr_shader.as_ref()
    }

    /// Get mutable reference to the drawing shader.
    pub fn get_drawing_shader_mut(&mut self) -> Option<&mut Box<dyn ShaderEffect>> {
        self.dr_shader.as_mut()
    }

    /// Set the drawing shader effect.
    pub fn set_drawing_shader(&mut self, shader: Box<dyn ShaderEffect>) {
        self.dr_shader = Some(shader);
    }

    /// Draw the shader to a canvas within the given rectangle.
    pub fn draw_shader(&mut self, canvas: &mut dyn Canvas, rect: &Rect) {
        self.preprocess(canvas, rect);
        if let Some(ref shader) = self.dr_shader {
            // Apply shader through brush
        }
    }

    /// Preprocessing hook called before drawing.
    pub fn preprocess(&mut self, _canvas: &mut dyn Canvas, _rect: &Rect) {}

    /// Get the hash identifier.
    pub fn hash(&self) -> u32 {
        self.hash
    }

    /// Set cache data for this shader.
    pub fn set_cache(&mut self, cache_data: Arc<Mutex<dyn Any + Send>>) {
        self.cache_any_ptr = Some(cache_data);
    }

    /// Get the cached data.
    pub fn get_cache(&self) -> Option<&Arc<Mutex<dyn Any + Send>>> {
        self.cache_any_ptr.as_ref()
    }

    /// Set support headroom for HDR rendering.
    pub fn set_support_headroom(&mut self, headroom: f32) {
        self.support_headroom = headroom;
    }
}

impl Default for GEShader {
    fn default() -> Self {
        Self::new()
    }
}
