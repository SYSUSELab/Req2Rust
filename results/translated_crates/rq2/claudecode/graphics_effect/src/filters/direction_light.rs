// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEDirectionLightShaderFilter { pub base: GEShaderFilter, pub params: GEDirectionLightShaderFilterParams }
impl GEDirectionLightShaderFilter { pub fn new(params: GEDirectionLightShaderFilterParams) -> Self { Self { base: GEShaderFilter::new("DIRECTION_LIGHT".to_string()), params } } }
impl std::ops::Deref for GEDirectionLightShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEDirectionLightShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
