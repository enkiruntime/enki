use super::{Bf16, F16};
use crate::intrinsics::bits::{
    __enki_bits_unpack_half2, __enki_bits_unpack_snorm4, unpack_snorm, unpack_unorm,
};

/// Unpacks a `u32` containing two 16-bit half-precision floats into `(x, y)` as `f32`.
///
/// Matches GLSL/SPIR-V `unpackHalf2x16`.
#[inline(always)]
pub fn half2(packed: u32) -> (f32, f32) {
    (
        __enki_bits_unpack_half2(packed, 0),
        __enki_bits_unpack_half2(packed, 1),
    )
}

/// Unpacks a `u32` directly into two [`F16`] values without float conversion.
#[inline(always)]
pub const fn f16x2(packed: u32) -> (F16, F16) {
    (
        F16((packed & 0xFFFF) as u16),
        F16(((packed >> 16) & 0xFFFF) as u16),
    )
}

/// Unpacks a `u32` directly into two [`Bf16`] values without float conversion.
#[inline(always)]
pub const fn bf16x2(packed: u32) -> (Bf16, Bf16) {
    (
        Bf16((packed & 0xFFFF) as u16),
        Bf16(((packed >> 16) & 0xFFFF) as u16),
    )
}

/// Unpacks four 8-bit unsigned normalized channels from a `u32` into floats in `[0.0, 1.0]`.
///
/// Matches GLSL/SPIR-V `unpackUnorm4x8`.
#[inline(always)]
pub fn unorm4(packed: u32) -> (f32, f32, f32, f32) {
    (
        unpack_unorm(packed & 0xFF, 255.0),
        unpack_unorm((packed >> 8) & 0xFF, 255.0),
        unpack_unorm((packed >> 16) & 0xFF, 255.0),
        unpack_unorm((packed >> 24) & 0xFF, 255.0),
    )
}

/// Unpacks four 8-bit signed normalized channels from a `u32` into floats in `[-1.0, 1.0]`.
///
/// Matches GLSL/SPIR-V `unpackSnorm4x8`.
#[inline(always)]
pub fn snorm4(packed: u32) -> (f32, f32, f32, f32) {
    (
        __enki_bits_unpack_snorm4(packed, 0),
        __enki_bits_unpack_snorm4(packed, 1),
        __enki_bits_unpack_snorm4(packed, 2),
        __enki_bits_unpack_snorm4(packed, 3),
    )
}

/// Unpacks two 16-bit unsigned normalized channels from a `u32` into floats in `[0.0, 1.0]`.
///
/// Matches GLSL/SPIR-V `unpackUnorm2x16`.
#[inline(always)]
pub fn unorm2(packed: u32) -> (f32, f32) {
    (
        unpack_unorm(packed & 0xFFFF, 65535.0),
        unpack_unorm((packed >> 16) & 0xFFFF, 65535.0),
    )
}

/// Unpacks two 16-bit signed normalized channels from a `u32` into floats in `[-1.0, 1.0]`.
///
/// Matches GLSL/SPIR-V `unpackSnorm2x16`.
#[inline(always)]
pub fn snorm2(packed: u32) -> (f32, f32) {
    (
        unpack_snorm((packed as i16) as i32, 32767.0),
        unpack_snorm(((packed >> 16) as i16) as i32, 32767.0),
    )
}
