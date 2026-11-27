/// Animation configuration structures.
/// Translated from OHOS foundation/window/window_manager/wmserver/include/animation_config.h

/// Animation timing curve (simplified)
#[derive(Debug, Clone, Copy)]
pub enum AnimationTimingCurve {
    Linear,
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
    CubicCurve(f32, f32, f32, f32),
}

/// Animation timing protocol
#[derive(Debug, Clone, Copy)]
pub struct AnimationTimingProtocol {
    pub duration_ms: u32,
}

impl Default for AnimationTimingProtocol {
    fn default() -> Self {
        AnimationTimingProtocol { duration_ms: 200 }
    }
}

/// Window animation timing
#[derive(Debug, Clone)]
pub struct AnimationTiming {
    pub timing_protocol: AnimationTimingProtocol,
    pub timing_curve: AnimationTimingCurve,
}

impl Default for AnimationTiming {
    fn default() -> Self {
        AnimationTiming {
            timing_protocol: AnimationTimingProtocol { duration_ms: 200 },
            timing_curve: AnimationTimingCurve::EaseOut,
        }
    }
}

/// 3D vector
#[derive(Debug, Clone, Copy, Default)]
pub struct Vector3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// 4D vector
#[derive(Debug, Clone, Copy, Default)]
pub struct Vector4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// Window animation config
#[derive(Debug, Clone)]
pub struct WindowAnimationConfig {
    pub animation_timing: AnimationTiming,
    pub opacity: f32,
    pub scale: Vector3f,
    pub translate: Vector3f,
    pub rotation: Vector4f,
}

impl Default for WindowAnimationConfig {
    fn default() -> Self {
        WindowAnimationConfig {
            animation_timing: AnimationTiming::default(),
            opacity: 0.0,
            scale: Vector3f { x: 0.7, y: 0.7, z: 1.0 },
            translate: Vector3f::default(),
            rotation: Vector4f { x: 0.0, y: 0.0, z: 1.0, w: 0.0 },
        }
    }
}

/// Keyboard animation config
#[derive(Debug, Clone)]
pub struct KeyboardAnimation {
    pub curve: AnimationTimingCurve,
    pub duration: AnimationTimingProtocol,
}

impl Default for KeyboardAnimation {
    fn default() -> Self {
        KeyboardAnimation {
            curve: AnimationTimingCurve::CubicCurve(0.2, 0.0, 0.2, 1.0),
            duration: AnimationTimingProtocol { duration_ms: 500 },
        }
    }
}

/// Starting window transition animation config
#[derive(Debug, Clone)]
pub struct StartWindowTransitionAnimationConfig {
    pub timing_protocol: AnimationTimingProtocol,
    pub timing_curve: AnimationTimingCurve,
    pub opacity_start: f32,
    pub opacity_end: f32,
}

impl Default for StartWindowTransitionAnimationConfig {
    fn default() -> Self {
        StartWindowTransitionAnimationConfig {
            timing_protocol: AnimationTimingProtocol { duration_ms: 200 },
            timing_curve: AnimationTimingCurve::Linear,
            opacity_start: 1.0,
            opacity_end: 0.0,
        }
    }
}

/// Top-level AnimationConfig
#[derive(Debug, Clone)]
pub struct AnimationConfig {
    pub window_animation: WindowAnimationConfig,
    pub keyboard_animation_in: KeyboardAnimation,
    pub keyboard_animation_out: KeyboardAnimation,
    pub start_win_animation: StartWindowTransitionAnimationConfig,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        AnimationConfig {
            window_animation: WindowAnimationConfig::default(),
            keyboard_animation_in: KeyboardAnimation::default(),
            keyboard_animation_out: KeyboardAnimation::default(),
            start_win_animation: StartWindowTransitionAnimationConfig::default(),
        }
    }
}
