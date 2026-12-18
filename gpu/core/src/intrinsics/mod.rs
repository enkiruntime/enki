//! Internal C-ABI intrinsic markers for the Parsu GPU compiler and CPU execution fallbacks.
//!
//! # Architectural Invariants
//! 1. Every symbol here MUST be marked `#[unsafe(no_mangle)]`, `#[inline(never)]`, `#[cold]`,
//!    and use `extern "C"` with the `__enki_` prefix so `Parsu` recognizes and lowers it.
//! 2. Arguments and return values MUST strictly be C-ABI primitives or raw pointers
//!    (`u32`, `i32`, `u64`, `i64`, `f32`, `f64`, `usize`, `*mut u8`). Never pass or return
//!    structs, tuples, or `bool` (use `u32` `0`/`1` for booleans across the boundary).
//! 3. CPU fallback bodies MUST wrap inputs/outputs in `core::hint::black_box` to prevent
//!    `rustc`/LLVM (at `opt-level=2`) from constant-folding or eliding the call before
//!    `Parsu` inspects the LLVM bitcode.
//! 4. During GPU compilation, `Parsu` (`NamIsolator`) strips the bodies of all `__enki_*`
//!    functions and `EnkiIntrinsicLowering` replaces call sites directly with SPIR-V ops.

pub(crate) mod bits;
pub(crate) mod math;
pub(crate) mod subgroup;
pub(crate) mod sync;
pub(crate) mod tile;
