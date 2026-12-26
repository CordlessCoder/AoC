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
| [Day 3](../../years/2026/src/day03.rs) | not measured | not benchmarked |
| [Day 4](../../years/2026/src/day04.rs) | 31.4 µs (31.3–31.5) | 74.5 µs (73.4–75.9) |

Sum of the measured parts: 114 µs (6 of 7 benchmarked parts measured).

## Instructions per solve

Callgrind counts instructions on the first solve. It estimates cold cycles on that solve and warm cycles after one uncounted solve on the same input. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured at `6f639a7cf6cf`, 2026-12-07, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input.

| Day | Part 1 | Part 2 | Part 1, cold est. cycles | Part 1, warm est. cycles | Part 2, cold est. cycles | Part 2, warm est. cycles |
| :-- | --: | --: | --: | --: | --: | --: |
| 1 | 66,712 | 66,683 | 79,937 | 77,149 | 79,893 | 77,105 |
| 2 | 801 | 109 | 1,332 | 924 | 543 | 135 |
| 3 | 350,366 | not benchmarked | 423,497 | 419,353 | not benchmarked | not benchmarked |
| 4 | 1,025,315 | 889,729 | 1,259,943 | 1,259,178 | 1,047,823 | 1,025,579 |
