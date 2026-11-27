// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::params::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
use std::sync::Arc;
pub struct GEMESABlurShaderFilter { pub base: GEShaderFilter, pub params: GEMESABlurShaderFilterParams }
impl GEMESABlurShaderFilter {
    pub fn new(params: GEMESABlurShaderFilterParams) -> Self {
        let mut base = GEShaderFilter::new("MESA_BLUR".to_string());
        base.set_params(FilterParams::MESABlur(params.clone()));
        Self { base, params }
    }
}
impl std::ops::Deref for GEMESABlurShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEMESABlurShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
