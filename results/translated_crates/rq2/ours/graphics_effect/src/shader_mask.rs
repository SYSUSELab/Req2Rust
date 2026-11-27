pub use crate::*;

// Defines GEShaderMask trait and implements all concrete mask types (ripple, radial, pixel, double ripple, wave, linear).

use std::sync::Arc;
use crate::drawing::{
    RuntimeEffect, RuntimeShaderBuilder, ShaderEffect, TileMode, SamplingOptions, Image, Matrix, PixelMap,
};
use crate::params::*;

// ---------------------------------------------------------------------------
// GEShaderMask trait
// ---------------------------------------------------------------------------

pub trait GEShaderMask {
    fn generate_drawing_shader(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>>;
    fn generate_drawing_shader_has_normal(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>>;
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn create_builder(src: &str) -> Option<RuntimeShaderBuilder> {
    let effect = RuntimeEffect::create_for_shader(src).ok()?;
    Some(effect.make_shader())
}

fn make_scale_translate_matrix(sx: f32, sy: f32, tx: f32, ty: f32) -> Matrix {
    Matrix { vals: [sx, 0.0, tx, 0.0, sy, ty, 0.0, 0.0, 1.0] }
}

fn make_non_normal_shader_source(size_array: usize) -> String {
    format!(
        r#"
uniform float2 startPoint;
uniform float2 endPoint;
uniform float colors[{size_array}];
uniform float positions[{size_array}];
uniform float count;
uniform float lastOriginalColor;

half4 main(float2 coord) {{
    float2 dir = endPoint - startPoint;
    float lenSq = dot(dir, dir);
    if (lenSq <= 0.001) {{
        return half4(1.0, 1.0, 1.0, lastOriginalColor);
    }}
    float t = dot(coord - startPoint, dir) / lenSq;
    t = clamp(t, 0.0, 1.0);

    float color = colors[int(count)-1];
    for (int i = 0; i < {size_array} - 1; i++) {{
        if (i >= int(count) - 1) break;
        if (t >= positions[i] && (t < positions[i + 1] || (i == int(count) - 2 && t <= positions[i + 1]))) {{
            float t_linear = (t - positions[i]) / (positions[i + 1] - positions[i]);
            color = mix(colors[i], colors[i + 1], t_linear);
        }}
    }}
    return half4(1.0, 1.0, 1.0, color);
}}
"#,
        size_array = size_array
    )
}

fn make_normal_shader_source(size_array: usize) -> String {
    format!(
        r#"
uniform float2 startPoint;
uniform float2 endPoint;
uniform float colors[{size_array}];
uniform float positions[{size_array}];
uniform float count;
uniform float lastOriginalColor;

half4 main(float2 coord) {{
    float2 dir = endPoint - startPoint;
    float lenSq = dot(dir, dir);
    if (lenSq <= 0.001) {{
        return half4(lastOriginalColor, lastOriginalColor, lastOriginalColor, lastOriginalColor);
    }}
    float t = dot(coord - startPoint, dir) / lenSq;
    t = clamp(t, 0.0, 1.0);

    float color = colors[int(count)-1];
    for (int i = 0; i < {size_array} - 1; i++) {{
        if (i >= int(count) - 1) break;
        if (t >= positions[i] && (t < positions[i + 1] || (i == int(count) - 2 && t <= positions[i + 1]))) {{
            float t_linear = (t - positions[i]) / (positions[i + 1] - positions[i]);
            color = mix(colors[i], colors[i + 1], t_linear);
        }}
    }}
    return half4(color, color, color, color);
}}
"#,
        size_array = size_array
    )
}


// ---------------------------------------------------------------------------
// GERippleShaderMask
// ---------------------------------------------------------------------------

pub struct GERippleShaderMask {
    params: GERippleShaderMaskParams,
}

impl GERippleShaderMask {
    pub fn new(params: GERippleShaderMaskParams) -> Self {
        GERippleShaderMask { params }
    }
}

static RIPPLE_SHADER: &str = r#"
uniform half2 iResolution;
uniform half2 centerPos;
uniform half rippleRadius;
uniform half rippleWidth;
uniform half widthCenterOffset;

half4 main(vec2 fragCoord)
{
    half2 uv = fragCoord.xy/iResolution.xy;
    half screenRatio = iResolution.x/iResolution.y;
    // Mask Info
    half2 MaskCenterUVs = uv - centerPos;
    MaskCenterUVs.x *= screenRatio;
    half offsetWidth = rippleWidth * widthCenterOffset;
    half uvDistance = length(MaskCenterUVs) - rippleRadius;
    half maskAlpha = smoothstep(rippleWidth, offsetWidth, uvDistance)
                    * smoothstep(-rippleWidth, offsetWidth, uvDistance);
    return half4(maskAlpha);
}
"#;

static RIPPLE_NORMAL_SHADER: &str = r#"
uniform half2 iResolution;
uniform half2 centerPos;
uniform half rippleRadius;
uniform half rippleWidth;
uniform half widthCenterOffset;

half4 main(vec2 fragCoord)
{
    half2 uv = fragCoord.xy/iResolution.xy;
    half screenRatio = iResolution.x/iResolution.y;
    // Mask Info
    half2 MaskCenterUVs = uv - centerPos;
    MaskCenterUVs.x *= screenRatio;
    half dist = length(MaskCenterUVs);
    half offsetWidth = rippleWidth * widthCenterOffset;
    half uvDistance = dist - rippleRadius - offsetWidth;
    uvDistance = clamp(uvDistance, -1.0, 1.0);

    half mask = smoothstep(rippleWidth - offsetWidth, 0.0, uvDistance) *
                smoothstep(-rippleWidth - offsetWidth, 0.0, uvDistance);

    half2 directionVector = MaskCenterUVs * (uvDistance * mask * 0.5 / (dist + 1e-4)) + 0.5;
    return half4(directionVector, 1.0, mask);
}
"#;

impl GEShaderMask for GERippleShaderMask {
    fn generate_drawing_shader(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(RIPPLE_SHADER)?;
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("centerPos", self.params.center_);
        builder.set_uniform("rippleRadius", self.params.radius_);
        builder.set_uniform("rippleWidth", self.params.width_);
        builder.set_uniform("widthCenterOffset", self.params.widthCenterOffset_);
        builder.make_shader()
    }

    fn generate_drawing_shader_has_normal(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(RIPPLE_NORMAL_SHADER)?;
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("centerPos", self.params.center_);
        builder.set_uniform("rippleRadius", self.params.radius_);
        builder.set_uniform("rippleWidth", self.params.width_);
        builder.set_uniform("widthCenterOffset", self.params.widthCenterOffset_);
        builder.make_shader()
    }
}

// ---------------------------------------------------------------------------
// GERadialGradientShaderMask
// ---------------------------------------------------------------------------

pub struct GERadialGradientShaderMask {
    params: GERadialGradientShaderMaskParams,
}

impl GERadialGradientShaderMask {
    pub fn new(params: GERadialGradientShaderMaskParams) -> Self {
        GERadialGradientShaderMask { params }
    }
}

const SIZE_ARRAY: usize = 12;
const LINEAR_SIZE_ARRAY: usize = 256;
const RADIUS_SCALE: f32 = 2.0f32;

static RADIAL_GRADIENT_SHADER: &str = r#"
const int sizeArray = 12;
uniform half2 iResolution;
uniform half2 centerPos;
uniform half radiusX;
uniform half radiusY;
uniform half colors[sizeArray];
uniform half positions[sizeArray];

float radialGradientMask(vec2 uv, vec2 centerPosition)
{
    float sdfValue = length(uv - centerPosition) / radiusY;
    sdfValue = clamp(sdfValue, 0.0, 1.0);

    half color = 0.0;
    color = (sdfValue >= positions[0] && sdfValue < positions[1])
        ? mix(colors[0], colors[1], smoothstep(positions[0], positions[1], sdfValue)) : color;
    color = (sdfValue >= positions[1] && sdfValue < positions[2])
        ? mix(colors[1], colors[2], smoothstep(positions[1], positions[2], sdfValue)) : color;
    color = (sdfValue >= positions[2] && sdfValue < positions[3])
        ? mix(colors[2], colors[3], smoothstep(positions[2], positions[3], sdfValue)) : color;
    color = (sdfValue >= positions[3] && sdfValue < positions[4])
        ? mix(colors[3], colors[4], smoothstep(positions[3], positions[4], sdfValue)) : color;
    color = (sdfValue >= positions[4] && sdfValue < positions[5])
        ? mix(colors[4], colors[5], smoothstep(positions[4], positions[5], sdfValue)) : color;
    color = (sdfValue >= positions[5] && sdfValue < positions[6])
        ? mix(colors[5], colors[6], smoothstep(positions[5], positions[6], sdfValue)) : color;
    color = (sdfValue >= positions[6] && sdfValue < positions[7])
        ? mix(colors[6], colors[7], smoothstep(positions[6], positions[7], sdfValue)) : color;
    color = (sdfValue >= positions[7] && sdfValue < positions[8])
        ? mix(colors[7], colors[8], smoothstep(positions[7], positions[8], sdfValue)) : color;
    color = (sdfValue >= positions[8] && sdfValue < positions[9])
        ? mix(colors[8], colors[9], smoothstep(positions[8], positions[9], sdfValue)) : color;
    color = (sdfValue >= positions[9] && sdfValue < positions[10])
        ? mix(colors[9], colors[10], smoothstep(positions[9], positions[10], sdfValue)) : color;
    color = (sdfValue >= positions[10] && sdfValue < positions[11])
        ? mix(colors[10], colors[11], smoothstep(positions[10], positions[11], sdfValue)) : color;
    return color;
}

half4 main(vec2 fragCoord)
{
    vec2 uv = fragCoord.xy / iResolution.xy;
    float screenRatio = iResolution.x / iResolution.y;
    vec2 centeredUVs = uv * 2.0 - 1.0;
    centeredUVs.x *= screenRatio * (radiusY / radiusX);
    vec2 centerPosition = centerPos * 2 - 1.0 ;
    centerPosition.x *= screenRatio * (radiusY / radiusX);

    half finalColor = radialGradientMask(centeredUVs, centerPosition);
    return half4(finalColor);
}
"#;

static RADIAL_GRADIENT_NORMAL_SHADER: &str = r#"
const int sizeArray = 12;
uniform half2 iResolution;
uniform half2 centerPos;
uniform half radiusX;
uniform half radiusY;
uniform half colors[sizeArray];
uniform half positions[sizeArray];

float colorGradient(float colorA, float colorB, float startPos, float endPos, float threshold)
{
    if (startPos <= threshold && threshold < endPos) {
        return mix(colorA, colorB, smoothstep(startPos, endPos, threshold));
    }
    return 0.0;
}

vec4 radialGradientMask(vec2 uv, vec2 centerPosition)
{
    vec2 vector = uv - centerPosition;
    float distance = length(vector);
    float sdfValue = distance / radiusY;
    sdfValue = clamp(sdfValue, 0.0, 1.0);

    half color = 0.0;
    color = (sdfValue >= positions[0] && sdfValue < positions[1])
        ? mix(colors[0], colors[1], smoothstep(positions[0], positions[1], sdfValue)) : color;
    color = (sdfValue >= positions[1] && sdfValue < positions[2])
        ? mix(colors[1], colors[2], smoothstep(positions[1], positions[2], sdfValue)) : color;
    color = (sdfValue >= positions[2] && sdfValue < positions[3])
        ? mix(colors[2], colors[3], smoothstep(positions[2], positions[3], sdfValue)) : color;
    color = (sdfValue >= positions[3] && sdfValue < positions[4])
        ? mix(colors[3], colors[4], smoothstep(positions[3], positions[4], sdfValue)) : color;
    color = (sdfValue >= positions[4] && sdfValue < positions[5])
        ? mix(colors[4], colors[5], smoothstep(positions[4], positions[5], sdfValue)) : color;
    color = (sdfValue >= positions[5] && sdfValue < positions[6])
        ? mix(colors[5], colors[6], smoothstep(positions[5], positions[6], sdfValue)) : color;
    color = (sdfValue >= positions[6] && sdfValue < positions[7])
        ? mix(colors[6], colors[7], smoothstep(positions[6], positions[7], sdfValue)) : color;
    color = (sdfValue >= positions[7] && sdfValue < positions[8])
        ? mix(colors[7], colors[8], smoothstep(positions[7], positions[8], sdfValue)) : color;
    color = (sdfValue >= positions[8] && sdfValue < positions[9])
        ? mix(colors[8], colors[9], smoothstep(positions[8], positions[9], sdfValue)) : color;
    color = (sdfValue >= positions[9] && sdfValue < positions[10])
        ? mix(colors[9], colors[10], smoothstep(positions[9], positions[10], sdfValue)) : color;
    color = (sdfValue >= positions[10] && sdfValue < positions[11])
        ? mix(colors[10], colors[11], smoothstep(positions[10], positions[11], sdfValue)) : color;

    vec2 directionVector = vector / distance * color * 0.5 + 0.5;
    return vec4(directionVector, 1.0, color);
}

half4 main(vec2 fragCoord)
{
    vec2 uv = fragCoord.xy / iResolution.xy;
    float screenRatio = iResolution.x / iResolution.y;
    vec2 centeredUVs = uv * 2.0 - 1.0;
    centeredUVs.x *= screenRatio * (radiusY / radiusX);
    vec2 centerPosition = centerPos * 2 - 1.0 ;
    centerPosition.x *= screenRatio * (radiusY / radiusX);

    half4 finalColor = radialGradientMask(centeredUVs, centerPosition);
    return half4(finalColor);
}
"#;

impl GERadialGradientShaderMask {
    fn generate_shader_effect(
        &self,
        width: f32,
        height: f32,
        builder: &mut RuntimeShaderBuilder,
    ) -> Option<Arc<dyn ShaderEffect>> {
        let color_size = self.params.colors_.len();
        let position_size = self.params.positions_.len();
        if color_size == 0 || color_size > SIZE_ARRAY || color_size != position_size {
            return None;
        }
        if width < 0.01 || height < 0.01 {
            return None;
        }
        if self.params.radiusX_ < 0.001 || self.params.radiusY_ < 0.001 {
            return None;
        }

        let mut color_arr = [0.0f32; SIZE_ARRAY];
        let mut position_arr = [1.0f32; SIZE_ARRAY];
        for i in 0..SIZE_ARRAY {
            if i < color_size {
                color_arr[i] = self.params.colors_[i].clamp(0.0, 1.0);
                position_arr[i] = self.params.positions_[i].clamp(0.0, 1.0);
            }
        }

        for i in 1..color_size {
            if position_arr[i] < position_arr[i - 1] {
                return None;
            }
        }

        if position_arr[0] < 0.001 {
            position_arr[0] -= 0.001;
        }

        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("centerPos", self.params.center_);
        builder.set_uniform("radiusX", self.params.radiusX_ * RADIUS_SCALE);
        builder.set_uniform("radiusY", self.params.radiusY_ * RADIUS_SCALE);
        builder.set_uniform("colors", color_arr);
        builder.set_uniform("positions", position_arr);
        builder.make_shader()
    }
}

impl GEShaderMask for GERadialGradientShaderMask {
    fn generate_drawing_shader(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(RADIAL_GRADIENT_SHADER)?;
        self.generate_shader_effect(width, height, &mut builder)
    }

    fn generate_drawing_shader_has_normal(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(RADIAL_GRADIENT_NORMAL_SHADER)?;
        self.generate_shader_effect(width, height, &mut builder)
    }
}

// ---------------------------------------------------------------------------
// GEPixelMapShaderMask
// ---------------------------------------------------------------------------

pub struct GEPixelMapShaderMask {
    params: GEPixelMapMaskParams,
}

impl GEPixelMapShaderMask {
    pub fn new(mut params: GEPixelMapMaskParams) -> Self {
        params.fillColor.x = params.fillColor.x.clamp(0.0, 1.0);
        params.fillColor.y = params.fillColor.y.clamp(0.0, 1.0);
        params.fillColor.z = params.fillColor.z.clamp(0.0, 1.0);
        params.fillColor.w = params.fillColor.w.clamp(0.0, 1.0);
        GEPixelMapShaderMask { params }
    }

    fn is_valid(&self) -> bool {
        if self.params.image.is_none() {
            return false;
        }
        let image = self.params.image.as_ref().unwrap();
        let src = &self.params.src;
        if src.width() <= 0.0 || src.height() <= 0.0 {
            return false;
        }
        if src.width() * image.width() as f32 <= 0.0 {
            return false;
        }
        if src.height() * image.height() as f32 <= 0.0 {
            return false;
        }
        true
    }
}

static PIXEL_MAP_SHADER: &str = r#"
uniform shader image;
uniform vec4 dst;
uniform vec4 fillPixel;

vec4 main(float2 fragCoord)
{
    if (dst.x < fragCoord.x && fragCoord.x < dst.z &&
        dst.y < fragCoord.y && fragCoord.y < dst.w) {
        return image.eval(fragCoord);
    }

    return fillPixel;
}
"#;

impl GEShaderMask for GEPixelMapShaderMask {
    fn generate_drawing_shader(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        if !self.is_valid() {
            return None;
        }

        let mut builder = create_builder(PIXEL_MAP_SHADER)?;

        let image = self.params.image.as_ref()?;
        let src = &self.params.src;
        let dst = &self.params.dst;

        let img_w = image.width() as f32;
        let img_h = image.height() as f32;

        let sx = dst.width() * width / (src.width() * img_w);
        let sy = dst.height() * height / (src.height() * img_h);
        let tx = dst.left * width - src.left * img_w * sx;
        let ty = dst.top * height - src.top * img_h * sy;

        let matrix = make_scale_translate_matrix(sx, sy, tx, ty);

        let image_shader = ImageShader::new_with_options(
            image.clone(),
            TileMode::Clamp,
            TileMode::Clamp,
            Some(&matrix),
            Some(SamplingOptions::new(FilterMode::Linear)),
        )?;

        builder.set_child("image", image_shader);
        builder.set_uniform("dst",
            (dst.left * width, dst.top * height, dst.right * width, dst.bottom * height));
        builder.set_uniform("fillPixel",
            (self.params.fillColor.x, self.params.fillColor.y, self.params.fillColor.z, self.params.fillColor.w));

        builder.make_shader()
    }

    fn generate_drawing_shader_has_normal(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        self.generate_drawing_shader(width, height)
    }
}

// ---------------------------------------------------------------------------
// GEDoubleRippleShaderMask
// ---------------------------------------------------------------------------

pub struct GEDoubleRippleShaderMask {
    params: GEDoubleRippleShaderMaskParams,
}

impl GEDoubleRippleShaderMask {
    pub fn new(params: GEDoubleRippleShaderMaskParams) -> Self {
        GEDoubleRippleShaderMask { params }
    }
}

static DOUBLE_RIPPLE_SHADER: &str = r#"
uniform half2 iResolution;
uniform half2 centerPos1;
uniform half2 centerPos2;
uniform half rippleRadius;
uniform half rippleWidth;
uniform half turbulence;
uniform half haloThickness;

const float waveScale  = 0.5;
const float freqX = 4.0;
const float freqY = 6.0;
const float freqDiag = 8.0;

float ShapeSDF(vec2 p, float radius, float noiseScale, vec2 center)
{
    float dist = length(p);
    float phaseX = center.x * 1.0;
    float phaseY = center.y * 1.0;
    float phaseDiag = dot(center, vec2(1.0)) * 0.4;

    float noise = 0.;
    noise += sin(p.x * freqX + phaseX) * 0.15; // 0.15: reduce the strength of noise on x axis
    noise += sin(p.y * freqY + phaseY) * 0.15; // 0.15: reduce the strength of noise on y axis
    // 0.075: reduce the strength of noise in the diagonal direction
    noise += sin((p.x + p.y) * freqDiag + phaseDiag) * 0.075;

    float distortedDist = dist + noise * noiseScale;
    float attenuation = waveScale / (1.0 + distortedDist * 5.0); // 5.0: control the falloff speed of the wave
    float wave = sin(distortedDist * 30.0) * attenuation; // 30.0: control the frequency of the wave
    return distortedDist - radius + wave * 0.05; // 0.05: control the amplitude of the wave
}

float SmoothUnion(float d1, float d2, float k) {
    float h = clamp(0.5 + 0.5 * (d2 - d1) / k, 0.0, 1.0);
    return mix(d2, d1, h) - k * h * (1.0 - h);
}

half4 main(float2 fragCoord)
{
    float thickness = rippleWidth;
    float noiseScale = turbulence;

    vec2 center1 = centerPos1;
    vec2 center2 = centerPos2;
    vec2 center = (centerPos1 + centerPos2) / 2.0;

    vec2 uv = fragCoord.xy / iResolution.xy;
    float aspect = iResolution.x / iResolution.y;

    vec2 p = uv * 2.0 - 1.0;
    p.x *= aspect;

    vec2 c1 = center1 * 2.0 - 1.0;
    c1.x *= aspect;
    vec2 delta1 = p - c1;

    vec2 c2 = center2 * 2.0 - 1.0;
    c2.x *= aspect;
    vec2 delta2 = p - c2;

    float currentRadius1 = rippleRadius;
    float currentRadius2 = rippleRadius;

    float d1Outer = ShapeSDF(delta1, currentRadius1, noiseScale, c1);
    float d2Outer = ShapeSDF(delta2, currentRadius2, noiseScale, c2);
    float d1Inner = ShapeSDF(delta1, currentRadius1 * (1.0 - thickness), noiseScale, c1);
    float d2Inner = ShapeSDF(delta2, currentRadius2 * (1.0 - thickness), noiseScale, c2);

    float smoothness = 0.4;
    float dOuter = SmoothUnion(d1Outer, d2Outer, smoothness);
    float dInner = SmoothUnion(d1Inner, d2Inner, smoothness);
    float ring = max(-dInner, dOuter);
    ring = smoothstep(0.001 + haloThickness * length(uv - center),
        -0.001 - haloThickness * length(uv - center) * 0.5, ring);

    return half4(clamp(ring, 0., 1.));
}
"#;

static DOUBLE_RIPPLE_NORMAL_SHADER: &str = r#"
uniform half2 iResolution;
uniform half2 centerPos1;
uniform half2 centerPos2;
uniform half rippleRadius;
uniform half rippleWidth;
uniform half turbulence;
uniform half haloThickness;

const float waveScale  = 0.5;
const float freqX = 4.0;
const float freqY = 6.0;
const float freqDiag = 8.0;

float ShapeSDF(vec2 p, float radius, float noiseScale, vec2 center)
{
    float dist = length(p);
    float phaseX = center.x * 1.0;
    float phaseY = center.y * 1.0;
    float phaseDiag = dot(center, vec2(1.0)) * 0.4;

    float noise = 0.;
    noise += sin(p.x * freqX + phaseX) * 0.15; // 0.15: reduce the strength of noise on x axis
    noise += sin(p.y * freqY + phaseY) * 0.15; // 0.15: reduce the strength of noise on y axis
    // 0.075: reduce the strength of noise in the diagonal direction
    noise += sin((p.x + p.y) * freqDiag + phaseDiag) * 0.075;

    float distortedDist = dist + noise * noiseScale;
    float attenuation = waveScale / (1.0 + distortedDist * 5.0); // 5.0: control the falloff speed of the wave
    float wave = sin(distortedDist * 30.0) * attenuation; // 30.0: control the frequency of the wave
    return distortedDist - radius + wave * 0.05; // 0.05: control the amplitude of the wave
}

float SmoothUnion(float d1, float d2, float k) {
    float h = clamp(0.5 + 0.5 * (d2 - d1) / k, 0.0, 1.0);
    return mix(d2, d1, h) - k * h * (1.0 - h);
}

half4 main(float2 fragCoord)
{
    float thickness = rippleWidth;
    float noiseScale = turbulence;

    vec2 center1 = centerPos1;
    vec2 center2 = centerPos2;
    vec2 center = (centerPos1 + centerPos2) / 2.0;

    vec2 uv = fragCoord.xy / iResolution.xy;
    float aspect = iResolution.x / iResolution.y;

    vec2 p = uv * 2.0 - 1.0;
    p.x *= aspect;

    vec2 c1 = center1 * 2.0 - 1.0;
    c1.x *= aspect;
    vec2 delta1 = p - c1;

    vec2 c2 = center2 * 2.0 - 1.0;
    c2.x *= aspect;
    vec2 delta2 = p - c2;

    float currentRadius1 = rippleRadius;
    float currentRadius2 = rippleRadius;

    float d1Outer = ShapeSDF(delta1, currentRadius1, noiseScale, c1);
    float d2Outer = ShapeSDF(delta2, currentRadius2, noiseScale, c2);
    float d1Inner = ShapeSDF(delta1, currentRadius1 * (1.0 - thickness), noiseScale, c1);
    float d2Inner = ShapeSDF(delta2, currentRadius2 * (1.0 - thickness), noiseScale, c2);

    float smoothness = 0.4;
    float dOuter = SmoothUnion(d1Outer, d2Outer, smoothness);
    float dInner = SmoothUnion(d1Inner, d2Inner, smoothness);
    float ring = max(-dInner, dOuter);
    ring = smoothstep(0.001 + haloThickness * length(uv - center),
        -0.001 - haloThickness * length(uv - center) * 0.5, ring);

    float mask = clamp(ring, 0., 1.);

    vec2 directionVector = normalize(p + 1.0 - center1 - center2) * mask * 0.5 + 0.5;
    return half4(directionVector, 1.0, mask);
}
"#;

impl GEShaderMask for GEDoubleRippleShaderMask {
    fn generate_drawing_shader(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(DOUBLE_RIPPLE_SHADER)?;
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("centerPos1", self.params.center1_);
        builder.set_uniform("centerPos2", self.params.center2_);
        builder.set_uniform("rippleRadius", self.params.radius_);
        builder.set_uniform("rippleWidth", self.params.width_);
        builder.set_uniform("turbulence", self.params.turbulence_);
        builder.set_uniform("haloThickness", self.params.haloThickness_);
        builder.make_shader()
    }

    fn generate_drawing_shader_has_normal(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(DOUBLE_RIPPLE_NORMAL_SHADER)?;
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("centerPos1", self.params.center1_);
        builder.set_uniform("centerPos2", self.params.center2_);
        builder.set_uniform("rippleRadius", self.params.radius_);
        builder.set_uniform("rippleWidth", self.params.width_);
        builder.set_uniform("turbulence", self.params.turbulence_);
        builder.set_uniform("haloThickness", self.params.haloThickness_);
        builder.make_shader()
    }
}

// ---------------------------------------------------------------------------
// GEWaveGradientShaderMask
// ---------------------------------------------------------------------------

pub struct GEWaveGradientShaderMask {
    params: GEWaveGradientShaderMaskParams,
}

impl GEWaveGradientShaderMask {
    pub fn new(params: GEWaveGradientShaderMaskParams) -> Self {
        GEWaveGradientShaderMask { params }
    }
}

static WAVE_GRADIENT_SHADER: &str = r#"
uniform half2 iResolution;
uniform half2 waveCenter;
uniform half waveWidth;
uniform half turbulenceStrength;
uniform half blurRadius;
uniform half propagationRadius;

vec2 random2(vec2 st)
{
    // Magic constants for dot products: chosen to avoid grid artifacts and ensure good distribution
    return fract(sin(vec2(dot(st, vec2(127.1, 311.7)),
        dot(st, vec2(269.5, 183.3)))) * 43758.5453) * 2.0 - 1.0;
}

float noise(vec2 st)
{
    vec2 i = floor(st);
    vec2 f = fract(st);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(dot(random2(i), f),
            dot(random2(i + vec2(1.0, 0.0)), f - vec2(1.0, 0.0)), u.x),
        mix(dot(random2(i + vec2(0.0, 1.0)), f - vec2(0.0, 1.0)),
            dot(random2(i + vec2(1.0, 1.0)), f - vec2(1.0, 1.0)), u.x),
        u.y);
}

float fbm(vec2 st)
{
    float value = 0.0;
    float amp = 0.5;
    value += amp * noise(st);
    st *= 2.0;
    amp = 0.25; // half of origin value
    value += amp * noise(st);
    return value;
}

half4 main(vec2 fragCoord)
{
    vec2 uv = fragCoord.xy / iResolution.xy;
    
    float aspect = iResolution.x / iResolution.y;
    vec2 center = vec2(waveCenter.x * aspect, waveCenter.y);
    float currentRadius = propagationRadius;

    float turbulenceTime = currentRadius * 5.0 + sin(currentRadius * 6.28) * 2.0;
    float n1 = fbm(uv * 3.0 + vec2(turbulenceTime, 0.0));
    float n2 = fbm(uv * 3.0 + vec2(0.0, turbulenceTime));
    vec2 turbulenceOffset = vec2(n1, n2) * turbulenceStrength;

    vec2 uvWarped = uv + turbulenceOffset;
    vec2 uvCorrectedWarped = vec2(uvWarped.x * aspect, uvWarped.y);
    vec2 dirWarped = uvCorrectedWarped - center;
    float distWarped = length(dirWarped);

    float mask;
    if (waveWidth < 0.0001) {
        float outer = currentRadius + blurRadius;
        mask = 1.0 - smoothstep(currentRadius - blurRadius, outer, distWarped);
    } else {
        float inner = currentRadius - waveWidth - blurRadius;
        float outer = currentRadius + waveWidth + blurRadius;
        mask = smoothstep(inner, inner + blurRadius, distWarped)
            - smoothstep(outer - blurRadius, outer, distWarped);
    }
    return half4(mask);
}
"#;

static WAVE_GRADIENT_NORMAL_SHADER: &str = r#"
uniform half2 iResolution;
uniform half2 waveCenter;
uniform half waveWidth;
uniform half turbulenceStrength;
uniform half blurRadius;
uniform half propagationRadius;

vec2 random2(vec2 st)
{
    // Magic constants for dot products: chosen to avoid grid artifacts and ensure good distribution
    return fract(sin(vec2(dot(st, vec2(127.1, 311.7)),
        dot(st, vec2(269.5, 183.3)))) * 43758.5453) * 2.0 - 1.0;
}

float noise(vec2 st)
{
    vec2 i = floor(st);
    vec2 f = fract(st);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(dot(random2(i), f),
            dot(random2(i + vec2(1.0, 0.0)), f - vec2(1.0, 0.0)), u.x),
        mix(dot(random2(i + vec2(0.0, 1.0)), f - vec2(0.0, 1.0)),
            dot(random2(i + vec2(1.0, 1.0)), f - vec2(1.0, 1.0)), u.x),
        u.y);
}

float fbm(vec2 st)
{
    float value = 0.0;
    float amp = 0.5;
    value += amp * noise(st);
    st *= 2.0;
    amp = 0.25; // half of origin value
    value += amp * noise(st);
    return value;
}

half4 main(vec2 fragCoord)
{
    vec2 uv = fragCoord.xy / iResolution.xy;
    
    float aspect = iResolution.x / iResolution.y;
    vec2 center = vec2(waveCenter.x * aspect, waveCenter.y);
    float currentRadius = propagationRadius;

    float turbulenceTime = currentRadius * 5.0 + sin(currentRadius * 6.28) * 2.0;
    float n1 = fbm(uv * 3.0 + vec2(turbulenceTime, 0.0));
    float n2 = fbm(uv * 3.0 + vec2(0.0, turbulenceTime));
    vec2 turbulenceOffset = vec2(n1, n2) * turbulenceStrength;

    vec2 uvWarped = uv + turbulenceOffset;
    vec2 uvCorrectedWarped = vec2(uvWarped.x * aspect, uvWarped.y);
    vec2 dirWarped = uvCorrectedWarped - center;
    float distWarped = length(dirWarped);

    float mask;
    if (waveWidth < 0.0001) {
        float outer = currentRadius + blurRadius;
        mask = 1.0 - smoothstep(currentRadius - blurRadius, outer, distWarped);
    } else {
        float inner = currentRadius - waveWidth - blurRadius;
        float outer = currentRadius + waveWidth + blurRadius;
        mask = smoothstep(inner, inner + blurRadius, distWarped)
            - smoothstep(outer - blurRadius, outer, distWarped);
    }
    vec2 direction = vec2(0.0);
    if (mask > 0.001) {
        vec2 radialDir = normalize(dirWarped);
        vec2 turbulentDir = normalize(turbulenceOffset + 0.0001);
        direction = radialDir * 0.4 + turbulentDir * turbulenceStrength * 3.0;
        direction *= mask;
    }
    direction = clamp(direction, -1.0, 1.0);
    vec2 normalizedDirection = direction * 0.5 + 0.5;

    return half4(normalizedDirection, 1.0, mask);
}
"#;

impl GEShaderMask for GEWaveGradientShaderMask {
    fn generate_drawing_shader(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(WAVE_GRADIENT_SHADER)?;
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("waveCenter", self.params.center_);
        builder.set_uniform("waveWidth", self.params.width_);
        builder.set_uniform("turbulenceStrength", self.params.turbulenceStrength_);
        builder.set_uniform("blurRadius", self.params.blurRadius_);
        builder.set_uniform("propagationRadius", self.params.propagationRadius_);
        builder.make_shader()
    }

    fn generate_drawing_shader_has_normal(&self, width: f32, height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let mut builder = create_builder(WAVE_GRADIENT_NORMAL_SHADER)?;
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("waveCenter", self.params.center_);
        builder.set_uniform("waveWidth", self.params.width_);
        builder.set_uniform("turbulenceStrength", self.params.turbulenceStrength_);
        builder.set_uniform("blurRadius", self.params.blurRadius_);
        builder.set_uniform("propagationRadius", self.params.propagationRadius_);
        builder.make_shader()
    }
}

// ---------------------------------------------------------------------------
// GELinearGradientShaderMask
// ---------------------------------------------------------------------------

pub struct GELinearGradientShaderMask {
    params: GELinearGradientShaderMaskParams,
}

impl GELinearGradientShaderMask {
    pub fn new(params: GELinearGradientShaderMaskParams) -> Self {
        GELinearGradientShaderMask { params }
    }
}

static LINEAR_GRADIENT_NORMAL_SHADER: &str = r#"
const int sizeArray = 256;
uniform vec2 startPoint;
uniform vec2 endPoint;
uniform float colors[sizeArray];
uniform float positions[sizeArray];
uniform float count;

half4 main(vec2 fragCoord)
{
    vec2 uv = fragCoord.xy;
    vec2 dir = endPoint - startPoint;
    float lenSq = dot(dir, dir);
    float t = lenSq > 0.001 ? clamp(dot(uv - startPoint, dir) / lenSq, 0.0, 1.0) : 0.0;

    float color = colors[int(count)-1];
    for (int i = 0; i < sizeArray - 1; i++) {
        if (i >= int(count) - 1) break;
        if (t >= positions[i] && t < positions[i + 1]) {
            float t_linear = (t - positions[i]) / (positions[i + 1] - positions[i]);
            color = mix(colors[i], colors[i + 1], t_linear);
        }
    }
    return half4(color, color, color, color);
}
"#;

static LINEAR_GRADIENT_NON_NORMAL_SHADER: &str = r#"
const int sizeArray = 256;
uniform vec2 startPoint;
uniform vec2 endPoint;
uniform float colors[sizeArray];
uniform float positions[sizeArray];
uniform float count;

half4 main(vec2 fragCoord)
{
    vec2 uv = fragCoord.xy;
    vec2 dir = endPoint - startPoint;
    float lenSq = dot(dir, dir);
    float t = lenSq > 0.001 ? clamp(dot(uv - startPoint, dir) / lenSq, 0.0, 1.0) : 0.0;

    float color = colors[int(count)-1];
    for (int i = 0; i < sizeArray - 1; i++) {
        if (i >= int(count) - 1) break;
        if (t >= positions[i] && t < positions[i + 1]) {
            float t_linear = (t - positions[i]) / (positions[i + 1] - positions[i]);
            color = mix(colors[i], colors[i + 1], t_linear);
        }
    }
    return half4(1.0, 1.0, 1.0, color);
}
"#;

impl GEShaderMask for GELinearGradientShaderMask {
    fn generate_drawing_shader(&self, _width: f32, _height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let stops = &self.params.fractionStops;
        if stops.is_empty() {
            return None;
        }
        let last_original_color = stops.last().unwrap().0;

        const BIAS: f32 = 0.01;
        let mut expanded_stops: Vec<(f32, f32)> = Vec::new();

        // Prepend bias stop if first stop position > bias
        if let Some(first) = stops.first() {
            if first.1 > BIAS {
                expanded_stops.push((0.0, first.1 - BIAS));
            }
        }

        // Copy original stops
        for &(color, pos) in stops.iter() {
            expanded_stops.push((color, pos));
        }

        // Append bias stop if last stop position < 1.0 - bias
        if let Some(last) = stops.last() {
            if last.1 < 1.0 - BIAS {
                expanded_stops.push((0.0, last.1 + BIAS));
            }
        }

        let size_array = expanded_stops.len();
        if size_array == 0 {
            return None;
        }

        let shader_source = make_non_normal_shader_source(size_array);
        let mut builder = create_builder(&shader_source)?;

        let mut colors: Vec<f32> = Vec::with_capacity(size_array);
        let mut positions: Vec<f32> = Vec::with_capacity(size_array);
        for &(color_val, stop_val) in &expanded_stops {
            colors.push(color_val);
            positions.push(stop_val);
        }
        // Pad with zeros to match size_array if needed (though vec is exact size)
        colors.resize(size_array, 0.0);
        positions.resize(size_array, 0.0);
        let count = size_array as f32;

        builder.set_uniform("startPoint", self.params.startPosition);
        builder.set_uniform("endPoint", self.params.endPosition);
        builder.set_uniform("colors", colors);
        builder.set_uniform("positions", positions);
        builder.set_uniform("count", count);
        builder.set_uniform("lastOriginalColor", last_original_color);
        builder.make_shader()
    }

    fn generate_drawing_shader_has_normal(&self, _width: f32, _height: f32) -> Option<Arc<dyn ShaderEffect>> {
        let stops = &self.params.fractionStops;
        if stops.is_empty() {
            return None;
        }
        let last_original_color = stops.last().unwrap().0;

        const BIAS: f32 = 0.01;
        let mut expanded_stops: Vec<(f32, f32)> = Vec::new();

        if let Some(first) = stops.first() {
            if first.1 > BIAS {
                expanded_stops.push((0.0, first.1 - BIAS));
            }
        }

        for &(color, pos) in stops.iter() {
            expanded_stops.push((color, pos));
        }

        if let Some(last) = stops.last() {
            if last.1 < 1.0 - BIAS {
                expanded_stops.push((0.0, last.1 + BIAS));
            }
        }

        let size_array = expanded_stops.len();
        if size_array == 0 {
            return None;
        }

        let shader_source = make_normal_shader_source(size_array);
        let mut builder = create_builder(&shader_source)?;

        let mut colors: Vec<f32> = Vec::with_capacity(size_array);
        let mut positions: Vec<f32> = Vec::with_capacity(size_array);
        for &(color_val, stop_val) in &expanded_stops {
            colors.push(color_val);
            positions.push(stop_val);
        }
        colors.resize(size_array, 0.0);
        positions.resize(size_array, 0.0);
        let count = size_array as f32;

        builder.set_uniform("startPoint", self.params.startPosition);
        builder.set_uniform("endPoint", self.params.endPosition);
        builder.set_uniform("colors", colors);
        builder.set_uniform("positions", positions);
        builder.set_uniform("count", count);
        builder.set_uniform("lastOriginalColor", last_original_color);
        builder.make_shader()
    }
}
