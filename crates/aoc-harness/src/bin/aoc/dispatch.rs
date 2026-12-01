//! Runs a year package's binary through cargo, so only that year and its dependencies build.

use std::process::{Command, ExitCode};

use anyhow::{Context, Result, bail};
use aoc_harness::{Year, paths};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Dev,
    Release,
    /// Release with debug info; used for every measurement.
    Bench,
    Dhat,
}

impl Profile {
    pub fn args(self) -> &'static [&'static str] {
        match self {
            Self::Dev => &[],
            Self::Release => &["--release"],
            Self::Bench => &["--profile", "bench"],
            Self::Dhat => &["--profile", "dhat"],
        }
    }
}

pub struct Build {
    pub profile: Profile,
    pub features: Vec<String>,
    pub quiet: bool,
}

impl Build {
    /// `cargo <subcommand> -p aoc-YYYY` with this build's profile and features.
    pub fn cargo(&self, subcommand: &str, year: Year) -> Result<Command> {
        let manifest = paths::year_dir(year).join("Cargo.toml");
        if !manifest.is_file() {
            bail!(
                "there is no package for {year} yet; \
                 `cargo scaffold 1 --year {year}` creates it"
            );
        }
        let mut command = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
        command.current_dir(paths::root()).arg(subcommand);
        if self.quiet {
            command.arg("--quiet");
        }
        command
            .args(["-p", &paths::package(year)])
            .args(self.profile.args());
        if !self.features.is_empty() {
            command.args(["--features", &self.features.join(",")]);
        }
        Ok(command)
    }
}

/// Runs `aoc-YYYY <args>` and passes its exit status on.
pub fn run_year(year: Year, build: &Build, args: &[String]) -> Result<ExitCode> {
    let mut command = build.cargo("run", year)?;
    command.arg("--").args(args);
    let status = command.status().context("running cargo")?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Runs `aoc-YYYY <args>` and returns its stdout.
pub fn capture_year(year: Year, build: &Build, args: &[&str]) -> Result<String> {
    let mut command = build.cargo("run", year)?;
    command.arg("--").args(args);
    let output = command.output().context("running cargo")?;
    if !output.status.success() {
        bail!(
            "`aoc-{year} {}` failed:\n{}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(String::from_utf8(output.stdout)?)
}
