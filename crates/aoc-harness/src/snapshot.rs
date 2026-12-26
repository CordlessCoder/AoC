//! Versioned benchmark snapshots under `reports/data/`. Reports are generated from these files
//! alone, so published tables and charts always come from one set of numbers.
//!
//! Snapshots hold measurements and provenance only: no inputs, no answers.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::date::Year;
use crate::paths;
use crate::provenance::Provenance;
use crate::registry::{Scope, YearDef};
use crate::stats::Summary;

pub const SCHEMA: u32 = 1;

pub fn data_dir() -> PathBuf {
    paths::root().join("reports").join("data")
}

pub fn year_path(year: Year) -> PathBuf {
    data_dir().join(format!("{year}.json"))
}

pub fn comparison_path(year: Year, day: crate::Day) -> PathBuf {
    data_dir()
        .join(year.to_string())
        .join(format!("day{day}.json"))
}

pub fn load<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .with_context(|| format!("parsing {}", paths::show(path))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("reading {}", paths::show(path))),
    }
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    fs::write(path, text).with_context(|| format!("writing {}", paths::show(path)))
}

/// How one measurement was taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunInfo {
    #[serde(flatten)]
    pub provenance: Provenance,
    pub toolchain: String,
    /// Cargo profile and the flags that matter, e.g. `bench (release, lto, debug info)`.
    pub profile: String,
    pub features: String,
    /// `real` or `example`.
    pub input: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Walltime {
    /// Criterion's typical estimate: the slope for linear sampling, else the mean.
    pub estimate_ns: f64,
    pub lower_ns: f64,
    pub upper_ns: f64,
    pub confidence: f64,
    pub statistic: String,
    pub run: RunInfo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instructions {
    /// Callgrind instructions executed by the first solve.
    pub instructions: u64,
    /// Instructions executed by a repeat solve. State the first solve leaves behind, such as a
    /// lazily built table or the allocator's free lists, makes this differ from `instructions`.
    pub warm_instructions: u64,
    /// Cache-model cycles for the first solve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cold_estimated_cycles: Option<u64>,
    /// Cache-model cycles for the repeat solve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warm_estimated_cycles: Option<u64>,
    pub run: RunInfo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaseSnapshot {
    pub name: String,
    pub part: Option<u8>,
    pub scope: Scope,
    pub walltime: Option<Walltime>,
    pub instructions: Option<Instructions>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DaySnapshot {
    pub day: u8,
    pub module: String,
    pub source: String,
    pub cases: Vec<CaseSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YearSnapshot {
    pub schema: u32,
    pub year: u16,
    pub days: Vec<DaySnapshot>,
}

/// A year's registry in serialisable form, as printed by `aoc-YYYY registry`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistryInfo {
    pub year: u16,
    pub package: String,
    /// Feature set the year binary was built with.
    pub features: String,
    pub days: Vec<RegistryDay>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistryDay {
    pub day: u8,
    pub module: String,
    pub cases: Vec<RegistryCase>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistryCase {
    pub name: String,
    pub part: Option<u8>,
    pub scope: Scope,
}

impl From<&YearDef> for RegistryInfo {
    fn from(def: &YearDef) -> Self {
        Self {
            year: def.year,
            package: def.package.to_owned(),
            features: def.features.to_owned(),
            days: def
                .days
                .iter()
                .map(|day| RegistryDay {
                    day: day.day,
                    module: day.module.to_owned(),
                    cases: day
                        .cases
                        .iter()
                        .map(|case| RegistryCase {
                            name: case.name.to_owned(),
                            part: case.part,
                            scope: case.scope,
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

impl YearSnapshot {
    pub fn new(year: u16) -> Self {
        Self {
            schema: SCHEMA,
            year,
            days: Vec::new(),
        }
    }

    pub fn load_or_new(year: Year) -> Result<Self> {
        Ok(load(&year_path(year))?.unwrap_or_else(|| Self::new(year.get())))
    }

    /// Makes the day and case lists match the registry, keeping measurements of cases that are
    /// still registered and dropping the rest.
    pub fn sync(&mut self, registry: &RegistryInfo) {
        let old = std::mem::take(&mut self.days);
        self.days = registry
            .days
            .iter()
            .map(|day| {
                let previous = old.iter().find(|d| d.module == day.module);
                let cases = day
                    .cases
                    .iter()
                    .map(|case| {
                        let kept =
                            previous.and_then(|d| d.cases.iter().find(|c| c.name == case.name));
                        CaseSnapshot {
                            name: case.name.clone(),
                            part: case.part,
                            scope: case.scope,
                            walltime: kept.and_then(|c| c.walltime.clone()),
                            instructions: kept.and_then(|c| c.instructions.clone()),
                        }
                    })
                    .collect();
                DaySnapshot {
                    day: day.day,
                    module: day.module.clone(),
                    source: format!("years/{}/src/{}.rs", registry.year, day.module),
                    cases,
                }
            })
            .collect();
        self.days.sort_by_key(|day| day.day);
    }

    pub fn case_mut(&mut self, module: &str, name: &str) -> Option<&mut CaseSnapshot> {
        self.days
            .iter_mut()
            .find(|day| day.module == module)?
            .cases
            .iter_mut()
            .find(|case| case.name == name)
    }

    pub fn save(&self) -> Result<()> {
        save(
            &year_path(Year::new(self.year).expect("snapshot year")),
            self,
        )
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Warmed in-process batches: input in memory to answer.
    Solver,
    /// Whole process: launch, read stdin, solve, print, exit.
    Process,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Solver => "solver",
            Self::Process => "process",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Answer matched the expected answer; ranked.
    Ok,
    /// Ran, but there was no expected answer or reference to check it against; not ranked.
    Unverified,
    /// Build or run failed, or the answer was wrong; not ranked.
    Failed,
    /// A required tool is missing; not run.
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImplResult {
    pub id: String,
    pub language: String,
    /// Compiler or runtime with its version.
    pub toolchain: String,
    pub flags: Option<String>,
    pub status: Status,
    pub reason: Option<String>,
    /// Per-solve time statistics in nanoseconds.
    pub time_ns: Option<Summary>,
    /// Solves timed in total (solver mode) or process launches (process mode).
    pub solves: Option<u64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonRun {
    #[serde(flatten)]
    pub provenance: Provenance,
    pub input: String,
    pub input_digest: String,
    /// Warmup, batch and trial settings, as `key = value` strings.
    pub settings: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub part: u8,
    pub mode: Mode,
    pub reference: Option<String>,
    pub run: ComparisonRun,
    pub implementations: Vec<ImplResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonSnapshot {
    pub schema: u32,
    pub year: u16,
    pub day: u8,
    pub results: Vec<ComparisonResult>,
}

impl ComparisonSnapshot {
    /// Replaces the result for the same part and mode, keeping the others.
    pub fn insert(&mut self, mut result: ComparisonResult) {
        result.implementations.sort_by(|a, b| a.id.cmp(&b.id));
        self.results
            .retain(|r| (r.part, r.mode) != (result.part, result.mode));
        self.results.push(result);
        self.results.sort_by_key(|r| (r.part, r.mode));
    }
}
