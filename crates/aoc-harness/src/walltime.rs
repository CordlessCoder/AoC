//! Criterion wall-clock benchmarks over a year's registered cases.
//!
//! `cargo time` (through the year binary) and each year's `walltime` bench target both call
//! [`bench_case`], so both time the same input-to-answer function with the same harness. Both
//! write to `target/criterion/<year>_<module>/<case>/`, so a run of one is a baseline for the
//! other.

use std::cell::OnceCell;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use anyhow::{Context, Result};
use criterion::Criterion;
use serde::Deserialize;

use crate::paths::{self, InputError, InputKind};
use crate::registry::{Case, DayEntry, YearDef};

pub fn criterion_dir() -> PathBuf {
    paths::target_dir().join("criterion")
}

pub fn criterion() -> Criterion {
    Criterion::default().output_directory(&criterion_dir())
}

/// Criterion's typical estimate for one case, with its confidence interval.
#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    pub estimate_ns: f64,
    pub lower_ns: f64,
    pub upper_ns: f64,
    pub confidence: f64,
    pub statistic: &'static str,
}

/// Benchmarks one case and returns the estimate Criterion just wrote, or `None` if Criterion
/// skipped it because a filter excluded it. `load` runs only if the case is selected; a missing
/// input ends the process with the error, as a panic inside Criterion would hide it.
pub fn bench_case(
    criterion: &mut Criterion,
    def: &YearDef,
    day: &DayEntry,
    case: &Case,
    load: impl Fn() -> Result<String, InputError>,
) -> Result<Option<Estimate>> {
    let group_name = format!("{}/{}", def.year, day.module);
    let started = SystemTime::now();
    let input = OnceCell::new();
    let mut group = criterion.benchmark_group(&group_name);
    group.bench_function(case.name, |b| {
        let input = input.get_or_init(|| {
            load().unwrap_or_else(|error| {
                eprintln!("error: {error}");
                std::process::exit(1)
            })
        });
        b.iter_custom(|iterations| (case.batch)(input, iterations));
    });
    group.finish();
    read_estimate(&group_name, case.name, started)
}

#[derive(Deserialize)]
struct Estimates {
    mean: CriterionEstimate,
    slope: Option<CriterionEstimate>,
}

#[derive(Deserialize)]
struct CriterionEstimate {
    confidence_interval: ConfidenceInterval,
    point_estimate: f64,
}

#[derive(Deserialize)]
struct ConfidenceInterval {
    confidence_level: f64,
    lower_bound: f64,
    upper_bound: f64,
}

fn read_estimate(group: &str, name: &str, since: SystemTime) -> Result<Option<Estimate>> {
    let path = criterion_dir()
        .join(filename_safe(group))
        .join(filename_safe(name))
        .join("new")
        .join("estimates.json");
    let Ok(metadata) = fs::metadata(&path) else {
        return Ok(None);
    };
    if metadata.modified().is_ok_and(|modified| modified < since) {
        return Ok(None);
    }
    let text = fs::read_to_string(&path)?;
    let estimates: Estimates =
        serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    let (statistic, estimate) = match estimates.slope {
        Some(slope) => ("slope", slope),
        None => ("mean", estimates.mean),
    };
    Ok(Some(Estimate {
        estimate_ns: estimate.point_estimate,
        lower_ns: estimate.confidence_interval.lower_bound,
        upper_ns: estimate.confidence_interval.upper_bound,
        confidence: estimate.confidence_interval.confidence_level,
        statistic,
    }))
}

/// Criterion's directory-name sanitising.
fn filename_safe(name: &str) -> String {
    name.replace(['?', '"', '/', '\\', '*', '<', '>', ':', '|', '^'], "_")
}

/// `main` for a year's `walltime` bench target. Takes Criterion's usual arguments; a filter
/// selects cases by id, e.g. `cargo bench -p aoc-2025 --bench walltime -- 2025/day02/part1`.
pub fn bench_main(def: &YearDef) {
    let kind = InputKind::from_env().unwrap_or_else(|error| {
        eprintln!("error: {error}");
        std::process::exit(1)
    });
    let mut criterion = criterion().configure_from_args();
    for (day, case) in def.cases() {
        let load = || paths::read(def.year(), day.day(), case.part(), kind);
        if let Err(error) = bench_case(&mut criterion, def, day, case, load) {
            eprintln!("error: {error:#}");
            std::process::exit(1);
        }
    }
    criterion.final_summary();
}
