#[cfg(target_arch = "x86")]
use core::arch::x86 as arch;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64 as arch;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "f16c")]
unsafe fn widen_x86(h: u16) -> f32 {
    arch::_mm_cvtss_f32(arch::_mm_cvtph_ps(arch::_mm_cvtsi32_si128(i32::from(h))))
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
#[target_feature(enable = "f16c")]
unsafe fn narrow_x86(f: f32) -> u16 {
    // Immediate 4 selects MXCSR rounding, as in the upstream native conversion.
    arch::_mm_cvtsi128_si32(arch::_mm_cvtps_ph::<4>(arch::_mm_set_ss(f))) as u16
}

#[no_mangle]
pub extern "C" fn fp16_port_native_widen(h: u16) -> f32 {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("f16c") {
        // SAFETY: runtime feature detection covers the called function.
        return unsafe { widen_x86(h) };
    }
    #[cfg(target_arch = "aarch64")]
    {
        let out: f32;
        // SAFETY: scalar widening is part of the AArch64 floating-point ISA.
        unsafe {
            core::arch::asm!("fcvt {out:s}, {h:h}",out=lateout(vreg) out,h=in(vreg) h,options(nomem,nostack));
        }
        out
    }
    #[cfg(not(target_arch = "aarch64"))]
    super::portable_widen(h)
}

#[no_mangle]
pub extern "C" fn fp16_port_native_narrow(f: f32) -> u16 {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("f16c") {
        // SAFETY: runtime feature detection covers the called function.
        return unsafe { narrow_x86(f) };
    }
    #[cfg(target_arch = "aarch64")]
    {
        let out: u16;
        // SAFETY: scalar narrowing is part of the AArch64 floating-point ISA.
        unsafe {
            core::arch::asm!("fcvt {out:h}, {f:s}",out=lateout(vreg) out,f=in(vreg) f,options(nomem,nostack));
        }
        out
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let w = f.to_bits();
        if w & 0x7fff_ffff > 0x7f80_0000 {
            ((w >> 16) as u16 & 0x8000) | 0x7e00 | ((w >> 13) as u16 & 0x03ff)
        } else {
            super::portable_narrow(f)
        }
    }
}
