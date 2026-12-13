use fp16_port::{fp16_alt_to_fp32_value, fp16_ieee_to_fp32_value};

fn main() {
    // The same bytes mean infinity in IEEE and 65536 in ARM alternative.
    let word = u16::from_le_bytes([0x00, 0x7c]);
    println!(
        "IEEE={} ARM-alternative={}",
        fp16_ieee_to_fp32_value(word),
        fp16_alt_to_fp32_value(word)
    );
}
