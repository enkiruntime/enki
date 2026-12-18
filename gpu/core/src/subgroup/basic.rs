use crate::intrinsics::subgroup::{
    __enki_get_subgroup_count, __enki_get_subgroup_id, __enki_get_subgroup_lane_id,
    __enki_get_subgroup_size, __enki_subgroup_elect,
};
use crate::sync::{barrier, fence};

/// Zero-sized proof token certifying that the current lane is the single
/// elected leader among all currently active lanes in its subgroup.
///
/// This type cannot be constructed directly outside `enki_core::subgroup`; it is
/// obtained via [`elect`], [`with_leader`], or [`on_leader`].
#[derive(Copy, Clone, Debug)]
pub struct Leader {
    _private: (),
}

impl Leader {
    #[inline(always)]
    pub(crate) const fn new() -> Self {
        Self { _private: () }
    }

    /// Returns the local lane index of the elected leader within its subgroup.
    #[inline(always)]
    pub fn lane_id(self) -> usize {
        lane_id()
    }

    /// Returns the index of the current subgroup within its tile.
    #[inline(always)]
    pub fn subgroup_id(self) -> usize {
        id()
    }

    /// Returns the hardware subgroup width (lane count).
    #[inline(always)]
    pub fn subgroup_size(self) -> usize {
        size()
    }

    /// Returns the total number of subgroups in the current tile.
    #[inline(always)]
    pub fn subgroup_count(self) -> usize {
        count()
    }
}

/// Returns the local lane index of this cell within its subgroup (`0..size()`).
///
/// Always returns `0` on the CPU.
#[inline(always)]
pub fn lane_id() -> usize {
    __enki_get_subgroup_lane_id()
}

/// Returns the number of lanes in a subgroup on the current hardware.
///
/// Always returns `1` on the CPU.
#[inline(always)]
pub fn size() -> usize {
    __enki_get_subgroup_size()
}

/// Returns the index of the current subgroup within its tile (`0..count()`).
///
/// Always returns `0` on the CPU.
#[inline(always)]
pub fn id() -> usize {
    __enki_get_subgroup_id()
}

/// Returns the number of subgroups within the current tile.
///
/// Always returns `1` on the CPU.
#[inline(always)]
pub fn count() -> usize {
    __enki_get_subgroup_count()
}

/// Returns `true` if the current lane index equals `lane`.
#[inline(always)]
pub fn is_lane(lane: usize) -> bool {
    lane_id() == lane
}

/// Returns `true` if the current lane has hardware index `0`.
///
/// Note: Inside divergent control flow where lane `0` is inactive, this returns
/// `false` for all lanes. Prefer [`is_leader`] or [`elect`] when you need exactly
/// one active representative lane.
#[inline(always)]
pub fn is_first_lane() -> bool {
    lane_id() == 0
}

/// Returns `true` if the current lane is the last physical lane in the subgroup (`size() - 1`).
#[inline(always)]
pub fn is_last_lane() -> bool {
    lane_id() + 1 == size()
}

/// Returns `true` for exactly one active lane in the subgroup (the lowest active lane).
///
/// Always returns `true` on the CPU.
#[inline(always)]
pub fn is_leader() -> bool {
    __enki_subgroup_elect() != 0
}

/// Elects a single active lane in the subgroup and returns a [`Leader`] proof token for it.
///
/// Returns `None` for all non-leader active lanes.
#[inline(always)]
pub fn elect() -> Option<Leader> {
    if is_leader() {
        Some(Leader::new())
    } else {
        None
    }
}

/// Runs `f` on exactly one active lane in the subgroup, passing a [`Leader`] proof token.
///
/// Returns `Some(result)` on the elected leader lane and `None` on all other lanes.
#[inline(always)]
pub fn with_leader<R>(f: impl FnOnce(Leader) -> R) -> Option<R> {
    if is_leader() {
        Some(f(Leader::new()))
    } else {
        None
    }
}

/// Runs `f` on exactly one active lane in the subgroup, passing a [`Leader`] proof token.
#[inline(always)]
pub fn on_leader(f: impl FnOnce(Leader)) {
    if is_leader() {
        f(Leader::new());
    }
}

/// Halts all active lanes in the current subgroup until every active lane reaches this
/// point, ensuring subgroup memory visibility.
///
/// # Uniformity Requirement
/// Must be reached uniformly by all active lanes in the subgroup (e.g. outside
/// lane-divergent branches; branching on `subgroup::id()` is subgroup-uniform).
#[inline(always)]
pub fn sync() {
    barrier::subgroup();
}

/// Enforces subgroup memory ordering without halting execution.
///
/// Safe to invoke inside divergent conditional (`if`) branches.
#[inline(always)]
pub fn fence() {
    fence::subgroup();
}
