#pragma once
#ifndef FP16_FP16_H
#define FP16_FP16_H
#include "bitcasts.h"
#include "macros.h"
#ifdef __cplusplus
#include <cmath>
#else
#include <math.h>
#endif

#ifdef __cplusplus
extern "C" {
#endif
uint32_t fp16_ieee_to_fp32_bits(uint16_t h);
float fp16_ieee_to_fp32_value(uint16_t h);
uint16_t fp16_ieee_from_fp32_value(float f);
uint32_t fp16_alt_to_fp32_bits(uint16_t h);
float fp16_alt_to_fp32_value(uint16_t h);
uint16_t fp16_alt_from_fp32_value(float f);
/* The upstream build switch belongs to the including translation unit. */
#if FP16_USE_NATIVE_CONVERSION
float fp16_port_native_widen(uint16_t h);
uint16_t fp16_port_native_narrow(float f);
#define fp16_ieee_to_fp32_value fp16_port_native_widen
#define fp16_ieee_from_fp32_value fp16_port_native_narrow
#endif
#ifdef __cplusplus
}
#endif

#endif /* FP16_FP16_H */
