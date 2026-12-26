# Advent of Code 2024

[All years](../../README.md)

## Time per solve

Criterion's estimate of the time from the input string in memory to the answer, parsing included, with its 95% confidence interval in parentheses. "Not benchmarked" means the part is not registered for benchmarking, usually because it is unsolved.

Nothing has been timed yet.

## Instructions per solve

Callgrind counts instructions on the first solve. It estimates cold cycles on that solve and warm cycles after one uncounted solve on the same input. Estimated cycles come from Callgrind's cache model, not from the CPU.

Measured at `6f639a7cf6cf`, 2026-12-07, AMD RYZEN AI MAX+ 395 w/ Radeon 8060S, rustc 1.100.1 (20ddd0171 2026-11-25), bench profile (release, lto, debug info), target-cpu x86-64-v3, x86_64-unknown-linux-musl (static), features: unsafe_optimizations, real input.

| Day | Part 1 | Part 2 | Part 1, cold est. cycles | Part 1, warm est. cycles | Part 2, cold est. cycles | Part 2, warm est. cycles |
| :-- | --: | --: | --: | --: | --: | --: |
| 1 | 989,643 | 1,083,924 | 1,296,071 | 1,284,683 | 1,378,149 | 1,363,837 |
| 2 | 1,659,166 | 1,724,962 | 2,070,982 | 2,070,002 | 2,154,127 | 2,152,879 |
| 3 | 468,352 | 389,732 | 596,128 | 594,964 | 499,712 | 498,174 |
| 4 | 3,026,161 | 364,561 | 3,496,626 | 3,495,266 | 401,866 | 401,560 |
| 5 | 13,688,586 | 16,875,049 | 14,807,050 | 14,752,705 | 19,047,701 | 18,795,705 |
| 6 | 1,629,283 | not benchmarked | 2,303,528 | 2,286,045 | not benchmarked | not benchmarked |
| 7 | 12,452,441 | 506,827,293 | 16,915,871 | 16,913,758 | 655,469,977 | 655,467,694 |
| 8 | 320,279 | 368,239 | 427,057 | 412,904 | 478,649 | 464,313 |
| 9 | 2,579,682 | 1,202,465,371 | 2,721,063 | 2,720,315 | 1,693,698,713 | 1,693,260,425 |
| 10 | 1,251,430 | 766,494 | 1,767,308 | 1,764,520 | 1,125,857 | 1,124,871 |

## Other cases

Alternative implementations and partial work, measured the same way.

| Day | Case | Measures | Time | Instructions | Cold est. cycles | Warm est. cycles |
| --: | :-- | :-- | --: | --: | --: | --: |
| 5 | `part1_striped_monkey` | part 1 | not measured | 18,153,298 | 21,589,809 | 21,562,670 |
| 5 | `part2_striped_monkey` | part 2 | not measured | 73,990,543 | 85,538,255 | 85,508,578 |
