//! `cargo instructions`: Gungraun instruction counts for a year, optionally stored in its
//! snapshot.
//!
//! The benchmark is built for the static musl target. Valgrind cannot execute AVX-512, and some
//! distributions (CachyOS's znver4 and x86-64-v4 repositories) build glibc's dynamic loader with
//! it, so no dynamically linked program runs under valgrind there. A static musl binary never
//! loads the system's glibc. Its allocator is musl's, which counts toward allocation-heavy parts.

use std::fs;
use std::process::ExitCode;
use std::time::SystemTime;

use anyhow::{Context, Result, bail};
use aoc_harness::config::Config;
use aoc_harness::paths::{self, InputKind};
use aoc_harness::provenance::{self, Provenance};
use aoc_harness::snapshot::{Instructions, RegistryInfo, RunInfo, YearSnapshot};
use aoc_harness::{Day, Year};
use serde::Deserialize;

use crate::dispatch::{self, Build, Profile};
use crate::{FeatureArgs, YearArg};

pub const TARGET: &str = "x86_64-unknown-linux-musl";

#[derive(clap::Args)]
pub struct Args {
    /// Only this day.
    day: Option<Day>,
    #[command(flatten)]
    year: YearArg,
    #[command(flatten)]
    features: FeatureArgs,
    /// Store the counts in reports/data and regenerate the reports.
    #[arg(long)]
    store: bool,
    #[arg(long, value_enum, default_value_t)]
    input: InputKind,
    /// Arguments for Gungraun, after `--`, e.g. `-- --save-baseline=before`.
    #[arg(last = true)]
    gungraun: Vec<String>,
}

pub fn run(config: &Config, args: Args) -> Result<ExitCode> {
    let year = config.year(args.year.year)?;
    if let Some(day) = args.day {
        config.check_day(year, day)?;
    }
    let build = Build {
        profile: Profile::Bench,
        features: args.features.all(),
        quiet: true,
    };

    let mut command = build.cargo("bench", year)?;
    command
        .args(["--bench", "instructions", "--target", TARGET])
        .env("AOC_INPUT", args.input.as_str())
        .arg("--");
    if let Some(day) = args.day {
        command.arg(format!("*::{}::*", day.module()));
    }
    if args.store {
        command.arg("--save-summary=json");
    }
    command.args(&args.gungraun);

    let started = SystemTime::now();
    let run = RunInfo {
        provenance: Provenance::collect(),
        toolchain: provenance::rustc(),
        profile: format!(
            "{}, {TARGET} (static)",
            aoc_harness::runner::bench_profile()
        ),
        features: String::new(),
        input: args.input.as_str().into(),
    };
    if !command.status().context("running cargo bench")?.success() {
        return Ok(ExitCode::FAILURE);
    }
    if !args.store {
        return Ok(ExitCode::SUCCESS);
    }

    let registry: RegistryInfo =
        serde_json::from_str(&dispatch::capture_year(year, &build, &["registry"])?)?;
    let stored = store(year, &registry, started, run)?;
    println!(
        "\nStored {stored} instruction counts in {}.",
        paths::show(&aoc_harness::snapshot::year_path(year))
    );
    crate::report::generate(false)
}

/// Reads the summaries Gungraun wrote since `since` into the year's snapshot.
fn store(year: Year, registry: &RegistryInfo, since: SystemTime, run: RunInfo) -> Result<usize> {
    let mut snapshot = YearSnapshot::load_or_new(year)?;
    snapshot.sync(registry);
    let id = gungraun_id(&registry.features);
    let run = RunInfo {
        features: registry.features.clone(),
        ..run
    };
    let root = paths::target_dir()
        .join("gungraun")
        .join(&registry.package)
        .join("instructions");
    let mut stored = 0;
    for day in &registry.days {
        for case in &day.cases {
            let group = root.join(&day.module);
            let cold = read_counts(&group.join(format!("{}.{id}_cold", case.name)), since)?;
            let warm = read_counts(&group.join(format!("{}.{id}_warm", case.name)), since)?;
            if cold.is_none() && warm.is_none() {
                continue;
            }
            let (
                Some((instructions, cold_estimated_cycles)),
                Some((warm_instructions, warm_estimated_cycles)),
            ) = (cold, warm)
            else {
                bail!(
                    "select both cold and warm runs to store {}::{}",
                    day.module,
                    case.name
                );
            };
            let entry = snapshot.case_mut(&day.module, &case.name).expect("synced");
            entry.instructions = Some(Instructions {
                instructions,
                warm_instructions,
                cold_estimated_cycles,
                warm_estimated_cycles,
                run: run.clone(),
            });
            stored += 1;
        }
    }
    snapshot.save()?;
    Ok(stored)
}

fn read_counts(dir: &std::path::Path, since: SystemTime) -> Result<Option<(u64, Option<u64>)>> {
    let path = dir.join("summary.json");
    let modified = match fs::metadata(&path).and_then(|m| m.modified()) {
        Ok(modified) => modified,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("reading {}", paths::show(&path))),
    };
    if modified < since {
        return Ok(None);
    }
    let summary: Summary = serde_json::from_str(&fs::read_to_string(&path)?)
        .with_context(|| format!("parsing {}", paths::show(&path)))?;
    let counts = summary
        .callgrind_totals()
        .with_context(|| format!("no Callgrind totals in {}", paths::show(&path)))?;
    Ok(Some(counts))
}

/// Gungraun's bench id for a feature set; see `aoc_harness::bench`.
fn gungraun_id(features: &str) -> &'static str {
    if features == "unsafe_optimizations" {
        "unsafe_optimizations"
    } else {
        "default_features"
    }
}

/// The parts of Gungraun's `summary.json` (format version 7) that the snapshot keeps.
#[derive(Deserialize)]
struct Summary {
    profiles: Vec<ToolProfile>,
}

#[derive(Deserialize)]
struct ToolProfile {
    tool: String,
    data: ProfileData,
}

#[derive(Deserialize)]
struct ProfileData {
    total: Total,
}

#[derive(Deserialize)]
struct Total {
    metrics: Metrics,
}

#[derive(Deserialize)]
struct Metrics {
    #[serde(rename = "Ir")]
    instructions: Option<Metric>,
    #[serde(rename = "EstimatedCycles")]
    estimated_cycles: Option<Metric>,
}

#[derive(Deserialize)]
struct Metric {
    values: Values,
}

#[derive(Deserialize)]
struct Values {
    new: u64,
}

impl Summary {
    fn callgrind_totals(&self) -> Option<(u64, Option<u64>)> {
        let metrics = &self
            .profiles
            .iter()
            .find(|p| p.tool == "Callgrind")?
            .data
            .total
            .metrics;
        let instructions = metrics.instructions.as_ref()?.values.new;
        Some((
            instructions,
            metrics.estimated_cycles.as_ref().map(|m| m.values.new),
        ))
    }
}
