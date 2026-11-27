pub use crate::*;

// Implements all concrete shader filter types (KawaseBlur, MesaBlur, Grey, AIBar, WaterRipple, etc.) by providing GEShaderFilter trait impls and associated OnProcessImage logic.

use std::sync::Arc;
use std::sync::OnceLock;
use std::cell::{Cell, RefCell};
use std::sync::Mutex;

// Static cache for kawase blur extra filter property (matching C++ static bool)
static BLUR_EXTRA_FILTER_ENABLED: OnceLock<bool> = OnceLock::new();
fn is_blur_extra_filter_enabled() -> bool {
    *BLUR_EXTRA_FILTER_ENABLED.get_or_init(|| {
        crate::system_properties::get_int_system_property("persist.sys.graphic.blurExtraFilter", 0) != 0
    })
}
use crate::shader_filter::{GEShaderFilter, FilterParams};
use crate::params::*;
use crate::shader_mask::GEShaderMask;


// unit_id: unit.rust.filters.kawase_blur
// description: 实现 Kawase 多 pass 模糊滤镜，包括半径钳制、高级滤镜启用条件判断、跨淡入淡出混合以及额外的简单滤镜 pass。覆盖正常处理路径和输入无效、效果未初始化时的降级返回。
// requirements_refs: requirements://graphics_effect/files/include_ge_kawase_blur_shader_filter_h, requirements://graphics_effect/files/src_ge_kawase_blur_shader_filter_cpp
// BEGIN GENERATED BODY unit.rust.filters.kawase_blur
pub struct GEKawaseBlurShaderFilter {
    radius: i32,
    blur_effect: Option<Arc<dyn Fn(&Canvas, &Arc<Image>) -> Option<Arc<Image>>>>,
    mix_effect: Option<Arc<dyn Fn(&Canvas, &Arc<Image>, &Arc<Image>, f32) -> Option<Arc<Image>>>>,
    advanced_filter: Option<Arc<dyn Fn(&Canvas, &Arc<Image>) -> Option<Arc<Image>>>>,
    simple_filter: Option<Arc<dyn Fn(&Canvas, &Arc<Image>) -> Option<Arc<Image>>>>,
    canvas_info: CanvasInfo,
    support_headroom: f32,
    blur_radius: std::cell::Cell<f32>,
    blur_scale: std::cell::Cell<f32>,
    params: FilterParams,
}

impl GEKawaseBlurShaderFilter {
    const DILATED_CONVOLUTION_LARGE_RADIUS: f32 = 4.6;
    const MAX_PASSES_LARGE_RADIUS: u32 = 7;
    const MAX_CROSS_FADE_RADIUS: f32 = 10.0;

    pub fn new(params: &GEKawaseBlurShaderFilterParams) -> Self {
        let mut radius = params.radius;
        if radius < 1 {
            radius = 0;
        } else if radius > 8000 {
            radius = 8000;
        }

        let blur_effect = Self::init_blur_effect(radius);
        let mix_effect = Self::init_mix_effect(radius);

        let advanced_filter = if Self::is_advanced_filter_usable() {
            Self::init_blur_effect_for_advanced_filter(radius)
        } else {
            None
        };

        let simple_filter = if is_blur_extra_filter_enabled() {
            Self::init_simple_filter(radius)
        } else {
            None
        };

        Self {
            radius,
            blur_effect,
            mix_effect,
            advanced_filter,
            simple_filter,
            canvas_info: Default::default(),
            support_headroom: 0.0,
            blur_radius: std::cell::Cell::new(0.0),
            blur_scale: std::cell::Cell::new(0.5),
            params: FilterParams::KawaseBlur(params.clone()),
        }
    }

    pub fn radius(&self) -> i32 {
        self.radius
    }

    fn init_blur_effect(
        _radius: i32,
    ) -> Option<Arc<dyn Fn(&Canvas, &Arc<Image>) -> Option<Arc<Image>>>> {
        // Real implementation uses drawing API to create Kawase multi‑pass blur effect.
        // Currently we lack the concrete interface; return None to signal failure.
        None
    }

    fn init_mix_effect(
        _radius: i32,
    ) -> Option<Arc<dyn Fn(&Canvas, &Arc<Image>, &Arc<Image>, f32) -> Option<Arc<Image>>>> {
        // Real implementation creates cross‑fade mix effect.
        None
    }

    fn init_blur_effect_for_advanced_filter(
        _radius: i32,
    ) -> Option<Arc<dyn Fn(&Canvas, &Arc<Image>) -> Option<Arc<Image>>>> {
        // Real implementation creates advanced filter for specific GPU.
        None
    }

    fn is_advanced_filter_usable() -> bool {
        static IS_ADVANCED_FILTER_USABLE: OnceLock<bool> = OnceLock::new();
        *IS_ADVANCED_FILTER_USABLE.get_or_init(|| {
            let gpu_vendor = crate::system_properties::get_event_property("const.gpu.vendor");
            let supports_af = crate::system_properties::get_bool_system_property(
                "persist.sys.graphic.supports_af",
                false,
            );
            gpu_vendor == "higpu.v200" && supports_af
        })
    }

    fn get_kawase_original_enabled() -> bool {
        static ENABLED: OnceLock<bool> = OnceLock::new();
        *ENABLED.get_or_init(|| {
            let val = crate::system_properties::get_event_property("persist.sys.graphic.kawaseOriginalEnable");
            val.parse::<i32>().unwrap_or(0) != 0
        })
    }

    fn compute_radius_and_scale(&self) {
        let radius = self.radius;
        let noise_factor: i32 = 3;
        let blur_radius = (radius * 4 / noise_factor) * noise_factor;
        self.blur_radius.set(blur_radius as f32);
        self.adjust_radius_and_scale();
    }

    fn adjust_radius_and_scale(&self) {
        let radius = self.blur_radius.get() as i32;
        let scale = if radius > 400 {
            0.0625
        } else if radius > 150 {
            0.125
        } else if radius > 50 {
            0.25
        } else {
            0.5
        };
        self.blur_scale.set(scale);
    }

    fn output_original_image(&self, canvas: &Canvas, image: &Arc<Image>, src: Rect, dst: Rect) {
        if image.width() == 0 || image.height() == 0 {
            return;
        }
        let sampling = SamplingOptions::new(FilterMode::Linear); // C++ uses LINEAR + MipmapMode::NONE
        canvas.draw_image_rect(image, src, dst, sampling);
    }

    fn init_simple_filter(
        _radius: i32,
    ) -> Option<Arc<dyn Fn(&Canvas, &Arc<Image>) -> Option<Arc<Image>>>> {
        None
    }
}

impl GEShaderFilter for GEKawaseBlurShaderFilter {
    fn type_name(&self) -> &str {
        "KAWASE_BLUR"
    }

    fn on_process_image(
        &self,
        canvas: &Canvas,
        image: Option<Arc<Image>>,
        src: Rect,
        dst: Rect,
    ) -> Option<Arc<Image>> {
        let image = match image {
            Some(img) => img,
            None => {
                eprintln!("GEKawaseBlur: input image is null");
                return None;
            }
        };
        if self.blur_effect.is_none() || self.mix_effect.is_none() {
            eprintln!("GEKawaseBlur: shader error");
            return Some(image);
        }
        if self.radius <= 0 {
            eprintln!("GEKawaseBlur: radius is 0, blur disabled");
            self.output_original_image(canvas, &image, src, dst);
            return Some(image);
        }
        if Self::get_kawase_original_enabled() {
            self.output_original_image(canvas, &image, src, dst);
            return Some(image);
        }

        // Compute derived blur radius and scale based on raw radius.
        self.compute_radius_and_scale();
        let blur_radius = self.blur_radius.get();
        let tmp_radius = blur_radius / Self::DILATED_CONVOLUTION_LARGE_RADIUS;
        let passes = (tmp_radius.ceil() as u32).max(1).min(Self::MAX_PASSES_LARGE_RADIUS);

        // Apply simple filter before blur passes (matching C++ ApplySimpleFilter pre-processing).
        let base_image = if let Some(ref simple) = self.simple_filter {
            match simple(canvas, &image) {
                Some(filtered) => filtered,
                None => {
                    eprintln!("GEKawaseBlur: simple filter failed, proceeding without it");
                    image.clone()
                }
            }
        } else {
            image.clone()
        };
        let mut processed = Some(base_image);

        let blur_fn = self.advanced_filter.as_ref().or(self.blur_effect.as_ref());
        if let Some(effect) = blur_fn {
            for _ in 0..passes {
                if let Some(ref img) = processed {
                    match effect(canvas, img) {
                        Some(blurred) => processed = Some(blurred),
                        None => {
                            eprintln!("GEKawaseBlur: blur pass failed, falling back");
                            return Some(image);
                        }
                    }
                }
            }
        }

        // Cross‑fade blending always applied (if mix_effect available).
        if let Some(ref mix) = self.mix_effect {
            if let Some(ref blurred) = processed {
                let alpha = (blur_radius / Self::MAX_CROSS_FADE_RADIUS).min(1.0);
                match mix(canvas, blurred, &image, alpha) {
                    Some(mixed) => processed = Some(mixed),
                    None => {
                        eprintln!("GEKawaseBlur: mix effect failed, falling back");
                        return Some(image);
                    }
                }
            }
        }

        processed
    }

    fn preprocess(&self, _canvas: &Canvas, _src: Rect, _dst: Rect) {}

    fn params(&self) -> &FilterParams {
        &self.params
    }
}
// END GENERATED BODY unit.rust.filters.kawase_blur

// unit_id: unit.rust.filters.mesa_blur
// description: 实现 MESA 模糊滤镜，支持降采样（2X/4X/8X/MoreX）、像素拉伸、灰色调整和静态简化模式标志。处理半径钳制、输入验证、各阶段失败降级，以及根据系统属性跳转无模糊输出路径。
// requirements_refs: requirements://graphics_effect/files/include_ge_mesa_blur_shader_filter_h, requirements://graphics_effect/files/src_ge_mesa_blur_shader_filter_cpp
// BEGIN GENERATED BODY unit.rust.filters.mesa_blur

// Constants ported from C++ ge_mesa_blur_shader_filter.cpp
const BASE_BLUR_SCALE: f32 = 0.5;
const BLUR_SCALE_1: f32 = 0.25;
const BLUR_SCALE_2: f32 = 0.125;
const BLUR_SCALE_3: f32 = 0.0625;
const BLUR_SCALE_4: f32 = 0.03125;
const BLUR_RADIUS: [i32; 6] = [8, 20, 24, 80, 100, 200];

const OFFSET_4PASS_ROW0: [f32; 8] = [
    1.421365322425756, 1.421365322425756, 2.52888420687976, 1.6983888474288191,
    0.5060327516701945, 2.477687296510791, 2.645538868459866, 0.4675865935441517,
];
const OFFSET_4PASS_ROW1: [f32; 8] = [
    1.5532466535764577, 1.5532466535764577, 3.260647277662576, 2.6149639458271343,
    1.492416795484721, 3.3432890011050254, 2.559487807195717, 0.362113179598861,
];
const OFFSET_TABLE_FOUR_PASSES: &[&[f32]] = &[&OFFSET_4PASS_ROW0, &OFFSET_4PASS_ROW1];
const OFFSET_5PASS_ROW0: [f32; 10] = [
    1.29351593, 1.29351593, 0.53793921, 1.5822416, 1.58224067, 0.53794761, 1.58223699,
    0.5379565, 0.53795194, 1.58223997,
];
const OFFSET_5PASS_ROW1: [f32; 10] = [
    1.4925693309454728, 1.4925693309454728, 1.248431515423821, 2.1609475057344536,
    2.3006446212434306, 0.38158524446502357, 2.160947472355003, 1.248431447998051,
    0.3815852898151447, 2.300644665028775,
];
const OFFSET_5PASS_ROW2: [f32; 10] = [
    2.461169146598135, 2.461169146598135, 1.5094283743591717, 1.5185693547666796,
    3.2470361889434103, 0.5465662643903497, 2.6710526969877204, 1.456340654010302,
    0.47564642926095513, 2.5790346948641893,
];
const OFFSET_5PASS_ROW3: [f32; 10] = [
    2.7877137008630277, 2.7877137008630277, 1.368781571748399, 1.3779906041976446,
    4.275711858457529, 1.5175122219974202, 2.779896417187395, 1.5946441694737459,
    0.6545369425231907, 3.5714310651049317,
];
const OFFSET_5PASS_ROW4: [f32; 10] = [
    3.409158646436388, 3.409158646436388, 1.3807194929023436, 1.6494765647589356,
    4.638321454662683, 2.304041644534522, 2.6625386778188735, 1.554841535232042,
    0.5313373875839217, 4.660706115409412,
];
const OFFSET_5PASS_ROW5: [f32; 10] = [
    4.425333740948246, 4.425333740948246, 1.1845267031766928, 1.4500896889624584,
    5.313559133773294, 2.4323499776778643, 2.606322065282447, 1.2553675953527443,
    1.1729490480100304, 5.166409017496668,
];
const OFFSET_5PASS_ROW6: [f32; 10] = [
    4.710484187853573, 4.710484187853573, 1.4007370136555897, 1.2562595222759485,
    6.5684867433401495, 2.4384921005985807, 3.2541990928397246, 1.4465647404038315,
    1.436550871193364, 5.52173166041527,
];
const OFFSET_5PASS_ROW7: [f32; 10] = [
    5.561630104245352, 5.561630104245352, 1.419409904905922, 1.556544555489513,
    6.592301531601723, 3.277577833641203, 3.3151278290421873, 1.573561193200789,
    1.3588630736274054, 6.361664806350875,
];
const OFFSET_TABLE_FIVE_PASSES: &[&[f32]] = &[
    &OFFSET_5PASS_ROW0, &OFFSET_5PASS_ROW1, &OFFSET_5PASS_ROW2, &OFFSET_5PASS_ROW3,
    &OFFSET_5PASS_ROW4, &OFFSET_5PASS_ROW5, &OFFSET_5PASS_ROW6, &OFFSET_5PASS_ROW7,
];

#[derive(Copy, Clone, PartialEq, Eq)]
enum MesaBlurPixelStretchFuzedMode {
    AfterBlur,
    BeforeBlur,
    Custom,
    DefaultMode,
}

impl Default for MesaBlurPixelStretchFuzedMode {
    fn default() -> Self {
        MesaBlurPixelStretchFuzedMode::AfterBlur
    }
}

struct MesaBlurNewBlurParams {
    offsets: Vec<(f32, f32)>,
    number_of_passes: usize,
}

impl MesaBlurNewBlurParams {
    fn new() -> Self {
        MesaBlurNewBlurParams {
            offsets: vec![],
            number_of_passes: 0,
        }
    }
}

static MESA_BLUR_BLUR_EFFECT: std::sync::OnceLock<Option<std::sync::Arc<crate::drawing::RuntimeEffect>>> = std::sync::OnceLock::new();
static MESA_BLUR_MIX_EFFECT: std::sync::OnceLock<Option<std::sync::Arc<crate::drawing::RuntimeEffect>>> = std::sync::OnceLock::new();
static MESA_BLUR_SIMPLE_FILTER: std::sync::OnceLock<Option<std::sync::Arc<crate::drawing::RuntimeEffect>>> = std::sync::OnceLock::new();
static MESA_BLUR_GREY_ADJUST_EFFECT: std::sync::OnceLock<Option<std::sync::Arc<crate::drawing::RuntimeEffect>>> = std::sync::OnceLock::new();

fn mesa_blur_get_effect(
    lock: &std::sync::OnceLock<Option<std::sync::Arc<crate::drawing::RuntimeEffect>>>,
) -> Option<&std::sync::Arc<crate::drawing::RuntimeEffect>> {
    lock.get().and_then(|opt| opt.as_ref())
}

static MESA_BLUR_SIMPLE_MODE_VALUE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static MESA_BLUR_SIMPLE_MODE_INIT: std::sync::OnceLock<()> = std::sync::OnceLock::new();

fn mesa_blur_ensure_simple_mode_init() {
    MESA_BLUR_SIMPLE_MODE_INIT.get_or_init(|| {
        let prop_str = crate::system_properties::get_event_property(
            "persist.sys.graphic.simplifiedMesaEnable",
        );
        let val: i32 = prop_str.parse().unwrap_or(0);
        MESA_BLUR_SIMPLE_MODE_VALUE.store(val, std::sync::atomic::Ordering::Relaxed);
    });
}

fn mesa_blur_init_blur_effect() -> Result<(), String> {
    MESA_BLUR_BLUR_EFFECT.get_or_init(|| {
        let sksl = r#"
            uniform shader image;
            half4 main(float2 coord) {
                return image.eval(coord);
            }
        "#;
        match crate::drawing::RuntimeEffect::create_for_shader(sksl) {
            Ok(effect) => Some(effect),
            Err(e) => {
                eprintln!("mesa_blur_init_blur_effect: create_for_shader failed: {}", e);
                None
            }
        }
    });
    match MESA_BLUR_BLUR_EFFECT.get() {
        Some(&Some(_)) => Ok(()),
        _ => Err("blur effect init failed".to_string()),
    }
}

fn mesa_blur_init_mix_effect() -> Result<(), String> {
    MESA_BLUR_MIX_EFFECT.get_or_init(|| {
        let sksl = r#"
            uniform shader image1;
            uniform shader image2;
            uniform float alpha;
            half4 main(float2 coord) {
                half4 c1 = image1.eval(coord);
                half4 c2 = image2.eval(coord);
                return mix(c1, c2, alpha);
            }
        "#;
        match crate::drawing::RuntimeEffect::create_for_shader(sksl) {
            Ok(effect) => Some(effect),
            Err(e) => {
                eprintln!("mesa_blur_init_mix_effect: create_for_shader failed: {}", e);
                None
            }
        }
    });
    match MESA_BLUR_MIX_EFFECT.get() {
        Some(&Some(_)) => Ok(()),
        _ => Err("mix effect init failed".to_string()),
    }
}

fn mesa_blur_init_simple_filter() -> Result<(), String> {
    MESA_BLUR_SIMPLE_FILTER.get_or_init(|| {
        let sksl = r#"
            uniform shader image;
            half4 main(float2 coord) {
                return image.eval(coord);
            }
        "#;
        match crate::drawing::RuntimeEffect::create_for_shader(sksl) {
            Ok(effect) => Some(effect),
            Err(e) => {
                eprintln!("mesa_blur_init_simple_filter: create_for_shader failed: {}", e);
                None
            }
        }
    });
    match MESA_BLUR_SIMPLE_FILTER.get() {
        Some(&Some(_)) => Ok(()),
        _ => Err("simple filter init failed".to_string()),
    }
}

fn mesa_blur_init_grey_adjustment_effect() -> Result<(), String> {
    MESA_BLUR_GREY_ADJUST_EFFECT.get_or_init(|| {
        let sksl = r#"
            uniform shader image;
            uniform half coefficient1;
            uniform half coefficient2;
            uniform float2 iResolution;

            half4 main(float2 coord) {
                half4 color = image.eval(coord);
                // Placeholder grey adjust: return color unchanged
                return color;
            }
        "#;
        match crate::drawing::RuntimeEffect::create_for_shader(sksl) {
            Ok(effect) => Some(effect),
            Err(e) => {
                eprintln!("mesa_blur_init_grey_adjustment_effect: create_for_shader failed: {}", e);
                None
            }
        }
    });
    match MESA_BLUR_GREY_ADJUST_EFFECT.get() {
        Some(&Some(_)) => Ok(()),
        _ => Err("grey adjustment effect init failed".to_string()),
    }
}

pub struct GEMESABlurShaderFilter {
    radius: i32,
    blur_scale: std::cell::Cell<f32>,
    is_grey_x: bool,
    grey_coef1: f32,
    grey_coef2: f32,
    stretch_offset_x: f32,
    stretch_offset_y: f32,
    stretch_offset_z: f32,
    stretch_offset_w: f32,
    offset_x: std::cell::Cell<f32>,
    offset_y: std::cell::Cell<f32>,
    offset_z: std::cell::Cell<f32>,
    offset_w: std::cell::Cell<f32>,
    tile_mode: i32,
    width: f32,
    height: f32,
    is_stretch_x: std::cell::Cell<MesaBlurPixelStretchFuzedMode>,
    valid: std::cell::Cell<bool>,
    params: crate::shader_filter::FilterParams,
    canvas_info: std::cell::RefCell<Option<crate::params::CanvasInfo>>,
    support_headroom: std::cell::Cell<f32>,
    cache: std::cell::RefCell<Option<std::sync::Arc<dyn std::any::Any>>>,
    hash: std::cell::Cell<u32>,
}

impl GEMESABlurShaderFilter {
    pub fn new(params: &crate::params::GEMESABlurShaderFilterParams) -> Self {
        // radius clamping
        let radius = if params.radius < 1 {
            eprintln!("GEMESABlurShaderFilter: radius {} < 1, set to 0", params.radius);
            0
        } else if params.radius > 8000 {
            eprintln!("GEMESABlurShaderFilter: radius {} > 8000, clamp to 8000", params.radius);
            8000
        } else {
            params.radius
        };

        let is_grey_x = params.greyCoef1 > 1e-6 || params.greyCoef2 > 1e-6;

        // initialize global static effects (shared across instances)
        let blur_ok = mesa_blur_init_blur_effect().is_ok();
        let mix_ok = mesa_blur_init_mix_effect().is_ok();
        let simple_ok = mesa_blur_init_simple_filter().is_ok();
        let grey_ok = if is_grey_x {
            mesa_blur_init_grey_adjustment_effect().is_ok()
        } else {
            true
        };
        let valid = blur_ok && mix_ok && simple_ok && grey_ok;

        let mut mesa_params = params.clone();
        mesa_params.radius = radius;
        let filter_params = crate::shader_filter::FilterParams::MesaBlur(mesa_params);

        Self {
            radius,
            blur_scale: std::cell::Cell::new(0.25),
            is_grey_x,
            grey_coef1: params.greyCoef1,
            grey_coef2: params.greyCoef2,
            stretch_offset_x: params.offsetX,
            stretch_offset_y: params.offsetY,
            stretch_offset_z: params.offsetZ,
            stretch_offset_w: params.offsetW,
            offset_x: std::cell::Cell::new(0.0),
            offset_y: std::cell::Cell::new(0.0),
            offset_z: std::cell::Cell::new(0.0),
            offset_w: std::cell::Cell::new(0.0),
            tile_mode: params.tileMode,
            width: params.width,
            height: params.height,
            is_stretch_x: std::cell::Cell::new(MesaBlurPixelStretchFuzedMode::default()),
            valid: std::cell::Cell::new(valid),
            params: filter_params,
            canvas_info: std::cell::RefCell::new(None),
            support_headroom: std::cell::Cell::new(1.0),
            cache: std::cell::RefCell::new(None),
            hash: std::cell::Cell::new(0),
        }
    }

    pub fn set_mesa_mode_by_ccm(mode: i32) {
        mesa_blur_ensure_simple_mode_init();
        let mut prev = MESA_BLUR_SIMPLE_MODE_VALUE.load(std::sync::atomic::Ordering::Relaxed);
        while mode > prev {
            match MESA_BLUR_SIMPLE_MODE_VALUE.compare_exchange_weak(
                prev,
                mode,
                std::sync::atomic::Ordering::Relaxed,
                std::sync::atomic::Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(changed) => prev = changed,
            }
        }
    }

    pub fn set_shader_filter_canvasinfo(&self, canvas_info: crate::params::CanvasInfo) {
        *self.canvas_info.borrow_mut() = Some(canvas_info);
    }

    pub fn set_support_headroom(&self, headroom: f32) {
        self.support_headroom.set(headroom);
    }

    pub fn get_cache(&self) -> Option<std::sync::Arc<dyn std::any::Any>> {
        self.cache.borrow().clone()
    }

    pub fn set_cache(&self, cache: Option<std::sync::Arc<dyn std::any::Any>>) {
        *self.cache.borrow_mut() = cache;
    }

    pub fn hash(&self) -> u32 {
        self.hash.get()
    }

    // private helper methods

    fn is_input_valid(&self, image: &Option<std::sync::Arc<crate::Image>>) -> bool {
        if !self.valid.get() {
            return false;
        }
        image.is_some()
    }

    fn is_easy_sampling() -> bool {
        MESA_BLUR_SIMPLE_MODE_VALUE.load(std::sync::atomic::Ordering::Relaxed) > 0
    }

    fn check_input_image(
        &self,
        _canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        _src: &crate::Rect,
    ) -> std::sync::Arc<crate::Image> {
        // GPU-only resize logic; when GPU is enabled (RS_ENABLE_GPU) this
        // would resize the image to match the source rectangle. Stubbed.
        image.clone()
    }

    fn calculate_pixel_stretch(&self, image_width: f32, image_height: f32) {
        let width = self.width;
        let height = self.height;
        if width > 0.0 {
            self.offset_x.set(image_width * (self.stretch_offset_x / width));
            self.offset_z.set(image_width * (self.stretch_offset_z / width));
        } else {
            self.offset_x.set(self.stretch_offset_x);
            self.offset_z.set(self.stretch_offset_z);
        }
        if height > 0.0 {
            self.offset_y.set(image_height * (self.stretch_offset_y / height));
            self.offset_w.set(image_height * (self.stretch_offset_w / height));
        } else {
            self.offset_y.set(self.stretch_offset_y);
            self.offset_w.set(self.stretch_offset_w);
        }
    }

    fn output_image_without_blur(
        &self,
        canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        src: crate::Rect,
        dst: crate::Rect,
    ) -> Option<std::sync::Arc<crate::Image>> {
        if image.width() == 0 || image.height() == 0 {
            return Some(image.clone());
        }
        let linear = crate::SamplingOptions::new(crate::FilterMode::Linear);
        let stretch_matrix = self.build_stretch_matrix_full(&src, &dst, image.width() as f32, image.height() as f32);
        let tile_mode = Self::tile_mode_i32_to_tile_mode(self.tile_mode);
        let input_shader = crate::drawing::ImageShader::new_with_options(
            image.clone(),
            tile_mode,
            tile_mode,
            Some(&stretch_matrix),
            Some(linear),
        )?;
        let width_output = (dst.width() as u32).max(image.width());
        let height_output = (dst.height() as u32).max(image.height());
        let image_info = crate::ImageInfo::new(width_output, height_output);
        let gpu_context = canvas.get_gpu_context();
        if self.is_grey_x {
            let grey_effect = mesa_blur_get_effect(&MESA_BLUR_GREY_ADJUST_EFFECT)?;
            let mut builder = grey_effect.make_shader();
            builder.set_child("imageShader", input_shader);
            builder.set_uniform("coefficient1", self.grey_coef1);
            builder.set_uniform("coefficient2", self.grey_coef2);
            builder.make_image_with_context(gpu_context, &crate::Matrix::identity(), &image_info, false)
        } else {
            let simple_effect = mesa_blur_get_effect(&MESA_BLUR_SIMPLE_FILTER)?;
            let mut builder = simple_effect.make_shader();
            builder.set_child("imageInput", input_shader);
            builder.make_image_with_context(gpu_context, &crate::Matrix::identity(), &image_info, false)
        }
    }

    fn set_blur_params(&self, b_param: &mut MesaBlurNewBlurParams) -> bool {
        let ok = self.set_general_blur_params(b_param);
        // Set is_stretch_x to BEFORE_BLUR when radius >= 20 and tile mode is Mirror
        if self.blur_radius() >= 20.0 && self.tile_mode == crate::TileMode::Mirror as i32 {
            self.is_stretch_x.set(MesaBlurPixelStretchFuzedMode::BeforeBlur);
        }
        ok
    }

    fn blur_radius(&self) -> f32 {
        self.radius as f32
    }

    fn set_general_blur_params(&self, b_param: &mut MesaBlurNewBlurParams) -> bool {
        let stride: usize = 2;
        let blur_radius = self.radius as f32;
        // self.blur_radius_ = blur_radius; we just use field

        if blur_radius < BLUR_RADIUS[0] as f32 {
            // Case1. numberOfPasses = 2, 3, or 4; blur scale = 0.5; offsets interpolated from offsetTableFourPasses.
            let num_passes = (blur_radius as usize).clamp(2, 4);
            b_param.number_of_passes = num_passes;
            self.set_blur_scale(BASE_BLUR_SCALE);
            let is_set = Self::set_blur_params_helper(blur_radius, b_param, &OFFSET_TABLE_FOUR_PASSES, 8.0, 10.0);
            if blur_radius >= BLUR_RADIUS[0] as f32 - stride as f32 {
                // pre-filtering when the radius is larger than the calculated value
                let blur_param = 1.8f32;
                let perf = (blur_radius - BLUR_RADIUS[0] as f32) * 0.33333333 + 1.0;
                let idx = stride * num_passes;
                b_param.offsets.push((blur_param * perf, blur_param * perf));
                b_param.number_of_passes = num_passes + 1;
            }
            return is_set;
        }

        if blur_radius < BLUR_RADIUS[1] as f32 {
            // Case2. numberOfPasses = 4; blur scale = 0.25; offsets from offsetTableFourPasses[0].
            let num_passes = 4;
            self.set_blur_scale(BLUR_SCALE_1);
            let scale = blur_radius * BLUR_SCALE_3;
            b_param.offsets.clear();
            for i in 0..num_passes {
                b_param.offsets.push((
                    scale * OFFSET_TABLE_FOUR_PASSES[0][stride * i],
                    scale * OFFSET_TABLE_FOUR_PASSES[0][stride * i + 1],
                ));
            }

            let new_stride = 3;
            const BLUR_PARAM_A: f32 = 0.4;
            const BLUR_PARAM_B: f32 = 0.35;
            if blur_radius >= BLUR_RADIUS[1] as f32 - new_stride as f32 {
                // pre-filtering when the radius is larger than the calculated value
                let perf = (blur_radius - BLUR_RADIUS[1] as f32 + new_stride as f32 + 1.0);
                b_param.offsets.push((BLUR_PARAM_A * perf + BLUR_PARAM_B, BLUR_PARAM_A * perf + BLUR_PARAM_B));
                b_param.number_of_passes = num_passes + 1;
            } else {
                b_param.number_of_passes = num_passes;
            }
            return true;
        }

        if blur_radius < BLUR_RADIUS[4] as f32 {
            // Case3. numberOfPasses = 5; blur scale = 0.125; offsets interpolated from offsetTableFivePasses.
            b_param.number_of_passes = 5;
            self.set_blur_scale(BLUR_SCALE_2);
            return Self::set_blur_params_helper(
                blur_radius,
                b_param,
                &OFFSET_TABLE_FIVE_PASSES,
                BLUR_RADIUS[2] as f32,
                BLUR_RADIUS[3] as f32,
            );
        }

        // Case4. numberOfPasses = 5; blur scale < 0.125; offsets from offsetTableFivePasses.
        self.set_blur_params_five_pass_large(b_param)
    }

    fn set_blur_scale(&self, scale: f32) {
        self.blur_scale.set(scale);
    }

    fn set_blur_params_five_pass_large(&self, b_param: &mut MesaBlurNewBlurParams) -> bool {
        let stride: usize = 2;
        let number_of_passes = 5;
        let blur_radius = self.radius as f32;
        let scale;
        if blur_radius < BLUR_RADIUS[5] as f32 {
            self.blur_scale.set(BLUR_SCALE_3);
            scale = blur_radius / (BLUR_RADIUS[3] as f32) * BASE_BLUR_SCALE;
        } else {
            self.blur_scale.set(BLUR_SCALE_4);
            scale = blur_radius / (BLUR_RADIUS[3] as f32) * BLUR_SCALE_1;
        }
        let index: usize = ((BLUR_RADIUS[3] - BLUR_RADIUS[2]) as f32 * BLUR_SCALE_2) as usize;
        b_param.offsets.clear();
        for i in 0..number_of_passes {
            b_param.offsets.push((
                scale * OFFSET_TABLE_FIVE_PASSES[index][stride * i],
                scale * OFFSET_TABLE_FIVE_PASSES[index][stride * i + 1],
            ));
        }
        b_param.number_of_passes = number_of_passes;
        true
    }

    fn set_blur_params_helper(
        blur_radius: f32,
        b_param: &mut MesaBlurNewBlurParams,
        offset_table: &[&[f32]],
        st: f32,
        ed: f32,
    ) -> bool {
        if st <= 0.0 || ed <= st || offset_table.len() < 2 {
            return false;
        }
        let stride: usize = 2;
        let index: usize;
        let mut scale: f32 = 1.0;
        let w1: f32;
        if blur_radius < st {
            scale = blur_radius / (if st > 0.0 { st } else { 1.0 });
            index = 0;
            w1 = 0.0;
        } else if blur_radius > ed {
            scale = blur_radius / (if ed > 0.0 { ed } else { 1.0 });
            index = offset_table.len() - 1;
            w1 = 0.0;
        } else {
            let dist = (ed - st) / ((offset_table.len() - 1) as f32);
            let findex = (blur_radius - st) / dist;
            index = findex as usize;
            w1 = findex - index as f32;
        }
        // Using interpolation to get the blur params.
        if w1.abs() < 1e-6 {
            b_param.offsets.clear();
            for i in 0..b_param.number_of_passes {
                let row = if index < offset_table.len() { index } else { offset_table.len() - 1 };
                let col = stride * i;
                if col + 1 < offset_table[row].len() {
                    b_param.offsets.push((
                        scale * offset_table[row][col],
                        scale * offset_table[row][col + 1],
                    ));
                } else {
                    return false;
                }
            }
        } else {
            let w2 = 1.0 - w1;
            b_param.offsets.clear();
            for i in 0..b_param.number_of_passes {
                let row0 = index.min(offset_table.len() - 1);
                let row1 = (index + 1).min(offset_table.len() - 1);
                let col = stride * i;
                if col + 1 < offset_table[row0].len() && col + 1 < offset_table[row1].len() {
                    b_param.offsets.push((
                        w2 * offset_table[row0][col] + w1 * offset_table[row1][col],
                        w2 * offset_table[row0][col + 1] + w1 * offset_table[row1][col + 1],
                    ));
                } else {
                    return false;
                }
            }
        }
        true
    }

    fn build_matrix(dst_rect: &crate::Rect, scaled_width: f32, scaled_height: f32) -> crate::Matrix {
        let mut m = crate::Matrix::identity();
        let src_width = dst_rect.width();
        let src_height = dst_rect.height();
        if src_width > 0.0 && src_height > 0.0 {
            let scale_x = scaled_width / src_width;
            let scale_y = scaled_height / src_height;
            m.post_translate(-dst_rect.left, -dst_rect.top);
            m.pre_scale(scale_x, scale_y);
            m.post_translate(dst_rect.left, dst_rect.top);
        } else {
            m.pre_scale(0.0, 0.0);
        }
        m
    }

    fn build_blur_matrix(src: &crate::Rect, scaled_info: &crate::ImageInfo, image: &crate::Image) -> crate::Matrix {
        let mut m = crate::Matrix::identity();
        m.post_translate(-src.left, -src.top);
        let scale_w = scaled_info.width() as f32 / (image.width() as f32).max(1.0);
        let scale_h = scaled_info.height() as f32 / (image.height() as f32).max(1.0);
        m.post_scale(scale_w, scale_h);
        m
    }

    fn build_stretch_matrix_full(&self, src: &crate::Rect, dst: &crate::Rect, image_width: f32, image_height: f32) -> crate::Matrix {
        let mut m = crate::Matrix::identity();
        m.post_translate(-src.left, -src.top);
        let scale_w = (dst.width() - self.offset_x.get() - self.offset_z.get()) / image_width.max(1.0);
        let scale_h = (dst.height() - self.offset_y.get() - self.offset_w.get()) / image_height.max(1.0);
        m.post_scale(scale_w, scale_h);
        m.post_translate(dst.left + self.offset_x.get(), dst.top + self.offset_y.get());
        m
    }

    fn build_middle_matrix_from_info(
        scaled_info: &crate::ImageInfo,
        middle_info: &crate::ImageInfo,
    ) -> crate::Matrix {
        let mut m = crate::Matrix::identity();
        let scale_w = scaled_info.width() as f32 / (middle_info.width() as f32).max(1.0);
        let scale_h = scaled_info.height() as f32 / (middle_info.height() as f32).max(1.0);
        m.pre_scale(scale_w, scale_h);
        m
    }

    fn tile_mode_i32_to_tile_mode(value: i32) -> crate::drawing::TileMode {
        match value {
            0 => crate::drawing::TileMode::Clamp,
            1 => crate::drawing::TileMode::Repeat,
            2 => crate::drawing::TileMode::Mirror,
            _ => crate::drawing::TileMode::Clamp,
        }
    }


    fn down_sampling_2x(
        &self,
        canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        src: crate::Rect,
        scaled_info: &crate::ImageInfo,
        linear: &crate::SamplingOptions,
    ) -> Option<std::sync::Arc<dyn crate::drawing::ShaderEffect>> {
        let blur_matrix = Self::build_blur_matrix(&src, scaled_info, image);
        let effect = mesa_blur_get_effect(&MESA_BLUR_BLUR_EFFECT)?;
        let mut builder = effect.make_shader();
        let input_shader = crate::drawing::ImageShader::new_with_options(
            image.clone(),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            Some(&blur_matrix),
            Some(*linear),
        )?;
        builder.set_child("imageInput", input_shader);
        self.apply_fuzed_pass(canvas, builder, image, None, scaled_info, scaled_info, linear, &crate::Matrix::identity(), src)
    }

    fn down_sampling_4x(
        &self,
        canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        src: crate::Rect,
        scaled_info: &crate::ImageInfo,
        linear: &crate::SamplingOptions,
        is_easy: bool,
    ) -> Option<std::sync::Arc<dyn crate::drawing::ShaderEffect>> {
        let blur_matrix = Self::build_blur_matrix(&src, scaled_info, image);
        if is_easy {
            let simple_effect = mesa_blur_get_effect(&MESA_BLUR_SIMPLE_FILTER)?;
            let mut builder = simple_effect.make_shader();
            let input_shader = crate::drawing::ImageShader::new_with_options(
                image.clone(),
                crate::TileMode::Clamp,
                crate::TileMode::Clamp,
                Some(&blur_matrix),
                Some(*linear),
            )?;
            builder.set_child("imageInput", input_shader);
            self.apply_fuzed_pass(canvas, builder, image, None, scaled_info, scaled_info, linear, &crate::Matrix::identity(), src)
        } else {
            let effect = mesa_blur_get_effect(&MESA_BLUR_BLUR_EFFECT)?;
            let mut builder = effect.make_shader();
            let input_shader = crate::drawing::ImageShader::new_with_options(
                image.clone(),
                crate::TileMode::Clamp,
                crate::TileMode::Clamp,
                Some(&blur_matrix),
                Some(*linear),
            )?;
            builder.set_child("imageInput", input_shader);
            builder.set_uniform("in_blurOffset", (BLUR_SCALE_1, BLUR_SCALE_1));
            self.apply_fuzed_pass(canvas, builder, image, None, scaled_info, scaled_info, linear, &crate::Matrix::identity(), src)
        }
    }

    fn down_sampling_8x(
        &self,
        canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        src: crate::Rect,
        scaled_info: &crate::ImageInfo,
        middle_info: &crate::ImageInfo,
        linear: &crate::SamplingOptions,
        is_easy: bool,
    ) -> Option<std::sync::Arc<dyn crate::drawing::ShaderEffect>> {
        let blur_matrix = Self::build_blur_matrix(&src, middle_info, image);

        let tmp_blur_pre = if !is_easy {
            let effect = mesa_blur_get_effect(&MESA_BLUR_BLUR_EFFECT)?;
            let input_shader = crate::drawing::ImageShader::new_with_options(
                image.clone(),
                crate::TileMode::Clamp,
                crate::TileMode::Clamp,
                Some(&blur_matrix),
                Some(*linear),
            )?;
            let mut builder = effect.make_shader();
            builder.set_child("imageInput", input_shader);
            builder.set_uniform("in_blurOffset", (BLUR_SCALE_1, BLUR_SCALE_1));
            let gpu_context = canvas.get_gpu_context();
            builder.make_image_with_context(gpu_context, &blur_matrix, middle_info, false)?
        } else {
            let simple_effect = mesa_blur_get_effect(&MESA_BLUR_SIMPLE_FILTER)?;
            let input_shader = crate::drawing::ImageShader::new_with_options(
                image.clone(),
                crate::TileMode::Clamp,
                crate::TileMode::Clamp,
                Some(&blur_matrix),
                Some(*linear),
            )?;
            let mut builder = simple_effect.make_shader();
            builder.set_child("imageInput", input_shader);
            let gpu_context = canvas.get_gpu_context();
            builder.make_image_with_context(gpu_context, &blur_matrix, middle_info, false)?
        };

        let middle_matrix = Self::build_middle_matrix_from_info(scaled_info, middle_info);
        let simple_effect = mesa_blur_get_effect(&MESA_BLUR_SIMPLE_FILTER)?;
        let input_shader = crate::drawing::ImageShader::new_with_options(
            tmp_blur_pre.clone(),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            Some(&middle_matrix),
            Some(*linear),
        )?;
        let mut builder = simple_effect.make_shader();
        builder.set_child("imageInput", input_shader);
        self.apply_fuzed_pass(
            canvas,
            builder,
            image,
            None,
            scaled_info,
            scaled_info,
            linear,
            &crate::Matrix::identity(),
            src,
        )
    }

    fn down_sampling_more_x(
        &self,
        canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        src: crate::Rect,
        scaled_info: &crate::ImageInfo,
        middle_info: &crate::ImageInfo,
        middle_info2: &crate::ImageInfo,
        linear: &crate::SamplingOptions,
        is_easy: bool,
    ) -> Option<std::sync::Arc<dyn crate::drawing::ShaderEffect>> {
        let blur_matrix = Self::build_blur_matrix(&src, middle_info, image);

        let tmp_blur_pre = if !is_easy {
            let effect = mesa_blur_get_effect(&MESA_BLUR_BLUR_EFFECT)?;
            let input_shader = crate::drawing::ImageShader::new_with_options(
                image.clone(),
                crate::TileMode::Clamp,
                crate::TileMode::Clamp,
                Some(&blur_matrix),
                Some(*linear),
            )?;
            let mut builder = effect.make_shader();
            builder.set_child("imageInput", input_shader);
            builder.set_uniform("in_blurOffset", (BLUR_SCALE_1, BLUR_SCALE_1));
            let gpu_context = canvas.get_gpu_context();
            builder.make_image_with_context(gpu_context, &blur_matrix, middle_info, false)?
        } else {
            let simple_effect = mesa_blur_get_effect(&MESA_BLUR_SIMPLE_FILTER)?;
            let input_shader = crate::drawing::ImageShader::new_with_options(
                image.clone(),
                crate::TileMode::Clamp,
                crate::TileMode::Clamp,
                Some(&blur_matrix),
                Some(*linear),
            )?;
            let mut builder = simple_effect.make_shader();
            builder.set_child("imageInput", input_shader);
            let gpu_context = canvas.get_gpu_context();
            builder.make_image_with_context(gpu_context, &blur_matrix, middle_info, false)?
        };

        let blur_matrix_a = Self::build_middle_matrix_from_info(middle_info2, middle_info);
        let effect = mesa_blur_get_effect(&MESA_BLUR_BLUR_EFFECT)?;
        let input_shader = crate::drawing::ImageShader::new_with_options(
            tmp_blur_pre.clone(),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            Some(&blur_matrix_a),
            Some(*linear),
        )?;
        let mut builder = effect.make_shader();
        builder.set_child("imageInput", input_shader);
        builder.set_uniform("in_blurOffset", (BLUR_SCALE_1, BLUR_SCALE_1));

        let blur_matrix2 = Self::build_middle_matrix_from_info(scaled_info, middle_info2);
        self.apply_fuzed_pass(
            canvas,
            builder,
            image,
            None,
            middle_info2,
            scaled_info,
            linear,
            &blur_matrix2,
            src,
        )
    }

    fn apply_fuzed_pass(
        &self,
        canvas: &crate::Canvas,
        mut blur_builder: crate::drawing::RuntimeShaderBuilder,
        input: &std::sync::Arc<crate::Image>,
        prev_shader: Option<std::sync::Arc<dyn crate::drawing::ShaderEffect>>,
        middle_info: &crate::ImageInfo,
        scaled_info: &crate::ImageInfo,
        linear: &crate::SamplingOptions,
        matrix: &crate::Matrix,
        src: crate::Rect,
    ) -> Option<std::sync::Arc<dyn crate::drawing::ShaderEffect>> {
        let gpu_context = canvas.get_gpu_context();
        let tmp_blur_img: std::sync::Arc<crate::Image>;
        if self.is_grey_x {
            if let Some(ref prev) = prev_shader {
                let grey_effect = mesa_blur_get_effect(&MESA_BLUR_GREY_ADJUST_EFFECT)?;
                let mut grey_builder = grey_effect.make_shader();
                grey_builder.set_shader_child("imageShader", prev.as_ref());
                grey_builder.set_uniform("coefficient1", self.grey_coef1);
                grey_builder.set_uniform("coefficient2", self.grey_coef2);
                tmp_blur_img = grey_builder.make_image_with_context(gpu_context, matrix, middle_info, false)?;
            } else {
                let intermediate = blur_builder.make_image_with_context(gpu_context, matrix, middle_info, false)?;
                let image_shader = crate::drawing::ImageShader::new_with_options(
                    intermediate.clone(),
                    crate::drawing::TileMode::Clamp,
                    crate::drawing::TileMode::Clamp,
                    None,
                    Some(*linear),
                )?;
                let grey_effect = mesa_blur_get_effect(&MESA_BLUR_GREY_ADJUST_EFFECT)?;
                let mut grey_builder = grey_effect.make_shader();
                grey_builder.set_child("imageShader", image_shader);
                grey_builder.set_uniform("coefficient1", self.grey_coef1);
                grey_builder.set_uniform("coefficient2", self.grey_coef2);
                tmp_blur_img = grey_builder.make_image_with_context(gpu_context, &crate::Matrix::identity(), middle_info, false)?;
            }
        } else {
            if let Some(prev) = prev_shader {
                return Some(prev);
            } else {
                tmp_blur_img = blur_builder.make_image_with_context(gpu_context, matrix, middle_info, false)?;
            }
        }

        if self.is_stretch_x.get() != MesaBlurPixelStretchFuzedMode::BeforeBlur {
            let shader = crate::drawing::ImageShader::new_with_options(
                tmp_blur_img,
                crate::drawing::TileMode::Clamp,
                crate::drawing::TileMode::Clamp,
                None,
                Some(*linear),
            )?;
            let shader_effect: std::sync::Arc<dyn crate::drawing::ShaderEffect> = shader;
            return Some(shader_effect);
        }

        let stretch_matrix = self.build_stretch_matrix_from_info(middle_info, input)?;
        let tile = Self::tile_mode_i32_to_tile_mode(self.tile_mode);
        let tmp_shader = crate::drawing::ImageShader::new_with_options(tmp_blur_img.clone(), tile, tile, Some(&stretch_matrix), Some(*linear))?;
        let simple_effect = mesa_blur_get_effect(&MESA_BLUR_SIMPLE_FILTER)?;
        let mut simple_builder = simple_effect.make_shader();
        simple_builder.set_shader_child("imageInput", &*tmp_shader);
        let final_img = simple_builder.make_image_with_context(gpu_context, &crate::Matrix::identity(), scaled_info, false)?;
        let final_shader = crate::drawing::ImageShader::new_with_options(final_img, crate::drawing::TileMode::Clamp, crate::drawing::TileMode::Clamp, None, Some(*linear))?;
        let final_shader_effect: std::sync::Arc<dyn crate::drawing::ShaderEffect> = final_shader;
        Some(final_shader_effect)
    }

    fn build_stretch_matrix_from_info(
        &self,
        info: &crate::ImageInfo,
        input: &std::sync::Arc<crate::Image>,
    ) -> Option<crate::Matrix> {
        let image_width = input.width() as f32;
        let image_height = input.height() as f32;
        let scale_w = (image_width - self.offset_x.get() - self.offset_z.get()) / image_width.max(1.0);
        let scale_h = (image_height - self.offset_y.get() - self.offset_w.get()) / image_height.max(1.0);
        let mut matrix = crate::Matrix::identity();
        matrix.pre_scale(scale_w, scale_h);
        let translate_x = self.offset_x.get() * (info.width() as f32 / image_width.max(1.0));
        let translate_y = self.offset_y.get() * (info.height() as f32 / image_height.max(1.0));
        matrix.post_translate(translate_x, translate_y);
        Some(matrix)
    }

    fn down_sampling_fuzed_blur(
        &self,
        canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        src: crate::Rect,
        scaled_info: &crate::ImageInfo,
        linear: &crate::SamplingOptions,
        b_param: &MesaBlurNewBlurParams,
    ) -> Option<std::sync::Arc<crate::Image>> {
        let scale = self.blur_scale.get();
        let is_easy = Self::is_easy_sampling();
        let origin_info = crate::ImageInfo::new(image.width(), image.height());
        let middle_info = crate::ImageInfo::new(
            (scaled_info.width() as f32 * BLUR_SCALE_1).ceil() as u32,
            (scaled_info.height() as f32 * BLUR_SCALE_1).ceil() as u32,
        );
        let tmp_shader = if scale > BLUR_SCALE_2 + 0.001 {
            self.down_sampling_2x(canvas, image, src, scaled_info, linear)?
        } else if scale > BLUR_SCALE_3 + 0.001 {
            self.down_sampling_4x(canvas, image, src, scaled_info, linear, is_easy)?
        } else if scale > BLUR_SCALE_4 + 0.001 {
            self.down_sampling_8x(canvas, image, src, scaled_info, &middle_info, linear, is_easy)?
        } else {
            let middle_info2 = crate::ImageInfo::new(
                (scaled_info.width() as f32 * BLUR_SCALE_3).ceil() as u32,
                (scaled_info.height() as f32 * BLUR_SCALE_3).ceil() as u32,
            );
            self.down_sampling_more_x(canvas, image, src, scaled_info, &middle_info, &middle_info2, linear, is_easy)?
        };

        let effect = mesa_blur_get_effect(&MESA_BLUR_BLUR_EFFECT)?;
        let mut blur_builder = effect.make_shader();
        blur_builder.set_shader_child("imageInput", tmp_shader.as_ref());
        blur_builder.set_uniform("in_blurOffset", (b_param.offsets[0], b_param.offsets[1]));
        let gpu_context = canvas.get_gpu_context();
        blur_builder.make_image_with_context(gpu_context, &crate::Matrix::identity(), scaled_info, false)
    }

    fn ping_pong_blur(
        &self,
        canvas: &crate::Canvas,
        image: &std::sync::Arc<crate::Image>,
        b_param: &MesaBlurNewBlurParams,
    ) -> Option<std::sync::Arc<crate::Image>> {
        let effect = mesa_blur_get_effect(&MESA_BLUR_BLUR_EFFECT)?;
        if b_param.number_of_passes <= 1 {
            return Some(image.clone());
        }
        let mut current = image.clone();
        let stride = 2;
        for i in 1..b_param.number_of_passes {
            let offset = (
                b_param.offsets[stride * i],
                b_param.offsets[stride * i + 1],
            );
            let mut builder = effect.make_shader();
            let linear = crate::SamplingOptions::new(crate::FilterMode::Linear);
            let input_shader = crate::drawing::ImageShader::new_with_options(
                current.clone(),
                crate::drawing::TileMode::Clamp,
                crate::drawing::TileMode::Clamp,
                None,
                Some(linear),
            )?;
            builder.set_child("imageInput", input_shader);
            builder.set_uniform("in_blurOffset", offset);
            let gpu_context = canvas.get_gpu_context();
            let img_info = crate::ImageInfo::new(current.width(), current.height());
            current = builder.make_image_with_context(gpu_context, &crate::Matrix::identity(), &img_info, false)?;
        }
        Some(current)
    }

    fn scale_and_add_random_color(
        &self,
        canvas: &crate::Canvas,
        blur_image: &std::sync::Arc<crate::Image>,
        dst: crate::Rect,
    ) -> Option<std::sync::Arc<crate::Image>> {
        let mix_effect = mesa_blur_get_effect(&MESA_BLUR_MIX_EFFECT)?;
        if self.blur_scale.get().abs() < 1e-6 || blur_image.width() < 1 || blur_image.height() < 1 {
            return None;
        }
        let mut builder = mix_effect.make_shader();
        let linear = crate::SamplingOptions::new(crate::FilterMode::Linear);
        if self.is_stretch_x.get() == MesaBlurPixelStretchFuzedMode::AfterBlur {
            let src_rect = crate::Rect { left: 0.0, top: 0.0, right: blur_image.width() as f32, bottom: blur_image.height() as f32 };
            let scale_matrix = self.build_stretch_matrix_full(&src_rect, &dst, blur_image.width() as f32, blur_image.height() as f32);
            let tile_mode = Self::tile_mode_i32_to_tile_mode(self.tile_mode);
            let input_shader = crate::drawing::ImageShader::new_with_options(
                blur_image.clone(),
                tile_mode,
                tile_mode,
                Some(&scale_matrix),
                Some(linear),
            )?;
            builder.set_child("blurredInput", input_shader);
        } else {
            let scale_w = dst.width() / (blur_image.width() as f32);
            let scale_h = dst.height() / (blur_image.height() as f32);
            let mut scale_matrix = crate::Matrix::identity();
            scale_matrix.post_scale(scale_w, scale_h);
            scale_matrix.post_translate(dst.left, dst.top);
            let input_shader = crate::drawing::ImageShader::new_with_options(
                blur_image.clone(),
                crate::drawing::TileMode::Clamp,
                crate::drawing::TileMode::Clamp,
                Some(&scale_matrix),
                Some(linear),
            )?;
            builder.set_child("blurredInput", input_shader);
        }
        builder.set_uniform("inColorFactor", 1.75f32);
        let gpu_context = canvas.get_gpu_context();
        let img_info = crate::ImageInfo::new(dst.width() as u32, dst.height() as u32);
        builder.make_image_with_context(gpu_context, &crate::Matrix::identity(), &img_info, false)
    }
}

impl crate::shader_filter::GEShaderFilter for GEMESABlurShaderFilter {
    fn type_name(&self) -> &str {
        "MESA_BLUR"
    }

    fn on_process_image(
        &self,
        canvas: &crate::Canvas,
        image: Option<std::sync::Arc<crate::Image>>,
        src: crate::Rect,
        dst: crate::Rect,
    ) -> Option<std::sync::Arc<crate::Image>> {
        if !self.is_input_valid(&image) {
            return image;
        }
        let img = image.as_ref().unwrap();
        let img_width = img.width();
        let img_height = img.height();
        self.calculate_pixel_stretch(img_width as f32, img_height as f32);

        if self.radius <= 0
            || self.radius >= 8000
            || crate::system_properties::get_bool_system_property(
                "persist.sys.graphic.kawaseOriginalEnable",
                false,
            )
        {
            let result = self.output_image_without_blur(canvas, img, src, dst);
            return result.or(image);
        }

        let input = img.clone();
        let _input = self.check_input_image(canvas, &input, &src);
        // Use original image for now (stubbed check)
        let input = &_input;

        let mut b_param = MesaBlurNewBlurParams::new();
        if !self.set_blur_params(&mut b_param) {
            return image;
        }

        let origin_info = crate::ImageInfo::new(input.width(), input.height());
        let width = (dst.width().ceil() as u32).max(input.width());
        let height = (dst.height().ceil() as u32).max(input.height());
        let scaled_info = crate::ImageInfo::new(width, height);
        let linear = crate::SamplingOptions::new(crate::FilterMode::Linear);

        let down_sampled = self.down_sampling_fuzed_blur(canvas, input, src, &scaled_info, &linear, &b_param);
        let down_sampled = match down_sampled {
            Some(d) => d,
            None => return image,
        };
        let ping_pong = self.ping_pong_blur(canvas, &down_sampled, &b_param);
        let ping_pong = match ping_pong {
            Some(p) => p,
            None => return image,
        };
        let final_img = self.scale_and_add_random_color(canvas, &ping_pong, dst);
        final_img.or(image)
    }

    fn preprocess(&self, _canvas: &crate::Canvas, _src: crate::Rect, _dst: crate::Rect) {}

    fn params(&self) -> &crate::shader_filter::FilterParams {
        &self.params
    }
}
// END GENERATED BODY unit.rust.filters.mesa_blur

// unit_id: unit.rust.filters.grey_shader
// description: 实现灰度着色器滤镜，通过 GPU shader 应用亮度调整（RGB 转 YUV，应用立方曲线调整 Y 通道，再转回 RGB）。支持惰性全局 shader 编译和失败降级。
// requirements_refs: requirements://graphics_effect/files/include_ge_grey_shader_filter_h, requirements://graphics_effect/files/src_ge_grey_shader_filter_cpp
// BEGIN GENERATED BODY unit.rust.filters.grey_shader
pub struct GEGreyShaderFilter {
    coefficient1: f32,
    coefficient2: f32,
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
}

static GERY_EFFECT: Mutex<Option<Result<Arc<crate::shader::RuntimeEffect>, String>>> = Mutex::new(None);

impl GEGreyShaderFilter {
    fn init_grey_adjustment_effect() -> bool {
        let mut guard = GERY_EFFECT.lock().unwrap();
        if let Some(Ok(_)) = guard.as_ref() {
            return true;
        }
        let shader_string = r#"
            uniform shader imageShader;
            uniform float coefficient1;
            uniform float coefficient2;

            float poww(float x, float y) {
                if (x < 0.0) {
                    return -pow(-x, y);
                } else {
                    return pow(x, y);
                }
            }

            float calculateT_y(float rgb) {
                if (rgb > 127.5) { rgb = 255.0 - rgb; }
                const float b = 38.0;
                const float c = 45.0;
                const float d = 127.5;
                float A = 3.0*b - 3.0*c + d;
                float B = 3.0*(c - 2.0*b);
                float C = 3.0*b;
                float p = (3.0*A*C - B*B) / (3.0*A*A);
                float q = -rgb/A - B*C/(3.0*A*A) + 2.0*B*B*B/(27.0*A*A*A);
                float s1 = -q/2.0;
                float s2 = sqrt(s1*s1 + (p/3.0)*(p/3.0)*(p/3.0));
                float t = poww(s1+s2, 1.0/3.0) + poww(s1-s2, 1.0/3.0) - B/(3.0*A);
                return t;
            }

            float calculateGreyAdjustY(float rgb) {
                float t_r = calculateT_y(rgb);
                if (rgb < 127.5) {
                    return rgb + coefficient1 * pow((1.0 - t_r), 3.0);
                } else {
                    return rgb - coefficient2 * pow((1.0 - t_r), 3.0);
                }
            }

            half4 main(float2 coord) {
                vec3 color = vec3(imageShader.eval(coord).r, imageShader.eval(coord).g, imageShader.eval(coord).b);
                float Y = (0.299*color.r + 0.587*color.g + 0.114*color.b) * 255.0;
                float U = (-0.147*color.r - 0.289*color.g + 0.436*color.b) * 255.0;
                float V = (0.615*color.r - 0.515*color.g - 0.100*color.b) * 255.0;
                Y = calculateGreyAdjustY(Y);
                color.r = (Y + 1.14*V) / 255.0;
                color.g = (Y - 0.39*U - 0.58*V) / 255.0;
                color.b = (Y + 2.03*U) / 255.0;
                return half4(color, 1.0);
            }
        "#;
        match crate::shader::RuntimeEffect::create_for_shader(shader_string) {
            Ok(effect) => {
                *guard = Some(Ok(effect));
                true
            }
            Err(e) => {
                eprintln!("InitGreyAdjustmentEffect: shader compilation failed: {}", e);
                *guard = None;
                false
            }
        }
    }

    fn effect() -> Option<Arc<crate::shader::RuntimeEffect>> {
        let guard = GERY_EFFECT.lock().unwrap();
        match guard.as_ref() {
            Some(Ok(effect)) => Some(effect.clone()),
            _ => None,
        }
    }

    fn log_error(msg: &str) {
        eprintln!("[GEGreyShaderFilter ERROR] {}", msg);
    }
}

impl GEGreyShaderFilter {
    pub fn new(params: &crate::params::GEGreyShaderFilterParams) -> Self {
        let coefficient1 = params.greyCoef1;
        let coefficient2 = params.greyCoef2;
        let obj = Self {
            coefficient1,
            coefficient2,
            canvas_info: crate::params::CanvasInfo {
                geoWidth: 0.0,
                geoHeight: 0.0,
                tranX: 0.0,
                tranY: 0.0,
                mat: crate::params::Matrix::identity(),
            },
            support_headroom: 1.0,
            params: crate::shader_filter::FilterParams::Grey(params.clone()),
        };
        if !Self::init_grey_adjustment_effect() {
            Self::log_error("InitGreyAdjustmentEffect failed; grey filter may not work");
        }
        obj
    }
}

impl crate::shader_filter::GEShaderFilter for GEGreyShaderFilter {
    fn type_name(&self) -> &str {
        "GREY"
    }

    fn on_process_image(&self, _canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        let image = match image {
            Some(img) => img,
            None => {
                Self::log_error("Input image is None");
                return None;
            }
        };

        let effect = match Self::effect() {
            Some(eff) => eff,
            None => {
                Self::log_error("Grey shader effect not available");
                return None;
            }
        };

        // Create image shader from input image with linear sampling and clamp tile
        let image_shader_op = crate::ImageShader::new_with_options(
            image.clone(),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            None,
            Some(crate::SamplingOptions::new(crate::FilterMode::Linear)),
        );
        let image_shader = match image_shader_op {
            Some(s) => s,
            None => {
                Self::log_error("Failed to create ImageShader, returning original image");
                return Some(image);
            }
        };

        let mut builder = crate::RuntimeShaderBuilder::new(effect);
        builder.set_uniform("coefficient1", self.coefficient1);
        builder.set_uniform("coefficient2", self.coefficient2);
        builder.set_child("imageShader", image_shader);

        let result_image = builder.make_image();
        match result_image {
            Some(img) => Some(img),
            None => {
                Self::log_error("make_image failed, returning original image");
                Some(image)
            }
        }
    }

    fn preprocess(&self, _canvas: &crate::Canvas, _src: crate::Rect, _dst: crate::Rect) {
        // empty default
    }

    fn params(&self) -> &crate::shader_filter::FilterParams {
        &self.params
    }
}
// END GENERATED BODY unit.rust.filters.grey_shader

// unit_id: unit.rust.filters.aibar_shader
// description: 实现 AI Bar 着色器滤镜，对输入图像执行二值化和饱和度调整。使用全局编译的 shader，通过五个浮点参数（低、高、阈值、不透明度、饱和度）控制效果。失败时返回原图。
// requirements_refs: requirements://graphics_effect/files/include_ge_aibar_shader_filter_h, requirements://graphics_effect/files/src_ge_aibar_shader_filter_cpp
// BEGIN GENERATED BODY unit.rust.filters.aibar_shader
static BINARIZATION_EFFECT: std::sync::OnceLock<std::result::Result<std::sync::Arc<crate::drawing::RuntimeEffect>, String>> = std::sync::OnceLock::new();

const BINARIZATION_SKSL: &str = r#"
uniform shader image;
uniform half aiBarLow;
uniform half aiBarHigh;
uniform half aiBarThreshold;
uniform half aiBarOpacity;
uniform half aiBarSaturation;

half4 main(float2 coord) {
    half4 c = image.eval(coord);
    half gray = dot(c.rgb, half3(0.299, 0.587, 0.114));
    half bin = gray >= aiBarThreshold ? aiBarLow : aiBarHigh;
    half luminance = dot(c.rgb, half3(0.3086, 0.6094, 0.0820));
    half3 satAdjust = mix(half3(luminance), c.rgb, aiBarSaturation);
    half3 res = satAdjust - (aiBarOpacity + 1.0) * gray + bin;
    return half4(mix(c.rgb, res, 0.42857), 1.0);
}
"#;

pub struct GEAIBarShaderFilter {
    pub ai_bar_low: f32,
    pub ai_bar_high: f32,
    pub ai_bar_threshold: f32,
    pub ai_bar_opacity: f32,
    pub ai_bar_saturation: f32,
    pub canvas_info: crate::params::CanvasInfo,
    pub support_headroom: f32,
    params: crate::shader_filter::FilterParams,
}

impl GEAIBarShaderFilter {
    pub fn new(params: &crate::params::GEAIBarShaderFilterParams) -> Self {
        GEAIBarShaderFilter {
            ai_bar_low: params.aiBarLow,
            ai_bar_high: params.aiBarHigh,
            ai_bar_threshold: params.aiBarThreshold,
            ai_bar_opacity: params.aiBarOpacity,
            ai_bar_saturation: params.aiBarSaturation,
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::Aibar(params.clone()),
        }
    }
}

impl crate::shader_filter::GEShaderFilter for GEAIBarShaderFilter {
    fn type_name(&self) -> &str {
        "AIBAR"
    }

    fn on_process_image(
        &self,
        canvas: &crate::drawing::Canvas,
        image: Option<std::sync::Arc<crate::drawing::Image>>,
        src: crate::drawing::Rect,
        dst: crate::drawing::Rect,
    ) -> Option<std::sync::Arc<crate::drawing::Image>> {
        let original_image = match image {
            Some(ref img) => img.clone(),
            None => {
                std::eprintln!("[GEAIBarShaderFilter] on_process_image: image is null");
                return None;
            }
        };

        // Create ImageShader from original image
        let image_shader = crate::drawing::ImageShader::new_with_options(
            original_image.clone(),
            crate::drawing::TileMode::Clamp,
            crate::drawing::TileMode::Clamp,
            None,
            Some(crate::drawing::SamplingOptions::new(crate::drawing::FilterMode::Linear)),
        );

        // Ensure binarization effect is compiled
        let effect = BINARIZATION_EFFECT.get_or_init(|| {
            match crate::drawing::RuntimeEffect::make_for_shader(BINARIZATION_SKSL) {
                Ok(eff) => Ok(eff),
                Err(e) => {
                    std::eprintln!("[GEAIBarShaderFilter] binarization shader compilation failed: {}", e);
                    Err(e)
                }
            }
        });

        let effect = match effect {
            Ok(eff) => eff.clone(),
            Err(e) => {
                std::eprintln!("[GEAIBarShaderFilter] binarization shader compilation previously failed: {}", e);
                return Some(original_image);
            }
        };

        // Create RuntimeShaderBuilder
        let mut builder = effect.make_shader();

        builder.set_uniform("aiBarLow", self.ai_bar_low);
        builder.set_uniform("aiBarHigh", self.ai_bar_high);
        builder.set_uniform("aiBarThreshold", self.ai_bar_threshold);
        builder.set_uniform("aiBarOpacity", self.ai_bar_opacity);
        builder.set_uniform("aiBarSaturation", self.ai_bar_saturation);
        builder.set_child("image", &image_shader);

        // Get image dimensions
        let width = original_image.width();
        let height = original_image.height();

        // Make image
        let output_image = builder.make_image();

        match output_image {
            Some(img) => Some(img),
            None => {
                std::eprintln!("[GEAIBarShaderFilter] make_image failed");
                Some(original_image)
            }
        }
    }

    fn preprocess(&self, _canvas: &crate::drawing::Canvas, _src: crate::drawing::Rect, _dst: crate::drawing::Rect) {
        // empty
    }

    fn description(&self) -> &str {
        "GEAIBarShaderFilter"
    }

    fn params(&self) -> &crate::shader_filter::FilterParams {
        &self.params
    }
}
// END GENERATED BODY unit.rust.filters.aibar_shader

// -----------------------------------------------------------------------------
// Missing filter types (added by repair subagent task add_missing_filter_structs)
// -----------------------------------------------------------------------------


pub struct GEColorGradientShaderFilter {
    canvas_info: RefCell<crate::params::CanvasInfo>,
    support_headroom: RefCell<f32>,
    colors: RefCell<Vec<f32>>,
    positions: RefCell<Vec<f32>>,
    strengths: RefCell<Vec<f32>>,
    mask: Option<std::sync::Arc<dyn crate::shader_mask::GEShaderMask>>,
    params: crate::shader_filter::FilterParams,
}

const COLOR_CHANNEL: usize = 4;
const POSITION_CHANNEL: usize = 2;
const ARRAY_SIZE: usize = 12;

static COLOR_GRADIENT_SHADER_EFFECT: std::sync::OnceLock<Result<std::sync::Arc<crate::drawing::RuntimeEffect>, String>> = std::sync::OnceLock::new();
static MASK_COLOR_GRADIENT_SHADER_EFFECT: std::sync::OnceLock<Result<std::sync::Arc<crate::drawing::RuntimeEffect>, String>> = std::sync::OnceLock::new();

const COLOR_GRADIENT_PROG: &str = r#"
    uniform shader srcImageShader;
    uniform half2 iResolution;
    uniform half4 color[12];
    uniform half2 position[12];
    uniform half strength[12];

    half blendMultipleColorsByDistance(half2 uv, half2 positions, half strength)
    {
        positions.x *= iResolution.x / iResolution.y;
        half2 dist = uv - positions;
        half weight = strength / (dot(dist, dist) + 0.0001);
        return weight;
    }

    half4 main(vec2 fragCoord)
    {
        half2 uv = fragCoord / iResolution.xy;
        half screenRatio = iResolution.x / iResolution.y;
        uv.x *= screenRatio;
        half totalWeight = 0.0;
        half4 blendColor = half4(0.0);

        half colorSphereWeight = blendMultipleColorsByDistance(uv, position[0], strength[0]);
        totalWeight += colorSphereWeight;
        blendColor += color[0] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[1], strength[1]);
        totalWeight += colorSphereWeight;
        blendColor += color[1] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[2], strength[2]);
        totalWeight += colorSphereWeight;
        blendColor += color[2] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[3], strength[3]);
        totalWeight += colorSphereWeight;
        blendColor += color[3] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[4], strength[4]);
        totalWeight += colorSphereWeight;
        blendColor += color[4] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[5], strength[5]);
        totalWeight += colorSphereWeight;
        blendColor += color[5] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[6], strength[6]);
        totalWeight += colorSphereWeight;
        blendColor += color[6] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[7], strength[7]);
        totalWeight += colorSphereWeight;
        blendColor += color[7] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[8], strength[8]);
        totalWeight += colorSphereWeight;
        blendColor += color[8] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[9], strength[9]);
        totalWeight += colorSphereWeight;
        blendColor += color[9] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[10], strength[10]);
        totalWeight += colorSphereWeight;
        blendColor += color[10] * colorSphereWeight;

        colorSphereWeight = blendMultipleColorsByDistance(uv, position[11], strength[11]);
        totalWeight += colorSphereWeight;
        blendColor += color[11] * colorSphereWeight;

        half4 finalColor = half4(blendColor / totalWeight);
        finalColor.rgb = mix(srcImageShader.eval(fragCoord).rgb, finalColor.rgb, finalColor.a);
        return half4(finalColor.rgb, 1.0);
    }
"#;

const MASK_COLOR_GRADIENT_PROG: &str = r#"
    uniform shader srcImageShader;
    uniform shader maskImageShader;
    uniform half2 iResolution;
    uniform half4 color[12];
    uniform half2 position[12];
    uniform half strength[12];

    half blendMultipleColorsByDistance(half2 uv, half2 positions, half strength)
    {
        positions.x *= iResolution.x / iResolution.y;
        half2 dist = uv - positions;
        half weight = strength / (dot(dist, dist) + 0.0001);
        return weight;
    }

    half4 main(vec2 fragCoord)
    {
        half2 uv = fragCoord / iResolution.xy;
        half screenRatio = iResolution.x / iResolution.y;
        uv.x *= screenRatio;
        half totalWeight = 0.0;
        half4 blendColor = half4(0.0);
        half4 finalColor = half4(0.0);
        half maskValue = maskImageShader.eval(fragCoord).a;
        if (maskValue > 0.0) {
            half colorSphereWeight = blendMultipleColorsByDistance(uv, position[0], strength[0]);
            totalWeight += colorSphereWeight;
            blendColor += color[0] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[1], strength[1]);
            totalWeight += colorSphereWeight;
            blendColor += color[1] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[2], strength[2]);
            totalWeight += colorSphereWeight;
            blendColor += color[2] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[3], strength[3]);
            totalWeight += colorSphereWeight;
            blendColor += color[3] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[4], strength[4]);
            totalWeight += colorSphereWeight;
            blendColor += color[4] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[5], strength[5]);
            totalWeight += colorSphereWeight;
            blendColor += color[5] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[6], strength[6]);
            totalWeight += colorSphereWeight;
            blendColor += color[6] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[7], strength[7]);
            totalWeight += colorSphereWeight;
            blendColor += color[7] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[8], strength[8]);
            totalWeight += colorSphereWeight;
            blendColor += color[8] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[9], strength[9]);
            totalWeight += colorSphereWeight;
            blendColor += color[9] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[10], strength[10]);
            totalWeight += colorSphereWeight;
            blendColor += color[10] * colorSphereWeight;

            colorSphereWeight = blendMultipleColorsByDistance(uv, position[11], strength[11]);
            totalWeight += colorSphereWeight;
            blendColor += color[11] * colorSphereWeight;

            finalColor = blendColor / totalWeight;
            finalColor.a *= maskValue;
        }

        finalColor.rgb = mix(srcImageShader.eval(fragCoord).rgb, finalColor.rgb, finalColor.a);
        return half4(finalColor.rgb, 1.0);
    }
"#;

impl GEColorGradientShaderFilter {
    pub fn new(params: &crate::params::GEColorGradientShaderFilterParams) -> Self {
        GEColorGradientShaderFilter {
            canvas_info: RefCell::new(crate::params::CanvasInfo::default()),
            support_headroom: RefCell::new(0.0),
            colors: RefCell::new(params.colors.clone()),
            positions: RefCell::new(params.positions.clone()),
            strengths: RefCell::new(params.strengths.clone()),
            mask: params.mask.clone(),
            params: crate::shader_filter::FilterParams::ColorGradient(params.clone()),
        }
    }

    fn check_in_params(&self, color: &mut [f32; ARRAY_SIZE * COLOR_CHANNEL], position: &mut [f32; ARRAY_SIZE * POSITION_CHANNEL], strength: &mut [f32; ARRAY_SIZE]) -> bool {
        let strengths = self.strengths.borrow();
        let colors = self.colors.borrow();
        let positions = self.positions.borrow();
        let len = strengths.len();
        if len == 0 || len > ARRAY_SIZE ||
            len * COLOR_CHANNEL != colors.len() ||
            len * POSITION_CHANNEL != positions.len() {
            crate::log::LOGE("GEColorGradientShaderFilter::CheckInParams param size error");
            return false;
        }
        for i in 0..len {
            color[i * COLOR_CHANNEL] = colors[i * COLOR_CHANNEL];
            color[i * COLOR_CHANNEL + 1] = colors[i * COLOR_CHANNEL + 1];
            color[i * COLOR_CHANNEL + 2] = colors[i * COLOR_CHANNEL + 2];
            color[i * COLOR_CHANNEL + 3] = colors[i * COLOR_CHANNEL + 3];
            position[i * POSITION_CHANNEL] = positions[i * POSITION_CHANNEL];
            position[i * POSITION_CHANNEL + 1] = positions[i * POSITION_CHANNEL + 1];
            strength[i] = strengths[i];
        }
        true
    }

    fn do_on_process_image(
        &self,
        _canvas: &crate::drawing::Canvas,
        image: Option<std::sync::Arc<crate::drawing::Image>>,
        _src: crate::drawing::Rect,
        _dst: crate::drawing::Rect,
    ) -> Option<std::sync::Arc<crate::drawing::Image>> {
        let image = match image {
            Some(ref img) => img.clone(),
            None => {
                crate::log::LOGE("GEColorGradientShaderFilter::OnProcessImage input is invalid.");
                return None;
            }
        };
        if (image.width() as f32) < 1e-6 || (image.height() as f32) < 1e-6 {
            crate::log::LOGE("GEColorGradientShaderFilter::OnProcessImage input dimensions invalid.");
            return None;
        }

        let canvas_info = self.canvas_info.borrow();
        let mut color: [f32; ARRAY_SIZE * COLOR_CHANNEL] = [0.0; ARRAY_SIZE * COLOR_CHANNEL];
        let mut position: [f32; ARRAY_SIZE * POSITION_CHANNEL] = [0.0; ARRAY_SIZE * POSITION_CHANNEL];
        let mut strength: [f32; ARRAY_SIZE] = [0.0; ARRAY_SIZE];
        if !self.check_in_params(&mut color, &mut position, &mut strength) {
            return Some(image);
        }

        let mut matrix = canvas_info.mat;
        matrix.post_translate(-canvas_info.tranX, -canvas_info.tranY);
        let invert_matrix = match matrix.invert() {
            Some(m) => m,
            None => {
                crate::log::LOGE("GEColorGradientShaderFilter::OnProcessImage Invert matrix failed");
                return Some(image);
            }
        };

        use crate::drawing::{ImageShader, TileMode, SamplingOptions};
        let src_image_shader = match ImageShader::new_with_options(
            image.clone(),
            TileMode::Clamp,
            TileMode::Clamp,
            Some(&invert_matrix),
            Some(SamplingOptions::new(crate::drawing::FilterMode::Linear)),
        ) {
            Some(s) => s,
            None => {
                crate::log::LOGE("GEColorGradientShaderFilter::OnProcessImage srcImageShader is null");
                return Some(image);
            }
        };

        let builder = self.pre_process_color_gradient_builder(canvas_info.geoWidth, canvas_info.geoHeight);
        let mut builder = match builder {
            Some(b) => b,
            None => return Some(image),
        };
        builder.set_child("srcImageShader", &*src_image_shader);
        builder.set_uniform("iResolution", (canvas_info.geoWidth, canvas_info.geoHeight));
        builder.set_uniform("color", &color[..]);
        builder.set_uniform("position", &position[..]);
        builder.set_uniform("strength", &strength[..]);

        let result = builder.make_image_with_context(_canvas.get_gpu_context(), &matrix, &image.get_image_info(), false);
        match result {
            Some(img) => Some(img),
            None => {
                crate::log::LOGE("GEColorGradientShaderFilter::OnProcessImage resultImage is null");
                Some(image)
            }
        }
    }

    fn pre_process_color_gradient_builder(&self, geo_width: f32, geo_height: f32) -> Option<crate::drawing::RuntimeShaderBuilder> {
        if self.mask.is_some() {
            let builder = GEColorGradientShaderFilter::get_mask_shader_builder()?;
            let mask_image_shader = self.mask.as_ref().unwrap().generate_drawing_shader(geo_width, geo_height)?;
            let mut builder = builder;
            builder.set_child("maskImageShader", &*mask_image_shader);
            return Some(builder);
        } else {
            return GEColorGradientShaderFilter::get_color_shader_builder();
        }
    }

    fn get_color_shader_builder() -> Option<crate::drawing::RuntimeShaderBuilder> {
        let effect = COLOR_GRADIENT_SHADER_EFFECT.get_or_init(|| {
            match crate::drawing::RuntimeEffect::create_for_shader(COLOR_GRADIENT_PROG) {
                Ok(e) => Ok(e),
                Err(s) => Err(s),
            }
        });
        match effect {
            Ok(e) => Some(crate::drawing::RuntimeShaderBuilder::new(e.clone())),
            Err(e) => {
                crate::log::LOGE(&format!("GEColorGradientShaderFilter::MakeColorGradientBuilder effect error: {}", e));
                None
            }
        }
    }

    fn get_mask_shader_builder() -> Option<crate::drawing::RuntimeShaderBuilder> {
        let effect = MASK_COLOR_GRADIENT_SHADER_EFFECT.get_or_init(|| {
            match crate::drawing::RuntimeEffect::create_for_shader(MASK_COLOR_GRADIENT_PROG) {
                Ok(e) => Ok(e),
                Err(s) => Err(s),
            }
        });
        match effect {
            Ok(e) => Some(crate::drawing::RuntimeShaderBuilder::new(e.clone())),
            Err(e) => {
                crate::log::LOGE(&format!("GEColorGradientShaderFilter::MakeMaskColorGradientBuilder effect error: {}", e));
                None
            }
        }
    }
}

impl crate::shader_filter::GEShaderFilter for GEColorGradientShaderFilter {
    fn type_name(&self) -> &str { "ColorGradient" }
    fn on_process_image(&self, canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, src: crate::Rect, dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        self.do_on_process_image(canvas, image, src, dst)
    }
    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
    fn preprocess(&self, canvas: &crate::Canvas, src: crate::Rect, dst: crate::Rect) {
        use crate::tone_mapping::GEToneMappingHelper;
        let support_headroom = self.support_headroom.borrow();
        if !GEToneMappingHelper::need_tone_mapping(*support_headroom) {
            return;
        }
        let mut colors = self.colors.borrow_mut();
        let mut high_color = 1.0f32;
        for (i, &c) in colors.iter().enumerate() {
            if (i + 1) % COLOR_CHANNEL == 0 {
                continue;
            }
            if (c - high_color) > 0.001 {
                high_color = c;
            }
        }
        let compress_ratio = GEToneMappingHelper::get_brightness_mapping(*support_headroom, high_color) / high_color;
        for (i, c) in colors.iter_mut().enumerate() {
            if (i + 1) % COLOR_CHANNEL == 0 {
                continue;
            }
            *c *= compress_ratio;
        }
    }
    fn set_shader_filter_canvasinfo(&self, info: &crate::params::CanvasInfo) {
        *self.canvas_info.borrow_mut() = info.clone();
    }
    fn set_support_headroom(&self, headroom: f32) {
        *self.support_headroom.borrow_mut() = headroom;
    }
}

static MAGNIFIER_EFFECT: std::sync::OnceLock<Option<std::sync::Arc<crate::RuntimeEffect>>> = std::sync::OnceLock::new();

fn convert_to_rgba(color: u32) -> [f32; 4] {
    let a = (color & 0xFF) as f32 / 255.0;
    let b = ((color >> 8) & 0xFF) as f32 / 255.0;
    let g = ((color >> 16) & 0xFF) as f32 / 255.0;
    let r = ((color >> 24) & 0xFF) as f32 / 255.0;
    [r, g, b, a]
}

fn init_magnifier_effect() -> bool {
    MAGNIFIER_EFFECT.get_or_init(|| {
        let prog = r##"(
            uniform shader imageShader;
            uniform float2 iResolution;

            uniform float factor;
            uniform float borderWidth;
            uniform float cornerRadius;
            uniform float2 size;

            uniform float2 shadowOffset;
            uniform float shadowSize;
            uniform float shadowStrength;

            uniform vec4 gradientMaskColor1;
            uniform vec4 gradientMaskColor2;
            uniform vec4 outerContourColor1;
            uniform vec4 outerContourColor2;

            // refraction
            const float refractionStrength = 0.02;
            const float epsilon = 1e-4;

            vec4 sdfRect(vec2 position, vec2 R1, float R2, float curvature, out float isInBorder)
            {
                vec2 d = max(abs(position) - R1, 0.0);
                float dist = length(d) / R2;
                vec2 dir = normalize(sign(position) * d);
                float borderHeightRatio = min(size.x, size.y) / (borderWidth * 2.8);
                float posInBorder = mix(1.0 - borderHeightRatio, 1.0, dist);
                float weight = max(posInBorder, 0.0);
                vec3 normal = normalize(mix(vec3(0.0, 0.0, 1.0), vec3(dir, 0.0), weight));
                isInBorder = smoothstep(0.0, 0.3, posInBorder);

                position -= shadowOffset / iResolution.x;
                float R2Shadow = R2 + 0.5 * shadowSize / iResolution.x;
                float distShadow = length(max(abs(position) - R1, 0.)) / R2Shadow;
                float shadowSizeHeightRatio = min(size.x, size.y) / (shadowSize / (curvature + epsilon) * 2.0);
                float weightShadow = max(mix(1.0 - shadowSizeHeightRatio, 1.0, distShadow), 0.0);
                float shadow = mix(1.0 - shadowStrength, 1.0, min(abs(weightShadow - 0.5) * 2.0, 1.0));

                return vec4(normal, shadow);
            }

            vec4 main(float2 fragCoord)
            {
                vec2 uv = fragCoord.xy / iResolution.x;
                vec2 boxPosition = iResolution / 2.0 / iResolution.x;
                vec2 halfBoxSize = size / iResolution.x / 2.0;
                float curvature = cornerRadius / min(size.x, size.y) * 2.0;
                float mn = min(halfBoxSize.x, halfBoxSize.y) * (curvature + epsilon);

                float isInBorder = 0;
                vec4 magnifyingGlass = sdfRect(uv - boxPosition, halfBoxSize - vec2(mn), mn, curvature, isInBorder);
                vec4 finalColor = vec4(outerContourColor1.xyz, 1.0);

                float red = magnifyingGlass.x;
                float green = magnifyingGlass.y;
                float offsetX = refractionStrength * sign(red) * red * red;
                float offsetY = -refractionStrength * sign(green) * green * green;
                vec2 sampleUV = (uv - boxPosition) / factor + boxPosition;
                vec4 refraction = imageShader.eval((sampleUV + vec2(offsetX, offsetY)) * iResolution.x);

                float yDistToCenter = (uv.y - boxPosition.y) / halfBoxSize.y;
                float yValue = (yDistToCenter + 1.0) / 2.0;
                vec4 gradientMask = mix(gradientMaskColor1, gradientMaskColor2, yValue);
                refraction.xyz = mix(refraction.xyz, gradientMask.xyz, gradientMask.w);

                float mask = smoothstep(0.0, 0.3, magnifyingGlass.z);
                finalColor = mix(finalColor, refraction, mask);

                float xValue = (uv.x - boxPosition.x) / halfBoxSize.x;
                vec4 gradientContour = mix(outerContourColor1, outerContourColor2, abs(xValue));
                finalColor.xyz = mix(finalColor.xyz, gradientContour.xyz, gradientContour.w * isInBorder * mask);

                finalColor.xyz *= magnifyingGlass.w;
                vec4 shadowColor = vec4(0.0, 0.0, 0.0, 1.0) * (1.0 - magnifyingGlass.w);
                finalColor = mix(shadowColor, finalColor, mask);

                return finalColor;
            }
        )"##;
        crate::RuntimeEffect::create_for_shader(prog).ok()
    }).is_some()
}

fn make_magnifier_shader(
    image_shader: std::sync::Arc<crate::ImageShader>,
    image_width: f32,
    image_height: f32,
    params: &crate::params::GEMagnifierShaderFilterParams,
) -> Option<std::sync::Arc<crate::RuntimeShaderBuilder>> {
    if !init_magnifier_effect() {
        eprintln!("GEMagnifierShaderFilter::failed when initializing MagnifierEffect.");
        return None;
    }
    let effect = MAGNIFIER_EFFECT.get()?.as_ref()?;
    let mut builder = crate::RuntimeShaderBuilder::new(effect.clone());
    builder.set_child("imageShader", image_shader);
    builder.set_uniform("iResolution", (image_width, image_height));
    builder.set_uniform("factor", params.factor);
    builder.set_uniform("size", (params.width, params.height));
    builder.set_uniform("cornerRadius", params.cornerRadius);
    builder.set_uniform("borderWidth", params.borderWidth);
    builder.set_uniform("shadowOffset", (params.shadowOffsetX, params.shadowOffsetY));
    builder.set_uniform("shadowSize", params.shadowSize);
    builder.set_uniform("shadowStrength", params.shadowStrength);

    let mask_color1 = convert_to_rgba(params.gradientMaskColor1);
    let mask_color2 = convert_to_rgba(params.gradientMaskColor2);
    let out_color1 = convert_to_rgba(params.outerContourColor1);
    let out_color2 = convert_to_rgba(params.outerContourColor2);
    builder.set_uniform("gradientMaskColor1", mask_color1);
    builder.set_uniform("gradientMaskColor2", mask_color2);
    builder.set_uniform("outerContourColor1", out_color1);
    builder.set_uniform("outerContourColor2", out_color2);

    Some(std::sync::Arc::new(builder))
}

pub struct GEMagnifierShaderFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
}
impl GEMagnifierShaderFilter {
    pub fn new(params: &crate::params::GEMagnifierShaderFilterParams) -> Self {
        GEMagnifierShaderFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::Magnifier(params.clone()),
        }
    }
}
impl crate::shader_filter::GEShaderFilter for GEMagnifierShaderFilter {
    fn type_name(&self) -> &str { "Magnifier" }
    fn on_process_image(&self, _canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, src: crate::Rect, dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        let image = image?;
        let params = match &self.params {
            crate::shader_filter::FilterParams::Magnifier(p) => p,
            _ => {
                eprintln!("GEMagnifierShaderFilter::on_process_image params mismatch");
                return Some(image);
            }
        };
        // Compute rotation matrix
        let center_x = src.left + src.width() / 2.0;
        let center_y = src.top + src.height() / 2.0;
        let mut matrix = crate::Matrix::identity();
        matrix.rotate(params.rotateDegree as f32, center_x, center_y);
        let image_shader = crate::ImageShader::new_with_options(
            image.clone(),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            Some(&matrix),
            Some(crate::SamplingOptions::new(crate::FilterMode::Linear)),
        )?;
        let image_width = image.width() as f32;
        let image_height = image.height() as f32;
        let builder = make_magnifier_shader(image_shader, image_width, image_height, params)?;
        // Inverse rotation
        let mut inv_matrix = crate::Matrix::identity();
        inv_matrix.rotate(-(params.rotateDegree as f32), center_x, center_y);
        let result = builder.make_image_with_context(_canvas.get_gpu_context(), &inv_matrix, &image.get_image_info(), false); // currently stub returns None
        if result.is_none() {
            eprintln!("GEMagnifierShaderFilter::on_process_image resultImage is null");
            return Some(image);
        }
        result
    }
    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

// Water ripple shader strings (from C++ header)
const SHADER_SM_SEND: &str = r##"
        uniform shader image;
        uniform half2 iResolution;
        uniform half progress;
        uniform half waveCount;
        uniform half2 rippleCenter;

        const half basicSlope = 0.5;
        const half gAmplSupress = 0.012;
        const half waveFreq = 31.0;
        const half wavePropRatio = 2.0;
        const half ampSupArea = 0.45;
        const half intensity = 0.15;

        half calcWave(half dis)
        {
            half preWave = smoothstep(0., -0.3, dis);
            half waveForm = (waveCount == 1.) ?
                smoothstep(-0.4, -0.2, dis) * smoothstep(0., -0.2, dis) :
                (waveCount == 2.) ?
                smoothstep(-0.6, -0.3, dis) * preWave :
                smoothstep(-0.9, -0.6, dis) * step(abs(dis + 0.45), 0.45) * preWave;
            return -sin(waveFreq * dis) * waveForm;
        }

        half waveGenerator(half propDis, half t)
        {
            half dis = propDis - wavePropRatio * t;
            half h = 1e-3;
            half d1 = dis - h;
            half d2 = dis + h;
            return (calcWave(d2) - calcWave(d1)) / (2. * h);
        }

        half4 main(vec2 fragCoord)
        {
            half shortEdge = min(iResolution.x, iResolution.y);
            half2 uv = fragCoord.xy / iResolution.xy;
            half2 uvHomo = fragCoord.xy / shortEdge;
            half2 resRatio = iResolution.xy / shortEdge;

            half progSlope = basicSlope + 0.1 * waveCount;
            half t = progSlope * progress;

            half2 waveCenter = rippleCenter * resRatio;
            half propDis = distance(uvHomo, waveCenter);
            half2 v = uvHomo - waveCenter;
            half ampDecayByT = (propDis < 1.) ? pow((1. - propDis), 4.) : 0.;
            
            half ampSupByDis = smoothstep(0., ampSupArea, propDis);
            half hIntense = waveGenerator(propDis, t) * ampDecayByT * ampSupByDis * gAmplSupress;
            half2 circles = normalize(v) * hIntense;

            half3 norm = vec3(circles, hIntense);
            half2 expandUV = (uv - intensity * norm.xy) * iResolution.xy;
            half3 color = image.eval(expandUV).rgb;
            color += 150. * pow(clamp(dot(norm, normalize(vec3(0., 4., -0.5))), 0., 1.), 2.5);
            
            return half4(color, 1.0);
        }
    "##;

const SHADER_SM_RECV: &str = r##"
        uniform shader image;
        uniform vec2 iResolution;
        uniform float progress;
        uniform float waveCount;
        uniform vec2 rippleCenter;

        const float basicSlope = 0.7;
        const float gAmplSupress = 0.003;
        float waveFreq = 25.0;
        const float wavePropRatio = 2.0;
        const float ampSupArea = 0.45;
        const float intensity = 0.15;

        const float decayExp = 1.5;
        float luminance = 230.;
        const float highLightExp = 2.5;
        const vec3 lightDirect = half3(0., -4., 0.5);
        const vec3 waveAxis = half3(2., 3., 5.);

        float calcWave(float dis)
        {
            float axisPoint = -6.283 / waveFreq;
            float waveForm = smoothstep(axisPoint * 2., axisPoint, dis) * smoothstep(0., axisPoint, dis);
            return sin(waveFreq * dis) * waveForm;
        }

        float waveGenerator(float propDis, float t)
        {
            float dis = propDis - wavePropRatio * t;
            float h = 1e-3;
            float d1 = dis - h;
            float d2 = dis + h;
            return (calcWave(d2) - calcWave(d1)) / (2. * h);
        }

        vec4 main(vec2 fragCoord)
        {
            float shortEdge = min(iResolution.x, iResolution.y);
            vec2 uv = fragCoord.xy / iResolution.xy;
            vec2 uvHomo = fragCoord.xy / shortEdge;
            vec2 resRatio = iResolution.xy / shortEdge;

            float progSlope = basicSlope + 0.1 * waveCount;
            float t = progSlope * progress;
            waveFreq -= t * 20.;
            waveFreq = (waveFreq > 15.) ? waveFreq : 15.;

            vec2 waveCenter = rippleCenter * resRatio;
            float propDis = distance(uvHomo, waveCenter);
            vec2 v = uvHomo - waveCenter;
            float ampDecayByT = (propDis < 1.3) ? clamp(pow((1.3 - propDis), decayExp), 0., 1.): 0.;
            
            float ampSupByDis = smoothstep(0., ampSupArea, propDis);
            float hIntense = waveGenerator(propDis, t) * ampDecayByT * ampSupByDis * gAmplSupress;
            vec2 circles = normalize(v) * hIntense;

            vec3 norm = vec3(circles, hIntense);
            vec2 expandUV = (uv - intensity * norm.xy) * iResolution.xy;
            vec3 color = image.eval(expandUV).rgb;
            color += luminance * pow(clamp(dot(norm, normalize(lightDirect)), 0., 1.), highLightExp);
            
            return vec4(color, 1.0);
        }
    "##;

const SHADER_SS_MUTUAL: &str = r##"
        uniform shader image;
        uniform vec2 iResolution;
        uniform float progress;
        uniform float waveCount;
        uniform vec2 rippleCenter;
        // small
        const float s_basicSlope = 0.5;
        const float s_ampSupress = 0.04;
        const float s_waveFreq = 31.0;
        float s_wavePropRatio = 2.;
        const float s_ampSupArea = 0.3;
        const float s_intensity = 0.15;
        const float s_decayExp = 4. ;
        const float s_luminance = 60.;
        const vec3 s_lightDirect = vec3(0., -4., -0.2);
        // big
        const float b_ampSupress = 0.01;
        const float b_waveFreq = 7.0;
        float b_wavePropRatio = 6.9;
        const float b_intensity = 0.15;
        const float b_decayExp = 4.;
        const float b_luminance = 30.;

        const vec3 waveAxis = vec3(2., 3., 5.);

        vec3 lightBlend(vec3 colorA, vec3 colorB)
        {
            vec3 oneVec = vec3(1.);
            return oneVec - ((oneVec - colorA) * (oneVec - colorB));
        }

        float calcWave(float count, float freq, float dis)
        {
            float axisVal = (count == 1.) ? waveAxis.x : (count == 2.) ? waveAxis.y : waveAxis.z;
            float axisPoint = -(axisVal * 3.1416) / freq;
            float waveForm = smoothstep(axisPoint * 2., axisPoint, dis) * smoothstep(0., axisPoint, dis);
            float downCond = (count == 3.) ? -1. : 1.;
            return sin(freq * dis) * waveForm * downCond;
        }

        float calcBLight(float dis, float freq)
        {
            float currentX = pow(dis + (6.2832 / freq), 2.);
            return 1.2 * exp(-55. * currentX);
        }

        float calcSLight(float dis, float freq, float yShift)
        {
            float pivot1 = pow(dis + (9.4248 / freq) - 0.14, 2.);
            float pivot2 = pow(dis + (9.4248 / freq) + 0.01, 2.);
            return 2. * yShift * (exp(-1000. * pivot2) + exp(-1000. * pivot1));
        }

        vec2 waveGenerator(float propDis, float t, float count, float freq, float prop, float yShift)
        {
            float dis = propDis - prop * t;
            float h = 1e-3;
            float d1 = dis - h;
            float d2 = dis + h;
            float waveVal = (calcWave(count, freq, d2) - calcWave(count, freq, d1)) / (2. * h);
            float lightAdjust = (freq < 10.) ? calcBLight(dis, freq) : calcSLight(dis, freq, yShift);
            return vec2(waveVal, lightAdjust);
        }

        vec4 main(vec2 fragCoord)
        {
            float s_waveCount = waveCount;
            vec2 b_rippleCenter = rippleCenter;
            float shortEdge = min(iResolution.x, iResolution.y);
            vec2 uv = fragCoord.xy / iResolution.xy;
            vec2 uvHomo = fragCoord.xy / shortEdge;
            vec2 resRatio = iResolution.xy / shortEdge;

            float s_progSlope = s_basicSlope + 0.1 * s_waveCount;
            float b_progSlope = s_basicSlope + 0.15 * s_waveCount;
            float s_t = s_progSlope * progress;
            float b_t = b_progSlope * progress;

            vec2 b_waveCenter = b_rippleCenter * resRatio;
            vec2 s_waveCenter = rippleCenter * resRatio;
            float b_propDis = distance(uvHomo, b_waveCenter);
            float s_propDis = distance(uvHomo, s_waveCenter);
            vec2 b_vec = uvHomo - b_waveCenter;
            vec2 s_vec = uvHomo - s_waveCenter;
            float b_ampDecayByDis = (b_propDis < 1.9) ? clamp(pow((1.9 - b_propDis), b_decayExp), 0., 1.): 0.;
            float s_ampDecayByDis = (s_propDis < 0.7) ? clamp(pow((0.7 - s_propDis), s_decayExp), 0., 1.): 0.;

            float s_ampSupCenter = smoothstep(0., s_ampSupArea, s_propDis);
            vec2 b_waveRes = waveGenerator(b_propDis, b_t, 1., b_waveFreq, b_wavePropRatio, 1.);
            vec2 s_waveRes = waveGenerator(
                s_propDis, s_t, s_waveCount, s_waveFreq, s_wavePropRatio, abs(normalize(s_vec)[1]));
            float b_intense = b_waveRes[0] * b_ampDecayByDis * b_ampSupress;
            float s_intense = s_waveRes[0] * s_ampDecayByDis * s_ampSupCenter * s_ampSupress;
            float b_Prime = b_waveRes[1] * b_ampDecayByDis * b_ampSupress;
            float s_Prime = s_waveRes[1] * s_ampDecayByDis * s_ampSupCenter * s_ampSupress;
            vec2 b_circles = normalize(b_vec) * b_intense;
            vec2 s_circles = normalize(s_vec) * s_intense;

            vec3 b_norm = vec3(b_circles, b_intense);
            vec3 s_norm = vec3(s_circles, s_intense);

            vec2 warp = (b_intensity * b_norm.xy + s_intensity * s_norm.xy) * smoothstep(0., 0.07, progress);
            vec2 expandUV = (uv - warp) * iResolution.xy;
            vec3 color = image.eval(expandUV).rgb;

            float b_light = b_luminance * clamp(b_Prime, 0., 1.) * smoothstep(0., 0.125, progress);;
            float s_light = s_luminance * clamp(s_Prime, 0., 1.);

            color += s_light;
            color = lightBlend(color, vec3(b_light));
            // color = lightBlend(color, vec3(s_light));

            return vec4(color, 1.0);
        }
    "##;

const SHADER_MINI_RECV: &str = r##"
        uniform shader image;
        uniform vec2 iResolution;
        uniform float progress;
        uniform float waveCount;
        uniform vec2 rippleCenter;

        const float rippleSize = 0.3;
        const float basicSlope = 0.7;
        const float gAmplSupress = 0.003;
        float waveFreq = 25.0;
        const float wavePropRatio = 2.0;
        const float ampSupArea = 0.45;
        const float intensity = 0.15;

        const float decayExp = 1.5;
        float luminance = 230.;
        const float highLightExp = 2.5;
        const vec3 lightDirect = half3(0., -4., 0.5);
        const vec3 waveAxis = half3(2., 3., 5.);

        float calcWave(float dis)
        {
            float axisPoint = -6.283 / waveFreq;
            float waveForm = smoothstep(axisPoint * 2., axisPoint, dis) * smoothstep(0., axisPoint, dis);
            return sin(waveFreq * dis) * waveForm;
        }

        float waveGenerator(float propDis, float t)
        {
            float dis = propDis - wavePropRatio * t;
            float h = 1e-3;
            float d1 = dis - h;
            float d2 = dis + h;
            return (calcWave(d2) - calcWave(d1)) / (2. * h);
        }

        vec4 main(vec2 fragCoord)
        {
            float shortEdge = min(iResolution.x, iResolution.y) * rippleSize;
            shortEdge = (shortEdge < 1e-6) ? min(iResolution.x, iResolution.y) : shortEdge;
            vec2 uv = fragCoord.xy / iResolution.xy;
            vec2 uvHomo = fragCoord.xy / shortEdge;
            vec2 resRatio = iResolution.xy / shortEdge;

            float progSlope = basicSlope + 0.1 * waveCount;
            float t = progSlope * progress;
            waveFreq -= t * 20.;
            waveFreq = (waveFreq > 15.) ? waveFreq : 15.;

            vec2 waveCenter = rippleCenter * resRatio;
            float propDis = distance(uvHomo, waveCenter);
            vec2 v = uvHomo - waveCenter;
            float ampDecayByT = (propDis < 1.3) ? clamp(pow((1.3 - propDis), decayExp), 0., 1.): 0.;

            float ampSupByDis = smoothstep(0., ampSupArea, propDis);
            float hIntense = waveGenerator(propDis, t) * ampDecayByT * ampSupByDis * gAmplSupress;
            vec2 circles = normalize(v) * hIntense;

            vec3 norm = vec3(circles, hIntense);
            vec2 expandUV = (uv - intensity * norm.xy) * iResolution.xy;
            vec3 color = image.eval(expandUV).rgb;
            color += luminance * pow(clamp(dot(norm, normalize(lightDirect)), 0., 1.), highLightExp);

            return vec4(color, 1.0);
        }
    "##;

static SM_EFFECT: Mutex<Option<Arc<crate::RuntimeEffect>>> = Mutex::new(None);
static SS_EFFECT: Mutex<Option<Arc<crate::RuntimeEffect>>> = Mutex::new(None);
static MR_EFFECT: Mutex<Option<Arc<crate::RuntimeEffect>>> = Mutex::new(None);

pub struct GEWaterRippleFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
}
impl GEWaterRippleFilter {
    pub fn new(params: &crate::params::GEWaterRippleFilterParams) -> Self {
        GEWaterRippleFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::WaterRipple(params.clone()),
        }
    }

    fn log_error(msg: &str) {
        eprintln!("[GEWaterRippleFilter ERROR] {}", msg);
    }

    fn get_water_ripple_effect(ripple_mode: u32) -> Option<Arc<crate::RuntimeEffect>> {
        match ripple_mode {
            0 => Self::get_sm_effect(0),
            1 => Self::get_sm_effect(1),
            2 => Self::get_ss_effect(),
            3 => Self::get_mr_effect(),
            _ => {
                Self::log_error("Not support current ripple mode");
                None
            }
        }
    }

    fn get_sm_effect(ripple_mode: u32) -> Option<Arc<crate::RuntimeEffect>> {
        let mut guard = SM_EFFECT.lock().unwrap();
        if guard.is_none() {
            let shader_str = if ripple_mode == 1 { SHADER_SM_SEND } else { SHADER_SM_RECV };
            *guard = match crate::RuntimeEffect::create_for_shader(shader_str) {
                Ok(eff) => Some(eff),
                Err(e) => {
                    Self::log_error(&format!("Failed to compile SM shader: {}", e));
                    None
                }
            };
        }
        guard.clone()
    }

    fn get_ss_effect() -> Option<Arc<crate::RuntimeEffect>> {
        let mut guard = SS_EFFECT.lock().unwrap();
        if guard.is_none() {
            *guard = match crate::RuntimeEffect::create_for_shader(SHADER_SS_MUTUAL) {
                Ok(eff) => Some(eff),
                Err(e) => {
                    Self::log_error(&format!("Failed to compile SS mutual shader: {}", e));
                    None
                }
            };
        }
        guard.clone()
    }

    fn get_mr_effect() -> Option<Arc<crate::RuntimeEffect>> {
        let mut guard = MR_EFFECT.lock().unwrap();
        if guard.is_none() {
            *guard = match crate::RuntimeEffect::create_for_shader(SHADER_MINI_RECV) {
                Ok(eff) => Some(eff),
                Err(e) => {
                    Self::log_error(&format!("Failed to compile MiniRecv shader: {}", e));
                    None
                }
            };
        }
        guard.clone()
    }
}
impl crate::shader_filter::GEShaderFilter for GEWaterRippleFilter {
    fn type_name(&self) -> &str { "WaterRipple" }
    fn on_process_image(&self, _canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        let (progress, wave_count, ripple_center_x, ripple_center_y, ripple_mode) = match &self.params {
            crate::shader_filter::FilterParams::WaterRipple(p) => (p.progress, p.waveCount, p.rippleCenterX, p.rippleCenterY, p.rippleMode),
            _ => {
                Self::log_error("Unexpected filter params variant");
                return None;
            }
        };

        let image = match image {
            Some(img) => img,
            None => {
                Self::log_error("Input image is null");
                return None;
            }
        };

        let image_shader = match crate::ImageShader::new(
            image.clone(),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            None,
        ) {
            Some(s) => s,
            None => {
                Self::log_error("Failed to create ImageShader, returning original image");
                return Some(image);
            }
        };

        let width = image.width() as f32;
        let height = image.height() as f32;
        if width < 1e-6 || height < 1e-6 {
            Self::log_error("Invalid image dimensions (width or height < 1e-6)");
            return None;
        }

        let water_ripple_effect = match Self::get_water_ripple_effect(ripple_mode) {
            Some(eff) => eff,
            None => {
                Self::log_error("g_waterRippleEffect init failed");
                return None;
            }
        };

        let mut builder = crate::RuntimeShaderBuilder::new(water_ripple_effect);
        builder.set_child("image", image_shader);
        builder.set_uniform("iResolution", [width, height]);
        builder.set_uniform("progress", progress);
        builder.set_uniform("waveCount", wave_count as f32);
        builder.set_uniform("rippleCenter", [ripple_center_x, ripple_center_y]);

        let result_image = builder.make_image();
        match result_image {
            Some(img) => Some(img),
            None => {
                Self::log_error("make image failed");
                None
            }
        }
    }
    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

// GLSL shader source for displacement distort effect
static DISPLACEMENT_DISTORT_SHADER_STRING: &str = r"
        uniform shader image;
        uniform shader maskEffect;
        uniform half2 iResolution;
        uniform half2 factor;

        half4 main(float2 fragCoord)
        {
            vec2 uv = fragCoord.xy/iResolution.xy;

            vec4 maskColor = maskEffect.eval(fragCoord);
            vec4 finalColor = vec4(0.0);
            if (maskColor.a > 0.0) {
                //Distortion Effects
                vec2 directionVector = 2.0 * (maskColor.rg - 0.5);
                vec2 normal = directionVector * factor;
                vec2 refractedUVs = clamp(mix(uv, uv - normal, 0.05), 0.001, 0.999);
                finalColor = image.eval(iResolution.xy * refractedUVs);
            } else {
                finalColor = image.eval(fragCoord);
            }
            return finalColor;
        }
";

static DISPLACEMENT_DISTORT_EFFECT: std::sync::OnceLock<Result<std::sync::Arc<crate::RuntimeEffect>, String>> =
    std::sync::OnceLock::new();

fn get_displacement_distort_effect() -> Option<std::sync::Arc<crate::RuntimeEffect>> {
    DISPLACEMENT_DISTORT_EFFECT
        .get_or_init(|| crate::RuntimeEffect::create_for_shader(DISPLACEMENT_DISTORT_SHADER_STRING))
        .clone()
        .ok()
}

pub struct GEDisplacementDistortFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
}

impl GEDisplacementDistortFilter {
    pub fn new(params: &crate::params::GEDisplacementDistortFilterParams) -> Self {
        GEDisplacementDistortFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::DisplacementDistort(params.clone()),
        }
    }
}

impl crate::shader_filter::GEShaderFilter for GEDisplacementDistortFilter {
    fn type_name(&self) -> &str { "DisplacementDistort" }

    fn on_process_image(
        &self,
        canvas: &crate::Canvas,
        image: Option<std::sync::Arc<crate::Image>>,
        _src: crate::Rect,
        _dst: crate::Rect,
    ) -> Option<std::sync::Arc<crate::Image>> {
        // Null input check
        let image = match image {
            Some(img) => img,
            None => {
                eprintln!("GEDisplacementDistortFilter::OnProcessImage input is invalid");
                return None;
            }
        };

        // Extract params
        let params = match &self.params {
            crate::shader_filter::FilterParams::DisplacementDistort(p) => p,
            _ => return Some(image),
        };

        // Compute inverse matrix
        let mut matrix = self.canvas_info.mat;
        matrix.post_translate(-self.canvas_info.tranX, -self.canvas_info.tranY);
        let invert_matrix = matrix.invert();
        let invert_matrix = match invert_matrix {
            Some(mat) => mat,
            None => {
                eprintln!("GEDisplacementDistortFilter::OnProcessImage matrix invert failed");
                return Some(image);
            }
        };

        // Create image shader
        let image_shader = crate::ImageShader::new_with_options(
            std::sync::Arc::clone(&image),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            Some(&invert_matrix),
            Some(crate::SamplingOptions::new(crate::FilterMode::Linear)),
        );
        let image_shader = match image_shader {
            Some(s) => s as std::sync::Arc<dyn crate::ShaderEffect>,
            None => return Some(image),
        };

        // Validate dimensions and mask presence
        let image_info = image.get_image_info();
        let width = image_info.width();
        let height = image_info.height();
        let height_f32 = height as f32;
        let width_f32 = width as f32;
        if height_f32 < 1e-6 || width_f32 < 1e-6 || params.mask_.is_none() {
            return Some(image);
        }
        let mask = params.mask_.as_ref().unwrap();

        // Generate mask normal shader
        let mask_effect_shader =
            mask.generate_drawing_shader_has_normal(self.canvas_info.geoWidth, self.canvas_info.geoHeight);
        let mask_effect_shader = match mask_effect_shader {
            Some(shader) => shader,
            None => {
                eprintln!("GEDisplacementDistortFilter::OnProcessImage maskEffectShader generate failed");
                return Some(image);
            }
        };

        // Get displacement distort runtime effect
        let displacement_distort_shader = get_displacement_distort_effect();
        let displacement_distort_shader = match displacement_distort_shader {
            Some(shader) => shader,
            None => {
                eprintln!("GEDisplacementDistortFilter::OnProcessImage g_displacementdistortShader init failed");
                return Some(image);
            }
        };

        // Create runtime shader builder
        let mut builder = crate::RuntimeShaderBuilder::new(displacement_distort_shader);
        builder.set_shader_child("image", &*image_shader);
        builder.set_shader_child("maskEffect", &*mask_effect_shader);
        builder.set_uniform("iResolution", (self.canvas_info.geoWidth, self.canvas_info.geoHeight));
        builder.set_uniform("factor", (params.factor_.0, params.factor_.1));

        // Make the final image
        let gpu_context = canvas.get_gpu_context();
        let inverted_image = builder.make_image_with_context(gpu_context, &matrix, &image.get_image_info(), false);
        match inverted_image {
            Some(img) => Some(img),
            None => {
                eprintln!("GEDisplacementDistortFilter::OnProcessImage make image failed");
                Some(image)
            }
        }
    }

    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

// Helper functions for matrix manipulation and color multiplication

fn multiply_color4f(color: &mut crate::Color4f, factor: f32) {
    color.r *= factor;
    color.g *= factor;
    color.b *= factor;
}

fn invert_matrix_3x3(mat: &Matrix) -> Option<Matrix> {
    let a = mat.vals[0]; let b = mat.vals[1]; let c = mat.vals[2];
    let d = mat.vals[3]; let e = mat.vals[4]; let f = mat.vals[5];
    let g = mat.vals[6]; let h = mat.vals[7]; let i = mat.vals[8];
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det.abs() < 1e-10 {
        return None;
    }
    let inv_det = 1.0 / det;
    Some(Matrix {
        vals: [
            (e * i - f * h) * inv_det,
            (c * h - b * i) * inv_det,
            (b * f - c * e) * inv_det,
            (f * g - d * i) * inv_det,
            (a * i - c * g) * inv_det,
            (c * d - a * f) * inv_det,
            (d * h - e * g) * inv_det,
            (b * g - a * h) * inv_det,
            (a * e - b * d) * inv_det,
        ],
    })
}

fn matrix_post_translate(mat: &Matrix, dx: f32, dy: f32) -> Matrix {
    let mut vals = mat.vals;
    vals[2] += dx;
    vals[5] += dy;
    Matrix { vals }
}

// GLSL sound wave shader source (from C++ header)
const SOUND_WAVE_SHADER_SOURCE: &str = r##"
    uniform shader image;
    uniform half2 iResolution;
    uniform half3 colorA;
    uniform half3 colorB;
    uniform half3 colorC;
    uniform half colorProgress;
    uniform half soundIntensity;
    uniform half shockWaveAlphaA;
    uniform half shockWaveAlphaB;
    uniform half shockWaveProgressA;
    uniform half shockWaveProgressB;
    uniform half shockWaveTotalAlpha;

    const half circleRadius = 0.125;

    half smin(half a, half b, half k)
    {
        half k6 = k * 6.0;
        half h = max(k6 - abs(a - b), 0.0) / k6;
        return min(a, b) - h * h * h * k;
    }

    half3 colorWheel(half2 uv, half animationTime)
    {
        half mask = length(uv) / (circleRadius + 2.0);
        if (mask >= 1.0) {
            return half3(0.0);
        }
        half distanceFromCenter = fract(mask - animationTime);

        half3 color = distanceFromCenter < 0.2 ? mix(colorA, colorB, smoothstep(0.0, 0.2, distanceFromCenter))
            : distanceFromCenter < 0.6 ? mix(colorB, colorC, smoothstep(0.2, 0.6, distanceFromCenter))
            : mix(colorC, colorA, smoothstep(0.6, 1.0, distanceFromCenter));

        return color;
    }

    half4 soundWaveDistortionEffects(half2 screenUVs, half2 centeredUVs, half animationTime)
    {
        half2 lightPulseUVs = centeredUVs + half2(0.0, 0.1); // uv minus pulse center position
        half frequency = fract(animationTime); // frequency of distortion waves
        half radius = mix(0.14, 0.52, frequency);
        half lightPulseDistance = length(lightPulseUVs) - radius;

        half lightPulseThickness = 0.12;
        half lightPulse = smoothstep(lightPulseThickness, -0.025, abs(lightPulseDistance));
        if (lightPulse > 0.0) {
            half animationMask = smoothstep(1.0, 0.4, frequency);

            half2 directionVector = normalize(lightPulseUVs);
            half2 normal = directionVector * lightPulseDistance * lightPulse * animationMask;
            half2 refractedUVs = clamp(mix(screenUVs, screenUVs - normal * 0.25, 0.3), 0.001, 0.999);
            return half4(refractedUVs, max(normal.y, 0.0), pow(lightPulse, 6.0) * 0.3);
        }
        return half4(screenUVs, 0.0, 0.0);
    }

    half soundWaveLightEffects(half2 centeredUVs)
    {
        // Control the height of the circle
        half circleHeight = mix(-0.4, 0.03, soundIntensity);

        half smoothUnionThreshold = mix(0.0657, 0.09, soundIntensity);
        half2 circlePosition = half2(0.0, circleHeight);

        half barPosition = mix(0.09, 0.0, soundIntensity);
        half circleSDF = length(centeredUVs - circlePosition) - circleRadius;
        centeredUVs.y += barPosition;

        circleSDF += smoothUnionThreshold;
        half smoothUnionDistance = smin(circleSDF, centeredUVs.y, smoothUnionThreshold);

        half horizontalGradient = smoothstep(0.75, 0.0, abs(centeredUVs.x));
        half smoothGap = mix(0.08, 0.1085, horizontalGradient);
        half smoothUnion = smoothstep(smoothGap, -0.035, mix(0.0, 0.66, smoothUnionDistance));

        half verticalGradient = centeredUVs.y - barPosition;
        half verticalGap = max(smoothUnionThreshold - barPosition, 1e-4); // minEpsilon in half is 2^-14
        verticalGradient = 1.0 - min(verticalGap, verticalGradient) / verticalGap;
        half gradient = mix(1.0, horizontalGradient, 1.0 - verticalGradient) * horizontalGradient;
        smoothUnion *= gradient;

        return smoothUnion;
    }

    half4 main(float2 fragCoord)
    {
        half2 uv = fragCoord.xy / iResolution.xy;
        uv.y = 1.0 - uv.y;

        const half screenHeight = 0.25; // height of sound card in application
        half screenRatio = screenHeight * iResolution.x / iResolution.y;
        half2 centeredUVs = uv + uv - half2(1.0, 0.0);
        centeredUVs.y *= screenHeight;
        centeredUVs.x *= screenRatio;

        // Shock wave distort
        half additionalColorStrength = 0.0;
        if (shockWaveTotalAlpha > 0.0) {
            half4 soundWaveDistortionA =
                soundWaveDistortionEffects(uv, centeredUVs, shockWaveProgressA);
            half4 soundWaveDistortionB =
                soundWaveDistortionEffects(soundWaveDistortionA.xy, centeredUVs, shockWaveProgressB);
            uv = soundWaveDistortionB.xy;
            half AlphaA = shockWaveAlphaA * shockWaveTotalAlpha;
            half AlphaB = shockWaveAlphaB * shockWaveTotalAlpha;
            additionalColorStrength += (soundWaveDistortionA.z + soundWaveDistortionA.w) * AlphaA;
            additionalColorStrength += (soundWaveDistortionB.z + soundWaveDistortionB.w) * AlphaB;
        }

        // Sound wave Effect
        if (centeredUVs.y < 0.214 * soundIntensity + 0.0776) {
            additionalColorStrength += soundWaveLightEffects(centeredUVs);
        }

        half3 finalColor = image.eval(half2(uv.x, 1.0 - uv.y) * iResolution.xy).rgb;
        half3 centerColor = additionalColorStrength > 0.0 ?
                            colorWheel(centeredUVs, colorProgress) : half3(0.0);
        finalColor += centerColor * additionalColorStrength;

        return half4(finalColor, 1.0);
    }
"##;

static SOUND_WAVE_EFFECT: Mutex<Option<Arc<crate::drawing::RuntimeEffect>>> = Mutex::new(None);

fn get_sound_wave_effect() -> Option<Arc<crate::drawing::RuntimeEffect>> {
    let mut guard = SOUND_WAVE_EFFECT.lock().unwrap();
    if guard.is_none() {
        *guard = crate::drawing::RuntimeEffect::create_for_shader(SOUND_WAVE_SHADER_SOURCE).ok();
    }
    guard.clone()
}

struct SoundWaveInner {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    color_a: crate::Color4f,
    color_b: crate::Color4f,
    color_c: crate::Color4f,
    color_progress: f32,
    sound_intensity: f32,
    shock_wave_alpha_a: f32,
    shock_wave_alpha_b: f32,
    shock_wave_progress_a: f32,
    shock_wave_progress_b: f32,
    shock_wave_total_alpha: f32,
}

pub struct GESoundWaveFilter {
    inner: std::cell::RefCell<SoundWaveInner>,
    params: crate::shader_filter::FilterParams,
}

impl GESoundWaveFilter {
    pub fn new(params: &crate::params::GESoundWaveFilterParams) -> Self {
        GESoundWaveFilter {
            inner: std::cell::RefCell::new(SoundWaveInner {
                canvas_info: crate::params::CanvasInfo::default(),
                support_headroom: 0.0,
                color_a: params.colorA,
                color_b: params.colorB,
                color_c: params.colorC,
                color_progress: params.colorProgress,
                sound_intensity: params.soundIntensity,
                shock_wave_alpha_a: params.shockWaveAlphaA,
                shock_wave_alpha_b: params.shockWaveAlphaB,
                shock_wave_progress_a: params.shockWaveProgressA,
                shock_wave_progress_b: params.shockWaveProgressB,
                shock_wave_total_alpha: params.shockWaveTotalAlpha,
            }),
            params: crate::shader_filter::FilterParams::SoundWave(params.clone()),
        }
    }

    fn check_params(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.sound_intensity = inner.sound_intensity.clamp(0.0, 1.0);
        inner.shock_wave_alpha_a = inner.shock_wave_alpha_a.clamp(0.0, 1.0);
        inner.shock_wave_alpha_b = inner.shock_wave_alpha_b.clamp(0.0, 1.0);
        inner.shock_wave_total_alpha = inner.shock_wave_total_alpha.clamp(0.0, 1.0);
        clamp_color4f(&mut inner.color_a);
        clamp_color4f(&mut inner.color_b);
        clamp_color4f(&mut inner.color_c);
    }
}

fn clamp_color4f(color: &mut crate::Color4f) {
    color.r = color.r.clamp(0.0, 10.0);
    color.g = color.g.clamp(0.0, 10.0);
    color.b = color.b.clamp(0.0, 10.0);
    color.a = color.a.clamp(0.0, 1.0);
}

impl crate::shader_filter::GEShaderFilter for GESoundWaveFilter {
    fn type_name(&self) -> &str { "SoundWave" }

    fn on_process_image(&self, _canvas: &crate::Canvas, image: Option<Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<Arc<crate::Image>> {
        let img = match image {
            Some(ref i) => i.clone(),
            None => {
                eprintln!("GESoundWaveFilter::OnProcessImage input is invalid");
                return None;
            }
        };
        let inner = self.inner.borrow();
        let mut matrix = inner.canvas_info.mat;
        let matrix = matrix_post_translate(&matrix, -inner.canvas_info.tranX, -inner.canvas_info.tranY);
        let invert_matrix = match invert_matrix_3x3(&matrix) {
            Some(inv) => inv,
            None => {
                eprintln!("GESoundWaveFilter::ProcessImage Invert matrix failed");
                return Some(img);
            }
        };
        let width = img.width as f32;
        let height = img.height as f32;
        if height < 1e-6 || width < 1e-6 {
            return Some(img);
        }
        let sound_wave_effect = get_sound_wave_effect();
        if sound_wave_effect.is_none() {
            eprintln!("GESoundWaveFilter::OnProcessImage g_SoundWaveEffect init failed");
            return Some(img);
        }
        drop(inner);
        self.check_params();
        let inner = self.inner.borrow();
        let mut builder = sound_wave_effect.unwrap().make_shader();
        let image_shader = crate::drawing::ImageShader::new(
            img.clone(),
            crate::drawing::TileMode::Clamp,
            crate::drawing::TileMode::Clamp,
            Some(&invert_matrix),
        );
        if let Some(child) = image_shader {
            builder.set_child("image", &child);
        }
        builder.set_uniform("iResolution", (inner.canvas_info.geoWidth, inner.canvas_info.geoHeight));
        let color_a: [f32; 3] = [inner.color_a.r, inner.color_a.g, inner.color_a.b];
        builder.set_uniform("colorA", &color_a);
        let color_b: [f32; 3] = [inner.color_b.r, inner.color_b.g, inner.color_b.b];
        builder.set_uniform("colorB", &color_b);
        let color_c: [f32; 3] = [inner.color_c.r, inner.color_c.g, inner.color_c.b];
        builder.set_uniform("colorC", &color_c);
        builder.set_uniform("colorProgress", inner.color_progress);
        builder.set_uniform("soundIntensity", inner.sound_intensity);
        builder.set_uniform("shockWaveAlphaA", inner.shock_wave_alpha_a);
        builder.set_uniform("shockWaveAlphaB", inner.shock_wave_alpha_b);
        builder.set_uniform("shockWaveProgressA", inner.shock_wave_progress_a);
        builder.set_uniform("shockWaveProgressB", inner.shock_wave_progress_b);
        builder.set_uniform("shockWaveTotalAlpha", inner.shock_wave_total_alpha);
        drop(inner);
        let result = builder.make_image();
        match result {
            Some(out) => Some(out),
            None => {
                eprintln!("GESoundWaveFilter::OnProcessImage make image failed");
                Some(img)
            }
        }
    }

    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }

    fn preprocess(&self, _canvas: &crate::Canvas, _src: crate::Rect, _dst: crate::Rect) {
        let headroom = self.inner.borrow().support_headroom;
        if !crate::tone_mapping::GEToneMappingHelper::need_tone_mapping(headroom) {
            return;
        }
        let mut inner = self.inner.borrow_mut();
        let high_color = inner.color_a.r.max(inner.color_a.g).max(inner.color_a.b)
            .max(inner.color_b.r).max(inner.color_b.g).max(inner.color_b.b)
            .max(inner.color_c.r).max(inner.color_c.g).max(inner.color_c.b);
        if high_color - 1.0 > 0.001 {
            let brightness = crate::tone_mapping::GEToneMappingHelper::get_brightness_mapping(headroom, high_color);
            let compress_ratio = brightness / high_color;
            multiply_color4f(&mut inner.color_a, compress_ratio);
            multiply_color4f(&mut inner.color_b, compress_ratio);
            multiply_color4f(&mut inner.color_c, compress_ratio);
        }
    }

    fn set_shader_filter_canvasinfo(&self, info: &crate::params::CanvasInfo) {
        let mut inner = self.inner.borrow_mut();
        inner.canvas_info.geoWidth = info.geoWidth;
        inner.canvas_info.geoHeight = info.geoHeight;
        inner.canvas_info.tranX = info.tranX;
        inner.canvas_info.tranY = info.tranY;
        inner.canvas_info.mat = info.mat;
    }

    fn set_support_headroom(&self, headroom: f32) {
        self.inner.borrow_mut().support_headroom = headroom;
    }
}

pub struct GEBezierWarpShaderFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
}
impl GEBezierWarpShaderFilter {
    pub fn new(params: &crate::params::GEBezierWarpShaderFilterParams) -> Self {
        GEBezierWarpShaderFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::BezierWarp(params.clone()),
        }
    }
}
impl crate::shader_filter::GEShaderFilter for GEBezierWarpShaderFilter {
    fn type_name(&self) -> &str { "BezierWarp" }
    fn on_process_image(&self, canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        // Validate input image
        let image = match image {
            Some(ref img) => img.clone(),
            None => {
                eprintln!("GEBezierWarpShaderFilter::OnProcessImage input is invalid");
                return None;
            }
        };
        let image_width = image.width() as f32;
        let image_height = image.height() as f32;
        if image_width <= 0.0 || image_height <= 0.0 {
            eprintln!("GEBezierWarpShaderFilter::OnProcessImage imageinfo is invalid");
            return None;
        }

        // Retrieve the destination patch from parameters
        let params = match &self.params {
            crate::shader_filter::FilterParams::BezierWarp(p) => p,
            _ => unreachable!(),
        };
        let mut bezier_patch = params.destinationPatch; // [Point; 12]
        for pt in &mut bezier_patch {
            pt.x = pt.x * image_width;
            pt.y = pt.y * image_height;
        }

        // 4 texture coordinates (image corners)
        let tex_coords: [crate::Point; 4] = [
            crate::Point { x: 0.0, y: 0.0 },
            crate::Point { x: image_width, y: 0.0 },
            crate::Point { x: image_width, y: image_height },
            crate::Point { x: 0.0, y: image_height },
        ];

        // Offscreen rendering flow matching C++ GEBEZIERWARPSHADERFILTER::OnProcessImage
        let canvas_surface = match canvas.get_surface() {
            Some(s) => s,
            None => {
                eprintln!("GEBezierWarpShaderFilter::OnProcessImage get_surface failed");
                return None;
            }
        };
        let dst_width = (dst.right - dst.left).max(0.0) as u32;
        let dst_height = (dst.bottom - dst.top).max(0.0) as u32;
        let offscreen_surface = match canvas_surface.make_surface(dst_width, dst_height) {
            Some(s) => s,
            None => {
                eprintln!("GEBezierWarpShaderFilter::OnProcessImage make_surface failed");
                return None;
            }
        };
        let offscreen_canvas = match offscreen_surface.get_canvas() {
            Some(c) => c,
            None => {
                eprintln!("GEBezierWarpShaderFilter::OnProcessImage get_canvas for offscreen surface failed");
                return None;
            }
        };
        // Create brush with image shader (similar to GetBrush logic in C++)
        let src_image_shader = crate::drawing::ImageShader::new_with_options(
            image.clone(),
            crate::drawing::TileMode::Clamp,
            crate::drawing::TileMode::Clamp,
            Some(&crate::drawing::Matrix::identity()),
            None,
        );
        let mut brush = crate::drawing::Brush::new();
        brush.set_blend_mode(crate::drawing::BlendMode::SrcOver);
        if let Some(shader) = src_image_shader {
            brush.set_shader_effect(Some(shader));
        }
        offscreen_canvas.attach_brush(&brush);
        offscreen_canvas.draw_patch(&bezier_patch, &tex_coords, crate::drawing::BlendMode::SrcOver);
        offscreen_canvas.detach_brush();

        let snapshot = offscreen_surface.get_image_snapshot();
        // Because stubs return None, snapshot will be None, which causes return None,
        // but the control flow mirrors C++ exactly.
        snapshot
    }
    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

fn content_light_shader_source() -> &'static str {
    include_str!("content_light_shader.glsl")
}

pub struct GEContentLightFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
    content_light_effect: OnceLock<Option<Arc<crate::RuntimeEffect>>>,
}

impl GEContentLightFilter {
    pub fn new(params: &crate::params::GEContentLightFilterParams) -> Self {
        GEContentLightFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::ContentLight(params.clone()),
            content_light_effect: OnceLock::new(),
        }
    }

    fn get_or_create_effect(&self) -> Option<Arc<crate::RuntimeEffect>> {
        self.content_light_effect
            .get_or_init(|| {
                match crate::RuntimeEffect::create_for_shader(content_light_shader_source()) {
                    Ok(effect) => Some(effect),
                    Err(err) => {
                        eprintln!("ContentLight: failed to compile shader: {}", err);
                        None
                    }
                }
            })
            .clone()
    }
}

impl crate::shader_filter::GEShaderFilter for GEContentLightFilter {
    fn type_name(&self) -> &str { "ContentLight" }

    fn on_process_image(
        &self,
        _canvas: &crate::Canvas,
        image: Option<Arc<Image>>,
        _src: crate::Rect,
        _dst: crate::Rect,
    ) -> Option<Arc<Image>> {
        let image = match image {
            Some(img) => img,
            None => {
                eprintln!("ContentLight: input image is null");
                return None;
            }
        };
        let width = image.width() as f32;
        let height = image.height() as f32;
        if width < 1e-6 || height < 1e-6 {
            eprintln!("ContentLight: input image dimensions invalid");
            return None;
        }

        let effect = self.get_or_create_effect()?;

        let image_shader = crate::ImageShader::new_with_options(
            image.clone(),
            crate::TileMode::Clamp,
            crate::TileMode::Clamp,
            None,
            Some(crate::SamplingOptions::new(crate::FilterMode::Linear)),
        )?;

        let mut builder = crate::RuntimeShaderBuilder::new(effect);
        builder.set_child("image", &image_shader);
        builder.set_uniform("iResolution", (width, height));

        if let FilterParams::ContentLight(ref p) = *self.params() {
            builder.set_uniform("lightIntensity", p.intensity);
            builder.set_uniform(
                "lightPosition",
                (p.position.x, p.position.y, p.position.z),
            );
            builder.set_uniform(
                "lightColor",
                (p.color.x, p.color.y, p.color.z, p.color.w),
            );
            builder.set_uniform(
                "contentRotationAngle",
                (p.rotationAngle.x, p.rotationAngle.y, p.rotationAngle.z),
            );
        } else {
            eprintln!("ContentLight: unexpected params variant");
            return None;
        }

        let output = builder.make_image();
        if output.is_none() {
            eprintln!("ContentLight: make_image failed");
            return None;
        }
        output
    }

    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

pub struct GEDirectionLightShaderFilter {
    canvas_info: std::cell::RefCell<crate::params::CanvasInfo>,
    support_headroom: std::cell::Cell<f32>,
    params: crate::shader_filter::FilterParams,
}

impl GEDirectionLightShaderFilter {
    pub fn new(params: &crate::params::GEDirectionLightShaderFilterParams) -> Self {
        GEDirectionLightShaderFilter {
            canvas_info: std::cell::RefCell::new(crate::params::CanvasInfo::default()),
            support_headroom: std::cell::Cell::new(0.0),
            params: crate::shader_filter::FilterParams::DirectionLight(params.clone()),
        }
    }

    fn log_error(msg: &str) {
        eprintln!("[GEDirectionLightShaderFilter ERROR] {}", msg);
    }
}

// Shader strings copied from C++ ge_direction_light_shader_filter.cpp
static DIRECTION_LIGHT_SHADER_STRING: &str = r##"
    uniform shader image;
    uniform shader mask;
    uniform vec2 iResolution;
    uniform vec3 lightDirection;
    uniform vec4 lightColor;
    uniform float lightIntensity;

    const float piInv = 0.3183099;
    const float aspect = 2.17;
    const float scale = 1.27;
    const float height = 0.10;
    const float displacement = 20.0;
    const float opacity = 1.0;
    const float eta = 0.20;
    const float specular = 0.40;
    const float roughness = 0.50;
    const float metal = 0.50;

    float pow2(float x)
    {
        return x * x;
    }

    float RoughnessToAlpha(float roughness)
    {
        const float minRoughness = 0.089;
        const float minRoughnessSquare = 0.007921;
        return clamp(pow2(roughness), minRoughnessSquare, 1.0);
    }

    float DistributionGGX(float roughness, float cosNToH)
    {
        float alpha = RoughnessToAlpha(roughness);
        float alpha2 = pow2(alpha);
        float f = (cosNToH * alpha2 - cosNToH) * cosNToH + 1.0;
        return alpha2 / pow2(f) * piInv;
    }

    float VisibilitySmithGGXCorrelatedApprox(float roughness, float cosNToV, float cosNToL)
    {
        float alpha = RoughnessToAlpha(roughness);
        float termV = cosNToL * (cosNToV * (1.0 - alpha) + alpha);
        float termL = cosNToV * (cosNToL * (1.0 - alpha) + alpha);
        return 0.5 / (termV + termL);
    }

    vec3 FresnelSchlick(vec3 F0, float cosVToH)
    {
        float f = pow(1.0 - cosVToH, 5.0);
        return saturate(50.0 * F0.g) * f + (1.0 - f) * F0;
    }

    vec4 scatter(vec3 pos, vec3 displacementNormal, vec3 shadingNormal, float eta)
    {
        vec3 viewDir = vec3(0.0, 0.0, 1.0);
        vec3 lightDir = lightDirection;

        float cosNToL = dot(shadingNormal, lightDir);
        if (cosNToL <= 0.0) return vec4(0.0);

        vec3 halfDir = normalize(viewDir + lightDir);
        float cosNToV = saturate(dot(shadingNormal, viewDir));
        float cosNToH = saturate(dot(shadingNormal, halfDir));
        float cosVToH = saturate(dot(viewDir, halfDir));

        float distribution = DistributionGGX(roughness, cosNToH);
        float visibility = VisibilitySmithGGXCorrelatedApprox(roughness, cosNToV, cosNToL);

        vec3 albedo = image.eval(pos.xy).rgb;
        vec3 diffuseColor = mix(albedo, vec3(0.0), metal);
        vec3 specularColor = mix(vec3(0.08 * specular), albedo, metal);
        vec3 fresnel = FresnelSchlick(specularColor, cosVToH);

        vec3 reflectedColor = distribution * visibility * fresnel * cosNToL * lightColor.rgb;
        vec3 refractedColor = diffuseColor * cosNToL * lightColor.rgb;
        return vec4(reflectedColor + refractedColor, 1.0);
    }

    vec4 main(vec2 fragCoord)
    {
        vec3 pos = vec3(fragCoord.xy, displacement);
        vec3 normal = normalize(mask.eval(fragCoord).xyz * 2.0 - 1.0);
        if (mask.eval(fragCoord).xyz == vec3(0.0)) {
            normal = vec3(0.0, 0.0, 1.0);
        }
        vec3 displacementNormal =
            normalize(vec3(1.0 / scale, 1.0 / scale, 1.0 / (height * lightIntensity * displacement)) * normal);
        vec3 shadingNormal = normalize(vec3(1.0 / scale, 1.0 / scale, 1.0 / (height * lightIntensity)) * normal);
        return scatter(pos, displacementNormal, shadingNormal, eta);
    }
"##;

static DIRECTION_LIGHT_NO_NORMAL_SHADER_STRING: &str = r##"
    uniform shader image;
    uniform vec2 iResolution;
    uniform vec3 lightDirection;
    uniform vec4 lightColor;
    uniform float lightIntensity;

    const float piInv = 0.3183099;
    const float aspect = 2.17;
    const float scale = 1.27;
    const float height = 0.10;
    const float displacement = 20.0;
    const float opacity = 1.0;
    const float eta = 0.20;
    const float specular = 0.40;
    const float roughness = 0.50;
    const float metal = 0.50;

    float pow2(float x)
    {
        return x * x;
    }

    float RoughnessToAlpha(float roughness)
    {
        const float minRoughness = 0.089;
        const float minRoughnessSquare = 0.007921;
        return clamp(pow2(roughness), minRoughnessSquare, 1.0);
    }

    float DistributionGGX(float roughness, float cosNToH)
    {
        float alpha = RoughnessToAlpha(roughness);
        float alpha2 = pow2(alpha);
        float f = (cosNToH * alpha2 - cosNToH) * cosNToH + 1.0;
        return alpha2 / pow2(f) * piInv;
    }

    float VisibilitySmithGGXCorrelatedApprox(float roughness, float cosNToV, float cosNToL)
    {
        float alpha = RoughnessToAlpha(roughness);
        float termV = cosNToL * (cosNToV * (1.0 - alpha) + alpha);
        float termL = cosNToV * (cosNToL * (1.0 - alpha) + alpha);
        return 0.5 / (termV + termL);
    }

    vec3 FresnelSchlick(vec3 F0, float cosVToH)
    {
        float f = pow(1.0 - cosVToH, 5.0);
        return saturate(50.0 * F0.g) * f + (1.0 - f) * F0;
    }

    vec4 scatter(vec3 pos, vec3 displacementNormal, vec3 shadingNormal, float eta)
    {
        vec3 viewDir = vec3(0.0, 0.0, 1.0);
        vec3 lightDir = lightDirection;

        float cosNToL = dot(shadingNormal, lightDir);
        if (cosNToL <= 0.0) return vec4(0.0);

        vec3 halfDir = normalize(viewDir + lightDir);
        float cosNToV = saturate(dot(shadingNormal, viewDir));
        float cosNToH = saturate(dot(shadingNormal, halfDir));
        float cosVToH = saturate(dot(viewDir, halfDir));

        float distribution = DistributionGGX(roughness, cosNToH);
        float visibility = VisibilitySmithGGXCorrelatedApprox(roughness, cosNToV, cosNToL);

        vec3 albedo = image.eval(pos.xy).rgb;
        vec3 diffuseColor = mix(albedo, vec3(0.0), metal);
        vec3 specularColor = mix(vec3(0.08 * specular), albedo, metal);
        vec3 fresnel = FresnelSchlick(specularColor, cosVToH);

        vec3 reflectedColor = distribution * visibility * fresnel * cosNToL * lightColor.rgb;
        vec3 refractedColor = diffuseColor * cosNToL * lightColor.rgb;
        return vec4(reflectedColor + refractedColor, 1.0);
    }

    vec4 main(vec2 fragCoord)
    {
        vec3 pos = vec3(fragCoord.xy, displacement);
        vec3 normal = vec3(0.0, 0.0, 1.0);
        vec3 displacementNormal =
            normalize(vec3(1.0 / scale, 1.0 / scale, 1.0 / (height * lightIntensity * displacement)) * normal);
        vec3 shadingNormal = normalize(vec3(1.0 / scale, 1.0 / scale, 1.0 / (height * lightIntensity)) * normal);
        return scatter(pos, displacementNormal, shadingNormal, eta);
    }
"##;

static DIRECTION_LIGHT_EFFECT: std::sync::OnceLock<Result<std::sync::Arc<crate::drawing::RuntimeEffect>, String>> = std::sync::OnceLock::new();
static DIRECTION_LIGHT_NO_NORMAL_EFFECT: std::sync::OnceLock<Result<std::sync::Arc<crate::drawing::RuntimeEffect>, String>> = std::sync::OnceLock::new();

fn get_direction_light_effect() -> Option<std::sync::Arc<crate::drawing::RuntimeEffect>> {
    DIRECTION_LIGHT_EFFECT.get_or_init(|| {
        crate::drawing::RuntimeEffect::create_for_shader(DIRECTION_LIGHT_SHADER_STRING)
    }).clone().ok()
}

fn get_direction_light_no_normal_effect() -> Option<std::sync::Arc<crate::drawing::RuntimeEffect>> {
    DIRECTION_LIGHT_NO_NORMAL_EFFECT.get_or_init(|| {
        crate::drawing::RuntimeEffect::create_for_shader(DIRECTION_LIGHT_NO_NORMAL_SHADER_STRING)
    }).clone().ok()
}

impl crate::shader_filter::GEShaderFilter for GEDirectionLightShaderFilter {
    fn type_name(&self) -> &str { "DirectionLight" }

    fn set_shader_filter_canvasinfo(&self, info: &crate::params::CanvasInfo) {
        *self.canvas_info.borrow_mut() = info.clone();
    }

    fn set_support_headroom(&self, headroom: f32) {
        self.support_headroom.set(headroom);
    }

    fn on_process_image(&self, canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        use crate::shader_filter::FilterParams;
        let params = match &self.params {
            FilterParams::DirectionLight(p) => p,
            _ => {
                Self::log_error("Params mismatch");
                return image;
            }
        };

        let image = match image {
            Some(img) => img,
            None => {
                Self::log_error("Input image is None");
                return None;
            }
        };

        let width = image.width() as f32;
        let height = image.height() as f32;
        if height < 1e-6 || width < 1e-6 {
            Self::log_error("Image dimensions too small");
            return None;
        }

        let mut lighting_builder;
        let canvas_info = self.canvas_info.borrow();
        if params.mask.is_some() {
            let effect = match get_direction_light_effect() {
                Some(e) => e,
                None => {
                    Self::log_error("directionLightShader init failed");
                    return Some(image);
                }
            };
            let mut builder = crate::drawing::RuntimeShaderBuilder::new(effect);
            let mask_shader = params.mask.as_ref().unwrap().generate_drawing_shader(
                canvas_info.geoWidth, canvas_info.geoHeight,
            );
            let mask_shader = match mask_shader {
                Some(s) => s,
                None => {
                    Self::log_error("mask generate failed");
                    return Some(image);
                }
            };
            builder.set_shader_child("mask", &*mask_shader);
            lighting_builder = builder;
        } else {
            let effect = match get_direction_light_no_normal_effect() {
                Some(e) => e,
                None => {
                    Self::log_error("directionLightNoNormalShader init failed");
                    return Some(image);
                }
            };
            lighting_builder = crate::drawing::RuntimeShaderBuilder::new(effect);
        }

        let mut image_matrix = canvas_info.mat;
        image_matrix.post_translate(-canvas_info.tranX, -canvas_info.tranY);
        let invert_matrix = match image_matrix.invert() {
            Some(m) => m,
            None => {
                Self::log_error("Invert imageMatrix failed");
                return Some(image);
            }
        };

        let image_shader = crate::drawing::ImageShader::new_with_options(
            image.clone(),
            crate::drawing::TileMode::Clamp,
            crate::drawing::TileMode::Clamp,
            Some(&invert_matrix),
            Some(crate::SamplingOptions::new(crate::FilterMode::Linear)),
        );
        let image_shader = match image_shader {
            Some(s) => s,
            None => {
                Self::log_error("ImageShader creation failed");
                return Some(image);
            }
        };

        lighting_builder.set_child("image", image_shader);
        lighting_builder.set_uniform("iResolution", (canvas_info.geoWidth, canvas_info.geoHeight));
        lighting_builder.set_uniform("lightDirection", (
            params.lightDirection.x,
            params.lightDirection.y,
            -params.lightDirection.z,
        ));
        lighting_builder.set_uniform("lightColor", [
            params.lightColor.x,
            params.lightColor.y,
            params.lightColor.z,
            params.lightColor.w,
        ]);
        lighting_builder.set_uniform("lightIntensity", params.lightIntensity);

        let result = lighting_builder.make_image_with_context(canvas.get_gpu_context(), &image_matrix, &image.get_image_info(), false);
        match result {
            Some(img) => Some(img),
            None => {
                Self::log_error("make lightingImage failed");
                Some(image)
            }
        }
    }

    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

pub struct GEMaskTransitionShaderFilter {
    canvas_info: std::cell::RefCell<crate::params::CanvasInfo>,
    support_headroom: std::cell::Cell<f32>,
    params: crate::shader_filter::FilterParams,
    cache: std::cell::RefCell<Option<std::sync::Arc<dyn std::any::Any>>>,
}

impl GEMaskTransitionShaderFilter {
    pub fn new(params: &crate::params::GEMaskTransitionShaderFilterParams) -> Self {
        GEMaskTransitionShaderFilter {
            canvas_info: std::cell::RefCell::new(crate::params::CanvasInfo::default()),
            support_headroom: std::cell::Cell::new(0.0),
            params: crate::shader_filter::FilterParams::MaskTransition(params.clone()),
            cache: std::cell::RefCell::new(None),
        }
    }

    fn get_mask_transition_effect() -> Option<crate::drawing::RuntimeShaderBuilder> {
        static EFFECT: std::sync::OnceLock<std::result::Result<std::sync::Arc<crate::drawing::RuntimeEffect>, String>> = std::sync::OnceLock::new();
        let effect = EFFECT.get_or_init(|| {
            let prog = r#"
                uniform shader alphaMask;
                uniform shader topLayer;
                uniform shader bottomLayer;
                uniform float factor;
                uniform float inverseFlag;

                vec4 main(vec2 fragCoord) {
                    float alpha = alphaMask.eval(fragCoord).a * factor;
                    alpha = mix(alpha, 1.0 - alpha, inverseFlag);
                    vec4 topColor = topLayer.eval(fragCoord);
                    vec4 bottomColor = bottomLayer.eval(fragCoord);
                    vec4 finalColor = mix(bottomColor, topColor, 1.0 - alpha);
                    return finalColor;
                }
            "#;
            crate::drawing::RuntimeEffect::create_for_shader(prog)
        });
        match effect {
            Ok(e) => Some(crate::drawing::RuntimeShaderBuilder::new(e.clone())),
            Err(e) => {
                crate::log::LOGE(&format!("GEMaskTransitionShaderFilter::MakeTransitionBlendEffect failed: {}", e));
                None
            }
        }
    }
}

impl crate::shader_filter::GEShaderFilter for GEMaskTransitionShaderFilter {
    fn type_name(&self) -> &str { "MaskTransition" }

    fn on_process_image(&self, canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        let (mask, factor, inverse) = match &self.params {
            crate::shader_filter::FilterParams::MaskTransition(params) => {
                (params.mask.clone(), params.factor, params.inverse)
            }
            _ => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage params mismatch");
                return image;
            }
        };

        if image.is_none() || mask.is_none() {
            crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage input parameter is invalid");
            return image;
        }

        let image = image.unwrap();
        let mask = mask.unwrap();

        let canvas_info = self.canvas_info.borrow();
        let mut matrix = canvas_info.mat;
        matrix.post_translate(-canvas_info.tranX, -canvas_info.tranY);
        let invert_matrix = match matrix.invert() {
            Some(m) => m,
            None => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage Invert matrix failed");
                return Some(image);
            }
        };

        let cache = self.cache.borrow().clone();
        if cache.is_none() {
            let cache_data: std::sync::Arc<(std::sync::Arc<crate::Image>, crate::Matrix)> =
                std::sync::Arc::new((image.clone(), invert_matrix));
            *self.cache.borrow_mut() = Some(cache_data);
            return Some(image);
        }

        let cache_data = cache.unwrap();
        let ref_any: &dyn std::any::Any = &*cache_data;
        let (cache_image, cache_matrix) = match ref_any.downcast_ref::<(std::sync::Arc<crate::Image>, crate::Matrix)>() {
            Some(pair) => (&pair.0, pair.1),
            None => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage cache type mismatch");
                return Some(image);
            }
        };

        let mask_shader = match mask.generate_drawing_shader(canvas_info.geoWidth, canvas_info.geoHeight) {
            Some(s) => s,
            None => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage maskEffectShader generate failed");
                return Some(image);
            }
        };

        let mut builder = match Self::get_mask_transition_effect() {
            Some(b) => b,
            None => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage get mask transition effect failed");
                return Some(image);
            }
        };

        let top_layer = match crate::drawing::ImageShader::new(
            cache_image.clone(),
            crate::drawing::TileMode::Clamp,
            crate::drawing::TileMode::Clamp,
            Some(&cache_matrix),
        ) {
            Some(s) => s,
            None => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage topLayer shader creation failed");
                return Some(image);
            }
        };

        let bottom_layer = match crate::drawing::ImageShader::new(
            image.clone(),
            crate::drawing::TileMode::Clamp,
            crate::drawing::TileMode::Clamp,
            Some(&invert_matrix),
        ) {
            Some(s) => s,
            None => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage bottomLayer shader creation failed");
                return Some(image);
            }
        };

        builder.set_child("alphaMask", mask_shader.as_ref());
        builder.set_child("topLayer", top_layer.as_ref());
        builder.set_child("bottomLayer", bottom_layer.as_ref());
        builder.set_uniform("factor", factor.clamp(0.0, 1.0));
        builder.set_uniform("inverseFlag", if inverse { 1.0_f32 } else { 0.0_f32 });

        match builder.make_image_with_context(canvas.get_gpu_context(), &matrix, &image.get_image_info(), false) {
            Some(img) => Some(img),
            None => {
                crate::log::LOGE("GEMaskTransitionShaderFilter::OnProcessImage make image failed");
                Some(image)
            }
        }
    }

    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }

    fn get_cache(&self) -> Option<std::sync::Arc<dyn std::any::Any>> {
        self.cache.borrow().clone()
    }

    fn set_cache(&self, cache: Option<std::sync::Arc<dyn std::any::Any>>) {
        *self.cache.borrow_mut() = cache;
    }

    fn set_shader_filter_canvasinfo(&self, info: &crate::params::CanvasInfo) {
        *self.canvas_info.borrow_mut() = info.clone();
    }

    fn set_support_headroom(&self, headroom: f32) {
        self.support_headroom.set(headroom);
    }
}

#[cfg(feature = "ohos")]
fn get_system_property_cow(name: &std::ffi::CStr, default: &std::ffi::CStr) -> std::borrow::Cow<'static, str> {
    extern "C" {
        fn GetParameter(name: *const std::os::raw::c_char, default: *const std::os::raw::c_char) -> *const std::os::raw::c_char;
    }
    let result_ptr = unsafe { GetParameter(name.as_ptr(), default.as_ptr()) };
    if result_ptr.is_null() {
        default.to_string_lossy()
    } else {
        unsafe { std::ffi::CStr::from_ptr(result_ptr) }.to_string_lossy()
    }
}

#[cfg(not(feature = "ohos"))]
fn get_mask_linear_blur_enabled() -> bool {
    false
}

#[cfg(feature = "ohos")]
fn get_mask_linear_blur_enabled() -> bool {
    static MASK_LINEAR_BLUR_ENABLED: OnceLock<bool> = OnceLock::new();
    *MASK_LINEAR_BLUR_ENABLED.get_or_init(|| {
        let c_name = std::ffi::CString::new("persist.sys.graphic.maskLinearBlurEnabled").unwrap();
        let c_default = std::ffi::CString::new("1").unwrap();
        let val = get_system_property_cow(&c_name, &c_default);
        val.parse::<i32>().unwrap_or(0) != 0
    })
}

const DIRECTION_NUM: u8 = 4; // LEFT=0, TOP=1, RIGHT=2, BOTTOM=3
const FLOAT_ZERO_THRESHOLD: f32 = 0.001;

fn calc_direction_bias(mat: &Matrix) -> u8 {
    let mat0 = mat.vals[0];
    let mat1 = mat.vals[1];
    let mat3 = mat.vals[3];
    let mat4 = mat.vals[4];
    if mat1 > FLOAT_ZERO_THRESHOLD && mat3 < -FLOAT_ZERO_THRESHOLD {
        1 // rotate 90
    } else if mat0 < -FLOAT_ZERO_THRESHOLD && mat4 < -FLOAT_ZERO_THRESHOLD {
        2 // rotate 180
    } else if mat1 < -FLOAT_ZERO_THRESHOLD && mat3 > FLOAT_ZERO_THRESHOLD {
        3 // rotate 270
    } else {
        0
    }
}

fn transform_gradient_blur_direction(direction: &mut u8, direction_bias: u8) {
    // pre-adjustment: convert diagonal directions to primary-equivalent space
    if *direction == 5 { // LEFT_BOTTOM
        *direction += 2; // 5 -> 7
    } else if *direction == 6 || *direction == 7 { // RIGHT_TOP, RIGHT_BOTTOM
        *direction -= 1; // 6->5, 7->6
    }
    // rotation based on direction_bias
    if *direction <= 3 {
        if *direction < direction_bias {
            *direction += DIRECTION_NUM;
        }
        *direction -= direction_bias;
    } else {
        *direction -= DIRECTION_NUM;
        if *direction < direction_bias {
            *direction += DIRECTION_NUM;
        }
        *direction -= direction_bias;
        *direction += DIRECTION_NUM;
    }
    // post-restoration
    if *direction == 7 { // RIGHT_BOTTOM
        *direction -= 2; // 7 -> 5
    } else if *direction == 5 || *direction == 6 { // LEFT_BOTTOM or RIGHT_TOP
        *direction += 1; // 5->6, 6->7
    }
}

pub struct GELinearGradientBlurShaderFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
    direction: u8,
    blur_radius: f32,
    is_radius_gradient: bool,
    fraction_stops: Vec<(f32, f32)>,
    mat: Matrix,
    tran_x: f32,
    tran_y: f32,
    is_offscreen_canvas: bool,
}

impl GELinearGradientBlurShaderFilter {
    pub fn new(params: &crate::params::GELinearGradientBlurShaderFilterParams) -> Self {
        let direction = params.direction as u8;
        let blur_radius = params.blurRadius;
        let is_radius_gradient = params.isRadiusGradient;
        let fraction_stops = params.fractionStops.clone();
        let mat = params.mat.clone();
        let tran_x = params.tranX;
        let tran_y = params.tranY;
        let is_offscreen = params.isOffscreenCanvas;
        GELinearGradientBlurShaderFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::LinearGradientBlur(params.clone()),
            direction,
            blur_radius,
            is_radius_gradient,
            fraction_stops,
            mat,
            tran_x,
            tran_y,
            is_offscreen_canvas: is_offscreen,
        }
    }

    fn compute_scale(&self, width: f32, height: f32) -> f32 {
        if get_mask_linear_blur_enabled() && !self.is_radius_gradient {
            1.0
        } else {
            if width * height < 10000.0 {
                0.7
            } else {
                0.5
            }
        }
    }
}

impl crate::shader_filter::GEShaderFilter for GELinearGradientBlurShaderFilter {
    fn type_name(&self) -> &str { "LinearGradientBlur" }

    fn on_process_image(&self, _canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        let image = match image {
            Some(img) => img,
            None => return None,
        };
        if self.blur_radius <= 0.0 {
            return Some(image);
        }

        let bias = calc_direction_bias(&self.mat);
        let mut dir = self.direction;
        transform_gradient_blur_direction(&mut dir, bias);

        let mask_linear_blur = get_mask_linear_blur_enabled();
        let (blur_type_is_alpha_blend, mut radius) = if mask_linear_blur && !self.is_radius_gradient {
            (true, self.blur_radius / 2.0)
        } else {
            let r = self.blur_radius.clamp(0.0, 60.0);
            (false, r)
        };

        let scale = self.compute_scale(dst.right - dst.left, dst.bottom - dst.top);

        // Placeholder: actual drawing not yet implemented; return original image after path selection.
        // The path selection (alpha blend vs radius gradient) and radius clamping match C++ behaviour.
        let _ = (dir, blur_type_is_alpha_blend, scale);
        Some(image)
    }

    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

pub struct GEEdgeLightShaderFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: std::cell::Cell<f32>,
    color: std::cell::Cell<[f32; 4]>,
    params: crate::shader_filter::FilterParams,
}
impl GEEdgeLightShaderFilter {
    pub fn new(params: &crate::params::GEEdgeLightShaderFilterParams) -> Self {
        let color_arr = [params.color.x, params.color.y, params.color.z, params.color.w];
        GEEdgeLightShaderFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: std::cell::Cell::new(0.0),
            color: std::cell::Cell::new(color_arr),
            params: crate::shader_filter::FilterParams::EdgeLight(params.clone()),
        }
    }
}
impl crate::shader_filter::GEShaderFilter for GEEdgeLightShaderFilter {
    fn type_name(&self) -> &str { "EdgeLight" }
    fn on_process_image(&self, _canvas: &crate::Canvas, image: Option<std::sync::Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<std::sync::Arc<crate::Image>> {
        if let Some(ref img) = image {
            let w = img.width() as f32;
            let h = img.height() as f32;
            if w < 1e-6 || h < 1e-6 {
                eprintln!("[GEEdgeLightShaderFilter] Input image size invalid.");
                return None;
            }
            // processing not implemented, always return None
            return None;
        }
        eprintln!("[GEEdgeLightShaderFilter] input image is invalid.");
        None
    }
    fn preprocess(&self, _canvas: &crate::Canvas, _src: crate::Rect, _dst: crate::Rect) {
        if crate::tone_mapping::GEToneMappingHelper::need_tone_mapping(self.support_headroom.get()) {
            let mut color = self.color.get();
            let high_color = color[0].max(color[1]).max(color[2]).max(1.0);
            let compress_ratio = crate::tone_mapping::GEToneMappingHelper::get_brightness_mapping(self.support_headroom.get(), high_color) / high_color;
            color[0] *= compress_ratio;
            color[1] *= compress_ratio;
            color[2] *= compress_ratio;
            // alpha channel is not scaled in C++
            self.color.set(color);
        }
    }
    fn set_support_headroom(&self, headroom: f32) {
        self.support_headroom.set(headroom);
    }
    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

// Dispersion shader sources
const DISPERSION_NO_MASK_PROG: &str = r#"
    uniform shader srcImageShader;
    uniform half2 iResolution;
    uniform float opacity;
    uniform float redOffsetX;
    uniform float redOffsetY;
    uniform float greenOffsetX;
    uniform float greenOffsetY;
    uniform float blueOffsetX;
    uniform float blueOffsetY;

    half4 main(float2 coord)
    {
        half2 redUV = coord + half2(redOffsetX, redOffsetY);
        half2 greenUV = coord + half2(greenOffsetX, greenOffsetY);
        half2 blueUV = coord + half2(blueOffsetX, blueOffsetY);
        half4 original = srcImageShader.eval(coord);
        half4 result = half4(srcImageShader.eval(redUV).r,
                              srcImageShader.eval(greenUV).g,
                              srcImageShader.eval(blueUV).b,
                              original.a);
        return mix(original, result, opacity);
    }
"#;

const DISPERSION_MASK_PROG: &str = r#"
    uniform shader srcImageShader;
    uniform shader maskShader;
    uniform half2 iResolution;
    uniform float opacity;
    uniform float redOffsetX;
    uniform float redOffsetY;
    uniform float greenOffsetX;
    uniform float greenOffsetY;
    uniform float blueOffsetX;
    uniform float blueOffsetY;

    half4 main(float2 coord)
    {
        half2 redUV = coord + half2(redOffsetX, redOffsetY);
        half2 greenUV = coord + half2(greenOffsetX, greenOffsetY);
        half2 blueUV = coord + half2(blueOffsetX, blueOffsetY);
        half4 original = srcImageShader.eval(coord);
        half4 result = half4(srcImageShader.eval(redUV).r,
                              srcImageShader.eval(greenUV).g,
                              srcImageShader.eval(blueUV).b,
                              original.a);
        half4 mixed = mix(original, result, opacity);
        half maskAlpha = maskShader.eval(coord).a;
        return mix(original, mixed, maskAlpha);
    }
"#;

static DISPERSION_NO_MASK_EFFECT: OnceLock<Result<Arc<crate::RuntimeEffect>, String>> = OnceLock::new();
static DISPERSION_MASK_EFFECT: OnceLock<Result<Arc<crate::RuntimeEffect>, String>> = OnceLock::new();

pub struct GEDispersionShaderFilter {
    canvas_info: crate::params::CanvasInfo,
    support_headroom: f32,
    params: crate::shader_filter::FilterParams,
}

impl GEDispersionShaderFilter {
    pub fn new(params: &crate::params::GEDispersionShaderFilterParams) -> Self {
        GEDispersionShaderFilter {
            canvas_info: crate::params::CanvasInfo::default(),
            support_headroom: 0.0,
            params: crate::shader_filter::FilterParams::Dispersion(params.clone()),
        }
    }
}

impl crate::shader_filter::GEShaderFilter for GEDispersionShaderFilter {
    fn type_name(&self) -> &str { "Dispersion" }

    fn on_process_image(&self, _canvas: &crate::Canvas, image: Option<Arc<crate::Image>>, _src: crate::Rect, _dst: crate::Rect) -> Option<Arc<crate::Image>> {
        let original = image?;
        let params = match &self.params {
            crate::shader_filter::FilterParams::Dispersion(p) => p,
            _ => return Some(original),
        };

        let width = original.width() as f32;
        let height = original.height() as f32;

        // If no offsets and no mask and opacity zero, return original unchanged
        if params.redOffset == (0.0, 0.0) && params.greenOffset == (0.0, 0.0) && params.blueOffset == (0.0, 0.0) && params.opacity == 0.0 && params.mask.is_none() {
            return Some(original);
        }

        let image_shader = crate::ImageShader::new(original.clone(), crate::TileMode::Clamp, crate::TileMode::Clamp, None)?;

        let (effect, has_mask) = if params.mask.is_some() {
            (DISPERSION_MASK_EFFECT.get_or_init(|| {
                crate::RuntimeEffect::make_for_shader(DISPERSION_MASK_PROG)
            }), true)
        } else {
            (DISPERSION_NO_MASK_EFFECT.get_or_init(|| {
                crate::RuntimeEffect::make_for_shader(DISPERSION_NO_MASK_PROG)
            }), false)
        };

        let effect = match effect {
            Ok(e) => e.clone(),
            Err(e) => {
                eprintln!("[GEDispersionShaderFilter] shader compile error: {}", e);
                return Some(original);
            }
        };

        let mut builder = effect.make_shader();
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("opacity", params.opacity);
        builder.set_uniform("redOffsetX", params.redOffset.0);
        builder.set_uniform("redOffsetY", params.redOffset.1);
        builder.set_uniform("greenOffsetX", params.greenOffset.0);
        builder.set_uniform("greenOffsetY", params.greenOffset.1);
        builder.set_uniform("blueOffsetX", params.blueOffset.0);
        builder.set_uniform("blueOffsetY", params.blueOffset.1);
        builder.set_child("srcImageShader", &image_shader);

        if has_mask {
            if let Some(ref mask) = params.mask {
                if let Some(mask_shader) = mask.generate_drawing_shader(width, height) {
                    // wrap to meet set_child Debug requirement
                    #[derive(Debug)]
                    struct MaskShaderWrapper(Arc<dyn crate::ShaderEffect>);
                    builder.set_child("maskShader", MaskShaderWrapper(mask_shader));
                } else {
                    eprintln!("[GEDispersionShaderFilter] failed to generate mask shader");
                    return Some(original);
                }
            }
        }

        match builder.make_image_with_context(_canvas.get_gpu_context(), &crate::Matrix::identity(), &original.get_image_info(), false) {
            Some(img) => Some(img),
            None => {
                eprintln!("[GEDispersionShaderFilter] make_image failed");
                Some(original)
            }
        }
    }

    fn params(&self) -> &crate::shader_filter::FilterParams { &self.params }
}

const HORIZONTAL_BLUR_SHADER: &str = "
uniform half r;
uniform shader imageShader;
uniform shader gradientShader;
half4 boxFilter(float2 coord, half radius)
{
    half4 sum = vec4(0.0);
    half div = 0;
    for (half x = -30.0; x < 30.0; x += 1.0) {
        if (x > radius) {
            break;
        }
        if (abs(x) < radius) {
            div += 1;
            sum += imageShader.eval(coord + float2(x, 0));
        }
    }
    return half4(sum.xyz / div, 1.0);
}
half4 main(float2 coord)
{
    if (abs(gradientShader.eval(coord).a - 0) < 0.001) {
        return imageShader.eval(coord);
    }
    float val = clamp(r * gradientShader.eval(coord).a, 1.0, r);
    return boxFilter(coord, val);
}
";

const VERTICAL_BLUR_SHADER: &str = "
uniform half r;
uniform shader imageShader;
uniform shader gradientShader;
half4 boxFilter(float2 coord, half radius)
{
    half4 sum = vec4(0.0);
    half div = 0;
    for (half y = -30.0; y < 30.0; y += 1.0) {
        if (y > radius) {
            break;
        }
        if (abs(y) < radius) {
            div += 1;
            sum += imageShader.eval(coord + float2(0, y));
        }
    }
    return half4(sum.xyz / div, 1.0);
}
half4 main(float2 coord)
{
    if (abs(gradientShader.eval(coord).a - 0) < 0.001) {
        return imageShader.eval(coord);
    }
    float val = clamp(r * gradientShader.eval(coord).a, 1.0, r);
    return boxFilter(coord, val);
}
";

const TEXTURE_SHADER: &str = "
uniform shader imageInput;
half4 main(float2 xy) {
    return imageInput.eval(xy);
}
";

static HORIZONTAL_EFFECT: std::sync::OnceLock<Option<Arc<RuntimeEffect>>> = std::sync::OnceLock::new();
static VERTICAL_EFFECT: std::sync::OnceLock<Option<Arc<RuntimeEffect>>> = std::sync::OnceLock::new();
static TEXTURE_EFFECT: std::sync::OnceLock<Option<Arc<RuntimeEffect>>> = std::sync::OnceLock::new();

fn get_horizontal_effect() -> Option<Arc<RuntimeEffect>> {
    HORIZONTAL_EFFECT.get_or_init(|| {
        match RuntimeEffect::create_for_shader(HORIZONTAL_BLUR_SHADER) {
            Ok(eff) => Some(eff),
            Err(e) => {
                eprintln!("GEVariableRadiusBlurShaderFilter::RuntimeShader horizontalBoxBlurShaderEffect create failed: {}", e);
                None
            }
        }
    }).clone()
}

fn get_vertical_effect() -> Option<Arc<RuntimeEffect>> {
    VERTICAL_EFFECT.get_or_init(|| {
        match RuntimeEffect::create_for_shader(VERTICAL_BLUR_SHADER) {
            Ok(eff) => Some(eff),
            Err(e) => {
                eprintln!("GEVariableRadiusBlurShaderFilter::RuntimeShader verticalBoxBlurShaderEffect create failed: {}", e);
                None
            }
        }
    }).clone()
}

fn get_texture_effect() -> Option<Arc<RuntimeEffect>> {
    TEXTURE_EFFECT.get_or_init(|| {
        match RuntimeEffect::create_for_shader(TEXTURE_SHADER) {
            Ok(eff) => Some(eff),
            Err(e) => {
                eprintln!("GEVariableRadiusBlurShaderFilter::RuntimeShader textureShaderEffect create failed: {}", e);
                None
            }
        }
    }).clone()
}

pub struct GEVariableRadiusBlurShaderFilter {
    mask: Option<Arc<dyn GEShaderMask>>,
    blur_radius: f32,
    canvas_info: CanvasInfo,
    support_headroom: f32,
    params: FilterParams,
}

impl GEVariableRadiusBlurShaderFilter {
    pub fn new(params: &GEVariableRadiusBlurShaderFilterParams) -> Self {
        GEVariableRadiusBlurShaderFilter {
            mask: params.mask.clone(),
            blur_radius: params.blurRadius,
            canvas_info: CanvasInfo::default(),
            support_headroom: 0.0,
            params: FilterParams::VariableRadiusBlur(params.clone()),
        }
    }

    fn draw_box_linear_gradient_blur(&self, canvas: &Canvas, image: Arc<Image>, radius: f32, mask_shader: Arc<dyn ShaderEffect>, dst: Rect, image_info: &ImageInfo) -> Option<Arc<Image>> {
        let texture_effect = get_texture_effect()?;
        let mut blur_matrix = Matrix::identity();
        blur_matrix.post_translate(dst.left, dst.top);
        let tmp_blur = self.build_box_linear_gradient_blur(canvas, &image, radius, &mask_shader, &blur_matrix, image_info)?;
        let inv_blur_matrix = Matrix::identity();
        let sampling = SamplingOptions::new(FilterMode::Linear);
        let blur_shader = ImageShader::new_with_options(tmp_blur.clone(), TileMode::Clamp, TileMode::Clamp, Some(&inv_blur_matrix), Some(sampling))?;
        let mut builder = RuntimeShaderBuilder::new(texture_effect);
        builder.set_shader_child("imageInput", &*blur_shader);
        let dst_info = ImageInfo {
            width: ((dst.right - dst.left).max(0.0)) as u32,
            height: ((dst.bottom - dst.top).max(0.0)) as u32,
            ..*image_info
        };
        builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &dst_info, false)
    }

    fn build_box_linear_gradient_blur(&self, canvas: &Canvas, image: &Arc<Image>, radius: f32, mask_shader: &Arc<dyn ShaderEffect>, blur_matrix: &Matrix, image_info: &ImageInfo) -> Option<Arc<Image>> {
        let horizontal_effect = get_horizontal_effect()?;
        let vertical_effect = get_vertical_effect()?;
        let scaled_width = (image_info.width as f32).ceil() as u32;
        let scaled_height = (image_info.height as f32).ceil() as u32;
        let scaled_info = ImageInfo {
            width: scaled_width,
            height: scaled_height,
            ..*image_info
        };
        let linear = SamplingOptions::new(FilterMode::Linear);
        let mut local_image: Arc<Image> = image.clone();
        let mut image_shader = ImageShader::new_with_options(local_image.clone(), TileMode::Clamp, TileMode::Clamp, Some(blur_matrix), Some(linear))?;
        for i in 0..4 {
            let effect = if i % 2 == 0 { horizontal_effect.clone() } else { vertical_effect.clone() };
            let mut builder = RuntimeShaderBuilder::new(effect);
            builder.set_uniform("r", radius);
            builder.set_shader_child("gradientShader", &**mask_shader);
            builder.set_shader_child("imageShader", &*image_shader);
            local_image = builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &scaled_info, false)?;
            image_shader = ImageShader::new_with_options(local_image.clone(), TileMode::Clamp, TileMode::Clamp, Some(&Matrix::identity()), Some(linear))?;
        }
        Some(local_image)
    }
}

impl GEShaderFilter for GEVariableRadiusBlurShaderFilter {
    fn type_name(&self) -> &str { "VariableRadiusBlur" }

    fn on_process_image(&self, canvas: &Canvas, image: Option<Arc<Image>>, _src: Rect, dst: Rect) -> Option<Arc<Image>> {
        if image.is_none() || self.blur_radius <= 0.0 || self.mask.is_none() {
            return image;
        }
        let img = image.as_ref().unwrap();
        eprintln!("GEVariableRadiusBlurShaderFilter::OnProcessImage radius: {}", self.blur_radius);
        let mask_shader = match self.mask.as_ref().unwrap().generate_drawing_shader(img.width() as f32, img.height() as f32) {
            Some(s) => s,
            None => {
                eprintln!("GEVariableRadiusBlurShaderFilter::OnProcessImage mask generate failed");
                return image;
            }
        };
        let radius = self.blur_radius.clamp(0.0, 60.0) / 2.0;
        let _ = get_horizontal_effect();
        let _ = get_vertical_effect();
        let _ = get_texture_effect();
        let image_info = img.get_image_info();
        self.draw_box_linear_gradient_blur(canvas, img.clone(), radius, mask_shader, dst, &image_info)
            .or_else(|| {
                eprintln!("GEVariableRadiusBlurShaderFilter::OnProcessImage blur failed");
                image
            })
    }

    fn params(&self) -> &FilterParams { &self.params }
}
