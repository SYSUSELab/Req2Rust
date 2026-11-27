// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEVariableRadiusBlurShaderFilter { pub base: GEShaderFilter, pub params: GEVariableRadiusBlurShaderFilterParams }
impl GEVariableRadiusBlurShaderFilter { pub fn new(params: GEVariableRadiusBlurShaderFilterParams) -> Self { Self { base: GEShaderFilter::new("VARIABLE_RADIUS_BLUR".to_string()), params } } }
impl std::ops::Deref for GEVariableRadiusBlurShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEVariableRadiusBlurShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
