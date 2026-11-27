// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEContentLightFilter { pub base: GEShaderFilter, pub params: GEContentLightFilterParams }
impl GEContentLightFilter { pub fn new(params: GEContentLightFilterParams) -> Self { Self { base: GEShaderFilter::new("CONTENT_LIGHT".to_string()), params } } }
impl std::ops::Deref for GEContentLightFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEContentLightFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
