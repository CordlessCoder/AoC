# Advent of Code 2022

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Nothing has been timed yet.

## Instructions per solve

Callgrind counts instructions on the first solve. It estimates cold cycles on that solve and warm cycles after one uncounted solve on the same input. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured at `bcb39792f333`, 2026-12-26, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input.

| Day | Part 1 | Part 2 | Part 1, cold est. cycles | Part 1, warm est. cycles | Part 2, cold est. cycles | Part 2, warm est. cycles |
| :-- | --: | --: | --: | --: | --: | --: |
| 1 | 403,821 | 430,036 | 466,594 | 463,827 | 503,614 | 497,505 |
| 2 | not benchmarked | 523,803 | not benchmarked | not benchmarked | 650,067 | 637,367 |
| 3 | 107,560 | 92,991 | 132,205 | 131,117 | 114,709 | 113,417 |
| 4 | 496,484 | 494,484 | 607,523 | 606,367 | 605,523 | 604,367 |
| 5 | 613,231 | 605,792 | 833,554 | 830,418 | 820,231 | 817,134 |
| 6 | 23,852 | 44,454 | 38,750 | 38,512 | 72,073 | 71,767 |
| 8 | 12,229,566 | not benchmarked | 14,316,945 | 14,295,193 | not benchmarked | not benchmarked |

## Other cases

Alternative implementations and partial work, measured the same way.

| Day | Case | Measures | Time | Instructions | Cold est. cycles | Warm est. cycles |
| --: | :-- | :-- | --: | --: | --: | --: |
| 6 | `part1_b3nny` | part 1 | not measured | 23,817 | 38,571 | 38,469 |
| 6 | `part1_kappa` | part 1 | not measured | 446,321 | 551,502 | 551,094 |
| 6 | `part1_allison` | part 1 | not measured | 20,961 | 30,303 | 30,201 |
| 6 | `part2_b3nny` | part 2 | not measured | 44,435 | 71,981 | 71,743 |
| 6 | `part2_kappa` | part 2 | not measured | 1,231,443 | 1,509,029 | 1,508,621 |
| 6 | `part2_allison` | part 2 | not measured | 99,119 | 146,986 | 146,374 |
| 8 | `parse` | parsing only | not measured | 221,196 | 288,850 | 268,668 |
