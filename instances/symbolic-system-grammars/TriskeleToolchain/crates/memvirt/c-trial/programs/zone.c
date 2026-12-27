/* memvirt/c-trial/programs/zone.c
   Author: Echopraxium with the collaboration of Claude AI
   Version: 0.1.0
   Drives Doom's real allocator, z_zone.c (or plain malloc with -DDIRECT).
   Argument 0: a random but correct life. 1: an overflow from one object into the next. */
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include "doomtype.h"
#include "z_zone.h"

byte *I_ZoneBase(int *size) { *size = 6 << 20; return malloc(*size); }
void I_Error(char *text, ...) { va_list a; va_start(a, text); vprintf(text, a); puts(""); exit(3); }
#ifdef DIRECT
void Z_Init(void) {}
void *Z_Malloc(int size, int tag, void *user) { return malloc(size); }
void Z_Free(void *p) { free(p); }
void Z_CheckHeap(void) {}
#endif

int main(int argc, char **argv) {
    static byte *live[300]; static int size[300];
    unsigned x = 1, sum = 0;
    Z_Init();
    if (atoi(argv[1])) {
        byte *volatile a = Z_Malloc(32, PU_STATIC, 0), *volatile b = Z_Malloc(32, PU_STATIC, 0);
        for (int i = 0; i < 32; i++) b[i] = 5;
        for (int i = 0; i < 128; i++) a[i] = 0;
        printf("nothing seen, neighbour now holds %d instead of 5\n", b[0]);
        return 0;
    }
    for (int step = 0; step < 200000; step++) {
        x = x * 1103515245 + 12345;
        int k = (x >> 16) % 300;
        if (live[k]) {
            for (int i = 0; i < size[k]; i++) sum = sum * 31 + live[k][i];
            Z_Free(live[k]); live[k] = 0;
        } else {
            size[k] = 1 + (x >> 8) % 500;
            live[k] = Z_Malloc(size[k], PU_STATIC, 0);
            for (int i = 0; i < size[k]; i++) live[k][i] = k + i;
        }
    }
    Z_CheckHeap();
    printf("zone %u\n", sum);
    return 0;
}
