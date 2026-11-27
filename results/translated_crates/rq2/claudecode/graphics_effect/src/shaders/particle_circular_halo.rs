// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::shader::GEShader;

pub struct Particle_circular_haloShader { pub base: GEShader }
impl Particle_circular_haloShader { pub fn new() -> Self { Self { base: GEShader::new() } } }
impl std::ops::Deref for Particle_circular_haloShader { type Target = GEShader; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for Particle_circular_haloShader { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
