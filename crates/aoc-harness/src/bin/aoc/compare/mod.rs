//! `cargo compare`: one puzzle's implementations, across languages, on identical input bytes.
//!
//! Solver mode asks each batch adapter for warmed per-solve times; process mode times whole
//! launches of the prebuilt command. Answers are checked against the expected answer or the
//! reference implementation before anything is ranked.

mod exec;
mod manifest;

use std::fs;
use std::io::IsTerminal;
use std::process::ExitCode;

use anyhow::{Result, bail};
use aoc_harness::adapter::{self, Settings};
use aoc_harness::answers::{self, ExampleAnswers};
use aoc_harness::config::Config;
use aoc_harness::paths::{self, InputKind};
use aoc_harness::provenance::{self, Provenance};
use aoc_harness::runner::Ns;
use aoc_harness::snapshot::{
    self, ComparisonResult, ComparisonRun, ComparisonSnapshot, ImplResult, Mode, Status,
};
use aoc_harness::stats::Summary;
use aoc_harness::{Day, Part, Year};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tracing::{info, info_span, warn};
use tracing_indicatif::span_ext::IndicatifSpanExt;

use crate::YearArg;
use exec::{Outcome, ProcessSettings};
use manifest::{Impl, Manifest};

#[derive(clap::Args)]
pub struct Args {
    day: Day,
    #[command(flatten)]
    year: YearArg,
    /// Part to compare. Without it, every part the manifest lists.
    #[arg(long)]
    part: Option<Part>,
    #[arg(long, value_enum, default_value_t = Mode::Solver)]
    mode: Mode,
    /// Only these implementations. Repeat for several.
    #[arg(long = "impl")]
    impls: Vec<String>,
    #[arg(long, value_enum, default_value_t)]
    input: InputKind,
    /// Store the results in reports/data and regenerate the reports.
    #[arg(long)]
    store: bool,
    /// Solver mode: untimed warmup per implementation.
    #[arg(long, default_value_t = Settings::default().warmup_ms)]
    warmup_ms: u64,
    /// Solver mode: target duration of each timed batch.
    #[arg(long, default_value_t = Settings::default().sample_ms)]
    sample_ms: u64,
    /// Solver mode: timed batches per implementation.
    #[arg(long, default_value_t = Settings::default().samples)]
    samples: u32,
    /// Process mode: untimed launches before timing.
    #[arg(long, default_value_t = 3)]
    warmup_runs: u32,
    /// Process mode: timed launches.
    #[arg(long, default_value_t = 30)]
    runs: u32,
    /// Seconds a single launch may take.
    #[arg(long, default_value_t = 120)]
    timeout: u64,
    /// Exit with failure unless every selected implementation gave the expected answer. CI uses
    /// this to check the plumbing.
    #[arg(long)]
    strict: bool,
}

pub fn run(config: &Config, args: Args) -> Result<ExitCode> {
    init_logging();
    let year = config.year(args.year.year)?;
    config.check_day(year, args.day)?;
    let manifest = Manifest::load(year, args.day)?;
    for id in &args.impls {
        if !manifest.impls.iter().any(|imp| &imp.id == id) {
            bail!(
                "no implementation {id} in {}",
                paths::show(&manifest::path(year, args.day))
            );
        }
    }
    let parts = match args.part {
        Some(part) => vec![part],
        None => manifest.parts(),
    };

    let mut stored = Vec::new();
    for part in parts {
        let result = compare_part(&manifest, &args, year, part)?;
        if let Some(result) = result {
            stored.push(result);
        }
    }
    let all_ok = stored
        .iter()
        .flat_map(|result| &result.implementations)
        .all(|imp| imp.status == Status::Ok);
    let code = if args.strict && !all_ok {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    };

    if args.store && !stored.is_empty() {
        let path = snapshot::comparison_path(year, args.day);
        let mut snapshot: ComparisonSnapshot =
            snapshot::load(&path)?.unwrap_or(ComparisonSnapshot {
                schema: snapshot::SCHEMA,
                year: year.get(),
                day: args.day.get(),
                results: Vec::new(),
            });
        for result in stored {
            snapshot.insert(result);
        }
        snapshot::save(&path, &snapshot)?;
        info!("stored results in {}", paths::show(&path));
        if crate::report::generate(false)? != ExitCode::SUCCESS {
            return Ok(ExitCode::FAILURE);
        }
    }
    Ok(code)
}

fn init_logging() {
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    let indicatif = tracing_indicatif::IndicatifLayer::new();
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .without_time()
                .with_ansi(std::io::stderr().is_terminal())
                .with_writer(indicatif.get_stderr_writer()),
        )
        .with(indicatif)
        .try_init();
}

/// What one implementation produced in this run.
struct Measured {
    imp: Impl,
    toolchain: String,
    outcome: Outcome,
}

#[derive(Serialize)]
struct RawImpl<'a> {
    id: &'a str,
    language: &'a str,
    toolchain: &'a str,
    flags: Option<&'a str>,
    build: Option<String>,
    run: String,
    status: Status,
    reason: Option<&'a str>,
    /// Per-solve nanoseconds of each sample (solver) or of each launch (process).
    samples_ns: &'a [f64],
    solves: u64,
}

#[derive(Serialize)]
struct RawRun<'a> {
    year: u16,
    day: u8,
    part: u8,
    mode: Mode,
    #[serde(flatten)]
    run: &'a ComparisonRun,
    implementations: Vec<RawImpl<'a>>,
}

fn compare_part(
    manifest: &Manifest,
    args: &Args,
    year: Year,
    part: Part,
) -> Result<Option<ComparisonResult>> {
    let day = args.day;
    let selected: Vec<&Impl> = manifest
        .impls
        .iter()
        .filter(|imp| imp.part() == part)
        .filter(|imp| args.impls.is_empty() || args.impls.contains(&imp.id))
        .collect();
    if selected.is_empty() {
        return Ok(None);
    }

    let input_path = args.input.path(year, day, Some(part));
    let input = paths::read(year, day, Some(part), args.input)?;
    let digest = format!(
        "sha256:{}",
        Sha256::digest(input.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let crc = adapter::crc32(input.as_bytes());

    let settings = Settings {
        warmup_ms: args.warmup_ms,
        sample_ms: args.sample_ms,
        samples: args.samples,
    };
    let process = ProcessSettings {
        warmup_runs: args.warmup_runs,
        runs: args.runs.max(1),
        timeout: std::time::Duration::from_secs(args.timeout),
    };
    let run_info = ComparisonRun {
        provenance: Provenance::collect(),
        input: args.input.as_str().into(),
        input_digest: digest,
        settings: match args.mode {
            Mode::Solver => vec![
                ("warmup".into(), format!("{} ms", settings.warmup_ms)),
                ("batch target".into(), format!("{} ms", settings.sample_ms)),
                ("samples".into(), settings.samples.to_string()),
            ],
            Mode::Process => vec![
                ("warmup launches".into(), process.warmup_runs.to_string()),
                ("timed launches".into(), process.runs.to_string()),
            ],
        },
    };

    let label = format!("{year} day {day} part {part} ({} mode)", args.mode.as_str());
    let span = info_span!("compare", what = %label);
    span.pb_set_length(selected.len() as u64);
    span.pb_set_message(&label);
    let entered = span.enter();

    let mut builds = exec::Builds::new();
    let mut measured = Vec::new();
    for imp in selected {
        let toolchain = imp
            .toolchain
            .as_ref()
            .and_then(|argv| provenance::version_line(argv))
            .unwrap_or_else(|| imp.language.clone());
        let outcome = exec::measure(
            imp,
            args.mode,
            &input_path,
            crc,
            input.len(),
            &settings,
            &process,
            &mut builds,
        );
        measured.push(Measured {
            imp: imp.clone(),
            toolchain,
            outcome,
        });
        span.pb_inc(1);
    }
    drop(entered);
    drop(span);

    // The expected answer: the example's, a private answer file, or the reference's.
    let expected: Option<(String, String)> = match args.input {
        InputKind::Example => ExampleAnswers::load(year)?
            .get(day, part)
            .map(|answer| (answer.to_owned(), paths::show(&answers::path(year)))),
        InputKind::Real => {
            let file = paths::answer_path(year, day, part);
            if let Ok(answer) = fs::read_to_string(&file) {
                Some((answer.trim_end().to_owned(), paths::show(&file)))
            } else if let Some(id) = manifest.reference.get(&part.get()) {
                reference_answer(
                    manifest,
                    id,
                    part,
                    &measured,
                    &input_path,
                    &process,
                    &mut builds,
                )
                .map(|answer| (answer, format!("reference {id}")))
            } else {
                None
            }
        }
    };
    match &expected {
        Some((_, source)) => info!("checking answers against {source}"),
        None => warn!("no expected answer or working reference; results are unverified"),
    }

    let mut results = Vec::new();
    for Measured {
        imp,
        toolchain,
        outcome,
    } in &measured
    {
        let (status, reason, summary, solves, samples): (
            Status,
            Option<String>,
            Option<Summary>,
            u64,
            &[f64],
        ) = match outcome {
            Outcome::Unavailable(reason) => {
                (Status::Unavailable, Some(reason.clone()), None, 0, &[])
            }
            Outcome::Failed(reason) => (Status::Failed, Some(reason.clone()), None, 0, &[]),
            Outcome::Ran {
                answer,
                samples_ns,
                solves,
            } => {
                let (status, reason) = match &expected {
                    Some((want, _)) if answer == want => (Status::Ok, None),
                    Some(_) => {
                        info!("{}: answered {answer:?}", imp.id);
                        (Status::Failed, Some("wrong answer".to_owned()))
                    }
                    None => (Status::Unverified, Some("no expected answer".to_owned())),
                };
                (
                    status,
                    reason,
                    Summary::of(samples_ns),
                    *solves,
                    samples_ns.as_slice(),
                )
            }
        };
        results.push((imp, toolchain, status, reason, summary, solves, samples));
    }

    let reference = manifest.reference.get(&part.get()).cloned();
    let implementations: Vec<ImplResult> = results
        .iter()
        .map(
            |(imp, toolchain, status, reason, summary, solves, _)| ImplResult {
                id: imp.id.clone(),
                language: imp.language.clone(),
                toolchain: (*toolchain).clone(),
                flags: imp.flags.clone(),
                status: *status,
                reason: reason.clone(),
                time_ns: if *status == Status::Ok || *status == Status::Unverified {
                    *summary
                } else {
                    None
                },
                solves: (*solves > 0).then_some(*solves),
                note: imp.note.clone(),
            },
        )
        .collect();

    print_table(&label, args.mode, &implementations, reference.as_deref());

    let raw = RawRun {
        year: year.get(),
        day: day.get(),
        part: part.get(),
        mode: args.mode,
        run: &run_info,
        implementations: results
            .iter()
            .map(
                |(imp, toolchain, status, reason, _, solves, samples)| RawImpl {
                    id: &imp.id,
                    language: &imp.language,
                    toolchain,
                    flags: imp.flags.as_deref(),
                    build: imp.build.as_ref().map(manifest::Command::display),
                    run: imp.run.display(),
                    status: *status,
                    reason: reason.as_deref(),
                    samples_ns: samples,
                    solves: *solves,
                },
            )
            .collect(),
    };
    let raw_path = paths::data_dir()
        .join("results/compare")
        .join(year.to_string())
        .join(day.to_string())
        .join(format!(
            "part{part}-{}-{}.json",
            args.mode.as_str(),
            chrono::Utc::now().format("%Y%m%dT%H%M%SZ")
        ));
    snapshot::save(&raw_path, &raw)?;
    info!("raw samples in {}", paths::show(&raw_path));

    Ok(Some(ComparisonResult {
        part: part.get(),
        mode: args.mode,
        reference,
        run: run_info,
        implementations,
    }))
}

/// The reference's answer from this run, or from a one-shot launch when it was not selected.
fn reference_answer(
    manifest: &Manifest,
    id: &str,
    part: Part,
    measured: &[Measured],
    input_path: &std::path::Path,
    process: &ProcessSettings,
    builds: &mut exec::Builds,
) -> Option<String> {
    if let Some(found) = measured.iter().find(|m| m.imp.id == id) {
        return match &found.outcome {
            Outcome::Ran { answer, .. } => Some(answer.clone()),
            _ => None,
        };
    }
    let imp = manifest
        .impls
        .iter()
        .find(|imp| imp.id == id && imp.part() == part)?;
    exec::answer_once(imp, input_path, process, builds).ok()
}

fn print_table(label: &str, mode: Mode, results: &[ImplResult], reference: Option<&str>) {
    let mut ranked: Vec<&ImplResult> = results.iter().filter(|r| r.status == Status::Ok).collect();
    ranked.sort_by(|a, b| {
        let key = |r: &ImplResult| r.time_ns.map_or(f64::INFINITY, |s| s.median);
        key(a).total_cmp(&key(b))
    });
    let mut rest: Vec<&ImplResult> = results.iter().filter(|r| r.status != Status::Ok).collect();
    rest.sort_by_key(|r| (r.status, r.id.clone()));
    let reference_median = reference
        .and_then(|id| ranked.iter().find(|r| r.id == id))
        .and_then(|r| r.time_ns.map(|s| s.median));

    let unit = match mode {
        Mode::Solver => "per solve",
        Mode::Process => "per launch",
    };
    let mut out = String::new();
    out.push_str(&format!("\n{label}, median {unit} [interquartile range]\n"));
    for (rank, r) in ranked.iter().enumerate() {
        let summary = r.time_ns.expect("ok results have times");
        let speedup = reference_median
            .map(|base| {
                let ratio = crate::report::ratio(base / summary.median);
                format!("  {ratio} vs {}", reference.unwrap_or_default())
            })
            .unwrap_or_default();
        out.push_str(&format!(
            "{:>3}. {:<20} {:>10} [{} – {}]{speedup}\n",
            rank + 1,
            r.id,
            Ns(summary.median).to_string(),
            Ns(summary.q1),
            Ns(summary.q3),
        ));
    }
    for r in rest {
        let status = match r.status {
            Status::Unverified => "unverified",
            Status::Failed => "failed",
            Status::Unavailable => "unavailable",
            Status::Ok => unreachable!(),
        };
        let time = r
            .time_ns
            .map(|s| format!(" ({})", Ns(s.median)))
            .unwrap_or_default();
        out.push_str(&format!(
            "   - {:<20} {status}{time}: {}\n",
            r.id,
            r.reason.as_deref().unwrap_or("")
        ));
    }
    tracing_indicatif::suspend_tracing_indicatif(|| print!("{out}"));
}
