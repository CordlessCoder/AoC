# Benchmarking

There are three kinds of measurement here. Wall-clock time and instruction counts cover each year's Rust solutions. Comparisons put one puzzle's implementations in several languages side by side. All three use the same puzzle input, from `data/inputs/<year>/<day>.txt`.

## What a part's measurement covers

A benchmarked part runs from the input string in memory to the answer. Parsing is included, since it is part of solving. Reading the file, formatting the answer, printing and submitting are not.

Each year's `src/lib.rs` lists the cases to benchmark. A case is usually a whole part, `part1(1) = part_one`. It can also be another implementation of a part, `part1_onepass(1) = part_one_onepass`, or partial work: `parse(parse) = parse_input` times parsing alone, and `shared` marks work both parts use. Reports label every case with its scope.

## Builds

Every measurement builds with the `bench` profile, which is release with LTO plus debug information. Every build in the workspace targets x86-64-v3 (see `.cargo/config.toml`). A user-level `target-cpu=native` would otherwise apply, and on a CPU with AVX-512 that produces code valgrind cannot run. One instruction-set level also means wall-clock times and instruction counts describe the same machine code.

Some 2025 solutions have an `unsafe_optimizations` feature. `cargo time` and `cargo instructions` enable it, and `cargo time_safe` and `cargo instructions_safe` leave it off. Every snapshot entry records which feature set produced it. Gungraun keeps a baseline for each feature set and cache condition, with names such as `part1.unsafe_optimizations_cold` and `part1.default_features_warm`. When you switch feature sets in Criterion, give each its own baseline:

```sh
cargo bench -p aoc-2025 --bench walltime -F unsafe_optimizations -- --save-baseline unsafe
cargo bench -p aoc-2025 --bench walltime -- --save-baseline safe
```

## Wall-clock time

`cargo time` runs Criterion over a year's benchmarked cases and prints each estimate with its 95% confidence interval. With a day, it times that day. With `--all`, it times everything. With neither, it times the cases that have no stored result yet. `--store` writes the results to `reports/data/<year>.json` and regenerates the reports.

Each year also has a `walltime` bench target that runs the same cases through the same code, with Criterion's full command line:

```sh
cargo bench -p aoc-2025 --bench walltime -F unsafe_optimizations -- 2025/day02/part1
```

Both write to `target/criterion`, so either one serves as the baseline for the other.

## Instruction counts

`cargo instructions` runs each case twice under Callgrind. The cold run measures the first solve after loading the input. The warm run solves once before clearing the counters and measuring the same function again. Callgrind keeps the simulated cache state across the reset. Both cycle figures come from that cache model. Freeing the input happens outside the counted region. The snapshot stores both runs' instruction counts and cycle estimates, and the report shows the first solve's instruction count. The two counts differ when the first solve leaves state behind, such as a lazily built table or the allocator's free lists.

Setup:

```sh
sudo pacman -S valgrind musl                            # Debian and Ubuntu: valgrind musl-tools
cargo install gungraun-runner --version 0.20.1          # must match gungraun in Cargo.toml
rustup target add x86_64-unknown-linux-musl
```

`musl` provides `musl-gcc`, which a C dependency of Criterion needs when building for the musl target.

The benchmark builds for the static musl target. Some distributions (CachyOS's x86-64-v4 and znver4 repositories) compile glibc's dynamic loader with AVX-512, and valgrind cannot run any dynamically linked program on them. A static musl binary never loads the system's glibc. Allocation goes through musl's allocator, so the counts of allocation-heavy parts include it.

To compare a change against a named baseline:

```sh
cargo instructions 2 --year 2025 -- --save-baseline=before
# change the code
cargo instructions 2 --year 2025 -- --baseline=before
```

Or with cargo directly, which is what `cargo instructions` runs:

```sh
cargo bench -p aoc-2025 --bench instructions -F unsafe_optimizations \
    --target x86_64-unknown-linux-musl -- '*::day02::*' --save-baseline=before
cargo bench -p aoc-2025 --bench instructions -F unsafe_optimizations \
    --target x86_64-unknown-linux-musl -- '*::day02::*' --baseline=before
```

Without a filter, every benchmarked case of the year runs. Results live in `target/gungraun/aoc-<year>/instructions/<day module>/`, so the same day in two years never shares results or baselines.

Gungraun clears the environment before each benchmark, except for `AOC_ROOT`, `AOC_DATA_DIR` and `AOC_INPUT`. `AOC_INPUT=example` benchmarks the examples instead of your inputs, which is how CI checks the plumbing.

## Comparisons

`comparisons/<year>/<day>.toml` lists the implementations of one puzzle. Each entry names its part, language, working directory, an optional build command and the run command. A command is an argv array, or `{ shell = "..." }` when it needs a shell. `cargo compare` builds each implementation once, before timing anything, and feeds it the input on stdin from the same file.

```sh
cargo compare 1 --year 2023 --part 1 --mode solver
cargo compare 1 --year 2023 --part 1 --mode process --impl c-clang --impl python-iterators
cargo compare 1 --year 2023 --input example     # check the plumbing on the public example
```

The two modes measure different things, and their results are reported separately.

- **Solver mode.** Each program times its own solve, from the input in memory to the answer. It warms up, picks a batch size that fills about 10 ms, and times 50 batches with a monotonic clock. Every iteration solves anew, behind the language's optimisation barrier (`black_box` in Rust, an empty `asm` with a memory clobber in C). The report gives the median per-solve time and the interquartile range of the batches.

- **Process mode.** The harness times whole launches of the built program: start-up, reading stdin, solving, printing and exit. It runs 3 untimed launches, then 30 timed ones, each with the same input file and the same pipes. Interpreter and JIT start-up count, and so does the first, unwarmed solve.

An implementation takes part in solver mode through an adapter that speaks the batch protocol described in `crates/aoc-harness/src/adapter.rs`. Rust adapters come free with the year binary (`aoc-2023 adapter 2023/day01/part1`). C and Python have small libraries in `comparisons/adapters/`; see `comparisons/2023/01/c/adapter.c` and `comparisons/2023/01/python/adapter_part1.py` for how thin an adapter can be. The protocol reports the input length and CRC-32 the program read, and the harness rejects any implementation that saw different bytes. In process mode it checks this with one short protocol exchange before timing; a legacy program cannot report what it read.

Programs without an adapter use `protocol = "legacy"`. They take part in process mode only, and `answer_regex` picks the answer out of their output. The default regex takes the first number followed by more output, which suits the programs from AoCopt that print their own timing after the answer.

Answers are checked before anything is ranked. On an example the expected answer comes from `data/examples/<year>/answers.toml`. On a real input it comes from `data/answers/<year>/<day>-<part>.txt` if you keep one (Git ignores it), and otherwise from the manifest's reference implementation in the same run. A wrong answer, a failed build or a crashed run is reported as failed. A missing compiler or runtime is reported as unavailable. Neither is ranked. Every run keeps its raw samples, with the input digest, toolchain versions, flags and settings, in `data/results/compare/`. `--store` adds the summary to `reports/data/<year>/day<day>.json` and regenerates the reports.

## Reports

`cargo reports` regenerates the root README's table, `reports/<year>/README.md`, each comparison's page and the charts, from the snapshots alone. A table and its chart therefore always show the same numbers. `cargo reports --check` fails if any generated file would change, without running a benchmark; CI runs it. Snapshots hold measurements and provenance only: no inputs and no answers.
