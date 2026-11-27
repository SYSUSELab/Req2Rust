// Copyright (c) 2024 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::params::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
use std::sync::Arc;
pub struct GEKawaseBlurShaderFilter { pub base: GEShaderFilter, pub params: GEKawaseBlurShaderFilterParams }
impl GEKawaseBlurShaderFilter {
    pub fn new(params: GEKawaseBlurShaderFilterParams) -> Self {
        let mut base = GEShaderFilter::new("KAWASE_BLUR".to_string());
        base.set_params(FilterParams::KawaseBlur(params.clone()));
        Self { base, params }
    }
    pub fn on_process_image(&mut self, _c: &mut dyn Canvas, img: &Arc<dyn Image>, _s: &Rect, _d: &Rect) -> Option<Arc<dyn Image>> { Some(Arc::clone(img)) }
}
impl std::ops::Deref for GEKawaseBlurShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEKawaseBlurShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
