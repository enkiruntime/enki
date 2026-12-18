//! Low-level bitfield manipulation, vector packing/unpacking, and 16-bit float types.

pub mod half;
pub mod pack;
pub mod unpack;

pub use half::{Bf16, F16};

use crate::intrinsics::bits::{
    __enki_bitfield_extract_i32, __enki_bitfield_extract_u32, __enki_bitfield_insert_u32,
    __enki_mul_hi_i32, __enki_mul_hi_i64, __enki_mul_hi_u32, __enki_mul_hi_u64,
};

mod private {
    pub trait Sealed {}

    impl Sealed for u32 {}
    impl Sealed for i32 {}
    impl Sealed for u64 {}
    impl Sealed for i64 {}
    impl Sealed for usize {}
    impl Sealed for isize {}
}

/// Integer types supporting hardware bitfield extraction (`bit_extract` / `bits::extract`).
pub trait BitField: private::Sealed + Copy {
    /// Extracts `count` bits starting at `offset` (zero-extended for unsigned, sign-extended for signed).
    fn bit_extract(self, offset: u32, count: u32) -> Self;
}

impl BitField for u32 {
    #[inline(always)]
    fn bit_extract(self, offset: u32, count: u32) -> Self {
        __enki_bitfield_extract_u32(self, offset, count)
    }
}

impl BitField for i32 {
    #[inline(always)]
    fn bit_extract(self, offset: u32, count: u32) -> Self {
        __enki_bitfield_extract_i32(self, offset, count)
    }
}

/// Integer types supporting hardware bitfield insertion (`bit_insert`).
pub trait BitInsert: private::Sealed + Copy {
    /// Inserts the lower `count` bits of `insert` into `self` starting at bit `offset`.
    fn bit_insert(self, insert: Self, offset: u32, count: u32) -> Self;
}

impl BitInsert for u32 {
    #[inline(always)]
    fn bit_insert(self, insert: Self, offset: u32, count: u32) -> Self {
        __enki_bitfield_insert_u32(self, insert, offset, count)
    }
}

/// Extracts `count` bits from `val` starting at `offset`.
///
/// Zero-extends `u32` and sign-extends `i32`, matching GLSL/SPIR-V `bitfieldExtract`.
#[inline(always)]
pub fn extract<T: BitField>(val: T, offset: u32, count: u32) -> T {
    val.bit_extract(offset, count)
}

/// Inserts the lower `count` bits of `insert` into `base` starting at bit `offset`.
///
/// Matches GLSL/SPIR-V `bitfieldInsert`.
#[inline(always)]
pub fn insert(base: u32, insert: u32, offset: u32, count: u32) -> u32 {
    base.bit_insert(insert, offset, count)
}

/// Types supporting high-half multiplication (`mul_hi`).
pub trait MulHi: private::Sealed + Copy {
    /// Computes the upper half of the full-precision product of `self` and `other`.
    fn mul_hi(self, other: Self) -> Self;
}

impl MulHi for u32 {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        __enki_mul_hi_u32(self, other)
    }
}

impl MulHi for i32 {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        __enki_mul_hi_i32(self, other)
    }
}

impl MulHi for u64 {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        __enki_mul_hi_u64(self, other)
    }
}

impl MulHi for i64 {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        __enki_mul_hi_i64(self, other)
    }
}

#[cfg(target_pointer_width = "64")]
impl MulHi for usize {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        (self as u64).mul_hi(other as u64) as Self
    }
}

#[cfg(target_pointer_width = "64")]
impl MulHi for isize {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        (self as i64).mul_hi(other as i64) as Self
    }
}

#[cfg(target_pointer_width = "32")]
impl MulHi for usize {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        (self as u32).mul_hi(other as u32) as Self
    }
}

#[cfg(target_pointer_width = "32")]
impl MulHi for isize {
    #[inline(always)]
    fn mul_hi(self, other: Self) -> Self {
        (self as i32).mul_hi(other as i32) as Self
    }
}

/// Computes the upper half of the product of `a` and `b` without overflowing.
///
/// Ideal for high-speed integer RNGs (e.g., PCG, Philox) and hashing algorithms.
#[inline(always)]
pub fn mul_hi<T: MulHi>(a: T, b: T) -> T {
    a.mul_hi(b)
}
