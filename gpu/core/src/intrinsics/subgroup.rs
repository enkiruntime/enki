use core::hint::black_box;

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_subgroup_lane_id() -> usize {
    black_box(0)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_subgroup_size() -> usize {
    black_box(1)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_subgroup_id() -> usize {
    black_box(0)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_get_subgroup_count() -> usize {
    black_box(1)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_elect() -> u32 {
    black_box(1)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_all(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_any(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_ballot(pred: u32) -> u64 {
    let pred = black_box(pred);
    black_box(u64::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_broadcast_u32(val: u32, lane: u32) -> u32 {
    let _ = black_box(lane);
    black_box(val)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_logical_and(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_logical_or(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_logical_xor(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_inclusive_logical_and(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_inclusive_logical_or(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_inclusive_logical_xor(pred: u32) -> u32 {
    let pred = black_box(pred);
    black_box(u32::from(pred != 0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_exclusive_logical_and(pred: u32) -> u32 {
    let _ = black_box(pred);
    black_box(1)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_exclusive_logical_or(pred: u32) -> u32 {
    let _ = black_box(pred);
    black_box(0)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_subgroup_exclusive_logical_xor(pred: u32) -> u32 {
    let _ = black_box(pred);
    black_box(0)
}

macro_rules! impl_subgroup_unary {
    ($($name:ident : $ty:ty),* $(,)?) => {
        $(
            #[unsafe(no_mangle)]
            #[inline(never)]
            #[cold]
            pub extern "C" fn $name(val: $ty) -> $ty {
                black_box(val)
            }
        )*
    };
}

macro_rules! impl_subgroup_exclusive {
    ($($name:ident : $ty:ty => $identity:expr),* $(,)?) => {
        $(
            #[unsafe(no_mangle)]
            #[inline(never)]
            #[cold]
            pub extern "C" fn $name(val: $ty) -> $ty {
                let _ = black_box(val);
                black_box($identity)
            }
        )*
    };
}

macro_rules! impl_subgroup_shuffle {
    ($($name:ident : $ty:ty),* $(,)?) => {
        $(
            #[unsafe(no_mangle)]
            #[inline(never)]
            #[cold]
            pub extern "C" fn $name(val: $ty, lane_or_mask: u32) -> $ty {
                let _ = black_box(lane_or_mask);
                black_box(val)
            }
        )*
    };
}

macro_rules! impl_subgroup_clustered {
    ($($name:ident : $ty:ty),* $(,)?) => {
        $(
            #[unsafe(no_mangle)]
            #[inline(never)]
            #[cold]
            pub extern "C" fn $name(val: $ty, cluster_size: u32) -> $ty {
                let _ = black_box(cluster_size);
                black_box(val)
            }
        )*
    };
}

impl_subgroup_clustered!(
    __enki_subgroup_clustered_add_i32 : i32,
    __enki_subgroup_clustered_add_u32 : u32,
    __enki_subgroup_clustered_add_f32 : f32,
    __enki_subgroup_clustered_add_i64 : i64,
    __enki_subgroup_clustered_add_u64 : u64,
    __enki_subgroup_clustered_add_f64 : f64,

    __enki_subgroup_clustered_mul_i32 : i32,
    __enki_subgroup_clustered_mul_u32 : u32,
    __enki_subgroup_clustered_mul_f32 : f32,
    __enki_subgroup_clustered_mul_i64 : i64,
    __enki_subgroup_clustered_mul_u64 : u64,
    __enki_subgroup_clustered_mul_f64 : f64,

    __enki_subgroup_clustered_min_i32 : i32,
    __enki_subgroup_clustered_min_u32 : u32,
    __enki_subgroup_clustered_min_f32 : f32,
    __enki_subgroup_clustered_min_i64 : i64,
    __enki_subgroup_clustered_min_u64 : u64,
    __enki_subgroup_clustered_min_f64 : f64,

    __enki_subgroup_clustered_max_i32 : i32,
    __enki_subgroup_clustered_max_u32 : u32,
    __enki_subgroup_clustered_max_f32 : f32,
    __enki_subgroup_clustered_max_i64 : i64,
    __enki_subgroup_clustered_max_u64 : u64,
    __enki_subgroup_clustered_max_f64 : f64,

    __enki_subgroup_clustered_and_i32 : i32,
    __enki_subgroup_clustered_and_u32 : u32,
    __enki_subgroup_clustered_and_i64 : i64,
    __enki_subgroup_clustered_and_u64 : u64,

    __enki_subgroup_clustered_or_i32  : i32,
    __enki_subgroup_clustered_or_u32  : u32,
    __enki_subgroup_clustered_or_i64  : i64,
    __enki_subgroup_clustered_or_u64  : u64,

    __enki_subgroup_clustered_xor_i32 : i32,
    __enki_subgroup_clustered_xor_u32 : u32,
    __enki_subgroup_clustered_xor_i64 : i64,
    __enki_subgroup_clustered_xor_u64 : u64,
);

impl_subgroup_unary!(
    __enki_subgroup_inclusive_min_i32 : i32,
    __enki_subgroup_inclusive_min_u32 : u32,
    __enki_subgroup_inclusive_min_f32 : f32,
    __enki_subgroup_inclusive_min_i64 : i64,
    __enki_subgroup_inclusive_min_u64 : u64,
    __enki_subgroup_inclusive_min_f64 : f64,

    __enki_subgroup_inclusive_max_i32 : i32,
    __enki_subgroup_inclusive_max_u32 : u32,
    __enki_subgroup_inclusive_max_f32 : f32,
    __enki_subgroup_inclusive_max_i64 : i64,
    __enki_subgroup_inclusive_max_u64 : u64,
    __enki_subgroup_inclusive_max_f64 : f64,

    __enki_subgroup_inclusive_and_i32 : i32,
    __enki_subgroup_inclusive_and_u32 : u32,
    __enki_subgroup_inclusive_and_i64 : i64,
    __enki_subgroup_inclusive_and_u64 : u64,

    __enki_subgroup_inclusive_or_i32  : i32,
    __enki_subgroup_inclusive_or_u32  : u32,
    __enki_subgroup_inclusive_or_i64  : i64,
    __enki_subgroup_inclusive_or_u64  : u64,

    __enki_subgroup_inclusive_xor_i32 : i32,
    __enki_subgroup_inclusive_xor_u32 : u32,
    __enki_subgroup_inclusive_xor_i64 : i64,
    __enki_subgroup_inclusive_xor_u64 : u64,
);

impl_subgroup_exclusive!(
    __enki_subgroup_exclusive_min_i32 : i32 => i32::MAX,
    __enki_subgroup_exclusive_min_u32 : u32 => u32::MAX,
    __enki_subgroup_exclusive_min_f32 : f32 => f32::INFINITY,
    __enki_subgroup_exclusive_min_i64 : i64 => i64::MAX,
    __enki_subgroup_exclusive_min_u64 : u64 => u64::MAX,
    __enki_subgroup_exclusive_min_f64 : f64 => f64::INFINITY,

    __enki_subgroup_exclusive_max_i32 : i32 => i32::MIN,
    __enki_subgroup_exclusive_max_u32 : u32 => 0,
    __enki_subgroup_exclusive_max_f32 : f32 => f32::NEG_INFINITY,
    __enki_subgroup_exclusive_max_i64 : i64 => i64::MIN,
    __enki_subgroup_exclusive_max_u64 : u64 => 0,
    __enki_subgroup_exclusive_max_f64 : f64 => f64::NEG_INFINITY,

    __enki_subgroup_exclusive_and_i32 : i32 => -1,
    __enki_subgroup_exclusive_and_u32 : u32 => u32::MAX,
    __enki_subgroup_exclusive_and_i64 : i64 => -1,
    __enki_subgroup_exclusive_and_u64 : u64 => u64::MAX,

    __enki_subgroup_exclusive_or_i32  : i32 => 0,
    __enki_subgroup_exclusive_or_u32  : u32 => 0,
    __enki_subgroup_exclusive_or_i64  : i64 => 0,
    __enki_subgroup_exclusive_or_u64  : u64 => 0,

    __enki_subgroup_exclusive_xor_i32 : i32 => 0,
    __enki_subgroup_exclusive_xor_u32 : u32 => 0,
    __enki_subgroup_exclusive_xor_i64 : i64 => 0,
    __enki_subgroup_exclusive_xor_u64 : u64 => 0,
);

impl_subgroup_unary!(
    __enki_subgroup_broadcast_first_i32 : i32,
    __enki_subgroup_broadcast_first_u32 : u32,
    __enki_subgroup_broadcast_first_f32 : f32,
    __enki_subgroup_broadcast_first_i64 : i64,
    __enki_subgroup_broadcast_first_u64 : u64,
    __enki_subgroup_broadcast_first_f64 : f64,
);

impl_subgroup_shuffle!(
    __enki_subgroup_shuffle_i32      : i32,
    __enki_subgroup_shuffle_u32      : u32,
    __enki_subgroup_shuffle_f32      : f32,
    __enki_subgroup_shuffle_i64      : i64,
    __enki_subgroup_shuffle_u64      : u64,
    __enki_subgroup_shuffle_f64      : f64,

    __enki_subgroup_shuffle_xor_i32  : i32,
    __enki_subgroup_shuffle_xor_u32  : u32,
    __enki_subgroup_shuffle_xor_f32  : f32,
    __enki_subgroup_shuffle_xor_i64  : i64,
    __enki_subgroup_shuffle_xor_u64  : u64,
    __enki_subgroup_shuffle_xor_f64  : f64,

    __enki_subgroup_shuffle_up_i32   : i32,
    __enki_subgroup_shuffle_up_u32   : u32,
    __enki_subgroup_shuffle_up_f32   : f32,
    __enki_subgroup_shuffle_up_i64   : i64,
    __enki_subgroup_shuffle_up_u64   : u64,
    __enki_subgroup_shuffle_up_f64   : f64,

    __enki_subgroup_shuffle_down_i32 : i32,
    __enki_subgroup_shuffle_down_u32 : u32,
    __enki_subgroup_shuffle_down_f32 : f32,
    __enki_subgroup_shuffle_down_i64 : i64,
    __enki_subgroup_shuffle_down_u64 : u64,
    __enki_subgroup_shuffle_down_f64 : f64,
);

impl_subgroup_unary!(
    // Add Reduce
    __enki_subgroup_add_i32 : i32,
    __enki_subgroup_add_u32 : u32,
    __enki_subgroup_add_f32 : f32,
    __enki_subgroup_add_i64 : i64,
    __enki_subgroup_add_u64 : u64,
    __enki_subgroup_add_f64 : f64,

    // Inclusive Add Scan
    __enki_subgroup_inclusive_add_i32 : i32,
    __enki_subgroup_inclusive_add_u32 : u32,
    __enki_subgroup_inclusive_add_f32 : f32,
    __enki_subgroup_inclusive_add_i64 : i64,
    __enki_subgroup_inclusive_add_u64 : u64,
    __enki_subgroup_inclusive_add_f64 : f64,

    // Mul Reduce
    __enki_subgroup_mul_i32 : i32,
    __enki_subgroup_mul_u32 : u32,
    __enki_subgroup_mul_f32 : f32,
    __enki_subgroup_mul_i64 : i64,
    __enki_subgroup_mul_u64 : u64,
    __enki_subgroup_mul_f64 : f64,

    // Inclusive Mul Scan
    __enki_subgroup_inclusive_mul_i32 : i32,
    __enki_subgroup_inclusive_mul_u32 : u32,
    __enki_subgroup_inclusive_mul_f32 : f32,
    __enki_subgroup_inclusive_mul_i64 : i64,
    __enki_subgroup_inclusive_mul_u64 : u64,
    __enki_subgroup_inclusive_mul_f64 : f64,

    // Min Reduce
    __enki_subgroup_min_i32 : i32,
    __enki_subgroup_min_u32 : u32,
    __enki_subgroup_min_f32 : f32,
    __enki_subgroup_min_i64 : i64,
    __enki_subgroup_min_u64 : u64,
    __enki_subgroup_min_f64 : f64,

    // Max Reduce
    __enki_subgroup_max_i32 : i32,
    __enki_subgroup_max_u32 : u32,
    __enki_subgroup_max_f32 : f32,
    __enki_subgroup_max_i64 : i64,
    __enki_subgroup_max_u64 : u64,
    __enki_subgroup_max_f64 : f64,

    // Bitwise Reduce (Integers only)
    __enki_subgroup_and_i32 : i32,
    __enki_subgroup_and_u32 : u32,
    __enki_subgroup_and_i64 : i64,
    __enki_subgroup_and_u64 : u64,

    __enki_subgroup_or_i32  : i32,
    __enki_subgroup_or_u32  : u32,
    __enki_subgroup_or_i64  : i64,
    __enki_subgroup_or_u64  : u64,

    __enki_subgroup_xor_i32 : i32,
    __enki_subgroup_xor_u32 : u32,
    __enki_subgroup_xor_i64 : i64,
    __enki_subgroup_xor_u64 : u64,
);

// --- Exclusive Scans (CPU subgroup size = 1 => returns identity element) ---
impl_subgroup_exclusive!(
    __enki_subgroup_exclusive_add_i32 : i32 => 0,
    __enki_subgroup_exclusive_add_u32 : u32 => 0,
    __enki_subgroup_exclusive_add_f32 : f32 => 0.0,
    __enki_subgroup_exclusive_add_i64 : i64 => 0,
    __enki_subgroup_exclusive_add_u64 : u64 => 0,
    __enki_subgroup_exclusive_add_f64 : f64 => 0.0,

    __enki_subgroup_exclusive_mul_i32 : i32 => 1,
    __enki_subgroup_exclusive_mul_u32 : u32 => 1,
    __enki_subgroup_exclusive_mul_f32 : f32 => 1.0,
    __enki_subgroup_exclusive_mul_i64 : i64 => 1,
    __enki_subgroup_exclusive_mul_u64 : u64 => 1,
    __enki_subgroup_exclusive_mul_f64 : f64 => 1.0,
);

macro_rules! impl_subgroup_all_equal_int {
    ($($name:ident : $ty:ty),* $(,)?) => {
        $(
            #[unsafe(no_mangle)]
            #[inline(never)]
            #[cold]
            pub extern "C" fn $name(val: $ty) -> u32 {
                let _ = black_box(val);
                black_box(1)
            }
        )*
    };
}

macro_rules! impl_subgroup_all_equal_float {
    ($($name:ident : $ty:ty),* $(,)?) => {
        $(
            #[unsafe(no_mangle)]
            #[inline(never)]
            #[cold]
            pub extern "C" fn $name(val: $ty) -> u32 {
                let val = black_box(val);
                black_box(u32::from(val == val))
            }
        )*
    };
}

impl_subgroup_all_equal_int!(
    __enki_subgroup_all_equal_i32 : i32,
    __enki_subgroup_all_equal_u32 : u32,
    __enki_subgroup_all_equal_i64 : i64,
    __enki_subgroup_all_equal_u64 : u64,
);

impl_subgroup_all_equal_float!(
    __enki_subgroup_all_equal_f32 : f32,
    __enki_subgroup_all_equal_f64 : f64,
);
