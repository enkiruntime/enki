use anyhow::Context;
use apsu::{BufferUsage, GpuDeviceBuffer};
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::enki_api::context::active_engine;
use crate::enki_api::context::ambient::{is_inside_active_flow, resolve_user_caller};
use crate::enki_api::context::errors::emit_and_abort;

#[track_caller]
#[inline(always)]
fn assert_host_accessible(operation: &'static str) {
    if is_inside_active_flow() {
        let raw_caller = std::panic::Location::caller();
        let caller = resolve_user_caller(raw_caller);
        let diag = anu::diagnostics::rt::phase_violation(operation, caller);
        emit_and_abort(&diag);
    }
}

/// Marks integer primitive types natively supported by GPU hardware atomic instructions.
///
/// Maps host scalar types (`u32`, `i32`, `u64`, etc.) to their standard library
/// atomic equivalents (`AtomicU32`, `AtomicI32`, etc.) inside `#[nam]` functions.
pub trait GpuAtomicTarget: Copy + Send + Sync + 'static {
    /// The corresponding standard library atomic type exposed inside GPU compute nam.
    type NamTarget: 'static;
}

impl GpuAtomicTarget for u32 {
    type NamTarget = core::sync::atomic::AtomicU32;
}

impl GpuAtomicTarget for i32 {
    type NamTarget = core::sync::atomic::AtomicI32;
}

impl GpuAtomicTarget for u64 {
    type NamTarget = core::sync::atomic::AtomicU64;
}

impl GpuAtomicTarget for i64 {
    type NamTarget = core::sync::atomic::AtomicI64;
}

impl GpuAtomicTarget for usize {
    type NamTarget = core::sync::atomic::AtomicUsize;
}

impl GpuAtomicTarget for isize {
    type NamTarget = core::sync::atomic::AtomicIsize;
}

/// A single, isolated hardware atomic variable residing in GPU VRAM.
///
/// Allocated as a GPU device storage buffer with direct 64-bit Buffer Device Address (BDA) support.
///
/// # Nam Dispatch Semantics
/// Passing `&GpuAtomic<T>` or `&mut GpuAtomic<T>` to a `#[nam]` function binds as a shared reference
/// to the standard library atomic type **`&T::NamTarget`** (e.g., `&AtomicU32`), permitting
/// atomic operations such as `.fetch_add()`, `.load()`, and `.store()`.
#[derive(Clone)]
pub struct GpuAtomic<T: GpuAtomicTarget> {
    pub slot_index: u32,
    pub device_address: u64,
    pub _inner: Arc<GpuDeviceBuffer>,
    _phantom: PhantomData<T>,
}

impl<T: GpuAtomicTarget> GpuAtomic<T> {
    /// Allocates a single hardware atomic variable in VRAM initialized with the given value.
    pub fn new(initial_value: T) -> Self {
        let engine = active_engine();
        let allocator = engine.allocator.clone();
        let transfer_manager = &engine.transfer_manager;

        let usage = BufferUsage::STORAGE_BUFFER
            | BufferUsage::SHADER_DEVICE_ADDRESS
            | BufferUsage::TRANSFER_DST
            | BufferUsage::TRANSFER_SRC;

        let size_bytes = std::mem::size_of::<T>() as u64;

        let device_buffer = GpuDeviceBuffer::new(allocator, size_bytes, usage)
            .map_err(|e| anyhow::anyhow!("[GpuAtomic] Failed to allocate device buffer: {}", e))
            .unwrap();

        let slot_index = device_buffer.id;
        let device_address = device_buffer.device_address();

        let bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(&initial_value as *const T as *const u8, size_bytes as usize)
        };

        transfer_manager
            .write_buffer(&device_buffer, 0, bytes)
            .map_err(|e| anyhow::anyhow!("[GpuAtomic] Failed to upload initial value: {}", e))
            .unwrap();

        Self {
            slot_index,
            device_address,
            _inner: Arc::new(device_buffer),
            _phantom: PhantomData,
        }
    }

    /// Reads the current value of the atomic variable from VRAM back to the host CPU.
    ///
    /// Automatically waits for in-flight GPU execution on the timeline before reading.
    ///
    /// # Diagnostics
    /// Halts execution with diagnostic **`error[E2001]`** if called inside an active `flow`.
    #[track_caller]
    pub fn get(&self) -> T {
        assert_host_accessible("get on `GpuAtomic`");
        self.try_get()
            .expect("[GpuAtomic] Failed to read atomic value from GPU VRAM")
    }

    fn try_get(&self) -> anyhow::Result<T> {
        let engine = active_engine();
        let last_value = engine.timeline_counter.load(Ordering::SeqCst);

        if last_value > 0 {
            engine
                .timeline_semaphore
                .wait_timeline(last_value, std::time::Duration::from_secs(5))
                .context("[GpuAtomic] Timeline wait failed before reading")?;
        }

        let mut out_val = unsafe { std::mem::zeroed::<T>() };
        let byte_data: &mut [u8] = unsafe {
            std::slice::from_raw_parts_mut(
                &mut out_val as *mut T as *mut u8,
                std::mem::size_of::<T>(),
            )
        };

        engine
            .transfer_manager
            .read_buffer(&self._inner, 0, byte_data)
            .context("[GpuAtomic] Failed to read atomic value")?;

        Ok(out_val)
    }

    /// Overwrites the atomic variable in VRAM from the host CPU.
    ///
    /// # Diagnostics
    /// Halts execution with diagnostic **`error[E2001]`** if called inside an active `flow`.
    #[track_caller]
    pub fn set(&self, value: T) {
        assert_host_accessible("set on `GpuAtomic`");
        self.try_set(value)
            .expect("[GpuAtomic] Failed to write atomic value to GPU VRAM");
    }

    fn try_set(&self, value: T) -> anyhow::Result<()> {
        let engine = active_engine();
        let byte_data: &[u8] = unsafe {
            std::slice::from_raw_parts(&value as *const T as *const u8, std::mem::size_of::<T>())
        };

        engine
            .transfer_manager
            .write_buffer(&self._inner, 0, byte_data)
            .map_err(|e| anyhow::anyhow!("[GpuAtomic] set failed: {}", e))
    }
}

/// A contiguous array of hardware atomic variables residing in GPU VRAM.
///
/// Designed for parallel GPU coordination algorithms such as spatial binning,
/// global work distribution, histogram calculations, and concurrent bucket accumulation.
///
/// # Nam Dispatch Semantics
/// Passing `&GpuAtomicVec<T>` or `&mut GpuAtomicVec<T>` to a `#[nam]` function binds as a slice of
/// standard library atomics **`&[T::NamTarget]`** (e.g., `&[AtomicU32]`).
///
/// In safe dispatch mode, the runtime `BorrowEngine` permits concurrent multi-threaded writes
/// because hardware atomic operations are safe across parallel threads by definition.
#[derive(Clone)]
pub struct GpuAtomicVec<T: GpuAtomicTarget> {
    pub slot_index: u32,
    pub element_count: usize,
    pub stride: u32,
    pub device_address: u64,
    pub _inner: Arc<GpuDeviceBuffer>,
    _phantom: PhantomData<T>,
}

impl<T: GpuAtomicTarget> GpuAtomicVec<T> {
    /// Allocates an array of hardware atomic variables in VRAM initialized with a host slice.
    pub fn new(data: &[T]) -> Self {
        let engine = active_engine();
        let allocator = engine.allocator.clone();
        let transfer_manager = &engine.transfer_manager;

        let usage = BufferUsage::STORAGE_BUFFER
            | BufferUsage::SHADER_DEVICE_ADDRESS
            | BufferUsage::TRANSFER_DST
            | BufferUsage::TRANSFER_SRC;

        let element_count = data.len();
        let element_size = std::mem::size_of::<T>();
        let alloc_bytes = ((element_count.max(1)) * element_size) as u64;

        let device_buffer = GpuDeviceBuffer::new(allocator, alloc_bytes, usage)
            .map_err(|e| anyhow::anyhow!("[GpuAtomicVec] Failed to allocate device buffer: {}", e))
            .unwrap();

        let slot_index = device_buffer.id;
        let device_address = device_buffer.device_address();

        if !data.is_empty() {
            let bytes: &[u8] = unsafe {
                std::slice::from_raw_parts(data.as_ptr() as *const u8, std::mem::size_of_val(data))
            };
            transfer_manager
                .write_buffer(&device_buffer, 0, bytes)
                .map_err(|e| anyhow::anyhow!("[GpuAtomicVec] Failed to upload initial data: {}", e))
                .unwrap();
        }

        Self {
            slot_index,
            element_count,
            stride: element_size as u32,
            device_address,
            _inner: Arc::new(device_buffer),
            _phantom: PhantomData,
        }
    }

    /// Allocates an uninitialized array of hardware atomic variables with the specified capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        let engine = active_engine();
        let allocator = engine.allocator.clone();

        let usage = BufferUsage::STORAGE_BUFFER
            | BufferUsage::SHADER_DEVICE_ADDRESS
            | BufferUsage::TRANSFER_DST
            | BufferUsage::TRANSFER_SRC;

        let element_size = std::mem::size_of::<T>();
        let alloc_bytes = ((capacity.max(1)) * element_size) as u64;

        let device_buffer = GpuDeviceBuffer::new(allocator, alloc_bytes, usage)
            .map_err(|e| anyhow::anyhow!("[GpuAtomicVec] Allocation failed: {}", e))
            .unwrap();

        let slot_index = device_buffer.id;
        let device_address = device_buffer.device_address();

        Self {
            slot_index,
            element_count: capacity,
            stride: element_size as u32,
            device_address,
            _inner: Arc::new(device_buffer),
            _phantom: PhantomData,
        }
    }

    /// Returns the number of atomic variables in the buffer.
    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.element_count
    }

    /// Returns `true` if the buffer contains zero elements.
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.element_count == 0
    }

    /// Reads all atomic elements from VRAM back to a host `Vec<T>`.
    ///
    /// Automatically waits for in-flight GPU execution on the timeline before reading.
    ///
    /// # Diagnostics
    /// Halts execution with diagnostic **`error[E2001]`** if called inside an active `flow`.
    #[track_caller]
    pub fn to_vec(&self) -> anyhow::Result<Vec<T>> {
        assert_host_accessible("to_vec on `GpuAtomicVec`");
        if self.element_count == 0 {
            return Ok(Vec::new());
        }
        let engine = active_engine();
        let last_value = engine.timeline_counter.load(Ordering::SeqCst);

        if last_value > 0 {
            engine
                .timeline_semaphore
                .wait_timeline(last_value, std::time::Duration::from_secs(5))
                .context("[GpuAtomicVec] Timeline wait failed before reading")?;
        }

        let mut out_data = vec![unsafe { std::mem::zeroed::<T>() }; self.element_count];
        let byte_data: &mut [u8] = unsafe {
            std::slice::from_raw_parts_mut(
                out_data.as_mut_ptr() as *mut u8,
                out_data.len() * std::mem::size_of::<T>(),
            )
        };

        engine
            .transfer_manager
            .read_buffer(&self._inner, 0, byte_data)
            .context("[GpuAtomicVec] Failed to read atomic buffer data")?;

        Ok(out_data)
    }
}
