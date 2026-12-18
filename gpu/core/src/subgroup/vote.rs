use super::exchange_words;
use crate::intrinsics::subgroup::{
    __enki_subgroup_all, __enki_subgroup_any, __enki_subgroup_broadcast_first_u32,
};

/// Returns `true` if `pred` is `true` for all active lanes in the current subgroup.
#[inline(always)]
pub fn all(pred: bool) -> bool {
    __enki_subgroup_all(u32::from(pred)) != 0
}

/// Returns `true` if `pred` is `true` for at least one active lane in the current subgroup.
#[inline(always)]
pub fn any(pred: bool) -> bool {
    __enki_subgroup_any(u32::from(pred)) != 0
}

/// Returns `true` if `pred` is `false` for every active lane in the current subgroup.
#[inline(always)]
pub fn none(pred: bool) -> bool {
    !any(pred)
}

/// Returns `true` if `val` compares equal (`==`) across all active lanes in the subgroup.
///
/// Works automatically for any `T: PartialEq + Copy + 'static`, including primitives,
/// `F16`, `Bf16`, external math types (e.g. `glam::Vec3`, `Mat4`), enums, tuples, and
/// custom structs without requiring `#[repr(C)]` or manual trait implementations.
#[inline(always)]
pub fn all_equal<T: PartialEq + Copy + 'static>(val: T) -> bool {
    let leader_val = exchange_words(val, |w| __enki_subgroup_broadcast_first_u32(w));
    all(val == leader_val)
}

/// Fluent subgroup voting methods for `bool` predicates.
pub trait SubgroupBoolVoteExt: Copy {
    fn sg_all(self) -> bool;
    fn sg_any(self) -> bool;
    fn sg_none(self) -> bool;
}

impl SubgroupBoolVoteExt for bool {
    #[inline(always)]
    fn sg_all(self) -> bool {
        all(self)
    }

    #[inline(always)]
    fn sg_any(self) -> bool {
        any(self)
    }

    #[inline(always)]
    fn sg_none(self) -> bool {
        none(self)
    }
}

/// Fluent subgroup equality voting for any `PartialEq + Copy + 'static` type.
pub trait SubgroupVoteExt: PartialEq + Copy + 'static {
    fn sg_all_equal(self) -> bool;
}

impl<T: PartialEq + Copy + 'static> SubgroupVoteExt for T {
    #[inline(always)]
    fn sg_all_equal(self) -> bool {
        all_equal(self)
    }
}
