use crate::intrinsics::bits::{
    bf16_bits_to_f32, f16_bits_to_f32, f32_to_bf16_bits, f32_to_f16_bits,
};
use core::cmp::Ordering;
use core::fmt;
use core::iter::{Product, Sum};
use core::ops::{
    Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign,
};

/// A 16-bit IEEE 754 half-precision floating-point type.
///
/// Occupies exactly 2 bytes (`u16`), halving VRAM bandwidth in GPU buffers
/// while remaining fully compatible with CPU execution.
#[derive(Copy, Clone, Default)]
#[repr(transparent)]
pub struct F16(pub u16);

impl F16 {
    pub const ZERO: Self = Self(0x0000);
    pub const NEG_ZERO: Self = Self(0x8000);
    pub const ONE: Self = Self(0x3C00);
    pub const NEG_ONE: Self = Self(0xBC00);
    pub const MIN_POSITIVE: Self = Self(0x0400);
    pub const MAX: Self = Self(0x7BFF);
    pub const MIN: Self = Self(0xFBFF);
    pub const EPSILON: Self = Self(0x1400);
    pub const INFINITY: Self = Self(0x7C00);
    pub const NEG_INFINITY: Self = Self(0xFC00);
    pub const NAN: Self = Self(0x7E00);

    /// Converts a 32-bit `f32` to an `F16`.
    #[inline(always)]
    pub fn from_f32(val: f32) -> Self {
        Self(f32_to_f16_bits(val))
    }

    /// Converts this `F16` to a standard 32-bit `f32`.
    #[inline(always)]
    pub fn to_f32(self) -> f32 {
        f16_bits_to_f32(self.0)
    }

    /// Returns `true` if this value is NaN.
    #[inline(always)]
    pub const fn is_nan(self) -> bool {
        (self.0 & 0x7C00) == 0x7C00 && (self.0 & 0x03FF) != 0
    }

    /// Returns `true` if this value is positive or negative infinity.
    #[inline(always)]
    pub const fn is_infinite(self) -> bool {
        (self.0 & 0x7FFF) == 0x7C00
    }

    /// Returns `true` if this value is finite (neither NaN nor infinite).
    #[inline(always)]
    pub const fn is_finite(self) -> bool {
        (self.0 & 0x7C00) != 0x7C00
    }

    /// Returns `true` if this value is neither zero, subnormal, infinite, nor NaN.
    #[inline(always)]
    pub const fn is_normal(self) -> bool {
        let exp = self.0 & 0x7C00;
        exp != 0 && exp != 0x7C00
    }

    /// Returns `true` if this value is a subnormal number.
    #[inline(always)]
    pub const fn is_subnormal(self) -> bool {
        (self.0 & 0x7C00) == 0 && (self.0 & 0x03FF) != 0
    }
}

/// A 16-bit Brain Floating-Point type (`Bf16`).
///
/// Preserves the full 8-bit dynamic exponent range of `f32` with a 7-bit mantissa.
/// Ideal for ML/AI tensors and high dynamic-range data without overflow.
#[derive(Copy, Clone, Default)]
#[repr(transparent)]
pub struct Bf16(pub u16);

impl Bf16 {
    pub const ZERO: Self = Self(0x0000);
    pub const NEG_ZERO: Self = Self(0x8000);
    pub const ONE: Self = Self(0x3F80);
    pub const NEG_ONE: Self = Self(0xBF80);
    pub const MIN_POSITIVE: Self = Self(0x0080);
    pub const MAX: Self = Self(0x7F7F);
    pub const MIN: Self = Self(0xFF7F);
    pub const EPSILON: Self = Self(0x3C00);
    pub const INFINITY: Self = Self(0x7F80);
    pub const NEG_INFINITY: Self = Self(0xFF80);
    pub const NAN: Self = Self(0x7FC0);

    /// Converts a 32-bit `f32` to a `Bf16` with round-to-nearest-even.
    #[inline(always)]
    pub fn from_f32(val: f32) -> Self {
        Self(f32_to_bf16_bits(val))
    }

    /// Converts this `Bf16` to a standard 32-bit `f32`.
    #[inline(always)]
    pub fn to_f32(self) -> f32 {
        bf16_bits_to_f32(self.0)
    }

    /// Returns `true` if this value is NaN.
    #[inline(always)]
    pub const fn is_nan(self) -> bool {
        (self.0 & 0x7F80) == 0x7F80 && (self.0 & 0x007F) != 0
    }

    /// Returns `true` if this value is positive or negative infinity.
    #[inline(always)]
    pub const fn is_infinite(self) -> bool {
        (self.0 & 0x7FFF) == 0x7F80
    }

    /// Returns `true` if this value is finite (neither NaN nor infinite).
    #[inline(always)]
    pub const fn is_finite(self) -> bool {
        (self.0 & 0x7F80) != 0x7F80
    }

    /// Returns `true` if this value is neither zero, subnormal, infinite, nor NaN.
    #[inline(always)]
    pub const fn is_normal(self) -> bool {
        let exp = self.0 & 0x7F80;
        exp != 0 && exp != 0x7F80
    }

    /// Returns `true` if this value is a subnormal number.
    #[inline(always)]
    pub const fn is_subnormal(self) -> bool {
        (self.0 & 0x7F80) == 0 && (self.0 & 0x007F) != 0
    }
}

macro_rules! impl_half_float_common {
    ($ty:ident) => {
        impl $ty {
            /// Creates a value directly from its raw 16-bit representation.
            #[inline(always)]
            pub const fn from_bits(bits: u16) -> Self {
                Self(bits)
            }

            /// Returns the raw 16-bit representation.
            #[inline(always)]
            pub const fn to_bits(self) -> u16 {
                self.0
            }

            /// Returns `true` if the sign bit is zero (includes `+0.0`).
            #[inline(always)]
            pub const fn is_sign_positive(self) -> bool {
                (self.0 & 0x8000) == 0
            }

            /// Returns `true` if the sign bit is set (includes `-0.0`).
            #[inline(always)]
            pub const fn is_sign_negative(self) -> bool {
                (self.0 & 0x8000) != 0
            }

            /// Returns the total IEEE 754 ordering between `self` and `other`.
            #[inline(always)]
            pub fn total_cmp(&self, other: &Self) -> Ordering {
                let mut left = self.0 as i16;
                let mut right = other.0 as i16;
                left ^= (((left >> 15) as u16) >> 1) as i16;
                right ^= (((right >> 15) as u16) >> 1) as i16;
                left.cmp(&right)
            }

            #[inline(always)]
            pub const fn abs(self) -> Self {
                Self(self.0 & 0x7FFF)
            }

            #[inline(always)]
            pub const fn copysign(self, sign: Self) -> Self {
                Self((self.0 & 0x7FFF) | (sign.0 & 0x8000))
            }

            #[inline(always)]
            pub fn signum(self) -> Self {
                Self::from_f32(self.to_f32().signum())
            }

            #[inline(always)]
            pub fn min(self, other: Self) -> Self {
                Self::from_f32(self.to_f32().min(other.to_f32()))
            }

            #[inline(always)]
            pub fn max(self, other: Self) -> Self {
                Self::from_f32(self.to_f32().max(other.to_f32()))
            }

            #[inline(always)]
            pub fn clamp(self, min: Self, max: Self) -> Self {
                Self::from_f32(self.to_f32().clamp(min.to_f32(), max.to_f32()))
            }

            #[inline(always)]
            pub fn recip(self) -> Self {
                Self::from_f32(self.to_f32().recip())
            }

            #[inline(always)]
            pub fn floor(self) -> Self {
                Self::from_f32(self.to_f32().floor())
            }

            #[inline(always)]
            pub fn ceil(self) -> Self {
                Self::from_f32(self.to_f32().ceil())
            }

            #[inline(always)]
            pub fn round(self) -> Self {
                Self::from_f32(self.to_f32().round())
            }

            #[inline(always)]
            pub fn round_ties_even(self) -> Self {
                Self::from_f32(self.to_f32().round_ties_even())
            }

            #[inline(always)]
            pub fn trunc(self) -> Self {
                Self::from_f32(self.to_f32().trunc())
            }

            /// Returns the fractional part (`self - self.trunc()`), matching Rust `f32::fract`.
            ///
            /// For GLSL/GPU positive fractional part (`x - x.floor()`), use `crate::math::fract`.
            #[inline(always)]
            pub fn fract(self) -> Self {
                Self::from_f32(self.to_f32().fract())
            }

            #[inline(always)]
            pub fn mul_add(self, a: Self, b: Self) -> Self {
                Self::from_f32(self.to_f32().mul_add(a.to_f32(), b.to_f32()))
            }

            #[inline(always)]
            pub fn sqrt(self) -> Self {
                Self::from_f32(self.to_f32().sqrt())
            }

            #[inline(always)]
            pub fn cbrt(self) -> Self {
                Self::from_f32(self.to_f32().cbrt())
            }

            #[inline(always)]
            pub fn hypot(self, other: Self) -> Self {
                Self::from_f32(self.to_f32().hypot(other.to_f32()))
            }

            #[inline(always)]
            pub fn powf(self, n: Self) -> Self {
                Self::from_f32(self.to_f32().powf(n.to_f32()))
            }

            #[inline(always)]
            pub fn powi(self, n: i32) -> Self {
                Self::from_f32(self.to_f32().powi(n))
            }

            #[inline(always)]
            pub fn exp(self) -> Self {
                Self::from_f32(self.to_f32().exp())
            }

            #[inline(always)]
            pub fn exp2(self) -> Self {
                Self::from_f32(self.to_f32().exp2())
            }

            #[inline(always)]
            pub fn ln(self) -> Self {
                Self::from_f32(self.to_f32().ln())
            }

            #[inline(always)]
            pub fn log2(self) -> Self {
                Self::from_f32(self.to_f32().log2())
            }

            #[inline(always)]
            pub fn log10(self) -> Self {
                Self::from_f32(self.to_f32().log10())
            }

            #[inline(always)]
            pub fn sin(self) -> Self {
                Self::from_f32(self.to_f32().sin())
            }

            #[inline(always)]
            pub fn cos(self) -> Self {
                Self::from_f32(self.to_f32().cos())
            }

            #[inline(always)]
            pub fn tan(self) -> Self {
                Self::from_f32(self.to_f32().tan())
            }

            #[inline(always)]
            pub fn asin(self) -> Self {
                Self::from_f32(self.to_f32().asin())
            }

            #[inline(always)]
            pub fn acos(self) -> Self {
                Self::from_f32(self.to_f32().acos())
            }

            #[inline(always)]
            pub fn atan(self) -> Self {
                Self::from_f32(self.to_f32().atan())
            }

            #[inline(always)]
            pub fn atan2(self, other: Self) -> Self {
                Self::from_f32(self.to_f32().atan2(other.to_f32()))
            }

            #[inline(always)]
            pub fn sinh(self) -> Self {
                Self::from_f32(self.to_f32().sinh())
            }

            #[inline(always)]
            pub fn cosh(self) -> Self {
                Self::from_f32(self.to_f32().cosh())
            }

            #[inline(always)]
            pub fn tanh(self) -> Self {
                Self::from_f32(self.to_f32().tanh())
            }

            #[inline(always)]
            pub fn to_radians(self) -> Self {
                Self::from_f32(self.to_f32().to_radians())
            }

            #[inline(always)]
            pub fn to_degrees(self) -> Self {
                Self::from_f32(self.to_f32().to_degrees())
            }
        }

        impl From<f32> for $ty {
            #[inline(always)]
            fn from(val: f32) -> Self {
                Self::from_f32(val)
            }
        }

        impl From<$ty> for f32 {
            #[inline(always)]
            fn from(val: $ty) -> Self {
                val.to_f32()
            }
        }

        impl From<$ty> for f64 {
            #[inline(always)]
            fn from(val: $ty) -> Self {
                val.to_f32() as f64
            }
        }

        impl From<i8> for $ty {
            #[inline(always)]
            fn from(val: i8) -> Self {
                Self::from_f32(val as f32)
            }
        }

        impl From<u8> for $ty {
            #[inline(always)]
            fn from(val: u8) -> Self {
                Self::from_f32(val as f32)
            }
        }

        impl PartialEq for $ty {
            #[inline(always)]
            fn eq(&self, other: &Self) -> bool {
                self.to_f32() == other.to_f32()
            }
        }

        impl PartialOrd for $ty {
            #[inline(always)]
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                self.to_f32().partial_cmp(&other.to_f32())
            }
        }

        impl Add for $ty {
            type Output = Self;
            #[inline(always)]
            fn add(self, rhs: Self) -> Self::Output {
                Self::from_f32(self.to_f32() + rhs.to_f32())
            }
        }

        impl Sub for $ty {
            type Output = Self;
            #[inline(always)]
            fn sub(self, rhs: Self) -> Self::Output {
                Self::from_f32(self.to_f32() - rhs.to_f32())
            }
        }

        impl Mul for $ty {
            type Output = Self;
            #[inline(always)]
            fn mul(self, rhs: Self) -> Self::Output {
                Self::from_f32(self.to_f32() * rhs.to_f32())
            }
        }

        impl Div for $ty {
            type Output = Self;
            #[inline(always)]
            fn div(self, rhs: Self) -> Self::Output {
                Self::from_f32(self.to_f32() / rhs.to_f32())
            }
        }

        impl Rem for $ty {
            type Output = Self;
            #[inline(always)]
            fn rem(self, rhs: Self) -> Self::Output {
                Self::from_f32(self.to_f32() % rhs.to_f32())
            }
        }

        impl Neg for $ty {
            type Output = Self;
            #[inline(always)]
            fn neg(self) -> Self::Output {
                Self(self.0 ^ 0x8000)
            }
        }

        impl AddAssign for $ty {
            #[inline(always)]
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl SubAssign for $ty {
            #[inline(always)]
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        impl MulAssign for $ty {
            #[inline(always)]
            fn mul_assign(&mut self, rhs: Self) {
                *self = *self * rhs;
            }
        }

        impl DivAssign for $ty {
            #[inline(always)]
            fn div_assign(&mut self, rhs: Self) {
                *self = *self / rhs;
            }
        }

        impl RemAssign for $ty {
            #[inline(always)]
            fn rem_assign(&mut self, rhs: Self) {
                *self = *self % rhs;
            }
        }

        impl Sum for $ty {
            #[inline(always)]
            fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
                Self::from_f32(iter.map(Self::to_f32).sum())
            }
        }

        impl<'a> Sum<&'a Self> for $ty {
            #[inline(always)]
            fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
                Self::from_f32(iter.map(|v| v.to_f32()).sum())
            }
        }

        impl Product for $ty {
            #[inline(always)]
            fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
                Self::from_f32(iter.map(Self::to_f32).product())
            }
        }

        impl<'a> Product<&'a Self> for $ty {
            #[inline(always)]
            fn product<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
                Self::from_f32(iter.map(|v| v.to_f32()).product())
            }
        }

        impl fmt::Debug for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(&self.to_f32(), f)
            }
        }

        impl fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.to_f32(), f)
            }
        }
    };
}

impl_half_float_common!(F16);
impl_half_float_common!(Bf16);
