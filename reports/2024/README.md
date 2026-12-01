# Advent of Code 2024

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Nothing has been timed yet.

## Instructions per solve

Instructions Callgrind counted for one solve, same boundary as above. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured at `9cfa6aa6bfa4`, 2026-12-01, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input.

| Day | Part 1 | Part 2 | Part 1, est. cycles | Part 2, est. cycles |
| :-- | --: | --: | --: | --: |
| 1 | 989,945 | 1,083,093 | 1,296,553 | 1,378,441 |
| 2 | 1,680,186 | 1,703,864 | 2,100,654 | 2,124,759 |
| 3 | 470,885 | 386,265 | 600,384 | 497,488 |
| 4 | 3,026,459 | 364,858 | 3,497,031 | 402,304 |
| 5 | 13,808,231 | 16,631,232 | 15,059,515 | 18,782,169 |
| 6 | 1,629,585 | not benchmarked | 2,304,146 | not benchmarked |
| 7 | 12,454,442 | 506,828,445 | 16,919,798 | 655,472,138 |
| 8 | 320,595 | 368,653 | 427,501 | 478,814 |
| 9 | 2,685,700 | 1,202,551,201 | 2,931,732 | 1,693,784,666 |
| 10 | 1,251,807 | 767,384 | 1,767,766 | 1,126,893 |

## Other cases

Alternative implementations and partial work, measured the same way.

| Day | Case | Measures | Time | Instructions |
| --: | :-- | :-- | --: | --: |
| 5 | `part1_striped_monkey` | part 1 | not measured | 18,155,950 |
| 5 | `part2_striped_monkey` | part 2 | not measured | 73,993,282 |
