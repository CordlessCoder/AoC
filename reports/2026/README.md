# Advent of Code 2026

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Measured in several runs:

- day01/part1, day01/part2: `3324871a01a1` with uncommitted changes, 2026-12-03, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, features: unsafe_optimizations, real input
- day02/part1, day02/part2: `3a91dc8c635a` with uncommitted changes, 2026-12-02, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, features: unsafe_optimizations, real input
- day04/part1, day04/part2: `d28fad3ab4c7` with uncommitted changes, 2026-12-04, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, features: unsafe_optimizations, real input

![Measured parts of 2026 ranked from slowest to fastest, with confidence intervals](slowest.svg)

| Day | Part 1 | Part 2 |
| :-- | --: | --: |
| [Day 1](../../years/2026/src/day01.rs) | 4.15 µs (4.13–4.18) | 4.15 µs (4.12–4.19) |
| [Day 2](../../years/2026/src/day02.rs) | 21.1 ns (21.1–21.2) | 3.12 ns (3.11–3.13) |
| [Day 3](../../years/2026/src/day03.rs) | not measured | not measured |
| [Day 4](../../years/2026/src/day04.rs) | 31.4 µs (31.3–31.5) | 74.5 µs (73.4–75.9) |

Sum of the measured parts: 114 µs (6 of 8 benchmarked parts measured).

## Instructions per solve

Callgrind counts instructions on the first solve. It estimates cold cycles on that solve and warm cycles after one uncounted solve on the same input.

Measured in several runs:

- day01/part1, day01/part2: `3324871a01a1` with uncommitted changes, 2026-12-03, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input
- day02/part1: `3a91dc8c635a` with uncommitted changes, 2026-12-02, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input
- day02/part2: `b4f28f9b099e` with uncommitted changes, 2026-12-06, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input
- day04/part1, day04/part2: `d28fad3ab4c7` with uncommitted changes, 2026-12-04, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input

| Day | Part 1 | Part 2 | Part 1, cold est. cycles | Part 1, warm est. cycles | Part 2, cold est. cycles | Part 2, warm est. cycles |
| :-- | --: | --: | --: | --: | --: | --: |
| 1 | 67,016 | 66,987 | 80,591 | not measured | 80,479 | not measured |
| 2 | 985 | 109 | 1,545 | not measured | 543 | 135 |
| 3 | not measured | not measured | not measured | not measured | not measured | not measured |
| 4 | 1,021,458 | 909,135 | 1,252,244 | not measured | 1,073,784 | not measured |
