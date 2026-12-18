use super::exchange_words;
use crate::intrinsics::subgroup::{
    __enki_subgroup_ballot, __enki_subgroup_broadcast_first_u32, __enki_subgroup_broadcast_u32,
};
use core::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not};

/// A 64-bit hardware ballot bitmask recording a boolean vote from every active lane
/// in the subgroup (bit `i` corresponds to lane `i`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct Ballot(pub u64);

impl Ballot {
    #[inline(always)]
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    #[inline(always)]
    pub const fn bits(self) -> u64 {
        self.0
    }

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline(always)]
    pub const fn count(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Exclusive prefix count of active lanes strictly before `lane_id()` that voted `true`.
    #[inline(always)]
    pub fn prefix_count(self) -> usize {
        let lane = super::lane_id();
        let mask = if lane >= 64 {
            u64::MAX
        } else {
            (1_u64 << lane).wrapping_sub(1)
        };
        (self.0 & mask).count_ones() as usize
    }

    /// Inclusive prefix count of active lanes up to and including `lane_id()` that voted `true`.
    #[inline(always)]
    pub fn inclusive_count(self) -> usize {
        let lane = super::lane_id();
        let mask = if lane >= 63 {
            u64::MAX
        } else {
            (1_u64 << (lane + 1)).wrapping_sub(1)
        };
        (self.0 & mask).count_ones() as usize
    }

    #[inline(always)]
    pub const fn first_lane(self) -> Option<usize> {
        if self.0 == 0 {
            None
        } else {
            Some(self.0.trailing_zeros() as usize)
        }
    }

    #[inline(always)]
    pub const fn last_lane(self) -> Option<usize> {
        if self.0 == 0 {
            None
        } else {
            Some(63 - self.0.leading_zeros() as usize)
        }
    }

    #[inline(always)]
    pub const fn is_active(self, lane: usize) -> bool {
        if lane < 64 {
            (self.0 & (1_u64 << lane)) != 0
        } else {
            false
        }
    }

    #[inline(always)]
    pub const fn test(self, lane: usize) -> bool {
        self.is_active(lane)
    }

    #[inline(always)]
    pub fn contains_self(self) -> bool {
        self.is_active(super::lane_id())
    }

    /// Elects the lowest lane that voted `true` in this ballot, returning a `Leader` token for it.
    #[inline(always)]
    pub fn elect_first(self) -> Option<super::Leader> {
        if let Some(first) = self.first_lane() {
            if super::lane_id() == first {
                return Some(super::Leader::new());
            }
        }
        None
    }

    #[inline(always)]
    pub fn with_first<R>(self, f: impl FnOnce(super::Leader) -> R) -> Option<R> {
        self.elect_first().map(f)
    }

    #[inline(always)]
    pub fn on_first(self, f: impl FnOnce(super::Leader)) {
        if let Some(leader) = self.elect_first() {
            f(leader);
        }
    }

    #[inline(always)]
    pub const fn lanes(self) -> BallotLanes {
        BallotLanes { mask: self.0 }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct BallotLanes {
    mask: u64,
}

impl Iterator for BallotLanes {
    type Item = usize;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.mask == 0 {
            None
        } else {
            let lsb = self.mask.trailing_zeros() as usize;
            self.mask &= self.mask.wrapping_sub(1);
            Some(lsb)
        }
    }

    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let count = self.mask.count_ones() as usize;
        (count, Some(count))
    }
}

impl ExactSizeIterator for BallotLanes {}

impl BitAnd for Ballot {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitOr for Ballot {
    type Output = Self;
    #[inline(always)]
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitXor for Ballot {
    type Output = Self;
    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self::Output {
        Self(self.0 ^ rhs.0)
    }
}

impl Not for Ballot {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}

impl BitAndAssign for Ballot {
    #[inline(always)]
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl BitOrAssign for Ballot {
    #[inline(always)]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitXorAssign for Ballot {
    #[inline(always)]
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0;
    }
}

#[inline(always)]
pub fn ballot(pred: bool) -> Ballot {
    Ballot(__enki_subgroup_ballot(u32::from(pred)))
}

#[inline(always)]
pub fn active_ballot() -> Ballot {
    ballot(true)
}

#[inline(always)]
pub fn broadcast_first<T: Copy + 'static>(val: T) -> T {
    exchange_words(val, |w| __enki_subgroup_broadcast_first_u32(w))
}

/// Broadcasts `val` from compile-time constant `LANE` to all active lanes (SPIR-V 1.3 safe).
#[inline(always)]
pub fn broadcast<T: Copy + 'static, const LANE: u32>(val: T) -> T {
    const {
        assert!(LANE < 128, "Subgroup broadcast lane index must be < 128");
    }
    exchange_words(val, |w| __enki_subgroup_broadcast_u32(w, LANE))
}

pub trait SubgroupBallotVoteExt: Copy {
    fn sg_ballot(self) -> Ballot;
}

impl SubgroupBallotVoteExt for bool {
    #[inline(always)]
    fn sg_ballot(self) -> Ballot {
        ballot(self)
    }
}

pub trait SubgroupBroadcastExt: Copy + 'static {
    #[inline(always)]
    fn sg_broadcast_first(self) -> Self {
        broadcast_first(self)
    }

    #[inline(always)]
    fn sg_broadcast<const LANE: u32>(self) -> Self {
        broadcast::<Self, LANE>(self)
    }
}

impl<T: Copy + 'static> SubgroupBroadcastExt for T {}
