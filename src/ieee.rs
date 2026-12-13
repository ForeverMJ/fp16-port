//! Portable arithmetic mirrors the pinned FP16 conversion order.
pub fn fp16_ieee_to_fp32_bits(h: u16) -> u32 {
    let w = u32::from(h) << 16;
    let sign = w & 0x8000_0000;
    let n = w & 0x7fff_ffff;
    if n == 0 {
        return sign;
    }
    let shift = n.leading_zeros().saturating_sub(5);
    let inf_nan = (((n + 0x0400_0000) as i32 >> 8) as u32) & 0x7f80_0000;
    sign | (((n << shift >> 3) + ((0x70 - shift) << 23)) | inf_nan)
}
pub fn fp16_ieee_to_fp32_value(h: u16) -> f32 {
    let w = u32::from(h) << 16;
    let twice = w.wrapping_mul(2);
    let v = if twice < 1 << 27 {
        f32::from_bits((twice >> 17) | (126 << 23)) - 0.5
    } else {
        f32::from_bits((twice >> 4) + (0xe0 << 23)) * f32::from_bits(0x0780_0000)
    };
    f32::from_bits((w & 0x8000_0000) | v.to_bits())
}
pub fn fp16_ieee_from_fp32_value(f: f32) -> u16 {
    let w = f.to_bits();
    let twice = w.wrapping_mul(2);
    let sign = (w >> 16) as u16 & 0x8000;
    let base = (f.abs() * f32::from_bits(0x7780_0000)) * f32::from_bits(0x0880_0000);
    let bias = (twice & 0xff00_0000).max(0x7100_0000);
    let bits = (base + f32::from_bits((bias >> 1) + 0x0780_0000)).to_bits();
    sign | if twice > 0xff00_0000 {
        0x7e00
    } else {
        (((bits >> 13) & 0x7c00) + (bits & 0xfff)) as u16
    }
}
