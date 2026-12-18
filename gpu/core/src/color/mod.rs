//! Color packing, unpacking, and color-space conversion utilities (`0xAARRGGBB` pixel format).

mod convert;

pub use convert::{
    blend_alpha, hsv_to_rgb, linear_to_srgb, linear_to_srgb3, luminance, rgb_to_hsv,
    srgb_to_linear, srgb_to_linear3,
};

/// Packs normalized floating-point RGBA channels `[0.0, 1.0]` into `0xAARRGGBB`.
#[inline(always)]
pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> u32 {
    let a = (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    let r = (r.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    let g = (g.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    let b = (b.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;

    (a << 24) | (r << 16) | (g << 8) | b
}

/// Packs normalized floating-point RGB channels `[0.0, 1.0]` with full alpha (`1.0`).
#[inline(always)]
pub fn rgb(r: f32, g: f32, b: f32) -> u32 {
    rgba(r, g, b, 1.0)
}

/// Packs a single normalized grayscale luminance value `[0.0, 1.0]` with full alpha (`1.0`).
#[inline(always)]
pub fn luma(v: f32) -> u32 {
    rgba(v, v, v, 1.0)
}

/// Packs 8-bit RGBA channels (`0..=255`) into `0xAARRGGBB`.
#[inline(always)]
pub const fn rgba8(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// Packs 8-bit RGB channels (`0..=255`) with full alpha (`255`).
#[inline(always)]
pub const fn rgb8(r: u8, g: u8, b: u8) -> u32 {
    rgba8(r, g, b, 255)
}

/// Unpacks a `0xAARRGGBB` pixel into 8-bit `(r, g, b, a)` channels.
#[inline(always)]
pub const fn unpack8(packed: u32) -> (u8, u8, u8, u8) {
    let a = ((packed >> 24) & 0xFF) as u8;
    let r = ((packed >> 16) & 0xFF) as u8;
    let g = ((packed >> 8) & 0xFF) as u8;
    let b = (packed & 0xFF) as u8;
    (r, g, b, a)
}

/// Unpacks a `0xAARRGGBB` pixel into normalized floating-point `(r, g, b, a)` in `[0.0, 1.0]`.
#[inline(always)]
pub fn unpack(packed: u32) -> (f32, f32, f32, f32) {
    const INV_255: f32 = 1.0 / 255.0;
    let (r, g, b, a) = unpack8(packed);
    (
        r as f32 * INV_255,
        g as f32 * INV_255,
        b as f32 * INV_255,
        a as f32 * INV_255,
    )
}
