use crate::intrinsics::sync::{__enki_fence_global, __enki_fence_subgroup, __enki_fence_tile};

/// Enforces memory ordering within the current subgroup without halting execution.
///
/// Safe to invoke inside divergent conditional (`if`) branches.
#[inline(always)]
pub fn subgroup() {
    __enki_fence_subgroup();
}

/// Enforces memory ordering for [`tile::Shared`](crate::tile::Shared) without halting execution.
///
/// Safe to invoke inside divergent conditional (`if`) branches.
#[inline(always)]
pub fn tile() {
    __enki_fence_tile();
}

/// Enforces memory ordering across global GPU memory (and tile memory) without halting execution.
///
/// Useful in lock-free producer-consumer patterns before signaling an atomic flag.
/// Safe to invoke inside divergent conditional (`if`) branches.
#[inline(always)]
pub fn global() {
    __enki_fence_global();
}
