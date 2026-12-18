use super::traits::GpuFloat;
use super::{
    degrees, fract, lerp, mix, radians, rcp, remap, remap_clamped, rsqrt, saturate, sign,
    smootherstep, smoothstep, step,
};

/// Extension trait adding hardware-backed shader/GPU math methods to `f32`, `f64`, `F16`, and `Bf16`.
pub trait MathExt: GpuFloat {
    /// Computes the reciprocal square root (`1.0 / sqrt(self)`).
    #[inline(always)]
    fn rsqrt(self) -> Self {
        rsqrt(self)
    }

    /// Computes the GLSL-style positive fractional part (`self - self.floor()`).
    ///
    /// Note: Named `gpu_fract` to avoid being shadowed by `f32::fract` (`self - self.trunc()`).
    #[inline(always)]
    fn gpu_fract(self) -> Self {
        fract(self)
    }

    /// Returns `-1.0` if `self < 0.0`, `0.0` if `self == 0.0`, and `1.0` if `self > 0.0`.
    #[inline(always)]
    fn sign(self) -> Self {
        sign(self)
    }

    /// Clamps `self` to `[0.0, 1.0]`.
    #[inline(always)]
    fn saturate(self) -> Self {
        saturate(self)
    }

    /// Linearly interpolates between `self` and `target` by factor `t`.
    #[inline(always)]
    fn mix(self, target: Self, t: Self) -> Self {
        mix(self, target, t)
    }

    /// Alias for [`MathExt::mix`].
    #[inline(always)]
    fn lerp(self, target: Self, t: Self) -> Self {
        lerp(self, target, t)
    }

    /// Returns `0.0` if `self < edge`, otherwise `1.0`.
    #[inline(always)]
    fn step(self, edge: Self) -> Self {
        step(edge, self)
    }

    /// Smooth Hermite interpolation between `0.0` and `1.0` as `self` moves from `edge0` to `edge1`.
    #[inline(always)]
    fn smoothstep(self, edge0: Self, edge1: Self) -> Self {
        smoothstep(edge0, edge1, self)
    }

    /// Quintic C2-continuous interpolation between `0.0` and `1.0` as `self` moves from `edge0` to `edge1`.
    #[inline(always)]
    fn smootherstep(self, edge0: Self, edge1: Self) -> Self {
        smootherstep(edge0, edge1, self)
    }

    /// Remaps `self` from `[in_min, in_max]` to `[out_min, out_max]` (unclamped).
    #[inline(always)]
    fn remap(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self {
        remap(self, in_min, in_max, out_min, out_max)
    }

    /// Remaps `self` from `[in_min, in_max]` to `[out_min, out_max]`, clamping to `[out_min, out_max]`.
    #[inline(always)]
    fn remap_clamped(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self {
        remap_clamped(self, in_min, in_max, out_min, out_max)
    }

    /// Converts degrees to radians.
    #[inline(always)]
    fn radians(self) -> Self {
        radians(self)
    }

    /// Converts radians to degrees.
    #[inline(always)]
    fn degrees(self) -> Self {
        degrees(self)
    }

    /// Computes the reciprocal (`1.0 / self`).
    #[inline(always)]
    fn rcp(self) -> Self {
        rcp(self)
    }
}

impl<T: GpuFloat> MathExt for T {}
