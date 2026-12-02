# Advent of Code 2026

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Measured in several runs:

- day01/part1, day01/part2: `bedb1db8c76d`, 2026-12-02, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, features: unsafe_optimizations, real input
- day02/part1, day02/part2: `3a91dc8c635a` with uncommitted changes, 2026-12-02, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, features: unsafe_optimizations, real input

![Measured parts of 2026 ranked from slowest to fastest, with confidence intervals](slowest.svg)

| Day | Part 1 | Part 2 |
| :-- | --: | --: |
| [Day 1](../../years/2026/src/day01.rs) | 7.44 µs (7.43–7.45) | 7.06 µs (7.05–7.07) |
| [Day 2](../../years/2026/src/day02.rs) | 21.1 ns (21.1–21.2) | 3.12 ns (3.11–3.13) |

Sum of the measured parts: 14.5 µs (4 of 4 benchmarked parts measured).

## Instructions per solve

Instructions Callgrind counted for one solve, same boundary as above. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured in several runs:

- day01/part1, day01/part2: `0147d889a2d1`, 2026-12-01, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input
- day02/part1, day02/part2: `3a91dc8c635a` with uncommitted changes, 2026-12-02, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input

| Day | Part 1 | Part 2 | Part 1, est. cycles | Part 2, est. cycles |
| :-- | --: | --: | --: | --: |
| 1 | 240,323 | 228,813 | 301,623 | 285,305 |
| 2 | 985 | 296 | 1,545 | 827 |
