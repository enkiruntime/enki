use core::hint::black_box;

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bitfield_extract_u32(val: u32, offset: u32, count: u32) -> u32 {
    let (val, offset, count) = (black_box(val), black_box(offset), black_box(count));
    if count == 0 || offset >= 32 {
        return black_box(0);
    }
    let count = count.min(32 - offset);
    let mask = if count == 32 {
        u32::MAX
    } else {
        (1_u32 << count) - 1
    };
    black_box((val >> offset) & mask)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bitfield_extract_i32(val: i32, offset: u32, count: u32) -> i32 {
    let (val, offset, count) = (black_box(val), black_box(offset), black_box(count));
    if count == 0 || offset >= 32 {
        return black_box(0);
    }
    let count = count.min(32 - offset);
    let shift = 32 - count;
    let val_shifted = (val as u32) << (shift - offset);
    black_box((val_shifted as i32) >> shift)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bitfield_insert_u32(
    base: u32,
    insert: u32,
    offset: u32,
    count: u32,
) -> u32 {
    let (base, insert, offset, count) = (
        black_box(base),
        black_box(insert),
        black_box(offset),
        black_box(count),
    );
    if count == 0 || offset >= 32 {
        return black_box(base);
    }
    let count = count.min(32 - offset);
    let mask = if count == 32 {
        u32::MAX
    } else {
        (1_u32 << count) - 1
    };
    let mask_shifted = mask << offset;
    black_box((base & !mask_shifted) | ((insert & mask) << offset))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_mul_hi_u32(a: u32, b: u32) -> u32 {
    let (a, b) = (black_box(a), black_box(b));
    let res = (a as u64) * (b as u64);
    black_box((res >> 32) as u32)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_mul_hi_i32(a: i32, b: i32) -> i32 {
    let (a, b) = (black_box(a), black_box(b));
    let res = (a as i64) * (b as i64);
    black_box((res >> 32) as i32)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_mul_hi_u64(a: u64, b: u64) -> u64 {
    let (a, b) = (black_box(a), black_box(b));
    let res = (a as u128) * (b as u128);
    black_box((res >> 64) as u64)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_mul_hi_i64(a: i64, b: i64) -> i64 {
    let (a, b) = (black_box(a), black_box(b));
    let res = (a as i128) * (b as i128);
    black_box((res >> 64) as i64)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bits_f32_to_f16(val: f32) -> u32 {
    let val = black_box(val);
    black_box(f32_to_f16_bits_sw(val) as u32)
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bits_f16_to_f32(bits: u32) -> f32 {
    let bits = black_box(bits);
    black_box(f16_bits_to_f32_sw((bits & 0xFFFF) as u16))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bits_pack_half2(x: f32, y: f32) -> u32 {
    let (x, y) = (black_box(x), black_box(y));
    let hx = f32_to_f16_bits_sw(x) as u32;
    let hy = f32_to_f16_bits_sw(y) as u32;
    black_box(hx | (hy << 16))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bits_unpack_half2(packed: u32, lane: u32) -> f32 {
    let (packed, lane) = (black_box(packed), black_box(lane));
    let raw = if (lane & 1) == 0 {
        packed & 0xFFFF
    } else {
        (packed >> 16) & 0xFFFF
    };
    black_box(f16_bits_to_f32_sw(raw as u16))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bits_pack_snorm4(x: f32, y: f32, z: f32, w: f32) -> u32 {
    let (x, y, z, w) = (black_box(x), black_box(y), black_box(z), black_box(w));
    let px = (pack_snorm(x, 127.0) as u8) as u32;
    let py = (pack_snorm(y, 127.0) as u8) as u32;
    let pz = (pack_snorm(z, 127.0) as u8) as u32;
    let pw = (pack_snorm(w, 127.0) as u8) as u32;
    black_box(px | (py << 8) | (pz << 16) | (pw << 24))
}

#[unsafe(no_mangle)]
#[inline(never)]
#[cold]
pub extern "C" fn __enki_bits_unpack_snorm4(packed: u32, lane: u32) -> f32 {
    let (packed, lane) = (black_box(packed), black_box(lane));
    let shift = (lane & 3) * 8;
    let channel = ((packed >> shift) as i8) as i32;
    black_box(unpack_snorm(channel, 127.0))
}

#[inline(always)]
fn f32_to_f16_bits_sw(val: f32) -> u16 {
    let f_bits = val.to_bits();
    let sign = (f_bits >> 31) & 0x0001;
    let exp = ((f_bits >> 23) & 0x00FF) as i32;
    let mant = f_bits & 0x007F_FFFF;

    if exp == 255 {
        let new_mant = if mant != 0 { 0x0200 } else { 0 };
        return ((sign << 15) | 0x7C00 | new_mant) as u16;
    }

    let new_exp = exp - 127 + 15;

    if new_exp >= 31 {
        return ((sign << 15) | 0x7C00) as u16;
    }

    if new_exp <= 0 {
        let shift = (14 - new_exp) as u32;
        if shift > 24 {
            return (sign << 15) as u16;
        }
        let mant_full = mant | 0x0080_0000;
        let half = 1_u32 << (shift - 1);
        let lsb = (mant_full >> shift) & 1;
        let rounding_bias = (half - 1) + lsb;
        let sub_mant = (mant_full + rounding_bias) >> shift;
        return ((sign << 15) | sub_mant) as u16;
    }

    let lsb = (mant >> 13) & 1;
    let rounding_bias = 0x0FFF + lsb;
    let rounded = ((new_exp as u32) << 10) + ((mant + rounding_bias) >> 13);
    ((sign << 15) | rounded) as u16
}

#[inline(always)]
fn f16_bits_to_f32_sw(bits: u16) -> f32 {
    let sign = ((bits >> 15) & 1) as u32;
    let exp = ((bits >> 10) & 0x1F) as u32;
    let mant = (bits & 0x03FF) as u32;

    if exp == 0x1F {
        let f_mant = if mant != 0 { 0x0040_0000 } else { 0 };
        return f32::from_bits((sign << 31) | 0x7F80_0000 | f_mant);
    }

    if exp == 0 {
        if mant == 0 {
            return f32::from_bits(sign << 31);
        }
        let mut sub_mant = mant;
        let mut shift = 0;
        while (sub_mant & 0x0400) == 0 {
            sub_mant <<= 1;
            shift += 1;
        }
        sub_mant &= 0x03FF;
        let f_exp = (127 - 15 + 1 - shift) as u32;
        let f_mant = sub_mant << 13;
        return f32::from_bits((sign << 31) | (f_exp << 23) | f_mant);
    }

    let f_exp = exp + (127 - 15);
    let f_mant = mant << 13;
    f32::from_bits((sign << 31) | (f_exp << 23) | f_mant)
}

#[inline(always)]
pub fn f32_to_f16_bits(val: f32) -> u16 {
    __enki_bits_f32_to_f16(val) as u16
}

#[inline(always)]
pub fn f16_bits_to_f32(bits: u16) -> f32 {
    __enki_bits_f16_to_f32(bits as u32)
}

#[inline(always)]
pub fn f32_to_bf16_bits(val: f32) -> u16 {
    let f_bits = val.to_bits();
    if (f_bits & 0x7FFF_FFFF) > 0x7F80_0000 {
        return ((f_bits >> 16) | 0x0040) as u16;
    }
    let lsb = (f_bits >> 16) & 1;
    let rounding_bias = 0x7FFF + lsb;
    ((f_bits.wrapping_add(rounding_bias)) >> 16) as u16
}

#[inline(always)]
pub fn bf16_bits_to_f32(bits: u16) -> f32 {
    f32::from_bits((bits as u32) << 16)
}

#[inline(always)]
pub fn pack_unorm(val: f32, max_val: f32) -> u32 {
    (val.clamp(0.0, 1.0) * max_val + 0.5) as u32
}

#[inline(always)]
pub fn unpack_unorm(val: u32, max_val: f32) -> f32 {
    (val as f32) / max_val
}

#[inline(always)]
pub fn pack_snorm(val: f32, max_val: f32) -> i32 {
    let clamped = val.clamp(-1.0, 1.0);
    (clamped * max_val + 0.5_f32.copysign(clamped)) as i32
}

#[inline(always)]
pub fn unpack_snorm(val: i32, max_val: f32) -> f32 {
    ((val as f32) / max_val).clamp(-1.0, 1.0)
}
