/*
 * A mix of ordinary computations, compiled with optimisation, whose results are printed
 * one per line. The expected output is whatever QEMU prints.
 */
#include "syscalls.h"

typedef unsigned char u8;
typedef unsigned int u32;
typedef unsigned long u64;
typedef long i64;

/* The compiler may call these even in freestanding code. */
void *memcpy(void *dst, const void *src, u64 n) {
    u8 *d = dst;
    const u8 *s = src;
    while (n--) *d++ = *s++;
    return dst;
}

void *memset(void *dst, int c, u64 n) {
    u8 *d = dst;
    while (n--) *d++ = (u8)c;
    return dst;
}

static void put(const char *label, u64 value) {
    char line[64];
    int n = 0;
    while (*label) line[n++] = *label++;
    line[n++] = '=';
    for (int shift = 60; shift >= 0; shift -= 4) line[n++] = "0123456789abcdef"[(value >> shift) & 15];
    line[n++] = '\n';
    sys_write(1, line, n);
}

static u64 bits_of(double x) {
    union { double d; u64 u; } v = { x };
    return v.u;
}

static u32 bits_of_float(float x) {
    union { float f; u32 u; } v = { x };
    return v.u;
}

__attribute__((noinline)) static u64 fib(u32 n) {
    return n < 2 ? n : fib(n - 1) + fib(n - 2);
}

static u32 lcg_state = 12345;

__attribute__((noinline)) static u32 lcg(void) {
    lcg_state = lcg_state * 1103515245u + 12345u;
    return lcg_state >> 8;
}

__attribute__((noinline)) static u32 count_primes(u32 limit) {
    u8 composite[1024];
    u32 count = 0;
    memset(composite, 0, sizeof composite);
    for (u32 i = 2; i < limit; i++) {
        if (composite[i]) continue;
        count++;
        for (u32 j = i * i; j < limit; j += i) composite[j] = 1;
    }
    return count;
}

__attribute__((noinline)) static u64 sort_checksum(void) {
    int values[64];
    for (int i = 0; i < 64; i++) values[i] = (int)(lcg() & 0xffff) - 0x8000;
    for (int i = 1; i < 64; i++) {
        int key = values[i];
        int j = i - 1;
        while (j >= 0 && values[j] > key) {
            values[j + 1] = values[j];
            j--;
        }
        values[j + 1] = key;
    }
    u64 sum = 0;
    for (int i = 0; i < 64; i++) sum = sum * 31 + (u64)(i64)values[i];
    return sum;
}

__attribute__((noinline)) static u32 crc32(const u8 *data, u64 len) {
    u32 crc = 0xffffffffu;
    for (u64 i = 0; i < len; i++) {
        crc ^= data[i];
        for (int bit = 0; bit < 8; bit++) crc = (crc >> 1) ^ (0xedb88320u & -(crc & 1));
    }
    return ~crc;
}

__attribute__((noinline)) static u64 mix64(u64 x) {
    x ^= x >> 33;
    x *= 0xff51afd7ed558ccdul;
    x ^= x >> 33;
    x *= 0xc4ceb9fe1a85ec53ul;
    x ^= x >> 33;
    return x;
}

__attribute__((noinline)) static u32 mix32(u32 x, int rotate) {
    x = (x << rotate) | (x >> (32 - rotate));
    x ^= x >> 16;
    x *= 0x85ebca6bu;
    x ^= x >> 13;
    return x;
}

__attribute__((noinline)) static i64 divide(i64 a, i64 b, int what) {
    switch (what) {
    case 0: return a / b;
    case 1: return a % b;
    case 2: return (i64)((u64)a / (u64)b);
    case 3: return (i64)((u64)a % (u64)b);
    case 4: return (int)a / (int)b;
    case 5: return (int)a % (int)b;
    case 6: return (i64)((u32)a / (u32)b);
    default: return (i64)((u32)a % (u32)b);
    }
}

struct point { i64 x, y; int tag; };

__attribute__((noinline)) static struct point step(struct point p, int n) {
    for (int i = 0; i < n; i++) {
        i64 x = p.x;
        p.x = p.y - (x >> 3);
        p.y = x * 3 + i;
        p.tag ^= (int)p.x;
    }
    return p;
}

__attribute__((noinline)) static double harmonic(int n) {
    double sum = 0.0;
    for (int k = 1; k <= n; k++) sum += 1.0 / k;
    return sum;
}

__attribute__((noinline)) static double newton_sqrt(double x) {
    double guess = x;
    for (int i = 0; i < 40; i++) guess = 0.5 * (guess + x / guess);
    return guess;
}

__attribute__((noinline)) static float polynomial(float x) {
    return ((1.5f * x - 2.25f) * x + 0.125f) * x - 7.0f;
}

void _start(void) {
    put("fib", fib(22));
    put("primes", count_primes(1000));
    put("sort", sort_checksum());
    put("crc32", crc32((const u8 *)"The quick brown fox jumps over the lazy dog", 43));

    u64 h = 0x0123456789abcdeful;
    for (int i = 0; i < 16; i++) h = mix64(h + (u64)i);
    put("mix64", h);

    u32 w = 0xdeadbeefu;
    for (int i = 1; i < 32; i++) w = mix32(w + lcg(), i);
    put("mix32", w);

    u64 d = 0;
    static const i64 operands[][2] = {
        { 1000000007, 13 }, { -1000000007, 13 }, { 1000000007, -13 }, { -7, 2 },
        { 0x7fffffffffffffff, 3 }, { -0x7fffffffffffffff - 1, 3 }, { 0x100000004, 2 },
        { -2, 2 }, { 0xffffffff, 0x10001 },
    };
    for (u64 i = 0; i < sizeof operands / sizeof operands[0]; i++)
        for (int what = 0; what < 8; what++)
            d = d * 1000003 + (u64)divide(operands[i][0], operands[i][1], what);
    put("divide", d);

    struct point p = step((struct point){ 3, -5, 1 }, 37);
    put("point.x", (u64)p.x);
    put("point.y", (u64)p.y);
    put("point.tag", (u64)(i64)p.tag);

    put("harmonic", bits_of(harmonic(100)));
    put("sqrt2", bits_of(newton_sqrt(2.0)));
    put("fsqrt", bits_of(__builtin_sqrt(harmonic(7))));
    put("poly", bits_of_float(polynomial(1.75f)));
    put("f2i", (u64)(i64)(harmonic(50) * 1000.0));
    put("i2f", bits_of_float((float)lcg() / 3.0f));
    put("f2d", bits_of((double)polynomial(-0.5f)));
    put("fcmp", (u64)((harmonic(3) < harmonic(4)) + 2 * (polynomial(2.0f) >= 0.0f)));

    sys_exit(0);
}
