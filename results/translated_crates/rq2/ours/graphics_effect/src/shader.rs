pub use crate::*;

// Defines the GEShader trait for custom shaders.
use std::sync::atomic::AtomicPtr;

pub trait GEShader {
    fn preprocess(&self, _canvas: &crate::Canvas, _rect: crate::Rect) {}
    fn make_drawing_shader(&self, rect: crate::Rect, progress: f32) -> Option<std::sync::Arc<dyn crate::ShaderEffect>>;
    fn hash(&self) -> u32;

    fn set_support_headroom(&self, _headroom: f32) {}

    fn draw_shader(&self, canvas: &crate::Canvas, rect: crate::Rect) {
        self.preprocess(canvas, rect);
        if let Some(shader) = self.make_drawing_shader(rect, 0.0) {
            let mut brush = crate::Brush::new();
            brush.set_shader_effect(Some(shader));
            canvas.attach_brush(&brush);
            canvas.draw_rect(rect);
            canvas.detach_brush();
        }
    }

    fn get_cache(&self) -> Option<std::sync::Arc<dyn std::any::Any>> { None }
    fn set_cache(&self, _cache: Option<std::sync::Arc<dyn std::any::Any>>) {}
}

pub struct GEShaderExternal {
    raw: AtomicPtr<std::ffi::c_void>,
}

impl GEShaderExternal {
    pub fn new(ptr: *mut std::ffi::c_void) -> std::sync::Arc<dyn GEShader> {
        std::sync::Arc::new(GEShaderExternal { raw: AtomicPtr::new(ptr) })
    }
}

impl GEShader for GEShaderExternal {
    fn make_drawing_shader(&self, _rect: crate::Rect, _progress: f32) -> Option<std::sync::Arc<dyn crate::ShaderEffect>> {
        eprintln!("GEShaderExternal: drawing shader not implemented");
        None
    }
    fn hash(&self) -> u32 { 0 }
    fn draw_shader(&self, _canvas: &crate::Canvas, _rect: crate::Rect) {}
}
