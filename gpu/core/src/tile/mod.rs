pub mod shared;

pub use shared::Shared;

use crate::sync::barrier;

/// Alias for [`Shared`] matching `GpuVec` / `Vec` ergonomics.
pub type TileVec<T, const N: usize> = Shared<T, N>;

/// Allocates uninitialized tile-shared memory of `N` elements of type `T`.
///
/// # Safety
/// Reading from any index before it is written (and synchronized via [`sync()`])
/// is Undefined Behavior.
#[inline(always)]
#[must_use]
pub unsafe fn uninit<T: 'static, const N: usize>() -> Shared<T, N> {
    unsafe { Shared::alloc_uninit() }
}

/// Allocates tile-shared memory and collaboratively initializes every element
/// to `value` across the tile, followed by [`sync()`].
///
/// # Uniformity Requirement
/// Must be called from uniform control flow (before any divergent `if` or early `return`).
#[inline(always)]
#[must_use]
pub fn filled<T: Copy + 'static, const N: usize>(value: T) -> Shared<T, N> {
    let mem = unsafe { Shared::alloc_uninit() };
    mem.fill(value);
    mem
}

/// Allocates tile-shared memory and collaboratively zero-initializes every element
/// across the tile, followed by [`sync()`].
#[inline(always)]
#[must_use]
pub fn zeroed<T: Copy + Default + 'static, const N: usize>() -> Shared<T, N> {
    filled(T::default())
}

/// Synchronizes all cells and tile-shared memory in the current tile.
#[inline(always)]
pub fn sync() {
    barrier::tile();
}

/// Allocates tile-shared memory with `vec![]`-like ergonomics.
///
/// ```ignore
/// let a = tile![0.0f32; 64];              // filled with 0.0f32
/// let b = tile![Particle::default(); 16]; // works with structs & generics
/// let h = tile![uninit AtomicU32; 256];   // uninitialized (non-Copy supported)
/// ```
#[macro_export]
macro_rules! tile {
    (uninit $ty:ty; $n:expr) => {
        unsafe { $crate::tile::uninit::<$ty, $n>() }
    };
    ($elem:expr; $n:expr) => {
        $crate::tile::filled::<_, $n>($elem)
    };
}
