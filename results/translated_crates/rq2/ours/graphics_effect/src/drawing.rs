pub use crate::*;

// Rust-native stubs for OHOS Drawing/Skia types: fulfil the API surface
// required by the generated Rust code while keeping the build green.
// Real Skia integration will replace these implementations later.

use std::sync::Arc;

// ---------------------------------------------------------------------------
// Geometry and matrix types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    pub vals: [f32; 9],
}

impl Matrix {
    pub fn identity() -> Self {
        Matrix {
            vals: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn post_translate(&mut self, dx: f32, dy: f32) {
        let m = &mut self.vals;
        m[2] = m[0] * dx + m[1] * dy + m[2];
        m[5] = m[3] * dx + m[4] * dy + m[5];
        m[8] = m[6] * dx + m[7] * dy + m[8];
    }

    pub fn rotate(&mut self, degrees: f32, px: f32, py: f32) {
        let rad = degrees.to_radians();
        let cos = rad.cos();
        let sin = rad.sin();
        let r00 = cos;
        let r01 = -sin;
        let r02 = px - px * cos + py * sin;
        let r10 = sin;
        let r11 = cos;
        let r12 = py - px * sin - py * cos;
        let m = self.vals;
        let n00 = m[0] * r00 + m[1] * r10 + m[2] * 0.0;
        let n01 = m[0] * r01 + m[1] * r11 + m[2] * 0.0;
        let n02 = m[0] * r02 + m[1] * r12 + m[2] * 1.0;
        let n10 = m[3] * r00 + m[4] * r10 + m[5] * 0.0;
        let n11 = m[3] * r01 + m[4] * r11 + m[5] * 0.0;
        let n12 = m[3] * r02 + m[4] * r12 + m[5] * 1.0;
        let n20 = m[6] * r00 + m[7] * r10 + m[8] * 0.0;
        let n21 = m[6] * r01 + m[7] * r11 + m[8] * 0.0;
        let n22 = m[6] * r02 + m[7] * r12 + m[8] * 1.0;
        self.vals = [n00, n01, n02, n10, n11, n12, n20, n21, n22];
    }

    pub fn pre_scale(&mut self, sx: f32, sy: f32) {
        let m = &mut self.vals;
        m[0] *= sx;
        m[3] *= sx;
        m[6] *= sx;
        m[1] *= sy;
        m[4] *= sy;
        m[7] *= sy;
    }

    pub fn post_scale(&mut self, sx: f32, sy: f32) {
        let m = &mut self.vals;
        m[0] *= sx;
        m[1] *= sx;
        m[2] *= sx;
        m[3] *= sy;
        m[4] *= sy;
        m[5] *= sy;
    }

    pub fn invert(&self) -> Option<Matrix> {
        let a = self.vals[0];
        let b = self.vals[1];
        let c = self.vals[2];
        let d = self.vals[3];
        let e = self.vals[4];
        let f = self.vals[5];
        let g = self.vals[6];
        let h = self.vals[7];
        let i = self.vals[8];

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
}

impl Default for Matrix {
    fn default() -> Self {
        Self::identity()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Default for Point {
    fn default() -> Self {
        Point { x: 0.0, y: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Rect {
    pub fn new(l: f32, t: f32, r: f32, b: f32) -> Self {
        Rect { left: l, top: t, right: r, bottom: b }
    }

    pub fn width(&self) -> f32 {
        (self.right - self.left).abs()
    }

    pub fn height(&self) -> f32 {
        (self.bottom - self.top).abs()
    }
}

impl Default for Rect {
    fn default() -> Self {
        Rect { left: 0.0, top: 0.0, right: 0.0, bottom: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2f {
    pub x: f32,
    pub y: f32,
}

impl Default for Vector2f {
    fn default() -> Self {
        Vector2f { x: 0.0, y: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Default for Vector3f {
    fn default() -> Self {
        Vector3f { x: 0.0, y: 0.0, z: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Vector4f {
    fn default() -> Self {
        Vector4f { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color4f {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Default for Color4f {
    fn default() -> Self {
        Color4f { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }
    }
}

pub type Color = Color4f;

// ---------------------------------------------------------------------------
// Canvas, Image, Brush, Paint (minimal drawing interfaces)
// ---------------------------------------------------------------------------

pub struct Canvas {
    // placeholder
}

impl Canvas {
    pub fn new() -> Self { Canvas {} }
    pub fn attach_brush(&self, _brush: &Brush) {}
    pub fn detach_brush(&self) {}
    pub fn draw_image_rect(&self, _image: &Image, _src: Rect, _dst: Rect, _sampling: SamplingOptions) {}
    pub fn draw_rect(&self, _rect: Rect) {}
    pub fn translate(&mut self, _dx: f32, _dy: f32) {}
    pub fn scale(&mut self, _sx: f32, _sy: f32) {}
    pub fn rotate(&mut self, _degrees: f32) {}
    pub fn save(&mut self) -> i32 { 0 }
    pub fn restore(&mut self, _count: i32) {}
    pub fn total_matrix(&self) -> Matrix { Matrix::identity() }

    pub fn get_total_matrix(&self) -> Matrix {
        self.total_matrix()
    }

    pub fn get_device_clip_bounds(&self) -> Rect {
        Rect::default()
    }

    pub fn get_gpu_context(&self) -> Option<&GpuContext> {
        None
    }

    pub fn get_surface(&self) -> Option<Surface> {
        None
    }

    pub fn draw_patch(&self, _points: &[Point; 12], _tex_coords: &[Point; 4], _blend_mode: BlendMode) {
        // stub: no-op
    }
}

pub struct Image {
    pub width: u32,
    pub height: u32,
}

impl Image {
    pub fn new(width: u32, height: u32) -> Self {
        Image { width, height }
    }

    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }

    pub fn get_image_info(&self) -> ImageInfo {
        ImageInfo::new(self.width, self.height)
    }
}

#[derive(Debug)]
pub struct GpuContext;

impl GpuContext {
    pub fn get_hps_effect_support(&self) -> Vec<String> {
        // TODO: query actual GPU extensions for HPS
        Vec::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub color_type: ColorType,
    pub alpha_type: AlphaType,
    pub color_space: ColorSpace,
}

impl ImageInfo {
    pub fn new(width: u32, height: u32) -> Self {
        ImageInfo {
            width,
            height,
            color_type: ColorType::Unknown,
            alpha_type: AlphaType::Unknown,
            color_space: ColorSpace::Default,
        }
    }

    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
    pub fn color_type(&self) -> ColorType { self.color_type }
    pub fn alpha_type(&self) -> AlphaType { self.alpha_type }
    pub fn color_space(&self) -> ColorSpace { self.color_space }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorType {
    Unknown,
    RGBA_8888,
    // add more as needed
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlphaType {
    Unknown,
    Opaque,
    Premul,
    Unpremul,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorSpace {
    Default,
    SRGB,
}

pub struct Brush {
    // placeholder
}

impl Brush {
    pub fn new() -> Self { Brush {} }
    pub fn set_shader_effect(&mut self, _effect: Option<Arc<dyn ShaderEffect>>) {}
    pub fn set_blend_mode(&mut self, _mode: BlendMode) {}
}

pub struct Paint {
    // placeholder
}

impl Paint {
    pub fn new() -> Self { Paint {} }
    pub fn set_color(&mut self, _color: Color4f) {}
}

#[derive(Clone, Copy)]
pub struct SamplingOptions {
    pub filter_mode: FilterMode,
}

impl SamplingOptions {
    pub fn new(filter_mode: FilterMode) -> Self {
        SamplingOptions { filter_mode }
    }
}

impl Default for SamplingOptions {
    fn default() -> Self {
        SamplingOptions {
            filter_mode: FilterMode::Linear,
        }
    }
}

// ---------------------------------------------------------------------------
// ShaderEffect and related drawing types
// ---------------------------------------------------------------------------

pub trait ShaderEffect: Send + Sync + std::fmt::Debug {
    fn as_drawing_shader(&self) -> Option<Arc<dyn ShaderEffect>> { None }
}

pub struct RuntimeEffect {
    pub shader_source: String,
}

impl std::fmt::Debug for RuntimeEffect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeEffect").field("shader_source", &self.shader_source).finish()
    }
}

impl Clone for RuntimeEffect {
    fn clone(&self) -> Self {
        RuntimeEffect {
            shader_source: self.shader_source.clone(),
        }
    }
}

impl RuntimeEffect {
    pub fn make_for_shader(sksl: &str) -> Result<Arc<RuntimeEffect>, String> {
        Ok(Arc::new(RuntimeEffect {
            shader_source: sksl.to_string(),
        }))
    }

    pub fn create_for_shader(sksl: &str) -> Result<Arc<RuntimeEffect>, String> {
        Self::make_for_shader(sksl)
    }

    pub fn make_shader(&self) -> RuntimeShaderBuilder {
        RuntimeShaderBuilder::new(Arc::new(self.clone()))
    }
}

pub struct RuntimeShaderBuilder {
    effect: Arc<RuntimeEffect>,
}

impl Clone for RuntimeShaderBuilder {
    fn clone(&self) -> Self {
        RuntimeShaderBuilder {
            effect: Arc::clone(&self.effect),
        }
    }
}

impl std::fmt::Debug for RuntimeShaderBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RuntimeShaderBuilder").finish()
    }
}

impl RuntimeShaderBuilder {
    pub fn new(effect: Arc<RuntimeEffect>) -> Self {
        RuntimeShaderBuilder { effect }
    }

    pub fn set_uniform<T: std::fmt::Debug>(&mut self, _name: &str, _value: T) {}
    pub fn set_child<T: std::fmt::Debug>(&mut self, _name: &str, _shader: T) {}
    pub fn set_shader_child(&mut self, _name: &str, _shader: &dyn ShaderEffect) {}

    pub fn make_image(&self) -> Option<Arc<Image>> {
        None
    }

    pub fn make_image_with_context(
        &self,
        _gpu_context: Option<&GpuContext>,
        _matrix: &Matrix,
        _image_info: &ImageInfo,
        _invert: bool,
    ) -> Option<Arc<Image>> {
        // TODO: Replace with real OHOS drawing/RuntimeEffect GPU image generation when backend is integrated.
        None
    }

    pub fn make_shader(&self) -> Option<Arc<dyn ShaderEffect>> {
        // TODO: Replace with real OHOS drawing runtime shader effect when backend is integrated.
        Some(Arc::new(RuntimeShaderEffectStub))
    }
}

#[derive(Debug)]
pub struct RuntimeShaderEffectStub;

impl ShaderEffect for RuntimeShaderEffectStub {}


#[derive(Debug)]
pub struct ImageShader {
    // placeholder
}

impl ImageShader {
    pub fn new(
        image: Arc<Image>,
        tile_x: TileMode,
        tile_y: TileMode,
        matrix: Option<&Matrix>,
    ) -> Option<Arc<ImageShader>> {
        Self::new_with_options(image, tile_x, tile_y, matrix, None)
    }

    pub fn new_with_options(
        _image: Arc<Image>,
        _tile_x: TileMode,
        _tile_y: TileMode,
        _matrix: Option<&Matrix>,
        _sampling: Option<SamplingOptions>,
    ) -> Option<Arc<ImageShader>> {
        Some(Arc::new(ImageShader {}))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum TileMode {
    Clamp,
    Repeat,
    Mirror,
    Decal,
    Linear,
}

impl Default for TileMode {
    fn default() -> Self { TileMode::Clamp }
}

impl std::fmt::Debug for TileMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TileMode::Clamp => write!(f, "Clamp"),
            TileMode::Repeat => write!(f, "Repeat"),
            TileMode::Mirror => write!(f, "Mirror"),
            TileMode::Decal => write!(f, "Decal"),
            TileMode::Linear => write!(f, "Linear"),
        }
    }
}

#[derive(Clone, Copy)]
pub enum FilterMode {
    Linear,
    Nearest,
}

impl Default for FilterMode {
    fn default() -> Self { FilterMode::Linear }
}

impl std::fmt::Debug for FilterMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FilterMode::Linear => write!(f, "Linear"),
            FilterMode::Nearest => write!(f, "Nearest"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum BlendMode {
    Clear,
    Src,
    Dst,
    SrcOver,
    DstOver,
    SrcIn,
    DstIn,
    SrcOut,
    DstOut,
    SrcATop,
    DstATop,
    Xor,
    Plus,
    Modulate,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Multiply,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

impl Default for BlendMode {
    fn default() -> Self { BlendMode::SrcOver }
}

impl std::fmt::Debug for BlendMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BlendMode::Clear => write!(f, "Clear"),
            BlendMode::Src => write!(f, "Src"),
            BlendMode::Dst => write!(f, "Dst"),
            BlendMode::SrcOver => write!(f, "SrcOver"),
            BlendMode::DstOver => write!(f, "DstOver"),
            BlendMode::SrcIn => write!(f, "SrcIn"),
            BlendMode::DstIn => write!(f, "DstIn"),
            BlendMode::SrcOut => write!(f, "SrcOut"),
            BlendMode::DstOut => write!(f, "DstOut"),
            BlendMode::SrcATop => write!(f, "SrcATop"),
            BlendMode::DstATop => write!(f, "DstATop"),
            BlendMode::Xor => write!(f, "Xor"),
            BlendMode::Plus => write!(f, "Plus"),
            BlendMode::Modulate => write!(f, "Modulate"),
            BlendMode::Screen => write!(f, "Screen"),
            BlendMode::Overlay => write!(f, "Overlay"),
            BlendMode::Darken => write!(f, "Darken"),
            BlendMode::Lighten => write!(f, "Lighten"),
            BlendMode::ColorDodge => write!(f, "ColorDodge"),
            BlendMode::ColorBurn => write!(f, "ColorBurn"),
            BlendMode::HardLight => write!(f, "HardLight"),
            BlendMode::SoftLight => write!(f, "SoftLight"),
            BlendMode::Difference => write!(f, "Difference"),
            BlendMode::Exclusion => write!(f, "Exclusion"),
            BlendMode::Multiply => write!(f, "Multiply"),
            BlendMode::Hue => write!(f, "Hue"),
            BlendMode::Saturation => write!(f, "Saturation"),
            BlendMode::Color => write!(f, "Color"),
            BlendMode::Luminosity => write!(f, "Luminosity"),
        }
    }
}

// ---------------------------------------------------------------------------
// ShaderEffect impls for existing types
// ---------------------------------------------------------------------------

impl ShaderEffect for ImageShader {
    fn as_drawing_shader(&self) -> Option<Arc<dyn ShaderEffect>> {
        None
    }
}

impl ShaderEffect for RuntimeShaderBuilder {
    fn as_drawing_shader(&self) -> Option<Arc<dyn ShaderEffect>> {
        None
    }
}

// ---------------------------------------------------------------------------
// Rect intersect helper
// ---------------------------------------------------------------------------

impl Rect {
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let l = self.left.max(other.left);
        let t = self.top.max(other.top);
        let r = self.right.min(other.right);
        let b = self.bottom.min(other.bottom);
        if l < r && t < b {
            Some(Rect { left: l, top: t, right: r, bottom: b })
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// PixelMap placeholder
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct PixelMap {
    width: u32,
    height: u32,
}

impl PixelMap {
    pub fn new(width: u32, height: u32) -> Self {
        PixelMap { width, height }
    }
    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
}

// ---------------------------------------------------------------------------
// GradientStop
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct GradientStop {
    pub color: Color4f,
    pub offset: f32,
}

impl GradientStop {
    pub fn new(color: Color4f, offset: f32) -> Self {
        GradientStop { color, offset }
    }
}


// ---------------------------------------------------------------------------
// ColorFilter marker trait (C++ shared_ptr<ColorFilter> equivalent)
// ---------------------------------------------------------------------------

pub trait ColorFilter: Send + Sync + std::fmt::Debug {}


pub struct Surface {
    // placeholder
}

impl Surface {
    pub fn get_canvas(&self) -> Option<Canvas> {
        None
    }

    pub fn make_surface(&self, w: u32, h: u32) -> Option<Self> {
        // stub: no real implementation
        None
    }

    pub fn make_surface_static(w: u32, h: u32) -> Option<Self> {
        // stub: no real implementation
        None
    }

    pub fn get_image_snapshot(&self) -> Option<Arc<Image>> {
        None
    }
}
