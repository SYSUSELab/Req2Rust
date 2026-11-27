use crate::params::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
pub struct GEMagnifierShaderFilter { pub base: GEShaderFilter, pub params: GEMagnifierShaderFilterParams }
impl GEMagnifierShaderFilter { pub fn new(params: GEMagnifierShaderFilterParams) -> Self { let mut base = GEShaderFilter::new("MAGNIFIER".to_string()); base.set_params(FilterParams::Magnifier(params)); Self { base, params } } }
impl std::ops::Deref for GEMagnifierShaderFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEMagnifierShaderFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
