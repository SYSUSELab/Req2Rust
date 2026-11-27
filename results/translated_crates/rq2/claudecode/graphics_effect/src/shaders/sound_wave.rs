// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::shader::GEShader;

pub struct Sound_waveShader { pub base: GEShader }
impl Sound_waveShader { pub fn new() -> Self { Self { base: GEShader::new() } } }
impl std::ops::Deref for Sound_waveShader { type Target = GEShader; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for Sound_waveShader { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
