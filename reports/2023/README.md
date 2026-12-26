# Advent of Code 2023

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Nothing has been timed yet.

## Instructions per solve

Callgrind counts instructions on the first solve. It estimates cold cycles on that solve and warm cycles after one uncounted solve on the same input. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured at `6f639a7cf6cf`, 2026-12-07, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input.

| Day | Part 1 | Part 2 | Part 1, cold est. cycles | Part 1, warm est. cycles | Part 2, cold est. cycles | Part 2, warm est. cycles |
| :-- | --: | --: | --: | --: | --: | --: |
| 1 | 234,385 | not benchmarked | 271,653 | 271,483 | not benchmarked | not benchmarked |
| 2 | 308,930 | 308,360 | 404,024 | 402,562 | 403,655 | 402,227 |
| 4 | 2,406,528 | not benchmarked | 3,163,426 | 3,161,744 | not benchmarked | not benchmarked |

## Other cases

Alternative implementations and partial work, measured the same way.

| Day | Case | Measures | Time | Instructions | Cold est. cycles | Warm est. cycles |
| --: | :-- | :-- | --: | --: | --: | --: |
| 1 | `part1_onepass` | part 1 | not measured | 277,108 | 299,272 | 299,102 |
| 1 | `part1_manual_simd` | part 1 | not measured | 62,793 | 66,159 | 65,381 |
| 1 | `part1_regex` | part 1 | not measured | 5,305,615 | 7,566,157 | 5,958,068 |
| 1 | `part1_iterative` | part 1 | not measured | 1,163,856 | 1,560,740 | 1,531,703 |
