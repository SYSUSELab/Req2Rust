// Helper functions for tone mapping: check if tone mapping needed, compute brightness mapping.

#[derive(Debug, Clone, Copy)]
struct Vec2f {
    x: f32,
    y: f32,
}

const EFFECT_MAX_LUMINANCE: f32 = 2.0;
const SDR_LUMINANCE: f32 = 1.0;

const HDR_CURVE_ANCHORS: [Vec2f; 8] = [
    Vec2f { x: 0.0, y: 0.0 },
    Vec2f { x: 0.75, y: 0.75 },
    Vec2f { x: 1.0, y: 0.95 },
    Vec2f { x: 1.25, y: 0.97 },
    Vec2f { x: 1.5, y: 0.98 },
    Vec2f { x: 1.75, y: 0.9875 },
    Vec2f { x: 1.90, y: 0.995 },
    Vec2f { x: 2.0, y: 1.0 },
];

const HDR_CURVE_CONTROL_POINTS: [Vec2f; 7] = [
    Vec2f { x: 0.375, y: 0.375 },
    Vec2f { x: 0.875, y: 0.875 },
    Vec2f { x: 1.125, y: 0.9625 },
    Vec2f { x: 1.375, y: 0.9725 },
    Vec2f { x: 1.625, y: 0.98 },
    Vec2f { x: 1.825, y: 0.99 },
    Vec2f { x: 1.95, y: 0.998 },
];

pub struct GEToneMappingHelper;

impl GEToneMappingHelper {
    pub fn need_tone_mapping(support_headroom: f32) -> bool {
        // C++ uses ROSEN_GNE(headroom, 0.0) and ROSEN_LNE(headroom, EFFECT_MAX_LUMINANCE)
        // which are headroom - 0.0 > 0.001  and  EFFECT_MAX_LUMINANCE - headroom > 0.001
        (support_headroom - 0.0) > 0.001 && EFFECT_MAX_LUMINANCE - support_headroom > 0.001
    }

    pub fn get_brightness_mapping(support_headroom: f32, high_color: f32) -> f32 {
        // C++: if ROSEN_GE(headroom, EFFECT_MAX_LUMINANCE) return input;
        if (support_headroom - EFFECT_MAX_LUMINANCE) > -0.001 {
            return high_color;
        }

        // Find the segment range index
        let mut range_index: i32 = -1;
        for anchor in &HDR_CURVE_ANCHORS {
            if high_color <= anchor.x {
                break;
            }
            range_index += 1;
        }

        if range_index == -1 {
            return 0.0;
        }
        let ri = range_index as usize;
        if ri >= HDR_CURVE_ANCHORS.len() - 1 || ri >= HDR_CURVE_CONTROL_POINTS.len() {
            return support_headroom;
        }

        let start = HDR_CURVE_ANCHORS[ri];
        let end = HDR_CURVE_ANCHORS[ri + 1];
        let control = HDR_CURVE_CONTROL_POINTS[ri];

        // Solve quadratic Bezier parameter t
        let a = start.x - 2.0 * control.x + end.x;
        let b = 2.0 * (control.x - start.x);
        let c = start.x - high_color;
        let discriminant = b * b - 4.0 * a * c;

        if discriminant < -0.001 {
            return high_color.clamp(0.0, support_headroom);
        }

        let t: f32;
        if a.abs() <= std::f32::EPSILON {
            t = -c / b;
        } else {
            let sqrt_d = discriminant.sqrt();
            let t1 = (-b + sqrt_d) / (2.0 * a);
            let t2 = (-b - sqrt_d) / (2.0 * a);
            if t1 >= 0.0 && t1 <= 1.0 {
                t = t1;
            } else if t2 >= 0.0 && t2 <= 1.0 {
                t = t2;
            } else {
                return high_color.clamp(0.0, support_headroom);
            }
        }

        // Compute y on Bezier curve
        let y = start.y + t * (2.0 * (control.y - start.y) + t * (start.y - 2.0 * control.y + end.y));

        // Interpolate between headroom and max luminance
        let mapped = ((EFFECT_MAX_LUMINANCE - support_headroom) * y + (support_headroom - SDR_LUMINANCE) * high_color)
            / (EFFECT_MAX_LUMINANCE - SDR_LUMINANCE);

        mapped.clamp(0.0, support_headroom)
    }

    pub fn compress_vector4f(support_headroom: f32, input: &crate::drawing::Vector4f) -> crate::drawing::Vector4f {
        let high_color = input.x.max(input.y).max(input.z).max(SDR_LUMINANCE);
        let mapped = Self::get_brightness_mapping(support_headroom, high_color);
        let compress_ratio = mapped / high_color;
        crate::drawing::Vector4f {
            x: input.x * compress_ratio,
            y: input.y * compress_ratio,
            z: input.z * compress_ratio,
            w: input.w,
        }
    }

    pub fn compress_color4f(support_headroom: f32, input: &crate::drawing::Color4f) -> crate::drawing::Color4f {
        let high_color = input.r.max(input.g).max(input.b).max(SDR_LUMINANCE);
        let mapped = Self::get_brightness_mapping(support_headroom, high_color);
        let compress_ratio = mapped / high_color;
        crate::drawing::Color4f {
            r: input.r * compress_ratio,
            g: input.g * compress_ratio,
            b: input.b * compress_ratio,
            a: input.a,
        }
    }
}
