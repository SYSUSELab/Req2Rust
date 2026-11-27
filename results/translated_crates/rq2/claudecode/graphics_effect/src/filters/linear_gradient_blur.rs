use crate::params::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
pub struct GELinearGradientBlurShaderFilter { pub base: GEShaderFilter, pub params: GELinearGradientBlurShaderFilterParams }
impl GELinearGradientBlurShaderFilter { pub fn new(params: GELinearGradientBlurShaderFilterParams) -> Self { let mut base = GEShaderFilter::new("LINEAR_GRADIENT_BLUR".to_string()); base.set_params(FilterParams::LinearGradientBlur(params.clone())); Self { base, params } } }
impl std::ops::Deref for GELinearGradientBlurShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GELinearGradientBlurShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
