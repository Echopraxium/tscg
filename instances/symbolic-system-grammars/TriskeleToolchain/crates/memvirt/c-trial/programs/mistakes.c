/* memvirt/c-trial/programs/mistakes.c
   Author: Echopraxium with the collaboration of Claude AI
   Version: 0.1.0
   One deliberate mistake per number. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    volatile int zero = 0;
    char *volatile p = malloc(20), *volatile q;
    p[0] = 1;
    switch (atoi(argv[1])) {
    case 1: free(p); q = malloc(20); q[0] = 2; printf("%d\n", p[0]); break;
    case 2: free(p); free(p); break;
    case 3: for (int i = 0; i <= 20 + zero; i++) p[i] = 0; break;
    case 4: p[zero - 1] = 0; break;
    case 5: free(p + 4); break;
    case 6: q = realloc(p, 21); p[0] = 0; break;
    /* the trial's heap marker, bit 63, is put back: only the tag is missing */
    case 7: q = (char *)(uintptr_t)(((uintptr_t)p & 0xFFFFFFFFu) | (uintptr_t)1 << 63); q[0] = 0; break;
    }
    return 0;
}
