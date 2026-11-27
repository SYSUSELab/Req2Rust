// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::params::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
pub struct GEGreyShaderFilter { pub base: GEShaderFilter, pub params: GEGreyShaderFilterParams }
impl GEGreyShaderFilter { pub fn new(params: GEGreyShaderFilterParams) -> Self { let mut base = GEShaderFilter::new("GREY".to_string()); base.set_params(FilterParams::Grey(params)); Self { base, params } } }
impl std::ops::Deref for GEGreyShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEGreyShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
