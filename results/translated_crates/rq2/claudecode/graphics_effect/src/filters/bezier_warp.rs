// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEBezierWarpShaderFilter { pub base: GEShaderFilter, pub params: GEBezierWarpShaderFilterParams }
impl GEBezierWarpShaderFilter { pub fn new(params: GEBezierWarpShaderFilterParams) -> Self { Self { base: GEShaderFilter::new("BEZIER_WARP".to_string()), params } } }
impl std::ops::Deref for GEBezierWarpShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEBezierWarpShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
