#![allow(unexpected_cfgs)]

#[no_mangle]
pub extern "C" fn fp32_from_bits(w: u32) -> f32 {
    f32::from_bits(w)
}

#[no_mangle]
pub extern "C" fn fp32_to_bits(f: f32) -> u32 {
    f.to_bits()
}

#[no_mangle]
pub extern "C" fn fp64_from_bits(w: u64) -> f64 {
    f64::from_bits(w)
}

#[no_mangle]
pub extern "C" fn fp64_to_bits(f: f64) -> u64 {
    f.to_bits()
}

#[inline]
fn widen_bits(h: u16, ieee: bool) -> u32 {
    let w = u32::from(h) << 16;
    let sign = w & 0x8000_0000;
    let nonsign = w & 0x7fff_ffff;
    let renorm_shift = nonsign.leading_zeros().saturating_sub(5);
    let normalized = ((nonsign << renorm_shift) >> 3)
        .wrapping_add(0x70_u32.wrapping_sub(renorm_shift) << 23);

    let inf_nan_mask = if ieee {
        (((nonsign.wrapping_add(0x0400_0000) as i32) >> 8) as u32) & 0x7f80_0000
    } else {
        0
    };
    let zero_mask = ((nonsign.wrapping_sub(1) as i32) >> 31) as u32;

    sign | ((normalized | inf_nan_mask) & !zero_mask)
}

#[no_mangle]
pub extern "C" fn fp16_ieee_to_fp32_bits(h: u16) -> u32 {
    widen_bits(h, true)
}

#[export_name = "fp16_ieee_to_fp32_value"]
pub extern "C" fn fp16_ieee_to_fp32_value_portable(h: u16) -> f32 {
    let bits = widen_bits(h, true);
    // Value conversion quiets signaling NaNs without discarding their payload.
    let quiet_bit = if h & 0x7fff > 0x7c00 { 0x0040_0000 } else { 0 };
    f32::from_bits(bits | quiet_bit)
}

#[no_mangle]
pub extern "C" fn fp16_alt_to_fp32_bits(h: u16) -> u32 {
    widen_bits(h, false)
}

#[no_mangle]
pub extern "C" fn fp16_alt_to_fp32_value(h: u16) -> f32 {
    f32::from_bits(widen_bits(h, false))
}

#[inline]
fn round_shift_even(value: u32, shift: u32) -> u32 {
    let retained = value >> shift;
    let bias = (1_u32 << (shift - 1)) - 1 + (retained & 1);
    value.wrapping_add(bias) >> shift
}

// The caller bounds the magnitude so that the rounded encoding fits.
#[inline]
fn narrow_finite(magnitude: u32) -> u16 {
    let exponent = magnitude >> 23;
    let fraction = magnitude & 0x007f_ffff;

    if exponent < 102 {
        // All magnitudes below 2^-25 round to zero.
        0
    } else if exponent < 113 {
        round_shift_even(fraction | 0x0080_0000, 126 - exponent) as u16
    } else {
        // A carry from the fraction increments the encoded exponent.
        (((exponent - 112) << 10) + round_shift_even(fraction, 13)) as u16
    }
}

#[export_name = "fp16_ieee_from_fp32_value"]
pub extern "C" fn fp16_ieee_from_fp32_value_portable(f: f32) -> u16 {
    let bits = f.to_bits();
    let sign = ((bits >> 16) as u16) & 0x8000;
    let magnitude = bits & 0x7fff_ffff;

    sign | if magnitude > 0x7f80_0000 {
        0x7e00
    } else if magnitude >= 0x4780_0000 {
        0x7c00
    } else {
        narrow_finite(magnitude)
    }
}

#[no_mangle]
pub extern "C" fn fp16_alt_from_fp32_value(f: f32) -> u16 {
    let bits = f.to_bits();
    let sign = ((bits >> 16) as u16) & 0x8000;
    // This clamp also saturates infinities and NaNs, with their sign retained.
    let magnitude = (bits & 0x7fff_ffff).min(0x47ff_e000);
    sign | narrow_finite(magnitude)
}

#[cfg(target_arch = "x86_64")]
mod x86_native {
    use core::arch::x86_64::{
        _mm_cvtph_ps, _mm_cvtps_ph, _mm_cvtsi128_si32, _mm_cvtsi32_si128, _mm_cvtss_f32,
        _mm_set_ss, _MM_FROUND_CUR_DIRECTION,
    };

    #[inline]
    pub(super) fn available() -> bool {
        std::is_x86_feature_detected!("avx") && std::is_x86_feature_detected!("f16c")
    }

    #[target_feature(enable = "avx,f16c")]
    #[inline(never)]
    pub(super) unsafe fn widen(h: u16) -> f32 {
        _mm_cvtss_f32(_mm_cvtph_ps(_mm_cvtsi32_si128(i32::from(h))))
    }

    #[target_feature(enable = "avx,f16c")]
    #[inline(never)]
    pub(super) unsafe fn narrow(f: f32) -> u16 {
        _mm_cvtsi128_si32(_mm_cvtps_ph::<{ _MM_FROUND_CUR_DIRECTION }>(_mm_set_ss(f))) as u16
    }
}

#[cfg(target_arch = "aarch64")]
mod arm_native {
    use core::arch::asm;

    #[inline]
    pub(super) fn widen(h: u16) -> f32 {
        let result: f32;
        // Read the half encoding from the low 16 bits of the input register.
        unsafe {
            asm!(
                "fcvt {result:s}, {input:h}",
                input = in(vreg) f32::from_bits(u32::from(h)),
                result = lateout(vreg) result,
                options(nomem, nostack),
            );
        }
        result
    }

    #[inline]
    pub(super) fn narrow(f: f32) -> u16 {
        let result: f32;
        // FCVT uses FPCR rounding and places the encoding in the low 16 bits.
        unsafe {
            asm!(
                "fcvt {result:h}, {input:s}",
                input = in(vreg) f,
                result = lateout(vreg) result,
                options(nomem, nostack),
            );
        }
        result.to_bits() as u16
    }
}

#[no_mangle]
pub extern "C" fn fp16_port_native_widen(h: u16) -> f32 {
    #[cfg(target_arch = "aarch64")]
    {
        arm_native::widen(h)
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        #[cfg(target_arch = "x86_64")]
        if x86_native::available() {
            // Detection verifies both F16C and usable AVX state.
            return unsafe { x86_native::widen(h) };
        }
        fp16_ieee_to_fp32_value_portable(h)
    }
}

#[no_mangle]
pub extern "C" fn fp16_port_native_narrow(f: f32) -> u16 {
    #[cfg(target_arch = "aarch64")]
    {
        arm_native::narrow(f)
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        #[cfg(target_arch = "x86_64")]
        if x86_native::available() {
            // Detection verifies both F16C and usable AVX state.
            return unsafe { x86_native::narrow(f) };
        }
        fp16_ieee_from_fp32_value_portable(f)
    }
}

#[inline]
pub fn fp16_ieee_to_fp32_value(h: u16) -> f32 {
    if cfg!(any(
        feature = "native",
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "f16c"),
    )) {
        fp16_port_native_widen(h)
    } else {
        fp16_ieee_to_fp32_value_portable(h)
    }
}

#[inline]
pub fn fp16_ieee_from_fp32_value(f: f32) -> u16 {
    if cfg!(any(
        feature = "native",
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "f16c"),
    )) {
        fp16_port_native_narrow(f)
    } else {
        fp16_ieee_from_fp32_value_portable(f)
    }
}
