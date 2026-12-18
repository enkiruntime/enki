use core::hint::black_box;

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_rsqrt_f32(x: f32) -> f32 {
    let x = black_box(x);
    black_box(1.0_f32 / x.sqrt())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_rsqrt_f64(x: f64) -> f64 {
    let x = black_box(x);
    black_box(1.0_f64 / x.sqrt())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_fract_f32(x: f32) -> f32 {
    let x = black_box(x);
    black_box(x - x.floor())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_fract_f64(x: f64) -> f64 {
    let x = black_box(x);
    black_box(x - x.floor())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_sign_f32(x: f32) -> f32 {
    let x = black_box(x);
    let res = if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else if x == 0.0 {
        0.0
    } else {
        x
    };
    black_box(res)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_sign_f64(x: f64) -> f64 {
    let x = black_box(x);
    let res = if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else if x == 0.0 {
        0.0
    } else {
        x
    };
    black_box(res)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_saturate_f32(x: f32) -> f32 {
    let x = black_box(x);
    black_box(x.clamp(0.0, 1.0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_saturate_f64(x: f64) -> f64 {
    let x = black_box(x);
    black_box(x.clamp(0.0, 1.0))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_radians_f32(deg: f32) -> f32 {
    let deg = black_box(deg);
    black_box(deg.to_radians())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_radians_f64(deg: f64) -> f64 {
    let deg = black_box(deg);
    black_box(deg.to_radians())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_degrees_f32(rad: f32) -> f32 {
    let rad = black_box(rad);
    black_box(rad.to_degrees())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_degrees_f64(rad: f64) -> f64 {
    let rad = black_box(rad);
    black_box(rad.to_degrees())
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_step_f32(edge: f32, x: f32) -> f32 {
    let (edge, x) = (black_box(edge), black_box(x));
    black_box(if x < edge { 0.0 } else { 1.0 })
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_step_f64(edge: f64, x: f64) -> f64 {
    let (edge, x) = (black_box(edge), black_box(x));
    black_box(if x < edge { 0.0 } else { 1.0 })
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_mix_f32(a: f32, b: f32, t: f32) -> f32 {
    let (a, b, t) = (black_box(a), black_box(b), black_box(t));
    black_box(a * (1.0 - t) + b * t)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_mix_f64(a: f64, b: f64, t: f64) -> f64 {
    let (a, b, t) = (black_box(a), black_box(b), black_box(t));
    black_box(a * (1.0 - t) + b * t)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_smoothstep_f32(edge0: f32, edge1: f32, x: f32) -> f32 {
    let (edge0, edge1, x) = (black_box(edge0), black_box(edge1), black_box(x));
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    black_box(t * t * (3.0 - 2.0 * t))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_math_smoothstep_f64(edge0: f64, edge1: f64, x: f64) -> f64 {
    let (edge0, edge1, x) = (black_box(edge0), black_box(edge1), black_box(x));
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    black_box(t * t * (3.0 - 2.0 * t))
}
