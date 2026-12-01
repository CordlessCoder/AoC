//! `comparisons/YYYY/DD.toml`: the implementations of one puzzle.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use aoc_harness::{Day, Part, Year, paths};
use regex::Regex;
use serde::Deserialize;

/// AoCopt's default: the first number, followed by more output (its self-reported time).
pub const LEGACY_ANSWER_REGEX: &str = r"(?m)[^\d]*(\d+)[^\d]+\d+.*";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    #[serde(default)]
    pub expected: Expected,
    /// Implementation whose answer checks the others on a real input, by part.
    #[serde(default)]
    pub reference: BTreeMap<u8, String>,
    #[serde(rename = "impl")]
    pub impls: Vec<Impl>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    /// Answers for the public examples, by part.
    #[serde(default)]
    pub example: BTreeMap<u8, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    /// Speaks the batch protocol; takes part in solver and process mode.
    Batch,
    /// Prints its answer among other output; process mode only.
    Legacy,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(untagged)]
pub enum Command {
    Argv(Vec<String>),
    Shell { shell: String },
}

impl Command {
    /// The program to look up on PATH, when it is not a path itself.
    pub fn program(&self) -> Option<&str> {
        match self {
            Self::Argv(argv) => argv
                .first()
                .map(String::as_str)
                .filter(|p| !p.contains('/')),
            Self::Shell { .. } => None,
        }
    }

    pub fn command(&self) -> std::process::Command {
        match self {
            Self::Argv(argv) => {
                let mut command = std::process::Command::new(&argv[0]);
                command.args(&argv[1..]);
                command
            }
            Self::Shell { shell } => {
                let mut command = std::process::Command::new("sh");
                command.args(["-c", shell]);
                command
            }
        }
    }

    pub fn display(&self) -> String {
        match self {
            Self::Argv(argv) => argv.join(" "),
            Self::Shell { shell } => format!("sh -c {shell:?}"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Impl {
    /// Stable identity within the puzzle, e.g. `c-clang`.
    pub id: String,
    pub part: u8,
    pub language: String,
    /// Command printing the compiler or runtime version.
    pub toolchain: Option<Vec<String>>,
    /// Build flags worth reporting.
    pub flags: Option<String>,
    /// Working directory, relative to the repository root.
    pub dir: PathBuf,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Tools that must be on PATH, beyond the first word of `build` and `run`.
    #[serde(default)]
    pub requires: Vec<String>,
    pub build: Option<Command>,
    pub run: Command,
    pub protocol: Protocol,
    pub answer_regex: Option<String>,
    /// Shown beside the results, e.g. what a process-mode time includes.
    pub note: Option<String>,
}

impl Impl {
    pub fn part(&self) -> Part {
        Part::new(self.part).expect("checked on load")
    }

    pub fn answer_regex(&self) -> Regex {
        Regex::new(self.answer_regex.as_deref().unwrap_or(LEGACY_ANSWER_REGEX))
            .expect("checked on load")
    }

    pub fn dir(&self) -> PathBuf {
        paths::root().join(&self.dir)
    }

    /// Tools this implementation needs that are not on PATH.
    pub fn missing_tools(&self) -> Vec<String> {
        let programs = self
            .requires
            .iter()
            .map(String::as_str)
            .chain(self.build.as_ref().and_then(Command::program))
            .chain(self.run.program())
            .chain(
                self.toolchain
                    .as_ref()
                    .and_then(|argv| argv.first().map(String::as_str)),
            );
        let mut missing: Vec<String> = programs
            .filter(|program| !on_path(program))
            .map(str::to_owned)
            .collect();
        missing.dedup();
        missing
    }
}

fn on_path(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}

pub fn path(year: Year, day: Day) -> PathBuf {
    paths::root()
        .join("comparisons")
        .join(year.to_string())
        .join(format!("{day}.toml"))
}

impl Manifest {
    pub fn load(year: Year, day: Day) -> Result<Self> {
        let path = path(year, day);
        let text = fs::read_to_string(&path).with_context(|| {
            format!(
                "no comparison for {year} day {day}: {} does not exist",
                paths::show(&path)
            )
        })?;
        let manifest: Self =
            toml::from_str(&text).with_context(|| format!("parsing {}", paths::show(&path)))?;
        manifest
            .check()
            .with_context(|| format!("in {}", paths::show(&path)))?;
        Ok(manifest)
    }

    fn check(&self) -> Result<()> {
        let mut seen = std::collections::HashSet::new();
        for imp in &self.impls {
            if Part::new(imp.part).is_none() {
                bail!("{}: part must be 1 or 2", imp.id);
            }
            if !seen.insert((imp.id.as_str(), imp.part)) {
                bail!("{} is listed twice for part {}", imp.id, imp.part);
            }
            if let Some(pattern) = &imp.answer_regex {
                Regex::new(pattern).with_context(|| format!("{}: answer_regex", imp.id))?;
            }
            if matches!(&imp.run, Command::Argv(argv) if argv.is_empty()) {
                bail!("{}: run is empty", imp.id);
            }
        }
        for (part, id) in &self.reference {
            if !self
                .impls
                .iter()
                .any(|imp| imp.part == *part && &imp.id == id)
            {
                bail!("reference {id} for part {part} is not listed");
            }
        }
        Ok(())
    }

    pub fn parts(&self) -> Vec<Part> {
        let mut parts: Vec<Part> = self.impls.iter().map(Impl::part).collect();
        parts.sort();
        parts.dedup();
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_regex_takes_the_answer_before_the_time() {
        let regex = Regex::new(LEGACY_ANSWER_REGEX).unwrap();
        let answer = |out: &str| regex.captures(out).unwrap()[1].to_owned();
        assert_eq!(answer("54630\n123456\n"), "54630");
        assert_eq!(answer("Result: 54630\nRuntime: 1234ns\n"), "54630");
        assert_eq!(answer("54630\nTook 99 nanoseconds\n"), "54630");
    }

    #[test]
    fn the_repository_manifests_load() {
        let dir = paths::root().join("comparisons");
        for year in fs::read_dir(&dir).unwrap() {
            let year = year.unwrap().path();
            if !year.is_dir() || year.file_name().unwrap() == "adapters" {
                continue;
            }
            for entry in fs::read_dir(&year).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|ext| ext == "toml") {
                    let text = fs::read_to_string(&path).unwrap();
                    let manifest: Manifest = toml::from_str(&text).unwrap();
                    manifest.check().unwrap();
                }
            }
        }
    }
}
