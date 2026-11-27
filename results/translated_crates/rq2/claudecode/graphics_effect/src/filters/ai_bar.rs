use crate::params::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
pub struct GEAIBarShaderFilter { pub base: GEShaderFilter, pub params: GEAIBarShaderFilterParams }
impl GEAIBarShaderFilter { pub fn new(params: GEAIBarShaderFilterParams) -> Self { let mut base = GEShaderFilter::new("AIBAR".to_string()); base.set_params(FilterParams::AIBar(params)); Self { base, params } } }
impl std::ops::Deref for GEAIBarShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEAIBarShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
