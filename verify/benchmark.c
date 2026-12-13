#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <time.h>
#include <nnpack.h>
int main(void) {
    enum { inputs=257, outputs=16, calls=30000 };
    float x[inputs], y[outputs]; uint16_t w[inputs*outputs];
    for(unsigned j=0;j<inputs;j++) x[j]=((int)(j%101)-50)/32.f;
    for(unsigned j=0;j<inputs*outputs;j++) w[j]=(uint16_t)(0x3000u + (j * 1031u) % 0x1000u);
    if(nnp_initialize()!=nnp_status_success) return 1;
    double checksum=0;
    struct timespec start,end;
    for(int i=-100;i<calls;i++){
        if(i==0) clock_gettime(CLOCK_MONOTONIC,&start);
        if(nnp_fully_connected_inference_f16f32(inputs,outputs,x,w,y,NULL)!=nnp_status_success) return 1;
        checksum+=y[(unsigned)i%outputs];
    }
    clock_gettime(CLOCK_MONOTONIC,&end);
    double ns=(end.tv_sec-start.tv_sec)*1e9+(end.tv_nsec-start.tv_nsec);
    printf("%.3f %.17g\n",ns/calls,checksum);
    return nnp_deinitialize()!=nnp_status_success;
}
