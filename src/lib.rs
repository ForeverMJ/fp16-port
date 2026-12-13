//! Scalar IEEE and ARM alternative 16-bit conversions compatible with FP16.
//! Rust value APIs use the portable profile by default; enable the native feature
//! for native IEEE value conversions. C headers select their profile per caller.
mod alt;
mod ieee;
mod native;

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

#[no_mangle]
pub extern "C" fn fp16_ieee_to_fp32_bits(h: u16) -> u32 {
    ieee::fp16_ieee_to_fp32_bits(h)
}
#[no_mangle]
pub extern "C" fn fp16_alt_to_fp32_bits(h: u16) -> u32 {
    alt::fp16_alt_to_fp32_bits(h)
}
#[no_mangle]
pub extern "C" fn fp16_alt_to_fp32_value(h: u16) -> f32 {
    alt::fp16_alt_to_fp32_value(h)
}
#[no_mangle]
pub extern "C" fn fp16_alt_from_fp32_value(f: f32) -> u16 {
    alt::fp16_alt_from_fp32_value(f)
}

#[export_name = "fp16_ieee_to_fp32_value"]
extern "C" fn portable_widen(h: u16) -> f32 {
    ieee::fp16_ieee_to_fp32_value(h)
}
#[export_name = "fp16_ieee_from_fp32_value"]
extern "C" fn portable_narrow(f: f32) -> u16 {
    ieee::fp16_ieee_from_fp32_value(f)
}

pub fn fp16_ieee_to_fp32_value(h: u16) -> f32 {
    if cfg!(any(
        feature = "native",
        target_feature = "f16c",
        target_arch = "aarch64"
    )) {
        native::fp16_port_native_widen(h)
    } else {
        portable_widen(h)
    }
}
pub fn fp16_ieee_from_fp32_value(f: f32) -> u16 {
    if cfg!(any(
        feature = "native",
        target_feature = "f16c",
        target_arch = "aarch64"
    )) {
        native::fp16_port_native_narrow(f)
    } else {
        portable_narrow(f)
    }
}
