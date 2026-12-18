use super::ballot::active_ballot;
use super::exchange_words;
use crate::intrinsics::subgroup::{
    __enki_subgroup_shuffle_down_u32, __enki_subgroup_shuffle_u32, __enki_subgroup_shuffle_up_u32,
    __enki_subgroup_shuffle_xor_u32,
};

pub use super::ballot::broadcast_first as first;

/// Reads `val` from an arbitrary `target_lane` index within the subgroup.
///
/// Unlike [`broadcast`], `target_lane` may be dynamic and non-uniform across lanes.
/// If `target_lane` is inactive or out of range, the returned value is unspecified;
/// prefer [`try_lane`] when the target may be inactive.
#[inline(always)]
pub fn lane<T: Copy + 'static>(val: T, target_lane: usize) -> T {
    exchange_words(val, |w| __enki_subgroup_shuffle_u32(w, target_lane as u32))
}

/// Reads `val` from lane `lane_id() ^ mask` (butterfly exchange pattern).
///
/// Prefer [`try_xor`] when some lanes in the subgroup may be inactive (e.g. partial
/// subgroups or inside divergent branches).
#[inline(always)]
pub fn xor<T: Copy + 'static>(val: T, mask: usize) -> T {
    exchange_words(val, |w| __enki_subgroup_shuffle_xor_u32(w, mask as u32))
}

/// Reads `val` from lane `lane_id() - delta`.
///
/// For lanes where `lane_id() < delta` (or the source lane is inactive), the returned
/// value is unspecified; prefer [`try_up`] or [`up_or`] for bounds-checked access.
#[inline(always)]
pub fn up<T: Copy + 'static>(val: T, delta: usize) -> T {
    exchange_words(val, |w| __enki_subgroup_shuffle_up_u32(w, delta as u32))
}

/// Reads `val` from lane `lane_id() + delta`.
///
/// For lanes where `lane_id() + delta` is inactive or beyond subgroup width, the
/// returned value is unspecified; prefer [`try_down`] or [`down_or`] for safe access.
#[inline(always)]
pub fn down<T: Copy + 'static>(val: T, delta: usize) -> T {
    exchange_words(val, |w| __enki_subgroup_shuffle_down_u32(w, delta as u32))
}

/// Safely reads `val` from `target_lane`, returning `None` if `target_lane` is currently inactive.
#[inline(always)]
pub fn try_lane<T: Copy + 'static>(val: T, target_lane: usize) -> Option<T> {
    let active = active_ballot();
    let exchanged = lane(val, target_lane);
    if active.is_active(target_lane) {
        Some(exchanged)
    } else {
        None
    }
}

/// Safely reads `val` from lane `lane_id() ^ mask`, returning `None` if that partner lane is inactive.
#[inline(always)]
pub fn try_xor<T: Copy + 'static>(val: T, mask: usize) -> Option<T> {
    let active = active_ballot();
    let exchanged = xor(val, mask);
    let partner = super::lane_id() ^ mask;
    if active.is_active(partner) {
        Some(exchanged)
    } else {
        None
    }
}

/// Safely reads `val` from lane `lane_id() - delta`, returning `None` if `lane_id() < delta`
/// or if the source lane is currently inactive.
#[inline(always)]
pub fn try_up<T: Copy + 'static>(val: T, delta: usize) -> Option<T> {
    let active = active_ballot();
    let exchanged = up(val, delta);
    let me = super::lane_id();
    if me >= delta && active.is_active(me - delta) {
        Some(exchanged)
    } else {
        None
    }
}

/// Safely reads `val` from lane `lane_id() + delta`, returning `None` if the source lane is
/// out of range or currently inactive.
#[inline(always)]
pub fn try_down<T: Copy + 'static>(val: T, delta: usize) -> Option<T> {
    let active = active_ballot();
    let exchanged = down(val, delta);
    let me = super::lane_id();
    match me.checked_add(delta) {
        Some(src) if active.is_active(src) => Some(exchanged),
        _ => None,
    }
}

/// Reads `val` from lane `lane_id() - delta`, falling back to `default` if the source lane is inactive.
#[inline(always)]
pub fn up_or<T: Copy + 'static>(val: T, delta: usize, default: T) -> T {
    try_up(val, delta).unwrap_or(default)
}

/// Reads `val` from lane `lane_id() + delta`, falling back to `default` if the source lane is inactive.
#[inline(always)]
pub fn down_or<T: Copy + 'static>(val: T, delta: usize, default: T) -> T {
    try_down(val, delta).unwrap_or(default)
}

/// Fluent subgroup shuffle methods available on any `Copy + 'static` type.
pub trait SubgroupShuffleExt: Copy + 'static {
    #[inline(always)]
    fn sg_lane(self, target_lane: usize) -> Self {
        lane(self, target_lane)
    }

    #[inline(always)]
    fn sg_xor(self, mask: usize) -> Self {
        xor(self, mask)
    }

    #[inline(always)]
    fn sg_up(self, delta: usize) -> Self {
        up(self, delta)
    }

    #[inline(always)]
    fn sg_down(self, delta: usize) -> Self {
        down(self, delta)
    }

    #[inline(always)]
    fn sg_try_lane(self, target_lane: usize) -> Option<Self> {
        try_lane(self, target_lane)
    }

    #[inline(always)]
    fn sg_try_xor(self, mask: usize) -> Option<Self> {
        try_xor(self, mask)
    }

    #[inline(always)]
    fn sg_try_up(self, delta: usize) -> Option<Self> {
        try_up(self, delta)
    }

    #[inline(always)]
    fn sg_try_down(self, delta: usize) -> Option<Self> {
        try_down(self, delta)
    }

    #[inline(always)]
    fn sg_up_or(self, delta: usize, default: Self) -> Self {
        up_or(self, delta, default)
    }

    #[inline(always)]
    fn sg_down_or(self, delta: usize, default: Self) -> Self {
        down_or(self, delta, default)
    }
}

impl<T: Copy + 'static> SubgroupShuffleExt for T {}
