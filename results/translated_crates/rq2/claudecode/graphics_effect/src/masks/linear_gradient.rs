// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::params::*;
use crate::shader_mask::GEShaderMask;
use std::any::Any;
use std::sync::Arc;

pub struct Linear_gradientShaderMask { pub params: Arc<dyn Any + Send + Sync> }
impl Linear_gradientShaderMask { pub fn new(_params: Arc<dyn Any + Send + Sync>) -> Self { Self { params: _params } } }
impl GEShaderMask for Linear_gradientShaderMask {
    fn generate_drawing_shader(&self, _w: f32, _h: f32) -> Option<Box<dyn ShaderEffect>> { None }
    fn generate_drawing_shader_has_normal(&self, _w: f32, _h: f32) -> Option<Box<dyn ShaderEffect>> { None }
    fn as_any(&self) -> &dyn Any { self }
}
