// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::shader::GEShader;

pub struct Complex_shaderShader { pub base: GEShader }
impl Complex_shaderShader { pub fn new() -> Self { Self { base: GEShader::new() } } }
impl std::ops::Deref for Complex_shaderShader { type Target = GEShader; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for Complex_shaderShader { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
