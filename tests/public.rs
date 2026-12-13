use fp16_port::*;

#[test]
fn ieee_and_alternative_exponent_31() {
    assert_eq!(fp16_ieee_to_fp32_value(0x7c00), f32::INFINITY);
    assert_eq!(fp16_alt_to_fp32_value(0x7c00), 65536.);
    assert_eq!(fp16_alt_from_fp32_value(f32::INFINITY), 0x7fff);
    assert_eq!(fp16_alt_from_fp32_value(f32::NEG_INFINITY), 0xffff);
}
#[test]
fn widths_and_nan_payloads() {
    for h in [0x0000, 0x8000, 0x0001, 0x03ff, 0x0400, 0xbc00, 0x7bff] {
        assert_eq!(fp16_ieee_from_fp32_value(fp16_ieee_to_fp32_value(h)), h);
        assert_eq!(fp16_alt_from_fp32_value(fp16_alt_to_fp32_value(h)), h);
    }
    assert_eq!(fp16_ieee_to_fp32_bits(0x7c01), 0x7f802000);
    assert_eq!(fp16_ieee_to_fp32_value(0x7c01).to_bits(), 0x7fc02000);
    assert_eq!(fp16_alt_to_fp32_bits(0x8000), 0x80000000);
    for w in [0, 0x8000000000000000, 0x7ff0000000000001, u64::MAX] {
        assert_eq!(fp64_to_bits(fp64_from_bits(w)), w);
    }
    assert_eq!(fp32_to_bits(fp32_from_bits(0xff800001)), 0xff800001);
}
