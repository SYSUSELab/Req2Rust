// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::shader::GEShader;

pub struct Aurora_noiseShader { pub base: GEShader }
impl Aurora_noiseShader { pub fn new() -> Self { Self { base: GEShader::new() } } }
impl std::ops::Deref for Aurora_noiseShader { type Target = GEShader; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for Aurora_noiseShader { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
