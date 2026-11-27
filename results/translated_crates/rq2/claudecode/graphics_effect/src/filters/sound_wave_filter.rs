// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*; use crate::params::*; use crate::shader_filter::GEShaderFilter;
pub struct GESoundWaveFilter { pub base: GEShaderFilter, pub params: GESoundWaveFilterParams }
impl GESoundWaveFilter { pub fn new(params: GESoundWaveFilterParams) -> Self { Self { base: GEShaderFilter::new("SOUND_WAVE".to_string()), params } } }
impl std::ops::Deref for GESoundWaveFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GESoundWaveFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
