/* memvirt/c-trial/programs/idioms.c
   Author: Echopraxium with the collaboration of Claude AI
   Version: 0.1.0
   Usual C habits on heap pointers. Prints one checksum per section. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct node { struct node *next; int value; char name[12]; } node;
typedef struct { int before; node link; } owner;
#define OWNER(p) ((owner *)((char *)(p) - offsetof(owner, link)))

static size_t length(const char *s) { const char *p = s; while (*p) p++; return p - s; }
static char *copy(const char *s) {
    char *d = malloc(length(s) + 1), *p = d;
    while ((*p++ = *s++)) ;
    return d;
}
static void sort(void *base, size_t n, size_t size, int (*less)(const void *, const void *)) {
    char *b = base;
    for (size_t i = 1; i < n; i++)
        for (char *p = b + i * size; p > b && less(p, p - size); p -= size)
            for (size_t k = 0; k < size; k++) { char t = p[k]; p[k] = p[k - size]; p[(ptrdiff_t)k - (ptrdiff_t)size] = t; }
}
static int by_value(const void *a, const void *b) { return ((const node *)a)->value < ((const node *)b)->value; }
static unsigned hash(const char *s) { unsigned h = 5381; while (*s) h = h * 33 + (unsigned char)*s++; return h; }

int main(void) {
    unsigned x = 12345, sum = 0;
    /* linked list, pointer to pointer deletion */
    node *head = 0;
    for (int i = 0; i < 1000; i++) { node *n = malloc(sizeof *n); n->value = i; n->next = head; head = n; }
    for (node **p = &head; *p; ) { node *n = *p; if (n->value % 3) { *p = n->next; free(n); } else p = &n->next; }
    for (node *n = head; n; n = n->next) sum += n->value;
    printf("list %u\n", sum);
    /* strings, array of pointers, growing with realloc */
    char **words = 0; int count = 0, room = 0;
    for (int i = 0; i < 500; i++) {
        char w[16]; int k = 0; x = x * 1103515245 + 12345;
        for (unsigned v = x >> 16 | 1; v; v /= 26) w[k++] = 'a' + v % 26;
        w[k] = 0;
        if (count == room) words = realloc(words, (room = room ? room * 2 : 4) * sizeof *words);
        words[count++] = copy(w);
    }
    sum = 0; for (int i = 0; i < count; i++) sum ^= hash(words[i]);
    printf("words %u\n", sum);
    /* structs by value, generic sort by bytes through a function pointer */
    node *a = calloc(200, sizeof *a);
    for (int i = 0; i < 200; i++) { node n = { 0, 0, "abc" }; x = x * 1103515245 + 12345; n.value = x >> 16 & 1023; a[i] = n; }
    sort(a, 200, sizeof *a, by_value);
    sum = 0; for (int i = 0; i < 200; i++) sum = sum * 31 + a[i].value + a[i].name[2];
    printf("sort %u\n", sum);
    /* container_of, pointer <-> integer, flag in the low bit, xor */
    owner *o = malloc(sizeof *o); o->before = 77;
    uintptr_t u = (uintptr_t)&o->link; u |= 1;
    node *back = (node *)(u & ~(uintptr_t)1);
    uintptr_t both = (uintptr_t)o ^ (uintptr_t)a;
    printf("casts %d %d %d\n", OWNER(back)->before, (node *)(both ^ (uintptr_t)o) == a, (int)(&a[7] - &a[2]));
    /* same bytes seen through several types */
    unsigned char *raw = malloc(64);
    for (int i = 0; i < 64; i++) raw[i] = i * 7;
    double d = 1.5; for (int i = 0; i < 8; i++) raw[9 + i] = ((unsigned char *)&d)[i];
    printf("types %u %d\n", *(uint32_t *)(raw + 21), *(double *)(raw + 9) == 1.5);
    /* enough work to time */
    unsigned total = 0;
    for (int r = 0; r < 3000; r++) for (int i = 0; i < count; i++) total += hash(words[i]);
    printf("work %u\n", total);
    for (int i = 0; i < count; i++) free(words[i]);
    free(words); free(a); free(o); free(raw);
    return 0;
}
