// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEColorGradientShaderFilter { pub base: GEShaderFilter, pub params: GEColorGradientShaderFilterParams }
impl GEColorGradientShaderFilter { pub fn new(params: GEColorGradientShaderFilterParams) -> Self { Self { base: GEShaderFilter::new("COLOR_GRADIENT".to_string()), params } } }
impl std::ops::Deref for GEColorGradientShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEColorGradientShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
