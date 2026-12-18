use core::hint::black_box;
use core::sync::atomic::{Ordering, compiler_fence, fence};

/// Tile execution + shared memory barrier.
#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_sync() {
    fence(Ordering::SeqCst);
    black_box(());
}

/// Tile execution + global GPU memory barrier.
#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_sync_global() {
    fence(Ordering::SeqCst);
    black_box(());
}

/// Subgroup execution + memory barrier.
#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_sync_subgroup() {
    compiler_fence(Ordering::SeqCst);
    black_box(());
}

/// Tile memory ordering fence (no thread halt).
#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_fence_tile() {
    fence(Ordering::AcqRel);
    black_box(());
}

/// Global GPU memory ordering fence (no thread halt).
#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_fence_global() {
    fence(Ordering::SeqCst);
    black_box(());
}

/// Subgroup memory ordering fence (no thread halt).
#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_fence_subgroup() {
    compiler_fence(Ordering::SeqCst);
    black_box(());
}
