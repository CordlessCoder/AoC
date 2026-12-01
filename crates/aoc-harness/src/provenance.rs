//! Where and how a set of measurements was taken.

use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// Commit the measured source came from.
    pub revision: String,
    /// The working tree had uncommitted changes, ignoring reports and Markdown.
    pub dirty: bool,
    /// UTC date of the run, `YYYY-MM-DD`.
    pub date: String,
    /// CPU model, or `AOC_MACHINE` when set.
    pub machine: String,
}

impl Provenance {
    pub fn collect() -> Self {
        let revision =
            git(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_else(|| "unknown".into());
        // Reports and snapshots are outputs, not measured source.
        let dirty = git(&[
            "status",
            "--porcelain",
            "--",
            ".",
            ":(exclude)reports",
            ":(exclude)*.md",
        ])
        .is_some_and(|status| !status.is_empty());
        Self {
            revision,
            dirty,
            date: chrono::Utc::now().format("%Y-%m-%d").to_string(),
            machine: machine(),
        }
    }
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(paths::root())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn machine() -> String {
    if let Ok(machine) = std::env::var("AOC_MACHINE") {
        return machine;
    }
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|info| {
            info.lines()
                .find_map(|line| line.strip_prefix("model name"))
                .and_then(|rest| rest.split_once(':'))
                .map(|(_, model)| model.trim().to_owned())
        })
        .unwrap_or_else(|| std::env::consts::ARCH.to_owned())
}

/// First line of `program --version` style output, or `None` when the program is missing.
pub fn version_line(argv: &[String]) -> Option<String> {
    let (program, args) = argv.split_first()?;
    let output = Command::new(program).args(args).output().ok()?;
    let text = if output.stdout.is_empty() {
        output.stderr
    } else {
        output.stdout
    };
    String::from_utf8_lossy(&text)
        .lines()
        .find(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_owned())
}

/// The Rust compiler cargo uses here.
pub fn rustc() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    version_line(&[rustc, "--version".into()]).unwrap_or_else(|| "rustc (unknown version)".into())
}

/// The x86-64 microarchitecture level this crate was compiled for. Every package in the
/// workspace shares the target flags, so this holds for the measured code too.
pub fn cpu_level() -> &'static str {
    if cfg!(not(target_arch = "x86_64")) {
        std::env::consts::ARCH
    } else if cfg!(target_feature = "avx512f") {
        "x86-64-v4"
    } else if cfg!(all(
        target_feature = "avx2",
        target_feature = "bmi2",
        target_feature = "fma"
    )) {
        "x86-64-v3"
    } else if cfg!(all(target_feature = "sse4.2", target_feature = "popcnt")) {
        "x86-64-v2"
    } else {
        "x86-64"
    }
}
