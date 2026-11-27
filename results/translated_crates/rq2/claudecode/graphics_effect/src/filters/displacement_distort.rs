// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GEDisplacementDistortFilter { pub base: GEShaderFilter, pub params: GEDisplacementDistortFilterParams }
impl GEDisplacementDistortFilter { pub fn new(params: GEDisplacementDistortFilterParams) -> Self { Self { base: GEShaderFilter::new("DISPLACEMENT_DISTORT".to_string()), params } } }
impl std::ops::Deref for GEDisplacementDistortFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEDisplacementDistortFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
