use crate::math::{fract, mix, saturate};

/// Converts a single linear color channel `[0.0, 1.0]` to sRGB gamma space.
#[inline(always)]
pub fn linear_to_srgb(c: f32) -> f32 {
    let c = saturate(c);
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Converts an RGB triplet from linear space to sRGB gamma space.
#[inline(always)]
pub fn linear_to_srgb3(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    (linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b))
}

/// Converts a single sRGB channel `[0.0, 1.0]` to linear light space.
#[inline(always)]
pub fn srgb_to_linear(c: f32) -> f32 {
    let c = saturate(c);
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Converts an RGB triplet from sRGB gamma space to linear light space.
#[inline(always)]
pub fn srgb_to_linear3(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    (srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b))
}

/// Converts HSV (`h`, `s`, `v` in `[0.0, 1.0]`; `h` wraps cleanly) to `(r, g, b)`.
#[inline(always)]
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let s = saturate(s);
    let r = saturate((6.0 * fract(h) - 3.0).abs() - 1.0);
    let g = saturate((6.0 * fract(h + 2.0 / 3.0) - 3.0).abs() - 1.0);
    let b = saturate((6.0 * fract(h + 1.0 / 3.0) - 3.0).abs() - 1.0);

    let base = 1.0 - s;
    (v * (base + s * r), v * (base + s * g), v * (base + s * b))
}

/// Converts `(r, g, b)` in `[0.0, 1.0]` to HSV `(h, s, v)` in `[0.0, 1.0]`.
#[inline(always)]
pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    let delta = max_c - min_c;

    let v = max_c;
    let s = if max_c > 1e-6 { delta / max_c } else { 0.0 };

    let h = if delta <= 1e-6 {
        0.0
    } else {
        let raw_h = if max_c == r {
            (g - b) / delta + if g < b { 6.0 } else { 0.0 }
        } else if max_c == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        raw_h / 6.0
    };

    (h, s, v)
}

/// Computes perceptual relative luminance (Rec.709) for linear RGB values.
#[inline(always)]
pub fn luminance(r: f32, g: f32, b: f32) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Performs standard alpha blending (`src` over `dst`) with `alpha` in `[0.0, 1.0]`.
#[inline(always)]
pub fn blend_alpha(dst: (f32, f32, f32), src: (f32, f32, f32), alpha: f32) -> (f32, f32, f32) {
    let a = saturate(alpha);
    (
        mix(dst.0, src.0, a),
        mix(dst.1, src.1, a),
        mix(dst.2, src.2, a),
    )
}
