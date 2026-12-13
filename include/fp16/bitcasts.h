#pragma once
#ifndef FP16_BITCASTS_H
#define FP16_BITCASTS_H
#include <stdint.h>
#ifdef __cplusplus
#include <cstdint>
#endif
#ifdef __cplusplus
extern "C" {
#endif
float fp32_from_bits(uint32_t w);
uint32_t fp32_to_bits(float f);
double fp64_from_bits(uint64_t w);
uint64_t fp64_to_bits(double f);
#ifdef __cplusplus
}
#endif

#endif /* FP16_BITCASTS_H */
