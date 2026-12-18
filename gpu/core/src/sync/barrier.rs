use crate::intrinsics::sync::{__enki_sync, __enki_sync_global, __enki_sync_subgroup};

/// Halts all active lanes in the current subgroup until every lane reaches this point,
/// ensuring memory visibility within the subgroup.
///
/// # Uniformity Requirement
/// Must be reached uniformly by all active lanes in the subgroup.
#[inline(always)]
pub fn subgroup() {
    __enki_sync_subgroup();
}

/// Halts all cells in the current tile until every cell reaches this point,
/// ensuring visibility of all prior writes to [`tile::Shared`](crate::tile::Shared).
///
/// # Uniformity Requirement
/// Must be reached uniformly by all cells in the tile, otherwise GPU verification
/// will reject it (`E0009`).
#[inline(always)]
pub fn tile() {
    __enki_sync();
}

/// Halts all cells in the current tile until every cell reaches this point,
/// flushing both [`tile::Shared`](crate::tile::Shared) and global GPU memory.
///
/// # Uniformity Requirement
/// Must be reached uniformly by all cells in the tile, otherwise GPU verification
/// will reject it (`E0009`).
#[inline(always)]
pub fn global() {
    __enki_sync_global();
}
