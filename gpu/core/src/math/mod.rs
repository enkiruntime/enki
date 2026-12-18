//! Hardware-backed GPU/shader math primitives and extension traits.
//!
//! Standard mathematical functions (`sin`, `cos`, `sqrt`, `exp`, `ln`, `floor`, `mul_add`, etc.)
//! are provided natively on `f32`/`f64` (and mirrored on [`F16`](crate::bits::F16) /
//! [`Bf16`](crate::bits::Bf16)) and lowered directly by `Parsu` to SPIR-V `GLSL.std.450`.
//!
//! This module provides GPU primitives that either do not exist in standard Rust or differ in
//! semantics from CPU `std` (such as [`fract`] and [`sign`]).

pub mod ext;
pub mod traits;

pub use ext::MathExt;
pub use traits::{GpuFloat, GpuMix};

/// Computes the reciprocal square root (`1.0 / sqrt(x)`).
///
/// Lowers to a single hardware `InverseSqrt` instruction on the GPU.
#[inline(always)]
pub fn rsqrt<T: GpuFloat>(x: T) -> T {
    x.__rsqrt()
}

/// Computes the GLSL/GPU positive fractional part (`x - x.floor()`).
///
/// Unlike Rust's `f32::fract` (`x - x.trunc()`), `fract(-0.25)` returns `0.75`.
#[inline(always)]
pub fn fract<T: GpuFloat>(x: T) -> T {
    x.__fract()
}

/// Computes the GLSL/GPU sign of `x` (`-1.0` if `x < 0.0`, `0.0` if `x == 0.0`, `1.0` if `x > 0.0`).
///
/// Unlike Rust's `f32::signum`, `sign(0.0)` and `sign(-0.0)` return `0.0`.
#[inline(always)]
pub fn sign<T: GpuFloat>(x: T) -> T {
    x.__sign()
}

/// Clamps `x` to `[0.0, 1.0]`.
#[inline(always)]
pub fn saturate<T: GpuFloat>(x: T) -> T {
    x.__saturate()
}

/// Linearly interpolates between `a` and `b` using `t` (`a + (b - a) * t`).
///
/// Works generically for scalars (`f32`, `f64`, `F16`, `Bf16`), vector types
/// (`glam::Vec2`, `Vec3`, `Vec4`), and custom types implementing `+`, `-`, `*`.
#[inline(always)]
pub fn mix<V: GpuMix<T>, T>(a: V, b: V, t: T) -> V {
    a.__gpu_mix(b, t)
}

/// Alias for [`mix`].
#[inline(always)]
pub fn lerp<V: GpuMix<T>, T>(a: V, b: V, t: T) -> V {
    a.__gpu_mix(b, t)
}
/// Step function: returns `0.0` if `x < edge`, otherwise `1.0`.
#[inline(always)]
pub fn step<T: GpuFloat>(edge: T, x: T) -> T {
    x.__step(edge)
}

/// Smooth Hermite interpolation between `0.0` and `1.0` as `x` transitions from `edge0` to `edge1`.
#[inline(always)]
pub fn smoothstep<T: GpuFloat>(edge0: T, edge1: T, x: T) -> T {
    x.__smoothstep(edge0, edge1)
}

/// Quintic C2-continuous interpolation between `0.0` and `1.0` as `x` transitions from `edge0` to `edge1`.
#[inline(always)]
pub fn smootherstep<T: GpuFloat>(edge0: T, edge1: T, x: T) -> T {
    x.__smootherstep(edge0, edge1)
}

/// Linearly remaps `x` from `[in_min, in_max]` to `[out_min, out_max]` (unclamped).
#[inline(always)]
pub fn remap<S: GpuFloat, V: GpuMix<S>>(x: S, in_min: S, in_max: S, out_min: V, out_max: V) -> V {
    let t = (x - in_min) / (in_max - in_min);
    mix(out_min, out_max, t)
}

/// Linearly remaps `x` from `[in_min, in_max]` to `[out_min, out_max]`, clamping `t` to `[0.0, 1.0]`.
#[inline(always)]
pub fn remap_clamped<S: GpuFloat, V: GpuMix<S>>(
    x: S,
    in_min: S,
    in_max: S,
    out_min: V,
    out_max: V,
) -> V {
    let t = saturate((x - in_min) / (in_max - in_min));
    mix(out_min, out_max, t)
}

/// Converts degrees to radians.
#[inline(always)]
pub fn radians<T: GpuFloat>(deg: T) -> T {
    deg.__radians()
}

/// Converts radians to degrees.
#[inline(always)]
pub fn degrees<T: GpuFloat>(rad: T) -> T {
    rad.__degrees()
}

/// Computes the reciprocal (`1.0 / x`).
#[inline(always)]
pub fn rcp<T: GpuFloat>(x: T) -> T {
    x.__rcp()
}
