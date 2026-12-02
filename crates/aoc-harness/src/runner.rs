//! The year binary: `aoc-YYYY solve|all|time|adapter|registry`. Usually driven by `cargo solve`,
//! `cargo all` and `cargo time`, which pick the year and build only its package.

use std::fmt::Display;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

use crate::answers::ExampleAnswers;
use crate::date::{Day, Part};
use crate::paths::{self, InputKind};
use crate::provenance::{self, Provenance};
use crate::registry::{DayEntry, YearDef};
use crate::snapshot::{RegistryInfo, RunInfo, Walltime, YearSnapshot};
use crate::{aoc_cli, walltime};

pub const ANSI_ITALIC: &str = "\x1b[3m";
pub const ANSI_BOLD: &str = "\x1b[1m";
pub const ANSI_RESET: &str = "\x1b[0m";

/// Profile and flags of measurement builds, as recorded in snapshots.
pub fn bench_profile() -> String {
    format!(
        "bench profile (release, lto, debug info), target-cpu {}",
        provenance::cpu_level()
    )
}

#[derive(Parser)]
#[command(about = "Runs one year's Advent of Code solutions")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Solve both parts of one day.
    Solve {
        day: Day,
        /// Submit this part's answer with aoc-cli.
        #[arg(long)]
        submit: Option<Part>,
        #[arg(long, value_enum, default_value_t)]
        input: InputKind,
    },
    /// Solve every registered day.
    All {
        #[arg(long, value_enum, default_value_t)]
        input: InputKind,
    },
    /// Time registered cases with Criterion.
    Time {
        /// Only these days. Without days or `--all`, times cases with no stored result.
        #[arg(long = "day")]
        days: Vec<Day>,
        #[arg(long)]
        all: bool,
        /// Write the results to the year's snapshot in reports/data.
        #[arg(long)]
        store: bool,
        #[arg(long, value_enum, default_value_t)]
        input: InputKind,
    },
    /// Solver adapter for `cargo compare`: reads stdin, speaks the batch protocol.
    Adapter {
        /// Case id, e.g. 2023/day01/part1.
        case: String,
    },
    /// Print the registry as JSON.
    Registry,
}

/// `main` of every year binary.
pub fn main(def: &YearDef) -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Solve { day, submit, input } => solve(def, day, submit, input),
        Command::All { input } => all(def, input),
        Command::Time {
            days,
            all,
            store,
            input,
        } => time(def, &days, all, store, input),
        Command::Adapter { case } => crate::adapter::run(def, &case),
        Command::Registry => registry(def),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn find_day(def: &YearDef, day: Day) -> Result<&DayEntry> {
    def.day(day).with_context(|| {
        format!(
            "{} day {day} is not in the registry in years/{}/src/lib.rs; \
             scaffold it with `cargo scaffold {day} --year {}`",
            def.year, def.year, def.year
        )
    })
}

fn solve(def: &YearDef, day: Day, submit: Option<Part>, kind: InputKind) -> Result<()> {
    let entry = find_day(def, day)?;
    let checker = ExampleCheck::new(def, kind)?;
    for part in [Part::ONE, Part::TWO] {
        let input = paths::read(def.year(), day, Some(part), kind)?;
        let (outcome, took) = run_part(entry, part, &input);
        print_result(
            &format!("Part {part}"),
            &outcome,
            took,
            &checker.verdict(day, part, &outcome),
        );
        checker.inline(entry, part, &outcome);
        if submit == Some(part) {
            let Outcome::Answer(answer) = outcome else {
                bail!("part {part} has no answer to submit");
            };
            aoc_cli::check()?;
            println!("Submitting result via aoc-cli...");
            aoc_cli::submit(def.year(), day, part, &answer)?;
        }
    }
    checker.finish()
}

/// Checks answers on examples against `data/examples/<year>/answers.toml`, including the inline
/// examples there. A wrong answer fails the command; an unsolved part does not.
struct ExampleCheck {
    answers: Option<ExampleAnswers>,
    wrong: std::cell::Cell<usize>,
}

impl ExampleCheck {
    fn new(def: &YearDef, kind: InputKind) -> Result<Self> {
        let answers = match kind {
            InputKind::Example => Some(ExampleAnswers::load(def.year())?),
            InputKind::Real => None,
        };
        Ok(Self {
            answers,
            wrong: std::cell::Cell::new(0),
        })
    }

    /// Text to print after the part's result on its example file.
    fn verdict(&self, day: Day, part: Part, outcome: &Outcome) -> String {
        let Some(answers) = &self.answers else {
            return String::new();
        };
        match (answers.get(day, part), outcome) {
            (Some(want), outcome) => self.judge(want, outcome, false),
            (None, Outcome::Answer(_)) => " (no recorded answer)".into(),
            (None, _) => String::new(),
        }
    }

    /// Text comparing an outcome with the recorded answer. Returning no answer or panicking
    /// counts as wrong only when `missing_is_wrong`.
    fn judge(&self, want: &str, outcome: &Outcome, missing_is_wrong: bool) -> String {
        match outcome {
            Outcome::Answer(got) if got == want => " ✓".into(),
            Outcome::Answer(_) => {
                self.wrong.set(self.wrong.get() + 1);
                format!(" ✗ expected {want}")
            }
            Outcome::Unsolved | Outcome::Panicked if missing_is_wrong => {
                self.wrong.set(self.wrong.get() + 1);
                format!(" (expected {want})")
            }
            Outcome::Unsolved | Outcome::Panicked => String::new(),
        }
    }

    /// Runs the part on the day's inline examples, one indented line each, once it has answered
    /// its example file. From then on no answer, or a panic, is a wrong answer.
    fn inline(&self, entry: &DayEntry, part: Part, outcome: &Outcome) {
        let Some(answers) = &self.answers else {
            return;
        };
        let Outcome::Answer(_) = outcome else {
            return;
        };
        for example in answers.inline(entry.day(), part) {
            let (outcome, took) = run_part(entry, part, example.input);
            let verdict = self.judge(example.answer, &outcome, true);
            print_result(&format!("  {}", example.label()), &outcome, took, &verdict);
        }
    }

    fn finish(&self) -> Result<()> {
        match self.wrong.get() {
            0 => Ok(()),
            1 => bail!("1 example gave a wrong answer"),
            n => bail!("{n} examples gave wrong answers"),
        }
    }
}

/// Outcome of solving one part once.
enum Outcome {
    Answer(String),
    /// The part returned `None`: not solved yet.
    Unsolved,
    /// The part panicked, e.g. on `todo!()`. Caught so a year-wide run carries on.
    Panicked,
}

fn run_part(entry: &DayEntry, part: Part, input: &str) -> (Outcome, Duration) {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();
    let solve = entry.solve(part);
    let start = Instant::now();
    let result = std::panic::catch_unwind(|| solve(input));
    let took = start.elapsed();
    let outcome = match result {
        Ok(Some(answer)) => Outcome::Answer(answer),
        Ok(None) => Outcome::Unsolved,
        Err(_) => Outcome::Panicked,
    };
    (outcome, took)
}

fn print_result(label: &str, outcome: &Outcome, took: Duration, verdict: &str) {
    match outcome {
        Outcome::Answer(result) if result.contains('\n') => {
            println!("{label}: ▼ ({took:.1?}){verdict}");
            println!("{result}");
        }
        Outcome::Answer(result) => {
            println!("{label}: {ANSI_BOLD}{result}{ANSI_RESET} ({took:.1?}){verdict}");
        }
        Outcome::Unsolved => println!("{label}: ✖{verdict}"),
        Outcome::Panicked => println!("{label}: ✖ panicked{verdict}"),
    }
}

fn all(def: &YearDef, kind: InputKind) -> Result<()> {
    let checker = ExampleCheck::new(def, kind)?;
    let mut total = Duration::ZERO;
    for (index, entry) in def.days.iter().enumerate() {
        if index > 0 {
            println!();
        }
        println!("{ANSI_BOLD}Day {}{ANSI_RESET}", entry.day());
        println!("------");
        for part in [Part::ONE, Part::TWO] {
            match paths::read(def.year(), entry.day(), Some(part), kind) {
                Ok(input) => {
                    let (outcome, took) = run_part(entry, part, &input);
                    if let Outcome::Answer(_) = outcome {
                        total += took;
                    }
                    print_result(
                        &format!("Part {part}"),
                        &outcome,
                        took,
                        &checker.verdict(entry.day(), part, &outcome),
                    );
                    checker.inline(entry, part, &outcome);
                }
                Err(error) => println!("Part {part}: no input ({})", paths::show(&error.path)),
            }
        }
    }
    let millis = total.as_secs_f64() * 1e3;
    println!(
        "\n{ANSI_BOLD}Total (one run of each answered part):{ANSI_RESET} \
         {ANSI_ITALIC}{millis:.2}ms{ANSI_RESET}"
    );
    checker.finish()
}

fn time(def: &YearDef, days: &[Day], all: bool, store: bool, kind: InputKind) -> Result<()> {
    let registry = RegistryInfo::from(def);
    let mut snapshot = YearSnapshot::load_or_new(def.year())?;
    snapshot.sync(&registry);

    let selected: Vec<_> = def
        .cases()
        .filter(|(day, case)| {
            if !days.is_empty() {
                return days.contains(&day.day());
            }
            all || snapshot
                .case_mut(day.module, case.name)
                .is_none_or(|stored| stored.walltime.is_none())
        })
        .collect();
    for &day in days {
        let entry = find_day(def, day)?;
        if entry.cases.is_empty() {
            bail!(
                "{} day {day} has no parts registered for benchmarking. List them in the \
                 registry in years/{}/src/lib.rs, e.g. `{} => {} [part1(1) = part_one],`",
                def.year,
                def.year,
                day.get(),
                entry.module
            );
        }
    }
    if selected.is_empty() {
        println!(
            "Every registered case already has a stored time. \
             Pass a day or --all to time again."
        );
        return Ok(());
    }

    let run = RunInfo {
        provenance: Provenance::collect(),
        toolchain: provenance::rustc(),
        profile: bench_profile(),
        features: def.features.into(),
        input: kind.as_str().into(),
    };
    let mut criterion = walltime::criterion();
    let mut results = Vec::new();
    for (day, case) in selected {
        let id = def.case_id(day, case);
        let input = match paths::read(def.year(), day.day(), case.part(), kind) {
            Ok(input) => input,
            Err(error) => {
                println!("{id}: skipped, {error}");
                continue;
            }
        };
        if let Some(answer) = case.answer {
            match std::panic::catch_unwind(|| answer(&input)) {
                Ok(Some(_)) => {}
                Ok(None) => {
                    println!("{id}: skipped, returns no answer yet");
                    continue;
                }
                Err(_) => {
                    println!("{id}: skipped, panicked");
                    continue;
                }
            }
        }
        let estimate = walltime::bench_case(&mut criterion, def, day, case, || Ok(input.clone()))?;
        if let Some(estimate) = estimate {
            results.push((day, case, estimate));
        }
    }

    println!();
    for (day, case, estimate) in &results {
        println!(
            "{}: {} [{} {}]",
            def.case_id(day, case),
            Ns(estimate.estimate_ns),
            Ns(estimate.lower_ns),
            Ns(estimate.upper_ns),
        );
    }

    if store {
        for (day, case, estimate) in results {
            let stored = snapshot
                .case_mut(day.module, case.name)
                .expect("synced with registry");
            stored.walltime = Some(Walltime {
                estimate_ns: estimate.estimate_ns,
                lower_ns: estimate.lower_ns,
                upper_ns: estimate.upper_ns,
                confidence: estimate.confidence,
                statistic: estimate.statistic.into(),
                run: run.clone(),
            });
        }
        snapshot.save()?;
        println!(
            "\nStored timings in {}.",
            paths::show(&crate::snapshot::year_path(def.year()))
        );
    }
    Ok(())
}

fn registry(def: &YearDef) -> Result<()> {
    println!("{}", serde_json::to_string(&RegistryInfo::from(def))?);
    Ok(())
}

/// Nanoseconds in the largest unit that keeps the integer part non-zero, three significant
/// digits.
pub struct Ns(pub f64);

impl Display for Ns {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (value, unit) = match self.0 {
            ns if ns >= 1e9 => (ns / 1e9, "s"),
            ns if ns >= 1e6 => (ns / 1e6, "ms"),
            ns if ns >= 1e3 => (ns / 1e3, "µs"),
            ns => (ns, "ns"),
        };
        let decimals = if value >= 100.0 {
            0
        } else if value >= 10.0 {
            1
        } else {
            2
        };
        write!(f, "{value:.decimals$} {unit}")
    }
}
