use super::basic::{Leader, with_leader};
use crate::bits::{Bf16, F16};
use crate::intrinsics::subgroup::*;

/// Numeric types supporting hardware subgroup reductions (`sum`, `product`, `min`, `max`),
/// inclusive/exclusive prefix scans, and clustered reductions.
pub trait SubgroupNum: Copy + 'static {
    #[doc(hidden)]
    fn __sg_sum(self) -> Self;
    #[doc(hidden)]
    fn __sg_product(self) -> Self;
    #[doc(hidden)]
    fn __sg_min(self) -> Self;
    #[doc(hidden)]
    fn __sg_max(self) -> Self;

    #[doc(hidden)]
    fn __sg_inclusive_sum(self) -> Self;
    #[doc(hidden)]
    fn __sg_exclusive_sum(self) -> Self;
    #[doc(hidden)]
    fn __sg_inclusive_product(self) -> Self;
    #[doc(hidden)]
    fn __sg_exclusive_product(self) -> Self;
    #[doc(hidden)]
    fn __sg_inclusive_min(self) -> Self;
    #[doc(hidden)]
    fn __sg_exclusive_min(self) -> Self;
    #[doc(hidden)]
    fn __sg_inclusive_max(self) -> Self;
    #[doc(hidden)]
    fn __sg_exclusive_max(self) -> Self;

    #[doc(hidden)]
    fn __sg_clustered_sum(self, cluster_size: u32) -> Self;
    #[doc(hidden)]
    fn __sg_clustered_product(self, cluster_size: u32) -> Self;
    #[doc(hidden)]
    fn __sg_clustered_min(self, cluster_size: u32) -> Self;
    #[doc(hidden)]
    fn __sg_clustered_max(self, cluster_size: u32) -> Self;
}

/// Integer types supporting hardware subgroup bitwise reductions, scans, and clustered ops.
pub trait SubgroupInt: SubgroupNum {
    #[doc(hidden)]
    fn __sg_bit_and(self) -> Self;
    #[doc(hidden)]
    fn __sg_bit_or(self) -> Self;
    #[doc(hidden)]
    fn __sg_bit_xor(self) -> Self;

    #[doc(hidden)]
    fn __sg_inclusive_bit_and(self) -> Self;
    #[doc(hidden)]
    fn __sg_exclusive_bit_and(self) -> Self;
    #[doc(hidden)]
    fn __sg_inclusive_bit_or(self) -> Self;
    #[doc(hidden)]
    fn __sg_exclusive_bit_or(self) -> Self;
    #[doc(hidden)]
    fn __sg_inclusive_bit_xor(self) -> Self;
    #[doc(hidden)]
    fn __sg_exclusive_bit_xor(self) -> Self;

    #[doc(hidden)]
    fn __sg_clustered_bit_and(self, cluster_size: u32) -> Self;
    #[doc(hidden)]
    fn __sg_clustered_bit_or(self, cluster_size: u32) -> Self;
    #[doc(hidden)]
    fn __sg_clustered_bit_xor(self, cluster_size: u32) -> Self;
}

macro_rules! impl_subgroup_num {
    (
        $ty:ty => {
            sum: $sum:ident, product: $prod:ident, min: $min:ident, max: $max:ident,
            inc_sum: $isum:ident, exc_sum: $esum:ident,
            inc_prod: $iprod:ident, exc_prod: $eprod:ident,
            inc_min: $imin:ident, exc_min: $emin:ident,
            inc_max: $imax:ident, exc_max: $emax:ident,
            clu_sum: $csum:ident, clu_prod: $cprod:ident,
            clu_min: $cmin:ident, clu_max: $cmax:ident $(,)?
        }
    ) => {
        impl SubgroupNum for $ty {
            #[inline(always)]
            fn __sg_sum(self) -> Self {
                $sum(self)
            }
            #[inline(always)]
            fn __sg_product(self) -> Self {
                $prod(self)
            }
            #[inline(always)]
            fn __sg_min(self) -> Self {
                $min(self)
            }
            #[inline(always)]
            fn __sg_max(self) -> Self {
                $max(self)
            }
            #[inline(always)]
            fn __sg_inclusive_sum(self) -> Self {
                $isum(self)
            }
            #[inline(always)]
            fn __sg_exclusive_sum(self) -> Self {
                $esum(self)
            }
            #[inline(always)]
            fn __sg_inclusive_product(self) -> Self {
                $iprod(self)
            }
            #[inline(always)]
            fn __sg_exclusive_product(self) -> Self {
                $eprod(self)
            }
            #[inline(always)]
            fn __sg_inclusive_min(self) -> Self {
                $imin(self)
            }
            #[inline(always)]
            fn __sg_exclusive_min(self) -> Self {
                $emin(self)
            }
            #[inline(always)]
            fn __sg_inclusive_max(self) -> Self {
                $imax(self)
            }
            #[inline(always)]
            fn __sg_exclusive_max(self) -> Self {
                $emax(self)
            }
            #[inline(always)]
            fn __sg_clustered_sum(self, cluster_size: u32) -> Self {
                $csum(self, cluster_size)
            }
            #[inline(always)]
            fn __sg_clustered_product(self, cluster_size: u32) -> Self {
                $cprod(self, cluster_size)
            }
            #[inline(always)]
            fn __sg_clustered_min(self, cluster_size: u32) -> Self {
                $cmin(self, cluster_size)
            }
            #[inline(always)]
            fn __sg_clustered_max(self, cluster_size: u32) -> Self {
                $cmax(self, cluster_size)
            }
        }
    };
}

macro_rules! impl_subgroup_int {
    (
        $ty:ty => {
            and: $and:ident, or: $or:ident, xor: $xor:ident,
            inc_and: $iand:ident, exc_and: $eand:ident,
            inc_or: $ior:ident, exc_or: $eor:ident,
            inc_xor: $ixor:ident, exc_xor: $exor:ident,
            clu_and: $cand:ident, clu_or: $cor:ident, clu_xor: $cxor:ident $(,)?
        }
    ) => {
        impl SubgroupInt for $ty {
            #[inline(always)]
            fn __sg_bit_and(self) -> Self {
                $and(self)
            }
            #[inline(always)]
            fn __sg_bit_or(self) -> Self {
                $or(self)
            }
            #[inline(always)]
            fn __sg_bit_xor(self) -> Self {
                $xor(self)
            }
            #[inline(always)]
            fn __sg_inclusive_bit_and(self) -> Self {
                $iand(self)
            }
            #[inline(always)]
            fn __sg_exclusive_bit_and(self) -> Self {
                $eand(self)
            }
            #[inline(always)]
            fn __sg_inclusive_bit_or(self) -> Self {
                $ior(self)
            }
            #[inline(always)]
            fn __sg_exclusive_bit_or(self) -> Self {
                $eor(self)
            }
            #[inline(always)]
            fn __sg_inclusive_bit_xor(self) -> Self {
                $ixor(self)
            }
            #[inline(always)]
            fn __sg_exclusive_bit_xor(self) -> Self {
                $exor(self)
            }
            #[inline(always)]
            fn __sg_clustered_bit_and(self, cluster_size: u32) -> Self {
                $cand(self, cluster_size)
            }
            #[inline(always)]
            fn __sg_clustered_bit_or(self, cluster_size: u32) -> Self {
                $cor(self, cluster_size)
            }
            #[inline(always)]
            fn __sg_clustered_bit_xor(self, cluster_size: u32) -> Self {
                $cxor(self, cluster_size)
            }
        }
    };
}

impl_subgroup_num!(i32 => {
    sum: __enki_subgroup_add_i32, product: __enki_subgroup_mul_i32,
    min: __enki_subgroup_min_i32, max: __enki_subgroup_max_i32,
    inc_sum: __enki_subgroup_inclusive_add_i32, exc_sum: __enki_subgroup_exclusive_add_i32,
    inc_prod: __enki_subgroup_inclusive_mul_i32, exc_prod: __enki_subgroup_exclusive_mul_i32,
    inc_min: __enki_subgroup_inclusive_min_i32, exc_min: __enki_subgroup_exclusive_min_i32,
    inc_max: __enki_subgroup_inclusive_max_i32, exc_max: __enki_subgroup_exclusive_max_i32,
    clu_sum: __enki_subgroup_clustered_add_i32, clu_prod: __enki_subgroup_clustered_mul_i32,
    clu_min: __enki_subgroup_clustered_min_i32, clu_max: __enki_subgroup_clustered_max_i32,
});
impl_subgroup_int!(i32 => {
    and: __enki_subgroup_and_i32, or: __enki_subgroup_or_i32, xor: __enki_subgroup_xor_i32,
    inc_and: __enki_subgroup_inclusive_and_i32, exc_and: __enki_subgroup_exclusive_and_i32,
    inc_or: __enki_subgroup_inclusive_or_i32, exc_or: __enki_subgroup_exclusive_or_i32,
    inc_xor: __enki_subgroup_inclusive_xor_i32, exc_xor: __enki_subgroup_exclusive_xor_i32,
    clu_and: __enki_subgroup_clustered_and_i32, clu_or: __enki_subgroup_clustered_or_i32,
    clu_xor: __enki_subgroup_clustered_xor_i32,
});

impl_subgroup_num!(u32 => {
    sum: __enki_subgroup_add_u32, product: __enki_subgroup_mul_u32,
    min: __enki_subgroup_min_u32, max: __enki_subgroup_max_u32,
    inc_sum: __enki_subgroup_inclusive_add_u32, exc_sum: __enki_subgroup_exclusive_add_u32,
    inc_prod: __enki_subgroup_inclusive_mul_u32, exc_prod: __enki_subgroup_exclusive_mul_u32,
    inc_min: __enki_subgroup_inclusive_min_u32, exc_min: __enki_subgroup_exclusive_min_u32,
    inc_max: __enki_subgroup_inclusive_max_u32, exc_max: __enki_subgroup_exclusive_max_u32,
    clu_sum: __enki_subgroup_clustered_add_u32, clu_prod: __enki_subgroup_clustered_mul_u32,
    clu_min: __enki_subgroup_clustered_min_u32, clu_max: __enki_subgroup_clustered_max_u32,
});
impl_subgroup_int!(u32 => {
    and: __enki_subgroup_and_u32, or: __enki_subgroup_or_u32, xor: __enki_subgroup_xor_u32,
    inc_and: __enki_subgroup_inclusive_and_u32, exc_and: __enki_subgroup_exclusive_and_u32,
    inc_or: __enki_subgroup_inclusive_or_u32, exc_or: __enki_subgroup_exclusive_or_u32,
    inc_xor: __enki_subgroup_inclusive_xor_u32, exc_xor: __enki_subgroup_exclusive_xor_u32,
    clu_and: __enki_subgroup_clustered_and_u32, clu_or: __enki_subgroup_clustered_or_u32,
    clu_xor: __enki_subgroup_clustered_xor_u32,
});

impl_subgroup_num!(f32 => {
    sum: __enki_subgroup_add_f32, product: __enki_subgroup_mul_f32,
    min: __enki_subgroup_min_f32, max: __enki_subgroup_max_f32,
    inc_sum: __enki_subgroup_inclusive_add_f32, exc_sum: __enki_subgroup_exclusive_add_f32,
    inc_prod: __enki_subgroup_inclusive_mul_f32, exc_prod: __enki_subgroup_exclusive_mul_f32,
    inc_min: __enki_subgroup_inclusive_min_f32, exc_min: __enki_subgroup_exclusive_min_f32,
    inc_max: __enki_subgroup_inclusive_max_f32, exc_max: __enki_subgroup_exclusive_max_f32,
    clu_sum: __enki_subgroup_clustered_add_f32, clu_prod: __enki_subgroup_clustered_mul_f32,
    clu_min: __enki_subgroup_clustered_min_f32, clu_max: __enki_subgroup_clustered_max_f32,
});

impl_subgroup_num!(i64 => {
    sum: __enki_subgroup_add_i64, product: __enki_subgroup_mul_i64,
    min: __enki_subgroup_min_i64, max: __enki_subgroup_max_i64,
    inc_sum: __enki_subgroup_inclusive_add_i64, exc_sum: __enki_subgroup_exclusive_add_i64,
    inc_prod: __enki_subgroup_inclusive_mul_i64, exc_prod: __enki_subgroup_exclusive_mul_i64,
    inc_min: __enki_subgroup_inclusive_min_i64, exc_min: __enki_subgroup_exclusive_min_i64,
    inc_max: __enki_subgroup_inclusive_max_i64, exc_max: __enki_subgroup_exclusive_max_i64,
    clu_sum: __enki_subgroup_clustered_add_i64, clu_prod: __enki_subgroup_clustered_mul_i64,
    clu_min: __enki_subgroup_clustered_min_i64, clu_max: __enki_subgroup_clustered_max_i64,
});
impl_subgroup_int!(i64 => {
    and: __enki_subgroup_and_i64, or: __enki_subgroup_or_i64, xor: __enki_subgroup_xor_i64,
    inc_and: __enki_subgroup_inclusive_and_i64, exc_and: __enki_subgroup_exclusive_and_i64,
    inc_or: __enki_subgroup_inclusive_or_i64, exc_or: __enki_subgroup_exclusive_or_i64,
    inc_xor: __enki_subgroup_inclusive_xor_i64, exc_xor: __enki_subgroup_exclusive_xor_i64,
    clu_and: __enki_subgroup_clustered_and_i64, clu_or: __enki_subgroup_clustered_or_i64,
    clu_xor: __enki_subgroup_clustered_xor_i64,
});

impl_subgroup_num!(u64 => {
    sum: __enki_subgroup_add_u64, product: __enki_subgroup_mul_u64,
    min: __enki_subgroup_min_u64, max: __enki_subgroup_max_u64,
    inc_sum: __enki_subgroup_inclusive_add_u64, exc_sum: __enki_subgroup_exclusive_add_u64,
    inc_prod: __enki_subgroup_inclusive_mul_u64, exc_prod: __enki_subgroup_exclusive_mul_u64,
    inc_min: __enki_subgroup_inclusive_min_u64, exc_min: __enki_subgroup_exclusive_min_u64,
    inc_max: __enki_subgroup_inclusive_max_u64, exc_max: __enki_subgroup_exclusive_max_u64,
    clu_sum: __enki_subgroup_clustered_add_u64, clu_prod: __enki_subgroup_clustered_mul_u64,
    clu_min: __enki_subgroup_clustered_min_u64, clu_max: __enki_subgroup_clustered_max_u64,
});
impl_subgroup_int!(u64 => {
    and: __enki_subgroup_and_u64, or: __enki_subgroup_or_u64, xor: __enki_subgroup_xor_u64,
    inc_and: __enki_subgroup_inclusive_and_u64, exc_and: __enki_subgroup_exclusive_and_u64,
    inc_or: __enki_subgroup_inclusive_or_u64, exc_or: __enki_subgroup_exclusive_or_u64,
    inc_xor: __enki_subgroup_inclusive_xor_u64, exc_xor: __enki_subgroup_exclusive_xor_u64,
    clu_and: __enki_subgroup_clustered_and_u64, clu_or: __enki_subgroup_clustered_or_u64,
    clu_xor: __enki_subgroup_clustered_xor_u64,
});

impl_subgroup_num!(f64 => {
    sum: __enki_subgroup_add_f64, product: __enki_subgroup_mul_f64,
    min: __enki_subgroup_min_f64, max: __enki_subgroup_max_f64,
    inc_sum: __enki_subgroup_inclusive_add_f64, exc_sum: __enki_subgroup_exclusive_add_f64,
    inc_prod: __enki_subgroup_inclusive_mul_f64, exc_prod: __enki_subgroup_exclusive_mul_f64,
    inc_min: __enki_subgroup_inclusive_min_f64, exc_min: __enki_subgroup_exclusive_min_f64,
    inc_max: __enki_subgroup_inclusive_max_f64, exc_max: __enki_subgroup_exclusive_max_f64,
    clu_sum: __enki_subgroup_clustered_add_f64, clu_prod: __enki_subgroup_clustered_mul_f64,
    clu_min: __enki_subgroup_clustered_min_f64, clu_max: __enki_subgroup_clustered_max_f64,
});

macro_rules! impl_narrow_int {
    ($self_ty:ty => $backing:ty) => {
        impl SubgroupNum for $self_ty {
            #[inline(always)]
            fn __sg_sum(self) -> Self {
                (self as $backing).__sg_sum() as Self
            }
            #[inline(always)]
            fn __sg_product(self) -> Self {
                (self as $backing).__sg_product() as Self
            }
            #[inline(always)]
            fn __sg_min(self) -> Self {
                (self as $backing).__sg_min() as Self
            }
            #[inline(always)]
            fn __sg_max(self) -> Self {
                (self as $backing).__sg_max() as Self
            }
            #[inline(always)]
            fn __sg_inclusive_sum(self) -> Self {
                (self as $backing).__sg_inclusive_sum() as Self
            }
            #[inline(always)]
            fn __sg_exclusive_sum(self) -> Self {
                (self as $backing).__sg_exclusive_sum() as Self
            }
            #[inline(always)]
            fn __sg_inclusive_product(self) -> Self {
                (self as $backing).__sg_inclusive_product() as Self
            }
            #[inline(always)]
            fn __sg_exclusive_product(self) -> Self {
                (self as $backing).__sg_exclusive_product() as Self
            }
            #[inline(always)]
            fn __sg_inclusive_min(self) -> Self {
                (self as $backing).__sg_inclusive_min() as Self
            }
            #[inline(always)]
            fn __sg_exclusive_min(self) -> Self {
                (self as $backing)
                    .__sg_exclusive_min()
                    .clamp(<$self_ty>::MIN as $backing, <$self_ty>::MAX as $backing) as Self
            }
            #[inline(always)]
            fn __sg_inclusive_max(self) -> Self {
                (self as $backing).__sg_inclusive_max() as Self
            }
            #[inline(always)]
            fn __sg_exclusive_max(self) -> Self {
                (self as $backing)
                    .__sg_exclusive_max()
                    .clamp(<$self_ty>::MIN as $backing, <$self_ty>::MAX as $backing) as Self
            }
            #[inline(always)]
            fn __sg_clustered_sum(self, cluster_size: u32) -> Self {
                (self as $backing).__sg_clustered_sum(cluster_size) as Self
            }
            #[inline(always)]
            fn __sg_clustered_product(self, cluster_size: u32) -> Self {
                (self as $backing).__sg_clustered_product(cluster_size) as Self
            }
            #[inline(always)]
            fn __sg_clustered_min(self, cluster_size: u32) -> Self {
                (self as $backing).__sg_clustered_min(cluster_size) as Self
            }
            #[inline(always)]
            fn __sg_clustered_max(self, cluster_size: u32) -> Self {
                (self as $backing).__sg_clustered_max(cluster_size) as Self
            }
        }

        impl SubgroupInt for $self_ty {
            #[inline(always)]
            fn __sg_bit_and(self) -> Self {
                (self as $backing).__sg_bit_and() as Self
            }
            #[inline(always)]
            fn __sg_bit_or(self) -> Self {
                (self as $backing).__sg_bit_or() as Self
            }
            #[inline(always)]
            fn __sg_bit_xor(self) -> Self {
                (self as $backing).__sg_bit_xor() as Self
            }
            #[inline(always)]
            fn __sg_inclusive_bit_and(self) -> Self {
                (self as $backing).__sg_inclusive_bit_and() as Self
            }
            #[inline(always)]
            fn __sg_exclusive_bit_and(self) -> Self {
                (self as $backing).__sg_exclusive_bit_and() as Self
            }
            #[inline(always)]
            fn __sg_inclusive_bit_or(self) -> Self {
                (self as $backing).__sg_inclusive_bit_or() as Self
            }
            #[inline(always)]
            fn __sg_exclusive_bit_or(self) -> Self {
                (self as $backing).__sg_exclusive_bit_or() as Self
            }
            #[inline(always)]
            fn __sg_inclusive_bit_xor(self) -> Self {
                (self as $backing).__sg_inclusive_bit_xor() as Self
            }
            #[inline(always)]
            fn __sg_exclusive_bit_xor(self) -> Self {
                (self as $backing).__sg_exclusive_bit_xor() as Self
            }
            #[inline(always)]
            fn __sg_clustered_bit_and(self, cluster_size: u32) -> Self {
                (self as $backing).__sg_clustered_bit_and(cluster_size) as Self
            }
            #[inline(always)]
            fn __sg_clustered_bit_or(self, cluster_size: u32) -> Self {
                (self as $backing).__sg_clustered_bit_or(cluster_size) as Self
            }
            #[inline(always)]
            fn __sg_clustered_bit_xor(self, cluster_size: u32) -> Self {
                (self as $backing).__sg_clustered_bit_xor(cluster_size) as Self
            }
        }
    };
}

impl_narrow_int!(u8 => u32);
impl_narrow_int!(i8 => i32);
impl_narrow_int!(u16 => u32);
impl_narrow_int!(i16 => i32);

#[cfg(target_pointer_width = "64")]
impl_narrow_int!(usize => u64);
#[cfg(target_pointer_width = "64")]
impl_narrow_int!(isize => i64);

#[cfg(target_pointer_width = "32")]
impl_narrow_int!(usize => u32);
#[cfg(target_pointer_width = "32")]
impl_narrow_int!(isize => i32);

macro_rules! impl_half_num {
    ($ty:ty) => {
        impl SubgroupNum for $ty {
            #[inline(always)]
            fn __sg_sum(self) -> Self {
                Self::from_f32(self.to_f32().__sg_sum())
            }
            #[inline(always)]
            fn __sg_product(self) -> Self {
                Self::from_f32(self.to_f32().__sg_product())
            }
            #[inline(always)]
            fn __sg_min(self) -> Self {
                Self::from_f32(self.to_f32().__sg_min())
            }
            #[inline(always)]
            fn __sg_max(self) -> Self {
                Self::from_f32(self.to_f32().__sg_max())
            }
            #[inline(always)]
            fn __sg_inclusive_sum(self) -> Self {
                Self::from_f32(self.to_f32().__sg_inclusive_sum())
            }
            #[inline(always)]
            fn __sg_exclusive_sum(self) -> Self {
                Self::from_f32(self.to_f32().__sg_exclusive_sum())
            }
            #[inline(always)]
            fn __sg_inclusive_product(self) -> Self {
                Self::from_f32(self.to_f32().__sg_inclusive_product())
            }
            #[inline(always)]
            fn __sg_exclusive_product(self) -> Self {
                Self::from_f32(self.to_f32().__sg_exclusive_product())
            }
            #[inline(always)]
            fn __sg_inclusive_min(self) -> Self {
                Self::from_f32(self.to_f32().__sg_inclusive_min())
            }
            #[inline(always)]
            fn __sg_exclusive_min(self) -> Self {
                Self::from_f32(self.to_f32().__sg_exclusive_min())
            }
            #[inline(always)]
            fn __sg_inclusive_max(self) -> Self {
                Self::from_f32(self.to_f32().__sg_inclusive_max())
            }
            #[inline(always)]
            fn __sg_exclusive_max(self) -> Self {
                Self::from_f32(self.to_f32().__sg_exclusive_max())
            }
            #[inline(always)]
            fn __sg_clustered_sum(self, cluster_size: u32) -> Self {
                Self::from_f32(self.to_f32().__sg_clustered_sum(cluster_size))
            }
            #[inline(always)]
            fn __sg_clustered_product(self, cluster_size: u32) -> Self {
                Self::from_f32(self.to_f32().__sg_clustered_product(cluster_size))
            }
            #[inline(always)]
            fn __sg_clustered_min(self, cluster_size: u32) -> Self {
                Self::from_f32(self.to_f32().__sg_clustered_min(cluster_size))
            }
            #[inline(always)]
            fn __sg_clustered_max(self, cluster_size: u32) -> Self {
                Self::from_f32(self.to_f32().__sg_clustered_max(cluster_size))
            }
        }
    };
}

impl_half_num!(F16);
impl_half_num!(Bf16);

impl<T: SubgroupNum, const N: usize> SubgroupNum for [T; N] {
    #[inline(always)]
    fn __sg_sum(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_sum();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_product(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_product();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_min(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_min();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_max(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_max();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_inclusive_sum(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_inclusive_sum();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_exclusive_sum(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_exclusive_sum();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_inclusive_product(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_inclusive_product();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_exclusive_product(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_exclusive_product();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_inclusive_min(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_inclusive_min();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_exclusive_min(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_exclusive_min();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_inclusive_max(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_inclusive_max();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_exclusive_max(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_exclusive_max();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_clustered_sum(mut self, cluster_size: u32) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_clustered_sum(cluster_size);
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_clustered_product(mut self, cluster_size: u32) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_clustered_product(cluster_size);
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_clustered_min(mut self, cluster_size: u32) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_clustered_min(cluster_size);
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_clustered_max(mut self, cluster_size: u32) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_clustered_max(cluster_size);
            i += 1;
        }
        self
    }
}

impl<T: SubgroupInt, const N: usize> SubgroupInt for [T; N] {
    #[inline(always)]
    fn __sg_bit_and(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_bit_and();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_bit_or(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_bit_or();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_bit_xor(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_bit_xor();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_inclusive_bit_and(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_inclusive_bit_and();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_exclusive_bit_and(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_exclusive_bit_and();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_inclusive_bit_or(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_inclusive_bit_or();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_exclusive_bit_or(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_exclusive_bit_or();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_inclusive_bit_xor(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_inclusive_bit_xor();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_exclusive_bit_xor(mut self) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_exclusive_bit_xor();
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_clustered_bit_and(mut self, cluster_size: u32) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_clustered_bit_and(cluster_size);
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_clustered_bit_or(mut self, cluster_size: u32) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_clustered_bit_or(cluster_size);
            i += 1;
        }
        self
    }
    #[inline(always)]
    fn __sg_clustered_bit_xor(mut self, cluster_size: u32) -> Self {
        let mut i = 0;
        while i < N {
            self[i] = self[i].__sg_clustered_bit_xor(cluster_size);
            i += 1;
        }
        self
    }
}

// =========================================================================
// Public Reduction Functions
// =========================================================================
#[inline(always)]
pub fn sum<T: SubgroupNum>(val: T) -> T {
    val.__sg_sum()
}
#[inline(always)]
pub fn product<T: SubgroupNum>(val: T) -> T {
    val.__sg_product()
}
#[inline(always)]
pub fn min<T: SubgroupNum>(val: T) -> T {
    val.__sg_min()
}
#[inline(always)]
pub fn max<T: SubgroupNum>(val: T) -> T {
    val.__sg_max()
}

#[inline(always)]
pub fn bit_and<T: SubgroupInt>(val: T) -> T {
    val.__sg_bit_and()
}
#[inline(always)]
pub fn bit_or<T: SubgroupInt>(val: T) -> T {
    val.__sg_bit_or()
}
#[inline(always)]
pub fn bit_xor<T: SubgroupInt>(val: T) -> T {
    val.__sg_bit_xor()
}

#[inline(always)]
pub fn logical_and(pred: bool) -> bool {
    (u32::from(pred).__sg_bit_and() & 1) != 0
}
#[inline(always)]
pub fn logical_or(pred: bool) -> bool {
    (u32::from(pred).__sg_bit_or() & 1) != 0
}
#[inline(always)]
pub fn logical_xor(pred: bool) -> bool {
    (u32::from(pred).__sg_bit_xor() & 1) != 0
}

// =========================================================================
// Safe Leader-Aggregated Combinators
// =========================================================================
#[inline(always)]
pub fn reduce_to_leader<T, R>(
    val: T,
    reduce_fn: impl FnOnce(T) -> T,
    f: impl FnOnce(Leader, T) -> R,
) -> Option<R> {
    let reduced = reduce_fn(val);
    with_leader(|leader| f(leader, reduced))
}

#[inline(always)]
pub fn sum_to_leader<T: SubgroupNum, R>(val: T, f: impl FnOnce(Leader, T) -> R) -> Option<R> {
    reduce_to_leader(val, sum, f)
}

#[inline(always)]
pub fn min_to_leader<T: SubgroupNum, R>(val: T, f: impl FnOnce(Leader, T) -> R) -> Option<R> {
    reduce_to_leader(val, min, f)
}

#[inline(always)]
pub fn max_to_leader<T: SubgroupNum, R>(val: T, f: impl FnOnce(Leader, T) -> R) -> Option<R> {
    reduce_to_leader(val, max, f)
}

// =========================================================================
// Inclusive & Exclusive Prefix Scans
// =========================================================================
pub mod scan {
    use super::{SubgroupInt, SubgroupNum};

    #[inline(always)]
    pub fn inclusive_sum<T: SubgroupNum>(val: T) -> T {
        val.__sg_inclusive_sum()
    }
    #[inline(always)]
    pub fn exclusive_sum<T: SubgroupNum>(val: T) -> T {
        val.__sg_exclusive_sum()
    }

    #[inline(always)]
    pub fn inclusive_product<T: SubgroupNum>(val: T) -> T {
        val.__sg_inclusive_product()
    }
    #[inline(always)]
    pub fn exclusive_product<T: SubgroupNum>(val: T) -> T {
        val.__sg_exclusive_product()
    }

    #[inline(always)]
    pub fn inclusive_min<T: SubgroupNum>(val: T) -> T {
        val.__sg_inclusive_min()
    }
    #[inline(always)]
    pub fn exclusive_min<T: SubgroupNum>(val: T) -> T {
        val.__sg_exclusive_min()
    }

    #[inline(always)]
    pub fn inclusive_max<T: SubgroupNum>(val: T) -> T {
        val.__sg_inclusive_max()
    }
    #[inline(always)]
    pub fn exclusive_max<T: SubgroupNum>(val: T) -> T {
        val.__sg_exclusive_max()
    }

    #[inline(always)]
    pub fn inclusive_bit_and<T: SubgroupInt>(val: T) -> T {
        val.__sg_inclusive_bit_and()
    }
    #[inline(always)]
    pub fn exclusive_bit_and<T: SubgroupInt>(val: T) -> T {
        val.__sg_exclusive_bit_and()
    }

    #[inline(always)]
    pub fn inclusive_bit_or<T: SubgroupInt>(val: T) -> T {
        val.__sg_inclusive_bit_or()
    }
    #[inline(always)]
    pub fn exclusive_bit_or<T: SubgroupInt>(val: T) -> T {
        val.__sg_exclusive_bit_or()
    }

    #[inline(always)]
    pub fn inclusive_bit_xor<T: SubgroupInt>(val: T) -> T {
        val.__sg_inclusive_bit_xor()
    }
    #[inline(always)]
    pub fn exclusive_bit_xor<T: SubgroupInt>(val: T) -> T {
        val.__sg_exclusive_bit_xor()
    }

    #[inline(always)]
    pub fn inclusive_logical_and(pred: bool) -> bool {
        (u32::from(pred).__sg_inclusive_bit_and() & 1) != 0
    }
    #[inline(always)]
    pub fn exclusive_logical_and(pred: bool) -> bool {
        (u32::from(pred).__sg_exclusive_bit_and() & 1) != 0
    }

    #[inline(always)]
    pub fn inclusive_logical_or(pred: bool) -> bool {
        (u32::from(pred).__sg_inclusive_bit_or() & 1) != 0
    }
    #[inline(always)]
    pub fn exclusive_logical_or(pred: bool) -> bool {
        (u32::from(pred).__sg_exclusive_bit_or() & 1) != 0
    }

    #[inline(always)]
    pub fn inclusive_logical_xor(pred: bool) -> bool {
        (u32::from(pred).__sg_inclusive_bit_xor() & 1) != 0
    }
    #[inline(always)]
    pub fn exclusive_logical_xor(pred: bool) -> bool {
        (u32::from(pred).__sg_exclusive_bit_xor() & 1) != 0
    }
}

// =========================================================================
// Fluent Extension Traits
// =========================================================================
pub trait SubgroupArithmeticExt: SubgroupNum {
    #[inline(always)]
    fn sg_sum(self) -> Self {
        sum(self)
    }
    #[inline(always)]
    fn sg_product(self) -> Self {
        product(self)
    }
    #[inline(always)]
    fn sg_min(self) -> Self {
        min(self)
    }
    #[inline(always)]
    fn sg_max(self) -> Self {
        max(self)
    }
    #[inline(always)]
    fn sg_inclusive_sum(self) -> Self {
        scan::inclusive_sum(self)
    }
    #[inline(always)]
    fn sg_exclusive_sum(self) -> Self {
        scan::exclusive_sum(self)
    }
    #[inline(always)]
    fn sg_inclusive_product(self) -> Self {
        scan::inclusive_product(self)
    }
    #[inline(always)]
    fn sg_exclusive_product(self) -> Self {
        scan::exclusive_product(self)
    }
    #[inline(always)]
    fn sg_inclusive_min(self) -> Self {
        scan::inclusive_min(self)
    }
    #[inline(always)]
    fn sg_exclusive_min(self) -> Self {
        scan::exclusive_min(self)
    }
    #[inline(always)]
    fn sg_inclusive_max(self) -> Self {
        scan::inclusive_max(self)
    }
    #[inline(always)]
    fn sg_exclusive_max(self) -> Self {
        scan::exclusive_max(self)
    }
}

impl<T: SubgroupNum> SubgroupArithmeticExt for T {}

pub trait SubgroupBitArithmeticExt: SubgroupInt {
    #[inline(always)]
    fn sg_bit_and(self) -> Self {
        bit_and(self)
    }
    #[inline(always)]
    fn sg_bit_or(self) -> Self {
        bit_or(self)
    }
    #[inline(always)]
    fn sg_bit_xor(self) -> Self {
        bit_xor(self)
    }
    #[inline(always)]
    fn sg_inclusive_bit_and(self) -> Self {
        scan::inclusive_bit_and(self)
    }
    #[inline(always)]
    fn sg_exclusive_bit_and(self) -> Self {
        scan::exclusive_bit_and(self)
    }
    #[inline(always)]
    fn sg_inclusive_bit_or(self) -> Self {
        scan::inclusive_bit_or(self)
    }
    #[inline(always)]
    fn sg_exclusive_bit_or(self) -> Self {
        scan::exclusive_bit_or(self)
    }
    #[inline(always)]
    fn sg_inclusive_bit_xor(self) -> Self {
        scan::inclusive_bit_xor(self)
    }
    #[inline(always)]
    fn sg_exclusive_bit_xor(self) -> Self {
        scan::exclusive_bit_xor(self)
    }
}

impl<T: SubgroupInt> SubgroupBitArithmeticExt for T {}

pub trait SubgroupLogicalExt: Copy {
    fn sg_logical_and(self) -> bool;
    fn sg_logical_or(self) -> bool;
    fn sg_logical_xor(self) -> bool;
    fn sg_inclusive_logical_and(self) -> bool;
    fn sg_exclusive_logical_and(self) -> bool;
    fn sg_inclusive_logical_or(self) -> bool;
    fn sg_exclusive_logical_or(self) -> bool;
    fn sg_inclusive_logical_xor(self) -> bool;
    fn sg_exclusive_logical_xor(self) -> bool;
}

impl SubgroupLogicalExt for bool {
    #[inline(always)]
    fn sg_logical_and(self) -> bool {
        logical_and(self)
    }
    #[inline(always)]
    fn sg_logical_or(self) -> bool {
        logical_or(self)
    }
    #[inline(always)]
    fn sg_logical_xor(self) -> bool {
        logical_xor(self)
    }
    #[inline(always)]
    fn sg_inclusive_logical_and(self) -> bool {
        scan::inclusive_logical_and(self)
    }
    #[inline(always)]
    fn sg_exclusive_logical_and(self) -> bool {
        scan::exclusive_logical_and(self)
    }
    #[inline(always)]
    fn sg_inclusive_logical_or(self) -> bool {
        scan::inclusive_logical_or(self)
    }
    #[inline(always)]
    fn sg_exclusive_logical_or(self) -> bool {
        scan::exclusive_logical_or(self)
    }
    #[inline(always)]
    fn sg_inclusive_logical_xor(self) -> bool {
        scan::inclusive_logical_xor(self)
    }
    #[inline(always)]
    fn sg_exclusive_logical_xor(self) -> bool {
        scan::exclusive_logical_xor(self)
    }
}
