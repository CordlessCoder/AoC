# Advent of Code 2026

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Measured in several runs:

- day01/part1, day01/part2: `262d96ac9453` with uncommitted changes, 2026-12-03, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, features: unsafe_optimizations, real input
- day02/part1, day02/part2: `3a91dc8c635a` with uncommitted changes, 2026-12-02, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, features: unsafe_optimizations, real input

![Measured parts of 2026 ranked from slowest to fastest, with confidence intervals](slowest.svg)

| Day | Part 1 | Part 2 |
| :-- | --: | --: |
| [Day 1](../../years/2026/src/day01.rs) | 8.47 µs (8.44–8.49) | 8.66 µs (8.62–8.71) |
| [Day 2](../../years/2026/src/day02.rs) | 21.1 ns (21.1–21.2) | 3.12 ns (3.11–3.13) |
| [Day 3](../../years/2026/src/day03.rs) | not benchmarked | not benchmarked |

Sum of the measured parts: 17.2 µs (4 of 4 benchmarked parts measured).

## Instructions per solve

Instructions Callgrind counted for one solve, same boundary as above. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured in several runs:

- day01/part1, day01/part2: `262d96ac9453` with uncommitted changes, 2026-12-03, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input
- day02/part1, day02/part2: `3a91dc8c635a` with uncommitted changes, 2026-12-02, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input

| Day | Part 1 | Part 2 | Part 1, est. cycles | Part 2, est. cycles |
| :-- | --: | --: | --: | --: |
| 1 | 189,918 | 189,889 | 216,724 | 216,612 |
| 2 | 985 | 296 | 1,545 | 827 |
| 3 | not benchmarked | not benchmarked | not benchmarked | not benchmarked |
