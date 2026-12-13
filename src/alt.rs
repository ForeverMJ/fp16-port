//! ARM alternative binary16 treats the largest exponent as finite.
pub fn fp16_alt_to_fp32_bits(h: u16) -> u32 {
    let w = u32::from(h) << 16;
    let sign = w & 0x8000_0000;
    let n = w & 0x7fff_ffff;
    if n == 0 {
        return sign;
    }
    let shift = n.leading_zeros().saturating_sub(5);
    sign | ((n << shift >> 3) + ((0x70 - shift) << 23))
}
pub fn fp16_alt_to_fp32_value(h: u16) -> f32 {
    f32::from_bits(fp16_alt_to_fp32_bits(h))
}
pub fn fp16_alt_from_fp32_value(f: f32) -> u16 {
    let w = f.to_bits();
    let sign = ((w >> 16) & 0x8000) as u16;
    let twice = w.wrapping_mul(2).min(0x8fff_c000);
    let bias = (twice & 0xff00_0000).max(113 << 24);
    let rounded = (f32::from_bits((twice >> 1) + (2 << 23))
        + f32::from_bits((bias >> 1) + (15 << 23)))
    .to_bits();
    sign | (((rounded >> 13) & 0x7c00) + (rounded & 0xfff)) as u16
}
