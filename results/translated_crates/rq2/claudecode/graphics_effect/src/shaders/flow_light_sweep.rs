// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::shader::GEShader;

pub struct Flow_light_sweepShader { pub base: GEShader }
impl Flow_light_sweepShader { pub fn new() -> Self { Self { base: GEShader::new() } } }
impl std::ops::Deref for Flow_light_sweepShader { type Target = GEShader; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for Flow_light_sweepShader { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
