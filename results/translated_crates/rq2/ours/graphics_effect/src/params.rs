pub use crate::*;

// Defines all parameter structs, the ParamValue tagged union, and type aliases used across the graphics effect engine.
// Basic graphics types are re-exported from crate::drawing.

use std::sync::Arc;
use std::fmt;
use crate::shader_mask::GEShaderMask;

// Re-export graphics types from drawing to avoid duplication.
pub use crate::drawing::{Matrix, Point, Vector2f, Vector3f, Vector4f, Color4f, Color, Rect};

// -----------------------------------------------------------------------------
// ParamValue tagged union for set_param dispatch
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub enum ParamValue {
    Int(i32),
    Float(f32),
    Bool(bool),
    Uint(u32),
    Pair(f32, f32),
    Vector3f(Vector3f),
    Vector4f(Vector4f),
    Color4f(Color4f),
    VectorPair(Vec<(f32, f32)>),
    ArrayPoint([Point; 12]),
    Image(Arc<crate::drawing::Image>),
    ShaderMask(Arc<dyn crate::shader_mask::GEShaderMask>),
    Matrix(Matrix),
    PixelMap(Arc<crate::drawing::PixelMap>),
    String(String),
    Int64(i64),
    Double(f64),
    FloatVec(Vec<f32>),
    Vector2fVec(Vec<Vector2f>),
    ColorFilter(Arc<dyn crate::drawing::ColorFilter>),
    RectF(crate::Rect),
}

impl fmt::Debug for ParamValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParamValue::Int(v) => f.debug_tuple("Int").field(v).finish(),
            ParamValue::Float(v) => f.debug_tuple("Float").field(v).finish(),
            ParamValue::Bool(v) => f.debug_tuple("Bool").field(v).finish(),
            ParamValue::Uint(v) => f.debug_tuple("Uint").field(v).finish(),
            ParamValue::Pair(x, y) => f.debug_tuple("Pair").field(x).field(y).finish(),
            ParamValue::Vector3f(v) => f.debug_tuple("Vector3f").field(v).finish(),
            ParamValue::Vector4f(v) => f.debug_tuple("Vector4f").field(v).finish(),
            ParamValue::Color4f(v) => f.debug_tuple("Color4f").field(v).finish(),
            ParamValue::VectorPair(_) => f.debug_tuple("VectorPair").finish(),
            ParamValue::ArrayPoint(_) => f.debug_tuple("ArrayPoint").finish(),
            ParamValue::Image(_) => f.write_str("Image"),
            ParamValue::ShaderMask(_) => f.write_str("ShaderMask"),
            ParamValue::Matrix(_) => f.write_str("Matrix"),
            ParamValue::PixelMap(_) => f.write_str("PixelMap"),
            ParamValue::String(s) => f.debug_tuple("String").field(s).finish(),
            ParamValue::Int64(v) => f.debug_tuple("Int64").field(v).finish(),
            ParamValue::Double(v) => f.debug_tuple("Double").field(v).finish(),
            ParamValue::FloatVec(v) => f.debug_tuple("FloatVec").field(v).finish(),
            ParamValue::Vector2fVec(v) => f.debug_tuple("Vector2fVec").field(v).finish(),
            ParamValue::ColorFilter(_) => f.write_str("ColorFilter"),
            ParamValue::RectF(v) => f.debug_tuple("RectF").field(v).finish(),
        }
    }
}

// -----------------------------------------------------------------------------
// Parameter structs (camelCase field names, matching C++ headers)
// -----------------------------------------------------------------------------

// unit_id: unit.rust.params.canvas_info
// description: 定义画布几何变换信息。包含尺寸、平移和矩阵，作为所有滤镜和着色器的公共上下文传递。
// requirements_refs: requirements://graphics_effect/files/include_ge_shader_filter_params_h
// BEGIN GENERATED BODY unit.rust.params.canvas_info
#[derive(Debug, Clone, Copy)]
pub struct CanvasInfo {
    pub geoWidth: f32,
    pub geoHeight: f32,
    pub tranX: f32,
    pub tranY: f32,
    pub mat: Matrix,
}

impl Default for CanvasInfo {
    fn default() -> Self {
        CanvasInfo {
            geoWidth: 0.0,
            geoHeight: 0.0,
            tranX: 0.0,
            tranY: 0.0,
            mat: Matrix::identity(),
        }
    }
}
// END GENERATED BODY unit.rust.params.canvas_info

// unit_id: unit.rust.params.ge_ai_bar_shader_filter_params
// description: 定义 AI Bar 着色器滤镜的参数集。包含低阈值、高阈值、阈值、透明度和饱和度。
// requirements_refs: requirements://graphics_effect/files/include_ge_shader_filter_params_h
// BEGIN GENERATED BODY unit.rust.params.ge_ai_bar_shader_filter_params
#[derive(Debug, Clone)]
pub struct GEAIBarShaderFilterParams {
    pub aiBarLow: f32,
    pub aiBarHigh: f32,
    pub aiBarThreshold: f32,
    pub aiBarOpacity: f32,
    pub aiBarSaturation: f32,
}

impl Default for GEAIBarShaderFilterParams {
    fn default() -> Self {
        GEAIBarShaderFilterParams {
            aiBarLow: 0.0,
            aiBarHigh: 0.0,
            aiBarThreshold: 0.0,
            aiBarOpacity: 0.0,
            aiBarSaturation: 0.0,
        }
    }
}
// END GENERATED BODY unit.rust.params.ge_ai_bar_shader_filter_params

#[derive(Debug, Clone)]
pub struct GEWaterRippleFilterParams {
    pub progress: f32,
    pub waveCount: u32,
    pub rippleCenterX: f32,
    pub rippleCenterY: f32,
    pub rippleMode: u32,
}

impl Default for GEWaterRippleFilterParams {
    fn default() -> Self {
        GEWaterRippleFilterParams {
            progress: 0.0,
            waveCount: 2,
            rippleCenterX: 0.5,
            rippleCenterY: 0.7,
            rippleMode: 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GESoundWaveFilterParams {
    pub colorA: Color4f,
    pub colorB: Color4f,
    pub colorC: Color4f,
    pub colorProgress: f32,
    pub soundIntensity: f32,
    pub shockWaveAlphaA: f32,
    pub shockWaveAlphaB: f32,
    pub shockWaveProgressA: f32,
    pub shockWaveProgressB: f32,
    pub shockWaveTotalAlpha: f32,
}

impl Default for GESoundWaveFilterParams {
    fn default() -> Self {
        GESoundWaveFilterParams {
            colorA: Color4f { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
            colorB: Color4f { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
            colorC: Color4f { r: 1.0, g: 1.0, b: 1.0, a: 1.0 },
            colorProgress: 0.0,
            soundIntensity: 0.0,
            shockWaveAlphaA: 1.0,
            shockWaveAlphaB: 1.0,
            shockWaveProgressA: 0.0,
            shockWaveProgressB: 0.0,
            shockWaveTotalAlpha: 1.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEGreyShaderFilterParams {
    pub greyCoef1: f32,
    pub greyCoef2: f32,
}

impl Default for GEGreyShaderFilterParams {
    fn default() -> Self {
        GEGreyShaderFilterParams {
            greyCoef1: 0.0,
            greyCoef2: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEKawaseBlurShaderFilterParams {
    pub radius: i32,
}

impl Default for GEKawaseBlurShaderFilterParams {
    fn default() -> Self {
        GEKawaseBlurShaderFilterParams { radius: 0 }
    }
}

#[derive(Debug, Clone)]
pub struct GEMESABlurShaderFilterParams {
    pub radius: i32,
    pub greyCoef1: f32,
    pub greyCoef2: f32,
    pub offsetX: f32,
    pub offsetY: f32,
    pub offsetZ: f32,
    pub offsetW: f32,
    pub tileMode: i32,
    pub width: f32,
    pub height: f32,
}

impl Default for GEMESABlurShaderFilterParams {
    fn default() -> Self {
        GEMESABlurShaderFilterParams {
            radius: 0,
            greyCoef1: 0.0,
            greyCoef2: 0.0,
            offsetX: 0.0,
            offsetY: 0.0,
            offsetZ: 0.0,
            offsetW: 0.0,
            tileMode: 0,
            width: 0.0,
            height: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GELinearGradientBlurShaderFilterParams {
    pub blurRadius: f32,
    pub fractionStops: Vec<(f32, f32)>,
    pub direction: i32,
    pub geoWidth: f32,
    pub geoHeight: f32,
    pub mat: Matrix,
    pub tranX: f32,
    pub tranY: f32,
    pub isOffscreenCanvas: bool,
    pub isRadiusGradient: bool,
}

impl Default for GELinearGradientBlurShaderFilterParams {
    fn default() -> Self {
        GELinearGradientBlurShaderFilterParams {
            blurRadius: 0.0,
            fractionStops: Vec::new(),
            direction: 0,
            geoWidth: 0.0,
            geoHeight: 0.0,
            mat: Matrix::identity(),
            tranX: 0.0,
            tranY: 0.0,
            isOffscreenCanvas: false,
            isRadiusGradient: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEMagnifierShaderFilterParams {
    pub factor: f32,
    pub width: f32,
    pub height: f32,
    pub cornerRadius: f32,
    pub borderWidth: f32,
    pub shadowOffsetX: f32,
    pub shadowOffsetY: f32,
    pub shadowSize: f32,
    pub shadowStrength: f32,
    pub gradientMaskColor1: u32,
    pub gradientMaskColor2: u32,
    pub outerContourColor1: u32,
    pub outerContourColor2: u32,
    pub rotateDegree: i32,
}

impl Default for GEMagnifierShaderFilterParams {
    fn default() -> Self {
        GEMagnifierShaderFilterParams {
            factor: 0.0,
            width: 0.0,
            height: 0.0,
            cornerRadius: 0.0,
            borderWidth: 0.0,
            shadowOffsetX: 0.0,
            shadowOffsetY: 0.0,
            shadowSize: 0.0,
            shadowStrength: 0.0,
            gradientMaskColor1: 0,
            gradientMaskColor2: 0,
            outerContourColor1: 0,
            outerContourColor2: 0,
            rotateDegree: 0,
        }
    }
}

#[derive(Clone)]
pub struct GEColorGradientShaderFilterParams {
    pub colors: Vec<f32>,
    pub positions: Vec<f32>,
    pub strengths: Vec<f32>,
    pub mask: Option<Arc<dyn crate::shader_mask::GEShaderMask>>,
}

impl Default for GEColorGradientShaderFilterParams {
    fn default() -> Self {
        GEColorGradientShaderFilterParams {
            colors: Vec::new(),
            positions: Vec::new(),
            strengths: Vec::new(),
            mask: None,
        }
    }
}

impl fmt::Debug for GEColorGradientShaderFilterParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GEColorGradientShaderFilterParams")
            .finish()
    }
}

#[derive(Clone)]
pub struct GEDisplacementDistortFilterParams {
    pub factor_: (f32, f32),
    pub mask_: Option<std::sync::Arc<dyn crate::shader_mask::GEShaderMask>>,
}

impl std::fmt::Debug for GEDisplacementDistortFilterParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GEDisplacementDistortFilterParams")
            .field("factor_", &self.factor_)
            .finish()
    }
}

impl Default for GEDisplacementDistortFilterParams {
    fn default() -> Self {
        GEDisplacementDistortFilterParams {
            factor_: (1.0, 1.0),
            mask_: None,
        }
    }
}

#[derive(Clone)]
pub struct GEEdgeLightShaderFilterParams {
    pub alpha: f32,
    pub bloom: bool,
    pub color: Vector4f,
    pub mask: Option<std::sync::Arc<dyn crate::shader_mask::GEShaderMask>>,
    pub useRawColor: bool,
}

impl std::fmt::Debug for GEEdgeLightShaderFilterParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GEEdgeLightShaderFilterParams")
            .field("alpha", &self.alpha)
            .field("bloom", &self.bloom)
            .field("color", &self.color)
            .field("useRawColor", &self.useRawColor)
            .finish()
    }
}

impl Default for GEEdgeLightShaderFilterParams {
    fn default() -> Self {
        GEEdgeLightShaderFilterParams {
            alpha: 1.0,
            bloom: true,
            color: Vector4f::default(),
            mask: None,
            useRawColor: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEBezierWarpShaderFilterParams {
    pub destinationPatch: [Point; 12],
}

impl Default for GEBezierWarpShaderFilterParams {
    fn default() -> Self {
        GEBezierWarpShaderFilterParams {
            destinationPatch: [Point::default(); 12],
        }
    }
}

#[derive(Clone)]
pub struct GEDispersionShaderFilterParams {
    pub mask: Option<Arc<dyn crate::shader_mask::GEShaderMask>>,
    pub opacity: f32,
    pub redOffset: (f32, f32),
    pub greenOffset: (f32, f32),
    pub blueOffset: (f32, f32),
}

impl Default for GEDispersionShaderFilterParams {
    fn default() -> Self {
        GEDispersionShaderFilterParams {
            mask: None,
            opacity: 0.0,
            redOffset: (0.0, 0.0),
            greenOffset: (0.0, 0.0),
            blueOffset: (0.0, 0.0),
        }
    }
}

impl fmt::Debug for GEDispersionShaderFilterParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GEDispersionShaderFilterParams")
            .field("opacity", &self.opacity)
            .finish()
    }
}

#[derive(Clone)]
pub struct GEDirectionLightShaderFilterParams {
    pub mask: Option<Arc<dyn crate::shader_mask::GEShaderMask>>,
    pub maskFactor: f32,
    pub lightDirection: Vector3f,
    pub lightColor: Vector4f,
    pub lightIntensity: f32,
}

impl Default for GEDirectionLightShaderFilterParams {
    fn default() -> Self {
        GEDirectionLightShaderFilterParams {
            mask: None,
            maskFactor: 1.0,
            lightDirection: Vector3f { x: 0.0, y: 0.0, z: 1.0 },
            lightColor: Vector4f { x: 2.0, y: 2.0, z: 2.0, w: 1.0 },
            lightIntensity: 0.5,
        }
    }
}

impl fmt::Debug for GEDirectionLightShaderFilterParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GEDirectionLightShaderFilterParams")
            .field("mask", &if self.mask.is_some() { "Some(...)" } else { "None" })
            .field("maskFactor", &self.maskFactor)
            .field("lightDirection", &self.lightDirection)
            .field("lightColor", &self.lightColor)
            .field("lightIntensity", &self.lightIntensity)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct GEContentLightFilterParams {
    pub intensity: f32,
    pub position: Vector3f,
    pub rotationAngle: Vector3f,
    pub color: Vector4f,
}

impl Default for GEContentLightFilterParams {
    fn default() -> Self {
        GEContentLightFilterParams {
            intensity: 0.0,
            position: Vector3f::default(),
            rotationAngle: Vector3f::default(),
            color: Vector4f::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEContentDiagonalFlowLightShaderParams {
    pub line1Start_: f32,
    pub line1Length_: f32,
    pub line2Start_: f32,
    pub line2Length_: f32,
    pub thickness_: f32,
    pub radius_: f32,
    pub weight1: f32,
    pub weight2: f32,
    pub line1Color_: Vector4f,
    pub line2Color_: Vector4f,
    pub contour_: Vec<(f32, f32)>,
}

impl Default for GEContentDiagonalFlowLightShaderParams {
    fn default() -> Self {
        GEContentDiagonalFlowLightShaderParams {
            line1Start_: 0.0,
            line1Length_: 0.0,
            line2Start_: 0.0,
            line2Length_: 0.0,
            thickness_: 0.0,
            radius_: 25.0,
            weight1: 1.0,
            weight2: 2.0,
            line1Color_: Vector4f::default(),
            line2Color_: Vector4f::default(),
            contour_: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEWavyRippleLightShaderParams {
    pub radius_: f32,
    pub thickness_: f32,
    pub center_: (f32, f32),
}

impl Default for GEWavyRippleLightShaderParams {
    fn default() -> Self {
        GEWavyRippleLightShaderParams {
            radius_: 0.0,
            thickness_: 0.2,
            center_: (0.0, 0.0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEAuroraNoiseShaderParams {
    pub noise_: f32,
}

impl Default for GEAuroraNoiseShaderParams {
    fn default() -> Self {
        GEAuroraNoiseShaderParams { noise_: 0.0 }
    }
}

#[derive(Debug, Clone)]
pub struct GEParticleCircularHaloShaderParams {
    pub center_: (f32, f32),
    pub radius_: f32,
    pub noise_: f32,
}

impl Default for GEParticleCircularHaloShaderParams {
    fn default() -> Self {
        GEParticleCircularHaloShaderParams {
            center_: (0.0, 0.0),
            radius_: 0.0,
            noise_: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct GEXColorGradientEffectParams {
    pub colors_: [Vector4f; 12],
    pub positions_: [Point; 12],
    pub strengths_: [f32; 12],
    pub colorNum_: f32,
    pub mask: Option<Arc<dyn crate::shader_mask::GEShaderMask>>,
}

impl Default for GEXColorGradientEffectParams {
    fn default() -> Self {
        GEXColorGradientEffectParams {
            colors_: [Vector4f::default(); 12],
            positions_: [Point::default(); 12],
            strengths_: [0.0; 12],
            colorNum_: 0.0,
            mask: None,
        }
    }
}

impl fmt::Debug for GEXColorGradientEffectParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GEXColorGradientEffectParams")
            .field("colorNum_", &self.colorNum_)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct GEXLightCaveShaderParams {
    pub colorA: Vector4f,
    pub colorB: Vector4f,
    pub colorC: Vector4f,
    pub position: (f32, f32),
    pub radiusXY: (f32, f32),
    pub progress: f32,
}

impl Default for GEXLightCaveShaderParams {
    fn default() -> Self {
        GEXLightCaveShaderParams {
            colorA: Vector4f::default(),
            colorB: Vector4f::default(),
            colorC: Vector4f::default(),
            position: (0.0, 0.0),
            radiusXY: (0.0, 0.0),
            progress: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEBorderLightShaderParams {
    pub position: Vector3f,
    pub color: Vector4f,
    pub intensity: f32,
    pub width: f32,
    pub rotationAngle: Vector3f,
    pub cornerRadius: f32,
}

impl Default for GEBorderLightShaderParams {
    fn default() -> Self {
        GEBorderLightShaderParams {
            position: Vector3f::default(),
            color: Vector4f::default(),
            intensity: 0.0,
            width: 0.0,
            rotationAngle: Vector3f::default(),
            cornerRadius: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct GERadialGradientShaderMaskParams {
    pub center_: (f32, f32),
    pub radiusX_: f32,
    pub radiusY_: f32,
    pub colors_: Vec<f32>,
    pub positions_: Vec<f32>,
}

impl Default for GERadialGradientShaderMaskParams {
    fn default() -> Self {
        GERadialGradientShaderMaskParams {
            center_: (0.0, 0.0),
            radiusX_: 0.0,
            radiusY_: 0.0,
            colors_: Vec::new(),
            positions_: Vec::new(),
        }
    }
}

impl fmt::Debug for GERadialGradientShaderMaskParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GERadialGradientShaderMaskParams")
            .field("center_", &self.center_)
            .field("radiusX_", &self.radiusX_)
            .field("radiusY_", &self.radiusY_)
            .finish()
    }
}

#[derive(Clone)]
pub struct GERippleShaderMaskParams {
    pub center_: (f32, f32),
    pub radius_: f32,
    pub width_: f32,
    pub widthCenterOffset_: f32,
}

impl Default for GERippleShaderMaskParams {
    fn default() -> Self {
        GERippleShaderMaskParams {
            center_: (0.0, 0.0),
            radius_: 0.0,
            width_: 0.0,
            widthCenterOffset_: 0.0,
        }
    }
}

impl fmt::Debug for GERippleShaderMaskParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GERippleShaderMaskParams")
            .field("center_", &self.center_)
            .field("radius_", &self.radius_)
            .field("width_", &self.width_)
            .field("widthCenterOffset_", &self.widthCenterOffset_)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct GEDoubleRippleShaderMaskParams {
    pub center1_: (f32, f32),
    pub center2_: (f32, f32),
    pub radius_: f32,
    pub width_: f32,
    pub turbulence_: f32,
    pub haloThickness_: f32,
}

impl Default for GEDoubleRippleShaderMaskParams {
    fn default() -> Self {
        GEDoubleRippleShaderMaskParams {
            center1_: (0.0, 0.0),
            center2_: (0.0, 0.0),
            radius_: 0.0,
            width_: 0.0,
            turbulence_: 0.0,
            haloThickness_: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct GEPixelMapMaskParams {
    pub image: Option<Arc<crate::drawing::Image>>,
    pub src: Rect,
    pub dst: Rect,
    pub fillColor: Vector4f,
}

impl Default for GEPixelMapMaskParams {
    fn default() -> Self {
        GEPixelMapMaskParams {
            image: None,
            src: Rect::default(),
            dst: Rect::default(),
            fillColor: Vector4f::default(),
        }
    }
}

impl fmt::Debug for GEPixelMapMaskParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GEPixelMapMaskParams")
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct GELinearGradientShaderMaskParams {
    pub fractionStops: Vec<(f32, f32)>,
    pub startPosition: Point,
    pub endPosition: Point,
}

impl Default for GELinearGradientShaderMaskParams {
    fn default() -> Self {
        GELinearGradientShaderMaskParams {
            fractionStops: Vec::new(),
            startPosition: Point::default(),
            endPosition: Point::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GEWaveGradientShaderMaskParams {
    pub center_: (f32, f32),
    pub width_: f32,
    pub propagationRadius_: f32,
    pub blurRadius_: f32,
    pub turbulenceStrength_: f32,
}

impl Default for GEWaveGradientShaderMaskParams {
    fn default() -> Self {
        GEWaveGradientShaderMaskParams {
            center_: (0.0, 0.0),
            width_: 0.0,
            propagationRadius_: 0.0,
            blurRadius_: 0.0,
            turbulenceStrength_: 0.0,
        }
    }
}

#[derive(Clone)]
pub struct GEMaskTransitionShaderFilterParams {
    pub mask: Option<Arc<dyn crate::shader_mask::GEShaderMask>>,
    pub factor: f32,
    pub inverse: bool,
}

impl Default for GEMaskTransitionShaderFilterParams {
    fn default() -> Self {
        GEMaskTransitionShaderFilterParams {
            mask: None,
            factor: 1.0,
            inverse: false,
        }
    }
}

impl fmt::Debug for GEMaskTransitionShaderFilterParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GEMaskTransitionShaderFilterParams")
            .field("factor", &self.factor)
            .field("inverse", &self.inverse)
            .finish()
    }
}

#[derive(Clone)]
pub struct GEVariableRadiusBlurShaderFilterParams {
    pub mask: Option<Arc<dyn crate::shader_mask::GEShaderMask>>,
    pub blurRadius: f32,
}

impl Default for GEVariableRadiusBlurShaderFilterParams {
    fn default() -> Self {
        GEVariableRadiusBlurShaderFilterParams {
            mask: None,
            blurRadius: 0.0,
        }
    }
}

impl fmt::Debug for GEVariableRadiusBlurShaderFilterParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GEVariableRadiusBlurShaderFilterParams")
            .field("blurRadius", &self.blurRadius)
            .finish()
    }
}

// -----------------------------------------------------------------------------
// Type aliases for short names used in set_param and visual_effect
// -----------------------------------------------------------------------------

pub type KawaseBlurParams = GEKawaseBlurShaderFilterParams;
pub type MesaBlurParams = GEMESABlurShaderFilterParams;
pub type GreyParams = GEGreyShaderFilterParams;
pub type AiBarParams = GEAIBarShaderFilterParams;
pub type WaterRippleParams = GEWaterRippleFilterParams;
pub type LinearGradientBlurParams = GELinearGradientBlurShaderFilterParams;
pub type MagnifierParams = GEMagnifierShaderFilterParams;
pub type DirectionLightParams = GEDirectionLightShaderFilterParams;
pub type EdgeLightParams = GEEdgeLightShaderFilterParams;
pub type RippleMaskParams = GERippleShaderMaskParams;
pub type DoubleRippleMaskParams = GEDoubleRippleShaderMaskParams;
pub type RadialGradientMaskParams = GERadialGradientShaderMaskParams;
pub type WaveGradientMaskParams = GEWaveGradientShaderMaskParams;
pub type SoundWaveParams = GESoundWaveFilterParams;
pub type DispersionParams = GEDispersionShaderFilterParams;
pub type DisplacementDistortParams = GEDisplacementDistortFilterParams;
pub type PixelMapMaskParams = GEPixelMapMaskParams;
pub type ColorGradientParams = GEColorGradientShaderFilterParams;
pub type ContentLightParams = GEContentLightFilterParams;
pub type ContourDiagonalFlowLightParams = GEContentDiagonalFlowLightShaderParams;
pub type WavyRippleLightParams = GEWavyRippleLightShaderParams;
pub type AuroraNoiseParams = GEAuroraNoiseShaderParams;
pub type ParticleCircularHaloParams = GEParticleCircularHaloShaderParams;
pub type ColorGradientEffectParams = GEXColorGradientEffectParams;
pub type BezierWarpParams = GEBezierWarpShaderFilterParams;
pub type LightCaveParams = GEXLightCaveShaderParams;
pub type BorderLightParams = GEBorderLightShaderParams;
pub type VariableRadiusBlurParams = GEVariableRadiusBlurShaderFilterParams;
pub type MaskTransitionParams = GEMaskTransitionShaderFilterParams;