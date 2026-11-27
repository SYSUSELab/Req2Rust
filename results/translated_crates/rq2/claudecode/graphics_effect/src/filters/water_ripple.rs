use crate::params::*;
use crate::shader_filter::{FilterParams, GEShaderFilter};
pub struct GEWaterRippleFilter { pub base: GEShaderFilter, pub params: GEWaterRippleFilterParams }
impl GEWaterRippleFilter { pub fn new(params: GEWaterRippleFilterParams) -> Self { let mut base = GEShaderFilter::new("WATER_RIPPLE".to_string()); base.set_params(FilterParams::WaterRipple(params)); Self { base, params } } }
impl std::ops::Deref for GEWaterRippleFilter { type Target = GEShaderFilter; fn deref(&self) -> &Self::Target { &self.base } }
impl std::ops::DerefMut for GEWaterRippleFilter { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base } }
