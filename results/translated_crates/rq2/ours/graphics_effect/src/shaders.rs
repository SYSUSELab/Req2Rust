pub use crate::*;

// Implements concrete GEShader subclasses for shader-mode effects
// (AuroraNoise, BorderLight, ContourDiagonalFlowLight, ParticleCircularHalo, WavyRippleLight).
// Embeds GLSL shader strings from original C++ source and provides lazy compilation.

use std::sync::{Arc, Mutex};
use std::collections::VecDeque;
use crate::shader::GEShader;
use crate::params::*;
use crate::drawing::{
    Canvas, Rect, Image, RuntimeEffect, RuntimeShaderBuilder, ShaderEffect,
    Brush, SamplingOptions, TileMode, FilterMode, ImageShader,
    Matrix, ImageInfo, ColorType, AlphaType, ColorSpace, GpuContext,
};
use crate::shader_filter::{process_image, GEShaderFilter, FilterParams};
use crate::filters::GEKawaseBlurShaderFilter;

// ---------------------------------------------------------------------------
// GLSL shader strings extracted from C++ source
// ---------------------------------------------------------------------------

const AURORA_GENERATOR_PROG: &str = r#"
    uniform vec2 iResolution;
    uniform float noise;
    const float contrast = 4.64;
    const float brightness = -0.17647;
    const float downSampleFactor = 8.0;
    float SNoise(in vec3 v);
    vec4 main(vec2 fragCoord)
    {
        vec2 tileSize = iResolution.xy / downSampleFactor;
        vec2 localXY = mod(fragCoord, tileSize);
        if (floor(fragCoord.x / tileSize.x) > 0.5 || floor(fragCoord.y / tileSize.y) > 0.5) {
            return vec4(0.0);
        }
        vec2 uv = (localXY + 0.5) / tileSize;
        float aspect = iResolution.x / iResolution.y;
        vec2 p = vec2((uv.x / 0.75 - 1.0) * aspect, (uv.y * 2.0 - 1.0));
        float freqX = 2.0;
        float freqY = mix(freqX, freqX * 0.5, smoothstep(1.0, 0.0, uv.y));
        vec2 dom = vec2(p.x * freqX, p.y * freqY);
        float n = abs(SNoise(vec3(dom, noise * 3.0)));
        float alpha = clamp(1.0 - (n * contrast + brightness), 0.0, 1.0);
        return vec4(alpha);
    }

    vec3 Mod289(in vec3 x)
    {
        return x - floor(x * (1.0 / 289.0)) * 289.0;
    }

    vec4 Mod289(in vec4 x)
    {
        return x - floor(x * (1.0 / 289.0)) * 289.0;
    }

    vec4 Permute(in vec4 x)
    {
        return Mod289(((x * 34.0) + 1.0) * x);
    }

    vec4 TaylorInvSqrt(in vec4 r)
    {
        return 1.79284291400159 - 0.85373472095314 * r;
    }

    float SNoise(in vec3 v)
    {
        const vec2 c = vec2(0.16666666666667, 0.33333333333333);
        const vec4 d = vec4(0.0, 0.5, 1.0, 2.0);
        vec3 i = floor(v + dot(v, c.yyy));
        vec3 x0 = v - i + dot(i, c.xxx);
        vec3 g = step(x0.yzx, x0.xyz);
        vec3 l = 1.0 - g;
        vec3 i1 = min(g.xyz, l.zxy);
        vec3 i2 = max(g.xyz, l.zxy);
        vec3 x1 = x0 - i1 + c.xxx;
        vec3 x2 = x0 - i2 + c.yyy;
        vec3 x3 = x0 - d.yyy;
        i = Mod289(i);
        vec4 p = Permute(Permute(Permute(
            i.z + vec4(0.0, i1.z, i2.z, 1.0))
            + i.y + vec4(0.0, i1.y, i2.y, 1.0))
            + i.x + vec4(0.0, i1.x, i2.x, 1.0));
        float n = 0.142857142857;
        vec3 ns = n * d.wyz - d.xzx;
        vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
        vec4 xs = floor(j * ns.z);
        vec4 ys = floor(j - 7.0 * xs);
        vec4 x = xs *ns.x + ns.yyyy;
        vec4 y = ys *ns.x + ns.yyyy;
        vec4 h = 1.0 - abs(x) - abs(y);
        vec4 b0 = vec4(x.xy, y.xy);
        vec4 b1 = vec4(x.zw, y.zw);
        vec4 s0 = floor(b0) * 2.0 + 1.0;
        vec4 s1 = floor(b1) * 2.0 + 1.0;
        vec4 sh = -step(h, vec4(0.0));
        vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy ;
        vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww ;
        vec3 p0 = vec3(a0.xy, h.x);
        vec3 p1 = vec3(a0.zw, h.y);
        vec3 p2 = vec3(a1.xy, h.z);
        vec3 p3 = vec3(a1.zw, h.w);
        vec4 norm = TaylorInvSqrt(vec4(dot(p0, p0), dot(p1, p1), dot(p2, p2), dot(p3, p3)));
        p0 *= norm.x;
        p1 *= norm.y;
        p2 *= norm.z;
        p3 *= norm.w;
        vec4 m = max(0.6 - vec4(dot(x0, x0), dot(x1, x1), dot(x2, x2), dot(x3, x3)), 0.0);
        m = m * m;
        return 42.0 * dot(m * m, vec4(dot(p0, x0), dot(p1, x1), dot(p2, x2), dot(p3, x3)));
    }
"#;

const AURORA_VERT_BLUR_PROG: &str = r#"
    uniform shader auroraNoiseTexture;
    uniform vec2 iResolution;
    const float downSampleFactor = 8.0;
    const int sampleCount = 20;

    vec4 SampleWholeTile(vec2 fragCoord, vec2 res)
    {
        vec2 tileSize = res / downSampleFactor;
        vec2 uvInTile = fragCoord / res;
        vec2 pixel = uvInTile * (tileSize - 1.0);
        return auroraNoiseTexture.eval(pixel + 0.5);
    }

    vec4 main(vec2 fragCoord)
    {
        vec2 tileSize = iResolution.xy / downSampleFactor;
        vec2 localXY = mod(fragCoord, tileSize);
        if (floor(fragCoord.x / tileSize.x) > 0.5 || floor(fragCoord.y / tileSize.y) > 0.5) {
            return vec4(0.0);
        }
        vec2 uv = (localXY + 0.5) / tileSize;
        float dist = 1.2 - uv.y;
        float blurRadius = mix(0.0, 0.3, smoothstep(0.0, 1.2, dist));
        vec4 col = vec4(0.0);
        float totalWeight = 0.0;
        for (int i = 0; i < sampleCount; ++i) {
            float s = float(i) / float(sampleCount);
            vec2 offset = vec2(0.0, s * blurRadius);
            vec2 sampleUV = uv + offset;
            sampleUV = clamp(sampleUV, vec2(0.0), vec2(1.0));
            vec2 sampleCoord = sampleUV * iResolution.xy;
            float weight = 1.0 - abs(s);
            col += SampleWholeTile(sampleCoord, iResolution.xy) * weight;
            totalWeight += weight;
        }
        return col / totalWeight;
    }
"#;

const AURORA_UPSAMPLING_PROG: &str = r#"
    uniform shader verticalBlurTexture;
    uniform vec2 iResolution;

    const float downSampleFactor = 8.0;

    vec4 main(vec2 fragCoord)
    {
        vec2 tileSize = iResolution.xy / downSampleFactor;
        vec2 uvInTile = fragCoord / iResolution.xy;
        vec2 pixel = uvInTile * (tileSize - 1.0);
        return verticalBlurTexture.eval(pixel + 0.5);
    }
"#;

const GLOW_HALO_PROG: &str = r#"
    uniform half2 iResolution;
    uniform half2 rotationCenter;
    uniform float DOWN_SAMPLE_SCALE;

    vec4 fragColor;
    const float PI = 3.14159;
    const float PI2 = 6.28318;

    const half2 RAND2_A = half2(127.1, 1.7);
    const half2 RAND2_B = half2(269.5, 183.3);
    const float RAND2_MUL = 4258.5453123;

    half2 Random2D(half2 st)
    {
        st = half2(dot(st, RAND2_A), dot(st, RAND2_B));
        return -1.0 + 2.0 * fract(sin(st) * RAND2_MUL);
    }

    float Noise2D(half2 st)
    {
        half2 i = floor(st);
        half2 f = fract(st);
        half2 u = smoothstep(0.0, 1.0, f);
        return mix(mix(dot(Random2D(i + half2(0.0, 0.0)), f - half2(0.0, 0.0)),
                       dot(Random2D(i + half2(1.0, 0.0)), f - half2(1.0, 0.0)), u.x),
                   mix(dot(Random2D(i + half2(0.0, 1.0)), f - half2(0.0, 1.0)),
                       dot(Random2D(i + half2(1.0, 1.0)), f - half2(1.0, 1.0)), u.x),
                   u.y);
    }

    float Random1D(float x)
    {
        return fract(sin(x) * RAND2_MUL);
    }

    float Noise1D(float t)
    {
        float f = fract(t);
        float u = smoothstep(0.0, 1.0, f);
        return mix(Random1D(floor(t)), Random1D(floor(t) + 1.0), u);
    }

    float CentralAmbienceHaloBorder(half2 uv, half2 polarCoords, float radius, float animationTime,
        float rotationTimeScale, float noiseScale, float noiseDisplacement)
    {
        polarCoords.x = fract((polarCoords.x - animationTime * 4.0) - (polarCoords.y * 0.8));
        float screenNoise = Noise2D(half2(uv + (animationTime * rotationTimeScale)) * noiseScale);
        float angularRandomVal = Noise1D((polarCoords.x) * 10.0);
        angularRandomVal = mix(angularRandomVal, 0.2, smoothstep(0.5, 0.8, abs(polarCoords.x * 2.0 - 1.0)));
        radius += (screenNoise * noiseDisplacement);
        polarCoords.y -= radius;
        float thickness = mix(0.01, 0.035, angularRandomVal);
        float circleBorder = smoothstep(thickness * radius, 0.0, abs(polarCoords.y));
        circleBorder *= smoothstep(0.1, 1.0, angularRandomVal);
        circleBorder *= screenNoise * 0.5 + 0.5;
        return circleBorder;
    }

    float CentralAmbienceHaloGlow(half2 polarCoords, float animationTime, float radius, float glowRadius,
        float glowExposure)
    {
        polarCoords.x = fract(((polarCoords.x - animationTime * 4.0) - (polarCoords.y * 0.8)));
        float angularRandomVal = Noise1D(polarCoords.x * 10.);
        angularRandomVal = mix(angularRandomVal, 0.2, smoothstep(0.5, 0.8, abs(polarCoords.x * 2.0 - 1.0)));
        polarCoords.y -= radius;
        float circleBorderGlow = smoothstep(glowRadius, 0.0, abs(polarCoords.y)) * glowExposure;
        return circleBorderGlow;
    }

    float BlendScreen(float a, float b)
    {
        return a + b - a * b;
    }

    half4 BlendScreen(half4 a, half4 b)
    {
        return a + b - a * b;
    }

    vec4 main(vec2 fragCoord)
    {
        float globalRadius = 0.5 / DOWN_SAMPLE_SCALE;
        float radius = globalRadius * 2.0;
        float innerRadiusEdge = 0.5 * radius;
        float outerRadiusEdge = 1.35 * radius;
        float glowColor = 0.;
        float solidColor = 0.0;

        half2 uv = fragCoord.xy / iResolution.xy;
        uv -= rotationCenter;
        float screenRatio = iResolution.x / iResolution.y;
        half2 centeredUVs = uv * 2.0 ;
        centeredUVs.x *= screenRatio;
        half2 directionVector = centeredUVs;
        float lenDirVec = length(directionVector);
        half2 polarCoords =
            half2((atan(directionVector.y, directionVector.x) + PI) / (2.0 * PI), lenDirVec);

        if (lenDirVec > 0.5) {
            fragColor = vec4(0.);
        } else {
            float ambienceHaloBorder = CentralAmbienceHaloBorder(directionVector, polarCoords, radius * 0.82,
                globalRadius * 0.1, 1.0, 1.25, 0.05) * 2.5;
            ambienceHaloBorder = clamp(ambienceHaloBorder, 0., 1.);
            solidColor = BlendScreen(solidColor, ambienceHaloBorder);
            ambienceHaloBorder = CentralAmbienceHaloBorder(directionVector, polarCoords, radius * 0.95,
                globalRadius * 0.25, 1.0, 0.25, 0.05);
            solidColor = BlendScreen(solidColor, ambienceHaloBorder);
            ambienceHaloBorder = CentralAmbienceHaloBorder(directionVector, polarCoords, radius,
                globalRadius * 0.35, 1.0, 0.25, 0.05);
            solidColor = BlendScreen(solidColor, ambienceHaloBorder);
            float ambienceHaloGlow = CentralAmbienceHaloGlow(polarCoords, 1.0, radius * 0.83, 0.2 * radius,
                0.4);
            float glow = clamp(ambienceHaloGlow, 0., 1.);
            glowColor = BlendScreen(glowColor, glow);
        }

        fragColor = BlendScreen(half4(half3(solidColor), 0.0), half4(glowColor));
        return fragColor;
    }
"#;

const PARTICLE_HALO_PROG: &str = r#"
        uniform half2 iResolution;
        uniform half randomNoise;
        uniform half2 rotationCenter; // center of the halo rings, normalized coords (0. - 1.)
        uniform half DOWN_SAMPLE_SCALE;

        half4 fragColor;
        // ****************************** Constants ******************************
        const half WIDTH = 0.055;             // Width of the halo rings
        const half PI = 3.14159;
        const half PI2 = 6.28318;

        const half2 RAND2_A = half2(127.1, 1.7);
        const half2 RAND2_B = half2(269.5, 183.3);
        const half RAND2_MUL = 2358.5453123;

        // ****************************** Sub-functions ******************************
        half2 Random2D(half2 st)
        {
            st = half2(dot(st, RAND2_A), dot(st, RAND2_B));
            return -1.0 + 2.0 * fract(sin(st) * RAND2_MUL);
        }

        half Noise2D(half2 st)
        {
            half2 i = floor(st);
            half2 f = fract(st);
            half2 u = smoothstep(0.0, 1.0, f);
            return mix(mix(dot(Random2D(i + half2(0.0, 0.0)), f - half2(0.0, 0.0)),
                           dot(Random2D(i + half2(1.0, 0.0)), f - half2(1.0, 0.0)), u.x),
                       mix(dot(Random2D(i + half2(0.0, 1.0)), f - half2(0.0, 1.0)),
                           dot(Random2D(i + half2(1.0, 1.0)), f - half2(1.0, 1.0)), u.x),
                       u.y);
        }

        half Random1D(half x)
        {
            return fract(sin(x) * RAND2_MUL);
        }

        half Noise1D(half t)
        {
            half f = fract(t);
            half u = smoothstep(0.0, 1.0, f);
            return mix(Random1D(floor(t)), Random1D(floor(t) + 1.0), u);
        }

        half2 ShapePerturbation(half2 uv, half noiseVariation, half noiseScale, half noiseStrength)
        {
            half screenNoise = Noise2D(half2(uv.x - noiseVariation, uv.y + noiseVariation) * noiseScale);
            return uv + screenNoise * noiseStrength;
        }

        half SimpleHaloRingShape(half2 uv,  half radius, half noiseVariation, half haloThickness)
        {
            uv = ShapePerturbation(uv, noiseVariation, 1.0, radius * 0.6);
            half2 polarCoords = half2((atan(uv.y, uv.x) + PI) / (2.0 * PI), length(uv));
            polarCoords.y -= radius;
            half angularRandomVal = Noise1D((polarCoords.x) * 10.0);
            // ensure that the radial noise is seamless
            angularRandomVal = mix(angularRandomVal, 0.5, smoothstep(0.9, 1.0, abs(polarCoords.x * 2.0 - 1.0)));
            half thickness = mix(haloThickness, haloThickness * 4.0, angularRandomVal);
            half circleBorder = smoothstep(thickness, thickness * 0.2, abs(polarCoords.y));
            return clamp(circleBorder, 0.0, 1.0);
        }
        // ****************************** Main Functions ******************************
        half4 main(vec2 fragCoord)
        {
          	half globalRadius = 0.5 / DOWN_SAMPLE_SCALE;
            half radius = globalRadius * 2.;
            half innerRadiusEdge = 0.5 * radius;
            half outerRadiusEdge = 1.35 * radius;
            half haloColor = 0.;

            half2 uv = fragCoord.xy / iResolution.xy;
            half screenRatio = iResolution.x / iResolution.y;
            uv -= rotationCenter;
            half2 centeredUVs = uv * 2.0;
            centeredUVs.x *= screenRatio;
            half2 directionVector = centeredUVs;
            half lenDir = length(directionVector);
            if (lenDir > 0.5) {
                fragColor = vec4(0.);
            } else {
                half2 polarCoords =
                half2((atan(directionVector.y, directionVector.x) + PI) / (2.0 * PI), lenDir);

                if (lenDir >= innerRadiusEdge && lenDir <= outerRadiusEdge) {
                    half particleHaloColor = 0.;
                    half haloRing = SimpleHaloRingShape(directionVector, radius, randomNoise, WIDTH * radius);
                    particleHaloColor += haloRing;
                    haloColor = haloColor + particleHaloColor - haloColor * particleHaloColor;
                }
                fragColor = half4(haloColor);
            }
            return fragColor;
        }
"#;

const MAIN_SHADER_PROG: &str = r#"
        uniform half2 iResolution;
        uniform float globalRadius;   // global radius controlling the overall size of halos
        uniform half2 rotationCenter;  // center of the halo rings, normalized coords (0. - 1.)
        uniform shader particleHalo;
        uniform shader glowHalo;
        uniform float DOWN_SAMPLE_SCALE;

        vec4 fragColor;
        const int NUMBER_OF_SAMPLES = 11;  // Number of samples used for blur effects
        const float NUMBER_OF_SAMPLES_F = 11.;
        const float PI = 3.14159;
        const float PI2 = 6.28318;

        // Color stops for the color bar
        const float STOP_POS0 = 0.00;
        const float STOP_POS1 = 0.22;
        const float STOP_POS2 = 0.75;
        const float STOP_POS3 = 0.90;
        const float STOP_POS4 = 1.00;

        const half3 STOP_COLOR0 = half3(255.0, 133.0, 127.0) / 255.0;  // FF717F
        const half3 STOP_COLOR1 = half3(86.0, 146.0, 255.0) / 255.0;   // 5692FF
        const half3 STOP_COLOR2 = half3(137.0, 240.0, 255.0) / 255.0;  // 89F0FF
        const half3 STOP_COLOR3 = half3(255.0, 200.0, 161.0) / 255.0;  // FFC8A1
        const half3 STOP_COLOR4 = half3(253.0, 216.0, 98.0) / 255.0;   // FDD862

        const half2 RAND2_A = half2(127.1, 1.7);
        const half2 RAND2_B = half2(269.5, 183.3);
        const float RAND2_MUL = 4258.5453123;

        const float COS_ROT1 = 0.993482;
        const float COS_ROT2 = 0.974012;
        const float COS_ROT3 = 0.941844;
        const float COS_ROT4 = 0.897398;
        const float COS_ROT5 = 0.841254;
        const float COS_ROT6 = 0.774142;
        const float COS_ROT7 = 0.696938;
        const float COS_ROT8 = 0.610648;
        const float COS_ROT9 = 0.516397;
        const float COS_ROT10 = 0.415415;

        const float SIN_ROT1 = 0.113991;
        const float SIN_ROT2 = 0.226497;
        const float SIN_ROT3 = 0.336049;
        const float SIN_ROT4 = 0.441221;
        const float SIN_ROT5 = 0.540641;
        const float SIN_ROT6 = 0.633012;
        const float SIN_ROT7 = 0.717132;
        const float SIN_ROT8 = 0.791902;
        const float SIN_ROT9 = 0.856349;
        const float SIN_ROT10 = 0.909632;

        // ****************************** Sub-functions ******************************
        half2 Random2D(half2 st)
        {
            st = half2(dot(st, RAND2_A), dot(st, RAND2_B));
            return -1.0 + 2.0 * fract(sin(st) * RAND2_MUL);
        }

        float Noise2D(half2 st)
        {
            half2 i = floor(st);
            half2 f = fract(st);
            half2 u = smoothstep(0.0, 1.0, f);
            return mix(mix(dot(Random2D(i + half2(0.0, 0.0)), f - half2(0.0, 0.0)),
                           dot(Random2D(i + half2(1.0, 0.0)), f - half2(1.0, 0.0)), u.x),
                       mix(dot(Random2D(i + half2(0.0, 1.0)), f - half2(0.0, 1.0)),
                           dot(Random2D(i + half2(1.0, 1.0)), f - half2(1.0, 1.0)), u.x),
                       u.y);
        }

        // Simple 1D pseudo-random hash value
        float Random1(float x)
        {
            return fract(sin(x) * RAND2_MUL);
        }

        float Noise1D(float t)
        {
            float f = fract(t);
            float u = smoothstep(0.0, 1.0, f);
            return mix(Random1(floor(t)), Random1(floor(t) + 1.0), u);
        }

        // Create animated, noisy halo border lines
        float CentralAmbienceHaloBorder(half2 uv, half2 polarCoords, float radius, float animationTime,
            float rotationTimeScale, float noiseScale, float noiseDisplacement)
        {
            polarCoords.x = fract((polarCoords.x - animationTime * 4.0) - (polarCoords.y * 0.8));
            float screenNoise = Noise2D(half2(uv + (animationTime * rotationTimeScale)) * noiseScale);
            float angularRandomVal = Noise1D((polarCoords.x) * 10.0);
            angularRandomVal = mix(angularRandomVal, 0.2, smoothstep(0.5, 0.8, abs(polarCoords.x * 2.0 - 1.0)));
            radius += (screenNoise * noiseDisplacement);
            polarCoords.y -= radius;
            float thickness = mix(0.01, 0.035, angularRandomVal);
            float circleBorder = smoothstep(thickness * radius, 0.0, abs(polarCoords.y));
            circleBorder *= smoothstep(0.1, 1.0, angularRandomVal);
            circleBorder *= screenNoise * 0.5 + 0.5;
            return circleBorder;
        }

        // Create soft glow inside halo
        float CentralAmbienceHaloGlow(half2 polarCoords, float animationTime, float radius, float glowRadius,
            float glowExposure)
        {
            polarCoords.x = fract(((polarCoords.x - animationTime * 4.0) - (polarCoords.y * 0.8)));
            float angularRandomVal = Noise1D(polarCoords.x * 10.);
            angularRandomVal = mix(angularRandomVal, 0.2, smoothstep(0.5, 0.8, abs(polarCoords.x * 2.0 - 1.0)));
            polarCoords.y -= radius;
            float circleBorderGlow = smoothstep(glowRadius, 0.0, abs(polarCoords.y)) * glowExposure;
            return circleBorderGlow;
        }

        half3 GetColorFromColorbar(half2 pt, float radius)
        {
            // Map pt.x to the range [0.0, 1.0] for color interpolation
            float t = (pt.x + radius) / (2.0 * radius);
            half3 colorValue =
                step(pt.x, -radius) * STOP_COLOR0 +
                // Return the first color when pt.x is to the left of the halo
                step(STOP_POS0, t) * step(t, STOP_POS1) *
                mix(STOP_COLOR0, STOP_COLOR1,
                    (t - STOP_POS0) / (STOP_POS1 - STOP_POS0)) +  // 0.00 < t <= 0.22
                step(STOP_POS1, t) * step(t, STOP_POS2) *
                mix(STOP_COLOR1, STOP_COLOR2,
                    (t - STOP_POS1) / (STOP_POS2 - STOP_POS1)) +  // 0.22 < t <= 0.75
                step(STOP_POS2, t) * step(t, STOP_POS3) *
                mix(STOP_COLOR2, STOP_COLOR3,
                    (t - STOP_POS2) / (STOP_POS3 - STOP_POS2)) +  // 0.75 < t <= 0.90
                step(STOP_POS3, t) * step(t, STOP_POS4) *
                mix(STOP_COLOR3, STOP_COLOR4,
                    (t - STOP_POS3) / (STOP_POS4 - STOP_POS3)) +  // 0.90 < t <= 1.00
                step(STOP_POS4, t) * STOP_COLOR4;                           // t > 1.00
            return colorValue;
        }

        float BlendScreen(float a, float b)
        {
            return a + b - a * b;
        }

        half2 UV2PixelParticle(half2 rotatedDir, float DOWN_SAMPLE_SCALE, float screenRatio, half radius,
            half2 rotationCenter, half2 iRes)
        {
            half lenRotDir = length(rotatedDir);
            half cosBeta = rotatedDir.x / lenRotDir;
            half sinBeta = rotatedDir.y / lenRotDir;
            rotatedDir = half2(cosBeta, sinBeta) * lenRotDir / radius / DOWN_SAMPLE_SCALE;

            rotatedDir /= 2.0;
            rotatedDir.x /= screenRatio;
            rotatedDir += rotationCenter;
            return  rotatedDir * iRes;
        }
		
        // ****************************** Main Functions ******************************
        vec4 main(vec2 fragCoord)
        {
            float radius = globalRadius * 2.0;
            float innerRadiusEdge = 0.5 * radius;
            float outerRadiusEdge = 1.35 * radius;
            float haloColor = 0.;
            half4 glowColor = half4(0.0);

            half2 uv = fragCoord.xy / iResolution.xy;
            uv -= rotationCenter;
            float screenRatio = iResolution.x / iResolution.y;
            half2 centeredUVs = uv * 2.0 ;
            centeredUVs.x *= screenRatio;
            half2 directionVector = centeredUVs;
            float lenDirVec = length(directionVector);
            half2 polarCoords =
                half2((atan(directionVector.y, directionVector.x) + PI) / (2.0 * PI), lenDirVec);

            float colorRotScale = radius * PI * 0.5;  // Make the ring colors rotated.
            mat2 rotColorRing =
                mat2(cos(colorRotScale), -sin(colorRotScale), sin(colorRotScale), cos(colorRotScale));
            half3 colorRing = GetColorFromColorbar(directionVector * rotColorRing, radius);

            if (lenDirVec >= innerRadiusEdge && lenDirVec <= outerRadiusEdge) {
                float particleHaloColor = 0.;

                half2 rotatedDir = directionVector;
              	half2 samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                half4 samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT1, SIN_ROT1, -SIN_ROT1, COS_ROT1) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT2, SIN_ROT2, -SIN_ROT2, COS_ROT2) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT3, SIN_ROT3, -SIN_ROT3, COS_ROT3) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              	
              	rotatedDir = mat2(COS_ROT4, SIN_ROT4, -SIN_ROT4, COS_ROT4) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT5, SIN_ROT5, -SIN_ROT5, COS_ROT5) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT6, SIN_ROT6, -SIN_ROT6, COS_ROT6) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT7, SIN_ROT7, -SIN_ROT7, COS_ROT7) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT8, SIN_ROT8, -SIN_ROT8, COS_ROT8) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT9, SIN_ROT9, -SIN_ROT9, COS_ROT9) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
              	rotatedDir = mat2(COS_ROT10, SIN_ROT10, -SIN_ROT10, COS_ROT10) * directionVector;
                samplePixel = UV2PixelParticle(rotatedDir, DOWN_SAMPLE_SCALE, screenRatio, radius,
                    rotationCenter, iResolution.xy);
                samplerColor = particleHalo.eval(samplePixel);
                particleHaloColor += samplerColor.x;
              
                particleHaloColor /= NUMBER_OF_SAMPLES_F;

                haloColor = BlendScreen(haloColor, particleHaloColor);
				
              	half glowRadiusScale = 1.05;
                float angle = radius * PI;
                half2 rotatedUV = mat2(cos(angle), -sin(angle), sin(angle), cos(angle)) * centeredUVs;
                float lenRotUV = length(rotatedUV);
                float cosAlpha = rotatedUV.x / lenRotUV;
                float sinAlpha = rotatedUV.y / lenRotUV;
                rotatedUV = half2(cosAlpha, sinAlpha) * lenRotUV / radius / DOWN_SAMPLE_SCALE / glowRadiusScale;
                rotatedUV /= 2.0;
                rotatedUV.x /= screenRatio;
                rotatedUV += rotationCenter;
                
                glowColor = glowHalo.eval(rotatedUV * iResolution.xy);
                glowColor.rgb *= colorRing;
            }
            fragColor = half4(clamp(haloColor, 0.0, 1.0));
            fragColor.xyz *= colorRing;
            fragColor = fragColor + glowColor - fragColor * glowColor;
            return fragColor;
        }
"#;

const BORDER_LIGHT_PROG: &str = r#"
    uniform half2 iResolution;
    uniform half3 lightPosition;
    uniform half4 lightColor;
    uniform half lightIntensity;
    uniform half lightWidth;
    uniform half3 borderLightRotationAngle;
    uniform half cornerRadius;

    half sdRoundedBox(half2 p, half2 b, half r)
    {
        half2 q = abs(p) - b + r;
        return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
    }

    half2 sdRoundedBoxGradient(half2 p, half2 b, half r)
    {
        half2 signs = half2(p.x >= 0.0 ? 1.0 : -1.0, p.y >= 0.0 ? 1.0 : -1.0);
        half2 q = abs(p) - b + r;
        half2 nor = (q.y > q.x) ? half2(0.0, 1.0) : half2(1.0, 0.0);
        nor = (q.x > 0.0 && q.y > 0.0) ? normalize(q) : nor;
        return signs * nor;
    }

    half4 shinningEffect(in half3 fragPos, in half3 normal, in half3 lightPos, in half3 viewPos,
        in half4 specularColor, in half shinning)
    {
        half3 lightDir = normalize(lightPos - fragPos);
        half3 viewDir = normalize(viewPos - fragPos);
        half3 halfwayDir = normalize(lightDir + viewDir);
        half4 specularC = specularColor * pow(max(dot(normal, halfwayDir), 0.), shinning);
        return specularC;
    }

    half4 createBoundNormal(half2 pos)
    {
        half2 halfWH = half2(iResolution.x, iResolution.y) / iResolution.y;
        half r = min(cornerRadius / iResolution.y * 2.0, min(halfWH.x, halfWH.y));
        half dist = sdRoundedBox(pos, halfWH, r);
        half thickness = min(lightWidth, cornerRadius) / iResolution.y;
        if (dist >= 0.0 || dist <= -thickness) {
            return half4(0.0, 0.0, 1.0, -1.0);
        }
        half R = thickness * 9.0;
        half sinTheta = abs(dist) / R;
        half normalZ = sqrt(1.0 - sinTheta * sinTheta);
        half2 normalXY = sdRoundedBoxGradient(pos, halfWH, r) * sinTheta;
        return half4(normalXY, normalZ, dist / thickness + 1.0);
    }

    half4 RoundedBoxShinning(half2 uv, half4 specularColor, half shinning, half3 lightPos,
        half3 viewPos, mat3 rotM)
    {
        half3 fragPos = half3(uv, 0.0);
        half4 normal = createBoundNormal(uv);
        if (normal.w < 0.0) {
            return half4(0.0);
        }
        half3 fragNormal = rotM * normal.xyz;
        half4 shinningColor = shinningEffect(fragPos, fragNormal, lightPos, viewPos, specularColor, shinning);
        shinningColor *= smoothstep(0.0, 0.1, normal.w);
        return shinningColor;
    }

    mat3 GetRotationMatrix(half3 rotAngle)
    {
        rotAngle *= 3.1415926 / 180.0;
        mat3 Rx = mat3 (1.0, 0.0, 0.0,
                        0.0, cos(rotAngle.x), -sin(rotAngle.x),
                        0.0, sin(rotAngle.x), cos(rotAngle.x));
        mat3 Ry = mat3 (cos(rotAngle.y), 0.0, sin(rotAngle.y),
                        0.0, 1.0, 0.0,
                        -sin(rotAngle.y), 0.0, cos(rotAngle.y));
        mat3 Rz = mat3 (cos(rotAngle.z), -sin(rotAngle.z), 0.0,
                        sin(rotAngle.z), cos(rotAngle.z), 0.0,
                        0.0, 0.0, 1.0);
        return Rz * Ry * Rx;
    }

    half4 main(vec2 fragCoord)
    {
        half2 uv = fragCoord / iResolution.xy;
        uv = uv + uv - 1.0;
        half screenRatio = iResolution.x / iResolution.y;
        uv.x *= screenRatio;

        half4 shinningColor = half4(0.0);
        half3 lightPos = half3(lightPosition.x * screenRatio, lightPosition.y, lightPosition.z);

        if (dot(borderLightRotationAngle, borderLightRotationAngle) < 0.01) {
            half r = min(cornerRadius * 2.0, min(iResolution.x, iResolution.y));
            half2 q = abs(fragCoord + fragCoord - iResolution.xy) - iResolution.xy + r;
            half dist = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
            half normalizedDist = dist / (lightWidth + 0.001) + 1.0;
            shinningColor = (normalizedDist > 0.0 && normalizedDist < 1.0)
                ? lightColor * pow(max(normalize(lightPos - half3(uv, 0.0)).z, 0.0), 16.0) : half4(0.0);
            shinningColor *= smoothstep(0.0, 0.1, normalizedDist);
        } else {
            mat3 rotM = GetRotationMatrix(borderLightRotationAngle);
            half4 specularColor = lightColor;
            half shinning = 16.0;
            half3 viewPos = lightPos;
            shinningColor = RoundedBoxShinning(uv, specularColor, shinning, lightPos, viewPos, rotM);
        }

        return half4(shinningColor.xyz * lightColor.w, shinningColor.w) * clamp(lightIntensity, 0.0, 1.0);
    }
"#;

const WAVY_PROG: &str = r#"
    uniform vec2 iResolution;
    uniform vec2 center;
    uniform float radius;
    uniform float thickness;
    const float noiseScale = 0.3;
    const float waveScale  = 0.5;
    const float freqX = 4.0;
    const float freqY = 6.0;
    const float freqDiag = 8.0;
    float shapeSDF(vec2 p, float radius)
    {
        float dist = length(p);
        float noise = 0.0;
        noise += sin(p.x * freqX) * 0.25;
        noise += sin(p.y * freqY) * 0.35;
        noise += sin((p.x + p.y) * freqDiag) * 0.1;
        float distortedDist = dist + noise * noiseScale;
        float attenuation = waveScale / (1.0 + distortedDist * 5.0);
        float wave = sin(distortedDist * 30.0) * attenuation;
        return distortedDist - radius + wave * 0.05;
    }
    vec4 main(vec2 fragCoord)
    {
        vec2 uv = fragCoord.xy / iResolution.xy;
        float aspect = iResolution.x / iResolution.y;
        vec3 color = vec3(0.0);
        vec2 p = uv * 2.0 - 1.0;
        p.x *= aspect;
        vec2 c = center * 2.0 - 1.0;
        c.x *= aspect;
        vec2 delta = p - c;
        float dist0 = length(c - vec2(-aspect, -1.0));
        float dist1 = length(c - vec2(-aspect,  1.0));
        float dist2 = length(c - vec2(aspect, -1.0));
        float dist3 = length(c - vec2(aspect,  1.0));
        float maxRadius = thickness + max(max(dist0, dist1), max(dist2, dist3));
        float currentRadius = maxRadius * radius;
        float d = abs(shapeSDF(delta, currentRadius));
        float mask = smoothstep(thickness, 0.0, d);
        vec3 baseColor = vec3(0.8, 0.5, 1.0);
        color = baseColor * mask;
        return vec4(color, mask);
    }
"#;

// Minimal stubs for contour flow light shaders (complex; full GPU not available)
const FLOW_LIGHT_PROG: &str = r#"
    uniform shader precalculationImage;
    // (placeholder)
    vec4 main(vec2 fragCoord) { return vec4(0.0); }
"#;

const PRECALCULATION_PROG: &str = r#"
    // (placeholder)
    vec4 main(vec2 fragCoord) { return vec4(0.0); }
"#;

const BLEND_PROG: &str = r#"
    uniform shader precalculationImage;
    uniform shader image1;
    uniform shader image2;
    uniform float weight1;
    uniform float weight2;
    uniform float blurRadius;
    float DecodeFloat(vec2 rg)
    {
        return rg.x + rg.y / 255.0; // 255.0 = maximum value representable in 8-bit channel
    }
    vec4 main(vec2 fragCoord)
    {
        float sdf = DecodeFloat(precalculationImage.eval(fragCoord).rg);
        vec4 c1 = image1.eval(fragCoord).rgba;
        vec4 c2 = image2.eval(fragCoord).rgba;
        float totalWeight = (weight1 + weight2 < 1e-5) ? 1.0 : weight1 + weight2;
        float contourWeight = exp(-sdf * 20.0); // 20.0: the greater, the thinner core
        contourWeight *= blurRadius / 50.0; // 50.0: default blur radius
        if (precalculationImage.eval(fragCoord).a < 0.5) { // 0.5: discard the transparent pixels
            contourWeight = 0.0;
        }
        return c1 + c2 * weight2 * weight2 / (totalWeight * weight1) * contourWeight;
    }
"#;

// ---------------------------------------------------------------------------
// Helper: lazily create a RuntimeShaderBuilder from a GLSL string
// ---------------------------------------------------------------------------

fn create_shader_builder(sksl: &str) -> Option<Arc<RuntimeShaderBuilder>> {
    // TODO: Replace with real OHOS RuntimeEffect compilation when drawing backend is integrated.
    RuntimeEffect::make_for_shader(sksl).ok().map(|eff| Arc::new(RuntimeShaderBuilder::new(eff)))
}

// ---------------------------------------------------------------------------
// GEAuroraNoiseShader
// ---------------------------------------------------------------------------

pub struct GEAuroraNoiseShader {
    params: GEAuroraNoiseShaderParams,
    builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
    vertical_blur_builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
    up_sampling_builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
    noise_img: Mutex<Option<Arc<Image>>>,
    vertical_blur_img: Mutex<Option<Arc<Image>>>,
    canvas_info: CanvasInfo,
    support_headroom: f32,
    hash: Mutex<u32>,
}

impl GEAuroraNoiseShader {
    pub fn new(params: GEAuroraNoiseShaderParams) -> Self {
        GEAuroraNoiseShader {
            params,
            canvas_info: CanvasInfo::default(),
            support_headroom: 0.0,
            hash: Mutex::new(0),
            builder: Mutex::new(None),
            vertical_blur_builder: Mutex::new(None),
            up_sampling_builder: Mutex::new(None),
            noise_img: Mutex::new(None),
            vertical_blur_img: Mutex::new(None),
        }
    }

    fn get_aurora_noise_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(AURORA_GENERATOR_PROG);
        }
        guard.clone()
    }

    fn get_aurora_noise_vertical_blur_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.vertical_blur_builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(AURORA_VERT_BLUR_PROG);
        }
        guard.clone()
    }

    fn get_aurora_noise_up_sampling_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.up_sampling_builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(AURORA_UPSAMPLING_PROG);
        }
        guard.clone()
    }

    fn make_aurora_noise_generator_shader(
        &self,
        canvas: &Canvas,
        width: f32,
        height: f32,
    ) -> Option<Arc<Image>> {
        let builder = self.get_aurora_noise_builder()?;
        let mut builder = (*builder).clone();
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("noise", self.params.noise_);
        let info = ImageInfo { width: width as u32, height: height as u32, color_type: ColorType::RGBA_8888, alpha_type: AlphaType::Opaque, color_space: ColorSpace::Default };
        builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &info, false)
    }

    fn make_aurora_noise_vertical_blur_shader(
        &self,
        canvas: &Canvas,
        width: f32,
        height: f32,
    ) -> Option<Arc<Image>> {
        let noise_img = self.noise_img.lock().unwrap().clone()?;
        let builder = self.get_aurora_noise_vertical_blur_builder()?;
        let mut builder = (*builder).clone();
        let matrix = crate::drawing::Matrix::identity();
        let noise_shader = ImageShader::new_with_options(noise_img, TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;
        builder.set_child("auroraNoiseTexture", noise_shader);
        builder.set_uniform("iResolution", (width, height));
        let info = ImageInfo { width: width as u32, height: height as u32, color_type: ColorType::RGBA_8888, alpha_type: AlphaType::Opaque, color_space: ColorSpace::Default };
        builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &info, false)
    }

    fn make_aurora_noise_shader(&self, rect: Rect) -> Option<Arc<dyn ShaderEffect>> {
        let vertical_blur_img = self.vertical_blur_img.lock().unwrap().clone()?;
        let width = rect.width();
        let height = rect.height();
        let matrix = crate::drawing::Matrix::identity();
        let vertical_blur_shader = ImageShader::new_with_options(
            vertical_blur_img,
            TileMode::Clamp,
            TileMode::Clamp,
            Some(&matrix),
            Some(SamplingOptions::new(FilterMode::Linear)),
        )?;
        let builder = self.get_aurora_noise_up_sampling_builder()?;
        let mut builder = (*builder).clone();
        builder.set_child("verticalBlurTexture", vertical_blur_shader);
        builder.set_uniform("iResolution", (width, height));
        builder.make_shader()
    }
}

impl GEShader for GEAuroraNoiseShader {
    fn make_drawing_shader(&self, rect: Rect, _progress: f32) -> Option<Arc<dyn ShaderEffect>> {
        self.make_aurora_noise_shader(rect)
    }

    fn draw_shader(&self, canvas: &Canvas, rect: Rect) {
        self.preprocess(canvas, rect);
        if let Some(shader) = self.make_aurora_noise_shader(rect) {
            let mut brush = Brush::new();
            brush.set_shader_effect(Some(shader));
            canvas.attach_brush(&brush);
            canvas.draw_rect(rect);
            canvas.detach_brush();
        }
    }

    fn preprocess(&self, canvas: &Canvas, rect: Rect) {
        let width = rect.width();
        let height = rect.height();
        // Generate noise image (pass canvas for GPU context)
        if let Some(img) = self.make_aurora_noise_generator_shader(canvas, width, height) {
            *self.noise_img.lock().unwrap() = Some(img);
            // Generate vertical blur image
            if let Some(blur_img) = self.make_aurora_noise_vertical_blur_shader(canvas, width, height) {
                *self.vertical_blur_img.lock().unwrap() = Some(blur_img);
            }
        }
    }

    fn hash(&self) -> u32 {
        *self.hash.lock().unwrap()
    }
}

// ---------------------------------------------------------------------------
// GEParticleCircularHaloShader
// ---------------------------------------------------------------------------

struct CacheDataType {
    cache_img: Option<Arc<Image>>,
}

pub struct GEParticleCircularHaloShader {
    params: GEParticleCircularHaloShaderParams,
    particle_halo_img: Mutex<Option<Arc<Image>>>,
    cache_any: Mutex<Option<CacheDataType>>,
    last_center_x: Mutex<f32>,
    last_center_y: Mutex<f32>,
    glow_halo_builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
    particle_halo_builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
    builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
}

impl GEParticleCircularHaloShader {
    pub fn new(params: GEParticleCircularHaloShaderParams) -> Self {
        GEParticleCircularHaloShader {
            params,
            particle_halo_img: Mutex::new(None),
            cache_any: Mutex::new(None),
            last_center_x: Mutex::new(0.0),
            last_center_y: Mutex::new(0.0),
            glow_halo_builder: Mutex::new(None),
            particle_halo_builder: Mutex::new(None),
            builder: Mutex::new(None),
        }
    }

    fn get_glow_halo_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.glow_halo_builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(GLOW_HALO_PROG);
        }
        guard.clone()
    }

    fn get_particle_halo_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.particle_halo_builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(PARTICLE_HALO_PROG);
        }
        guard.clone()
    }

    fn get_main_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(MAIN_SHADER_PROG);
        }
        guard.clone()
    }

    fn make_glow_halo_shader(&self, canvas: &Canvas, width: f32, height: f32) -> Option<Arc<Image>> {
        let builder = self.get_glow_halo_builder()?;
        let mut builder = (*builder).clone();
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("rotationCenter", self.params.center_);
        builder.set_uniform("DOWN_SAMPLE_SCALE", 4.0f32);
        let info = ImageInfo { width: width as u32, height: height as u32, color_type: ColorType::RGBA_8888, alpha_type: AlphaType::Opaque, color_space: ColorSpace::Default };
        builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &info, false)
    }

    fn make_particle_halo_shader(&self, canvas: &Canvas, width: f32, height: f32) -> Option<Arc<Image>> {
        let builder = self.get_particle_halo_builder()?;
        let mut builder = (*builder).clone();
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("rotationCenter", self.params.center_);
        builder.set_uniform("randomNoise", self.params.noise_);
        builder.set_uniform("DOWN_SAMPLE_SCALE", 4.0f32);
        let info = ImageInfo { width: width as u32, height: height as u32, color_type: ColorType::RGBA_8888, alpha_type: AlphaType::Opaque, color_space: ColorSpace::Default };
        builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &info, false)
    }

    fn make_particle_circular_halo_shader(&self, rect: Rect) -> Option<Arc<dyn ShaderEffect>> {
        let particle_img = self.particle_halo_img.lock().unwrap().clone()?;
        let cache = self.cache_any.lock().unwrap();
        let cache_data = cache.as_ref()?;
        let precalc_img = cache_data.cache_img.clone()?;

        let width = rect.width();
        let height = rect.height();
        let matrix = crate::drawing::Matrix::identity();
        let precalc_shader = ImageShader::new_with_options(precalc_img, TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;
        let particle_shader = ImageShader::new_with_options(particle_img, TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;

        let builder = self.get_main_builder()?;
        let mut builder = (*builder).clone();
        builder.set_child("glowHalo", precalc_shader);
        builder.set_child("particleHalo", particle_shader);
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("globalRadius", self.params.radius_);
        builder.set_uniform("rotationCenter", self.params.center_);
        builder.set_uniform("DOWN_SAMPLE_SCALE", 4.0f32);
        builder.make_shader()
    }
}

impl GEShader for GEParticleCircularHaloShader {
    fn make_drawing_shader(&self, rect: Rect, _progress: f32) -> Option<Arc<dyn ShaderEffect>> {
        self.make_particle_circular_halo_shader(rect)
    }

    fn draw_shader(&self, canvas: &Canvas, rect: Rect) {
        self.preprocess(canvas, rect);
        if let Some(shader) = self.make_particle_circular_halo_shader(rect) {
            let mut brush = Brush::new();
            brush.set_shader_effect(Some(shader));
            canvas.attach_brush(&brush);
            canvas.draw_rect(rect);
            canvas.detach_brush();
        }
    }

    fn preprocess(&self, canvas: &Canvas, rect: Rect) {
        let width = rect.width();
        let height = rect.height();
        // Generate particle halo image
        // Unconditional assignment, matching C++ behavior where failed generation
        // clears the cached image (nullptr).
        *self.particle_halo_img.lock().unwrap() = self.make_particle_halo_shader(canvas, width, height);
        // Regenerate cache if center changed
        let cur_x = self.params.center_.0;
        let cur_y = self.params.center_.1;
        let need_regen = {
            let lx = *self.last_center_x.lock().unwrap();
            let ly = *self.last_center_y.lock().unwrap();
            lx != cur_x || ly != cur_y
        };
        if need_regen || self.cache_any.lock().unwrap().is_none() {
            if let Some(cache_img) = self.make_glow_halo_shader(canvas, width, height) {
                *self.cache_any.lock().unwrap() = Some(CacheDataType {
                    cache_img: Some(cache_img),
                });
            }
            *self.last_center_x.lock().unwrap() = cur_x;
            *self.last_center_y.lock().unwrap() = cur_y;
        }
    }

    fn hash(&self) -> u32 {
        0
    }
}

// ---------------------------------------------------------------------------
// GEBorderLightShader
// ---------------------------------------------------------------------------

pub struct GEBorderLightShader {
    params: GEBorderLightShaderParams,
    builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
}

impl GEBorderLightShader {
    pub fn new(params: GEBorderLightShaderParams) -> Self {
        GEBorderLightShader {
            params,
            builder: Mutex::new(None),
        }
    }

    fn get_border_light_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(BORDER_LIGHT_PROG);
        }
        guard.clone()
    }

    fn make_border_light_shader(&self, rect: Rect) -> Option<Arc<dyn ShaderEffect>> {
        let builder = self.get_border_light_builder()?;
        let mut builder = (*builder).clone();
        let width = rect.width();
        let height = rect.height();
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform(
            "lightPosition",
            (self.params.position.x, self.params.position.y, self.params.position.z),
        );
        builder.set_uniform(
            "lightColor",
            (
                self.params.color.x,
                self.params.color.y,
                self.params.color.z,
                self.params.color.w,
            ),
        );
        builder.set_uniform("lightIntensity", self.params.intensity);
        builder.set_uniform("lightWidth", self.params.width);
        builder.set_uniform(
            "borderLightRotationAngle",
            (
                self.params.rotationAngle.x,
                self.params.rotationAngle.y,
                self.params.rotationAngle.z,
            ),
        );
        builder.set_uniform("cornerRadius", self.params.cornerRadius);
        builder.make_shader()
    }
}

impl GEShader for GEBorderLightShader {
    fn make_drawing_shader(&self, rect: Rect, _progress: f32) -> Option<Arc<dyn ShaderEffect>> {
        self.make_border_light_shader(rect)
    }

    fn hash(&self) -> u32 {
        0
    }
}

// ---------------------------------------------------------------------------
// GEWavyRippleLightShader
// ---------------------------------------------------------------------------

pub struct GEWavyRippleLightShader {
    params: GEWavyRippleLightShaderParams,
    builder: Mutex<Option<Arc<RuntimeShaderBuilder>>>,
}

impl GEWavyRippleLightShader {
    pub fn new(params: GEWavyRippleLightShaderParams) -> Self {
        GEWavyRippleLightShader {
            params,
            builder: Mutex::new(None),
        }
    }

    fn get_wavy_ripple_light_builder(&self) -> Option<Arc<RuntimeShaderBuilder>> {
        let mut guard = self.builder.lock().unwrap();
        if guard.is_none() {
            *guard = create_shader_builder(WAVY_PROG);
        }
        guard.clone()
    }

    fn make_wavy_ripple_light_shader(&self, rect: Rect) -> Option<Arc<dyn ShaderEffect>> {
        let builder = self.get_wavy_ripple_light_builder()?;
        let mut builder = (*builder).clone();
        let width = rect.width();
        let height = rect.height();
        builder.set_uniform("iResolution", (width, height));
        builder.set_uniform("center", self.params.center_);
        builder.set_uniform("radius", self.params.radius_.max(0.0f32));
        builder.set_uniform("thickness", self.params.thickness_.max(0.01f32));
        builder.make_shader()
    }
}

impl GEShader for GEWavyRippleLightShader {
    fn make_drawing_shader(&self, rect: Rect, _progress: f32) -> Option<Arc<dyn ShaderEffect>> {
        self.make_wavy_ripple_light_shader(rect)
    }

    fn draw_shader(&self, canvas: &Canvas, rect: Rect) {
        self.preprocess(canvas, rect);
        if let Some(shader) = self.make_wavy_ripple_light_shader(rect) {
            let mut brush = Brush::new();
            brush.set_shader_effect(Some(shader));
            canvas.attach_brush(&brush);
            canvas.draw_rect(rect);
            canvas.detach_brush();
        }
    }

    fn hash(&self) -> u32 {
        0
    }
}

// ---------------------------------------------------------------------------
// GEContourDiagonalFlowLightShader
// ---------------------------------------------------------------------------

pub struct GEContourDiagonalFlowLightShader {
    params: GEContentDiagonalFlowLightShaderParams,
    control_points_: Mutex<Vec<f32>>,
    point_cnt_: usize,
    curves_in_grid_: Mutex<Vec<(Vec<f32>, [f32;4])>>,
    segment_index_: Mutex<Vec<Vec<f32>>>,
    num_curves_: usize,
    capacity_: usize,
    precalculate_img_: Mutex<Option<Arc<Image>>>,
}

impl GEContourDiagonalFlowLightShader {
    pub fn new(params: GEContentDiagonalFlowLightShaderParams) -> Self {
        let contour_len = params.contour_.len();
        let point_cnt = 4; // default cubic Bezier control point count
        let num_curves = if point_cnt > 0 && contour_len >= point_cnt {
            contour_len / point_cnt
        } else {
            0
        };
        let mut control_pts = Vec::with_capacity(contour_len * 2);
        for (x, y) in &params.contour_ {
            control_pts.push(*x);
            control_pts.push(*y);
        }
        GEContourDiagonalFlowLightShader {
            params,
            control_points_: Mutex::new(control_pts),
            point_cnt_: point_cnt,
            curves_in_grid_: Mutex::new(Vec::new()),
            segment_index_: Mutex::new(Vec::new()),
            num_curves_: num_curves,
            capacity_: 16,
            precalculate_img_: Mutex::new(None),
        }
    }

    /// Compute bounding box for the i-th curve with NDC-to-pixel mapping.
    pub(crate) fn compute_curve_bounding_box(width: f32, height: f32, max_thickness: f32, control_points: &[f32], point_cnt: usize, index: usize) -> [f32;4] {
        let start = index * point_cnt * 2;
        let end = std::cmp::min(start + point_cnt * 2, control_points.len());
        if start >= end {
            return [0.0, 0.0, 0.0, 0.0];
        }
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for i in (start..end).step_by(2) {
            let x = control_points[i];
            let y = control_points[i+1];
            if x < min_x { min_x = x; }
            if x > max_x { max_x = x; }
            if y < min_y { min_y = y; }
            if y > max_y { max_y = y; }
        }
        // apply thickness in NDC space
        min_x -= max_thickness;
        max_x += max_thickness;
        min_y -= max_thickness;
        max_y += max_thickness;
        // NDC to pixel mapping (matching C++ ComputeCurveBoundingBox)
        let aspect = width / if height < 1.0 { 1.0 } else { height };
        min_x = ((min_x / aspect + 1.0) / 2.0 * width).floor();
        max_x = ((max_x / aspect + 1.0) / 2.0 * width).ceil();
        min_y = ((min_y + 1.0) / 2.0 * height).floor();
        max_y = ((max_y + 1.0) / 2.0 * height).ceil();
        // clamp to pixel bounds
        min_x = min_x.max(0.0).min(width);
        max_x = max_x.max(0.0).min(width);
        min_y = min_y.max(0.0).min(height);
        max_y = max_y.max(0.0).min(height);
        [min_x, min_y, max_x, max_y]
    }

    /// Pre-compute bounding boxes for all curves.
    pub(crate) fn compute_all_curve_bounding_boxes(width: f32, height: f32, control_points: &[f32], point_cnt: usize, num_curves: usize, max_thickness: f32) -> Vec<[f32;4]> {
        let mut boxes = Vec::with_capacity(num_curves);
        for i in 0..num_curves {
            boxes.push(Self::compute_curve_bounding_box(width, height, max_thickness, control_points, point_cnt, i));
        }
        boxes
    }

    /// Recursive quadtree partitioning of the curves into grid cells.
    fn auto_grid_partition(&self, width: f32, height: f32, max_thickness: f32) {
        let control_points = self.control_points_.lock().unwrap();
        let num_curves = self.num_curves_;
        if num_curves == 0 {
            return;
        }
        let bboxes = Self::compute_all_curve_bounding_boxes(width, height, &control_points, self.point_cnt_, num_curves, max_thickness);
        drop(control_points);

        // Work queue for quadtree cells: (x0,y0,x1,y1, list of curve indices)
        let mut queue: VecDeque<(f32, f32, f32, f32, Vec<usize>)> = VecDeque::new();
        queue.push_back((0.0, 0.0, width, height, (0..num_curves).collect()));

        let mut segment_index: Vec<Vec<usize>> = Vec::new();
        let capacity = self.capacity_;
        const MIN_GRID_SIZE: f32 = 32.0;

        while let Some((x0, y0, x1, y1, curve_indices)) = queue.pop_front() {
            if curve_indices.len() <= capacity || (x1 - x0) <= MIN_GRID_SIZE && (y1 - y0) <= MIN_GRID_SIZE {
                // C++ ProcessFinalGrid: if grid small and curves exceed capacity, select top curves
                let mut final_indices = curve_indices;
                if final_indices.len() > capacity && (x1 - x0) <= MIN_GRID_SIZE && (y1 - y0) <= MIN_GRID_SIZE {
                    final_indices = Self::select_top_curves(&final_indices, &bboxes, capacity);
                }
                segment_index.push(final_indices);
                continue;
            }
            let mid_x = (x0 + x1) / 2.0;
            let mid_y = (y0 + y1) / 2.0;
            let children: [(f32, f32, f32, f32); 4] = [
                (x0, y0, mid_x, mid_y),
                (mid_x, y0, x1, mid_y),
                (x0, mid_y, mid_x, y1),
                (mid_x, mid_y, x1, y1),
            ];
            for (cx0, cy0, cx1, cy1) in &children {
                let mut child_indices = Vec::new();
                for &idx in &curve_indices {
                    let bbox = bboxes[idx];
                    if bbox[2] > *cx0 && bbox[0] < *cx1 && bbox[3] > *cy0 && bbox[1] < *cy1 {
                        child_indices.push(idx);
                    }
                }
                if !child_indices.is_empty() {
                    queue.push_back((*cx0, *cy0, *cx1, *cy1, child_indices));
                }
            }
        }
        // Convert indices + write per-grid control point / bbox storage as C++ curvesInGrid_
        {
            let cpts = self.control_points_.lock().unwrap();
            let mut curves_in_grid = Vec::new();
            for indices in &segment_index {
                let mut grid_curves = Vec::new();
                for &idx in indices {
                    let start = idx * self.point_cnt_ * 2;
                    let end = std::cmp::min(start + self.point_cnt_ * 2, cpts.len());
                    grid_curves.extend_from_slice(&cpts[start..end]);
                }
                let grid_bbox = indices.iter().fold([width, 0.0, height, 0.0], |acc, &idx| {
                    let b = bboxes[idx];
                    [acc[0].min(b[0]), acc[1].max(b[1]), acc[2].min(b[2]), acc[3].max(b[3])]
                });
                curves_in_grid.push((grid_curves, grid_bbox));
            }
            *self.curves_in_grid_.lock().unwrap() = curves_in_grid;
        }
        // Store segment indices as Vec<f32>
        *self.segment_index_.lock().unwrap() = segment_index.into_iter().map(|v| v.into_iter().map(|i| i as f32).collect()).collect();
    }

    fn select_top_curves(indices: &[usize], bboxes: &[[f32;4]], top_k: usize) -> Vec<usize> {
        if indices.len() <= top_k {
            return indices.to_vec();
        }
        // C++ SelectTopCurves: compute IoU (overlap area / curve area) for each curve against the grid bbox
        // and partial_sort by descending IoU, taking top_k.
        // For simplicity, we compute the grid bbox as the bounding box of all curve bboxes in indices.
        let grid_bbox = indices.iter().fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN], |acc, &idx| {
            let b = bboxes[idx];
            [acc[0].min(b[0]), acc[1].max(b[1]), acc[2].min(b[2]), acc[3].max(b[3])]
        });
        let mut scored: Vec<(f32, usize)> = indices.iter().map(|&idx| {
            let b = bboxes[idx];
            // BBoxOverLap: overlap area / area of curve bbox
            let overlap_x = grid_bbox[1].min(b[1]) - grid_bbox[0].max(b[0]);
            let overlap_y = grid_bbox[3].min(b[3]) - grid_bbox[2].max(b[2]);
            let overlap_area = if overlap_x > 0.0 && overlap_y > 0.0 { overlap_x * overlap_y } else { 0.0 };
            let curve_area = (b[1] - b[0]) * (b[3] - b[2]);
            let iou = if curve_area > 0.001 { overlap_area / curve_area } else { 0.001 };
            (iou, idx)
        }).collect();
        // partial sort descending by iou, take top_k
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(top_k);
        scored.into_iter().map(|(_, idx)| idx).collect()
    }

    /// Main entry point: partition the space and store pre-calculation data.
    fn auto_partition_cal(&self, canvas: &Canvas, rect: Rect) {
        let width = rect.width();
        let height = rect.height();
        let blur_radius_bound = if self.params.radius_ <= 0.0 && height > 0.0 {
            0.05
        } else {
            2.0 * self.params.radius_ / if height == 0.0 { 1.0 } else { height } + 0.05
        };
        self.auto_grid_partition(width, height, blur_radius_bound);

        // Create offscreen surface and canvas for pre-calculation drawing (mirror C++ CreateSurfaceAndCanvas)
        let offscreen_surface = canvas.get_surface().and_then(|s| s.make_surface(width as u32, height as u32));
        let offscreen_canvas = offscreen_surface.as_ref().and_then(|s| s.get_canvas());
        if offscreen_surface.is_none() || offscreen_canvas.is_none() {
            *self.precalculate_img_.lock().unwrap() = None;
            return;
        }
        let offscreen_canvas = offscreen_canvas.unwrap();
        // Draw all pre-calculate regions on the offscreen canvas
        let grid_count = self.curves_in_grid_.lock().unwrap().len();
        for i in 0..grid_count {
            let area = {
                let curves = self.curves_in_grid_.lock().unwrap();
                if i < curves.len() && !curves[i].0.is_empty() {
                    Some(curves[i].1)
                } else {
                    None
                }
            };
            if let Some(bbox) = area {
                let rect_n = Rect { left: bbox[0], top: bbox[2], right: bbox[1], bottom: bbox[3] };
                self.precalculate_region(&offscreen_canvas, i, rect, rect_n);
            }
        }
        // Snapshot the offscreen surface to obtain the pre-calculation image
        let snapshot = offscreen_surface.as_ref().and_then(|s| s.get_image_snapshot());
        *self.precalculate_img_.lock().unwrap() = snapshot;
    }

    fn precalculate_region(&self, canvas: &Canvas, grid_index: usize, whole_rect: Rect, rect: Rect) {
        // C++ PreCalculateRegion: resize per-grid arrays, set uniforms, make_shader, draw rect.
        let curve_value_count = 6;
        let max_curves = 16; // MAX_CURVES_PER_GRID
        {
            let mut curves_in_grid = self.curves_in_grid_.lock().unwrap();
            if grid_index >= curves_in_grid.len() {
                return;
            }
            curves_in_grid[grid_index].0.resize(max_curves * curve_value_count, -2.0);
        }
        {
            let mut segment_index = self.segment_index_.lock().unwrap();
            if grid_index < segment_index.len() {
                segment_index[grid_index].resize(max_curves, 0.0);
            }
        }
        let builder = create_shader_builder(PRECALCULATION_PROG);
        if let Some(builder) = builder {
            let mut builder = (*builder).clone();
            builder.set_uniform("iResolution", (whole_rect.width(), whole_rect.height()));
            builder.set_uniform("count", self.point_cnt_ as f32);
            {
                let curves_in_grid = self.curves_in_grid_.lock().unwrap();
                if grid_index < curves_in_grid.len() {
                    builder.set_uniform("controlPoints", curves_in_grid[grid_index].0.clone());
                }
            }
            {
                let segment_index = self.segment_index_.lock().unwrap();
                if grid_index < segment_index.len() {
                    builder.set_uniform("segmentIndex", segment_index[grid_index].clone());
                }
            }
            // make_shader returns stub; drawing is no-op but structurally mirrors C++
            let shader = builder.make_shader();
            if let Some(shader) = shader {
                let mut brush = Brush::new();
                brush.set_shader_effect(Some(shader));
                canvas.attach_brush(&brush);
                canvas.draw_rect(rect);
                canvas.detach_brush();
            }
        }
    }

    fn make_flow_light_shader(&self, rect: Rect) -> Option<Arc<dyn ShaderEffect>> {
        let precalc_img = self.precalculate_img_.lock().unwrap().clone()?;
        let width = rect.width();
        let height = rect.height();
        let builder = create_shader_builder(FLOW_LIGHT_PROG)?;
        let mut builder = (*builder).clone();
        let matrix = crate::drawing::Matrix::identity();
        let precalc_shader = ImageShader::new_with_options(precalc_img, TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;
        builder.set_child("precalculationImage", precalc_shader);
        builder.set_uniform("iResolution", (width, height));
        let default_len = 0.2f32;
        let line1_len = if self.params.line1Length_ < 0.0 || (self.params.line1Length_ - 0.0).abs() < f32::EPSILON { default_len } else { self.params.line1Length_.max(0.0) };
        let line2_len = if self.params.line2Length_ < 0.0 || (self.params.line2Length_ - 0.0).abs() < f32::EPSILON { default_len } else { self.params.line2Length_.max(0.0) };
        builder.set_uniform("line1Start", self.params.line1Start_);
        builder.set_uniform("line1Length", line1_len);
        builder.set_uniform("line1Color", (self.params.line1Color_.x.clamp(0.0, 1.0), self.params.line1Color_.y.clamp(0.0, 1.0), self.params.line1Color_.z.clamp(0.0, 1.0)));
        builder.set_uniform("line2Start", self.params.line2Start_);
        builder.set_uniform("line2Length", line2_len);
        builder.set_uniform("line2Color", (self.params.line2Color_.x.clamp(0.0, 1.0), self.params.line2Color_.y.clamp(0.0, 1.0), self.params.line2Color_.z.clamp(0.0, 1.0)));
        builder.set_uniform("lineThickness", self.params.thickness_.clamp(0.0, 1.0));
        builder.make_shader()
    }

    fn blend_img(&self, canvas: &Canvas, precalculation_img: &Arc<Image>, img1: &Arc<Image>, img2: &Arc<Image>) -> Option<Arc<Image>> {
        let builder = create_shader_builder(BLEND_PROG)?;
        let mut builder = (*builder).clone();
        let matrix = Matrix::identity();
        let precalc_shader = ImageShader::new_with_options(Arc::clone(precalculation_img), TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;
        let img1_shader = ImageShader::new_with_options(Arc::clone(img1), TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;
        let img2_shader = ImageShader::new_with_options(Arc::clone(img2), TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;
        builder.set_child("precalculationImage", precalc_shader);
        builder.set_child("image1", img1_shader);
        builder.set_child("image2", img2_shader);
        builder.set_uniform("weight1", self.params.weight1);
        builder.set_uniform("weight2", self.params.weight2);
        builder.set_uniform("blurRadius", self.params.radius_);
        let info = img1.get_image_info();
        builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &info, false)
    }

    fn draw_runtime_shader(&self, canvas: &Canvas, rect: Rect) -> Option<Arc<Image>> {
        let precalc_img = self.precalculate_img_.lock().unwrap().clone()?;
        let width = rect.width();
        let height = rect.height();
        let builder = create_shader_builder(FLOW_LIGHT_PROG)?;
        let mut builder = (*builder).clone();
        let matrix = Matrix::identity();
        let precalc_shader = ImageShader::new_with_options(precalc_img, TileMode::Clamp, TileMode::Clamp, Some(&matrix), Some(SamplingOptions::new(FilterMode::Linear)))?;
        builder.set_child("precalculationImage", precalc_shader);
        builder.set_uniform("iResolution", (width, height));
        let default_len = 0.2f32;
        let line1_len = if self.params.line1Length_ < 0.0 || (self.params.line1Length_ - 0.0).abs() < f32::EPSILON { default_len } else { self.params.line1Length_.max(0.0) };
        let line2_len = if self.params.line2Length_ < 0.0 || (self.params.line2Length_ - 0.0).abs() < f32::EPSILON { default_len } else { self.params.line2Length_.max(0.0) };
        builder.set_uniform("line1Start", self.params.line1Start_);
        builder.set_uniform("line1Length", line1_len);
        builder.set_uniform("line1Color", (self.params.line1Color_.x.clamp(0.0, 1.0), self.params.line1Color_.y.clamp(0.0, 1.0), self.params.line1Color_.z.clamp(0.0, 1.0)));
        builder.set_uniform("line2Start", self.params.line2Start_);
        builder.set_uniform("line2Length", line2_len);
        builder.set_uniform("line2Color", (self.params.line2Color_.x.clamp(0.0, 1.0), self.params.line2Color_.y.clamp(0.0, 1.0), self.params.line2Color_.z.clamp(0.0, 1.0)));
        builder.set_uniform("lineThickness", self.params.thickness_.clamp(0.0, 1.0));
        let info = ImageInfo { width: width as u32, height: height as u32, color_type: ColorType::RGBA_8888, alpha_type: AlphaType::Opaque, color_space: ColorSpace::Default };
        builder.make_image_with_context(canvas.get_gpu_context(), &Matrix::identity(), &info, false)
    }
}

impl GEShader for GEContourDiagonalFlowLightShader {
    fn make_drawing_shader(&self, rect: Rect, _progress: f32) -> Option<Arc<dyn ShaderEffect>> {
        self.make_flow_light_shader(rect)
    }

    fn draw_shader(&self, canvas: &Canvas, rect: Rect) {
        self.preprocess(canvas, rect);
        let precalc_img = match self.precalculate_img_.lock().unwrap().clone() {
            Some(img) => img,
            None => return,
        };
        let light_img = match self.draw_runtime_shader(canvas, rect) {
            Some(img) => img,
            None => return,
        };
        // Kawase blur on the flow light image
        let blur_radius = self.params.radius_.round() as i32; // C++ uses radius_ directly as kawase blur radius
        let blur_params = GEKawaseBlurShaderFilterParams { radius: blur_radius };
        let blur_filter = GEKawaseBlurShaderFilter::new(&blur_params);
        let blur_img = crate::shader_filter::process_image(&blur_filter, canvas, Some(light_img.clone()), rect, rect);
        // Blend precalculation, light, and blur images
        if let Some(blur_img) = blur_img {
            let blended = self.blend_img(canvas, &precalc_img, &light_img, &blur_img);
            if let Some(res_img) = blended {
                let mut brush = Brush::new();
                canvas.attach_brush(&brush);
                canvas.draw_image_rect(&res_img, rect, rect, SamplingOptions::default());
                canvas.detach_brush();
            }
        } else {
            // C++ still draws if blend fails; we draw the light image directly as fallback
            let mut brush = Brush::new();
            canvas.attach_brush(&brush);
            canvas.draw_image_rect(&light_img, rect, rect, SamplingOptions::default());
            canvas.detach_brush();
        }
    }

    fn preprocess(&self, canvas: &Canvas, rect: Rect) {
        self.auto_partition_cal(canvas, rect);
    }

    fn hash(&self) -> u32 {
        0
    }
}
