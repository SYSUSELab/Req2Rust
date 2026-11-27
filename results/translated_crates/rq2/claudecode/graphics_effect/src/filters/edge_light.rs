// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEEdgeLightShaderFilter { pub base: GEShaderFilter, pub params: GEEdgeLightShaderFilterParams }
impl GEEdgeLightShaderFilter { pub fn new(params: GEEdgeLightShaderFilterParams) -> Self { Self { base: GEShaderFilter::new("EDGE_LIGHT".to_string()), params } } }
impl std::ops::Deref for GEEdgeLightShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEEdgeLightShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
