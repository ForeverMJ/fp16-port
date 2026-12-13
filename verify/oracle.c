#include <fp16.h>
#include <string.h>
/* Keep the C oracle and Rust library in separate translation units. */
uint32_t ref_ib(uint16_t x) {
    return (x & 0x7fff) ? fp16_ieee_to_fp32_bits(x) : (uint32_t)x << 16;
}
uint32_t ref_ab(uint16_t x) {
    return (x & 0x7fff) ? fp16_alt_to_fp32_bits(x) : (uint32_t)x << 16;
}
float ref_iv(uint16_t x) { return fp16_ieee_to_fp32_value(x); }
float ref_av(uint16_t x) { return fp16_alt_to_fp32_value(x); }
uint16_t ref_in(float x) { return fp16_ieee_from_fp32_value(x); }
uint16_t ref_an(float x) { return fp16_alt_from_fp32_value(x); }

float ref_fp32_from_bits(uint32_t x) {return fp32_from_bits(x);}
uint32_t ref_fp32_to_bits(float x) {return fp32_to_bits(x);}
double ref_fp64_from_bits(uint64_t x) {return fp64_from_bits(x);}
uint64_t ref_fp64_to_bits(double x) {return fp64_to_bits(x);}
