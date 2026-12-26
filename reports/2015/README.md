# Advent of Code 2015

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Nothing has been timed yet.

## Instructions per solve

Callgrind counts instructions on the first solve. It estimates cold cycles on that solve and warm cycles after one uncounted solve on the same input. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured at `6f639a7cf6cf`, 2026-12-07, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input.

| Day | Part 1 | Part 2 | Part 1, cold est. cycles | Part 1, warm est. cycles | Part 2, cold est. cycles | Part 2, warm est. cycles |
| :-- | --: | --: | --: | --: | --: | --: |
| 1 | 6,849 | 25,173 | 8,043 | 7,737 | 27,079 | 26,977 |
| 2 | 740,658 | 742,658 | 960,703 | 959,785 | 962,737 | 961,785 |
| 7 | 746,783 | 1,027,497 | 1,028,323 | 996,844 | 1,423,839 | 1,384,145 |
| 14 | 13,558 | not benchmarked | 20,215 | 18,103 | not benchmarked | not benchmarked |
