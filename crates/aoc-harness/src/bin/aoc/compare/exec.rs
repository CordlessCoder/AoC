//! Building and launching implementations.

use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use aoc_harness::adapter::{self, Settings};
use aoc_harness::snapshot::Mode;
use tracing::{info_span, warn};
use tracing_indicatif::span_ext::IndicatifSpanExt;
use wait_timeout::ChildExt;

use super::manifest::{Command, Impl, Protocol};

pub struct ProcessSettings {
    pub warmup_runs: u32,
    pub runs: u32,
    pub timeout: Duration,
}

pub enum Outcome {
    /// A required tool is missing, or the mode does not apply.
    Unavailable(String),
    /// The published reason; the details went to the log.
    Failed(String),
    Ran {
        answer: String,
        /// Per-solve nanoseconds of each sample (solver mode) or each launch (process mode).
        samples_ns: Vec<f64>,
        solves: u64,
    },
}

/// Builds already attempted in this run, keyed by what they run, so shared builds run once.
pub type Builds = HashMap<(PathBuf, Command, BTreeMap<String, String>), Result<(), Failure>>;

/// Why an implementation failed. `reason` is published in snapshots; `detail` can quote the
/// program's output, which may hold an answer, so it only goes to the log.
#[derive(Debug, Clone)]
pub struct Failure {
    pub reason: &'static str,
    pub detail: String,
}

fn fail(reason: &'static str, detail: impl Into<String>) -> Failure {
    Failure {
        reason,
        detail: detail.into(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn measure(
    imp: &Impl,
    mode: Mode,
    input_path: &Path,
    crc: u32,
    len: usize,
    settings: &Settings,
    process: &ProcessSettings,
    builds: &mut Builds,
) -> Outcome {
    if mode == Mode::Solver && imp.protocol == Protocol::Legacy {
        return Outcome::Unavailable("no batch adapter; process mode only".into());
    }
    let missing = imp.missing_tools();
    if !missing.is_empty() {
        return Outcome::Unavailable(format!("{} not installed", missing.join(", ")));
    }
    let span = info_span!("impl", id = %imp.id);
    span.pb_set_message(&imp.id);
    let _entered = span.enter();
    let result = build(imp, builds).and_then(|()| match mode {
        Mode::Solver => solver(imp, input_path, crc, len, settings, process.timeout),
        Mode::Process => whole_process(imp, input_path, crc, len, process),
    });
    result.unwrap_or_else(|failure| {
        warn!("{}: {}: {}", imp.id, failure.reason, failure.detail);
        Outcome::Failed(failure.reason.into())
    })
}

/// Builds if needed and launches once without timing, for a reference answer.
pub fn answer_once(
    imp: &Impl,
    input_path: &Path,
    process: &ProcessSettings,
    builds: &mut Builds,
) -> Result<String, Failure> {
    build(imp, builds)?;
    let launch = launch(imp, input_path, &[], process.timeout)?;
    check_exit(&launch)?;
    answer_from(imp, &launch.stdout)
}

fn build(imp: &Impl, builds: &mut Builds) -> Result<(), Failure> {
    let Some(command) = &imp.build else {
        return Ok(());
    };
    let key = (imp.dir.clone(), command.clone(), imp.env.clone());
    builds
        .entry(key)
        .or_insert_with(|| {
            let span = info_span!("build", id = %imp.id);
            span.pb_set_message(&format!("building {}", imp.id));
            let _entered = span.enter();
            let output = command
                .command()
                .current_dir(imp.dir())
                .envs(&imp.env)
                .stdin(Stdio::null())
                .output()
                .map_err(|error| fail("build failed", format!("could not start: {error}")))?;
            if output.status.success() {
                Ok(())
            } else {
                Err(fail(
                    "build failed",
                    format!("{}: {}", output.status, tail(&output.stderr)),
                ))
            }
        })
        .clone()
}

struct Launch {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    elapsed: Duration,
}

/// One launch with the input file as stdin. Timed from just before spawning until the exit
/// status and all output are in.
fn launch(
    imp: &Impl,
    input_path: &Path,
    envs: &[(&str, String)],
    timeout: Duration,
) -> Result<Launch, Failure> {
    let stdin = File::open(input_path)
        .map_err(|error| fail("could not read the input", error.to_string()))?;
    let mut command = imp.run.command();
    command
        .current_dir(imp.dir())
        .env_remove(adapter::ENV_BATCH)
        .envs(&imp.env)
        .envs(envs.iter().map(|(key, value)| (key, value)))
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let start = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|error| fail("could not start", error.to_string()))?;
    let mut stdout = child.stdout.take().expect("piped");
    let mut stderr = child.stderr.take().expect("piped");
    let out = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let err = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr.read_to_end(&mut buf);
        buf
    });
    let status = match child.wait_timeout(timeout) {
        Ok(Some(status)) => status,
        Ok(None) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(fail("timed out", format!("after {timeout:?}")));
        }
        Err(error) => return Err(fail("could not wait for the process", error.to_string())),
    };
    let stdout = out.join().expect("reader thread");
    let stderr = err.join().expect("reader thread");
    let elapsed = start.elapsed();
    Ok(Launch {
        status,
        stdout,
        stderr,
        elapsed,
    })
}

fn check_exit(launch: &Launch) -> Result<(), Failure> {
    if launch.status.success() {
        Ok(())
    } else {
        Err(fail(
            "exited unsuccessfully",
            format!("{}: {}", launch.status, tail(&launch.stderr)),
        ))
    }
}

fn answer_from(imp: &Impl, stdout: &[u8]) -> Result<String, Failure> {
    let text = String::from_utf8_lossy(stdout);
    match imp.protocol {
        Protocol::Batch => Ok(text.strip_suffix('\n').unwrap_or(&text).to_owned()),
        Protocol::Legacy => imp
            .answer_regex()
            .captures(&text)
            .and_then(|captures| captures.get(1))
            .map(|answer| answer.as_str().to_owned())
            .ok_or_else(|| fail("no answer in the output", tail(stdout))),
    }
}

fn solver(
    imp: &Impl,
    input_path: &Path,
    crc: u32,
    len: usize,
    settings: &Settings,
    timeout: Duration,
) -> Result<Outcome, Failure> {
    let launch = launch(imp, input_path, &settings.envs(), timeout)?;
    check_exit(&launch)?;
    let transcript = adapter::parse(&launch.stdout)
        .map_err(|error| fail("broke the batch protocol", format!("{error:#}")))?;
    if (transcript.input_len, transcript.input_crc) != (len, crc) {
        return Err(fail(
            "received different input bytes",
            format!(
                "{} bytes, CRC {:08x}; sent {len} bytes, CRC {crc:08x}",
                transcript.input_len, transcript.input_crc
            ),
        ));
    }
    Ok(Outcome::Ran {
        samples_ns: transcript.per_solve_ns(),
        solves: transcript.total_solves(),
        answer: transcript.answer,
    })
}

fn whole_process(
    imp: &Impl,
    input_path: &Path,
    crc: u32,
    len: usize,
    settings: &ProcessSettings,
) -> Result<Outcome, Failure> {
    // One short protocol exchange confirms an adapter reads the bytes sent. Legacy programs
    // cannot report what they read.
    if imp.protocol == Protocol::Batch {
        let check = Settings {
            warmup_ms: 0,
            sample_ms: 1,
            samples: 1,
        };
        solver(imp, input_path, crc, len, &check, settings.timeout)?;
    }
    let span = info_span!("launches", id = %imp.id);
    span.pb_set_length(u64::from(settings.warmup_runs + settings.runs));
    span.pb_set_message(&format!("launching {}", imp.id));
    let _entered = span.enter();

    let mut answer: Option<String> = None;
    let mut samples = Vec::with_capacity(settings.runs as usize);
    for run in 0..settings.warmup_runs + settings.runs {
        let launch = launch(imp, input_path, &[], settings.timeout)?;
        check_exit(&launch)?;
        let this = answer_from(imp, &launch.stdout)?;
        match &answer {
            None => answer = Some(this),
            Some(_) if answer.as_ref() != Some(&this) => {
                return Err(fail("answer changed between launches", ""));
            }
            Some(_) => {}
        }
        if run >= settings.warmup_runs {
            samples.push(launch.elapsed.as_nanos() as f64);
        }
        span.pb_inc(1);
    }
    Ok(Outcome::Ran {
        answer: answer.expect("at least one launch"),
        samples_ns: samples,
        solves: u64::from(settings.runs),
    })
}

/// The last few lines of a program's output, for a failure reason.
fn tail(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines[lines.len().saturating_sub(3)..].join(" | ")
}
