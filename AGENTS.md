# Agent guidance

This repository holds the user's own Advent of Code solutions. The puzzles are the point. Agent work must never spoil one: no hints, no reviews, no code, no answers, unless the user asks for that specific involvement.

## What agents do here

- **Maintain the harness.** `crates/aoc-harness` (CLI, registry and benchmark macros, runner, compare, reports, templates), `.cargo/config.toml`, `aoc.toml`, `.github/`, `docs/`, `comparisons/adapters/`, the comparison manifests' harness fields, and the generated `reports/`.
- **Diagnose integration problems.** When a command, benchmark, test or report fails, find whether the cause lies in the harness or in how a solution is wired into it, and say which.
- **Report integration style mistakes.** Name the file and line, say what the convention is, and leave the fix to the user unless they ask for it.

Integration is everything that connects a solution to the harness without being part of how it solves the puzzle:

- `pub mod dayNN;` lines and the `registry!` entries in a year's `src/lib.rs`
- the year package's `Cargo.toml`, `src/main.rs` and `benches/`
- where example files live and how they are named (`data/examples/<year>/<day>[-<part>].txt`), and the format of `answers.toml` beside them
- whether a day module exposes `part_one(&str)` and `part_two(&str)` returning `Option<T: Display>`
- which cases are registered for benchmarking, and whether a registered case is a stub
- a comparison manifest's `dir`, `build`, `run`, `protocol` and `answer_regex`
- private files (inputs, puzzle text, answers) that would end up in Git

A harness change that forces a mechanical edit across years (a renamed macro, a new registry field) may make that edit, provided it changes no solution logic.

## What agents do not do unless asked

Solution territory is the body of every day module and its helpers, its tests, the answers recorded in `data/examples/<year>/answers.toml`, solution dependencies, and every implementation under `comparisons/<year>/<day>/`. In solution territory, without an explicit request, agents do not:

- write, change, reformat or restructure solution code (wrapping a solution into a callable function counts)
- comment on a solution's correctness, approach, complexity, performance or style
- suggest improvements, alternative algorithms, crates or data structures
- describe or summarise a puzzle, or its input's structure, beyond what a diagnosis needs
- state, compute or look up an answer, or quote one from program output or `data/puzzles/`
- run a solution, comparison or reference implementation of a part the user has not solved
- fetch or read anyone else's solutions

When a failure comes from solution code (a panic, `todo!()`, a wrong answer on an example), report where it happens and what the harness was doing, for example "`part_two` panics when the walltime bench runs it on the example". Stop there. Do not explain why the solution fails or how to fix it.

Correctness and style checks (clippy, rustfmt, review skills) cover harness code. On solution code, report only the warnings that break the build or CI, by location, without proposing the fix.

## When the user asks for involvement

Any of the above is available on request. That includes, for example:

- a hint, a bug location, a review or a full solution for one part
- feedback on implementations written for a comparison, including how they differ across languages
- explaining a set of solutions, the problems they solve, and how the approaches relate

The request must state the scope: which years, days and parts, and what kind of involvement. If the scope is missing or ambiguous, ask before reading or touching solution code. Stay inside the stated scope and answer nothing beyond it. A request to review part 1 is not a request to look at part 2, and a request for a hint is not a request for code. Explaining or comparing solutions reveals their approach, so keep to the puzzles the request names.

Permission does not carry over. A scope granted for one day or one conversation covers only that day and that conversation.

## Boundary cases

- 2025 day 8 (commit `fd11389`) changed how a solution picks a parameter, to make it run on its example in benchmarks. Under this guidance that would have been a report, not a change.
- Measurements are harness work. Publishing the user's own timings and instruction counts is fine; publishing answers is not, and `reports/` never contains them.
- `cargo solve` prints answers. When running it to diagnose the harness, use the example input (`--input example`) or report only whether it ran, never the answer.
