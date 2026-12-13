#include <fp16.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <fenv.h>
extern uint32_t ref_ib(uint16_t), ref_ab(uint16_t);
extern float ref_iv(uint16_t), ref_av(uint16_t);
extern uint16_t ref_in(float), ref_an(float);
static uint32_t bits(float x) { uint32_t u; memcpy(&u,&x,4); return u; }
static float value(uint32_t u) { float x; memcpy(&x,&u,4); return x; }
static void check(const char *op, uint32_t in, uint32_t a, uint32_t b) {
    if(a != b) { fprintf(stderr,"%s(%08x): oracle=%08x rust=%08x\n",op,in,a,b); exit(1); }
}
int main(void) {
    if (fesetround(FE_TONEAREST)) return 2;
    for (uint32_t h=0;h<65536;h++) {
        check("ieee bits",h,ref_ib(h),fp16_ieee_to_fp32_bits(h));
        check("alt bits",h,ref_ab(h),fp16_alt_to_fp32_bits(h));
        check("ieee value",h,bits(ref_iv(h)),bits(fp16_ieee_to_fp32_value(h)));
        check("alt value",h,bits(ref_av(h)),bits(fp16_alt_to_fp32_value(h)));
    }
    for (uint64_t i=0;i<(UINT64_C(1)<<32);i++) {
        float f=value((uint32_t)i);
        check("ieee narrow",i,ref_in(f),fp16_ieee_from_fp32_value(f));
#if !FP16_USE_NATIVE_CONVERSION
        check("alt narrow",i,ref_an(f),fp16_alt_from_fp32_value(f));
#endif
    }
#if FP16_USE_NATIVE_CONVERSION
    const int modes[]={FE_UPWARD,FE_DOWNWARD,FE_TOWARDZERO,FE_TONEAREST};
    const uint32_t probes[]={0x33000000,0xb3000000,0x3f801000,0xbf801000,0x477ff000,0xc77ff000,0x7fa02000};
    for (size_t m=0;m<4;m++) {
        if(fesetround(modes[m]))return 2;
        for(size_t n=0;n<sizeof(probes)/sizeof(*probes);n++)
            check("native rounding",probes[n],ref_in(value(probes[n])),fp16_ieee_from_fp32_value(value(probes[n])));
    }
#endif
    return 0;
}
