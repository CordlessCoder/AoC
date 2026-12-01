# Advent of Code 2023

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Nothing has been timed yet.

## Instructions per solve

Instructions Callgrind counted for one solve, same boundary as above. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured at `9cfa6aa6bfa4`, 2026-12-01, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input.

| Day | Part 1 | Part 2 | Part 1, est. cycles | Part 2, est. cycles |
| :-- | --: | --: | --: | --: |
| 1 | 234,685 | not benchmarked | 272,122 | not benchmarked |
| 2 | 309,230 | 308,860 | 404,475 | 404,536 |
| 4 | 2,406,831 | not benchmarked | 3,164,017 | not benchmarked |

## Other cases

Alternative implementations and partial work, measured the same way.

| Day | Case | Measures | Time | Instructions |
| --: | :-- | :-- | --: | --: |
| 1 | `part1_onepass` | part 1 | not measured | 277,408 |
| 1 | `part1_manual_simd` | part 1 | not measured | 62,394 |
| 1 | `part1_regex` | part 1 | not measured | 5,305,844 |
| 1 | `part1_iterative` | part 1 | not measured | 1,164,133 |
