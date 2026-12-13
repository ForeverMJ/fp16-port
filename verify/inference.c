#include <stdint.h>
#include <stdio.h>
#include "nnpack.h"

int main(void) {
    if(nnp_initialize()!=nnp_status_success) return 1;
    /* Include complete 16-bit weight domain, cover all tail widths and both
       multi-row and single-row scalar microkernel calls through the public API. */
    unsigned counter=0;
    float x[257], output[17];
    uint16_t weights[17*257];
    for(unsigned batch=0;batch<64;batch++) {
        int channels=194+(batch%64);
        int neurons=9+(batch%9);
        for(int j=0;j<channels;j++) x[j]=((int)((j*37+batch)%101)-50)/32.0f;
        for(int i=0;i<channels*neurons;i++) weights[i]=(uint16_t)(counter++);
        if(nnp_fully_connected_inference_f16f32(channels,neurons,x,weights,output,NULL)!=nnp_status_success) return 1;
        if(fwrite(output,sizeof(float),neurons,stdout)!=(size_t)neurons) return 1;
    }
    return counter<65536 || nnp_deinitialize()!=nnp_status_success;
}
