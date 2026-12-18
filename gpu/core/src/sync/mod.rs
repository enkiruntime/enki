//! Synchronization primitives for GPU execution and memory ordering.
//!
//! - [`barrier`]: Execution + memory barriers that halt peers until everyone arrives
//!   (must be called from uniform control flow).
//! - [`fence`]: Pure memory-ordering fences that do not halt execution
//!   (safe inside divergent `if` branches).

pub mod barrier;
pub mod fence;
