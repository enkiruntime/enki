use crate::intrinsics::tile::{
    __enki_get_local_id_x, __enki_get_local_id_y, __enki_get_local_id_z, __enki_get_tile_size_x,
    __enki_get_tile_size_y, __enki_get_tile_size_z, __enki_tile_alloca,
};
use crate::sync::barrier;
use core::marker::PhantomData;
use core::mem::{align_of, size_of};
use core::ops::{Index, IndexMut};

/// A zero-cost handle to fast on-chip memory shared across all cells in a tile.
#[repr(transparent)]
pub struct Shared<T, const N: usize> {
    ptr: *mut T,
    _marker: PhantomData<T>,
}

impl<T, const N: usize> Clone for Shared<T, N> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, const N: usize> Copy for Shared<T, N> {}

// Core methods for ALL types (including AtomicU32, non-Copy structs)
impl<T: 'static, const N: usize> Shared<T, N> {
    #[inline(always)]
    pub(crate) unsafe fn alloc_uninit() -> Self {
        const {
            assert!(N > 0, "tile::Shared capacity `N` must be greater than zero");
            assert!(
                size_of::<T>() > 0,
                "Zero-Sized Types (ZST) are not supported in tile::Shared"
            );
        }

        let raw_ptr = __enki_tile_alloca(N, size_of::<T>(), align_of::<T>());
        Self {
            ptr: raw_ptr as *mut T,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub const fn len(&self) -> usize {
        N
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        N == 0
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut T {
        self.ptr
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        unsafe { core::slice::from_raw_parts(self.ptr, N) }
    }

    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe { core::slice::from_raw_parts_mut(self.ptr, N) }
    }

    #[inline(always)]
    pub fn get_ref(&self, index: usize) -> Option<&T> {
        if index < N {
            Some(unsafe { &*self.ptr.add(index) })
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < N {
            Some(unsafe { &mut *self.ptr.add(index) })
        } else {
            None
        }
    }
}

impl<T: 'static, const N: usize> Index<usize> for Shared<T, N> {
    type Output = T;

    #[inline(always)]
    fn index(&self, index: usize) -> &Self::Output {
        &self.as_slice()[index]
    }
}

impl<T: 'static, const N: usize> IndexMut<usize> for Shared<T, N> {
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.as_mut_slice()[index]
    }
}

// Value-copying methods for Copy types
impl<T: Copy + 'static, const N: usize> Shared<T, N> {
    #[inline(always)]
    pub fn get(&self, index: usize) -> Option<T> {
        if index < N {
            Some(unsafe { self.get_unchecked(index) })
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn get_or(&self, index: usize, default: T) -> T {
        if index < N {
            unsafe { self.get_unchecked(index) }
        } else {
            default
        }
    }

    #[inline(always)]
    pub fn get_clamped(&self, index: usize) -> T {
        let clamped = if index < N { index } else { N - 1 };
        unsafe { self.get_unchecked(clamped) }
    }

    #[inline(always)]
    pub unsafe fn get_unchecked(&self, index: usize) -> T {
        unsafe { *self.ptr.add(index) }
    }

    #[inline(always)]
    pub fn set(&self, index: usize, value: T) -> bool {
        if index < N {
            unsafe {
                self.set_unchecked(index, value);
            }
            true
        } else {
            false
        }
    }

    #[inline(always)]
    pub unsafe fn set_unchecked(&self, index: usize, value: T) {
        unsafe {
            *self.ptr.add(index) = value;
        }
    }

    #[inline(always)]
    pub fn fill(&self, value: T) {
        let lx = __enki_get_local_id_x();
        let ly = __enki_get_local_id_y();
        let lz = __enki_get_local_id_z();

        let tx = __enki_get_tile_size_x().max(1);
        let ty = __enki_get_tile_size_y().max(1);
        let tz = __enki_get_tile_size_z().max(1);

        let mut idx = lx + ly * tx + lz * tx * ty;
        let stride = tx * ty * tz;

        while idx < N {
            unsafe {
                self.set_unchecked(idx, value);
            }
            idx += stride;
        }

        barrier::tile();
    }
}
