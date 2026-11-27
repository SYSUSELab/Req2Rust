// Copyright (c) 2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// Base trait for shader masks.

use crate::common::*;
use std::any::Any;

/// Base trait for shader masks. Masks generate Drawing::ShaderEffect objects
/// that are used to modulate or clip other effects.
pub trait GEShaderMask: Send + Sync {
    /// Generate a drawing shader effect for the given dimensions.
    fn generate_drawing_shader(&self, width: f32, height: f32) -> Option<Box<dyn ShaderEffect>>;

    /// Generate a drawing shader effect with normal map support.
    fn generate_drawing_shader_has_normal(
        &self,
        width: f32,
        height: f32,
    ) -> Option<Box<dyn ShaderEffect>>;

    /// For downcasting to concrete types.
    fn as_any(&self) -> &dyn Any;
}
