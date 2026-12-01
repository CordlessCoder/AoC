// Solver adapter for main.c's solve(). main.c is included unchanged; its own main is renamed,
// and loses main's implicit return 0, hence the pragma.
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wreturn-type"
#define main legacy_main
#include "main.c"
#undef main
#pragma GCC diagnostic pop

#include "../../../adapters/c/aoc_bench.h"

static uint64_t solve_part1(const uint8_t *input, size_t len) {
    Buffer buffer = {(uint8_t *)input, len, len};
    return solve(buffer);
}

int main(void) { return aoc_bench_main_u64(solve_part1); }
