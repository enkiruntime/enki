use crate::bits::{Bf16, F16};
use crate::intrinsics::math::{
    __enki_math_degrees_f32, __enki_math_degrees_f64, __enki_math_fract_f32, __enki_math_fract_f64,
    __enki_math_mix_f32, __enki_math_mix_f64, __enki_math_radians_f32, __enki_math_radians_f64,
    __enki_math_rsqrt_f32, __enki_math_rsqrt_f64, __enki_math_saturate_f32,
    __enki_math_saturate_f64, __enki_math_sign_f32, __enki_math_sign_f64,
    __enki_math_smoothstep_f32, __enki_math_smoothstep_f64, __enki_math_step_f32,
    __enki_math_step_f64,
};

mod private {
    pub trait Sealed {}

    impl Sealed for f32 {}
    impl Sealed for f64 {}
    impl Sealed for crate::bits::F16 {}
    impl Sealed for crate::bits::Bf16 {}
}

/// Floating-point scalar types supported across Enki GPU math operations (`f32`, `f64`, `F16`, `Bf16`).
pub trait GpuFloat:
    private::Sealed
    + Copy
    + PartialOrd
    + core::ops::Add<Output = Self>
    + core::ops::Sub<Output = Self>
    + core::ops::Mul<Output = Self>
    + core::ops::Div<Output = Self>
    + 'static
{
    #[doc(hidden)]
    fn __rsqrt(self) -> Self;
    #[doc(hidden)]
    fn __fract(self) -> Self;
    #[doc(hidden)]
    fn __sign(self) -> Self;
    #[doc(hidden)]
    fn __saturate(self) -> Self;
    #[doc(hidden)]
    fn __mix(self, other: Self, t: Self) -> Self;
    #[doc(hidden)]
    fn __step(self, edge: Self) -> Self;
    #[doc(hidden)]
    fn __smoothstep(self, edge0: Self, edge1: Self) -> Self;
    #[doc(hidden)]
    fn __smootherstep(self, edge0: Self, edge1: Self) -> Self;
    #[doc(hidden)]
    fn __remap(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self;
    #[doc(hidden)]
    fn __remap_clamped(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self;
    #[doc(hidden)]
    fn __radians(self) -> Self;
    #[doc(hidden)]
    fn __degrees(self) -> Self;
    #[doc(hidden)]
    fn __rcp(self) -> Self;
}

impl GpuFloat for f32 {
    #[inline(always)]
    fn __rsqrt(self) -> Self {
        __enki_math_rsqrt_f32(self)
    }

    #[inline(always)]
    fn __fract(self) -> Self {
        __enki_math_fract_f32(self)
    }

    #[inline(always)]
    fn __sign(self) -> Self {
        __enki_math_sign_f32(self)
    }

    #[inline(always)]
    fn __saturate(self) -> Self {
        __enki_math_saturate_f32(self)
    }

    #[inline(always)]
    fn __mix(self, other: Self, t: Self) -> Self {
        __enki_math_mix_f32(self, other, t)
    }

    #[inline(always)]
    fn __step(self, edge: Self) -> Self {
        __enki_math_step_f32(edge, self)
    }

    #[inline(always)]
    fn __smoothstep(self, edge0: Self, edge1: Self) -> Self {
        __enki_math_smoothstep_f32(edge0, edge1, self)
    }

    #[inline(always)]
    fn __smootherstep(self, edge0: Self, edge1: Self) -> Self {
        let t = __enki_math_saturate_f32((self - edge0) / (edge1 - edge0));
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    #[inline(always)]
    fn __remap(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self {
        let t = (self - in_min) / (in_max - in_min);
        __enki_math_mix_f32(out_min, out_max, t)
    }

    #[inline(always)]
    fn __remap_clamped(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self {
        let t = __enki_math_saturate_f32((self - in_min) / (in_max - in_min));
        __enki_math_mix_f32(out_min, out_max, t)
    }

    #[inline(always)]
    fn __radians(self) -> Self {
        __enki_math_radians_f32(self)
    }

    #[inline(always)]
    fn __degrees(self) -> Self {
        __enki_math_degrees_f32(self)
    }

    #[inline(always)]
    fn __rcp(self) -> Self {
        1.0_f32 / self
    }
}

impl GpuFloat for f64 {
    #[inline(always)]
    fn __rsqrt(self) -> Self {
        __enki_math_rsqrt_f64(self)
    }

    #[inline(always)]
    fn __fract(self) -> Self {
        __enki_math_fract_f64(self)
    }

    #[inline(always)]
    fn __sign(self) -> Self {
        __enki_math_sign_f64(self)
    }

    #[inline(always)]
    fn __saturate(self) -> Self {
        __enki_math_saturate_f64(self)
    }

    #[inline(always)]
    fn __mix(self, other: Self, t: Self) -> Self {
        __enki_math_mix_f64(self, other, t)
    }

    #[inline(always)]
    fn __step(self, edge: Self) -> Self {
        __enki_math_step_f64(edge, self)
    }

    #[inline(always)]
    fn __smoothstep(self, edge0: Self, edge1: Self) -> Self {
        __enki_math_smoothstep_f64(edge0, edge1, self)
    }

    #[inline(always)]
    fn __smootherstep(self, edge0: Self, edge1: Self) -> Self {
        let t = __enki_math_saturate_f64((self - edge0) / (edge1 - edge0));
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    #[inline(always)]
    fn __remap(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self {
        let t = (self - in_min) / (in_max - in_min);
        __enki_math_mix_f64(out_min, out_max, t)
    }

    #[inline(always)]
    fn __remap_clamped(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self {
        let t = __enki_math_saturate_f64((self - in_min) / (in_max - in_min));
        __enki_math_mix_f64(out_min, out_max, t)
    }

    #[inline(always)]
    fn __radians(self) -> Self {
        __enki_math_radians_f64(self)
    }

    #[inline(always)]
    fn __degrees(self) -> Self {
        __enki_math_degrees_f64(self)
    }

    #[inline(always)]
    fn __rcp(self) -> Self {
        1.0_f64 / self
    }
}

macro_rules! impl_gpu_float_half {
    ($ty:ident) => {
        impl GpuFloat for $ty {
            #[inline(always)]
            fn __rsqrt(self) -> Self {
                Self::from_f32(__enki_math_rsqrt_f32(self.to_f32()))
            }

            #[inline(always)]
            fn __fract(self) -> Self {
                Self::from_f32(__enki_math_fract_f32(self.to_f32()))
            }

            #[inline(always)]
            fn __sign(self) -> Self {
                Self::from_f32(__enki_math_sign_f32(self.to_f32()))
            }

            #[inline(always)]
            fn __saturate(self) -> Self {
                Self::from_f32(__enki_math_saturate_f32(self.to_f32()))
            }

            #[inline(always)]
            fn __mix(self, other: Self, t: Self) -> Self {
                Self::from_f32(__enki_math_mix_f32(
                    self.to_f32(),
                    other.to_f32(),
                    t.to_f32(),
                ))
            }

            #[inline(always)]
            fn __step(self, edge: Self) -> Self {
                Self::from_f32(__enki_math_step_f32(edge.to_f32(), self.to_f32()))
            }

            #[inline(always)]
            fn __smoothstep(self, edge0: Self, edge1: Self) -> Self {
                Self::from_f32(__enki_math_smoothstep_f32(
                    edge0.to_f32(),
                    edge1.to_f32(),
                    self.to_f32(),
                ))
            }

            #[inline(always)]
            fn __smootherstep(self, edge0: Self, edge1: Self) -> Self {
                Self::from_f32(self.to_f32().__smootherstep(edge0.to_f32(), edge1.to_f32()))
            }

            #[inline(always)]
            fn __remap(self, in_min: Self, in_max: Self, out_min: Self, out_max: Self) -> Self {
                Self::from_f32(self.to_f32().__remap(
                    in_min.to_f32(),
                    in_max.to_f32(),
                    out_min.to_f32(),
                    out_max.to_f32(),
                ))
            }

            #[inline(always)]
            fn __remap_clamped(
                self,
                in_min: Self,
                in_max: Self,
                out_min: Self,
                out_max: Self,
            ) -> Self {
                Self::from_f32(self.to_f32().__remap_clamped(
                    in_min.to_f32(),
                    in_max.to_f32(),
                    out_min.to_f32(),
                    out_max.to_f32(),
                ))
            }

            #[inline(always)]
            fn __radians(self) -> Self {
                Self::from_f32(__enki_math_radians_f32(self.to_f32()))
            }

            #[inline(always)]
            fn __degrees(self) -> Self {
                Self::from_f32(__enki_math_degrees_f32(self.to_f32()))
            }

            #[inline(always)]
            fn __rcp(self) -> Self {
                Self::from_f32(1.0_f32 / self.to_f32())
            }
        }
    };
}

impl_gpu_float_half!(F16);
impl_gpu_float_half!(Bf16);

/// Generic linear interpolation trait for any algebraic type `Self` with blend factor `T`.
///
/// Automatically supports scalars (`f32`, `f64`, `F16`, `Bf16`), vector math types
/// (`glam::Vec2`, `Vec3`, `Vec4`, `DVec*`, etc.), and any custom struct implementing `+`, `-`, `*`.
pub trait GpuMix<T = Self>: Copy {
    #[doc(hidden)]
    fn __gpu_mix(self, other: Self, t: T) -> Self;
}

impl<V, T> GpuMix<T> for V
where
    V: Copy
        + core::ops::Add<Output = V>
        + core::ops::Sub<Output = V>
        + core::ops::Mul<T, Output = V>,
{
    #[inline(always)]
    fn __gpu_mix(self, other: Self, t: T) -> Self {
        self + (other - self) * t
    }
}
