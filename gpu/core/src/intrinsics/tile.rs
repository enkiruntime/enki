use core::hint::black_box;
use core::ptr::null_mut;

/// Allocates workgroup-shared scratchpad memory for `count` elements of `elem_size` bytes
/// aligned to `align`.
#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub(crate) extern "C" fn __enki_tile_alloca(
    count: usize,
    elem_size: usize,
    align: usize,
) -> *mut u8 {
    let _ = (black_box(count), black_box(elem_size), black_box(align));

    if black_box(true) {
        panic!(
            "[Enki CPU Execution Error] `tile::Shared` (workgroup shared memory) is a GPU-only hardware feature and cannot be executed on the CPU."
        );
    }

    black_box(null_mut())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_local_id_x() -> usize {
    black_box(0)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_local_id_y() -> usize {
    black_box(0)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_local_id_z() -> usize {
    black_box(0)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_tile_size_x() -> usize {
    black_box(1)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_tile_size_y() -> usize {
    black_box(1)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_tile_size_z() -> usize {
    black_box(1)
}
