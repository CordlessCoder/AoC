// Batch protocol for solver-mode adapters written in C, as described in
// crates/aoc-harness/src/adapter.rs. Include it once, from the adapter's main file.
#ifndef AOC_BENCH_H
#define AOC_BENCH_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

typedef uint64_t (*aoc_solve_u64)(const uint8_t *input, size_t len);

static uint8_t *aoc_read_stdin(size_t *len) {
    size_t   cap  = 1 << 16;
    size_t   used = 0;
    uint8_t *buf  = malloc(cap);
    for (;;) {
        if (cap - used < 4096) {
            cap *= 2;
            buf = realloc(buf, cap);
        }
        ssize_t got = read(0, buf + used, cap - used);
        if (got < 0) {
            perror("reading stdin");
            exit(1);
        }
        if (got == 0) {
            break;
        }
        used += (size_t)got;
    }
    *len = used;
    return buf;
}

static uint64_t aoc_now_ns(void) {
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    return (uint64_t)now.tv_sec * 1000000000u + (uint64_t)now.tv_nsec;
}

static uint32_t aoc_crc32(const uint8_t *bytes, size_t len) {
    uint32_t crc = ~0u;
    for (size_t i = 0; i < len; i++) {
        crc ^= bytes[i];
        for (int bit = 0; bit < 8; bit++) {
            crc = (crc >> 1) ^ (0xEDB88320u & (0u - (crc & 1u)));
        }
    }
    return ~crc;
}

static uint64_t aoc_env_u64(const char *key, uint64_t fallback) {
    const char *value = getenv(key);
    return value ? strtoull(value, NULL, 10) : fallback;
}

// The empty asm statements stand in for black_box: the compiler must assume the input may have
// changed before each solve and that each result is used, so it can neither hoist nor drop one.
static uint64_t aoc_time_batch(aoc_solve_u64 solve, const uint8_t *input, size_t len,
                               uint64_t count) {
    uint64_t start = aoc_now_ns();
    for (uint64_t i = 0; i < count; i++) {
        __asm__ volatile("" : : "r"(input) : "memory");
        uint64_t result = solve(input, len);
        __asm__ volatile("" : : "r"(result) : "memory");
    }
    return aoc_now_ns() - start;
}

static int aoc_bench_main_u64(aoc_solve_u64 solve) {
    size_t   len;
    uint8_t *input  = aoc_read_stdin(&len);
    uint64_t answer = solve(input, len);

    const char *batch_mode = getenv("AOC_BENCH");
    if (batch_mode == NULL || strcmp(batch_mode, "1") != 0) {
        printf("%llu\n", (unsigned long long)answer);
        free(input);
        return 0;
    }

    uint64_t warmup_ns = aoc_env_u64("AOC_BENCH_WARMUP_MS", 500) * 1000000u;
    uint64_t sample_ns = aoc_env_u64("AOC_BENCH_SAMPLE_MS", 10) * 1000000u;
    uint64_t samples   = aoc_env_u64("AOC_BENCH_SAMPLES", 50);

    char text[32];
    int  text_len = snprintf(text, sizeof text, "%llu", (unsigned long long)answer);
    printf("aoc-bench 1\ninput %zu %08x\nanswer %d\n%s\n", len, aoc_crc32(input, len), text_len,
           text);

    uint64_t solves = 0, elapsed = 0, size = 1;
    while (elapsed < warmup_ns || solves == 0) {
        elapsed += aoc_time_batch(solve, input, len, size);
        solves += size;
        size *= 2;
    }
    printf("warmup %llu %llu\n", (unsigned long long)solves, (unsigned long long)elapsed);

    double   per_solve = (double)elapsed / (double)solves;
    double   wanted    = (double)sample_ns / per_solve;
    uint64_t batch     = (uint64_t)wanted;
    if ((double)batch < wanted || batch == 0) {
        batch++;
    }
    printf("batch %llu\n", (unsigned long long)batch);
    for (uint64_t i = 0; i < samples; i++) {
        uint64_t took = aoc_time_batch(solve, input, len, batch);
        printf("sample %llu %llu\n", (unsigned long long)batch, (unsigned long long)took);
    }
    printf("end\n");
    free(input);
    return 0;
}

#endif
