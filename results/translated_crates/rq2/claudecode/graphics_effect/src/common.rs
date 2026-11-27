// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0

use std::fmt;

/// 2D vector type used throughout the graphics effect engine.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector2f {
    pub x: f32,
    pub y: f32,
}

impl Vector2f {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// 3D vector type.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3f {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// 4D vector type, also used as Color4f (RGBA).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vector4f {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// Color represented as 4 floats (RGBA), aliased to Vector4f.
pub type Color4f = Vector4f;

impl Color4f {
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 0.0);
    pub const TRANSPARENT: Self = Self::new(0.0, 0.0, 0.0, 0.0);
}

/// 2D point, distinct from Vector2f in semantics.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn set(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }
}

/// Axis-aligned rectangle specified by left, top, right, bottom.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Rect {
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }

    pub fn is_empty(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    pub const fn from_xywh(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        }
    }
}

/// Alias: RectF is the same as Rect in this context.
pub type RectF = Rect;

/// 3x3 affine transformation matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix {
    /// Row-major: m[0..2] = scaleX, skewX, transX
    ///             m[3..5] = skewY, scaleY, transY
    ///             m[6..8] = persp0, persp1, persp2
    pub m: [f32; 9],
}

impl Default for Matrix {
    fn default() -> Self {
        Self::identity()
    }
}

impl Matrix {
    pub fn identity() -> Self {
        Self {
            m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn scale(sx: f32, sy: f32) -> Self {
        Self {
            m: [sx, 0.0, 0.0, 0.0, sy, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn translate(dx: f32, dy: f32) -> Self {
        Self {
            m: [1.0, 0.0, dx, 0.0, 1.0, dy, 0.0, 0.0, 1.0],
        }
    }

    pub fn scale_at(sx: f32, sy: f32, px: f32, py: f32) -> Self {
        let mut m = Self::translate(px, py);
        m = m.pre_concat(&Self::scale(sx, sy));
        m = m.pre_concat(&Self::translate(-px, -py));
        m
    }

    pub fn pre_concat(&self, other: &Matrix) -> Self {
        let a = self.m;
        let b = other.m;
        Self {
            m: [
                a[0] * b[0] + a[1] * b[3] + a[2] * b[6],
                a[0] * b[1] + a[1] * b[4] + a[2] * b[7],
                a[0] * b[2] + a[1] * b[5] + a[2] * b[8],
                a[3] * b[0] + a[4] * b[3] + a[5] * b[6],
                a[3] * b[1] + a[4] * b[4] + a[5] * b[7],
                a[3] * b[2] + a[4] * b[5] + a[5] * b[8],
                a[6] * b[0] + a[7] * b[3] + a[8] * b[6],
                a[6] * b[1] + a[7] * b[4] + a[8] * b[7],
                a[6] * b[2] + a[7] * b[5] + a[8] * b[8],
            ],
        }
    }

    pub fn post_concat(&self, other: &Matrix) -> Self {
        other.pre_concat(self)
    }

    pub fn map_xy(&self, x: f32, y: f32) -> (f32, f32) {
        let nx = self.m[0] * x + self.m[1] * y + self.m[2];
        let ny = self.m[3] * x + self.m[4] * y + self.m[5];
        (nx, ny)
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{:?}, {:?}, {:?}; {:?}, {:?}, {:?}; {:?}, {:?}, {:?}]",
            self.m[0],
            self.m[1],
            self.m[2],
            self.m[3],
            self.m[4],
            self.m[5],
            self.m[6],
            self.m[7],
            self.m[8]
        )
    }
}

/// Sampling options for image drawing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FilterMode {
    #[default]
    Nearest,
    Linear,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MipmapMode {
    #[default]
    None,
    Nearest,
    Linear,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SamplingOptions {
    pub filter: FilterMode,
    pub mipmap: MipmapMode,
    pub cubic: bool,
}

impl SamplingOptions {
    pub const fn new(filter: FilterMode) -> Self {
        Self {
            filter,
            mipmap: MipmapMode::None,
            cubic: false,
        }
    }
}

/// Drawing paint type - determines how effects are applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawingPaintType {
    None,
    Brush,
    Pen,
    Paint,
    BrushPen,
}

impl Default for DrawingPaintType {
    fn default() -> Self {
        Self::Brush
    }
}

pub const POINT_NUM: usize = 12;
pub const COLOR_GRADIENT_ARRAY_SIZE: usize = 12;
pub const BEZIER_WARP_POINT_NUM: usize = 12;
pub const INDEX_RANGE_NUM: usize = 2;

// ============================================================
// Drawing backend traits - abstraction over the drawing library
// ============================================================

/// Trait for shader effects (Skia ShaderEffect equivalent).
pub trait ShaderEffect: Send + Sync {
    fn as_any(&self) -> &dyn std::any::Any;
}

/// Trait for runtime shader effects.
pub trait RuntimeEffect: Send + Sync {
    fn make_shader(
        &self,
        uniforms: &[f32],
        local_matrix: Option<&Matrix>,
    ) -> Option<Box<dyn ShaderEffect>>;
}

/// Trait for building runtime shaders with children.
pub trait RuntimeShaderBuilder: Send + Sync {
    fn set_uniform(&mut self, name: &str, value: &[f32]);
    fn set_child(&mut self, name: &str, shader: Option<Box<dyn ShaderEffect>>);
    fn make_shader(&self, local_matrix: Option<&Matrix>) -> Option<Box<dyn ShaderEffect>>;
}

/// Trait for color filters.
pub trait ColorFilter: Send + Sync {}

/// Trait for image objects.
pub trait Image: Send + Sync {
    fn width(&self) -> i32;
    fn height(&self) -> i32;
    fn as_any(&self) -> &dyn std::any::Any;
}

/// Trait for canvas operations.
pub trait Canvas: Send + Sync {
    fn save(&mut self);
    fn restore(&mut self);
    fn clip_rect(&mut self, rect: &Rect);
    fn draw_image_rect(
        &mut self,
        image: &dyn Image,
        src: &Rect,
        dst: &Rect,
        sampling: &SamplingOptions,
    );
    fn draw_rect(&mut self, rect: &Rect);
    fn attach_brush(&mut self, brush: &Brush);
    fn attach_pen(&mut self, pen: &Pen);
    fn detach_brush(&mut self);
    fn detach_pen(&mut self);
    fn get_width(&self) -> i32;
    fn get_height(&self) -> i32;
    fn get_total_matrix(&self) -> Matrix;
}

/// Brush for filling.
#[derive(Default)]
pub struct Brush {
    pub color: Color4f,
    pub alpha: f32,
    pub shader_effect: Option<Box<dyn ShaderEffect>>,
    pub color_filter: Option<Box<dyn ColorFilter>>,
    pub blend_mode: u32,
}

impl Clone for Brush {
    fn clone(&self) -> Self {
        Self {
            color: self.color,
            alpha: self.alpha,
            shader_effect: None, // Cannot clone trait objects
            color_filter: None,
            blend_mode: self.blend_mode,
        }
    }
}

impl Brush {
    pub fn new() -> Self {
        Self {
            color: Color4f::BLACK,
            alpha: 1.0,
            shader_effect: None,
            color_filter: None,
            blend_mode: 0,
        }
    }

    pub fn set_shader_effect(&mut self, shader: Box<dyn ShaderEffect>) {
        self.shader_effect = Some(shader);
    }

    pub fn set_color_filter(&mut self, filter: Box<dyn ColorFilter>) {
        self.color_filter = Some(filter);
    }

    pub fn set_alpha(&mut self, alpha: f32) {
        self.alpha = alpha;
    }
}

/// Pen for stroking.
#[derive(Default)]
pub struct Pen {
    pub color: Color4f,
    pub alpha: f32,
    pub width: f32,
    pub shader_effect: Option<Box<dyn ShaderEffect>>,
}

impl Clone for Pen {
    fn clone(&self) -> Self {
        Self {
            color: self.color,
            alpha: self.alpha,
            width: self.width,
            shader_effect: None,
        }
    }
}

impl Pen {
    pub fn new() -> Self {
        Self {
            color: Color4f::BLACK,
            alpha: 1.0,
            width: 1.0,
            shader_effect: None,
        }
    }

    pub fn set_shader_effect(&mut self, shader: Box<dyn ShaderEffect>) {
        self.shader_effect = Some(shader);
    }

    pub fn set_alpha(&mut self, alpha: f32) {
        self.alpha = alpha;
    }
}

/// Image backed by in-memory pixel data.
pub struct BitmapImage {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
    pub color_type: ColorType,
    pub alpha_type: AlphaType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorType {
    RGBA8888,
    BGRA8888,
    Gray8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaType {
    Opaque,
    Premul,
    Unpremul,
}

impl Image for BitmapImage {
    fn width(&self) -> i32 {
        self.width
    }
    fn height(&self) -> i32 {
        self.height
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// HPS (Hardware Platform Service) effect parameter - abstract base for GPU-backed effects.
pub trait HpsEffectParameter: Send + Sync {
    fn as_any(&self) -> &dyn std::any::Any;
}

/// Trait for objects that provide format/type identification.
pub trait Marshalling: Send + Sync {
    fn marshalling_type(&self) -> u32;
}
