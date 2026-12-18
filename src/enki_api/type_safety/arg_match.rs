use std::mem::size_of;

use crate::enki_api::resources::atomic::GpuAtomicTarget;
use crate::enki_api::resources::{GpuAtomic, GpuAtomicVec, GpuParam, GpuVec, Slice, SliceMut};
use anu::nam_args_api::{ArgDescriptor, IngressContext, InputResourceRecord, ResourceAccessKind};

pub trait GpuTypeMatch<'target> {
    type Target;
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext);
}

// GpuParam<T> -> T
impl<'target, T: Copy + Send + Sync + 'static> GpuTypeMatch<'target> for GpuParam<T> {
    type Target = T;

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        let size = size_of::<T>();
        let bytes =
            unsafe { std::slice::from_raw_parts(&self.value as *const T as *const u8, size) };

        ctx.push_bytes(
            bytes,
            ArgDescriptor::by_value::<T>(),
            InputResourceRecord {
                arg_index,
                root_id: None,
                access_kind: ResourceAccessKind::ValueUniform { byte_size: size },
                is_mutable: false,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

impl<'target, T: Copy + Send + Sync + 'static> GpuTypeMatch<'target> for &GpuParam<T> {
    type Target = T;

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        GpuTypeMatch::bind(*self, arg_index, ctx);
    }
}

// GpuVec<T> -> &T / &mut T
impl<'target, T: Copy + Send + Sync + 'static> GpuTypeMatch<'target> for &'target GpuVec<T> {
    type Target = &'target T;

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        ctx.push_bda(
            self.device_address(),
            ArgDescriptor::spmd_cell_const::<T>(false),
            InputResourceRecord {
                arg_index,
                root_id: Some(self.slot_index() as usize),
                access_kind: ResourceAccessKind::PerCell {
                    element_count: self.len,
                },
                is_mutable: false,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

impl<'target, T: Copy + Send + Sync + 'static> GpuTypeMatch<'target> for &'target mut GpuVec<T> {
    type Target = &'target mut T;

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        ctx.push_bda(
            self.device_address(),
            ArgDescriptor::spmd_cell_mut::<T>(false),
            InputResourceRecord {
                arg_index,
                root_id: Some(self.slot_index() as usize),
                access_kind: ResourceAccessKind::PerCell {
                    element_count: self.len,
                },
                is_mutable: true,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

// Slice<T> & SliceMut<T> -> &[T] / &mut [T]
impl<'target, T: Copy + Send + Sync + 'static> GpuTypeMatch<'target> for &'target Slice<'_, T> {
    type Target = &'target [T];

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        ctx.push_slice_bda(
            self.device_address(),
            self.len as u64,
            ArgDescriptor::global_slice_read::<T>(false),
            InputResourceRecord {
                arg_index,
                root_id: Some(self.root_id()),
                access_kind: ResourceAccessKind::Slice {
                    element_range: self.element_range(),
                    total_container_len: self.len,
                },
                is_mutable: false,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

impl<'target, T: Copy + Send + Sync + 'static> GpuTypeMatch<'target> for &'target SliceMut<'_, T> {
    type Target = &'target [T];

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        ctx.push_slice_bda(
            self.device_address(),
            self.len as u64,
            ArgDescriptor::global_slice_read::<T>(false),
            InputResourceRecord {
                arg_index,
                root_id: Some(self.root_id()),
                access_kind: ResourceAccessKind::Slice {
                    element_range: self.element_range(),
                    total_container_len: self.len,
                },
                is_mutable: false,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

impl<'target, T: Copy + Send + Sync + 'static> GpuTypeMatch<'target>
    for &'target mut SliceMut<'_, T>
{
    type Target = &'target mut [T];

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        ctx.push_slice_bda(
            self.device_address(),
            self.len as u64,
            ArgDescriptor::global_slice_read_write::<T>(false),
            InputResourceRecord {
                arg_index,
                root_id: Some(self.root_id()),
                access_kind: ResourceAccessKind::Slice {
                    element_range: self.element_range(),
                    total_container_len: self.len,
                },
                is_mutable: true,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

// GpuAtomic<T> & GpuAtomicVec<T> -> &AtomicT / &[AtomicT]
impl<'target, T: GpuAtomicTarget> GpuTypeMatch<'target> for &'target GpuAtomic<T> {
    type Target = &'target T::NamTarget;

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        ctx.push_bda(
            self.device_address,
            ArgDescriptor::atomic_cell::<T>(),
            InputResourceRecord {
                arg_index,
                root_id: Some(self.slot_index as usize),
                access_kind: ResourceAccessKind::Atomic { element_count: 1 },
                is_mutable: true,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

impl<'target, T: GpuAtomicTarget> GpuTypeMatch<'target> for &'target mut GpuAtomic<T> {
    type Target = &'target T::NamTarget;

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        let r: &GpuAtomic<T> = &**self;
        GpuTypeMatch::bind(&r, arg_index, ctx);
    }
}

impl<'target, T: GpuAtomicTarget> GpuTypeMatch<'target> for &'target GpuAtomicVec<T> {
    type Target = &'target [T::NamTarget];

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        ctx.push_slice_bda(
            self.device_address,
            self.element_count as u64,
            ArgDescriptor::atomic_slice::<T>(),
            InputResourceRecord {
                arg_index,
                root_id: Some(self.slot_index as usize),
                access_kind: ResourceAccessKind::Atomic {
                    element_count: self.element_count,
                },
                is_mutable: true,
                element_type_name: std::any::type_name::<T>(),
            },
        );
    }
}

impl<'target, T: GpuAtomicTarget> GpuTypeMatch<'target> for &'target mut GpuAtomicVec<T> {
    type Target = &'target [T::NamTarget];

    #[inline(always)]
    fn bind(&self, arg_index: usize, ctx: &mut IngressContext) {
        let r: &GpuAtomicVec<T> = &**self;
        GpuTypeMatch::bind(&r, arg_index, ctx);
    }
}
