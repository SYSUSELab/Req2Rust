// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEMaskTransitionShaderFilter { pub base: GEShaderFilter, pub params: GEMaskTransitionShaderFilterParams }
impl GEMaskTransitionShaderFilter { pub fn new(params: GEMaskTransitionShaderFilterParams) -> Self { Self { base: GEShaderFilter::new("MASK_TRANSITION".to_string()), params } } }
impl std::ops::Deref for GEMaskTransitionShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEMaskTransitionShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
