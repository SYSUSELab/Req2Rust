// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0
//
// All shader filter, mask, and shader parameter structs.
// Mirrors the constants and structs from ge_shader_filter_params.h.

use crate::common::*;
use crate::shader_mask::GEShaderMask;

// ============================================================
// String constants for parameter tags
// ============================================================

// AI Bar filter
pub const GE_FILTER_AI_BAR: &str = "AIBAR";
pub const GE_FILTER_AI_BAR_LOW: &str = "AIBAR_LOW";
pub const GE_FILTER_AI_BAR_HIGH: &str = "AIBAR_HIGH";
pub const GE_FILTER_AI_BAR_THRESHOLD: &str = "AIBAR_THRESHOLD";
pub const GE_FILTER_AI_BAR_OPACITY: &str = "AIBAR_OPACITY";
pub const GE_FILTER_AI_BAR_SATURATION: &str = "AIBAR_SATURATION";

// Water Ripple filter
pub const GE_FILTER_WATER_RIPPLE: &str = "WATER_RIPPLE";
pub const GE_FILTER_WATER_RIPPLE_PROGRESS: &str = "PROGRESS";
pub const GE_FILTER_WATER_RIPPLE_WAVE_NUM: &str = "WAVE_NUM";
pub const GE_FILTER_WATER_RIPPLE_RIPPLE_CENTER_X: &str = "RIPPLE_CENTER_X";
pub const GE_FILTER_WATER_RIPPLE_RIPPLE_CENTER_Y: &str = "RIPPLE_CENTER_Y";
pub const GE_FILTER_WATER_RIPPLE_RIPPLE_MODE: &str = "RIPPLE_MODE";

// Sound Wave shader
pub const GE_FILTER_SOUND_WAVE: &str = "SoundWave";
pub const GE_FILTER_SOUND_WAVE_COLOR_A: &str = "SoundWave_ColorA";
pub const GE_FILTER_SOUND_WAVE_COLOR_B: &str = "SoundWave_ColorB";
pub const GE_FILTER_SOUND_WAVE_COLOR_C: &str = "SoundWave_ColorC";
pub const GE_FILTER_SOUND_WAVE_COLORPROGRESS: &str = "SoundWave_ColorProgress";
pub const GE_FILTER_SOUND_WAVE_SOUNDINTENSITY: &str = "SoundWave_Intersity";
pub const GE_FILTER_SOUND_WAVE_SHOCKWAVEALPHA_A: &str = "SoundWave_AlphaA";
pub const GE_FILTER_SOUND_WAVE_SHOCKWAVEALPHA_B: &str = "SoundWave_AlphaB";
pub const GE_FILTER_SOUND_WAVE_SHOCKWAVEPROGRESS_A: &str = "SoundWave_ProgressA";
pub const GE_FILTER_SOUND_WAVE_SHOCKWAVEPROGRESS_B: &str = "SoundWave_ProgressB";
pub const GE_FILTER_SOUND_WAVE_TOTAL_ALPHA: &str = "SoundWave_TotalAlpha";

// Grey filter
pub const GE_FILTER_GREY: &str = "GREY";
pub const GE_FILTER_GREY_COEF_1: &str = "GREY_COEF_1";
pub const GE_FILTER_GREY_COEF_2: &str = "GREY_COEF_2";

// Kawase Blur filter
pub const GE_FILTER_KAWASE_BLUR: &str = "KAWASE_BLUR";
pub const GE_FILTER_KAWASE_BLUR_RADIUS: &str = "KAWASE_BLUR_RADIUS";

// MESA Blur filter
pub const GE_FILTER_MESA_BLUR: &str = "MESA_BLUR";
pub const GE_FILTER_MESA_BLUR_RADIUS: &str = "MESA_BLUR_RADIUS";
pub const GE_FILTER_MESA_BLUR_GREY_COEF_1: &str = "MESA_BLUR_GREY_COEF_1";
pub const GE_FILTER_MESA_BLUR_GREY_COEF_2: &str = "MESA_BLUR_GREY_COEF_2";
pub const GE_FILTER_MESA_BLUR_STRETCH_OFFSET_X: &str = "OFFSET_X";
pub const GE_FILTER_MESA_BLUR_STRETCH_OFFSET_Y: &str = "OFFSET_Y";
pub const GE_FILTER_MESA_BLUR_STRETCH_OFFSET_Z: &str = "OFFSET_Z";
pub const GE_FILTER_MESA_BLUR_STRETCH_OFFSET_W: &str = "OFFSET_W";
pub const GE_FILTER_MESA_BLUR_STRETCH_TILE_MODE: &str = "TILE_MODE";
pub const GE_FILTER_MESA_BLUR_STRETCH_WIDTH: &str = "WIDTH";
pub const GE_FILTER_MESA_BLUR_STRETCH_HEIGHT: &str = "HEIGHT";

// Linear Gradient Blur
pub const GE_FILTER_LINEAR_GRADIENT_BLUR: &str = "LINEAR_GRADIENT_BLUR";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_DIRECTION: &str = "DIRECTION";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_IS_OFF_SCREEN: &str = "ISOFFSCREEN";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_CANVAS_MAT: &str = "CANVASMAT";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_FRACTION_STOPS: &str = "FRACTIONSTOPS";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_RADIUS: &str = "BLURRADIUS";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_GEO_WIDTH: &str = "GEOWIDTH";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_GEO_HEIGHT: &str = "GEOHEIGHT";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_TRAN_X: &str = "TRANX";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_TRAN_Y: &str = "TRANY";
pub const GE_FILTER_LINEAR_GRADIENT_BLUR_IS_RADIUS_GRADIENT: &str = "ISRADIUSGRADIENT";

// Magnifier
pub const GE_FILTER_MAGNIFIER: &str = "MAGNIFIER";
pub const GE_FILTER_MAGNIFIER_FACTOR: &str = "FACTOR";
pub const GE_FILTER_MAGNIFIER_WIDTH: &str = "WIDTH";
pub const GE_FILTER_MAGNIFIER_HEIGHT: &str = "HEIGHT";
pub const GE_FILTER_MAGNIFIER_CORNER_RADIUS: &str = "CORNERRADIUS";
pub const GE_FILTER_MAGNIFIER_BORDER_WIDTH: &str = "BORDERWIDTH";
pub const GE_FILTER_MAGNIFIER_SHADOW_OFFSET_X: &str = "SHADOWOFFSETX";
pub const GE_FILTER_MAGNIFIER_SHADOW_OFFSET_Y: &str = "SHADOWOFFSETY";
pub const GE_FILTER_MAGNIFIER_SHADOW_SIZE: &str = "SHADOWSIZE";
pub const GE_FILTER_MAGNIFIER_SHADOW_STRENGTH: &str = "SHADOWSTRENGTH";
pub const GE_FILTER_MAGNIFIER_GRADIENT_MASK_COLOR_1: &str = "GRADIENTMASKCOLOR1";
pub const GE_FILTER_MAGNIFIER_GRADIENT_MASK_COLOR_2: &str = "GRADIENTMASKCOLOR2";
pub const GE_FILTER_MAGNIFIER_OUTER_CONTOUR_COLOR_1: &str = "OUTERCONTOURCOLOR1";
pub const GE_FILTER_MAGNIFIER_OUTER_CONTOUR_COLOR_2: &str = "OUTERCONTOURCOLOR2";
pub const GE_FILTER_MAGNIFIER_ROTATE_DEGREE: &str = "ROTATEDEGREE";

// Ripple Mask
pub const GE_MASK_RIPPLE: &str = "RippleMask";
pub const GE_MASK_RIPPLE_CENTER: &str = "RippleMask_Center";
pub const GE_MASK_RIPPLE_RADIUS: &str = "RippleMask_Radius";
pub const GE_MASK_RIPPLE_WIDTH: &str = "RippleMask_Width";
pub const GE_MASK_RIPPLE_WIDTH_CENTER_OFFSET: &str = "RippleMask_Offset";

// Double Ripple Mask
pub const GE_MASK_DOUBLE_RIPPLE: &str = "DoubleRippleMask";
pub const GE_MASK_DOUBLE_RIPPLE_CENTER1: &str = "DoubleRippleMask_Center1";
pub const GE_MASK_DOUBLE_RIPPLE_CENTER2: &str = "DoubleRippleMask_Center2";
pub const GE_MASK_DOUBLE_RIPPLE_RADIUS: &str = "DoubleRippleMask_Radius";
pub const GE_MASK_DOUBLE_RIPPLE_WIDTH: &str = "DoubleRippleMask_Width";
pub const GE_MASK_DOUBLE_RIPPLE_TURBULENCE: &str = "DoubleRippleMask_Turbulence";
pub const GE_MASK_DOUBLE_RIPPLE_HALOTHICKNESS: &str = "DoubleRippleMask_HaloThickness";

// Displacement Distort
pub const GE_FILTER_DISPLACEMENT_DISTORT: &str = "DispDistort";
pub const GE_FILTER_DISPLACEMENT_DISTORT_FACTOR: &str = "DispDistort_Factor";
pub const GE_FILTER_DISPLACEMENT_DISTORT_MASK: &str = "DispDistort_Mask";

// Color Gradient
pub const GE_FILTER_COLOR_GRADIENT: &str = "ColorGradient";
pub const GE_FILTER_COLOR_GRADIENT_COLOR: &str = "ColorGradient_Colors";
pub const GE_FILTER_COLOR_GRADIENT_POSITION: &str = "ColorGradient_Positions";
pub const GE_FILTER_COLOR_GRADIENT_STRENGTH: &str = "ColorGradient_Strengths";
pub const GE_FILTER_COLOR_GRADIENT_MASK: &str = "ColorGradient_Mask";

// Edge Light
pub const GE_FILTER_EDGE_LIGHT: &str = "EdgeLight";
pub const GE_FILTER_EDGE_LIGHT_ALPHA: &str = "EdgeLight_Alpha";
pub const GE_FILTER_EDGE_LIGHT_BLOOM: &str = "EdgeLight_Bloom";
pub const GE_FILTER_EDGE_LIGHT_COLOR: &str = "EdgeLight_Color";
pub const GE_FILTER_EDGE_LIGHT_MASK: &str = "EdgeLight_Mask";
pub const GE_FILTER_EDGE_LIGHT_USE_RAW_COLOR: &str = "EdgeLight_UseRawColor";

// Bezier Warp
pub const GE_FILTER_BEZIER_WARP: &str = "BezierWarp";
pub const GE_FILTER_BEZIER_WARP_DESTINATION_PATCH: &str = "BEZIER_WARP_DESTINATION_PATCH";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT0: &str = "BezierWarp_ControlPoint0";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT1: &str = "BezierWarp_ControlPoint1";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT2: &str = "BezierWarp_ControlPoint2";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT3: &str = "BezierWarp_ControlPoint3";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT4: &str = "BezierWarp_ControlPoint4";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT5: &str = "BezierWarp_ControlPoint5";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT6: &str = "BezierWarp_ControlPoint6";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT7: &str = "BezierWarp_ControlPoint7";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT8: &str = "BezierWarp_ControlPoint8";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT9: &str = "BezierWarp_ControlPoint9";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT10: &str = "BezierWarp_ControlPoint10";
pub const GE_FILTER_BEZIER_WARP_CONTROL_POINT11: &str = "BezierWarp_ControlPoint11";

// Pixel Map Mask
pub const GE_MASK_PIXEL_MAP: &str = "PixelMapMask";
pub const GE_MASK_PIXEL_MAP_PIXEL_MAP: &str = "PixelMapMask_Image";
pub const GE_MASK_PIXEL_MAP_SRC: &str = "PixelMapMask_Src";
pub const GE_MASK_PIXEL_MAP_DST: &str = "PixelMapMask_Dst";
pub const GE_MASK_PIXEL_MAP_FILL_COLOR: &str = "PixelMapMask_FillColor";

// Dispersion
pub const GE_FILTER_DISPERSION: &str = "Dispersion";
pub const GE_FILTER_DISPERSION_MASK: &str = "Dispersion_Mask";
pub const GE_FILTER_DISPERSION_OPACITY: &str = "Dispersion_Opacity";
pub const GE_FILTER_DISPERSION_RED_OFFSET: &str = "Dispersion_RedOffset";
pub const GE_FILTER_DISPERSION_GREEN_OFFSET: &str = "Dispersion_GreenOffset";
pub const GE_FILTER_DISPERSION_BLUE_OFFSET: &str = "Dispersion_BlueOffset";

// Direction Light
pub const GE_FILTER_DIRECTION_LIGHT: &str = "DirectionLight";
pub const GE_FILTER_DIRECTION_LIGHT_MASK: &str = "DirectionLight_Mask";
pub const GE_FILTER_DIRECTION_LIGHT_FACTOR: &str = "DirectionLight_Factor";
pub const GE_FILTER_DIRECTION_LIGHT_DIRECTION: &str = "DirectionLight_Direction";
pub const GE_FILTER_DIRECTION_LIGHT_COLOR: &str = "DirectionLight_Color";
pub const GE_FILTER_DIRECTION_LIGHT_INTENSITY: &str = "DirectionLight_Intensity";

// Radial Gradient Mask
pub const GE_MASK_RADIAL_GRADIENT: &str = "RadialGradientMask";
pub const GE_MASK_RADIAL_GRADIENT_CENTER: &str = "RadialGradientMask_Center";
pub const GE_MASK_RADIAL_GRADIENT_RADIUSX: &str = "RadialGradientMask_RadiusX";
pub const GE_MASK_RADIAL_GRADIENT_RADIUSY: &str = "RadialGradientMask_RadiusY";
pub const GE_MASK_RADIAL_GRADIENT_COLORS: &str = "RadialGradientMask_Colors";
pub const GE_MASK_RADIAL_GRADIENT_POSITIONS: &str = "RadialGradientMask_Positions";

// Wave Gradient Mask
pub const GE_MASK_WAVE_GRADIENT: &str = "WaveGradientMask";
pub const GE_MASK_WAVE_GRADIENT_CENTER: &str = "WaveGradientMask_WaveCenter";
pub const GE_MASK_WAVE_GRADIENT_WIDTH: &str = "WaveGradientMask_WaveWidth";
pub const GE_MASK_WAVE_GRADIENT_BLUR_RADIUS: &str = "WaveGradientMask_BlurRadius";
pub const GE_MASK_WAVE_GRADIENT_TURBULENCE_STRENGTH: &str = "WaveGradientMask_TurbulenceStrength";
pub const GE_MASK_WAVE_GRADIENT_PROPAGATION_RADIUS: &str = "WaveGradientMask_PropagationRadius";

// Content Light
pub const GE_FILTER_CONTENT_LIGHT: &str = "ContentLight";
pub const GE_FILTER_CONTENT_LIGHT_POSITION: &str = "ContentLightPosition";
pub const GE_FILTER_CONTENT_LIGHT_COLOR: &str = "ContentLightColor";
pub const GE_FILTER_CONTENT_LIGHT_INTENSITY: &str = "ContentLightIntensity";
pub const GE_FILTER_CONTENT_LIGHT_ROTATION_ANGLE: &str = "ContentLightRotationAngle";

// Contour Diagonal Flow Light
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT: &str = "ContourDiagonalFlowLight";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_CONTOUR: &str = "ContourDiagonalFlowLight_Contour";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE1_START: &str = "ContourDiagonalFlowLight_Line1Start";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE1_LENGTH: &str = "ContourDiagonalFlowLight_Line1Length";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE1_COLOR: &str = "ContourDiagonalFlowLight_Line1Color";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE2_START: &str = "ContourDiagonalFlowLight_Line2Start";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE2_LENGTH: &str = "ContourDiagonalFlowLight_Line2Length";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_LINE2_COLOR: &str = "ContourDiagonalFlowLight_Line2Color";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_THICKNESS: &str = "ContourDiagonalFlowLight_Thickness";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_RADIUS: &str = "ContourDiagonalFlowLight_Radius";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_WEIGHT1: &str = "ContourDiagonalFlowLight_Weight1";
pub const GE_SHADER_CONTOUR_DIAGONAL_FLOW_LIGHT_WEIGHT2: &str = "ContourDiagonalFlowLight_Weight2";

// Wavy Ripple Light
pub const GE_SHADER_WAVY_RIPPLE_LIGHT: &str = "WavyRippleLight";
pub const GE_SHADER_WAVY_RIPPLE_LIGHT_CENTER: &str = "WavyRippleLight_Center";
pub const GE_SHADER_WAVY_RIPPLE_LIGHT_RIADIUS: &str = "WavyRippleLight_Radius";
pub const GE_SHADER_WAVY_RIPPLE_LIGHT_THICKNESS: &str = "WavyRippleLight_Thickness";

// Aurora Noise
pub const GE_SHADER_AURORA_NOISE: &str = "AuroraNoise";
pub const GE_SHADER_AURORA_NOISE_VALUE: &str = "AuroraNoise_Noise";

// Particle Circular Halo
pub const GE_SHADER_PARTICLE_CIRCULAR_HALO: &str = "ParticleCircularHalo";
pub const GE_SHADER_PARTICLE_CIRCULAR_HALO_CENTER: &str = "ParticleCircularHalo_Center";
pub const GE_SHADER_PARTICLE_CIRCULAR_HALO_RADIUS: &str = "ParticleCircularHalo_Radius";
pub const GE_SHADER_PARTICLE_CIRCULAR_HALO_NOISE: &str = "ParticleCircularHalo_Noise";

// Mask Transition
pub const GE_FILTER_MASK_TRANSITION: &str = "MaskTransition";
pub const GE_FILTER_MASK_TRANSITION_MASK: &str = "MaskTransition_Mask";
pub const GE_FILTER_MASK_TRANSITION_FACTOR: &str = "MaskTransition_Factor";
pub const GE_FILTER_MASK_TRANSITION_INVERSE: &str = "MaskTransition_Inverse";

// Variable Radius Blur
pub const GE_FILTER_VARIABLE_RADIUS_BLUR: &str = "VariableRadiusBlur";
pub const GE_FILTER_VARIABLE_RADIUS_BLUR_RADIUS: &str = "VariableRadiusBlur_Radius";
pub const GE_FILTER_VARIABLE_RADIUS_BLUR_MASK: &str = "VariableRadiusBlur_Mask";

// Linear Gradient Mask
pub const GE_MASK_LINEAR_GRADIENT: &str = "MaskLinearGradient";
pub const GE_MASK_LINEAR_GRADIENT_START_POSITION: &str = "MaskLinearGradient_StartPosition";
pub const GE_MASK_LINEAR_GRADIENT_END_POSITION: &str = "MaskLinearGradient_EndPosition";

// GEX Color Gradient Effect
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT: &str = "ColorGradientEffect";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR0: &str = "ColorGradientEffect_Color0";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR1: &str = "ColorGradientEffect_Color1";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR2: &str = "ColorGradientEffect_Color2";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR3: &str = "ColorGradientEffect_Color3";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR4: &str = "ColorGradientEffect_Color4";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR5: &str = "ColorGradientEffect_Color5";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR6: &str = "ColorGradientEffect_Color6";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR7: &str = "ColorGradientEffect_Color7";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR8: &str = "ColorGradientEffect_Color8";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR9: &str = "ColorGradientEffect_Color9";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR10: &str = "ColorGradientEffect_Color10";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR11: &str = "ColorGradientEffect_Color11";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS0: &str = "ColorGradientEffect_Position0";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS1: &str = "ColorGradientEffect_Position1";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS2: &str = "ColorGradientEffect_Position2";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS3: &str = "ColorGradientEffect_Position3";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS4: &str = "ColorGradientEffect_Position4";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS5: &str = "ColorGradientEffect_Position5";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS6: &str = "ColorGradientEffect_Position6";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS7: &str = "ColorGradientEffect_Position7";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS8: &str = "ColorGradientEffect_Position8";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS9: &str = "ColorGradientEffect_Position9";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS10: &str = "ColorGradientEffect_Position10";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_POS11: &str = "ColorGradientEffect_Position11";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH0: &str = "ColorGradientEffect_Strength0";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH1: &str = "ColorGradientEffect_Strength1";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH2: &str = "ColorGradientEffect_Strength2";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH3: &str = "ColorGradientEffect_Strength3";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH4: &str = "ColorGradientEffect_Strength4";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH5: &str = "ColorGradientEffect_Strength5";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH6: &str = "ColorGradientEffect_Strength6";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH7: &str = "ColorGradientEffect_Strength7";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH8: &str = "ColorGradientEffect_Strength8";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH9: &str = "ColorGradientEffect_Strength9";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH10: &str = "ColorGradientEffect_Strength10";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_STRENGTH11: &str = "ColorGradientEffect_Strength11";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_MASK: &str = "ColorGradientEffect_Mask";
pub const GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR_NUMBER: &str = "ColorGradientEffect_ColorNumber";

// Light Cave
pub const GEX_SHADER_LIGHT_CAVE: &str = "LightCave";
pub const GEX_SHADER_LIGHT_CAVE_COLORA: &str = "LightCave_ColorA";
pub const GEX_SHADER_LIGHT_CAVE_COLORB: &str = "LightCave_ColorB";
pub const GEX_SHADER_LIGHT_CAVE_COLORC: &str = "LightCave_ColorC";
pub const GEX_SHADER_LIGHT_CAVE_POSITION: &str = "LightCave_Position";
pub const GEX_SHADER_LIGHT_CAVE_RADIUSXY: &str = "LightCave_RadiusXY";
pub const GEX_SHADER_LIGHT_CAVE_PROGRESS: &str = "LightCave_Progress";

// Border Light
pub const GE_SHADER_BORDER_LIGHT: &str = "BorderLight";
pub const GE_SHADER_BORDER_LIGHT_POSITION: &str = "BorderLightPosition";
pub const GE_SHADER_BORDER_LIGHT_COLOR: &str = "BorderLightColor";
pub const GE_SHADER_BORDER_LIGHT_INTENSITY: &str = "BorderLightIntensity";
pub const GE_SHADER_BORDER_LIGHT_WIDTH: &str = "BorderLightWidth";
pub const GE_SHADER_BORDER_LIGHT_ROTATION_ANGLE: &str = "BorderLightRotationAngle";
pub const GE_SHADER_BORDER_LIGHT_CORNER_RADIUS: &str = "BorderLightCornerRadius";

// ============================================================
// Parameter Structs
// ============================================================

/// AI Bar shader filter parameters.
#[derive(Debug, Clone, Copy, Default)]
pub struct GEAIBarShaderFilterParams {
    pub ai_bar_low: f32,
    pub ai_bar_high: f32,
    pub ai_bar_threshold: f32,
    pub ai_bar_opacity: f32,
    pub ai_bar_saturation: f32,
}

/// Water Ripple filter parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEWaterRippleFilterParams {
    pub progress: f32,
    pub wave_count: u32,
    pub ripple_center_x: f32,
    pub ripple_center_y: f32,
    pub ripple_mode: u32,
}

impl Default for GEWaterRippleFilterParams {
    fn default() -> Self {
        Self {
            progress: 0.0,
            wave_count: 2,
            ripple_center_x: 0.5,
            ripple_center_y: 0.7,
            ripple_mode: 1,
        }
    }
}

/// Sound Wave shader parameters.
#[derive(Debug, Clone)]
pub struct GESoundWaveFilterParams {
    pub color_a: Color4f,
    pub color_b: Color4f,
    pub color_c: Color4f,
    pub color_progress: f32,
    pub sound_intensity: f32,
    pub shock_wave_alpha_a: f32,
    pub shock_wave_alpha_b: f32,
    pub shock_wave_progress_a: f32,
    pub shock_wave_progress_b: f32,
    pub shock_wave_total_alpha: f32,
}

impl Default for GESoundWaveFilterParams {
    fn default() -> Self {
        Self {
            color_a: Color4f::WHITE,
            color_b: Color4f::WHITE,
            color_c: Color4f::WHITE,
            color_progress: 0.0,
            sound_intensity: 0.0,
            shock_wave_alpha_a: 1.0,
            shock_wave_alpha_b: 1.0,
            shock_wave_progress_a: 0.0,
            shock_wave_progress_b: 0.0,
            shock_wave_total_alpha: 1.0,
        }
    }
}

/// Grey shader filter parameters.
#[derive(Debug, Clone, Copy, Default)]
pub struct GEGreyShaderFilterParams {
    pub grey_coef1: f32,
    pub grey_coef2: f32,
}

/// Kawase Blur shader filter parameters.
#[derive(Debug, Clone, Copy, Default)]
pub struct GEKawaseBlurShaderFilterParams {
    pub radius: i32,
}

/// MESA Blur shader filter parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEMESABlurShaderFilterParams {
    pub radius: i32,
    pub grey_coef1: f32,
    pub grey_coef2: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub offset_z: f32,
    pub offset_w: f32,
    pub tile_mode: i32,
    pub width: f32,
    pub height: f32,
}

impl Default for GEMESABlurShaderFilterParams {
    fn default() -> Self {
        Self {
            radius: 0,
            grey_coef1: 0.0,
            grey_coef2: 0.0,
            offset_x: 0.0,
            offset_y: 0.0,
            offset_z: 0.0,
            offset_w: 0.0,
            tile_mode: 0,
            width: 0.0,
            height: 0.0,
        }
    }
}

/// Linear Gradient Blur shader filter parameters.
#[derive(Debug, Clone)]
pub struct GELinearGradientBlurShaderFilterParams {
    pub blur_radius: f32,
    pub fraction_stops: Vec<(f32, f32)>,
    pub direction: i32,
    pub geo_width: f32,
    pub geo_height: f32,
    pub mat: Matrix,
    pub tran_x: f32,
    pub tran_y: f32,
    pub is_offscreen_canvas: bool,
    pub is_radius_gradient: bool,
}

impl Default for GELinearGradientBlurShaderFilterParams {
    fn default() -> Self {
        Self {
            blur_radius: 0.0,
            fraction_stops: Vec::new(),
            direction: 0,
            geo_width: 0.0,
            geo_height: 0.0,
            mat: Matrix::identity(),
            tran_x: 0.0,
            tran_y: 0.0,
            is_offscreen_canvas: false,
            is_radius_gradient: false,
        }
    }
}

/// Magnifier shader filter parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEMagnifierShaderFilterParams {
    pub factor: f32,
    pub width: f32,
    pub height: f32,
    pub corner_radius: f32,
    pub border_width: f32,
    pub shadow_offset_x: f32,
    pub shadow_offset_y: f32,
    pub shadow_size: f32,
    pub shadow_strength: f32,
    pub gradient_mask_color1: u32,
    pub gradient_mask_color2: u32,
    pub outer_contour_color1: u32,
    pub outer_contour_color2: u32,
    pub rotate_degree: i32,
}

impl Default for GEMagnifierShaderFilterParams {
    fn default() -> Self {
        Self {
            factor: 0.0,
            width: 0.0,
            height: 0.0,
            corner_radius: 0.0,
            border_width: 0.0,
            shadow_offset_x: 0.0,
            shadow_offset_y: 0.0,
            shadow_size: 0.0,
            shadow_strength: 0.0,
            gradient_mask_color1: 0x00000000,
            gradient_mask_color2: 0x00000000,
            outer_contour_color1: 0x00000000,
            outer_contour_color2: 0x00000000,
            rotate_degree: 0,
        }
    }
}

/// Ripple shader mask parameters.
#[derive(Debug, Clone, Copy)]
pub struct GERippleShaderMaskParams {
    pub center: (f32, f32),
    pub radius: f32,
    pub width: f32,
    pub width_center_offset: f32,
}

impl Default for GERippleShaderMaskParams {
    fn default() -> Self {
        Self {
            center: (0.0, 0.0),
            radius: 0.0,
            width: 0.0,
            width_center_offset: 0.0,
        }
    }
}

/// Double Ripple shader mask parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEDoubleRippleShaderMaskParams {
    pub center1: (f32, f32),
    pub center2: (f32, f32),
    pub radius: f32,
    pub width: f32,
    pub turbulence: f32,
    pub halo_thickness: f32,
}

impl Default for GEDoubleRippleShaderMaskParams {
    fn default() -> Self {
        Self {
            center1: (0.0, 0.0),
            center2: (0.0, 0.0),
            radius: 0.0,
            width: 0.0,
            turbulence: 0.0,
            halo_thickness: 0.0,
        }
    }
}

/// Displacement Distort filter parameters.
pub struct GEDisplacementDistortFilterParams {
    pub factor: (f32, f32),
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
}

impl Clone for GEDisplacementDistortFilterParams {
    fn clone(&self) -> Self {
        Self { factor: self.factor, mask: self.mask.clone() }
    }
}

impl std::fmt::Debug for GEDisplacementDistortFilterParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GEDisplacementDistortFilterParams")
            .field("factor", &self.factor)
            .field("mask", &self.mask.as_ref().map(|_| "<GEShaderMask>"))
            .finish()
    }
}

impl Default for GEDisplacementDistortFilterParams {
    fn default() -> Self {
        Self {
            factor: (1.0, 1.0),
            mask: None,
        }
    }
}

/// Color Gradient shader filter parameters.
pub struct GEColorGradientShaderFilterParams {
    pub colors: Vec<f32>,
    pub positions: Vec<f32>,
    pub strengths: Vec<f32>,
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
}

impl Default for GEColorGradientShaderFilterParams {
    fn default() -> Self {
        Self { colors: Vec::new(), positions: Vec::new(), strengths: Vec::new(), mask: None }
    }
}

impl Clone for GEColorGradientShaderFilterParams {
    fn clone(&self) -> Self {
        Self { colors: self.colors.clone(), positions: self.positions.clone(), strengths: self.strengths.clone(), mask: self.mask.clone() }
    }
}

impl std::fmt::Debug for GEColorGradientShaderFilterParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GEColorGradientShaderFilterParams")
            .field("mask", &self.mask.as_ref().map(|_| "<GEShaderMask>"))
            .finish()
    }
}

/// Edge Light shader filter parameters.
pub struct GEEdgeLightShaderFilterParams {
    pub alpha: f32,
    pub bloom: bool,
    pub color: Vector4f,
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
    pub use_raw_color: bool,
}

impl Clone for GEEdgeLightShaderFilterParams {
    fn clone(&self) -> Self {
        Self { alpha: self.alpha, bloom: self.bloom, color: self.color, mask: self.mask.clone(), use_raw_color: self.use_raw_color }
    }
}

impl std::fmt::Debug for GEEdgeLightShaderFilterParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GEEdgeLightShaderFilterParams").field("alpha", &self.alpha).field("bloom", &self.bloom).field("mask", &self.mask.as_ref().map(|_| "<mask>")).finish()
    }
}

impl Default for GEEdgeLightShaderFilterParams {
    fn default() -> Self {
        Self {
            alpha: 1.0,
            bloom: true,
            color: Vector4f::default(),
            mask: None,
            use_raw_color: false,
        }
    }
}

/// Bezier Warp shader filter parameters.
#[derive(Debug, Clone, Default)]
pub struct GEBezierWarpShaderFilterParams {
    pub destination_patch: [Point; BEZIER_WARP_POINT_NUM],
}

/// Pixel Map Mask parameters.
#[derive(Clone)]
pub struct GEPixelMapMaskParams {
    pub image: Option<std::sync::Arc<dyn Image>>,
    pub src: RectF,
    pub dst: RectF,
    pub fill_color: Vector4f,
}

impl Default for GEPixelMapMaskParams {
    fn default() -> Self {
        Self {
            image: None,
            src: RectF::default(),
            dst: RectF::default(),
            fill_color: Vector4f::default(),
        }
    }
}

/// Dispersion shader filter parameters.
#[derive(Clone)]
pub struct GEDispersionShaderFilterParams {
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
    pub opacity: f32,
    pub red_offset: (f32, f32),
    pub green_offset: (f32, f32),
    pub blue_offset: (f32, f32),
}

impl Default for GEDispersionShaderFilterParams {
    fn default() -> Self {
        Self {
            mask: None,
            opacity: 0.0,
            red_offset: (0.0, 0.0),
            green_offset: (0.0, 0.0),
            blue_offset: (0.0, 0.0),
        }
    }
}

/// Direction Light shader filter parameters.
#[derive(Clone)]
pub struct GEDirectionLightShaderFilterParams {
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
    pub mask_factor: f32,
    pub light_direction: Vector3f,
    pub light_color: Vector4f,
    pub light_intensity: f32,
}

impl Default for GEDirectionLightShaderFilterParams {
    fn default() -> Self {
        Self {
            mask: None,
            mask_factor: 1.0,
            light_direction: Vector3f::new(0.0, 0.0, 1.0),
            light_color: Vector4f::new(2.0, 2.0, 2.0, 1.0),
            light_intensity: 0.5,
        }
    }
}

/// Radial Gradient Mask parameters.
#[derive(Debug, Clone)]
pub struct GERadialGradientShaderMaskParams {
    pub center: (f32, f32),
    pub radius_x: f32,
    pub radius_y: f32,
    pub colors: Vec<f32>,
    pub positions: Vec<f32>,
}

impl Default for GERadialGradientShaderMaskParams {
    fn default() -> Self {
        Self {
            center: (0.0, 0.0),
            radius_x: 0.0,
            radius_y: 0.0,
            colors: Vec::new(),
            positions: Vec::new(),
        }
    }
}

/// Wave Gradient Mask parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEWaveGradientShaderMaskParams {
    pub center: (f32, f32),
    pub width: f32,
    pub propagation_radius: f32,
    pub blur_radius: f32,
    pub turbulence_strength: f32,
}

impl Default for GEWaveGradientShaderMaskParams {
    fn default() -> Self {
        Self {
            center: (0.0, 0.0),
            width: 0.0,
            propagation_radius: 0.0,
            blur_radius: 0.0,
            turbulence_strength: 0.0,
        }
    }
}

/// Content Light filter parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEContentLightFilterParams {
    pub position: Vector3f,
    pub color: Vector4f,
    pub intensity: f32,
    pub rotation_angle: Vector3f,
}

impl Default for GEContentLightFilterParams {
    fn default() -> Self {
        Self {
            position: Vector3f::default(),
            color: Vector4f::default(),
            intensity: 0.0,
            rotation_angle: Vector3f::default(),
        }
    }
}

/// Contour Diagonal Flow Light shader parameters.
#[derive(Debug, Clone)]
pub struct GEContentDiagonalFlowLightShaderParams {
    pub contour: Vec<Vector2f>,
    pub line1_start: f32,
    pub line1_length: f32,
    pub line1_color: Vector4f,
    pub line2_start: f32,
    pub line2_length: f32,
    pub line2_color: Vector4f,
    pub thickness: f32,
    pub radius: f32,
    pub weight1: f32,
    pub weight2: f32,
}

impl Default for GEContentDiagonalFlowLightShaderParams {
    fn default() -> Self {
        Self {
            contour: Vec::new(),
            line1_start: 0.0,
            line1_length: 0.0,
            line1_color: Vector4f::default(),
            line2_start: 0.0,
            line2_length: 0.0,
            line2_color: Vector4f::default(),
            thickness: 0.0,
            radius: 25.0,
            weight1: 1.0,
            weight2: 2.0,
        }
    }
}

/// Wavy Ripple Light shader parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEWavyRippleLightShaderParams {
    pub center: (f32, f32),
    pub radius: f32,
    pub thickness: f32,
}

impl Default for GEWavyRippleLightShaderParams {
    fn default() -> Self {
        Self {
            center: (0.0, 0.0),
            radius: 0.0,
            thickness: 0.2,
        }
    }
}

/// Aurora Noise shader parameters.
#[derive(Debug, Clone, Copy, Default)]
pub struct GEAuroraNoiseShaderParams {
    pub noise: f32,
}

/// Particle Circular Halo shader parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEParticleCircularHaloShaderParams {
    pub center: (f32, f32),
    pub radius: f32,
    pub noise: f32,
}

impl Default for GEParticleCircularHaloShaderParams {
    fn default() -> Self {
        Self {
            center: (0.0, 0.0),
            radius: 0.0,
            noise: 0.0,
        }
    }
}

/// Mask Transition shader filter parameters.
#[derive(Clone)]
pub struct GEMaskTransitionShaderFilterParams {
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
    pub factor: f32,
    pub inverse: bool,
}

impl Default for GEMaskTransitionShaderFilterParams {
    fn default() -> Self {
        Self {
            mask: None,
            factor: 1.0,
            inverse: false,
        }
    }
}

/// Variable Radius Blur shader filter parameters.
#[derive(Clone)]
pub struct GEVariableRadiusBlurShaderFilterParams {
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
    pub blur_radius: f32,
}

impl Default for GEVariableRadiusBlurShaderFilterParams {
    fn default() -> Self {
        Self {
            mask: None,
            blur_radius: 0.0,
        }
    }
}

/// Linear Gradient shader mask parameters.
#[derive(Debug, Clone, Default)]
pub struct GELinearGradientShaderMaskParams {
    pub fraction_stops: Vec<(f32, f32)>,
    pub start_position: Point,
    pub end_position: Point,
}

/// GEX Color Gradient Effect parameters.
#[derive(Clone)]
pub struct GEXColorGradientEffectParams {
    pub colors: [Color4f; COLOR_GRADIENT_ARRAY_SIZE],
    pub positions: [Point; COLOR_GRADIENT_ARRAY_SIZE],
    pub strengths: [f32; COLOR_GRADIENT_ARRAY_SIZE],
    pub color_num: f32,
    pub mask: Option<std::sync::Arc<dyn GEShaderMask>>,
}

impl Default for GEXColorGradientEffectParams {
    fn default() -> Self {
        Self {
            colors: [Color4f::default(); COLOR_GRADIENT_ARRAY_SIZE],
            positions: [Point::default(); COLOR_GRADIENT_ARRAY_SIZE],
            strengths: [0.0f32; COLOR_GRADIENT_ARRAY_SIZE],
            color_num: 0.0,
            mask: None,
        }
    }
}

/// GEX Light Cave shader parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEXLightCaveShaderParams {
    pub color_a: Vector4f,
    pub color_b: Vector4f,
    pub color_c: Vector4f,
    pub position: Vector2f,
    pub radius_xy: Vector2f,
    pub progress: f32,
}

impl Default for GEXLightCaveShaderParams {
    fn default() -> Self {
        Self {
            color_a: Vector4f::default(),
            color_b: Vector4f::default(),
            color_c: Vector4f::default(),
            position: Vector2f::default(),
            radius_xy: Vector2f::default(),
            progress: 0.0,
        }
    }
}

/// Border Light shader parameters.
#[derive(Debug, Clone, Copy)]
pub struct GEBorderLightShaderParams {
    pub position: Vector3f,
    pub color: Vector4f,
    pub intensity: f32,
    pub width: f32,
    pub rotation_angle: Vector3f,
    pub corner_radius: f32,
}

impl Default for GEBorderLightShaderParams {
    fn default() -> Self {
        Self {
            position: Vector3f::default(),
            color: Vector4f::default(),
            intensity: 0.0,
            width: 0.0,
            rotation_angle: Vector3f::default(),
            corner_radius: 0.0,
        }
    }
}
