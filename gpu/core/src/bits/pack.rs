use super::{Bf16, F16};
use crate::intrinsics::bits::{
    __enki_bits_pack_half2, __enki_bits_pack_snorm4, pack_snorm, pack_unorm,
};

/// Packs two 32-bit floats into a single `u32` as two 16-bit half-precision floats (`F16`).
///
/// Matches GLSL/SPIR-V `packHalf2x16`.
#[inline(always)]
pub fn half2(x: f32, y: f32) -> u32 {
    __enki_bits_pack_half2(x, y)
}

/// Packs two [`F16`] values directly into a `u32` without float conversion.
#[inline(always)]
pub const fn f16x2(x: F16, y: F16) -> u32 {
    (x.0 as u32) | ((y.0 as u32) << 16)
}

/// Packs two [`Bf16`] values directly into a `u32` without float conversion.
#[inline(always)]
pub const fn bf16x2(x: Bf16, y: Bf16) -> u32 {
    (x.0 as u32) | ((y.0 as u32) << 16)
}

/// Packs four normalized floats in `[0.0, 1.0]` into 8 bits each within a `u32`.
///
/// Matches GLSL/SPIR-V `packUnorm4x8`.
#[inline(always)]
pub fn unorm4(x: f32, y: f32, z: f32, w: f32) -> u32 {
    let px = pack_unorm(x, 255.0);
    let py = pack_unorm(y, 255.0);
    let pz = pack_unorm(z, 255.0);
    let pw = pack_unorm(w, 255.0);
    px | (py << 8) | (pz << 16) | (pw << 24)
}

/// Packs four signed normalized floats in `[-1.0, 1.0]` into signed 8 bits each within a `u32`.
///
/// Ideal for compressing surface normals into 4 bytes.
/// Matches GLSL/SPIR-V `packSnorm4x8`.
#[inline(always)]
pub fn snorm4(x: f32, y: f32, z: f32, w: f32) -> u32 {
    __enki_bits_pack_snorm4(x, y, z, w)
}

/// Packs two normalized floats in `[0.0, 1.0]` into 16 bits each within a `u32`.
///
/// Ideal for high-precision 2D UV texture coordinates.
/// Matches GLSL/SPIR-V `packUnorm2x16`.
#[inline(always)]
pub fn unorm2(x: f32, y: f32) -> u32 {
    let px = pack_unorm(x, 65535.0);
    let py = pack_unorm(y, 65535.0);
    px | (py << 16)
}

/// Packs two signed normalized floats in `[-1.0, 1.0]` into signed 16 bits each within a `u32`.
///
/// Ideal for high-precision 2D tangents and octahedral vectors.
/// Matches GLSL/SPIR-V `packSnorm2x16`.
#[inline(always)]
pub fn snorm2(x: f32, y: f32) -> u32 {
    let px = (pack_snorm(x, 32767.0) as u16) as u32;
    let py = (pack_snorm(y, 32767.0) as u16) as u32;
    px | (py << 16)
}
