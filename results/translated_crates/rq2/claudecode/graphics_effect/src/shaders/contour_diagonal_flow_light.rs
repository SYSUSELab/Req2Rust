// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::shader::GEShader;

pub struct Contour_diagonal_flow_lightShader { pub base: GEShader }
impl Contour_diagonal_flow_lightShader { pub fn new() -> Self { Self { base: GEShader::new() } } }
impl std::ops::Deref for Contour_diagonal_flow_lightShader { type Target = GEShader; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for Contour_diagonal_flow_lightShader { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
